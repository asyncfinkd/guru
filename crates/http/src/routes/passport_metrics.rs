//! Project passport «Показатели проекта» (docs/domain/01-gates-0-2.md «Project passport · Показатели проекта»):
//! the evaluation period per scope and the metric rows with their expected sources, the connection state of the
//! sources, and the company facts the passport fetch received with their dynamics (`passport_assessment`). Opening
//! the passport queues the daily fetch of each connected source (legacy automatic passport sync); «Обновить»
//! queues it at once (`POST …/passport-metrics/fetch`).

use std::collections::HashMap;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::{NaiveDate, Utc};
use guru_db::jobs::ProjectJob;
use guru_domain::passport_assessment::{self as assessment, Role, Slice};
use guru_domain::passport_metrics::{
    self as domain, Key, Landing, Metric, PeriodLength, Provider, Range, Row, Settings, SourceNote,
    SourceState, SourceStates, Status, Timing,
};
use guru_domain::platform::Platform;
use guru_domain::yandex::Source;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::jobs::passport_fetch::{self as fetch, PassportFetchPayload};
use crate::routes::starting_point::require_project;
use crate::routes::traffic_readiness::{company_site, metrika_fields};
use crate::routes::yandex::connected_sources;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/passport-metrics", get(get_passport_metrics))
        .route(
            "/projects/{id}/passport-metrics/period",
            put(set_passport_period),
        )
        .route(
            "/projects/{id}/passport-metrics/fetch",
            post(fetch_passport_metrics),
        )
}

/// The landing page of a category or product scope.
#[derive(Debug, Serialize, ToSchema)]
pub struct PassportLanding {
    /// The canonical URL from «Платформа» (Gate 0); empty when there is none on the site.
    pub canonical: String,
    /// Several catalog pages share the URL: its data is not split between them.
    pub shared: bool,
    pub confirmed: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PassportScope {
    /// `""` for the company, `category:<id>` or the product id.
    pub scope: String,
    pub settings: Settings,
    pub timing: Timing,
    /// The status after the data sources are taken into account.
    pub status: Status,
    /// The starts were moved by hand: «Уточнить периоды и методология» opens by itself.
    pub shifted: bool,
    /// «Данные получены за N из E прошедших дней»: the longest compared run of a tracked metric.
    pub covered: i64,
    /// The column periods of the compared run (null → the planned periods).
    pub display_before: Option<Range>,
    pub display_after: Option<Range>,
    pub landing: Option<PassportLanding>,
    pub rows: Vec<Row>,
}

/// «Подключение источников данных»: what the guides compare against. No source can be connected yet.
#[derive(Debug, Serialize, ToSchema)]
pub struct PassportSources {
    /// The project site («Сайт проекта»); empty when not set.
    pub site: String,
    /// «ID счётчика» from Gate 2 «Яндекс Метрика · Компания» («Счётчик проекта»).
    pub counter: String,
    pub note: SourceNote,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PassportMetrics {
    pub sources: PassportSources,
    /// The control day (Moscow time).
    pub today: String,
    pub company: PassportScope,
    /// Category pages and products.
    pub scopes: Vec<PassportScope>,
    /// A passport fetch is queued or running: the page asks again.
    pub fetching: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PassportFetchInput {
    /// `metrika`, `direct` or `webmaster`.
    pub source: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PassportPeriodInput {
    /// `""` for the company, `category:<id>` or the product id.
    pub scope: String,
    pub key: Key,
    #[serde(default)]
    pub value: String,
}

fn today() -> NaiveDate {
    domain::control_day(Utc::now())
}

/// The stored key of a scope.
fn stored(scope: &str) -> String {
    if scope.is_empty() {
        "company".into()
    } else if scope.starts_with("category:") {
        scope.into()
    } else {
        format!("product:{scope}")
    }
}

pub(crate) fn settings(row: &guru_db::passport_periods::Row) -> Settings {
    Settings {
        change: row.change.clone(),
        duration: PeriodLength::parse(&row.duration).unwrap_or(PeriodLength::D28),
        custom: row.custom.clone(),
        from: row.from_date.clone(),
        after: row.after_date.clone(),
    }
}

struct Loaded {
    site: String,
    counter: String,
    saved: HashMap<String, Settings>,
    categories: Vec<Uuid>,
    products: Vec<Uuid>,
    /// Canonical landing URL by scope.
    urls: HashMap<String, String>,
    /// The connection and fetch state of the sources (company scope).
    sources: SourceStates,
    /// The company facts of the bound resources.
    slices: Vec<Slice>,
    /// A fetch is queued or running.
    fetching: bool,
    /// The confirmed Metrika goal of the company (Gate 2 «Главная цель», working, of the bound counter).
    goal: Option<String>,
}

/// A source's state from its connection and its newest passport fetch.
fn source_state(connected: bool, job: Option<&ProjectJob>) -> SourceState {
    let mut s = SourceState {
        connected,
        ..SourceState::default()
    };
    let Some(j) = job.filter(|_| connected) else {
        return s;
    };
    match j.status.as_str() {
        "running" => s.fetching = true,
        "queued" => match (&j.note, &j.last_error) {
            (Some(n), _) => s.notice = Some(n.clone()),
            (None, Some(e)) => s.notice = Some(e.clone()),
            _ => s.fetching = true,
        },
        "failed" => {
            s.error = Some(
                j.last_error
                    .clone()
                    .unwrap_or_else(|| "api_unavailable".into()),
            );
        }
        _ => {
            s.notice = j
                .result
                .as_ref()
                .and_then(|r| r.0["note"].as_str().map(str::to_owned))
                .filter(|n| !matches!(n.as_str(), "awaiting_start" | "not_configured"));
        }
    }
    s
}

fn slice_of(rows: &[guru_db::passport_facts::Row]) -> Vec<Slice> {
    let mut out: Vec<Slice> = Vec::new();
    for r in rows {
        let (Some(provider), Some(role)) = (Provider::parse(&r.source), Role::parse(&r.role))
        else {
            continue;
        };
        let Ok(metric) =
            serde_json::from_value::<Metric>(serde_json::Value::from(r.metric.clone()))
        else {
            continue;
        };
        let period = Range {
            start: r.period_start.format("%Y-%m-%d").to_string(),
            end: r.period_end.format("%Y-%m-%d").to_string(),
        };
        match out
            .iter_mut()
            .find(|s| s.provider == provider && s.role == role && s.period == period)
        {
            Some(s) => s.metrics.push((metric, r.value)),
            None => out.push(Slice {
                provider,
                role,
                period,
                complete: r.complete,
                currency: r.currency.clone(),
                received_at: r.received_at.to_rfc3339(),
                metrics: vec![(metric, r.value)],
            }),
        }
    }
    out
}

/// Queues the fetch of every connected source whose last fetch is older than today (Moscow) or was for other
/// periods (legacy: the passport syncs its sources once a day and when the periods change).
async fn auto_fetch(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    company: &Timing,
    today: NaiveDate,
    connected: &[(Source, Option<String>)],
    goal: Option<&str>,
) -> ApiResult<()> {
    if assessment::fetch_plan(company, today).is_none() {
        return Ok(());
    }
    for (source, bound) in connected {
        let basis = fetch::source_basis(*source, company, goal);
        let Some(kind) = fetch::kind(*source) else {
            continue;
        };
        if bound.is_none() {
            continue;
        }
        let last = guru_db::jobs::latest(&state.pool, user.id, pid, kind).await?;
        let due = match &last {
            None => true,
            Some(j) if matches!(j.status.as_str(), "queued" | "running") => false,
            Some(j) => {
                let asked: PassportFetchPayload =
                    serde_json::from_value(j.payload.0.clone()).unwrap_or_default();
                domain::control_day(j.created_at) < today || asked.basis != basis
            }
        };
        if due {
            fetch::enqueue(&state.pool, user.id, pid, kind, &basis).await?;
        }
    }
    Ok(())
}

/// The connection state, the newest fetches and the company facts.
async fn sources(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    connected: &[(Source, Option<String>)],
    goal: Option<&str>,
) -> ApiResult<(SourceStates, Vec<Slice>, bool)> {
    let bound = |s: Source| {
        connected
            .iter()
            .find(|(x, _)| *x == s)
            .and_then(|(_, b)| b.clone())
    };
    let mut states = SourceStates::default();
    let mut fetching = false;
    for source in [Source::Webmaster, Source::Metrika, Source::Direct] {
        let job = match fetch::kind(source) {
            Some(kind) => guru_db::jobs::latest(&state.pool, user.id, pid, kind).await?,
            None => None,
        };
        let st = source_state(bound(source).is_some(), job.as_ref());
        fetching |= job
            .as_ref()
            .is_some_and(|j| st.connected && matches!(j.status.as_str(), "queued" | "running"));
        match source {
            Source::Webmaster => states.webmaster = st,
            Source::Metrika => states.metrika = st,
            _ => states.direct = st,
        }
    }
    let facts = guru_db::passport_facts::list(&state.pool, user.id, pid, fetch::SCOPE).await?;
    let current: Vec<_> = facts
        .into_iter()
        .filter(|r| {
            Source::parse(&r.source)
                .and_then(bound)
                .is_some_and(|b| b == r.resource_id)
        })
        // Goal values count only for the goal they were read with.
        .filter(|r| {
            serde_json::from_value::<Metric>(serde_json::Value::from(r.metric.clone()))
                .map_or(true, |m| {
                    !assessment::goal_metric(m) || Some(r.goal_id.as_str()) == goal
                })
        })
        .collect();
    Ok((states, slice_of(&current), fetching))
}

async fn load(state: &AppState, user: &CurrentUser, pid: Uuid, sync: bool) -> ApiResult<Loaded> {
    let pool = &state.pool;
    require_project(state, user, pid).await?;
    let platform: Platform = guru_db::marketing::get(pool, user.id, pid)
        .await?
        .and_then(|m| serde_json::from_value(m.platform).ok())
        .unwrap_or_default();
    let site = company_site(pool, user, pid).await?;
    let categories: Vec<Uuid> = guru_db::catalog::list_categories(pool, user.id, pid)
        .await?
        .into_iter()
        .map(|c| c.id)
        .collect();
    let products: Vec<Uuid> = guru_db::catalog::list_products(pool, user.id, pid)
        .await?
        .into_iter()
        .map(|p| p.id)
        .collect();
    let candidates = products
        .iter()
        .map(|id| (id.to_string(), platform.products.get(id)))
        .chain(
            categories
                .iter()
                .map(|id| (format!("category:{id}"), platform.categories.get(id))),
        );
    let urls = candidates
        .filter_map(|(scope, raw)| Some((scope, domain::landing_url(raw?, &site)?)))
        .collect();
    let saved: HashMap<String, Settings> = guru_db::passport_periods::list(pool, user.id, pid)
        .await?
        .iter()
        .map(|r| (r.scope.clone(), settings(r)))
        .collect();
    let metrika = metrika_fields(pool, user, pid).await?;
    let counter = metrika.counter_id.clone().unwrap_or_default();
    let connected = connected_sources(state, user, pid).await?;
    let bound_counter = connected
        .iter()
        .find(|(s, _)| *s == Source::Metrika)
        .and_then(|(_, b)| b.as_deref());
    let goal =
        guru_domain::metrika_company::confirmed_goal(&metrika, bound_counter).map(str::to_owned);
    if sync {
        let company: Settings = saved.get("company").cloned().unwrap_or_default();
        let day = today();
        auto_fetch(
            state,
            user,
            pid,
            &domain::plan(&company, day),
            day,
            &connected,
            goal.as_deref(),
        )
        .await?;
    }
    let (sources, slices, fetching) =
        sources(state, user, pid, &connected, goal.as_deref()).await?;
    Ok(Loaded {
        site,
        counter,
        saved,
        categories,
        products,
        urls,
        sources,
        slices,
        fetching,
        goal,
    })
}

fn scope(l: &Loaded, id: &str, today: NaiveDate) -> PassportScope {
    let settings = l.saved.get(&stored(id)).cloned().unwrap_or_default();
    let timing = domain::plan(&settings, today);
    let landing = (!id.is_empty()).then(|| {
        let canonical = l.urls.get(id).cloned().unwrap_or_default();
        let shared =
            !canonical.is_empty() && l.urls.values().filter(|u| **u == canonical).count() != 1;
        PassportLanding {
            confirmed: !canonical.is_empty() && !shared,
            canonical,
            shared,
        }
    });
    // Only the company is fetched: a page knows its sources' connection, not the company fetch.
    let page = !id.is_empty();
    let sources = if page {
        let only = |s: &SourceState| SourceState {
            connected: s.connected,
            ..SourceState::default()
        };
        SourceStates {
            metrika: only(&l.sources.metrika),
            webmaster: only(&l.sources.webmaster),
            direct: only(&l.sources.direct),
        }
    } else {
        l.sources.clone()
    };
    // The company reads the confirmed main goal of Gate 2; product goals are not ported.
    let goal = !page && l.goal.is_some();
    let mut rows = domain::rows(
        landing.as_ref().map(|l| Landing {
            confirmed: l.confirmed,
            shared: l.shared,
        }),
        goal,
        timing.planned,
        &sources,
    );
    let slices: &[Slice] = if page { &[] } else { &l.slices };
    let a = assessment::assess(&mut rows, &timing, today, slices, goal, &sources, page);
    PassportScope {
        scope: id.to_owned(),
        status: a.status,
        shifted: domain::shifted(&settings),
        covered: a.covered,
        display_before: a.display_before,
        display_after: a.display_after,
        rows,
        landing,
        settings,
        timing,
    }
}

fn view(l: &Loaded, today: NaiveDate) -> PassportMetrics {
    PassportMetrics {
        sources: PassportSources {
            site: l.site.clone(),
            counter: l.counter.clone(),
            note: domain::source_note(&l.site),
        },
        today: today.format("%Y-%m-%d").to_string(),
        company: scope(l, "", today),
        scopes: l
            .categories
            .iter()
            .map(|id| scope(l, &format!("category:{id}"), today))
            .chain(l.products.iter().map(|id| scope(l, &id.to_string(), today)))
            .collect(),
        fetching: l.fetching,
    }
}

/// «Показатели проекта»: the periods and metric rows of the company, every category page and every product.
#[utoipa::path(get, path = "/api/projects/{id}/passport-metrics", tag = "starting-point",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = PassportMetrics), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_passport_metrics(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PassportMetrics>> {
    let loaded = load(&state, &user, id, true).await?;
    Ok(Json(view(&loaded, today())))
}

/// Changes one period control of a scope: a new change date or duration (or `auto`) recomputes both starts.
#[utoipa::path(put, path = "/api/projects/{id}/passport-metrics/period", tag = "starting-point",
    request_body = PassportPeriodInput,
    params(("id" = Uuid, Path)),
    responses((status = 200, body = PassportMetrics), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_passport_period(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<PassportPeriodInput>,
) -> ApiResult<Json<PassportMetrics>> {
    let mut loaded = load(&state, &user, id, false).await?;
    let known = input.scope.is_empty()
        || match input.scope.strip_prefix("category:") {
            Some(c) => c
                .parse()
                .is_ok_and(|c: Uuid| loaded.categories.contains(&c)),
            None => input
                .scope
                .parse()
                .is_ok_and(|p: Uuid| loaded.products.contains(&p)),
        };
    if !known {
        return Err(ApiError::NotFound);
    }
    let invalid = |message: &str| ApiError::Validation {
        field: "value",
        message: message.into(),
    };
    let date_key = matches!(input.key, Key::Change | Key::From | Key::After);
    if input.key == Key::Duration && PeriodLength::parse(&input.value).is_none() {
        return Err(invalid("unknown duration"));
    }
    if input.key == Key::Custom && input.value.chars().count() > 10 {
        return Err(invalid("too long"));
    }
    if date_key && !input.value.is_empty() && domain::date(&input.value).is_none() {
        return Err(invalid("expected YYYY-MM-DD"));
    }
    let key = stored(&input.scope);
    let before = loaded.saved.get(&key).cloned().unwrap_or_default();
    let next = domain::apply(&before, input.key, &input.value);
    if next != before {
        guru_db::passport_periods::save(
            &state.pool,
            id,
            &guru_db::passport_periods::Row {
                scope: key.clone(),
                change: next.change.clone(),
                duration: next.duration.key().into(),
                custom: next.custom.clone(),
                from_date: next.from.clone(),
                after_date: next.after.clone(),
            },
        )
        .await?;
        loaded.saved.insert(key, next);
        if input.scope.is_empty() {
            // New company periods: fetch the sources for them.
            loaded = load(&state, &user, id, true).await?;
        }
    }
    Ok(Json(view(&loaded, today())))
}

/// «Обновить» of a connected Metrika, Direct or Webmaster card: queues the passport fetch of the source for the company
/// periods (one unfinished fetch per source; a repeat returns it). Refused unless the source is «Подключён».
#[utoipa::path(post, path = "/api/projects/{id}/passport-metrics/fetch", tag = "starting-point",
    request_body = PassportFetchInput,
    params(("id" = Uuid, Path)),
    responses((status = 202, body = PassportMetrics), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody)))]
pub async fn fetch_passport_metrics(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<PassportFetchInput>,
) -> ApiResult<(StatusCode, Json<PassportMetrics>)> {
    require_project(&state, &user, id).await?;
    let source = Source::parse(&input.source).ok_or(ApiError::NotFound)?;
    let kind = fetch::kind(source).ok_or(ApiError::NotFound)?;
    let connected = connected_sources(&state, &user, id).await?;
    if !connected.iter().any(|(s, b)| *s == source && b.is_some()) {
        return Err(ApiError::Yandex {
            status: StatusCode::CONFLICT,
            code: "binding_required",
            retry_after: None,
        });
    }
    let company = guru_db::passport_periods::list(&state.pool, user.id, id)
        .await?
        .iter()
        .find(|r| r.scope == "company")
        .map(settings)
        .unwrap_or_default();
    let loaded = load(&state, &user, id, false).await?;
    let basis = fetch::source_basis(
        source,
        &domain::plan(&company, today()),
        loaded.goal.as_deref(),
    );
    fetch::enqueue(&state.pool, user.id, id, kind, &basis).await?;
    if source == Source::Webmaster
        && let Some(host) = connected.iter().find_map(|(source, bound)| {
            (*source == Source::Webmaster)
                .then_some(bound.as_deref())
                .flatten()
        })
    {
        crate::jobs::webmaster_product_index::enqueue(&state.pool, id, user.id, host).await?;
    }
    let loaded = load(&state, &user, id, false).await?;
    Ok((StatusCode::ACCEPTED, Json(view(&loaded, today()))))
}

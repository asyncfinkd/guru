//! Project passport «Показатели проекта» (docs/domain/01-gates-0-2.md «Project passport · Показатели проекта»):
//! the evaluation period per scope and the metric rows with their expected sources, the connection state of the
//! sources, and the company facts the passport fetch received with their dynamics (`passport_assessment`). Opening
//! the passport queues the daily fetch of each connected source (legacy automatic passport sync); «Обновить»
//! queues it at once (`POST …/passport-metrics/fetch`).

use std::collections::{BTreeSet, HashMap};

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

use super::passport_business::Ledger;
use super::passport_page_facts::{self as page_facts, Facts as PageFacts};
use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::jobs::passport_fetch::{self as fetch, PassportFetchPayload};
use crate::jobs::passport_page_fetch as page_fetch;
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
    /// Per-source coverage on a page; each source has an independent update and period.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub source_coverage: Vec<PassportPageSourceCoverage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal_evidence: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PassportPageSourceCoverage {
    pub provider: Provider,
    pub baseline_days: i64,
    pub current_days: i64,
    pub last_success_at: Option<String>,
    /// The latest Webmaster request for this exact URL, if its outcome is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_attempt_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempt_issue: Option<String>,
}

/// «Подключение источников данных»: what the guides compare against. No source can be connected yet.
#[derive(Debug, Serialize, ToSchema)]
pub struct PassportSources {
    /// The project site («Сайт проекта»); empty when not set.
    pub site: String,
    /// «ID счётчика» from Gate 2 «Яндекс Метрика · Компания» («Счётчик проекта»).
    pub counter: String,
    pub note: SourceNote,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webmaster_refresh: Option<PassportWebmasterRefresh>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PassportWebmasterRefresh {
    pub site: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_issue: Option<String>,
    pub pages: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_issue: Option<String>,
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
    category_products: HashMap<Uuid, BTreeSet<Uuid>>,
    business: Ledger,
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
    page_goals: HashMap<String, String>,
    page_evidence: HashMap<String, String>,
    pages: HashMap<String, PageState>,
    webmaster_refresh: Option<PassportWebmasterRefresh>,
}

struct PageState {
    sources: SourceStates,
    facts: PageFacts,
    webmaster_attempt_at: Option<String>,
    webmaster_issue: Option<String>,
}

fn page_connections(sources: &SourceStates) -> SourceStates {
    let only = |source: &SourceState| SourceState {
        connected: source.connected,
        ..Default::default()
    };
    SourceStates {
        metrika: only(&sources.metrika),
        webmaster: only(&sources.webmaster),
        direct: only(&sources.direct),
    }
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
        match out.iter_mut().find(|s| {
            s.provider == provider
                && s.role == role
                && s.period == period
                && s.complete == r.complete
                && s.received_at == r.received_at.to_rfc3339()
        }) {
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

/// A Webmaster job can succeed for the site even when it could not import all pages.
fn webmaster_refresh(job: &ProjectJob, state: &SourceState) -> PassportWebmasterRefresh {
    let result = job.result.as_ref().map(|result| &result.0);
    let issue = state.error.clone().or_else(|| state.notice.clone());
    let site = match job.status.as_str() {
        "done"
            if result
                .is_some_and(|r| r["saved"].as_array().is_some_and(|saved| !saved.is_empty())) =>
        {
            "updated"
        }
        "done" if result.is_some_and(|r| r["saved"].is_array()) => "no_statistics",
        "done" if issue.is_none() => "not_checked",
        "done" | "failed" => "failed",
        _ => "fetching",
    };
    let page_issue = result
        .and_then(|r| r["page_import_issue"].as_str())
        .map(str::to_owned);
    let pages = if page_issue.is_some() {
        "failed"
    } else if let Some(result) = result.filter(|_| job.status == "done") {
        let pages = result
            .pointer("/page_import_diagnostics/pages")
            .and_then(|pages| pages.as_object());
        match pages {
            Some(pages) if pages.values().any(|page| page["issue"].is_null()) => "updated",
            Some(pages) if !pages.is_empty() => "no_statistics",
            Some(_) => "not_checked",
            None if result["page_imports"].as_u64().unwrap_or_default() > 0 => "updated",
            None => "unknown",
        }
    } else if matches!(job.status.as_str(), "queued" | "running") {
        "fetching"
    } else {
        "unknown"
    };
    PassportWebmasterRefresh {
        site: site.into(),
        site_issue: issue,
        pages: pages.into(),
        page_issue,
    }
}

/// The connection state, the newest fetches and the company facts.
async fn sources(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    connected: &[(Source, Option<String>)],
    goal: Option<&str>,
) -> ApiResult<(SourceStates, Vec<Slice>, bool, Option<ProjectJob>)> {
    let bound = |s: Source| {
        connected
            .iter()
            .find(|(x, _)| *x == s)
            .and_then(|(_, b)| b.clone())
    };
    let mut states = SourceStates::default();
    let mut fetching = false;
    let mut webmaster_job = None;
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
            Source::Webmaster => {
                states.webmaster = st;
                webmaster_job = job;
            }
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
    Ok((states, slice_of(&current), fetching, webmaster_job))
}

/// Refresh each configured page independently. A large catalogue does not block the company job.
#[allow(clippy::too_many_arguments)]
async fn refresh_pages(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    urls: &HashMap<String, String>,
    saved: &HashMap<String, Settings>,
    goals: &HashMap<String, String>,
    counter: &str,
    force: bool,
) -> ApiResult<HashMap<String, ProjectJob>> {
    let mut latest = page_jobs(state, user, project).await?;
    let mut enqueued = false;
    let day = today();
    for (id, url) in urls {
        if urls.values().filter(|candidate| *candidate == url).count() != 1 {
            continue;
        }
        let scope = stored(id);
        let setting = saved.get(&scope).cloned().unwrap_or_default();
        let timing = domain::plan(&setting, day);
        if assessment::fetch_plan(&timing, day).is_none() {
            continue;
        }
        let basis = page_fetch::basis(
            &scope,
            url,
            counter,
            goals.get(id).map(String::as_str),
            &timing,
        );
        let due = match latest.get(&scope) {
            None => true,
            Some(job) if matches!(job.status.as_str(), "queued" | "running") => false,
            Some(job) => {
                force
                    || domain::control_day(job.created_at) < day
                    || job.payload.0["basis"].as_str() != Some(&basis)
            }
        };
        if due {
            page_fetch::enqueue(&state.pool, user.id, project, &scope, &basis).await?;
            enqueued = true;
        }
    }
    if enqueued {
        latest = page_jobs(state, user, project).await?;
    }
    Ok(latest)
}

async fn page_jobs(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
) -> ApiResult<HashMap<String, ProjectJob>> {
    Ok(
        guru_db::jobs::latest_scoped(&state.pool, user.id, project, page_fetch::KIND)
            .await?
            .into_iter()
            .filter_map(|job| {
                let scope = job.payload.0["scope"].as_str()?.to_owned();
                Some((scope, job))
            })
            .collect(),
    )
}

async fn page_goals(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    urls: &HashMap<String, String>,
    counter: Option<&str>,
    company_goal: Option<&str>,
) -> ApiResult<(HashMap<String, String>, HashMap<String, String>)> {
    let mut goals = HashMap::new();
    let mut evidence = HashMap::new();
    let Some(counter) = counter else {
        return Ok((goals, evidence));
    };
    for id in urls.keys().filter(|id| id.starts_with("category:")) {
        if let Some(goal) = company_goal {
            goals.insert(id.clone(), goal.to_owned());
        }
    }
    for product in
        guru_db::product_yandex::goal_products(&state.pool, user.id, project, counter).await?
    {
        let id = product.to_string();
        let Some(url) = urls.get(&id) else { continue };
        let readiness = super::product_traffic::respond(state, user, project, product)
            .await?
            .0;
        if let Some(goal) = readiness.confirmed_conversion_goal(counter, url) {
            goals.insert(id.clone(), goal);
            if let Some(proof) = readiness.conversion_evidence(product) {
                evidence.insert(id, proof);
            }
        }
    }
    Ok((goals, evidence))
}

#[allow(clippy::too_many_arguments)]
async fn load_pages(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    urls: &HashMap<String, String>,
    saved: &HashMap<String, Settings>,
    goals: &HashMap<String, String>,
    connections: &SourceStates,
    counter: Option<&str>,
    jobs: &HashMap<String, ProjectJob>,
    webmaster_job: Option<&ProjectJob>,
    raw_urls: &HashMap<String, &String>,
) -> ApiResult<HashMap<String, PageState>> {
    let pool = &state.pool;
    if urls.is_empty() {
        return Ok(HashMap::new());
    }
    let stored_rows = guru_db::passport_facts::list_all(pool, user.id, project).await?;
    let imports = guru_db::evaluation::imports(pool, user.id, project).await?;
    let webmaster = if connections.webmaster.connected {
        guru_db::oauth_accounts::get(pool, user.id, project, Source::Webmaster.key()).await?
    } else {
        None
    };
    let diagnostics = webmaster_job
        .filter(|job| job.status == "done")
        .and_then(|job| job.result.as_ref())
        .and_then(|result| result.0.get("page_import_diagnostics"))
        .and_then(|diagnostics| {
            serde_json::from_value::<crate::jobs::webmaster_landing::PageImport>(
                diagnostics.clone(),
            )
            .ok()
        })
        .filter(|diagnostics| {
            webmaster
                .as_ref()
                .is_some_and(|account| diagnostics.matches(account))
        });
    let direct = if connections.direct.connected {
        guru_db::oauth_accounts::get(pool, user.id, project, Source::Direct.key()).await?
    } else {
        None
    };
    let direct_job =
        guru_db::jobs::latest(pool, user.id, project, crate::jobs::direct_import::KIND).await?;
    let mut histories = Vec::new();
    let mut direct_data = None;
    if direct.is_some()
        && saved
            .iter()
            .any(|(scope, setting)| scope != "company" && domain::plan(setting, today()).planned)
    {
        for placement in ["yandex_search", "yandex_rsya"] {
            let history =
                guru_db::evaluation_landings::placement_history(pool, project, placement).await?;
            histories.push((placement, history));
        }
        let ids = histories
            .iter()
            .flat_map(|(_, history)| history.iter())
            .filter(|(_, links)| {
                links
                    .iter()
                    .any(|link| urls.values().any(|url| url == &link.page_url))
            })
            .map(|(id, _)| *id)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if !ids.is_empty() {
            direct_data = Some(
                guru_db::evaluation::load_direct_landings(pool, user.id, project, &ids).await?,
            );
        }
    }
    let mut pages = HashMap::new();
    for (id, url) in urls {
        if urls.values().filter(|candidate| *candidate == url).count() != 1 {
            continue;
        }
        let key = stored(id);
        let setting = saved.get(&key).cloned().unwrap_or_default();
        let day = today();
        let timing = domain::plan(&setting, day);
        let page = page_facts::Page {
            key: &key,
            url,
            product: id.parse().ok(),
            goal: goals.get(id).map(String::as_str),
            timing: &timing,
            today: day,
        };
        let mut sources = page_connections(connections);
        sources.metrika = source_state(counter.is_some(), jobs.get(&key));
        sources.direct = source_state(
            sources.direct.connected,
            direct_job.as_ref().filter(|j| j.status != "done"),
        );
        let mut facts = PageFacts::default();
        if let Some(counter) = counter {
            let current: Vec<_> = stored_rows
                .iter()
                .filter(|row| {
                    row.scope == key
                        && row.source == "metrika"
                        && row.resource_id == counter
                        && row.page_url.as_deref() == Some(url)
                })
                .filter(|row| {
                    serde_json::from_value::<Metric>(serde_json::Value::from(row.metric.clone()))
                        .map_or(true, |metric| {
                            !assessment::goal_metric(metric)
                                || page.goal == Some(row.goal_id.as_str())
                        })
                })
                .cloned()
                .collect();
            if let Some(at) = current.iter().map(|row| row.received_at).max() {
                facts.success(Provider::Metrika, at);
            }
            facts.slices.extend(
                slice_of(&current)
                    .into_iter()
                    .filter(|slice| page_facts::role(&timing, &slice.period, day).is_some()),
            );
            page_facts::metrika(&mut facts, &page, &imports, counter);
        }
        if let Some(account) = &webmaster {
            page_facts::webmaster(&mut facts, &page, &imports, account);
        }
        if let (Some(account), Some(data)) = (&direct, &direct_data) {
            page_facts::direct(&mut facts, &page, data, account, &histories);
        }
        if sources.webmaster.connected
            && !facts
                .slices
                .iter()
                .any(|slice| slice.provider == Provider::Webmaster)
        {
            sources.webmaster.notice = Some("page_organic_unavailable".into());
        }
        if sources.direct.connected
            && sources.direct.notice.is_none()
            && sources.direct.error.is_none()
            && !sources.direct.fetching
            && !facts
                .slices
                .iter()
                .any(|slice| slice.provider == Provider::Direct)
        {
            sources.direct.notice = Some("page_direct_unavailable".into());
        }
        let attempt = diagnostics
            .as_ref()
            .and_then(|diagnostics| diagnostics.attempt(&key, raw_urls.get(id)?));
        let webmaster_issue = attempt
            .and_then(|attempt| attempt.issue.clone())
            .or_else(|| {
                if attempt.is_some()
                    || !sources.webmaster.connected
                    || facts.last_success.contains_key(&Provider::Webmaster)
                {
                    return None;
                }
                match webmaster_job {
                    None => Some("page_organic_not_checked".into()),
                    Some(job) if job.status == "done" && diagnostics.is_some() => {
                        Some("page_organic_not_checked".into())
                    }
                    Some(job) if job.status == "done" => Some("page_organic_unknown".into()),
                    _ => None,
                }
            });
        pages.insert(
            id.clone(),
            PageState {
                sources,
                facts,
                webmaster_attempt_at: attempt.map(|attempt| attempt.checked_at.to_rfc3339()),
                webmaster_issue,
            },
        );
    }
    Ok(pages)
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
    let catalog_products = guru_db::catalog::list_products(pool, user.id, pid).await?;
    let products: Vec<Uuid> = catalog_products.iter().map(|p| p.id).collect();
    let mut category_products = HashMap::<Uuid, BTreeSet<Uuid>>::new();
    for product in catalog_products {
        for category in product
            .primary_category_id
            .into_iter()
            .chain(product.additional_category_ids)
        {
            category_products
                .entry(category)
                .or_default()
                .insert(product.id);
        }
    }
    let business = Ledger::load(state, user, pid).await?;
    let candidates = products
        .iter()
        .map(|id| (id.to_string(), platform.products.get(id)))
        .chain(
            categories
                .iter()
                .map(|id| (format!("category:{id}"), platform.categories.get(id))),
        );
    let raw_urls: HashMap<String, &String> = candidates
        .filter_map(|(scope, raw)| Some((scope, raw?)))
        .collect();
    let urls: HashMap<String, String> = raw_urls
        .iter()
        .filter_map(|(scope, raw)| Some((scope.clone(), domain::landing_url(raw, &site)?)))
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
    let (sources, slices, mut fetching, webmaster_job) =
        sources(state, user, pid, &connected, goal.as_deref()).await?;
    let webmaster_refresh = webmaster_job
        .as_ref()
        .filter(|_| sources.webmaster.connected)
        .map(|job| webmaster_refresh(job, &sources.webmaster));
    let proof_counter = bound_counter.or_else(|| (!counter.is_empty()).then_some(counter.as_str()));
    let (page_goals, page_evidence) =
        page_goals(state, user, pid, &urls, proof_counter, goal.as_deref()).await?;
    let jobs = if let Some(counter) = bound_counter.filter(|_| sync) {
        refresh_pages(state, user, pid, &urls, &saved, &page_goals, counter, false).await?
    } else {
        page_jobs(state, user, pid).await?
    };
    fetching |= jobs
        .values()
        .any(|job| matches!(job.status.as_str(), "queued" | "running"));
    let pages = load_pages(
        state,
        user,
        pid,
        &urls,
        &saved,
        &page_goals,
        &sources,
        bound_counter,
        &jobs,
        webmaster_job.as_ref(),
        &raw_urls,
    )
    .await?;
    fetching |= guru_db::jobs::latest(pool, user.id, pid, crate::jobs::direct_import::KIND)
        .await?
        .is_some_and(|job| matches!(job.status.as_str(), "queued" | "running"));
    Ok(Loaded {
        site,
        counter,
        saved,
        categories,
        products,
        category_products,
        business,
        urls,
        sources,
        slices,
        fetching,
        goal,
        page_goals,
        page_evidence,
        pages,
        webmaster_refresh,
    })
}

/// Request only distinct windows whose scoped facts are still missing. A complete slice is already
/// restricted to the confirmed page, campaign, placement and account by `load_pages`.
pub(crate) async fn direct_scope_windows(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    now: chrono::DateTime<Utc>,
    primary: guru_domain::evaluation_api::DirectImportWindow,
) -> ApiResult<Vec<guru_domain::evaluation_api::DirectImportWindow>> {
    use guru_domain::evaluation_api::DirectImportWindow;
    let loaded = load(state, user, project, false).await?;
    let day = domain::control_day(now);
    let mut seen = std::collections::BTreeSet::from([(primary.from, primary.to)]);
    let mut windows = Vec::new();
    // Only live, unique canonical pages appear in `pages`.
    let mut pages = loaded.pages.iter().collect::<Vec<_>>();
    pages.sort_by_key(|(id, _)| *id);
    for (id, page) in pages {
        if !page.facts.direct_bound {
            continue;
        }
        let setting = loaded.saved.get(&stored(id)).cloned().unwrap_or_default();
        let timing = domain::plan(&setting, day);
        for window in DirectImportWindow::scoped(now, &timing) {
            if page.facts.slices.iter().any(|slice| {
                slice.provider == Provider::Direct
                    && slice.complete
                    && slice.period.start == window.from.to_string()
                    && slice.period.end == window.to.to_string()
            }) {
                continue;
            }
            if seen.insert((window.from, window.to)) {
                windows.push(window);
            }
        }
    }
    Ok(windows)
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
    let page = !id.is_empty();
    let page_state = l.pages.get(id);
    let sources = if page {
        page_state
            .map(|p| p.sources.clone())
            .unwrap_or_else(|| page_connections(&l.sources))
    } else {
        l.sources.clone()
    };
    let goal = if page {
        l.page_goals.contains_key(id)
    } else {
        l.goal.is_some()
    };
    let mut rows = domain::rows(
        landing.as_ref().map(|l| Landing {
            confirmed: l.confirmed,
            shared: l.shared,
        }),
        goal,
        timing.planned,
        &sources,
    );
    let slices: &[Slice] = if page {
        page_state
            .map(|p| p.facts.slices.as_slice())
            .unwrap_or_default()
    } else {
        &l.slices
    };
    let selected_products = page.then(|| {
        if let Some(category) = id.strip_prefix("category:") {
            category
                .parse::<Uuid>()
                .ok()
                .and_then(|id| l.category_products.get(&id))
                .cloned()
                .unwrap_or_default()
        } else {
            id.parse::<Uuid>().into_iter().collect()
        }
    });
    let business = l
        .business
        .slices(&timing, today, selected_products.as_ref());
    let all: Vec<_> = slices.iter().cloned().chain(business).collect();
    let a = assessment::assess(&mut rows, &timing, today, &all, goal, &sources, page);
    let source_coverage = page_state
        .map(|page| {
            [Provider::Metrika, Provider::Webmaster, Provider::Direct]
                .into_iter()
                .filter(|provider| sources.of(*provider).is_some_and(|source| source.connected))
                .map(|provider| {
                    let days = |after| {
                        rows.iter()
                            .filter(|row| row.provider == provider)
                            .filter_map(|row| {
                                if after {
                                    row.right.as_ref()
                                } else {
                                    row.left.as_ref()
                                }
                            })
                            .map(|fact| assessment::length(&fact.period))
                            .max()
                            .unwrap_or_default()
                    };
                    PassportPageSourceCoverage {
                        provider,
                        baseline_days: days(false),
                        current_days: days(true),
                        last_success_at: page
                            .facts
                            .last_success
                            .get(&provider)
                            .map(|at| at.to_rfc3339()),
                        last_attempt_at: (provider == Provider::Webmaster)
                            .then(|| page.webmaster_attempt_at.clone())
                            .flatten(),
                        attempt_issue: (provider == Provider::Webmaster)
                            .then(|| page.webmaster_issue.clone())
                            .flatten(),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    PassportScope {
        scope: id.to_owned(),
        status: a.status,
        shifted: domain::shifted(&settings),
        covered: a.covered,
        display_before: a.display_before,
        display_after: a.display_after,
        rows,
        source_coverage,
        goal_evidence: l.page_evidence.get(id).cloned(),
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
            webmaster_refresh: l.webmaster_refresh.clone(),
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
    require_project(&state, &user, id).await?;
    let scope = if input.scope.is_empty() {
        stored("")
    } else if let Some(raw) = input.scope.strip_prefix("category:") {
        let category: Uuid = raw.parse().map_err(|_| ApiError::NotFound)?;
        if !guru_db::catalog::list_categories(&state.pool, user.id, id)
            .await?
            .iter()
            .any(|row| row.id == category)
        {
            return Err(ApiError::NotFound);
        }
        format!("category:{category}")
    } else {
        let product: Uuid = input.scope.parse().map_err(|_| ApiError::NotFound)?;
        super::product_strategy::require_product(&state, &user, id, product).await?;
        format!("product:{product}")
    };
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
    let changed = guru_db::passport_periods::patch(&state.pool, id, &scope, |row| {
        let next = domain::apply(&settings(row), input.key, &input.value);
        row.change = next.change;
        row.duration = next.duration.key().into();
        row.custom = next.custom;
        row.from_date = next.from;
        row.after_date = next.after;
    })
    .await?;
    // Reload after committing so the returned periods and fetch basis reflect stored settings.
    let loaded = load(&state, &user, id, changed).await?;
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
    if source == Source::Metrika
        && let Some(counter) = connected.iter().find_map(|(source, bound)| {
            (*source == Source::Metrika)
                .then_some(bound.as_deref())
                .flatten()
        })
    {
        refresh_pages(
            &state,
            &user,
            id,
            &loaded.urls,
            &loaded.saved,
            &loaded.page_goals,
            counter,
            true,
        )
        .await?;
    }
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

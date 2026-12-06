//! Project passport «Показатели проекта» (docs/domain/01-gates-0-2.md «Project passport · Показатели проекта»):
//! the evaluation period per scope and the metric rows with their expected sources. No data source is connected
//! yet («Подключение источников данных» is not ported), so every value says why it is missing.

use std::collections::HashMap;

use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use chrono::{NaiveDate, Utc};
use guru_domain::passport_metrics::{
    self as domain, Key, Landing, PeriodLength, Row, Settings, SourceNote, Status, Timing,
};
use guru_domain::platform::Platform;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::require_project;
use crate::routes::traffic_readiness::{company_site, metrika_fields};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/passport-metrics", get(get_passport_metrics))
        .route(
            "/projects/{id}/passport-metrics/period",
            put(set_passport_period),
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

fn settings(row: &guru_db::passport_periods::Row) -> Settings {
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
}

async fn load(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<Loaded> {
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
    let saved = guru_db::passport_periods::list(pool, user.id, pid)
        .await?
        .iter()
        .map(|r| (r.scope.clone(), settings(r)))
        .collect();
    let counter = metrika_fields(pool, user, pid)
        .await?
        .counter_id
        .unwrap_or_default();
    Ok(Loaded {
        site,
        counter,
        saved,
        categories,
        products,
        urls,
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
    PassportScope {
        scope: id.to_owned(),
        status: domain::scope_status(&timing, false),
        shifted: domain::shifted(&settings),
        // The Metrika goal registry is not ported: no confirmed goal exists for any scope.
        rows: domain::rows(
            landing.as_ref().map(|l| Landing {
                confirmed: l.confirmed,
                shared: l.shared,
            }),
            false,
        ),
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
    let loaded = load(&state, &user, id).await?;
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
    let mut loaded = load(&state, &user, id).await?;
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
    }
    Ok(Json(view(&loaded, today())))
}

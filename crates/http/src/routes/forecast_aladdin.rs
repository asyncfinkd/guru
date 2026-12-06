//! Gate 5 «Стратегия и прогнозирование» · Компания: «Прогноз Aladdin», «Рекомендации Aladdin» (also listed under
//! their 5A stage) and «После корректировок · совместная модель» (docs/domain/02-gates-3-5.md «Прогноз и
//! рекомендации Aladdin · Компания (live 2.3.526)»). Aladdin is rule-based; no measurement source is ported, so the
//! forecast has no value and no probability. «Подтвердить» records a confirmation bound to the goal, the period and
//! the recommendation; «Сброс подтверждений» withdraws them.

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use guru_db::forecast_confirmations as store;
use guru_domain::forecasting::{self as forecast, GoalView, Settings};
use guru_domain::forecasting_aladdin::{self as domain, ArticleRef, Missing, ProductRef};
use guru_domain::passport_metrics::{self as periods, PeriodLength, Timing};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::goals::{GoalMetric, fields_of};
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/forecast/company/aladdin",
            get(get_company_aladdin),
        )
        .route(
            "/projects/{id}/forecast/company/aladdin/confirm",
            post(confirm_company_recommendation),
        )
        .route(
            "/projects/{id}/forecast/company/aladdin/reset",
            post(reset_company_confirmations),
        )
}

const COMPANY: &str = "company";

/// A «Рекомендации Aladdin» item with its confirmation.
#[derive(Debug, Serialize, ToSchema)]
pub struct AladdinItem {
    /// Legacy id: `set-period`, `set-goal`, `load-measurements`, `measure-outcome`, `source-publication-[…]`.
    pub id: String,
    pub stage: guru_domain::forecasting_funnel::Stage,
    pub kind: domain::Kind,
    /// «Подтверждено ✓».
    pub confirmed: bool,
    /// «Подтвердить» is enabled: the forecast period is set and the item is not confirmed.
    pub can_confirm: bool,
}

/// «Прогноз Aladdin» and «После корректировок · совместная модель».
#[derive(Debug, Serialize, ToSchema)]
pub struct AladdinForecast {
    /// The goal metric (the KPI label); `null` → «Целевой показатель».
    pub metric: Option<GoalMetric>,
    /// The note's first sentence.
    pub missing: Missing,
    /// The first guidance item: its basis follows the note and its name is the link.
    pub next: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyAladdin {
    pub forecast: AladdinForecast,
    /// Every recommendation, in stage order; each also shows under its 5A stage.
    pub recommendations: Vec<AladdinItem>,
    /// The ids linked on the «Рекомендации Aladdin» line of the command panel (at most four).
    pub command: Vec<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AladdinConfirmInput {
    /// The recommendation id as shown.
    pub id: String,
}

struct Model {
    timing: Timing,
    goal: GoalView,
    recommendations: Vec<domain::Recommendation>,
    missing: Missing,
}

async fn model(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<Model> {
    let pool = &state.pool;
    let today = periods::control_day(Utc::now());
    let settings = guru_db::forecast_periods::get(pool, user.id, pid, COMPANY)
        .await?
        .map(|r| Settings {
            duration: PeriodLength::parse(&r.duration),
            change: r.change,
            custom: r.custom,
        })
        .unwrap_or_default();
    let timing = forecast::timing(&settings, today);
    let goals = guru_db::goals::list(pool, user.id, pid).await?;
    let primary = goals
        .iter()
        .find(|g| g.archived_at.is_none() && g.is_primary)
        .map(fields_of);
    let goal = forecast::goal(primary.as_ref(), &timing, today);
    let blog = guru_db::implementation_blog::list(pool, user.id, pid).await?;
    let field = |id: Uuid, key: &str| {
        blog.fields
            .iter()
            .find(|f| f.article_id == id && f.key == key)
            .map_or("", |f| f.value.as_str())
    };
    let articles: Vec<ArticleRef<'_>> = blog
        .articles
        .iter()
        .map(|a| ArticleRef {
            id: a.id,
            title: field(a.id, "title"),
            publication_date: field(a.id, "publication_date"),
        })
        .collect();
    let products = guru_db::catalog::list_products(pool, user.id, pid).await?;
    // No product has an approved budget for the exact period yet (Evaluation and the campaign plans are not ported).
    let refs: Vec<ProductRef<'_>> = products
        .iter()
        .map(|p| ProductRef {
            name: &p.name,
            budget: false,
        })
        .collect();
    let recommendations = domain::recommendations(&timing, &goal, today, &articles);
    let missing = domain::missing(&timing, &refs);
    Ok(Model {
        timing,
        goal,
        recommendations,
        missing,
    })
}

async fn view(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<CompanyAladdin> {
    let m = model(state, user, pid).await?;
    let active = store::active(&state.pool, user.id, pid, COMPANY).await?;
    let command = domain::command_links(&m.recommendations);
    let next = domain::next(&m.recommendations).map(|r| r.id.clone());
    let recommendations = m
        .recommendations
        .into_iter()
        .map(|r| {
            let signature = domain::signature(COMPANY, &m.goal, &m.timing, &r);
            let confirmed = active.iter().any(|c| c.signature == signature);
            AladdinItem {
                can_confirm: domain::can_confirm(&m.timing, confirmed),
                confirmed,
                id: r.id,
                stage: r.stage,
                kind: r.kind,
            }
        })
        .collect();
    Ok(CompanyAladdin {
        forecast: AladdinForecast {
            metric: m.goal.metric.map(Into::into),
            missing: m.missing,
            next,
        },
        recommendations,
        command,
    })
}

/// «Прогноз Aladdin», «Рекомендации Aladdin» and «После корректировок · совместная модель» of the company.
#[utoipa::path(get, path = "/api/projects/{id}/forecast/company/aladdin", tag = "forecasting",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyAladdin), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_aladdin(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<CompanyAladdin>> {
    require_project(&state, &user, id).await?;
    Ok(Json(view(&state, &user, id).await?))
}

/// «Подтвердить»: records that the user accepted the recommendation as shown (not that it was carried out). Only
/// while the forecast period is set; confirming a confirmed item changes nothing.
#[utoipa::path(post, path = "/api/projects/{id}/forecast/company/aladdin/confirm", tag = "forecasting",
    request_body = AladdinConfirmInput,
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyAladdin), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn confirm_company_recommendation(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<AladdinConfirmInput>,
) -> ApiResult<Json<CompanyAladdin>> {
    require_project(&state, &user, id).await?;
    let m = model(&state, &user, id).await?;
    let r = m
        .recommendations
        .iter()
        .find(|r| r.id == input.id)
        .ok_or_else(|| ApiError::validation("id", "recommendation not shown"))?;
    let after = m
        .timing
        .after
        .as_ref()
        .filter(|_| m.timing.planned)
        .and_then(|a| Some((periods::date(&a.start)?, periods::date(&a.end)?)))
        .ok_or_else(|| ApiError::validation("id", "the forecast period is not set"))?;
    let signature = domain::signature(COMPANY, &m.goal, &m.timing, r);
    store::confirm(
        &state.pool,
        id,
        &store::Confirm {
            scope: COMPANY,
            signature: &signature,
            recommendation_id: &r.id,
            decision: "check",
            period_start: after.0,
            period_end: after.1,
        },
    )
    .await?;
    Ok(Json(view(&state, &user, id).await?))
}

/// «Сброс подтверждений»: withdraws every confirmation of the company scope.
#[utoipa::path(post, path = "/api/projects/{id}/forecast/company/aladdin/reset", tag = "forecasting",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyAladdin), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn reset_company_confirmations(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<CompanyAladdin>> {
    require_project(&state, &user, id).await?;
    store::withdraw_all(&state.pool, id, COMPANY).await?;
    Ok(Json(view(&state, &user, id).await?))
}

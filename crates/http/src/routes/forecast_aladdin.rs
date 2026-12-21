//! Gate 5 «Стратегия и прогнозирование» · Компания: «Прогноз Aladdin», «Рекомендации Aladdin» (also listed under
//! their 5A stage) and «После корректировок · совместная модель» (docs/domain/02-gates-3-5.md «Прогноз и
//! рекомендации Aladdin · Компания (live 2.3.526)»). Aladdin is rule-based; no measurement source is ported, so the
//! forecast has no value and no probability. «Подтвердить» records a confirmation bound to the goal, the period and
//! the recommendation; «Сброс подтверждений» withdraws them.
//!
//! The product scope (02 «Прогноз · Продукт/Услуга (live 2.3.526)») has the same blocks under
//! `/forecast/products/{product_id}/aladdin`, with its own guidance («Указать бюджет периода») and «Уточнить …»
//! decisions from the product checklist; its confirmations are stored under `product:<id>`.

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use guru_db::forecast_confirmations as store;
use guru_domain::forecasting::{self as forecast, GoalView, Settings};
use guru_domain::forecasting_adjusted as adjusted;
use guru_domain::forecasting_aladdin::{self as domain, ArticleRef, Missing, ProductRef};
use guru_domain::passport_metrics::{self as periods, PeriodLength, Timing};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::forecasting::{product_budgets, product_funnel, scope_goal, scope_key};
use crate::routes::goals::GoalMetric;
use crate::routes::product_strategy::require_product;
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
        .route(
            "/projects/{id}/forecast/products/{product_id}/aladdin",
            get(get_product_aladdin),
        )
        .route(
            "/projects/{id}/forecast/products/{product_id}/aladdin/confirm",
            post(confirm_product_recommendation),
        )
        .route(
            "/projects/{id}/forecast/products/{product_id}/aladdin/reset",
            post(reset_product_confirmations),
        )
}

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
    pub current: Option<super::forecast_plan_context::CurrentForecast>,
    pub priority: super::forecast_priority::PriorityAction,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyAladdin {
    pub forecast: AladdinForecast,
    /// Every recommendation, in stage order; each also shows under its 5A stage.
    pub recommendations: Vec<AladdinItem>,
    /// The ids linked on the «Рекомендации Aladdin» line of the command panel (at most four).
    pub command: Vec<String>,
    /// «После корректировок · совместная модель» and the per-stage «После корректировок · Изменение».
    pub after: adjusted::View,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AladdinConfirmInput {
    /// The recommendation id as shown.
    pub id: String,
    pub iteration_id: Option<Uuid>,
}

struct Model {
    scope: String,
    timing: Timing,
    goal: GoalView,
    recommendations: Vec<domain::Recommendation>,
    missing: Missing,
    after: adjusted::View,
    current: Option<super::forecast_plan_context::CurrentForecast>,
    priority: super::forecast_priority::Decision,
    iterations: Vec<guru_db::evaluation_plans::IterationRow>,
}

async fn model(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Option<Uuid>,
) -> ApiResult<Model> {
    let pool = &state.pool;
    let today = periods::control_day(Utc::now());
    let scope = scope_key(product);
    let settings = guru_db::forecast_periods::get(pool, user.id, pid, &scope)
        .await?
        .map(|r| Settings {
            duration: PeriodLength::parse(&r.duration),
            change: r.change,
            custom: r.custom,
            plan_version_id: r.plan_version_id,
        })
        .unwrap_or_default();
    let ((fields, product_goal), evaluation, disabled) = tokio::try_join!(
        scope_goal(state, user, pid, product),
        async { Ok::<_, ApiError>(guru_db::evaluation::load(pool, user.id, pid).await?) },
        super::marketing::disabled_for_project(state, user, pid),
    )?;
    let prepared = super::forecast_plan_context::prepare(
        state,
        user,
        pid,
        product,
        &evaluation,
        &disabled,
        &settings,
    )
    .await?;
    let goal = prepared.goal(fields.as_ref(), today);
    let before = super::forecast_baseline::load(
        state,
        user,
        pid,
        product,
        &evaluation,
        &disabled,
        &prepared,
    )
    .await?
    .map(|selection| selection.before)
    .unwrap_or_default();
    let timing = prepared.timing;
    let blog = guru_db::implementation_blog::list(pool, user.id, pid).await?;
    let field = |id: Uuid, key: &str| {
        blog.fields
            .iter()
            .find(|f| f.article_id == id && f.key == key)
            .map_or("", |f| f.value.as_str())
    };
    // A product reads only the articles linked to it.
    let articles: Vec<ArticleRef<'_>> = blog
        .articles
        .iter()
        .filter(|a| {
            product.is_none_or(|p| {
                blog.links
                    .iter()
                    .any(|l| l.article_id == a.id && l.product_id == p)
            })
        })
        .map(|a| ArticleRef {
            id: a.id,
            title: field(a.id, "title"),
            publication_date: field(a.id, "publication_date"),
        })
        .collect();
    let past = timing
        .after
        .as_ref()
        .filter(|_| timing.planned)
        .and_then(|r| periods::date(&r.end))
        .is_some_and(|end| end < today);
    let product_stages = match product {
        Some(p) => product_funnel(state, user, pid, p).await?,
        None => Vec::new(),
    };
    let (recommendations, missing, after) = match product {
        Some(_) => {
            let goal_budget = forecast::product_budget(&goal, product_goal.as_ref(), &timing);
            let budget = prepared.budget.is_some();

            // A budget correction needs the signed plan budget and, for an active period,
            // the spend over completed days. Baseline spend belongs to a different period.
            let window = adjusted::Window {
                current: !past && timing.elapsed > 0,
                completed: timing.elapsed > 0,
            };
            let correction = adjusted::budget_correction(&adjusted::CorrectionInput {
                past,
                blocked: true,
                goal_budget: goal_budget.and_then(|b| b.to_f64()),
                plan_budget: None,
                completed: window.completed,
                actual_spend: None,
            });
            let parameters = adjusted::Parameters {
                cpc: before.cpc,
                ctr: before.ctr,
                click_to_lead: before.click_to_lead,
                cpl: before.cpl,
                cpa: before.cpa,
                ..adjusted::Parameters::default()
            };
            let joint = adjusted::joint(
                correction.map(|b| adjusted::project(&parameters, Some(b), None, window)),
                false,
            );
            (
                domain::product_recommendations(
                    &timing,
                    &goal,
                    today,
                    budget,
                    &product_stages,
                    &articles,
                ),
                domain::product_missing(&timing, budget),
                adjusted::view(joint.as_ref(), &before, &goal, past, correction),
            )
        }
        None => {
            let products = guru_db::catalog::list_products(pool, user.id, pid).await?;
            let budgets = product_budgets(state, user, pid, &products, today).await?;
            let refs: Vec<ProductRef<'_>> = products
                .iter()
                .zip(&budgets)
                .map(|(p, b)| ProductRef {
                    name: &p.name,
                    budget: b.is_some(),
                })
                .collect();
            // The company has no correction of its own: the joint model is always empty.
            (
                domain::recommendations(&timing, &goal, today, &articles),
                domain::missing(&timing, &refs),
                adjusted::view(None, &before, &goal, past, None),
            )
        }
    };
    let evidence = if let Some(current) = prepared.context.current.as_ref() {
        super::forecast_action_context::load(&super::forecast_action_context::Input {
            state,
            user,
            project: pid,
            product,
            current,
            disabled: &disabled,
            stages: &product_stages,
            blog: &blog,
        })
        .await?
    } else if prepared.context.selection_unavailable {
        super::forecast_action_context::unavailable_selection(
            state,
            pid,
            product,
            settings.plan_version_id,
            &disabled,
        )
        .await?
    } else {
        Vec::new()
    };
    let priority = super::forecast_priority::decide(
        &scope,
        &goal,
        &timing,
        prepared.context.current.as_ref(),
        prepared.context.active_plan_version.is_some() && prepared.context.plan_period_matches,
        evidence,
        today,
    )?;
    Ok(Model {
        scope,
        timing,
        goal,
        recommendations,
        missing,
        after,
        current: prepared.context.current,
        priority,
        iterations: evaluation.iterations,
    })
}

async fn view(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Option<Uuid>,
) -> ApiResult<CompanyAladdin> {
    let m = model(state, user, pid, product).await?;
    let (active, priority_history) = tokio::try_join!(
        store::active(&state.pool, user.id, pid, &m.scope),
        store::priority_history(&state.pool, user.id, pid, &m.scope)
    )?;
    let command = domain::command_links(&m.recommendations);
    let next = domain::next(&m.recommendations).map(|r| r.id.clone());
    let recommendations = m
        .recommendations
        .into_iter()
        .map(|r| {
            let signature = domain::signature(&m.scope, &m.goal, &m.timing, &r);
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
            current: m.current,
            priority: super::forecast_priority::history(
                m.priority,
                &priority_history,
                product,
                &m.iterations,
            ),
        },
        recommendations,
        command,
        after: m.after,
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
    Ok(Json(view(&state, &user, id, None).await?))
}

/// «Прогноз Aladdin» and «Рекомендации Aladdin» of one product (the same shape as the company's).
#[utoipa::path(get, path = "/api/projects/{id}/forecast/products/{product_id}/aladdin", tag = "forecasting",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = CompanyAladdin), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_aladdin(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<CompanyAladdin>> {
    require_product(&state, &user, id, product).await?;
    Ok(Json(view(&state, &user, id, Some(product)).await?))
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
    confirm(&state, &user, id, None, &input).await
}

/// «Подтвердить» in a product scope.
#[utoipa::path(post, path = "/api/projects/{id}/forecast/products/{product_id}/aladdin/confirm", tag = "forecasting",
    request_body = AladdinConfirmInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = CompanyAladdin), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn confirm_product_recommendation(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<AladdinConfirmInput>,
) -> ApiResult<Json<CompanyAladdin>> {
    require_product(&state, &user, id, product).await?;
    confirm(&state, &user, id, Some(product), &input).await
}

async fn confirm(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    product: Option<Uuid>,
    input: &AladdinConfirmInput,
) -> ApiResult<Json<CompanyAladdin>> {
    let m = model(state, user, id, product).await?;
    if input.id.starts_with("priority-") {
        if let Some(iteration) = input.iteration_id {
            let accepted = store::active(&state.pool, user.id, id, &m.scope).await?;
            let confirmation = super::forecast_priority::link_target(
                &accepted,
                &input.id,
                iteration,
                product,
                &m.iterations,
            )?;
            if !store::link_iteration(&state.pool, id, confirmation, iteration).await? {
                return Err(ApiError::validation(
                    "iteration_id",
                    "Изменение уже связано с рекомендацией.",
                ));
            }
        } else {
            let (signature, period) = m
                .priority
                .signature
                .as_ref()
                .zip(m.priority.period)
                .filter(|_| m.priority.id == input.id)
                .ok_or_else(|| {
                    ApiError::validation("id", "Рекомендация изменилась. Обновите прогноз.")
                })?;
            store::confirm(
                &state.pool,
                id,
                &store::Confirm {
                    scope: &m.scope,
                    signature,
                    recommendation_id: &input.id,
                    decision: "check",
                    period_start: period.start,
                    period_end: period.end,
                },
            )
            .await?;
        }
        return Ok(Json(view(state, user, id, product).await?));
    }
    if input.iteration_id.is_some() {
        return Err(ApiError::validation(
            "iteration_id",
            "Связь доступна для принятой приоритетной рекомендации.",
        ));
    }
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
    let signature = domain::signature(&m.scope, &m.goal, &m.timing, r);
    store::confirm(
        &state.pool,
        id,
        &store::Confirm {
            scope: &m.scope,
            signature: &signature,
            recommendation_id: &r.id,
            decision: "check",
            period_start: after.0,
            period_end: after.1,
        },
    )
    .await?;
    Ok(Json(view(state, user, id, product).await?))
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
    store::withdraw_all(&state.pool, id, &scope_key(None)).await?;
    Ok(Json(view(&state, &user, id, None).await?))
}

/// «Сброс подтверждений» of a product scope.
#[utoipa::path(post, path = "/api/projects/{id}/forecast/products/{product_id}/aladdin/reset", tag = "forecasting",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = CompanyAladdin), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn reset_product_confirmations(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<CompanyAladdin>> {
    require_product(&state, &user, id, product).await?;
    store::withdraw_all(&state.pool, id, &scope_key(Some(product))).await?;
    Ok(Json(view(&state, &user, id, Some(product)).await?))
}

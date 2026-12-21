//! Gate 0 «Бизнес-цель · Продукт/Услуга». Rules: docs/domain/01-gates-0-2.md «Бизнес-цель · Продукт/Услуга».

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::routing::get;
use axum::{Json, Router};
use chrono::NaiveDate;
use guru_db::product_goal::{Goal as GoalRecord, GoalValues};
use guru_db::product_strategy::SaveOutcome;
use guru_domain::product_goal::{
    self as domain, Field, InputError, Metric, Missing, Mode, Problem,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::{conflict, text_error};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/products/{product_id}/goal",
        get(get_product_goal).put(save_product_goal),
    )
}

/// Values kept for one metric.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductGoalDetail {
    /// `null` = typed before any metric was chosen.
    pub metric: Option<Metric>,
    /// Target for the whole period (always the ROI target). Decimal string.
    pub range: Option<Decimal>,
    /// Target per 7 days. Decimal string.
    pub weekly: Option<Decimal>,
    pub description: Option<String>,
    pub allowed_cost: Option<Decimal>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GoalWeek {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GoalPlanError {
    pub field: Field,
    pub problem: Problem,
}

/// «План на период».
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductGoalPlan {
    /// The target is per 7 days.
    pub weekly_target: bool,
    /// The target as entered (per week or for the period), when valid.
    pub value: Option<Decimal>,
    /// The target for the whole period.
    pub total: Option<Decimal>,
    /// The period end (computed in weekly mode).
    pub end: Option<NaiveDate>,
    pub errors: Vec<GoalPlanError>,
    /// «Заполните: …», in order.
    pub missing: Vec<Missing>,
    /// «Сохранено» when saved and valid, else «Черновик сохранён».
    pub valid: bool,
    pub has_plan: bool,
    /// «Цели по неделям».
    pub weeks: Vec<GoalWeek>,
    /// Show «…» before the last week.
    pub weeks_gap: bool,
    /// Count metrics: the average cost per result that fits the budget.
    pub cost_per_result: Option<Decimal>,
    /// Allowed cost × total when it exceeds the budget.
    pub budget_need: Option<Decimal>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductGoal {
    pub product_id: Uuid,
    pub metric: Option<Metric>,
    pub mode: Mode,
    pub start: Option<NaiveDate>,
    /// The entered end («По датам»).
    pub end: Option<NaiveDate>,
    pub weeks: Option<Decimal>,
    pub budget: Option<Decimal>,
    pub planned_sales: Option<Decimal>,
    /// The current metric's target in the current slot.
    pub target: Option<Decimal>,
    pub description: Option<String>,
    pub allowed_cost: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_economics: Option<super::unit_economics::OrderEconomicSource>,
    pub details: Vec<ProductGoalDetail>,
    pub plan: ProductGoalPlan,
    /// 0 = nothing saved yet. Send it back in `If-Match`.
    pub version: i64,
}

/// Drop the column's trailing zeros («5.00» → «5»).
fn n(v: Option<Decimal>) -> Option<Decimal> {
    v.map(|v| v.normalize())
}

fn metric_of(key: &str) -> Option<Metric> {
    Metric::from_key(key)
}

pub(crate) fn domain_of(r: Option<&GoalRecord>) -> domain::Goal {
    let Some(r) = r else {
        return domain::Goal::default();
    };
    let metric = r.row.metric.as_deref().and_then(metric_of);
    let key = metric.map_or("", Metric::key);
    let detail = r
        .details
        .iter()
        .find(|d| d.metric == key)
        .map(|d| domain::Detail {
            range: d.range_target,
            weekly: d.weekly_target,
            description: d.description.clone(),
            allowed_cost: d.allowed_cost,
        })
        .unwrap_or_default();
    domain::Goal {
        metric,
        mode: Mode::from_key(&r.row.mode),
        start: r.row.start_date,
        end: r.row.end_date,
        weeks: r.row.weeks,
        budget: r.row.budget,
        planned_sales: r.row.planned_sales,
        detail,
    }
}

fn view(product_id: Uuid, r: Option<&GoalRecord>) -> ProductGoal {
    let g = domain_of(r);
    let p = domain::plan(&g);
    let target = if p.weekly_target {
        g.detail.weekly
    } else {
        g.detail.range
    };
    ProductGoal {
        product_id,
        metric: g.metric,
        mode: g.mode,
        start: g.start,
        end: g.end,
        weeks: n(g.weeks),
        budget: n(g.budget),
        planned_sales: n(g.planned_sales),
        target: n(target),
        description: g.detail.description.clone(),
        allowed_cost: n(g.detail.allowed_cost),
        order_economics: None,
        details: r
            .map(|r| {
                r.details
                    .iter()
                    .map(|d| ProductGoalDetail {
                        metric: metric_of(&d.metric),
                        range: n(d.range_target),
                        weekly: n(d.weekly_target),
                        description: d.description.clone(),
                        allowed_cost: n(d.allowed_cost),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        plan: ProductGoalPlan {
            weekly_target: p.weekly_target,
            value: n(p.value),
            total: n(p.total),
            end: p.end,
            errors: p
                .errors
                .into_iter()
                .map(|(field, problem)| GoalPlanError { field, problem })
                .collect(),
            missing: p.missing,
            valid: p.valid,
            has_plan: p.has_plan,
            weeks: p
                .weeks
                .into_iter()
                .map(|(from, to)| GoalWeek { from, to })
                .collect(),
            weeks_gap: p.weeks_gap,
            cost_per_result: n(p.cost_per_result),
            budget_need: n(p.budget_need),
        },
        version: r.map_or(0, |r| r.row.version),
    }
}

/// The whole form; `target`, `description` and `allowed_cost` belong to `metric` (and the target to the weekly
/// slot in weekly mode for count and money metrics).
#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductGoalRequest {
    pub metric: Option<Metric>,
    #[serde(default)]
    pub mode: Mode,
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
    pub weeks: Option<Decimal>,
    pub budget: Option<Decimal>,
    pub planned_sales: Option<Decimal>,
    pub target: Option<Decimal>,
    pub description: Option<String>,
    pub allowed_cost: Option<Decimal>,
}

#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/goal", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductGoal), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_goal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductGoal>> {
    require_product(&state, &user, project_id, product_id).await?;
    let r = guru_db::product_goal::get(&state.pool, user.id, project_id, product_id).await?;
    let mut result = view(product_id, r.as_ref());
    result.order_economics =
        super::unit_economics::economic_source(&state, &user, project_id, product_id).await?;
    Ok(Json(result))
}

/// Save the form, valid or not (the plan says which). Requires `If-Match` (0 creates it). 422 when a number has
/// more than two decimals or does not fit, or «Условия цели» is longer than 2000.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/goal", tag = "starting-point",
    request_body = ProductGoalRequest,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version (0 if none)")),
    responses((status = 200, body = ProductGoal), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn save_product_goal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<ProductGoalRequest>,
) -> ApiResult<Json<ProductGoal>> {
    let expected = if_match_version(&headers)?;
    require_product(&state, &user, project_id, product_id).await?;
    let weekly_slot = domain::uses_weekly_target(req.metric, req.mode);
    let g = domain::validate(domain::Goal {
        metric: req.metric,
        mode: req.mode,
        start: req.start,
        end: req.end,
        weeks: req.weeks,
        budget: req.budget,
        planned_sales: req.planned_sales,
        detail: domain::Detail {
            range: if weekly_slot { None } else { req.target },
            weekly: if weekly_slot { req.target } else { None },
            description: req.description,
            allowed_cost: req.allowed_cost,
        },
    })
    .map_err(|e| match e {
        InputError::Number(field) => {
            ApiError::validation(field, "Укажите число с точностью до двух знаков.")
        }
        InputError::Text(e) => text_error("description", e),
    })?;
    let values = GoalValues {
        metric: g.metric.map(Metric::key),
        mode: g.mode.key(),
        start_date: g.start,
        end_date: g.end,
        weeks: g.weeks,
        budget: g.budget,
        planned_sales: g.planned_sales,
        weekly_slot,
        target: req.target,
        description: g.detail.description.as_deref(),
        allowed_cost: g.detail.allowed_cost,
    };
    match guru_db::product_goal::save(
        &state.pool,
        user.id,
        project_id,
        product_id,
        expected,
        values,
    )
    .await?
    {
        SaveOutcome::Saved(r) => {
            let mut result = view(product_id, Some(&r));
            result.order_economics =
                super::unit_economics::economic_source(&state, &user, project_id, product_id)
                    .await?;
            Ok(Json(result))
        }
        SaveOutcome::VersionMismatch(current) => Err(conflict(view(product_id, current.as_ref()))),
    }
}

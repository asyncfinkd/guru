//! Gate 3 approval of an immutable product Search plan. Gate 4 can read a version by id.

use axum::Json;
use axum::extract::{Path, State};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use guru_db::product_paid_plan::{self as plans, Placement};
use guru_db::product_search::{self as db, BuildRow, GroupRow};
use guru_domain::evaluation_tools::Tool;
use guru_domain::implementation_message::Scope;
use guru_domain::product_yandex::{METRIKA_ID, Status};
use guru_domain::search_build::{
    self as domain, Group, LaunchCount, PlanContext, PlanProposal, Totals,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::implementation::require_scope;
use crate::routes::product_search::{self, Loaded, ProductPaidTools};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SearchPlanPeriod {
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct SearchPlanGoal {
    pub id: String,
    pub name: String,
    pub counter_id: String,
    pub current_counter: bool,
    pub conversion_confirmed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct SearchPlanGroup {
    pub id: Uuid,
    pub jtbd: String,
    pub label: String,
    pub phrases: Vec<String>,
    /// The group's 30-day forecast at approval.
    pub forecast: Totals,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct SearchPlanSnapshot {
    pub product_id: Uuid,
    pub landing_url: String,
    pub placement: Tool,
    pub groups: Vec<SearchPlanGroup>,
    pub forecast: PlanProposal,
    pub context: PlanContext,
    pub goal: SearchPlanGoal,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_economics: Option<super::unit_economics::OrderEconomicSource>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SearchPlanVersion {
    pub id: Uuid,
    pub approved_at: DateTime<Utc>,
    pub snapshot: SearchPlanSnapshot,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SearchApprovalMissing {
    Landing,
    LaunchChecks,
    GroupReadiness,
    Goal,
    GoalCounter,
    Attribution,
    Vat,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SearchPlanView {
    pub proposal: PlanProposal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_economics: Option<super::unit_economics::OrderEconomicSource>,
    pub context: PlanContext,
    pub period: SearchPlanPeriod,
    pub time_zones: Vec<String>,
    pub goal: Option<SearchPlanGoal>,
    pub approval_missing: Vec<SearchApprovalMissing>,
    pub approved: Option<SearchPlanVersion>,
    pub up_to_date: bool,
    /// Fingerprint of the server-calculated proposal shown to the user. Absent when approval is blocked.
    pub revision: Option<String>,
    #[serde(skip)]
    draft: Option<SearchPlanSnapshot>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SearchPlanApprovalInput {
    pub revision: String,
    pub expected_latest: Option<Uuid>,
}

pub(super) fn revision(value: &impl Serialize) -> String {
    let payload = serde_json::to_vec(value).expect("plan fields are serializable");
    format!("{:x}", Sha256::digest(payload))
}

pub(super) fn period_of(b: &BuildRow, today: NaiveDate) -> domain::Period {
    match (b.period_start, b.period_end) {
        (Some(start), Some(end)) => domain::period(Some(start), Some(end), today),
        _ => domain::period(None, None, today),
    }
}

pub(super) async fn goal(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Uuid,
) -> ApiResult<Option<SearchPlanGoal>> {
    let selected = guru_db::product_yandex::values(&state.pool, user.id, project, product).await?;
    if selected.and_then(|v| v.goal_id).is_none() {
        return Ok(None);
    }
    // Read the same current check and fingerprint as the Gate 2 product card.
    let yandex = crate::routes::product_traffic::respond(state, user, project, product)
        .await?
        .0
        .yandex;
    let conversion_confirmed = yandex
        .services
        .iter()
        .find(|s| s.id == METRIKA_ID)
        .and_then(|s| s.steps.iter().find(|s| s.id == "conversion"))
        .is_some_and(|s| s.status == Status::Ready);
    Ok(yandex.goal.map(|goal| SearchPlanGoal {
        current_counter: !goal.counter.is_empty() && goal.counter == yandex.counter_id,
        id: goal.id,
        name: goal.name,
        counter_id: goal.counter,
        conversion_confirmed,
    }))
}

pub(super) async fn version(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    product: Uuid,
    id: Option<Uuid>,
) -> ApiResult<Option<SearchPlanVersion>> {
    plans::version(pool, user, project, product, Placement::Search, id)
        .await?
        .map(|r| {
            let snapshot = serde_json::from_value(r.snapshot.0)
                .map_err(|e| ApiError::Internal(e.to_string()))?;
            Ok(SearchPlanVersion {
                id: r.id,
                approved_at: r.approved_at,
                snapshot,
            })
        })
        .transpose()
}

pub(super) fn view(
    l: &Loaded,
    rows: &[&GroupRow],
    groups: &[&Group],
    launch: LaunchCount,
    proposal: PlanProposal,
    context: PlanContext,
) -> SearchPlanView {
    use SearchApprovalMissing::*;
    let mut missing = Vec::new();
    if !domain::valid_plan_landing(&l.landing) {
        missing.push(Landing);
    }
    // The weekly lead target is an advisory forecast, independent of the launch checklist.
    if launch.ready + u32::from(!launch.weekly_ready) < launch.total {
        missing.push(LaunchChecks);
    }
    if groups.iter().any(|g| {
        !domain::can_fix(
            g,
            &domain::assess(
                &g.phrases,
                domain::AssessInput {
                    strategy_set: false,
                    allowed_cpa: None,
                    desired_leads: None,
                    desired_scenario: domain::Scenario::Base,
                },
            ),
        )
    }) {
        missing.push(GroupReadiness);
    }
    match &l.search_goal {
        None => missing.push(Goal),
        Some(goal) if !goal.current_counter => missing.push(GoalCounter),
        _ => {}
    }
    if context.attribution_model.trim().is_empty() {
        missing.push(Attribution);
    }
    if context.vat_mode.trim().is_empty() {
        missing.push(Vat);
    }

    let draft = l
        .search_goal
        .clone()
        .filter(|_| missing.is_empty() && proposal.missing.is_empty())
        .map(|goal| SearchPlanSnapshot {
            product_id: l.product_id,
            landing_url: l.landing.clone(),
            placement: Tool::YandexSearch,
            groups: rows
                .iter()
                .zip(groups)
                .map(|(row, group)| SearchPlanGroup {
                    id: row.id,
                    jtbd: row.jtbd_key.clone(),
                    label: l.jtbd_text(&row.jtbd_key),
                    phrases: row.phrases.clone(),
                    forecast: domain::plan_totals(&[group]),
                })
                .collect(),
            forecast: proposal.clone(),
            context: context.clone(),
            goal,
            order_economics: l.order_economics.clone(),
        });
    let revision = draft.as_ref().map(revision);
    let up_to_date = l
        .approved_search_plan
        .as_ref()
        .is_some_and(|version| draft.as_ref() == Some(&version.snapshot));
    SearchPlanView {
        proposal,
        order_economics: l.order_economics.clone(),
        context,
        period: SearchPlanPeriod {
            start: l.build.period_start,
            end: l.build.period_end,
        },
        time_zones: domain::TIME_ZONES.iter().map(|s| (*s).to_owned()).collect(),
        goal: l.search_goal.clone(),
        approval_missing: missing,
        approved: l.approved_search_plan.clone(),
        up_to_date,
        revision,
        draft,
    }
}

/// Save the campaign evaluation dates without changing existing approved versions.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/search/plan-period", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = SearchPlanPeriod,
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_search_plan_period(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, product)): Path<(Uuid, Uuid)>,
    Json(period): Json<SearchPlanPeriod>,
) -> ApiResult<Json<ProductPaidTools>> {
    require_scope(&state, &user, project, Scope::Product(product)).await?;
    if period
        .start
        .into_iter()
        .chain(period.end)
        .any(|date| !(1..=9999).contains(&date.year()))
        || period
            .start
            .zip(period.end)
            .is_some_and(|(start, end)| start > end)
    {
        return Err(ApiError::validation(
            "period",
            "Укажите допустимые даты. Окончание периода должно быть не раньше начала.",
        ));
    }
    db::save_plan_period(&state.pool, project, product, period.start, period.end).await?;
    product_search::respond(&state, &user, project, product).await
}

/// Approve the exact proposal currently shown in the product Search card.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/implementation/search/plan-versions", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = SearchPlanApprovalInput,
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn approve_search_plan(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<SearchPlanApprovalInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    let plan = product_search::load(&state, &user, project, product)
        .await?
        .view()
        .search
        .plan;
    let draft = plan.draft.ok_or_else(|| {
        ApiError::validation(
            "plan",
            "Для утверждения заполните недостающие данные и завершите проверки в карточке Поиска.",
        )
    })?;
    if plan.revision.as_deref() != Some(input.revision.as_str()) {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    let snapshot = serde_json::to_value(draft).map_err(|e| ApiError::Internal(e.to_string()))?;
    if !plans::approve(
        &state.pool,
        project,
        product,
        Placement::Search,
        input.expected_latest,
        &snapshot,
    )
    .await?
    {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    product_search::respond(&state, &user, project, product).await
}

/// Read an approved version of this product's Search placement.
#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/implementation/search/plan-versions/{version_id}", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("version_id" = Uuid, Path)),
    responses((status = 200, body = SearchPlanVersion), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_search_plan_version(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, product, id)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiResult<Json<SearchPlanVersion>> {
    require_scope(&state, &user, project, Scope::Product(product)).await?;
    version(&state.pool, user.id, project, product, Some(id))
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

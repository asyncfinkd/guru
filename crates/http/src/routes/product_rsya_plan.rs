//! Gate 3 approval of a product РСЯ budget for an explicitly confirmed period.

use axum::Json;
use axum::extract::{Path, State};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use guru_db::product_paid_plan::{self as plans, Placement};
use guru_domain::evaluation_api::{DIRECT_REPORT_VAT, DIRECT_TIME_ZONE, DirectApiSlice};
use guru_domain::evaluation_tools::Tool;
use guru_domain::implementation_message::Scope;
use guru_domain::metrika_company::goal_id_valid;
use guru_domain::money::valid_money;
use guru_domain::rsya_build::Strategy;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::implementation::require_scope;
use crate::routes::product_rsya::RsyaLaunchGroup;
use crate::routes::product_search::{self, Loaded, ProductPaidTools};
use crate::routes::product_search_plan::{SearchPlanGoal, revision};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RsyaPlanDates {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RsyaPlanGroup {
    pub id: Uuid,
    pub name: String,
    pub fixed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RsyaPlanCampaign {
    pub name: String,
    pub geography: String,
    pub strategy: Strategy,
    pub utm_template: String,
    pub excluded_placements: String,
    pub expected_cpa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RsyaPlanComparison {
    pub coverage: String,
    pub time_zone: String,
    pub vat_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RsyaPlanSource {
    pub product_id: Uuid,
    pub placement: Tool,
    pub landing_url: String,
    pub groups: Vec<RsyaPlanGroup>,
    pub campaign: RsyaPlanCampaign,
    pub counter_id: String,
    pub goal: Option<SearchPlanGoal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_economics: Option<super::unit_economics::OrderEconomicSource>,
    /// Direct report settings offered by Gate 3 and frozen when approved with them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparison: Option<RsyaPlanComparison>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RsyaPlanSnapshot {
    #[serde(flatten)]
    pub source: RsyaPlanSource,
    pub period: RsyaPlanDates,
    /// The confirmed total budget for the period, in rubles, as a decimal string.
    pub budget: String,
    pub currency: String,
    pub clicks: Option<f64>,
    pub conversions: Option<f64>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RsyaPlanVersion {
    pub id: Uuid,
    pub approved_at: DateTime<Utc>,
    pub snapshot: RsyaPlanSnapshot,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RsyaPlanMissing {
    Landing,
    Groups,
    Counter,
    Goal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RsyaPlanView {
    pub source: RsyaPlanSource,
    pub missing: Vec<RsyaPlanMissing>,
    pub approved: Option<RsyaPlanVersion>,
    pub revision: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RsyaPlanApprovalInput {
    pub period: RsyaPlanDates,
    /// User-confirmed period budget, in rubles.
    pub budget: String,
    pub revision: String,
    pub expected_latest: Option<Uuid>,
    /// Confirms the budget uses the report settings in this draft, including the VAT basis.
    #[serde(default)]
    pub comparison_confirmed: bool,
}

pub(super) async fn bound_counter(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
) -> ApiResult<Option<String>> {
    Ok(
        crate::routes::yandex::connected_sources(state, user, project)
            .await?
            .into_iter()
            .find_map(|(source, id)| (source == guru_domain::yandex::Source::Metrika).then_some(id))
            .flatten(),
    )
}

pub(super) async fn version(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    product: Uuid,
    id: Option<Uuid>,
) -> ApiResult<Option<RsyaPlanVersion>> {
    plans::version(pool, user, project, product, Placement::Rsya, id)
        .await?
        .map(|r| {
            let snapshot = serde_json::from_value(r.snapshot.0)
                .map_err(|e| ApiError::Internal(e.to_string()))?;
            Ok(RsyaPlanVersion {
                id: r.id,
                approved_at: r.approved_at,
                snapshot,
            })
        })
        .transpose()
}

/// Resolve the same Gate 2 counter and selected goal for the plan, launch and volume check.
pub(super) fn goal_context<'a>(
    loaded: &'a Loaded,
    counter: &'a str,
) -> (&'a str, Option<&'a SearchPlanGoal>) {
    let bound = loaded.rsya_plan_counter.as_deref();
    let counter = if counter.is_empty() {
        bound.unwrap_or_default()
    } else {
        counter
    };
    let goal = loaded.search_goal.as_ref().filter(|goal| {
        bound == Some(counter)
            && goal.counter_id == counter
            && goal_id_valid(counter)
            && goal_id_valid(&goal.id)
    });
    (counter, goal)
}

pub(super) fn view(
    loaded: &Loaded,
    campaign: RsyaPlanCampaign,
    launch_groups: &[RsyaLaunchGroup],
    counter: &str,
) -> RsyaPlanView {
    let (counter, goal) = goal_context(loaded, counter);
    let goal = goal.cloned().map(|mut goal| {
        goal.current_counter = true;
        goal
    });
    let groups = launch_groups
        .iter()
        .map(|g| RsyaPlanGroup {
            id: g.id,
            name: g.name.clone(),
            fixed: g.fixed,
        })
        .collect();
    let source = RsyaPlanSource {
        product_id: loaded.product_id,
        placement: Tool::YandexRsya,
        landing_url: loaded.landing.clone(),
        groups,
        campaign,
        counter_id: counter.to_owned(),
        goal,
        order_economics: loaded.order_economics.clone(),
        comparison: Some(RsyaPlanComparison {
            coverage: DirectApiSlice::RsyaPerf.coverage().to_owned(),
            time_zone: DIRECT_TIME_ZONE.to_owned(),
            vat_mode: DIRECT_REPORT_VAT.to_owned(),
        }),
    };
    let mut missing = Vec::new();
    if !guru_domain::search_build::valid_plan_landing(&source.landing_url) {
        missing.push(RsyaPlanMissing::Landing);
    }
    if source.groups.is_empty() {
        missing.push(RsyaPlanMissing::Groups);
    }
    if loaded.rsya_plan_counter.as_deref() != Some(counter) || !goal_id_valid(counter) {
        missing.push(RsyaPlanMissing::Counter);
    }
    if source.goal.is_none() {
        missing.push(RsyaPlanMissing::Goal);
    }
    RsyaPlanView {
        revision: revision(&source),
        source,
        missing,
        approved: loaded.approved_rsya_plan.clone(),
    }
}

fn period_budget(input: &RsyaPlanApprovalInput) -> ApiResult<Decimal> {
    let period = &input.period;
    if period.start > period.end
        || ![period.start, period.end]
            .iter()
            .all(|d| (1..=9999).contains(&d.year()))
    {
        return Err(ApiError::validation(
            "period",
            "Укажите допустимый период плана.",
        ));
    }
    input
        .budget
        .trim()
        .replace(',', ".")
        .parse::<Decimal>()
        .ok()
        .filter(|value| *value > Decimal::ZERO && valid_money(*value))
        .ok_or_else(|| {
            ApiError::validation(
                "budget",
                "Введите положительную сумму в рублях с точностью до копейки.",
            )
        })
}

/// Freeze the entered amount and dates with the current РСЯ campaign and product goal.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/implementation/rsya/plan-versions", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = RsyaPlanApprovalInput,
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn approve_rsya_plan(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<RsyaPlanApprovalInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    let loaded = product_search::load(&state, &user, project, product).await?;
    let plan = loaded.view().rsya.plan;
    let budget = period_budget(&input)?;
    if !plan.missing.is_empty() {
        return Err(ApiError::validation(
            "plan",
            "Заполните данные для утверждения плана РСЯ.",
        ));
    }
    if plan.revision != input.revision {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    let mut source = plan.source;
    if !input.comparison_confirmed {
        source.comparison = None;
    }
    let snapshot = RsyaPlanSnapshot {
        source,
        period: input.period,
        budget: budget.normalize().to_string(),
        currency: "RUB".to_owned(),
        clicks: None,
        conversions: None,
    };
    let snapshot = serde_json::to_value(snapshot).map_err(|e| ApiError::Internal(e.to_string()))?;
    if !plans::approve(
        &state.pool,
        project,
        product,
        Placement::Rsya,
        input.expected_latest,
        &snapshot,
    )
    .await?
    {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    product_search::respond(&state, &user, project, product).await
}

/// Read a version from this product's РСЯ placement.
#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/implementation/rsya/plan-versions/{version_id}", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("version_id" = Uuid, Path)),
    responses((status = 200, body = RsyaPlanVersion), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_rsya_plan_version(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, product, id)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiResult<Json<RsyaPlanVersion>> {
    require_scope(&state, &user, project, Scope::Product(product)).await?;
    version(&state.pool, user.id, project, product, Some(id))
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

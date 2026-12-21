//! Immutable Gate 5 forecasts for confirmed pages and paid campaigns.

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::evaluation::EvaluationData;
use guru_db::forecast_learning::{self as store, CampaignLockRow, NewCampaignLock};
use guru_domain::evaluation_tools::Tool;
use guru_domain::forecasting_adjusted::{Parameters, Window, project as project_values};
use guru_domain::forecasting_baseline;
use guru_domain::forecasting_pace::ForecastGoalSchedule;
use guru_domain::report_page_facts::{
    FactBasis, FactSample, ReportFactMetric as Metric, ReportFactPeriod, ReportFactScope,
    ReportFactSource,
};
use rust_decimal::{
    Decimal,
    prelude::{FromPrimitive, ToPrimitive},
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;

use super::forecast_plan_context::{
    self as context, ForecastCampaignBinding, ForecastCampaignPlan,
};
use super::forecasting;
use super::goals::GoalMetric;
use super::report_page_facts::{self, SampleWindow};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/forecast/campaign-locks",
        get(get_campaign_forecasts).post(lock_campaign_forecast),
    )
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct CampaignForecastQuery {
    pub product_id: Option<Uuid>,
    pub campaign_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CampaignForecastInput {
    pub plan_id: Uuid,
    pub campaign_id: Uuid,
    pub revision: String,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CampaignForecastBlock {
    SelectPlan,
    LinkCampaign,
    SelectCampaign,
    PeriodMismatch,
    Started,
    Budget,
    ReportBasis,
    Baseline,
    NoProjection,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ForecastSnapshotGoal {
    pub company_goal_id: Option<Uuid>,
    pub version: i64,
    pub metric: Option<GoalMetric>,
    pub target: Option<Decimal>,
    pub deadline: Option<NaiveDate>,
    pub schedule: Option<ForecastGoalSchedule>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CampaignForecastMetric {
    pub metric: Metric,
    pub unit: String,
    pub value: Decimal,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CampaignForecastSnapshot {
    pub plan_id: Uuid,
    pub plan_approved_at: DateTime<Utc>,
    pub campaign_id: Uuid,
    pub campaign_name: String,
    pub scope: ReportFactScope,
    pub period: ReportFactPeriod,
    pub goal: Option<ForecastSnapshotGoal>,
    pub basis: FactBasis,
    pub baseline_report_id: Uuid,
    pub baseline_period: ReportFactPeriod,
    pub baseline_checked_at: DateTime<Utc>,
    pub budget: Decimal,
    pub values: Vec<CampaignForecastMetric>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_economics: Option<super::unit_economics::OrderEconomicSource>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CampaignForecastLock {
    pub id: Uuid,
    pub locked_at: DateTime<Utc>,
    pub snapshot: CampaignForecastSnapshot,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CampaignForecastCandidate {
    pub snapshot: CampaignForecastSnapshot,
    pub revision: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CampaignForecasts {
    pub block: Option<CampaignForecastBlock>,
    pub campaigns: Vec<ForecastCampaignBinding>,
    pub candidate: Option<CampaignForecastCandidate>,
    pub locks: Vec<CampaignForecastLock>,
}

async fn require_scope(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
) -> ApiResult<()> {
    match product {
        Some(id) => super::product_strategy::require_product(state, user, project, id).await,
        None => super::starting_point::require_project(state, user, project).await,
    }
}

pub(super) fn decode(row: CampaignLockRow) -> ApiResult<CampaignForecastLock> {
    Ok(CampaignForecastLock {
        id: row.id,
        locked_at: row.locked_at,
        snapshot: serde_json::from_value(row.lock.0)
            .map_err(|error| ApiError::Internal(error.to_string()))?,
    })
}

type Draft = Result<CampaignForecastSnapshot, CampaignForecastBlock>;

async fn candidate(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    wanted: Option<Uuid>,
) -> ApiResult<(Vec<ForecastCampaignBinding>, Draft)> {
    use CampaignForecastBlock as Block;

    let pool = &state.pool;
    let (settings, data, disabled) = tokio::try_join!(
        async {
            Ok::<_, ApiError>(forecasting::settings(
                guru_db::forecast_periods::get(
                    pool,
                    user.id,
                    project,
                    &forecasting::scope_key(product),
                )
                .await?,
            ))
        },
        async { Ok::<_, ApiError>(guru_db::evaluation::load(pool, user.id, project).await?) },
        super::marketing::disabled_for_project(state, user, project),
    )?;
    let prepared =
        context::prepare(state, user, project, product, &data, &disabled, &settings).await?;
    let Some(mut plan) = prepared.active_plan().cloned() else {
        return Ok((Vec::new(), Err(Block::SelectPlan)));
    };
    let campaigns = confirmed_campaigns(state, project, product, &data, &plan).await?;
    let result = async {
        let campaign = match campaigns.as_slice() {
            [] => return Ok(Err(Block::LinkCampaign)),
            [only] if wanted.is_none() => Some(only),
            choices => wanted.and_then(|id| choices.iter().find(|row| row.id == id)),
        };
        let Some(campaign) = campaign else {
            return Ok(Err(Block::SelectCampaign));
        };
        plan.campaign = Some(campaign.clone());
        if !prepared.context.plan_period_matches {
            return Ok(Err(Block::PeriodMismatch));
        }
        let start = plan.period.start;
        let today = forecasting::today();
        if today >= start || guru_domain::passport_metrics::control_day(plan.approved_at) >= start {
            return Ok(Err(Block::Started));
        }
        let Some(budget) = prepared
            .context
            .plan_budget
            .filter(|amount| *amount > Decimal::ZERO)
        else {
            return Ok(Err(Block::Budget));
        };
        if plan.vat.is_empty() {
            return Ok(Err(Block::ReportBasis));
        }
        let samples = report_page_facts::samples(
            state,
            user,
            project,
            product,
            &data,
            &disabled,
            SampleWindow::PaidEvidence,
        )
        .await?;
        let before = super::forecast_baseline::period(&prepared.timing);
        let Some(direct) = baseline(&plan, before, today, &samples) else {
            return Ok(Err(Block::Baseline));
        };
        let Some((report_id, basis)) = direct.report_id.zip(direct.basis.clone()) else {
            return Ok(Err(Block::Baseline));
        };
        let values = projection(&plan, direct, budget, samples.iter());
        if !values.iter().any(|value| value.metric != Metric::AdSpend) {
            return Ok(Err(Block::NoProjection));
        }
        let goal = match prepared.context.goal_schedule.clone() {
            Some(schedule) => Some(ForecastSnapshotGoal {
                company_goal_id: None,
                version: schedule.version,
                metric: Some(guru_domain::forecasting::product_goal_metric(schedule.metric).into()),
                target: Some(schedule.total),
                deadline: Some(schedule.period.end),
                schedule: Some(schedule),
            }),
            None if product.is_none() => guru_db::goals::list(pool, user.id, project)
                .await?
                .into_iter()
                .find(|goal| goal.is_primary && goal.archived_at.is_none())
                .map(|goal| ForecastSnapshotGoal {
                    company_goal_id: Some(goal.id),
                    version: goal.version,
                    metric: super::goals::fields_of(&goal).metric.map(Into::into),
                    target: goal.target_value,
                    deadline: goal.deadline,
                    schedule: None,
                }),
            None => None,
        };
        Ok::<_, ApiError>(Ok(CampaignForecastSnapshot {
            plan_id: plan.version,
            plan_approved_at: plan.approved_at,
            campaign_id: campaign.id,
            campaign_name: campaign.name.clone(),
            scope: direct.scope.clone(),
            period: plan.period,
            goal,
            basis,
            baseline_report_id: report_id,
            baseline_period: direct.period,
            baseline_checked_at: direct.checked_at,
            budget,
            values,
            order_economics: plan.order_economics.clone(),
        }))
    }
    .await?;
    Ok((campaigns, result))
}

async fn confirmed_campaigns(
    state: &AppState,
    project: Uuid,
    product: Option<Uuid>,
    data: &EvaluationData,
    plan: &ForecastCampaignPlan,
) -> ApiResult<Vec<ForecastCampaignBinding>> {
    if let Some(campaign) = &plan.campaign {
        return Ok(vec![campaign.clone()]);
    }
    let placement = match plan.tool {
        Tool::YandexSearch => "yandex_search",
        Tool::YandexRsya => "yandex_rsya",
        _ => return Ok(Vec::new()),
    };
    let history =
        guru_db::evaluation_landings::placement_history(&state.pool, project, placement).await?;
    Ok(data
        .campaigns
        .iter()
        .filter(|row| {
            row.family == "yandex_direct"
                && history.get(&row.id).is_some_and(|links| {
                    context::confirmed_page(
                        links,
                        &plan.page_key,
                        &plan.page_url,
                        product,
                        plan.period,
                    )
                })
        })
        .map(|row| ForecastCampaignBinding {
            id: row.id,
            name: row.name.clone(),
            external_id: row.external_id.clone(),
            account: row.account_id.clone(),
        })
        .collect())
}

fn baseline<'a>(
    plan: &ForecastCampaignPlan,
    before: Option<ReportFactPeriod>,
    today: NaiveDate,
    samples: &'a [FactSample],
) -> Option<&'a FactSample> {
    samples
        .iter()
        .filter(|sample| {
            let period = sample.period;
            sample.scope.source == ReportFactSource::Direct
                && sample.report_id.is_some()
                && sample.complete_through >= period.end
                && period.start <= period.end
                && period.end < today
                && period.end < plan.period.start
                && before.map_or_else(
                    || period.end - period.start == plan.period.end - plan.period.start,
                    |before| period == before,
                )
                && context::belongs_to(plan, sample)
                && context::comparable_spend(plan, sample)
        })
        .max_by_key(|sample| (sample.period.end, sample.checked_at, sample.report_id))
}

fn projection<'a>(
    plan: &ForecastCampaignPlan,
    direct: &FactSample,
    budget: Decimal,
    samples: impl Iterator<Item = &'a FactSample>,
) -> Vec<CampaignForecastMetric> {
    let report_id = direct.report_id;
    let selected = std::iter::once(direct.clone())
        .chain(
            samples
                .filter(|sample| {
                    sample.period == direct.period
                        && sample.report_id == report_id
                        && sample.scope.source == ReportFactSource::Business
                        && context::belongs_to(plan, sample)
                })
                .cloned(),
        )
        .collect();
    let before = forecasting_baseline::select(direct.period, selected).before;
    let params = Parameters {
        cpc: before.cpc,
        ctr: before.ctr,
        cpl: before.cpl,
        cpa: before.cpa,
        ..Parameters::default()
    };
    let values = project_values(
        &params,
        budget.to_f64(),
        None,
        Window {
            current: false,
            completed: false,
        },
    );
    [
        (Metric::AdSpend, values.spend),
        (Metric::AdImpressions, values.impressions),
        (Metric::PaidClicks, values.clicks),
        (Metric::QualifiedLeads, values.leads),
        (Metric::PaidOrders, values.sales),
    ]
    .into_iter()
    .filter_map(|(metric, value)| {
        Some(CampaignForecastMetric {
            metric,
            unit: metric.unit(&plan.currency),
            value: Decimal::from_f64(value?)?.round_dp(2).normalize(),
        })
    })
    .collect()
}

#[utoipa::path(get, path = "/api/projects/{id}/forecast/campaign-locks", tag = "forecasting",
    params(("id" = Uuid, Path), CampaignForecastQuery),
    responses((status = 200, body = CampaignForecasts), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_campaign_forecasts(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Query(query): Query<CampaignForecastQuery>,
) -> ApiResult<Json<CampaignForecasts>> {
    let product = query.product_id;
    require_scope(&state, &user, project, product).await?;
    let ((campaigns, result), locks) = tokio::try_join!(
        candidate(&state, &user, project, product, query.campaign_id),
        async {
            Ok::<_, ApiError>(store::campaign_locks(&state.pool, user.id, project, product).await?)
        },
    )?;
    let (candidate, block) = match result {
        Ok(snapshot) => {
            let revision = super::product_search_plan::revision(&snapshot);
            (Some(CampaignForecastCandidate { snapshot, revision }), None)
        }
        Err(block) => (None, Some(block)),
    };
    Ok(Json(CampaignForecasts {
        block,
        campaigns,
        candidate,
        locks: locks.into_iter().map(decode).collect::<ApiResult<_>>()?,
    }))
}

#[utoipa::path(post, path = "/api/projects/{id}/forecast/campaign-locks", tag = "forecasting",
    params(("id" = Uuid, Path), CampaignForecastQuery), request_body = CampaignForecastInput,
    responses((status = 200, body = CampaignForecastLock), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn lock_campaign_forecast(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Query(query): Query<CampaignForecastQuery>,
    Json(input): Json<CampaignForecastInput>,
) -> ApiResult<Json<CampaignForecastLock>> {
    let product = query.product_id;
    require_scope(&state, &user, project, product).await?;
    let existing = store::campaign_locks(&state.pool, user.id, project, product).await?;
    if let Some(row) = existing.into_iter().find(|row| {
        row.approved_plan_version_id == input.plan_id && row.campaign_id == input.campaign_id
    }) {
        let saved = decode(row)?;
        if super::product_search_plan::revision(&saved.snapshot) == input.revision {
            return Ok(Json(saved));
        }
        return Err(ApiError::validation(
            "forecast",
            "Для этой кампании и версии плана прогноз уже зафиксирован.",
        ));
    }
    let snapshot = candidate(&state, &user, project, product, Some(input.campaign_id))
        .await?
        .1
        .map_err(|_| {
            ApiError::validation(
                "forecast",
                "Проверьте выбранный план, кампанию и исходный отчёт до начала периода.",
            )
        })?;
    if (snapshot.plan_id, snapshot.campaign_id) != (input.plan_id, input.campaign_id)
        || super::product_search_plan::revision(&snapshot) != input.revision
    {
        return Err(ApiError::validation(
            "forecast",
            "Выбранный план, кампания или исходный отчёт изменились.",
        ));
    }
    let json =
        serde_json::to_value(&snapshot).map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = store::insert_campaign_lock(
        &state.pool,
        project,
        NewCampaignLock {
            product,
            plan: snapshot.plan_id,
            campaign: snapshot.campaign_id,
            start: snapshot.period.start,
            end: snapshot.period.end,
            snapshot: &json,
        },
    )
    .await?
    .ok_or_else(|| {
        ApiError::validation("forecast", "Прогноз можно зафиксировать до начала периода.")
    })?;
    let saved = decode(row)?;
    if super::product_search_plan::revision(&saved.snapshot) != input.revision {
        return Err(ApiError::validation(
            "forecast",
            "Для этой кампании и версии плана прогноз уже зафиксирован.",
        ));
    }
    Ok(Json(saved))
}

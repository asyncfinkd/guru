//! Historical goal conditions captured by an explicit approved-plan selection.
use chrono::{DateTime, Utc};
use guru_db::forecast_periods::{GoalBinding, GoalBindingInput};
use guru_domain::{
    forecasting_pace::ForecastGoalSchedule,
    product_goal::{Metric, Mode},
    report_page_facts::{ReportFactPeriod, ReportFactScope, ReportFactSource},
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    forecast_campaign_lock::ForecastSnapshotGoal, forecast_plan_context::ForecastCampaignPlan,
};
use crate::{
    AppState,
    error::{ApiError, ApiResult},
    extract::CurrentUser,
};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GoalBindingSnapshot {
    pub scope: ReportFactScope,
    pub period: ReportFactPeriod,
    pub goal: ForecastSnapshotGoal,
    pub description: Option<String>,
    pub budget: Option<Decimal>,
    pub allowed_cost: Option<Decimal>,
    pub planned_sales: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SavedGoalBinding {
    pub plan_id: Uuid,
    pub campaign_id: Uuid,
    pub selected_at: DateTime<Utc>,
    pub snapshot: GoalBindingSnapshot,
}

pub(super) fn decode(row: GoalBinding) -> ApiResult<SavedGoalBinding> {
    Ok(SavedGoalBinding {
        plan_id: row.plan_id,
        campaign_id: row.campaign_id,
        selected_at: row.selected_at,
        snapshot: serde_json::from_value(row.snapshot)
            .map_err(|_| ApiError::Internal("invalid saved goal binding".into()))?,
    })
}

pub(super) async fn capture(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    plan: &ForecastCampaignPlan,
) -> ApiResult<Option<GoalBindingInput>> {
    let Some(campaign) = &plan.campaign else {
        return Ok(None);
    };
    let scope = ReportFactScope {
        product_id: product,
        page_key: plan.page_key.clone(),
        page_name: plan.page_name.clone(),
        page_url: plan.page_url.clone(),
        source: ReportFactSource::Direct,
        tool: plan.tool,
        source_id: campaign.id.to_string(),
        campaign_id: Some(campaign.external_id.clone()),
        account: Some(campaign.account.clone()),
    };
    let snapshot = match product {
        Some(product) => {
            let Some(row) =
                guru_db::product_goal::get(&state.pool, user.id, project, product).await?
            else {
                return Ok(None);
            };
            let goal = super::product_goal::domain_of(Some(&row));
            let Some(schedule) = ForecastGoalSchedule::from_product(&goal, row.row.version)
                .filter(|schedule| schedule.period == plan.period)
            else {
                return Ok(None);
            };
            GoalBindingSnapshot {
                scope,
                period: plan.period,
                goal: ForecastSnapshotGoal {
                    company_goal_id: None,
                    version: schedule.version,
                    metric: Some(
                        guru_domain::forecasting::product_goal_metric(schedule.metric).into(),
                    ),
                    target: Some(schedule.total),
                    deadline: Some(schedule.period.end),
                    schedule: Some(schedule),
                },
                description: goal.detail.description,
                budget: goal.budget,
                allowed_cost: goal.detail.allowed_cost,
                planned_sales: goal.planned_sales,
            }
        }
        None => {
            let Some(row) = guru_db::goals::list(&state.pool, user.id, project)
                .await?
                .into_iter()
                .find(|row| row.is_primary && row.archived_at.is_none())
            else {
                return Ok(None);
            };
            let goal = super::goals::fields_of(&row);
            let Some(metric) = goal.metric else {
                return Ok(None);
            };
            let Some(target) = goal.target_value else {
                return Ok(None);
            };
            if goal.deadline != Some(plan.period.end) {
                return Ok(None);
            }
            // Company goals have a deadline and a total, not a weekly interval rule.
            let schedule = Metric::from_key(metric.key()).map(|metric| ForecastGoalSchedule {
                version: row.version,
                metric,
                mode: Mode::Range,
                period: plan.period,
                minimum: target,
                total: target,
                interval_days: None,
                intervals: 1,
                budget: goal.budget,
            });
            GoalBindingSnapshot {
                scope,
                period: plan.period,
                goal: ForecastSnapshotGoal {
                    company_goal_id: Some(row.id),
                    version: row.version,
                    metric: Some(metric.into()),
                    target: Some(target),
                    deadline: goal.deadline,
                    schedule,
                },
                description: goal.description,
                budget: goal.budget,
                allowed_cost: goal.allowed_cost,
                planned_sales: None,
            }
        }
    };
    Ok(Some(GoalBindingInput {
        plan_id: plan.version,
        campaign_id: campaign.id,
        goal_id: product
            .or(snapshot.goal.company_goal_id)
            .ok_or_else(|| ApiError::Internal("goal binding has no identity".into()))?,
        product_goal: product.is_some(),
        goal_version: snapshot.goal.version,
        snapshot: serde_json::to_value(snapshot)
            .map_err(|_| ApiError::Internal("goal binding encoding".into()))?,
    }))
}

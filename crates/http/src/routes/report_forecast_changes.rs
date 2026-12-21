//! Explicit links between a frozen campaign forecast and the existing Gate 4 change journal.
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::NaiveDate;
use guru_db::evaluation_plans::IterationRow;
use guru_domain::report_page_facts::ReportFactMetric as Metric;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::forecast_campaign_lock::{self, CampaignForecastLock};
use crate::{
    AppState,
    error::{ApiError, ApiResult, ErrorBody},
    extract::CurrentUser,
};

#[derive(Debug, Serialize, ToSchema)]
pub struct ForecastReportChange {
    pub id: Uuid,
    pub change_date: NaiveDate,
    pub check_date: Option<NaiveDate>,
    pub metric: String,
    pub status: String,
    pub after: String,
    pub outcome: String,
    pub linked: bool,
}

fn eligible(lock: &CampaignForecastLock, change: &IterationRow) -> bool {
    let snapshot = &lock.snapshot;
    if guru_domain::passport_metrics::control_day(lock.locked_at) >= snapshot.period.start
        || change.campaign_id != Some(snapshot.campaign_id)
        || change.product_id != snapshot.scope.product_id
        || change.change_date < snapshot.period.start
        || change.change_date > snapshot.period.end
    {
        return false;
    }
    let has = |metric| snapshot.values.iter().any(|row| row.metric == metric);
    match change.target_metric.as_deref() {
        Some("leads") => has(Metric::QualifiedLeads),
        Some("spend") => has(Metric::AdSpend),
        Some("cpa") => has(Metric::AdSpend) && has(Metric::PaidOrders),
        Some("cpl") => has(Metric::AdSpend) && has(Metric::QualifiedLeads),
        Some("ctr") => has(Metric::AdImpressions) && has(Metric::PaidClicks),
        Some("cr") => has(Metric::PaidClicks) && has(Metric::DirectConversions),
        _ => false,
    }
}

pub(super) fn choices(
    lock: &CampaignForecastLock,
    changes: &[IterationRow],
    links: &[(Uuid, Uuid)],
) -> Vec<ForecastReportChange> {
    changes
        .iter()
        .filter(|change| eligible(lock, change))
        .filter_map(|change| {
            let linked = links
                .iter()
                .find(|(_, id)| *id == change.id)
                .map(|(forecast, _)| *forecast);
            if linked.is_some_and(|id| id != lock.id) {
                return None;
            }
            Some(ForecastReportChange {
                id: change.id,
                change_date: change.change_date,
                check_date: change.check_date,
                metric: change.target_metric.clone()?,
                status: change.status.clone(),
                after: change.after.clone(),
                outcome: change.outcome.clone(),
                linked: linked.is_some(),
            })
        })
        .collect()
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LinkForecastChange {
    pub product_id: Option<Uuid>,
    pub forecast_id: Uuid,
    pub iteration_id: Uuid,
}

#[utoipa::path(post, path="/api/projects/{id}/report/forecast-changes", tag="reports", params(("id"=Uuid,Path)), request_body=LinkForecastChange, responses((status=204),(status=401,body=ErrorBody),(status=404,body=ErrorBody),(status=422,body=ErrorBody)))]
pub async fn link_forecast_change(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Json(input): Json<LinkForecastChange>,
) -> ApiResult<StatusCode> {
    super::starting_point::require_project(&state, &user, project).await?;
    let (locks, changes) = tokio::try_join!(
        guru_db::forecast_learning::campaign_locks(&state.pool, user.id, project, input.product_id),
        guru_db::evaluation_plans::iterations(&state.pool, user.id, project),
    )?;
    let lock = locks
        .into_iter()
        .find(|row| row.id == input.forecast_id)
        .ok_or(ApiError::NotFound)
        .and_then(forecast_campaign_lock::decode)?;
    let change = changes
        .iter()
        .find(|row| row.id == input.iteration_id)
        .ok_or(ApiError::NotFound)?;
    if !eligible(&lock, change) {
        return Err(ApiError::validation(
            "iteration_id",
            "Изменение не соответствует кампании, периоду или показателю прогноза.",
        ));
    }
    if !guru_db::forecast_periods::link_report_change(
        &state.pool,
        user.id,
        project,
        lock.id,
        change.id,
    )
    .await?
    {
        return Err(ApiError::validation(
            "iteration_id",
            "Изменение уже связано с другой версией прогноза.",
        ));
    }
    Ok(StatusCode::NO_CONTENT)
}

//! Gate 1 research and observed decision/return timing from the existing business revisions.
use std::collections::BTreeSet;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::HeaderMap,
    routing::get,
};
use guru_domain::{
    customer_lifecycle::{
        self as domain, LifecycleForecast, LifecycleMeasurement, LifecycleRecord, LifecycleResearch,
    },
    evaluation_business::BusinessLead,
    evaluation_tools::Tool,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{product_strategy::require_product, starting_point::require_project};
use crate::{
    AppState,
    error::{ApiError, ApiResult, ErrorBody},
    extract::{CurrentUser, if_match_version},
};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/customer-lifecycle",
        get(get_lifecycle).put(save_lifecycle),
    )
}

#[derive(Debug, Deserialize)]
pub struct LifecycleScope {
    pub product_id: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LifecycleChoice {
    pub id: Uuid,
    pub name: String,
    pub behavior: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LifecycleEntry {
    pub research: LifecycleResearch,
    pub version: i64,
    pub measurements: Vec<LifecycleMeasurement>,
    pub forecast: Option<LifecycleForecast>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LifecycleView {
    pub entries: Vec<LifecycleEntry>,
    pub segments: Vec<LifecycleChoice>,
    pub jobs: Vec<LifecycleChoice>,
}

pub(super) async fn scope_choices(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    complete_only: bool,
) -> ApiResult<(Vec<LifecycleChoice>, Vec<LifecycleChoice>)> {
    require_project(state, user, project).await?;
    if let Some(product) = product {
        require_product(state, user, project, product).await?;
    }
    let rows = guru_db::segments::list(&state.pool, user.id, project).await?;
    let active: Vec<_> = rows
        .into_iter()
        .filter(|row| row.archived_at.is_none())
        .collect();
    let ids: Vec<_> = active.iter().map(|row| row.id).collect();
    let mut selected = ids.clone();
    let mut jobs = Vec::new();
    if let Some(product) = product {
        let selection = guru_db::product_strategy::selections(&state.pool, user.id, project)
            .await?
            .into_iter()
            .find(|row| row.product_id == product)
            .and_then(|row| row.segment_ids);
        selected = guru_domain::product::resolve_segments(&ids, selection.as_deref());
        jobs = guru_db::jtbd::list(&state.pool, user.id, project, product)
            .await?
            .unwrap_or_default()
            .into_iter()
            .filter(|row| !complete_only || super::jtbd::domain_of(row).is_complete())
            .map(|row| LifecycleChoice {
                id: row.id,
                name: super::jtbd::domain_of(&row).sentence(true),
                behavior: None,
            })
            .collect();
    }
    let segments = active
        .into_iter()
        .filter(|row| selected.contains(&row.id))
        .filter(|row| {
            !complete_only
                || row
                    .unified
                    .as_ref()
                    .is_some_and(|text| !text.trim().is_empty())
        })
        .map(|row| LifecycleChoice {
            id: row.id,
            name: row.name.or(row.unified).unwrap_or_default(),
            behavior: row.behavior,
        })
        .collect();
    Ok((segments, jobs))
}

async fn linked_records(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
) -> ApiResult<Vec<LifecycleRecord>> {
    let revisions = guru_db::evaluation_business::latest(&state.pool, user.id, project).await?;
    let mut rows = Vec::new();
    let mut relevant = BTreeSet::new();
    for revision in revisions {
        let lead: BusinessLead = serde_json::from_value(revision.lead.0)
            .map_err(|error| ApiError::Internal(error.to_string()))?;
        let context: super::evaluation_business::BusinessContext =
            serde_json::from_value(revision.context.0)
                .map_err(|error| ApiError::Internal(error.to_string()))?;
        let Ok(time_zone) = context.time_zone.parse::<chrono_tz::Tz>() else {
            continue;
        };
        let Some(mut record) = lead.lifecycle_record(product, &context.currency, time_zone) else {
            continue;
        };
        if product.is_none() || context.product_id == product || !record.orders.is_empty() {
            relevant.insert(record.link.anonymous_id.clone());
        }
        if product.is_some() && context.product_id != product {
            record.lead_date = None;
            record.customer_cost_scope_complete = false;
            if record.orders.is_empty() && record.scope_complete {
                record.pending = false;
            }
        }
        rows.push(record);
    }
    Ok(rows
        .into_iter()
        .filter(|row| relevant.contains(&row.link.anonymous_id))
        .collect())
}

pub(super) async fn advice(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    tool: Tool,
    today: chrono::NaiveDate,
) -> ApiResult<Option<domain::LifecycleAdvice>> {
    let entries = entries(state, user, project, product).await?;
    if entries.len() != 1 {
        return Ok(None);
    }
    let entry = &entries[0];
    let (segments, jobs) = scope_choices(state, user, project, product, false).await?;
    if !segments
        .iter()
        .any(|segment| segment.id == entry.research.segment_id)
        || entry
            .research
            .jtbd_id
            .is_some_and(|id| !jobs.iter().any(|job| job.id == id))
    {
        return Ok(None);
    }
    let measurement = entry
        .measurements
        .iter()
        .find(|measurement| measurement.channel == tool);
    Ok(Some(domain::advise(&entry.research, measurement, today)))
}

pub(super) async fn entries(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
) -> ApiResult<Vec<LifecycleEntry>> {
    let rows = guru_db::customer_lifecycle::list(&state.pool, user.id, project, product).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let records = linked_records(state, user, project, product).await?;
    let today = super::forecasting::today();
    rows.into_iter()
        .map(|row| {
            let research: LifecycleResearch = serde_json::from_value(row.research.0)
                .map_err(|error| ApiError::Internal(error.to_string()))?;
            let channels: BTreeSet<Tool> = records
                .iter()
                .filter(|record| record.link.segment_id == research.segment_id)
                .map(|record| record.link.first_channel)
                .collect();
            let measurements = channels
                .into_iter()
                .map(|channel| domain::measure(&records, &research, channel, today))
                .filter(|measurement| measurement.linked_customers > 0)
                .collect();
            Ok(LifecycleEntry {
                forecast: domain::forecast(&research),
                research,
                version: row.version,
                measurements,
            })
        })
        .collect()
}

async fn view(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
) -> ApiResult<LifecycleView> {
    let (segments, jobs) = scope_choices(state, user, project, product, false).await?;
    Ok(LifecycleView {
        entries: entries(state, user, project, product).await?,
        segments,
        jobs,
    })
}

#[utoipa::path(get,path="/api/projects/{id}/customer-lifecycle",tag="analytics",params(("id"=Uuid,Path),("product_id"=Option<Uuid>,Query)),responses((status=200,body=LifecycleView),(status=401,body=ErrorBody),(status=404,body=ErrorBody)))]
pub async fn get_lifecycle(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Query(scope): Query<LifecycleScope>,
) -> ApiResult<Json<LifecycleView>> {
    Ok(Json(view(&state, &user, project, scope.product_id).await?))
}

#[utoipa::path(put,path="/api/projects/{id}/customer-lifecycle",tag="analytics",params(("id"=Uuid,Path),("product_id"=Option<Uuid>,Query),("If-Match"=String,Header)),request_body=LifecycleResearch,responses((status=200,body=LifecycleView),(status=404,body=ErrorBody),(status=409,body=ErrorBody),(status=422,body=ErrorBody)))]
pub async fn save_lifecycle(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Query(scope): Query<LifecycleScope>,
    headers: HeaderMap,
    Json(input): Json<LifecycleResearch>,
) -> ApiResult<Json<LifecycleView>> {
    let (segments, jobs) = scope_choices(&state, &user, project, scope.product_id, false).await?;
    if !input.valid(super::forecasting::today())
        || !segments.iter().any(|choice| choice.id == input.segment_id)
        || input
            .jtbd_id
            .is_some_and(|id| !jobs.iter().any(|choice| choice.id == id))
    {
        return Err(ApiError::validation(
            "research",
            "Проверьте сегмент, JTBD, источник, периоды и сценарии.",
        ));
    }
    let expected = if_match_version(&headers)?;
    let value =
        serde_json::to_value(&input).map_err(|error| ApiError::Internal(error.to_string()))?;
    let result = guru_db::customer_lifecycle::save(
        &state.pool,
        user.id,
        guru_db::customer_lifecycle::ResearchWrite {
            project,
            product: scope.product_id,
            segment: input.segment_id,
            jtbd: input.jtbd_id,
            research: &value,
            expected,
        },
    )
    .await?;
    if result.is_none() {
        let current =
            guru_db::customer_lifecycle::list(&state.pool, user.id, project, scope.product_id)
                .await?
                .into_iter()
                .find(|row| {
                    serde_json::from_value::<LifecycleResearch>(row.research.0.clone()).is_ok_and(
                        |research| {
                            research.segment_id == input.segment_id
                                && research.jtbd_id == input.jtbd_id
                        },
                    )
                });
        return Err(ApiError::Conflict(
            serde_json::json!({"version": current.as_ref().map_or(0, |row| row.version), "research": current.map(|row| row.research.0)}),
        ));
    }
    Ok(Json(view(&state, &user, project, scope.product_id).await?))
}

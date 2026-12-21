//! Gate 1 market source used directly by the Gate 5 forecast.
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use guru_domain::market::MarketAssessment;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{product_strategy::require_product, starting_point::require_project};
use crate::{
    AppState,
    error::{ApiError, ApiResult, ErrorBody},
    extract::CurrentUser,
};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/market-assessment",
        get(get_market).put(save_market),
    )
}

#[derive(Deserialize)]
pub struct Scope {
    product_id: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MarketView {
    pub assessment: Option<MarketAssessment>,
}

pub(crate) async fn assessment(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
) -> ApiResult<Option<MarketAssessment>> {
    let value = guru_db::market_assessments::get(&state.pool, user.id, project, product).await?;
    value
        .map(serde_json::from_value)
        .transpose()
        .map_err(|e| ApiError::Internal(e.to_string()))
}

async fn require_scope(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
) -> ApiResult<()> {
    require_project(state, user, project).await?;
    if let Some(product) = product {
        require_product(state, user, project, product).await?;
    }
    Ok(())
}

#[utoipa::path(get, path = "/api/projects/{id}/market-assessment", tag = "analytics", params(("id" = Uuid, Path), ("product_id" = Option<Uuid>, Query)), responses((status = 200, body = MarketView), (status = 404, body = ErrorBody)))]
pub async fn get_market(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Query(scope): Query<Scope>,
) -> ApiResult<Json<MarketView>> {
    require_scope(&state, &user, project, scope.product_id).await?;
    Ok(Json(MarketView {
        assessment: assessment(&state, &user, project, scope.product_id).await?,
    }))
}

#[utoipa::path(put, path = "/api/projects/{id}/market-assessment", tag = "analytics", params(("id" = Uuid, Path), ("product_id" = Option<Uuid>, Query)), request_body = MarketAssessment, responses((status = 200, body = MarketView), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn save_market(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Query(scope): Query<Scope>,
    Json(input): Json<MarketAssessment>,
) -> ApiResult<Json<MarketView>> {
    require_scope(&state, &user, project, scope.product_id).await?;
    if !input.valid() {
        return Err(ApiError::validation(
            "assessment",
            "Проверьте границы рынка, источники, период и диапазоны значений.",
        ));
    }
    let value = serde_json::to_value(&input).map_err(|e| ApiError::Internal(e.to_string()))?;
    if !guru_db::market_assessments::save(&state.pool, user.id, project, scope.product_id, &value)
        .await?
    {
        return Err(ApiError::NotFound);
    }
    Ok(Json(MarketView {
        assessment: Some(input),
    }))
}

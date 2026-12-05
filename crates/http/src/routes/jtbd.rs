//! Gate 0 «Продукт, сегмент и задача клиента · Продукт/Услуга» → JTBD.
//! Rules: docs/domain/01-gates-0-2.md «Продукт, сегмент и задача клиента · Продукт/Услуга».

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, patch};
use axum::{Json, Router};
use guru_db::jtbd::{CreateOutcome, JtbdRow, JtbdValues, UpdateOutcome};
use guru_domain::product::{self, Jtbd};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::starting_point::{conflict, text_error};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/products/{product_id}/jtbd",
            get(list_jtbd).post(create_jtbd),
        )
        .route(
            "/projects/{id}/jtbd/{jtbd_id}",
            patch(update_jtbd).delete(delete_jtbd),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductJtbd {
    pub id: Uuid,
    pub product_id: Uuid,
    /// «В какой ситуации».
    pub situation: Option<String>,
    /// «Какой клиент хочет».
    pub desired_action: Option<String>,
    /// «Получить результат».
    pub result: Option<String>,
    /// «Единая формулировка JTBD», «…» for missing parts.
    pub sentence: String,
    /// Send it back in `If-Match`.
    pub version: i64,
}

pub(crate) fn domain_of(r: &JtbdRow) -> Jtbd {
    Jtbd {
        situation: r.situation.clone(),
        desired_action: r.desired_action.clone(),
        result: r.result.clone(),
    }
}

impl From<JtbdRow> for ProductJtbd {
    fn from(r: JtbdRow) -> Self {
        ProductJtbd {
            sentence: domain_of(&r).sentence(true),
            id: r.id,
            product_id: r.product_id,
            situation: r.situation,
            desired_action: r.desired_action,
            result: r.result,
            version: r.version,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct JtbdRequest {
    pub situation: Option<String>,
    pub desired_action: Option<String>,
    pub result: Option<String>,
}

#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/jtbd", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = [ProductJtbd]), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn list_jtbd(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<Vec<ProductJtbd>>> {
    let rows = guru_db::jtbd::list(&state.pool, user.id, project_id, product_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

/// «+ Добавить JTBD»: an empty JTBD. 422 `jtbd` at the limit (4).
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/jtbd", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 201, body = ProductJtbd), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn create_jtbd(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<(StatusCode, Json<ProductJtbd>)> {
    match guru_db::jtbd::create(
        &state.pool,
        user.id,
        project_id,
        product_id,
        product::can_add_jtbd,
    )
    .await?
    {
        CreateOutcome::Created(row) => Ok((StatusCode::CREATED, Json((*row).into()))),
        CreateOutcome::LimitReached => Err(ApiError::validation("jtbd", "Лимит: 4 JTBD.")),
        CreateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

/// Replace a JTBD. Requires `If-Match`.
#[utoipa::path(patch, path = "/api/projects/{id}/jtbd/{jtbd_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("jtbd_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version")),
    request_body = JtbdRequest,
    responses((status = 200, body = ProductJtbd), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn update_jtbd(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, jtbd_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<JtbdRequest>,
) -> ApiResult<Json<ProductJtbd>> {
    let expected = if_match_version(&headers)?;
    let j = product::validate_jtbd(Jtbd {
        situation: req.situation,
        desired_action: req.desired_action,
        result: req.result,
    })
    .map_err(|(field, e)| text_error(field, e))?;
    let values = JtbdValues {
        situation: j.situation.as_deref(),
        desired_action: j.desired_action.as_deref(),
        result: j.result.as_deref(),
    };
    match guru_db::jtbd::update(&state.pool, user.id, project_id, jtbd_id, expected, values).await?
    {
        UpdateOutcome::Updated(row) => Ok(Json((*row).into())),
        UpdateOutcome::VersionMismatch(current) => Err(conflict(ProductJtbd::from(*current))),
        UpdateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

/// «×»: delete a JTBD.
#[utoipa::path(delete, path = "/api/projects/{id}/jtbd/{jtbd_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("jtbd_id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
pub async fn delete_jtbd(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, jtbd_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    if guru_db::jtbd::delete(&state.pool, user.id, project_id, jtbd_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

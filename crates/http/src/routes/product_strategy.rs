//! Gate 0 «Продукт, сегмент и задача клиента · Продукт/Услуга» → segments chosen for the product and the
//! product's positioning. Rules: docs/domain/01-gates-0-2.md «Продукт, сегмент и задача клиента · Продукт/Услуга».

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use guru_db::positioning::PositioningValues;
use guru_db::product_strategy::{ProductPositioningRow, SaveOutcome, SelectionRow, UspValues};
use guru_domain::{positioning as positioning_domain, product, usp as usp_domain};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::positioning::{CompanyPositioning, PositioningRequest};
use crate::routes::starting_point::{conflict, text_error};
use crate::routes::usp::{CompanyUsp, UspRequest};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/products/{product_id}/segments",
            get(get_product_segments).put(save_product_segments),
        )
        .route(
            "/projects/{id}/products/{product_id}/positioning",
            get(get_product_positioning)
                .put(save_product_positioning)
                .delete(delete_product_positioning),
        )
        .route(
            "/projects/{id}/products/{product_id}/usp",
            get(get_product_usp)
                .put(save_product_usp)
                .delete(delete_product_usp),
        )
}

pub(crate) async fn require_product(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    product_id: Uuid,
) -> ApiResult<()> {
    if guru_db::product_strategy::product_exists(&state.pool, user.id, project_id, product_id)
        .await?
    {
        Ok(())
    } else {
        Err(ApiError::NotFound)
    }
}

async fn active_segment_ids(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
) -> ApiResult<Vec<Uuid>> {
    Ok(guru_db::segments::list(&state.pool, user.id, project_id)
        .await?
        .into_iter()
        .filter(|s| s.archived_at.is_none())
        .map(|s| s.id)
        .collect())
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductSegments {
    /// `true` = «Все сегменты».
    pub all: bool,
    /// Active company segments the product uses, in company order.
    pub segment_ids: Vec<Uuid>,
    /// 0 when never saved. Send it back in `If-Match`.
    pub version: i64,
}

fn segments_of(active: &[Uuid], row: Option<&SelectionRow>) -> ProductSegments {
    let chosen = row.and_then(|r| r.segment_ids.as_deref());
    ProductSegments {
        all: chosen.is_none(),
        segment_ids: product::resolve_segments(active, chosen),
        version: row.map_or(0, |r| r.version),
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductSegmentsRequest {
    /// The checked company segments; every active one = «Все сегменты». `null` = «Все сегменты».
    pub segment_ids: Option<Vec<Uuid>>,
}

#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/segments", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductSegments), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_segments(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductSegments>> {
    require_product(&state, &user, project_id, product_id).await?;
    let active = active_segment_ids(&state, &user, project_id).await?;
    let row =
        guru_db::product_strategy::selection(&state.pool, user.id, project_id, product_id).await?;
    Ok(Json(segments_of(&active, row.as_ref())))
}

/// «Изменить выбор». Requires `If-Match` (0 for the first save). 422 `segment_ids` when none is chosen.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/segments", tag = "starting-point",
    request_body = ProductSegmentsRequest,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version (0 if never saved)")),
    responses((status = 200, body = ProductSegments), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn save_product_segments(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<ProductSegmentsRequest>,
) -> ApiResult<Json<ProductSegments>> {
    let expected = if_match_version(&headers)?;
    require_product(&state, &user, project_id, product_id).await?;
    let active = active_segment_ids(&state, &user, project_id).await?;
    let chosen = match req.segment_ids {
        None => None,
        Some(ids) => product::normalize_selection(&active, &ids).map_err(|e| {
            ApiError::validation(
                "segment_ids",
                match e {
                    product::SelectionError::Empty => "Выберите хотя бы один сегмент.",
                    product::SelectionError::Unknown => "Сегмент не найден. Обновите страницу.",
                },
            )
        })?,
    };
    match guru_db::product_strategy::save_selection(
        &state.pool,
        user.id,
        project_id,
        product_id,
        expected,
        chosen.as_deref(),
    )
    .await?
    {
        SaveOutcome::Saved(row) => Ok(Json(segments_of(&active, Some(&row)))),
        SaveOutcome::VersionMismatch(current) => {
            Err(conflict(segments_of(&active, current.as_ref())))
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductPositioning {
    /// The product's own positioning; `null` = inherits the company's («Унаследовано: Весь проект»).
    pub own: Option<CompanyPositioning>,
    /// The company positioning, shown when inherited and copied by «Переопределить для продукта».
    pub company: CompanyPositioning,
}

fn own_of(row: Option<ProductPositioningRow>) -> Option<CompanyPositioning> {
    row.map(|r| Some(r.as_positioning()).into())
}

#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/positioning", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductPositioning), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_positioning(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductPositioning>> {
    require_product(&state, &user, project_id, product_id).await?;
    let own = guru_db::product_strategy::positioning(&state.pool, user.id, project_id, product_id)
        .await?;
    let company = guru_db::positioning::get(&state.pool, user.id, project_id).await?;
    Ok(Json(ProductPositioning {
        own: own_of(own),
        company: company.into(),
    }))
}

/// Save the product's own positioning. Requires `If-Match` (0 creates it). Conflict details carry the own record.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/positioning", tag = "starting-point",
    request_body = PositioningRequest,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version (0 if none)")),
    responses((status = 200, body = CompanyPositioning), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn save_product_positioning(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<PositioningRequest>,
) -> ApiResult<Json<CompanyPositioning>> {
    let expected = if_match_version(&headers)?;
    require_product(&state, &user, project_id, product_id).await?;
    let p = positioning_domain::validate(positioning_domain::Positioning {
        category: req.category,
        key_difference: req.key_difference,
        basis: req.basis,
        unified: req.unified,
    })
    .map_err(|(field, e)| text_error(field, e))?;
    let values = PositioningValues {
        category: p.category.as_deref(),
        key_difference: p.key_difference.as_deref(),
        basis: p.basis.as_deref(),
        unified: p.unified.as_deref(),
    };
    match guru_db::product_strategy::save_positioning(
        &state.pool,
        user.id,
        project_id,
        product_id,
        expected,
        values,
    )
    .await?
    {
        SaveOutcome::Saved(row) => Ok(Json(Some(row.as_positioning()).into())),
        SaveOutcome::VersionMismatch(current) => Err(conflict(CompanyPositioning::from(
            current.map(|r| r.as_positioning()),
        ))),
    }
}

/// «×»: drop the product's own positioning; it inherits the company's again. Requires `If-Match`.
#[utoipa::path(delete, path = "/api/projects/{id}/products/{product_id}/positioning", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version")),
    responses((status = 204), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn delete_product_positioning(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    let expected = if_match_version(&headers)?;
    require_product(&state, &user, project_id, product_id).await?;
    if guru_db::product_strategy::delete_positioning(
        &state.pool,
        user.id,
        project_id,
        product_id,
        expected,
    )
    .await?
    {
        return Ok(StatusCode::NO_CONTENT);
    }
    match guru_db::product_strategy::positioning(&state.pool, user.id, project_id, product_id)
        .await?
    {
        Some(current) => Err(conflict(CompanyPositioning::from(Some(
            current.as_positioning(),
        )))),
        None => Err(ApiError::NotFound),
    }
}

/// The product's УТП (never inherited). `version` 0 = none yet.
#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/usp", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = CompanyUsp), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_usp(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<CompanyUsp>> {
    require_product(&state, &user, project_id, product_id).await?;
    let row = guru_db::product_strategy::usp(&state.pool, user.id, project_id, product_id).await?;
    Ok(Json(row.map(|r| r.as_usp()).into()))
}

/// Save the product's УТП. Requires `If-Match` (0 creates it).
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/usp", tag = "starting-point",
    request_body = UspRequest,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version (0 if none)")),
    responses((status = 200, body = CompanyUsp), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn save_product_usp(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<UspRequest>,
) -> ApiResult<Json<CompanyUsp>> {
    let expected = if_match_version(&headers)?;
    require_product(&state, &user, project_id, product_id).await?;
    let u = usp_domain::validate(usp_domain::Usp {
        client_gets: req.client_gets,
        client_change: req.client_change,
        uniqueness: req.uniqueness,
        strength: req.strength,
        unified: req.unified,
    })
    .map_err(|(field, e)| text_error(field, e))?;
    let values = UspValues {
        client_gets: u.client_gets.as_deref(),
        client_change: u.client_change.as_deref(),
        uniqueness: u.uniqueness.as_deref(),
        strength: u.strength.as_deref(),
        unified: u.unified.as_deref(),
    };
    match guru_db::product_strategy::save_usp(
        &state.pool,
        user.id,
        project_id,
        product_id,
        expected,
        values,
    )
    .await?
    {
        SaveOutcome::Saved(row) => Ok(Json(Some(row.as_usp()).into())),
        SaveOutcome::VersionMismatch(current) => {
            Err(conflict(CompanyUsp::from(current.map(|r| r.as_usp()))))
        }
    }
}

/// «×» «Удалить УТП»: drop the product's УТП. Requires `If-Match`.
#[utoipa::path(delete, path = "/api/projects/{id}/products/{product_id}/usp", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version")),
    responses((status = 204), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn delete_product_usp(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    let expected = if_match_version(&headers)?;
    require_product(&state, &user, project_id, product_id).await?;
    if guru_db::product_strategy::delete_usp(&state.pool, user.id, project_id, product_id, expected)
        .await?
    {
        return Ok(StatusCode::NO_CONTENT);
    }
    match guru_db::product_strategy::usp(&state.pool, user.id, project_id, product_id).await? {
        Some(current) => Err(conflict(CompanyUsp::from(Some(current.as_usp())))),
        None => Err(ApiError::NotFound),
    }
}

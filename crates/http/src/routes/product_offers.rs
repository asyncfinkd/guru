//! Gate 0 «Продукт, сегмент и задача клиента · Продукт/Услуга» → «Оффер и CTA · Продукт/Услуга».
//! Rules: docs/domain/01-gates-0-2.md «Продукт, сегмент и задача клиента · Продукт/Услуга».

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, patch};
use axum::{Json, Router};
use guru_db::product_offers::{CreateOutcome, OfferValues, ProductOfferRow, UpdateOutcome};
use guru_domain::{offer, product};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::{conflict, require_project, text_error};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/products/{product_id}/offers",
            get(list_product_offers).post(create_product_offer),
        )
        .route(
            "/projects/{id}/product-offers",
            get(list_project_product_offers),
        )
        .route(
            "/projects/{id}/product-offers/{offer_id}",
            patch(update_product_offer).delete(delete_product_offer),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductOffer {
    pub id: Uuid,
    pub product_id: Uuid,
    /// «Рациональное».
    pub rational: Option<String>,
    /// «Иррациональное».
    pub irrational: Option<String>,
    /// «Социальное».
    pub social: Option<String>,
    /// «Единый оффер».
    pub unified: Option<String>,
    /// «Основной CTA».
    pub cta_primary: Option<String>,
    /// «Вторичный CTA».
    pub cta_secondary: Option<String>,
    /// «Альтернативный CTA».
    pub cta_alternative: Option<String>,
    /// Send it back in `If-Match`.
    pub version: i64,
}

impl From<ProductOfferRow> for ProductOffer {
    fn from(r: ProductOfferRow) -> Self {
        ProductOffer {
            id: r.id,
            product_id: r.product_id,
            rational: r.rational,
            irrational: r.irrational,
            social: r.social,
            unified: r.unified,
            cta_primary: r.cta_primary,
            cta_secondary: r.cta_secondary,
            cta_alternative: r.cta_alternative,
            version: r.version,
        }
    }
}

pub(crate) fn fields_of(r: &ProductOfferRow) -> offer::OfferFields {
    offer::OfferFields {
        rational: r.rational.clone(),
        irrational: r.irrational.clone(),
        social: r.social.clone(),
        unified: r.unified.clone(),
        cta_primary: r.cta_primary.clone(),
        cta_secondary: r.cta_secondary.clone(),
        cta_alternative: r.cta_alternative.clone(),
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductOfferRequest {
    pub rational: Option<String>,
    pub irrational: Option<String>,
    pub social: Option<String>,
    pub unified: Option<String>,
    pub cta_primary: Option<String>,
    pub cta_secondary: Option<String>,
    pub cta_alternative: Option<String>,
}

#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/offers", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = [ProductOffer]), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn list_product_offers(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<Vec<ProductOffer>>> {
    require_product(&state, &user, project_id, product_id).await?;
    let rows = guru_db::product_offers::list_for_project(&state.pool, user.id, project_id).await?;
    Ok(Json(
        rows.into_iter()
            .filter(|r| r.product_id == product_id)
            .map(Into::into)
            .collect(),
    ))
}

/// Every product offer of the project (the «Из существующих» CTA choices), in creation order.
#[utoipa::path(get, path = "/api/projects/{id}/product-offers", tag = "starting-point",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = [ProductOffer]), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn list_project_product_offers(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<Vec<ProductOffer>>> {
    require_project(&state, &user, project_id).await?;
    let rows = guru_db::product_offers::list_for_project(&state.pool, user.id, project_id).await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

/// «+ Добавить оффер»: an empty offer. 422 `offers` at the limit (3).
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/offers", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 201, body = ProductOffer), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn create_product_offer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<(StatusCode, Json<ProductOffer>)> {
    match guru_db::product_offers::create(
        &state.pool,
        user.id,
        project_id,
        product_id,
        product::can_add_offer,
    )
    .await?
    {
        CreateOutcome::Created(row) => Ok((StatusCode::CREATED, Json((*row).into()))),
        CreateOutcome::LimitReached => Err(ApiError::validation("offers", "Лимит: 3 оффера.")),
        CreateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

/// Replace a product offer. Requires `If-Match`.
#[utoipa::path(patch, path = "/api/projects/{id}/product-offers/{offer_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("offer_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version")),
    request_body = ProductOfferRequest,
    responses((status = 200, body = ProductOffer), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn update_product_offer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, offer_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<ProductOfferRequest>,
) -> ApiResult<Json<ProductOffer>> {
    let expected = if_match_version(&headers)?;
    let o = offer::validate(offer::OfferFields {
        rational: req.rational,
        irrational: req.irrational,
        social: req.social,
        unified: req.unified,
        cta_primary: req.cta_primary,
        cta_secondary: req.cta_secondary,
        cta_alternative: req.cta_alternative,
    })
    .map_err(|(field, e)| text_error(field, e))?;
    let values = OfferValues {
        rational: o.rational.as_deref(),
        irrational: o.irrational.as_deref(),
        social: o.social.as_deref(),
        unified: o.unified.as_deref(),
        cta_primary: o.cta_primary.as_deref(),
        cta_secondary: o.cta_secondary.as_deref(),
        cta_alternative: o.cta_alternative.as_deref(),
    };
    match guru_db::product_offers::update(
        &state.pool,
        user.id,
        project_id,
        offer_id,
        expected,
        values,
    )
    .await?
    {
        UpdateOutcome::Updated(row) => Ok(Json((*row).into())),
        UpdateOutcome::VersionMismatch(current) => Err(conflict(ProductOffer::from(*current))),
        UpdateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

/// «×»: delete a product offer.
#[utoipa::path(delete, path = "/api/projects/{id}/product-offers/{offer_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("offer_id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
pub async fn delete_product_offer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, offer_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    if guru_db::product_offers::delete(&state.pool, user.id, project_id, offer_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

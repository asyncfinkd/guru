//! Gate 0 «Оффер и CTA · Компания». Rules: docs/domain/01-gates-0-2.md «Оффер и CTA · Компания».

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, patch};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::offers::{CreateOutcome, OfferRow, OfferValues, UpdateOutcome};
use guru_domain::offer::{self, OfferFields};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::starting_point::{conflict, require_project, text_error};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/offers", get(list_offers).post(create_offer))
        .route("/projects/{id}/offers/{offer_id}", patch(update_offer))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyOffer {
    pub id: Uuid,
    /// «Для сегмента»; may point to a deleted segment («Сегмент недоступен»).
    pub segment_id: Option<Uuid>,
    /// «Рациональное».
    pub rational: Option<String>,
    /// «Иррациональное».
    pub irrational: Option<String>,
    /// «Социальное».
    pub social: Option<String>,
    /// «Единый оффер компании».
    pub unified: Option<String>,
    /// «Основной CTA».
    pub cta_primary: Option<String>,
    /// «Вторичный CTA».
    pub cta_secondary: Option<String>,
    /// «Альтернативный CTA».
    pub cta_alternative: Option<String>,
    /// Send it back in `If-Match`.
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

impl From<OfferRow> for CompanyOffer {
    fn from(r: OfferRow) -> Self {
        CompanyOffer {
            id: r.id,
            segment_id: r.segment_id,
            rational: r.rational,
            irrational: r.irrational,
            social: r.social,
            unified: r.unified,
            cta_primary: r.cta_primary,
            cta_secondary: r.cta_secondary,
            cta_alternative: r.cta_alternative,
            version: r.version,
            updated_at: r.updated_at,
        }
    }
}

/// Domain view of a stored offer.
pub(crate) fn domain_of(r: &OfferRow) -> offer::Offer {
    offer::Offer {
        segment_id: r.segment_id,
        fields: OfferFields {
            rational: r.rational.clone(),
            irrational: r.irrational.clone(),
            social: r.social.clone(),
            unified: r.unified.clone(),
            cta_primary: r.cta_primary.clone(),
            cta_secondary: r.cta_secondary.clone(),
            cta_alternative: r.cta_alternative.clone(),
        },
    }
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct OfferRequest {
    pub segment_id: Option<Uuid>,
    pub rational: Option<String>,
    pub irrational: Option<String>,
    pub social: Option<String>,
    pub unified: Option<String>,
    pub cta_primary: Option<String>,
    pub cta_secondary: Option<String>,
    pub cta_alternative: Option<String>,
}

#[utoipa::path(get, path = "/api/projects/{id}/offers", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<CompanyOffer>), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn list_offers(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<Vec<CompanyOffer>>> {
    require_project(&state, &user, project_id).await?;
    let rows = guru_db::offers::list(&state.pool, user.id, project_id).await?;
    Ok(Json(rows.into_iter().map(CompanyOffer::from).collect()))
}

/// «+ Добавить оффер»: an empty offer. 422 `offers` when there are 5.
#[utoipa::path(post, path = "/api/projects/{id}/offers", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 201, body = CompanyOffer), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn create_offer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<(StatusCode, Json<CompanyOffer>)> {
    match guru_db::offers::create(&state.pool, user.id, project_id, offer::can_add).await? {
        CreateOutcome::Created(row) => Ok((StatusCode::CREATED, Json((*row).into()))),
        CreateOutcome::LimitReached => Err(ApiError::validation(
            "offers",
            "Максимум 5 активных офферов.",
        )),
        CreateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

/// Replace an offer. Requires `If-Match`. 422 `segment_id` when the segment is not an active one.
#[utoipa::path(patch, path = "/api/projects/{id}/offers/{offer_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("offer_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current offer version")),
    request_body = OfferRequest,
    responses((status = 200, body = CompanyOffer), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn update_offer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, offer_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<OfferRequest>,
) -> ApiResult<Json<CompanyOffer>> {
    let expected = if_match_version(&headers)?;
    let f = offer::validate(OfferFields {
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
        segment_id: req.segment_id,
        rational: f.rational.as_deref(),
        irrational: f.irrational.as_deref(),
        social: f.social.as_deref(),
        unified: f.unified.as_deref(),
        cta_primary: f.cta_primary.as_deref(),
        cta_secondary: f.cta_secondary.as_deref(),
        cta_alternative: f.cta_alternative.as_deref(),
    };
    match guru_db::offers::update(&state.pool, user.id, project_id, offer_id, expected, values)
        .await?
    {
        UpdateOutcome::Updated(row) => Ok(Json((*row).into())),
        UpdateOutcome::VersionMismatch(current) => Err(conflict(CompanyOffer::from(*current))),
        UpdateOutcome::SegmentUnavailable => Err(ApiError::validation(
            "segment_id",
            "Выберите активный сегмент.",
        )),
        UpdateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

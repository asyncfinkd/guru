//! Gate 0 «Цель бренда». Rules: docs/domain/01-gates-0-2.md «Цель бренда».

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::brand::{BrandPurposeRow, BrandPurposeValues, SaveOutcome};
use guru_domain::brand;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::starting_point::{conflict, require_project, text_error};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/brand-purpose",
        get(get_brand_purpose).put(save_brand_purpose),
    )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BrandPurpose {
    /// «Функциональная цель».
    pub functional: Option<String>,
    /// «Высшая цель».
    pub higher: Option<String>,
    /// «Единая формулировка цели бренда».
    pub unified: Option<String>,
    /// 0 when never saved. Send it back in `If-Match`.
    pub version: i64,
    pub updated_at: Option<DateTime<Utc>>,
}

impl From<Option<BrandPurposeRow>> for BrandPurpose {
    fn from(r: Option<BrandPurposeRow>) -> Self {
        match r {
            Some(r) => BrandPurpose {
                functional: r.functional,
                higher: r.higher,
                unified: r.unified,
                version: r.version,
                updated_at: Some(r.updated_at),
            },
            None => BrandPurpose {
                functional: None,
                higher: None,
                unified: None,
                version: 0,
                updated_at: None,
            },
        }
    }
}

/// Domain view of the stored brand purpose.
pub(crate) fn domain_of(r: Option<&BrandPurposeRow>) -> brand::BrandPurpose {
    r.map(|r| brand::BrandPurpose {
        functional: r.functional.clone(),
        higher: r.higher.clone(),
        unified: r.unified.clone(),
    })
    .unwrap_or_default()
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BrandPurposeRequest {
    pub functional: Option<String>,
    pub higher: Option<String>,
    pub unified: Option<String>,
}

#[utoipa::path(get, path = "/api/projects/{id}/brand-purpose", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = BrandPurpose), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_brand_purpose(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<BrandPurpose>> {
    require_project(&state, &user, project_id).await?;
    let row = guru_db::brand::get(&state.pool, user.id, project_id).await?;
    Ok(Json(row.into()))
}

/// Replace the brand purpose. Requires `If-Match: <version>` (0 for the first save).
#[utoipa::path(put, path = "/api/projects/{id}/brand-purpose", tag = "starting-point", request_body = BrandPurposeRequest,
    params(("id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version (0 if never saved)")),
    responses((status = 200, body = BrandPurpose), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn save_brand_purpose(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
    Json(req): Json<BrandPurposeRequest>,
) -> ApiResult<Json<BrandPurpose>> {
    let expected = if_match_version(&headers)?;
    require_project(&state, &user, project_id).await?;
    let p = brand::validate(brand::BrandPurpose {
        functional: req.functional,
        higher: req.higher,
        unified: req.unified,
    })
    .map_err(|(field, e)| text_error(field, e))?;
    let values = BrandPurposeValues {
        functional: p.functional.as_deref(),
        higher: p.higher.as_deref(),
        unified: p.unified.as_deref(),
    };
    match guru_db::brand::save(&state.pool, user.id, project_id, expected, values).await? {
        SaveOutcome::Saved(row) => Ok(Json(Some(row).into())),
        SaveOutcome::VersionMismatch(current) => Err(conflict(BrandPurpose::from(current))),
    }
}

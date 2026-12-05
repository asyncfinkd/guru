//! Gate 0 «Позиционирование · Компания». Rules: docs/domain/01-gates-0-2.md «Позиционирование · Компания».

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::positioning::{PositioningRow, PositioningValues, SaveOutcome};
use guru_domain::positioning as domain;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::starting_point::{conflict, require_project, text_error};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/positioning",
        get(get_positioning).put(save_positioning),
    )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyPositioning {
    /// «Категория».
    pub category: Option<String>,
    /// «Ключевое отличие».
    pub key_difference: Option<String>,
    /// «Основание».
    pub basis: Option<String>,
    /// «Единая формулировка позиционирования».
    pub unified: Option<String>,
    /// 0 when never saved. Send it back in `If-Match`.
    pub version: i64,
    pub updated_at: Option<DateTime<Utc>>,
}

impl From<Option<PositioningRow>> for CompanyPositioning {
    fn from(r: Option<PositioningRow>) -> Self {
        match r {
            Some(r) => CompanyPositioning {
                category: r.category,
                key_difference: r.key_difference,
                basis: r.basis,
                unified: r.unified,
                version: r.version,
                updated_at: Some(r.updated_at),
            },
            None => CompanyPositioning {
                category: None,
                key_difference: None,
                basis: None,
                unified: None,
                version: 0,
                updated_at: None,
            },
        }
    }
}

/// Domain view of the stored positioning.
pub(crate) fn domain_of(r: Option<&PositioningRow>) -> domain::Positioning {
    r.map(|r| domain::Positioning {
        category: r.category.clone(),
        key_difference: r.key_difference.clone(),
        basis: r.basis.clone(),
        unified: r.unified.clone(),
    })
    .unwrap_or_default()
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PositioningRequest {
    pub category: Option<String>,
    pub key_difference: Option<String>,
    pub basis: Option<String>,
    pub unified: Option<String>,
}

#[utoipa::path(get, path = "/api/projects/{id}/positioning", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyPositioning), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_positioning(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<CompanyPositioning>> {
    require_project(&state, &user, project_id).await?;
    let row = guru_db::positioning::get(&state.pool, user.id, project_id).await?;
    Ok(Json(row.into()))
}

/// Replace the company positioning. Requires `If-Match: <version>` (0 for the first save).
#[utoipa::path(put, path = "/api/projects/{id}/positioning", tag = "starting-point", request_body = PositioningRequest,
    params(("id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version (0 if never saved)")),
    responses((status = 200, body = CompanyPositioning), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn save_positioning(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
    Json(req): Json<PositioningRequest>,
) -> ApiResult<Json<CompanyPositioning>> {
    let expected = if_match_version(&headers)?;
    require_project(&state, &user, project_id).await?;
    let p = domain::validate(domain::Positioning {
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
    match guru_db::positioning::save(&state.pool, user.id, project_id, expected, values).await? {
        SaveOutcome::Saved(row) => Ok(Json(Some(row).into())),
        SaveOutcome::VersionMismatch(current) => Err(conflict(CompanyPositioning::from(current))),
    }
}

//! Gate 0 «УТП · Компания». Rules: docs/domain/01-gates-0-2.md «УТП · Компания».

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::usp::{SaveOutcome, UspRow, UspValues};
use guru_domain::usp as domain;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::starting_point::{conflict, require_project, text_error};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/usp", get(get_usp).put(save_usp))
        .route("/projects/{id}/usp/archive", post(archive_usp))
}

/// The current УТП (all fields empty and version 0 when there is none).
#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyUsp {
    /// «Что получает клиент».
    pub client_gets: Option<String>,
    /// «Что меняется для клиента».
    pub client_change: Option<String>,
    /// «Уникальность».
    pub uniqueness: Option<String>,
    /// «Сила предложения».
    pub strength: Option<String>,
    /// «Единая формулировка УТП».
    pub unified: Option<String>,
    /// 0 when there is no current УТП. Send it back in `If-Match`.
    pub version: i64,
    pub updated_at: Option<DateTime<Utc>>,
}

impl From<Option<UspRow>> for CompanyUsp {
    fn from(r: Option<UspRow>) -> Self {
        match r {
            Some(r) => CompanyUsp {
                client_gets: r.client_gets,
                client_change: r.client_change,
                uniqueness: r.uniqueness,
                strength: r.strength,
                unified: r.unified,
                version: r.version,
                updated_at: Some(r.updated_at),
            },
            None => CompanyUsp {
                client_gets: None,
                client_change: None,
                uniqueness: None,
                strength: None,
                unified: None,
                version: 0,
                updated_at: None,
            },
        }
    }
}

/// One entry of «Сохранённые варианты УТП».
#[derive(Debug, Serialize, ToSchema)]
pub struct UspVariant {
    pub client_gets: Option<String>,
    pub client_change: Option<String>,
    pub uniqueness: Option<String>,
    pub strength: Option<String>,
    pub unified: Option<String>,
    pub archived_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UspState {
    pub current: CompanyUsp,
    /// Newest first.
    pub history: Vec<UspVariant>,
}

/// Domain view of the current УТП.
pub(crate) fn domain_of(r: Option<&UspRow>) -> domain::Usp {
    r.map(|r| domain::Usp {
        client_gets: r.client_gets.clone(),
        client_change: r.client_change.clone(),
        uniqueness: r.uniqueness.clone(),
        strength: r.strength.clone(),
        unified: r.unified.clone(),
    })
    .unwrap_or_default()
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UspRequest {
    pub client_gets: Option<String>,
    pub client_change: Option<String>,
    pub uniqueness: Option<String>,
    pub strength: Option<String>,
    pub unified: Option<String>,
}

#[utoipa::path(get, path = "/api/projects/{id}/usp", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = UspState), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_usp(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<UspState>> {
    require_project(&state, &user, project_id).await?;
    let current = guru_db::usp::current(&state.pool, user.id, project_id).await?;
    let history = guru_db::usp::history(&state.pool, user.id, project_id).await?;
    Ok(Json(UspState {
        current: current.into(),
        history: history
            .into_iter()
            .map(|r| UspVariant {
                client_gets: r.client_gets,
                client_change: r.client_change,
                uniqueness: r.uniqueness,
                strength: r.strength,
                unified: r.unified,
                archived_at: r.archived_at,
            })
            .collect(),
    }))
}

/// Replace the current УТП. Requires `If-Match: <version>` (0 creates it).
#[utoipa::path(put, path = "/api/projects/{id}/usp", tag = "starting-point", request_body = UspRequest,
    params(("id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version (0 if there is no current УТП)")),
    responses((status = 200, body = CompanyUsp), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn save_usp(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
    Json(req): Json<UspRequest>,
) -> ApiResult<Json<CompanyUsp>> {
    let expected = if_match_version(&headers)?;
    require_project(&state, &user, project_id).await?;
    let u = domain::validate(domain::Usp {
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
    match guru_db::usp::save(&state.pool, user.id, project_id, expected, values).await? {
        SaveOutcome::Saved(row) => Ok(Json(Some(row).into())),
        SaveOutcome::VersionMismatch(current) => Err(conflict(CompanyUsp::from(current))),
    }
}

/// «Удалить УТП»: move the current УТП to «Сохранённые варианты УТП». Requires `If-Match`.
#[utoipa::path(post, path = "/api/projects/{id}/usp/archive", tag = "starting-point",
    params(("id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version")),
    responses((status = 204), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn archive_usp(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    let expected = if_match_version(&headers)?;
    require_project(&state, &user, project_id).await?;
    if guru_db::usp::archive(&state.pool, user.id, project_id, expected).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        let current = guru_db::usp::current(&state.pool, user.id, project_id).await?;
        Err(conflict(CompanyUsp::from(current)))
    }
}

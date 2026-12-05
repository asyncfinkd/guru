//! Gate 0 «Сегментация · Компания». Rules: docs/domain/01-gates-0-2.md «Сегментация · Компания».

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::catalog::UpdateOutcome;
use guru_db::goals::ActivationRules;
use guru_db::segments::{ActivateOutcome, NAME_UNIQUE, SegmentRow, SegmentValues};
use guru_domain::segment::{self, SegmentFields};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::starting_point::{conflict, require_project, text_error};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/segments",
            get(list_segments).post(create_segment),
        )
        .route(
            "/projects/{id}/segments/{segment_id}",
            patch(update_segment),
        )
        .route(
            "/projects/{id}/segments/{segment_id}/primary",
            post(make_segment_primary),
        )
        .route(
            "/projects/{id}/segments/{segment_id}/archive",
            post(archive_segment),
        )
        .route(
            "/projects/{id}/segments/{segment_id}/restore",
            post(restore_segment),
        )
}

const RULES: ActivationRules = ActivationRules {
    can_activate: segment::can_activate,
    becomes_primary: segment::becomes_primary,
};

fn limit_reached() -> ApiError {
    ApiError::validation("segments", "Максимум 5 активных сегментов.")
}

fn name_taken() -> ApiError {
    ApiError::validation("name", "Название сегмента уже используется в этом проекте.")
}

fn map_name(e: sqlx::Error) -> ApiError {
    if guru_db::is_unique_violation(&e, NAME_UNIQUE) {
        name_taken()
    } else {
        e.into()
    }
}

/// Domain view of a stored segment.
pub(crate) fn fields_of(r: &SegmentRow) -> SegmentFields {
    SegmentFields {
        name: r.name.clone(),
        geography: r.geography.clone(),
        demographics: r.demographics.clone(),
        psychographics: r.psychographics.clone(),
        behavior: r.behavior.clone(),
        need_response: r.need_response.clone(),
        unified: r.unified.clone(),
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanySegment {
    pub id: Uuid,
    /// «Название сегмента».
    pub name: Option<String>,
    pub geography: Option<String>,
    pub demographics: Option<String>,
    pub psychographics: Option<String>,
    pub behavior: Option<String>,
    pub need_response: Option<String>,
    /// «Единая формулировка сегмента».
    pub unified: Option<String>,
    pub is_primary: bool,
    pub archived_at: Option<DateTime<Utc>>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<SegmentRow> for CompanySegment {
    fn from(r: SegmentRow) -> Self {
        CompanySegment {
            id: r.id,
            name: r.name,
            geography: r.geography,
            demographics: r.demographics,
            psychographics: r.psychographics,
            behavior: r.behavior,
            need_response: r.need_response,
            unified: r.unified,
            is_primary: r.is_primary,
            archived_at: r.archived_at,
            version: r.version,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanySegments {
    /// Active segments: the primary first, then by creation.
    pub active: Vec<CompanySegment>,
    /// Archived segments by creation.
    pub archived: Vec<CompanySegment>,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct SegmentRequest {
    pub name: Option<String>,
    pub geography: Option<String>,
    pub demographics: Option<String>,
    pub psychographics: Option<String>,
    pub behavior: Option<String>,
    pub need_response: Option<String>,
    pub unified: Option<String>,
}

fn validate(req: SegmentRequest) -> ApiResult<SegmentFields> {
    segment::validate(SegmentFields {
        name: req.name,
        geography: req.geography,
        demographics: req.demographics,
        psychographics: req.psychographics,
        behavior: req.behavior,
        need_response: req.need_response,
        unified: req.unified,
    })
    .map_err(|(field, e)| text_error(field, e))
}

fn values(f: &SegmentFields) -> SegmentValues<'_> {
    SegmentValues {
        name: f.name.as_deref(),
        geography: f.geography.as_deref(),
        demographics: f.demographics.as_deref(),
        psychographics: f.psychographics.as_deref(),
        behavior: f.behavior.as_deref(),
        need_response: f.need_response.as_deref(),
        unified: f.unified.as_deref(),
    }
}

#[utoipa::path(get, path = "/api/projects/{id}/segments", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanySegments), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn list_segments(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<CompanySegments>> {
    require_project(&state, &user, project_id).await?;
    let rows = guru_db::segments::list(&state.pool, user.id, project_id).await?;
    let (archived, mut active): (Vec<SegmentRow>, Vec<SegmentRow>) =
        rows.into_iter().partition(|s| s.archived_at.is_some());
    active.sort_by_key(|s| !s.is_primary);
    Ok(Json(CompanySegments {
        active: active.into_iter().map(CompanySegment::from).collect(),
        archived: archived.into_iter().map(CompanySegment::from).collect(),
    }))
}

/// «+ Добавить сегмент». 422 `segments` when 5 are active; 422 `name` for a duplicate active name.
#[utoipa::path(post, path = "/api/projects/{id}/segments", tag = "starting-point", params(("id" = Uuid, Path)),
    request_body = SegmentRequest,
    responses((status = 201, body = CompanySegment), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn create_segment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(req): Json<SegmentRequest>,
) -> ApiResult<(StatusCode, Json<CompanySegment>)> {
    let fields = validate(req)?;
    match guru_db::segments::create(&state.pool, user.id, project_id, &RULES, values(&fields))
        .await?
    {
        ActivateOutcome::Done(row) => Ok((StatusCode::CREATED, Json((*row).into()))),
        ActivateOutcome::LimitReached => Err(limit_reached()),
        ActivateOutcome::NameTaken => Err(name_taken()),
        ActivateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

/// Replace the fields of an active segment. Requires `If-Match`.
#[utoipa::path(patch, path = "/api/projects/{id}/segments/{segment_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("segment_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current segment version")),
    request_body = SegmentRequest,
    responses((status = 200, body = CompanySegment), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn update_segment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, segment_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<SegmentRequest>,
) -> ApiResult<Json<CompanySegment>> {
    let expected = if_match_version(&headers)?;
    let fields = validate(req)?;
    match guru_db::segments::update(
        &state.pool,
        user.id,
        project_id,
        segment_id,
        expected,
        values(&fields),
    )
    .await
    .map_err(map_name)?
    {
        UpdateOutcome::Updated(row) => Ok(Json(row.into())),
        UpdateOutcome::VersionMismatch(current) => Err(conflict(CompanySegment::from(current))),
        UpdateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

/// «Сделать основным».
#[utoipa::path(post, path = "/api/projects/{id}/segments/{segment_id}/primary", tag = "starting-point",
    params(("id" = Uuid, Path), ("segment_id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
pub async fn make_segment_primary(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, segment_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    if guru_db::segments::make_primary(&state.pool, user.id, project_id, segment_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

/// «Удалить»: archive. The oldest remaining active segment becomes primary if needed.
#[utoipa::path(post, path = "/api/projects/{id}/segments/{segment_id}/archive", tag = "starting-point",
    params(("id" = Uuid, Path), ("segment_id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
pub async fn archive_segment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, segment_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    if guru_db::segments::archive(&state.pool, user.id, project_id, segment_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

/// «Восстановить». 422 `segments` at 5 active; 422 `name` when an active segment has the same name.
#[utoipa::path(post, path = "/api/projects/{id}/segments/{segment_id}/restore", tag = "starting-point",
    params(("id" = Uuid, Path), ("segment_id" = Uuid, Path)),
    responses((status = 200, body = CompanySegment), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn restore_segment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, segment_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<CompanySegment>> {
    match guru_db::segments::restore(&state.pool, user.id, project_id, segment_id, &RULES).await? {
        ActivateOutcome::Done(row) => Ok(Json((*row).into())),
        ActivateOutcome::LimitReached => Err(limit_reached()),
        ActivateOutcome::NameTaken => Err(name_taken()),
        ActivateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

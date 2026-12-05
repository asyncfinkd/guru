use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::projects::{LifecycleStatus, ProjectPatch, ProjectRow, UpdateOutcome};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects", get(list_projects).post(create_project))
        .route("/projects/{id}", get(get_project).patch(update_project))
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ProjectLifecycle {
    Active,
    Archived,
}

impl From<LifecycleStatus> for ProjectLifecycle {
    fn from(s: LifecycleStatus) -> Self {
        match s {
            LifecycleStatus::Active => ProjectLifecycle::Active,
            LifecycleStatus::Archived => ProjectLifecycle::Archived,
        }
    }
}

impl From<ProjectLifecycle> for LifecycleStatus {
    fn from(s: ProjectLifecycle) -> Self {
        match s {
            ProjectLifecycle::Active => LifecycleStatus::Active,
            ProjectLifecycle::Archived => LifecycleStatus::Archived,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Project {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
    pub lifecycle_status: ProjectLifecycle,
    /// Optimistic-concurrency version; send it back in `If-Match` when updating.
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ProjectRow> for Project {
    fn from(r: ProjectRow) -> Self {
        Project {
            id: r.id,
            organization_id: r.organization_id,
            name: r.name,
            lifecycle_status: r.lifecycle_status.into(),
            version: r.version,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ListQuery {
    /// Include archived projects.
    #[serde(default)]
    pub include_archived: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateProjectRequest {
    pub name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateProjectRequest {
    pub name: Option<String>,
    pub lifecycle_status: Option<ProjectLifecycle>,
}

fn name_error(e: guru_domain::project::ProjectNameError) -> ApiError {
    use guru_domain::project::ProjectNameError as E;
    match e {
        E::Empty => ApiError::validation("name", "Укажите название проекта."),
        E::TooLong => ApiError::validation(
            "name",
            format!(
                "Название не длиннее {} символов.",
                guru_domain::project::PROJECT_NAME_MAX_CHARS
            ),
        ),
    }
}

/// Projects of the organizations the user belongs to, most recently updated first.
#[utoipa::path(get, path = "/api/projects", tag = "projects", params(ListQuery),
    responses((status = 200, body = [Project]), (status = 401, body = ErrorBody)))]
pub async fn list_projects(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<Vec<Project>>> {
    let rows = guru_db::projects::list_for_user(&state.pool, user.id, q.include_archived).await?;
    Ok(Json(rows.into_iter().map(Project::from).collect()))
}

/// Create a project in the user's default organization.
#[utoipa::path(post, path = "/api/projects", tag = "projects", request_body = CreateProjectRequest,
    responses((status = 201, body = Project), (status = 401, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn create_project(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(req): Json<CreateProjectRequest>,
) -> ApiResult<(StatusCode, Json<Project>)> {
    let name = guru_domain::project::normalize_project_name(&req.name).map_err(name_error)?;
    let org = guru_db::users::default_organization(&state.pool, user.id)
        .await?
        .ok_or_else(|| ApiError::Internal("user has no organization".into()))?;
    let row = guru_db::projects::create(&state.pool, org, user.id, &name).await?;
    Ok((StatusCode::CREATED, Json(row.into())))
}

#[utoipa::path(get, path = "/api/projects/{id}", tag = "projects", params(("id" = Uuid, Path)),
    responses((status = 200, body = Project), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_project(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Project>> {
    let row = guru_db::projects::get_for_user(&state.pool, user.id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(row.into()))
}

/// Rename or archive a project. Requires `If-Match: <version>`; 409 returns the current project in `details.current`.
#[utoipa::path(patch, path = "/api/projects/{id}", tag = "projects", request_body = UpdateProjectRequest,
    params(("id" = Uuid, Path), ("If-Match" = String, Header, description = "Current project version")),
    responses((status = 200, body = Project), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn update_project(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    Json(req): Json<UpdateProjectRequest>,
) -> ApiResult<Json<Project>> {
    let expected = if_match_version(&headers)?;
    let name = req
        .name
        .as_deref()
        .map(guru_domain::project::normalize_project_name)
        .transpose()
        .map_err(name_error)?;
    let patch = ProjectPatch {
        name: name.as_deref(),
        lifecycle_status: req.lifecycle_status.map(Into::into),
    };
    match guru_db::projects::update_for_user(&state.pool, user.id, id, expected, patch).await? {
        UpdateOutcome::Updated(row) => Ok(Json(row.into())),
        UpdateOutcome::VersionMismatch(current) => {
            let current = serde_json::to_value(Project::from(current))
                .map_err(|e| ApiError::Internal(e.to_string()))?;
            Err(ApiError::Conflict(current))
        }
        UpdateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

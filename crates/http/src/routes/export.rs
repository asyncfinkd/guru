//! Gate header exports «Экспорт структуры и контента» and «Экспорт всего проекта»
//! (docs/domain/03-calendar-reports-tools.md «Gate header exports»): JSON files assembled from the stored project.

use axum::Router;
use axum::extract::{Path, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use chrono::{DateTime, Utc};
use guru_db::export::Link;
use guru_domain::GateSlug;
use guru_domain::export::{self as domain, Scope, Table};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::gates::{SidebarGate, sidebar_gates};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/export/project", get(export_project))
        .route("/projects/{id}/export/gates/{gate}", get(export_gate))
}

/// The exported project.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = ExportProjectRef)]
pub struct ProjectRef {
    pub id: Uuid,
    pub name: String,
}

/// A gate as the navigation shows it.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = ExportGateRef)]
pub struct GateRef {
    pub slug: GateSlug,
    pub number: u8,
    pub title: String,
}

impl From<GateSlug> for GateRef {
    fn from(slug: GateSlug) -> Self {
        let d = slug.definition();
        GateRef {
            slug,
            number: d.display_number,
            title: d.title.to_owned(),
        }
    }
}

/// The stored rows of one table, as JSON objects.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = ExportTable)]
pub struct TableRows {
    pub table: String,
    #[schema(value_type = Vec<Object>)]
    pub rows: Vec<serde_json::Value>,
}

/// «Экспорт структуры и контента»: one gate's structure (its sidebar entry: block count, progress, the blocks with
/// their statuses) and content (the project tables, then the gate's own).
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = ExportGateFile)]
pub struct GateFile {
    /// `guru-gate-export-v1`.
    pub format: String,
    pub exported_at: DateTime<Utc>,
    pub project: ProjectRef,
    pub gate: GateRef,
    /// `None`: the gate has no sidebar entry.
    pub structure: Option<SidebarGate>,
    pub content: Vec<TableRows>,
}

/// A gate of «Экспорт всего проекта»: its structure and the names of its own tables in `content`.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = ExportProjectGate)]
pub struct ProjectGate {
    pub gate: GateRef,
    pub structure: Option<SidebarGate>,
    pub content_tables: Vec<String>,
}

/// «Экспорт всего проекта»: every gate in navigation order and every exported table once.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = ExportProjectFile)]
pub struct ProjectFile {
    /// `guru-project-export-v1`.
    pub format: String,
    pub exported_at: DateTime<Utc>,
    pub project: ProjectRef,
    pub gate_count: u32,
    /// The passport tables every gate uses.
    pub project_tables: Vec<String>,
    pub gates: Vec<ProjectGate>,
    pub content: Vec<TableRows>,
}

fn link(scope: Scope) -> Link<'static> {
    match scope {
        Scope::ProjectRow => Link::ProjectRow,
        Scope::ProjectId => Link::ProjectId,
        Scope::Parent { column, parent } => Link::Parent { column, parent },
    }
}

/// The rows of `tables`, read in one snapshot.
async fn read_tables(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    tables: &[&Table],
) -> ApiResult<Vec<TableRows>> {
    let mut tx = guru_db::export::snapshot(&state.pool).await?;
    let mut out = Vec::with_capacity(tables.len());
    for t in tables {
        let rows =
            guru_db::export::rows(&mut tx, user.id, project_id, t.name, link(t.scope), t.omit)
                .await?;
        out.push(TableRows {
            table: t.name.to_owned(),
            rows,
        });
    }
    tx.commit().await?;
    Ok(out)
}

async fn project_ref(state: &AppState, user: &CurrentUser, id: Uuid) -> ApiResult<ProjectRef> {
    let p = guru_db::projects::get_for_user(&state.pool, user.id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(ProjectRef {
        id: p.id,
        name: p.name,
    })
}

/// A pretty-printed JSON attachment (two-space indent, as legacy).
fn attachment<T: Serialize>(file_name: &str, body: &T) -> ApiResult<Response> {
    let bytes = serde_json::to_vec_pretty(body).map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok((
        [
            (
                header::CONTENT_TYPE,
                "application/json; charset=utf-8".to_owned(),
            ),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{file_name}\""),
            ),
            (header::CACHE_CONTROL, "no-store".to_owned()),
        ],
        bytes,
    )
        .into_response())
}

/// «Экспорт структуры и контента» of one gate: file `<gate-slug>.json`.
#[utoipa::path(get, path = "/api/projects/{id}/export/gates/{gate}", tag = "export",
    params(("id" = Uuid, Path), ("gate" = GateSlug, Path)),
    responses((status = 200, body = GateFile, content_type = "application/json"),
        (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn export_gate(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, gate)): Path<(Uuid, String)>,
) -> ApiResult<Response> {
    let gate = GateSlug::parse(&gate)
        .filter(|g| domain::exported_gates().contains(g))
        .ok_or(ApiError::NotFound)?;
    let project = project_ref(&state, &user, id).await?;
    let structure = sidebar_gates(&state, &user, id)
        .await?
        .into_iter()
        .find(|g| g.slug == gate);
    let content = read_tables(&state, &user, id, &domain::gate_tables(gate)).await?;
    let file = GateFile {
        format: domain::GATE_FORMAT.to_owned(),
        exported_at: Utc::now(),
        project,
        gate: gate.into(),
        structure,
        content,
    };
    attachment(&domain::gate_file_name(gate), &file)
}

/// «Экспорт всего проекта»: file `guru-project-<slug>-all.json`.
#[utoipa::path(get, path = "/api/projects/{id}/export/project", tag = "export",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ProjectFile, content_type = "application/json"),
        (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn export_project(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Response> {
    let project = project_ref(&state, &user, id).await?;
    let mut sidebar = sidebar_gates(&state, &user, id).await?;
    let gates: Vec<ProjectGate> = domain::exported_gates()
        .into_iter()
        .map(|slug| {
            let structure = sidebar
                .iter()
                .position(|g| g.slug == slug)
                .map(|i| sidebar.remove(i));
            ProjectGate {
                gate: slug.into(),
                structure,
                content_tables: domain::own_table_names(slug)
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
            }
        })
        .collect();
    let all: Vec<&Table> = domain::TABLES.iter().collect();
    let content = read_tables(&state, &user, id, &all).await?;
    let file_name = domain::project_file_name(&project.name, &project.id.to_string());
    let file = ProjectFile {
        format: domain::PROJECT_FORMAT.to_owned(),
        exported_at: Utc::now(),
        project,
        gate_count: gates.len() as u32,
        project_tables: domain::project_table_names()
            .into_iter()
            .map(str::to_owned)
            .collect(),
        gates,
        content,
    };
    attachment(&file_name, &file)
}

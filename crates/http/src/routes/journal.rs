//! The project task journal «Все задачи проекта» of the Reports gate (docs/domain/03-calendar-reports-tools.md
//! «Task journal»): «+ Добавить задачу», «+ Добавить регулярную задачу», «+ Новая задача» (sidebar), the four
//! sections, row edits, statuses, drag order, delete, «N задач · готово X%» and the CSV export.

use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use chrono::Utc;
use guru_domain::journal::{self as domain, Field, JournalError, Section, Stats, Status, Task};
use guru_domain::passport_metrics::control_day;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use guru_db::journal::Row;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/journal", get(get_journal))
        .route("/projects/{id}/journal/export.csv", get(export_journal_csv))
        .route("/projects/{id}/journal/tasks", post(add_journal_task))
        .route(
            "/projects/{id}/journal/tasks/{task_id}",
            delete(delete_journal_task),
        )
        .route(
            "/projects/{id}/journal/tasks/{task_id}/field",
            put(set_journal_field),
        )
        .route(
            "/projects/{id}/journal/tasks/{task_id}/status",
            put(set_journal_status),
        )
        .route(
            "/projects/{id}/journal/tasks/{task_id}/position",
            put(move_journal_task),
        )
}

/// One row: «Название», «Срок», the status select, «Результат».
#[derive(Debug, Serialize, ToSchema)]
pub struct JournalTask {
    pub id: Uuid,
    pub section: Section,
    pub status: Status,
    pub task: String,
    /// `YYYY-MM-DD` or empty.
    pub date: String,
    pub result: String,
    /// A daily recurring task.
    pub recurring: bool,
    /// The options of the status select, in order (a recurring task: `regular`, `ready`; others: `not_started`,
    /// `in_progress`, `ready`).
    pub options: Vec<Status>,
}

/// A section with the rows it shows, in its order; the count «N · Открыть ↓» is their number.
#[derive(Debug, Serialize, ToSchema)]
pub struct JournalSectionView {
    pub section: Section,
    pub tasks: Vec<JournalTask>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Journal {
    /// The control day (`YYYY-MM-DD`) the view was made for.
    pub today: String,
    /// «N задач · готово X%».
    pub stats: Stats,
    /// «Новые», «Регулярные задачи», «В работе», «Готово».
    pub sections: Vec<JournalSectionView>,
    /// «PDF»: every task as «Название, Срок, Статус, Результат», oldest first (the CSV has the same rows).
    pub export: Vec<JournalExportRow>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct JournalExportRow {
    pub task: String,
    pub date: String,
    pub status: Status,
    pub result: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct JournalCreated {
    pub id: Uuid,
    pub journal: Journal,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct JournalTaskInput {
    /// `new` («+ Добавить задачу», «+ Новая задача») or `regular` («+ Добавить регулярную задачу»).
    pub section: Section,
    /// The title; empty for the «+ Добавить …» buttons.
    #[serde(default)]
    pub task: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct JournalFieldInput {
    pub field: Field,
    pub value: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct JournalStatusInput {
    pub status: Status,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct JournalPositionInput {
    /// The row it was dropped on (same section).
    pub target: Uuid,
    /// Dropped on the lower half of the target row.
    pub after: bool,
}

const TASK_MAX: usize = 2000;
const RESULT_MAX: usize = 20000;

pub(crate) fn to_task(r: &Row) -> Task {
    Task {
        id: r.id,
        section: Section::parse(&r.section).unwrap_or(Section::New),
        status: Status::parse(&r.status).unwrap_or(Status::NotStarted),
        task: r.task.clone(),
        date: r.due_date.clone(),
        result: r.result.clone(),
        order: r.sort_order,
        recurring: r.recurring,
        template_id: r.template_id,
        recurring_date: r.recurring_date.clone(),
        last_completed: r.last_completed.clone(),
        completed_at: r.completed_at,
        created_at: r.created_at,
    }
}

pub(crate) fn to_row(t: &Task) -> Row {
    Row {
        id: t.id,
        section: t.section.key().into(),
        status: t.status.key().into(),
        task: t.task.clone(),
        due_date: t.date.clone(),
        result: t.result.clone(),
        sort_order: t.order,
        recurring: t.recurring,
        template_id: t.template_id,
        recurring_date: t.recurring_date.clone(),
        last_completed: t.last_completed.clone(),
        completed_at: t.completed_at,
        created_at: t.created_at,
    }
}

fn view(tasks: &[Task]) -> Journal {
    let today = control_day(Utc::now());
    Journal {
        today: today.format("%Y-%m-%d").to_string(),
        stats: domain::stats(tasks),
        sections: Section::ALL
            .into_iter()
            .map(|section| JournalSectionView {
                section,
                tasks: domain::visible(tasks, section, today)
                    .into_iter()
                    .map(|t| JournalTask {
                        id: t.id,
                        section: t.section,
                        status: t.status,
                        task: t.task.clone(),
                        date: t.date.clone(),
                        result: t.result.clone(),
                        recurring: t.recurring,
                        options: if t.recurring {
                            vec![Status::Regular, Status::Ready]
                        } else {
                            vec![Status::NotStarted, Status::InProgress, Status::Ready]
                        },
                    })
                    .collect(),
            })
            .collect(),
        export: domain::export_order(tasks)
            .into_iter()
            .map(|t| JournalExportRow {
                task: t.task.clone(),
                date: t.date.clone(),
                status: t.status,
                result: t.result.clone(),
            })
            .collect(),
    }
}

/// The project's tasks (members only; 404 otherwise).
pub(crate) async fn load(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
) -> ApiResult<Vec<Task>> {
    crate::routes::starting_point::require_project(state, user, project_id).await?;
    Ok(guru_db::journal::list(&state.pool, user.id, project_id)
        .await?
        .iter()
        .map(to_task)
        .collect())
}

fn journal_error(e: JournalError) -> ApiError {
    match e {
        JournalError::NotFound => ApiError::NotFound,
        JournalError::Section => ApiError::validation("section", e.to_string()),
        JournalError::Date => ApiError::validation("value", e.to_string()),
        JournalError::OtherSection => ApiError::validation("target", e.to_string()),
    }
}

/// Run one change on the locked journal and save what differs.
async fn change(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    op: impl FnOnce(&mut Vec<Task>) -> Result<(), JournalError>,
) -> ApiResult<Journal> {
    let (tx, before) = guru_db::journal::begin(&state.pool, user.id, project_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    let mut tasks: Vec<Task> = before.iter().map(to_task).collect();
    op(&mut tasks).map_err(journal_error)?;
    let after: Vec<Row> = tasks.iter().map(to_row).collect();
    let before_tasks: Vec<Task> = before.iter().map(to_task).collect();
    let events = crate::routes::report::log_rows(guru_domain::report_history::journal_log(
        &before_tasks,
        &tasks,
    ));
    guru_db::journal::commit(tx, project_id, &before, &after, &events).await?;
    Ok(view(&tasks))
}

/// The journal: «N задач · готово X%» and the four sections with the rows they show.
#[utoipa::path(get, path = "/api/projects/{id}/journal", tag = "reports",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Journal), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_journal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Journal>> {
    Ok(Json(view(&load(&state, &user, id).await?)))
}

/// A new task at the top of «Новые» (due today) or of «Регулярные задачи».
#[utoipa::path(post, path = "/api/projects/{id}/journal/tasks", tag = "reports",
    request_body = JournalTaskInput,
    params(("id" = Uuid, Path)),
    responses((status = 201, body = JournalCreated), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_journal_task(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<JournalTaskInput>,
) -> ApiResult<(StatusCode, Json<JournalCreated>)> {
    let title = input.task.trim();
    if title.chars().count() > TASK_MAX {
        return Err(ApiError::validation("task", "too long"));
    }
    let task_id = guru_db::new_id();
    let today = control_day(Utc::now());
    let journal = change(&state, &user, id, |tasks| {
        domain::add(tasks, input.section, task_id, title, today, Utc::now())
    })
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(JournalCreated {
            id: task_id,
            journal,
        }),
    ))
}

/// «Название», «Срок» (`YYYY-MM-DD` or empty) or «Результат» of a row.
#[utoipa::path(put, path = "/api/projects/{id}/journal/tasks/{task_id}/field", tag = "reports",
    request_body = JournalFieldInput,
    params(("id" = Uuid, Path), ("task_id" = Uuid, Path)),
    responses((status = 200, body = Journal), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_journal_field(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, task_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<JournalFieldInput>,
) -> ApiResult<Json<Journal>> {
    let max = match input.field {
        Field::Task => TASK_MAX,
        Field::Result => RESULT_MAX,
        Field::Date => 10,
    };
    if input.value.chars().count() > max {
        return Err(ApiError::validation("value", "too long"));
    }
    Ok(Json(
        change(&state, &user, id, |tasks| {
            domain::edit(tasks, task_id, input.field, &input.value)
        })
        .await?,
    ))
}

/// The status select: a one-off task moves to «Новые» / «В работе» / «Готово»; a recurring task «Готово» writes
/// its record and moves to tomorrow.
#[utoipa::path(put, path = "/api/projects/{id}/journal/tasks/{task_id}/status", tag = "reports",
    request_body = JournalStatusInput,
    params(("id" = Uuid, Path), ("task_id" = Uuid, Path)),
    responses((status = 200, body = Journal), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_journal_status(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, task_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<JournalStatusInput>,
) -> ApiResult<Json<Journal>> {
    let record = guru_db::new_id();
    let today = control_day(Utc::now());
    Ok(Json(
        change(&state, &user, id, |tasks| {
            domain::set_status(tasks, task_id, input.status, record, today, Utc::now()).map(|_| ())
        })
        .await?,
    ))
}

/// Drop a row before or after another row of its section.
#[utoipa::path(put, path = "/api/projects/{id}/journal/tasks/{task_id}/position", tag = "reports",
    request_body = JournalPositionInput,
    params(("id" = Uuid, Path), ("task_id" = Uuid, Path)),
    responses((status = 200, body = Journal), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn move_journal_task(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, task_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<JournalPositionInput>,
) -> ApiResult<Json<Journal>> {
    let today = control_day(Utc::now());
    Ok(Json(
        change(&state, &user, id, |tasks| {
            domain::reorder(tasks, task_id, input.target, input.after, today)
        })
        .await?,
    ))
}

/// «×»: delete a task for good (the «Готово» records of a recurring task stay).
#[utoipa::path(delete, path = "/api/projects/{id}/journal/tasks/{task_id}", tag = "reports",
    params(("id" = Uuid, Path), ("task_id" = Uuid, Path)),
    responses((status = 200, body = Journal), (status = 404, body = ErrorBody)))]
pub async fn delete_journal_task(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, task_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<Journal>> {
    Ok(Json(
        change(&state, &user, id, |tasks| domain::delete(tasks, task_id)).await?,
    ))
}

/// «CSV»: every task as «Название, Срок, Статус, Результат».
#[utoipa::path(get, path = "/api/projects/{id}/journal/export.csv", tag = "reports",
    params(("id" = Uuid, Path)),
    responses((status = 200, content_type = "text/csv", body = String), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody)))]
pub async fn export_journal_csv(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Response> {
    let tasks = load(&state, &user, id).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"guru-tasks.csv\"",
            ),
            (header::CACHE_CONTROL, "no-store"),
        ],
        domain::csv(&tasks),
    )
        .into_response())
}

//! Reports gate: the report sections after «Точка отсчёта» for the company or one product
//! (docs/domain/03-calendar-reports-tools.md «Report sections (live 2.3.526)»): «История развития» with the
//! sources of its events, the counts of «Журнал и выводы», «Действия календаря», «Исходная цель» of «План, прогноз
//! и факт», and the report export («Отчёт PDF» rows, «Отчёт CSV» file).
//! «Динамика результатов» uses saved, confirmed Gate 4 page facts.

use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::report_events::{NewRow, Row as EventRow};
use guru_domain::journal::{Section, Task};
use guru_domain::marketing_calendar::{EventType, Status as CalendarStatus};
use guru_domain::report_history::{
    self as domain, EventKind, EventSource, HistoryEvent, JournalSummary, Logged, NewEvent, Value,
};
use guru_domain::report_page_facts::ReportPageFact;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::report_baseline::ReportScopeQuery;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/report", get(get_project_report))
        .route("/projects/{id}/report/export.csv", get(export_report_csv))
        .route(
            "/projects/{id}/report/forecast-changes",
            post(super::report_forecast_changes::link_forecast_change),
        )
}

/// The log row of a domain event.
pub(crate) fn log_row(e: &NewEvent) -> NewRow {
    NewRow {
        kind: e.kind.key(),
        subject: e.subject.clone(),
        ref_id: e.reference,
        before: e.before.as_ref().map(Value::parts),
        after: e.after.as_ref().map(Value::parts),
    }
}

pub(crate) fn log_rows(events: Vec<NewEvent>) -> Vec<NewRow> {
    events.iter().map(log_row).collect()
}

fn logged(r: &EventRow) -> Option<Logged> {
    let value = |k: &Option<String>, t: &Option<String>| match (k, t) {
        (Some(k), Some(t)) => Value::from_parts(k, t),
        _ => None,
    };
    Some(Logged {
        id: r.id,
        at: r.at,
        event: NewEvent {
            kind: EventKind::parse(&r.kind)?,
            subject: r.subject.clone(),
            reference: r.ref_id,
            before: value(&r.before_kind, &r.before_text),
            after: value(&r.after_kind, &r.after_text),
        },
    })
}

/// The kind of an event value: user text, a journal status key, a goal metric key, or a fixed note key.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReportValueKind {
    Text,
    TaskStatus,
    GoalMetric,
    Note,
}

/// «before» or «after» of an event («<до> → <после>»).
#[derive(Debug, Serialize, ToSchema)]
pub struct ReportEventValue {
    pub kind: ReportValueKind,
    pub value: String,
}

fn value_of(v: &Value) -> ReportEventValue {
    let (kind, value) = v.parts();
    ReportEventValue {
        kind: match kind {
            "task_status" => ReportValueKind::TaskStatus,
            "goal_metric" => ReportValueKind::GoalMetric,
            "note" => ReportValueKind::Note,
            _ => ReportValueKind::Text,
        },
        value,
    }
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReportEventSourceKind {
    /// «Паспорт · Паспорт проекта».
    Passport,
    /// «Gate 6 · Исторический снимок · <время>».
    Checkpoint,
    /// «Gate 6 · Задача · <название | id>».
    Task,
    /// «Gate 0 · Цель · <описание | id>».
    Goal,
    /// «Источник недоступен · <id>».
    Unavailable,
}

/// «Источник исторического события · …» with «Открыть источник →» (not for an unavailable source).
#[derive(Debug, Serialize, ToSchema)]
pub struct ReportEventSource {
    pub kind: ReportEventSourceKind,
    /// The record (absent for the passport).
    pub id: Option<Uuid>,
    /// The goal label or the task title (may be empty → «Задача» … the id).
    pub label: String,
    /// The checkpoint time.
    pub at: Option<DateTime<Utc>>,
    /// The journal section the task is in now.
    pub section: Option<Section>,
}

fn source_of(s: EventSource) -> ReportEventSource {
    let base = |kind, id| ReportEventSource {
        kind,
        id,
        label: String::new(),
        at: None,
        section: None,
    };
    match s {
        EventSource::Passport => base(ReportEventSourceKind::Passport, None),
        EventSource::Checkpoint { id, at } => ReportEventSource {
            at: Some(at),
            ..base(ReportEventSourceKind::Checkpoint, Some(id))
        },
        EventSource::Task { id, title, section } => ReportEventSource {
            label: title,
            section: Some(section),
            ..base(ReportEventSourceKind::Task, Some(id))
        },
        EventSource::Goal { id, label } => ReportEventSource {
            label,
            ..base(ReportEventSourceKind::Goal, Some(id))
        },
        EventSource::Unavailable { id } => base(ReportEventSourceKind::Unavailable, Some(id)),
    }
}

/// One entry of «История развития»: «<время> <событие> <до → после>» and its source.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReportHistoryEvent {
    pub key: String,
    pub at: DateTime<Utc>,
    pub kind: EventKind,
    /// The goal field key (`goal_field`) or the task title (`task_status`).
    pub subject: String,
    pub before: Option<ReportEventValue>,
    pub after: Option<ReportEventValue>,
    pub source: ReportEventSource,
}

/// One line of «Действия календаря».
#[derive(Debug, Serialize, ToSchema)]
pub struct ReportCalendarAction {
    pub event_id: Uuid,
    pub title: String,
    pub date: NaiveDate,
    #[serde(rename = "type")]
    pub kind: EventType,
    pub format: String,
    /// A calendar tool id or empty.
    pub tool: String,
    pub status: CalendarStatus,
    /// «подтверждено <время>».
    pub completed_at: Option<DateTime<Utc>>,
}

/// «Исходная цель: <описание>[ · до <срок>]» — the goal of the scope's first checkpoint.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReportInitialGoal {
    pub description: String,
    pub deadline: Option<NaiveDate>,
}

/// The report sections of one scope after «Точка отсчёта».
#[derive(Debug, Serialize, ToSchema)]
pub struct ProjectReport {
    /// «История развития», newest first (10 shown, the rest under «Более ранние события · N»).
    pub history: Vec<ReportHistoryEvent>,
    /// «План, прогноз и факт»: the first checkpoint's goal, when it has a description.
    pub initial_goal: Option<ReportInitialGoal>,
    /// «Журнал и выводы».
    pub journal: JournalSummary,
    /// «Действия календаря».
    pub calendar: Vec<ReportCalendarAction>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub page_facts: Vec<ReportPageFact>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub campaign_comparisons: Vec<super::report_plan_forecast::CampaignReportComparison>,
    /// «Отчёт PDF»: the export table, header row first (the same rows as «Отчёт CSV»).
    pub export: Vec<Vec<String>>,
}

/// Everything the report of one scope reads.
async fn build(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Option<Uuid>,
) -> ApiResult<ProjectReport> {
    let pool = &state.pool;
    let project = guru_db::projects::get_for_user(pool, user.id, pid)
        .await?
        .ok_or(ApiError::NotFound)?;
    let product_name = match product {
        Some(p) => Some(
            guru_db::catalog::list_products(pool, user.id, pid)
                .await?
                .into_iter()
                .find(|x| x.id == p)
                .ok_or(ApiError::NotFound)?
                .name,
        ),
        None => None,
    };
    let checkpoint_rows = guru_db::report_checkpoints::list(pool, user.id, pid, product).await?;
    let checkpoints: Vec<(Uuid, DateTime<Utc>)> =
        checkpoint_rows.iter().map(|c| (c.id, c.taken_at)).collect();
    let logged: Vec<Logged> = guru_db::report_events::list(pool, user.id, pid, product)
        .await?
        .iter()
        .filter_map(logged)
        .collect();
    // The journal is company-level: a task has no product.
    let tasks: Vec<Task> = if product.is_none() {
        crate::routes::journal::load(state, user, pid).await?
    } else {
        Vec::new()
    };
    let goals: Vec<(Uuid, Option<String>)> = if product.is_none() {
        guru_db::goals::list(pool, user.id, pid)
            .await?
            .into_iter()
            .filter(|g| g.archived_at.is_none())
            .map(|g| (g.id, g.description))
            .collect()
    } else {
        Vec::new()
    };
    let goals: Vec<(Uuid, Option<&str>)> = goals.iter().map(|(i, d)| (*i, d.as_deref())).collect();
    let history = domain::history(&domain::HistoryInput {
        project: product
            .is_none()
            .then_some((project.id, project.created_at)),
        checkpoints: &checkpoints,
        logged: &logged,
        tasks: &tasks,
    });
    let (today, events, disabled) =
        crate::routes::calendar::report_inputs(state, user, pid).await?;
    let calendar = domain::calendar_actions(&events, product, today, &disabled)
        .into_iter()
        .map(|a| ReportCalendarAction {
            event_id: a.event.id,
            title: a.event.title.clone(),
            date: a.date,
            kind: a.event.kind,
            format: a.event.format.clone(),
            tool: a.event.tool.clone(),
            status: a.status,
            completed_at: a.completed_at,
        })
        .collect();
    let first = checkpoint_rows.first();
    let evaluation = guru_db::evaluation::load(pool, user.id, pid).await?;
    let (page_facts, campaign_comparisons) = tokio::try_join!(
        super::report_page_facts::load(state, user, pid, product, &disabled, &evaluation),
        super::report_plan_forecast::load(state, user, pid, product, &disabled, &evaluation),
    )?;
    let mut export = domain::export_rows(&domain::ExportInput {
        project_name: &project.name,
        product_name: product_name.as_deref(),
        baseline: first.map(|c| (c.taken_at, c.goal_description.as_deref())),
        history: &history,
        tasks: &tasks,
        page_facts: &page_facts,
        has_campaign_period: !campaign_comparisons.is_empty(),
    });
    super::report_plan_forecast::append_export(&mut export, &campaign_comparisons);
    let to_view = |e: &HistoryEvent| ReportHistoryEvent {
        key: e.key.clone(),
        at: e.at,
        kind: e.kind,
        subject: e.subject.clone(),
        before: e.before.as_ref().map(value_of),
        after: e.after.as_ref().map(value_of),
        source: source_of(domain::event_source(e, &checkpoints, &tasks, &goals)),
    };
    Ok(ProjectReport {
        history: history.iter().map(to_view).collect(),
        initial_goal: first.and_then(|c| {
            c.goal_description
                .clone()
                .filter(|d| !d.is_empty())
                .map(|description| ReportInitialGoal {
                    description,
                    deadline: c.goal_deadline,
                })
        }),
        journal: domain::journal_summary(&tasks),
        calendar,
        page_facts,
        campaign_comparisons,
        export,
    })
}

/// The report of the company or of `product`: «История развития», «Журнал и выводы» counts, «Действия календаря»
/// and the export rows.
#[utoipa::path(get, path = "/api/projects/{id}/report", tag = "reports",
    params(("id" = Uuid, Path), ReportScopeQuery),
    responses((status = 200, body = ProjectReport), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_project_report(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<ReportScopeQuery>,
) -> ApiResult<Json<ProjectReport>> {
    Ok(Json(build(&state, &user, id, q.product).await?))
}

/// «Отчёт CSV»: the export rows of the company or of `product`.
#[utoipa::path(get, path = "/api/projects/{id}/report/export.csv", tag = "reports",
    params(("id" = Uuid, Path), ReportScopeQuery),
    responses((status = 200, content_type = "text/csv", body = String), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody)))]
pub async fn export_report_csv(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<ReportScopeQuery>,
) -> ApiResult<Response> {
    let report = build(&state, &user, id, q.product).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"guru-report.csv\"",
            ),
            (header::CACHE_CONTROL, "no-store"),
        ],
        domain::csv(&report.export),
    )
        .into_response())
}

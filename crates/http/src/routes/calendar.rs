//! «Маркетинговый календарь событий» (docs/domain/03-calendar-reports-tools.md «Маркетинговый календарь событий»):
//! the calendar at the bottom of Gate 3 «Реализация». The view is computed by `guru_domain::marketing_calendar`
//! for «today» in the project time zone; events, their actions and the plans for catalogue occasions are written
//! here. «Создать связанную задача» adds a task to the journal in the same transaction.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::calendar::{EventRow, EventValues, PlanRow, Write};
use guru_domain::journal::{self as journal, Section};
use guru_domain::marketing::{channel_rows, infra_rows};
use guru_domain::marketing_calendar::{
    self as domain, Action, CalendarError, Change, Data, Decision, Event, EventType,
    ExternalSource, Plan, Range, Run, Scope, Status, View, ViewRequest,
};
use guru_domain::marketing_view::disabled_tools;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::marketing::entries;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/calendar", get(get_calendar))
        .route("/projects/{id}/calendar/events", post(add_calendar_event))
        .route(
            "/projects/{id}/calendar/events/{event}",
            put(edit_calendar_event),
        )
        .route(
            "/projects/{id}/calendar/events/{event}/actions",
            post(act_on_calendar_event),
        )
        .route("/projects/{id}/calendar/plans", put(set_calendar_plan))
        .route("/projects/{id}/calendar/note", put(set_calendar_note))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct CalendarQuery {
    /// «Представление» (default «Все события»).
    pub scope: Option<Scope>,
    /// «Выбранный продукт» (product scope; default the first product).
    pub product: Option<Uuid>,
    /// The selected day `YYYY-MM-DD` (default today).
    pub date: Option<String>,
    /// «Показать» (default «Квартал»).
    pub range: Option<Range>,
    /// «Платформа»: a tool id.
    pub tool: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CalendarProduct {
    pub id: Uuid,
    pub name: String,
}

/// The calendar as the page shows it.
#[derive(Debug, Serialize, ToSchema)]
pub struct MarketingCalendar {
    /// «Сегодня … в HH:MM · <zone> (часовой пояс проекта)».
    pub time: String,
    pub zone: String,
    pub products: Vec<CalendarProduct>,
    /// «Примечание о периоде».
    pub note: String,
    pub view: View,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub creative_material_ids: Vec<Uuid>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub plan_activity_ids: Vec<Uuid>,
}

/// «Добавить действие» / «Редактировать мероприятие».
#[derive(Debug, Deserialize, ToSchema)]
pub struct CalendarEventInput {
    pub title: String,
    /// `YYYY-MM-DD`.
    pub date: String,
    /// «Начать подготовку»: `YYYY-MM-DD` or empty.
    #[serde(default)]
    pub preparation: String,
    #[serde(rename = "type")]
    pub kind: String,
    /// A tool id or empty («Без инструмента»).
    #[serde(default)]
    pub tool: String,
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub details: String,
    /// Empty = «Компания».
    #[serde(default)]
    pub product_ids: Vec<Uuid>,
    /// «Ежегодно в тот же день».
    #[serde(default)]
    pub yearly: bool,
    /// «Источник внешнего события»: «Ссылка», «Дата проверки», «География события».
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub checked: String,
    #[serde(default)]
    pub geography: String,
    /// Edits: the revision the page read.
    #[serde(default)]
    pub revision: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CalendarEventCreated {
    pub id: Uuid,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CalendarActionInput {
    pub action: Action,
    /// The occurrence `YYYY-MM-DD`.
    pub date: String,
    pub revision: String,
}

/// «Сохранить план» of an occasion.
#[derive(Debug, Deserialize, ToSchema)]
pub struct CalendarPlanInput {
    /// The stored key, `q4__unity_day`.
    pub key: String,
    /// `null` = «Компания».
    pub product_id: Option<Uuid>,
    /// `null` = «Выбрать решение».
    pub decision: Option<Decision>,
    #[serde(default)]
    pub campaign: String,
    #[serde(default)]
    pub preparation: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CalendarNoteInput {
    pub period: String,
}

fn revision(at: DateTime<Utc>) -> String {
    at.timestamp_micros().to_string()
}

fn parse_revision(value: &str) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp_micros(value.parse().ok()?)
}

fn to_event(r: &EventRow, runs: &[guru_db::calendar::RunRow]) -> Option<Event> {
    Some(Event {
        id: r.id,
        title: r.title.clone(),
        date: r.event_date,
        preparation: r.preparation_date,
        kind: EventType::parse(&r.event_type)?,
        tool: r.tool.clone(),
        format: r.format.clone(),
        details: r.details.clone(),
        product_ids: r.product_ids.clone(),
        yearly: r.yearly,
        status: Status::parse(&r.status)?,
        completed_at: r.completed_at,
        task_id: r.task_id,
        source: r
            .source_checked
            .filter(|_| !r.source_href.is_empty())
            .map(|checked| ExternalSource {
                href: r.source_href.clone(),
                checked,
                geography: r.source_geography.clone(),
            }),
        runs: runs
            .iter()
            .filter(|x| x.event_id == r.id)
            .filter_map(|x| {
                Some(Run {
                    date: x.run_date,
                    status: Status::parse(&x.status)?,
                    completed_at: x.completed_at,
                    task_id: x.task_id,
                })
            })
            .collect(),
        revision: revision(r.updated_at),
    })
}

fn to_plan(r: &PlanRow) -> Plan {
    Plan {
        key: r.template_key.clone(),
        product_id: r.product_id,
        decision: Decision::parse(&r.decision),
        campaign: r.campaign.clone(),
        preparation: r.preparation.clone(),
    }
}

/// The project's events (members only).
pub(crate) async fn events(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
) -> ApiResult<Vec<Event>> {
    let rows = guru_db::calendar::events(&state.pool, user.id, pid).await?;
    let runs = guru_db::calendar::runs(&state.pool, user.id, pid).await?;
    Ok(rows.iter().filter_map(|r| to_event(r, &runs)).collect())
}

pub(crate) async fn plans(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<Vec<Plan>> {
    Ok(guru_db::calendar::plans(&state.pool, user.id, pid)
        .await?
        .iter()
        .map(to_plan)
        .collect())
}

/// The project time zone (passport; Europe/Moscow by default), «now» in it and the passport geography.
async fn clock(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
) -> ApiResult<(domain::Clock, String)> {
    let profile = guru_db::profiles::get(&state.pool, user.id, pid).await?;
    let geography = profile
        .as_ref()
        .and_then(|p| p.geography.clone())
        .unwrap_or_default();
    let clock = domain::clock(profile.as_ref().map(|p| p.timezone.as_str()), Utc::now());
    Ok((clock, geography))
}

fn calendar_error(e: CalendarError) -> ApiError {
    let field = match e {
        CalendarError::Invalid => "event",
        CalendarError::External => "source",
        CalendarError::DateLocked => "date_locked",
        CalendarError::OwnerLocked => "owner_locked",
        CalendarError::Action => "action",
    };
    ApiError::validation(field, e.to_string())
}

fn conflict() -> ApiError {
    ApiError::Conflict(serde_json::json!({}))
}

fn scheduled_plan_event(
    row: guru_db::content_plan::ScheduledActivity,
    disabled: &std::collections::BTreeSet<String>,
) -> Option<Event> {
    use guru_domain::content_plan::{self, Activity, Kind, PlanScope, Row, Topic};
    let format = Row::parse(&row.row_key)?;
    let topic = Topic::parse(&row.topic)?;
    let scope = if row.product_id.is_some() {
        PlanScope::Product
    } else {
        PlanScope::Company
    };
    let activity = Activity {
        id: row.id,
        row: format,
        topic,
        message: row.message.clone(),
        scheduled: Some(row.scheduled_date),
    };
    if !content_plan::activity_available(&activity, scope, disabled) {
        return None;
    }
    let tool = match (format, topic) {
        (Row::PaidSearch, Topic::SearchAd) => "yandex_search",
        (Row::PaidSearch, Topic::NetworkAd) => "yandex_rsya",
        (Row::PaidReach, _) | (Row::Retarget, _) => "yandex_direct",
        (Row::Pr, _) => "pr",
        (Row::Cart, _) => "abandoned_cart",
        (Row::Email, _) => "email",
        (Row::Loyalty, _) => "loyalty",
        _ => "",
    };
    Some(Event {
        id: row.id,
        title: row.message,
        date: row.scheduled_date,
        preparation: None,
        kind: if format.kind() == Some(Kind::Paid) {
            EventType::Campaign
        } else {
            EventType::Content
        },
        tool: tool.to_owned(),
        format: format.key().to_owned(),
        details: String::new(),
        product_ids: row.product_id.into_iter().collect(),
        yearly: false,
        status: Status::Planned,
        completed_at: None,
        task_id: None,
        source: None,
        runs: Vec::new(),
        revision: format!("activity:{}", row.id),
    })
}

/// The calendar for a view: the quarter with its marks, the selected day, «План периода», the undated entries, the
/// due lists and the form's options.
#[utoipa::path(get, path = "/api/projects/{id}/calendar", tag = "calendar",
    params(("id" = Uuid, Path), CalendarQuery),
    responses((status = 200, body = MarketingCalendar), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn get_calendar(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<CalendarQuery>,
) -> ApiResult<Json<MarketingCalendar>> {
    let project = guru_db::projects::get_for_user(&state.pool, user.id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    let date = match q.date.as_deref().filter(|d| !d.is_empty()) {
        Some(d) => Some(
            guru_domain::passport_metrics::date(d)
                .ok_or_else(|| ApiError::validation("date", "expected YYYY-MM-DD"))?,
        ),
        None => None,
    };
    let pool = &state.pool;
    let (clock, geography) = clock(&state, &user, id).await?;
    let products = guru_db::catalog::list_products(pool, user.id, id).await?;
    let product_ids: Vec<Uuid> = products.iter().map(|p| p.id).collect();
    let marketing = guru_db::marketing::get(pool, user.id, id).await?;
    let (infra, channels, _) = entries(marketing.as_ref());
    let disabled = disabled_tools(&infra_rows(&infra), &channel_rows(&channels));
    let mut events = events(&state, &user, id).await?;
    let scheduled = guru_db::content_plan::scheduled_activities(pool, user.id, id)
        .await?
        .into_iter()
        .filter_map(|row| scheduled_plan_event(row, &disabled))
        .collect::<Vec<_>>();
    let plan_activity_ids = scheduled.iter().map(|event| event.id).collect();
    events.extend(scheduled);
    let plans = plans(&state, &user, id).await?;
    let tasks: Vec<Uuid> = guru_db::journal::list(pool, user.id, id)
        .await?
        .iter()
        .map(|t| t.id)
        .collect();
    let data = Data {
        today: clock.today,
        products: &product_ids,
        project_name: &project.name,
        geography: &geography,
        events: &events,
        plans: &plans,
        disabled: &disabled,
        tasks: &tasks,
    };
    let view = domain::view(
        &data,
        &ViewRequest {
            scope: q.scope.unwrap_or_default(),
            product: q.product,
            date,
            range: q.range.unwrap_or_default(),
            tool: q.tool.as_deref(),
        },
    );
    Ok(Json(MarketingCalendar {
        time: clock.time,
        zone: clock.zone,
        products: products
            .into_iter()
            .map(|p| CalendarProduct {
                id: p.id,
                name: p.name,
            })
            .collect(),
        note: guru_db::calendar::note(pool, user.id, id).await?,
        view,
        creative_material_ids: guru_db::implementation_creative::calendar_material_ids(pool, id)
            .await?,
        plan_activity_ids,
    }))
}

/// Validate the form for this project.
async fn input(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    body: &CalendarEventInput,
) -> ApiResult<domain::EventInput> {
    let products: Vec<Uuid> = guru_db::catalog::list_products(&state.pool, user.id, pid)
        .await?
        .iter()
        .map(|p| p.id)
        .collect();
    let (clock, geography) = clock(state, user, pid).await?;
    let raw = domain::RawInput {
        title: &body.title,
        date: &body.date,
        preparation: &body.preparation,
        kind: &body.kind,
        tool: &body.tool,
        format: &body.format,
        details: &body.details,
        product_ids: &body.product_ids,
        yearly: body.yearly,
        source: &body.source,
        checked: &body.checked,
        geography: &body.geography,
    };
    domain::validate(&raw, &products, &geography, clock.today).map_err(calendar_error)
}

fn values(input: &domain::EventInput) -> EventValues<'_> {
    EventValues {
        title: &input.title,
        date: input.date,
        preparation: input.preparation,
        event_type: input.kind.key(),
        tool: &input.tool,
        format: &input.format,
        details: &input.details,
        yearly: input.yearly,
        source_href: input.source.as_ref().map_or("", |s| s.href.as_str()),
        source_checked: input.source.as_ref().map(|s| s.checked),
        source_geography: input.source.as_ref().map_or("", |s| s.geography.as_str()),
        product_ids: &input.product_ids,
    }
}

/// «Утвердить мероприятие»: a new planned event.
#[utoipa::path(post, path = "/api/projects/{id}/calendar/events", tag = "calendar",
    request_body = CalendarEventInput,
    params(("id" = Uuid, Path)),
    responses((status = 201, body = CalendarEventCreated), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_calendar_event(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(body): Json<CalendarEventInput>,
) -> ApiResult<(StatusCode, Json<CalendarEventCreated>)> {
    require_project(&state, &user, id).await?;
    let input = input(&state, &user, id, &body).await?;
    let event_id = guru_db::new_id();
    guru_db::calendar::insert_event(&state.pool, id, event_id, &values(&input)).await?;
    Ok((
        StatusCode::CREATED,
        Json(CalendarEventCreated { id: event_id }),
    ))
}

async fn find_event(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    event: Uuid,
) -> ApiResult<Event> {
    events(state, user, pid)
        .await?
        .into_iter()
        .find(|e| e.id == event)
        .ok_or(ApiError::NotFound)
}

/// «Сохранить изменения»: 409 when the event changed since the page read it; 422 `date_locked` / `owner_locked`
/// when a task or an execution fixes the date, the repetition, the products or the tool.
#[utoipa::path(put, path = "/api/projects/{id}/calendar/events/{event}", tag = "calendar",
    request_body = CalendarEventInput,
    params(("id" = Uuid, Path), ("event" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn edit_calendar_event(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, event)): Path<(Uuid, Uuid)>,
    Json(body): Json<CalendarEventInput>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    let existing = find_event(&state, &user, id, event).await?;
    let expected = body
        .revision
        .as_deref()
        .and_then(parse_revision)
        .ok_or_else(conflict)?;
    if existing.revision != revision(expected) {
        return Err(conflict());
    }
    if existing.status == Status::Cancelled {
        return Err(calendar_error(CalendarError::Action));
    }
    let input = input(&state, &user, id, &body).await?;
    domain::check_edit(&existing, &input).map_err(calendar_error)?;
    if guru_db::implementation_creative::calendar_material_ids(&state.pool, id)
        .await?
        .contains(&event)
        && (existing.product_ids != input.product_ids
            || existing.kind != input.kind
            || existing.tool != input.tool
            || existing.format != input.format
            || existing.yearly != input.yearly
            || existing.title != input.title
            || existing.details != input.details)
    {
        return Err(ApiError::validation(
            "material",
            "Измените содержание и площадку в связанной версии контент-плана.",
        ));
    }
    if !guru_db::calendar::update_event(&state.pool, id, event, expected, &values(&input)).await? {
        return Err(conflict());
    }
    Ok(StatusCode::NO_CONTENT)
}

/// «Взять в работу», «Отметить выполненным», «Отменить», «Отменить серию» or «Создать связанную задачу» on one
/// occurrence.
#[utoipa::path(post, path = "/api/projects/{id}/calendar/events/{event}/actions", tag = "calendar",
    request_body = CalendarActionInput,
    params(("id" = Uuid, Path), ("event" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn act_on_calendar_event(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, event)): Path<(Uuid, Uuid)>,
    Json(body): Json<CalendarActionInput>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    let mut existing = find_event(&state, &user, id, event).await?;
    let expected = parse_revision(&body.revision).ok_or_else(conflict)?;
    if existing.revision != revision(expected) {
        return Err(conflict());
    }
    let date = guru_domain::passport_metrics::date(&body.date)
        .ok_or_else(|| calendar_error(CalendarError::Action))?;
    // A task that was deleted from the journal no longer counts.
    let tasks: Vec<Uuid> = guru_db::journal::list(&state.pool, user.id, id)
        .await?
        .iter()
        .map(|t| t.id)
        .collect();
    existing.task_id = existing.task_id.filter(|t| tasks.contains(t));
    for r in &mut existing.runs {
        r.task_id = r.task_id.filter(|t| tasks.contains(t));
    }
    let now = Utc::now();
    let run = existing.yearly.then_some(date);
    let change = domain::action(&existing, date, body.action, now).map_err(calendar_error)?;
    match change {
        Change::Task { title, due } => {
            let (mut tx, before) = guru_db::journal::begin(&state.pool, user.id, id)
                .await?
                .ok_or(ApiError::NotFound)?;
            let mut tasks: Vec<journal::Task> =
                before.iter().map(crate::routes::journal::to_task).collect();
            let task_id = guru_db::new_id();
            journal::add(&mut tasks, Section::New, task_id, &title, due, now)
                .map_err(|e| ApiError::Internal(e.to_string()))?;
            if !guru_db::calendar::apply(
                &mut tx,
                id,
                event,
                expected,
                &Write::Task { run, task_id },
            )
            .await?
            {
                return Err(conflict());
            }
            let after: Vec<guru_db::journal::Row> =
                tasks.iter().map(crate::routes::journal::to_row).collect();
            let before_tasks: Vec<journal::Task> =
                before.iter().map(crate::routes::journal::to_task).collect();
            let events = crate::routes::report::log_rows(guru_domain::report_history::journal_log(
                &before_tasks,
                &tasks,
            ));
            guru_db::journal::commit(tx, id, &before, &after, &events).await?;
        }
        other => {
            let write = match other {
                Change::Series => Write::Series,
                Change::Status {
                    status,
                    completed_at,
                } => Write::Status {
                    run,
                    status: status.key(),
                    completed_at,
                },
                Change::Task { .. } => unreachable!("handled above"),
            };
            let mut tx = state.pool.begin().await?;
            if !guru_db::calendar::apply(&mut tx, id, event, expected, &write).await? {
                return Err(conflict());
            }
            tx.commit().await?;
        }
    }
    Ok(StatusCode::NO_CONTENT)
}

/// «Сохранить план» of a catalogue occasion for the company or a product; an empty plan is removed.
#[utoipa::path(put, path = "/api/projects/{id}/calendar/plans", tag = "calendar",
    request_body = CalendarPlanInput,
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_calendar_plan(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(body): Json<CalendarPlanInput>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    if domain::template(&body.key).is_none() {
        return Err(ApiError::validation("key", "unknown occasion"));
    }
    if let Some(product) = body.product_id {
        let products = guru_db::catalog::list_products(&state.pool, user.id, id).await?;
        if !products.iter().any(|p| p.id == product) {
            return Err(ApiError::validation("product_id", "unknown product"));
        }
    }
    if body.campaign.chars().count() > 2000 || body.preparation.chars().count() > 2000 {
        return Err(ApiError::validation("campaign", "too long"));
    }
    guru_db::calendar::save_plan(
        &state.pool,
        id,
        &PlanRow {
            product_id: body.product_id,
            template_key: body.key,
            decision: body.decision.map_or("", Decision::key).into(),
            campaign: body.campaign,
            preparation: body.preparation,
        },
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// «Сохранить примечание»: «Примечание о периоде».
#[utoipa::path(put, path = "/api/projects/{id}/calendar/note", tag = "calendar",
    request_body = CalendarNoteInput,
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_calendar_note(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(body): Json<CalendarNoteInput>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    if body.period.chars().count() > 500 {
        return Err(ApiError::validation("period", "too long"));
    }
    guru_db::calendar::save_note(&state.pool, id, &body.period).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// docs «Gate 5 counts»: the company's calendar over the forecast period `from..=to`.
pub(crate) async fn forecast_counts(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> ApiResult<(i64, i64)> {
    let events = events(state, user, pid).await?;
    let plans = plans(state, user, pid).await?;
    let (planned, done) = domain::forecast_counts(&events, &plans, from, to);
    Ok((planned as i64, done as i64))
}

/// What the report «Действия календаря» reads: today in the project time zone, the events and the tools disabled
/// in Gate 0.
pub(crate) async fn report_inputs(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
) -> ApiResult<(NaiveDate, Vec<Event>, std::collections::BTreeSet<String>)> {
    let (clock, _) = clock(state, user, pid).await?;
    let marketing = guru_db::marketing::get(&state.pool, user.id, pid).await?;
    let (infra, channels, _) = entries(marketing.as_ref());
    let disabled = disabled_tools(&infra_rows(&infra), &channel_rows(&channels));
    Ok((clock.today, events(state, user, pid).await?, disabled))
}

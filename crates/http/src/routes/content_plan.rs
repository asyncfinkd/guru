//! Gate 3 «Реализация» · «Контент-план · Компания» «Единый план продвижения» (docs/domain/02-gates-3-5.md
//! «Контент-план · Компания»): the period, the priorities, the base composition, the progress, the three direction
//! tables with their activities and the tool groups docked under activities.

use std::collections::BTreeSet;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, put};
use axum::{Json, Router};
use chrono::NaiveDate;
use guru_domain::content_plan::{
    self as domain, Activity, BaseAd, BaseFormat, Kind, PeriodUnit, PlanError, Platform, Priority,
    Progress, Row, Topic, VolumeLine,
};
use guru_domain::implementation_blog::{ArticleField, article_ready};
use guru_domain::implementation_message::Stage;
use guru_domain::implementation_tools::{self as tools, Group};
use guru_domain::marketing::{channel_rows, infra_rows};
use guru_domain::marketing_view::disabled_tools;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::implementation_blog::articles;
use crate::routes::marketing::entries;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/implementation/plan", get(get_content_plan))
        .route(
            "/projects/{id}/implementation/plan/period",
            put(set_plan_period),
        )
        .route(
            "/projects/{id}/implementation/plan/base",
            put(set_plan_base),
        )
        .route(
            "/projects/{id}/implementation/plan/activities",
            axum::routing::post(add_plan_activity),
        )
        .route(
            "/projects/{id}/implementation/plan/activities/{activity}",
            delete(delete_plan_activity).patch(set_plan_activity_date),
        )
        .route(
            "/projects/{id}/implementation/plan/tools",
            put(set_plan_tool_dock),
        )
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct PlanQuery {
    /// «Приоритеты продвижения» (a view setting; default «Обязательный минимум»).
    pub priority: Option<Priority>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanPeriodView {
    /// «Количество».
    pub count: u32,
    /// «Единица периода».
    pub unit: PeriodUnit,
    /// The first day of the period.
    pub start: NaiveDate,
    /// The last day of the period.
    pub end: NaiveDate,
    /// The period in weeks (a month is 52/12).
    pub weeks: f64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanTopicView {
    pub topic: Topic,
    /// The activity planned with this topic for the current final message (the topic's ✓, «Открыть активность»).
    pub activity: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanRowView {
    pub row: Row,
    /// Activities only: «Собственные», «Платные», «Внешние».
    pub kind: Option<Kind>,
    /// «Базовый план», else «Дополнительно».
    pub base: bool,
    /// Shown for the priority.
    pub visible: bool,
    /// «Объём контента»: the value and the note.
    pub volume: VolumeLine,
    pub note: VolumeLine,
    pub topics: Vec<PlanTopicView>,
    /// «Идеи»: the ideas (formats) or planned activities of the row.
    pub count: u32,
    /// Formats only: the platforms Gate 0 did not switch off.
    pub platforms: Vec<Platform>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanActivityView {
    pub id: Uuid,
    pub row: Row,
    /// «Собственные», «Платные», «Внешние» (paid activities wait for their campaign settings).
    pub kind: Option<Kind>,
    pub topic: Topic,
    /// «Идея №N»: the place among the project's planned activities.
    pub number: u32,
    /// The final message the activity was planned with.
    pub message: String,
    /// «Дата планирования».
    pub scheduled_date: Option<NaiveDate>,
    /// «Запланировано» (with a date), else «Черновик».
    pub planned: bool,
    /// Shown for the priority (follows its row).
    pub visible: bool,
    /// «Открыть инструмент»: the tool group this activity can dock.
    pub tool: Option<Group>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanDirectionView {
    /// «Знакомство», «Выбор», «Удержание».
    pub direction: Stage,
    /// The chosen final message of the stage («Что мы доносим до клиента · Компания»); `null` = «Сообщение не
    /// выбрано» and «Перейти к этапу ↗».
    pub message: Option<String>,
    /// The section is shown: one of its rows is shown for the priority.
    pub visible: bool,
    pub rows: Vec<PlanRowView>,
    /// «Сформированные идеи»: the planned activities of the direction, in planning order.
    pub activities: Vec<PlanActivityView>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanDockView {
    pub group: Group,
    /// The activity the group is docked under.
    pub activity: Uuid,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ContentPlan {
    pub period: PlanPeriodView,
    pub priority: Priority,
    /// «Формат для этапа «Выбор»».
    pub base_format: BaseFormat,
    /// «Основная реклама».
    pub base_ad: BaseAd,
    /// «Базовая норма: N публикаций за период».
    pub progress: Progress,
    pub directions: Vec<PlanDirectionView>,
    /// Tool groups docked under activities; the others are parked.
    pub docks: Vec<PlanDockView>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlanPeriodInput {
    /// 1–999.
    pub count: i64,
    pub unit: PeriodUnit,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlanBaseInput {
    pub format: BaseFormat,
    pub ad: BaseAd,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlanActivityInput {
    pub row: Row,
    pub topic: Topic,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanActivityCreated {
    pub id: Uuid,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlanActivityDateInput {
    /// `null` clears the date.
    pub scheduled_date: Option<NaiveDate>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlanToolDockInput {
    pub group: Group,
    /// The activity to dock the group under; `null` parks it.
    pub activity: Option<Uuid>,
}

pub(crate) struct Context {
    pub(crate) disabled: BTreeSet<String>,
    pub(crate) settings: Option<guru_db::content_plan::Settings>,
    pub(crate) activities: Vec<Activity>,
    pub(crate) messages: Vec<(Stage, Option<String>)>,
}

pub(crate) async fn context(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<Context> {
    let pool = &state.pool;
    let marketing = guru_db::marketing::get(pool, user.id, pid).await?;
    let (infra, channels, _) = entries(marketing.as_ref());
    let disabled = disabled_tools(&infra_rows(&infra), &channel_rows(&channels));
    let settings = guru_db::content_plan::settings(pool, user.id, pid).await?;
    let activities = guru_db::content_plan::activities(pool, user.id, pid)
        .await?
        .into_iter()
        .filter_map(|a| {
            Some(Activity {
                id: a.id,
                row: Row::parse(&a.row_key)?,
                topic: Topic::parse(&a.topic)?,
                message: a.message,
                scheduled: a.scheduled_date,
            })
        })
        .collect();
    let stored = guru_db::implementation_message::list(pool, user.id, pid, "company").await?;
    let messages = Stage::ALL
        .into_iter()
        .map(|stage| {
            let text = stored
                .iter()
                .find(|r| r.stage == stage.key())
                .and_then(|r| {
                    let slot = usize::try_from(r.selected?).ok()?;
                    r.variants.get(slot).cloned()
                })
                .filter(|t| !t.trim().is_empty());
            (stage, text)
        })
        .collect();
    Ok(Context {
        disabled,
        settings,
        activities,
        messages,
    })
}

/// The saved period (from today, UTC) and the resolved base composition.
pub(crate) fn period_and_base(
    settings: Option<&guru_db::content_plan::Settings>,
    disabled: &BTreeSet<String>,
) -> (domain::Period, domain::Base) {
    let (count, unit) = settings.map_or((1, PeriodUnit::Week), |s| {
        (
            u32::try_from(s.period_count).unwrap_or(1),
            PeriodUnit::parse(&s.period_unit).unwrap_or_default(),
        )
    });
    let period = domain::period(count, unit, chrono::Utc::now().date_naive());
    let base = domain::base(
        settings
            .and_then(|s| s.base_format.as_deref())
            .and_then(BaseFormat::parse),
        settings
            .and_then(|s| s.base_ad.as_deref())
            .and_then(BaseAd::parse),
        disabled,
    );
    (period, base)
}

fn group_visible(group: Group, disabled: &BTreeSet<String>) -> bool {
    tools::TOOLS
        .iter()
        .any(|d| d.group == group && tools::visible(d.tool, disabled))
}

async fn view(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    priority: Priority,
) -> ApiResult<ContentPlan> {
    let Context {
        disabled,
        settings,
        activities,
        messages,
    } = context(state, user, pid).await?;
    let (period, base) = period_and_base(settings.as_ref(), &disabled);

    // «Создано» of the company: ready blog articles of the period. Publications are not ported («Опубликовано» 0).
    let blog = articles(guru_db::implementation_blog::list(&state.pool, user.id, pid).await?);
    let created = blog
        .iter()
        .filter(|a| article_ready(a))
        .filter_map(|a| domain::article_day(a.get(ArticleField::PublicationDate), a.id))
        .filter(|d| (period.start..=period.end).contains(d))
        .count() as u32;
    let progress = domain::progress(period.weeks, (created, 0), (0, 0));

    let directions = messages
        .into_iter()
        .map(|(direction, message)| {
            let rows: Vec<PlanRowView> = domain::direction_rows(direction)
                .into_iter()
                .filter(|row| !domain::excluded(*row, &disabled))
                .map(|row| {
                    let (volume, note) = domain::volume(row, base, priority, period.weeks);
                    let counted = domain::row_activities(row, &activities, &disabled);
                    PlanRowView {
                        row,
                        kind: row.kind(),
                        base: domain::is_base(row, base, priority),
                        visible: domain::visible(row, base, priority),
                        volume,
                        note,
                        topics: domain::topics(row, &disabled)
                            .into_iter()
                            .map(|topic| PlanTopicView {
                                topic,
                                activity: message.as_deref().and_then(|m| {
                                    domain::existing(row, topic, m, &activities).map(|a| a.id)
                                }),
                            })
                            .collect(),
                        count: counted.len() as u32,
                        platforms: domain::platforms(row, &disabled),
                    }
                })
                .collect();
            let listed: Vec<PlanActivityView> = activities
                .iter()
                .enumerate()
                .filter(|(_, a)| {
                    a.row.direction() == direction
                        && !domain::excluded(a.row, &disabled)
                        && domain::topics(a.row, &disabled).contains(&a.topic)
                })
                .map(|(index, a)| PlanActivityView {
                    id: a.id,
                    row: a.row,
                    kind: a.row.kind(),
                    topic: a.topic,
                    number: index as u32 + 1,
                    message: a.message.clone(),
                    scheduled_date: a.scheduled,
                    planned: a.scheduled.is_some(),
                    visible: domain::visible(a.row, base, priority),
                    tool: a.row.tool_group().filter(|g| group_visible(*g, &disabled)),
                })
                .collect();
            PlanDirectionView {
                direction,
                visible: rows.iter().any(|r| r.visible),
                message,
                rows,
                activities: listed,
            }
        })
        .collect();

    let docks = guru_db::content_plan::docks(&state.pool, user.id, pid)
        .await?
        .into_iter()
        .filter_map(|d| {
            Some(PlanDockView {
                group: domain::parse_group(&d.tool_group)?,
                activity: d.activity_id,
            })
        })
        .collect();

    Ok(ContentPlan {
        period: PlanPeriodView {
            count: period.count,
            unit: period.unit,
            start: period.start,
            end: period.end,
            weeks: period.weeks,
        },
        priority,
        base_format: base.format,
        base_ad: base.ad,
        progress,
        directions,
        docks,
    })
}

fn invalid(e: PlanError) -> ApiError {
    let field = match e {
        PlanError::NotAnActivity | PlanError::Excluded => "row",
        PlanError::UnknownTopic | PlanError::Duplicate => "topic",
        PlanError::NoMessage => "message",
        PlanError::PeriodOutOfRange => "count",
        PlanError::NoTool => "group",
    };
    ApiError::validation(field, e.to_string())
}

/// «Контент-план · Компания»: the plan for the priority.
#[utoipa::path(get, path = "/api/projects/{id}/implementation/plan", tag = "implementation",
    params(("id" = Uuid, Path), PlanQuery),
    responses((status = 200, body = ContentPlan), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_content_plan(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(query): Query<PlanQuery>,
) -> ApiResult<Json<ContentPlan>> {
    require_project(&state, &user, id).await?;
    Ok(Json(
        view(&state, &user, id, query.priority.unwrap_or_default()).await?,
    ))
}

/// «Период планирования»: «Количество» (1–999) and «Единица периода».
#[utoipa::path(put, path = "/api/projects/{id}/implementation/plan/period", tag = "implementation",
    request_body = PlanPeriodInput, params(("id" = Uuid, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_plan_period(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<PlanPeriodInput>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    let count = domain::period_count(input.count).map_err(invalid)?;
    guru_db::content_plan::set_period(&state.pool, id, count as i32, input.unit.key()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// «Состав базового плана»: «Формат для этапа «Выбор»» and «Основная реклама».
#[utoipa::path(put, path = "/api/projects/{id}/implementation/plan/base", tag = "implementation",
    request_body = PlanBaseInput, params(("id" = Uuid, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_plan_base(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<PlanBaseInput>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    guru_db::content_plan::set_base(
        &state.pool,
        id,
        Some(input.format.key()),
        Some(input.ad.key()),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// «Запланировать»: plans an activity of a row with a topic and the stage's chosen final message.
#[utoipa::path(post, path = "/api/projects/{id}/implementation/plan/activities", tag = "implementation",
    request_body = PlanActivityInput, params(("id" = Uuid, Path)),
    responses((status = 201, body = PlanActivityCreated), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_plan_activity(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<PlanActivityInput>,
) -> ApiResult<(StatusCode, Json<PlanActivityCreated>)> {
    require_project(&state, &user, id).await?;
    let ctx = context(&state, &user, id).await?;
    let message = ctx
        .messages
        .iter()
        .find(|(stage, _)| *stage == input.row.direction())
        .and_then(|(_, m)| m.as_deref());
    let message = domain::plan(
        input.row,
        input.topic,
        message,
        &ctx.activities,
        &ctx.disabled,
    )
    .map_err(invalid)?;
    let activity = Uuid::now_v7();
    guru_db::content_plan::add_activity(
        &state.pool,
        id,
        activity,
        input.row.key(),
        input.topic.key(),
        &message,
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(PlanActivityCreated { id: activity }),
    ))
}

/// «Дата планирования» of an activity.
#[utoipa::path(patch, path = "/api/projects/{id}/implementation/plan/activities/{activity}", tag = "implementation",
    request_body = PlanActivityDateInput, params(("id" = Uuid, Path), ("activity" = Uuid, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_plan_activity_date(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, activity)): Path<(Uuid, Uuid)>,
    Json(input): Json<PlanActivityDateInput>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    if guru_db::content_plan::set_activity_date(&state.pool, id, activity, input.scheduled_date)
        .await?
    {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

/// «Удалить активность»; a tool group docked under it is parked.
#[utoipa::path(delete, path = "/api/projects/{id}/implementation/plan/activities/{activity}", tag = "implementation",
    params(("id" = Uuid, Path), ("activity" = Uuid, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn delete_plan_activity(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, activity)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    if guru_db::content_plan::delete_activity(&state.pool, id, activity).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

/// «Открыть инструмент»: docks a tool group under one of its activities, or parks it (`activity: null`).
#[utoipa::path(put, path = "/api/projects/{id}/implementation/plan/tools", tag = "implementation",
    request_body = PlanToolDockInput, params(("id" = Uuid, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_plan_tool_dock(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<PlanToolDockInput>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    let key = domain::group_key(input.group).ok_or_else(|| invalid(PlanError::NoTool))?;
    if let Some(activity) = input.activity {
        let ctx = context(&state, &user, id).await?;
        let found = ctx
            .activities
            .iter()
            .find(|a| a.id == activity)
            .ok_or(ApiError::NotFound)?;
        if domain::dock_group(found).map_err(invalid)? != input.group {
            return Err(invalid(PlanError::NoTool));
        }
    }
    guru_db::content_plan::set_dock(&state.pool, id, key, input.activity).await?;
    Ok(StatusCode::NO_CONTENT)
}

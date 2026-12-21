//! Gate 3 «Реализация» · «Контент-план · Компания» «Единый план продвижения» (docs/domain/02-gates-3-5.md
//! «Контент-план · Компания»): the period, the priorities, the base composition, the progress, the three direction
//! tables with their activities and the tool groups docked under activities. «Контент-план · Продукт/Услуга» (docs
//! «Контент-план · Продукт/Услуга») is the same plan for one catalog product under `/products/{product_id}/…`: its
//! own settings and activities (paid only), the product's final message, the whole base norm, no tool docking.

use std::collections::{BTreeMap, BTreeSet};

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, put};
use axum::{Json, Router};
use chrono::NaiveDate;
use guru_domain::content_plan::{
    self as domain, Activity, BaseAd, BaseFormat, Kind, PeriodUnit, PlanError, PlanScope, Platform,
    Priority, Progress, Row, Topic, VolumeLine,
};
use guru_domain::implementation_blog::{ArticleField, article_ready};
use guru_domain::implementation_message::{Scope, Stage};
use guru_domain::implementation_tools::{self as tools, Group};
use guru_domain::marketing::{channel_rows, infra_rows};
use guru_domain::marketing_view::disabled_tools;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::implementation::require_scope;
use crate::routes::implementation_blog::articles;
use crate::routes::marketing::entries;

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
        .route("/projects/{id}/implementation/plan/activities/{activity}/creative", put(bind_company_activity_creative))
        .route("/projects/{id}/products/{product_id}/implementation/plan/activities/{activity}/creative", put(bind_product_activity_creative))
        .route(
            "/projects/{id}/implementation/plan/tools",
            put(set_plan_tool_dock),
        )
        .route(
            "/projects/{id}/products/{product_id}/implementation/plan",
            get(get_product_content_plan),
        )
        .route(
            "/projects/{id}/products/{product_id}/implementation/plan/period",
            put(set_product_plan_period),
        )
        .route(
            "/projects/{id}/products/{product_id}/implementation/plan/base",
            put(set_product_plan_base),
        )
        .route(
            "/projects/{id}/products/{product_id}/implementation/plan/activities",
            axum::routing::post(add_product_plan_activity),
        )
        .route(
            "/projects/{id}/products/{product_id}/implementation/plan/activities/{activity}",
            delete(delete_product_plan_activity).patch(set_product_plan_activity_date),
        )
}

/// The plan's level for the domain rules.
pub(crate) fn plan_scope(scope: Scope) -> PlanScope {
    match scope {
        Scope::Company => PlanScope::Company,
        Scope::Product(_) => PlanScope::Product,
    }
}

/// The stored owner of the plan rows: `None` = the company.
pub(crate) fn product_of(scope: Scope) -> Option<Uuid> {
    match scope {
        Scope::Company => None,
        Scope::Product(id) => Some(id),
    }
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
    /// Format and paid reach platforms enabled in Gate 0.
    pub platforms: Vec<Platform>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanActivityView {
    pub id: Uuid,
    pub row: Row,
    /// «Собственные», «Платные», «Внешние» (paid activities wait for their campaign settings).
    pub kind: Option<Kind>,
    pub topic: Topic,
    /// «Идея №N»: the place among the plan's planned activities.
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creative_id: Option<Uuid>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub creative_stale: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanDirectionView {
    /// «Знакомство», «Выбор», «Удержание».
    pub direction: Stage,
    /// The chosen final message of the stage («Что мы доносим до клиента · Компания», a product plan: «… ·
    /// Продукт/Услуга»); `null` = «Сообщение не выбрано» and «Перейти к этапу ↗».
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
    /// Tool groups docked under activities; the others are parked (a product plan docks none).
    pub docks: Vec<PlanDockView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creative_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlanPeriodInput {
    /// 1–999.
    pub count: i64,
    pub unit: PeriodUnit,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlanBaseInput {
    /// Omit to keep the current format.
    pub format: Option<BaseFormat>,
    /// Omit to keep the current advertising choice.
    pub ad: Option<BaseAd>,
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
    creative_id: Option<Uuid>,
    creative_current: bool,
    creative_links: BTreeMap<Uuid, Uuid>,
}

/// The plan's inputs: Gate 0 visibility, the settings and activities of the scope, its final messages.
pub(crate) async fn context(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
) -> ApiResult<Context> {
    let pool = &state.pool;
    let marketing = guru_db::marketing::get(pool, user.id, pid).await?;
    let (infra, channels, _) = entries(marketing.as_ref());
    let disabled = disabled_tools(&infra_rows(&infra), &channel_rows(&channels));
    let product = product_of(scope);
    let settings = guru_db::content_plan::settings(pool, user.id, pid, product).await?;
    let stored_activities = guru_db::content_plan::activities(pool, user.id, pid, product).await?;
    let creative_links = stored_activities
        .iter()
        .filter_map(|row| row.creative_id.map(|version| (row.id, version)))
        .collect();
    let activities = stored_activities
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
    let stored = guru_db::implementation_message::list(pool, user.id, pid, &scope.key()).await?;
    let approved =
        guru_db::implementation_creative::latest(pool, user.id, pid, &scope.key()).await?;
    let creative_current = if let Some(creative) = &approved {
        creative.source_revision
            == super::implementation_creative::source_revision(state, user, pid, scope).await?
    } else {
        false
    };
    let creative_id = approved.as_ref().map(|row| row.id);
    let headline = approved
        .as_ref()
        .and_then(|row| row.content.0.get("headline"))
        .and_then(serde_json::Value::as_str);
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
            (stage, headline.map(str::to_owned).or(text))
        })
        .collect();
    Ok(Context {
        disabled,
        settings,
        activities,
        messages,
        creative_id,
        creative_current,
        creative_links,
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
    scope: Scope,
    priority: Priority,
) -> ApiResult<ContentPlan> {
    let Context {
        disabled,
        settings,
        activities,
        messages,
        creative_id,
        creative_current,
        creative_links,
    } = context(state, user, pid, scope).await?;
    let (period, base) = period_and_base(settings.as_ref(), &disabled);
    let level = plan_scope(scope);

    // «Создано» of the company: ready blog articles of the period (SEO articles belong to the company blog). The
    // product side counts SMM publications, which are not ported (0, also «Опубликовано»).
    let created = match scope {
        Scope::Company => {
            let blog =
                articles(guru_db::implementation_blog::list(&state.pool, user.id, pid).await?);
            blog.iter()
                .filter(|a| article_ready(a))
                .filter_map(|a| domain::article_day(a.get(ArticleField::PublicationDate), a.id))
                .filter(|d| (period.start..=period.end).contains(d))
                .count() as u32
        }
        Scope::Product(_) => 0,
    };
    let progress = domain::progress(period.weeks, level, (created, 0), (0, 0));

    let directions = messages
        .into_iter()
        .map(|(direction, message)| {
            let rows: Vec<PlanRowView> = domain::direction_rows(direction)
                .into_iter()
                .filter(|row| !domain::excluded(*row, level, &disabled))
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
                        && domain::activity_available(a, level, &disabled)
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
                    creative_id: creative_links.get(&a.id).copied(),
                    creative_stale: creative_links
                        .get(&a.id)
                        .is_some_and(|id| Some(*id) != creative_id || !creative_current),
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

    let docks = match scope {
        Scope::Company => guru_db::content_plan::docks(&state.pool, user.id, pid).await?,
        Scope::Product(_) => Vec::new(),
    }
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
        creative_id: creative_id.filter(|_| creative_current),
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

async fn get_plan(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
    query: PlanQuery,
) -> ApiResult<Json<ContentPlan>> {
    require_scope(state, user, pid, scope).await?;
    Ok(Json(
        view(state, user, pid, scope, query.priority.unwrap_or_default()).await?,
    ))
}

async fn set_period(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
    input: PlanPeriodInput,
) -> ApiResult<StatusCode> {
    require_scope(state, user, pid, scope).await?;
    let count = domain::period_count(input.count).map_err(invalid)?;
    guru_db::content_plan::set_period(
        &state.pool,
        pid,
        product_of(scope),
        count as i32,
        input.unit.key(),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn set_base(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
    input: PlanBaseInput,
) -> ApiResult<StatusCode> {
    require_scope(state, user, pid, scope).await?;
    if input.format.is_none() && input.ad.is_none() {
        return Err(ApiError::validation(
            "format",
            "Укажите формат или основную рекламу.",
        ));
    }
    guru_db::content_plan::set_base(
        &state.pool,
        pid,
        product_of(scope),
        input.format.map(|format| format.key()),
        input.ad.map(|ad| ad.key()),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn add_activity(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
    input: PlanActivityInput,
) -> ApiResult<(StatusCode, Json<PlanActivityCreated>)> {
    require_scope(state, user, pid, scope).await?;
    let ctx = context(state, user, pid, scope).await?;
    if ctx.creative_id.is_some() && !ctx.creative_current {
        return Err(ApiError::validation(
            "creative",
            "Проверьте изменившиеся источники креатива.",
        ));
    }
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
        plan_scope(scope),
        &ctx.disabled,
    )
    .map_err(invalid)?;
    let activity = Uuid::now_v7();
    guru_db::content_plan::add_activity(
        &state.pool,
        guru_db::content_plan::NewActivity {
            project_id: pid,
            product: product_of(scope),
            id: activity,
            row: input.row.key(),
            topic: input.topic.key(),
            message: &message,
            creative: ctx.creative_id,
        },
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(PlanActivityCreated { id: activity }),
    ))
}

async fn set_activity_date(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
    activity: Uuid,
    input: PlanActivityDateInput,
) -> ApiResult<StatusCode> {
    require_scope(state, user, pid, scope).await?;
    if guru_db::content_plan::set_activity_date(
        &state.pool,
        pid,
        product_of(scope),
        activity,
        input.scheduled_date,
    )
    .await?
    {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

async fn delete_activity(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
    activity: Uuid,
) -> ApiResult<StatusCode> {
    require_scope(state, user, pid, scope).await?;
    if guru_db::content_plan::delete_activity(&state.pool, pid, product_of(scope), activity).await?
    {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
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
    get_plan(&state, &user, id, Scope::Company, query).await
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
    set_period(&state, &user, id, Scope::Company, input).await
}

/// «Состав базового плана»: «Формат для этапа «Выбор»» and «Основная реклама».
#[utoipa::path(put, path = "/api/projects/{id}/implementation/plan/base", tag = "implementation",
    request_body = PlanBaseInput, params(("id" = Uuid, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_plan_base(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<PlanBaseInput>,
) -> ApiResult<StatusCode> {
    set_base(&state, &user, id, Scope::Company, input).await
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
    add_activity(&state, &user, id, Scope::Company, input).await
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
    set_activity_date(&state, &user, id, Scope::Company, activity, input).await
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
    delete_activity(&state, &user, id, Scope::Company, activity).await
}

/// «Контент-план · Продукт/Услуга»: the product's own plan for the priority (paid activities only, the product's
/// final message, «Продукт / Услуга · 100%»).
#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/implementation/plan", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), PlanQuery),
    responses((status = 200, body = ContentPlan), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_content_plan(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Query(query): Query<PlanQuery>,
) -> ApiResult<Json<ContentPlan>> {
    get_plan(&state, &user, id, Scope::Product(product_id), query).await
}

/// «Период планирования» of the product's plan.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/plan/period", tag = "implementation",
    request_body = PlanPeriodInput, params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_plan_period(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<PlanPeriodInput>,
) -> ApiResult<StatusCode> {
    set_period(&state, &user, id, Scope::Product(product_id), input).await
}

/// «Состав базового плана» of the product's plan.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/plan/base", tag = "implementation",
    request_body = PlanBaseInput, params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_plan_base(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<PlanBaseInput>,
) -> ApiResult<StatusCode> {
    set_base(&state, &user, id, Scope::Product(product_id), input).await
}

/// «Запланировать» in the product's plan: a paid activity with the product's chosen final message.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/implementation/plan/activities", tag = "implementation",
    request_body = PlanActivityInput, params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 201, body = PlanActivityCreated), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_product_plan_activity(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<PlanActivityInput>,
) -> ApiResult<(StatusCode, Json<PlanActivityCreated>)> {
    add_activity(&state, &user, id, Scope::Product(product_id), input).await
}

/// «Дата планирования» of an activity of the product's plan.
#[utoipa::path(patch, path = "/api/projects/{id}/products/{product_id}/implementation/plan/activities/{activity}", tag = "implementation",
    request_body = PlanActivityDateInput, params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("activity" = Uuid, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_product_plan_activity_date(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, activity)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<PlanActivityDateInput>,
) -> ApiResult<StatusCode> {
    set_activity_date(
        &state,
        &user,
        id,
        Scope::Product(product_id),
        activity,
        input,
    )
    .await
}

/// «Удалить активность» of the product's plan.
#[utoipa::path(delete, path = "/api/projects/{id}/products/{product_id}/implementation/plan/activities/{activity}", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("activity" = Uuid, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn delete_product_plan_activity(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, activity)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    delete_activity(&state, &user, id, Scope::Product(product_id), activity).await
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
    require_scope(&state, &user, id, Scope::Company).await?;
    let key = domain::group_key(input.group).ok_or_else(|| invalid(PlanError::NoTool))?;
    if let Some(activity) = input.activity {
        let ctx = context(&state, &user, id, Scope::Company).await?;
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

#[derive(Debug, Deserialize, ToSchema)]
pub struct ActivityCreativeInput {
    pub creative_id: Uuid,
}

async fn bind_activity_creative(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    scope: Scope,
    activity: Uuid,
    input: ActivityCreativeInput,
) -> ApiResult<StatusCode> {
    require_scope(state, user, project, scope).await?;
    let creative = super::implementation_creative::view(state, user, project, scope)
        .await?
        .approved;
    if creative.is_none_or(|version| version.id != input.creative_id || version.stale) {
        return Err(ApiError::validation(
            "creative_id",
            "Утвердите текущий креатив.",
        ));
    }
    if !guru_db::content_plan::bind_creative(
        &state.pool,
        project,
        product_of(scope),
        activity,
        input.creative_id,
    )
    .await?
    {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(put,path="/api/projects/{id}/implementation/plan/activities/{activity}/creative",tag="implementation",params(("id"=Uuid,Path),("activity"=Uuid,Path)),request_body=ActivityCreativeInput,responses((status=204),(status=401,body=ErrorBody),(status=404,body=ErrorBody),(status=422,body=ErrorBody)))]
pub async fn bind_company_activity_creative(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, activity)): Path<(Uuid, Uuid)>,
    Json(input): Json<ActivityCreativeInput>,
) -> ApiResult<StatusCode> {
    bind_activity_creative(&state, &user, id, Scope::Company, activity, input).await
}

#[utoipa::path(put,path="/api/projects/{id}/products/{product_id}/implementation/plan/activities/{activity}/creative",tag="implementation",params(("id"=Uuid,Path),("product_id"=Uuid,Path),("activity"=Uuid,Path)),request_body=ActivityCreativeInput,responses((status=204),(status=401,body=ErrorBody),(status=404,body=ErrorBody),(status=422,body=ErrorBody)))]
pub async fn bind_product_activity_creative(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product, activity)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<ActivityCreativeInput>,
) -> ApiResult<StatusCode> {
    bind_activity_creative(&state, &user, id, Scope::Product(product), activity, input).await
}

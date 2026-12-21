//! Gate 0 «Цель проекта и ограничения»: company goals and economics.
//! Rules: docs/domain/01-gates-0-2.md «Цель проекта и ограничения».

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::catalog::UpdateOutcome;
use guru_db::goals::{
    ActivateOutcome, ActivationRules, EconomicsOutcome, EconomicsRow, GoalRow, GoalValues,
};
use guru_domain::goal::{self, GoalError, GoalFields};
use guru_domain::money;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::starting_point::{conflict, require_project, text_error};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/goals", get(list_goals).post(create_goal))
        .route("/projects/{id}/goals/{goal_id}", patch(update_goal))
        .route("/projects/{id}/goals/{goal_id}/primary", post(make_primary))
        .route("/projects/{id}/goals/{goal_id}/archive", post(archive_goal))
        .route("/projects/{id}/goals/{goal_id}/restore", post(restore_goal))
        .route(
            "/projects/{id}/economics",
            get(get_economics).put(save_economics),
        )
}

const RULES: ActivationRules = ActivationRules {
    can_activate: goal::can_activate,
    becomes_primary: goal::becomes_primary,
};

fn limit_reached() -> ApiError {
    ApiError::validation("goals", "Максимум 3 активные цели.")
}

/// «Основной показатель».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum GoalMetric {
    Leads,
    Sales,
    Revenue,
    Profit,
    Cpl,
    Cpa,
    Roi,
}

impl From<goal::Metric> for GoalMetric {
    fn from(m: goal::Metric) -> Self {
        match m {
            goal::Metric::Leads => GoalMetric::Leads,
            goal::Metric::Sales => GoalMetric::Sales,
            goal::Metric::Revenue => GoalMetric::Revenue,
            goal::Metric::Profit => GoalMetric::Profit,
            goal::Metric::Cpl => GoalMetric::Cpl,
            goal::Metric::Cpa => GoalMetric::Cpa,
            goal::Metric::Roi => GoalMetric::Roi,
        }
    }
}

impl From<GoalMetric> for goal::Metric {
    fn from(m: GoalMetric) -> Self {
        match m {
            GoalMetric::Leads => goal::Metric::Leads,
            GoalMetric::Sales => goal::Metric::Sales,
            GoalMetric::Revenue => goal::Metric::Revenue,
            GoalMetric::Profit => goal::Metric::Profit,
            GoalMetric::Cpl => goal::Metric::Cpl,
            GoalMetric::Cpa => goal::Metric::Cpa,
            GoalMetric::Roi => goal::Metric::Roi,
        }
    }
}

/// Domain view of a stored goal.
pub(crate) fn fields_of(r: &GoalRow) -> GoalFields {
    GoalFields {
        description: r.description.clone(),
        metric: r.metric.as_deref().and_then(goal::Metric::from_key),
        target_value: r.target_value,
        deadline: r.deadline,
        budget: r.budget,
        allowed_cost: r.allowed_cost,
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyGoal {
    pub id: Uuid,
    /// «Какой результат нужно получить».
    pub description: Option<String>,
    pub metric: Option<GoalMetric>,
    /// Decimal string.
    pub target_value: Option<Decimal>,
    pub deadline: Option<NaiveDate>,
    /// Rubles, decimal string.
    pub budget: Option<Decimal>,
    /// Rubles per result, decimal string.
    pub allowed_cost: Option<Decimal>,
    pub is_primary: bool,
    pub archived_at: Option<DateTime<Utc>>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<GoalRow> for CompanyGoal {
    fn from(r: GoalRow) -> Self {
        CompanyGoal {
            id: r.id,
            metric: r
                .metric
                .as_deref()
                .and_then(goal::Metric::from_key)
                .map(GoalMetric::from),
            description: r.description,
            target_value: r.target_value,
            deadline: r.deadline,
            budget: r.budget,
            allowed_cost: r.allowed_cost,
            is_primary: r.is_primary,
            archived_at: r.archived_at,
            version: r.version,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyGoals {
    /// Active goals: the primary first, then by creation.
    pub active: Vec<CompanyGoal>,
    /// Archived goals by creation.
    pub archived: Vec<CompanyGoal>,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct GoalRequest {
    pub description: Option<String>,
    pub metric: Option<GoalMetric>,
    pub target_value: Option<Decimal>,
    pub deadline: Option<NaiveDate>,
    pub budget: Option<Decimal>,
    pub allowed_cost: Option<Decimal>,
}

fn validate(req: GoalRequest) -> ApiResult<GoalFields> {
    goal::validate(GoalFields {
        description: req.description,
        metric: req.metric.map(goal::Metric::from),
        target_value: req.target_value,
        deadline: req.deadline,
        budget: req.budget,
        allowed_cost: req.allowed_cost,
    })
    .map_err(|e| match e {
        GoalError::Description(t) => text_error("description", t),
        GoalError::Amount(field) => ApiError::validation(
            field,
            "Число не меньше 0, не больше двух знаков после запятой.",
        ),
    })
}

fn values(f: &GoalFields) -> GoalValues<'_> {
    GoalValues {
        description: f.description.as_deref(),
        metric: f.metric.map(goal::Metric::key),
        target_value: f.target_value,
        deadline: f.deadline,
        budget: f.budget,
        allowed_cost: f.allowed_cost,
    }
}

#[utoipa::path(get, path = "/api/projects/{id}/goals", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyGoals), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn list_goals(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<CompanyGoals>> {
    require_project(&state, &user, project_id).await?;
    let rows = guru_db::goals::list(&state.pool, user.id, project_id).await?;
    let (archived, mut active): (Vec<GoalRow>, Vec<GoalRow>) =
        rows.into_iter().partition(|g| g.archived_at.is_some());
    // Stable: keeps creation order among the others.
    active.sort_by_key(|g| !g.is_primary);
    Ok(Json(CompanyGoals {
        active: active.into_iter().map(CompanyGoal::from).collect(),
        archived: archived.into_iter().map(CompanyGoal::from).collect(),
    }))
}

/// «+ Добавить цель», optionally with field values. 422 `goals` when 3 goals are active.
#[utoipa::path(post, path = "/api/projects/{id}/goals", tag = "starting-point", params(("id" = Uuid, Path)),
    request_body = GoalRequest,
    responses((status = 201, body = CompanyGoal), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn create_goal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(req): Json<GoalRequest>,
) -> ApiResult<(StatusCode, Json<CompanyGoal>)> {
    let fields = validate(req)?;
    match guru_db::goals::create(&state.pool, user.id, project_id, &RULES, values(&fields)).await? {
        ActivateOutcome::Done(row) => Ok((StatusCode::CREATED, Json(row.into()))),
        ActivateOutcome::LimitReached => Err(limit_reached()),
        ActivateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

/// Replace the fields of an active goal. Requires `If-Match`.
#[utoipa::path(patch, path = "/api/projects/{id}/goals/{goal_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("goal_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current goal version")),
    request_body = GoalRequest,
    responses((status = 200, body = CompanyGoal), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn update_goal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, goal_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<GoalRequest>,
) -> ApiResult<Json<CompanyGoal>> {
    let expected = if_match_version(&headers)?;
    let fields = validate(req)?;
    match guru_db::goals::update(
        &state.pool,
        user.id,
        project_id,
        goal_id,
        expected,
        values(&fields),
        |old, new| {
            crate::routes::report::log_rows(guru_domain::report_history::goal_log(
                new.id,
                &fields_of(old),
                &fields_of(new),
            ))
        },
    )
    .await?
    {
        UpdateOutcome::Updated(row) => Ok(Json(row.into())),
        UpdateOutcome::VersionMismatch(current) => Err(conflict(CompanyGoal::from(current))),
        UpdateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

/// «Сделать основной».
#[utoipa::path(post, path = "/api/projects/{id}/goals/{goal_id}/primary", tag = "starting-point",
    params(("id" = Uuid, Path), ("goal_id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
pub async fn make_primary(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, goal_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    let log = |previous: Option<&GoalRow>, next: &GoalRow| {
        guru_domain::report_history::primary_log(
            previous.map(|p| (p.id, p.description.as_deref())),
            (next.id, next.description.as_deref()),
        )
        .map(|e| crate::routes::report::log_row(&e))
    };
    if guru_db::goals::make_primary(&state.pool, user.id, project_id, goal_id, log).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

/// «Архивировать». The oldest remaining active goal becomes primary if needed.
#[utoipa::path(post, path = "/api/projects/{id}/goals/{goal_id}/archive", tag = "starting-point",
    params(("id" = Uuid, Path), ("goal_id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
pub async fn archive_goal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, goal_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    if guru_db::goals::archive(&state.pool, user.id, project_id, goal_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

/// «Восстановить». 422 `goals` when 3 goals are active.
#[utoipa::path(post, path = "/api/projects/{id}/goals/{goal_id}/restore", tag = "starting-point",
    params(("id" = Uuid, Path), ("goal_id" = Uuid, Path)),
    responses((status = 200, body = CompanyGoal), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn restore_goal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, goal_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<CompanyGoal>> {
    match guru_db::goals::restore(&state.pool, user.id, project_id, goal_id, &RULES).await? {
        ActivateOutcome::Done(row) => Ok(Json(row.into())),
        ActivateOutcome::LimitReached => Err(limit_reached()),
        ActivateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

// ---------- economics ----------

/// «Экономические параметры компании».
#[derive(Debug, Serialize, ToSchema)]
pub struct ProjectEconomics {
    /// «Средний чек», rubles.
    pub average_check: Option<Decimal>,
    /// «Целевой CPA», rubles.
    pub target_cpa: Option<Decimal>,
    /// 0 when never saved. Send it back in `If-Match`.
    pub version: i64,
    pub updated_at: Option<DateTime<Utc>>,
}

impl From<Option<EconomicsRow>> for ProjectEconomics {
    fn from(r: Option<EconomicsRow>) -> Self {
        match r {
            Some(r) => ProjectEconomics {
                average_check: r.average_check,
                target_cpa: r.target_cpa,
                version: r.version,
                updated_at: Some(r.updated_at),
            },
            None => ProjectEconomics {
                average_check: None,
                target_cpa: None,
                version: 0,
                updated_at: None,
            },
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EconomicsRequest {
    pub average_check: Option<Decimal>,
    pub target_cpa: Option<Decimal>,
}

#[utoipa::path(get, path = "/api/projects/{id}/economics", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = ProjectEconomics), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_economics(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<ProjectEconomics>> {
    require_project(&state, &user, project_id).await?;
    let row = guru_db::goals::get_economics(&state.pool, user.id, project_id).await?;
    Ok(Json(row.into()))
}

#[utoipa::path(put, path = "/api/projects/{id}/economics", tag = "starting-point", request_body = EconomicsRequest,
    params(("id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version (0 if never saved)")),
    responses((status = 200, body = ProjectEconomics), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn save_economics(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
    Json(req): Json<EconomicsRequest>,
) -> ApiResult<Json<ProjectEconomics>> {
    let expected = if_match_version(&headers)?;
    require_project(&state, &user, project_id).await?;
    let check = |field: &'static str, v: Option<Decimal>| match v {
        Some(d) if !money::valid_money(d) => Err(ApiError::validation(
            field,
            "Сумма в рублях: не меньше 0, не больше двух знаков после запятой.",
        )),
        other => Ok(other.map(|d| d.round_dp(2))),
    };
    let average_check = check("average_check", req.average_check)?;
    let target_cpa = check("target_cpa", req.target_cpa)?;
    match guru_db::goals::save_economics(
        &state.pool,
        user.id,
        project_id,
        expected,
        average_check,
        target_cpa,
    )
    .await?
    {
        EconomicsOutcome::Saved(row) => Ok(Json(Some(row).into())),
        EconomicsOutcome::VersionMismatch(current) => {
            Err(conflict(ProjectEconomics::from(current)))
        }
    }
}

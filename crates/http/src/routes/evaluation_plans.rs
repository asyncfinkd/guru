//! Gate 4 «Оценка и оптимизация» · plan links, the change journal and older Search reports
//! (docs/domain/02-gates-3-5.md «Plan, fact and deviation», «Change journal», «Yandex Direct «Search» workspace»):
//! «Подтверждённая связь с кампанией Gate3», the recorded changes of «6. Журнал изменений», and a Search report opened
//! from «История загрузок».

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::NaiveDate;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use guru_db::evaluation_plans::{IterationInput, IterationRow};
use guru_domain::evaluation_iteration::{
    self as domain, Iteration, IterationError, Level, Status, TargetMetric,
};
use guru_domain::evaluation_tools::Tool;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::evaluation_data::{
    EvalIterationView, EvalSearchCurrent, Scoped, plan_lines, product_report_attribution,
    search_import_kind, search_panel, tool_name,
};
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/evaluation/plan-links",
            put(set_evaluation_plan_link),
        )
        .route(
            "/projects/{id}/evaluation/iterations",
            post(add_evaluation_iteration),
        )
        .route(
            "/projects/{id}/evaluation/iterations/{iteration_id}",
            put(update_evaluation_iteration).delete(delete_evaluation_iteration),
        )
        .route(
            "/projects/{id}/evaluation/search/{import_id}",
            get(get_evaluation_search_report),
        )
}

/// «Подтверждённая связь с кампанией Gate3»: a registry campaign's plan for one tool (`plan_key` `null` = «Связь не
/// подтверждена»).
#[derive(Debug, Deserialize, ToSchema)]
pub struct EvalPlanLinkInput {
    pub campaign_id: Uuid,
    pub tool: Tool,
    pub plan_key: Option<String>,
    pub approved_version_id: Option<Uuid>,
    pub remove_approved: Option<bool>,
}

/// Sets or clears the plan of a campaign for a tool. The plan must be a plan line of the campaign's product.
#[utoipa::path(put, path = "/api/projects/{id}/evaluation/plan-links", tag = "evaluation",
    params(("id" = Uuid, Path)), request_body = EvalPlanLinkInput,
    responses((status = 204), (status = 422, body = ErrorBody), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_evaluation_plan_link(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<EvalPlanLinkInput>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    if let Some(version) = input.approved_version_id {
        crate::routes::evaluation_approved::change_link(
            &state,
            &user,
            id,
            input.campaign_id,
            input.tool,
            version,
            input.remove_approved.unwrap_or(false),
        )
        .await?;
        return Ok(StatusCode::NO_CONTENT);
    }
    let data = guru_db::evaluation::load(&state.pool, user.id, id).await?;
    let campaign = data
        .campaigns
        .iter()
        .find(|c| c.id == input.campaign_id)
        .ok_or(ApiError::NotFound)?;
    if let Some(key) = &input.plan_key {
        let allowed = plan_lines(&data, None)
            .iter()
            .any(|p| &p.key == key && Some(p.product_id) == campaign.product_id);
        if !allowed {
            return Err(ApiError::Validation {
                field: "plan_key",
                message: "План Gate3 не найден для продукта кампании.".into(),
            });
        }
    }
    let done = guru_db::evaluation_plans::set_plan_link(
        &state.pool,
        id,
        input.campaign_id,
        &tool_name(input.tool),
        input.plan_key.as_deref(),
    )
    .await?;
    if done {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

/// A change as entered in «6. Журнал изменений».
#[derive(Debug, Deserialize, ToSchema)]
pub struct EvalIterationInput {
    /// `null` = the company.
    pub product_id: Option<Uuid>,
    /// A registry campaign (`null` = «Не указана»).
    pub campaign_id: Option<Uuid>,
    pub change_date: NaiveDate,
    pub level: Level,
    #[serde(default)]
    pub before: String,
    pub after: String,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub hypothesis: String,
    pub target_metric: Option<TargetMetric>,
    pub check_date: Option<NaiveDate>,
    pub status: Status,
    #[serde(default)]
    pub outcome: String,
}

fn name<T: serde::Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(s)) => s,
        _ => String::new(),
    }
}

async fn checked(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    input: &EvalIterationInput,
) -> ApiResult<IterationInput> {
    require_project(state, user, id).await?;
    if let Some(p) = input.product_id {
        require_product(state, user, id, p).await?;
    }
    let iteration = Iteration {
        change_date: input.change_date,
        level: input.level,
        before: input.before.clone(),
        after: input.after.clone(),
        reason: input.reason.clone(),
        hypothesis: input.hypothesis.clone(),
        target_metric: input.target_metric,
        check_date: input.check_date,
        status: input.status,
        outcome: input.outcome.clone(),
    };
    domain::validate(&iteration).map_err(|e| {
        let (field, message) = match e {
            IterationError::EmptyChange => ("after", "Опишите, что изменено («Стало»)."),
            IterationError::TooLong => ("after", "Текст длиннее 10 000 символов."),
            IterationError::CheckBeforeChange => (
                "check_date",
                "Дата проверки не может быть раньше даты изменения.",
            ),
        };
        ApiError::Validation {
            field,
            message: message.into(),
        }
    })?;
    Ok(IterationInput {
        product_id: input.product_id,
        campaign_id: input.campaign_id,
        change_date: input.change_date,
        level: name(&input.level),
        before: input.before.trim().to_owned(),
        after: input.after.trim().to_owned(),
        reason: input.reason.trim().to_owned(),
        hypothesis: input.hypothesis.trim().to_owned(),
        target_metric: input.target_metric.map(|m| name(&m)),
        check_date: input.check_date,
        status: name(&input.status),
        outcome: input.outcome.trim().to_owned(),
    })
}

fn view(row: IterationRow, input: &EvalIterationInput) -> EvalIterationView {
    EvalIterationView {
        id: row.id,
        product_id: row.product_id,
        campaign_id: row.campaign_id,
        change_date: row.change_date,
        level: input.level,
        reason: row.reason,
        hypothesis: row.hypothesis,
        target_metric: input.target_metric,
        check_date: row.check_date,
        status: input.status,
        outcome: row.outcome,
    }
}

/// Records a change.
#[utoipa::path(post, path = "/api/projects/{id}/evaluation/iterations", tag = "evaluation",
    params(("id" = Uuid, Path)), request_body = EvalIterationInput,
    responses((status = 201, body = EvalIterationView), (status = 422, body = ErrorBody), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn add_evaluation_iteration(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<EvalIterationInput>,
) -> ApiResult<(StatusCode, Json<EvalIterationView>)> {
    let row = checked(&state, &user, id, &input).await?;
    let saved = guru_db::evaluation_plans::insert_iteration(&state.pool, id, user.id, &row)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok((StatusCode::CREATED, Json(view(saved, &input))))
}

/// Edits a recorded change (status, check, outcome …).
#[utoipa::path(put, path = "/api/projects/{id}/evaluation/iterations/{iteration_id}", tag = "evaluation",
    params(("id" = Uuid, Path), ("iteration_id" = Uuid, Path)), request_body = EvalIterationInput,
    responses((status = 200, body = EvalIterationView), (status = 422, body = ErrorBody), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn update_evaluation_iteration(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, iteration_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<EvalIterationInput>,
) -> ApiResult<Json<EvalIterationView>> {
    let row = checked(&state, &user, id, &input).await?;
    let saved = guru_db::evaluation_plans::update_iteration(&state.pool, id, iteration_id, &row)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(view(saved, &input)))
}

/// Deletes a recorded change.
#[utoipa::path(delete, path = "/api/projects/{id}/evaluation/iterations/{iteration_id}", tag = "evaluation",
    params(("id" = Uuid, Path), ("iteration_id" = Uuid, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn delete_evaluation_iteration(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, iteration_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    if guru_db::evaluation_plans::delete_iteration(&state.pool, id, iteration_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct EvalSearchReportQuery {
    pub product_id: Option<Uuid>,
    pub campaign_id: Option<Uuid>,
}

/// A Search report of the scope opened from «История загрузок», current or an older revision, with its levels,
/// metrics and «Динамика».
#[utoipa::path(get, path = "/api/projects/{id}/evaluation/search/{import_id}", tag = "evaluation",
    params(("id" = Uuid, Path), ("import_id" = Uuid, Path), EvalSearchReportQuery),
    responses((status = 200, body = EvalSearchCurrent), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_evaluation_search_report(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, import_id)): Path<(Uuid, Uuid)>,
    Query(q): Query<EvalSearchReportQuery>,
) -> ApiResult<Json<EvalSearchCurrent>> {
    require_project(&state, &user, id).await?;
    let data = guru_db::evaluation::load(&state.pool, user.id, id).await?;
    let kind = data
        .imports
        .iter()
        .find(|i| i.id == import_id)
        .and_then(search_import_kind)
        .ok_or(ApiError::NotFound)?;
    let revisions: Vec<Uuid> = data
        .imports
        .iter()
        .filter(|i| i.status == "superseded" && search_import_kind(i) == Some(kind))
        .map(|i| i.id)
        .collect();
    let older =
        guru_db::evaluation_plans::import_records(&state.pool, user.id, id, &revisions).await?;
    let attributed = product_report_attribution(&state, &user, id, q.product_id, &data).await?;
    let mut scoped = Scoped::with_attribution(&data, q.product_id, &Default::default(), attributed);
    scoped.add_records(older);
    search_panel(&scoped, kind, Some((import_id, q.campaign_id)))
        .current
        .map(Json)
        .ok_or(ApiError::NotFound)
}

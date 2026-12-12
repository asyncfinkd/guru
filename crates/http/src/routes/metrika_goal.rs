//! Gate 2 «Яндекс Метрика · Компания» → «Главная цель» (docs/domain/01-gates-0-2.md «Главная цель»; legacy
//! `metrikaCompanyV374.goals.primaryGoal`, steps 3.3 «ID цели» / 3.6 «Работает»): the goals of the counter bound in
//! the passport, read through the Metrika grant, and the main goal picked from them with its «Работает» /
//! «Не работает» check. The passport goal rows read the goal once it works (`metrika_company::confirmed_goal`).

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use guru_domain::metrika_company::{self as metrika, GoalState, PrimaryGoal};
use guru_domain::yandex::Source;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::require_project;
use crate::routes::traffic_readiness::{TrafficReadiness, build, metrika_fields, metrika_values};
use crate::routes::yandex::{account, connected_sources, with_token};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/traffic-readiness/metrika/goals",
            get(get_metrika_goals),
        )
        .route(
            "/projects/{id}/traffic-readiness/metrika/primary-goal",
            put(set_metrika_primary_goal),
        )
}

/// An active goal of the counter.
#[derive(Debug, Serialize, ToSchema)]
pub struct MetrikaGoalOption {
    pub id: String,
    pub name: String,
    /// The Metrika goal type (`url`, `action`, `form`, …).
    pub kind: String,
    /// The conditions, thresholds, or ordered steps returned by Metrika.
    #[schema(value_type = std::collections::BTreeMap<String, serde_json::Value>)]
    pub criteria: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MetrikaGoalList {
    /// The counter bound in the passport.
    pub counter: String,
    pub goals: Vec<MetrikaGoalOption>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MetrikaPrimaryGoalInput {
    /// The Metrika goal ID; `""` clears the main goal.
    pub goal_id: String,
    /// The check result; none = not checked. A newly picked goal starts unchecked unless this says otherwise.
    #[serde(default)]
    pub state: Option<GoalState>,
}

fn binding_required() -> ApiError {
    ApiError::Yandex {
        status: StatusCode::CONFLICT,
        code: "binding_required",
        retry_after: None,
    }
}

/// The counter bound to a connected Metrika (refused otherwise).
pub(crate) async fn bound_counter(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
) -> ApiResult<String> {
    connected_sources(state, user, pid)
        .await?
        .into_iter()
        .find(|(s, _)| *s == Source::Metrika)
        .and_then(|(_, b)| b)
        .ok_or_else(binding_required)
}

pub(crate) async fn goals(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    counter: &str,
) -> ApiResult<Vec<MetrikaGoalOption>> {
    let acc = account(state, user, pid, Source::Metrika).await?;
    let y = &state.integrations.yandex;
    let list = with_token(state, &acc, |t| {
        let (y, c) = (y.clone(), counter.to_owned());
        async move { y.metrika_goals(&t, &c).await }
    })
    .await?;
    Ok(list
        .into_iter()
        .filter(|g| metrika::goal_id_valid(&g.id))
        .map(|g| MetrikaGoalOption {
            id: g.id,
            name: g.name,
            kind: g.kind,
            criteria: g.criteria,
        })
        .collect())
}

/// The active goals of the counter bound in the passport. 409 `binding_required` while Metrika is not «Подключён».
#[utoipa::path(get, path = "/api/projects/{id}/traffic-readiness/metrika/goals", tag = "traffic-readiness",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = MetrikaGoalList), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody)))]
pub async fn get_metrika_goals(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<MetrikaGoalList>> {
    require_project(&state, &user, id).await?;
    let counter = bound_counter(&state, &user, id).await?;
    let goals = goals(&state, &user, id, &counter).await?;
    Ok(Json(MetrikaGoalList { counter, goals }))
}

/// Picks the main goal (checked against the counter's active goals; its name is taken from Metrika), clears it, or
/// saves its «Работает» / «Не работает» check. Another goal starts unchecked. 409 while Metrika is not «Подключён»;
/// 422 for an ID the counter does not list.
#[utoipa::path(put, path = "/api/projects/{id}/traffic-readiness/metrika/primary-goal", tag = "traffic-readiness",
    request_body = MetrikaPrimaryGoalInput,
    params(("id" = Uuid, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_metrika_primary_goal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<MetrikaPrimaryGoalInput>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, id).await?;
    let mut fields = metrika_fields(&state.pool, &user, id).await?;
    let goal_id = input.goal_id.trim();
    if goal_id.is_empty() {
        fields.primary_goal = None;
    } else {
        if !metrika::goal_id_valid(goal_id) {
            return Err(ApiError::validation("goal_id", "expected digits"));
        }
        let counter = bound_counter(&state, &user, id).await?;
        let same = fields
            .primary_goal
            .as_ref()
            .filter(|g| g.id == goal_id && g.counter == counter);
        let name = match same {
            Some(g) => g.name.clone(),
            None => goals(&state, &user, id, &counter)
                .await?
                .into_iter()
                .find(|g| g.id == goal_id)
                .map(|g| g.name)
                .ok_or_else(|| ApiError::validation("goal_id", "not a goal of the counter"))?,
        };
        fields.primary_goal = Some(PrimaryGoal {
            id: goal_id.to_owned(),
            name,
            counter,
            state: input.state,
        });
    }
    guru_db::metrika_company::save(&state.pool, id, &metrika_values(&fields)).await?;
    Ok(Json(build(&state, &user, id).await?))
}

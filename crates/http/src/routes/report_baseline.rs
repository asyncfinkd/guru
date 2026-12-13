//! Reports gate: «Точка отсчёта» of the company or of one product (docs/domain/03-calendar-reports-tools.md «Точка
//! отсчёта (live 2.3.526)»): the saved checkpoints, «Текущая цель» and «Зафиксировать точку отсчёта». The company
//! goal is the primary active Gate 0 goal and the readiness the Gate 2 company units of the sidebar; a product's
//! goal is its Gate 0 «Бизнес-цель» and its readiness its Gate 2 product units. Facts (Gate 4 imports), campaign
//! plans, saved forecasts, confirmed strategy decisions and unit economics are not ported: a checkpoint has none.

use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::report_checkpoints::Row;
use guru_domain::gate0;
use guru_domain::goal::Metric;
use guru_domain::product_goal;
use guru_domain::report_baseline::{self as domain, Capture, Content, GoalSnapshot, Readiness};
use guru_domain::sidebar::Owner;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::goals::{GoalMetric, fields_of};
use crate::routes::starting_point::BlockStatus;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/report/baseline", get(get_report_baseline))
        .route(
            "/projects/{id}/report/baseline/checkpoints",
            post(capture_report_baseline),
        )
}

/// The scope of a report request.
#[derive(Debug, Default, Deserialize, IntoParams)]
pub struct ReportScopeQuery {
    /// The product of the product report; absent → the company.
    pub product: Option<Uuid>,
}

/// Where a goal reference leads now.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReportSourceState {
    /// «Gate 0 · Цель · <label>» with «Открыть источник →».
    Goal,
    /// «Источник недоступен · <label>» (the goal id): archived or deleted.
    Unavailable,
    /// «Источник не установлен».
    Unset,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReportSource {
    pub state: ReportSourceState,
    /// The goal's current description (its id when empty), or the id of an unavailable goal; empty when unset.
    pub label: String,
}

/// A goal as the report shows it: «Текущая цель» or the «Цель» of a checkpoint.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReportGoal {
    /// Empty → «Нет данных».
    pub description: Option<String>,
    /// The saved goal metric.
    pub metric: Option<GoalMetric>,
    /// Decimal string.
    pub target: Option<Decimal>,
    pub deadline: Option<NaiveDate>,
    /// «Бюджет цели», decimal string.
    pub budget: Option<Decimal>,
    pub source: ReportSource,
}

/// One Gate 2 company block in a checkpoint.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReportReadiness {
    /// The sidebar step key of «Готовность к трафику» (`company-domain`, …).
    pub key: String,
    pub status: BlockStatus,
}

/// «Исторический снимок».
#[derive(Debug, Serialize, ToSchema)]
pub struct ReportCheckpoint {
    pub id: Uuid,
    pub taken_at: DateTime<Utc>,
    /// The project name at that moment (empty → «Проект»).
    pub name: String,
    pub goal: ReportGoal,
    pub readiness: Vec<ReportReadiness>,
}

/// The saved period of the current goal. Company goals only record the deadline.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct ReportGoalPeriod {
    pub start: Option<NaiveDate>,
    pub end: NaiveDate,
    /// The saved minimum per seven days, when the product plan uses a weekly target.
    pub weekly_minimum: Option<Decimal>,
}

/// The «Точка отсчёта» section of the company report.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReportBaseline {
    /// Oldest first: the first is the baseline, the others «Последующие версии».
    pub checkpoints: Vec<ReportCheckpoint>,
    /// «Текущая цель».
    pub goal: ReportGoal,
    pub goal_period: Option<ReportGoalPeriod>,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReportCaptureOutcome {
    /// A checkpoint was saved.
    Recorded,
    /// «Предыдущая версия содержит те же данные.»: nothing was saved.
    Unchanged,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReportCapture {
    pub outcome: ReportCaptureOutcome,
    pub baseline: ReportBaseline,
}

fn status_of(key: &str) -> gate0::BlockStatus {
    match key {
        "in_progress" => gate0::BlockStatus::InProgress,
        "ready" => gate0::BlockStatus::Ready,
        "problem" => gate0::BlockStatus::Problem,
        "not_required" => gate0::BlockStatus::NotRequired,
        _ => gate0::BlockStatus::NotStarted,
    }
}

fn content_of(r: &Row) -> Content {
    Content {
        name: r.name.clone(),
        goal: GoalSnapshot {
            id: r.goal_id,
            description: r.goal_description.clone(),
            metric: r.goal_metric.as_deref().and_then(Metric::from_key),
            target: r.goal_target,
            deadline: r.goal_deadline,
            budget: r.goal_budget,
            allowed_cost: r.goal_allowed_cost,
            updated_at: r.goal_updated_at,
        },
        readiness: r
            .readiness_keys
            .iter()
            .zip(&r.readiness_statuses)
            .map(|(key, status)| Readiness {
                key: key.clone(),
                status: status_of(status),
            })
            .collect(),
    }
}

fn row_of(id: Uuid, taken_at: DateTime<Utc>, c: &Content) -> Row {
    Row {
        id,
        taken_at,
        name: c.name.clone(),
        goal_id: c.goal.id,
        goal_description: c.goal.description.clone(),
        goal_metric: c.goal.metric.map(|m| m.key().to_owned()),
        goal_target: c.goal.target,
        goal_deadline: c.goal.deadline,
        goal_budget: c.goal.budget,
        goal_allowed_cost: c.goal.allowed_cost,
        goal_updated_at: c.goal.updated_at,
        readiness_keys: c.readiness.iter().map(|r| r.key.clone()).collect(),
        readiness_statuses: c
            .readiness
            .iter()
            .map(|r| r.status.key().to_owned())
            .collect(),
    }
}

/// What a new checkpoint would hold now, and the active goals `(id, description)` to resolve sources against.
pub(crate) struct Now {
    pub content: Content,
    pub active: Vec<(Uuid, Option<String>)>,
    goal_period: Option<ReportGoalPeriod>,
}

/// A product's «Точка отсчёта»: the product name, its «Бизнес-цель» (the goal id is the product id; its label the
/// goal's description, else the product name) and its Gate 2 units. 404 when the product is not the project's.
async fn product_now(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Uuid,
) -> ApiResult<Now> {
    let products = guru_db::catalog::list_products(&state.pool, user.id, pid).await?;
    let item = products
        .iter()
        .find(|p| p.id == product)
        .ok_or(ApiError::NotFound)?;
    let record = guru_db::product_goal::get(&state.pool, user.id, pid, product).await?;
    let saved = crate::routes::product_goal::domain_of(record.as_ref());
    let goal = guru_domain::forecasting::product_goal(&saved);
    let goal_period = goal.as_ref().and_then(|goal| {
        Some(ReportGoalPeriod {
            start: Some(goal.start?),
            end: goal.fields.deadline?,
            weekly_minimum: saved
                .detail
                .weekly
                .filter(|_| product_goal::uses_weekly_target(saved.metric, saved.mode))
                .map(|value| value.normalize()),
        })
    });
    let snapshot =
        domain::goal(
            goal.as_ref()
                .zip(record.as_ref())
                .map(|(g, r)| domain::PrimaryGoal {
                    id: product,
                    fields: &g.fields,
                    updated_at: r.row.updated_at,
                }),
        );
    let services = crate::routes::gates::traffic_product(state, user, pid, product).await?;
    let units = guru_domain::sidebar::traffic(&[], &services);
    let label = goal.as_ref().map(|g| {
        g.fields
            .description
            .clone()
            .filter(|d| !d.is_empty())
            .unwrap_or_else(|| item.name.clone())
    });
    Ok(Now {
        content: Content {
            name: item.name.clone(),
            goal: snapshot,
            readiness: domain::readiness(&units, Owner::Product),
        },
        goal_period,
        active: label.map(|l| vec![(product, Some(l))]).unwrap_or_default(),
    })
}

pub(crate) async fn now(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Option<Uuid>,
) -> ApiResult<Now> {
    let project = guru_db::projects::get_for_user(&state.pool, user.id, pid)
        .await?
        .ok_or(ApiError::NotFound)?;
    if let Some(p) = product {
        return product_now(state, user, pid, p).await;
    }
    let goals = guru_db::goals::list(&state.pool, user.id, pid).await?;
    let primary = goals
        .iter()
        .find(|g| g.archived_at.is_none() && g.is_primary);
    let fields = primary.map(fields_of);
    let goal = domain::goal(
        primary
            .zip(fields.as_ref())
            .map(|(g, f)| domain::PrimaryGoal {
                id: g.id,
                fields: f,
                updated_at: g.updated_at,
            }),
    );
    let goal_period = goal.deadline.map(|end| ReportGoalPeriod {
        start: None,
        end,
        weekly_minimum: None,
    });
    let company = crate::routes::gates::traffic_company(state, user, pid).await?;
    let company: Vec<(&str, _)> = company.iter().map(|(k, s)| (k.as_str(), *s)).collect();
    let units = guru_domain::sidebar::traffic(&company, &[]);
    Ok(Now {
        content: Content {
            name: project.name,
            goal,
            readiness: domain::readiness(&units, Owner::Company),
        },
        goal_period,
        active: goals
            .iter()
            .filter(|g| g.archived_at.is_none())
            .map(|g| (g.id, g.description.clone()))
            .collect(),
    })
}

fn report_goal(g: &GoalSnapshot, active: &[(Uuid, Option<String>)]) -> ReportGoal {
    let active: Vec<(Uuid, Option<&str>)> =
        active.iter().map(|(id, d)| (*id, d.as_deref())).collect();
    let source = match domain::goal_source(g.id, &active) {
        domain::Source::Goal { label } => ReportSource {
            state: ReportSourceState::Goal,
            label,
        },
        domain::Source::Unavailable { id } => ReportSource {
            state: ReportSourceState::Unavailable,
            label: id.to_string(),
        },
        domain::Source::Unset => ReportSource {
            state: ReportSourceState::Unset,
            label: String::new(),
        },
    };
    ReportGoal {
        description: g.description.clone(),
        metric: g.metric.map(Into::into),
        target: g.target.map(|d| d.normalize()),
        deadline: g.deadline,
        budget: g.budget.map(|d| d.normalize()),
        source,
    }
}

fn view(rows: &[Row], now: &Now) -> ReportBaseline {
    ReportBaseline {
        checkpoints: rows
            .iter()
            .map(|r| {
                let c = content_of(r);
                ReportCheckpoint {
                    id: r.id,
                    taken_at: r.taken_at,
                    name: c.name.clone(),
                    goal: report_goal(&c.goal, &now.active),
                    readiness: c
                        .readiness
                        .iter()
                        .map(|x| ReportReadiness {
                            key: x.key.clone(),
                            status: x.status.into(),
                        })
                        .collect(),
                }
            })
            .collect(),
        goal: report_goal(&now.content.goal, &now.active),
        goal_period: now.goal_period,
    }
}

/// «Точка отсчёта» of the company or of `product`: the checkpoints and «Текущая цель».
#[utoipa::path(get, path = "/api/projects/{id}/report/baseline", tag = "reports",
    params(("id" = Uuid, Path), ReportScopeQuery),
    responses((status = 200, body = ReportBaseline), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_report_baseline(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<ReportScopeQuery>,
) -> ApiResult<Json<ReportBaseline>> {
    let now = now(&state, &user, id, q.product).await?;
    let rows = guru_db::report_checkpoints::list(&state.pool, user.id, id, q.product).await?;
    Ok(Json(view(&rows, &now)))
}

/// «Зафиксировать точку отсчёта» / «Зафиксировать новую версию»: saves what the report knows now, unless the last
/// checkpoint holds the same data («Предыдущая версия содержит те же данные.»).
#[utoipa::path(post, path = "/api/projects/{id}/report/baseline/checkpoints", tag = "reports",
    params(("id" = Uuid, Path), ReportScopeQuery),
    responses((status = 200, body = ReportCapture), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn capture_report_baseline(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<ReportScopeQuery>,
) -> ApiResult<Json<ReportCapture>> {
    let now = now(&state, &user, id, q.product).await?;
    let (tx, last) = guru_db::report_checkpoints::begin(&state.pool, user.id, id, q.product)
        .await?
        .ok_or(ApiError::NotFound)?;
    let outcome = match domain::capture(last.as_ref().map(content_of).as_ref(), &now.content) {
        Capture::Unchanged => {
            tx.rollback().await?;
            ReportCaptureOutcome::Unchanged
        }
        Capture::Record => {
            let row = row_of(guru_db::new_id(), Utc::now(), &now.content);
            guru_db::report_checkpoints::insert(tx, id, q.product, &row).await?;
            ReportCaptureOutcome::Recorded
        }
    };
    let rows = guru_db::report_checkpoints::list(&state.pool, user.id, id, q.product).await?;
    Ok(Json(ReportCapture {
        outcome,
        baseline: view(&rows, &now),
    }))
}

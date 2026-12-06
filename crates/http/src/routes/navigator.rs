//! «Навигатор» (docs/domain/05-navigator.md): the goal catalog with every step's readiness read from the sidebar's
//! unit statuses, and the quick routes «Компания целиком» / «Продукт или услуга целиком».

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use guru_domain::GateSlug;
use guru_domain::navigator::{self, Level, PathStep, Sources, StepState};
use guru_domain::sidebar::{Owner, Unit};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::gates::collect;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    Router::new().route("/projects/{id}/navigator", get(get_navigator))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct NavigatorQuery {
    /// The product of the Продукт/Услуга routes; omitted → product routes and the product path are `null`.
    pub product_id: Option<Uuid>,
}

/// How a step counts.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = NavigatorStepState)]
pub enum NavigatorStepState {
    /// «Выполнено»: every source unit is «Готово» / «Не требуется».
    Done,
    /// A required step not done yet.
    Open,
    /// Shown and linked; no source status, so it neither counts nor blocks.
    NoSource,
    /// The destination is not in this build (`reason`).
    Unavailable,
}

impl From<StepState> for NavigatorStepState {
    fn from(s: StepState) -> Self {
        match s {
            StepState::Done => NavigatorStepState::Done,
            StepState::Open => NavigatorStepState::Open,
            StepState::NoSource => NavigatorStepState::NoSource,
            StepState::Unavailable => NavigatorStepState::Unavailable,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorRouteStep)]
pub struct NavigatorRouteStep {
    /// The action («Заполнить базовые сведения»).
    pub title: String,
    /// `null`: «Gate 0–3, исходный блок» (the user picks «Исходный гейт»).
    pub gate: Option<GateSlug>,
    /// The block address as the catalog writes it.
    pub block: String,
    /// «Проверка».
    pub check: Option<String>,
    /// «Внешний шаг».
    pub external: bool,
    pub state: NavigatorStepState,
    /// The source status shown with the step.
    pub status: Option<BlockStatus>,
    /// What the deep link opens: a sidebar unit key of `gate` or a navigator block key (`plan`, `tool:vk_ads`, …).
    pub open: Option<String>,
    /// Why the step is unavailable or has no status.
    pub reason: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorRoute)]
pub struct NavigatorRoute {
    pub outcome: String,
    /// «Что требует доработки».
    pub gaps: Vec<String>,
    pub steps: Vec<NavigatorRouteStep>,
    /// «Выполнено X из Y» over the steps with a source status.
    pub done: u32,
    pub total: u32,
    /// The current required step (index); `null` when none is open.
    pub current: Option<u32>,
    /// The progress bar, 0–100.
    pub percent: u8,
    /// «Маршрут завершён».
    pub complete: bool,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorGoal)]
pub struct NavigatorGoal {
    pub key: String,
    pub title: String,
    /// The subgroup inside «Практическая реализация».
    pub group: Option<String>,
    pub company: NavigatorRoute,
    /// `null` without `product_id`.
    pub product: Option<NavigatorRoute>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorDirection)]
pub struct NavigatorDirection {
    pub key: String,
    pub title: String,
    pub goals: Vec<NavigatorGoal>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorPathStep)]
pub struct NavigatorPathStep {
    pub gate: GateSlug,
    /// The sidebar unit key.
    pub key: String,
    pub status: BlockStatus,
    /// A journal task's «Название» (other steps are titled by key).
    pub title: Option<String>,
}

/// A quick route over one scope.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorPath)]
pub struct NavigatorPath {
    pub steps: Vec<NavigatorPathStep>,
    pub done: u32,
    pub total: u32,
    pub percent: u8,
    /// «Следующее действие» (index).
    pub next: Option<u32>,
    /// «Взвешенная готовность к запуску по предполётным шагам этой области», 0–100.
    pub launch_readiness: u8,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorUnitRef)]
pub struct NavigatorUnitRef {
    pub gate: GateSlug,
    pub key: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = Navigator)]
pub struct Navigator {
    pub directions: Vec<NavigatorDirection>,
    /// «Компания целиком».
    pub company_path: NavigatorPath,
    /// «Продукт или услуга целиком»; `null` without `product_id`.
    pub product_path: Option<NavigatorPath>,
    /// «Вне расчёта»: units of mixed ownership.
    pub out_of_scope: Vec<NavigatorUnitRef>,
}

fn route(r: &navigator::Route, sources: &Sources) -> NavigatorRoute {
    let resolved: Vec<navigator::Resolved> = r
        .steps
        .iter()
        .map(|s| navigator::resolve(s, sources))
        .collect();
    let states: Vec<StepState> = resolved.iter().map(|x| x.state).collect();
    let p = navigator::progress(&states);
    NavigatorRoute {
        outcome: r.outcome.to_owned(),
        gaps: r.gaps.iter().map(|g| (*g).to_owned()).collect(),
        steps: r
            .steps
            .iter()
            .zip(resolved)
            .map(|(s, x)| NavigatorRouteStep {
                title: s.title.to_owned(),
                gate: s.gate,
                block: s.block.to_owned(),
                check: s.check.map(str::to_owned),
                external: s.external,
                state: x.state.into(),
                status: x.status.map(Into::into),
                open: x.open,
                reason: x.reason.map(str::to_owned),
            })
            .collect(),
        done: p.done as u32,
        total: p.total as u32,
        current: p.current.map(|c| c as u32),
        percent: p.percent,
        complete: p.complete,
    }
}

fn path(steps: Vec<PathStep>, tasks: &[guru_domain::journal::Task]) -> NavigatorPath {
    let c = navigator::completion(&steps);
    NavigatorPath {
        done: c.done as u32,
        total: c.total as u32,
        percent: c.percent,
        next: navigator::next(&steps).map(|i| i as u32),
        launch_readiness: navigator::launch_readiness(&steps),
        steps: steps
            .into_iter()
            .map(|s| {
                let title = (s.gate == GateSlug::Reports)
                    .then(|| {
                        let id = s.key.split_once(':').map(|(_, id)| id);
                        tasks
                            .iter()
                            .find(|t| Some(t.id.to_string().as_str()) == id)
                            .map(|t| t.task.clone())
                    })
                    .flatten();
                NavigatorPathStep {
                    gate: s.gate,
                    key: s.key,
                    status: s.status.into(),
                    title,
                }
            })
            .collect(),
    }
}

/// The navigator for one project context: the catalog routes with each step's readiness from the same unit statuses
/// as the sidebar (docs/domain/05-navigator.md), the quick routes and «Вне расчёта». Reading it changes nothing.
#[utoipa::path(get, path = "/api/projects/{id}/navigator", tag = "gates", params(("id" = Uuid, Path), NavigatorQuery),
    responses((status = 200, body = Navigator), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn get_navigator(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Query(q): Query<NavigatorQuery>,
) -> ApiResult<Json<Navigator>> {
    require_project(&state, &user, project_id).await?;
    if let Some(pid) = q.product_id {
        let products = guru_db::catalog::list_products(&state.pool, user.id, project_id).await?;
        if !products.iter().any(|p| p.id == pid) {
            return Err(ApiError::validation("product_id", "Продукт не найден."));
        }
    }
    let product = q.product_id.is_some();
    let c = collect(&state, &user, project_id, q.product_id).await?;
    let lists = c.lists(product);

    // Every unit with its gate, in navigation order; Gate 5 adds the company steps (stages + «Прогноз»).
    let mut units: Vec<(GateSlug, Unit)> = Vec::new();
    for (gate, list) in [
        (GateSlug::StartingPoint, &c.gate0),
        (GateSlug::Analytics, &c.gate1),
        (GateSlug::TrafficReadiness, &c.gate2),
    ] {
        units.extend(list.iter().map(|u| (gate, u.clone())));
    }
    let forecasting = &lists[5];
    units.extend(forecasting.steps.iter().map(|s| {
        let unit = Unit::new(s.key.clone(), Owner::Company, s.status);
        (GateSlug::Forecasting, unit)
    }));
    if product {
        units.extend(guru_domain::sidebar::STAGES.iter().map(|k| {
            let unit = Unit::new(*k, Owner::Product, guru_domain::gate0::BlockStatus::Problem);
            (GateSlug::Forecasting, unit)
        }));
    }

    let company_sources = Sources {
        units: units
            .iter()
            .filter(|(_, u)| u.owner != Owner::Product)
            .cloned()
            .chain(c.extra.iter().cloned())
            .collect(),
    };
    // Product routes may name company blocks (e.g. «Google Ads · конверсии»); Gate 5 stages are the product's.
    let product_sources = Sources {
        units: units
            .iter()
            .filter(|(g, u)| !(*g == GateSlug::Forecasting && u.owner == Owner::Company))
            .cloned()
            .chain(c.extra.iter().cloned())
            .collect(),
    };

    let directions = navigator::directions()
        .iter()
        .map(|d| NavigatorDirection {
            key: d.key.to_owned(),
            title: d.title.to_owned(),
            goals: d
                .goals
                .iter()
                .map(|g| NavigatorGoal {
                    key: g.key.to_owned(),
                    title: g.title.to_owned(),
                    group: g.group.map(str::to_owned),
                    company: route(g.route(Level::Company), &company_sources),
                    product: product.then(|| route(g.route(Level::Product), &product_sources)),
                })
                .collect(),
        })
        .collect();

    let product_units: Vec<(GateSlug, Unit)> = units
        .iter()
        .filter(|(_, u)| u.owner == Owner::Product)
        .cloned()
        .collect();
    Ok(Json(Navigator {
        directions,
        company_path: path(navigator::company_path(&lists), &c.tasks),
        product_path: product.then(|| path(navigator::product_path(&product_units), &c.tasks)),
        out_of_scope: navigator::out_of_scope(&units)
            .into_iter()
            .map(|(gate, key)| NavigatorUnitRef { gate, key })
            .collect(),
    }))
}

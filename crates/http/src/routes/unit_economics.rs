//! Gate 1 «Юнит-экономика · Продукт/Услуга»: the Brown price calculator of each product, its status and the
//! directions' progress. Rules: docs/domain/01-gates-0-2.md «Юнит-экономика · Продукт/Услуга».

use std::collections::HashMap;

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::routing::get;
use axum::{Json, Router};
use chrono::NaiveDate;
use guru_db::catalog::ProductRow;
use guru_db::unit_economics as db;
use guru_domain::catalog::Continuum;
use guru_domain::unit_economics::{self as domain, Calc, Model, Plan, Status};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/unit-economics", get(get_unit_economics))
        .route(
            "/projects/{id}/products/{product_id}/unit-economics",
            get(get_product_unit_economics).put(save_product_unit_economics),
        )
}

/// One product or service in the list.
#[derive(Debug, Serialize, ToSchema)]
pub struct UnitEconomicsProduct {
    pub id: Uuid,
    pub name: String,
    /// `product` or `service` (by the continuum).
    pub kind: String,
    /// «Направление · …»: the primary category's name (empty without one).
    pub direction: String,
    pub status: Status,
}

/// A direction (catalog category) with its products and services.
#[derive(Debug, Serialize, ToSchema)]
pub struct UnitEconomicsDirection {
    pub id: Uuid,
    pub name: String,
    /// Aggregated over its products («Не начато» without any).
    pub status: Status,
    pub products: Vec<UnitEconomicsProduct>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UnitEconomics {
    pub directions: Vec<UnitEconomicsDirection>,
    /// «Отдельные продукты / услуги»: without a direction.
    pub ungrouped: Vec<UnitEconomicsProduct>,
    /// «R из D направлений · P из N продуктов / услуг готово».
    pub ready_directions: usize,
    pub ready_products: usize,
    pub products: usize,
    /// Over all products.
    pub status: Status,
}

/// The period and the sales plan from the business goal.
#[derive(Debug, Serialize, ToSchema)]
pub struct UnitPlan {
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
    pub volume: Option<f64>,
    /// The goal's metric is sales («Целевое количество продаж за весь период.»).
    pub sales: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductUnitEconomics {
    pub product_id: Uuid,
    pub name: String,
    pub kind: String,
    pub direction: String,
    pub status: Status,
    /// False until the first change: the model is the first-opening seed.
    pub saved: bool,
    /// Version 0 identifies a calculator that has yet to be saved.
    pub version: i64,
    pub model: Model,
    pub plan: UnitPlan,
    pub calc: Calc,
    /// «Цена карточки · Gate 1» as written on the card.
    pub card_price: String,
}

/// The versioned Gate 1 economic source copied into an approved plan.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, Serialize, ToSchema)]
pub struct OrderEconomicSource {
    pub product_id: Uuid,
    pub model_version: i64,
    pub limits: domain::OrderEconomics,
    pub goal_version: i64,
    pub goal_metric: Option<guru_domain::product_goal::Metric>,
    pub goal_start: Option<NaiveDate>,
    pub goal_end: Option<NaiveDate>,
    pub goal_cost: Option<rust_decimal::Decimal>,
    pub goal_cpa_difference: Option<rust_decimal::Decimal>,
}

pub(crate) async fn economic_source(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Uuid,
) -> ApiResult<Option<OrderEconomicSource>> {
    let Some(saved) = db::get(&state.pool, user.id, project, product).await? else {
        return Ok(None);
    };
    let Some(model) = model_of(&saved.model) else {
        return Ok(None);
    };
    let record = guru_db::product_goal::get(&state.pool, user.id, project, product).await?;
    let goal = super::product_goal::domain_of(record.as_ref());
    let plan = guru_domain::product_goal::plan(&goal);
    let goal_cost = goal
        .budget
        .zip(plan.total)
        .filter(|(_, total)| *total > rust_decimal::Decimal::ZERO)
        .and_then(|(budget, total)| budget.checked_div(total))
        .filter(|_| {
            plan.has_plan
                && matches!(
                    goal.metric,
                    Some(
                        guru_domain::product_goal::Metric::Sales
                            | guru_domain::product_goal::Metric::Leads
                    )
                )
        });
    let sales = goal.metric == Some(guru_domain::product_goal::Metric::Sales);
    let volume = if sales {
        plan.total
    } else {
        goal.planned_sales
    };
    let unit_plan = Plan {
        start: goal.start,
        end: plan.end,
        volume: domain::plan_volume(volume.and_then(|v| v.to_string().parse().ok())),
        sales,
    };
    let limits = domain::calculate(&model, &unit_plan).order_economics;
    use rust_decimal::prelude::FromPrimitive;
    let goal_cpa_difference = goal_cost
        .zip(limits.allowed_cpa.and_then(rust_decimal::Decimal::from_f64))
        .filter(|_| sales)
        .map(|(cost, limit)| cost - limit);
    Ok(Some(OrderEconomicSource {
        product_id: product,
        model_version: saved.version,
        limits,
        goal_version: record.as_ref().map_or(0, |row| row.row.version),
        goal_metric: goal.metric,
        goal_start: goal.start,
        goal_end: plan.end,
        goal_cost,
        goal_cpa_difference,
    }))
}

fn kind(p: &ProductRow) -> &'static str {
    match p.continuum.as_deref().and_then(Continuum::from_key) {
        Some(Continuum::Hybrid | Continuum::ServiceWithProduct | Continuum::PureService) => {
            "service"
        }
        _ => "product",
    }
}

/// `uv130GoalPlan`: the goal's start and end; the sales target for a sales goal, else «Плановые продажи».
async fn plan(state: &AppState, user: &CurrentUser, pid: Uuid, product: Uuid) -> ApiResult<Plan> {
    let record = guru_db::product_goal::get(&state.pool, user.id, pid, product).await?;
    let goal = crate::routes::product_goal::domain_of(record.as_ref());
    let p = guru_domain::product_goal::plan(&goal);
    let sales = goal.metric == Some(guru_domain::product_goal::Metric::Sales);
    let volume = if sales { p.total } else { goal.planned_sales };
    Ok(Plan {
        start: goal.start,
        end: p.end,
        volume: domain::plan_volume(volume.and_then(|v| v.to_string().parse().ok())),
        sales,
    })
}

fn model_of(v: &serde_json::Value) -> Option<Model> {
    serde_json::from_value(v.clone()).ok()
}

#[utoipa::path(get, path = "/api/projects/{id}/unit-economics", tag = "analytics",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = UnitEconomics), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_unit_economics(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(pid): Path<Uuid>,
) -> ApiResult<Json<UnitEconomics>> {
    require_project(&state, &user, pid).await?;
    let pool = &state.pool;
    let categories = guru_db::catalog::list_categories(pool, user.id, pid).await?;
    let products = guru_db::catalog::list_products(pool, user.id, pid).await?;
    let saved: HashMap<Uuid, serde_json::Value> = guru_db::unit_economics::list(pool, user.id, pid)
        .await?
        .into_iter()
        .map(|r| (r.product_id, r.model))
        .collect();
    let mut rows = Vec::new();
    for p in &products {
        let model = saved.get(&p.id).and_then(model_of);
        let status = domain::status(model.as_ref(), &plan(&state, &user, pid, p.id).await?);
        let direction = p
            .primary_category_id
            .and_then(|c| categories.iter().find(|x| x.id == c))
            .map(|c| c.name.clone())
            .unwrap_or_default();
        rows.push((
            p.primary_category_id,
            UnitEconomicsProduct {
                id: p.id,
                name: p.name.clone(),
                kind: kind(p).to_owned(),
                direction,
                status,
            },
        ));
    }
    let ready_products = rows.iter().filter(|r| r.1.status == Status::Ready).count();
    let all: Vec<Status> = rows.iter().map(|r| r.1.status).collect();
    let mut directions: Vec<UnitEconomicsDirection> = categories
        .iter()
        .map(|c| UnitEconomicsDirection {
            id: c.id,
            name: c.name.clone(),
            status: Status::NotStarted,
            products: Vec::new(),
        })
        .collect();
    let mut ungrouped = Vec::new();
    for (category, row) in rows {
        match category.and_then(|c| directions.iter_mut().find(|d| d.id == c)) {
            Some(d) => d.products.push(row),
            None => ungrouped.push(row),
        }
    }
    for d in &mut directions {
        let statuses: Vec<Status> = d.products.iter().map(|p| p.status).collect();
        d.status = domain::aggregate(&statuses);
    }
    Ok(Json(UnitEconomics {
        ready_directions: directions
            .iter()
            .filter(|d| d.status == Status::Ready)
            .count(),
        directions,
        ungrouped,
        ready_products,
        products: products.len(),
        status: domain::aggregate(&all),
    }))
}

pub(crate) async fn view(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product_id: Uuid,
) -> ApiResult<ProductUnitEconomics> {
    let saved = db::get(&state.pool, user.id, pid, product_id).await?;
    build_view(state, user, pid, product_id, saved).await
}

async fn build_view(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product_id: Uuid,
    saved: Option<db::SavedModel>,
) -> ApiResult<ProductUnitEconomics> {
    let pool = &state.pool;
    let products = guru_db::catalog::list_products(pool, user.id, pid).await?;
    let p = products
        .iter()
        .find(|p| p.id == product_id)
        .ok_or(ApiError::NotFound)?;
    let direction = match p.primary_category_id {
        Some(c) => guru_db::catalog::list_categories(pool, user.id, pid)
            .await?
            .into_iter()
            .find(|x| x.id == c)
            .map(|x| x.name)
            .unwrap_or_default(),
        None => String::new(),
    };
    let continuum = p.continuum.as_deref().and_then(Continuum::from_key);
    let card_price = if guru_domain::site_product_page::has_product_card(continuum) {
        guru_db::site_product_pages::list(pool, user.id, pid)
            .await?
            .into_iter()
            .find(|r| r.product_id == product_id)
            .and_then(|r| {
                r.fields
                    .get("price")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_owned())
            })
            .unwrap_or_default()
    } else {
        String::new()
    };
    let version = saved.as_ref().map_or(0, |row| row.version);
    let saved = saved.and_then(|r| model_of(&r.model));
    let plan = plan(state, user, pid, product_id).await?;
    let status = domain::status(saved.as_ref(), &plan);
    let is_saved = saved.is_some();
    let model = saved.unwrap_or_else(|| domain::seeded(&p.name, kind(p) == "service", &card_price));
    let calc = domain::calculate(&model, &plan);
    Ok(ProductUnitEconomics {
        product_id,
        name: p.name.clone(),
        kind: kind(p).to_owned(),
        direction,
        status,
        saved: is_saved,
        version,
        model,
        plan: UnitPlan {
            start: plan.start,
            end: plan.end,
            volume: plan.volume,
            sales: plan.sales,
        },
        calc,
        card_price,
    })
}

#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/unit-economics", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductUnitEconomics), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_unit_economics(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((pid, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductUnitEconomics>> {
    require_product(&state, &user, pid, product_id).await?;
    Ok(Json(view(&state, &user, pid, product_id).await?))
}

/// Saves the whole calculator (every change; «Сбросить расчёт» saves an empty one). 422 for a wrong unit,
/// category or unit type, or too many rows.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/unit-economics", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current calculator version (0 if none)")), request_body = Model,
    responses((status = 200, body = ProductUnitEconomics), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn save_product_unit_economics(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((pid, product_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(model): Json<Model>,
) -> ApiResult<Json<ProductUnitEconomics>> {
    require_product(&state, &user, pid, product_id).await?;
    let expected = if_match_version(&headers)?;
    if expected < 0 {
        return Err(ApiError::validation(
            "If-Match",
            "Версия не может быть отрицательной.",
        ));
    }
    domain::validate(&model).map_err(|e| ApiError::Validation {
        field: "model",
        message: e.to_string(),
    })?;
    let value = serde_json::to_value(&model).map_err(|e| ApiError::Internal(e.to_string()))?;
    let saved = match db::save(&state.pool, pid, product_id, &value, expected).await? {
        Some(saved) => saved,
        None => {
            let current = db::get(&state.pool, user.id, pid, product_id).await?;
            match current {
                // A reload can retry a request that committed before its response arrived.
                Some(saved) if saved.version > expected && saved.model == value => saved,
                _ => {
                    let current = build_view(&state, &user, pid, product_id, current).await?;
                    return Err(ApiError::Conflict(serde_json::json!(current)));
                }
            }
        }
    };
    Ok(Json(
        build_view(&state, &user, pid, product_id, Some(saved)).await?,
    ))
}

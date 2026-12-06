//! Gate 5 «Стратегия и прогнозирование» · Компания: «Цель и период» and «Исходные показатели»
//! (docs/domain/02-gates-3-5.md «Цель и период · Исходные показатели (live 2.3.526)»). The goal is the primary
//! active company goal of Gate 0; the forecast period is stored per scope. Evaluation (campaign registry, approved
//! budgets), the calendar and the passport data sources are not ported, so the registry is empty, there is no budget
//! and no comparable measurement.

use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use chrono::{NaiveDate, Utc};
use guru_domain::forecasting::{self as domain, GoalGap, Key, Settings};
use guru_domain::passport_metrics::{self as periods, PeriodLength, Timing};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::goals::{GoalMetric, fields_of};
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/forecast/company", get(get_company_forecast))
        .route(
            "/projects/{id}/forecast/company/period",
            put(set_company_forecast_period),
        )
}

const COMPANY: &str = "company";

/// «Цель»: the primary company goal of Gate 0 as the forecast reads it.
#[derive(Debug, Serialize, ToSchema)]
pub struct ForecastGoal {
    /// The goal's metric, or the one its description names; `null` → «Не определена».
    pub metric: Option<GoalMetric>,
    /// Decimal string.
    pub target: Option<Decimal>,
    pub deadline: Option<NaiveDate>,
    /// A metric and a target: «Данные GURU», else «Цель не подтверждена».
    pub valid: bool,
    /// The deadline is the last day of the forecast period and not past.
    pub current: bool,
    /// «Целевой показатель»: shown only while the goal is current.
    pub target_readout: Option<Decimal>,
    /// «Для проверки достижения цели укажите …».
    pub missing: Vec<GoalGap>,
}

/// «Календарь: запланировано N, выполнено M.» for the forecast period.
#[derive(Debug, Serialize, ToSchema)]
pub struct ForecastCalendar {
    pub planned: i64,
    pub done: i64,
}

/// «Исходные показатели».
#[derive(Debug, Serialize, ToSchema)]
pub struct ForecastInputs {
    /// «Бюджет на период, ₽», decimal string.
    pub budget: Option<Decimal>,
    /// «Желаемый CPL, ₽»: the allowed cost of a lead goal, decimal string.
    pub desired_cpl: Option<Decimal>,
    /// «Кампании в реестре оценки: N».
    pub campaigns: i64,
    /// Only while the period is set.
    pub calendar: Option<ForecastCalendar>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyForecast {
    /// The control day (Moscow time).
    pub today: String,
    pub settings: Settings,
    pub timing: Timing,
    pub goal: ForecastGoal,
    pub inputs: ForecastInputs,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ForecastPeriodInput {
    pub key: Key,
    #[serde(default)]
    pub value: String,
}

fn today() -> NaiveDate {
    periods::control_day(Utc::now())
}

fn settings(row: Option<guru_db::forecast_periods::Row>) -> Settings {
    row.map(|r| Settings {
        duration: PeriodLength::parse(&r.duration),
        change: r.change,
        custom: r.custom,
    })
    .unwrap_or_default()
}

async fn view(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    settings: Settings,
) -> ApiResult<CompanyForecast> {
    let pool = &state.pool;
    let today = today();
    let goals = guru_db::goals::list(pool, user.id, pid).await?;
    let primary = goals
        .iter()
        .find(|g| g.archived_at.is_none() && g.is_primary)
        .map(fields_of);
    let products = guru_db::catalog::list_products(pool, user.id, pid).await?;
    let timing = domain::timing(&settings, today);
    let goal = domain::goal(primary.as_ref(), &timing, today);
    // No product has an approved budget for the exact period yet (Evaluation and the campaign plans are not ported).
    let budgets = vec![None; products.len()];
    Ok(CompanyForecast {
        today: today.format("%Y-%m-%d").to_string(),
        inputs: ForecastInputs {
            budget: domain::company_budget(timing.planned, &budgets),
            desired_cpl: goal.desired_cpl.map(|d| d.normalize()),
            campaigns: 0,
            calendar: timing.planned.then_some(ForecastCalendar {
                planned: 0,
                done: 0,
            }),
        },
        goal: ForecastGoal {
            metric: goal.metric.map(Into::into),
            target: goal.target.map(|d| d.normalize()),
            deadline: goal.deadline,
            valid: goal.valid,
            current: goal.current,
            target_readout: goal.target_readout.map(|d| d.normalize()),
            missing: goal.missing,
        },
        settings,
        timing,
    })
}

/// «Цель и период» and «Исходные показатели» of the company.
#[utoipa::path(get, path = "/api/projects/{id}/forecast/company", tag = "forecasting",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyForecast), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_forecast(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<CompanyForecast>> {
    require_project(&state, &user, id).await?;
    let saved = guru_db::forecast_periods::get(&state.pool, user.id, id, COMPANY).await?;
    Ok(Json(view(&state, &user, id, settings(saved)).await?))
}

/// Changes one control of the company forecast period: the change date, the duration or the days of «Своя».
#[utoipa::path(put, path = "/api/projects/{id}/forecast/company/period", tag = "forecasting",
    request_body = ForecastPeriodInput,
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyForecast), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_company_forecast_period(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ForecastPeriodInput>,
) -> ApiResult<Json<CompanyForecast>> {
    require_project(&state, &user, id).await?;
    let invalid = |message: &str| ApiError::Validation {
        field: "value",
        message: message.into(),
    };
    match input.key {
        Key::Duration if PeriodLength::parse(&input.value).is_none() => {
            return Err(invalid("unknown duration"));
        }
        Key::Custom if input.value.chars().count() > 10 => return Err(invalid("too long")),
        Key::Change if !input.value.is_empty() && periods::date(&input.value).is_none() => {
            return Err(invalid("expected YYYY-MM-DD"));
        }
        _ => {}
    }
    let before = settings(guru_db::forecast_periods::get(&state.pool, user.id, id, COMPANY).await?);
    let next = domain::apply(&before, input.key, &input.value);
    if next != before {
        guru_db::forecast_periods::save(
            &state.pool,
            id,
            COMPANY,
            &guru_db::forecast_periods::Row {
                change: next.change.clone(),
                duration: next.duration.map(PeriodLength::key).unwrap_or("").into(),
                custom: next.custom.clone(),
            },
        )
        .await?;
    }
    Ok(Json(view(&state, &user, id, next).await?))
}

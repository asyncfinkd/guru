//! Gate 5 «Стратегия и прогнозирование» · Компания: «Цель и период» and «Исходные показатели»
//! (docs/domain/02-gates-3-5.md «Цель и период · Исходные показатели (live 2.3.526)»). The goal is the primary
//! active company goal of Gate 0; the forecast period is stored per scope. Evaluation (campaign registry, approved
//! budgets) and the passport data sources are not ported, so the registry is empty, there is no budget
//! and no comparable measurement.
//!
//! «Маркетинговая воронка 5A» (02 «Маркетинговая воронка 5A · Компания»): the company stages read the real
//! statuses of their source blocks through the blocks' own builders.

use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use chrono::{NaiveDate, Utc};
use guru_domain::forecasting::{self as domain, GoalGap, Key, Settings};
use guru_domain::forecasting_funnel as funnel;
use guru_domain::passport_metrics::{self as periods, PeriodLength, Timing};
use guru_domain::traffic_services::ServiceStatus;
use guru_domain::{gate0, metrika_company};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::gates::domain_status;
use crate::routes::goals::{GoalMetric, fields_of};
use crate::routes::starting_point::{StartingPointStatus, require_project};
use crate::routes::traffic_readiness::TrafficReadiness;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/forecast/company", get(get_company_forecast))
        .route(
            "/projects/{id}/forecast/company/period",
            put(set_company_forecast_period),
        )
        .route(
            "/projects/{id}/forecast/company/funnel",
            get(get_company_funnel),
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
    // docs 03 «Gate 5 counts»: the company calendar over the forecast period.
    let calendar = match timing.after.as_ref().filter(|_| timing.planned) {
        Some(range) => match (
            guru_domain::passport_metrics::date(&range.start),
            guru_domain::passport_metrics::date(&range.end),
        ) {
            (Some(from), Some(to)) => {
                let (planned, done) =
                    crate::routes::calendar::forecast_counts(state, user, pid, from, to).await?;
                Some(ForecastCalendar { planned, done })
            }
            _ => Some(ForecastCalendar {
                planned: 0,
                done: 0,
            }),
        },
        None => None,
    };
    Ok(CompanyForecast {
        today: today.format("%Y-%m-%d").to_string(),
        inputs: ForecastInputs {
            budget: domain::company_budget(timing.planned, &budgets),
            desired_cpl: goal.desired_cpl.map(|d| d.normalize()),
            campaigns: 0,
            calendar,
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

/// «Маркетинговая воронка 5A» of the company: the five stages A1–A5.
#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyFunnel {
    pub stages: Vec<funnel::StageView>,
}

/// The company 5A stages from the source blocks' own statuses (also read by the sidebar for the Gate 5 steps).
/// The caller passes what it has already computed: the Gate 0 statuses, the Gate 1 comparison status and the Gate 2
/// services.
pub(crate) async fn company_funnel(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    gate0: &StartingPointStatus,
    comparison: gate0::BlockStatus,
    traffic: &TrafficReadiness,
) -> ApiResult<Vec<funnel::StageView>> {
    let pool = &state.pool;
    let block = |b: gate0::Block| {
        gate0
            .blocks
            .iter()
            .find(|x| x.key == b.key())
            .map_or(gate0::BlockStatus::NotStarted, |x| domain_status(x.status))
    };
    let brand =
        crate::routes::brand::domain_of(guru_db::brand::get(pool, user.id, pid).await?.as_ref());
    let segment_rows: Vec<_> = guru_db::segments::list(pool, user.id, pid)
        .await?
        .into_iter()
        .filter(|s| s.archived_at.is_none())
        .collect();
    let segments: Vec<funnel::SegmentRef<'_>> = segment_rows
        .iter()
        .map(|s| funnel::SegmentRef {
            id: s.id,
            unified: s.unified.as_deref(),
            is_primary: s.is_primary,
        })
        .collect();
    let offer_rows = guru_db::offers::list(pool, user.id, pid).await?;
    let offers: Vec<funnel::OfferRef<'_>> = offer_rows
        .iter()
        .map(|o| funnel::OfferRef {
            segment_id: o.segment_id,
            unified: o.unified.as_deref(),
        })
        .collect();
    let phrases = crate::routes::keywords::phrases_of(
        &guru_db::keywords::list(pool, user.id, pid, None).await?,
    );
    let (_, _, platform) = crate::routes::marketing::entries(
        guru_db::marketing::get(pool, user.id, pid).await?.as_ref(),
    );
    let sources = funnel::CompanySources {
        brand_purpose: block(gate0::Block::BrandPurpose),
        segmentation: block(gate0::Block::Segmentation),
        positioning: block(gate0::Block::Positioning),
        offer: block(gate0::Block::Offer),
        keyword_foundation: block(gate0::Block::KeywordFoundation),
        comparison,
        metrika_ready: traffic
            .services
            .iter()
            .any(|s| s.id == metrika_company::SERVICE_ID && s.status == ServiceStatus::Ready),
        legal_ready: guru_domain::platform::legal_ready(
            &guru_domain::platform::legal_rows(&platform.legal, &platform.fixed),
            &guru_domain::platform::questions(&platform.legal),
        ),
        brand_value: brand.unified.as_deref(),
        segments: &segments,
        offers: &offers,
        phrases: &phrases,
    };
    Ok(funnel::company_stages(&sources))
}

/// «Маркетинговая воронка 5A» of the company: per stage the «Текущий прогноз» checklist of upstream sources and
/// the «Показатели» rail.
#[utoipa::path(get, path = "/api/projects/{id}/forecast/company/funnel", tag = "forecasting",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyFunnel), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_funnel(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<CompanyFunnel>> {
    require_project(&state, &user, id).await?;
    let gate0 = crate::routes::starting_point::status(&state, &user, id).await?;
    let comparison = crate::routes::comparison::build(&state, &user, id).await?;
    let traffic = crate::routes::traffic_readiness::build(&state, &user, id).await?;
    let stages = company_funnel(
        &state,
        &user,
        id,
        &gate0,
        domain_status(comparison.status),
        &traffic,
    )
    .await?;
    Ok(Json(CompanyFunnel { stages }))
}

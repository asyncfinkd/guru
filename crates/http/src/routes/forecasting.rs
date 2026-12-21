//! Gate 5 «Стратегия и прогнозирование» · Компания: «Цель и период» and «Исходные показатели»
//! (docs/domain/02-gates-3-5.md «Цель и период · Исходные показатели (live 2.3.526)»). The goal is the primary
//! active company goal of Gate 0; the forecast period is stored per scope. Campaigns come from the Gate 4 registry.
//!
//! «Маркетинговая воронка 5A» (02 «Маркетинговая воронка 5A · Компания»): the company stages read the real
//! statuses of their source blocks through the blocks' own builders.
//!
//! The product scope (02 «Прогноз · Продукт/Услуга (live 2.3.526)») has the same blocks under
//! `/forecast/products/{product_id}`: its period is stored under `product:<id>`, its goal is Gate 0 «Бизнес-цель ·
//! Продукт/Услуга» and its checklist reads the product's own source blocks.

use std::collections::{BTreeMap, BTreeSet};

use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use chrono::{NaiveDate, Utc};
use guru_domain::evaluation_tools::{self, Tool};
use guru_domain::forecasting::{self as domain, GoalGap, Key, Settings};
use guru_domain::forecasting_funnel as funnel;
use guru_domain::goal::GoalFields;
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
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::{StartingPointStatus, require_project};
use crate::routes::traffic_readiness::TrafficReadiness;

use super::evaluation_data::{EvalRegistryRow, Scoped};
use super::evaluation_landings::campaign_has_product_page;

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
        .route(
            "/projects/{id}/forecast/products/{product_id}",
            get(get_product_forecast),
        )
        .route(
            "/projects/{id}/forecast/products/{product_id}/period",
            put(set_product_forecast_period),
        )
        .route(
            "/projects/{id}/forecast/products/{product_id}/funnel",
            get(get_product_funnel),
        )
}

const COMPANY: &str = "company";

/// The stored scope of a forecast: `company` or `product:<uuid>`.
pub(crate) fn scope_key(product: Option<Uuid>) -> String {
    product.map_or_else(|| COMPANY.to_owned(), |p| format!("product:{p}"))
}

/// The product's goal as the forecast reads it (a draft plan is no goal).
pub(crate) async fn product_goal(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Uuid,
) -> ApiResult<Option<domain::ProductGoal>> {
    let record = guru_db::product_goal::get(&state.pool, user.id, pid, product).await?;
    Ok(domain::product_goal(
        &crate::routes::product_goal::domain_of(record.as_ref()),
    ))
}

/// The goal of a scope: the primary company goal, or the product's goal.
pub(crate) async fn scope_goal(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Option<Uuid>,
) -> ApiResult<(Option<GoalFields>, Option<domain::ProductGoal>)> {
    match product {
        Some(p) => {
            let g = product_goal(state, user, pid, p).await?;
            Ok((g.as_ref().map(|g| g.fields.clone()), g))
        }
        None => {
            let goals = guru_db::goals::list(&state.pool, user.id, pid).await?;
            Ok((
                goals
                    .iter()
                    .find(|g| g.archived_at.is_none() && g.is_primary)
                    .map(fields_of),
                None,
            ))
        }
    }
}

/// «Бюджет на период, ₽» of every product for its own forecast period (legacy `gsfV14Product` per product).
pub(crate) async fn product_budgets(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    products: &[guru_db::catalog::ProductRow],
    today: NaiveDate,
) -> ApiResult<Vec<Option<Decimal>>> {
    let mut out = Vec::with_capacity(products.len());
    for p in products {
        let saved =
            guru_db::forecast_periods::get(&state.pool, user.id, pid, &scope_key(Some(p.id)))
                .await?;
        let timing = domain::timing(&settings(saved), today);
        let goal = product_goal(state, user, pid, p.id).await?;
        let view = domain::goal(goal.as_ref().map(|g| &g.fields), &timing, today);
        out.push(domain::product_budget(&view, goal.as_ref(), &timing));
    }
    Ok(out)
}

/// «Цель»: the primary company goal of Gate 0 as the forecast reads it.
#[derive(Debug, Serialize, ToSchema)]
pub struct ForecastGoal {
    /// The goal's saved metric, or null until one is selected.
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_economics: Option<super::unit_economics::OrderEconomicSource>,
    /// «Кампании в реестре оценки: N».
    pub campaigns: usize,
    /// The rows behind the selected product's count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_campaigns: Option<ForecastProductCampaigns>,
    /// Saved Search groups for the selected product.
    pub search_groups: Option<ForecastSearchGroups>,
    /// Only while the period is set.
    pub calendar: Option<ForecastCalendar>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline: Option<guru_domain::forecasting_baseline::ForecastBaseline>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ForecastSearchGroups {
    pub fixed: usize,
    pub draft: usize,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ForecastProductCampaigns {
    pub direct: Vec<ForecastRegistryCampaign>,
    pub confirmed_page: Vec<ForecastRegistryCampaign>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ForecastRegistryCampaign {
    pub id: Option<Uuid>,
    pub external_id: String,
    pub name: String,
    pub account_id: String,
    pub placements: Vec<Tool>,
}

impl ForecastRegistryCampaign {
    fn new(row: EvalRegistryRow, placements: Vec<Tool>) -> Self {
        Self {
            id: row.id,
            external_id: row.external_id,
            name: row.name,
            account_id: row.account_id,
            placements,
        }
    }

    fn direct(row: EvalRegistryRow, disabled: &BTreeSet<String>) -> Self {
        let placements = if row.direct_placements.is_empty() {
            row.tool.into_iter().collect()
        } else {
            row.direct_placements.clone()
        };
        let placements = placements
            .into_iter()
            .filter(|tool| evaluation_tools::visible(*tool, disabled))
            .collect();
        Self::new(row, placements)
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyForecast {
    /// The control day (Moscow time).
    pub today: String,
    pub settings: Settings,
    pub timing: Timing,
    pub goal: ForecastGoal,
    pub inputs: ForecastInputs,
    pub plan_context: super::forecast_plan_context::ForecastPlanContext,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ForecastPeriodInput {
    pub key: Key,
    #[serde(default)]
    pub value: String,
}

pub(crate) fn today() -> NaiveDate {
    periods::control_day(Utc::now())
}

pub(crate) fn settings(row: Option<guru_db::forecast_periods::Row>) -> Settings {
    row.map(|r| Settings {
        duration: PeriodLength::parse(&r.duration),
        change: r.change,
        custom: r.custom,
        plan_version_id: r.plan_version_id,
    })
    .unwrap_or_default()
}

async fn product_campaigns(
    pool: &sqlx::PgPool,
    project: Uuid,
    product: Uuid,
    evaluation: &guru_db::evaluation::EvaluationData,
    disabled: &BTreeSet<String>,
    baseline: Option<(NaiveDate, NaiveDate)>,
    today: NaiveDate,
) -> ApiResult<ForecastProductCampaigns> {
    let rows = Scoped::active(evaluation, Some(product), disabled).registry();
    let attached: BTreeSet<_> = rows.iter().filter_map(|row| row.id).collect();
    let direct = rows
        .into_iter()
        .map(|row| ForecastRegistryCampaign::direct(row, disabled))
        .collect();
    let mut matched: BTreeMap<Uuid, Vec<Tool>> = BTreeMap::new();
    for ((id, placement), links) in
        guru_db::evaluation_landings::product_history(pool, project, product).await?
    {
        let tool = match placement.as_str() {
            "yandex_search" => Tool::YandexSearch,
            "yandex_rsya" => Tool::YandexRsya,
            _ => continue,
        };
        if !attached.contains(&id)
            && evaluation_tools::visible(tool, disabled)
            && campaign_has_product_page(
                evaluation, id, &placement, &links, product, baseline, today,
            )
        {
            matched.entry(id).or_default().push(tool);
        }
    }
    let confirmed_page = if matched.is_empty() {
        Vec::new()
    } else {
        Scoped::active(evaluation, None, disabled)
            .registry()
            .into_iter()
            .filter_map(|row| {
                let placements = matched.remove(&row.id?)?;
                Some(ForecastRegistryCampaign::new(row, placements))
            })
            .collect()
    };
    Ok(ForecastProductCampaigns {
        direct,
        confirmed_page,
    })
}

async fn view(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Option<Uuid>,
    settings: Settings,
) -> ApiResult<CompanyForecast> {
    let pool = &state.pool;
    let today = today();
    let ((fields, _), evaluation, disabled) = tokio::try_join!(
        scope_goal(state, user, pid, product),
        async { Ok::<_, ApiError>(guru_db::evaluation::load(pool, user.id, pid).await?) },
        super::marketing::disabled_for_project(state, user, pid),
    )?;
    let prepared = super::forecast_plan_context::prepare(
        state,
        user,
        pid,
        product,
        &evaluation,
        &disabled,
        &settings,
    )
    .await?;
    let goal = prepared.goal(fields.as_ref(), today);
    let baseline = super::forecast_baseline::load(
        state,
        user,
        pid,
        product,
        &evaluation,
        &disabled,
        &prepared,
    )
    .await?
    .map(|selection| selection.view);
    let timing = prepared.timing;
    let budget = if product.is_none()
        && prepared.context.active_plan_version.is_none()
        && !prepared.context.selection_unavailable
    {
        let products = guru_db::catalog::list_products(pool, user.id, pid).await?;
        let budgets = product_budgets(state, user, pid, &products, today).await?;
        domain::company_budget(timing.planned, &budgets)
    } else {
        prepared.budget
    };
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
    let product_campaigns = match product {
        Some(product) => {
            let baseline = timing
                .before
                .as_ref()
                .and_then(|range| periods::date(&range.start).zip(periods::date(&range.end)));
            Some(
                product_campaigns(pool, pid, product, &evaluation, &disabled, baseline, today)
                    .await?,
            )
        }
        None => None,
    };
    let campaigns = match &product_campaigns {
        Some(rows) => rows.direct.len() + rows.confirmed_page.len(),
        None => Scoped::active(&evaluation, None, &disabled)
            .registry()
            .len(),
    };
    let search_groups = match product {
        Some(product) if !disabled.contains("yandex_search") => {
            let groups = guru_db::product_search::groups(pool, user.id, pid, product).await?;
            let fixed = groups.iter().filter(|group| group.fixed).count();
            Some(ForecastSearchGroups {
                fixed,
                draft: groups.len() - fixed,
            })
        }
        _ => None,
    };
    Ok(CompanyForecast {
        today: today.format("%Y-%m-%d").to_string(),
        inputs: ForecastInputs {
            budget: budget.map(|d| d.normalize()),
            desired_cpl: goal.desired_cpl.map(|d| d.normalize()),
            order_economics: match product {
                Some(product) => {
                    super::unit_economics::economic_source(state, user, pid, product).await?
                }
                None => None,
            },
            campaigns,
            product_campaigns,
            search_groups,
            calendar,
            baseline,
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
        plan_context: prepared.context,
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
    Ok(Json(view(&state, &user, id, None, settings(saved)).await?))
}

/// «Цель и период» and «Исходные показатели» of one product (the same shape as the company's).
#[utoipa::path(get, path = "/api/projects/{id}/forecast/products/{product_id}", tag = "forecasting",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = CompanyForecast), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_forecast(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<CompanyForecast>> {
    require_product(&state, &user, id, product).await?;
    let saved =
        guru_db::forecast_periods::get(&state.pool, user.id, id, &scope_key(Some(product))).await?;
    Ok(Json(
        view(&state, &user, id, Some(product), settings(saved)).await?,
    ))
}

/// Changes one control of the company forecast period: the change date, the duration or the days of «Своя».
#[utoipa::path(put, path = "/api/projects/{id}/forecast/company/period", tag = "forecasting",
    request_body = ForecastPeriodInput,
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyForecast), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn set_company_forecast_period(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ForecastPeriodInput>,
) -> ApiResult<Json<CompanyForecast>> {
    require_project(&state, &user, id).await?;
    set_period(&state, &user, id, None, input).await
}

/// Changes one control of a product's forecast period.
#[utoipa::path(put, path = "/api/projects/{id}/forecast/products/{product_id}/period", tag = "forecasting",
    request_body = ForecastPeriodInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = CompanyForecast), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn set_product_forecast_period(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<ForecastPeriodInput>,
) -> ApiResult<Json<CompanyForecast>> {
    require_product(&state, &user, id, product).await?;
    set_period(&state, &user, id, Some(product), input).await
}

async fn set_period(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    product: Option<Uuid>,
    input: ForecastPeriodInput,
) -> ApiResult<Json<CompanyForecast>> {
    let scope = scope_key(product);
    let invalid = |message: &str| ApiError::Validation {
        field: "value",
        message: message.into(),
    };
    let selected_plan = match input.key {
        Key::Plan if !input.value.is_empty() => {
            let version = input
                .value
                .parse()
                .map_err(|_| invalid("expected approved version id"))?;
            Some(
                super::forecast_plan_context::require_plan(state, user, id, product, version)
                    .await?,
            )
        }
        Key::Duration if PeriodLength::parse(&input.value).is_none() => {
            return Err(invalid("unknown duration"));
        }
        Key::Custom if input.value.chars().count() > 10 => return Err(invalid("too long")),
        Key::Change if !input.value.is_empty() && periods::date(&input.value).is_none() => {
            return Err(invalid("expected YYYY-MM-DD"));
        }
        _ => None,
    };
    // Read-modify-write: a parallel change of another key is reloaded and this one applied again on top of it.
    let mut attempt = 0;
    let next = loop {
        attempt += 1;
        let binding = match &selected_plan {
            Some(plan) => {
                super::forecast_goal_binding::capture(state, user, id, product, plan).await?
            }
            None => None,
        };
        let stored = guru_db::forecast_periods::get(&state.pool, user.id, id, &scope).await?;
        let before = settings(stored.clone());
        let next = domain::apply(&before, input.key, &input.value);
        if next == before && binding.is_none() {
            break next;
        }
        let row = guru_db::forecast_periods::Row {
            change: next.change.clone(),
            duration: next.duration.map(PeriodLength::key).unwrap_or("").into(),
            custom: next.custom.clone(),
            plan_version_id: next.plan_version_id,
        };
        if guru_db::forecast_periods::save(
            &state.pool,
            id,
            &scope,
            stored.as_ref(),
            &row,
            binding.as_ref(),
        )
        .await?
        {
            break next;
        }
        if attempt >= 3 {
            return Err(ApiError::Busy(
                "Настройки периода одновременно изменили в другом окне. Повторите действие.",
            ));
        }
    };
    Ok(Json(view(state, user, id, product, next).await?))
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

/// The product 5A stages from the product's own source blocks (legacy `productStages`).
pub(crate) async fn product_funnel(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Uuid,
) -> ApiResult<Vec<funnel::StageView>> {
    use guru_domain::forecasting_product::{ProductSources, product_stages};
    use guru_domain::site_audit::Decision;
    use guru_domain::site_product_page::Section;
    let pool = &state.pool;
    let gate0 = crate::routes::starting_point::status(state, user, pid).await?;
    let foundation = gate0
        .products
        .iter()
        .find(|p| p.product_id == product)
        .map_or(gate0::BlockStatus::NotStarted, |p| domain_status(p.status));
    let comparison = crate::routes::product_comparison::build(state, user, pid, product)
        .await?
        .0
        .status;
    let traffic = crate::routes::product_traffic::respond(state, user, pid, product)
        .await?
        .0;
    let landing_ready = traffic.services.iter().any(|s| {
        s.id == guru_domain::product_traffic::LANDING_ID
            && matches!(s.status, ServiceStatus::Ready | ServiceStatus::NotNeeded)
    });
    let metrika_ready = traffic.yandex.services.iter().any(|s| {
        s.id == guru_domain::product_yandex::METRIKA_ID
            && s.status == guru_domain::product_yandex::Status::Ready
    });
    let delivery_ready = guru_db::site_product_pages::list(pool, user.id, pid)
        .await?
        .into_iter()
        .find(|p| p.product_id == product)
        .map(|p| {
            crate::routes::site_audit::products::decisions(&p.decisions).get(&Section::Delivery)
                == Some(&Decision::Implemented)
        });
    // «Сегмент ЦА»: the first company segment the product uses (primary first).
    let segments: Vec<_> = guru_db::segments::list(pool, user.id, pid)
        .await?
        .into_iter()
        .filter(|s| s.archived_at.is_none())
        .collect();
    let mut active: Vec<&_> = segments.iter().collect();
    active.sort_by_key(|s| !s.is_primary);
    let ids: Vec<Uuid> = active.iter().map(|s| s.id).collect();
    let selection = guru_db::product_strategy::selections(pool, user.id, pid)
        .await?
        .into_iter()
        .find(|s| s.product_id == product)
        .and_then(|s| s.segment_ids);
    let chosen = guru_domain::product::resolve_segments(&ids, selection.as_deref());
    let segment = active
        .iter()
        .find(|s| chosen.contains(&s.id))
        .and_then(|s| s.unified.clone());
    let jtbd = guru_db::jtbd::list(pool, user.id, pid, product)
        .await?
        .unwrap_or_default()
        .iter()
        .map(|r| crate::routes::jtbd::domain_of(r).sentence(false))
        .find(|s| !s.trim().is_empty());
    let positioning = guru_db::product_strategy::positionings(pool, user.id, pid)
        .await?
        .into_iter()
        .find(|r| r.product_id == product)
        .and_then(|r| r.unified);
    let usp = guru_db::product_strategy::usps(pool, user.id, pid)
        .await?
        .into_iter()
        .find(|r| r.product_id == product)
        .and_then(|r| r.unified);
    let offer = guru_db::product_offers::list_for_project(pool, user.id, pid)
        .await?
        .into_iter()
        .filter(|r| r.product_id == product)
        .find_map(|r| r.unified.filter(|u| !u.trim().is_empty()));
    Ok(product_stages(&ProductSources {
        foundation,
        comparison: domain_status(comparison),
        landing_ready,
        delivery_ready,
        metrika_ready,
        metrika_evidence: traffic.conversion_evidence(product).as_deref(),
        segment: segment.as_deref(),
        jtbd: jtbd.as_deref(),
        positioning: positioning.as_deref(),
        usp: usp.as_deref(),
        offer: offer.as_deref(),
    }))
}

/// «Маркетинговая воронка 5A» of one product: the product checklist per stage (legacy `productStages`).
#[utoipa::path(get, path = "/api/projects/{id}/forecast/products/{product_id}/funnel", tag = "forecasting",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = CompanyFunnel), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_funnel(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<CompanyFunnel>> {
    require_product(&state, &user, id, product).await?;
    let stages = product_funnel(&state, &user, id, product).await?;
    Ok(Json(CompanyFunnel { stages }))
}

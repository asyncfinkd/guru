//! Manual commercial facts for a verified Direct campaign, placement, landing and report period.

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, put};
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::evaluation_business as db;
use guru_domain::evaluation_business::{self, BusinessLead, BusinessMetrics, BusinessSource};
use guru_domain::evaluation_import::Metric;
use guru_domain::evaluation_tools::Tool;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::types::Json as DbJson;
use utoipa::ToSchema;
use uuid::Uuid;

use super::evaluation_data::EvaluationScopeQuery;
use super::evaluation_landings::{self as landings, Sources};
use super::starting_point::require_project;
use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/evaluation/business",
            get(get_business).put(save_business),
        )
        .route(
            "/projects/{id}/evaluation/business/close",
            put(close_business),
        )
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BusinessTarget {
    pub campaign_id: Uuid,
    pub placement: Tool,
    pub report_id: Uuid,
    pub page_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BusinessContext {
    pub target: BusinessTarget,
    pub campaign: String,
    pub external_campaign_id: String,
    pub account_id: String,
    pub product_id: Option<Uuid>,
    pub page_url: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub currency: String,
    pub time_zone: String,
    pub attribution: String,
    pub vat: String,
    pub coverage: String,
}

impl BusinessContext {
    fn same_scope(&self, other: &Self) -> bool {
        self.target.campaign_id == other.target.campaign_id
            && self.target.placement == other.target.placement
            && self.target.page_key == other.target.page_key
            && self.account_id == other.account_id
            && self.product_id == other.product_id
            && self.page_url == other.page_url
            && self.period_start == other.period_start
            && self.period_end == other.period_end
            && self.currency == other.currency
            && self.time_zone == other.time_zone
            && self.attribution == other.attribution
            && self.vat == other.vat
            && self.coverage == other.coverage
    }

    fn visible(&self, product: Option<Uuid>) -> bool {
        product.is_none() || self.product_id == product
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BusinessRevision {
    pub target: BusinessTarget,
    pub version: i64,
    pub lead: BusinessLead,
    pub confirmed_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BusinessPeriod {
    pub context: BusinessContext,
    pub spend: Option<Decimal>,
    pub accepts_new: bool,
    pub metrics: BusinessMetrics,
    pub records: Vec<BusinessRevision>,
    pub profit_basis: Option<String>,
    pub net_profit: Option<Decimal>,
    pub period_costs: Option<Decimal>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BusinessInput {
    pub target: BusinessTarget,
    pub lead: BusinessLead,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BusinessCloseInput {
    pub target: BusinessTarget,
    pub basis: String,
    pub period_costs: Decimal,
    pub previous_period_costs: Option<Decimal>,
}

fn period_profit(period: &BusinessPeriod, costs: Decimal) -> Option<Decimal> {
    if !period.accepts_new || period.records.is_empty() {
        return None;
    }
    evaluation_business::net_profit(
        period.records.iter().map(|record| &record.lead),
        &period.metrics,
        period.spend,
        costs,
    )
}

fn profit_basis(period: &BusinessPeriod) -> Option<String> {
    period_profit(period, Decimal::ZERO)?;
    let records: Vec<_> = period
        .records
        .iter()
        .map(|row| {
            (
                &row.lead.source,
                &row.lead.lead_id,
                row.version,
                row.confirmed_at,
            )
        })
        .collect();
    let evidence = json!((&period.context, period.spend, records));
    Some(format!("{:x}", Sha256::digest(evidence.to_string())))
}

fn period(context: BusinessContext, spend: Option<Decimal>, accepts_new: bool) -> BusinessPeriod {
    BusinessPeriod {
        context,
        spend,
        accepts_new,
        records: Vec::new(),
        metrics: BusinessMetrics::default(),
        profit_basis: None,
        net_profit: None,
        period_costs: None,
    }
}

fn recalculate(period: &mut BusinessPeriod) {
    period.metrics =
        evaluation_business::metrics(period.records.iter().map(|row| &row.lead), period.spend);
    period.profit_basis = profit_basis(period);
}

fn current_closure<'a>(
    period: &BusinessPeriod,
    closures: &'a [db::Closure],
) -> Option<&'a db::Closure> {
    let target = json!(&period.context.target);
    let basis = period.profit_basis.as_ref()?;
    closures
        .iter()
        .find(|row| row.target.0 == target && row.basis.0.as_str() == Some(basis))
}

fn stored(row: db::Revision) -> ApiResult<(BusinessContext, BusinessRevision)> {
    let bad_data = |e: serde_json::Error| ApiError::Internal(e.to_string());
    let context: BusinessContext = serde_json::from_value(row.context.0).map_err(bad_data)?;
    let revision = BusinessRevision {
        target: context.target.clone(),
        version: row.version,
        lead: serde_json::from_value(row.lead.0).map_err(bad_data)?,
        confirmed_at: row.confirmed_at,
    };
    Ok((context, revision))
}

async fn available(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
) -> ApiResult<Vec<(BusinessContext, Option<Decimal>)>> {
    let data = guru_db::evaluation::load(&state.pool, user.id, project).await?;
    let pages: BTreeMap<_, _> = landings::pages(state, user, project)
        .await?
        .into_iter()
        .filter(|page| product.is_none() || page.product_id == product)
        .map(|page| (page.key.clone(), page))
        .collect();
    let mut contexts: Vec<(BusinessContext, Option<Decimal>)> = Vec::new();
    for (key, tool) in [
        ("yandex_search", Tool::YandexSearch),
        ("yandex_rsya", Tool::YandexRsya),
    ] {
        let histories =
            guru_db::evaluation_landings::placement_history(&state.pool, project, key).await?;
        for campaign in &data.campaigns {
            let Some(history) = histories.get(&campaign.id) else {
                continue;
            };
            let Ok(sources) = Sources::for_report(&data, campaign.id, key, None) else {
                continue;
            };
            let reports: BTreeMap<_, _> = sources
                .reports
                .iter()
                .map(|r| (r.import.id, &r.meta))
                .collect();
            for result in landings::results_by_report(&sources.reports, history) {
                let Some(meta) = reports.get(&result.report_id) else {
                    continue;
                };
                let page_key = result.product_id.map_or_else(
                    || result.page_key.unwrap_or_default(),
                    |id| format!("product:{id}"),
                );
                if !pages.get(&page_key).is_some_and(|page| {
                    page.url == result.page_url && page.product_id == result.product_id
                }) || meta.currency.is_empty()
                    || result.period_start > result.period_end
                {
                    continue;
                }
                let context = BusinessContext {
                    target: BusinessTarget {
                        campaign_id: campaign.id,
                        placement: tool,
                        report_id: result.report_id,
                        page_key,
                    },
                    campaign: campaign.name.clone(),
                    external_campaign_id: campaign.external_id.clone(),
                    account_id: campaign.account_id.clone(),
                    product_id: result.product_id,
                    page_url: result.page_url,
                    period_start: result.period_start,
                    period_end: result.period_end,
                    currency: meta.currency.clone(),
                    time_zone: meta.time_zone.clone(),
                    attribution: meta.attribution.clone(),
                    vat: meta.vat.clone(),
                    coverage: meta.coverage.clone(),
                };
                if !contexts.iter().any(|(other, _)| context.same_scope(other)) {
                    let spend = result.spend.filter(|spend| {
                        result.complete_scope
                            && !result.incomplete.contains(&Metric::Spend)
                            && *spend >= Decimal::ZERO
                    });
                    contexts.push((context, spend));
                }
            }
        }
    }
    contexts.sort_by_key(|(context, _)| std::cmp::Reverse(context.period_end));
    Ok(contexts)
}

#[utoipa::path(get, path = "/api/projects/{id}/evaluation/business", tag = "evaluation",
    params(("id" = Uuid, Path), EvaluationScopeQuery),
    responses((status = 200, body = Vec<BusinessPeriod>), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_business(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(query): Query<EvaluationScopeQuery>,
) -> ApiResult<Json<Vec<BusinessPeriod>>> {
    require_project(&state, &user, id).await?;
    Ok(Json(
        periods_for_scope(&state, &user, id, query.product_id).await?,
    ))
}

pub(super) async fn periods_for_scope(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    product_id: Option<Uuid>,
) -> ApiResult<Vec<BusinessPeriod>> {
    let mut periods: Vec<_> = available(state, user, id, product_id)
        .await?
        .into_iter()
        .map(|(context, spend)| period(context, spend, true))
        .collect();
    for row in db::latest(&state.pool, user.id, id).await? {
        let (context, revision) = stored(row)?;
        if !context.visible(product_id) {
            continue;
        }
        if let Some(period) = periods.iter_mut().find(|p| p.context.same_scope(&context)) {
            period.records.push(revision);
        } else {
            let mut historical = period(context, None, false);
            historical.records.push(revision);
            periods.push(historical);
        }
    }
    let closures = db::closures(&state.pool, user.id, id).await?;
    for period in &mut periods {
        recalculate(period);
        if let Some(closure) = current_closure(period, &closures) {
            period.period_costs = Some(closure.period_costs);
            period.net_profit = period_profit(period, closure.period_costs);
        }
    }
    Ok(periods)
}

#[utoipa::path(put, path = "/api/projects/{id}/evaluation/business", tag = "evaluation",
    params(("id" = Uuid, Path), ("If-Match" = i64, Header, description = "Lead revision, 0 to create"), EvaluationScopeQuery),
    request_body = BusinessInput,
    responses((status = 200, body = BusinessRevision), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn save_business(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(query): Query<EvaluationScopeQuery>,
    headers: HeaderMap,
    Json(input): Json<BusinessInput>,
) -> ApiResult<Json<BusinessRevision>> {
    require_project(&state, &user, id).await?;
    let version = if_match_version(&headers)?;
    let lead = input.lead;
    let candidates = if version == 0 {
        available(&state, &user, id, query.product_id).await?
    } else {
        Vec::new()
    };

    let mut tx = db::lock(&state.pool, user.id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    let revisions = db::latest(&mut *tx, user.id, id)
        .await?
        .into_iter()
        .map(stored)
        .collect::<ApiResult<Vec<_>>>()?;
    let is_same =
        |other: &BusinessLead| other.source == lead.source && other.lead_id == lead.lead_id;
    let previous = revisions.iter().find(|(_, row)| is_same(&row.lead));

    let context = match previous {
        Some((context, row)) => {
            let matches_scope = candidates.iter().any(|(candidate, _)| {
                candidate.target == input.target && candidate.same_scope(context)
            });
            if !context.visible(query.product_id)
                || (context.target != input.target && !matches_scope)
            {
                return Err(ApiError::validation(
                    "target",
                    "Заявка уже привязана к другому срезу.",
                ));
            }
            if row.lead == lead {
                return Ok(Json(BusinessRevision {
                    target: context.target.clone(),
                    version: row.version,
                    lead,
                    confirmed_at: row.confirmed_at,
                }));
            }
            if row.version != version {
                return Err(ApiError::Conflict(json!({ "version": row.version })));
            }
            if !lead.preserves_events(&row.lead) {
                return Err(ApiError::validation(
                    "lead",
                    "Подтверждённые операции сохраняются в истории.",
                ));
            }
            context.clone()
        }
        None if version == 0 => candidates
            .into_iter()
            .find_map(|(context, _)| (context.target == input.target).then_some(context))
            .ok_or_else(|| {
                ApiError::validation("target", "Выберите подтверждённый срез кампании.")
            })?,
        None => return Err(ApiError::Conflict(json!({ "version": 0 }))),
    };

    let now = Utc::now();
    let today = context.time_zone.parse::<chrono_tz::Tz>().map_or_else(
        |_| now.date_naive(),
        |zone| now.with_timezone(&zone).date_naive(),
    );
    if !lead.valid(today) {
        return Err(ApiError::validation(
            "lead",
            "Проверьте ID, даты, суммы и статусы.",
        ));
    }
    if !(context.period_start..=context.period_end).contains(&lead.date) {
        return Err(ApiError::validation(
            "date",
            "Дата заявки должна входить в период отчёта.",
        ));
    }
    if revisions
        .iter()
        .any(|(_, row)| !is_same(&row.lead) && lead.shares_events(&row.lead))
    {
        return Err(ApiError::validation(
            "lead",
            "Операция с таким ID уже связана с другой заявкой.",
        ));
    }
    let source = match lead.source {
        BusinessSource::Tilda => "tilda",
        BusinessSource::Workshop => "workshop",
        BusinessSource::Crm => "crm",
    };
    let to_json_error = |e: serde_json::Error| ApiError::Internal(e.to_string());
    let updated = db::append(
        &mut tx,
        user.id,
        id,
        db::Write {
            source,
            lead_id: &lead.lead_id,
            version: version + 1,
            context: serde_json::to_value(context).map_err(to_json_error)?,
            lead: serde_json::to_value(&lead).map_err(to_json_error)?,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(stored(updated)?.1))
}

#[utoipa::path(put, path = "/api/projects/{id}/evaluation/business/close", tag = "evaluation",
    params(("id" = Uuid, Path), EvaluationScopeQuery),
    request_body = BusinessCloseInput,
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn close_business(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(query): Query<EvaluationScopeQuery>,
    Json(input): Json<BusinessCloseInput>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    let (context, spend) = available(&state, &user, id, query.product_id)
        .await?
        .into_iter()
        .find(|(context, _)| context.target == input.target)
        .ok_or_else(|| ApiError::validation("target", "Выберите подтверждённый срез кампании."))?;
    let mut period = period(context, spend, true);
    let mut tx = db::lock(&state.pool, user.id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    for row in db::latest(&mut *tx, user.id, id).await? {
        let (context, revision) = stored(row)?;
        if period.context.same_scope(&context) {
            period.records.push(revision);
        }
    }
    recalculate(&mut period);
    if period.profit_basis.as_ref() != Some(&input.basis) {
        return Err(ApiError::Conflict(json!({ "basis": period.profit_basis })));
    }
    if period_profit(&period, input.period_costs).is_none() {
        return Err(ApiError::validation(
            "period_costs",
            "Проверьте полноту данных и сумму расходов периода.",
        ));
    }
    let closures = db::closures(&mut *tx, user.id, id).await?;
    let current = current_closure(&period, &closures).map(|row| row.period_costs);
    if current == Some(input.period_costs) {
        return Ok(StatusCode::NO_CONTENT);
    }
    if current != input.previous_period_costs {
        return Err(ApiError::Conflict(json!({ "period_costs": current })));
    }
    db::close(
        &mut tx,
        user.id,
        id,
        db::Closure {
            target: DbJson(json!(input.target)),
            basis: DbJson(json!(input.basis)),
            period_costs: input.period_costs,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

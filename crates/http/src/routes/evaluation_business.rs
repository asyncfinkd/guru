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
use utoipa::{IntoParams, ToSchema};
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

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BusinessRevision {
    pub target: BusinessTarget,
    pub version: i64,
    pub lead: BusinessLead,
    pub confirmed_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BusinessEconomics {
    pub source: Option<super::unit_economics::OrderEconomicSource>,
    pub approved_plan: Option<Uuid>,
    pub approved_source: Option<super::unit_economics::OrderEconomicSource>,
    pub conversion: evaluation_business::ConfirmedConversion,
    pub allowed_cpl: Option<Decimal>,
    pub goal_cpl_difference: Option<Decimal>,
    pub allowed_cpc: Option<Decimal>,
    pub cpa_difference: Option<Decimal>,
    pub cpl_difference: Option<Decimal>,
    pub over_limit: bool,
    pub remaining_approved_budget: Option<Decimal>,
    pub budget_risk: bool,
    pub learning: Option<LearningDiagnostic>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LearningDiagnostic {
    pub strategy: String,
    pub checked_at: DateTime<Utc>,
    pub goal_id: Option<String>,
    pub conversions: Option<Decimal>,
    pub ten_conversion_cost: Option<Decimal>,
    pub weekly_budget: Option<Decimal>,
    pub goal_tracking_check: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BusinessPeriod {
    pub context: BusinessContext,
    pub spend: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clicks: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub economics: Option<BusinessEconomics>,
    pub accepts_new: bool,
    pub metrics: BusinessMetrics,
    pub scope_sales: Option<evaluation_business::ProductSalesMetrics>,
    pub sold_products: BTreeMap<Uuid, evaluation_business::ProductSalesMetrics>,
    pub records: Vec<BusinessRevision>,
    pub profit_basis: Option<String>,
    pub net_profit: Option<Decimal>,
    pub period_costs: Option<Decimal>,
}

/// Presentation-only report variants. The canonical cohort returned to forecast consumers is unchanged.
#[derive(Debug, Serialize, ToSchema)]
pub struct BusinessPeriodView {
    #[serde(flatten)]
    pub period: BusinessPeriod,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_only_variant: Option<bool>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct BusinessScopeQuery {
    pub product_id: Option<Uuid>,
    /// Include exact historical/file/API report identities for the Gate 4 selection UI.
    pub variants: Option<bool>,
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
        clicks: None,
        economics: None,
        accepts_new,
        records: Vec::new(),
        metrics: BusinessMetrics::default(),
        scope_sales: None,
        sold_products: BTreeMap::new(),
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

/// The latest confirmed revision of each ledger record, independent of report identity.
pub(super) async fn latest_records(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
) -> ApiResult<Vec<(BusinessContext, BusinessRevision)>> {
    db::latest(&state.pool, user.id, project)
        .await?
        .into_iter()
        .map(stored)
        .collect()
}

/// Profit is read only from a closure that still matches the exact canonical
/// cohort, current ledger revisions and advertising spend used by Gate 4.
pub(super) async fn passport_closed_periods(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    records: &[(BusinessContext, BusinessRevision)],
) -> ApiResult<Vec<BusinessPeriod>> {
    let closures = db::closures(&state.pool, user.id, project).await?;
    if closures.is_empty() || records.is_empty() {
        return Ok(Vec::new());
    }
    let mut result = Vec::new();
    for (context, spend, _) in available(state, user, project, None).await? {
        let target = json!(context.target);
        if !closures.iter().any(|closure| closure.target.0 == target) {
            continue;
        }
        let mut period = period(context, spend, true);
        period.records = records
            .iter()
            .filter(|(context, _)| period.context.same_scope(context))
            .map(|(_, record)| record.clone())
            .collect();
        recalculate(&mut period);
        if let Some(closure) = current_closure(&period, &closures) {
            period.net_profit = period_profit(&period, closure.period_costs);
            if period.net_profit.is_some() {
                result.push(period);
            }
        }
    }
    Ok(result)
}

type AvailablePeriod = (BusinessContext, Option<Decimal>, Option<Decimal>);

async fn available(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
) -> ApiResult<Vec<AvailablePeriod>> {
    let data = guru_db::evaluation::load(&state.pool, user.id, project).await?;
    available_from_data(state, user, project, product, &data).await
}

async fn available_from_data(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    data: &guru_db::evaluation::EvaluationData,
) -> ApiResult<Vec<AvailablePeriod>> {
    available_from_data_mode(state, user, project, product, data, false).await
}

async fn available_from_data_mode(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    data: &guru_db::evaluation::EvaluationData,
    variants: bool,
) -> ApiResult<Vec<AvailablePeriod>> {
    let pages: BTreeMap<_, _> = landings::pages(state, user, project)
        .await?
        .into_iter()
        .filter(|page| product.is_none() || page.product_id == product)
        .map(|page| (page.key.clone(), page))
        .collect();
    let mut contexts: Vec<AvailablePeriod> = Vec::new();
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
            let sources = if variants {
                Sources::all_report_variants(data, campaign.id, key)
            } else {
                Sources::for_report(data, campaign.id, key, None)
            };
            let Ok(sources) = sources else {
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
                if !contexts.iter().any(|(other, _, _)| {
                    if variants {
                        context.target == other.target
                    } else {
                        context.same_scope(other)
                    }
                }) {
                    let spend = result.spend.filter(|spend| {
                        result.complete_scope
                            && !result.incomplete.contains(&Metric::Spend)
                            && *spend >= Decimal::ZERO
                    });
                    let clicks = result.clicks.filter(|clicks| {
                        result.complete_scope
                            && !result.incomplete.contains(&Metric::Clicks)
                            && *clicks >= Decimal::ZERO
                    });
                    contexts.push((context, spend, clicks));
                }
            }
        }
    }
    contexts.sort_by_key(|(context, _, _)| std::cmp::Reverse(context.period_end));
    Ok(contexts)
}

#[utoipa::path(get, path = "/api/projects/{id}/evaluation/business", tag = "evaluation",
    params(("id" = Uuid, Path), BusinessScopeQuery),
    responses((status = 200, body = Vec<BusinessPeriodView>), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_business(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(query): Query<BusinessScopeQuery>,
) -> ApiResult<Json<Vec<BusinessPeriodView>>> {
    require_project(&state, &user, id).await?;
    if query.variants.unwrap_or(false) {
        return Ok(Json(
            period_views(&state, &user, id, query.product_id).await?,
        ));
    }
    Ok(Json(
        periods_for_scope(&state, &user, id, query.product_id)
            .await?
            .into_iter()
            .map(|period| BusinessPeriodView {
                period,
                report_source: None,
                report_status: None,
                read_only_variant: None,
            })
            .collect(),
    ))
}

pub(super) async fn periods_for_scope(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    product_id: Option<Uuid>,
) -> ApiResult<Vec<BusinessPeriod>> {
    let data = guru_db::evaluation::load(&state.pool, user.id, id).await?;
    periods_from_data(state, user, id, product_id, &data).await
}

async fn periods_from_data(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    product_id: Option<Uuid>,
    data: &guru_db::evaluation::EvaluationData,
) -> ApiResult<Vec<BusinessPeriod>> {
    let mut periods: Vec<_> = available_from_data(state, user, id, None, data)
        .await?
        .into_iter()
        .map(|(context, spend, clicks)| {
            let mut row = period(context, spend, true);
            row.clicks = clicks;
            row
        })
        .collect();
    for (context, revision) in latest_records(state, user, id).await? {
        if let Some(period) = periods.iter_mut().find(|p| p.context.same_scope(&context)) {
            period.records.push(revision);
        } else {
            let mut historical = period(context, None, false);
            historical.records.push(revision);
            periods.push(historical);
        }
    }
    periods.retain(|period| {
        period.context.visible(product_id)
            || product_id.is_some_and(|id| {
                period.records.iter().any(|row| {
                    row.lead
                        .orders
                        .iter()
                        .any(|order| order.items.iter().any(|item| item.product_id == id))
                })
            })
    });
    let closures = db::closures(&state.pool, user.id, id).await?;
    let mut economics = BTreeMap::new();
    let account = guru_db::oauth_accounts::get(&state.pool, user.id, id, "direct").await?;
    let snapshot = account
        .as_ref()
        .and_then(|account| account.direct_campaign_status.as_ref())
        .and_then(|saved| {
            serde_json::from_value::<super::yandex::DirectCampaignSnapshot>(saved.0.clone()).ok()
        });
    let mut versions = Vec::new();
    for (placement, tool) in [
        (
            guru_db::product_paid_plan::Placement::Search,
            Tool::YandexSearch,
        ),
        (
            guru_db::product_paid_plan::Placement::Rsya,
            Tool::YandexRsya,
        ),
    ] {
        let links =
            guru_db::evaluation_plans::approved_links(&state.pool, id, placement.key()).await?;
        let rows =
            guru_db::product_paid_plan::comparison_versions(&state.pool, id, placement, product_id)
                .await?;
        for row in rows {
            if row.product_id.is_some()
                && let Some(version) = super::evaluation_approved::decode(row, tool)
            {
                let campaigns = links
                    .iter()
                    .filter(|link| link.approved_version_id == version.id)
                    .map(|link| link.campaign_id)
                    .collect();
                versions.push((version, campaigns));
            }
        }
    }
    for period in &mut periods {
        recalculate(period);
        fill_product_sales(period, product_id);
        if period.accepts_new && period.context.visible(product_id) {
            let source = if let Some(product) = period.context.product_id {
                match economics.entry(product) {
                    std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                    std::collections::btree_map::Entry::Vacant(entry) => entry.insert(
                        super::unit_economics::economic_source(state, user, id, product).await?,
                    ),
                }
                .clone()
            } else {
                None
            };
            period.economics = Some(period_economics(
                period,
                source,
                &versions,
                learning_diagnostic(period, data, account.as_ref(), snapshot.as_ref()),
            ));
        }
        if let Some(closure) = current_closure(period, &closures) {
            period.period_costs = Some(closure.period_costs);
            period.net_profit = period_profit(period, closure.period_costs);
        }
    }
    Ok(periods)
}

fn fill_product_sales(period: &mut BusinessPeriod, product_id: Option<Uuid>) {
    let product_ids: std::collections::BTreeSet<_> = period
        .records
        .iter()
        .flat_map(|row| &row.lead.orders)
        .flat_map(|order| &order.items)
        .map(|item| item.product_id)
        .collect();
    let sales = |product| {
        evaluation_business::product_sales(
            period.records.iter().map(|row| &row.lead),
            product,
            period
                .spend
                .filter(|_| period.context.product_id == Some(product)),
        )
    };
    period.scope_sales = product_id.map(sales);
    period.sold_products = product_ids.into_iter().map(|id| (id, sales(id))).collect();
}

async fn period_views(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
) -> ApiResult<Vec<BusinessPeriodView>> {
    let mut data = guru_db::evaluation::load(&state.pool, user.id, project).await?;
    let canonical = periods_from_data(state, user, project, product, &data).await?;
    // Normal evaluation loading intentionally excludes superseded rows. Add only
    // the historical Direct report rows for this presentation-only projection,
    // after the canonical cohort has been calculated.
    let historical: Vec<_> = data
        .imports
        .iter()
        .filter(|row| {
            row.status == "superseded"
                && matches!(row.tool.as_deref(), Some("yandex_search" | "yandex_rsya"))
                && matches!(
                    row.report_type.as_deref(),
                    Some("perf" | "search_placement")
                )
        })
        .map(|row| row.id)
        .collect();
    if !historical.is_empty() {
        data.records.extend(
            guru_db::evaluation_plans::import_records(&state.pool, user.id, project, &historical)
                .await?,
        );
    }
    let contexts = available_from_data_mode(state, user, project, None, &data, true).await?;
    let closures = db::closures(&state.pool, user.id, project).await?;
    let mut variants = Vec::new();
    for (context, spend, clicks) in contexts {
        if canonical
            .iter()
            .any(|period| period.accepts_new && period.context.target == context.target)
        {
            continue;
        }
        let records = canonical
            .iter()
            .filter(|period| period.context.same_scope(&context))
            .flat_map(|period| &period.records)
            .filter(|record| record.target == context.target)
            .cloned()
            .collect::<Vec<_>>();
        if !context.visible(product)
            && !product.is_some_and(|id| {
                records.iter().any(|record| {
                    record
                        .lead
                        .orders
                        .iter()
                        .any(|order| order.items.iter().any(|item| item.product_id == id))
                })
            })
        {
            continue;
        }
        let mut variant = period(context, spend, false);
        variant.clicks = clicks;
        variant.records = records;
        recalculate(&mut variant);
        fill_product_sales(&mut variant, product);
        if let Some(closure) = current_closure(&variant, &closures) {
            variant.period_costs = Some(closure.period_costs);
            variant.net_profit = period_profit(&variant, closure.period_costs);
        }
        variants.push(variant);
    }
    let view = |period: BusinessPeriod, variant: bool| {
        let import = data
            .imports
            .iter()
            .find(|row| row.id == period.context.target.report_id);
        BusinessPeriodView {
            period,
            report_source: import.map(|row| row.source.clone()),
            report_status: import.map(|row| row.status.clone()),
            read_only_variant: variant.then_some(true),
        }
    };
    let exact_history: std::collections::BTreeSet<_> = variants
        .iter()
        .map(|period| {
            (
                period.context.target.report_id,
                period.context.target.campaign_id,
                period.context.target.page_key.clone(),
            )
        })
        .collect();
    let mut views = canonical
        .into_iter()
        .filter(|period| {
            period.accepts_new
                || !exact_history.contains(&(
                    period.context.target.report_id,
                    period.context.target.campaign_id,
                    period.context.target.page_key.clone(),
                ))
        })
        .map(|period| view(period, false))
        .chain(variants.into_iter().map(|period| view(period, true)))
        .collect::<Vec<_>>();
    views.sort_by_key(|row| std::cmp::Reverse(row.period.context.period_end));
    Ok(views)
}

fn period_economics(
    period: &BusinessPeriod,
    source: Option<super::unit_economics::OrderEconomicSource>,
    versions: &[(super::evaluation_approved::Version, Vec<Uuid>)],
    learning: Option<LearningDiagnostic>,
) -> BusinessEconomics {
    use rust_decimal::prelude::FromPrimitive;
    let c = &period.context;
    let mut approved_plan = None;
    let mut approved_source = None;
    let mut remaining_approved_budget = None;
    let mut budget_risk = false;
    let matching: Vec<_> = versions
        .iter()
        .filter(|(version, campaigns)| {
            version.product_id == c.product_id
                && version.plan.tool == Some(c.target.placement)
                && version.landing == c.page_url
                && version.plan.currency == c.currency
                && version.plan.time_zone == c.time_zone
                && version.vat == c.vat
                && version.coverage == c.coverage
                && version.attribution == c.attribution
                && version.plan.period_start <= c.period_start
                && version.plan.period_end >= c.period_end
                && campaigns.as_slice() == [c.target.campaign_id]
        })
        .map(|(version, _)| version)
        .collect();
    if let [version] = matching.as_slice() {
        approved_plan = Some(version.id);
        approved_source = version.order_economics.clone();
        if c.period_start == version.plan.period_start
            && let Some((budget, spend)) =
                version.plan.metrics.get(&Metric::Spend).zip(period.spend)
        {
            budget_risk = spend >= *budget;
            if c.period_end < version.plan.period_end {
                remaining_approved_budget = Some((*budget - spend).max(Decimal::ZERO));
            }
        }
    }
    let mut conversion = evaluation_business::confirmed_conversion_for_product(
        period.records.iter().map(|row| &row.lead),
        c.product_id,
    );
    if c.period_end >= super::forecasting::today() {
        conversion.ratio = None;
    }
    let cpa = source
        .as_ref()
        .and_then(|source| source.limits.allowed_cpa)
        .and_then(Decimal::from_f64)
        .filter(|_| c.currency == "RUB");
    let product_sales = c.product_id.map(|product| {
        evaluation_business::product_sales(
            period.records.iter().map(|row| &row.lead),
            product,
            period.spend,
        )
    });
    let paid_orders = match product_sales {
        Some(result) => result.exact_paid_orders(),
        None => period.metrics.paid_orders,
    };
    let comparison = evaluation_business::economic_comparison(
        cpa,
        conversion.ratio,
        period.spend,
        period.metrics.qualified_leads,
        paid_orders,
        period.clicks,
    );
    let goal_cpl_difference = source
        .as_ref()
        .filter(|source| source.goal_metric == Some(guru_domain::product_goal::Metric::Leads))
        .and_then(|source| source.goal_cost)
        .zip(comparison.allowed_cpl)
        .map(|(cost, limit)| cost - limit);
    BusinessEconomics {
        source,
        approved_plan,
        approved_source,
        conversion,
        allowed_cpl: comparison.allowed_cpl,
        goal_cpl_difference,
        allowed_cpc: comparison.allowed_cpc,
        cpa_difference: comparison.cpa_difference,
        cpl_difference: comparison.cpl_difference,
        over_limit: comparison.over_limit,
        remaining_approved_budget,
        budget_risk,
        learning,
    }
}

/// Compare only the actual selected placement's explicit bidding goal and last complete week.
fn learning_diagnostic(
    period: &BusinessPeriod,
    data: &guru_db::evaluation::EvaluationData,
    account: Option<&guru_db::oauth_accounts::Account>,
    snapshot: Option<&super::yandex::DirectCampaignSnapshot>,
) -> Option<LearningDiagnostic> {
    use chrono::Datelike;
    use guru_domain::direct_strategy::{DirectLimitPeriod, DirectLimitScope};
    let c = &period.context;
    let account = account?;
    if account.last_error.is_some()
        || !account.resource_campaigns.contains(&c.external_campaign_id)
        || !(account
            .resource_owner
            .as_ref()
            .is_some_and(|owner| owner.eq_ignore_ascii_case(&c.account_id))
            || account.resource_id.as_deref() == Some(c.account_id.as_str()))
    {
        return None;
    }
    let snapshot = snapshot?;
    let strategy = snapshot
        .campaigns
        .iter()
        .find(|row| row.id == c.external_campaign_id)
        .and_then(|row| match c.target.placement {
            Tool::YandexSearch => row.strategies.search.as_ref(),
            Tool::YandexRsya => row.strategies.network.as_ref(),
            _ => None,
        })?;
    let code = strategy.strategy.as_ref().filter(|code| {
        matches!(
            code.as_str(),
            "AVERAGE_CPA"
                | "AVERAGE_CPA_MULTIPLE_GOALS"
                | "AVERAGE_CRR"
                | "WB_MAXIMUM_CONVERSION_RATE"
                | "MAX_PROFIT"
                | "PAY_FOR_CONVERSION"
                | "PAY_FOR_CONVERSION_CRR"
                | "PAY_FOR_CONVERSION_MULTIPLE_GOALS"
                | "PAY_FOR_CONVERSION_MAX_PROFIT"
        )
    })?;
    let today = super::forecasting::today();
    let monday = today - chrono::Duration::days(i64::from(today.weekday().num_days_from_monday()));
    let last_start = monday - chrono::Duration::days(7);
    let last_end = monday - chrono::Duration::days(1);
    let weekly_budget = strategy
        .limit
        .as_ref()
        .filter(|limit| {
            limit.scope == DirectLimitScope::Placement
                && limit.period == DirectLimitPeriod::Week
                && !limit.adaptive
                && snapshot.currency.as_deref() == Some(c.currency.as_str())
        })
        .map(|limit| limit.amount);
    let mut conversions = None;
    if c.period_start == last_start
        && c.period_end == last_end
        && let Some(goal) = &strategy.goal_id
        && period.spend.is_some()
        && let Some(report) = data
            .imports
            .iter()
            .find(|report| report.id == c.target.report_id && report.source == "api")
    {
        let (_, evidence) = super::evaluation_import::stored_meta(&report.meta.0);
        let product = c.product_id.map(|id| id.to_string());
        let rows: Vec<_> = evidence
            .direct_goals
            .iter()
            .filter(|row| {
                row.selection.goal_id == *goal
                    && row.selection.registry_campaign == c.target.campaign_id.to_string()
                    && row.selection.product_id == product
                    && row.attribution == c.attribution
            })
            .collect();
        if let [row] = rows.as_slice() {
            conversions = row.conversions;
        }
    }
    let ten_conversion_cost = conversions
        .filter(|count| *count > Decimal::ONE)
        .zip(period.spend)
        .map(|(count, spend)| spend * Decimal::from(10) / count);
    Some(LearningDiagnostic {
        strategy: code.clone(),
        checked_at: snapshot.checked_at,
        goal_id: strategy.goal_id.clone(),
        conversions,
        ten_conversion_cost,
        weekly_budget,
        goal_tracking_check: conversions.is_none_or(|count| count < Decimal::from(10)),
    })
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
    if let Some(link) = &lead.customer_link {
        let segments = guru_db::segments::list(&state.pool, user.id, id).await?;
        let valid_job = if let Some(job) = link.jtbd_id {
            guru_db::jtbd::list_for_project(&state.pool, user.id, id)
                .await?
                .iter()
                .any(|row| row.id == job)
        } else {
            true
        };
        if link.first_contact_at > Utc::now()
            || !valid_job
            || !segments.iter().any(|segment| segment.id == link.segment_id)
        {
            return Err(ApiError::validation(
                "customer_link",
                "Проверьте сегмент и время первого контакта.",
            ));
        }
    }
    let candidates = available(&state, &user, id, query.product_id).await?;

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
            let matches_scope = candidates.iter().any(|(candidate, _, _)| {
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
            .iter()
            .find_map(|(context, _, _)| (context.target == input.target).then_some(context.clone()))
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
    if lead.customer_link.as_ref().is_some_and(|link| {
        context
            .time_zone
            .parse::<chrono_tz::Tz>()
            .map_or(true, |zone| {
                link.first_contact_at.with_timezone(&zone).date_naive() > lead.date
            })
    }) {
        return Err(ApiError::validation(
            "customer_link",
            "Проверьте время первого контакта в часовом поясе отчёта.",
        ));
    }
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
    let mut new_products = std::collections::BTreeSet::new();
    for order in &lead.orders {
        for item in &order.items {
            let already_saved = previous.is_some_and(|(_, row)| {
                row.lead.orders.iter().any(|before| {
                    before.id == order.id
                        && before
                            .items
                            .iter()
                            .any(|saved| saved.id == item.id && saved.product_id == item.product_id)
                })
            });
            if !already_saved {
                new_products.insert(item.product_id);
            }
        }
    }
    for product in new_products {
        if !guru_db::product_strategy::product_exists(&state.pool, user.id, id, product).await? {
            return Err(ApiError::validation(
                "lead",
                "Выберите товар из каталога проекта.",
            ));
        }
    }
    let mut preserved_closure = None;
    if previous.is_some_and(|(_, row)| lead.financially_equal(&row.lead))
        && let Some((current, spend, _)) = candidates
            .iter()
            .find(|(candidate, _, _)| candidate.same_scope(&context))
    {
        let mut current_period = period(current.clone(), *spend, true);
        for (saved_context, revision) in &revisions {
            if current.same_scope(saved_context) {
                current_period.records.push(BusinessRevision {
                    target: revision.target.clone(),
                    version: revision.version,
                    lead: revision.lead.clone(),
                    confirmed_at: revision.confirmed_at,
                });
            }
        }
        recalculate(&mut current_period);
        let closures = db::closures(&mut *tx, user.id, id).await?;
        if let Some(closure) = current_closure(&current_period, &closures) {
            preserved_closure = Some((current_period, closure.period_costs));
        }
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
    let (_, updated) = stored(updated)?;
    if let Some((mut period, costs)) = preserved_closure {
        if let Some(row) = period.records.iter_mut().find(|row| is_same(&row.lead)) {
            row.version = updated.version;
            row.confirmed_at = updated.confirmed_at;
            row.lead = updated.lead.clone();
        }
        recalculate(&mut period);
        if let Some(basis) = period.profit_basis {
            db::close(
                &mut tx,
                user.id,
                id,
                db::Closure {
                    target: DbJson(json!(period.context.target)),
                    basis: DbJson(json!(basis)),
                    period_costs: costs,
                },
            )
            .await?;
        }
    }
    tx.commit().await?;
    Ok(Json(updated))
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
    let (context, spend, _) = available(&state, &user, id, query.product_id)
        .await?
        .into_iter()
        .find(|(context, _, _)| context.target == input.target)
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

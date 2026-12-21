//! Read the same confirmed Gate 4 evidence for the Gate 6 report and its exports.

use std::collections::{BTreeMap, BTreeSet};

use guru_db::evaluation::EvaluationData;
use guru_domain::evaluation_import::Metric;
use guru_domain::evaluation_tools::{self, Tool};
use guru_domain::report_page_facts::{
    FactBasis, FactSample, ReportFactMetric, ReportFactPeriod, ReportFactScope, ReportFactSource,
    ReportPageFact, page_dynamics,
};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::AppState;
use crate::error::ApiResult;
use crate::extract::CurrentUser;

use super::evaluation_data::{self, EvalMetrikaLanding, EvalWebmasterLanding};
use super::evaluation_landings::{self as landings, EvalLandingPage, Sources};

type Metrics = BTreeMap<ReportFactMetric, Decimal>;

#[derive(Clone, Copy)]
pub(super) enum SampleWindow {
    Report,
    Exact(ReportFactPeriod),
    PaidProgress,
    CurrentForecast,
    PaidEvidence,
}

pub(super) async fn load(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    disabled: &BTreeSet<String>,
    data: &EvaluationData,
) -> ApiResult<Vec<ReportPageFact>> {
    Ok(page_dynamics(
        samples(
            state,
            user,
            project,
            product,
            data,
            disabled,
            SampleWindow::Report,
        )
        .await?,
    ))
}

pub(super) struct ScopedBusinessEconomics {
    pub sample: FactSample,
    pub economics: super::evaluation_business::BusinessEconomics,
}

pub(super) struct ScopedSamples {
    pub samples: Vec<FactSample>,
    pub economics: Vec<ScopedBusinessEconomics>,
}

pub(super) async fn samples(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    data: &EvaluationData,
    disabled: &BTreeSet<String>,
    window: SampleWindow,
) -> ApiResult<Vec<FactSample>> {
    Ok(
        samples_with_economics(state, user, project, product, data, disabled, window)
            .await?
            .samples,
    )
}

pub(super) async fn samples_with_economics(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    data: &EvaluationData,
    disabled: &BTreeSet<String>,
    window: SampleWindow,
) -> ApiResult<ScopedSamples> {
    if data.imports.is_empty() {
        return Ok(ScopedSamples {
            samples: Vec::new(),
            economics: Vec::new(),
        });
    }
    let pages = landings::pages(state, user, project)
        .await?
        .into_iter()
        .filter(|page| page.product_id == product)
        .map(|page| (page.key.clone(), page))
        .collect();
    let exact_period = match window {
        SampleWindow::Exact(period) => Some(period),
        SampleWindow::Report
        | SampleWindow::PaidProgress
        | SampleWindow::PaidEvidence
        | SampleWindow::CurrentForecast => None,
    };
    let paid_progress = matches!(
        window,
        SampleWindow::PaidProgress | SampleWindow::CurrentForecast
    );
    let paid_only = paid_progress || matches!(window, SampleWindow::PaidEvidence);
    let (direct, metrika, webmaster, business) = tokio::try_join!(
        direct_samples(state, project, data, &pages, disabled, paid_progress),
        async {
            if paid_only || !evaluation_tools::visible(Tool::YandexMetrika, disabled) {
                return Ok(Vec::new());
            }
            evaluation_data::metrika_landings(state, user, project, product, data, true).await
        },
        async {
            if paid_only || !evaluation_tools::visible(Tool::YandexOrganic, disabled) {
                return Ok(Vec::new());
            }
            evaluation_data::webmaster_landings(
                state,
                user,
                project,
                product,
                data,
                exact_period.is_none(),
                exact_period,
            )
            .await
        },
        business_samples(state, user, project, product, &pages, disabled, window),
    )?;
    let mut economics = Vec::new();
    let business = business.into_iter().map(|(sample, diagnostic)| {
        if matches!(window, SampleWindow::CurrentForecast)
            && let Some(diagnostic) = diagnostic
        {
            economics.push(ScopedBusinessEconomics {
                sample: sample.clone(),
                economics: diagnostic,
            });
        }
        sample
    });
    let samples = direct
        .into_iter()
        .chain(
            metrika
                .into_iter()
                .flat_map(|page| metrika_samples(page, product)),
        )
        .chain(
            webmaster
                .into_iter()
                .flat_map(|page| webmaster_samples(page, product)),
        )
        .chain(business)
        .filter(|sample| exact_period.is_none_or(|period| period == sample.period))
        .collect();
    Ok(ScopedSamples { samples, economics })
}

fn metrics(values: impl IntoIterator<Item = (ReportFactMetric, Option<Decimal>)>) -> Metrics {
    values
        .into_iter()
        .filter_map(|(metric, value)| value.map(|value| (metric, value)))
        .collect()
}

fn direct_basis(
    time_zone: &str,
    currency: &str,
    vat: &str,
    coverage: &str,
    attribution: &str,
    conversion: &str,
) -> Option<FactBasis> {
    [time_zone, currency, vat, coverage, attribution]
        .iter()
        .all(|value| !value.trim().is_empty())
        .then(|| FactBasis {
            time_zone: time_zone.to_owned(),
            currency: currency.to_owned(),
            vat: vat.to_owned(),
            coverage: coverage.to_owned(),
            attribution: attribution.to_owned(),
            conversion: conversion.to_owned(),
        })
}

async fn direct_samples(
    state: &AppState,
    project: Uuid,
    data: &EvaluationData,
    pages: &BTreeMap<String, EvalLandingPage>,
    disabled: &BTreeSet<String>,
    paid_progress: bool,
) -> ApiResult<Vec<FactSample>> {
    let mut samples = Vec::new();
    for (key, tool) in [
        ("yandex_search", Tool::YandexSearch),
        ("yandex_rsya", Tool::YandexRsya),
    ] {
        if !evaluation_tools::visible(tool, disabled) {
            continue;
        }
        let history =
            guru_db::evaluation_landings::placement_history(&state.pool, project, key).await?;
        for campaign in &data.campaigns {
            let Some(links) = history.get(&campaign.id) else {
                continue;
            };
            let Ok(source) = Sources::for_report(data, campaign.id, key, None) else {
                continue;
            };
            let reports: BTreeMap<_, _> = source.reports.iter().map(|r| (r.import.id, r)).collect();
            for result in landings::results_by_report(&source.reports, links) {
                let key = result.product_id.map_or_else(
                    || result.page_key.clone().unwrap_or_default(),
                    |id| format!("product:{id}"),
                );
                let Some(page) = pages.get(&key).filter(|page| {
                    page.url == result.page_url && page.product_id == result.product_id
                }) else {
                    continue;
                };
                let Some(report) = reports.get(&result.report_id).filter(|report| {
                    matches!(report.import.status.as_str(), "imported" | "updated")
                }) else {
                    continue;
                };
                let (_, evidence) = super::evaluation_import::stored_meta(&report.import.meta.0);
                if !result.complete_scope
                    || (!paid_progress
                        && evidence
                            .direct_requested_end
                            .is_some_and(|end| end != result.period_end))
                {
                    continue;
                }
                let meta = &report.meta;
                let measured = |metric, value| {
                    (!result.incomplete.contains(&metric))
                        .then_some(value)
                        .flatten()
                };
                let metrics = metrics([
                    (
                        ReportFactMetric::AdImpressions,
                        measured(Metric::Impressions, result.impressions),
                    ),
                    (
                        ReportFactMetric::PaidClicks,
                        measured(Metric::Clicks, result.clicks),
                    ),
                    (
                        ReportFactMetric::AdSpend,
                        measured(Metric::Spend, result.spend).filter(|_| !meta.currency.is_empty()),
                    ),
                    (
                        ReportFactMetric::DirectConversions,
                        measured(Metric::Conversions, result.conversions),
                    ),
                ]);
                samples.push(FactSample {
                    scope: ReportFactScope {
                        product_id: page.product_id,
                        page_key: page.key.clone(),
                        page_name: page.name.clone(),
                        page_url: page.url.clone(),
                        source: ReportFactSource::Direct,
                        tool,
                        source_id: campaign.id.to_string(),
                        account: Some(campaign.account_id.clone()),
                        campaign_id: Some(campaign.external_id.clone()),
                    },
                    report_id: Some(result.report_id),
                    period: ReportFactPeriod {
                        start: result.period_start,
                        end: result.period_end,
                    },
                    complete_through: result.period_end,
                    checked_at: report.import.created_at,
                    source_detail: result.source,
                    currency: meta.currency.clone(),
                    basis: direct_basis(
                        &meta.time_zone,
                        &meta.currency,
                        &meta.vat,
                        &meta.coverage,
                        &meta.attribution,
                        &meta.conversion_definition,
                    ),
                    metrics,
                });
            }
        }
    }
    Ok(samples)
}

fn metrika_samples(page: EvalMetrikaLanding, product: Option<Uuid>) -> Vec<FactSample> {
    page.fact_history
        .into_iter()
        .map(|fact| FactSample {
            scope: ReportFactScope {
                product_id: product,
                page_key: page.key.clone(),
                page_name: page.name.clone(),
                page_url: page.url.clone(),
                source: ReportFactSource::Metrika,
                tool: Tool::YandexMetrika,
                source_id: fact.counter_id.clone(),
                account: None,
                campaign_id: None,
            },
            report_id: None,
            period: ReportFactPeriod {
                start: fact.start,
                end: fact.end,
            },
            complete_through: fact.complete_through,
            checked_at: fact.checked_at,
            source_detail: fact.counter_id,
            currency: String::new(),
            basis: Some(FactBasis {
                conversion: fact.goal_id.unwrap_or_default(),
                ..FactBasis::default()
            }),
            metrics: metrics([
                (
                    ReportFactMetric::EntryVisits,
                    Some(Decimal::from(fact.visits)),
                ),
                (
                    ReportFactMetric::EntryVisitors,
                    Some(Decimal::from(fact.visitors)),
                ),
                (
                    ReportFactMetric::TargetVisits,
                    fact.target_visits.map(Decimal::from),
                ),
            ]),
        })
        .collect()
}

fn webmaster_samples(page: EvalWebmasterLanding, product: Option<Uuid>) -> Vec<FactSample> {
    use guru_domain::webmaster_landing::WebmasterLandingTotals;

    let sample = |start, end, checked_at, totals: WebmasterLandingTotals| FactSample {
        scope: ReportFactScope {
            product_id: product,
            page_key: page.key.clone(),
            page_name: page.name.clone(),
            page_url: page.url.clone(),
            source: ReportFactSource::Webmaster,
            tool: Tool::YandexOrganic,
            source_id: page.host_id.clone(),
            account: None,
            campaign_id: None,
        },
        report_id: None,
        period: ReportFactPeriod { start, end },
        complete_through: end,
        checked_at,
        source_detail: page.host_id.clone(),
        currency: String::new(),
        basis: Some(FactBasis {
            coverage: format!("{} · {} · {}", page.location, page.device, page.region),
            ..FactBasis::default()
        }),
        metrics: BTreeMap::from([
            (
                ReportFactMetric::OrganicImpressions,
                Decimal::from(totals.impressions),
            ),
            (
                ReportFactMetric::OrganicClicks,
                Decimal::from(totals.clicks),
            ),
        ]),
    };
    let mut samples = Vec::new();
    if page.days.len() as i64 == page.expected_days
        && let Some((totals, checked_at)) = page.totals.zip(page.checked_at)
    {
        samples.push(sample(page.start, page.end, checked_at, totals));
    }
    samples.extend(
        page.history
            .into_iter()
            .map(|report| sample(report.start, report.end, report.checked_at, report.totals)),
    );
    samples
}

async fn business_samples(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    pages: &BTreeMap<String, EvalLandingPage>,
    disabled: &BTreeSet<String>,
    window: SampleWindow,
) -> ApiResult<
    Vec<(
        FactSample,
        Option<super::evaluation_business::BusinessEconomics>,
    )>,
> {
    let periods =
        super::evaluation_business::periods_for_scope(state, user, project, product).await?;
    Ok(periods
        .into_iter()
        .filter_map(|period| {
            let finance = matches!(window, SampleWindow::CurrentForecast)
                .then(|| business_finance(&period, product));
            let c = period.context;
            if !period.accepts_new || !evaluation_tools::visible(c.target.placement, disabled) {
                return None;
            }
            let page = pages
                .get(&c.target.page_key)
                .filter(|page| page.url == c.page_url)?;
            let checked_at = period.records.iter().map(|row| row.confirmed_at).max()?;
            let basis = direct_basis(
                &c.time_zone,
                &c.currency,
                &c.vat,
                &c.coverage,
                &c.attribution,
                "qualified",
            );
            let sample = FactSample {
                scope: ReportFactScope {
                    product_id: page.product_id,
                    page_key: page.key.clone(),
                    page_name: page.name.clone(),
                    page_url: page.url.clone(),
                    source: ReportFactSource::Business,
                    tool: c.target.placement,
                    source_id: c.target.campaign_id.to_string(),
                    account: Some(c.account_id),
                    campaign_id: Some(c.external_campaign_id),
                },
                report_id: Some(c.target.report_id),
                period: ReportFactPeriod {
                    start: c.period_start,
                    end: c.period_end,
                },
                complete_through: c.period_end,
                checked_at,
                source_detail: c.campaign,
                currency: c.currency.clone(),
                basis,
                metrics: metrics([
                    (
                        ReportFactMetric::QualifiedLeads,
                        period.metrics.qualified_leads.map(Decimal::from),
                    ),
                    (
                        ReportFactMetric::BusinessPaidOrders,
                        finance.and_then(|v| v.orders),
                    ),
                    (
                        ReportFactMetric::BusinessRevenue,
                        finance.and_then(|v| v.revenue),
                    ),
                    (
                        ReportFactMetric::BusinessProfit,
                        finance.and_then(|v| v.profit),
                    ),
                    (ReportFactMetric::BusinessRoi, finance.and_then(|v| v.roi)),
                    (
                        ReportFactMetric::PaidOrders,
                        if product.is_some() {
                            // A canceled-only cohort now has a known current sale
                            // count, but its historical cancellation date is absent.
                            period.metrics.paid_orders.and_then(|_| {
                                period
                                    .scope_sales
                                    .as_ref()
                                    .and_then(|sales| sales.exact_paid_orders())
                            })
                        } else {
                            period.metrics.paid_orders
                        }
                        .map(Decimal::from),
                    ),
                ]),
            };
            Some((sample, period.economics))
        })
        .collect())
}

#[derive(Clone, Copy, Default)]
struct BusinessFinance {
    orders: Option<Decimal>,
    revenue: Option<Decimal>,
    profit: Option<Decimal>,
    roi: Option<Decimal>,
}

/// Reuse #138's outcome calculations at the last completed reporting day. Later
/// payments/refunds remain in the acquisition cohort's ledger, but are not an
/// already observed monetary result of this earlier forecast window.
fn business_finance(
    period: &super::evaluation_business::BusinessPeriod,
    product: Option<Uuid>,
) -> BusinessFinance {
    use guru_domain::evaluation_business::{
        self, BusinessLead, BusinessRecordKind, OrderStatus, Qualification,
    };
    if period.context.currency != "RUB" {
        return BusinessFinance::default();
    }
    let confirmed = |lead: &&BusinessLead| {
        lead.qualification == Qualification::Qualified
            || lead.record_kind == BusinessRecordKind::DirectOrder
    };
    let cutoff = period.context.period_end;
    let original: Vec<_> = period.records.iter().map(|record| &record.lead).collect();
    let later_events = original
        .iter()
        .copied()
        .filter(confirmed)
        .flat_map(|lead| &lead.orders)
        .any(|order| {
            order.date > cutoff
                || order.payments.iter().any(|payment| {
                    payment.date > cutoff
                        || payment.refunds.iter().any(|refund| refund.date > cutoff)
                })
        });
    let trimmed = later_events.then(|| {
        original
            .iter()
            .map(|lead| {
                let mut lead = (*lead).clone();
                lead.orders.retain(|order| order.date <= cutoff);
                for order in &mut lead.orders {
                    order.payments.retain(|payment| payment.date <= cutoff);
                    for payment in &mut order.payments {
                        payment.refunds.retain(|refund| refund.date <= cutoff);
                    }
                }
                lead
            })
            .collect::<Vec<_>>()
    });
    let leads: Vec<&BusinessLead> = trimmed
        .as_ref()
        .map_or_else(|| original.clone(), |rows| rows.iter().collect());
    let orders = || {
        leads
            .iter()
            .copied()
            .filter(confirmed)
            .flat_map(|lead| &lead.orders)
    };
    // Cancellation has no effective date. Dated retained receipts are a company
    // fact, but the prior paid-order/sold-product classification is unproved.
    let ambiguous_cancellation = orders().any(|order| {
        order.status == OrderStatus::Cancelled
            && order.net_received() > Decimal::ZERO
            && product.is_none_or(|product| {
                !order.items_complete || order.items.iter().any(|item| item.product_id == product)
            })
    });
    let (count, revenue) = if let Some(product_id) = product {
        if ambiguous_cancellation {
            (None, None)
        } else {
            let sales =
                evaluation_business::product_sales(leads.iter().copied(), product_id, period.spend);
            let proved_zero = sales.unknown_composition_orders == 0
                && sales.unallocated_paid_orders == 0
                && orders().any(|order| {
                    order.items_complete
                        && order.items.iter().any(|item| item.product_id == product_id)
                        && !order.payments.is_empty()
                        && order.net_received().is_zero()
                });
            let zero = proved_zero.then_some(0);
            (
                sales.exact_paid_orders().or(zero),
                sales.received.or(zero.map(Decimal::from)),
            )
        }
    } else {
        let metrics = evaluation_business::metrics(leads.iter().copied(), period.spend);
        let proved_zero = metrics.payments.is_some() && metrics.received == Some(Decimal::ZERO);
        (
            metrics
                .paid_orders
                .or(proved_zero.then_some(0))
                .filter(|_| !ambiguous_cancellation),
            metrics.received,
        )
    };
    // Order costs and period closure are not dated individual events. Do not
    // reconstruct earlier profit from a closure that includes later activity.
    let profit = period.net_profit.filter(|_| {
        !later_events
            && product.is_none_or(|product| {
                !ambiguous_cancellation
                    && period.context.product_id == Some(product)
                    && orders().all(|order| {
                        order.items_complete
                            && order.items.iter().all(|item| item.product_id == product)
                    })
            })
    });
    let roi = profit
        .zip(period.spend.filter(|spend| *spend > Decimal::ZERO))
        .and_then(|(profit, spend)| profit.checked_div(spend)?.checked_mul(Decimal::ONE_HUNDRED));
    BusinessFinance {
        orders: count.map(Decimal::from),
        revenue,
        profit,
        roi,
    }
}

#[cfg(test)]
mod financial_tests {
    use super::*;
    use crate::routes::evaluation_business::{BusinessContext, BusinessPeriod, BusinessRevision};
    use chrono::DateTime;
    use guru_domain::evaluation_business;
    use serde_json::json;

    #[test]
    fn financial_facts_use_actual_event_cutoff_and_confirmed_sold_product() {
        let product = Uuid::from_u128(1);
        let other = Uuid::from_u128(2);
        let campaign = Uuid::from_u128(3);
        let report = Uuid::from_u128(4);
        let day = |day| chrono::NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let context: BusinessContext = serde_json::from_value(json!({
            "target":{"campaign_id":campaign,"placement":"yandex_search","report_id":report,"page_key":"product:goat"},
            "campaign":"Goat","external_campaign_id":"45","account_id":"shop","product_id":product,
            "page_url":"https://shop.example/koza","period_start":day(1),"period_end":day(7),
            "currency":"RUB","time_zone":"Europe/Moscow","attribution":"last","vat":"без НДС","coverage":"search"
        })).unwrap();
        let lead = serde_json::from_value(json!({
            "source":"workshop","lead_id":"L1","date":day(2),"qualification":"qualified",
            "orders":[{"id":"O1","date":day(2),"status":"confirmed","costs":{},
                "items_complete":true,"items":[{"id":"I1","product_id":product,"quantity":"1","amount":"2000"}],
                "payments":[{"id":"P1","date":day(3),"amount":"2000","refunds":[{"id":"R1","date":day(12),"amount":"300"}]}]
            }]
        })).unwrap();
        let spend = Some(Decimal::from(1000));
        let metrics = evaluation_business::metrics(std::iter::once(&lead), spend);
        let scope_sales =
            evaluation_business::product_sales(std::iter::once(&lead), product, spend);
        let mut period = BusinessPeriod {
            records: vec![BusinessRevision {
                target: context.target.clone(),
                version: 1,
                lead,
                confirmed_at: DateTime::from_timestamp(0, 0).unwrap(),
            }],
            context,
            spend,
            clicks: None,
            economics: None,
            accepts_new: true,
            metrics,
            scope_sales: Some(scope_sales),
            sold_products: BTreeMap::new(),
            profit_basis: Some("closed".into()),
            net_profit: Some(500.into()),
            period_costs: Some(0.into()),
        };
        let as_of = business_finance(&period, Some(product));
        assert_eq!(as_of.orders, Some(1.into()));
        assert_eq!(as_of.revenue, Some(2000.into()));
        assert_eq!(as_of.profit, None);
        assert_eq!(business_finance(&period, None).revenue, Some(2000.into()));
        period.context.period_end = day(14);
        let complete = business_finance(&period, Some(product));
        assert_eq!(complete.revenue, Some(1700.into()));
        assert_eq!(complete.profit, Some(500.into()));
        assert_eq!(complete.roi, Some(50.into()));
        period.scope_sales = Some(evaluation_business::product_sales(
            period.records.iter().map(|record| &record.lead),
            other,
            None,
        ));
        let unrelated = business_finance(&period, Some(other));
        assert_eq!(unrelated.revenue, Some(Decimal::ZERO));
        assert_eq!(unrelated.profit, None);
        period.net_profit = None;
        period.records[0].lead.orders[0].status = evaluation_business::OrderStatus::Cancelled;
        let cancelled = business_finance(&period, Some(product));
        assert_eq!(cancelled.orders, None);
        assert_eq!(cancelled.revenue, None);
        let company = business_finance(&period, None);
        assert_eq!(company.orders, None);
        assert_eq!(company.revenue, Some(1700.into()));
        period.records[0].lead.orders[0].payments[0].refunds[0].amount = 2000.into();
        let zero = business_finance(&period, Some(product));
        assert_eq!(zero.orders, Some(Decimal::ZERO));
        assert_eq!(zero.revenue, Some(Decimal::ZERO));
        assert_eq!(business_finance(&period, None).revenue, Some(Decimal::ZERO));
        assert_eq!(business_finance(&period, None).orders, Some(Decimal::ZERO));
    }
}

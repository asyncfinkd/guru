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
        business_samples(state, user, project, product, &pages, disabled),
    )?;
    let mut economics = Vec::new();
    let business = business.into_iter().map(|(mut sample, diagnostic)| {
        let current_product =
            discard_unattributed_product_sales(window, product, &mut sample.metrics);
        if matches!(window, SampleWindow::CurrentForecast)
            && !current_product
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
                currency: String::new(),
                basis,
                metrics: metrics([
                    (
                        ReportFactMetric::QualifiedLeads,
                        period.metrics.qualified_leads.map(Decimal::from),
                    ),
                    (
                        ReportFactMetric::PaidOrders,
                        period.metrics.paid_orders.map(Decimal::from),
                    ),
                ]),
            };
            Some((sample, period.economics))
        })
        .collect())
}

/// Legacy product identifiers describe acquisition, not the sold item.
/// Preserve existing reports and qualified leads; a current product sales forecast
/// needs confirmed order positions before it can consume paid-order evidence.
fn discard_unattributed_product_sales(
    window: SampleWindow,
    product: Option<Uuid>,
    metrics: &mut Metrics,
) -> bool {
    let current_product = matches!(window, SampleWindow::CurrentForecast) && product.is_some();
    if current_product {
        metrics.remove(&ReportFactMetric::PaidOrders);
    }
    current_product
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_product_sales_require_sold_item_evidence() {
        let original = BTreeMap::from([
            (ReportFactMetric::PaidOrders, Decimal::from(2)),
            (ReportFactMetric::QualifiedLeads, Decimal::from(5)),
        ]);
        let product = Some(Uuid::new_v4());
        let mut current = original.clone();
        assert!(discard_unattributed_product_sales(
            SampleWindow::CurrentForecast,
            product,
            &mut current,
        ));
        assert_eq!(current.get(&ReportFactMetric::PaidOrders), None);
        assert_eq!(
            current.get(&ReportFactMetric::QualifiedLeads),
            Some(&Decimal::from(5))
        );
        let mut company = original.clone();
        assert!(!discard_unattributed_product_sales(
            SampleWindow::CurrentForecast,
            None,
            &mut company,
        ));
        assert_eq!(company, original);
        assert!(!discard_unattributed_product_sales(
            SampleWindow::Report,
            product,
            &mut company,
        ));
        assert_eq!(company, original);
    }
}

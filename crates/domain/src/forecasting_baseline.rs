//! Gate 5 measurements from the exact completed Gate 4 baseline period.

use std::collections::BTreeMap;

use rust_decimal::{Decimal, prelude::ToPrimitive};
use serde::Serialize;
use utoipa::ToSchema;

use crate::forecasting_adjusted::Values;
use crate::report_page_facts::{
    FactSample, ReportFactMetric as Metric, ReportFactPeriod, ReportFactScope, ReportFactSource,
    ReportPageFact, page_dynamics,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ForecastBaselineStatus {
    NoFacts,
    PaidScopeUnconfirmed,
    NoPaidScope,
    SeveralPaidScopes,
    PaidBasisMissing,
    AttributionMismatch,
    ConversionDefinitionMismatch,
    QualifiedLeadEvidenceMissing,
    Comparable,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ForecastBaseline {
    pub period: ReportFactPeriod,
    pub status: ForecastBaselineStatus,
    pub facts: Vec<ReportPageFact>,
    pub cpl: Option<Decimal>,
}

pub struct Selection {
    pub view: ForecastBaseline,
    pub before: Values,
}

pub fn select(period: ReportFactPeriod, samples: Vec<FactSample>) -> Selection {
    let samples: Vec<_> = samples
        .into_iter()
        .filter(|s| s.period == period && s.complete_through >= period.end && !s.metrics.is_empty())
        .collect();
    let (status, before, cpl) = measured(&samples);
    Selection {
        view: ForecastBaseline {
            period,
            status,
            facts: page_dynamics(samples),
            cpl,
        },
        before,
    }
}

fn measured(samples: &[FactSample]) -> (ForecastBaselineStatus, Values, Option<Decimal>) {
    use ForecastBaselineStatus as Status;

    let unknown = |status| (status, Values::default(), None);
    if samples.is_empty() {
        return unknown(Status::NoFacts);
    }
    let mut newest = BTreeMap::<_, &FactSample>::new();
    for sample in samples
        .iter()
        .filter(|s| s.scope.source == ReportFactSource::Direct)
    {
        let saved = newest.entry(&sample.scope).or_insert(sample);
        if sample.checked_at > saved.checked_at {
            *saved = sample;
        }
    }
    let direct = match newest.len() {
        0 => return unknown(Status::NoPaidScope),
        1 => newest.into_values().next().unwrap(),
        _ => return unknown(Status::SeveralPaidScopes),
    };
    let business = samples
        .iter()
        .filter(|business| {
            business.scope.source == ReportFactSource::Business
                && direct.report_id.is_some()
                && direct.report_id == business.report_id
                && same_paid_scope(&direct.scope, &business.scope)
        })
        .max_by_key(|business| business.checked_at);
    let known = |sample: &FactSample, metric| sample.metrics.get(&metric).copied();
    let positive_ratio = |numerator: Option<Decimal>, denominator: Option<Decimal>| {
        numerator?.checked_div(denominator.filter(|value| *value > Decimal::ZERO)?)
    };
    let money_supported = direct.basis.is_some() && direct.currency.eq_ignore_ascii_case("RUB");
    let spend = money_supported
        .then(|| known(direct, Metric::AdSpend))
        .flatten()
        .filter(|value| *value >= Decimal::ZERO);
    let impressions = known(direct, Metric::AdImpressions);
    let clicks = known(direct, Metric::PaidClicks);
    let leads = business.and_then(|sample| known(sample, Metric::QualifiedLeads));
    let orders = business.and_then(|sample| known(sample, Metric::PaidOrders));
    let cpl = positive_ratio(spend, leads).map(|value| value.normalize());
    let to_number = |value: Option<Decimal>| value.and_then(|value| value.to_f64());
    let percent = |a, b| {
        positive_ratio(a, b)
            .and_then(|value| value.checked_mul(Decimal::from(100)))
            .and_then(|value| value.to_f64())
    };
    let before = Values {
        impressions: to_number(impressions),
        spend: to_number(spend),
        clicks: to_number(clicks),
        cpc: to_number(positive_ratio(spend, clicks)),
        ctr: percent(clicks, impressions),
        leads: to_number(leads),
        click_to_lead: percent(leads, clicks),
        cpl: to_number(cpl),
        sales: to_number(orders),
        cpa: to_number(positive_ratio(spend, orders)),
        ..Values::default()
    };
    let status = if spend.is_none() {
        Status::PaidBasisMissing
    } else if cpl.is_none() {
        Status::QualifiedLeadEvidenceMissing
    } else {
        Status::Comparable
    };
    (status, before, cpl)
}

fn same_paid_scope(a: &ReportFactScope, b: &ReportFactScope) -> bool {
    a.source_id == b.source_id
        && a.tool == b.tool
        && a.product_id == b.product_id
        && a.page_key == b.page_key
        && a.page_url == b.page_url
        && a.account == b.account
        && a.campaign_id == b.campaign_id
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, NaiveDate};
    use uuid::Uuid;

    use crate::evaluation_tools::Tool;
    use crate::report_page_facts::FactBasis;

    use super::*;

    #[test]
    fn gate5_exact_baseline_cpl_uses_qualified_leads_from_the_same_report() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let sample = |source, report, metrics| FactSample {
            scope: ReportFactScope {
                product_id: Some(Uuid::from_u128(1)),
                page_key: "product:koza".into(),
                page_name: "Коза".into(),
                page_url: "https://shop.example/simvol-2027-koza".into(),
                source,
                tool: Tool::YandexSearch,
                source_id: "campaign-1".into(),
                campaign_id: Some("45".into()),
                account: Some("shop".into()),
            },
            report_id: Some(Uuid::from_u128(report)),
            period: ReportFactPeriod { start, end },
            complete_through: end,
            checked_at: DateTime::from_timestamp(0, 0).unwrap(),
            source_detail: "Gate 4".into(),
            currency: "RUB".into(),
            basis: Some(FactBasis::default()),
            metrics,
        };
        let direct = || {
            sample(
                ReportFactSource::Direct,
                1,
                BTreeMap::from([
                    (Metric::AdSpend, 2000.into()),
                    (Metric::DirectConversions, 4.into()),
                ]),
            )
        };
        let leads = |report| {
            sample(
                ReportFactSource::Business,
                report,
                BTreeMap::from([(Metric::QualifiedLeads, 4.into())]),
            )
        };
        let period = ReportFactPeriod { start, end };
        let exact = select(period, vec![direct(), leads(1)]);
        assert_eq!(exact.view.cpl, Some(500.into()));
        assert_eq!(exact.before.cpl, Some(500.0));

        let wrong_report = select(period, vec![direct(), leads(2)]);
        assert_eq!(wrong_report.view.cpl, None);
        let ecommerce = select(period, vec![direct()]);
        assert_eq!(ecommerce.before.leads, None);
        assert_eq!(ecommerce.before.cpl, None);
        assert_eq!(
            ecommerce.view.status,
            ForecastBaselineStatus::QualifiedLeadEvidenceMissing
        );
        let mut unrelated_campaign = direct();
        unrelated_campaign.scope.source_id = "campaign-2".into();
        unrelated_campaign.scope.campaign_id = Some("46".into());
        let several = select(period, vec![direct(), leads(1), unrelated_campaign]);
        assert_eq!(
            several.view.status,
            ForecastBaselineStatus::SeveralPaidScopes
        );
        assert!(several.before.cpl.is_none());
        let different_period = select(
            ReportFactPeriod {
                start: start.succ_opt().unwrap(),
                end,
            },
            vec![direct(), leads(1)],
        );
        assert!(different_period.view.facts.is_empty());
    }
}

//! Separate, comparable observations for the page dynamics report in Gate 6.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::evaluation_plan::deviation;
use crate::evaluation_tools::Tool;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, serde::Deserialize, ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum ReportFactSource {
    Direct,
    Metrika,
    Webmaster,
    Business,
}

impl ReportFactSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Direct => "Яндекс Директ",
            Self::Metrika => "Яндекс Метрика",
            Self::Webmaster => "Яндекс Вебмастер",
            Self::Business => "Подтверждённые бизнес-результаты",
        }
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, serde::Deserialize, ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum ReportFactMetric {
    AdImpressions,
    PaidClicks,
    AdSpend,
    DirectConversions,
    OrganicImpressions,
    OrganicClicks,
    EntryVisits,
    EntryVisitors,
    TargetVisits,
    QualifiedLeads,
    PaidOrders,
    BusinessPaidOrders,
    BusinessRevenue,
    BusinessProfit,
    BusinessRoi,
}

impl ReportFactMetric {
    pub fn label(self) -> &'static str {
        match self {
            Self::AdImpressions => "Показы рекламы",
            Self::PaidClicks => "Платные клики",
            Self::AdSpend => "Расход на рекламу",
            Self::DirectConversions => "Конверсии Директа",
            Self::OrganicImpressions => "Показы в органическом поиске",
            Self::OrganicClicks => "Органические клики",
            Self::EntryVisits => "Входы на страницу",
            Self::EntryVisitors => "Посетители страницы входа",
            Self::TargetVisits => "Целевые визиты",
            Self::QualifiedLeads => "Подтверждённые заявки",
            Self::PaidOrders => "Оплаченные заказы",
            Self::BusinessPaidOrders => "Оплаченные заказы на конец периода",
            Self::BusinessRevenue => "Получено за вычетом возвратов",
            Self::BusinessProfit => "Подтверждённая чистая прибыль",
            Self::BusinessRoi => "Окупаемость рекламы",
        }
    }

    pub fn unit(self, currency: &str) -> String {
        match self {
            Self::AdSpend | Self::BusinessRevenue | Self::BusinessProfit => currency.to_owned(),
            Self::BusinessRoi => "%".into(),
            Self::AdImpressions | Self::OrganicImpressions => "показы".into(),
            Self::PaidClicks | Self::OrganicClicks => "клики".into(),
            Self::EntryVisits | Self::TargetVisits => "визиты".into(),
            Self::EntryVisitors => "посетители".into(),
            Self::DirectConversions => "конверсии".into(),
            Self::QualifiedLeads => "заявки".into(),
            Self::PaidOrders | Self::BusinessPaidOrders => "заказы".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, serde::Deserialize, ToSchema)]
pub struct ReportFactScope {
    pub product_id: Option<Uuid>,
    pub page_key: String,
    pub page_name: String,
    pub page_url: String,
    pub source: ReportFactSource,
    pub tool: Tool,
    pub source_id: String,
    pub campaign_id: Option<String>,
    pub account: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, ToSchema)]
pub struct ReportFactPeriod {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ReportFactPrevious {
    pub period: ReportFactPeriod,
    pub value: Decimal,
    pub percent: Option<Decimal>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ReportMetricValue {
    pub metric: ReportFactMetric,
    pub value: Decimal,
    pub unit: String,
    pub previous: Option<ReportFactPrevious>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ReportPageFact {
    pub scope: ReportFactScope,
    pub period: ReportFactPeriod,
    pub complete_through: NaiveDate,
    pub checked_at: DateTime<Utc>,
    pub source_detail: String,
    pub metrics: Vec<ReportMetricValue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, serde::Deserialize, ToSchema)]
pub struct FactBasis {
    pub time_zone: String,
    pub currency: String,
    pub vat: String,
    pub coverage: String,
    pub attribution: String,
    pub conversion: String,
}

impl FactBasis {
    fn compatible_with(&self, other: &Self, metric: ReportFactMetric) -> bool {
        self.time_zone == other.time_zone
            && self.currency == other.currency
            && self.vat == other.vat
            && self.coverage == other.coverage
            && self.attribution == other.attribution
            && (!matches!(
                metric,
                ReportFactMetric::DirectConversions | ReportFactMetric::TargetVisits
            ) || (!self.conversion.is_empty() && self.conversion == other.conversion))
    }
}

#[derive(Clone)]
pub struct FactSample {
    pub scope: ReportFactScope,
    pub report_id: Option<Uuid>,
    pub period: ReportFactPeriod,
    pub complete_through: NaiveDate,
    pub checked_at: DateTime<Utc>,
    pub source_detail: String,
    pub currency: String,
    pub basis: Option<FactBasis>,
    pub metrics: BTreeMap<ReportFactMetric, Decimal>,
}

/// One current result per exact page and provider subject. Compare only completed,
/// non-overlapping periods of equal length and the same measurement basis.
pub fn page_dynamics(samples: Vec<FactSample>) -> Vec<ReportPageFact> {
    let mut groups = BTreeMap::<_, Vec<FactSample>>::new();
    for sample in samples {
        if sample.period.start <= sample.period.end
            && sample.complete_through >= sample.period.end
            && !sample.metrics.is_empty()
        {
            groups.entry(sample.scope.clone()).or_default().push(sample);
        }
    }
    groups
        .into_iter()
        .filter_map(|(scope, mut entries)| {
            entries
                .sort_by_key(|s| std::cmp::Reverse((s.period.end, s.checked_at, s.period.start)));
            let current = entries.first()?;
            let duration = current.period.end - current.period.start;
            let metrics = current
                .metrics
                .iter()
                .map(|(&metric, &value)| {
                    let previous = entries.iter().find_map(|candidate| {
                        let same_basis = current
                            .basis
                            .as_ref()
                            .zip(candidate.basis.as_ref())
                            .is_some_and(|(current, other)| current.compatible_with(other, metric));
                        if candidate.period.end >= current.period.start
                            || candidate.period.end - candidate.period.start != duration
                            || !same_basis
                        {
                            return None;
                        }
                        let previous_value = *candidate.metrics.get(&metric)?;
                        Some(ReportFactPrevious {
                            period: candidate.period,
                            value: previous_value,
                            percent: deviation(Some(previous_value), Some(value))
                                .relative
                                .map(|fraction| (fraction * Decimal::from(100)).round_dp(2)),
                        })
                    });
                    ReportMetricValue {
                        metric,
                        value,
                        unit: metric.unit(&current.currency),
                        previous,
                    }
                })
                .collect();
            Some(ReportPageFact {
                scope,
                period: current.period,
                complete_through: current.complete_through,
                checked_at: current.checked_at,
                source_detail: current.source_detail.clone(),
                metrics,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate6_page_dynamics_preserves_distinct_metrics_and_compares_complete_periods() {
        let date = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let sample = |source, tool, metric, start, end, complete, value| FactSample {
            scope: ReportFactScope {
                product_id: None,
                page_key: "fixed:catalog".into(),
                page_name: "Коллекции".into(),
                page_url: "https://shop.example/kollekcii".into(),
                source,
                tool,
                source_id: "1".into(),
                account: None,
                campaign_id: None,
            },
            report_id: None,
            period: ReportFactPeriod {
                start: date(start),
                end: date(end),
            },
            complete_through: date(complete),
            checked_at: DateTime::from_timestamp(0, 0).unwrap(),
            source_detail: String::new(),
            currency: String::new(),
            basis: Some(FactBasis::default()),
            metrics: BTreeMap::from([(metric, Decimal::from(value))]),
        };
        use ReportFactMetric::{EntryVisits, OrganicClicks};
        use ReportFactSource::{Metrika, Webmaster};
        use Tool::{YandexMetrika, YandexOrganic};
        let facts = page_dynamics(vec![
            sample(Webmaster, YandexOrganic, OrganicClicks, 8, 14, 14, 40),
            sample(Webmaster, YandexOrganic, OrganicClicks, 1, 7, 7, 32),
            sample(Webmaster, YandexOrganic, OrganicClicks, 15, 21, 20, 99),
            sample(Metrika, YandexMetrika, EntryVisits, 8, 14, 14, 35),
        ]);
        assert_eq!(facts.len(), 2);
        let visits = &facts[0].metrics[0];
        let clicks = &facts[1].metrics[0];
        assert_eq!((visits.metric, visits.value), (EntryVisits, 35.into()));
        assert_eq!(visits.previous, None);
        assert_eq!((clicks.metric, clicks.value), (OrganicClicks, 40.into()));
        assert_eq!(clicks.previous.as_ref().unwrap().percent, Some(25.into()));
    }
}

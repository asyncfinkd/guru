//! Gate 5 action selection consumes the current forecast and scoped, confirmed 5A facts.
use chrono::{Days, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::forecasting_funnel::{Metric, Stage};
use crate::forecasting_pace::ForecastBottleneck;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    SetGoal,
    SetPeriod,
    SelectPlan,
    VerifyFact,
    VerifyBudget,
    ReviewCost,
    ReviewMarket,
    CheckExposure,
    CheckAd,
    CheckLanding,
    CheckSales,
    CheckCause,
    ReviewOutcome,
    ReviewLifecycle,
    Observe,
}

impl ActionKind {
    pub fn stage(self) -> Stage {
        match self {
            Self::CheckExposure => Stage::Aware,
            Self::CheckAd => Stage::Appeal,
            Self::CheckLanding => Stage::Ask,
            Self::ReviewLifecycle => Stage::Advocate,
            _ => Stage::Act,
        }
    }

    pub fn metric(self) -> Option<Metric> {
        match self {
            Self::CheckExposure => Some(Metric::Impressions),
            Self::CheckAd => Some(Metric::Ctr),
            Self::CheckLanding => Some(Metric::Leads),
            Self::CheckSales => Some(Metric::Sales),
            Self::ReviewLifecycle => Some(Metric::RepeatSales),
            Self::ReviewCost => Some(Metric::Cpa),
            Self::ReviewMarket => Some(Metric::Sales),
            Self::VerifyBudget => Some(Metric::Spend),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActionAlternative {
    Continue,
    Adjust,
    Pause,
    Add,
    Observe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActionReason {
    ConditionalForecast,
    VerifySource,
    LimitedEconomics,
    LimitedMarket,
    LimitedTime,
    UnprovenEffect,
    ConfirmedGap,
    NoGap,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ActionOption {
    pub kind: ActionAlternative,
    pub reason: ActionReason,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ActionChoice {
    pub kind: ActionKind,
    pub stage: Stage,
    pub metric: Option<Metric>,
    pub review_on: NaiveDate,
    pub alternatives: Vec<ActionOption>,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ActionSignals {
    pub goal: bool,
    pub period: bool,
    pub selected: bool,
    pub actual: Option<Decimal>,
    pub gap: Option<Decimal>,
    pub bottleneck: Option<ForecastBottleneck>,
    pub days_left: Option<u64>,
    pub economics_over_limit: bool,
    pub market_conflict: bool,
    pub sales_goal: bool,
    pub impressions: Option<Decimal>,
    pub clicks: Option<Decimal>,
    pub leads: Option<Decimal>,
    pub sales: Option<Decimal>,
}

pub fn choose(signals: &ActionSignals, today: NaiveDate) -> ActionChoice {
    let zero = |value: Option<Decimal>| value.is_some_and(|value| value.is_zero());
    let positive = |value: Option<Decimal>| value.is_some_and(|value| value > Decimal::ZERO);
    let kind = if !signals.goal {
        ActionKind::SetGoal
    } else if !signals.period {
        ActionKind::SetPeriod
    } else if !signals.selected {
        ActionKind::SelectPlan
    } else if signals.actual.is_none() {
        ActionKind::VerifyFact
    } else if signals.days_left == Some(0) {
        ActionKind::ReviewOutcome
    } else if signals.economics_over_limit
        || matches!(
            signals.bottleneck,
            Some(ForecastBottleneck::Budget | ForecastBottleneck::Economics)
        )
    {
        ActionKind::ReviewCost
    } else if signals.market_conflict || signals.bottleneck == Some(ForecastBottleneck::Market) {
        ActionKind::ReviewMarket
    } else if signals.bottleneck == Some(ForecastBottleneck::MissingBudget) {
        ActionKind::VerifyBudget
    } else if signals.gap.is_some_and(|gap| gap <= Decimal::ZERO)
        && signals.bottleneck != Some(ForecastBottleneck::MissedInterval)
    {
        ActionKind::Observe
    } else if zero(signals.impressions) {
        ActionKind::CheckExposure
    } else if positive(signals.impressions) && zero(signals.clicks) {
        ActionKind::CheckAd
    } else if positive(signals.clicks) && zero(signals.leads) {
        ActionKind::CheckLanding
    } else if signals.sales_goal && positive(signals.leads) && zero(signals.sales) {
        ActionKind::CheckSales
    } else {
        ActionKind::CheckCause
    };
    let blocked = signals.actual.is_none() || !signals.selected || !signals.goal || !signals.period;
    let limit = signals.economics_over_limit
        || matches!(
            signals.bottleneck,
            Some(
                ForecastBottleneck::Budget
                    | ForecastBottleneck::MissingBudget
                    | ForecastBottleneck::Economics
            )
        );
    let finished = signals.days_left == Some(0);
    let reason = if blocked {
        ActionReason::VerifySource
    } else if finished {
        ActionReason::LimitedTime
    } else if limit {
        ActionReason::LimitedEconomics
    } else if signals.market_conflict || signals.bottleneck == Some(ForecastBottleneck::Market) {
        ActionReason::LimitedMarket
    } else {
        ActionReason::UnprovenEffect
    };
    let alternatives = [
        ActionOption {
            kind: ActionAlternative::Continue,
            reason: if kind == ActionKind::Observe {
                ActionReason::NoGap
            } else {
                ActionReason::ConditionalForecast
            },
        },
        ActionOption {
            kind: ActionAlternative::Adjust,
            reason: if matches!(
                kind,
                ActionKind::CheckExposure
                    | ActionKind::CheckAd
                    | ActionKind::CheckLanding
                    | ActionKind::CheckSales
            ) {
                ActionReason::ConfirmedGap
            } else {
                reason
            },
        },
        ActionOption {
            kind: ActionAlternative::Pause,
            reason,
        },
        ActionOption {
            kind: ActionAlternative::Add,
            reason,
        },
        ActionOption {
            kind: ActionAlternative::Observe,
            reason: if kind == ActionKind::Observe {
                ActionReason::NoGap
            } else {
                ActionReason::VerifySource
            },
        },
    ]
    .into();
    ActionChoice {
        kind,
        stage: kind.stage(),
        metric: if kind == ActionKind::ReviewCost && !signals.sales_goal {
            Some(Metric::Cpl)
        } else {
            kind.metric()
        },
        review_on: if finished {
            today
        } else {
            today.checked_add_days(Days::new(1)).unwrap_or(today)
        },
        alternatives,
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FunnelMeasurement {
    pub metric: Metric,
    pub value: Decimal,
    pub unit: crate::forecasting_adjusted::Unit,
    pub period: crate::report_page_facts::ReportFactPeriod,
    pub checked_at: chrono::DateTime<chrono::Utc>,
    pub previous_period: Option<crate::report_page_facts::ReportFactPeriod>,
    pub previous: Option<Decimal>,
    pub indirect: bool,
}

pub fn funnel_measurements(
    samples: &[&crate::report_page_facts::FactSample],
    period: crate::report_page_facts::ReportFactPeriod,
) -> Vec<FunnelMeasurement> {
    use crate::{
        forecasting_adjusted::funnel_unit, forecasting_baseline,
        report_page_facts::ReportFactSource,
    };
    let direct = samples
        .iter()
        .copied()
        .filter(|row| {
            row.scope.source == ReportFactSource::Direct
                && row.period == period
                && row.complete_through >= period.end
        })
        .max_by_key(|row| (row.checked_at, row.report_id));
    let Some(direct) = direct else {
        return Vec::new();
    };
    let values = |direct: &crate::report_page_facts::FactSample| {
        let exact = samples
            .iter()
            .copied()
            .filter(|row| {
                row.period == direct.period
                    && row.report_id.is_some()
                    && row.report_id == direct.report_id
            })
            .cloned()
            .collect();
        forecasting_baseline::select(direct.period, exact).before
    };
    let before = samples
        .iter()
        .copied()
        .filter(|row| {
            row.scope.source == ReportFactSource::Direct
                && row.period.end < period.start
                && row.complete_through >= row.period.end
                && row.period.end - row.period.start == period.end - period.start
                && direct.basis.is_some()
                && row.basis == direct.basis
        })
        .max_by_key(|row| (row.period.end, row.checked_at, row.report_id));
    let current = values(direct);
    let previous = before.map(values);
    let business_checked_at = samples
        .iter()
        .copied()
        .filter(|row| {
            row.scope.source == ReportFactSource::Business
                && row.period == direct.period
                && row.report_id.is_some()
                && row.report_id == direct.report_id
        })
        .map(|row| row.checked_at)
        .max()
        .unwrap_or(direct.checked_at);

    Stage::ALL
        .into_iter()
        .flat_map(|stage| stage.metrics())
        .filter_map(|&metric| {
            Some(FunnelMeasurement {
                metric,
                value: Decimal::try_from(current.funnel(metric)?)
                    .ok()?
                    .round_dp(2)
                    .normalize(),
                unit: funnel_unit(metric),
                period,
                checked_at: if matches!(
                    metric,
                    Metric::Leads | Metric::Sales | Metric::Cpa | Metric::Cpl | Metric::ClickToLead
                ) {
                    direct.checked_at.max(business_checked_at)
                } else {
                    direct.checked_at
                },
                previous_period: before.map(|row| row.period),
                previous: previous
                    .and_then(|values| Decimal::try_from(values.funnel(metric)?).ok())
                    .map(|value| value.round_dp(2).normalize()),
                indirect: matches!(
                    metric,
                    Metric::Impressions | Metric::Clicks | Metric::Ctr | Metric::ClickToLead
                ),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn funnel_observations_reuse_complete_scoped_reports_and_preserve_unknowns() {
        use crate::{
            evaluation_tools::Tool,
            report_page_facts::{
                FactBasis, FactSample, ReportFactMetric as FactMetric, ReportFactPeriod,
                ReportFactScope, ReportFactSource,
            },
        };
        use std::collections::BTreeMap;
        use uuid::Uuid;
        let day = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let range = |start, end| ReportFactPeriod {
            start: day(start),
            end: day(end),
        };
        let report = |id, source, period: ReportFactPeriod, metrics| FactSample {
            scope: ReportFactScope {
                product_id: Some(Uuid::from_u128(1)),
                page_key: "product:goat".into(),
                page_name: "Коза".into(),
                page_url: "https://shop.example/koza".into(),
                source,
                tool: Tool::YandexSearch,
                source_id: "campaign".into(),
                campaign_id: Some("45".into()),
                account: Some("shop".into()),
            },
            report_id: Some(Uuid::from_u128(id)),
            period,
            complete_through: period.end,
            checked_at: chrono::DateTime::from_timestamp(0, 0).unwrap(),
            source_detail: "Gate 4".into(),
            currency: "RUB".into(),
            basis: Some(FactBasis::default()),
            metrics,
        };
        let paid = |id, period, spend: i64| {
            report(
                id,
                ReportFactSource::Direct,
                period,
                BTreeMap::from([
                    (FactMetric::AdImpressions, 100.into()),
                    (FactMetric::PaidClicks, 10.into()),
                    (FactMetric::AdSpend, spend.into()),
                ]),
            )
        };
        let business = |id, period, leads: i64, orders: i64| {
            report(
                id,
                ReportFactSource::Business,
                period,
                BTreeMap::from([
                    (FactMetric::QualifiedLeads, leads.into()),
                    (FactMetric::PaidOrders, orders.into()),
                ]),
            )
        };
        let samples = [
            paid(1, range(1, 7), 100),
            business(1, range(1, 7), 4, 1),
            paid(2, range(8, 14), 100),
            business(2, range(8, 14), 5, 2),
            business(999, range(8, 14), 500, 400),
        ];
        let measured = funnel_measurements(&samples.iter().collect::<Vec<_>>(), range(8, 14));
        let row = |metric| measured.iter().find(|row| row.metric == metric).unwrap();
        assert_eq!(row(Metric::Leads).value, Decimal::from(5));
        assert_eq!(row(Metric::Leads).previous, Some(4.into()));
        assert_eq!(row(Metric::Cpl).value, Decimal::from(20));
        assert_eq!(row(Metric::Sales).value, Decimal::from(2));
        assert_eq!(row(Metric::Cpa).value, Decimal::from(50));
        assert!(row(Metric::Clicks).indirect);
        assert!(measured.iter().all(|row| row.metric != Metric::RepeatSales));
    }

    #[test]
    fn one_gap_selects_distinct_confirmed_checks_and_never_treats_unknown_as_zero() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 8).unwrap();
        let base = ActionSignals {
            goal: true,
            period: true,
            selected: true,
            actual: Some(5.into()),
            gap: Some(10.into()),
            days_left: Some(7),
            ..ActionSignals::default()
        };
        let exposure = choose(
            &ActionSignals {
                impressions: Some(0.into()),
                ..base
            },
            today,
        );
        assert_eq!(exposure.kind, ActionKind::CheckExposure);
        let ad = choose(
            &ActionSignals {
                impressions: Some(100.into()),
                clicks: Some(0.into()),
                ..base
            },
            today,
        );
        assert_eq!(ad.kind, ActionKind::CheckAd);
        let landing = choose(
            &ActionSignals {
                clicks: Some(30.into()),
                leads: Some(0.into()),
                ..base
            },
            today,
        );
        assert_eq!(landing.kind, ActionKind::CheckLanding);
        let unknown = choose(&base, today);
        assert_eq!(unknown.kind, ActionKind::CheckCause);
        let expensive = choose(
            &ActionSignals {
                economics_over_limit: true,
                ..base
            },
            today,
        );
        assert_eq!(expensive.kind, ActionKind::ReviewCost);
        assert_eq!(expensive.metric, Some(Metric::Cpl));
        let market = choose(
            &ActionSignals {
                bottleneck: Some(ForecastBottleneck::Market),
                ..base
            },
            today,
        );
        assert_eq!(market.kind, ActionKind::ReviewMarket);
        let costly_market = choose(
            &ActionSignals {
                bottleneck: Some(ForecastBottleneck::Market),
                economics_over_limit: true,
                ..base
            },
            today,
        );
        assert_eq!(costly_market.kind, ActionKind::ReviewCost);

        let missing = choose(
            &ActionSignals {
                actual: None,
                ..base
            },
            today,
        );
        assert_eq!(missing.kind, ActionKind::VerifyFact);
        let ahead = choose(
            &ActionSignals {
                gap: Some(Decimal::ZERO),
                ..base
            },
            today,
        );
        assert_eq!(ahead.kind, ActionKind::Observe);
    }
}

//! Gate 4 change journal · comparisons across the two windows bordering a recorded change.

use chrono::{Days, NaiveDate};
use rust_decimal::Decimal;
use serde::Serialize;

use crate::evaluation_iteration::TargetMetric;
use crate::evaluation_view::ratio;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = EvalChangeWindow)]
pub struct Window {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalChangeComparisonReason)]
pub enum Reason {
    Planned,
    NoCampaign,
    NoMetric,
    NoCheckDate,
    NoDuration,
    CheckTooEarly,
    IncompletePeriod,
    MissingEvidence,
    IncompatibleEvidence,
    AmbiguousScope,
    MissingMetric,
}

pub fn windows(
    change: NaiveDate,
    check: Option<NaiveDate>,
    days: Option<i64>,
) -> Result<(Window, Window), Reason> {
    let check = check.ok_or(Reason::NoCheckDate)?;
    let length = days
        .filter(|days| (1..=crate::passport_metrics::MAX_DAYS).contains(days))
        .ok_or(Reason::NoDuration)?;
    let length = Days::new(length as u64);
    let after_end = change.checked_add_days(length).ok_or(Reason::NoDuration)?;
    if after_end > check {
        return Err(Reason::CheckTooEarly);
    }
    Ok((
        Window {
            start: change.checked_sub_days(length).ok_or(Reason::NoDuration)?,
            end: change.pred_opt().ok_or(Reason::NoDuration)?,
        },
        Window {
            start: change.succ_opt().ok_or(Reason::NoDuration)?,
            end: after_end,
        },
    ))
}

#[derive(Debug, Default)]
pub struct Facts {
    pub impressions: Option<Decimal>,
    pub clicks: Option<Decimal>,
    pub spend: Option<Decimal>,
    pub goal_conversions: Option<Decimal>,
    pub qualified_leads: Option<Decimal>,
    pub received: Option<Decimal>,
}

impl Facts {
    pub fn value(&self, metric: TargetMetric) -> Option<Decimal> {
        match metric {
            TargetMetric::Cpa => ratio(self.spend, self.goal_conversions),
            TargetMetric::Cpl => ratio(self.spend, self.qualified_leads),
            TargetMetric::Ctr => {
                ratio(self.clicks, self.impressions).map(|v| v * Decimal::ONE_HUNDRED)
            }
            TargetMetric::Cr => {
                ratio(self.goal_conversions, self.clicks).map(|v| v * Decimal::ONE_HUNDRED)
            }
            TargetMetric::Leads => self.qualified_leads,
            TargetMetric::Spend => self.spend,
            TargetMetric::Roas => ratio(self.received, self.spend),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = EvalChangeDelta)]
pub struct Delta {
    pub before: Decimal,
    pub after: Decimal,
    pub absolute: Decimal,
    pub relative_percent: Option<Decimal>,
}

pub fn compare(before: &Facts, after: &Facts, metric: TargetMetric) -> Result<Delta, Reason> {
    let before = before.value(metric).ok_or(Reason::MissingMetric)?;
    let after = after.value(metric).ok_or(Reason::MissingMetric)?;
    let absolute = after - before;
    Ok(Delta {
        before,
        after,
        absolute,
        relative_percent: ratio(Some(absolute), Some(before)).map(|v| v * Decimal::ONE_HUNDRED),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    #[test]
    fn change_journal_excludes_change_day_and_uses_equal_full_windows() {
        assert_eq!(
            windows(date(8), Some(date(15)), Some(7)),
            Ok((
                Window {
                    start: date(1),
                    end: date(7)
                },
                Window {
                    start: date(9),
                    end: date(15)
                },
            ))
        );
        assert_eq!(
            windows(date(8), Some(date(14)), Some(7)),
            Err(Reason::CheckTooEarly)
        );
    }

    #[test]
    fn change_journal_uses_selected_metric_and_sign() {
        let before = Facts {
            spend: Some(Decimal::from(2000)),
            goal_conversions: Some(Decimal::from(4)),
            impressions: Some(Decimal::from(100)),
            clicks: Some(Decimal::from(10)),
            ..Facts::default()
        };
        let after = Facts {
            goal_conversions: Some(Decimal::from(5)),
            clicks: Some(Decimal::from(15)),
            ..before
        };
        assert_eq!(
            compare(&before, &after, TargetMetric::Cpa)
                .unwrap()
                .relative_percent,
            Some(Decimal::from(-20))
        );
        assert_eq!(
            compare(&before, &after, TargetMetric::Ctr)
                .unwrap()
                .absolute,
            Decimal::from(5)
        );
        assert_eq!(
            compare(&before, &after, TargetMetric::Cpl),
            Err(Reason::MissingMetric)
        );
        let zero = Facts {
            spend: Some(Decimal::ZERO),
            ..Facts::default()
        };
        assert_eq!(
            compare(&zero, &after, TargetMetric::Spend)
                .unwrap()
                .relative_percent,
            None
        );
    }
}

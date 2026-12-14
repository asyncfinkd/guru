//! Saved goal intervals and the pace during a completed reporting window in Gate 5.

use chrono::{Days, NaiveDate};
use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;

use crate::passport_metrics::{Range, Status as TimingStatus, Timing};
use crate::product_goal::{self, Metric, Mode};
use crate::report_page_facts::ReportFactPeriod;

#[derive(Debug, Clone, Serialize, serde::Deserialize, ToSchema)]
pub struct ForecastGoalSchedule {
    pub version: i64,
    pub metric: Metric,
    pub mode: Mode,
    pub period: ReportFactPeriod,
    pub minimum: Decimal,
    pub total: Decimal,
    pub interval_days: Option<u32>,
    pub intervals: u64,
    pub budget: Option<Decimal>,
}

impl ForecastGoalSchedule {
    pub fn from_product(goal: &product_goal::Goal, version: i64) -> Option<Self> {
        let plan = product_goal::plan(goal);
        if !plan.valid {
            return None;
        }
        let period = ReportFactPeriod {
            start: goal.start?,
            end: plan.end?,
        };
        let days = (period.end - period.start).num_days() + 1;
        Some(Self {
            version,
            metric: goal.metric?,
            mode: goal.mode,
            period,
            minimum: plan.value?,
            total: plan.total?,
            interval_days: plan.weekly_target.then_some(7),
            intervals: if plan.weekly_target {
                u64::try_from(days / 7).ok()?
            } else {
                1
            },
            budget: goal.budget,
        })
    }

    pub fn interval(&self, index: u64) -> Option<ReportFactPeriod> {
        if index >= self.intervals {
            return None;
        }
        match self.interval_days {
            None => Some(self.period),
            Some(days) => {
                let start = self
                    .period
                    .start
                    .checked_add_days(Days::new(index * u64::from(days)))?;
                let end = start.checked_add_days(Days::new(u64::from(days - 1)))?;
                Some(ReportFactPeriod { start, end })
            }
        }
    }

    /// Keep a long timetable navigable while the complete rule still defines every interval.
    pub fn visible_intervals(&self, today: NaiveDate) -> Vec<(u64, ReportFactPeriod)> {
        let indices: Vec<_> = if self.intervals <= 4 {
            (0..self.intervals).collect()
        } else {
            let at = (today - self.period.start).num_days().max(0) as u64 / 7;
            let at = at.min(self.intervals - 1);
            let mut shown = vec![0, 1, at.saturating_sub(1), at, self.intervals - 1];
            shown.sort_unstable();
            shown.dedup();
            shown
        };
        indices
            .into_iter()
            .filter_map(|index| Some((index + 1, self.interval(index)?)))
            .collect()
    }
}

pub fn dated_timing(period: ReportFactPeriod, today: NaiveDate) -> Timing {
    let n = (period.end - period.start).num_days() + 1;
    let elapsed = (today - period.start).num_days().clamp(0, n);
    Timing {
        n,
        elapsed,
        remaining: n - elapsed,
        before: None,
        after: Some(Range {
            start: period.start.to_string(),
            end: period.end.to_string(),
        }),
        planned: true,
        status: if elapsed == 0 {
            TimingStatus::AwaitingStart
        } else if elapsed < n {
            TimingStatus::Preliminary
        } else {
            TimingStatus::AwaitingStatistics
        },
        why: None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ForecastIntervalStatus {
    Scheduled,
    AwaitingEvidence,
    InProgress,
    Achieved,
    Missed,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ForecastIntervalProgress {
    pub index: u64,
    pub period: ReportFactPeriod,
    pub minimum: Decimal,
    pub complete_through: Option<NaiveDate>,
    pub completed_days: u64,
    pub days_left: u64,
    pub actual: Option<Decimal>,
    pub remaining: Option<Decimal>,
    pub current_daily: Option<Decimal>,
    pub required_daily: Option<Decimal>,
    pub status: ForecastIntervalStatus,
}

pub fn complete_period(period: ReportFactPeriod, today: NaiveDate) -> Option<ReportFactPeriod> {
    let end = period.end.min(today.pred_opt()?);
    (period.start <= end).then_some(ReportFactPeriod {
        start: period.start,
        end,
    })
}

pub fn progress(
    index: u64,
    period: ReportFactPeriod,
    minimum: Decimal,
    today: NaiveDate,
    fact: Option<Decimal>,
) -> ForecastIntervalProgress {
    use ForecastIntervalStatus as Status;
    let days = (period.end - period.start).num_days() as u64 + 1;
    let completed = complete_period(period, today);
    let elapsed = completed.map_or(0, |range| (range.end - range.start).num_days() as u64 + 1);
    let left = days - elapsed;
    let actual = fact.filter(|_| elapsed > 0);
    let remaining = actual.map(|known| (minimum - known).max(Decimal::ZERO));
    ForecastIntervalProgress {
        index,
        period,
        minimum,
        complete_through: actual.and_then(|_| completed.map(|range| range.end)),
        completed_days: elapsed,
        days_left: left,
        actual,
        remaining,
        current_daily: actual.and_then(|value| daily(value, elapsed)),
        required_daily: remaining.and_then(|value| daily(value, left)),
        status: match (elapsed, left, remaining) {
            (0, _, _) => Status::Scheduled,
            (_, _, None) => Status::AwaitingEvidence,
            (_, 0, Some(value)) if value.is_zero() => Status::Achieved,
            (_, 0, Some(_)) => Status::Missed,
            _ => Status::InProgress,
        },
    }
}

fn daily(value: Decimal, days: u64) -> Option<Decimal> {
    value
        .checked_div(Decimal::from(days))
        .map(|value| value.round_dp(2).normalize())
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ForecastBudgetPace {
    pub spent: Decimal,
    pub remaining: Decimal,
    pub per_remaining_result: Option<Decimal>,
    pub measured_cost: Option<Decimal>,
    pub projected_shortfall: Option<Decimal>,
}

pub fn budget_pace(
    budget: Decimal,
    spent: Decimal,
    results_left: Option<Decimal>,
    measured_cost: Option<Decimal>,
) -> ForecastBudgetPace {
    let remaining = budget - spent;
    let count = results_left.filter(|count| *count > Decimal::ZERO);
    let per_remaining_result = count
        .filter(|_| remaining >= Decimal::ZERO)
        .and_then(|count| remaining.checked_div(count))
        .map(|amount| amount.round_dp(2).normalize());
    let projected_shortfall = count
        .zip(measured_cost)
        .and_then(|(count, cost)| count.checked_mul(cost)?.checked_sub(remaining))
        .filter(|extra| *extra > Decimal::ZERO)
        .map(|amount| amount.round_dp(2).normalize());
    ForecastBudgetPace {
        spent,
        remaining,
        per_remaining_result,
        measured_cost,
        projected_shortfall,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate5_weekly_minimum_and_pacing_use_only_completed_days_and_own_budget() {
        let date = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let week = ReportFactPeriod {
            start: date(7),
            end: date(13),
        };
        let first = progress(1, week, 10.into(), date(11), Some(4.into()));
        assert_eq!(first.status, ForecastIntervalStatus::InProgress);
        assert_eq!(first.complete_through, Some(date(10)));
        assert_eq!(first.remaining, Some(6.into()));
        assert_eq!(first.days_left, 3);
        assert_eq!(first.required_daily, Some(2.into()));
        assert_eq!(first.current_daily, Some(1.into()));
        let funds = budget_pace(1000.into(), 100.into(), first.remaining, Some(200.into()));
        assert_eq!(funds.remaining, 900.into());
        assert_eq!(funds.per_remaining_result, Some(150.into()));
        assert_eq!(funds.projected_shortfall, Some(300.into()));
        assert_eq!(
            budget_pace(100.into(), 150.into(), first.remaining, None).remaining,
            (-50).into()
        );

        let finished = progress(1, week, 10.into(), date(14), Some(5.into()));
        assert_eq!(finished.status, ForecastIntervalStatus::Missed);
        assert_eq!(finished.required_daily, None);
        let second = progress(
            2,
            ReportFactPeriod {
                start: date(14),
                end: date(20),
            },
            10.into(),
            date(21),
            Some(15.into()),
        );
        assert_eq!(second.status, ForecastIntervalStatus::Achieved);
        assert_eq!(finished.remaining, Some(5.into()));
        assert_eq!(
            progress(1, week, 10.into(), date(11), None).status,
            ForecastIntervalStatus::AwaitingEvidence
        );
    }
}

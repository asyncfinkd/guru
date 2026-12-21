//! Saved goal intervals and the pace during a completed reporting window in Gate 5.

use chrono::{Days, NaiveDate};
use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;

use crate::passport_metrics::{Range, Status as TimingStatus, Timing};
use crate::product_goal::{self, Metric, Mode};
use crate::report_page_facts::ReportFactPeriod;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, ToSchema)]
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

    pub fn from_company(
        goal: &crate::goal::GoalFields,
        version: i64,
        period: ReportFactPeriod,
    ) -> Option<Self> {
        if goal.deadline != Some(period.end) {
            return None;
        }
        let metric = Metric::from_key(goal.metric?.key())?;
        let target = goal.target_value?;
        Some(Self {
            version,
            metric,
            mode: Mode::Range,
            period,
            minimum: target,
            total: target,
            interval_days: None,
            intervals: 1,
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
    pub difference: Option<Decimal>,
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
        difference: actual.and_then(|value| value.checked_sub(minimum)),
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ForecastGoalResult {
    Achieved,
    Missed,
    Pending,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ForecastGoalAssessment {
    pub schedule: ForecastGoalSchedule,
    pub intervals: Vec<ForecastIntervalProgress>,
    pub total_actual: Option<Decimal>,
    pub total_result: ForecastGoalResult,
    pub interval_result: ForecastGoalResult,
}

/// Gate 6 uses the saved interval rule. A surplus in a later week cannot fill
/// an earlier week and an absent result is never counted as zero.
pub fn assess(
    schedule: ForecastGoalSchedule,
    today: NaiveDate,
    fact: impl Fn(ReportFactPeriod) -> Option<Decimal>,
) -> ForecastGoalAssessment {
    use ForecastGoalResult as Result;
    use ForecastIntervalStatus as Status;

    let intervals: Vec<_> = (0..schedule.intervals)
        .filter_map(|index| {
            let period = schedule.interval(index)?;
            let actual = complete_period(period, today).and_then(&fact);
            Some(progress(index + 1, period, schedule.minimum, today, actual))
        })
        .collect();
    let interval_result = if intervals.iter().any(|row| row.status == Status::Missed) {
        Result::Missed
    } else if !intervals.is_empty() && intervals.iter().all(|row| row.status == Status::Achieved) {
        Result::Achieved
    } else {
        Result::Pending
    };
    let total_actual = if today > schedule.period.end {
        let whole = fact(schedule.period);
        let sum = intervals
            .iter()
            .try_fold(Decimal::ZERO, |sum, row| sum.checked_add(row.actual?));
        match (whole, sum) {
            (Some(whole), Some(parts)) if whole != parts => None,
            (whole, sum) => whole.or(sum),
        }
    } else {
        None
    };
    let total_result = match total_actual {
        Some(actual) if actual >= schedule.total => Result::Achieved,
        Some(_) => Result::Missed,
        None => Result::Pending,
    };
    ForecastGoalAssessment {
        schedule,
        intervals,
        total_actual,
        total_result,
        interval_result,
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

/// A conditional continuation of confirmed pace, subject to the existing budget
/// projection. Observed variability is distinct from a probability estimate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ForecastBottleneck {
    MissingFact,
    MissingBudget,
    MissedInterval,
    Budget,
    Market,
    Economics,
    Pace,
    None,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CurrentForecastEstimate {
    pub actual: Option<Decimal>,
    pub target: Decimal,
    pub remaining: Option<Decimal>,
    pub projected: Option<Decimal>,
    pub gap: Option<Decimal>,
    pub days_left: u64,
    pub complete_through: Option<NaiveDate>,
    pub range_low: Option<Decimal>,
    pub range_high: Option<Decimal>,
    pub comparable_intervals: usize,
    pub bottleneck: ForecastBottleneck,
}

pub fn current_estimate(
    schedule: &ForecastGoalSchedule,
    today: NaiveDate,
    fact: Option<Decimal>,
    budget_projection: Option<Decimal>,
    intervals: &[ForecastIntervalProgress],
) -> CurrentForecastEstimate {
    let overall = progress(1, schedule.period, schedule.total, today, fact);
    let rate_metric = schedule.metric.kind() == product_goal::Kind::Rate;
    let at_pace = |actual: Decimal, rate: Decimal| {
        actual.checked_add(rate.checked_mul(Decimal::from(overall.days_left))?)
    };
    let time_projection = overall.actual.and_then(|actual| {
        if overall.days_left == 0 || rate_metric {
            return Some(actual);
        }
        let rate = actual.checked_div(Decimal::from(overall.completed_days))?;
        at_pace(actual, rate)
    });
    let bound = |estimate: Decimal| {
        budget_projection
            .map_or(estimate, |budget| {
                if schedule.metric == Metric::Profit
                    && overall.actual.is_some_and(|actual| actual < Decimal::ZERO)
                {
                    estimate.max(budget)
                } else {
                    estimate.min(budget)
                }
            })
            .round_dp(2)
            .normalize()
    };
    let projected = time_projection.map(bound);
    let complete: Vec<_> = intervals
        .iter()
        .filter(|_| schedule.metric.kind() == product_goal::Kind::Count)
        .filter(|interval| interval.days_left == 0 && interval.completed_days > 0)
        .filter_map(|interval| {
            interval
                .actual?
                .checked_div(Decimal::from(interval.completed_days))
        })
        .collect();
    let range = overall
        .actual
        .filter(|_| !rate_metric && complete.len() >= 2)
        .and_then(|actual| {
            let low = at_pace(actual, *complete.iter().min()?)?;
            let high = at_pace(actual, *complete.iter().max()?)?;
            Some((bound(low), bound(high)))
        });
    let gap = projected.and_then(|estimate| schedule.total.checked_sub(estimate));
    let bottleneck = if intervals
        .iter()
        .any(|row| row.status == ForecastIntervalStatus::Missed)
    {
        ForecastBottleneck::MissedInterval
    } else if overall.actual.is_none() {
        ForecastBottleneck::MissingFact
    } else if budget_projection
        .zip(time_projection)
        .is_some_and(|(budget, time)| budget < schedule.total && budget < time)
    {
        ForecastBottleneck::Budget
    } else if gap.is_some_and(|gap| gap > Decimal::ZERO) {
        ForecastBottleneck::Pace
    } else if budget_projection.is_none() && overall.days_left > 0 {
        ForecastBottleneck::MissingBudget
    } else {
        ForecastBottleneck::None
    };
    CurrentForecastEstimate {
        actual: overall.actual,
        target: schedule.total,
        remaining: overall.remaining,
        projected,
        gap,
        days_left: overall.days_left,
        complete_through: overall.complete_through,
        range_low: range.map(|(low, _)| low),
        range_high: range.map(|(_, high)| high),
        comparable_intervals: complete.len(),
        bottleneck,
    }
}

#[cfg(test)]
mod tests {
    use chrono::Datelike;

    use super::*;

    #[test]
    fn current_goal_forecast_uses_only_completed_days_and_budget_ceiling() {
        let day = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let schedule = ForecastGoalSchedule {
            version: 1,
            metric: Metric::Leads,
            mode: Mode::Weekly,
            period: ReportFactPeriod {
                start: day(1),
                end: day(14),
            },
            minimum: 10.into(),
            total: 20.into(),
            interval_days: Some(7),
            intervals: 2,
            budget: None,
        };
        let row = |index, today, fact| {
            progress(
                index + 1,
                schedule.interval(index).unwrap(),
                schedule.minimum,
                today,
                fact,
            )
        };
        let forecast = current_estimate(
            &schedule,
            day(8),
            Some(5.into()),
            Some(30.into()),
            &[row(0, day(8), Some(5.into()))],
        );
        assert_eq!(forecast.actual, Some(5.into()));
        assert_eq!(forecast.projected, Some(10.into()));
        assert_eq!(forecast.gap, Some(10.into()));
        assert_eq!(forecast.remaining, Some(15.into()));
        assert_eq!(forecast.days_left, 7);
        assert_eq!(forecast.complete_through, Some(day(7)));
        assert_eq!(forecast.bottleneck, ForecastBottleneck::MissedInterval);
        assert_eq!(forecast.range_low, None);
        let missing = current_estimate(&schedule, day(8), None, None, &[]);
        assert_eq!(missing.projected, None);
        let zero = current_estimate(&schedule, day(8), Some(Decimal::ZERO), None, &[]);
        assert_eq!(zero.projected, Some(Decimal::ZERO));
        let budget = current_estimate(&schedule, day(8), Some(10.into()), Some(15.into()), &[]);
        assert_eq!(budget.projected, Some(15.into()));
        assert_eq!(budget.bottleneck, ForecastBottleneck::Budget);

        let uneven = current_estimate(
            &schedule,
            day(15),
            Some(20.into()),
            None,
            &[
                row(0, day(15), Some(5.into())),
                row(1, day(15), Some(15.into())),
            ],
        );
        let even = current_estimate(
            &schedule,
            day(15),
            Some(20.into()),
            None,
            &[
                row(0, day(15), Some(10.into())),
                row(1, day(15), Some(10.into())),
            ],
        );
        assert_eq!(uneven.projected, even.projected);
        assert_eq!(uneven.bottleneck, ForecastBottleneck::MissedInterval);
        assert_eq!(even.bottleneck, ForecastBottleneck::None);
        assert_eq!(even.comparable_intervals, 2);

        let three_weeks = ForecastGoalSchedule {
            period: ReportFactPeriod {
                start: day(1),
                end: day(21),
            },
            total: 30.into(),
            intervals: 3,
            ..schedule
        };
        let estimate = current_estimate(
            &three_weeks,
            day(15),
            Some(20.into()),
            Some(100.into()),
            &[
                progress(
                    1,
                    three_weeks.interval(0).unwrap(),
                    10.into(),
                    day(15),
                    Some(5.into()),
                ),
                progress(
                    2,
                    three_weeks.interval(1).unwrap(),
                    10.into(),
                    day(15),
                    Some(15.into()),
                ),
            ],
        );
        assert_eq!(estimate.projected, Some(30.into()));
        assert_eq!(estimate.range_low, Some(25.into()));
        assert_eq!(estimate.range_high, Some(35.into()));
    }

    #[test]
    fn gate6_goal_assessment_keeps_equal_totals_and_weekly_minimums_separate() {
        let date = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let period = ReportFactPeriod {
            start: date(7),
            end: date(20),
        };
        let schedule = ForecastGoalSchedule {
            version: 3,
            metric: Metric::Leads,
            mode: Mode::Weekly,
            period,
            minimum: 10.into(),
            total: 20.into(),
            interval_days: Some(7),
            intervals: 2,
            budget: None,
        };
        let ended = date(21);
        let assess_weeks = |first, second| {
            assess(schedule.clone(), ended, |range| match range.end.day() {
                13 => Some(Decimal::from(first)),
                20 if range == period => Some(Decimal::from(first + second)),
                20 => Some(Decimal::from(second)),
                _ => None,
            })
        };
        let uneven = assess_weeks(5, 15);
        assert_eq!(uneven.total_actual, Some(20.into()));
        assert_eq!(uneven.total_result, ForecastGoalResult::Achieved);
        assert_eq!(uneven.interval_result, ForecastGoalResult::Missed);
        let even = assess_weeks(10, 10);
        assert_eq!(even.total_result, ForecastGoalResult::Achieved);
        assert_eq!(even.interval_result, ForecastGoalResult::Achieved);
        let only_total = assess(schedule.clone(), ended, |range| {
            (range == period).then_some(20.into())
        });
        assert_eq!(only_total.total_result, ForecastGoalResult::Achieved);
        assert_eq!(only_total.interval_result, ForecastGoalResult::Pending);
        assert!(only_total.intervals.iter().all(|row| row.actual.is_none()));

        let open = assess(schedule, date(16), |range| {
            (range.end == date(13)).then_some(5.into())
        });
        assert_eq!(open.interval_result, ForecastGoalResult::Missed);
        assert_eq!(open.total_result, ForecastGoalResult::Pending);
        assert_eq!(
            open.intervals[1].status,
            ForecastIntervalStatus::AwaitingEvidence
        );
    }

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

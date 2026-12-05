//! Gate 0 «Бизнес-цель · Продукт/Услуга»: one business goal per product and its plan for the period.
//! docs/domain/01-gates-0-2.md «Бизнес-цель · Продукт/Услуга».

use chrono::{Days, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::text::{self, TextError};

pub const DESCRIPTION_MAX_CHARS: usize = 2000;

/// «Показатель».
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductGoalMetric)]
pub enum Metric {
    Leads,
    Sales,
    Revenue,
    Profit,
    Roi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Count,
    Money,
    Rate,
}

impl Metric {
    pub const ALL: [Metric; 5] = [
        Metric::Leads,
        Metric::Sales,
        Metric::Revenue,
        Metric::Profit,
        Metric::Roi,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Metric::Leads => "leads",
            Metric::Sales => "sales",
            Metric::Revenue => "revenue",
            Metric::Profit => "profit",
            Metric::Roi => "roi",
        }
    }

    pub fn from_key(key: &str) -> Option<Metric> {
        Metric::ALL.into_iter().find(|m| m.key() == key)
    }

    pub fn kind(self) -> Kind {
        match self {
            Metric::Leads | Metric::Sales => Kind::Count,
            Metric::Revenue | Metric::Profit => Kind::Money,
            Metric::Roi => Kind::Rate,
        }
    }
}

/// «Период оценки».
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductGoalMode)]
pub enum Mode {
    /// «По 7 дней».
    Weekly,
    /// «По датам».
    #[default]
    Range,
}

impl Mode {
    pub fn key(self) -> &'static str {
        match self {
            Mode::Weekly => "weekly",
            Mode::Range => "range",
        }
    }

    pub fn from_key(key: &str) -> Mode {
        if key == "weekly" {
            Mode::Weekly
        } else {
            Mode::Range
        }
    }
}

/// The values kept per metric (`None` = typed before any metric was chosen).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Detail {
    /// The target for the whole period (and always the ROI target).
    pub range: Option<Decimal>,
    /// The target per 7 days.
    pub weekly: Option<Decimal>,
    /// «Условия цели».
    pub description: Option<String>,
    /// «Допустимая стоимость результата, ₽».
    pub allowed_cost: Option<Decimal>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Goal {
    pub metric: Option<Metric>,
    pub mode: Mode,
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
    pub weeks: Option<Decimal>,
    pub budget: Option<Decimal>,
    pub planned_sales: Option<Decimal>,
    /// The current metric's details.
    pub detail: Detail,
}

/// Whether the target is per 7 days: weekly mode for count and money metrics.
pub fn uses_weekly_target(metric: Option<Metric>, mode: Mode) -> bool {
    mode == Mode::Weekly && metric.is_none_or(|m| m.kind() != Kind::Rate)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductGoalField)]
pub enum Field {
    Target,
    End,
    Weeks,
    Budget,
    PlannedSales,
    AllowedCost,
}

/// A plan error («Введите целое число от 1.» …); the UI words it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductGoalProblem)]
pub enum Problem {
    /// «Введите целое число от 1.»
    WholeFromOne,
    /// «Укажите число с точностью до двух знаков.»
    TwoDecimals,
    /// «Укажите дату не раньше начала периода.»
    EndBeforeStart,
    /// «Укажите целое число недель, которое помещается в период расчёта.»
    WeeksDontFit,
    /// «Укажите сумму от 0 ₽ с точностью до копеек.»
    Amount,
}

/// «Заполните: …».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductGoalMissing)]
pub enum Missing {
    Metric,
    Target,
    Start,
    Duration,
    End,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub weekly_target: bool,
    /// The validated target as typed (per week or for the period).
    pub value: Option<Decimal>,
    /// The target for the whole period.
    pub total: Option<Decimal>,
    pub end: Option<NaiveDate>,
    pub errors: Vec<(Field, Problem)>,
    pub missing: Vec<Missing>,
    pub valid: bool,
    /// Nothing missing and no weeks error: «План на период» shows the total.
    pub has_plan: bool,
    /// «Цели по неделям»: (from, to) rows; `weeks_gap` = «…» before the last.
    pub weeks: Vec<(NaiveDate, NaiveDate)>,
    pub weeks_gap: bool,
    /// Count metrics: «до X» per result to stay within the budget.
    pub cost_per_result: Option<Decimal>,
    /// Allowed cost × total, when it exceeds the budget.
    pub budget_need: Option<Decimal>,
}

fn whole_from_one(v: Decimal) -> bool {
    v.fract().is_zero() && v >= Decimal::ONE
}

/// The latest end date legacy accepts.
fn last_day() -> NaiveDate {
    NaiveDate::from_ymd_opt(9999, 12, 31).expect("valid date")
}

/// The largest total `numeric(16,2)` holds.
fn total_limit() -> Decimal {
    Decimal::from(100_000_000_000_000_i64)
}

/// «План на период» from the saved values.
pub fn plan(g: &Goal) -> Plan {
    let kind = g.metric.map(Metric::kind);
    let count = kind == Some(Kind::Count);
    let weekly = g.mode == Mode::Weekly;
    let weekly_target = uses_weekly_target(g.metric, g.mode);
    let raw = if weekly_target {
        g.detail.weekly
    } else {
        g.detail.range
    };
    let value = raw.filter(|v| match kind {
        Some(Kind::Count) => whole_from_one(*v),
        Some(Kind::Rate) => true,
        _ => *v >= Decimal::ZERO,
    });
    let weeks = g.weeks.filter(|w| whole_from_one(*w));
    let weekly_end = match (g.start, weeks) {
        (Some(s), Some(w)) => u64::try_from(w * Decimal::from(7) - Decimal::ONE)
            .ok()
            .and_then(|days| s.checked_add_days(Days::new(days)))
            .filter(|e| *e <= last_day()),
        _ => None,
    };
    let end = if weekly { weekly_end } else { g.end };
    let multiplier = if weekly_target {
        weeks
    } else {
        Some(Decimal::ONE)
    };
    let total = match (value, multiplier) {
        (Some(v), Some(m)) => v.checked_mul(m).filter(|t| t.abs() < total_limit()),
        _ => None,
    };
    let budget = g.budget.filter(|b| *b >= Decimal::ZERO);
    let allowed_cost = g.detail.allowed_cost.filter(|c| *c >= Decimal::ZERO);
    let planned_sales = g.planned_sales.filter(|p| whole_from_one(*p));

    let mut errors = Vec::new();
    if raw.is_some() && value.is_none() {
        let p = if count {
            Problem::WholeFromOne
        } else {
            Problem::TwoDecimals
        };
        errors.push((Field::Target, p));
    }
    if !weekly && matches!((g.start, g.end), (Some(s), Some(e)) if e < s) {
        errors.push((Field::End, Problem::EndBeforeStart));
    }
    if weekly
        && g.weeks.is_some()
        && (weeks.is_none()
            || (g.start.is_some() && end.is_none())
            || (value.is_some() && total.is_none()))
    {
        errors.push((Field::Weeks, Problem::WeeksDontFit));
    }
    if g.budget.is_some() && budget.is_none() {
        errors.push((Field::Budget, Problem::Amount));
    }
    if g.metric != Some(Metric::Sales) && g.planned_sales.is_some() && planned_sales.is_none() {
        errors.push((Field::PlannedSales, Problem::WholeFromOne));
    }
    if g.detail.allowed_cost.is_some() && allowed_cost.is_none() {
        errors.push((Field::AllowedCost, Problem::Amount));
    }

    let mut missing = Vec::new();
    if g.metric.is_none() {
        missing.push(Missing::Metric);
    }
    if total.is_none() {
        missing.push(Missing::Target);
    }
    if g.start.is_none() {
        missing.push(Missing::Start);
    }
    let end_ok = matches!((g.start, end), (Some(s), Some(e)) if e >= s)
        || (g.start.is_none() && end.is_some());
    if !end_ok {
        missing.push(if weekly {
            Missing::Duration
        } else {
            Missing::End
        });
    }
    let valid = missing.is_empty() && errors.is_empty();
    let has_plan = missing.is_empty() && !errors.iter().any(|(f, _)| *f == Field::Weeks);

    let (mut rows, mut gap) = (Vec::new(), false);
    if let (true, true, Some(s), Some(w)) = (has_plan, weekly_target, g.start, weeks) {
        let n = u64::try_from(w).unwrap_or(0);
        let indices: Vec<u64> = if n > 4 {
            gap = true;
            vec![0, 1, n - 1]
        } else {
            (0..n).collect()
        };
        rows = indices
            .into_iter()
            .filter_map(|i| {
                let from = s.checked_add_days(Days::new(i * 7))?;
                Some((from, from.checked_add_days(Days::new(6))?))
            })
            .collect();
    }

    let cost_per_result = match (count && has_plan, budget, total) {
        (true, Some(b), Some(t)) if !t.is_zero() => {
            Some((b * Decimal::from(100) / t).floor() / Decimal::from(100))
        }
        _ => None,
    };
    let budget_need = match (cost_per_result, allowed_cost, total, budget) {
        (Some(_), Some(c), Some(t), Some(b)) => Some(c * t).filter(|need| *need > b),
        _ => None,
    };

    Plan {
        weekly_target,
        value,
        total,
        end,
        errors,
        missing,
        valid,
        has_plan,
        weeks: rows,
        weeks_gap: gap,
        cost_per_result,
        budget_need,
    }
}

/// What cannot be stored: more than two decimals or too large for the column.
#[derive(Debug, PartialEq, Eq)]
pub enum InputError {
    /// A number with more than two decimals or too many digits.
    Number(&'static str),
    Text(TextError),
}

fn storable(v: Option<Decimal>, int_digits: u32) -> bool {
    v.is_none_or(|v| v.normalize().scale() <= 2 && v.abs() < Decimal::from(10_i64.pow(int_digits)))
}

/// Trim the text, check every number fits its column (targets `numeric(16,2)`, the rest `numeric(14,2)`).
pub fn validate(mut g: Goal) -> Result<Goal, InputError> {
    let checks = [
        ("target", g.detail.range, 14),
        ("target", g.detail.weekly, 14),
        ("weeks", g.weeks, 6),
        ("budget", g.budget, 12),
        ("planned_sales", g.planned_sales, 12),
        ("allowed_cost", g.detail.allowed_cost, 12),
    ];
    if let Some((field, ..)) = checks.iter().find(|(_, v, d)| !storable(*v, *d)) {
        return Err(InputError::Number(field));
    }
    g.detail.description =
        text::optional_text(g.detail.description.as_deref(), DESCRIPTION_MAX_CHARS)
            .map_err(InputError::Text)?;
    Ok(g)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn date(s: &str) -> NaiveDate {
        NaiveDate::from_str(s).unwrap()
    }

    fn leads_range() -> Goal {
        Goal {
            metric: Some(Metric::Leads),
            mode: Mode::Range,
            start: Some(date("2026-01-01")),
            end: Some(date("2026-03-31")),
            budget: Some(dec("100000")),
            detail: Detail {
                range: Some(dec("40")),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    /// «Бизнес-цель · Продукт/Услуга»: plan for a date range.
    #[test]
    fn business_goal_plan_range() {
        let p = plan(&leads_range());
        assert!(p.valid && p.has_plan);
        assert_eq!(p.total, Some(dec("40")));
        assert_eq!(p.end, Some(date("2026-03-31")));
        assert!(p.weeks.is_empty());
        // ⌊100000·100 / 40⌋ / 100.
        assert_eq!(p.cost_per_result, Some(dec("2500")));
        assert_eq!(p.budget_need, None);

        let mut g = leads_range();
        g.budget = Some(dec("1000"));
        g.detail.range = Some(dec("3"));
        assert_eq!(plan(&g).cost_per_result, Some(dec("333.33")));
        g.detail.allowed_cost = Some(dec("500"));
        assert_eq!(plan(&g).budget_need, Some(dec("1500")));
        g.detail.allowed_cost = Some(dec("300"));
        assert_eq!(plan(&g).budget_need, None);
    }

    /// «Бизнес-цель · Продукт/Услуга»: weekly target × weeks, end and week rows.
    #[test]
    fn business_goal_plan_weekly() {
        let mut g = leads_range();
        g.mode = Mode::Weekly;
        g.weeks = Some(dec("6"));
        g.detail.weekly = Some(dec("5"));
        let p = plan(&g);
        assert!(p.valid && p.weekly_target);
        assert_eq!(p.total, Some(dec("30")));
        assert_eq!(p.end, Some(date("2026-02-11")));
        assert!(p.weeks_gap);
        assert_eq!(
            p.weeks,
            vec![
                (date("2026-01-01"), date("2026-01-07")),
                (date("2026-01-08"), date("2026-01-14")),
                (date("2026-02-05"), date("2026-02-11")),
            ]
        );
        g.weeks = Some(dec("2"));
        let p = plan(&g);
        assert_eq!((p.weeks.len(), p.weeks_gap), (2, false));

        // ROI is always a period target.
        g.metric = Some(Metric::Roi);
        g.detail = Detail {
            range: Some(dec("-12.5")),
            ..Default::default()
        };
        let p = plan(&g);
        assert!(!p.weekly_target && p.valid);
        assert_eq!(p.total, Some(dec("-12.5")));
        assert_eq!(p.cost_per_result, None);
    }

    /// «Бизнес-цель · Продукт/Услуга»: errors and missing fields.
    #[test]
    fn business_goal_plan_errors() {
        let p = plan(&Goal::default());
        assert_eq!(
            p.missing,
            vec![
                Missing::Metric,
                Missing::Target,
                Missing::Start,
                Missing::End
            ]
        );
        assert!(!p.valid && !p.has_plan);

        let mut g = leads_range();
        g.detail.range = Some(dec("1.5"));
        g.end = Some(date("2025-12-01"));
        g.budget = Some(dec("-1"));
        g.planned_sales = Some(dec("0"));
        g.detail.allowed_cost = Some(dec("-3"));
        let p = plan(&g);
        assert_eq!(
            p.errors,
            vec![
                (Field::Target, Problem::WholeFromOne),
                (Field::End, Problem::EndBeforeStart),
                (Field::Budget, Problem::Amount),
                (Field::PlannedSales, Problem::WholeFromOne),
                (Field::AllowedCost, Problem::Amount),
            ]
        );
        assert_eq!(p.missing, vec![Missing::Target, Missing::End]);

        g.metric = Some(Metric::Revenue);
        g.detail.range = Some(dec("-1"));
        assert_eq!(plan(&g).errors[0], (Field::Target, Problem::TwoDecimals));

        // Weeks: a fraction, or a period past 9999-12-31.
        let mut g = leads_range();
        g.mode = Mode::Weekly;
        g.detail.weekly = Some(dec("5"));
        g.weeks = Some(dec("1.5"));
        let p = plan(&g);
        assert_eq!(p.errors, vec![(Field::Weeks, Problem::WeeksDontFit)]);
        assert_eq!(p.missing, vec![Missing::Target, Missing::Duration]);
        assert!(!p.has_plan);
        g.start = Some(date("9999-12-01"));
        g.weeks = Some(dec("10"));
        assert_eq!(plan(&g).errors, vec![(Field::Weeks, Problem::WeeksDontFit)]);

        // Planned sales are not checked for «Продажи».
        let mut g = leads_range();
        g.metric = Some(Metric::Sales);
        g.planned_sales = Some(dec("0"));
        assert!(plan(&g).valid);
    }

    /// «Бизнес-цель · Продукт/Услуга»: storage limits.
    #[test]
    fn business_goal_input_limits() {
        let mut g = leads_range();
        g.detail.description = Some("  Заявка с сайта  ".into());
        assert_eq!(
            validate(g.clone()).unwrap().detail.description.as_deref(),
            Some("Заявка с сайта")
        );
        g.budget = Some(dec("10.005"));
        assert_eq!(validate(g.clone()), Err(InputError::Number("budget")));
        g.budget = None;
        g.detail.range = Some(dec("100000000000000"));
        assert_eq!(validate(g.clone()), Err(InputError::Number("target")));
        g.detail.range = None;
        g.detail.description = Some("я".repeat(2001));
        assert!(matches!(validate(g), Err(InputError::Text(_))));
        assert!(uses_weekly_target(None, Mode::Weekly));
        assert!(!uses_weekly_target(Some(Metric::Roi), Mode::Weekly));
        assert_eq!(Metric::from_key("roi"), Some(Metric::Roi));
        assert_eq!(Mode::from_key("weekly").key(), "weekly");
    }
}

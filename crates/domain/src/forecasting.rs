//! Gate 5 «Стратегия и прогнозирование» · Компания: «Цель и период» and «Исходные показатели»
//! (docs/domain/02-gates-3-5.md «Цель и период · Исходные показатели (live 2.3.526)»).
//!
//! The forecast period is its own setting (not the passport's): a change date and a duration 7/14/28/«Своя»
//! with no default; the baseline is the `n` days right before the change day and the forecast period the `n`
//! days right after it. The period maths is the passport's ([`crate::passport_metrics`]).

use chrono::NaiveDate;
use regex::Regex;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use utoipa::ToSchema;

use crate::goal::{GoalFields, Metric};
use crate::passport_metrics::{self as periods, PeriodLength, Timing};

/// The stored forecast period of a scope. Nothing is chosen until the user picks a duration.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = ForecastPeriodSettings)]
pub struct Settings {
    /// «Дата изменений», as entered.
    pub change: String,
    /// «Длительность»; `None` until a button is pressed.
    pub duration: Option<PeriodLength>,
    /// «Дней» of «Своя», as typed.
    pub custom: String,
}

/// What a period control changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ForecastPeriodKey)]
pub enum Key {
    Change,
    Duration,
    Custom,
}

/// Applies one control; the other values are kept (switching to «Своя» keeps the typed number).
pub fn apply(settings: &Settings, key: Key, value: &str) -> Settings {
    let mut next = settings.clone();
    match key {
        Key::Change => next.change = value.to_owned(),
        Key::Duration => {
            if let Some(d) = PeriodLength::parse(value) {
                next.duration = Some(d);
            }
        }
        Key::Custom => next.custom = value.to_owned(),
    }
    next
}

/// The baseline and forecast windows: always the automatic ones around the change day.
pub fn timing(s: &Settings, today: NaiveDate) -> Timing {
    let Some(duration) = s.duration else {
        return Timing {
            n: 0,
            elapsed: 0,
            remaining: 0,
            before: None,
            after: None,
            planned: false,
            status: periods::Status::NotConfigured,
            why: Some(periods::Why::Days),
        };
    };
    let base = periods::Settings {
        change: s.change.clone(),
        duration,
        custom: s.custom.clone(),
        from: String::new(),
        after: String::new(),
    };
    periods::plan(&periods::apply(&base, periods::Key::Auto, ""), today)
}

static CPL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?-u:\b)cpl(?-u:\b)|цена\s*(заявк|лид)|стоимост.*(заявк|лид)").unwrap()
});
static CPA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)cpa(?-u:\b)|стоимост.*(продаж|клиент|заказ)").unwrap());
static ROI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"окуп|(?-u:\b)roi(?-u:\b)").unwrap());

/// The goal metric named in a free-text description (legacy `g8MetricFromText`), first match wins.
pub fn metric_from_text(text: &str) -> Option<Metric> {
    let t = text.trim().to_lowercase();
    if CPL.is_match(&t) {
        Some(Metric::Cpl)
    } else if CPA.is_match(&t) {
        Some(Metric::Cpa)
    } else if ROI.is_match(&t) {
        Some(Metric::Roi)
    } else if t.contains("прибыл") {
        Some(Metric::Profit)
    } else if t.contains("выруч") {
        Some(Metric::Revenue)
    } else if ["продаж", "заказ", "покуп"].iter().any(|w| t.contains(w)) {
        Some(Metric::Sales)
    } else if ["заяв", "лид", "обращен", "звон"]
        .iter()
        .any(|w| t.contains(w))
    {
        Some(Metric::Leads)
    } else {
        None
    }
}

/// What the goal still needs for the check («Для проверки достижения цели укажите …»).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ForecastGoalGap)]
pub enum GoalGap {
    /// «показатель».
    Metric,
    /// «целевое значение».
    Target,
    /// «срок до <конец периода прогноза>».
    Deadline,
}

/// The company goal as Gate 5 reads it: the primary active goal of Gate 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalView {
    /// The goal's metric, or the one its description names.
    pub metric: Option<Metric>,
    pub target: Option<Decimal>,
    pub deadline: Option<NaiveDate>,
    /// A metric and a target value: «Данные GURU», else «Цель не подтверждена».
    pub valid: bool,
    /// Valid, the period is set, the deadline is the last forecast day and not past.
    pub current: bool,
    /// «Целевой показатель»: the target only while the goal is current.
    pub target_readout: Option<Decimal>,
    /// «Желаемый CPL, ₽»: the allowed cost of a lead goal.
    pub desired_cpl: Option<Decimal>,
    pub missing: Vec<GoalGap>,
}

/// Reads the primary goal (`None`: no active goal) against the forecast period.
pub fn goal(primary: Option<&GoalFields>, timing: &Timing, today: NaiveDate) -> GoalView {
    let empty = GoalFields::default();
    let g = primary.unwrap_or(&empty);
    let metric = g
        .metric
        .or_else(|| g.description.as_deref().and_then(metric_from_text));
    let valid = metric.is_some() && g.target_value.is_some();
    let last = timing
        .after
        .as_ref()
        .filter(|_| timing.planned)
        .and_then(|r| periods::date(&r.end));
    let current = valid && last.is_some() && g.deadline == last && last.is_some_and(|d| d >= today);
    let mut missing = Vec::new();
    if metric.is_none() {
        missing.push(GoalGap::Metric);
    }
    if g.target_value.is_none() {
        missing.push(GoalGap::Target);
    }
    if last.is_some() && g.deadline != last {
        missing.push(GoalGap::Deadline);
    }
    GoalView {
        metric,
        target: g.target_value,
        deadline: g.deadline,
        valid,
        current,
        target_readout: g.target_value.filter(|_| current),
        desired_cpl: g.allowed_cost.filter(|_| metric == Some(Metric::Leads)),
        missing,
    }
}

/// «Бюджет на период, ₽» of the company: the sum of every product's approved budget for the exact period;
/// none when the period is not set, there are no products or any product has none.
pub fn company_budget(planned: bool, products: &[Option<Decimal>]) -> Option<Decimal> {
    if !planned || products.is_empty() {
        return None;
    }
    products.iter().copied().sum::<Option<Decimal>>()
}

/// The product's business goal as the forecast reads it (legacy `g8ProductGoalV4` over `g5DirectGoalSnapshot`): Gate 0
/// «Бизнес-цель · Продукт/Услуга» is saved as a goal only while its plan is valid, so a draft is no goal. The target
/// is the plan total, the deadline the plan's last day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductGoal {
    pub fields: GoalFields,
    /// «Начало периода».
    pub start: Option<NaiveDate>,
}

pub fn product_goal(g: &crate::product_goal::Goal) -> Option<ProductGoal> {
    use crate::product_goal::Metric as P;
    let plan = crate::product_goal::plan(g);
    if !plan.valid {
        return None;
    }
    let metric = g.metric.map(|m| match m {
        P::Leads => Metric::Leads,
        P::Sales => Metric::Sales,
        P::Revenue => Metric::Revenue,
        P::Profit => Metric::Profit,
        P::Roi => Metric::Roi,
    });
    Some(ProductGoal {
        fields: GoalFields {
            description: g.detail.description.clone(),
            metric,
            target_value: plan.total,
            deadline: plan.end,
            budget: g.budget,
            allowed_cost: g.detail.allowed_cost,
        },
        start: g.start,
    })
}

/// «Бюджет на период, ₽» of one product (legacy `gsfV14Product` `goalBudget`): the goal's budget when the goal is
/// current and its period starts on the first forecast day (no signed campaign plan is ported).
pub fn product_budget(
    goal: &GoalView,
    product: Option<&ProductGoal>,
    timing: &Timing,
) -> Option<Decimal> {
    let first = timing
        .after
        .as_ref()
        .filter(|_| timing.planned)
        .and_then(|r| periods::date(&r.start));
    let p = product?;
    (goal.current && first.is_some() && p.start == first)
        .then_some(p.fields.budget)
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::passport_metrics::{Status, Why};

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    fn set(change: &str, duration: Option<&str>, custom: &str) -> Settings {
        Settings {
            change: change.into(),
            duration: duration.and_then(PeriodLength::parse),
            custom: custom.into(),
        }
    }

    /// 02 «Цель и период»: no duration is chosen by default; the windows sit around the change day.
    #[test]
    fn goal_and_period_windows() {
        let today = d("2026-12-06");
        let t = timing(&Settings::default(), today);
        assert_eq!(
            (t.why, t.status, t.n),
            (Some(Why::Days), Status::NotConfigured, 0)
        );
        // A duration without a date asks for the date.
        assert_eq!(
            timing(&set("", Some("7"), ""), today).why,
            Some(Why::Change)
        );
        // «Своя» with nothing typed (or out of 1–550) asks for the days.
        assert_eq!(
            timing(&set("2026-12-10", Some("custom"), ""), today).why,
            Some(Why::Days)
        );
        assert_eq!(
            timing(&set("2026-12-10", Some("custom"), "551"), today).why,
            Some(Why::Days)
        );
        assert_eq!(
            timing(&set("2026-12-10", Some("custom"), "2.5"), today).why,
            Some(Why::Days)
        );
        let t = timing(&set("2026-12-10", Some("7"), ""), today);
        assert!(t.planned);
        assert_eq!(t.before.as_ref().unwrap().start, "2026-12-03");
        assert_eq!(t.before.as_ref().unwrap().end, "2026-12-09");
        assert_eq!(t.after.as_ref().unwrap().start, "2026-12-11");
        assert_eq!(t.after.as_ref().unwrap().end, "2026-12-17");
        assert_eq!((t.elapsed, t.status), (0, Status::AwaitingStart));
        let t = timing(&set("2026-12-01", Some("custom"), "10"), today);
        assert_eq!((t.n, t.elapsed, t.status), (10, 4, Status::Preliminary));
        let t = timing(&set("2026-11-01", Some("14"), ""), today);
        assert_eq!((t.elapsed, t.status), (14, Status::AwaitingStatistics));
    }

    /// 02 «Цель и период»: a control changes only its own value.
    #[test]
    fn goal_and_period_apply() {
        let s = apply(&Settings::default(), Key::Duration, "7");
        assert_eq!(s.duration, Some(PeriodLength::D7));
        let s = apply(&s, Key::Custom, "30");
        let s = apply(&s, Key::Duration, "custom");
        assert_eq!(
            (s.duration, s.custom.as_str()),
            (Some(PeriodLength::Custom), "30")
        );
        assert_eq!(apply(&s, Key::Duration, "9"), s);
        assert_eq!(apply(&s, Key::Change, "2026-12-10").change, "2026-12-10");
    }

    /// 02 «Цель и период»: the metric a description names (legacy `g8MetricFromText`).
    #[test]
    fn goal_and_period_metric_from_text() {
        assert_eq!(metric_from_text("Снизить CPL до 900"), Some(Metric::Cpl));
        assert_eq!(metric_from_text("Цена лида не выше 500"), Some(Metric::Cpl));
        assert_eq!(metric_from_text("Стоимость продажи"), Some(Metric::Cpa));
        assert_eq!(metric_from_text("окупаемость рекламы"), Some(Metric::Roi));
        assert_eq!(metric_from_text("Прибыль 1 млн"), Some(Metric::Profit));
        assert_eq!(metric_from_text("выручка"), Some(Metric::Revenue));
        assert_eq!(metric_from_text("100 заказов"), Some(Metric::Sales));
        assert_eq!(metric_from_text("155 заявок"), Some(Metric::Leads));
        assert_eq!(metric_from_text("Больше звонков"), Some(Metric::Leads));
        assert_eq!(metric_from_text("Расти"), None);
        // A Latin word containing «cpl» is not CPL.
        assert_eq!(metric_from_text("xcplx"), None);
    }

    /// 02 «Цель и период»: which goal is confirmed and current.
    #[test]
    fn goal_and_period_goal() {
        let today = d("2026-12-06");
        let none = timing(&Settings::default(), today);
        let g = goal(None, &none, today);
        assert!(!g.valid && !g.current);
        assert_eq!(g.missing, vec![GoalGap::Metric, GoalGap::Target]);

        let mut fields = GoalFields {
            description: Some("155 заявок".into()),
            target_value: Some(Decimal::from(155)),
            deadline: Some(d("2026-12-17")),
            allowed_cost: Some(Decimal::from(900)),
            ..Default::default()
        };
        let g = goal(Some(&fields), &none, today);
        assert_eq!(
            (g.metric, g.valid, g.current),
            (Some(Metric::Leads), true, false)
        );
        assert_eq!(
            (g.target_readout, g.desired_cpl),
            (None, Some(Decimal::from(900)))
        );
        assert!(g.missing.is_empty());

        let week = timing(&set("2026-12-10", Some("7"), ""), today);
        let g = goal(Some(&fields), &week, today);
        assert!(g.current);
        assert_eq!(g.target_readout, Some(Decimal::from(155)));

        fields.deadline = Some(d("2026-12-31"));
        let g = goal(Some(&fields), &week, today);
        assert!(!g.current);
        assert_eq!(g.missing, vec![GoalGap::Deadline]);

        // A past forecast period is not current.
        let past = timing(&set("2026-11-01", Some("7"), ""), today);
        fields.deadline = Some(d("2026-11-08"));
        assert!(!goal(Some(&fields), &past, today).current);

        fields.metric = Some(Metric::Sales);
        assert_eq!(goal(Some(&fields), &week, today).desired_cpl, None);
    }

    /// 02 «Исходные показатели»: the company budget sums the products' budgets of the exact period.
    #[test]
    fn source_figures_company_budget() {
        let a = Some(Decimal::from(100));
        let b = Some(Decimal::from(50));
        assert_eq!(company_budget(true, &[a, b]), Some(Decimal::from(150)));
        assert_eq!(company_budget(true, &[a, None]), None);
        assert_eq!(company_budget(true, &[]), None);
        assert_eq!(company_budget(false, &[a]), None);
    }

    /// 02 «Исходные показатели»: a product's budget needs a current goal starting with the forecast period.
    #[test]
    fn source_figures_product_budget() {
        use crate::product_goal::{Detail, Goal, Metric as P, Mode};
        let today = d("2026-12-06");
        let week = timing(&set("2026-12-10", Some("7"), ""), today);
        let mut g = Goal {
            metric: Some(P::Leads),
            mode: Mode::Range,
            start: Some(d("2026-12-11")),
            end: Some(d("2026-12-17")),
            budget: Some(Decimal::from(5000)),
            detail: Detail {
                range: Some(Decimal::from(40)),
                allowed_cost: Some(Decimal::from(300)),
                ..Default::default()
            },
            ..Default::default()
        };
        let p = product_goal(&g).unwrap();
        assert_eq!(p.fields.metric, Some(Metric::Leads));
        assert_eq!(p.fields.target_value, Some(Decimal::from(40)));
        assert_eq!(p.fields.deadline, Some(d("2026-12-17")));
        let view = goal(Some(&p.fields), &week, today);
        assert!(view.current);
        assert_eq!(view.desired_cpl, Some(Decimal::from(300)));
        assert_eq!(
            product_budget(&view, Some(&p), &week),
            Some(Decimal::from(5000))
        );
        // Another start, another period or no goal: no budget.
        g.start = Some(d("2026-12-10"));
        let p = product_goal(&g).unwrap();
        assert_eq!(
            product_budget(&goal(Some(&p.fields), &week, today), Some(&p), &week),
            None
        );
        let none = timing(&Settings::default(), today);
        assert_eq!(
            product_budget(&goal(Some(&p.fields), &none, today), Some(&p), &none),
            None
        );
        assert_eq!(product_budget(&goal(None, &week, today), None, &week), None);
        // A draft (no valid plan) is no goal.
        g.detail.range = None;
        assert_eq!(product_goal(&g), None);
    }
}

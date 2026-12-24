//! Gate 5 «Стратегия и прогнозирование»: «После корректировок · совместная модель» inside «Рекомендации Aladdin»
//! and the per-stage «После корректировок · Изменение» rail of «Маркетинговая воронка 5A»
//! (docs/domain/02-gates-3-5.md «После корректировок · совместная модель (live 2.3.526)»).
//!
//! The joint model is the forecast of the period after a supported correction. The only supported correction is a
//! budget ceiling of one product (legacy `gsfV14Product` `correction`): the product goal for the exact forecast
//! period allows less than the plan budget, so the period is re-projected at the goal's budget with the measured
//! efficiency of the baseline (legacy `g8ComputeV3`). The company has no correction of its own (legacy reads it only
//! for a product), and any other «Изменить» recommendation makes the model empty: an unmeasured change cannot be
//! called a joint result. Confirming a recommendation or «Сброс подтверждений» does not change the model.
//!
//! Every value is `f64`: ratios of measured sums have no exact decimal form; the values are shown rounded.

use rust_decimal::prelude::ToPrimitive;
use serde::Serialize;
use utoipa::ToSchema;

use crate::forecasting::GoalView;
use crate::forecasting_funnel::{Metric as FunnelMetric, Stage};
use crate::goal::Metric as GoalMetric;

/// The measured efficiency of the baseline period (legacy `gsfV14Product` `parameters`); `None` = not measured.
/// Rates are percentages (`click_to_lead` 2.5 = 2.5 %).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Parameters {
    pub cpc: Option<f64>,
    pub ctr: Option<f64>,
    pub click_to_lead: Option<f64>,
    pub lead_to_sale: Option<f64>,
    pub click_to_sale: Option<f64>,
    pub cpl: Option<f64>,
    pub cpa: Option<f64>,
    pub average_check: Option<f64>,
    /// «Маржа», %.
    pub margin: Option<f64>,
}

/// The measured part of the forecast period (the completed days); `None` per metric = not measured.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Actual {
    pub spend: Option<f64>,
    pub clicks: Option<f64>,
    pub leads: Option<f64>,
    pub sales: Option<f64>,
    pub revenue: Option<f64>,
}

/// Where the forecast period stands on the control day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    /// The control day is inside the period.
    pub current: bool,
    /// At least one day of the period has passed.
    pub completed: bool,
}

/// The metrics of one forecast (the KPI and the 5A rails); `None` = «Недостаточно данных».
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Values {
    pub impressions: Option<f64>,
    pub spend: Option<f64>,
    pub clicks: Option<f64>,
    pub cpc: Option<f64>,
    pub ctr: Option<f64>,
    pub leads: Option<f64>,
    pub click_to_lead: Option<f64>,
    pub cpl: Option<f64>,
    pub sales: Option<f64>,
    pub cpa: Option<f64>,
    pub revenue: Option<f64>,
    pub profit: Option<f64>,
    pub roi: Option<f64>,
}

impl Values {
    /// The value of a «Показатели» metric. Referral and repeat sales have no model.
    pub fn funnel(&self, metric: FunnelMetric) -> Option<f64> {
        use FunnelMetric as M;
        match metric {
            M::Impressions => self.impressions,
            M::Spend => self.spend,
            M::Clicks => self.clicks,
            M::Cpc => self.cpc,
            M::Ctr => self.ctr,
            M::Leads => self.leads,
            M::ClickToLead => self.click_to_lead,
            M::Cpl => self.cpl,
            M::Sales => self.sales,
            M::Cpa => self.cpa,
            M::Revenue => self.revenue,
            M::Profit => self.profit,
            M::Referrals | M::RepeatSales => None,
        }
    }

    /// The value of a goal metric.
    pub fn goal(&self, metric: GoalMetric) -> Option<f64> {
        match metric {
            GoalMetric::Leads => self.leads,
            GoalMetric::Sales => self.sales,
            GoalMetric::Revenue => self.revenue,
            GoalMetric::Profit => self.profit,
            GoalMetric::Cpl => self.cpl,
            GoalMetric::Cpa => self.cpa,
            GoalMetric::Roi => self.roi,
        }
    }
}

/// `a / b · scale` when both are measured and `b > 0` (legacy `gsfV14Ratio`).
fn ratio(a: Option<f64>, b: Option<f64>, scale: f64) -> Option<f64> {
    match (a, b) {
        (Some(a), Some(b)) if b > 0.0 => Some(a / b * scale),
        _ => None,
    }
}

fn positive(v: Option<f64>) -> Option<f64> {
    v.filter(|v| *v > 0.0)
}

/// The projection of a forecast period that has not ended at `budget` (legacy `g8ComputeV3` before the period end):
/// the spend still to come is the budget, less what the completed days spent; clicks = spend ÷ CPC; leads = spend ÷
/// CPL, else clicks × click → lead; sales = spend ÷ CPA, else leads × lead → sale, else clicks × click → sale;
/// revenue = sales × average check; the measured completed days are added; CPL / CPA over the total spend; profit =
/// revenue × margin − spend; ROI = profit ÷ spend.
pub fn project(p: &Parameters, budget: Option<f64>, actual: Option<&Actual>, w: Window) -> Values {
    let measured = actual.copied().unwrap_or_default();
    let has_actual = actual.is_some();
    let actual_spend = measured.spend.unwrap_or(0.0);
    let future = match budget {
        _ if w.current && has_actual && measured.spend.is_none() => None,
        Some(b) if w.current => Some((b - actual_spend).max(0.0)),
        b => b,
    };
    let mut v = Values::default();
    if let Some(f) = future {
        let zero = f == 0.0;
        v.clicks = if zero {
            Some(0.0)
        } else {
            positive(p.cpc).map(|cpc| f / cpc)
        };
        v.leads = if zero {
            Some(0.0)
        } else if let Some(cpl) = positive(p.cpl) {
            Some(f / cpl)
        } else {
            v.clicks.zip(p.click_to_lead).map(|(c, r)| c * r / 100.0)
        };
        v.sales = if zero {
            Some(0.0)
        } else if let Some(cpa) = positive(p.cpa) {
            Some(f / cpa)
        } else if let Some(s) = v.leads.zip(p.lead_to_sale).map(|(l, r)| l * r / 100.0) {
            Some(s)
        } else {
            v.clicks.zip(p.click_to_sale).map(|(c, r)| c * r / 100.0)
        };
        v.revenue = v.sales.zip(p.average_check).map(|(s, a)| s * a);
    }
    // A partly measured period is not an observed zero, and a known fact cannot replace an unknown forecast.
    let add = |value: Option<f64>, fact: Option<f64>| match fact {
        None if w.current && has_actual => None,
        None => value,
        Some(fact) => value.map(|v| v + fact),
    };
    v.clicks = add(v.clicks, measured.clicks);
    v.leads = add(v.leads, measured.leads);
    v.sales = add(v.sales, measured.sales);
    v.revenue = add(v.revenue, measured.revenue);
    v.spend = future.map(|f| f + actual_spend);
    v.cpl = ratio(v.spend, v.leads, 1.0);
    v.cpa = ratio(v.spend, v.sales, 1.0);
    if let (Some(revenue), Some(spend), Some(margin)) = (v.revenue, v.spend, p.margin) {
        let profit = revenue * margin / 100.0 - spend;
        v.profit = Some(profit);
        v.roi = (spend > 0.0).then_some(profit / spend * 100.0);
    }
    // The funnel rails: impressions from the baseline CTR while no day is measured, then the rates.
    if !w.completed {
        v.impressions = ratio(v.clicks, positive(p.ctr), 100.0);
    }
    v.ctr = ratio(v.clicks, v.impressions, 100.0);
    v.cpc = ratio(v.spend, v.clicks, 1.0);
    v.click_to_lead = ratio(v.leads, v.clicks, 100.0);
    v
}

/// What the budget correction of one product reads (legacy `gsfV14Product`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CorrectionInput {
    /// The forecast period has ended.
    pub past: bool,
    /// The product forecast has a reason it cannot be computed (no comparable baseline, no fact for the completed
    /// days, no approved budget, several campaigns …).
    pub blocked: bool,
    /// The budget of the product goal set for exactly the forecast period (`None` otherwise).
    pub goal_budget: Option<f64>,
    /// The approved plan budget of the period.
    pub plan_budget: Option<f64>,
    pub completed: bool,
    /// The spend measured over the completed days.
    pub actual_spend: Option<f64>,
}

/// The adjusted budget, when a correction is supported: the period has not ended, the forecast can be computed, the
/// goal of the exact period allows less than the plan, and (once days have passed) the measured spend has not yet
/// exceeded the goal's budget. A budget ceiling is a correction only within the same horizon.
pub fn budget_correction(c: &CorrectionInput) -> Option<f64> {
    let goal = c.goal_budget?;
    let plan = c.plan_budget?;
    let within = !c.completed || c.actual_spend.is_some_and(|spent| goal >= spent);
    (!c.past && !c.blocked && goal < plan && within).then_some(goal)
}

/// The joint model: the projection at the corrected budget, unless another «Изменить» recommendation is open (a
/// diagnostic is not an implemented intervention).
pub fn joint(correction: Option<Values>, other_change: bool) -> Option<Values> {
    correction.filter(|_| !other_change)
}

/// How a value reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = AdjustedUnit)]
pub enum Unit {
    Count,
    /// « ₽».
    Rub,
    /// «%»; a change reads «п. п.».
    Percent,
}

pub fn funnel_unit(metric: FunnelMetric) -> Unit {
    use FunnelMetric as M;
    match metric {
        M::Spend | M::Cpc | M::Cpl | M::Cpa | M::Revenue | M::Profit => Unit::Rub,
        M::Ctr | M::ClickToLead => Unit::Percent,
        _ => Unit::Count,
    }
}

pub fn goal_unit(metric: GoalMetric) -> Unit {
    match metric {
        GoalMetric::Leads | GoalMetric::Sales => Unit::Count,
        GoalMetric::Roi => Unit::Percent,
        _ => Unit::Rub,
    }
}

/// «Изменение» = after − before (legacy `gsfV14Delta`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = AdjustedChange)]
pub enum Change {
    /// «—»: either side is not measured.
    Unknown,
    /// «Без изменений».
    Same,
    /// The signed difference («+», percentages in «п. п.»).
    Delta { value: f64 },
}

pub fn change(after: Option<f64>, before: Option<f64>) -> Change {
    match (after, before) {
        (Some(a), Some(b)) if (a - b).abs() < 1e-8 => Change::Same,
        (Some(a), Some(b)) => Change::Delta { value: a - b },
        _ => Change::Unknown,
    }
}

/// The status pill of the joint model (legacy `gsfV14Command` `total(true)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = AdjustedStatus)]
pub enum Status {
    /// «Недостаточно данных».
    NoData,
    /// «Фактический результат».
    Actual,
    /// «Цель не подтверждена на этот период».
    GoalNotCurrent,
    /// «Цель достижима по расчёту».
    Reachable,
    /// «Ниже цели».
    Below,
}

/// The goal is reached: CPL / CPA at most the target, the others at least.
pub fn reached(metric: GoalMetric, value: f64, target: f64) -> bool {
    match metric {
        GoalMetric::Cpl | GoalMetric::Cpa => value <= target,
        _ => value >= target,
    }
}

/// A metric of a stage rail.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, ToSchema)]
#[schema(as = AdjustedRow)]
pub struct Row {
    pub metric: FunnelMetric,
    pub unit: Unit,
    /// `None` = «Недостаточно данных».
    pub value: Option<f64>,
    pub change: Change,
}

/// «После корректировок · Изменение» of one 5A stage.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[schema(as = AdjustedStage)]
pub struct StageRail {
    pub stage: Stage,
    pub rows: Vec<Row>,
    /// A metric is unmeasured: «Для оценки изменения нужен измеренный эффект корректировки.» + «Открыть источник».
    pub missing: bool,
}

/// «После корректировок · совместная модель» and the stage rails.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[schema(as = AdjustedForecast)]
pub struct View {
    pub status: Status,
    /// The goal metric after the correction; `None` = «Недостаточно данных» (and the note «Численный эффект
    /// появится при подтверждённом изменении бюджета и измеренной эффективности.» + the next guidance link).
    pub value: Option<f64>,
    pub unit: Unit,
    /// The note when the value is measured: after − before of the goal metric.
    pub change: Change,
    /// The corrected budget of the period.
    pub budget: Option<f64>,
    pub stages: Vec<StageRail>,
}

/// Builds the view. `after` is the joint model (`None` = empty), `before` the current forecast's values, `past`
/// whether the forecast period has ended.
pub fn view(
    after: Option<&Values>,
    before: &Values,
    goal: &GoalView,
    past: bool,
    budget: Option<f64>,
) -> View {
    let empty = Values::default();
    let a = after.unwrap_or(&empty);
    let value = goal.metric.and_then(|m| a.goal(m));
    let target = goal.target.and_then(|t| t.to_f64());
    let status = match (value, goal.metric) {
        (None, _) | (_, None) => Status::NoData,
        _ if past => Status::Actual,
        _ if !goal.current => Status::GoalNotCurrent,
        (Some(v), Some(m)) => match target {
            Some(t) if reached(m, v, t) => Status::Reachable,
            _ => Status::Below,
        },
    };
    let stages = Stage::ALL
        .iter()
        .map(|&stage| {
            let rows: Vec<Row> = stage
                .metrics()
                .iter()
                .map(|&metric| Row {
                    metric,
                    unit: funnel_unit(metric),
                    value: a.funnel(metric),
                    change: change(a.funnel(metric), before.funnel(metric)),
                })
                .collect();
            StageRail {
                stage,
                missing: rows.iter().any(|r| r.value.is_none()),
                rows,
            }
        })
        .collect();
    View {
        status,
        value,
        unit: goal.metric.map_or(Unit::Count, goal_unit),
        change: change(value, goal.metric.and_then(|m| before.goal(m))),
        budget: after.and(budget),
        stages,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;

    fn close(a: Option<f64>, b: f64) {
        let a = a.expect("value");
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }

    fn params() -> Parameters {
        Parameters {
            cpc: Some(50.0),
            ctr: Some(4.0),
            click_to_lead: Some(5.0),
            lead_to_sale: Some(20.0),
            average_check: Some(3000.0),
            margin: Some(40.0),
            ..Default::default()
        }
    }

    const AHEAD: Window = Window {
        current: false,
        completed: false,
    };

    fn goal(metric: GoalMetric, target: i64, current: bool) -> GoalView {
        GoalView {
            metric: Some(metric),
            target: Some(Decimal::from(target)),
            deadline: None,
            valid: true,
            current,
            target_readout: None,
            desired_cpl: None,
            missing: vec![],
        }
    }

    /// 02 «После корректировок · совместная модель»: the period ahead is projected at the budget through the chain
    /// CPC → click → lead → sale → average check; profit = revenue × margin − spend.
    #[test]
    fn adjusted_projection_before_the_period() {
        let v = project(&params(), Some(10_000.0), None, AHEAD);
        close(v.spend, 10_000.0);
        close(v.clicks, 200.0);
        close(v.impressions, 5000.0);
        close(v.ctr, 4.0);
        close(v.cpc, 50.0);
        close(v.leads, 10.0);
        close(v.click_to_lead, 5.0);
        close(v.cpl, 1000.0);
        close(v.sales, 2.0);
        close(v.cpa, 5000.0);
        close(v.revenue, 6000.0);
        close(v.profit, -7600.0);
        close(v.roi, -76.0);
        // A measured CPL / CPA take precedence over the conversion chain.
        let p = Parameters {
            cpl: Some(500.0),
            cpa: Some(2500.0),
            ..params()
        };
        let v = project(&p, Some(10_000.0), None, AHEAD);
        close(v.leads, 20.0);
        close(v.sales, 4.0);
        // Without a CPC there are no clicks, so no click-based chain and no impressions.
        let v = project(&Parameters::default(), Some(10_000.0), None, AHEAD);
        assert_eq!((v.clicks, v.leads, v.impressions), (None, None, None));
        close(v.spend, 10_000.0);
        // A zero budget is an observed zero.
        let v = project(&params(), Some(0.0), None, AHEAD);
        close(v.clicks, 0.0);
        close(v.sales, 0.0);
        assert_eq!(v.cpl, None);
        // No budget, no projection.
        assert_eq!(project(&params(), None, None, AHEAD), Values::default());
    }

    /// 02 «После корректировок · совместная модель»: inside the period the remaining budget is projected and the
    /// measured days are added; an unmeasured fact leaves the total unknown.
    #[test]
    fn adjusted_projection_inside_the_period() {
        let w = Window {
            current: true,
            completed: true,
        };
        let actual = Actual {
            spend: Some(4000.0),
            clicks: Some(100.0),
            leads: Some(3.0),
            sales: None,
            revenue: None,
        };
        let v = project(&params(), Some(10_000.0), Some(&actual), w);
        close(v.spend, 10_000.0);
        close(v.clicks, 220.0);
        close(v.leads, 9.0);
        assert_eq!(v.sales, None);
        assert_eq!(v.impressions, None);
        // No measured spend: the remaining budget is unknown.
        let v = project(
            &params(),
            Some(10_000.0),
            Some(&Actual {
                spend: None,
                ..actual
            }),
            w,
        );
        assert_eq!((v.spend, v.clicks), (None, None));
        // A spend over the budget leaves nothing to come.
        let over = Actual {
            spend: Some(12_000.0),
            ..actual
        };
        let v = project(&params(), Some(10_000.0), Some(&over), w);
        close(v.spend, 12_000.0);
        close(v.clicks, 100.0);
    }

    /// 02 «После корректировок · совместная модель»: a budget ceiling is a correction only when the goal of the exact
    /// period allows less than the plan, before the period ends and while the spend is within the ceiling.
    #[test]
    fn adjusted_budget_correction_rule() {
        let base = CorrectionInput {
            past: false,
            blocked: false,
            goal_budget: Some(8000.0),
            plan_budget: Some(10_000.0),
            completed: false,
            actual_spend: None,
        };
        assert_eq!(budget_correction(&base), Some(8000.0));
        for c in [
            CorrectionInput { past: true, ..base },
            CorrectionInput {
                blocked: true,
                ..base
            },
            CorrectionInput {
                goal_budget: None,
                ..base
            },
            CorrectionInput {
                plan_budget: None,
                ..base
            },
            CorrectionInput {
                goal_budget: Some(10_000.0),
                ..base
            },
            CorrectionInput {
                completed: true,
                ..base
            },
            CorrectionInput {
                completed: true,
                actual_spend: Some(9000.0),
                ..base
            },
        ] {
            assert_eq!(budget_correction(&c), None, "{c:?}");
        }
        let spent = CorrectionInput {
            completed: true,
            actual_spend: Some(8000.0),
            ..base
        };
        assert_eq!(budget_correction(&spent), Some(8000.0));
        // Another «Изменить» recommendation empties the joint model.
        let v = project(&params(), Some(8000.0), None, AHEAD);
        assert_eq!(joint(Some(v), true), None);
        assert_eq!(joint(Some(v), false), Some(v));
        assert_eq!(joint(None, false), None);
    }

    /// 02 «После корректировок · Изменение»: after − before; «—» when either is unmeasured, «Без изменений» for none.
    #[test]
    fn adjusted_change() {
        assert_eq!(change(None, Some(1.0)), Change::Unknown);
        assert_eq!(change(Some(1.0), None), Change::Unknown);
        assert_eq!(change(Some(2.0), Some(2.0)), Change::Same);
        assert_eq!(change(Some(1.5), Some(4.0)), Change::Delta { value: -2.5 });
        assert_eq!(funnel_unit(FunnelMetric::Ctr), Unit::Percent);
        assert_eq!(funnel_unit(FunnelMetric::Cpl), Unit::Rub);
        assert_eq!(funnel_unit(FunnelMetric::Clicks), Unit::Count);
        assert_eq!(goal_unit(GoalMetric::Roi), Unit::Percent);
    }

    /// 02 «После корректировок · совместная модель»: without a joint model the block reads «Недостаточно данных» and
    /// every rail metric «Недостаточно данных» / «—» (live «test»).
    #[test]
    fn adjusted_view_empty() {
        let g = goal(GoalMetric::Leads, 10, false);
        let v = view(None, &Values::default(), &g, false, Some(1.0));
        assert_eq!(v.status, Status::NoData);
        assert_eq!((v.value, v.change, v.budget), (None, Change::Unknown, None));
        assert_eq!(v.stages.len(), 5);
        assert!(v.stages.iter().all(|s| {
            s.missing
                && s.rows
                    .iter()
                    .all(|r| r.value.is_none() && r.change == Change::Unknown)
        }));
        assert_eq!(v.stages[3].rows.len(), 4);
    }

    /// 02 «После корректировок · совместная модель»: a joint model reads the goal metric, its status against the
    /// goal and the change from the current forecast.
    #[test]
    fn adjusted_view_status() {
        let before = project(&params(), Some(10_000.0), None, AHEAD);
        let after = project(&params(), Some(8000.0), None, AHEAD);
        let v = view(
            Some(&after),
            &before,
            &goal(GoalMetric::Leads, 8, true),
            false,
            Some(8000.0),
        );
        assert_eq!(v.status, Status::Reachable);
        close(v.value, 8.0);
        assert_eq!(v.change, Change::Delta { value: -2.0 });
        assert_eq!(v.budget, Some(8000.0));
        let aware = &v.stages[0];
        assert_eq!(aware.rows[1].change, Change::Delta { value: -2000.0 });
        assert!(!v.stages[1].missing);
        assert!(v.stages[4].missing);
        let g = goal(GoalMetric::Leads, 9, true);
        assert_eq!(
            view(Some(&after), &before, &g, false, None).status,
            Status::Below
        );
        // CPL is reached from below.
        let g = goal(GoalMetric::Cpl, 1000, true);
        assert_eq!(
            view(Some(&after), &before, &g, false, None).status,
            Status::Reachable
        );
        let g = goal(GoalMetric::Leads, 8, false);
        assert_eq!(
            view(Some(&after), &before, &g, false, None).status,
            Status::GoalNotCurrent
        );
        assert_eq!(
            view(Some(&after), &before, &g, true, None).status,
            Status::Actual
        );
    }
}

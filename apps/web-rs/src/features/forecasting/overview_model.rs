//! What the overview card of Gate 5 shows.

use chrono::NaiveDate;
use guru_contracts::{
    ActionChoice, ActionKind, AladdinForecast, CompanyForecast, CurrentForecast,
    ForecastBottleneck, ForecastCampaignPlan, GateSlug, PassportTiming, PriorityAction, Uuid,
};

use super::priority_target::{priority_target, same_current_evidence};
use super::targets::{Target, goal_target};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverviewStatus {
    Ready,
    Behind,
    Unknown,
    Limited,
}

impl OverviewStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Behind => "behind",
            Self::Unknown => "unknown",
            Self::Limited => "limited",
        }
    }
}

/// The recommendation, only with the plan, goal and fact it was computed from.
pub fn evaluated_priority<'a>(
    current: Option<&CurrentForecast>,
    forecast: &'a AladdinForecast,
) -> Option<&'a PriorityAction> {
    same_current_evidence(current, forecast.current.as_ref()).then_some(&forecast.priority)
}

/// The same for the shown goal.
pub fn matching_priority<'a>(
    data: &CompanyForecast,
    forecast: &'a AladdinForecast,
) -> Option<&'a PriorityAction> {
    evaluated_priority(data.plan_context.current.as_ref(), forecast).filter(|priority| {
        forecast.metric == data.goal.metric || priority.choice.kind == ActionKind::ReviewTool
    })
}

fn status(data: &CompanyForecast) -> OverviewStatus {
    let Some(current) = data.plan_context.current.as_ref() else {
        return OverviewStatus::Unknown;
    };
    let estimate = &current.estimate;
    let (Some(_), Some(gap)) = (&estimate.projected, &estimate.gap) else {
        return OverviewStatus::Unknown;
    };
    if !data.goal.valid
        || current.market_conflict
        || matches!(
            estimate.bottleneck,
            ForecastBottleneck::MissingFact | ForecastBottleneck::MissingBudget
        )
    {
        OverviewStatus::Unknown
    } else if gap.parse::<f64>().is_ok_and(|gap| gap > 0.0) || current.missed_intervals > 0 {
        OverviewStatus::Behind
    } else if estimate.bottleneck == ForecastBottleneck::Economics {
        OverviewStatus::Limited
    } else {
        OverviewStatus::Ready
    }
}

fn action_link(kind: ActionKind) -> &'static str {
    use ActionKind as K;
    match kind {
        K::SetGoal => "openGoal",
        K::SetPeriod => "openPeriod",
        K::SelectPlan => "choosePlan",
        K::VerifyBudget
        | K::ReviewSearchGroup
        | K::CompareFormats
        | K::PrepareCarousel
        | K::PrepareArticle
        | K::PrepareVideo => "openPlan",
        K::CheckLanding
        | K::ReviewPagePrice
        | K::ReviewDelivery
        | K::ReviewCheckout
        | K::ReviewPageContent => "openLanding",
        K::ReviewSearchDemand
        | K::ReviewOffer
        | K::ReviewJtbd
        | K::ReviewTool
        | K::ReviewLifecycle => "openContext",
        K::ReviewMarket => "openMarket",
        K::Observe => "openEvidence",
        K::VerifyFact
        | K::ReviewCost
        | K::CheckExposure
        | K::CheckAd
        | K::CheckSales
        | K::CheckCause
        | K::ReviewOutcome => "openEvaluation",
    }
}

/// The goal label supplies count units; money and percentages need their own.
pub fn goal_unit(metric: Option<&str>) -> &'static str {
    match metric {
        Some("roi") => " %",
        Some("revenue" | "profit" | "cpa" | "cpl") => " ₽",
        _ => "",
    }
}

/// The card's texts are localization keys; its numbers are API decimals.
#[derive(Clone, Debug, PartialEq)]
pub struct Overview {
    pub status: OverviewStatus,
    /// Tool and campaign of the current plan.
    pub campaign: Option<(&'static str, String)>,
    pub deadline: Option<NaiveDate>,
    pub metric: Option<&'static str>,
    pub goal: Option<String>,
    pub fact: Option<String>,
    pub through: Option<NaiveDate>,
    pub forecast: Option<String>,
    pub action: String,
    pub basis: Vec<String>,
    pub open: String,
    pub focus_plan_picker: bool,
    pub review_on: Option<NaiveDate>,
    pub target: Target,
}

fn basis(
    current: Option<&CurrentForecast>,
    choice: Option<&ActionChoice>,
    goal_missing: bool,
) -> Vec<String> {
    if let Some(format) =
        choice.and_then(|choice| choice.formats.iter().find(|format| format.selected))
    {
        return vec![
            format!(
                "forecasting.priority.certainty.{}",
                format.certainty.as_str()
            ),
            format!("forecasting.priority.reason.{}", format.reason.as_str()),
        ];
    }
    let key = if let Some(evidence) = choice.and_then(decisive) {
        format!("forecasting.priority.evidence.{}", evidence.kind.as_str())
    } else if goal_missing {
        "forecasting.overview.goalMissing".into()
    } else {
        match current {
            Some(current) if current.market_conflict => {
                "forecasting.aladdin.current.marketConflict".into()
            }
            Some(current) => format!(
                "forecasting.aladdin.current.bottleneck.{}",
                current.estimate.bottleneck.as_str()
            ),
            None => "forecasting.overview.sourceMissing".into(),
        }
    };
    vec![key]
}

fn decisive(choice: &ActionChoice) -> Option<&guru_contracts::ActionEvidence> {
    choice.evidence.get(usize::try_from(choice.decisive?).ok()?)
}

fn has_compatible_plan(timing: &PassportTiming, plans: &[ForecastCampaignPlan]) -> bool {
    let Some(period) = timing.after.as_ref().filter(|_| timing.planned) else {
        return false;
    };
    let (Ok(start), Ok(end)) = (
        period.start.parse::<NaiveDate>(),
        period.end.parse::<NaiveDate>(),
    ) else {
        return false;
    };
    plans
        .iter()
        .any(|plan| plan.period.start == start && plan.period.end == end)
}

pub fn overview(
    data: &CompanyForecast,
    priority: Option<&PriorityAction>,
    product: Option<Uuid>,
) -> Overview {
    let current = data.plan_context.current.as_ref();
    let estimate = current.map(|current| &current.estimate);
    let choice = priority.map(|priority| &priority.choice);
    let tool = choice.is_some_and(|choice| choice.kind == ActionKind::ReviewTool);
    // Without a goal only a disabled tool is more urgent.
    let goal_missing = !data.goal.valid && !tool;
    let select_plan =
        !goal_missing && choice.is_some_and(|choice| choice.kind == ActionKind::SelectPlan);
    let focus_plan_picker =
        select_plan && has_compatible_plan(&data.timing, &data.plan_context.plans);
    let no_plan = select_plan && !focus_plan_picker;
    let (action, open) = match choice {
        _ if goal_missing => ("forecasting.overview.setGoal".into(), "openGoal"),
        Some(choice) => (
            format!("forecasting.priority.kind.{}", choice.kind.as_str()),
            action_link(choice.kind),
        ),
        None => ("forecasting.overview.checkSource".into(), "openPeriod"),
    };
    let target = match choice {
        _ if goal_missing => goal_target(product.is_some()),
        Some(choice) => priority_target(choice.kind, product, current, decisive(choice)),
        None => Target::at(GateSlug::Forecasting, "command-goal"),
    };
    Overview {
        status: status(data),
        campaign: current.map(|c| (c.tool.as_str(), c.campaign.name.clone())),
        deadline: current
            .map(|current| current.schedule.period.end)
            .or(data.goal.deadline),
        metric: current
            .map(|current| current.schedule.metric.as_str())
            .or_else(|| data.goal.metric.map(|metric| metric.as_str())),
        goal: estimate
            .map(|estimate| estimate.target.clone())
            .or_else(|| data.goal.target.clone()),
        fact: estimate.and_then(|estimate| estimate.actual.clone()),
        through: estimate.and_then(|estimate| estimate.complete_through),
        forecast: estimate.and_then(|estimate| estimate.projected.clone()),
        action,
        basis: if no_plan {
            vec!["forecasting.overview.noComparablePlan".into()]
        } else {
            basis(current, choice, goal_missing)
        },
        open: if no_plan {
            "forecasting.planContext.sourcePlan".into()
        } else {
            format!("forecasting.overview.{open}")
        },
        focus_plan_picker,
        review_on: choice.map(|choice| choice.review_on),
        target,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn forecast() -> CompanyForecast {
        serde_json::from_value(json!({
            "goal": {"valid": true, "current": true, "missing": [], "metric": "leads", "target": "20"},
            "inputs": {"campaigns": 0},
            "plan_context": {"period_source": "manual", "plans": [], "progress": [],
                "selection_unavailable": false, "plan_period_matches": false, "plan_budget_vat_mismatch": false},
            "settings": {"change": "2026-12-22", "custom": "8", "duration": "custom"},
            "timing": {"planned": true, "after": {"start": "2026-12-22", "end": "2026-12-29"},
                "elapsed": 0, "remaining": 8, "n": 8, "status": "preliminary"},
            "today": "2026-12-22"
        }))
        .unwrap()
    }

    fn plan(id: u128, tool: &str, start: &str, end: &str) -> ForecastCampaignPlan {
        serde_json::from_value(json!({
            "version": Uuid::from_u128(id), "tool": tool, "period": {"start": start, "end": end},
            "approved_at": "2026-12-06T10:00:00Z", "currency": "RUB", "vat": "without_vat",
            "page_key": "fixed:home", "page_name": "Главная", "page_url": "https://example.test/"
        }))
        .unwrap()
    }

    fn priority(kind: ActionKind) -> PriorityAction {
        serde_json::from_value(json!({
            "id": "test", "can_confirm": false, "accepted": false, "history": [],
            "choice": {"kind": kind, "stage": "act", "review_on": "2026-12-22",
                "alternatives": [], "evidence": [], "formats": []}
        }))
        .unwrap()
    }

    #[test]
    fn select_plan_focuses_the_picker_only_for_a_plan_in_the_active_period() {
        let priority = priority(ActionKind::SelectPlan);
        let mut data = forecast();
        for product in [None, Some(Uuid::from_u128(10))] {
            let missing = overview(&data, Some(&priority), product);
            assert!(!missing.focus_plan_picker);
            assert_eq!(missing.open, "forecasting.planContext.sourcePlan");
            assert_eq!(missing.basis, ["forecasting.overview.noComparablePlan"]);
            let hash = if product.is_some() {
                "g4-product-paid-tools"
            } else {
                "g4-company-tools"
            };
            assert_eq!(missing.target, Target::at(GateSlug::Implementation, hash));
        }

        data.plan_context.plans = vec![plan(1, "yandex_search", "2026-12-07", "2026-12-20")];
        let historical = overview(&data, Some(&priority), Some(Uuid::from_u128(10)));
        assert!(!historical.focus_plan_picker);
        assert_eq!(historical.open, "forecasting.planContext.sourcePlan");

        data.plan_context.plans.extend([
            plan(2, "yandex_search", "2026-12-22", "2026-12-29"),
            plan(3, "yandex_rsya", "2026-12-22", "2026-12-29"),
        ]);
        let selectable = overview(&data, Some(&priority), None);
        assert!(selectable.focus_plan_picker);
        assert_eq!(selectable.open, "forecasting.overview.choosePlan");
        assert_eq!(data.plan_context.plans.len(), 3);
    }

    #[test]
    fn set_period_still_opens_the_goal_and_period_block() {
        let data = forecast();
        let priority = priority(ActionKind::SetPeriod);
        let card = overview(&data, Some(&priority), None);
        assert!(!card.focus_plan_picker);
        assert_eq!(card.open, "forecasting.overview.openPeriod");
        assert_eq!(
            card.target,
            Target::at(GateSlug::Forecasting, "command-goal")
        );
    }
}

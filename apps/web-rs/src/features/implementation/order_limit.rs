//! The allowed cost of an order beside the plan of a period. Port of
//! `order-limit-plan.tsx`.

use guru_contracts::{EvaluationTool, NaiveDate, OrderEconomicSource, ProductGoalMetric, Uuid};
use leptos::prelude::*;

use crate::features::analytics::unit_economics_view::{money, number};
use crate::features::lead_economic_limits::LeadEconomicLimits;
use crate::features::starting_point::company::ta;
use crate::i18n::t;

const K: &str = "analytics.unitEconomics.order";

/// The cost of an order in the goal and its gap to the limit, for a goal of the
/// same period.
fn comparable(
    source: &OrderEconomicSource,
    start: Option<NaiveDate>,
    end: Option<NaiveDate>,
) -> Option<(f64, f64)> {
    let same = source.goal_metric == Some(ProductGoalMetric::Sales)
        && start == source.goal_start
        && end == source.goal_end;
    let cost = number(source.goal_cost.as_ref().filter(|_| same)?);
    let gap = number(source.goal_cpa_difference.as_ref()?);
    Some((cost, gap))
}

/// Nothing here can be edited; the caller draws it anew for another plan.
#[component]
pub fn OrderLimitPlan(
    project: Uuid,
    placement: EvaluationTool,
    #[prop(optional_no_strip)] source: Option<OrderEconomicSource>,
    #[prop(optional_no_strip)] approved: Option<OrderEconomicSource>,
    period: (Option<NaiveDate>, Option<NaiveDate>),
) -> impl IntoView {
    let limit = source.as_ref().and_then(|of| money(of.limits.allowed_cpa));
    let limit = limit.unwrap_or_else(|| t("analytics.unitEconomics.notSet"));
    let gap = source
        .as_ref()
        .and_then(|source| comparable(source, period.0, period.1));
    let version = source.as_ref().map(|source| {
        let version = source.model_version.to_string();
        let text = ta(&format!("{K}.version"), &[("version", &version)]);
        view! { <p class="text-ink-muted">{text}</p> }
    });
    let approved = approved.map(|approved| {
        let version = approved.model_version.to_string();
        let value = money(approved.limits.allowed_cpa).unwrap_or_else(|| "—".to_owned());
        let args = [("version", version.as_str()), ("value", value.as_str())];
        let text = ta(&format!("{K}.approved_version"), &args);
        view! { <p class="text-ink-muted">{text}</p> }
    });
    let compared = gap.map(|(cost, gap)| {
        let class = if gap > 0.0 {
            "text-status-problem"
        } else {
            "text-ink-muted"
        };
        let [cost, over] = [cost, gap].map(|sum| money(Some(sum)).unwrap_or_default());
        let args = [("cost", cost.as_str()), ("gap", over.as_str())];
        view! { <p class=class>{ta(&format!("{K}.plan_gap"), &args)}</p> }
    });
    let leads = source.filter(|of| of.goal_metric == Some(ProductGoalMetric::Leads));
    let leads = leads.map(
        |of| view! { <LeadEconomicLimits project product=of.product_id placement=placement /> },
    );
    let unknown = gap
        .is_none()
        .then(|| view! { <p class="text-ink-muted">{t(&format!("{K}.plan_unknown"))}</p> });
    view! {
        <div class="rounded-lg border border-line p-2 text-xs">
            <p>{t(&format!("{K}.allowed_cpa"))}" ·"" "{limit}</p>
            {version}
            {approved}
            {compared}
            {leads}
            {unknown}
        </div>
    }
}

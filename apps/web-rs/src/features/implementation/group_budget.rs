//! The forecast of a company's Search group or campaign. Port of
//! `search-group-budget.tsx`.

use guru_contracts::SearchAssessment;
use leptos::prelude::*;

use super::search_summary::scenario;
use super::tool_numbers::num;
use crate::features::starting_point::company::ta;
use crate::i18n::t;

const K: &str = "analytics.demand.wordstat";

/// Drawn anew for another forecast.
#[component]
pub fn GroupBudget(
    assessment: SearchAssessment,
    #[prop(optional)] campaign: bool,
) -> impl IntoView {
    let text = |key: &str, args: &[(&str, String)]| {
        let args: Vec<_> = args
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect();
        ta(&format!("{K}.{key}"), &args)
    };
    let forecast = assessment.forecast;
    let coverage = forecast.coverage;
    let title = [
        ("impressions", num(forecast.impressions, 0)),
        ("clicks", num(forecast.clicks, 1)),
        ("budget", num(forecast.budget, 2)),
    ];
    let title = text(
        if campaign {
            "campaign_forecast"
        } else {
            "group_forecast"
        },
        &title,
    );
    let known = [
        ("impressions", coverage.impressions.to_string()),
        ("clicks", coverage.clicks.to_string()),
        ("budget", coverage.budget.to_string()),
        ("count", forecast.count.to_string()),
    ];
    let complete = coverage.clicks == forecast.count;
    let scenarios = assessment.scenarios.into_iter().map(|of| {
        let leads = of.conversions.filter(|_| complete);
        let args = [("name", scenario(of.scenario)), ("leads", num(leads, 1))];
        view! { <p>{text("scenario", &args)}" ""· "{of.rate}"%"</p> }
    });
    let scenarios = scenarios.collect_view();
    view! {
        <section class="space-y-1 rounded-md bg-canvas p-2 text-xs">
            <p class="font-medium">{title}</p>
            <p class="text-ink-muted">{text("forecast_coverage", &known)}</p>
            {scenarios}
            <p class="text-ink-muted">{t(&format!("{K}.budget_note"))}</p>
        </section>
    }
}

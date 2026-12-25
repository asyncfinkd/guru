//! «Итоговая сводка перед запуском» and «План контроля после запуска». Port of
//! `LaunchSummary` and `ControlPlan` in `search-groups.tsx`.

use guru_contracts::{SearchBuild, SearchRecommendation, SearchScenarioKey};
use leptos::prelude::*;

use super::tool_fields::MUTED;
use super::tool_numbers::{day, num, rub};
use crate::features::starting_point::company::ta;
use crate::i18n::{Options, t, translate};

const KS: &str = "implementation.paidTools.summary";
const KC: &str = "implementation.paidTools.control";

fn ts(key: &str) -> String {
    t(&format!("{KS}.{key}"))
}

fn tc(key: &str) -> String {
    t(&format!("{KC}.{key}"))
}

fn args<const N: usize>(prefix: &str, key: &str, args: [(&str, String); N]) -> String {
    let args = args.each_ref().map(|(name, value)| (*name, value.as_str()));
    ta(&format!("{prefix}.{key}"), &args)
}

pub fn scenario(of: SearchScenarioKey) -> String {
    ts(&format!("scenario.{}", of.as_str()))
}

#[component]
fn Fact(key: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="flex flex-col">
            <span class="text-[11px] uppercase tracking-wide text-ink-muted">{ts(key)}</span>
            <span>{children()}</span>
        </div>
    }
}

fn recommendation(of: &SearchRecommendation) -> String {
    let (key, count) = match of {
        SearchRecommendation::Risk => ("risk", None),
        SearchRecommendation::Goal => ("goal", None),
        SearchRecommendation::Ads { count } => ("ads", Some(count)),
        SearchRecommendation::Callouts { count } => ("callouts", Some(count)),
        SearchRecommendation::Duplicates => ("duplicates", None),
    };
    let count = count.map(u32::to_string).unwrap_or_default();
    args(KS, &format!("recommendation.{key}"), [("count", count)])
}

/// Nothing here can be edited, so another answer draws the section anew.
#[component]
pub fn LaunchSummary(data: Memo<SearchBuild>) -> impl IntoView {
    let data = Memo::new(move |_| data.with(|b| (b.metrics.clone(), b.summary.clone())));
    move || {
        let (metrics, sum) = data.get();
        let period = metrics.period;
        let days = period.days.to_string();
        let lead = translate(
            &format!("{KS}.lead"),
            Options {
                count: Some(f64::from(sum.groups)),
                ..Default::default()
            },
        );
        let dates = args(
            KS,
            "periodValue",
            [
                ("start", day(period.start)),
                ("end", day(period.end)),
                ("days", days.clone()),
            ],
        );
        let source = ts(&format!("source.{}", period.source.as_str()));
        let split = [
            ("daily", rub(metrics.daily, 0)),
            ("weekly", rub(metrics.weekly, 0)),
        ];
        let leads = metrics.scenarios.into_iter().map(|of| {
            let value = [
                ("weekly", num(of.weekly, 1)),
                ("period", num(of.period, 1)),
                ("days", days.clone()),
            ];
            let interval = match of.interval_days {
                Some(days) => args(KS, "interval", [("days", num(Some(days), 1))]),
                None => ts("noData"),
            };
            view! {
                <span class="block">
                    {scenario(of.scenario)}":"" "{args(KS, "leadsValue", value)}
                    <span class="block text-xs text-ink-muted">{interval}</span>
                </span>
            }
        });
        let leads = leads.collect_view();
        let goal = ts(match metrics.goal_reached {
            None => "goalNoData",
            Some(true) => "goalReached",
            Some(false) => "goalMissed",
        });
        let risk = match sum.risk_share.filter(|_| sum.has_complete_risk) {
            Some(share) => {
                let value = [
                    ("budget", rub(Some(sum.risk_budget), 2)),
                    ("share", num(Some(share), 1)),
                ];
                args(KS, "riskValue", value)
            }
            None => ts("riskNoData"),
        };
        let total = sum.groups;
        let ready = move |ready: u32| {
            let of = [("ready", ready.to_string()), ("total", total.to_string())];
            args(KS, "readyOf", of)
        };
        let advice = (!sum.recommendations.is_empty()).then(|| {
            let rows = sum.recommendations.iter();
            let rows = rows.map(|of| view! { <li>{recommendation(of)}</li> });
            view! {
                <div class="text-xs">
                    <p class="font-medium">{ts("recommendations")}</p>
                    <ul class="list-disc pl-5">{rows.collect_view()}</ul>
                </div>
            }
        });
        let note =
            |text: String| view! { <span class="block text-xs text-ink-muted">{text}</span> };
        view! {
            <section class="flex flex-col gap-2 rounded-lg border border-line px-3 py-3">
                <h6 class="font-semibold">{ts("title")}</h6>
                <p class=MUTED>{lead}</p>
                <div class="grid gap-3 sm:grid-cols-2">
                    <Fact key="period">{dates}{note(args(KS, "periodSource", [("source", source)]))}</Fact>
                    <Fact key="budget">
                        {args(KS, "budgetPeriod", [("value", rub(metrics.budget, 0))])}
                        {note(args(KS, "budgetSplit", split))}
                    </Fact>
                    <Fact key="leads">{leads}</Fact>
                    <Fact key="goal">{goal}</Fact>
                </div>
                <p class=MUTED>{ts("disclaimer")}</p>
                <div class="grid gap-3 text-xs sm:grid-cols-4">
                    <Fact key="risk">{risk}</Fact>
                    <Fact key="adsReady">{ready(sum.ads_ready)}</Fact>
                    <Fact key="calloutsReady">{ready(sum.callouts_ready)}</Fact>
                    <Fact key="duplicates">{sum.duplicate_count.to_string()}</Fact>
                </div>
                {advice}
            </section>
        }
    }
}

#[component]
fn Checkpoint(key: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-1 rounded-lg border border-line px-3 py-2">
            <span class="text-ink-muted">{tc(&format!("{key}.when"))}</span>
            <span class="font-medium">{tc(&format!("{key}.title"))}</span>
            {children()}
        </div>
    }
}

#[component]
pub fn ControlPlan(data: Memo<SearchBuild>) -> impl IntoView {
    let data = Memo::new(move |_| data.with(|b| (b.control.clone(), b.metrics.period.days)));
    move || {
        let (control, days) = data.get();
        let week = control.day7;
        let percent =
            |value: Option<f64>, digits| value.map(|_| format!("{}%", num(value, digits)));
        let count = |value: Option<f64>, digits| value.map(|_| num(value, digits));
        let sum = |value: Option<f64>, digits| value.map(|_| rub(value, digits));
        let first = [
            ("impressions", count(week.impressions, 0)),
            ("clicks", count(week.clicks, 1)),
            ("ctr", percent(week.ctr, 2)),
            ("cpc", sum(week.cpc, 2)),
            ("spend", sum(week.spend, 0)),
            ("queries", None),
            ("leads", count(week.leads, 1)),
            ("cpa", sum(week.cpa, 0)),
        ];
        let first = first.map(|(key, value)| {
            let value = match value {
                Some(value) => args(KC, "factExpected", [("value", value)]),
                None => tc("factOnly"),
            };
            view! { <li>{tc(&format!("metric.{key}"))}": "{value}</li> }
        });
        let risk = match control.risk {
            Some(risk) => {
                let known = [
                    ("count", risk.count.to_string()),
                    ("budget", rub(Some(risk.budget), 2)),
                    ("share", num(Some(risk.share), 1)),
                ];
                args(KC, "riskKnown", known)
            }
            None => tc("riskUnknown"),
        };
        let of = control.period;
        let none = || "—".to_owned();
        let last = [
            ("expense", rub(of.spend, 0)),
            ("metric.clicks", num(of.clicks, 1)),
            ("metric.ctr", percent(of.ctr, 2).unwrap_or_else(none)),
            ("metric.cpc", rub(of.cpc, 2)),
            ("metric.cvr", percent(of.cvr, 1).unwrap_or_else(none)),
            ("leadsShort", num(of.leads, 1)),
            ("metric.cpa", rub(of.cpa, 0)),
        ];
        let last = last.map(|(key, value)| {
            view! {
                <tr class="border-t border-line"><td>{tc(key)}</td><td>{value}</td><td>"—"</td><td>"—"</td></tr>
            }
        });
        let head = ["metric", "forecast", "fact", "deviation"]
            .map(|key| view! { <th class="font-normal">{tc(&format!("tcol.{key}"))}</th> });
        let scale = [0, 3, 7, 14, 21, 30].map(|day| view! { <span>{day}</span> });
        view! {
            <section class="flex flex-col gap-2 rounded-lg border border-line px-3 py-3 text-xs">
                <h6 class="text-sm font-semibold">{tc("title")}</h6>
                <p class="text-ink-muted">{tc("lead")}</p>
                <div class="flex justify-between text-ink-faint">{scale.into_iter().collect_view()}</div>
                <Checkpoint key="tech"><p>{tc("tech.text")}</p></Checkpoint>
                <Checkpoint key="first">
                    <ul>{first.into_iter().collect_view()}</ul>
                    <p class="font-medium">{tc("actions")}</p>
                    <ul class="list-disc pl-5">
                        <li>{args(KC, "actionOverpay", [("risk", risk)])}</li>
                        <li>{tc("actionTech")}</li>
                        <li>{tc("actionTraffic")}</li>
                    </ul>
                </Checkpoint>
                <Checkpoint key="full"><p>{tc("full.text")}</p></Checkpoint>
                <Checkpoint key="adjust"><p>{tc("adjust.text")}</p></Checkpoint>
                <Checkpoint key="final">
                    <p>{args(KC, "final.text", [("days", days.to_string())])}</p>
                    <table class="w-full">
                        <thead class="text-left text-ink-muted"><tr>{head.into_iter().collect_view()}</tr></thead>
                        <tbody>{last.into_iter().collect_view()}</tbody>
                    </table>
                </Checkpoint>
                <p class="text-ink-muted">{tc("bounds")}</p>
            </section>
        }
    }
}

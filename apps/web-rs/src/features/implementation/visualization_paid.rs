//! The approved plan, the launch checks and the report of both Direct
//! placements of a product. Port of `content-plan-paid.tsx`.

use std::time::Duration;

use guru_contracts::{
    EvaluationTool, PlanPaidBudget, PlanPaidCheck, PlanPaidPlacement, PlanPaidVisualization,
    RsyaCampaignIssue, Uuid, YandexConnectionState, YandexSource,
};
use guru_ui::Disclosure;
use leptos::prelude::*;
use leptos_router::components::A;

use super::message::kept;
use super::plan_model::paid_dates;
use super::visualization::{tv, tv_count, tva};
use crate::features::passport::model::action_text;
use crate::features::starting_point::company::ta;
use crate::i18n::{Options, t, translate_value};
use crate::routes::sidebar_anchors::{StepAnchor, reveal};

const ISSUES: &str = "implementation.paidTools.rsya.launch.issues";

fn check_text(check: &PlanPaidCheck, campaign: &[Vec<String>]) -> String {
    let numbered = |key: &str, number: u32| {
        tva(
            &format!("paid.check.{key}"),
            &[("number", &number.to_string())],
        )
    };
    let key = match check {
        PlanPaidCheck::SearchCampaign { step } => {
            let item = (*step as usize)
                .checked_sub(1)
                .and_then(|at| campaign.get(at)?.first());
            return item.cloned().unwrap_or_else(|| tv("paid.check.campaign"));
        }
        PlanPaidCheck::SearchGroup { number } => return numbered("search_group", *number),
        PlanPaidCheck::RsyaGroup { number } => return numbered("rsya_group", *number),
        PlanPaidCheck::Landing => "landing",
        PlanPaidCheck::FixedGroups => "fixed_groups",
        PlanPaidCheck::SearchDuplicates => "search_duplicates",
        PlanPaidCheck::SearchContent => "search_content",
        PlanPaidCheck::RsyaGoalCheck => "rsya_goal_check",
        PlanPaidCheck::RsyaBalanceCheck => "rsya_balance_check",
    };
    tv(&format!("paid.check.{key}"))
}

fn issue_text(issue: &RsyaCampaignIssue) -> String {
    let key = match issue {
        RsyaCampaignIssue::Placement { index } => {
            return ta(
                &format!("{ISSUES}.placement"),
                &[("number", &index.to_string())],
            );
        }
        RsyaCampaignIssue::Geography => "geography",
        RsyaCampaignIssue::Volume => "volume",
        RsyaCampaignIssue::Search => "search",
        RsyaCampaignIssue::Budget => "budget",
        RsyaCampaignIssue::Counter => "counter",
        RsyaCampaignIssue::Goal => "goal",
        RsyaCampaignIssue::Price => "price",
    };
    t(&format!("{ISSUES}.{key}"))
}

fn amount_text(budget: &PlanPaidBudget) -> Option<String> {
    let amount = budget.amount.as_ref()?;
    if budget.currency != "RUB" {
        return Some(format!("{amount} {}", budget.currency));
    }
    // At most two digits after the comma, as `Intl` does with the reference.
    let number: f64 = amount.parse().ok()?;
    let rounded = (number * 100.0).round() / 100.0;
    let text: String = js_sys::Number::from(rounded)
        .to_locale_string("ru-RU")
        .into();
    Some(format!("{text} ₽"))
}

#[component]
pub fn PaidPlacements(project: Uuid, data: Memo<PlanPaidVisualization>) -> impl IntoView {
    let connection = Memo::new(move |_| {
        data.with(|data| match &data.connection_error {
            Some(code) => Some(action_text(code, YandexSource::Direct, None)),
            None => (data.connection != YandexConnectionState::Connected)
                .then(|| tv(&format!("paid.connection.{}", data.connection.as_str()))),
        })
    });
    let tools = Memo::new(move |_| {
        data.with(|data| data.placements.iter().map(|of| of.tool).collect::<Vec<_>>())
    });
    view! {
        <div class="grid gap-3 md:grid-cols-2">
            <For each=move || tools.get() key=|tool| *tool let:tool>
                <Placement project connection placement=kept(move || {
                    data.with(|data| data.placements.iter().find(|of| of.tool == tool).cloned())
                }) />
            </For>
        </div>
    }
}

#[component]
fn Placement(
    project: Uuid,
    connection: Memo<Option<String>>,
    placement: Memo<PlanPaidPlacement>,
) -> impl IntoView {
    let tool = match placement.with_untracked(|of| of.tool) {
        EvaluationTool::YandexSearch => "search",
        _ => "rsya",
    };
    let campaign = translate_value(
        "implementation.paidTools.launch.campaignItems",
        Options::default(),
    );
    let campaign: Vec<Vec<String>> = serde_json::from_value(campaign).unwrap_or_default();
    let blockers = Memo::new(move |_| {
        placement.with(|of| {
            let checks = of.launch_checks.iter();
            let checks = checks.map(|check| check_text(check, &campaign));
            let issues = of.rsya_campaign_issues.iter().map(issue_text);
            checks.chain(issues).collect::<Vec<_>>()
        })
    });
    let blocked = Memo::new(move |_| blockers.with(|blockers| !blockers.is_empty()));
    // A reason can come from several checks; it is listed once.
    let reasons = move || {
        let mut reasons: Vec<String> = Vec::new();
        for reason in blockers.get() {
            if !reasons.contains(&reason) {
                reasons.push(reason);
            }
        }
        reasons
    };
    let plan = move || {
        let Some(approved) = placement.with(|of| of.approved.clone()) else {
            return tv("paid.unapproved").into_any();
        };
        let amount = amount_text(&approved);
        let overlap = match &approved.overlap {
            Some(overlap) => tva("paid.overlap", &[("period", &paid_dates(overlap))]),
            None => tv("paid.outsideWeek"),
        };
        view! {
            <span>
                {tva("paid.approved", &[("period", &paid_dates(&approved.period))])}
                {amount.map(|amount| view! { <strong class="ml-2">{amount}</strong> })}
                {approved.vat_mode.filter(|mode| !mode.is_empty()).map(|mode| view! {
                    <span class="ml-1 text-xs text-ink-muted">{mode}</span>
                })}
            </span>
            <p class="text-xs text-ink-muted">{overlap}</p>
        }
        .into_any()
    };
    let disabled = Memo::new(move |_| placement.with(|of| of.disabled));
    let has_fact = Memo::new(move |_| placement.with(|of| of.has_fact));
    let launch = move || {
        let ready = placement.with(|of| of.launch_ready);
        tv(match (disabled.get(), ready) {
            (true, _) => "paid.disabled",
            (false, true) => "paid.ready",
            (false, false) => "paid.pending",
        })
    };
    let settings = move |_| {
        let anchor =
            StepAnchor::nested(format!("g4-product-direct-{tool}"), "g4-product-paid-tools");
        reveal(anchor, Duration::from_secs(5));
    };
    let to_passport = move || !has_fact.get() || connection.with(Option::is_some);
    let to_passport = Memo::new(move |_| to_passport());
    let passport = format!("/projects/{project}/passport#passport-source-direct");
    let term =
        |key: &str| view! { <dt class="text-xs text-ink-muted">{tv(&format!("paid.{key}"))}</dt> };
    view! {
        <section class="flex min-w-0 flex-col gap-2 rounded-lg border border-line p-3">
            <h4 class="font-semibold">{tv(&format!("paid.placement.{tool}"))}</h4>
            <dl class="flex flex-col gap-2">
                <div>{term("plan")}<dd>{plan}</dd></div>
                <div>
                    {term("launch")}
                    <dd>
                        {launch}
                        {move || blocked.get().then(|| view! {
                            <Disclosure preference=format!("content-plan-paid:{tool}") class_name="text-xs">
                                <summary class="cursor-pointer text-ink-muted">
                                    {move || tv_count("paid.blockers", blockers.with(Vec::len))}
                                </summary>
                                <ul class="list-disc pl-4 text-ink-muted">
                                    <For each=reasons key=|reason| reason.clone() let:reason><li>{reason}</li></For>
                                </ul>
                            </Disclosure>
                        })}
                    </dd>
                </div>
                <div>
                    {term("fact")}
                    <dd>
                        {move || tv(if has_fact.get() { "paid.factAvailable" } else { "paid.factMissing" })}
                        {move || connection.get().map(|text| view! { <p class="text-xs text-ink-muted">{text}</p> })}
                    </dd>
                </div>
            </dl>
            <div class="flex flex-wrap gap-3 text-xs">
                {move || (!disabled.get()).then(|| view! {
                    <button type="button" class="underline underline-offset-2" on:click=settings>
                        {tv("paid.launchSettings")}
                    </button>
                })}
                {move || to_passport.get().then(|| view! {
                    <A href=passport.clone() attr:class="underline underline-offset-2">{tv("paid.passport")}</A>
                })}
            </div>
        </section>
    }
}

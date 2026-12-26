//! The approved plan, the launch checks and the report of both Direct placements of a product.

use std::time::Duration;

use guru_contracts::{
    EvaluationTool, PlanPaidBudget, PlanPaidCheck, PlanPaidPlacement, PlanPaidVisualization,
    ProductPaidTools, RsyaCampaignIssue, Uuid, YandexConnectionState, YandexSource,
};
use guru_ui::Disclosure;
use leptos::prelude::*;
use leptos_router::components::A;

use super::message::kept;
use super::paid_launch_target::Target;
use super::paid_step::PaidStepReveal;
use super::plan_model::paid_dates;
use super::visualization::{tv, tv_count, tva};
use crate::features::navigator::open_target::{id_selector, reveal_target};
use crate::features::passport::model::action_text;
use crate::features::starting_point::company::ta;
use crate::i18n::{Options, t, translate_value};
use crate::queries::{ProductKey, use_api_queries};

const ISSUES: &str = "implementation.paidTools.rsya.launch.issues";

fn check_text(check: &PlanPaidCheck, campaign: &[String]) -> String {
    let numbered = |key: &str, number: u32| {
        tva(
            &format!("paid.check.{key}"),
            &[("number", &number.to_string())],
        )
    };
    let key = match check {
        PlanPaidCheck::SearchCampaign { step } => {
            return step
                .checked_sub(1)
                .and_then(|at| usize::try_from(at).ok())
                .and_then(|at| campaign.get(at))
                .cloned()
                .unwrap_or_else(|| tv("paid.check.campaign"));
        }
        PlanPaidCheck::SearchGroup { number, check, .. } => {
            let code = match check.as_deref() {
                Some("content") => "search_group",
                Some("phrases") => "group_phrases",
                Some("callouts") => "group_callouts",
                Some(key) if key.starts_with("group:") => {
                    let step = key.rsplit(':').next().unwrap_or_default();
                    let kind = if key.contains(":ad:") {
                        "group_ad_step"
                    } else {
                        "group_step"
                    };
                    return tva(
                        &format!("paid.check.{kind}"),
                        &[("number", &number.to_string()), ("step", step)],
                    );
                }
                _ => "search_group",
            };
            return numbered(code, *number);
        }
        PlanPaidCheck::RsyaGroup { number, .. } => return numbered("rsya_group", *number),
        PlanPaidCheck::Landing => "landing",
        PlanPaidCheck::FixedGroups => "fixed_groups",
        PlanPaidCheck::SearchDuplicates => "search_duplicates",
        PlanPaidCheck::SearchContent => "search_content",
        PlanPaidCheck::RsyaGoalCheck => "rsya_goal_check",
        PlanPaidCheck::RsyaBalanceCheck => "rsya_balance_check",
    };
    tv(&format!("paid.check.{key}"))
}

#[derive(Clone, PartialEq, Eq)]
struct Blocker {
    text: String,
    target: Target,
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
pub fn PaidPlacements(
    project: Uuid,
    product: Uuid,
    data: Memo<PlanPaidVisualization>,
) -> impl IntoView {
    let query = use_api_queries().ok().map(|queries| {
        let cache = queries.cache;
        queries.paid_tools.observe(move || {
            cache.project_key(Some(project)).map(|project| ProductKey {
                project,
                product_id: product,
            })
        })
    });
    let tools_data = Memo::new(move |_| query.as_ref().and_then(|query| query.data()));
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
                <Placement project product connection tools_data placement=kept(move || {
                    data.with(|data| data.placements.iter().find(|of| of.tool == tool).cloned())
                }) />
            </For>
        </div>
    }
}

#[component]
fn Placement(
    project: Uuid,
    product: Uuid,
    connection: Memo<Option<String>>,
    tools_data: Memo<Option<ProductPaidTools>>,
    placement: Memo<PlanPaidPlacement>,
) -> impl IntoView {
    let placement_tool = placement.with_untracked(|of| of.tool);
    let tool = if placement_tool == EvaluationTool::YandexSearch {
        "search"
    } else {
        "rsya"
    };
    let campaign = translate_value("implementation.viz.paid.campaignChecks", Options::default());
    let campaign: Vec<String> = serde_json::from_value(campaign).unwrap_or_default();
    let blockers = Memo::new(move |_| {
        placement.with(|of| {
            let checks = of.launch_checks.iter().map(|check| Blocker {
                text: check_text(check, &campaign),
                target: Target::check(placement_tool, check),
            });
            let issues = of.rsya_campaign_issues.iter().map(|issue| Blocker {
                text: issue_text(issue),
                target: Target::issue(issue),
            });
            checks.chain(issues).collect::<Vec<_>>()
        })
    });
    let no_plan = Memo::new(move |_| placement.with(|of| of.approved.is_none() && !of.disabled));
    let missing_group = RwSignal::new(false);
    let step = use_context::<PaidStepReveal>();
    let open = Callback::new(move |target: Target| {
        let missing = target.missing_group
            || target.group.is_some_and(|group| {
                tools_data.with_untracked(|data| {
                    data.as_ref().is_some_and(|tools| {
                        if placement_tool == EvaluationTool::YandexSearch {
                            !tools
                                .search
                                .launch
                                .groups
                                .iter()
                                .any(|row| row.id == group && row.fixed)
                        } else {
                            !tools.rsya.launch.groups.iter().any(|row| row.id == group)
                        }
                    })
                })
            });
        missing_group.set(missing);
        let parent = format!(
            "{}[data-paid-product='{}']",
            id_selector(Target::parent(placement_tool)),
            product
        );
        if missing {
            reveal_target(parent, None, Duration::from_secs(5));
            return;
        }
        if let Some(PaidStepReveal(step)) = step {
            step.set(Some(target.step));
        }
        let target = format!("{parent} {}", id_selector(&target.id));
        reveal_target(target, Some(parent), Duration::from_secs(5));
    });
    let blocker = move |check: Blocker| {
        view! {
            <button type="button" class="text-left text-accent underline underline-offset-2"
                on:click=move |_| open.run(check.target.clone())>{check.text}</button>
        }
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
    let to_passport = move || !has_fact.get() || connection.with(Option::is_some);
    let to_passport = Memo::new(move |_| to_passport());
    let passport = format!("/projects/{project}/passport#passport-source-direct");
    let term =
        |key: &str| view! { <dt class="text-xs text-ink-muted">{tv(&format!("paid.{key}"))}</dt> };
    view! {
        <section class="flex min-w-0 flex-col gap-2 rounded-lg border border-line p-3">
            <h4 class="font-semibold">{tv(&format!("paid.placement.{tool}"))}</h4>
            <dl class="flex flex-col gap-2">
                <div>{term("plan")}<dd>
                    {plan}
                    {move || no_plan.get().then(|| view! {
                        <button type="button" class="text-left text-xs text-accent underline underline-offset-2"
                            on:click=move |_| open.run(Target::plan(placement_tool))>{tv("paid.openPlan")}</button>
                    })}
                </dd></div>
                <div>
                    {term("launch")}
                    <dd>
                        {launch}
                        {move || {
                            let checks = blockers.get();
                            let count = checks.len();
                            let first = checks.first().cloned()?;
                            let rest = (count > 1).then(|| view! {
                                <Disclosure preference=format!("content-plan-paid:{tool}") class_name="text-xs">
                                    <summary class="cursor-pointer text-ink-muted">{tv("paid.otherChecks")}</summary>
                                    <ul class="space-y-1">
                                        {checks.into_iter().skip(1).map(|check| view! { <li>{blocker(check)}</li> }).collect_view()}
                                    </ul>
                                </Disclosure>
                            });
                            Some(view! {
                                <div class="flex flex-wrap items-baseline gap-x-2 gap-y-1 text-xs">
                                    {blocker(first)}
                                    <span class="text-ink-muted">{tv_count("paid.blockers", count)}</span>
                                </div>
                                {rest}
                            })
                        }}
                        {move || missing_group.get().then(|| view! {
                            <p role="status" class="text-xs text-status-work">{tv("paid.groupMissing")}</p>
                        })}
                        {move || placement.with(|of| of.launch_ready).then(|| view! {
                            <p class="text-xs text-ink-muted">{tv("paid.readinessSource")}</p>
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
                {move || to_passport.get().then(|| view! {
                    <A href=passport.clone() attr:class="underline underline-offset-2">{tv("paid.passport")}</A>
                })}
            </div>
        </section>
    }
}

//! The plan behind the period and the progress towards the goal.

use std::collections::HashMap;

use guru_contracts::{
    EvaluationTool, ForecastBudgetPace, ForecastIntervalProgress, ForecastPeriodSource,
    ForecastPlanContext, ForecastProgressIssue, GateSlug, ReportFactPeriod, Uuid,
};
use guru_ui::use_controlled_select;
use leptos::{html, prelude::*};
use leptos_router::components::A;

use super::{plan_page_labels::plan_page_labels, targets::Target};
use crate::features::analytics::unit_economics_view::number;
use crate::features::evaluation::format::{fmt, fmt_date, fmt_date_time};
use crate::features::evaluation::links::report_fact_hash;
use crate::features::starting_point::company::ta;
use crate::i18n::{Options, t, translate};

fn tc(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("forecasting.planContext.{key}"), args)
}

fn dates(period: &ReportFactPeriod) -> String {
    let (start, end) = (fmt_date(Some(period.start)), fmt_date(Some(period.end)));
    format!("{start} — {end}")
}

fn tool_label(tool: EvaluationTool) -> String {
    t(&format!("evaluation.tools.{}.label", tool.as_str()))
}

/// The source of the period and the choice of an approved plan. The choice is
/// the saved one until another has been saved.
#[component]
pub fn PeriodSource(
    #[prop(into)] context: Signal<ForecastPlanContext>,
    #[prop(into)] selected: Signal<Option<Uuid>>,
    #[prop(into)] busy: Signal<bool>,
    on_select: Callback<String>,
) -> impl IntoView {
    let unavailable = Memo::new(move |_| context.with(|c| c.selection_unavailable));
    let plans = Memo::new(move |_| context.with(|c| c.plans.clone()));
    let labels =
        Memo::new(move |_| plans.with(|plans| plan_page_labels(plans, &tc("unknownPage", &[]))));
    let choice = Memo::new(move |_| plans.with(|plans| !plans.is_empty()) || unavailable.get());
    let value = move || {
        let chosen = selected.get().filter(|_| !unavailable.get());
        chosen.map(|id| id.to_string()).unwrap_or_default()
    };
    let choose = move || {
        let node = NodeRef::<html::Select>::new();
        use_controlled_select(node, value.into());
        view! {
            <label class="flex min-w-0 max-w-full flex-col gap-1 self-start">
                <span>{tc("choose", &[])}</span>
                <select node_ref=node disabled=move || busy.get()
                    class="max-w-full rounded-lg border border-line bg-surface px-2 py-1 text-sm"
                    on:change=move |event| {
                        let next = event_target_value(&event);
                        if let Some(select) = node.get_untracked() {
                            select.set_value(&untrack(value));
                        }
                        on_select.run(next);
                    }>
                    <option value="">{tc("automatic", &[])}</option>
                    {move || labels.with(|labels| plans.with(|plans| {
                        plans.iter().map(|plan| {
                            let text = format!("{} · {} · {} · {}", labels[&plan.version], tool_label(plan.tool),
                                dates(&plan.period), fmt_date_time(&plan.approved_at));
                            view! { <option value=plan.version.to_string()>{text}</option> }
                        }).collect_view()
                    }))}
                </select>
            </label>
        }
    };
    let source = Memo::new(move |_| context.with(|c| c.period_source));
    view! {
        <section class="flex min-w-0 flex-col gap-2 text-xs">
            <p class="font-medium">{move || {
                let source: ForecastPeriodSource = source.get();
                tc(&format!("source.{}", source.as_str()), &[])
            }}</p>
            <Show when=move || choice.get()>{choose()}</Show>
            {move || unavailable.get().then(|| view! {
                <p role="status" class="text-status-work">{tc("unavailable", &[])}</p>
            })}
            {move || labels.with(|labels| context.with(|context| active_plan(context, labels)))}
        </section>
    }
}

fn active_plan(
    context: &ForecastPlanContext,
    labels: &HashMap<Uuid, String>,
) -> Option<impl IntoView + use<>> {
    let active = context
        .plans
        .iter()
        .find(|plan| Some(plan.version) == context.active_plan_version)?;
    let label = labels[&active.version].clone();
    let campaign = active
        .campaign
        .as_ref()
        .map(|campaign| campaign.external_id.trim())
        .filter(|id| !id.is_empty())
        .map(|id| format!(" · № {id}"))
        .filter(|campaign| !label.contains(campaign));
    let or = |text: &str, missing: String| {
        if text.is_empty() {
            missing
        } else {
            text.to_owned()
        }
    };
    let budget = active.budget.as_deref().map_or_else(
        || tc("amountMissing", &[]),
        |budget| format!("{} {}", fmt(Some(budget)), or(&active.currency, "—".into())),
    );
    let matches = context.plan_period_matches;
    let currency = matches && active.budget.is_some() && active.currency.to_uppercase() != "RUB";
    Some(view! {
        <div class="flex flex-col gap-1 text-ink-muted">
            <p class="wrap-anywhere">
                {label}{" · "}{tool_label(active.tool)}{" ·"}{" "}
                {dates(&active.period)}{campaign}
            </p>
            <p>
                {tc("approvedAt", &[("date", &fmt_date_time(&active.approved_at))])}{" · "}
                {budget}{" · "}{or(&active.vat, tc("vatMissing", &[]))}
            </p>
            {(!matches).then(|| view! { <p>{tc("periodMismatch", &[])}</p> })}
            {currency.then(|| view! { <p>{tc("currencyMismatch", &[])}</p> })}
        </div>
    })
}

pub fn plan_progress(
    context: &ForecastPlanContext,
    project: Uuid,
    product: Option<Uuid>,
) -> Option<impl IntoView + use<>> {
    let plan = context
        .plans
        .iter()
        .find(|plan| Some(plan.version) == context.active_plan_version);
    if context.goal_schedule.is_none() && plan.is_none() {
        return None;
    }
    let goal = context.goal_schedule.as_ref().map(|goal| {
        let (minimum, total) = (fmt(Some(&goal.minimum)), fmt(Some(&goal.total)));
        let pace = if goal.interval_days.is_some_and(|days| days != 0) {
            tc(
                "weekly",
                &[
                    ("value", &minimum),
                    ("total", &total),
                    ("intervals", &goal.intervals.to_string()),
                ],
            )
        } else {
            tc("whole", &[("value", &total)])
        };
        let issue = context
            .progress_issue
            .map(|issue| tc(&format!("issue.{}", issue.as_str()), &[]));
        let rows = context.progress.iter().map(progress_row).collect_view();
        view! {
            <div class="flex flex-col gap-1">
                <h3 class="text-sm font-semibold">{tc("goalTitle", &[])}</h3>
                <p>
                    {t(&format!("forecasting.goal.metric.{}", goal.metric.as_str()))}{" ·"}{" "}
                    {dates(&goal.period)}{" · "}
                    {tc("goalVersion", &[("version", &goal.version.to_string())])}
                </p>
                <p class="text-ink-muted">{pace}</p>
            </div>
            {issue.map(|issue| view! { <p class="text-ink-muted">{issue}</p> })}
            {(!context.progress.is_empty()).then(|| view! { <ol class="flex flex-col gap-2">{rows}</ol> })}
        }
    });
    let no_plan = context.progress_issue == Some(ForecastProgressIssue::NoApprovedPlan);
    let link = (context.progress_issue.is_some() || context.plan_period_matches).then(|| {
        let (target, label) = if no_plan {
            let anchor = if product.is_some() {
                "g4-product-paid-tools"
            } else {
                "g4-company-tools"
            };
            (Target::at(GateSlug::Implementation, anchor), "sourcePlan")
        } else {
            let hash = plan.map(|plan| report_fact_hash(plan.tool, product));
            (Target::Gate(GateSlug::Evaluation, hash), "sourceFacts")
        };
        view! {
            <A href=target.href(project)
                attr:class="self-start font-medium text-brand underline underline-offset-2">
                {tc(label, &[])}
            </A>
        }
    });
    Some(view! {
        <section class="flex flex-col gap-3 rounded-lg border border-line p-3 text-xs">
            {goal}
            {budget_progress(context)}
            {link}
        </section>
    })
}

fn budget_progress(context: &ForecastPlanContext) -> Option<AnyView> {
    let Some(funds) = context.budget_pace.as_ref() else {
        return context
            .plan_period_matches
            .then(|| view! { <p class="text-ink-muted">{tc("spendUnknown", &[])}</p> }.into_any());
    };
    Some(budget_pace(context, funds).into_any())
}

fn budget_pace(context: &ForecastPlanContext, funds: &ForecastBudgetPace) -> impl IntoView + use<> {
    let left = number(&funds.remaining);
    let cost = fmt(funds.measured_cost.as_deref());
    let through = fmt_date(context.spend_complete_through);
    let per_result = funds.per_remaining_result.as_deref().map(|value| {
        view! { <dt>{tc("perRemaining", &[])}</dt><dd>{fmt(Some(value))}{" ₽"}</dd> }
    });
    let shortfall = funds.projected_shortfall.as_deref().map(|value| {
        let text = tc(
            "shortfallAtCost",
            &[("extra", &fmt(Some(value))), ("cost", &cost)],
        );
        view! { <dt>{tc("shortfall", &[])}</dt><dd>{text}</dd> }
    });
    let projection = context.projected_result.as_deref().map(|value| {
        // `count` also chooses the plural form when it is a number; this is text.
        let text = tc(
            "projectedAtCost",
            &[("count", &fmt(Some(value))), ("cost", &cost)],
        );
        view! { <dt>{tc("projection", &[])}</dt><dd>{text}</dd> }
    });
    view! {
        <dl class="grid gap-y-1 sm:grid-cols-[minmax(12rem,auto)_1fr] sm:gap-x-5">
            <dt>{tc("spent", &[])}</dt>
            <dd>{fmt(Some(&funds.spent))}{" ₽ ·"}{" "}{tc("through", &[("date", &through)])}</dd>
            <dt>{tc(if left < 0.0 { "overspent" } else { "budgetLeft" }, &[])}</dt>
            <dd>{fmt(Some(&left.abs().to_string()))}{" ₽"}</dd>
            {per_result}
            {shortfall}
            {projection}
        </dl>
    }
}

fn progress_row(interval: &ForecastIntervalProgress) -> impl IntoView + use<> {
    let days = translate(
        "forecasting.planContext.daysLeft",
        Options {
            count: Some(interval.days_left as f64),
            ..Default::default()
        },
    );
    let value = |key: &str, value: Option<&str>| tc(key, &[("value", &fmt(value))]);
    let through = interval.complete_through.map(|date| {
        let current = interval.current_daily.as_deref();
        let required = interval.required_daily.as_deref();
        view! {
            <p class="mt-1 text-ink-muted">
                {tc("through", &[("date", &fmt_date(Some(date)))])}{" · "}
                {current.map(|v| value("currentDaily", Some(v)))}
                {required.map(|v| format!(" · {}", value("requiredDaily", Some(v))))}
            </p>
        }
    });
    view! {
        <li class="rounded-md border border-line p-2">
            <p class="font-medium">
                {dates(&interval.period)}{" · "}{tc(&format!("status.{}", interval.status.as_str()), &[])}
            </p>
            <p class="mt-1 flex flex-wrap gap-x-3 gap-y-1 tabular-nums">
                <span>{value("minimum", Some(&interval.minimum))}</span>
                <span>{value("observed", interval.actual.as_deref())}</span>
                <span>{value("remaining", interval.remaining.as_deref())}</span>
                <span>{days}</span>
            </p>
            {through}
        </li>
    }
}

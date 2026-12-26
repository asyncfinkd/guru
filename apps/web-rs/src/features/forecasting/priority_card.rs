//! The recommended action with its evidence, alternatives and history. Port of
//! `priority-action.tsx`: React only shows its `detailsOnly` form, the action
//! itself is in the overview.

use guru_contracts::{
    AcceptedAction, AladdinConfirmInput, CurrentForecast, EvidenceSource, GateSlug,
    LifecycleAdvice, PriorityAction, Uuid,
};
use leptos::{ev::SubmitEvent, html, prelude::*};

use super::aladdin::{confirm_or_reset, restore_focus_after_refusal};
use super::links::TargetLink;
use super::page::ForecastScope;
use super::priority_evidence::{alternatives, context, decision, decisive, tp};
use super::targets::Target;
use crate::features::evaluation::format::{fmt, fmt_date, fmt_date_time};
use crate::features::evaluation::links::recommendation_iteration_hash;
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::features::traffic::service::latest;
use crate::i18n::t;

fn advice_line(advice: &LifecycleAdvice) -> impl IntoView + use<> {
    let followup = advice.followup.as_ref().map(|next| {
        format!(
            " · {} · {} · {}",
            next.offer, next.channel, next.restriction
        )
    });
    view! {
        <p class="text-xs text-ink-muted">
            {t(&format!("lifecycle.advice_{}", advice.kind.as_str()))}{" · N="}
            {advice.sample_size.to_string()}{" ·"}{" "}{advice.source.clone()}{" · "}
            {fmt_date(Some(advice.review_on))}{followup}
        </p>
    }
}

#[component]
pub fn PriorityDetails(
    scope: ForecastScope,
    current: Memo<Option<CurrentForecast>>,
    priority: Memo<PriorityAction>,
) -> impl IntoView {
    let action = Save::new(scope.project);
    let (accept_button, remember_focus) = restore_focus_after_refusal(action);
    let choice = Memo::new(move |_| priority.with(|priority| priority.choice.clone()));
    let advice = Memo::new(move |_| {
        let lifecycle = choice.with(|choice| {
            decisive(choice).is_some_and(|item| item.source == EvidenceSource::Lifecycle)
        });
        let advice = current.with(|current| current.as_ref()?.lifecycle_advice.clone());
        advice.filter(|_| !lifecycle)
    });
    let stage = move || {
        let group = if scope.product.is_some() {
            "productStage"
        } else {
            "stage"
        };
        let stage = choice.with(|choice| choice.stage);
        t(&format!("forecasting.funnel.{group}.{}", stage.as_str()))
    };
    let object = move || {
        let name = scope.name.get();
        name.unwrap_or_else(|| t("forecasting.aladdin.companyScope"))
    };
    let campaign = move || {
        current.with(|current| {
            current.as_ref().map(|current| {
                let tool = t(&format!("evaluation.tools.{}.label", current.tool.as_str()));
                format!(" · {tool} · {}", current.campaign.name)
            })
        })
    };
    let review = move || {
        choice.with(|choice| {
            let metric = choice.metric.map_or_else(
                || tp("goalMetric", &[]),
                |metric| t(&format!("forecasting.funnel.metric.{}", metric.as_str())),
            );
            let date = fmt_date(Some(choice.review_on));
            tp("review", &[("date", &date), ("metric", &metric)])
        })
    };
    let can_confirm = Memo::new(move |_| priority.with(|priority| priority.can_confirm));
    let accepted = Memo::new(move |_| priority.with(|priority| priority.accepted));
    let accept = move |_| {
        remember_focus();
        let id = priority.with_untracked(|priority| priority.id.clone());
        let body = AladdinConfirmInput {
            id,
            iteration_id: None,
        };
        confirm_or_reset(scope, action, Some(body));
    };
    let history = Memo::new(move |_| priority.with(|priority| priority.history.clone()));
    let recorded = Memo::new(move |_| history.with(|history| !history.is_empty()));
    let keys = move || history.with(|history| history.iter().map(record_key).collect::<Vec<_>>());
    view! {
        <section class="flex flex-col gap-3 rounded-lg border border-line p-4 text-sm">
            <h3 class="font-semibold">{tp("title", &[])}</h3>
            <p class="text-ink-muted">
                {move || tp(&format!("why.{}", choice.with(|choice| choice.kind.as_str())), &[])}
            </p>
            {move || advice.with(|advice| advice.as_ref().map(advice_line))}
            {move || choice.with(|choice| decision(scope, choice))}
            <p class="text-xs text-ink-muted">{stage}</p>
            <p>{object}{campaign}</p>
            <p>{review}</p>
            <div class="flex flex-wrap items-center gap-3">
                <Show when=move || can_confirm.get()>
                    <button type="button" node_ref=accept_button disabled=move || action.pending.get() on:click=accept
                        class="rounded-lg border border-line px-3 py-1.5">
                        {tp("accept", &[])}
                    </button>
                </Show>
                <Show when=move || accepted.get()>
                    <span class="text-status-ready">{tp("accepted", &[])}</span>
                </Show>
            </div>
            {move || action.error.get().map(|error| view! {
                <p role="alert" class="text-status-problem">{error_message(&error)}</p>
            })}
            <details class="text-xs">
                <summary class="cursor-pointer">{tp("alternatives", &[])}</summary>
                {move || choice.with(|choice| alternatives(scope, choice))}
                {move || choice.with(|choice| context(scope, choice))}
            </details>
            <Show when=move || recorded.get()>
                <details class="text-xs">
                    <summary class="cursor-pointer">{tp("history", &[])}</summary>
                    <For each=keys key=|key| key.clone() let:key>
                        <Record scope action record=latest(move || {
                            history.with(|rows| rows.iter().find(|row| record_key(row) == key).cloned())
                        }) />
                    </For>
                </details>
            </Show>
        </section>
    }
}

fn record_key(record: &AcceptedAction) -> (String, i64) {
    let accepted = record.accepted_at.timestamp_micros();
    (record.id.clone(), accepted)
}

#[component]
fn Record(scope: ForecastScope, action: Save, record: Memo<AcceptedAction>) -> impl IntoView {
    let withdrawn = move || {
        let withdrawn = record.with(|record| record.withdrawn_at.is_some());
        withdrawn.then(|| format!(" · {}", tp("withdrawn", &[])))
    };
    let read = move |get: fn(&AcceptedAction) -> String| move || record.with(get);
    let linked = Memo::new(move |_| record.with(|record| record.iteration.clone()));
    let has_link = Memo::new(move |_| linked.with(Option::is_some));
    let iteration = move || {
        let iteration = linked.get()?;
        let tool = record.with(|record| record.tool);
        let hash = recommendation_iteration_hash(tool, scope.product, iteration.id);
        let status = format!(
            "evaluation.blocks.journal.iterationStatuses.{}",
            iteration.status
        );
        let outcome = Some(iteration.outcome).filter(|outcome| !outcome.is_empty());
        Some(view! {
            <TargetLink project=scope.project label=Signal::stored(iteration.after)
                target=Signal::stored(Target::at(GateSlug::Evaluation, hash)) />
            <p>{t(&status)}{" "}{"· "}{outcome.unwrap_or_else(|| tp("noOutcome", &[]))}</p>
            <p class="text-ink-muted">{tp("journalEvidence", &[])}</p>
        })
    };
    view! {
        <section class="mt-2 flex flex-col gap-2 rounded border border-line p-3">
            <p>
                {read(|record| fmt_date_time(&record.accepted_at))}{" ·"}{" "}
                {read(|record| tp(&format!("kind.{}", record.kind.as_str()), &[]))}
                {withdrawn}
            </p>
            <p class="text-ink-muted">
                {read(|record| t(&format!("evaluation.tools.{}.label", record.tool.as_str())))}{" ·"}{" "}
                {read(|record| fmt_date(Some(record.period.start)))}{" — "}
                {read(|record| fmt_date(Some(record.period.end)))}{" ·"}{" "}
                {read(|record| ta("forecasting.planContext.goalVersion",
                    &[("version", &record.goal_version.to_string())]))}
            </p>
            <p>{read(|record| tp("previous", &[
                ("fact", &fmt(record.previous_actual.as_deref())),
                ("gap", &fmt(record.previous_gap.as_deref())),
            ]))}</p>
            <Show when=move || has_link.get() fallback=move || view! { <LinkChange scope action record /> }>
                {iteration}
            </Show>
        </section>
    }
}

/// The recorded change of Gate 4 that carried the action out.
#[component]
fn LinkChange(scope: ForecastScope, action: Save, record: Memo<AcceptedAction>) -> impl IntoView {
    let select = NodeRef::<html::Select>::new();
    let options = Memo::new(move |_| record.with(|record| record.available_iterations.clone()));
    let any = Memo::new(move |_| options.with(|options| !options.is_empty()));
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let value = select.get_untracked().map(|select| select.value());
        let Some(iteration) = value.and_then(|value| value.parse::<Uuid>().ok()) else {
            return;
        };
        let body = AladdinConfirmInput {
            id: record.with_untracked(|record| record.id.clone()),
            iteration_id: Some(iteration),
        };
        confirm_or_reset(scope, action, Some(body));
    };
    let status = move || {
        let invalid = record.with(|record| record.invalid_iteration);
        tp(if invalid { "invalidLink" } else { "notLinked" }, &[])
    };
    view! {
        <p>{status}</p>
        <Show when=move || any.get()>
            <form on:submit=submit class="flex flex-wrap gap-2">
                <select node_ref=select name="iteration" aria-label=tp("chooseChange", &[]) required
                    class="max-w-full rounded border border-line bg-surface p-1">
                    <option value="">{tp("chooseChange", &[])}</option>
                    <For each=move || options.get() key=|option| (option.id, option.change_date, option.after.clone()) let:option>
                        <option value=option.id.to_string()>
                            {fmt_date(Some(option.change_date))}{" · "}{option.after.clone()}
                        </option>
                    </For>
                </select>
                <button type="submit" disabled=move || action.pending.get()
                    class="rounded border border-line px-2 py-1">
                    {tp("linkChange", &[])}
                </button>
            </form>
        </Show>
    }
}

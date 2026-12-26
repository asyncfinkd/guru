//! What a decision rests on and what else was considered. Port of
//! `priority-evidence.tsx`.

use guru_contracts::{
    ActionChoice, ActionEvidence, EvidenceKind, EvidenceSource, FormatAssessment,
};
use leptos::prelude::*;

use super::links::PrioritySourceLink;
use super::page::ForecastScope;
use super::priority_target::contextual_target;
use crate::features::evaluation::format::{fmt, fmt_date};
use crate::features::starting_point::company::ta;
use crate::i18n::t;

pub(super) fn tp(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("forecasting.priority.{key}"), args)
}

pub(super) fn decisive(choice: &ActionChoice) -> Option<&ActionEvidence> {
    choice.evidence.get(usize::try_from(choice.decisive?).ok()?)
}

/// The chosen format and the evidence that decided.
pub(super) fn decision(scope: ForecastScope, choice: &ActionChoice) -> impl IntoView + use<> {
    let selected = choice.formats.iter().find(|format| format.selected);
    view! {
        {selected.map(|format| view! {
            <p class="text-xs text-ink-muted">
                {tp(&format!("certainty.{}", format.certainty.as_str()), &[])}{" ·"}{" "}
                {tp(&format!("reason.{}", format.reason.as_str()), &[])}
            </p>
        })}
        {decisive(choice).map(|item| evidence_row(scope, item, true))}
    }
}

pub(super) fn context(scope: ForecastScope, choice: &ActionChoice) -> impl IntoView + use<> {
    let decisive = choice.decisive;
    let rows = choice.evidence.iter().enumerate();
    let rows: Vec<_> = rows
        .filter(|(index, _)| decisive != Some(*index as u64))
        .map(|(_, item)| evidence_row(scope, item, false))
        .collect();
    view! {
        <section class="mt-3 space-y-2">
            <h4 class="font-medium">{tp("context", &[])}</h4>
            {rows.is_empty().then(|| view! { <p>{tp("contextMissing", &[])}</p> })}
            {rows}
        </section>
    }
}

fn evidence_row(
    scope: ForecastScope,
    item: &ActionEvidence,
    primary: bool,
) -> impl IntoView + use<> {
    let field = item.field.as_deref().filter(|field| !field.is_empty());
    let object = field.and_then(|field| match item.kind {
        EvidenceKind::ToolUnavailable => Some(t(&format!("evaluation.tools.{field}.label"))),
        EvidenceKind::FormatUnavailable => {
            Some(t(&format!("implementation.plan.rows.{field}.label")))
        }
        _ => None,
    });
    let items = &item.items;
    let content = if item.source == EvidenceSource::PublishedPage {
        let part = |index: usize| {
            let text = items.get(index).filter(|text| !text.is_empty());
            text.cloned().unwrap_or_else(|| "—".into())
        };
        Some(
            view! {
                <dl class="mt-1 grid gap-1">
                    <div><dt>{tp("expected", &[])}</dt><dd class="break-words">{part(0)}</dd></div>
                    <div><dt>{tp("observed", &[])}</dt><dd class="break-words">{part(1)}</dd></div>
                </dl>
            }
            .into_any(),
        )
    } else {
        (!items.is_empty())
            .then(|| view! { <p class="break-words">{items.join(" · ")}</p> }.into_any())
    };
    let observation = item.observation.as_ref().map(|own| {
        let text = tp(
            "wordstat",
            &[
                ("count", &fmt(Some(&own.count.to_string()))),
                ("region", &own.region),
                ("start", &fmt_date(Some(own.period_start))),
                ("end", &fmt_date(Some(own.period_end))),
                ("type", &own.query_type),
            ],
        );
        view! { <p class="text-ink-muted">{text}</p> }
    });
    let ground = if primary {
        "bg-brand-soft"
    } else {
        "bg-surface"
    };
    view! {
        <div class=format!("rounded border border-line p-2 text-xs {ground}")>
            <p class="font-medium">
                {primary.then(|| format!("{} · ", tp("decisionEvidence", &[])))}
                {tp(&format!("evidence.{}", item.kind.as_str()), &[])}
                {object.map(|object| format!(" · {object}"))}
            </p>
            <p class="text-ink-muted">
                {tp(&format!("certainty.{}", item.certainty.as_str()), &[])}
                {item.checked_on.map(|date| format!(" · {}", fmt_date(Some(date))))}
            </p>
            {item.scheduled_on.map(|date| view! {
                <p>{tp("plannedPublication", &[("date", &fmt_date(Some(date)))])}</p>
            })}
            {content}
            {observation}
            <PrioritySourceLink project=scope.project product=scope.product
                target=Signal::stored(contextual_target(item, scope.product.is_some()))
                label=Signal::stored(t("forecasting.funnel.sourceLink"))
                class="text-brand underline text-xs" />
        </div>
    }
}

pub(super) fn alternatives(scope: ForecastScope, choice: &ActionChoice) -> impl IntoView + use<> {
    let known = |value: &Option<String>| {
        value
            .as_deref()
            .map_or_else(|| tp("certainty.unknown", &[]), |value| fmt(Some(value)))
    };
    let options = choice.alternatives.iter().map(|option| {
        let assessment = tp(
            "assessment",
            &[
                ("projected", &known(&option.projected_result)),
                ("spend", &known(&option.additional_ad_spend)),
                ("profit", &known(&option.profit_change)),
                ("date", &fmt_date(Some(option.review_on))),
            ],
        );
        view! {
            <div class="rounded border border-line p-2">
                <dt class="font-medium">
                    {tp(&format!("option.{}", option.kind.as_str()), &[])}
                    {option.selected.then(|| format!(" · {}", tp("selected", &[])))}
                </dt>
                <dd class="text-ink-muted">{tp(&format!("reason.{}", option.reason.as_str()), &[])}</dd>
                <dd>{assessment}</dd>
            </div>
        }
    });
    let formats = choice.formats.iter().map(|format| {
        let evidence = format
            .evidence
            .and_then(|index| choice.evidence.get(usize::try_from(index).ok()?));
        format_row(scope, format, evidence)
    });
    view! {
        <section class="space-y-2">
            {choice.remaining_budget.as_deref().map(|budget| view! {
                <p>{tp("remainingBudget", &[("budget", &fmt(Some(budget)))])}</p>
            })}
            <dl class="grid gap-2">{options.collect_view()}</dl>
            {(!choice.formats.is_empty()).then(|| view! {
                <dl class="grid gap-2">{formats.collect_view()}</dl>
            })}
            <p class="text-ink-muted">{tp("unknownEffect", &[])}</p>
        </section>
    }
}

fn format_row(
    scope: ForecastScope,
    format: &FormatAssessment,
    evidence: Option<&ActionEvidence>,
) -> impl IntoView + use<> {
    let availability = match format.available_resource {
        Some(true) => "available",
        Some(false) => "unavailable",
        None => "unknown",
    };
    view! {
        <div class="rounded border border-line p-2">
            <dt class="font-medium">
                {t(&format!("implementation.plan.rows.{}.label", format.row.as_str()))}
                {format.selected.then(|| format!(" · {}", tp("selected", &[])))}
            </dt>
            <dd>
                {tp(&format!("resource.{availability}"), &[])}{" ·"}{" "}
                {tp(&format!("certainty.{}", format.certainty.as_str()), &[])}{" ·"}{" "}
                {tp(&format!("reason.{}", format.reason.as_str()), &[])}
            </dd>
            {format.scheduled_on.map(|date| view! {
                <dd>{tp("plannedPublication", &[("date", &fmt_date(Some(date)))])}</dd>
            })}
            {evidence.map(|item| view! {
                <dd>
                    <PrioritySourceLink project=scope.project product=scope.product
                        target=Signal::stored(contextual_target(item, scope.product.is_some()))
                        label=Signal::stored(t("forecasting.funnel.sourceLink")) />
                </dd>
            })}
        </div>
    }
}

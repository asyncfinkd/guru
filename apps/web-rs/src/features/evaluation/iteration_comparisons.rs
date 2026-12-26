//! The report windows and evidence used to compare one journal iteration.

use guru_contracts::{EvalChangeWindow, EvalIteratedComparison, EvalIterationMetric as Metric};
use leptos::prelude::*;

use super::format::{fmt, fmt_date};
use crate::i18n::{Options, t, translate};

const PATH: &str = "evaluation.blocks.compare.iterations";

fn tr(key: &str) -> String {
    t(&format!("{PATH}.{key}"))
}

pub(super) fn iteration_comparisons(rows: &[EvalIteratedComparison]) -> impl IntoView + use<> {
    (!rows.is_empty()).then(|| {
        view! {
            <section class="flex flex-col gap-2">
                <h5 class="font-semibold">{tr("title")}</h5>
                {rows.iter().map(comparison).collect_view()}
            </section>
        }
    })
}

fn comparison(row: &EvalIteratedComparison) -> impl IntoView + use<> {
    let evidence = row.evidence.as_ref();
    let unit = match row.metric {
        Some(Metric::Cpa | Metric::Cpl | Metric::Spend) => evidence
            .filter(|evidence| !evidence.currency.is_empty())
            .map_or(String::new(), |evidence| format!(" {}", evidence.currency)),
        Some(Metric::Ctr | Metric::Cr) => "%".to_owned(),
        _ => String::new(),
    };
    let metric = row.metric.map(|metric| {
        format!(
            " · {}",
            t(&format!(
                "evaluation.blocks.journal.targetMetrics.{}",
                metric.as_str()
            ))
        )
    });
    let campaign = if row.campaign.is_empty() {
        tr("withoutCampaign")
    } else {
        row.campaign.clone()
    };
    let evidence_readout = evidence.map(|evidence| view! {
        <span class="break-words text-ink-muted">{evidence.page_url.clone()}{(!evidence.goal.is_empty()).then(|| format!(" · {}", evidence.goal))}</span>
    });
    let period_readout = row
        .before
        .as_ref()
        .zip(row.after.as_ref())
        .map(|(before, after)| {
            let before = period_column(
                "before",
                before,
                row.delta.as_ref().map(|delta| delta.before.as_str()),
                &unit,
                evidence.map(|evidence| evidence.before_source.as_str()),
            );
            let after = period_column(
                "after",
                after,
                row.delta.as_ref().map(|delta| delta.after.as_str()),
                &unit,
                evidence.map(|evidence| evidence.after_source.as_str()),
            );
            view! { <dl class="grid gap-2 sm:grid-cols-2">{before}{after}</dl> }
        });
    let change = row.delta.as_ref().map(|delta| view! {
        <p>{tr("change")}{" "}{fmt(Some(&delta.absolute))}{unit.clone()}
            {delta.relative_percent.as_deref().map(|relative| format!(" ({}%)", fmt(Some(relative))))}
        </p>
    });
    view! {
        <article class="flex flex-col gap-1 rounded border border-line p-3 text-xs">
            <a href=format!("#evaluation-iteration-{}", row.iteration_id)
                class="font-medium text-accent underline-offset-2 hover:underline">
                {campaign}{" · "}{fmt_date(Some(row.change_date))}{metric}
            </a>
            {evidence_readout}{period_readout}{change}
            {evidence.is_some_and(|evidence| evidence.business_records).then(|| view! {
                <p class="text-ink-muted">{tr("business")}</p>
            })}
            {row.reason.map(|reason| view! { <p class="text-ink-muted">{tr(&format!("reasons.{}", reason.as_str()))}</p> })}
            {(!row.overlapping_changes.is_empty()).then(|| view! {
                <p class="text-ink-muted">{translate(&format!("{PATH}.overlap"), Options { count: Some(row.overlapping_changes.len() as f64), ..Options::default() })}</p>
            })}
        </article>
    }
}

fn period_column(
    label: &str,
    window: &EvalChangeWindow,
    amount: Option<&str>,
    unit: &str,
    source: Option<&str>,
) -> impl IntoView + use<> {
    let range = format!(
        "{} — {}",
        fmt_date(Some(window.start)),
        fmt_date(Some(window.end))
    );
    view! {
        <div>
            <dt class="text-ink-muted">{tr(label)}{" · "}{range}</dt>
            {amount.map(|value| view! { <dd>{fmt(Some(value))}{unit.to_owned()}</dd> })}
            {source.map(|source| view! { <dd class="text-ink-muted">{source.to_owned()}</dd> })}
        </div>
    }
}

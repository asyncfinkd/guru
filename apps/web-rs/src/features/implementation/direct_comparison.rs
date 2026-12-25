//! «Сверка с объявлением»: an ad of GURU beside the linked one in Direct. Port of
//! `direct-ad-comparison.tsx`.

use guru_contracts::{
    DirectAdComparedField, DirectAdComparison, DirectAdComparisonReason as Reason,
    DirectAdComparisonState as State, DirectAdComparisonStatus as Status, DirectAdField,
};
use leptos::prelude::*;
use serde_json::Value;

use super::search_direct::moment;
use crate::features::starting_point::company::ta;
use crate::i18n::{Options, t, translate};

const K: &str = "implementation.directAdLinks.comparison";

fn tk(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

/// The browser keeps the block open while another answer changes its content.
#[component]
pub fn AdComparison(
    comparison: Memo<DirectAdComparison>,
    read_failed: Memo<bool>,
) -> impl IntoView {
    let line = |key: &str, name: &str, value: &str| ta(&format!("{K}.{key}"), &[(name, value)]);
    let summary = move || comparison.with(|of| line("summary", "id", &of.ad_id));
    let version = move || comparison.with(|of| line("version", "revision", &of.local_revision));
    let observed = move || {
        comparison.with(|of| of.observed_at).map(|at| {
            let at = at.to_rfc3339();
            let text = line("observedAt", "date", &moment(&at));
            view! { <time datetime=at>{text}</time> }
        })
    };
    let result = move || {
        let state = comparison.with(|of| of.state);
        if state != State::Current {
            let text = tk(&format!("state.{}", state.as_str()));
            return view! { <p>{text}</p> }.into_any();
        }
        if read_failed.get() {
            return view! { <p>{tk("refreshFailed")}</p> }.into_any();
        }
        let rows = comparison.with(|of| of.fields.clone());
        let rows = rows.into_iter().map(field).collect_view();
        view! { <ul class="divide-y divide-line">{rows}</ul> }.into_any()
    };
    view! {
        <details class="rounded-lg border border-line">
            <summary class="cursor-pointer px-3 py-2 font-medium">{summary}</summary>
            <div class="flex flex-col gap-2 border-t border-line px-3 py-2">
                <div class="flex flex-wrap gap-x-3 gap-y-1 text-ink-muted">
                    <span>{version}</span>
                    {observed}
                </div>
                {result}
            </div>
        </details>
    }
}

fn field(row: DirectAdComparedField) -> impl IntoView {
    let button = row.field == DirectAdField::Button;
    let display = |value: Option<&String>| match value {
        None => tk("status.unknown"),
        Some(value) if button => {
            let default = Value::String(value.clone());
            translate(
                &format!("implementation.paidTools.rsya.ads.ctaOptions.{value}"),
                Options {
                    default_value: Some(&default),
                    ..Default::default()
                },
            )
        }
        Some(value) if value.is_empty() => tk("noParameters"),
        Some(value) => value.clone(),
    };
    let tone = match row.status {
        Status::Matches => "text-status-ready",
        Status::Differs => "text-status-work",
        Status::Unknown => "text-ink-muted",
    };
    let named = row.local.as_ref().is_some_and(|local| !local.is_empty());
    let both = (row.status == Status::Differs || (button && named)).then(|| {
        view! {
            <dl class="grid gap-y-1 break-all sm:grid-cols-[auto_1fr] sm:gap-x-3">
                <dt class="text-ink-muted">{tk("local")}</dt>
                <dd>{display(row.local.as_ref())}</dd>
                <dt class="text-ink-muted">{tk("source")}</dt>
                <dd>{display(row.direct.as_ref())}</dd>
            </dl>
        }
    });
    let reason = row.reason.map(|reason| {
        let text = if button && reason == Reason::SourceMissing {
            tk("buttonUnavailable")
        } else {
            tk(&format!("reason.{}", reason.as_str()))
        };
        view! { <p class="text-ink-muted">{text}</p> }
    });
    view! {
        <li class="flex flex-col gap-1 py-2">
            <div class="flex flex-wrap justify-between gap-2 font-medium">
                <span>{tk(&format!("field.{}", row.field.as_str()))}</span>
                <span class=tone>{tk(&format!("status.{}", row.status.as_str()))}</span>
            </div>
            {both}
            {reason}
        </li>
    }
}

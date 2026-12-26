//! «Исходные факты». Port of `baseline-facts.tsx`.

use guru_contracts::{ForecastBaseline, ForecastBaselineStatus, GateSlug, Uuid};
use leptos::prelude::*;
use leptos_router::components::A;

use crate::features::evaluation::format::{fmt, fmt_date};
use crate::features::reports::page_facts::ReportPageFacts;
use crate::features::starting_point::company::ta;
use crate::features::traffic::ui::gate_path;

fn tb(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("forecasting.baselineFacts.{key}"), args)
}

pub fn baseline_facts(project: Uuid, baseline: Option<ForecastBaseline>) -> impl IntoView {
    let body = match baseline {
        None => {
            view! { <p class="text-sm text-ink-muted">{tb("periodMissing", &[])}</p> }.into_any()
        }
        Some(baseline) => facts(project, baseline).into_any(),
    };
    view! {
        <section class="flex flex-col gap-3">
            <h3 class="text-sm font-semibold">{tb("title", &[])}</h3>
            {body}
        </section>
    }
}

fn facts(project: Uuid, baseline: ForecastBaseline) -> impl IntoView {
    let campaign = baseline.status == ForecastBaselineStatus::PaidScopeUnconfirmed;
    let cost = match baseline.cpl.as_deref() {
        Some(cpl) => {
            let text = tb("cpl", &[("value", &fmt(Some(cpl)))]);
            view! { <p class="text-sm font-medium">{text}</p> }.into_any()
        }
        None => {
            let text = tb(&format!("status.{}", baseline.status.as_str()), &[]);
            view! { <p class="text-sm text-ink-muted">{text}</p> }.into_any()
        }
    };
    let empty = baseline.facts.is_empty();
    let (gate, label) = if campaign {
        (GateSlug::Implementation, "plan")
    } else {
        (GateSlug::Evaluation, "source")
    };
    view! {
        <p class="text-sm text-ink-muted">
            {fmt_date(Some(baseline.period.start))}{" — "}{fmt_date(Some(baseline.period.end))}
        </p>
        {cost}
        {(!empty).then(|| view! {
            <ReportPageFacts project facts=baseline.facts show_previous=false />
        })}
        {(campaign || empty).then(|| view! {
            <A href=gate_path(project, gate)
                attr:class="self-start text-sm font-medium text-brand underline underline-offset-2">
                {tb(label, &[])}
            </A>
        })}
    }
}

//! The measured results of pages. Port of `report-page-facts.tsx`.

use guru_contracts::{
    GateSlug, ReportFactMetric, ReportFactSource, ReportMetricValue, ReportPageFact, Uuid,
};
use leptos::prelude::*;
use leptos_router::components::A;

use crate::features::analytics::unit_economics_view::number;
use crate::features::evaluation::format::{fmt, fmt_date, fmt_date_time, fmt_digits};
use crate::features::evaluation::links::{page_fact_hash, report_fact_hash};
use crate::features::starting_point::company::ta;
use crate::features::traffic::ui::gate_path;
use crate::i18n::t;

fn td(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("reports.sections.dynamics.{key}"), args)
}

/// The facts of one answer never change in place.
#[component]
pub fn ReportPageFacts(
    project: Uuid,
    facts: Vec<ReportPageFact>,
    #[prop(default = true)] show_previous: bool,
) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3">
            {facts.into_iter().map(|fact| page_result(project, fact, show_previous)).collect_view()}
        </div>
    }
}

fn page_result(project: Uuid, fact: ReportPageFact, show_previous: bool) -> impl IntoView {
    let scope = fact.scope;
    let landing = matches!(
        scope.source,
        ReportFactSource::Metrika | ReportFactSource::Webmaster
    );
    let present = |text: Option<String>| text.filter(|text| !text.is_empty());
    let object = td(
        if scope.product_id.is_some() {
            "product"
        } else {
            "company"
        },
        &[],
    );
    let hash = if landing {
        page_fact_hash(scope.tool, scope.product_id, &scope.page_key)
    } else {
        report_fact_hash(scope.tool, scope.product_id)
    };
    let rows = fact.metrics.into_iter();
    view! {
        <article class="flex flex-col gap-2 rounded-lg border border-line p-3 text-xs">
            <h5 class="text-sm font-semibold">{scope.page_name}{" ·"}{" "}{object}</h5>
            <p class="break-all text-ink-muted">{scope.page_url}</p>
            <div class="flex flex-wrap gap-x-3 gap-y-1 text-ink-muted">
                <span>
                    {td(&format!("source.{}", scope.source.as_str()), &[])}
                    {(!landing).then(|| format!(" · {}", t(&format!("evaluation.tools.{}.label", scope.tool.as_str()))))}
                    {present(scope.campaign_id).map(|id| format!(" · № {id}"))}
                </span>
                <span>{fact.source_detail}{present(scope.account).map(|account| format!(" · {account}"))}</span>
                <span>{fmt_date(Some(fact.period.start))}{" — "}{fmt_date(Some(fact.period.end))}</span>
                <span>{td("through", &[("date", &fmt_date(Some(fact.complete_through)))])}</span>
                <span>{td("checked", &[("date", &fmt_date_time(&fact.checked_at))])}</span>
            </div>
            <dl class="grid gap-y-2 sm:grid-cols-[minmax(12rem,auto)_1fr] sm:gap-x-5">
                {rows.map(|row| metric_row(row, show_previous)).collect_view()}
            </dl>
            <A href=format!("{}#{hash}", gate_path(project, GateSlug::Evaluation))
                attr:class="self-start font-medium text-brand underline underline-offset-2">
                {td("openSource", &[])}
            </A>
        </article>
    }
}

fn metric_row(row: ReportMetricValue, show_previous: bool) -> impl IntoView {
    let digits = if row.metric == ReportFactMetric::AdSpend {
        2
    } else {
        0
    };
    let previous = show_previous.then(|| match row.previous {
        None => view! { <span class="text-ink-muted">{td("noPrevious", &[])}</span> }.into_any(),
        Some(previous) => {
            let was = td(
                "previous",
                &[
                    ("value", &fmt_digits(Some(&previous.value), digits)),
                    ("unit", &row.unit),
                    ("start", &fmt_date(Some(previous.period.start))),
                    ("end", &fmt_date(Some(previous.period.end))),
                ],
            );
            let change = match previous.percent.as_deref() {
                None => td("percentUnknown", &[]),
                Some(percent) => {
                    let sign = if number(percent) > 0.0 { "+" } else { "" };
                    format!("{sign}{}%", fmt(Some(percent)))
                }
            };
            view! { <span class="text-ink-muted">{was}{" · "}{change}</span> }.into_any()
        }
    });
    view! {
        <dt>{td(&format!("metric.{}", row.metric.as_str()), &[])}</dt>
        <dd class="flex flex-wrap items-baseline gap-x-3 gap-y-1 tabular-nums">
            <span class="font-medium">{fmt_digits(Some(&row.value), digits)}{" · "}{row.unit}</span>
            {previous}
        </dd>
    }
}

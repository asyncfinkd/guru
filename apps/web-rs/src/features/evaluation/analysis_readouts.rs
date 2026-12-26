//! Read-only analytical blocks built from the typed evaluation data.

use guru_contracts::{BlockStatus, EvalImportReportType as Report, EvaluationCatalog};
use leptos::prelude::*;

use super::analysis_blocks::Data;
use super::analysis_table::{NOTE, analysis_table, period};
use super::format::{fmt, fmt_date_time, fmt_digits, percent};
use super::iteration_comparisons::iteration_comparisons;
use crate::features::starting_point::company::{StatusPill, pill_classes};
use crate::i18n::{t, ta};

const CARD: &str = "flex flex-col gap-1 rounded-md border border-line px-3 py-2";

fn path(block: &str) -> String {
    format!("evaluation.blocks.{block}")
}
fn tr(block: &str, key: &str) -> String {
    t(&format!("{}.{key}", path(block)))
}
fn args(block: &str, key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("{}.{key}", path(block)), args)
}
fn rows<const N: usize>(data: impl Iterator<Item = [String; N]>) -> Vec<Vec<AnyView>> {
    data.map(|cells| cells.into_iter().map(|value| value.into_any()).collect())
        .collect()
}
fn optional(value: &str) -> &str {
    if value.is_empty() { "—" } else { value }
}

#[component]
fn Card(
    block: &'static str,
    title: &'static str,
    #[prop(optional)] lead: Option<&'static str>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <section class=CARD>
            <h5 class="text-sm font-medium">{tr(block, title)}</h5>
            {lead.map(|lead| view! { <p class=NOTE>{tr(block, lead)}</p> })}
            {children.map(|children| children())}
        </section>
    }
}

pub(super) fn setup(data: Data) -> impl IntoView {
    move || {
        data.with(|data| {
        let setup = data.as_ref().map(|data| &data.setup);
        let counts = args("setup", "counts", &[
            ("campaigns", &setup.map_or(0, |setup| setup.campaigns).to_string()),
            ("groups", &setup.map_or(0, |setup| setup.groups).to_string()),
            ("ads", &setup.map_or(0, |setup| setup.ads).to_string()),
            ("phrases", &setup.map_or(0, |setup| setup.phrases).to_string()),
        ]);
        let table = rows(setup.into_iter().flat_map(|setup| &setup.rows).map(|row| [
            row.campaign_id.clone(), row.campaign_name.clone(), row.group_id.clone(), row.group_name.clone(),
            row.ad_id.clone(), row.title.clone(), format!("{} / {}", row.phrase_id, row.phrase),
        ]));
        let more = setup.filter(|setup| setup.total_rows > setup.rows.len() as u64).map(|setup| args("setup", "more", &[
            ("shown", &setup.rows.len().to_string()), ("total", &setup.total_rows.to_string()),
        ]));
        view! {
            <Card block="setup" title="recognized"><p class="text-xs">{counts}</p><p class=NOTE>{tr("setup", "key")}</p></Card>
            {analysis_table(&path("setup"), "columns", "empty", table)}
            {more.map(|more| view! { <p class=NOTE>{more}</p> })}
        }
    })
    }
}

fn loaded(on: bool) -> impl IntoView {
    let status = if on {
        BlockStatus::Ready
    } else {
        BlockStatus::NotStarted
    };
    view! {
        <span><span class=format!("shrink-0 rounded-full border px-2 py-0.5 text-xs font-medium {}", pill_classes(status))>
            {tr("input", if on { "loaded" } else { "notLoaded" })}
        </span></span>
    }
}

pub(super) fn input(data: Data) -> impl IntoView {
    move || {
        data.with(|data| {
            let input = data.as_ref().map(|data| &data.input);
            let structure = input.is_some_and(|input| input.structure_loaded);
            let reports = [Report::Perf, Report::Query, Report::Placement]
                .into_iter()
                .map(|report| {
                    let on = input.is_some_and(|input| {
                        input.loaded.contains(&report)
                            || (report == Report::Placement
                                && input.loaded.contains(&Report::SearchPlacement))
                    });
                    let title = tr("input", &format!("reports.{}.title", report.as_str()));
                    let lead = tr("input", &format!("reports.{}.lead", report.as_str()));
                    view! {
                        <section class=CARD>
                            <h5 class="text-sm font-medium">{title}</h5><p class=NOTE>{lead}</p>
                            {loaded(on)}<p class=NOTE>{tr("input", "useImport")}</p>
                        </section>
                    }
                })
                .collect_view();
            let snapshot = rows(
                input
                    .into_iter()
                    .flat_map(|input| &input.snapshots)
                    .map(|row| {
                        [
                            period(Some(row.period_start), Some(row.period_end)),
                            row.campaign.clone(),
                            tr(
                                "input",
                                if row.canonical {
                                    "snapshotStatus.canonical"
                                } else {
                                    "snapshotStatus.kept"
                                },
                            ),
                            fmt(row.spend.as_deref()),
                            fmt(row.impressions.as_deref()),
                            fmt(row.clicks.as_deref()),
                            fmt(row.ctr.as_deref()),
                            fmt(row.leads.as_deref()),
                            fmt(row.cpa.as_deref()),
                            row.source.clone(),
                        ]
                    }),
            );
            view! {
                <Card block="input" title="goals.title" lead="goals.empty" />
                <p class=NOTE>{tr("input", "types")}</p>
                <div class="grid gap-2 sm:grid-cols-3">{reports}</div>
                <Card block="input" title="structure.title" lead="structure.lead">
                    {loaded(structure)}
                </Card>
                <Card block="input" title="snapshots.title" lead="snapshots.lead" />
                {analysis_table(&path("input"), "columns", "empty", snapshot)}
            }
        })
    }
}

pub(super) fn advertising(data: Data) -> impl IntoView {
    move || {
        data.with(|data| {
        let ad = rows(data.iter().flat_map(|data| &data.ad_rows).map(|row| [
            row.campaign.clone(), fmt(Some(&row.spend)), fmt(Some(&row.impressions)), fmt(Some(&row.clicks)),
            fmt(row.ctr.as_deref()), fmt(Some(&row.leads)), fmt(row.cr.as_deref()), fmt(row.cpa.as_deref()),
            tr("ad", &format!("statuses.{}", row.status.as_str())),
        ]));
        let problems = rows(data.iter().flat_map(|data| &data.problems).map(|row| [
            row.campaign.clone(), t(&format!("evaluation.imports.reportTypes.{}", row.report_type.as_str())),
            period(row.period_start, row.period_end), optional(&row.condition).to_owned(),
            fmt(row.spend.as_deref()), fmt(row.impressions.as_deref()), fmt(row.clicks.as_deref()),
            fmt(row.ctr.as_deref()), fmt(row.conversions.as_deref()), fmt(row.cr.as_deref()), fmt(row.cpa.as_deref()),
            tr("ad", &format!("verdicts.{}", row.verdict.as_str())),
        ]));
        view! {
            {analysis_table(&path("ad"), "columns", "empty", ad)}
            <h5 class="text-sm font-medium">{tr("ad", "problems")}</h5><p class=NOTE>{tr("ad", "note")}</p>
            {analysis_table(&path("ad"), "problemColumns", "problemEmpty", problems)}
        }
    })
    }
}

#[component]
pub fn BridgeImportHistory(data: Data, direct: bool) -> impl IntoView {
    move || {
        data.with(|data| {
        let history = rows(data.iter().flat_map(|data| &data.bridge).map(|row| [
            fmt_date_time(&row.created_at), fmt(row.leads.as_deref()), fmt(row.orders.as_deref()),
            fmt(row.lead_to_order.as_deref()), fmt(row.spend.as_deref()), fmt(row.cac.as_deref()),
            fmt(row.revenue.as_deref()), row.source.clone(),
        ]));
        let empty = history.is_empty();
        let table = analysis_table(&path("bridge"), "columns", "empty", history);
        if direct {
            view! {
                <details class="border-t border-line pt-3">
                    <summary class="cursor-pointer text-xs text-ink-muted">{t("evaluation.business.fileImportHistory")}</summary>
                    {table}
                </details>
            }.into_any()
        } else {
            view! { {empty.then(|| view! { <p class=NOTE>{tr("bridge", "none")}</p> })}{table} }.into_any()
        }
    })
    }
}

pub(super) fn finance(data: Data, catalog: Memo<EvaluationCatalog>) -> impl IntoView {
    move || {
        data.with(|data| {
        let f = data.as_ref().map(|data| &data.finance);
        let metrics = [
            ("cpa", f.and_then(|f| f.cpa.as_deref())), ("cac", f.and_then(|f| f.cac.as_deref())),
            ("roas", f.and_then(|f| f.roas.as_deref())), ("drr", f.and_then(|f| f.drr.as_deref())),
        ];
        view! {
            <div class="grid gap-2 sm:grid-cols-4">
                {metrics.into_iter().map(|(metric, value)| {
                    let value = value.filter(|value| !value.is_empty()).map_or_else(|| tr("finance", "unknown"), |value| fmt(Some(value)));
                    view! {
                        <div class=CARD>
                            <span class=NOTE>{tr("finance", &format!("kpi.{metric}.label"))}</span>
                            <strong class="text-sm font-medium">{value}</strong>
                            <small class=NOTE>{tr("finance", &format!("kpi.{metric}.formula"))}</small>
                        </div>
                    }
                }).collect_view()}
            </div>
            <div class=CARD>
                <strong class="text-sm font-medium">{tr("finance", if f.is_some_and(|f| f.ready) { "ready" } else { "decision" })}</strong>
                <p class=NOTE>{f.and_then(|f| f.roi.as_deref()).filter(|value| !value.is_empty()).map_or_else(|| tr("finance", "roi"), |value| args("finance", "roiValue", &[("value", &fmt(Some(value)))]))}</p>
            </div>
            <ul class="flex flex-col gap-1">
                {move || catalog.with(|catalog| catalog.finance_checks.iter().map(|check| {
                    let status = Signal::derive({ let status = check.status; move || status });
                    view! {
                        <li class="flex flex-wrap items-center gap-2 text-xs">
                            <StatusPill status />{tr("finance", &format!("checks.{}", check.check.as_str()))}
                        </li>
                    }
                }).collect_view())}
            </ul>
        }
    })
    }
}

pub(super) fn comparisons(data: Data, direct: bool) -> impl IntoView {
    move || {
        data.with(|data| {
        let compare = rows(data.iter().flat_map(|data| &data.compare).map(|row| [
            row.campaign.clone(), period(Some(row.before_start), Some(row.before_end)), period(Some(row.after_start), Some(row.after_end)),
            format!("{} / {} / {}", fmt(row.before_spend.as_deref()), fmt(row.before_leads.as_deref()), fmt(row.before_cpa.as_deref())),
            format!("{} / {} / {}", fmt(row.after_spend.as_deref()), fmt(row.after_leads.as_deref()), fmt(row.after_cpa.as_deref())),
            percent(row.change.as_deref()).map_or_else(|| "—".to_owned(), |value| format!("{}%", fmt_digits(Some(&value), 1))),
            tr("compare", &format!("conclusions.{}", row.conclusion.as_str())),
        ]));
        let iterations = data.as_ref().filter(|_| direct).map(|data| iteration_comparisons(&data.iteration_comparisons));
        view! {
            {iterations}
            <Card block="compare" title="auto">{analysis_table(&path("compare"), "columns", "empty", compare)}</Card>
        }
    })
    }
}

pub(super) fn decision(data: Data) -> impl IntoView {
    move || {
        data.with(|data| {
        let decisions = rows(data.iter().flat_map(|data| &data.decisions).map(|row| [
            row.campaign.clone(), period(Some(row.period_start), Some(row.period_end)), fmt(row.spend.as_deref()), fmt(row.cpa.as_deref()),
            tr("decision", &format!("recommendations.{}", row.recommendation.as_str())),
        ]));
        view! { <Card block="decision" title="perCampaign">{analysis_table(&path("decision"), "columns", "empty", decisions)}</Card> }
    })
    }
}

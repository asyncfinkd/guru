//! The two Search reports, their saved revisions, metrics, and comparison periods.

use guru_contracts::{
    EvalImportSearchKind, EvalSearchCurrent, EvalSearchDelta, EvalSearchImport, EvalSearchLevel,
    EvalSearchMetric as Metric, EvalSearchPanel, EvaluationTool, Uuid,
};
use guru_ui::Disclosure;
use leptos::leptos_dom::helpers::event_target_value;
use leptos::prelude::*;

use super::approved::ApprovedComparisons;
use super::format::{fmt, fmt_date, fmt_date_time, fmt_digits, percent};
use super::import_flow::{BUTTON, NOTE};
use super::links::page_fact_hash;
use super::tool_groups::Tools;
use crate::features::analytics::unit_economics_view::number;
use crate::features::starting_point::company::error_message;
use crate::features::traffic::latest;
use crate::i18n::{Options, t, ta, translate, translate_value};
use crate::queries::{SearchReportKey, use_api_queries};

const PATH: &str = "evaluation.search";
const DISCLOSURE: &str = "rounded-lg border border-line";
const SUMMARY: &str = "cursor-pointer px-3 py-2 text-sm font-medium";
const CELL: &str = "px-2 py-1";
const PAGE: usize = 50;
const KEY_METRICS: [Metric; 7] = [
    Metric::Spend,
    Metric::Impressions,
    Metric::Clicks,
    Metric::Ctr,
    Metric::Cpc,
    Metric::Conversions,
    Metric::Cpa,
];
const ALL_METRICS: [Metric; 14] = [
    Metric::Impressions,
    Metric::Clicks,
    Metric::Spend,
    Metric::Ctr,
    Metric::Cpc,
    Metric::Conversions,
    Metric::Cr,
    Metric::Cpa,
    Metric::BounceRate,
    Metric::DirectRevenue,
    Metric::DirectOrders,
    Metric::DirectProfit,
    Metric::DirectRoi,
    Metric::DirectDrr,
];
const SECTIONS: [&str; 4] = ["history", "metrics", "trend", "analysis"];

fn tr(key: &str) -> String {
    t(&format!("{PATH}.{key}"))
}
fn args(key: &str, values: &[(&str, &str)]) -> String {
    ta(&format!("{PATH}.{key}"), values)
}
fn metric_name(metric: &str) -> String {
    tr(&format!("metricNames.{metric}"))
}

fn import_key(item: &EvalSearchImport) -> (Uuid, Option<Uuid>) {
    (item.id, item.registry_campaign_id)
}

fn section_id(kind: EvalImportSearchKind, product: Option<Uuid>, section: &str) -> Option<String> {
    (kind == EvalImportSearchKind::Search && section == "history")
        .then(|| page_fact_hash(EvaluationTool::YandexSearch, product, "history"))
}

#[component]
pub fn SearchPanel(
    tools: Tools,
    kind: EvalImportSearchKind,
    campaign: Option<Uuid>,
    panel: Memo<Option<EvalSearchPanel>>,
    #[prop(optional)] import_control: Option<Children>,
    #[prop(optional_no_strip)] diagnostics: Option<Callback<EvalSearchImport, AnyView>>,
) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let opened = RwSignal::new(None::<EvalSearchImport>);
    let newest = Memo::new(move |_| panel.with(|panel| panel.as_ref()?.current.clone()));
    let target = Memo::new(move |_| {
        opened.get().or_else(|| {
            if let Some(campaign) = campaign {
                panel.with(|panel| {
                    panel
                        .as_ref()?
                        .imports
                        .iter()
                        .find(|item| {
                            item.registry_campaign_id == Some(campaign) && !item.superseded
                        })
                        .cloned()
                })
            } else {
                newest.with(|newest| newest.as_ref().map(|report| report.import.clone()))
            }
        })
    });
    let matches_newest = Memo::new(move |_| {
        target.with(|target| {
            newest.with(|newest| {
                target
                    .as_ref()
                    .zip(newest.as_ref())
                    .is_some_and(|(target, newest)| {
                        import_key(target) == import_key(&newest.import)
                    })
            })
        })
    });
    let cache = queries.cache;
    let query = queries.search_report.observe(move || {
        if matches_newest.get() {
            return None;
        }
        Some(SearchReportKey {
            scope: cache.company_product_key(Some(tools.project), tools.product)?,
            params: target.with(|target| target.as_ref().map(import_key))?,
        })
    });
    let opening = Signal::derive(move || query.enabled.get() && query.fetching.get());
    let failure = Memo::new(move |_| {
        (!matches_newest.get() && target.with(Option::is_some))
            .then(|| query.failure())
            .flatten()
            .map(|error| error_message(&error))
    });
    let current = Memo::new(move |_| {
        if matches_newest.get() {
            return newest.get();
        }
        if target.with(Option::is_none) {
            return None;
        }
        query.data().or_else(|| {
            opened
                .with(Option::is_some)
                .then(|| {
                    newest.get().filter(|newest| {
                        campaign.is_none() || newest.import.registry_campaign_id == campaign
                    })
                })
                .flatten()
        })
    });
    let imports = Memo::new(move |_| {
        panel.with(|panel| {
            panel
                .iter()
                .flat_map(|panel| &panel.imports)
                .filter(|item| campaign.is_none() || item.registry_campaign_id == campaign)
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let project = tools.project;
    let product = tools.product;
    let choose = Callback::new(move |item| opened.set(Some(item)));
    view! {
        <section class="flex flex-col gap-2 rounded-lg border border-line px-4 py-3" data-search-panel=kind.as_str()>
            <header class="flex flex-wrap items-start justify-between gap-2">
                <div>
                    <h4 class="text-sm font-semibold">{tr(&format!("panels.{}.title", kind.as_str()))}</h4>
                    <p class=NOTE>{tr(&format!("panels.{}.lead", kind.as_str()))}</p>
                </div>
                <span role="status" class=NOTE>{move || tr(if opening.get() { "opening" }
                    else if current.with(Option::is_some) { "loaded" } else { "notLoaded" })}</span>
            </header>
            {import_control.map(|control| control())}
            {move || failure.get().map(|error| view! { <p role="alert" class="text-xs text-danger">{error}</p> })}
            <For each=move || current.get().into_iter() key=|report| import_key(&report.import)
                children=move |report| {
                    let key = import_key(&report.import);
                    let report = latest(move || current.get().filter(|report| import_key(&report.import) == key));
                    view! { <LoadedReport current=report project product kind imports opening choose diagnostics /> }
                }
            />
            <Show when=move || current.with(Option::is_none) && failure.with(Option::is_none)>
                {SECTIONS.into_iter().map(|section| view! {
                    <Disclosure attr:id=section_id(kind, product, section) preference=format!("search-section:{section}") class_name=DISCLOSURE>
                        <summary class=SUMMARY>{tr(&format!("sections.{section}"))}</summary>
                        <p class="border-t border-line px-3 py-2 text-xs text-ink-muted">
                            {move || tr(if target.with(Option::is_some) { "opening" } else { "empty" })}
                        </p>
                    </Disclosure>
                }).collect_view()}
            </Show>
            <SearchGuide kind />
        </section>
    }.into_any()
}

#[component]
fn LoadedReport(
    current: Memo<EvalSearchCurrent>,
    project: Uuid,
    product: Option<Uuid>,
    kind: EvalImportSearchKind,
    imports: Memo<Vec<EvalSearchImport>>,
    opening: Signal<bool>,
    choose: Callback<EvalSearchImport>,
    diagnostics: Option<Callback<EvalSearchImport, AnyView>>,
) -> impl IntoView {
    let level = RwSignal::new(0_usize);
    let page = RwSignal::new(0_usize);
    let selected = Memo::new(move |_| {
        level.with(|level| {
            current.with(|current| {
                current
                    .levels
                    .get(*level)
                    .or_else(|| current.levels.first())
                    .cloned()
            })
        })
    });
    let item = Memo::new(move |_| current.with(|current| current.import.clone()));
    let has_level = move || selected.with(Option::is_some);
    view! {
        <div class="flex flex-col gap-2" data-search-loaded="true">
            {move || item.with(report_source)}
            <label class="flex flex-col gap-1 text-xs font-medium">
                {tr("level")}
                <select class="rounded-md border border-line bg-surface px-2 py-1.5 text-sm"
                    prop:value=move || level.get().to_string() on:change=move |event| {
                        if let Ok(index) = event_target_value(&event).parse() { level.set(index); }
                    }>
                    {move || current.with(|current| current.levels.iter().enumerate().map(|(index, level)| {
                        let label = level.group.as_deref().filter(|group| !group.is_empty()).map_or_else(
                            || tr("levelAll"), |group| args("levelGroup", &[("id", group)]),
                        );
                        view! { <option value=index.to_string()>{label}</option> }
                    }).collect_view())}
                </select>
            </label>
            {move || selected.with(|selected| selected.as_ref().map(key_metrics))}
            <ReportSection name="history" id=section_id(kind, product, "history")>
                <Show when=move || opening.get()><p role="status" class=NOTE>{tr("opening")}</p></Show>
                <ul class="flex flex-col gap-2">
                    {move || imports.get().into_iter().map(|row| history_row(item, row, choose)).collect_view()}
                </ul>
                <p class=NOTE>{tr("noOriginal")}</p>
            </ReportSection>
            <Show when=has_level>
                <ReportSection name="metrics">
                    {move || selected.with(|selected| selected.as_ref().map(|selected| current.with(|report| report_metrics(selected, report, page))))}
                </ReportSection>
                <ReportSection name="trend">
                    {move || selected.with(|selected| selected.as_ref().map(|selected| {
                        if let Some(reason) = selected.trend_reason {
                            view! { <p class=NOTE>{tr(&format!("trendReasons.{}", reason.as_str()))}</p> }.into_any()
                        } else { report_trend(&selected.trend).into_any() }
                    }))}
                </ReportSection>
            </Show>
            <ReportSection name="analysis">
                {move || item.with(|report| selected.with(|level| analysis_readout(kind, project, product, report, level.as_ref(), diagnostics)))}
            </ReportSection>
        </div>
    }
}

#[component]
fn ReportSection(
    name: &'static str,
    #[prop(optional_no_strip)] id: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <Disclosure attr:id=id preference="search-workspace:Loaded" class_name=DISCLOSURE>
            <summary class=SUMMARY>{tr(&format!("sections.{name}"))}</summary>
            <div class="flex flex-col gap-2 border-t border-line px-3 py-2 text-xs">{children()}</div>
        </Disclosure>
    }
}

fn partial_period(report: &EvalSearchImport) -> Option<String> {
    report
        .requested_period_end
        .zip(report.period_end)
        .map(|(end, through)| {
            args(
                "partialApiPeriod",
                &[
                    ("from", &fmt_date(report.period_start)),
                    ("through", &fmt_date(Some(through))),
                    ("end", &fmt_date(Some(end))),
                ],
            )
        })
}

fn report_source(report: &EvalSearchImport) -> impl IntoView + use<> {
    view! {
        <div class="flex flex-col gap-0.5 text-xs">
            <span>{args("sourceName", &[("name", &report.campaign_name), ("id", &report.campaign_id)])}</span>
            <span class="text-ink-muted">{args("sourcePeriod", &[
                ("from", &fmt_date(report.period_start)), ("to", &fmt_date(report.period_end)), ("account", &report.account_id),
            ])}</span>
            {partial_period(report).map(|period| view! { <span class="text-status-work">{period}</span> })}
            <span class="text-ink-muted">
                {args("sourceFile", &[("file", &report.file_name), ("at", &fmt_date_time(&report.created_at))])}
                {report.superseded.then(|| tr("historical"))}
            </span>
        </div>
    }
}

fn key_metrics(level: &EvalSearchLevel) -> impl IntoView + use<> {
    view! {
        <dl class="grid grid-cols-2 gap-2 sm:grid-cols-4" data-search-kv="true">
            {KEY_METRICS.into_iter().map(|metric| {
                let key = metric.as_str();
                let value = fmt(level.metrics.get(key).map(String::as_str));
                view! { <div class="rounded-md border border-line px-2 py-1">
                    <dt class=NOTE>{metric_name(key)}</dt><dd class="text-sm font-medium">{value}</dd>
                </div> }
            }).collect_view()}
        </dl>
    }
}

fn history_row(
    current: Memo<EvalSearchImport>,
    item: EvalSearchImport,
    choose: Callback<EvalSearchImport>,
) -> impl IntoView {
    let key = import_key(&item);
    let same = move || current.with(|current| import_key(current) == key);
    let id = item.id.to_string();
    let file = item.file_name.clone();
    let archived = item.superseded.then(|| tr("archive"));
    let description = args(
        "historyMeta",
        &[
            ("account", &item.account_id),
            ("id", &item.campaign_id),
            ("from", &fmt_date(item.period_start)),
            ("to", &fmt_date(item.period_end)),
            ("at", &fmt_date_time(&item.created_at)),
        ],
    );
    let id = item.id.to_string();
    let file = item.file_name.clone();
    let archived = item.superseded.then(|| tr("archive"));
    view! {
        <li class="flex flex-wrap items-start justify-between gap-2" data-search-history=id>
            <span class="flex flex-col gap-0.5">
                <strong class="font-medium">{file}</strong>
                <span class="text-ink-muted">{description}{archived}</span>
            </span>
            <button type="button" class=BUTTON disabled=same on:click=move |_| choose.run(item.clone())>
                {move || tr(if same() { "opened" } else { "open" })}
            </button>
        </li>
    }
}

fn report_metrics(
    level: &EvalSearchLevel,
    report: &EvalSearchCurrent,
    page: RwSignal<usize>,
) -> impl IntoView + use<> {
    let paging = page.get();
    let total_rows = report.rows.len();
    let head = report
        .columns
        .iter()
        .map(|column| view! { <th scope="col" class="px-2 py-1 font-medium">{column.clone()}</th> })
        .collect_view();
    let data = report.rows.iter().skip(paging * PAGE).take(PAGE).map(|row| view! {
        <tr class="border-b border-line">{row.iter().map(|cell| view! { <td class=CELL>{cell.clone()}</td> }).collect_view()}</tr>
    }).collect_view();
    let total = report.total.as_ref().map(|total| view! {
        <tr class="font-medium">{total.iter().map(|cell| view! { <td class=CELL>{cell.clone()}</td> }).collect_view()}</tr>
    });
    let from = paging * PAGE + 1;
    let to = total_rows.min((paging + 1) * PAGE);
    view! {
        <dl class="grid grid-cols-2 gap-1 sm:grid-cols-3">
            {ALL_METRICS.into_iter().filter_map(|metric| {
                let key = metric.as_str();
                let value = level.metrics.get(key)?;
                Some(view! { <div class="flex gap-1">
                    <dt class="text-ink-muted">{metric_name(key)}{":"}</dt><dd>{fmt(Some(value))}</dd>
                </div> })
            }).collect_view()}
        </dl>
        {level.total_used.then(|| view! { <p class=NOTE>{tr("totalUsed")}</p> })}
        {level.delta.iter().filter(|(_, delta)| number(delta) != 0.0).map(|(key, value)| view! {
            <p class=NOTE>{args("totalDelta", &[("metric", &metric_name(key)), ("value", &fmt(Some(value)))])}</p>
        }).collect_view()}
        {(report.rows_without_query > 0).then(|| view! {
            <p class=NOTE>{translate(&format!("{PATH}.rowsWithoutQuery"), Options { count: Some(report.rows_without_query as f64), ..Options::default() })}</p>
        })}
        <div class="overflow-x-auto">
            <table class="w-full text-left text-xs">
                <thead><tr class="border-b border-line text-ink-muted">{head}</tr></thead>
                <tbody>{data}{total}</tbody>
            </table>
        </div>
        {(total_rows > PAGE).then(|| view! {
            <span class="flex items-center gap-2">
                <button type="button" class=BUTTON disabled=paging == 0 on:click=move |_| page.update(|page| *page = page.saturating_sub(1))>
                    {tr("prev")}
                </button>
                <span class=NOTE>{args("page", &[("from", &from.to_string()), ("to", &to.to_string()), ("total", &total_rows.to_string())])}</span>
                <button type="button" class=BUTTON disabled=to == total_rows on:click=move |_| page.update(|page| *page += 1)>{tr("next")}</button>
            </span>
        })}
    }
}

fn report_trend(trend: &[EvalSearchDelta]) -> impl IntoView + use<> {
    let heads = translate_value(&format!("{PATH}.trendColumns"), Options::default());
    view! {
        <table class="w-full text-left text-xs">
            <thead><tr class="border-b border-line text-ink-muted">
                {heads.as_array().into_iter().flatten().map(|head| view! {
                    <th scope="col" class="px-2 py-1 font-medium">{head.as_str().unwrap_or_default().to_owned()}</th>
                }).collect_view()}
            </tr></thead>
            <tbody>
                {trend.iter().map(|delta| view! {
                    <tr class="border-b border-line last:border-0">
                        <td class=CELL>{metric_name(delta.metric.as_str())}</td>
                        <td class=CELL>{fmt(delta.before.as_deref())}</td>
                        <td class=CELL>{fmt(delta.after.as_deref())}</td>
                        <td class=CELL>{fmt(delta.absolute.as_deref())}</td>
                        <td class=CELL>{fmt_digits(percent(delta.relative.as_deref()).as_deref(), 1)}</td>
                    </tr>
                }).collect_view()}
            </tbody>
        </table>
    }
}

fn analysis_readout(
    kind: EvalImportSearchKind,
    project: Uuid,
    product: Option<Uuid>,
    report: &EvalSearchImport,
    level: Option<&EvalSearchLevel>,
    diagnostics: Option<Callback<EvalSearchImport, AnyView>>,
) -> impl IntoView + use<> {
    let partial = partial_period(report);
    let comparison = (kind == EvalImportSearchKind::Search && partial.is_none()).then(|| view! {
        {(!report.from_api || product.is_none()).then(|| view! {
            <ApprovedComparisons project product placement=EvaluationTool::YandexSearch report=report.id />
        })}
        {diagnostics.map(|diagnostics| diagnostics.run(report.clone()))}
    });
    let key_metrics = level.filter(|_| report.from_api).map(|level| view! {
        <dl class="grid grid-cols-2 gap-2 sm:grid-cols-4">
            {[Metric::Impressions, Metric::Clicks, Metric::Spend, Metric::Conversions].map(|metric| {
                let key = metric.as_str();
                view! { <div><dt class=NOTE>{metric_name(key)}</dt><dd>{fmt(level.metrics.get(key).map(String::as_str))}</dd></div> }
            }).into_iter().collect_view()}
        </dl>
    });
    view! {
        {key_metrics}
        {partial.map(|period| view! { <p class="text-status-work">{period}</p> })}
        {comparison}
        <button type="button" class=BUTTON disabled title=tr("analysisUnavailable")>{tr("analyze")}</button>
        <p class=NOTE>{tr("analysisPrompt")}</p>
        <p class=NOTE>{tr("analysisUnavailable")}</p>
    }
}

#[component]
fn SearchGuide(kind: EvalImportSearchKind) -> impl IntoView {
    const WIZARD: &str = "https://yandex.ru/support/direct/ru/statistics/new-reports-wizard";
    const SAVE: &str =
        "https://yandex.ru/support/direct/ru/statistics/new-reports-wizard/settings/save-report";
    const LINK: &str = "text-xs font-medium underline underline-offset-2";
    view! {
        <Disclosure preference="search-workspace:SearchGuide:2" class_name=DISCLOSURE>
            <summary class=SUMMARY>{tr("guide.title")}</summary>
            <div class="flex flex-col gap-2 border-t border-line px-3 py-2">
                <GuidePart name="what">
                    <p>{args("guide.open", &[("template", &tr(&format!("panels.{}.template", kind.as_str())))])}</p>
                    <p>{tr("guide.period")}</p>
                </GuidePart>
                <GuidePart name="where">
                    <p>{tr("guide.filter")}</p><p>{tr(&format!("panels.{}.slice", kind.as_str()))}</p>
                    <p class="flex flex-wrap gap-x-1">
                        <a href=WIZARD target="_blank" rel="noopener noreferrer" class=LINK>{tr("guide.wizard")}</a>
                        <span aria-hidden="true">"·"</span>
                        <a href=SAVE target="_blank" rel="noopener noreferrer" class=LINK>{tr("guide.save")}</a>
                    </p>
                </GuidePart>
                <GuidePart name="check"><p>{tr("guide.reconcile")}</p></GuidePart>
            </div>
        </Disclosure>
    }
}

#[component]
fn GuidePart(name: &'static str, children: Children) -> impl IntoView {
    view! {
        <Disclosure preference="search-workspace:SearchGuide" class_name="rounded-md border border-line">
            <summary class="cursor-pointer px-3 py-2 text-xs font-medium">{tr(&format!("guide.{name}"))}</summary>
            <div class="flex flex-col gap-2 border-t border-line px-3 py-2 text-xs">{children()}</div>
        </Disclosure>
    }
}

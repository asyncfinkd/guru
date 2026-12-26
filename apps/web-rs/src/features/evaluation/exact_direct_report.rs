//! An individual Direct report opened from a matching page and period link.

use guru_contracts::{EvalExactDirectReport, EvaluationTool, GateSlug, Uuid};
use leptos::prelude::*;

use super::active_tool::{ExactReportTarget, Level};
use super::format::{fmt, fmt_date, fmt_date_time};
use super::links::{page_fact_hash, report_fact_hash};
use crate::features::navigator::open_target::{
    NavTarget, TargetPage, id_selector, use_open_target,
};
use crate::i18n::t;
use crate::queries::{ApiQueries, CompanyProductKey, FeatureKey, QueryView};

pub fn observe_exact_report(
    queries: &ApiQueries,
    project: Uuid,
    target: Memo<Option<ExactReportTarget>>,
) -> QueryView<EvalExactDirectReport> {
    let cache = queries.cache;
    queries.exact_direct_report.observe(move || {
        let target = target.get()?;
        Some(FeatureKey {
            scope: CompanyProductKey {
                project: cache.project_key(Some(project))?,
                product_id: target.product,
            },
            params: target.params?,
        })
    })
}

fn text(key: &str) -> String {
    t(&format!("evaluation.exactReport.{key}"))
}

#[component]
fn ReportHistoryLink(project: Uuid, tool: EvaluationTool, product: Option<Uuid>) -> impl IntoView {
    let open = use_open_target(project);
    let hash = page_fact_hash(tool, product, "history");
    let target = NavTarget {
        page: TargetPage::Gate(GateSlug::Evaluation),
        selector: id_selector(&hash),
        hash: Some(hash),
        parent: Some(id_selector(&report_fact_hash(tool, product))),
        product,
    };
    view! {
        <button type="button" class="self-start text-sm font-medium underline underline-offset-2"
            on:click=move |_| open.run(target.clone())>
            {text("history")}
        </button>
    }
}

#[component]
pub fn ExactDirectReportCard(
    project: Uuid,
    hash: String,
    report: EvalExactDirectReport,
) -> impl IntoView {
    let result = report.result;
    let start = fmt_date(Some(result.period_start));
    let end = fmt_date(Some(result.period_end));
    let campaign = if report.campaign_name.is_empty() {
        report.external_id.clone()
    } else {
        report.campaign_name
    };
    let page = (!report.page.name.is_empty()).then(|| format!("{} · ", report.page.name));
    let placement = t(&format!(
        "evaluation.tools.{}.label",
        report.placement.as_str()
    ));
    let tool = report.placement;
    let product = report.page.product_id;
    let vat = if report.vat.is_empty() {
        "—".to_owned()
    } else {
        report.vat
    };
    let source = text(if report.from_api { "api" } else { "file" });
    let checked = fmt_date_time(&report.created_at);
    let variant = report
        .historical
        .then(|| format!(" · {}", text("historical")));
    let spend = result
        .spend
        .as_ref()
        .map(|_| format!(" {}", result.currency));
    let id = report.report_id.to_string();
    let report_id = id.clone();
    let rows = [
        ("impressions", result.impressions, None),
        ("clicks", result.clicks, None),
        ("spend", result.spend, spend),
        ("conversions", result.conversions, None),
    ];
    view! {
        <section id=hash class="flex min-w-0 flex-col gap-3 rounded-lg border border-line p-4 text-sm"
            data-exact-direct-report=report_id data-exact-campaign-id=report.campaign_id.to_string()
            data-exact-period-start=result.period_start.to_string() data-exact-period-end=result.period_end.to_string()>
            <header class="flex min-w-0 flex-col gap-1">
                <h4 class="font-semibold">{text("title")}</h4>
                <p class="break-words font-medium">{campaign}" · № "{report.external_id}{" "}"· "{start}" — "{end}</p>
                <p class="break-all text-xs text-ink-muted">{page}{report.page.url}</p>
                <p class="break-words text-xs text-ink-muted">{report.account_id}" ·"{" "}{placement}" ·"{" "}{vat}" · "{report.time_zone}</p>
                <p class="break-all text-xs">{source}" · "{result.source}" ·"{" "}{checked}{variant}</p>
                <p class="break-all text-xs text-ink-muted">"ID: "{id}</p>
            </header>
            {(!report.complete_scope).then(|| view! { <p class="text-xs text-status-work">{text("partialScope")}</p> })}
            <table class="w-full text-left text-xs"><tbody>
                {rows.into_iter().map(|(metric, value, suffix)| view! {
                    <tr class="border-b border-line last:border-0">
                        <th scope="row" class="py-1.5 font-normal text-ink-muted">{t(&format!("evaluation.search.metricNames.{metric}"))}</th>
                        <td class="py-1.5 text-right font-medium tabular-nums">{fmt(value.as_deref())}{suffix}</td>
                    </tr>
                }).collect_view()}
            </tbody></table>
            <ReportHistoryLink project tool product />
        </section>
    }
}

#[component]
pub fn ExactDirectReportUnavailable(
    project: Uuid,
    target: ExactReportTarget,
    selected: Option<Uuid>,
) -> impl IntoView {
    let product = selected.filter(|_| target.view.scope == Level::Product);
    let date = |value: &str| value.rsplit('-').collect::<Vec<_>>().join(".");
    let start = date(&target.start);
    let end = date(&target.end);
    let tool = target.view.tool;
    view! {
        <section role="status" class="flex min-w-0 flex-col gap-2 rounded-lg border border-line p-4 text-sm">
            <p class="font-medium">{text("unavailable")}</p>
            <p class="break-words text-xs text-ink-muted">{start}" — "{end}</p>
            <ReportHistoryLink project tool product />
        </section>
    }
}

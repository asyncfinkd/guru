//! Company index, monitored URLs, and organic results from saved observations.
use guru_contracts::{
    EvalWebmasterLanding, EvalWebmasterMonitoring, EvaluationTool, GateSlug, ProductIndexed,
    QueryCoverage, Uuid, YandexSource,
};
use guru_ui::{Disclosure, StatusKind, StatusPill};
use leptos::prelude::*;
use leptos_router::components::A;

use super::format::{fmt_date, fmt_date_time, fmt_digits};
use super::links::{page_fact_hash, webmaster_query_hash};
use super::webmaster_monitor_model::{self as model, Index, Status, Visibility};
use crate::features::passport::model::action_text;
use crate::features::traffic::ui::gate_path;
use crate::i18n::{t, ta};
use crate::queries::use_api_queries;

const LINK: &str = "self-start text-xs font-medium underline underline-offset-2";
const CARD: &str = "flex flex-col gap-1 rounded-md border border-line px-3 py-2 text-sm";

fn tw(key: &str) -> String {
    t(&format!("evaluation.webmaster.{key}"))
}

fn twh(key: &str, values: &[(&str, &str)]) -> String {
    ta(&format!("evaluation.webmaster.{key}"), values)
}

fn step(number: &str, status: Status) -> impl IntoView + use<> {
    let kind = match status {
        Status::Missing | Status::Empty => StatusKind::NotStarted,
        Status::Partial => StatusKind::InProgress,
        Status::Confirmed => StatusKind::Ready,
        Status::Failed => StatusKind::Problem,
    };
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <span class="text-xs text-ink-muted">{format!("3.{number}")}</span>
            <strong class="font-medium">{tw(&format!("steps.s3{number}.title"))}</strong>
            <StatusPill status=kind label=tw(&format!("result.{}", status.key())) />
        </div>
    }
}

fn index_step(data: Index<'_>, important: bool) -> impl IntoView + use<> {
    let (number, href, label) = if important {
        (
            "2",
            "https://webmaster.yandex.ru/site/indexing/url-tracker/",
            "openImportant",
        )
    } else {
        (
            "1",
            "https://webmaster.yandex.ru/site/indexing/searchable/",
            "openSearch",
        )
    };
    let latest = data.rows.iter().map(|row| row.evidence.checked_at).max();
    let result = if data.rows.is_empty() {
        tw(if data.total == 0 {
            "noCompanyPages"
        } else if important {
            "missingImportant"
        } else {
            "missingSearch"
        })
    } else {
        twh(
            "indexResult",
            &[
                ("yes", &data.yes.to_string()),
                ("no", &data.no.to_string()),
                ("checked", &data.rows.len().to_string()),
                ("total", &data.total.to_string()),
            ],
        )
    };
    let rows = data.rows.into_iter().map(|row| {
        let indexed = row.evidence.indexed == ProductIndexed::Yes;
        let reply = t(&format!("traffic.productYandex.{}", if indexed { "yes" } else { "no" }));
        let evidence = t(&format!("traffic.productYandex.indexEvidence.source.{}", row.evidence.source.as_str()));
        let date = fmt_date_time(&row.evidence.checked_at);
        view! {
            <li class="wrap-anywhere">
                <strong>{row.name.clone()}</strong>" · "{row.url.clone()}" · "{reply}" · "{evidence}" · "{date}
                {(!row.verified).then(|| tw("olderResult"))}
            </li>
        }
    }).collect_view();
    view! {
        <li class=CARD>
            {step(number, data.status)}
            <p class="text-xs">{result}</p>
            {latest.map(|at| view! { <p class="text-xs text-ink-muted">{twh("observedAt", &[("date", &fmt_date_time(&at))])}</p> })}
            <Disclosure preference=format!("webmaster-monitoring:{number}")>
                <summary class="cursor-pointer text-xs font-medium">{tw("how")}</summary>
                <p class="mt-1 text-xs">{tw(&format!("steps.s3{number}.how"))}</p>
                <ul class="mt-1 space-y-1 text-xs">{rows}</ul>
            </Disclosure>
            <a href=href class=LINK target="_blank" rel="noopener noreferrer">{tw(label)}</a>
        </li>
    }
}

fn visibility_step(
    project: Uuid,
    data: Visibility<'_>,
    pages: &[EvalWebmasterLanding],
) -> impl IntoView + use<> {
    let route = gate_path(project, GateSlug::Evaluation);
    let passport = format!("/projects/{project}/passport#passport-source-webmaster");
    let result = if data.page.is_some() {
        twh(
            "coverage",
            &[
                ("checked", &data.checked_pages.to_string()),
                ("total", &data.total.to_string()),
            ],
        )
    } else {
        tw(match data.status {
            Status::Empty => "noStatistics",
            Status::Failed => "updateFailed",
            _ if data.total == 0 => "noCompanyPages",
            _ => "noVisibility",
        })
    };
    let link = data.page.map(|page| {
        let target = data.query.map_or_else(
            || page_fact_hash(EvaluationTool::YandexOrganic, None, &page.key),
            |query| webmaster_query_hash(None, &page.key, &query.key),
        );
        let label = if data.query.is_some() {
            "openQuery"
        } else {
            "openPage"
        };
        (format!("{route}#{target}"), tw(label))
    });
    let display = data.page.map(|page| {
        let period = twh("period", &[("start", &fmt_date(Some(page.start))), ("end", &fmt_date(Some(page.end)))]);
        let observed_at = page.checked_at.into_iter().chain(page.query_checked_at).max();
        let metrics = page.totals.as_ref().map(|totals| {
            twh("metrics", &[
                ("impressions", &fmt_digits(Some(&totals.impressions.to_string()), 0)),
                ("clicks", &fmt_digits(Some(&totals.clicks.to_string()), 0)),
            ])
        });
        let query = data.query.map(|query| twh("query", &[("query", &query.phrase)]));
        view! {
            <p class="wrap-anywhere text-xs"><strong>{page.name.clone()}</strong>" · "{period}{metrics}</p>
            {query.map(|query| view! { <p class="wrap-anywhere text-xs">{query}</p> })}
            {observed_at.map(|at| view! { <p class="text-xs text-ink-muted">{twh("observedAt", &[("date", &fmt_date_time(&at))])}</p> })}
        }
    });
    let issue = data
        .attempts
        .iter()
        .filter(|attempt| attempt.issue.is_some())
        .max_by_key(|attempt| {
            (
                attempt.issue.as_deref() != Some("no_statistics"),
                attempt.checked_at,
            )
        });
    let diagnostic = issue
        .and_then(|attempt| {
            let page = pages.iter().find(|page| page.key == attempt.page_key)?;
            let cause = action_text(attempt.issue.as_deref()?, YandexSource::Webmaster, None);
            Some(twh(
                "attempt",
                &[
                    ("page", &page.name),
                    ("date", &fmt_date_time(&attempt.checked_at)),
                    ("reason", &cause),
                ],
            ))
        })
        .or_else(|| {
            let coverage = pages
                .iter()
                .flat_map(|page| {
                    page.query_coverage
                        .into_iter()
                        .chain(page.queries.iter().filter_map(|row| row.coverage))
                })
                .find(|coverage| {
                    matches!(
                        coverage,
                        QueryCoverage::RateLimited | QueryCoverage::Unavailable
                    )
                })?;
            Some(t(&format!(
                "evaluation.webmasterLanding.queries.coverage.{}",
                coverage.as_str()
            )))
        });
    let review = data.status == Status::Failed;
    let (href, label) = match &link {
        Some((href, label)) if !review => (href.clone(), label.clone()),
        _ => (passport, tw("openRefresh")),
    };
    view! {
        <li class=CARD>
            {step("3", data.status)}
            <p class="text-xs">{result}</p>
            {display}
            {diagnostic.map(|text| view! { <p class="wrap-anywhere text-xs text-ink-muted">{text}</p> })}
            <Disclosure preference="webmaster-monitoring:3">
                <summary class="cursor-pointer text-xs font-medium">{tw("how")}</summary>
                <p class="mt-1 text-xs">{tw("steps.s33.how")}</p>
                {link.filter(|_| review).map(|(href, label)| view! { <A href attr:class=LINK>{label}</A> })}
            </Disclosure>
            <A href attr:class=LINK>{label}</A>
        </li>
    }
}

#[component]
pub(super) fn WebmasterMonitoring(project: Uuid) -> impl IntoView {
    let gate2 = format!(
        "{}#g2-company-webmaster",
        gate_path(project, GateSlug::TrafficReadiness)
    );
    let query = use_api_queries().ok().map(|queries| {
        let cache = queries.cache;
        queries
            .evaluation_data
            .observe(move || cache.company_product_key(Some(project), None))
    });
    let shown = move || {
        let data = query.as_ref().and_then(|query| query.data());
        let Some(data) = data else {
            let failed = query.as_ref().is_some_and(|query| query.error().is_some());
            return view! {
                <p role="status" class="text-xs text-ink-muted">{tw(if failed { "readFailed" } else { "loading" })}</p>
            }.into_any();
        };
        let empty = EvalWebmasterMonitoring {
            index: Vec::new(),
            attempts: Vec::new(),
        };
        let metadata = data.webmaster_monitoring.as_ref().unwrap_or(&empty);
        let pages = &data.webmaster_landings;
        view! {
            <ol class="flex flex-col gap-3">
                {index_step(model::index(pages, &metadata.index, false), false)}
                {index_step(model::index(pages, &metadata.index, true), true)}
                {visibility_step(project, model::visibility(pages, &metadata.attempts), pages)}
            </ol>
        }
        .into_any()
    };
    view! {
        <section class="flex flex-col gap-3 rounded-lg border border-line px-4 py-3" aria-labelledby="g4-wm-title">
            <header class="flex flex-wrap items-center justify-between gap-2">
                <h4 id="g4-wm-title" class="text-sm font-semibold">{tw("title")}</h4>
                <A href=gate2 attr:class=LINK>{tw("openGate2")}</A>
            </header>
            {shown}
        </section>
    }
}

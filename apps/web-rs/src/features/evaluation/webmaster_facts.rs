//! Organic landing results and exact query pairs from Webmaster.

use guru_contracts::{
    EvalWebmasterLanding, EvaluationTool, GateSlug, QueryCoverage, Uuid, WebmasterQueryPeriod,
    WebmasterQueryResult, WebmasterQueryUrlResult,
};
use guru_ui::{Disclosure, encode_component};
use leptos::prelude::*;

use super::format::{fmt, fmt_date, fmt_date_time, fmt_digits};
use super::landing_facts::{landing_heading, landing_link, page_product};
use super::links::page_fact_hash;
use crate::features::navigator::open_target::{
    NavTarget, TargetPage, id_selector, use_open_target,
};
use crate::i18n::{t, ta};

const NOTE: &str = "text-ink-muted";
const SUMMARY: &str = "cursor-pointer underline underline-offset-2";
const CELL: &str = "px-1 py-1";

fn tw(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("evaluation.webmasterLanding.{key}"), args)
}

fn tq(key: &str, args: &[(&str, &str)]) -> String {
    tw(&format!("queries.{key}"), args)
}

fn integer(value: u64) -> String {
    fmt_digits(Some(&value.to_string()), 0)
}

fn ctr(value: Option<&str>) -> String {
    value.map_or_else(|| "—".into(), |value| format!("{}%", fmt(Some(value))))
}

#[component]
pub fn WebmasterLandingFacts(project: Uuid, pages: Vec<EvalWebmasterLanding>) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2">
            {pages.into_iter().map(|page| view! { <WebmasterPage project page /> }).collect_view()}
        </div>
    }
}

#[component]
fn WebmasterPage(project: Uuid, page: EvalWebmasterLanding) -> impl IntoView {
    let own = page_product(&page.key);
    let id = page_fact_hash(EvaluationTool::YandexOrganic, own, &page.key);
    let cover = tw(
        "coverage",
        &[
            ("start", &fmt_date(Some(page.start))),
            ("end", &fmt_date(Some(page.end))),
            ("covered", &page.days.len().to_string()),
            ("expected", &page.expected_days.to_string()),
        ],
    );
    let incomplete = (page.days.len() as i64) < page.expected_days;
    let totals = page.totals.as_ref().map(|total| {
        let values = [
            ("impressions", integer(total.impressions)),
            ("clicks", integer(total.clicks)),
            ("ctr", ctr(total.ctr.as_deref())),
            ("position", fmt(total.position.as_deref())),
        ];
        view! {
            <dl class="grid grid-cols-2 gap-3 tabular-nums sm:grid-cols-4">
                {values.into_iter().map(|(key, value)| view! {
                    <div><dt>{tw(key, &[])}</dt><dd class="font-medium">{value}</dd></div>
                }).collect_view()}
            </dl>
            {daily_results(&page)}
        }
    });
    let query_results = page
        .query_period
        .is_some()
        .then(|| webmaster_queries(project, &page, own));
    view! {
        <section id=id class="flex flex-col gap-2 rounded-lg border border-line p-3 text-xs">
            {landing_heading(page.name, page.url)}
            <p class=NOTE>{tw("source", &[("id", &page.host_id)])}</p>
            <p class=NOTE>{cover}</p>
            {incomplete.then(|| view! { <p class=NOTE>{tw("incomplete", &[])}</p> })}
            {page.checked_at.as_ref().map(|checked| view! {
                <p class=NOTE>{tw("checkedAt", &[("date", &fmt_date_time(checked))])}</p>
            })}
            {totals}
            {query_results}
        </section>
    }
}

fn daily_results(page: &EvalWebmasterLanding) -> impl IntoView + use<> {
    let days = page
        .days
        .iter()
        .map(|day| {
            view! {
                <tr class="border-b border-line last:border-0">
                    <td class=CELL>{fmt_date(Some(day.date))}</td>
                    <td class=CELL>{integer(day.impressions)}</td>
                    <td class=CELL>{integer(day.clicks)}</td>
                    <td class=CELL>{ctr(day.ctr.as_deref())}</td>
                    <td class=CELL>{fmt(day.position.as_deref())}</td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <Disclosure preference=format!("evaluation:webmaster:{}", page.key)>
            <summary class=SUMMARY>{tw("days", &[])}</summary>
            <div class="overflow-x-auto">
                <table class="mt-2 w-full text-left tabular-nums">
                    <thead><tr class="border-b border-line">
                        {["date", "impressions", "clicks", "ctr", "position"].into_iter()
                            .map(|column| view! {
                                <th scope="col" class="px-1 py-1 font-medium">{tw(column, &[])}</th>
                            }).collect_view()}
                    </tr></thead>
                    <tbody>{days}</tbody>
                </table>
            </div>
        </Disclosure>
    }
}

fn webmaster_queries(
    project: Uuid,
    page: &EvalWebmasterLanding,
    product: Option<Uuid>,
) -> impl IntoView + use<> {
    let open = use_open_target(project);
    let period = page.query_period.as_ref().map(|period| {
        tq(
            "period",
            &[
                ("start", &fmt_date(Some(period.start))),
                ("end", &fmt_date(Some(period.end))),
            ],
        )
    });
    let regions = page
        .query_exports
        .iter()
        .map(|export| {
            view! {
                <div class="mt-3">
                    <h6 class="font-semibold">{tq("fileRegion", &[("region", &export.region)])}</h6>
                    {query_rows(open, product, None, &export.queries)}
                </div>
            }
        })
        .collect_view();
    let rows = query_rows(open, product, Some(&page.key), &page.queries);
    let empty = page.queries.is_empty();
    view! {
        <Disclosure preference=format!("evaluation:webmaster:queries:{}", page.key)>
            <summary class=SUMMARY>{tq("title", &[])}</summary>
            <p class="mt-2 text-ink-muted">{period}</p>
            {empty.then(|| view! { <p>{tq("empty", &[])}</p> })}
            {rows}
            {regions}
            <p class="mt-2 text-ink-muted">{tq("fallback", &[])}</p>
        </Disclosure>
    }
}

fn query_rows(
    open: Callback<NavTarget>,
    product: Option<Uuid>,
    page: Option<&str>,
    rows: &[WebmasterQueryResult],
) -> Option<impl IntoView + use<>> {
    if rows.is_empty() {
        return None;
    }
    let rows = rows.iter().map(|row| {
        let id = page.map(|page| format!(
            "{}/{}", page_fact_hash(EvaluationTool::YandexOrganic, product, page),
            encode_component(&row.key),
        ));
        let link = row.target.as_ref().map(|target| {
            let parent = match product {
                Some(_) if target.semantic_page.starts_with("service:") => "#service-page-block",
                Some(_) => "#product-card-block",
                None => "#site-audit",
            };
            let target = NavTarget {
                page: TargetPage::Gate(GateSlug::Analytics),
                selector: id_selector(&format!("semantics:{}:{}", target.semantic_page, target.semantic_key)),
                hash: None,
                parent: Some(parent.into()),
                product,
            };
            view! {
                <button type="button" class="text-accent underline" on:click=move |_| open.run(target.clone())>
                    {tq("gate1", &[])}
                </button>
            }
        });
        let frequency = row.target.as_ref().and_then(|target| target.wordstat_frequency.as_deref())
            .filter(|value| !value.is_empty()).map(|value| view! {
                <span class=NOTE>{tq("wordstat", &[("frequency", value)])}</span>
            });
        let relevance = row.target.as_ref().and_then(|target| target.relevance).map(|value| view! {
            <span class=NOTE>{t("analytics.comparison.relevance.label")} {" "}
                {t(&format!("analytics.comparison.relevance.{}", value.as_str()))}</span>
        });
        let excluded = row.target.as_ref().is_some_and(|target| target.not_relevant);
        let coverage = row.coverage.filter(|coverage| *coverage != QueryCoverage::Complete).map(|coverage| view! {
            <span class=NOTE>{tq(&format!("coverage.{}", coverage.as_str()), &[])}</span>
        });
        view! {
            <li id=id class="flex flex-col gap-1 border-t border-line pt-2">
                <div class="flex flex-wrap items-baseline gap-2">
                    <strong>{row.phrase.clone()}</strong>
                    <span>{tq(&format!("status.{}", row.status.as_str()), &[])}</span>
                    {link}
                </div>
                {frequency}
                {relevance}
                {excluded.then(|| view! { <span>{tq("excluded", &[])}</span> })}
                {coverage}
                {row.urls.iter().map(query_url).collect_view()}
            </li>
        }
    }).collect_view();
    Some(view! { <ul class="mt-2 flex flex-col gap-3">{rows}</ul> })
}

fn query_url(row: &WebmasterQueryUrlResult) -> impl IntoView + use<> {
    let changes = row.change.as_ref().map(|change| {
        view! {
            <p>{tq("change", &[
                ("impressions", &fmt_digits(Some(&change.impressions), 0)),
                ("clicks", &fmt_digits(Some(&change.clicks), 0)),
                ("ctr", &fmt(change.ctr_points.as_deref())),
                ("position", &fmt(change.position.as_deref())),
            ])}</p>
        }
    });
    view! {
        <div class="rounded-md border border-line p-2 tabular-nums">
            {landing_link(row.url.clone())}
            {query_period(&row.current)}
            {row.previous.as_ref().map(query_period)}
            {changes}
        </div>
    }
}

fn query_period(result: &WebmasterQueryPeriod) -> impl IntoView + use<> {
    let totals = &result.totals;
    let metrics = tq(
        "metrics",
        &[
            ("start", &fmt_date(Some(result.period.start))),
            ("end", &fmt_date(Some(result.period.end))),
            ("impressions", &integer(totals.impressions)),
            ("clicks", &integer(totals.clicks)),
            ("ctr", &ctr(totals.ctr.as_deref())),
            ("position", &fmt(totals.position.as_deref())),
        ],
    );
    let coverage = (!result.complete).then(|| {
        format!(
            " · {}",
            tq("partialDays", &[("days", &result.covered_days.to_string())])
        )
    });
    view! { <p>{metrics}{coverage}</p> }
}

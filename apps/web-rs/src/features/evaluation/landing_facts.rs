//! Landing results from Metrika and Webmaster.

use guru_contracts::{EvalMetrikaLanding, EvaluationTool, Uuid};
use leptos::prelude::*;

use super::format::{fmt_date, fmt_date_time, fmt_digits};
use super::links::page_fact_hash;
use crate::i18n::{t, ta};

pub(super) fn page_product(key: &str) -> Option<Uuid> {
    key.strip_prefix("product:")?.parse().ok()
}

pub(super) fn landing_heading(name: String, url: String) -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-baseline gap-2">
            <h5 class="font-semibold">{name}</h5>
            {landing_link(url)}
        </div>
    }
}

pub(super) fn landing_link(url: String) -> impl IntoView {
    let href = url.clone();
    view! {
        <a class="wrap-anywhere text-accent underline" href=href
            target="_blank" rel="noreferrer">{url}</a>
    }
}

fn tm(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("evaluation.metrikaLanding.{key}"), args)
}

#[component]
pub fn MetrikaLandingFacts(pages: Vec<EvalMetrikaLanding>) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2">
            {pages.into_iter().map(|page| view! { <MetrikaPage page /> }).collect_view()}
        </div>
    }
}

#[component]
fn MetrikaPage(page: EvalMetrikaLanding) -> impl IntoView {
    let id = page_fact_hash(
        EvaluationTool::YandexMetrika,
        page_product(&page.key),
        &page.key,
    );
    let status = page.issue.as_ref().map(|issue| {
        view! {
            <p role="status" class="text-status-work">{tm(
                &format!("issue.{}", issue.issue.as_str()),
                &[("start", &fmt_date(Some(issue.start))), ("end", &fmt_date(Some(issue.end)))]
            )}</p>
        }
    });
    let missing = page.issue.is_none() && page.fact.is_none();
    view! {
        <section id=id class="flex flex-col gap-2 rounded-lg border border-line p-3 text-xs">
            {landing_heading(page.name, page.url)}
            {status}
            {page.fact.map(|fact| {
                let goal = match fact.target_visits.zip(fact.goal_id.filter(|id| !id.is_empty())) {
                    Some((visits, id)) => view! {
                        <span class="font-medium tabular-nums">{fmt_digits(Some(&visits.to_string()), 0)}</span>
                        {" · "} {tm("goal", &[("id", &id)])}
                    }.into_any(),
                    None => t("evaluation.metrikaLanding.goalUnknown").into_any(),
                };
                view! {
                    <div class="flex flex-wrap gap-x-3 gap-y-1 text-ink-muted">
                        <span>{tm("source", &[("id", &fact.counter_id)])}</span>
                        <span>{tm("period", &[
                            ("start", &fmt_date(Some(fact.start))), ("end", &fmt_date(Some(fact.end)))
                        ])}</span>
                        <span>{tm("checkedAt", &[("date", &fmt_date_time(&fact.checked_at))])}</span>
                    </div>
                    <dl class="grid gap-y-1 sm:grid-cols-[auto_1fr] sm:gap-x-3">
                        <dt>{tm("visits", &[])}</dt>
                        <dd class="font-medium tabular-nums">{fmt_digits(Some(&fact.visits.to_string()), 0)}</dd>
                        <dt>{tm("visitors", &[])}</dt>
                        <dd class="font-medium tabular-nums">{fmt_digits(Some(&fact.visitors.to_string()), 0)}</dd>
                        <dt>{tm("targetVisits", &[])}</dt>
                        <dd>{goal}</dd>
                    </dl>
                }
            })}
            {missing.then(|| view! { <p class="text-ink-muted">{tm("empty", &[])}</p> })}
        </section>
    }
}

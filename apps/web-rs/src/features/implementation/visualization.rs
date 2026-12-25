//! «Визуализация идей контент-плана» of the company or a product. Port of
//! `content-plan-visualization.tsx`.

use guru_contracts::{
    ContentPlan, NaiveDate, PlanCampaignCoverage, PlanPriority, PlanRow, PlanSummaryRowView,
    PlanVisualization,
};
use guru_ui::{Alert, Disclosure, Skeleton};
use leptos::prelude::*;

use super::message::{Scope, kept};
use super::plan::{Progress, SMALL, plan_anchor, tp, tpa};
use super::plan_model::period_parts;
use super::reveal::focus_plan_row;
use super::visualization_paid::PaidPlacements;
use super::visualization_week::WeekCalendar;
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::{Options, t, translate, translate_value};
use crate::queries::{FeatureKey, QueryView, use_api_queries};

const CELL: &str = "border-t border-line px-2 py-2 align-top";

pub(super) fn tv(key: &str) -> String {
    t(&format!("implementation.viz.{key}"))
}

pub(super) fn tva(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("implementation.viz.{key}"), args)
}

pub(super) fn tv_count(key: &str, count: usize) -> String {
    translate(
        &format!("implementation.viz.{key}"),
        Options {
            count: Some(count as f64),
            ..Default::default()
        },
    )
}

/// The data of a query, also while the one of another view is being read
/// (React `keepPreviousData`).
pub(super) fn shown<T: Clone + PartialEq + Send + Sync + 'static>(
    query: QueryView<T>,
) -> Memo<Option<T>> {
    Memo::new(move |previous: Option<&Option<T>>| {
        query.data().or_else(|| {
            previous
                .cloned()
                .flatten()
                .filter(|_| query.error().is_none())
        })
    })
}

#[component]
pub fn VisualizationBlock(scope: Scope, priority: RwSignal<PlanPriority>) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    // The shown week is not remembered; without one it is the current week.
    let week = RwSignal::new(None::<NaiveDate>);
    let key = move || {
        cache
            .project_key(Some(scope.project))
            .map(|key| scope.of(key))
    };
    let plan_query = queries.content_plan.observe(move || {
        key().map(|scope| FeatureKey {
            scope,
            params: priority.get(),
        })
    });
    let query = queries.visualization.observe(move || {
        key().map(|scope| FeatureKey {
            scope,
            params: (priority.get(), week.get()),
        })
    });
    let (plan, viz) = (shown(plan_query), shown(query));
    let pending = Memo::new(move |_| {
        (plan.with(Option::is_none) && plan_query.error().is_none())
            || (viz.with(Option::is_none) && query.error().is_none())
    });
    let error = Memo::new(move |_| plan_query.error().or_else(|| query.error()));
    let loaded = Memo::new(move |_| plan.with(Option::is_some) && viz.with(Option::is_some));
    let title = tv(if scope.product.is_some() {
        "titleProduct"
    } else {
        "title"
    });
    let body = move || {
        loaded.get().then(|| {
            let (plan, viz) = (kept(move || plan.get()), kept(move || viz.get()));
            view! {
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <p class="text-ink-muted">{tv("lead")}</p>
                    <span>{move || tv_count("ideas", viz.with(|viz| viz.ideas as usize))}</span>
                </div>
                <Summary scope plan viz />
                <WeekCalendar scope viz week priority />
            }
        })
    };
    view! {
        <Disclosure id=format!("{}-visualization", plan_anchor(scope))
            class_name="rounded-xl border border-line bg-surface">
            <summary class="cursor-pointer px-5 py-4 text-sm font-medium">{title}</summary>
            <div class="flex flex-col gap-5 border-t border-line px-5 py-4 text-sm">
                {move || pending.get().then(|| view! { <Skeleton class_name="h-40" /> })}
                {move || error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                {body}
            </div>
        </Disclosure>
    }
    .into_any()
}

/// «Что нужно сделать»: the progress, the coverage, «Формат / активность», the
/// goal of the quarter and the formats and topics without use.
#[component]
fn Summary(scope: Scope, plan: Memo<ContentPlan>, viz: Memo<PlanVisualization>) -> impl IntoView {
    let anchor = plan_anchor(scope);
    let meta = move || {
        let (key, parts) = plan.with(|plan| period_parts(plan.period.start, plan.period.end));
        let parts: Vec<_> = parts
            .iter()
            .map(|(name, part)| (*name, part.as_str()))
            .collect();
        let priority = viz.with(|viz| tp(&format!("priority.{}", viz.priority.as_str())));
        tva(
            "todoMeta",
            &[("period", &tpa(key, &parts)), ("priority", &priority)],
        )
    };
    let coverage = Memo::new(move |_| viz.with(|viz| viz.coverage.clone()));
    let campaign = move || {
        let campaign = coverage.with(|coverage| coverage.campaign);
        (campaign != PlanCampaignCoverage::ByPlacement).then(|| view! {
            <small class="text-ink-muted">{tv(&format!("campaign.{}", campaign.as_str()))}</small>
        })
    };
    let paid = Memo::new(move |_| viz.with(|viz| viz.product_paid.clone()));
    let has_paid = Memo::new(move |_| paid.with(Option::is_some));
    let quarter = Memo::new(move |_| viz.with(|viz| viz.quarter.clone()));
    let quarter_title = move || {
        quarter.with(|of| {
            let (q, year) = (of.quarter.to_string(), of.year.to_string());
            tva("quarter", &[("q", &q), ("year", &year)])
        })
    };
    let scale = Memo::new(move |_| viz.with(|viz| viz.priority == PlanPriority::Scale));
    let rows = Memo::new(move |_| {
        viz.with(|viz| viz.summary.iter().map(|row| row.row).collect::<Vec<_>>())
    });
    let heads = ["format", "plan", "bank", "planned", "fact", "control"].map(|column| {
        view! { <th class="px-2 py-2 font-medium">{tv(&format!("columns.{column}"))}</th> }
    });
    let table = move || {
        if scale.get() {
            return view! { <tr><td class=CELL colspan="6">{tv("scaleRow")}</td></tr> }.into_any();
        }
        view! {
            <For each=move || rows.get() key=|row| *row let:of>
                <SummaryRow anchor viz row=kept(move || {
                    viz.with(|viz| viz.summary.iter().find(|row| row.row == of).cloned())
                }) />
            </For>
        }
        .into_any()
    };
    let pairs = Memo::new(move |_| {
        viz.with(|viz| {
            let pairs = viz.unused_pairs.iter().map(|pair| {
                let format = tv(&format!("formatNames.{}", pair.row.as_str()));
                let platform = tp(&format!("platforms.{}", pair.platform.as_str()));
                tva("pair", &[("format", &format), ("platform", &platform)])
            });
            pairs.collect::<Vec<_>>()
        })
    });
    let topics = Memo::new(move |_| {
        viz.with(|viz| {
            let topics = viz.stale_topics.iter();
            topics
                .map(|topic| tp(&format!("topics.{}", topic.as_str())))
                .collect::<Vec<_>>()
        })
    });
    view! {
        <section class="flex flex-col gap-4" data-viz-summary="true">
            <div class="flex flex-col">
                <strong>{tv("todo")}</strong>
                <small class="text-ink-muted">{meta}</small>
            </div>
            <Progress data=plan />
            <div class="flex flex-col gap-1">
                <strong>{move || coverage.with(|of| covered(of.covered, of.total))}</strong>
                {campaign}
                <progress class="w-full" aria-label=tv("coverageLabel")
                    value=move || coverage.with(|of| of.covered.to_string())
                    max=move || coverage.with(|of| of.total.max(1).to_string())></progress>
                <small class="text-ink-muted">{tv("coverageNote")}</small>
            </div>
            {move || has_paid.get().then(|| view! {
                <PaidPlacements project=scope.project data=kept(move || paid.get()) />
            })}
            <div class="overflow-x-auto">
                <table class="w-full min-w-[48rem] text-left text-xs">
                    <thead>
                        <tr class="text-ink-muted uppercase">{heads.into_iter().collect_view()}</tr>
                    </thead>
                    <tbody>{table}</tbody>
                </table>
            </div>
            <div class="flex flex-wrap items-end justify-between gap-4">
                <section class="flex min-w-60 flex-col gap-1">
                    <div class="flex flex-wrap gap-x-3">
                        <strong>{quarter_title}</strong>
                        <span>{move || quarter.with(|of| of.published)}{"/"}{move || quarter.with(|of| of.target)}</span>
                        <small class="text-ink-muted">
                            {move || quarter.with(|of| tva("quarterLeft", &[("n", &of.left.to_string())]))}
                        </small>
                    </div>
                    <progress class="w-full" aria-label=tv("quarterLabel")
                        value=move || quarter.with(|of| of.published.to_string())
                        max=move || quarter.with(|of| of.target.max(1).to_string())></progress>
                </section>
                <span>{tv("inBank")}" "<strong>{move || viz.with(|viz| viz.bank_total)}</strong></span>
            </div>
            <div class="flex flex-col gap-2">
                <Unused title="unusedFormats" items=pairs none="allPairsUsed" />
                <Unused title="unusedTopics" items=topics none="allTopicsUsed" />
            </div>
        </section>
    }
}

pub(super) fn covered(covered: u32, total: u32) -> String {
    tva(
        "coverage",
        &[
            ("covered", &covered.to_string()),
            ("total", &total.to_string()),
        ],
    )
}

#[derive(serde::Deserialize)]
struct Rule {
    title: String,
    text: String,
    links: Vec<RuleLink>,
}

#[derive(serde::Deserialize)]
struct RuleLink {
    label: String,
    url: String,
}

#[component]
fn SummaryRow(
    anchor: &'static str,
    viz: Memo<PlanVisualization>,
    row: Memo<PlanSummaryRowView>,
) -> impl IntoView {
    let of = row.with_untracked(|row| row.row);
    let rule = translate_value(
        &format!("implementation.viz.control.{}", of.as_str()),
        Options::default(),
    );
    let rule = serde_json::from_value::<Rule>(rule).ok().map(|rule| {
        let links = rule.links.into_iter().map(|link| view! {
            <a href=link.url target="_blank" rel="noopener noreferrer" class="text-brand underline">{link.label}</a>
        });
        view! {
            <summary class="cursor-pointer">{rule.title}</summary>
            <p class="mt-1">{rule.text}</p>
            <span class="mt-1 flex flex-wrap gap-x-3">{links.collect_view()}</span>
        }
    });
    let base = Memo::new(move |_| row.with(|row| row.base));
    // Direct reports the paid search of a product by placement.
    let paid = move |read: fn(&guru_contracts::PlanPaidVisualization) -> bool| {
        of == PlanRow::PaidSearch && viz.with(|viz| viz.product_paid.as_ref().is_some_and(read))
    };
    let volume = move || {
        if paid(|_| true) {
            return tv("paid.volumeLink");
        }
        row.with(|row| {
            let key = format!("volume.{}", row.plan.text.as_str());
            tpa(&key, &[("n", &row.plan.n.to_string())])
        })
    };
    let planned = move || {
        row.with(|row| match row.days {
            true => tva("days", &[("n", &row.planned.to_string())]),
            false => row.planned.to_string(),
        })
    };
    let fact = move || {
        let available = paid(|paid| {
            let mut placements = paid.placements.iter();
            placements.any(|placement| placement.has_fact && !placement.disabled)
        });
        tv(if available {
            "paid.factAvailable"
        } else {
            "noData"
        })
    };
    view! {
        <tr>
            <td class=CELL>
                <span class="flex flex-col items-start gap-1">
                    <button type="button" class=SMALL on:click=move |_| focus_plan_row(anchor, of.as_str())>
                        {tp(&format!("rows.{}.label", of.as_str()))}
                    </button>
                    <small class=move || if base.get() { "font-medium text-brand" } else { "text-ink-muted" }>
                        {move || tp(if base.get() { "level.base" } else { "level.extra" })}
                    </small>
                </span>
            </td>
            <td class=CELL>{volume}</td>
            <td class=CELL>{move || row.with(|row| row.bank)}</td>
            <td class=CELL>{planned}</td>
            <td class=CELL>{fact}</td>
            <td class=CELL>
                <Disclosure preference="content-plan-visualization:SummaryRow">{rule}</Disclosure>
            </td>
        </tr>
    }
}

/// A list of formats or topics that were not used.
#[component]
fn Unused(title: &'static str, items: Memo<Vec<String>>, none: &'static str) -> impl IntoView {
    let names = move || {
        items.with(|items| match items.is_empty() {
            true => vec![tv(none)],
            false => items.clone(),
        })
    };
    view! {
        <Disclosure preference="content-plan-visualization:Unused"
            class_name="rounded-lg border border-line px-3 py-2">
            <summary class="cursor-pointer">
                {tv(title)}" "<strong>{move || items.with(Vec::len)}</strong>" "<span aria-hidden="true">"›"</span>
            </summary>
            <div class="mt-2 flex flex-wrap gap-1">
                <For each=names key=|name| name.clone() let:name>
                    <span class="rounded-full border border-line px-2 py-0.5 text-xs">{name}</span>
                </For>
            </div>
        </Disclosure>
    }
}

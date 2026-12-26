//! «Точка отсчёта» of the company or a product: the baseline checkpoint and its versions,
//! «Текущая цель» and «Зафиксировать точку отсчёта». Everything shown comes from the server.

use std::time::Duration;

use guru_api_client::ApiError;
use guru_contracts::{
    GateSlug, GoalMetric, ReportBaseline, ReportCaptureOutcome, ReportCheckpoint, ReportGoal,
    ReportGoalPeriod, ReportReadiness, ReportSourceState, Uuid,
};
use guru_ui::{Alert, Button, ButtonVariant, Disclosure, Skeleton, StatusKind, StatusPill};
use leptos::prelude::*;
use leptos_router::components::A;

use super::baseline_model::{anchor, capture_label, day, hides_goal_source_label, stamp};
use crate::features::analytics::unit_economics_view::{amount as format_amount, number};
use crate::features::starting_point::company::{error_message, ta};
use crate::features::starting_point::company_goal_metric_link::CompanyGoalMetricLink;
use crate::features::traffic::ui::gate_path;
use crate::i18n::{Options, t, translate};
use crate::queries::{CompanyProductKey, use_api_queries};
use crate::routes::sidebar_anchors::{StepAnchor, reveal, step_anchor, step_title};

const K: &str = "reports.baseline";
const LINK: &str = "text-sm font-medium text-brand underline-offset-2 hover:underline";

fn tb(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

fn tba(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("{K}.{key}"), args)
}

fn counted(key: &str, count: f64, args: &[(&str, &str)]) -> String {
    translate(
        &format!("{K}.{key}"),
        Options {
            count: Some(count),
            args,
            ..Default::default()
        },
    )
}

/// ru-RU, up to two decimals.
fn amount(value: &str) -> String {
    format_amount(Some(number(value))).unwrap_or_else(|| value.to_owned())
}

fn metric_name(metric: GoalMetric) -> String {
    t(&format!("startingPoint.goal.metrics.{}", metric.as_str()))
}

fn description(goal: &ReportGoal) -> String {
    let text = goal.description.clone().filter(|text| !text.is_empty());
    text.unwrap_or_else(|| tb("noData"))
}

fn show(anchor: StepAnchor) {
    reveal(anchor, Duration::from_secs(5));
}

/// «<описание> · <период> · <цель>» of «Текущая цель».
fn current_goal_line(goal: &ReportGoal, period: Option<&ReportGoalPeriod>) -> String {
    let date = match period.map(|period| (period.start, day(period.end))) {
        Some((Some(start), end)) => {
            tba("goalPeriod.range", &[("start", &day(start)), ("end", &end)])
        }
        Some((None, end)) => tba("goalPeriod.deadline", &[("end", &end)]),
        None => tb("goalPeriod.unknown"),
    };
    let target = goal.target.as_deref().map(|raw| {
        let value = amount(raw);
        match goal.metric {
            Some(metric @ (GoalMetric::Leads | GoalMetric::Sales)) => counted(
                &format!("goalPeriod.{}", metric.as_str()),
                number(raw),
                &[("value", &value)],
            ),
            Some(metric) => format!("{value} {}", metric_name(metric)),
            None => value,
        }
    });
    let weekly = period
        .and_then(|period| period.weekly_minimum.as_deref())
        .map(|value| tba("goalPeriod.weekly", &[("value", &amount(value))]));
    let parts = [Some(description(goal)), Some(date), target, weekly];
    parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// «<описание> · <цель> <показатель>» of a snapshot.
fn goal_line(goal: &ReportGoal) -> String {
    let text = description(goal);
    let Some(target) = &goal.target else {
        return text;
    };
    let metric = goal.metric.map_or_else(|| tb("result"), metric_name);
    format!("{text} · {} {metric}", amount(target))
}

/// A Gate 2 block of a snapshot: a company sidebar step or a product service.
fn readiness_title(key: &str) -> String {
    if key.starts_with("product-") {
        tb(&format!("productReadiness.{key}"))
    } else {
        step_title(t, GateSlug::TrafficReadiness, key, None)
    }
}

#[component]
pub fn ReportBaselineBlock(project: Uuid, product: Option<Uuid>) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let view = queries.report_baseline.observe(move || {
        let project = cache.project_key(Some(project))?;
        Some(CompanyProductKey {
            project,
            product_id: product,
        })
    });
    let failure = Memo::new(move |_| view.failure());
    let data = Memo::new(move |_| view.data());
    let loaded = Memo::new(move |_| data.with(Option::is_some));
    let body = move || {
        if let Some(error) = failure.get() {
            return view! { <Alert>{error_message(&error)}</Alert> }.into_any();
        }
        if !loaded.get() {
            return view! { <Skeleton class_name="h-40" /> }.into_any();
        }
        view! { <Baseline project product data /> }.into_any()
    };
    body.into_any()
}

/// Mounted with its data; the fields stay as they were while it is removed.
#[component]
fn Baseline(
    project: Uuid,
    product: Option<Uuid>,
    data: Memo<Option<ReportBaseline>>,
) -> impl IntoView {
    let first = Memo::new(move |_| {
        data.with(|data| {
            data.as_ref()
                .and_then(|data| data.checkpoints.first().cloned())
        })
    });
    // Newest first.
    let later = Memo::new(move |_| {
        data.with(|data| {
            let all = data.as_ref().map(|data| data.checkpoints.as_slice());
            let later = all.unwrap_or_default().iter().skip(1).rev();
            later.cloned().collect::<Vec<_>>()
        })
    });
    let recorded = Memo::new(move |_| first.with(Option::is_some));
    let current = Memo::new(move |_| {
        data.with(|data| {
            data.as_ref()
                .map(|data| (data.goal.clone(), data.goal_period.clone()))
        })
    });
    let goal = move || {
        current.get().map(|(goal, period)| {
            let line = current_goal_line(&goal, period.as_ref());
            let metric_missing = product.is_none() && goal.metric.is_none();
            view! {
                <p>{tb("currentGoal")}{" "}{line}</p>
                {metric_missing.then(|| view! {
                    <p>
                        {t("startingPoint.goal.metricNotSelected")}{"."}{" "}
                        <CompanyGoalMetricLink project />
                    </p>
                })}
                <GoalSource project product goal mode=tb("mode.current") current_product=product.is_some() />
            }
        })
    };
    let versions = move || {
        let count = later.with(Vec::len);
        (count > 0).then(|| tba("versions", &[("count", &count.to_string())]))
    };
    let has_versions = Memo::new(move |_| later.with(|later| !later.is_empty()));
    let status = Signal::derive(move || {
        if recorded.get() {
            StatusKind::Ready
        } else {
            StatusKind::NotStarted
        }
    });
    let status_label = move || {
        tb(if recorded.get() {
            "status.recorded"
        } else {
            "status.none"
        })
    };
    view! {
        <Disclosure id=anchor(product.is_some()) open=true class_name="rounded-xl border border-line bg-surface">
            <summary class="cursor-pointer px-5 py-4">
                <span class="inline-flex flex-col gap-0.5 align-top">
                    <span class="flex flex-wrap items-center gap-2">
                        <strong class="text-sm font-semibold">{tb("title")}</strong>
                        <StatusPill status label=status_label />
                    </span>
                    <span class="text-xs text-ink-muted">{tb("purpose")}</span>
                </span>
            </summary>
            <div class="flex flex-col items-start gap-3 border-t border-line px-5 py-4 text-sm">
                {move || match first.get() {
                    Some(item) => view! { <Checkpoint project product item /> }.into_any(),
                    None => view! {
                        <p><strong>{tb("empty.strong")}</strong>{" "}{tb("empty.rest")}</p>
                    }.into_any(),
                }}
                <div class="flex flex-col gap-1">{goal}</div>
                <A href=format!("/projects/{project}/passport#passport-metrics-title")
                    on:click=|_| show(StepAnchor::new("passport-metrics-title"))
                    attr:class="rounded-lg border border-line px-3 py-1.5 text-sm hover:bg-canvas">
                    {tb("passport")}
                </A>
                {move || has_versions.get().then(|| view! {
                    <Disclosure preference="report-baseline:ReportBaseline:2" class_name="w-full">
                        <summary class="cursor-pointer font-medium">{versions}</summary>
                        <div class="mt-2 flex flex-col gap-4">
                            // A saved snapshot changes only where its goal leads now.
                            <For each=move || later.get()
                                key=|item| (item.id, item.goal.source.state, item.goal.source.label.clone())
                                let:item>
                                <Checkpoint project product item />
                            </For>
                        </div>
                    </Disclosure>
                })}
                <Capture project product recorded />
            </div>
        </Disclosure>
    }
}

/// «Зафиксировать точку отсчёта» and what came of it.
#[component]
fn Capture(project: Uuid, product: Option<Uuid>, recorded: Memo<bool>) -> impl IntoView {
    let queries = StoredValue::new_local(use_api_queries().ok());
    let pending = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let finished = move |answer: Result<ReportCaptureOutcome, ApiError>| {
        // Nothing is left to update once the block is gone.
        pending.try_set(false);
        failed.try_set(answer.is_err());
        message.try_set(match answer {
            Ok(ReportCaptureOutcome::Recorded) => String::new(),
            Ok(ReportCaptureOutcome::Unchanged) => tb("unchanged"),
            Err(_) => tb("failed"),
        });
    };
    let capture = move |_| {
        let Some(queries) = queries.get_value() else {
            return;
        };
        let Some(project) = queries.cache.project_key(Some(project)) else {
            return;
        };
        pending.set(true);
        message.set(String::new());
        leptos::task::spawn_local(async move {
            let api = queries.api();
            let answer = api.capture_report_baseline(project.project_id, product);
            let answer = answer.await.map(|captured| {
                let outcome = captured.outcome;
                let key = CompanyProductKey {
                    project,
                    product_id: product,
                };
                if queries.cache.is_current(project.session.epoch) {
                    queries.report_captured(key, captured);
                }
                outcome
            });
            finished(answer);
        });
    };
    view! {
        <Button variant=ButtonVariant::Secondary on:click=capture attr:disabled=move || pending.get()>
            {move || tb(&format!("capture.{}", capture_label(failed.get(), recorded.get())))}
        </Button>
        <p role="status" class="text-ink-muted">{move || message.get()}</p>
    }
}

/// «Исторический снимок»: what was saved, and its sources as they are now.
#[component]
fn Checkpoint(project: Uuid, product: Option<Uuid>, item: ReportCheckpoint) -> impl IntoView {
    let ReportCheckpoint {
        id,
        taken_at,
        name,
        goal,
        readiness,
    } = item;
    let name = if name.is_empty() { tb("project") } else { name };
    let deadline = goal
        .deadline
        .map(|date| format!(" · {}", tba("until", &[("date", &date.to_string())])));
    let budget = goal.budget.as_deref().map(|budget| {
        view! { <p>{tba("budget", &[("budget", &amount(budget))])}</p> }
    });
    let line = goal_line(&goal);
    let lines = readiness
        .iter()
        .map(|row| {
            let status = t(&format!("startingPoint.status.{}", row.status.as_str()));
            let title = readiness_title(&row.key);
            view! { <p>{tba("readinessLine", &[("title", &title), ("status", &status)])}</p> }
        })
        .collect_view();
    let sources = 1 + readiness.len();
    let list = view! {
        <GoalSource project product goal mode=tb("mode.checkpoint") />
        {readiness.into_iter().map(|row| view! { <ReadinessSource project row /> }).collect_view()}
    };
    let list = if sources == 1 {
        list.into_any()
    } else {
        view! {
            <Disclosure preference="report-baseline:Checkpoint:2">
                <summary class="cursor-pointer">{tba("sources", &[("count", &sources.to_string())])}</summary>
                <div class="mt-1 flex flex-col gap-1">{list}</div>
            </Disclosure>
        }
        .into_any()
    };
    view! {
        <div id=format!("report-checkpoint-{id}") class="flex w-full flex-col gap-1">
            <p><strong>{tb("checkpoint")}</strong>{" · "}{stamp(taken_at)}{" ·"}{" "}{name}</p>
            <p><strong>{tb("goal")}</strong>{" "}{line}{deadline}</p>
            {budget}
            <p>{tb("composition")}</p>
            <Disclosure preference="report-baseline:Checkpoint">
                <summary class="cursor-pointer font-medium">{tb("details")}</summary>
                <div class="mt-2 flex flex-col gap-1">
                    <p class="text-ink-muted">{tb("detailsLead")}</p>
                    {list}
                    {lines}
                    <p>{tb("facts")}</p>
                </div>
            </Disclosure>
        </div>
    }
}

/// «<Режим> · Gate 0 · Цель · …» with «Открыть источник →», or why there is no
/// source.
#[component]
fn GoalSource(
    project: Uuid,
    product: Option<Uuid>,
    goal: ReportGoal,
    mode: String,
    #[prop(optional)] current_product: bool,
) -> impl IntoView {
    let hides_label = hides_goal_source_label(&goal, current_product);
    let source = goal.source;
    let text = (!hides_label).then(|| match source.state {
        ReportSourceState::Goal => tba("source.goal", &[("label", &source.label)]),
        ReportSourceState::Unavailable => tba("source.unavailable", &[("id", &source.label)]),
        ReportSourceState::Unset => tb("source.unset"),
    });
    let target = if product.is_some() {
        "gate0-block-product-goal"
    } else {
        "gate0-block-project-goal"
    };
    view! {
        <div class="flex flex-wrap items-baseline gap-x-3 text-ink-muted">
            {text.map(|text| view! { <span>{mode}{" ·"}{" "}{text}</span> })}
            {(source.state == ReportSourceState::Goal).then(|| view! {
                <A href=format!("{}#{target}", gate_path(project, GateSlug::StartingPoint))
                    on:click=move |_| show(StepAnchor::new(target)) attr:class=LINK>
                    {tb(if hides_label { "openCurrentGoal" } else { "open" })}
                </A>
            })}
        </div>
    }
}

/// «<Режим> · Gate 2 · Готовность · <блок>» with «Открыть источник →» to it.
#[component]
fn ReadinessSource(project: Uuid, row: ReportReadiness) -> impl IntoView {
    let title = readiness_title(&row.key);
    let open = move |_| {
        if let Some(anchor) = step_anchor(GateSlug::TrafficReadiness, &row.key) {
            show(anchor);
        }
    };
    view! {
        <div class="flex flex-wrap items-baseline gap-x-3 text-ink-muted">
            <span>{tb("mode.checkpoint")}{" ·"}{" "}{tba("source.readiness", &[("title", &title)])}</span>
            <A href=gate_path(project, GateSlug::TrafficReadiness) on:click=open attr:class=LINK>
                {tb("open")}
            </A>
        </div>
    }
}

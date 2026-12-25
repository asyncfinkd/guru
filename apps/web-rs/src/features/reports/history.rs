//! «История развития»: the dated events of the report with their sources. Port
//! of the event list of `report-sections.tsx`.

use std::time::Duration;

use chrono::SecondsFormat;
use guru_contracts::{
    GateSlug, ReportEventKind, ReportEventSource, ReportEventSourceKind, ReportEventValue,
    ReportHistoryEvent, ReportValueKind, Uuid,
};
use guru_ui::Disclosure;
use leptos::prelude::*;
use leptos_router::components::A;

use super::baseline_model::{anchor, stamp};
use super::sections::LINK;
use crate::features::starting_point::company::ta;
use crate::features::traffic::ui::gate_path;
use crate::i18n::t;
use crate::routes::sidebar_anchors::{StepAnchor, reveal, step_anchor};

const K: &str = "reports.sections.history";

/// The events listed before «Более ранние события · N».
const SHOWN: usize = 10;

fn th(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

fn tha(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("{K}.{key}"), args)
}

fn show(anchor: StepAnchor) {
    reveal(anchor, Duration::from_secs(5));
}

/// A side of «<до> → <после>»: the user's text as it is, the others by their label.
fn value_text(value: Option<&ReportEventValue>) -> String {
    let Some(ReportEventValue { kind, value }) = value else {
        return String::new();
    };
    match kind {
        ReportValueKind::Text => value.clone(),
        ReportValueKind::TaskStatus => t(&format!("reports.journal.exportStatus.{value}")),
        ReportValueKind::GoalMetric => t(&format!("startingPoint.goal.metrics.{value}")),
        ReportValueKind::Note => th(&format!("notes.{value}")),
    }
}

fn event_label(event: &ReportHistoryEvent) -> String {
    match event.kind {
        ReportEventKind::GoalField => t(&format!("startingPoint.goal.fields.{}", event.subject)),
        ReportEventKind::TaskStatus => {
            let title = if event.subject.is_empty() {
                th("untitled")
            } else {
                event.subject.clone()
            };
            tha("kinds.task_status", &[("title", &title)])
        }
        kind => th(&format!("kinds.{}", kind.as_str())),
    }
}

#[component]
pub fn History(
    project: Uuid,
    product: Option<Uuid>,
    #[prop(into)] events: Signal<Vec<ReportHistoryEvent>>,
) -> impl IntoView {
    let count = Memo::new(move |_| events.with(Vec::len));
    let none = Memo::new(move |_| count.get() == 0);
    let more = Memo::new(move |_| count.get() > SHOWN);
    let first = Signal::derive(move || {
        events.with(|events| events.iter().take(SHOWN).cloned().collect::<Vec<_>>())
    });
    let rest = Signal::derive(move || {
        events.with(|events| events.iter().skip(SHOWN).cloned().collect::<Vec<_>>())
    });
    let earlier = move || {
        let count = count.get().saturating_sub(SHOWN).to_string();
        tha("earlier", &[("count", &count)])
    };
    move || {
        if none.get() {
            return view! { <p>{th("empty")}</p> }.into_any();
        }
        view! {
            <EventList project product events=first />
            {move || more.get().then(|| view! {
                <Disclosure preference="report-sections:ReportSections" class_name="w-full">
                    <summary class="cursor-pointer font-medium">{earlier}</summary>
                    <EventList project product events=rest start=11 />
                </Disclosure>
            })}
        }
        .into_any()
    }
}

#[component]
fn EventList(
    project: Uuid,
    product: Option<Uuid>,
    events: Signal<Vec<ReportHistoryEvent>>,
    #[prop(optional)] start: Option<i32>,
) -> impl IntoView {
    view! {
        <ol start=start class="flex w-full flex-col gap-3">
            // A renamed task changes the text of its events.
            <For each=move || events.get() key=|event| format!("{event:?}") let:event>
                <Event project product event />
            </For>
        </ol>
    }
}

#[component]
fn Event(project: Uuid, product: Option<Uuid>, event: ReportHistoryEvent) -> impl IntoView {
    let sides = [
        value_text(event.before.as_ref()),
        value_text(event.after.as_ref()),
    ];
    let sides: Vec<_> = sides.into_iter().filter(|side| !side.is_empty()).collect();
    let change = (!sides.is_empty()).then(|| view! { <span>{sides.join(" → ")}</span> });
    let label = event_label(&event);
    view! {
        <li class="flex flex-col gap-0.5">
            <span class="flex flex-wrap items-baseline gap-x-2">
                <time datetime=event.at.to_rfc3339_opts(SecondsFormat::AutoSi, true) class="text-ink-muted">
                    {stamp(event.at)}
                </time>
                <strong>{label}</strong>
                {change}
            </span>
            <EventSource project product source=event.source />
        </li>
    }
}

/// «Источник исторического события · <источник>» with «Открыть источник →»
/// while the record exists.
#[component]
fn EventSource(project: Uuid, product: Option<Uuid>, source: ReportEventSource) -> impl IntoView {
    let id = source.id.map(|id| id.to_string()).unwrap_or_default();
    let open = || t("reports.baseline.open");
    let button = move |anchor: StepAnchor| {
        view! {
            <button type="button" on:click=move |_| show(anchor.clone()) class=LINK>{open()}</button>
        }
        .into_any()
    };
    let (label, link) = match source.kind {
        ReportEventSourceKind::Passport => (
            th("source.passport"),
            Some(
                view! {
                    <A href=format!("/projects/{project}/passport") attr:class=LINK>{open()}</A>
                }
                .into_any(),
            ),
        ),
        ReportEventSourceKind::Checkpoint => {
            let at = source.at.map(stamp).unwrap_or_default();
            let checkpoint =
                StepAnchor::nested(format!("report-checkpoint-{id}"), anchor(product.is_some()));
            (
                tha("source.checkpoint", &[("at", &at)]),
                Some(button(checkpoint)),
            )
        }
        ReportEventSourceKind::Task => {
            let title = match source.label.trim() {
                "" => id.as_str(),
                title => title,
            };
            let row = source.section.and_then(|section| {
                step_anchor(GateSlug::Reports, &format!("{}:{id}", section.as_str()))
            });
            (tha("source.task", &[("title", title)]), row.map(button))
        }
        ReportEventSourceKind::Goal => {
            const GOAL: &str = "gate0-block-project-goal";
            let label = ta("reports.baseline.source.goal", &[("label", &source.label)]);
            let link = view! {
                <A href=format!("{}#{GOAL}", gate_path(project, GateSlug::StartingPoint))
                    on:click=|_| show(StepAnchor::new(GOAL)) attr:class=LINK>
                    {open()}
                </A>
            };
            (label, Some(link.into_any()))
        }
        ReportEventSourceKind::Unavailable => (
            ta("reports.baseline.source.unavailable", &[("id", &id)]),
            None,
        ),
    };
    view! {
        <div class="flex flex-wrap items-baseline gap-x-3 text-ink-muted">
            <span>{th("mode")}{" · "}{label}</span>
            {link}
        </div>
    }
}

//! «Действия календаря»: the planned actions and the confirmed ones, each with
//! its day of the calendar. Port of `CalendarActions` of `report-sections.tsx`.

use std::time::Duration;

use guru_contracts::{CalendarEventStatus, GateSlug, ReportCalendarAction, Uuid};
use leptos::prelude::*;
use leptos_router::components::A;
use serde_json::{Map, Value};

use super::baseline_model::stamp;
use super::sections::LINK;
use crate::features::starting_point::company::ta;
use crate::features::traffic::ui::gate_path;
use crate::i18n::t;
use crate::routes::sidebar_anchors::{StepAnchor, reveal};

const K: &str = "reports.sections.calendar";
const CALENDAR: &str = "marketing-calendar";

fn tc(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

/// Keeps the action's day and scope as the calendar's view, which opens there.
fn keep_calendar_day(project: Uuid, date: &str, product: Option<Uuid>) {
    // A blocked storage only loses the chosen day.
    let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    else {
        return;
    };
    let key = format!("guru-calendar-view:{project}");
    let current = storage.get_item(&key).ok().flatten();
    let Ok(mut view) =
        serde_json::from_str::<Map<String, Value>>(current.as_deref().unwrap_or("{}"))
    else {
        return;
    };
    match product {
        Some(product) => {
            view.insert("scope".into(), "product".into());
            view.insert("product".into(), product.to_string().into());
        }
        None => {
            view.insert("scope".into(), "company".into());
        }
    }
    view.insert("date".into(), date.into());
    view.insert("range".into(), "day".into());
    let _ = storage.set_item(&key, &Value::Object(view).to_string());
}

fn meta(action: &ReportCalendarAction) -> String {
    let parts = [
        action.date.to_string(),
        t(&format!("calendar.type.{}", action.r#type.as_str())),
        action.format.clone(),
        match action.tool.as_str() {
            "" => String::new(),
            tool => t(&format!("calendar.tools.{tool}")),
        },
        match action.status {
            CalendarEventStatus::Planned => tc("planned"),
            status => t(&format!("calendar.status.{}", status.as_str())),
        },
        match action.completed_at {
            Some(at) => ta(&format!("{K}.confirmed"), &[("at", &stamp(at))]),
            None => String::new(),
        },
    ];
    let shown: Vec<_> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    shown.join(" · ")
}

#[component]
pub fn CalendarActions(
    project: Uuid,
    product: Option<Uuid>,
    items: Vec<ReportCalendarAction>,
) -> impl IntoView {
    let (done, plan): (Vec<_>, Vec<_>) = items
        .into_iter()
        .partition(|action| action.status == CalendarEventStatus::Done);
    let row = move |action: ReportCalendarAction| {
        let line = meta(&action);
        let date = action.date.to_string();
        let open = move |_| {
            keep_calendar_day(project, &date, product);
            reveal(StepAnchor::new(CALENDAR), Duration::from_secs(5));
        };
        view! {
            <li class="flex flex-col gap-0.5">
                <strong>{action.title}</strong>
                <span class="text-ink-muted">{line}</span>
                <A href=format!("{}#{CALENDAR}", gate_path(project, GateSlug::Implementation))
                    on:click=open attr:class=LINK>
                    {tc("open")}
                </A>
            </li>
        }
    };
    let list = move |title: &str, actions: Vec<ReportCalendarAction>| {
        (!actions.is_empty()).then(|| {
            view! {
                <h5 class="font-medium">{tc(title)}</h5>
                <ul class="flex flex-col gap-2">{actions.into_iter().map(row).collect_view()}</ul>
            }
        })
    };
    view! {
        <div class="flex w-full flex-col gap-2">
            <h4 class="font-semibold">{tc("title")}</h4>
            {list("plan", plan)}
            {list("facts", done)}
        </div>
    }
}

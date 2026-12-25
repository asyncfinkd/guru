//! «События …»: the entries of the selected day, its preparations and
//! «Добавить действие». Port of `DayPanel` in `marketing-calendar.tsx`.

use std::time::Duration;

use guru_contracts::{CalendarEventType, CalendarPreparation};
use guru_ui::{Button, ButtonVariant, Disclosure};
use leptos::{html, prelude::*};
use wasm_bindgen::JsCast;

use super::calendar::{Calendar, LINK, focus_new_title, tk, tka};
use super::calendar_cards::{Cards, MINTRUD};
use super::calendar_form::EventForm;
use super::calendar_model::new_draft;
use super::plan::SMALL;

#[component]
pub(super) fn DayPanel(calendar: Calendar) -> impl IntoView {
    let data = calendar.data;
    let date = Memo::new(move |_| data.with(|data| data.view.date));
    let owner = Memo::new(move |_| calendar.owner());
    // «Добавить публикацию» asks for a new form.
    let publication = RwSignal::new(0_u32);
    let panel = NodeRef::<html::Section>::new();
    let scope = move || match owner.get() {
        Some(owner) => calendar.product_name(owner).unwrap_or_default(),
        None => tk("company"),
    };
    let holiday = Memo::new(move |_| {
        let holiday = data.with(|data| data.view.day_holiday.clone());
        holiday.filter(|holiday| !holiday.is_empty())
    });
    let preparations = Memo::new(move |_| data.with(|data| data.view.day_preparations.clone()));
    let empty = Memo::new(move |_| {
        holiday.with(Option::is_none)
            && data.with(|data| data.view.day.is_empty())
            && preparations.with(Vec::is_empty)
    });
    let add_publication = move |_| {
        publication.update(|publication| *publication += 1);
        let Some(panel) = panel.get_untracked() else {
            return;
        };
        let add = panel.query_selector(":scope > details[data-add]");
        if let Some(add) = add.ok().flatten() {
            add.unchecked_into::<web_sys::HtmlDetailsElement>()
                .set_open(true);
        }
        set_timeout(move || focus_new_title(&panel), Duration::ZERO);
    };
    let form = move || Some((date.get(), owner.get(), publication.get()));
    view! {
        <section class="flex flex-col gap-3" node_ref=panel aria-labelledby="calendar-day-title">
            <h4 id="calendar-day-title" class="font-semibold" aria-live="polite">
                {move || tka("dayTitle", &[("date", &date.get().to_string())])}
            </h4>
            <div class="flex flex-wrap items-center gap-2">
                <Button variant=ButtonVariant::Secondary attr:disabled=true>{tk("ai")}</Button>
                <span class="text-ink-muted">{scope}</span>
            </div>
            <p class="text-ink-muted">
                {move || data.with(|data| tk(&format!("aiLimit.{}", data.view.ai_limit.as_str())))}
            </p>
            <p role="status">{move || calendar.feedback.get()}</p>
            {move || holiday.get().map(|holiday| view! {
                <p>
                    {tka("holiday", &[("title", &tk(&format!("holidays.{holiday}")))])}
                    <a class=LINK href=MINTRUD target="_blank" rel="noopener noreferrer">{tk("holidaySource")}</a>
                </p>
            })}
            <Cards calendar of=|view| &view.day open=true />
            <For each=move || preparations.get()
                key=|item| (item.event, item.template.clone(), item.owner, item.event_date, item.title.clone())
                let:item>
                <Preparation calendar item />
            </For>
            {move || empty.get().then(|| view! { <p>{tk("dayEmpty")}</p> })}
            <div>
                <Button variant=ButtonVariant::Secondary on:click=add_publication>{tk("addPublication")}</Button>
            </div>
            <Disclosure preference="marketing-calendar:DayPanel" attr:data-add="true"
                class_name="rounded-xl border border-line bg-surface">
                <summary class="flex cursor-pointer flex-col px-4 py-3">
                    <strong>{tk("add")}</strong>
                    <span class="text-xs text-ink-muted">{tk("addHint")}</span>
                </summary>
                <div class="border-t border-line px-4 py-3">
                    <For each=form key=|key| *key let:key>{
                        let (date, owner, publication) = key;
                        let kind = match publication {
                            0 => CalendarEventType::Internal,
                            _ => CalendarEventType::Content,
                        };
                        view! { <EventForm calendar initial=new_draft(date, owner, kind) /> }
                    }</For>
                </div>
            </Disclosure>
        </section>
    }
}

#[component]
fn Preparation(calendar: Calendar, item: CalendarPreparation) -> impl IntoView {
    let title = match item.template.as_deref().filter(|name| !name.is_empty()) {
        Some(template) => tk(&format!("templates.{template}.name")),
        None => item.title,
    };
    let title = tka("dayPreparation", &[("title", &title)]);
    let owner = item.owner;
    let owner = move || {
        owner.map(|owner| format!(" · {}", calendar.product_name(owner).unwrap_or_default()))
    };
    let date = item.event_date.map(|date| date.to_string());
    let when = match &date {
        Some(date) => tka("dayPreparationEvent", &[("date", date)]),
        None => tk("dayPreparationUndated"),
    };
    view! {
        <p class="flex flex-wrap items-center gap-2">
            <span>{title}{owner}" · "{when}</span>
            {date.map(|date| view! {
                <button type="button" class=SMALL on:click=move |_| calendar.choose(date.clone())>
                    {tk("openEvent")}
                </button>
            })}
        </p>
    }
}

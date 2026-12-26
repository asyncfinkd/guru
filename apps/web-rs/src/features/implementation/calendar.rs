//! «Маркетинговый календарь событий» at the bottom of Gate 3: the quarter, the
//! selected day, the period and the due lists. Port of
//! `marketing-calendar.tsx`.

use std::{cell::Cell, rc::Rc, time::Duration};

use guru_contracts::{
    CalendarDayMarks, CalendarRange, CalendarScope, GateSlug, MarketingCalendar, NaiveDate, Uuid,
};
use guru_ui::{Alert, Button, ButtonVariant, Card, Disclosure, SelectField, Skeleton, TextField};
use leptos::{
    html,
    leptos_dom::helpers::{set_timeout_with_handle, window_event_listener_untyped},
    prelude::*,
};
use leptos_router::components::A;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{HtmlElement, ResizeObserver};

use super::calendar_cards::Cards;
use super::calendar_day::DayPanel;
use super::calendar_model::{long_day, month_cells, month_name, read_view, view_key, write_view};
use super::message::kept;
use super::plan::SMALL;
use super::reveal::focus_without_scroll;
use super::visualization::shown;
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::features::traffic::ui::gate_path;
use crate::i18n::{Options, t, translate};
use crate::queries::{CalendarParams, FeatureKey, ProjectKey, use_api_queries};

/// Gate 5 «Календарь» and `#marketing-calendar` lead to this heading.
const ANCHOR: &str = "marketing-calendar";
pub(super) const LINK: &str = "text-brand underline-offset-2 hover:underline";
const SCOPES: [CalendarScope; 4] = [
    CalendarScope::All,
    CalendarScope::Company,
    CalendarScope::Product,
    CalendarScope::Tool,
];
const RANGES: [CalendarRange; 4] = [
    CalendarRange::Day,
    CalendarRange::Week,
    CalendarRange::Month,
    CalendarRange::Quarter,
];
const LEGEND: [(&str, &str); 5] = [
    ("event", "bg-brand"),
    ("prep", "bg-status-work"),
    ("rule", "bg-status-ready"),
    ("ai", "bg-ink-muted"),
    ("holiday", "bg-status-problem"),
];

pub(super) fn tk(key: &str) -> String {
    t(&format!("calendar.{key}"))
}

pub(super) fn tka(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("calendar.{key}"), args)
}

/// The shown calendar with what its parts change.
#[derive(Clone, Copy)]
pub(super) struct Calendar {
    pub project: Uuid,
    pub data: Memo<MarketingCalendar>,
    /// Only the browser keeps the view, for every project.
    view: RwSignal<CalendarParams>,
    /// The outcome of the last change: a confirmation or the refusal.
    pub feedback: RwSignal<String>,
    /// Grows with every choice. As in React, a control shows the old value
    /// until the chosen view has been read.
    choices: RwSignal<u32>,
}

impl Calendar {
    fn change(self, patch: impl FnOnce(&mut CalendarParams)) {
        self.view.update(patch);
        self.choices.update(|choices| *choices += 1);
    }

    /// Today is not remembered as a chosen day.
    pub fn choose(self, date: String) {
        let today = self.data.with_untracked(|data| data.view.today.to_string());
        self.change(|view| view.date = (date != today).then_some(date));
    }

    fn controlled(
        self,
        read: impl Fn(&MarketingCalendar) -> String + Send + Sync + 'static,
    ) -> impl Fn() -> String + Send + Sync + 'static {
        move || {
            self.choices.track();
            self.data.with(&read)
        }
    }

    /// The products of the chosen scope; `None` for the company's events.
    pub fn owner(self) -> Option<Uuid> {
        self.data.with(|data| {
            let product = data.view.product;
            product.filter(|_| data.view.scope == CalendarScope::Product)
        })
    }

    pub fn product_name(self, id: Uuid) -> Option<String> {
        self.data.with(|data| {
            let mut products = data.products.iter();
            products
                .find(|product| product.id == id)
                .map(|product| product.name.clone())
        })
    }

    /// Sends a change. It stays pending until the calendar has been read again,
    /// as in React; `saved` runs then, while its form is still shown.
    pub fn send<T: 'static>(
        self,
        save: Save,
        request: impl AsyncFnOnce(guru_api_client::ApiClient) -> Result<T, guru_api_client::ApiError>
        + 'static,
        saved: impl FnOnce() + 'static,
    ) {
        let Some(ready) = save.prepare() else {
            return;
        };
        let view = self.view;
        ready.send_then(
            request,
            async move |queries, key: ProjectKey, _| {
                queries.calendar_changed(key);
                if let Some(params) = view.try_get_untracked() {
                    let key = FeatureKey { scope: key, params };
                    queries.calendar.fetch(key).await;
                }
                // Let the cards follow first: a form whose card has moved to another
                // day is gone and reports nothing, as in React.
                leptos::task::tick().await;
            },
            saved,
        );
    }
}

fn calendar_anchor_active() -> bool {
    location()
        .hash()
        .is_ok_and(|hash| hash.strip_prefix('#') == Some(ANCHOR))
}

fn reveal_calendar_heading(heading: HtmlElement) {
    if !calendar_anchor_active() {
        return;
    }
    const INPUT: [&str; 4] = ["pointerdown", "wheel", "touchstart", "keydown"];
    let stopped = Rc::new(Cell::new(false));
    let resize_heading = heading.clone();
    let resized = Closure::<dyn FnMut()>::new(move || {
        if !calendar_anchor_active()
            || !document()
                .active_element()
                .is_some_and(|active| active.id() == ANCHOR)
        {
            return;
        }
        let top = resize_heading.get_bounding_client_rect().top();
        let height = window()
            .inner_height()
            .ok()
            .and_then(|height| height.as_f64());
        if top < 0.0 || height.is_some_and(|height| top >= height) {
            resize_heading.scroll_into_view();
        }
    });
    let observer = ResizeObserver::new(resized.as_ref().unchecked_ref()).ok();
    let input = INPUT.map(|event| {
        let stopped = stopped.clone();
        let observer = observer.clone();
        window_event_listener_untyped(event, move |_| {
            stopped.set(true);
            if let Some(observer) = &observer {
                observer.disconnect();
            }
        })
    });
    let resize = observer.clone();
    let timer = set_timeout_with_handle(
        move || {
            if !stopped.get() && calendar_anchor_active() && heading.is_connected() {
                heading.scroll_into_view();
                focus_without_scroll(&heading);
                // The blocks above can expand after the initial scroll.
                if let Some((resize, layout)) =
                    resize.as_ref().zip(heading.closest("main").ok().flatten())
                {
                    resize.observe(&layout);
                }
            }
        },
        Duration::from_millis(300),
    )
    .ok();
    let watch = StoredValue::new_local((observer, resized));
    on_cleanup(move || {
        if let Some(timer) = timer {
            timer.clear();
        }
        for listener in input {
            listener.remove();
        }
        watch.with_value(|(observer, _resized)| {
            if let Some(observer) = observer {
                observer.disconnect();
            }
        });
    });
}

#[component]
pub fn MarketingCalendarBlock(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let storage = || window().local_storage().ok().flatten();
    let key = view_key(project);
    let raw = storage().and_then(|storage| storage.get_item(&key).ok().flatten());
    let view = RwSignal::new(read_view(raw.as_deref()));
    Effect::new(move |_| {
        // A full or blocked storage only loses the remembered view.
        if let Some(storage) = storage() {
            let _ = storage.set_item(&key, &view.with(write_view));
        }
    });
    let query = queries.calendar.observe(move || {
        cache.project_key(Some(project)).map(|scope| FeatureKey {
            scope,
            params: view.get(),
        })
    });
    let data = shown(query);
    let failure = Memo::new(move |_| query.error());
    let loaded = Memo::new(move |_| data.with(Option::is_some));
    let heading = NodeRef::<html::H2>::new();
    heading.on_load(move |heading| reveal_calendar_heading(heading.unchecked_into()));
    let body = move || {
        loaded.get().then(|| {
            let calendar = Calendar {
                project,
                data: kept(move || data.get()),
                view,
                feedback: RwSignal::new(String::new()),
                choices: RwSignal::new(0),
            };
            view! { <Body calendar /> }
        })
    };
    view! {
        <Card class_name="px-6 py-6">
            <section class="flex flex-col gap-5 text-sm" data-calendar-embedded="true">
                <h2 id=ANCHOR node_ref=heading tabindex="-1" class="text-lg font-semibold outline-none">{tk("title")}</h2>
                {move || (!loaded.get() && failure.with(Option::is_none)).then(|| view! { <Skeleton class_name="h-64" /> })}
                {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                {body}
            </section>
        </Card>
    }
    .into_any()
}

#[component]
fn Body(calendar: Calendar) -> impl IntoView {
    let data = calendar.data;
    let quarter = move || {
        data.with(|data| {
            let quarter = &data.view.quarter;
            let (n, year) = (quarter.number.to_string(), quarter.year.to_string());
            tka("quarter", &[("n", &n), ("year", &year)])
        })
    };
    let now = move || {
        data.with(|data| {
            let date = data.view.today.to_string();
            let args = [("date", &*date), ("time", &data.time), ("zone", &data.zone)];
            tka("now", &args)
        })
    };
    let summary = move || {
        data.with(|data| {
            let next = data.view.next.as_ref().map(|next| {
                let date = next.date.to_string();
                tka("next", &[("date", &date), ("title", &next.title)])
            });
            let overdue = translate(
                "calendar.overdue",
                Options {
                    count: Some(data.view.overdue_count as f64),
                    ..Default::default()
                },
            );
            next.unwrap_or_default() + &overdue
        })
    };
    let scopes = SCOPES.map(|scope| (scope.as_str(), tk(&format!("scope.{}", scope.as_str()))));
    let ranges = RANGES.map(|range| (range.as_str(), tk(&format!("range.{}", range.as_str()))));
    let choose_scope = Callback::new(move |value: String| {
        let scope = SCOPES.into_iter().find(|scope| scope.as_str() == value);
        if let Some(scope) = scope {
            calendar.change(|view| view.scope = scope);
        }
    });
    let choose_range = Callback::new(move |value: String| {
        let range = RANGES.into_iter().find(|range| range.as_str() == value);
        if let Some(range) = range {
            calendar.change(|view| view.range = range);
        }
    });
    let choose_product = Callback::new(move |value: String| {
        calendar.change(|view| view.product = value.parse().ok());
    });
    let products = Memo::new(move |_| data.with(|data| data.products.clone()));
    let by_product = Memo::new(move |_| {
        data.with(|data| data.view.scope == CalendarScope::Product && !data.products.is_empty())
    });
    let period = move || {
        data.with(|data| {
            let view = &data.view;
            let (from, to) = (view.period_from.to_string(), view.period_to.to_string());
            let count = view.period_count.to_string();
            tka(
                "periodMeta",
                &[("from", &from), ("to", &to), ("count", &count)],
            )
        })
    };
    let no_period = Memo::new(move |_| {
        data.with(|data| {
            let empty = data.view.period.is_empty();
            empty.then_some(match data.view.period_count {
                0 => "periodEmpty",
                _ => "periodAllShown",
            })
        })
    });
    let overdue = Memo::new(move |_| data.with(|data| data.view.overdue.clone()));
    let late = Memo::new(move |_| data.with(|data| data.view.overdue_count));
    let has_late = Memo::new(move |_| late.get() > 0);
    let undated = Memo::new(move |_| data.with(|data| data.view.undated.len()));
    let has_undated = Memo::new(move |_| undated.get() > 0);
    view! {
        <section class="flex flex-col gap-1">
            <h3 class="text-base font-semibold">{quarter}</h3>
            <p>{now}</p>
            <p>{summary}</p>
        </section>
        <div class="flex flex-wrap gap-4" aria-label=tk("area")>
            <SelectField label=tk("scope.label") on_change=choose_scope
                value=calendar.controlled(|data| data.view.scope.as_str().to_owned())>
                {options(&scopes)}
            </SelectField>
            {move || by_product.get().then(|| view! {
                <SelectField label=tk("product") on_change=choose_product
                    value=calendar.controlled(|data| {
                        data.view.product.map(|id| id.to_string()).unwrap_or_default()
                    })>
                    <For each=move || products.get() key=|product| (product.id, product.name.clone()) let:product>
                        <option value=product.id.to_string()>{product.name}</option>
                    </For>
                </SelectField>
            })}
        </div>
        <QuarterGrid calendar />
        <section class="flex flex-col gap-4" aria-label=tk("current")>
            <h3 class="text-base font-semibold">{tk("current")}</h3>
            <SelectField label=tk("range.label") class_name="max-w-xs" on_change=choose_range
                value=move || calendar.view.with(|view| view.range.as_str().to_owned())>
                {options(&ranges)}
            </SelectField>
            <DayPanel calendar />
            <section class="flex flex-col gap-2" id="calendar-recommendations" aria-label=tk("recommendationsLabel")>
                <h4 class="font-semibold">{tk("recommendations")}</h4>
                <p>{tk("recommendationsEmpty")}</p>
            </section>
            <section class="flex flex-col gap-2">
                <h4 class="font-semibold">{tk("period")}</h4>
                <p class="text-ink-muted">{period}</p>
                <Cards calendar of=|view| &view.period />
                {move || no_period.get().map(|key| view! { <p>{tk(key)}</p> })}
            </section>
        </section>
        <Settings calendar />
        {move || has_late.get().then(|| view! {
            <Section title="overdueTitle" hint=move || late.get().to_string()>
                <For each=move || overdue.get() key=|due| (due.event, due.date, due.title.clone()) let:due>
                    <p class="flex flex-wrap items-center gap-2">
                        {tka("overdueLine", &[("date", &due.date.to_string()), ("title", &due.title)])}
                        <button type="button" class=SMALL on:click=move |_| calendar.choose(due.date.to_string())>
                            {tk("go")}
                        </button>
                    </p>
                </For>
            </Section>
        })}
        {move || has_undated.get().then(|| view! {
            <Section title="undatedTitle" hint=move || undated.get().to_string()>
                <Cards calendar of=|view| &view.undated />
            </Section>
        })}
    }
}

/// The options of a select for `(value, label)`.
pub(super) fn options(options: &[(&'static str, String)]) -> impl IntoView + use<> {
    let options = options.iter().cloned();
    options
        .map(|(value, label)| view! { <option value=value>{label}</option> })
        .collect_view()
}

/// The disclosures below the period share one remembered choice, as in React.
#[component]
fn Section(title: &'static str, #[prop(into)] hint: TextProp, children: Children) -> impl IntoView {
    view! {
        <Disclosure preference="marketing-calendar:Disclosure"
            class_name="rounded-xl border border-line bg-surface">
            <summary class="flex cursor-pointer flex-col px-4 py-3">
                <strong>{tk(title)}</strong>
                <span class="text-xs text-ink-muted">{move || hint.get().to_string()}</span>
            </summary>
            <div class="flex flex-col gap-2 border-t border-line px-4 py-3">{children()}</div>
        </Disclosure>
    }
}

/// ‹ «Сегодня» ›, the three months with their marks and the legend.
#[component]
fn QuarterGrid(calendar: Calendar) -> impl IntoView {
    let data = calendar.data;
    let step = move |read: fn(&MarketingCalendar) -> Option<NaiveDate>| {
        Memo::new(move |_| data.with(read))
    };
    let back = step(|data| data.view.quarter_back);
    let forward = step(|data| data.view.quarter_forward);
    let go = move |to: Memo<Option<NaiveDate>>| {
        if let Some(date) = to.get_untracked() {
            calendar.choose(date.to_string());
        }
    };
    let months = Memo::new(move |_| data.with(|data| data.view.quarter.months.clone()));
    let legend = LEGEND.map(|(kind, color)| {
        view! {
            <span class="flex items-center gap-1">
                <i aria-hidden="true" class=format!("h-2 w-2 rounded-full {color}")></i>
                {tk(&format!("legend.{kind}"))}
            </span>
        }
    });
    view! {
        <section class="flex flex-col gap-3" aria-label=tk("quarterGrid")>
            <div class="flex gap-2">
                <Button variant=ButtonVariant::Secondary attr:aria-label=tk("back")
                    attr:disabled=move || back.get().is_none() on:click=move |_| go(back)>"‹"</Button>
                <Button variant=ButtonVariant::Secondary
                    on:click=move |_| calendar.change(|view| view.date = None)>{tk("today")}</Button>
                <Button variant=ButtonVariant::Secondary attr:aria-label=tk("forward")
                    attr:disabled=move || forward.get().is_none() on:click=move |_| go(forward)>"›"</Button>
            </div>
            <div class="grid gap-4 md:grid-cols-3">
                <For each=move || months.get() key=|first| *first let:first><Month calendar first /></For>
            </div>
            <div class="flex flex-wrap gap-4 text-xs text-ink-muted">{legend.into_iter().collect_view()}</div>
            <p class="text-ink-muted">{tk("legendNote")}</p>
        </section>
    }
}

#[component]
fn Month(calendar: Calendar, first: NaiveDate) -> impl IntoView {
    let weekdays = tk("weekdays");
    let weekdays = weekdays
        .split(' ')
        .map(|day| view! { <span class="text-ink-muted">{day.to_owned()}</span> })
        .collect_view();
    let cells = month_cells(first).into_iter().map(|day| match day {
        Some(day) => view! { <DayCell calendar day /> }.into_any(),
        None => view! { <span></span> }.into_any(),
    });
    view! {
        <div>
            <p class="mb-1 font-medium">{month_name(first)}</p>
            <div class="grid grid-cols-7 gap-1 text-center text-xs">{weekdays}{cells.collect_view()}</div>
        </div>
    }
}

#[component]
fn DayCell(calendar: Calendar, day: NaiveDate) -> impl IntoView {
    let data = calendar.data;
    let marks = Memo::new(move |_| {
        data.with(|data| {
            data.view
                .marks
                .iter()
                .find(|mark| mark.date == day)
                .cloned()
        })
    });
    let marked = move |read: fn(&CalendarDayMarks) -> bool| {
        Memo::new(move |_| marks.with(|marks| marks.as_ref().is_some_and(read)))
    };
    let kinds = [
        ("event", "bg-brand", marked(|mark| mark.event)),
        ("prep", "bg-status-work", marked(|mark| mark.prep)),
        (
            "holiday",
            "bg-status-problem",
            marked(|mark| {
                let holiday = mark.holiday.as_ref();
                holiday.is_some_and(|holiday| !holiday.is_empty())
            }),
        ),
    ];
    let label = move || {
        let marks = kinds.iter().filter(|(_, _, on)| on.get());
        let marks = marks.map(|(kind, _, _)| tk(&format!("marks.{kind}")));
        let parts = std::iter::once(long_day(day)).chain(marks);
        parts.collect::<Vec<_>>().join(" · ")
    };
    let dots = kinds.map(|(_, color, on)| {
        move || {
            on.get()
                .then(|| view! { <i class=format!("h-1.5 w-1.5 rounded-full {color}")></i> })
        }
    });
    let selected = Memo::new(move |_| data.with(|data| data.view.date == day));
    let today = Memo::new(move |_| data.with(|data| data.view.today == day));
    let class = move || {
        let state = match selected.get() {
            true => "border-brand bg-brand/10",
            false => "border-transparent hover:bg-canvas",
        };
        let weight = if today.get() { "font-semibold" } else { "" };
        format!("flex h-9 flex-col items-center justify-center rounded-md border {state} {weight}")
    };
    view! {
        <button type="button" aria-label=label aria-pressed=move || selected.get().to_string()
            aria-current=move || today.get().then_some("date") class=class
            on:click=move |_| calendar.choose(day.to_string())>
            <span>{chrono::Datelike::day(&day)}</span>
            <span class="flex h-1.5 gap-0.5" aria-hidden="true">{dots.into_iter().collect_view()}</span>
        </button>
    }
}

/// «Дополнительные настройки»: the platform, any date and the note.
#[component]
fn Settings(calendar: Calendar) -> impl IntoView {
    let project = calendar.project;
    let save = Save::new(project);
    let draft = RwSignal::new(None::<String>);
    let stored = Memo::new(move |_| calendar.data.with(|data| data.note.clone()));
    let period = Memo::new(move |_| draft.get().unwrap_or_else(|| stored.get()));
    let message = RwSignal::new(String::new());
    super::calendar_cards::report_failure(save, message);
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let period = period.get_untracked();
        let body = guru_contracts::CalendarNoteInput {
            period: period.clone(),
        };
        calendar.send(
            save,
            async move |api| api.set_calendar_note(project, &body).await,
            move || {
                draft.update(|draft| {
                    draft.take_if(|draft| *draft == period);
                });
                message.set(tk("messages.saved"));
            },
        );
    };
    let tools = Memo::new(move |_| calendar.data.with(|data| data.view.tool_options.clone()));
    let choose_tool = Callback::new(move |tool: String| {
        calendar.change(|view| view.tool = Some(tool).filter(|tool| !tool.is_empty()));
    });
    let choose_date = Callback::new(move |date: String| match date.is_empty() {
        // The cleared field shows the selected day again.
        true => calendar.choices.update(|choices| *choices += 1),
        false => calendar.choose(date),
    });
    let strategy = gate_path(project, GateSlug::StartingPoint);
    view! {
        <Section title="settings" hint=tk("settingsHint")>
            <SelectField label=tk("platform") on_change=choose_tool
                value=calendar.controlled(|data| data.view.tool.clone().unwrap_or_default())>
                <option value="">{tk("allPlatforms")}</option>
                <For each=move || tools.get() key=|tool| tool.clone() let:tool>
                    <option value=tool.clone()>{tk(&format!("tools.{tool}"))}</option>
                </For>
            </SelectField>
            <TextField label=tk("selectedDate") input_type="date" attr:min="1901-01-01" attr:max="2099-12-31"
                on_change=choose_date value=calendar.controlled(|data| data.view.date.to_string()) />
            <form class="flex flex-col gap-2" on:submit=submit>
                <TextField label=tk("periodNote") attr:maxlength="500" value=move || period.get()
                    on_change=Callback::new(move |value| draft.set(Some(value))) />
                <div class="flex items-center gap-2">
                    <Button button_type="submit" variant=ButtonVariant::Secondary
                        attr:disabled=move || save.pending.get()>{tk("saveNote")}</Button>
                    <span role="status" class="text-ink-muted">{move || message.get()}</span>
                </div>
            </form>
            <div class="flex flex-wrap gap-4">
                <A href=format!("/projects/{project}/passport") attr:class=LINK>{tk("passportLink")}</A>
                <A href=strategy attr:class=LINK>{tk("strategyLink")}</A>
            </div>
        </Section>
    }
}

/// Focuses the title of the new event once its form has been shown.
pub(super) fn focus_new_title(panel: &web_sys::Element) {
    let Ok(titles) = panel.query_selector_all("input[name=title]") else {
        return;
    };
    // The cards of the day above have forms of their own.
    let last = titles
        .length()
        .checked_sub(1)
        .and_then(|at| titles.item(at));
    if let Some(title) = last.and_then(|title| title.dyn_into::<web_sys::HtmlElement>().ok()) {
        let _ = title.focus();
    }
}

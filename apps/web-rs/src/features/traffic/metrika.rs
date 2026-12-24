//! The values of the «Яндекс Метрика · Компания» steps, the control view and the
//! primary goal. Port of `metrika-field.tsx`, `metrika-control-view.tsx` and
//! `metrika-primary-goal.tsx`.

use guru_api_client::ApiError;
use guru_contracts::{
    MetrikaControlInput, MetrikaControlStatus, MetrikaField, MetrikaFields, MetrikaFilterMode,
    MetrikaGoalState, MetrikaPrimaryGoal, MetrikaPrimaryGoalInput, MetrikaYesNo, ServiceStatus,
    TrafficReadiness, Uuid,
};
use guru_ui::Alert;
use leptos::prelude::*;
use leptos_router::components::A;

use super::save::Save;
use super::ui::Pill;
use super::webmaster_view::metrika_audit;
use crate::features::starting_point::company::{error_message, ta};
use crate::forms::{blur::on_leave, serial_save::js_trim};
use crate::i18n::t;
use crate::queries::{ControlViewKey, MetrikaChange, use_api_queries};

const INPUT: &str = "w-64 rounded-lg border border-line bg-surface px-2 py-1 text-sm";

fn tf(key: &str) -> String {
    t(&format!("traffic.metrikaField.{key}"))
}

fn values(data: Memo<TrafficReadiness>) -> MetrikaFields {
    data.with_untracked(|data| data.metrika.clone())
}

/// The value of a step. A changed one makes the confirmations of the old value
/// «Требует повторной проверки».
#[component]
pub fn MetrikaValue(
    project: Uuid,
    field: MetrikaField,
    data: Memo<TrafficReadiness>,
) -> impl IntoView {
    let save = Save::new(project);
    let store = move |next: MetrikaFields| {
        let change = if field == MetrikaField::CounterId {
            MetrikaChange::Counter
        } else {
            MetrikaChange::Setting
        };
        save.send(
            async move |api| api.set_metrika_fields(project, &next).await,
            move |queries, key, saved| queries.metrika_saved(key, saved, change),
            || {},
        );
    };
    let choice = move |options: &'static [&'static str],
                       get: fn(&MetrikaFields) -> &'static str,
                       set: fn(&mut MetrikaFields, &str)| {
        let chosen = Memo::new(move |_| data.with(|data| get(&data.metrika)));
        let option = move |of: &'static str| {
            let label = if of.is_empty() {
                tf("unset")
            } else {
                tf(&format!("options.{of}"))
            };
            view! { <option value=of prop:selected=move || chosen.get() == of>{label}</option> }
        };
        view! {
            <select class=INPUT disabled=save.pending
                on:change=move |event| {
                    let next = event_target_value(&event);
                    // Controlled: the choice changes with the server's answer.
                    event_target::<web_sys::HtmlSelectElement>(&event).set_value(chosen.get_untracked());
                    let mut fields = values(data);
                    set(&mut fields, &next);
                    store(fields);
                }>
                {option("")}
                {options.iter().map(|of| option(of)).collect_view()}
            </select>
        }
        .into_any()
    };
    const YES_NO: &[&str] = &["yes", "no"];
    let input = match field {
        MetrikaField::CounterCheck => return view! { <CounterCheck project data /> }.into_any(),
        MetrikaField::CounterId => counter_input(save, data, store),
        MetrikaField::AutomaticGoals => choice(
            YES_NO,
            |fields| fields.automatic_goals.map_or("", MetrikaYesNo::as_str),
            |fields, next| fields.automatic_goals = parse_yes_no(next),
        ),
        MetrikaField::Webvisor => choice(
            YES_NO,
            |fields| fields.webvisor.map_or("", MetrikaYesNo::as_str),
            |fields, next| fields.webvisor = parse_yes_no(next),
        ),
        MetrikaField::FilterMode => choice(
            &["ip", "cookie", "off"],
            |fields| fields.filter_mode.map_or("", MetrikaFilterMode::as_str),
            |fields, next| {
                fields.filter_mode = match next {
                    "ip" => Some(MetrikaFilterMode::Ip),
                    "cookie" => Some(MetrikaFilterMode::Cookie),
                    "off" => Some(MetrikaFilterMode::Off),
                    _ => None,
                };
            },
        ),
    };
    view! {
        <label class="flex flex-col gap-1 text-xs">
            <span class="text-ink-muted">{tf(field.as_str())}</span>
            {input}
            {move || save.error.get().map(|error| view! {
                <span class="text-status-problem">{error_message(&error)}</span>
            })}
        </label>
    }
    .into_any()
}

fn parse_yes_no(text: &str) -> Option<MetrikaYesNo> {
    match text {
        "yes" => Some(MetrikaYesNo::Yes),
        "no" => Some(MetrikaYesNo::No),
        _ => None,
    }
}

/// «ID счётчика», saved on blur. Until the answer it shows the saved value.
fn counter_input(
    save: Save,
    data: Memo<TrafficReadiness>,
    store: impl Fn(MetrikaFields) + Copy + 'static,
) -> AnyView {
    let saved = Memo::new(move |_| {
        data.with(|data| data.metrika.counter_id.clone())
            .unwrap_or_default()
    });
    let draft = RwSignal::new(None::<String>);
    let leave = move |next: String| {
        if js_trim(&next) != saved.get_untracked() {
            store(MetrikaFields {
                counter_id: Some(next),
                ..values(data)
            });
        }
        draft.set(None);
    };
    view! {
        <input type="text" class=INPUT prop:value=move || draft.get().unwrap_or_else(|| saved.get())
            disabled=save.pending on:input=move |event| draft.set(Some(event_target_value(&event)))
            on:blur=move |event| on_leave(&event, leave) />
    }
    .into_any()
}

/// «Ручная сверка», the control view and what the crawl found on the home page.
#[component]
fn CounterCheck(project: Uuid, data: Memo<TrafficReadiness>) -> impl IntoView {
    let check = Memo::new(move |_| {
        data.with(|data| {
            data.metrika
                .counter_check
                .map_or("none", |check| check.as_str())
        })
    });
    view! {
        <p class="text-xs text-ink-muted">
            {tf("counter_check")}":"{" "}
            <strong class="text-ink">{move || tf(&format!("check.{}", check.get()))}</strong>
        </p>
        <ControlView project data />
    }
}

/// The automatic check of the home page HTML by the Webmaster crawl.
#[component]
pub fn MetrikaHtml(data: Memo<TrafficReadiness>) -> impl IntoView {
    let text = Memo::new(move |_| {
        data.with(|data| {
            let crawl = data.webmaster.pages.as_ref();
            let crawl = crawl.filter(|_| data.webmaster.pages_current)?;
            let counter = data.metrika.counter_id.as_deref().unwrap_or_default();
            let (key, value) = metrika_audit(counter, crawl.metrika_ids.as_deref());
            let args = [("id", value.as_str()), ("ids", value.as_str())];
            Some(ta(&format!("traffic.yandex.audit.{key}"), &args))
        })
    });
    move || {
        text.get().map(|text| view! {
            <p class="text-xs text-ink-muted">{t("traffic.yandex.audit.metrikaHtmlLabel")}" "{text}</p>
        })
    }
}

fn tv(key: &str) -> String {
    t(&format!("traffic.metrikaControlView.{key}"))
}

/// One marked visit of the site that Metrika must report.
#[component]
fn ControlView(project: Uuid, data: Memo<TrafficReadiness>) -> impl IntoView {
    const BUTTON: &str = "rounded-md border border-line px-2 py-1 text-ink";
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let counter = Memo::new(move |_| data.with(|data| data.metrika.counter_id.clone()));
    let key = move || {
        Some(ControlViewKey {
            scope: cache.project_key(Some(project))?,
            params: counter.get().unwrap_or_default(),
        })
    };
    let query = queries.metrika_control_view.observe(key);
    let act = Save::new(project);
    let queries = StoredValue::new_local(queries);
    let send = move |body: MetrikaControlInput| {
        let Some(key) = untrack(key) else {
            return;
        };
        let failed = key.clone();
        act.send(
            async move |api| {
                let answer = api.act_on_metrika_control_view(project, &body).await;
                if answer.is_err() {
                    queries.try_with_value(|queries| {
                        queries.metrika_control_view.invalidate_exact(&failed)
                    });
                }
                answer
            },
            move |queries, _, view| queries.control_view_changed(key, view),
            || {},
        );
    };
    let loading = Memo::new(move |_| query.fetching.get() || query.is_pending());
    let failure = Memo::new(move |_| query.error());
    let shown = Memo::new(move |_| query.data());
    let test = move || {
        let test = shown.get()?;
        let known = test.test_id.is_some();
        let done = matches!(
            test.status,
            MetrikaControlStatus::Confirmed | MetrikaControlStatus::Expired
        );
        let url = test.test_url.clone().filter(|url| !url.is_empty());
        let open = test.test_id.zip(url).filter(|_| !done);
        let confirmed = (test.status == MetrikaControlStatus::Confirmed).then(|| {
            let counter = test.counter_id.clone().unwrap_or_default();
            let date = test.hit_at.as_deref().unwrap_or_default().replacen('T', " ", 1);
            view! {
                <div class="flex flex-col gap-1 text-ink-muted">
                    <span class="break-all">{test.test_url.clone()}</span>
                    <span>{ta("traffic.metrikaControlView.evidence", &[("counter", &counter), ("date", &date)])}</span>
                </div>
            }
        });
        let link = open.clone().map(|(_, url)| view! {
            <a href=url target="_blank" rel="noopener noreferrer" class="self-start text-accent underline">{tv("open")}</a>
        });
        let check = open.map(|(test_id, _)| view! {
            <button type="button" class=BUTTON disabled=act.pending
                on:click=move |_| send(MetrikaControlInput::Check { test_id })>{tv("check")}</button>
        });
        let counter = test.counter_id.filter(|id| !id.is_empty());
        let start = counter.map(|_| view! {
            <button type="button" class=BUTTON disabled=act.pending
                on:click=move |_| send(MetrikaControlInput::Start)>{tv(if known { "restart" } else { "start" })}</button>
        });
        Some(view! {
            <div class="flex flex-col gap-2 text-xs">
                <p aria-live="polite">{tv(&format!("status.{}", test.status.as_str()))}</p>
                {link}
                {confirmed}
                <div class="flex flex-wrap gap-2">{check}{start}</div>
                {move || act.error.get().map(|error| view! {
                    <p class="text-status-problem">{error_message(&error)}</p>
                })}
            </div>
        })
    };
    let body = move || {
        if loading.get() {
            return view! { <p class="text-xs text-ink-muted">{tv("loading")}</p> }.into_any();
        }
        if let Some(error) = failure.get() {
            return view! { <p class="text-xs text-status-problem">{error_message(&error)}</p> }
                .into_any();
        }
        view! { {test} }.into_any()
    };
    view! { {body} }.into_any()
}

fn tg(key: &str) -> String {
    t(&format!("traffic.metrikaGoal.{key}"))
}

fn name_or_dash(name: &str) -> &str {
    if name.is_empty() { "—" } else { name }
}

/// «Главная цель для паспорта проекта»: a goal of the counter bound in the
/// passport and its «Работает» / «Не работает» check.
#[component]
pub fn PrimaryGoal(project: Uuid, data: Memo<TrafficReadiness>) -> impl IntoView {
    const BUTTON: &str = "rounded-lg border border-line px-3 py-1 text-xs font-medium hover:bg-canvas disabled:opacity-50";
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let goal: Memo<Option<MetrikaPrimaryGoal>> =
        Memo::new(move |_| data.with(|data| data.metrika.primary_goal.clone()));
    let picking = RwSignal::new(false);
    // The bound counter tells a goal of another one; without a goal the list is
    // read on «Выбрать».
    let wanted = Memo::new(move |_| picking.get() || goal.with(Option::is_some));
    let list = queries
        .metrika_goals
        .observe(move || cache.project_key(Some(project)).filter(|_| wanted.get()));
    let goals = Memo::new(move |_| list.data());
    let failure: Memo<Option<ApiError>> = Memo::new(move |_| list.failure());
    let not_connected =
        Memo::new(move |_| failure.with(|e| e.as_ref().and_then(ApiError::status) == Some(409)));
    let pending = Memo::new(move |_| list.is_pending());
    let other = Memo::new(move |_| {
        let bound = goals.with(|goals| goals.as_ref().map(|goals| goals.counter.clone()))?;
        let counter = goal.with(|goal| goal.as_ref().map(|goal| goal.counter.clone()))?;
        (counter != bound).then_some((counter, bound))
    });
    let own = Memo::new(move |_| goal.get().filter(|_| other.with(Option::is_none)));
    let save = Save::new(project);
    let store = move |goal_id: String, state: Option<MetrikaGoalState>, close: bool| {
        save.send(
            async move |api| {
                let body = MetrikaPrimaryGoalInput { goal_id, state };
                api.set_metrika_primary_goal(project, &body).await
            },
            |queries, key, saved| queries.metrika_saved(key, saved, MetrikaChange::PrimaryGoal),
            move || {
                if close {
                    picking.set(false);
                }
            },
        );
    };
    let passport = format!("/projects/{project}/passport");
    let current = move || {
        let Some(goal) = goal.get() else {
            return view! { <p class="text-sm text-ink-muted">{tg("none")}</p> }.into_any();
        };
        let (status, state) = match goal.state {
            Some(MetrikaGoalState::Works) => (ServiceStatus::Ready, "works"),
            Some(MetrikaGoalState::NotWorks) => (ServiceStatus::Problem, "not_works"),
            None => (ServiceStatus::NotStarted, "unchecked"),
        };
        let args = [("name", name_or_dash(&goal.name)), ("id", goal.id.as_str())];
        view! {
            <p class="flex flex-wrap items-center gap-2 text-sm">
                <strong>{ta("traffic.metrikaGoal.current", &args)}</strong>
                <Pill status label=tg(&format!("state.{state}")) />
            </p>
        }
        .into_any()
    };
    let picker = move || {
        if pending.get() {
            return view! { <p class="text-xs text-ink-muted">{tg("loading")}</p> }.into_any();
        }
        let Some(list) = goals.get() else {
            return ().into_any();
        };
        let counter = [("counter", list.counter.as_str())];
        if list.goals.is_empty() {
            return view! {
                <p class="text-xs text-ink-muted">{ta("traffic.metrikaGoal.empty", &counter)}</p>
            }
            .into_any();
        }
        let chosen = Memo::new(move |_| {
            own.with(|goal| goal.as_ref().map(|goal| goal.id.clone()))
                .unwrap_or_default()
        });
        let options = list.goals.iter().map(|goal| {
            let args = [("name", name_or_dash(&goal.name)), ("id", goal.id.as_str())];
            let (value, id) = (goal.id.clone(), goal.id.clone());
            view! {
                <option value=value prop:selected=move || chosen.with(|chosen| *chosen == id)>
                    {ta("traffic.metrikaGoal.option", &args)}
                </option>
            }
        });
        view! {
            <label class="flex flex-col gap-1 text-xs">
                <span class="text-ink-muted">{ta("traffic.metrikaGoal.select", &counter)}</span>
                <select class="w-full max-w-md rounded-lg border border-line bg-surface px-2 py-1 text-sm"
                    disabled=save.pending
                    on:change=move |event| {
                        let next = event_target_value(&event);
                        event_target::<web_sys::HtmlSelectElement>(&event).set_value(&chosen.get_untracked());
                        if !next.is_empty() {
                            store(next, None, true);
                        }
                    }>
                    <option value="" prop:selected=move || chosen.with(String::is_empty)>{tg("placeholder")}</option>
                    {options.collect_view()}
                </select>
            </label>
        }
        .into_any()
    };
    let chosen = Memo::new(move |_| goal.with(Option::is_some));
    let state = Memo::new(move |_| own.get().map(|goal| goal.state));
    let checkable = Memo::new(move |_| state.get().is_some());
    let verdict = move |of: MetrikaGoalState, label: &str| {
        let pressed = move || state.get() == Some(Some(of));
        view! {
            <button type="button" class=BUTTON aria-pressed=move || pressed().to_string()
                disabled=move || save.pending.get() || pressed()
                on:click=move |_| if let Some(goal) = own.get_untracked() {
                    store(goal.id, Some(of), false);
                }>{tg(label)}</button>
        }
    };
    let toggle = move || {
        tg(match (picking.get(), chosen.get()) {
            (true, _) => "hide",
            (false, true) => "change",
            (false, false) => "pick",
        })
    };
    let note = |key: &str| view! { <p class="text-xs text-ink-muted">{tg(key)}</p> };
    view! {
        <div class="flex flex-col gap-2 rounded-lg border border-line px-4 py-3">
            <h5 class="text-sm font-semibold">{tg("title")}</h5>
            {note("lead")}
            {current}
            {move || other.get().map(|(counter, bound)| {
                let text = ta("traffic.metrikaGoal.otherCounter", &[("counter", &counter), ("bound", &bound)]);
                view! { <Alert>{text}</Alert> }
            })}
            {move || not_connected.get().then(|| view! {
                <p class="flex flex-wrap items-center gap-2 text-xs text-ink-muted">
                    {tg("notConnected")}
                    <A href=passport.clone() attr:class="font-medium text-ink underline">{tg("openPassport")}</A>
                </p>
            })}
            {move || failure.get().filter(|_| !not_connected.get()).map(|error| view! {
                <Alert>{error_message(&error)}</Alert>
            })}
            {move || save.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            {move || (picking.get() && !not_connected.get()).then(|| view! {
                <div class="flex flex-col gap-1">{picker}</div>
            })}
            <div class="flex flex-wrap gap-2">
                <button type="button" class=BUTTON disabled=save.pending
                    on:click=move |_| picking.update(|picking| *picking = !*picking)>{toggle}</button>
                {move || checkable.get().then(|| view! {
                    {verdict(MetrikaGoalState::Works, "works")}
                    {verdict(MetrikaGoalState::NotWorks, "notWorks")}
                })}
                {move || chosen.get().then(|| view! {
                    <button type="button" class=BUTTON disabled=save.pending
                        on:click=move |_| store(String::new(), None, false)>{tg("clear")}</button>
                })}
            </div>
            {move || state.get().map(|state| note(if state == Some(MetrikaGoalState::Works) {
                "passportNote"
            } else {
                "checkHint"
            }))}
        </div>
    }
    .into_any()
}

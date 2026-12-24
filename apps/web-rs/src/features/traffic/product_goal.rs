//! Метрика «Существующая цель компании»: the product goal is picked from the
//! active goals of the counter bound in the passport. Port of `ProductGoal` in
//! `product-yandex.tsx` and of `product-metrika-goal-details.tsx`.

use guru_api_client::ApiError;
use guru_contracts::{MetrikaGoalList, MetrikaGoalOption, ProductYandexGoalInput};
use guru_ui::Alert;
use leptos::prelude::*;
use leptos_router::components::A;
use serde_json::Value;

use super::product_yandex::{Group, ty, tya};
use super::save::Save;
use crate::features::starting_point::company::error_message;
use crate::i18n::{exists, t};
use crate::queries::use_api_queries;

const LINK: &str = "font-medium text-ink underline underline-offset-2";
const MESSAGE: &str = "flex flex-wrap gap-x-2 text-status-work";

pub(super) fn name_or_dash(name: &str) -> &str {
    if name.is_empty() { "—" } else { name }
}

fn goals_url(counter: &str) -> String {
    let counter = String::from(js_sys::encode_uri_component(counter));
    format!("https://metrika.yandex.ru/goals?id={counter}")
}

#[component]
pub fn ProductGoal(group: Group, class_name: &'static str) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let project = group.project;
    let query = queries
        .metrika_goals
        .observe(move || cache.project_key(Some(project)));
    let queries = StoredValue::new_local(queries);
    let list = Memo::new(move |_| query.data());
    let failure: Memo<Option<ApiError>> = Memo::new(move |_| query.failure());
    let pending = Memo::new(move |_| query.is_pending());
    let loaded = Memo::new(move |_| list.with(Option::is_some) && failure.with(Option::is_none));
    let goals =
        Memo::new(move |_| list.with(|l| l.as_ref().map(|l| l.goals.clone()).unwrap_or_default()));
    let counter = Memo::new(move |_| {
        list.with(|l| l.as_ref().map(|l| l.counter.clone()).unwrap_or_default())
    });
    let goal = group.pick(|yandex| yandex.goal.clone());
    let selected = Memo::new(move |_| {
        list.with(|list| {
            goal.with(|goal| {
                let (list, goal): (&MetrikaGoalList, _) = (list.as_ref()?, goal.as_ref()?);
                let mut goals = list.goals.iter().filter(|_| goal.counter == list.counter);
                goals.find(|item| item.id == goal.id).cloned()
            })
        })
    });
    let chosen = Memo::new(move |_| {
        selected
            .with(|goal| goal.as_ref().map(|goal| goal.id.clone()))
            .unwrap_or_default()
    });
    let usable = Memo::new(move |_| loaded.get() && !goals.with(Vec::is_empty));
    let empty = Memo::new(move |_| loaded.get() && goals.with(Vec::is_empty));
    let configured = group.pick(|yandex| yandex.counter_id.trim().to_owned());
    // The details belong to the counter of the company's field.
    let details = Memo::new(move |_| {
        let same = configured.with(|id| id.is_empty() || counter.with(|counter| counter == id));
        selected.get().filter(|_| loaded.get() && same)
    });
    let save = Save::new(project);
    let store = move |goal_id: String| {
        let product = group.product;
        group.send(save, async move |api| {
            let body = ProductYandexGoalInput { goal_id };
            api.set_product_yandex_goal(project, product, &body).await
        });
    };
    let reload = move |_| {
        if let Some(key) = cache.project_key(Some(project)) {
            let query = queries.with_value(|queries| queries.metrika_goals.clone());
            leptos::task::spawn_local(async move { query.refetch(key).await });
        }
    };
    let option = move |goal: MetrikaGoalOption| {
        let args = [("name", name_or_dash(&goal.name)), ("id", goal.id.as_str())];
        let label = tya("goalOption", &args);
        let (value, id) = (goal.id.clone(), goal.id);
        view! {
            <option value=value prop:selected=move || chosen.with(|chosen| *chosen == id)>{label}</option>
        }
    };
    let gone = move || {
        let goal = goal.get()?;
        if !usable.get() || selected.with(Option::is_some) {
            return None;
        }
        let args = [
            ("name", name_or_dash(&goal.name)),
            ("id", goal.id.as_str()),
            ("counter", &*counter.get()),
        ];
        Some(view! { <p class="text-status-work">{tya("goal.gone", &args)}</p> })
    };
    let failed = move || {
        let error = failure.get()?;
        Some(if error.status() == Some(409) {
            view! {
                <p class=MESSAGE>
                    {ty("goal.notConnected")}
                    <A href=format!("/projects/{project}/passport") attr:class=LINK>{ty("goal.openPassport")}</A>
                </p>
            }
            .into_any()
        } else {
            let text = tya("goal.loadFailed", &[("error", &error_message(&error))]);
            view! {
                <p class=MESSAGE>
                    {text}<button type="button" class=LINK on:click=reload>{ty("goal.retry")}</button>
                </p>
            }
            .into_any()
        })
    };
    view! {
        <div class="flex flex-col gap-1 text-xs">
            <label class="flex flex-col gap-1">
                <span class="text-ink-muted">{ty("existingGoal")}</span>
                <select id="g2-product-yandex-goal" class=class_name
                    data-rsya-goal-ready=move || (!pending.get()).to_string()
                    disabled=move || !usable.get() || save.pending.get()
                    on:change=move |event| {
                        let next = event_target_value(&event);
                        // Controlled: the choice changes with the server's answer.
                        event_target::<web_sys::HtmlSelectElement>(&event).set_value(&chosen.get_untracked());
                        store(next);
                    }>
                    <option value="" prop:selected=move || chosen.with(String::is_empty)>{ty("chooseGoal")}</option>
                    <For each=move || goals.get() key=|goal| (goal.id.clone(), goal.name.clone()) children=option />
                </select>
            </label>
            {move || details.get().map(|goal| goal_details(&goal, &counter.get()))}
            {move || pending.get().then(|| view! { <p class="text-ink-muted">{ty("goal.loading")}</p> })}
            {failed}
            {move || empty.get().then(|| {
                let counter = counter.get();
                view! {
                    <p class=MESSAGE>
                        {tya("goal.empty", &[("counter", &counter)])}
                        <a href=goals_url(&counter) target="_blank" rel="noopener noreferrer" class=LINK>
                            {ty("goal.openMetrika")}
                        </a>
                        <button type="button" class=LINK on:click=reload>{ty("goal.reload")}</button>
                    </p>
                }
            })}
            {gone}
            {move || usable.get().then(|| view! { <p class="text-ink-muted">{ty("goal.note")}</p> })}
            {move || save.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
        </div>
    }
    .into_any()
}

fn td(key: &str) -> String {
    ty(&format!("goal.details.{key}"))
}

/// The text of `key`, else the name Metrika uses.
fn known(key: &str, raw: &str) -> String {
    let key = format!("traffic.productYandex.goal.details.{key}.{raw}");
    if exists(&key) {
        t(&key)
    } else {
        raw.to_owned()
    }
}

fn criterion(value: &Value, field: &str) -> AnyView {
    match value {
        Value::Bool(yes) => td(if *yes { "yes" } else { "no" }).into_any(),
        Value::Number(number) => number
            .as_i64()
            .map_or_else(
                || number.as_f64().unwrap_or_default().to_string(),
                |number| number.to_string(),
            )
            .into_any(),
        Value::String(text) if !text.is_empty() => {
            let coded = field == "operator" || field == "type";
            let operator = exists(&format!(
                "traffic.productYandex.goal.details.operators.{text}"
            ));
            match (coded, operator) {
                (false, _) => text.clone(),
                (true, true) => known("operators", text),
                (true, false) => known("types", text),
            }
            .into_any()
        }
        Value::Array(items) => {
            let rows = items
                .iter()
                .map(|item| view! { <li>{criterion(item, "")}</li> });
            let rows = rows.collect_view();
            if field == "steps" {
                view! { <ol class="list-decimal space-y-1 pl-5">{rows}</ol> }.into_any()
            } else {
                view! { <ul class="list-disc space-y-1 pl-5">{rows}</ul> }.into_any()
            }
        }
        Value::Object(entries) if !entries.is_empty() => {
            let rows = entries.iter().map(|(key, item)| {
                view! {
                    <div>
                        <dt class="font-medium">{known("fields", key)}</dt>
                        <dd class="break-all">{criterion(item, key)}</dd>
                    </div>
                }
            });
            view! { <dl class="space-y-1">{rows.collect_view()}</dl> }.into_any()
        }
        Value::Null | Value::String(_) | Value::Object(_) => td("notReturned").into_any(),
    }
}

/// Read-only details of a goal found on the active counter.
fn goal_details(goal: &MetrikaGoalOption, counter: &str) -> AnyView {
    let kind = if goal.kind.is_empty() {
        td("notReturned")
    } else {
        known("types", &goal.kind)
    };
    view! {
        <div class="flex flex-col gap-1 rounded-lg border border-line p-2 text-xs">
            <dl class="flex flex-col gap-1">
                <div><dt class="font-medium">{td("type")}</dt><dd>{kind}</dd></div>
                <div>
                    <dt class="font-medium">{td("condition")}</dt>
                    <dd>{criterion(&Value::Object(goal.criteria.clone()), "")}</dd>
                </div>
            </dl>
            <a href=goals_url(counter) target="_blank" rel="noopener noreferrer"
                class="self-start font-medium underline underline-offset-2">{ty("goal.openMetrika")}</a>
        </div>
    }
    .into_any()
}

//! What «Сравнение проектов» of the company and of the product share: list items
//! by their key and controls that show the saved value until the server has
//! answered.

use guru_contracts::Relevance;
use guru_ui::use_controlled_select;
use leptos::{html, prelude::*, wasm_bindgen::JsCast};

use crate::forms::blur::on_leave;
use crate::i18n::t;

const INPUT: &str = "h-10 w-full rounded-lg border border-line bg-surface px-3 text-sm text-ink";
const TEXTAREA: &str = "w-full resize-y rounded-lg border border-line bg-surface px-2 py-2 text-sm";

/// The text before, inside and after the only element of a translation.
pub fn marked(text: &str, tag: &str) -> (String, String) {
    let (before, rest) = text.split_once(&format!("<{tag}>")).unwrap_or((text, ""));
    let inside = rest
        .split_once(&format!("</{tag}>"))
        .unwrap_or((rest, ""))
        .0;
    (before.to_owned(), inside.to_owned())
}

/// An item of a list by its key. The last value stays while the item is removed.
pub fn item<T: Clone + PartialEq + Send + Sync + 'static>(
    find: impl Fn() -> Option<T> + Send + Sync + 'static,
) -> Memo<T> {
    Memo::new(move |previous: Option<&T>| {
        find()
            .or_else(|| previous.cloned())
            .expect("a listed item exists when it is mounted")
    })
}

#[component]
pub fn Labelled(label: String, children: Children) -> impl IntoView {
    view! { <label class="flex flex-col gap-1 text-xs text-ink-muted">{label}{children()}</label> }
}

/// The chosen value of a select that shows the saved one until the server has
/// answered.
pub fn chosen(event: &web_sys::Event, saved: &str) -> String {
    let chosen = event_target_value(event);
    event_target::<web_sys::HtmlSelectElement>(event).set_value(saved);
    chosen
}

/// «Релевантность» of a phrase. An empty value clears it.
#[component]
pub fn RelevanceSelect(
    #[prop(into)] phrase: Signal<String>,
    value: Signal<Option<Relevance>>,
    height: &'static str,
    save: Callback<String>,
) -> impl IntoView {
    let label = |key: &str| t(&format!("analytics.comparison.relevance.{key}"));
    let node = NodeRef::<html::Select>::new();
    let value = move || value.get().map_or("", Relevance::as_str).to_owned();
    use_controlled_select(node, Signal::derive(value).into());
    view! {
        <label class="flex items-center gap-2 text-xs text-ink-muted">
            {label("label")}
            <select node_ref=node class=format!("{height} rounded-lg border border-line bg-surface px-2 text-sm text-ink")
                aria-label=move || format!("{} {}", label("label"), phrase.get())
                on:change=move |event| save.run(chosen(&event, &untrack(value)))>
                <option value="">{label("none")}</option>
                <option value="high">{label("high")}</option>
                <option value="medium">{label("medium")}</option>
                <option value="low">{label("low")}</option>
            </select>
        </label>
    }
}

/// The browser has already moved the mark of a radio group; React moves it back.
pub fn restore_radios(
    group: &web_sys::Element,
    checked: impl Fn(usize, &web_sys::HtmlInputElement) -> bool,
) {
    let Ok(inputs) = group.query_selector_all("input") else {
        return;
    };
    for index in 0..inputs.length() {
        if let Some(input) = inputs
            .item(index)
            .and_then(|input| input.dyn_into::<web_sys::HtmlInputElement>().ok())
        {
            input.set_checked(checked(index as usize, &input));
        }
    }
}

/// A checkbox that shows the saved value until the server has answered.
#[component]
pub fn SavedCheckbox(checked: Memo<bool>, save: Callback<bool>) -> impl IntoView {
    let change = move |event| {
        let next = event_target_checked(&event);
        event_target::<web_sys::HtmlInputElement>(&event).set_checked(checked.get_untracked());
        save.run(next);
    };
    view! { <input type="checkbox" prop:checked=move || checked.get() on:change=change /> }
}

/// A text saved on blur when it changed. Only a new server value replaces what
/// was typed.
#[component]
pub fn SavedInput(
    value: Memo<String>,
    #[prop(into)] label: Signal<String>,
    #[prop(optional, into)] placeholder: Option<String>,
    #[prop(optional)] multiline: bool,
    #[prop(optional)] class: Option<&'static str>,
    #[prop(optional)] inputmode: Option<&'static str>,
    save: Callback<String>,
) -> impl IntoView {
    let class = class.unwrap_or(if multiline { TEXTAREA } else { INPUT });
    let draft = RwSignal::new(value.get_untracked());
    Effect::watch(
        move || value.get(),
        move |value, _, _| draft.set(value.clone()),
        false,
    );
    let input = move |event| draft.set(event_target_value(&event));
    let blur = move |event| {
        on_leave(&event, move |next| {
            if next != value.get_untracked() {
                save.run(next);
            }
        });
    };
    if multiline {
        view! {
            <textarea aria-label=move || label.get() placeholder=placeholder rows="2"
                class=class
                prop:value=move || draft.get() on:input=input on:blur=blur />
        }
        .into_any()
    } else {
        view! {
            <input aria-label=move || label.get() placeholder=placeholder inputmode=inputmode class=class
                prop:value=move || draft.get() on:input=input on:blur=blur />
        }
        .into_any()
    }
}

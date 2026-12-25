//! The controls of the paid tools: a field saved when the user leaves it and a
//! select that shows the saved value.

use guru_contracts::{BlockStatus, GateSlug, Uuid};
use guru_ui::use_controlled_select;
use leptos::{html, prelude::*};
use leptos_router::components::A;

use crate::features::starting_point::company::pill_classes;
use crate::features::traffic::ui::gate_path;
use crate::forms::blur::on_leave;
use crate::i18n::t;

pub const INPUT: &str = "w-full rounded-lg border border-line bg-surface px-2 py-1";
pub const LABEL: &str = "flex flex-col gap-1";
pub const MUTED: &str = "text-xs text-ink-muted";

/// The value and the text of an option.
pub type Choice = (String, String);

/// `starting-point/status-pill.tsx` with a label of its own.
#[component]
pub fn ToolPill(
    #[prop(into)] status: Signal<BlockStatus>,
    #[prop(optional, into)] label: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <span class=move || format!("shrink-0 rounded-full border px-2 py-0.5 text-xs font-medium {}", pill_classes(status.get()))>
            {move || label.get().unwrap_or_else(|| t(&format!("startingPoint.status.{}", status.get().as_str())))}
        </span>
    }
}

/// React's controlled `select`: it keeps the saved value until an answer brings
/// another one.
#[component]
pub fn Pick(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] options: Signal<Vec<Choice>>,
    #[prop(into)] on_pick: Callback<String>,
    #[prop(default = INPUT.into(), into)] class: Signal<String>,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional)] invalid: Option<Signal<bool>>,
    #[prop(default = false.into(), into)] disabled: Signal<bool>,
) -> impl IntoView {
    let node = NodeRef::<html::Select>::new();
    use_controlled_select(node, (move || value.get()).into());
    let pick = move |event| {
        let picked = event_target_value(&event);
        if let Some(select) = node.get_untracked() {
            select.set_value(&value.get_untracked());
        }
        on_pick.run(picked);
    };
    view! {
        <select node_ref=node class=move || class.get() aria-label=label
            disabled=move || disabled.get() aria-invalid=move || invalid.map(|invalid| invalid.get().to_string()) on:change=pick>
            {move || options.get().into_iter().map(|(value, text)| view! {
                <option value=value>{text}</option>
            }).collect_view()}
        </select>
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Leave {
    /// A `textarea` with its rows.
    Area(u32),
    /// An `input` without a type.
    Plain,
    /// An `input` with its type, smallest number and step.
    Typed(&'static str, Option<&'static str>, Option<&'static str>),
}

/// An uncontrolled field, saved when the user leaves it with another text. As
/// with React's `key`, another saved value starts a new field.
#[component]
pub fn LeaveField(
    kind: Leave,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] on_save: Callback<String>,
    #[prop(optional, into)] placeholder: MaybeProp<String>,
    #[prop(default = INPUT.into(), into)] class: Signal<String>,
    #[prop(optional, into)] label: MaybeProp<String>,
    #[prop(optional)] invalid: Option<Signal<bool>>,
    #[prop(default = false.into(), into)] disabled: Signal<bool>,
    #[prop(optional_no_strip)] max: Option<u32>,
) -> impl IntoView {
    let value = Memo::new(move |_| value.get());
    let field = move |saved: String| {
        let default = saved.clone();
        let leave = move |event| {
            let saved = saved.clone();
            on_leave(&event, move |typed| {
                if typed != saved {
                    on_save.run(typed);
                }
            });
        };
        let invalid = move || invalid.map(|invalid| invalid.get().to_string());
        let (class, label) = (move || class.get(), move || label.get());
        let placeholder = move || placeholder.get();
        if let Leave::Area(rows) = kind {
            return view! {
                <textarea rows=rows class=class aria-label=label placeholder=placeholder
                    prop:defaultValue=default on:blur=leave></textarea>
            }
            .into_any();
        }
        let (of, min, step) = match kind {
            Leave::Typed(of, min, step) => (Some(of), min, step),
            _ => (None, None, None),
        };
        view! {
            <input type=of min=min step=step class=class aria-label=label aria-invalid=invalid
                placeholder=placeholder maxlength=max disabled=move || disabled.get()
                prop:defaultValue=default on:blur=leave />
        }
        .into_any()
    };
    view! { <For each=move || [value.get()] key=String::clone children=field /> }
}

/// «Аудитория» of Gate 1, offered while the project has no segment.
#[component]
pub fn AudienceLink(project: Uuid) -> impl IntoView {
    let href = format!(
        "{}#gate1-target-audience",
        gate_path(project, GateSlug::Analytics)
    );
    view! {
        <A href=href attr:class="text-xs text-accent underline">
            {t("implementation.paidTools.search.segmentEmpty")}
        </A>
    }
}

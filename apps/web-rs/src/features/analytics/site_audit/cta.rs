//! CTAs of the strategic foundation offered by a CTA or button field. Port of
//! `CtaPicker` in `site-audit-parts.tsx`.

use guru_contracts::CtaChoice;
use leptos::{ev, html, prelude::*, wasm_bindgen::JsCast};

use super::state::{ts, use_audit};

/// On a product page: that product's offer CTAs instead of the company's.
#[derive(Clone, Copy)]
pub struct ProductCtas(pub Signal<Vec<CtaChoice>>);

/// «⌄» and the panel «Стратегическая основа · Компания».
#[component]
pub fn CtaPicker(
    open: RwSignal<bool>,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] on_pick: Callback<String>,
    #[prop(default = "rounded border border-line px-1.5 py-1 text-ink-muted hover:text-ink")]
    trigger_class: &'static str,
) -> impl IntoView {
    let audit = use_audit();
    let own = use_context::<ProductCtas>();
    let choices = Memo::new(move |_| match own {
        Some(ProductCtas(choices)) => choices.get(),
        None => audit.data.with(|data| data.cta_choices.clone()),
    });
    let node = NodeRef::<html::Span>::new();
    // The panel closes on a press outside its field and on Escape.
    let outside = window_event_listener(ev::pointerdown, move |event| {
        if !open.get_untracked() {
            return;
        }
        let field = node.get_untracked().and_then(|node| node.parent_element());
        let target = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::Node>().ok());
        if field.is_some_and(|field| !field.contains(target.as_ref())) {
            open.set(false);
        }
    });
    let escape = window_event_listener(ev::keydown, move |event| {
        if open.get_untracked() && event.key() == "Escape" {
            open.set(false);
        }
    });
    on_cleanup(move || {
        outside.remove();
        escape.remove();
    });
    let choice = move |choice: CtaChoice| {
        let text = choice.value.clone();
        let picked = StoredValue::new(choice.value);
        view! {
            <button type="button" disabled=move || value.get() == picked.get_value()
                class="flex flex-col items-start rounded px-2 py-1 text-left hover:bg-canvas disabled:opacity-50"
                on:click=move |event| {
                    event.prevent_default();
                    let picked = picked.get_value();
                    open.set(false);
                    on_pick.run(picked);
                }>
                <small class="text-xs text-ink-muted">{ts(&format!("ctaPicker.roles.{}", choice.role.as_str()))}</small>
                <span>{text}</span>
            </button>
        }
    };
    let panel = move || {
        open.get().then(|| view! {
            <dialog open aria-label=ts("ctaPicker.label")
                class="absolute top-full left-0 z-20 m-0 mt-1 flex w-72 flex-col gap-1 rounded-lg border border-line bg-surface p-2 text-sm shadow-lg">
                <strong class="text-xs">
                    {ts(if own.is_some() { "ctaPicker.productTitle" } else { "ctaPicker.title" })}
                </strong>
                {move || {
                    let choices = choices.get();
                    if choices.is_empty() {
                        view! { <p class="text-xs text-ink-muted">{ts("ctaPicker.empty")}</p> }.into_any()
                    } else {
                        choices.into_iter().map(choice).collect_view().into_any()
                    }
                }}
            </dialog>
        })
    };
    view! {
        <span node_ref=node class="contents">
            <button type="button" class=trigger_class aria-label=ts("ctaPicker.trigger") title=ts("ctaPicker.trigger")
                aria-haspopup="dialog" aria-expanded=move || if open.get() { "true" } else { "false" }
                on:click=move |event| {
                    event.prevent_default();
                    open.update(|open| *open = !*open);
                }>
                "⌄"
            </button>
            {panel}
        </span>
    }
}

//! A numbered step of a paid tool. Port of `paid-tools-step.tsx`.

use guru_ui::{DisclosureScope, disclosure_preference};
use leptos::prelude::*;

use crate::i18n::t;

/// «N Title · meta · развернуть ▸ / свернуть ▾»; a closed step has no content.
#[component]
pub fn Step(
    number: u32,
    #[prop(into)] title: String,
    #[prop(into)] meta: Signal<String>,
    #[prop(optional)] default_open: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let name = format!("paid-step:{number}");
    let saved = StoredValue::new_local(disclosure_preference::<bool>(Some(&name)));
    let open = Memo::new(move |_| {
        saved
            .with_value(|saved| saved.get())
            .unwrap_or(default_open)
    });
    let toggle = move |_| saved.with_value(|saved| saved.set(!open.get_untracked()));
    let children = StoredValue::new(children);
    let body = move || {
        open.get().then(|| {
            view! {
                <div class="flex flex-col gap-4 border-t border-line px-3 py-3">
                    {children.with_value(|children| children())}
                </div>
            }
        })
    };
    let hint = move || {
        let key = if open.get() { "collapse" } else { "expand" };
        t(&format!("implementation.paidTools.{key}"))
    };
    view! {
        <DisclosureScope name>
            <section class="rounded-lg border border-line">
                <button type="button" class="flex w-full items-center gap-3 px-3 py-2 text-left"
                    aria-expanded=move || open.get().to_string() on:click=toggle>
                    <span class="flex size-6 items-center justify-center rounded-full border border-line text-xs">
                        {number}
                    </span>
                    <span class="font-medium">{title}</span>
                    <span class="text-xs text-ink-muted">{move || meta.get()}</span>
                    <span class="ml-auto text-xs text-ink-muted">{hint}</span>
                </button>
                {body}
            </section>
        </DisclosureScope>
    }
}

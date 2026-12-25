//! The controlled text of an ad: its label with «N/max» and a save on blur.
//! Port of `Blur` in `search-groups.tsx`.

use leptos::prelude::*;

use super::tool_fields::INPUT;
use crate::forms::blur::on_leave;

/// Another saved value starts the field anew, as React's `key`.
#[component]
pub fn DraftField(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] label: Signal<String>,
    #[prop(optional, into)] placeholder: Option<String>,
    #[prop(optional_no_strip)] max: Option<u32>,
    #[prop(optional)] rows: Option<u32>,
    #[prop(into)] disabled: Signal<bool>,
    #[prop(into)] on_save: Callback<String>,
) -> impl IntoView {
    let value = Memo::new(move |_| value.get());
    let placeholder = StoredValue::new(placeholder);
    let field = move |saved: String| {
        let draft = RwSignal::new(saved.clone());
        let typed = move |event| draft.set(event_target_value(&event));
        let leave = move |event| {
            let saved = saved.clone();
            on_leave(&event, move |typed| {
                if typed != saved {
                    on_save.run(typed);
                }
            });
        };
        let hint = move || placeholder.get_value().unwrap_or_else(|| label.get());
        let control = match rows {
            Some(rows) => view! {
                <textarea rows=rows aria-label=move || label.get() placeholder=hint maxlength=max class=INPUT
                    disabled=move || disabled.get() prop:value=move || draft.get() on:input=typed on:blur=leave></textarea>
            }
            .into_any(),
            None => view! {
                <input aria-label=move || label.get() placeholder=hint maxlength=max class=INPUT
                    disabled=move || disabled.get() prop:value=move || draft.get() on:input=typed on:blur=leave />
            }
            .into_any(),
        };
        // JavaScript counts UTF-16 units.
        let length = move || draft.with(|draft| draft.encode_utf16().count());
        view! {
            <label class="flex flex-col gap-0.5">
                <span class="flex justify-between text-xs text-ink-muted">
                    <span>{move || label.get()}</span>
                    {max.map(|max| view! { <span>{length}"/"{max}</span> })}
                </span>
                {control}
            </label>
        }
    };
    view! { <For each=move || [value.get()] key=String::clone children=field /> }
}

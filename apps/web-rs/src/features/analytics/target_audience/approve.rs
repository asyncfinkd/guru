//! «Уточнить оффер» / «Уточнить <CTA>»: a new approved version of a wording.

use guru_ui::{Button, ButtonVariant};

use super::panel::focus_on_mount;
use super::*;
use crate::forms::serial_save::js_trim;

#[component]
pub(super) fn ApproveEditor(
    editor: Editor,
    segment: Uuid,
    wording: OfferWording,
    label: String,
    initial: Memo<String>,
    open: RwSignal<bool>,
) -> impl IntoView {
    let value = RwSignal::new(initial.get_untracked());
    let reason = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    let draft = NodeRef::<html::Textarea>::new();
    focus_on_mount(draft);
    let is_offer = wording == OfferWording::Unified;
    let approve = move |_| {
        let next = value.get_untracked();
        if js_trim(&next).is_empty() {
            if let Some(draft) = draft.get_untracked() {
                draft.set_custom_validity(&tu(if is_offer { "emptyOffer" } else { "emptyCta" }));
                draft.report_validity();
            }
            return;
        }
        if next == initial.get_untracked() {
            return open.set(false);
        }
        busy.set(true);
        error.set(String::new());
        editor.approve(
            segment,
            wording,
            next,
            reason.get_untracked(),
            move |result| match result {
                Ok(()) => {
                    open.try_set(false);
                }
                Err(failure) => {
                    busy.try_set(false);
                    error.try_set(error_message(&failure));
                }
            },
        );
    };
    let draft_label = if is_offer {
        tu("offerDraft")
    } else {
        tu_args("ctaDraft", &[("label", &label)])
    };
    view! {
        <div class="flex flex-col gap-2">
            <textarea node_ref=draft rows="3" class="w-full resize-y rounded-lg border border-line bg-surface px-2 py-1"
                aria-label=draft_label prop:defaultValue=value.get_untracked()
                on:input=move |event| {
                    event_target::<web_sys::HtmlTextAreaElement>(&event).set_custom_validity("");
                    value.set(event_target_value(&event));
                } />
            <input type="text" class="h-9 rounded-lg border border-line bg-surface px-2" aria-label=tu("reason")
                placeholder=tu("reasonPlaceholder") prop:value=move || reason.get()
                on:input=move |event| reason.set(event_target_value(&event)) />
            <div class="flex gap-2">
                <Button class_name="h-8 px-3 text-xs" attr:disabled=move || busy.get() on:click=approve>
                    {move || tu(if busy.get() { "saving" } else { "approve" })}
                </Button>
                <Button variant=ButtonVariant::Ghost class_name="h-8 px-3 text-xs" on:click=move |_| open.set(false)>
                    {tu("cancel")}
                </Button>
            </div>
            {move || Some(error.get()).filter(|error| !error.is_empty())
                .map(|error| view! { <p role="alert" class="text-xs text-danger">{error}</p> })}
        </div>
    }
}

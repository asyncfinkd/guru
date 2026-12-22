use leptos::{html, prelude::*};

/// The pill-shaped mutually exclusive choices used in the React product
/// picker and segmentation. Pass native tooltips as `attr:title`.
#[component]
pub fn ChoiceButton(
    #[prop(into)] pressed: Signal<bool>,
    #[prop(optional, into)] class_name: TextProp,
    children: Children,
) -> impl IntoView {
    view! {
        <button type="button" aria-pressed=move || if pressed.get() {"true"} else {"false"}
            class=move || format!("rounded-full border border-line px-3 py-1 text-xs text-ink-muted aria-pressed:border-brand aria-pressed:bg-brand-soft aria-pressed:text-brand {}", class_name.get())>
            {children()}
        </button>
    }
}

#[component]
pub fn ChoiceGroup(#[prop(into)] label: TextProp, children: Children) -> impl IntoView {
    view! { <div class="flex gap-2" role="group" aria-label=move || label.get().to_string()>{children()}</div> }
}

/// The native confirmations used by React for destructive row/list actions.
/// Browser cancellation and modality are preserved by the native prompt.
#[cfg(target_arch = "wasm32")]
pub fn confirm(message: &str) -> bool {
    web_sys::window()
        .and_then(|window| window.confirm_with_message(message).ok())
        .unwrap_or(false)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn confirm(_message: &str) -> bool {
    false
}

/// Native dialog, as used for keyword imports and site editors. Specific
/// feature dialogs supply the same class and accessible label as their React
/// counterpart; modal browser focus trapping and inertness remain native.
#[component]
pub fn Dialog(
    #[prop(default = true)] modal: bool,
    #[prop(default = true)] allow_native_cancel: bool,
    #[prop(optional)] on_cancel: Option<Callback<()>>,
    #[prop(optional, into)] class_name: TextProp,
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<html::Dialog>::new();
    manage_dialog(node, modal);
    view! {
        <dialog
            node_ref=node
            open=!modal
            class=move || class_name.get().to_string()
            on:cancel=move |event: leptos::ev::Event| {
                if !allow_native_cancel { event.prevent_default(); }
                if let Some(callback) = on_cancel { callback.run(()); }
            }
            on:keydown=move |event: leptos::ev::KeyboardEvent| {
                if !modal && event.key() == "Escape" {
                    if let Some(callback) = on_cancel { callback.run(()); }
                }
            }
        >{children()}</dialog>
    }
}

#[cfg(target_arch = "wasm32")]
fn manage_dialog(node: NodeRef<html::Dialog>, modal: bool) {
    use wasm_bindgen::JsCast;
    if !modal {
        return;
    }
    let focus = StoredValue::new_local(None::<web_sys::HtmlElement>);
    node.on_load(move |dialog| {
        focus.set_value(
            web_sys::window()
                .and_then(|window| window.document())
                .and_then(|doc| doc.active_element())
                .and_then(|element| element.dyn_into().ok()),
        );
        if !dialog.open() {
            let _ = dialog.show_modal();
        }
    });
    on_cleanup(move || {
        if let Some(dialog) = node.get_untracked() {
            if dialog.open() {
                dialog.close();
            }
        }
        if let Some(element) = focus.get_value() {
            let _ = element.focus();
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn manage_dialog(_node: NodeRef<html::Dialog>, _modal: bool) {}

/// Scrollable compact data table used by the Gate 4 analytic blocks. Its
/// semantic header, body and cells remain composable by feature callers.
#[component]
pub fn DataTable(
    #[prop(optional, into)] class_name: TextProp,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="overflow-x-auto">
            <table class=move || format!("w-full text-left text-xs {}", class_name.get())>{children()}</table>
        </div>
    }
}

#[component]
pub fn TableHead(children: Children) -> impl IntoView {
    view! { <thead><tr class="border-b border-line text-ink-muted uppercase">{children()}</tr></thead> }
}

#[component]
pub fn HeaderCell(children: Children) -> impl IntoView {
    view! { <th scope="col" class="px-2 py-1.5 font-medium">{children()}</th> }
}

#[component]
pub fn TableRow(children: Children) -> impl IntoView {
    view! { <tr class="border-b border-line last:border-0">{children()}</tr> }
}

#[component]
pub fn TableCell(
    #[prop(optional, into)] class_name: TextProp,
    children: Children,
) -> impl IntoView {
    view! { <td class=move || format!("px-2 py-1.5 {}", class_name.get())>{children()}</td> }
}

#[component]
pub fn EmptyTableRow(columns: usize, children: Children) -> impl IntoView {
    view! { <tr><td colspan=columns class="px-2 py-1.5 text-ink-muted">{children()}</td></tr> }
}

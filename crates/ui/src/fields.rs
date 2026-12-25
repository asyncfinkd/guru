use leptos::{attribute_interceptor::AttributeInterceptor, html, prelude::*};
use std::sync::atomic::{AtomicUsize, Ordering};

const FIELD: &str = "rounded-lg border border-line bg-surface px-3 text-sm text-ink placeholder:text-ink-faint focus:border-brand focus:outline-none aria-[invalid]:border-status-problem";
const AUTO_GROW: &str = "min-h-10 resize-none overflow-hidden py-[9px] leading-5";
static NEXT_FIELD_ID: AtomicUsize = AtomicUsize::new(1);

fn field_id(id: Option<String>) -> String {
    id.unwrap_or_else(|| {
        format!(
            "guru-field-{}",
            NEXT_FIELD_ID.fetch_add(1, Ordering::Relaxed)
        )
    })
}

fn described_by(id: &str, error: &TextProp, hint: &TextProp) -> Option<String> {
    if !error.get().is_empty() {
        Some(format!("{id}-error"))
    } else if !hint.get().is_empty() {
        Some(format!("{id}-hint"))
    } else {
        None
    }
}

fn invalid(error: &TextProp) -> Option<&'static str> {
    (!error.get().is_empty()).then_some("true")
}

fn fixed_input(input_type: &str, input_mode: Option<&str>) -> bool {
    matches!(
        input_type,
        "email" | "password" | "date" | "number" | "url" | "tel" | "search"
    ) || matches!(input_mode, Some("decimal" | "numeric"))
}

/// Shared layout for labelled fields, including error/hint precedence and
/// optional hint placement before the label (as in the React text area).
#[component]
pub fn FieldShell(
    #[prop(into)] id: String,
    #[prop(into)] label: TextProp,
    #[prop(optional, into)] error: TextProp,
    #[prop(optional, into)] hint: TextProp,
    #[prop(optional, into)] class_name: TextProp,
    #[prop(optional)] hint_above: bool,
    children: Children,
) -> impl IntoView {
    let hint_before = hint.clone();
    let hint_id_before = format!("{id}-hint");
    let hint_id = hint_id_before.clone();
    let error_id = format!("{id}-error");
    view! {
        <div class=move || format!("flex flex-col gap-1.5 {}", class_name.get())>
            {move || (hint_above && !hint_before.get().is_empty()).then(|| view! {
                <p id=hint_id_before.clone() class="text-xs text-ink-muted">{hint_before.get().to_string()}</p>
            })}
            <label for=id class="text-sm font-medium text-ink">{move || label.get().to_string()}</label>
            {children()}
            {move || {
                let error_text = error.get();
                let hint_text = hint.get();
                if !error_text.is_empty() {
                    view! { <p id=error_id.clone() class="text-sm text-status-problem">{error_text.to_string()}</p> }.into_any()
                } else if !hint_above && !hint_text.is_empty() {
                    view! { <p id=hint_id.clone() class="text-xs text-ink-muted">{hint_text.to_string()}</p> }.into_any()
                } else {
                    ().into_any()
                }
            }}
        </div>
    }
}

/// Short structured values are native inputs. Other text wraps and auto-grows
/// in a textarea while preserving normal one-line input and form semantics.
/// Pass native input attributes (required, autocomplete, placeholder, etc.) as
/// `attr:` attributes. They are forwarded to the control, not the field shell.
#[component]
pub fn TextField(
    #[prop(into)] label: TextProp,
    #[prop(optional, into)] hint: TextProp,
    #[prop(optional, into)] error: TextProp,
    #[prop(optional, into)] class_name: TextProp,
    #[prop(optional, into)] id: Option<String>,
    #[prop(default = "text".to_owned(), into)] input_type: String,
    #[prop(optional, into)] input_mode: Option<String>,
    #[prop(optional, into)] value: TextProp,
    #[prop(optional)] on_change: Option<Callback<String>>,
) -> impl IntoView {
    let id = field_id(id);
    let fixed = fixed_input(&input_type, input_mode.as_deref());
    let input_id = id.clone();
    view! {
        <AttributeInterceptor let:attrs>
            <FieldShell clone:input_id clone:hint clone:error clone:value clone:input_type clone:input_mode id=id.clone() label=label.clone() hint=hint.clone() error=error.clone() class_name=class_name.clone()>
                {if fixed {
                    let id = input_id.clone();
                    let hint = hint.clone();
                    let error = error.clone();
                    let invalid_error = error.clone();
                    let value = value.clone();
                    let described_id = id.clone();
                    let node = NodeRef::<html::Input>::new();
                    use_native_value(node, value.clone());
                    view! {
                        <input
                            node_ref=node
                            id=id
                            type=input_type.clone()
                            inputmode=input_mode.clone()
                            aria-invalid=move || invalid(&invalid_error)
                            aria-describedby=move || described_by(&described_id, &error, &hint)
                            class=format!("{FIELD} h-10")
                            prop:value=untrack(|| value.get().to_string())
                            on:input=move |event| {
                                if let Some(callback) = on_change { callback.run(event_target_value(&event)); }
                            }
                            {..attrs}
                        />
                    }.into_any()
                } else {
                    let id = input_id.clone();
                    let hint = hint.clone();
                    let error = error.clone();
                    let invalid_error = error.clone();
                    let value = value.clone();
                    let described_id = id.clone();
                    let node = NodeRef::<html::Textarea>::new();
                    use_auto_grow(node, value.clone());
                    view! {
                        <textarea
                            id=id
                            node_ref=node
                            inputmode=input_mode.clone()
                            aria-invalid=move || invalid(&invalid_error)
                            aria-describedby=move || described_by(&described_id, &error, &hint)
                            class=format!("{FIELD} {AUTO_GROW}")
                            rows=1
                            prop:value=move || value.get().to_string()
                            on:input=move |event| {
                                let raw = event_target_value(&event);
                                let clean = single_line(&raw);
                                if let Some(el) = node.get_untracked() {
                                    if clean != raw { el.set_value(&clean); }
                                    fit_textarea(&el);
                                }
                                if let Some(callback) = on_change { callback.run(clean); }
                            }
                            on:keydown=move |event: leptos::ev::KeyboardEvent| {
                                if event.key() == "Enter" && !event.is_composing() {
                                    event.prevent_default();
                                    if let Some(form) = node.get_untracked().and_then(|el| el.form()) {
                                        let _ = form.request_submit();
                                    }
                                }
                            }
                            {..attrs}
                        />
                    }.into_any()
                }}
            </FieldShell>
        </AttributeInterceptor>
    }
}

/// Write the value only when the input's own differs, as React does. A number
/// or date input reports "" while its text is incomplete («1.»); writing ""
/// back would erase what is being typed.
fn use_native_value(node: NodeRef<html::Input>, value: TextProp) {
    Effect::new(move |_| {
        let value = value.get();
        if let Some(input) = node.get()
            && input.value() != *value
        {
            input.set_value(&value);
        }
    });
}

/// A growing multi-line textarea. The value may be reactive. Native attributes
/// are forwarded to the textarea, which starts at one row like the reference.
#[component]
pub fn TextAreaField(
    #[prop(into)] label: TextProp,
    #[prop(optional, into)] hint: TextProp,
    #[prop(optional, into)] error: TextProp,
    #[prop(optional, into)] class_name: TextProp,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional)] hint_above: bool,
    #[prop(optional, into)] value: TextProp,
    #[prop(optional)] on_change: Option<Callback<String>>,
) -> impl IntoView {
    let id = field_id(id);
    let input_id = id.clone();
    view! {
        <AttributeInterceptor let:attrs>
            <FieldShell clone:input_id clone:hint clone:error clone:value id=id.clone() label=label.clone() hint=hint.clone() error=error.clone() class_name=class_name.clone() hint_above=hint_above>
                {{
                    let id = input_id.clone();
                    let hint = hint.clone();
                    let error = error.clone();
                    let invalid_error = error.clone();
                    let described_id = id.clone();
                    let value = value.clone();
                    let node = NodeRef::<html::Textarea>::new();
                    use_auto_grow(node, value.clone());
                    view! {
                        <textarea
                            node_ref=node
                            id=id
                            aria-invalid=move || invalid(&invalid_error)
                            aria-describedby=move || described_by(&described_id, &error, &hint)
                            class=format!("{FIELD} {AUTO_GROW}")
                            rows=1
                            prop:value=move || value.get().to_string()
                            on:input=move |event| {
                                if let Some(el) = node.get_untracked() { fit_textarea(&el); }
                                if let Some(callback) = on_change { callback.run(event_target_value(&event)); }
                            }
                            {..attrs}
                        />
                    }
                }}
            </FieldShell>
        </AttributeInterceptor>
    }
}

#[component]
pub fn SelectField(
    #[prop(into)] label: TextProp,
    #[prop(optional, into)] hint: TextProp,
    #[prop(optional, into)] error: TextProp,
    #[prop(optional, into)] class_name: TextProp,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] value: TextProp,
    #[prop(optional)] on_change: Option<Callback<String>>,
    children: ChildrenFn,
) -> impl IntoView {
    let id = field_id(id);
    let input_id = id.clone();
    view! {
        <AttributeInterceptor let:attrs>
            <FieldShell clone:input_id clone:hint clone:error clone:value clone:children id=id.clone() label=label.clone() hint=hint.clone() error=error.clone() class_name=class_name.clone()>
                {{
                    let id = input_id.clone();
                    let hint = hint.clone();
                    let error = error.clone();
                    let invalid_error = error.clone();
                    let described_id = id.clone();
                    let value = value.clone();
                    let options = children.clone();
                    let node = NodeRef::<html::Select>::new();
                    use_controlled_select(node, value.clone());
                    view! {
                        <select
                            node_ref=node
                            id=id
                            aria-invalid=move || invalid(&invalid_error)
                            aria-describedby=move || described_by(&described_id, &error, &hint)
                            class=format!("{FIELD} h-10")
                            prop:value=move || value.get().to_string()
                            on:change=move |event| {
                                if let Some(callback) = on_change { callback.run(event_target_value(&event)); }
                            }
                            {..attrs}
                        >
                            {options()}
                        </select>
                    }
                }}
            </FieldShell>
        </AttributeInterceptor>
    }
}

/// Native checkbox used by the projects list and other matching controls. Wrap
/// it in a label as the React callers do, forwarding accessible names as needed.
#[component]
pub fn Checkbox(
    #[prop(optional, into)] class_name: TextProp,
    #[prop(default = false.into(), into)] checked: Signal<bool>,
    #[prop(optional)] on_change: Option<Callback<bool>>,
) -> impl IntoView {
    view! {
        <input
            type="checkbox"
            class=move || format!("accent-brand {}", class_name.get())
            prop:checked=move || checked.get()
            on:change=move |event| {
                if let Some(callback) = on_change { callback.run(event_target_checked(&event)); }
            }
        />
    }
}

fn single_line(text: &str) -> String {
    text.replace("\r\n", " ").replace(['\r', '\n'], " ")
}

#[cfg(target_arch = "wasm32")]
pub fn fit_textarea(element: &web_sys::HtmlTextAreaElement) {
    let style = web_sys::HtmlElement::style(element);
    let _ = style.set_property("height", "auto");
    let borders = element.offset_height() - element.client_height();
    let _ = style.set_property(
        "height",
        &format!("{}px", element.scroll_height() + borders),
    );
}

#[cfg(not(target_arch = "wasm32"))]
pub fn fit_textarea(_element: &leptos::web_sys::HtmlTextAreaElement) {}

/// `useAutoGrow`: fits a textarea to its content, value and width. Also for
/// textareas without a field shell.
#[cfg(target_arch = "wasm32")]
pub fn use_auto_grow(node: NodeRef<html::Textarea>, value: TextProp) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    use web_sys::ResizeObserver;

    struct ObserveWidth {
        observer: ResizeObserver,
        _callback: Closure<dyn FnMut(js_sys::Array, ResizeObserver)>,
    }
    impl Drop for ObserveWidth {
        fn drop(&mut self) {
            self.observer.disconnect();
        }
    }

    Effect::new(move |_| {
        let _ = value.get();
        if let Some(el) = node.get() {
            // Leptos schedules reactive property updates after the field is mounted.
            // Measure on the next frame, when the new value and layout are committed.
            request_animation_frame(move || {
                if el.is_connected() {
                    fit_textarea(&el);
                }
            });
        }
    });
    let observation = StoredValue::new_local(None::<ObserveWidth>);
    Effect::new(move |_| {
        observation.set_value(None);
        if let Some(el) = node.get() {
            let element = el.clone();
            let mut width = None;
            let callback = Closure::wrap(Box::new(move |_: js_sys::Array, _: ResizeObserver| {
                let next_width = element.client_width();
                if Some(next_width) != width {
                    width = Some(next_width);
                    fit_textarea(&element);
                }
            })
                as Box<dyn FnMut(js_sys::Array, ResizeObserver)>);
            if let Ok(observer) = ResizeObserver::new(callback.as_ref().unchecked_ref()) {
                observer.observe(&el);
                observation.set_value(Some(ObserveWidth {
                    observer,
                    _callback: callback,
                }));
            }
        }
    });
    on_cleanup(move || observation.set_value(None));
}

/// React's controlled `<select value>` re-applies the value after every render:
/// when no option matches (for example a filtered-out choice), the first option
/// is shown. Leptos patches option lists in place, so re-sync after each change.
#[cfg(target_arch = "wasm32")]
pub fn use_controlled_select(node: NodeRef<html::Select>, value: TextProp) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    use web_sys::{MutationObserver, MutationObserverInit};

    fn sync(select: &web_sys::HtmlSelectElement, value: &str) {
        select.set_value(value);
        if select.selected_index() < 0 && select.length() > 0 {
            select.set_selected_index(0);
        }
    }
    struct Observe {
        observer: MutationObserver,
        _callback: Closure<dyn FnMut(js_sys::Array, MutationObserver)>,
    }
    impl Drop for Observe {
        fn drop(&mut self) {
            self.observer.disconnect();
        }
    }
    let current = StoredValue::new_local(String::new());
    Effect::new(move |_| {
        let next = value.get().to_string();
        current.set_value(next.clone());
        if let Some(select) = node.get() {
            sync(&select, &next);
        }
    });
    let observation = StoredValue::new_local(None::<Observe>);
    Effect::new(move |_| {
        observation.set_value(None);
        if let Some(select) = node.get() {
            sync(&select, &current.get_value());
            let element = select.clone();
            let callback = Closure::wrap(Box::new(move |_: js_sys::Array, _: MutationObserver| {
                current.with_value(|value| sync(&element, value));
            })
                as Box<dyn FnMut(js_sys::Array, MutationObserver)>);
            if let Ok(observer) = MutationObserver::new(callback.as_ref().unchecked_ref()) {
                let options = MutationObserverInit::new();
                options.set_child_list(true);
                options.set_subtree(true);
                options.set_attributes(true);
                options.set_character_data(true);
                if observer.observe_with_options(&select, &options).is_ok() {
                    observation.set_value(Some(Observe {
                        observer,
                        _callback: callback,
                    }));
                }
            }
        }
    });
    on_cleanup(move || observation.set_value(None));
}

#[cfg(not(target_arch = "wasm32"))]
pub fn use_controlled_select(_node: NodeRef<html::Select>, _value: TextProp) {}

#[cfg(not(target_arch = "wasm32"))]
pub fn use_auto_grow(_node: NodeRef<html::Textarea>, _value: TextProp) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structured_values_remain_native_inputs_and_plain_text_wraps() {
        for kind in [
            "email", "password", "date", "number", "url", "tel", "search",
        ] {
            assert!(fixed_input(kind, None));
        }
        assert!(fixed_input("text", Some("decimal")));
        assert!(fixed_input("text", Some("numeric")));
        assert!(!fixed_input("text", None));
    }

    #[test]
    fn input_line_breaks_normalize_and_field_associations_follow_error_precedence() {
        assert_eq!(single_line("one\r\ntwo\nthree\rfour"), "one two three four");
        let missing: TextProp = "".into();
        let hint: TextProp = "Hint".into();
        let error: TextProp = "Error".into();
        assert_eq!(
            described_by("test", &error, &hint).as_deref(),
            Some("test-error")
        );
        assert_eq!(
            described_by("test", &missing, &hint).as_deref(),
            Some("test-hint")
        );
        assert_eq!(described_by("test", &missing, &missing), None);
        assert_eq!(invalid(&error), Some("true"));
        assert_eq!(invalid(&missing), None);
        assert_ne!(field_id(None), field_id(None));
    }
}

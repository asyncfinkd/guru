//! The blur a user causes. A focused field that is removed also gets `blur`:
//! React ignores it, a Leptos handler would save half-typed text.

use leptos::{ev::FocusEvent, prelude::*, wasm_bindgen::JsCast};

/// Runs `leave` with the text of the field unless the blur comes from its
/// removal, which is only known once the current script has finished.
pub fn on_leave(event: &FocusEvent, leave: impl FnOnce(String) + 'static) {
    let Some(field) = event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
    else {
        return;
    };
    let (value, owner) = (event_target_value(event), Owner::current());
    leptos::task::spawn_local(async move {
        if !field.is_connected() {
            return;
        }
        match owner {
            Some(owner) => owner.with(|| leave(value)),
            None => leave(value),
        }
    });
}

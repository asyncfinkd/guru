//! The blur a user causes. A focused field that is removed or moved also gets
//! `blur`. Ignore these events so removing a field does not save half-typed text.

use std::cell::Cell;

use leptos::{ev::FocusEvent, prelude::*, wasm_bindgen::JsCast};

thread_local! {
    static MOVING: Cell<bool> = const { Cell::new(false) };
}

/// Moves elements in the document. A field with the focus is not left by that.
pub fn moving(place: impl FnOnce()) {
    MOVING.set(true);
    place();
    MOVING.set(false);
}

/// Runs `leave` with the text of the field unless the blur comes from a move or
/// from its removal, which is only known once the current script has finished.
pub fn on_leave(event: &FocusEvent, leave: impl FnOnce(String) + 'static) {
    if MOVING.get() {
        return;
    }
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

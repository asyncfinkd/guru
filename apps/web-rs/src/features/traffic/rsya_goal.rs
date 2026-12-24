//! The link from РСЯ to the goal step of the product. Port of `rsya-goal-step.ts`.

use std::{cell::Cell, rc::Rc};

use leptos::leptos_dom::helpers::request_animation_frame;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{
    HtmlElement, MutationObserver, MutationObserverInit, ResizeObserver, ScrollBehavior,
    ScrollIntoViewOptions, ScrollLogicalPosition,
};

pub const HASH: &str = "g2-rsya-product-goal";

const GOAL_STEP: &str = "#g2-product-yandex-metrika-goal";
const READY_GOAL: &str = "#g2-product-yandex-goal[data-rsya-goal-ready='true']";
/// The user has taken over.
const INPUT: [&str; 4] = ["pointerdown", "wheel", "touchstart", "keydown"];

struct Reveal {
    page: HtmlElement,
    stopped: Cell<bool>,
    scheduled: Cell<bool>,
    positioned: Cell<bool>,
}

fn schedule(state: &Rc<Reveal>) {
    if state.stopped.get() || state.scheduled.replace(true) {
        return;
    }
    let state = state.clone();
    request_animation_frame(move || {
        state.scheduled.set(false);
        if !state.stopped.get() {
            position(&state);
        }
    });
}

fn position(state: &Reveal) -> Option<()> {
    let step = state.page.query_selector(GOAL_STEP).ok()??;
    let picker = step.query_selector(READY_GOAL).ok()??;
    let height = window().inner_height().ok()?.as_f64()?;
    if !state.positioned.get()
        || step.get_bounding_client_rect().top() < 0.0
        || picker.get_bounding_client_rect().bottom() > height
    {
        let options = ScrollIntoViewOptions::new();
        options.set_block(ScrollLogicalPosition::Start);
        options.set_behavior(ScrollBehavior::Instant);
        step.scroll_into_view_with_scroll_into_view_options(&options);
        state.positioned.set(true);
    }
    Some(())
}

/// Follows the link once the goal picker is ready and corrects later layout
/// shifts, until the user takes over or the calling effect is cleaned up.
pub fn reveal_rsya_goal_step(page: HtmlElement) {
    let state = Rc::new(Reveal {
        page: page.clone(),
        stopped: Cell::new(false),
        scheduled: Cell::new(false),
        positioned: Cell::new(false),
    });
    let changed = {
        let state = state.clone();
        Closure::<dyn FnMut()>::new(move || schedule(&state))
    };
    let mutations = MutationObserver::new(changed.as_ref().unchecked_ref()).ok();
    if let Some(mutations) = &mutations {
        let options = MutationObserverInit::new();
        options.set_subtree(true);
        options.set_child_list(true);
        options.set_attributes(true);
        options.set_attribute_filter(&js_sys::Array::of1(&"data-rsya-goal-ready".into()));
        let _ = mutations.observe_with_options(&page, &options);
    }
    let resize = ResizeObserver::new(changed.as_ref().unchecked_ref()).ok();
    if let Some(resize) = &resize {
        resize.observe(&page);
    }
    let input = {
        let state = state.clone();
        Closure::<dyn FnMut()>::new(move || state.stopped.set(true))
    };
    for event in INPUT {
        let listener = input.as_ref().unchecked_ref();
        let _ = window().add_event_listener_with_callback_and_bool(event, listener, true);
    }
    schedule(&state);
    let watch = StoredValue::new_local(Some((state, changed, mutations, resize, input)));
    on_cleanup(move || {
        let Some((state, _changed, mutations, resize, input)) =
            watch.try_update_value(Option::take).flatten()
        else {
            return;
        };
        state.stopped.set(true);
        for event in INPUT {
            let listener = input.as_ref().unchecked_ref();
            let _ = window().remove_event_listener_with_callback_and_bool(event, listener, true);
        }
        if let Some(mutations) = mutations {
            mutations.disconnect();
        }
        if let Some(resize) = resize {
            resize.disconnect();
        }
    });
}

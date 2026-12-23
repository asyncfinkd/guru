//! «→ Gate 0 · …» links (React `starting-point/company-foundation-model.ts`).

use std::{cell::RefCell, rc::Rc, time::Duration};

use js_sys::Date;
use leptos::leptos_dom::helpers::{request_animation_frame, set_timeout};
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use wasm_bindgen::JsCast;

use guru_contracts::Uuid;

type Fallback = Rc<dyn Fn(&'static str)>;

thread_local! {
    static FALLBACK: RefCell<Option<Fallback>> = const { RefCell::new(None) };
}

/// DOM id of a Gate 0 block, for «→ Gate 0 · …» links.
pub fn block_anchor(key: &str) -> String {
    format!("gate0-block-{key}")
}

/// Open a Gate 0 block (a section, or a disclosure it opens) and bring it into
/// view; on another gate, through the fallback that its page has set.
pub fn jump(key: &'static str) {
    let Some(element) = document().get_element_by_id(&block_anchor(key)) else {
        let fallback = FALLBACK.with_borrow(Clone::clone);
        if let Some(fallback) = fallback {
            fallback(key);
        }
        return;
    };
    if let Some(details) = element.dyn_ref::<web_sys::HtmlDetailsElement>() {
        details.set_open(true);
    }
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_behavior(web_sys::ScrollBehavior::Smooth);
    options.set_block(web_sys::ScrollLogicalPosition::Start);
    element.scroll_into_view_with_scroll_into_view_options(&options);
}

/// While the calling page is mounted, `jump` opens blocks that are not on it on
/// the Gate 0 page.
pub fn use_gate0_jump_fallback(project: Uuid) {
    let navigate = use_navigate();
    let fallback: Fallback = Rc::new(move |key| {
        navigate(
            &format!("/projects/{project}/gates/starting-point"),
            Default::default(),
        );
        wait_for_block(key, Date::now() + 5000.0);
    });
    FALLBACK.set(Some(fallback.clone()));
    let fallback = StoredValue::new_local(fallback);
    on_cleanup(move || {
        fallback.with_value(|mine| {
            FALLBACK.with_borrow_mut(|current| {
                if current.as_ref().is_some_and(|set| Rc::ptr_eq(set, mine)) {
                    *current = None;
                }
            });
        });
    });
}

/// Wait for the page to settle (router scroll reset, blocks above loading)
/// before scrolling.
fn wait_for_block(key: &'static str, until: f64) {
    if document().get_element_by_id(&block_anchor(key)).is_some() {
        set_timeout(move || jump(key), Duration::from_millis(400));
    } else if Date::now() < until {
        request_animation_frame(move || wait_for_block(key, until));
    }
}

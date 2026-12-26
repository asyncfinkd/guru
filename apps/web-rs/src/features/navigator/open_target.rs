//! Deep links to a block of any gate page.

use std::{cell::Cell, rc::Rc, time::Duration};

use guru_api_client::ApiError;
use guru_contracts::{ProductSelection, Uuid};
use js_sys::Date;
use leptos::leptos_dom::helpers::{request_animation_frame, set_timeout};
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlDetailsElement, HtmlElement};

pub use super::targets::{NavTarget, TargetPage, id_selector};
use crate::{
    forms::product_selection::{SelectionSaveError, use_selection_mutations},
    queries::use_api_queries,
};

/// Opens a target: the shared «категория → позиция» selection (for a product
/// block), the gate route, then the block itself. Saves nothing else.
pub fn use_open_target(project: Uuid) -> Callback<NavTarget> {
    use_open_target_with_selection_error(project, None)
}

/// A caller displaying a save error keeps its page open when the save fails.
pub(crate) fn use_open_target_with_selection_error(
    project: Uuid,
    on_error: Option<Callback<Option<ApiError>>>,
) -> Callback<NavTarget> {
    let navigate = use_navigate();
    let context = use_api_queries().ok().zip(use_selection_mutations().ok());
    let context = context.and_then(|(queries, mutations)| {
        let cache = queries.cache;
        let key = cache.project_key(Some(project))?;
        let catalog = queries
            .catalog
            .observe(move || cache.project_key(Some(project)));
        Some((queries, mutations, key, catalog))
    });
    let handler = StoredValue::new_local(Rc::new(move |target: NavTarget| {
        let navigate = navigate.clone();
        let selected = context
            .as_ref()
            .and_then(|(queries, mutations, key, catalog)| {
                let product = untrack(|| catalog.data())?
                    .products
                    .into_iter()
                    .find(|product| Some(product.id) == target.product)?;
                Some((queries.clone(), mutations.clone(), *key, product))
            });
        leptos::task::spawn_local(async move {
            if let Some((queries, mutations, key, product)) = selected {
                let category = product.primary_category_id;
                let result = mutations
                    .save(
                        key,
                        ProductSelection {
                            category_id: category,
                            uncategorized: category.is_none(),
                            product_id: Some(product.id),
                        },
                    )
                    .await;
                // A newer choice is on its way, or the session has ended.
                if !queries.cache.is_current(key.session.epoch) || mutations.is_saving(key) {
                    return;
                }
                if let (Err(SelectionSaveError::Api(error)), Some(on_error)) = (result, on_error) {
                    on_error.run(Some(error));
                    return;
                }
                queries.sidebar.invalidate_exact(&key);
                navigate(&target.href(project, Some(product.id)), Default::default());
            } else {
                if let (Some(_), Some(on_error)) = (target.product, on_error) {
                    on_error.run(None);
                    return;
                }
                navigate(&target.href(project, None), Default::default());
            }
            reveal_target(target.selector, target.parent, Duration::from_secs(6));
        });
    }));
    Callback::new(move |target| {
        let open = handler.get_value();
        open(target);
    })
}

pub(crate) fn open_details_around(element: &Element) {
    let enclosing = |element: &Element| {
        element
            .parent_element()
            .and_then(|parent| parent.closest("details").ok().flatten())
    };
    let mut ancestor = enclosing(element);
    while let Some(details) = ancestor {
        ancestor = enclosing(&details);
        if let Some(details) = details.dyn_ref::<HtmlDetailsElement>() {
            details.set_open(true);
        }
    }
    if let Some(details) = element.dyn_ref::<HtmlDetailsElement>() {
        details.set_open(true);
    }
}

/// How long the target may stay absent once its parent is shown before the
/// parent is opened instead.
const PARENT_FALLBACK_MS: f64 = 2000.0;

struct Reveal {
    selector: String,
    parent: Option<String>,
    until: f64,
    parent_since: Cell<Option<f64>>,
}

/// Opens the target (its lazily mounted parent first) once the page has it,
/// scrolls to it and moves focus there; when the parent is shown but the target
/// never appears, the parent.
pub fn reveal_target(selector: String, parent: Option<String>, timeout: Duration) {
    tick(Rc::new(Reveal {
        selector,
        parent,
        until: Date::now() + timeout.as_secs_f64() * 1000.0,
        parent_since: Cell::new(None),
    }));
}

fn query(selector: &str) -> Option<Element> {
    document().query_selector(selector).ok().flatten()
}

fn tick(reveal: Rc<Reveal>) {
    if let Some(parent) = reveal.parent.as_deref().and_then(query) {
        open_details_around(&parent);
        if reveal.parent_since.get().is_none() {
            reveal.parent_since.set(Some(Date::now()));
        }
    }
    let Some(element) = query(&reveal.selector) else {
        let now = Date::now();
        if let (Some(parent), Some(since)) = (&reveal.parent, reveal.parent_since.get())
            && now - since > PARENT_FALLBACK_MS
        {
            let left = Duration::from_millis((reveal.until - now).max(0.0) as u64);
            reveal_target(parent.clone(), None, left);
        } else if now < reveal.until {
            request_animation_frame(move || tick(reveal));
        }
        return;
    };
    open_details_around(&element);
    set_timeout(
        move || {
            // The page may still re-mount the block (a product switch, data
            // arriving): wait for the settled element.
            if query(&reveal.selector).as_ref() != Some(&element) {
                if Date::now() < reveal.until {
                    tick(reveal);
                }
                return;
            }
            show(&element);
        },
        Duration::from_millis(300),
    );
}

fn show(element: &Element) {
    let matches = |selector| element.matches(selector).unwrap_or(false);
    let summary = if matches("summary, a, button, input, select, textarea, [tabindex]") {
        None
    } else {
        element.query_selector(":scope > summary").ok().flatten()
    };
    let own = summary.is_none();
    let focusable = summary.unwrap_or_else(|| element.clone());
    if own && !element.has_attribute("tabindex") && !matches("summary, a, button") {
        let _ = element.set_attribute("tabindex", "-1");
    }
    // Focus first: focusing during a smooth scroll cancels it.
    if let Some(focusable) = focusable.dyn_ref::<HtmlElement>() {
        let options = web_sys::FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = focusable.focus_with_options(&options);
    }
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_behavior(web_sys::ScrollBehavior::Smooth);
    options.set_block(web_sys::ScrollLogicalPosition::Start);
    element.scroll_into_view_with_scroll_into_view_options(&options);
}

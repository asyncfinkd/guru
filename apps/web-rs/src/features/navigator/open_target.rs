//! Deep links to a block of any gate page (React `navigator/use-open-target.ts`
//! and `revealTarget` of `navigator-anchors.ts`).

use std::{cell::Cell, rc::Rc, time::Duration};

use guru_contracts::{GateSlug, ProductSelection, Uuid};
use js_sys::Date;
use leptos::leptos_dom::helpers::{request_animation_frame, set_timeout};
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlDetailsElement, HtmlElement};

use crate::{forms::product_selection::use_selection_mutations, queries::use_api_queries};

pub const PRODUCT_SELECTION_EVENT: &str = "guru:product-selection";

thread_local! {
    static FORECAST_PRODUCT: Cell<Option<Uuid>> = const { Cell::new(None) };
}

/// The product the navigator opened Gate 5 «Объект анализа» with: its page keeps
/// its own scope, so it takes this when it mounts (and on
/// `PRODUCT_SELECTION_EVENT` while mounted).
pub fn peek_navigator_forecast_product() -> Option<Uuid> {
    FORECAST_PRODUCT.get()
}

pub fn take_navigator_forecast_product() -> Option<Uuid> {
    FORECAST_PRODUCT.take()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetPage {
    Gate(GateSlug),
    Passport,
}

/// A page and the element to open there (CSS selectors).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavTarget {
    pub page: TargetPage,
    /// The element to open, scroll to and focus.
    pub selector: String,
    /// Optional route fragment for a source link.
    pub hash: Option<String>,
    /// A lazily mounted ancestor to open first.
    pub parent: Option<String>,
    /// The product the page must show, selected before opening it.
    pub product: Option<Uuid>,
}

/// `#id` with the id escaped for a CSS selector.
pub fn id_selector(id: &str) -> String {
    format!("#{}", web_sys::css::escape(id))
}

/// Opens a target: the shared «категория → позиция» selection (for a product
/// block), the gate route, then the block itself. Saves nothing else.
pub fn use_open_target(project: Uuid) -> Callback<NavTarget> {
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
                // The route can still be opened when saving the selection fails.
                let _ = mutations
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
                if target.page == TargetPage::Gate(GateSlug::Forecasting) {
                    FORECAST_PRODUCT.set(Some(product.id));
                    if let Ok(event) = web_sys::Event::new(PRODUCT_SELECTION_EVENT) {
                        let _ = window().dispatch_event(&event);
                    }
                }
                queries.sidebar.invalidate_exact(&key);
            }
            let path = match target.page {
                TargetPage::Passport => format!("/projects/{project}/passport"),
                TargetPage::Gate(gate) => {
                    let hash = target
                        .hash
                        .as_ref()
                        .map(|hash| format!("#{hash}"))
                        .unwrap_or_default();
                    format!("/projects/{project}/gates/{}{hash}", gate.as_str())
                }
            };
            navigate(&path, Default::default());
            reveal_target(target.selector, target.parent, Duration::from_secs(6));
        });
    }));
    Callback::new(move |target| {
        let open = handler.get_value();
        open(target);
    })
}

fn open_details_around(element: &Element) {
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

//! Links between the plan, its visualization and the Gate 0 platforms. Port of
//! `content-plan-reveal.ts` and `executor-reveal.ts`.

use std::time::Duration;

use js_sys::Date;
use leptos::leptos_dom::helpers::{request_animation_frame, set_timeout};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    Element, HtmlDetailsElement, HtmlElement, ScrollBehavior, ScrollIntoViewOptions,
    ScrollLogicalPosition,
};

use crate::features::gates::block_anchor;

fn find(selector: &str) -> Option<Element> {
    document().query_selector(selector).ok().flatten()
}

fn set_open(element: &Element) {
    if let Some(details) = element.dyn_ref::<HtmlDetailsElement>() {
        details.set_open(true);
    }
}

fn open_ancestors(node: &Element) {
    let around = |node: &Element| {
        node.parent_element()
            .and_then(|parent| parent.closest("details").ok().flatten())
    };
    let mut parent = around(node);
    while let Some(details) = parent {
        set_open(&details);
        parent = around(&details);
    }
}

fn scroll(element: &Element, block: ScrollLogicalPosition, behavior: ScrollBehavior) {
    let options = ScrollIntoViewOptions::new();
    options.set_block(block);
    options.set_behavior(behavior);
    element.scroll_into_view_with_scroll_into_view_options(&options);
}

pub(super) fn focus_without_scroll(element: &HtmlElement) {
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = element.focus_with_options(&options);
}

/// Open a planned activity and bring it into view.
pub fn reveal_activity(id: &str) -> bool {
    let Some(card) = find(&format!("[data-plan-activity=\"{id}\"] > details")) else {
        return false;
    };
    open_card(&card, ScrollLogicalPosition::Nearest);
    true
}

fn open_card(card: &Element, block: ScrollLogicalPosition) {
    open_ancestors(card);
    set_open(card);
    scroll(card, block, ScrollBehavior::Auto);
    let summary = card.query_selector("summary").ok().flatten();
    if let Some(summary) = summary.and_then(|summary| summary.dyn_into().ok()) {
        focus_without_scroll(&summary);
    }
}

/// Whether the plan's priority hides the activity, its row or its direction.
fn hidden_by_priority(id: &str) -> bool {
    find(&format!("[data-plan-activity=\"{id}\"]"))
        .is_some_and(|card| card.closest("[hidden]").ok().flatten().is_some())
}

/// Open a planned activity; `show_all` switches the plan to «Все форматы» when
/// its priority hides the activity.
pub fn reveal_activity_in_plan(id: String, show_all: impl FnOnce()) {
    if !hidden_by_priority(&id) {
        reveal_activity(&id);
        return;
    }
    show_all();
    // The plan may still be reading that priority.
    fn attempt(id: String, frames: u32) {
        if (!hidden_by_priority(&id) && reveal_activity(&id)) || frames == 0 {
            return;
        }
        request_animation_frame(move || attempt(id, frames - 1));
    }
    attempt(id, 60);
}

/// Bring an article of the blog into view.
pub fn reveal_article(id: &str) {
    if let Some(article) = find(&format!("[data-blog-article=\"{id}\"]")) {
        open_ancestors(&article);
        scroll(
            &article,
            ScrollLogicalPosition::Nearest,
            ScrollBehavior::Auto,
        );
    }
}

/// Open a prepared material of the plan.
pub fn reveal_material(id: &str) {
    let card = document().get_element_by_id(&format!("creative-material-{id}"));
    if let Some(card) = card.filter(|card| card.is_instance_of::<HtmlDetailsElement>()) {
        open_card(&card, ScrollLogicalPosition::Center);
    }
}

/// Bring a row of the plan's tables into view and mark it for a moment.
pub fn focus_plan_row(anchor: &str, row: &str) {
    let Some(row) = find(&format!("#{anchor}-plan [data-plan-row=\"{row}\"]")) else {
        return;
    };
    open_ancestors(&row);
    scroll(&row, ScrollLogicalPosition::Center, ScrollBehavior::Smooth);
    let classes = row.class_list();
    let _ = classes.add_1("bg-brand-soft");
    let unmark = move || {
        let _ = classes.remove_1("bg-brand-soft");
    };
    set_timeout(unmark, Duration::from_millis(1400));
}

/// «К плану и календарю ↓»: open the visualization of the plan at its summary.
pub fn open_visualization(anchor: &str) {
    let Some(block) = find(&format!("#{anchor}-visualization")) else {
        return;
    };
    set_open(&block);
    if let Ok(Some(summary)) = block.query_selector("[data-viz-summary]") {
        scroll(&summary, ScrollLogicalPosition::Start, ScrollBehavior::Auto);
    }
}

/// «Сформировать идею» leads to the materials of the plan.
pub fn show_materials(anchor: &str) {
    if let Some(block) = document().get_element_by_id(&format!("{anchor}-materials")) {
        scroll(&block, ScrollLogicalPosition::Center, ScrollBehavior::Auto);
    }
}

const HIGHLIGHT: [&str; 4] = ["outline", "outline-2", "outline-offset-2", "outline-brand"];

/// «Открыть исполнитель»: once Gate 0 has its platform table, mark the page
/// named `page` and focus its address; without such a page show the block.
pub fn reveal_executor(page: String) {
    executor_tick(page, Date::now() + 5000.0);
}

fn executor_tick(page: String, until: f64) {
    let block = document().get_element_by_id(&block_anchor("marketing-system"));
    let show = |block: &Element| {
        scroll(block, ScrollLogicalPosition::Start, ScrollBehavior::Smooth);
    };
    if let Some(block) = &block {
        set_open(block);
        let rows = block.query_selector_all("tr[data-platform-page]").ok();
        let mut rows = rows
            .iter()
            .flat_map(|rows| (0..rows.length()).filter_map(|at| rows.item(at)))
            .filter_map(|row| row.dyn_into::<HtmlElement>().ok());
        let named =
            |row: &HtmlElement| row.get_attribute("data-platform-page").as_ref() == Some(&page);
        if let Some(row) = rows.find(named) {
            set_timeout(move || focus_row(row), Duration::from_millis(300));
            return;
        }
        // The table is there, but has no such page.
        if let Ok(Some(_)) = block.query_selector("[data-platform-url]") {
            let block = block.clone();
            set_timeout(move || show(&block), Duration::from_millis(300));
            return;
        }
    }
    if Date::now() < until {
        request_animation_frame(move || executor_tick(page, until));
    } else if let Some(block) = &block {
        show(block);
    }
}

fn focus_row(row: HtmlElement) {
    open_ancestors(&row);
    let classes = row.class_list();
    for class in HIGHLIGHT {
        let _ = classes.add_1(class);
    }
    scroll(&row, ScrollLogicalPosition::Center, ScrollBehavior::Smooth);
    let field = row.query_selector("[data-platform-url]").ok().flatten();
    if let Some(field) = field.and_then(|field| field.dyn_into::<HtmlElement>().ok()) {
        let focus = move || {
            if field.is_connected() {
                focus_without_scroll(&field);
            }
        };
        set_timeout(focus, Duration::from_millis(280));
    }
    let unmark = move || {
        for class in HIGHLIGHT {
            let _ = classes.remove_1(class);
        }
    };
    set_timeout(unmark, Duration::from_millis(4200));
}

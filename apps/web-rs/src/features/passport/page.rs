//! The passport page and what its sections share.

use std::time::Duration;

use guru_contracts::Uuid;
use js_sys::{Object, Reflect};
use leptos::prelude::*;
use leptos_router::{components::A, hooks::use_location};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{HtmlDetailsElement, ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition};

use super::{
    assortment::AssortmentSection, company::CompanySection, metrics::MetricsSection,
    sources::SourcesSection,
};
use crate::features::navigator::open_target::{id_selector, reveal_target};
use crate::i18n::t;
use crate::queries::{ApiQueries, ProjectKey};
use crate::routes::sidebar_anchors::{StepAnchor, reveal};

const DIRECT_CARD: &str = "passport-source-direct";

#[component]
pub fn PassportPage(project: Uuid) -> impl IntoView {
    let hash = use_location().hash;
    Effect::new(move |_| {
        let hash = hash.get();
        let anchor = hash.trim_start_matches('#');
        if anchor == DIRECT_CARD {
            reveal(StepAnchor::new(DIRECT_CARD), Duration::from_secs(5));
        } else if anchor
            .strip_prefix("passport-product-")
            .is_some_and(|id| id.parse::<Uuid>().is_ok())
        {
            reveal_target(id_selector(anchor), None, Duration::from_secs(6));
        }
    });
    view! {
        <div class="flex max-w-3xl flex-col gap-8">
            <h1 class="text-2xl font-semibold">{t("startingPoint.passport.title")}</h1>
            <CompanySection project />
            <AssortmentSection project />
            <SourcesSection project />
            <MetricsSection project />
            <div>
                <A href=format!("/projects/{project}/gates/starting-point")
                    attr:class="inline-flex h-10 items-center rounded-lg border border-line bg-surface px-4 text-sm font-medium hover:bg-canvas">
                    {t("startingPoint.passport.openGate0")}
                </A>
            </div>
        </div>
    }
}

/// Opens a `<details>` and those around it, without remembering that, and
/// scrolls to it (`openProduct`, `openScope`).
pub(super) fn open_details(id: &str) {
    let details = |element: web_sys::Element| element.dyn_into::<HtmlDetailsElement>().ok();
    let Some(target) = document().get_element_by_id(id).and_then(details) else {
        return;
    };
    let mut next = Some(target.clone());
    while let Some(element) = next {
        element.set_open(true);
        next = element
            .parent_element()
            .and_then(|parent| parent.closest("details").ok().flatten())
            .and_then(details);
    }
    let options = ScrollIntoViewOptions::new();
    options.set_behavior(ScrollBehavior::Smooth);
    options.set_block(ScrollLogicalPosition::Center);
    target.scroll_into_view_with_scroll_into_view_options(&options);
}

/// `await invalidate()`: refreshes the project and waits for the reads which the
/// passport forms show.
pub(super) async fn refresh_project(queries: &ApiQueries, key: ProjectKey) {
    queries.invalidate_project(key);
    queries.catalog.fetch(key).await;
    queries.project.fetch(key).await;
    queries.profile.fetch(key).await;
}

fn locale_string(iso: &str, locale: &str, options: &[(&str, &str)]) -> String {
    let object = Object::new();
    for (name, value) in options {
        let _ = Reflect::set(&object, &(*name).into(), &(*value).into());
    }
    js_sys::Date::new(&JsValue::from_str(iso))
        .to_locale_string(locale, &object)
        .into()
}

/// `toLocaleString(i18n.language, { dateStyle: 'short', timeStyle: 'short' })`.
pub(super) fn short_time(iso: &str) -> String {
    locale_string(iso, "ru", &[("dateStyle", "short"), ("timeStyle", "short")])
}

/// Format the timestamp in Moscow time.
pub(super) fn moscow_time(iso: &str) -> String {
    locale_string(
        iso,
        "ru-RU",
        &[
            ("timeZone", "Europe/Moscow"),
            ("day", "2-digit"),
            ("month", "2-digit"),
            ("year", "numeric"),
            ("hour", "2-digit"),
            ("minute", "2-digit"),
        ],
    )
}

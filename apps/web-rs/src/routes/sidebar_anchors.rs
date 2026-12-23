//! The existing gate sidebar's company-step anchors and lazy disclosure navigation.

use guru_contracts::GateSlug;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct StepAnchor {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
}

impl StepAnchor {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            parent: None,
        }
    }

    pub fn nested(id: impl Into<String>, parent: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            parent: Some(parent.into()),
        }
    }
}

pub fn step_anchor(slug: GateSlug, key: &str) -> Option<StepAnchor> {
    use GateSlug::*;
    Some(match slug {
        StartingPoint => StepAnchor::new(format!("gate0-block-{key}")),
        Analytics => match key {
            "target-audience" => StepAnchor::new("gate1-target-audience"),
            _ => match key.strip_prefix("site-audit:") {
                Some(key) => StepAnchor::nested(format!("site-audit-{key}"), "site-audit"),
                None => StepAnchor::new(format!("analytics-{key}")),
            },
        },
        TrafficReadiness => match key {
            "company-vk" => StepAnchor::new("g2-group-vk"),
            "company-vk-ads" => StepAnchor::nested("g2-company-vk-ads", "g2-group-vk"),
            "company-counter" => {
                StepAnchor::nested("g2-company-yandex-metrika-s12-title", "g2-group-yandex")
            }
            "company-goal" => {
                StepAnchor::nested("g2-company-yandex-metrika-section-3", "g2-group-yandex")
            }
            "company-webmaster" | "company-yandex-business" | "company-yandex-direct" => {
                StepAnchor::nested(format!("g2-{key}"), "g2-group-yandex")
            }
            "company-ga4" | "company-gsc" | "company-google-ads" => {
                StepAnchor::nested(format!("g2-{key}"), "g2-group-google")
            }
            _ => StepAnchor::new(format!("g2-{key}")),
        },
        Implementation => match key {
            "message" => StepAnchor::new("g4-company-message"),
            "blog" => StepAnchor::nested("g4-company-blog", "g4-company-plan"),
            _ => StepAnchor::nested(
                format!("g4-tool-{}", key.strip_prefix("tool:")?),
                "g4-company-plan",
            ),
        },
        Reports => {
            let mut parts = key.split(':');
            let section = parts.next()?;
            let id = parts.next().filter(|id| !id.is_empty())?;
            StepAnchor::nested(
                format!("journal-task-{id}"),
                format!("journal-section-{section}"),
            )
        }
        Evaluation | Forecasting | Calendar => return None,
    })
}

pub fn step_title_key(slug: GateSlug, key: &str) -> String {
    format!(
        "gates.sidebar.steps.{}.{}",
        slug.as_str(),
        key.replacen(':', ".", 1)
    )
}

pub fn step_title(
    translate: impl Fn(&str) -> String,
    slug: GateSlug,
    key: &str,
    title: Option<&str>,
) -> String {
    match title {
        Some(title) if title.trim().is_empty() => translate("reports.journal.untitled"),
        Some(title) => title.trim().to_owned(),
        None => translate(&step_title_key(slug, key)),
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::{rc::Rc, time::Duration};

    use js_sys::Date;
    use leptos::leptos_dom::helpers::{request_animation_frame, set_timeout};
    use wasm_bindgen::JsCast;
    use web_sys::{
        Element, HtmlDetailsElement, ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition,
    };

    use super::StepAnchor;

    fn open_at(id: &str) -> Option<Element> {
        let element = web_sys::window()?.document()?.get_element_by_id(id)?;
        let mut ancestor = element
            .parent_element()
            .and_then(|parent| parent.closest("details").ok().flatten());
        while let Some(details) = ancestor {
            ancestor = details
                .parent_element()
                .and_then(|parent| parent.closest("details").ok().flatten());
            if let Some(details) = details.dyn_ref::<HtmlDetailsElement>() {
                details.set_open(true);
            }
        }
        let details = if element.is_instance_of::<HtmlDetailsElement>() {
            Some(element.clone())
        } else {
            element.query_selector("details").ok().flatten()
        };
        if let Some(details) = details
            .as_ref()
            .and_then(|details| details.dyn_ref::<HtmlDetailsElement>())
        {
            details.set_open(true);
        }
        Some(element)
    }

    fn tick(anchor: Rc<StepAnchor>, until: f64) {
        if let Some(parent) = anchor.parent.as_deref() {
            open_at(parent);
        }
        if let Some(element) = open_at(&anchor.id) {
            set_timeout(
                move || {
                    let options = ScrollIntoViewOptions::new();
                    options.set_behavior(ScrollBehavior::Smooth);
                    options.set_block(ScrollLogicalPosition::Start);
                    element.scroll_into_view_with_scroll_into_view_options(&options);
                },
                Duration::from_millis(300),
            );
        } else if Date::now() < until {
            request_animation_frame(move || tick(anchor, until));
        }
    }

    /// Reveal the enclosing lazy disclosure before waiting for its target.
    pub fn reveal(anchor: StepAnchor, timeout: Duration) {
        let until = Date::now() + timeout.as_secs_f64() * 1000.0;
        tick(Rc::new(anchor), until);
    }
}

#[cfg(target_arch = "wasm32")]
pub use browser::reveal;

#[cfg(test)]
mod tests {
    use super::*;
    use GateSlug::*;

    #[test]
    fn company_anchors_match_react_reference() {
        for (gate, key, expected) in [
            (
                StartingPoint,
                "basic-info",
                Some(StepAnchor::new("gate0-block-basic-info")),
            ),
            (
                Analytics,
                "site-audit:home",
                Some(StepAnchor::nested("site-audit-home", "site-audit")),
            ),
            (
                Analytics,
                "company-demand",
                Some(StepAnchor::new("analytics-company-demand")),
            ),
            (
                Analytics,
                "target-audience",
                Some(StepAnchor::new("gate1-target-audience")),
            ),
            (
                TrafficReadiness,
                "company-ga4",
                Some(StepAnchor::nested("g2-company-ga4", "g2-group-google")),
            ),
            (
                TrafficReadiness,
                "company-vk",
                Some(StepAnchor::new("g2-group-vk")),
            ),
            (
                TrafficReadiness,
                "company-vk-ads",
                Some(StepAnchor::nested("g2-company-vk-ads", "g2-group-vk")),
            ),
            (
                TrafficReadiness,
                "company-domain",
                Some(StepAnchor::new("g2-company-domain")),
            ),
            (
                TrafficReadiness,
                "company-counter",
                Some(StepAnchor::nested(
                    "g2-company-yandex-metrika-s12-title",
                    "g2-group-yandex",
                )),
            ),
            (
                TrafficReadiness,
                "company-goal",
                Some(StepAnchor::nested(
                    "g2-company-yandex-metrika-section-3",
                    "g2-group-yandex",
                )),
            ),
            (Evaluation, "setup", None),
            (
                Implementation,
                "message",
                Some(StepAnchor::new("g4-company-message")),
            ),
            (
                Implementation,
                "tool:loyalty",
                Some(StepAnchor::nested("g4-tool-loyalty", "g4-company-plan")),
            ),
            (
                Implementation,
                "blog",
                Some(StepAnchor::nested("g4-company-blog", "g4-company-plan")),
            ),
            (
                Reports,
                "work:0190",
                Some(StepAnchor::nested(
                    "journal-task-0190",
                    "journal-section-work",
                )),
            ),
            (Reports, "work:", None),
            (Forecasting, "forecast", None),
        ] {
            assert_eq!(step_anchor(gate, key), expected, "{} {key}", gate.as_str());
        }
    }

    #[test]
    fn step_titles_preserve_names_and_translation_keys() {
        let translate = str::to_owned;
        assert_eq!(
            step_title(translate, Reports, "new:1", Some(" Позвонить ")),
            "Позвонить"
        );
        assert_eq!(
            step_title(translate, Reports, "new:1", Some(" ")),
            "reports.journal.untitled"
        );
        assert_eq!(
            step_title(translate, Forecasting, "forecast", None),
            "gates.sidebar.steps.forecasting.forecast"
        );
        assert_eq!(
            step_title_key(Analytics, "site-audit:thank-you"),
            "gates.sidebar.steps.analytics.site-audit.thank-you"
        );
        assert_eq!(
            step_title_key(Implementation, "tool:abandoned_cart"),
            "gates.sidebar.steps.implementation.tool.abandoned_cart"
        );
    }
}

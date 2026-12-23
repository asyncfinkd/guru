//! Navigator UI preferences, compatible with the original React localStorage
//! schema (docs/domain/05-navigator.md). Readiness is always supplied by the
//! domain/API and is deliberately absent from the persisted state.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
pub mod open_target;
pub mod panel;
#[cfg(target_arch = "wasm32")]
mod routes;
pub mod targets;
#[cfg(target_arch = "wasm32")]
pub use browser::NavigatorStore;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Company,
    Product,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    #[default]
    Form,
    Route,
    Company,
    Product,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FormState {
    pub direction: Option<String>,
    pub goal: Option<String>,
    pub level: Option<Level>,
    pub product_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FormEdit {
    Direction(Option<String>),
    Goal(Option<String>),
    Level(Option<Level>),
    Product(Option<String>),
}

impl FormState {
    /// Changing a parent selection clears its dependent selections; editing
    /// the same value preserves the existing descendants.
    pub fn edit(&mut self, edit: FormEdit) {
        match edit {
            FormEdit::Direction(direction) if self.direction != direction => {
                *self = Self {
                    direction,
                    ..Self::default()
                };
            }
            FormEdit::Goal(goal) if self.goal != goal => {
                self.goal = goal;
                self.level = None;
                self.product_id = None;
            }
            FormEdit::Level(level) if self.level != level => {
                self.level = level;
                if level != Some(Level::Product) {
                    self.product_id = None;
                }
            }
            FormEdit::Product(product_id) => self.product_id = product_id,
            _ => {}
        }
    }

    pub fn can_open(&self, product_ids: &[String]) -> bool {
        self.direction.as_ref().is_some_and(|id| !id.is_empty())
            && self.goal.as_ref().is_some_and(|id| !id.is_empty())
            && match self.level {
                Some(Level::Company) => true,
                Some(Level::Product) => self
                    .product_id
                    .as_ref()
                    .is_some_and(|id| !id.is_empty() && product_ids.contains(id)),
                None => false,
            }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveRoute {
    pub goal: String,
    pub level: Level,
    pub product_id: Option<String>,
}

impl ActiveRoute {
    pub fn key(&self) -> String {
        match self.level {
            Level::Company => format!("{}:company", self.goal),
            Level::Product => format!(
                "{}:product:{}",
                self.goal,
                self.product_id.as_deref().unwrap_or_default()
            ),
        }
    }
}

pub fn quick_key(level: Level, product_id: Option<&str>) -> String {
    match level {
        Level::Company => "company".to_owned(),
        Level::Product => format!("product:{}", product_id.unwrap_or_default()),
    }
}

pub fn storage_key(project_id: &str) -> String {
    format!("guru.navigator.v1:{project_id}")
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NavigatorState {
    pub view: View,
    pub form: FormState,
    pub active: Option<ActiveRoute>,
    pub viewed: BTreeMap<String, u32>,
    pub quick: BTreeMap<String, String>,
    pub quick_product_id: Option<String>,
}

impl NavigatorState {
    pub fn from_storage(raw: Option<&str>) -> Self {
        raw.and_then(|raw| serde_json::from_str(raw).ok())
            .unwrap_or_default()
    }

    /// The form opens one catalog route for the current project. Old
    /// remembered route/quick positions remain available in their contexts.
    pub fn open_form_route(&mut self, product_ids: &[String]) -> bool {
        if !self.form.can_open(product_ids) {
            return false;
        }
        let (Some(goal), Some(level)) = (self.form.goal.clone(), self.form.level) else {
            return false;
        };
        self.view = View::Route;
        self.active = Some(ActiveRoute {
            goal,
            level,
            product_id: match level {
                Level::Company => None,
                Level::Product => self.form.product_id.clone(),
            },
        });
        true
    }

    pub fn remember_company_step(&mut self, gate: &str, key: &str) {
        self.quick
            .insert(quick_key(Level::Company, None), format!("{gate}:{key}"));
    }

    pub fn remember_product_step(&mut self, product_id: &str, gate: &str, key: &str) {
        self.quick.insert(
            quick_key(Level::Product, Some(product_id)),
            format!("{gate}:{key}"),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn full_form() -> FormState {
        FormState {
            direction: Some("practice".into()),
            goal: Some("direct".into()),
            level: Some(Level::Product),
            product_id: Some("p1".into()),
        }
    }

    #[test]
    fn reset_rules_match_legacy_form() {
        let original = full_form();
        let mut form = original.clone();
        form.edit(FormEdit::Direction(Some("practice".into())));
        assert_eq!(form, original);
        form.edit(FormEdit::Goal(Some("rsya".into())));
        assert_eq!(
            form,
            FormState {
                direction: Some("practice".into()),
                goal: Some("rsya".into()),
                ..FormState::default()
            }
        );
        let mut form = original.clone();
        form.edit(FormEdit::Level(Some(Level::Company)));
        assert_eq!(form.product_id, None);
        assert!(form.can_open(&[]));
        form.edit(FormEdit::Direction(Some("foundation".into())));
        assert_eq!(
            form,
            FormState {
                direction: Some("foundation".into()),
                ..FormState::default()
            }
        );
        assert!(!form.can_open(&[]));
        assert!(original.can_open(&["p1".into()]));
        assert!(!original.can_open(&["gone".into()]));
    }

    #[test]
    fn route_contexts_and_sidebar_steps_preserve_other_positions() {
        let mut state = NavigatorState {
            form: full_form(),
            ..NavigatorState::default()
        };
        assert!(!state.open_form_route(&[]));
        assert!(state.open_form_route(&["p1".into()]));
        let key = state.active.as_ref().unwrap().key();
        assert_eq!(key, "direct:product:p1");
        state.viewed.insert(key, 3);
        state.remember_company_step("analytics", "setup");
        state.remember_product_step("p1", "unit-economics", "model");
        state.remember_product_step("p2", "traffic-readiness", "page");
        state.form.edit(FormEdit::Level(Some(Level::Company)));
        assert!(state.open_form_route(&[]));
        assert_eq!(state.active.as_ref().unwrap().key(), "direct:company");
        assert_eq!(state.viewed["direct:product:p1"], 3);
        assert_eq!(state.quick["company"], "analytics:setup");
        assert_eq!(state.quick["product:p1"], "unit-economics:model");
        assert_eq!(state.quick["product:p2"], "traffic-readiness:page");
        assert_eq!(quick_key(Level::Product, None), "product:");
        assert_eq!(storage_key("project"), "guru.navigator.v1:project");
    }

    #[test]
    fn legacy_storage_schema_and_partial_state_are_compatible() {
        let legacy = json!({
            "view": "route",
            "form": {"direction": "practice", "goal": "direct", "level": "product", "productId": "p1"},
            "active": {"goal": "direct", "level": "product", "productId": "p1"},
            "viewed": {"direct:product:p1": 2},
            "quick": {"company": "analytics:setup", "product:p1": "unit-economics:model"},
            "quickProductId": "p1"
        });
        let state = NavigatorState::from_storage(Some(&legacy.to_string()));
        assert_eq!(serde_json::to_value(state).unwrap(), legacy);
        let partial = NavigatorState::from_storage(Some(r#"{"view":"company"}"#));
        assert_eq!(partial.view, View::Company);
        assert_eq!(partial.form, FormState::default());
        assert_eq!(
            NavigatorState::from_storage(Some("{malformed")),
            NavigatorState::default()
        );
        assert_eq!(
            NavigatorState::from_storage(None),
            NavigatorState::default()
        );
        let old = NavigatorState::from_storage(Some(r#"{"quickProductId":"p1","progress":100}"#));
        assert_eq!(old.quick_product_id.as_deref(), Some("p1"));
        assert!(serde_json::to_value(old).unwrap().get("progress").is_none());
    }
}

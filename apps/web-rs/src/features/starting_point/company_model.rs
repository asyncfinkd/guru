//! Pure parts of the Gate 0 company forms: text drafts and request bodies,
//! the segment chip visibility rule, and display texts. Port of the helpers in
//! `apps/web/src/features/starting-point/{project-goal,brand-purpose,
//! positioning,usp,segmentation}.tsx` and `segment-visibility.ts`.

use crate::forms::serial_save::{decimal_or_null, or_null};
use guru_contracts::{UspVariant, Uuid};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};

pub const GOAL_FIELDS: &[&str] = &[
    "description",
    "metric",
    "target_value",
    "deadline",
    "budget",
    "allowed_cost",
];
pub const GOAL_METRICS: &[&str] = &["leads", "sales", "revenue", "profit", "cpl", "cpa", "roi"];
pub const ECONOMICS_FIELDS: &[&str] = &["average_check", "target_cpa"];
pub const BRAND_FIELDS: &[&str] = &["functional", "higher", "unified"];
pub const POSITIONING_FIELDS: &[&str] = &["category", "key_difference", "basis", "unified"];
pub const USP_PARTS: &[&str] = &["client_gets", "client_change", "uniqueness", "strength"];
pub const USP_FIELDS: &[&str] = &[
    "client_gets",
    "client_change",
    "uniqueness",
    "strength",
    "unified",
];
pub const SEGMENT_PARTS: &[&str] = &[
    "geography",
    "demographics",
    "psychographics",
    "behavior",
    "need_response",
];
pub const SEGMENT_FIELDS: &[&str] = &[
    "name",
    "geography",
    "demographics",
    "psychographics",
    "behavior",
    "need_response",
    "unified",
];
pub const OFFER_LENSES: &[&str] = &["rational", "irrational", "social"];
pub const OFFER_CTAS: &[&str] = &["cta_primary", "cta_secondary", "cta_alternative"];
pub const OFFER_FIELDS: &[&str] = &[
    "segment_id",
    "rational",
    "irrational",
    "social",
    "unified",
    "cta_primary",
    "cta_secondary",
    "cta_alternative",
];
pub const MAX_OFFERS: usize = 5;
pub const MAX_GOALS: usize = 3;
pub const MAX_SEGMENTS: usize = 5;

/// The text of every field, as the React `toDraft` functions build it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft(Vec<(&'static str, String)>);

impl Draft {
    /// `null`, a missing value or a missing record become empty strings.
    pub fn from_value<T: Serialize>(fields: &[&'static str], value: Option<&T>) -> Self {
        let value = value.and_then(|value| serde_json::to_value(value).ok());
        Self(
            fields
                .iter()
                .map(|&field| {
                    let text = match value.as_ref().and_then(|value| value.get(field)) {
                        Some(Value::String(text)) => text.clone(),
                        Some(Value::Number(number)) => number.to_string(),
                        _ => String::new(),
                    };
                    (field, text)
                })
                .collect(),
        )
    }

    pub fn get(&self, field: &str) -> String {
        self.0
            .iter()
            .find(|(name, _)| *name == field)
            .map(|(_, text)| text.clone())
            .unwrap_or_default()
    }

    pub fn with(&self, field: &str, text: String) -> Self {
        let mut next = self.clone();
        if let Some(slot) = next.0.iter_mut().find(|(name, _)| *name == field) {
            slot.1 = text;
        }
        next
    }

    pub fn any_filled(&self) -> bool {
        self.0
            .iter()
            .any(|(_, text)| !crate::forms::serial_save::js_trim(text).is_empty())
    }

    /// The request body: each field converted by `convert` (null when `None`).
    pub fn body<R: DeserializeOwned>(&self, convert: impl Fn(&str, &str) -> Option<String>) -> R {
        let object: Map<String, Value> = self
            .0
            .iter()
            .map(|(field, text)| {
                let value = convert(field, text).map_or(Value::Null, Value::String);
                ((*field).to_owned(), value)
            })
            .collect();
        serde_json::from_value(Value::Object(object)).expect("draft matches the request schema")
    }

    /// `Object.fromEntries(FIELDS.map((f) => [f, orNull(next[f])]))`.
    pub fn text_body<R: DeserializeOwned>(&self) -> R {
        self.body(|_, text| or_null(text))
    }

    /// `toBody` of the goal form and the economics form.
    pub fn goal_body<R: DeserializeOwned>(&self) -> R {
        self.body(|field, text| match field {
            "description" => or_null(text),
            "metric" | "deadline" => (!text.is_empty()).then(|| text.to_owned()),
            _ => decimal_or_null(text),
        })
    }
}

/// «Все» or a non-empty subset of segment ids.
#[derive(Clone, Debug, PartialEq)]
pub enum Visibility {
    All,
    Selected(Vec<Uuid>),
}

/// Legacy chip rule: from «Все» a click shows only that segment; then clicks
/// add/remove, never leaving it empty.
pub fn toggle_visibility(current: &Visibility, clicked: Option<Uuid>, all: &[Uuid]) -> Visibility {
    let Some(clicked) = clicked else {
        return Visibility::All;
    };
    let ids = match current {
        Visibility::All => vec![clicked],
        Visibility::Selected(ids) if ids.contains(&clicked) => {
            if ids.len() > 1 {
                ids.iter().copied().filter(|id| *id != clicked).collect()
            } else {
                ids.clone()
            }
        }
        Visibility::Selected(ids) => ids.iter().copied().chain([clicked]).collect(),
    };
    if ids.len() >= all.len() {
        Visibility::All
    } else {
        Visibility::Selected(ids)
    }
}

/// Ids of the segments to show; stale ids are ignored, an empty result falls
/// back to all.
pub fn visible_ids(visibility: &Visibility, all: &[Uuid]) -> Vec<Uuid> {
    match visibility {
        Visibility::All => all.to_vec(),
        Visibility::Selected(ids) => {
            let valid: Vec<Uuid> = ids.iter().copied().filter(|id| all.contains(id)).collect();
            if valid.is_empty() {
                all.to_vec()
            } else {
                valid
            }
        }
    }
}

/// Whitespace-normalized, lower-case name equality of the archive restore
/// check (`a.split(/\s+/).join(' ').toLowerCase()`).
pub fn same_name(a: Option<&str>, b: Option<&str>) -> bool {
    fn normalized(text: &str) -> String {
        let mut out = String::new();
        let mut space = false;
        for c in text.chars() {
            if (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}' {
                space = true;
            } else {
                if std::mem::take(&mut space) {
                    out.push(' ');
                }
                out.push(c);
            }
        }
        if space {
            out.push(' ');
        }
        out.to_lowercase()
    }
    match (a, b) {
        (Some(a), Some(b)) if !a.is_empty() && !b.is_empty() => normalized(a) == normalized(b),
        _ => false,
    }
}

/// «Сохранённые варианты УТП» line: the unified text, then the parts that
/// differ from it, joined by « · ».
pub fn variant_text(variant: &UspVariant) -> String {
    let unified = variant.unified.as_deref().unwrap_or("");
    let parts = [
        variant.unified.as_deref(),
        variant.client_gets.as_deref(),
        variant.client_change.as_deref(),
        variant.uniqueness.as_deref(),
        variant.strength.as_deref(),
    ];
    let joined = parts
        .into_iter()
        .flatten()
        .filter(|text| !text.is_empty() && *text != unified)
        .collect::<Vec<_>>()
        .join(" · ");
    if joined.is_empty() {
        unified.to_owned()
    } else {
        joined
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guru_contracts::{BrandPurpose, CompanyGoal, GoalRequest, SegmentRequest};

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    #[test]
    fn drafts_and_bodies_match_the_react_forms() {
        let brand = BrandPurpose {
            functional: Some("Шить".into()),
            higher: None,
            unified: Some(" ".into()),
            updated_at: None,
            version: 2,
        };
        let draft = Draft::from_value(BRAND_FIELDS, Some(&brand));
        assert_eq!(draft.get("functional"), "Шить");
        assert_eq!(draft.get("higher"), "");
        assert_eq!(
            Draft::from_value::<BrandPurpose>(BRAND_FIELDS, None).get("unified"),
            ""
        );
        let body: serde_json::Value = draft.text_body();
        assert_eq!(
            body,
            serde_json::json!({"functional": "Шить", "higher": null, "unified": null})
        );

        let goal: CompanyGoal = serde_json::from_value(serde_json::json!({
            "allowed_cost": "500", "archived_at": null, "budget": null,
            "created_at": "2026-12-01T00:00:00Z", "deadline": "2027-03-31",
            "description": "Заявки", "id": id(1), "is_primary": true, "metric": "leads",
            "target_value": "155", "updated_at": "2026-12-01T00:00:00Z", "version": 4
        }))
        .unwrap();
        let draft = Draft::from_value(GOAL_FIELDS, Some(&goal));
        assert_eq!(draft.get("deadline"), "2027-03-31");
        assert_eq!(draft.get("metric"), "leads");
        let edited = draft
            .with("budget", "1 500,5".into())
            .with("metric", String::new());
        let request: GoalRequest = edited.goal_body();
        assert_eq!(request.budget.as_deref(), Some("1500.5"));
        assert_eq!(request.metric, None);
        assert_eq!(request.deadline.unwrap().to_string(), "2027-03-31");
        let segment: SegmentRequest = Draft::from_value::<()>(SEGMENT_FIELDS, None).text_body();
        assert_eq!(segment.name, None);
        assert!(!Draft::from_value::<()>(USP_FIELDS, None).any_filled());
    }

    #[test]
    fn segment_chips_follow_the_legacy_visibility_rule() {
        let all = [id(1), id(2), id(3)];
        let one = toggle_visibility(&Visibility::All, Some(id(2)), &all);
        assert_eq!(one, Visibility::Selected(vec![id(2)]));
        assert_eq!(toggle_visibility(&one, Some(id(2)), &all), one);
        let two = toggle_visibility(&one, Some(id(3)), &all);
        assert_eq!(two, Visibility::Selected(vec![id(2), id(3)]));
        assert_eq!(toggle_visibility(&two, Some(id(1)), &all), Visibility::All);
        assert_eq!(toggle_visibility(&two, None, &all), Visibility::All);
        assert_eq!(
            visible_ids(&Visibility::Selected(vec![id(9)]), &all),
            all.to_vec()
        );
        assert_eq!(visible_ids(&two, &all), vec![id(2), id(3)]);
    }

    #[test]
    fn archived_names_and_usp_variants() {
        assert!(same_name(Some("Малый  бизнес"), Some("малый бизнес")));
        assert!(!same_name(Some(""), Some("")));
        assert!(!same_name(None, Some("a")));
        let variant = UspVariant {
            archived_at: None,
            client_change: Some("Быстрее".into()),
            client_gets: Some("Пиццу".into()),
            strength: None,
            unified: Some("Пицца за 30 минут".into()),
            uniqueness: Some("Пицца за 30 минут".into()),
        };
        assert_eq!(variant_text(&variant), "Пиццу · Быстрее");
        let empty = UspVariant {
            unified: None,
            client_change: None,
            client_gets: None,
            uniqueness: None,
            ..variant
        };
        assert_eq!(variant_text(&empty), "");
    }
}

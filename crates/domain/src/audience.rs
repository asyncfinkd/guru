//! Gate 1 «Целевая аудитория · Компания»: audience portraits, their resolved values and the block status.
//! docs/domain/01-gates-0-2.md «Целевая аудитория · Компания».

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::gate0::BlockStatus;

/// A portrait field the user can edit in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AudienceField {
    /// Name button.
    Name,
    /// «Хотят».
    Jtbd,
    /// «Мешает».
    Problem,
    /// «Выбирают по».
    Criteria,
    /// «Сомневаются».
    Objections,
    /// «Оффер» when no company offer is linked.
    Value,
}

impl AudienceField {
    pub const ALL: [AudienceField; 6] = [
        AudienceField::Name,
        AudienceField::Jtbd,
        AudienceField::Problem,
        AudienceField::Criteria,
        AudienceField::Objections,
        AudienceField::Value,
    ];

    /// Column in `audience_segments` and the key in the hand-edited set.
    pub fn column(self) -> &'static str {
        match self {
            AudienceField::Name => "name",
            AudienceField::Jtbd => "jtbd",
            AudienceField::Problem => "problem",
            AudienceField::Criteria => "criteria",
            AudienceField::Objections => "objections",
            AudienceField::Value => "value",
        }
    }

    pub fn max_len(self) -> usize {
        if self == AudienceField::Name {
            200
        } else {
            2000
        }
    }
}

/// A company offer wording approved from the portrait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum OfferWording {
    Unified,
    CtaPrimary,
    CtaSecondary,
    CtaAlternative,
}

impl OfferWording {
    pub fn column(self) -> &'static str {
        match self {
            OfferWording::Unified => "unified",
            OfferWording::CtaPrimary => "cta_primary",
            OfferWording::CtaSecondary => "cta_secondary",
            OfferWording::CtaAlternative => "cta_alternative",
        }
    }

    pub fn max_len(self) -> usize {
        if self == OfferWording::Unified {
            2000
        } else {
            200
        }
    }

    /// Empty draft message.
    pub fn empty_message(self) -> &'static str {
        if self == OfferWording::Unified {
            "Введите оффер."
        } else {
            "Введите CTA."
        }
    }
}

/// Default reason of a version approved here.
pub const DEFAULT_REASON: &str = "Уточнено в Целевой аудитории";
pub const MAX_REASON: usize = 500;

/// What the linked, active company segment and its offer supply.
#[derive(Debug, Clone, Default)]
pub struct Source<'a> {
    pub name: &'a str,
    pub demographics: &'a str,
    /// Unified wording of the segment's company offer; `None` when the segment has no offer.
    pub offer: Option<&'a str>,
}

/// A stored portrait.
#[derive(Debug, Clone)]
pub struct Stored<'a> {
    pub name: &'a str,
    pub who: &'a str,
    pub jtbd: &'a str,
    pub problem: &'a str,
    pub criteria: &'a str,
    pub objections: &'a str,
    pub value: &'a str,
    pub manual: &'a HashSet<String>,
}

/// Resolved portrait values.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolved {
    pub name: String,
    pub who: String,
    pub jtbd: String,
    pub problem: String,
    pub criteria: String,
    pub objections: String,
    pub value: String,
}

/// docs «Resolved values»: a linked offer owns `value`; then hand-edited text, then stored text,
/// then the linked segment (`name`, `who`, `value`).
pub fn resolve(stored: &Stored, source: Option<&Source>) -> Resolved {
    let pick = |column: &str, text: &str, fallback: Option<&str>| -> String {
        if stored.manual.contains(column) || !text.trim().is_empty() {
            return text.to_string();
        }
        fallback.unwrap_or(text).to_string()
    };
    let value = match source.and_then(|s| s.offer) {
        Some(offer) => offer.to_string(),
        None => pick("value", stored.value, None),
    };
    Resolved {
        name: pick("name", stored.name, source.map(|s| s.name)),
        who: pick("who", stored.who, source.map(|s| s.demographics)),
        jtbd: stored.jtbd.to_string(),
        problem: stored.problem.to_string(),
        criteria: stored.criteria.to_string(),
        objections: stored.objections.to_string(),
        value,
    }
}

/// Required values of one portrait: name, Хотят, Мешает, Выбирают по, Сомневаются, Мы предлагаем.
pub const REQUIRED: u32 = 6;

pub fn filled(r: &Resolved) -> u32 {
    [
        &r.name,
        &r.jtbd,
        &r.problem,
        &r.criteria,
        &r.objections,
        &r.value,
    ]
    .iter()
    .filter(|v| !v.trim().is_empty())
    .count() as u32
}

/// docs «Status»: total = portraits × 6.
pub fn status(portraits: &[Resolved]) -> (BlockStatus, u32, u32) {
    let total = portraits.len() as u32 * REQUIRED;
    let filled: u32 = portraits.iter().map(filled).sum();
    let status = if filled == 0 {
        BlockStatus::NotStarted
    } else if filled == total {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    };
    (status, filled, total)
}

/// «Дублировать сегмент»: «<name> - копия», «Сегмент - копия» when unnamed.
pub fn copy_name(name: &str) -> String {
    let base = if name.trim().is_empty() {
        "Сегмент"
    } else {
        name
    };
    let copy = format!("{base} - копия");
    copy.chars().take(AudienceField::Name.max_len()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(items: &[&str]) -> HashSet<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    fn portrait<'a>(name: &'a str, value: &'a str, manual: &'a HashSet<String>) -> Stored<'a> {
        Stored {
            name,
            who: "",
            jtbd: "",
            problem: "",
            criteria: "",
            objections: "",
            value,
            manual,
        }
    }

    #[test]
    fn target_audience_resolved_values() {
        let none = set(&[]);
        let source = Source {
            name: "Частные",
            demographics: "женщины 25–40",
            offer: Some("Оффер"),
        };
        let empty = portrait("", "", &none);
        let r = resolve(&empty, Some(&source));
        assert_eq!(
            (r.name.as_str(), r.who.as_str(), r.value.as_str()),
            ("Частные", "женщины 25–40", "Оффер")
        );

        // A linked offer always owns the value, even over a stored text.
        let stored = portrait("Мой", "Своё", &none);
        let r = resolve(&stored, Some(&source));
        assert_eq!((r.name.as_str(), r.value.as_str()), ("Мой", "Оффер"));

        // A hand-cleared field stays empty.
        let manual = set(&["name"]);
        let cleared = portrait("", "", &manual);
        assert_eq!(resolve(&cleared, Some(&source)).name, "");

        // No offer: the stored value; no source: stored only.
        let no_offer = Source {
            offer: None,
            ..source.clone()
        };
        assert_eq!(resolve(&stored, Some(&no_offer)).value, "Своё");
        assert_eq!(resolve(&empty, None).name, "");
    }

    #[test]
    fn target_audience_status() {
        assert_eq!(status(&[]), (BlockStatus::NotStarted, 0, 0));
        let full = Resolved {
            name: "a".into(),
            who: String::new(),
            jtbd: "b".into(),
            problem: "c".into(),
            criteria: "d".into(),
            objections: "e".into(),
            value: "f".into(),
        };
        assert_eq!(
            status(std::slice::from_ref(&full)),
            (BlockStatus::Ready, 6, 6)
        );
        let half = Resolved {
            value: " ".into(),
            objections: String::new(),
            ..full.clone()
        };
        assert_eq!(status(&[full, half]), (BlockStatus::InProgress, 10, 12));
    }

    #[test]
    fn target_audience_duplicate_name() {
        assert_eq!(copy_name("Частные"), "Частные - копия");
        assert_eq!(copy_name(" "), "Сегмент - копия");
    }
}

//! Gate 0 «Сегментация · Компания» (docs/domain/01-gates-0-2.md).

use crate::gate0::BlockStatus;
use crate::text::{self, TextError};

pub const MAX_ACTIVE: usize = 5;
pub const NAME_MAX_CHARS: usize = 200;
pub const FIELD_MAX_CHARS: usize = 2000;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SegmentFields {
    pub name: Option<String>,
    pub geography: Option<String>,
    pub demographics: Option<String>,
    pub psychographics: Option<String>,
    pub behavior: Option<String>,
    pub need_response: Option<String>,
    pub unified: Option<String>,
}

impl SegmentFields {
    fn values(&self) -> [&Option<String>; 7] {
        [
            &self.name,
            &self.geography,
            &self.demographics,
            &self.psychographics,
            &self.behavior,
            &self.need_response,
            &self.unified,
        ]
    }

    pub fn filled(&self) -> usize {
        self.values()
            .into_iter()
            .filter(|v| v.as_deref().is_some_and(|s| !s.trim().is_empty()))
            .count()
    }
}

/// Trim every field; the name also gets inner whitespace collapsed. Returns the failing field name.
pub fn validate(input: SegmentFields) -> Result<SegmentFields, (&'static str, TextError)> {
    let long = |field: &'static str, v: Option<String>| {
        text::optional_text(v.as_deref(), FIELD_MAX_CHARS).map_err(|e| (field, e))
    };
    let name = match text::optional_text(input.name.as_deref(), NAME_MAX_CHARS) {
        Ok(Some(n)) => Some(text::name(&n, NAME_MAX_CHARS).map_err(|e| ("name", e))?),
        Ok(None) => None,
        Err(e) => return Err(("name", e)),
    };
    Ok(SegmentFields {
        name,
        geography: long("geography", input.geography)?,
        demographics: long("demographics", input.demographics)?,
        psychographics: long("psychographics", input.psychographics)?,
        behavior: long("behavior", input.behavior)?,
        need_response: long("need_response", input.need_response)?,
        unified: long("unified", input.unified)?,
    })
}

/// Key for the uniqueness of names among active segments (case-insensitive).
pub fn name_key(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// No active segment or nothing filled → not started; every active segment complete → ready; else in progress.
pub fn status(active: &[SegmentFields]) -> BlockStatus {
    if active.iter().all(|s| s.filled() == 0) {
        return BlockStatus::NotStarted;
    }
    if active.iter().all(|s| s.filled() == 7) {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

pub fn can_activate(active_count: usize) -> bool {
    active_count < MAX_ACTIVE
}

pub fn becomes_primary(active_count: usize) -> bool {
    active_count == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full(name: &str) -> SegmentFields {
        let s = |v: &str| Some(v.to_owned());
        SegmentFields {
            name: s(name),
            geography: s("Москва"),
            demographics: s("25–40"),
            psychographics: s("ценит время"),
            behavior: s("заказывает онлайн"),
            need_response: s("скорость"),
            unified: s("Городские жители, ценящие время"),
        }
    }

    /// «Сегментация · Компания»: status.
    #[test]
    fn segmentation_status() {
        assert_eq!(status(&[]), BlockStatus::NotStarted);
        assert_eq!(status(&[SegmentFields::default()]), BlockStatus::NotStarted);
        let partial = SegmentFields {
            name: Some("Частные".into()),
            ..Default::default()
        };
        assert_eq!(
            status(std::slice::from_ref(&partial)),
            BlockStatus::InProgress
        );
        assert_eq!(status(&[full("A")]), BlockStatus::Ready);
        assert_eq!(
            status(&[full("A"), SegmentFields::default()]),
            BlockStatus::InProgress,
            "every active segment must be complete"
        );
    }

    /// «Сегментация · Компания»: limits and names.
    #[test]
    fn segmentation_limits_and_names() {
        assert!(can_activate(4));
        assert!(!can_activate(5));
        assert!(becomes_primary(0) && !becomes_primary(1));
        let v = validate(SegmentFields {
            name: Some("  Частные   покупатели ".into()),
            unified: Some("  ".into()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(v.name.as_deref(), Some("Частные покупатели"));
        assert_eq!(v.unified, None);
        assert_eq!(
            name_key("Частные  Покупатели"),
            name_key("частные покупатели")
        );
        let e = validate(SegmentFields {
            name: Some("я".repeat(201)),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.0, "name");
        let e = validate(SegmentFields {
            behavior: Some("я".repeat(2001)),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.0, "behavior");
    }
}

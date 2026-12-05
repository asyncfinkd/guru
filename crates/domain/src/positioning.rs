//! Gate 0 «Позиционирование · Компания» (docs/domain/01-gates-0-2.md).

use crate::gate0::BlockStatus;
use crate::text::{self, TextError};

pub const FIELD_MAX_CHARS: usize = 2000;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Positioning {
    /// «Категория».
    pub category: Option<String>,
    /// «Ключевое отличие».
    pub key_difference: Option<String>,
    /// «Основание».
    pub basis: Option<String>,
    /// «Единая формулировка позиционирования», written by hand.
    pub unified: Option<String>,
}

/// Trim each field; empty → not set. Returns the failing field name.
pub fn validate(input: Positioning) -> Result<Positioning, (&'static str, TextError)> {
    let f = |name: &'static str, v: Option<String>| {
        text::optional_text(v.as_deref(), FIELD_MAX_CHARS).map_err(|e| (name, e))
    };
    Ok(Positioning {
        category: f("category", input.category)?,
        key_difference: f("key_difference", input.key_difference)?,
        basis: f("basis", input.basis)?,
        unified: f("unified", input.unified)?,
    })
}

/// None filled → not started; all four → ready; otherwise in progress.
pub fn status(p: &Positioning) -> BlockStatus {
    let filled = [&p.category, &p.key_difference, &p.basis, &p.unified]
        .into_iter()
        .filter(|v| v.as_deref().is_some_and(|s| !s.trim().is_empty()))
        .count();
    match filled {
        0 => BlockStatus::NotStarted,
        4 => BlockStatus::Ready,
        _ => BlockStatus::InProgress,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// «Позиционирование · Компания»: status.
    #[test]
    fn positioning_status() {
        assert_eq!(status(&Positioning::default()), BlockStatus::NotStarted);
        let some = Positioning {
            basis: Some("ручная работа".into()),
            ..Default::default()
        };
        assert_eq!(status(&some), BlockStatus::InProgress);
        let three = Positioning {
            category: Some("a".into()),
            key_difference: Some("b".into()),
            basis: Some("c".into()),
            unified: None,
        };
        assert_eq!(status(&three), BlockStatus::InProgress);
        let all = Positioning {
            unified: Some("d".into()),
            ..three
        };
        assert_eq!(status(&all), BlockStatus::Ready);
    }

    /// «Позиционирование · Компания»: text rules.
    #[test]
    fn positioning_validation() {
        let v = validate(Positioning {
            category: Some("  одежда ".into()),
            unified: Some("  ".into()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(v.category.as_deref(), Some("одежда"));
        assert_eq!(v.unified, None);
        let e = validate(Positioning {
            key_difference: Some("я".repeat(2001)),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.0, "key_difference");
    }
}

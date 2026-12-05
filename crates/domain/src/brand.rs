//! Gate 0 «Цель бренда» (docs/domain/01-gates-0-2.md).

use crate::gate0::BlockStatus;
use crate::text::{self, TextError};

pub const FIELD_MAX_CHARS: usize = 2000;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct BrandPurpose {
    /// «Функциональная цель».
    pub functional: Option<String>,
    /// «Высшая цель».
    pub higher: Option<String>,
    /// «Единая формулировка цели бренда», written by hand.
    pub unified: Option<String>,
}

/// Trim each field; empty → not set. Returns the failing field name.
pub fn validate(input: BrandPurpose) -> Result<BrandPurpose, (&'static str, TextError)> {
    let f = |name: &'static str, v: Option<String>| {
        text::optional_text(v.as_deref(), FIELD_MAX_CHARS).map_err(|e| (name, e))
    };
    Ok(BrandPurpose {
        functional: f("functional", input.functional)?,
        higher: f("higher", input.higher)?,
        unified: f("unified", input.unified)?,
    })
}

/// None filled → not started; all three → ready; otherwise in progress.
pub fn status(p: &BrandPurpose) -> BlockStatus {
    let filled = [&p.functional, &p.higher, &p.unified]
        .into_iter()
        .filter(|v| v.as_deref().is_some_and(|s| !s.trim().is_empty()))
        .count();
    match filled {
        0 => BlockStatus::NotStarted,
        3 => BlockStatus::Ready,
        _ => BlockStatus::InProgress,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// «Цель бренда»: status.
    #[test]
    fn brand_purpose_status() {
        assert_eq!(status(&BrandPurpose::default()), BlockStatus::NotStarted);
        let some = BrandPurpose {
            higher: Some("Осознанное потребление".into()),
            ..Default::default()
        };
        assert_eq!(status(&some), BlockStatus::InProgress);
        let all = BrandPurpose {
            functional: Some("a".into()),
            higher: Some("b".into()),
            unified: Some("c".into()),
        };
        assert_eq!(status(&all), BlockStatus::Ready);
    }

    /// «Цель бренда»: text rules.
    #[test]
    fn brand_purpose_validation() {
        let v = validate(BrandPurpose {
            functional: Some("  польза ".into()),
            unified: Some("   ".into()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(v.functional.as_deref(), Some("польза"));
        assert_eq!(v.unified, None);
        let e = validate(BrandPurpose {
            higher: Some("я".repeat(2001)),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.0, "higher");
    }
}

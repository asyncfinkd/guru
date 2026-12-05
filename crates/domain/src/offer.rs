//! Gate 0 «Оффер и CTA · Компания» (docs/domain/01-gates-0-2.md).

use std::collections::HashSet;

use uuid::Uuid;

use crate::gate0::BlockStatus;
use crate::text::{self, TextError};

pub const MAX_OFFERS: usize = 5;
pub const FIELD_MAX_CHARS: usize = 2000;
pub const CTA_MAX_CHARS: usize = 200;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct OfferFields {
    /// «Рациональное».
    pub rational: Option<String>,
    /// «Иррациональное».
    pub irrational: Option<String>,
    /// «Социальное».
    pub social: Option<String>,
    /// «Единый оффер компании».
    pub unified: Option<String>,
    /// «Основной CTA».
    pub cta_primary: Option<String>,
    /// «Вторичный CTA».
    pub cta_secondary: Option<String>,
    /// «Альтернативный CTA».
    pub cta_alternative: Option<String>,
}

/// An offer as the status rule sees it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Offer {
    pub segment_id: Option<Uuid>,
    pub fields: OfferFields,
}

fn filled(v: &Option<String>) -> bool {
    v.as_deref().is_some_and(|s| !s.trim().is_empty())
}

/// Trim every field; empty → not set. Returns the failing field name.
pub fn validate(input: OfferFields) -> Result<OfferFields, (&'static str, TextError)> {
    let f = |name: &'static str, v: Option<String>, max: usize| {
        text::optional_text(v.as_deref(), max).map_err(|e| (name, e))
    };
    Ok(OfferFields {
        rational: f("rational", input.rational, FIELD_MAX_CHARS)?,
        irrational: f("irrational", input.irrational, FIELD_MAX_CHARS)?,
        social: f("social", input.social, FIELD_MAX_CHARS)?,
        unified: f("unified", input.unified, FIELD_MAX_CHARS)?,
        cta_primary: f("cta_primary", input.cta_primary, CTA_MAX_CHARS)?,
        cta_secondary: f("cta_secondary", input.cta_secondary, CTA_MAX_CHARS)?,
        cta_alternative: f("cta_alternative", input.cta_alternative, CTA_MAX_CHARS)?,
    })
}

/// «+ Добавить оффер» is allowed below five offers.
pub fn can_add(count: usize) -> bool {
    count < MAX_OFFERS
}

pub fn touched(o: &Offer) -> bool {
    let f = &o.fields;
    o.segment_id.is_some()
        || [
            &f.rational,
            &f.irrational,
            &f.social,
            &f.unified,
            &f.cta_primary,
            &f.cta_secondary,
            &f.cta_alternative,
        ]
        .into_iter()
        .any(filled)
}

pub fn complete(o: &Offer, active_segments: &HashSet<Uuid>) -> bool {
    let f = &o.fields;
    [
        &f.rational,
        &f.irrational,
        &f.social,
        &f.unified,
        &f.cta_primary,
    ]
    .into_iter()
    .all(filled)
        && o.segment_id.is_some_and(|s| active_segments.contains(&s))
}

/// Nothing touched → not started; every offer complete with an active segment → ready; else in progress.
pub fn status(offers: &[Offer], active_segments: &HashSet<Uuid>) -> BlockStatus {
    if !offers.iter().any(touched) {
        BlockStatus::NotStarted
    } else if offers.iter().all(|o| complete(o, active_segments)) {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full(segment: Uuid) -> Offer {
        let s = |v: &str| Some(v.to_string());
        Offer {
            segment_id: Some(segment),
            fields: OfferFields {
                rational: s("доставка"),
                irrational: s("уверенность"),
                social: s("отзывы"),
                unified: s("оффер"),
                cta_primary: s("Купить"),
                cta_secondary: None,
                cta_alternative: None,
            },
        }
    }

    /// «Оффер и CTA · Компания»: status.
    #[test]
    fn offer_status() {
        let seg = Uuid::now_v7();
        let active: HashSet<Uuid> = [seg].into();
        assert_eq!(status(&[], &active), BlockStatus::NotStarted);
        assert_eq!(
            status(&[Offer::default()], &active),
            BlockStatus::NotStarted
        );
        assert_eq!(status(&[full(seg)], &active), BlockStatus::Ready);
        // Every offer must be complete.
        assert_eq!(
            status(&[full(seg), Offer::default()], &active),
            BlockStatus::InProgress
        );
        // Linking a segment alone counts as touched.
        let linked = Offer {
            segment_id: Some(seg),
            ..Default::default()
        };
        assert_eq!(status(&[linked], &active), BlockStatus::InProgress);
        // The segment must be active.
        assert_eq!(
            status(&[full(seg)], &HashSet::new()),
            BlockStatus::InProgress
        );
        // The primary CTA is required; the others are not.
        let mut no_cta = full(seg);
        no_cta.fields.cta_primary = None;
        assert_eq!(status(&[no_cta], &active), BlockStatus::InProgress);
    }

    /// «Оффер и CTA · Компания»: limits and text rules.
    #[test]
    fn offer_limits_and_validation() {
        assert!(can_add(4));
        assert!(!can_add(5));
        let v = validate(OfferFields {
            cta_primary: Some(" Купить ".into()),
            social: Some(" ".into()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(v.cta_primary.as_deref(), Some("Купить"));
        assert_eq!(v.social, None);
        let e = validate(OfferFields {
            cta_secondary: Some("я".repeat(201)),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.0, "cta_secondary");
        let e = validate(OfferFields {
            unified: Some("я".repeat(2001)),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.0, "unified");
    }
}

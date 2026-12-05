//! «Стратегическая основа · Компания»: the read-only summary at the top of Gate 0 (and Gate 1) of the seven company
//! strategy blocks. docs/domain/01-gates-0-2.md «Стратегическая основа · Компания».

use std::collections::HashSet;

use uuid::Uuid;

use crate::gate0::BlockStatus;
use crate::offer::Offer;

/// One summary row: complete → «Готово»; anything entered → «В работе»; else «Не начато».
pub fn row_status(touched: bool, complete: bool) -> BlockStatus {
    if complete {
        BlockStatus::Ready
    } else if touched {
        BlockStatus::InProgress
    } else {
        BlockStatus::NotStarted
    }
}

fn filled(v: &Option<String>) -> bool {
    v.as_deref().is_some_and(|s| !s.trim().is_empty())
}

/// The summary badge. Ready once there is an active segment and an offer with a wording and a primary CTA linked
/// to an active segment (the Segment → Offer → CTA minimum). Otherwise in progress when any of brand purpose,
/// segmentation, positioning, offers or the goal has started or any keyword phrase exists (the USP does not count).
pub fn status(
    active_segments: &HashSet<Uuid>,
    offers: &[Offer],
    others: &[BlockStatus],
    keyword_count: usize,
) -> BlockStatus {
    let linked = offers.iter().any(|o| {
        filled(&o.fields.unified)
            && filled(&o.fields.cta_primary)
            && o.segment_id.is_some_and(|s| active_segments.contains(&s))
    });
    if !active_segments.is_empty() && linked {
        BlockStatus::Ready
    } else if keyword_count > 0 || others.iter().any(|s| *s != BlockStatus::NotStarted) {
        BlockStatus::InProgress
    } else {
        BlockStatus::NotStarted
    }
}

/// Where an offer sorts: linked to the primary segment, to another active one, to none / an archived one.
pub fn offer_rank(segment_id: Option<Uuid>, primary: Option<Uuid>, active: &HashSet<Uuid>) -> u8 {
    match segment_id {
        Some(s) if Some(s) == primary => 0,
        Some(s) if active.contains(&s) => 1,
        _ => 2,
    }
}

/// «1 ключевое слово», «2 ключевых слова», «5 ключевых слов».
pub fn keyword_count_label(n: usize) -> String {
    match n {
        1 => "1 ключевое слово".to_owned(),
        2..=4 => format!("{n} ключевых слова"),
        _ => format!("{n} ключевых слов"),
    }
}

/// «Стратегическая основа · Продукт/Услуга» → «Поисковый интент»: the badge without «+N» (empty for «—»), the
/// secondary intents unless it needs checking, and whether it is complete (confidence ≥ 60 with a primary intent).
pub fn product_intent(d: &crate::intent::Detected) -> (String, Vec<crate::intent::Intent>, bool) {
    let label = d.label();
    let primary = match label.as_str() {
        "—" => String::new(),
        l => l.split(" +").next().unwrap_or(l).to_owned(),
    };
    let secondary = if primary.is_empty() || primary == "Требует проверки" {
        Vec::new()
    } else {
        d.secondary.clone()
    };
    (
        primary,
        secondary,
        d.primary.is_some() && d.confidence >= 60,
    )
}

/// A company segment's display name: its name, else «Основной сегмент» / «Дополнительный сегмент N»
/// (`n` = its place among the additional ones, from 1).
pub fn segment_display_name(name: &str, primary: bool, n: usize) -> String {
    let name = name.trim();
    if !name.is_empty() {
        name.to_owned()
    } else if primary {
        "Основной сегмент".to_owned()
    } else {
        format!("Дополнительный сегмент {n}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::offer::OfferFields;

    /// «Стратегическая основа · Компания»: status.
    #[test]
    fn strategic_foundation_status() {
        let seg = Uuid::from_u128(1);
        let active: HashSet<Uuid> = [seg].into();
        let none: HashSet<Uuid> = HashSet::new();
        assert_eq!(
            status(&none, &[], &[BlockStatus::NotStarted], 0),
            BlockStatus::NotStarted
        );
        assert_eq!(
            status(&none, &[], &[BlockStatus::NotStarted], 2),
            BlockStatus::InProgress
        );
        assert_eq!(
            status(&none, &[], &[BlockStatus::InProgress], 0),
            BlockStatus::InProgress
        );
        let mut offer = Offer {
            segment_id: Some(seg),
            fields: OfferFields {
                unified: Some("Пицца за 30 минут".into()),
                cta_primary: Some("Заказать".into()),
                ..Default::default()
            },
        };
        assert_eq!(
            status(&active, &[offer.clone()], &[], 0),
            BlockStatus::Ready
        );
        offer.fields.cta_primary = Some("  ".into());
        assert_eq!(status(&active, &[offer], &[], 0), BlockStatus::NotStarted);
        assert_eq!(row_status(true, false), BlockStatus::InProgress);
        assert_eq!(row_status(false, false), BlockStatus::NotStarted);
    }

    /// «Стратегическая основа · Компания»: offers order and keyword count.
    #[test]
    fn strategic_foundation_labels() {
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let active: HashSet<Uuid> = [a, b].into();
        assert_eq!(offer_rank(Some(a), Some(a), &active), 0);
        assert_eq!(offer_rank(Some(b), Some(a), &active), 1);
        assert_eq!(offer_rank(Some(Uuid::from_u128(3)), Some(a), &active), 2);
        assert_eq!(offer_rank(None, Some(a), &active), 2);
        assert_eq!(keyword_count_label(0), "0 ключевых слов");
        assert_eq!(keyword_count_label(1), "1 ключевое слово");
        assert_eq!(keyword_count_label(3), "3 ключевых слова");
        assert_eq!(keyword_count_label(11), "11 ключевых слов");
    }

    /// «Стратегическая основа · Продукт/Услуга»: intent row and segment names.
    #[test]
    fn product_foundation_intent_and_segment_names() {
        use crate::intent::{Detected, Intent};
        let d = |primary, secondary: Vec<Intent>, confidence| Detected {
            primary,
            secondary,
            confidence,
            rationale: "",
            manual: false,
        };
        let commercial = Some(Intent::ALL[0]);
        let other = Intent::ALL[1];
        let (value, secondary, complete) = product_intent(&d(commercial, vec![other], 80));
        assert_eq!(value, Intent::ALL[0].label());
        assert_eq!((secondary, complete), (vec![other], true));
        let (value, secondary, complete) = product_intent(&d(commercial, vec![other], 40));
        assert_eq!(
            (value.as_str(), secondary.len(), complete),
            ("Требует проверки", 0, false)
        );
        assert_eq!(product_intent(&d(None, vec![], 0)).0, "");
        assert_eq!(segment_display_name(" Мамы ", false, 2), "Мамы");
        assert_eq!(segment_display_name("", true, 0), "Основной сегмент");
        assert_eq!(
            segment_display_name("", false, 2),
            "Дополнительный сегмент 2"
        );
    }
}

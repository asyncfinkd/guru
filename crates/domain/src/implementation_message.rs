//! Gate 3 «Реализация» · «Что мы доносим до клиента» (docs/domain/02-gates-3-5.md
//! «Что мы доносим до клиента · Компания» and «… · Продукт/Услуга»): three 5A stages, each with three variant slots;
//! one variant per stage is chosen. The block status and «Выбрано N из 3» follow the choices. The company and every
//! product of the catalog each have their own message.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::gate0::BlockStatus;

/// Whose message it is: the company's or one catalog product's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Company,
    Product(Uuid),
}

impl Scope {
    /// The stored scope: `company` or `product:<uuid>`.
    pub fn key(self) -> String {
        match self {
            Scope::Company => "company".to_owned(),
            Scope::Product(id) => format!("product:{id}"),
        }
    }
}

/// A stage of the message, in display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MessageStage)]
pub enum Stage {
    /// Этап 01 «Знакомство».
    Discover,
    /// Этап 02 «Выбор».
    Consider,
    /// Этап 03 «Удержание».
    Return,
}

impl Stage {
    pub const ALL: [Stage; 3] = [Stage::Discover, Stage::Consider, Stage::Return];

    pub fn key(self) -> &'static str {
        match self {
            Stage::Discover => "discover",
            Stage::Consider => "consider",
            Stage::Return => "return",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|stage| stage.key() == s)
    }
}

/// Variant slots per stage («01 · …», «02 · …», «03 · …»).
pub const VARIANTS: usize = 3;
/// The editor's limit («0 / 240»).
pub const TEXT_MAX: usize = 240;
/// A card shows the text cut to this many characters.
pub const CARD_MAX: usize = 110;

/// The saved variants of one stage and the chosen one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StageRecord {
    /// Empty text = «Формулировка пока не задана».
    pub variants: [String; VARIANTS],
    pub selected: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum MessageError {
    #[error("unknown variant")]
    UnknownVariant,
    #[error("the variant text is empty")]
    Empty,
    #[error("the variant text is longer than 240 characters")]
    TooLong,
    #[error("a variant without text cannot be chosen")]
    NothingToChoose,
}

/// «Применить вариант»: the trimmed text replaces the slot; the choice of the stage is kept.
/// `Ok(None)` when nothing changes.
pub fn apply_text(
    record: &StageRecord,
    index: usize,
    text: &str,
) -> Result<Option<StageRecord>, MessageError> {
    if index >= VARIANTS {
        return Err(MessageError::UnknownVariant);
    }
    let text = text.trim();
    if text.is_empty() {
        return Err(MessageError::Empty);
    }
    if text.chars().count() > TEXT_MAX {
        return Err(MessageError::TooLong);
    }
    if record.variants[index] == text {
        return Ok(None);
    }
    let mut next = record.clone();
    next.variants[index] = text.to_owned();
    Ok(Some(next))
}

/// «Выбрать» / «Снять выбор»: `Some(index)` chooses a variant with text, `None` clears the choice.
pub fn choose(record: &StageRecord, index: Option<usize>) -> Result<StageRecord, MessageError> {
    if let Some(i) = index {
        let text = record.variants.get(i).ok_or(MessageError::UnknownVariant)?;
        if text.is_empty() {
            return Err(MessageError::NothingToChoose);
        }
    }
    Ok(StageRecord {
        selected: index,
        ..record.clone()
    })
}

/// The pill text: «Черновик» before any choice, «Выбрано» after.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MessageLabel)]
pub enum Label {
    Draft,
    Chosen,
}

/// The number of stages with a chosen variant («Выбрано N из 3»).
pub fn chosen(records: &[StageRecord]) -> usize {
    records
        .iter()
        .filter(|r| r.selected.is_some_and(|i| !r.variants[i].is_empty()))
        .count()
}

/// Block status: no choice → not started «Черновик»; every stage chosen → ready «Выбрано»; else in progress.
pub fn status(records: &[StageRecord]) -> (BlockStatus, Label) {
    match chosen(records) {
        0 => (BlockStatus::NotStarted, Label::Draft),
        n if n == Stage::ALL.len() => (BlockStatus::Ready, Label::Chosen),
        _ => (BlockStatus::InProgress, Label::Chosen),
    }
}

/// The text of a card: whitespace collapsed, cut at a word boundary past half the limit, «…» appended.
pub fn excerpt(text: &str, limit: usize) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() <= limit {
        return text;
    }
    let prefix: String = text.chars().take(limit).collect();
    let cut = match prefix.rfind(' ') {
        Some(b) if prefix[..b].chars().count() > limit / 2 => &prefix[..b],
        _ => prefix.as_str(),
    };
    format!("{cut}…")
}

/// A company offer as the message sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfferLink {
    /// The offer has its unified wording.
    pub has_text: bool,
    /// `None`: not tied to a segment. `Some(ok)`: tied to a segment, `ok` when it is active and described.
    pub segment: Option<bool>,
}

/// «Для генерации нужен актуальный оффер …» is shown until a company offer with text exists whose segment
/// (when it names one) is active and described. For a product: one of its own offers with text (product offers
/// name no segment, so `segment` is `None`).
pub fn has_current_offer(offers: &[OfferLink]) -> bool {
    offers
        .iter()
        .any(|o| o.has_text && o.segment.unwrap_or(true))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(texts: [&str; 3], selected: Option<usize>) -> StageRecord {
        StageRecord {
            variants: texts.map(str::to_owned),
            selected,
        }
    }

    #[test]
    fn message_company_variant_text_is_trimmed_and_limited() {
        let r = StageRecord::default();
        let next = apply_text(&r, 1, "  Пицца за 30 минут ").unwrap().unwrap();
        assert_eq!(next.variants[1], "Пицца за 30 минут");
        assert_eq!(apply_text(&next, 1, "Пицца за 30 минут"), Ok(None));
        assert_eq!(apply_text(&r, 0, "   "), Err(MessageError::Empty));
        assert_eq!(apply_text(&r, 3, "x"), Err(MessageError::UnknownVariant));
        assert_eq!(
            apply_text(&r, 0, &"я".repeat(240)).map(|n| n.is_some()),
            Ok(true)
        );
        assert_eq!(
            apply_text(&r, 0, &"я".repeat(241)),
            Err(MessageError::TooLong)
        );
    }

    #[test]
    fn message_company_edit_keeps_the_choice() {
        let r = record(["a", "b", ""], Some(1));
        let next = apply_text(&r, 1, "b2").unwrap().unwrap();
        assert_eq!(next.selected, Some(1));
        assert_eq!(next.variants[1], "b2");
    }

    #[test]
    fn message_company_choose_needs_text() {
        let r = record(["a", "", ""], None);
        assert_eq!(choose(&r, Some(0)).unwrap().selected, Some(0));
        assert_eq!(choose(&r, Some(1)), Err(MessageError::NothingToChoose));
        assert_eq!(choose(&r, Some(5)), Err(MessageError::UnknownVariant));
        assert_eq!(
            choose(&record(["a", "", ""], Some(0)), None)
                .unwrap()
                .selected,
            None
        );
    }

    #[test]
    fn message_company_status_and_count() {
        let empty = vec![StageRecord::default(); 3];
        assert_eq!(status(&empty), (BlockStatus::NotStarted, Label::Draft));
        // Variants without a choice are still «Черновик».
        let typed = vec![
            record(["a", "", ""], None),
            StageRecord::default(),
            StageRecord::default(),
        ];
        assert_eq!(status(&typed), (BlockStatus::NotStarted, Label::Draft));
        let one = vec![
            record(["a", "", ""], Some(0)),
            StageRecord::default(),
            StageRecord::default(),
        ];
        assert_eq!(chosen(&one), 1);
        assert_eq!(status(&one), (BlockStatus::InProgress, Label::Chosen));
        let all = vec![record(["a", "", ""], Some(0)); 3];
        assert_eq!(chosen(&all), 3);
        assert_eq!(status(&all), (BlockStatus::Ready, Label::Chosen));
    }

    #[test]
    fn message_company_card_excerpt() {
        assert_eq!(excerpt("  a \n b  ", 110), "a b");
        let long = format!("{} {}", "слово".repeat(15), "хвост ".repeat(10));
        let cut = excerpt(&long, CARD_MAX);
        assert!(cut.ends_with('…'));
        assert!(cut.chars().count() <= CARD_MAX + 1);
        assert!(!cut.contains("  "));
        // No space past half the limit: a hard cut.
        let solid = "я".repeat(120);
        assert_eq!(excerpt(&solid, CARD_MAX), format!("{}…", "я".repeat(110)));
    }

    #[test]
    fn message_product_scope_key() {
        let id = Uuid::nil();
        assert_eq!(Scope::Company.key(), "company");
        assert_eq!(
            Scope::Product(id).key(),
            "product:00000000-0000-0000-0000-000000000000"
        );
    }

    #[test]
    fn message_product_current_offer() {
        let product = |text: bool| OfferLink {
            has_text: text,
            segment: None,
        };
        assert!(!has_current_offer(&[]));
        assert!(!has_current_offer(&[product(false)]));
        assert!(has_current_offer(&[product(false), product(true)]));
    }

    #[test]
    fn message_company_current_offer() {
        let ok = OfferLink {
            has_text: true,
            segment: None,
        };
        assert!(!has_current_offer(&[]));
        assert!(has_current_offer(&[ok]));
        assert!(!has_current_offer(&[OfferLink {
            has_text: false,
            segment: None
        }]));
        assert!(!has_current_offer(&[OfferLink {
            has_text: true,
            segment: Some(false)
        }]));
        assert!(has_current_offer(&[OfferLink {
            has_text: true,
            segment: Some(true)
        }]));
    }
}

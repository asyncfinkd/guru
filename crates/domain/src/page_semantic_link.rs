//! Gate 1 «Семантика страницы» of a product's page («Карточка товара», «Страница услуги») ← «Семантика и спрос»:
//! a page query picked from the product's evaluated phrase, and why a picked one is no longer recommended.
//! docs/domain/01-gates-0-2.md «Семантика страницы · выбор из «Семантики и спроса»».
//!
//! The phrase's text, relevance and JTBD stay in «Семантика и спрос»; a link only records which row of the page's own
//! product was picked (the row key — the normalised phrase that identifies a «Семантика и спрос» row within its
//! product, as Gate 3 groups and relevance use it) and the relevance it had then.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::comparison::Relevance;
use crate::keyword::normalize;
use crate::site_audit_semantics::unique;

/// A query of the page picked from «Семантика и спрос».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SemanticLink)]
pub struct Link {
    /// The product whose «Семантика и спрос» row was picked (always the page's own product).
    pub product_id: Uuid,
    /// The row's relevance when it was picked.
    pub relevance: Relevance,
}

/// Saved links by the query's normalised text (= the source row key).
pub type LinksByKey = BTreeMap<String, Link>;

/// How «Семантика страницы» offers a phrase of «Семантика и спрос».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    /// «Высокая»: offered by default.
    Recommended,
    /// «Средняя»: offered only when the user asks to see it.
    OnRequest,
    /// «Низкая» or «Не оценено»: never offered.
    NotOffered,
}

/// docs «выбор из «Семантики и спроса»»: only the relevance decides (not frequency, page text or JTBD).
pub fn offer(relevance: Option<Relevance>) -> Offer {
    match relevance {
        Some(Relevance::High) => Offer::Recommended,
        Some(Relevance::Medium) => Offer::OnRequest,
        Some(Relevance::Low) | None => Offer::NotOffered,
    }
}

fn rank(relevance: Relevance) -> u8 {
    match relevance {
        Relevance::High => 3,
        Relevance::Medium => 2,
        Relevance::Low => 1,
    }
}

/// A picked query against its source today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SemanticLinkStatus)]
pub enum LinkStatus {
    /// The source is there and rated as when picked (or higher).
    Current,
    /// Still offered, but rated lower than when picked («Высокая» → «Средняя»).
    RatingDropped,
    /// Rated «Низкая» or no longer rated.
    NotRecommended,
    /// The phrase is no longer in «Семантика и спрос» (apart from this page itself).
    SourceMissing,
}

/// `source`: the source row's relevance today, `None` when the row is gone.
pub fn status(link: &Link, source: Option<Option<Relevance>>) -> LinkStatus {
    let Some(relevance) = source else {
        return LinkStatus::SourceMissing;
    };
    match relevance {
        _ if offer(relevance) == Offer::NotOffered => LinkStatus::NotRecommended,
        Some(r) if rank(r) < rank(link.relevance) => LinkStatus::RatingDropped,
        _ => LinkStatus::Current,
    }
}

/// A link lives while its query is on the page: links of removed or retyped queries go.
pub fn retain(links: &LinksByKey, keywords: &[String]) -> LinksByKey {
    let keys: HashSet<String> = keywords.iter().map(|v| normalize(v)).collect();
    links
        .iter()
        .filter(|(k, _)| keys.contains(*k))
        .map(|(k, l)| (k.clone(), l.clone()))
        .collect()
}

/// What a pick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picked {
    /// The phrase was added to the page.
    Added,
    /// The page already had the query typed by hand: its text and metrics stay, the link is recorded.
    Linked,
    /// Already picked for this page: nothing changes (no duplicate).
    Already,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PickError {
    #[error("Фразы с оценкой «Низкая» или без оценки не предлагаются для страницы.")]
    NotOffered,
    #[error("Фраза пуста.")]
    Empty,
}

/// A source row of the page's product to pick.
#[derive(Debug, Clone, Copy)]
pub struct Source<'a> {
    pub product_id: Uuid,
    /// The «Семантика и спрос» row key.
    pub key: &'a str,
    pub phrase: &'a str,
    pub relevance: Option<Relevance>,
}

/// Picks `source` for the page: the list (the phrase appended when absent) and the links.
pub fn pick(
    keywords: &[String],
    links: &LinksByKey,
    source: Source<'_>,
) -> Result<(Vec<String>, LinksByKey, Picked), PickError> {
    let key = normalize(source.key);
    if key.is_empty() || normalize(source.phrase) != key {
        return Err(PickError::Empty);
    }
    let Some(relevance) = source
        .relevance
        .filter(|_| offer(source.relevance) != Offer::NotOffered)
    else {
        return Err(PickError::NotOffered);
    };
    let on_page = keywords.iter().any(|v| normalize(v) == key);
    if on_page && links.contains_key(&key) {
        return Ok((keywords.to_vec(), links.clone(), Picked::Already));
    }
    let values = if on_page {
        keywords.to_vec()
    } else {
        unique(keywords.iter().map(String::as_str).chain([source.phrase]))
    };
    let mut links = retain(links, &values);
    links.insert(
        key,
        Link {
            product_id: source.product_id,
            relevance,
        },
    );
    Ok((
        values,
        links,
        if on_page {
            Picked::Linked
        } else {
            Picked::Added
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn product() -> Uuid {
        Uuid::from_u128(1)
    }

    fn src<'a>(phrase: &'a str, relevance: Option<Relevance>) -> Source<'a> {
        Source {
            product_id: product(),
            key: phrase,
            phrase,
            relevance,
        }
    }

    fn list(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| (*v).to_owned()).collect()
    }

    /// docs «Семантика страницы · выбор из «Семантики и спроса»»: «Высокая» by default, «Средняя» on request,
    /// «Низкая» and «Не оценено» never.
    #[test]
    fn semantics_pick_offer_by_relevance_only() {
        assert_eq!(offer(Some(Relevance::High)), Offer::Recommended);
        assert_eq!(offer(Some(Relevance::Medium)), Offer::OnRequest);
        assert_eq!(offer(Some(Relevance::Low)), Offer::NotOffered);
        assert_eq!(offer(None), Offer::NotOffered);
    }

    /// docs «выбор из «Семантики и спроса»»: a pick appends the phrase once; picking again changes nothing.
    #[test]
    fn semantics_pick_adds_once() {
        let (values, links, picked) = pick(
            &list(&["пицца"]),
            &LinksByKey::new(),
            src("текстильная коза", Some(Relevance::High)),
        )
        .unwrap();
        assert_eq!(picked, Picked::Added);
        assert_eq!(values, list(&["пицца", "текстильная коза"]));
        assert_eq!(links["текстильная коза"].relevance, Relevance::High);
        let (again, links2, picked) = pick(
            &values,
            &links,
            src("текстильная коза", Some(Relevance::High)),
        )
        .unwrap();
        assert_eq!(picked, Picked::Already);
        assert_eq!(again, values);
        assert_eq!(links2, links);
    }

    /// docs «выбор из «Семантики и спроса»»: a query typed by hand keeps its text; only the link is recorded.
    #[test]
    fn semantics_pick_keeps_manual_query() {
        let (values, links, picked) = pick(
            &list(&["Текстильная  Коза"]),
            &LinksByKey::new(),
            src("текстильная коза", Some(Relevance::Medium)),
        )
        .unwrap();
        assert_eq!(picked, Picked::Linked);
        assert_eq!(values, list(&["Текстильная  Коза"]));
        assert_eq!(links["текстильная коза"].relevance, Relevance::Medium);
    }

    /// docs «выбор из «Семантики и спроса»»: low and unrated phrases cannot be picked.
    #[test]
    fn semantics_pick_refuses_low_and_unrated() {
        for r in [Some(Relevance::Low), None] {
            assert_eq!(
                pick(&[], &LinksByKey::new(), src("купить подвеску коза", r)).unwrap_err(),
                PickError::NotOffered
            );
        }
    }

    /// docs «выбор из «Семантики и спроса»»: why a picked query is no longer recommended.
    #[test]
    fn semantics_pick_link_status() {
        let high = Link {
            product_id: product(),
            relevance: Relevance::High,
        };
        let medium = Link {
            relevance: Relevance::Medium,
            ..high.clone()
        };
        assert_eq!(
            status(&high, Some(Some(Relevance::High))),
            LinkStatus::Current
        );
        assert_eq!(
            status(&high, Some(Some(Relevance::Medium))),
            LinkStatus::RatingDropped
        );
        assert_eq!(
            status(&medium, Some(Some(Relevance::Medium))),
            LinkStatus::Current
        );
        assert_eq!(
            status(&medium, Some(Some(Relevance::High))),
            LinkStatus::Current
        );
        assert_eq!(
            status(&high, Some(Some(Relevance::Low))),
            LinkStatus::NotRecommended
        );
        assert_eq!(status(&high, Some(None)), LinkStatus::NotRecommended);
        assert_eq!(status(&high, None), LinkStatus::SourceMissing);
    }

    /// docs «выбор из «Семантики и спроса»»: a link lives while its query is on the page.
    #[test]
    fn semantics_pick_link_follows_query() {
        let (values, links, _) = pick(
            &list(&["пицца"]),
            &LinksByKey::new(),
            src("текстильная коза", Some(Relevance::High)),
        )
        .unwrap();
        assert_eq!(retain(&links, &values).len(), 1);
        assert!(retain(&links, &list(&["пицца"])).is_empty());
        assert!(retain(&links, &list(&["текстильная козочка"])).is_empty());
    }
}

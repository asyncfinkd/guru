//! What the editors of the company's ad groups offer to choose. Port of the
//! plain parts of `company-search.tsx` and `company-rsya.tsx`.

use guru_contracts::{
    CompanyRsya, CompanySearchGroup, CompanySearchIntent, CompanySearchMove, CompanySearchPhrase,
    Relevance, Uuid,
};

pub const fn usable(phrase: &CompanySearchPhrase) -> bool {
    matches!(phrase.relevance, Some(Relevance::High | Relevance::Medium))
}

/// A phrase that can be chosen, with the group it would be moved from.
#[derive(Clone, PartialEq)]
pub struct Choice {
    pub phrase: CompanySearchPhrase,
    pub source: Option<(Uuid, i64, usize)>,
}

pub fn choices(intent: &CompanySearchIntent, saved: Option<&CompanySearchGroup>) -> Vec<Choice> {
    let plain = |phrase: &CompanySearchPhrase| Choice {
        phrase: phrase.clone(),
        source: None,
    };
    let own = saved
        .map(|group| group.phrases.as_slice())
        .unwrap_or_default();
    let mut all: Vec<Choice> = own.iter().map(plain).collect();
    let free = intent.candidates.iter();
    let free = free.filter(|phrase| !own.iter().any(|of| of.key == phrase.key));
    all.extend(free.map(plain));
    for (at, source) in intent.groups.iter().enumerate() {
        if saved.is_some_and(|group| group.id == source.id) {
            continue;
        }
        let phrases = source.phrases.iter().filter(|phrase| usable(phrase));
        all.extend(phrases.map(|phrase| Choice {
            phrase: phrase.clone(),
            source: Some((source.id, source.version, at + 1)),
        }));
    }
    all
}

/// What the chosen phrases take from other groups.
pub fn moves(chosen: &[Choice]) -> Vec<CompanySearchMove> {
    let mut moves: Vec<CompanySearchMove> = Vec::new();
    for choice in chosen {
        let Some((group, version, _)) = choice.source else {
            continue;
        };
        let key = choice.phrase.key.clone();
        match moves.iter_mut().find(|of| of.group == group) {
            Some(of) => of.phrase_keys.push(key),
            None => moves.push(CompanySearchMove {
                group,
                phrase_keys: vec![key],
                version,
            }),
        }
    }
    moves
}

/// The offers of the chosen segment, or those without one.
pub fn offers(data: &CompanyRsya, segment: &str) -> Vec<(Uuid, String)> {
    let of = |own: Option<Uuid>| {
        let all = data
            .offers
            .iter()
            .filter(move |offer| offer.segment_id == own);
        all.map(|offer| (offer.id, offer.text.clone()))
            .collect::<Vec<_>>()
    };
    let own = segment.parse().ok().map(|id| of(Some(id)));
    own.filter(|own| !own.is_empty())
        .unwrap_or_else(|| of(None))
}

#[cfg(test)]
mod tests {
    use guru_contracts::{CompanyRsyaOffer, Intent};

    use super::*;

    #[test]
    fn a_segment_without_an_offer_of_its_own_gets_the_common_ones() {
        let (own, other) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let offer = |id, segment_id, text: &str| CompanyRsyaOffer {
            id: Uuid::from_u128(id),
            segment_id,
            text: text.into(),
        };
        let data = CompanyRsya {
            competitor_domains: vec![],
            groups: vec![],
            offers: vec![offer(3, Some(own), "Own"), offer(4, None, "Common")],
            pages: vec![],
            segments: vec![],
        };
        let texts = |segment: &str| {
            let all = offers(&data, segment).into_iter();
            all.map(|(_, text)| text).collect::<Vec<_>>()
        };
        assert_eq!(texts(&own.to_string()), ["Own"]);
        assert_eq!(texts(&other.to_string()), ["Common"]);
        assert_eq!(texts(""), ["Common"]);
    }

    #[test]
    fn a_phrase_can_come_from_the_group_the_free_ones_or_another_group() {
        let phrase = |key: &str, relevance| CompanySearchPhrase {
            frequency: None,
            key: key.into(),
            relevance,
            text: key.into(),
        };
        let group = |id, phrases| CompanySearchGroup {
            forecast: None,
            id: Uuid::from_u128(id),
            phrases,
            version: 7,
        };
        let own = group(1, vec![phrase("a", None)]);
        let high = Some(Relevance::High);
        let other = group(2, vec![phrase("b", high), phrase("c", None)]);
        let intent = CompanySearchIntent {
            candidates: vec![phrase("a", high), phrase("d", high)],
            groups: vec![own.clone(), other],
            intent: Intent::Commercial,
            unavailable: None,
        };
        let all = choices(&intent, Some(&own));
        let keys: Vec<_> = all.iter().map(|of| of.phrase.key.as_str()).collect();
        assert_eq!(keys, ["a", "d", "b"]);
        assert_eq!(all[2].source, Some((Uuid::from_u128(2), 7, 2)));
        let moves = moves(&all);
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].phrase_keys, ["b"]);
        assert_eq!(moves[0].version, 7);
    }
}

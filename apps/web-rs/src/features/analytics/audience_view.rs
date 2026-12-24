//! Row projections of «Целевая аудитория · Компания»
//! (docs/domain/01-gates-0-2.md, «Zones and rows», «Approving the offer and
//! CTAs»). Port of `analytics/audience-view.ts`. Pure, no IO.

use std::collections::HashSet;

use guru_contracts::{OfferVersion, OfferWording};

use crate::forms::serial_save::{js_space, js_trim};

/// Items of a text: split by line breaks and «;»; «Хотят» items are de-duplicated.
pub fn items(value: &str, field: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    value
        .split(['\n', ';'])
        .map(js_trim)
        .filter(|part| !part.is_empty())
        .filter(|part| {
            field != "jtbd" || {
                let words: Vec<&str> = part.split(js_space).filter(|w| !w.is_empty()).collect();
                seen.insert(words.join(" ").to_lowercase())
            }
        })
        .map(str::to_owned)
        .collect()
}

/// What the collapsed row shows and what is left for «· ещё N».
pub fn preview(list: &[String], field: &str) -> (String, Vec<String>) {
    let shown = if field == "criteria" { 3 } else { 1 };
    let shown = shown.min(list.len());
    (list[..shown].join(" · "), list[shown..].to_vec())
}

/// One version of an offer wording with the value it replaced.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryEntry {
    pub version: OfferVersion,
    pub current: bool,
    pub before: Option<String>,
}

/// Versions of one wording, newest first.
pub fn history(versions: &[OfferVersion], field: OfferWording) -> Vec<HistoryEntry> {
    let own: Vec<&OfferVersion> = versions.iter().filter(|v| v.field == field).collect();
    let mut entries: Vec<HistoryEntry> = own
        .iter()
        .enumerate()
        .map(|(i, v)| HistoryEntry {
            version: (*v).clone(),
            current: i == own.len() - 1,
            before: (i > 0).then(|| own[i - 1].value.clone()),
        })
        .collect();
    entries.reverse();
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn list(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn splits_by_lines_and_semicolons_de_duplicating_only_wishes() {
        assert_eq!(
            items("подарок\n Подарок ; сюрприз;", "jtbd"),
            list(&["подарок", "сюрприз"])
        );
        assert_eq!(items("цена\r\nцена", "criteria"), list(&["цена", "цена"]));
        assert_eq!(items("свой  дом;свой дом", "jtbd"), list(&["свой  дом"]));
        assert!(items("  ", "problem").is_empty());
    }

    #[test]
    fn previews_the_first_item_and_three_criteria() {
        assert_eq!(
            preview(&list(&["a", "b", "c", "d"]), "criteria"),
            ("a · b · c".to_owned(), list(&["d"]))
        );
        assert_eq!(
            preview(&list(&["a", "b"]), "jtbd"),
            ("a".to_owned(), list(&["b"]))
        );
        assert_eq!(preview(&[], "jtbd"), (String::new(), Vec::new()));
    }

    #[test]
    fn lists_one_wording_newest_first_with_the_value_it_replaced() {
        let version = |field: &str, value: &str| -> OfferVersion {
            serde_json::from_value(json!({
                "field": field, "value": value, "approved_at": "2026-12-05T10:00:00Z",
                "origin": "gate0", "rational": "", "irrational": "", "social": "",
                "jtbd": "", "problem": "", "criteria": "", "objections": "",
            }))
            .expect("offer version")
        };
        let versions = [
            version("unified", "a"),
            version("cta_primary", "x"),
            version("unified", "b"),
        ];
        let entries: Vec<_> = history(&versions, OfferWording::Unified)
            .into_iter()
            .map(|e| (e.version.value, e.before, e.current))
            .collect();
        assert_eq!(
            entries,
            [
                ("b".to_owned(), Some("a".to_owned()), true),
                ("a".to_owned(), None, false)
            ]
        );
    }
}

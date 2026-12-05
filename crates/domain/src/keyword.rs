//! Gate 0 «Фундамент ключевых слов · Компания» (docs/domain/01-gates-0-2.md).

use std::collections::{HashMap, HashSet};

use crate::gate0::BlockStatus;
use crate::text::{self, TextError};

pub const PHRASE_MAX_CHARS: usize = 200;
/// New candidates per «Сгенерировать кандидатов».
pub const GENERATE_LIMIT: usize = 15;
/// Rounds in which each source takes its best candidate first.
pub const MINIMUM_PER_SOURCE: usize = 2;

/// The four strategy sources, in generation order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SourceField {
    Segments,
    Positioning,
    BrandPurpose,
    CompanyOffer,
}

impl SourceField {
    pub const ALL: [SourceField; 4] = [
        SourceField::Segments,
        SourceField::Positioning,
        SourceField::BrandPurpose,
        SourceField::CompanyOffer,
    ];

    pub fn key(self) -> &'static str {
        match self {
            SourceField::Segments => "segments",
            SourceField::Positioning => "positioning",
            SourceField::BrandPurpose => "brand_purpose",
            SourceField::CompanyOffer => "company_offer",
        }
    }
}

/// Unified texts of each source (empty texts already removed).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub fields: Vec<(SourceField, Vec<String>)>,
}

impl Snapshot {
    /// Build from the four sources' unified texts; blank texts are dropped.
    pub fn new(sources: [(SourceField, Vec<Option<String>>); 4]) -> Self {
        Snapshot {
            fields: sources
                .into_iter()
                .map(|(field, values)| {
                    let texts = values
                        .into_iter()
                        .flatten()
                        .map(|v| v.trim().to_string())
                        .filter(|v| !v.is_empty())
                        .collect();
                    (field, texts)
                })
                .collect(),
        }
    }

    /// «Сгенерировать кандидатов» is available when any source has text.
    pub fn has_text(&self) -> bool {
        self.fields.iter().any(|(_, v)| !v.is_empty())
    }

    /// Identifies the strategy a generated draft came from (FNV-1a over UTF-16, like legacy).
    pub fn fingerprint(&self) -> String {
        let canonical = self
            .fields
            .iter()
            .map(|(f, v)| format!("{}\u{241f}{}", f.key(), v.join("\u{241e}")))
            .collect::<Vec<_>>()
            .join("\u{241d}");
        let mut hash: u32 = 2_166_136_261;
        for unit in canonical.encode_utf16() {
            hash ^= u32::from(unit);
            hash = hash.wrapping_mul(16_777_619);
        }
        format!("v1-{hash:08x}")
    }
}

const STOP_WORDS: &str = "а без более бы был была были было быть в вам вас весь во вот все всего всех \
    вы где да даже для до его ее если есть еще же за здесь и из или им их к как \
    когда ко кто ли либо мне может мы на над надо наш не него нее нет ни них но \
    ну о об однако он она они оно от очень по под после перед между через возле \
    около вокруг при про с со так также такой \
    там те тем то того тоже той только том ты у уже хотя чего чем что чтобы эта \
    эти это этого этом этот я который которая которые которое которых клиент \
    клиента клиенты хочет хотят нужно становится получить получает благодаря";

fn stop_words() -> HashSet<&'static str> {
    STOP_WORDS.split_whitespace().collect()
}

fn lower(value: &str) -> String {
    value.to_lowercase().replace('ё', "е")
}

/// Key for duplicate checks: lower-case, `ё`→`е`, anything but letters/digits → one space.
pub fn normalize(value: &str) -> String {
    let lowered = lower(value);
    let spaced: String = lowered
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    spaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_joiner(c: char) -> bool {
    matches!(c, '-' | '\u{2011}' | '\u{2013}' | '\u{2014}')
}

/// Words of letters/digits (inner hyphens/dashes kept), without stop words and one-letter non-numbers.
pub fn tokens(value: &str) -> Vec<String> {
    let stop = stop_words();
    let chars: Vec<char> = lower(value).chars().collect();
    let mut words = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_alphanumeric() {
            i += 1;
            continue;
        }
        let start = i;
        loop {
            while i < chars.len() && chars[i].is_alphanumeric() {
                i += 1;
            }
            if i + 1 < chars.len() && is_joiner(chars[i]) && chars[i + 1].is_alphanumeric() {
                i += 1;
            } else {
                break;
            }
        }
        words.push(chars[start..i].iter().collect::<String>());
    }
    words
        .into_iter()
        .filter(|w| {
            (w.chars().count() > 1 || w.chars().all(|c| c.is_ascii_digit()))
                && !stop.contains(w.as_str())
        })
        .collect()
}

/// One selected candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub value: String,
    /// The source it was picked for.
    pub owner: SourceField,
    /// Every source containing it.
    pub fields: Vec<SourceField>,
}

struct Ranked {
    key: String,
    value: String,
    size: usize,
    order: usize,
    occurrences: usize,
    fields: Vec<SourceField>,
}

/// Balanced candidate selection: 2–4-word n-grams not in `existing`, at most `limit`.
pub fn candidates(snapshot: &Snapshot, existing: &[String], limit: usize) -> Vec<Candidate> {
    let existing: HashSet<String> = existing
        .iter()
        .map(|v| normalize(v))
        .filter(|k| !k.is_empty())
        .collect();
    let mut by_key: HashMap<String, usize> = HashMap::new();
    let mut ranked: Vec<Ranked> = Vec::new();
    for (field, values) in &snapshot.fields {
        for text in values {
            let words = tokens(text);
            for size in 2..=4 {
                if words.len() < size {
                    continue;
                }
                for start in 0..=words.len() - size {
                    let value = words[start..start + size].join(" ");
                    let key = normalize(&value);
                    if key.is_empty() || existing.contains(&key) {
                        continue;
                    }
                    let idx = *by_key.entry(key.clone()).or_insert_with(|| {
                        ranked.push(Ranked {
                            key,
                            value,
                            size,
                            order: ranked.len(),
                            occurrences: 0,
                            fields: Vec::new(),
                        });
                        ranked.len() - 1
                    });
                    let c = &mut ranked[idx];
                    c.occurrences += 1;
                    if !c.fields.contains(field) {
                        c.fields.push(*field);
                    }
                }
            }
        }
    }
    ranked.sort_by(|a, b| {
        b.fields
            .len()
            .cmp(&a.fields.len())
            .then(b.occurrences.cmp(&a.occurrences))
            .then(a.size.abs_diff(3).cmp(&b.size.abs_diff(3)))
            .then(a.order.cmp(&b.order))
    });
    let sources: Vec<SourceField> = snapshot
        .fields
        .iter()
        .filter(|(field, values)| {
            values.iter().any(|v| tokens(v).len() >= 2)
                && ranked.iter().any(|c| c.fields.contains(field))
        })
        .map(|(field, _)| *field)
        .collect();
    let minimum = if sources.is_empty() {
        0
    } else {
        MINIMUM_PER_SOURCE.min(limit / sources.len())
    };
    let mut selected: Vec<Candidate> = Vec::new();
    let mut taken: HashSet<&str> = HashSet::new();
    for _ in 0..minimum {
        for field in &sources {
            if selected.len() >= limit {
                break;
            }
            if let Some(c) = ranked
                .iter()
                .find(|c| c.fields.contains(field) && !taken.contains(c.key.as_str()))
            {
                taken.insert(&c.key);
                selected.push(Candidate {
                    value: c.value.clone(),
                    owner: *field,
                    fields: c.fields.clone(),
                });
            }
        }
    }
    for c in &ranked {
        if selected.len() >= limit {
            break;
        }
        if taken.insert(&c.key) {
            selected.push(Candidate {
                value: c.value.clone(),
                owner: c.fields[0],
                fields: c.fields.clone(),
            });
        }
    }
    selected
}

/// A phrase's origin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Manual,
    Generated,
    Imported,
}

impl Source {
    pub fn key(self) -> &'static str {
        match self {
            Source::Manual => "manual",
            Source::Generated => "generated",
            Source::Imported => "imported",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "manual" => Some(Source::Manual),
            "generated" => Some(Source::Generated),
            "imported" => Some(Source::Imported),
            _ => None,
        }
    }
}

/// A phrase as the status rule sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phrase {
    pub value: String,
    pub confirmed: bool,
}

/// Trim; empty is allowed (a row being typed). ≤ 200 chars.
pub fn validate_phrase(value: &str) -> Result<String, TextError> {
    Ok(text::optional_text(Some(value), PHRASE_MAX_CHARS)?.unwrap_or_default())
}

/// No non-empty phrase → not started; all non-empty confirmed → ready; else in progress.
pub fn status(phrases: &[Phrase]) -> BlockStatus {
    let filled: Vec<&Phrase> = phrases
        .iter()
        .filter(|p| !p.value.trim().is_empty())
        .collect();
    if filled.is_empty() {
        BlockStatus::NotStarted
    } else if filled.iter().all(|p| p.confirmed) {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

/// A row of an imported table, before mode is applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportEntry {
    pub value: String,
    pub source: Source,
    pub confirmed: bool,
}

/// «Добавить к существующим»: drop entries whose normalised phrase already exists (or repeats).
pub fn import_add(existing: &[String], incoming: Vec<ImportEntry>) -> Vec<ImportEntry> {
    let mut seen: HashSet<String> = existing
        .iter()
        .map(|v| normalize(v))
        .filter(|k| !k.is_empty())
        .collect();
    incoming
        .into_iter()
        .filter(|e| {
            let key = normalize(&e.value);
            !key.is_empty() && seen.insert(key)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(sources: [(SourceField, &[&str]); 4]) -> Snapshot {
        Snapshot::new(sources.map(|(f, v)| (f, v.iter().map(|s| Some(s.to_string())).collect())))
    }

    /// «Фундамент ключевых слов»: tokens and normalisation.
    #[test]
    fn keyword_tokens_and_normalize() {
        assert_eq!(
            tokens("Клиент хочет Ёлочные игрушки ручной работы, 3 цвета и т. д."),
            ["елочные", "игрушки", "ручной", "работы", "3", "цвета"]
        );
        assert_eq!(
            tokens("онлайн-школа для взрослых"),
            ["онлайн-школа", "взрослых"]
        );
        assert_eq!(normalize("  Ёлки — ПАЛКИ!! "), "елки палки");
    }

    /// «Фундамент ключевых слов»: candidate generation.
    #[test]
    fn keyword_candidates_balanced() {
        let s = snap([
            (SourceField::Segments, &["Мамы маленьких детей в Москве"]),
            (SourceField::Positioning, &["Авторская одежда для детей"]),
            (SourceField::BrandPurpose, &[]),
            (SourceField::CompanyOffer, &["Авторская одежда с доставкой"]),
        ]);
        let c = candidates(&s, &[], GENERATE_LIMIT);
        assert!(c.len() <= GENERATE_LIMIT);
        // «авторская одежда» is in two sources: it ranks first and is taken for positioning.
        let first_pos = c
            .iter()
            .find(|x| x.owner == SourceField::Positioning)
            .unwrap();
        assert_eq!(first_pos.value, "авторская одежда");
        assert_eq!(
            first_pos.fields,
            [SourceField::Positioning, SourceField::CompanyOffer]
        );
        // Every source with text gets its picks in the first rounds.
        assert_eq!(c[0].owner, SourceField::Segments);
        assert_eq!(c[1].owner, SourceField::Positioning);
        assert_eq!(c[2].owner, SourceField::CompanyOffer);
        // Phrases already in the list are skipped (after normalisation).
        let again = candidates(&s, &["Авторская  одежда".into()], GENERATE_LIMIT);
        assert!(again.iter().all(|x| x.value != "авторская одежда"));
        // All n-grams are 2–4 words and unique.
        let keys: HashSet<String> = c.iter().map(|x| normalize(&x.value)).collect();
        assert_eq!(keys.len(), c.len());
        assert!(
            c.iter()
                .all(|x| (2..=4).contains(&x.value.split(' ').count()))
        );
        // Nothing to generate from.
        assert!(!Snapshot::new(SourceField::ALL.map(|f| (f, vec![None]))).has_text());
        assert_eq!(candidates(&Snapshot::default(), &[], GENERATE_LIMIT), []);
    }

    /// «Фундамент ключевых слов»: strategy fingerprint.
    #[test]
    fn keyword_fingerprint_tracks_strategy() {
        let a = snap([
            (SourceField::Segments, &["a b"]),
            (SourceField::Positioning, &[]),
            (SourceField::BrandPurpose, &[]),
            (SourceField::CompanyOffer, &[]),
        ]);
        let mut b = a.clone();
        assert_eq!(a.fingerprint(), b.fingerprint());
        b.fields[1].1.push("c d".into());
        assert_ne!(a.fingerprint(), b.fingerprint());
        assert!(a.fingerprint().starts_with("v1-") && a.fingerprint().len() == 11);
    }

    /// «Фундамент ключевых слов»: status.
    #[test]
    fn keyword_status() {
        let p = |v: &str, confirmed| Phrase {
            value: v.into(),
            confirmed,
        };
        assert_eq!(status(&[]), BlockStatus::NotStarted);
        assert_eq!(status(&[p("", true)]), BlockStatus::NotStarted);
        assert_eq!(status(&[p("a b", false)]), BlockStatus::InProgress);
        assert_eq!(status(&[p("a b", true), p("", false)]), BlockStatus::Ready);
    }

    /// «Фундамент ключевых слов»: import «Добавить к существующим».
    #[test]
    fn keyword_import_add_dedupes() {
        let e = |v: &str| ImportEntry {
            value: v.into(),
            source: Source::Imported,
            confirmed: false,
        };
        let kept = import_add(
            &["Купить платье".into()],
            vec![e("купить  ПЛАТЬЕ"), e("новое"), e("Новое"), e(" ")],
        );
        assert_eq!(kept, [e("новое")]);
        assert!(validate_phrase(&"я".repeat(201)).is_err());
        assert_eq!(validate_phrase("  а б ").unwrap(), "а б");
    }
}

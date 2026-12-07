//! Gate 1 «Спрос, ценность, позиционирование · Продукт/Услуга» → «Семантика и спрос»: «Импорт CSV/XLS/XLSX с
//! метриками» and «Кандидаты из карточки» (legacy «Фундамент ключевых слов (середина)»).
//! docs/domain/01-gates-0-2.md «Спрос, ценность, позиционирование · Продукт/Услуга» → «Import with metrics»,
//! «Кандидаты из карточки». The file itself is read by [`crate::demand::parse_file`] (the company import's rules).

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::demand::{self, ParsedFile, Skipped};
use crate::keyword::{self, normalize};

fn cut(value: &str, max: usize) -> String {
    value
        .trim()
        .chars()
        .take(max)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// One data row of the file as it is written to the analysis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub key: String,
    /// The list's own text when the phrase is already in «Семантика и спрос», else the file's.
    pub phrase: String,
    /// `None` keeps the stored value (no column, or an empty cell).
    pub values: [Option<String>; 6],
    /// Not yet in «Семантика и спрос»: stored as «Новая из импорта» (no keyword draft is made).
    pub created: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Plan {
    pub rows: Vec<Planned>,
    /// Every row that is not data (metadata, header, total, footer, invalid metrics, no phrase).
    pub unmatched: Vec<Skipped>,
}

impl Plan {
    /// «обновлено N»: data rows of phrases that were already in the list.
    pub fn matched(&self) -> usize {
        self.rows.iter().filter(|r| !r.created).count()
    }

    /// «новых фраз N».
    pub fn created(&self) -> Vec<&str> {
        self.rows
            .iter()
            .filter(|r| r.created)
            .map(|r| r.phrase.as_str())
            .collect()
    }
}

/// `guruGate1FinalApplyParsedRowsV280`: every valid data row is applied. `candidates` are the phrases already in
/// «Семантика и спрос» (list order: Gate 0, «Кандидаты из карточки», «Семантика страницы», the analysis), then the
/// product's other Gate 0 and card phrases (any status); the first text of a key wins. A phrase not among them is new
/// (docs «Import with metrics»: «Новая из импорта»); a metric is written only where the file has a value.
pub fn plan(parsed: ParsedFile, candidates: &[String]) -> Plan {
    let mut known: HashMap<String, String> = HashMap::new();
    for value in candidates {
        let key = normalize(value);
        if !key.is_empty() {
            known.entry(key).or_insert_with(|| value.trim().to_owned());
        }
    }
    let rows = parsed
        .rows
        .into_iter()
        .map(|r| {
            // A phrase is cut to the keyword length, so its key is the cut text's.
            let text = cut(&r.phrase, keyword::PHRASE_MAX_CHARS);
            let key = if text.chars().count() < r.phrase.trim().chars().count() {
                normalize(&text)
            } else {
                r.key
            };
            let (phrase, created) = match known.get(&key) {
                Some(stored) => (stored.clone(), false),
                None => {
                    known.insert(key.clone(), text.clone());
                    (text, true)
                }
            };
            Planned {
                key,
                phrase,
                values: r.values.map(|v| {
                    v.map(|v| cut(&v, demand::MAX_VALUE))
                        .filter(|v| !v.is_empty())
                }),
                created,
            }
        })
        .collect();
    Plan {
        rows,
        unmatched: parsed.skipped,
    }
}

/// The card texts the candidates come from (`guruGate1MiddleSnapshotV257`), in this order.
pub const CARD_SOURCES: [(&str, &[&str]); 5] = [
    ("hero", &["h1", "short_description"]),
    ("meaning", &["meaning_title", "meaning_text"]),
    ("delivery", &["delivery_title", "delivery_description"]),
    ("creation", &["creation"]),
    ("seo_snippet", &["seo_title", "seo_description"]),
];

/// The «Карточка товара» texts behind «Сгенерировать кандидатов».
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CardSnapshot {
    pub fields: Vec<(&'static str, Vec<String>)>,
    /// «Ключевые слова» of the SEO-сниппет, taken as ready phrases.
    pub exact: Vec<String>,
}

impl CardSnapshot {
    /// `fields`: the page texts as shown (an empty H1 / «Краткое описание» already resolved from the catalog);
    /// `conditions`: each «Условие N» as (title, description), read after the delivery texts.
    pub fn new(
        fields: &BTreeMap<String, String>,
        conditions: &[(String, String)],
        exact: Vec<String>,
    ) -> Self {
        let text = |k: &str| {
            fields
                .get(k)
                .map(|v| v.trim().to_owned())
                .unwrap_or_default()
        };
        CardSnapshot {
            fields: CARD_SOURCES
                .iter()
                .map(|(field, keys)| {
                    let mut values: Vec<String> = keys.iter().map(|k| text(k)).collect();
                    if *field == "delivery" {
                        for (title, description) in conditions {
                            values.push(title.trim().to_owned());
                            values.push(description.trim().to_owned());
                        }
                    }
                    (
                        *field,
                        values.into_iter().filter(|v| !v.is_empty()).collect(),
                    )
                })
                .collect(),
            exact: exact
                .into_iter()
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
                .collect(),
        }
    }

    /// «Сгенерировать кандидатов» is available («Сначала заполните хотя бы одно поле карточки товара.» otherwise).
    pub fn has_text(&self) -> bool {
        !self.exact.is_empty() || self.fields.iter().any(|(_, v)| !v.is_empty())
    }

    /// A generated draft made from other card texts is stale («Стратегия изменилась с момента генерации»).
    pub fn fingerprint(&self) -> String {
        let canonical = self
            .fields
            .iter()
            .map(|(f, v)| format!("{f}\u{241f}{}", v.join("\u{241e}")))
            .chain(std::iter::once(format!(
                "seo_keywords_exact\u{241f}{}",
                self.exact.join("\u{241e}")
            )))
            .collect::<Vec<_>>()
            .join("\u{241d}");
        keyword::fingerprint(&canonical)
    }

    /// `guruKeywordFoundationGenerateV257` without a limit: the SEO keywords as written first, then every 2–4-word
    /// n-gram of the texts by rank; none already in `existing` (the list itself and the product's Gate 0 phrases).
    pub fn candidates(&self, existing: &[String]) -> Vec<String> {
        let mut seen: HashSet<String> = existing
            .iter()
            .map(|v| normalize(v))
            .filter(|k| !k.is_empty())
            .collect();
        let exact: Vec<String> = self
            .exact
            .iter()
            .filter(|v| seen.insert(normalize(v)))
            .cloned()
            .collect();
        let blocked: Vec<String> = existing.iter().chain(&exact).cloned().collect();
        let generated = keyword::ranked(
            self.fields
                .iter()
                .flat_map(|(f, values)| values.iter().map(move |v| (*f, v.as_str()))),
            &blocked,
            usize::MAX,
        );
        exact.into_iter().chain(generated).collect()
    }
}

/// One phrase of «Кандидаты из карточки» for the summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPhrase<'a> {
    pub value: &'a str,
    pub confirmed: bool,
    /// Pinned to another product («За другим продуктом»).
    pub owned_elsewhere: bool,
}

/// «N предложено · M подтверждено» (`guruGate1MiddleStatsV257`): proposed counts every filled phrase shown,
/// confirmed only the product's own.
pub fn card_counts(phrases: &[CardPhrase<'_>]) -> (usize, usize) {
    let filled = || phrases.iter().filter(|p| !p.value.trim().is_empty());
    (
        filled().count(),
        filled()
            .filter(|p| p.confirmed && !p.owned_elsewhere)
            .count(),
    )
}

/// Phrases put into an additional JTBD are not card candidates any more (`guruGate1MiddleVisibleEntriesV281`):
/// hidden from the list, its counts and its export.
pub fn card_visible(value: &str, additional_keys: &HashSet<String>) -> bool {
    !additional_keys.contains(&normalize(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demand::{SkipReason, parse_file};

    fn rows(v: &[&[&str]]) -> Vec<Vec<String>> {
        v.iter()
            .map(|r| r.iter().map(|c| (*c).to_owned()).collect())
            .collect()
    }

    /// docs «Спрос, ценность, позиционирование · Продукт/Услуга → Import with metrics».
    #[test]
    fn import_with_metrics_product() {
        let file = parse_file(&rows(&[
            &["Прогноз бюджета"],
            &[
                "Фраза",
                "Показы в месяц",
                "Количество запросов",
                "Цена клика",
            ],
            &["Маргарита с доставкой", "1 200", "", "40 ₽"],
            &["пицца на дом", "300", "12", "35"],
            &["пицца на дом", "1", "1", "1"],
            &["плохая", "много", "1", "1"],
            &["Итого", "1500", "12", "75"],
        ]));
        let plan = plan(file, &["маргарита с доставкой".to_owned(), " ".to_owned()]);
        assert_eq!(plan.rows.len(), 2);
        // A candidate keeps its own text; an empty cell keeps the stored value; no column → kept.
        assert_eq!(plan.rows[0].phrase, "маргарита с доставкой");
        assert!(!plan.rows[0].created);
        assert_eq!(
            plan.rows[0].values,
            [
                Some("1 200".to_owned()),
                None,
                None,
                Some("40 ₽".to_owned()),
                None,
                None
            ]
        );
        assert_eq!(plan.rows[1].phrase, "пицца на дом");
        assert!(plan.rows[1].created);
        assert_eq!(plan.matched(), 1);
        assert_eq!(plan.created(), vec!["пицца на дом"]);
        let reasons: Vec<SkipReason> = plan.unmatched.iter().map(|s| s.reason).collect();
        assert_eq!(
            reasons,
            [
                SkipReason::Metadata,
                SkipReason::Header,
                SkipReason::Total,
                SkipReason::InvalidMetrics
            ]
        );
    }

    /// docs «Кандидаты из карточки · Сгенерировать кандидатов».
    #[test]
    fn card_candidates_generate() {
        let fields: BTreeMap<String, String> = [
            ("h1", "Пицца Маргарита"),
            ("short_description", ""),
            ("meaning_text", "Тонкое тесто и моцарелла"),
            ("seo_title", "Пицца Маргарита с доставкой"),
            ("price", "500 ₽"),
        ]
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .into_iter()
        .collect();
        let snap = CardSnapshot::new(
            &fields,
            &[("Доставка за час".to_owned(), String::new())],
            vec!["пицца в москве".to_owned(), "Маргарита".to_owned()],
        );
        assert!(snap.has_text());
        assert_eq!(snap.fields[0], ("hero", vec!["Пицца Маргарита".to_owned()]));
        assert_eq!(snap.fields[2].1, vec!["Доставка за час".to_owned()]);
        let out = snap.candidates(&["маргарита".to_owned()]);
        // Exact SEO phrases first (one already listed is skipped), then n-grams; «пицца маргарита» occurs twice.
        assert_eq!(out[0], "пицца в москве");
        assert_eq!(out[1], "пицца маргарита");
        assert!(out.contains(&"тонкое тесто моцарелла".to_owned()));
        assert!(!out.iter().any(|v| v == "Маргарита"));
        let mut listed = out.clone();
        listed.push("маргарита".to_owned());
        let again = snap.candidates(&listed);
        assert!(again.is_empty(), "{again:?}");
        // The fingerprint follows the texts.
        let other = CardSnapshot::new(&fields, &[], vec![]);
        assert_ne!(snap.fingerprint(), other.fingerprint());
        assert!(!CardSnapshot::new(&BTreeMap::new(), &[], vec![" ".to_owned()]).has_text());
    }

    /// docs «Кандидаты из карточки · summary».
    #[test]
    fn card_candidates_counts() {
        let p = |value, confirmed, owned_elsewhere| CardPhrase {
            value,
            confirmed,
            owned_elsewhere,
        };
        assert_eq!(
            card_counts(&[
                p("a b", true, false),
                p("c d", true, true),
                p("e f", false, false),
                p(" ", true, false)
            ]),
            (3, 1)
        );
        let keys: HashSet<String> = ["пицца на дом".to_owned()].into_iter().collect();
        assert!(!card_visible("Пицца  на дом", &keys));
        assert!(card_visible("пицца", &keys));
    }
}

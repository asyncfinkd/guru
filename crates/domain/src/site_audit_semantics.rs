//! Gate 1 «Семантика страницы» of every audited page (legacy `page-semantics.js`): the page's search queries
//! (kept as the SEO-сниппет «Ключевые слова» text), «Анализировать текст» and the CSV / XLS / XLSX import.
//! docs/domain/01-gates-0-2.md «Семантика страницы».

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::demand;
use crate::keyword::{self, normalize};

/// «Анализировать текст» fills the list up to this many queries.
pub const ANALYZE_TOTAL: usize = 30;
/// Candidates taken from the descriptions first.
pub const FROM_DESCRIPTIONS: usize = 8;
/// Most queries of a page.
pub const MAX_KEYWORDS: usize = 1000;
/// Most rows of an imported file.
pub const MAX_IMPORT_ROWS: usize = 10_000;
/// Longest «Ключевые слова» text: the most queries of the longest phrase, joined with «, ». Larger than the
/// other page texts (`site_audit::MAX_TEXT`), so an imported list is never cut by the field cap.
pub const MAX_TEXT: usize = MAX_KEYWORDS * (keyword::PHRASE_MAX_CHARS + 2);

/// Field of the SEO snippet that holds the list (`seoKeywords`).
pub const FIELD: &str = "seo_keywords";

/// Metrics of a query from an imported file (`pageSemanticMetricsV1`), as typed.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SemanticMetrics)]
pub struct Metrics {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query_count: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forecast_clicks: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub click_price: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forecast_budget: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traffic_volume: Option<String>,
}

impl Metrics {
    fn slots(&mut self) -> [&mut Option<String>; 7] {
        [
            &mut self.vol,
            &mut self.query_count,
            &mut self.forecast_clicks,
            &mut self.click_price,
            &mut self.bid,
            &mut self.forecast_budget,
            &mut self.traffic_volume,
        ]
    }

    pub fn is_empty(&self) -> bool {
        *self == Metrics::default()
    }

    /// Values of `other` replace these (legacy `{ ...metrics[key], ...entry.importedMetricsV1 }`).
    pub fn merge(&mut self, mut other: Metrics) {
        for (mine, theirs) in self.slots().into_iter().zip(other.slots()) {
            if let Some(v) = theirs.take() {
                *mine = Some(v);
            }
        }
    }
}

/// Saved metrics by normalised query.
pub type MetricsByKey = BTreeMap<String, Metrics>;

fn cut(value: &str, max: usize) -> String {
    value
        .trim()
        .chars()
        .take(max)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Trimmed (cut to 200 characters), blanks and repeats (normalised) dropped (`guruPageSemanticsUniqueV1`).
pub fn unique<S: AsRef<str>>(values: impl IntoIterator<Item = S>) -> Vec<String> {
    let mut seen = HashSet::new();
    values
        .into_iter()
        .map(|v| cut(v.as_ref(), keyword::PHRASE_MAX_CHARS))
        .filter(|v| {
            let key = normalize(v);
            !key.is_empty() && seen.insert(key)
        })
        .collect()
}

/// The list kept in «Ключевые слова»: split on `,` `;` and line breaks (`guruPageSemanticsSplitV1`).
pub fn parse(text: &str) -> Vec<String> {
    unique(text.split([',', ';', '\r', '\n']))
}

/// «Ключевые слова» text of a list (`seoKeywords`).
pub fn join(values: &[String]) -> String {
    values.join(", ")
}

/// A typed edit: the list as shown, metrics kept for queries still there; when one query was retyped in place
/// its metrics follow it.
pub fn edit(
    previous: &[String],
    next: &[String],
    metrics: &MetricsByKey,
) -> (Vec<String>, MetricsByKey) {
    let mut metrics = metrics.clone();
    if previous.len() == next.len() {
        let changed: Vec<usize> = (0..next.len())
            .filter(|&i| normalize(&previous[i]) != normalize(&next[i]))
            .collect();
        if let [i] = changed[..] {
            let (old, new) = (normalize(&previous[i]), normalize(&next[i]));
            if !new.is_empty()
                && !metrics.contains_key(&new)
                && let Some(m) = metrics.remove(&old)
            {
                metrics.insert(new, m);
            }
        }
    }
    let values = unique(next);
    let keys: HashSet<String> = values.iter().map(|v| normalize(v)).collect();
    metrics.retain(|k, _| keys.contains(k));
    (values, metrics)
}

/// Keys whose values are not page text (legacy `guruPageSemanticsSourceV1` skip list).
const SKIPPED_KEYS: [&str; 21] = [
    "keyword",
    "semantic",
    "status",
    "image",
    "photo",
    "url",
    "href",
    "source",
    "id",
    "flag",
    "mode",
    "created",
    "updated",
    "proof",
    "result",
    "comment",
    "schema",
    "legacy",
    "archiv",
    "snapshot",
    "destination",
];

fn skipped(key: &str) -> bool {
    let key = key.to_lowercase();
    SKIPPED_KEYS.iter().any(|s| key.contains(s))
}

/// The texts «Анализировать текст» reads, as `(field, text)`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Source {
    pub texts: Vec<(String, String)>,
    seen: HashSet<String>,
}

impl Source {
    /// Blank texts, links (`http(s)://`, `data:`) and repeats (case and spacing ignored) are dropped.
    pub fn add(&mut self, field: &str, value: &str) {
        let text = value.trim();
        let lower = text.to_lowercase();
        if text.is_empty()
            || lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("data:")
        {
            return;
        }
        let key = lower.split_whitespace().collect::<Vec<_>>().join(" ");
        if self.seen.insert(key) {
            self.texts.push((field.to_owned(), text.to_owned()));
        }
    }

    /// The page's texts: its name, «Заголовок» and «Описание» of the page, the category description, then
    /// every other text (skipped keys aside), repeatable items included.
    pub fn page(
        name: Option<&str>,
        fields: &BTreeMap<String, String>,
        items: Option<&serde_json::Value>,
        category_description: Option<&str>,
    ) -> Source {
        let mut s = Source::default();
        if let Some(name) = name {
            s.add("name", name);
        }
        s.add("title", fields.get("page_title").map_or("", String::as_str));
        s.add(
            "description",
            fields.get("page_description").map_or("", String::as_str),
        );
        if let Some(d) = category_description {
            s.add("category.description", d);
        }
        for (key, value) in fields {
            if !skipped(key) {
                s.add(&format!("content.{key}"), value);
            }
        }
        if let Some(items) = items {
            s.visit(items, "content.items", 0);
        }
        s
    }

    fn visit(&mut self, value: &serde_json::Value, field: &str, depth: usize) {
        if depth > 8 {
            return;
        }
        match value {
            serde_json::Value::String(text) => self.add(field, text),
            serde_json::Value::Array(items) => {
                for item in items {
                    self.visit(item, field, depth + 1);
                }
            }
            serde_json::Value::Object(map) => {
                for (key, item) in map {
                    if !skipped(key) {
                        self.visit(item, &format!("{field}.{key}"), depth + 1);
                    }
                }
            }
            _ => {}
        }
    }
}

/// «Анализировать текст» (`guruPageSemanticsCandidatesV1`): new queries up to [`ANALYZE_TOTAL`] in all — first
/// up to [`FROM_DESCRIPTIONS`] from the descriptions, then the best of every text.
pub fn analyze(source: &Source, existing: &[String]) -> Vec<String> {
    let limit = ANALYZE_TOTAL.saturating_sub(existing.len());
    if limit == 0 {
        return Vec::new();
    }
    let pairs = |only_descriptions: bool| {
        source
            .texts
            .iter()
            .filter(move |(f, _)| {
                !only_descriptions || f == "description" || f == "category.description"
            })
            .map(|(f, t)| (f.as_str(), t.as_str()))
    };
    let first = keyword::ranked(pairs(true), existing, limit.min(FROM_DESCRIPTIONS));
    let mut taken = existing.to_vec();
    taken.extend(first.iter().cloned());
    let rest = keyword::ranked(pairs(false), &taken, limit - first.len());
    first.into_iter().chain(rest).collect()
}

/// One phrase of an imported file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    pub value: String,
    pub metrics: Metrics,
    /// ГУРУ format only: the `source` and `status` cells as written.
    pub source: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ParsedImport {
    /// `phrase,source,status` (ГУРУ format) rather than a first-column list.
    pub guru_format: bool,
    pub entries: Vec<Imported>,
}

const PHRASE_HEADERS: [&str; 8] = [
    "phrase",
    "keyword",
    "keywords",
    "query",
    "фраза",
    "запрос",
    "ключевая фраза",
    "ключевое слово",
];

/// A file's rows (`guruV248ParseKeywordTables`): data start after the first row whose first cell is a phrase
/// header, end at «Итого»; the first column is the phrase (repeats dropped); metric columns as in «Спрос».
pub fn parse_import(rows: &[Vec<String>]) -> ParsedImport {
    let cell =
        |r: &Vec<String>, i: usize| r.get(i).map(|v| v.trim().to_owned()).unwrap_or_default();
    let columns = demand::columns(rows);
    let header = rows
        .iter()
        .position(|r| PHRASE_HEADERS.contains(&cell(r, 0).to_lowercase().as_str()));
    let guru_format = header.is_some_and(|h| {
        let r = &rows[h];
        [(0, "phrase"), (1, "source"), (2, "status")]
            .iter()
            .all(|&(i, name)| cell(r, i).to_lowercase() == name)
    });
    let start = header.map_or(0, |h| h + 1);
    let end = (start..rows.len())
        .find(|&i| {
            let first = cell(&rows[i], 0).to_lowercase();
            first == "итого" || first.starts_with("итого ") || first.starts_with("итого\t")
        })
        .unwrap_or(rows.len());
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for r in rows.get(start..end).unwrap_or_default() {
        let value = cut(&cell(r, 0), keyword::PHRASE_MAX_CHARS);
        let key = normalize(&value);
        if key.is_empty() || !seen.insert(key) {
            continue;
        }
        let pick = |c: Option<usize>| {
            c.map(|i| cut(&cell(r, i), demand::MAX_VALUE))
                .filter(|v| !v.is_empty())
        };
        let [
            vol,
            query_count,
            forecast_clicks,
            click_price,
            bid,
            forecast_budget,
        ] = columns.metrics.map(pick);
        let guru = |i: usize| guru_format.then(|| cell(r, i));
        entries.push(Imported {
            value,
            source: guru(1),
            status: guru(2),
            metrics: Metrics {
                vol,
                query_count,
                forecast_clicks,
                click_price,
                bid,
                forecast_budget,
                traffic_volume: pick(columns.traffic),
            },
        });
    }
    ParsedImport {
        guru_format,
        entries,
    }
}

/// «Добавить к существующим» (`replace` false) or «Заменить полностью»: the new list and metrics. The file's
/// metrics update every phrase in it, also one already in the list.
pub fn apply_import(
    current: &[String],
    metrics: &MetricsByKey,
    parsed: ParsedImport,
    replace: bool,
) -> (Vec<String>, MetricsByKey) {
    let mut metrics = if replace {
        MetricsByKey::new()
    } else {
        metrics.clone()
    };
    let mut values: Vec<String> = if replace {
        Vec::new()
    } else {
        current.to_vec()
    };
    for entry in parsed.entries {
        let key = normalize(&entry.value);
        if !entry.metrics.is_empty() {
            metrics.entry(key).or_default().merge(entry.metrics);
        }
        values.push(entry.value);
    }
    let values = unique(values);
    let keys: HashSet<String> = values.iter().map(|v| normalize(v)).collect();
    metrics.retain(|k, _| keys.contains(k));
    (values, metrics)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| (*x).to_owned()).collect()
    }

    fn rows(v: &[&[&str]]) -> Vec<Vec<String>> {
        v.iter().map(|r| s(r)).collect()
    }

    /// «Семантика страницы»: the list kept in «Ключевые слова».
    #[test]
    fn page_semantics_list() {
        assert_eq!(
            parse(" купить пиццу, Купить  пиццу;доставка пиццы\n\n , "),
            ["купить пиццу", "доставка пиццы"]
        );
        assert_eq!(join(&s(&["а б", "в г"])), "а б, в г");
        let metrics = MetricsByKey::from([
            (
                "купить пиццу".to_owned(),
                Metrics {
                    vol: Some("10".into()),
                    ..Metrics::default()
                },
            ),
            (
                "пицца москва".to_owned(),
                Metrics {
                    vol: Some("5".into()),
                    ..Metrics::default()
                },
            ),
        ]);
        // Retyped in place: the metrics follow.
        let (values, m) = edit(
            &s(&["купить пиццу", "пицца москва"]),
            &s(&["купить пиццу недорого", "пицца москва"]),
            &metrics,
        );
        assert_eq!(values, ["купить пиццу недорого", "пицца москва"]);
        assert_eq!(m["купить пиццу недорого"].vol.as_deref(), Some("10"));
        // Removed: its metrics go.
        let (values, m) = edit(
            &s(&["купить пиццу", "пицца москва"]),
            &s(&["пицца москва"]),
            &metrics,
        );
        assert_eq!(values, ["пицца москва"]);
        assert_eq!(m.len(), 1);
    }

    /// «Семантика страницы»: «Анализировать текст».
    #[test]
    fn page_semantics_analyze() {
        let fields = BTreeMap::from([
            (
                "page_description".to_owned(),
                "Доставка свежей пиццы по Москве".to_owned(),
            ),
            (
                "hero_h1".to_owned(),
                "Свежая пицца с доставкой по Москве".to_owned(),
            ),
            (
                "hero_image_url".to_owned(),
                "Пицца на фото крупным планом".to_owned(),
            ),
            ("seo_keywords".to_owned(), "доставка свежей".to_owned()),
            ("hero_cta".to_owned(), "https://example.com".to_owned()),
        ]);
        let source = Source::page(Some("Главная"), &fields, None, None);
        assert_eq!(
            source
                .texts
                .iter()
                .map(|(f, _)| f.as_str())
                .collect::<Vec<_>>(),
            ["name", "description", "content.hero_h1"]
        );
        let got = analyze(&source, &s(&["доставка свежей"]));
        // Descriptions first (2–4-word n-grams, size closest to 3 first), existing skipped.
        assert_eq!(got[0], "доставка свежей пиццы");
        assert!(!got.iter().any(|v| v == "доставка свежей"));
        assert!(got.len() < ANALYZE_TOTAL);
        let full: Vec<String> = (0..30).map(|i| format!("фраза {i}")).collect();
        assert!(analyze(&source, &full).is_empty());
    }

    /// «Семантика страницы»: import of a CSV / XLS / XLSX table.
    #[test]
    fn page_semantics_import() {
        let parsed = parse_import(&rows(&[
            &["Отчёт Директа"],
            &["Фраза", "Объём показов/мес", "Цена клика, руб."],
            &["купить пиццу", "1 200", "15"],
            &["Купить  пиццу", "1", "1"],
            &["доставка пиццы", "", ""],
            &["Итого", "1201", ""],
            &["после итого", "", ""],
        ]));
        assert!(!parsed.guru_format);
        assert_eq!(parsed.entries.len(), 2);
        assert_eq!(parsed.entries[0].metrics.vol.as_deref(), Some("1 200"));
        assert_eq!(parsed.entries[0].metrics.click_price.as_deref(), Some("15"));
        assert!(parsed.entries[1].metrics.is_empty());
        assert!(
            parse_import(&rows(&[
                &["phrase", "source", "status"],
                &["а б", "manual", "draft"]
            ]))
            .guru_format
        );

        let metrics = MetricsByKey::from([(
            "купить пиццу".to_owned(),
            Metrics {
                bid: Some("3".into()),
                vol: Some("9".into()),
                ..Metrics::default()
            },
        )]);
        let (values, m) = apply_import(
            &s(&["Купить пиццу", "пицца"]),
            &metrics,
            parsed.clone(),
            false,
        );
        assert_eq!(values, ["Купить пиццу", "пицца", "доставка пиццы"]);
        assert_eq!(m["купить пиццу"].vol.as_deref(), Some("1 200"));
        assert_eq!(m["купить пиццу"].bid.as_deref(), Some("3"));
        let (values, m) = apply_import(&s(&["пицца"]), &metrics, parsed, true);
        assert_eq!(values, ["купить пиццу", "доставка пиццы"]);
        assert!(m["купить пиццу"].bid.is_none());
    }
}

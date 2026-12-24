//! Screen-state projections of «Сравнение проектов · Продукт/Услуга». Port of
//! `analytics/product-comparison-view.ts`. Pure, no IO; the server owns the
//! stored data, the types and the status.

use guru_contracts::{ProductComparisonPhrase, ProductCompetitorKind, Relevance};
use url::Url;

use super::comparison_view::{by_number, directed, ru};
use crate::forms::serial_save::js_trim;

type Phrase = ProductComparisonPhrase;

fn frequency(phrase: &Phrase) -> f64 {
    phrase.frequency.unwrap_or(-1.0)
}

/// The chosen phrase, else unfinished first, then by frequency (none last), then
/// by text.
pub fn current_phrase<'a>(phrases: &'a [Phrase], chosen: Option<&str>) -> Option<&'a Phrase> {
    let found = chosen.and_then(|key| phrases.iter().find(|p| p.key == key));
    found.or_else(|| {
        phrases.iter().min_by(|a, b| {
            a.finished
                .cmp(&b.finished)
                .then_with(|| by_number(frequency(b), frequency(a)))
                .then_with(|| ru(&a.phrase, &b.phrase))
        })
    })
}

/// «Обработан»: the search is finished and the phrase is rated.
pub fn processed(phrase: &Phrase) -> bool {
    phrase.finished && phrase.relevance.is_some()
}

/// «Следующий поисковый запрос»: finished, rated or nobody found, and at least
/// two phrases.
pub fn can_go_next(phrase: &Phrase, total: usize) -> bool {
    phrase.finished && (phrase.relevance.is_some() || phrase.counts.total == 0) && total > 1
}

/// The phrase after `current` in list order (cyclic).
pub fn next_phrase<'a>(phrases: &'a [Phrase], current: &str) -> Option<&'a Phrase> {
    let after = phrases
        .iter()
        .position(|p| p.key == current)
        .map_or(0, |index| index + 1);
    phrases.get(after % phrases.len().max(1))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuerySort {
    Phrase,
    Relevance,
    Found,
    Frequency,
}

/// The filter of «Запросы и релевантность».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rating {
    All,
    Rated(Relevance),
    Unrated,
}

impl Rating {
    pub const ALL: [Self; 5] = [
        Self::All,
        Self::Rated(Relevance::High),
        Self::Rated(Relevance::Medium),
        Self::Rated(Relevance::Low),
        Self::Unrated,
    ];

    pub fn matches(self, phrase: &Phrase) -> bool {
        match self {
            Self::All => true,
            Self::Rated(relevance) => phrase.relevance == Some(relevance),
            Self::Unrated => phrase.relevance.is_none(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct QueriesView {
    pub search: String,
    pub rating: Rating,
    pub sort: QuerySort,
    pub ascending: bool,
}

impl Default for QueriesView {
    fn default() -> Self {
        Self {
            search: String::new(),
            rating: Rating::All,
            sort: QuerySort::Frequency,
            ascending: false,
        }
    }
}

impl QueriesView {
    /// A click on a column: the same column flips descending → ascending,
    /// another starts descending.
    pub fn sort_by(&mut self, sort: QuerySort) {
        self.ascending = self.sort == sort && !self.ascending;
        self.sort = sort;
    }
}

fn relevance_label(relevance: Option<Relevance>) -> &'static str {
    match relevance {
        Some(Relevance::High) => "Высокая",
        Some(Relevance::Medium) => "Средняя",
        Some(Relevance::Low) => "Низкая",
        None => "Не оценена",
    }
}

/// «Запросы и релевантность»: filtered by relevance and search, sorted.
pub fn query_rows<'a>(phrases: &'a [Phrase], view: &QueriesView) -> Vec<&'a Phrase> {
    let needle = js_trim(&view.search).to_lowercase();
    let mut rows: Vec<_> = phrases
        .iter()
        .filter(|p| view.rating.matches(p))
        .filter(|p| p.phrase.to_lowercase().contains(&needle))
        .collect();
    rows.sort_by(|a, b| {
        let order = match view.sort {
            QuerySort::Found => a.counts.total.cmp(&b.counts.total),
            QuerySort::Relevance => ru(relevance_label(a.relevance), relevance_label(b.relevance)),
            QuerySort::Phrase => ru(&a.phrase, &b.phrase),
            QuerySort::Frequency => by_number(frequency(a), frequency(b)),
        };
        directed(order, view.ascending).then_with(|| ru(&a.phrase, &b.phrase))
    });
    rows
}

/// A screen up to this width shows one competitor per page.
pub const NARROW_WIDTH: u32 = 700;

pub fn page_size(narrow: bool) -> usize {
    if narrow { 1 } else { 2 }
}

/// The competitors of a type filter on one page, as indexes of the whole list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColumnsPage {
    pub rows: Vec<usize>,
    pub total: usize,
    pub page: usize,
    pub last_page: usize,
    pub start: usize,
}

pub fn columns_page(
    kinds: impl IntoIterator<Item = ProductCompetitorKind>,
    filter: Option<ProductCompetitorKind>,
    page: usize,
    size: usize,
) -> ColumnsPage {
    let rows: Vec<_> = kinds
        .into_iter()
        .enumerate()
        .filter(|(_, kind)| filter.is_none_or(|filter| filter == *kind))
        .map(|(index, _)| index)
        .collect();
    let last_page = rows.len().div_ceil(size).saturating_sub(1);
    let page = page.min(last_page);
    let start = page * size;
    ColumnsPage {
        total: rows.len(),
        rows: rows.into_iter().skip(start).take(size).collect(),
        page,
        last_page,
        start,
    }
}

/// «Цена»: digits and one decimal separator.
pub fn clean_price(value: &str) -> String {
    let mut separator = false;
    value
        .chars()
        .filter(|c| match c {
            '.' | ',' => !std::mem::replace(&mut separator, true),
            c => c.is_ascii_digit(),
        })
        .collect()
}

fn web_address(raw: &str) -> Option<Url> {
    let scheme = |scheme: &str| {
        raw.get(..scheme.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(scheme))
    };
    if scheme("http://") || scheme("https://") {
        Url::parse(raw).ok()
    } else {
        Url::parse(&format!("https://{raw}")).ok()
    }
}

/// JavaScript `decodeURI`: escaped reserved characters stay, a malformed escape
/// is an error.
fn decode_uri(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] != b'%' {
            decoded.push(bytes[at]);
            at += 1;
            continue;
        }
        let escape = value.get(at + 1..at + 3)?;
        if !escape.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let byte = u8::from_str_radix(escape, 16).ok()?;
        if b";/?:@&=+$,#".contains(&byte) {
            decoded.extend_from_slice(&bytes[at..at + 3]);
        } else {
            decoded.push(byte);
        }
        at += 3;
    }
    String::from_utf8(decoded).ok()
}

/// The address shown in the search preview: host and path without the trailing
/// slash.
pub fn search_url(value: &str) -> String {
    let raw = js_trim(value);
    if raw.is_empty() {
        return String::new();
    }
    web_address(raw)
        .and_then(|url| {
            let path = decode_uri(url.path())?;
            let path = path.strip_suffix('/').unwrap_or(&path);
            Some(format!("{}{path}", url.host_str()?))
        })
        .unwrap_or_default()
}

/// «Открыть источник ↗» of a competitor column: its landing page, else its
/// domain.
pub fn source_url(landing: &str, domain: &str) -> String {
    [landing, domain]
        .into_iter()
        .map(js_trim)
        .find(|value| !value.is_empty())
        .and_then(web_address)
        .map(String::from)
        .unwrap_or_default()
}

/// «Загрузить фото продукта»: JPG, PNG or WebP of at most 12 MB, else the key of
/// the error.
pub fn photo_problem(mime: &str, size: f64) -> Option<&'static str> {
    let known = ["image/jpeg", "image/png", "image/webp"];
    if !known.iter().any(|known| known.eq_ignore_ascii_case(mime)) {
        return Some("invalid");
    }
    (size > 12.0 * 1024.0 * 1024.0).then_some("tooLarge")
}

/// A text of «CTA» with an identity of its own, so that its field stays when
/// another one is removed.
#[derive(Clone, Debug, PartialEq)]
pub struct CtaRow {
    pub id: u32,
    pub value: String,
}

fn next_id(rows: &[CtaRow]) -> u32 {
    rows.iter().map(|row| row.id).max().unwrap_or(0) + 1
}

/// The rows of saved texts; a text that was there keeps its row.
pub fn cta_rows(values: &[String], previous: &[CtaRow]) -> Vec<CtaRow> {
    let mut available = previous.to_vec();
    let mut id = next_id(previous);
    let empty = [String::new()];
    let values = if values.is_empty() { &empty } else { values };
    values
        .iter()
        .map(|value| {
            if let Some(index) = available.iter().position(|row| row.value == *value) {
                return available.remove(index);
            }
            id += 1;
            CtaRow {
                id: id - 1,
                value: value.clone(),
            }
        })
        .collect()
}

pub fn append_cta(rows: &mut Vec<CtaRow>) {
    rows.push(CtaRow {
        id: next_id(rows),
        value: String::new(),
    });
}

#[cfg(test)]
mod tests {
    use guru_contracts::ProductComparisonCounts;

    use super::*;

    fn p(
        key: &str,
        frequency: Option<f64>,
        finished: bool,
        relevance: Option<Relevance>,
        found: u32,
    ) -> Phrase {
        Phrase {
            counts: ProductComparisonCounts {
                direct: 0,
                potential: 0,
                substitute: 0,
                total: found,
                unclassified: 0,
                unrelated: 0,
            },
            finished,
            frequency,
            jtbd: "primary".into(),
            key: key.into(),
            phrase: key.into(),
            relevance,
            selected: false,
        }
    }

    fn key(phrase: Option<&Phrase>) -> Option<&str> {
        phrase.map(|p| p.key.as_str())
    }

    #[test]
    fn picks_the_chosen_phrase_else_unfinished_by_frequency() {
        let list = [
            p("в", Some(10.0), true, None, 0),
            p("б", None, false, None, 0),
            p("а", Some(5.0), false, None, 0),
        ];
        assert_eq!(key(current_phrase(&list, None)), Some("а"));
        assert_eq!(key(current_phrase(&list, Some("в"))), Some("в"));
        assert_eq!(key(current_phrase(&list, Some("нет"))), Some("а"));
        assert_eq!(current_phrase(&[], None), None);
    }

    #[test]
    fn moves_on_only_when_finished_and_rated_or_nobody_found() {
        let rated = |relevance, found| p("a", Some(1.0), true, relevance, found);
        assert!(processed(&rated(Some(Relevance::High), 0)));
        assert!(!processed(&rated(None, 0)));
        assert!(can_go_next(&rated(None, 0), 2));
        assert!(!can_go_next(&rated(None, 1), 2));
        assert!(!can_go_next(&rated(Some(Relevance::Low), 1), 1));
        let list = [
            p("a", Some(1.0), false, None, 0),
            p("b", Some(1.0), false, None, 0),
        ];
        assert_eq!(key(next_phrase(&list, "b")), Some("a"));
        assert_eq!(next_phrase(&[], "b"), None);
    }

    #[test]
    fn queries_filter_search_and_sort() {
        let list = [
            p("пицца", Some(5.0), true, Some(Relevance::High), 2),
            p("суши", Some(10.0), false, None, 0),
            p("паста", None, true, Some(Relevance::Low), 1),
        ];
        let keys = |view: &QueriesView| -> Vec<String> {
            let rows = query_rows(&list, view);
            rows.iter().map(|p| p.key.clone()).collect()
        };
        let mut view = QueriesView::default();
        assert_eq!(keys(&view), ["суши", "пицца", "паста"]);
        view.rating = Rating::Unrated;
        assert_eq!(keys(&view), ["суши"]);
        view = QueriesView {
            search: " П".into(),
            ..Default::default()
        };
        assert_eq!(keys(&view).len(), 2);
        view = QueriesView::default();
        view.sort_by(QuerySort::Found);
        assert!(!view.ascending);
        assert_eq!(keys(&view)[0], "пицца");
        view.sort_by(QuerySort::Found);
        assert!(view.ascending);
        view.sort_by(QuerySort::Phrase);
        assert!(!view.ascending);
    }

    #[test]
    fn pages_the_columns_by_type_and_width() {
        use ProductCompetitorKind::{Direct, Substitute};
        let c = [Direct, Substitute, Direct];
        let page = |rows: &[usize], total, page, last_page, start| ColumnsPage {
            rows: rows.to_vec(),
            total,
            page,
            last_page,
            start,
        };
        assert_eq!(columns_page(c, None, 1, 2), page(&[2], 3, 1, 1, 2));
        assert_eq!(
            columns_page(c, Some(Direct), 5, 2),
            page(&[0, 2], 2, 0, 0, 0)
        );
        assert_eq!((page_size(true), page_size(false)), (1, 2));
        assert_eq!(columns_page(c, None, 2, 1), page(&[2], 3, 2, 2, 2));
        assert_eq!(columns_page([], None, 3, 2), ColumnsPage::default());
    }

    #[test]
    fn normalizes_addresses_and_prices() {
        assert_eq!(clean_price("1 200,5,0 ₽"), "1200,50");
        assert_eq!(search_url("https://dodo.ru/pizza/"), "dodo.ru/pizza");
        assert_eq!(search_url(" dodo.ru "), "dodo.ru");
        assert_eq!(search_url("dodo.ru/%D0%B0%2Fb%20c?q=1"), "dodo.ru/а%2Fb c");
        assert_eq!(search_url("dodo.ru/%zz"), "");
        assert_eq!(search_url("dodo.ru/%+1"), "");
        assert_eq!(search_url(""), "");
        assert_eq!(source_url("", "dodo.ru"), "https://dodo.ru/");
        assert_eq!(source_url(" HTTP://a.ru/x ", "dodo.ru"), "http://a.ru/x");
        assert_eq!(source_url("", ""), "");
    }

    #[test]
    fn takes_jpg_png_or_webp_up_to_12_mb() {
        let limit = 12.0 * 1024.0 * 1024.0;
        assert_eq!(photo_problem("image/jpeg", 1000.0), None);
        assert_eq!(photo_problem("image/webp", limit), None);
        assert_eq!(photo_problem("image/gif", 10.0), Some("invalid"));
        assert_eq!(photo_problem("image/png", limit + 1.0), Some("tooLarge"));
    }

    #[test]
    fn cta_rows_keep_their_identity() {
        let texts = |values: &[&str]| values.iter().map(|v| (*v).to_owned()).collect::<Vec<_>>();
        let ids = |rows: &[CtaRow]| rows.iter().map(|row| row.id).collect::<Vec<_>>();
        assert_eq!(cta_rows(&[], &[])[0].value, "");
        let mut rows = cta_rows(&texts(&["а", "б"]), &[]);
        assert_eq!(ids(&rows), [1, 2]);
        append_cta(&mut rows);
        assert_eq!(ids(&rows), [1, 2, 3]);
        assert_eq!(ids(&cta_rows(&texts(&["б", "в"]), &rows)), [2, 4]);
    }
}

//! Screen-state projections of «Сравнение проектов · Компания». Port of
//! `analytics/comparison-view.ts`. Pure, no IO; the server owns the stored data
//! and the status.

use std::cmp::Ordering;
use std::collections::HashSet;

use guru_contracts::{ComparisonCompetitor, ComparisonPhrase, Kind, Relevance, Uuid};

use super::demand_view::DemandSort;
use crate::forms::serial_save::js_trim;

pub const KINDS: [Kind; 3] = [Kind::Close, Kind::Far, Kind::Neighbor];

/// `localeCompare(…, 'ru')`.
pub(super) fn ru(a: &str, b: &str) -> Ordering {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::JsString::from(a)
            .locale_compare(b, &js_sys::Array::of1(&"ru".into()), &js_sys::Object::new())
            .cmp(&0)
    }
    #[cfg(not(target_arch = "wasm32"))]
    a.cmp(b)
}

pub(super) fn by_number(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

pub(super) fn directed(order: Ordering, ascending: bool) -> Ordering {
    if ascending { order } else { order.reverse() }
}

/// Same rule as the server, for the form's live hints only.
pub fn looks_like_domain(value: &str) -> String {
    let raw = without_protocol(js_trim(value));
    let host = raw.split(['/', '?', '#']).next().unwrap_or_default();
    let host = match host.rsplit_once(':') {
        Some((name, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    };
    let host = host.strip_suffix('.').unwrap_or(host).to_lowercase();
    if host.contains('.') {
        host.strip_prefix("www.").unwrap_or(&host).to_owned()
    } else {
        String::new()
    }
}

fn without_protocol(value: &str) -> &str {
    ["https://", "http://"]
        .into_iter()
        .find_map(|protocol| {
            let head = value.get(..protocol.len())?;
            head.eq_ignore_ascii_case(protocol)
                .then(|| &value[protocol.len()..])
        })
        .unwrap_or(value)
}

/// A bare number is not a site's address.
pub fn is_digits(value: &str) -> bool {
    let digits = without_protocol(js_trim(value));
    let digits = digits.strip_suffix('.').unwrap_or(digits);
    looks_like_domain(value).is_empty()
        && !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
}

/// The competitor which already has the typed domain.
pub fn find_competitor<'a>(
    domain: &str,
    competitors: &'a [ComparisonCompetitor],
) -> Option<&'a ComparisonCompetitor> {
    let host = looks_like_domain(domain);
    if host.is_empty() {
        return None;
    }
    competitors.iter().find(|c| {
        if c.site_domain.is_empty() {
            looks_like_domain(&c.domain) == host
        } else {
            c.site_domain == host
        }
    })
}

/// «Поисковый запрос» order: that of «Ключевые слова компании»; phrases without
/// a frequency are last, ties keep the list order.
pub fn guide_order(phrases: &[ComparisonPhrase], sort: DemandSort) -> Vec<ComparisonPhrase> {
    let mut ordered = phrases.to_vec();
    if sort != DemandSort::None {
        ordered.sort_by(|a, b| match (a.frequency, b.frequency) {
            (Some(a), Some(b)) => directed(by_number(a, b), sort == DemandSort::Asc),
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
        });
    }
    ordered
}

/// The chosen phrase if it still exists, else the first unrated one, else the
/// first.
pub fn current_phrase<'a>(
    ordered: &'a [ComparisonPhrase],
    chosen: Option<&str>,
) -> Option<&'a ComparisonPhrase> {
    chosen
        .and_then(|key| ordered.iter().find(|p| p.key == key))
        .or_else(|| ordered.iter().find(|p| p.relevance.is_none()))
        .or_else(|| ordered.first())
}

/// «Следующий поисковый запрос»: among the unrated (or all) phrases the one
/// after `current`, cyclic.
pub fn next_phrase<'a>(
    ordered: &'a [ComparisonPhrase],
    current: &str,
) -> Option<&'a ComparisonPhrase> {
    let mut choices: Vec<_> = ordered.iter().filter(|p| p.relevance.is_none()).collect();
    if choices.is_empty() {
        choices = ordered.iter().collect();
    }
    let after = choices
        .iter()
        .position(|p| p.key == current)
        .map_or(0, |index| index + 1);
    choices.get(after % choices.len().max(1)).copied()
}

/// The search may move on only when the phrase is finished and rated.
pub fn can_leave(phrase: &ComparisonPhrase) -> bool {
    phrase.finished && phrase.relevance.is_some()
}

pub fn processed(phrases: &[ComparisonPhrase]) -> usize {
    phrases.iter().filter(|p| p.processed).count()
}

// ---- «Компании · N» ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompaniesSort {
    Found,
    Name,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompaniesView {
    pub search: String,
    /// The label of a type; empty shows all.
    pub kind: String,
    pub sort: CompaniesSort,
    pub ascending: bool,
}

impl Default for CompaniesView {
    fn default() -> Self {
        Self {
            search: String::new(),
            kind: String::new(),
            sort: CompaniesSort::Found,
            ascending: false,
        }
    }
}

impl CompaniesView {
    /// The same column flips; «Найден» starts descending, the name ascending.
    pub fn sorted(self, sort: CompaniesSort) -> Self {
        let ascending = if self.sort == sort {
            !self.ascending
        } else {
            sort == CompaniesSort::Name
        };
        Self {
            sort,
            ascending,
            ..self
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompanyRow {
    pub id: Uuid,
    pub title: String,
    pub domain: String,
    pub type_label: String,
    /// Key and text of the phrases it was found by.
    pub queries: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Companies {
    pub rows: Vec<CompanyRow>,
    pub types: Vec<(String, usize)>,
    pub total: usize,
    pub unmatched: Vec<(String, String)>,
}

fn matches(needle: &str, mut values: impl Iterator<Item = String>) -> bool {
    needle.is_empty() || values.any(|value| value.to_lowercase().contains(needle))
}

pub fn companies(
    phrases: &[ComparisonPhrase],
    competitors: &[ComparisonCompetitor],
    type_label: impl Fn(Option<Kind>) -> String,
    view: &CompaniesView,
) -> Companies {
    let needle = js_trim(&view.search).to_lowercase();
    let pair = |p: &ComparisonPhrase| (p.key.clone(), p.value.clone());
    let all: Vec<_> = competitors
        .iter()
        .map(|c| CompanyRow {
            id: c.id,
            title: c.title.clone(),
            domain: if c.site_domain.is_empty() {
                c.domain.clone()
            } else {
                c.site_domain.clone()
            },
            type_label: type_label(c.kind),
            queries: phrases
                .iter()
                .filter(|p| c.found.contains(&p.key))
                .map(pair)
                .collect(),
        })
        .collect();
    let order = KINDS.map(|kind| type_label(Some(kind)));
    let mut types: Vec<(String, usize)> = Vec::new();
    for row in &all {
        match types.iter_mut().find(|(label, _)| *label == row.type_label) {
            Some((_, count)) => *count += 1,
            None => types.push((row.type_label.clone(), 1)),
        }
    }
    types.sort_by_key(|(label, _)| order.iter().position(|l| l == label).unwrap_or(order.len()));
    let linked: HashSet<_> = competitors.iter().flat_map(|c| &c.found).collect();
    let unmatched = phrases
        .iter()
        .filter(|p| !linked.contains(&p.key))
        .map(pair)
        .collect();
    let total = all.len();
    let mut rows: Vec<_> = all
        .into_iter()
        .filter(|row| view.kind.is_empty() || row.type_label == view.kind)
        .filter(|row| {
            matches(
                &needle,
                [&row.title, &row.domain]
                    .into_iter()
                    .chain(row.queries.iter().map(|(_, value)| value))
                    .cloned(),
            )
        })
        .collect();
    rows.sort_by(|a, b| {
        let order = match view.sort {
            CompaniesSort::Name => ru(&a.title, &b.title),
            CompaniesSort::Found => a.queries.len().cmp(&b.queries.len()),
        };
        directed(order, view.ascending)
    });
    Companies {
        rows,
        types,
        total,
        unmatched,
    }
}

// ---- «Запросы и релевантность · N» ----

/// `high`, `medium`, `low` or `unrated`, in the order of the groups.
const RELEVANCE_ORDER: [&str; 4] = ["high", "medium", "low", "unrated"];
pub const UNRATED: &str = "unrated";

fn relevance_key(phrase: &ComparisonPhrase) -> &'static str {
    phrase.relevance.map_or(UNRATED, Relevance::as_str)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QueriesView {
    pub search: String,
    /// A relevance key; empty shows all.
    pub relevance: &'static str,
    /// The sorted number column; `None` is the default order.
    pub sort: Option<Kind>,
    pub ascending: bool,
}

impl QueriesView {
    /// A number column sorts descending, a second click ascending; «Запрос»
    /// returns to the default.
    pub fn sorted(self, column: Option<Kind>) -> Self {
        let ascending = column.is_some() && self.sort == column && !self.ascending;
        Self {
            sort: column,
            ascending,
            ..self
        }
    }
    pub fn active(&self) -> bool {
        !js_trim(&self.search).is_empty() || !self.relevance.is_empty() || self.sort.is_some()
    }
}

pub fn count(phrase: &ComparisonPhrase, kind: Kind) -> u32 {
    match kind {
        Kind::Close => phrase.counts.close,
        Kind::Far => phrase.counts.far,
        Kind::Neighbor => phrase.counts.neighbor,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Queries {
    /// With close competitors, only with others, without any.
    pub outcome: [usize; 3],
    pub counts: Vec<(&'static str, usize)>,
    /// Relevance and the keys of its phrases.
    pub groups: Vec<(&'static str, Vec<String>)>,
    pub shown: usize,
    pub total: usize,
}

pub fn queries(
    phrases: &[ComparisonPhrase],
    competitors: &[ComparisonCompetitor],
    view: &QueriesView,
) -> Queries {
    let mut outcome = [0; 3];
    for p in phrases {
        outcome[if p.counts.close > 0 {
            0
        } else if p.counts.far > 0 || p.counts.neighbor > 0 {
            1
        } else {
            2
        }] += 1;
    }
    let needle = js_trim(&view.search).to_lowercase();
    let mut filtered: Vec<_> = phrases
        .iter()
        .filter(|p| view.relevance.is_empty() || relevance_key(p) == view.relevance)
        .filter(|p| {
            let names = competitors
                .iter()
                .filter(|c| c.found.contains(&p.key))
                .map(|c| c.title.clone());
            matches(&needle, std::iter::once(p.value.clone()).chain(names))
        })
        .collect();
    filtered.sort_by(|a, b| {
        let chosen = view.sort.map_or(Ordering::Equal, |kind| {
            directed(count(a, kind).cmp(&count(b, kind)), view.ascending)
        });
        KINDS.into_iter().fold(chosen, |order, kind| {
            order.then(count(b, kind).cmp(&count(a, kind)))
        })
    });
    let of = |key: &str| phrases.iter().filter(|p| relevance_key(p) == key).count();
    let counts: Vec<_> = RELEVANCE_ORDER
        .into_iter()
        .map(|key| (key, of(key)))
        .filter(|(_, count)| *count > 0)
        .collect();
    let groups = counts
        .iter()
        .map(|(key, _)| {
            let rows = filtered.iter().filter(|p| relevance_key(p) == *key);
            (*key, rows.map(|p| p.key.clone()).collect::<Vec<_>>())
        })
        .filter(|(_, rows)| !rows.is_empty())
        .collect();
    Queries {
        outcome,
        counts,
        groups,
        shown: filtered.len(),
        total: phrases.len(),
    }
}

/// Table cell: empty when not searched, «–» for 0.
pub fn cell(phrase: &ComparisonPhrase, kind: Kind) -> String {
    if !phrase.finished && phrase.counts.total == 0 {
        return String::new();
    }
    match count(phrase, kind) {
        0 => "–".to_owned(),
        count => count.to_string(),
    }
}

// ---- «Сравнение · Компания» ----

/// «Что вставить в Яндекс»: high, medium, unrated, low; frequency descending;
/// text.
pub fn yandex_order(phrases: &[ComparisonPhrase]) -> Vec<&ComparisonPhrase> {
    let rank = |p: &ComparisonPhrase| match p.relevance {
        Some(Relevance::High) => 0,
        Some(Relevance::Medium) => 1,
        None => 2,
        Some(Relevance::Low) => 3,
    };
    let frequency = |p: &ComparisonPhrase| p.frequency.unwrap_or(-1.0);
    let mut ordered: Vec<_> = phrases.iter().collect();
    ordered.sort_by(|a, b| {
        rank(a)
            .cmp(&rank(b))
            .then_with(|| by_number(frequency(b), frequency(a)))
            .then_with(|| ru(&a.value, &b.value))
    });
    ordered
}

const PAGE_SIZE: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Columns {
    pub counts: Vec<(Kind, usize)>,
    pub filter: Option<Kind>,
    pub rows: Vec<Uuid>,
    pub page: usize,
    pub last_page: usize,
    pub start: usize,
    pub end: usize,
    pub count: usize,
}

/// Competitors of the type filter and page; a type without competitors falls
/// back to «Все».
pub fn columns(competitors: &[ComparisonCompetitor], filter: Option<Kind>, page: usize) -> Columns {
    let counts: Vec<_> = KINDS
        .into_iter()
        .map(|kind| {
            let of = competitors.iter().filter(|c| c.kind == Some(kind));
            (kind, of.count())
        })
        .filter(|(_, count)| *count > 0)
        .collect();
    let filter = filter.filter(|kind| counts.iter().any(|(k, _)| k == kind));
    let rows: Vec<_> = competitors
        .iter()
        .filter(|c| filter.is_none() || c.kind == filter)
        .map(|c| c.id)
        .collect();
    let count = rows.len();
    let last_page = count.div_ceil(PAGE_SIZE).saturating_sub(1);
    let page = page.min(last_page);
    let start = page * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(count);
    Columns {
        counts,
        filter,
        rows: rows[start..end].to_vec(),
        page,
        last_page,
        start,
        end,
        count,
    }
}

/// `{start+1}–{end}` options of the page select.
pub fn page_options(count: usize) -> Vec<String> {
    (0..count)
        .step_by(PAGE_SIZE)
        .map(|start| format!("{}–{}", start + 1, (start + PAGE_SIZE).min(count)))
        .collect()
}

/// The cases of `comparison-view.test.ts`.
#[cfg(test)]
mod tests {
    use guru_contracts::Counts;

    use super::*;

    fn p(key: &str) -> ComparisonPhrase {
        ComparisonPhrase {
            counts: Counts {
                close: 0,
                far: 0,
                neighbor: 0,
                total: 0,
                unclassified: 0,
            },
            finished: false,
            frequency: None,
            key: key.into(),
            processed: false,
            relevance: None,
            selected: false,
            value: key.into(),
        }
    }
    fn rated(key: &str, relevance: Relevance) -> ComparisonPhrase {
        ComparisonPhrase {
            relevance: Some(relevance),
            ..p(key)
        }
    }
    fn frequent(key: &str, frequency: f64) -> ComparisonPhrase {
        ComparisonPhrase {
            frequency: Some(frequency),
            ..p(key)
        }
    }
    fn c(id: u128, kind: Option<Kind>, found: &[&str]) -> ComparisonCompetitor {
        ComparisonCompetitor {
            differentiate: String::new(),
            domain: String::new(),
            found: found.iter().map(|key| (*key).into()).collect(),
            id: Uuid::from_u128(id),
            kind,
            name: String::new(),
            positioning: String::new(),
            serp_description: String::new(),
            serp_title: String::new(),
            site_domain: format!("{id}.ru"),
            strengths: String::new(),
            takeaway: String::new(),
            title: id.to_string(),
            weaknesses: String::new(),
        }
    }
    fn label(kind: Option<Kind>) -> String {
        kind.map_or("none", Kind::as_str).to_owned()
    }
    fn keys<'a>(phrases: impl IntoIterator<Item = &'a ComparisonPhrase>) -> Vec<&'a str> {
        phrases.into_iter().map(|p| p.key.as_str()).collect()
    }

    #[test]
    fn domains_follow_the_server_rule() {
        for (typed, host) in [
            (" HTTPS://www.Example.ru:8080/a?b ", "example.ru"),
            ("example.ru.", "example.ru"),
            ("example.ru:x", "example.ru:x"),
            ("12345", ""),
            ("https://", ""),
            ("пример.рф/#a", "пример.рф"),
        ] {
            assert_eq!(looks_like_domain(typed), host, "{typed}");
        }
        assert!(is_digits(" http://123. ") && is_digits("5"));
        assert!(!is_digits("") && !is_digits("1.2") && !is_digits("a1"));
        let list = [c(1, None, &[])];
        assert!(find_competitor("www.1.ru", &list).is_some());
        assert!(find_competitor("", &list).is_none());
    }

    #[test]
    fn guide_orders_like_the_demand_list() {
        let rows = [
            frequent("a", 10.0),
            p("b"),
            frequent("c", 30.0),
            frequent("d", 10.0),
            frequent("e", 0.0),
        ];
        let order = |sort| guide_order(&rows, sort);
        assert_eq!(keys(&order(DemandSort::Desc)), ["c", "a", "d", "e", "b"]);
        assert_eq!(keys(&order(DemandSort::Asc)), ["e", "a", "d", "c", "b"]);
        assert_eq!(keys(&order(DemandSort::None)), ["a", "b", "c", "d", "e"]);
    }

    #[test]
    fn guide_goes_through_the_unrated_phrases() {
        let ordered = [rated("пицца", Relevance::High), p("суши"), p("купить")];
        let current = |chosen| current_phrase(&ordered, chosen).map(|p| p.key.as_str());
        assert_eq!(current(None), Some("суши"));
        assert_eq!(current(Some("пицца")), Some("пицца"));
        assert_eq!(current(Some("нет")), Some("суши"));
        assert_eq!(current_phrase(&[], None), None);
        let next = |key| next_phrase(&ordered, key).map(|p| p.key.as_str());
        assert_eq!(next("суши"), Some("купить"));
        assert_eq!(next("купить"), Some("суши"));
        assert_eq!(next("пицца"), Some("суши"));
        let one = [rated("a", Relevance::Low)];
        assert_eq!(next_phrase(&one, "a").map(|p| p.key.as_str()), Some("a"));
        assert_eq!(next_phrase(&[], "a"), None);
        let finished = |phrase| ComparisonPhrase {
            finished: true,
            ..phrase
        };
        assert!(!can_leave(&finished(p("a"))));
        assert!(can_leave(&finished(rated("a", Relevance::Low))));
    }

    #[test]
    fn companies_sort_filter_and_list_unmatched_phrases() {
        let phrases = [p("a"), p("b"), p("c")];
        let list = [
            c(1, Some(Kind::Far), &["a"]),
            c(2, Some(Kind::Close), &["a", "b"]),
            c(3, None, &[]),
        ];
        let view = |view: &CompaniesView| companies(&phrases, &list, label, view);
        let titles = |r: &Companies| r.rows.iter().map(|r| r.title.clone()).collect::<Vec<_>>();
        let r = view(&CompaniesView::default());
        assert_eq!(titles(&r), ["2", "1", "3"]);
        assert_eq!(r.unmatched, [("c".to_owned(), "c".to_owned())]);
        assert_eq!(
            r.types.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>(),
            ["close", "far", "none"]
        );
        let far = CompaniesView {
            kind: "far".into(),
            ..Default::default()
        };
        assert_eq!(titles(&view(&far)), ["1"]);
        let search = CompaniesView {
            search: " B".into(),
            ..Default::default()
        };
        assert_eq!(titles(&view(&search)), ["2"]);
        assert!(
            CompaniesView::default()
                .sorted(CompaniesSort::Found)
                .ascending
        );
        assert!(
            CompaniesView::default()
                .sorted(CompaniesSort::Name)
                .ascending
        );
    }

    #[test]
    fn queries_count_group_and_sort() {
        let counted = |mut phrase: ComparisonPhrase, close, far| {
            phrase.counts.close = close;
            phrase.counts.far = far;
            phrase.counts.total = close + far;
            phrase
        };
        let phrases = [
            counted(rated("a", Relevance::Low), 0, 1),
            counted(p("b"), 2, 0),
            ComparisonPhrase {
                finished: true,
                ..rated("c", Relevance::Low)
            },
            p("d"),
        ];
        let r = queries(&phrases, &[], &QueriesView::default());
        assert_eq!(r.outcome, [1, 1, 2]);
        assert_eq!(r.counts, [("low", 2), ("unrated", 2)]);
        assert_eq!(
            r.groups,
            [
                ("low", vec!["a".to_owned(), "c".to_owned()]),
                ("unrated", vec!["b".to_owned(), "d".to_owned()])
            ]
        );
        assert_eq!(cell(&phrases[3], Kind::Close), "");
        assert_eq!(cell(&phrases[2], Kind::Close), "–");
        assert_eq!(cell(&phrases[1], Kind::Close), "2");
        let far = QueriesView::default().sorted(Some(Kind::Far));
        assert!(far.sort == Some(Kind::Far) && !far.ascending && far.active());
        assert!(far.clone().sorted(Some(Kind::Far)).ascending);
        assert_eq!(far.sorted(None), QueriesView::default());
        // The filter does not change the number of the unrated phrases.
        let search = QueriesView {
            search: "a".into(),
            ..Default::default()
        };
        let r = queries(&phrases, &[], &search);
        assert_eq!((r.shown, r.counts[1]), (1, ("unrated", 2)));
    }

    #[test]
    fn columns_page_by_three_and_drop_an_empty_filter() {
        let phrases = [
            rated("l", Relevance::Low),
            p("u"),
            rated("h", Relevance::High),
            rated("m", Relevance::Medium),
        ];
        assert_eq!(keys(yandex_order(&phrases)), ["h", "m", "u", "l"]);
        let list: Vec<_> = (1..=4)
            .map(|id| c(id, Some(if id == 4 { Kind::Far } else { Kind::Close }), &[]))
            .collect();
        let view = columns(&list, None, 1);
        assert_eq!(
            (view.start, view.end, view.page, view.last_page, view.count),
            (3, 4, 1, 1, 4)
        );
        assert_eq!(columns(&list, Some(Kind::Neighbor), 0).filter, None);
        assert_eq!(
            columns(&list, Some(Kind::Far), 7).rows,
            [Uuid::from_u128(4)]
        );
        assert!(columns(&[], None, 0).rows.is_empty());
        assert_eq!(page_options(4), ["1–3", "4–4"]);
    }
}

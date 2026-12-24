//! Gate 1 «Спрос, ценность, позиционирование · Продукт/Услуга» → «Семантика и спрос»: one list of the product's
//! phrases (confirmed Gate 0 keywords, page semantics, phrases added to the analysis), their metrics, JTBD buckets,
//! totals and benchmarks. docs/domain/01-gates-0-2.md «Спрос, ценность, позиционирование · Продукт/Услуга».

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::demand::{Metric, Values, parse_unit_number, totals};
use crate::gate0::BlockStatus;

/// `GATE1_GROUPING_STOP_WORDS_V266`.
const STOP_WORDS: &[&str] = &[
    "и",
    "или",
    "но",
    "а",
    "да",
    "не",
    "ни",
    "что",
    "чтобы",
    "как",
    "когда",
    "где",
    "кто",
    "это",
    "тот",
    "та",
    "те",
    "для",
    "при",
    "по",
    "на",
    "в",
    "во",
    "из",
    "от",
    "до",
    "к",
    "ко",
    "с",
    "со",
    "у",
    "о",
    "об",
    "обо",
    "за",
    "над",
    "под",
    "про",
    "через",
    "без",
    "между",
    "после",
    "перед",
    "уже",
    "ещё",
    "же",
    "бы",
    "ли",
    "мы",
    "вы",
    "они",
    "он",
    "она",
    "оно",
    "мой",
    "твой",
    "ваш",
    "наш",
    "их",
    "его",
    "её",
    "один",
    "одна",
    "одно",
    "два",
    "купить",
    "цена",
    "заказать",
    "года",
    "год",
    "лет",
    "товар",
    "товары",
    "услуга",
    "услуги",
];

/// `GATE1_JTBD_STRUCTURAL_WORDS_V267`: words of the JTBD template, never concepts.
const STRUCTURAL_WORDS: &[&str] = &[
    "клиент",
    "клиента",
    "клиенты",
    "хочет",
    "хотят",
    "хотеть",
    "получить",
    "получает",
    "результат",
    "результаты",
    "нужно",
    "нужен",
    "нужна",
    "потребность",
    "возникает",
    "возникла",
    "выбрать",
    "выбор",
    "ищет",
    "найти",
    "сделать",
    "становится",
    "стало",
    "помогает",
    "позволит",
    "ради",
    "новому",
    "порадовать",
    "получатель",
    "получателя",
    "ошибиться",
    "году",
];

/// `guruGate1GroupingStemV266` endings, longest first as legacy lists them.
const ENDINGS: &[&str] = &[
    "иями", "ями", "ами", "ого", "ему", "ому", "ыми", "ими", "ая", "яя", "ое", "ее", "ые", "ие",
    "ый", "ий", "ой", "ую", "юю", "ов", "ев", "ом", "ем", "ам", "ям", "ах", "ях", "ы", "и", "а",
    "я", "у", "ю", "е", "о",
];

fn ignored(word: &str) -> bool {
    STOP_WORDS.contains(&word) || STRUCTURAL_WORDS.contains(&word)
}

fn digits(word: &str) -> bool {
    word.chars().all(|c| c.is_ascii_digit())
}

/// A word without its case ending; words shorter than 4 letters and numbers have none (`guruGate1GroupingStemV266`).
fn stem(word: &str) -> String {
    if word.is_empty() || digits(word) || word.chars().count() < 4 {
        return String::new();
    }
    let len = word.chars().count();
    ENDINGS
        .iter()
        .find(|e| word.ends_with(*e) && len - e.chars().count() >= 4)
        .map_or_else(
            || word.to_owned(),
            |e| word[..word.len() - e.len()].to_owned(),
        )
}

/// `guruGate1JtbdConceptCoreV267`.
fn core(word: &str) -> String {
    if word.chars().count() == 4 && digits(word) {
        return word.to_owned();
    }
    if digits(word) || word.chars().count() < 4 || word.starts_with("связан") {
        return String::new();
    }
    for (prefix, core) in [
        ("подар", "подар"),
        ("коз", "коз"),
        ("символ", "символ"),
        ("новогод", "новогод"),
        ("авторск", "авторск"),
    ] {
        if word.starts_with(prefix) {
            return core.to_owned();
        }
    }
    stem(word)
}

/// Concept cores of a text (`guruGate1JtbdConceptTokensV267`): lower case, `ё` → `е`, stop and template words
/// dropped.
pub fn concept_cores(text: &str) -> Vec<String> {
    let lowered = text.to_lowercase().replace('ё', "е");
    let mut out: Vec<String> = Vec::new();
    for word in lowered
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        if ignored(word) {
            continue;
        }
        let c = core(word);
        if c.is_empty() || ignored(&c) || out.contains(&c) {
            continue;
        }
        out.push(c);
    }
    out
}

/// Cores that put a phrase into JTBD №1 automatically (`guruGate1PrimaryJtbdMatchV267`): the main JTBD's and the
/// product name's concepts (the name only with a main JTBD), without the category name's.
pub fn primary_cores(main_jtbd: &str, product: &str, category: &str) -> HashSet<String> {
    let category: HashSet<String> = concept_cores(category).into_iter().collect();
    let mut cores: Vec<String> = concept_cores(main_jtbd);
    if !main_jtbd.trim().is_empty() {
        cores.extend(concept_cores(product));
    }
    cores
        .into_iter()
        .filter(|c| !category.contains(c))
        .collect()
}

/// Whether a phrase shares a concept with the main JTBD.
pub fn matches_primary(phrase: &str, cores: &HashSet<String>) -> bool {
    concept_cores(phrase).iter().any(|c| cores.contains(c))
}

/// Where the user put a phrase («JTBD» select).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assignment {
    Primary,
    Pending,
    Additional(Option<Uuid>),
    Company,
}

impl Assignment {
    pub fn key(self) -> &'static str {
        match self {
            Assignment::Primary => "primary",
            Assignment::Pending => "pending",
            Assignment::Additional(_) => "additional",
            Assignment::Company => "company",
        }
    }

    pub fn from_stored(target: &str, additional: Option<Uuid>) -> Option<Assignment> {
        Some(match target {
            "primary" => Assignment::Primary,
            "pending" => Assignment::Pending,
            "additional" => Assignment::Additional(additional),
            "company" => Assignment::Company,
            _ => return None,
        })
    }
}

/// The JTBD group of a phrase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Bucket {
    Primary,
    Additional(Uuid),
    /// «Вне JTBD».
    Pending,
    Company,
}

impl Bucket {
    /// `primary`, `additional:<id>`, `pending`, `company`.
    pub fn key(self) -> String {
        match self {
            Bucket::Primary => "primary".to_owned(),
            Bucket::Additional(id) => format!("additional:{id}"),
            Bucket::Pending => "pending".to_owned(),
            Bucket::Company => "company".to_owned(),
        }
    }

    pub fn parse(key: &str) -> Option<Bucket> {
        match key {
            "primary" => Some(Bucket::Primary),
            "pending" => Some(Bucket::Pending),
            "company" => Some(Bucket::Company),
            _ => key
                .strip_prefix("additional:")
                .and_then(|id| id.parse().ok())
                .map(Bucket::Additional),
        }
    }

    /// The assignment a choice stores.
    pub fn assignment(self) -> Assignment {
        match self {
            Bucket::Primary => Assignment::Primary,
            Bucket::Additional(id) => Assignment::Additional(Some(id)),
            Bucket::Pending => Assignment::Pending,
            Bucket::Company => Assignment::Company,
        }
    }
}

/// `guruGate1JtbdBucketV274` for one phrase. `known`: the phrase is stored in the analysis or confirmed in a
/// keyword foundation (other phrases, like page semantics only, stay «Вне JTBD»). An assignment to a removed JTBD
/// falls back to «Вне JTBD».
pub fn bucket(
    known: bool,
    assignment: Option<Assignment>,
    auto_primary: bool,
    additional: &[Uuid],
) -> Bucket {
    if !known {
        return Bucket::Pending;
    }
    match assignment {
        Some(Assignment::Primary) => Bucket::Primary,
        Some(Assignment::Pending) => Bucket::Pending,
        Some(Assignment::Company) => Bucket::Company,
        Some(Assignment::Additional(Some(id))) if additional.contains(&id) => {
            Bucket::Additional(id)
        }
        Some(Assignment::Additional(_)) => Bucket::Pending,
        None if auto_primary => Bucket::Primary,
        None => Bucket::Pending,
    }
}

/// The JTBD filter: «Все», «JTBD №k», «Вне JTBD».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    Bucket(Bucket),
    /// Not in JTBD №1 nor an additional JTBD (unassigned and «Компания»).
    Outside,
}

impl Filter {
    pub fn includes(self, bucket: Bucket) -> bool {
        match self {
            Filter::All => true,
            Filter::Bucket(b) => b == bucket,
            Filter::Outside => matches!(bucket, Bucket::Pending | Bucket::Company),
        }
    }
}

/// «N фраз» with the Russian plural (`g1pdPhraseCountV2`).
pub fn phrase_count(n: usize) -> String {
    let (last_two, last) = (n % 100, n % 10);
    let word = if (11..=14).contains(&last_two) {
        "фраз"
    } else if last == 1 {
        "фраза"
    } else if (2..=4).contains(&last) {
        "фразы"
    } else {
        "фраз"
    };
    format!("{n} {word}")
}

/// «N фраз · N в JTBD · N вне JTBD · N без оценки релевантности».
pub fn summary(all: usize, outside: usize, unrated: usize) -> String {
    format!(
        "{} · {} в JTBD · {outside} вне JTBD · {unrated} без оценки релевантности",
        phrase_count(all),
        all - outside
    )
}

/// The CTR benchmark (`guruGate1GroupBenchmarksV277`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Insufficient,
    Ready,
    Attention,
    Problem,
    Info,
}

/// One benchmark line under the totals.
#[derive(Debug, Clone, PartialEq, Serialize, utoipa::ToSchema)]
pub struct Benchmark {
    pub kind: &'static str,
    pub level: Level,
    pub title: String,
    /// Smaller explanation lines.
    pub notes: Vec<String>,
}

/// `GATE1_LOW_RELIABILITY_HINT_V281`.
pub const LOW_RELIABILITY_HINT: &str = "Небольшой объём — не проблема для исправления, а честный сигнал о размере спроса под именно эту формулировку. Не пытайтесь искусственно раздуть список фраз: либо ищите другие JTBD/формулировки, либо подключайте каналы, не зависящие от точной фразы (РСЯ, соцсети, маркетплейсы).";

/// `guruGate1PercentV277`.
pub fn percent(value: f64) -> String {
    let v = (value * 100.0).round() / 100.0 + 0.0;
    if v.fract() == 0.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.2}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}

/// Queries without impressions (`guruGate1DemandAnomalyV277`).
pub fn anomaly(values: &Values) -> bool {
    parse_unit_number(&values[Metric::QueryCount.index()]) > 0.0
        && parse_unit_number(&values[Metric::Vol.index()]) == 0.0
}

/// The product price from «Карточка товара» «Цена» (`guruGate1ProductPriceV277`): the first number, 0 without one.
pub fn product_price(raw: &str) -> f64 {
    let text = raw.replace(['\u{a0}', '\u{202f}'], " ");
    let chars: Vec<char> = text.chars().collect();
    let Some(start) = chars.iter().position(char::is_ascii_digit) else {
        return 0.0;
    };
    let mut end = start;
    while end < chars.len() {
        let c = chars[end];
        let next_digit = chars.get(end + 1).is_some_and(char::is_ascii_digit);
        if c.is_ascii_digit() || ((c == ' ' || c == '.' || c == ',') && next_digit) {
            end += 1;
        } else {
            break;
        }
    }
    let value = parse_unit_number(&chars[start..end].iter().collect::<String>());
    if value > 0.0 { value } else { 0.0 }
}

/// The benchmark lines under «Итого по выборке» (`guruGate1GroupBenchmarksHtmlV277`).
pub fn benchmarks(rows: &[Values], price: f64) -> Vec<Benchmark> {
    let total = totals(rows);
    let get = |m: Metric| total[m.index()].unwrap_or(0.0);
    let (vol, clicks) = (get(Metric::Vol), get(Metric::ForecastClicks));
    let count = rows.len();
    let reliable = rows
        .iter()
        .filter(|r| parse_unit_number(&r[Metric::Vol.index()]) >= 50.0)
        .count();
    let ctr = (vol > 0.0).then_some(clicks / vol * 100.0);
    let (level, message) = match ctr {
        None => (Level::Insufficient, "Недостаточно данных для CTR"),
        Some(c) if c >= 10.0 => (
            Level::Ready,
            "Здоровый CTR, близко к верхнему рекламному блоку",
        ),
        Some(c) if c >= 5.0 => (Level::Attention, "Средний CTR"),
        Some(_) => (
            Level::Problem,
            "Низкий CTR — возможно, фразы слишком общие или не соответствуют объявлению",
        ),
    };
    let mut out = vec![match ctr {
        None => Benchmark {
            kind: "ctr",
            level,
            title: message.to_owned(),
            notes: vec![],
        },
        Some(c) => Benchmark {
            kind: "ctr",
            level,
            title: format!("CTR группы: {}%", percent(c)),
            notes: vec![message.to_owned()],
        },
    }];
    let mut notes = Vec::new();
    if reliable == 0 {
        notes.push("Все данные группы ориентировочные, не окончательные".to_owned());
    }
    if count > 0 && reliable * 2 < count {
        notes.push(LOW_RELIABILITY_HINT.to_owned());
    }
    out.push(Benchmark {
        kind: "reliability",
        level: if reliable == 0 {
            Level::Attention
        } else {
            Level::Info
        },
        title: format!("Фраз с показами ≥ 50: {reliable} из {count}"),
        notes,
    });
    let (level, title) = if count < 5 {
        (
            Level::Attention,
            "Меньше рекомендуемого минимума (5-15 фраз) — возможно, стоит найти ещё фразы под этот JTBD".to_owned(),
        )
    } else if count > 15 {
        (
            Level::Attention,
            format!(
                "Размер группы: {count} фраз — больше рекомендуемого диапазона (5-15 фраз), возможно, группу стоит разделить"
            ),
        )
    } else {
        (
            Level::Ready,
            format!("Размер группы: {count} фраз — рекомендуемый диапазон (5-15 фраз)"),
        )
    };
    out.push(Benchmark {
        kind: "size",
        level,
        title,
        notes: vec![],
    });
    if price > 0.0 {
        let share = total[Metric::ClickPrice.index()].map(|p| p / price * 100.0);
        out.push(Benchmark {
            kind: "price",
            level: Level::Info,
            title: match share {
                None => "Недостаточно данных для оценки цены клика относительно цены товара".to_owned(),
                Some(s) => format!("Цена клика ≈ {}% от цены товара", percent(s)),
            },
            notes: vec![
                "Справочно. Не показывает выгодность — для этого нужны реальные данные конверсии (Gate 4).".to_owned(),
            ],
        });
    }
    let anomalies = rows.iter().filter(|r| anomaly(r)).count();
    out.push(if anomalies > 0 {
        Benchmark {
            kind: "anomalies",
            level: Level::Attention,
            title: format!("Аномалии: {anomalies}"),
            notes: vec![
                "Запросы есть, а показы отсутствуют — разверните список и перепроверьте отмеченные фразы вручную."
                    .to_owned(),
            ],
        }
    } else {
        Benchmark {
            kind: "anomalies",
            level: Level::Ready,
            title: "Аномалии: не обнаружены".to_owned(),
            notes: vec![],
        }
    });
    out
}

/// What the block's readiness reads (`guruGate1SelectedProductCompletionV282`).
#[derive(Debug, Clone, Default)]
pub struct CompletionInput<'a> {
    /// Phrases in the product's Gate 0 keyword foundation (any status).
    pub foundation_total: usize,
    /// Confirmed phrases owned by the product.
    pub confirmed: usize,
    /// Metrics of the phrases stored in the analysis.
    pub stored: Vec<&'a Values>,
    pub main_jtbd: &'a str,
}

/// «N из 3 блоков готово» and the status: Фундамент (a confirmed phrase), Спрос (stored rows with metrics, all
/// filled), JTBD (the main JTBD written). Started with any phrase, metric or main JTBD.
pub fn completion(input: &CompletionInput<'_>) -> (usize, BlockStatus) {
    let with_metrics: Vec<&&Values> = input
        .stored
        .iter()
        .filter(|v| v.iter().any(|x| !x.trim().is_empty()))
        .collect();
    let foundation = input.confirmed > 0;
    let demand = !with_metrics.is_empty()
        && with_metrics
            .iter()
            .all(|v| v.iter().all(|x| !x.trim().is_empty()));
    let jtbd = !input.main_jtbd.trim().is_empty();
    let completed = [foundation, demand, jtbd]
        .into_iter()
        .filter(|x| *x)
        .count();
    let touched = input.foundation_total > 0 || !with_metrics.is_empty() || jtbd;
    let status = if completed == 3 {
        BlockStatus::Ready
    } else if touched {
        BlockStatus::InProgress
    } else {
        BlockStatus::NotStarted
    };
    (completed, status)
}

/// Counts per tab: «Все», each bucket, «Вне JTBD».
pub fn counts(buckets: &[Bucket]) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    out.insert("all".to_owned(), buckets.len());
    out.insert(
        "outside".to_owned(),
        buckets
            .iter()
            .filter(|b| Filter::Outside.includes(**b))
            .count(),
    );
    for b in buckets {
        *out.entry(b.key()).or_insert(0) += 1;
    }
    out
}

/// docs «Семантика и спрос · Принадлежность»: where a phrase stands — in a JTBD group (JTBD №1 or an additional
/// one, chosen or by concept), in the «Семантика страницы» of the product's page, both, or neither («Вне JTBD» and
/// «Компания» are not JTBD).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductDemandMembership)]
pub enum Membership {
    Jtbd,
    Page,
    Both,
    Neither,
}

pub fn membership(bucket: Bucket, on_page: bool) -> Membership {
    let jtbd = matches!(bucket, Bucket::Primary | Bucket::Additional(_));
    match (jtbd, on_page) {
        (true, true) => Membership::Both,
        (true, false) => Membership::Jtbd,
        (false, true) => Membership::Page,
        (false, false) => Membership::Neither,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(vol: &str, queries: &str, clicks: &str, price: &str) -> Values {
        [vol, queries, clicks, price, "", ""].map(str::to_owned)
    }

    /// docs «Семантика и спрос · JTBD №1»: concepts of the JTBD and the product name, not the category's.
    #[test]
    fn primary_match() {
        let cores = primary_cores(
            "Когда нужен подарок, клиент хочет найти пиццу, чтобы порадовать",
            "Маргарита",
            "Пицца",
        );
        assert!(cores.contains("подар") && cores.contains("маргарит"));
        assert!(!cores.contains("пицц"), "{cores:?}");
        assert!(matches_primary("пицца маргарита на дом", &cores));
        assert!(matches_primary("подарочный набор", &cores));
        assert!(!matches_primary("пицца москва", &cores));
        assert!(primary_cores("", "Маргарита", "").is_empty());
        assert_eq!(concept_cores("Купить 2024 Ёлки"), vec!["2024", "елки"]);
    }

    /// docs «Семантика и спрос · Принадлежность».
    #[test]
    fn membership_of_a_phrase() {
        let a = Uuid::from_u128(1);
        assert_eq!(membership(Bucket::Primary, false), Membership::Jtbd);
        assert_eq!(membership(Bucket::Additional(a), true), Membership::Both);
        assert_eq!(membership(Bucket::Pending, true), Membership::Page);
        assert_eq!(membership(Bucket::Company, true), Membership::Page);
        assert_eq!(membership(Bucket::Company, false), Membership::Neither);
        assert_eq!(membership(Bucket::Pending, false), Membership::Neither);
    }

    /// docs «Семантика и спрос · buckets».
    #[test]
    fn buckets() {
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        assert_eq!(
            bucket(false, Some(Assignment::Primary), true, &[a]),
            Bucket::Pending
        );
        assert_eq!(bucket(true, None, true, &[a]), Bucket::Primary);
        assert_eq!(
            bucket(true, Some(Assignment::Pending), true, &[a]),
            Bucket::Pending
        );
        assert_eq!(
            bucket(true, Some(Assignment::Additional(Some(a))), false, &[a]),
            Bucket::Additional(a)
        );
        assert_eq!(
            bucket(true, Some(Assignment::Additional(Some(b))), false, &[a]),
            Bucket::Pending
        );
        assert_eq!(
            bucket(true, Some(Assignment::Company), true, &[]),
            Bucket::Company
        );
        assert_eq!(
            Bucket::parse(&Bucket::Additional(a).key()),
            Some(Bucket::Additional(a))
        );
        assert!(
            Filter::Outside.includes(Bucket::Company) && !Filter::Outside.includes(Bucket::Primary)
        );
        let c = counts(&[Bucket::Primary, Bucket::Pending, Bucket::Company]);
        assert_eq!((c["all"], c["outside"], c["primary"]), (3, 2, 1));
    }

    #[test]
    fn texts() {
        assert_eq!(phrase_count(0), "0 фраз");
        assert_eq!(phrase_count(1), "1 фраза");
        assert_eq!(phrase_count(3), "3 фразы");
        assert_eq!(phrase_count(12), "12 фраз");
        assert_eq!(phrase_count(21), "21 фраза");
        assert_eq!(
            summary(5, 2, 4),
            "5 фраз · 3 в JTBD · 2 вне JTBD · 4 без оценки релевантности"
        );
        assert_eq!(percent(12.5), "12.5");
        assert_eq!(percent(10.0), "10");
        assert_eq!(product_price("от 1 290,50 ₽"), 1290.5);
        assert_eq!(product_price("договорная"), 0.0);
    }

    /// docs «Семантика и спрос · benchmarks» (`guruGate1GroupBenchmarksV277`).
    #[test]
    fn benchmark_lines() {
        let empty = benchmarks(&[], 0.0);
        assert_eq!(empty[0].title, "Недостаточно данных для CTR");
        assert_eq!(empty[1].title, "Фраз с показами ≥ 50: 0 из 0");
        assert_eq!(
            empty[1].notes,
            vec!["Все данные группы ориентировочные, не окончательные"]
        );
        assert!(empty[2].title.starts_with("Меньше рекомендуемого минимума"));
        assert_eq!(empty[3].title, "Аномалии: не обнаружены");
        let rows = vec![row("100", "5", "12", "20"), row("0", "3", "", "")];
        let b = benchmarks(&rows, 200.0);
        assert_eq!(b[0].title, "CTR группы: 12%");
        assert_eq!(b[0].level, Level::Ready);
        assert_eq!(b[1].title, "Фраз с показами ≥ 50: 1 из 2");
        assert!(b[1].notes.is_empty());
        assert_eq!(b[3].title, "Цена клика ≈ 10% от цены товара");
        assert_eq!(b[4].title, "Аномалии: 1");
    }

    /// docs «Спрос, ценность, позиционирование · status».
    #[test]
    fn readiness() {
        let full = row("1", "2", "3", "4").map(|_| "1".to_owned());
        let partial = row("1", "", "", "");
        let empty = row("", "", "", "");
        let base = CompletionInput::default();
        assert_eq!(completion(&base), (0, BlockStatus::NotStarted));
        let input = CompletionInput {
            foundation_total: 2,
            confirmed: 1,
            stored: vec![&full, &empty],
            main_jtbd: "Когда …",
        };
        assert_eq!(completion(&input), (3, BlockStatus::Ready));
        let input = CompletionInput {
            stored: vec![&full, &partial],
            ..input
        };
        assert_eq!(completion(&input), (2, BlockStatus::InProgress));
        let input = CompletionInput {
            foundation_total: 1,
            ..CompletionInput::default()
        };
        assert_eq!(completion(&input), (0, BlockStatus::InProgress));
    }
}

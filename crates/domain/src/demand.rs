//! Gate 1 «Спрос · Компания»: six demand metrics per confirmed company keyword, totals and the metrics file
//! parser. docs/domain/01-gates-0-2.md «Спрос · Компания».

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::gate0::BlockStatus;
use crate::keyword::normalize;

/// The six metrics, in table order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    Vol,
    QueryCount,
    ForecastClicks,
    ClickPrice,
    Bid,
    ForecastBudget,
}

impl Metric {
    pub const ALL: [Metric; 6] = [
        Metric::Vol,
        Metric::QueryCount,
        Metric::ForecastClicks,
        Metric::ClickPrice,
        Metric::Bid,
        Metric::ForecastBudget,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// Column header, also the CSV export header.
    pub fn label(self) -> &'static str {
        match self {
            Metric::Vol => "Объём показов/мес",
            Metric::QueryCount => "Примерное количество запросов",
            Metric::ForecastClicks => "Переходы/мес",
            Metric::ClickPrice => "Цена клика, руб.",
            Metric::Bid => "Ставка, руб.",
            Metric::ForecastBudget => "Примерный бюджет, руб.",
        }
    }

    /// Price metrics: the total is the click-weighted average, not a sum.
    fn weighted(self) -> bool {
        matches!(self, Metric::ClickPrice | Metric::Bid)
    }
}

/// One value per [`Metric`], as typed (free text, trimmed).
pub type Values = [String; 6];

/// Longest metric value.
pub const MAX_VALUE: usize = 64;

#[derive(Debug, PartialEq, Eq)]
pub enum MetricError {
    TooLong,
}

/// Trim and bound a typed metric.
pub fn validate_value(value: &str) -> Result<String, MetricError> {
    let v = value.trim();
    if v.chars().count() > MAX_VALUE {
        return Err(MetricError::TooLong);
    }
    Ok(v.to_owned())
}

/// A confirmed company phrase that has a demand row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub key: String,
    pub phrase: String,
}

/// Confirmed phrases (in list order) → one line per normalized key; later repeats are reported as duplicates and
/// not counted.
pub fn lines<'a>(confirmed: impl IntoIterator<Item = &'a str>) -> (Vec<Line>, Vec<String>) {
    let mut seen = HashSet::new();
    let (mut lines, mut duplicates) = (Vec::new(), Vec::new());
    for phrase in confirmed {
        let key = normalize(phrase);
        if key.is_empty() {
            continue;
        }
        if seen.insert(key.clone()) {
            lines.push(Line {
                key,
                phrase: phrase.trim().to_owned(),
            });
        } else {
            duplicates.push(phrase.trim().to_owned());
        }
    }
    (lines, duplicates)
}

/// Words with all six metrics filled (zero counts as filled).
pub fn completed(rows: &[Values]) -> usize {
    rows.iter()
        .filter(|r| r.iter().all(|v| !v.trim().is_empty()))
        .count()
}

/// Ready when every word has all six metrics; in progress with any word; else not started.
pub fn status(rows: &[Values]) -> BlockStatus {
    if rows.is_empty() {
        BlockStatus::NotStarted
    } else if completed(rows) == rows.len() {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

/// Header line: «Метрики заполнены: 1 из 2 слов» or «Добавьте ключевые слова».
pub fn progress_label(rows: &[Values]) -> String {
    if rows.is_empty() {
        "Добавьте ключевые слова".to_owned()
    } else {
        format!(
            "Метрики заполнены: {} из {} слов",
            completed(rows),
            rows.len()
        )
    }
}

/// Lenient number: spaces dropped, `,` → `.`, anything but digits, `.` and `-` removed; unparsable → 0.
pub fn parse_unit_number(value: &str) -> f64 {
    let cleaned: String = value
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .replacen(',', ".", 1)
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    if cleaned.is_empty() {
        return 0.0;
    }
    cleaned
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .unwrap_or(0.0)
}

fn round2(v: f64) -> f64 {
    // `+ 0.0` turns -0 (an empty float sum) into 0.
    (v * 100.0).round() / 100.0 + 0.0
}

/// «Итого»: sums for volumes, clicks and budget; click-weighted averages for price and bid (`None` → «—» when no
/// row has both a price and clicks > 0).
pub fn totals(rows: &[Values]) -> [Option<f64>; 6] {
    let clicks = Metric::ForecastClicks.index();
    Metric::ALL.map(|m| {
        let i = m.index();
        if m.weighted() {
            let (mut value, mut weight) = (0.0, 0.0);
            for r in rows {
                let c = parse_unit_number(&r[clicks]);
                if r[i].trim().is_empty() || c <= 0.0 {
                    continue;
                }
                value += parse_unit_number(&r[i]) * c;
                weight += c;
            }
            (weight > 0.0).then(|| round2(value / weight))
        } else {
            Some(round2(rows.iter().map(|r| parse_unit_number(&r[i])).sum()))
        }
    })
}

/// Total cell text: budget with two decimals, others without trailing zeros, «—» when there is no total.
pub fn total_label(metric: Metric, value: Option<f64>) -> String {
    let Some(v) = value else {
        return "—".to_owned();
    };
    let v = round2(v);
    if metric == Metric::ForecastBudget {
        return format!("{v:.2}");
    }
    if v.fract() == 0.0 {
        return format!("{v:.0}");
    }
    format!("{v:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

/// Numeric sort value of «Примерное количество запросов»; empty or unparsable → `None` (sorted last).
pub fn query_number(value: &str) -> Option<f64> {
    let t: String = value.chars().filter(|c| !c.is_whitespace()).collect();
    if t.is_empty() {
        return None;
    }
    t.replacen(',', ".", 1)
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
}

// ---------------------------------------------------------------------------------------------------------------
// Metrics file (Wordstat / Директ budget forecast)
// ---------------------------------------------------------------------------------------------------------------

fn header(value: &str) -> String {
    value
        .trim()
        .to_lowercase()
        .replace('ё', "е")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn has_month(h: &str) -> bool {
    h.contains("месяц")
        || h.contains("месячн")
        || h.split(|c: char| !c.is_alphanumeric()).any(|w| w == "мес")
}

fn words(h: &str) -> Vec<&str> {
    h.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect()
}

/// `a* b` or `b* a` (a word starting with `a` followed by a word starting with `b`, either order).
fn pair(h: &str, a: &str, b: &str) -> bool {
    let w = words(h);
    w.windows(2).any(|p| {
        (p[0].starts_with(a) && p[1].starts_with(b)) || (p[0].starts_with(b) && p[1].starts_with(a))
    })
}

fn is_volume(h: &str) -> bool {
    (h.contains("показ") && has_month(h))
        || (h.contains("impression") && (h.contains("month")))
        || h.contains("monthly search volume")
}

fn is_query_count(h: &str) -> bool {
    pair(h, "количеств", "запрос")
        || pair(h, "числ", "запрос")
        || h.contains("query count")
        || h.contains("number of queries")
        || h.contains("number of search queries")
}

fn is_click_price(h: &str) -> bool {
    pair(h, "цен", "клик") || words(h).contains(&"cpc") || h.contains("cost per click")
}

fn is_bid(h: &str) -> bool {
    h.contains("ставк") || words(h).contains(&"bid")
}

fn is_traffic_volume(h: &str) -> bool {
    let mut stripped = String::new();
    let mut depth = 0;
    for c in h.chars() {
        match c {
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth == 0 => stripped.push(c),
            _ => stripped.push(' '),
        }
    }
    let s = stripped.split_whitespace().collect::<Vec<_>>().join(" ");
    s == "объем трафика"
        || s.starts_with("объем трафика ")
        || s == "traffic volume"
        || s.starts_with("traffic volume ")
}

fn is_monthly_clicks(h: &str) -> bool {
    (h.contains("переход") && has_month(h))
        || ((h.contains("click") || h.contains("visit")) && h.contains("month"))
}

fn is_budget(h: &str) -> bool {
    h.contains("бюджет") || words(h).contains(&"budget")
}

/// `12`, `-3.5`, `1 200,50`, `15%`, `40 ₽`, `40руб.`.
pub fn numeric_like(value: &str) -> bool {
    let n: String = value.chars().filter(|c| !c.is_whitespace()).collect();
    let n = n.replacen(',', ".", 1).to_lowercase();
    if n.is_empty() {
        return false;
    }
    let body = n
        .strip_suffix('%')
        .or_else(|| n.strip_suffix('₽'))
        .or_else(|| n.strip_suffix("руб."))
        .or_else(|| n.strip_suffix("руб"))
        .unwrap_or(&n);
    let body = body.strip_prefix(['-', '+']).unwrap_or(body);
    let mut parts = body.splitn(2, '.');
    let int = parts.next().unwrap_or("");
    let frac = parts.next();
    !int.is_empty()
        && int.chars().all(|c| c.is_ascii_digit())
        && frac.is_none_or(|f| !f.is_empty() && f.chars().all(|c| c.is_ascii_digit()))
}

/// Why a file row did not update a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SkipReason {
    Metadata,
    Header,
    Total,
    Footer,
    InvalidMetrics,
    MissingPhrase,
    /// Not a current confirmed company phrase.
    NotInList,
}

impl SkipReason {
    pub fn key(self) -> &'static str {
        match self {
            SkipReason::Metadata => "metadata",
            SkipReason::Header => "header",
            SkipReason::Total => "total",
            SkipReason::Footer => "footer",
            SkipReason::InvalidMetrics => "invalid_metrics",
            SkipReason::MissingPhrase => "missing_phrase",
            SkipReason::NotInList => "not_in_list",
        }
    }

    /// Export metadata, not shown in the import report.
    pub fn is_service(self) -> bool {
        matches!(
            self,
            SkipReason::Metadata | SkipReason::Header | SkipReason::Total | SkipReason::Footer
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    /// The phrase, or the first non-empty cell, or «Строка N».
    pub phrase: String,
    /// 1-based row in the file.
    pub row: usize,
    pub reason: SkipReason,
}

/// A data row: `values[i]` is `None` when the file has no column for that metric (the stored value is kept).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRow {
    /// 1-based row in the file.
    pub row: usize,
    pub phrase: String,
    pub key: String,
    pub values: [Option<String>; 6],
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ParsedFile {
    pub rows: Vec<FileRow>,
    pub skipped: Vec<Skipped>,
}

fn skipped(row: &[String], index: usize, reason: SkipReason) -> Skipped {
    Skipped {
        phrase: row
            .iter()
            .map(|v| v.trim())
            .find(|v| !v.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("Строка {}", index + 1)),
        row: index + 1,
        reason,
    }
}

/// Where a metrics table keeps its header and metric columns (legacy `guruGate1FinalParseMetricsRowsV260`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Columns {
    /// The first row with ≥ 2 filled cells whose second cell is not a number.
    pub header: Option<usize>,
    /// One column per [`Metric`], recognised by header words (never column 0).
    pub metrics: [Option<usize>; 6],
    /// «Объём трафика».
    pub traffic: Option<usize>,
}

pub fn columns(source: &[Vec<String>]) -> Columns {
    let header_index = source.iter().position(|r| {
        let second = r.get(1).map(|v| v.trim()).unwrap_or("");
        r.iter().filter(|v| !v.trim().is_empty()).count() > 1
            && !second.is_empty()
            && !numeric_like(second)
    });
    let headers: Vec<String> = header_index
        .map(|i| source[i].iter().map(|v| header(v)).collect())
        .unwrap_or_default();
    let find = |test: fn(&str) -> bool| headers.iter().skip(1).position(|h| test(h)).map(|i| i + 1);
    Columns {
        header: header_index,
        metrics: [
            find(is_volume),
            find(is_query_count),
            find(is_monthly_clicks),
            find(is_click_price),
            find(is_bid),
            find(is_budget),
        ],
        traffic: find(is_traffic_volume),
    }
}

/// Parse a metrics table (rows of cells). The header is the first row with ≥ 2 filled cells whose second cell is
/// not a number (Директ puts one-column metadata above it); without one, column 1 is the phrase and no metric is
/// known. Columns are recognised by header words; rows from «Итого» on are a footer. A data row needs a phrase and
/// only numeric-like metric values; the first occurrence of a phrase wins.
pub fn parse_file(source: &[Vec<String>]) -> ParsedFile {
    let filled = |r: &Vec<String>| r.iter().any(|v| !v.trim().is_empty());
    if !source.iter().any(filled) {
        return ParsedFile::default();
    }
    let Columns {
        header: header_index,
        metrics: columns,
        traffic,
    } = columns(source);
    let start = header_index.map_or(0, |i| i + 1);
    let total = (start..source.len()).find(|&i| {
        let first = source[i]
            .first()
            .map(|v| v.trim().to_lowercase())
            .unwrap_or_default();
        first == "итого" || first.starts_with("итого ") || first.starts_with("итого\t")
    });
    let end = total.unwrap_or(source.len());

    let mut out = ParsedFile::default();
    if let Some(h) = header_index {
        for (i, r) in source[..h].iter().enumerate() {
            if filled(r) {
                out.skipped.push(skipped(r, i, SkipReason::Metadata));
            }
        }
        if h > 0 {
            out.skipped.push(skipped(&source[h], h, SkipReason::Header));
        }
    }
    if let Some(t) = total {
        if filled(&source[t]) {
            out.skipped.push(skipped(&source[t], t, SkipReason::Total));
        }
        for (offset, r) in source[t + 1..].iter().enumerate() {
            if filled(r) {
                out.skipped
                    .push(skipped(r, t + 1 + offset, SkipReason::Footer));
            }
        }
    }
    let metric_columns: Vec<usize> = columns.iter().flatten().copied().chain(traffic).collect();
    let mut seen = HashSet::new();
    for (offset, r) in source[start..end].iter().enumerate() {
        let index = start + offset;
        let cell = |i: usize| r.get(i).map(|v| v.trim().to_owned()).unwrap_or_default();
        let phrase = cell(0);
        let key = normalize(&phrase);
        let metrics: Vec<String> = metric_columns
            .iter()
            .map(|&i| cell(i))
            .filter(|v| !v.is_empty())
            .collect();
        let valid = !metrics.is_empty() && metrics.iter().all(|v| numeric_like(v));
        if key.is_empty() || !valid {
            if filled(r) {
                let reason = if key.is_empty() {
                    SkipReason::MissingPhrase
                } else {
                    SkipReason::InvalidMetrics
                };
                out.skipped.push(skipped(r, index, reason));
            }
            continue;
        }
        if !seen.insert(key.clone()) {
            continue;
        }
        out.rows.push(FileRow {
            row: index + 1,
            phrase,
            key,
            values: columns.map(|c| c.map(cell)),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(values: [&str; 6]) -> Values {
        values.map(str::to_owned)
    }

    fn row(cells: &[&str]) -> Vec<String> {
        cells.iter().map(|c| (*c).to_owned()).collect()
    }

    /// «Спрос · Компания»: rows, status and progress.
    #[test]
    fn company_demand_status() {
        let (lines, duplicates) = lines(["Купить пиццу", "доставка пиццы", "купить  пиццу", " "]);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].key, "купить пиццу");
        assert_eq!(duplicates, vec!["купить  пиццу"]);

        assert_eq!(status(&[]), BlockStatus::NotStarted);
        assert_eq!(progress_label(&[]), "Добавьте ключевые слова");
        let full = v(["0", "10", "5", "12", "15", "60"]);
        let partial = v(["100", "", "", "", "", ""]);
        assert_eq!(
            status(&[full.clone(), partial.clone()]),
            BlockStatus::InProgress
        );
        assert_eq!(
            progress_label(&[full.clone(), partial]),
            "Метрики заполнены: 1 из 2 слов"
        );
        assert_eq!(status(&[full]), BlockStatus::Ready);
        assert_eq!(validate_value(&"1".repeat(65)), Err(MetricError::TooLong));
        assert_eq!(validate_value(" 12 ").unwrap(), "12");
    }

    /// «Спрос · Компания»: totals.
    #[test]
    fn company_demand_totals() {
        assert_eq!(parse_unit_number("1 200,5 ₽"), 1200.5);
        assert_eq!(parse_unit_number("12 руб."), 12.0);
        assert_eq!(parse_unit_number("1,5 руб."), 0.0);
        assert_eq!(parse_unit_number("abc"), 0.0);
        let empty = totals(&[]);
        assert_eq!(total_label(Metric::Vol, empty[0]), "0");
        assert_eq!(total_label(Metric::ClickPrice, empty[3]), "—");
        assert_eq!(total_label(Metric::ForecastBudget, empty[5]), "0.00");
        let rows = [
            v(["100", "10", "10", "20", "30", "200"]),
            v(["50,5", "5", "30", "40", "", "1200.255"]),
            v(["", "", "", "99", "99", ""]),
        ];
        let t = totals(&rows);
        assert_eq!(total_label(Metric::Vol, t[0]), "150.5");
        assert_eq!(total_label(Metric::ForecastClicks, t[2]), "40");
        // (20·10 + 40·30) / 40 = 35; bid only on the first row with clicks: 30.
        assert_eq!(total_label(Metric::ClickPrice, t[3]), "35");
        assert_eq!(total_label(Metric::Bid, t[4]), "30");
        assert_eq!(total_label(Metric::ForecastBudget, t[5]), "1400.26");
        assert_eq!(query_number(" 1 200 "), Some(1200.0));
        assert_eq!(query_number(""), None);
        assert_eq!(query_number("abc"), None);
    }

    /// «Спрос · Компания»: metrics file import.
    #[test]
    fn company_demand_import() {
        let file = vec![
            row(&["Прогноз бюджета"]),
            row(&["Регион: Москва"]),
            row(&[
                "Фраза",
                "Показы в месяц",
                "Количество запросов",
                "Переходы в мес",
                "Цена клика",
                "Ставка",
                "Бюджет",
                "Объём трафика (%)",
            ]),
            row(&[
                "купить пиццу",
                "1 000",
                "120",
                "30",
                "12,5",
                "15",
                "375 ₽",
                "100%",
            ]),
            row(&["Купить   пиццу", "1", "1", "1", "1", "1", "1", "1"]),
            row(&["доставка", "много", "", "", "", "", "", ""]),
            row(&["", "5", "", "", "", "", "", ""]),
            row(&["Итого", "1000"]),
            row(&["конец"]),
        ];
        let p = parse_file(&file);
        assert_eq!(p.rows.len(), 1);
        let r = &p.rows[0];
        assert_eq!(r.key, "купить пиццу");
        assert_eq!(
            r.values,
            [
                Some("1 000".into()),
                Some("120".into()),
                Some("30".into()),
                Some("12,5".into()),
                Some("15".into()),
                Some("375 ₽".into())
            ]
        );
        let reasons: Vec<_> = p.skipped.iter().map(|s| (s.row, s.reason)).collect();
        assert_eq!(
            reasons,
            vec![
                (1, SkipReason::Metadata),
                (2, SkipReason::Metadata),
                (3, SkipReason::Header),
                (8, SkipReason::Total),
                (9, SkipReason::Footer),
                (6, SkipReason::InvalidMetrics),
                (7, SkipReason::MissingPhrase),
            ]
        );
        // A file without a «Ставка» column keeps the stored bid.
        let p = parse_file(&[row(&["Фраза", "Показов/мес"]), row(&["пицца", "10"])]);
        assert_eq!(p.rows[0].values[0], Some("10".into()));
        assert_eq!(p.rows[0].values[4], None);
        assert!(
            numeric_like("-3.5")
                && numeric_like("15%")
                && !numeric_like("1.")
                && !numeric_like("abc")
        );
        assert_eq!(parse_file(&[row(&["", ""])]), ParsedFile::default());
    }
}

//! CSV export and import of «Фундамент ключевых слов». Port of
//! `starting-point/keyword-csv.ts`. Pure, no IO.

use crate::forms::serial_save::js_trim;
use guru_contracts::{ImportRow, Keyword};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedKeywords {
    /// Some table has our `phrase,source,status` header.
    pub guru_format: bool,
    pub entries: Vec<ImportRow>,
}

/// A CSV cell, quoted when needed.
pub(crate) fn cell(value: &str) -> String {
    if value.contains(['"', ',', '\r', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

/// `phrase,source,status`, non-empty phrases only.
pub fn keywords_csv(rows: &[Keyword]) -> String {
    let mut lines = vec!["phrase,source,status".to_owned()];
    lines.extend(
        rows.iter()
            .map(|row| (js_trim(&row.value), row))
            .filter(|(phrase, _)| !phrase.is_empty())
            .map(|(phrase, row)| [cell(phrase), cell(&row.source), cell(&row.status)].join(",")),
    );
    lines.join("\r\n")
}

/// `value.toLocaleLowerCase('ru-RU').replace(/[^\p{L}\p{N}]+/gu, separator)`.
/// The browser's own tables decide what a letter is, exactly as in React.
#[cfg(target_arch = "wasm32")]
fn words(value: &str, separator: &str) -> String {
    let pattern = js_sys::RegExp::new(r"[^\p{L}\p{N}]+", "gu");
    js_sys::JsString::from(value.to_lowercase())
        .replace_by_pattern(&pattern, separator)
        .into()
}

#[cfg(not(target_arch = "wasm32"))]
fn words(value: &str, separator: &str) -> String {
    let mut out = String::new();
    let mut gap = false;
    for c in value.to_lowercase().chars() {
        if c.is_alphanumeric() {
            if std::mem::take(&mut gap) {
                out.push_str(separator);
            }
            out.push(c);
        } else {
            gap = true;
        }
    }
    if gap {
        out.push_str(separator);
    }
    // A leading run became one separator before the first letter.
    out
}

/// The file name part of a project or product; its id when no letter or digit is left.
pub(crate) fn slug(name: &str, id: &str) -> String {
    let slug = words(name, "-");
    let slug = slug.trim_matches('-');
    if slug.is_empty() { id } else { slug }.to_owned()
}

/// `keyword-foundation-company-<slug>.csv`.
pub fn keywords_file_name(project_name: &str, project_id: &str) -> String {
    format!(
        "keyword-foundation-company-{}.csv",
        slug(project_name, project_id)
    )
}

/// `keyword-foundation-<product-slug>.csv` (product list).
pub fn product_keywords_file_name(product_name: &str, product_id: &str) -> String {
    format!("keyword-foundation-{}.csv", slug(product_name, product_id))
}

/// `keyword-foundation-middle-<product-slug>.csv` (Gate 1 «Кандидаты из карточки»).
pub fn product_card_keywords_file_name(product_name: &str, product_id: &str) -> String {
    format!(
        "keyword-foundation-middle-{}.csv",
        slug(product_name, product_id)
    )
}

const DELIMITERS: [char; 3] = [',', ';', '\t'];

/// `,` `;` or tab: the one with the most occurrences (outside quotes) on a
/// single line among the first 100 lines, so a metadata line above the header
/// does not hide it; ties keep that order.
pub fn csv_delimiter(text: &str) -> char {
    let mut scores = [0usize; 3];
    for line in text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .split('\n')
        .take(100)
    {
        let mut counts = [0usize; 3];
        let mut quoted = false;
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '"' && quoted && chars.peek() == Some(&'"') {
                chars.next();
            } else if c == '"' {
                quoted = !quoted;
            } else if !quoted && let Some(i) = DELIMITERS.iter().position(|d| *d == c) {
                counts[i] += 1;
            }
        }
        for (score, count) in scores.iter_mut().zip(counts) {
            *score = (*score).max(count);
        }
    }
    let best = *scores.iter().max().expect("three delimiters");
    let index = scores.iter().position(|score| *score == best).unwrap_or(0);
    DELIMITERS[index]
}

/// RFC 4180-ish rows; blank rows dropped.
pub fn csv_rows(text: &str) -> Vec<Vec<String>> {
    csv_rows_with(text, csv_delimiter(text))
}

pub fn csv_rows_with(text: &str, delimiter: char) -> Vec<Vec<String>> {
    fn push(rows: &mut Vec<Vec<String>>, row: &mut Vec<String>, value: &mut String) {
        row.push(std::mem::take(value));
        let row = std::mem::take(row);
        if row.iter().any(|v| !js_trim(v).is_empty()) {
            rows.push(row);
        }
    }
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut value = String::new();
    let mut quoted = false;
    let mut chars = text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .chars()
        .peekable();
    while let Some(c) = chars.next() {
        if c == '"' && quoted && chars.peek() == Some(&'"') {
            value.push('"');
            chars.next();
        } else if c == '"' {
            quoted = !quoted;
        } else if c == delimiter && !quoted {
            row.push(std::mem::take(&mut value));
        } else if (c == '\n' || c == '\r') && !quoted {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            push(&mut rows, &mut row, &mut value);
        } else {
            value.push(c);
        }
    }
    push(&mut rows, &mut row, &mut value);
    rows
}

const HEADERS: [&str; 8] = [
    "phrase",
    "keyword",
    "keywords",
    "query",
    "фраза",
    "запрос",
    "ключевая фраза",
    "ключевое слово",
];

/// Same key as the server's duplicate check: lower-case, ё→е, punctuation →
/// space.
pub(crate) fn normalize_keyword(value: &str) -> String {
    words(&value.to_lowercase().replace('ё', "е"), " ")
        .trim_matches(' ')
        .to_owned()
}

/// `/^итого(?:\s|$)/iu` on the trimmed cell.
fn is_total(value: &str) -> bool {
    js_trim(value)
        .to_lowercase()
        .strip_prefix("итого")
        .is_some_and(|rest| rest.is_empty() || js_trim(&rest[..first_len(rest)]).is_empty())
}

fn first_len(text: &str) -> usize {
    text.chars().next().map_or(0, char::len_utf8)
}

/// Phrases from tables (every sheet of a workbook, in order). Per table: our
/// `phrase,source,status` header keeps source and status; any other table:
/// first column, imported/draft. A header row is optional; rows from «Итого» on
/// are ignored. Empty phrases and repeats across all tables are dropped.
pub fn parse_keyword_tables(tables: &[Vec<Vec<String>>]) -> ParsedKeywords {
    let text = |row: &[String], i: usize| {
        js_trim(row.get(i).map(String::as_str).unwrap_or_default()).to_owned()
    };
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    let mut guru_format = false;
    for rows in tables {
        let header = rows
            .iter()
            .position(|row| HEADERS.contains(&text(row, 0).to_lowercase().as_str()));
        let own = header.is_some_and(|i| {
            ["phrase", "source", "status"]
                .iter()
                .enumerate()
                .all(|(column, name)| text(&rows[i], column).to_lowercase() == *name)
        });
        guru_format |= own;
        let start = header.map_or(0, |i| i + 1);
        for row in rows[start..]
            .iter()
            .take_while(|row| !is_total(&text(row, 0)))
        {
            let value = text(row, 0);
            let key = normalize_keyword(&value);
            if key.is_empty() || !seen.insert(key) {
                continue;
            }
            let kept = |i: usize, allowed: &[&str]| {
                Some(text(row, i)).filter(|v| own && allowed.contains(&v.as_str()))
            };
            entries.push(ImportRow {
                source: kept(1, &["manual", "generated", "imported"]),
                status: kept(2, &["draft", "confirmed"]),
                value,
            });
        }
    }
    ParsedKeywords {
        guru_format,
        entries,
    }
}

/// A CSV file: one table.
pub fn parse_keyword_csv(text: &str) -> ParsedKeywords {
    parse_keyword_tables(&[csv_rows(text)])
}

fn has_extension(name: &str, extensions: &[&str]) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, ext)| extensions.contains(&ext.to_ascii_lowercase().as_str()))
}

/// File kinds the import accepts.
pub fn is_keyword_file(name: &str) -> bool {
    has_extension(name, &["csv", "xls", "xlsx"])
}

pub fn is_spreadsheet(name: &str) -> bool {
    has_extension(name, &["xls", "xlsx"])
}

/// The cases of `keyword-csv.test.ts`.
#[cfg(test)]
mod tests {
    use super::*;
    use guru_contracts::Uuid;

    fn keyword(value: &str, source: &str, status: &str) -> Keyword {
        Keyword {
            id: Uuid::nil(),
            overlaps: vec![],
            owner_product_id: None,
            source: source.into(),
            stale: false,
            status: status.into(),
            value: value.into(),
            version: 1,
        }
    }

    fn row(value: &str, source: Option<&str>, status: Option<&str>) -> ImportRow {
        ImportRow {
            source: source.map(Into::into),
            status: status.map(Into::into),
            value: value.into(),
        }
    }

    fn table(rows: &[&[&str]]) -> Vec<Vec<String>> {
        rows.iter()
            .map(|row| row.iter().map(|v| (*v).to_owned()).collect())
            .collect()
    }

    #[test]
    fn keyword_foundation_csv_exports_with_quoting_and_file_names() {
        assert_eq!(
            keywords_csv(&[
                keyword("платье \"мини\", красное", "manual", "confirmed"),
                keyword(" ", "manual", "confirmed"),
            ]),
            "phrase,source,status\r\n\"платье \"\"мини\"\", красное\",manual,confirmed"
        );
        assert_eq!(
            keywords_file_name("Мой  Проект!", "id"),
            "keyword-foundation-company-мой-проект.csv"
        );
        assert_eq!(
            keywords_file_name("!!", "id"),
            "keyword-foundation-company-id.csv"
        );
        assert_eq!(
            product_keywords_file_name("Кофе Эфиопия", "pid"),
            "keyword-foundation-кофе-эфиопия.csv"
        );
        assert_eq!(
            product_keywords_file_name("", "pid"),
            "keyword-foundation-pid.csv"
        );
    }

    #[test]
    fn keyword_foundation_csv_round_trips_our_own_format() {
        let text = keywords_csv(&[
            keyword("купить платье", "generated", "draft"),
            keyword("своя", "manual", "confirmed"),
        ]);
        assert_eq!(
            parse_keyword_csv(&text),
            ParsedKeywords {
                guru_format: true,
                entries: vec![
                    row("купить платье", Some("generated"), Some("draft")),
                    row("своя", Some("manual"), Some("confirmed")),
                ],
            }
        );
    }

    #[test]
    fn keyword_foundation_csv_reads_external_tables_up_to_the_total() {
        let text = "\u{feff}Запрос;Показы\r\nКупить платье;100\r\nкупить  ПЛАТЬЕ;5\r\n;\r\nплатье мини;10\r\nИтого;115\r\nпосле итого;1";
        assert_eq!(csv_delimiter(text), ';');
        assert_eq!(
            parse_keyword_csv(text),
            ParsedKeywords {
                guru_format: false,
                entries: vec![
                    row("Купить платье", None, None),
                    row("платье мини", None, None),
                ],
            }
        );
        assert!(is_total(" ИТОГО за месяц") && is_total("итого"));
        assert!(!is_total("итоговый") && !is_total("итого: 5"));
    }

    #[test]
    fn keyword_foundation_csv_detects_tabs_and_headerless_files() {
        assert_eq!(csv_delimiter("a\tb\tc"), '\t');
        assert_eq!(
            csv_delimiter("Прогноз\nФраза;Показы;Запросы\nпицца;1;2"),
            ';'
        );
        assert_eq!(csv_delimiter("\"a;b\",c\nx"), ',');
        assert_eq!(csv_delimiter(""), ',');
        let values: Vec<_> = parse_keyword_csv("одна фраза\nдругая")
            .entries
            .into_iter()
            .map(|e| e.value)
            .collect();
        assert_eq!(values, ["одна фраза", "другая"]);
    }

    #[test]
    fn keyword_foundation_import_accepts_csv_xls_and_xlsx_only() {
        assert!(
            ["a.csv", "b.XLS", "c.xlsx"]
                .into_iter()
                .all(is_keyword_file)
        );
        assert!(!["d.txt", "e.xlsm", "xlsx"].into_iter().any(is_keyword_file));
        assert!(is_spreadsheet("b.XLS") && !is_spreadsheet("a.csv"));
    }

    #[test]
    fn keyword_foundation_import_reads_every_sheet_with_its_own_header() {
        let parsed = parse_keyword_tables(&[
            table(&[
                &["Отчёт"],
                &["Ключевая фраза", "Показы"],
                &["купить диван", "1200"],
                &["Итого", "1200"],
                &["после", "1"],
            ]),
            table(&[
                &["phrase", "source", "status"],
                &["Купить  диван", "manual", "confirmed"],
                &["диван угловой", "manual", "confirmed"],
            ]),
            table(&[&["кровать", "x", "y"]]),
        ]);
        assert_eq!(
            parsed,
            ParsedKeywords {
                guru_format: true,
                entries: vec![
                    row("купить диван", None, None),
                    row("диван угловой", Some("manual"), Some("confirmed")),
                    row("кровать", None, None),
                ],
            }
        );
        let external = parse_keyword_tables(&[table(&[&["запрос"], &["диван"]]), vec![]]);
        assert!(!external.guru_format);
    }
}

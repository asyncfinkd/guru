//! Read an uploaded XLS / XLSX file into rows of cell text, so imports that take rows
//! («Импорт CSV / XLS / XLSX с метриками») accept spreadsheets as well as CSV.
//! Like legacy: `rows` is the first sheet, cells as text; `sheets` is every sheet (legacy keyword-foundation
//! import reads them all, docs/domain/01-gates-0-2.md «Фундамент ключевых слов · Компания»).

use std::io::Cursor;

use axum::body::Bytes;
use axum::routing::post;
use axum::{Json, Router};
use calamine::{Data, Reader, open_workbook_auto_from_rs};
use encoding_rs::{UTF_16LE, WINDOWS_1252};
use serde::Serialize;
use utoipa::ToSchema;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;

pub fn router() -> Router<AppState> {
    Router::new().route("/spreadsheet/rows", post(spreadsheet_rows))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SpreadsheetRows {
    /// The first sheet's rows of cell text; blank rows dropped.
    pub rows: Vec<Vec<String>>,
    /// Every sheet in workbook order: its name and the rows of its used range (starting at the first filled
    /// column, as legacy SheetJS `sheet_to_json`); blank rows dropped.
    pub sheets: Vec<SpreadsheetSheet>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SpreadsheetSheet {
    pub name: String,
    pub rows: Vec<Vec<String>>,
}

const UNREADABLE: &str = "Не удалось прочитать файл. Сохраните его как CSV, XLS или XLSX.";

/// The rows of the first sheet of an XLS / XLSX file sent as the raw request body.
#[utoipa::path(post, path = "/api/spreadsheet/rows", tag = "files",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = 200, body = SpreadsheetRows), (status = 401, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn spreadsheet_rows(_user: CurrentUser, body: Bytes) -> ApiResult<Json<SpreadsheetRows>> {
    let rows = read_rows(&body).ok_or_else(|| ApiError::validation("file", UNREADABLE))?;
    let sheets = read_sheets(&body).ok_or_else(|| ApiError::validation("file", UNREADABLE))?;
    Ok(Json(SpreadsheetRows { rows, sheets }))
}

/// Every sheet with the rows of its used range; `None` when the bytes are not a readable workbook.
fn read_sheets(bytes: &[u8]) -> Option<Vec<SpreadsheetSheet>> {
    let mut book = open_workbook_auto_from_rs(Cursor::new(bytes)).ok()?;
    Some(
        book.worksheets()
            .into_iter()
            .map(|(name, range)| SpreadsheetSheet {
                name,
                rows: range
                    .rows()
                    .map(|row| row.iter().map(cell_text).collect::<Vec<_>>())
                    .filter(|row| row.iter().any(|c| !c.trim().is_empty()))
                    .collect(),
            })
            .collect(),
    )
}

/// `None` when the bytes are not a readable XLS / XLSX workbook with at least one sheet.
fn read_rows(bytes: &[u8]) -> Option<Vec<Vec<String>>> {
    let mut book = open_workbook_auto_from_rs(Cursor::new(bytes)).ok()?;
    let range = book.worksheet_range_at(0)?.ok()?;
    // The range starts at the first filled cell; pad so columns keep their sheet positions.
    let left = range.start().map_or(0, |(_, col)| col as usize);
    Some(
        range
            .rows()
            .map(|row| {
                std::iter::repeat_n(String::new(), left)
                    .chain(row.iter().map(cell_text))
                    .collect::<Vec<_>>()
            })
            .filter(|row| row.iter().any(|c| !c.trim().is_empty()))
            .collect(),
    )
}

/// A cell as text: whole numbers without `.0`, other numbers rounded to 6 decimals, errors empty.
fn cell_text(cell: &Data) -> String {
    match cell {
        Data::Float(v) => number_text(*v),
        Data::String(s) => utf16_misread(s).unwrap_or_else(|| s.clone()),
        Data::Error(_) | Data::Empty => String::new(),
        other => other.to_string(),
    }
}

/// calamine (0.31–0.39) decodes BIFF8 (.xls) strings with the workbook codepage even where the
/// bytes are UTF-16LE. With codepage 1252, as in Yandex Direct forecasts, «План» comes out as
/// `\u{1f}\u{4};\u{4}0\u{4}=\u{4}`: every byte its own character, so high bytes show up as control
/// characters (NUL for Latin, U+0004 for Cyrillic). A real cell holds none besides tab and line
/// breaks, so such a string is turned back into its bytes and read as UTF-16LE.
fn utf16_misread(s: &str) -> Option<String> {
    if !s
        .chars()
        .any(|c| c < ' ' && !matches!(c, '\t' | '\n' | '\r'))
    {
        return None;
    }
    let (bytes, _, unmappable) = WINDOWS_1252.encode(s);
    if unmappable || bytes.len() % 2 != 0 {
        return None;
    }
    let (text, malformed) = UTF_16LE.decode_without_bom_handling(&bytes);
    (!malformed).then(|| text.into_owned())
}

fn number_text(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        return format!("{v:.0}");
    }
    let text = format!("{v:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_xlsxwriter::Workbook;

    #[test]
    fn numbers_as_text() {
        assert_eq!(number_text(1200.0), "1200");
        assert_eq!(number_text(12.5), "12.5");
        assert_eq!(number_text(0.1 + 0.2), "0.3");
        assert_eq!(number_text(-3.0), "-3");
    }

    #[test]
    fn reads_the_first_sheet_of_an_xlsx() {
        let mut book = Workbook::new();
        let sheet = book.add_worksheet();
        sheet.write_string(0, 1, "Отчёт Wordstat").unwrap();
        sheet.write_string(2, 1, "Ключевая фраза").unwrap();
        sheet.write_string(2, 2, "Показы в месяц").unwrap();
        sheet.write_string(3, 1, "купить диван").unwrap();
        sheet.write_number(3, 2, 1200.0).unwrap();
        sheet.write_number(3, 3, 40.5).unwrap();
        book.add_worksheet()
            .write_string(0, 0, "второй лист")
            .unwrap();
        let bytes = book.save_to_buffer().unwrap();

        let rows = read_rows(&bytes).unwrap();
        assert_eq!(
            rows,
            vec![
                vec!["", "Отчёт Wordstat", "", ""],
                vec!["", "Ключевая фраза", "Показы в месяц", ""],
                vec!["", "купить диван", "1200", "40.5"],
            ]
        );
    }

    /// What calamine returns for a UTF-16LE string in a codepage-1252 .xls.
    fn misread(text: &str) -> String {
        let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        WINDOWS_1252
            .decode_without_bom_handling(&bytes)
            .0
            .into_owned()
    }

    #[test]
    fn utf16_misread_in_xls_is_repaired() {
        for text in [
            "План кампании \"Новая\"",
            "icleaning",
            "химчистка в Москве",
            "химчистка",
            "Ёлка",
            "€ 5",
        ] {
            let garbled = misread(text);
            assert_ne!(garbled, text);
            assert_eq!(cell_text(&Data::String(garbled)), text);
        }
        assert_eq!(
            cell_text(&Data::String("купить диван".into())),
            "купить диван"
        );
        // Odd byte count: not UTF-16, left as it is.
        assert_eq!(cell_text(&Data::String("a\0b".into())), "a\0b");
    }

    #[test]
    fn not_a_workbook() {
        assert!(read_rows(b"phrase,vol\n").is_none());
        assert!(read_sheets(b"phrase,vol\n").is_none());
    }

    /// docs/domain/01-gates-0-2.md «Фундамент ключевых слов · Компания»: XLS/XLSX import reads every sheet.
    #[test]
    fn keyword_foundation_import_reads_every_sheet() {
        let mut book = Workbook::new();
        let first = book.add_worksheet().set_name("Фразы").unwrap();
        first.write_string(1, 1, "фраза").unwrap();
        first.write_string(2, 1, "купить диван").unwrap();
        first.write_number(2, 2, 1200.0).unwrap();
        book.add_worksheet()
            .set_name("Ещё")
            .unwrap()
            .write_string(0, 0, "диван угловой")
            .unwrap();
        let bytes = book.save_to_buffer().unwrap();

        let sheets = read_sheets(&bytes).unwrap();
        let view: Vec<(&str, &Vec<Vec<String>>)> =
            sheets.iter().map(|s| (s.name.as_str(), &s.rows)).collect();
        assert_eq!(
            view,
            vec![
                (
                    "Фразы",
                    &vec![
                        vec!["фраза".to_owned(), String::new()],
                        vec!["купить диван".to_owned(), "1200".to_owned()],
                    ]
                ),
                ("Ещё", &vec![vec!["диван угловой".to_owned()]]),
            ]
        );
    }
}

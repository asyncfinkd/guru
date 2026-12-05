//! Read an uploaded XLS / XLSX file into rows of cell text, so imports that take rows
//! («Импорт CSV / XLS / XLSX с метриками») accept spreadsheets as well as CSV.
//! Like legacy: the first sheet only, cells as text.

use std::io::Cursor;

use axum::body::Bytes;
use axum::routing::post;
use axum::{Json, Router};
use calamine::{Data, Reader, open_workbook_auto_from_rs};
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
}

const UNREADABLE: &str = "Не удалось прочитать файл. Сохраните его как CSV, XLS или XLSX.";

/// The rows of the first sheet of an XLS / XLSX file sent as the raw request body.
#[utoipa::path(post, path = "/api/spreadsheet/rows", tag = "files",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = 200, body = SpreadsheetRows), (status = 401, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn spreadsheet_rows(_user: CurrentUser, body: Bytes) -> ApiResult<Json<SpreadsheetRows>> {
    let rows = read_rows(&body).ok_or_else(|| ApiError::validation("file", UNREADABLE))?;
    Ok(Json(SpreadsheetRows { rows }))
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
        Data::Error(_) | Data::Empty => String::new(),
        other => other.to_string(),
    }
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

    #[test]
    fn not_a_workbook() {
        assert!(read_rows(b"phrase,vol\n").is_none());
    }
}

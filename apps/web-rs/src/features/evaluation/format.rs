//! `fmt`, `fmtDate` and `fmtDateTime` of `import-api.ts`.

use chrono::{DateTime, NaiveDate, Utc};
use wasm_bindgen::JsValue;

use crate::features::analytics::unit_economics_view::{amount, number};

/// A decimal of the API for display; «—» when unknown.
pub fn fmt(value: Option<&str>) -> String {
    match value {
        None | Some("") => "—".into(),
        Some(value) => amount(Some(number(value))).unwrap_or_else(|| value.to_owned()),
    }
}

pub fn fmt_date(date: Option<NaiveDate>) -> String {
    date.map_or_else(|| "—".into(), |date| date.format("%d.%m.%Y").to_string())
}

pub fn fmt_date_time(time: &DateTime<Utc>) -> String {
    js_sys::Date::new(&JsValue::from_str(&time.to_rfc3339()))
        .to_locale_string("ru-RU", &JsValue::UNDEFINED)
        .into()
}

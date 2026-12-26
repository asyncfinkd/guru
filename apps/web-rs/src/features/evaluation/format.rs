//! Number, date, and timestamp formatting for report imports.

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

/// `fmt` with another number of decimals.
pub fn fmt_digits(value: Option<&str>, digits: u8) -> String {
    let Some(text) = value.filter(|value| !value.is_empty()) else {
        return "—".into();
    };
    let value = number(text);
    if !value.is_finite() {
        return text.to_owned();
    }
    let options = js_sys::Object::new();
    js_sys::Reflect::set(&options, &"maximumFractionDigits".into(), &digits.into())
        .expect("a plain object");
    let locales = js_sys::Array::of1(&JsValue::from_str("ru-RU"));
    js_sys::Intl::NumberFormat::new(&locales, &options)
        .format()
        .call1(&JsValue::UNDEFINED, &value.into())
        .ok()
        .and_then(|text| text.as_string())
        .unwrap_or_else(|| text.to_owned())
}

/// A stored ratio is displayed as a percentage.
pub fn percent(value: Option<&str>) -> Option<String> {
    value
        .filter(|value| !value.is_empty())
        .map(|value| (number(value) * 100.0).to_string())
}

pub fn fmt_date(date: Option<NaiveDate>) -> String {
    date.map_or_else(|| "—".into(), |date| date.format("%d.%m.%Y").to_string())
}

pub fn fmt_date_time(time: &DateTime<Utc>) -> String {
    js_sys::Date::new(&JsValue::from_str(&time.to_rfc3339()))
        .to_locale_string("ru-RU", &JsValue::UNDEFINED)
        .into()
}

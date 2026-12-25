//! Numbers, sums and days of the paid tools (React `num`, `rub`, `ddmmyyyy`).

use guru_contracts::NaiveDate;
use js_sys::{Array, Intl::NumberFormat, Object, Reflect};
use leptos::wasm_bindgen::JsValue;

const NONE: &str = "—";

thread_local! {
    static FORMATS: [NumberFormat; 3] = [0, 1, 2].map(|digits: u32| {
        let options = Object::new();
        Reflect::set(&options, &"maximumFractionDigits".into(), &digits.into())
            .expect("number options");
        NumberFormat::new(&Array::of1(&"ru-RU".into()), &options)
    });
}

/// A number with at most `digits` (up to 2) after the comma, «—» without one.
pub fn num(value: Option<f64>, digits: usize) -> String {
    let Some(value) = value else {
        return NONE.to_owned();
    };
    let text = FORMATS.with(|formats| {
        let format = formats[digits].format();
        format.call1(&JsValue::UNDEFINED, &value.into())
    });
    let text = text.ok().and_then(|text| text.as_string());
    text.unwrap_or_default()
}

/// «1 500 ₽», «—» without a sum.
pub fn rub(value: Option<f64>, digits: usize) -> String {
    match value {
        Some(_) => format!("{} ₽", num(value, digits)),
        None => NONE.to_owned(),
    }
}

/// «1 500,00 ₽» of a currency by its ISO code.
pub fn currency(value: f64, code: &str) -> String {
    let options = Object::new();
    for (key, value) in [("style", "currency"), ("currency", code)] {
        Reflect::set(&options, &key.into(), &value.into()).expect("currency options");
    }
    let format = NumberFormat::new(&Array::of1(&"ru-RU".into()), &options).format();
    let text = format.call1(&JsValue::UNDEFINED, &value.into());
    text.ok()
        .and_then(|text| text.as_string())
        .unwrap_or_default()
}

/// «06.12.2026»
pub fn day(date: NaiveDate) -> String {
    date.format("%d.%m.%Y").to_string()
}

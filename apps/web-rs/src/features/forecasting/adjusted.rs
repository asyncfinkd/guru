//! Values of «После корректировок». Port of `adjusted-format.ts`.

use guru_contracts::{AdjustedChange, AdjustedUnit};

use crate::features::analytics::unit_economics_view::amount;
use crate::i18n::t;

/// Up to two decimals with «%» or « ₽»; `none` when there is no number.
pub fn format_value(value: Option<f64>, unit: AdjustedUnit, none: &str) -> String {
    let unit = match unit {
        AdjustedUnit::Percent => "%",
        AdjustedUnit::Rub => " ₽",
        AdjustedUnit::Count => "",
    };
    amount(value).map_or_else(|| none.to_owned(), |text| text + unit)
}

/// «Изменение»: «—», «Без изменений» or the signed difference, percentages in
/// «п. п.».
pub fn format_change(change: &AdjustedChange, unit: AdjustedUnit) -> String {
    let unknown = || t("forecasting.aladdin.noChange");
    let value = match change {
        AdjustedChange::Unknown => return unknown(),
        AdjustedChange::Same => return t("forecasting.aladdin.same"),
        AdjustedChange::Delta { value } => *value,
    };
    let sign = if value > 0.0 { "+" } else { "" };
    if unit == AdjustedUnit::Percent {
        let points = t("forecasting.aladdin.points");
        return format!("{sign}{} {points}", amount(Some(value)).unwrap_or_default());
    }
    format!("{sign}{}", format_value(Some(value), unit, &unknown()))
}

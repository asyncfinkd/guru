//! What «Точка отсчёта» writes besides the server's texts. Port of the helpers
//! of `report-baseline.tsx`.

#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use chrono::{DateTime, NaiveDate, Utc};

/// The DOM id of the section: history events of a checkpoint open it.
pub const fn anchor(product: bool) -> &'static str {
    if product {
        "report-baseline-product"
    } else {
        "report-baseline"
    }
}

/// A calendar date in the report's local date order.
pub fn day(date: NaiveDate) -> String {
    date.format("%d.%m.%Y").to_string()
}

/// `2026-12-06T10:00:00.123Z` → `2026-12-06 10:00:00 UTC`.
pub fn stamp(at: DateTime<Utc>) -> String {
    at.format("%Y-%m-%d %H:%M:%S UTC").to_string()
}

/// The button names a repeated attempt until a snapshot was saved.
pub const fn capture_label(failed: bool, recorded: bool) -> &'static str {
    match (failed, recorded) {
        (true, _) => "retry",
        (false, true) => "version",
        (false, false) => "first",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_the_button_match_react() {
        assert_eq!(day("2027-03-01".parse().unwrap()), "01.03.2027");
        let at = "2026-12-06T10:00:09.923Z".parse().unwrap();
        assert_eq!(stamp(at), "2026-12-06 10:00:09 UTC");
        assert_eq!(capture_label(false, false), "first");
        assert_eq!(capture_label(false, true), "version");
        assert_eq!(capture_label(true, true), "retry");
    }
}

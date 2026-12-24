//! Pure formats of «Цели посещения страниц».

use chrono::{DateTime, SecondsFormat, TimeDelta, Utc};

/// The next row's id: one more than the greatest.
pub fn next_id(ids: impl Iterator<Item = u32>) -> u32 {
    ids.max().map_or(0, |id| id + 1)
}

/// The time as the API writes it: React shows the text of the answer.
pub fn iso(at: &DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::AutoSi, true)
}

/// The visit timeout in minutes: `Intl.NumberFormat('ru-RU')` with at most two
/// decimals and groups of three digits.
pub fn minutes(seconds: i64) -> String {
    let hundredths = (seconds.unsigned_abs() * 10 + 3) / 6;
    let (whole, rest) = (hundredths / 100, hundredths % 100);
    let digits = whole.to_string();
    let mut text = if seconds < 0 && hundredths > 0 {
        "-"
    } else {
        ""
    }
    .to_owned();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at) % 3 == 0 {
            text.push('\u{a0}');
        }
        text.push(digit);
    }
    if rest > 0 {
        text.push_str(format!(",{rest:02}").trim_end_matches('0'));
    }
    text
}

/// When a negative test may be final: `Intl.DateTimeFormat('ru-RU')`, short, UTC.
pub fn earliest(seen: DateTime<Utc>, timeout: i64) -> String {
    let at = TimeDelta::try_seconds(timeout).and_then(|timeout| seen.checked_add_signed(timeout));
    at.unwrap_or(seen).format("%d.%m.%Y, %H:%M").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explains_the_actual_counter_timeout() {
        let seen = "2026-12-21T18:00:00Z".parse().unwrap();
        assert_eq!(minutes(21600), "360");
        assert_eq!(earliest(seen, 21600), "22.12.2026, 00:00");
        assert_eq!(iso(&seen), "2026-12-21T18:00:00Z");
    }

    #[test]
    fn formats_minutes_as_intl() {
        assert_eq!(minutes(1830), "30,5");
        assert_eq!(minutes(100), "1,67");
        assert_eq!(minutes(0), "0");
        assert_eq!(minutes(604_800), "10\u{a0}080");
    }

    #[test]
    fn a_new_row_gets_the_next_id() {
        assert_eq!(next_id([0, 3, 2].into_iter()), 4);
        assert_eq!(next_id([].into_iter()), 0);
    }
}

//! The plain rules of the РСЯ launch. Port of the helpers in `rsya-launch.tsx`
//! and `rsya-plan.tsx`.

use crate::forms::serial_save::js_trim;

/// Interests are written with commas, semicolons or on lines.
pub fn interests(text: &str) -> usize {
    let parts = text.split([',', ';', '\r', '\n']);
    parts.filter(|part| !js_trim(part).is_empty()).count()
}

/// Up to twelve digits with up to two after a point or a comma, above zero.
pub fn is_budget(amount: &str) -> bool {
    let (whole, cents) = match amount.split_once(['.', ',']) {
        Some((whole, cents)) => (whole, Some(cents)),
        None => (amount, None),
    };
    let digits = |part: &str, most: usize| {
        (1..=most).contains(&part.len()) && part.bytes().all(|of| of.is_ascii_digit())
    };
    let known = digits(whole, 12) && cents.is_none_or(|cents| digits(cents, 2));
    known && amount.bytes().any(|of| (b'1'..=b'9').contains(&of))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interests_are_counted_by_their_separators() {
        assert_eq!(interests(""), 0);
        assert_eq!(interests("свадьба, платья;\r\n , фата\n"), 3);
    }

    #[test]
    fn a_budget_is_a_positive_sum_of_rubles_and_kopecks() {
        for known in ["1", "0,5", "0.01", "123456789012,34"] {
            assert!(is_budget(known), "{known}");
        }
        for wrong in [
            "0",
            "0,00",
            "-1",
            "1,",
            ",5",
            "1,234",
            "1234567890123",
            "1.2.3",
            "1e3",
            "٣",
        ] {
            assert!(!is_budget(wrong), "{wrong}");
        }
    }
}

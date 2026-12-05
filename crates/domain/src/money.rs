//! Money and other non-negative amounts with at most 2 decimals (TECH.md: never `f64` for ₽).

use rust_decimal::Decimal;

/// ≥ 0, at most 2 decimals (trailing zeros allowed), at most `int_digits` digits before the point.
pub fn valid_amount(value: Decimal, int_digits: u32) -> bool {
    let max = Decimal::from(10_i64.pow(int_digits));
    value >= Decimal::ZERO && value.normalize().scale() <= 2 && value < max
}

/// `numeric(14,2)`.
pub fn valid_money(value: Decimal) -> bool {
    valid_amount(value, 12)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    /// «Цель проекта и ограничения»: money fields.
    #[test]
    fn project_goal_money_rules() {
        assert!(valid_money(dec("0")));
        assert!(valid_money(dec("1500.50")));
        assert!(valid_money(dec("1500.500")));
        assert!(valid_money(dec("999999999999.99")));
        assert!(!valid_money(dec("1000000000000")));
        assert!(!valid_money(dec("-1")));
        assert!(!valid_money(dec("10.005")));
    }
}

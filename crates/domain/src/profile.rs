//! Project passport (docs/domain/01-gates-0-2.md «Passport and catalog rules»).

use chrono::NaiveDate;
use rust_decimal::Decimal;
use thiserror::Error;

use crate::text::{self, TextError};

pub const DESCRIPTION_MAX_CHARS: usize = 2000;
pub const FIELD_MAX_CHARS: usize = 200;
pub const DEFAULT_TIMEZONE: &str = "Europe/Moscow";
/// `numeric(14,2)`: up to 12 digits before the point.
const MONEY_MAX: i64 = 999_999_999_999;

/// User input for the passport, before validation.
#[derive(Debug, Default, Clone)]
pub struct ProfileInput {
    pub description: Option<String>,
    pub niche: Option<String>,
    pub website: Option<String>,
    pub what_we_sell: Option<String>,
    pub geography: Option<String>,
    pub owner: Option<String>,
    pub average_check: Option<Decimal>,
    pub start_date: Option<NaiveDate>,
    pub timezone: Option<String>,
}

/// A validated passport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub description: Option<String>,
    pub niche: Option<String>,
    pub website: Option<String>,
    pub what_we_sell: Option<String>,
    pub geography: Option<String>,
    pub owner: Option<String>,
    pub average_check: Option<Decimal>,
    pub start_date: Option<NaiveDate>,
    pub timezone: String,
}

impl Default for Profile {
    fn default() -> Self {
        Profile {
            description: None,
            niche: None,
            website: None,
            what_we_sell: None,
            geography: None,
            owner: None,
            average_check: None,
            start_date: None,
            timezone: DEFAULT_TIMEZONE.to_owned(),
        }
    }
}

/// Which field failed and why. `field` matches the API field name.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("{field}: {kind}")]
pub struct ProfileError {
    pub field: &'static str,
    pub kind: ProfileErrorKind,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProfileErrorKind {
    #[error(transparent)]
    Text(#[from] TextError),
    #[error("money must be ≥ 0 with at most 2 decimals and 12 integer digits")]
    InvalidMoney,
    #[error("unknown time zone")]
    UnknownTimezone,
}

fn err(field: &'static str, kind: impl Into<ProfileErrorKind>) -> ProfileError {
    ProfileError {
        field,
        kind: kind.into(),
    }
}

/// Money rule: ≥ 0, at most 2 decimals, fits `numeric(14,2)`.
pub fn validate_money(value: Decimal) -> bool {
    value >= Decimal::ZERO
        && value.normalize().scale() <= 2
        && value <= Decimal::from(MONEY_MAX) + Decimal::new(99, 2)
}

pub fn validate_timezone(name: &str) -> bool {
    name.parse::<chrono_tz::Tz>().is_ok()
}

pub fn validate(input: ProfileInput) -> Result<Profile, ProfileError> {
    let short = |field: &'static str, v: &Option<String>| {
        text::optional_text(v.as_deref(), FIELD_MAX_CHARS).map_err(|e| err(field, e))
    };
    let average_check = match input.average_check {
        Some(v) if !validate_money(v) => {
            return Err(err("average_check", ProfileErrorKind::InvalidMoney));
        }
        Some(v) => Some(v.round_dp(2)),
        None => None,
    };
    let timezone = match input
        .timezone
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
    {
        None => DEFAULT_TIMEZONE.to_owned(),
        Some(tz) if validate_timezone(tz) => tz.to_owned(),
        Some(_) => return Err(err("timezone", ProfileErrorKind::UnknownTimezone)),
    };
    Ok(Profile {
        description: text::optional_text(input.description.as_deref(), DESCRIPTION_MAX_CHARS)
            .map_err(|e| err("description", e))?,
        niche: short("niche", &input.niche)?,
        website: text::optional_url(input.website.as_deref()).map_err(|e| err("website", e))?,
        what_we_sell: short("what_we_sell", &input.what_we_sell)?,
        geography: short("geography", &input.geography)?,
        owner: short("owner", &input.owner)?,
        average_check,
        start_date: input.start_date,
        timezone,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    /// «Passport and catalog rules»: defaults.
    #[test]
    fn passport_empty_input_gives_moscow_timezone() {
        assert_eq!(
            validate(ProfileInput::default()).unwrap(),
            Profile::default()
        );
    }

    /// «Passport and catalog rules»: average check is money.
    #[test]
    fn passport_average_check_money_rules() {
        assert!(validate_money(dec("0")));
        assert!(validate_money(dec("1500.50")));
        assert!(validate_money(dec("1500.500")), "trailing zeros are fine");
        assert!(validate_money(dec("999999999999.99")));
        assert!(!validate_money(dec("-1")));
        assert!(!validate_money(dec("10.005")));
        assert!(!validate_money(dec("1000000000000")));
        let p = validate(ProfileInput {
            average_check: Some(dec("1500.500")),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(p.average_check.unwrap().to_string(), "1500.50");
        let e = validate(ProfileInput {
            average_check: Some(dec("-5")),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.field, "average_check");
    }

    /// «Passport and catalog rules»: IANA time zones.
    #[test]
    fn passport_timezone_must_be_iana() {
        let p = validate(ProfileInput {
            timezone: Some("Asia/Tbilisi".into()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(p.timezone, "Asia/Tbilisi");
        let e = validate(ProfileInput {
            timezone: Some("Moscow".into()),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e, err("timezone", ProfileErrorKind::UnknownTimezone));
    }

    #[test]
    fn passport_reports_the_failing_field() {
        let e = validate(ProfileInput {
            website: Some("ftp://x.ru".into()),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.field, "website");
        let e = validate(ProfileInput {
            niche: Some("я".repeat(201)),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.field, "niche");
        let p = validate(ProfileInput {
            description: Some("я".repeat(2000)),
            website: Some("shop.ru".into()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(p.website.as_deref(), Some("https://shop.ru"));
    }
}

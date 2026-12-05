//! Project passport, «Компания» facts (docs/domain/01-gates-0-2.md «Project passport», «Passport and catalog rules»).

use thiserror::Error;

use crate::text::{self, TextError};

pub const DESCRIPTION_MAX_CHARS: usize = 2000;
pub const FIELD_MAX_CHARS: usize = 200;
pub const DEFAULT_TIMEZONE: &str = "Europe/Moscow";

/// User input for the passport, before validation.
#[derive(Debug, Default, Clone)]
pub struct ProfileInput {
    pub niche: Option<String>,
    pub website: Option<String>,
    pub geography: Option<String>,
    pub description: Option<String>,
    pub timezone: Option<String>,
}

/// A validated passport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub niche: Option<String>,
    pub website: Option<String>,
    pub geography: Option<String>,
    pub description: Option<String>,
    pub timezone: String,
}

impl Default for Profile {
    fn default() -> Self {
        Profile {
            niche: None,
            website: None,
            geography: None,
            description: None,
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
    #[error("unknown time zone")]
    UnknownTimezone,
}

fn err(field: &'static str, kind: impl Into<ProfileErrorKind>) -> ProfileError {
    ProfileError {
        field,
        kind: kind.into(),
    }
}

pub fn validate_timezone(name: &str) -> bool {
    name.parse::<chrono_tz::Tz>().is_ok()
}

pub fn validate(input: ProfileInput) -> Result<Profile, ProfileError> {
    let short = |field: &'static str, v: &Option<String>| {
        text::optional_text(v.as_deref(), FIELD_MAX_CHARS).map_err(|e| err(field, e))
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
        niche: short("niche", &input.niche)?,
        website: text::optional_url(input.website.as_deref()).map_err(|e| err("website", e))?,
        geography: short("geography", &input.geography)?,
        description: text::optional_text(input.description.as_deref(), DESCRIPTION_MAX_CHARS)
            .map_err(|e| err("description", e))?,
        timezone,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// «Passport and catalog rules»: defaults.
    #[test]
    fn passport_empty_input_gives_moscow_timezone() {
        assert_eq!(
            validate(ProfileInput::default()).unwrap(),
            Profile::default()
        );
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

    /// «Passport and catalog rules»: text limits and website normalisation.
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
            geography: Some("  Москва ".into()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(p.website.as_deref(), Some("https://shop.ru"));
        assert_eq!(p.geography.as_deref(), Some("Москва"));
    }
}

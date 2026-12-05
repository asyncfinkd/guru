//! Shared normalisation for user-entered text and URLs (docs/domain/01-gates-0-2.md «Passport and catalog rules»).

use thiserror::Error;

pub const URL_MAX_CHARS: usize = 2000;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TextError {
    #[error("value is empty")]
    Empty,
    #[error("value is longer than {0} characters")]
    TooLong(usize),
    #[error("not an http(s) URL")]
    InvalidUrl,
}

/// Trim; empty → `None`; enforce a character limit. Inner whitespace and line breaks are kept.
pub fn optional_text(raw: Option<&str>, max_chars: usize) -> Result<Option<String>, TextError> {
    let Some(value) = raw.map(str::trim).filter(|v| !v.is_empty()) else {
        return Ok(None);
    };
    if value.chars().count() > max_chars {
        return Err(TextError::TooLong(max_chars));
    }
    Ok(Some(value.to_owned()))
}

/// Names: trim, collapse inner whitespace, 1..=max_chars characters.
pub fn name(raw: &str, max_chars: usize) -> Result<String, TextError> {
    let name = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(TextError::Empty);
    }
    if name.chars().count() > max_chars {
        return Err(TextError::TooLong(max_chars));
    }
    Ok(name)
}

/// Website / page URL: trim; empty → `None`; add `https://` when no scheme; only http(s) with a host.
/// Stored as typed (Cyrillic domains stay readable); the parser is only used to validate.
pub fn optional_url(raw: Option<&str>) -> Result<Option<String>, TextError> {
    let Some(value) = raw.map(str::trim).filter(|v| !v.is_empty()) else {
        return Ok(None);
    };
    if value.chars().count() > URL_MAX_CHARS {
        return Err(TextError::TooLong(URL_MAX_CHARS));
    }
    let with_scheme = if value.contains("://") {
        value.to_owned()
    } else {
        format!("https://{value}")
    };
    let parsed = url::Url::parse(&with_scheme).map_err(|_| TextError::InvalidUrl)?;
    let host_ok = parsed
        .host_str()
        .is_some_and(|h| h.contains('.') || h == "localhost");
    if !matches!(parsed.scheme(), "http" | "https")
        || !host_ok
        || value.chars().any(char::is_whitespace)
    {
        return Err(TextError::InvalidUrl);
    }
    Ok(Some(with_scheme))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// «Passport and catalog rules»: text fields.
    #[test]
    fn passport_text_fields_trim_and_limit() {
        assert_eq!(
            optional_text(Some("  кофейня \n"), 200).unwrap().as_deref(),
            Some("кофейня")
        );
        assert_eq!(optional_text(Some("   "), 200).unwrap(), None);
        assert_eq!(optional_text(None, 200).unwrap(), None);
        assert_eq!(
            optional_text(Some("строка 1\nстрока 2"), 200)
                .unwrap()
                .as_deref(),
            Some("строка 1\nстрока 2")
        );
        assert_eq!(
            optional_text(Some(&"я".repeat(201)), 200),
            Err(TextError::TooLong(200))
        );
    }

    /// «Passport and catalog rules»: catalog names.
    #[test]
    fn catalog_names_collapse_whitespace() {
        assert_eq!(name("  Кофе   в зёрнах ", 200).unwrap(), "Кофе в зёрнах");
        assert_eq!(name(" \t", 200), Err(TextError::Empty));
        assert_eq!(name(&"я".repeat(201), 200), Err(TextError::TooLong(200)));
    }

    /// «Passport and catalog rules»: URLs.
    #[test]
    fn passport_urls_get_scheme_and_must_be_http() {
        assert_eq!(
            optional_url(Some("example.ru")).unwrap().as_deref(),
            Some("https://example.ru")
        );
        assert_eq!(
            optional_url(Some(" http://shop.example.ru/coffee "))
                .unwrap()
                .as_deref(),
            Some("http://shop.example.ru/coffee")
        );
        assert_eq!(
            optional_url(Some("кофе.рф/зерно")).unwrap().as_deref(),
            Some("https://кофе.рф/зерно")
        );
        assert_eq!(optional_url(Some("")).unwrap(), None);
        for bad in [
            "ftp://example.ru",
            "javascript://alert(1)",
            "not a url",
            "https://",
            "example",
        ] {
            assert_eq!(optional_url(Some(bad)), Err(TextError::InvalidUrl), "{bad}");
        }
    }
}

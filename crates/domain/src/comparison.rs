//! Gate 1 «Сравнение проектов · Компания»: competitors found by the company search phrases, their type,
//! the per-phrase search state and the block status. docs/domain/01-gates-0-2.md «Сравнение проектов · Компания».

use serde::{Deserialize, Serialize};

use crate::gate0::BlockStatus;

/// Competitor type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// «Близкий конкурент».
    Close,
    /// «Дальний конкурент».
    Far,
    /// «Сосед по выдаче».
    Neighbor,
}

impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Kind::Close => "close",
            Kind::Far => "far",
            Kind::Neighbor => "neighbor",
        }
    }

    pub fn parse(value: &str) -> Option<Kind> {
        match value {
            "close" => Some(Kind::Close),
            "far" => Some(Kind::Far),
            "neighbor" => Some(Kind::Neighbor),
            _ => None,
        }
    }

    /// Close and far competitors are analysed (they need answers); neighbours are not.
    pub fn analysed(self) -> bool {
        matches!(self, Kind::Close | Kind::Far)
    }
}

/// Phrase relevance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Relevance {
    High,
    Medium,
    Low,
}

impl Relevance {
    pub fn key(self) -> &'static str {
        match self {
            Relevance::High => "high",
            Relevance::Medium => "medium",
            Relevance::Low => "low",
        }
    }

    pub fn parse(value: &str) -> Option<Relevance> {
        match value {
            "high" => Some(Relevance::High),
            "medium" => Some(Relevance::Medium),
            "low" => Some(Relevance::Low),
            _ => None,
        }
    }
}

/// Text fields of a competitor the user edits one by one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    Name,
    Domain,
    SerpTitle,
    SerpDescription,
    Positioning,
    Strengths,
    Weaknesses,
    Takeaway,
    Differentiate,
}

impl Field {
    pub const ALL: [Field; 9] = [
        Field::Name,
        Field::Domain,
        Field::SerpTitle,
        Field::SerpDescription,
        Field::Positioning,
        Field::Strengths,
        Field::Weaknesses,
        Field::Takeaway,
        Field::Differentiate,
    ];

    pub fn column(self) -> &'static str {
        match self {
            Field::Name => "name",
            Field::Domain => "domain",
            Field::SerpTitle => "serp_title",
            Field::SerpDescription => "serp_description",
            Field::Positioning => "positioning",
            Field::Strengths => "strengths",
            Field::Weaknesses => "weaknesses",
            Field::Takeaway => "takeaway",
            Field::Differentiate => "differentiate",
        }
    }
}

/// Longest stored text of one field.
pub const MAX_TEXT: usize = 4000;

/// The site domain used to match and show a competitor; `None` when the value is not a site address.
/// docs «Domain normalization».
pub fn normalize_domain(value: &str) -> Option<String> {
    let raw = value.trim();
    if raw.is_empty() {
        return None;
    }
    let lower = raw.to_ascii_lowercase();
    let has_http = lower.starts_with("http://") || lower.starts_with("https://");
    if !has_http && has_scheme(raw) {
        return None;
    }
    let without_scheme = if has_http {
        &raw[raw.find("://").map_or(0, |i| i + 3)..]
    } else {
        raw
    };
    let authority = without_scheme.split(['/', '?', '#']).next().unwrap_or("");
    let host = strip_port(authority).trim_end_matches('.');
    if !host.contains('.') {
        return None;
    }
    let url = url::Url::parse(&if has_http {
        raw.to_string()
    } else {
        format!("https://{raw}")
    })
    .ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let host = url.host_str()?.to_ascii_lowercase();
    let host = host.trim_end_matches('.');
    let host = host.strip_prefix("www.").unwrap_or(host);
    let valid = host.contains('.') && host.split('.').all(label_ok);
    valid.then(|| host.to_string())
}

fn has_scheme(raw: &str) -> bool {
    let Some(i) = raw.find("://") else {
        return false;
    };
    let scheme = &raw[..i];
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '.' | '-'))
}

fn strip_port(authority: &str) -> &str {
    match authority.rfind(':') {
        Some(i)
            if i + 1 < authority.len()
                && authority[i + 1..].chars().all(|c| c.is_ascii_digit()) =>
        {
            &authority[..i]
        }
        _ => authority,
    }
}

fn label_ok(label: &str) -> bool {
    let bytes = label.as_bytes();
    !bytes.is_empty()
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
        && bytes[0] != b'-'
        && bytes[bytes.len() - 1] != b'-'
}

/// «Конкурент N» when there is no name or domain (`index` is 0-based).
pub fn title(name: &str, site_domain: &str, domain: &str, index: usize) -> String {
    [name, site_domain, domain]
        .iter()
        .map(|v| v.trim())
        .find(|v| !v.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("Конкурент {}", index + 1))
}

/// Whether a stored competitor is shown: not archived because all its phrases left the demand list.
/// docs «Visibility of competitors».
pub fn visible<'a>(
    found: impl IntoIterator<Item = &'a str>,
    domain: &str,
    active: &std::collections::HashSet<String>,
) -> bool {
    let mut any = false;
    for key in found {
        if active.contains(key) {
            return true;
        }
        any = true;
    }
    !any && domain.trim().is_empty()
}

/// One competitor as the status sees it.
pub struct Answer {
    pub kind: Option<Kind>,
    /// Search-result title or description is filled.
    pub serp: bool,
}

/// `(status, filled, total)`. docs «Status».
pub fn status(competitors: &[Answer]) -> (BlockStatus, u32, u32) {
    let analysed: Vec<&Answer> = competitors
        .iter()
        .filter(|c| c.kind.is_some_and(Kind::analysed))
        .collect();
    let total = analysed.len() as u32;
    let filled = analysed.iter().filter(|c| c.serp).count() as u32;
    let status = if filled == 0 {
        BlockStatus::NotStarted
    } else if filled == total {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    };
    (status, filled, total)
}

/// How many shown competitors were found by one phrase, per type.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct Counts {
    pub total: u32,
    pub close: u32,
    pub far: u32,
    pub neighbor: u32,
    pub unclassified: u32,
}

impl Counts {
    pub fn add(&mut self, kind: Option<Kind>) {
        self.total += 1;
        match kind {
            Some(Kind::Close) => self.close += 1,
            Some(Kind::Far) => self.far += 1,
            Some(Kind::Neighbor) => self.neighbor += 1,
            None => self.unclassified += 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn company_comparison_domain_normalization() {
        assert_eq!(
            normalize_domain("https://www.Example.ru/catalog?x=1").as_deref(),
            Some("example.ru")
        );
        assert_eq!(
            normalize_domain("  shop.example.com:8080 ").as_deref(),
            Some("shop.example.com")
        );
        assert_eq!(
            normalize_domain("example.ru.").as_deref(),
            Some("example.ru")
        );
        assert_eq!(
            normalize_domain("пример.рф").as_deref(),
            Some("xn--e1afmkfd.xn--p1ai")
        );
        assert_eq!(normalize_domain("123"), None);
        assert_eq!(normalize_domain("localhost"), None);
        assert_eq!(normalize_domain("ftp://example.ru"), None);
        assert_eq!(normalize_domain("https://user:pw@example.ru"), None);
        assert_eq!(normalize_domain("bad_label.ru"), None);
        assert_eq!(normalize_domain(""), None);
    }

    #[test]
    fn company_comparison_visibility() {
        let active: HashSet<String> = ["купить пиццу".to_string()].into();
        assert!(visible(["купить пиццу"], "a.ru", &active));
        assert!(!visible(["старое слово"], "", &active));
        assert!(!visible([], "a.ru", &active));
        assert!(visible([], " ", &active));
    }

    #[test]
    fn company_comparison_status() {
        let a = |kind, serp| Answer { kind, serp };
        assert_eq!(status(&[]), (BlockStatus::NotStarted, 0, 0));
        assert_eq!(
            status(&[a(Some(Kind::Neighbor), true), a(None, true)]),
            (BlockStatus::NotStarted, 0, 0)
        );
        assert_eq!(
            status(&[a(Some(Kind::Close), true), a(Some(Kind::Far), false)]),
            (BlockStatus::InProgress, 1, 2)
        );
        assert_eq!(
            status(&[a(Some(Kind::Close), true), a(Some(Kind::Far), true)]),
            (BlockStatus::Ready, 2, 2)
        );
    }

    #[test]
    fn company_comparison_title() {
        assert_eq!(title(" ", "a.ru", "https://a.ru", 0), "a.ru");
        assert_eq!(title("", "", "", 2), "Конкурент 3");
        assert_eq!(title("Пиццерия", "a.ru", "", 0), "Пиццерия");
    }
}

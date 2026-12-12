//! A technical check of the product landing URL with test UTM parameters (Gate 2 Direct).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

use crate::legal_check::Response;
use crate::site_check::{self, FailureCode, Target, Verdict};

const TEST_TAGS: [(&str, &str); 5] = [
    ("utm_source", "guru_test"),
    ("utm_medium", "utm_test"),
    ("utm_campaign", "guru_url_check"),
    ("utm_content", "test_ad"),
    ("utm_term", "test_keyword"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProductUtmIssue {
    HttpStatus,
    LandingChanged,
    UtmChanged,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ProductUtmCheck {
    /// The saved Gate 0 URL that supplied the test input.
    pub product_url: String,
    pub final_url: Option<String>,
    pub http_status: Option<u16>,
    /// Unknown when there is no final HTTP response.
    pub utm_preserved: Option<bool>,
    pub result: Verdict,
    pub issues: Vec<ProductUtmIssue>,
    pub error: Option<FailureCode>,
    pub checked_at: DateTime<Utc>,
}

fn is_test_tag(key: &str) -> bool {
    TEST_TAGS.iter().any(|(tag, _)| *tag == key)
}

fn landing_query(url: &Url) -> Vec<(String, String)> {
    let mut pairs: Vec<_> = url
        .query_pairs()
        .into_owned()
        .filter(|(key, _)| !is_test_tag(key))
        .collect();
    pairs.sort_by(|(left, _), (right, _)| left.cmp(right));
    pairs
}

fn bare_host(url: &Url) -> Option<&str> {
    url.host_str()
        .map(|host| host.strip_prefix("www.").unwrap_or(host))
}

/// Build the tagged request from a saved public product URL. Leave routing parameters intact.
pub fn request_url(input: &str) -> Result<(Target, Url), FailureCode> {
    let mut url = Url::parse(input.trim()).map_err(|_| FailureCode::InvalidDomain)?;
    let target = site_check::target(input)?;
    if !site_check::within(&target, &url) {
        return Err(FailureCode::InvalidDomain);
    }
    let route: Vec<_> = url
        .query_pairs()
        .into_owned()
        .filter(|(key, _)| !is_test_tag(key))
        .collect();
    url.set_fragment(None);
    url.query_pairs_mut()
        .clear()
        .extend_pairs(route)
        .extend_pairs(TEST_TAGS);
    Ok((target, url))
}

pub fn observe(input: &str, response: &Response, checked_at: DateTime<Utc>) -> ProductUtmCheck {
    let end = response.code.and_then(|_| Url::parse(&response.url).ok());
    let mut issues = Vec::new();
    let mut utm_preserved = None;
    if let Some(end) = &end {
        if response.code != Some(200) {
            issues.push(ProductUtmIssue::HttpStatus);
        }
        let same_landing = Url::parse(input.trim()).is_ok_and(|start| {
            bare_host(&start) == bare_host(end)
                && start.path().trim_end_matches('/') == end.path().trim_end_matches('/')
                && landing_query(&start) == landing_query(end)
        });
        if !same_landing {
            issues.push(ProductUtmIssue::LandingChanged);
        }
        let preserved = TEST_TAGS.iter().all(|(key, value)| {
            let mut matching = end.query_pairs().filter(|(tag, _)| tag == key);
            matching.next().is_some_and(|(_, actual)| actual == *value) && matching.next().is_none()
        });
        utm_preserved = Some(preserved);
        if !preserved {
            issues.push(ProductUtmIssue::UtmChanged);
        }
    }
    ProductUtmCheck {
        product_url: input.to_owned(),
        final_url: end.as_ref().map(ToString::to_string),
        http_status: response.code,
        utm_preserved,
        result: if response.error.is_some() || end.is_none() {
            Verdict::Unknown
        } else if issues.is_empty() {
            Verdict::Passed
        } else {
            Verdict::Failed
        },
        issues,
        error: response.error,
        checked_at,
    }
}

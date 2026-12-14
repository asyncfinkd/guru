//! Scope and provenance of a Gate 4 Metrika entry-page report.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct MetrikaLandingFact {
    pub page_key: String,
    pub url: String,
    pub counter_id: String,
    pub goal_id: Option<String>,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub complete_through: NaiveDate,
    pub checked_at: DateTime<Utc>,
    pub visits: u64,
    pub visitors: u64,
    pub target_visits: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MetrikaLandingIssue {
    Incomplete,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct MetrikaLandingAttempt {
    pub page_key: String,
    pub url: String,
    pub counter_id: String,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub checked_at: DateTime<Utc>,
    pub issue: MetrikaLandingIssue,
}

/// Entry attribution compares the host, exact case-sensitive path, and functional parameters.
/// UTM parameters and Yandex's click ID do not choose a page.
pub fn page_identity(value: &str) -> Option<String> {
    let mut url = Url::parse(value.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let mut query: Vec<_> = url
        .query_pairs()
        .into_owned()
        .filter(|(key, _)| {
            let key = key.to_ascii_lowercase();
            !key.starts_with("utm_") && key != "yclid"
        })
        .collect();
    query.sort_unstable();
    url.set_fragment(None);
    url.set_query(None);
    if !query.is_empty() {
        url.query_pairs_mut().extend_pairs(query);
    }
    Some(url.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate4_metrika_entry_pages_keep_the_path_and_functional_parameters() {
        let page = "https://shop.example/kollekcii?variant=red";
        assert_eq!(
            page_identity("https://shop.example/kollekcii?utm_source=yandex&variant=red#offer"),
            page_identity(page)
        );
        assert_ne!(
            page_identity("https://shop.example/Kollekcii?variant=red"),
            page_identity(page)
        );
        assert_ne!(
            page_identity("https://shop.example/kollekcii?variant=blue"),
            page_identity(page)
        );
        assert_ne!(
            page_identity("https://other.example/kollekcii?variant=red"),
            page_identity(page)
        );
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    serde::Deserialize,
    serde::Serialize,
    utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum EcommerceTraffic {
    #[default]
    All,
    Search,
    Network,
    Organic,
}

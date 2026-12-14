//! Search presence is confirmed for the exact URL on the bound Webmaster site.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

use crate::product_yandex::Indexed;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum IndexSource {
    SearchList,
    ImportantPages,
    Manual,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct ProductIndexEvidence {
    pub indexed: Indexed,
    pub source: IndexSource,
    pub checked_at: DateTime<Utc>,
    pub exclusion_reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MonitoredStatus {
    pub searchable: bool,
    #[serde(rename = "excluded_url_status")]
    pub exclusion_reason: Option<String>,
}

#[derive(Debug, Default, Deserialize, Serialize)]
pub struct Snapshot {
    pub host_id: String,
    pub site: String,
    pub attempted: BTreeSet<String>,
    pub verified: BTreeSet<String>,
    pub confirmed: BTreeMap<String, ProductIndexEvidence>,
}

/// Ignore fragments, which are not sent to the server. Keep the path and query,
/// and require the bound origin before trusting a project or provider URL.
pub fn exact_url(site: &str, value: &str) -> Option<String> {
    let site = Url::parse(site).ok()?;
    let value = value.trim();
    let mut url = if value.starts_with('/') && !value.starts_with("//") {
        site.join(value).ok()?
    } else {
        Url::parse(value).ok()?
    };
    if url.origin() != site.origin() || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    url.set_fragment(None);
    Some(url.into())
}

pub fn confirmed(
    checked_at: DateTime<Utc>,
    in_search: Option<bool>,
    monitored: &[MonitoredStatus],
) -> Option<ProductIndexEvidence> {
    let first = monitored.first();
    if first.is_some_and(|first| monitored.iter().any(|status| status != first)) {
        return None;
    }
    let (indexed, source, exclusion_reason) = match (in_search, first) {
        (Some(true), Some(status)) if !status.searchable => return None,
        (_, Some(status)) if status.searchable => (Indexed::Yes, IndexSource::ImportantPages, None),
        (Some(false), Some(status)) => (
            Indexed::No,
            IndexSource::ImportantPages,
            status
                .exclusion_reason
                .as_ref()
                .map(|reason| reason.chars().take(80).collect()),
        ),
        (Some(true), None) => (Indexed::Yes, IndexSource::SearchList, None),
        _ => return None,
    };
    Some(ProductIndexEvidence {
        indexed,
        source,
        checked_at,
        exclusion_reason,
    })
}

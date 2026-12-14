//! Saved facts about one Yandex Direct Search group, separate from a preparation draft.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DirectSearchGroupSnapshot {
    pub campaign_id: String,
    pub group_id: String,
    pub group_name: Option<String>,
    /// None means the source did not provide the list. An empty list is explicit.
    pub keywords: Option<Vec<DirectSearchKeyword>>,
    pub group_negatives: Option<Vec<String>>,
    pub campaign_negatives: Option<Vec<String>>,
    pub ads: Option<Vec<DirectSearchAd>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DirectSearchKeyword {
    pub id: String,
    /// Preserve Direct's operators and character case.
    pub text: String,
    pub state: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DirectSearchAd {
    pub id: String,
    pub kind: Option<String>,
    pub responsive: bool,
    pub state: Option<String>,
    pub status: Option<String>,
    pub titles: Option<Vec<String>>,
    pub texts: Option<Vec<String>>,
    pub callouts: Option<Vec<String>>,
    pub sitelinks: Option<Vec<DirectSearchSitelink>>,
    #[serde(default)]
    pub gallery: Option<crate::direct_gallery::DirectGalleryAd>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DirectSearchSitelink {
    pub title: String,
    pub href: Option<String>,
    pub description: Option<String>,
}

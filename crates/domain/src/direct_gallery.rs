//! Evidence for the Direct Product Gallery placement within Search.

use std::collections::{BTreeMap, BTreeSet};

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DirectGalleryTarget {
    Product,
    Catalog,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DirectSearchPlacements {
    pub search_results: Option<bool>,
    pub product_gallery: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DirectGalleryMetrics {
    pub impressions: u64,
    pub clicks: u64,
    pub spend: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DirectGalleryFact {
    pub campaign_id: String,
    pub metrics: DirectGalleryMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DirectGalleryFeed {
    pub id: String,
    pub status: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DirectGalleryAd {
    pub href: Option<String>,
    pub href_matches: Option<bool>,
    pub image: Option<bool>,
    pub price: Option<bool>,
    pub price_note: Option<String>,
    pub moderation_note: Option<String>,
    pub feed_id: Option<String>,
    pub feed_processing: Option<String>,
    pub generate_offers: Option<bool>,
    pub generate_catalogs: Option<bool>,
    /// Filter status for the linked page's generation type.
    pub filter_configured: Option<bool>,
    pub offer_filter_configured: Option<bool>,
    pub catalog_filter_configured: Option<bool>,
    pub feed: Option<DirectGalleryFeed>,
}

impl DirectGalleryAd {
    pub fn filter_for(&self, target: DirectGalleryTarget) -> Option<bool> {
        match target {
            DirectGalleryTarget::Product => self.offer_filter_configured,
            DirectGalleryTarget::Catalog => self.catalog_filter_configured,
        }
    }
}

pub const REPORT_FIELDS: [&str; 6] = [
    "CampaignId",
    "AdNetworkType",
    "Slot",
    "Impressions",
    "Clicks",
    "Cost",
];

#[derive(Debug, Default)]
pub struct GalleryReport {
    pub rows: Vec<DirectGalleryFact>,
    pub totals: BTreeMap<String, DirectGalleryMetrics>,
    pub issues: BTreeMap<String, &'static str>,
}

/// An explicit complete Search breakdown can prove zero for Product Gallery. An omitted or unknown slot cannot.
pub fn parse_report(text: &str) -> Option<Vec<DirectGalleryFact>> {
    Some(parse_report_detailed(text)?.rows)
}

pub fn parse_report_detailed(text: &str) -> Option<GalleryReport> {
    let mut lines = text
        .trim_start_matches('\u{feff}')
        .lines()
        .filter(|line| !line.is_empty());
    if !lines.next()?.split('\t').eq(REPORT_FIELDS) {
        return None;
    }
    let mut report = GalleryReport::default();
    let mut measured = BTreeMap::<_, DirectGalleryMetrics>::new();
    let mut seen = BTreeSet::new();
    let zero = || DirectGalleryMetrics {
        impressions: 0,
        clicks: 0,
        spend: Decimal::ZERO,
    };
    for line in lines {
        let cols: Vec<_> = line.split('\t').collect();
        let [campaign, network, slot, impressions, clicks, spend] = cols.as_slice() else {
            return None;
        };
        if *network == "AD_NETWORK" {
            continue;
        }
        if *network != "SEARCH" || campaign.parse::<u64>().ok().filter(|id| *id > 0).is_none() {
            return None;
        }
        let issue = if !matches!(
            *slot,
            "PRODUCT_GALLERY"
                | "ALONE"
                | "COMMERCIAL_SEARCH"
                | "MAPS_GEO_PRODUCT"
                | "PREMIUMBLOCK"
                | "SERP_GEO_WIZARD"
                | "SUGGEST"
                | "OTHER"
        ) {
            Some("invalid_slot")
        } else if !seen.insert((*campaign, *slot)) {
            Some("duplicate_slot")
        } else {
            None
        };
        if let Some(issue) = issue {
            report.issues.insert((*campaign).to_owned(), issue);
            continue;
        }
        let (Ok(impressions), Ok(clicks), Ok(spend)) = (
            impressions.parse::<u64>(),
            clicks.parse::<u64>(),
            spend.parse::<Decimal>(),
        ) else {
            report
                .issues
                .insert((*campaign).to_owned(), "missing_metric");
            continue;
        };
        if spend < Decimal::ZERO {
            report
                .issues
                .insert((*campaign).to_owned(), "invalid_metric");
            continue;
        }
        let total = report
            .totals
            .entry((*campaign).to_owned())
            .or_insert_with(zero);
        total.impressions = total.impressions.checked_add(impressions)?;
        total.clicks = total.clicks.checked_add(clicks)?;
        total.spend = total.spend.checked_add(spend)?;
        let entry = measured.entry(*campaign).or_insert_with(zero);
        if *slot == "PRODUCT_GALLERY" {
            *entry = DirectGalleryMetrics {
                impressions,
                clicks,
                spend,
            };
        }
    }
    report.rows = measured
        .into_iter()
        .filter(|(campaign, _)| !report.issues.contains_key(*campaign))
        .map(|(campaign_id, metrics)| DirectGalleryFact {
            campaign_id: campaign_id.into(),
            metrics,
        })
        .collect();
    Some(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakdown_diagnostics_identify_omitted_and_invalid_slots_per_campaign() {
        let text = format!(
            "{}\n1\tSEARCH\tOTHER\t10\t1\t2\n2\tSEARCH\t--\t7\t1\t2\n3\tSEARCH\tPRODUCT_GALLERY\t--\t1\t2\n4\tSEARCH\tOTHER\t1\t0\t0\n4\tSEARCH\tOTHER\t1\t0\t0",
            REPORT_FIELDS.join("\t")
        );
        let parsed = parse_report_detailed(&text).unwrap();
        assert_eq!(parsed.rows.len(), 1);
        assert_eq!(parsed.rows[0].metrics.impressions, 0);
        assert_eq!(parsed.totals["1"].impressions, 10);
        assert_eq!(parsed.issues["2"], "invalid_slot");
        assert_eq!(parsed.issues["3"], "missing_metric");
        assert_eq!(parsed.issues["4"], "duplicate_slot");
        assert!(!parsed.totals.contains_key("5"));
    }

    #[test]
    fn gate4_product_gallery_is_a_search_subset_and_keeps_unknown_separate_from_zero() {
        let report = format!(
            "{}\n50\tSEARCH\tPREMIUMBLOCK\t85\t8\t75.00\n50\tSEARCH\tPRODUCT_GALLERY\t15\t2\t25.00\n50\tAD_NETWORK\t--\t40\t2\t50\n51\tSEARCH\tOTHER\t10\t0\t0\n52\tSEARCH\t--\t5\t0\t0\n53\tSEARCH\tPRODUCT_GALLERY\t0\t0\t0",
            REPORT_FIELDS.join("\t"),
        );
        let rows = parse_report(&report).unwrap();
        assert_eq!(
            rows.iter()
                .map(|r| r.campaign_id.as_str())
                .collect::<Vec<_>>(),
            ["50", "51", "53"]
        );
        assert_eq!(rows[0].metrics.impressions, 15);
        assert_eq!(rows[0].metrics.clicks, 2);
        assert_eq!(rows[0].metrics.spend, Decimal::from(25));
        assert_eq!(rows[1].metrics.impressions, 0);
        assert_eq!(rows[2].metrics.impressions, 0);
    }
}

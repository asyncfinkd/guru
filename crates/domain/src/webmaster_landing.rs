//! Daily organic search evidence of one exact Webmaster URL.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub const DEVICE: &str = "ALL";
pub const REGION: &str = "ALL";
pub const LOCATION: &str = "WEB_LOCATION";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct WebmasterLandingDay {
    pub date: NaiveDate,
    pub impressions: u64,
    pub clicks: u64,
    pub position: Option<Decimal>,
    pub ctr: Option<Decimal>,
}

impl WebmasterLandingDay {
    pub fn new(date: NaiveDate, impressions: u64, clicks: u64, position: Option<f64>) -> Self {
        Self {
            date,
            impressions,
            clicks,
            position: position.and_then(|value| Decimal::try_from(value).ok()),
            ctr: ctr(impressions, clicks),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct WebmasterLandingImport {
    pub page_key: String,
    pub url: String,
    pub owner: String,
    pub host_id: String,
    pub device: String,
    pub region: String,
    pub location: String,
    pub month: NaiveDate,
    pub checked_at: DateTime<Utc>,
    pub days: BTreeMap<NaiveDate, WebmasterLandingDay>,
    #[serde(
        default,
        skip_serializing_if = "crate::webmaster_queries::WebmasterQueryEvidence::is_empty"
    )]
    pub queries: crate::webmaster_queries::WebmasterQueryEvidence,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct WebmasterLandingTotals {
    pub impressions: u64,
    pub clicks: u64,
    pub ctr: Option<Decimal>,
    pub position: Option<Decimal>,
}

pub fn ctr(impressions: u64, clicks: u64) -> Option<Decimal> {
    (impressions > 0)
        .then(|| Decimal::from(100) * Decimal::from(clicks) / Decimal::from(impressions))
}

pub fn totals(days: &[WebmasterLandingDay]) -> Option<WebmasterLandingTotals> {
    if days.is_empty() {
        return None;
    }
    let impressions = days.iter().map(|day| day.impressions).sum();
    let clicks = days.iter().map(|day| day.clicks).sum();
    let position = (impressions > 0)
        .then(|| {
            days.iter()
                .filter(|day| day.impressions > 0)
                .try_fold(Decimal::ZERO, |sum, day| {
                    Some(sum + day.position? * Decimal::from(day.impressions))
                })
        })
        .flatten()
        .map(|sum| sum / Decimal::from(impressions));
    Some(WebmasterLandingTotals {
        impressions,
        clicks,
        ctr: ctr(impressions, clicks),
        position,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate4_webmaster_organic_ctr_and_weighted_position_use_impressions() {
        let day = |impressions, clicks, position: Option<i32>| WebmasterLandingDay {
            date: NaiveDate::MIN,
            impressions,
            clicks,
            position: position.map(Decimal::from),
            ctr: ctr(impressions, clicks),
        };
        let observed = totals(&[day(200, 10, Some(4)), day(100, 3, Some(7))]).unwrap();
        assert_eq!(observed.ctr, Some(Decimal::from(13) / Decimal::from(3)));
        assert_eq!(observed.position, Some(Decimal::from(5)));
        assert_eq!(totals(&[day(0, 0, None)]).unwrap().ctr, None);
        assert_eq!(totals(&[day(100, 3, None)]).unwrap().position, None);
        assert_eq!(totals(&[]), None);
        assert_eq!(ctr(200, 10), Some(Decimal::from(5)));
    }
}

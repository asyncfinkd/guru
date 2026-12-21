//! Goal-specific Direct reports, attached to the ordinary all-goal performance import.

use std::collections::{BTreeMap, BTreeSet};

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::evaluation_api::{DirectApiError, MAX_LINES};
use crate::evaluation_tools::Tool;

/// The Reports API's default attribution model, requested explicitly.
pub const ATTRIBUTION: &str = "LC";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ToSchema)]
pub struct DirectGoalSelection {
    pub campaign: String,
    pub registry_campaign: String,
    pub product_id: Option<String>,
    pub counter_id: String,
    pub goal_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DirectGoalResult {
    pub selection: DirectGoalSelection,
    pub attribution: String,
    pub conversions: Option<Decimal>,
}

pub type GoalRows = BTreeMap<(String, Tool), Option<Decimal>>;

/// Read only the column of the requested goal and model. A missing column or row has
/// unknown results, as does a placeholder value. An explicit zero remains a fact.
pub fn parse(text: &str, goal: &str, allowed: &BTreeSet<&str>) -> Result<GoalRows, DirectApiError> {
    let bad = DirectApiError::Schema;
    let mut records = text.trim_start_matches('\u{feff}').lines();
    let headers: Vec<_> = records.next().unwrap_or_default().split('\t').collect();
    let column = format!("Conversions_{goal}_{ATTRIBUTION}");
    let find = |name| headers.iter().position(|header| *header == name);
    let Some(metric) = find(column.as_str()) else {
        return Ok(BTreeMap::new());
    };
    let campaign = find("CampaignId").ok_or_else(|| bad.clone())?;
    let network = find("AdNetworkType").ok_or_else(|| bad.clone())?;
    let mut rows = BTreeMap::new();
    for (index, record) in records.filter(|line| !line.trim().is_empty()).enumerate() {
        if index >= MAX_LINES {
            return Err(bad);
        }
        let record: Vec<_> = record.split('\t').collect();
        if record.len() != headers.len() {
            return Err(bad);
        }
        let id = record[campaign];
        if !allowed.contains(id) {
            return Err(bad);
        }
        let tool = match record[network] {
            "SEARCH" => Tool::YandexSearch,
            "AD_NETWORK" => Tool::YandexRsya,
            _ => continue,
        };
        let value = match record[metric].trim() {
            "" | "--" => None,
            raw => Some(
                raw.parse::<Decimal>()
                    .ok()
                    .filter(|value| !value.is_sign_negative())
                    .ok_or_else(|| bad.clone())?,
            ),
        };
        if rows.insert((id.to_owned(), tool), value).is_some() {
            return Err(bad);
        }
    }
    Ok(rows)
}

pub fn cpa(cost: Option<Decimal>, conversions: Option<Decimal>) -> Option<Decimal> {
    let conversions = conversions.filter(|value| *value > Decimal::ZERO)?;
    cost?.checked_div(conversions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goal_rows_preserve_missing_values_and_omitted_placements() {
        let allowed = BTreeSet::from(["11", "12"]);
        let text =
            "CampaignId\tAdNetworkType\tConversions_42_LC\n11\tSEARCH\t0\n11\tAD_NETWORK\t--";
        let rows = parse(text, "42", &allowed).unwrap();
        assert_eq!(
            rows.get(&("11".into(), Tool::YandexSearch)),
            Some(&Some(Decimal::ZERO))
        );
        assert_eq!(rows.get(&("11".into(), Tool::YandexRsya)), Some(&None));
        assert!(!rows.contains_key(&("12".into(), Tool::YandexSearch)));
    }

    #[test]
    fn gate4_direct_selected_goal_keeps_default_total_separate_and_computes_cpa() {
        let header = "CampaignId\tAdNetworkType\tConversions\tConversions_42_LC\tConversions_55_LC";
        let allowed = BTreeSet::from(["11"]);
        let rows = parse(
            &format!("{header}\n11\tAD_NETWORK\t8\t2\t6\n11\tSEARCH\t3\t0\t1"),
            "42",
            &allowed,
        )
        .unwrap();
        assert_eq!(
            rows[&("11".into(), Tool::YandexRsya)],
            Some(Decimal::from(2))
        );
        assert_eq!(
            rows[&("11".into(), Tool::YandexSearch)],
            Some(Decimal::ZERO)
        );
        assert_eq!(
            cpa(
                Some(Decimal::from(1000)),
                rows[&("11".into(), Tool::YandexRsya)]
            ),
            Some(Decimal::from(500))
        );
        assert_eq!(cpa(Some(Decimal::from(1000)), Some(Decimal::ZERO)), None);
        assert!(parse(header, "16", &allowed).unwrap().is_empty());
        assert!(parse(&format!("{header}\n19\tSEARCH\t8\t2\t6"), "42", &allowed).is_err());
    }
}

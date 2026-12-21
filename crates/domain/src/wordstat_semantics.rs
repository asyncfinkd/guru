//! Confirmed manual Wordstat observations. Frequency classification uses only comparable observations.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FrequencySource {
    Wordstat,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct FrequencyObservation {
    pub source: FrequencySource,
    pub phrase_key: String,
    pub count: u64,
    pub region: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    /// Query type and operators as used in the original Wordstat report.
    pub query_type: String,
    pub received_on: NaiveDate,
}

impl FrequencyObservation {
    pub fn valid(&self, key: &str, today: NaiveDate) -> bool {
        self.phrase_key == key
            && !key.trim().is_empty()
            && self.count <= 1_000_000_000_000
            && (1..=200).contains(&self.region.trim().chars().count())
            && (1..=200).contains(&self.query_type.trim().chars().count())
            && self.period_start <= self.period_end
            && self.period_end <= self.received_on
            && self.received_on <= today
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FrequencyBand {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct FrequencyClassification {
    pub observation: FrequencyObservation,
    pub band: FrequencyBand,
    pub low_threshold: u64,
    pub high_threshold: u64,
    pub comparable_phrases: usize,
}

/// The lower and upper tercile observations are the thresholds. If thresholds coincide,
/// an equal observation is medium. Equal frequencies always receive the same band.
pub fn classify<'a>(
    observations: impl IntoIterator<Item = (&'a str, &'a FrequencyObservation)>,
    today: NaiveDate,
) -> BTreeMap<String, FrequencyClassification> {
    type Cohort = (String, NaiveDate, NaiveDate, String);
    let mut groups: BTreeMap<Cohort, Vec<&FrequencyObservation>> = BTreeMap::new();
    for (key, observation) in observations {
        if observation.valid(key, today) {
            let cohort = (
                observation.region.trim().to_lowercase(),
                observation.period_start,
                observation.period_end,
                observation.query_type.trim().to_owned(),
            );
            groups.entry(cohort).or_default().push(observation);
        }
    }
    let mut result = BTreeMap::new();
    for group in groups.values_mut() {
        group.sort_by_key(|observation| observation.count);
        let count = group.len();
        let low = group[(count - 1) / 3].count;
        let high = group[((count - 1) * 2).div_ceil(3)].count;
        for observation in group {
            let band = if observation.count < low || (low < high && observation.count == low) {
                FrequencyBand::Low
            } else if observation.count > high || (low < high && observation.count == high) {
                FrequencyBand::High
            } else {
                FrequencyBand::Medium
            };
            result.insert(
                observation.phrase_key.clone(),
                FrequencyClassification {
                    observation: (*observation).clone(),
                    band,
                    low_threshold: low,
                    high_threshold: high,
                    comparable_phrases: count,
                },
            );
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cohorts_never_mix_regions_or_tied_counts() {
        let start = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let row = |key: &str, count, region: &str| FrequencyObservation {
            source: FrequencySource::Wordstat,
            phrase_key: key.to_owned(),
            count,
            region: region.to_owned(),
            period_start: start,
            period_end: end,
            query_type: "\"exact\"".to_owned(),
            received_on: end,
        };
        let rows = [
            row("a", 0, "Москва"),
            row("b", 10, "Москва"),
            row("c", 10, "Москва"),
            row("d", 100, "Москва"),
            row("e", 10000, "Казань"),
        ];
        let result = classify(rows.iter().map(|row| (row.phrase_key.as_str(), row)), end);
        assert_eq!(result["a"].band, FrequencyBand::Low);
        assert_eq!(result["b"].band, result["c"].band);
        assert_eq!(result["d"].band, FrequencyBand::High);
        assert_eq!(result["e"].comparable_phrases, 1);
        assert_eq!(result["e"].band, FrequencyBand::Medium);
        assert!(classify([("renamed", &rows[0])], end).is_empty());
    }
}

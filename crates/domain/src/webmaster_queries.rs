//! Organic query and URL evidence, preserved independently of page totals.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{Days, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::comparison::Relevance;
use crate::report_page_facts::ReportFactPeriod;
use crate::webmaster_landing::{WebmasterLandingDay, WebmasterLandingTotals, totals};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryCoverage {
    Complete,
    Partial,
    RateLimited,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct WebmasterQueryPair {
    pub key: String,
    pub phrase: String,
    pub url: String,
    pub days: BTreeMap<NaiveDate, WebmasterLandingDay>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct WebmasterQueryEvidence {
    pub pairs: Vec<WebmasterQueryPair>,
    pub lookups: BTreeMap<String, QueryCoverage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discovery: Option<QueryCoverage>,
}

impl WebmasterQueryEvidence {
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty() && self.lookups.is_empty() && self.discovery.is_none()
    }

    /// The same query, exact URL and day are replaced by the latest observation.
    /// An absent day is not an observation and does not erase older evidence.
    pub fn merge(&mut self, fresh: Self) {
        let mut pairs: BTreeMap<_, _> = std::mem::take(&mut self.pairs)
            .into_iter()
            .map(|pair| ((pair.key.clone(), pair.url.clone()), pair))
            .collect();
        for pair in fresh.pairs {
            let key = (pair.key.clone(), pair.url.clone());
            match pairs.entry(key) {
                std::collections::btree_map::Entry::Occupied(mut found) => {
                    found.get_mut().days.extend(pair.days)
                }
                std::collections::btree_map::Entry::Vacant(slot) => {
                    slot.insert(pair);
                }
            }
        }
        self.pairs = pairs.into_values().collect();
        self.lookups.extend(fresh.lookups);
        self.discovery = fresh.discovery.or(self.discovery);
    }
}

/// A row of the provider's separate regional query export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct WebmasterQueryFileRow {
    pub host: String,
    pub region: String,
    pub phrase: String,
    pub url: String,
    pub day: WebmasterLandingDay,
}

pub fn file_columns(columns: &[String]) -> bool {
    use crate::evaluation_import::header_key;
    let columns: BTreeSet<_> = columns.iter().map(|column| header_key(column)).collect();
    ["url", "запрос"]
        .iter()
        .all(|column| columns.contains(*column))
        && ["host", "хост"]
            .iter()
            .any(|column| columns.contains(*column))
        && ["region", "регион"]
            .iter()
            .any(|column| columns.contains(*column))
}

pub fn file_pairs(records: &[crate::evaluation_import::Record]) -> Vec<WebmasterQueryFileRow> {
    use crate::evaluation_import::{Metric, header_key};
    use crate::webmaster_landing::ctr;
    use rust_decimal::prelude::ToPrimitive;

    let dimension = |row: &crate::evaluation_import::Record, names: &[&str]| {
        row.dimensions
            .iter()
            .find(|(key, value)| {
                names.contains(&header_key(key).as_str()) && !value.trim().is_empty()
            })
            .map(|(_, value)| value.trim().to_owned())
    };
    records
        .iter()
        .filter_map(|row| {
            let host = dimension(row, &["host", "хост"])?;
            let region = dimension(row, &["region", "регион"])?;
            let phrase = row.query.trim().to_owned();
            let url = dimension(row, &["url"])?;
            if phrase.is_empty()
                || !["/", "https://", "http://"]
                    .iter()
                    .any(|prefix| url.starts_with(prefix))
            {
                return None;
            }
            let count = |metric| {
                let count = row.metric(metric)?;
                (count >= Decimal::ZERO && count.fract().is_zero())
                    .then(|| count.to_u64())
                    .flatten()
            };
            let impressions = count(Metric::Impressions)?;
            let clicks = count(Metric::Clicks)?;
            if clicks > impressions {
                return None;
            }
            Some(WebmasterQueryFileRow {
                host,
                region,
                phrase,
                url,
                day: WebmasterLandingDay {
                    date: row.date?,
                    impressions,
                    clicks,
                    position: row.position,
                    ctr: ctr(impressions, clicks),
                },
            })
        })
        .collect()
}

/// One option explicitly recorded in Gate 1's page semantics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct WebmasterQueryTarget {
    pub key: String,
    pub semantic_key: String,
    pub phrase: String,
    pub source_id: Option<Uuid>,
    pub semantic_page: String,
    pub wordstat_frequency: Option<String>,
    pub relevance: Option<Relevance>,
    pub not_relevant: bool,
    pub jtbd_id: Option<Uuid>,
    pub jtbd_scope: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryLandingStatus {
    ExpectedPage,
    OtherPage,
    SeveralPages,
    Unassessed,
    Insufficient,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WebmasterQueryPeriod {
    pub period: ReportFactPeriod,
    pub totals: WebmasterLandingTotals,
    pub covered_days: u64,
    pub complete: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WebmasterQueryChange {
    pub impressions: Decimal,
    pub clicks: Decimal,
    pub ctr_points: Option<Decimal>,
    pub position: Option<Decimal>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WebmasterQueryUrlResult {
    pub url: String,
    pub matches_page: bool,
    pub current: WebmasterQueryPeriod,
    pub previous: Option<WebmasterQueryPeriod>,
    pub change: Option<WebmasterQueryChange>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WebmasterQueryResult {
    pub key: String,
    pub phrase: String,
    pub target: Option<WebmasterQueryTarget>,
    pub status: QueryLandingStatus,
    pub coverage: Option<QueryCoverage>,
    pub urls: Vec<WebmasterQueryUrlResult>,
}

fn period_result(
    days: &BTreeMap<NaiveDate, WebmasterLandingDay>,
    period: ReportFactPeriod,
) -> Option<WebmasterQueryPeriod> {
    if period.start > period.end {
        return None;
    }
    let measured: Vec<_> = days
        .range(period.start..=period.end)
        .map(|(_, day)| day.clone())
        .collect();
    let covered_days = measured.len() as u64;
    let complete = (period.end - period.start).num_days() as u64 + 1 == covered_days;
    Some(WebmasterQueryPeriod {
        period,
        totals: totals(&measured)?,
        covered_days,
        complete,
    })
}

fn delta(
    current: &WebmasterQueryPeriod,
    previous: &WebmasterQueryPeriod,
) -> Option<WebmasterQueryChange> {
    if !current.complete || !previous.complete {
        return None;
    }
    let (a, b) = (&current.totals, &previous.totals);
    Some(WebmasterQueryChange {
        impressions: Decimal::from(a.impressions) - Decimal::from(b.impressions),
        clicks: Decimal::from(a.clicks) - Decimal::from(b.clicks),
        ctr_points: a.ctr.zip(b.ctr).map(|(a, b)| a - b),
        position: a.position.zip(b.position).map(|(a, b)| a - b),
    })
}

/// Keep provider query punctuation and word forms. Only case and spacing are normalised.
pub fn query_key(phrase: &str) -> String {
    phrase
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn compare(
    intended: &str,
    targets: Vec<WebmasterQueryTarget>,
    evidence: WebmasterQueryEvidence,
    period: ReportFactPeriod,
) -> Vec<WebmasterQueryResult> {
    let length = (period.end - period.start).num_days() + 1;
    let previous = u64::try_from(length).ok().and_then(|length| {
        Some(ReportFactPeriod {
            start: period.start.checked_sub_days(Days::new(length))?,
            end: period.start.pred_opt()?,
        })
    });
    let mut by_term: BTreeMap<String, Vec<_>> = BTreeMap::new();
    for pair in evidence.pairs {
        by_term.entry(pair.key.clone()).or_default().push(pair);
    }
    let mut targets: BTreeMap<_, _> = targets
        .into_iter()
        .map(|target| (target.key.clone(), target))
        .collect();
    let keys: BTreeSet<_> = by_term.keys().chain(targets.keys()).cloned().collect();
    keys.into_iter()
        .filter_map(|key| {
            let target = targets.remove(&key);
            let pairs = by_term.remove(&key).unwrap_or_default();
            let coverage = evidence.lookups.get(&key).copied().or(evidence.discovery);
            let phrase = target
                .as_ref()
                .map(|row| row.phrase.clone())
                .or_else(|| pairs.first().map(|pair| pair.phrase.clone()))?;
            let mut urls: Vec<_> = pairs
                .into_iter()
                .filter_map(|pair| {
                    let matches_page = pair.url == intended;
                    if target.is_none() && !matches_page {
                        return None;
                    }
                    let current = period_result(&pair.days, period)?;
                    let previous = previous.and_then(|period| period_result(&pair.days, period));
                    let change = previous
                        .as_ref()
                        .and_then(|previous| delta(&current, previous));
                    Some(WebmasterQueryUrlResult {
                        url: pair.url,
                        matches_page,
                        current,
                        previous,
                        change,
                    })
                })
                .collect();
            urls.sort_by_key(|row| (!row.matches_page, row.url.clone()));
            let mut shown = urls.iter().filter(|row| row.current.totals.impressions > 0);
            let status = match (target.is_some(), shown.next(), shown.next()) {
                (false, None, _) => return None,
                (false, _, _) => QueryLandingStatus::Unassessed,
                (true, Some(_), Some(_)) => QueryLandingStatus::SeveralPages,
                (true, Some(row), None) if !row.matches_page => QueryLandingStatus::OtherPage,
                (true, Some(row), None)
                    if row.current.complete && coverage == Some(QueryCoverage::Complete) =>
                {
                    QueryLandingStatus::ExpectedPage
                }
                _ => QueryLandingStatus::Insufficient,
            };
            Some(WebmasterQueryResult {
                key,
                phrase,
                target,
                status,
                coverage,
                urls,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate4_webmaster_query_pairs_keep_landing_metrics_and_missing_days_separate() {
        let day = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let key = "купить символ 2027 года".to_owned();
        let target = WebmasterQueryTarget {
            key: key.clone(),
            semantic_key: key.clone(),
            phrase: key.clone(),
            source_id: None,
            semantic_page: "product:koza".into(),
            wordstat_frequency: Some("900".into()),
            relevance: None,
            not_relevant: false,
            jtbd_id: None,
            jtbd_scope: None,
        };
        let row = |url: &str, impressions, clicks| WebmasterQueryPair {
            key: key.clone(),
            phrase: key.clone(),
            url: url.into(),
            days: BTreeMap::from([(
                day,
                WebmasterLandingDay::new(day, impressions, clicks, Some(4.0)),
            )]),
        };
        let intended = "https://shop.example/simvol-2027-koza";
        let alternate = "https://shop.example/kollekcii";
        let mut evidence = WebmasterQueryEvidence {
            pairs: vec![row(intended, 100, 4), row(alternate, 50, 1)],
            lookups: BTreeMap::from([(key.clone(), QueryCoverage::Complete)]),
            discovery: None,
        };
        evidence.merge(WebmasterQueryEvidence {
            pairs: vec![row(intended, 100, 4)],
            ..Default::default()
        });
        let result = compare(
            intended,
            vec![target.clone()],
            evidence.clone(),
            ReportFactPeriod {
                start: day,
                end: day,
            },
        );
        assert_eq!(result[0].status, QueryLandingStatus::SeveralPages);
        assert_eq!(result[0].urls[0].current.totals.impressions, 100);
        assert_eq!(result[0].urls[0].current.totals.ctr, Some(4.into()));
        assert_eq!(result[0].urls[1].current.totals.ctr, Some(2.into()));
        let gap = compare(
            intended,
            vec![target],
            evidence,
            ReportFactPeriod {
                start: day.pred_opt().unwrap(),
                end: day,
            },
        );
        assert!(!gap[0].urls[0].current.complete);
        assert!(gap[0].urls[0].change.is_none());
    }
}

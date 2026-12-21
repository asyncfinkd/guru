//! Gate 1 market evidence and Gate 5 attainable market boundary (#244).
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MarketUnit {
    Orders,
    Customers,
    Revenue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MarketEvidence {
    Fact,
    Hypothesis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MarketConfidence {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MarketEstimate {
    pub low: Decimal,
    pub high: Decimal,
    pub source: String,
    pub source_date: NaiveDate,
    pub method: String,
    pub assumptions: String,
    pub evidence: MarketEvidence,
    pub confidence: MarketConfidence,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MarketAssessment {
    pub category: String,
    pub segment: String,
    pub geography: String,
    pub service_conditions: String,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub unit: MarketUnit,
    pub tam: Option<MarketEstimate>,
    pub sam: Option<MarketEstimate>,
    pub capacity: Option<MarketEstimate>,
    /// User-confirmed match of the forecast's sales scope to these market boundaries.
    pub forecast_matches_market: bool,
}

impl MarketAssessment {
    pub fn valid(&self) -> bool {
        let text_valid = |s: &str| !s.trim().is_empty() && s.len() <= 4000;
        let estimate_valid = |e: &MarketEstimate| {
            e.low >= Decimal::ZERO
                && e.high >= e.low
                && text_valid(&e.source)
                && text_valid(&e.method)
                && text_valid(&e.assumptions)
        };
        self.start <= self.end
            && [
                &self.category,
                &self.segment,
                &self.geography,
                &self.service_conditions,
            ]
            .iter()
            .all(|s| text_valid(s))
            && [&self.tam, &self.sam, &self.capacity]
                .iter()
                .all(|e| e.as_ref().is_none_or(estimate_valid))
            && match (&self.tam, &self.sam) {
                (Some(tam), Some(sam)) => sam.low <= tam.low && sam.high <= tam.high,
                _ => true,
            }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MarketRestriction {
    Capacity,
    ServiceableMarket,
    TotalMarket,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MarketShare {
    pub low: Decimal,
    pub high: Decimal,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MarketResult {
    pub expected: Option<Decimal>,
    pub restriction: Option<MarketRestriction>,
    pub sam_share: Option<MarketShare>,
    pub tam_share: Option<MarketShare>,
}

/// The current forecast owns the business calculation. This function only caps its result
/// by compatible confirmed market/capacity evidence and derives market shares.
pub fn limit(
    assessment: &MarketAssessment,
    start: NaiveDate,
    end: NaiveDate,
    unit: MarketUnit,
    expected: Option<Decimal>,
) -> MarketResult {
    let expected = expected.filter(|v| *v >= Decimal::ZERO);
    let mut result = MarketResult {
        expected,
        restriction: None,
        sam_share: None,
        tam_share: None,
    };
    if !assessment.valid()
        || !assessment.forecast_matches_market
        || (assessment.start, assessment.end, assessment.unit) != (start, end, unit)
    {
        return result;
    }
    let Some(mut sales) = expected else {
        return result;
    };
    for (estimate, reason) in [
        (&assessment.capacity, MarketRestriction::Capacity),
        (&assessment.sam, MarketRestriction::ServiceableMarket),
        (&assessment.tam, MarketRestriction::TotalMarket),
    ] {
        if let Some(e) = estimate
            .as_ref()
            .filter(|e| e.evidence == MarketEvidence::Fact && e.high < sales)
        {
            sales = e.high;
            result.restriction = Some(reason);
        }
    }
    result.expected = Some(sales);
    let share = |estimate: &Option<MarketEstimate>| {
        let e = estimate.as_ref().filter(|e| {
            e.evidence == MarketEvidence::Fact && e.low > Decimal::ZERO && sales <= e.low
        })?;
        Some(MarketShare {
            low: sales
                .checked_div(e.high)?
                .checked_mul(Decimal::ONE_HUNDRED)?,
            high: sales
                .checked_div(e.low)?
                .checked_mul(Decimal::ONE_HUNDRED)?,
        })
    };
    result.sam_share = share(&assessment.sam);
    result.tam_share = share(&assessment.tam);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()
    }
    fn estimate(n: i64) -> MarketEstimate {
        MarketEstimate {
            low: n.into(),
            high: n.into(),
            source: "source".into(),
            source_date: date(),
            method: "method".into(),
            assumptions: "none".into(),
            evidence: MarketEvidence::Fact,
            confidence: MarketConfidence::High,
        }
    }
    fn assessment() -> MarketAssessment {
        MarketAssessment {
            category: "category".into(),
            segment: "segment".into(),
            geography: "region".into(),
            service_conditions: "conditions".into(),
            start: date(),
            end: date(),
            unit: MarketUnit::Orders,
            tam: Some(estimate(10000)),
            sam: Some(estimate(2000)),
            capacity: Some(estimate(30)),
            forecast_matches_market: true,
        }
    }
    #[test]
    fn doc_market_attainable_share_with_capacity() {
        let a = assessment();
        let r = limit(&a, date(), date(), MarketUnit::Orders, Some(40.into()));
        assert_eq!(r.expected, Some(30.into()));
        assert_eq!(r.restriction, Some(MarketRestriction::Capacity));
        assert_eq!(r.sam_share.unwrap().low, Decimal::new(15, 1));
        assert_eq!(r.tam_share.unwrap().high, Decimal::new(3, 1));
    }
    #[test]
    fn doc_market_unknown_and_incompatible_denominators() {
        let mut a = assessment();
        a.tam = None;
        a.sam = None;
        let r = limit(&a, date(), date(), MarketUnit::Orders, Some(40.into()));
        assert_eq!(r.expected, Some(30.into()));
        assert!(r.tam_share.is_none() && r.sam_share.is_none());
        let r = limit(&a, date(), date(), MarketUnit::Revenue, Some(40.into()));
        assert_eq!(r.expected, Some(40.into()));
        assert!(r.restriction.is_none());
        assert!(
            limit(&a, date(), date(), MarketUnit::Orders, None)
                .expected
                .is_none()
        );
    }
    #[test]
    fn doc_market_ranges_and_hypotheses_do_not_create_false_precision() {
        let mut a = assessment();
        a.capacity = None;
        let tam = a.tam.as_mut().unwrap();
        tam.low = 8000.into();
        tam.high = 12000.into();
        let sam = a.sam.as_mut().unwrap();
        sam.evidence = MarketEvidence::Hypothesis;
        let r = limit(&a, date(), date(), MarketUnit::Orders, Some(40.into()));
        assert_eq!(r.expected, Some(40.into()));
        assert!(r.sam_share.is_none());
        let share = r.tam_share.unwrap();
        assert!(share.high > share.low);
        assert_eq!(share.high, Decimal::new(5, 1));
        a.forecast_matches_market = false;
        let r = limit(&a, date(), date(), MarketUnit::Orders, Some(40.into()));
        assert!(r.tam_share.is_none());
    }
}

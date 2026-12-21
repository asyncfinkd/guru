//! Direct serving settings and comparable approved budget limits.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DirectPayment {
    Clicks,
    Conversions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DirectLimitScope {
    Placement,
    Campaign,
    Package,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DirectLimitPeriod {
    Week,
    Dates { start: NaiveDate, end: NaiveDate },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DirectLimit {
    pub amount: Decimal,
    pub period: DirectLimitPeriod,
    pub scope: DirectLimitScope,
    /// The base limit is still visible when budget adaptation can change the effective limit.
    pub adaptive: bool,
}

impl DirectLimit {
    pub fn from_micros(
        amount: i64,
        period: DirectLimitPeriod,
        scope: DirectLimitScope,
        adaptive: bool,
    ) -> Option<Self> {
        (amount > 0).then(|| Self {
            amount: Decimal::new(amount, 6),
            period,
            scope,
            adaptive,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DirectStrategySettings {
    pub strategy: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal_id: Option<String>,
    pub payment: Option<DirectPayment>,
    pub limit: Option<DirectLimit>,
    pub scope: DirectLimitScope,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectCampaignStrategies {
    pub search: Option<DirectStrategySettings>,
    pub network: Option<DirectStrategySettings>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum DirectBudgetComparison {
    Matches,
    Differs { delta: Decimal },
    Unknown { reason: DirectBudgetReason },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DirectBudgetReason {
    ApprovedMissing,
    DirectMissing,
    Stale,
    Scope,
    Period,
    Currency,
    Vat,
}

pub struct DirectApprovedLimit<'a> {
    pub amount: Option<Decimal>,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub currency: &'a str,
    pub vat_mode: &'a str,
    pub scope_confirmed: bool,
}

pub fn compare_limit(
    approved: Option<DirectApprovedLimit<'_>>,
    direct: Option<&DirectLimit>,
    currency: Option<&str>,
    stale: bool,
) -> DirectBudgetComparison {
    use DirectBudgetReason::*;
    let unknown = |reason| DirectBudgetComparison::Unknown { reason };
    if stale {
        return unknown(Stale);
    }
    let Some(approved) = approved else {
        return unknown(ApprovedMissing);
    };
    let Some(amount) = approved.amount else {
        return unknown(ApprovedMissing);
    };
    let Some(direct) = direct else {
        return unknown(DirectMissing);
    };
    if !approved.scope_confirmed || direct.scope != DirectLimitScope::Placement {
        return unknown(Scope);
    }
    if direct.adaptive {
        return unknown(DirectMissing);
    }
    if direct.period
        != (DirectLimitPeriod::Dates {
            start: approved.start,
            end: approved.end,
        })
    {
        return unknown(Period);
    }
    if currency.is_none_or(|value| !value.eq_ignore_ascii_case(approved.currency)) {
        return unknown(Currency);
    }
    // Yandex specifies budget limits before VAT in its official Payments FAQ.
    if !approved
        .vat_mode
        .trim()
        .eq_ignore_ascii_case(crate::evaluation_api::DIRECT_REPORT_VAT)
    {
        return unknown(Vat);
    }
    let delta = direct.amount - amount;
    if delta.is_zero() {
        DirectBudgetComparison::Matches
    } else {
        DirectBudgetComparison::Differs { delta }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate3_strategy_budget_compares_only_the_same_scope_period_currency_and_vat() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        let approved = |vat_mode| DirectApprovedLimit {
            amount: Some(Decimal::from(1000)),
            start,
            end,
            currency: "RUB",
            vat_mode,
            scope_confirmed: true,
        };
        let mut actual = DirectLimit::from_micros(
            1_500_000_000,
            DirectLimitPeriod::Dates { start, end },
            DirectLimitScope::Placement,
            false,
        )
        .unwrap();
        let net = crate::evaluation_api::DIRECT_REPORT_VAT;
        assert_eq!(
            compare_limit(Some(approved(net)), Some(&actual), Some("RUB"), false),
            DirectBudgetComparison::Differs {
                delta: Decimal::from(500)
            }
        );
        assert_eq!(
            compare_limit(Some(approved("с НДС")), Some(&actual), Some("RUB"), false),
            DirectBudgetComparison::Unknown {
                reason: DirectBudgetReason::Vat
            }
        );
        actual.period = DirectLimitPeriod::Week;
        assert_eq!(
            compare_limit(Some(approved(net)), Some(&actual), Some("RUB"), false),
            DirectBudgetComparison::Unknown {
                reason: DirectBudgetReason::Period
            }
        );
        actual.scope = DirectLimitScope::Campaign;
        assert_eq!(
            compare_limit(Some(approved(net)), Some(&actual), Some("RUB"), false),
            DirectBudgetComparison::Unknown {
                reason: DirectBudgetReason::Scope
            }
        );
        assert_eq!(
            compare_limit(Some(approved(net)), Some(&actual), Some("RUB"), true),
            DirectBudgetComparison::Unknown {
                reason: DirectBudgetReason::Stale
            }
        );
    }
}

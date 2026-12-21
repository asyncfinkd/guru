use chrono::NaiveDate;
use guru_domain::direct_strategy::{
    DirectCampaignStrategies, DirectLimit, DirectLimitPeriod, DirectLimitScope, DirectPayment,
    DirectStrategySettings,
};
use serde_json::Value;

fn date(raw: &Value) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(raw.as_str()?, "%Y-%m-%d").ok()
}

fn budget(details: &Value, scope: DirectLimitScope) -> Option<DirectLimit> {
    let custom = &details["CustomPeriodBudget"];
    let week = details["WeeklySpendLimit"].as_i64();
    let (amount, period) = match details["BudgetType"].as_str() {
        Some("WEEKLY_BUDGET") => (week?, DirectLimitPeriod::Week),
        Some("CUSTOM_PERIOD_BUDGET") => period(custom)?,
        None if week.is_some() && custom.is_null() => (week?, DirectLimitPeriod::Week),
        None if week.is_none() && !custom.is_null() => period(custom)?,
        _ => return None,
    };
    let adaptive = details["BudgetIncreasePercent"]
        .as_u64()
        .is_some_and(|percent| percent > 0);
    DirectLimit::from_micros(amount, period, scope, adaptive)
}

fn period(details: &Value) -> Option<(i64, DirectLimitPeriod)> {
    let start = date(&details["StartDate"])?;
    let end = date(&details["EndDate"])?;
    (start <= end).then_some((
        details["SpendLimit"].as_i64()?,
        DirectLimitPeriod::Dates { start, end },
    ))
}

fn strategy(row: &Value, scope: DirectLimitScope) -> Option<DirectStrategySettings> {
    use DirectPayment::{Clicks, Conversions};
    let code = row["BiddingStrategyType"].as_str()?;
    let (field, payment) = match code {
        "HIGHEST_POSITION" => ("HighestPosition", Some(Clicks)),
        "WB_MAXIMUM_CLICKS" => ("WbMaximumClicks", Some(Clicks)),
        "WEEKLY_CLICK_PACKAGE" => ("WeeklyClickPackage", Some(Clicks)),
        "AVERAGE_CPC" => ("AverageCpc", Some(Clicks)),
        "AVERAGE_CPA" => ("AverageCpa", Some(Clicks)),
        "AVERAGE_CPA_MULTIPLE_GOALS" => ("AverageCpaMultipleGoals", Some(Clicks)),
        "MAXIMUM_VISIBILITY" => ("MaximumVisibility", None),
        "AVERAGE_CRR" => ("AverageCrr", Some(Clicks)),
        "WB_MAXIMUM_CONVERSION_RATE" => ("WbMaximumConversionRate", Some(Clicks)),
        "MAX_PROFIT" => ("MaxProfit", Some(Clicks)),
        "PAY_FOR_CONVERSION" => ("PayForConversion", Some(Conversions)),
        "PAY_FOR_CONVERSION_CRR" => ("PayForConversionCrr", Some(Conversions)),
        "PAY_FOR_CONVERSION_MULTIPLE_GOALS" => ("PayForConversionMultipleGoals", Some(Conversions)),
        "PAY_FOR_CONVERSION_MAX_PROFIT" => ("PayForConversionMaxProfit", Some(Conversions)),
        _ => ("", None),
    };
    Some(DirectStrategySettings {
        strategy: (code != "UNKNOWN").then(|| code.to_owned()),
        goal_id: row[field]["GoalId"]
            .as_u64()
            .filter(|id| *id > 0)
            .map(|id| id.to_string()),
        payment,
        limit: budget(&row[field], scope),
        scope,
    })
}

pub(super) fn strategies(settings: &Value) -> DirectCampaignStrategies {
    use DirectLimitScope::{Campaign, Package, Placement};
    let bidding = &settings["BiddingStrategy"];
    if !settings["PackageBiddingStrategy"].is_null() {
        let package = |placement: &Value| {
            (placement["BiddingStrategyType"].as_str() != Some("SERVING_OFF")).then_some(
                DirectStrategySettings {
                    strategy: None,
                    goal_id: None,
                    payment: None,
                    limit: None,
                    scope: Package,
                },
            )
        };
        return DirectCampaignStrategies {
            search: package(&bidding["Search"]),
            network: package(&bidding["Network"]),
        };
    }

    if bidding["Network"]["BiddingStrategyType"] == "NETWORK_DEFAULT" {
        let shared = strategy(&bidding["Search"], Campaign);
        return DirectCampaignStrategies {
            search: shared.clone(),
            network: shared.filter(|row| row.strategy.as_deref() != Some("SERVING_OFF")),
        };
    }
    DirectCampaignStrategies {
        search: strategy(&bidding["Search"], Placement),
        network: strategy(&bidding["Network"], Placement),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn reads_separate_strategies_and_exact_limit_period() {
        let response = json!({
            "BiddingStrategy": {
                "Search": {
                    "BiddingStrategyType": "HIGHEST_POSITION",
                    "HighestPosition": {}
                },
                "Network": {
                    "BiddingStrategyType": "PAY_FOR_CONVERSION",
                    "PayForConversion": {
                        "BudgetType": "CUSTOM_PERIOD_BUDGET",
                        "CustomPeriodBudget": {
                            "SpendLimit": 1500000000_i64,
                            "StartDate": "2026-12-07",
                            "EndDate": "2026-12-20"
                        }
                    }
                }
            }
        });
        let result = strategies(&response);
        let search = result.search.unwrap();
        assert_eq!(search.strategy.as_deref(), Some("HIGHEST_POSITION"));
        assert_eq!(search.payment, Some(DirectPayment::Clicks));
        assert_eq!(search.limit, None);
        let network = result.network.unwrap();
        assert_eq!(network.payment, Some(DirectPayment::Conversions));
        let limit = network.limit.unwrap();
        assert_eq!(limit.amount, 1500.into());
        assert_eq!(limit.scope, DirectLimitScope::Placement);
        assert_eq!(
            limit.period,
            DirectLimitPeriod::Dates {
                start: NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(),
                end: NaiveDate::from_ymd_opt(2026, 12, 20).unwrap()
            }
        );
    }

    #[test]
    fn preserves_campaign_shared_and_package_limit_scope() {
        let mut response = json!({
            "BiddingStrategy": {
                "Search": {
                    "BiddingStrategyType": "WB_MAXIMUM_CONVERSION_RATE",
                    "WbMaximumConversionRate": {
                        "WeeklySpendLimit": 1500000000_i64,
                        "BudgetIncreasePercent": 10
                    }
                },
                "Network": {"BiddingStrategyType": "NETWORK_DEFAULT"}
            }
        });
        let result = strategies(&response);
        assert_eq!(result.network, result.search);
        let limit = result.search.unwrap().limit.unwrap();
        assert_eq!(limit.scope, DirectLimitScope::Campaign);
        assert_eq!(limit.period, DirectLimitPeriod::Week);
        assert!(limit.adaptive);

        response["PackageBiddingStrategy"] = json!({"Id": 15});
        let package = strategies(&response).network.unwrap();
        assert_eq!(package.scope, DirectLimitScope::Package);
        assert_eq!(package.limit, None);
    }
}

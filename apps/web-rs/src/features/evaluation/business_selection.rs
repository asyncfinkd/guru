//! Selection of the confirmed Direct cohort shared by Gate 4 business/finance
//! and Gate 6 reports. See `evaluation/business-selection.ts` and the domain's
//! «Confirmed business outcomes for Direct» section.

use chrono::NaiveDate;
use guru_contracts::{
    BusinessPeriodView, BusinessTarget, EvalExactDirectReport, EvaluationTool, Uuid,
};
use percent_encoding::percent_decode_str;

use super::links::business_fact_hash;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct BusinessScope {
    pub product: Option<Uuid>,
    pub placement: Option<EvaluationTool>,
    pub campaign: Option<Uuid>,
    pub editable: bool,
}

/// The exact report also identifies the dates. Older business links could
/// omit the report ID and are usable only when they identify a single cohort.
struct RequestedPeriod {
    campaign: Uuid,
    page: String,
    report: Option<Uuid>,
    dates: Option<(NaiveDate, NaiveDate)>,
}

impl RequestedPeriod {
    fn from_exact(scope: BusinessScope, report: &EvalExactDirectReport) -> Option<Self> {
        if scope.placement != Some(report.placement)
            || scope
                .product
                .is_some_and(|product| report.page.product_id != Some(product))
            || scope
                .campaign
                .is_some_and(|campaign| report.campaign_id != campaign)
        {
            return None;
        }
        Some(Self {
            campaign: report.campaign_id,
            page: report.page.key.clone(),
            report: Some(report.report_id),
            dates: Some((report.result.period_start, report.result.period_end)),
        })
    }

    fn from_fragment(scope: BusinessScope, fragment: &str) -> Option<Self> {
        let placement = scope.placement?;
        if !matches!(
            placement,
            EvaluationTool::YandexSearch | EvaluationTool::YandexRsya
        ) {
            return None;
        }
        let product = scope
            .product
            .map_or_else(|| "company".to_owned(), |id| id.to_string());
        let prefix = format!("g4-report-fact/{}/{product}/business/", placement.as_str());
        let rest = fragment
            .strip_prefix('#')
            .unwrap_or(fragment)
            .strip_prefix(&prefix)?;
        let mut parts = rest.split('/');
        let campaign = percent_decode_str(parts.next()?)
            .decode_utf8()
            .ok()?
            .parse()
            .ok()?;
        if scope.campaign.is_some_and(|expected| campaign != expected) {
            return None;
        }
        let page = percent_decode_str(parts.next()?)
            .decode_utf8()
            .ok()?
            .into_owned();
        if page.is_empty() {
            return None;
        }
        let report = match parts.next().filter(|part| !part.is_empty()) {
            Some(report) => Some(
                percent_decode_str(report)
                    .decode_utf8()
                    .ok()?
                    .parse()
                    .ok()?,
            ),
            None => None,
        };
        Some(Self {
            campaign,
            page,
            report,
            dates: None,
        })
    }

    fn matches(&self, period: &BusinessPeriodView) -> bool {
        let context = &period.period.context;
        let target = &context.target;
        target.campaign_id == self.campaign
            && target.page_key == self.page
            && self.report.is_none_or(|report| report == target.report_id)
            && self
                .dates
                .is_none_or(|dates| dates == (context.period_start, context.period_end))
    }
}

pub struct BusinessSelection<'a> {
    pub periods: Vec<&'a BusinessPeriodView>,
    pub current: Option<&'a BusinessPeriodView>,
    pub anchor: Option<String>,
    pub locked: bool,
    pub unavailable: bool,
}

impl BusinessScope {
    pub fn linked_campaign(self, fragment: &str) -> Option<Uuid> {
        RequestedPeriod::from_fragment(self, fragment).map(|request| request.campaign)
    }

    pub fn select<'a>(
        self,
        all: &'a [BusinessPeriodView],
        fragment: &str,
        exact: Option<&EvalExactDirectReport>,
        selected: Option<&BusinessTarget>,
    ) -> BusinessSelection<'a> {
        let locked = exact.is_some();
        let requested = match exact {
            Some(report) => RequestedPeriod::from_exact(self, report),
            None => RequestedPeriod::from_fragment(self, fragment),
        };
        let periods = all
            .iter()
            .filter(|period| {
                let target = &period.period.context.target;
                self.placement
                    .is_none_or(|placement| placement == target.placement)
                    && self
                        .campaign
                        .is_none_or(|campaign| campaign == target.campaign_id)
                    && (self.editable || !period.period.records.is_empty())
                    && (!locked
                        || requested
                            .as_ref()
                            .is_some_and(|request| request.matches(period)))
            })
            .collect::<Vec<_>>();
        let selected = (!locked).then_some(selected).flatten();
        let current = if let Some(selected) = selected {
            periods
                .iter()
                .copied()
                .find(|period| period.period.context.target == *selected)
        } else if let Some(request) = &requested {
            let mut matching = periods
                .iter()
                .copied()
                .filter(|period| request.matches(period));
            matching.next().filter(|_| matching.next().is_none())
        } else {
            let preferred = periods
                .iter()
                .copied()
                .filter(|period| {
                    self.product
                        .is_none_or(|product| period.period.context.product_id == Some(product))
                })
                .collect::<Vec<_>>();
            let defaults = if preferred.is_empty() {
                &periods
            } else {
                &preferred
            };
            defaults
                .iter()
                .copied()
                .find(|period| !period.period.records.is_empty())
                .or_else(|| defaults.first().copied())
        };
        let anchor = current
            .map(|period| {
                let target = &period.period.context.target;
                business_fact_hash(
                    target.placement,
                    self.product,
                    target.campaign_id,
                    &target.page_key,
                    Some(target.report_id),
                )
            })
            .or_else(|| {
                let (request, placement) = requested.as_ref().zip(self.placement)?;
                Some(business_fact_hash(
                    placement,
                    self.product,
                    request.campaign,
                    &request.page,
                    request.report,
                ))
            });
        let unavailable =
            current.is_none() && (locked || requested.is_some() || selected.is_some());
        BusinessSelection {
            periods,
            current,
            anchor,
            locked,
            unavailable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn period(report: u128, product: Uuid, confirmed: bool) -> BusinessPeriodView {
        let target = json!({
            "campaign_id": Uuid::from_u128(1), "report_id": Uuid::from_u128(report),
            "placement": "yandex_search", "page_key": "fixed:/landing"
        });
        let records = if confirmed {
            vec![
                json!({"confirmed_at": "2026-12-19T00:00:00Z", "target": target, "version": 1,
                "lead": {"date": "2026-12-19", "lead_id": "lead-1", "qualification": "qualified",
                    "source": "workshop", "orders": []}}),
            ]
        } else {
            Vec::new()
        };
        serde_json::from_value(json!({
            "accepts_new": true, "records": records, "sold_products": {},
            "context": {"target": target, "product_id": product, "account_id": "1",
                "attribution": "last", "coverage": "full", "campaign": "Нить",
                "external_campaign_id": "1", "currency": "RUB", "page_url": "https://example.test/",
                "period_start": "2026-12-01", "period_end": "2026-12-31", "time_zone": "Europe/Moscow", "vat": "included"},
            "metrics": {"excluded_leads": 0, "unverified_leads": 0}
        })).unwrap()
    }

    #[test]
    fn editable_default_prefers_the_acquisition_cohort_read_only_requires_facts() {
        let acquisition = Uuid::from_u128(2);
        let sales = period(5, Uuid::from_u128(3), true);
        let own = period(6, acquisition, false);
        let periods = [sales.clone(), own.clone()];
        let mut scope = BusinessScope {
            product: Some(acquisition),
            editable: true,
            ..Default::default()
        };
        assert_eq!(scope.select(&periods, "", None, None).current, Some(&own));
        scope.editable = false;
        let result = scope.select(&periods, "", None, None);
        assert_eq!(result.periods, vec![&sales]);
        assert_eq!(result.current, Some(&sales));
    }

    #[test]
    fn legacy_link_requires_a_unique_period_and_exact_link_preserves_report_identity() {
        let product = Uuid::from_u128(2);
        let periods = [period(5, product, true), period(6, product, true)];
        let scope = BusinessScope {
            product: Some(product),
            placement: Some(EvaluationTool::YandexSearch),
            ..Default::default()
        };
        let target = &periods[1].period.context.target;
        let legacy = business_fact_hash(
            target.placement,
            Some(product),
            target.campaign_id,
            &target.page_key,
            None,
        );
        let unresolved = scope.select(&periods, &legacy, None, None);
        assert!(unresolved.unavailable);
        assert!(unresolved.current.is_none());
        assert_eq!(unresolved.anchor.as_deref(), Some(legacy.as_str()));
        let exact = business_fact_hash(
            target.placement,
            Some(product),
            target.campaign_id,
            &target.page_key,
            Some(target.report_id),
        );
        let resolved = scope.select(&periods, &exact, None, None);
        assert!(!resolved.unavailable);
        assert_eq!(resolved.current, Some(&periods[1]));
        assert_eq!(resolved.anchor.as_deref(), Some(exact.as_str()));
    }
}

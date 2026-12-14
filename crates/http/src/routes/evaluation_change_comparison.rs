//! Exact page-attributed Direct evidence for a recorded RSYA change.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{NaiveDate, Utc};
use guru_db::evaluation::EvaluationData;
use guru_db::evaluation_landings::Confirmation;
use guru_db::evaluation_plans::IterationRow;
use guru_domain::evaluation_change_comparison::{self as comparison, Delta, Facts, Reason, Window};
use guru_domain::evaluation_import::{Meta, Metric};
use guru_domain::evaluation_iteration::TargetMetric;
use guru_domain::evaluation_tools::Tool;
use guru_domain::passport_metrics;
use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::evaluation_business::{self, BusinessPeriod};
use super::evaluation_import::stored_meta;
use super::evaluation_landings::{
    self as landings, EvalLandingPage, EvalLandingResult, ReportRows, Sources,
};
use crate::AppState;
use crate::error::ApiResult;
use crate::extract::CurrentUser;

const PLACEMENT: &str = "yandex_rsya";

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalIteratedComparison {
    pub iteration_id: Uuid,
    pub campaign: String,
    pub change_date: NaiveDate,
    pub metric: Option<TargetMetric>,
    pub before: Option<Window>,
    pub after: Option<Window>,
    pub evidence: Option<EvalChangeEvidence>,
    pub delta: Option<Delta>,
    pub reason: Option<Reason>,
    pub overlapping_changes: Vec<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalChangeEvidence {
    pub page_url: String,
    pub currency: String,
    pub goal: String,
    pub before_report: Uuid,
    pub before_source: String,
    pub after_report: Uuid,
    pub after_source: String,
    pub business_records: bool,
}

fn metric(row: &IterationRow) -> Option<TargetMetric> {
    serde_json::from_value(serde_json::Value::String(row.target_metric.clone()?)).ok()
}

fn requires_business(metric: TargetMetric) -> bool {
    matches!(
        metric,
        TargetMetric::Cpl | TargetMetric::Leads | TargetMetric::Roas
    )
}

fn scope_key(result: &EvalLandingResult) -> Option<String> {
    result
        .product_id
        .map(|id| format!("product:{id}"))
        .or_else(|| result.page_key.clone())
}

fn compatible(before: &Meta, after: &Meta) -> bool {
    !before.time_zone.is_empty()
        && before.time_zone == after.time_zone
        && before.account_id == after.account_id
        && before.currency == after.currency
        && before.vat == after.vat
        && before.coverage == after.coverage
        && before.attribution == after.attribution
        && before.conversion_definition == after.conversion_definition
        && before.conversion_kind == after.conversion_kind
}

struct Candidate<'a> {
    result: &'a EvalLandingResult,
    report: &'a ReportRows<'a>,
    page: &'a EvalLandingPage,
}

impl Candidate<'_> {
    fn complete(&self) -> bool {
        let (_, imported) = stored_meta(&self.report.import.meta.0);
        imported
            .direct_requested_end
            .is_none_or(|end| end == self.result.period_end)
            && self.result.complete_scope
    }

    fn fits(&self, window: Window) -> bool {
        self.result.period_start == window.start && self.result.period_end == window.end
    }

    fn facts(&self, business: Option<&BusinessPeriod>) -> Facts {
        let known = |metric, value: Option<Decimal>| {
            value.filter(|v| !self.result.incomplete.contains(&metric) && *v >= Decimal::ZERO)
        };
        let goal = self.report.meta.conversion_definition.trim();
        Facts {
            impressions: known(Metric::Impressions, self.result.impressions),
            clicks: known(Metric::Clicks, self.result.clicks),
            spend: known(Metric::Spend, self.result.spend)
                .filter(|_| !self.result.currency.is_empty()),
            goal_conversions: known(Metric::Conversions, self.result.conversions)
                .filter(|_| !goal.is_empty() && !goal.to_lowercase().contains("все цели")),
            qualified_leads: business
                .filter(|period| period.metrics.unverified_leads == 0)
                .and_then(|period| period.metrics.qualified_leads)
                .map(Decimal::from),
            received: business.and_then(|period| period.metrics.received),
        }
    }
}

struct Scope<'a> {
    data: &'a EvaluationData,
    product: Option<Uuid>,
    pages: BTreeMap<String, EvalLandingPage>,
    landings: BTreeMap<Uuid, Vec<Confirmation>>,
    periods: BTreeMap<String, i64>,
    business: Vec<BusinessPeriod>,
}

impl Scope<'_> {
    fn duration(&self, page: &EvalLandingPage) -> Option<i64> {
        let key = if let Some(id) = self.product {
            id.to_string()
        } else if page.key.starts_with("category:") {
            page.key.clone()
        } else {
            "company".to_owned()
        };
        self.periods.get(&key).copied()
    }

    fn business(&self, candidate: &Candidate<'_>) -> Option<&BusinessPeriod> {
        self.business.iter().find(|period| {
            period.context.target.report_id == candidate.result.report_id
                && period.context.target.page_key == candidate.page.key
                && period.context.target.placement == Tool::YandexRsya
                && period.context.page_url == candidate.page.url
        })
    }

    fn compare(&self, row: &IterationRow, out: &mut EvalIteratedComparison) -> Result<(), Reason> {
        if row.status == "planned" {
            return Err(Reason::Planned);
        }
        let campaign = row.campaign_id.ok_or(Reason::NoCampaign)?;
        let metric = out.metric.ok_or(Reason::NoMetric)?;
        let check = row.check_date.ok_or(Reason::NoCheckDate)?;
        let histories = self
            .landings
            .get(&campaign)
            .ok_or(Reason::MissingEvidence)?;
        let sources = Sources::for_report(self.data, campaign, PLACEMENT, None)
            .map_err(|_| Reason::MissingEvidence)?;
        let facts = landings::results_by_report(&sources.reports, histories);
        let reports: BTreeMap<_, _> = sources.reports.iter().map(|r| (r.import.id, r)).collect();
        let candidates: Vec<_> = facts
            .iter()
            .filter_map(|result| {
                let page = self.pages.get(&scope_key(result)?)?;
                let report = *reports.get(&result.report_id)?;
                (page.url == result.page_url
                    && page.product_id == self.product
                    && result.product_id == self.product)
                    .then_some(Candidate {
                        result,
                        report,
                        page,
                    })
            })
            .collect();

        let pages: BTreeSet<_> = candidates
            .iter()
            .map(|candidate| candidate.page.key.as_str())
            .collect();
        if pages.len() > 1 {
            return Err(Reason::AmbiguousScope);
        }
        let page = candidates.first().ok_or(Reason::MissingEvidence)?.page;
        let (before, after) =
            comparison::windows(row.change_date, Some(check), self.duration(page))?;
        out.before = Some(before);
        out.after = Some(after);
        out.overlapping_changes = self
            .data
            .iterations
            .iter()
            .filter(|other| {
                other.id != row.id
                    && other.campaign_id == Some(campaign)
                    && other.product_id == row.product_id
                    && other.status != "planned"
                    && (before.start..=after.end).contains(&other.change_date)
            })
            .map(|other| other.id)
            .collect();

        if after.end >= passport_metrics::control_day(Utc::now()) {
            return Err(Reason::IncompletePeriod);
        }
        let before_rows: Vec<_> = candidates
            .iter()
            .filter(|row| row.fits(before) && row.complete())
            .collect();
        let after_rows: Vec<_> = candidates
            .iter()
            .filter(|row| row.fits(after) && row.complete())
            .collect();
        if before_rows.is_empty() || after_rows.is_empty() {
            return Err(Reason::IncompletePeriod);
        }
        // Sources are newest first. Only the newest complete report for each exact window participates.
        let left = before_rows[0];
        let right = after_rows[0];
        if !compatible(&left.report.meta, &right.report.meta) {
            return Err(Reason::IncompatibleEvidence);
        }

        let business_records = requires_business(metric);
        out.evidence = Some(EvalChangeEvidence {
            page_url: page.url.clone(),
            currency: left.result.currency.clone(),
            goal: left.report.meta.conversion_definition.clone(),
            before_report: left.result.report_id,
            before_source: left.result.source.clone(),
            after_report: right.result.report_id,
            after_source: right.result.source.clone(),
            business_records,
        });
        out.delta = Some(comparison::compare(
            &left.facts(self.business(left)),
            &right.facts(self.business(right)),
            metric,
        )?);
        Ok(())
    }
}

pub(super) async fn load(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    data: &EvaluationData,
) -> ApiResult<Vec<EvalIteratedComparison>> {
    let changes: Vec<_> = data
        .iterations
        .iter()
        .filter(|row| row.product_id == product)
        .collect();
    if changes.is_empty() {
        return Ok(Vec::new());
    }
    let periods = guru_db::passport_periods::list(&state.pool, user.id, project)
        .await?
        .into_iter()
        .filter_map(|row| {
            let days = passport_metrics::days(&super::passport_metrics::settings(&row))?;
            Some((row.scope, days))
        })
        .collect();
    let business = if changes
        .iter()
        .any(|row| metric(row).is_some_and(requires_business))
    {
        evaluation_business::periods_for_scope(state, user, project, product).await?
    } else {
        Vec::new()
    };
    let scope = Scope {
        data,
        product,
        periods,
        business,
        pages: landings::pages(state, user, project)
            .await?
            .into_iter()
            .map(|page| (page.key.clone(), page))
            .collect(),
        landings: guru_db::evaluation_landings::placement_history(&state.pool, project, PLACEMENT)
            .await?,
    };
    Ok(changes
        .into_iter()
        .map(|row| {
            let mut result = EvalIteratedComparison {
                iteration_id: row.id,
                campaign: row.campaign_name.clone(),
                change_date: row.change_date,
                metric: metric(row),
                before: None,
                after: None,
                evidence: None,
                delta: None,
                reason: None,
                overlapping_changes: Vec::new(),
            };
            result.reason = scope.compare(row, &mut result).err();
            result
        })
        .collect())
}

use std::collections::BTreeSet;

use guru_db::evaluation::EvaluationData;
use guru_domain::forecasting_baseline::{self as domain, ForecastBaselineStatus, Selection};
use guru_domain::passport_metrics::{Timing, date};
use guru_domain::report_page_facts::{FactSample, ReportFactPeriod, ReportFactSource};
use uuid::Uuid;

use crate::AppState;
use crate::error::ApiResult;
use crate::extract::CurrentUser;

use super::{forecast_plan_context as plans, forecasting, report_page_facts};

pub(super) fn period(timing: &Timing) -> Option<ReportFactPeriod> {
    let before = timing.before.as_ref().filter(|_| timing.planned)?;
    let start = date(&before.start)?;
    let end = date(&before.end)?;
    (start <= end && end < forecasting::today()).then_some(ReportFactPeriod { start, end })
}

pub(super) async fn load(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    data: &EvaluationData,
    disabled: &BTreeSet<String>,
    prepared: &plans::Prepared,
) -> ApiResult<Option<Selection>> {
    let Some(period) = period(&prepared.timing) else {
        return Ok(None);
    };
    let samples = report_page_facts::samples(
        state,
        user,
        project,
        product,
        data,
        disabled,
        report_page_facts::SampleWindow::Exact(period),
    )
    .await?;
    Ok(Some(select(period, samples, prepared.baseline_plan())))
}

pub(super) fn select(
    period: ReportFactPeriod,
    mut samples: Vec<FactSample>,
    plan: Option<&plans::ForecastCampaignPlan>,
) -> Selection {
    let mut scoped_direct = false;
    let mut attribution_mismatch = false;
    let mut conversion_mismatch = false;
    let mut matching_reports = BTreeSet::new();
    if let Some(plan) = plan {
        for sample in samples.iter().filter(|sample| {
            sample.scope.source == ReportFactSource::Direct
                && sample.period == period
                && sample.complete_through >= period.end
                && plans::belongs_to(plan, sample)
        }) {
            scoped_direct = true;
            if let Some((report, basis)) = sample
                .report_id
                .zip(sample.basis.as_ref())
                .filter(|_| plans::comparable_spend(plan, sample))
            {
                let agrees = |approved: &str, actual: &str| {
                    approved.trim().is_empty()
                        || approved.trim().eq_ignore_ascii_case(actual.trim())
                };
                let attribution_agrees = agrees(&plan.attribution, &basis.attribution);
                let conversion_agrees = agrees(&plan.conversion_definition, &basis.conversion);
                attribution_mismatch |= !attribution_agrees;
                conversion_mismatch |= !conversion_agrees;
                if !attribution_agrees || !conversion_agrees {
                    continue;
                }
                matching_reports.insert(report);
            }
        }
    }
    samples.retain(|sample| match sample.scope.source {
        ReportFactSource::Direct | ReportFactSource::Business => plan.is_some_and(|plan| {
            plans::belongs_to(plan, sample)
                && sample
                    .report_id
                    .is_some_and(|id| matching_reports.contains(&id))
        }),
        _ => plan.is_none_or(|plan| {
            sample.scope.page_key == plan.page_key && sample.scope.page_url == plan.page_url
        }),
    });
    let mut selected = domain::select(period, samples);
    if plan.is_none() {
        selected.view.status = ForecastBaselineStatus::PaidScopeUnconfirmed;
    } else if scoped_direct && matching_reports.is_empty() {
        selected.view.status = if attribution_mismatch {
            ForecastBaselineStatus::AttributionMismatch
        } else if conversion_mismatch {
            ForecastBaselineStatus::ConversionDefinitionMismatch
        } else {
            ForecastBaselineStatus::PaidBasisMissing
        };
    } else if !scoped_direct {
        selected.view.status = ForecastBaselineStatus::NoPaidScope;
    }
    selected
}

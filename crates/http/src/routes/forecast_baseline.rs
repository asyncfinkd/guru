use std::collections::BTreeSet;

use guru_db::evaluation::EvaluationData;
use guru_domain::forecasting_baseline::{self as domain, Selection};
use guru_domain::passport_metrics::{Timing, date};
use guru_domain::report_page_facts::ReportFactPeriod;
use uuid::Uuid;

use crate::AppState;
use crate::error::ApiResult;
use crate::extract::CurrentUser;

use super::{forecasting, report_page_facts};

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
    period: ReportFactPeriod,
) -> ApiResult<Selection> {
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
    Ok(domain::select(period, samples))
}

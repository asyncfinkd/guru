//! Gate 6 comparison of the approved plan, immutable forecast and saved facts.

use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, Utc};
use guru_db::evaluation::EvaluationData;
use guru_db::forecast_learning;
use guru_domain::evaluation_import::Metric as PlanMetric;
use guru_domain::evaluation_plan::deviation;
use guru_domain::evaluation_tools::{self, Tool};
use guru_domain::forecasting_pace::{ForecastGoalAssessment, ForecastGoalSchedule, assess};
use guru_domain::product_goal;
use guru_domain::report_page_facts::{
    FactBasis, FactSample, ReportFactMetric as Metric, ReportFactPeriod, ReportFactScope,
    ReportFactSource,
};
use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::ApiResult;
use crate::extract::CurrentUser;

use super::evaluation_approved::{
    self, EvalApprovedComparison, EvalApprovedMetric, EvalApprovedQuery, EvalApprovedReason,
};
use super::forecast_campaign_lock::{self, CampaignForecastLock};
use super::forecast_goal_binding::{self, SavedGoalBinding};
use super::forecasting;
use super::report_forecast_changes::{self, ForecastReportChange};
use super::report_page_facts::{self, SampleWindow};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ForecastComparisonReason {
    NoForecast,
    SeveralForecasts,
    NoMetric,
    NoFact,
    BasisMismatch,
    GoalMismatch,
}

impl ForecastComparisonReason {
    fn label(self) -> &'static str {
        match self {
            Self::NoForecast => "Нет прогноза, зафиксированного до начала периода",
            Self::SeveralForecasts => "Нет однозначной версии прогноза",
            Self::NoMetric => "Показатель отсутствует в прогнозе",
            Self::NoFact => "Нет полного факта по этому показателю",
            Self::BasisMismatch => "Условия отчёта и прогноза различаются",
            Self::GoalMismatch => "Версия цели отличается",
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CampaignReportMetric {
    pub metric: Metric,
    pub unit: String,
    pub plan_unit: Option<String>,
    pub forecast_unit: Option<String>,
    pub plan: Option<Decimal>,
    pub forecast: Option<Decimal>,
    pub fact: Option<Decimal>,
    pub plan_difference: Option<Decimal>,
    pub plan_percent: Option<Decimal>,
    pub forecast_difference: Option<Decimal>,
    pub forecast_percent: Option<Decimal>,
    pub plan_reason: Option<EvalApprovedReason>,
    pub forecast_reason: Option<ForecastComparisonReason>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GoalIntervalSource {
    pub period: ReportFactPeriod,
    pub report_id: Uuid,
    pub source: String,
    pub checked_at: DateTime<Utc>,
    pub complete_through: NaiveDate,
    pub basis: FactBasis,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CampaignReportComparison {
    pub scope: ReportFactScope,
    pub campaign_name: String,
    pub period: ReportFactPeriod,
    pub report_id: Option<Uuid>,
    pub report_name: Option<String>,
    pub plan_id: Option<Uuid>,
    pub plan_at: Option<DateTime<Utc>>,
    pub forecast_id: Option<Uuid>,
    pub forecast_at: Option<DateTime<Utc>>,
    pub forecast_plan_id: Option<Uuid>,
    pub metrics: Vec<CampaignReportMetric>,
    pub goal: Option<ForecastGoalAssessment>,
    pub goal_binding: Option<SavedGoalBinding>,
    pub goal_sources: Vec<GoalIntervalSource>,
    pub changes: Vec<ForecastReportChange>,
}

pub(super) async fn load(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    disabled: &BTreeSet<String>,
    data: &EvaluationData,
) -> ApiResult<Vec<CampaignReportComparison>> {
    let scope_key = forecasting::scope_key(product);
    let (saved, bindings, change_links) = tokio::try_join!(
        forecast_learning::campaign_locks(&state.pool, user.id, project, product),
        guru_db::forecast_periods::goal_bindings(&state.pool, user.id, project, &scope_key),
        guru_db::forecast_periods::report_changes(&state.pool, user.id, project),
    )?;
    let bindings: Vec<_> = bindings
        .into_iter()
        .map(forecast_goal_binding::decode)
        .collect::<ApiResult<_>>()?;
    if data.imports.is_empty() && saved.is_empty() && data.campaigns.is_empty() {
        return Ok(Vec::new());
    }
    let mut saved: Vec<_> = saved
        .into_iter()
        .map(forecast_campaign_lock::decode)
        .collect::<ApiResult<_>>()?;
    saved.retain(|row| {
        guru_domain::passport_metrics::control_day(row.locked_at) < row.snapshot.period.start
    });
    let samples = report_page_facts::samples(
        state,
        user,
        project,
        product,
        data,
        disabled,
        SampleWindow::PaidProgress,
    )
    .await?;
    let today = forecasting::today();
    let mut output = Vec::new();
    for tool in [Tool::YandexSearch, Tool::YandexRsya] {
        if !evaluation_tools::visible(tool, disabled) {
            continue;
        }
        let query = EvalApprovedQuery {
            placement: tool,
            product_id: product,
            company_only: Some(product.is_none()),
            version_id: None,
            report_id: None,
        };
        let compared =
            evaluation_approved::comparison_rows(state, project, &query, data, Some(&saved))
                .await?;
        for row in compared {
            let report = compare(row, tool, &samples, &saved, &bindings, today);
            if report.plan_id.is_some()
                || report.forecast_id.is_some()
                || report.metrics.iter().any(|metric| metric.fact.is_some())
            {
                output.push(report);
            }
        }
        // A saved record still has a source if its campaign or landing link is
        // later removed. Keep that historical forecast visible in its own scope.
        for saved in saved.iter().filter(|row| row.snapshot.scope.tool == tool) {
            let snapshot = &saved.snapshot;
            if output.iter().any(|row| {
                row.period == snapshot.period
                    && same_scope(&row.scope, &snapshot.scope)
                    && row.forecast_id == Some(saved.id)
            }) {
                continue;
            }
            output.push(from_snapshot(saved, &bindings, today));
        }
    }
    for row in &mut output {
        if let Some(lock) = saved.iter().find(|saved| Some(saved.id) == row.forecast_id) {
            row.changes = report_forecast_changes::choices(lock, &data.iterations, &change_links);
        }
    }
    output.sort_by_key(|row| {
        std::cmp::Reverse((row.period.start, row.period.end, row.scope.page_key.clone()))
    });
    Ok(output)
}

fn same_scope(a: &ReportFactScope, b: &ReportFactScope) -> bool {
    a.product_id == b.product_id
        && a.tool == b.tool
        && a.source_id == b.source_id
        && a.page_key == b.page_key
        && a.page_url == b.page_url
        && a.account == b.account
        && a.campaign_id == b.campaign_id
}

fn metric_for(metric: PlanMetric) -> Option<Metric> {
    match metric {
        PlanMetric::Impressions => Some(Metric::AdImpressions),
        PlanMetric::Clicks => Some(Metric::PaidClicks),
        PlanMetric::Spend => Some(Metric::AdSpend),
        PlanMetric::Conversions => Some(Metric::DirectConversions),
        _ => None,
    }
}

fn matched_forecast<'a>(
    scope: &ReportFactScope,
    period: ReportFactPeriod,
    plan_id: Option<Uuid>,
    saved: &'a [CampaignForecastLock],
) -> Result<&'a CampaignForecastLock, ForecastComparisonReason> {
    let mut matches = saved.iter().filter(|row| {
        let snapshot = &row.snapshot;
        snapshot.period == period
            && plan_id.is_none_or(|id| id == snapshot.plan_id)
            && same_scope(scope, &snapshot.scope)
            && guru_domain::passport_metrics::control_day(row.locked_at) < period.start
    });
    let row = matches.next().ok_or(ForecastComparisonReason::NoForecast)?;
    if matches.next().is_some() {
        return Err(ForecastComparisonReason::SeveralForecasts);
    }
    Ok(row)
}

fn sample_for<'a>(
    samples: &'a [FactSample],
    scope: &ReportFactScope,
    period: ReportFactPeriod,
    source: ReportFactSource,
    report_id: Uuid,
) -> Option<&'a FactSample> {
    samples
        .iter()
        .filter(|s| {
            s.report_id == Some(report_id)
                && s.period == period
                && s.scope.source == source
                && s.complete_through >= period.end
                && same_scope(scope, &s.scope)
        })
        .max_by_key(|s| s.checked_at)
}

struct Evidence<'a> {
    paid: Option<&'a FactSample>,
    business: Option<&'a FactSample>,
}

impl Evidence<'_> {
    fn actual(&self, metric: Metric) -> Option<Decimal> {
        match metric {
            Metric::PaidOrders | Metric::QualifiedLeads => self.business,
            _ => self.paid,
        }?
        .metrics
        .get(&metric)
        .copied()
    }
}

fn compare(
    row: EvalApprovedComparison,
    tool: Tool,
    samples: &[FactSample],
    saved: &[CampaignForecastLock],
    bindings: &[SavedGoalBinding],
    today: NaiveDate,
) -> CampaignReportComparison {
    let period = ReportFactPeriod {
        start: row.period_start,
        end: row.period_end,
    };
    let page_key = row.product_id.map_or_else(
        || row.page_key.clone().unwrap_or_default(),
        |id| format!("product:{id}"),
    );
    let mut scope = ReportFactScope {
        product_id: row.product_id,
        page_name: row.landing_url.clone(),
        page_key,
        page_url: row.landing_url,
        tool,
        source: ReportFactSource::Direct,
        source_id: row.campaign_id.to_string(),
        account: Some(row.account_id),
        campaign_id: Some(row.external_id),
    };
    let evidence = Evidence {
        paid: row
            .report_id
            .and_then(|id| sample_for(samples, &scope, period, ReportFactSource::Direct, id)),
        business: row
            .report_id
            .and_then(|id| sample_for(samples, &scope, period, ReportFactSource::Business, id)),
    };
    let goal_binding = matching_binding(bindings, &scope, period, row.linked_version_id).cloned();
    let forecast =
        matched_forecast(&scope, period, row.linked_version_id, saved).and_then(|lock| {
            if goal_binding
                .as_ref()
                .is_some_and(|binding| !same_goal(binding, lock))
            {
                Err(ForecastComparisonReason::GoalMismatch)
            } else {
                Ok(lock)
            }
        });
    if let Some(sample) = evidence.paid {
        scope.page_name.clone_from(&sample.scope.page_name);
    } else if let Ok(saved) = forecast {
        scope.page_name.clone_from(&saved.snapshot.scope.page_name);
    }
    let basis = evidence.paid.and_then(|s| s.basis.as_ref());
    let currency = basis.map_or(row.currency.as_str(), |basis| basis.currency.as_str());
    let (goal, goal_sources) = historical_goal(
        goal_binding.as_ref(),
        forecast.ok(),
        &scope,
        period,
        today,
        samples,
        basis,
    );
    let metrics = row
        .metrics
        .iter()
        .filter_map(|m| {
            Some(metric_row(
                metric_for(m.metric)?,
                Some(m),
                &evidence,
                forecast,
                currency,
                row.plan_currency.as_deref(),
            ))
        })
        .chain(
            [Metric::QualifiedLeads, Metric::PaidOrders]
                .into_iter()
                .filter_map(|metric| {
                    let row = metric_row(metric, None, &evidence, forecast, currency, None);
                    (row.fact.is_some() || row.forecast.is_some()).then_some(row)
                }),
        )
        .collect();
    CampaignReportComparison {
        scope,
        campaign_name: row.campaign_name,
        period,
        report_id: row.report_id,
        report_name: row.source,
        plan_id: row.linked_version_id,
        plan_at: row
            .linked_version_id
            .and_then(|id| row.versions.iter().find(|row| row.id == id))
            .map(|row| row.approved_at),
        forecast_id: forecast.ok().map(|saved| saved.id),
        forecast_at: forecast.ok().map(|saved| saved.locked_at),
        forecast_plan_id: forecast.ok().map(|saved| saved.snapshot.plan_id),
        metrics,
        goal,
        goal_binding,
        goal_sources,
        changes: Vec::new(),
    }
}

fn metric_row(
    metric: Metric,
    plan: Option<&EvalApprovedMetric>,
    evidence: &Evidence<'_>,
    forecast: Result<&CampaignForecastLock, ForecastComparisonReason>,
    currency: &str,
    plan_currency: Option<&str>,
) -> CampaignReportMetric {
    use ForecastComparisonReason as Reason;

    let verified = evidence.actual(metric);
    let fact = plan.and_then(|row| row.fact).or(verified);
    let expected = forecast
        .ok()
        .and_then(|row| row.snapshot.values.iter().find(|row| row.metric == metric));
    let forecast_value = expected.map(|row| row.value);
    let forecast_reason = match forecast {
        Err(reason) => Some(reason),
        Ok(_) if expected.is_none() => Some(Reason::NoMetric),
        Ok(_) if verified.is_none() => Some(Reason::NoFact),
        Ok(saved)
            if evidence.paid.and_then(|row| row.basis.as_ref()) != Some(&saved.snapshot.basis) =>
        {
            Some(Reason::BasisMismatch)
        }
        Ok(_) => None,
    };
    let delta = if forecast_reason.is_none() {
        deviation(forecast_value, verified)
    } else {
        Default::default()
    };
    let percent = |value: Option<Decimal>| {
        value
            .and_then(|value| value.checked_mul(Decimal::from(100)))
            .map(|value| value.normalize())
    };
    CampaignReportMetric {
        metric,
        unit: metric.unit(currency),
        plan_unit: plan_currency.map(|currency| metric.unit(currency)),
        forecast_unit: expected.map(|row| row.unit.clone()),
        plan: plan.and_then(|row| row.plan),
        forecast: forecast_value,
        fact,
        plan_difference: plan.and_then(|row| row.absolute),
        plan_percent: percent(plan.and_then(|row| row.relative)),
        forecast_difference: delta.absolute,
        forecast_percent: percent(delta.relative),
        plan_reason: plan.and_then(|row| row.reason),
        forecast_reason,
    }
}

fn same_goal(binding: &SavedGoalBinding, lock: &CampaignForecastLock) -> bool {
    let bound = &binding.snapshot.goal;
    lock.snapshot.goal.as_ref().is_some_and(|saved| {
        saved.company_goal_id == bound.company_goal_id
            && saved.version == bound.version
            && saved.metric == bound.metric
            && saved.target == bound.target
            && saved.deadline == bound.deadline
            && (bound.company_goal_id.is_some() || saved.schedule == bound.schedule)
    })
}

fn matching_binding<'a>(
    bindings: &'a [SavedGoalBinding],
    scope: &ReportFactScope,
    period: ReportFactPeriod,
    plan: Option<Uuid>,
) -> Option<&'a SavedGoalBinding> {
    let plan = plan?;
    bindings.iter().find(|row| {
        row.plan_id == plan
            && row.snapshot.period == period
            && same_scope(&row.snapshot.scope, scope)
    })
}

/// Errors from completed, non-overlapping forecasts fixed before their own start.
#[derive(Debug, Serialize, ToSchema)]
pub struct HistoricalForecastError {
    pub forecast_id: Uuid,
    pub period: ReportFactPeriod,
    pub predicted: Decimal,
    pub actual: Decimal,
    pub error: Decimal,
}

pub(super) fn historical_errors(
    saved: &[CampaignForecastLock],
    scope: &ReportFactScope,
    schedule: &ForecastGoalSchedule,
    basis: &FactBasis,
    today: NaiveDate,
    samples: &[FactSample],
) -> Vec<HistoricalForecastError> {
    let metric = match schedule.metric {
        product_goal::Metric::Leads => Metric::QualifiedLeads,
        product_goal::Metric::Sales => Metric::PaidOrders,
        _ => return Vec::new(),
    };
    let mut matched: Vec<_> = saved
        .iter()
        .filter(|row| {
            let snapshot = &row.snapshot;
            snapshot.period.end < schedule.period.start
                && snapshot.period.end < today
                && snapshot.period.end - snapshot.period.start
                    == schedule.period.end - schedule.period.start
                && same_scope(&snapshot.scope, scope)
                && snapshot.basis == *basis
                && guru_domain::passport_metrics::control_day(row.locked_at) < snapshot.period.start
                && snapshot
                    .goal
                    .as_ref()
                    .and_then(|goal| goal.schedule.as_ref())
                    .is_some_and(|past| past.metric == schedule.metric)
        })
        .collect();
    matched.sort_by_key(|row| (row.snapshot.period.start, row.snapshot.period.end));
    let mut results = Vec::new();
    for row in &matched {
        let snapshot = &row.snapshot;
        // Ambiguous or overlapping records are not independent comparable cases.
        if matched.iter().any(|other| {
            other.id != row.id
                && other.snapshot.period.start <= snapshot.period.end
                && snapshot.period.start <= other.snapshot.period.end
        }) {
            continue;
        }
        let Some(past) = snapshot
            .goal
            .as_ref()
            .and_then(|goal| goal.schedule.as_ref())
        else {
            continue;
        };
        let Some(predicted) = snapshot
            .values
            .iter()
            .find(|value| value.metric == metric)
            .map(|value| value.value)
        else {
            continue;
        };
        let (assessment, _) = goal_assessment(past, scope, today, samples, Some(basis));
        if let Some(actual) = assessment.and_then(|assessment| assessment.total_actual)
            && let Some(error) = actual.checked_sub(predicted)
        {
            results.push(HistoricalForecastError {
                forecast_id: row.id,
                period: snapshot.period,
                predicted,
                actual,
                error,
            });
        }
    }
    results
}

fn historical_goal(
    binding: Option<&SavedGoalBinding>,
    forecast: Option<&CampaignForecastLock>,
    scope: &ReportFactScope,
    period: ReportFactPeriod,
    today: NaiveDate,
    samples: &[FactSample],
    basis: Option<&FactBasis>,
) -> (Option<ForecastGoalAssessment>, Vec<GoalIntervalSource>) {
    let schedule = match binding {
        Some(binding) => binding.snapshot.goal.schedule.as_ref(),
        None => forecast
            .and_then(|row| row.snapshot.goal.as_ref())
            .and_then(|goal| goal.schedule.as_ref()),
    }
    .filter(|schedule| schedule.period == period);
    let Some(schedule) = schedule else {
        return (None, Vec::new());
    };
    goal_assessment(
        schedule,
        scope,
        today,
        samples,
        forecast.map(|row| &row.snapshot.basis).or(basis),
    )
}

fn goal_assessment(
    schedule: &ForecastGoalSchedule,
    scope: &ReportFactScope,
    today: NaiveDate,
    samples: &[FactSample],
    basis: Option<&FactBasis>,
) -> (Option<ForecastGoalAssessment>, Vec<GoalIntervalSource>) {
    let metric = match schedule.metric {
        product_goal::Metric::Leads => Metric::QualifiedLeads,
        product_goal::Metric::Sales => Metric::PaidOrders,
        _ => return (None, Vec::new()),
    };
    let valid_paid = |row: &&FactSample| {
        row.scope.source == ReportFactSource::Direct
            && row.period.start >= schedule.period.start
            && row.period.end <= schedule.period.end
            && row.period.end < today
            && row.complete_through >= row.period.end
            && same_scope(scope, &row.scope)
    };
    let paid: Vec<_> = samples.iter().filter(valid_paid).collect();
    let basis = basis.or_else(|| {
        let mut bases = paid.iter().filter_map(|row| row.basis.as_ref());
        let first = bases.next()?;
        bases.all(|basis| basis == first).then_some(first)
    });
    let evidence = |period| {
        let source = paid
            .iter()
            .filter(|row| {
                row.period == period && row.basis.is_some() && row.basis.as_ref() == basis
            })
            .max_by_key(|row| (row.checked_at, row.report_id))?;
        let business = sample_for(
            samples,
            scope,
            period,
            ReportFactSource::Business,
            source.report_id?,
        )?;
        let actual = business.metrics.get(&metric).copied()?;
        let source = GoalIntervalSource {
            period,
            report_id: source.report_id?,
            source: business.source_detail.clone(),
            checked_at: business.checked_at,
            complete_through: business.complete_through,
            basis: source.basis.clone()?,
        };
        Some((actual, source))
    };
    let result = assess(schedule.clone(), today, |period| {
        evidence(period).map(|(value, _)| value)
    });
    let sources = result
        .intervals
        .iter()
        .filter_map(|row| {
            let period = guru_domain::forecasting_pace::complete_period(row.period, today)?;
            evidence(period).map(|(_, source)| source)
        })
        .collect();
    (Some(result), sources)
}

fn from_snapshot(
    saved: &CampaignForecastLock,
    bindings: &[SavedGoalBinding],
    today: NaiveDate,
) -> CampaignReportComparison {
    let snapshot = &saved.snapshot;
    let evidence = Evidence {
        paid: None,
        business: None,
    };
    let goal_binding = matching_binding(
        bindings,
        &snapshot.scope,
        snapshot.period,
        Some(snapshot.plan_id),
    )
    .filter(|binding| same_goal(binding, saved))
    .cloned();
    let (goal, goal_sources) = historical_goal(
        goal_binding.as_ref(),
        Some(saved),
        &snapshot.scope,
        snapshot.period,
        today,
        &[],
        Some(&snapshot.basis),
    );
    CampaignReportComparison {
        scope: snapshot.scope.clone(),
        campaign_name: snapshot.campaign_name.clone(),
        period: snapshot.period,
        report_id: None,
        report_name: None,
        plan_id: None,
        plan_at: None,
        forecast_id: Some(saved.id),
        forecast_at: Some(saved.locked_at),
        forecast_plan_id: Some(snapshot.plan_id),
        metrics: snapshot
            .values
            .iter()
            .map(|value| {
                metric_row(
                    value.metric,
                    None,
                    &evidence,
                    Ok(saved),
                    &snapshot.basis.currency,
                    None,
                )
            })
            .collect(),
        goal,
        goal_binding,
        goal_sources,
        changes: Vec::new(),
    }
}

fn plan_reason(reason: EvalApprovedReason) -> &'static str {
    use EvalApprovedReason as R;
    match reason {
        R::NoLink => "Нет подтверждённой связи с планом",
        R::NoEligiblePlan => "Нет плана, утверждённого до начала периода",
        R::NoFact => "Нет полного факта",
        R::PlanComparisonMissing => "Не указаны условия сравнения расхода",
        R::Coverage => "Охват отличается",
        R::TimeZone => "Часовой пояс отличается",
        R::Currency => "Валюта отличается",
        R::Vat => "Основа НДС отличается",
        R::Attribution => "Атрибуция отличается",
        R::ConversionDefinition => "Определение конверсии отличается",
        R::Goal => "Цель отчёта не подтверждена",
        R::MissingMetric => "Показатель отсутствует",
    }
}

fn display(value: Option<Decimal>) -> String {
    value.map_or_else(|| "—".to_owned(), |value| value.normalize().to_string())
}

fn display_difference(value: Option<Decimal>, percent: Option<Decimal>) -> String {
    let Some(value) = value else {
        return "—".to_owned();
    };
    percent.map_or_else(
        || format!("{:+}", value.normalize()),
        |percent| {
            format!(
                "{:+} ({:+}%)",
                value.normalize(),
                percent.round_dp(2).normalize()
            )
        },
    )
}

fn value_with_unit(value: Option<Decimal>, unit: Option<&str>, metric: Metric) -> String {
    match (value, unit, metric) {
        (Some(value), Some(unit), Metric::AdSpend) if !unit.is_empty() => {
            format!("{} {unit}", value.normalize())
        }
        _ => display(value),
    }
}

pub(super) fn append_export(rows: &mut Vec<Vec<String>>, reports: &[CampaignReportComparison]) {
    const SECTION: &str = "План, прогноз и факт";
    for report in reports {
        let period = report.period;
        let placement = if report.scope.tool == Tool::YandexSearch {
            "Поиск"
        } else {
            "РСЯ"
        };
        let scope = format!(
            "{} · {} · {} · {} — {}",
            report.scope.page_url, report.campaign_name, placement, period.start, period.end
        );
        let source = report.report_name.as_deref().unwrap_or("Нет отчёта");
        let origin = format!(
            "План {} · Прогноз {} · Исходный план прогноза {} · Отчёт {}",
            uuid_label(report.plan_id),
            uuid_label(report.forecast_id),
            uuid_label(report.forecast_plan_id),
            uuid_label(report.report_id)
        );
        let times = format!(
            "План: {} · Фиксация: {}",
            report.plan_at.map_or("—".to_owned(), |at| at.to_rfc3339()),
            report
                .forecast_at
                .map_or("—".to_owned(), |at| at.to_rfc3339())
        );
        for metric in &report.metrics {
            let from_plan = metric.plan_reason.map_or_else(
                || display_difference(metric.plan_difference, metric.plan_percent),
                |reason| plan_reason(reason).to_owned(),
            );
            let from_forecast = metric.forecast_reason.map_or_else(
                || display_difference(metric.forecast_difference, metric.forecast_percent),
                |reason| reason.label().to_owned(),
            );
            rows.push(vec![
                SECTION.to_owned(),
                metric.metric.label().to_owned(),
                format!(
                    "План {} · Прогноз {}",
                    value_with_unit(metric.plan, metric.plan_unit.as_deref(), metric.metric),
                    value_with_unit(
                        metric.forecast,
                        metric.forecast_unit.as_deref(),
                        metric.metric
                    ),
                ),
                format!("От плана: {from_plan} · От прогноза: {from_forecast}"),
                value_with_unit(metric.fact, Some(&metric.unit), metric.metric),
                scope.clone(),
                format!("{source} · {times}"),
                origin.clone(),
            ]);
        }
        if let Some(binding) = &report.goal_binding {
            let goal = &binding.snapshot.goal;
            rows.push(vec![
                SECTION.to_owned(),
                format!("Версия цели {}", goal.version),
                display(goal.target),
                "Цель привязана к плану".to_owned(),
                "—".to_owned(),
                scope.clone(),
                format!(
                    "{} · {} · Бюджет {} · Допустимая стоимость результата {} · План продаж {}",
                    binding.selected_at.to_rfc3339(),
                    binding.snapshot.description.as_deref().unwrap_or("—"),
                    display(binding.snapshot.budget),
                    display(binding.snapshot.allowed_cost),
                    display(binding.snapshot.planned_sales)
                ),
                format!(
                    "{origin} · Цель {} · Кампания {}",
                    uuid_label(goal.company_goal_id),
                    binding.campaign_id
                ),
            ]);
        }
        for change in report.changes.iter().filter(|change| change.linked) {
            rows.push(vec![
                SECTION.to_owned(),
                match change.metric.as_str() {
                    "leads" => "Лиды",
                    "spend" => "Расход",
                    "cpa" => "CPA",
                    "cpl" => "CPL",
                    "ctr" => "CTR",
                    "cr" => "CR",
                    other => other,
                }
                .to_owned(),
                change.after.clone(),
                match change.status.as_str() {
                    "planned" => "Запланировано",
                    "applied" => "Внесено",
                    "checking" => "Проверяется",
                    "worked" => "Сработало",
                    "not_worked" => "Не сработало",
                    "rollback" => "Откатить",
                    "fixed" => "Зафиксировано",
                    other => other,
                }
                .to_owned(),
                change.outcome.clone(),
                scope.clone(),
                format!(
                    "Изменение {} · Проверка {}",
                    change.change_date,
                    change
                        .check_date
                        .map_or("—".into(), |date| date.to_string())
                ),
                format!("{origin} · Изменение {}", change.id),
            ]);
        }
        if let Some(goal) = &report.goal {
            append_goal(rows, goal, &scope, &origin, &report.goal_sources);
        } else {
            rows.push(vec![
                SECTION.to_owned(),
                "Цель".to_owned(),
                "—".to_owned(),
                "Нет подтверждённой оценки цели".to_owned(),
                "—".to_owned(),
                scope.clone(),
                "—".to_owned(),
                origin.clone(),
            ]);
        }
    }
}

fn uuid_label(id: Option<Uuid>) -> String {
    id.map_or_else(|| "—".to_owned(), |id| id.to_string())
}

fn append_goal(
    rows: &mut Vec<Vec<String>>,
    goal: &ForecastGoalAssessment,
    scope: &str,
    origin: &str,
    sources: &[GoalIntervalSource],
) {
    use guru_domain::forecasting_pace::{
        ForecastGoalResult as Result, ForecastIntervalStatus as Status,
    };

    let result = |value| match value {
        Result::Achieved => "Выполнено",
        Result::Missed => "Не выполнено",
        Result::Pending => "Оценка не завершена",
    };
    let metric = match goal.schedule.metric {
        product_goal::Metric::Leads => Metric::QualifiedLeads,
        _ => Metric::PaidOrders,
    };
    let version = format!("Версия цели {}", goal.schedule.version);
    rows.push(vec![
        "Условия цели".to_owned(),
        metric.label().to_owned(),
        display(Some(goal.schedule.total)),
        format!(
            "Период: {} · Интервалы: {}",
            result(goal.total_result),
            result(goal.interval_result)
        ),
        display(goal.total_actual),
        scope.to_owned(),
        version.clone(),
        origin.to_owned(),
    ]);
    for row in &goal.intervals {
        let state = match row.status {
            Status::Scheduled => "Не начался",
            Status::AwaitingEvidence => "Нет полного факта",
            Status::InProgress => "В процессе",
            Status::Achieved => "Выполнено",
            Status::Missed => "Не выполнено",
        };
        let through = row
            .complete_through
            .map_or_else(|| "—".to_owned(), |date| date.to_string());
        rows.push(vec![
            "Интервал цели".to_owned(),
            format!("{} — {}", row.period.start, row.period.end),
            display(Some(row.minimum)),
            format!(
                "{state} · Отклонение {}",
                display_difference(row.difference, None)
            ),
            display(row.actual),
            scope.to_owned(),
            sources
                .iter()
                .find(|source| {
                    source.period.start == row.period.start
                        && Some(source.period.end) == row.complete_through
                })
                .map_or_else(
                    || format!("{version} · Данные по {through}"),
                    |source| {
                        format!(
                            "{version} · {} · {} · {} · {} · Данные по {through}",
                            source.source,
                            source.report_id,
                            source.basis.coverage,
                            source.checked_at.to_rfc3339()
                        )
                    },
                ),
            origin.to_owned(),
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guru_domain::forecasting_pace::ForecastGoalResult;
    use std::collections::BTreeMap;

    #[test]
    fn weekly_goal_retains_the_exact_source_for_each_interval() {
        let date = |day| NaiveDate::from_ymd_opt(2026, 11, day).unwrap();
        let period = ReportFactPeriod {
            start: date(1),
            end: date(14),
        };
        let schedule = ForecastGoalSchedule {
            version: 3,
            metric: product_goal::Metric::Leads,
            mode: product_goal::Mode::Weekly,
            period,
            minimum: Decimal::from(10),
            total: Decimal::from(20),
            interval_days: Some(7),
            intervals: 2,
            budget: None,
        };
        let scope = ReportFactScope {
            product_id: Some(Uuid::new_v4()),
            page_key: "product:koza".into(),
            page_name: "Коза".into(),
            page_url: "https://shop.test/koza".into(),
            source: ReportFactSource::Direct,
            tool: Tool::YandexSearch,
            source_id: Uuid::new_v4().to_string(),
            campaign_id: Some("101".into()),
            account: Some("test".into()),
        };
        let basis = FactBasis {
            time_zone: "Europe/Moscow".into(),
            currency: "RUB".into(),
            vat: "without".into(),
            coverage: "Search".into(),
            attribution: "last".into(),
            conversion: "lead".into(),
        };
        let at = Utc::now();
        let first = Uuid::new_v4();
        let second = Uuid::new_v4();
        let sample = |id, start, end, value, kind| FactSample {
            scope: ReportFactScope {
                source: kind,
                ..scope.clone()
            },
            report_id: Some(id),
            period: ReportFactPeriod {
                start: date(start),
                end: date(end),
            },
            complete_through: date(end),
            checked_at: at,
            source_detail: format!("report {id}"),
            currency: "RUB".into(),
            basis: Some(basis.clone()),
            metrics: BTreeMap::from([(Metric::QualifiedLeads, Decimal::from(value))]),
        };
        let samples = vec![
            sample(first, 1, 7, 5, ReportFactSource::Direct),
            sample(first, 1, 7, 5, ReportFactSource::Business),
            sample(second, 8, 14, 15, ReportFactSource::Direct),
            sample(second, 8, 14, 15, ReportFactSource::Business),
        ];
        let (goal, sources) = goal_assessment(&schedule, &scope, date(15), &samples, Some(&basis));
        let goal = goal.unwrap();
        assert_eq!(goal.total_actual, Some(Decimal::from(20)));
        assert_eq!(goal.total_result, ForecastGoalResult::Achieved);
        assert_eq!(goal.interval_result, ForecastGoalResult::Missed);
        assert_eq!(sources.len(), 2);
        assert_eq!(sources[0].report_id, first);
        assert_eq!(sources[1].report_id, second);
        assert_eq!(sources[0].period.end, date(7));
        assert_eq!(sources[1].period.end, date(14));

        use crate::routes::forecast_campaign_lock::{
            CampaignForecastMetric, CampaignForecastSnapshot, ForecastSnapshotGoal,
        };
        let lock = |locked_at, tool| CampaignForecastLock {
            id: Uuid::new_v4(),
            locked_at,
            snapshot: CampaignForecastSnapshot {
                plan_id: Uuid::new_v4(),
                plan_approved_at: locked_at,
                campaign_id: Uuid::new_v4(),
                campaign_name: "Коза".into(),
                scope: ReportFactScope {
                    tool,
                    ..scope.clone()
                },
                period,
                goal: Some(ForecastSnapshotGoal {
                    company_goal_id: None,
                    version: schedule.version,
                    metric: Some(crate::routes::goals::GoalMetric::Leads),
                    target: Some(schedule.total),
                    deadline: Some(period.end),
                    schedule: Some(schedule.clone()),
                }),
                basis: basis.clone(),
                baseline_report_id: Uuid::new_v4(),
                baseline_period: period,
                baseline_checked_at: locked_at,
                order_economics: None,
                budget: 100.into(),
                values: vec![CampaignForecastMetric {
                    metric: Metric::QualifiedLeads,
                    unit: "заявки".into(),
                    value: 18.into(),
                }],
            },
        };
        let early = DateTime::parse_from_rfc3339("2026-10-30T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let late = DateTime::parse_from_rfc3339("2026-11-02T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let current = ForecastGoalSchedule {
            period: ReportFactPeriod {
                start: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
                end: NaiveDate::from_ymd_opt(2026, 12, 14).unwrap(),
            },
            ..schedule.clone()
        };
        let records = vec![
            lock(early, Tool::YandexSearch),
            lock(late, Tool::YandexSearch),
            lock(early, Tool::YandexRsya),
        ];
        let errors = historical_errors(&records, &scope, &current, &basis, date(15), &samples);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].forecast_id, records[0].id);
        assert_eq!(errors[0].actual, Decimal::from(20));
        assert_eq!(errors[0].error, Decimal::from(2));
    }
}

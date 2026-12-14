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
use crate::error::{ApiError, ApiResult};
use crate::extract::CurrentUser;

use super::evaluation_approved::{
    self, EvalApprovedComparison, EvalApprovedMetric, EvalApprovedQuery, EvalApprovedReason,
};
use super::forecast_campaign_lock::{self, CampaignForecastLock};
use super::forecasting;
use super::report_page_facts::{self, SampleWindow};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ForecastComparisonReason {
    NoForecast,
    SeveralForecasts,
    NoMetric,
    NoFact,
    BasisMismatch,
}

impl ForecastComparisonReason {
    fn label(self) -> &'static str {
        match self {
            Self::NoForecast => "Нет прогноза, зафиксированного до начала периода",
            Self::SeveralForecasts => "Нет однозначной версии прогноза",
            Self::NoMetric => "Показатель отсутствует в прогнозе",
            Self::NoFact => "Нет полного факта по этому показателю",
            Self::BasisMismatch => "Условия отчёта и прогноза различаются",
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
}

pub(super) async fn load(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    disabled: &BTreeSet<String>,
    data: &EvaluationData,
) -> ApiResult<Vec<CampaignReportComparison>> {
    let (saved, current_goal) = tokio::try_join!(
        async {
            Ok::<_, ApiError>(
                forecast_learning::campaign_locks(&state.pool, user.id, project, product).await?,
            )
        },
        async {
            let Some(id) = product else {
                return Ok::<_, ApiError>(None);
            };
            let row = guru_db::product_goal::get(&state.pool, user.id, project, id).await?;
            Ok(row.and_then(|row| {
                let schedule = ForecastGoalSchedule::from_product(
                    &super::product_goal::domain_of(Some(&row)),
                    row.row.version,
                )?;
                (guru_domain::passport_metrics::control_day(row.row.updated_at)
                    < schedule.period.start)
                    .then_some(schedule)
            }))
        },
    )?;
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
            let report = compare(row, tool, &samples, &saved, current_goal.as_ref(), today);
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
            output.push(from_snapshot(saved, today));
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
    current_goal: Option<&ForecastGoalSchedule>,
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
    let forecast = matched_forecast(&scope, period, row.linked_version_id, saved);
    if let Some(sample) = evidence.paid {
        scope.page_name.clone_from(&sample.scope.page_name);
    } else if let Ok(saved) = forecast {
        scope.page_name.clone_from(&saved.snapshot.scope.page_name);
    }
    let basis = evidence.paid.and_then(|s| s.basis.as_ref());
    let currency = basis.map_or(row.currency.as_str(), |basis| basis.currency.as_str());
    let goal = match forecast {
        Ok(saved) => saved
            .snapshot
            .goal
            .as_ref()
            .and_then(|goal| goal.schedule.as_ref()),
        Err(_) if row.linked_version_id.is_some() => current_goal,
        Err(_) => None,
    }
    .filter(|schedule| schedule.period == period)
    .and_then(|schedule| {
        goal_assessment(
            schedule,
            &scope,
            today,
            samples,
            forecast.ok().map(|s| &s.snapshot.basis).or(basis),
        )
    });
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

fn goal_assessment(
    schedule: &ForecastGoalSchedule,
    scope: &ReportFactScope,
    today: NaiveDate,
    samples: &[FactSample],
    basis: Option<&FactBasis>,
) -> Option<ForecastGoalAssessment> {
    let metric = match schedule.metric {
        product_goal::Metric::Leads => Metric::QualifiedLeads,
        product_goal::Metric::Sales => Metric::PaidOrders,
        _ => return None,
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
    let result = assess(schedule.clone(), today, |period| {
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
        business.metrics.get(&metric).copied()
    });
    Some(result)
}

fn from_snapshot(saved: &CampaignForecastLock, today: NaiveDate) -> CampaignReportComparison {
    let snapshot = &saved.snapshot;
    let evidence = Evidence {
        paid: None,
        business: None,
    };
    let goal = snapshot
        .goal
        .as_ref()
        .and_then(|goal| goal.schedule.as_ref())
        .filter(|schedule| schedule.period == snapshot.period)
        .and_then(|schedule| {
            goal_assessment(schedule, &snapshot.scope, today, &[], Some(&snapshot.basis))
        });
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
        if let Some(goal) = &report.goal {
            append_goal(rows, goal, &scope, &origin);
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
            format!("{version} · Данные по {through}"),
            origin.to_owned(),
        ]);
    }
}

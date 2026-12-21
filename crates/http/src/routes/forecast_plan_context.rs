//! Saved goal and approved campaign period sources in Gate 5.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use guru_db::evaluation::EvaluationData;
use guru_db::product_paid_plan::{self as paid, Placement};
use guru_domain::evaluation_import::Metric as ImportMetric;
use guru_domain::evaluation_tools::{self, Tool};
use guru_domain::forecasting::{self, Settings};
use guru_domain::forecasting_adjusted::{Actual, Parameters, Window, project as project_values};
use guru_domain::forecasting_pace::{
    CurrentForecastEstimate, ForecastBudgetPace, ForecastGoalSchedule, ForecastIntervalProgress,
    budget_pace, complete_period, current_estimate, dated_timing, progress,
};
use guru_domain::passport_metrics::{Timing, date};
use guru_domain::product_goal;
use guru_domain::report_page_facts::{
    FactBasis, FactSample, ReportFactMetric as FactMetric, ReportFactPeriod, ReportFactSource,
};
use rust_decimal::{Decimal, prelude::ToPrimitive};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::extract::CurrentUser;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ForecastCampaignPlan {
    pub version: Uuid,
    pub approved_at: DateTime<Utc>,
    pub page_key: String,
    pub page_name: String,
    pub page_url: String,
    pub tool: Tool,
    pub period: ReportFactPeriod,
    pub budget: Option<Decimal>,
    pub currency: String,
    pub vat: String,
    pub campaign: Option<ForecastCampaignBinding>,
    pub order_economics: Option<super::unit_economics::OrderEconomicSource>,
    #[serde(skip)]
    time_zone: String,
    #[serde(skip)]
    coverage: String,
    #[serde(skip)]
    pub(super) attribution: String,
    #[serde(skip)]
    pub(super) conversion_definition: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ForecastCampaignBinding {
    pub id: Uuid,
    pub name: String,
    pub external_id: String,
    pub account: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ForecastPeriodSource {
    Manual,
    ProductGoal,
    ApprovedPlan,
    None,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ForecastProgressIssue {
    GoalPeriodMismatch,
    NoApprovedPlan,
    ConfirmCampaignScope,
    CampaignUnlinked,
    MissingFacts,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CurrentForecast {
    pub schedule: ForecastGoalSchedule,
    pub company_goal_id: Option<Uuid>,
    pub estimate: CurrentForecastEstimate,
    pub plan_version: Uuid,
    pub campaign: ForecastCampaignBinding,
    pub tool: Tool,
    pub page_key: String,
    pub page_url: String,
    pub report_ids: Vec<Uuid>,
    pub checked_at: Option<DateTime<Utc>>,
    pub budget_limit: Option<Decimal>,
    pub budget_projection: Option<Decimal>,
    pub missed_intervals: usize,
    pub basis: Option<FactBasis>,
    pub historical_errors: Vec<super::report_plan_forecast::HistoricalForecastError>,
    pub market: Option<guru_domain::market::MarketResult>,
    pub market_conflict: bool,
    pub economics: Option<super::evaluation_business::BusinessEconomics>,
    pub funnel_measurements: Vec<guru_domain::forecasting_action::FunnelMeasurement>,
    pub lifecycle_advice: Option<guru_domain::customer_lifecycle::LifecycleAdvice>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ForecastPlanContext {
    pub period_source: ForecastPeriodSource,
    pub goal_schedule: Option<ForecastGoalSchedule>,
    pub plans: Vec<ForecastCampaignPlan>,
    pub active_plan_version: Option<Uuid>,
    pub selection_unavailable: bool,
    pub plan_period_matches: bool,
    pub plan_budget: Option<Decimal>,
    /// The latest complete report for the exact campaign and period used another VAT basis.
    pub plan_budget_vat_mismatch: bool,
    pub progress: Vec<ForecastIntervalProgress>,
    pub progress_issue: Option<ForecastProgressIssue>,
    pub budget_pace: Option<ForecastBudgetPace>,
    pub spend_complete_through: Option<NaiveDate>,
    pub projected_result: Option<Decimal>,
    pub current: Option<CurrentForecast>,
}

pub(super) struct Prepared {
    pub(super) timing: Timing,
    pub(super) context: ForecastPlanContext,
    pub(super) budget: Option<Decimal>,
}

fn forecast_period(timing: &Timing) -> Option<ReportFactPeriod> {
    let after = timing.after.as_ref().filter(|_| timing.planned)?;
    Some(ReportFactPeriod {
        start: date(&after.start)?,
        end: date(&after.end)?,
    })
}

pub(super) fn confirmed_page(
    links: &[guru_db::evaluation_landings::Confirmation],
    key: &str,
    url: &str,
    product: Option<Uuid>,
    period: ReportFactPeriod,
) -> bool {
    links.iter().enumerate().any(|(index, link)| {
        link.page_key == key
            && link.page_url == url
            && link.product_id == product
            && link.effective_from.is_none_or(|date| date <= period.start)
            && !links.iter().enumerate().any(|(other, change)| {
                change.entity_kind == link.entity_kind
                    && change.entity_id == link.entity_id
                    && if change
                        .effective_from
                        .is_none_or(|date| date <= period.start)
                    {
                        other < index
                    } else {
                        change.effective_from.is_some_and(|date| date <= period.end)
                    }
            })
    })
}

pub(super) async fn plans(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    data: &EvaluationData,
    disabled: &BTreeSet<String>,
) -> ApiResult<Vec<ForecastCampaignPlan>> {
    let pages: BTreeMap<_, _> = super::evaluation_landings::pages(state, user, project)
        .await?
        .into_iter()
        .filter(|page| page.product_id == product)
        .map(|page| (page.key.clone(), page))
        .collect();
    if pages.is_empty() {
        return Ok(Vec::new());
    }
    let mut plans = Vec::new();
    for (placement, tool) in [
        (Placement::Search, Tool::YandexSearch),
        (Placement::Rsya, Tool::YandexRsya),
    ] {
        if !evaluation_tools::visible(tool, disabled) {
            continue;
        }
        let (versions, links) = tokio::try_join!(
            paid::comparison_versions(&state.pool, project, placement, product),
            guru_db::evaluation_plans::approved_links(&state.pool, project, placement.key())
        )?;
        let mut history = None;
        for version in versions
            .into_iter()
            .filter(|version| version.product_id == product)
        {
            let Some(version) = super::evaluation_approved::decode(version, tool) else {
                continue;
            };
            let key = version.product_id.map_or_else(
                || version.page_key.clone().unwrap_or_default(),
                |id| format!("product:{id}"),
            );
            let Some(page) = pages
                .get(&key)
                .filter(|page| page.url == version.landing && version.plan.tool == Some(tool))
            else {
                continue;
            };
            let period = ReportFactPeriod {
                start: version.plan.period_start,
                end: version.plan.period_end,
            };
            if period.start > period.end {
                continue;
            }
            let ids: BTreeSet<_> = links
                .iter()
                .filter(|link| link.approved_version_id == version.id)
                .map(|link| link.campaign_id)
                .collect();
            let campaign = if ids.len() == 1 {
                if history.is_none() {
                    history = Some(
                        guru_db::evaluation_landings::placement_history(
                            &state.pool,
                            project,
                            placement.key(),
                        )
                        .await?,
                    );
                }
                data.campaigns
                    .iter()
                    .find(|row| {
                        ids.contains(&row.id)
                            && row.family == "yandex_direct"
                            && history
                                .as_ref()
                                .and_then(|history| history.get(&row.id))
                                .is_some_and(|links| {
                                    confirmed_page(links, &page.key, &page.url, product, period)
                                })
                    })
                    .map(|row| ForecastCampaignBinding {
                        id: row.id,
                        name: row.name.clone(),
                        external_id: row.external_id.clone(),
                        account: row.account_id.clone(),
                    })
            } else {
                None
            };
            plans.push(ForecastCampaignPlan {
                version: version.id,
                approved_at: version.approved_at,
                page_key: page.key.clone(),
                page_name: page.name.clone(),
                page_url: page.url.clone(),
                tool,
                period,
                budget: version.plan.metrics.get(&ImportMetric::Spend).copied(),
                currency: version.plan.currency,
                vat: version.vat,
                campaign,
                order_economics: version.order_economics,
                time_zone: version.plan.time_zone,
                coverage: version.coverage,
                attribution: version.attribution,
                conversion_definition: version.plan.conversion_definition,
            });
        }
    }
    plans.sort_by_key(|plan| std::cmp::Reverse((plan.approved_at, plan.version)));
    Ok(plans)
}

pub(super) async fn prepare(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    data: &EvaluationData,
    disabled: &BTreeSet<String>,
    settings: &Settings,
) -> ApiResult<Prepared> {
    let today = super::forecasting::today();
    let mut goal_schedule = match product {
        Some(id) => guru_db::product_goal::get(&state.pool, user.id, project, id)
            .await?
            .and_then(|row| {
                ForecastGoalSchedule::from_product(
                    &super::product_goal::domain_of(Some(&row)),
                    row.row.version,
                )
            }),
        None => None,
    };
    let plans = plans(state, user, project, product, data, disabled).await?;
    let explicit = settings
        .plan_version_id
        .and_then(|id| plans.iter().find(|plan| plan.version == id));
    let selection_unavailable = settings.plan_version_id.is_some() && explicit.is_none();
    let manual = forecasting::timing(settings, today);
    let goal_dates = goal_schedule.as_ref().map(|goal| goal.period);
    let automatic = (plans.len() == 1 && settings.plan_version_id.is_none()).then(|| &plans[0]);
    let (timing, source) = if manual.planned {
        (manual, ForecastPeriodSource::Manual)
    } else if let Some(plan) = explicit {
        (
            dated_timing(plan.period, today),
            ForecastPeriodSource::ApprovedPlan,
        )
    } else if selection_unavailable {
        (manual, ForecastPeriodSource::None)
    } else if let Some(period) = goal_dates {
        (
            dated_timing(period, today),
            ForecastPeriodSource::ProductGoal,
        )
    } else if let Some(plan) = automatic {
        (
            dated_timing(plan.period, today),
            ForecastPeriodSource::ApprovedPlan,
        )
    } else {
        (manual, ForecastPeriodSource::None)
    };
    let period = forecast_period(&timing);
    let plan = explicit.or(automatic.filter(|_| source == ForecastPeriodSource::ApprovedPlan));
    let plan_period_matches = plan.is_some_and(|plan| Some(plan.period) == period);
    let mut company_goal_id = None;
    if product.is_none()
        && let Some(period) = period
    {
        goal_schedule = guru_db::goals::list(&state.pool, user.id, project)
            .await?
            .into_iter()
            .find(|row| row.is_primary && row.archived_at.is_none())
            .and_then(|row| {
                company_goal_id = Some(row.id);
                ForecastGoalSchedule::from_company(
                    &super::goals::fields_of(&row),
                    row.version,
                    period,
                )
            });
    }

    let plan_budget = plan
        .filter(|plan| plan_period_matches && plan.currency.eq_ignore_ascii_case("RUB"))
        .and_then(|plan| plan.budget);
    let budget = if selection_unavailable {
        None
    } else if plan_period_matches {
        plan_budget
    } else {
        goal_schedule
            .as_ref()
            .filter(|goal| Some(goal.period) == period)
            .and_then(|goal| goal.budget)
    };
    let mut context = ForecastPlanContext {
        period_source: source,
        goal_schedule,
        plans: Vec::new(),
        active_plan_version: plan.map(|plan| plan.version),
        selection_unavailable,
        plan_period_matches,
        plan_budget,
        plan_budget_vat_mismatch: false,
        progress: Vec::new(),
        progress_issue: None,
        budget_pace: None,
        spend_complete_through: None,
        projected_result: None,
        current: None,
    };
    context.plans = plans;
    let mut prepared = Prepared {
        timing,
        budget,
        context,
    };
    if prepared.has_progress_campaign() {
        let evidence = super::report_page_facts::samples_with_economics(
            state,
            user,
            project,
            product,
            data,
            disabled,
            super::report_page_facts::SampleWindow::CurrentForecast,
        )
        .await?;
        let samples = evidence.samples;
        prepared.measure(&samples, settings.plan_version_id.is_some(), today);
        if let Some(current) = prepared.context.current.as_mut()
            && let Some(period) = complete_period(current.schedule.period, today)
        {
            current.economics = select_economics(current, product, period, evidence.economics);
        }

        if let Some(current) = prepared.context.current.as_mut()
            && let Some(basis) = current.basis.as_ref()
            && let Some(sample) = samples.iter().find(|sample| {
                sample.scope.source == ReportFactSource::Direct
                    && sample.scope.source_id == current.campaign.id.to_string()
                    && sample.scope.page_key == current.page_key
                    && sample.scope.page_url == current.page_url
                    && sample.scope.tool == current.tool
                    && sample.scope.account.as_ref() == Some(&current.campaign.account)
                    && sample.scope.campaign_id.as_ref() == Some(&current.campaign.external_id)
            })
        {
            let saved =
                guru_db::forecast_learning::campaign_locks(&state.pool, user.id, project, product)
                    .await?
                    .into_iter()
                    .map(super::forecast_campaign_lock::decode)
                    .collect::<ApiResult<Vec<_>>>()?;
            current.historical_errors = super::report_plan_forecast::historical_errors(
                &saved,
                &sample.scope,
                &current.schedule,
                basis,
                today,
                &samples,
            );
        }
    } else {
        prepared.measure(&[], settings.plan_version_id.is_some(), today);
    }
    if let Some(current) = prepared.context.current.as_mut() {
        current.company_goal_id = company_goal_id;
        if current.schedule.metric == product_goal::Metric::Sales
            && let Some(assessment) =
                super::market::assessment(state, user, project, product).await?
        {
            apply_market(current, &assessment);
        }
        apply_economic_bottleneck(current);
        current.lifecycle_advice =
            super::customer_lifecycle::advice(state, user, project, product, current.tool, today)
                .await?;
    }
    Ok(prepared)
}

fn select_economics(
    current: &CurrentForecast,
    product: Option<Uuid>,
    period: ReportFactPeriod,
    economics: Vec<super::report_page_facts::ScopedBusinessEconomics>,
) -> Option<super::evaluation_business::BusinessEconomics> {
    economics
        .into_iter()
        .filter(|row| {
            let sample = &row.sample;
            sample.scope.product_id == product
                && sample.period == period
                && sample.scope.tool == current.tool
                && sample.scope.page_key == current.page_key
                && sample.scope.page_url == current.page_url
                && sample.scope.source_id == current.campaign.id.to_string()
                && sample.scope.account.as_ref() == Some(&current.campaign.account)
                && sample.scope.campaign_id.as_ref() == Some(&current.campaign.external_id)
                && sample
                    .report_id
                    .is_some_and(|id| current.report_ids.contains(&id))
                && row
                    .economics
                    .approved_plan
                    .is_none_or(|plan| plan == current.plan_version)
        })
        .max_by_key(|row| row.sample.checked_at)
        .map(|row| row.economics)
}

fn apply_economic_bottleneck(current: &mut CurrentForecast) {
    use guru_domain::forecasting_pace::ForecastBottleneck;
    if current.estimate.actual.is_some()
        && current
            .economics
            .as_ref()
            .is_some_and(|economics| economics.over_limit)
        && current.estimate.bottleneck != ForecastBottleneck::MissedInterval
    {
        current.estimate.bottleneck = ForecastBottleneck::Economics;
    }
}

fn apply_market(current: &mut CurrentForecast, assessment: &guru_domain::market::MarketAssessment) {
    use guru_domain::{
        forecasting_pace::ForecastBottleneck,
        market::{self, MarketUnit},
    };
    current.market = None;
    current.market_conflict = false;
    let period = current.schedule.period;
    let limit = |expected| {
        market::limit(
            assessment,
            period.start,
            period.end,
            MarketUnit::Orders,
            expected,
        )
    };
    let mut result = limit(current.estimate.projected);
    if let Some(expected) = result.expected {
        if current
            .estimate
            .actual
            .is_some_and(|actual| actual > expected)
        {
            // A market/capacity estimate cannot invalidate a confirmed business fact.
            current.market_conflict = true;
            current.market = None;
            return;
        }
        let prior = current.estimate.projected;
        current.estimate.projected = Some(expected);
        current.estimate.gap = current.estimate.target.checked_sub(expected);
        let cap_range = |value| {
            let capped = limit(value).expected?;
            Some(
                current
                    .estimate
                    .actual
                    .map_or(capped, |actual| actual.max(capped)),
            )
        };
        current.estimate.range_low = cap_range(current.estimate.range_low);
        current.estimate.range_high = cap_range(current.estimate.range_high);
        if prior.is_some_and(|prior| expected < prior)
            && expected < current.estimate.target
            && current.estimate.bottleneck != ForecastBottleneck::MissedInterval
        {
            current.estimate.bottleneck = ForecastBottleneck::Market;
        }
    }
    // A cap without a comparable complete scope does not produce a market share.
    if assessment.forecast_matches_market
        && (assessment.start, assessment.end, assessment.unit)
            == (period.start, period.end, MarketUnit::Orders)
        && assessment.valid()
    {
        result.expected = current.estimate.projected;
        current.market = Some(result);
    }
}

impl Prepared {
    pub(super) fn goal(
        &self,
        fields: Option<&guru_domain::goal::GoalFields>,
        today: NaiveDate,
    ) -> forecasting::GoalView {
        let mut goal = forecasting::goal(fields, &self.timing, today);
        if self
            .context
            .goal_schedule
            .as_ref()
            .is_some_and(|schedule| forecast_period(&self.timing) != Some(schedule.period))
        {
            goal.current = false;
            goal.target_readout = None;
        }
        goal
    }

    fn has_progress_campaign(&self) -> bool {
        self.context.plan_period_matches
            && self
                .active_plan()
                .is_some_and(|plan| plan.campaign.is_some())
    }

    pub(super) fn active_plan(&self) -> Option<&ForecastCampaignPlan> {
        self.context
            .active_plan_version
            .and_then(|id| self.context.plans.iter().find(|p| p.version == id))
    }

    pub(super) fn baseline_plan(&self) -> Option<&ForecastCampaignPlan> {
        if self.context.selection_unavailable {
            return None;
        }
        let period = forecast_period(&self.timing)?;
        if let Some(plan) = self.active_plan() {
            return (plan.period == period && plan.campaign.is_some()).then_some(plan);
        }
        let mut plans = self
            .context
            .plans
            .iter()
            .filter(|plan| plan.period == period);
        let first = plans.next()?;
        (plans.next().is_none() && first.campaign.is_some()).then_some(first)
    }

    fn measure(&mut self, samples: &[FactSample], explicit: bool, today: NaiveDate) {
        let plan = self.active_plan().cloned();
        let scoped: Vec<_> = samples
            .iter()
            .filter(|sample| plan.as_ref().is_some_and(|plan| belongs_to(plan, sample)))
            .collect();
        let budget = self.context.plan_budget;
        if budget.is_some()
            && self.context.plan_period_matches
            && plan
                .as_ref()
                .is_some_and(|plan| plan_budget_vat_mismatch(plan, &scoped))
        {
            self.context.plan_budget_vat_mismatch = true;
            self.budget = None;
        }
        add_progress(
            &mut self.context,
            explicit,
            forecast_period(&self.timing),
            plan.as_ref(),
            budget,
            &scoped,
            today,
        );
    }
}

fn plan_budget_vat_mismatch(plan: &ForecastCampaignPlan, paid: &[&FactSample]) -> bool {
    paid.iter()
        .filter(|sample| {
            sample.scope.source == ReportFactSource::Direct
                && sample.period == plan.period
                && sample.complete_through >= plan.period.end
        })
        .max_by_key(|sample| sample.checked_at)
        .and_then(|sample| sample.basis.as_ref())
        .is_some_and(|basis| {
            !plan.vat.trim().is_empty()
                && !basis.vat.trim().is_empty()
                && !plan.vat.trim().eq_ignore_ascii_case(basis.vat.trim())
        })
}

pub(super) fn belongs_to(plan: &ForecastCampaignPlan, sample: &FactSample) -> bool {
    plan.campaign.as_ref().is_some_and(|campaign| {
        sample.scope.source_id == campaign.id.to_string()
            && sample.scope.account.as_ref() == Some(&campaign.account)
            && sample.scope.campaign_id.as_ref() == Some(&campaign.external_id)
            && sample.scope.page_key == plan.page_key
            && sample.scope.page_url == plan.page_url
            && sample.scope.tool == plan.tool
    })
}

fn add_progress(
    view: &mut ForecastPlanContext,
    explicit: bool,
    period: Option<ReportFactPeriod>,
    plan: Option<&ForecastCampaignPlan>,
    plan_budget: Option<Decimal>,
    paid: &[&FactSample],
    today: NaiveDate,
) {
    let direct = |wanted| {
        paid.iter()
            .filter(|sample| {
                sample.scope.source == ReportFactSource::Direct
                    && sample.period == wanted
                    && sample.complete_through >= wanted.end
            })
            .max_by_key(|sample| sample.checked_at)
    };
    let business_sample = |wanted| {
        let direct = direct(wanted)?;
        paid.iter()
            .filter(|sample| {
                sample.scope.source == ReportFactSource::Business
                    && sample.period == wanted
                    && sample.complete_through >= wanted.end
                    && sample.report_id.is_some()
                    && sample.report_id == direct.report_id
            })
            .max_by_key(|sample| sample.checked_at)
            .copied()
    };
    let business = |wanted, metric| business_sample(wanted)?.metrics.get(&metric).copied();
    let mut remaining = None;
    if let Some(goal) = &view.goal_schedule {
        if Some(goal.period) != period {
            view.progress_issue = Some(ForecastProgressIssue::GoalPeriodMismatch);
        } else if let Some(metric) = match goal.metric {
            product_goal::Metric::Leads => Some(FactMetric::QualifiedLeads),
            product_goal::Metric::Sales => Some(FactMetric::PaidOrders),
            _ => None,
        } {
            let matching_plan = explicit
                && view.plan_period_matches
                && plan.is_some_and(|plan| plan.campaign.is_some());
            view.progress = goal
                .visible_intervals(today)
                .into_iter()
                .map(|(index, interval)| {
                    let fact = matching_plan
                        .then(|| business(complete_period(interval, today)?, metric))
                        .flatten();
                    progress(index, interval, goal.minimum, today, fact)
                })
                .collect();
            view.progress_issue = if !view.plans.iter().any(|plan| plan.period == goal.period) {
                Some(ForecastProgressIssue::NoApprovedPlan)
            } else if !explicit {
                Some(ForecastProgressIssue::ConfirmCampaignScope)
            } else if !matching_plan {
                Some(ForecastProgressIssue::CampaignUnlinked)
            } else if view
                .progress
                .iter()
                .any(|interval| interval.completed_days > 0 && interval.actual.is_none())
            {
                Some(ForecastProgressIssue::MissingFacts)
            } else {
                None
            };
            if matching_plan {
                remaining = view
                    .progress
                    .last()
                    .filter(|row| row.index == goal.intervals)
                    .and_then(|row| row.remaining)
                    .filter(|_| {
                        (0..goal.intervals.saturating_sub(1)).all(|index| {
                            goal.interval(index)
                                .and_then(|interval| business(interval, metric))
                                .is_some_and(|actual| actual >= goal.minimum)
                        })
                    });
            }
        }
    }
    if let Some((goal, plan)) = view.goal_schedule.as_ref().zip(plan)
        && explicit
        && view.plan_period_matches
        && Some(goal.period) == period
        && let Some(campaign) = plan.campaign.as_ref()
        && let Some(metric) = match goal.metric {
            product_goal::Metric::Leads => Some(FactMetric::QualifiedLeads),
            product_goal::Metric::Sales => Some(FactMetric::PaidOrders),
            _ => None,
        }
    {
        let through = complete_period(goal.period, today);
        // Only elapsed and current partial intervals need evidence. The existing
        // visible schedule still shows future milestones without scanning them all.
        let completed_intervals = through
            .map_or(0, |window| {
                let days = (window.end - window.start).num_days() as u64 + 1;
                goal.interval_days
                    .map_or(1, |interval| days.div_ceil(u64::from(interval)))
            })
            .min(goal.intervals);
        let basis = through
            .and_then(direct)
            .and_then(|sample| sample.basis.as_ref())
            .or_else(|| {
                let mut bases = (0..completed_intervals).filter_map(|index| {
                    let through = complete_period(goal.interval(index)?, today)?;
                    direct(through)?.basis.as_ref()
                });
                let basis = bases.next()?;
                bases.all(|other| other == basis).then_some(basis)
            });
        let comparable = |period| {
            direct(period).is_some_and(|sample| basis.is_some() && sample.basis.as_ref() == basis)
        };
        let intervals: Vec<_> = (0..completed_intervals)
            .filter_map(|index| {
                let interval = goal.interval(index)?;
                let fact = complete_period(interval, today)
                    .filter(|through| comparable(*through))
                    .and_then(|through| business(through, metric));
                Some(progress(index + 1, interval, goal.minimum, today, fact))
            })
            .collect();
        let full = through
            .filter(|period| comparable(*period))
            .and_then(|period| business(period, metric));
        let parts = intervals
            .iter()
            .filter(|row| row.completed_days > 0)
            .try_fold(Decimal::ZERO, |sum, row| sum.checked_add(row.actual?));
        let actual = match (full, parts) {
            (Some(full), Some(parts)) if full != parts => None,
            (full, parts) => full.or(parts),
        };
        let limit = plan_budget.map(|budget| goal.budget.map_or(budget, |goal| goal.min(budget)));
        let spend = through
            .and_then(direct)
            .filter(|sample| comparable_spend(plan, sample))
            .and_then(|sample| sample.metrics.get(&FactMetric::AdSpend).copied())
            .filter(|value| *value >= Decimal::ZERO);
        let budget_projection =
            limit
                .zip(spend)
                .zip(actual)
                .and_then(|((limit, spent), actual)| {
                    if spent >= limit {
                        return Some(actual);
                    }
                    let cost = spent.checked_div(actual)?;
                    projected_result(metric, limit, spent, Some(actual), Some(cost))
                });
        let mut report_ids = BTreeSet::new();
        let mut checked_at = None;
        for period in through.into_iter().chain(
            intervals
                .iter()
                .filter_map(|row| complete_period(row.period, today)),
        ) {
            if comparable(period)
                && let Some(sample) = business_sample(period)
            {
                report_ids.extend(sample.report_id);
                checked_at = checked_at.max(Some(sample.checked_at));
            }
        }
        let estimate = current_estimate(goal, today, actual, budget_projection, &intervals);
        let mut funnel_measurements = through.map_or_else(Vec::new, |window| {
            guru_domain::forecasting_action::funnel_measurements(paid, window)
        });
        let goal_metric = match goal.metric {
            product_goal::Metric::Leads => guru_domain::forecasting_funnel::Metric::Leads,
            _ => guru_domain::forecasting_funnel::Metric::Sales,
        };
        if !funnel_measurements
            .iter()
            .any(|row| row.metric == goal_metric)
            && let Some(((period, value), checked_at)) =
                through.zip(estimate.actual).zip(checked_at)
        {
            funnel_measurements.push(guru_domain::forecasting_action::FunnelMeasurement {
                metric: goal_metric,
                value,
                unit: guru_domain::forecasting_adjusted::Unit::Count,
                period,
                checked_at,
                previous_period: None,
                previous: None,
                indirect: false,
            });
        }
        view.current = Some(CurrentForecast {
            schedule: goal.clone(),
            company_goal_id: None,
            estimate,
            plan_version: plan.version,
            campaign: campaign.clone(),
            tool: plan.tool,
            page_key: plan.page_key.clone(),
            page_url: plan.page_url.clone(),
            report_ids: report_ids.into_iter().collect(),
            checked_at,
            budget_limit: limit,
            budget_projection,
            basis: basis.cloned(),
            historical_errors: Vec::new(),
            market: None,
            market_conflict: false,
            economics: None,
            funnel_measurements,
            lifecycle_advice: None,
            missed_intervals: intervals
                .iter()
                .filter(|row| {
                    row.status == guru_domain::forecasting_pace::ForecastIntervalStatus::Missed
                })
                .count(),
        });
    }
    let Some((plan, limit)) = plan.filter(|_| view.plan_period_matches).zip(plan_budget) else {
        return;
    };
    let Some(through) = complete_period(plan.period, today) else {
        return;
    };
    let Some(spent) = direct(through)
        .filter(|sample| comparable_spend(plan, sample))
        .and_then(|sample| sample.metrics.get(&FactMetric::AdSpend).copied())
        .filter(|value| *value >= Decimal::ZERO)
    else {
        return;
    };
    let metric = view
        .goal_schedule
        .as_ref()
        .filter(|goal| goal.period == plan.period)
        .and_then(|goal| match goal.metric {
            product_goal::Metric::Leads => Some(FactMetric::QualifiedLeads),
            product_goal::Metric::Sales => Some(FactMetric::PaidOrders),
            _ => None,
        });
    let count = metric.and_then(|metric| business(through, metric));
    let measured_cost = count
        .filter(|value| *value > Decimal::ZERO)
        .and_then(|value| spent.checked_div(value));
    view.spend_complete_through = Some(through.end);
    view.budget_pace = Some(budget_pace(limit, spent, remaining, measured_cost));
    if explicit
        && today <= plan.period.end
        && let Some(metric) = metric
    {
        view.projected_result = projected_result(metric, limit, spent, count, measured_cost);
    }
}

fn projected_result(
    metric: FactMetric,
    limit: Decimal,
    spent: Decimal,
    count: Option<Decimal>,
    cost: Option<Decimal>,
) -> Option<Decimal> {
    let count = count?.to_f64()?;
    let cost = cost?.to_f64()?;
    let mut actual = Actual {
        spend: spent.to_f64(),
        ..Actual::default()
    };
    let mut parameters = Parameters::default();
    match metric {
        FactMetric::QualifiedLeads => {
            actual.leads = Some(count);
            parameters.cpl = Some(cost);
        }
        FactMetric::PaidOrders => {
            actual.sales = Some(count);
            parameters.cpa = Some(cost);
        }
        _ => return None,
    }
    let estimate = project_values(
        &parameters,
        limit.to_f64(),
        Some(&actual),
        Window {
            current: true,
            completed: true,
        },
    );
    let value = match metric {
        FactMetric::QualifiedLeads => estimate.leads,
        _ => estimate.sales,
    }?;
    Decimal::try_from(value)
        .ok()
        .map(|value| value.round_dp(2).normalize())
}

pub(super) fn comparable_spend(plan: &ForecastCampaignPlan, sample: &FactSample) -> bool {
    sample.basis.as_ref().is_some_and(|basis| {
        !plan.vat.is_empty()
            && plan.vat.eq_ignore_ascii_case(&basis.vat)
            && plan.currency.eq_ignore_ascii_case(&basis.currency)
            && !plan.time_zone.is_empty()
            && plan.time_zone == basis.time_zone
            && !plan.coverage.is_empty()
            && plan.coverage.eq_ignore_ascii_case(&basis.coverage)
    })
}

pub(super) async fn require_plan(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    version: Uuid,
) -> ApiResult<ForecastCampaignPlan> {
    let data = guru_db::evaluation::load(&state.pool, user.id, project).await?;
    let disabled = super::marketing::disabled_for_project(state, user, project).await?;
    plans(state, user, project, product, &data, &disabled)
        .await?
        .into_iter()
        .find(|plan| plan.version == version)
        .ok_or_else(|| {
            ApiError::validation(
                "value",
                "Выберите утверждённую версию этой страницы и размещения.",
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    use guru_domain::forecasting_baseline::ForecastBaselineStatus;
    use guru_domain::report_page_facts::{FactBasis, ReportFactScope};

    #[test]
    fn gate5_final_week_budget_shortfall_requires_earlier_weekly_minimums() {
        let day = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let window = |start, end| ReportFactPeriod {
            start: day(start),
            end: day(end),
        };
        let period = window(1, 14);
        let today = day(11);
        let checked_at = DateTime::from_timestamp(0, 0).unwrap();
        let campaign_id = Uuid::from_u128(71);
        let plan = ForecastCampaignPlan {
            version: Uuid::new_v4(),
            approved_at: checked_at,
            page_key: "product:goat".into(),
            page_name: "Коза".into(),
            page_url: "https://shop.example/koza".into(),
            tool: Tool::YandexSearch,
            period,
            budget: Some(3700.into()),
            currency: "RUB".into(),
            vat: "без НДС".into(),
            order_economics: None,
            campaign: Some(ForecastCampaignBinding {
                id: campaign_id,
                name: "Коза".into(),
                external_id: "45".into(),
                account: "shop".into(),
            }),
            time_zone: "Europe/Moscow".into(),
            coverage: "Тип площадки = Поиск".into(),
            attribution: String::new(),
            conversion_definition: String::new(),
        };
        let sample = |report, period: ReportFactPeriod, source, metric, value: i64| FactSample {
            scope: ReportFactScope {
                product_id: Some(Uuid::from_u128(1)),
                page_key: plan.page_key.clone(),
                page_name: plan.page_name.clone(),
                page_url: plan.page_url.clone(),
                source,
                tool: plan.tool,
                source_id: campaign_id.to_string(),
                account: Some("shop".into()),
                campaign_id: Some("45".into()),
            },
            report_id: Some(Uuid::from_u128(report)),
            period,
            complete_through: period.end,
            checked_at,
            source_detail: "Gate 4".into(),
            currency: plan.currency.clone(),
            basis: Some(FactBasis {
                time_zone: plan.time_zone.clone(),
                currency: plan.currency.clone(),
                vat: plan.vat.clone(),
                coverage: plan.coverage.clone(),
                ..FactBasis::default()
            }),
            metrics: BTreeMap::from([(metric, value.into())]),
        };
        for (first_week, expected) in [(10, Some(Decimal::from(300))), (9, None)] {
            let samples: Vec<_> = [
                (1, window(1, 7), 2000, first_week),
                (2, window(8, 10), 800, 4),
                (3, window(1, 10), 2800, first_week + 4),
            ]
            .into_iter()
            .flat_map(|(id, period, spend, count)| {
                [
                    sample(
                        id,
                        period,
                        ReportFactSource::Direct,
                        FactMetric::AdSpend,
                        spend,
                    ),
                    sample(
                        id,
                        period,
                        ReportFactSource::Business,
                        FactMetric::QualifiedLeads,
                        count,
                    ),
                ]
            })
            .collect();
            let mut view = ForecastPlanContext {
                period_source: ForecastPeriodSource::ApprovedPlan,
                goal_schedule: Some(ForecastGoalSchedule {
                    version: 1,
                    metric: product_goal::Metric::Leads,
                    mode: product_goal::Mode::Weekly,
                    period,
                    minimum: 10.into(),
                    total: 20.into(),
                    interval_days: Some(7),
                    intervals: 2,
                    budget: None,
                }),
                plans: vec![plan.clone()],
                active_plan_version: Some(plan.version),
                selection_unavailable: false,
                plan_period_matches: true,
                plan_budget: plan.budget,
                plan_budget_vat_mismatch: false,
                progress: Vec::new(),
                progress_issue: None,
                budget_pace: None,
                spend_complete_through: None,
                projected_result: None,
                current: None,
            };
            add_progress(
                &mut view,
                true,
                Some(period),
                Some(&plan),
                plan.budget,
                &samples.iter().collect::<Vec<_>>(),
                today,
            );
            assert_eq!(view.progress[1].remaining, Some(6.into()));
            let current = view.current.as_ref().unwrap();
            assert_eq!(current.estimate.actual, Some(Decimal::from(first_week + 4)));
            assert_eq!(current.missed_intervals, usize::from(first_week < 10));
            assert_eq!(current.report_ids.len(), 3);
            let pace = view.budget_pace.as_ref().unwrap();
            assert_eq!(pace.remaining, Decimal::from(900));
            assert_eq!(pace.projected_shortfall, expected);
            if expected.is_some() {
                assert_eq!(pace.measured_cost, Some(200.into()));
            }
            let week = window(1, 7);
            let mut unrelated = sample(
                10,
                week,
                ReportFactSource::Business,
                FactMetric::QualifiedLeads,
                100,
            );
            unrelated.scope.tool = Tool::YandexRsya;
            let evidence = vec![
                sample(1, week, ReportFactSource::Direct, FactMetric::AdSpend, 1000),
                sample(
                    1,
                    week,
                    ReportFactSource::Business,
                    FactMetric::QualifiedLeads,
                    5,
                ),
                unrelated,
            ];
            let mut prepared = Prepared {
                timing: dated_timing(period, day(8)),
                budget: plan.budget,
                context: view,
            };
            prepared.measure(&evidence, true, day(8));
            let current = prepared.context.current.unwrap();
            assert_eq!(current.estimate.actual, Some(5.into()));
            assert_eq!(current.estimate.projected, Some(10.into()));
            assert_eq!(current.estimate.gap, Some(10.into()));
            assert_eq!(current.missed_intervals, 1);
            assert_eq!(current.report_ids, vec![Uuid::from_u128(1)]);
            let mut current = current;
            use super::super::{
                evaluation_business::BusinessEconomics, report_page_facts::ScopedBusinessEconomics,
            };
            let diagnostic = |sample, approved_plan, difference: i64| ScopedBusinessEconomics {
                sample,
                economics: BusinessEconomics {
                    source: None,
                    approved_plan,
                    approved_source: None,
                    conversion: Default::default(),
                    allowed_cpl: None,
                    goal_cpl_difference: None,
                    allowed_cpc: None,
                    cpa_difference: None,
                    cpl_difference: Some(difference.into()),
                    over_limit: true,
                    remaining_approved_budget: None,
                    budget_risk: false,
                    learning: None,
                },
            };
            let mut wrong_placement = sample(
                1,
                week,
                ReportFactSource::Business,
                FactMetric::QualifiedLeads,
                5,
            );
            wrong_placement.scope.tool = Tool::YandexRsya;
            current.economics = select_economics(
                &current,
                Some(Uuid::from_u128(1)),
                week,
                vec![
                    diagnostic(
                        sample(
                            1,
                            week,
                            ReportFactSource::Business,
                            FactMetric::QualifiedLeads,
                            5,
                        ),
                        Some(plan.version),
                        20,
                    ),
                    diagnostic(wrong_placement, Some(plan.version), 200),
                    diagnostic(
                        sample(
                            1,
                            week,
                            ReportFactSource::Business,
                            FactMetric::QualifiedLeads,
                            5,
                        ),
                        Some(Uuid::new_v4()),
                        300,
                    ),
                    diagnostic(
                        sample(
                            99,
                            week,
                            ReportFactSource::Business,
                            FactMetric::QualifiedLeads,
                            5,
                        ),
                        Some(plan.version),
                        400,
                    ),
                ],
            );
            assert_eq!(
                current.economics.as_ref().unwrap().cpl_difference,
                Some(20.into())
            );
            apply_economic_bottleneck(&mut current);
            assert_eq!(
                current.estimate.bottleneck,
                guru_domain::forecasting_pace::ForecastBottleneck::MissedInterval
            );
            current.estimate.bottleneck = guru_domain::forecasting_pace::ForecastBottleneck::Pace;
            apply_economic_bottleneck(&mut current);
            assert_eq!(
                current.estimate.bottleneck,
                guru_domain::forecasting_pace::ForecastBottleneck::Economics
            );
            current.estimate.bottleneck =
                guru_domain::forecasting_pace::ForecastBottleneck::MissedInterval;
            current.schedule.metric = product_goal::Metric::Sales;
            use guru_domain::market::{
                MarketAssessment, MarketConfidence, MarketEstimate, MarketEvidence, MarketUnit,
            };
            let value = |n: i64| MarketEstimate {
                low: n.into(),
                high: n.into(),
                source: "verified".into(),
                source_date: day(7),
                method: "confirmed capacity".into(),
                assumptions: "same scope".into(),
                evidence: MarketEvidence::Fact,
                confidence: MarketConfidence::High,
            };
            let mut market = MarketAssessment {
                category: "category".into(),
                segment: "segment".into(),
                geography: "region".into(),
                service_conditions: "same product".into(),
                start: period.start,
                end: period.end,
                unit: MarketUnit::Orders,
                tam: Some(value(100)),
                sam: Some(value(50)),
                capacity: Some(value(8)),
                forecast_matches_market: true,
            };
            apply_market(&mut current, &market);
            assert_eq!(current.estimate.projected, Some(8.into()));
            assert_eq!(
                current
                    .market
                    .as_ref()
                    .unwrap()
                    .sam_share
                    .as_ref()
                    .unwrap()
                    .low,
                Decimal::from(16)
            );
            market.capacity = Some(value(3));
            current.estimate.projected = Some(10.into());
            apply_market(&mut current, &market);
            assert!(current.market_conflict);
            assert_eq!(current.estimate.actual, Some(5.into()));
            assert_eq!(current.estimate.projected, Some(10.into()));
        }
    }

    #[test]
    fn gate5_baseline_never_borrows_the_other_placement_of_the_same_campaign() {
        let period = ReportFactPeriod {
            start: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(),
        };
        let checked_at = DateTime::from_timestamp(0, 0).unwrap();
        let campaign_id = Uuid::from_u128(71);
        let scope = |tool, source| ReportFactScope {
            product_id: None,
            page_key: "fixed:catalog".into(),
            page_name: "Коллекции".into(),
            page_url: "https://shop.example/kollekcii".into(),
            source,
            tool,
            source_id: campaign_id.to_string(),
            account: Some("shop".into()),
            campaign_id: Some("45".into()),
        };
        let coverage = |tool| evaluation_tools::def_of(tool).id.to_owned();
        let plan = |tool| ForecastCampaignPlan {
            version: Uuid::new_v4(),
            approved_at: checked_at,
            page_key: "fixed:catalog".into(),
            page_name: "Коллекции".into(),
            page_url: "https://shop.example/kollekcii".into(),
            tool,
            period,
            budget: None,
            currency: "RUB".into(),
            vat: "без НДС".into(),
            order_economics: None,
            campaign: Some(ForecastCampaignBinding {
                id: campaign_id,
                name: "Коллекции".into(),
                external_id: "45".into(),
                account: "shop".into(),
            }),
            time_zone: "Europe/Moscow".into(),
            coverage: coverage(tool),
            attribution: String::new(),
            conversion_definition: String::new(),
        };
        let sample = |report, tool, source, values| FactSample {
            scope: scope(tool, source),
            report_id: Some(Uuid::from_u128(report)),
            period,
            complete_through: period.end,
            checked_at,
            source_detail: "Gate 4".into(),
            currency: "RUB".into(),
            basis: Some(FactBasis {
                time_zone: "Europe/Moscow".into(),
                currency: "RUB".into(),
                vat: "без НДС".into(),
                coverage: coverage(tool),
                ..FactBasis::default()
            }),
            metrics: values,
        };
        let by_placement = |report, tool, spend: i64, leads: i64| {
            [
                sample(
                    report,
                    tool,
                    ReportFactSource::Direct,
                    BTreeMap::from([(FactMetric::AdSpend, Decimal::from(spend))]),
                ),
                sample(
                    report,
                    tool,
                    ReportFactSource::Business,
                    BTreeMap::from([(FactMetric::QualifiedLeads, Decimal::from(leads))]),
                ),
            ]
        };
        let search = plan(Tool::YandexSearch);
        let rsya = plan(Tool::YandexRsya);
        let search_samples = by_placement(1, search.tool, 2000, 4);
        let rsya_samples = by_placement(2, rsya.tool, 900, 3);
        let both = [search_samples.clone(), rsya_samples.clone()].concat();
        for (plan, expected) in [(search.clone(), 500), (rsya, 300)] {
            let result = super::super::forecast_baseline::select(period, both.clone(), Some(&plan));
            assert_eq!(result.view.cpl, Some(expected.into()));
            assert_eq!(result.before.cpl, Some(f64::from(expected)));
            assert!(
                result
                    .view
                    .facts
                    .iter()
                    .all(|fact| fact.scope.tool == plan.tool)
            );
        }
        let unrelated =
            super::super::forecast_baseline::select(period, rsya_samples.to_vec(), Some(&search));
        assert_eq!(unrelated.view.status, ForecastBaselineStatus::NoPaidScope);
        assert_eq!(unrelated.before.cpl, None);

        let unconfirmed =
            super::super::forecast_baseline::select(period, search_samples.to_vec(), None);
        assert_eq!(
            unconfirmed.view.status,
            ForecastBaselineStatus::PaidScopeUnconfirmed
        );
        assert_eq!(unconfirmed.before.cpl, None);
    }
}

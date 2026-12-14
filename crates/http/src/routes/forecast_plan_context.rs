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
    ForecastBudgetPace, ForecastGoalSchedule, ForecastIntervalProgress, budget_pace,
    complete_period, dated_timing, progress,
};
use guru_domain::passport_metrics::{Timing, date};
use guru_domain::product_goal;
use guru_domain::report_page_facts::{
    FactSample, ReportFactMetric as FactMetric, ReportFactPeriod, ReportFactSource,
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
    #[serde(skip)]
    time_zone: String,
    #[serde(skip)]
    coverage: String,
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
    ConfirmCampaignScope,
    CampaignUnlinked,
    MissingFacts,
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
    pub progress: Vec<ForecastIntervalProgress>,
    pub progress_issue: Option<ForecastProgressIssue>,
    pub budget_pace: Option<ForecastBudgetPace>,
    pub spend_complete_through: Option<NaiveDate>,
    pub projected_result: Option<Decimal>,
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
                time_zone: version.plan.time_zone,
                coverage: version.coverage,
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
    let goal_schedule = match product {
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
        progress: Vec::new(),
        progress_issue: None,
        budget_pace: None,
        spend_complete_through: None,
        projected_result: None,
    };
    context.plans = plans;
    Ok(Prepared {
        timing,
        budget,
        context,
    })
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

    pub(super) fn has_progress_campaign(&self) -> bool {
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

    pub(super) fn measure(&mut self, samples: &[FactSample], explicit: bool, today: NaiveDate) {
        let plan = self.active_plan().cloned();
        let scoped: Vec<_> = samples
            .iter()
            .filter(|sample| plan.as_ref().is_some_and(|plan| belongs_to(plan, sample)))
            .collect();
        let budget = self.context.plan_budget;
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
    let business = |wanted, metric| {
        let direct = direct(wanted)?;
        paid.iter()
            .filter(|sample| {
                sample.scope.source == ReportFactSource::Business
                    && sample.period == wanted
                    && sample.complete_through >= wanted.end
                    && sample.report_id.is_some()
                    && sample.report_id == direct.report_id
            })
            .max_by_key(|sample| sample.checked_at)?
            .metrics
            .get(&metric)
            .copied()
    };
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
            view.progress_issue = if !explicit {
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
            if matching_plan && goal.intervals == 1 {
                remaining = view.progress.first().and_then(|row| row.remaining);
            }
        }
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
) -> ApiResult<()> {
    let data = guru_db::evaluation::load(&state.pool, user.id, project).await?;
    let disabled = super::marketing::disabled_for_project(state, user, project).await?;
    if plans(state, user, project, product, &data, &disabled)
        .await?
        .into_iter()
        .any(|plan| plan.version == version)
    {
        Ok(())
    } else {
        Err(ApiError::validation(
            "value",
            "Выберите утверждённую версию этой страницы и размещения.",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use guru_domain::forecasting_baseline::ForecastBaselineStatus;
    use guru_domain::report_page_facts::{FactBasis, ReportFactScope};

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
            campaign: Some(ForecastCampaignBinding {
                id: campaign_id,
                name: "Коллекции".into(),
                external_id: "45".into(),
                account: "shop".into(),
            }),
            time_zone: "Europe/Moscow".into(),
            coverage: coverage(tool),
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

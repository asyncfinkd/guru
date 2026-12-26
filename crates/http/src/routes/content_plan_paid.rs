//! Saved budgets, launch checks and imported Direct facts for a product's visualization.

use std::collections::BTreeSet;

use chrono::NaiveDate;
use guru_db::evaluation::EvaluationData;
use guru_db::product_paid_plan::Placement;
use guru_domain::evaluation_tools::{self, Tool};
use guru_domain::rsya_build::CampaignIssue;
use guru_domain::search_build;
use guru_domain::yandex::{ConnectionState, Source};
use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::ApiResult;
use crate::extract::CurrentUser;

use super::evaluation_landings::{Sources, campaign_has_product_page};
use super::product_rsya::RsyaBuild;
use super::product_search::{self, SearchBuild};
use super::starting_point::BlockStatus;
use super::yandex;

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct PlanPaidDates {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

impl PlanPaidDates {
    fn intersection(self, other: Self) -> Option<Self> {
        let start = self.start.max(other.start);
        let end = self.end.min(other.end);
        (start <= end).then_some(Self { start, end })
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanPaidBudget {
    /// The full approved amount over the original period, irrespective of the selected week.
    pub amount: Option<Decimal>,
    pub currency: String,
    pub vat_mode: Option<String>,
    pub period: PlanPaidDates,
    pub overlap: Option<PlanPaidDates>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlanPaidCheck {
    Landing,
    FixedGroups,
    SearchCampaign {
        step: usize,
    },
    SearchDuplicates,
    #[allow(
        dead_code,
        reason = "The tagged API variant remains available to older clients"
    )]
    SearchContent,
    SearchGroup {
        number: u32,
        group_id: Option<Uuid>,
        check: Option<String>,
    },
    RsyaGroup {
        number: u32,
        group_id: Option<Uuid>,
    },
    RsyaGoalCheck,
    RsyaBalanceCheck,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanPaidPlacement {
    pub tool: Tool,
    /// The Gate 0 channel is excluded. Its saved plan is still available.
    pub disabled: bool,
    pub approved: Option<PlanPaidBudget>,
    pub launch_ready: bool,
    pub launch_checks: Vec<PlanPaidCheck>,
    pub rsya_campaign_issues: Vec<CampaignIssue>,
    /// A confirmed Direct performance import for this product and placement overlaps the requested week.
    pub has_fact: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanPaidVisualization {
    pub placements: Vec<PlanPaidPlacement>,
    pub connection: ConnectionState,
    pub connection_error: Option<String>,
}

fn search_checks(search: &SearchBuild) -> Vec<PlanPaidCheck> {
    use PlanPaidCheck::*;
    let launch = &search.launch;
    let mut missing = Vec::new();
    if !search_build::valid_plan_landing(&launch.landing_url) {
        missing.push(Landing);
    }
    if launch.groups_fixed == 0 {
        missing.push(FixedGroups);
    } else if !launch.count.duplicates_ready {
        missing.push(SearchDuplicates);
    }
    for step in 1..=search_build::CAMPAIGN_LAUNCH_ITEMS {
        if !launch.checks.contains(&format!("campaign:{step}")) {
            missing.push(SearchCampaign { step });
        }
    }
    for group in launch.groups.iter().filter(|group| group.fixed) {
        let id = group.id.to_string();
        let mut add = |check| {
            missing.push(SearchGroup {
                number: group.number,
                group_id: Some(group.id),
                check: Some(check),
            })
        };
        let content = search
            .jtbd
            .iter()
            .flat_map(|jtbd| &jtbd.groups)
            .find(|candidate| candidate.id == group.id);
        if content.is_none_or(|group| !matches!(group.status, BlockStatus::Ready)) {
            add("content".into());
        }
        if !group.phrase_state.ready {
            add("phrases".into());
        }
        if !group.callouts_ready {
            add("callouts".into());
        }
        for key in search_build::group_check_keys(&id) {
            if !launch.checks.contains(&key) {
                add(key);
            }
        }
    }
    missing
}

fn rsya_checks(rsya: &RsyaBuild) -> Vec<PlanPaidCheck> {
    use PlanPaidCheck::*;
    let launch = &rsya.launch;
    let mut missing = Vec::new();
    if !search_build::valid_plan_landing(&launch.landing_url) {
        missing.push(Landing);
    }
    if !launch.groups.iter().any(|group| group.fixed) {
        missing.push(FixedGroups);
    }
    for group in &launch.groups {
        if !group.fixed || !matches!(group.status, BlockStatus::Ready) {
            missing.push(RsyaGroup {
                number: group.number,
                group_id: Some(group.id),
            });
        }
    }
    if !launch.checks.iter().any(|key| key == "goal_green") {
        missing.push(RsyaGoalCheck);
    }
    if !launch.checks.iter().any(|key| key == "balance_ready") {
        missing.push(RsyaBalanceCheck);
    }
    missing
}

async fn has_fact(
    state: &AppState,
    project: Uuid,
    product: Uuid,
    placement: Placement,
    data: &EvaluationData,
    week: PlanPaidDates,
) -> ApiResult<bool> {
    if data.records.is_empty() {
        return Ok(false);
    }
    let history =
        guru_db::evaluation_landings::placement_history(&state.pool, project, placement.key())
            .await?;
    Ok(data.campaigns.iter().any(|campaign| {
        if let Some(links) = history.get(&campaign.id) {
            return campaign_has_product_page(
                data,
                campaign.id,
                placement.key(),
                links,
                product,
                Some((week.start, week.end)),
                super::forecasting::today(),
            );
        }
        campaign.product_id == Some(product)
            && Sources::for_report(data, campaign.id, placement.key(), None).is_ok_and(|sources| {
                sources
                    .reports
                    .iter()
                    .any(|report| !report.records.is_empty())
            })
    }))
}

pub(super) async fn visualization(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Uuid,
    disabled: &BTreeSet<String>,
    week: PlanPaidDates,
) -> ApiResult<PlanPaidVisualization> {
    let (tools, direct, reports) = tokio::try_join!(
        product_search::load(state, user, project, product),
        yandex::reload_view(state, user, project, Source::Direct),
        async {
            Ok::<_, crate::error::ApiError>(
                guru_db::evaluation::direct_product_reports(
                    &state.pool,
                    user.id,
                    project,
                    product,
                    (week.start, week.end),
                )
                .await?,
            )
        },
    )?;
    let (search_fact, rsya_fact) = tokio::try_join!(
        has_fact(state, project, product, Placement::Search, &reports, week),
        has_fact(state, project, product, Placement::Rsya, &reports, week),
    )?;
    let search_approved = tools.approved_search_plan.as_ref().map(|plan| {
        let snapshot = &plan.snapshot;
        let period = PlanPaidDates {
            start: snapshot.forecast.period_start,
            end: snapshot.forecast.period_end,
        };
        PlanPaidBudget {
            amount: snapshot
                .forecast
                .spend
                .and_then(Decimal::from_f64_retain)
                .map(|amount| amount.round_dp(2)),
            currency: snapshot.context.currency.clone(),
            vat_mode: Some(snapshot.context.vat_mode.clone()).filter(|vat| !vat.is_empty()),
            period,
            overlap: period.intersection(week),
        }
    });
    let rsya_approved = tools.approved_rsya_plan.as_ref().map(|plan| {
        let snapshot = &plan.snapshot;
        let period = PlanPaidDates {
            start: snapshot.period.start,
            end: snapshot.period.end,
        };
        PlanPaidBudget {
            amount: snapshot.budget.parse().ok(),
            currency: snapshot.currency.clone(),
            vat_mode: snapshot
                .source
                .comparison
                .as_ref()
                .map(|settings| settings.vat_mode.clone()),
            period,
            overlap: period.intersection(week),
        }
    });
    let view = tools.view();
    let search_disabled = !evaluation_tools::visible(Tool::YandexSearch, disabled);
    let rsya_disabled = !evaluation_tools::visible(Tool::YandexRsya, disabled);
    let search_checks = if search_disabled {
        Vec::new()
    } else {
        search_checks(&view.search)
    };
    let rsya_checks = if rsya_disabled {
        Vec::new()
    } else {
        rsya_checks(&view.rsya)
    };
    let rsya_campaign_issues = if rsya_disabled {
        Vec::new()
    } else {
        view.rsya.launch.campaign_issues
    };
    Ok(PlanPaidVisualization {
        placements: vec![
            PlanPaidPlacement {
                tool: Tool::YandexSearch,
                disabled: search_disabled,
                approved: search_approved,
                launch_ready: !search_disabled && search_checks.is_empty(),
                launch_checks: search_checks,
                rsya_campaign_issues: Vec::new(),
                has_fact: search_fact,
            },
            PlanPaidPlacement {
                tool: Tool::YandexRsya,
                disabled: rsya_disabled,
                approved: rsya_approved,
                launch_ready: !rsya_disabled
                    && rsya_checks.is_empty()
                    && rsya_campaign_issues.is_empty(),
                launch_checks: rsya_checks,
                rsya_campaign_issues,
                has_fact: rsya_fact,
            },
        ],
        connection: direct.state,
        connection_error: direct.error,
    })
}

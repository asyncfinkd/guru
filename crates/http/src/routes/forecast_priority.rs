//! Gate 5 action selection and its connection to the existing Gate 4 change journal.
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::{evaluation_plans::IterationRow, forecast_confirmations};
use guru_domain::{
    forecasting::GoalView,
    forecasting_action::{self as domain, ActionChoice, ActionEvidence, ActionKind, ActionSignals},
    forecasting_funnel::Metric,
    passport_metrics::Timing,
    report_page_facts::ReportFactPeriod,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use utoipa::ToSchema;
use uuid::Uuid;

use super::forecast_plan_context::CurrentForecast;
use crate::error::{ApiError, ApiResult};

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Snapshot {
    scope: String,
    kind: ActionKind,
    plan: Uuid,
    campaign: Uuid,
    tool: guru_domain::evaluation_tools::Tool,
    goal_version: i64,
    company_goal_id: Option<Uuid>,
    period: ReportFactPeriod,
    through: Option<NaiveDate>,
    actual: Option<Decimal>,
    gap: Option<Decimal>,
    evidence_revision: String,
}

#[derive(Debug)]
pub(super) struct Decision {
    pub choice: ActionChoice,
    pub id: String,
    pub signature: Option<String>,
    pub period: Option<ReportFactPeriod>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ActionIteration {
    pub id: Uuid,
    pub change_date: NaiveDate,
    pub after: String,
    pub status: String,
    pub outcome: String,
}

impl From<&IterationRow> for ActionIteration {
    fn from(row: &IterationRow) -> Self {
        Self {
            id: row.id,
            change_date: row.change_date,
            after: row.after.clone(),
            status: row.status.clone(),
            outcome: row.outcome.clone(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AcceptedAction {
    pub id: String,
    pub kind: ActionKind,
    pub tool: guru_domain::evaluation_tools::Tool,
    pub period: ReportFactPeriod,
    pub plan_version: Uuid,
    pub goal_version: i64,
    pub accepted_at: DateTime<Utc>,
    pub withdrawn_at: Option<DateTime<Utc>>,
    pub invalid_iteration: bool,
    pub previous_actual: Option<Decimal>,
    pub previous_gap: Option<Decimal>,
    pub iteration: Option<ActionIteration>,
    pub available_iterations: Vec<ActionIteration>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PriorityAction {
    pub id: String,
    pub choice: ActionChoice,
    pub can_confirm: bool,
    pub accepted: bool,
    pub history: Vec<AcceptedAction>,
}

pub(super) fn decide(
    scope: &str,
    goal: &GoalView,
    timing: &Timing,
    current: Option<&CurrentForecast>,
    plan_selected: bool,
    evidence: Vec<ActionEvidence>,
    today: NaiveDate,
) -> ApiResult<Decision> {
    let metric = |wanted| {
        current?
            .funnel_measurements
            .iter()
            .find(|row| row.metric == wanted)
            .map(|row| row.value)
    };
    use guru_domain::customer_lifecycle::LifecycleAdviceKind;
    let lifecycle = current.and_then(|row| row.lifecycle_advice.as_ref());
    let lifecycle_decision_on = lifecycle
        .filter(|row| row.kind == LifecycleAdviceKind::DecisionWindow)
        .map(|advice| {
            current.map_or(advice.review_on, |row| {
                advice.review_on.min(row.schedule.period.end).max(today)
            })
        });
    let lifecycle_followup_on = lifecycle
        .filter(|row| row.kind == LifecycleAdviceKind::PrepareFollowup)
        .map(|advice| advice.review_on);
    let mut choice = domain::choose(
        &ActionSignals {
            goal: goal.valid,
            period: timing.planned,
            selected: plan_selected,
            actual: current.and_then(|row| row.estimate.actual),
            gap: current.and_then(|row| row.estimate.gap),
            projected: current.and_then(|row| row.estimate.projected),
            remaining_budget: current
                .and_then(|row| row.economics.as_ref())
                .and_then(|economics| economics.remaining_approved_budget),
            lifecycle_decision_on,
            lifecycle_followup_on,
            bottleneck: current.map(|row| row.estimate.bottleneck),
            days_left: current.map(|row| row.estimate.days_left),
            period_end: current.map(|row| row.schedule.period.end),
            economics_over_limit: current
                .and_then(|row| row.economics.as_ref())
                .is_some_and(|economics| economics.over_limit),
            market_conflict: current.is_some_and(|row| row.market_conflict),
            sales_goal: matches!(
                goal.metric,
                Some(
                    guru_domain::goal::Metric::Sales
                        | guru_domain::goal::Metric::Revenue
                        | guru_domain::goal::Metric::Profit
                        | guru_domain::goal::Metric::Cpa
                        | guru_domain::goal::Metric::Roi
                )
            ),
            impressions: metric(Metric::Impressions),
            clicks: metric(Metric::Clicks),
            leads: metric(Metric::Leads),
            sales: metric(Metric::Sales),
        },
        evidence,
        today,
    );
    if choice.kind == ActionKind::ReviewMarket {
        use guru_domain::market::MarketUnit;
        choice.metric = match current.and_then(|row| row.market_unit) {
            Some(MarketUnit::Revenue) => Some(Metric::Revenue),
            Some(MarketUnit::Customers) => None,
            Some(MarketUnit::Orders) | None => Some(Metric::Sales),
        };
    }
    let signature = current
        .map(|current| {
            serde_json::to_string(&Snapshot {
                scope: scope.to_owned(),
                kind: choice.kind,
                plan: current.plan_version,
                campaign: current.campaign.id,
                tool: current.tool,
                goal_version: current.schedule.version,
                company_goal_id: current.company_goal_id,
                period: current.schedule.period,
                through: current.estimate.complete_through,
                actual: current.estimate.actual,
                gap: current.estimate.gap,
                evidence_revision: format!(
                    "{:x}",
                    Sha256::digest(serde_json::to_vec(&(
                        &current.report_ids,
                        &current.funnel_measurements,
                        &current.market,
                        &current.market_unit,
                        &current.financial,
                        &current.economics,
                        &current.lifecycle_advice,
                        &choice.evidence,
                    ))?)
                ),
            })
        })
        .transpose()
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let id = signature.as_ref().map_or_else(
        || "priority-unconfirmed".to_owned(),
        |signature| format!("priority-{:x}", Sha256::digest(signature.as_bytes())),
    );
    Ok(Decision {
        choice,
        id,
        signature,
        period: current.map(|current| current.schedule.period),
    })
}

fn snapshot(row: &forecast_confirmations::Row) -> Option<Snapshot> {
    row.recommendation_id
        .starts_with("priority-")
        .then(|| serde_json::from_str(&row.signature).ok())
        .flatten()
}

fn eligible(
    row: &forecast_confirmations::Row,
    snapshot: &Snapshot,
    product: Option<Uuid>,
    iteration: &IterationRow,
) -> bool {
    let accepted = guru_domain::passport_metrics::control_day(row.confirmed_at);
    let metric_matches = match snapshot.kind {
        ActionKind::CheckAd
        | ActionKind::ReviewOffer
        | ActionKind::ReviewJtbd
        | ActionKind::PrepareCarousel
        | ActionKind::PrepareVideo => iteration.target_metric.as_deref() == Some("ctr"),
        ActionKind::CheckLanding
        | ActionKind::ReviewPagePrice
        | ActionKind::ReviewDelivery
        | ActionKind::ReviewCheckout
        | ActionKind::ReviewPageContent
        | ActionKind::PrepareArticle => {
            matches!(iteration.target_metric.as_deref(), Some("leads" | "cr"))
        }
        ActionKind::ReviewCost => matches!(
            iteration.target_metric.as_deref(),
            Some("cpa" | "cpl" | "spend")
        ),
        ActionKind::VerifyBudget => iteration.target_metric.as_deref() == Some("spend"),
        _ => true,
    };
    iteration.product_id == product
        && iteration.campaign_id == Some(snapshot.campaign)
        && iteration.change_date >= accepted.max(snapshot.period.start)
        && iteration.change_date <= snapshot.period.end
        && metric_matches
}

pub(super) fn history(
    decision: Decision,
    accepted_rows: &[forecast_confirmations::Row],
    product: Option<Uuid>,
    iterations: &[IterationRow],
) -> PriorityAction {
    let accepted = accepted_rows
        .iter()
        .any(|row| row.recommendation_id == decision.id && row.withdrawn_at.is_none());
    let history = accepted_rows
        .iter()
        .filter_map(|row| {
            let snapshot = snapshot(row)?;
            let iteration = iterations
                .iter()
                .find(|iteration| {
                    Some(iteration.id) == row.iteration_id
                        && eligible(row, &snapshot, product, iteration)
                })
                .map(ActionIteration::from);
            let invalid_iteration = row.iteration_id.is_some() && iteration.is_none();
            let available_iterations = if row.iteration_id.is_some() || row.withdrawn_at.is_some() {
                Vec::new()
            } else {
                iterations
                    .iter()
                    .filter(|iteration| {
                        eligible(row, &snapshot, product, iteration)
                            && !accepted_rows
                                .iter()
                                .any(|accepted| accepted.iteration_id == Some(iteration.id))
                    })
                    .map(ActionIteration::from)
                    .collect()
            };
            Some(AcceptedAction {
                id: row.recommendation_id.clone(),
                kind: snapshot.kind,
                tool: snapshot.tool,
                period: snapshot.period,
                plan_version: snapshot.plan,
                goal_version: snapshot.goal_version,
                accepted_at: row.confirmed_at,
                withdrawn_at: row.withdrawn_at,
                invalid_iteration,
                previous_actual: snapshot.actual,
                previous_gap: snapshot.gap,
                iteration,
                available_iterations,
            })
        })
        .collect();
    PriorityAction {
        id: decision.id,
        choice: decision.choice,
        can_confirm: decision.signature.is_some() && !accepted,
        accepted,
        history,
    }
}

pub(super) fn link_target(
    active: &[forecast_confirmations::Row],
    id: &str,
    iteration_id: Uuid,
    product: Option<Uuid>,
    iterations: &[IterationRow],
) -> ApiResult<Uuid> {
    let row = active
        .iter()
        .find(|row| row.recommendation_id == id)
        .ok_or_else(|| ApiError::validation("id", "Сначала примите рекомендацию."))?;
    let snapshot = snapshot(row)
        .ok_or_else(|| ApiError::validation("id", "Рекомендация не связана с кампанией."))?;
    let iteration = iterations
        .iter()
        .find(|iteration| iteration.id == iteration_id)
        .filter(|iteration| eligible(row, &snapshot, product, iteration))
        .ok_or_else(|| {
            ApiError::validation(
                "iteration_id",
                "Изменение не соответствует кампании, периоду или показателю.",
            )
        })?;
    if row.iteration_id.is_some_and(|id| id != iteration.id) {
        return Err(ApiError::validation(
            "iteration_id",
            "Рекомендация уже связана с изменением.",
        ));
    }
    Ok(row.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_matching_accepted_change_can_be_linked_once() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 12, 8).unwrap();
        let accepted_at = DateTime::parse_from_rfc3339("2026-12-07T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let product = Uuid::new_v4();
        let campaign = Uuid::new_v4();
        let snap = Snapshot {
            scope: format!("product:{product}"),
            kind: ActionKind::CheckLanding,
            plan: Uuid::new_v4(),
            campaign,
            tool: guru_domain::evaluation_tools::Tool::YandexSearch,
            goal_version: 3,
            company_goal_id: None,
            period: ReportFactPeriod { start, end },
            through: Some(start),
            actual: Some(5.into()),
            gap: Some(10.into()),
            evidence_revision: "revision".into(),
        };
        let row = forecast_confirmations::Row {
            id: Uuid::new_v4(),
            signature: serde_json::to_string(&snap).unwrap(),
            recommendation_id: "priority-1".into(),
            confirmed_at: accepted_at,
            withdrawn_at: None,
            iteration_id: None,
        };
        let change = IterationRow {
            id: Uuid::new_v4(),
            product_id: Some(product),
            campaign_id: Some(campaign),
            campaign_name: "Коза".into(),
            change_date: date,
            level: "landing".into(),
            before: "before".into(),
            after: "after".into(),
            reason: String::new(),
            hypothesis: String::new(),
            target_metric: Some("leads".into()),
            check_date: Some(date),
            status: "planned".into(),
            outcome: String::new(),
            created_at: accepted_at,
        };
        assert_eq!(
            link_target(
                std::slice::from_ref(&row),
                "priority-1",
                change.id,
                Some(product),
                std::slice::from_ref(&change)
            )
            .unwrap(),
            row.id
        );
        assert!(
            link_target(
                std::slice::from_ref(&row),
                "priority-1",
                change.id,
                Some(Uuid::new_v4()),
                std::slice::from_ref(&change)
            )
            .is_err()
        );
        let other = IterationRow {
            campaign_id: Some(Uuid::new_v4()),
            ..change.clone()
        };
        assert!(
            link_target(
                std::slice::from_ref(&row),
                "priority-1",
                other.id,
                Some(product),
                std::slice::from_ref(&other)
            )
            .is_err()
        );
        let linked = forecast_confirmations::Row {
            iteration_id: Some(Uuid::new_v4()),
            ..row
        };
        assert!(
            link_target(
                std::slice::from_ref(&linked),
                "priority-1",
                change.id,
                Some(product),
                &[change]
            )
            .is_err()
        );
    }
}

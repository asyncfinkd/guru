//! Gate 5 action selection consumes the current forecast and scoped, confirmed 5A facts.
use chrono::{Days, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::forecasting_funnel::{Metric, Stage};
use crate::forecasting_pace::ForecastBottleneck;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    SetGoal,
    SetPeriod,
    SelectPlan,
    VerifyFact,
    VerifyBudget,
    ReviewCost,
    ReviewMarket,
    CheckExposure,
    CheckAd,
    CheckLanding,
    ReviewPagePrice,
    ReviewDelivery,
    ReviewCheckout,
    ReviewPageContent,
    ReviewSearchGroup,
    ReviewSearchDemand,
    ReviewOffer,
    ReviewJtbd,
    ReviewTool,
    CompareFormats,
    PrepareCarousel,
    PrepareArticle,
    PrepareVideo,
    CheckSales,
    CheckCause,
    ReviewOutcome,
    ReviewLifecycle,
    Observe,
}

impl ActionKind {
    pub fn stage(self) -> Stage {
        match self {
            Self::CheckExposure
            | Self::ReviewSearchGroup
            | Self::ReviewSearchDemand
            | Self::ReviewTool => Stage::Aware,
            Self::CheckAd
            | Self::ReviewOffer
            | Self::ReviewJtbd
            | Self::CompareFormats
            | Self::PrepareCarousel
            | Self::PrepareVideo => Stage::Appeal,
            Self::CheckLanding
            | Self::ReviewPagePrice
            | Self::ReviewDelivery
            | Self::ReviewCheckout
            | Self::ReviewPageContent
            | Self::PrepareArticle => Stage::Ask,
            Self::ReviewLifecycle => Stage::Advocate,
            _ => Stage::Act,
        }
    }

    pub fn metric(self) -> Option<Metric> {
        match self {
            Self::CheckExposure
            | Self::ReviewSearchGroup
            | Self::ReviewSearchDemand
            | Self::ReviewTool => Some(Metric::Impressions),
            Self::CheckAd
            | Self::ReviewOffer
            | Self::ReviewJtbd
            | Self::CompareFormats
            | Self::PrepareCarousel
            | Self::PrepareVideo => Some(Metric::Ctr),
            Self::CheckLanding
            | Self::ReviewPagePrice
            | Self::ReviewDelivery
            | Self::ReviewCheckout
            | Self::ReviewPageContent
            | Self::PrepareArticle => Some(Metric::Leads),
            Self::CheckSales => Some(Metric::Sales),
            Self::ReviewLifecycle => Some(Metric::RepeatSales),
            Self::ReviewCost => Some(Metric::Cpa),
            Self::ReviewMarket => Some(Metric::Sales),
            Self::VerifyBudget => Some(Metric::Spend),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActionAlternative {
    Continue,
    Adjust,
    Pause,
    Add,
    Observe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActionReason {
    ConditionalForecast,
    VerifySource,
    LimitedEconomics,
    LimitedMarket,
    LimitedTime,
    UnprovenEffect,
    ConfirmedGap,
    NoGap,
    ConfirmedContext,
    ToolUnavailable,
    MissingResource,
    OnlyReadyFormat,
    EarlierPlannedPublication,
    LaterPlannedPublication,
    NoPlannedPublication,
    PublicationOutsidePeriod,
    CompareFormatEvidence,
    HigherPriorityAction,
}

/// A contextual fact lives in an existing source. A missing or hypothetical fact is explicit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    PriceMismatch,
    DeliveryMismatch,
    CheckoutMismatch,
    ContentMismatch,
    SearchGroupChanged,
    SearchPhraseExcluded,
    SearchDemandOutsideGroup,
    InformationalDemand,
    ToolUnavailable,
    MissingOffer,
    MissingJtbd,
    MissingLanding,
    MissingTracking,
    Audience,
    Jtbd,
    Offer,
    Positioning,
    Competitor,
    PhotosAvailable,
    ArticleAvailable,
    VideoAvailable,
    VideoUnknown,
    FormatUnavailable,
    FormatScheduled,
    LifecycleDecisionWindow,
    LifecycleFollowup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceSource {
    PublishedPage,
    Wordstat,
    SearchGroup,
    Comparison,
    Gate0,
    Traffic,
    Marketing,
    Media,
    Article,
    Creative,
    Material,
    Lifecycle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActionCertainty {
    Confirmed,
    Hypothesis,
    Unknown,
    Conflict,
}

impl From<crate::forecasting_funnel::Certainty> for ActionCertainty {
    fn from(value: crate::forecasting_funnel::Certainty) -> Self {
        match value {
            crate::forecasting_funnel::Certainty::Confirmed => Self::Confirmed,
            crate::forecasting_funnel::Certainty::Hypothesis => Self::Hypothesis,
            crate::forecasting_funnel::Certainty::Conflict => Self::Conflict,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ActionEvidence {
    pub kind: EvidenceKind,
    pub source: EvidenceSource,
    pub certainty: ActionCertainty,
    pub items: Vec<String>,
    pub checked_on: Option<NaiveDate>,
    /// Existing calendar publication date, not a measured preparation deadline.
    pub scheduled_on: Option<NaiveDate>,
    /// Existing reference identifiers, used to open the corresponding stored record.
    pub field: Option<String>,
    pub section: Option<String>,
    pub group_id: Option<uuid::Uuid>,
    pub observation: Option<crate::wordstat_semantics::FrequencyObservation>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FormatAssessment {
    pub row: crate::content_plan::Row,
    pub available_resource: Option<bool>,
    pub scheduled_on: Option<NaiveDate>,
    pub evidence: Option<usize>,
    pub certainty: ActionCertainty,
    pub reason: ActionReason,
    pub selected: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ActionOption {
    pub kind: ActionAlternative,
    pub reason: ActionReason,
    pub selected: bool,
    /// Current forecast under existing conditions, only for unchanged strategy/observation.
    pub projected_result: Option<Decimal>,
    /// No new ad spending is proposed for observation or continued unchanged strategy.
    /// Costs of staff time and potential changes remain unknown.
    pub additional_ad_spend: Option<Decimal>,
    pub profit_change: Option<Decimal>,
    pub review_on: NaiveDate,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ActionChoice {
    pub kind: ActionKind,
    pub stage: Stage,
    pub metric: Option<Metric>,
    pub review_on: NaiveDate,
    pub alternatives: Vec<ActionOption>,
    pub evidence: Vec<ActionEvidence>,
    pub decisive: Option<usize>,
    pub formats: Vec<FormatAssessment>,
    pub remaining_budget: Option<Decimal>,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ActionSignals {
    pub goal: bool,
    pub period: bool,
    pub selected: bool,
    pub actual: Option<Decimal>,
    pub gap: Option<Decimal>,
    pub projected: Option<Decimal>,
    pub remaining_budget: Option<Decimal>,
    pub lifecycle_decision_on: Option<NaiveDate>,
    pub lifecycle_followup_on: Option<NaiveDate>,
    pub bottleneck: Option<ForecastBottleneck>,
    pub days_left: Option<u64>,
    pub period_end: Option<NaiveDate>,
    pub economics_over_limit: bool,
    pub market_conflict: bool,
    pub sales_goal: bool,
    pub impressions: Option<Decimal>,
    pub clicks: Option<Decimal>,
    pub leads: Option<Decimal>,
    pub sales: Option<Decimal>,
}

fn format_disabled(row: crate::content_plan::Row, evidence: &[ActionEvidence]) -> bool {
    evidence.iter().any(|entry| {
        entry.kind == EvidenceKind::FormatUnavailable
            && entry.field.as_deref() == Some(row.key())
            && entry.certainty == ActionCertainty::Confirmed
    })
}

const FORMATS: [(crate::content_plan::Row, EvidenceKind, ActionKind); 3] = [
    (
        crate::content_plan::Row::Carousel,
        EvidenceKind::PhotosAvailable,
        ActionKind::PrepareCarousel,
    ),
    (
        crate::content_plan::Row::Article,
        EvidenceKind::ArticleAvailable,
        ActionKind::PrepareArticle,
    ),
    (
        crate::content_plan::Row::ShortVideo,
        EvidenceKind::VideoAvailable,
        ActionKind::PrepareVideo,
    ),
];

fn assess_formats(
    evidence: &[ActionEvidence],
    today: NaiveDate,
    end: Option<NaiveDate>,
) -> Vec<FormatAssessment> {
    if !evidence
        .iter()
        .any(|row| row.kind == EvidenceKind::InformationalDemand)
    {
        return Vec::new();
    }
    let mut formats = FORMATS
        .into_iter()
        .map(|(row, resource, _)| {
            let disabled = format_disabled(row, evidence);
            let ready = evidence
                .iter()
                .any(|item| item.kind == resource && item.certainty == ActionCertainty::Confirmed);
            let date = evidence
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    item.kind == EvidenceKind::FormatScheduled
                        && item.certainty == ActionCertainty::Confirmed
                        && item.section.as_deref() == Some(row.key())
                })
                .filter_map(|(index, item)| item.scheduled_on.map(|day| (day, index)))
                .min_by_key(|(day, index)| (*day < today, *day, *index));
            let in_period =
                date.is_some_and(|(day, _)| day >= today && end.is_some_and(|end| day <= end));
            FormatAssessment {
                row,
                available_resource: if disabled {
                    Some(false)
                } else {
                    ready.then_some(true)
                },
                scheduled_on: date.map(|(day, _)| day),
                evidence: date.map(|(_, index)| index),
                certainty: if disabled || (ready && date.is_some()) {
                    ActionCertainty::Confirmed
                } else {
                    ActionCertainty::Unknown
                },
                reason: if disabled {
                    ActionReason::ToolUnavailable
                } else if !ready {
                    ActionReason::MissingResource
                } else if date.is_some() && !in_period {
                    ActionReason::PublicationOutsidePeriod
                } else {
                    ActionReason::CompareFormatEvidence
                },
                selected: false,
            }
        })
        .collect::<Vec<_>>();
    let ready = formats
        .iter()
        .enumerate()
        .filter(|(_, row)| row.available_resource == Some(true))
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    let earliest = ready
        .iter()
        .filter_map(|&index| {
            formats[index]
                .scheduled_on
                .filter(|day| *day >= today && end.is_some_and(|end| *day <= end))
                .map(|day| (day, index))
        })
        .min();
    let winner = if let Some((date, index)) = earliest {
        (ready
            .iter()
            .filter(|&&other| formats[other].scheduled_on == Some(date))
            .count()
            == 1)
            .then_some((index, ActionReason::EarlierPlannedPublication))
    } else if ready.len() == 1 && formats[ready[0]].scheduled_on.is_none() {
        Some((ready[0], ActionReason::OnlyReadyFormat))
    } else {
        None
    };
    if let Some((chosen, reason)) = winner {
        for &index in &ready {
            let item = &mut formats[index];
            if index == chosen {
                item.selected = true;
                item.reason = reason;
                // The date or sole resource is confirmed; format suitability remains a test hypothesis.
                item.certainty = ActionCertainty::Hypothesis;
            } else if item.reason != ActionReason::PublicationOutsidePeriod {
                item.reason = if item.scheduled_on.is_some() {
                    ActionReason::LaterPlannedPublication
                } else {
                    ActionReason::NoPlannedPublication
                };
            }
        }
    }
    formats
}

fn contextual(
    signals: &ActionSignals,
    evidence: &[ActionEvidence],
    formats: &[FormatAssessment],
) -> Option<(ActionKind, usize)> {
    use EvidenceKind::*;
    let find = |kind| {
        evidence
            .iter()
            .position(|row| row.kind == kind && row.certainty == ActionCertainty::Confirmed)
    };
    // A verified page or selected tool problem takes precedence over interpreting a low funnel ratio.
    for (kind, action) in [
        (ToolUnavailable, ActionKind::ReviewTool),
        (PriceMismatch, ActionKind::ReviewPagePrice),
        (CheckoutMismatch, ActionKind::ReviewCheckout),
        (DeliveryMismatch, ActionKind::ReviewDelivery),
        (ContentMismatch, ActionKind::ReviewPageContent),
        (SearchGroupChanged, ActionKind::ReviewSearchGroup),
        (SearchPhraseExcluded, ActionKind::ReviewSearchGroup),
    ] {
        if let Some(index) = find(kind) {
            return Some((action, index));
        }
    }
    let no_clicks = signals.clicks.is_some_and(|row| row.is_zero())
        || signals.impressions.is_some_and(|row| row.is_zero());
    let no_leads = signals.leads.is_some_and(|row| row.is_zero());
    if no_clicks || no_leads || signals.gap.is_some_and(|gap| gap > Decimal::ZERO) {
        if let Some(index) = find(SearchDemandOutsideGroup) {
            return Some((ActionKind::ReviewSearchDemand, index));
        }
        if let Some(index) = find(MissingLanding) {
            return Some((ActionKind::CheckLanding, index));
        }
        if signals.impressions.is_none()
            && signals.clicks.is_none()
            && let Some(index) = find(MissingTracking)
        {
            return Some((ActionKind::VerifyFact, index));
        }
        if let Some(index) = find(MissingJtbd) {
            return Some((ActionKind::ReviewJtbd, index));
        }
        if let Some(index) = find(MissingOffer) {
            return Some((ActionKind::ReviewOffer, index));
        }
        if let Some(index) = find(InformationalDemand) {
            if let Some(format) = formats.iter().find(|row| row.selected) {
                let action = FORMATS
                    .iter()
                    .find(|(row, _, _)| *row == format.row)
                    .map(|(_, _, action)| *action)
                    .unwrap_or(ActionKind::CompareFormats);
                return Some((action, format.evidence.unwrap_or(index)));
            }
            if formats
                .iter()
                .any(|row| row.available_resource == Some(true))
            {
                return Some((ActionKind::CompareFormats, index));
            }
            return Some((ActionKind::ReviewSearchDemand, index));
        }
    }
    None
}

pub fn choose(
    signals: &ActionSignals,
    evidence: Vec<ActionEvidence>,
    today: NaiveDate,
) -> ActionChoice {
    let zero = |value: Option<Decimal>| value.is_some_and(|value| value.is_zero());
    let positive = |value: Option<Decimal>| value.is_some_and(|value| value > Decimal::ZERO);
    let mut formats = assess_formats(&evidence, today, signals.period_end);
    let mut decisive = None;
    let disabled_selection = (!signals.selected)
        .then(|| {
            evidence.iter().position(|row| {
                row.kind == EvidenceKind::ToolUnavailable
                    && row.certainty == ActionCertainty::Confirmed
            })
        })
        .flatten();
    let kind = if let Some(index) = disabled_selection {
        decisive = Some(index);
        ActionKind::ReviewTool
    } else if !signals.goal {
        ActionKind::SetGoal
    } else if !signals.period {
        ActionKind::SetPeriod
    } else if !signals.selected {
        ActionKind::SelectPlan
    } else if signals.actual.is_none() {
        ActionKind::VerifyFact
    } else if signals.days_left == Some(0) {
        ActionKind::ReviewOutcome
    } else if signals.economics_over_limit
        || matches!(
            signals.bottleneck,
            Some(ForecastBottleneck::Budget | ForecastBottleneck::Economics)
        )
    {
        ActionKind::ReviewCost
    } else if signals.market_conflict || signals.bottleneck == Some(ForecastBottleneck::Market) {
        ActionKind::ReviewMarket
    } else if signals.bottleneck == Some(ForecastBottleneck::MissingBudget) {
        ActionKind::VerifyBudget
    } else if signals.gap.is_some_and(|gap| gap <= Decimal::ZERO)
        && signals.bottleneck != Some(ForecastBottleneck::MissedInterval)
    {
        if signals.lifecycle_followup_on.is_some() {
            decisive = evidence.iter().position(|row| {
                row.kind == EvidenceKind::LifecycleFollowup
                    && row.certainty == ActionCertainty::Confirmed
            });
            ActionKind::ReviewLifecycle
        } else {
            ActionKind::Observe
        }
    } else if let Some((action, index)) = contextual(signals, &evidence, &formats) {
        decisive = Some(index);
        action
    } else if zero(signals.impressions) {
        ActionKind::CheckExposure
    } else if positive(signals.impressions) && zero(signals.clicks) {
        ActionKind::CheckAd
    } else if positive(signals.clicks) && zero(signals.leads) {
        ActionKind::CheckLanding
    } else if signals.sales_goal && positive(signals.leads) && zero(signals.sales) {
        ActionKind::CheckSales
    } else {
        ActionKind::CheckCause
    };
    let blocked = signals.actual.is_none() || !signals.selected || !signals.goal || !signals.period;
    let limit = signals.economics_over_limit
        || matches!(
            signals.bottleneck,
            Some(
                ForecastBottleneck::Budget
                    | ForecastBottleneck::MissingBudget
                    | ForecastBottleneck::Economics
            )
        );
    let finished = signals.days_left == Some(0);
    let reason = if blocked {
        ActionReason::VerifySource
    } else if finished {
        ActionReason::LimitedTime
    } else if limit {
        ActionReason::LimitedEconomics
    } else if signals.market_conflict || signals.bottleneck == Some(ForecastBottleneck::Market) {
        ActionReason::LimitedMarket
    } else {
        ActionReason::UnprovenEffect
    };
    if kind == ActionKind::CheckSales && signals.lifecycle_decision_on.is_some() {
        decisive = evidence.iter().position(|row| {
            row.kind == EvidenceKind::LifecycleDecisionWindow
                && row.certainty == ActionCertainty::Confirmed
        });
    }
    let review_on = match kind {
        ActionKind::ReviewLifecycle => signals.lifecycle_followup_on,
        ActionKind::CheckSales => signals.lifecycle_decision_on,
        ActionKind::PrepareCarousel | ActionKind::PrepareArticle | ActionKind::PrepareVideo => {
            formats
                .iter()
                .find(|row| row.selected)
                .and_then(|row| row.scheduled_on)
                .map(|day| day.min(today.checked_add_days(Days::new(1)).unwrap_or(today)))
        }
        _ => None,
    }
    .unwrap_or_else(|| {
        if finished {
            today
        } else {
            today.checked_add_days(Days::new(1)).unwrap_or(today)
        }
    });
    let selected = match kind {
        ActionKind::Observe => ActionAlternative::Observe,
        ActionKind::ReviewOutcome
        | ActionKind::VerifyFact
        | ActionKind::CompareFormats
        | ActionKind::SelectPlan
        | ActionKind::SetGoal
        | ActionKind::SetPeriod => ActionAlternative::Observe,
        _ => ActionAlternative::Adjust,
    };
    let reason = if kind == ActionKind::ReviewTool {
        ActionReason::ToolUnavailable
    } else {
        reason
    };
    let options = [
        (
            ActionAlternative::Continue,
            if kind == ActionKind::Observe {
                ActionReason::NoGap
            } else if blocked
                || finished
                || limit
                || signals.market_conflict
                || kind == ActionKind::ReviewTool
                || signals.bottleneck == Some(ForecastBottleneck::Market)
            {
                reason
            } else {
                ActionReason::ConditionalForecast
            },
        ),
        (
            ActionAlternative::Adjust,
            if kind == ActionKind::CompareFormats {
                ActionReason::CompareFormatEvidence
            } else if let Some(format) = formats.iter().find(|row| {
                row.selected
                    && FORMATS
                        .iter()
                        .any(|(format, _, action)| *format == row.row && *action == kind)
            }) {
                format.reason
            } else if decisive.is_some() {
                ActionReason::ConfirmedContext
            } else if matches!(
                kind,
                ActionKind::CheckExposure
                    | ActionKind::CheckAd
                    | ActionKind::CheckLanding
                    | ActionKind::CheckSales
            ) {
                ActionReason::ConfirmedGap
            } else {
                reason
            },
        ),
        (ActionAlternative::Pause, reason),
        (ActionAlternative::Add, reason),
        (
            ActionAlternative::Observe,
            if kind == ActionKind::Observe {
                ActionReason::NoGap
            } else if kind == ActionKind::CompareFormats {
                ActionReason::CompareFormatEvidence
            } else {
                ActionReason::VerifySource
            },
        ),
    ];
    let alternatives = options
        .into_iter()
        .map(|(option, reason)| {
            let unchanged = matches!(
                option,
                ActionAlternative::Continue | ActionAlternative::Observe
            );
            ActionOption {
                kind: option,
                reason,
                selected: option == selected,
                projected_result: unchanged.then_some(signals.projected).flatten(),
                additional_ad_spend: unchanged.then_some(Decimal::ZERO),
                profit_change: None,
                review_on,
            }
        })
        .collect();
    if kind != ActionKind::CompareFormats && !FORMATS.iter().any(|(_, _, action)| *action == kind) {
        for format in &mut formats {
            if format.available_resource == Some(true) {
                format.selected = false;
                format.reason = ActionReason::HigherPriorityAction;
            }
        }
    }
    ActionChoice {
        kind,
        stage: kind.stage(),
        metric: if kind == ActionKind::ReviewCost && !signals.sales_goal {
            Some(Metric::Cpl)
        } else {
            kind.metric()
        },
        review_on,
        alternatives,
        evidence,
        decisive,
        formats,
        remaining_budget: signals.remaining_budget,
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FunnelMeasurement {
    pub metric: Metric,
    pub value: Decimal,
    pub unit: crate::forecasting_adjusted::Unit,
    pub period: crate::report_page_facts::ReportFactPeriod,
    pub checked_at: chrono::DateTime<chrono::Utc>,
    pub previous_period: Option<crate::report_page_facts::ReportFactPeriod>,
    pub previous: Option<Decimal>,
    pub indirect: bool,
}

pub fn funnel_measurements(
    samples: &[&crate::report_page_facts::FactSample],
    period: crate::report_page_facts::ReportFactPeriod,
) -> Vec<FunnelMeasurement> {
    use crate::{
        forecasting_adjusted::funnel_unit, forecasting_baseline,
        report_page_facts::ReportFactSource,
    };
    let direct = samples
        .iter()
        .copied()
        .filter(|row| {
            row.scope.source == ReportFactSource::Direct
                && row.period == period
                && row.complete_through >= period.end
        })
        .max_by_key(|row| (row.checked_at, row.report_id));
    let Some(direct) = direct else {
        return Vec::new();
    };
    let values = |direct: &crate::report_page_facts::FactSample| {
        let exact = samples
            .iter()
            .copied()
            .filter(|row| {
                row.period == direct.period
                    && row.report_id.is_some()
                    && row.report_id == direct.report_id
            })
            .cloned()
            .collect();
        forecasting_baseline::select(direct.period, exact).before
    };
    let before = samples
        .iter()
        .copied()
        .filter(|row| {
            row.scope.source == ReportFactSource::Direct
                && row.period.end < period.start
                && row.complete_through >= row.period.end
                && row.period.end - row.period.start == period.end - period.start
                && direct.basis.is_some()
                && row.basis == direct.basis
        })
        .max_by_key(|row| (row.period.end, row.checked_at, row.report_id));
    let current = values(direct);
    let previous = before.map(values);
    let business_checked_at = samples
        .iter()
        .copied()
        .filter(|row| {
            row.scope.source == ReportFactSource::Business
                && row.period == direct.period
                && row.report_id.is_some()
                && row.report_id == direct.report_id
        })
        .map(|row| row.checked_at)
        .max()
        .unwrap_or(direct.checked_at);

    Stage::ALL
        .into_iter()
        .flat_map(|stage| stage.metrics())
        .filter_map(|&metric| {
            Some(FunnelMeasurement {
                metric,
                value: Decimal::try_from(current.funnel(metric)?)
                    .ok()?
                    .round_dp(2)
                    .normalize(),
                unit: funnel_unit(metric),
                period,
                checked_at: if matches!(
                    metric,
                    Metric::Leads | Metric::Sales | Metric::Cpa | Metric::Cpl | Metric::ClickToLead
                ) {
                    direct.checked_at.max(business_checked_at)
                } else {
                    direct.checked_at
                },
                previous_period: before.map(|row| row.period),
                previous: previous
                    .and_then(|values| Decimal::try_from(values.funnel(metric)?).ok())
                    .map(|value| value.round_dp(2).normalize()),
                indirect: matches!(
                    metric,
                    Metric::Impressions | Metric::Clicks | Metric::Ctr | Metric::ClickToLead
                ),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn funnel_observations_reuse_complete_scoped_reports_and_preserve_unknowns() {
        use crate::{
            evaluation_tools::Tool,
            report_page_facts::{
                FactBasis, FactSample, ReportFactMetric as FactMetric, ReportFactPeriod,
                ReportFactScope, ReportFactSource,
            },
        };
        use std::collections::BTreeMap;
        use uuid::Uuid;
        let day = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let range = |start, end| ReportFactPeriod {
            start: day(start),
            end: day(end),
        };
        let report = |id, source, period: ReportFactPeriod, metrics| FactSample {
            scope: ReportFactScope {
                product_id: Some(Uuid::from_u128(1)),
                page_key: "product:goat".into(),
                page_name: "Коза".into(),
                page_url: "https://shop.example/koza".into(),
                source,
                tool: Tool::YandexSearch,
                source_id: "campaign".into(),
                campaign_id: Some("45".into()),
                account: Some("shop".into()),
            },
            report_id: Some(Uuid::from_u128(id)),
            period,
            complete_through: period.end,
            checked_at: chrono::DateTime::from_timestamp(0, 0).unwrap(),
            source_detail: "Gate 4".into(),
            currency: "RUB".into(),
            basis: Some(FactBasis::default()),
            metrics,
        };
        let paid = |id, period, spend: i64| {
            report(
                id,
                ReportFactSource::Direct,
                period,
                BTreeMap::from([
                    (FactMetric::AdImpressions, 100.into()),
                    (FactMetric::PaidClicks, 10.into()),
                    (FactMetric::AdSpend, spend.into()),
                ]),
            )
        };
        let business = |id, period, leads: i64, orders: i64| {
            report(
                id,
                ReportFactSource::Business,
                period,
                BTreeMap::from([
                    (FactMetric::QualifiedLeads, leads.into()),
                    (FactMetric::PaidOrders, orders.into()),
                ]),
            )
        };
        let samples = [
            paid(1, range(1, 7), 100),
            business(1, range(1, 7), 4, 1),
            paid(2, range(8, 14), 100),
            business(2, range(8, 14), 5, 2),
            business(999, range(8, 14), 500, 400),
        ];
        let measured = funnel_measurements(&samples.iter().collect::<Vec<_>>(), range(8, 14));
        let row = |metric| measured.iter().find(|row| row.metric == metric).unwrap();
        assert_eq!(row(Metric::Leads).value, Decimal::from(5));
        assert_eq!(row(Metric::Leads).previous, Some(4.into()));
        assert_eq!(row(Metric::Cpl).value, Decimal::from(20));
        assert_eq!(row(Metric::Sales).value, Decimal::from(2));
        assert_eq!(row(Metric::Cpa).value, Decimal::from(50));
        assert!(row(Metric::Clicks).indirect);
        assert!(measured.iter().all(|row| row.metric != Metric::RepeatSales));
    }

    #[test]
    fn identical_measured_gap_uses_distinct_context_and_does_not_invent_effect() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 8).unwrap();
        let base = ActionSignals {
            goal: true,
            period: true,
            selected: true,
            actual: Some(5.into()),
            gap: Some(10.into()),
            projected: Some(15.into()),
            impressions: Some(100.into()),
            clicks: Some(20.into()),
            leads: Some(5.into()),
            days_left: Some(7),
            remaining_budget: Some(200.into()),
            ..ActionSignals::default()
        };
        let row = |kind, certainty| ActionEvidence {
            kind,
            certainty,
            source: EvidenceSource::PublishedPage,
            items: vec!["Expected".into(), "Observed".into()],
            checked_on: Some(today),
            scheduled_on: None,
            field: Some("condition:delivery".into()),
            section: Some("delivery".into()),
            group_id: None,
            observation: None,
        };
        for (kind, action) in [
            (EvidenceKind::DeliveryMismatch, ActionKind::ReviewDelivery),
            (EvidenceKind::ContentMismatch, ActionKind::ReviewPageContent),
            (
                EvidenceKind::SearchGroupChanged,
                ActionKind::ReviewSearchGroup,
            ),
            (
                EvidenceKind::SearchDemandOutsideGroup,
                ActionKind::ReviewSearchDemand,
            ),
            (EvidenceKind::ToolUnavailable, ActionKind::ReviewTool),
        ] {
            let choice = choose(&base, vec![row(kind, ActionCertainty::Confirmed)], today);
            assert_eq!(choice.kind, action);
            assert_eq!(choice.decisive, Some(0));
            assert_eq!(choice.evidence[0].kind, kind);
            assert_eq!(choice.remaining_budget, Some(200.into()));
            let adjust = choice
                .alternatives
                .iter()
                .find(|row| row.kind == ActionAlternative::Adjust)
                .unwrap();
            assert!(adjust.selected);
            assert_eq!(adjust.projected_result, None);
            assert_eq!(adjust.additional_ad_spend, None);
            assert_eq!(adjust.profit_change, None);
        }
        let unavailable = choose(
            &ActionSignals {
                goal: false,
                period: false,
                selected: false,
                actual: None,
                projected: None,
                ..base
            },
            vec![row(
                EvidenceKind::ToolUnavailable,
                ActionCertainty::Confirmed,
            )],
            today,
        );
        assert_eq!(unavailable.kind, ActionKind::ReviewTool);
        assert_eq!(unavailable.decisive, Some(0));
        assert!(
            unavailable
                .alternatives
                .iter()
                .all(|option| option.projected_result.is_none())
        );
        let review_on = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        let lifecycle = choose(
            &ActionSignals {
                gap: Some(0.into()),
                lifecycle_followup_on: Some(review_on),
                ..base
            },
            vec![row(
                EvidenceKind::LifecycleFollowup,
                ActionCertainty::Confirmed,
            )],
            today,
        );
        assert_eq!(lifecycle.kind, ActionKind::ReviewLifecycle);
        assert_eq!(lifecycle.review_on, review_on);
        assert_eq!(lifecycle.decisive, Some(0));
        assert!(
            lifecycle
                .alternatives
                .iter()
                .all(|option| option.review_on == review_on)
        );
        assert!(
            lifecycle
                .alternatives
                .iter()
                .any(|option| option.selected && option.kind == ActionAlternative::Adjust)
        );
        let demand = row(
            EvidenceKind::InformationalDemand,
            ActionCertainty::Confirmed,
        );
        let video = choose(
            &base,
            vec![
                demand.clone(),
                row(EvidenceKind::VideoAvailable, ActionCertainty::Confirmed),
            ],
            today,
        );
        assert_eq!(video.kind, ActionKind::PrepareVideo);
        assert!(video.formats.iter().any(|format| format.row == crate::content_plan::Row::ShortVideo && format.selected));
        let photos = row(EvidenceKind::PhotosAvailable, ActionCertainty::Confirmed);
        let choice = choose(&base, vec![demand.clone(), photos.clone()], today);
        assert_eq!(choice.kind, ActionKind::PrepareCarousel);
        assert_eq!(choice.formats.iter().filter(|row| row.selected).count(), 1);
        let mut disabled = row(EvidenceKind::FormatUnavailable, ActionCertainty::Confirmed);
        disabled.field = Some(crate::content_plan::Row::Carousel.key().to_owned());
        let blocked = choose(&base, vec![demand.clone(), photos.clone(), disabled], today);
        assert_eq!(blocked.kind, ActionKind::ReviewSearchDemand);
        let carousel = blocked
            .formats
            .iter()
            .find(|row| row.row == crate::content_plan::Row::Carousel)
            .unwrap();
        assert_eq!(carousel.available_resource, Some(false));
        assert_eq!(carousel.reason, ActionReason::ToolUnavailable);

        assert_eq!(
            choose(
                &base,
                vec![
                    demand,
                    row(EvidenceKind::PhotosAvailable, ActionCertainty::Unknown)
                ],
                today
            )
            .kind,
            ActionKind::ReviewSearchDemand
        );
        assert_eq!(
            choose(
                &ActionSignals {
                    actual: None,
                    ..base
                },
                vec![photos.clone()],
                today
            )
            .kind,
            ActionKind::VerifyFact
        );
        assert_eq!(
            choose(
                &ActionSignals {
                    economics_over_limit: true,
                    ..base
                },
                vec![photos],
                today
            )
            .kind,
            ActionKind::ReviewCost
        );
        assert_eq!(
            choose(
                &base,
                vec![row(
                    EvidenceKind::DeliveryMismatch,
                    ActionCertainty::Hypothesis
                )],
                today
            )
            .kind,
            ActionKind::CheckCause
        );
    }

    #[test]
    fn ready_formats_follow_confirmed_calendar_difference_or_request_comparison() {
        use crate::content_plan::Row;
        let day = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let signals = ActionSignals {
            goal: true,
            period: true,
            selected: true,
            actual: Some(5.into()),
            gap: Some(10.into()),
            projected: Some(14.into()),
            impressions: Some(100.into()),
            clicks: Some(20.into()),
            leads: Some(5.into()),
            days_left: Some(7),
            period_end: Some(day(15)),
            ..ActionSignals::default()
        };
        let row = |kind| ActionEvidence {
            kind,
            source: EvidenceSource::Media,
            certainty: ActionCertainty::Confirmed,
            items: Vec::new(),
            checked_on: None,
            scheduled_on: None,
            field: None,
            section: None,
            group_id: None,
            observation: None,
        };
        let base = vec![
            row(EvidenceKind::InformationalDemand),
            row(EvidenceKind::PhotosAvailable),
            row(EvidenceKind::ArticleAvailable),
            row(EvidenceKind::VideoAvailable),
        ];
        let schedule = |format: Row, date| {
            let mut item = row(EvidenceKind::FormatScheduled);
            item.source = EvidenceSource::Material;
            item.section = Some(format.key().to_owned());
            item.scheduled_on = Some(day(date));
            item
        };
        for (first, action) in [
            (Row::Article, ActionKind::PrepareArticle),
            (Row::ShortVideo, ActionKind::PrepareVideo),
            (Row::Carousel, ActionKind::PrepareCarousel),
        ] {
            let mut evidence = base.clone();
            for format in [Row::Carousel, Row::Article, Row::ShortVideo] {
                evidence.push(schedule(format, if format == first { 9 } else { 12 }));
            }
            let choice = choose(&signals, evidence, day(8));
            assert_eq!(choice.kind, action);
            let selected = choice.formats.iter().find(|row| row.selected).unwrap();
            assert_eq!(selected.row, first);
            assert_eq!(selected.reason, ActionReason::EarlierPlannedPublication);
            assert_eq!(selected.certainty, ActionCertainty::Hypothesis);
            assert_eq!(choice.decisive, selected.evidence);
            assert!(
                choice
                    .formats
                    .iter()
                    .filter(|row| !row.selected)
                    .all(|row| row.reason == ActionReason::LaterPlannedPublication)
            );
        }
        let unknown = choose(&signals, base.clone(), day(8));
        assert_eq!(unknown.kind, ActionKind::CompareFormats);
        assert!(
            unknown
                .formats
                .iter()
                .all(|row| !row.selected && row.reason == ActionReason::CompareFormatEvidence)
        );
        let mut tied = base.clone();
        tied.extend([
            schedule(Row::Carousel, 9),
            schedule(Row::Article, 9),
            schedule(Row::ShortVideo, 9),
        ]);
        assert_eq!(
            choose(&signals, tied, day(8)).kind,
            ActionKind::CompareFormats
        );
        let mut outside = base;
        outside.extend([
            schedule(Row::Carousel, 17),
            schedule(Row::Article, 18),
            schedule(Row::ShortVideo, 19),
        ]);
        let choice = choose(&signals, outside, day(8));
        assert_eq!(choice.kind, ActionKind::CompareFormats);
        assert!(
            choice
                .formats
                .iter()
                .all(|row| row.reason == ActionReason::PublicationOutsidePeriod)
        );
    }

    #[test]
    fn one_gap_selects_distinct_confirmed_checks_and_never_treats_unknown_as_zero() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 8).unwrap();
        let base = ActionSignals {
            goal: true,
            period: true,
            selected: true,
            actual: Some(5.into()),
            gap: Some(10.into()),
            days_left: Some(7),
            ..ActionSignals::default()
        };
        let exposure = choose(
            &ActionSignals {
                impressions: Some(0.into()),
                ..base
            },
            Vec::new(),
            today,
        );
        assert_eq!(exposure.kind, ActionKind::CheckExposure);
        let ad = choose(
            &ActionSignals {
                impressions: Some(100.into()),
                clicks: Some(0.into()),
                ..base
            },
            Vec::new(),
            today,
        );
        assert_eq!(ad.kind, ActionKind::CheckAd);
        let landing = choose(
            &ActionSignals {
                clicks: Some(30.into()),
                leads: Some(0.into()),
                ..base
            },
            Vec::new(),
            today,
        );
        assert_eq!(landing.kind, ActionKind::CheckLanding);
        let unknown = choose(&base, Vec::new(), today);
        assert_eq!(unknown.kind, ActionKind::CheckCause);
        let expensive = choose(
            &ActionSignals {
                economics_over_limit: true,
                ..base
            },
            Vec::new(),
            today,
        );
        assert_eq!(expensive.kind, ActionKind::ReviewCost);
        assert_eq!(expensive.metric, Some(Metric::Cpl));
        let market = choose(
            &ActionSignals {
                bottleneck: Some(ForecastBottleneck::Market),
                ..base
            },
            Vec::new(),
            today,
        );
        assert_eq!(market.kind, ActionKind::ReviewMarket);
        let costly_market = choose(
            &ActionSignals {
                bottleneck: Some(ForecastBottleneck::Market),
                economics_over_limit: true,
                ..base
            },
            Vec::new(),
            today,
        );
        assert_eq!(costly_market.kind, ActionKind::ReviewCost);

        let missing = choose(
            &ActionSignals {
                actual: None,
                ..base
            },
            Vec::new(),
            today,
        );
        assert_eq!(missing.kind, ActionKind::VerifyFact);
        let ahead = choose(
            &ActionSignals {
                gap: Some(Decimal::ZERO),
                ..base
            },
            Vec::new(),
            today,
        );
        assert_eq!(ahead.kind, ActionKind::Observe);
    }
}

//! Final recommendations for the active placement and campaign selection.

use std::time::Duration;

use guru_contracts::{BlockStatus, EvalDecisionRow, EvaluationTool, Uuid};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::analysis_blocks::Data;
use super::analysis_table::{analysis_table, period};
use super::decision_model::{DecisionSummary, summary};
use super::format::fmt;
use super::links::{report_fact_hash, report_history_id};
use crate::features::navigator::open_target::{id_selector, reveal_target};
use crate::features::starting_point::company::pill_classes;
use crate::i18n::{t, ta};

const PATH: &str = "evaluation.blocks.decision";

pub(super) fn decision_rows(
    data: Data,
    tool: EvaluationTool,
    campaign: Option<Signal<Option<Uuid>>>,
) -> Memo<Vec<EvalDecisionRow>> {
    Memo::new(move |_| {
        let campaign = campaign
            .and_then(|selected| selected.get())
            .map(|id| id.to_string());
        data.with(|data| {
            data.iter()
                .flat_map(|data| &data.decisions)
                .filter(|row| {
                    row.placement == tool
                        && campaign.as_ref().is_none_or(|id| *id == row.campaign_id)
                })
                .cloned()
                .collect()
        })
    })
}

#[component]
pub(super) fn DecisionStatus(rows: Memo<Vec<EvalDecisionRow>>) -> impl IntoView {
    move || {
        let (status, label) = match rows
            .with(|rows| summary(rows.iter().map(|row| (row.recommendation, row.review))))
        {
            DecisionSummary::Empty => (BlockStatus::NotStarted, t(&format!("{PATH}.status.empty"))),
            DecisionSummary::Incomplete => (
                BlockStatus::InProgress,
                t(&format!("{PATH}.status.incomplete")),
            ),
            DecisionSummary::Review { pending, total } => (
                BlockStatus::Problem,
                ta(
                    &format!("{PATH}.status.review"),
                    &[
                        ("pending", &pending.to_string()),
                        ("total", &total.to_string()),
                    ],
                ),
            ),
            DecisionSummary::Ready => (BlockStatus::Ready, t("startingPoint.status.ready")),
        };
        view! { <span role="status" class=format!("rounded-full border px-2 py-0.5 text-xs font-medium {}", pill_classes(status))>{label}</span> }
    }
}

#[component]
pub(super) fn DecisionBody(
    rows: Memo<Vec<EvalDecisionRow>>,
    product: Option<Uuid>,
    tool: EvaluationTool,
) -> impl IntoView {
    move || {
        rows.with(|rows| {
        let rows = rows.iter().map(|row| {
            let recommendation = t(&format!("{PATH}.recommendations.{}", row.recommendation.as_str()));
            let review = row.review.map(|reason| t(&format!("{PATH}.reasons.{}", reason.as_str())));
            let source = row.report_id.zip(review.as_ref()).map(|(report, _)| {
                let history = id_selector(&report_history_id(tool, product, report));
                let target = if tool == EvaluationTool::YandexSearch {
                    format!("[data-search-history='{report}'][data-search-campaign='{}'], {history}", row.campaign_id)
                } else {
                    history
                };
                let parent = id_selector(&report_fact_hash(tool, product));
                view! {
                    <button type="button" class="self-start text-xs text-brand underline underline-offset-2"
                        on:click=move |_| reveal_target(target.clone(), Some(parent.clone()), Duration::from_secs(5))>
                        {t(&format!("{PATH}.source"))}
                    </button>
                }
            });
            vec![
                row.campaign.clone().into_any(),
                period(Some(row.period_start), Some(row.period_end)).into_any(),
                fmt(row.spend.as_deref()).into_any(), fmt(row.cpa.as_deref()).into_any(),
                view! {
                    <div class="flex flex-col gap-1">
                        <span class="font-medium">{recommendation}</span>
                        {review.map(|reason| view! { <span class="text-ink-muted">{reason}</span> })}
                        {source}
                    </div>
                }.into_any(),
            ]
        }).collect();
        analysis_table(PATH, "columns", "empty", rows)
    })
    }
}

#[component]
pub(super) fn SearchDecision(
    rows: Memo<Vec<EvalDecisionRow>>,
    product: Option<Uuid>,
) -> impl IntoView {
    view! {
        <Disclosure preference="analysis:decision" class_name="rounded-lg border border-line" attr:data-evaluation-block="decision">
            <summary class="flex cursor-pointer flex-wrap items-center gap-2 px-4 py-3 text-sm font-medium">
                {t(&format!("{PATH}.title"))}<DecisionStatus rows />
            </summary>
            <div class="border-t border-line p-3"><DecisionBody rows product tool=EvaluationTool::YandexSearch /></div>
        </Disclosure>
    }
}

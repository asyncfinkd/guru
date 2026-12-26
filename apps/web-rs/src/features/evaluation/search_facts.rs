//! The selected Direct conversion goal and image-gallery evidence for Search.

use guru_contracts::{EvalObservationView, EvaluationDataView, EvaluationTool, Uuid};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::format::{fmt, fmt_date, fmt_digits};
use super::import_history::direct_goal_history;
use super::plan_fact::direct_goal_facts;
use crate::i18n::{t, ta};

#[component]
pub fn SearchDirectGoals(
    data: Memo<Option<EvaluationDataView>>,
    campaign: Memo<Option<Uuid>>,
) -> impl IntoView {
    move || {
        let campaign = campaign.get();
        let campaign_id = campaign.map(|id| id.to_string()).unwrap_or_default();
        data.with(|data| data.as_ref().map(|data| {
            let facts = data.tools.iter().find(|state| state.tool == EvaluationTool::YandexSearch)
                .into_iter().flat_map(|state| &state.observations)
                .filter(|item| item.direct_api == Some(true) && campaign.is_none_or(|id| item.campaign_id == id))
                .map(|item| direct_goal_facts(item, true)).collect_view();
            let history = data.history.iter().filter(|item| item.tool == Some(EvaluationTool::YandexSearch)
                && item.direct_goals.iter().any(|goal| campaign_id.is_empty() || goal.selection.registry_campaign == campaign_id))
                .take(12).filter_map(|item| direct_goal_history(item, &campaign_id)).collect::<Vec<_>>();
            view! {
                {facts}
                {(!history.is_empty()).then(|| view! {
                    <Disclosure preference="evaluation-search:direct-goals" class_name="rounded-lg border border-line">
                        <summary class="cursor-pointer px-3 py-2 text-sm font-medium">{t("evaluation.directGoal.historyTitle")}</summary>
                        <div class="flex flex-col gap-2 border-t border-line p-3">{history}</div>
                    </Disclosure>
                })}
            }
        }))
    }
}

#[component]
pub fn SearchGalleryFacts(
    data: Memo<Option<EvaluationDataView>>,
    campaign: Memo<Option<Uuid>>,
) -> impl IntoView {
    let search = Memo::new(move |_| {
        data.with(|data| {
            data.as_ref()?
                .tools
                .iter()
                .find(|state| state.tool == EvaluationTool::YandexSearch)
                .cloned()
        })
    });
    let observations = Memo::new(move |_| {
        let campaign = campaign.get();
        search.with(|search| {
            search
                .iter()
                .flat_map(|state| &state.observations)
                .filter(|item| campaign.is_none_or(|id| item.campaign_id == id))
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    view! {
        <Show when=move || search.with(Option::is_some)>
            <Disclosure preference="evaluation-search:gallery" class_name="rounded-lg border border-line">
                <summary class="cursor-pointer px-3 py-2 text-sm font-medium">{t("evaluation.directGallery.title")}</summary>
                <Show when=move || observations.with(Vec::is_empty)>
                    <p class="border-t border-line p-3 text-xs text-ink-muted">{t("evaluation.directGallery.unavailable")}</p>
                </Show>
                <ul class="flex flex-col gap-2 border-t border-line p-3 text-xs">
                    {move || observations.with(|observations| observations.iter().map(gallery_row).collect_view())}
                </ul>
            </Disclosure>
        </Show>
    }
}

fn gallery_row(row: &EvalObservationView) -> impl IntoView + use<> {
    let result = row.direct_gallery.as_ref().map_or_else(
        || t("evaluation.directGallery.unavailable"),
        |fact| {
            ta(
                "evaluation.directGallery.metrics",
                &[
                    (
                        "impressions",
                        &fmt_digits(Some(&fact.impressions.to_string()), 0),
                    ),
                    ("clicks", &fmt_digits(Some(&fact.clicks.to_string()), 0)),
                    ("spend", &fmt(Some(&fact.spend))),
                    ("currency", &row.currency),
                ],
            )
        },
    );
    view! {
        <li>
            <p class="font-medium">{row.campaign.clone()}{" · "}{row.external_id.clone()}</p>
            <p class="text-ink-muted">{fmt_date(Some(row.period_start))}{" — "}{fmt_date(Some(row.period_end))}</p>
            <p>{result}</p>
        </li>
    }
}

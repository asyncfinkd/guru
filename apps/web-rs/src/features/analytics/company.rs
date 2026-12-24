//! Gate 1 «Компания», the group «Спрос и аудитория». Port of the company part
//! of `gate1-page.tsx`: the company foundation, «Спрос · Компания», market
//! assessment, the comparison, the audience and lifecycle research.

use guru_contracts::Uuid;
use leptos::prelude::*;

use super::company_comparison::CompanyComparisonBlock;
use super::company_demand::CompanyDemandBlock;
use super::lifecycle_research::LifecycleResearchBlock;
use super::market_assessment::MarketAssessmentBlock;
use super::target_audience::AudienceCard;
use crate::features::gates::WorkflowGroup;
use crate::features::starting_point::company::{CompanyFoundationPanel, LazyDetails, StatusPill};
use crate::i18n::t;
use crate::queries::use_api_queries;

#[component]
pub fn CompanyDemandGroup(project: Uuid) -> impl IntoView {
    // «Без оценки релевантности» opens the comparison's unrated phrases.
    let unrated = RwSignal::new(0_u32);
    view! {
        <WorkflowGroup title=t("gates.workflow.demand") scope="company" label_id="gate1-workflow-company-demand">
            <CompanyFoundationPanel project />
            <DemandBlock project on_unrated=Callback::new(move |()| unrated.update(|request| *request += 1)) />
            <MarketAssessmentBlock project product=None />
            <CompanyComparisonBlock project unrated />
            <AudienceCard project />
            <LifecycleResearchBlock project product=None />
        </WorkflowGroup>
    }
}

#[component]
fn DemandBlock(project: Uuid, on_unrated: Callback<()>) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let demand = queries
        .company_demand
        .observe(move || cache.project_key(Some(project)));
    let comparison = queries
        .company_comparison
        .observe(move || cache.project_key(Some(project)));
    let progress = Memo::new(move |_| demand.data().map(|d| d.progress));
    let status = Memo::new(move |_| demand.data().map(|d| d.status));
    let failed = Memo::new(move |_| comparison.error().is_some());
    let unrated = Memo::new(move |_| {
        comparison.data().filter(|_| !failed.get()).map(|c| {
            c.phrases
                .iter()
                .filter(|phrase| phrase.relevance.is_none())
                .count()
        })
    });
    let has_unrated = Memo::new(move |_| unrated.get().is_some());
    let has_status = Memo::new(move |_| status.get().is_some());
    let label = || t("analytics.demand.unrated");
    let summary = ViewFn::from(move || {
        view! {
            <summary class="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
                <span class="flex flex-col">
                    <span class="text-sm font-medium">{t("analytics.blocks.company-demand")}</span>
                    {move || progress.get().map(|progress| view! { <small class="text-xs text-ink-muted">{progress}</small> })}
                    {move || has_unrated.get().then(|| view! {
                        <button type="button"
                            class="self-start text-left text-xs text-ink-muted underline underline-offset-2 hover:text-ink"
                            on:click=move |event| {
                                event.prevent_default();
                                on_unrated.run(());
                            }>
                            {label}" · "{move || unrated.get()}
                        </button>
                    })}
                    {move || failed.get().then(|| view! {
                        <small class="text-xs text-ink-muted">{label}" · "{t("analytics.demand.noRelevanceData")}</small>
                    })}
                </span>
                {move || has_status.get().then(|| view! {
                    <StatusPill status=Signal::derive(move || status.get().unwrap_or(guru_contracts::BlockStatus::NotStarted)) />
                })}
            </summary>
        }
    });
    view! {
        <LazyDetails id="analytics-company-demand" storage_key=format!("{project}:analytics:company-demand")
            class_name="rounded-xl border border-line bg-surface" body_class="border-t border-line px-5 py-4" summary>
            <CompanyDemandBlock project />
        </LazyDetails>
    }
    .into_any()
}

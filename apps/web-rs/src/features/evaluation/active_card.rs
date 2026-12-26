//! The card of the active tool. Port of `active-card.tsx`.

use guru_contracts::{EvalExactDirectReport, EvaluationTool};
use guru_ui::Alert;
use leptos::prelude::*;

use super::analysis_blocks::AnalysisBlocks;
use super::approved::ApprovedComparisons;
use super::business_workspace::rsya_business_blocks;
use super::ecommerce_facts::EcommerceEvidence;
use super::export_guide::Place;
use super::guide_panel::GuidePanel;
use super::import_flow::Shown;
use super::import_history::{ExtraImport, LastLoad, ToolHistory, ToolImport};
use super::landing_facts::MetrikaLandingFacts;
use super::plan_fact::{CompareSection, FactCard, PlanSection};
use super::tool_groups::Tools;
use super::webmaster_facts::WebmasterLandingFacts;
use crate::features::analytics::customer_lifecycle::LifecycleSummary;
use crate::features::starting_point::company::error_message;
use crate::i18n::{t, ta};
use crate::queries::use_api_queries;

#[component]
pub fn ActiveCard(
    tools: Tools,
    tool: EvaluationTool,
    place: Place,
    #[prop(optional)] exact: Option<EvalExactDirectReport>,
) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    // Like React, the card shows no error of this read.
    let data = queries
        .evaluation_data
        .observe(move || cache.company_product_key(Some(tools.project), tools.product));
    let data = Memo::new(move |_| data.data());
    let state = Memo::new(move |_| {
        data.with(|data| {
            data.as_ref()?
                .tools
                .iter()
                .find(|state| state.tool == tool)
                .cloned()
        })
    });
    let metrika = Memo::new(move |_| {
        if tool == EvaluationTool::YandexMetrika {
            data.with(|data| {
                data.as_ref()
                    .map(|data| data.metrika_landings.clone())
                    .unwrap_or_default()
            })
        } else {
            Vec::new()
        }
    });
    let webmaster = Memo::new(move |_| {
        if tool == EvaluationTool::YandexOrganic {
            data.with(|data| {
                data.as_ref()
                    .map(|data| data.webmaster_landings.clone())
                    .unwrap_or_default()
            })
        } else {
            Vec::new()
        }
    });
    let period = Memo::new(move |_| {
        let key = format!("product:{}", tools.product?);
        metrika.with(|pages| {
            let fact = pages.iter().find(|page| page.key == key)?.fact.as_ref()?;
            Some((fact.start, fact.end))
        })
    });
    let shown = Shown {
        project: tools.project,
        product: tools.product,
        selected: tools.selected,
    };
    let sources = Memo::new(move |_| {
        tools.catalog.with(|catalog| {
            let sources = catalog.gate3_sources.iter();
            let own = sources.filter(|own| own.tool == tool);
            own.map(|own| own.source).collect::<Vec<_>>()
        })
    });
    let body = if tool == EvaluationTool::YandexRsya {
        let exact = StoredValue::new(exact.clone());
        rsya_business_blocks(
            tools.project,
            tools.product,
            data,
            Signal::derive(move || exact.get_value()),
        )
    } else {
        Callback::new(|_| None)
    };
    if exact.is_some() {
        return view! {
            <AnalysisBlocks project=tools.project product=tools.product tool catalog=tools.catalog data exact=true body />
        }.into_any();
    }
    view! {
        <section class="flex flex-col gap-3">
            <GuidePanel tool place scope=tools.guide_scope() />
            <ToolImport shown tool />
            <LastLoad data tool />
            <ExtraImport shown data />
            <ToolHistory product=tools.product data tool />
            <For each=move || sources.get() key=|source| *source let:source>
                <p class="text-xs">{
                    let name = |field: &str| t(&format!("implementation.tools.items.{}.{field}", source.as_str()));
                    ta("evaluation.active.gate3Source", &[("title", &name("title")), ("service", &name("service"))])
                }</p>
            </For>
            <AnalysisBlocks project=tools.project product=tools.product tool catalog=tools.catalog data body=body />
        </section>
        <section class="flex flex-col gap-3">
            <h4 class="text-sm font-semibold">{t("evaluation.active.facts.title")}</h4>
            {move || {
                let pages = metrika.get();
                (!pages.is_empty()).then(|| view! { <MetrikaLandingFacts pages /> })
            }}
            {tools.product.filter(|_| tool == EvaluationTool::YandexMetrika).map(|product| view! {
                <EcommerceEvidence project=tools.project product period />
            })}
            {(tool == EvaluationTool::YandexMetrika).then(|| view! {
                <LifecycleSummary project=tools.project product=tools.product />
            })}
            {move || {
                let pages = webmaster.get();
                (!pages.is_empty()).then(|| view! { <WebmasterLandingFacts project=tools.project pages /> })
            }}
            {move || state.with(|state| state.iter().flat_map(|state| &state.observations).cloned()
                .map(|observation| view! { <FactCard o=observation tool /> }).collect_view())}
            <Show when=move || metrika.with(Vec::is_empty) && webmaster.with(Vec::is_empty) && state.with(|state| state.as_ref().is_none_or(|state| state.observations.is_empty()))>
                <p class="text-xs text-ink-muted">{t("evaluation.active.facts.empty")}</p>
            </Show>
        </section>
        <section class="flex flex-col gap-3">
            <h4 class="text-sm font-semibold">{t("evaluation.active.plan.title")}</h4>
            {(tool == EvaluationTool::YandexRsya).then(|| view! {
                <ApprovedComparisons project=tools.project product=tools.product placement=tool link=true />
            })}
            <PlanSection project=tools.project product=tools.product tool data state />
        </section>
        <section class="flex flex-col gap-3">
            <h4 class="text-sm font-semibold">{t("evaluation.active.compare.title")}</h4>
            {(tool == EvaluationTool::YandexRsya).then(|| view! {
                <ApprovedComparisons project=tools.project product=tools.product placement=tool />
            })}
            <CompareSection state />
        </section>
        <section class="flex flex-col gap-3">
            <AiButton />
        </section>
    }
    .into_any()
}

/// Disabled in React too: GURU has no AI features here.
#[component]
fn AiButton() -> impl IntoView {
    let disabled = t("evaluation.ai.disabled");
    view! {
        <span class="flex flex-col gap-1" data-evaluation-ai="true">
            <button type="button" disabled title=disabled.clone()
                class="self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50">
                {t("evaluation.ai.button")}
            </button>
            <small class="text-xs text-ink-muted">{disabled}</small>
        </span>
    }
}

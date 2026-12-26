//! The card of the active tool. Port of `active-card.tsx`; the analysis
//! sections and the facts are not ported yet.

use guru_contracts::EvaluationTool;
use guru_ui::Alert;
use leptos::prelude::*;

use super::export_guide::Place;
use super::guide_panel::GuidePanel;
use super::import_flow::Shown;
use super::import_history::{ExtraImport, LastLoad, ToolHistory, ToolImport};
use super::tool_groups::Tools;
use crate::features::starting_point::company::error_message;
use crate::i18n::{t, ta};
use crate::queries::use_api_queries;

#[component]
pub fn ActiveCard(tools: Tools, tool: EvaluationTool, place: Place) -> impl IntoView {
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

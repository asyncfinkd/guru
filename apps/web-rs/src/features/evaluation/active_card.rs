//! The card of the active tool. Port of `active-card.tsx`; the imports, the
//! analysis sections and the facts are not ported yet.

use guru_contracts::EvaluationTool;
use leptos::prelude::*;

use super::export_guide::Place;
use super::guide_panel::GuidePanel;
use super::tool_groups::Tools;
use crate::i18n::{t, ta};

#[component]
pub fn ActiveCard(tools: Tools, tool: EvaluationTool, place: Place) -> impl IntoView {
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

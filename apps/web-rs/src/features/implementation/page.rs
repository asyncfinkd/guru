//! The Gate 3 page: the company section and the section of the selected
//! product. Port of `gate3-page.tsx`.

use guru_contracts::{BlockStatus, GateDefinition, PlanPriority, Product, Uuid};
use leptos::prelude::*;

use super::calendar::MarketingCalendarBlock;
use super::message::{MessageBlock, Scope};
use super::plan::ContentPlanBlock;
use super::visualization::VisualizationBlock;
use crate::features::gates::{GateHeader, WorkflowGroup};
use crate::features::product_picker::ui::ProductPicker;
use crate::i18n::t;
use crate::queries::use_api_queries;

#[component]
fn SectionHeading(title: &'static str, lead: &'static str) -> impl IntoView {
    view! {
        <div class="mb-4">
            <h2 class="text-lg font-semibold">{t(title)}</h2>
            <p class="mt-1 text-sm text-ink-muted">{t(lead)}</p>
        </div>
    }
}

#[component]
pub fn ImplementationGate(gate: GateDefinition, project: Uuid) -> impl IntoView {
    let key = use_api_queries()
        .ok()
        .and_then(|queries| queries.cache.project_key(Some(project)));
    let company = Scope {
        project,
        product: None,
    };
    // «Приоритеты продвижения» of the plan and its visualization.
    let priority = RwSignal::new(PlanPriority::Base);
    view! {
        <div class="flex flex-col gap-10">
            <GateHeader gate project />
            <section>
                <SectionHeading title="implementation.company" lead="implementation.companyLead" />
                <WorkflowGroup title=t("gates.workflow.contentLaunch") scope="company"
                    label_id="gate3-workflow-company">
                    <MessageBlock scope=company />
                    <ContentPlanBlock scope=company priority />
                    <VisualizationBlock scope=company priority />
                </WorkflowGroup>
            </section>
            <section>
                <SectionHeading title="implementation.product" lead="implementation.productLead" />
                {key.map(|key| view! {
                    <ProductPicker project=key
                        readiness=Callback::new(|_| BlockStatus::NotStarted)
                        suffix=Callback::new(|_| String::new())
                        children=Callback::new(move |(selected, _)| product_blocks(project, selected)) />
                })}
            </section>
            <MarketingCalendarBlock project />
        </div>
    }
}

fn product_blocks(project: Uuid, selected: Signal<Option<Product>>) -> AnyView {
    let product = Memo::new(move |_| selected.with(|product| product.as_ref().map(|p| p.id)));
    // Another product starts new forms, as React's `key`.
    view! {
        <For each=move || product.get() key=|product| *product let:product>{
            let priority = RwSignal::new(PlanPriority::Base);
            view! {
            <div class="mt-2 min-w-0">
                <WorkflowGroup title=t("gates.workflow.contentLaunch") scope="product"
                    label_id="gate3-workflow-product">
                    <MessageBlock scope=Scope { project, product: Some(product) } />
                    <ContentPlanBlock scope=Scope { project, product: Some(product) } priority />
                    <VisualizationBlock scope=Scope { project, product: Some(product) } priority />
                </WorkflowGroup>
            </div>
            }
        }</For>
    }
    .into_any()
}

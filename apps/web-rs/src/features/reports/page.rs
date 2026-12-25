//! The Gate 6 page: the company's report and the same report for the selected
//! product. Port of `gate6-page.tsx`.

use guru_contracts::{BlockStatus, GateDefinition, Product, Uuid};
use leptos::prelude::*;

use super::baseline::ReportBaselineBlock;
use super::sections::ReportSections;
use crate::features::gates::{GateHeader, WorkflowGroup};
use crate::features::product_picker::ui::ProductPicker;
use crate::i18n::t;
use crate::queries::use_api_queries;

#[component]
pub fn ReportsGate(gate: GateDefinition, project: Uuid) -> impl IntoView {
    let key = use_api_queries()
        .ok()
        .and_then(|queries| queries.cache.project_key(Some(project)));
    let gate_label = format!("{}. {}", gate.display_number, gate.title);
    let label = StoredValue::new(gate_label.clone());
    view! {
        <div class="flex flex-col gap-10">
            <GateHeader gate project />
            <section class="flex flex-col gap-4">
                <h2 class="text-lg font-semibold">{t("reports.company")}</h2>
                <WorkflowGroup title=t("gates.workflow.reportBaseline") scope="company"
                    label_id="gate6-baseline-company">
                    <ReportBaselineBlock project product=None />
                </WorkflowGroup>
                <ReportSections project product=None gate_label />
            </section>
            <section class="flex flex-col gap-4">
                <h2 class="text-lg font-semibold">{t("reports.product")}</h2>
                {key.map(|key| view! {
                    <ProductPicker project=key
                        readiness=Callback::new(|_| BlockStatus::NotStarted)
                        suffix=Callback::new(|_| String::new())
                        children=Callback::new(move |(selected, _)| product_report(project, selected, label)) />
                })}
            </section>
        </div>
    }
}

fn product_report(
    project: Uuid,
    selected: Signal<Option<Product>>,
    gate_label: StoredValue<String>,
) -> AnyView {
    let product = Memo::new(move |_| selected.with(|product| product.as_ref().map(|p| p.id)));
    // Another product starts a new report, as React's `key`.
    view! {
        <For each=move || product.get() key=|product| *product let:product>
            <div class="mt-2 flex flex-col gap-4">
                <WorkflowGroup title=t("gates.workflow.reportBaseline") scope="product"
                    label_id="gate6-baseline-product">
                    <ReportBaselineBlock project product=Some(product) />
                </WorkflowGroup>
                <ReportSections project product=Some(product) gate_label=gate_label.get_value() />
            </div>
        </For>
        {move || product.get().is_none().then(|| view! {
            <p class="text-sm text-ink-muted">{t("reports.pickProduct")}</p>
        })}
    }
    .into_any()
}

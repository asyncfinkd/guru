//! The Gate 5 page: «Объект анализа» and the forecast of the company or one
//! product. Port of `gate5-page.tsx`.

use std::time::Duration;

use guru_contracts::{Catalog, GateDefinition, Product, ProductSelection, Uuid};
use guru_ui::{
    Alert, Disclosure, DisclosureScope, Skeleton, disclosure_preference, use_controlled_select,
};
use leptos::{ev, html, prelude::*};
use leptos_router::hooks::use_location;

use super::command::CompanyCommand;
use super::funnel::CompanyFunnel;
use super::history::ForecastHistory;
use super::learning::LearningLoop;
use super::market_boundary::MarketForecastBoundary;
use super::overview::ForecastOverview;
use super::sources::ForecastSources;
use crate::features::gates::{GateExports, WorkflowGroup};
use crate::features::navigator::open_target::{
    PRODUCT_SELECTION_EVENT, peek_navigator_forecast_product, take_navigator_forecast_product,
};
use crate::features::starting_point::company::error_message;
use crate::forms::product_selection::use_selection_mutations;
use crate::i18n::{Options, t, translate};
use crate::queries::use_api_queries;
use crate::routes::sidebar_anchors::{StepAnchor, reveal};

/// «Объект анализа»: the company, or one product with its name for the texts.
#[derive(Clone, Copy)]
pub struct ForecastScope {
    pub project: Uuid,
    pub product: Option<Uuid>,
    pub name: Memo<Option<String>>,
}

/// The products by their primary category, those without one last.
pub(crate) fn groups(catalog: &Catalog, rest: String) -> Vec<(String, Vec<Product>)> {
    let of = |category: Option<Uuid>| {
        let own = |product: &&Product| product.primary_category_id == category;
        catalog.products.iter().filter(own).cloned().collect()
    };
    let named = catalog
        .categories
        .iter()
        .map(|category| (category.name.clone(), of(Some(category.id))));
    named
        .chain([(rest, of(None))])
        .filter(|(_, products): &(String, Vec<Product>)| !products.is_empty())
        .collect()
}

#[component]
pub fn ForecastingGate(gate: GateDefinition, project: Uuid) -> impl IntoView {
    let (queries, mutations) = match (use_api_queries(), use_selection_mutations()) {
        (Ok(queries), Ok(mutations)) => (queries, mutations),
        _ => return view! { <Alert>{t("errors.generic")}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let catalog = queries
        .catalog
        .observe(move || cache.project_key(Some(project)));
    let remembered = disclosure_preference::<Option<String>>(Some("forecast-object"));
    let targeted = RwSignal::new(peek_navigator_forecast_product());
    take_navigator_forecast_product();
    // The navigator opens a product step of Gate 5 while the page is shown.
    let taken = window_event_listener(
        ev::Custom::<web_sys::Event>::new(PRODUCT_SELECTION_EVENT),
        {
            move |_| {
                if let Some(id) = take_navigator_forecast_product() {
                    targeted.set(Some(id));
                }
            }
        },
    );
    on_cleanup(move || taken.remove());

    let product = Memo::new({
        let remembered = remembered.clone();
        move |_| {
            let id = targeted
                .get()
                .map(|id| id.to_string())
                .or_else(|| remembered.get().flatten())?;
            let products = catalog.data()?.products;
            products
                .into_iter()
                .find(|product| product.id.to_string() == id)
        }
    });
    let object = Memo::new(move |_| product.with(|product| product.as_ref().map(|p| p.id)));
    let name = Memo::new(move |_| product.with(|product| product.as_ref().map(|p| p.name.clone())));
    let failure = Memo::new(move |_| catalog.failure());
    let pending = Memo::new(move |_| catalog.is_pending());

    let hash = use_location().hash;
    Effect::new(move |_| {
        object.track();
        let hash = hash.with(|hash| hash.trim_start_matches('#').to_owned());
        if !hash.is_empty() && !pending.get() {
            reveal(StepAnchor::new(&hash), Duration::from_secs(5));
        }
    });

    let choose = move |value: String| {
        let next = catalog.data().and_then(|catalog| {
            let mut products = catalog.products.into_iter();
            products.find(|product| product.id.to_string() == value)
        });
        targeted.set(None);
        remembered.set(next.as_ref().map(|product| product.id.to_string()));
        // The product is also the shared selection of the other gates, so
        // «Источник» opens its blocks.
        if let (Some(next), Some(key)) = (next, cache.project_key(Some(project))) {
            let category = next.primary_category_id;
            drop(mutations.save(
                key,
                ProductSelection {
                    category_id: category,
                    uncategorized: category.is_none(),
                    product_id: Some(next.id),
                },
            ));
        }
    };
    let options = Memo::new(move |_| {
        let rest = t("startingPoint.catalog.noCategory");
        catalog
            .data()
            .map(|catalog| groups(&catalog, rest))
            .unwrap_or_default()
    });
    let select = NodeRef::<html::Select>::new();
    let selected = move || object.get().map(|id| id.to_string()).unwrap_or_default();
    use_controlled_select(select, selected.into());
    let number = translate(
        "gates.number",
        Options {
            args: &[("n", &gate.display_number.to_string())],
            ..Default::default()
        },
    );
    let title = gate.title.clone();
    let gate = StoredValue::new(gate);
    view! {
        <div class="flex min-w-0 flex-col gap-4">
            <header class="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <p class="text-sm font-medium text-ink-muted">{number}</p>
                    <h1 class="mt-1 text-xl font-semibold sm:text-2xl">{title}</h1>
                </div>
                <label class="flex flex-col gap-1 text-sm">
                    <span class="text-ink-muted">{t("forecasting.scope.label")}</span>
                    <select node_ref=select aria-label=t("forecasting.scope.label")
                        class="rounded-lg border border-line bg-surface px-3 py-2 text-sm"
                        disabled=move || catalog.data().is_none()
                        on:change=move |event| choose(event_target_value(&event))>
                        <option value="">{t("forecasting.company")}</option>
                        {move || options.get().into_iter().map(|(name, products)| view! {
                            <optgroup label=name>
                                {products.into_iter().map(|product| view! {
                                    <option value=product.id.to_string()>{product.name}</option>
                                }).collect_view()}
                            </optgroup>
                        }).collect_view()}
                    </select>
                </label>
            </header>
            {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <Show when=move || !pending.get() fallback=|| view! { <Skeleton class_name="h-48" /> }>
                // Another object starts new forms, as React's `key`.
                <For each=move || [object.get()] key=|product| *product let:product>
                    <ObjectSection gate=gate.get_value() scope=ForecastScope { project, product, name } />
                </For>
            </Show>
        </div>
    }
    .into_any()
}

const PANEL: &str = "rounded-xl border border-line bg-surface";
const SUMMARY: &str = "cursor-pointer px-4 py-3 text-sm font-semibold";

#[component]
fn ObjectSection(gate: GateDefinition, scope: ForecastScope) -> impl IntoView {
    let level = if scope.product.is_some() {
        "product"
    } else {
        "company"
    };
    let preferences = scope.product.map(|id| format!("product:{id}"));
    view! {
        <DisclosureScope name=preferences.unwrap_or_default()>
            <section class="flex min-w-0 flex-col gap-3">
                <ForecastOverview scope />
                <GateExports gate project=scope.project />
                <WorkflowGroup title=t("gates.workflow.forecastInputs") scope=level
                    label_id="gate5-workflow-inputs">
                    <Disclosure id="forecast-details-inputs" scope_children=false class_name=PANEL>
                        <summary class=SUMMARY>{t("forecasting.command")}</summary>
                        <div class="border-t border-line">
                            <CompanyCommand scope />
                            <MarketForecastBoundary scope />
                        </div>
                    </Disclosure>
                    <Disclosure id="forecast-details-funnel" scope_children=false class_name=PANEL>
                        <summary class=SUMMARY>{t("forecasting.funnel.title")}</summary>
                        <div class="border-t border-line p-3">
                            <CompanyFunnel scope />
                        </div>
                    </Disclosure>
                </WorkflowGroup>
                <WorkflowGroup title=t("gates.workflow.forecastDecisions") scope=level
                    label_id="gate5-workflow-decisions">
                    <Disclosure id="forecast-details-decisions" scope_children=false class_name=PANEL>
                        <summary class=SUMMARY>{t("forecasting.overview.history")}</summary>
                        <div class="flex min-w-0 flex-col gap-3 border-t border-line p-3">
                            <LearningLoop scope />
                            <ForecastHistory scope />
                            <ForecastSources scope />
                        </div>
                    </Disclosure>
                </WorkflowGroup>
            </section>
        </DisclosureScope>
    }
}

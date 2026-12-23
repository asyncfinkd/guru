//! The Gate 0 page: header with exports and progress, the company section and
//! the product section. Port of `Gate0Page` and `ProductSection` in
//! `gate0-page.tsx`.

use guru_contracts::{BlockStatus, GateDefinition, Product, StartingPointStatus, Uuid};
use guru_ui::{Alert, Skeleton};
use leptos::prelude::*;

use super::company::{
    Block, CompanyBlocksSkeleton, CompanyGroups, SectionHeader, error_message, ta,
};
use super::foundation::ProductFoundationPanel;
use super::product::ProductBlock;
use super::product_goal::ProductGoalSection;
use crate::features::gates::{GateHeader, WorkflowGroup};
use crate::features::product_picker::ui::{PickerSkeleton, ProductPicker};
use crate::i18n::t;
use crate::queries::use_api_queries;

fn tg(key: &str) -> String {
    t(&format!("startingPoint.gate.{key}"))
}

#[component]
pub fn StartingPointPage(gate: GateDefinition, project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let status = queries
        .starting_point_status
        .observe(move || cache.project_key(Some(project)));
    let failed = Memo::new(move |_| status.error().is_some());
    let loaded = Memo::new(move |_| status.data().is_some());
    let content = move || {
        view! {
            <section>
                <SectionHeader title=tg("company") lead=tg("companyLead") />
                <CompanyBlocksSkeleton />
            </section>
            <section>
                <SectionHeader title=tg("product") lead=tg("productLead") />
                <PickerSkeleton />
            </section>
        }
    };
    (move || {
        if failed.get() {
            return view! { <Alert>{move || status.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
                .into_any();
        }
        view! {
            <div class="flex flex-col gap-10">
                <GateHeader gate=gate.clone() project>
                    {move || if loaded.get() {
                        view! { <p class="mt-2 text-sm text-ink-muted">{move || status.data().map(|data| progress(&data))}</p> }.into_any()
                    } else {
                        view! { <Skeleton class_name="mt-2 h-5 w-72" /> }.into_any()
                    }}
                </GateHeader>
                {move || if loaded.get() {
                    let data = Memo::new(move |previous: Option<&StartingPointStatus>| {
                        status.data().or_else(|| previous.cloned()).expect("mounted with data")
                    });
                    view! { <CompanyGroups project data /> <ProductSection project data /> }.into_any()
                } else {
                    content().into_any()
                }}
            </div>
        }
        .into_any()
    })
    .into_any()
}

fn progress(status: &StartingPointStatus) -> String {
    let blocks = status.blocks.iter().filter(|block| block.counted).count();
    ta(
        "startingPoint.gate.progress",
        &[
            ("blocks", &blocks.to_string()),
            ("progress", &status.progress.to_string()),
        ],
    )
}

fn status_of(status: &StartingPointStatus, product: Uuid) -> BlockStatus {
    status
        .products
        .iter()
        .find(|s| s.product_id == product)
        .map_or(BlockStatus::NotStarted, |s| s.status)
}

#[component]
fn ProductSection(project: Uuid, data: Memo<StartingPointStatus>) -> impl IntoView {
    let Some(key) = use_api_queries()
        .ok()
        .and_then(|queries| queries.cache.project_key(Some(project)))
    else {
        return ().into_any();
    };
    let has_block = Memo::new(move |_| data.with(|d| d.blocks.iter().any(|b| b.key == "product")));
    let readiness =
        Callback::new(move |product: Product| data.with(|data| status_of(data, product.id)));
    let suffix = Callback::new(move |product: Product| match readiness.run(product) {
        BlockStatus::Ready => tg("productReady"),
        BlockStatus::InProgress => t("startingPoint.status.in_progress"),
        _ => t("startingPoint.status.not_started"),
    });
    let children = Callback::new(
        move |(selected, products): (Signal<Option<Product>>, Signal<Vec<Product>>)| {
            // The picker renders this anew for every product.
            let product = selected.with_untracked(|p| p.as_ref().map(|p| p.id));
            view! { <ProductContent project product selected products data /> }.into_any()
        },
    );
    (move || {
        has_block.get().then(|| {
            view! {
                <section>
                    <SectionHeader title=tg("product") lead=tg("productLead") />
                    <ProductPicker project=key readiness suffix children />
                </section>
            }
        })
    })
    .into_any()
}

#[component]
fn ProductContent(
    project: Uuid,
    product: Option<Uuid>,
    selected: Signal<Option<Product>>,
    products: Signal<Vec<Product>>,
    data: Memo<StartingPointStatus>,
) -> impl IntoView {
    let status = Signal::derive(move || {
        product.map_or(BlockStatus::NotStarted, |id| {
            data.with(|data| status_of(data, id))
        })
    });
    let name = Memo::new(move |previous: Option<&String>| {
        selected
            .with(|p| p.as_ref().map(|p| p.name.clone()))
            .or_else(|| previous.cloned())
            .unwrap_or_default()
    });
    let no_products = Memo::new(move |_| products.with(Vec::is_empty));
    view! {
        <div class="mt-2 flex min-w-0 flex-col gap-4">
            <WorkflowGroup title=t("gates.workflow.baseline") scope="product" label_id="gate0-workflow-product-baseline">
                <Block key="product" project status>
                    {move || match product {
                        Some(product) => view! { <ProductBlock project product name=name.into() /> }.into_any(),
                        None => view! {
                            <p class="text-sm text-ink-muted">
                                {move || if no_products.get() { tg("addProductFirst") } else { tg("pickProductFirst") }}
                            </p>
                        }.into_any(),
                    }}
                </Block>
                {product.map(|product| view! { <ProductGoalSection project product /> })}
            </WorkflowGroup>
            {product.map(|product| view! {
                <WorkflowGroup title=t("gates.workflow.audienceOffer") scope="product" label_id="gate0-workflow-product-audienceOffer">
                    <ProductFoundationPanel project product />
                </WorkflowGroup>
            })}
        </div>
    }
}

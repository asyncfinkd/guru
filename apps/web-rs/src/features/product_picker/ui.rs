use guru_contracts::{BlockStatus, Catalog, GateSlug, Product, ProductSelection, Uuid};
use guru_ui::{Alert, Card, DisclosureScope, SelectField, Skeleton};
use leptos::prelude::*;

use super::{
    CategoryChoice, ProductFilter, category_options, category_products, choose_category,
    product_choice, product_hint, resolve_category,
};
use crate::{
    forms::product_selection::use_selection_mutations,
    i18n::{Options, t, translate},
    queries::{GateProductReadinessKey, ProjectKey, use_api_queries},
};

fn gate(key: &str) -> String {
    t(&format!("startingPoint.gate.{key}"))
}

fn counts(key: &str, count: usize) -> String {
    translate(
        &format!("startingPoint.gate.{key}"),
        Options {
            count: Some(count as f64),
            ..Default::default()
        },
    )
}

fn category_name(catalog: &Catalog, choice: CategoryChoice) -> String {
    match choice {
        CategoryChoice::Uncategorized => t("startingPoint.catalog.noCategory"),
        CategoryChoice::Category(id) => catalog
            .categories
            .iter()
            .find(|category| category.id == id)
            .map(|category| category.name.clone())
            .unwrap_or_default(),
    }
}

type Readiness = Callback<Product, Option<BlockStatus>>;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct ReadinessCounts {
    ready: usize,
    unfilled: usize,
    known: usize,
}

fn readiness_counts(products: &[Product], readiness: Option<Readiness>) -> ReadinessCounts {
    let Some(readiness) = readiness else {
        return ReadinessCounts::default();
    };
    let mut counts = ReadinessCounts::default();
    for product in products {
        let status = readiness.run(product.clone());
        counts.ready += usize::from(ProductFilter::Filled.matches(status));
        counts.unfilled += usize::from(ProductFilter::NotFilled.matches(status));
        counts.known += usize::from(status.is_some());
    }
    counts
}

fn readiness_suffix(status: Option<BlockStatus>) -> String {
    match status {
        Some(BlockStatus::Ready) => gate("productReady"),
        Some(BlockStatus::NotStarted) => gate("productMissing"),
        Some(BlockStatus::InProgress) => t("startingPoint.status.in_progress"),
        Some(BlockStatus::Problem) => t("startingPoint.status.problem"),
        Some(BlockStatus::NotRequired) => t("startingPoint.status.not_required"),
        None => gate("readinessUnknown"),
    }
}

/// Renders the gate content for the selected product and the full catalog.
pub type PickerChildren = Callback<(Signal<Option<Product>>, Signal<Vec<Product>>), AnyView>;

/// `ProductPickerSkeleton`, also shown while the gate itself loads.
#[component]
pub fn PickerSkeleton() -> impl IntoView {
    view! {
        <div role="status" aria-busy="true" aria-label=gate("loading") class="flex flex-col gap-4 rounded-xl border border-line bg-surface p-5">
            { (0..2).map(|_| view! {
                <div class="flex flex-col gap-1.5 ">
                    <Skeleton class_name="h-4 w-32" />
                    <Skeleton class_name="h-10 rounded-lg" />
                    <Skeleton class_name="h-3 w-3/4" />
                </div>
            }).collect_view() }
        </div>
    }
}

#[component]
pub fn GateProductPicker(
    project: ProjectKey,
    gate: GateSlug,
    children: PickerChildren,
) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return view! { <Alert>{t("errors.generic")}</Alert> }.into_any();
    };
    let statuses = queries.gate_product_readiness.observe(move || {
        queries
            .cache
            .is_current(project.session.epoch)
            .then_some(GateProductReadinessKey {
                scope: project,
                params: gate,
            })
    });
    let by_product = Memo::new(move |_| {
        if statuses.error().is_some() {
            return std::collections::HashMap::new();
        }
        statuses
            .data()
            .unwrap_or_default()
            .into_iter()
            .map(|entry| (entry.product_id, entry.status))
            .collect::<std::collections::HashMap<_, _>>()
    });
    let readiness = Callback::new(move |product: Product| {
        by_product.with(|entries| entries.get(&product.id).copied().flatten())
    });
    view! { <ProductPicker project readiness children /> }.into_any()
}

/// The selected product and catalog remain reactive even if a filter hides the
/// current selection. Each gate supplies its own readiness and option suffix.
#[component]
pub fn ProductPicker(
    project: ProjectKey,
    #[prop(optional)] readiness: Option<Readiness>,
    #[prop(optional)] suffix: Option<Callback<Product, String>>,
    children: PickerChildren,
    #[prop(optional)] hide_selection_path: bool,
) -> impl IntoView {
    let (api, mutations) = match (use_api_queries(), use_selection_mutations()) {
        (Ok(api), Ok(mutations)) => (api, mutations),
        _ => return view! { <Alert>{t("errors.generic")}</Alert> }.into_any(),
    };
    let cache = api.cache;
    let catalog = api
        .catalog
        .observe(move || cache.is_current(project.session.epoch).then_some(project));
    let saved = api
        .selection
        .observe(move || cache.is_current(project.session.epoch).then_some(project));
    let latest = StoredValue::new_local(mutations.latest(project));
    let selection = Signal::derive(move || {
        latest
            .with_value(|value| value.get())
            .or_else(|| saved.data())
    });
    let ready = Memo::new(move |_| {
        catalog.data().is_some() && (selection.get().is_some() || !saved.is_loading())
    });
    view! {
        <Show when=move || catalog.error().is_none() fallback=move || view! {
            <Alert>{move || catalog.error().and_then(|error| error.body().map(|body| body.error.message.clone())).unwrap_or_else(|| t("errors.generic"))}</Alert>
        }>
            <Show when=move || ready.get() fallback=|| view! { <PickerSkeleton/> }>
                <PickerContent project catalog=Signal::derive(move || catalog.data().unwrap_or(Catalog { categories: vec![], products: vec![] })) selection readiness suffix children hide_selection_path />
            </Show>
        </Show>
    }.into_any()
}

#[component]
fn PickerContent(
    project: ProjectKey,
    catalog: Signal<Catalog>,
    selection: Signal<Option<ProductSelection>>,
    readiness: Option<Readiness>,
    suffix: Option<Callback<Product, String>>,
    children: PickerChildren,
    #[prop(optional)] hide_selection_path: bool,
) -> impl IntoView {
    let mutations =
        StoredValue::new_local(use_selection_mutations().expect("picker mutation context"));
    let filter = RwSignal::new(ProductFilter::All);
    let category = Memo::new(move |_| resolve_category(&catalog.get(), selection.get().as_ref()));
    let in_category = Memo::new(move |_| {
        category
            .get()
            .map(|choice| {
                category_products(&catalog.get(), choice)
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    });
    let selected_id =
        Memo::new(move |_| selection.get().and_then(|selection| selection.product_id));
    let selected = Memo::new(move |_| {
        in_category
            .get()
            .into_iter()
            .find(|product| Some(product.id) == selected_id.get())
    });
    let total = Memo::new(move |_| in_category.with(Vec::len));
    let counts_for_category =
        Memo::new(move |_| in_category.with(|products| readiness_counts(products, readiness)));
    let has_filters = move || {
        readiness.is_some()
            && (counts_for_category.get().known > 0
                || (suffix.is_some() && category.get().is_none()))
    };
    let filtered = Memo::new(move |_| {
        let active = if has_filters() {
            filter.get()
        } else {
            ProductFilter::All
        };
        in_category
            .get()
            .into_iter()
            .filter(|product| active.matches(readiness.and_then(|get| get.run(product.clone()))))
            .collect::<Vec<_>>()
    });
    let change_category = Callback::new(move |value: String| {
        filter.set(ProductFilter::All);
        let choice = choose_category(&catalog.get_untracked(), CategoryChoice::from_value(&value));
        // Queue the save synchronously. The result is
        // reflected through the shared selection state.
        mutations.with_value(|mutations| drop(mutations.save(project, choice)));
    });
    let change_product = Callback::new(move |value: String| {
        let choice = product_choice(category.get_untracked(), value.parse::<Uuid>().ok());
        // Queue the save synchronously. The result is
        // reflected through the shared selection state.
        mutations.with_value(|mutations| drop(mutations.save(project, choice)));
    });
    let products = Signal::derive(move || catalog.get().products);
    let selected: Signal<Option<Product>> = Signal::from(selected);
    let scope = Memo::new(move |_| {
        selected
            .get()
            .map(|product| format!("product:{}", product.id))
    });
    view! {
        <Card class_name="flex flex-col gap-4 p-5">
            <div>
                <SelectField label=gate("pickCategory") value=move || category.get().map(CategoryChoice::value).unwrap_or_else(|| "__none".into()) on_change=change_category>
                    <option value="__none">{move || if category_options(&catalog.get()).is_empty() { gate("createCategoryFirst") } else { gate("chooseCategory") }}</option>
                    {move || {
                        let catalog = catalog.get();
                        category_options(&catalog).into_iter().map(|choice| {
                            let products = category_products(&catalog, choice).cloned().collect::<Vec<_>>();
                            let name = category_name(&catalog, choice);
                            let stats = readiness_counts(&products, readiness);
                            let total = products.len();
                            let label = if readiness.is_some() && stats.known == total {
                                translate("startingPoint.gate.categoryOption", Options { args: &[("name", &name), ("ready", &stats.ready.to_string()), ("total", &total.to_string())], ..Default::default() })
                            } else {
                                format!("{name} · {}", counts("productCount", total))
                            };
                            view! { <option value=choice.value()>{label}</option> }
                        }).collect_view()
                    }}
                </SelectField>
                <Show when=move || category.get().is_some()>
                    <p class="mt-2 text-xs text-ink-muted">{move || {
                        let total_count = total.get();
                        let stats = counts_for_category.get();
                        if readiness.is_some() && stats.known == total_count {
                            translate("startingPoint.gate.categorySummary", Options { args: &[("total", &total_count.to_string()), ("ready", &stats.ready.to_string()), ("left", &stats.unfilled.to_string())], ..Default::default() })
                        } else {
                            counts("productCount", total_count)
                        }
                    }}</p>
                </Show>
            </div>
            <SelectField label=gate("pickProduct") value=move || selected_id.get().map(|id| id.to_string()).unwrap_or_default() on_change=change_product attr:disabled=move || category.get().is_none()>
                <option value="">{move || gate(product_hint(category.get(), total.get(), filtered.get().len()))}</option>
                {move || filtered.get().into_iter().map(|product| {
                    let extra = match (suffix, readiness) {
                        (Some(label), _) => label.run(product.clone()),
                        (None, Some(status)) => readiness_suffix(status.run(product.clone())),
                        (None, None) => String::new(),
                    };
                    let label = if extra.is_empty() { product.name } else { format!("{} · {extra}", product.name) };
                    view! { <option value=product.id.to_string()>{label}</option> }
                }).collect_view()}
            </SelectField>
            <Show when=has_filters>
                <div class="flex flex-wrap gap-2" role="group" aria-label=gate("filterLabel")>
                {[(ProductFilter::All, "all"), (ProductFilter::Filled, "filled"), (ProductFilter::NotFilled, "notFilled")].into_iter().map(|(choice, label)| view! {
                    <button type="button" aria-pressed=move || (filter.get() == choice).to_string() on:click=move |_| filter.set(choice) class="rounded-full border border-line px-3 py-1 text-xs text-ink-muted aria-pressed:border-brand aria-pressed:bg-brand-soft aria-pressed:text-brand">
                        {move || {
                            let readiness = counts_for_category.get();
                            counts(label, match choice { ProductFilter::All => total.get(), ProductFilter::Filled => readiness.ready, ProductFilter::NotFilled => readiness.unfilled })
                        }}
                    </button>
                }).collect_view()}
                </div>
            </Show>
            <Show when=move || !hide_selection_path && selected.get().is_some()>
                <p class="flex flex-wrap items-center gap-2 text-xs text-ink-muted">
                    <span>{gate("pathProject")}</span><span aria-hidden="true">"→"</span>
                    <span>{move || category.get().map(|choice| category_name(&catalog.get(), choice)).unwrap_or_default()}</span>
                    <span aria-hidden="true">"→"</span><strong class="text-ink">{move || selected.get().map(|product| product.name).unwrap_or_default()}</strong>
                </p>
            </Show>
        </Card>
        {move || {
            let name = scope.get().unwrap_or_default();
            view! { <DisclosureScope name=name>{children.run((selected, products))}</DisclosureScope> }
        }}
    }
}

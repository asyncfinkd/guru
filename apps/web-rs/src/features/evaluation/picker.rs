//! «Для какого продукта / услуги оцениваем трафик?». Port of
//! `evaluation-picker.tsx`: the choice is the project's shared selection.

use guru_contracts::{Catalog, Product, ProductSelection, Uuid};
use guru_ui::{Alert, DisclosureScope, SelectField, Skeleton};
use leptos::prelude::*;

use crate::features::forecasting::page::groups;
use crate::features::starting_point::company::error_message;
use crate::features::traffic::latest;
use crate::forms::product_selection::use_selection_mutations;
use crate::i18n::t;
use crate::queries::{QueryView, use_api_queries};

fn tp(key: &str) -> String {
    t(&format!("evaluation.picker.{key}"))
}

/// `children` shows the selected product; another one starts it anew.
#[component]
pub fn EvaluationPicker(
    project: Uuid,
    catalog: QueryView<Catalog>,
    #[prop(into)] selection: Signal<Option<ProductSelection>>,
    #[prop(into)] pending: Signal<bool>,
    target: Memo<Option<Uuid>>,
    on_choose: Callback<()>,
    children: Callback<Option<Memo<Product>>, AnyView>,
) -> impl IntoView {
    let failure = Memo::new(move |_| catalog.failure().map(|error| error_message(&error)));
    let known = Memo::new(move |_| catalog.data());
    let ready = Memo::new(move |_| known.with(Option::is_some) && !pending.get());
    move || match failure.get() {
        Some(message) => view! { <Alert>{message}</Alert> }.into_any(),
        None if !ready.get() => view! { <Skeleton class_name="h-16" /> }.into_any(),
        None => {
            let catalog = latest(move || known.get());
            view! { <Choice project catalog selection target on_choose children /> }.into_any()
        }
    }
}

#[component]
fn Choice(
    project: Uuid,
    catalog: Memo<Catalog>,
    selection: Signal<Option<ProductSelection>>,
    target: Memo<Option<Uuid>>,
    on_choose: Callback<()>,
    children: Callback<Option<Memo<Product>>, AnyView>,
) -> impl IntoView {
    let (queries, mutations) = match (use_api_queries(), use_selection_mutations()) {
        (Ok(queries), Ok(mutations)) => (queries, StoredValue::new_local(mutations)),
        _ => return view! { <Alert>{t("errors.generic")}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let options = Memo::new(move |_| catalog.with(|catalog| groups(catalog, tp("noCategory"))));
    let selected = Memo::new(move |_| {
        let id = target.get().or_else(|| selection.get()?.product_id)?;
        catalog.with(|catalog| catalog.products.iter().find(|own| own.id == id).cloned())
    });
    let id = Memo::new(move |_| selected.with(|own| own.as_ref().map(|own| own.id)));
    let choose = Callback::new(move |value: String| {
        on_choose.run(());
        let product = catalog.with_untracked(|catalog| {
            let mut products = catalog.products.iter();
            products.find(|own| own.id.to_string() == value).cloned()
        });
        let next = match product {
            Some(own) => ProductSelection {
                category_id: own.primary_category_id,
                uncategorized: own.primary_category_id.is_none(),
                product_id: Some(own.id),
            },
            None => {
                let last = selection.get_untracked();
                ProductSelection {
                    category_id: last.as_ref().and_then(|last| last.category_id),
                    uncategorized: last.is_some_and(|last| last.uncategorized),
                    product_id: None,
                }
            }
        };
        if let Some(key) = cache.project_key(Some(project)) {
            mutations.with_value(|mutations| drop(mutations.save(key, next)));
        }
    });
    view! {
        <SelectField label=tp("label") hint=tp("hint") on_change=choose
            value=move || id.get().map(|id| id.to_string()).unwrap_or_default()>
            <option value="">{tp("placeholder")}</option>
            {move || options.get().into_iter().map(|(name, products)| view! {
                <optgroup label=name>
                    {products.into_iter().map(|own| view! {
                        <option value=own.id.to_string()>{own.name}</option>
                    }).collect_view()}
                </optgroup>
            }).collect_view()}
        </SelectField>
        <For each=move || [id.get()] key=|id| *id let:id>
            <DisclosureScope name=id.map(|id| format!("product:{id}")).unwrap_or_default()>
                {children.run(id.map(|_| latest(move || selected.get())))}
            </DisclosureScope>
        </For>
    }
    .into_any()
}

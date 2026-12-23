//! Interim Gate 1 content for the Unit Economics calculator.
//!
//! The project shell (F05.2b3) supplies the header, sidebar, main column and
//! the `ProjectDisclosureScope` → pathname disclosure scopes. Until the rest of
//! the Gate 1 page (heading, product picker and other blocks) is ported, this
//! renders the page stack with `<ProductScope><UnitEconomicsBlock/></ProductScope>`
//! as its product child for the saved product selection.

use guru_contracts::Uuid;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::features::analytics::unit_economics::{ProductScope, UnitEconomicsBlock};
use crate::queries::use_api_queries;

#[component]
pub fn AnalyticsGate() -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let params = use_params_map();
    let project = Memo::new(move |_| {
        params
            .read()
            .get("projectId")
            .and_then(|id| id.parse::<Uuid>().ok())
    });
    let cache = queries.cache;
    let selection = queries
        .selection
        .observe(move || cache.project_key(project.get()));
    let product = Memo::new(move |_| selection.data().and_then(|s| s.product_id));
    view! {
        <div class="flex flex-col gap-10">
            <section>
                {move || project.get().zip(product.get()).map(|(project, product)| view! {
                    <ProductScope product>
                        <div class="mt-2 flex min-w-0 flex-col gap-4">
                            <UnitEconomicsBlock project product />
                        </div>
                    </ProductScope>
                })}
            </section>
        </div>
    }
    .into_any()
}

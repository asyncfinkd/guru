//! Interim Gate 1 content for the Unit Economics calculator.
//!
//! The project shell (F05.2b3) supplies the header, sidebar, main column and
//! the `ProjectDisclosureScope` → pathname disclosure scopes. The page
//! has its header; until the product picker and the other blocks are ported,
//! it renders `<ProductScope><UnitEconomicsBlock/></ProductScope>`
//! as its product child for the saved product selection.

use guru_contracts::{GateDefinition, Uuid};
use leptos::prelude::*;

use crate::features::analytics::unit_economics::{ProductScope, UnitEconomicsBlock};
use crate::features::gates::GateHeader;
use crate::queries::use_api_queries;

#[component]
pub fn AnalyticsGate(gate: GateDefinition, project: Uuid) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let selection = queries
        .selection
        .observe(move || cache.project_key(Some(project)));
    let product = Memo::new(move |_| selection.data().and_then(|s| s.product_id));
    view! {
        <div class="flex flex-col gap-10">
            <GateHeader gate project />
            <section>
                {move || product.get().map(|product| view! {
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

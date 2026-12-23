//! Interim Gate 1 product section mount for the Unit Economics calculator.
//!
//! F05.2b owns the project shell, header, sidebar, product picker and the rest
//! of the gate page. Until it lands, this frame reproduces only the geometry of
//! the React `ProjectLayout` main column and the disclosure scopes the block
//! depends on, so the calculator has the same width, storage keys and
//! behavior. Replace `AnalyticsGate` with the shell's gate page and keep
//! `UnitEconomicsBlock` (plus `ProductScope`) as its last product child.

use guru_contracts::Uuid;
use guru_ui::{DisclosureScope, ProjectDisclosureScope};
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_params_map};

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
    let user = Memo::new(move |_| cache.session_key().map(|s| s.user_id.to_string()));
    let pathname = use_location().pathname;
    (move || {
        let (Some(project), Some(user)) = (project.get(), user.get()) else {
            return ().into_any();
        };
        let path = pathname.get_untracked();
        view! {
            <ProjectDisclosureScope user_id=user project_id=project.to_string()>
                <div class="flex min-h-screen flex-col">
                    <div class="flex min-w-0 flex-1 flex-col lg:flex-row">
                        <aside class="min-w-0 shrink-0 border-b border-line bg-surface lg:w-72 lg:border-r lg:border-b-0"></aside>
                        <main class="min-w-0 flex-1 px-4 py-6 sm:px-6 lg:px-10 lg:py-8">
                            <DisclosureScope name=path>
                                <div class="flex flex-col gap-10">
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
                            </DisclosureScope>
                        </main>
                    </div>
                </div>
            </ProjectDisclosureScope>
        }
        .into_any()
    })
    .into_any()
}

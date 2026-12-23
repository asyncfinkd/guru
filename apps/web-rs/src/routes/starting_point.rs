//! Interim Gate 0 content: the company section (G00a).
//!
//! The project shell (F05.2b3) supplies the header, sidebar, main column and
//! the `ProjectDisclosureScope` → pathname disclosure scopes. Until the gate
//! header, exports and product section are ported (G00b), this renders the page
//! stack with `CompanySection` as its first section.

use guru_contracts::Uuid;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::features::starting_point::company::CompanySection;

#[component]
pub fn StartingPointGate() -> impl IntoView {
    let params = use_params_map();
    let project = Memo::new(move |_| {
        params
            .read()
            .get("projectId")
            .and_then(|id| id.parse::<Uuid>().ok())
    });
    view! {
        <div class="flex flex-col gap-10">
            {move || project.get().map(|project| view! { <CompanySection project /> })}
        </div>
    }
}

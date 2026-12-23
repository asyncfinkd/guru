//! Gate 0 content inside the project shell: the company and product sections.
//!
//! The project shell (F05.2b3) supplies the header, sidebar, main column and
//! the `ProjectDisclosureScope` → pathname disclosure scopes. The shared gate
//! header with exports and progress is F05.2b4.

use guru_contracts::Uuid;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::features::starting_point::gate::StartingPointPage;

#[component]
pub fn StartingPointGate() -> impl IntoView {
    let params = use_params_map();
    let project = Memo::new(move |_| {
        params
            .read()
            .get("projectId")
            .and_then(|id| id.parse::<Uuid>().ok())
    });
    move || {
        project
            .get()
            .map(|project| view! { <StartingPointPage project /> })
    }
}

//! Interim Gate 0 company mount (G00a).
//!
//! F05.2b owns the project shell, header, sidebar and the gate page with its
//! header and exports. Until it lands, this frame reproduces only the geometry
//! of the React `ProjectLayout` main column, its sticky sidebar scroller and
//! the disclosure scopes the company blocks depend on. Replace
//! `StartingPointGate` with the shell's gate page and keep `CompanySection` as
//! its first section.

use guru_contracts::Uuid;
use guru_ui::{DisclosureScope, ProjectDisclosureScope};
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_params_map};

use crate::features::starting_point::company::CompanySection;
use crate::queries::use_api_queries;

#[component]
pub fn StartingPointGate() -> impl IntoView {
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
                        // The React sidebar column is a sticky scroller from lg; Chromium
                        // composites the content beside it accordingly.
                        <aside class="min-w-0 shrink-0 border-b border-line bg-surface lg:w-72 lg:border-r lg:border-b-0">
                            <div class="hidden max-h-[50svh] overflow-y-auto px-4 py-4 lg:sticky lg:top-0 lg:block lg:max-h-screen lg:py-6"></div>
                        </aside>
                        <main class="min-w-0 flex-1 px-4 py-6 sm:px-6 lg:px-10 lg:py-8">
                            <DisclosureScope name=path>
                                <div class="flex flex-col gap-10">
                                    <CompanySection project />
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

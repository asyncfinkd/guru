//! Gate 0 page: the header with exports and progress, then `CompanySection`
//! (G00a). The product section follows in G00b2.

use guru_contracts::{GateDefinition, Uuid};
use guru_ui::Skeleton;
use leptos::prelude::*;

use crate::features::{gates::GateHeader, starting_point::company::CompanySection};
use crate::i18n::{Options, translate};
use crate::queries::use_api_queries;

#[component]
pub fn StartingPointGate(gate: GateDefinition, project: Uuid) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let status = queries
        .starting_point_status
        .observe(move || cache.project_key(Some(project)));
    // A status error replaces the whole page; `CompanySection` shows the alert.
    let failed = Memo::new(move |_| status.error().is_some());
    let progress = Memo::new(move |_| {
        status.data().map(|status| {
            let blocks = status.blocks.iter().filter(|block| block.counted).count();
            (blocks, status.progress)
        })
    });
    view! {
        <div class="flex flex-col gap-10">
            {move || (!failed.get()).then(|| view! {
                <GateHeader gate=gate.clone() project>
                    {move || match progress.get() {
                        Some((blocks, progress)) => view! {
                            <p class="mt-2 text-sm text-ink-muted">
                                {translate("startingPoint.gate.progress", Options { args: &[("blocks", &blocks.to_string()), ("progress", &progress.to_string())], ..Default::default() })}
                            </p>
                        }.into_any(),
                        None => view! { <Skeleton class_name="mt-2 h-5 w-72" /> }.into_any(),
                    }}
                </GateHeader>
            })}
            <CompanySection project />
        </div>
    }
    .into_any()
}

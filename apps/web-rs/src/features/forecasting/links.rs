//! Links to the sources of Gate 5. Port of `target-link.tsx` and
//! `priority-source-link.tsx`.

use guru_contracts::{GateSlug, Uuid};
use leptos::prelude::*;
use leptos_router::components::A;

use super::targets::Target;
use crate::features::navigator::open_target::{
    NavTarget, TargetPage, id_selector, use_open_target,
};

pub const LINK: &str = "text-sm font-medium text-brand underline-offset-2 hover:underline";

#[component]
pub fn TargetLink(
    project: Uuid,
    #[prop(into)] target: Signal<Target>,
    #[prop(into)] label: Signal<String>,
    #[prop(default = LINK)] class: &'static str,
) -> impl IntoView {
    view! {
        <A href=move || target.with(|target| target.href(project)) attr:class=class>
            {move || label.get()}
        </A>
    }
}

/// Gate 5 has its own object selector: a product's block opens with that
/// product selected.
#[component]
pub fn PrioritySourceLink(
    project: Uuid,
    product: Option<Uuid>,
    #[prop(into)] target: Signal<Target>,
    #[prop(into)] label: Signal<String>,
    #[prop(default = LINK)] class: &'static str,
) -> impl IntoView {
    let block = move |target: &Target| match target {
        Target::Gate(gate, Some(hash))
            if !matches!(gate, GateSlug::Forecasting | GateSlug::Evaluation) =>
        {
            product.map(|product| (product, *gate, hash.clone()))
        }
        _ => None,
    };
    let scoped = Memo::new(move |_| target.with(|target| block(target).is_some()));
    view! {
        <Show when=move || scoped.get()
            fallback=move || view! { <TargetLink project target label class /> }>
            {
                let open = use_open_target(project);
                view! {
                    <button type="button" class=class on:click=move |_| {
                        if let Some((product, gate, hash)) = target.with_untracked(block) {
                            open.run(NavTarget {
                                page: TargetPage::Gate(gate),
                                selector: id_selector(&hash),
                                hash: Some(hash),
                                parent: None,
                                product: Some(product),
                            });
                        }
                    }>{move || label.get()}</button>
                }
            }
        </Show>
    }
}

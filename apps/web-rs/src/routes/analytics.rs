//! Gate 1 «Аналитика» (React `features/analytics/gate1-page.tsx`).
//!
//! The header, both section headings, the product picker and Unit Economics are
//! in their final places. The demand groups and the company audit group have
//! their first blocks; the product audit group goes into the marked place below.

use guru_contracts::{BlockStatus, GateDefinition, Uuid};
use leptos::prelude::*;
use leptos_router::hooks::use_location;
use std::time::Duration;

use super::sidebar_anchors::{StepAnchor, reveal};
use crate::features::analytics::company::CompanyDemandGroup;
use crate::features::analytics::product::ProductDemandGroup;
use crate::features::analytics::site_audit::{CompanyAuditGroup, ProductAuditGroup};
use crate::features::analytics::unit_economics::UnitEconomicsBlock;
use crate::features::gates::{GateHeader, use_gate0_jump_fallback};
use crate::features::product_picker::ui::ProductPicker;
use crate::i18n::t;
use crate::queries::use_api_queries;

/// The block that a route fragment opens on this page.
fn hash_anchor(hash: &str) -> Option<StepAnchor> {
    let named = |prefix: &str| {
        hash.strip_prefix(prefix).is_some_and(|rest| {
            !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    };
    match hash {
        "product-card-price"
        | "product-card-description"
        | "product-card-result"
        | "product-card-conditions" => Some(StepAnchor::nested(hash, "product-card-block")),
        "site-audit" | "unit-economics-block" => Some(StepAnchor::new(hash)),
        _ if named("site-audit-") => Some(StepAnchor::nested(hash, "site-audit")),
        _ if named("market-assessment-") => Some(StepAnchor::new(hash)),
        _ => None,
    }
}

#[component]
fn SectionHeading(title: &'static str, lead: &'static str) -> impl IntoView {
    view! {
        <div class="mb-4">
            <h2 class="text-lg font-semibold">{t(title)}</h2>
            <p class="mt-1 text-sm text-ink-muted">{t(lead)}</p>
        </div>
    }
}

#[component]
pub fn AnalyticsGate(gate: GateDefinition, project: Uuid) -> impl IntoView {
    use_gate0_jump_fallback(project);
    let hash = use_location().hash;
    Effect::new(move |_| {
        if let Some(anchor) = hash.with(|hash| hash_anchor(hash.trim_start_matches('#'))) {
            reveal(anchor, Duration::from_secs(5));
        }
    });
    let key = use_api_queries()
        .ok()
        .and_then(|queries| queries.cache.project_key(Some(project)));
    view! {
        <div class="flex flex-col gap-10">
            <GateHeader gate project />
            <section>
                <SectionHeading title="analytics.gate.company" lead="analytics.gate.companyLead" />
                <div class="flex min-w-0 flex-col gap-4">
                    <CompanyDemandGroup project />
                    <CompanyAuditGroup project />
                </div>
            </section>
            <section>
                <SectionHeading title="analytics.gate.product" lead="analytics.gate.productLead" />
                {key.map(|key| view! {
                    <ProductPicker project=key
                        readiness=Callback::new(|_| BlockStatus::NotStarted)
                        suffix=Callback::new(|_| t("startingPoint.gate.productMissing"))
                        children=Callback::new(move |(selected, _): (Signal<Option<_>>, _)| {
                            product_blocks(project, selected)
                        }) />
                })}
            </section>
        </div>
    }
}

fn product_blocks(project: Uuid, selected: Signal<Option<guru_contracts::Product>>) -> AnyView {
    let product = Memo::new(move |_| selected.with(|product| product.as_ref().map(|p| p.id)));
    let name = Memo::new(move |previous: Option<&String>| {
        let name = selected.with(|product| product.as_ref().map(|p| p.name.clone()));
        name.or_else(|| previous.cloned()).unwrap_or_default()
    });
    // Another product starts new forms, as React's `key`. A closure would rebuild
    // the same elements and keep the texts of the previous one.
    view! {
        <For each=move || product.get() key=|product| *product let:product>
            <div class="mt-2 flex min-w-0 flex-col gap-4">
                <ProductDemandGroup project product />
                <ProductAuditGroup project product name=name.into() />
                <UnitEconomicsBlock project product />
            </div>
        </For>
    }
    .into_any()
}

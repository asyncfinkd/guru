//! Gate 1 «Продукт/Услуга», the group «Спрос и аудитория». Port of the product
//! part of `gate1-page.tsx`.

use guru_contracts::Uuid;
use leptos::prelude::*;

use super::lifecycle_research::LifecycleResearchBlock;
use super::market_assessment::MarketAssessmentBlock;
use super::product_comparison::ProductComparisonBlock;
use super::product_demand::ProductDemandBlock;
use crate::features::gates::WorkflowGroup;
use crate::features::starting_point::company::ProductFoundationPanel;
use crate::i18n::t;

#[component]
pub fn ProductDemandGroup(project: Uuid, product: Uuid) -> impl IntoView {
    view! {
        <WorkflowGroup title=t("gates.workflow.demand") scope="product" label_id="gate1-workflow-product-demand">
            <ProductFoundationPanel project product />
            <ProductDemandBlock project product />
            <MarketAssessmentBlock project product=Some(product) />
            <LifecycleResearchBlock project product=Some(product) />
            <ProductComparisonBlock project product />
        </WorkflowGroup>
    }
}

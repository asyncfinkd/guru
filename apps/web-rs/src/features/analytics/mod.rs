#[cfg(target_arch = "wasm32")]
pub mod company;
#[cfg(target_arch = "wasm32")]
mod company_comparison;
#[cfg(target_arch = "wasm32")]
mod company_demand;
pub mod comparison_view;
#[cfg(target_arch = "wasm32")]
pub mod customer_lifecycle;
#[cfg(target_arch = "wasm32")]
mod demand_sort;
pub mod demand_view;
#[cfg(target_arch = "wasm32")]
mod keyed_rows;
#[cfg(target_arch = "wasm32")]
mod lifecycle_research;
#[cfg(target_arch = "wasm32")]
mod market_assessment;
#[cfg(target_arch = "wasm32")]
pub mod product;
pub mod site_audit;
#[cfg(target_arch = "wasm32")]
pub mod unit_economics;
pub mod unit_economics_fields;
pub mod unit_economics_view;
#[cfg(target_arch = "wasm32")]
mod wordstat_frequency;

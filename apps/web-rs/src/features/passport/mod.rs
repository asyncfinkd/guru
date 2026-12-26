//! Project passport: company, assortment, Yandex sources and project metrics.

pub mod catalog_groups;
pub mod model;

#[cfg(target_arch = "wasm32")]
mod assortment;
#[cfg(target_arch = "wasm32")]
mod company;
#[cfg(target_arch = "wasm32")]
mod direct_auxiliary;
#[cfg(target_arch = "wasm32")]
mod metric_rows;
#[cfg(target_arch = "wasm32")]
mod metrics;
#[cfg(target_arch = "wasm32")]
mod page;
#[cfg(target_arch = "wasm32")]
mod source_actions;
#[cfg(target_arch = "wasm32")]
mod source_panels;
#[cfg(target_arch = "wasm32")]
mod sources;

#[cfg(target_arch = "wasm32")]
pub(crate) use assortment::product_anchor;
#[cfg(target_arch = "wasm32")]
pub use page::PassportPage;

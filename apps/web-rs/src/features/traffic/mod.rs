//! Gate 2 «Готовность к трафику» (React `features/traffic`).

#[cfg(target_arch = "wasm32")]
mod direct_tracking;
#[cfg(target_arch = "wasm32")]
mod domain;
pub mod domain_view;
#[cfg(target_arch = "wasm32")]
mod ecommerce;
#[cfg(target_arch = "wasm32")]
pub(crate) mod ecommerce_report;
#[cfg(target_arch = "wasm32")]
mod guide;
#[cfg(target_arch = "wasm32")]
mod legal;
pub mod legal_view;
pub mod markdown;
#[cfg(target_arch = "wasm32")]
mod metrika;
#[cfg(target_arch = "wasm32")]
pub mod page;
#[cfg(target_arch = "wasm32")]
mod page_goals;
pub mod page_goals_view;
#[cfg(target_arch = "wasm32")]
pub mod page_traffic;
#[cfg(target_arch = "wasm32")]
mod product;
#[cfg(target_arch = "wasm32")]
mod product_goal;
#[cfg(target_arch = "wasm32")]
mod product_outcome;
#[cfg(target_arch = "wasm32")]
mod product_yandex;
#[cfg(target_arch = "wasm32")]
mod product_yandex_sources;
#[cfg(target_arch = "wasm32")]
mod published_content;
#[cfg(target_arch = "wasm32")]
mod recrawl;
#[cfg(target_arch = "wasm32")]
pub mod rsya_goal;
#[cfg(target_arch = "wasm32")]
pub(crate) mod save;
#[cfg(target_arch = "wasm32")]
pub(crate) mod service;
#[cfg(target_arch = "wasm32")]
mod step_editor;
pub mod step_editor_view;
#[cfg(target_arch = "wasm32")]
pub(crate) mod ui;
#[cfg(target_arch = "wasm32")]
mod utm;
pub mod view;
#[cfg(target_arch = "wasm32")]
mod vk_field;
#[cfg(target_arch = "wasm32")]
mod webmaster;
pub mod webmaster_view;

#[cfg(target_arch = "wasm32")]
pub(crate) use service::latest;

//! Gate 0 «Стартовая точка»: the company path (G00a, G00b1) and the product
//! path (G00b2), with the marketing system (G00c).
#[cfg(target_arch = "wasm32")]
pub mod company;
#[cfg(target_arch = "wasm32")]
pub mod company_goal_metric_link;
pub mod company_model;
#[cfg(target_arch = "wasm32")]
mod foundation;
#[cfg(target_arch = "wasm32")]
pub mod gate;
#[cfg(target_arch = "wasm32")]
pub(crate) mod goals;
#[cfg(target_arch = "wasm32")]
mod intent;
pub mod keyword_csv;
#[cfg(target_arch = "wasm32")]
pub(crate) mod keyword_draft;
#[cfg(target_arch = "wasm32")]
pub(crate) mod keywords;
#[cfg(target_arch = "wasm32")]
mod marketing;
pub mod marketing_model;
#[cfg(target_arch = "wasm32")]
pub(crate) mod offer_history;
#[cfg(target_arch = "wasm32")]
mod offers;
#[cfg(target_arch = "wasm32")]
mod platform;
#[cfg(target_arch = "wasm32")]
mod product;
#[cfg(target_arch = "wasm32")]
mod product_goal;
pub mod product_model;
#[cfg(target_arch = "wasm32")]
mod product_offers;
#[cfg(target_arch = "wasm32")]
mod product_statements;
#[cfg(target_arch = "wasm32")]
mod segments;
#[cfg(target_arch = "wasm32")]
mod statements;
#[cfg(target_arch = "wasm32")]
mod usp;

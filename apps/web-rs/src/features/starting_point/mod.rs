//! Gate 0 «Стартовая точка»: the company path (G00a, G00b1). The product path
//! follows in G00b2, the marketing system in G00c.
#[cfg(target_arch = "wasm32")]
pub mod company;
pub mod company_model;
#[cfg(target_arch = "wasm32")]
mod foundation;
#[cfg(target_arch = "wasm32")]
mod goals;
pub mod keyword_csv;
#[cfg(target_arch = "wasm32")]
mod keywords;
#[cfg(target_arch = "wasm32")]
mod offers;
#[cfg(target_arch = "wasm32")]
mod segments;
#[cfg(target_arch = "wasm32")]
mod statements;
#[cfg(target_arch = "wasm32")]
mod usp;

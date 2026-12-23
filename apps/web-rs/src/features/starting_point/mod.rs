//! Gate 0 «Стартовая точка». G00a ports the company path; the product path,
//! offers, keywords and the marketing system follow in G00b.
#[cfg(target_arch = "wasm32")]
pub mod company;
pub mod company_model;
#[cfg(target_arch = "wasm32")]
mod foundation;
#[cfg(target_arch = "wasm32")]
mod goals;
#[cfg(target_arch = "wasm32")]
mod segments;
#[cfg(target_arch = "wasm32")]
mod statements;
#[cfg(target_arch = "wasm32")]
mod usp;

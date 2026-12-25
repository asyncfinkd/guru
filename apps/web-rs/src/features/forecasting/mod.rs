//! Gate 5 «Стратегия и прогнозирование» (React `features/forecasting`).

#[cfg(target_arch = "wasm32")]
mod history;
#[cfg(target_arch = "wasm32")]
mod links;
#[cfg(target_arch = "wasm32")]
mod overview;
pub mod overview_model;
#[cfg(target_arch = "wasm32")]
pub mod page;
pub mod priority_target;
#[cfg(target_arch = "wasm32")]
mod sources;
pub mod targets;

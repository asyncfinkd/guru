//! Gate 6 «Отчёты и журнал выполнения».

mod baseline_model;

#[cfg(target_arch = "wasm32")]
mod baseline;
#[cfg(target_arch = "wasm32")]
pub mod page;

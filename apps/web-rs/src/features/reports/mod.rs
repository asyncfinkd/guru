//! Gate 6 «Отчёты и журнал выполнения».

mod baseline_model;
#[cfg(target_arch = "wasm32")]
mod calendar_actions;
#[cfg(target_arch = "wasm32")]
mod history;
pub mod journal_open;
#[cfg(target_arch = "wasm32")]
pub mod page_facts;
#[cfg(target_arch = "wasm32")]
mod plan_forecast;
#[cfg(any(target_arch = "wasm32", test))]
mod print;

#[cfg(target_arch = "wasm32")]
mod baseline;
#[cfg(target_arch = "wasm32")]
pub mod page;
#[cfg(target_arch = "wasm32")]
mod sections;
#[cfg(target_arch = "wasm32")]
mod task_journal;

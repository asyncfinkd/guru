//! Gate 5 «Стратегия и прогнозирование».

#[cfg(target_arch = "wasm32")]
mod adjusted;
#[cfg(target_arch = "wasm32")]
mod aladdin;
#[cfg(target_arch = "wasm32")]
mod aladdin_text;
#[cfg(target_arch = "wasm32")]
mod baseline;
#[cfg(target_arch = "wasm32")]
mod business;
#[cfg(target_arch = "wasm32")]
mod campaign_lock;
#[cfg(target_arch = "wasm32")]
mod command;
#[cfg(target_arch = "wasm32")]
mod current_forecast;
#[cfg(target_arch = "wasm32")]
mod funnel;
#[cfg(target_arch = "wasm32")]
mod history;
#[cfg(target_arch = "wasm32")]
mod learning;
#[cfg(target_arch = "wasm32")]
mod learning_format;
#[cfg(target_arch = "wasm32")]
mod learning_review;
#[cfg(target_arch = "wasm32")]
mod links;
#[cfg(target_arch = "wasm32")]
mod market_boundary;
#[cfg(target_arch = "wasm32")]
mod overview;
pub mod overview_model;
#[cfg(target_arch = "wasm32")]
pub mod page;
#[cfg(target_arch = "wasm32")]
mod plan_context;
#[cfg(any(test, target_arch = "wasm32"))]
mod plan_page_labels;
#[cfg(target_arch = "wasm32")]
mod priority_card;
#[cfg(target_arch = "wasm32")]
mod priority_evidence;
pub mod priority_target;
#[cfg(target_arch = "wasm32")]
mod sources;
#[cfg(target_arch = "wasm32")]
mod stage_aladdin;
pub mod targets;

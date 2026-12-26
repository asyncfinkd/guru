//! Gate 4 «Оценка» (React `features/evaluation`): so far what the other gates
//! use of it.

#[cfg(target_arch = "wasm32")]
pub mod format;
pub mod links;

#[cfg(target_arch = "wasm32")]
mod business_history;
pub mod business_ledger;
#[cfg(target_arch = "wasm32")]
pub mod business_outcomes;
pub mod business_selection;
#[cfg(target_arch = "wasm32")]
pub mod confirmed_business;

#[cfg(target_arch = "wasm32")]
pub mod business_editor;
#[cfg(target_arch = "wasm32")]
mod business_forms;
#[cfg(target_arch = "wasm32")]
pub mod business_workspace;

#[cfg(target_arch = "wasm32")]
mod customer_link;

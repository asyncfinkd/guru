//! Gate 4 «Оценка» (React `features/evaluation`).

#[cfg(target_arch = "wasm32")]
mod active_card;
pub mod active_tool;
pub mod export_guide;
#[cfg(target_arch = "wasm32")]
pub mod format;
#[cfg(target_arch = "wasm32")]
mod guide_panel;
#[cfg(target_arch = "wasm32")]
mod import_flow;
#[cfg(target_arch = "wasm32")]
mod import_form;
#[cfg(target_arch = "wasm32")]
mod import_history;
pub mod import_text;
pub mod links;
#[cfg(target_arch = "wasm32")]
pub mod page;
#[cfg(target_arch = "wasm32")]
mod picker;
#[cfg(target_arch = "wasm32")]
mod tool_groups;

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

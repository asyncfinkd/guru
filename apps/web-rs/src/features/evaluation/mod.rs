//! Gate 4 «Оценка».

#[cfg(target_arch = "wasm32")]
mod active_card;
pub mod active_tool;
#[cfg(target_arch = "wasm32")]
mod analysis_blocks;
#[cfg(target_arch = "wasm32")]
mod analysis_readouts;
#[cfg(target_arch = "wasm32")]
mod analysis_table;
#[cfg(target_arch = "wasm32")]
mod approved;
#[cfg(target_arch = "wasm32")]
mod decision;
#[cfg(any(test, target_arch = "wasm32"))]
mod decision_model;
#[cfg(target_arch = "wasm32")]
mod ecommerce_facts;
#[cfg(target_arch = "wasm32")]
pub mod exact_direct_report;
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
#[cfg(target_arch = "wasm32")]
mod iteration_comparisons;
#[cfg(target_arch = "wasm32")]
mod journal;
#[cfg(target_arch = "wasm32")]
mod landing_facts;
pub mod links;
#[cfg(target_arch = "wasm32")]
pub mod page;
#[cfg(target_arch = "wasm32")]
mod picker;
#[cfg(target_arch = "wasm32")]
mod plan_fact;
#[cfg(target_arch = "wasm32")]
mod registry;
#[cfg(target_arch = "wasm32")]
mod registry_landings;
#[cfg(target_arch = "wasm32")]
mod search_controls;
#[cfg(target_arch = "wasm32")]
mod search_facts;
#[cfg(target_arch = "wasm32")]
mod search_import;
#[cfg(target_arch = "wasm32")]
mod search_reports;
#[cfg(target_arch = "wasm32")]
mod search_workspace;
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
#[cfg(target_arch = "wasm32")]
mod webmaster_facts;

#[cfg(any(test, target_arch = "wasm32"))]
mod webmaster_monitor_model;
#[cfg(target_arch = "wasm32")]
mod webmaster_monitoring;

//! UI shared by every gate page (React `features/gates`): the page header with
//! its exports and the titled workflow groups.
mod export_format;
mod gate_exports;
mod gate_header;
#[cfg(target_arch = "wasm32")]
mod jump;
mod workflow_group;

pub use gate_exports::GateExports;
pub use gate_header::GateHeader;
#[cfg(target_arch = "wasm32")]
pub use jump::{block_anchor, jump, use_gate0_jump_fallback};
pub use workflow_group::WorkflowGroup;

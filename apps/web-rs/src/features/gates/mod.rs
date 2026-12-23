//! UI shared by every gate page (React `features/gates`): the page header with
//! its exports and the titled workflow groups.
mod export_format;
mod gate_exports;
mod gate_header;
mod workflow_group;

pub use gate_exports::GateExports;
pub use gate_header::GateHeader;
pub use workflow_group::WorkflowGroup;

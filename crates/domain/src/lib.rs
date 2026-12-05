//! Pure GURU domain logic. No IO, no async, no database.
//!
//! Every rule here is documented in `docs/domain/*`; tests reference the doc section.

pub mod gate;
pub mod project;

pub use gate::{GateDefinition, GateSlug, LegacyGateId};

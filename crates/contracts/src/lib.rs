//! Shared and generated types for the GURU HTTP API, without server or browser I/O.

mod generated;
pub mod unit_model;

pub use chrono::NaiveDate;
pub use generated::*;
pub use uuid::Uuid;

pub mod app;
pub mod features;
pub mod forms;
pub mod i18n;
#[cfg(target_arch = "wasm32")]
mod new_version;
pub mod queries;
pub mod router;
pub mod routes;

pub use app::{App, AppConfig, BUILD_ID};

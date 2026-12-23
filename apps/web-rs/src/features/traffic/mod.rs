//! Gate 2 «Готовность к трафику» (React `features/traffic`).

#[cfg(target_arch = "wasm32")]
mod guide;
pub mod markdown;
#[cfg(target_arch = "wasm32")]
pub mod page;
#[cfg(target_arch = "wasm32")]
mod save;
#[cfg(target_arch = "wasm32")]
mod service;
#[cfg(target_arch = "wasm32")]
mod step_editor;
pub mod step_editor_view;
#[cfg(target_arch = "wasm32")]
mod ui;
pub mod view;
#[cfg(target_arch = "wasm32")]
mod vk_field;

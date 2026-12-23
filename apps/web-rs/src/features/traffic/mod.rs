//! Gate 2 «Готовность к трафику» (React `features/traffic`).

#[cfg(target_arch = "wasm32")]
mod guide;
pub mod markdown;
#[cfg(target_arch = "wasm32")]
pub mod page;
#[cfg(target_arch = "wasm32")]
mod service;
#[cfg(target_arch = "wasm32")]
mod ui;
pub mod view;

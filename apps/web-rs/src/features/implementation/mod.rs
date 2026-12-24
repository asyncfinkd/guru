//! Gate 3 «Реализация» (React `features/implementation`).

#[cfg(target_arch = "wasm32")]
mod creative;
#[cfg(target_arch = "wasm32")]
mod message;
#[cfg(target_arch = "wasm32")]
mod message_logic;
pub mod model;
#[cfg(target_arch = "wasm32")]
pub mod page;

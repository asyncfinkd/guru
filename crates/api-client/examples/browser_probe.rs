//! Browser-launchable WASM probe of the same real API journey. Compile this
//! example as a cdylib and run wasm-bindgen with --target web.
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/journey.rs"]
mod journey;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify(origin: String, email: String) -> Result<(), JsValue> {
    journey::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::time::Duration;

    use guru_contracts::GateSlug;
    use guru_web::routes::sidebar_anchors::{StepAnchor, reveal, step_anchor, step_title_key};
    use serde_json::json;
    use wasm_bindgen::prelude::*;

    fn gate(slug: &str) -> GateSlug {
        serde_json::from_value(json!(slug)).expect("valid gate slug")
    }

    #[wasm_bindgen]
    pub fn resolve(slug: &str, key: &str) -> String {
        serde_json::to_string(&step_anchor(gate(slug), key)).unwrap()
    }

    #[wasm_bindgen]
    pub fn title_key(slug: &str, key: &str) -> String {
        step_title_key(gate(slug), key)
    }

    #[wasm_bindgen]
    pub fn show(id: String, parent: Option<String>, timeout_ms: u32) {
        reveal(
            StepAnchor { id, parent },
            Duration::from_millis(timeout_ms.into()),
        );
    }
}

fn main() {}

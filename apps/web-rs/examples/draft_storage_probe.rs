#[cfg(target_arch = "wasm32")]
mod browser {
    use guru_web::forms::{
        autosave::{Draft, StorageUpdate},
        browser_storage::BrowserDraftStorage,
    };
    use serde_json::Value;
    use wasm_bindgen::prelude::*;

    fn storage() -> BrowserDraftStorage {
        BrowserDraftStorage::unit_economics("fixture-user", "fixture-project", "fixture-product")
    }

    #[wasm_bindgen]
    pub fn read_draft() -> String {
        storage()
            .read::<Value>()
            .map_or_else(String::new, |draft| serde_json::to_string(&draft).unwrap())
    }

    #[wasm_bindgen]
    pub fn write_draft(encoded: &str) -> bool {
        let draft: Draft<Value> = serde_json::from_str(encoded).unwrap();
        storage().write(Some(&draft))
    }

    #[wasm_bindgen]
    pub fn apply_draft(expected_id: &str, encoded: &str) -> bool {
        let next = if encoded.is_empty() {
            None
        } else {
            Some(serde_json::from_str::<Draft<Value>>(encoded).unwrap())
        };
        storage().apply(&StorageUpdate {
            expected_id: expected_id.into(),
            next,
        })
    }

    #[wasm_bindgen]
    pub fn clear_draft() -> bool {
        storage().write::<Value>(None)
    }
}

fn main() {}

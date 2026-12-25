//! Browser-launchable WASM probe of the same real API journey. Compile this
//! example as a cdylib and run wasm-bindgen with --target web.
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/economics_support.rs"]
mod economics_support;
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/g00_company.rs"]
mod g00_company;
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/g00_passport.rs"]
mod g00_passport;
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/g00_product.rs"]
mod g00_product;
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/g01_comparison.rs"]
mod g01_comparison;
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/g01_demand.rs"]
mod g01_demand;
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/g01_site_audit.rs"]
mod g01_site_audit;
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/g01_site_pages.rs"]
mod g01_site_pages;
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/g02_traffic.rs"]
mod g02_traffic;
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/g03_ads.rs"]
mod g03_ads;
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/g03_content.rs"]
mod g03_content;
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/g04_evaluation.rs"]
mod g04_evaluation;
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/g05_forecast.rs"]
mod g05_forecast;
#[cfg(target_arch = "wasm32")]
#[path = "../tests/support/g06_reports.rs"]
mod g06_reports;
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

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_economics_support(
    origin: String,
    fixture: String,
    attachment_headers: bool,
) -> Result<(), JsValue> {
    let fixture =
        serde_json::from_str(&fixture).map_err(|error| JsValue::from_str(&error.to_string()))?;
    economics_support::exercise(&origin, fixture, attachment_headers)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_g00_company(origin: String, email: String) -> Result<(), JsValue> {
    g00_company::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_g00_product(origin: String, email: String) -> Result<(), JsValue> {
    g00_product::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_g01_demand(origin: String, email: String) -> Result<(), JsValue> {
    g01_demand::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_g01_comparison(origin: String, email: String) -> Result<(), JsValue> {
    g01_comparison::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_g01_site_audit(origin: String, email: String) -> Result<(), JsValue> {
    g01_site_audit::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_g01_site_pages(origin: String, email: String) -> Result<(), JsValue> {
    g01_site_pages::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_g03_content(origin: String, email: String) -> Result<(), JsValue> {
    g03_content::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_g04_evaluation(origin: String, email: String) -> Result<(), JsValue> {
    g04_evaluation::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_g05_forecast(origin: String, email: String) -> Result<(), JsValue> {
    g05_forecast::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_g06_reports(origin: String, email: String) -> Result<(), JsValue> {
    g06_reports::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_g00_passport(
    origin: String,
    email: String,
    fixture: String,
) -> Result<(), JsValue> {
    let fixture =
        serde_json::from_str(&fixture).map_err(|error| JsValue::from_str(&error.to_string()))?;
    g00_passport::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    g00_passport::exercise_sources(&origin, fixture)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_g02_traffic(
    origin: String,
    email: String,
    fixture: String,
) -> Result<(), JsValue> {
    let fixture =
        serde_json::from_str(&fixture).map_err(|error| JsValue::from_str(&error.to_string()))?;
    g02_traffic::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    g02_traffic::exercise_sources(&origin, fixture)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn verify_g03_ads(origin: String, email: String, fixture: String) -> Result<(), JsValue> {
    let fixture =
        serde_json::from_str(&fixture).map_err(|error| JsValue::from_str(&error.to_string()))?;
    g03_ads::exercise(&origin, email)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    g03_ads::exercise_sources(&origin, fixture)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

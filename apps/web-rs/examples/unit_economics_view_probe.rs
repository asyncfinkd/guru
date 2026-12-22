#[cfg(target_arch = "wasm32")]
mod browser {
    use guru_contracts::{ProductUnitEconomics, UnitModel};
    use guru_web::features::analytics::unit_economics_view::{
        RowKind, ViewState, amount, csv, download, markup_factor, money, new_row_id, view_state,
    };
    use serde_json::json;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub fn format_number(value: Option<f64>) -> String {
        json!({"money": money(value), "amount": amount(value)}).to_string()
    }

    #[wasm_bindgen]
    pub fn format_markup(value: String) -> String {
        let mut model = UnitModel::default();
        model.pricing.markup = value;
        json!(
            markup_factor(&model).map(|(markup, factor)| json!({"markup":markup,"factor":factor}))
        )
        .to_string()
    }

    #[wasm_bindgen]
    pub fn status(data: &str) -> String {
        let data: ProductUnitEconomics = serde_json::from_str(data).unwrap();
        match view_state(&data.calc) {
            ViewState::Ready => "ready",
            ViewState::Error => "error",
            ViewState::Empty => "empty",
        }
        .into()
    }

    #[wasm_bindgen]
    pub fn export_csv(data: &str) -> String {
        let data: ProductUnitEconomics = serde_json::from_str(data).unwrap();
        csv(&data, "p", str::to_owned)
    }

    #[wasm_bindgen]
    pub fn download_csv(data: &str) -> Result<(), JsValue> {
        download(
            "unit-economics.csv",
            &export_csv(data),
            "text/csv;charset=utf-8",
        )
    }

    #[wasm_bindgen]
    pub fn rows() -> String {
        let mut model = UnitModel::default();
        for kind in [
            RowKind::Materials,
            RowKind::Labor,
            RowKind::Budgets,
            RowKind::BaseMaterials,
            RowKind::Work,
            RowKind::ExtraMaterials,
            RowKind::Individual,
        ] {
            kind.add(&mut model, new_row_id(kind));
        }
        serde_json::to_string(&model).unwrap()
    }
}

fn main() {}

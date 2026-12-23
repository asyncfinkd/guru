#[cfg(target_arch = "wasm32")]
mod browser {
    use guru_web::features::navigator::{FormEdit, Level, NavigatorStore, View};
    use leptos::prelude::*;
    use wasm_bindgen::prelude::*;

    #[component]
    fn State(project: &'static str, id: &'static str) -> impl IntoView {
        let store = NavigatorStore::for_project(project);
        view! { <pre id=id>{move || serde_json::to_string(&store.state()).unwrap()}</pre> }
    }

    #[wasm_bindgen]
    pub fn mount() {
        leptos::mount::mount_to_body(|| {
            view! {
                <State project="project-a" id="primary"/>
                <State project="project-a" id="mirror"/>
                <State project="project-b" id="other"/>
            }
        });
    }

    #[wasm_bindgen]
    pub fn edit(project: &str, field: &str, value: &str) {
        let edit = match field {
            "direction" => FormEdit::Direction(serde_json::from_str(value).unwrap()),
            "goal" => FormEdit::Goal(serde_json::from_str(value).unwrap()),
            "level" => FormEdit::Level(serde_json::from_str::<Option<Level>>(value).unwrap()),
            "productId" => FormEdit::Product(serde_json::from_str(value).unwrap()),
            _ => panic!("Unknown navigator form field"),
        };
        NavigatorStore::for_project(project).update(|state| state.form.edit(edit));
    }

    #[wasm_bindgen]
    pub fn can_open(project: &str, products: &str) -> bool {
        let products: Vec<String> = serde_json::from_str(products).unwrap();
        NavigatorStore::for_project(project)
            .state_untracked()
            .form
            .can_open(&products)
    }

    #[wasm_bindgen]
    pub fn open_route(project: &str, products: &str) {
        let products: Vec<String> = serde_json::from_str(products).unwrap();
        NavigatorStore::for_project(project).update(|state| {
            state.open_form_route(&products);
        });
    }

    #[wasm_bindgen]
    pub fn remember_company(project: &str, gate: &str, key: &str) {
        NavigatorStore::for_project(project).update(|state| state.remember_company_step(gate, key));
    }

    #[wasm_bindgen]
    pub fn remember_product(project: &str, product: &str, gate: &str, key: &str) {
        NavigatorStore::for_project(project)
            .update(|state| state.remember_product_step(product, gate, key));
    }

    #[wasm_bindgen]
    pub fn set_viewed(project: &str, index: u32) {
        NavigatorStore::for_project(project).update(|state| {
            if let Some(active) = &state.active {
                state.viewed.insert(active.key(), index);
            }
        });
    }

    #[wasm_bindgen]
    pub fn set_quick_product(project: &str, product: &str) {
        NavigatorStore::for_project(project).update(|state| {
            state.quick_product_id = Some(product.to_owned());
            state.view = View::Product;
        });
    }
}

fn main() {}

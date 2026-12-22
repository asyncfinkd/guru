#[cfg(target_arch = "wasm32")]
mod browser {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    use guru_api_client::ApiClient;
    use guru_contracts::{
        CategoryRequest, Continuum, CreateProjectRequest, ProductRequest, ProductUnitEconomics,
        RegisterRequest, Uuid,
    };
    use guru_web::forms::unit_economics_autosave::UnitEconomicsAutosave;
    use serde_json::json;
    use wasm_bindgen::prelude::*;

    struct Probe {
        controller: UnitEconomicsAutosave,
        saved: Rc<RefCell<ProductUnitEconomics>>,
        active: Rc<Cell<bool>>,
    }

    thread_local! {
        static PROBE: RefCell<Option<Probe>> = const { RefCell::new(None) };
    }

    fn js_error(error: impl std::fmt::Display) -> JsValue {
        JsValue::from_str(&error.to_string())
    }

    #[wasm_bindgen]
    pub fn init_executor() {
        leptos::mount::mount_to_body(|| ());
    }

    #[wasm_bindgen]
    pub async fn fixture(origin: String, email: String) -> Result<String, JsValue> {
        let api = ApiClient::new(&origin).map_err(js_error)?;
        let user = api
            .register(&RegisterRequest {
                name: "Autosave fixture".into(),
                email,
                password: "fixture-password-only".into(),
            })
            .await
            .map_err(js_error)?;
        let project = api
            .create_project(&CreateProjectRequest {
                name: "Autosave fixture project".into(),
            })
            .await
            .map_err(js_error)?;
        let category = api
            .create_category(
                project.id,
                &CategoryRequest {
                    name: "Fixture category".into(),
                },
            )
            .await
            .map_err(js_error)?;
        let product = api
            .create_product(
                project.id,
                &ProductRequest {
                    name: "Fixture product".into(),
                    continuum: Some(Continuum::PureProduct),
                    description: None,
                    primary_category_id: Some(category.id),
                    additional_category_ids: vec![],
                },
            )
            .await
            .map_err(js_error)?;
        Ok(json!({ "user": user.id, "project": project.id, "product": product.id }).to_string())
    }

    #[wasm_bindgen]
    pub async fn mount(
        origin: String,
        user: String,
        project: String,
        product: String,
    ) -> Result<(), JsValue> {
        let api = ApiClient::new(&origin).map_err(js_error)?;
        let user = Uuid::parse_str(&user).map_err(js_error)?;
        let project = Uuid::parse_str(&project).map_err(js_error)?;
        let product = Uuid::parse_str(&product).map_err(js_error)?;
        let saved = Rc::new(RefCell::new(
            api.get_product_unit_economics(project, product)
                .await
                .map_err(js_error)?,
        ));
        let active = Rc::new(Cell::new(true));
        let controller = UnitEconomicsAutosave::new(
            api,
            user,
            project,
            product,
            {
                let active = Rc::clone(&active);
                move || active.get()
            },
            {
                let saved = Rc::clone(&saved);
                move |value| *saved.borrow_mut() = value
            },
            {
                let saved = Rc::clone(&saved);
                move |value| *saved.borrow_mut() = value
            },
        );
        PROBE.with(|probe| {
            *probe.borrow_mut() = Some(Probe {
                controller,
                saved,
                active,
            })
        });
        Ok(())
    }

    #[wasm_bindgen]
    pub fn change(field: &str, value: &str, immediate: bool) {
        PROBE.with(|probe| {
            let probe = probe.borrow();
            let probe = probe.as_ref().unwrap();
            let saved = probe.saved.borrow();
            let mut model = probe.controller.model(&saved.model);
            match field {
                "price" => model.pricing.actual = value.into(),
                "fee" => model.pricing.fees = value.into(),
                _ => panic!("unknown fixture field"),
            }
            probe.controller.change(model, saved.version, immediate);
        });
    }

    #[wasm_bindgen]
    pub fn state() -> String {
        PROBE.with(|probe| {
            let probe = probe.borrow();
            let probe = probe.as_ref().unwrap();
            let saved = probe.saved.borrow();
            let model = probe.controller.model(&saved.model);
            json!({
                "price": model.pricing.actual, "fee": model.pricing.fees, "version": saved.version,
                "saving": probe.controller.saving(), "error": probe.controller.error().map(|error| error.status().unwrap_or(0)),
                "conflict": probe.controller.conflict_snapshot().map(|current| current.version),
            }).to_string()
        })
    }

    #[wasm_bindgen]
    pub fn retry() {
        PROBE.with(|probe| probe.borrow().as_ref().unwrap().controller.retry());
    }

    #[wasm_bindgen]
    pub fn use_saved() {
        PROBE.with(|probe| probe.borrow().as_ref().unwrap().controller.use_saved());
    }

    #[wasm_bindgen]
    pub fn close() {
        PROBE.with(|probe| probe.borrow().as_ref().unwrap().controller.close());
    }

    #[wasm_bindgen]
    pub fn end_session() {
        PROBE.with(|probe| probe.borrow().as_ref().unwrap().active.set(false));
    }
}

fn main() {}

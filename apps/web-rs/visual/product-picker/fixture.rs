//! Standalone paired-visual fixture for the shared product picker. It mounts the
//! production component with the same props as `apps/web/e2e/product-picker`.

#[cfg(target_arch = "wasm32")]
fn main() {
    use guru_contracts::{BlockStatus, Product, Uuid};
    use guru_ui::ProjectDisclosureScope;
    use guru_web::{
        AppConfig,
        features::product_picker::ui::ProductPicker,
        forms::product_selection::{SelectionMutationContext, SelectionMutations},
        queries::{ApiQueries, ApiQueryContext, QueryCache},
    };
    use leptos::{mount::mount_to, prelude::*};
    use wasm_bindgen::JsCast;

    let window = web_sys::window().expect("browser window");
    let params =
        web_sys::UrlSearchParams::new_with_str(&window.location().search().unwrap_or_default())
            .expect("query parameters");
    let parse = |name: &str| {
        params
            .get(name)
            .and_then(|value| value.parse::<Uuid>().ok())
    };
    let (user, project) = (
        parse("user").expect("user"),
        parse("project").expect("project"),
    );
    let root = window
        .document()
        .and_then(|document| document.get_element_by_id("root"))
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
        .expect("fixture #root");
    let origin = AppConfig::for_browser().api_origin;
    mount_to(root, move || {
        let cache = QueryCache::new().provide();
        cache.replace_session(Some(user));
        let key = cache.project_key(Some(project)).expect("project key");
        let api = ApiQueries::new(cache, &origin);
        let selection: SelectionMutationContext =
            StoredValue::new_local(api.clone().map(SelectionMutations::new));
        let context: ApiQueryContext = StoredValue::new_local(api);
        provide_context(selection);
        provide_context(context);
        let readiness = Callback::new(|product: Product| {
            if product.name == "A" { BlockStatus::Ready } else { BlockStatus::NotStarted }
        });
        let suffix = Callback::new(|product: Product| {
            if product.name == "A" { "Заполнен".to_owned() } else { String::new() }
        });
        let children = Callback::new(|(selected, _): (Signal<Option<Product>>, Signal<Vec<Product>>)| {
            view! { <output id="selected">{move || selected.get().map(|product| product.name).unwrap_or_default()}</output> }.into_any()
        });
        view! {
            <main class="mx-auto max-w-3xl px-6 py-10" id="picker-fixture">
                <ProjectDisclosureScope user_id=user.to_string() project_id=project.to_string()>
                    <ProductPicker project=key readiness suffix children />
                </ProjectDisclosureScope>
            </main>
        }
    })
    .forget();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {}

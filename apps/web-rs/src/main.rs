#[cfg(target_arch = "wasm32")]
fn main() {
    use guru_web::{App, AppConfig};
    use leptos::{mount::mount_to, prelude::*};
    use wasm_bindgen::JsCast;

    let root = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("root"))
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
        .expect("the GURU document contains #root");
    mount_to(root, || view! { <App config=AppConfig::for_browser() /> }).forget();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("Build guru-web for wasm32-unknown-unknown with Trunk.");
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use guru_contracts::*;
    use guru_web::{
        forms::product_selection::{SelectionMutationContext, SelectionMutations},
        queries::{ApiQueries, QueryCache},
    };
    use leptos::{prelude::*, task::spawn_local};
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub fn mount_probe(origin: String, email: String) {
        leptos::mount::mount_to_body(move || view! {<Probe origin email/>});
    }

    #[derive(Debug, Clone)]
    struct Fixture {
        project: Uuid,
        category: Uuid,
        products: Vec<Product>,
    }

    #[component]
    fn Probe(origin: String, email: String) -> impl IntoView {
        let cache = QueryCache::new().provide();
        let api = ApiQueries::new(cache, &origin).unwrap();
        let mutations = SelectionMutations::new(api.clone());
        let context: SelectionMutationContext = StoredValue::new_local(Ok(mutations));
        provide_context(context);
        let fixture = RwSignal::new(None::<Fixture>);
        let shown = RwSignal::new(true);
        let error = RwSignal::new(String::new());
        let init_api = api.clone();
        spawn_local(async move {
            let result = async {
                let client = init_api.api();
                let user = client
                    .register(&RegisterRequest {
                        name: "Selection fixture".into(),
                        email,
                        password: "fixture-password-only".into(),
                    })
                    .await?;
                cache.replace_session(Some(user.id));
                let project = client
                    .create_project(&CreateProjectRequest {
                        name: "Selection fixture".into(),
                    })
                    .await?;
                let category = client
                    .create_category(
                        project.id,
                        &CategoryRequest {
                            name: "Fixture".into(),
                        },
                    )
                    .await?;
                let mut products = Vec::new();
                for name in ["A", "B", "C", "D"] {
                    products.push(
                        client
                            .create_product(
                                project.id,
                                &ProductRequest {
                                    name: name.into(),
                                    continuum: Some(Continuum::PureProduct),
                                    description: None,
                                    primary_category_id: Some(category.id),
                                    additional_category_ids: vec![],
                                },
                            )
                            .await?,
                    );
                }
                let first = client
                    .save_product_selection(
                        project.id,
                        &ProductSelection {
                            category_id: Some(category.id),
                            product_id: Some(products[0].id),
                            uncategorized: false,
                        },
                    )
                    .await?;
                let key = cache.project_key(Some(project.id)).unwrap();
                init_api.selection.set_saved(key, first);
                fixture.set(Some(Fixture {
                    project: project.id,
                    category: category.id,
                    products,
                }));
                Ok::<_, guru_api_client::ApiError>(())
            }
            .await;
            if let Err(failure) = result {
                error.set(failure.to_string());
            }
        });
        let end_api = api.clone();
        let api = StoredValue::new_local(api);
        view! {
            <output id="error">{move || error.get()}</output>
            <button id="remount" on:click=move |_| shown.update(|shown| *shown = !*shown)>"Remount"</button>
            <button id="end-session" on:click=move |_| { end_api.clear_session(cache.auth_epoch()); }>"End session"</button>
            {move || fixture.get().map(|fixture| {
                let project = fixture.project.to_string();
                view! { <div data-project=project>
                    <Show when=move || shown.get()>
                        <Picker api=api.get_value() fixture=fixture.clone() />
                    </Show>
                </div> }
            })}
        }
    }

    #[component]
    fn Picker(api: ApiQueries, fixture: Fixture) -> impl IntoView {
        let mutations = guru_web::forms::product_selection::use_selection_mutations().unwrap();
        let cache = api.cache;
        let key = cache.project_key(Some(fixture.project)).unwrap();
        let latest = mutations.latest(key);
        let saved = api
            .selection
            .observe(move || cache.project_key(Some(fixture.project)));
        let name_fixture = fixture.clone();
        let name = move |selection: Option<ProductSelection>| {
            selection
                .and_then(|selection| selection.product_id)
                .and_then(|id| {
                    name_fixture
                        .products
                        .iter()
                        .find(|product| product.id == id)
                })
                .map(|product| product.name.clone())
                .unwrap_or_default()
        };
        let visible_name = name.clone();
        let latest_visible = latest.clone();
        let category = fixture.category;
        view! {
            <output id="visible">{move || visible_name(latest_visible.get().or_else(|| saved.data()))}</output>
            <output id="saved">{move || name(saved.data())}</output>
            {fixture.products.into_iter().map(|product| {
                let mutations = mutations.clone();
                let id = product.id;
                view! { <button data-product=product.name.clone() on:click=move |_| {
                    let save = mutations.save(key, ProductSelection { category_id: Some(category), product_id:Some(id), uncategorized:false });
                    spawn_local(async move { let _ = save.await; });
                }>{product.name.clone()}</button> }
            }).collect_view()}
        }
    }
}

fn main() {}

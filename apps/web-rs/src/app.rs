use leptos::prelude::*;

#[cfg(target_arch = "wasm32")]
use crate::new_version::NewVersionGate;

use crate::{
    forms::product_selection::{SelectionMutationContext, SelectionMutations},
    queries::{ApiQueries, ApiQueryContext, QueryCache},
    router::AppRouter,
};

/// The exact build ID emitted into `version.json` by Trunk's pre-build hook.
pub const BUILD_ID: &str = env!("GURU_WEB_BUILD_ID");

/// Configuration available through `expect_context::<AppConfig>()` in route components.
/// The API query context is initialized from this origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppConfig {
    pub api_origin: String,
}

impl AppConfig {
    pub fn from_origins(configured: Option<&str>, document: &str) -> Self {
        Self {
            api_origin: configured
                .map(str::trim)
                .filter(|origin| !origin.is_empty())
                .unwrap_or(document)
                .trim_end_matches('/')
                .to_owned(),
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn for_browser() -> Self {
        let origin = web_sys::window()
            .and_then(|window| window.location().origin().ok())
            .unwrap_or_default();
        Self::from_origins(option_env!("GURU_WEB_API_ORIGIN"), &origin)
    }
}

#[component]
pub fn App(config: AppConfig) -> impl IntoView {
    let cache = QueryCache::new().provide();
    let queries = ApiQueries::new(cache, &config.api_origin);
    let selection: SelectionMutationContext =
        StoredValue::new_local(queries.clone().map(SelectionMutations::new));
    #[cfg(target_arch = "wasm32")]
    let api = queries.as_ref().ok().map(ApiQueries::api);
    let queries: ApiQueryContext = StoredValue::new_local(queries);
    provide_context(queries);
    provide_context(selection);
    provide_context(config);
    #[cfg(target_arch = "wasm32")]
    let version_gate = view! { <NewVersionGate api=api /> };
    #[cfg(not(target_arch = "wasm32"))]
    let version_gate = ();
    view! {
        <AppRouter />
        {version_gate}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn development_uses_document_origin_and_production_can_override_it() {
        assert_eq!(
            AppConfig::from_origins(None, "http://127.0.0.1:5187").api_origin,
            "http://127.0.0.1:5187"
        );
        assert_eq!(
            AppConfig::from_origins(Some(" https://api.example.test/ "), "http://localhost:5187")
                .api_origin,
            "https://api.example.test"
        );
        assert_eq!(
            AppConfig::from_origins(Some(" "), "https://web.example.test").api_origin,
            "https://web.example.test"
        );
    }
}

//! HTTP layer: routers, extractors, error mapping and the OpenAPI document.

mod error;
mod extract;
pub mod jobs;
mod openapi;
mod request_log;
mod routes;

use std::time::Duration;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderName, HeaderValue, Method, StatusCode, header};
use tower::ServiceBuilder;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::trace::TraceLayer;

pub use error::{ApiError, ErrorBody, ErrorDetail};
pub use openapi::openapi_json;

/// Default request body limit (TECH.md: 1 MiB; uploads go to object storage).
pub const BODY_LIMIT_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone)]
pub struct HttpConfig {
    /// Allow `POST /api/auth/register`. Off in production; users are created by an admin.
    pub allow_signup: bool,
    /// Set the `Secure` flag on cookies (behind HTTPS).
    pub cookie_secure: bool,
    /// Browser origins allowed to call the API with credentials, e.g. `https://guru.shamiladze.com`.
    /// Empty: no CORS headers (same-origin setups such as the Vite dev proxy).
    pub cors_origins: Vec<String>,
}

#[derive(Clone)]
pub struct AppState {
    pub pool: sqlx::PgPool,
    pub config: HttpConfig,
    pub integrations: Integrations,
}

/// Outbound providers (docs/integrations/yandex.md). The default has nothing configured: the sources report
/// «не настроено» and no token is ever stored.
#[derive(Clone, Debug)]
pub struct Integrations {
    pub yandex: guru_integrations::yandex::Yandex,
    /// `GURU_TOKEN_KEY`; without it no OAuth grant is accepted.
    pub token_cipher: Option<guru_integrations::secrets::TokenCipher>,
    /// The web app origin the OAuth callback returns the browser to, e.g. `https://guru.shamiladze.com`; empty
    /// when web and API share the origin (the Vite dev proxy).
    pub web_origin: String,
}

impl Default for Integrations {
    fn default() -> Self {
        Self {
            yandex: guru_integrations::yandex::Yandex::new(Default::default()),
            token_cipher: None,
            web_origin: String::new(),
        }
    }
}

pub fn router(state: AppState) -> Router {
    let request_id = HeaderName::from_static("x-request-id");
    let cors = cors_layer(&state.config.cors_origins);
    let app = Router::new()
        .merge(routes::health::router())
        .nest(
            "/api",
            Router::new()
                .merge(routes::auth::router())
                .merge(routes::gates::router())
                .merge(routes::export::router())
                .merge(routes::navigator::router())
                .merge(routes::projects::router())
                .merge(routes::starting_point::router())
                .merge(routes::goals::router())
                .merge(routes::brand::router())
                .merge(routes::calendar::router())
                .merge(routes::segments::router())
                .merge(routes::positioning::router())
                .merge(routes::usp::router())
                .merge(routes::offers::router())
                .merge(routes::keywords::router())
                .merge(routes::marketing::router())
                .merge(routes::foundation::router())
                .merge(routes::demand::router())
                .merge(routes::comparison::router())
                .merge(routes::audience::router())
                .merge(routes::site_audit::router())
                .merge(routes::site_images::router())
                .merge(routes::spreadsheet::router())
                .merge(routes::jtbd::router())
                .merge(routes::product_strategy::router())
                .merge(routes::product_description::router())
                .merge(routes::product_offers::router())
                .merge(routes::product_goal::router())
                .merge(routes::product_demand::router())
                .merge(routes::market::router())
                .merge(routes::customer_lifecycle::router())
                .merge(routes::product_comparison::router())
                .merge(routes::unit_economics::router())
                .merge(routes::traffic_readiness::router())
                .merge(routes::legal_protection::router())
                .merge(routes::product_foundation::router())
                .merge(routes::product_selection::router())
                .merge(routes::product_traffic::router())
                .merge(routes::product_ecommerce::router())
                .merge(routes::passport_metrics::router())
                .merge(routes::metrika_goal::router())
                .merge(routes::metrika_page_goal::router())
                .merge(routes::implementation::router())
                .merge(routes::implementation_creative::router())
                .merge(routes::creative_materials::router())
                .merge(routes::company_launch::router())
                .merge(routes::company_paid_plan::router())
                .merge(routes::company_rsya::router())
                .merge(routes::company_search::router())
                .merge(routes::product_search::router())
                .merge(routes::implementation_logic::router())
                .merge(routes::product_rsya::router())
                .merge(routes::product_vk::router())
                .merge(routes::implementation_tools::router())
                .merge(routes::evaluation::router())
                .merge(routes::evaluation_approved::router())
                .merge(routes::evaluation_import::router())
                .merge(routes::evaluation_data::router())
                .merge(routes::evaluation_business::router())
                .merge(routes::evaluation_landings::router())
                .merge(routes::evaluation_plans::router())
                .merge(routes::implementation_blog::router())
                .merge(routes::journal::router())
                .merge(routes::report_baseline::router())
                .merge(routes::report::router())
                .merge(routes::content_plan::router())
                .merge(routes::forecasting::router())
                .merge(routes::forecast_aladdin::router())
                .merge(routes::forecast_learning::router())
                .merge(routes::forecast_campaign_lock::router())
                .merge(routes::content_plan_calendar::router())
                .merge(routes::yandex::router())
                .merge(routes::direct_import::router())
                .merge(routes::direct_campaign_status::router())
                .merge(routes::direct_ad_links::router())
                .fallback(|| async { ApiError::NotFound })
                .layer(axum::middleware::from_fn(request_log::log_request)),
        )
        .with_state(state)
        .layer(
            ServiceBuilder::new()
                .layer(SetRequestIdLayer::new(request_id.clone(), MakeRequestUuid))
                .layer(TraceLayer::new_for_http())
                .layer(PropagateRequestIdLayer::new(request_id))
                .layer(axum::middleware::from_fn(request_timeout)),
        )
        .layer(DefaultBodyLimit::max(BODY_LIMIT_BYTES));
    match cors {
        Some(cors) => app.layer(cors),
        None => app,
    }
}

async fn request_timeout(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    let long_crawl = req.method() == axum::http::Method::POST
        && matches!(
            req.uri().path().split('/').collect::<Vec<_>>().as_slice(),
            [
                "",
                "api",
                "projects",
                _,
                "traffic-readiness",
                "webmaster",
                "pages" | "audit"
            ]
        );
    let limit = Duration::from_secs(if long_crawl { 55 } else { 30 });
    match tokio::time::timeout(limit, next.run(req)).await {
        Ok(response) => response,
        Err(_) => StatusCode::REQUEST_TIMEOUT.into_response(),
    }
}

/// Credentialed CORS for the configured origins (web and API on different subdomains).
fn cors_layer(origins: &[String]) -> Option<CorsLayer> {
    let origins: Vec<HeaderValue> = origins
        .iter()
        .filter_map(|o| HeaderValue::from_str(o.trim().trim_end_matches('/')).ok())
        .collect();
    if origins.is_empty() {
        return None;
    }
    Some(
        CorsLayer::new()
            .allow_origin(AllowOrigin::list(origins))
            .allow_credentials(true)
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::PATCH,
                Method::DELETE,
            ])
            .allow_headers([header::CONTENT_TYPE, header::IF_MATCH])
            .max_age(Duration::from_secs(600)),
    )
}

/// Serve until Ctrl-C / SIGTERM, then drain in-flight requests.
pub async fn serve(listener: tokio::net::TcpListener, app: Router) -> std::io::Result<()> {
    serve_until(listener, app, shutdown_signal()).await
}

/// Serve until `shutdown` completes, then drain in-flight requests (`guru-api serve` also stops the job worker).
pub async fn serve_until(
    listener: tokio::net::TcpListener,
    app: Router,
    shutdown: impl std::future::Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await
}

/// Completes on Ctrl-C or SIGTERM.
pub async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = term => {} }
    tracing::info!("shutdown signal received");
}

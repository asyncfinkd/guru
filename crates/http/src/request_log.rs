//! One `tracing` event per `/api` request after the response: method, route, path, status,
//! duration, request id and the user when known. In production these JSON lines go from journald
//! to Loki (docs/DEPLOY.md). Bodies and query strings are never logged.

use std::sync::{Arc, OnceLock};
use std::time::Instant;

use axum::extract::{MatchedPath, OriginalUri, Request};
use axum::middleware::Next;
use axum::response::Response;
use uuid::Uuid;

/// Filled by the `CurrentUser` extractor so the log line carries the user id.
#[derive(Clone, Default)]
pub struct UserSlot(Arc<OnceLock<Uuid>>);

impl UserSlot {
    pub fn set(&self, user_id: Uuid) {
        let _ = self.0.set(user_id);
    }
}

pub async fn log_request(mut req: Request, next: Next) -> Response {
    let started = Instant::now();
    let slot = UserSlot::default();
    req.extensions_mut().insert(slot.clone());
    let method = req.method().clone();
    // Inside the nested `/api` router `uri()` has the prefix stripped; log the full path.
    let path = req
        .extensions()
        .get::<OriginalUri>()
        .map_or_else(|| req.uri().path().to_owned(), |o| o.0.path().to_owned());
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map(|m| m.as_str().to_owned());
    let request_id = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);

    let response = next.run(req).await;

    let status = response.status().as_u16();
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let user_id = slot.0.get().map(Uuid::to_string);
    let route = route.as_deref().unwrap_or("-");
    let request_id = request_id.as_deref().unwrap_or("-");
    let user_id = user_id.as_deref().unwrap_or("-");
    if response.status().is_server_error() {
        tracing::warn!(%method, route, path, status, duration_ms, request_id, user_id, "request");
    } else {
        tracing::info!(%method, route, path, status, duration_ms, request_id, user_id, "request");
    }
    response
}

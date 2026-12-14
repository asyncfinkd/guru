//! One `tracing` event per `/api` request after the response: method, path, status, duration,
//! request id, the user when known and, for every method except GET, the request body with
//! secrets masked. In production these JSON lines go from journald to Loki (docs/DEPLOY.md).
//! Query strings and manual business-confirmation bodies are never logged.

use std::sync::{Arc, OnceLock};
use std::time::Instant;

use axum::body::Body;
use axum::extract::{OriginalUri, Request};
use axum::http::{Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use serde_json::Value;
use uuid::Uuid;

/// Longest body text kept in a log line; longer bodies are cut and marked.
const MAX_LOGGED_BODY_CHARS: usize = 4000;

/// Shown instead of the value of any key that looks like a secret.
const MASK: &str = "***";

/// Filled by the `CurrentUser` extractor so the log line carries the user id.
#[derive(Clone, Default)]
pub struct UserSlot(Arc<OnceLock<Uuid>>);

impl UserSlot {
    pub fn set(&self, user_id: Uuid) {
        let _ = self.0.set(user_id);
    }
}

macro_rules! log_line {
    ($level:ident, $body:expr, $($field:tt)*) => {
        match $body {
            Some(request_body) => tracing::$level!($($field)*, request_body, "request"),
            None => tracing::$level!($($field)*, "request"),
        }
    };
}

pub async fn log_request(req: Request, next: Next) -> Response {
    let started = Instant::now();
    let slot = UserSlot::default();
    let (mut parts, body) = req.into_parts();
    parts.extensions.insert(slot.clone());
    let method = parts.method.clone();
    // Inside the nested `/api` router `uri` has the prefix stripped; log the full path.
    let path = parts
        .extensions
        .get::<OriginalUri>()
        .map_or_else(|| parts.uri.path().to_owned(), |o| o.0.path().to_owned());
    let request_id = parts
        .headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);

    let (req, request_body) = if method == Method::GET {
        (Request::from_parts(parts, body), None)
    } else {
        // Same limit the extractors enforce (`DefaultBodyLimit`), so nothing new is rejected.
        let Ok(bytes) = axum::body::to_bytes(body, crate::BODY_LIMIT_BYTES).await else {
            return (StatusCode::PAYLOAD_TOO_LARGE, "request body too large").into_response();
        };
        let logged = logs_body(&path).then(|| body_for_log(&bytes)).flatten();
        (Request::from_parts(parts, Body::from(bytes)), logged)
    };

    let response = next.run(req).await;

    let status = response.status().as_u16();
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let user_id = slot.0.get().map(Uuid::to_string);
    let request_id = request_id.as_deref().unwrap_or("-");
    let user_id = user_id.as_deref().unwrap_or("-");
    if response.status().is_server_error() {
        log_line!(warn, request_body, %method, path, status, duration_ms, request_id, user_id);
    } else {
        log_line!(info, request_body, %method, path, status, duration_ms, request_id, user_id);
    }
    response
}

fn logs_body(path: &str) -> bool {
    !(path.starts_with("/api/projects/")
        && (path.ends_with("/evaluation/business") || path.ends_with("/evaluation/business/close")))
}

/// The body as it goes into the log: JSON with secrets masked, a size note for anything else,
/// nothing for an empty body.
fn body_for_log(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() {
        return None;
    }
    let text = match serde_json::from_slice::<Value>(bytes) {
        Ok(mut json) => {
            mask_secrets(&mut json);
            json.to_string()
        }
        Err(_) => format!("<{} bytes, not JSON>", bytes.len()),
    };
    Some(truncate(text))
}

/// Replace the value of every key that names a password, token, secret or API key, at any depth.
fn mask_secrets(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for (key, v) in map.iter_mut() {
                if is_secret_key(key) {
                    *v = Value::String(MASK.to_owned());
                } else {
                    mask_secrets(v);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(mask_secrets),
        _ => {}
    }
}

fn is_secret_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase().replace(['_', '-'], "");
    ["password", "token", "secret", "apikey"]
        .iter()
        .any(|s| key.contains(s))
}

fn truncate(text: String) -> String {
    if text.chars().count() <= MAX_LOGGED_BODY_CHARS {
        return text;
    }
    let cut: String = text.chars().take(MAX_LOGGED_BODY_CHARS).collect();
    format!("{cut}… (truncated)")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn manual_business_payloads_are_excluded_from_request_logs() {
        assert!(!logs_body("/api/projects/project-id/evaluation/business"));
        assert!(!logs_body(
            "/api/projects/project-id/evaluation/business/close"
        ));
        assert!(logs_body("/api/projects/project-id/evaluation/imports"));
    }

    #[test]
    fn masks_secrets_at_any_depth() {
        let body = json!({
            "email": "a@b.c",
            "password": "hunter2",
            "nested": {"newPassword": "x", "api_key": "k", "items": [{"refresh_token": "t"}]},
            "name": "Имя"
        });
        let logged: Value =
            serde_json::from_str(&body_for_log(body.to_string().as_bytes()).unwrap()).unwrap();
        assert_eq!(
            logged,
            json!({
                "email": "a@b.c",
                "password": "***",
                "nested": {"newPassword": "***", "api_key": "***", "items": [{"refresh_token": "***"}]},
                "name": "Имя"
            })
        );
    }

    #[test]
    fn empty_and_non_json_bodies() {
        assert_eq!(body_for_log(b""), None);
        assert_eq!(
            body_for_log(b"password=hunter2").as_deref(),
            Some("<16 bytes, not JSON>")
        );
    }

    #[test]
    fn long_bodies_are_cut() {
        let long = json!({ "text": "я".repeat(MAX_LOGGED_BODY_CHARS * 2) }).to_string();
        let logged = body_for_log(long.as_bytes()).unwrap();
        assert!(logged.ends_with("… (truncated)"));
        assert_eq!(
            logged.chars().count(),
            MAX_LOGGED_BODY_CHARS + "… (truncated)".chars().count()
        );
    }
}

//! Activity log middleware: every `/api` request (GET included) becomes one `activity_log` row
//! with a plain-language `message` («кто что сделал») and the technical details.
//!
//! Writing is asynchronous: the response goes out first, the row is written by a spawned task.
//! A failed write is reported via `tracing` and never affects the response.

use std::sync::{Arc, OnceLock};
use std::time::Instant;

use axum::extract::{MatchedPath, OriginalUri, Request, State};
use axum::http::{HeaderMap, Method, header};
use axum::middleware::Next;
use axum::response::Response;
use axum_extra::extract::cookie::CookieJar;
use chrono::Utc;
use guru_db::activity::NewActivity;
use guru_db::sessions::SessionUser;
use guru_domain::activity::{Actor, action_for, message};
use uuid::Uuid;

use crate::AppState;
use crate::extract::CurrentUser;

/// Filled by the `CurrentUser` extractor so the log knows the user without another query.
#[derive(Clone, Default)]
pub struct UserSlot(Arc<OnceLock<SessionUser>>);

impl UserSlot {
    pub fn set(&self, u: &CurrentUser) {
        let _ = self.0.set(SessionUser {
            session_id: Uuid::nil(),
            user_id: u.id,
            email: u.email.clone(),
            name: u.name.clone(),
        });
    }
}

pub async fn log_request(State(state): State<AppState>, mut req: Request, next: Next) -> Response {
    let started = Instant::now();
    let at = Utc::now();
    let slot = UserSlot::default();
    req.extensions_mut().insert(slot.clone());
    let method = req.method().clone();
    // Inside the nested `/api` router `uri()` has the prefix stripped; log the full one.
    let uri = req
        .extensions()
        .get::<OriginalUri>()
        .map_or_else(|| req.uri().clone(), |o| o.0.clone());
    let path = uri.path().to_owned();
    let query = uri.query().map(str::to_owned);
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map(|m| m.as_str().to_owned());
    let headers = req.headers();
    let ip = client_ip(headers);
    let user_agent = header_str(headers, header::USER_AGENT.as_str());
    let request_id = header_str(headers, "x-request-id");
    let token_hash = session_token_hash(headers);

    // Logout deletes the session, so resolve who it was before the handler runs.
    let pre_user = if method == Method::POST && route.as_deref() == Some("/api/auth/logout") {
        find_user(&state, token_hash.as_deref()).await
    } else {
        None
    };

    let response = next.run(req).await;

    let status = response.status().as_u16();
    let duration_ms = i32::try_from(started.elapsed().as_millis()).unwrap_or(i32::MAX);
    // Login / register: the user is known only from the session cookie the response sets.
    let new_token_hash = session_token_hash_from_set_cookie(response.headers());
    let project_id = project_id(route.as_deref(), &path);
    let pool = state.pool.clone();

    tokio::spawn(async move {
        let user = match pre_user.or_else(|| slot.0.get().cloned()) {
            Some(u) => Some(u),
            None => {
                let hash = new_token_hash.or(token_hash);
                find_user_in(&pool, hash.as_deref()).await
            }
        };
        let action = action_for(method.as_str(), route.as_deref());
        let actor = match &user {
            Some(u) => Actor::User {
                name: &u.name,
                email: &u.email,
            },
            None => Actor::Guest,
        };
        let row = NewActivity {
            at,
            message: message(&actor, &action, status),
            action: action.slug.to_owned(),
            user_id: user.as_ref().map(|u| u.user_id),
            user_email: user.as_ref().map(|u| u.email.clone()),
            user_name: user.as_ref().map(|u| u.name.clone()),
            project_id,
            method: method.to_string(),
            path,
            route,
            query,
            status: i16::try_from(status).unwrap_or(i16::MAX),
            duration_ms,
            ip,
            user_agent,
            request_id,
        };
        if let Err(e) = guru_db::activity::insert(&pool, &row).await {
            tracing::warn!(error = %e, action = row.action, "activity log write failed");
        }
    });

    response
}

async fn find_user(state: &AppState, hash: Option<&[u8]>) -> Option<SessionUser> {
    find_user_in(&state.pool, hash).await
}

async fn find_user_in(pool: &sqlx::PgPool, hash: Option<&[u8]>) -> Option<SessionUser> {
    let hash = hash?;
    match guru_db::sessions::find_user(pool, hash).await {
        Ok(u) => u,
        Err(e) => {
            tracing::warn!(error = %e, "activity log: session lookup failed");
            None
        }
    }
}

fn session_token_hash(headers: &HeaderMap) -> Option<Vec<u8>> {
    CookieJar::from_headers(headers)
        .get(guru_auth::SESSION_COOKIE)
        .map(|c| guru_auth::hash_session_token(c.value()))
}

fn session_token_hash_from_set_cookie(headers: &HeaderMap) -> Option<Vec<u8>> {
    let prefix = format!("{}=", guru_auth::SESSION_COOKIE);
    headers
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .filter_map(|v| v.split(';').next()?.trim().strip_prefix(&prefix))
        .find(|token| !token.is_empty())
        .map(guru_auth::hash_session_token)
}

fn header_str(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.chars().take(500).collect())
}

/// nginx sets `X-Real-IP` / `X-Forwarded-For`; the API itself listens on localhost only.
fn client_ip(headers: &HeaderMap) -> Option<String> {
    header_str(headers, "x-real-ip").or_else(|| {
        header_str(headers, "x-forwarded-for")
            .and_then(|v| v.split(',').next().map(|s| s.trim().to_owned()))
    })
}

/// `/api/projects/{id}/…` → the `{id}` segment of the actual path.
fn project_id(route: Option<&str>, path: &str) -> Option<Uuid> {
    let route = route?;
    let pos = route.split('/').position(|s| s == "{id}")?;
    if !route.starts_with("/api/projects/") {
        return None;
    }
    path.split('/').nth(pos)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_id_from_path() {
        let id = Uuid::now_v7();
        assert_eq!(
            project_id(
                Some("/api/projects/{id}/goals"),
                &format!("/api/projects/{id}/goals")
            ),
            Some(id)
        );
        assert_eq!(project_id(Some("/api/projects"), "/api/projects"), None);
        assert_eq!(project_id(None, "/api/x"), None);
    }
}

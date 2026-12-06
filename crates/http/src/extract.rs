//! Request extractors.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::extract::cookie::CookieJar;
use chrono::Utc;
use uuid::Uuid;

use crate::AppState;
use crate::error::ApiError;

/// The authenticated user. Rejects with 401 when the session cookie is missing, unknown or expired.
#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    /// `admin` (every project) or `user` (own organizations only).
    pub role: String,
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar
            .get(guru_auth::SESSION_COOKIE)
            .map(|c| c.value().to_owned())
            .ok_or(ApiError::Unauthenticated)?;
        let hash = guru_auth::hash_session_token(&token);
        let expires = Utc::now() + chrono::Duration::days(guru_auth::SESSION_TTL_DAYS);
        let user = guru_db::sessions::touch(&state.pool, &hash, expires)
            .await?
            .ok_or(ApiError::Unauthenticated)?;
        let user = CurrentUser {
            id: user.user_id,
            email: user.email,
            name: user.name,
            role: user.role,
        };
        // Tell the request log who made this request.
        if let Some(slot) = parts.extensions.get::<crate::request_log::UserSlot>() {
            slot.set(user.id);
        }
        Ok(user)
    }
}

/// Parse an `If-Match` header carrying a project version, e.g. `"3"` or `3`.
pub fn if_match_version(parts: &axum::http::HeaderMap) -> Result<i64, ApiError> {
    let raw = parts
        .get(axum::http::header::IF_MATCH)
        .ok_or(ApiError::PreconditionRequired)?;
    raw.to_str()
        .ok()
        .map(|s| s.trim().trim_start_matches("W/").trim_matches('"'))
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| {
            ApiError::validation("If-Match", "Некорректная версия в заголовке If-Match.")
        })
}

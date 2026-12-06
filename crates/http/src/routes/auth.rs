use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/auth/me", get(me))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RegisterRequest {
    pub email: String,
    pub name: String,
    pub password: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Me {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    /// `admin` sees and edits every project; `user` only the projects of their own organizations.
    pub role: String,
}

fn credential_error(err: guru_auth::CredentialError) -> ApiError {
    use guru_auth::CredentialError as E;
    match err {
        E::InvalidEmail => ApiError::validation("email", "Некорректный email."),
        E::EmptyName => ApiError::validation("name", "Укажите имя."),
        E::PasswordTooShort => ApiError::validation(
            "password",
            format!(
                "Пароль должен быть не короче {} символов.",
                guru_auth::PASSWORD_MIN_CHARS
            ),
        ),
        E::PasswordTooLong => ApiError::validation("password", "Пароль слишком длинный."),
    }
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> ApiResult<T> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))
}

async fn start_session(state: &AppState, jar: CookieJar, user_id: Uuid) -> ApiResult<CookieJar> {
    let (token, hash) = guru_auth::new_session_token();
    let expires = Utc::now() + chrono::Duration::days(guru_auth::SESSION_TTL_DAYS);
    guru_db::sessions::create(&state.pool, user_id, &hash, expires).await?;
    let cookie = Cookie::build((guru_auth::SESSION_COOKIE, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(state.config.cookie_secure)
        .max_age(time::Duration::days(guru_auth::SESSION_TTL_DAYS));
    Ok(jar.add(cookie))
}

/// Create an account (when signup is enabled) and sign in.
#[utoipa::path(post, path = "/api/auth/register", tag = "auth", request_body = RegisterRequest,
    responses((status = 201, body = Me), (status = 403, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn register(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<RegisterRequest>,
) -> ApiResult<(StatusCode, CookieJar, Json<Me>)> {
    if !state.config.allow_signup {
        return Err(ApiError::SignupDisabled);
    }
    let email = guru_auth::normalize_email(&req.email).map_err(credential_error)?;
    let name = guru_auth::normalize_name(&req.name).map_err(credential_error)?;
    guru_auth::validate_password(&req.password).map_err(credential_error)?;
    let password = req.password;
    let hash = blocking(move || guru_auth::hash_password(&password)).await?;

    let user = guru_db::users::create_with_personal_org(&state.pool, &email, &name, &hash)
        .await
        .map_err(|e| {
            if guru_db::is_unique_violation(&e, guru_db::users::EMAIL_UNIQUE) {
                ApiError::EmailTaken
            } else {
                e.into()
            }
        })?;
    let jar = start_session(&state, jar, user.id).await?;
    Ok((
        StatusCode::CREATED,
        jar,
        Json(Me {
            id: user.id,
            email: user.email,
            name: user.name,
            role: user.role,
        }),
    ))
}

/// Sign in with email and password; sets the session cookie.
#[utoipa::path(post, path = "/api/auth/login", tag = "auth", request_body = LoginRequest,
    responses((status = 200, body = Me), (status = 401, body = ErrorBody)))]
pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<LoginRequest>,
) -> ApiResult<(CookieJar, Json<Me>)> {
    let password = req.password;
    let user = match guru_auth::normalize_email(&req.email) {
        Ok(email) => guru_db::users::find_by_email(&state.pool, &email).await?,
        Err(_) => None,
    };
    let Some(user) = user else {
        blocking(move || guru_auth::burn_password_check(&password)).await?;
        return Err(ApiError::InvalidCredentials);
    };
    let phc = user.password_hash.clone();
    if !blocking(move || guru_auth::verify_password(&password, &phc)).await? {
        return Err(ApiError::InvalidCredentials);
    }
    let jar = start_session(&state, jar, user.id).await?;
    Ok((
        jar,
        Json(Me {
            id: user.id,
            email: user.email,
            name: user.name,
            role: user.role,
        }),
    ))
}

/// End the current session. Idempotent.
#[utoipa::path(post, path = "/api/auth/logout", tag = "auth", responses((status = 204)))]
pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> ApiResult<(StatusCode, CookieJar)> {
    if let Some(cookie) = jar.get(guru_auth::SESSION_COOKIE) {
        guru_db::sessions::delete_by_token(
            &state.pool,
            &guru_auth::hash_session_token(cookie.value()),
        )
        .await?;
    }
    let jar = jar.remove(Cookie::build(guru_auth::SESSION_COOKIE).path("/"));
    Ok((StatusCode::NO_CONTENT, jar))
}

/// The signed-in user.
#[utoipa::path(get, path = "/api/auth/me", tag = "auth", responses((status = 200, body = Me), (status = 401, body = ErrorBody)))]
pub async fn me(user: CurrentUser) -> Json<Me> {
    Json(Me {
        id: user.id,
        email: user.email,
        name: user.name,
        role: user.role,
    })
}

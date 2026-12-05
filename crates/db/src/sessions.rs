use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::new_id;

/// The user behind a valid session.
#[derive(Debug, Clone, FromRow)]
pub struct SessionUser {
    pub session_id: Uuid,
    pub user_id: Uuid,
    pub email: String,
    pub name: String,
}

pub async fn create(
    pool: &PgPool,
    user_id: Uuid,
    token_hash: &[u8],
    expires_at: DateTime<Utc>,
) -> Result<Uuid, sqlx::Error> {
    let id = new_id();
    sqlx::query(
        "insert into sessions (id, token_hash, user_id, expires_at) values ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(token_hash)
    .bind(user_id)
    .bind(expires_at)
    .execute(pool)
    .await?;
    Ok(id)
}

/// Look up an unexpired session and slide its expiry forward.
pub async fn touch(
    pool: &PgPool,
    token_hash: &[u8],
    new_expires_at: DateTime<Utc>,
) -> Result<Option<SessionUser>, sqlx::Error> {
    sqlx::query_as(
        "update sessions s set last_seen_at = now(), expires_at = greatest(s.expires_at, $2)
         from users u
         where s.token_hash = $1 and s.expires_at > now() and u.id = s.user_id
         returning s.id as session_id, u.id as user_id, u.email, u.name",
    )
    .bind(token_hash)
    .bind(new_expires_at)
    .fetch_optional(pool)
    .await
}

/// Look up the user behind an unexpired session without touching it (used by the activity log).
pub async fn find_user(
    pool: &PgPool,
    token_hash: &[u8],
) -> Result<Option<SessionUser>, sqlx::Error> {
    sqlx::query_as(
        "select s.id as session_id, u.id as user_id, u.email, u.name
         from sessions s join users u on u.id = s.user_id
         where s.token_hash = $1 and s.expires_at > now()",
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await
}

pub async fn delete_by_token(pool: &PgPool, token_hash: &[u8]) -> Result<(), sqlx::Error> {
    sqlx::query("delete from sessions where token_hash = $1")
        .bind(token_hash)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_expired(pool: &PgPool) -> Result<u64, sqlx::Error> {
    Ok(
        sqlx::query("delete from sessions where expires_at <= now()")
            .execute(pool)
            .await?
            .rows_affected(),
    )
}

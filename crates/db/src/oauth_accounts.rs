//! Yandex OAuth grants of a project and the started authorizations (docs/integrations/yandex.md). Token columns
//! hold sealed bytes only; sealing and opening happen in the HTTP layer with the server key. Reads are scoped by
//! membership; writes run after the route checked access (`require_project`) or on a row it already read.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct Account {
    pub id: Uuid,
    pub project_id: Uuid,
    pub source: String,
    pub client_id: String,
    pub account_id: String,
    pub login: String,
    pub role: String,
    pub representative: String,
    pub scopes: String,
    pub access_token: Vec<u8>,
    pub refresh_token: Vec<u8>,
    pub expires_at: DateTime<Utc>,
    pub status: String,
    pub resource_id: Option<String>,
    pub resource_name: Option<String>,
    pub resource_owner: Option<String>,
    pub resource_target: Option<String>,
    pub access: Option<String>,
    pub checked_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub updated_at: DateTime<Utc>,
}

const COLUMNS: &str = "a.id, a.project_id, a.source, a.client_id, a.account_id, a.login, a.role, a.representative,
    a.scopes, a.access_token, a.refresh_token, a.expires_at, a.status, a.resource_id, a.resource_name,
    a.resource_owner, a.resource_target, a.access, a.checked_at, a.last_error, a.updated_at";

/// A new grant to store (sealed tokens prepared for `id`).
#[derive(Debug, Clone)]
pub struct NewGrant<'a> {
    pub id: Uuid,
    pub project_id: Uuid,
    pub source: &'a str,
    pub connected_by: Uuid,
    pub client_id: &'a str,
    pub account_id: &'a str,
    pub login: &'a str,
    pub role: &'a str,
    pub representative: &'a str,
    pub scopes: &'a str,
    pub access_token: &'a [u8],
    pub refresh_token: &'a [u8],
    pub expires_at: DateTime<Utc>,
}

pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<Account>, sqlx::Error> {
    sqlx::query_as(&format!(
        "select {COLUMNS} from oauth_accounts a where a.project_id = $1 and {} order by a.source",
        project_access("a.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    source: &str,
) -> Result<Option<Account>, sqlx::Error> {
    sqlx::query_as(&format!(
        "select {COLUMNS} from oauth_accounts a where a.project_id = $1 and a.source = $2 and {}",
        project_access("a.project_id", "$3")
    ))
    .bind(project_id)
    .bind(source)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// Replaces the project's grant for the source: a new authorization starts unbound.
pub async fn replace(pool: &PgPool, g: &NewGrant<'_>) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("delete from oauth_accounts where project_id = $1 and source = $2")
        .bind(g.project_id)
        .bind(g.source)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "insert into oauth_accounts (id, project_id, source, connected_by, client_id, account_id, login, role,
            representative, scopes, access_token, refresh_token, expires_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
    )
    .bind(g.id)
    .bind(g.project_id)
    .bind(g.source)
    .bind(g.connected_by)
    .bind(g.client_id)
    .bind(g.account_id)
    .bind(g.login)
    .bind(g.role)
    .bind(g.representative)
    .bind(g.scopes)
    .bind(g.access_token)
    .bind(g.refresh_token)
    .bind(g.expires_at)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

/// Stores refreshed tokens of a grant.
pub async fn update_tokens(
    pool: &PgPool,
    id: Uuid,
    access_token: &[u8],
    refresh_token: &[u8],
    expires_at: DateTime<Utc>,
    scopes: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update oauth_accounts set access_token = $2, refresh_token = $3, expires_at = $4, scopes = $5,
            status = 'authorized', updated_at = now() where id = $1",
    )
    .bind(id)
    .bind(access_token)
    .bind(refresh_token)
    .bind(expires_at)
    .bind(scopes)
    .execute(pool)
    .await?;
    Ok(())
}

/// Yandex refused the grant: «Авторизовать заново».
pub async fn mark_reauthorize(pool: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update oauth_accounts set status = 'reauthorize', last_error = 'authorization_revoked', updated_at = now()
         where id = $1",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Binds the confirmed project resource; access is confirmed now.
pub async fn bind_resource(
    pool: &PgPool,
    id: Uuid,
    resource_id: &str,
    name: &str,
    owner: &str,
    target: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update oauth_accounts set resource_id = $2, resource_name = $3, resource_owner = $4, resource_target = $5,
            access = 'available', checked_at = now(), last_error = null, updated_at = now() where id = $1",
    )
    .bind(id)
    .bind(resource_id)
    .bind(name)
    .bind(owner)
    .bind(target)
    .execute(pool)
    .await?;
    Ok(())
}

/// Records the result of a check: `access` changes only when the check decided it; `error` replaces the last one.
pub async fn note_check(
    pool: &PgPool,
    id: Uuid,
    access: Option<&str>,
    error: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update oauth_accounts set access = coalesce($2, access), last_error = $3, checked_at = now(),
            updated_at = now() where id = $1",
    )
    .bind(id)
    .bind(access)
    .bind(error)
    .execute(pool)
    .await?;
    Ok(())
}

/// Removes the grant; returns it so the caller can revoke the token at Yandex.
pub async fn delete(
    pool: &PgPool,
    project_id: Uuid,
    source: &str,
) -> Result<Option<Account>, sqlx::Error> {
    sqlx::query_as(&format!(
        "delete from oauth_accounts a where a.project_id = $1 and a.source = $2 returning {COLUMNS}"
    ))
    .bind(project_id)
    .bind(source)
    .fetch_optional(pool)
    .await
}

#[derive(Debug, Clone, FromRow)]
pub struct State {
    pub binding_hash: Vec<u8>,
    pub project_id: Uuid,
    pub user_id: Uuid,
    pub source: String,
    pub code_verifier: String,
    pub expires_at: DateTime<Utc>,
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_state(
    pool: &PgPool,
    state_hash: &[u8],
    binding_hash: &[u8],
    project_id: Uuid,
    user_id: Uuid,
    source: &str,
    code_verifier: &str,
    expires_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into oauth_states (state_hash, binding_hash, project_id, user_id, source, code_verifier, expires_at)
         values ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(state_hash)
    .bind(binding_hash)
    .bind(project_id)
    .bind(user_id)
    .bind(source)
    .bind(code_verifier)
    .bind(expires_at)
    .execute(pool)
    .await?;
    Ok(())
}

/// Takes a state once: it is deleted whether or not it is still valid.
pub async fn take_state(pool: &PgPool, state_hash: &[u8]) -> Result<Option<State>, sqlx::Error> {
    sqlx::query_as(
        "delete from oauth_states where state_hash = $1
         returning binding_hash, project_id, user_id, source, code_verifier, expires_at",
    )
    .bind(state_hash)
    .fetch_optional(pool)
    .await
}

/// Started authorizations of a user that are still open (limits parallel attempts).
pub async fn open_states(pool: &PgPool, user_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "select count(*) from oauth_states where user_id = $1 and expires_at > now()",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
}

pub async fn delete_expired_states(pool: &PgPool) -> Result<u64, sqlx::Error> {
    Ok(
        sqlx::query("delete from oauth_states where expires_at <= now()")
            .execute(pool)
            .await?
            .rows_affected(),
    )
}

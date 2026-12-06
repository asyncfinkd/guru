use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::new_id;

#[derive(Debug, Clone, FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub password_hash: String,
    /// `admin` or `user`.
    pub role: String,
    pub created_at: DateTime<Utc>,
}

pub const EMAIL_UNIQUE: &str = "users_email_lower_key";

/// Create a user together with a personal organization where they are owner. One transaction.
pub async fn create_with_personal_org(
    pool: &PgPool,
    email: &str,
    name: &str,
    password_hash: &str,
) -> Result<UserRow, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let user: UserRow = sqlx::query_as(
        "insert into users (id, email, name, password_hash) values ($1, $2, $3, $4)
         returning id, email, name, password_hash, role, created_at",
    )
    .bind(new_id())
    .bind(email)
    .bind(name)
    .bind(password_hash)
    .fetch_one(&mut *tx)
    .await?;

    let org_id = new_id();
    sqlx::query("insert into organizations (id, name) values ($1, $2)")
        .bind(org_id)
        .bind(name)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "insert into memberships (organization_id, user_id, role) values ($1, $2, 'owner')",
    )
    .bind(org_id)
    .bind(user.id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(user)
}

pub async fn find_by_email(pool: &PgPool, email: &str) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as(
        "select id, email, name, password_hash, role, created_at from users where lower(email) = lower($1)",
    )
    .bind(email)
    .fetch_optional(pool)
    .await
}

/// Sets the account role (`admin` sees every project, `user` only its own). Returns false when no such email.
pub async fn set_role(pool: &PgPool, email: &str, role: &str) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "update users set role = $2, updated_at = now() where lower(email) = lower($1)",
    )
    .bind(email)
    .bind(role)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// The organization new projects go to: the user's oldest membership.
pub async fn default_organization(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "select organization_id from memberships where user_id = $1 order by created_at, organization_id limit 1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

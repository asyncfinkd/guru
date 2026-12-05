//! Activity log: one row per API request («кто что сделал»).

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::new_id;

/// A row to write. Built by the HTTP layer after the response is ready.
#[derive(Debug, Clone, Default)]
pub struct NewActivity {
    /// When the request arrived (rows are written later, asynchronously).
    pub at: DateTime<Utc>,
    pub user_id: Option<Uuid>,
    pub user_email: Option<String>,
    pub user_name: Option<String>,
    pub project_id: Option<Uuid>,
    pub action: String,
    pub message: String,
    pub method: String,
    pub path: String,
    pub route: Option<String>,
    pub query: Option<String>,
    pub status: i16,
    pub duration_ms: i32,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub request_id: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ActivityRow {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub user_id: Option<Uuid>,
    pub user_email: Option<String>,
    pub user_name: Option<String>,
    pub project_id: Option<Uuid>,
    pub action: String,
    pub message: String,
    pub method: String,
    pub path: String,
    pub route: Option<String>,
    pub query: Option<String>,
    pub status: i16,
    pub duration_ms: i32,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub request_id: Option<String>,
}

pub async fn insert(pool: &PgPool, a: &NewActivity) -> Result<Uuid, sqlx::Error> {
    let id = new_id();
    sqlx::query(
        "insert into activity_log (id, created_at, user_id, user_email, user_name, project_id, action, message,
                                   method, path, route, query, status, duration_ms, ip, user_agent, request_id)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)",
    )
    .bind(id)
    .bind(a.at)
    .bind(a.user_id)
    .bind(&a.user_email)
    .bind(&a.user_name)
    .bind(a.project_id)
    .bind(&a.action)
    .bind(&a.message)
    .bind(&a.method)
    .bind(&a.path)
    .bind(&a.route)
    .bind(&a.query)
    .bind(a.status)
    .bind(a.duration_ms)
    .bind(&a.ip)
    .bind(&a.user_agent)
    .bind(&a.request_id)
    .execute(pool)
    .await?;
    Ok(id)
}

/// Newest first.
pub async fn list_recent(pool: &PgPool, limit: i64) -> Result<Vec<ActivityRow>, sqlx::Error> {
    sqlx::query_as(
        "select id, created_at, user_id, user_email, user_name, project_id, action, message, method, path,
                route, query, status, duration_ms, ip, user_agent, request_id
         from activity_log order by created_at desc, id desc limit $1",
    )
    .bind(limit)
    .fetch_all(pool)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[sqlx::test(migrator = "crate::MIGRATOR")]
    async fn insert_and_list(pool: PgPool) {
        let a = NewActivity {
            at: Utc::now(),
            action: "projects.list".into(),
            message: "სტუმარი — პროექტების სიის ნახვა (ვერ მოხერხდა: საჭიროა სისტემაში შესვლა)"
                .into(),
            method: "GET".into(),
            path: "/api/projects".into(),
            route: Some("/api/projects".into()),
            status: 401,
            duration_ms: 3,
            ..Default::default()
        };
        let id = insert(&pool, &a).await.unwrap();
        let rows = list_recent(&pool, 10).await.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, id);
        assert_eq!(rows[0].action, "projects.list");
        assert_eq!(rows[0].status, 401);
        assert!(rows[0].user_id.is_none());
    }
}

//! Company Gate 2 recrawl tasks. Membership and the Webmaster binding are checked by the route.

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, FromRow)]
pub struct Task {
    pub url: String,
    pub task_id: Uuid,
    pub status: String,
}

pub async fn list(
    pool: &PgPool,
    project_id: Uuid,
    user_id: &str,
    host_id: &str,
    urls: &[&str],
) -> Result<Vec<Task>, sqlx::Error> {
    sqlx::query_as(
        "select url, task_id, status from company_webmaster_recrawls
         where project_id = $1 and user_id = $2 and host_id = $3 and url = any($4)",
    )
    .bind(project_id)
    .bind(user_id)
    .bind(host_id)
    .bind(urls)
    .fetch_all(pool)
    .await
}

pub async fn accept(
    pool: &PgPool,
    project_id: Uuid,
    user_id: &str,
    host_id: &str,
    url: &str,
    task_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into company_webmaster_recrawls (project_id, user_id, host_id, url, task_id, status)
         values ($1, $2, $3, $4, $5, 'queued')
         on conflict (project_id, user_id, host_id, url_key) do update
         set task_id = excluded.task_id, status = excluded.status
         where company_webmaster_recrawls.url = excluded.url
           and company_webmaster_recrawls.task_id <> excluded.task_id",
    )
    .bind(project_id)
    .bind(user_id)
    .bind(host_id)
    .bind(url)
    .bind(task_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn refresh(
    pool: &PgPool,
    project_id: Uuid,
    user_id: &str,
    host_id: &str,
    task: &Task,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update company_webmaster_recrawls set status = $6
         where project_id = $1 and user_id = $2 and host_id = $3 and url = $4 and task_id = $5
           and status = 'queued'",
    )
    .bind(project_id)
    .bind(user_id)
    .bind(host_id)
    .bind(&task.url)
    .bind(task.task_id)
    .bind(&task.status)
    .execute(pool)
    .await?;
    Ok(())
}

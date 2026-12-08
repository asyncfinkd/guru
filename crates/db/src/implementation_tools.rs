//! Gate 3 company 5A tools: the chosen services. Reads are scoped by membership; writes run after the route checked
//! access (`require_project`).

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct Row {
    pub tool: String,
    pub service: String,
}

pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    scope: &str,
) -> Result<Vec<Row>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select t.tool, t.service from implementation_tools t
          where t.project_id = $1 and t.scope = $3 and {} order by t.tool",
        project_access("t.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(scope)
    .fetch_all(pool)
    .await
}

/// Saves the chosen service; `None` removes it.
pub async fn set_service(
    pool: &PgPool,
    project_id: Uuid,
    scope: &str,
    tool: &str,
    service: Option<&str>,
) -> Result<(), sqlx::Error> {
    match service {
        Some(service) => {
            sqlx::query(
                "insert into implementation_tools (project_id, scope, tool, service) values ($1, $2, $3, $4)
                 on conflict (project_id, scope, tool) do update set service = excluded.service,
                   updated_at = now()",
            )
            .bind(project_id)
            .bind(scope)
            .bind(tool)
            .bind(service)
            .execute(pool)
            .await?;
        }
        None => {
            sqlx::query(
                "delete from implementation_tools where project_id = $1 and scope = $2 and tool = $3",
            )
            .bind(project_id)
            .bind(scope)
            .bind(tool)
            .execute(pool)
            .await?;
        }
    }
    Ok(())
}

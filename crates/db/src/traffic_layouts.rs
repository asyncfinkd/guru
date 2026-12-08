//! Gate 2 «Изменить»: a project's own step layouts of the company services and the values of the fields the user
//! gave its steps (`guru_domain::traffic_layout`). Reads are scoped by membership; writes run after the route
//! checked access (`require_project`).

use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct SavedLayout {
    pub service_id: String,
    /// `guru_domain::traffic_layout::Layout`.
    pub layout: Json<serde_json::Value>,
    /// Step id → field id → text.
    pub field_values: Json<serde_json::Value>,
}

/// Every saved layout of the project.
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<SavedLayout>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select l.service_id, l.layout, l.field_values from traffic_step_layouts l
          where l.project_id = $1 and {} order by l.service_id",
        project_access("l.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Saves a service's layout with its field values.
pub async fn save(
    pool: &PgPool,
    project_id: Uuid,
    service_id: &str,
    layout: &serde_json::Value,
    field_values: &serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into traffic_step_layouts (project_id, service_id, layout, field_values)
         values ($1, $2, $3, $4)
         on conflict (project_id, service_id) do update set layout = excluded.layout,
           field_values = excluded.field_values, updated_at = now()",
    )
    .bind(project_id)
    .bind(service_id)
    .bind(Json(layout))
    .bind(Json(field_values))
    .execute(pool)
    .await?;
    Ok(())
}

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

/// Layout replacement, including the marks it removes or restores.
pub struct Replacement<'a> {
    pub layout: &'a serde_json::Value,
    pub fields: &'a serde_json::Value,
    pub keep: &'a [String],
    pub restore: Option<(&'a str, &'a str)>,
}

/// Replaces the layout only if it and its values still match the original snapshot.
pub async fn replace(
    pool: &PgPool,
    project_id: Uuid,
    service: &str,
    previous: Option<&SavedLayout>,
    next: Replacement<'_>,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let saved = sqlx::query_as::<_, (Uuid,)>(
        "insert into traffic_step_layouts as l (project_id, service_id, layout, field_values)
         select $1, $2, $3, $4 where $5::jsonb is null or exists (
             select 1 from traffic_step_layouts where project_id = $1 and service_id = $2
         )
         on conflict (project_id, service_id) do update set layout = excluded.layout,
              field_values = excluded.field_values, updated_at = now()
          where l.layout = $5 and l.field_values = $6
         returning project_id",
    )
    .bind(project_id)
    .bind(service)
    .bind(Json(next.layout))
    .bind(Json(next.fields))
    .bind(previous.map(|row| &row.layout))
    .bind(previous.map(|row| &row.field_values))
    .fetch_optional(&mut *tx)
    .await?;
    if saved.is_none() {
        return Ok(false);
    }
    crate::traffic_services::retain(&mut *tx, project_id, service, next.keep).await?;
    if let Some((step, result)) = next.restore {
        crate::traffic_services::set_on(&mut *tx, project_id, service, step, Some((result, "")))
            .await?;
    }
    tx.commit().await?;
    Ok(true)
}

/// Changes one field against the layout that was validated, without replacing other values.
pub async fn set_field(
    pool: &PgPool,
    project_id: Uuid,
    service: &str,
    layout: &Json<serde_json::Value>,
    step: &str,
    field: &str,
    value: &str,
) -> Result<bool, sqlx::Error> {
    let saved = sqlx::query_as::<_, (Uuid,)>(
        "update traffic_step_layouts set
            field_values = (case when jsonb_typeof(field_values) = 'object'
                                 then field_values else '{}'::jsonb end)
                           || jsonb_build_object($4::text,
                                (case when jsonb_typeof(field_values -> $4::text) = 'object'
                                      then field_values -> $4::text else '{}'::jsonb end)
                                || jsonb_build_object($5::text, $6::text)),
            updated_at = now()
          where project_id = $1 and service_id = $2 and layout = $3
         returning project_id",
    )
    .bind(project_id)
    .bind(service)
    .bind(layout)
    .bind(step)
    .bind(field)
    .bind(value)
    .fetch_optional(pool)
    .await?;
    Ok(saved.is_some())
}

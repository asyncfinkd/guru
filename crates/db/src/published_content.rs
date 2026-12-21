//! Explicit Gate 1 snapshot and latest read-only Gate 2 observation, scoped by project and page.
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool, Postgres, Transaction, types::JsonValue};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, FromRow)]
pub struct SnapshotRow {
    pub section: String,
    pub url: String,
    pub fields: JsonValue,
    pub confirmed_at: DateTime<Utc>,
}

pub async fn snapshots(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    scope: &str,
) -> Result<Vec<SnapshotRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select distinct on (s.section) s.section, s.url, s.fields, s.confirmed_at from published_content_confirmations s
         where s.project_id=$1 and s.scope=$3 and {} order by s.section,s.confirmed_at desc,s.id desc", project_access("s.project_id", "$2")
    ))).bind(project).bind(user).bind(scope).fetch_all(pool).await
}

async fn insert(
    tx: &mut Transaction<'_, Postgres>,
    project: Uuid,
    scope: &str,
    section: &str,
    url: &str,
    fields: &JsonValue,
) -> Result<(), sqlx::Error> {
    sqlx::query("insert into published_content_confirmations(id,project_id,scope,section,url,fields) values($1,$2,$3,$4,$5,$6)")
        .bind(crate::new_id()).bind(project).bind(scope).bind(section).bind(url).bind(fields).execute(&mut **tx).await?;
    Ok(())
}

/// The explicit product section decision and the reviewed version are committed together. A concurrent edit
/// of the stored page must be reviewed again before confirming its fields.
pub async fn confirm_product(
    pool: &PgPool,
    project: Uuid,
    product: Uuid,
    section: &str,
    original: &crate::site_product_pages::ProductPageRow,
    url: &str,
    fields: &JsonValue,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let touched = sqlx::query("update site_product_pages set decisions=decisions || jsonb_build_object($3::text,'implemented'::text),updated_at=now()
        where project_id=$1 and product_id=$2 and fields=$4 and conditions=$5")
        .bind(project).bind(product).bind(section).bind(&original.fields).bind(&original.conditions).execute(&mut *tx).await?;
    if touched.rows_affected() != 1 {
        return Ok(false);
    }
    insert(
        &mut tx,
        project,
        &format!("product:{product}"),
        section,
        url,
        fields,
    )
    .await?;
    tx.commit().await?;
    Ok(true)
}

pub async fn confirm_catalog(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    original_fields: &JsonValue,
    url: &str,
    fields: &JsonValue,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let saved: Option<JsonValue> = sqlx::query_scalar(
        "select fields from site_audit_pages where project_id=$1 and card='catalog-hub' for update",
    )
    .bind(project)
    .fetch_optional(&mut *tx)
    .await?;
    if saved.unwrap_or_else(|| serde_json::json!({})) != *original_fields {
        return Ok(false);
    }
    let touched = sqlx::query(sqlx::AssertSqlSafe(format!("insert into site_audit_cards (project_id,card,decision) select $1,'catalog-hub','implemented' where {}
        on conflict (project_id,card) do update set decision=excluded.decision,updated_at=now()", project_access("$1", "$2"))))
        .bind(project).bind(user).execute(&mut *tx).await?;
    if touched.rows_affected() != 1 {
        return Ok(false);
    }
    insert(&mut tx, project, "catalog", "catalog-hub", url, fields).await?;
    tx.commit().await?;
    Ok(true)
}

pub async fn latest(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    scope: &str,
) -> Result<Option<JsonValue>, sqlx::Error> {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("select c.observation from published_content_checks c where c.project_id=$1 and c.scope=$3 and {}",project_access("c.project_id","$2"))))
        .bind(project).bind(user).bind(scope).fetch_optional(pool).await
}

pub async fn save(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    scope: &str,
    at: DateTime<Utc>,
    observation: &JsonValue,
) -> Result<(), sqlx::Error> {
    sqlx::query(sqlx::AssertSqlSafe(format!("insert into published_content_checks as c(project_id,scope,checked_at,observation)
        select $1,$3,$4,$5 where {} on conflict(project_id,scope) do update set checked_at=excluded.checked_at,observation=excluded.observation
        where c.checked_at<=excluded.checked_at",project_access("$1","$2"))))
        .bind(project).bind(user).bind(scope).bind(at).bind(observation).execute(pool).await?;
    Ok(())
}

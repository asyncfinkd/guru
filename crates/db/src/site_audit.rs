//! Gate 1 «Структура сайта — аудит · Компания»: card decisions and audited pages. Scoped by membership in every query.

use sqlx::types::JsonValue;
use sqlx::{Executor, FromRow, PgPool, Postgres};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct DecisionRow {
    pub card: String,
    pub decision: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct PageRow {
    pub card: String,
    pub page_needed: String,
    /// Text by domain-validated key.
    pub fields: JsonValue,
    /// Domain `Case` list.
    pub cases: JsonValue,
    /// Chosen page keys of «Пагинация + перелинковка».
    pub links: JsonValue,
    /// The selection confirmed by «Подтвердить готовность».
    pub links_approved: Option<JsonValue>,
}

pub async fn decisions(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<DecisionRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.card, c.decision from site_audit_cards c where c.project_id = $1 and {}",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn pages(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<PageRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select p.card, p.page_needed, p.fields, p.cases, p.links, p.links_approved from site_audit_pages p where p.project_id = $1 and {}",
        project_access("p.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// `None` clears the decision. False when the user has no access.
pub async fn set_decision(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    card: &str,
    decision: Option<&str>,
) -> Result<bool, sqlx::Error> {
    set_decision_on(pool, user_id, project_id, card, decision).await
}

async fn set_decision_on<'e>(
    executor: impl Executor<'e, Database = Postgres>,
    user_id: Uuid,
    project_id: Uuid,
    card: &str,
    decision: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let row = sqlx::query_as::<_, (Uuid,)>(sqlx::AssertSqlSafe(format!(
        "insert into site_audit_cards as c (project_id, card, decision) select $1, $3, $4 where {}
         on conflict (project_id, card) do update set decision = excluded.decision, updated_at = now() returning project_id",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(card)
    .bind(decision)
    .fetch_optional(executor)
    .await?;
    Ok(row.is_some())
}

/// Commits a decision and its confirming field together, or neither when access is lost.
pub async fn set_decision_with_field(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    card: &str,
    decision: &str,
    field: (&str, &str),
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !set_decision_on(&mut *tx, user_id, project_id, card, Some(decision)).await?
        || !set_field_on(&mut *tx, user_id, project_id, card, field.0, field.1).await?
    {
        return Ok(false);
    }
    tx.commit().await?;
    Ok(true)
}

/// Upserts the page row and applies `set` (an SQL assignment over `$4`).
async fn upsert(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    card: &str,
    insert: (&str, &str),
    set: &str,
    value: JsonValue,
) -> Result<bool, sqlx::Error> {
    let (column, expr) = insert;
    Ok(sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into site_audit_pages as p (project_id, card, {column}) select $1, $3, {expr} where {}
         on conflict (project_id, card) do update set {set}, updated_at = now()",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(card)
    .bind(value)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

pub async fn set_needed(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    card: &str,
    needed: &str,
) -> Result<bool, sqlx::Error> {
    upsert(
        pool,
        user_id,
        project_id,
        card,
        ("page_needed", "$4 #>> '{}'"),
        "page_needed = excluded.page_needed",
        JsonValue::String(needed.to_owned()),
    )
    .await
}

pub async fn set_field(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    card: &str,
    key: &str,
    value: &str,
) -> Result<bool, sqlx::Error> {
    set_field_on(pool, user_id, project_id, card, key, value).await
}

async fn set_field_on<'e>(
    executor: impl Executor<'e, Database = Postgres>,
    user_id: Uuid,
    project_id: Uuid,
    card: &str,
    key: &str,
    value: &str,
) -> Result<bool, sqlx::Error> {
    let row = sqlx::query_as::<_, (Uuid,)>(sqlx::AssertSqlSafe(format!(
        "insert into site_audit_pages as p (project_id, card, fields) select $1, $3, jsonb_build_object($4::text, $5::text)
          where {}
         on conflict (project_id, card) do update set fields = p.fields || excluded.fields, updated_at = now() returning project_id",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(card)
    .bind(key)
    .bind(value)
    .fetch_optional(executor)
    .await?;
    Ok(row.is_some())
}

/// Updates the repeatable cases only if the stored JSON matches the editor's snapshot.
pub async fn set_cases(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    card: &str,
    previous: &JsonValue,
    cases: &JsonValue,
) -> Result<bool, sqlx::Error> {
    let saved = sqlx::query_as::<_, (Uuid,)>(sqlx::AssertSqlSafe(format!(
        "insert into site_audit_pages as p (project_id, card, cases)
         select $1, $3, $4 where {} and ($5 = '[]'::jsonb or exists (
             select 1 from site_audit_pages where project_id = $1 and card = $3
         ))
         on conflict (project_id, card) do update set cases = excluded.cases, updated_at = now()
          where p.cases = $5
         returning project_id",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(card)
    .bind(cases)
    .bind(previous)
    .fetch_optional(pool)
    .await?;
    Ok(saved.is_some())
}

/// Replaces the chosen links; a confirmation of another selection no longer applies and is dropped.
pub async fn set_links(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    card: &str,
    links: JsonValue,
) -> Result<bool, sqlx::Error> {
    upsert(
        pool,
        user_id,
        project_id,
        card,
        ("links", "$4"),
        "links = excluded.links,
         links_approved = case when p.links_approved = excluded.links then p.links_approved end",
        links,
    )
    .await
}

/// «Подтвердить готовность»: confirms the current selection.
pub async fn approve_links(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    card: &str,
) -> Result<bool, sqlx::Error> {
    upsert(
        pool,
        user_id,
        project_id,
        card,
        ("links_approved", "$4"),
        "links_approved = p.links",
        JsonValue::Array(Vec::new()),
    )
    .await
}

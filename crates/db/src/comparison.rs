//! Gate 1 «Сравнение проектов · Компания»: competitors and the search state of company phrases. Scoped by
//! membership in every query.

use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::{new_id, project_access};

#[derive(Debug, Clone, FromRow)]
pub struct CompetitorRow {
    pub id: Uuid,
    pub name: String,
    pub domain: String,
    pub site_domain: String,
    pub kind: Option<String>,
    pub found: Vec<String>,
    pub serp_title: String,
    pub serp_description: String,
    pub positioning: String,
    pub strengths: String,
    pub weaknesses: String,
    pub takeaway: String,
    pub differentiate: String,
}

const COMPETITOR: &str =
    "c.id, c.name, c.domain, c.site_domain, c.kind, c.found, c.serp_title, c.serp_description,
    c.positioning, c.strengths, c.weaknesses, c.takeaway, c.differentiate";

/// Competitors not deleted by the user, oldest first (hidden ones included; the caller filters by phrases).
pub async fn competitors(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<CompetitorRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COMPETITOR} from company_competitors c
          where c.project_id = $1 and c.deleted_at is null and {}
          order by c.created_at, c.id",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

#[derive(Debug, Clone, FromRow)]
pub struct PhraseRow {
    pub key: String,
    pub relevance: Option<String>,
    pub finished: bool,
    pub selected: bool,
}

pub async fn phrases(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<PhraseRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select p.key, p.relevance, p.finished, p.selected from company_search_phrases p
          where p.project_id = $1 and {}",
        project_access("p.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub struct NewCompetitor<'a> {
    pub name: &'a str,
    pub domain: &'a str,
    pub site_domain: &'a str,
    pub kind: &'a str,
    pub serp_title: &'a str,
    pub key: &'a str,
}

/// Add a competitor found by `key` and make that phrase not finished. `None` when the project is not accessible.
pub async fn add(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    c: NewCompetitor<'_>,
) -> Result<Option<Uuid>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let id = new_id();
    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into company_competitors (id, project_id, name, domain, site_domain, kind, found, serp_title)
         select $3, $1, $4, $5, $6, $7, array[$8], $9 where {}",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .bind(c.name)
    .bind(c.domain)
    .bind(c.site_domain)
    .bind(c.kind)
    .bind(c.key)
    .bind(c.serp_title)
    .execute(&mut *tx)
    .await?;
    if done.rows_affected() == 0 {
        return Ok(None);
    }
    unfinish(&mut tx, project_id, c.key).await?;
    tx.commit().await?;
    Ok(Some(id))
}

async fn unfinish(
    tx: &mut Transaction<'_, Postgres>,
    project_id: Uuid,
    key: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into company_search_phrases (project_id, key) values ($1, $2)
         on conflict (project_id, key) do update set finished = false, updated_at = now()",
    )
    .bind(project_id)
    .bind(key)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Mark a competitor found / not found by `key`; a change makes the phrase not finished.
/// `None` when the competitor is not in the project; `Some(changed)` otherwise.
pub async fn set_found(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    competitor_id: Uuid,
    key: &str,
    found: bool,
) -> Result<Option<bool>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let current: Option<(Vec<String>,)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.found from company_competitors c
          where c.id = $3 and c.project_id = $1 and c.deleted_at is null and {} for update",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(competitor_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((mut keys,)) = current else {
        return Ok(None);
    };
    if keys.iter().any(|k| k == key) == found {
        return Ok(Some(false));
    }
    if found {
        keys.push(key.to_string());
    } else {
        keys.retain(|k| k != key);
    }
    sqlx::query("update company_competitors set found = $2, updated_at = now() where id = $1")
        .bind(competitor_id)
        .bind(&keys)
        .execute(&mut *tx)
        .await?;
    unfinish(&mut tx, project_id, key).await?;
    tx.commit().await?;
    Ok(Some(true))
}

/// Set one text column (`column` comes from the domain's field list) or `kind`. `false` when not found.
pub async fn set_column(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    competitor_id: Uuid,
    column: &'static str,
    value: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
        "update company_competitors c set {column} = $4, updated_at = now()
          where c.id = $3 and c.project_id = $1 and c.deleted_at is null and {}",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(competitor_id)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() > 0)
}

/// Domain as typed and its normalized form together.
pub async fn set_domain(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    competitor_id: Uuid,
    domain: &str,
    site_domain: &str,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
        "update company_competitors c set domain = $4, site_domain = $5, updated_at = now()
          where c.id = $3 and c.project_id = $1 and c.deleted_at is null and {}",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(competitor_id)
    .bind(domain)
    .bind(site_domain)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() > 0)
}

/// «Удалить»: hide the competitor, keeping its data.
pub async fn delete(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    competitor_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
        "update company_competitors c set deleted_at = now(), updated_at = now()
          where c.id = $3 and c.project_id = $1 and c.deleted_at is null and {}",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(competitor_id)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() > 0)
}

/// Change the search state of one phrase; `None` keeps a value. `false` when the project is not accessible.
pub async fn set_phrase(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    key: &str,
    relevance: Option<Option<&str>>,
    finished: Option<bool>,
    selected: Option<bool>,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into company_search_phrases (project_id, key, relevance, finished, selected)
         select $1, $3, case when $4 then $5 else null end, coalesce($6, false), coalesce($7, false) where {}
         on conflict (project_id, key) do update set
           relevance = case when $4 then excluded.relevance else company_search_phrases.relevance end,
           finished = coalesce($6, company_search_phrases.finished),
           selected = coalesce($7, company_search_phrases.selected),
           updated_at = now()",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(key)
    .bind(relevance.is_some())
    .bind(relevance.flatten())
    .bind(finished)
    .bind(selected)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() > 0)
}

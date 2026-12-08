//! Gate 0 «Сегментация · Компания». Scoped by membership in every query.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::catalog::UpdateOutcome;
use crate::goals::ActivationRules;
use crate::{is_unique_violation, new_id, project_access};

/// Unique index on active segment names.
pub const NAME_UNIQUE: &str = "company_segments_active_name_key";

#[derive(Debug, Clone, FromRow)]
pub struct SegmentRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: Option<String>,
    pub geography: Option<String>,
    pub demographics: Option<String>,
    pub psychographics: Option<String>,
    pub behavior: Option<String>,
    pub need_response: Option<String>,
    pub unified: Option<String>,
    pub is_primary: bool,
    pub archived_at: Option<DateTime<Utc>>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

const COLUMNS: &str = "s.id, s.project_id, s.name, s.geography, s.demographics, s.psychographics, s.behavior, \
     s.need_response, s.unified, s.is_primary, s.archived_at, s.version, s.created_at, s.updated_at";

/// Validated segment fields.
pub struct SegmentValues<'a> {
    pub name: Option<&'a str>,
    pub geography: Option<&'a str>,
    pub demographics: Option<&'a str>,
    pub psychographics: Option<&'a str>,
    pub behavior: Option<&'a str>,
    pub need_response: Option<&'a str>,
    pub unified: Option<&'a str>,
}

pub enum ActivateOutcome {
    Done(Box<SegmentRow>),
    LimitReached,
    /// An active segment already has this name.
    NameTaken,
    NotFound,
}

pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<SegmentRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from company_segments s where s.project_id = $1 and {} order by s.created_at, s.id",
        project_access("s.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

async fn get(
    conn: &mut PgConnection,
    project_id: Uuid,
    id: Uuid,
) -> Result<Option<SegmentRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from company_segments s where s.id = $2 and s.project_id = $1"
    )))
    .bind(project_id)
    .bind(id)
    .fetch_optional(conn)
    .await
}

async fn lock_project(
    conn: &mut PgConnection,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let found: Option<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select p.id from projects p where p.id = $1 and {} for update",
        project_access("p.id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(conn)
    .await?;
    Ok(found.is_some())
}

async fn active_count(conn: &mut PgConnection, project_id: Uuid) -> Result<usize, sqlx::Error> {
    let n: i64 = sqlx::query_scalar(
        "select count(*) from company_segments where project_id = $1 and archived_at is null",
    )
    .bind(project_id)
    .fetch_one(conn)
    .await?;
    Ok(usize::try_from(n).unwrap_or(usize::MAX))
}

pub async fn create(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    rules: &ActivationRules,
    v: SegmentValues<'_>,
) -> Result<ActivateOutcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(ActivateOutcome::NotFound);
    }
    let active = active_count(&mut tx, project_id).await?;
    if !(rules.can_activate)(active) {
        return Ok(ActivateOutcome::LimitReached);
    }
    let inserted = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into company_segments as s (id, project_id, name, geography, demographics, psychographics, behavior,
             need_response, unified, is_primary)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) returning {COLUMNS}"
    )))
    .bind(new_id())
    .bind(project_id)
    .bind(v.name)
    .bind(v.geography)
    .bind(v.demographics)
    .bind(v.psychographics)
    .bind(v.behavior)
    .bind(v.need_response)
    .bind(v.unified)
    .bind((rules.becomes_primary)(active))
    .fetch_one(&mut *tx)
    .await;
    match inserted {
        Ok(row) => {
            tx.commit().await?;
            Ok(ActivateOutcome::Done(Box::new(row)))
        }
        Err(e) if is_unique_violation(&e, NAME_UNIQUE) => Ok(ActivateOutcome::NameTaken),
        Err(e) => Err(e),
    }
}

/// Replace the fields of an active segment (compare-and-swap on `version`).
/// A duplicate active name surfaces as a unique violation on [`NAME_UNIQUE`].
pub async fn update(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
    expected_version: i64,
    v: SegmentValues<'_>,
) -> Result<UpdateOutcome<SegmentRow>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let updated: Option<SegmentRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update company_segments s set name = $5, geography = $6, demographics = $7, psychographics = $8,
             behavior = $9, need_response = $10, unified = $11, version = s.version + 1, updated_at = now()
          where s.id = $3 and s.project_id = $1 and s.version = $4 and s.archived_at is null and {}
          returning {COLUMNS}",
        project_access("s.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .bind(expected_version)
    .bind(v.name)
    .bind(v.geography)
    .bind(v.demographics)
    .bind(v.psychographics)
    .bind(v.behavior)
    .bind(v.need_response)
    .bind(v.unified)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(row) = updated {
        tx.commit().await?;
        return Ok(UpdateOutcome::Updated(row));
    }
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(UpdateOutcome::NotFound);
    }
    Ok(match get(&mut tx, project_id, id).await? {
        Some(row) if row.archived_at.is_none() => UpdateOutcome::VersionMismatch(row),
        _ => UpdateOutcome::NotFound,
    })
}

/// «Сделать основным». `false` when not an active segment of the project.
pub async fn make_primary(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(false);
    }
    match get(&mut tx, project_id, id).await? {
        Some(s) if s.archived_at.is_none() => {
            if !s.is_primary {
                sqlx::query(
                    "update company_segments set is_primary = false, version = version + 1, updated_at = now()
                      where project_id = $1 and is_primary",
                )
                .bind(project_id)
                .execute(&mut *tx)
                .await?;
                sqlx::query(
                    "update company_segments set is_primary = true, version = version + 1, updated_at = now() where id = $1",
                )
                .bind(id)
                .execute(&mut *tx)
                .await?;
            }
            tx.commit().await?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// «Удалить» (archive); the oldest remaining active segment becomes primary if needed.
pub async fn archive(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(false);
    }
    let done = sqlx::query(
        "update company_segments set archived_at = now(), is_primary = false, version = version + 1, updated_at = now()
          where id = $2 and project_id = $1 and archived_at is null",
    )
    .bind(project_id)
    .bind(id)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        == 1;
    if done {
        sqlx::query(
            "update company_segments set is_primary = true, version = version + 1, updated_at = now()
              where id = (select id from company_segments where project_id = $1 and archived_at is null
                           order by created_at, id limit 1)
                and not exists (select 1 from company_segments where project_id = $1 and is_primary)",
        )
        .bind(project_id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
    }
    Ok(done)
}

/// «Восстановить» an archived segment.
pub async fn restore(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
    rules: &ActivationRules,
) -> Result<ActivateOutcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(ActivateOutcome::NotFound);
    }
    match get(&mut tx, project_id, id).await? {
        Some(s) if s.archived_at.is_some() => {}
        _ => return Ok(ActivateOutcome::NotFound),
    }
    let active = active_count(&mut tx, project_id).await?;
    if !(rules.can_activate)(active) {
        return Ok(ActivateOutcome::LimitReached);
    }
    let restored = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update company_segments s set archived_at = null, is_primary = $3, version = s.version + 1, updated_at = now()
          where s.id = $2 and s.project_id = $1 returning {COLUMNS}"
    )))
    .bind(project_id)
    .bind(id)
    .bind((rules.becomes_primary)(active))
    .fetch_one(&mut *tx)
    .await;
    match restored {
        Ok(row) => {
            tx.commit().await?;
            Ok(ActivateOutcome::Done(Box::new(row)))
        }
        Err(e) if is_unique_violation(&e, NAME_UNIQUE) => Ok(ActivateOutcome::NameTaken),
        Err(e) => Err(e),
    }
}

//! Gate 3 company Search drafts. Phrase keys reference the existing company semantics.

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{new_id, project_access};

#[derive(Debug, FromRow)]
pub struct Group {
    pub id: Uuid,
    pub intent: String,
    pub version: i64,
    pub phrase_keys: Vec<String>,
}

pub async fn groups(pool: &PgPool, user: Uuid, project: Uuid) -> Result<Vec<Group>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select g.id, g.intent, g.version, array_agg(p.phrase_key order by p.position) as phrase_keys
         from company_search_groups g
         join company_search_group_phrases p on (p.project_id, p.group_id) = (g.project_id, g.id)
         where g.project_id = $1 and {}
         group by g.project_id, g.id order by g.id",
        project_access("g.project_id", "$2")
    )))
    .bind(project)
    .bind(user)
    .fetch_all(pool)
    .await
}

/// Atomically replace one draft's selections. The project/key uniqueness constraint
/// prevents different drafts from claiming the same phrase in concurrent requests.
pub async fn save(
    pool: &PgPool,
    project: Uuid,
    intent: &str,
    phrases: &[String],
    current: Option<(Uuid, i64)>,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let id = match current {
        Some((id, version)) => {
            let updated = sqlx::query(
                "update company_search_groups set version = version + 1
                 where project_id = $1 and id = $2 and version = $3",
            )
            .bind(project)
            .bind(id)
            .bind(version)
            .execute(&mut *tx)
            .await?;
            if updated.rows_affected() == 0 {
                return Ok(false);
            }
            sqlx::query(
                "delete from company_search_group_phrases where project_id = $1 and group_id = $2",
            )
            .bind(project)
            .bind(id)
            .execute(&mut *tx)
            .await?;
            id
        }
        None => {
            let id = new_id();
            sqlx::query(
                "insert into company_search_groups (project_id, id, intent) values ($1, $2, $3)",
            )
            .bind(project)
            .bind(id)
            .bind(intent)
            .execute(&mut *tx)
            .await?;
            id
        }
    };
    sqlx::query(
        "insert into company_search_group_phrases (project_id, group_id, phrase_key, position)
         select $1, $2, phrase, position
         from unnest($3::text[]) with ordinality as p(phrase, position)
         order by phrase collate \"C\"",
    )
    .bind(project)
    .bind(id)
    .bind(phrases)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

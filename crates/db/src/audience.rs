//! Gate 1 «Целевая аудитория · Компания»: audience portraits and offer/CTA approvals. Scoped by membership
//! in every query.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::{new_id, project_access};

#[derive(Debug, Clone, FromRow)]
pub struct PortraitRow {
    pub id: Uuid,
    pub company_segment_id: Option<Uuid>,
    pub name: String,
    pub who: String,
    pub jtbd: String,
    pub problem: String,
    pub criteria: String,
    pub objections: String,
    pub value: String,
    pub manual: Vec<String>,
}

const PORTRAIT: &str = "a.id, a.company_segment_id, a.name, a.who, a.jtbd, a.problem, a.criteria, \
     a.objections, a.value, a.manual";

/// Portraits of the project, in tab order.
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<PortraitRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {PORTRAIT} from audience_segments a where a.project_id = $1 and {} order by a.position, a.id",
        project_access("a.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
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

/// Linking outcome for a new portrait or a changed link.
#[derive(Debug, PartialEq, Eq)]
pub enum LinkOutcome {
    Done,
    NotFound,
    /// Not an active company segment of the project.
    SourceUnavailable,
    /// Another portrait is linked to it.
    SourceTaken,
}

async fn check_source(
    conn: &mut PgConnection,
    project_id: Uuid,
    portrait: Option<Uuid>,
    source: Uuid,
) -> Result<LinkOutcome, sqlx::Error> {
    let active: bool = sqlx::query_scalar(
        "select exists(select 1 from company_segments where id = $1 and project_id = $2 and archived_at is null)",
    )
    .bind(source)
    .bind(project_id)
    .fetch_one(&mut *conn)
    .await?;
    if !active {
        return Ok(LinkOutcome::SourceUnavailable);
    }
    let taken: bool = sqlx::query_scalar(
        "select exists(select 1 from audience_segments
            where project_id = $1 and company_segment_id = $2 and id is distinct from $3)",
    )
    .bind(project_id)
    .bind(source)
    .bind(portrait)
    .fetch_one(&mut *conn)
    .await?;
    Ok(if taken {
        LinkOutcome::SourceTaken
    } else {
        LinkOutcome::Done
    })
}

/// «+ Добавить сегмент» (no source) or «+ <company segment>» (linked), appended last.
pub async fn create(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    source: Option<Uuid>,
) -> Result<LinkOutcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(LinkOutcome::NotFound);
    }
    if let Some(source) = source {
        let outcome = check_source(&mut tx, project_id, None, source).await?;
        if outcome != LinkOutcome::Done {
            return Ok(outcome);
        }
    }
    sqlx::query(
        "insert into audience_segments (id, project_id, company_segment_id, position)
         values ($1, $2, $3, (select coalesce(max(position), 0) + 1 from audience_segments where project_id = $2))",
    )
    .bind(new_id())
    .bind(project_id)
    .bind(source)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(LinkOutcome::Done)
}

/// Values of a «Дублировать сегмент» copy: every field hand-edited, unlinked.
pub struct Copy<'a> {
    pub name: &'a str,
    pub who: &'a str,
    pub jtbd: &'a str,
    pub problem: &'a str,
    pub criteria: &'a str,
    pub objections: &'a str,
    pub value: &'a str,
}

/// Inserts the copy right after the original. False when the original is not found.
pub async fn duplicate(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
    copy: &Copy<'_>,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(false);
    }
    let position: Option<i64> = sqlx::query_scalar(
        "select position from audience_segments where id = $1 and project_id = $2",
    )
    .bind(id)
    .bind(project_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(position) = position else {
        return Ok(false);
    };
    sqlx::query("update audience_segments set position = position + 1 where project_id = $1 and position > $2")
        .bind(project_id)
        .bind(position)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "insert into audience_segments
            (id, project_id, position, name, who, jtbd, problem, criteria, objections, value, manual)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
                 array['name', 'who', 'need', 'jtbd', 'problem', 'criteria', 'objections', 'value'])",
    )
    .bind(new_id())
    .bind(project_id)
    .bind(position + 1)
    .bind(copy.name)
    .bind(copy.who)
    .bind(copy.jtbd)
    .bind(copy.problem)
    .bind(copy.criteria)
    .bind(copy.objections)
    .bind(copy.value)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

/// «Удалить сегмент». False when not found.
pub async fn remove(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
        "delete from audience_segments a where a.id = $3 and a.project_id = $1 and {}",
        project_access("a.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() > 0)
}

/// Stores one field and marks it hand-edited. `column` comes from `AudienceField::column`.
pub async fn set_field(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
    column: &'static str,
    value: &str,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
        "update audience_segments a set {column} = $4, updated_at = now(),
             manual = case when $5 = any(a.manual) then a.manual else a.manual || $5 end
          where a.id = $3 and a.project_id = $1 and {}",
        project_access("a.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .bind(value)
    .bind(column)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() > 0)
}

/// «Связать с сегментом компании»; `None` unlinks.
pub async fn link(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
    source: Option<Uuid>,
) -> Result<LinkOutcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(LinkOutcome::NotFound);
    }
    let current: Option<Option<Uuid>> = sqlx::query_scalar(
        "select company_segment_id from audience_segments where id = $1 and project_id = $2",
    )
    .bind(id)
    .bind(project_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(current) = current else {
        return Ok(LinkOutcome::NotFound);
    };
    if current == source {
        return Ok(LinkOutcome::Done);
    }
    if let Some(source) = source {
        let outcome = check_source(&mut tx, project_id, Some(id), source).await?;
        if outcome != LinkOutcome::Done {
            return Ok(outcome);
        }
    }
    sqlx::query(
        "update audience_segments set company_segment_id = $2, updated_at = now() where id = $1",
    )
    .bind(id)
    .bind(source)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(LinkOutcome::Done)
}

#[derive(Debug, Clone, FromRow)]
pub struct VersionRow {
    pub offer_id: Uuid,
    pub field: String,
    pub value: Option<String>,
    pub rational: Option<String>,
    pub irrational: Option<String>,
    pub social: Option<String>,
    pub origin: String,
    pub reason: Option<String>,
    pub audience_jtbd: Option<String>,
    pub audience_problem: Option<String>,
    pub audience_criteria: Option<String>,
    pub audience_objections: Option<String>,
    pub approved_at: DateTime<Utc>,
}

/// Offer and CTA versions of the project's offers, oldest first.
pub async fn versions(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<VersionRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select v.offer_id, v.field, v.value, v.rational, v.irrational, v.social, v.origin, v.reason,
                v.audience_jtbd, v.audience_problem, v.audience_criteria, v.audience_objections, v.approved_at
           from company_offer_versions v join company_offers o on o.id = v.offer_id
          where o.project_id = $1 and {}
          order by v.approved_at, v.id",
        project_access("o.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// The portrait's need at the moment an offer is approved.
pub struct Need<'a> {
    pub jtbd: &'a str,
    pub problem: &'a str,
    pub criteria: &'a str,
    pub objections: &'a str,
}

/// The approved column and the three lenses of an offer.
type Wordings = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// An offer or CTA wording approved in the portrait.
pub struct Approval<'a> {
    pub offer_id: Uuid,
    /// From `OfferWording::column`.
    pub column: &'static str,
    pub value: &'a str,
    pub reason: &'a str,
    /// Offer approvals only.
    pub need: Option<&'a Need<'a>>,
}

/// «Утвердить»: writes the offer's wording and appends a version unless the text is unchanged.
/// False when the offer is not found.
pub async fn approve(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    a: &Approval<'_>,
) -> Result<bool, sqlx::Error> {
    let Approval {
        offer_id,
        column,
        value,
        reason,
        need,
    } = *a;
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(false);
    }
    let current: Option<Wordings> =
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "select {column}, rational, irrational, social from company_offers where id = $1 and project_id = $2"
        )))
        .bind(offer_id)
        .bind(project_id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some((before, rational, irrational, social)) = current else {
        return Ok(false);
    };
    if before.as_deref().unwrap_or("") == value {
        return Ok(true);
    }
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update company_offers set {column} = $2, version = version + 1, updated_at = now() where id = $1"
    )))
    .bind(offer_id)
    .bind(value)
    .execute(&mut *tx)
    .await?;
    let lenses = column == "unified";
    sqlx::query(
        "insert into company_offer_versions
            (id, offer_id, field, value, rational, irrational, social, origin, reason,
             audience_jtbd, audience_problem, audience_criteria, audience_objections)
         values ($1, $2, $3, $4, $5, $6, $7, 'gate1-target-audience', $8, $9, $10, $11, $12)",
    )
    .bind(new_id())
    .bind(offer_id)
    .bind(column)
    .bind(value)
    .bind(rational.filter(|_| lenses))
    .bind(irrational.filter(|_| lenses))
    .bind(social.filter(|_| lenses))
    .bind(reason)
    .bind(need.map(|n| n.jtbd))
    .bind(need.map(|n| n.problem))
    .bind(need.map(|n| n.criteria))
    .bind(need.map(|n| n.objections))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

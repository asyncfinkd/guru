//! Gate 0 «Оффер и CTA · Компания». Scoped by membership in every query.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::{new_id, project_access};

#[derive(Debug, Clone, FromRow)]
pub struct OfferRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub segment_id: Option<Uuid>,
    pub rational: Option<String>,
    pub irrational: Option<String>,
    pub social: Option<String>,
    pub unified: Option<String>,
    pub cta_primary: Option<String>,
    pub cta_secondary: Option<String>,
    pub cta_alternative: Option<String>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

const COLUMNS: &str = "o.id, o.project_id, o.segment_id, o.rational, o.irrational, o.social, o.unified, \
     o.cta_primary, o.cta_secondary, o.cta_alternative, o.version, o.created_at, o.updated_at";

/// Validated offer values.
pub struct OfferValues<'a> {
    pub segment_id: Option<Uuid>,
    pub rational: Option<&'a str>,
    pub irrational: Option<&'a str>,
    pub social: Option<&'a str>,
    pub unified: Option<&'a str>,
    pub cta_primary: Option<&'a str>,
    pub cta_secondary: Option<&'a str>,
    pub cta_alternative: Option<&'a str>,
}

pub enum CreateOutcome {
    Created(Box<OfferRow>),
    LimitReached,
    NotFound,
}

pub enum UpdateOutcome {
    Updated(Box<OfferRow>),
    VersionMismatch(Box<OfferRow>),
    /// The chosen segment is not an active segment of the project (and not the current link).
    SegmentUnavailable,
    NotFound,
}

/// All offers of the project, in creation order.
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<OfferRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from company_offers o where o.project_id = $1 and {} order by o.created_at, o.id",
        project_access("o.project_id", "$2")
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

/// «+ Добавить оффер»: an empty offer, if `can_add(current count)`.
pub async fn create(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    can_add: fn(usize) -> bool,
) -> Result<CreateOutcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(CreateOutcome::NotFound);
    }
    let n: i64 = sqlx::query_scalar("select count(*) from company_offers where project_id = $1")
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await?;
    if !can_add(usize::try_from(n).unwrap_or(usize::MAX)) {
        return Ok(CreateOutcome::LimitReached);
    }
    let row: OfferRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into company_offers as o (id, project_id) values ($1, $2) returning {COLUMNS}"
    )))
    .bind(new_id())
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(CreateOutcome::Created(Box::new(row)))
}

/// Replace an offer (compare-and-swap on `version`) and append a version for each changed
/// wording among the unified offer and the three CTAs.
pub async fn update(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
    expected_version: i64,
    v: OfferValues<'_>,
) -> Result<UpdateOutcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let current: Option<OfferRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from company_offers o where o.id = $3 and o.project_id = $1 and {} for update",
        project_access("o.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(current) = current else {
        return Ok(UpdateOutcome::NotFound);
    };
    if current.version != expected_version {
        return Ok(UpdateOutcome::VersionMismatch(Box::new(current)));
    }
    if let Some(segment) = v.segment_id.filter(|s| Some(*s) != current.segment_id) {
        let active: bool = sqlx::query_scalar(
            "select exists(select 1 from company_segments
                where id = $1 and project_id = $2 and archived_at is null)",
        )
        .bind(segment)
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await?;
        if !active {
            return Ok(UpdateOutcome::SegmentUnavailable);
        }
    }
    let row: OfferRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update company_offers o set segment_id = $2, rational = $3, irrational = $4, social = $5, unified = $6,
             cta_primary = $7, cta_secondary = $8, cta_alternative = $9, version = o.version + 1, updated_at = now()
          where o.id = $1 returning {COLUMNS}"
    )))
    .bind(id)
    .bind(v.segment_id)
    .bind(v.rational)
    .bind(v.irrational)
    .bind(v.social)
    .bind(v.unified)
    .bind(v.cta_primary)
    .bind(v.cta_secondary)
    .bind(v.cta_alternative)
    .fetch_one(&mut *tx)
    .await?;
    let changes = [
        ("unified", &current.unified, &row.unified),
        ("cta_primary", &current.cta_primary, &row.cta_primary),
        ("cta_secondary", &current.cta_secondary, &row.cta_secondary),
        (
            "cta_alternative",
            &current.cta_alternative,
            &row.cta_alternative,
        ),
    ];
    for (field, before, after) in changes {
        if before == after {
            continue;
        }
        let lenses = field == "unified";
        // Autosave while typing: a Gate 0 change folds into the field's latest Gate 0 version when it is
        // under 10 minutes old (docs «Целевая аудитория · Компания», deviation).
        let folded = sqlx::query(
            "update company_offer_versions v set value = $3, rational = $4, irrational = $5, social = $6,
                 approved_at = now()
              where v.id = (select l.id from company_offer_versions l where l.offer_id = $1 and l.field = $2
                             order by l.approved_at desc, l.id desc limit 1)
                and v.origin = 'gate0' and v.approved_at > now() - interval '10 minutes'",
        )
        .bind(id)
        .bind(field)
        .bind(after.as_deref())
        .bind(row.rational.as_deref().filter(|_| lenses))
        .bind(row.irrational.as_deref().filter(|_| lenses))
        .bind(row.social.as_deref().filter(|_| lenses))
        .execute(&mut *tx)
        .await?;
        if folded.rows_affected() > 0 {
            continue;
        }
        sqlx::query(
            "insert into company_offer_versions (id, offer_id, field, value, rational, irrational, social)
             values ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(new_id())
        .bind(id)
        .bind(field)
        .bind(after.as_deref())
        .bind(row.rational.as_deref().filter(|_| lenses))
        .bind(row.irrational.as_deref().filter(|_| lenses))
        .bind(row.social.as_deref().filter(|_| lenses))
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(UpdateOutcome::Updated(Box::new(row)))
}

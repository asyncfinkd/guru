//! Gate 0 product block → segments chosen for the product and the product's own positioning.
//! Scoped by membership in every query.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::positioning::{PositioningRow, PositioningValues};
use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct SelectionRow {
    pub product_id: Uuid,
    /// `None` = «Все сегменты».
    pub segment_ids: Option<Vec<Uuid>>,
    pub version: i64,
}

#[derive(Debug, Clone, FromRow)]
pub struct ProductPositioningRow {
    pub product_id: Uuid,
    pub category: Option<String>,
    pub key_difference: Option<String>,
    pub basis: Option<String>,
    pub unified: Option<String>,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

impl ProductPositioningRow {
    pub fn as_positioning(&self) -> PositioningRow {
        PositioningRow {
            category: self.category.clone(),
            key_difference: self.key_difference.clone(),
            basis: self.basis.clone(),
            unified: self.unified.clone(),
            version: self.version,
            updated_at: self.updated_at,
        }
    }
}

const SELECTION: &str = "s.product_id, s.segment_ids, s.version";
const POSITIONING: &str =
    "b.product_id, b.category, b.key_difference, b.basis, b.unified, b.version, b.updated_at";

/// `true` when the product is in the project and the user can open it.
pub async fn product_exists(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let found: Option<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select p.id from products p where p.id = $3 and p.project_id = $1 and {}",
        project_access("p.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_optional(pool)
    .await?;
    Ok(found.is_some())
}

pub async fn selections(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<SelectionRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {SELECTION} from product_segment_selection s where s.project_id = $1 and {}",
        project_access("s.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn selection(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<SelectionRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {SELECTION} from product_segment_selection s where s.product_id = $3 and s.project_id = $1 and {}",
        project_access("s.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_optional(pool)
    .await
}

pub enum SaveOutcome<T> {
    Saved(T),
    /// Carries the current row (`None` when there is none).
    VersionMismatch(Option<T>),
}

/// Compare-and-swap save; `expected_version` 0 inserts. The caller has checked the product.
pub async fn save_selection(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    expected_version: i64,
    segment_ids: Option<&[Uuid]>,
) -> Result<SaveOutcome<SelectionRow>, sqlx::Error> {
    let sql = if expected_version == 0 {
        format!(
            "insert into product_segment_selection as s (product_id, project_id, segment_ids)
             select $3, $1, $4 where {} on conflict (product_id) do nothing returning {SELECTION}",
            project_access("$1", "$2")
        )
    } else {
        format!(
            "update product_segment_selection s set segment_ids = $4, version = s.version + 1, updated_at = now()
              where s.product_id = $3 and s.project_id = $1 and s.version = $5 and {} returning {SELECTION}",
            project_access("s.project_id", "$2")
        )
    };
    let saved: Option<SelectionRow> = sqlx::query_as(sqlx::AssertSqlSafe(&*sql))
        .bind(project_id)
        .bind(user_id)
        .bind(product_id)
        .bind(segment_ids)
        .bind(expected_version)
        .fetch_optional(pool)
        .await?;
    Ok(match saved {
        Some(row) => SaveOutcome::Saved(row),
        None => {
            SaveOutcome::VersionMismatch(selection(pool, user_id, project_id, product_id).await?)
        }
    })
}

pub async fn positionings(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<ProductPositioningRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {POSITIONING} from product_positioning b where b.project_id = $1 and {}",
        project_access("b.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn positioning(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<ProductPositioningRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {POSITIONING} from product_positioning b where b.product_id = $3 and b.project_id = $1 and {}",
        project_access("b.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_optional(pool)
    .await
}

/// Compare-and-swap save of the product's own positioning; `expected_version` 0 inserts.
pub async fn save_positioning(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    expected_version: i64,
    v: PositioningValues<'_>,
) -> Result<SaveOutcome<ProductPositioningRow>, sqlx::Error> {
    let sql = if expected_version == 0 {
        format!(
            "insert into product_positioning as b (product_id, project_id, category, key_difference, basis, unified)
             select $3, $1, $4, $5, $6, $7 where {} on conflict (product_id) do nothing returning {POSITIONING}",
            project_access("$1", "$2")
        )
    } else {
        format!(
            "update product_positioning b set category = $4, key_difference = $5, basis = $6, unified = $7,
                 version = b.version + 1, updated_at = now()
              where b.product_id = $3 and b.project_id = $1 and b.version = $8 and {} returning {POSITIONING}",
            project_access("b.project_id", "$2")
        )
    };
    let saved: Option<ProductPositioningRow> = sqlx::query_as(sqlx::AssertSqlSafe(&*sql))
        .bind(project_id)
        .bind(user_id)
        .bind(product_id)
        .bind(v.category)
        .bind(v.key_difference)
        .bind(v.basis)
        .bind(v.unified)
        .bind(expected_version)
        .fetch_optional(pool)
        .await?;
    Ok(match saved {
        Some(row) => SaveOutcome::Saved(row),
        None => {
            SaveOutcome::VersionMismatch(positioning(pool, user_id, project_id, product_id).await?)
        }
    })
}

/// «×»: drop the product's own positioning (it inherits the company's again). `false` on a version mismatch
/// or when there is none.
pub async fn delete_positioning(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    expected_version: i64,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(sqlx::AssertSqlSafe(format!(
        "delete from product_positioning b where b.product_id = $3 and b.project_id = $1 and b.version = $4 and {}",
        project_access("b.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .bind(expected_version)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

#[derive(Debug, Clone, FromRow)]
pub struct ProductUspRow {
    pub product_id: Uuid,
    pub client_gets: Option<String>,
    pub client_change: Option<String>,
    pub uniqueness: Option<String>,
    pub strength: Option<String>,
    pub unified: Option<String>,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

impl ProductUspRow {
    pub fn as_usp(&self) -> crate::usp::UspRow {
        crate::usp::UspRow {
            client_gets: self.client_gets.clone(),
            client_change: self.client_change.clone(),
            uniqueness: self.uniqueness.clone(),
            strength: self.strength.clone(),
            unified: self.unified.clone(),
            version: self.version,
            archived_at: None,
            updated_at: self.updated_at,
        }
    }
}

const USP: &str = "u.product_id, u.client_gets, u.client_change, u.uniqueness, u.strength, u.unified, \
     u.version, u.updated_at";

pub struct UspValues<'a> {
    pub client_gets: Option<&'a str>,
    pub client_change: Option<&'a str>,
    pub uniqueness: Option<&'a str>,
    pub strength: Option<&'a str>,
    pub unified: Option<&'a str>,
}

pub async fn usps(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<ProductUspRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {USP} from product_usp u where u.project_id = $1 and {}",
        project_access("u.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn usp(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<ProductUspRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {USP} from product_usp u where u.product_id = $3 and u.project_id = $1 and {}",
        project_access("u.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_optional(pool)
    .await
}

/// Compare-and-swap save of the product's УТП; `expected_version` 0 inserts.
pub async fn save_usp(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    expected_version: i64,
    v: UspValues<'_>,
) -> Result<SaveOutcome<ProductUspRow>, sqlx::Error> {
    let sql = if expected_version == 0 {
        format!(
            "insert into product_usp as u (product_id, project_id, client_gets, client_change, uniqueness, strength, unified)
             select $3, $1, $4, $5, $6, $7, $8 where {} on conflict (product_id) do nothing returning {USP}",
            project_access("$1", "$2")
        )
    } else {
        format!(
            "update product_usp u set client_gets = $4, client_change = $5, uniqueness = $6, strength = $7, unified = $8,
                 version = u.version + 1, updated_at = now()
              where u.product_id = $3 and u.project_id = $1 and u.version = $9 and {} returning {USP}",
            project_access("u.project_id", "$2")
        )
    };
    let saved: Option<ProductUspRow> = sqlx::query_as(sqlx::AssertSqlSafe(&*sql))
        .bind(project_id)
        .bind(user_id)
        .bind(product_id)
        .bind(v.client_gets)
        .bind(v.client_change)
        .bind(v.uniqueness)
        .bind(v.strength)
        .bind(v.unified)
        .bind(expected_version)
        .fetch_optional(pool)
        .await?;
    Ok(match saved {
        Some(row) => SaveOutcome::Saved(row),
        None => SaveOutcome::VersionMismatch(usp(pool, user_id, project_id, product_id).await?),
    })
}

/// «×»: drop the product's УТП. `false` on a version mismatch or when there is none.
pub async fn delete_usp(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    expected_version: i64,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(sqlx::AssertSqlSafe(format!(
        "delete from product_usp u where u.product_id = $3 and u.project_id = $1 and u.version = $4 and {}",
        project_access("u.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .bind(expected_version)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

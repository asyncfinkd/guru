//! Categories and products of a project. Scoped by membership in every query.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::{new_id, project_access};

pub const CATEGORY_NAME_UNIQUE: &str = "categories_project_name_key";
pub const PRODUCT_NAME_UNIQUE: &str = "products_project_name_key";

#[derive(Debug, Clone, FromRow)]
pub struct CategoryRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ProductRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub continuum: Option<String>,
    pub description: Option<String>,
    pub primary_category_id: Option<Uuid>,
    pub additional_category_ids: Vec<Uuid>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub enum UpdateOutcome<T> {
    Updated(T),
    VersionMismatch(T),
    NotFound,
}

const CATEGORY_COLUMNS: &str = "c.id, c.project_id, c.name, c.version, c.created_at, c.updated_at";

const PRODUCT_SELECT: &str = "select p.id, p.project_id, p.name, p.continuum, p.description,
        (select pc.category_id from product_categories pc where pc.product_id = p.id and pc.is_primary) as primary_category_id,
        array(select pc.category_id from product_categories pc where pc.product_id = p.id and not pc.is_primary
              order by pc.position, pc.category_id) as additional_category_ids,
        p.version, p.created_at, p.updated_at
   from products p";

pub async fn list_categories(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<CategoryRow>, sqlx::Error> {
    sqlx::query_as(&format!(
        "select {CATEGORY_COLUMNS} from categories c where c.project_id = $1 and {} order by c.created_at, c.id",
        project_access("c.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

async fn get_category(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<Option<CategoryRow>, sqlx::Error> {
    sqlx::query_as(&format!(
        "select {CATEGORY_COLUMNS} from categories c where c.id = $3 and c.project_id = $1 and {}",
        project_access("c.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}

/// `None` when the user has no access to the project.
pub async fn create_category(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    name: &str,
) -> Result<Option<CategoryRow>, sqlx::Error> {
    sqlx::query_as(&format!(
        "insert into categories as c (id, project_id, name) select $3, $1, $4 where {} returning {CATEGORY_COLUMNS}",
        project_access("$1", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .bind(new_id())
    .bind(name)
    .fetch_optional(pool)
    .await
}

pub async fn rename_category(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
    expected_version: i64,
    name: &str,
) -> Result<UpdateOutcome<CategoryRow>, sqlx::Error> {
    let updated: Option<CategoryRow> = sqlx::query_as(&format!(
        "update categories c set name = $5, version = c.version + 1, updated_at = now()
          where c.id = $3 and c.project_id = $1 and c.version = $4 and {}
         returning {CATEGORY_COLUMNS}",
        project_access("c.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .bind(expected_version)
    .bind(name)
    .fetch_optional(pool)
    .await?;
    if let Some(row) = updated {
        return Ok(UpdateOutcome::Updated(row));
    }
    Ok(match get_category(pool, user_id, project_id, id).await? {
        Some(current) => UpdateOutcome::VersionMismatch(current),
        None => UpdateOutcome::NotFound,
    })
}

/// Deleting a category unlinks it from products (cascade). False when not found.
pub async fn delete_category(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(&format!(
        "delete from categories c where c.id = $3 and c.project_id = $1 and {}",
        project_access("c.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

pub async fn list_products(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<ProductRow>, sqlx::Error> {
    sqlx::query_as(&format!(
        "{PRODUCT_SELECT} where p.project_id = $1 and {} order by p.created_at, p.id",
        project_access("p.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

async fn get_product(
    conn: &mut PgConnection,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<Option<ProductRow>, sqlx::Error> {
    sqlx::query_as(&format!(
        "{PRODUCT_SELECT} where p.id = $3 and p.project_id = $1 and {}",
        project_access("p.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Categories of a product, already validated by `guru_domain::catalog::category_links`.
pub struct ProductValues<'a> {
    pub name: &'a str,
    /// A `guru_domain::catalog::Continuum` key.
    pub continuum: Option<&'a str>,
    pub description: Option<&'a str>,
    pub primary_category_id: Option<Uuid>,
    pub additional_category_ids: &'a [Uuid],
}

async fn replace_links(
    conn: &mut PgConnection,
    product_id: Uuid,
    v: &ProductValues<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from product_categories where product_id = $1")
        .bind(product_id)
        .execute(&mut *conn)
        .await?;
    let links = v
        .primary_category_id
        .map(|id| (id, true))
        .into_iter()
        .chain(v.additional_category_ids.iter().map(|id| (*id, false)));
    for (position, (category_id, is_primary)) in links.enumerate() {
        sqlx::query("insert into product_categories (product_id, category_id, is_primary, position) values ($1, $2, $3, $4)")
            .bind(product_id)
            .bind(category_id)
            .bind(is_primary)
            .bind(position as i32)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

/// `None` when the user has no access to the project. Category ids must belong to the project (caller validates).
pub async fn create_product(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    v: ProductValues<'_>,
) -> Result<Option<ProductRow>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let id: Option<Uuid> = sqlx::query_scalar(&format!(
        "insert into products (id, project_id, name, continuum, description) select $3, $1, $4, $5, $6 where {} returning id",
        project_access("$1", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .bind(new_id())
    .bind(v.name)
    .bind(v.continuum)
    .bind(v.description)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(id) = id else { return Ok(None) };
    replace_links(&mut tx, id, &v).await?;
    let row = get_product(&mut tx, user_id, project_id, id).await?;
    tx.commit().await?;
    Ok(row)
}

pub async fn update_product(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
    expected_version: i64,
    v: ProductValues<'_>,
) -> Result<UpdateOutcome<ProductRow>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let updated: Option<Uuid> = sqlx::query_scalar(&format!(
        "update products p set name = $5, continuum = $6, description = $7, version = p.version + 1, updated_at = now()
          where p.id = $3 and p.project_id = $1 and p.version = $4 and {} returning p.id",
        project_access("p.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .bind(expected_version)
    .bind(v.name)
    .bind(v.continuum)
    .bind(v.description)
    .fetch_optional(&mut *tx)
    .await?;
    if updated.is_none() {
        let current = get_product(&mut tx, user_id, project_id, id).await?;
        return Ok(current.map_or(UpdateOutcome::NotFound, UpdateOutcome::VersionMismatch));
    }
    replace_links(&mut tx, id, &v).await?;
    let row = get_product(&mut tx, user_id, project_id, id)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
    tx.commit().await?;
    Ok(UpdateOutcome::Updated(row))
}

pub async fn delete_product(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(&format!(
        "delete from products p where p.id = $3 and p.project_id = $1 and {}",
        project_access("p.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

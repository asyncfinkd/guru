//! Gate 0 «Фундамент ключевых слов · Компания» and «· Продукт/Услуга». Scoped by membership in every query.
//! `owner`: `None` = the company list, `Some(product)` = that product's list.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::{new_id, project_access};

#[derive(Debug, Clone, FromRow)]
pub struct KeywordRow {
    pub id: Uuid,
    /// `None` = company.
    pub product_id: Option<Uuid>,
    pub value: String,
    pub source: String,
    pub status: String,
    pub strategy_fingerprint: Option<String>,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
    /// Gate 1 «Кандидаты из карточки» rather than the Gate 0 list.
    pub card: bool,
}

const COLUMNS: &str = "k.id, k.product_id, k.value, k.source, k.status, k.strategy_fingerprint, k.version, k.updated_at, k.card";

/// A phrase to insert.
pub struct NewKeyword {
    pub value: String,
    pub source: &'static str,
    pub status: &'static str,
    pub strategy_fingerprint: Option<String>,
    pub strategy_source_field: Option<&'static str>,
    pub strategy_source_fields: Option<Vec<&'static str>>,
}

pub enum UpdateOutcome {
    Updated(KeywordRow),
    VersionMismatch(KeywordRow),
    NotFound,
}

/// The owner's phrases, in the order they were added.
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    owner: Option<Uuid>,
) -> Result<Vec<KeywordRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from company_keywords k
          where k.project_id = $1 and k.product_id is not distinct from $3 and not k.card and {}
          order by k.position",
        project_access("k.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(owner)
    .fetch_all(pool)
    .await
}

/// Every product phrase of the project (overlaps, ownership and statuses).
pub async fn list_products(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<KeywordRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from company_keywords k
          where k.project_id = $1 and k.product_id is not null and not k.card and {} order by k.position",
        project_access("k.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// «Последний запуск: добавлено N».
pub async fn last_generation_added(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    owner: Option<Uuid>,
) -> Result<Option<i32>, sqlx::Error> {
    let sql = match owner {
        None => format!(
            "select f.last_generation_added from project_keyword_foundation f where f.project_id = $1 and {}",
            project_access("f.project_id", "$2")
        ),
        Some(_) => format!(
            "select f.last_generation_added from product_keyword_foundation f
              where f.project_id = $1 and f.product_id = $3 and {}",
            project_access("f.project_id", "$2")
        ),
    };
    sqlx::query_scalar(sqlx::AssertSqlSafe(&*sql))
        .bind(project_id)
        .bind(user_id)
        .bind(owner)
        .fetch_optional(pool)
        .await
}

/// Lock the project; with a product owner, also require the product to be in it.
async fn lock_project(
    conn: &mut PgConnection,
    user_id: Uuid,
    project_id: Uuid,
    owner: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    let found: Option<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select p.id from projects p where p.id = $1 and {} for update",
        project_access("p.id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(&mut *conn)
    .await?;
    if found.is_none() {
        return Ok(false);
    }
    let Some(product_id) = owner else {
        return Ok(true);
    };
    let product: Option<Uuid> =
        sqlx::query_scalar("select id from products where id = $1 and project_id = $2")
            .bind(product_id)
            .bind(project_id)
            .fetch_optional(conn)
            .await?;
    Ok(product.is_some())
}

async fn owner_values(
    conn: &mut PgConnection,
    project_id: Uuid,
    owner: Option<Uuid>,
    card: bool,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "select value from company_keywords
          where project_id = $1 and product_id is not distinct from $2 and card = $3",
    )
    .bind(project_id)
    .bind(owner)
    .bind(card)
    .fetch_all(conn)
    .await
}

pub(crate) async fn insert(
    conn: &mut PgConnection,
    project_id: Uuid,
    owner: Option<Uuid>,
    card: bool,
    k: &NewKeyword,
) -> Result<KeywordRow, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into company_keywords as k (id, project_id, value, source, status, strategy_fingerprint,
             strategy_source_field, strategy_source_fields, confirmed_at, product_id, card)
         values ($1, $2, $3, $4, $5, $6, $7, $8, case when $5 = 'confirmed' then now() end, $9, $10)
         returning {COLUMNS}"
    )))
    .bind(new_id())
    .bind(project_id)
    .bind(&k.value)
    .bind(k.source)
    .bind(k.status)
    .bind(&k.strategy_fingerprint)
    .bind(k.strategy_source_field)
    .bind(&k.strategy_source_fields)
    .bind(owner)
    .bind(card)
    .fetch_one(conn)
    .await
}

/// «Сгенерировать кандидатов»: under a project lock, `pick` gets the current phrases and returns the new ones.
/// Returns `None` when the project is not accessible, else the number added.
pub async fn generate(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    owner: Option<Uuid>,
    pick: impl FnOnce(&[String]) -> Vec<NewKeyword>,
) -> Result<Option<usize>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id, owner).await? {
        return Ok(None);
    }
    let existing = owner_values(&mut tx, project_id, owner, false).await?;
    let new = pick(&existing);
    for k in &new {
        insert(&mut tx, project_id, owner, false, k).await?;
    }
    let added = i32::try_from(new.len()).unwrap_or(i32::MAX);
    match owner {
        None => sqlx::query(
            "insert into project_keyword_foundation (project_id, last_generation_added, last_generation_at)
             values ($1, $2, now())
             on conflict (project_id) do update set last_generation_added = $2, last_generation_at = now()",
        )
        .bind(project_id)
        .bind(added),
        Some(product_id) => sqlx::query(
            "insert into product_keyword_foundation (product_id, project_id, last_generation_added, last_generation_at)
             values ($3, $1, $2, now())
             on conflict (product_id) do update set last_generation_added = $2, last_generation_at = now()",
        )
        .bind(project_id)
        .bind(added)
        .bind(product_id),
    }
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Some(new.len()))
}

/// «+ Добавить вручную» and other single inserts. `None` when the project is not accessible.
pub async fn create(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    owner: Option<Uuid>,
    k: NewKeyword,
) -> Result<Option<KeywordRow>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id, owner).await? {
        return Ok(None);
    }
    let row = insert(&mut tx, project_id, owner, false, &k).await?;
    tx.commit().await?;
    Ok(Some(row))
}

/// Import: under a project lock, `pick` gets the current phrases and returns what to insert.
/// `replace` deletes every phrase first. Returns `None` when the project is not accessible, else the number added.
pub async fn import(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    owner: Option<Uuid>,
    replace: bool,
    pick: impl FnOnce(&[String]) -> Vec<NewKeyword>,
) -> Result<Option<usize>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id, owner).await? {
        return Ok(None);
    }
    let existing: Vec<String> = if replace {
        sqlx::query(
            "delete from company_keywords where project_id = $1 and product_id is not distinct from $2 and not card",
        )
        .bind(project_id)
        .bind(owner)
        .execute(&mut *tx)
        .await?;
        match owner {
            None => sqlx::query("delete from project_keyword_foundation where project_id = $1")
                .bind(project_id),
            Some(product_id) => {
                sqlx::query("delete from product_keyword_foundation where product_id = $1")
                    .bind(product_id)
            }
        }
        .execute(&mut *tx)
        .await?;
        Vec::new()
    } else {
        owner_values(&mut tx, project_id, owner, false).await?
    };
    let new = pick(&existing);
    for k in &new {
        insert(&mut tx, project_id, owner, false, k).await?;
    }
    tx.commit().await?;
    Ok(Some(new.len()))
}

/// Edit a phrase (compare-and-swap on `version`).
pub async fn update_value(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
    expected_version: i64,
    value: &str,
) -> Result<UpdateOutcome, sqlx::Error> {
    let updated: Option<KeywordRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update company_keywords k set value = $5, version = k.version + 1, updated_at = now()
          where k.id = $3 and k.project_id = $1 and k.version = $4 and {} returning {COLUMNS}",
        project_access("k.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .bind(expected_version)
    .bind(value)
    .fetch_optional(pool)
    .await?;
    if let Some(row) = updated {
        return Ok(UpdateOutcome::Updated(row));
    }
    Ok(match get(pool, user_id, project_id, id).await? {
        Some(row) => UpdateOutcome::VersionMismatch(row),
        None => UpdateOutcome::NotFound,
    })
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<Option<KeywordRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from company_keywords k where k.id = $3 and k.project_id = $1 and {}",
        project_access("k.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}

/// «✓ Подтвердить». `None` when not found.
pub async fn confirm(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<Option<KeywordRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update company_keywords k set status = 'confirmed', confirmed_at = now(), version = k.version + 1,
             updated_at = now()
          where k.id = $3 and k.project_id = $1 and {} returning {COLUMNS}",
        project_access("k.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}

/// «×». `false` when not found.
pub async fn delete(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
        "delete from company_keywords k where k.id = $3 and k.project_id = $1 and {}",
        project_access("k.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

#[derive(Debug, Clone, FromRow)]
pub struct OwnershipRow {
    pub key: String,
    pub product_id: Uuid,
}

/// «Закрепить» decisions of the project.
pub async fn ownership(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<OwnershipRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select o.key, o.product_id from keyword_ownership o where o.project_id = $1 and {}",
        project_access("o.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Pin the phrase (normalised `key`) to `owner_product`. When that product has no such phrase yet, `copy` is added
/// to it (the source rows stay). `false` when the project or the product is not accessible.
pub async fn set_owner(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    key: &str,
    phrase: &str,
    owner_product: Uuid,
    copy: Option<NewKeyword>,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id, Some(owner_product)).await? {
        return Ok(false);
    }
    if let Some(k) = copy {
        insert(&mut tx, project_id, Some(owner_product), false, &k).await?;
    }
    sqlx::query(
        "insert into keyword_ownership (project_id, key, product_id, phrase) values ($1, $2, $3, $4)
         on conflict (project_id, key) do update set product_id = $3, phrase = $4, decided_at = now()",
    )
    .bind(project_id)
    .bind(key)
    .bind(owner_product)
    .bind(phrase)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

/// «×» in «Спрос · Компания»: delete these company phrases. Returns how many were deleted.
pub async fn delete_company(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    ids: &[Uuid],
) -> Result<u64, sqlx::Error> {
    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
        "delete from company_keywords k
          where k.id = any($3) and k.project_id = $1 and k.product_id is null and {}",
        project_access("k.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(ids)
    .execute(pool)
    .await?;
    Ok(done.rows_affected())
}

/// Gate 1 «Кандидаты из карточки» of a product, in the order they were added.
pub async fn list_card(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<KeywordRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from company_keywords k
          where k.project_id = $1 and k.product_id = $3 and k.card and {} order by k.position",
        project_access("k.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_all(pool)
    .await
}

/// «Последний запуск: добавлено N» of «Кандидаты из карточки».
pub async fn card_last_generation_added(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<i32>, sqlx::Error> {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select f.last_generation_added from product_card_keyword_foundation f
          where f.project_id = $1 and f.product_id = $3 and {}",
        project_access("f.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_optional(pool)
    .await
}

/// «Сгенерировать кандидатов» of «Кандидаты из карточки»: under a project lock, `pick` gets the card phrases and
/// the product's Gate 0 phrases and returns the new ones. `None` when the project or product is not accessible.
pub async fn generate_card(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    pick: impl FnOnce(&[String]) -> Vec<NewKeyword>,
) -> Result<Option<usize>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id, Some(product_id)).await? {
        return Ok(None);
    }
    let mut existing = owner_values(&mut tx, project_id, Some(product_id), true).await?;
    existing.extend(owner_values(&mut tx, project_id, Some(product_id), false).await?);
    let new = pick(&existing);
    for k in &new {
        insert(&mut tx, project_id, Some(product_id), true, k).await?;
    }
    sqlx::query(
        "insert into product_card_keyword_foundation (product_id, project_id, last_generation_added, last_generation_at)
         values ($2, $1, $3, now())
         on conflict (product_id) do update set last_generation_added = $3, last_generation_at = now()",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(i32::try_from(new.len()).unwrap_or(i32::MAX))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Some(new.len()))
}

/// «+ Добавить вручную» in «Кандидаты из карточки». `None` when the project or product is not accessible.
pub async fn create_card(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    k: NewKeyword,
) -> Result<Option<KeywordRow>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id, Some(product_id)).await? {
        return Ok(None);
    }
    let row = insert(&mut tx, project_id, Some(product_id), true, &k).await?;
    tx.commit().await?;
    Ok(Some(row))
}

/// «×» in «Спрос, ценность, позиционирование»: the phrase becomes a «Кандидаты из карточки» draft. `card` (its
/// card row) is set back to draft, else the first of `gate0` (its Gate 0 rows of the product) moves there, else a
/// manual draft `value` is added; the other Gate 0 rows are deleted. `None` when not accessible.
pub async fn to_card_draft(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    gate0: &[Uuid],
    card: Option<Uuid>,
    value: &str,
) -> Result<Option<()>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id, Some(product_id)).await? {
        return Ok(None);
    }
    let (moved, delete) = match (card, gate0.split_first()) {
        (Some(id), _) => (Some((id, false)), gate0),
        (None, Some((first, rest))) => (Some((*first, true)), rest),
        (None, None) => (None, gate0),
    };
    match moved {
        Some((id, from_gate0)) => {
            sqlx::query(
                "update company_keywords set card = true, status = 'draft', confirmed_at = null,
                     version = version + 1, updated_at = now()
                  where id = $1 and project_id = $2 and product_id = $3 and (card or $4)",
            )
            .bind(id)
            .bind(project_id)
            .bind(product_id)
            .bind(from_gate0)
            .execute(&mut *tx)
            .await?;
        }
        None => {
            let k = NewKeyword {
                value: value.to_owned(),
                source: "manual",
                status: "draft",
                strategy_fingerprint: None,
                strategy_source_field: None,
                strategy_source_fields: None,
            };
            insert(&mut tx, project_id, Some(product_id), true, &k).await?;
        }
    }
    sqlx::query(
        "delete from company_keywords where project_id = $1 and product_id = $2 and not card and id = any($3)",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(delete)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Some(()))
}

/// Import into «Кандидаты из карточки». `pick` gets the card phrases (none with `replace`, which deletes them and
/// the last run first) and the product's Gate 0 phrases as a second list. `None` when not accessible.
pub async fn import_card(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    replace: bool,
    pick: impl FnOnce(&[String], &[String]) -> Vec<NewKeyword>,
) -> Result<Option<usize>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id, Some(product_id)).await? {
        return Ok(None);
    }
    let existing = if replace {
        sqlx::query(
            "delete from company_keywords where project_id = $1 and product_id = $2 and card",
        )
        .bind(project_id)
        .bind(product_id)
        .execute(&mut *tx)
        .await?;
        sqlx::query("delete from product_card_keyword_foundation where product_id = $1")
            .bind(product_id)
            .execute(&mut *tx)
            .await?;
        Vec::new()
    } else {
        owner_values(&mut tx, project_id, Some(product_id), true).await?
    };
    let gate0 = owner_values(&mut tx, project_id, Some(product_id), false).await?;
    let new = pick(&existing, &gate0);
    for k in &new {
        insert(&mut tx, project_id, Some(product_id), true, k).await?;
    }
    tx.commit().await?;
    Ok(Some(new.len()))
}

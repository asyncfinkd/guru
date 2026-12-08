//! Gate 1 «Сравнение проектов · Продукт/Услуга»: competitors of a product, the search state of its phrases and
//! our stage-2 answers. Reads are scoped by membership; writes run after the route checked access
//! (`require_project`) and that the product belongs to the project.

use sqlx::types::JsonValue;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{new_id, project_access};

#[derive(Debug, Clone, FromRow)]
pub struct CompetitorRow {
    pub id: Uuid,
    pub product_id: Uuid,
    pub name: String,
    pub domain: String,
    pub site_domain: String,
    pub found: Vec<String>,
    pub kind: Option<String>,
    pub similar: Option<bool>,
    pub fields: JsonValue,
    pub ctas: Vec<String>,
    pub answers: JsonValue,
    pub notes: JsonValue,
}

const COMPETITOR: &str =
    "c.id, c.product_id, c.name, c.domain, c.site_domain, c.found, c.kind, c.similar_offer as similar, c.fields,
    c.ctas, c.answers, c.notes";

/// Competitors of every product of the project not deleted by the user, in adding order.
pub async fn competitors(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<CompetitorRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COMPETITOR} from product_competitors c
          where c.project_id = $1 and c.deleted_at is null and {}
          order by c.position",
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
    pub finished: bool,
    pub selected: bool,
}

pub async fn phrases(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<PhraseRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select p.key, p.finished, p.selected from product_comparison_phrases p
          where p.project_id = $1 and p.product_id = $3 and {}",
        project_access("p.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_all(pool)
    .await
}

/// Our stage-2 answers (`{}` when never answered).
pub async fn own(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<JsonValue, sqlx::Error> {
    let row: Option<(JsonValue,)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select o.answers from product_comparison_own o
          where o.project_id = $1 and o.product_id = $3 and {}",
        project_access("o.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map_or_else(|| JsonValue::Object(Default::default()), |r| r.0))
}

pub struct NewCompetitor<'a> {
    pub name: &'a str,
    pub domain: &'a str,
    pub site_domain: &'a str,
    pub key: &'a str,
    pub kind: Option<&'a str>,
    pub similar: Option<bool>,
    pub fields: &'a JsonValue,
    pub ctas: &'a [String],
}

/// Adds a competitor of the product found by `key`.
pub async fn add(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    c: NewCompetitor<'_>,
) -> Result<Uuid, sqlx::Error> {
    let id = new_id();
    sqlx::query(
        "insert into product_competitors (id, product_id, project_id, name, domain, site_domain, found, kind, similar_offer,
                                          fields, ctas)
         values ($1, $2, $3, $4, $5, $6, array[$7], $8, $9, $10, $11)",
    )
    .bind(id)
    .bind(product_id)
    .bind(project_id)
    .bind(c.name)
    .bind(c.domain)
    .bind(c.site_domain)
    .bind(c.key)
    .bind(c.kind)
    .bind(c.similar)
    .bind(c.fields)
    .bind(c.ctas)
    .execute(pool)
    .await?;
    Ok(id)
}

/// Marks or unmarks the competitor as found by `key`. False when it is not a competitor of the product.
pub async fn set_found(
    pool: &PgPool,
    product_id: Uuid,
    id: Uuid,
    key: &str,
    found: bool,
) -> Result<bool, sqlx::Error> {
    let sql = if found {
        "update product_competitors set found = case when $3 = any(found) then found else array_append(found, $3) end,
                updated_at = now()
          where id = $1 and product_id = $2 and deleted_at is null"
    } else {
        "update product_competitors set found = array_remove(found, $3), updated_at = now()
          where id = $1 and product_id = $2 and deleted_at is null"
    };
    Ok(sqlx::query(sql)
        .bind(id)
        .bind(product_id)
        .bind(key)
        .execute(pool)
        .await?
        .rows_affected()
        == 1)
}

/// One change of a competitor.
pub enum Change<'a> {
    Name(&'a str),
    Domain {
        domain: &'a str,
        site_domain: &'a str,
    },
    Field {
        key: &'a str,
        value: &'a str,
    },
    Ctas(&'a [String]),
    Kind(&'a str),
    Similar(Option<bool>),
    Answer {
        criterion: &'a str,
        value: &'a str,
    },
    Note {
        criterion: &'a str,
        value: &'a str,
    },
}

/// Applies one change. False when it is not a competitor of the product.
pub async fn update(
    pool: &PgPool,
    product_id: Uuid,
    id: Uuid,
    change: Change<'_>,
) -> Result<bool, sqlx::Error> {
    const WHERE: &str = "where id = $1 and product_id = $2 and deleted_at is null";
    let q = |set: &str| format!("update product_competitors set {set}, updated_at = now() {WHERE}");
    fn base(
        sql: &str,
        id: Uuid,
        product_id: Uuid,
    ) -> sqlx::query::Query<'_, sqlx::Postgres, sqlx::postgres::PgArguments> {
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .bind(product_id)
    }
    let done = match change {
        Change::Name(v) => {
            base(&q("name = $3"), id, product_id)
                .bind(v)
                .execute(pool)
                .await?
        }
        Change::Domain {
            domain,
            site_domain,
        } => {
            base(&q("domain = $3, site_domain = $4"), id, product_id)
                .bind(domain)
                .bind(site_domain)
                .execute(pool)
                .await?
        }
        Change::Field { key, value } => {
            base(
                &q("fields = fields || jsonb_build_object($3::text, $4::text)"),
                id,
                product_id,
            )
            .bind(key)
            .bind(value)
            .execute(pool)
            .await?
        }
        Change::Ctas(v) => {
            base(&q("ctas = $3"), id, product_id)
                .bind(v)
                .execute(pool)
                .await?
        }
        Change::Kind(v) => {
            base(&q("kind = $3"), id, product_id)
                .bind(v)
                .execute(pool)
                .await?
        }
        Change::Similar(v) => {
            base(&q("similar_offer = $3"), id, product_id)
                .bind(v)
                .execute(pool)
                .await?
        }
        Change::Answer { criterion, value } => {
            base(
                &q("answers = answers || jsonb_build_object($3::text, $4::text)"),
                id,
                product_id,
            )
            .bind(criterion)
            .bind(value)
            .execute(pool)
            .await?
        }
        Change::Note { criterion, value } => {
            base(
                &q("notes = notes || jsonb_build_object($3::text, $4::text)"),
                id,
                product_id,
            )
            .bind(criterion)
            .bind(value)
            .execute(pool)
            .await?
        }
    };
    Ok(done.rows_affected() == 1)
}

/// «Удалить»: archives the competitor (data kept). False when it is not a competitor of the product.
pub async fn archive(pool: &PgPool, product_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "update product_competitors set deleted_at = now(), updated_at = now()
          where id = $1 and product_id = $2 and deleted_at is null",
    )
    .bind(id)
    .bind(product_id)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// «Завершить поиск по выбранному запросу».
pub async fn finish(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_comparison_phrases (product_id, project_id, key, finished) values ($1, $2, $3, true)
         on conflict (product_id, key) do update set finished = true, updated_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(key)
    .execute(pool)
    .await?;
    Ok(())
}

/// «Показать у конкурентов» / «Убрать из сравнения».
pub async fn set_selected(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
    selected: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_comparison_phrases (product_id, project_id, key, selected) values ($1, $2, $3, $4)
         on conflict (product_id, key) do update set selected = $4, updated_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(key)
    .bind(selected)
    .execute(pool)
    .await?;
    Ok(())
}

/// One «У нас» answer.
pub async fn set_own(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    criterion: &str,
    value: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_comparison_own (product_id, project_id, answers)
         values ($1, $2, jsonb_build_object($3::text, $4::text))
         on conflict (product_id) do update set answers = product_comparison_own.answers || excluded.answers,
                                                updated_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(criterion)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}

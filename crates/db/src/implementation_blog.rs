//! Gate 3 «Блог · Компания»: blog articles with their text fields, visual blocks and product links. Reads are scoped
//! by membership; writes run after the route checked access (`require_project`) and that the article belongs to the
//! project.

use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct ArticleRow {
    pub id: Uuid,
    pub toc: Vec<String>,
    pub faq_questions: Vec<String>,
    pub faq_answers: Vec<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct FieldRow {
    pub article_id: Uuid,
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct BlockRow {
    pub id: Uuid,
    pub article_id: Uuid,
    pub kind: String,
    pub text: String,
    pub src: String,
    pub alt: String,
    pub caption: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct LinkRow {
    pub article_id: Uuid,
    pub product_id: Uuid,
}

/// Everything of the project's articles, each list in display order.
#[derive(Debug, Clone, Default)]
pub struct Articles {
    pub articles: Vec<ArticleRow>,
    pub fields: Vec<FieldRow>,
    pub blocks: Vec<BlockRow>,
    pub links: Vec<LinkRow>,
}

/// One article as saved: fields are (key, value) with empty values left out.
#[derive(Debug, Clone)]
pub struct ArticleSave {
    pub id: Uuid,
    pub toc: Vec<String>,
    pub faq_questions: Vec<String>,
    pub faq_answers: Vec<String>,
    pub fields: Vec<(String, String)>,
    pub blocks: Vec<BlockRow>,
    pub products: Vec<Uuid>,
}

pub async fn list(pool: &PgPool, user_id: Uuid, project_id: Uuid) -> Result<Articles, sqlx::Error> {
    let mut conn = pool.acquire().await?;
    list_in(&mut conn, user_id, project_id).await
}

/// [`list`] on a given connection (inside the transaction of [`lock_article`]).
pub async fn list_in(
    conn: &mut PgConnection,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Articles, sqlx::Error> {
    let access = project_access("a.project_id", "$2");
    let articles = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select a.id, a.toc, a.faq_questions, a.faq_answers from blog_articles a
          where a.project_id = $1 and {access} order by a.created_at, a.id"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(&mut *conn)
    .await?;
    let fields = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select f.article_id, f.key, f.value from blog_article_fields f
           join blog_articles a on a.id = f.article_id
          where a.project_id = $1 and {access} order by f.article_id, f.key"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(&mut *conn)
    .await?;
    let blocks = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select b.id, b.article_id, b.kind, b.text, b.src, b.alt, b.caption from blog_article_blocks b
           join blog_articles a on a.id = b.article_id
          where a.project_id = $1 and {access} order by b.article_id, b.position"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(&mut *conn)
    .await?;
    let links = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select l.article_id, l.product_id from blog_article_products l
           join blog_articles a on a.id = l.article_id
          where a.project_id = $1 and {access} order by l.article_id, l.position"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Articles {
        articles,
        fields,
        blocks,
        links,
    })
}

/// Locks an article of the project for a read-modify-write (`select … for update`); `false` when it is not there.
/// Run [`list_in`] and [`save_in`] on the same transaction so parallel edits of one article are applied one after
/// another instead of the last save erasing the other.
pub async fn lock_article(
    conn: &mut PgConnection,
    project_id: Uuid,
    article: Uuid,
) -> Result<bool, sqlx::Error> {
    Ok(
        sqlx::query("select id from blog_articles where id = $1 and project_id = $2 for update")
            .bind(article)
            .bind(project_id)
            .fetch_optional(&mut *conn)
            .await?
            .is_some(),
    )
}

/// «+ Добавить статью»: an empty article (one empty table-of-contents and FAQ entry).
pub async fn create(pool: &PgPool, project_id: Uuid, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("insert into blog_articles (id, project_id) values ($1, $2)")
        .bind(id)
        .bind(project_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Replaces an article's lists, fields and blocks; product links not in `products` are removed, new ones are added
/// with status «Не начато», kept ones keep their status. `false` when the article is not in the project.
/// Runs on the caller's transaction (see [`lock_article`]).
pub async fn save_in(
    conn: &mut PgConnection,
    project_id: Uuid,
    a: &ArticleSave,
) -> Result<bool, sqlx::Error> {
    let updated = sqlx::query(
        "update blog_articles set toc = $3, faq_questions = $4, faq_answers = $5, updated_at = now()
          where id = $1 and project_id = $2",
    )
    .bind(a.id)
    .bind(project_id)
    .bind(&a.toc)
    .bind(&a.faq_questions)
    .bind(&a.faq_answers)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if updated == 0 {
        return Ok(false);
    }
    let (keys, values): (Vec<&str>, Vec<&str>) = a
        .fields
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .unzip();
    sqlx::query("delete from blog_article_fields where article_id = $1")
        .bind(a.id)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "insert into blog_article_fields (article_id, key, value)
         select $1, k, v from unnest($2::text[], $3::text[]) as t(k, v)",
    )
    .bind(a.id)
    .bind(&keys)
    .bind(&values)
    .execute(&mut *conn)
    .await?;
    sqlx::query("delete from blog_article_blocks where article_id = $1")
        .bind(a.id)
        .execute(&mut *conn)
        .await?;
    for (position, b) in a.blocks.iter().enumerate() {
        sqlx::query(
            "insert into blog_article_blocks (id, article_id, position, kind, text, src, alt, caption)
             values ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(b.id)
        .bind(a.id)
        .bind(position as i32)
        .bind(&b.kind)
        .bind(&b.text)
        .bind(&b.src)
        .bind(&b.alt)
        .bind(&b.caption)
        .execute(&mut *conn)
        .await?;
    }
    sqlx::query(
        "delete from blog_article_products where article_id = $1 and not (product_id = any($2))",
    )
    .bind(a.id)
    .bind(&a.products)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "insert into blog_article_products (article_id, product_id, position)
         select $1, p, o::integer from unnest($2::uuid[]) with ordinality as t(p, o)
         on conflict (article_id, product_id) do update set position = excluded.position",
    )
    .bind(a.id)
    .bind(&a.products)
    .execute(&mut *conn)
    .await?;
    Ok(true)
}

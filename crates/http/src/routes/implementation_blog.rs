//! Gate 3 «Реализация» · «Блог · Компания» (docs/domain/02-gates-3-5.md «Блог · Компания»): the blog articles,
//! «+ Добавить статью», every edit of the article page model, the product links, the block status.

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use guru_db::implementation_blog::{ArticleSave, Articles, BlockRow};
use guru_domain::implementation_blog::{
    self as domain, Article, ArticleField, Block, BlockKind, BlogError, Edit, FaqItem, Node,
};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/implementation/blog", get(get_company_blog))
        .route(
            "/projects/{id}/implementation/blog/articles",
            post(add_blog_article),
        )
        .route(
            "/projects/{id}/implementation/blog/articles/{article}",
            patch(edit_blog_article),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BlogBlock {
    pub id: Uuid,
    pub kind: BlockKind,
    pub text: String,
    pub src: String,
    pub alt: String,
    pub caption: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BlogArticle {
    pub id: Uuid,
    /// Text fields by key (`title`, `summary`, …); an empty field is absent.
    pub fields: BTreeMap<String, String>,
    /// «Оглавление»: never empty.
    pub toc: Vec<String>,
    /// FAQ: never empty.
    pub faq: Vec<FaqItem>,
    /// Visual blocks in order.
    pub blocks: Vec<BlogBlock>,
    /// Linked catalog products.
    pub products: Vec<Uuid>,
    /// Counts toward «Готово» (docs «Блог · Компания · Status»).
    pub ready: bool,
    /// The saved main text, rendered.
    pub body: Vec<Node>,
    /// The publication date when it names a real day (`YYYY-MM-DD`).
    pub publication_day: Option<chrono::NaiveDate>,
    /// The cover ratio the page uses (16/9 unless a known one is saved).
    pub ratio: String,
    /// «Страница автора ↗» when the author link is safe.
    pub social_href: Option<String>,
    /// «Перейти →» when the CTA link is safe.
    pub cta_href: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BlogProduct {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyBlog {
    pub status: BlockStatus,
    /// «N статей · архитектура хаба и шаблон».
    pub count: u32,
    pub articles: Vec<BlogArticle>,
    /// The catalog products an article can be linked to («Связанные товары и услуги»).
    pub products: Vec<BlogProduct>,
}

pub(crate) fn articles(rows: Articles) -> Vec<Article> {
    rows.articles
        .into_iter()
        .map(|a| Article {
            id: a.id,
            fields: rows
                .fields
                .iter()
                .filter(|f| f.article_id == a.id)
                .filter_map(|f| Some((ArticleField::parse(&f.key)?, f.value.clone())))
                .collect(),
            faq: a
                .faq_questions
                .iter()
                .zip(&a.faq_answers)
                .map(|(q, an)| FaqItem {
                    question: q.clone(),
                    answer: an.clone(),
                })
                .collect(),
            toc: a.toc,
            blocks: rows
                .blocks
                .iter()
                .filter(|b| b.article_id == a.id)
                .filter_map(|b| {
                    Some(Block {
                        id: b.id,
                        kind: BlockKind::parse(&b.kind)?,
                        text: b.text.clone(),
                        src: b.src.clone(),
                        alt: b.alt.clone(),
                        caption: b.caption.clone(),
                    })
                })
                .collect(),
            products: rows
                .links
                .iter()
                .filter(|l| l.article_id == a.id)
                .map(|l| l.product_id)
                .collect(),
        })
        .collect()
}

async fn products(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<Vec<BlogProduct>> {
    Ok(guru_db::catalog::list_products(&state.pool, user.id, pid)
        .await?
        .into_iter()
        .filter(|p| !p.name.trim().is_empty())
        .map(|p| BlogProduct {
            id: p.id,
            name: p.name,
        })
        .collect())
}

fn article_view(a: &Article) -> BlogArticle {
    BlogArticle {
        id: a.id,
        fields: a
            .fields
            .iter()
            .map(|(k, v)| (k.key().to_owned(), v.clone()))
            .collect(),
        toc: a.toc.clone(),
        faq: a.faq.clone(),
        blocks: a
            .blocks
            .iter()
            .map(|b| BlogBlock {
                id: b.id,
                kind: b.kind,
                text: b.text.clone(),
                src: b.src.clone(),
                alt: b.alt.clone(),
                caption: b.caption.clone(),
            })
            .collect(),
        products: a.products.clone(),
        ready: domain::article_ready(a),
        body: domain::body(a.get(ArticleField::Body)),
        publication_day: domain::day(a.get(ArticleField::PublicationDate)),
        ratio: domain::ratio(a.get(ArticleField::CoverRatio)).to_owned(),
        social_href: domain::safe_link(a.get(ArticleField::AuthorSocialUrl)),
        cta_href: domain::safe_link(a.get(ArticleField::CtaUrl)),
    }
}

pub(crate) async fn view(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
) -> ApiResult<CompanyBlog> {
    let list = articles(guru_db::implementation_blog::list(&state.pool, user.id, pid).await?);
    Ok(CompanyBlog {
        status: domain::status(&list).into(),
        count: list.len() as u32,
        articles: list.iter().map(article_view).collect(),
        products: products(state, user, pid).await?,
    })
}

fn invalid(e: BlogError) -> ApiError {
    let field = match e {
        BlogError::TooLong => "value",
        BlogError::UnknownEntry | BlogError::LastEntry => "index",
        BlogError::UnknownBlock | BlogError::CannotMove => "block",
        BlogError::WrongBlockField => "field",
    };
    ApiError::validation(field, e.to_string())
}

/// «Блог · Компания»: the articles, their readiness, the products they can link to and the block status.
#[utoipa::path(get, path = "/api/projects/{id}/implementation/blog", tag = "implementation",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyBlog), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_blog(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<CompanyBlog>> {
    require_project(&state, &user, id).await?;
    Ok(Json(view(&state, &user, id).await?))
}

/// «+ Добавить статью»: appends an empty article.
#[utoipa::path(post, path = "/api/projects/{id}/implementation/blog/articles", tag = "implementation",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyBlog), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn add_blog_article(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<CompanyBlog>> {
    require_project(&state, &user, id).await?;
    guru_db::implementation_blog::create(&state.pool, id, Uuid::now_v7()).await?;
    Ok(Json(view(&state, &user, id).await?))
}

/// One edit of an article: a text field, a table-of-contents or FAQ entry, a visual block, a product link.
#[utoipa::path(patch, path = "/api/projects/{id}/implementation/blog/articles/{article}", tag = "implementation",
    request_body = Edit,
    params(("id" = Uuid, Path), ("article" = Uuid, Path)),
    responses((status = 200, body = CompanyBlog), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn edit_blog_article(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, article)): Path<(Uuid, Uuid)>,
    Json(edit): Json<Edit>,
) -> ApiResult<Json<CompanyBlog>> {
    require_project(&state, &user, id).await?;
    // Read, apply and write under the article's row lock: parallel autosaves of different fields both survive.
    let mut tx = state.pool.begin().await?;
    if !guru_db::implementation_blog::lock_article(&mut tx, id, article).await? {
        return Err(ApiError::NotFound);
    }
    let list = articles(guru_db::implementation_blog::list_in(&mut tx, user.id, id).await?);
    let current = list
        .into_iter()
        .find(|a| a.id == article)
        .ok_or(ApiError::NotFound)?;
    if let Edit::Product {
        product,
        linked: true,
    } = &edit
        && !products(&state, &user, id)
            .await?
            .iter()
            .any(|p| p.id == *product)
    {
        return Err(ApiError::validation("product", "unknown product"));
    }
    let next = domain::apply(&current, &edit, Uuid::now_v7()).map_err(invalid)?;
    if next != current {
        let save = ArticleSave {
            id: next.id,
            toc: next.toc.clone(),
            faq_questions: next.faq.iter().map(|q| q.question.clone()).collect(),
            faq_answers: next.faq.iter().map(|q| q.answer.clone()).collect(),
            fields: next
                .fields
                .iter()
                .map(|(k, v)| (k.key().to_owned(), v.clone()))
                .collect(),
            blocks: next
                .blocks
                .iter()
                .map(|b| BlockRow {
                    id: b.id,
                    article_id: next.id,
                    kind: b.kind.key().to_owned(),
                    text: b.text.clone(),
                    src: b.src.clone(),
                    alt: b.alt.clone(),
                    caption: b.caption.clone(),
                })
                .collect(),
            products: next.products.clone(),
        };
        if !guru_db::implementation_blog::save_in(&mut tx, id, &save).await? {
            return Err(ApiError::NotFound);
        }
    }
    tx.commit().await?;
    Ok(Json(view(&state, &user, id).await?))
}

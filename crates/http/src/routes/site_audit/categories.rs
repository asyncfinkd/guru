//! «Категории · Компания» of «Структура сайта — аудит» (docs/domain/01-gates-0-2.md «Категории · Компания»).

use std::collections::{BTreeMap, HashMap};

use axum::extract::{Path, State};
use axum::routing::{patch, post, put};
use axum::{Json, Router};
use guru_db::site_audit_categories::CategoryPageRow;
use guru_domain::gate0::BlockStatus as DomainStatus;
use guru_domain::site_audit::{LinkSource, PageNeeded};
use guru_domain::site_audit_categories::{
    self as cat, CategoryContent, CategoryPage, CategorySection, ProductCard, UrlIssue,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    HubLink, Loaded, MoveDirection, SiteAudit, SiteAuditFieldInput, SiteAuditNeededInput, build,
    field_too_long, found,
};
use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/site-audit/category-pages",
            post(add_category_page),
        )
        .route(
            "/projects/{id}/site-audit/category-pages/{page}/remove",
            post(remove_category_page),
        )
        .route(
            "/projects/{id}/site-audit/category-pages/{page}/name",
            put(rename_category_page),
        )
        .route(
            "/projects/{id}/site-audit/category-pages/{page}/page-needed",
            put(set_category_page_needed),
        )
        .route(
            "/projects/{id}/site-audit/category-pages/{page}/fields",
            patch(set_category_page_field),
        )
        .route(
            "/projects/{id}/site-audit/category-pages/{page}/links",
            post(edit_category_page_links),
        )
        .route(
            "/projects/{id}/site-audit/categories/{category_id}/products/{product_id}/move",
            post(move_category_product),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CategoriesAudit {
    /// The card's status from its pages (before the decision).
    pub status: BlockStatus,
    /// One page per registry category (registry order), then pages added by hand.
    pub pages: Vec<CategoryPageAudit>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CategoryPageAudit {
    /// The category id for a category page, else the page's own id.
    pub id: Uuid,
    /// `None` for a page added by hand.
    pub category_id: Option<Uuid>,
    pub name: String,
    pub page_needed: PageNeeded,
    pub page_status: BlockStatus,
    /// URL from «Платформа» (empty for a page added by hand).
    pub url: String,
    pub fields: BTreeMap<String, String>,
    /// The registry description (the «Intro» of a category page).
    pub description: String,
    /// «Вторая кнопка» of «Лид-магнит врезка».
    pub lead_call: String,
    pub sections: Vec<CategorySectionState>,
    pub products: Vec<CategoryProduct>,
    /// «Пагинация + перелинковка»: the linked pages.
    pub links: Vec<HubLink>,
    /// Keys the picker offers.
    pub choices: Vec<String>,
    /// Pages linking to this page.
    pub incoming: Vec<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CategorySectionState {
    pub section: CategorySection,
    pub status: BlockStatus,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CategoryProduct {
    pub id: Uuid,
    pub name: String,
    /// URL path from «Платформа».
    pub path: String,
    pub url_issue: UrlIssue,
    /// Photo link of the card.
    pub image: String,
    /// The card description: the card's own, else the approved product description, else the product's.
    pub description: String,
    /// The «Описание» input: the card's own, else the approved description.
    pub description_input: String,
    pub price: String,
    /// «Кнопка заказа» / «Кнопка подробностей».
    pub order: String,
    pub details: String,
    /// CTAs of «Стратегическая основа · Продукт/Услуга» for the two buttons: this product's offers only.
    pub cta_choices: Vec<guru_domain::site_audit::CtaChoice>,
}

fn json_list(value: &serde_json::Value) -> Vec<String> {
    serde_json::from_value(value.clone()).unwrap_or_default()
}

/// A linking page: its key, name and the pages it links to.
pub(super) struct Origin {
    pub key: String,
    pub name: String,
    pub refs: Vec<String>,
}

/// Pages linking to `key` («ссылаются: …»), in page order.
pub(super) fn incoming(origins: &[Origin], key: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for o in origins {
        if o.key != key && o.refs.iter().any(|r| r == key) && !names.contains(&o.name) {
            names.push(o.name.clone());
        }
    }
    names
}

struct Built {
    row: Option<CategoryPageRow>,
    id: Uuid,
    category: Option<Uuid>,
    name: String,
    fields: BTreeMap<String, String>,
    description: String,
    url: String,
    products: Vec<CategoryProduct>,
    refs: Vec<String>,
}

impl Loaded {
    /// Category pages with their links, before statuses (the links feed «ссылаются» of every page).
    fn category_pages(&self, sources: &[LinkSource]) -> Vec<Built> {
        let mut members: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        for (c, p) in &self.category_products {
            members.entry(*c).or_default().push(*p);
        }
        let home = self.categories(guru_domain::site_audit::SEGMENT_IMAGE);
        let mut out: Vec<Built> = self
            .categories
            .iter()
            .map(|c| {
                let row = self
                    .category_pages
                    .iter()
                    .find(|r| r.category_id == Some(c.id))
                    .cloned();
                let fields = row
                    .as_ref()
                    .and_then(|r| serde_json::from_value(r.fields.clone()).ok())
                    .unwrap_or_default();
                let products =
                    self.category_products(members.get(&c.id).map(Vec::as_slice), &fields);
                // Positions shared with each other category rank the related links.
                let mut shared: HashMap<String, usize> = HashMap::new();
                for p in members.get(&c.id).into_iter().flatten() {
                    for (other, list) in &members {
                        if *other != c.id && list.contains(p) {
                            *shared.entry(cat::category_key(*other)).or_default() += 1;
                        }
                    }
                }
                let (saved, excluded) = row
                    .as_ref()
                    .map(|r| (json_list(&r.links), json_list(&r.exclusions)))
                    .unwrap_or_default();
                let refs = cat::collection_refs(
                    &cat::category_key(c.id),
                    &saved,
                    &excluded,
                    sources,
                    &shared,
                );
                Built {
                    row,
                    id: c.id,
                    category: Some(c.id),
                    name: c.name.clone(),
                    fields,
                    description: home
                        .iter()
                        .find(|h| h.id == c.id)
                        .map(|h| h.description.clone())
                        .unwrap_or_default(),
                    url: self
                        .platform
                        .categories
                        .get(&c.id)
                        .cloned()
                        .unwrap_or_default(),
                    products,
                    refs,
                }
            })
            .collect();
        out.extend(
            self.category_pages
                .iter()
                .filter(|r| r.category_id.is_none())
                .map(|r| Built {
                    row: Some(r.clone()),
                    id: r.id,
                    category: None,
                    name: r.name.clone(),
                    fields: serde_json::from_value(r.fields.clone()).unwrap_or_default(),
                    description: String::new(),
                    url: String::new(),
                    products: Vec::new(),
                    refs: Vec::new(),
                }),
        );
        out
    }

    fn category_products(
        &self,
        ids: Option<&[Uuid]>,
        fields: &BTreeMap<String, String>,
    ) -> Vec<CategoryProduct> {
        let saved = |id: Uuid, part: &str| {
            fields
                .get(&cat::product_key(id, part))
                .map(|v| v.trim().to_owned())
                .unwrap_or_default()
        };
        ids.unwrap_or_default()
            .iter()
            .filter_map(|id| self.products.iter().find(|p| p.id == *id))
            .map(|p| {
                let url = self
                    .platform
                    .products
                    .get(&p.id)
                    .cloned()
                    .unwrap_or_default();
                let approved = self.approved.get(&p.id).cloned().unwrap_or_default();
                let own = saved(p.id, "description");
                let description = [
                    own.as_str(),
                    approved.trim(),
                    p.description.as_deref().unwrap_or("").trim(),
                ]
                .into_iter()
                .find(|v| !v.is_empty())
                .unwrap_or_default()
                .to_owned();
                let or =
                    |v: String, default: &str| if v.is_empty() { default.to_owned() } else { v };
                CategoryProduct {
                    id: p.id,
                    name: p.name.clone(),
                    path: guru_domain::site_audit::url_path(&url),
                    url_issue: cat::url_issue(&url),
                    image: saved(p.id, "image"),
                    description_input: if own.is_empty() { approved } else { own },
                    description,
                    price: saved(p.id, "price"),
                    order: or(saved(p.id, "order"), cat::DEFAULT_ORDER),
                    details: or(saved(p.id, "details"), cat::DEFAULT_DETAILS),
                    cta_choices: guru_domain::site_audit::cta_choices(
                        self.product_offers
                            .iter()
                            .filter(|o| o.product_id == p.id)
                            .map(|o| {
                                [
                                    o.cta_primary.as_deref(),
                                    o.cta_secondary.as_deref(),
                                    o.cta_alternative.as_deref(),
                                ]
                            }),
                    ),
                }
            })
            .collect()
    }

    /// The «Категории» card and the origins of its links (for «ссылаются» across pages).
    pub(super) fn categories_view(
        &self,
        sources: &[LinkSource],
        mut origins: Vec<Origin>,
    ) -> (CategoriesAudit, DomainStatus, Vec<Origin>) {
        let built = self.category_pages(sources);
        origins.extend(built.iter().filter_map(|b| {
            b.category.map(|c| Origin {
                key: cat::category_key(c),
                name: b.name.clone(),
                refs: b.refs.clone(),
            })
        }));
        let mut statuses = Vec::new();
        let pages = built
            .into_iter()
            .map(|b| {
                let cards: Vec<ProductCard> = b
                    .products
                    .iter()
                    .map(|p| ProductCard {
                        url: self.platform.products.get(&p.id).map_or("", String::as_str),
                        description: &p.description,
                    })
                    .collect();
                let page = CategoryPage {
                    fields: &b.fields,
                    category: b.category.map(|_| CategoryContent {
                        description: &b.description,
                        products: &cards,
                        links: b.refs.len(),
                    }),
                };
                let needed = b
                    .row
                    .as_ref()
                    .map(|r| PageNeeded::from_key(&r.page_needed))
                    .unwrap_or_default();
                // CWV moved to Gate 2 and does not report here yet (docs «Категории · page status»).
                let status = cat::page_status(needed, &b.url, &page, false);
                statuses.push(status);
                let key = b.category.map(cat::category_key).unwrap_or_default();
                let links = b
                    .refs
                    .iter()
                    .map(|k| {
                        let s = sources.iter().find(|s| &s.key == k);
                        HubLink {
                            key: k.clone(),
                            name: s.map(|s| s.name.clone()).unwrap_or_default(),
                            path: s.map(|s| s.path.clone()).unwrap_or_default(),
                            available: s.is_some(),
                            incoming: incoming(&origins, k),
                        }
                    })
                    .collect();
                let choices = if b.category.is_some() {
                    cat::collection_choices(&key, &b.refs, sources)
                        .into_iter()
                        .map(|s| s.key.clone())
                        .collect()
                } else {
                    Vec::new()
                };
                CategoryPageAudit {
                    id: b.id,
                    category_id: b.category,
                    page_needed: needed,
                    page_status: status.into(),
                    lead_call: page.lead_call().to_owned(),
                    sections: CategorySection::ALL
                        .into_iter()
                        .map(|s| CategorySectionState {
                            section: s,
                            status: cat::section_status(s, &page).into(),
                        })
                        .collect(),
                    incoming: if key.is_empty() {
                        Vec::new()
                    } else {
                        incoming(&origins, &key)
                    },
                    links,
                    choices,
                    name: b.name.clone(),
                    url: b.url.clone(),
                    description: b.description.clone(),
                    fields: b.fields.clone(),
                    products: b.products,
                }
            })
            .collect();
        let status = cat::pages_status(&statuses);
        (
            CategoriesAudit {
                status: status.into(),
                pages,
            },
            status,
            origins,
        )
    }
}

/// The stored page of `page` (a category id or the id of a page added by hand); a 404 when unknown.
pub(super) async fn resolve(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    page: Uuid,
) -> ApiResult<Uuid> {
    guru_db::site_audit_categories::resolve(&state.pool, user.id, pid, page)
        .await?
        .ok_or(ApiError::NotFound)
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/category-pages", tag = "analytics",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn add_category_page(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if guru_db::site_audit_categories::count_added(&state.pool, id).await? >= cat::MAX_PAGES as i64
    {
        return Err(ApiError::validation(
            "page",
            format!("Не больше {} страниц.", cat::MAX_PAGES),
        ));
    }
    guru_db::site_audit_categories::add(&state.pool, user.id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/category-pages/{page}/remove", tag = "analytics",
    params(("id" = Uuid, Path), ("page" = Uuid, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn remove_category_page(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, page)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    found(guru_db::site_audit_categories::remove(&state.pool, user.id, id, page).await?)?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CategoryPageNameInput {
    pub name: String,
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/category-pages/{page}/name", tag = "analytics",
    params(("id" = Uuid, Path), ("page" = Uuid, Path)), request_body = CategoryPageNameInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn rename_category_page(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, page)): Path<(Uuid, Uuid)>,
    Json(input): Json<CategoryPageNameInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if input.name.chars().count() > 200 {
        return Err(ApiError::validation("name", "Не длиннее 200 символов."));
    }
    let row = resolve(&state, &user, id, page).await?;
    if !guru_db::site_audit_categories::rename(&state.pool, id, row, input.name.trim()).await? {
        return Err(ApiError::validation(
            "name",
            "Название категории меняется в Платформе.",
        ));
    }
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/category-pages/{page}/page-needed", tag = "analytics",
    params(("id" = Uuid, Path), ("page" = Uuid, Path)), request_body = SiteAuditNeededInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_category_page_needed(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, page)): Path<(Uuid, Uuid)>,
    Json(input): Json<SiteAuditNeededInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let row = resolve(&state, &user, id, page).await?;
    guru_db::site_audit_categories::set_needed(&state.pool, id, row, input.page_needed.key())
        .await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(patch, path = "/api/projects/{id}/site-audit/category-pages/{page}/fields", tag = "analytics",
    params(("id" = Uuid, Path), ("page" = Uuid, Path)), request_body = SiteAuditFieldInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_category_page_field(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, page)): Path<(Uuid, Uuid)>,
    Json(input): Json<SiteAuditFieldInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if !cat::valid_key(&input.key) {
        return Err(ApiError::validation("key", "Неизвестное поле страницы."));
    }
    field_too_long(&input.key, &input.value)?;
    if input.key == "trust_has_reviews" && !["", "yes", "no"].contains(&input.value.as_str()) {
        return Err(ApiError::validation(
            "value",
            "Выберите «Да», «Нет» или «Не указано».",
        ));
    }
    let row = resolve(&state, &user, id, page).await?;
    guru_db::site_audit_categories::set_field(&state.pool, id, row, &input.key, &input.value)
        .await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CategoryLinkInput {
    /// `LinkSource.key`.
    pub key: String,
    /// True takes the page out of the links; false adds it.
    pub remove: bool,
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/category-pages/{page}/links", tag = "analytics",
    params(("id" = Uuid, Path), ("page" = Uuid, Path)), request_body = CategoryLinkInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn edit_category_page_links(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, page)): Path<(Uuid, Uuid)>,
    Json(input): Json<CategoryLinkInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let loaded = Loaded::load(&state, &user, id).await?;
    let sources = loaded.sources();
    let audit = loaded.view();
    let current = audit
        .categories
        .pages
        .iter()
        .find(|p| p.id == page && p.category_id.is_some())
        .ok_or_else(|| {
            ApiError::validation("page", "Перелинковка доступна только страницам категорий.")
        })?;
    let allowed = if input.remove {
        current.links.iter().any(|l| l.key == input.key)
    } else {
        current.choices.contains(&input.key)
    };
    if !allowed {
        return Err(ApiError::validation("key", "Выберите страницу проекта."));
    }
    let row = resolve(&state, &user, id, page).await?;
    let stored = loaded
        .category_pages
        .iter()
        .find(|r| r.id == row || r.category_id == Some(page));
    let saved = stored.map(|r| json_list(&r.links)).unwrap_or_default();
    let excluded = stored.map(|r| json_list(&r.exclusions)).unwrap_or_default();
    let (links, exclusions) =
        cat::edit_collection(&saved, &excluded, &input.key, input.remove, &sources);
    let json =
        |v: &Vec<String>| serde_json::to_value(v).map_err(|e| ApiError::Internal(e.to_string()));
    guru_db::site_audit_categories::set_links(
        &state.pool,
        id,
        row,
        json(&links)?,
        json(&exclusions)?,
    )
    .await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductMoveInput {
    pub direction: MoveDirection,
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/categories/{category_id}/products/{product_id}/move",
    tag = "analytics", params(("id" = Uuid, Path), ("category_id" = Uuid, Path), ("product_id" = Uuid, Path)),
    request_body = ProductMoveInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn move_category_product(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, category_id, product_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<ProductMoveInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let up = matches!(input.direction, MoveDirection::Up);
    let moved = guru_db::catalog::move_category_product(
        &state.pool,
        user.id,
        id,
        category_id,
        product_id,
        up,
    )
    .await?;
    // At the edge nothing moves; a position not in the category is a 404.
    if !moved
        && !guru_db::catalog::category_products(&state.pool, user.id, id)
            .await?
            .contains(&(category_id, product_id))
    {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id).await?))
}

//! «Семантика страницы» of every audited page (docs/domain/01-gates-0-2.md «Семантика страницы»).

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::routing::{post, put};
use axum::{Json, Router};
use guru_domain::site_audit::AuditCard;
use guru_domain::site_audit_generic as generic;
use guru_domain::site_audit_semantics::{self as semantics, Metrics, MetricsByKey, Source};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{Loaded, SiteAudit, build};
use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/site-audit/semantics",
            put(set_page_semantics),
        )
        .route(
            "/projects/{id}/site-audit/semantics/analyze",
            post(analyze_page_semantics),
        )
        .route(
            "/projects/{id}/site-audit/semantics/import/preview",
            post(preview_page_semantics_import),
        )
        .route(
            "/projects/{id}/site-audit/semantics/import",
            post(import_page_semantics),
        )
}

/// The queries of one page (pages without any are left out).
#[derive(Debug, Serialize, ToSchema)]
pub struct PageSemantics {
    /// `<card>` for a one-page card, `categories:<page id>`, `landing:<page id>`, `product:<product id>`.
    pub page: String,
    pub keywords: Vec<SemanticKeyword>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SemanticKeyword {
    pub value: String,
    /// Metrics from an imported file.
    pub metrics: Option<Metrics>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SemanticsInput {
    pub page: String,
    /// The rows as shown, in order (blanks and repeats are dropped).
    pub keywords: Vec<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SemanticsPageInput {
    pub page: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SemanticsFile {
    /// The file's rows of cell text (CSV, or the first sheet of XLS / XLSX).
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SemanticsPreview {
    /// `phrase,source,status` (ГУРУ format) rather than a first-column list.
    pub guru_format: bool,
    /// Phrases to apply (blank rows and repeats inside the file dropped).
    pub count: usize,
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SemanticsImportMode {
    /// «Добавить к существующим».
    Add,
    /// «Заменить полностью».
    Replace,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SemanticsImport {
    pub page: String,
    pub mode: SemanticsImportMode,
    pub rows: Vec<Vec<String>>,
}

/// A page that has «Семантика страницы».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PageRef {
    Card(AuditCard),
    Category(Uuid),
    Landing(Uuid),
    /// «Карточка товара» of a product.
    Product(Uuid),
    /// «Страница услуги» of a service.
    Service(Uuid),
}

impl PageRef {
    fn parse(page: &str) -> Option<PageRef> {
        if let Some(id) = page.strip_prefix("categories:") {
            return id.parse().ok().map(PageRef::Category);
        }
        if let Some(id) = page.strip_prefix("landing:") {
            return id.parse().ok().map(PageRef::Landing);
        }
        if let Some(id) = page.strip_prefix("product:") {
            return id.parse().ok().map(PageRef::Product);
        }
        if let Some(id) = page.strip_prefix("service:") {
            return id.parse().ok().map(PageRef::Service);
        }
        let card = AuditCard::from_key(page)?;
        (matches!(
            card,
            AuditCard::Home | AuditCard::CatalogHub | AuditCard::Blog | AuditCard::Delivery
        ) || generic::template(card).is_some())
        .then_some(PageRef::Card(card))
    }
}

/// A page's texts as the view shows them.
struct Page<'a> {
    key: String,
    name: Option<&'a str>,
    fields: &'a BTreeMap<String, String>,
    items: Option<serde_json::Value>,
    category_description: Option<&'a str>,
}

fn pages(audit: &SiteAudit) -> Vec<Page<'_>> {
    let one = |card: AuditCard, fields| Page {
        key: card.key().to_owned(),
        name: None,
        fields,
        items: None,
        category_description: None,
    };
    let mut out = vec![
        Page {
            items: serde_json::to_value(&audit.home.cases).ok(),
            ..one(AuditCard::Home, &audit.home.fields)
        },
        Page {
            name: Some(&audit.hub.name),
            ..one(AuditCard::CatalogHub, &audit.hub.fields)
        },
    ];
    out.extend(audit.categories.pages.iter().map(|p| Page {
        key: format!("categories:{}", p.id),
        name: Some(&p.name),
        fields: &p.fields,
        items: None,
        category_description: p.category_id.map(|_| p.description.as_str()),
    }));
    out.push(one(AuditCard::Blog, &audit.blog.fields));
    out.push(one(AuditCard::Delivery, &audit.delivery.fields));
    out.extend(audit.pages.iter().map(|p| one(p.card, &p.fields)));
    out.extend(audit.landing.pages.iter().map(|p| Page {
        key: format!("landing:{}", p.id),
        name: Some(&p.name),
        fields: &p.fields,
        items: None,
        category_description: None,
    }));
    out.extend(audit.products.iter().map(|p| Page {
        key: format!("product:{}", p.product_id),
        name: Some(&p.name),
        fields: &p.fields,
        items: None,
        category_description: None,
    }));
    out.extend(audit.services.iter().map(|p| Page {
        key: format!("service:{}", p.product_id),
        name: Some(&p.name),
        fields: &p.fields,
        items: None,
        category_description: None,
    }));
    out
}

fn keywords(page: &Page<'_>) -> Vec<String> {
    semantics::parse(page.fields.get(semantics::FIELD).map_or("", String::as_str))
}

impl Loaded {
    fn semantic_metrics(&self, page: &str) -> MetricsByKey {
        self.semantics
            .iter()
            .find(|r| r.page == page)
            .and_then(|r| serde_json::from_value(r.metrics.clone()).ok())
            .unwrap_or_default()
    }

    pub(super) fn semantics_view(&self, audit: &SiteAudit) -> Vec<PageSemantics> {
        pages(audit)
            .iter()
            .filter_map(|p| {
                let values = keywords(p);
                if values.is_empty() {
                    return None;
                }
                let metrics = self.semantic_metrics(&p.key);
                Some(PageSemantics {
                    page: p.key.clone(),
                    keywords: values
                        .into_iter()
                        .map(|value| SemanticKeyword {
                            metrics: metrics
                                .get(&guru_domain::keyword::normalize(&value))
                                .cloned(),
                            value,
                        })
                        .collect(),
                })
            })
            .collect()
    }
}

/// The page, its current queries and metrics.
struct Current {
    page: PageRef,
    key: String,
    source: Source,
    keywords: Vec<String>,
    metrics: MetricsByKey,
}

async fn current(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    page: &str,
) -> ApiResult<Current> {
    let reference = PageRef::parse(page)
        .ok_or_else(|| ApiError::validation("page", "Неизвестная страница."))?;
    let loaded = Loaded::load(state, user, pid).await?;
    let audit = loaded.view();
    let found = pages(&audit)
        .into_iter()
        .find(|p| p.key == page)
        .ok_or(ApiError::NotFound)?;
    Ok(Current {
        page: reference,
        key: found.key.clone(),
        source: Source::page(
            found.name,
            found.fields,
            found.items.as_ref(),
            found.category_description,
        ),
        keywords: keywords(&found),
        metrics: loaded.semantic_metrics(page),
    })
}

/// Writes the list into «Ключевые слова» and the metrics.
async fn save(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    current: &Current,
    values: &[String],
    metrics: &MetricsByKey,
) -> ApiResult<()> {
    if values.len() > semantics::MAX_KEYWORDS {
        return Err(ApiError::validation(
            "keywords",
            format!("Не больше {} запросов.", semantics::MAX_KEYWORDS),
        ));
    }
    let text = semantics::join(values);
    if text.chars().count() > semantics::MAX_TEXT {
        return Err(ApiError::validation(
            "keywords",
            format!("Список запросов длиннее {} символов.", semantics::MAX_TEXT),
        ));
    }
    let pool = &state.pool;
    let mut key = current.key.clone();
    match current.page {
        PageRef::Card(card) => {
            super::found(
                guru_db::site_audit::set_field(
                    pool,
                    user.id,
                    pid,
                    card.key(),
                    semantics::FIELD,
                    &text,
                )
                .await?,
            )?;
        }
        PageRef::Category(page) => {
            let row = super::categories::resolve(state, user, pid, page).await?;
            guru_db::site_audit_categories::set_field(pool, pid, row, semantics::FIELD, &text)
                .await?;
        }
        PageRef::Landing(page) => {
            let row = super::landing::resolve(state, user, pid, page).await?;
            guru_db::site_audit_landing::set_field(pool, pid, row, semantics::FIELD, &text).await?;
            // The default page becomes a page of its own on its first edit.
            if page.is_nil() {
                key = format!("landing:{row}");
            }
        }
        PageRef::Product(product) => {
            if !guru_db::site_product_pages::set_field(pool, pid, product, semantics::FIELD, &text)
                .await?
            {
                return Err(ApiError::NotFound);
            }
        }
        PageRef::Service(product) => {
            if !guru_db::site_service_pages::set_field(pool, pid, product, semantics::FIELD, &text)
                .await?
            {
                return Err(ApiError::NotFound);
            }
        }
    }
    if *metrics != current.metrics || key != current.key {
        let value = serde_json::to_value(metrics).map_err(|e| ApiError::Internal(e.to_string()))?;
        guru_db::site_semantics::save(pool, pid, &key, value).await?;
    }
    Ok(())
}

/// An edit of the list: typing in a row, «+» then typing, «×». Metrics follow a query retyped in place.
#[utoipa::path(put, path = "/api/projects/{id}/site-audit/semantics", tag = "analytics", params(("id" = Uuid, Path)),
    request_body = SemanticsInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_page_semantics(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<SemanticsInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if input.keywords.len() > semantics::MAX_KEYWORDS {
        return Err(ApiError::validation(
            "keywords",
            format!("Не больше {} запросов.", semantics::MAX_KEYWORDS),
        ));
    }
    let current = current(&state, &user, id, &input.page).await?;
    let (values, metrics) = semantics::edit(&current.keywords, &input.keywords, &current.metrics);
    save(&state, &user, id, &current, &values, &metrics).await?;
    Ok(Json(build(&state, &user, id).await?))
}

/// «Анализировать текст»: candidates from the page's texts are added (up to 30 queries in all).
#[utoipa::path(post, path = "/api/projects/{id}/site-audit/semantics/analyze", tag = "analytics",
    params(("id" = Uuid, Path)), request_body = SemanticsPageInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn analyze_page_semantics(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<SemanticsPageInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let current = current(&state, &user, id, &input.page).await?;
    let generated = semantics::analyze(&current.source, &current.keywords);
    if !generated.is_empty() {
        let values = semantics::unique(current.keywords.iter().chain(&generated));
        save(&state, &user, id, &current, &values, &current.metrics).await?;
    }
    Ok(Json(build(&state, &user, id).await?))
}

fn check_rows(rows: &[Vec<String>]) -> ApiResult<()> {
    if rows.len() > semantics::MAX_IMPORT_ROWS {
        return Err(ApiError::validation(
            "rows",
            "Слишком много строк в файле (больше 10 000).",
        ));
    }
    Ok(())
}

/// What an import would apply, for «Семантика страницы · как применить N фраз?».
#[utoipa::path(post, path = "/api/projects/{id}/site-audit/semantics/import/preview", tag = "analytics",
    params(("id" = Uuid, Path)), request_body = SemanticsFile,
    responses((status = 200, body = SemanticsPreview), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn preview_page_semantics_import(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<SemanticsFile>,
) -> ApiResult<Json<SemanticsPreview>> {
    require_project(&state, &user, id).await?;
    check_rows(&input.rows)?;
    let parsed = semantics::parse_import(&input.rows);
    Ok(Json(SemanticsPreview {
        guru_format: parsed.guru_format,
        count: parsed.entries.len(),
    }))
}

/// «Добавить к существующим» / «Заменить полностью» with the file's phrases and metrics.
#[utoipa::path(post, path = "/api/projects/{id}/site-audit/semantics/import", tag = "analytics",
    params(("id" = Uuid, Path)), request_body = SemanticsImport,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn import_page_semantics(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<SemanticsImport>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    check_rows(&input.rows)?;
    let parsed = semantics::parse_import(&input.rows);
    if parsed.entries.is_empty() {
        return Err(ApiError::validation(
            "rows",
            "В файле не найдено ни одной непустой фразы.",
        ));
    }
    let current = current(&state, &user, id, &input.page).await?;
    let replace = matches!(input.mode, SemanticsImportMode::Replace);
    let (values, metrics) =
        semantics::apply_import(&current.keywords, &current.metrics, parsed, replace);
    save(&state, &user, id, &current, &values, &metrics).await?;
    Ok(Json(build(&state, &user, id).await?))
}

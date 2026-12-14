//! «Семантика страницы» of every audited page (docs/domain/01-gates-0-2.md «Семантика страницы»).

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use guru_domain::comparison::Relevance;
use guru_domain::page_semantic_link::{self as link, Link, LinkStatus, LinksByKey, Offer};
use guru_domain::site_audit::AuditCard;
use guru_domain::site_audit_generic as generic;
use guru_domain::site_audit_semantics::{self as semantics, Metrics, MetricsByKey, Source};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{Loaded, SiteAudit, build};
use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::product_demand::ProductDemandSource;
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
        .route(
            "/projects/{id}/site-audit/semantics/sources",
            get(get_page_semantic_sources),
        )
        .route(
            "/projects/{id}/site-audit/semantics/pick",
            post(pick_page_semantic),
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
    /// The normalised query (the key of its metrics and of its «Семантика и спрос» link).
    pub key: String,
    /// Metrics from an imported file.
    pub metrics: Option<Metrics>,
    /// Picked from «Семантика и спрос» of the page's product (`GET …/semantics/sources` says how it stands today).
    pub link: Option<Link>,
    /// A product page's query marked «Не релевантна» (in «Семантика и спрос» or here): it stays on the page.
    pub not_relevant: bool,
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

    fn semantic_links(&self, page: &str) -> LinksByKey {
        self.semantics
            .iter()
            .find(|r| r.page == page)
            .and_then(|r| serde_json::from_value(r.links.clone()).ok())
            .unwrap_or_default()
    }

    /// A product page's query without metrics of its own shows its «Семантика и спрос» metrics (the metrics
    /// import writes there).
    fn demand_metrics(&self, product: Uuid, key: &str) -> Option<Metrics> {
        let row = self
            .demand_rows
            .iter()
            .find(|r| r.product_id == product && r.key == key)?;
        let v = |x: &String| Some(x.trim().to_owned()).filter(|x| !x.is_empty());
        let m = Metrics {
            vol: v(&row.vol),
            query_count: v(&row.query_count),
            forecast_clicks: v(&row.forecast_clicks),
            click_price: v(&row.click_price),
            bid: v(&row.bid),
            forecast_budget: v(&row.forecast_budget),
            traffic_volume: None,
        };
        (m != Metrics::default()).then_some(m)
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
                let links = self.semantic_links(&p.key);
                let product = PageRef::parse(&p.key)
                    .and_then(own_source)
                    .map(|(id, _)| id);
                Some(PageSemantics {
                    page: p.key.clone(),
                    keywords: values
                        .into_iter()
                        .map(|value| {
                            let key = guru_domain::keyword::normalize(&value);
                            SemanticKeyword {
                                metrics: metrics.get(&key).cloned().or_else(|| {
                                    product.and_then(|id| self.demand_metrics(id, &key))
                                }),
                                link: links.get(&key).cloned(),
                                not_relevant: product.is_some_and(|id| {
                                    self.not_relevant.contains(&(id, key.clone()))
                                }),
                                key,
                                value,
                            }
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
    links: LinksByKey,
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
        links: loaded.semantic_links(page),
    })
}

/// Writes the list into «Ключевые слова», the metrics and the links (a link goes with its query).
async fn save(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    current: &Current,
    values: &[String],
    metrics: &MetricsByKey,
    links: &LinksByKey,
) -> ApiResult<()> {
    let links = link::retain(links, values);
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
    if *metrics != current.metrics || links != current.links || key != current.key {
        let json = |v: serde_json::Result<serde_json::Value>| {
            v.map_err(|e| ApiError::Internal(e.to_string()))
        };
        guru_db::site_semantics::save(
            pool,
            pid,
            &key,
            json(serde_json::to_value(metrics))?,
            json(serde_json::to_value(&links))?,
        )
        .await?;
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
    save(
        &state,
        &user,
        id,
        &current,
        &values,
        &metrics,
        &current.links,
    )
    .await?;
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
        save(
            &state,
            &user,
            id,
            &current,
            &values,
            &current.metrics,
            &current.links,
        )
        .await?;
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
    save(
        &state,
        &user,
        id,
        &current,
        &values,
        &metrics,
        &current.links,
    )
    .await?;
    Ok(Json(build(&state, &user, id).await?))
}

/// «→ На страницу» of «Семантика и спрос»: the phrase appended once to a product's page. No link is recorded, so its
/// text stays editable on the page (docs «Семантика и спрос · → На страницу»).
pub(crate) async fn append_query(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    page: &str,
    phrase: &str,
) -> ApiResult<()> {
    let current = current(state, user, pid, page).await?;
    let key = guru_domain::keyword::normalize(phrase);
    if current
        .keywords
        .iter()
        .any(|v| guru_domain::keyword::normalize(v) == key)
    {
        return Ok(());
    }
    let values = semantics::unique(current.keywords.iter().map(String::as_str).chain([phrase]));
    save(
        state,
        user,
        pid,
        &current,
        &values,
        &current.metrics,
        &current.links,
    )
    .await
}

/// «Семантика страницы» unticked in «Семантика и спрос»: the query (and its page metrics and link) leaves a
/// product's page. The caller keeps the phrase in the analysis first.
pub(crate) async fn remove_query(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    page: &str,
    key: &str,
) -> ApiResult<()> {
    let current = current(state, user, pid, page).await?;
    let next: Vec<String> = current
        .keywords
        .iter()
        .filter(|v| guru_domain::keyword::normalize(v) != key)
        .cloned()
        .collect();
    if next.len() == current.keywords.len() {
        return Ok(());
    }
    let (values, metrics) = semantics::edit(&current.keywords, &next, &current.metrics);
    save(
        state,
        user,
        pid,
        &current,
        &values,
        &metrics,
        &current.links,
    )
    .await
}

/// The page's own source in «Семантика и спрос» (a page query alone is not a source for the page itself).
fn own_source(page: PageRef) -> Option<(Uuid, ProductDemandSource)> {
    match page {
        PageRef::Product(p) => Some((p, ProductDemandSource::ProductPage)),
        PageRef::Service(p) => Some((p, ProductDemandSource::ServicePage)),
        _ => None,
    }
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct SemanticSourcesQuery {
    /// `product:<product id>` or `service:<product id>`.
    pub page: String,
}

/// How a phrase of «Семантика и спрос» stands on the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SemanticOnPage {
    /// Not on the page.
    Absent,
    /// Typed by hand (or imported / analysed): picking it records the link and keeps its text and metrics.
    Manual,
    /// Already picked.
    Linked,
}

/// A phrase «Семантика страницы» offers.
#[derive(Debug, Serialize, ToSchema)]
pub struct SemanticOffer {
    /// The «Семантика и спрос» row key.
    pub key: String,
    pub phrase: String,
    /// «Высокая» (offered by default) or «Средняя» (on request).
    pub relevance: Relevance,
    pub recommended: bool,
    /// Its sources in «Семантика и спрос», this page left out.
    pub sources: Vec<ProductDemandSource>,
    /// Stored in the analysis.
    pub stored: bool,
    pub on_page: SemanticOnPage,
}

/// A picked query of the page against its source today.
#[derive(Debug, Serialize, ToSchema)]
pub struct SemanticLinkState {
    pub key: String,
    pub status: LinkStatus,
    /// The relevance when picked.
    pub picked: Relevance,
    /// The relevance today (`null` = «Не оценено» or the source is gone).
    pub relevance: Option<Relevance>,
    pub sources: Vec<ProductDemandSource>,
    pub stored: bool,
    /// The source is marked «Не релевантна».
    pub not_relevant: bool,
}

/// «Выбрать из «Семантики и спроса»» of a product's page.
#[derive(Debug, Serialize, ToSchema)]
pub struct PageSemanticSources {
    pub page: String,
    pub product_id: Uuid,
    /// «Высокая» first, then «Средняя»; list order of «Семантика и спрос» within each.
    pub offers: Vec<SemanticOffer>,
    /// Phrases not offered: «Низкая».
    pub low: u32,
    /// Phrases not offered: «Не оценено».
    pub unrated: u32,
    /// Phrases not offered: marked «Не релевантна».
    pub not_relevant: u32,
    /// Every picked query of the page.
    pub links: Vec<SemanticLinkState>,
}

/// The page's product and its «Семантика и спрос» rows that are sources for the page.
struct Sources {
    current: Current,
    product: Uuid,
    rows: Vec<SourceRow>,
}

struct SourceRow {
    key: String,
    phrase: String,
    sources: Vec<ProductDemandSource>,
    stored: bool,
    relevance: Option<Relevance>,
    not_relevant: bool,
}

async fn sources(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    page: &str,
) -> ApiResult<Sources> {
    let current = current(state, user, pid, page).await?;
    let (product, own) = own_source(current.page).ok_or_else(|| {
        ApiError::validation(
            "page",
            "Выбор из «Семантики и спроса» есть только на страницах продукта.",
        )
    })?;
    let demand = crate::routes::product_demand::load(state, user, pid, product).await?;
    let rows = demand
        .source_phrases()
        .filter_map(|p| {
            let sources: Vec<ProductDemandSource> =
                p.sources.iter().copied().filter(|s| *s != own).collect();
            (p.stored || !sources.is_empty()).then(|| SourceRow {
                key: p.key.to_owned(),
                phrase: p.phrase.to_owned(),
                sources,
                stored: p.stored,
                relevance: p.relevance,
                not_relevant: p.not_relevant,
            })
        })
        .collect();
    Ok(Sources {
        current,
        product,
        rows,
    })
}

/// The phrases of the page's product «Семантика страницы» offers and how its picked queries stand.
#[utoipa::path(get, path = "/api/projects/{id}/site-audit/semantics/sources", tag = "analytics",
    params(("id" = Uuid, Path), SemanticSourcesQuery),
    responses((status = 200, body = PageSemanticSources), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn get_page_semantic_sources(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(query): Query<SemanticSourcesQuery>,
) -> ApiResult<Json<PageSemanticSources>> {
    require_project(&state, &user, id).await?;
    let Sources {
        current,
        product,
        rows,
    } = sources(&state, &user, id, &query.page).await?;
    let on_page: std::collections::HashSet<String> = current
        .keywords
        .iter()
        .map(|v| guru_domain::keyword::normalize(v))
        .collect();
    let (mut low, mut unrated, mut not_relevant) = (0, 0, 0);
    let mut offers: Vec<SemanticOffer> = Vec::new();
    for r in &rows {
        if r.not_relevant {
            not_relevant += 1;
            continue;
        }
        let relevance = match (link::offer(r.relevance), r.relevance) {
            (Offer::NotOffered, Some(_)) => {
                low += 1;
                continue;
            }
            (Offer::NotOffered, None) => {
                unrated += 1;
                continue;
            }
            (_, Some(relevance)) => relevance,
            (_, None) => continue,
        };
        offers.push(SemanticOffer {
            key: r.key.clone(),
            phrase: r.phrase.clone(),
            relevance,
            recommended: link::offer(r.relevance) == Offer::Recommended,
            sources: r.sources.clone(),
            stored: r.stored,
            on_page: if current.links.contains_key(&r.key) && on_page.contains(&r.key) {
                SemanticOnPage::Linked
            } else if on_page.contains(&r.key) {
                SemanticOnPage::Manual
            } else {
                SemanticOnPage::Absent
            },
        });
    }
    offers.sort_by_key(|o| !o.recommended);
    let links = current
        .keywords
        .iter()
        .filter_map(|v| {
            let key = guru_domain::keyword::normalize(v);
            let l = current.links.get(&key)?;
            let source = rows
                .iter()
                .find(|r| r.key == key && l.product_id == product);
            Some(SemanticLinkState {
                status: match source {
                    Some(r) if r.not_relevant => LinkStatus::NotRecommended,
                    _ => link::status(l, source.map(|r| r.relevance)),
                },
                not_relevant: source.is_some_and(|r| r.not_relevant),
                picked: l.relevance,
                relevance: source.and_then(|r| r.relevance),
                sources: source.map(|r| r.sources.clone()).unwrap_or_default(),
                stored: source.is_some_and(|r| r.stored),
                key,
            })
        })
        .collect();
    Ok(Json(PageSemanticSources {
        page: current.key.clone(),
        product_id: product,
        offers,
        low,
        unrated,
        not_relevant,
        links,
    }))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SemanticPickInput {
    /// `product:<product id>` or `service:<product id>`.
    pub page: String,
    /// The «Семантика и спрос» row key of the page's product.
    pub key: String,
}

/// Picks a phrase of «Семантика и спрос» for the page: added once (a query typed by hand keeps its text and metrics),
/// never H1 / Title / Description, never a status.
#[utoipa::path(post, path = "/api/projects/{id}/site-audit/semantics/pick", tag = "analytics",
    params(("id" = Uuid, Path)), request_body = SemanticPickInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn pick_page_semantic(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<SemanticPickInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let Sources {
        current,
        product,
        rows,
    } = sources(&state, &user, id, &input.page).await?;
    let row = rows.iter().find(|r| r.key == input.key).ok_or_else(|| {
        ApiError::validation(
            "key",
            "Этой фразы нет в «Семантике и спросе» этого продукта.",
        )
    })?;
    if row.not_relevant {
        return Err(ApiError::validation(
            "key",
            "Фраза отмечена «Не релевантна» и не предлагается для страницы.",
        ));
    }
    let (values, links, picked) = link::pick(
        &current.keywords,
        &current.links,
        link::Source {
            product_id: product,
            key: &row.key,
            phrase: &row.phrase,
            relevance: row.relevance,
        },
    )
    .map_err(|e| ApiError::validation("key", e.to_string()))?;
    if picked != link::Picked::Already {
        save(
            &state,
            &user,
            id,
            &current,
            &values,
            &current.metrics,
            &links,
        )
        .await?;
    }
    Ok(Json(build(&state, &user, id).await?))
}

/// Resolve the same page identities used by Gate 1 and the Webmaster page refresh.
pub(crate) async fn webmaster_targets(
    state: &AppState,
    user: Uuid,
    project: Uuid,
) -> ApiResult<BTreeMap<String, Vec<guru_domain::webmaster_queries::WebmasterQueryTarget>>> {
    use guru_domain::webmaster_queries::{WebmasterQueryTarget, query_key};

    let loaded = Loaded::load_for_user(state, user, project).await?;
    let audit = loaded.view();
    let pool = &state.pool;
    let (company, product, ratings) = tokio::try_join!(
        guru_db::keywords::list(pool, user, project, None),
        guru_db::keywords::list_products(pool, user, project),
        guru_db::comparison::phrases(pool, user, project),
    )?;
    let mut result = BTreeMap::<String, Vec<_>>::new();
    for page in audit.semantics {
        let Some((key, owner)) = webmaster_page_key(&loaded, &page.page) else {
            continue;
        };
        let product_ratings = match owner {
            Some(id) => guru_db::product_demand::relevance(pool, user, project, id).await?,
            None => Vec::new(),
        };
        for term in page.keywords {
            let query = query_key(&term.value);
            let source = if owner.is_some() { &product } else { &company };
            let source_id = source
                .iter()
                .find(|row| {
                    row.product_id == owner
                        && row.status == "confirmed"
                        && query_key(&row.value) == query
                })
                .map(|row| row.id);
            let demand = loaded.demand_rows.iter().find(|row| {
                Some(row.product_id) == owner
                    && row.key == term.key
                    && query_key(&row.phrase) == query
            });
            let relevance = if owner.is_some() {
                product_ratings
                    .iter()
                    .find(|row| row.key == term.key)
                    .and_then(|row| Relevance::parse(&row.rating))
            } else {
                ratings
                    .iter()
                    .find(|row| row.key == term.key)
                    .and_then(|row| row.relevance.as_deref().and_then(Relevance::parse))
            };
            result
                .entry(key.clone())
                .or_default()
                .push(WebmasterQueryTarget {
                    key: query,
                    semantic_key: term.key,
                    phrase: term.value,
                    source_id,
                    semantic_page: page.page.clone(),
                    // Gate 1's imported volume can be a Direct impression forecast.
                    // Wordstat frequency requires evidence from Wordstat itself.
                    wordstat_frequency: None,
                    relevance,
                    not_relevant: term.not_relevant,
                    jtbd_id: demand.and_then(|row| row.additional_jtbd_id),
                    jtbd_scope: demand.and_then(|row| row.target.clone()),
                });
        }
    }
    Ok(result)
}

fn webmaster_page_key(loaded: &Loaded, page: &str) -> Option<(String, Option<Uuid>)> {
    let (key, owner) = match PageRef::parse(page)? {
        PageRef::Product(id) | PageRef::Service(id) => (format!("product:{id}"), Some(id)),
        PageRef::Category(id) => {
            let category = loaded
                .category_pages
                .iter()
                .find(|page| page.id == id)?
                .category_id?;
            (format!("category:{category}"), None)
        }
        PageRef::Landing(id) => {
            let platform = loaded
                .landing_pages
                .iter()
                .find(|page| page.id == id)?
                .platform_page_id?;
            (format!("custom:{platform}"), None)
        }
        PageRef::Card(card) => {
            let key = match card {
                AuditCard::CatalogHub => "catalog",
                AuditCard::Home
                | AuditCard::Blog
                | AuditCard::Contacts
                | AuditCard::About
                | AuditCard::Delivery => card.key(),
                _ => return None,
            };
            (format!("fixed:{key}"), None)
        }
    };
    Some((key, owner))
}

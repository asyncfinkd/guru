//! Gate 1 «Спрос, ценность, позиционирование · Продукт/Услуга» → «Семантика и спрос»: the product's phrases from
//! every source in one list, their metrics, JTBD groups and relevance.
//! Rules: docs/domain/01-gates-0-2.md «Спрос, ценность, позиционирование · Продукт/Услуга».

use std::collections::{BTreeMap, HashMap};

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use guru_db::keywords::NewKeyword;
use guru_domain::comparison::Relevance;
use guru_domain::demand::{self as demand, Metric, Values};
use guru_domain::keyword::{self, Source, normalize};
use guru_domain::product::Jtbd;
use guru_domain::product_demand::{self as domain, Assignment, Benchmark, Bucket, Filter};
use guru_domain::site_audit_semantics::{self as semantics, Metrics, MetricsByKey};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::{BlockStatus, require_project, text_error};

pub fn router() -> Router<AppState> {
    let base = "/projects/{id}/products/{product_id}/demand";
    Router::new()
        .route(base, get(get_product_demand))
        .route(&format!("{base}/metric"), put(set_product_demand_metric))
        .route(&format!("{base}/phrases"), post(add_product_demand_phrase))
        .route(
            &format!("{base}/phrases/rename"),
            post(rename_product_demand_phrase),
        )
        .route(
            &format!("{base}/phrases/remove"),
            post(remove_product_demand_phrase),
        )
        .route(
            &format!("{base}/assignment"),
            put(set_product_demand_assignment),
        )
        .route(
            &format!("{base}/relevance"),
            put(set_product_demand_relevance),
        )
}

/// Where a phrase comes from («↗» links).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProductDemandSource {
    /// Gate 0 «Фундамент ключевых слов · Продукт/Услуга» (confirmed).
    Gate0,
    /// «Семантика страницы» of «Карточка товара».
    ProductPage,
    /// «Семантика страницы» of «Страница услуги».
    ServicePage,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductDemandPhrase {
    /// Normalized phrase; identifies the row.
    pub key: String,
    pub phrase: String,
    /// Stored in the analysis (its text can be edited and it can be removed from the analysis).
    pub stored: bool,
    /// Metrics in [`Metric`] order; an empty stored value shows the page semantics' value.
    pub values: Vec<String>,
    pub sources: Vec<ProductDemandSource>,
    /// «Семантика страницы · Показы: 120 · …» for a stored phrase that has page metrics.
    pub page_metrics: Option<String>,
    /// `primary`, `additional:<jtbd id>`, `pending` («Вне JTBD») or `company`.
    pub bucket: String,
    pub relevance: Option<Relevance>,
    /// Queries without impressions.
    pub anomaly: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductDemandJtbd {
    pub id: Uuid,
    /// 1 = the main JTBD.
    pub number: u32,
    pub situation: String,
    pub desired_action: String,
    pub result: String,
    /// «Единая формулировка JTBD» (with «…» for missing parts).
    pub sentence: String,
    pub version: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductDemandTotal {
    pub metric: Metric,
    /// «—» when there is no total.
    pub label: String,
}

/// Totals and benchmarks of one JTBD tab.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductDemandSelection {
    /// `all`, `primary`, `additional:<id>`, `outside`.
    pub filter: String,
    pub totals: Vec<ProductDemandTotal>,
    pub benchmarks: Vec<Benchmark>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductDemand {
    pub product_id: Uuid,
    pub name: String,
    pub status: BlockStatus,
    /// «Товар: X · N из 3 блоков готово».
    pub progress: String,
    /// «N фраз · N в JTBD · N вне JTBD · N без оценки релевантности».
    pub summary: String,
    pub phrases: Vec<ProductDemandPhrase>,
    /// The product's Gate 0 JTBD; the first is JTBD №1.
    pub jtbd: Vec<ProductDemandJtbd>,
    /// Phrases per tab key (`all`, `primary`, `additional:<id>`, `outside`, `pending`, `company`).
    pub counts: BTreeMap<String, u32>,
    pub selections: Vec<ProductDemandSelection>,
}

/// One phrase while the list is built.
struct Entry {
    key: String,
    phrase: String,
    sources: Vec<ProductDemandSource>,
    page: Metrics,
    stored: Option<guru_db::product_demand::DemandRow>,
    confirmed: bool,
}

fn page_values(m: &Metrics) -> Values {
    [
        &m.vol,
        &m.query_count,
        &m.forecast_clicks,
        &m.click_price,
        &m.bid,
        &m.forecast_budget,
    ]
    .map(|v| v.clone().unwrap_or_default())
}

/// `g1pdEffectiveRowV2`: stored values, an empty one filled from the page semantics.
fn effective(e: &Entry) -> Values {
    let page = page_values(&e.page);
    match &e.stored {
        Some(row) => {
            let mut v = row.values();
            for (i, x) in v.iter_mut().enumerate() {
                if x.trim().is_empty() {
                    x.clone_from(&page[i]);
                }
            }
            v
        }
        None => page,
    }
}

/// «Семантика страницы · Показы: … · Трафик: …» (`GURU_PAGE_SEMANTIC_METRIC_FIELDS_V1`).
fn page_note(m: &Metrics) -> Option<String> {
    let parts: Vec<String> = [
        ("Показы", &m.vol),
        ("Запросы", &m.query_count),
        ("Переходы", &m.forecast_clicks),
        ("Цена клика", &m.click_price),
        ("Ставка", &m.bid),
        ("Бюджет", &m.forecast_budget),
        ("Трафик", &m.traffic_volume),
    ]
    .into_iter()
    .filter_map(|(label, v)| {
        v.as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(|v| format!("{label}: {v}"))
    })
    .collect();
    (!parts.is_empty()).then(|| format!("Семантика страницы · {}", parts.join(" · ")))
}

/// Everything the block reads for one product.
pub(crate) struct Loaded {
    name: String,
    category: String,
    jtbd: Vec<guru_db::jtbd::JtbdRow>,
    entries: Vec<Entry>,
    foundation_total: usize,
    relevance: HashMap<String, Relevance>,
    price: f64,
}

pub(crate) async fn load(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Uuid,
) -> ApiResult<Loaded> {
    let pool = &state.pool;
    let products = guru_db::catalog::list_products(pool, user.id, pid).await?;
    let p = products
        .iter()
        .find(|p| p.id == product)
        .ok_or(ApiError::NotFound)?;
    let category = match p.primary_category_id {
        Some(c) => guru_db::catalog::list_categories(pool, user.id, pid)
            .await?
            .into_iter()
            .find(|x| x.id == c)
            .map(|x| x.name)
            .unwrap_or_default(),
        None => String::new(),
    };
    let jtbd = guru_db::jtbd::list(pool, user.id, pid, product)
        .await?
        .ok_or(ApiError::NotFound)?;

    let mut entries: Vec<Entry> = Vec::new();
    let add = |entries: &mut Vec<Entry>,
               phrase: &str,
               source: Option<ProductDemandSource>|
     -> Option<usize> {
        let key = normalize(phrase);
        if key.is_empty() {
            return None;
        }
        let i = match entries.iter().position(|e| e.key == key) {
            Some(i) => i,
            None => {
                entries.push(Entry {
                    key,
                    phrase: phrase.trim().to_owned(),
                    sources: Vec::new(),
                    page: Metrics::default(),
                    stored: None,
                    confirmed: false,
                });
                entries.len() - 1
            }
        };
        if let Some(s) = source
            && !entries[i].sources.contains(&s)
        {
            entries[i].sources.push(s);
        }
        Some(i)
    };

    // Confirmed Gate 0 phrases the product owns (`guruGate1FinalConfirmedV259`).
    let owners: HashMap<String, Uuid> = guru_db::keywords::ownership(pool, user.id, pid)
        .await?
        .into_iter()
        .map(|o| (o.key, o.product_id))
        .collect();
    let foundation = guru_db::keywords::list(pool, user.id, pid, Some(product)).await?;
    for k in foundation.iter().filter(|k| k.status == "confirmed") {
        let key = normalize(&k.value);
        if owners.get(&key).is_some_and(|o| *o != product) {
            continue;
        }
        if let Some(i) = add(&mut entries, &k.value, Some(ProductDemandSource::Gate0)) {
            entries[i].confirmed = true;
        }
    }

    // «Семантика страницы» of the product's pages, «Страница услуги» first (card order).
    let semantics_rows = guru_db::site_semantics::list(pool, user.id, pid).await?;
    let metrics_of = |page: &str| -> MetricsByKey {
        semantics_rows
            .iter()
            .find(|r| r.page == page)
            .and_then(|r| serde_json::from_value(r.metrics.clone()).ok())
            .unwrap_or_default()
    };
    let mut price = 0.0;
    let service = guru_db::site_service_pages::list(pool, user.id, pid)
        .await?
        .into_iter()
        .find(|r| r.product_id == product);
    let card = guru_db::site_product_pages::list(pool, user.id, pid)
        .await?
        .into_iter()
        .find(|r| r.product_id == product);
    let continuum = p
        .continuum
        .as_deref()
        .and_then(guru_domain::catalog::Continuum::from_key);
    let mut pages: Vec<(ProductDemandSource, String, serde_json::Value)> = Vec::new();
    if let Some(s) = service.filter(|_| guru_domain::site_product_page::has_service_page(continuum))
    {
        pages.push((
            ProductDemandSource::ServicePage,
            format!("service:{product}"),
            s.fields,
        ));
    }
    if let Some(c) = card.filter(|_| guru_domain::site_product_page::has_product_card(continuum)) {
        price = c
            .fields
            .get("price")
            .and_then(|v| v.as_str())
            .map_or(0.0, domain::product_price);
        pages.push((
            ProductDemandSource::ProductPage,
            format!("product:{product}"),
            c.fields,
        ));
    }
    for (source, page, fields) in pages {
        let text = fields
            .get(semantics::FIELD)
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let metrics = metrics_of(&page);
        for value in semantics::parse(text) {
            if let Some(i) = add(&mut entries, &value, Some(source))
                && let Some(m) = metrics.get(&normalize(&value))
            {
                entries[i].page.merge(m.clone());
            }
        }
    }

    // Phrases stored in the analysis.
    for row in guru_db::product_demand::list(pool, user.id, pid, product).await? {
        if let Some(i) = add(&mut entries, &row.phrase, None) {
            entries[i].stored = Some(row);
        }
    }

    let relevance = guru_db::product_demand::relevance(pool, user.id, pid, product)
        .await?
        .into_iter()
        .filter_map(|r| Some((r.key, Relevance::parse(&r.rating)?)))
        .collect();
    Ok(Loaded {
        name: p.name.clone(),
        category,
        jtbd,
        entries,
        foundation_total: foundation.len(),
        relevance,
        price,
    })
}

fn jtbd_of(row: &guru_db::jtbd::JtbdRow) -> Jtbd {
    Jtbd {
        situation: row.situation.clone(),
        desired_action: row.desired_action.clone(),
        result: row.result.clone(),
    }
}

/// One JTBD of the product with its phrases (`g1BergenJtbdsV543`): «Сравнение проектов · Продукт/Услуга».
pub(crate) struct JtbdGroup {
    pub id: String,
    pub text: String,
    pub primary: bool,
    /// `(key, phrase, frequency)` by frequency (descending, none last), then text.
    pub phrases: Vec<(String, String, Option<f64>)>,
}

impl Loaded {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn relevance(&self) -> &HashMap<String, Relevance> {
        &self.relevance
    }

    /// The effective metrics of every phrase by key (`g1pdEffectiveRowV2`).
    pub(crate) fn values(&self) -> HashMap<String, Values> {
        self.entries
            .iter()
            .map(|e| (e.key.clone(), effective(e)))
            .collect()
    }

    /// The main JTBD (when written) and the written additional ones, each with the phrases of its group.
    pub(crate) fn groups(&self) -> Vec<JtbdGroup> {
        let buckets = self.buckets();
        let main = self.main_jtbd();
        let mut groups: Vec<(Bucket, JtbdGroup)> = Vec::new();
        if !main.trim().is_empty() {
            groups.push((
                Bucket::Primary,
                JtbdGroup {
                    id: "primary".to_owned(),
                    text: main,
                    primary: true,
                    phrases: Vec::new(),
                },
            ));
        }
        for j in self.jtbd.iter().skip(1) {
            let text = jtbd_of(j).sentence(false);
            if !text.trim().is_empty() {
                groups.push((
                    Bucket::Additional(j.id),
                    JtbdGroup {
                        id: j.id.to_string(),
                        text,
                        primary: false,
                        phrases: Vec::new(),
                    },
                ));
            }
        }
        for (e, b) in self.entries.iter().zip(&buckets) {
            if let Some((_, g)) = groups.iter_mut().find(|(gb, _)| gb == b) {
                let phrase = e
                    .stored
                    .as_ref()
                    .map_or_else(|| e.phrase.clone(), |r| r.phrase.clone());
                let frequency = demand::query_number(&effective(e)[Metric::QueryCount.index()]);
                g.phrases.push((e.key.clone(), phrase, frequency));
            }
        }
        groups
            .into_iter()
            .map(|(_, mut g)| {
                g.phrases.sort_by(|a, b| {
                    b.2.unwrap_or(-1.0)
                        .total_cmp(&a.2.unwrap_or(-1.0))
                        .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
                });
                g
            })
            .collect()
    }

    fn main_jtbd(&self) -> String {
        self.jtbd
            .first()
            .map(|j| jtbd_of(j).sentence(false))
            .unwrap_or_default()
    }

    fn additional_ids(&self) -> Vec<Uuid> {
        self.jtbd.iter().skip(1).map(|j| j.id).collect()
    }

    /// The bucket of every entry, in list order.
    fn buckets(&self) -> Vec<Bucket> {
        let main = self.main_jtbd();
        let cores = domain::primary_cores(&main, &self.name, &self.category);
        let additional = self.additional_ids();
        self.entries
            .iter()
            .map(|e| {
                let assignment = e.stored.as_ref().and_then(|r| {
                    Assignment::from_stored(r.target.as_deref()?, r.additional_jtbd_id)
                });
                domain::bucket(
                    e.stored.is_some() || e.confirmed,
                    assignment,
                    domain::matches_primary(&e.phrase, &cores),
                    &additional,
                )
            })
            .collect()
    }

    fn entry(&self, key: &str) -> ApiResult<&Entry> {
        self.entries
            .iter()
            .find(|e| e.key == key)
            .ok_or_else(|| ApiError::validation("key", "Этой фразы нет в списке."))
    }

    fn view(&self, product: Uuid) -> ProductDemand {
        let buckets = self.buckets();
        let values: Vec<Values> = self.entries.iter().map(effective).collect();
        let main = self.main_jtbd();
        let stored: Vec<Values> = self
            .entries
            .iter()
            .filter_map(|e| e.stored.as_ref().map(|r| r.values()))
            .collect();
        let (completed, status) = domain::completion(&domain::CompletionInput {
            foundation_total: self.foundation_total,
            confirmed: self.entries.iter().filter(|e| e.confirmed).count(),
            stored: stored.iter().collect(),
            main_jtbd: &main,
        });
        let counts = domain::counts(&buckets);
        let unrated = self
            .entries
            .iter()
            .filter(|e| !self.relevance.contains_key(&e.key))
            .count();
        let mut filters = vec![
            ("all".to_owned(), Filter::All),
            ("primary".to_owned(), Filter::Bucket(Bucket::Primary)),
        ];
        filters.extend(self.additional_ids().into_iter().map(|id| {
            (
                Bucket::Additional(id).key(),
                Filter::Bucket(Bucket::Additional(id)),
            )
        }));
        filters.push(("outside".to_owned(), Filter::Outside));
        let selections = filters
            .into_iter()
            .map(|(key, filter)| {
                let rows: Vec<Values> = values
                    .iter()
                    .zip(&buckets)
                    .filter(|(_, b)| filter.includes(**b))
                    .map(|(v, _)| v.clone())
                    .collect();
                let totals = demand::totals(&rows);
                ProductDemandSelection {
                    filter: key,
                    totals: Metric::ALL
                        .iter()
                        .map(|&m| ProductDemandTotal {
                            metric: m,
                            label: demand::total_label(m, totals[m.index()]),
                        })
                        .collect(),
                    benchmarks: domain::benchmarks(&rows, self.price),
                }
            })
            .collect();
        ProductDemand {
            product_id: product,
            name: self.name.clone(),
            status: status.into(),
            progress: format!("Товар: {} · {completed} из 3 блоков готово", self.name),
            summary: domain::summary(counts["all"], counts["outside"], unrated),
            phrases: self
                .entries
                .iter()
                .zip(values)
                .zip(&buckets)
                .map(|((e, v), b)| ProductDemandPhrase {
                    key: e.key.clone(),
                    phrase: e
                        .stored
                        .as_ref()
                        .map_or_else(|| e.phrase.clone(), |r| r.phrase.clone()),
                    stored: e.stored.is_some(),
                    anomaly: domain::anomaly(&v),
                    values: v.to_vec(),
                    sources: e.sources.clone(),
                    page_metrics: e.stored.as_ref().and_then(|_| page_note(&e.page)),
                    bucket: b.key(),
                    relevance: self.relevance.get(&e.key).copied(),
                })
                .collect(),
            jtbd: self
                .jtbd
                .iter()
                .zip(1..)
                .map(|(j, number)| ProductDemandJtbd {
                    id: j.id,
                    number,
                    situation: j.situation.clone().unwrap_or_default(),
                    desired_action: j.desired_action.clone().unwrap_or_default(),
                    result: j.result.clone().unwrap_or_default(),
                    sentence: jtbd_of(j).sentence(true),
                    version: j.version,
                })
                .collect(),
            counts: counts.into_iter().map(|(k, v)| (k, v as u32)).collect(),
            selections,
        }
    }
}

pub(crate) async fn build(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Uuid,
) -> ApiResult<ProductDemand> {
    Ok(load(state, user, pid, product).await?.view(product))
}

/// The phrase's stored row, created with its page metrics on the first edit (`g1pdEnsureDemandRowV2`).
async fn ensure(state: &AppState, pid: Uuid, product: Uuid, e: &Entry) -> ApiResult<bool> {
    if e.stored.is_some() {
        return Ok(false);
    }
    Ok(guru_db::product_demand::ensure(
        &state.pool,
        pid,
        product,
        &e.key,
        &e.phrase,
        &page_values(&e.page),
    )
    .await?)
}

async fn guard(state: &AppState, user: &CurrentUser, pid: Uuid, product: Uuid) -> ApiResult<()> {
    require_project(state, user, pid).await?;
    require_product(state, user, pid, product).await
}

#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/demand", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductDemand), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_demand(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    Ok(Json(build(&state, &user, id, product).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductDemandMetricInput {
    /// A phrase's `key`.
    pub key: String,
    pub metric: Metric,
    pub value: String,
}

/// One metric of a phrase; a phrase not yet in the analysis is stored first.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/demand/metric", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ProductDemandMetricInput,
    responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_demand_metric(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductDemandMetricInput>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    let value = demand::validate_value(&req.value).map_err(|_| {
        ApiError::validation(
            "value",
            format!("Не длиннее {} символов.", demand::MAX_VALUE),
        )
    })?;
    let loaded = load(&state, &user, id, product).await?;
    let e = loaded.entry(&req.key)?;
    ensure(&state, id, product, e).await?;
    let column = guru_db::product_demand::METRIC_COLUMNS[req.metric.index()];
    guru_db::product_demand::set_metric(&state.pool, id, product, &e.key, column, &value).await?;
    Ok(Json(build(&state, &user, id, product).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductDemandPhraseInput {
    pub value: String,
}

fn phrase(value: &str) -> ApiResult<(String, String)> {
    let value = keyword::validate_phrase(value).map_err(|e| text_error("value", e))?;
    let key = normalize(&value);
    if key.is_empty() {
        return Err(ApiError::validation("value", "Введите ключевое слово"));
    }
    Ok((value, key))
}

/// «+ Добавить запрос в анализ».
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/demand/phrases", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ProductDemandPhraseInput,
    responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_product_demand_phrase(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductDemandPhraseInput>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    let (value, key) = phrase(&req.value)?;
    let loaded = load(&state, &user, id, product).await?;
    match loaded.entries.iter().find(|e| e.key == key) {
        Some(e) if e.stored.is_some() => {
            return Err(ApiError::validation(
                "value",
                "Эта фраза уже есть в анализе",
            ));
        }
        Some(e) => {
            ensure(&state, id, product, e).await?;
        }
        None => {
            guru_db::product_demand::ensure(
                &state.pool,
                id,
                product,
                &key,
                &value,
                &Default::default(),
            )
            .await?;
        }
    }
    Ok(Json(build(&state, &user, id, product).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductDemandRenameInput {
    pub key: String,
    pub value: String,
}

/// Retype a phrase stored in the analysis.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/demand/phrases/rename", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ProductDemandRenameInput,
    responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn rename_product_demand_phrase(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductDemandRenameInput>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    let (value, key) = phrase(&req.value)?;
    if !guru_db::product_demand::rename(&state.pool, id, product, &req.key, &key, &value).await? {
        return Err(ApiError::validation(
            "value",
            "Эта фраза уже есть в анализе",
        ));
    }
    Ok(Json(build(&state, &user, id, product).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductDemandKeyInput {
    pub key: String,
}

/// «Удалить из анализа»: the stored row and its choices; the phrase's sources stay.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/demand/phrases/remove", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ProductDemandKeyInput,
    responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody)))]
pub async fn remove_product_demand_phrase(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductDemandKeyInput>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    if !guru_db::product_demand::remove(&state.pool, id, product, &req.key).await? {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id, product).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductDemandAssignmentInput {
    pub key: String,
    /// `primary`, `additional:<jtbd id>`, `pending` («Вне JTBD»), `company`; `null` restores the automatic choice
    /// («Отменить» of a move from it).
    pub bucket: Option<String>,
}

/// «JTBD» select: move a phrase. «Компания» adds it to the company keyword foundation (confirmed) and fills the
/// company metrics it lacks (`guruGate1TransferKeywordToCompanyV555`).
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/demand/assignment", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ProductDemandAssignmentInput,
    responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_demand_assignment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductDemandAssignmentInput>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    let bucket = match req.bucket.as_deref() {
        None => None,
        Some(b) => Some(
            Bucket::parse(b)
                .ok_or_else(|| ApiError::validation("bucket", "Неизвестная группа."))?,
        ),
    };
    let loaded = load(&state, &user, id, product).await?;
    if let Some(Bucket::Additional(jtbd)) = bucket
        && !loaded.additional_ids().contains(&jtbd)
    {
        return Err(ApiError::validation("bucket", "Этого JTBD нет."));
    }
    let e = loaded.entry(&req.key)?;
    let values = effective(e);
    ensure(&state, id, product, e).await?;
    if bucket == Some(Bucket::Company) {
        to_company(&state, &user, id, &e.key, &e.phrase, &values).await?;
    }
    let assignment = bucket.map(Bucket::assignment);
    let additional = match assignment {
        Some(Assignment::Additional(id)) => id,
        _ => None,
    };
    guru_db::product_demand::set_target(
        &state.pool,
        id,
        product,
        &e.key,
        assignment.map(Assignment::key),
        additional,
    )
    .await?;
    Ok(Json(build(&state, &user, id, product).await?))
}

/// The phrase as a confirmed company keyword (a company draft with the same text is confirmed); company metrics
/// keep their values and take the product's where empty.
async fn to_company(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    key: &str,
    phrase: &str,
    values: &Values,
) -> ApiResult<()> {
    let pool = &state.pool;
    let company = guru_db::keywords::list(pool, user.id, pid, None).await?;
    let same: Vec<_> = company
        .iter()
        .filter(|k| normalize(&k.value) == key)
        .collect();
    if !same.iter().any(|k| k.status == "confirmed") {
        match same.first() {
            Some(draft) => {
                guru_db::keywords::confirm(pool, user.id, pid, draft.id).await?;
            }
            None => {
                let new = NewKeyword {
                    value: phrase.to_owned(),
                    source: Source::Manual.key(),
                    status: "confirmed",
                    strategy_fingerprint: None,
                    strategy_source_field: None,
                    strategy_source_fields: None,
                };
                guru_db::keywords::create(pool, user.id, pid, None, new)
                    .await?
                    .ok_or(ApiError::NotFound)?;
            }
        }
    }
    let current = guru_db::demand::list(pool, user.id, pid)
        .await?
        .into_iter()
        .find(|r| r.key == key)
        .map(|r| r.values())
        .unwrap_or_default();
    for (i, value) in values.iter().enumerate() {
        if current[i].trim().is_empty() && !value.trim().is_empty() {
            guru_db::demand::set(pool, user.id, pid, key, i, value.trim()).await?;
        }
    }
    Ok(())
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductDemandRelevanceInput {
    pub key: String,
    /// `null` = «Не оценено».
    pub relevance: Option<Relevance>,
}

/// «Релевантность» of a phrase (shared with «Сравнение проектов · Продукт/Услуга»).
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/demand/relevance", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ProductDemandRelevanceInput,
    responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_demand_relevance(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductDemandRelevanceInput>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    let loaded = load(&state, &user, id, product).await?;
    let e = loaded.entry(&req.key)?;
    guru_db::product_demand::set_relevance(
        &state.pool,
        id,
        product,
        &e.key,
        req.relevance.map(Relevance::key),
    )
    .await?;
    Ok(Json(build(&state, &user, id, product).await?))
}

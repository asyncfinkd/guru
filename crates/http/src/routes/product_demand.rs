//! Gate 1 «Спрос, ценность, позиционирование · Продукт/Услуга» → «Семантика и спрос»: the product's phrases from
//! every source in one list, their metrics, JTBD groups and relevance.
//! Rules: docs/domain/01-gates-0-2.md «Спрос, ценность, позиционирование · Продукт/Услуга».

use std::collections::{BTreeMap, HashMap};

use std::collections::HashSet;

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::keywords::{KeywordRow, NewKeyword};
use guru_domain::comparison::Relevance;
use guru_domain::demand::{self as demand, Metric, SkipReason, Values};
use guru_domain::keyword::{self, Source, normalize};
use guru_domain::product::Jtbd;
use guru_domain::product_demand::{
    self as domain, Assignment, Benchmark, Bucket, Filter, Membership,
};
use guru_domain::product_demand_import::{self as card_domain, CardPhrase, CardSnapshot};
use guru_domain::site_audit_semantics::{self as semantics, Metrics, MetricsByKey};
use guru_domain::site_product_page::CardKind;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::demand::DemandUnmatched;
use crate::routes::keywords::{Keyword, keyword_of};
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::{BlockStatus, require_project, text_error};

pub fn router() -> Router<AppState> {
    let base = "/projects/{id}/products/{product_id}/demand";
    Router::new()
        .merge(crate::routes::product_demand_import::router())
        .route(base, get(get_product_demand))
        .route(&format!("{base}/metric"), put(set_product_demand_metric))
        .route(&format!("{base}/wordstat"), put(set_product_wordstat))
        .route(&format!("{base}/phrases"), post(add_product_demand_phrase))
        .route(
            &format!("{base}/phrases/rename"),
            post(rename_product_demand_phrase),
        )
        .route(
            &format!("{base}/phrases/to-candidates"),
            post(move_product_demand_phrase_to_candidates),
        )
        .route(
            &format!("{base}/assignment"),
            put(set_product_demand_assignment),
        )
        .route(
            &format!("{base}/relevance"),
            put(set_product_demand_relevance),
        )
        .route(
            &format!("{base}/phrases/to-page"),
            post(add_product_demand_phrase_to_page),
        )
        .route(
            &format!("{base}/phrases/from-page"),
            post(remove_product_demand_phrase_from_page),
        )
        .route(
            &format!("{base}/not-relevant"),
            put(set_product_demand_not_relevant),
        )
}

/// Why «→ На страницу» is not available.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProductDemandPageBlocked {
    /// The continuum is unset: both pages are shown, so the page is not decided.
    NoType,
    /// The product's page has no content yet («+ Добавить содержимое»).
    NoPage,
}

impl ProductDemandPageBlocked {
    fn message(self) -> &'static str {
        match self {
            ProductDemandPageBlocked::NoType => "Сначала выберите тип продукта.",
            ProductDemandPageBlocked::NoPage => "Сначала добавьте содержимое страницы продукта.",
        }
    }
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
    /// Gate 1 «Кандидаты из карточки» (confirmed).
    Card,
}

/// «Кандидаты из карточки · Gate 1» (legacy «Фундамент ключевых слов (середина)»), for every product: the table of
/// «Спрос, ценность, позиционирование» (phrase, metrics, rating, «Источник») for phrases not in the analysis.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductCardCandidates {
    /// The list, without phrases put into an additional JTBD. Edit, confirm and delete use
    /// `/projects/{id}/keywords/{keyword_id}`.
    pub keywords: Vec<Keyword>,
    /// «N предложено».
    pub total: usize,
    /// «M подтверждено».
    pub confirmed: usize,
    /// Some card text is filled («Сгенерировать кандидатов» is enabled).
    pub can_generate: bool,
    /// «Последний запуск: добавлено N».
    pub last_generation_added: Option<i32>,
    /// The data of each phrase of `keywords`, in the same order.
    pub rows: Vec<ProductCardCandidateData>,
    /// «Итого по выборке» of the list.
    pub totals: Vec<ProductDemandTotal>,
}

/// One «Кандидаты из карточки» phrase's data: what «×» carried over from the analysis, or typed here. Metrics use
/// `PUT …/demand/metric`, the rating `PUT …/demand/relevance`, as in the analysis.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductCardCandidateData {
    pub keyword_id: Uuid,
    /// Normalized phrase (the `key` of the metric and rating writes).
    pub key: String,
    /// Metrics in [`Metric`] order; empty when none is stored.
    pub values: Vec<String>,
    pub relevance: Option<Relevance>,
    pub not_relevant: bool,
    /// Queries without impressions.
    pub anomaly: bool,
    /// «Источник»: `analysis` (moved here by «×» with its data), else the phrase's source (`generated`,
    /// `imported`, `manual`).
    pub origin: String,
}

/// The last «Импорт CSV/XLS/XLSX с метриками».
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductDemandImport {
    pub file_name: String,
    /// «обновлено N».
    pub matched: i32,
    /// «новых черновиков N».
    pub created: i32,
    /// «служебных строк N» / «Не сопоставлено: N»: every file row that was not a data row.
    pub unmatched: Vec<DemandUnmatched>,
    pub imported_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductDemandPhrase {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency: Option<guru_domain::wordstat_semantics::FrequencyClassification>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intent: Option<guru_domain::intent::Intent>,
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
    /// In the «Семантика страницы» of the product's page.
    pub on_page: bool,
    /// «Принадлежность»: JTBD, «Семантика страницы», «Оба» or neither.
    pub membership: Membership,
    /// «Не релевантна» (marked here or on the page; nothing is removed).
    pub not_relevant: bool,
    /// «Новая из импорта»: stored by a metrics import while not in the list, its place not chosen yet.
    pub new_from_import: bool,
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
    pub card: Option<ProductCardCandidates>,
    pub last_import: Option<ProductDemandImport>,
    /// The page «→ На страницу» writes to (`product_page` / `service_page`); `null` with `page_blocked`.
    pub page_target: Option<ProductDemandSource>,
    pub page_blocked: Option<ProductDemandPageBlocked>,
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
    /// Every Gate 0 phrase of the product (any status), for the metrics import.
    pub(crate) gate0_values: Vec<String>,
    /// «Кандидаты из карточки» rows (any page state).
    pub(crate) card_rows: Vec<KeywordRow>,
    /// Every row stored in the analysis by key, parked ones included (the data of «Кандидаты из карточки»).
    demand_rows: HashMap<String, guru_db::product_demand::DemandRow>,
    /// The «Карточка товара» texts, when the product has that page.
    pub(crate) card_page: Option<CardSnapshot>,
    card_last_generation: Option<i32>,
    owners: HashMap<String, Uuid>,
    last_import: Option<guru_db::product_demand::ImportRow>,
    /// Keys marked «Не релевантна».
    pub(super) not_relevant: HashSet<String>,
    page_target: Result<ProductDemandSource, ProductDemandPageBlocked>,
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
    let card_rows = guru_db::keywords::list_card(pool, user.id, pid, product).await?;
    for k in foundation.iter().filter(|k| k.status == "confirmed") {
        let key = normalize(&k.value);
        if owners.get(&key).is_some_and(|o| *o != product) {
            continue;
        }
        if let Some(i) = add(&mut entries, &k.value, Some(ProductDemandSource::Gate0)) {
            entries[i].confirmed = true;
        }
    }
    // Then its confirmed «Кандидаты из карточки».
    for k in card_rows.iter().filter(|k| k.status == "confirmed") {
        if owners
            .get(&normalize(&k.value))
            .is_some_and(|o| *o != product)
        {
            continue;
        }
        if let Some(i) = add(&mut entries, &k.value, Some(ProductDemandSource::Card)) {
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
    let page_target = match guru_domain::site_product_page::semantics_page(continuum) {
        None => Err(ProductDemandPageBlocked::NoType),
        Some(CardKind::ProductCard) if card.is_some() => Ok(ProductDemandSource::ProductPage),
        Some(CardKind::ServicePage) if service.is_some() => Ok(ProductDemandSource::ServicePage),
        Some(_) => Err(ProductDemandPageBlocked::NoPage),
    };
    let mut card_page = None;
    if let Some(c) = card
        .as_ref()
        .filter(|_| guru_domain::site_product_page::has_product_card(continuum))
    {
        let approved = guru_db::product_description::get(pool, user.id, pid, product)
            .await?
            .and_then(|d| d.approved);
        let stored: BTreeMap<String, String> = c
            .fields
            .as_object()
            .map(|o| {
                o.iter()
                    .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
                    .collect()
            })
            .unwrap_or_default();
        let fields =
            guru_domain::site_product_page::resolve_fields(&stored, &p.name, approved.as_deref());
        let conditions: Vec<guru_domain::site_product_page::Condition> =
            serde_json::from_value(c.conditions.clone()).unwrap_or_default();
        let conditions: Vec<(String, String)> = conditions
            .into_iter()
            .map(|x| (x.title, x.description))
            .collect();
        let exact = semantics::parse(fields.get(semantics::FIELD).map_or("", String::as_str));
        card_page = Some(CardSnapshot::new(&fields, &conditions, exact));
    }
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

    // Phrases stored in the analysis; a parked one («×» → «Кандидаты из карточки») only with a source again.
    let mut demand_rows = HashMap::new();
    for row in guru_db::product_demand::list(pool, user.id, pid, product).await? {
        demand_rows.insert(row.key.clone(), row.clone());
        if row.parked && !entries.iter().any(|e| e.key == row.key) {
            continue;
        }
        if let Some(i) = add(&mut entries, &row.phrase, None) {
            entries[i].stored = Some(row);
        }
    }

    let relevance = guru_db::product_demand::relevance(pool, user.id, pid, product)
        .await?
        .into_iter()
        .filter_map(|r| Some((r.key, Relevance::parse(&r.rating)?)))
        .collect();
    // Filled card phrases the product owns count as a touched foundation, like its Gate 0 phrases.
    let card_owned = card_rows
        .iter()
        .filter(|k| {
            !k.value.trim().is_empty()
                && owners
                    .get(&normalize(&k.value))
                    .is_none_or(|o| *o == product)
        })
        .count();
    Ok(Loaded {
        name: p.name.clone(),
        category,
        jtbd,
        entries,
        foundation_total: foundation.len() + card_owned,
        relevance,
        price,
        gate0_values: foundation.iter().map(|k| k.value.clone()).collect(),
        card_rows,
        demand_rows,
        card_page,
        card_last_generation: guru_db::keywords::card_last_generation_added(
            pool, user.id, pid, product,
        )
        .await?,
        owners,
        last_import: guru_db::product_demand::last_import(pool, user.id, pid, product).await?,
        not_relevant: guru_db::product_demand::not_relevant(pool, user.id, pid)
            .await?
            .into_iter()
            .filter(|n| n.product_id == product)
            .map(|n| n.key)
            .collect(),
        page_target,
    })
}

fn on_page(e: &Entry) -> bool {
    e.sources.iter().any(|s| {
        matches!(
            s,
            ProductDemandSource::ProductPage | ProductDemandSource::ServicePage
        )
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

/// A row of «Семантика и спрос» as «Семантика страницы» reads it (docs «выбор из «Семантики и спроса»»).
pub(crate) struct SourcePhrase<'a> {
    pub key: &'a str,
    pub phrase: &'a str,
    pub sources: &'a [ProductDemandSource],
    /// Stored in the analysis.
    pub stored: bool,
    pub relevance: Option<Relevance>,
    /// «Не релевантна».
    pub not_relevant: bool,
}

impl Loaded {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// Every row of the list, in list order.
    pub(crate) fn source_phrases(&self) -> impl Iterator<Item = SourcePhrase<'_>> {
        self.entries.iter().map(|e| SourcePhrase {
            key: &e.key,
            phrase: &e.phrase,
            sources: &e.sources,
            stored: e.stored.is_some(),
            relevance: self.relevance.get(&e.key).copied(),
            not_relevant: self.not_relevant.contains(&e.key),
        })
    }

    /// Every phrase of the list, for an import to recognise (the list's own text first).
    pub(crate) fn known_phrases(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|e| {
                e.stored
                    .as_ref()
                    .map_or_else(|| e.phrase.clone(), |r| r.phrase.clone())
            })
            .chain(self.gate0_values.iter().cloned())
            .chain(self.card_rows.iter().map(|k| k.value.clone()))
            .collect()
    }

    pub(crate) fn relevance(&self) -> &HashMap<String, Relevance> {
        &self.relevance
    }

    pub(crate) fn relevance_by_key(&self) -> HashMap<String, Relevance> {
        self.relevance.clone()
    }

    pub(crate) fn frequencies(
        &self,
    ) -> std::collections::BTreeMap<String, guru_domain::wordstat_semantics::FrequencyClassification>
    {
        super::demand::frequency_by_key(self.entries.iter().filter_map(|entry| {
            entry
                .stored
                .as_ref()
                .map(|row| (entry.key.as_str(), &row.wordstat))
        }))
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

    /// The existing product-demand tab totals, matched to actual JTBD IDs.
    pub(crate) fn jtbd_counts(&self) -> HashMap<Uuid, usize> {
        let counts = domain::counts(&self.buckets());
        self.jtbd
            .iter()
            .enumerate()
            .map(|(index, jtbd)| {
                let bucket = if index == 0 {
                    Bucket::Primary
                } else {
                    Bucket::Additional(jtbd.id)
                };
                (
                    jtbd.id,
                    counts.get(&bucket.key()).copied().unwrap_or_default(),
                )
            })
            .collect()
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

    /// A key of the list or of «Кандидаты из карточки» (metrics and rating are set in both).
    fn key_of(&self, key: &str) -> ApiResult<String> {
        if self.entries.iter().any(|e| e.key == key) {
            return Ok(key.to_owned());
        }
        self.candidate(key)
            .map(|_| key.to_owned())
            .ok_or_else(|| ApiError::validation("key", "Этой фразы нет в списке."))
    }

    /// The «Кандидаты из карточки» row of a key.
    fn candidate(&self, key: &str) -> Option<&KeywordRow> {
        self.card_rows
            .iter()
            .find(|r| !key.is_empty() && normalize(&r.value) == key)
    }

    fn view(&self, product: Uuid) -> ProductDemand {
        let buckets = self.buckets();
        let frequencies = self.frequencies();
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
                    frequency: frequencies.get(&e.key).cloned(),
                    intent: guru_domain::implementation_message_logic::query_intent(&e.phrase),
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
                    on_page: on_page(e),
                    membership: domain::membership(*b, on_page(e)),
                    not_relevant: self.not_relevant.contains(&e.key),
                    new_from_import: e.stored.as_ref().is_some_and(|r| r.imported_new),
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
            card: self.card_view(product),
            last_import: self.last_import.as_ref().map(|i| ProductDemandImport {
                file_name: i.file_name.clone(),
                matched: i.matched,
                created: i.created,
                unmatched: i
                    .unmatched
                    .0
                    .iter()
                    .map(|u| DemandUnmatched {
                        phrase: u.phrase.clone(),
                        row: u.row,
                        reason: serde_json::from_value(serde_json::Value::String(u.reason.clone()))
                            .unwrap_or(SkipReason::InvalidMetrics),
                    })
                    .collect(),
                imported_at: i.imported_at,
            }),
            page_target: self.page_target.ok(),
            page_blocked: self.page_target.err(),
        }
    }

    /// Additional JTBD ids of the product, in order.
    pub(crate) fn additional(&self) -> Vec<Uuid> {
        self.additional_ids()
    }

    /// «Кандидаты из карточки»: phrases put into an additional JTBD are left out.
    fn card_view(&self, product: Uuid) -> Option<ProductCardCandidates> {
        let fingerprint = self
            .card_page
            .as_ref()
            .map(CardSnapshot::fingerprint)
            .unwrap_or_default();
        let in_additional: HashSet<String> = self
            .entries
            .iter()
            .filter(|e| {
                e.stored
                    .as_ref()
                    .is_some_and(|r| r.target.as_deref() == Some("additional"))
            })
            .map(|e| e.key.clone())
            .collect();
        let rows: Vec<&KeywordRow> = self
            .card_rows
            .iter()
            .filter(|r| card_domain::card_visible(&r.value, &in_additional))
            .collect();
        let owner = |v: &str| self.owners.get(&normalize(v)).copied();
        let phrases: Vec<CardPhrase<'_>> = rows
            .iter()
            .map(|r| CardPhrase {
                value: &r.value,
                confirmed: r.status == "confirmed",
                owned_elsewhere: owner(&r.value).is_some_and(|o| o != product),
            })
            .collect();
        let (total, confirmed) = card_domain::card_counts(&phrases);
        let data: Vec<ProductCardCandidateData> = rows
            .iter()
            .map(|r| {
                let key = normalize(&r.value);
                let stored = self.demand_rows.get(&key);
                let values = stored
                    .map(guru_db::product_demand::DemandRow::values)
                    .unwrap_or_default();
                ProductCardCandidateData {
                    keyword_id: r.id,
                    anomaly: domain::anomaly(&values),
                    values: values.to_vec(),
                    relevance: self.relevance.get(&key).copied(),
                    not_relevant: self.not_relevant.contains(&key),
                    origin: if stored.is_some_and(|d| d.parked) {
                        "analysis".to_owned()
                    } else {
                        r.source.clone()
                    },
                    key,
                }
            })
            .collect();
        let values: Vec<Values> = data
            .iter()
            .map(|d| std::array::from_fn(|i| d.values[i].clone()))
            .collect();
        let sums = demand::totals(&values);
        Some(ProductCardCandidates {
            keywords: rows
                .into_iter()
                .map(|r| Keyword {
                    owner_product_id: owner(&r.value),
                    ..keyword_of(r.clone(), &fingerprint)
                })
                .collect(),
            total,
            confirmed,
            can_generate: self.card_page.as_ref().is_some_and(CardSnapshot::has_text),
            last_generation_added: self.card_last_generation,
            rows: data,
            totals: Metric::ALL
                .iter()
                .map(|&m| ProductDemandTotal {
                    metric: m,
                    label: demand::total_label(m, sums[m.index()]),
                })
                .collect(),
        })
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

#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/demand/wordstat", tag = "analytics", params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = super::demand::WordstatInput, responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_wordstat(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<super::demand::WordstatInput>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    let loaded = load(&state, &user, id, product).await?;
    let key = loaded.key_of(&input.key)?;
    let entry = loaded.entry(&key)?;
    let observation = super::demand::validated_observation(input, &key)?;
    ensure(&state, id, product, entry).await?;
    if !guru_db::product_demand::set_wordstat(&state.pool, id, product, &key, observation).await? {
        return Err(ApiError::NotFound);
    }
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
    let key = loaded.key_of(&req.key)?;
    match loaded.entry(&key) {
        Ok(e) => {
            ensure(&state, id, product, e).await?;
        }
        // A «Кандидаты из карточки» phrase: its data is kept parked until it is confirmed.
        Err(_) => {
            let value = loaded.candidate(&key).map_or("", |r| r.value.as_str());
            guru_db::product_demand::ensure_parked(&state.pool, id, product, &key, value.trim())
                .await?;
        }
    }
    let column = guru_db::product_demand::METRIC_COLUMNS[req.metric.index()];
    guru_db::product_demand::set_metric(&state.pool, id, product, &key, column, &value).await?;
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
    if loaded
        .demand_rows
        .get(&key)
        .is_some_and(|r| r.parked && !loaded.entries.iter().any(|e| e.key == key))
    {
        guru_db::product_demand::unpark(&state.pool, id, product, &key).await?;
        return Ok(Json(build(&state, &user, id, product).await?));
    }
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

/// «×»: the phrase leaves the analysis for «Кандидаты из карточки» with its data — stored (with its page metrics)
/// and parked, taken off the product's page, its Gate 0 phrase or confirmed card phrase turned into a card draft
/// (else a new draft). «Подтвердить» there brings it back with its metrics, JTBD and rating.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/demand/phrases/to-candidates", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ProductDemandKeyInput,
    responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn move_product_demand_phrase_to_candidates(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductDemandKeyInput>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    let loaded = load(&state, &user, id, product).await?;
    let e = loaded.entry(&req.key)?;
    keep_in_analysis(&state, id, product, e).await?;
    guru_db::product_demand::park(&state.pool, id, product, &e.key).await?;
    remove_from_pages(&state, &user, id, product, e).await?;
    let gate0: Vec<Uuid> = if e.sources.contains(&ProductDemandSource::Gate0) {
        guru_db::keywords::list(&state.pool, user.id, id, Some(product))
            .await?
            .into_iter()
            .filter(|k| normalize(&k.value) == e.key)
            .map(|k| k.id)
            .collect()
    } else {
        Vec::new()
    };
    let phrase = e
        .stored
        .as_ref()
        .map_or(e.phrase.as_str(), |r| r.phrase.as_str());
    guru_db::keywords::to_card_draft(
        &state.pool,
        user.id,
        id,
        product,
        &gate0,
        loaded.candidate(&e.key).map(|r| r.id),
        phrase,
    )
    .await?
    .ok_or(ApiError::NotFound)?;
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
    guru_db::product_demand::clear_new(&state.pool, id, product, &e.key).await?;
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
    /// «Не релевантна» (the last choice of the «Релевантность» select): sets the mark and keeps the rating; any
    /// other choice clears it.
    #[serde(default)]
    pub not_relevant: bool,
}

/// «Релевантность» of a phrase (shared with «Сравнение проектов · Продукт/Услуга»), or «Не релевантна».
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
    let key = loaded.key_of(&req.key)?;
    if req.not_relevant {
        guru_db::product_demand::clear_new(&state.pool, id, product, &key).await?;
    } else {
        guru_db::product_demand::set_relevance(
            &state.pool,
            id,
            product,
            &key,
            req.relevance.map(Relevance::key),
        )
        .await?;
    }
    guru_db::product_demand::set_not_relevant(&state.pool, id, product, &key, req.not_relevant)
        .await?;
    Ok(Json(build(&state, &user, id, product).await?))
}

/// «→ На страницу»: the phrase appended to the «Семантика страницы» of the product's one page (once; its text stays
/// editable there). 422 `key` when the product's type is unset or its page has no content yet.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/demand/phrases/to-page", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ProductDemandKeyInput,
    responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_product_demand_phrase_to_page(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductDemandKeyInput>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    let loaded = load(&state, &user, id, product).await?;
    let e = loaded.entry(&req.key)?;
    let page = match loaded.page_target {
        Ok(ProductDemandSource::ServicePage) => format!("service:{product}"),
        Ok(_) => format!("product:{product}"),
        Err(blocked) => return Err(ApiError::validation("key", blocked.message())),
    };
    let phrase = e
        .stored
        .as_ref()
        .map_or_else(|| e.phrase.clone(), |r| r.phrase.clone());
    crate::routes::site_audit::semantics::append_query(&state, &user, id, &page, &phrase).await?;
    guru_db::product_demand::clear_new(&state.pool, id, product, &e.key).await?;
    Ok(Json(build(&state, &user, id, product).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductDemandNotRelevantInput {
    /// A phrase's `key` (a query of the product's page is one).
    pub key: String,
    pub not_relevant: bool,
}

/// «Не релевантна» of a phrase, from «Семантика и спрос» or the page's «Семантика страницы»: a mark only — the
/// phrase stays in the list and on the page.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/demand/not-relevant", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ProductDemandNotRelevantInput,
    responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_demand_not_relevant(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductDemandNotRelevantInput>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    let key = normalize(&req.key);
    if req.not_relevant {
        let loaded = load(&state, &user, id, product).await?;
        loaded.key_of(&key)?;
        guru_db::product_demand::clear_new(&state.pool, id, product, &key).await?;
    } else if key.is_empty() {
        return Err(ApiError::validation("key", "Этой фразы нет в списке."));
    }
    guru_db::product_demand::set_not_relevant(&state.pool, id, product, &key, req.not_relevant)
        .await?;
    Ok(Json(build(&state, &user, id, product).await?))
}

/// «Семантика страницы» unticked in «Источник»: the query leaves the product's page; the phrase stays in the
/// analysis with its metrics (page metrics fill the stored ones that are empty).
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/demand/phrases/from-page", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ProductDemandKeyInput,
    responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn remove_product_demand_phrase_from_page(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductDemandKeyInput>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    let loaded = load(&state, &user, id, product).await?;
    let e = loaded.entry(&req.key)?;
    if !on_page(e) {
        return Ok(Json(loaded.view(product)));
    }
    keep_in_analysis(&state, id, product, e).await?;
    remove_from_pages(&state, &user, id, product, e).await?;
    Ok(Json(build(&state, &user, id, product).await?))
}

/// The phrase stored in the analysis with its page metrics (they fill the stored values that are empty).
async fn keep_in_analysis(state: &AppState, id: Uuid, product: Uuid, e: &Entry) -> ApiResult<()> {
    if !ensure(state, id, product, e).await?
        && let Some(row) = &e.stored
    {
        let page = page_values(&e.page);
        for (i, value) in row.values().iter().enumerate() {
            if value.trim().is_empty() && !page[i].trim().is_empty() {
                let column = guru_db::product_demand::METRIC_COLUMNS[i];
                guru_db::product_demand::set_metric(
                    &state.pool,
                    id,
                    product,
                    &e.key,
                    column,
                    &page[i],
                )
                .await?;
            }
        }
    }
    Ok(())
}

/// The phrase's query taken off the product's page(s).
async fn remove_from_pages(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    product: Uuid,
    e: &Entry,
) -> ApiResult<()> {
    for (source, page) in [
        (
            ProductDemandSource::ProductPage,
            format!("product:{product}"),
        ),
        (
            ProductDemandSource::ServicePage,
            format!("service:{product}"),
        ),
    ] {
        if e.sources.contains(&source) {
            crate::routes::site_audit::semantics::remove_query(state, user, id, &page, &e.key)
                .await?;
        }
    }
    Ok(())
}

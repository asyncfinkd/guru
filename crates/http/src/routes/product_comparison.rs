//! Gate 1 «Сравнение проектов · Продукт/Услуга»: the search guide over the product's JTBD phrases, competitors
//! found by them, «Похожесть предложения», type and the two-stage criteria. Rules: docs/domain/01-gates-0-2.md
//! «Сравнение проектов · Продукт/Услуга». «Релевантность» is shared with «Семантика и спрос»
//! (`PUT …/demand/relevance`).

use std::collections::{BTreeMap, HashMap, HashSet};

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use guru_db::product_comparison::{Change, CompetitorRow, NewCompetitor};
use guru_domain::comparison::{Relevance, normalize_domain};
use guru_domain::product_comparison::{self as domain, Answer, CRITERIA, Kind, Source, Summary};
use guru_domain::site_product_page as page;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::product_demand::{JtbdGroup, load};
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    let base = "/projects/{id}/products/{product_id}/comparison";
    Router::new()
        .route(base, get(get_product_comparison))
        .route(&format!("{base}/competitors"), post(add_product_competitor))
        .route(
            &format!("{base}/competitors/{{competitor_id}}"),
            patch(update_product_competitor).delete(delete_product_competitor),
        )
        .route(
            &format!("{base}/competitors/{{competitor_id}}/found"),
            put(set_product_competitor_found),
        )
        .route(&format!("{base}/finish"), post(finish_product_phrase))
        .route(
            &format!("{base}/selected"),
            put(set_product_phrase_selected),
        )
        .route(&format!("{base}/own"), put(set_product_own_answer))
}

/// Limit of one free text.
const TEXT_MAX: usize = 4000;

#[derive(Debug, Clone, Copy, Default, Serialize, ToSchema)]
pub struct ProductComparisonCounts {
    pub total: u32,
    pub direct: u32,
    pub substitute: u32,
    pub potential: u32,
    pub unrelated: u32,
    pub unclassified: u32,
}

impl ProductComparisonCounts {
    fn add(&mut self, kind: Kind) {
        self.total += 1;
        *match kind {
            Kind::Direct => &mut self.direct,
            Kind::Substitute => &mut self.substitute,
            Kind::Potential => &mut self.potential,
            Kind::Unrelated => &mut self.unrelated,
            Kind::Unclassified => &mut self.unclassified,
        } += 1;
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductComparisonJtbd {
    /// `primary` or the additional JTBD id.
    pub id: String,
    pub text: String,
    pub primary: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductComparisonPhrase {
    pub key: String,
    pub phrase: String,
    /// «Примерное количество запросов» as a number.
    pub frequency: Option<f64>,
    /// The JTBD the phrase belongs to.
    pub jtbd: String,
    pub relevance: Option<Relevance>,
    pub finished: bool,
    pub selected: bool,
    pub counts: ProductComparisonCounts,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductCompetitor {
    pub id: Uuid,
    /// Name → site domain → typed domain → «Конкурент N».
    pub title: String,
    pub name: String,
    pub domain: String,
    pub site_domain: String,
    pub found: Vec<String>,
    pub kind: Kind,
    /// The type chosen by hand («Прямой» / «Заменитель»).
    pub chosen_kind: Option<Kind>,
    pub kind_note: String,
    /// «Похожесть предложения»: `null` = «Не указано».
    pub similar: Option<bool>,
    pub fields: BTreeMap<String, String>,
    pub ctas: Vec<String>,
    /// The answer of every criterion in [`ProductComparison::criteria`] order.
    pub answers: Vec<Answer>,
    pub notes: BTreeMap<String, String>,
    pub summary: Summary,
}

/// «Мы»: our product from «Карточка товара» and Gate 0.
#[derive(Debug, Default, Serialize, ToSchema)]
pub struct ProductComparisonOwn {
    pub name: String,
    /// The product page address from «Платформа».
    pub url: String,
    /// «Ссылка на сайт целиком».
    pub website: String,
    pub title: String,
    pub description: String,
    pub details: String,
    pub reviews: u32,
    pub price: String,
    pub image: Option<String>,
    pub about: String,
    pub ctas: Vec<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductCriterionField {
    pub label: String,
    pub key: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductCriterion {
    pub id: String,
    pub title: String,
    /// 1 = «Этап 1. Кто конкурент», 2 = «Этап 2. Насколько он силён».
    pub group: u8,
    pub source: Source,
    /// «Наш источник»; empty → «Источник не заполнен».
    pub source_text: String,
    /// «У нас» (stage 2).
    pub own: Option<Answer>,
    /// «Прежние поля».
    pub fields: Vec<ProductCriterionField>,
}

/// A domain already in some comparison: «Уже есть в сравнении …».
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductComparisonKnown {
    pub site_domain: String,
    /// `current` (this product), `product` or `company`.
    pub scope: String,
    /// «этого продукта» / «продукта «X»» / «компании».
    pub label: String,
    pub name: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductComparison {
    pub product_id: Uuid,
    pub name: String,
    pub status: BlockStatus,
    pub filled: u32,
    pub total: u32,
    pub jtbd: Vec<ProductComparisonJtbd>,
    /// The JTBD phrases, JTBD by JTBD.
    pub phrases: Vec<ProductComparisonPhrase>,
    pub competitors: Vec<ProductCompetitor>,
    pub own: ProductComparisonOwn,
    pub criteria: Vec<ProductCriterion>,
    pub criteria_status: BlockStatus,
    pub criteria_answered: u32,
    pub criteria_total: u32,
    pub known: Vec<ProductComparisonKnown>,
}

fn string_map(value: &serde_json::Value) -> BTreeMap<String, String> {
    serde_json::from_value(value.clone()).unwrap_or_default()
}

fn first(values: &[&str]) -> String {
    values
        .iter()
        .map(|v| v.trim())
        .find(|v| !v.is_empty())
        .unwrap_or_default()
        .to_owned()
}

/// Everything read for one product.
struct Data {
    name: String,
    groups: Vec<JtbdGroup>,
    relevance: HashMap<String, Relevance>,
    phrases: HashMap<String, guru_db::product_comparison::PhraseRow>,
    competitors: Vec<CompetitorRow>,
    own_answers: BTreeMap<String, String>,
    own: ProductComparisonOwn,
    sources: HashMap<Source, String>,
    known: Vec<ProductComparisonKnown>,
}

async fn read(state: &AppState, user: &CurrentUser, pid: Uuid, product: Uuid) -> ApiResult<Data> {
    let pool = &state.pool;
    let loaded = load(state, user, pid, product).await?;
    let groups = loaded.groups();
    let all = guru_db::product_comparison::competitors(pool, user.id, pid).await?;
    let products = guru_db::catalog::list_products(pool, user.id, pid).await?;
    let mut known: Vec<ProductComparisonKnown> = Vec::new();
    let mut remember = |site_domain: &str, scope: &str, label: String, name: &str| {
        if !site_domain.is_empty() && !known.iter().any(|k| k.site_domain == site_domain) {
            known.push(ProductComparisonKnown {
                site_domain: site_domain.to_owned(),
                scope: scope.to_owned(),
                label,
                name: name.to_owned(),
            });
        }
    };
    for c in all.iter().filter(|c| c.product_id == product) {
        remember(
            &c.site_domain,
            "current",
            "этого продукта".to_owned(),
            &c.name,
        );
    }
    for c in all.iter().filter(|c| c.product_id != product) {
        let other = products
            .iter()
            .find(|p| p.id == c.product_id)
            .map_or("другого продукта", |p| p.name.as_str());
        remember(
            &c.site_domain,
            "product",
            format!("продукта «{other}»"),
            &c.name,
        );
    }
    for c in guru_db::comparison::competitors(pool, user.id, pid).await? {
        remember(&c.site_domain, "company", "компании".to_owned(), &c.name);
    }

    // «Мы» and «Наш источник» (`g1BergenOwnProductPreviewV602`, `g1pcCriteriaSourcesV603`).
    let p = products
        .iter()
        .find(|p| p.id == product)
        .ok_or(ApiError::NotFound)?;
    let card = guru_db::site_product_pages::list(pool, user.id, pid)
        .await?
        .into_iter()
        .find(|r| r.product_id == product);
    let stored = card
        .as_ref()
        .map(|c| string_map(&c.fields))
        .unwrap_or_default();
    let fields = page::resolve_fields(&stored, &p.name, p.description.as_deref());
    let f = |key: &str| fields.get(key).map(|v| v.trim()).unwrap_or_default();
    let conditions: Vec<page::Condition> = card
        .as_ref()
        .and_then(|c| serde_json::from_value(c.conditions.clone()).ok())
        .unwrap_or_default();
    let photos: Vec<String> = card
        .as_ref()
        .and_then(|c| serde_json::from_value(c.photos.clone()).ok())
        .unwrap_or_default();
    let reviews: Vec<&str> = (1..=3)
        .map(|n| f(&format!("review_{n}_text")))
        .filter(|v| !v.is_empty())
        .collect();
    let offers: Vec<guru_db::product_offers::ProductOfferRow> =
        guru_db::product_offers::list_for_project(pool, user.id, pid)
            .await?
            .into_iter()
            .filter(|o| o.product_id == product)
            .collect();
    let offer_cta = offers
        .iter()
        .find_map(|o| o.cta_primary.as_deref().filter(|v| !v.trim().is_empty()))
        .unwrap_or_default();
    let platform: guru_domain::platform::Platform = guru_db::marketing::get(pool, user.id, pid)
        .await?
        .and_then(|m| serde_json::from_value(m.platform).ok())
        .unwrap_or_default();
    let home = platform.fixed.get("home").cloned().unwrap_or_default();
    let url = platform
        .products
        .get(&product)
        .and_then(|u| page::breadcrumb_href(u, &home))
        .unwrap_or_default();
    let profile = guru_db::profiles::get(pool, user.id, pid).await?;
    let website = domain::website(&home, &url);
    let mut ctas: Vec<String> = ["button_primary", "button_secondary"]
        .iter()
        .map(|k| {
            stored
                .get(*k)
                .map(|v| v.trim())
                .unwrap_or_default()
                .to_owned()
        })
        .filter(|v| !v.is_empty())
        .collect();
    if ctas.is_empty() && !offer_cta.trim().is_empty() {
        ctas.push(offer_cta.trim().to_owned());
    }
    let delivery = [f("delivery_description")]
        .into_iter()
        .map(str::to_owned)
        .chain(conditions.iter().map(|c| {
            [c.title.trim(), c.description.trim()]
                .into_iter()
                .filter(|v| !v.is_empty())
                .collect::<Vec<_>>()
                .join(": ")
        }))
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    let own = ProductComparisonOwn {
        name: first(&[f("h1"), &p.name]),
        url: url.clone(),
        website,
        title: first(&[f("h1"), &p.name]),
        description: first(&[f("short_description"), f("meaning_text")]),
        details: f("delivery_description").to_owned(),
        reviews: reviews.len() as u32,
        price: f("price").to_owned(),
        image: page::main_photo(&photos, card.as_ref().map_or("", |c| c.main_photo.as_str()))
            .cloned(),
        about: first(&[f("meaning_text"), f("short_description")]),
        ctas,
    };

    let segments = guru_db::segments::list(pool, user.id, pid).await?;
    let active: Vec<Uuid> = segments
        .iter()
        .filter(|s| s.archived_at.is_none())
        .map(|s| s.id)
        .collect();
    let selection = guru_db::product_strategy::selection(pool, user.id, pid, product).await?;
    let chosen = guru_domain::product::resolve_segments(
        &active,
        selection.as_ref().and_then(|s| s.segment_ids.as_deref()),
    );
    let segment = chosen
        .iter()
        .filter_map(|id| segments.iter().find(|s| s.id == *id))
        .filter_map(|s| s.name.as_deref().map(str::trim).filter(|n| !n.is_empty()))
        .collect::<Vec<_>>()
        .join(", ");
    let positioning = guru_db::product_strategy::positioning(pool, user.id, pid, product)
        .await?
        .and_then(|r| r.unified)
        .unwrap_or_default();
    let offer = offers
        .iter()
        .find_map(|o| o.unified.as_deref().filter(|v| !v.trim().is_empty()))
        .unwrap_or_default();
    let join = |parts: &[&str], sep: &str| {
        parts
            .iter()
            .map(|v| v.trim())
            .filter(|v| !v.is_empty())
            .collect::<Vec<_>>()
            .join(sep)
    };
    let mut unique: Vec<&str> = Vec::new();
    for g in &groups {
        for (_, phrase, _) in &g.phrases {
            if !unique.contains(&phrase.as_str()) {
                unique.push(phrase);
            }
        }
    }
    let jtbd_texts: Vec<&str> = groups
        .iter()
        .map(|g| g.text.as_str())
        .chain([positioning.as_str()])
        .collect();
    let trust_reviews = if reviews.is_empty() {
        String::new()
    } else {
        format!("Отзывы ({}): {}", reviews.len(), reviews.join("; "))
    };
    let sources: HashMap<Source, String> = [
        (Source::Segment, segment),
        (
            Source::Geography,
            profile
                .as_ref()
                .and_then(|p| p.geography.as_deref())
                .unwrap_or_default()
                .trim()
                .to_owned(),
        ),
        (
            Source::Business,
            join(
                &[
                    profile
                        .as_ref()
                        .and_then(|p| p.niche.as_deref())
                        .unwrap_or_default(),
                    f("creation"),
                ],
                " · ",
            ),
        ),
        (Source::Channels, url.trim().to_owned()),
        (Source::Phrases, unique.join("; ")),
        (Source::Jtbd, join(&jtbd_texts, "\n")),
        (
            Source::Parity,
            join(
                &[
                    f("creation"),
                    f("short_description"),
                    p.description.as_deref().unwrap_or_default(),
                ],
                "\n",
            ),
        ),
        (Source::Offer, join(&[offer, offer_cta], " · ")),
        (Source::Delivery, delivery),
        (
            Source::Trust,
            join(&[&trust_reviews, f("delivery_description")], "\n"),
        ),
    ]
    .into_iter()
    .collect();

    Ok(Data {
        name: loaded.name().to_owned(),
        relevance: loaded.relevance().clone(),
        groups,
        phrases: guru_db::product_comparison::phrases(pool, user.id, pid, product)
            .await?
            .into_iter()
            .map(|r| (r.key.clone(), r))
            .collect(),
        competitors: all
            .into_iter()
            .filter(|c| c.product_id == product)
            .collect(),
        own_answers: string_map(
            &guru_db::product_comparison::own(pool, user.id, pid, product).await?,
        ),
        own,
        sources,
        known,
    })
}

impl Data {
    fn phrase_keys(&self) -> Vec<Vec<&str>> {
        self.groups
            .iter()
            .map(|g| g.phrases.iter().map(|(k, _, _)| k.as_str()).collect())
            .collect()
    }

    fn has_phrase(&self, key: &str) -> bool {
        self.groups
            .iter()
            .any(|g| g.phrases.iter().any(|(k, _, _)| k == key))
    }

    fn view(self, product: Uuid) -> ProductComparison {
        let keys = self.phrase_keys();
        let has_jtbd = !self.groups.is_empty();
        let own: Vec<Option<Answer>> = CRITERIA
            .iter()
            .map(|c| {
                domain::own_answer(
                    c,
                    self.own_answers.get(c.id).and_then(|v| Answer::parse(v)),
                    self.sources.get(&c.source).map_or("", String::as_str),
                )
            })
            .collect();
        struct Typed<'a> {
            row: &'a CompetitorRow,
            kind: Kind,
            chosen: Option<Kind>,
            fields: BTreeMap<String, String>,
            answers: Vec<Answer>,
        }
        let typed: Vec<Typed<'_>> = self
            .competitors
            .iter()
            .map(|row| {
                let found: HashSet<&str> = row.found.iter().map(String::as_str).collect();
                let matched = domain::matched_jtbd(&found, &keys);
                let chosen = row.kind.as_deref().and_then(Kind::parse_choice);
                let kind = domain::kind(chosen, row.similar, matched);
                let saved = string_map(&row.answers);
                let answers = CRITERIA
                    .iter()
                    .map(|c| {
                        domain::competitor_answer(
                            c,
                            kind,
                            saved.get(c.id).and_then(|v| Answer::parse(v)),
                            matched,
                            has_jtbd,
                        )
                    })
                    .collect();
                Typed {
                    row,
                    kind,
                    chosen,
                    fields: string_map(&row.fields),
                    answers,
                }
            })
            .collect();
        let stats = domain::criteria_stats(
            &own,
            &typed.iter().map(|t| t.answers.clone()).collect::<Vec<_>>(),
        );
        let records: Vec<domain::Record<'_>> = typed
            .iter()
            .map(|t| domain::Record {
                kind: t.kind,
                similar: t.row.similar,
                fields: &t.fields,
            })
            .collect();
        let has_criteria_answers = !self.own_answers.is_empty()
            || self
                .competitors
                .iter()
                .any(|c| c.answers.as_object().is_some_and(|o| !o.is_empty()));
        let (status, filled, total) = domain::block_status(
            domain::answers_status(&records),
            has_criteria_answers,
            &stats,
        );
        let phrases = self
            .groups
            .iter()
            .flat_map(|g| {
                g.phrases.iter().map(|(key, phrase, frequency)| {
                    let mut counts = ProductComparisonCounts::default();
                    for t in typed.iter().filter(|t| t.row.found.contains(key)) {
                        counts.add(t.kind);
                    }
                    let state = self.phrases.get(key);
                    ProductComparisonPhrase {
                        key: key.clone(),
                        phrase: phrase.clone(),
                        frequency: *frequency,
                        jtbd: g.id.clone(),
                        relevance: self.relevance.get(key).copied(),
                        finished: state.is_some_and(|s| s.finished),
                        selected: state.is_some_and(|s| s.selected),
                        counts,
                    }
                })
            })
            .collect();
        ProductComparison {
            product_id: product,
            name: self.name.clone(),
            status: status.into(),
            filled,
            total,
            jtbd: self
                .groups
                .iter()
                .map(|g| ProductComparisonJtbd {
                    id: g.id.clone(),
                    text: g.text.clone(),
                    primary: g.primary,
                })
                .collect(),
            phrases,
            competitors: typed
                .iter()
                .zip(&stats.summaries)
                .enumerate()
                .map(|(i, (t, summary))| ProductCompetitor {
                    id: t.row.id,
                    title: guru_domain::comparison::title(
                        &t.row.name,
                        &t.row.site_domain,
                        &t.row.domain,
                        i,
                    ),
                    name: t.row.name.clone(),
                    domain: t.row.domain.clone(),
                    site_domain: t.row.site_domain.clone(),
                    found: t.row.found.clone(),
                    kind: t.kind,
                    chosen_kind: t.chosen,
                    kind_note: domain::kind_note(t.chosen.is_some(), t.kind),
                    similar: t.row.similar,
                    fields: t.fields.clone(),
                    ctas: t.row.ctas.clone(),
                    answers: t.answers.clone(),
                    notes: string_map(&t.row.notes),
                    summary: *summary,
                })
                .collect(),
            criteria: CRITERIA
                .iter()
                .zip(&own)
                .map(|(c, own)| ProductCriterion {
                    id: c.id.to_owned(),
                    title: c.title.to_owned(),
                    group: c.group,
                    source: c.source,
                    source_text: self.sources.get(&c.source).cloned().unwrap_or_default(),
                    own: *own,
                    fields: c
                        .fields
                        .iter()
                        .map(|(label, key)| ProductCriterionField {
                            label: (*label).to_owned(),
                            key: (*key).to_owned(),
                        })
                        .collect(),
                })
                .collect(),
            criteria_status: stats.status.into(),
            criteria_answered: stats.answered,
            criteria_total: stats.total,
            own: self.own,
            known: self.known,
        }
    }
}

async fn guard(state: &AppState, user: &CurrentUser, pid: Uuid, product: Uuid) -> ApiResult<()> {
    require_project(state, user, pid).await?;
    require_product(state, user, pid, product).await
}

pub(crate) async fn build(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Uuid,
) -> ApiResult<Json<ProductComparison>> {
    Ok(Json(read(state, user, pid, product).await?.view(product)))
}

#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/comparison", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductComparison), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_comparison(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((pid, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductComparison>> {
    guard(&state, &user, pid, product).await?;
    build(&state, &user, pid, product).await
}

/// The competitor's product photo: empty, or an image uploaded to this project.
fn image(project: Uuid, value: &str) -> ApiResult<String> {
    let value = value.trim();
    if value.is_empty()
        || guru_domain::site_image::parse_value(&project.to_string(), value).is_some()
    {
        Ok(value.to_owned())
    } else {
        Err(ApiError::validation("image", "Выберите JPG, PNG или WebP."))
    }
}

fn text(field: &'static str, value: &str) -> ApiResult<String> {
    let value = value.trim();
    if value.chars().count() > TEXT_MAX {
        return Err(ApiError::validation(field, "Слишком длинный текст."));
    }
    Ok(value.to_owned())
}

/// «Добавить конкурента» from the search guide.
#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductCompetitorInput {
    /// The current phrase.
    pub key: String,
    pub domain: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub rating: String,
    #[serde(default)]
    pub reviews: String,
    #[serde(default)]
    pub price: String,
    #[serde(default)]
    pub landing_url: String,
    #[serde(default)]
    pub product: String,
    #[serde(default)]
    pub ctas: Vec<String>,
    /// «Загрузить фото продукта»: a value of `POST /projects/{id}/site-images` (empty: none).
    #[serde(default)]
    pub image: String,
    /// `direct` or `substitute`.
    pub kind: Option<String>,
    pub similar: Option<bool>,
    /// «Добавить без посадочной страницы»: only the search-result title is required.
    #[serde(default)]
    pub without_landing: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductCompetitorAdded {
    pub id: Uuid,
    pub notice: String,
}

/// Adds a competitor found by the current phrase. A domain already compared for this product only marks it;
/// one of another product or of the company is copied without its type and «Похожесть предложения».
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/comparison/competitors", tag = "analytics",
    request_body = ProductCompetitorInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductCompetitorAdded), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_product_competitor(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((pid, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductCompetitorInput>,
) -> ApiResult<Json<ProductCompetitorAdded>> {
    guard(&state, &user, pid, product).await?;
    let pool = &state.pool;
    let data = read(&state, &user, pid, product).await?;
    if !data.has_phrase(&req.key) {
        return Err(ApiError::validation("key", "Этого запроса нет в списке."));
    }
    let raw = text("domain", &req.domain)?;
    let site = normalize_domain(&raw).ok_or_else(|| {
        ApiError::validation("domain", "Введите корректный домен или адрес сайта")
    })?;
    if let Some(c) = data.competitors.iter().find(|c| c.site_domain == site) {
        guru_db::product_comparison::set_found(pool, product, c.id, &req.key, true).await?;
        return Ok(Json(ProductCompetitorAdded {
            id: c.id,
            notice: "Существующий конкурент отмечен для текущего запроса.".to_owned(),
        }));
    }
    // Another product's or the company's competitor with this domain: its data is reused.
    let other = guru_db::product_comparison::competitors(pool, user.id, pid)
        .await?
        .into_iter()
        .find(|c| c.product_id != product && c.site_domain == site);
    let reused = match other {
        Some(c) => Some((c.name, c.domain, string_map(&c.fields), c.ctas)),
        None => guru_db::comparison::competitors(pool, user.id, pid)
            .await?
            .into_iter()
            .find(|c| c.site_domain == site)
            .map(|c| {
                let fields = [
                    ("title", c.serp_title),
                    ("description", c.serp_description),
                    ("positioning", c.positioning),
                    ("strengths", c.strengths),
                    ("weaknesses", c.weaknesses),
                    ("takeaway", c.takeaway),
                    ("differentiate", c.differentiate),
                ]
                .into_iter()
                .filter(|(_, v)| !v.trim().is_empty())
                .map(|(k, v)| (k.to_owned(), v))
                .collect();
                (c.name, c.domain, fields, Vec::new())
            }),
    };
    if let Some((name, domain, fields, ctas)) = reused {
        let id = guru_db::product_comparison::add(
            pool,
            pid,
            product,
            NewCompetitor {
                name: if name.trim().is_empty() { &site } else { &name },
                domain: if domain.trim().is_empty() {
                    &site
                } else {
                    &domain
                },
                site_domain: &site,
                key: &req.key,
                kind: None,
                similar: None,
                fields: &serde_json::to_value(fields).unwrap_or_default(),
                ctas: &ctas,
            },
        )
        .await?;
        return Ok(Json(ProductCompetitorAdded {
            id,
            notice: "Данные конкурента использованы и связаны с текущим запросом.".to_owned(),
        }));
    }

    let name = text("name", &req.name)?;
    let title = text("title", &req.title)?;
    let kind = match req.kind.as_deref().filter(|k| !k.is_empty()) {
        Some(k) => Some(
            Kind::parse_choice(k)
                .ok_or_else(|| ApiError::validation("kind", "Неизвестный тип конкурента."))?,
        ),
        None => None,
    };
    if title.is_empty()
        || (!req.without_landing && (name.is_empty() || req.similar.is_none() || kind.is_none()))
    {
        return Err(ApiError::validation(
            "form",
            if req.without_landing {
                "Укажите заголовок в выдаче"
            } else {
                "Укажите название, заголовок в выдаче, тип конкурента и похожесть предложения"
            },
        ));
    }
    let mut fields: BTreeMap<String, String> = BTreeMap::new();
    for (key, value) in [
        ("title", &req.title),
        ("description", &req.description),
        ("rating", &req.rating),
        ("reviews", &req.reviews),
        ("landingUrl", &req.landing_url),
        ("product", &req.product),
    ] {
        let value = text("form", value)?;
        if !value.is_empty() {
            fields.insert(key.to_owned(), value);
        }
    }
    let price = domain::clean_price(&req.price);
    if !price.is_empty() {
        fields.insert("price".to_owned(), price);
    }
    let photo = image(pid, &req.image)?;
    if !photo.is_empty() {
        fields.insert("image".to_owned(), photo);
    }
    let mut ctas = Vec::new();
    for c in &req.ctas {
        let c = text("ctas", c)?;
        if !c.is_empty() {
            ctas.push(c);
        }
    }
    let id = guru_db::product_comparison::add(
        pool,
        pid,
        product,
        NewCompetitor {
            name: &name,
            domain: &raw,
            site_domain: &site,
            key: &req.key,
            kind: kind.map(Kind::key),
            similar: req.similar,
            fields: &serde_json::to_value(fields).unwrap_or_default(),
            ctas: &ctas,
        },
    )
    .await?;
    Ok(Json(ProductCompetitorAdded {
        id,
        notice: "Конкурент отмечен для текущего запроса.".to_owned(),
    }))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductCriterionText {
    pub criterion: String,
    pub value: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductCompetitorField {
    pub key: String,
    pub value: String,
}

/// Changes of one competitor; every present part is applied.
#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct ProductCompetitorPatch {
    pub name: Option<String>,
    /// Empty clears it; an invalid one is refused.
    pub domain: Option<String>,
    pub field: Option<ProductCompetitorField>,
    pub ctas: Option<Vec<String>>,
    /// `direct` or `substitute`.
    pub kind: Option<String>,
    /// `yes`, `no` or empty («Не указано»).
    pub similarity: Option<String>,
    /// `yes`, `no` or `unknown`.
    pub answer: Option<ProductCriterionText>,
    pub note: Option<ProductCriterionText>,
}

#[utoipa::path(patch, path = "/api/projects/{id}/products/{product_id}/comparison/competitors/{competitor_id}", tag = "analytics",
    request_body = ProductCompetitorPatch,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("competitor_id" = Uuid, Path)),
    responses((status = 200, body = ProductComparison), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn update_product_competitor(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((pid, product, competitor)): Path<(Uuid, Uuid, Uuid)>,
    Json(req): Json<ProductCompetitorPatch>,
) -> ApiResult<Json<ProductComparison>> {
    guard(&state, &user, pid, product).await?;
    let pool = &state.pool;
    async fn change(pool: &sqlx::PgPool, product: Uuid, id: Uuid, c: Change<'_>) -> ApiResult<()> {
        if guru_db::product_comparison::update(pool, product, id, c).await? {
            Ok(())
        } else {
            Err(ApiError::NotFound)
        }
    }
    if let Some(v) = &req.name {
        let v = text("name", v)?;
        change(pool, product, competitor, Change::Name(&v)).await?;
    }
    if let Some(v) = &req.domain {
        let raw = text("domain", v)?;
        let site = if raw.is_empty() {
            String::new()
        } else {
            normalize_domain(&raw).ok_or_else(|| {
                ApiError::validation("domain", "Введите домен или URL сайта либо магазина.")
            })?
        };
        change(
            pool,
            product,
            competitor,
            Change::Domain {
                domain: &raw,
                site_domain: &site,
            },
        )
        .await?;
    }
    if let Some(f) = &req.field {
        if !domain::valid_field(&f.key) {
            return Err(ApiError::validation("field", "Неизвестное поле."));
        }
        let value = if f.key == "price" {
            domain::clean_price(&f.value)
        } else if f.key == "image" {
            image(pid, &f.value)?
        } else {
            text("field", &f.value)?
        };
        change(
            pool,
            product,
            competitor,
            Change::Field {
                key: &f.key,
                value: &value,
            },
        )
        .await?;
    }
    if let Some(list) = &req.ctas {
        let list = list
            .iter()
            .map(|c| text("ctas", c))
            .collect::<ApiResult<Vec<String>>>()?;
        change(pool, product, competitor, Change::Ctas(&list)).await?;
    }
    if let Some(k) = &req.kind {
        let k = Kind::parse_choice(k)
            .ok_or_else(|| ApiError::validation("kind", "Неизвестный тип конкурента."))?;
        change(pool, product, competitor, Change::Kind(k.key())).await?;
    }
    if let Some(s) = &req.similarity {
        let similar = match s.as_str() {
            "yes" => Some(true),
            "no" => Some(false),
            "" => None,
            _ => return Err(ApiError::validation("similarity", "Неизвестный ответ.")),
        };
        change(pool, product, competitor, Change::Similar(similar)).await?;
    }
    if let Some(a) = &req.answer {
        if domain::criterion(&a.criterion).is_none() || Answer::parse(&a.value).is_none() {
            return Err(ApiError::validation("answer", "Неизвестный ответ."));
        }
        change(
            pool,
            product,
            competitor,
            Change::Answer {
                criterion: &a.criterion,
                value: &a.value,
            },
        )
        .await?;
    }
    if let Some(n) = &req.note {
        if domain::criterion(&n.criterion).is_none() {
            return Err(ApiError::validation("note", "Неизвестный критерий."));
        }
        let value = text("note", &n.value)?;
        change(
            pool,
            product,
            competitor,
            Change::Note {
                criterion: &n.criterion,
                value: &value,
            },
        )
        .await?;
    }
    build(&state, &user, pid, product).await
}

/// «Удалить»: the competitor leaves the comparison; its data is kept in the archive.
#[utoipa::path(delete, path = "/api/projects/{id}/products/{product_id}/comparison/competitors/{competitor_id}", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("competitor_id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
pub async fn delete_product_competitor(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((pid, product, competitor)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    guard(&state, &user, pid, product).await?;
    if guru_db::product_comparison::archive(&state.pool, product, competitor).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductFoundInput {
    pub key: String,
    pub found: bool,
}

/// «Отметить найденным» / «Убрать из найденных» and «По каким запросам найден».
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/comparison/competitors/{competitor_id}/found", tag = "analytics",
    request_body = ProductFoundInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("competitor_id" = Uuid, Path)),
    responses((status = 200, body = ProductComparison), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_competitor_found(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((pid, product, competitor)): Path<(Uuid, Uuid, Uuid)>,
    Json(req): Json<ProductFoundInput>,
) -> ApiResult<Json<ProductComparison>> {
    guard(&state, &user, pid, product).await?;
    let data = read(&state, &user, pid, product).await?;
    if !data.has_phrase(&req.key) {
        return Err(ApiError::validation("key", "Этого запроса нет в списке."));
    }
    if !guru_db::product_comparison::set_found(
        &state.pool,
        product,
        competitor,
        &req.key,
        req.found,
    )
    .await?
    {
        return Err(ApiError::NotFound);
    }
    build(&state, &user, pid, product).await
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductPhraseInput {
    pub key: String,
}

/// «Завершить поиск по выбранному запросу».
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/comparison/finish", tag = "analytics",
    request_body = ProductPhraseInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductComparison), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn finish_product_phrase(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((pid, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductPhraseInput>,
) -> ApiResult<Json<ProductComparison>> {
    guard(&state, &user, pid, product).await?;
    let data = read(&state, &user, pid, product).await?;
    if !data.has_phrase(&req.key) {
        return Err(ApiError::validation("key", "Этого запроса нет в списке."));
    }
    guru_db::product_comparison::finish(&state.pool, pid, product, &req.key).await?;
    build(&state, &user, pid, product).await
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductSelectedInput {
    pub key: String,
    pub selected: bool,
}

/// «Показать у конкурентов» / «Убрать из сравнения».
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/comparison/selected", tag = "analytics",
    request_body = ProductSelectedInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductComparison), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_phrase_selected(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((pid, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductSelectedInput>,
) -> ApiResult<Json<ProductComparison>> {
    guard(&state, &user, pid, product).await?;
    let data = read(&state, &user, pid, product).await?;
    if !data.has_phrase(&req.key) {
        return Err(ApiError::validation("key", "Этого запроса нет в списке."));
    }
    guru_db::product_comparison::set_selected(&state.pool, pid, product, &req.key, req.selected)
        .await?;
    build(&state, &user, pid, product).await
}

/// «У нас» answer of a stage-2 criterion.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/comparison/own", tag = "analytics",
    request_body = ProductCriterionText,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductComparison), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_own_answer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((pid, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductCriterionText>,
) -> ApiResult<Json<ProductComparison>> {
    guard(&state, &user, pid, product).await?;
    if domain::criterion(&req.criterion).is_none_or(|c| c.group != 2)
        || Answer::parse(&req.value).is_none()
    {
        return Err(ApiError::validation("answer", "Неизвестный ответ."));
    }
    guru_db::product_comparison::set_own(&state.pool, pid, product, &req.criterion, &req.value)
        .await?;
    build(&state, &user, pid, product).await
}

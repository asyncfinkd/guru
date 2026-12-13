//! Gate 0 «Текущее состояние маркетинговой системы · Компания»: «Платформа», «Инфраструктура» and «Каналы».
//! Rules: docs/domain/01-gates-0-2.md «Текущее состояние маркетинговой системы · Компания».

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::marketing::{MarketingRow, SaveOutcome};
use guru_domain::gate0::BlockStatus;
use guru_domain::intent::{self, Intent, ManualIntent};
pub use guru_domain::marketing::ToolStatus;
use guru_domain::marketing::{self as domain, ChannelEntry, InfraEntry, MarketingError};
use guru_domain::marketing_view as view;
use guru_domain::platform::{self, Platform, PlatformError};
pub use guru_domain::platform::{
    Audience, ContractKind, CustomPage, DataBasis, Decision, LegalAnswers, LegalLabel, LegalPage,
    PageGroup, PageType, Question, RulesPlacement, SaleType, SiteFunctions,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::starting_point::{conflict, require_project, text_error};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/marketing-system",
        get(get_marketing_system).put(save_marketing_system),
    )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct InfraItem {
    /// Default row key; `null` for a custom row (which can be removed).
    pub key: Option<String>,
    /// «Инструмент».
    pub name: String,
    /// «Базовый минимум» (default rows only).
    pub hint: Option<String>,
    pub group: Option<String>,
    pub status: Option<ToolStatus>,
    pub comment: Option<String>,
    /// «Платформа» cell (empty → «—»; CRM edits `comment` there instead).
    pub platform: String,
    /// «Роль / назначение» cell; `hint` is its tooltip.
    pub role: String,
    /// `false` → listed under «Неиспользуемые инструменты».
    pub visible: bool,
    /// «Источник» (visible default rows only).
    pub source: Option<RowSource>,
}

/// The block a row is managed in.
#[derive(Debug, Serialize, ToSchema)]
pub struct RowSource {
    pub gate: guru_domain::gate::GateSlug,
    pub label: String,
    /// Company-level tool; otherwise it belongs to a product plan.
    pub company: bool,
}

impl From<guru_domain::marketing_view::Source> for RowSource {
    fn from(s: guru_domain::marketing_view::Source) -> Self {
        RowSource {
            gate: s.gate,
            label: s.label.to_owned(),
            company: s.company,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ChannelItem {
    /// Default row key; `null` for a custom row (editable and removable).
    pub key: Option<String>,
    pub channel: String,
    pub platform: String,
    /// «Тип».
    pub kind: String,
    pub materials: String,
    pub status: Option<ToolStatus>,
    /// `false` → listed under «Неиспользуемые инструменты».
    pub visible: bool,
    /// «Источник» (visible default rows only).
    pub source: Option<RowSource>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LegalQuestion {
    pub question: Question,
    pub filled: bool,
    /// Unanswered blocking questions keep the block from «Готово».
    pub blocking: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LegalRow {
    pub page: LegalPage,
    pub decision: Decision,
    /// Cookie banner: no URL («Проверяется в аудите сайта»).
    pub banner: bool,
    /// The user agreement lives in the offer: shows «Используется адрес оферты».
    pub in_offer: bool,
    /// Fixed key whose URL this row shows and edits.
    pub url_key: String,
    /// Own URL, or the fallback (contacts / delivery) when the row has none.
    pub url: String,
    pub url_required: bool,
    /// `false` dims the row.
    pub needed: bool,
    pub label: LegalLabel,
}

/// «Юридически обязательные страницы», derived from the answers.
#[derive(Debug, Serialize, ToSchema)]
pub struct LegalModel {
    pub questions: Vec<LegalQuestion>,
    pub rows: Vec<LegalRow>,
    pub required: usize,
    pub unknown: usize,
    pub urls_done: usize,
    pub urls_total: usize,
    pub answered: usize,
    pub question_count: usize,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlatformState {
    /// Catalog hub page name («Каталог (Хаб)» by default).
    pub hub_name: String,
    /// URL by fixed page key (catalog, contacts, about, blog, not_found, thank_you and the legal keys).
    pub fixed: BTreeMap<String, String>,
    /// URL by passport category id.
    pub categories: BTreeMap<Uuid, String>,
    /// URL by passport product id.
    pub products: BTreeMap<Uuid, String>,
    pub pages: Vec<CustomPage>,
    pub legal: LegalAnswers,
    pub legal_model: LegalModel,
    /// Hand-chosen intents by page key (send back unchanged unless editing one).
    pub intents: BTreeMap<String, ManualIntent>,
    /// «Интент» of every page by key: `fixed:<key>` (with `home`), `category:<id>`, `product:<id>`, `custom:<id>`.
    pub page_intents: BTreeMap<String, PageIntent>,
}

/// One page's «Интент» badge and popover.
#[derive(Debug, Serialize, ToSchema)]
pub struct PageIntent {
    pub primary: Option<Intent>,
    pub secondary: Vec<Intent>,
    pub confidence: u8,
    /// «Навигационное +1», «Требует проверки» or «—».
    pub label: String,
    /// «Высокая» / «Средняя» / «Требует проверки».
    pub confidence_label: String,
    /// «Почему так определено».
    pub rationale: String,
    /// «Примеры запросов» for the primary and secondary intents.
    pub examples: BTreeMap<Intent, Vec<String>>,
    /// Chosen by hand («Вернуть автоопределение» is offered).
    pub manual: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MarketingSystem {
    pub platform: PlatformState,
    pub infra: Vec<InfraItem>,
    pub channels: Vec<ChannelItem>,
    /// 0 when never saved. Send it back in `If-Match`.
    pub version: i64,
    pub updated_at: Option<DateTime<Utc>>,
}

pub(crate) fn entries(r: Option<&MarketingRow>) -> (Vec<InfraEntry>, Vec<ChannelEntry>, Platform) {
    r.map(|r| {
        (
            serde_json::from_value(r.infra.clone()).unwrap_or_default(),
            serde_json::from_value(r.channels.clone()).unwrap_or_default(),
            serde_json::from_value(r.platform.clone()).unwrap_or_default(),
        )
    })
    .unwrap_or_default()
}

pub(crate) async fn disabled_for_project(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
) -> ApiResult<std::collections::BTreeSet<String>> {
    let saved = guru_db::marketing::get(&state.pool, user.id, project_id).await?;
    let (infra, channels, _) = entries(saved.as_ref());
    Ok(view::disabled_tools(
        &domain::infra_rows(&infra),
        &domain::channel_rows(&channels),
    ))
}

/// Block status for the Gate 0 overview.
pub(crate) fn status_of(
    r: Option<&MarketingRow>,
    website: Option<&str>,
    categories: &[Uuid],
    products: &[Uuid],
) -> BlockStatus {
    let (infra, channels, platform) = entries(r);
    domain::status(
        &domain::infra_rows(&infra),
        &domain::channel_rows(&channels),
        platform::readiness(&platform, website, categories, products),
    )
}

/// Passport categories and products (id, name) for page names.
pub(crate) type CatalogNames = (Vec<(Uuid, String)>, Vec<(Uuid, String)>);

pub(crate) async fn catalog_names(
    state: &AppState,
    user_id: Uuid,
    project_id: Uuid,
) -> ApiResult<CatalogNames> {
    let categories = guru_db::catalog::list_categories(&state.pool, user_id, project_id)
        .await?
        .into_iter()
        .map(|c| (c.id, c.name))
        .collect();
    let products = guru_db::catalog::list_products(&state.pool, user_id, project_id)
        .await?
        .into_iter()
        .map(|p| (p.id, p.name))
        .collect();
    Ok((categories, products))
}

fn page_intents(
    p: &Platform,
    (categories, products): &CatalogNames,
) -> BTreeMap<String, PageIntent> {
    let hub = p.hub_name.as_deref().unwrap_or(platform::DEFAULT_HUB_NAME);
    intent::pages(hub, categories, products, &p.pages)
        .into_iter()
        .map(|(key, kind, name)| {
            let d = match p.intents.get(&key) {
                Some(m) => intent::manual(m),
                None => intent::detect(kind, name),
            };
            let value = PageIntent {
                label: d.label(),
                confidence_label: d.confidence_label().to_owned(),
                rationale: d.rationale.to_owned(),
                examples: d.examples(name),
                primary: d.primary,
                secondary: d.secondary,
                confidence: d.confidence,
                manual: d.manual,
            };
            (key, value)
        })
        .collect()
}

fn platform_state(p: Platform, catalog: &CatalogNames) -> PlatformState {
    let page_intents = page_intents(&p, catalog);
    let rows = platform::legal_rows(&p.legal, &p.fixed);
    let questions = platform::questions(&p.legal);
    let s = platform::legal_summary(&rows, &questions);
    PlatformState {
        hub_name: p
            .hub_name
            .unwrap_or_else(|| platform::DEFAULT_HUB_NAME.to_owned()),
        fixed: p.fixed,
        categories: p.categories,
        products: p.products,
        pages: p.pages,
        legal: p.legal,
        intents: p.intents,
        page_intents,
        legal_model: LegalModel {
            questions: questions
                .into_iter()
                .map(|q| LegalQuestion {
                    question: q.question,
                    filled: q.filled,
                    blocking: q.blocking,
                })
                .collect(),
            rows: rows
                .into_iter()
                .map(|r| LegalRow {
                    page: r.page,
                    decision: r.decision,
                    banner: r.banner,
                    in_offer: r.in_offer,
                    url_key: r.url_key.to_owned(),
                    url: r.url,
                    url_required: r.url_required,
                    needed: r.needed,
                    label: r.label,
                })
                .collect(),
            required: s.required,
            unknown: s.unknown,
            urls_done: s.urls_done,
            urls_total: s.urls_total,
            answered: s.answered,
            question_count: s.questions,
        },
    }
}

impl MarketingSystem {
    fn build(r: Option<MarketingRow>, catalog: &CatalogNames) -> Self {
        let (infra, channels, platform) = entries(r.as_ref());
        let infra = domain::infra_rows(&infra);
        let channels = domain::channel_rows(&channels);
        let disabled = view::disabled_tools(&infra, &channels);
        MarketingSystem {
            platform: platform_state(platform, catalog),
            infra: infra
                .into_iter()
                .map(|x| {
                    let visible = view::infra_visible(&x, &disabled);
                    let (platform, role) = view::infra_presentation(&x.name, x.group);
                    InfraItem {
                        platform: platform.to_owned(),
                        role: role.to_owned(),
                        source: x
                            .key
                            .filter(|_| visible)
                            .and_then(|_| view::infra_source(&x.name))
                            .map(Into::into),
                        visible,
                        key: x.key.map(str::to_owned),
                        name: x.name,
                        hint: x.hint.map(str::to_owned),
                        group: x.group.map(str::to_owned),
                        status: x.status,
                        comment: x.comment,
                    }
                })
                .collect(),
            channels: channels
                .into_iter()
                .map(|x| {
                    let visible = view::channel_visible(&x, &disabled);
                    ChannelItem {
                        source: x
                            .key
                            .filter(|_| visible)
                            .and_then(|_| view::channel_source(&x.platform, &x.kind))
                            .map(Into::into),
                        visible,
                        key: x.key.map(str::to_owned),
                        channel: x.channel,
                        platform: x.platform,
                        kind: x.kind,
                        materials: x.materials,
                        status: x.status,
                    }
                })
                .collect(),
            version: r.as_ref().map_or(0, |r| r.version),
            updated_at: r.map(|r| r.updated_at),
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct InfraInput {
    /// Default row key, or `null` with `name` for a custom row.
    pub key: Option<String>,
    pub name: Option<String>,
    pub status: Option<ToolStatus>,
    pub comment: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ChannelInput {
    /// Default row key (only `status` is kept), or `null` for a custom row.
    pub key: Option<String>,
    pub channel: Option<String>,
    pub platform: Option<String>,
    pub kind: Option<String>,
    pub materials: Option<String>,
    pub status: Option<ToolStatus>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlatformInput {
    /// Empty → «Каталог (Хаб)».
    pub hub_name: Option<String>,
    /// URL by fixed page key; an empty value means «cleared» (no fallback).
    #[serde(default)]
    pub fixed: BTreeMap<String, String>,
    #[serde(default)]
    pub categories: BTreeMap<Uuid, String>,
    #[serde(default)]
    pub products: BTreeMap<Uuid, String>,
    #[serde(default)]
    pub pages: Vec<CustomPage>,
    #[serde(default)]
    pub legal: LegalAnswers,
    /// Hand-chosen intents by page key.
    #[serde(default)]
    pub intents: BTreeMap<String, ManualIntent>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MarketingSystemRequest {
    pub platform: PlatformInput,
    pub infra: Vec<InfraInput>,
    pub channels: Vec<ChannelInput>,
}

#[utoipa::path(get, path = "/api/projects/{id}/marketing-system", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = MarketingSystem), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_marketing_system(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<MarketingSystem>> {
    require_project(&state, &user, project_id).await?;
    let row = guru_db::marketing::get(&state.pool, user.id, project_id).await?;
    let catalog = catalog_names(&state, user.id, project_id).await?;
    Ok(Json(MarketingSystem::build(row, &catalog)))
}

/// Replace «Платформа», «Инфраструктура» and «Каналы». Requires `If-Match: <version>` (0 for the first save).
#[utoipa::path(put, path = "/api/projects/{id}/marketing-system", tag = "starting-point", request_body = MarketingSystemRequest,
    params(("id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version (0 if never saved)")),
    responses((status = 200, body = MarketingSystem), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn save_marketing_system(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
    Json(req): Json<MarketingSystemRequest>,
) -> ApiResult<Json<MarketingSystem>> {
    let expected = if_match_version(&headers)?;
    require_project(&state, &user, project_id).await?;
    let infra = req
        .infra
        .into_iter()
        .map(|e| InfraEntry {
            key: e.key,
            name: e.name,
            status: e.status,
            comment: e.comment,
        })
        .collect();
    let channels = req
        .channels
        .into_iter()
        .map(|e| ChannelEntry {
            key: e.key,
            channel: e.channel,
            platform: e.platform,
            kind: e.kind,
            materials: e.materials,
            status: e.status,
        })
        .collect();
    let (infra, channels) = domain::validate(infra, channels).map_err(|e| match e {
        MarketingError::Text { field, error } => text_error(field, error),
        MarketingError::UnknownKey(_) => ApiError::validation("key", "Неизвестная строка."),
        MarketingError::TooManyRows(section) => ApiError::validation(
            section,
            format!("Не больше {} своих строк.", domain::MAX_CUSTOM_ROWS),
        ),
    })?;
    let p = req.platform;
    let platform = platform::validate(Platform {
        hub_name: p
            .hub_name
            .filter(|n| n.trim() != platform::DEFAULT_HUB_NAME),
        fixed: p.fixed,
        categories: p.categories,
        products: p.products,
        pages: p.pages,
        legal: p.legal,
        intents: p.intents,
    })
    .map_err(|e| match e {
        PlatformError::Text { field, error } => text_error(field, error),
        PlatformError::UnknownKey(_) => ApiError::validation("fixed", "Неизвестная страница."),
        PlatformError::TooManyPages => ApiError::validation(
            "pages",
            format!("Не больше {} страниц.", platform::MAX_PAGES),
        ),
    })?;
    let to_json =
        |v: serde_json::Result<serde_json::Value>| v.map_err(|e| ApiError::Internal(e.to_string()));
    let infra = to_json(serde_json::to_value(infra))?;
    let channels = to_json(serde_json::to_value(channels))?;
    let platform = to_json(serde_json::to_value(platform))?;
    let catalog = catalog_names(&state, user.id, project_id).await?;
    match guru_db::marketing::save(
        &state.pool,
        user.id,
        project_id,
        expected,
        infra,
        channels,
        platform,
    )
    .await?
    {
        SaveOutcome::Saved(row) => Ok(Json(MarketingSystem::build(Some(row), &catalog))),
        SaveOutcome::VersionMismatch(current) => {
            Err(conflict(MarketingSystem::build(current, &catalog)))
        }
    }
}

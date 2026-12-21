//! Gate 3 «Реализация» · «Что мы доносим до клиента · Компания» and «… · Продукт/Услуга» (docs/domain/02-gates-3-5.md):
//! three stages × three variants, «Выбрать» / «Редактировать», «Выбрано N из 3», for the company and per product.

use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use guru_db::implementation_message::Row;
use guru_domain::implementation_message::{
    self as domain, Label, MessageError, OfferLink, Scope, Stage, StageRecord, VARIANTS,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/implementation/message",
            get(get_company_message),
        )
        .route(
            "/projects/{id}/implementation/message/variant",
            put(set_company_message_variant),
        )
        .route(
            "/projects/{id}/implementation/message/choice",
            put(set_company_message_choice),
        )
        .route(
            "/projects/{id}/products/{product_id}/implementation/message",
            get(get_product_message),
        )
        .route(
            "/projects/{id}/products/{product_id}/implementation/message/variant",
            put(set_product_message_variant),
        )
        .route(
            "/projects/{id}/products/{product_id}/implementation/message/choice",
            put(set_product_message_choice),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MessageVariant {
    /// The saved text; empty = «Формулировка пока не задана».
    pub text: String,
    /// The text as the card shows it (110 characters, cut at a word).
    pub excerpt: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MessageStageView {
    pub stage: Stage,
    /// Always three, in slot order.
    pub variants: Vec<MessageVariant>,
    /// The chosen slot (0–2).
    pub selected: Option<u8>,
    /// The chosen product wording needs review against the current Gate 1 price.
    pub price_review_required: bool,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = ImplementationMessage)]
pub struct Message {
    pub status: BlockStatus,
    pub label: Label,
    /// «Выбрано N из 3».
    pub chosen: u8,
    /// A current offer exists (company: «Оффер компании»; product: «Оффер продукта»); otherwise «Источники
    /// сообщения» asks for one.
    pub offer_ready: bool,
    /// «Знакомство», «Выбор», «Удержание».
    pub stages: Vec<MessageStageView>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MessageVariantInput {
    pub stage: Stage,
    /// Slot 0–2.
    pub variant: u8,
    pub text: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MessageChoiceInput {
    pub stage: Stage,
    /// The slot to choose; `null` clears the choice («Снять выбор»).
    pub variant: Option<u8>,
}

fn record(row: Option<&Row>) -> StageRecord {
    let Some(row) = row else {
        return StageRecord::default();
    };
    let mut variants: [String; VARIANTS] = Default::default();
    for (slot, text) in variants.iter_mut().zip(&row.variants) {
        slot.clone_from(text);
    }
    StageRecord {
        variants,
        selected: row.selected.and_then(|s| usize::try_from(s).ok()),
    }
}

async fn records(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
) -> ApiResult<Vec<(Stage, StageRecord)>> {
    let rows =
        guru_db::implementation_message::list(&state.pool, user.id, pid, &scope.key()).await?;
    Ok(Stage::ALL
        .into_iter()
        .map(|s| (s, record(rows.iter().find(|r| r.stage == s.key()))))
        .collect())
}

async fn offer_ready(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
) -> ApiResult<bool> {
    let pool = &state.pool;
    let filled = |s: &Option<String>| s.as_deref().is_some_and(|v| !v.trim().is_empty());
    if let Scope::Product(product_id) = scope {
        // Product offers name no segment: an offer of the product with its unified wording is current.
        let offers: Vec<OfferLink> = guru_db::product_offers::list_for_project(pool, user.id, pid)
            .await?
            .iter()
            .filter(|o| o.product_id == product_id)
            .map(|o| OfferLink {
                has_text: filled(&o.unified),
                segment: None,
            })
            .collect();
        return Ok(domain::has_current_offer(&offers));
    }
    let segments = guru_db::segments::list(pool, user.id, pid).await?;
    let offers: Vec<OfferLink> = guru_db::offers::list(pool, user.id, pid)
        .await?
        .iter()
        .map(|o| OfferLink {
            has_text: filled(&o.unified),
            segment: o.segment_id.map(|id| {
                segments
                    .iter()
                    .any(|s| s.id == id && s.archived_at.is_none() && filled(&s.unified))
            }),
        })
        .collect();
    Ok(domain::has_current_offer(&offers))
}

async fn product_price(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
) -> ApiResult<Option<String>> {
    let Scope::Product(product_id) = scope else {
        return Ok(None);
    };
    let card = guru_db::site_product_pages::get(&state.pool, user.id, pid, product_id).await?;
    Ok(Some(card.as_ref().map_or("", |row| row.price()).to_owned()))
}

pub(crate) async fn view(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
) -> ApiResult<Message> {
    let rows =
        guru_db::implementation_message::list(&state.pool, user.id, pid, &scope.key()).await?;
    let current_price = product_price(state, user, pid, scope).await?;
    let stages = Stage::ALL.map(|stage| rows.iter().find(|row| row.stage == stage.key()));
    let plain = stages.map(record);
    let (legacy_status, label) = domain::status(&plain);
    let approved =
        guru_db::implementation_creative::latest(&state.pool, user.id, pid, &scope.key()).await?;
    let status = if let Some(creative) = approved {
        if creative.source_revision
            == super::implementation_creative::source_revision(state, user, pid, scope).await?
        {
            BlockStatus::Ready
        } else {
            BlockStatus::InProgress
        }
    } else if legacy_status == guru_domain::gate0::BlockStatus::Ready {
        BlockStatus::InProgress
    } else {
        legacy_status.into()
    };
    Ok(Message {
        status,
        label,
        chosen: domain::chosen(&plain) as u8,
        offer_ready: offer_ready(state, user, pid, scope).await?,
        stages: Stage::ALL
            .into_iter()
            .zip(plain)
            .zip(stages)
            .map(|((stage, r), row)| MessageStageView {
                stage,
                price_review_required: r.selected.is_some()
                    && current_price.as_deref().is_some_and(|price| {
                        row.and_then(|row| row.reviewed_price.as_deref())
                            .unwrap_or_default()
                            != price
                    }),
                selected: r.selected.map(|s| s as u8),
                variants: r
                    .variants
                    .iter()
                    .map(|text| MessageVariant {
                        excerpt: domain::excerpt(text, domain::CARD_MAX),
                        text: text.clone(),
                    })
                    .collect(),
            })
            .collect(),
    })
}

fn invalid(e: MessageError) -> ApiError {
    let field = match e {
        MessageError::Empty | MessageError::TooLong => "text",
        MessageError::UnknownVariant | MessageError::NothingToChoose => "variant",
    };
    ApiError::validation(field, e.to_string())
}

async fn save(
    state: &AppState,
    pid: Uuid,
    scope: Scope,
    stage: Stage,
    record: &StageRecord,
    reviewed_price: Option<String>,
) -> ApiResult<()> {
    let row = Row {
        stage: stage.key().into(),
        variants: record.variants.to_vec(),
        selected: record.selected.map(|s| s as i16),
        reviewed_price,
    };
    guru_db::implementation_message::save(&state.pool, pid, &scope.key(), &row).await?;
    Ok(())
}

/// The project (and, for a product, the product in it) must be open to the user.
pub(crate) async fn require_scope(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
) -> ApiResult<()> {
    require_project(state, user, pid).await?;
    if let Scope::Product(product_id) = scope {
        require_product(state, user, pid, product_id).await?;
    }
    Ok(())
}

async fn current(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
    stage: Stage,
) -> ApiResult<StageRecord> {
    require_scope(state, user, pid, scope).await?;
    Ok(records(state, user, pid, scope)
        .await?
        .into_iter()
        .find(|(s, _)| *s == stage)
        .map(|(_, r)| r)
        .unwrap_or_default())
}

async fn get_message(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
) -> ApiResult<Json<Message>> {
    require_scope(state, user, pid, scope).await?;
    Ok(Json(view(state, user, pid, scope).await?))
}

async fn set_variant(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
    input: MessageVariantInput,
) -> ApiResult<Json<Message>> {
    let record = current(state, user, pid, scope, input.stage).await?;
    if let Some(next) =
        domain::apply_text(&record, input.variant.into(), &input.text).map_err(invalid)?
    {
        save(state, pid, scope, input.stage, &next, None).await?;
    }
    Ok(Json(view(state, user, pid, scope).await?))
}

async fn set_choice(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
    input: MessageChoiceInput,
) -> ApiResult<Json<Message>> {
    let record = current(state, user, pid, scope, input.stage).await?;
    let next = domain::choose(&record, input.variant.map(usize::from)).map_err(invalid)?;
    let reviewed_price = if next.selected.is_some() {
        product_price(state, user, pid, scope).await?
    } else {
        None
    };
    if next != record || reviewed_price.is_some() {
        save(state, pid, scope, input.stage, &next, reviewed_price).await?;
    }
    Ok(Json(view(state, user, pid, scope).await?))
}

/// «Что мы доносим до клиента · Компания»: the stages, their variants and choices, the status and the count.
#[utoipa::path(get, path = "/api/projects/{id}/implementation/message", tag = "implementation",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Message), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_message(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Message>> {
    get_message(&state, &user, id, Scope::Company).await
}

/// «Применить вариант»: saves the text of one slot (trimmed, 1–240 characters); the stage's choice is kept.
#[utoipa::path(put, path = "/api/projects/{id}/implementation/message/variant", tag = "implementation",
    request_body = MessageVariantInput,
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Message), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_company_message_variant(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<MessageVariantInput>,
) -> ApiResult<Json<Message>> {
    set_variant(&state, &user, id, Scope::Company, input).await
}

/// «Выбрать» / «Снять выбор»: chooses a slot with text for the stage, or clears the choice.
#[utoipa::path(put, path = "/api/projects/{id}/implementation/message/choice", tag = "implementation",
    request_body = MessageChoiceInput,
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Message), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_company_message_choice(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<MessageChoiceInput>,
) -> ApiResult<Json<Message>> {
    set_choice(&state, &user, id, Scope::Company, input).await
}

/// «Что мы доносим до клиента · Продукт/Услуга»: the product's own stages, variants and choices; the offer it
/// needs is one of the product's offers («Gate 0 · Оффер продукта»).
#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/implementation/message", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = Message), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_message(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<Message>> {
    get_message(&state, &user, id, Scope::Product(product_id)).await
}

/// «Применить вариант» for the product's message.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/message/variant", tag = "implementation",
    request_body = MessageVariantInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = Message), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_message_variant(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<MessageVariantInput>,
) -> ApiResult<Json<Message>> {
    set_variant(&state, &user, id, Scope::Product(product_id), input).await
}

/// «Выбрать» / «Снять выбор» for the product's message.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/message/choice", tag = "implementation",
    request_body = MessageChoiceInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = Message), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_message_choice(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<MessageChoiceInput>,
) -> ApiResult<Json<Message>> {
    set_choice(&state, &user, id, Scope::Product(product_id), input).await
}

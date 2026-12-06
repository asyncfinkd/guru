//! Gate 3 «Реализация» · «Что мы доносим до клиента · Компания» (docs/domain/02-gates-3-5.md «Что мы доносим до
//! клиента · Компания»): three stages × three variants, «Выбрать» / «Редактировать», «Выбрано N из 3».

use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use guru_db::implementation_message::Row;
use guru_domain::implementation_message::{
    self as domain, Label, MessageError, OfferLink, Stage, StageRecord, VARIANTS,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::{BlockStatus, require_project};

const COMPANY: &str = "company";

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
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyMessage {
    pub status: BlockStatus,
    pub label: Label,
    /// «Выбрано N из 3».
    pub chosen: u8,
    /// A current company offer exists; otherwise «Источники сообщения» asks for one.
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
) -> ApiResult<Vec<(Stage, StageRecord)>> {
    let rows = guru_db::implementation_message::list(&state.pool, user.id, pid, COMPANY).await?;
    Ok(Stage::ALL
        .into_iter()
        .map(|s| (s, record(rows.iter().find(|r| r.stage == s.key()))))
        .collect())
}

async fn offer_ready(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<bool> {
    let pool = &state.pool;
    let segments = guru_db::segments::list(pool, user.id, pid).await?;
    let filled = |s: &Option<String>| s.as_deref().is_some_and(|v| !v.trim().is_empty());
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

async fn view(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<CompanyMessage> {
    let records = records(state, user, pid).await?;
    let plain: Vec<StageRecord> = records.iter().map(|(_, r)| r.clone()).collect();
    let (status, label) = domain::status(&plain);
    Ok(CompanyMessage {
        status: status.into(),
        label,
        chosen: domain::chosen(&plain) as u8,
        offer_ready: offer_ready(state, user, pid).await?,
        stages: records
            .into_iter()
            .map(|(stage, r)| MessageStageView {
                stage,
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

async fn save(state: &AppState, pid: Uuid, stage: Stage, record: &StageRecord) -> ApiResult<()> {
    let row = Row {
        stage: stage.key().into(),
        variants: record.variants.to_vec(),
        selected: record.selected.map(|s| s as i16),
    };
    guru_db::implementation_message::save(&state.pool, pid, COMPANY, &row).await?;
    Ok(())
}

async fn current(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    stage: Stage,
) -> ApiResult<StageRecord> {
    require_project(state, user, pid).await?;
    Ok(records(state, user, pid)
        .await?
        .into_iter()
        .find(|(s, _)| *s == stage)
        .map(|(_, r)| r)
        .unwrap_or_default())
}

/// «Что мы доносим до клиента · Компания»: the stages, their variants and choices, the status and the count.
#[utoipa::path(get, path = "/api/projects/{id}/implementation/message", tag = "implementation",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyMessage), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_message(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<CompanyMessage>> {
    require_project(&state, &user, id).await?;
    Ok(Json(view(&state, &user, id).await?))
}

/// «Применить вариант»: saves the text of one slot (trimmed, 1–240 characters); the stage's choice is kept.
#[utoipa::path(put, path = "/api/projects/{id}/implementation/message/variant", tag = "implementation",
    request_body = MessageVariantInput,
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyMessage), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_company_message_variant(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<MessageVariantInput>,
) -> ApiResult<Json<CompanyMessage>> {
    let record = current(&state, &user, id, input.stage).await?;
    if let Some(next) =
        domain::apply_text(&record, input.variant.into(), &input.text).map_err(invalid)?
    {
        save(&state, id, input.stage, &next).await?;
    }
    Ok(Json(view(&state, &user, id).await?))
}

/// «Выбрать» / «Снять выбор»: chooses a slot with text for the stage, or clears the choice.
#[utoipa::path(put, path = "/api/projects/{id}/implementation/message/choice", tag = "implementation",
    request_body = MessageChoiceInput,
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyMessage), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_company_message_choice(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<MessageChoiceInput>,
) -> ApiResult<Json<CompanyMessage>> {
    let record = current(&state, &user, id, input.stage).await?;
    let next = domain::choose(&record, input.variant.map(usize::from)).map_err(invalid)?;
    if next != record {
        save(&state, id, input.stage, &next).await?;
    }
    Ok(Json(view(&state, &user, id).await?))
}

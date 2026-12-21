//! An explicitly approved creative and the scoped Gate 0–2 facts used to review it.
use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};
use chrono::{DateTime, Utc};
use guru_domain::implementation_message::Scope;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use utoipa::ToSchema;
use uuid::Uuid;

use super::implementation::require_scope;
use crate::{
    AppState,
    error::{ApiError, ApiResult, ErrorBody},
    extract::CurrentUser,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/implementation/message/creative",
            get(get_company_creative).put(approve_company_creative),
        )
        .route(
            "/projects/{id}/products/{product_id}/implementation/message/creative",
            get(get_product_creative).put(approve_product_creative),
        )
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CreativeMediaKind {
    Photo,
    Video,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreativeContent {
    pub headline: String,
    pub description: String,
    pub call_to_action: String,
    pub media_kind: CreativeMediaKind,
    pub media_url: String,
    pub landing_url: String,
}

impl CreativeContent {
    fn validate(&self) -> ApiResult<()> {
        for (field, text, max) in [
            ("headline", &self.headline, 240),
            ("description", &self.description, 10000),
            ("call_to_action", &self.call_to_action, 240),
        ] {
            if text.trim().is_empty() || text.chars().count() > max {
                return Err(ApiError::validation(
                    field,
                    "Заполните поле в пределах допустимой длины.",
                ));
            }
        }
        for (field, link) in [
            ("media_url", &self.media_url),
            ("landing_url", &self.landing_url),
        ] {
            if !valid_link(link) {
                return Err(ApiError::validation(
                    field,
                    "Укажите действительную HTTP(S)-ссылку.",
                ));
            }
        }
        Ok(())
    }
}

pub(super) fn valid_link(link: &str) -> bool {
    link.len() <= 2000
        && url::Url::parse(link)
            .is_ok_and(|url| matches!(url.scheme(), "http" | "https") && url.host_str().is_some())
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ApprovedCreative {
    pub id: Uuid,
    pub content: CreativeContent,
    pub approved_at: DateTime<Utc>,
    pub stale: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CreativeProposal {
    pub headline: String,
    pub description: String,
    pub call_to_action: String,
    pub landing_url: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CreativeView {
    pub approved: Option<ApprovedCreative>,
    pub source_revision: String,
    pub proposal: CreativeProposal,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreativeApproval {
    pub expected_version: Option<Uuid>,
    pub source_revision: String,
    pub content: CreativeContent,
}

async fn source_facts(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    scope: Scope,
) -> ApiResult<Vec<super::implementation_logic::MessageFact>> {
    use guru_domain::implementation_message_logic::FactId;
    let logic = super::implementation_logic::view(state, user, project, scope).await?;
    let mut facts = logic
        .strategy
        .into_iter()
        .chain(logic.sources)
        .chain(logic.missing)
        .filter(|fact| !matches!(fact.id, FactId::Ltv | FactId::Repeat))
        .collect::<Vec<_>>();
    facts.sort_by_key(|fact| fact.id);
    Ok(facts)
}

fn revision(facts: &[super::implementation_logic::MessageFact]) -> ApiResult<String> {
    let source = serde_json::to_vec(facts).map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(format!("{:x}", Sha256::digest(source)))
}

pub(super) async fn source_revision(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    scope: Scope,
) -> ApiResult<String> {
    revision(&source_facts(state, user, project, scope).await?)
}

fn propose(facts: &[super::implementation_logic::MessageFact]) -> CreativeProposal {
    use guru_domain::implementation_message_logic::{FactId, FactStatus};
    let value = |id| {
        facts
            .iter()
            .find(|f| f.id == id && !matches!(f.status, FactStatus::Missing | FactStatus::Conflict))
            .map(|f| f.value.as_str())
            .unwrap_or_default()
    };
    let headline = guru_domain::implementation_message::excerpt(value(FactId::Offer), 240);
    let description = [value(FactId::Offer), value(FactId::Benefit)]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    CreativeProposal {
        headline,
        description,
        call_to_action: guru_domain::implementation_message::excerpt(value(FactId::Action), 240),
        landing_url: value(FactId::Route).to_owned(),
    }
}

pub(super) async fn view(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    scope: Scope,
) -> ApiResult<CreativeView> {
    require_scope(state, user, project, scope).await?;
    let facts = source_facts(state, user, project, scope).await?;
    let source_revision = revision(&facts)?;
    let proposal = propose(&facts);
    let approved =
        guru_db::implementation_creative::latest(&state.pool, user.id, project, &scope.key())
            .await?
            .map(|row| {
                Ok::<_, ApiError>(ApprovedCreative {
                    id: row.id,
                    content: serde_json::from_value(row.content.0)
                        .map_err(|e| ApiError::Internal(e.to_string()))?,
                    approved_at: row.approved_at,
                    stale: row.source_revision != source_revision,
                })
            })
            .transpose()?;
    Ok(CreativeView {
        approved,
        source_revision,
        proposal,
    })
}

async fn approve(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    scope: Scope,
    input: CreativeApproval,
) -> ApiResult<Json<CreativeView>> {
    require_scope(state, user, project, scope).await?;
    input.content.validate()?;
    let current = source_revision(state, user, project, scope).await?;
    if current != input.source_revision {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    let content =
        serde_json::to_value(input.content).map_err(|e| ApiError::Internal(e.to_string()))?;
    if guru_db::implementation_creative::approve(
        &state.pool,
        project,
        &scope.key(),
        input.expected_version,
        &content,
        &current,
    )
    .await?
    .is_none()
    {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    Ok(Json(view(state, user, project, scope).await?))
}

#[utoipa::path(get, path="/api/projects/{id}/implementation/message/creative", tag="implementation", params(("id"=Uuid, Path)), responses((status=200,body=CreativeView),(status=401,body=ErrorBody),(status=404,body=ErrorBody)))]
pub async fn get_company_creative(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<CreativeView>> {
    Ok(Json(view(&state, &user, id, Scope::Company).await?))
}
#[utoipa::path(put, path="/api/projects/{id}/implementation/message/creative", tag="implementation", params(("id"=Uuid, Path)), request_body=CreativeApproval, responses((status=200,body=CreativeView),(status=401,body=ErrorBody),(status=404,body=ErrorBody),(status=409,body=ErrorBody),(status=422,body=ErrorBody)))]
pub async fn approve_company_creative(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<CreativeApproval>,
) -> ApiResult<Json<CreativeView>> {
    approve(&state, &user, id, Scope::Company, input).await
}
#[utoipa::path(get, path="/api/projects/{id}/products/{product_id}/implementation/message/creative", tag="implementation", params(("id"=Uuid, Path),("product_id"=Uuid, Path)), responses((status=200,body=CreativeView),(status=401,body=ErrorBody),(status=404,body=ErrorBody)))]
pub async fn get_product_creative(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<CreativeView>> {
    Ok(Json(
        view(&state, &user, id, Scope::Product(product)).await?,
    ))
}
#[utoipa::path(put, path="/api/projects/{id}/products/{product_id}/implementation/message/creative", tag="implementation", params(("id"=Uuid, Path),("product_id"=Uuid, Path)), request_body=CreativeApproval, responses((status=200,body=CreativeView),(status=401,body=ErrorBody),(status=404,body=ErrorBody),(status=409,body=ErrorBody),(status=422,body=ErrorBody)))]
pub async fn approve_product_creative(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<CreativeApproval>,
) -> ApiResult<Json<CreativeView>> {
    approve(&state, &user, id, Scope::Product(product), input).await
}

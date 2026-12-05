//! Gate 0 «Текущее состояние маркетинговой системы · Компания»: «Инфраструктура» and «Каналы».
//! Rules: docs/domain/01-gates-0-2.md «Текущее состояние маркетинговой системы · Компания».

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::marketing::{MarketingRow, SaveOutcome};
use guru_domain::gate0::BlockStatus;
pub use guru_domain::marketing::ToolStatus;
use guru_domain::marketing::{self as domain, ChannelEntry, InfraEntry, MarketingError};
use serde::{Deserialize, Serialize};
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
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MarketingSystem {
    pub infra: Vec<InfraItem>,
    pub channels: Vec<ChannelItem>,
    /// 0 when never saved. Send it back in `If-Match`.
    pub version: i64,
    pub updated_at: Option<DateTime<Utc>>,
}

fn entries(r: Option<&MarketingRow>) -> (Vec<InfraEntry>, Vec<ChannelEntry>) {
    r.map(|r| {
        (
            serde_json::from_value(r.infra.clone()).unwrap_or_default(),
            serde_json::from_value(r.channels.clone()).unwrap_or_default(),
        )
    })
    .unwrap_or_default()
}

/// Block status for the Gate 0 overview.
pub(crate) fn status_of(r: Option<&MarketingRow>) -> BlockStatus {
    let (infra, channels) = entries(r);
    domain::status(
        &domain::infra_rows(&infra),
        &domain::channel_rows(&channels),
    )
}

impl From<Option<MarketingRow>> for MarketingSystem {
    fn from(r: Option<MarketingRow>) -> Self {
        let (infra, channels) = entries(r.as_ref());
        MarketingSystem {
            infra: domain::infra_rows(&infra)
                .into_iter()
                .map(|x| InfraItem {
                    key: x.key.map(str::to_owned),
                    name: x.name,
                    hint: x.hint.map(str::to_owned),
                    group: x.group.map(str::to_owned),
                    status: x.status,
                    comment: x.comment,
                })
                .collect(),
            channels: domain::channel_rows(&channels)
                .into_iter()
                .map(|x| ChannelItem {
                    key: x.key.map(str::to_owned),
                    channel: x.channel,
                    platform: x.platform,
                    kind: x.kind,
                    materials: x.materials,
                    status: x.status,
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
pub struct MarketingSystemRequest {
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
    Ok(Json(row.into()))
}

/// Replace «Инфраструктура» and «Каналы». Requires `If-Match: <version>` (0 for the first save).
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
    let to_json =
        |v: serde_json::Result<serde_json::Value>| v.map_err(|e| ApiError::Internal(e.to_string()));
    let infra = to_json(serde_json::to_value(infra))?;
    let channels = to_json(serde_json::to_value(channels))?;
    match guru_db::marketing::save(&state.pool, user.id, project_id, expected, infra, channels)
        .await?
    {
        SaveOutcome::Saved(row) => Ok(Json(Some(row).into())),
        SaveOutcome::VersionMismatch(current) => Err(conflict(MarketingSystem::from(current))),
    }
}

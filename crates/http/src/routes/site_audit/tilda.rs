//! Tilda block codes of «Структура сайта — аудит» (docs/domain/01-gates-0-2.md «Tilda codes»).

use axum::extract::{Path, State};
use axum::routing::put;
use axum::{Json, Router};
use guru_domain::site_audit_tilda as tilda;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{Loaded, SiteAudit, build};
use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new().route("/projects/{id}/site-audit/tilda", put(set_site_tilda_codes))
}

/// The codes of one site block.
#[derive(Debug, Serialize, ToSchema)]
pub struct TildaBlock {
    /// `<card>:<section>`.
    pub block: String,
    /// Saved codes; `None` → the template's codes.
    pub codes: Option<Vec<String>>,
    /// What was typed while a code is invalid («сохранено как черновик»).
    pub draft: Option<Vec<String>>,
    /// The first invalid code of the draft.
    pub invalid: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TildaInput {
    pub block: String,
    /// The rows of «Блоки Tilda» in order, as typed.
    pub rows: Vec<String>,
}

fn list(value: &Option<serde_json::Value>) -> Option<Vec<String>> {
    value
        .as_ref()
        .and_then(|v| serde_json::from_value(v.clone()).ok())
}

impl Loaded {
    pub(super) fn tilda_view(&self) -> Vec<TildaBlock> {
        self.tilda
            .iter()
            .map(|r| {
                let draft = list(&r.draft);
                TildaBlock {
                    block: r.block.clone(),
                    codes: list(&r.codes),
                    invalid: draft.as_deref().and_then(|d| tilda::codes(d).err()),
                    draft,
                }
            })
            .collect()
    }
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/tilda", tag = "analytics",
    params(("id" = Uuid, Path)), request_body = TildaInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_site_tilda_codes(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<TildaInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if !tilda::valid_block(&input.block) {
        return Err(ApiError::validation("block", "Неизвестный блок сайта."));
    }
    if input.rows.len() > tilda::MAX_ROWS
        || input
            .rows
            .iter()
            .any(|r| r.chars().count() > tilda::MAX_CODE)
    {
        return Err(ApiError::validation(
            "rows",
            "Слишком длинный список кодов.",
        ));
    }
    let json =
        |v: &Vec<String>| serde_json::to_value(v).map_err(|e| ApiError::Internal(e.to_string()));
    match tilda::codes(&input.rows) {
        Ok(codes) => {
            guru_db::site_tilda::save_codes(&state.pool, id, &input.block, json(&codes)?).await?
        }
        Err(_) => {
            guru_db::site_tilda::save_draft(&state.pool, id, &input.block, json(&input.rows)?)
                .await?
        }
    }
    Ok(Json(build(&state, &user, id).await?))
}

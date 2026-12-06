//! Gate 3 «Реализация» · company 5A tools (docs/domain/02-gates-3-5.md «Company 5A tools»): the tool cards grouped
//! under «Инструменты реализации», their statuses and the chosen services.

use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use guru_domain::implementation_tools::{self as domain, Group, Stage, Status, Tool, ToolError};
use guru_domain::marketing::channel_rows;
use guru_domain::marketing::infra_rows;
use guru_domain::marketing_view::disabled_tools;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::marketing::entries;
use crate::routes::starting_point::require_project;

const COMPANY: &str = "company";

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/implementation/tools",
            get(get_company_tools),
        )
        .route(
            "/projects/{id}/implementation/tools/service",
            put(set_company_tool_service),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ImplementationToolView {
    pub tool: Tool,
    pub stage: Stage,
    pub status: Status,
    /// «Сервис требует выбора»: the card has a «Сервис» field.
    pub choose_service: bool,
    /// The chosen service; `null` shows the default one.
    pub service: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ImplementationToolGroupView {
    pub group: Group,
    /// The tools Gate 0 did not switch off, in 5A order. A group without tools is not listed.
    pub tools: Vec<ImplementationToolView>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyTools {
    pub groups: Vec<ImplementationToolGroupView>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ToolServiceInput {
    pub tool: Tool,
    /// Trimmed, up to 200 characters; empty or `null` clears the choice.
    pub service: Option<String>,
}

pub(crate) async fn view(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
) -> ApiResult<CompanyTools> {
    let pool = &state.pool;
    let marketing = guru_db::marketing::get(pool, user.id, pid).await?;
    let (infra, channels, platform) = entries(marketing.as_ref());
    let (infra, channels) = (infra_rows(&infra), channel_rows(&channels));
    let disabled = disabled_tools(&infra, &channels);
    let portfolio = domain::portfolio_progress(&platform);
    let stored = guru_db::implementation_tools::list(pool, user.id, pid, COMPANY).await?;
    let groups = domain::GROUPS
        .into_iter()
        .map(|group| ImplementationToolGroupView {
            group,
            tools: domain::TOOLS
                .iter()
                .filter(|d| d.group == group && domain::visible(d.tool, &disabled))
                .map(|d| ImplementationToolView {
                    tool: d.tool,
                    stage: d.stage,
                    // «Статьи / кейсы» follows the Gate 0 «Портфолио / кейсы» page.
                    status: domain::status(d.tool, &channels, portfolio),
                    choose_service: d.choose_service,
                    service: stored
                        .iter()
                        .find(|r| r.tool == d.id)
                        .map(|r| r.service.clone()),
                })
                .collect(),
        })
        .filter(|g| !g.tools.is_empty())
        .collect();
    Ok(CompanyTools { groups })
}

/// Company 5A tools: the groups «… · Инструменты реализации» with their tool cards.
#[utoipa::path(get, path = "/api/projects/{id}/implementation/tools", tag = "implementation",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_tools(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<CompanyTools>> {
    require_project(&state, &user, id).await?;
    Ok(Json(view(&state, &user, id).await?))
}

/// «Сервис» of a tool whose service «требует выбора» (PR-публикации, Письма о брошенной корзине, Программа
/// лояльности).
#[utoipa::path(put, path = "/api/projects/{id}/implementation/tools/service", tag = "implementation",
    request_body = ToolServiceInput,
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_company_tool_service(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ToolServiceInput>,
) -> ApiResult<Json<CompanyTools>> {
    require_project(&state, &user, id).await?;
    let service = domain::service(input.tool, input.service.as_deref()).map_err(|e| match e {
        ToolError::FixedService => ApiError::validation("tool", e.to_string()),
        ToolError::Text(_) => ApiError::validation("service", e.to_string()),
    })?;
    guru_db::implementation_tools::set_service(
        &state.pool,
        id,
        COMPANY,
        domain::def_of(input.tool).id,
        service.as_deref(),
    )
    .await?;
    Ok(Json(view(&state, &user, id).await?))
}

//! Gate 4 «Оценка и оптимизация» · tool catalogue (docs/domain/02-gates-3-5.md «Tool catalogue»): the company and
//! product tool groups with their import states, without the tools Gate 0 switched off.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use guru_domain::evaluation_tools::{
    self as domain, Category, ImportStatus, Platform, Scope, Tool,
};
use guru_domain::marketing::{channel_rows, infra_rows};
use guru_domain::marketing_view::disabled_tools;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::marketing::entries;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new().route("/projects/{id}/evaluation/tools", get(get_evaluation_tools))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvaluationToolView {
    pub tool: Tool,
    /// «Не загружено» / «Загружено»; `null` for «Поиск».
    pub status: Option<ImportStatus>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvaluationCategoryView {
    pub category: Category,
    /// The «Яндекс Директ» placements (Поиск, РСЯ), shown first inside one «Яндекс Директ» disclosure.
    pub direct: Vec<EvaluationToolView>,
    pub tools: Vec<EvaluationToolView>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvaluationPlatformView {
    pub platform: Platform,
    pub categories: Vec<EvaluationCategoryView>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvaluationCatalog {
    /// Platform groups in live order; a platform without visible tools is not listed.
    pub groups: Vec<EvaluationPlatformView>,
    /// Yandex tools shown on their own after the groups (Метрика; company: Яндекс Бизнес, Сбор отзывов).
    pub separate: Vec<EvaluationToolView>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvaluationTools {
    pub company: EvaluationCatalog,
    /// The same for the selected product (no company 5A tools).
    pub product: EvaluationCatalog,
}

fn tool_view(tool: Tool) -> EvaluationToolView {
    EvaluationToolView {
        tool,
        status: domain::import_status(tool),
    }
}

fn catalog_view(c: domain::Catalog) -> EvaluationCatalog {
    let tools = |ts: Vec<Tool>| ts.into_iter().map(tool_view).collect();
    EvaluationCatalog {
        groups: c
            .groups
            .into_iter()
            .map(|g| EvaluationPlatformView {
                platform: g.platform,
                categories: g
                    .categories
                    .into_iter()
                    .map(|c| EvaluationCategoryView {
                        category: c.category,
                        direct: tools(c.direct),
                        tools: tools(c.tools),
                    })
                    .collect(),
            })
            .collect(),
        separate: tools(c.separate),
    }
}

/// Gate 4 tool groups of the company and of a product.
#[utoipa::path(get, path = "/api/projects/{id}/evaluation/tools", tag = "evaluation",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = EvaluationTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_evaluation_tools(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<EvaluationTools>> {
    require_project(&state, &user, id).await?;
    let marketing = guru_db::marketing::get(&state.pool, user.id, id).await?;
    let (infra, channels, _) = entries(marketing.as_ref());
    let disabled = disabled_tools(&infra_rows(&infra), &channel_rows(&channels));
    Ok(Json(EvaluationTools {
        company: catalog_view(domain::catalog(Scope::Company, &disabled)),
        product: catalog_view(domain::catalog(Scope::Product, &disabled)),
    }))
}

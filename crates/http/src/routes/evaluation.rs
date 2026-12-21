//! Gate 4 «Оценка и оптимизация» · tool catalogue (docs/domain/02-gates-3-5.md «Tool catalogue»): the company and
//! product tool groups with their import states, without the tools Gate 0 switched off; and what the active tool's
//! card shows (02 «Active tool»): the nine «Аналитические разделы» with their statuses, the finance checks and the
//! Gate 3 company 5A sources.

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use std::collections::BTreeSet;

use guru_domain::evaluation_card::{self as card, Block, Facts, FinanceCheck};
use guru_domain::evaluation_tools::{
    self as domain, Category, ImportStatus, Platform, Scope, Tool,
};
use guru_domain::implementation_tools::Tool as Gate3Tool;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::evaluation_data::{EvaluationScopeQuery, Scoped};
use crate::routes::starting_point::{BlockStatus, require_project};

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
    /// The first visible tool in catalogue order: active when neither the saved choice nor «Поиск» is available.
    pub first_tool: Option<Tool>,
    /// «Аналитические разделы» of the active card, 0 … 8.
    pub blocks: Vec<EvaluationBlockView>,
    /// The lines under «5. Финансовая оценка».
    pub finance_checks: Vec<EvaluationFinanceCheckView>,
    /// «<название> · <сервис> · источник Gate3» lines (company 5A tools only).
    pub gate3_sources: Vec<EvaluationGate3Source>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvaluationBlockView {
    pub block: Block,
    pub status: BlockStatus,
    /// Counted in the sidebar (all but Реестр, Сравнение and Финальное решение).
    pub counted: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvaluationFinanceCheckView {
    pub check: FinanceCheck,
    pub status: BlockStatus,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvaluationGate3Source {
    pub tool: Tool,
    pub source: Gate3Tool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvaluationTools {
    pub company: EvaluationCatalog,
    /// The same for the selected product (no company 5A tools).
    pub product: EvaluationCatalog,
}

fn catalog_view(
    scope: Scope,
    disabled: &BTreeSet<String>,
    facts: &Facts,
    loaded: &BTreeSet<Tool>,
) -> EvaluationCatalog {
    let c = domain::catalog(scope, disabled);
    let tool_view = |tool: Tool| EvaluationToolView {
        tool,
        status: domain::import_status(tool, loaded.contains(&tool)),
    };
    let gate3_sources = domain::TOOLS
        .iter()
        .filter(|d| domain::visible(d.tool, disabled))
        .filter_map(|d| {
            card::gate3_source(scope, d.tool).map(|source| EvaluationGate3Source {
                tool: d.tool,
                source,
            })
        })
        .collect();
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
        first_tool: card::first_tool(scope, disabled),
        blocks: card::BLOCKS
            .iter()
            .map(|&block| EvaluationBlockView {
                block,
                status: card::status(block, facts).into(),
                counted: card::counted(block),
            })
            .collect(),
        finance_checks: card::finance_checks(facts)
            .into_iter()
            .map(|(status, check)| EvaluationFinanceCheckView {
                check,
                status: status.into(),
            })
            .collect(),
        gate3_sources,
    }
}

/// Gate 4 tool groups of the company and of a product, with what their active tool's card shows.
#[utoipa::path(get, path = "/api/projects/{id}/evaluation/tools", tag = "evaluation",
    params(("id" = Uuid, Path), EvaluationScopeQuery),
    responses((status = 200, body = EvaluationTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_evaluation_tools(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<EvaluationScopeQuery>,
) -> ApiResult<Json<EvaluationTools>> {
    require_project(&state, &user, id).await?;
    let disabled = super::marketing::disabled_for_project(&state, &user, id).await?;
    let data = guru_db::evaluation::load(&state.pool, user.id, id).await?;
    let state_of = |product: Option<Uuid>| {
        let scoped = Scoped::active(&data, product, &disabled);
        (scoped.facts(), scoped.loaded_tools())
    };
    let (company_facts, company_loaded) = state_of(None);
    // Without a selected product the product card shows the empty state.
    let (product_facts, mut product_loaded) = match q.product_id {
        Some(p) => state_of(Some(p)),
        None => (Facts::default(), BTreeSet::new()),
    };
    if let Some(product) = q.product_id
        && product_loaded.contains(&Tool::YandexMetrika)
    {
        let landings = super::evaluation_data::metrika_landings(
            &state,
            &user,
            id,
            Some(product),
            &data,
            false,
        )
        .await?;
        if !super::evaluation_data::product_metrika_loaded(&data, product, &landings) {
            product_loaded.remove(&Tool::YandexMetrika);
        }
    }
    Ok(Json(EvaluationTools {
        company: catalog_view(Scope::Company, &disabled, &company_facts, &company_loaded),
        product: catalog_view(Scope::Product, &disabled, &product_facts, &product_loaded),
    }))
}

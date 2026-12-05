//! Gate 0 «Продукт/Услуга» selector: the category and product the user last chose in this project.
//! Rules: docs/domain/01-gates-0-2.md «Продукт/Услуга».

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use guru_db::product_selection::SelectionRow;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/product-selection",
        get(get_product_selection).put(save_product_selection),
    )
}

/// Nothing chosen = all empty. A deleted category or product comes back as `null`.
#[derive(Debug, Default, Serialize, Deserialize, ToSchema)]
pub struct ProductSelection {
    pub category_id: Option<Uuid>,
    /// «Без категории» is chosen (then `category_id` is `null`).
    #[serde(default)]
    pub uncategorized: bool,
    pub product_id: Option<Uuid>,
}

impl From<SelectionRow> for ProductSelection {
    fn from(r: SelectionRow) -> Self {
        ProductSelection {
            category_id: r.category_id,
            uncategorized: r.uncategorized,
            product_id: r.product_id,
        }
    }
}

#[utoipa::path(get, path = "/api/projects/{id}/product-selection", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = ProductSelection), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_selection(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<ProductSelection>> {
    require_project(&state, &user, project_id).await?;
    let row = guru_db::product_selection::get(&state.pool, user.id, project_id).await?;
    Ok(Json(row.map(Into::into).unwrap_or_default()))
}

/// Remember the choice (last write wins: a view preference, not shared data). 422 when the category or product
/// is not this project's, or a category is sent with `uncategorized`.
#[utoipa::path(put, path = "/api/projects/{id}/product-selection", tag = "starting-point",
    request_body = ProductSelection, params(("id" = Uuid, Path)),
    responses((status = 200, body = ProductSelection), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn save_product_selection(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(req): Json<ProductSelection>,
) -> ApiResult<Json<ProductSelection>> {
    require_project(&state, &user, project_id).await?;
    let pool = &state.pool;
    if let Some(id) = req.category_id {
        if req.uncategorized {
            return Err(ApiError::validation(
                "category_id",
                "Выберите категорию или «Без категории».",
            ));
        }
        let categories = guru_db::catalog::list_categories(pool, user.id, project_id).await?;
        if !categories.iter().any(|c| c.id == id) {
            return Err(ApiError::validation("category_id", "Категория не найдена."));
        }
    }
    if let Some(id) = req.product_id
        && !guru_db::product_strategy::product_exists(pool, user.id, project_id, id).await?
    {
        return Err(ApiError::validation("product_id", "Продукт не найден."));
    }
    let row = SelectionRow {
        category_id: req.category_id,
        uncategorized: req.uncategorized,
        product_id: req.product_id,
    };
    guru_db::product_selection::save(pool, user.id, project_id, &row)
        .await?
        .map(|r| Json(r.into()))
        .ok_or(ApiError::NotFound)
}

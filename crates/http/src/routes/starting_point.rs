//! Gate 0 (Starting point): project passport and product catalog.
//! Rules: docs/domain/01-gates-0-2.md «Passport and catalog rules».

use std::collections::BTreeSet;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, patch};
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::catalog::{CategoryRow, ProductRow, ProductValues, UpdateOutcome};
use guru_db::profiles::{ProfileRow, ProfileValues, SaveOutcome};
use guru_domain::catalog;
use guru_domain::profile::{self, ProfileErrorKind, ProfileInput};
use guru_domain::text::TextError;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/profile", get(get_profile).put(save_profile))
        .route("/projects/{id}/catalog", get(get_catalog))
        .route(
            "/projects/{id}/categories",
            axum::routing::post(create_category),
        )
        .route(
            "/projects/{id}/categories/{category_id}",
            patch(rename_category).delete(delete_category),
        )
        .route(
            "/projects/{id}/products",
            axum::routing::post(create_product),
        )
        .route(
            "/projects/{id}/products/{product_id}",
            patch(update_product).delete(delete_product),
        )
}

// ---------- errors ----------

fn text_error(field: &'static str, e: TextError) -> ApiError {
    let message = match e {
        TextError::Empty => "Заполните поле.".to_owned(),
        TextError::TooLong(n) => format!("Не длиннее {n} символов."),
        TextError::InvalidUrl => "Некорректная ссылка. Пример: https://example.ru".to_owned(),
    };
    ApiError::validation(field, message)
}

fn profile_error(e: profile::ProfileError) -> ApiError {
    match e.kind {
        ProfileErrorKind::Text(t) => text_error(e.field, t),
        ProfileErrorKind::InvalidMoney => ApiError::validation(
            e.field,
            "Сумма в рублях: не меньше 0, не больше двух знаков после запятой.",
        ),
        ProfileErrorKind::UnknownTimezone => {
            ApiError::validation(e.field, "Неизвестный часовой пояс.")
        }
    }
}

fn conflict<T: Serialize>(current: T) -> ApiError {
    match serde_json::to_value(current) {
        Ok(v) => ApiError::Conflict(v),
        Err(e) => ApiError::Internal(e.to_string()),
    }
}

async fn require_project(state: &AppState, user: &CurrentUser, project_id: Uuid) -> ApiResult<()> {
    guru_db::projects::get_for_user(&state.pool, user.id, project_id)
        .await?
        .map(|_| ())
        .ok_or(ApiError::NotFound)
}

// ---------- passport ----------

#[derive(Debug, Serialize, ToSchema)]
pub struct ProjectProfile {
    pub description: Option<String>,
    pub niche: Option<String>,
    pub website: Option<String>,
    pub what_we_sell: Option<String>,
    pub geography: Option<String>,
    pub owner: Option<String>,
    /// Rubles, decimal string with up to 2 decimals.
    pub average_check: Option<Decimal>,
    pub start_date: Option<NaiveDate>,
    /// IANA time zone.
    pub timezone: String,
    /// 0 when the passport was never saved. Send it back in `If-Match`.
    pub version: i64,
    pub updated_at: Option<DateTime<Utc>>,
}

impl From<ProfileRow> for ProjectProfile {
    fn from(r: ProfileRow) -> Self {
        ProjectProfile {
            description: r.description,
            niche: r.niche,
            website: r.website,
            what_we_sell: r.what_we_sell,
            geography: r.geography,
            owner: r.owner,
            average_check: r.average_check,
            start_date: r.start_date,
            timezone: r.timezone,
            version: r.version,
            updated_at: Some(r.updated_at),
        }
    }
}

fn empty_profile() -> ProjectProfile {
    let d = profile::Profile::default();
    ProjectProfile {
        description: None,
        niche: None,
        website: None,
        what_we_sell: None,
        geography: None,
        owner: None,
        average_check: None,
        start_date: None,
        timezone: d.timezone,
        version: 0,
        updated_at: None,
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SaveProfileRequest {
    pub description: Option<String>,
    pub niche: Option<String>,
    pub website: Option<String>,
    pub what_we_sell: Option<String>,
    pub geography: Option<String>,
    pub owner: Option<String>,
    /// Rubles as a decimal string, e.g. "1500.50".
    pub average_check: Option<Decimal>,
    pub start_date: Option<NaiveDate>,
    pub timezone: Option<String>,
}

#[utoipa::path(get, path = "/api/projects/{id}/profile", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = ProjectProfile), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_profile(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<ProjectProfile>> {
    require_project(&state, &user, project_id).await?;
    let row = guru_db::profiles::get(&state.pool, user.id, project_id).await?;
    Ok(Json(row.map_or_else(empty_profile, ProjectProfile::from)))
}

/// Replace the passport. Requires `If-Match: <version>` (0 for the first save); 409 returns the current one.
#[utoipa::path(put, path = "/api/projects/{id}/profile", tag = "starting-point", request_body = SaveProfileRequest,
    params(("id" = Uuid, Path), ("If-Match" = String, Header, description = "Current passport version (0 if never saved)")),
    responses((status = 200, body = ProjectProfile), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn save_profile(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
    Json(req): Json<SaveProfileRequest>,
) -> ApiResult<Json<ProjectProfile>> {
    let expected = if_match_version(&headers)?;
    require_project(&state, &user, project_id).await?;
    let p = profile::validate(ProfileInput {
        description: req.description,
        niche: req.niche,
        website: req.website,
        what_we_sell: req.what_we_sell,
        geography: req.geography,
        owner: req.owner,
        average_check: req.average_check,
        start_date: req.start_date,
        timezone: req.timezone,
    })
    .map_err(profile_error)?;
    let values = ProfileValues {
        description: p.description.as_deref(),
        niche: p.niche.as_deref(),
        website: p.website.as_deref(),
        what_we_sell: p.what_we_sell.as_deref(),
        geography: p.geography.as_deref(),
        owner: p.owner.as_deref(),
        average_check: p.average_check,
        start_date: p.start_date,
        timezone: &p.timezone,
    };
    match guru_db::profiles::save(&state.pool, user.id, project_id, expected, values).await? {
        SaveOutcome::Saved(row) => Ok(Json(row.into())),
        SaveOutcome::VersionMismatch(current) => Err(conflict(
            current.map_or_else(empty_profile, ProjectProfile::from),
        )),
    }
}

// ---------- catalog ----------

#[derive(Debug, Serialize, ToSchema)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<CategoryRow> for Category {
    fn from(r: CategoryRow) -> Self {
        Category {
            id: r.id,
            name: r.name,
            version: r.version,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub url: Option<String>,
    pub primary_category_id: Option<Uuid>,
    /// Never contains the primary category.
    pub additional_category_ids: Vec<Uuid>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ProductRow> for Product {
    fn from(r: ProductRow) -> Self {
        Product {
            id: r.id,
            name: r.name,
            url: r.url,
            primary_category_id: r.primary_category_id,
            additional_category_ids: r.additional_category_ids,
            version: r.version,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Catalog {
    pub categories: Vec<Category>,
    pub products: Vec<Product>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CategoryRequest {
    pub name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductRequest {
    pub name: String,
    pub url: Option<String>,
    pub primary_category_id: Option<Uuid>,
    #[serde(default)]
    pub additional_category_ids: Vec<Uuid>,
}

fn unique_name(e: sqlx::Error, constraint: &str, message: &str) -> ApiError {
    if guru_db::is_unique_violation(&e, constraint) {
        ApiError::validation("name", message)
    } else {
        e.into()
    }
}

/// Categories and products of the project, in creation order.
#[utoipa::path(get, path = "/api/projects/{id}/catalog", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = Catalog), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_catalog(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<Catalog>> {
    require_project(&state, &user, project_id).await?;
    let categories = guru_db::catalog::list_categories(&state.pool, user.id, project_id).await?;
    let products = guru_db::catalog::list_products(&state.pool, user.id, project_id).await?;
    Ok(Json(Catalog {
        categories: categories.into_iter().map(Category::from).collect(),
        products: products.into_iter().map(Product::from).collect(),
    }))
}

#[utoipa::path(post, path = "/api/projects/{id}/categories", tag = "starting-point", params(("id" = Uuid, Path)),
    request_body = CategoryRequest,
    responses((status = 201, body = Category), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn create_category(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(req): Json<CategoryRequest>,
) -> ApiResult<(StatusCode, Json<Category>)> {
    let name = catalog::normalize_name(&req.name).map_err(|e| text_error("name", e))?;
    let row = guru_db::catalog::create_category(&state.pool, user.id, project_id, &name)
        .await
        .map_err(|e| {
            unique_name(
                e,
                guru_db::catalog::CATEGORY_NAME_UNIQUE,
                "Категория с таким названием уже есть.",
            )
        })?
        .ok_or(ApiError::NotFound)?;
    Ok((StatusCode::CREATED, Json(row.into())))
}

#[utoipa::path(patch, path = "/api/projects/{id}/categories/{category_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("category_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current category version")),
    request_body = CategoryRequest,
    responses((status = 200, body = Category), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn rename_category(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, category_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<CategoryRequest>,
) -> ApiResult<Json<Category>> {
    let expected = if_match_version(&headers)?;
    let name = catalog::normalize_name(&req.name).map_err(|e| text_error("name", e))?;
    let outcome = guru_db::catalog::rename_category(
        &state.pool,
        user.id,
        project_id,
        category_id,
        expected,
        &name,
    )
    .await
    .map_err(|e| {
        unique_name(
            e,
            guru_db::catalog::CATEGORY_NAME_UNIQUE,
            "Категория с таким названием уже есть.",
        )
    })?;
    match outcome {
        UpdateOutcome::Updated(row) => Ok(Json(row.into())),
        UpdateOutcome::VersionMismatch(current) => Err(conflict(Category::from(current))),
        UpdateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

/// Delete a category; products keep their other categories.
#[utoipa::path(delete, path = "/api/projects/{id}/categories/{category_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("category_id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
pub async fn delete_category(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, category_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    if guru_db::catalog::delete_category(&state.pool, user.id, project_id, category_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

struct ValidProduct {
    name: String,
    url: Option<String>,
    links: catalog::CategoryLinks,
}

async fn validate_product(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    req: ProductRequest,
) -> ApiResult<ValidProduct> {
    let name = catalog::normalize_name(&req.name).map_err(|e| text_error("name", e))?;
    let url =
        guru_domain::text::optional_url(req.url.as_deref()).map_err(|e| text_error("url", e))?;
    let project_categories: BTreeSet<Uuid> =
        guru_db::catalog::list_categories(&state.pool, user.id, project_id)
            .await?
            .into_iter()
            .map(|c| c.id)
            .collect();
    let links = catalog::category_links(
        req.primary_category_id,
        &req.additional_category_ids,
        &project_categories,
    )
    .map_err(|_| ApiError::validation("categories", "Категория не найдена в этом проекте."))?;
    Ok(ValidProduct { name, url, links })
}

#[utoipa::path(post, path = "/api/projects/{id}/products", tag = "starting-point", params(("id" = Uuid, Path)),
    request_body = ProductRequest,
    responses((status = 201, body = Product), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn create_product(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(req): Json<ProductRequest>,
) -> ApiResult<(StatusCode, Json<Product>)> {
    require_project(&state, &user, project_id).await?;
    let v = validate_product(&state, &user, project_id, req).await?;
    let row = guru_db::catalog::create_product(
        &state.pool,
        user.id,
        project_id,
        ProductValues {
            name: &v.name,
            url: v.url.as_deref(),
            primary_category_id: v.links.primary,
            additional_category_ids: &v.links.additional,
        },
    )
    .await
    .map_err(|e| {
        unique_name(
            e,
            guru_db::catalog::PRODUCT_NAME_UNIQUE,
            "Продукт с таким названием уже есть.",
        )
    })?
    .ok_or(ApiError::NotFound)?;
    Ok((StatusCode::CREATED, Json(row.into())))
}

/// Replace a product's name, URL and categories.
#[utoipa::path(patch, path = "/api/projects/{id}/products/{product_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current product version")),
    request_body = ProductRequest,
    responses((status = 200, body = Product), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn update_product(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<ProductRequest>,
) -> ApiResult<Json<Product>> {
    let expected = if_match_version(&headers)?;
    require_project(&state, &user, project_id).await?;
    let v = validate_product(&state, &user, project_id, req).await?;
    let outcome = guru_db::catalog::update_product(
        &state.pool,
        user.id,
        project_id,
        product_id,
        expected,
        ProductValues {
            name: &v.name,
            url: v.url.as_deref(),
            primary_category_id: v.links.primary,
            additional_category_ids: &v.links.additional,
        },
    )
    .await
    .map_err(|e| {
        unique_name(
            e,
            guru_db::catalog::PRODUCT_NAME_UNIQUE,
            "Продукт с таким названием уже есть.",
        )
    })?;
    match outcome {
        UpdateOutcome::Updated(row) => Ok(Json(row.into())),
        UpdateOutcome::VersionMismatch(current) => Err(conflict(Product::from(current))),
        UpdateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

#[utoipa::path(delete, path = "/api/projects/{id}/products/{product_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
pub async fn delete_product(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    if guru_db::catalog::delete_product(&state.pool, user.id, project_id, product_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

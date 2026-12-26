//! Project passport, product catalog and Gate 0 (Starting point) block statuses.
//! Rules: docs/domain/01-gates-0-2.md «Project passport», «Block statuses and gate progress», «Passport and catalog rules».

use std::collections::BTreeSet;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, patch};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::catalog::{CategoryRow, ProductRow, ProductValues, UpdateOutcome};
use guru_db::profiles::{ProfileRow, ProfileValues, SaveOutcome};
use guru_domain::catalog;
use guru_domain::gate0;
use guru_domain::profile::{self, ProfileErrorKind, ProfileInput};
use guru_domain::text::TextError;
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
        .route("/projects/{id}/starting-point/status", get(get_status))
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

pub(crate) fn text_error(field: &'static str, e: TextError) -> ApiError {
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
        ProfileErrorKind::UnknownTimezone => {
            ApiError::validation(e.field, "Неизвестный часовой пояс.")
        }
    }
}

pub(crate) fn conflict<T: Serialize>(current: T) -> ApiError {
    match serde_json::to_value(current) {
        Ok(v) => ApiError::Conflict(v),
        Err(e) => ApiError::Internal(e.to_string()),
    }
}

pub(crate) async fn require_project(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
) -> ApiResult<()> {
    guru_db::projects::get_for_user(&state.pool, user.id, project_id)
        .await?
        .map(|_| ())
        .ok_or(ApiError::NotFound)
}

// ---------- passport ----------

/// «Компания» facts of the passport. The project name lives on the project itself.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProjectProfile {
    /// «Сфера деятельности».
    pub niche: Option<String>,
    pub website: Option<String>,
    pub geography: Option<String>,
    /// «Краткое описание деятельности».
    pub description: Option<String>,
    /// IANA time zone; not shown in the passport, used by the calendar.
    pub timezone: String,
    /// 0 when the passport was never saved. Send it back in `If-Match`.
    pub version: i64,
    pub updated_at: Option<DateTime<Utc>>,
}

impl From<ProfileRow> for ProjectProfile {
    fn from(r: ProfileRow) -> Self {
        ProjectProfile {
            niche: r.niche,
            website: r.website,
            geography: r.geography,
            description: r.description,
            timezone: r.timezone,
            version: r.version,
            updated_at: Some(r.updated_at),
        }
    }
}

fn empty_profile() -> ProjectProfile {
    ProjectProfile {
        niche: None,
        website: None,
        geography: None,
        description: None,
        timezone: profile::Profile::default().timezone,
        version: 0,
        updated_at: None,
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SaveProfileRequest {
    pub niche: Option<String>,
    pub website: Option<String>,
    pub geography: Option<String>,
    pub description: Option<String>,
    /// Omitted: Europe/Moscow.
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
        niche: req.niche,
        website: req.website,
        geography: req.geography,
        description: req.description,
        timezone: req.timezone,
    })
    .map_err(profile_error)?;
    let values = ProfileValues {
        niche: p.niche.as_deref(),
        website: p.website.as_deref(),
        geography: p.geography.as_deref(),
        description: p.description.as_deref(),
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

/// «Тип продукта или услуги».
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Continuum {
    PureProduct,
    ProductWithService,
    Hybrid,
    ServiceWithProduct,
    PureService,
}

impl From<catalog::Continuum> for Continuum {
    fn from(c: catalog::Continuum) -> Self {
        match c {
            catalog::Continuum::PureProduct => Continuum::PureProduct,
            catalog::Continuum::ProductWithService => Continuum::ProductWithService,
            catalog::Continuum::Hybrid => Continuum::Hybrid,
            catalog::Continuum::ServiceWithProduct => Continuum::ServiceWithProduct,
            catalog::Continuum::PureService => Continuum::PureService,
        }
    }
}

impl From<Continuum> for catalog::Continuum {
    fn from(c: Continuum) -> Self {
        match c {
            Continuum::PureProduct => catalog::Continuum::PureProduct,
            Continuum::ProductWithService => catalog::Continuum::ProductWithService,
            Continuum::Hybrid => catalog::Continuum::Hybrid,
            Continuum::ServiceWithProduct => catalog::Continuum::ServiceWithProduct,
            Continuum::PureService => catalog::Continuum::PureService,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    /// `null`: «Не указан».
    pub continuum: Option<Continuum>,
    /// «Фактическое описание».
    pub description: Option<String>,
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
            continuum: r
                .continuum
                .as_deref()
                .and_then(catalog::Continuum::from_key)
                .map(Continuum::from),
            description: r.description,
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
    pub continuum: Option<Continuum>,
    pub description: Option<String>,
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
    continuum: Option<&'static str>,
    description: Option<String>,
    links: catalog::CategoryLinks,
}

async fn validate_product(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    req: ProductRequest,
) -> ApiResult<ValidProduct> {
    let name = catalog::normalize_name(&req.name).map_err(|e| text_error("name", e))?;
    let description = catalog::product_description(req.description.as_deref())
        .map_err(|e| text_error("description", e))?;
    let continuum = req.continuum.map(|c| catalog::Continuum::from(c).key());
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
    Ok(ValidProduct {
        name,
        continuum,
        description,
        links,
    })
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
            continuum: v.continuum,
            description: v.description.as_deref(),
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

/// Replace a product's name, type, description and categories.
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
            continuum: v.continuum,
            description: v.description.as_deref(),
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

// ---------- Gate 0 status ----------

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum BlockStatus {
    NotStarted,
    InProgress,
    Ready,
    Problem,
    NotRequired,
}

impl From<gate0::BlockStatus> for BlockStatus {
    fn from(s: gate0::BlockStatus) -> Self {
        match s {
            gate0::BlockStatus::NotStarted => BlockStatus::NotStarted,
            gate0::BlockStatus::InProgress => BlockStatus::InProgress,
            gate0::BlockStatus::Ready => BlockStatus::Ready,
            gate0::BlockStatus::Problem => BlockStatus::Problem,
            gate0::BlockStatus::NotRequired => BlockStatus::NotRequired,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GateBlock {
    /// Block key, e.g. `basic-info`, `project-goal`, `product`.
    pub key: String,
    /// `company` or `product`.
    pub scope: String,
    pub status: BlockStatus,
    /// Counts towards the gate progress (the USP block does not).
    pub counted: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductBlockStatus {
    pub product_id: Uuid,
    /// Status of the «Продукт, сегмент и задача клиента» block for this product.
    pub status: BlockStatus,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct StartingPointStatus {
    /// Blocks in display order. The `product` block is for the selected product (none selected: not started).
    pub blocks: Vec<GateBlock>,
    pub products: Vec<ProductBlockStatus>,
    /// 0–100.
    pub progress: u8,
}

impl StartingPointStatus {
    pub(crate) fn blocks_for(
        &self,
        selected: Option<Uuid>,
    ) -> Vec<(gate0::Block, gate0::BlockStatus)> {
        let product_status = selected
            .and_then(|id| {
                self.products
                    .iter()
                    .find(|product| product.product_id == id)
            })
            .map_or(BlockStatus::NotStarted, |product| product.status);
        gate0::Block::ALL
            .into_iter()
            .map(|block| {
                let status = if block == gate0::Block::Product {
                    product_status
                } else {
                    self.blocks
                        .iter()
                        .find(|entry| entry.key == block.key())
                        .map_or(BlockStatus::NotStarted, |entry| entry.status)
                };
                (block, super::gates::domain_status(status))
            })
            .collect()
    }
}

/// Gate 0 block statuses and progress, computed on the server.
#[utoipa::path(get, path = "/api/projects/{id}/starting-point/status", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = StartingPointStatus), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_status(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<StartingPointStatus>> {
    let mut result = status(&state, &user, project_id).await?;
    let selected = guru_db::product_selection::get(&state.pool, user.id, project_id)
        .await?
        .and_then(|selection| selection.product_id);
    let statuses = result.blocks_for(selected);
    result.progress = gate0::progress(&statuses);
    for (entry, (_, status)) in result.blocks.iter_mut().zip(statuses) {
        entry.status = status.into();
    }
    Ok(Json(result))
}

/// Gate 0 statuses (also read by the sidebar gate list).
pub(crate) async fn status(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
) -> ApiResult<StartingPointStatus> {
    let project = guru_db::projects::get_for_user(&state.pool, user.id, project_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    let profile = guru_db::profiles::get(&state.pool, user.id, project_id).await?;
    let products = guru_db::catalog::list_products(&state.pool, user.id, project_id).await?;
    let has = |v: Option<&String>| v.is_some_and(|s| !s.trim().is_empty());
    let facts = gate0::BasicFacts {
        name: !project.name.trim().is_empty(),
        niche: has(profile.as_ref().and_then(|p| p.niche.as_ref())),
        website: has(profile.as_ref().and_then(|p| p.website.as_ref())),
        geography: has(profile.as_ref().and_then(|p| p.geography.as_ref())),
    };
    let goals = guru_db::goals::list(&state.pool, user.id, project_id).await?;
    let goal_fields: Vec<(guru_domain::goal::GoalFields, bool)> = goals
        .iter()
        .filter(|g| g.archived_at.is_none())
        .map(|g| (crate::routes::goals::fields_of(g), g.is_primary))
        .collect();
    let active: Vec<guru_domain::goal::ActiveGoal<'_>> = goal_fields
        .iter()
        .map(|(fields, is_primary)| guru_domain::goal::ActiveGoal {
            fields,
            is_primary: *is_primary,
        })
        .collect();
    let brand_purpose = guru_db::brand::get(&state.pool, user.id, project_id).await?;
    let positioning = guru_db::positioning::get(&state.pool, user.id, project_id).await?;
    let usp = guru_db::usp::current(&state.pool, user.id, project_id).await?;
    let active_segments: Vec<guru_db::segments::SegmentRow> =
        guru_db::segments::list(&state.pool, user.id, project_id)
            .await?
            .into_iter()
            .filter(|s| s.archived_at.is_none())
            .collect();
    let segments: Vec<guru_domain::segment::SegmentFields> = active_segments
        .iter()
        .map(crate::routes::segments::fields_of)
        .collect();
    let active_segment_ids: std::collections::HashSet<Uuid> =
        active_segments.iter().map(|s| s.id).collect();
    let offers: Vec<guru_domain::offer::Offer> =
        guru_db::offers::list(&state.pool, user.id, project_id)
            .await?
            .iter()
            .map(crate::routes::offers::domain_of)
            .collect();
    let computed = gate0::Computed {
        project_goal: guru_domain::goal::status(&active),
        brand_purpose: guru_domain::brand::status(&crate::routes::brand::domain_of(
            brand_purpose.as_ref(),
        )),
        segmentation: guru_domain::segment::status(&segments),
        positioning: guru_domain::positioning::status(&crate::routes::positioning::domain_of(
            positioning.as_ref(),
        )),
        usp: guru_domain::usp::status(&crate::routes::usp::domain_of(usp.as_ref())),
        offer: guru_domain::offer::status(&offers, &active_segment_ids),
        keyword_foundation: guru_domain::keyword::status(&crate::routes::keywords::phrases_of(
            &guru_db::keywords::list(&state.pool, user.id, project_id, None).await?,
        )),
        marketing_system: crate::routes::marketing::status_of(
            guru_db::marketing::get(&state.pool, user.id, project_id)
                .await?
                .as_ref(),
            profile.as_ref().and_then(|p| p.website.as_deref()),
            &guru_db::catalog::list_categories(&state.pool, user.id, project_id)
                .await?
                .iter()
                .map(|c| c.id)
                .collect::<Vec<_>>(),
            &products.iter().map(|p| p.id).collect::<Vec<_>>(),
        ),
    };
    let statuses = gate0::block_statuses(facts, computed);
    // Product block: segments and positioning resolve to the company's until the product has its own.
    let jtbd = guru_db::jtbd::list_for_project(&state.pool, user.id, project_id).await?;
    let selections =
        guru_db::product_strategy::selections(&state.pool, user.id, project_id).await?;
    let own_positionings =
        guru_db::product_strategy::positionings(&state.pool, user.id, project_id).await?;
    let company_positioning = crate::routes::positioning::domain_of(positioning.as_ref());
    let active_ids: Vec<Uuid> = active_segments.iter().map(|s| s.id).collect();
    let (product_keyword_rows, keyword_owners) =
        crate::routes::keywords::product_keywords(state, user.id, project_id).await?;
    let product_usps = guru_db::product_strategy::usps(&state.pool, user.id, project_id).await?;
    let product_offers =
        guru_db::product_offers::list_for_project(&state.pool, user.id, project_id).await?;
    let descriptions =
        guru_db::product_description::list_for_project(&state.pool, user.id, project_id).await?;
    Ok(StartingPointStatus {
        progress: gate0::progress(&statuses),
        blocks: statuses
            .iter()
            .map(|(b, s)| GateBlock {
                key: b.key().to_owned(),
                scope: match b.scope() {
                    gate0::Scope::Company => "company",
                    gate0::Scope::Product => "product",
                }
                .to_owned(),
                status: (*s).into(),
                counted: b.counted(),
            })
            .collect(),
        products: products
            .iter()
            .map(|p| {
                let own: Vec<guru_domain::product::Jtbd> = jtbd
                    .iter()
                    .filter(|j| j.product_id == p.id)
                    .map(crate::routes::jtbd::domain_of)
                    .collect();
                let chosen = selections
                    .iter()
                    .find(|r| r.product_id == p.id)
                    .and_then(|r| r.segment_ids.as_deref());
                let used = guru_domain::product::resolve_segments(&active_ids, chosen);
                let own_positioning = own_positionings
                    .iter()
                    .find(|r| r.product_id == p.id)
                    .map(|r| crate::routes::positioning::domain_of(Some(&r.as_positioning())));
                let facts = guru_domain::product::ProductFacts {
                    jtbd: &own,
                    segments: guru_domain::product::Part::from_values(
                        active_segments
                            .iter()
                            .filter(|s| used.contains(&s.id))
                            .map(|s| s.unified.as_deref()),
                    ),
                    positioning: guru_domain::product::Part::of_positioning(
                        guru_domain::product::resolve_positioning(
                            own_positioning.as_ref(),
                            &company_positioning,
                        ),
                    ),
                    usp: guru_domain::product::Part::of_usp(
                        product_usps
                            .iter()
                            .find(|r| r.product_id == p.id)
                            .map(|r| crate::routes::usp::domain_of(Some(&r.as_usp())))
                            .as_ref(),
                    ),
                    offers: guru_domain::product::Part::of_offers(
                        &product_offers
                            .iter()
                            .filter(|o| o.product_id == p.id)
                            .map(crate::routes::product_offers::fields_of)
                            .collect::<Vec<_>>(),
                    ),
                    keywords: guru_domain::product::Part::of_keywords(
                        &crate::routes::keywords::product_phrases(
                            p.id,
                            &product_keyword_rows,
                            &keyword_owners,
                        ),
                    ),
                    description: guru_domain::product::Part::of_description(
                        descriptions
                            .iter()
                            .find(|r| r.product_id == p.id)
                            .map(|r| guru_domain::description::Record {
                                draft: r.draft.clone(),
                                approved: r.approved.clone(),
                                approved_signature: r.approved_signature.clone(),
                            })
                            .as_ref(),
                    ),
                };
                ProductBlockStatus {
                    product_id: p.id,
                    status: guru_domain::product::status(&facts).into(),
                }
            })
            .collect(),
    })
}

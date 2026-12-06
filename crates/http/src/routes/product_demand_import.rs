//! Gate 1 «Семантика и спрос · Продукт/Услуга»: «Импорт CSV/XLS/XLSX с метриками» and «Кандидаты из карточки».
//! Rules: docs/domain/01-gates-0-2.md «Спрос, ценность, позиционирование · Продукт/Услуга».

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use guru_db::demand::UnmatchedRow;
use guru_db::keywords::NewKeyword;
use guru_db::product_demand::{ImportWrite, ImportedPhrase};
use guru_domain::demand;
use guru_domain::keyword::{self, ImportEntry, Source};
use guru_domain::product_demand::Bucket;
use guru_domain::product_demand_import as domain;
use guru_domain::site_audit_semantics as semantics;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::demand::MAX_IMPORT_ROWS;
use crate::routes::keywords::{ImportMode, Keyword, keyword_of};
use crate::routes::product_demand::{ProductDemand, build, load};
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    let base = "/projects/{id}/products/{product_id}/demand";
    Router::new()
        .route(&format!("{base}/import"), post(import_product_demand))
        .route(&format!("{base}/card"), post(add_card_candidate))
        .route(
            &format!("{base}/card/generate"),
            post(generate_card_candidates),
        )
        .route(&format!("{base}/card/import"), post(import_card_candidates))
}

async fn guard(state: &AppState, user: &CurrentUser, pid: Uuid, product: Uuid) -> ApiResult<()> {
    require_project(state, user, pid).await?;
    require_product(state, user, pid, product).await
}

/// The file's cells without NUL (Postgres text cannot hold it), at most [`MAX_IMPORT_ROWS`] rows.
fn clean_rows(rows: &[Vec<String>]) -> ApiResult<Vec<Vec<String>>> {
    if rows.len() > MAX_IMPORT_ROWS {
        return Err(ApiError::validation(
            "rows",
            format!("Не больше {MAX_IMPORT_ROWS} строк."),
        ));
    }
    Ok(rows
        .iter()
        .map(|row| row.iter().map(|cell| cell.replace('\0', "")).collect())
        .collect())
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductDemandImportInput {
    pub file_name: String,
    /// The file's rows of cells (CSV, or the first sheet of XLS / XLSX via `/api/spreadsheet/rows`).
    pub rows: Vec<Vec<String>>,
    /// The open tab (`all`, `primary`, `additional:<id>`, `outside`); from an additional JTBD tab every phrase of
    /// the file is put into that JTBD.
    pub filter: Option<String>,
}

/// «Импорт CSV/XLS/XLSX с метриками»: every valid data row is stored in the analysis with its metrics; a phrase
/// that is no candidate yet becomes an `imported` draft of «Кандидаты из карточки» (or of the Gate 0 product list
/// without a «Карточка товара»). 422 `rows` for a file without a filled row.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/demand/import", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ProductDemandImportInput,
    responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn import_product_demand(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductDemandImportInput>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    let parsed = demand::parse_file(&clean_rows(&req.rows)?);
    if parsed.rows.is_empty() && parsed.skipped.is_empty() {
        return Err(ApiError::validation("rows", "В файле нет непустых строк."));
    }
    let loaded = load(&state, &user, id, product).await?;
    let assign = match req.filter.as_deref().and_then(Bucket::parse) {
        Some(Bucket::Additional(jtbd)) if loaded.additional().contains(&jtbd) => {
            Some(("additional", jtbd))
        }
        _ => None,
    };
    let candidates: Vec<String> = loaded
        .gate0_values
        .iter()
        .chain(loaded.card_rows.iter().map(|k| &k.value))
        .cloned()
        .collect();
    let plan = domain::plan(parsed, &candidates);
    let new: Vec<NewKeyword> = plan
        .created()
        .into_iter()
        .map(|value| NewKeyword {
            value: value.to_owned(),
            source: Source::Imported.key(),
            status: "draft",
            strategy_fingerprint: None,
            strategy_source_field: None,
            strategy_source_fields: None,
        })
        .collect();
    let phrases: Vec<ImportedPhrase> = plan
        .rows
        .iter()
        .map(|r| ImportedPhrase {
            key: r.key.clone(),
            phrase: r.phrase.clone(),
            values: r.values.clone(),
        })
        .collect();
    let unmatched: Vec<UnmatchedRow> = plan
        .unmatched
        .iter()
        .map(|s| UnmatchedRow {
            phrase: s.phrase.chars().take(keyword::PHRASE_MAX_CHARS).collect(),
            row: i32::try_from(s.row).unwrap_or(i32::MAX),
            reason: s.reason.key().to_owned(),
        })
        .collect();
    let file_name: String = req
        .file_name
        .replace('\0', "")
        .trim()
        .chars()
        .take(255)
        .collect();
    let written = guru_db::product_demand::import(
        &state.pool,
        user.id,
        id,
        product,
        ImportWrite {
            file_name: &file_name,
            phrases: &phrases,
            candidates: &new,
            card: loaded.card_page.is_some(),
            assign,
            matched: i32::try_from(plan.matched()).unwrap_or(i32::MAX),
            unmatched: &unmatched,
        },
    )
    .await?;
    if !written {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id, product).await?))
}

/// The product's «Карточка товара» texts; 404 without that page.
async fn card_snapshot(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    product: Uuid,
) -> ApiResult<domain::CardSnapshot> {
    load(state, user, id, product)
        .await?
        .card_page
        .ok_or(ApiError::NotFound)
}

/// «Сгенерировать кандидатов» of «Кандидаты из карточки»: the SEO keywords, then every 2–4-word phrase of the card
/// texts, as `generated` drafts (none already in the list or in the product's Gate 0 list). 422 `card` when every
/// card text is empty.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/demand/card/generate", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn generate_card_candidates(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    let snap = card_snapshot(&state, &user, id, product).await?;
    if !snap.has_text() {
        return Err(ApiError::validation(
            "card",
            "Сначала заполните хотя бы одно поле карточки товара.",
        ));
    }
    let fingerprint = snap.fingerprint();
    let added = guru_db::keywords::generate_card(&state.pool, user.id, id, product, |existing| {
        snap.candidates(existing)
            .into_iter()
            .map(|value| NewKeyword {
                value,
                source: Source::Generated.key(),
                status: "draft",
                strategy_fingerprint: Some(fingerprint.clone()),
                strategy_source_field: None,
                strategy_source_fields: None,
            })
            .collect()
    })
    .await?;
    if added.is_none() {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id, product).await?))
}

/// «+ Добавить вручную» in «Кандидаты из карточки»: an empty `manual` / `confirmed` phrase.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/demand/card", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 201, body = Keyword), (status = 404, body = ErrorBody)))]
pub async fn add_card_candidate(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<(StatusCode, Json<Keyword>)> {
    guard(&state, &user, id, product).await?;
    card_snapshot(&state, &user, id, product).await?;
    let new = NewKeyword {
        value: String::new(),
        source: Source::Manual.key(),
        status: "confirmed",
        strategy_fingerprint: None,
        strategy_source_field: None,
        strategy_source_fields: None,
    };
    match guru_db::keywords::create_card(&state.pool, user.id, id, product, new).await? {
        Some(row) => Ok((StatusCode::CREATED, Json(keyword_of(row, "")))),
        None => Err(ApiError::NotFound),
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductCardImportInput {
    pub mode: ImportMode,
    /// The file's rows of cells; read as «Семантика страницы» reads a phrase file (preview:
    /// `/site-audit/semantics/import/preview`).
    pub rows: Vec<Vec<String>>,
}

/// «Импорт CSV/XLS/XLSX» of «Кандидаты из карточки»: «Добавить к существующим» / «Заменить полностью». Phrases
/// already in the product's Gate 0 list are skipped; ours `phrase,source,status` keep source and status, other files
/// come in as `imported` drafts. 422 `rows` for a file without a phrase.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/demand/card/import", tag = "analytics",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ProductCardImportInput,
    responses((status = 200, body = ProductDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn import_card_candidates(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(req): Json<ProductCardImportInput>,
) -> ApiResult<Json<ProductDemand>> {
    guard(&state, &user, id, product).await?;
    let parsed = semantics::parse_import(&clean_rows(&req.rows)?);
    if parsed.entries.is_empty() {
        return Err(ApiError::validation(
            "rows",
            "В файле не найдено ни одной непустой фразы.",
        ));
    }
    card_snapshot(&state, &user, id, product).await?;
    let entries: Vec<ImportEntry> = parsed
        .entries
        .into_iter()
        .map(|e| ImportEntry {
            source: e
                .source
                .as_deref()
                .and_then(Source::from_key)
                .unwrap_or(Source::Imported),
            confirmed: e.status.as_deref() == Some("confirmed"),
            value: e.value,
        })
        .collect();
    let replace = matches!(req.mode, ImportMode::Replace);
    let added = guru_db::keywords::import_card(
        &state.pool,
        user.id,
        id,
        product,
        replace,
        |existing, gate0| {
            let known: Vec<String> = existing.iter().chain(gate0).cloned().collect();
            keyword::import_add(&known, entries)
                .into_iter()
                .map(|e| NewKeyword {
                    value: e.value,
                    source: e.source.key(),
                    status: if e.confirmed { "confirmed" } else { "draft" },
                    strategy_fingerprint: None,
                    strategy_source_field: None,
                    strategy_source_fields: None,
                })
                .collect()
        },
    )
    .await?;
    if added.is_none() {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id, product).await?))
}

//! Gate 1 «Структура сайта — аудит · Компания»: page cards, the «Главная» page model, decisions.
//! Rules: docs/domain/01-gates-0-2.md «Структура сайта — аудит · Компания».

use std::collections::{BTreeMap, HashMap};

use axum::extract::{Path, State};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use guru_db::site_audit::PageRow;
use guru_domain::platform::Platform;
use guru_domain::site_audit::{
    self as domain, AuditCard, Case, CaseField, CategoryCard, Decision, HomePage, HomeSection,
    PageNeeded,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/site-audit", get(get_site_audit))
        .route(
            "/projects/{id}/site-audit/cards/{card}/decision",
            put(set_site_audit_decision),
        )
        .route(
            "/projects/{id}/site-audit/cards/{card}/page-needed",
            put(set_site_audit_page_needed),
        )
        .route(
            "/projects/{id}/site-audit/cards/{card}/fields",
            patch(set_site_audit_field),
        )
        .route(
            "/projects/{id}/site-audit/cards/{card}/cases",
            post(add_site_audit_case),
        )
        .route(
            "/projects/{id}/site-audit/cards/{card}/cases/{case_id}",
            patch(update_site_audit_case),
        )
        .route(
            "/projects/{id}/site-audit/cards/{card}/cases/{case_id}/remove",
            post(remove_site_audit_case),
        )
        .route(
            "/projects/{id}/site-audit/categories/{category_id}/description",
            put(set_site_audit_category_description),
        )
        .route(
            "/projects/{id}/site-audit/categories/{category_id}/move",
            post(move_site_audit_category),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SiteAudit {
    pub status: BlockStatus,
    /// «N из M блоков готово · K не учитывается».
    pub ready: u32,
    pub included: u32,
    pub excluded: u32,
    /// Every page card in live order.
    pub cards: Vec<SiteAuditCard>,
    pub home: HomeAudit,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SiteAuditCard {
    pub card: AuditCard,
    pub status: BlockStatus,
    pub decision: Option<Decision>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HomeAudit {
    pub page_needed: PageNeeded,
    pub page_status: BlockStatus,
    /// The home page URL from «Платформа» (the passport website).
    pub url: String,
    /// Page texts by key (docs «Главная · fields»).
    pub fields: BTreeMap<String, String>,
    pub cases: Vec<Case>,
    /// «Навигация по сегментам»: the category registry in order.
    pub categories: Vec<HomeCategory>,
    pub sections: Vec<HomeSectionState>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HomeCategory {
    pub id: Uuid,
    pub name: String,
    /// URL from «Платформа».
    pub url: String,
    /// The registry description (hand-written or generated).
    pub description: String,
    /// CTA, shared with «Каталог (хаб)».
    pub cta: String,
    /// Photo link on «Главная».
    pub image: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HomeSectionState {
    pub section: HomeSection,
    pub status: BlockStatus,
}

fn page_fields(row: Option<&PageRow>) -> BTreeMap<String, String> {
    row.and_then(|r| serde_json::from_value(r.fields.clone()).ok())
        .unwrap_or_default()
}

fn page_cases(row: Option<&PageRow>) -> Vec<Case> {
    row.and_then(|r| serde_json::from_value(r.cases.clone()).ok())
        .unwrap_or_default()
}

async fn build(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<SiteAudit> {
    let pool = &state.pool;
    let decisions: HashMap<String, Decision> = guru_db::site_audit::decisions(pool, user.id, pid)
        .await?
        .into_iter()
        .filter_map(|d| Some((d.card, Decision::from_key(d.decision.as_deref()?)?)))
        .collect();
    let pages = guru_db::site_audit::pages(pool, user.id, pid).await?;
    let page = |card: AuditCard| pages.iter().find(|p| p.card == card.key());
    let platform: Platform = guru_db::marketing::get(pool, user.id, pid)
        .await?
        .and_then(|m| serde_json::from_value(m.platform).ok())
        .unwrap_or_default();
    let website = guru_db::profiles::get(pool, user.id, pid)
        .await?
        .and_then(|p| p.website)
        .unwrap_or_default();
    let categories = guru_db::catalog::list_categories(pool, user.id, pid).await?;
    let products = guru_db::catalog::list_products(pool, user.id, pid).await?;

    let home_row = page(AuditCard::Home);
    let fields = page_fields(home_row);
    let cases = page_cases(home_row);
    let hub = page_fields(page(AuditCard::CatalogHub));
    let categories: Vec<HomeCategory> = categories
        .into_iter()
        .map(|c| {
            let names: Vec<&str> = products
                .iter()
                .filter(|p| {
                    p.primary_category_id == Some(c.id) || p.additional_category_ids.contains(&c.id)
                })
                .map(|p| p.name.as_str())
                .collect();
            HomeCategory {
                url: platform.categories.get(&c.id).cloned().unwrap_or_default(),
                description: domain::category_description(c.description.as_deref(), &names),
                cta: hub
                    .get(&format!("{}{}", domain::SHOWCASE_CTA, c.id))
                    .cloned()
                    .unwrap_or_else(|| domain::DEFAULT_CTA.to_owned()),
                image: fields
                    .get(&format!("{}{}", domain::SEGMENT_IMAGE, c.id))
                    .cloned()
                    .unwrap_or_default(),
                id: c.id,
                name: c.name,
            }
        })
        .collect();
    let cards: Vec<CategoryCard> = categories
        .iter()
        .map(|c| CategoryCard {
            url: &c.url,
            description: &c.description,
            cta: &c.cta,
            image: &c.image,
        })
        .collect();
    let home_page = HomePage {
        fields: &fields,
        cases: &cases,
        categories: &cards,
    };
    let sections = HomeSection::ALL
        .into_iter()
        .map(|s| HomeSectionState {
            section: s,
            status: domain::section_status(s, &home_page).into(),
        })
        .collect();
    let needed = home_row
        .map(|r| PageNeeded::from_key(&r.page_needed))
        .unwrap_or_default();
    let home_status = domain::page_status(needed, &website, &fields);

    let statuses: Vec<(AuditCard, guru_domain::gate0::BlockStatus)> = AuditCard::ALL
        .into_iter()
        .map(|card| {
            // Cards not ported yet count by their decision only (docs «Interim»).
            let page = if card == AuditCard::Home {
                home_status
            } else {
                guru_domain::gate0::BlockStatus::NotStarted
            };
            (
                card,
                domain::card_status(page, decisions.get(card.key()).copied()),
            )
        })
        .collect();
    let summary = domain::summary(&statuses.iter().map(|(_, s)| *s).collect::<Vec<_>>());
    Ok(SiteAudit {
        status: summary.status.into(),
        ready: summary.ready,
        included: summary.included,
        excluded: summary.excluded,
        cards: statuses
            .into_iter()
            .map(|(card, status)| SiteAuditCard {
                card,
                status: status.into(),
                decision: decisions.get(card.key()).copied(),
            })
            .collect(),
        home: HomeAudit {
            page_needed: needed,
            page_status: home_status.into(),
            url: website,
            sections,
            categories,
            fields,
            cases,
        },
    })
}

fn too_long(field: &'static str, value: &str) -> ApiResult<()> {
    if value.chars().count() > domain::MAX_TEXT {
        return Err(ApiError::validation(
            field,
            format!("Не длиннее {} символов.", domain::MAX_TEXT),
        ));
    }
    Ok(())
}

fn found(ok: bool) -> ApiResult<()> {
    if ok { Ok(()) } else { Err(ApiError::NotFound) }
}

fn home_only(card: AuditCard) -> ApiResult<()> {
    if card == AuditCard::Home {
        Ok(())
    } else {
        Err(ApiError::validation(
            "card",
            "Страница этой карточки пока не поддерживается.",
        ))
    }
}

#[utoipa::path(get, path = "/api/projects/{id}/site-audit", tag = "analytics", params(("id" = Uuid, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_site_audit(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SiteAuditDecisionInput {
    /// `null` clears «Реализовано» / «Не учитывать».
    pub decision: Option<Decision>,
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/cards/{card}/decision", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path)), request_body = SiteAuditDecisionInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_site_audit_decision(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card)): Path<(Uuid, AuditCard)>,
    Json(input): Json<SiteAuditDecisionInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let decision = input.decision.map(Decision::key);
    found(
        guru_db::site_audit::set_decision(&state.pool, user.id, id, card.key(), decision).await?,
    )?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SiteAuditNeededInput {
    pub page_needed: PageNeeded,
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/cards/{card}/page-needed", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path)), request_body = SiteAuditNeededInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_site_audit_page_needed(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card)): Path<(Uuid, AuditCard)>,
    Json(input): Json<SiteAuditNeededInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    home_only(card)?;
    found(
        guru_db::site_audit::set_needed(
            &state.pool,
            user.id,
            id,
            card.key(),
            input.page_needed.key(),
        )
        .await?,
    )?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SiteAuditFieldInput {
    pub key: String,
    pub value: String,
}

#[utoipa::path(patch, path = "/api/projects/{id}/site-audit/cards/{card}/fields", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path)), request_body = SiteAuditFieldInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_site_audit_field(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card)): Path<(Uuid, AuditCard)>,
    Json(input): Json<SiteAuditFieldInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if !domain::valid_key(card, &input.key) {
        return Err(ApiError::validation("key", "Неизвестное поле страницы."));
    }
    too_long("value", &input.value)?;
    found(
        guru_db::site_audit::set_field(
            &state.pool,
            user.id,
            id,
            card.key(),
            &input.key,
            &input.value,
        )
        .await?,
    )?;
    Ok(Json(build(&state, &user, id).await?))
}

async fn load_cases(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    card: AuditCard,
) -> ApiResult<Vec<Case>> {
    let pages = guru_db::site_audit::pages(&state.pool, user.id, pid).await?;
    Ok(page_cases(pages.iter().find(|p| p.card == card.key())))
}

async fn save_cases(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    card: AuditCard,
    cases: &[Case],
) -> ApiResult<()> {
    let value = serde_json::to_value(cases).map_err(|e| ApiError::Internal(e.to_string()))?;
    found(guru_db::site_audit::set_cases(&state.pool, user.id, pid, card.key(), value).await?)
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/cards/{card}/cases", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn add_site_audit_case(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card)): Path<(Uuid, AuditCard)>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    home_only(card)?;
    let mut cases = load_cases(&state, &user, id, card).await?;
    if cases.len() >= domain::MAX_CASES {
        return Err(ApiError::validation(
            "cases",
            format!("Не больше {} кейсов.", domain::MAX_CASES),
        ));
    }
    cases.push(Case {
        id: guru_db::new_id(),
        ..Default::default()
    });
    save_cases(&state, &user, id, card, &cases).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SiteAuditCaseInput {
    pub field: CaseField,
    pub value: String,
}

#[utoipa::path(patch, path = "/api/projects/{id}/site-audit/cards/{card}/cases/{case_id}", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path), ("case_id" = Uuid, Path)), request_body = SiteAuditCaseInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn update_site_audit_case(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card, case_id)): Path<(Uuid, AuditCard, Uuid)>,
    Json(input): Json<SiteAuditCaseInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    home_only(card)?;
    too_long("value", &input.value)?;
    let mut cases = load_cases(&state, &user, id, card).await?;
    cases
        .iter_mut()
        .find(|c| c.id == case_id)
        .ok_or(ApiError::NotFound)?
        .set(input.field, input.value);
    save_cases(&state, &user, id, card, &cases).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/cards/{card}/cases/{case_id}/remove", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path), ("case_id" = Uuid, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn remove_site_audit_case(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card, case_id)): Path<(Uuid, AuditCard, Uuid)>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    home_only(card)?;
    let mut cases = load_cases(&state, &user, id, card).await?;
    let before = cases.len();
    cases.retain(|c| c.id != case_id);
    found(cases.len() < before)?;
    save_cases(&state, &user, id, card, &cases).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CategoryDescriptionInput {
    pub value: String,
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/categories/{category_id}/description", tag = "analytics",
    params(("id" = Uuid, Path), ("category_id" = Uuid, Path)), request_body = CategoryDescriptionInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_site_audit_category_description(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, category_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<CategoryDescriptionInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    too_long("value", &input.value)?;
    found(
        guru_db::catalog::set_category_description(
            &state.pool,
            user.id,
            id,
            category_id,
            &input.value,
        )
        .await?,
    )?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MoveDirection {
    Up,
    Down,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CategoryMoveInput {
    pub direction: MoveDirection,
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/categories/{category_id}/move", tag = "analytics",
    params(("id" = Uuid, Path), ("category_id" = Uuid, Path)), request_body = CategoryMoveInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn move_site_audit_category(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, category_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<CategoryMoveInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let up = matches!(input.direction, MoveDirection::Up);
    // At the edge nothing moves; an unknown category is a 404.
    let moved = guru_db::catalog::move_category(&state.pool, user.id, id, category_id, up).await?;
    if !moved
        && !guru_db::catalog::list_categories(&state.pool, user.id, id)
            .await?
            .iter()
            .any(|c| c.id == category_id)
    {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id).await?))
}

//! «Лендинг · Компания» of «Структура сайта — аудит» (docs/domain/01-gates-0-2.md «Лендинг · Компания»).

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::routing::{patch, post, put};
use axum::{Json, Router};
use guru_domain::gate0::BlockStatus as DomainStatus;
use guru_domain::site_audit::PageNeeded;
use guru_domain::site_audit_generic::{self as generic, LandingSource};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    CategoryPageNameInput, GenericSectionState, Loaded, SiteAudit, SiteAuditFieldInput,
    SiteAuditNeededInput, build, field_too_long,
};
use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/site-audit/landing-pages",
            post(add_landing_page),
        )
        .route(
            "/projects/{id}/site-audit/landing-pages/{page}/remove",
            post(remove_landing_page),
        )
        .route(
            "/projects/{id}/site-audit/landing-pages/{page}/name",
            put(rename_landing_page),
        )
        .route(
            "/projects/{id}/site-audit/landing-pages/{page}/page-needed",
            put(set_landing_page_needed),
        )
        .route(
            "/projects/{id}/site-audit/landing-pages/{page}/fields",
            patch(set_landing_page_field),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LandingAudit {
    /// The card's status from its pages (before the decision).
    pub status: BlockStatus,
    /// «Платформа» landing pages, then pages added by hand; with neither, one default page.
    pub pages: Vec<LandingPageAudit>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LandingPageAudit {
    /// The «Платформа» page id of a linked page, the page's own id, or the nil id for the default page.
    pub id: Uuid,
    /// Linked to «Платформа»: the name and URL come from there and the page cannot be removed here.
    pub linked: bool,
    /// Empty → «Лендинг».
    pub name: String,
    pub page_needed: PageNeeded,
    pub page_status: BlockStatus,
    /// URL from «Платформа» (empty for a page added by hand).
    pub url: String,
    pub fields: BTreeMap<String, String>,
    /// The template sections, then «page_heading» and «seo».
    pub sections: Vec<GenericSectionState>,
}

/// A page of the card and its stored row.
struct Entry<'a> {
    source: LandingSource,
    row: Option<&'a guru_db::site_audit_landing::LandingPageRow>,
}

impl Loaded {
    fn landing_entries(&self) -> Vec<Entry<'_>> {
        let platform: Vec<Uuid> = generic::landing_platform_pages(&self.platform)
            .iter()
            .map(|p| p.id)
            .collect();
        let own: Vec<Uuid> = self
            .landing_pages
            .iter()
            .filter(|r| r.platform_page_id.is_none())
            .map(|r| r.id)
            .collect();
        generic::landing_pages(&platform, &own)
            .into_iter()
            .map(|source| Entry {
                source,
                row: self.landing_pages.iter().find(|r| match source {
                    LandingSource::Platform(id) => r.platform_page_id == Some(id),
                    LandingSource::Own(id) => r.id == id,
                    LandingSource::Default => false,
                }),
            })
            .collect()
    }

    /// docs «Лендинг · Компания»: each page on the common page model; the card status from its pages.
    pub(super) fn landing_view(&self) -> (LandingAudit, DomainStatus) {
        let (pages, statuses): (Vec<LandingPageAudit>, Vec<DomainStatus>) = self
            .landing_entries()
            .into_iter()
            .map(|e| {
                let fields: BTreeMap<String, String> = e
                    .row
                    .and_then(|r| serde_json::from_value(r.fields.clone()).ok())
                    .unwrap_or_default();
                let needed = e
                    .row
                    .map(|r| PageNeeded::from_key(&r.page_needed))
                    .unwrap_or_default();
                let platform = match e.source {
                    LandingSource::Platform(id) => self.platform.pages.iter().find(|p| p.id == id),
                    _ => None,
                };
                let url = platform.map(|p| p.url.clone()).unwrap_or_default();
                let (id, name) = match e.source {
                    LandingSource::Platform(id) => {
                        (id, platform.map(|p| p.name.clone()).unwrap_or_default())
                    }
                    LandingSource::Own(id) => {
                        (id, e.row.map(|r| r.name.clone()).unwrap_or_default())
                    }
                    LandingSource::Default => (Uuid::nil(), String::new()),
                };
                let sections = generic::LANDING
                    .iter()
                    .chain(generic::SETTINGS_SECTIONS.iter())
                    .map(|s| GenericSectionState {
                        key: s.key.to_owned(),
                        fields: s.fields.iter().map(|f| (*f).to_owned()).collect(),
                        status: generic::section_status(s, &fields).into(),
                        off: false,
                    })
                    .collect();
                let status = guru_domain::site_audit::page_status(needed, &url, &fields);
                (
                    LandingPageAudit {
                        id,
                        linked: matches!(e.source, LandingSource::Platform(_)),
                        name,
                        page_needed: needed,
                        page_status: status.into(),
                        url,
                        fields,
                        sections,
                    },
                    status,
                )
            })
            .unzip();
        let status = guru_domain::site_audit_categories::pages_status(&statuses);
        (
            LandingAudit {
                status: status.into(),
                pages,
            },
            status,
        )
    }
}

/// The stored row of a page of the card, creating it on the first edit.
pub(super) async fn resolve(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    page: Uuid,
) -> ApiResult<Uuid> {
    let loaded = Loaded::load(state, user, pid).await?;
    let entry = loaded
        .landing_entries()
        .into_iter()
        .find(|e| match e.source {
            LandingSource::Platform(id) | LandingSource::Own(id) => id == page,
            LandingSource::Default => page.is_nil(),
        })
        .ok_or(ApiError::NotFound)?;
    if let Some(row) = entry.row {
        return Ok(row.id);
    }
    let pool = &state.pool;
    Ok(match entry.source {
        LandingSource::Platform(id) => guru_db::site_audit_landing::linked(pool, pid, id).await?,
        _ => guru_db::site_audit_landing::add(pool, pid).await?,
    })
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/landing-pages", tag = "analytics",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn add_landing_page(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let loaded = Loaded::load(&state, &user, id).await?;
    let entries = loaded.landing_entries();
    let own = entries
        .iter()
        .filter(|e| matches!(e.source, LandingSource::Own(_)))
        .count();
    if own >= generic::MAX_LANDING_PAGES {
        return Err(ApiError::validation(
            "page",
            format!("Не больше {} страниц.", generic::MAX_LANDING_PAGES),
        ));
    }
    // The default page becomes a page of its own first, so the card shows two.
    if matches!(
        entries.as_slice(),
        [Entry {
            source: LandingSource::Default,
            ..
        }]
    ) {
        guru_db::site_audit_landing::add(&state.pool, id).await?;
    }
    guru_db::site_audit_landing::add(&state.pool, id).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/landing-pages/{page}/remove", tag = "analytics",
    params(("id" = Uuid, Path), ("page" = Uuid, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn remove_landing_page(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, page)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let loaded = Loaded::load(&state, &user, id).await?;
    let entries = loaded.landing_entries();
    if !entries.iter().any(|e| e.source == LandingSource::Own(page)) {
        return Err(ApiError::NotFound);
    }
    if entries.len() <= 1 {
        return Err(ApiError::validation(
            "page",
            "Единственную страницу нельзя удалить.",
        ));
    }
    guru_db::site_audit_landing::remove(&state.pool, id, page).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/landing-pages/{page}/name", tag = "analytics",
    params(("id" = Uuid, Path), ("page" = Uuid, Path)), request_body = CategoryPageNameInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn rename_landing_page(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, page)): Path<(Uuid, Uuid)>,
    Json(input): Json<CategoryPageNameInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if input.name.chars().count() > 200 {
        return Err(ApiError::validation("name", "Не длиннее 200 символов."));
    }
    let row = resolve(&state, &user, id, page).await?;
    if !guru_db::site_audit_landing::rename(&state.pool, id, row, input.name.trim()).await? {
        return Err(ApiError::validation(
            "name",
            "Название страницы меняется в Платформе.",
        ));
    }
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/landing-pages/{page}/page-needed", tag = "analytics",
    params(("id" = Uuid, Path), ("page" = Uuid, Path)), request_body = SiteAuditNeededInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_landing_page_needed(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, page)): Path<(Uuid, Uuid)>,
    Json(input): Json<SiteAuditNeededInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let row = resolve(&state, &user, id, page).await?;
    guru_db::site_audit_landing::set_needed(&state.pool, id, row, input.page_needed.key()).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(patch, path = "/api/projects/{id}/site-audit/landing-pages/{page}/fields", tag = "analytics",
    params(("id" = Uuid, Path), ("page" = Uuid, Path)), request_body = SiteAuditFieldInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_landing_page_field(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, page)): Path<(Uuid, Uuid)>,
    Json(input): Json<SiteAuditFieldInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if !generic::valid_landing_key(&input.key) {
        return Err(ApiError::validation("key", "Неизвестное поле страницы."));
    }
    field_too_long(&input.key, &input.value)?;
    generic::check_value(&input.key, &input.value).map_err(|m| ApiError::validation("value", m))?;
    let row = resolve(&state, &user, id, page).await?;
    let pool = &state.pool;
    let edits = match input.key.strip_suffix(generic::FLAG) {
        Some(field) => {
            let fields: BTreeMap<String, String> =
                guru_db::site_audit_landing::pages(pool, user.id, id)
                    .await?
                    .into_iter()
                    .find(|r| r.id == row)
                    .and_then(|r| serde_json::from_value(r.fields).ok())
                    .unwrap_or_default();
            generic::flag_change(&fields, field, &input.value)
        }
        None => vec![(input.key, input.value)],
    };
    for (key, value) in edits {
        guru_db::site_audit_landing::set_field(pool, id, row, &key, &value).await?;
    }
    Ok(Json(build(&state, &user, id).await?))
}

//! Gate 3 company РСЯ drafts and their live company sources.

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use guru_db::company_rsya::{self as db, Draft, Group};
use guru_domain::comparison::{normalize_domain, visible};
use guru_domain::platform::{self, PageType};
use guru_domain::rsya_build::{self, competitor_domains};
use guru_domain::text::{TextError, optional_text, optional_url};
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::{require_project, text_error};
use crate::routes::{demand, marketing};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/implementation/company-rsya",
            get(get_company_rsya),
        )
        .route(
            "/projects/{id}/implementation/company-rsya/groups",
            post(create_company_rsya_group),
        )
        .route(
            "/projects/{id}/implementation/company-rsya/groups/{group}",
            put(update_company_rsya_group),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyRsyaSegment {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CompanyRsyaPage {
    pub key: String,
    pub name: String,
    pub url: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyRsyaOffer {
    pub id: Uuid,
    pub segment_id: Option<Uuid>,
    pub text: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyRsyaGroup {
    pub id: Uuid,
    pub version: i64,
    pub name: String,
    pub segment_id: Option<Uuid>,
    pub page_key: Option<String>,
    pub interests: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience: Option<rsya_build::Audience>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyRsya {
    pub groups: Vec<CompanyRsyaGroup>,
    pub segments: Vec<CompanyRsyaSegment>,
    pub pages: Vec<CompanyRsyaPage>,
    pub offers: Vec<CompanyRsyaOffer>,
    pub competitor_domains: Vec<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CompanyRsyaDraft {
    pub name: String,
    pub segment_id: Option<Uuid>,
    pub page_key: Option<String>,
    pub interests: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience: Option<rsya_build::Audience>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CompanyRsyaUpdate {
    pub version: i64,
    #[serde(flatten)]
    pub draft: CompanyRsyaDraft,
}

struct Workspace {
    groups: Vec<Group>,
    segments: Vec<CompanyRsyaSegment>,
    pages: Vec<CompanyRsyaPage>,
    offers: Vec<CompanyRsyaOffer>,
    competitor_domains: Vec<String>,
}

fn landing_url(value: &str, origin: Option<&Url>) -> Option<Url> {
    let value = value.trim();
    let url = if value.starts_with("//") {
        return None;
    } else if value.starts_with('/') {
        let origin = origin?;
        let url = origin.join(value).ok()?;
        if url.origin() != origin.origin() {
            return None;
        }
        url
    } else {
        Url::parse(&optional_url(Some(value)).ok()??).ok()?
    };
    (url.username().is_empty() && url.password().is_none()).then_some(url)
}

pub(crate) async fn company_pages(
    state: &AppState,
    user: Uuid,
    project: Uuid,
) -> ApiResult<Vec<CompanyRsyaPage>> {
    let (marketing, profile, categories) = tokio::try_join!(
        guru_db::marketing::get(&state.pool, user, project),
        guru_db::profiles::get(&state.pool, user, project),
        guru_db::catalog::list_categories(&state.pool, user, project),
    )?;
    let (_, _, platform) = marketing::entries(marketing.as_ref());
    let website = profile
        .and_then(|profile| profile.website)
        .unwrap_or_default();
    let homepage = landing_url(&website, None).or_else(|| {
        platform
            .fixed
            .get("home")
            .and_then(|url| landing_url(url, None))
    });
    let mut pages = Vec::new();
    let mut add = |key: String, name: String, value: &str| {
        if let Some(url) = landing_url(value, homepage.as_ref()) {
            let url = url.to_string();
            let name = if name.trim().is_empty() {
                url.clone()
            } else {
                name
            };
            pages.push(CompanyRsyaPage { key, name, url });
        }
    };
    if let Some(homepage) = &homepage {
        add(
            "fixed:home".to_owned(),
            "Главная страница".to_owned(),
            homepage.as_str(),
        );
    }
    for (key, name) in [
        (
            "catalog",
            platform
                .hub_name
                .as_deref()
                .unwrap_or(platform::DEFAULT_HUB_NAME),
        ),
        ("contacts", "Контакты"),
        ("about", "О компании"),
        ("blog", "Блог"),
        ("delivery", "Доставка"),
        ("payment", "Оплата"),
    ] {
        if let Some(value) = platform.fixed.get(key) {
            add(format!("fixed:{key}"), name.to_owned(), value);
        }
    }
    for category in categories {
        if let Some(value) = platform.categories.get(&category.id) {
            add(format!("category:{}", category.id), category.name, value);
        }
    }
    for page in platform
        .pages
        .into_iter()
        .filter(|page| page.page_type != PageType::Product)
    {
        add(format!("custom:{}", page.id), page.name, &page.url);
    }
    Ok(pages)
}

async fn company_competitor_domains(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
) -> ApiResult<Vec<String>> {
    let ((lines, _, _), rivals) =
        tokio::try_join!(demand::company_lines(state, user, project), async {
            Ok::<_, ApiError>(
                guru_db::comparison::competitors(&state.pool, user.id, project).await?,
            )
        },)?;
    let active = lines.into_iter().map(|line| line.key).collect();
    let sites: Vec<_> = rivals
        .into_iter()
        .filter(|rival| {
            visible(
                rival.found.iter().map(String::as_str),
                &rival.domain,
                &active,
            )
        })
        .filter_map(|rival| {
            normalize_domain(&rival.site_domain).or_else(|| normalize_domain(&rival.domain))
        })
        .collect();
    Ok(competitor_domains(sites.iter().map(String::as_str)))
}

impl Workspace {
    async fn load(state: &AppState, user: &CurrentUser, project: Uuid) -> ApiResult<Self> {
        let rows = async {
            Ok::<_, ApiError>(tokio::try_join!(
                db::list(&state.pool, user.id, project),
                guru_db::segments::list(&state.pool, user.id, project),
                guru_db::offers::list(&state.pool, user.id, project),
            )?)
        };
        let ((groups, mut segments, offers), pages, competitor_domains) = tokio::try_join!(
            rows,
            company_pages(state, user.id, project),
            company_competitor_domains(state, user, project),
        )?;
        segments.retain(|segment| segment.archived_at.is_none());
        segments.sort_by_key(|segment| !segment.is_primary);
        let mut additional = 0;
        let segments: Vec<_> = segments
            .into_iter()
            .map(|segment| {
                let fallback = if segment.is_primary {
                    "Основной сегмент".to_owned()
                } else {
                    additional += 1;
                    format!("Дополнительный сегмент {additional}")
                };
                let name = segment
                    .name
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or(fallback);
                CompanyRsyaSegment {
                    id: segment.id,
                    name,
                }
            })
            .collect();
        let offers = offers
            .into_iter()
            .filter(|offer| {
                offer
                    .segment_id
                    .is_none_or(|id| segments.iter().any(|segment| segment.id == id))
            })
            .filter_map(|offer| {
                Some(CompanyRsyaOffer {
                    id: offer.id,
                    segment_id: offer.segment_id,
                    text: offer.unified.filter(|text| !text.trim().is_empty())?,
                })
            })
            .collect();
        Ok(Self {
            groups,
            segments,
            pages,
            offers,
            competitor_domains,
        })
    }

    fn validate(&self, draft: &CompanyRsyaDraft, current: Option<&Group>) -> ApiResult<()> {
        if let Some(id) = draft.segment_id
            && current.and_then(|group| group.segment_id) != Some(id)
            && !self.segments.iter().any(|segment| segment.id == id)
        {
            return Err(ApiError::validation(
                "segment_id",
                "Выберите активный сегмент компании.",
            ));
        }
        if let Some(key) = draft.page_key.as_deref()
            && current.and_then(|group| group.page_key.as_deref()) != Some(key)
            && !self.pages.iter().any(|page| page.key == key)
        {
            return Err(ApiError::validation(
                "page_key",
                "Выберите доступную страницу компании из Gate 0.",
            ));
        }
        Ok(())
    }

    fn view(self) -> CompanyRsya {
        CompanyRsya {
            groups: self
                .groups
                .into_iter()
                .map(|group| CompanyRsyaGroup {
                    id: group.id,
                    version: group.version,
                    name: group.name,
                    segment_id: group.segment_id,
                    page_key: group.page_key,
                    interests: group.interests,
                    audience: group
                        .audience
                        .and_then(|value| serde_json::from_value(value.0).ok()),
                })
                .collect(),
            segments: self.segments,
            pages: self.pages,
            offers: self.offers,
            competitor_domains: self.competitor_domains,
        }
    }
}

impl CompanyRsyaDraft {
    fn values(&self) -> ApiResult<Draft<'_>> {
        optional_text(Some(&self.name), platform::NAME_MAX_CHARS)
            .map_err(|error| text_error("name", error))?;
        if self.interests.chars().count() > rsya_build::TEXT_MAX {
            return Err(text_error(
                "interests",
                TextError::TooLong(rsya_build::TEXT_MAX),
            ));
        }
        if let Some(audience) = &self.audience {
            audience
                .validate()
                .map_err(|_| text_error("audience", TextError::TooLong(rsya_build::TEXT_MAX)))?;
        }
        Ok(Draft {
            name: self.name.trim(),
            segment_id: self.segment_id,
            page_key: self.page_key.as_deref(),
            interests: &self.interests,
            audience: self
                .audience
                .as_ref()
                .map(|value| sqlx::types::Json(serde_json::json!(value))),
        })
    }
}

#[utoipa::path(get, path = "/api/projects/{id}/implementation/company-rsya", tag = "implementation",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyRsya), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_rsya(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
) -> ApiResult<Json<CompanyRsya>> {
    require_project(&state, &user, project).await?;
    Ok(Json(Workspace::load(&state, &user, project).await?.view()))
}

#[utoipa::path(post, path = "/api/projects/{id}/implementation/company-rsya/groups", tag = "implementation",
    params(("id" = Uuid, Path)), request_body = CompanyRsyaDraft,
    responses((status = 200, body = CompanyRsya), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn create_company_rsya_group(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Json(draft): Json<CompanyRsyaDraft>,
) -> ApiResult<Json<CompanyRsya>> {
    require_project(&state, &user, project).await?;
    Workspace::load(&state, &user, project)
        .await?
        .validate(&draft, None)?;
    db::create(&state.pool, project, draft.values()?).await?;
    Ok(Json(Workspace::load(&state, &user, project).await?.view()))
}

#[utoipa::path(put, path = "/api/projects/{id}/implementation/company-rsya/groups/{group}", tag = "implementation",
    params(("id" = Uuid, Path), ("group" = Uuid, Path)), request_body = CompanyRsyaUpdate,
    responses((status = 200, body = CompanyRsya), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn update_company_rsya_group(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, group)): Path<(Uuid, Uuid)>,
    Json(input): Json<CompanyRsyaUpdate>,
) -> ApiResult<Json<CompanyRsya>> {
    require_project(&state, &user, project).await?;
    let workspace = Workspace::load(&state, &user, project).await?;
    let current = workspace
        .groups
        .iter()
        .find(|row| row.id == group)
        .ok_or(ApiError::NotFound)?;
    if current.version != input.version {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    workspace.validate(&input.draft, Some(current))?;
    if !db::update(
        &state.pool,
        project,
        group,
        input.version,
        input.draft.values()?,
    )
    .await?
    {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    Ok(Json(Workspace::load(&state, &user, project).await?.view()))
}

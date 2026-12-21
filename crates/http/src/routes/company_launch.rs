//! Manual launch preparation for one company Search or РСЯ draft.

use std::collections::HashSet;

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{Datelike, NaiveDate};
use guru_db::company_launch::{self as db, Group, GroupKey};
use guru_domain::metrika_company::{Fields, PrimaryGoal, confirmed_goal, goal_id_valid};
use guru_domain::money::valid_money;
use guru_domain::rsya_build::{Image, MAX_IMAGES, validate_image_fields};
use guru_domain::text::optional_text;
use guru_domain::yandex::Source;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::company_rsya::{CompanyRsyaOffer, CompanyRsyaPage, company_pages};
use crate::routes::product_rsya::RsyaImageView;
use crate::routes::starting_point::{require_project, text_error};
use crate::routes::traffic_readiness::{company_site, metrika_fields};
use crate::routes::yandex::{self, DirectPassport};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/implementation/company-launch/{placement}/{group}",
        get(get_company_launch).put(save_company_launch),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompanyLaunchPlacement {
    Search,
    Rsya,
}

impl CompanyLaunchPlacement {
    fn key(self, id: Uuid) -> GroupKey {
        match self {
            Self::Search => GroupKey::Search(id),
            Self::Rsya => GroupKey::Rsya(id),
        }
    }

    fn utm(self) -> &'static str {
        match self {
            Self::Search => guru_domain::search_build::UTM_TEMPLATE,
            Self::Rsya => guru_domain::rsya_build::UTM_TEMPLATE,
        }
    }
}

pub(super) async fn launch_page(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    placement: CompanyLaunchPlacement,
    group: Uuid,
) -> ApiResult<Option<CompanyRsyaPage>> {
    let workspace = Workspace::load(state, user, project, placement, placement.key(group)).await?;
    Ok(workspace.selected_page(placement).cloned())
}

pub(super) async fn load_launch(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    placement: CompanyLaunchPlacement,
    group: Uuid,
) -> ApiResult<CompanyLaunch> {
    Ok(
        Workspace::load(state, user, project, placement, placement.key(group))
            .await?
            .view(placement),
    )
}

#[derive(Debug, Default, Serialize, Deserialize, ToSchema)]
pub struct CompanyLaunchSettings {
    pub headline: String,
    pub ad_text: String,
    /// Omit to keep the group's saved images. An empty list clears them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad_images: Option<CompanyLaunchImages>,
    /// References to prepared video assets, by format; independent of publication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad_videos: Option<CompanyLaunchVideos>,
    pub offer_id: Option<Uuid>,
    /// Search page selection. РСЯ reads the page from its group.
    pub page_key: Option<String>,
    /// Omit for the placement template. An empty string keeps only the landing's existing parameters.
    pub utm_template: Option<String>,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    pub strategy: String,
    pub budget: String,
}

#[derive(Debug, Default, Serialize, Deserialize, ToSchema)]
pub struct CompanyLaunchImages {
    pub images: Vec<Image>,
    pub preview_image: String,
}

#[derive(Debug, Default, Serialize, Deserialize, ToSchema)]
pub struct CompanyLaunchVideos {
    pub vertical: Option<String>,
    pub square: Option<String>,
    pub wide: Option<String>,
}

impl CompanyLaunchVideos {
    fn validate(&self) -> ApiResult<()> {
        for link in [&self.vertical, &self.square, &self.wide]
            .into_iter()
            .flatten()
        {
            if link.len() > 2000
                || !Url::parse(link).is_ok_and(|url| {
                    matches!(url.scheme(), "http" | "https") && url.host_str().is_some()
                })
            {
                return Err(ApiError::validation(
                    "ad_videos",
                    "Укажите действительную HTTP(S)-ссылку на видео.",
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CompanyLaunchInput {
    pub version: i64,
    pub settings: CompanyLaunchSettings,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompanyLaunchIssue {
    PageMissing,
    PageUnavailable,
    OfferMissing,
    OfferUnavailable,
    HeadlineMissing,
    AdTextMissing,
    ImageMissing,
    ImagesNeedReview,
    SegmentMissing,
    PeriodIncomplete,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompanyLaunchGoalIssue {
    CounterMissing,
    GoalMissing,
    WrongCounter,
    GoalUnconfirmed,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyLaunch {
    pub version: i64,
    pub settings: CompanyLaunchSettings,
    /// Available for Search. РСЯ uses the source page on the group.
    pub pages: Vec<CompanyRsyaPage>,
    pub offers: Vec<CompanyRsyaOffer>,
    pub page: Option<CompanyRsyaPage>,
    pub final_url: Option<String>,
    pub recommended_utm: String,
    pub direct: DirectPassport,
    pub counter_id: Option<String>,
    pub goal: Option<PrimaryGoal>,
    pub goal_issue: Option<CompanyLaunchGoalIssue>,
    pub issues: Vec<CompanyLaunchIssue>,
    /// One validation result per saved РСЯ image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_checks: Option<Vec<RsyaImageView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rsya_audience: Option<guru_domain::rsya_build::Audience>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rsya_segment: Option<String>,
}

struct Workspace {
    group: Group,
    version: i64,
    settings: CompanyLaunchSettings,
    pages: Vec<CompanyRsyaPage>,
    offers: Vec<CompanyRsyaOffer>,
    segment: Option<String>,
    has_segment: bool,
    direct: DirectPassport,
    counter_id: Option<String>,
    metrika: Fields,
}

impl Workspace {
    async fn load(
        state: &AppState,
        user: &CurrentUser,
        project: Uuid,
        placement: CompanyLaunchPlacement,
        key: GroupKey,
    ) -> ApiResult<Self> {
        let pool = &state.pool;
        let group = db::group(pool, user.id, project, key)
            .await?
            .ok_or(ApiError::NotFound)?;
        let source_rows = async {
            Ok::<_, ApiError>(tokio::try_join!(
                db::version(pool, user.id, project, key),
                guru_db::offers::list(pool, user.id, project),
                guru_db::segments::list(pool, user.id, project),
            )?)
        };
        let direct = async {
            let site = company_site(pool, user, project).await?;
            yandex::direct_passport(state, user, project, &site).await
        };
        let ((saved, offers, segments), pages, direct, bindings, metrika) = tokio::try_join!(
            source_rows,
            company_pages(state, user.id, project),
            direct,
            yandex::connected_sources(state, user, project),
            metrika_fields(pool, user, project),
        )?;
        let (version, settings) = match saved {
            Some(saved) => (
                saved.version,
                serde_json::from_value(saved.settings.0)
                    .map_err(|error| ApiError::Internal(error.to_string()))?,
            ),
            None => (0, CompanyLaunchSettings::default()),
        };
        let active: HashSet<_> = segments
            .iter()
            .filter(|row| row.archived_at.is_none())
            .map(|row| row.id)
            .collect();
        let has_segment = group.segment_id.is_some_and(|id| active.contains(&id));
        let segment = group.segment_id.and_then(|id| {
            segments
                .iter()
                .find(|row| row.id == id && active.contains(&id))
                .and_then(|row| row.name.clone())
        });
        let offers = offers
            .into_iter()
            .filter(|offer| {
                offer.segment_id.is_none_or(|id| {
                    active.contains(&id)
                        && (placement == CompanyLaunchPlacement::Search
                            || group.segment_id == Some(id))
                })
            })
            .filter_map(|offer| {
                Some(CompanyRsyaOffer {
                    id: offer.id,
                    segment_id: offer.segment_id,
                    text: offer.unified.filter(|text| !text.trim().is_empty())?,
                })
            })
            .collect();
        let counter_id = bindings.into_iter().find_map(|(source, id)| {
            if source == Source::Metrika {
                id.filter(|value| goal_id_valid(value))
            } else {
                None
            }
        });
        Ok(Self {
            group,
            version,
            settings,
            pages,
            offers,
            segment,
            has_segment,
            direct,
            counter_id,
            metrika,
        })
    }

    fn selected_page_key(&self, placement: CompanyLaunchPlacement) -> Option<&str> {
        if placement == CompanyLaunchPlacement::Search {
            self.settings.page_key.as_deref()
        } else {
            self.group.page_key.as_deref()
        }
    }

    fn selected_page(&self, placement: CompanyLaunchPlacement) -> Option<&CompanyRsyaPage> {
        self.selected_page_key(placement)
            .and_then(|key| self.pages.iter().find(|page| page.key == key))
    }

    fn view(self, placement: CompanyLaunchPlacement) -> CompanyLaunch {
        use CompanyLaunchIssue::*;
        let page = self.selected_page(placement).cloned();
        let mut issues = Vec::new();
        if page.is_none() {
            issues.push(if self.selected_page_key(placement).is_some() {
                PageUnavailable
            } else {
                PageMissing
            });
        }
        match self.settings.offer_id {
            None => issues.push(OfferMissing),
            Some(id) if !self.offers.iter().any(|offer| offer.id == id) => {
                issues.push(OfferUnavailable)
            }
            Some(_) => {}
        }
        if placement == CompanyLaunchPlacement::Rsya && !self.has_segment {
            issues.push(SegmentMissing);
        }
        if self.settings.headline.trim().is_empty() {
            issues.push(HeadlineMissing);
        }
        if self.settings.ad_text.trim().is_empty() {
            issues.push(AdTextMissing);
        }
        let image_checks = (placement == CompanyLaunchPlacement::Rsya).then(|| {
            let checks: Vec<_> = self
                .settings
                .ad_images
                .as_ref()
                .into_iter()
                .flat_map(|ad| &ad.images)
                .map(RsyaImageView::from)
                .collect();
            if checks.is_empty() {
                issues.push(ImageMissing);
            } else if checks.iter().any(|check| !check.issues.is_empty()) {
                issues.push(ImagesNeedReview);
            }
            checks
        });
        if self.settings.period_start.is_some() != self.settings.period_end.is_some() {
            issues.push(PeriodIncomplete);
        }
        let final_url = page.as_ref().and_then(|page| {
            final_url(
                &page.url,
                self.settings
                    .utm_template
                    .as_deref()
                    .unwrap_or_else(|| placement.utm()),
            )
        });
        let (goal, goal_issue) = company_goal(self.metrika, self.counter_id.as_deref());
        CompanyLaunch {
            version: self.version,
            settings: self.settings,
            pages: if placement == CompanyLaunchPlacement::Search {
                self.pages
            } else {
                vec![]
            },
            offers: self.offers,
            page,
            final_url,
            recommended_utm: placement.utm().to_owned(),
            direct: self.direct,
            counter_id: self.counter_id,
            goal,
            goal_issue,
            issues,
            image_checks,
            rsya_audience: self
                .group
                .audience
                .and_then(|value| serde_json::from_value(value.0).ok()),
            rsya_segment: self.segment,
        }
    }

    fn validate(
        &self,
        placement: CompanyLaunchPlacement,
        settings: &CompanyLaunchSettings,
    ) -> ApiResult<()> {
        if let Some(key) = &settings.page_key
            && (placement != CompanyLaunchPlacement::Search
                || (self.settings.page_key.as_ref() != Some(key)
                    && !self.pages.iter().any(|page| &page.key == key)))
        {
            return Err(ApiError::validation(
                "page_key",
                "Выберите страницу компании в её источнике.",
            ));
        }
        if let Some(id) = settings.offer_id
            && self.settings.offer_id != Some(id)
            && !self.offers.iter().any(|offer| offer.id == id)
        {
            return Err(ApiError::validation(
                "offer_id",
                "Выберите доступный оффер компании.",
            ));
        }
        if let Some(ad) = &settings.ad_images {
            if placement != CompanyLaunchPlacement::Rsya {
                return Err(ApiError::validation(
                    "ad_images",
                    "Изображения доступны для РСЯ.",
                ));
            }
            ad.validate()?;
        }
        if let Some(videos) = &settings.ad_videos {
            if placement != CompanyLaunchPlacement::Rsya {
                return Err(ApiError::validation("ad_videos", "Видео доступны для РСЯ."));
            }
            videos.validate()?;
        }
        settings.validate()
    }
}

impl CompanyLaunchImages {
    fn validate(&self) -> ApiResult<()> {
        if self.images.len() > MAX_IMAGES {
            return Err(ApiError::validation(
                "ad_images",
                "Добавьте не более пяти изображений.",
            ));
        }
        let mut ids = HashSet::new();
        for image in &self.images {
            if validate_image_fields(image).is_err() {
                return Err(ApiError::validation(
                    "ad_images",
                    "Сократите название или ссылку изображения.",
                ));
            }
            if Uuid::parse_str(&image.id).is_err() || !ids.insert(image.id.as_str()) {
                return Err(ApiError::validation(
                    "ad_images",
                    "Проверьте идентификаторы изображений.",
                ));
            }
        }
        if !self.preview_image.is_empty() && !ids.contains(self.preview_image.as_str()) {
            return Err(ApiError::validation(
                "ad_images",
                "Выберите превью из сохранённых изображений.",
            ));
        }
        Ok(())
    }
}

fn company_goal(
    fields: Fields,
    counter: Option<&str>,
) -> (Option<PrimaryGoal>, Option<CompanyLaunchGoalIssue>) {
    use CompanyLaunchGoalIssue::*;
    if counter.is_none() {
        return (None, Some(CounterMissing));
    }
    let Some(goal) = fields.primary_goal.as_ref() else {
        return (None, Some(GoalMissing));
    };
    if Some(goal.counter.as_str()) != counter {
        return (None, Some(WrongCounter));
    }
    if confirmed_goal(&fields, counter).is_none() {
        return (None, Some(GoalUnconfirmed));
    }
    (fields.primary_goal, None)
}

impl CompanyLaunchSettings {
    fn validate(&self) -> ApiResult<()> {
        for (field, value, limit) in [
            ("headline", self.headline.as_str(), 200),
            ("ad_text", self.ad_text.as_str(), 10_000),
            ("strategy", self.strategy.as_str(), 200),
            (
                "utm_template",
                self.utm_template.as_deref().unwrap_or_default(),
                2_000,
            ),
        ] {
            optional_text(Some(value), limit).map_err(|error| text_error(field, error))?;
        }
        if self
            .utm_template
            .as_deref()
            .is_some_and(|template| template_pairs(template).is_none())
        {
            return Err(ApiError::validation(
                "utm_template",
                "Укажите параметры в формате utm_source=yandex&utm_medium=cpc.",
            ));
        }
        if [self.period_start, self.period_end]
            .into_iter()
            .flatten()
            .any(|date| !(1..=9999).contains(&date.year()))
            || self
                .period_start
                .zip(self.period_end)
                .is_some_and(|(start, end)| start > end)
        {
            return Err(ApiError::validation(
                "period",
                "Укажите допустимые даты в порядке от начала к окончанию.",
            ));
        }
        let budget = self.budget.trim();
        if !budget.is_empty()
            && !budget
                .replace(',', ".")
                .parse::<Decimal>()
                .is_ok_and(valid_money)
        {
            return Err(ApiError::validation(
                "budget",
                "Укажите допустимую сумму с точностью до копейки.",
            ));
        }
        Ok(())
    }
}

fn template_pairs(template: &str) -> Option<Vec<(&str, &str)>> {
    template
        .trim()
        .trim_start_matches(['?', '&'])
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=')?;
            (!key.is_empty()
                && key
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.' | b'~'))
                && !value
                    .chars()
                    .any(|c| c == '#' || c.is_whitespace() || c.is_control()))
            .then_some((key, pair))
        })
        .collect()
}

/// Keep the company's exact destination, existing query and fragment. Add tracking keys only if absent.
fn final_url(page: &str, template: &str) -> Option<String> {
    let mut url = Url::parse(page).ok()?;
    let mut keys: HashSet<_> = url
        .query_pairs()
        .map(|(key, _)| key.to_ascii_lowercase())
        .collect();
    let appended: Vec<_> = template_pairs(template)?
        .into_iter()
        .filter_map(|(key, pair)| keys.insert(key.to_ascii_lowercase()).then_some(pair))
        .collect();
    if !appended.is_empty() {
        let query = url
            .query()
            .filter(|q| !q.is_empty())
            .into_iter()
            .chain(appended)
            .collect::<Vec<_>>()
            .join("&");
        url.set_query(Some(&query));
    }
    Some(url.into())
}

#[utoipa::path(get, path = "/api/projects/{id}/implementation/company-launch/{placement}/{group}", tag = "implementation",
    params(("id" = Uuid, Path), ("placement" = CompanyLaunchPlacement, Path), ("group" = Uuid, Path)),
    responses((status = 200, body = CompanyLaunch), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_launch(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, placement, group)): Path<(Uuid, CompanyLaunchPlacement, Uuid)>,
) -> ApiResult<Json<CompanyLaunch>> {
    require_project(&state, &user, project).await?;
    Ok(Json(
        load_launch(&state, &user, project, placement, group).await?,
    ))
}

#[utoipa::path(put, path = "/api/projects/{id}/implementation/company-launch/{placement}/{group}", tag = "implementation",
    params(("id" = Uuid, Path), ("placement" = CompanyLaunchPlacement, Path), ("group" = Uuid, Path)),
    request_body = CompanyLaunchInput,
    responses((status = 200, body = CompanyLaunch), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn save_company_launch(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, placement, group)): Path<(Uuid, CompanyLaunchPlacement, Uuid)>,
    Json(input): Json<CompanyLaunchInput>,
) -> ApiResult<Json<CompanyLaunch>> {
    require_project(&state, &user, project).await?;
    let key = placement.key(group);
    let mut workspace = Workspace::load(&state, &user, project, placement, key).await?;
    if input.version != workspace.version {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    let mut next = input.settings;
    workspace.validate(placement, &next)?;
    if next.ad_images.is_none() {
        next.ad_images = workspace.settings.ad_images.take();
    }
    if next.ad_videos.is_none() {
        next.ad_videos = workspace.settings.ad_videos.take();
    }
    let settings =
        serde_json::to_value(&next).map_err(|error| ApiError::Internal(error.to_string()))?;
    if !db::save(&state.pool, project, key, input.version, &settings).await? {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    workspace.version += 1;
    workspace.settings = next;
    Ok(Json(workspace.view(placement)))
}

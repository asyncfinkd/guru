//! Prepared content and ads use the existing marketing calendar as their scheduling owner.
use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use guru_domain::{
    content_plan::{self, ACTIVITIES, FORMATS, Platform, Row, Topic},
    implementation_message::{Scope, Stage},
    marketing_calendar::{self, EventType},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    implementation::require_scope,
    implementation_creative::{self, valid_link},
};
use crate::{
    AppState,
    error::{ApiError, ApiResult, ErrorBody},
    extract::CurrentUser,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/implementation/plan/materials",
            get(get_company_materials).put(save_company_material),
        )
        .route(
            "/projects/{id}/products/{product_id}/implementation/plan/materials",
            get(get_product_materials).put(save_product_material),
        )
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MaterialOption {
    pub row: Row,
    pub platform: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MaterialContent {
    pub row: Row,
    pub platform: String,
    pub headline: String,
    pub description: String,
    pub call_to_action: String,
    pub media_kind: implementation_creative::CreativeMediaKind,
    pub media_url: String,
    pub landing_url: String,
    /// A per-version explicit stage. Missing means use the current recommendation, if available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<Stage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<MaterialContext>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MaterialView {
    pub id: Uuid,
    pub creative_id: Uuid,
    pub content: MaterialContent,
    pub date: NaiveDate,
    pub status: String,
    pub revision: DateTime<Utc>,
    pub stale: bool,
    pub recommended_stage: Option<Stage>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HistoricalMaterial {
    pub id: Uuid,
    pub title: String,
    pub details: String,
    pub format: String,
    pub date: NaiveDate,
    pub revision: DateTime<Utc>,
    pub options: Vec<MaterialOption>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MaterialPlan {
    pub creative: Option<implementation_creative::ApprovedCreative>,
    pub options: Vec<MaterialOption>,
    pub materials: Vec<MaterialView>,
    pub historical: Vec<HistoricalMaterial>,
    pub context_options: MaterialContextOptions,
}

/// The intended audience condition for this material, explicitly selected by the operator.
/// It is a planning input, never a measured visitor status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MaterialAudience {
    NewAudience,
    ViewedWithoutOrder,
    ExistingCustomer,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MaterialObjective {
    Learn,
    Compare,
    Order,
    RepeatOrFeedback,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
pub struct MaterialContext {
    pub segment_id: Option<Uuid>,
    pub jtbd_id: Option<Uuid>,
    pub audience: Option<MaterialAudience>,
    pub objective: Option<MaterialObjective>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MaterialStageSuggestion {
    pub audience: MaterialAudience,
    pub objective: MaterialObjective,
    pub stage: Stage,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MaterialGoalSource {
    pub metric: String,
    pub target: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MaterialContextOptions {
    pub segments: Vec<super::customer_lifecycle::LifecycleChoice>,
    pub jobs: Vec<super::customer_lifecycle::LifecycleChoice>,
    pub goal: Option<MaterialGoalSource>,
    pub requires_job: bool,
    pub suggestions: Vec<MaterialStageSuggestion>,
}

impl MaterialContextOptions {
    fn recommendation(&self, context: Option<&MaterialContext>) -> Option<Stage> {
        let context = context?;
        if self.goal.is_none()
            || !self
                .segments
                .iter()
                .any(|row| Some(row.id) == context.segment_id)
            || (self.requires_job && !self.jobs.iter().any(|row| Some(row.id) == context.jtbd_id))
        {
            return None;
        }
        self.suggestions
            .iter()
            .find(|row| {
                Some(row.audience) == context.audience && Some(row.objective) == context.objective
            })
            .map(|row| row.stage)
    }
}

async fn context_options(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    scope: Scope,
) -> ApiResult<MaterialContextOptions> {
    use MaterialAudience::*;
    use MaterialObjective::*;
    let product = match scope {
        Scope::Company => None,
        Scope::Product(id) => Some(id),
    };
    let (segments, jobs) =
        super::customer_lifecycle::scope_choices(state, user, project, product, true).await?;
    let goal = if let Some(product) = product {
        let saved = guru_db::product_goal::get(&state.pool, user.id, project, product).await?;
        let goal = super::product_goal::domain_of(saved.as_ref());
        let target = if guru_domain::product_goal::uses_weekly_target(goal.metric, goal.mode) {
            goal.detail.weekly
        } else {
            goal.detail.range
        };
        goal.metric
            .zip(target)
            .map(|(metric, target)| MaterialGoalSource {
                metric: metric.key().to_owned(),
                target: target.normalize().to_string(),
            })
    } else {
        guru_db::goals::list(&state.pool, user.id, project)
            .await?
            .into_iter()
            .find(|row| row.is_primary && row.archived_at.is_none())
            .and_then(|row| row.metric.zip(row.target_value))
            .map(|(metric, target)| MaterialGoalSource {
                metric,
                target: target.normalize().to_string(),
            })
    };
    let suggestions = [
        (NewAudience, Learn, Stage::Discover),
        (NewAudience, Compare, Stage::Consider),
        (NewAudience, Order, Stage::Consider),
        (ViewedWithoutOrder, Compare, Stage::Consider),
        (ViewedWithoutOrder, Order, Stage::Consider),
        (ExistingCustomer, RepeatOrFeedback, Stage::Return),
    ]
    .into_iter()
    .map(|(audience, objective, stage)| MaterialStageSuggestion {
        audience,
        objective,
        stage,
    })
    .collect();
    Ok(MaterialContextOptions {
        segments,
        jobs,
        goal,
        requires_job: product.is_some(),
        suggestions,
    })
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MaterialInput {
    pub id: Uuid,
    pub creative_id: Uuid,
    pub revision: Option<DateTime<Utc>>,
    #[serde(default)]
    pub bind_existing: bool,
    pub date: NaiveDate,
    pub content: MaterialContent,
}

fn platform_key(platform: Platform) -> String {
    // Match the existing localized PlanPlatform keys.
    serde_json::to_value(platform)
        .expect("platform is serializable")
        .as_str()
        .expect("platform is an enum string")
        .to_owned()
}

pub(super) fn options(
    disabled: &std::collections::BTreeSet<String>,
    scope: Scope,
) -> Vec<MaterialOption> {
    let mut out = Vec::new();
    for row in FORMATS.into_iter().chain(ACTIVITIES) {
        if content_plan::excluded(row, super::content_plan::plan_scope(scope), disabled) {
            continue;
        }
        let mut platforms: Vec<_> = content_plan::platforms(row, disabled)
            .into_iter()
            .map(platform_key)
            .collect();
        match row {
            Row::PaidSearch => {
                for topic in content_plan::topics(row, disabled) {
                    platforms.push(
                        if topic == Topic::SearchAd {
                            "yandex_search"
                        } else {
                            "yandex_rsya"
                        }
                        .to_owned(),
                    );
                }
            }
            Row::Pr => platforms.push("pr".to_owned()),
            Row::Retarget => platforms.extend(
                ["yandex_rsya", "vk_ads"]
                    .into_iter()
                    .filter(|tool| marketing_calendar::tool_visible(tool, disabled))
                    .map(str::to_owned),
            ),
            Row::Cart => platforms.push("abandoned_cart".to_owned()),
            Row::Email => platforms.push("email".to_owned()),
            Row::Loyalty => platforms.push("loyalty".to_owned()),
            _ => {}
        }
        out.extend(
            platforms
                .into_iter()
                .map(|platform| MaterialOption { row, platform }),
        );
    }
    out
}

fn calendar_tool(platform: &str) -> &str {
    match platform {
        "vk_clips" | "vk" | "vk_video" => "vk_content",
        "instagram_reels" | "instagram" => "instagram_content",
        "telegram" => "telegram_content",
        "youtube_shorts" => "youtube_content",
        "youtube" => "youtube_video",
        "tilda_blog" => "articles_cases",
        key if marketing_calendar::tool_known(key) => key,
        _ => "other",
    }
}

fn row_label(row: Row) -> &'static str {
    match row {
        Row::ShortVideo => "Короткое вертикальное видео",
        Row::Case => "Фото / кейс",
        Row::Carousel => "Карусель / подборка",
        Row::Article => "Блог / SEO-статья",
        Row::Stories => "Stories",
        Row::LongVideo => "Длинное видео",
        Row::Pr => "PR / публикация",
        Row::PaidReach => "Охватная реклама",
        Row::PaidSearch => "Перфоманс-реклама",
        Row::Retarget => "Ретаргетинг",
        Row::Cart => "Брошенная корзина",
        Row::Email => "Email-рассылка",
        Row::Loyalty => "Лояльность / рекомендации",
    }
}

fn format_label(row: Row, platform: &str) -> String {
    format!("{} · {platform}", row_label(row))
}

fn platform_labels(platform: &str) -> &'static [&'static str] {
    match platform {
        "vk_clips" => &["vk клипы", "вк клипы"],
        "rutube_shorts" => &["rutube shorts"],
        "instagram_reels" => &["instagram reels"],
        "tiktok" => &["tiktok"],
        "youtube_shorts" => &["youtube shorts"],
        "vk" => &["вконтакте", "vk"],
        "telegram" => &["telegram"],
        "max" => &["max"],
        "instagram" => &["instagram"],
        "dzen" => &["дзен", "dzen"],
        "vk_video" => &["vk видео", "вк видео"],
        "rutube" => &["rutube"],
        "youtube" => &["youtube"],
        "tilda_blog" => &["tilda потоки", "блог / tilda потоки"],
        "vk_ads" => &["vk реклама", "вк реклама"],
        "yandex_search" => &["поиск", "яндекс поиск", "яндекс директ поиск"],
        "yandex_rsya" => &["рся", "яндекс рся"],
        "pr" => &["pr", "pr-публикация"],
        "abandoned_cart" => &["брошенная корзина"],
        "email" => &["email", "email-рассылка"],
        "loyalty" => &["лояльность", "рекомендации"],
        _ => &[],
    }
}

fn event_kind(row: Row) -> EventType {
    if row.is_format() {
        EventType::Content
    } else {
        EventType::Campaign
    }
}

/// A historical event can be linked to one of its recorded platforms. Older calendar
/// entries have human-readable labels and sometimes a group-level tool such as site.
fn historical_options(
    event: &marketing_calendar::Event,
    available: &[MaterialOption],
) -> Vec<MaterialOption> {
    let (label, platforms) = event.format.split_once('·').unwrap_or((&event.format, ""));
    let label = label.trim().to_lowercase();
    let row = guru_domain::content_plan_calendar::publication_row(&label).or_else(|| {
        Row::parse(&label).or_else(|| {
            ACTIVITIES
                .into_iter()
                .find(|row| row_label(*row).to_lowercase() == label)
        })
    });
    let Some(row) = row.filter(|row| event_kind(*row) == event.kind) else {
        return Vec::new();
    };
    let candidates: Vec<_> = available
        .iter()
        .filter(|option| option.row == row)
        .collect();
    let named: Vec<_> = candidates
        .iter()
        .copied()
        .filter(|option| {
            platforms.split('/').any(|name| {
                let name = name.trim().to_lowercase();
                name == option.platform
                    || platform_labels(&option.platform).contains(&name.as_str())
            })
        })
        .collect();
    if !platforms.trim().is_empty() {
        // The labels are the most specific evidence. Generic legacy tools are allowed;
        // a specific tool must agree with at least one explicitly named platform.
        if event.tool.is_empty()
            || matches!(event.tool.as_str(), "site" | "yandex_direct" | "other")
            || named
                .iter()
                .any(|option| calendar_tool(&option.platform) == event.tool)
        {
            return named.into_iter().cloned().collect();
        }
        return Vec::new();
    }
    if event.tool.is_empty() || matches!(event.tool.as_str(), "site" | "yandex_direct" | "other") {
        return Vec::new();
    }
    let by_tool = candidates
        .into_iter()
        .filter(|option| !event.tool.is_empty() && calendar_tool(&option.platform) == event.tool)
        .collect::<Vec<_>>();
    // Without a recorded platform, only a unique tool-to-platform match is safe.
    if by_tool.len() == 1 {
        by_tool.into_iter().cloned().collect()
    } else {
        Vec::new()
    }
}

async fn view(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    scope: Scope,
) -> ApiResult<MaterialPlan> {
    let (creative, context_options) = tokio::try_join!(
        implementation_creative::view(state, user, project, scope),
        context_options(state, user, project, scope),
    )?;
    let marketing = guru_db::marketing::get(&state.pool, user.id, project).await?;
    let (infra, channels, _) = super::marketing::entries(marketing.as_ref());
    let disabled = guru_domain::marketing_view::disabled_tools(
        &guru_domain::marketing::infra_rows(&infra),
        &guru_domain::marketing::channel_rows(&channels),
    );
    let materials =
        guru_db::implementation_creative::materials(&state.pool, user.id, project, &scope.key())
            .await?
            .into_iter()
            .map(|row| {
                let content: MaterialContent = serde_json::from_value(row.material.0)
                    .map_err(|error| ApiError::Internal(error.to_string()))?;
                Ok::<_, ApiError>(MaterialView {
                    id: row.id,
                    creative_id: row.creative_id,
                    recommended_stage: context_options.recommendation(content.context.as_ref()),
                    content,
                    date: row.date,
                    status: row.status,
                    revision: row.revision,
                    stale: row.source_revision != creative.source_revision
                        || creative
                            .approved
                            .as_ref()
                            .is_none_or(|approved| approved.id != row.creative_id),
                })
            })
            .collect::<Result<_, _>>()?;
    let linked: std::collections::HashSet<_> =
        guru_db::implementation_creative::calendar_material_ids(&state.pool, project)
            .await?
            .into_iter()
            .collect();
    let options = options(&disabled, scope);
    let historical = super::calendar::events(state, user, project)
        .await?
        .into_iter()
        .filter(|event| {
            !linked.contains(&event.id)
                && event.status != marketing_calendar::Status::Cancelled
                && !event.yearly
                && matches!(event.kind, EventType::Content | EventType::Campaign)
                && match scope {
                    Scope::Company => event.product_ids.is_empty(),
                    Scope::Product(id) => event.product_ids.as_slice() == [id],
                }
        })
        .filter_map(|event| {
            let compatible = historical_options(&event, &options);
            Some(HistoricalMaterial {
                id: event.id,
                title: event.title,
                details: event.details,
                format: event.format,
                date: event.date,
                revision: DateTime::from_timestamp_micros(event.revision.parse().ok()?)?,
                options: compatible,
            })
        })
        .collect();
    Ok(MaterialPlan {
        historical,
        options,
        context_options,
        creative: creative.approved,
        materials,
    })
}

async fn save(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    scope: Scope,
    input: MaterialInput,
) -> ApiResult<Json<MaterialPlan>> {
    require_scope(state, user, project, scope).await?;
    let current = view(state, user, project, scope).await?;
    let Some(creative) = current
        .creative
        .as_ref()
        .filter(|creative| creative.id == input.creative_id && !creative.stale)
    else {
        return Err(ApiError::validation(
            "creative_id",
            "Утвердите актуальный креатив.",
        ));
    };
    let content = input.content;
    if let Some(context) = &content.context {
        let previous = current
            .materials
            .iter()
            .find(|row| row.id == input.id)
            .and_then(|row| row.content.context.as_ref());
        if context.segment_id.is_some_and(|id| {
            !current
                .context_options
                .segments
                .iter()
                .any(|row| row.id == id)
                && previous.and_then(|row| row.segment_id) != Some(id)
        }) || context.jtbd_id.is_some_and(|id| {
            !current.context_options.jobs.iter().any(|row| row.id == id)
                && previous.and_then(|row| row.jtbd_id) != Some(id)
        }) {
            return Err(ApiError::validation(
                "context",
                "Выберите сегмент и JTBD этого объекта.",
            ));
        }
    }
    if !(1901..=2099).contains(&input.date.year())
        || !current
            .options
            .iter()
            .any(|option| option.row == content.row && option.platform == content.platform)
    {
        return Err(ApiError::validation(
            "material",
            "Выберите доступный формат, площадку и дату.",
        ));
    }
    for (field, text, max) in [
        ("headline", &content.headline, 200),
        ("description", &content.description, 10000),
        ("call_to_action", &content.call_to_action, 240),
    ] {
        if text.trim().is_empty() || text.chars().count() > max {
            return Err(ApiError::validation(
                field,
                "Заполните поле в пределах допустимой длины.",
            ));
        }
    }
    if !valid_link(&content.landing_url) || !valid_link(&content.media_url) {
        return Err(ApiError::validation(
            "material",
            "Укажите ссылки на медиа и страницу.",
        ));
    }
    let value =
        serde_json::to_value(&content).map_err(|error| ApiError::Internal(error.to_string()))?;
    let tool = calendar_tool(&content.platform);
    let format = format_label(content.row, &content.platform);
    let details = format!("{}\n{}", content.description, content.call_to_action)
        .chars()
        .take(1000)
        .collect::<String>();
    let owners = match scope {
        Scope::Company => vec![],
        Scope::Product(id) => vec![id],
    };
    let values = guru_db::calendar::EventValues {
        title: &content.headline,
        date: input.date,
        preparation: None,
        event_type: event_kind(content.row).key(),
        tool,
        format: &format,
        details: &details,
        yearly: false,
        source_href: "",
        source_checked: None,
        source_geography: "",
        product_ids: &owners,
    };
    if let Some(expected) = input.revision {
        let event = super::calendar::events(state, user, project)
            .await?
            .into_iter()
            .find(|event| event.id == input.id)
            .ok_or(ApiError::NotFound)?;
        if event.product_ids != owners
            || event.yearly
            || !matches!(event.kind, EventType::Content | EventType::Campaign)
            || event.status == marketing_calendar::Status::Cancelled
        {
            return Err(ApiError::validation(
                "material",
                "Выберите событие этого объекта.",
            ));
        }
        if input.bind_existing
            && (input.date != event.date
                || !historical_options(&event, &current.options)
                    .iter()
                    .any(|option| option.row == content.row && option.platform == content.platform))
        {
            return Err(ApiError::validation(
                "material",
                "Формат, площадка и дата должны соответствовать выбранному событию.",
            ));
        }
        let previous = current.materials.iter().find(|row| row.id == input.id);
        // Keep the original calendar labels and existing details when a material
        // is re-approved or edited without changing those particular fields.
        let unchanged_placement = previous.is_some_and(|row| {
            row.content.row == content.row && row.content.platform == content.platform
        });
        let values = guru_db::calendar::EventValues {
            title: if previous.is_some_and(|row| row.content.headline == content.headline) {
                &event.title
            } else {
                values.title
            },
            details: if previous.is_some_and(|row| {
                row.content.description == content.description
                    && row.content.call_to_action == content.call_to_action
            }) {
                &event.details
            } else {
                values.details
            },
            tool: if unchanged_placement {
                &event.tool
            } else {
                values.tool
            },
            format: if unchanged_placement {
                &event.format
            } else {
                values.format
            },
            event_type: if unchanged_placement {
                event.kind.key()
            } else {
                values.event_type
            },
            ..values
        };
        if !input.bind_existing
            && event.has_history()
            && (event.date != input.date
                || event.tool != values.tool
                || event.format != values.format
                || event.kind.key() != values.event_type)
        {
            return Err(ApiError::validation(
                "material",
                "Дата и площадка подтверждённого события уже зафиксированы.",
            ));
        }
        if !input.bind_existing && event.preparation.is_some_and(|date| date > input.date) {
            return Err(ApiError::validation(
                "date",
                "Дата материала не может предшествовать подготовке.",
            ));
        }
        let edit = guru_db::implementation_creative::MaterialEdit {
            project,
            event: input.id,
            scope: &scope.key(),
            expected,
            creative: creative.id,
            data: &value,
            values: &values,
        };
        let ok = if input.bind_existing {
            guru_db::implementation_creative::link_historical_event(&state.pool, edit).await?
        } else {
            guru_db::implementation_creative::edit_material(&state.pool, edit).await?
        };
        if !ok {
            return Err(ApiError::Conflict(serde_json::Value::Null));
        }
    } else {
        if input.bind_existing {
            return Err(ApiError::validation(
                "material",
                "Выберите существующее событие.",
            ));
        }
        guru_db::implementation_creative::add_material(
            &state.pool,
            project,
            input.id,
            creative.id,
            &value,
            &values,
        )
        .await?;
    }
    Ok(Json(view(state, user, project, scope).await?))
}

#[utoipa::path(get,path="/api/projects/{id}/implementation/plan/materials",tag="implementation", params(("id"=Uuid,Path)), responses((status=200,body=MaterialPlan),(status=401,body=ErrorBody),(status=404,body=ErrorBody)))]
pub async fn get_company_materials(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<MaterialPlan>> {
    Ok(Json(view(&state, &user, id, Scope::Company).await?))
}
#[utoipa::path(put,path="/api/projects/{id}/implementation/plan/materials",tag="implementation", params(("id"=Uuid,Path)),request_body=MaterialInput,responses((status=200,body=MaterialPlan),(status=401,body=ErrorBody),(status=404,body=ErrorBody),(status=409,body=ErrorBody),(status=422,body=ErrorBody)))]
pub async fn save_company_material(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<MaterialInput>,
) -> ApiResult<Json<MaterialPlan>> {
    save(&state, &user, id, Scope::Company, input).await
}
#[utoipa::path(get,path="/api/projects/{id}/products/{product_id}/implementation/plan/materials",tag="implementation", params(("id"=Uuid,Path),("product_id"=Uuid,Path)),responses((status=200,body=MaterialPlan),(status=401,body=ErrorBody),(status=404,body=ErrorBody)))]
pub async fn get_product_materials(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<MaterialPlan>> {
    Ok(Json(
        view(&state, &user, id, Scope::Product(product)).await?,
    ))
}
#[utoipa::path(put,path="/api/projects/{id}/products/{product_id}/implementation/plan/materials",tag="implementation", params(("id"=Uuid,Path),("product_id"=Uuid,Path)),request_body=MaterialInput,responses((status=200,body=MaterialPlan),(status=401,body=ErrorBody),(status=404,body=ErrorBody),(status=409,body=ErrorBody),(status=422,body=ErrorBody)))]
pub async fn save_product_material(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<MaterialInput>,
) -> ApiResult<Json<MaterialPlan>> {
    save(&state, &user, id, Scope::Product(product), input).await
}

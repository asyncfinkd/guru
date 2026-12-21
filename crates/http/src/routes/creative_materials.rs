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
    pub stage: Stage,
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
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HistoricalMaterial {
    pub id: Uuid,
    pub title: String,
    pub details: String,
    pub format: String,
    pub date: NaiveDate,
    pub revision: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MaterialPlan {
    pub creative: Option<implementation_creative::ApprovedCreative>,
    pub options: Vec<MaterialOption>,
    pub materials: Vec<MaterialView>,
    pub historical: Vec<HistoricalMaterial>,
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

fn options(disabled: &std::collections::BTreeSet<String>, scope: Scope) -> Vec<MaterialOption> {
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
        out.extend(platforms.into_iter().map(|platform| MaterialOption {
            row,
            stage: row.direction(),
            platform,
        }));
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

fn format_label(row: Row, platform: &str) -> String {
    let row = match row {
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
    };
    format!("{row} · {platform}")
}

async fn view(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    scope: Scope,
) -> ApiResult<MaterialPlan> {
    let creative = implementation_creative::view(state, user, project, scope).await?;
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
                Ok::<_, ApiError>(MaterialView {
                    id: row.id,
                    creative_id: row.creative_id,
                    content: serde_json::from_value(row.material.0)
                        .map_err(|error| ApiError::Internal(error.to_string()))?,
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
            Some(HistoricalMaterial {
                id: event.id,
                title: event.title,
                details: event.details,
                format: event.format,
                date: event.date,
                revision: DateTime::from_timestamp_micros(event.revision.parse().ok()?)?,
            })
        })
        .collect();
    Ok(MaterialPlan {
        historical,
        options: options(&disabled, scope),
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
        event_type: if content.row.is_format() {
            EventType::Content.key()
        } else {
            EventType::Campaign.key()
        },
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
        if !input.bind_existing
            && event.has_history()
            && (event.date != input.date
                || event.tool != tool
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

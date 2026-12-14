//! Gate 2 URL and measurement evidence for a company advertising page.

use axum::Json;
use axum::extract::{Path, Query, State};
use chrono::{DateTime, Utc};
use guru_db::company_page_traffic::{self as db, Observation};
use guru_domain::direct_ad_comparison::same_landing;
use guru_domain::metrika_company::{PrimaryGoal, goal_id_valid};
use guru_domain::product_utm::ProductUtmCheck;
use guru_domain::yandex::{ConnectionState, Source};
use serde::{Deserialize, Serialize};
use sqlx::types::Json as DbJson;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::company_rsya::{CompanyRsyaPage, company_pages};
use crate::routes::evaluation_landings::destination;
use crate::routes::product_traffic::{ProductDirectTracking, read_direct_tracking};
use crate::routes::starting_point::require_project;
use crate::routes::traffic_readiness::metrika_fields;
use crate::routes::yandex;

#[derive(Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompanyPageEvidenceSource {
    ControlView,
    Manual,
}

#[derive(Clone, Serialize, ToSchema)]
pub struct CompanyPageEvidence {
    pub source: CompanyPageEvidenceSource,
    pub checked_at: DateTime<Utc>,
}

#[derive(Serialize, ToSchema)]
pub struct CompanyPageTrafficCheck {
    pub page: CompanyRsyaPage,
    pub url_check: Option<ProductUtmCheck>,
    pub counter_id: Option<String>,
    pub goal: Option<PrimaryGoal>,
    pub counter_evidence: Option<CompanyPageEvidence>,
    pub action_evidence: Option<CompanyPageEvidence>,
}

#[derive(Deserialize, ToSchema)]
pub struct CompanyPageTrafficInput {
    pub page_key: String,
    pub page_url: String,
    pub check: CompanyPageTrafficInputCheck,
}

#[derive(Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CompanyPageTrafficInputCheck {
    Url,
    Counter {
        counter_id: String,
        confirmed: bool,
    },
    Action {
        counter_id: String,
        goal_id: String,
        confirmed: bool,
    },
}

#[derive(Deserialize, IntoParams)]
pub struct CompanyPageTrackingQuery {
    pub page_key: String,
}

struct Workspace {
    pages: Vec<CompanyRsyaPage>,
    observations: Vec<Observation>,
    counter: Option<String>,
    bound_counter: bool,
    goal: Option<PrimaryGoal>,
    control_view: Option<guru_db::metrika_company::ControlView>,
}

impl Workspace {
    async fn load(state: &AppState, user: &CurrentUser, project: Uuid) -> ApiResult<Self> {
        require_project(state, user, project).await?;
        let pool = &state.pool;
        let (pages, observations, fields, control_view, source) = tokio::try_join!(
            company_pages(state, user.id, project),
            async { Ok::<_, ApiError>(db::list(pool, project).await?) },
            metrika_fields(pool, user, project),
            async {
                Ok::<_, ApiError>(
                    guru_db::metrika_company::control_view(pool, user.id, project).await?,
                )
            },
            yandex::reload_view(state, user, project, Source::Metrika),
        )?;
        let counter = fields.counter_id.filter(|value| goal_id_valid(value));
        let bound_counter = source.state == ConnectionState::Connected
            && source
                .resource
                .as_ref()
                .is_some_and(|resource| Some(&resource.id) == counter.as_ref());
        let goal = fields
            .primary_goal
            .filter(|goal| Some(&goal.counter) == counter.as_ref() && goal_id_valid(&goal.id));
        Ok(Self {
            pages,
            observations,
            counter,
            bound_counter,
            goal,
            control_view,
        })
    }

    fn page(&self, key: &str) -> ApiResult<&CompanyRsyaPage> {
        self.pages
            .iter()
            .find(|page| page.key == key)
            .ok_or(ApiError::NotFound)
    }

    fn view(&self) -> Vec<CompanyPageTrafficCheck> {
        self.pages
            .iter()
            .map(|page| {
                let for_page = |kind| {
                    self.observations.iter().find(|row| {
                        row.confirmed
                            && row.kind == kind
                            && row.page_key == page.key
                            && row.page_url == page.url
                    })
                };
                let manual = |row: &Observation| CompanyPageEvidence {
                    source: CompanyPageEvidenceSource::Manual,
                    checked_at: row.checked_at,
                };
                let counter_evidence = self
                    .control_view
                    .as_ref()
                    .filter(|row| {
                        self.bound_counter
                            && row.status == "confirmed"
                            && row.hit_at.is_some()
                            && self.counter.as_ref() == Some(&row.counter_id)
                            && same_landing(&row.site, &page.url)
                    })
                    .and_then(|row| row.checked_at)
                    .map(|checked_at| CompanyPageEvidence {
                        source: CompanyPageEvidenceSource::ControlView,
                        checked_at,
                    })
                    .or_else(|| {
                        for_page("counter")
                            .filter(|row| row.counter_id == self.counter)
                            .map(manual)
                    });
                let action_evidence = for_page("action")
                    .filter(|row| {
                        row.counter_id == self.counter
                            && self
                                .goal
                                .as_ref()
                                .is_some_and(|goal| row.goal_id.as_ref() == Some(&goal.id))
                    })
                    .map(manual);
                CompanyPageTrafficCheck {
                    page: page.clone(),
                    url_check: for_page("url")
                        .and_then(|row| row.url_result.as_ref())
                        .and_then(|result| {
                            serde_json::from_value::<ProductUtmCheck>(result.0.clone()).ok()
                        })
                        .filter(|result| result.product_url == page.url),
                    counter_id: self.counter.clone(),
                    goal: self.goal.clone(),
                    counter_evidence,
                    action_evidence,
                }
            })
            .collect()
    }
}

#[utoipa::path(get, path = "/api/projects/{id}/traffic-readiness/company-direct-pages", tag = "traffic-readiness",
    params(("id" = Uuid, Path)), responses((status = 200, body = Vec<CompanyPageTrafficCheck>),
        (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_page_traffic(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
) -> ApiResult<Json<Vec<CompanyPageTrafficCheck>>> {
    Ok(Json(Workspace::load(&state, &user, project).await?.view()))
}

#[utoipa::path(post, path = "/api/projects/{id}/traffic-readiness/company-direct-pages", tag = "traffic-readiness",
    params(("id" = Uuid, Path)), request_body = CompanyPageTrafficInput,
    responses((status = 200, body = Vec<CompanyPageTrafficCheck>), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
pub async fn check_company_page_traffic(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Json(input): Json<CompanyPageTrafficInput>,
) -> ApiResult<Json<Vec<CompanyPageTrafficCheck>>> {
    let workspace = Workspace::load(&state, &user, project).await?;
    let page = workspace.page(&input.page_key)?;
    if input.page_url != page.url {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    let mut row = Observation {
        kind: String::new(),
        page_key: page.key.clone(),
        page_url: page.url.clone(),
        counter_id: None,
        goal_id: None,
        checked_at: Utc::now(),
        url_result: None,
        confirmed: false,
    };
    row.confirmed = match input.check {
        CompanyPageTrafficInputCheck::Url => {
            row.kind = "url".into();
            let result = guru_integrations::product_utm::check(&page.url).await;
            row.url_result = Some(DbJson(
                serde_json::to_value(result)
                    .map_err(|error| ApiError::Internal(error.to_string()))?,
            ));
            true
        }
        CompanyPageTrafficInputCheck::Counter {
            counter_id,
            confirmed,
        } => {
            if workspace.counter.as_ref() != Some(&counter_id) {
                return Err(ApiError::Conflict(serde_json::Value::Null));
            }
            row.kind = "counter".into();
            row.counter_id = Some(counter_id);
            confirmed
        }
        CompanyPageTrafficInputCheck::Action {
            counter_id,
            goal_id,
            confirmed,
        } => {
            if workspace.counter.as_ref() != Some(&counter_id)
                || workspace
                    .goal
                    .as_ref()
                    .is_none_or(|goal| goal.id != goal_id)
            {
                return Err(ApiError::Conflict(serde_json::Value::Null));
            }
            row.kind = "action".into();
            row.counter_id = Some(counter_id);
            row.goal_id = Some(goal_id);
            confirmed
        }
    };
    db::save(&state.pool, project, &row).await?;
    Ok(Json(Workspace::load(&state, &user, project).await?.view()))
}

#[utoipa::path(get, path = "/api/projects/{id}/traffic-readiness/company-direct-pages/tracking", tag = "traffic-readiness",
    params(("id" = Uuid, Path), CompanyPageTrackingQuery),
    responses((status = 200, body = ProductDirectTracking), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn get_company_page_tracking(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Query(query): Query<CompanyPageTrackingQuery>,
) -> ApiResult<Json<ProductDirectTracking>> {
    let workspace = Workspace::load(&state, &user, project).await?;
    let page = workspace.page(&query.page_key)?;
    let address = destination(&page.url).ok_or(ApiError::NotFound)?;
    let linked = guru_db::evaluation_landings::direct_for_company_page(
        &state.pool,
        project,
        &page.key,
        &address,
    )
    .await?;
    read_direct_tracking(
        &state,
        &user,
        project,
        linked,
        workspace.counter.as_deref(),
        workspace.goal.as_ref().map(|goal| goal.id.as_str()),
    )
    .await
    .map(Json)
}

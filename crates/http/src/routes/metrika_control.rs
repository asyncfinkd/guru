//! Gate 2 company Metrika step 1.4. The user opens a unique test URL in their browser.

use axum::Json;
use axum::extract::{Path, State};
use chrono::{DateTime, NaiveDateTime, TimeDelta, Utc};
use guru_db::metrika_company::{self as db, ControlView};
use guru_domain::metrika_company::goal_id_valid;
use guru_domain::yandex::{self as provider, ConnectionState, Source};
use guru_integrations::yandex::metrika::ControlPageview;
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::require_project;
use crate::routes::traffic_readiness::{company_site, metrika_fields};
use crate::routes::yandex;

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MetrikaControlStatus {
    SiteMissing,
    CounterMissing,
    AccessMissing,
    CounterMismatch,
    Idle,
    Waiting,
    Missing,
    Unavailable,
    Confirmed,
    Expired,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MetrikaControlView {
    pub status: MetrikaControlStatus,
    pub test_id: Option<Uuid>,
    pub test_url: Option<String>,
    pub counter_id: Option<String>,
    pub checked_at: Option<DateTime<Utc>>,
    /// Hit time in the counter's timezone, without an offset (`2026-12-21T20:59:00`).
    #[schema(value_type = Option<String>)]
    pub hit_at: Option<NaiveDateTime>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum MetrikaControlInput {
    Start,
    Check { test_id: Uuid },
}

struct Config {
    site: Url,
    counter: String,
}

impl Config {
    fn test_url(&self, id: Uuid) -> Url {
        let mut url = self.site.clone();
        url.query_pairs_mut()
            .append_pair("guru_control_view", &id.to_string());
        url
    }

    fn matches(&self, row: &ControlView) -> bool {
        self.site.as_str() == row.site && self.counter == row.counter_id
    }
}

fn page_url(value: &str) -> Option<Url> {
    provider::target(value)?;
    Url::parse(value)
        .ok()
        .filter(|url| matches!(url.scheme(), "http" | "https"))
        .or_else(|| Url::parse(&format!("https://{value}")).ok())
}

async fn configuration(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
) -> ApiResult<Result<Config, MetrikaControlStatus>> {
    use MetrikaControlStatus::*;
    let address = company_site(&state.pool, user, project).await?;
    let site = if address.starts_with('/') && !address.starts_with("//") {
        let profile = guru_db::profiles::get(&state.pool, user.id, project).await?;
        profile
            .and_then(|profile| profile.website)
            .and_then(|base| page_url(&base)?.join(&address).ok())
    } else {
        page_url(&address)
    };
    let Some(site) = site.filter(|url| {
        matches!(url.scheme(), "http" | "https")
            && url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none()
    }) else {
        return Ok(Err(SiteMissing));
    };
    let Some(counter) = metrika_fields(&state.pool, user, project)
        .await?
        .counter_id
        .filter(|id| goal_id_valid(id))
    else {
        return Ok(Err(CounterMissing));
    };
    let source = yandex::reload_view(state, user, project, Source::Metrika).await?;
    if source.error.as_deref() == Some("binding_mismatch") {
        return Ok(Err(CounterMismatch));
    }
    let Some(bound) = source
        .resource
        .filter(|_| source.state == ConnectionState::Connected)
    else {
        return Ok(Err(AccessMissing));
    };
    if counter != bound.id {
        return Ok(Err(CounterMismatch));
    }
    Ok(Ok(Config { site, counter }))
}

fn expired(row: &ControlView) -> bool {
    row.hit_at.is_none() && Utc::now() - row.started_at >= TimeDelta::days(2)
}

fn view(
    config: Result<Config, MetrikaControlStatus>,
    row: Option<ControlView>,
) -> MetrikaControlView {
    use MetrikaControlStatus::*;
    match config {
        Err(status) => MetrikaControlView {
            status,
            test_id: None,
            test_url: None,
            counter_id: None,
            checked_at: None,
            hit_at: None,
        },
        Ok(config) => {
            let row = row.filter(|row| config.matches(row));
            let status = match row.as_ref() {
                None => Idle,
                Some(row) if expired(row) => Expired,
                Some(row) => match row.status.as_str() {
                    "waiting" => Waiting,
                    "missing" => Missing,
                    "confirmed" => Confirmed,
                    _ => Unavailable,
                },
            };
            let test_id = row.as_ref().map(|row| row.test_id);
            MetrikaControlView {
                status,
                test_id,
                test_url: test_id.map(|id| config.test_url(id).into()),
                counter_id: Some(config.counter),
                checked_at: row.as_ref().and_then(|row| row.checked_at),
                hit_at: row.as_ref().and_then(|row| row.hit_at),
            }
        }
    }
}

/// Read the project's current control view, scoped to the current site and linked counter.
#[utoipa::path(get, path = "/api/projects/{id}/traffic-readiness/metrika/control-view", tag = "traffic-readiness",
    params(("id" = Uuid, Path)), responses((status = 200, body = MetrikaControlView), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_metrika_control_view(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
) -> ApiResult<Json<MetrikaControlView>> {
    require_project(&state, &user, project).await?;
    let config = configuration(&state, &user, project).await?;
    let row = db::control_view(&state.pool, user.id, project).await?;
    Ok(Json(view(config, row)))
}

/// Create a unique link or read evidence about its pageview from the linked counter.
#[utoipa::path(post, path = "/api/projects/{id}/traffic-readiness/metrika/control-view", tag = "traffic-readiness",
    params(("id" = Uuid, Path)), request_body = MetrikaControlInput,
    responses((status = 200, body = MetrikaControlView), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
pub async fn act_on_metrika_control_view(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Json(input): Json<MetrikaControlInput>,
) -> ApiResult<Json<MetrikaControlView>> {
    require_project(&state, &user, project).await?;
    let config = configuration(&state, &user, project).await?;
    let Ok(config) = config else {
        return Ok(Json(view(config, None)));
    };
    match input {
        MetrikaControlInput::Start => {
            let row = db::start_control_view(
                &state.pool,
                project,
                Uuid::new_v4(),
                config.site.as_str(),
                &config.counter,
            )
            .await?;
            Ok(Json(view(Ok(config), Some(row))))
        }
        MetrikaControlInput::Check { test_id } => {
            let previous = db::control_view(&state.pool, user.id, project)
                .await?
                .filter(|row| row.test_id == test_id && config.matches(row))
                .ok_or(ApiError::Conflict(serde_json::Value::Null))?;
            if expired(&previous) || previous.hit_at.is_some() {
                return Ok(Json(view(Ok(config), Some(previous))));
            }
            let result = check(&state, &user, project, &config, &previous).await;
            let (status, hit_at) = match result {
                Ok(ControlPageview::Confirmed(hit)) => ("confirmed", Some(hit)),
                Ok(ControlPageview::Waiting) => ("waiting", None),
                Ok(ControlPageview::Missing) => ("missing", None),
                Err(_) => ("unavailable", None),
            };
            db::finish_control_view_check(&state.pool, project, test_id, status, hit_at).await?;
            let config = configuration(&state, &user, project).await?;
            let current = db::control_view(&state.pool, user.id, project).await?;
            Ok(Json(view(config, current)))
        }
    }
}

async fn check(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    config: &Config,
    previous: &ControlView,
) -> ApiResult<ControlPageview> {
    let account = yandex::account(state, user, project, Source::Metrika).await?;
    if account.resource_id.as_deref() != Some(config.counter.as_str())
        || account.resource_target != provider::target(config.site.as_str())
        || account.access.as_deref() != Some("available")
    {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    let date = previous.started_at.date_naive();
    let earliest = date.pred_opt().unwrap_or(date);
    let url = config.test_url(previous.test_id);
    yandex::with_token(state, &account, |token| {
        let (yandex, counter, url) = (
            state.integrations.yandex.clone(),
            config.counter.clone(),
            url.clone(),
        );
        async move {
            yandex
                .metrika_control_pageview(&token, &counter, url.as_str(), earliest)
                .await
        }
    })
    .await
}

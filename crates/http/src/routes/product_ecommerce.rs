use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::product_yandex as db;
use guru_domain::metrika_landing::EcommerceTraffic;
use guru_domain::yandex::{Source, target};
use guru_integrations::yandex::metrika::{EcommerceQuery, EcommerceVisits};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::product_strategy::require_product;
use super::traffic_readiness::company_site;
use super::yandex::{account, connected_sources, with_token};
use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/products/{product_id}/metrika/ecommerce-item",
            get(get_item).put(confirm_item),
        )
        .route(
            "/projects/{id}/products/{product_id}/metrika/ecommerce-visits",
            get(get_visits),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EcommerceItemStatus {
    pub counter_id: Option<String>,
    pub item_id: Option<String>,
    pub confirmed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EcommerceItemInput {
    pub counter_id: String,
    /// The observed Ecommerce product ID. Null clears the existing association.
    pub item_id: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct EcommercePeriod {
    pub start: NaiveDate,
    pub end: NaiveDate,
    #[serde(default)]
    pub traffic: EcommerceTraffic,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EcommerceVisitTotals {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub counter_id: String,
    pub item_id: String,
    pub time_zone: String,
    pub detail_visits: Option<u64>,
    pub cart_visits: Option<u64>,
    pub purchase_visits: Option<u64>,
    pub sampled: bool,
    pub incomplete: bool,
}

async fn item_status(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Uuid,
) -> ApiResult<EcommerceItemStatus> {
    let counter_id = connected_sources(state, user, project)
        .await?
        .into_iter()
        .find(|(source, _)| *source == Source::Metrika)
        .and_then(|(_, resource)| resource);
    let saved = db::ecommerce_item(&state.pool, user.id, project, product)
        .await?
        .filter(|item| Some(&item.counter_id) == counter_id.as_ref());
    Ok(EcommerceItemStatus {
        counter_id,
        confirmed_at: saved.as_ref().map(|item| item.confirmed_at),
        item_id: saved.map(|item| item.item_id),
    })
}

#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/metrika/ecommerce-item",
    tag = "traffic-readiness", params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = EcommerceItemStatus), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody)))]
pub async fn get_item(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<EcommerceItemStatus>> {
    require_product(&state, &user, project, product).await?;
    Ok(Json(item_status(&state, &user, project, product).await?))
}

#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/metrika/ecommerce-item",
    tag = "traffic-readiness", params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    request_body = EcommerceItemInput,
    responses((status = 200, body = EcommerceItemStatus), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn confirm_item(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<EcommerceItemInput>,
) -> ApiResult<Json<EcommerceItemStatus>> {
    require_product(&state, &user, project, product).await?;
    let counter = super::metrika_goal::bound_counter(&state, &user, project).await?;
    if counter != input.counter_id {
        return Err(ApiError::Conflict(
            serde_json::json!({ "counter_id": counter }),
        ));
    }
    if let Some(item) = input.item_id {
        let item = item.trim();
        if item.is_empty() || item.chars().count() > 255 || item.chars().any(char::is_control) {
            return Err(ApiError::validation(
                "item_id",
                "Укажите ID товара из Ecommerce.",
            ));
        }
        let saved = db::save_ecommerce_item(&state.pool, project, product, &counter, item).await;
        if saved.as_ref().err().is_some_and(|error| {
            error
                .as_database_error()
                .is_some_and(|error| error.is_unique_violation())
        }) {
            return Err(ApiError::validation(
                "item_id",
                "Этот ID в данном счётчике уже связан с другим товаром.",
            ));
        }
        saved?;
    } else {
        db::clear_ecommerce_item(&state.pool, project, product).await?;
    }
    Ok(Json(item_status(&state, &user, project, product).await?))
}

#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/metrika/ecommerce-visits",
    tag = "evaluation", params(("id" = Uuid, Path), ("product_id" = Uuid, Path), EcommercePeriod),
    responses((status = 200, body = EcommerceVisitTotals), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 502, body = ErrorBody)))]
pub async fn get_visits(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, product)): Path<(Uuid, Uuid)>,
    Query(period): Query<EcommercePeriod>,
) -> ApiResult<Json<EcommerceVisitTotals>> {
    require_product(&state, &user, project, product).await?;
    if period.start > period.end
        || period.end >= Utc::now().date_naive()
        || (period.end - period.start).num_days() >= 366
    {
        return Err(ApiError::validation(
            "end",
            "Укажите завершённый период до 366 дней.",
        ));
    }
    let counter = super::metrika_goal::bound_counter(&state, &user, project).await?;
    let item = db::ecommerce_item(&state.pool, user.id, project, product)
        .await?
        .filter(|item| item.counter_id == counter)
        .ok_or(ApiError::Yandex {
            status: StatusCode::CONFLICT,
            code: "ecommerce_item_required",
            retry_after: None,
        })?;
    let site = company_site(&state.pool, &user, project).await?;
    let site = target(&site)
        .ok_or_else(|| ApiError::validation("website", "Сначала укажите сайт в Gate 0."))?;
    let url = url::Url::parse(&site).map_err(|error| ApiError::Internal(error.to_string()))?;
    let host = url.host_str().unwrap_or_default();
    let account = account(&state, &user, project, Source::Metrika).await?;
    let (time_zone, visits) = with_token(&state, &account, |token| {
        let metrika = state.integrations.yandex.clone();
        let (counter, item, site, host) = (
            counter.clone(),
            item.item_id.clone(),
            site.clone(),
            host.to_owned(),
        );
        async move {
            let zone = metrika.metrika_zone(&token, &counter, &site).await?;
            let query = EcommerceQuery {
                counter: &counter,
                item: &item,
                host: &host,
                start: &period.start.to_string(),
                end: &period.end.to_string(),
                traffic: period.traffic,
            };
            let visits = metrika.metrika_ecommerce_visits(&token, &query).await?;
            Ok((zone, visits))
        }
    })
    .await?;
    let EcommerceVisits {
        detail,
        add,
        purchase,
        sampled,
        data_lag,
    } = visits;
    let zone: chrono_tz::Tz = time_zone
        .parse()
        .map_err(|_| super::yandex::yerr(guru_integrations::yandex::YandexError::ApiSchema))?;
    let received_through = data_lag
        .and_then(|seconds| i64::try_from(seconds).ok())
        .and_then(chrono::TimeDelta::try_seconds)
        .and_then(|lag| Utc::now().checked_sub_signed(lag))
        .unwrap_or_else(Utc::now);
    let incomplete = period.end >= received_through.with_timezone(&zone).date_naive();
    Ok(Json(EcommerceVisitTotals {
        start: period.start,
        end: period.end,
        counter_id: counter,
        item_id: item.item_id,
        time_zone,
        detail_visits: detail.filter(|_| !incomplete),
        cart_visits: add.filter(|_| !incomplete),
        purchase_visits: purchase.filter(|_| !incomplete),
        sampled,
        incomplete,
    }))
}

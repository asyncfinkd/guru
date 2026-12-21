use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::product_yandex as db;
use guru_domain::metrika_landing::EcommerceTraffic;
use guru_domain::yandex::{Source, target};
use guru_integrations::yandex::metrika::{
    EcommerceMultiQuery, EcommerceQuery, EcommerceVisits, ObservedEcommerceItem,
};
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
            get(get_item).post(verify_items).put(confirm_item),
        )
        .route(
            "/projects/{id}/products/{product_id}/metrika/ecommerce-visits",
            get(get_visits),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EcommerceItemView {
    pub item_id: String,
    pub confirmed_at: DateTime<Utc>,
    pub source_start: Option<NaiveDate>,
    pub source_end: Option<NaiveDate>,
    pub source_host: Option<String>,
    pub observed_names: Vec<String>,
    pub current: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EcommerceItemStatus {
    pub counter_id: Option<String>,
    /// Kept for single-ID clients. Multiple IDs are represented only in items.
    pub item_id: Option<String>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub items: Vec<EcommerceItemView>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct EcommerceItemSelection {
    pub item_ids: Vec<String>,
    pub start: NaiveDate,
    pub end: NaiveDate,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EcommerceItemVerifyInput {
    pub counter_id: String,
    pub selection: EcommerceItemSelection,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EcommerceItemCandidate {
    pub item_id: String,
    pub observed: bool,
    pub names: Vec<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EcommerceItemVerification {
    pub counter_id: String,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub host: String,
    pub candidates: Vec<EcommerceItemCandidate>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EcommerceItemInput {
    pub counter_id: String,
    /// Single-ID clients verify against the most recent 90-day period. Null clears the current counter's associations
    /// when neither confirm_items nor remove_item_id is supplied.
    pub item_id: Option<String>,
    pub confirm_items: Option<EcommerceItemSelection>,
    pub expected_host: Option<String>,
    pub remove_item_id: Option<String>,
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
    pub item_id: Option<String>,
    pub item_ids: Vec<String>,
    pub time_zone: String,
    pub detail_visits: Option<u64>,
    pub cart_visits: Option<u64>,
    pub purchase_visits: Option<u64>,
    pub sampled: bool,
    pub incomplete: bool,
}

async fn site_host(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
) -> ApiResult<(String, String)> {
    let site = company_site(&state.pool, user, project).await?;
    let site = target(&site)
        .ok_or_else(|| ApiError::validation("website", "Сначала укажите сайт в Gate 0."))?;
    let host = url::Url::parse(&site)
        .map_err(|error| ApiError::Internal(error.to_string()))?
        .host_str()
        .unwrap_or_default()
        .to_owned();
    Ok((site, host))
}

async fn current_items(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Uuid,
    counter: &str,
    host: &str,
) -> ApiResult<Vec<db::EcommerceItem>> {
    Ok(
        db::ecommerce_items(&state.pool, user.id, project, product, counter)
            .await?
            .into_iter()
            .filter(|item| {
                item.source_host
                    .as_deref()
                    .is_none_or(|saved| saved == host)
            })
            .collect(),
    )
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
    let saved = if let Some(counter) = counter_id.as_deref() {
        let (_, host) = site_host(state, user, project).await?;
        db::ecommerce_items(&state.pool, user.id, project, product, counter)
            .await?
            .into_iter()
            .map(|item| {
                let current = item
                    .source_host
                    .as_deref()
                    .is_none_or(|saved| saved == host);
                EcommerceItemView {
                    item_id: item.item_id,
                    confirmed_at: item.confirmed_at,
                    source_start: item.source_start,
                    source_end: item.source_end,
                    source_host: item.source_host,
                    observed_names: item.observed_names,
                    current,
                }
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let active: Vec<_> = saved.iter().filter(|item| item.current).collect();
    Ok(EcommerceItemStatus {
        counter_id,
        confirmed_at: active.iter().map(|item| item.confirmed_at).max(),
        item_id: (active.len() == 1).then(|| active[0].item_id.clone()),
        items: saved,
    })
}

fn valid_item(item: &str) -> bool {
    !item.trim().is_empty() && item.chars().count() <= 255 && !item.chars().any(char::is_control)
}

fn validate_selection(selection: &EcommerceItemSelection) -> ApiResult<Vec<String>> {
    if selection.start > selection.end
        || selection.end > Utc::now().date_naive()
        || (selection.end - selection.start).num_days() >= 366
    {
        return Err(ApiError::validation(
            "end",
            "Укажите период источника до 366 дней.",
        ));
    }
    let ids: std::collections::BTreeSet<_> = selection
        .item_ids
        .iter()
        .map(|id| id.trim().to_owned())
        .collect();
    if ids.is_empty()
        || ids.len() > 100
        || ids.iter().any(|id| !valid_item(id))
        || ids.len() != selection.item_ids.len()
        || ids.iter().map(String::len).sum::<usize>() > 5000
    {
        return Err(ApiError::validation(
            "item_ids",
            "Укажите до 100 уникальных ID товара из Ecommerce (суммарно до 5000 байт).",
        ));
    }
    Ok(ids.into_iter().collect())
}

async fn inventory(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    counter: &str,
    host: &str,
    selection: &EcommerceItemSelection,
    ids: &[String],
) -> ApiResult<Vec<ObservedEcommerceItem>> {
    let acc = account(state, user, project, Source::Metrika).await?;
    with_token(state, &acc, |token| {
        let y = state.integrations.yandex.clone();
        let start = selection.start.to_string();
        let end = selection.end.to_string();
        async move {
            y.metrika_ecommerce_inventory(&token, counter, ids, host, &start, &end)
                .await
        }
    })
    .await
}

#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/metrika/ecommerce-item",
    tag = "traffic-readiness", params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    request_body = EcommerceItemVerifyInput,
    responses((status = 200, body = EcommerceItemVerification), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn verify_items(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<EcommerceItemVerifyInput>,
) -> ApiResult<Json<EcommerceItemVerification>> {
    require_product(&state, &user, project, product).await?;
    let counter = super::metrika_goal::bound_counter(&state, &user, project).await?;
    if counter != input.counter_id {
        return Err(ApiError::Conflict(
            serde_json::json!({"counter_id":counter}),
        ));
    }
    let ids = validate_selection(&input.selection)?;
    let (_, host) = site_host(&state, &user, project).await?;
    let observed = inventory(
        &state,
        &user,
        project,
        &counter,
        &host,
        &input.selection,
        &ids,
    )
    .await?;
    let candidates = ids
        .into_iter()
        .map(|item_id| {
            let found = observed.iter().find(|row| row.item_id == item_id);
            EcommerceItemCandidate {
                item_id,
                observed: found.is_some(),
                names: found.map(|row| row.names.clone()).unwrap_or_default(),
            }
        })
        .collect();
    Ok(Json(EcommerceItemVerification {
        counter_id: counter,
        start: input.selection.start,
        end: input.selection.end,
        host,
        candidates,
    }))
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
    let actions = [
        input.item_id.is_some(),
        input.confirm_items.is_some(),
        input.remove_item_id.is_some(),
    ]
    .into_iter()
    .filter(|present| *present)
    .count();
    if actions > 1 {
        return Err(ApiError::validation(
            "item_ids",
            "Выберите одно действие с привязкой.",
        ));
    }
    let replace_single = input.item_id.is_some();
    let selection = input.confirm_items.or_else(|| {
        input.item_id.map(|item| {
            let today = Utc::now().date_naive();
            EcommerceItemSelection {
                item_ids: vec![item],
                start: today - chrono::TimeDelta::days(90),
                end: today,
            }
        })
    });
    let saved = if let Some(selection) = selection {
        let ids = validate_selection(&selection)?;
        let (_, host) = site_host(&state, &user, project).await?;
        if !replace_single && input.expected_host.as_deref() != Some(&host) {
            return Err(ApiError::Conflict(serde_json::Value::Null));
        }
        // Do not trust a client-provided product name or previously rendered inventory.
        let observed = inventory(&state, &user, project, &counter, &host, &selection, &ids).await?;
        if observed.len() != ids.len() {
            return Err(ApiError::validation(
                "item_ids",
                "Метрика не подтвердила все выбранные ID в указанном периоде.",
            ));
        }
        let items: Vec<_> = observed
            .into_iter()
            .map(|item| (item.item_id, item.names))
            .collect();
        if super::metrika_goal::bound_counter(&state, &user, project).await? != counter
            || site_host(&state, &user, project).await?.1 != host
        {
            return Err(ApiError::Conflict(serde_json::Value::Null));
        }
        match db::add_ecommerce_items(
            &state.pool,
            project,
            product,
            &counter,
            db::EcommerceSource {
                start: selection.start,
                end: selection.end,
                host: &host,
                items: &items,
                replace_single,
            },
        )
        .await
        {
            Ok(true) => Ok(()),
            Ok(false) if replace_single => return Err(ApiError::Conflict(serde_json::Value::Null)),
            Ok(false) => {
                return Err(ApiError::validation(
                    "item_ids",
                    "Не более 100 ID на один товар и счётчик (суммарно до 5000 байт).",
                ));
            }
            Err(error) => Err(error),
        }
    } else if let Some(item) = input.remove_item_id {
        if !valid_item(&item) {
            return Err(ApiError::validation(
                "item_id",
                "Укажите ID товара из Ecommerce.",
            ));
        }
        db::clear_ecommerce_item(&state.pool, project, product, &counter, Some(item.trim())).await
    } else {
        db::clear_ecommerce_item(&state.pool, project, product, &counter, None).await
    };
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
    let (site, host) = site_host(&state, &user, project).await?;
    let items = current_items(&state, &user, project, product, &counter, &host).await?;
    let item_ids: Vec<_> = items.into_iter().map(|item| item.item_id).collect();
    if item_ids.is_empty() {
        return Err(ApiError::Yandex {
            status: StatusCode::CONFLICT,
            code: "ecommerce_item_required",
            retry_after: None,
        });
    }
    let account = account(&state, &user, project, Source::Metrika).await?;
    let (time_zone, visits) = with_token(&state, &account, |token| {
        let metrika = state.integrations.yandex.clone();
        let (counter, item_ids, site, host) = (
            counter.clone(),
            item_ids.clone(),
            site.clone(),
            host.clone(),
        );
        async move {
            let zone = metrika.metrika_zone(&token, &counter, &site).await?;
            let start = period.start.to_string();
            let end = period.end.to_string();
            let visits = if item_ids.len() == 1 {
                // Keep the existing single-ID #208 report and its unknown-versus-zero behavior.
                metrika
                    .metrika_ecommerce_visits(
                        &token,
                        &EcommerceQuery {
                            counter: &counter,
                            item: &item_ids[0],
                            host: &host,
                            start: &start,
                            end: &end,
                            traffic: period.traffic,
                        },
                    )
                    .await?
            } else {
                metrika
                    .metrika_ecommerce_multi_visits(
                        &token,
                        &EcommerceMultiQuery {
                            counter: &counter,
                            items: &item_ids,
                            host: &host,
                            start: &start,
                            end: &end,
                            traffic: period.traffic,
                        },
                    )
                    .await?
            };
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
        item_id: (item_ids.len() == 1).then(|| item_ids[0].clone()),
        item_ids,
        time_zone,
        detail_visits: detail.filter(|_| !incomplete),
        cart_visits: add.filter(|_| !incomplete),
        purchase_visits: purchase.filter(|_| !incomplete),
        sampled,
        incomplete,
    }))
}

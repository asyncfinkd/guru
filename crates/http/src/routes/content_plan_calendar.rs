//! Gate 3 «Реализация» · «Визуализация идей контент-плана · Компания» (docs/domain/02-gates-3-5.md «Визуализация идей
//! контент-плана · Компания»): «Что нужно сделать» and «Недельный календарь идей» over the content plan's activities
//! and the company blog articles. Activity days are changed through the plan (`PATCH …/plan/activities/{activity}`);
//! article days here. «Визуализация идей контент-плана · Продукт/Услуга» reads a product's plan under
//! `/products/{product_id}/…`: its activities only (SEO articles belong to the company blog).

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use chrono::{Duration, NaiveDate};
use guru_domain::content_plan::{
    Kind, PeriodUnit, Platform, Priority, Row, Topic, VolumeLine, activity_available,
};
use guru_domain::content_plan_calendar::{
    self as domain, Campaign, Coverage, DateOption, Item, MAIN_WEEKLY, STRATEGY_TOPICS, Source,
};
use guru_domain::implementation_blog::ArticleField;
use guru_domain::implementation_message::Scope;
use guru_domain::marketing_calendar::{EventType, Status as CalendarStatus};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::content_plan::{context, period_and_base, plan_scope};
use crate::routes::content_plan_paid::{self, PlanPaidDates, PlanPaidVisualization};
use crate::routes::implementation::require_scope;
use crate::routes::implementation_blog::articles;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/implementation/plan/visualization",
            get(get_plan_visualization),
        )
        .route(
            "/projects/{id}/products/{product_id}/implementation/plan/visualization",
            get(get_product_plan_visualization),
        )
        .route(
            "/projects/{id}/implementation/plan/articles/{article}",
            put(set_plan_article_date),
        )
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct VisualizationQuery {
    /// «Приоритеты продвижения» of the plan (default «Обязательный минимум»).
    pub priority: Option<Priority>,
    /// A day of the week to show (default: the current week).
    pub week: Option<NaiveDate>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanSummaryRowView {
    pub row: Row,
    /// «Базовый план», else «Дополнительно».
    pub base: bool,
    /// «План».
    pub plan: VolumeLine,
    /// «В банке».
    pub bank: u32,
    /// «Запланировано».
    pub planned: u32,
    /// «Запланировано» counts days («N дн.»).
    pub days: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanQuarterView {
    /// 1–4.
    pub quarter: u32,
    pub year: i32,
    /// Published main publications of the quarter (publications are not ported: 0).
    pub published: u32,
    pub target: u32,
    /// «Осталось».
    pub left: u32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanFormatPair {
    pub row: Row,
    pub platform: Platform,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanCalendarItem {
    pub source: Source,
    pub id: Uuid,
    pub row: Row,
    pub kind: Kind,
    /// Activities: «Идея №N».
    pub number: Option<u32>,
    /// Articles: «Главный заголовок статьи» (empty = «Статья без названия»).
    pub title: String,
    pub date: Option<NaiveDate>,
    /// «День активности».
    pub options: Vec<DateOption>,
}

/// A publication from the project's shared marketing calendar. Its date and status remain owned by that calendar.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PlanCalendarPublication {
    pub id: Uuid,
    pub title: String,
    pub format: String,
    pub row: Option<Row>,
    pub status: CalendarStatus,
    pub date: NaiveDate,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub creative_material: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanCalendarDay {
    pub date: NaiveDate,
    pub items: Vec<PlanCalendarItem>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub publications: Vec<PlanCalendarPublication>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub prepared_ads: Vec<PlanCalendarPublication>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanWeekOption {
    /// Monday.
    pub start: NaiveDate,
    /// Sunday.
    pub end: NaiveDate,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanWeekView {
    /// Monday of the shown week.
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub previous: NaiveDate,
    pub next: NaiveDate,
    /// Base publication coverage specifically for the selected week.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage: Option<Coverage>,
    /// «Неделя» choices; `null` = a date field (more than 52 weeks).
    pub options: Option<Vec<PlanWeekOption>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanVisualization {
    pub priority: Priority,
    /// «N идей»: formulated format ideas (AI-made on live, not ported: 0).
    pub ideas: u32,
    /// «Запланировано в базовом объёме».
    pub coverage: Coverage,
    pub product_paid: Option<PlanPaidVisualization>,
    /// «Формат / активность» (empty for «Масштабирование»).
    pub summary: Vec<PlanSummaryRowView>,
    pub quarter: PlanQuarterView,
    /// «В банке».
    pub bank_total: u32,
    /// «Форматы без использования».
    pub unused_pairs: Vec<PlanFormatPair>,
    /// «Темы без использования».
    pub stale_topics: Vec<Topic>,
    pub week: PlanWeekView,
    /// «Банк идей».
    pub bank: Vec<PlanCalendarItem>,
    /// Monday … Sunday.
    pub days: Vec<PlanCalendarDay>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlanArticleDateInput {
    /// `null` moves the article to the idea bank.
    pub scheduled_date: Option<NaiveDate>,
}

/// «Визуализация идей контент-плана · Компания» for the plan's priority and a week.
#[utoipa::path(get, path = "/api/projects/{id}/implementation/plan/visualization", tag = "implementation",
    params(("id" = Uuid, Path), VisualizationQuery),
    responses((status = 200, body = PlanVisualization), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_plan_visualization(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(query): Query<VisualizationQuery>,
) -> ApiResult<Json<PlanVisualization>> {
    visualization(&state, &user, id, Scope::Company, query).await
}

/// «Визуализация идей контент-плана · Продукт/Услуга»: the product plan's activities for its priority and a week.
#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/implementation/plan/visualization", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), VisualizationQuery),
    responses((status = 200, body = PlanVisualization), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_plan_visualization(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Query(query): Query<VisualizationQuery>,
) -> ApiResult<Json<PlanVisualization>> {
    visualization(&state, &user, id, Scope::Product(product_id), query).await
}

async fn visualization(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    scope: Scope,
    query: VisualizationQuery,
) -> ApiResult<Json<PlanVisualization>> {
    require_scope(state, user, id, scope).await?;
    let priority = query.priority.unwrap_or_default();
    let ctx = context(state, user, id, scope).await?;
    let (period, base) = period_and_base(ctx.settings.as_ref(), &ctx.disabled);
    let level = plan_scope(scope);
    let today = chrono::Utc::now().date_naive();
    let start = query
        .week
        .map_or_else(|| domain::default_week(today, &period), domain::week_start);
    let week = domain::week_days(start);
    let product_paid = match scope {
        Scope::Company => None,
        Scope::Product(product) => Some(
            content_plan_paid::visualization(
                state,
                user,
                id,
                product,
                &ctx.disabled,
                PlanPaidDates {
                    start,
                    end: week[6],
                },
            )
            .await?,
        ),
    };

    // Activities keep their planning number; articles follow in creation order.
    let mut numbers = HashMap::new();
    let mut items: Vec<Item> = Vec::new();
    for (index, a) in ctx
        .activities
        .iter()
        .enumerate()
        .filter(|(_, activity)| activity_available(activity, level, &ctx.disabled))
    {
        numbers.insert(a.id, index as u32 + 1);
        items.push(Item {
            source: Source::Activity,
            id: a.id,
            row: a.row,
            kind: a.row.kind().unwrap_or(Kind::Owned),
            date: a.scheduled,
        });
    }
    let mut titles = HashMap::new();
    // «Блог · Компания» articles join the company calendar only (legacy `g4CompanyPromotionBlogCalendar`).
    let blog = match scope {
        Scope::Company => {
            articles(guru_db::implementation_blog::list(&state.pool, user.id, id).await?)
        }
        Scope::Product(_) => Vec::new(),
    };
    let own: HashMap<Uuid, Option<NaiveDate>> = if blog.is_empty() {
        HashMap::new()
    } else {
        guru_db::content_plan::article_dates(&state.pool, user.id, id)
            .await?
            .into_iter()
            .map(|d| (d.article_id, d.scheduled_date))
            .collect()
    };
    for article in blog {
        let date = domain::article_date(
            own.get(&article.id).copied(),
            article.get(ArticleField::PublicationDate),
        );
        let summary = match article.get(ArticleField::Summary) {
            "" => article.get(ArticleField::Introduction),
            s => s,
        };
        if !domain::article_listed(
            article.get(ArticleField::Title),
            summary,
            article.get(ArticleField::PublicUrl),
            date,
        ) {
            continue;
        }
        titles.insert(
            article.id,
            article.get(ArticleField::Title).trim().to_owned(),
        );
        items.push(Item {
            source: Source::Article,
            id: article.id,
            row: Row::Article,
            kind: Kind::Owned,
            date,
        });
    }

    // The shared calendar is the source of truth for saved publications. Never copy them into plan activities.
    let events = super::calendar::events(state, user, id).await?;
    let material_ids: std::collections::HashSet<_> =
        guru_db::implementation_creative::calendar_material_ids(&state.pool, id)
            .await?
            .into_iter()
            .collect();
    let publication_start = period.start.min(start);
    let publication_end = period.end.max(week[6]);
    let publications: Vec<_> = events
        .iter()
        .filter(|event| {
            event.kind == EventType::Content
                && match scope {
                    Scope::Company => event.product_ids.is_empty(),
                    Scope::Product(product) => event.product_ids.contains(&product),
                }
        })
        .flat_map(|event| {
            let row = domain::publication_row(&event.format);
            let creative_material = material_ids.contains(&event.id);
            event
                .days(publication_start, publication_end)
                .into_iter()
                .map(move |date| PlanCalendarPublication {
                    id: event.id,
                    title: event.title.clone(),
                    format: event.format.clone(),
                    row,
                    status: event.status_on(date),
                    date,
                    creative_material,
                })
        })
        .collect();
    let prepared_ads: Vec<_> = events
        .iter()
        .filter(|event| {
            event.kind == EventType::Campaign
                && material_ids.contains(&event.id)
                && match scope {
                    Scope::Company => event.product_ids.is_empty(),
                    Scope::Product(product) => event.product_ids.contains(&product),
                }
        })
        .flat_map(|event| {
            event
                .days(start, week[6])
                .into_iter()
                .map(move |date| PlanCalendarPublication {
                    id: event.id,
                    title: event.title.clone(),
                    format: event.format.clone(),
                    row: None,
                    status: event.status_on(date),
                    date,
                    creative_material: true,
                })
        })
        .collect();
    let publication_items = publications.iter().filter_map(|publication| {
        if publication.status == CalendarStatus::Cancelled {
            return None;
        }
        let row = publication.row?;
        Some(Item {
            source: Source::CalendarEvent,
            id: publication.id,
            row,
            kind: Kind::Owned,
            date: Some(publication.date),
        })
    });
    let mut counted = items.clone();
    counted.extend(
        publication_items
            .clone()
            .filter(|item| domain::in_period(item.date, &period)),
    );
    let week_coverage = if period.start == start && period.end == week[6] {
        None
    } else {
        let week_period = guru_domain::content_plan::period(1, PeriodUnit::Week, start);
        let mut weekly_items = items.clone();
        weekly_items.extend(publication_items);
        Some(domain::coverage(&weekly_items, base, &week_period))
    };

    let view = |item: &Item| PlanCalendarItem {
        source: item.source,
        id: item.id,
        row: item.row,
        kind: item.kind,
        number: numbers.get(&item.id).copied(),
        title: titles.get(&item.id).cloned().unwrap_or_default(),
        date: item.date,
        options: domain::date_options(&week, &period, item.date),
    };
    let bank: Vec<PlanCalendarItem> = items
        .iter()
        .filter(|i| domain::in_bank(i, &period))
        .map(view)
        .collect();
    let days = week
        .iter()
        .map(|day| PlanCalendarDay {
            date: *day,
            items: items
                .iter()
                .filter(|i| i.date == Some(*day) && !domain::in_bank(i, &period))
                .map(view)
                .collect(),
            publications: publications
                .iter()
                .filter(|publication| publication.date == *day)
                .cloned()
                .collect(),
            prepared_ads: prepared_ads
                .iter()
                .filter(|material| material.date == *day)
                .cloned()
                .collect(),
        })
        .collect();
    let (quarter, year) = domain::quarter(start);
    let target = domain::quarter_target(MAIN_WEEKLY);
    // Publications are not ported: nothing is published yet.
    let published = 0;

    let mut coverage = domain::coverage(&counted, base, &period);
    if product_paid.is_some() && coverage.campaign == Campaign::NotConfirmed {
        coverage.campaign = Campaign::ByPlacement;
    }
    Ok(Json(PlanVisualization {
        priority,
        ideas: 0,
        coverage,
        product_paid,
        summary: domain::summary(&counted, base, priority, &period, level, &ctx.disabled)
            .into_iter()
            .map(|r| PlanSummaryRowView {
                row: r.row,
                base: r.base,
                plan: r.plan,
                bank: r.bank,
                planned: r.planned,
                days: r.days,
            })
            .collect(),
        quarter: PlanQuarterView {
            quarter,
            year,
            published,
            target,
            left: target.saturating_sub(published),
        },
        bank_total: bank.len() as u32,
        unused_pairs: domain::format_pairs()
            .into_iter()
            .map(|(row, platform)| PlanFormatPair { row, platform })
            .collect(),
        stale_topics: STRATEGY_TOPICS.to_vec(),
        week: PlanWeekView {
            start,
            end: week[6],
            previous: start - Duration::weeks(1),
            next: start + Duration::weeks(1),
            coverage: week_coverage,
            options: domain::week_options(&period, start).map(|weeks| {
                weeks
                    .into_iter()
                    .map(|start| PlanWeekOption {
                        start,
                        end: start + Duration::days(6),
                    })
                    .collect()
            }),
        },
        bank,
        days,
    }))
}

/// «День активности» of a blog article in «Недельный календарь идей» (`null` = «Банк идей»).
#[utoipa::path(put, path = "/api/projects/{id}/implementation/plan/articles/{article}", tag = "implementation",
    request_body = PlanArticleDateInput, params(("id" = Uuid, Path), ("article" = Uuid, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_plan_article_date(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, article)): Path<(Uuid, Uuid)>,
    Json(input): Json<PlanArticleDateInput>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    if guru_db::content_plan::set_article_date(&state.pool, id, article, input.scheduled_date)
        .await?
    {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

//! «Стратегическая основа · Компания»: a read-only summary of the company strategy blocks.
//! Rules: docs/domain/01-gates-0-2.md «Стратегическая основа · Компания».

use std::collections::HashSet;

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::NaiveDate;
use guru_domain::foundation as domain;
use guru_domain::gate0::BlockStatus as Status;
use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::audience::{OfferVersion, offer_history};
use crate::routes::goals::GoalMetric;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/company-foundation",
        get(get_company_foundation),
    )
}

/// A single-value row («Цель бренда», «Позиционирование», «УТП · Компания»).
#[derive(Debug, Serialize, ToSchema)]
pub struct FoundationValue {
    pub value: String,
    pub status: BlockStatus,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FoundationGoal {
    pub id: Uuid,
    pub primary: bool,
    pub value: String,
    pub metric: Option<GoalMetric>,
    pub target_value: Option<Decimal>,
    pub deadline: Option<NaiveDate>,
    pub budget: Option<Decimal>,
    pub allowed_cost: Option<Decimal>,
    pub status: BlockStatus,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FoundationSegment {
    pub id: Uuid,
    pub primary: bool,
    pub value: String,
    pub status: BlockStatus,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FoundationOffer {
    pub id: Uuid,
    /// The linked segment's name, «Основной сегмент», «Дополнительный сегмент N», «Сегмент архивирован» or
    /// «Сегмент не выбран».
    pub segment_label: String,
    pub value: String,
    pub cta_primary: String,
    pub cta_secondary: String,
    pub cta_alternative: String,
    pub status: BlockStatus,
    /// Versions of the unified offer and each CTA, oldest first («История оффера», «История: <CTA>»).
    pub history: Vec<OfferVersion>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyFoundation {
    pub status: BlockStatus,
    pub brand_purpose: FoundationValue,
    /// Active goals, the primary first.
    pub goals: Vec<FoundationGoal>,
    /// Active segments, the primary first.
    pub segments: Vec<FoundationSegment>,
    pub positioning: FoundationValue,
    /// `not_required` → «Необязательно».
    pub usp: FoundationValue,
    /// Primary segment's offers first, then other active segments', then the rest; by creation.
    pub offers: Vec<FoundationOffer>,
    /// Confirmed company phrases.
    pub keywords: Vec<String>,
    /// «0 ключевых слов».
    pub keyword_count: String,
}

fn text(v: &Option<String>) -> String {
    v.as_deref().map(str::trim).unwrap_or_default().to_owned()
}

#[utoipa::path(get, path = "/api/projects/{id}/company-foundation", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyFoundation), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_foundation(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<CompanyFoundation>> {
    require_project(&state, &user, project_id).await?;
    Ok(Json(build(&state, &user, project_id).await?))
}

/// The company foundation of a project open to the user (also read by «Что мы доносим до клиента»).
pub(crate) async fn build(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
) -> ApiResult<CompanyFoundation> {
    let pool = &state.pool;
    let (uid, pid) = (user.id, project_id);

    let brand_row = guru_db::brand::get(pool, uid, pid).await?;
    let brand = crate::routes::brand::domain_of(brand_row.as_ref());
    let brand_status = guru_domain::brand::status(&brand);

    let mut goal_rows: Vec<_> = guru_db::goals::list(pool, uid, pid)
        .await?
        .into_iter()
        .filter(|g| g.archived_at.is_none())
        .collect();
    goal_rows.sort_by_key(|g| !g.is_primary);
    let goal_fields: Vec<_> = goal_rows
        .iter()
        .map(crate::routes::goals::fields_of)
        .collect();
    let active_goals: Vec<_> = goal_fields
        .iter()
        .zip(&goal_rows)
        .map(|(fields, g)| guru_domain::goal::ActiveGoal {
            fields,
            is_primary: g.is_primary,
        })
        .collect();
    let goal_status = guru_domain::goal::status(&active_goals);

    let mut segment_rows: Vec<_> = guru_db::segments::list(pool, uid, pid).await?;
    let archived: HashSet<Uuid> = segment_rows
        .iter()
        .filter(|s| s.archived_at.is_some())
        .map(|s| s.id)
        .collect();
    segment_rows.retain(|s| s.archived_at.is_none());
    segment_rows.sort_by_key(|s| !s.is_primary);
    let segment_fields: Vec<_> = segment_rows
        .iter()
        .map(crate::routes::segments::fields_of)
        .collect();
    let active: HashSet<Uuid> = segment_rows.iter().map(|s| s.id).collect();
    let primary_segment = segment_rows.iter().find(|s| s.is_primary).map(|s| s.id);

    let positioning_row = guru_db::positioning::get(pool, uid, pid).await?;
    let positioning = crate::routes::positioning::domain_of(positioning_row.as_ref());
    let positioning_status = guru_domain::positioning::status(&positioning);
    let usp = crate::routes::usp::domain_of(guru_db::usp::current(pool, uid, pid).await?.as_ref());

    let mut offer_rows = guru_db::offers::list(pool, uid, pid).await?;
    offer_rows.sort_by_key(|o| {
        (
            domain::offer_rank(o.segment_id, primary_segment, &active),
            o.created_at,
        )
    });
    let offers: Vec<_> = offer_rows
        .iter()
        .map(crate::routes::offers::domain_of)
        .collect();
    let versions = guru_db::audience::versions(pool, uid, pid).await?;

    let keyword_rows = guru_db::keywords::list(pool, uid, pid, None).await?;
    let keywords: Vec<String> = keyword_rows
        .iter()
        .filter(|k| k.status == "confirmed" && !k.value.trim().is_empty())
        .map(|k| k.value.trim().to_owned())
        .collect();
    let keyword_total = keyword_rows
        .iter()
        .filter(|k| !k.value.trim().is_empty())
        .count();

    let segment_label = |id: Option<Uuid>| -> String {
        match id.and_then(|id| segment_rows.iter().position(|s| s.id == id)) {
            Some(i) => {
                let s = &segment_rows[i];
                let name = text(&s.name);
                if !name.is_empty() {
                    name
                } else if s.is_primary {
                    "Основной сегмент".to_owned()
                } else {
                    let n = segment_rows[..=i].iter().filter(|x| !x.is_primary).count();
                    format!("Дополнительный сегмент {n}")
                }
            }
            None if id.is_some_and(|id| archived.contains(&id)) => "Сегмент архивирован".to_owned(),
            None => "Сегмент не выбран".to_owned(),
        }
    };

    let status = domain::status(
        &active,
        &offers,
        &[
            brand_status,
            guru_domain::segment::status(&segment_fields),
            positioning_status,
            guru_domain::offer::status(&offers, &active),
            goal_status,
        ],
        keyword_total,
    );
    let filled = |v: &Option<String>| !text(v).is_empty();
    Ok(CompanyFoundation {
        status: status.into(),
        brand_purpose: FoundationValue {
            value: text(&brand.unified),
            status: domain::row_status(brand_status != Status::NotStarted, filled(&brand.unified))
                .into(),
        },
        goals: goal_rows
            .iter()
            .zip(&goal_fields)
            .map(|(g, f)| FoundationGoal {
                id: g.id,
                primary: g.is_primary,
                value: text(&g.description),
                metric: f.metric.map(GoalMetric::from),
                target_value: g.target_value,
                deadline: g.deadline,
                budget: g.budget,
                allowed_cost: g.allowed_cost,
                status: domain::row_status(f.filled() > 0, f.filled() == 6).into(),
            })
            .collect(),
        segments: segment_rows
            .iter()
            .zip(&segment_fields)
            .map(|(s, f)| FoundationSegment {
                id: s.id,
                primary: s.is_primary,
                value: text(&s.unified),
                status: domain::row_status(f.filled() > 0, f.filled() == 7).into(),
            })
            .collect(),
        positioning: FoundationValue {
            value: text(&positioning.unified),
            status: domain::row_status(
                positioning_status != Status::NotStarted,
                filled(&positioning.unified),
            )
            .into(),
        },
        usp: FoundationValue {
            value: text(&usp.unified),
            status: guru_domain::usp::status(&usp).into(),
        },
        offers: offer_rows
            .iter()
            .zip(&offers)
            .map(|(r, o)| FoundationOffer {
                id: r.id,
                segment_label: segment_label(r.segment_id),
                value: text(&r.unified),
                cta_primary: text(&r.cta_primary),
                cta_secondary: text(&r.cta_secondary),
                cta_alternative: text(&r.cta_alternative),
                status: domain::row_status(
                    guru_domain::offer::touched(o),
                    guru_domain::offer::complete(o, &active),
                )
                .into(),
                history: offer_history(&versions, r.id),
            })
            .collect(),
        keyword_count: domain::keyword_count_label(keywords.len()),
        keywords,
    })
}

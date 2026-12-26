//! «Стратегическая основа · Продукт/Услуга»: a read-only summary of the selected product's strategy.
//! Rules: docs/domain/01-gates-0-2.md «Стратегическая основа · Продукт/Услуга».

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use guru_domain::foundation as domain;
use guru_domain::intent::{self, Intent, PageKind};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::foundation::FoundationValue;
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::BlockStatus;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/products/{product_id}/foundation",
        get(get_product_foundation),
    )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FoundationJtbd {
    pub id: Uuid,
    /// The first JTBD: «Основной JTBD».
    pub primary: bool,
    pub text: String,
    /// Phrases assigned to this JTBD in Gate 1 product demand.
    pub final_count: usize,
}

/// A chosen company segment with a unified wording.
#[derive(Debug, Serialize, ToSchema)]
pub struct FoundationProductSegment {
    pub id: Uuid,
    /// Its name, else «Основной сегмент» / «Дополнительный сегмент N».
    pub label: String,
    pub value: String,
    pub status: BlockStatus,
    /// «Кто».
    pub who: String,
    /// «Потребность».
    pub need: String,
    /// «География».
    pub geography: String,
    /// «Ценности».
    pub values: String,
    /// «Поведение».
    pub behavior: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FoundationIntent {
    /// The badge without «+N»; empty for «—».
    pub value: String,
    pub secondary: Vec<Intent>,
    pub status: BlockStatus,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FoundationProductOffer {
    pub value: String,
    pub cta_primary: String,
    pub cta_secondary: String,
    pub cta_alternative: String,
    pub status: BlockStatus,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FoundationPositioning {
    pub value: String,
    pub status: BlockStatus,
    /// No own record: the company's («Весь проект»).
    pub inherited: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductFoundation {
    pub product_name: String,
    /// JTBD with a filled sentence, in creation order.
    pub jtbd: Vec<FoundationJtbd>,
    /// Chosen company segments with a unified wording, primary first.
    pub segments: Vec<FoundationProductSegment>,
    pub intent: FoundationIntent,
    pub usp: FoundationValue,
    /// The first offer.
    pub offer: FoundationProductOffer,
    pub name: FoundationValue,
    /// The approved description.
    pub description: FoundationValue,
    /// The product page URL from «Платформа».
    pub landing: FoundationValue,
    pub positioning: FoundationPositioning,
}

fn text(v: &Option<String>) -> String {
    v.as_deref().map(str::trim).unwrap_or_default().to_owned()
}

/// Ready when filled, else not started (single-value rows).
fn value(v: String) -> FoundationValue {
    let status = domain::row_status(!v.is_empty(), !v.is_empty()).into();
    FoundationValue { value: v, status }
}

#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/foundation", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductFoundation), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_foundation(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductFoundation>> {
    require_product(&state, &user, project_id, product_id).await?;
    let mut foundation = build(&state, &user, project_id, product_id).await?;
    if !foundation.jtbd.is_empty() {
        let counts = super::product_demand::load(&state, &user, project_id, product_id)
            .await?
            .jtbd_counts();
        foundation.jtbd.retain_mut(|jtbd| {
            let Some(&count) = counts.get(&jtbd.id) else {
                return false;
            };
            jtbd.final_count = count;
            true
        });
    }
    Ok(Json(foundation))
}

/// Strategy values reused by Gate 3. Only the public foundation response reads demand counts.
pub(crate) async fn build(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    product_id: Uuid,
) -> ApiResult<ProductFoundation> {
    let pool = &state.pool;
    let (uid, pid) = (user.id, project_id);

    let product = guru_db::catalog::list_products(pool, uid, pid)
        .await?
        .into_iter()
        .find(|p| p.id == product_id)
        .ok_or(ApiError::NotFound)?;

    let jtbd: Vec<FoundationJtbd> = guru_db::jtbd::list(pool, uid, pid, product_id)
        .await?
        .unwrap_or_default()
        .iter()
        .enumerate()
        .filter_map(|(i, j)| {
            let text = crate::routes::jtbd::domain_of(j).sentence(false);
            (!text.trim().is_empty()).then_some(FoundationJtbd {
                id: j.id,
                primary: i == 0,
                text,
                final_count: 0,
            })
        })
        .collect();

    let mut segments: Vec<_> = guru_db::segments::list(pool, uid, pid)
        .await?
        .into_iter()
        .filter(|s| s.archived_at.is_none())
        .collect();
    segments.sort_by_key(|s| !s.is_primary);
    let active: Vec<Uuid> = segments.iter().map(|s| s.id).collect();
    let selection = guru_db::product_strategy::selection(pool, uid, pid, product_id).await?;
    let used = guru_domain::product::resolve_segments(
        &active,
        selection.as_ref().and_then(|r| r.segment_ids.as_deref()),
    );
    let mut additional = 0;
    let mut segment_rows = Vec::new();
    for s in &segments {
        if !s.is_primary {
            additional += 1;
        }
        let unified = text(&s.unified);
        if !used.contains(&s.id) || unified.is_empty() {
            continue;
        }
        segment_rows.push(FoundationProductSegment {
            id: s.id,
            label: domain::segment_display_name(
                s.name.as_deref().unwrap_or(""),
                s.is_primary,
                additional,
            ),
            value: unified,
            status: BlockStatus::Ready,
            who: text(&s.demographics),
            need: text(&s.need_response),
            geography: text(&s.geography),
            values: text(&s.psychographics),
            behavior: text(&s.behavior),
        });
    }

    let marketing = guru_db::marketing::get(pool, uid, pid).await?;
    let (_, _, platform) = crate::routes::marketing::entries(marketing.as_ref());
    let detected = match platform.intents.get(&format!("product:{product_id}")) {
        Some(m) => intent::manual(m),
        None => intent::detect(PageKind::Product, &product.name),
    };
    let (intent_value, secondary, intent_complete) = domain::product_intent(&detected);
    let landing = platform
        .products
        .get(&product_id)
        .map(|u| u.trim().to_owned())
        .unwrap_or_default();

    let usp = guru_db::product_strategy::usp(pool, uid, pid, product_id).await?;
    let offer = guru_db::product_offers::list_for_project(pool, uid, pid)
        .await?
        .into_iter()
        .find(|o| o.product_id == product_id);
    let offer = match offer {
        Some(o) => {
            let (v, p) = (text(&o.unified), text(&o.cta_primary));
            let (s, a) = (text(&o.cta_secondary), text(&o.cta_alternative));
            let touched = [&v, &p, &s, &a].iter().any(|x| !x.is_empty());
            FoundationProductOffer {
                status: domain::row_status(touched, !v.is_empty() && !p.is_empty()).into(),
                value: v,
                cta_primary: p,
                cta_secondary: s,
                cta_alternative: a,
            }
        }
        None => FoundationProductOffer {
            value: String::new(),
            cta_primary: String::new(),
            cta_secondary: String::new(),
            cta_alternative: String::new(),
            status: BlockStatus::NotStarted,
        },
    };

    let description =
        crate::routes::product_description::current(state, uid, pid, product_id).await?;
    let approved = description
        .approved
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    let description_complete = matches!(description.status, BlockStatus::Ready);

    let own_positioning = guru_db::product_strategy::positioning(pool, uid, pid, product_id)
        .await?
        .map(|p| p.as_positioning());
    let inherited = own_positioning.is_none();
    let positioning = match own_positioning {
        Some(p) => Some(p),
        None => guru_db::positioning::get(pool, uid, pid).await?,
    };
    let positioning_value = positioning.map(|p| text(&p.unified)).unwrap_or_default();

    Ok(ProductFoundation {
        jtbd,
        segments: segment_rows,
        intent: FoundationIntent {
            status: domain::row_status(!intent_value.is_empty(), intent_complete).into(),
            value: intent_value,
            secondary,
        },
        usp: value(usp.map(|u| text(&u.unified)).unwrap_or_default()),
        offer,
        name: value(product.name.trim().to_owned()),
        description: FoundationValue {
            status: domain::row_status(!approved.is_empty(), description_complete).into(),
            value: approved,
        },
        landing: value(landing),
        positioning: FoundationPositioning {
            status: domain::row_status(
                !positioning_value.is_empty(),
                !positioning_value.is_empty(),
            )
            .into(),
            value: positioning_value,
            inherited,
        },
        product_name: product.name,
    })
}

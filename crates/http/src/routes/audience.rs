//! Gate 1 «Целевая аудитория · Компания»: audience portraits linked to company segments and offers.
//! Rules: docs/domain/01-gates-0-2.md «Целевая аудитория · Компания».

use std::collections::{HashMap, HashSet};

use axum::extract::{Path, State};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::audience::{Approval, Copy, LinkOutcome, Need, PortraitRow, VersionRow};
use guru_db::offers::OfferRow;
use guru_db::segments::SegmentRow;
use guru_domain::audience::{
    self as domain, AudienceField, OfferWording, Resolved, Source, Stored,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/target-audience", get(get_target_audience))
        .route(
            "/projects/{id}/target-audience/segments",
            post(add_audience_segment),
        )
        .route(
            "/projects/{id}/target-audience/segments/{segment_id}",
            patch(update_audience_segment),
        )
        .route(
            "/projects/{id}/target-audience/segments/{segment_id}/duplicate",
            post(duplicate_audience_segment),
        )
        .route(
            "/projects/{id}/target-audience/segments/{segment_id}/remove",
            post(remove_audience_segment),
        )
        .route(
            "/projects/{id}/target-audience/segments/{segment_id}/link",
            put(link_audience_segment),
        )
        .route(
            "/projects/{id}/target-audience/segments/{segment_id}/approve",
            post(approve_audience_offer),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TargetAudience {
    pub status: BlockStatus,
    pub filled: u32,
    pub total: u32,
    pub segments: Vec<AudienceSegment>,
    /// Active Gate 0 company segments (link choices and «+ <name>» tabs).
    pub sources: Vec<AudienceSource>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AudienceSource {
    pub id: Uuid,
    /// Segment name; empty when unnamed.
    pub name: String,
    /// The portrait linked to it.
    pub portrait_id: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AudienceSegment {
    pub id: Uuid,
    /// The linked company segment, kept while it is archived.
    pub company_segment_id: Option<Uuid>,
    /// The linked company segment is active.
    pub linked: bool,
    pub name: String,
    pub who: String,
    /// «География» of the linked segment.
    pub geography: String,
    pub jtbd: String,
    pub problem: String,
    pub criteria: String,
    pub objections: String,
    /// «Оффер»: the linked offer's unified wording, else the portrait's own.
    pub value: String,
    /// «Оффер» can be edited in the portrait (no linked offer, own value present).
    pub value_editable: bool,
    /// The portrait's own value when it differs from the linked offer
    /// («Ранее сохранено в этом портрете, без утверждения»).
    pub legacy_value: String,
    pub offer: Option<AudienceOffer>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AudienceOffer {
    pub id: Uuid,
    pub rational: String,
    pub irrational: String,
    pub social: String,
    pub unified: String,
    pub cta_primary: String,
    pub cta_secondary: String,
    pub cta_alternative: String,
    /// Versions of the unified offer and each CTA, oldest first.
    pub history: Vec<OfferVersion>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct OfferVersion {
    pub field: OfferWording,
    pub value: String,
    pub approved_at: DateTime<Utc>,
    /// `gate0` or `gate1-target-audience`.
    pub origin: String,
    pub reason: Option<String>,
    /// Offer versions: the three lenses at that moment.
    pub rational: String,
    pub irrational: String,
    pub social: String,
    /// Offer versions approved here: the portrait's need at that moment.
    pub jtbd: String,
    pub problem: String,
    pub criteria: String,
    pub objections: String,
}

fn wording(field: &str) -> Option<OfferWording> {
    match field {
        "unified" => Some(OfferWording::Unified),
        "cta_primary" => Some(OfferWording::CtaPrimary),
        "cta_secondary" => Some(OfferWording::CtaSecondary),
        "cta_alternative" => Some(OfferWording::CtaAlternative),
        _ => None,
    }
}

fn text(v: &Option<String>) -> String {
    v.clone().unwrap_or_default()
}

/// Versions of one offer's unified wording and CTAs, oldest first (Gate 1 «История оффера» and
/// «Стратегическая основа · Компания»).
pub fn offer_history(versions: &[VersionRow], offer_id: Uuid) -> Vec<OfferVersion> {
    versions
        .iter()
        .filter(|v| v.offer_id == offer_id)
        .filter_map(|v| {
            Some(OfferVersion {
                field: wording(&v.field)?,
                value: text(&v.value),
                approved_at: v.approved_at,
                origin: v.origin.clone(),
                reason: v.reason.clone(),
                rational: text(&v.rational),
                irrational: text(&v.irrational),
                social: text(&v.social),
                jtbd: text(&v.audience_jtbd),
                problem: text(&v.audience_problem),
                criteria: text(&v.audience_criteria),
                objections: text(&v.audience_objections),
            })
        })
        .collect()
}

/// Everything the block needs about the project's portraits.
struct Loaded {
    portraits: Vec<PortraitRow>,
    segments: Vec<SegmentRow>,
    offers: Vec<OfferRow>,
    versions: Vec<VersionRow>,
}

impl Loaded {
    async fn load(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<Loaded> {
        let pool = &state.pool;
        Ok(Loaded {
            portraits: guru_db::audience::list(pool, user.id, pid).await?,
            segments: guru_db::segments::list(pool, user.id, pid)
                .await?
                .into_iter()
                .filter(|s| s.archived_at.is_none())
                .collect(),
            offers: guru_db::offers::list(pool, user.id, pid).await?,
            versions: guru_db::audience::versions(pool, user.id, pid).await?,
        })
    }

    fn portrait(&self, id: Uuid) -> ApiResult<&PortraitRow> {
        self.portraits
            .iter()
            .find(|p| p.id == id)
            .ok_or(ApiError::NotFound)
    }

    /// The active linked segment and its first offer.
    fn source(&self, p: &PortraitRow) -> Option<(&SegmentRow, Option<&OfferRow>)> {
        let segment = self
            .segments
            .iter()
            .find(|s| Some(s.id) == p.company_segment_id)?;
        Some((
            segment,
            self.offers
                .iter()
                .find(|o| o.segment_id == Some(segment.id)),
        ))
    }

    fn resolve(&self, p: &PortraitRow) -> Resolved {
        let manual: HashSet<String> = p.manual.iter().cloned().collect();
        let source = self.source(p);
        let src = source.map(|(s, o)| Source {
            name: s.name.as_deref().unwrap_or(""),
            demographics: s.demographics.as_deref().unwrap_or(""),
            offer: o.map(|o| o.unified.as_deref().unwrap_or("")),
        });
        domain::resolve(
            &Stored {
                name: &p.name,
                who: &p.who,
                jtbd: &p.jtbd,
                problem: &p.problem,
                criteria: &p.criteria,
                objections: &p.objections,
                value: &p.value,
                manual: &manual,
            },
            src.as_ref(),
        )
    }

    fn offer(&self, o: &OfferRow) -> AudienceOffer {
        AudienceOffer {
            id: o.id,
            rational: text(&o.rational),
            irrational: text(&o.irrational),
            social: text(&o.social),
            unified: text(&o.unified),
            cta_primary: text(&o.cta_primary),
            cta_secondary: text(&o.cta_secondary),
            cta_alternative: text(&o.cta_alternative),
            history: offer_history(&self.versions, o.id),
        }
    }

    fn view(&self) -> TargetAudience {
        let resolved: Vec<Resolved> = self.portraits.iter().map(|p| self.resolve(p)).collect();
        let (status, filled, total) = domain::status(&resolved);
        let linked: HashMap<Uuid, Uuid> = self
            .portraits
            .iter()
            .filter_map(|p| p.company_segment_id.map(|s| (s, p.id)))
            .collect();
        let segments = self
            .portraits
            .iter()
            .zip(resolved)
            .map(|(p, r)| {
                let source = self.source(p);
                let offer = source.and_then(|(_, o)| o);
                AudienceSegment {
                    id: p.id,
                    company_segment_id: p.company_segment_id,
                    linked: source.is_some(),
                    geography: source
                        .and_then(|(s, _)| s.geography.clone())
                        .unwrap_or_default(),
                    value_editable: offer.is_none()
                        && (p.manual.iter().any(|m| m == "value") || !p.value.trim().is_empty()),
                    legacy_value: if offer.is_some()
                        && !p.value.trim().is_empty()
                        && p.value.trim() != r.value.trim()
                    {
                        p.value.clone()
                    } else {
                        String::new()
                    },
                    offer: offer.map(|o| self.offer(o)),
                    name: r.name,
                    who: r.who,
                    jtbd: r.jtbd,
                    problem: r.problem,
                    criteria: r.criteria,
                    objections: r.objections,
                    value: r.value,
                }
            })
            .collect();
        TargetAudience {
            status: status.into(),
            filled,
            total,
            segments,
            sources: self
                .segments
                .iter()
                .map(|s| AudienceSource {
                    id: s.id,
                    name: s.name.clone().unwrap_or_default(),
                    portrait_id: linked.get(&s.id).copied(),
                })
                .collect(),
        }
    }
}

pub(crate) async fn build(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
) -> ApiResult<TargetAudience> {
    Ok(Loaded::load(state, user, pid).await?.view())
}

fn link_result(outcome: LinkOutcome) -> ApiResult<()> {
    match outcome {
        LinkOutcome::Done => Ok(()),
        LinkOutcome::NotFound => Err(ApiError::NotFound),
        LinkOutcome::SourceUnavailable => Err(ApiError::validation(
            "company_segment_id",
            "Выберите активный сегмент компании.",
        )),
        LinkOutcome::SourceTaken => Err(ApiError::validation(
            "company_segment_id",
            "Этот сегмент компании уже связан с другим портретом.",
        )),
    }
}

#[utoipa::path(get, path = "/api/projects/{id}/target-audience", tag = "analytics", params(("id" = Uuid, Path)),
    responses((status = 200, body = TargetAudience), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_target_audience(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<TargetAudience>> {
    require_project(&state, &user, id).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct AudienceAddInput {
    /// Create the portrait linked to this active company segment.
    pub company_segment_id: Option<Uuid>,
}

#[utoipa::path(post, path = "/api/projects/{id}/target-audience/segments", tag = "analytics",
    params(("id" = Uuid, Path)), request_body = AudienceAddInput,
    responses((status = 200, body = TargetAudience), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn add_audience_segment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<AudienceAddInput>,
) -> ApiResult<Json<TargetAudience>> {
    require_project(&state, &user, id).await?;
    link_result(
        guru_db::audience::create(&state.pool, user.id, id, input.company_segment_id).await?,
    )?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AudienceUpdateInput {
    pub field: AudienceField,
    pub value: String,
}

#[utoipa::path(patch, path = "/api/projects/{id}/target-audience/segments/{segment_id}", tag = "analytics",
    params(("id" = Uuid, Path), ("segment_id" = Uuid, Path)), request_body = AudienceUpdateInput,
    responses((status = 200, body = TargetAudience), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn update_audience_segment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, sid)): Path<(Uuid, Uuid)>,
    Json(input): Json<AudienceUpdateInput>,
) -> ApiResult<Json<TargetAudience>> {
    require_project(&state, &user, id).await?;
    let max = input.field.max_len();
    if input.value.chars().count() > max {
        return Err(ApiError::validation(
            "value",
            format!("Не длиннее {max} символов."),
        ));
    }
    if input.field == AudienceField::Value {
        let loaded = Loaded::load(&state, &user, id).await?;
        let p = loaded.portrait(sid)?;
        if loaded.source(p).is_some_and(|(_, o)| o.is_some()) {
            return Err(ApiError::validation(
                "value",
                "Оффер связан с Gate 0: утвердите новую версию оффера.",
            ));
        }
    }
    if !guru_db::audience::set_field(
        &state.pool,
        user.id,
        id,
        sid,
        input.field.column(),
        &input.value,
    )
    .await?
    {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/target-audience/segments/{segment_id}/duplicate", tag = "analytics",
    params(("id" = Uuid, Path), ("segment_id" = Uuid, Path)),
    responses((status = 200, body = TargetAudience), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn duplicate_audience_segment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, sid)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<TargetAudience>> {
    require_project(&state, &user, id).await?;
    let loaded = Loaded::load(&state, &user, id).await?;
    let r = loaded.resolve(loaded.portrait(sid)?);
    let name = domain::copy_name(&r.name);
    let copy = Copy {
        name: &name,
        who: &r.who,
        jtbd: &r.jtbd,
        problem: &r.problem,
        criteria: &r.criteria,
        objections: &r.objections,
        value: &r.value,
    };
    if !guru_db::audience::duplicate(&state.pool, user.id, id, sid, &copy).await? {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/target-audience/segments/{segment_id}/remove", tag = "analytics",
    params(("id" = Uuid, Path), ("segment_id" = Uuid, Path)),
    responses((status = 200, body = TargetAudience), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn remove_audience_segment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, sid)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<TargetAudience>> {
    require_project(&state, &user, id).await?;
    if !guru_db::audience::remove(&state.pool, user.id, id, sid).await? {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AudienceLinkInput {
    /// `null` unlinks.
    pub company_segment_id: Option<Uuid>,
}

#[utoipa::path(put, path = "/api/projects/{id}/target-audience/segments/{segment_id}/link", tag = "analytics",
    params(("id" = Uuid, Path), ("segment_id" = Uuid, Path)), request_body = AudienceLinkInput,
    responses((status = 200, body = TargetAudience), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn link_audience_segment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, sid)): Path<(Uuid, Uuid)>,
    Json(input): Json<AudienceLinkInput>,
) -> ApiResult<Json<TargetAudience>> {
    require_project(&state, &user, id).await?;
    link_result(
        guru_db::audience::link(&state.pool, user.id, id, sid, input.company_segment_id).await?,
    )?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AudienceApproveInput {
    pub field: OfferWording,
    pub value: String,
    /// «Основание изменения»; default «Уточнено в Целевой аудитории».
    #[serde(default)]
    pub reason: String,
}

#[utoipa::path(post, path = "/api/projects/{id}/target-audience/segments/{segment_id}/approve", tag = "analytics",
    params(("id" = Uuid, Path), ("segment_id" = Uuid, Path)), request_body = AudienceApproveInput,
    responses((status = 200, body = TargetAudience), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn approve_audience_offer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, sid)): Path<(Uuid, Uuid)>,
    Json(input): Json<AudienceApproveInput>,
) -> ApiResult<Json<TargetAudience>> {
    require_project(&state, &user, id).await?;
    if input.value.trim().is_empty() {
        return Err(ApiError::validation("value", input.field.empty_message()));
    }
    let max = input.field.max_len();
    if input.value.chars().count() > max {
        return Err(ApiError::validation(
            "value",
            format!("Не длиннее {max} символов."),
        ));
    }
    let reason = input.reason.trim();
    if reason.chars().count() > domain::MAX_REASON {
        return Err(ApiError::validation(
            "reason",
            format!("Не длиннее {} символов.", domain::MAX_REASON),
        ));
    }
    let reason = if reason.is_empty() {
        domain::DEFAULT_REASON
    } else {
        reason
    };
    let loaded = Loaded::load(&state, &user, id).await?;
    let p = loaded.portrait(sid)?;
    let Some(offer) = loaded.source(p).and_then(|(_, o)| o) else {
        return Err(ApiError::validation(
            "field",
            "Для сегмента нет оффера Gate 0.",
        ));
    };
    let r = loaded.resolve(p);
    let need = Need {
        jtbd: &r.jtbd,
        problem: &r.problem,
        criteria: &r.criteria,
        objections: &r.objections,
    };
    let need = (input.field == OfferWording::Unified).then_some(&need);
    let approval = Approval {
        offer_id: offer.id,
        column: input.field.column(),
        value: &input.value,
        reason,
        need,
    };
    guru_db::audience::approve(&state.pool, user.id, id, &approval).await?;
    Ok(Json(build(&state, &user, id).await?))
}

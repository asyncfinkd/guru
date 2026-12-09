//! Gate 3 «Реализация» → «Платные инструменты продукта» → the «VK Реклама» row: the paid-social workspace «VK Реклама
//! · Аудитория → размещения → креатив → запуск» and the campaign card «Таргет · VK Реклама · Продукт/Услуга». Every
//! write returns the whole row. Rules: docs/domain/02-gates-3-5.md «Таргет · VK Реклама · Продукт/Услуга».

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use guru_db::product_vk::{CheckedEdit, Snapshot, VkCreativeRow, WorkspaceMap};
use guru_domain::implementation_message::Scope;
use guru_domain::marketing::channel_rows;
use guru_domain::master_campaign::{self as master, Decision, LaunchStatus};
use guru_domain::vk_ads::{
    self as domain, CreativeField, CtaRole, EditError, Field, Kind, Model, Origin, Override,
    Source, SourceOption, Sources, Stage, Status, TargetField, TargetValues, Workspace,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::implementation::require_scope;
use crate::routes::starting_point::BlockStatus;

pub fn router() -> Router<AppState> {
    let base = "/projects/{id}/products/{product_id}/implementation/vk";
    Router::new()
        .route(base, get(get_vk_ads))
        .route(&format!("{base}/field"), put(set_vk_field))
        .route(&format!("{base}/stage-status"), put(set_vk_stage_status))
        .route(&format!("{base}/plan"), put(set_vk_plan))
        .route(&format!("{base}/launch"), put(set_vk_launch))
        .route(&format!("{base}/creatives"), post(add_vk_creative))
        .route(
            &format!("{base}/creatives/{{creative}}"),
            put(edit_vk_creative).delete(delete_vk_creative),
        )
        .route(&format!("{base}/target/field"), put(set_vk_target_field))
        .route(
            &format!("{base}/target/segment"),
            put(set_vk_target_segment),
        )
}

/// «Данные выбранного продукта · Gate 0»; an empty value is «Нет источника».
#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsContext {
    pub product: String,
    pub segment: String,
    pub offer: String,
    /// The first CTA of the product's offers.
    pub action: String,
    pub page: String,
}

/// An option of a Gate 0 select.
#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsOption {
    pub id: String,
    pub value: String,
    /// CTA: «Основной» / «Вторичный» / «Альтернативный» before the value.
    pub role: Option<CtaRole>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsFieldView {
    pub field: Field,
    pub kind: Kind,
    /// «*».
    pub required: bool,
    /// The value the stage reads (typed, inherited or picked by default).
    pub value: String,
    /// «↳ …» when nobody typed it here.
    pub origin: Option<Origin>,
    /// A required value that is not acceptable (`is-invalid`).
    pub invalid: bool,
    /// Keys of a `select` field.
    pub choices: Vec<String>,
    /// Records of a `source` field.
    pub options: Vec<VkAdsOption>,
    /// A `source` value whose record is gone («Источник удалён · выберите заново»).
    pub missing: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsStageView {
    pub stage: Stage,
    /// «1»…«9».
    pub number: u32,
    pub status: Status,
    /// «Статус этапа» (none for «Запуск»).
    pub stage_override: Option<Override>,
    pub fields: Vec<VkAdsFieldView>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsFormatRow {
    pub format: String,
    pub plan: u32,
    /// «Готово: N».
    pub completed: u32,
    pub status: Status,
    pub angles: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsFacts {
    pub planned: u32,
    pub ready: u32,
    pub launched: u32,
    /// «Потрачено», ₽.
    pub spent: f64,
    /// Empty = «—».
    pub result: String,
}

/// A creative card.
#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsCreativeView {
    pub id: Uuid,
    pub format: String,
    pub campaign_goal: String,
    pub creative_angle: String,
    pub offer_ref: String,
    pub cta_ref: String,
    pub asset: String,
    pub text: String,
    pub headline: String,
    pub destination: String,
    pub budget: String,
    pub spend: String,
    pub result: String,
    pub status: Status,
    /// Counts in «Готово» (docs «Готовность креатива»).
    pub ready: bool,
    /// «Цель кампании» shown when the card has none, with its note.
    pub goal_fallback: String,
    pub goal_origin: Option<Origin>,
    /// «Destination URL» shown when the card has none, with its note.
    pub destination_fallback: String,
    pub destination_origin: Option<Origin>,
    /// The selected offer / CTA (the card's, else the first record).
    pub offer_selected: String,
    pub cta_selected: String,
    /// The card's record is gone («Ранее выбранный CTA · источник недоступен»).
    pub offer_missing: bool,
    pub cta_missing: bool,
}

/// An organic SMM idea for «Использовать идею из органического SMM».
#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsIdea {
    pub id: String,
    pub name: String,
}

/// «VK Реклама · Аудитория → размещения → креатив → запуск».
#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsWorkspace {
    /// «N / 9 этапов», «Готово N из 9».
    pub ready_stages: u32,
    pub total_stages: u32,
    /// «Готово к запуску» enabled.
    pub can_ready: bool,
    /// «Зафиксировать запуск» enabled.
    pub can_launch: bool,
    pub stages: Vec<VkAdsStageView>,
    /// «CTR: …» (%); none = «—».
    pub ctr: Option<f64>,
    /// «CPL / CPA: …» (₽); none = «—».
    pub cpl: Option<f64>,
    pub formats: Vec<VkAdsFormatRow>,
    pub creatives: Vec<VkAdsCreativeView>,
    /// The product's organic SMM ideas (product SMM is not ported: none).
    pub ideas: Vec<VkAdsIdea>,
    pub facts: VkAdsFacts,
    /// The offers and CTA the creative cards pick from.
    pub offers: Vec<VkAdsOption>,
    pub cta: Vec<VkAdsOption>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsSegmentOption {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsJtbdOption {
    pub key: String,
    pub text: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsSummary {
    pub who: String,
    pub need: String,
    pub jtbd: String,
    pub value: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsTargeting {
    pub field: TargetField,
    pub value: String,
}

/// «Таргет · VK Реклама · Продукт/Услуга».
#[derive(Debug, Serialize, ToSchema)]
pub struct VkAdsTarget {
    pub status: BlockStatus,
    pub label: master::Label,
    pub decision: Option<Decision>,
    pub launch_status: Option<LaunchStatus>,
    pub campaign_name: String,
    pub objective: String,
    pub budget: String,
    pub utm: String,
    pub creative: String,
    pub notes: String,
    /// Placeholders; no objective = «Дать охват и привести аудиторию к офферу».
    pub default_name: String,
    pub default_objective: Option<String>,
    /// «Посадочная · ← из Платформы»; empty = «URL не указан».
    pub landing_url: String,
    pub segment_id: Option<Uuid>,
    pub segments: Vec<VkAdsSegmentOption>,
    pub jtbd_key: String,
    pub jtbd_options: Vec<VkAdsJtbdOption>,
    pub summary: Option<VkAdsSummary>,
    pub targeting: Vec<VkAdsTargeting>,
}

/// The «VK Реклама» row of «Платные инструменты продукта».
#[derive(Debug, Serialize, ToSchema)]
pub struct VkAds {
    /// The row pill («Не начато» / «В работе» / «Готово»).
    pub row_status: BlockStatus,
    pub context: VkAdsContext,
    pub workspace: VkAdsWorkspace,
    pub target: VkAdsTarget,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct VkAdsFieldInput {
    pub field: Field,
    pub value: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct VkAdsStageStatusInput {
    pub stage: Stage,
    pub value: Override,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct VkAdsPlanInput {
    /// A format key.
    pub format: String,
    pub plan: u32,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct VkAdsLaunchInput {
    /// false = «Готово к запуску», true = «Зафиксировать запуск».
    pub launched: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct VkAdsCreativeAddInput {
    /// «Создать из идеи»: an organic SMM idea id.
    pub idea: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct VkAdsCreativeFieldInput {
    pub field: CreativeField,
    pub value: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct VkAdsTargetFieldInput {
    pub field: TargetField,
    pub value: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct VkAdsTargetSegmentInput {
    pub segment_id: Option<Uuid>,
}

/// Everything the row reads.
struct Loaded {
    name: String,
    /// The Gate 0 product URL as typed and as a landing.
    url: String,
    landing: String,
    /// Gate 0 channel «Платная реклама | VK Ads | Таргет»: `(kind, platform)`.
    channel: (String, String),
    segments: Vec<VkAdsSegmentOption>,
    /// Gate 1 portraits: `(id, who, need, value)`.
    portraits: Vec<(Uuid, String, String, String)>,
    /// Gate 1 JTBD of the product: `(key, text)`.
    jtbd: Vec<(String, String)>,
    sources: Sources,
    workspace: Workspace,
    creative_ids: Vec<Uuid>,
    snapshot: Snapshot,
}

fn workspace_of(
    row: guru_db::product_vk::VkWorkspaceRow,
    creatives: &[VkCreativeRow],
) -> Workspace {
    Workspace {
        fields: row
            .fields
            .0
            .into_iter()
            .filter_map(|(k, v)| Field::parse(&k).map(|f| (f, v)))
            .collect(),
        overrides: row
            .stage_overrides
            .0
            .into_iter()
            .filter_map(|(k, v)| Some((Stage::parse(&k)?, Override::parse(&v)?)))
            .collect(),
        plans: row
            .format_plans
            .0
            .into_iter()
            .filter(|(k, _)| domain::FORMATS.contains(&k.as_str()))
            .collect(),
        creatives: creatives
            .iter()
            .map(|c| domain::Creative {
                id: c.id.to_string(),
                format: c.format.clone(),
                campaign_goal: c.campaign_goal.clone(),
                creative_angle: c.creative_angle.clone(),
                offer_ref: c.offer_ref.clone(),
                cta_ref: c.cta_ref.clone(),
                asset: c.asset.clone(),
                text: c.text.clone(),
                headline: c.headline.clone(),
                destination: c.destination.clone(),
                budget: c.budget.clone(),
                spend: c.spend.clone(),
                result: c.result.clone(),
                status: Status::parse(&c.status).unwrap_or_default(),
            })
            .collect(),
    }
}

impl Loaded {
    async fn load(
        state: &AppState,
        user: &CurrentUser,
        pid: Uuid,
        product: Uuid,
    ) -> ApiResult<Self> {
        require_scope(state, user, pid, Scope::Product(product)).await?;
        let pool = &state.pool;
        let foundation =
            crate::routes::product_foundation::build(state, user, pid, product).await?;
        let demand = crate::routes::product_demand::load(state, user, pid, product).await?;
        let audience = crate::routes::audience::build(state, user, pid).await?;
        let marketing = guru_db::marketing::get(pool, user.id, pid).await?;
        let (_, stored, _) = crate::routes::marketing::entries(marketing.as_ref());
        let channel = channel_rows(&stored)
            .into_iter()
            .find(|r| r.key == Some("vk-target"))
            .map(|r| (r.kind, r.platform))
            .unwrap_or_default();
        let offers: Vec<_> = guru_db::product_offers::list_for_project(pool, user.id, pid)
            .await?
            .into_iter()
            .filter(|o| o.product_id == product)
            .collect();
        let text = |v: &Option<String>| v.as_deref().unwrap_or("").trim().to_owned();
        let option = |id: String, value: String| SourceOption {
            id,
            value,
            role: None,
        };
        let sources = Sources {
            segments: foundation
                .segments
                .iter()
                .map(|s| option(s.id.to_string(), s.value.clone()))
                .collect(),
            jtbd: foundation
                .jtbd
                .iter()
                .map(|j| option(j.id.to_string(), j.text.clone()))
                .collect(),
            positioning: (!foundation.positioning.value.is_empty())
                .then(|| option("positioning".into(), foundation.positioning.value.clone()))
                .into_iter()
                .collect(),
            positioning_inherited: foundation.positioning.inherited,
            usp: (!foundation.usp.value.is_empty())
                .then(|| option("usp".into(), foundation.usp.value.clone()))
                .into_iter()
                .collect(),
            offers: offers
                .iter()
                .filter_map(|o| {
                    let unified = text(&o.unified);
                    let v = if unified.is_empty() {
                        text(&o.rational)
                    } else {
                        unified
                    };
                    (!v.is_empty()).then(|| option(o.id.to_string(), v))
                })
                .collect(),
            cta: offers
                .iter()
                .flat_map(|o| {
                    [
                        (CtaRole::Primary, "primary", text(&o.cta_primary)),
                        (CtaRole::Secondary, "secondary", text(&o.cta_secondary)),
                        (
                            CtaRole::Alternative,
                            "alternative",
                            text(&o.cta_alternative),
                        ),
                    ]
                    .into_iter()
                    .filter(|(.., v)| !v.is_empty())
                    .map(|(role, key, value)| SourceOption {
                        id: format!("{}::{key}", o.id),
                        value,
                        role: Some(role),
                    })
                })
                .collect(),
        };
        let creatives = guru_db::product_vk::creatives(pool, user.id, pid, product).await?;
        let row = guru_db::product_vk::workspace(pool, user.id, pid, product)
            .await?
            .unwrap_or_default();
        let url = foundation.landing.value.clone();
        Ok(Loaded {
            name: foundation.product_name.trim().to_owned(),
            landing: guru_domain::search_build::landing_url(&url),
            url,
            channel,
            segments: audience
                .segments
                .iter()
                .map(|s| VkAdsSegmentOption {
                    id: s.id,
                    name: s.name.clone(),
                })
                .collect(),
            portraits: audience
                .segments
                .iter()
                .map(|s| (s.id, s.who.clone(), s.problem.clone(), s.value.clone()))
                .collect(),
            jtbd: demand
                .groups()
                .into_iter()
                .map(|g| (g.id, g.text))
                .collect(),
            sources,
            workspace: workspace_of(row.clone(), &creatives),
            creative_ids: creatives.iter().map(|c| c.id).collect(),
            snapshot: Snapshot {
                workspace: row,
                creatives,
                target: guru_db::product_vk::target(pool, user.id, pid, product)
                    .await?
                    .unwrap_or_default(),
            },
        })
    }

    fn campaign(&self) -> master::Campaign {
        let t = &self.snapshot.target;
        master::Campaign {
            decision: Decision::parse(&t.decision),
            launch_status: LaunchStatus::parse(&t.launch_status),
            name: t.campaign_name.clone(),
            objective: t.objective.clone(),
            budget: t.budget.clone(),
            utm: t.utm.clone(),
            creative: t.creative.clone(),
        }
    }

    fn upstream(&self) -> domain::Upstream {
        let t = &self.snapshot.target;
        let cta = self
            .sources
            .cta
            .first()
            .map(|c| c.value.as_str())
            .unwrap_or("");
        domain::upstream(
            &self.name,
            &self.url,
            cta,
            &TargetValues {
                objective: t.objective.clone(),
                geography: t.geography.clone(),
                age: t.age.clone(),
                gender: t.gender.clone(),
                interests: t.interests.clone(),
                search_queries: t.search_queries.clone(),
                communities: t.communities.clone(),
                site_visitors: t.site_visitors.clone(),
                budget: t.budget.clone(),
            },
        )
    }

    fn jtbd_text(&self, key: &str) -> String {
        self.jtbd
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, t)| t.clone())
            .unwrap_or_default()
    }

    fn view(&self) -> VkAds {
        let up = self.upstream();
        let model = Model::new(&self.workspace, &self.sources, &up);
        let target = self.target_view();
        let row_status = domain::row_status(
            model.platform_status(),
            domain::target_status(
                &self.campaign(),
                &self.landing,
                &self.snapshot.target.creative,
            ),
        );
        VkAds {
            row_status: row_status.into(),
            context: VkAdsContext {
                product: self.name.clone(),
                segment: first(&self.sources.segments),
                offer: first(&self.sources.offers),
                action: first(&self.sources.cta),
                page: self.url.trim().to_owned(),
            },
            workspace: self.workspace_view(&model, &up),
            target,
        }
    }

    fn workspace_view(&self, model: &Model, up: &domain::Upstream) -> VkAdsWorkspace {
        let e = &model.effective;
        let options = |list: &[SourceOption]| -> Vec<VkAdsOption> {
            list.iter()
                .map(|o| VkAdsOption {
                    id: o.id.clone(),
                    value: o.value.clone(),
                    role: o.role,
                })
                .collect()
        };
        let stages = Stage::ALL
            .iter()
            .enumerate()
            .map(|(i, stage)| VkAdsStageView {
                stage: *stage,
                number: i as u32 + 1,
                status: model.stage_status(*stage),
                stage_override: (*stage != Stage::Launch).then(|| {
                    self.workspace
                        .overrides
                        .get(stage)
                        .copied()
                        .unwrap_or_default()
                }),
                fields: stage
                    .fields()
                    .iter()
                    .map(|d| {
                        let value = e.get(d.field).to_owned();
                        let list = d.source.map(|s| self.sources.of(s)).unwrap_or(&[]);
                        VkAdsFieldView {
                            field: d.field,
                            kind: d.kind,
                            required: d.required,
                            missing: d.source.is_some()
                                && !value.is_empty()
                                && !list.iter().any(|o| o.id == value),
                            origin: e.origins.get(&d.field).copied(),
                            invalid: model.invalid(d),
                            choices: d.choices.iter().map(|c| (*c).to_owned()).collect(),
                            options: options(list),
                            value,
                        }
                    })
                    .collect(),
            })
            .collect();
        let facts = model.facts();
        let first_id = |s: Source| {
            self.sources
                .of(s)
                .first()
                .map(|o| o.id.clone())
                .unwrap_or_default()
        };
        let can_ready = model.can_ready();
        VkAdsWorkspace {
            ready_stages: model.ready_stages(),
            total_stages: Stage::ALL.len() as u32,
            can_ready,
            can_launch: can_ready && !self.workspace.stored(Field::LaunchDate).is_empty(),
            stages,
            ctr: domain::ctr(&self.workspace),
            cpl: domain::cpl(&self.workspace),
            formats: model
                .format_rows()
                .into_iter()
                .map(|r| VkAdsFormatRow {
                    format: r.format,
                    plan: r.plan,
                    completed: r.completed,
                    status: r.status,
                    angles: r.angles,
                })
                .collect(),
            creatives: self
                .workspace
                .creatives
                .iter()
                .zip(&self.creative_ids)
                .map(|(c, id)| {
                    let selected = |own: &str, s: Source| {
                        let v = if own.is_empty() {
                            first_id(s)
                        } else {
                            own.to_owned()
                        };
                        let missing = !v.is_empty() && !self.sources.has(s, &v);
                        (v, missing)
                    };
                    let (offer_selected, offer_missing) = selected(&c.offer_ref, Source::Offers);
                    let (cta_selected, cta_missing) = selected(&c.cta_ref, Source::Cta);
                    let fallback = |own: &str, f: Field| {
                        let v = if own.is_empty() {
                            e.get(f).to_owned()
                        } else {
                            String::new()
                        };
                        let origin = (!v.is_empty())
                            .then(|| up.origins.get(&f).copied().unwrap_or(Origin::Product));
                        (v, origin)
                    };
                    let (goal_fallback, goal_origin) =
                        fallback(&c.campaign_goal, Field::CampaignGoal);
                    let (destination_fallback, destination_origin) =
                        fallback(&c.destination, Field::LandingUrl);
                    VkAdsCreativeView {
                        id: *id,
                        ready: domain::creative_valid(c, e),
                        format: c.format.clone(),
                        campaign_goal: c.campaign_goal.clone(),
                        creative_angle: c.creative_angle.clone(),
                        offer_ref: c.offer_ref.clone(),
                        cta_ref: c.cta_ref.clone(),
                        asset: c.asset.clone(),
                        text: c.text.clone(),
                        headline: c.headline.clone(),
                        destination: c.destination.clone(),
                        budget: c.budget.clone(),
                        spend: c.spend.clone(),
                        result: c.result.clone(),
                        status: c.status,
                        goal_fallback,
                        goal_origin,
                        destination_fallback,
                        destination_origin,
                        offer_selected,
                        cta_selected,
                        offer_missing,
                        cta_missing,
                    }
                })
                .collect(),
            ideas: Vec::new(),
            facts: VkAdsFacts {
                planned: facts.planned,
                ready: facts.ready,
                launched: facts.launched,
                spent: facts.spent,
                result: facts.result,
            },
            offers: options(&self.sources.offers),
            cta: options(&self.sources.cta),
        }
    }

    fn target_view(&self) -> VkAdsTarget {
        let t = &self.snapshot.target;
        let c = self.campaign();
        let segment_id = t
            .segment_id
            .filter(|id| self.segments.iter().any(|s| s.id == *id));
        let summary = segment_id.and_then(|id| {
            self.portraits
                .iter()
                .find(|(p, ..)| *p == id)
                .map(|(_, who, need, value)| VkAdsSummary {
                    who: who.trim().to_owned(),
                    need: need.trim().to_owned(),
                    jtbd: self.jtbd_text(&t.jtbd_key),
                    value: value.trim().to_owned(),
                })
        });
        let targeting = [
            &t.geography,
            &t.age,
            &t.gender,
            &t.search_queries,
            &t.interests,
            &t.communities,
            &t.customer_bases,
            &t.site_visitors,
            &t.lookalikes,
        ];
        let offer = first(&self.sources.offers);
        let cta = first(&self.sources.cta);
        VkAdsTarget {
            status: domain::target_status(&c, &self.landing, &t.creative).into(),
            label: master::label(&c),
            decision: c.decision,
            launch_status: c.launch_status,
            default_name: master::default_name(&self.channel.1, &self.channel.0, &self.name),
            default_objective: domain::default_objective(&offer, &cta),
            campaign_name: c.name,
            objective: c.objective,
            budget: c.budget,
            utm: c.utm,
            creative: t.creative.clone(),
            notes: t.notes.clone(),
            landing_url: self.landing.clone(),
            segment_id,
            segments: self
                .segments
                .iter()
                .map(|s| VkAdsSegmentOption {
                    id: s.id,
                    name: s.name.clone(),
                })
                .collect(),
            jtbd_key: if segment_id.is_some() {
                t.jtbd_key.clone()
            } else {
                String::new()
            },
            jtbd_options: self
                .jtbd
                .iter()
                .map(|(key, text)| VkAdsJtbdOption {
                    key: key.clone(),
                    text: text.clone(),
                })
                .collect(),
            summary,
            targeting: TargetField::TARGETING
                .iter()
                .zip(targeting)
                .map(|(f, v)| VkAdsTargeting {
                    field: *f,
                    value: v.clone(),
                })
                .collect(),
        }
    }
}

fn first(list: &[SourceOption]) -> String {
    list.first().map(|o| o.value.clone()).unwrap_or_default()
}

fn edit_error(e: EditError) -> ApiError {
    let message = match e {
        EditError::TooLong => "Слишком длинный текст.",
        EditError::Invalid => "Недопустимое значение.",
        EditError::UnknownSource => "Источник удалён · выберите заново.",
        EditError::UnknownCreative => "Карточка креатива не найдена.",
        EditError::NotReady => {
            "Заполните обязательные этапы и подтвердите проверку. Для Meta снимите юридическое ограничение."
        }
        EditError::NoLaunchDate => "Укажите дату фактического запуска.",
        EditError::CreativeNotReady => {
            "Для статуса «Готово» нужны формат, текст, адрес, бюджет, визуал и заголовок."
        }
        EditError::Limit => "Достигнут лимит карточек креативов.",
    };
    ApiError::validation("value", message)
}

pub(crate) async fn respond(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Uuid,
) -> ApiResult<Json<VkAds>> {
    Ok(Json(Loaded::load(state, user, pid, product).await?.view()))
}

/// The «VK Реклама» row: product context, the workspace and the «Таргет · VK Реклама» card.
#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/implementation/vk", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = VkAds), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_vk_ads(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<VkAds>> {
    respond(&state, &user, id, product_id).await
}

/// A stage value (an empty value clears it; «Статус запуска» «Готово к запуску» / «Запущено» need the stages).
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/vk/field", tag = "implementation",
    request_body = VkAdsFieldInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = VkAds), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn set_vk_field(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<VkAdsFieldInput>,
) -> ApiResult<Json<VkAds>> {
    for _ in 0..3 {
        let l = Loaded::load(&state, &user, id, product_id).await?;
        let up = l.upstream();
        let model = Model::new(&l.workspace, &l.sources, &up);
        let value = domain::normalize(&model, input.field, &input.value).map_err(edit_error)?;
        if guru_db::product_vk::apply_checked(
            &state.pool,
            user.id,
            id,
            product_id,
            &l.snapshot,
            CheckedEdit::Field(
                input.field.key(),
                (!value.is_empty()).then_some(serde_json::Value::String(value)),
            ),
        )
        .await?
        {
            return respond(&state, &user, id, product_id).await;
        }
    }
    Err(ApiError::Busy(
        "Настройки VK одновременно изменили в другом окне. Повторите действие.",
    ))
}

/// «Статус этапа»: «Авто» or a manual status (not for «Запуск»).
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/vk/stage-status", tag = "implementation",
    request_body = VkAdsStageStatusInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = VkAds), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_vk_stage_status(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<VkAdsStageStatusInput>,
) -> ApiResult<Json<VkAds>> {
    require_scope(&state, &user, id, Scope::Product(product_id)).await?;
    if input.stage == Stage::Launch {
        return Err(ApiError::validation(
            "stage",
            "У этапа «Запуск» нет ручного статуса.",
        ));
    }
    guru_db::product_vk::save_workspace_value(
        &state.pool,
        id,
        product_id,
        WorkspaceMap::StageOverrides,
        input.stage.key(),
        (input.value != Override::Auto)
            .then(|| serde_json::Value::String(input.value.key().to_owned())),
    )
    .await?;
    respond(&state, &user, id, product_id).await
}

/// «Форматы и план»: the plan of one format.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/vk/plan", tag = "implementation",
    request_body = VkAdsPlanInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = VkAds), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_vk_plan(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<VkAdsPlanInput>,
) -> ApiResult<Json<VkAds>> {
    require_scope(&state, &user, id, Scope::Product(product_id)).await?;
    if !domain::FORMATS.contains(&input.format.as_str()) {
        return Err(ApiError::validation("format", "Неизвестный формат."));
    }
    if input.plan > domain::PLAN_MAX {
        return Err(ApiError::validation("plan", "Слишком большой план."));
    }
    guru_db::product_vk::save_workspace_value(
        &state.pool,
        id,
        product_id,
        WorkspaceMap::FormatPlans,
        &input.format,
        (input.plan > 0).then(|| serde_json::Value::from(input.plan)),
    )
    .await?;
    respond(&state, &user, id, product_id).await
}

/// «Готово к запуску» / «Зафиксировать запуск».
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/vk/launch", tag = "implementation",
    request_body = VkAdsLaunchInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = VkAds), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn set_vk_launch(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<VkAdsLaunchInput>,
) -> ApiResult<Json<VkAds>> {
    for _ in 0..3 {
        let l = Loaded::load(&state, &user, id, product_id).await?;
        let up = l.upstream();
        let model = Model::new(&l.workspace, &l.sources, &up);
        let status = if input.launched { "launched" } else { "ready" };
        let value = domain::normalize(&model, Field::LaunchStatus, status).map_err(edit_error)?;
        if guru_db::product_vk::apply_checked(
            &state.pool,
            user.id,
            id,
            product_id,
            &l.snapshot,
            CheckedEdit::Field(
                Field::LaunchStatus.key(),
                Some(serde_json::Value::String(value)),
            ),
        )
        .await?
        {
            return respond(&state, &user, id, product_id).await;
        }
    }
    Err(ApiError::Busy(
        "Настройки VK одновременно изменили в другом окне. Повторите действие.",
    ))
}

/// «+ Креатив» / «Создать из идеи»: a new card «Не начато».
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/implementation/vk/creatives", tag = "implementation",
    request_body = VkAdsCreativeAddInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = VkAds), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_vk_creative(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<VkAdsCreativeAddInput>,
) -> ApiResult<Json<VkAds>> {
    let l = Loaded::load(&state, &user, id, product_id).await?;
    if input.idea.is_some() {
        // Product SMM ideas are not ported: there is none to import.
        return Err(ApiError::validation("idea", "Идея не найдена."));
    }
    let new_id = guru_db::new_id();
    let c = domain::new_creative(&l.workspace, new_id.to_string()).map_err(edit_error)?;
    if !guru_db::product_vk::insert_creative(
        &state.pool,
        id,
        product_id,
        &VkCreativeRow {
            id: new_id,
            campaign_goal: c.campaign_goal,
            status: c.status.key().to_owned(),
            ..VkCreativeRow::default()
        },
        domain::CREATIVES_MAX as i64,
    )
    .await?
    {
        return Err(edit_error(EditError::Limit));
    }
    respond(&state, &user, id, product_id).await
}

/// A value of a creative card («Готово» / «Запущено» need the card complete).
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/vk/creatives/{creative}", tag = "implementation",
    request_body = VkAdsCreativeFieldInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("creative" = Uuid, Path)),
    responses((status = 200, body = VkAds), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn edit_vk_creative(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, creative)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<VkAdsCreativeFieldInput>,
) -> ApiResult<Json<VkAds>> {
    for _ in 0..3 {
        let l = Loaded::load(&state, &user, id, product_id).await?;
        let key = creative.to_string();
        let card = l
            .workspace
            .creatives
            .iter()
            .find(|c| c.id == key)
            .ok_or(ApiError::NotFound)?;
        let up = l.upstream();
        let model = Model::new(&l.workspace, &l.sources, &up);
        let value = domain::normalize_creative(&model, card, input.field, &input.value)
            .map_err(edit_error)?;
        if guru_db::product_vk::apply_checked(
            &state.pool,
            user.id,
            id,
            product_id,
            &l.snapshot,
            CheckedEdit::Creative {
                id: creative,
                column: input.field.column(),
                value: &value,
            },
        )
        .await?
        {
            return respond(&state, &user, id, product_id).await;
        }
    }
    Err(ApiError::Busy(
        "Настройки VK одновременно изменили в другом окне. Повторите действие.",
    ))
}

/// «Удалить карточку».
#[utoipa::path(delete, path = "/api/projects/{id}/products/{product_id}/implementation/vk/creatives/{creative}", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("creative" = Uuid, Path)),
    responses((status = 200, body = VkAds), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn delete_vk_creative(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, creative)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiResult<Json<VkAds>> {
    require_scope(&state, &user, id, Scope::Product(product_id)).await?;
    if !guru_db::product_vk::delete_creative(&state.pool, id, product_id, creative).await? {
        return Err(ApiError::NotFound);
    }
    respond(&state, &user, id, product_id).await
}

/// A value of the «Таргет · VK Реклама» card (selects, texts, the JTBD, the targeting fields).
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/vk/target/field", tag = "implementation",
    request_body = VkAdsTargetFieldInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = VkAds), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_vk_target_field(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<VkAdsTargetFieldInput>,
) -> ApiResult<Json<VkAds>> {
    let l = Loaded::load(&state, &user, id, product_id).await?;
    let value = input
        .field
        .normalize(&input.value)
        .ok_or_else(|| ApiError::validation("value", "Недопустимое значение."))?;
    if input.field == TargetField::Jtbd
        && !value.is_empty()
        && !l.jtbd.iter().any(|(k, _)| *k == value)
    {
        return Err(ApiError::validation("value", "JTBD не найден."));
    }
    guru_db::product_vk::save_target_text(
        &state.pool,
        id,
        product_id,
        input.field.column(),
        &value,
    )
    .await?;
    respond(&state, &user, id, product_id).await
}

/// «Сегмент аудитории» of the card: a Gate 1 portrait or none; the JTBD choice is cleared.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/vk/target/segment", tag = "implementation",
    request_body = VkAdsTargetSegmentInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = VkAds), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_vk_target_segment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<VkAdsTargetSegmentInput>,
) -> ApiResult<Json<VkAds>> {
    let l = Loaded::load(&state, &user, id, product_id).await?;
    if input
        .segment_id
        .is_some_and(|s| !l.segments.iter().any(|x| x.id == s))
    {
        return Err(ApiError::validation(
            "segment_id",
            "Выберите сегмент из списка.",
        ));
    }
    guru_db::product_vk::save_target_segment(&state.pool, id, product_id, input.segment_id).await?;
    respond(&state, &user, id, product_id).await
}

//! Gate 3 «Реализация» → «Платные инструменты продукта»: the «Яндекс Директ / РСЯ · Продукт/Услуга» editor (one ad
//! group per Gate 1 JTBD, combinatorial ads, the launch with the strategy computed from the Search forecast) and the
//! «Яндекс Директ / Мастер кампаний · Продукт/Услуга» campaign card. Every write answers with the whole block
//! (`ProductPaidTools`). Rules: docs/domain/02-gates-3-5.md «Яндекс Директ / РСЯ · Продукт/Услуга» and «Яндекс
//! Директ / Мастер кампаний · Продукт/Услуга».

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::product_rsya::{MasterRow, RsyaBuildRow, RsyaGroupRow};
use guru_domain::marketing::ChannelRow;
use guru_domain::master_campaign::{self as master, Decision, LaunchStatus};
use guru_domain::rsya_build::{
    self as domain, Ad, AdIssue, CampaignIssue, CardReadiness, Content, CtaCategory, DirectPanel,
    Edit, EditError, Field, GroupIssue, ImageFamily, ImageIssue, LaunchCount, Placement,
    PlacementDuplicate, Volume, VolumeCheck,
};
use serde::{Deserialize, Serialize};
use sqlx::types::Json as DbJson;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::product_rsya_plan::{self as plan, RsyaPlanView};
use crate::routes::product_search::{Loaded, ProductPaidTools, SearchSegmentOption, load, respond};
use crate::routes::starting_point::BlockStatus;

pub fn router() -> Router<AppState> {
    let base = "/projects/{id}/products/{product_id}/implementation";
    Router::new()
        .route(&format!("{base}/rsya/field"), put(set_rsya_field))
        .route(&format!("{base}/rsya/checks"), put(set_rsya_check))
        .route(
            &format!("{base}/rsya/plan-versions"),
            post(plan::approve_rsya_plan),
        )
        .route(
            &format!("{base}/rsya/plan-versions/{{version_id}}"),
            get(plan::get_rsya_plan_version),
        )
        .route(&format!("{base}/rsya/placements"), post(add_rsya_placement))
        .route(
            &format!("{base}/rsya/placements/{{placement}}"),
            put(edit_rsya_placement).delete(delete_rsya_placement),
        )
        .route(&format!("{base}/rsya/groups"), post(add_rsya_group))
        .route(
            &format!("{base}/rsya/groups/{{group}}"),
            put(edit_rsya_group).delete(delete_rsya_group),
        )
        .route(
            &format!("{base}/rsya/groups/{{group}}/fixed"),
            put(set_rsya_group_fixed),
        )
        .route(
            &format!("{base}/rsya/groups/{{group}}/duplicate"),
            post(duplicate_rsya_group),
        )
        .route(&format!("{base}/master/field"), put(set_master_field))
        .route(&format!("{base}/master/segment"), put(set_master_segment))
}

/// The РСЯ and Мастер кампаний sources besides what the Search block loads.
pub(crate) struct Extra {
    rsya: RsyaBuildRow,
    groups: Vec<RsyaGroupRow>,
    master: MasterRow,
    /// Gate 0 channel «Яндекс Директ | РСЯ»: `(kind, platform)`.
    rsya_channel: (String, String),
    master_channel: (String, String),
    /// «Фундамент группы»: the product's first segment and its offer, the offer's CTA (the target action).
    segment: String,
    offer: String,
    cta: String,
    /// Gate 2 «Яндекс Метрика · Компания» counter ID.
    counter: String,
    goal: Option<guru_db::product_yandex::Values>,
    bound_counter: Option<String>,
    competitor_sites: Vec<String>,
    has_competitors: bool,
}

impl Extra {
    pub(crate) async fn load(
        state: &AppState,
        user: &CurrentUser,
        pid: Uuid,
        product: Uuid,
        channels: &[ChannelRow],
    ) -> ApiResult<Self> {
        let pool = &state.pool;
        let channel = |key: &str| {
            channels
                .iter()
                .find(|r| r.key == Some(key))
                .map(|r| (r.kind.clone(), r.platform.clone()))
                .unwrap_or_default()
        };
        let foundation = crate::routes::product_foundation::get_product_foundation(
            State(state.clone()),
            user.clone(),
            Path((pid, product)),
        )
        .await?
        .0;
        let competitors: Vec<_> = guru_db::product_comparison::competitors(pool, user.id, pid)
            .await?
            .into_iter()
            .filter(|c| c.product_id == product)
            .collect();
        let goal = guru_db::product_yandex::values(pool, user.id, pid, product).await?;
        let bound_counter = if goal.as_ref().is_some_and(|g| g.goal_id.is_some()) {
            crate::routes::yandex::connected_sources(state, user, pid)
                .await?
                .into_iter()
                .find_map(|(source, id)| {
                    (source == guru_domain::yandex::Source::Metrika).then_some(id)
                })
                .flatten()
        } else {
            None
        };
        Ok(Extra {
            rsya: guru_db::product_rsya::rsya_build(pool, user.id, pid, product)
                .await?
                .unwrap_or_default(),
            groups: guru_db::product_rsya::rsya_groups(pool, user.id, pid, product).await?,
            master: guru_db::product_rsya::master(pool, user.id, pid, product)
                .await?
                .unwrap_or_default(),
            rsya_channel: channel("direct-rsya"),
            master_channel: channel("direct-master"),
            segment: foundation
                .segments
                .first()
                .map(|s| s.value.clone())
                .unwrap_or_default(),
            offer: foundation.offer.value.clone(),
            cta: foundation.offer.cta_primary.clone(),
            counter: guru_db::metrika_company::get(pool, user.id, pid)
                .await?
                .and_then(|v| v.counter_id)
                .map(|c| c.trim().to_owned())
                .filter(|c| !c.is_empty())
                .or_else(|| bound_counter.clone())
                .unwrap_or_default(),
            goal,
            bound_counter,
            has_competitors: !competitors.is_empty(),
            competitor_sites: competitors.into_iter().map(|c| c.site_domain).collect(),
        })
    }
    fn goal_id(&self) -> &str {
        self.goal
            .as_ref()
            .and_then(|goal| {
                domain::current_product_goal(
                    goal.goal_id.as_deref(),
                    goal.goal_counter.as_deref(),
                    &self.counter,
                    self.bound_counter.as_deref(),
                )
            })
            .unwrap_or_default()
    }
}

/// A free JTBD for «— выберите JTBD для новой группы —».
#[derive(Debug, Serialize, ToSchema)]
pub struct RsyaJtbdOption {
    pub key: String,
    pub text: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RsyaImageView {
    pub family: ImageFamily,
    pub issues: Vec<ImageIssue>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RsyaAdView {
    pub ad: Ad,
    /// «Готово к переносу» / «В работе».
    pub ready: bool,
    pub issues: Vec<AdIssue>,
    /// One per image of `ad.images`.
    pub images: Vec<RsyaImageView>,
    pub callout_length: u32,
    pub callout_warning: Option<domain::CalloutWarning>,
    /// «Совпадает со ссылкой N…» per sitelink.
    pub sitelink_duplicates: Vec<Option<u32>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RsyaGroupView {
    pub id: Uuid,
    /// «Группа N».
    pub number: u32,
    pub jtbd_key: String,
    /// «JTBD … зафиксирован».
    pub jtbd: String,
    pub fixed: bool,
    /// The group pill (`g4RsyaGroupCardReadinessV458`).
    pub status: BlockStatus,
    /// The launch status (`g4RsyaGroupStatusV289`).
    pub launch_status: BlockStatus,
    pub readiness: CardReadiness,
    pub issues: Vec<GroupIssue>,
    /// The manual name; empty = the JTBD («← равно JTBD»).
    pub name: String,
    /// The manual keywords; empty = `default_keywords`.
    pub keywords: String,
    /// «← Gate 1 · N · Норма»: the JTBD's Search phrases with the status «Норма».
    pub default_keywords: Vec<String>,
    pub interests: String,
    /// «N фраз».
    pub phrase_count: u32,
    /// «×» is enabled: an editing group and not the only one.
    pub can_delete: bool,
    pub ads: Vec<RsyaAdView>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RsyaPromotion {
    pub kind: String,
    pub description: String,
    pub discount: String,
    pub code: String,
    pub from: String,
    pub to: String,
    pub url: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RsyaPlacementView {
    pub placement: Placement,
    pub duplicate: Option<PlacementDuplicate>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RsyaLaunchAd {
    pub number: u32,
    pub headings: Vec<String>,
    pub texts: Vec<String>,
    /// File names (or links) of the images with a file.
    pub images: Vec<String>,
    pub cta: domain::Cta,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RsyaLaunchGroup {
    pub id: Uuid,
    pub number: u32,
    /// The effective name («JTBD: …»).
    pub name: String,
    pub fixed: bool,
    pub status: BlockStatus,
    /// «4. Ключевые фразы».
    pub keywords: String,
    pub sitelinks: Vec<String>,
    pub callouts: Vec<String>,
    pub ads: Vec<RsyaLaunchAd>,
}

/// «2 Запуск».
#[derive(Debug, Serialize, ToSchema)]
pub struct RsyaLaunch {
    /// «Готово N из M».
    pub count: LaunchCount,
    pub campaign_issues: Vec<CampaignIssue>,
    /// «1. Страница сайта»: the product URL from the Gate 0 platform.
    pub landing_url: String,
    /// The saved name; empty = `suggested_name`.
    pub campaign_name: String,
    pub suggested_name: String,
    pub geography: String,
    /// The saved start date; empty = `suggested_start` («ближайший понедельник»).
    pub launch_date: String,
    pub suggested_start: String,
    /// «Запуск в понедельник».
    pub monday: bool,
    pub utm_template: String,
    pub recommended_utm: String,
    /// «Итоговая ссылка с UTM» with the saved or recommended template.
    pub final_url: String,
    pub promotion: RsyaPromotion,
    pub panel: DirectPanel,
    /// «Своя оценка цены заявки, ₽».
    pub expected_cpa: String,
    pub volume: Volume,
    pub volume_check: VolumeCheck,
    /// Current company counter and the product goal selected in Gate 2.
    pub counter: String,
    pub goal: String,
    pub goal_name: Option<String>,
    pub goal_counter_mismatch: bool,
    /// The landing's host for «<домен> · <счётчик>».
    pub domain: String,
    /// «Проверки перед запуском»: `goal_green`, `balance_ready`.
    pub checks: Vec<String>,
    pub starter_placements: Vec<String>,
    pub placements: Vec<RsyaPlacementView>,
    pub exclusions_copy: String,
    /// «6. Интересы и привычки»: competitor site domains (Gate 1 «Сравнение проектов»).
    pub competitor_domains: Vec<String>,
    pub has_competitors: bool,
    /// «5. Кнопка · Рекомендация для целевого действия».
    pub cta_category: CtaCategory,
    pub groups: Vec<RsyaLaunchGroup>,
}

/// «Яндекс Директ / РСЯ · Продукт/Услуга».
#[derive(Debug, Serialize, ToSchema)]
pub struct RsyaBuild {
    pub status: BlockStatus,
    /// «N групп · M объявлений».
    pub ad_count: u32,
    /// JTBD without a group.
    pub available_jtbd: Vec<RsyaJtbdOption>,
    pub groups: Vec<RsyaGroupView>,
    /// «Рекомендация: …» of the button.
    pub cta_category: CtaCategory,
    /// The target action the recommendation reads (the offer's CTA).
    pub target_action: String,
    /// «Фундамент группы»: the product's Gate 1 segment and offer.
    pub segment: String,
    pub offer: String,
    pub launch: RsyaLaunch,
    pub plan: RsyaPlanView,
}

/// «Аудитория и настройки канала» summary of the chosen segment.
#[derive(Debug, Serialize, ToSchema)]
pub struct MasterCampaignSummary {
    pub who: String,
    pub need: String,
    pub jtbd: String,
    pub value: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MasterCampaignTargeting {
    pub field: master::Field,
    pub value: String,
}

/// «Яндекс Директ / Мастер кампаний · Продукт/Услуга».
#[derive(Debug, Serialize, ToSchema)]
pub struct MasterCampaignCard {
    pub status: BlockStatus,
    pub label: master::Label,
    pub decision: Option<Decision>,
    pub launch_status: Option<LaunchStatus>,
    pub campaign_name: String,
    pub objective: String,
    pub budget: String,
    pub utm: String,
    /// «Креатив / объявление».
    pub creative: String,
    /// «Следующее действие».
    pub notes: String,
    /// Placeholders.
    pub default_name: String,
    pub default_objective: Option<String>,
    /// «Посадочная · из Платформы»; empty = «URL не указан».
    pub landing_url: String,
    pub segment_id: Option<Uuid>,
    pub segments: Vec<SearchSegmentOption>,
    pub jtbd_key: String,
    pub jtbd_options: Vec<RsyaJtbdOption>,
    pub summary: Option<MasterCampaignSummary>,
    pub targeting: Vec<MasterCampaignTargeting>,
}

fn ads_of(g: &RsyaGroupRow) -> Vec<Ad> {
    serde_json::from_value(g.ads.0.clone()).unwrap_or_default()
}

fn content_of(g: &RsyaGroupRow) -> Content {
    Content {
        name: g.name.clone(),
        keywords: g.keywords.clone(),
        interests: g.interests.clone(),
        ads: ads_of(g),
    }
}

fn store(g: &mut RsyaGroupRow, c: &Content) {
    g.name.clone_from(&c.name);
    g.keywords.clone_from(&c.keywords);
    g.interests.clone_from(&c.interests);
    g.ads = DbJson(serde_json::to_value(&c.ads).unwrap_or_default());
}

fn placements_of(b: &RsyaBuildRow) -> Vec<Placement> {
    serde_json::from_value(b.placements.0.clone()).unwrap_or_default()
}

fn host(url: &str) -> String {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or("");
    let h = rest.split(['/', '?', '#']).next().unwrap_or("");
    h.strip_prefix("www.").unwrap_or(h).to_owned()
}

fn volume_check(b: &RsyaBuildRow) -> VolumeCheck {
    VolumeCheck {
        from: b.volume_from.clone(),
        to: b.volume_to.clone(),
        count: b.volume_count.clone(),
        evidence_url: b.volume_evidence.clone(),
        checked_at: b.volume_checked_at,
        goal_id: b.volume_goal_id.clone(),
        counter_id: b.volume_counter_id.clone(),
    }
}

fn today(now: DateTime<Utc>) -> chrono::NaiveDate {
    guru_domain::passport_metrics::control_day(now)
}

/// A group as the rules read it: the manual name / keywords or their Gate 1 defaults.
fn rule_group(l: &Loaded, g: &RsyaGroupRow) -> (domain::Group, Vec<String>, String) {
    let jtbd = l.jtbd_text(&g.jtbd_key);
    // The Search group of the same JTBD, else every Gate 1 phrase of the JTBD.
    let search = l.ordered().into_iter().find(|s| s.jtbd_key == g.jtbd_key);
    let keys: Vec<String> = match search {
        Some(s) if !s.phrases.is_empty() => s.phrases.clone(),
        _ => l
            .jtbd
            .iter()
            .find(|(k, ..)| *k == g.jtbd_key)
            .map(|(.., keys)| keys.clone())
            .unwrap_or_default(),
    };
    let phrases: Vec<_> = keys.iter().map(|k| l.phrase(k)).collect();
    let defaults = domain::default_keywords(&phrases, &l.not_relevant);
    let name = if g.name.trim().is_empty() {
        jtbd.clone()
    } else {
        g.name.clone()
    };
    let keywords = if g.keywords.trim().is_empty() {
        defaults.join("\n")
    } else {
        g.keywords.clone()
    };
    (
        domain::Group {
            name,
            keywords,
            interests: g.interests.clone(),
            ads: ads_of(g),
        },
        defaults,
        jtbd,
    )
}

fn foundation(l: &Loaded, jtbd: &str) -> domain::Foundation {
    domain::Foundation {
        segment: l.paid.segment.clone(),
        jtbd: jtbd.to_owned(),
        offer: l.paid.offer.clone(),
    }
}

fn line_count(text: &str) -> u32 {
    text.lines().filter(|v| !v.trim().is_empty()).count() as u32
}

pub(crate) fn rsya_view(l: &Loaded) -> RsyaBuild {
    let e = &l.paid;
    let b = &e.rsya;
    let now = Utc::now();
    let landing = l.landing.as_str();
    let occupied: Vec<&str> = e.groups.iter().map(|g| g.jtbd_key.as_str()).collect();
    let mut groups = Vec::new();
    let mut launch_groups = Vec::new();
    let mut statuses = Vec::new();
    for (i, g) in e.groups.iter().enumerate() {
        let (rule, defaults, jtbd) = rule_group(l, g);
        let f = foundation(l, &jtbd);
        let readiness = domain::card_readiness(&rule);
        let launch_status = domain::group_status(&rule, &f, landing);
        statuses.push((g.fixed, launch_status));
        let ads: Vec<RsyaAdView> = rule
            .ads
            .iter()
            .map(|a| {
                let issues = domain::ad_issues(a, landing);
                RsyaAdView {
                    ready: issues.is_empty(),
                    issues,
                    images: a
                        .images
                        .iter()
                        .map(|im| RsyaImageView {
                            family: domain::image_family(im.width, im.height),
                            issues: domain::image_issues(im),
                        })
                        .collect(),
                    callout_length: a.callout_length(),
                    callout_warning: domain::callout_warning(a.callout_length()),
                    sitelink_duplicates: (0..a.sitelinks.len())
                        .map(|s| domain::sitelink_duplicate(&a.sitelinks, s))
                        .collect(),
                    ad: a.clone(),
                }
            })
            .collect();
        launch_groups.push(RsyaLaunchGroup {
            id: g.id,
            number: i as u32 + 1,
            name: rule.name.clone(),
            fixed: g.fixed,
            status: launch_status.into(),
            keywords: rule.keywords.clone(),
            sitelinks: domain::launch_extras(&rule.ads, true),
            callouts: domain::launch_extras(&rule.ads, false),
            ads: rule
                .ads
                .iter()
                .enumerate()
                .map(|(n, a)| RsyaLaunchAd {
                    number: n as u32 + 1,
                    headings: a
                        .headings
                        .iter()
                        .map(|v| v.trim().to_owned())
                        .filter(|v| !v.is_empty())
                        .collect(),
                    texts: a
                        .texts
                        .iter()
                        .map(|v| v.trim().to_owned())
                        .filter(|v| !v.is_empty())
                        .collect(),
                    images: a
                        .images
                        .iter()
                        .filter(|im| !im.url.trim().is_empty())
                        .map(|im| {
                            if im.name.trim().is_empty() {
                                im.url.clone()
                            } else {
                                im.name.clone()
                            }
                        })
                        .collect(),
                    cta: a.cta,
                })
                .collect(),
        });
        groups.push(RsyaGroupView {
            id: g.id,
            number: i as u32 + 1,
            jtbd_key: g.jtbd_key.clone(),
            jtbd,
            fixed: g.fixed,
            status: if readiness.ready {
                BlockStatus::Ready
            } else {
                BlockStatus::InProgress
            },
            launch_status: launch_status.into(),
            issues: domain::group_issues(&rule, &f),
            readiness,
            name: g.name.clone(),
            keywords: g.keywords.clone(),
            phrase_count: line_count(&rule.keywords),
            default_keywords: defaults,
            interests: g.interests.clone(),
            can_delete: !g.fixed && e.groups.len() > 1,
            ads,
        });
    }
    let check = volume_check(b);
    let goal = e.goal_id().to_owned();
    let volume = domain::volume(&check, &goal, &e.counter, today(now), now);
    let search_groups: Vec<Vec<_>> = l
        .ordered()
        .into_iter()
        .map(|s| s.phrases.iter().map(|k| l.phrase(k)).collect())
        .collect();
    let panel = domain::direct_panel(&search_groups, &b.expected_cpa, &volume);
    let placements = placements_of(b);
    let campaign = domain::CampaignInput {
        geography: b.geography.clone(),
        counter: e.counter.clone(),
        goal: goal.clone(),
        placements: placements.clone(),
    };
    let campaign_issues = domain::campaign_issues(&campaign, &panel, &volume);
    let campaign_ready = campaign_issues.is_empty();
    let count = domain::launch_count(campaign_ready, &statuses);
    let touched = statuses
        .iter()
        .any(|(_, s)| *s != guru_domain::gate0::BlockStatus::NotStarted)
        || [
            &b.campaign_name,
            &b.geography,
            &b.launch_date,
            &b.utm_template,
            &b.promotion_type,
            &b.promotion_description,
            &b.promotion_discount,
            &b.promotion_code,
            &b.promotion_from,
            &b.promotion_to,
            &b.promotion_url,
            &b.expected_cpa,
            &b.volume_from,
            &b.volume_to,
            &b.volume_count,
            &b.volume_evidence,
            &e.counter,
        ]
        .iter()
        .any(|v| !v.trim().is_empty())
        || !placements.is_empty()
        || !b.prelaunch_checks.is_empty();
    let groups_ready = statuses
        .iter()
        .all(|(_, s)| *s == guru_domain::gate0::BlockStatus::Ready);
    let template = if b.utm_template.trim().is_empty() {
        domain::UTM_TEMPLATE
    } else {
        b.utm_template.as_str()
    };
    let suggested_start = domain::next_monday(today(now)).to_string();
    let start = if b.launch_date.is_empty() {
        suggested_start.clone()
    } else {
        b.launch_date.clone()
    };
    let cta_category = domain::cta_category(&e.cta);
    let suggested_name = domain::campaign_name(&e.rsya_channel.0, &l.name, &e.rsya_channel.1);
    let exclusions_copy = domain::exclusions_copy(&placements);
    let plan_campaign = plan::RsyaPlanCampaign {
        name: if b.campaign_name.trim().is_empty() {
            suggested_name.clone()
        } else {
            b.campaign_name.clone()
        },
        geography: b.geography.clone(),
        strategy: panel.strategy,
        utm_template: template.to_owned(),
        excluded_placements: exclusions_copy.clone(),
        expected_cpa: b.expected_cpa.clone(),
    };
    RsyaBuild {
        status: domain::card_status(touched, campaign_ready, groups_ready).into(),
        ad_count: groups.iter().map(|g| g.ads.len() as u32).sum(),
        available_jtbd: l
            .jtbd
            .iter()
            .filter(|(k, ..)| !occupied.contains(&k.as_str()))
            .map(|(k, t, ..)| RsyaJtbdOption {
                key: k.clone(),
                text: t.clone(),
            })
            .collect(),
        groups,
        cta_category,
        target_action: e.cta.clone(),
        segment: e.segment.clone(),
        offer: e.offer.clone(),
        plan: plan::view(l, plan_campaign, &launch_groups, &e.counter),
        launch: RsyaLaunch {
            count,
            campaign_issues,
            landing_url: l.landing.clone(),
            campaign_name: b.campaign_name.clone(),
            suggested_name,
            geography: b.geography.clone(),
            launch_date: b.launch_date.clone(),
            suggested_start,
            monday: domain::is_monday(&start),
            utm_template: b.utm_template.clone(),
            recommended_utm: domain::UTM_TEMPLATE.to_owned(),
            final_url: guru_domain::search_build::final_url(&l.landing, template),
            promotion: RsyaPromotion {
                kind: b.promotion_type.clone(),
                description: b.promotion_description.clone(),
                discount: b.promotion_discount.clone(),
                code: b.promotion_code.clone(),
                from: b.promotion_from.clone(),
                to: b.promotion_to.clone(),
                url: b.promotion_url.clone(),
            },
            panel,
            expected_cpa: b.expected_cpa.clone(),
            volume,
            volume_check: check,
            counter: e.counter.clone(),
            goal_name: e.goal.as_ref().and_then(|g| g.goal_name.clone()),
            goal_counter_mismatch: goal.is_empty()
                && e.goal.as_ref().is_some_and(|g| g.goal_id.is_some()),
            goal,
            domain: host(&l.landing),
            checks: b.prelaunch_checks.clone(),
            starter_placements: domain::STARTER_PLACEMENTS
                .iter()
                .map(|p| (*p).to_owned())
                .collect(),
            placements: (0..placements.len())
                .map(|i| RsyaPlacementView {
                    duplicate: domain::placement_duplicate(&placements, i),
                    placement: placements[i].clone(),
                })
                .collect(),
            exclusions_copy,
            competitor_domains: domain::competitor_domains(
                e.competitor_sites.iter().map(String::as_str),
            ),
            has_competitors: e.has_competitors,
            cta_category,
            groups: launch_groups,
        },
    }
}

pub(crate) fn master_view(l: &Loaded) -> MasterCampaignCard {
    let m = &l.paid.master;
    let c = master::Campaign {
        decision: Decision::parse(&m.decision),
        launch_status: LaunchStatus::parse(&m.launch_status),
        name: m.campaign_name.clone(),
        objective: m.objective.clone(),
        budget: m.budget.clone(),
        utm: m.utm.clone(),
        creative: m.creative.clone(),
    };
    let segment_id = m
        .segment_id
        .filter(|id| l.segments.iter().any(|s| s.id == *id));
    let jtbd_options: Vec<RsyaJtbdOption> = l
        .jtbd
        .iter()
        .map(|(k, t, ..)| RsyaJtbdOption {
            key: k.clone(),
            text: t.clone(),
        })
        .collect();
    let summary = segment_id.and_then(|id| {
        l.portraits
            .iter()
            .find(|(p, ..)| *p == id)
            .map(|(_, who, need, value)| MasterCampaignSummary {
                who: who.trim().to_owned(),
                need: need.trim().to_owned(),
                jtbd: l.jtbd_text(&m.jtbd_key),
                value: value.trim().to_owned(),
            })
    });
    let targeting = [
        &m.geography,
        &m.age,
        &m.gender,
        &m.search_queries,
        &m.interests,
        &m.communities,
        &m.customer_bases,
        &m.site_visitors,
        &m.lookalikes,
    ];
    MasterCampaignCard {
        status: master::status(&c, &l.landing).into(),
        label: master::label(&c),
        decision: c.decision,
        launch_status: c.launch_status,
        default_name: master::default_name(
            &l.paid.master_channel.1,
            &l.paid.master_channel.0,
            &l.name,
        ),
        default_objective: master::default_objective(&l.paid.offer, &l.paid.cta),
        campaign_name: c.name,
        objective: c.objective,
        budget: c.budget,
        utm: c.utm,
        creative: c.creative,
        notes: m.notes.clone(),
        landing_url: l.landing.clone(),
        segment_id,
        segments: l
            .segments
            .iter()
            .map(|s| SearchSegmentOption {
                id: s.id,
                name: s.name.clone(),
            })
            .collect(),
        jtbd_key: if segment_id.is_some() {
            m.jtbd_key.clone()
        } else {
            String::new()
        },
        jtbd_options,
        summary,
        targeting: master::Field::TARGETING
            .iter()
            .zip(targeting)
            .map(|(f, v)| MasterCampaignTargeting {
                field: *f,
                value: v.clone(),
            })
            .collect(),
    }
}

fn edit_error(e: EditError) -> ApiError {
    let message = match e {
        EditError::TooLong => "Слишком длинный текст.",
        EditError::NoItem => "Элемент не найден.",
        EditError::Limit => "Достигнут лимит.",
        EditError::Last => "Последний элемент нельзя удалить.",
    };
    ApiError::validation("value", message)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RsyaFieldInput {
    pub field: Field,
    pub value: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RsyaCheckInput {
    /// `goal_green` or `balance_ready`.
    pub key: String,
    pub checked: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RsyaPlacementField {
    Placement,
    Reason,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RsyaPlacementInput {
    pub field: RsyaPlacementField,
    pub value: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RsyaGroupAddInput {
    /// `primary` or an additional JTBD id without a group; empty for the first group of a product (no JTBD).
    pub jtbd: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RsyaGroupFixedInput {
    pub fixed: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MasterCampaignFieldInput {
    pub field: master::Field,
    pub value: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MasterCampaignSegmentInput {
    pub segment_id: Option<Uuid>,
}

/// «Проверки перед запуском» keys.
const CHECKS: [&str; 2] = ["goal_green", "balance_ready"];

fn column(field: Field) -> &'static str {
    match field {
        Field::CampaignName => "campaign_name",
        Field::Geography => "geography",
        Field::LaunchDate => "launch_date",
        Field::UtmTemplate => "utm_template",
        Field::PromotionType => "promotion_type",
        Field::PromotionDescription => "promotion_description",
        Field::PromotionDiscount => "promotion_discount",
        Field::PromotionCode => "promotion_code",
        Field::PromotionFrom => "promotion_from",
        Field::PromotionTo => "promotion_to",
        Field::PromotionUrl => "promotion_url",
        Field::ExpectedCpa => "expected_cpa",
        Field::VolumeFrom => "volume_from",
        Field::VolumeTo => "volume_to",
        Field::VolumeCount => "volume_count",
        Field::VolumeEvidence => "volume_evidence",
    }
}

/// A campaign value of «Запуск» (name, geography, dates, UTM, promotion, own estimate, volume check).
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/rsya/field", tag = "implementation",
    request_body = RsyaFieldInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_rsya_field(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<RsyaFieldInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    let value = domain::normalize_field(input.field, &input.value).map_err(|e| match e {
        EditError::TooLong => ApiError::validation("value", "Слишком длинный текст."),
        _ => ApiError::validation("value", "Недопустимое значение."),
    })?;
    let mut tx = state.pool.begin().await?;
    guru_db::product_rsya::save_rsya_text(&mut *tx, id, product_id, column(input.field), &value)
        .await?;
    if matches!(
        input.field,
        Field::VolumeFrom | Field::VolumeTo | Field::VolumeCount
    ) {
        let next = domain::volume_entry(
            &volume_check(&l.paid.rsya),
            input.field,
            &value,
            l.paid.goal_id(),
            &l.paid.counter,
            Utc::now(),
        );
        guru_db::product_rsya::save_rsya_volume_stamp(
            &mut *tx,
            id,
            product_id,
            next.checked_at,
            &next.goal_id,
            &next.counter_id,
        )
        .await?;
    }
    tx.commit().await?;
    respond(&state, &user, id, product_id).await
}

/// «Цель в Директе зелёная, не серая» / «На балансе аккаунта хватает на недельный бюджет».
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/rsya/checks", tag = "implementation",
    request_body = RsyaCheckInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_rsya_check(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<RsyaCheckInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    load(&state, &user, id, product_id).await?;
    if !CHECKS.contains(&input.key.as_str()) {
        return Err(ApiError::validation("key", "Неизвестный пункт."));
    }
    guru_db::product_rsya::set_rsya_check(&state.pool, id, product_id, &input.key, input.checked)
        .await?;
    respond(&state, &user, id, product_id).await
}

async fn save_placements(
    state: &AppState,
    id: Uuid,
    product_id: Uuid,
    rows: &[Placement],
) -> ApiResult<()> {
    let value = DbJson(serde_json::to_value(rows).unwrap_or_default());
    guru_db::product_rsya::save_rsya_placements(&state.pool, id, product_id, &value).await?;
    Ok(())
}

/// «+ Добавить площадку» (up to 1000).
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/implementation/rsya/placements", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_rsya_placement(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    let mut rows = placements_of(&l.paid.rsya);
    if rows.len() >= domain::MAX_PLACEMENTS {
        return Err(ApiError::validation("placement", "Не более 1000 площадок."));
    }
    rows.push(Placement {
        id: guru_db::new_id().to_string(),
        ..Placement::default()
    });
    save_placements(&state, id, product_id, &rows).await?;
    respond(&state, &user, id, product_id).await
}

/// «Площадка / домен» or «Причина исключения».
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/rsya/placements/{placement}", tag = "implementation",
    request_body = RsyaPlacementInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("placement" = String, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn edit_rsya_placement(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, placement)): Path<(Uuid, Uuid, String)>,
    Json(input): Json<RsyaPlacementInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    let mut rows = placements_of(&l.paid.rsya);
    let row = rows
        .iter_mut()
        .find(|r| r.id == placement)
        .ok_or(ApiError::NotFound)?;
    if input.value.chars().count() > domain::TEXT_MAX {
        return Err(ApiError::validation("value", "Слишком длинный текст."));
    }
    match input.field {
        RsyaPlacementField::Placement => row.placement = input.value,
        RsyaPlacementField::Reason => row.reason = input.value,
    }
    save_placements(&state, id, product_id, &rows).await?;
    respond(&state, &user, id, product_id).await
}

/// «×» of a placement.
#[utoipa::path(delete, path = "/api/projects/{id}/products/{product_id}/implementation/rsya/placements/{placement}", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("placement" = String, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn delete_rsya_placement(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, placement)): Path<(Uuid, Uuid, String)>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    let mut rows = placements_of(&l.paid.rsya);
    let before = rows.len();
    rows.retain(|r| r.id != placement);
    if rows.len() == before {
        return Err(ApiError::NotFound);
    }
    save_placements(&state, id, product_id, &rows).await?;
    respond(&state, &user, id, product_id).await
}

fn new_group(jtbd_key: &str) -> RsyaGroupRow {
    let mut g = RsyaGroupRow {
        id: guru_db::new_id(),
        jtbd_key: jtbd_key.to_owned(),
        fixed: false,
        fixed_at: None,
        name: String::new(),
        keywords: String::new(),
        interests: String::new(),
        ads: DbJson(serde_json::Value::Null),
    };
    store(
        &mut g,
        &Content {
            ads: vec![Ad::blank(guru_db::new_id().to_string())],
            ..Content::default()
        },
    );
    g
}

/// «+ Добавить группу»: an editing group for a JTBD without one, with one empty ad.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/implementation/rsya/groups", tag = "implementation",
    request_body = RsyaGroupAddInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_rsya_group(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<RsyaGroupAddInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    // The first group may have no JTBD (legacy creates it on opening a card of a product without a free JTBD).
    let first_without_jtbd = input.jtbd.is_empty() && l.paid.groups.is_empty();
    if !first_without_jtbd && !l.jtbd.iter().any(|(k, ..)| *k == input.jtbd) {
        return Err(ApiError::validation("jtbd", "JTBD не найден."));
    }
    let g = new_group(&input.jtbd);
    if !guru_db::product_rsya::insert_rsya_group(&state.pool, id, product_id, &g).await? {
        return Err(ApiError::validation(
            "jtbd",
            "У этого JTBD уже есть группа.",
        ));
    }
    respond(&state, &user, id, product_id).await
}

fn find(l: &Loaded, group: Uuid) -> ApiResult<RsyaGroupRow> {
    l.paid
        .groups
        .iter()
        .find(|g| g.id == group)
        .cloned()
        .ok_or(ApiError::NotFound)
}

/// An image value must be an http(s) link or an image uploaded to this project.
fn image_allowed(project: Uuid, url: &str) -> bool {
    let u = url.trim();
    u.is_empty()
        || domain::url_valid(u)
        || guru_domain::site_image::parse_value(&project.to_string(), u).is_some()
}

/// One edit of a group: name, keywords, interests, ads and their headings, texts, images, button, callouts,
/// sitelinks.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/rsya/groups/{group}", tag = "implementation",
    request_body = Edit,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("group" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn edit_rsya_group(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, group)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<Edit>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    let mut g = find(&l, group)?;
    if g.fixed {
        return Err(ApiError::validation(
            "group",
            "Группа зафиксирована. Верните её в редактирование.",
        ));
    }
    if let Edit::ImageAdd { image, .. } | Edit::ImageSet { image, .. } = &input
        && !image_allowed(id, &image.url)
    {
        return Err(ApiError::validation(
            "image",
            "Укажите полный URL с http:// или https://",
        ));
    }
    let mut new_id = || guru_db::new_id().to_string();
    let next = domain::apply(&content_of(&g), &input, &mut new_id).map_err(edit_error)?;
    store(&mut g, &next);
    guru_db::product_rsya::save_rsya_group(&state.pool, id, product_id, &g).await?;
    respond(&state, &user, id, product_id).await
}

/// «Зафиксировать группу» (conditions of the audience and a complete ad) / «Вернуть в редактирование».
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/rsya/groups/{group}/fixed", tag = "implementation",
    request_body = RsyaGroupFixedInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("group" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_rsya_group_fixed(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, group)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<RsyaGroupFixedInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    let mut g = find(&l, group)?;
    if input.fixed && !g.fixed {
        if !domain::card_readiness(&rule_group(&l, &g).0).ready {
            return Err(ApiError::validation(
                "group",
                "Группа ещё не готова к фиксации.",
            ));
        }
        g.fixed = true;
        g.fixed_at = Some(Utc::now());
    } else if !input.fixed {
        g.fixed = false;
        g.fixed_at = None;
    }
    guru_db::product_rsya::save_rsya_group(&state.pool, id, product_id, &g).await?;
    respond(&state, &user, id, product_id).await
}

/// «Дублировать»: an editing copy for the first JTBD without a group (name and keywords start empty).
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/implementation/rsya/groups/{group}/duplicate", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("group" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn duplicate_rsya_group(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, group)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    let source = find(&l, group)?;
    let free = l
        .jtbd
        .iter()
        .map(|(k, ..)| k)
        .find(|k| !l.paid.groups.iter().any(|g| &g.jtbd_key == *k))
        .ok_or_else(|| ApiError::validation("group", "Все JTBD товара уже имеют группу"))?;
    let mut copy = source.clone();
    copy.id = guru_db::new_id();
    copy.jtbd_key = free.clone();
    copy.fixed = false;
    copy.fixed_at = None;
    copy.name = String::new();
    copy.keywords = String::new();
    let mut c = content_of(&copy);
    for a in &mut c.ads {
        let preview = a.images.iter().position(|im| im.id == a.preview_image);
        a.id = guru_db::new_id().to_string();
        for im in &mut a.images {
            im.id = guru_db::new_id().to_string();
        }
        a.preview_image = preview.map(|p| a.images[p].id.clone()).unwrap_or_default();
    }
    store(&mut copy, &c);
    guru_db::product_rsya::insert_rsya_group(&state.pool, id, product_id, &copy).await?;
    respond(&state, &user, id, product_id).await
}

/// «×» of a group: an editing group that is not the only one.
#[utoipa::path(delete, path = "/api/projects/{id}/products/{product_id}/implementation/rsya/groups/{group}", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("group" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn delete_rsya_group(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, group)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    let g = find(&l, group)?;
    if g.fixed {
        return Err(ApiError::validation(
            "group",
            "Сначала верните группу в редактирование",
        ));
    }
    if l.paid.groups.len() <= 1 {
        return Err(ApiError::validation(
            "group",
            "Нельзя удалить единственную группу",
        ));
    }
    guru_db::product_rsya::delete_rsya_group(&state.pool, id, product_id, group).await?;
    respond(&state, &user, id, product_id).await
}

/// A value of the Мастер кампаний card (selects, texts, the JTBD, the targeting fields).
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/master/field", tag = "implementation",
    request_body = MasterCampaignFieldInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_master_field(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<MasterCampaignFieldInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    let value = master::normalize(input.field, &input.value)
        .ok_or_else(|| ApiError::validation("value", "Недопустимое значение."))?;
    if input.field == master::Field::Jtbd
        && !value.is_empty()
        && !l.jtbd.iter().any(|(k, ..)| *k == value)
    {
        return Err(ApiError::validation("value", "JTBD не найден."));
    }
    guru_db::product_rsya::save_master_text(
        &state.pool,
        id,
        product_id,
        input.field.column(),
        &value,
    )
    .await?;
    respond(&state, &user, id, product_id).await
}

/// «Сегмент аудитории»: a Gate 1 portrait or none; the JTBD choice is cleared.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/master/segment", tag = "implementation",
    request_body = MasterCampaignSegmentInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_master_segment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<MasterCampaignSegmentInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    if input
        .segment_id
        .is_some_and(|s| !l.segments.iter().any(|x| x.id == s))
    {
        return Err(ApiError::validation(
            "segment_id",
            "Выберите сегмент из списка.",
        ));
    }
    guru_db::product_rsya::save_master_segment(&state.pool, id, product_id, input.segment_id)
        .await?;
    respond(&state, &user, id, product_id).await
}

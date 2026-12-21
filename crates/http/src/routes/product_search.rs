//! Gate 3 «Реализация» → «Контент-план · Продукт/Услуга» → «Платные инструменты продукта · Поиск, РСЯ,
//! ретаргетинг»: the Gate 0 state of the product's paid channels and the full «Яндекс Директ / Поиск ·
//! Продукт/Услуга» editor — audience settings, ad groups per Gate 1 JTBD, the launch checklist and the plan for
//! Gate 4. Rules: docs/domain/02-gates-3-5.md «Яндекс Директ / Поиск · Продукт/Услуга».

use std::collections::{BTreeSet, HashMap, HashSet};

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::Utc;
use guru_db::product_search::{BuildRow, GroupRow};
use guru_domain::demand::Metric;
use guru_domain::implementation_message::Scope;
use guru_domain::marketing::{ToolStatus, channel_rows};
use guru_domain::search_build::{
    self as domain, Ad, Assessment, CampaignStatus, Content, Control, DirectMetrics, Edit,
    EditError, Field, LaunchCount, PhraseCost, PhraseError, PhraseState, Readiness, Scenario,
    Sitelink, Summary, TargetCpa,
};
use serde::{Deserialize, Serialize};
use sqlx::types::Json as DbJson;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::implementation::require_scope;
use crate::routes::product_rsya_plan::{self as rsya_plan, RsyaPlanVersion};
use crate::routes::product_search_plan::{
    self as plan, SearchPlanGoal, SearchPlanVersion, SearchPlanView,
};
use crate::routes::starting_point::BlockStatus;

pub fn router() -> Router<AppState> {
    let base = "/projects/{id}/products/{product_id}/implementation";
    Router::new()
        .route(&format!("{base}/paid-tools"), get(get_product_paid_tools))
        .route(&format!("{base}/search/field"), put(set_search_field))
        .route(&format!("{base}/search/segment"), put(set_search_segment))
        .route(&format!("{base}/search/checks"), put(set_search_check))
        .route(
            &format!("{base}/search/plan-period"),
            put(plan::set_search_plan_period),
        )
        .route(
            &format!("{base}/search/plan-versions"),
            post(plan::approve_search_plan),
        )
        .route(
            &format!("{base}/search/plan-versions/{{version_id}}"),
            get(plan::get_search_plan_version),
        )
        .route(
            &format!("{base}/search/exclusions"),
            put(set_search_exclusion),
        )
        .route(&format!("{base}/search/groups"), post(add_search_group))
        .route(
            &format!("{base}/search/groups/{{group}}"),
            put(edit_search_group).delete(delete_search_group),
        )
        .route(
            &format!("{base}/search/groups/{{group}}/phrase"),
            put(set_search_group_phrase),
        )
        .route(
            &format!("{base}/search/groups/{{group}}/fixed"),
            put(set_search_group_fixed),
        )
        .route(
            &format!("{base}/search/groups/{{group}}/duplicate"),
            post(duplicate_search_group),
        )
}

/// Gate 0 state of one paid channel of the product's tools.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PaidChannel {
    /// `direct-search`, `direct-rsya`, `direct-master`, `vk-target`.
    pub key: String,
    /// «Gate 0: …»; none = «Не указан».
    pub status: Option<ToolStatus>,
    /// The channel's materials («объявления, быстрые ссылки, уточнения»).
    pub materials: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SearchSegmentOption {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SearchFieldValue {
    pub field: Field,
    pub value: String,
}

/// Where a phrase of the JTBD sits for the group being edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SearchPhraseSlot {
    /// «В этой группе».
    Own,
    /// «В группе «X»».
    Other,
    /// «Исключена для всей кампании».
    Excluded,
    /// «Не распределена».
    Free,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SearchPhraseRow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency: Option<guru_domain::wordstat_semantics::FrequencyClassification>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intent: Option<guru_domain::intent::Intent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relevance: Option<guru_domain::comparison::Relevance>,
    pub key: String,
    pub text: String,
    /// «Спрос (показы/мес.)».
    pub impressions: Option<f64>,
    pub clicks: Option<f64>,
    pub budget: Option<f64>,
    /// CPC, index and status against this group.
    pub cost: PhraseCost,
    pub slot: SearchPhraseSlot,
    /// The group holding it («Группа N»), for `other`.
    pub other_group: Option<u32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SearchGroupView {
    pub id: Uuid,
    /// «Группа N» inside the JTBD.
    pub number: u32,
    pub fixed: bool,
    /// «Запуск №N».
    pub launch_rank: Option<u32>,
    /// The card pill (`g4sbGroupReadiness`).
    pub status: BlockStatus,
    /// «N фраз».
    pub phrase_count: u32,
    /// «M объявлений».
    pub ad_count: u32,
    pub readiness: Readiness,
    /// «Зафиксировать группу» is enabled.
    pub can_fix: bool,
    pub assessment: Assessment,
    pub phrase_state: PhraseState,
    /// Every phrase of the JTBD, the group's first, for «3. Ключевые фразы группы».
    pub phrases: Vec<SearchPhraseRow>,
    pub minus: String,
    pub desired_leads: String,
    pub desired_scenario: Scenario,
    pub ads: Vec<Ad>,
    pub callouts: Vec<String>,
    pub sitelinks: Vec<Sitelink>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SearchJtbdView {
    /// `primary` or the additional JTBD id.
    pub key: String,
    pub number: u32,
    pub text: String,
    pub primary: bool,
    /// «В Gate 1 для этого JTBD: N фраз».
    pub gate1_phrases: u32,
    /// The JTBD pill (`g4sbV166JtbdReadiness`).
    pub status: BlockStatus,
    pub groups: Vec<SearchGroupView>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SearchExcludedPhrase {
    pub key: String,
    pub text: String,
}

/// A fixed group's level of «Запуск».
#[derive(Debug, Serialize, ToSchema)]
pub struct SearchLaunchGroup {
    pub id: Uuid,
    /// «Уровень группы N» (launch order).
    pub number: u32,
    pub fixed: bool,
    /// The JTBD text the group is named after.
    pub label: String,
    pub phrase_state: PhraseState,
    pub callout_length: u32,
    pub filled_callouts: u32,
    pub callouts_ready: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SearchLaunch {
    /// «Готово N из M».
    pub count: LaunchCount,
    pub checks: Vec<String>,
    /// «Предложено системой» campaign name.
    pub campaign_name: String,
    /// «Ссылка в объявлении»: the product's landing (Gate 0 platform); empty = «Заполните посадочную товара».
    pub landing_url: String,
    pub utm_template: String,
    /// The template to copy while the campaign has none.
    pub recommended_utm: String,
    /// «Итоговая ссылка с UTM».
    pub final_url: String,
    /// «Бюджет - В неделю».
    pub weekly_budget: Option<f64>,
    pub target_cpa: TargetCpa,
    pub groups_total: u32,
    pub groups_fixed: u32,
    pub groups_editing: u32,
    /// «Дубли фраз между группами» over the fixed groups.
    pub fixed_duplicates: u32,
    /// Fixed groups in launch order, then the editing ones.
    pub groups: Vec<SearchLaunchGroup>,
}

/// «Яндекс Директ / Поиск · Продукт/Услуга».
#[derive(Debug, Serialize, ToSchema)]
pub struct SearchBuild {
    pub status: CampaignStatus,
    /// «Сегмент аудитории».
    pub segment_id: Option<Uuid>,
    pub segments: Vec<SearchSegmentOption>,
    /// «Настройки поиска аудитории в канале», live order.
    pub targeting: Vec<SearchFieldValue>,
    pub jtbd: Vec<SearchJtbdView>,
    /// «Дубли фраз продукта (включая черновики)».
    pub duplicate_count: u32,
    /// Some JTBD has Gate 1 phrases.
    pub has_semantics: bool,
    pub excluded: Vec<SearchExcludedPhrase>,
    pub summary: Summary,
    pub metrics: DirectMetrics,
    pub control: Control,
    pub launch: SearchLaunch,
    pub plan: SearchPlanView,
}

/// «Платные инструменты продукта · Поиск, РСЯ, ретаргетинг».
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductPaidTools {
    pub product_name: String,
    pub channels: Vec<PaidChannel>,
    pub search: SearchBuild,
    /// «Яндекс Директ / РСЯ · Продукт/Услуга».
    pub rsya: crate::routes::product_rsya::RsyaBuild,
    /// «Яндекс Директ / Мастер кампаний · Продукт/Услуга».
    pub master: crate::routes::product_rsya::MasterCampaignCard,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SearchFieldInput {
    pub field: Field,
    pub value: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SearchSegmentInput {
    pub segment_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SearchCheckInput {
    pub key: String,
    pub checked: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SearchExclusionInput {
    pub key: String,
    pub excluded: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SearchGroupAddInput {
    /// `primary` or an additional JTBD id.
    pub jtbd: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SearchGroupPhraseInput {
    pub key: String,
    pub included: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SearchGroupFixedInput {
    pub fixed: bool,
}

const CHANNELS: [&str; 4] = ["direct-search", "direct-rsya", "direct-master", "vk-target"];

/// Everything the block reads.
pub(crate) struct Loaded {
    pub(crate) product_id: Uuid,
    pub(crate) name: String,
    pub(crate) landing: String,
    pub(crate) channels: Vec<PaidChannel>,
    pub(crate) segments: Vec<SearchSegmentOption>,
    /// Gate 1 portraits: `(id, who, need, value)` for the Мастер кампаний summary.
    pub(crate) portraits: Vec<(Uuid, String, String, String)>,
    /// JTBD in Gate 1 order: `(key, text, primary, phrase keys)`.
    pub(crate) jtbd: Vec<(String, String, bool, Vec<String>)>,
    /// Gate 1 flags apply only to automatic suggestions.
    pub(super) not_relevant: HashSet<String>,
    /// Phrase text and metrics by key.
    pub(crate) phrases: HashMap<String, domain::Phrase>,
    pub(crate) frequencies: std::collections::BTreeMap<
        String,
        guru_domain::wordstat_semantics::FrequencyClassification,
    >,
    pub(crate) relevance: HashMap<String, guru_domain::comparison::Relevance>,
    pub(crate) build: BuildRow,
    pub(crate) groups: Vec<GroupRow>,
    pub(crate) search_goal: Option<SearchPlanGoal>,
    pub(crate) order_economics: Option<super::unit_economics::OrderEconomicSource>,
    pub(crate) approved_search_plan: Option<SearchPlanVersion>,
    pub(crate) rsya_plan_counter: Option<String>,
    pub(crate) approved_rsya_plan: Option<RsyaPlanVersion>,
    /// The РСЯ and Мастер кампаний sources.
    pub(crate) paid: crate::routes::product_rsya::Extra,
}

fn content_of(g: &GroupRow) -> Content {
    Content {
        minus: g.minus.clone(),
        desired_leads: g.desired_leads.clone(),
        desired_scenario: Scenario::parse(&g.desired_scenario).unwrap_or_default(),
        ads: serde_json::from_value(g.ads.0.clone()).unwrap_or_default(),
        callouts: serde_json::from_value(g.callouts.0.clone()).unwrap_or_default(),
        sitelinks: serde_json::from_value(g.sitelinks.0.clone()).unwrap_or_default(),
    }
}

fn store_content(g: &mut GroupRow, c: &Content) {
    g.minus.clone_from(&c.minus);
    g.desired_leads.clone_from(&c.desired_leads);
    g.desired_scenario = c.desired_scenario.key().to_owned();
    g.ads = DbJson(serde_json::to_value(&c.ads).unwrap_or_default());
    g.callouts = DbJson(serde_json::to_value(&c.callouts).unwrap_or_default());
    g.sitelinks = DbJson(serde_json::to_value(&c.sitelinks).unwrap_or_default());
}

impl Loaded {
    async fn load(
        state: &AppState,
        user: &CurrentUser,
        pid: Uuid,
        product: Uuid,
    ) -> ApiResult<Self> {
        let pool = &state.pool;
        let demand = crate::routes::product_demand::load(state, user, pid, product).await?;
        let values = demand.values();
        let mut phrases = HashMap::new();
        let jtbd = demand
            .groups()
            .into_iter()
            .map(|g| {
                let keys = g
                    .phrases
                    .iter()
                    .map(|(key, text, _)| {
                        let v = values.get(key);
                        let m = |metric: Metric| v.and_then(|v| domain::metric(&v[metric.index()]));
                        phrases.insert(
                            key.clone(),
                            domain::Phrase {
                                key: key.clone(),
                                text: text.clone(),
                                impressions: m(Metric::Vol),
                                clicks: m(Metric::ForecastClicks),
                                budget: m(Metric::ForecastBudget),
                            },
                        );
                        key.clone()
                    })
                    .collect();
                (g.id, g.text, g.primary, keys)
            })
            .collect();
        let marketing = guru_db::marketing::get(pool, user.id, pid).await?;
        let (infra, stored, platform) = crate::routes::marketing::entries(marketing.as_ref());
        let rows = channel_rows(&stored);
        let disabled = guru_domain::marketing_view::disabled_tools(
            &guru_domain::marketing::infra_rows(&infra),
            &rows,
        );
        let channels = CHANNELS
            .iter()
            .map(|key| {
                let row = rows.iter().find(|r| r.key == Some(*key));
                PaidChannel {
                    key: (*key).to_owned(),
                    status: match row {
                        Some(r) if !guru_domain::marketing_view::channel_visible(r, &disabled) => {
                            Some(ToolStatus::NotNeeded)
                        }
                        _ => row.and_then(|r| r.status),
                    },
                    materials: row.map(|r| r.materials.clone()).unwrap_or_default(),
                }
            })
            .collect();
        let audience = crate::routes::audience::build(state, user, pid).await?;
        let paid =
            crate::routes::product_rsya::Extra::load(state, user, pid, product, &rows).await?;
        let search_goal = plan::goal(state, user, pid, product).await?;
        let rsya_plan_counter = rsya_plan::bound_counter(state, user, pid).await?;
        Ok(Loaded {
            product_id: product,
            portraits: audience
                .segments
                .iter()
                .map(|s| (s.id, s.who.clone(), s.problem.clone(), s.value.clone()))
                .collect(),
            paid,
            name: demand.name().to_owned(),
            landing: domain::landing_url(
                platform.products.get(&product).map_or("", String::as_str),
            ),
            channels,
            segments: audience
                .segments
                .into_iter()
                .map(|s| SearchSegmentOption {
                    id: s.id,
                    name: s.name,
                })
                .collect(),
            jtbd,
            not_relevant: demand.not_relevant.clone(),
            phrases,
            frequencies: demand.frequencies(),
            relevance: demand.relevance_by_key(),
            build: guru_db::product_search::build(pool, user.id, pid, product)
                .await?
                .unwrap_or_default(),
            groups: guru_db::product_search::groups(pool, user.id, pid, product).await?,
            search_goal,
            order_economics: super::unit_economics::economic_source(state, user, pid, product)
                .await?,
            rsya_plan_counter,
            approved_rsya_plan: rsya_plan::version(pool, user.id, pid, product, None).await?,
            approved_search_plan: plan::version(pool, user.id, pid, product, None).await?,
        })
    }

    pub(crate) fn phrase(&self, key: &str) -> domain::Phrase {
        self.phrases
            .get(key)
            .cloned()
            .unwrap_or_else(|| domain::Phrase {
                key: key.to_owned(),
                text: key.to_owned(),
                impressions: None,
                clicks: None,
                budget: None,
            })
    }

    /// A group as the rules read it.
    fn group(&self, g: &GroupRow) -> domain::Group {
        let c = content_of(g);
        domain::Group {
            phrases: g.phrases.iter().map(|k| self.phrase(k)).collect(),
            minus: c.minus,
            ads: c.ads,
            callouts: c.callouts,
        }
    }

    /// Groups of known JTBD, in JTBD order then creation order.
    pub(crate) fn ordered(&self) -> Vec<&GroupRow> {
        self.jtbd
            .iter()
            .flat_map(|(key, ..)| self.groups.iter().filter(move |g| &g.jtbd_key == key))
            .collect()
    }

    pub(crate) fn jtbd_text(&self, key: &str) -> String {
        self.jtbd
            .iter()
            .find(|(k, ..)| k == key)
            .map(|(_, t, ..)| t.clone())
            .unwrap_or_default()
    }

    pub(crate) fn view(&self) -> ProductPaidTools {
        let ordered = self.ordered();
        let rules: Vec<(bool, domain::Group)> =
            ordered.iter().map(|g| (g.fixed, self.group(g))).collect();
        let pairs: Vec<(bool, &domain::Group)> = rules.iter().map(|(f, g)| (*f, g)).collect();
        let fixed: Vec<&domain::Group> =
            pairs.iter().filter(|(f, _)| *f).map(|(_, g)| *g).collect();
        let fixed_rows: Vec<&GroupRow> = ordered.iter().copied().filter(|g| g.fixed).collect();
        let ranks = domain::launch_priorities(&pairs);
        let duplicate_count =
            domain::duplicate_count(rules.iter().map(|(_, g)| g.phrases.as_slice()));
        let fixed_duplicates = domain::duplicate_count(fixed.iter().map(|g| g.phrases.as_slice()));
        let summary = domain::summary(&fixed, fixed_duplicates);
        let totals = domain::totals(&fixed);
        let period = plan::period_of(
            &self.build,
            guru_domain::passport_metrics::control_day(Utc::now()),
        );
        let checks: BTreeSet<String> = self.build.launch_checks.iter().cloned().collect();
        let fixed_ids: Vec<(String, &domain::Group)> = fixed_rows
            .iter()
            .zip(&fixed)
            .map(|(r, g)| (r.id.to_string(), *g))
            .collect();
        let launch_count = domain::launch_count(&fixed_ids, &summary, &checks);
        let weekly_budget = domain::weekly_budget(&fixed, &summary);
        // Which group holds each phrase (first in order wins), for «В группе «X»».
        let mut holder: HashMap<&str, (Uuid, u32)> = HashMap::new();
        let mut numbers: HashMap<Uuid, u32> = HashMap::new();
        for (key, ..) in &self.jtbd {
            for (i, g) in self
                .groups
                .iter()
                .filter(|g| &g.jtbd_key == key)
                .enumerate()
            {
                numbers.insert(g.id, i as u32 + 1);
            }
        }
        for g in &ordered {
            for k in &g.phrases {
                holder.entry(k.as_str()).or_insert((g.id, numbers[&g.id]));
            }
        }
        let excluded: HashSet<&str> = self
            .build
            .excluded_phrases
            .iter()
            .map(String::as_str)
            .collect();
        let mut index = 0;
        let jtbd = self
            .jtbd
            .iter()
            .enumerate()
            .map(|(n, (key, text, primary, keys))| {
                let start = index;
                let mut groups = Vec::new();
                for g in self.groups.iter().filter(|g| &g.jtbd_key == key) {
                    let i = index;
                    index += 1;
                    let rule = &rules[i].1;
                    let content = content_of(g);
                    let assessment = domain::assess(
                        &rule.phrases,
                        domain::AssessInput {
                            strategy_set: false,
                            allowed_cpa: None,
                            desired_leads: domain::desired_leads(&content.desired_leads),
                            desired_scenario: content.desired_scenario,
                        },
                    );
                    let cpc = domain::group_cpc(&assessment.forecast);
                    let own: HashSet<&str> = g.phrases.iter().map(String::as_str).collect();
                    let row = |p: domain::Phrase, slot: SearchPhraseSlot, other: Option<u32>| {
                        SearchPhraseRow {
                            cost: domain::phrase_cost(&p, cpc),
                            frequency: self.frequencies.get(&p.key).cloned(),
                            intent: guru_domain::implementation_message_logic::query_intent(
                                &p.text,
                            ),
                            relevance: self.relevance.get(&p.key).copied(),
                            key: p.key,
                            text: p.text,
                            impressions: p.impressions,
                            clicks: p.clicks,
                            budget: p.budget,
                            slot,
                            other_group: other,
                        }
                    };
                    let mut phrases: Vec<SearchPhraseRow> = g
                        .phrases
                        .iter()
                        .map(|k| row(self.phrase(k), SearchPhraseSlot::Own, None))
                        .collect();
                    phrases.extend(keys.iter().filter(|k| !own.contains(k.as_str())).map(|k| {
                        let (slot, other) = if excluded.contains(k.as_str()) {
                            (SearchPhraseSlot::Excluded, None)
                        } else if let Some((_, n)) = holder.get(k.as_str()) {
                            (SearchPhraseSlot::Other, Some(*n))
                        } else {
                            (SearchPhraseSlot::Free, None)
                        };
                        row(self.phrase(k), slot, other)
                    }));
                    groups.push(SearchGroupView {
                        id: g.id,
                        number: numbers[&g.id],
                        fixed: g.fixed,
                        launch_rank: ranks[i],
                        status: domain::group_status(rule).into(),
                        phrase_count: own.len() as u32,
                        ad_count: content.ads.iter().filter(|a| a.counted()).count() as u32,
                        readiness: domain::save_readiness(rule),
                        can_fix: domain::can_fix(rule, &assessment),
                        assessment,
                        phrase_state: domain::phrase_state(&rule.phrases),
                        phrases,
                        minus: content.minus,
                        desired_leads: content.desired_leads,
                        desired_scenario: content.desired_scenario,
                        ads: content.ads,
                        callouts: content.callouts,
                        sitelinks: content.sitelinks,
                    });
                }
                SearchJtbdView {
                    key: key.clone(),
                    number: n as u32 + 1,
                    text: text.clone(),
                    primary: *primary,
                    gate1_phrases: keys.len() as u32,
                    status: domain::jtbd_status(&pairs[start..index]).into(),
                    groups,
                }
            })
            .collect();
        let mut launch_groups: Vec<SearchLaunchGroup> = Vec::new();
        for (n, (r, g)) in fixed_rows.iter().zip(&fixed).enumerate() {
            let readiness = domain::save_readiness(g);
            launch_groups.push(SearchLaunchGroup {
                id: r.id,
                number: n as u32 + 1,
                fixed: true,
                label: self.jtbd_text(&r.jtbd_key),
                phrase_state: domain::phrase_state(&g.phrases),
                callout_length: readiness.callout_length,
                filled_callouts: readiness.filled_callouts,
                callouts_ready: readiness.callouts_ready,
            });
        }
        for (i, r) in ordered.iter().enumerate().filter(|(_, r)| !r.fixed) {
            let readiness = domain::save_readiness(&rules[i].1);
            launch_groups.push(SearchLaunchGroup {
                id: r.id,
                number: launch_groups.len() as u32 + 1,
                fixed: false,
                label: self.jtbd_text(&r.jtbd_key),
                phrase_state: domain::phrase_state(&rules[i].1.phrases),
                callout_length: readiness.callout_length,
                filled_callouts: readiness.filled_callouts,
                callouts_ready: readiness.callouts_ready,
            });
        }
        let stored: HashMap<Field, String> = [
            (Field::Currency, &self.build.currency),
            (Field::TimeZone, &self.build.time_zone),
            (
                Field::ConversionDefinition,
                &self.build.conversion_definition,
            ),
            (Field::AttributionModel, &self.build.attribution_model),
            (Field::VatMode, &self.build.vat_mode),
            (Field::Coverage, &self.build.coverage),
        ]
        .into_iter()
        .map(|(f, v)| (f, v.clone()))
        .collect();
        let context = domain::plan_context(&stored);
        let b = &self.build;
        let targeting = [
            &b.geography,
            &b.age,
            &b.gender,
            &b.search_queries,
            &b.interests,
            &b.communities,
            &b.customer_bases,
            &b.site_visitors,
            &b.lookalikes,
        ];
        let search = SearchBuild {
            status: domain::campaign_status(&fixed),
            segment_id: b
                .segment_id
                .filter(|id| self.segments.iter().any(|s| s.id == *id)),
            segments: self
                .segments
                .iter()
                .map(|s| SearchSegmentOption {
                    id: s.id,
                    name: s.name.clone(),
                })
                .collect(),
            targeting: Field::TARGETING
                .iter()
                .zip(targeting)
                .map(|(f, v)| SearchFieldValue {
                    field: *f,
                    value: v.clone(),
                })
                .collect(),
            jtbd,
            duplicate_count,
            has_semantics: self.jtbd.iter().any(|(.., keys)| !keys.is_empty()),
            excluded: b
                .excluded_phrases
                .iter()
                .map(|k| SearchExcludedPhrase {
                    key: k.clone(),
                    text: self.phrase(k).text,
                })
                .collect(),
            metrics: domain::direct_metrics(&summary, period),
            control: domain::control(&summary, totals, period),
            launch: SearchLaunch {
                count: launch_count,
                checks: b.launch_checks.clone(),
                campaign_name: domain::campaign_name(&self.name),
                final_url: domain::final_url(&self.landing, &b.utm_template),
                landing_url: self.landing.clone(),
                utm_template: b.utm_template.clone(),
                recommended_utm: domain::UTM_TEMPLATE.to_owned(),
                weekly_budget,
                target_cpa: domain::target_cpa(weekly_budget),
                groups_total: ordered.len() as u32,
                groups_fixed: fixed.len() as u32,
                groups_editing: (ordered.len() - fixed.len()) as u32,
                fixed_duplicates,
                groups: launch_groups,
            },
            plan: plan::view(
                self,
                &fixed_rows,
                &fixed,
                launch_count,
                domain::plan_proposal(&summary, domain::plan_totals(&fixed), period, &context),
                context,
            ),
            summary,
        };
        ProductPaidTools {
            product_name: self.name.clone(),
            channels: self.channels.clone(),
            search,
            rsya: crate::routes::product_rsya::rsya_view(self),
            master: crate::routes::product_rsya::master_view(self),
        }
    }
}

pub(crate) async fn load(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Uuid,
) -> ApiResult<Loaded> {
    require_scope(state, user, pid, Scope::Product(product)).await?;
    Loaded::load(state, user, pid, product).await
}

pub(crate) async fn respond(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Uuid,
) -> ApiResult<Json<ProductPaidTools>> {
    Ok(Json(Loaded::load(state, user, pid, product).await?.view()))
}

/// An editable group of the product (fixed groups refuse edits until «Вернуть в редактирование»).
/// Edits made while another request changed the group are applied again on the new state, at most this many times.
const SAVE_ATTEMPTS: u32 = 3;

/// [`guru_db::product_search::save_group`] for a read-modify-write: `Ok(false)` asks the caller to reload and apply
/// its edit again; after [`SAVE_ATTEMPTS`] the request gives up with 429.
async fn save_group(
    state: &AppState,
    id: Uuid,
    product_id: Uuid,
    previous: &GroupRow,
    g: &GroupRow,
    attempt: u32,
) -> ApiResult<bool> {
    if guru_db::product_search::save_group(&state.pool, id, product_id, previous, g).await? {
        return Ok(true);
    }
    if attempt >= SAVE_ATTEMPTS {
        return Err(ApiError::Busy(
            "Группу одновременно изменили в другом окне. Повторите действие.",
        ));
    }
    Ok(false)
}

fn editable(l: &Loaded, group: Uuid) -> ApiResult<GroupRow> {
    let g = l
        .groups
        .iter()
        .find(|g| g.id == group)
        .cloned()
        .ok_or(ApiError::NotFound)?;
    if g.fixed {
        return Err(ApiError::validation(
            "group",
            "Группа зафиксирована. Верните её в редактирование.",
        ));
    }
    Ok(g)
}

/// Phrases held by the product's other groups.
fn taken(l: &Loaded, except: Uuid) -> HashSet<String> {
    l.groups
        .iter()
        .filter(|g| g.id != except)
        .flat_map(|g| g.phrases.iter().cloned())
        .collect()
}

fn edit_error(e: EditError) -> ApiError {
    let message = match e {
        EditError::TooLong => "Слишком длинный текст.",
        EditError::NoItem => "Элемент не найден.",
        EditError::Limit => "Достигнут лимит.",
    };
    ApiError::validation("value", message)
}

/// «Платные инструменты продукта»: Gate 0 channel states and the product's «Яндекс Директ / Поиск».
#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/implementation/paid-tools", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_paid_tools(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductPaidTools>> {
    Ok(Json(load(&state, &user, id, product_id).await?.view()))
}

/// Saves an audience-setting, the UTM template or a plan-context field.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/search/field", tag = "implementation",
    request_body = SearchFieldInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_search_field(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<SearchFieldInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    require_scope(&state, &user, id, Scope::Product(product_id)).await?;
    let value = domain::normalize_field(input.field, &input.value).map_err(|e| match e {
        domain::SearchError::TooLong => ApiError::validation("value", "Слишком длинный текст."),
        domain::SearchError::TimeZone => {
            ApiError::validation("value", "Выберите часовой пояс из списка.")
        }
    })?;
    guru_db::product_search::save_text(&state.pool, id, product_id, input.field.column(), &value)
        .await?;
    respond(&state, &user, id, product_id).await
}

/// «Сегмент аудитории»: a Gate 1 target-audience portrait, or none.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/search/segment", tag = "implementation",
    request_body = SearchSegmentInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_search_segment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<SearchSegmentInput>,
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
    guru_db::product_search::save_segment(&state.pool, id, product_id, input.segment_id).await?;
    respond(&state, &user, id, product_id).await
}

/// A checkbox of «Запуск»: `campaign:<1–16>`, `group:<id>:<1–9>`, `group:<id>:ad:<n>`.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/search/checks", tag = "implementation",
    request_body = SearchCheckInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_search_check(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<SearchCheckInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    let ids: Vec<String> = l
        .groups
        .iter()
        .filter(|g| g.fixed)
        .map(|g| g.id.to_string())
        .collect();
    if !domain::valid_check_key(&input.key, &ids) {
        return Err(ApiError::validation("key", "Неизвестный пункт."));
    }
    let mut checks: BTreeSet<String> = l.build.launch_checks.iter().cloned().collect();
    if input.checked {
        checks.insert(input.key);
    } else {
        checks.remove(&input.key);
    }
    let checks: Vec<String> = checks.into_iter().collect();
    guru_db::product_search::save_checks(&state.pool, id, product_id, &checks).await?;
    respond(&state, &user, id, product_id).await
}

/// «Исключить» (the phrase leaves every group and stays in the Gate 1 bank) / «Вернуть».
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/search/exclusions", tag = "implementation",
    request_body = SearchExclusionInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn set_search_exclusion(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<SearchExclusionInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    let mut attempt = 0;
    let excluded = 'retry: loop {
        attempt += 1;
        let l = load(&state, &user, id, product_id).await?;
        let mut excluded = l.build.excluded_phrases.clone();
        if input.excluded {
            if !l.phrases.contains_key(&input.key) {
                return Err(ApiError::validation("key", "Фраза не найдена."));
            }
            if !excluded.contains(&input.key) {
                excluded.push(input.key.clone());
            }
            for prev in l.groups.iter().filter(|g| g.phrases.contains(&input.key)) {
                let mut g = prev.clone();
                g.phrases.retain(|k| k != &input.key);
                if !save_group(&state, id, product_id, prev, &g, attempt).await? {
                    continue 'retry;
                }
            }
        } else {
            excluded.retain(|k| k != &input.key);
        }
        break excluded;
    };
    guru_db::product_search::save_excluded(&state.pool, id, product_id, &excluded).await?;
    respond(&state, &user, id, product_id).await
}

/// «+ Создать группу объявлений»: an editing group of the JTBD with its free phrases.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/implementation/search/groups", tag = "implementation",
    request_body = SearchGroupAddInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_search_group(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<SearchGroupAddInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    let Some((key, .., keys)) = l.jtbd.iter().find(|(k, ..)| *k == input.jtbd) else {
        return Err(ApiError::validation("jtbd", "JTBD не найден."));
    };
    let taken = taken(&l, Uuid::nil());
    let mut g = GroupRow {
        id: guru_db::new_id(),
        jtbd_key: key.clone(),
        fixed: false,
        fixed_at: None,
        phrases: domain::initial_phrases(keys, &l.build.excluded_phrases, &taken, &l.not_relevant),
        minus: String::new(),
        desired_leads: String::new(),
        desired_scenario: Scenario::Base.key().to_owned(),
        ads: DbJson(serde_json::Value::Null),
        callouts: DbJson(serde_json::Value::Null),
        sitelinks: DbJson(serde_json::Value::Null),
    };
    store_content(&mut g, &Content::default());
    guru_db::product_search::insert_group(&state.pool, id, product_id, &g).await?;
    respond(&state, &user, id, product_id).await
}

/// One edit of an editing group (minus phrases, desired result, ads, callouts, sitelinks).
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}", tag = "implementation",
    request_body = Edit,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("group" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn edit_search_group(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, group)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<Edit>,
) -> ApiResult<Json<ProductPaidTools>> {
    for attempt in 1.. {
        let l = load(&state, &user, id, product_id).await?;
        let prev = editable(&l, group)?;
        let mut g = prev.clone();
        let next = domain::apply(&content_of(&g), &input).map_err(edit_error)?;
        store_content(&mut g, &next);
        if save_group(&state, id, product_id, &prev, &g, attempt).await? {
            break;
        }
    }
    respond(&state, &user, id, product_id).await
}

/// «Добавить» / «Убрать» a phrase of the JTBD in an editing group.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}/phrase", tag = "implementation",
    request_body = SearchGroupPhraseInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("group" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn set_search_group_phrase(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, group)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<SearchGroupPhraseInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    for attempt in 1.. {
        let l = load(&state, &user, id, product_id).await?;
        let prev = editable(&l, group)?;
        let mut g = prev.clone();
        if input.included {
            let in_jtbd = l
                .jtbd
                .iter()
                .any(|(k, .., keys)| *k == g.jtbd_key && keys.contains(&input.key));
            if !in_jtbd {
                return Err(ApiError::validation(
                    "key",
                    "Фраза не относится к этому JTBD.",
                ));
            }
            g.phrases = domain::add_phrase(
                &g.phrases,
                &input.key,
                &l.build.excluded_phrases,
                &taken(&l, group),
            )
            .map_err(|e| {
                let message = match e {
                    PhraseError::Excluded => "Фраза исключена для всей кампании.",
                    PhraseError::Taken => "Фраза уже в другой группе.",
                    PhraseError::Limit => "Не более 200 фраз в группе.",
                };
                ApiError::validation("key", message)
            })?;
        } else {
            g.phrases.retain(|k| k != &input.key);
        }
        if save_group(&state, id, product_id, &prev, &g, attempt).await? {
            break;
        }
    }
    respond(&state, &user, id, product_id).await
}

/// «Зафиксировать группу» (only when ready) / «Вернуть в редактирование».
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}/fixed", tag = "implementation",
    request_body = SearchGroupFixedInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("group" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn set_search_group_fixed(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, group)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<SearchGroupFixedInput>,
) -> ApiResult<Json<ProductPaidTools>> {
    for attempt in 1.. {
        let l = load(&state, &user, id, product_id).await?;
        let prev = l
            .groups
            .iter()
            .find(|g| g.id == group)
            .cloned()
            .ok_or(ApiError::NotFound)?;
        let mut g = prev.clone();
        if input.fixed && !g.fixed {
            let rule = l.group(&g);
            let c = content_of(&g);
            let a = domain::assess(
                &rule.phrases,
                domain::AssessInput {
                    strategy_set: false,
                    allowed_cpa: None,
                    desired_leads: domain::desired_leads(&c.desired_leads),
                    desired_scenario: c.desired_scenario,
                },
            );
            if !domain::can_fix(&rule, &a) {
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
        if save_group(&state, id, product_id, &prev, &g, attempt).await? {
            break;
        }
    }
    respond(&state, &user, id, product_id).await
}

/// «Дублировать»: an editing copy of the group without its phrases (a phrase belongs to one group).
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}/duplicate", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("group" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn duplicate_search_group(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, group)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    let mut g = l
        .groups
        .iter()
        .find(|g| g.id == group)
        .cloned()
        .ok_or(ApiError::NotFound)?;
    g.id = guru_db::new_id();
    g.fixed = false;
    g.fixed_at = None;
    g.phrases = Vec::new();
    guru_db::product_search::insert_group(&state.pool, id, product_id, &g).await?;
    respond(&state, &user, id, product_id).await
}

/// «Удалить группу»: editing groups only.
#[utoipa::path(delete, path = "/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("group" = Uuid, Path)),
    responses((status = 200, body = ProductPaidTools), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn delete_search_group(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, group)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiResult<Json<ProductPaidTools>> {
    let l = load(&state, &user, id, product_id).await?;
    editable(&l, group)?;
    guru_db::product_search::delete_group(&state.pool, id, product_id, group).await?;
    // The group's launch checks go with it.
    let prefix = format!("group:{group}:");
    let checks: Vec<String> = l
        .build
        .launch_checks
        .iter()
        .filter(|k| !k.starts_with(&prefix))
        .cloned()
        .collect();
    if checks.len() != l.build.launch_checks.len() {
        guru_db::product_search::save_checks(&state.pool, id, product_id, &checks).await?;
    }
    respond(&state, &user, id, product_id).await
}

//! Gate 2 «Готовность к трафику» · Продукт/Услуга: «Посадочная товара» and «Сквозная проверка заявки» of the chosen
//! product. Rules: docs/domain/01-gates-0-2.md «Gate 2 · Product services»; logic: `guru_domain::product_traffic`.

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_domain::marketing::ToolStatus;
use guru_domain::marketing::{channel_rows, infra_rows};
use guru_domain::platform::Platform;
use guru_domain::product_traffic::{
    self as domain, Evaluation, Extra, Inputs, Outcome, OutcomeError, Route, Saved,
};
use guru_domain::product_utm::ProductUtmCheck;
use guru_domain::product_yandex::{
    self as yandex, Indexed, RecrawlStatus, Review as YandexReview, Status as YandexStatus,
};
use guru_domain::site_check::{self, Verdict};
use guru_domain::traffic_services::{self as company, ServiceStatus, StepState};
use guru_domain::webmaster_audit as audit;
use guru_integrations::yandex::YandexError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::marketing::entries;
use crate::routes::metrika_goal;
use crate::routes::product_strategy::require_product;
use crate::routes::traffic_readiness::{Slot, build, company_site, metrika_fields};
use crate::routes::yandex::{account, with_token, yerr};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness",
            get(get_product_traffic),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/steps/{step_id}",
            put(set_product_step),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/route",
            put(set_product_route),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/outcome",
            put(set_product_outcome),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/event",
            put(set_product_event),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/yandex/{service_id}/steps/{step_id}",
            put(set_product_yandex_review),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/yandex/webmaster-check",
            post(run_product_webmaster_check),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/yandex/webmaster-recrawl",
            post(act_on_product_webmaster_recrawl),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/yandex/direct-tracking",
            get(get_product_direct_tracking),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/yandex/direct-utm-check",
            post(run_product_direct_utm_check),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/yandex/values",
            put(set_product_yandex_values),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/yandex/goal",
            put(set_product_yandex_goal),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductLink {
    pub label: String,
    pub href: String,
}

/// «Техническая проверка» guide (legacy `G2_SEO_LANDING_GUIDES`).
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductTechnical {
    pub purpose: String,
    /// «Где нажать / Как проверить» for the product URL, or «Адрес не указан…».
    pub where_text: String,
    pub reconciliation: String,
    pub action: Option<ProductLink>,
    pub reference: ProductLink,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductStep {
    pub id: String,
    pub what: String,
    pub where_: String,
    pub how: String,
    /// «Справка ↗»; empty = none.
    pub source_url: String,
    pub extra: Extra,
    /// Marked for the current context and its inputs are valid: counts.
    pub ready: bool,
    /// The checkbox is ticked (the mark is for the current context).
    pub marked: bool,
    /// A mark was made for another route, address or receiving system.
    pub stale: bool,
    /// The checkbox can be used (technical checks need the product URL).
    pub can_mark: bool,
    /// The step heading («Сверьте пиксель компании»); empty = none.
    pub title: String,
    pub technical: Option<ProductTechnical>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductSection {
    pub title: String,
    pub steps: Vec<ProductStep>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductOutcome {
    pub outcome: Outcome,
    /// Saved for the current route, address and receiving system.
    pub current: bool,
    pub at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductService {
    pub id: String,
    pub title: String,
    pub status: ServiceStatus,
    pub done: usize,
    pub total: usize,
    pub route: Route,
    pub sections: Vec<ProductSection>,
    /// «Проверка результата» is shown.
    pub has_outcome: bool,
    /// «Работает» can be chosen.
    pub complete: bool,
    pub outcome: Option<ProductOutcome>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductTrafficReadiness {
    /// The product URL from Gate 0 «Платформа»; empty = «URL не указан».
    pub url: String,
    /// «ID пикселя компании» from the «VK» group; empty = «ID не указан».
    pub pixel_id: String,
    /// The saved «Событие VK».
    pub vk_event: String,
    /// «Название или ID кабинета» of the «VK» group (for the instructions of «Проверка результата»).
    pub vk_account: String,
    /// The company site (Gate 0 «Платформа» home page, else the passport website).
    pub site: String,
    pub project_name: String,
    /// The receiving system from Gate 0 (the «CRM» row comment); empty = «Не указан в Gate 0».
    pub crm: String,
    /// «N из 6 готово».
    pub ready: usize,
    pub total: usize,
    pub services: Vec<ProductService>,
    /// «Яндекс · Продукт/Услуга».
    pub yandex: ProductYandexGroup,
}

impl ProductTrafficReadiness {
    /// The exact effective conversion review used by Gate 2 and its downstream consumers.
    fn effective_conversion(&self) -> Option<(&ProductYandexGoal, &ProductYandexReview)> {
        let step = self
            .yandex
            .services
            .iter()
            .find(|service| service.id == yandex::METRIKA_ID)?
            .steps
            .iter()
            .find(|step| step.id == "conversion")?;
        let review = step.review.as_ref().filter(|review| {
            step.status == YandexStatus::Ready
                && review.current
                && review.result == YandexReview::Passed
        })?;
        Some((self.yandex.goal.as_ref()?, review))
    }

    pub(crate) fn confirmed_conversion_goal(&self, counter: &str, url: &str) -> Option<String> {
        let (goal, _) = self.effective_conversion()?;
        let current = guru_domain::metrika_landing::page_identity(&self.url)?;
        (goal.counter == counter && current == url).then(|| goal.id.clone())
    }

    /// Evidence of the effective conversion review, using exactly the status shown in Gate 2.
    pub(super) fn conversion_evidence(&self, product_id: Uuid) -> Option<String> {
        let (goal, review) = self.effective_conversion()?;
        let source = if review.from_lead_test == Some(true) {
            "Цель подтверждена сквозным тестом заявки"
        } else {
            "Цель подтверждена отдельной ручной сверкой Метрики"
        };
        Some(format!(
            "{source} · {} UTC · продукт {product_id} · {} · счётчик № {} · цель {} (№ {})",
            review.checked_at.format("%Y-%m-%d %H:%M"),
            self.url,
            goal.counter,
            goal.name,
            goal.id
        ))
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductYandexReview {
    pub result: YandexReview,
    /// Made for the current sources; otherwise «Данные источника изменились…».
    pub current: bool,
    pub checked_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_lead_test: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductYandexStep {
    pub id: String,
    pub title: String,
    pub what: String,
    /// «Где нажать / Как проверить».
    pub place: Vec<String>,
    /// «Сверка».
    pub compare: Vec<String>,
    /// «Официальная справка Яндекса ↗».
    pub doc: String,
    pub status: YandexStatus,
    /// «Подтвердить сверку» is enabled; otherwise «Для подтверждения не хватает исходных данных…».
    pub can_confirm: bool,
    /// Why it cannot be confirmed yet, in hint order (Метрика counter and goal steps; empty elsewhere).
    pub missing: Vec<yandex::Missing>,
    pub review: Option<ProductYandexReview>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductYandexService {
    pub id: String,
    pub title: String,
    pub purpose: String,
    pub service_url: String,
    pub extra_doc: Option<ProductLink>,
    pub status: YandexStatus,
    pub done: usize,
    pub total: usize,
    pub steps: Vec<ProductYandexStep>,
}

/// «Яндекс · Продукт/Услуга · Аналитика, поиск и реклама выбранного продукта».
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductYandexGroup {
    /// «N из M разделов готово · K не требуется».
    pub ready: usize,
    pub counted: usize,
    pub not_needed: usize,
    /// «ID счётчика · компания».
    pub counter_id: String,
    /// «Основное действие продукта · сохранённое поле».
    pub main_action: String,
    /// «Страница в индексе».
    pub indexed: Option<Indexed>,
    /// Search presence for the selected Gate 0 URL after a project Webmaster refresh.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webmaster_index: Option<ProductWebmasterIndex>,
    pub webmaster_technical: Option<audit::PageResult>,
    pub webmaster_recrawl: Option<ProductWebmasterRecrawl>,
    /// «Когда и что проверялось».
    pub checked_note: String,
    /// «Тест заявки · сквозная проверка»: «Успешно подтверждён».
    pub lead_passed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lead_metrika: Option<yandex::LeadMetrikaProof>,
    /// «Кабинет Директа · компания»: the company 1.1 status key.
    pub direct_account: String,
    /// The last technical URL check for this product's current landing URL.
    pub direct_utm_check: Option<ProductUtmCheck>,
    /// The product goal picked in Метрика step 2 (issue #4); none = «Не выбрана».
    pub goal: Option<ProductYandexGoal>,
    pub services: Vec<ProductYandexService>,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProductWebmasterIndexState {
    NotChecked,
    Checking,
    Confirmed,
    Unconfirmed,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ProductWebmasterIndex {
    pub state: ProductWebmasterIndexState,
    pub evidence: Option<guru_domain::webmaster_product_index::ProductIndexEvidence>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProductWebmasterRecrawl {
    pub url: String,
    pub task_id: Uuid,
    pub status: RecrawlStatus,
}

#[derive(Serialize, Deserialize)]
struct StoredWebmasterRecrawl {
    user_id: String,
    host_id: String,
    task: ProductWebmasterRecrawl,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProductWebmasterRecrawlAction {
    Send,
    Refresh,
}

#[derive(Deserialize, ToSchema)]
pub struct ProductWebmasterRecrawlInput {
    pub action: ProductWebmasterRecrawlAction,
    /// The displayed Gate 0 URL, used to detect changes before taking action.
    pub url: String,
}

/// A product goal: the Metrika goal ID, its name and the counter it belongs to.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductYandexGoal {
    pub id: String,
    pub name: String,
    pub counter: String,
}

/// Picks the product goal by its Metrika ID (`""` clears it).
#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductYandexGoalInput {
    pub goal_id: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductYandexReviewInput {
    pub result: YandexReview,
}

/// The product's own values. Omit the index field to preserve the saved confirmation.
#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductYandexValuesInput {
    pub main_action: Option<String>,
    #[serde(default, deserialize_with = "present_indexed")]
    #[schema(value_type = Option<Indexed>)]
    pub indexed: Option<Option<Indexed>>,
    pub checked_note: Option<String>,
}

fn present_indexed<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Option<Indexed>>, D::Error> {
    Option::<Indexed>::deserialize(deserializer).map(Some)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductStepInput {
    pub done: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductRouteInput {
    pub route: Route,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductOutcomeInput {
    pub outcome: Outcome,
    /// Optional evidence seen in the same successful product lead test.
    pub metrika: Option<yandex::LeadMetrikaProof>,
}

#[derive(Serialize, Deserialize)]
struct StoredLeadOutcome {
    fingerprint: String,
    metrika: yandex::LeadMetrikaProof,
}

/// Everything the product's services depend on.
struct Context {
    product_id: Uuid,
    url: String,
    crm: String,
    lead_needed: bool,
    lead_upstream_problem: bool,
    marks: Vec<guru_db::product_services::Mark>,
    states: Vec<guru_db::product_services::ServiceState>,
    lead_outcome: Option<StoredLeadOutcome>,
    metrika: guru_domain::metrika_company::Fields,
    yandex: guru_db::product_yandex::Values,
    manual_indexed: Option<Indexed>,
    reviews: Vec<guru_db::product_yandex::Review>,
    direct_applicable: bool,
    webmaster_applicable: bool,
    webmaster_technical: Option<audit::PageResult>,
    webmaster_index: Option<ProductWebmasterIndex>,
    webmaster_site: String,
    webmaster_connection: crate::routes::yandex::SourceView,
    direct_account: &'static str,
    direct_cabinet_id: Option<String>,
    pixel_id: String,
    vk_account: String,
    site: String,
    project_name: String,
    /// Gate 0 asks for VK Ads (legacy `g2s3Applicability("VK Ads", "VK Ads")`).
    vk_needed: bool,
    /// «VK Реклама и пиксель · Компания» is ready (legacy `g2wUpstreamIds` of `productVk`).
    vk_ready: bool,
}

impl Context {
    fn webmaster_recrawl(&self) -> Option<StoredWebmasterRecrawl> {
        let url = yandex::normalized_webmaster_url(&self.url)?;
        let row = self.yandex.webmaster_recrawl.as_ref()?;
        let account = self.webmaster_connection.account.as_ref()?;
        let resource = self.webmaster_connection.resource.as_ref()?;
        StoredWebmasterRecrawl::deserialize(&row.0)
            .ok()
            .filter(|stored| {
                stored.task.url == url
                    && stored.user_id == account.id
                    && stored.host_id == resource.id
            })
    }

    fn vk_event(&self) -> &str {
        self.states
            .iter()
            .find(|s| s.service_id == domain::VK_ID)
            .and_then(|s| s.event.as_deref())
            .unwrap_or_default()
    }

    /// The route lives on the landing; the lead test follows it (legacy `g2wRoute`).
    fn route(&self) -> (Route, bool) {
        let saved = self
            .states
            .iter()
            .find(|s| s.service_id == domain::LANDING_ID)
            .and_then(|s| s.route.as_deref())
            .and_then(Route::from_key);
        (saved.unwrap_or_default(), saved.is_some())
    }

    fn inputs(&self) -> Inputs<'_> {
        Inputs {
            route: self.route().0,
            url: &self.url,
            crm: &self.crm,
            vk_event: self.vk_event(),
            pixel_id: &self.pixel_id,
        }
    }

    /// Reuse product-specific observations where the existing source is applicable.
    fn landing_evidence(&self, step_id: &str) -> Option<bool> {
        if self.route().0 != Route::Website {
            return None;
        }
        match step_id {
            "action" if self.lead_needed => {
                let lead_passed = self.evaluate(&domain::LEAD).status == ServiceStatus::Ready;
                let product_id = self.product_id.to_string();
                let source = self.source(&product_id, lead_passed);
                Some(
                    self.lead_metrika(&source)
                        .is_some_and(|proof| proof.goal_reached),
                )
            }
            "meta" if self.webmaster_applicable => Some(
                self.webmaster_technical
                    .as_ref()
                    .is_some_and(|page| page.result == Verdict::Passed),
            ),
            _ => None,
        }
    }

    fn evaluate(&self, s: &domain::Service) -> Evaluation {
        let inputs = self.inputs();
        let evidence: Vec<_> = if s.id == domain::LANDING_ID {
            s.steps
                .iter()
                .filter_map(|step| {
                    let passed = self.landing_evidence(step.id)?;
                    Some((step.id, passed.then(|| domain::context(s, step, &inputs))))
                })
                .collect()
        } else {
            Vec::new()
        };
        let marks: Vec<(&str, &str)> = self
            .marks
            .iter()
            .filter(|m| m.service_id == s.id && !evidence.iter().any(|(id, _)| *id == m.step_id))
            .map(|m| (m.step_id.as_str(), m.context.as_str()))
            .chain(
                evidence
                    .iter()
                    .filter_map(|(id, context)| Some((*id, context.as_deref()?))),
            )
            .collect();
        let state = self.states.iter().find(|x| x.service_id == s.id);
        let outcome = state.and_then(|x| {
            let context = self
                .lead_outcome
                .as_ref()
                .filter(|_| s.id == domain::LEAD_ID)
                .map_or(x.outcome_context.as_str(), |lead| &lead.fingerprint);
            x.outcome
                .as_deref()
                .and_then(Outcome::from_key)
                .map(|o| (o, context))
        });
        let saved = Saved {
            route_saved: s.id == domain::LANDING_ID && self.route().1,
            marks: &marks,
            outcome,
        };
        if s.verified {
            return domain::evaluate_verified(
                s,
                &self.inputs(),
                &saved,
                self.vk_needed,
                self.vk_ready,
            );
        }
        let lead = s.id == domain::LEAD_ID;
        domain::evaluate(
            s,
            &self.inputs(),
            &saved,
            !lead || self.lead_needed,
            lead && self.lead_upstream_problem,
        )
    }
}

async fn load(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product_id: Uuid,
) -> ApiResult<Context> {
    let pool = &state.pool;
    let marketing = guru_db::marketing::get(pool, user.id, pid).await?;
    let (infra, channels, _) = entries(marketing.as_ref());
    let (infra, channels) = (infra_rows(&infra), channel_rows(&channels));
    let platform: Platform = marketing
        .as_ref()
        .and_then(|m| serde_json::from_value(m.platform.clone()).ok())
        .unwrap_or_default();
    let company_state = build(state, user, pid).await?;
    let leads_problem = company_state
        .services
        .iter()
        .any(|s| s.id == company::LEADS.id && s.status == ServiceStatus::Problem);
    let crm_bad = infra
        .iter()
        .find(|r| r.name == "CRM")
        .and_then(|r| r.status)
        .is_some_and(|s| s.is_bad());
    let direct = company_state
        .services
        .iter()
        .find(|s| s.id == company::YANDEX_DIRECT.id);
    // Legacy `g2directStepStatus("account")`: the company 1.1 state.
    let direct_account = match direct {
        Some(d) if d.status == ServiceStatus::NotNeeded => "not_needed",
        Some(d) => d
            .sections
            .iter()
            .flat_map(|x| x.steps.iter())
            .find(|x| x.id == "s11")
            .map_or("not_started", |x| match x.state {
                StepState::Ready => "ready",
                StepState::Problem => "problem",
                StepState::Review | StepState::NeedsCheck => "needs_check",
                StepState::Recheck => "recheck",
                _ => "not_started",
            }),
        None => "not_started",
    };
    let off = |name: &str| {
        infra
            .iter()
            .find(|r| r.name == name)
            .is_some_and(|r| r.status == Some(ToolStatus::NotNeeded))
    };
    let vk_ads = company_state
        .services
        .iter()
        .find(|s| s.id == company::VK_ADS.id)
        .map(|s| s.status);
    let vk_needed = company::needed(&company::VK_ADS, &infra, &channels);
    let seo_off = channels
        .iter()
        .find(|c| c.platform == "SEO" && c.kind == "Страницы сайта")
        .is_some_and(|c| c.status == Some(ToolStatus::NotNeeded));
    let site = company_site(pool, user, pid).await?;
    let url = platform
        .products
        .get(&product_id)
        .map(|u| u.trim().to_owned())
        .unwrap_or_default();
    let values = guru_db::product_yandex::values(pool, user.id, pid, product_id)
        .await?
        .unwrap_or_default();
    let company_pages = company_state
        .webmaster
        .pages
        .filter(|_| company_state.webmaster.pages_current);
    let company_page_is_indexable = !guru_domain::webmaster_company::TECHNICAL
        .iter()
        .filter_map(|id| platform.fixed.get(*id))
        .any(|fixed| {
            yandex::normalized_webmaster_url(fixed).is_some_and(|fixed| {
                yandex::normalized_webmaster_url(&url).as_ref() == Some(&fixed)
            })
        });
    let technical = webmaster_evidence(
        &company_state.website,
        &url,
        &values,
        company_pages.as_ref().filter(|_| company_page_is_indexable),
        Utc::now(),
    );
    let reviews = guru_db::product_yandex::reviews(pool, user.id, pid, product_id).await?;
    let manual = manual_index_evidence(&site, &url, &values, &reviews);
    let manual_indexed = manual.as_ref().map(|evidence| evidence.indexed);
    let webmaster_index = product_index_view(
        pool,
        user.id,
        pid,
        &company_state.website,
        &url,
        company_state
            .webmaster
            .connection
            .resource
            .as_ref()
            .map(|r| r.id.as_str()),
        manual,
    )
    .await?;
    let states = guru_db::product_services::states(pool, user.id, pid, product_id).await?;
    let lead_outcome = states
        .iter()
        .find(|row| row.service_id == domain::LEAD_ID)
        .and_then(|row| serde_json::from_str(&row.outcome_context).ok());
    Ok(Context {
        product_id,
        metrika: metrika_fields(pool, user, pid).await?,
        yandex: values,
        manual_indexed,
        webmaster_technical: technical,
        webmaster_index,
        webmaster_site: company_state.website,
        webmaster_connection: company_state.webmaster.connection,
        reviews,
        direct_applicable: company::needed(&company::YANDEX_DIRECT, &infra, &channels),
        webmaster_applicable: !off("Яндекс Вебмастер") && !seo_off,
        direct_account,
        direct_cabinet_id: company_state.direct_passport.cabinet_id,
        pixel_id: company_state.vk.pixel_id.clone().unwrap_or_default(),
        vk_account: company_state.vk.vk_account.clone().unwrap_or_default(),
        site,
        project_name: guru_db::projects::get_for_user(pool, user.id, pid)
            .await?
            .map(|p| p.name)
            .unwrap_or_default(),
        vk_needed,
        vk_ready: vk_ads == Some(ServiceStatus::Ready),
        url,
        crm: company::crm_name(&infra),
        lead_needed: company::needed(&company::LEADS, &infra, &channels),
        lead_upstream_problem: leads_problem || crm_bad,
        marks: guru_db::product_services::marks(pool, user.id, pid, product_id).await?,
        states,
        lead_outcome,
    })
}

fn manual_index_evidence(
    site: &str,
    url: &str,
    values: &guru_db::product_yandex::Values,
    reviews: &[guru_db::product_yandex::Review],
) -> Option<guru_domain::webmaster_product_index::ProductIndexEvidence> {
    use guru_domain::webmaster_product_index::{IndexSource, ProductIndexEvidence, exact_url};
    let indexed = Indexed::from_key(values.indexed.as_deref()?)?;
    let site = guru_domain::yandex::target(site)?;
    let url = exact_url(&site, url)?;
    let checked_at = if let Some(recorded_url) = &values.manual_index_url {
        if *recorded_url != url {
            return None;
        }
        values.manual_index_checked_at?
    } else {
        // Older values have no URL or date of their own. Recover only a saved
        // review whose fingerprint records this exact address.
        reviews
            .iter()
            .find(|review| {
                review.service_id == yandex::WEBMASTER_ID
                    && review.step_id == "indexing"
                    && review.result == "passed"
                    && serde_json::from_str::<serde_json::Value>(&review.fingerprint)
                        .ok()
                        .and_then(|fingerprint| exact_url(&site, fingerprint[2].as_str()?))
                        .is_some_and(|checked_url| checked_url == url)
            })?
            .checked_at
    };
    Some(ProductIndexEvidence {
        indexed,
        source: IndexSource::Manual,
        checked_at,
        exclusion_reason: None,
    })
}

async fn product_index_view(
    pool: &sqlx::PgPool,
    user: Uuid,
    project: Uuid,
    website: &str,
    url: &str,
    current_host: Option<&str>,
    manual: Option<guru_domain::webmaster_product_index::ProductIndexEvidence>,
) -> ApiResult<Option<ProductWebmasterIndex>> {
    use ProductWebmasterIndexState::{Checking, Confirmed, NotChecked, Unconfirmed};
    use guru_domain::webmaster_product_index::{Snapshot, exact_url};
    let (snapshot, job) = tokio::try_join!(
        guru_db::webmaster_checks::product_index(pool, user, project),
        guru_db::jobs::latest(
            pool,
            user,
            project,
            crate::jobs::webmaster_product_index::KIND
        ),
    )?;
    if snapshot.is_none() && job.is_none() {
        return Ok(None);
    }
    let site = guru_domain::yandex::target(website);
    let snapshot = snapshot
        .and_then(|row| serde_json::from_value::<Snapshot>(row.result.0).ok())
        .filter(|row| {
            site.as_ref() == Some(&row.site) && current_host.is_none_or(|host| host == row.host_id)
        });
    let url = site.as_deref().and_then(|site| exact_url(site, url));
    let job = job
        .filter(|job| current_host.is_some() && job.payload.0["host_id"].as_str() == current_host);
    let evidence = snapshot
        .as_ref()
        .zip(url.as_ref())
        .and_then(|(row, url)| row.confirmed.get(url))
        .cloned()
        .or(manual);
    let state = match (url.as_ref(), job.as_ref(), snapshot.as_ref()) {
        (None, _, _) => NotChecked,
        (_, Some(job), _) if matches!(job.status.as_str(), "queued" | "running") => Checking,
        (_, Some(job), _) if job.status == "failed" => Unconfirmed,
        (Some(url), _, Some(row)) if row.verified.contains(url) => Confirmed,
        (Some(url), _, Some(row)) if row.attempted.contains(url) => Unconfirmed,
        _ if evidence.is_some() => Confirmed,
        _ => NotChecked,
    };
    Ok(Some(ProductWebmasterIndex { state, evidence }))
}

fn link(l: domain::StepLink, url: &str) -> Option<ProductLink> {
    let href = if l.href.is_empty() { url } else { l.href };
    (!href.is_empty()).then(|| ProductLink {
        label: l.label.to_owned(),
        href: href.to_owned(),
    })
}

fn service_view(c: &Context, s: &domain::Service) -> ProductService {
    let e = c.evaluate(s);
    let inputs = c.inputs();
    let applicable = e.status != ServiceStatus::NotNeeded;
    let step = |st: &domain::Step| {
        let i = s
            .steps
            .iter()
            .position(|x| x.id == st.id)
            .expect("step of its service");
        let saved = c
            .marks
            .iter()
            .find(|m| m.service_id == s.id && m.step_id == st.id)
            .map(|m| m.context.as_str());
        let uses_evidence = s.id == domain::LANDING_ID && c.landing_evidence(st.id).is_some();
        let marked = !uses_evidence && domain::step_done(s, st, saved, &inputs);
        ProductStep {
            id: st.id.to_owned(),
            what: st.what.to_owned(),
            where_: st.where_.to_owned(),
            how: st.how.to_owned(),
            source_url: st.source_url.to_owned(),
            extra: st.extra,
            ready: e.ready[i],
            marked,
            stale: !uses_evidence && saved.is_some() && !marked,
            can_mark: applicable && !uses_evidence && domain::can_mark(s, st, &inputs),
            title: st.title.to_owned(),
            technical: st.technical.map(|t| ProductTechnical {
                purpose: t.purpose.to_owned(),
                where_text: if c.url.is_empty() {
                    domain::MISSING_URL.to_owned()
                } else {
                    t.where_url.replace("{url}", &c.url)
                },
                reconciliation: t.reconciliation.to_owned(),
                action: t.action.and_then(|a| link(a, &c.url)),
                reference: link(t.reference, "").expect("reference has a link"),
            }),
        }
    };
    let state = c.states.iter().find(|x| x.service_id == s.id);
    ProductService {
        id: s.id.to_owned(),
        title: s.title.to_owned(),
        status: e.status,
        done: e.ready.iter().filter(|r| applicable && **r).count(),
        total: if applicable { s.steps.len() } else { 0 },
        route: c.route().0,
        sections: s
            .groups
            .iter()
            .map(|(title, ids)| ProductSection {
                title: (*title).to_owned(),
                steps: ids
                    .iter()
                    .map(|id| {
                        step(
                            s.steps
                                .iter()
                                .find(|x| x.id == *id)
                                .expect("grouped step exists"),
                        )
                    })
                    .collect(),
            })
            .collect(),
        has_outcome: s.outcome,
        complete: e.complete,
        outcome: state.and_then(|x| {
            x.outcome
                .as_deref()
                .and_then(Outcome::from_key)
                .map(|o| ProductOutcome {
                    outcome: o,
                    current: e.outcome_current,
                    at: x.outcome_at,
                })
        }),
    }
}

fn view(c: &Context) -> ProductTrafficReadiness {
    let services: Vec<ProductService> = domain::SERVICES
        .iter()
        .map(|s| service_view(c, s))
        .collect();
    let lead_passed = services
        .iter()
        .any(|s| s.id == domain::LEAD_ID && s.status == ServiceStatus::Ready);
    let yandex = yandex_view(c, lead_passed);
    ProductTrafficReadiness {
        url: c.url.clone(),
        pixel_id: c.pixel_id.clone(),
        vk_event: c.vk_event().to_owned(),
        vk_account: c.vk_account.clone(),
        site: c.site.clone(),
        project_name: c.project_name.clone(),
        crm: c.crm.clone(),
        ready: services
            .iter()
            .filter(|s| s.status == ServiceStatus::Ready)
            .count()
            + yandex.ready,
        total: services
            .iter()
            .filter(|s| s.status != ServiceStatus::NotNeeded)
            .count()
            + yandex.counted,
        services,
        yandex,
    }
}

impl Context {
    fn source<'a>(&'a self, product_id: &'a str, lead_passed: bool) -> yandex::Source<'a> {
        yandex::Source {
            product_id,
            route: self.route().0,
            url: &self.url,
            counter_id: self.metrika.counter_id.as_deref().unwrap_or_default(),
            counter_check: self
                .metrika
                .counter_check
                .map_or("", guru_domain::metrika_company::CounterCheck::key),
            main_action: self.yandex.main_action.as_deref().unwrap_or_default(),
            goal_id: self.yandex.goal_id.as_deref().unwrap_or_default(),
            goal_name: self.yandex.goal_name.as_deref().unwrap_or_default(),
            goal_counter: self.yandex.goal_counter.as_deref().unwrap_or_default(),
            lead_passed,
            webmaster_technical: self.webmaster_technical.as_ref().map(|p| p.result),
            direct_applicable: self.direct_applicable,
            webmaster_applicable: self.webmaster_applicable,
            direct_account: self.direct_account,
            direct_cabinet_id: self.direct_cabinet_id.as_deref(),
        }
    }

    fn lead_metrika(&self, source: &yandex::Source) -> Option<yandex::LeadMetrikaProof> {
        let binding = yandex::lead_test_binding(*source)?;
        let saved = self
            .lead_outcome
            .as_ref()
            .map(|lead| &lead.metrika)
            .filter(|proof| source.lead_passed && proof.binding == binding);
        Some(saved.cloned().unwrap_or(yandex::LeadMetrikaProof {
            binding,
            goal_reached: false,
            pageview: false,
        }))
    }

    fn lead_review_at(
        &self,
        source: &yandex::Source,
        service: &str,
        step: &str,
    ) -> Option<DateTime<Utc>> {
        if service != yandex::METRIKA_ID || !source.lead_passed {
            return None;
        }
        let proof = self.lead_outcome.as_ref().map(|lead| &lead.metrika)?;
        let observed = match step {
            "counter" => proof.pageview,
            "conversion" => proof.goal_reached,
            _ => false,
        };
        if !observed || yandex::lead_test_binding(*source).as_ref() != Some(&proof.binding) {
            return None;
        }
        self.states
            .iter()
            .find(|row| row.service_id == domain::LEAD_ID)?
            .outcome_at
    }

    fn review(&self, service: &str, step: &str) -> Option<&guru_db::product_yandex::Review> {
        self.reviews
            .iter()
            .find(|r| r.service_id == service && r.step_id == step)
    }
}

fn yandex_view(c: &Context, lead_passed: bool) -> ProductYandexGroup {
    let pid = c.product_id.to_string();
    let source = c.source(&pid, lead_passed);
    let services: Vec<ProductYandexService> = yandex::SERVICES
        .iter()
        .map(|s| {
            let steps: Vec<ProductYandexStep> = s
                .steps
                .iter()
                .map(|st| {
                    let fingerprint = yandex::fingerprint(s.id, st.id, &source);
                    let saved = c.review(s.id, st.id);
                    let current = saved.is_some_and(|r| r.fingerprint == fingerprint);
                    let reused = c.lead_review_at(&source, s.id, st.id).filter(|at| {
                        !current || saved.is_none_or(|review| *at > review.checked_at)
                    });
                    let review = match reused {
                        Some(_) => Some((YandexReview::Passed, fingerprint.as_str())),
                        None => saved.and_then(|r| {
                            YandexReview::from_key(&r.result).map(|x| (x, r.fingerprint.as_str()))
                        }),
                    };
                    ProductYandexStep {
                        id: st.id.to_owned(),
                        title: st.title.to_owned(),
                        what: st.what.to_owned(),
                        place: st.place.iter().map(|x| (*x).to_owned()).collect(),
                        compare: st.compare.iter().map(|x| (*x).to_owned()).collect(),
                        doc: st.doc.to_owned(),
                        status: yandex::step_status(s.id, st.id, &source, review),
                        can_confirm: yandex::prerequisites(s.id, st.id, &source),
                        missing: yandex::missing(s.id, st.id, &source),
                        review: match reused {
                            Some(checked_at) => Some(ProductYandexReview {
                                result: YandexReview::Passed,
                                current: true,
                                checked_at,
                                from_lead_test: Some(true),
                            }),
                            None => saved.and_then(|r| {
                                YandexReview::from_key(&r.result).map(|result| {
                                    ProductYandexReview {
                                        result,
                                        current,
                                        checked_at: r.checked_at,
                                        from_lead_test: None,
                                    }
                                })
                            }),
                        },
                    }
                })
                .collect();
            let statuses: Vec<YandexStatus> = steps.iter().map(|x| x.status).collect();
            ProductYandexService {
                id: s.id.to_owned(),
                title: s.title.to_owned(),
                purpose: s.purpose.to_owned(),
                service_url: s.service_url.to_owned(),
                extra_doc: s.extra_doc.map(|(label, href)| ProductLink {
                    label: label.to_owned(),
                    href: href.to_owned(),
                }),
                status: yandex::service_status(&statuses),
                done: statuses
                    .iter()
                    .filter(|x| **x == YandexStatus::Ready)
                    .count(),
                total: statuses.len(),
                steps,
            }
        })
        .collect();
    let statuses: Vec<YandexStatus> = services.iter().map(|s| s.status).collect();
    let (ready, counted, not_needed) = yandex::summary(&statuses);
    ProductYandexGroup {
        ready,
        counted,
        not_needed,
        counter_id: c.metrika.counter_id.clone().unwrap_or_default(),
        main_action: c.yandex.main_action.clone().unwrap_or_default(),
        indexed: c.manual_indexed,
        webmaster_index: c.webmaster_index.clone(),
        webmaster_technical: c.webmaster_technical.clone(),
        webmaster_recrawl: c.webmaster_recrawl().map(|stored| stored.task),
        checked_note: c.yandex.checked_note.clone().unwrap_or_default(),
        lead_passed,
        lead_metrika: c.lead_metrika(&source),
        direct_account: c.direct_account.to_owned(),
        direct_utm_check: c
            .yandex
            .direct_utm_check
            .as_ref()
            .and_then(|row| ProductUtmCheck::deserialize(&row.0).ok())
            .filter(|check| check.product_url == c.url),
        goal: match (
            &c.yandex.goal_id,
            &c.yandex.goal_name,
            &c.yandex.goal_counter,
        ) {
            (Some(id), Some(name), Some(counter)) => Some(ProductYandexGoal {
                id: id.clone(),
                name: name.clone(),
                counter: counter.clone(),
            }),
            _ => None,
        },
        services,
    }
}

pub(crate) async fn respond(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product_id: Uuid,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    Ok(Json(view(&load(state, user, pid, product_id).await?)))
}

/// The chosen product's Gate 2 services.
#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/traffic-readiness", tag = "traffic-readiness",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_traffic(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    respond(&state, &user, project_id, product_id).await
}

/// Ticks a step for the current context, or clears it. 422 when the step cannot be marked (no product URL).
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/steps/{step_id}", tag = "traffic-readiness",
    request_body = ProductStepInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("service_id" = String, Path), ("step_id" = String, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_step(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id, service_id, step_id)): Path<(Uuid, Uuid, String, String)>,
    Json(input): Json<ProductStepInput>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    let service = domain::service(&service_id).ok_or(ApiError::NotFound)?;
    let step = service
        .steps
        .iter()
        .find(|s| s.id == step_id)
        .ok_or(ApiError::NotFound)?;
    let context = if input.done {
        let c = load(&state, &user, project_id, product_id).await?;
        if service.id == domain::LANDING_ID && c.landing_evidence(step.id).is_some() {
            return Err(ApiError::validation(
                "done",
                "this step uses the current verification result",
            ));
        }
        let ctx = domain::context(service, step, &c.inputs());
        if ctx.is_empty() {
            return Err(ApiError::validation("done", "the product URL is not set"));
        }
        Some(ctx)
    } else {
        None
    };
    guru_db::product_services::set_mark(
        &state.pool,
        project_id,
        product_id,
        service.id,
        step.id,
        context.as_deref(),
    )
    .await?;
    respond(&state, &user, project_id, product_id).await
}

/// «Куда ведёт трафик» of «Посадочная товара».
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/route", tag = "traffic-readiness",
    request_body = ProductRouteInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("service_id" = String, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_product_route(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id, service_id)): Path<(Uuid, Uuid, String)>,
    Json(input): Json<ProductRouteInput>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    if service_id != domain::LANDING_ID {
        return Err(ApiError::NotFound);
    }
    guru_db::product_services::set_route(
        &state.pool,
        project_id,
        product_id,
        domain::LANDING_ID,
        input.route.key(),
    )
    .await?;
    respond(&state, &user, project_id, product_id).await
}

/// «Работает» (only once every step counts) / «Не работает» of «Проверка результата».
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/outcome", tag = "traffic-readiness",
    request_body = ProductOutcomeInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("service_id" = String, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_outcome(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id, service_id)): Path<(Uuid, Uuid, String)>,
    Json(input): Json<ProductOutcomeInput>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    let service = domain::service(&service_id).ok_or(ApiError::NotFound)?;
    let c = load(&state, &user, project_id, product_id).await?;
    match domain::check_outcome(service, input.outcome, &c.evaluate(service)) {
        Err(OutcomeError::NoOutcome) => return Err(ApiError::NotFound),
        Err(OutcomeError::Incomplete) => {
            return Err(ApiError::validation("outcome", "finish every step first"));
        }
        Ok(()) => {}
    }
    let mut context = domain::outcome_context(service, &c.inputs());
    if let Some(proof) = input.metrika {
        let binding = yandex::lead_test_binding(c.source(&product_id.to_string(), false));
        if service.id != domain::LEAD_ID
            || input.outcome != Outcome::Passed
            || binding.as_ref() != Some(&proof.binding)
            || !(proof.pageview || proof.goal_reached)
        {
            return Err(ApiError::validation(
                "metrika",
                "Проверьте текущую страницу, счётчик и цель перед сохранением результата.",
            ));
        }
        context = serde_json::to_string(&StoredLeadOutcome {
            fingerprint: context,
            metrika: proof,
        })
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    }
    guru_db::product_services::set_outcome(
        &state.pool,
        project_id,
        product_id,
        service.id,
        input.outcome.key(),
        &context,
    )
    .await?;
    respond(&state, &user, project_id, product_id).await
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductEventInput {
    /// «Событие VK»; empty clears it.
    pub event: String,
}

/// «Событие VK» of «События VK Рекламы»; a result saved for another event becomes outdated.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/event", tag = "traffic-readiness",
    request_body = ProductEventInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("service_id" = String, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_event(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id, service_id)): Path<(Uuid, Uuid, String)>,
    Json(input): Json<ProductEventInput>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    if service_id != domain::VK_ID {
        return Err(ApiError::NotFound);
    }
    let event = guru_domain::text::optional_text(Some(&input.event), domain::EVENT_MAX_CHARS)
        .map_err(|e| ApiError::validation("event", e.to_string()))?;
    guru_db::product_services::set_event(
        &state.pool,
        project_id,
        product_id,
        domain::VK_ID,
        event.as_deref(),
    )
    .await?;
    respond(&state, &user, project_id, product_id).await
}

/// «Подтвердить сверку» (only when the sources allow it) / «Проблема» of a «Яндекс · Продукт/Услуга» step.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/{service_id}/steps/{step_id}", tag = "traffic-readiness",
    request_body = ProductYandexReviewInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("service_id" = String, Path), ("step_id" = String, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_yandex_review(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id, service_id, step_id)): Path<(Uuid, Uuid, String, String)>,
    Json(input): Json<ProductYandexReviewInput>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    let service = yandex::service(&service_id).ok_or(ApiError::NotFound)?;
    let step = service
        .steps
        .iter()
        .find(|s| s.id == step_id)
        .ok_or(ApiError::NotFound)?;
    let c = load(&state, &user, project_id, product_id).await?;
    let lead_passed = view(&c).yandex.lead_passed;
    let pid = product_id.to_string();
    let source = c.source(&pid, lead_passed);
    if !yandex::applicable(service.id, &source) {
        return Err(ApiError::validation("result", "the service is not needed"));
    }
    if input.result == YandexReview::Passed && !yandex::prerequisites(service.id, step.id, &source)
    {
        return Err(ApiError::validation("result", "the sources are not ready"));
    }
    let fingerprint = yandex::fingerprint(service.id, step.id, &source);
    guru_db::product_yandex::save_review(
        &state.pool,
        project_id,
        product_id,
        service.id,
        step.id,
        input.result.key(),
        &fingerprint,
    )
    .await?;
    respond(&state, &user, project_id, product_id).await
}

/// «Основное действие продукта», «Страница в индексе» and «Когда и что проверялось».
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/values", tag = "traffic-readiness",
    request_body = ProductYandexValuesInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_yandex_values(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<ProductYandexValuesInput>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    let text = |field: &'static str, v: Option<&str>, max: usize| {
        guru_domain::text::optional_text(v, max)
            .map_err(|e| ApiError::validation(field, e.to_string()))
    };
    let indexed = input.indexed.flatten();
    let manual_index_url = if indexed.is_some() {
        let site = company_site(&state.pool, &user, project_id).await?;
        let platform: Platform = guru_db::marketing::get(&state.pool, user.id, project_id)
            .await?
            .and_then(|row| serde_json::from_value(row.platform).ok())
            .unwrap_or_default();
        guru_domain::yandex::target(&site)
            .zip(platform.products.get(&product_id))
            .and_then(|(site, url)| guru_domain::webmaster_product_index::exact_url(&site, url))
    } else {
        None
    };
    let values = guru_db::product_yandex::Values {
        main_action: text(
            "main_action",
            input.main_action.as_deref(),
            yandex::MAIN_ACTION_MAX_CHARS,
        )?,
        indexed: indexed.map(|i| i.key().to_owned()),
        manual_index_url,
        checked_note: text(
            "checked_note",
            input.checked_note.as_deref(),
            yandex::CHECKED_NOTE_MAX_CHARS,
        )?,
        // `save_values` does not write the goal.
        ..Default::default()
    };
    guru_db::product_yandex::save_values(
        &state.pool,
        project_id,
        product_id,
        &values,
        input.indexed.is_some(),
    )
    .await?;
    respond(&state, &user, project_id, product_id).await
}

/// Picks the product goal of Метрика step 2 from the active goals of the counter bound in the passport (its name is
/// taken from Metrika), or clears it. Independent of the company «Главная цель» and its check (issue #4). 409
/// `binding_required` while Metrika is not «Подключён»; 422 for an ID the counter does not list.
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/goal", tag = "traffic-readiness",
    request_body = ProductYandexGoalInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_yandex_goal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<ProductYandexGoalInput>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    let goal_id = input.goal_id.trim();
    let goal = if goal_id.is_empty() {
        None
    } else {
        if !guru_domain::metrika_company::goal_id_valid(goal_id) {
            return Err(ApiError::validation("goal_id", "expected digits"));
        }
        let counter = metrika_goal::bound_counter(&state, &user, project_id).await?;
        let name = metrika_goal::goals(&state, &user, project_id, &counter)
            .await?
            .into_iter()
            .find(|g| g.id == goal_id)
            .map(|g| g.name)
            .ok_or_else(|| ApiError::validation("goal_id", "not a goal of the counter"))?;
        Some(guru_db::product_yandex::Goal {
            id: goal_id.to_owned(),
            name,
            counter,
        })
    };
    guru_db::product_yandex::save_goal(&state.pool, project_id, product_id, goal.as_ref()).await?;
    respond(&state, &user, project_id, product_id).await
}

#[derive(Serialize, Deserialize)]
struct StoredWebmasterCheck {
    target: String,
    checked_at: DateTime<Utc>,
    page: audit::PageResult,
}

fn webmaster_evidence(
    site: &str,
    url: &str,
    values: &guru_db::product_yandex::Values,
    company: Option<&audit::PageObservation>,
    now: DateTime<Utc>,
) -> Option<audit::PageResult> {
    let target = site_check::target(site).ok()?;
    let input = yandex::normalized_webmaster_url(url)?;
    let own = values
        .webmaster_check
        .as_ref()
        .and_then(|v| serde_json::from_value::<StoredWebmasterCheck>(v.0.clone()).ok())
        .filter(|o| {
            o.target == target.url
                && o.page.input == input
                && o.checked_at <= now
                && now - o.checked_at < chrono::Duration::hours(audit::FRESH_HOURS)
        })
        .map(|o| (o.checked_at, o.page));
    let company = company.filter(|o| o.target == target.url).and_then(|o| {
        o.pages
            .iter()
            .find(|p| p.input == input)
            .map(|p| (o.checked_at, yandex::webmaster_page(p.clone())))
    });
    own.into_iter()
        .chain(company)
        .max_by_key(|(at, page)| (page.result != Verdict::Unknown, *at))
        .map(|(_, p)| p)
}

/// Check only the current Gate 0 URL if no sufficient current evidence exists.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/webmaster-check", tag = "traffic-readiness",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn run_product_webmaster_check(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    let c = load(&state, &user, project_id, product_id).await?;
    if !yandex::applicable(yandex::WEBMASTER_ID, &c.source("", false)) {
        return Err(ApiError::validation(
            "webmaster",
            "the service is not needed",
        ));
    }
    if c.webmaster_technical
        .as_ref()
        .is_some_and(|p| p.result != Verdict::Unknown)
    {
        return Ok(Json(view(&c)));
    }
    let page = guru_integrations::webmaster_pages::check_product(&c.webmaster_site, &c.url)
        .await
        .map_err(|e| ApiError::validation("url", e.key()))?;
    let check = StoredWebmasterCheck {
        target: site_check::passport_target(&c.webmaster_site),
        checked_at: Utc::now(),
        page,
    };
    let json = serde_json::to_value(check).map_err(|e| ApiError::Internal(e.to_string()))?;
    guru_db::product_yandex::save_webmaster_check(&state.pool, project_id, product_id, &json)
        .await?;
    respond(&state, &user, project_id, product_id).await
}

/// Send the selected product's Gate 0 URL or refresh its saved task on the bound host.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/webmaster-recrawl", tag = "traffic-readiness",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ProductWebmasterRecrawlInput,
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody), (status = 429, body = ErrorBody),
        (status = 502, body = ErrorBody), (status = 503, body = ErrorBody)))]
pub async fn act_on_product_webmaster_recrawl(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<ProductWebmasterRecrawlInput>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    let _slot = Slot::take(project_id)?;
    let c = load(&state, &user, project_id, product_id).await?;
    if input.url != c.url {
        return Err(ApiError::validation("url", "product_url_changed"));
    }
    let url = yandex::normalized_webmaster_url(&c.url)
        .ok_or_else(|| ApiError::validation("url", "product_url_required"))?;
    if !yandex::applicable(yandex::WEBMASTER_ID, &c.source("", false)) {
        return Err(ApiError::validation("webmaster", "recrawl_not_applicable"));
    }

    let target = guru_domain::yandex::target(&c.webmaster_site)
        .ok_or_else(|| yerr(YandexError::HostNotFound))?;
    if !url.starts_with(&target) {
        return Err(ApiError::validation("url", "recrawl_url_outside_host"));
    }
    let account = account(
        &state,
        &user,
        project_id,
        guru_domain::yandex::Source::Webmaster,
    )
    .await?;
    if account.resource_target.as_deref() != Some(&target) {
        return Err(yerr(YandexError::HostNotFound));
    }
    let host_id = account
        .resource_id
        .as_deref()
        .ok_or_else(|| yerr(YandexError::HostNotFound))?;
    let user_id = &account.account_id;
    let saved = c.webmaster_recrawl();
    let y = &state.integrations.yandex;
    let task = match input.action {
        ProductWebmasterRecrawlAction::Refresh => {
            let mut task = saved
                .filter(|saved| saved.host_id == host_id && saved.user_id == *user_id)
                .ok_or_else(|| ApiError::validation("webmaster", "recrawl_task_not_bound"))?
                .task;
            task.status = with_token(&state, &account, |token| {
                let task = &task;
                async move {
                    y.webmaster_recrawl_status(&token, user_id, host_id, task.task_id, &task.url)
                        .await
                }
            })
            .await?;
            task
        }
        ProductWebmasterRecrawlAction::Send => {
            if saved.is_some_and(|saved| {
                saved.task.status == RecrawlStatus::Queued
                    && saved.host_id == host_id
                    && saved.user_id == *user_id
            }) {
                return Ok(Json(view(&c)));
            }
            let page = guru_integrations::webmaster_pages::check_product(&c.webmaster_site, &url)
                .await
                .map_err(|e| ApiError::validation("url", e.message()))?;
            if page.result != Verdict::Passed {
                return Err(ApiError::RecrawlPageBlocked(Box::new(page)));
            }
            let task_id = with_token(&state, &account, |token| {
                let url = &url;
                async move {
                    y.webmaster_enqueue_recrawl(&token, user_id, host_id, url)
                        .await
                }
            })
            .await?;
            ProductWebmasterRecrawl {
                url,
                task_id,
                status: RecrawlStatus::Queued,
            }
        }
    };
    let stored = StoredWebmasterRecrawl {
        user_id: user_id.clone(),
        host_id: host_id.to_owned(),
        task,
    };
    let json = serde_json::to_value(stored).map_err(|e| ApiError::Internal(e.to_string()))?;
    guru_db::product_yandex::save_webmaster_recrawl(&state.pool, project_id, product_id, &json)
        .await?;
    respond(&state, &user, project_id, product_id).await
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProductDirectTrackingState {
    NoCampaign,
    AccountUnavailable,
    Checked,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TrackingMatch {
    Match,
    Mismatch,
    Manual,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TrackingField {
    pub expected: Option<String>,
    pub actual: Option<Vec<String>>,
    pub state: TrackingMatch,
}

fn tracking_field(expected: Option<&str>, actual: Option<Vec<String>>) -> TrackingField {
    let state = match (expected, actual.as_deref()) {
        (Some(expected), Some([id])) if id == expected => TrackingMatch::Match,
        (Some(expected), Some(ids)) if !ids.iter().any(|id| id == expected) => {
            TrackingMatch::Mismatch
        }
        _ => TrackingMatch::Manual,
    };
    TrackingField {
        expected: expected.map(str::to_owned),
        actual,
        state,
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductDirectCampaignTracking {
    pub campaign_id: String,
    pub counter: TrackingField,
    pub goal: TrackingField,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TrackingOmissionReason {
    DifferentAccount,
    MissingFromPassport,
    AccountUnavailable,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TrackingOmission {
    pub campaign_id: String,
    pub reason: TrackingOmissionReason,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductDirectTracking {
    pub state: ProductDirectTrackingState,
    pub skipped: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub omissions: Vec<TrackingOmission>,
    pub campaigns: Vec<ProductDirectCampaignTracking>,
}

/// Read the Metrika settings of Direct campaigns already linked to this product.
#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/direct-tracking", tag = "traffic-readiness",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductDirectTracking), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn get_product_direct_tracking(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductDirectTracking>> {
    use guru_domain::metrika_company::goal_id_valid;

    require_product(&state, &user, project_id, product_id).await?;
    let context = load(&state, &user, project_id, product_id).await?;
    let page = super::evaluation_landings::destination(&context.url);
    let linked = guru_db::evaluation_landings::direct_for_product(
        &state.pool,
        project_id,
        product_id,
        page.as_deref(),
    )
    .await?;
    let expected_counter = context
        .metrika
        .counter_id
        .as_deref()
        .map(str::trim)
        .filter(|id| goal_id_valid(id));
    let expected_goal = context.yandex.goal_id.as_deref().filter(|id| {
        expected_counter.is_some()
            && context.yandex.goal_counter.as_deref() == expected_counter
            && goal_id_valid(id)
    });
    read_direct_tracking(
        &state,
        &user,
        project_id,
        linked,
        expected_counter,
        expected_goal,
    )
    .await
    .map(Json)
}

pub(super) async fn read_direct_tracking(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    linked: Vec<(String, String)>,
    expected_counter: Option<&str>,
    expected_goal: Option<&str>,
) -> ApiResult<ProductDirectTracking> {
    use guru_domain::yandex::{ConnectionState, Source};

    let empty = |state, omissions: Vec<TrackingOmission>| ProductDirectTracking {
        state,
        skipped: omissions.len(),
        omissions,
        campaigns: Vec::new(),
    };
    if linked.is_empty() {
        return Ok(empty(ProductDirectTrackingState::NoCampaign, Vec::new()));
    }
    let unavailable = || {
        linked
            .iter()
            .map(|(_, id)| TrackingOmission {
                campaign_id: id.clone(),
                reason: TrackingOmissionReason::AccountUnavailable,
            })
            .collect()
    };
    let source = super::yandex::reload_view(state, user, project_id, Source::Direct).await?;
    let Some(resource) = source
        .resource
        .filter(|_| source.state == ConnectionState::Connected)
    else {
        return Ok(empty(
            ProductDirectTrackingState::AccountUnavailable,
            unavailable(),
        ));
    };
    let mut ids = Vec::new();
    let mut omissions = Vec::new();
    for (account_id, id) in &linked {
        let reason =
            if !(resource.owner.eq_ignore_ascii_case(account_id) || resource.id == *account_id) {
                TrackingOmissionReason::DifferentAccount
            } else if !resource.campaigns.contains(id) {
                TrackingOmissionReason::MissingFromPassport
            } else {
                ids.push(id.clone());
                continue;
            };
        omissions.push(TrackingOmission {
            campaign_id: id.clone(),
            reason,
        });
    }
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return Ok(empty(
            ProductDirectTrackingState::AccountUnavailable,
            omissions,
        ));
    }
    let acc = account(state, user, project_id, Source::Direct).await?;
    if acc.resource_id.as_deref() != Some(resource.id.as_str())
        || acc.resource_target.as_deref() != Some(resource.site.as_str())
        || acc.resource_client_login.as_deref().unwrap_or_default() != resource.client_login
        || !ids.iter().all(|id| acc.resource_campaigns.contains(id))
    {
        return Ok(empty(
            ProductDirectTrackingState::AccountUnavailable,
            unavailable(),
        ));
    }
    let client = acc.resource_client_login.as_deref();
    let yandex = &state.integrations.yandex;
    let _slot = Slot::take(project_id)?;
    let settings = with_token(state, &acc, |token| {
        let ids = &ids;
        async move { yandex.direct_campaign_tracking(&token, ids, client).await }
    })
    .await?;
    let skipped = omissions.len();
    let campaigns = ids
        .into_iter()
        .map(|id| {
            let values = settings.iter().find(|setting| setting.id == id);
            ProductDirectCampaignTracking {
                campaign_id: id,
                counter: tracking_field(
                    expected_counter,
                    values.and_then(|setting| setting.counters.clone()),
                ),
                goal: tracking_field(
                    expected_goal,
                    values.and_then(|setting| setting.goal.clone().map(|goal| vec![goal])),
                ),
            }
        })
        .collect();
    Ok(ProductDirectTracking {
        state: ProductDirectTrackingState::Checked,
        skipped,
        omissions,
        campaigns,
    })
}

/// Check the saved Gate 0 landing with test UTM tags.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/direct-utm-check", tag = "traffic-readiness",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn run_product_direct_utm_check(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    let c = load(&state, &user, project_id, product_id).await?;
    if !yandex::applicable(yandex::DIRECT_ID, &c.source("", false)) || c.url.is_empty() {
        return Err(ApiError::validation(
            "url",
            "Укажите адрес продукта для проверки Директа.",
        ));
    }
    let _slot = Slot::take(project_id)?;
    let check = guru_integrations::product_utm::check(&c.url).await;
    let json = serde_json::to_value(check).map_err(|e| ApiError::Internal(e.to_string()))?;
    guru_db::product_yandex::save_direct_utm_check(&state.pool, project_id, product_id, &json)
        .await?;
    respond(&state, &user, project_id, product_id).await
}

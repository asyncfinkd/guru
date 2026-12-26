//! Gate 1 «Структура сайта — аудит · Компания»: page cards, the «Главная» page model, decisions.
//! Rules: docs/domain/01-gates-0-2.md «Структура сайта — аудит · Компания».

use std::collections::{BTreeMap, HashMap};

use axum::extract::{Path, State};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use guru_db::site_audit::PageRow;
use guru_domain::platform::{self, Platform};
use guru_domain::site_audit::{
    self as domain, AuditCard, Case, CaseField, CategoryCard, Decision, HomePage, HomeSection,
    HubLinks, HubPage, HubSection, LinkGroup, LinkSource, PageNeeded, RawPage,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::{BlockStatus, require_project};

mod categories;
mod landing;
pub(crate) mod products;
pub(crate) mod published;
pub(crate) mod semantics;
mod services;
mod tilda;
pub use categories::*;
pub use landing::*;
pub use products::*;
pub use semantics::*;
pub use services::*;
pub use tilda::*;

pub fn router() -> Router<AppState> {
    categories::router()
        .merge(landing::router())
        .merge(products::router())
        .merge(published::router())
        .merge(semantics::router())
        .merge(services::router())
        .merge(tilda::router())
        .route("/projects/{id}/site-audit", get(get_site_audit))
        .route(
            "/projects/{id}/site-audit/cards/{card}/decision",
            put(set_site_audit_decision),
        )
        .route(
            "/projects/{id}/site-audit/cards/{card}/page-needed",
            put(set_site_audit_page_needed),
        )
        .route(
            "/projects/{id}/site-audit/cards/{card}/fields",
            patch(set_site_audit_field),
        )
        .route(
            "/projects/{id}/site-audit/cards/{card}/cases",
            post(add_site_audit_case),
        )
        .route(
            "/projects/{id}/site-audit/cards/{card}/cases/{case_id}",
            patch(update_site_audit_case),
        )
        .route(
            "/projects/{id}/site-audit/cards/{card}/cases/{case_id}/remove",
            post(remove_site_audit_case),
        )
        .route(
            "/projects/{id}/site-audit/cards/{card}/links",
            put(set_site_audit_links),
        )
        .route(
            "/projects/{id}/site-audit/cards/{card}/links/approve",
            post(approve_site_audit_links),
        )
        .route(
            "/projects/{id}/site-audit/cookie/approve",
            post(approve_site_audit_cookie),
        )
        .route(
            "/projects/{id}/site-audit/categories/{category_id}/description",
            put(set_site_audit_category_description),
        )
        .route(
            "/projects/{id}/site-audit/categories/{category_id}/move",
            post(move_site_audit_category),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SiteAudit {
    pub status: BlockStatus,
    /// «N из M блоков готово · K не учитывается».
    pub ready: u32,
    pub included: u32,
    pub excluded: u32,
    /// Every page card in live order.
    pub cards: Vec<SiteAuditCard>,
    pub home: HomeAudit,
    pub hub: HubAudit,
    pub categories: CategoriesAudit,
    pub blog: BlogAudit,
    pub delivery: DeliveryAudit,
    pub cookie: CookieAudit,
    pub header: HeaderAudit,
    pub footer: FooterAudit,
    pub landing: LandingAudit,
    /// «Карточка товара · Продукт/Услуга» of the products whose page was added.
    pub products: Vec<ProductPageAudit>,
    /// Products that get «Карточка товара» (goods or no continuum); services get «Страница услуги».
    pub product_card_products: Vec<Uuid>,
    /// «Страница услуги · Продукт/Услуга» of the services whose page was added.
    pub services: Vec<ServicePageAudit>,
    /// Products that get «Страница услуги» (services or no continuum).
    pub service_page_products: Vec<Uuid>,
    /// The card-level decision of «Карточка товара».
    pub product_card_decision: Option<Decision>,
    /// The card-level decision of «Страница услуги».
    pub service_page_decision: Option<Decision>,
    /// CTAs of «Стратегическая основа · Компания» for the CTA and button fields.
    pub cta_choices: Vec<domain::CtaChoice>,
    /// Saved Tilda codes per site block (blocks without a row show the template's codes).
    pub tilda: Vec<TildaBlock>,
    /// «Семантика страницы» of every page that has queries.
    pub semantics: Vec<PageSemantics>,
    /// Cards on the shared page model, in live order.
    pub pages: Vec<GenericPageAudit>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GenericPageAudit {
    pub card: AuditCard,
    pub page_needed: PageNeeded,
    pub page_status: BlockStatus,
    /// URL from «Платформа».
    pub url: String,
    /// Texts, flags (`<key>__flag`) and notes (`<key>__flagNote`).
    pub fields: BTreeMap<String, String>,
    /// The page sections, then «page_heading» and «seo», then «final_cta» on a legal page.
    pub sections: Vec<GenericSectionState>,
    /// The Gate 0 legal rules of a legal page (`None` elsewhere).
    pub legal: Option<LegalNotice>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GenericSectionState {
    pub key: String,
    /// Text keys in order.
    pub fields: Vec<String>,
    pub status: BlockStatus,
    /// «Не нужна» / «Не нужен» on a legal page.
    pub off: bool,
}

/// «Доставка / гарантии · Компания» (docs «Доставка / гарантии · Компания»).
#[derive(Debug, Serialize, ToSchema)]
pub struct DeliveryAudit {
    /// URL from «Платформа» (`delivery`).
    pub url: String,
    pub fields: BTreeMap<String, String>,
    /// The six page sections (`off` = not applicable), then «page_heading» and «seo».
    pub sections: Vec<GenericSectionState>,
    pub assessment: DeliveryAssessment,
    pub legal: LegalNotice,
    /// Seller contacts from «Контакты» (phone, messengers, email, address, legal entity), shown in «Контакты и обращения».
    pub contacts: Vec<String>,
    /// «Контакты продавца ↗» when the «Платформа» contacts URL is a site link.
    pub contacts_url: Option<String>,
    /// «Сведения о продавце», «Публичная оферта», «Условия возврата», «Конфиденциальность» with a site link.
    pub documents: Vec<DeliveryDocument>,
}

/// «Cookie-баннер с согласием · Компания»: the banner plan (docs «Cookie-баннер с согласием · Компания»).
#[derive(Debug, Serialize, ToSchema)]
pub struct CookieAudit {
    pub fields: BTreeMap<String, String>,
    pub mode: guru_domain::site_audit_cookie::Mode,
    pub auto_mode: guru_domain::site_audit_cookie::Mode,
    pub zone: Option<guru_domain::site_audit_cookie::Zone>,
    /// The zone comes from Gate 2 («· из Gate 2»).
    pub zone_auto: bool,
    pub requires_consent: bool,
    /// «Без баннера · только необходимые cookie» is offered (the Gate 0 row is not «Нужно»).
    pub none_allowed: bool,
    pub needs_policy_link: bool,
    pub tilda: bool,
    /// The T972 editor, for a mode with actions.
    pub config: Option<guru_domain::site_audit_cookie::T972>,
    pub approved: bool,
    pub message: guru_domain::site_audit_cookie::Message,
    pub documents: Vec<guru_domain::site_audit_cookie::Document>,
    /// «Основной адрес · Паспорт проекта», and whether it is the Platform «Главная».
    pub home: String,
    pub home_from_platform: bool,
    /// The Gate 0 answers the banner depends on, as asked («Нужно заполнить» when `value` is empty).
    pub answers: Vec<CookieAnswer>,
}

/// «Хедер · Компания» (docs «Хедер · Компания»).
#[derive(Debug, Serialize, ToSchema)]
pub struct HeaderAudit {
    /// Checks (`check:<key>` = "yes") and «Название пункта» of «СПЕЦИАЛ».
    pub fields: BTreeMap<String, String>,
    /// «Предложение для этого проекта»: the main row, categories nested in «Каталог».
    pub entries: Vec<HeaderEntry>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HeaderEntry {
    /// `logo`, `catalog`, `on_order`, `about`, `blog`, `delivery`, `contacts` or `category:<id>`.
    pub key: String,
    /// The hub's or the category's own name; the web names the fixed items.
    pub name: Option<String>,
    /// The status of the card (or category page) the item links to.
    pub status: BlockStatus,
    pub url: String,
    /// Categories nested in «Каталог».
    pub children: Vec<HeaderChild>,
}

/// «Футер: навигация, доверие и юридическая база · Компания» (docs «Футер · Компания»).
#[derive(Debug, Serialize, ToSchema)]
pub struct FooterAudit {
    /// Checks (`check:<key>`), «Что показать в футере», legacy offer / returns statuses.
    pub fields: BTreeMap<String, String>,
    /// «Предложение для этого проекта» by group; categories follow «Каталог» (`parent`).
    pub items: Vec<FooterItem>,
    /// «Проверки футера».
    pub checks: Vec<guru_domain::site_audit_footer::Reason>,
    /// The pill of «Реквизиты и готовность документов».
    pub legal_status: BlockStatus,
    /// «Наименование/ФИО, ИНН, ОГРН/ОГРНИП», «Адрес», «Электронная почта» from «Контакты».
    pub contacts_legal: String,
    pub contacts_address: String,
    pub contacts_email: String,
    /// Legal pages listed in the footer that have an audit card (buttons).
    pub legal_cards: Vec<FooterLegalCard>,
    /// Legacy «… · статус» selects for the offer and the returns when their rule applies.
    pub manual_statuses: Vec<platform::LegalPage>,
    /// A blocking Gate 0 question has no answer («Уточнить условия проекта в Gate 0»).
    pub question_open: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FooterLegalCard {
    pub page: platform::LegalPage,
    pub card: AuditCard,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FooterItem {
    pub group: guru_domain::site_audit_footer::Group,
    pub key: String,
    pub parent: Option<String>,
    pub name: Option<String>,
    pub page: Option<platform::LegalPage>,
    pub status: Option<BlockStatus>,
    pub url: String,
    pub show_url: bool,
    pub note: Option<platform::LegalLabel>,
    pub optional: bool,
    pub missing_data: bool,
    pub copy_text: Option<String>,
    pub card: Option<AuditCard>,
    /// Why a page «в работе» is not ready: the first is shown, the rest under «Остальные причины».
    pub reasons: Vec<guru_domain::site_audit_footer::Reason>,
}

/// A category nested in «Каталог» (`category:<id>`).
#[derive(Debug, Serialize, ToSchema)]
pub struct HeaderChild {
    pub key: String,
    pub name: String,
    pub status: BlockStatus,
    pub url: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CookieAnswer {
    pub question: platform::Question,
    /// The option key («true», «consent», …).
    pub value: Option<String>,
}

/// «Как считается статус».
#[derive(Debug, Serialize, ToSchema)]
pub struct DeliveryAssessment {
    pub message: guru_domain::site_audit_delivery::Message,
    /// «Заполнено разделов: done из total.»
    pub done: u32,
    pub total: u32,
    pub target: Option<guru_domain::site_audit_delivery::Target>,
    /// «Подтвердить результат проверки сайта» (in progress without a Gate 0 link).
    pub confirm: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DeliveryDocument {
    pub page: platform::LegalPage,
    pub url: String,
}

/// «<Название> · <метка>» with the help text, and the link to Gate 0.
#[derive(Debug, Serialize, ToSchema)]
pub struct LegalNotice {
    pub rules: Vec<LegalNoticeRule>,
    /// An unanswered blocking question: the link reads «Открыть незаполненное поле в Gate 0».
    pub question_open: bool,
    /// A required or unknown rule disables «Не учитывать».
    pub exclusion_locked: bool,
    /// An unknown rule: the card pill reads «Нужно уточнить».
    pub needs_review: bool,
    /// «Пользовательское соглашение» while not counted: the pill reads this Gate 0 label.
    pub status_label: Option<platform::LegalLabel>,
    /// «Пользовательское соглашение» with the rules in the offer: the card shows only «Открыть правила в
    /// публичной оферте».
    pub in_offer: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LegalNoticeRule {
    pub page: platform::LegalPage,
    pub label: platform::LegalLabel,
}

/// The «Платформа» fixed page of a generic card.
fn platform_key(card: AuditCard) -> &'static str {
    match card {
        AuditCard::About => "about",
        AuditCard::Contacts => "contacts",
        AuditCard::LegalOffer => "offer",
        AuditCard::LegalReturns => "returns",
        AuditCard::Privacy => "privacy",
        AuditCard::DataConsent => "data_consent",
        AuditCard::LegalUserAgreement => "user_agreement",
        AuditCard::ThankYou => "thank_you",
        AuditCard::NotFound => "not_found",
        _ => "",
    }
}

/// Gate 0 legal rows shown on a card (`GURU_LEGAL_ROWS`).
fn legal_pages(card: AuditCard) -> &'static [platform::LegalPage] {
    match card {
        AuditCard::Contacts => &[platform::LegalPage::CompanyDetails],
        AuditCard::LegalOffer => &[platform::LegalPage::Offer],
        AuditCard::LegalReturns => &[platform::LegalPage::Returns],
        AuditCard::Privacy => &[platform::LegalPage::Privacy],
        AuditCard::DataConsent => &[platform::LegalPage::DataConsent],
        AuditCard::LegalUserAgreement => &[platform::LegalPage::UserAgreement],
        AuditCard::Delivery => &[platform::LegalPage::Delivery, platform::LegalPage::Payment],
        _ => &[],
    }
}

fn rule(d: platform::Decision) -> guru_domain::site_audit_generic::Rule {
    use guru_domain::site_audit_generic::Rule;
    match d {
        platform::Decision::Required => Rule::Required,
        platform::Decision::Unknown => Rule::Unknown,
        platform::Decision::NotRequired | platform::Decision::Recommended => Rule::NotRequired,
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BlogAudit {
    pub page_needed: PageNeeded,
    pub page_status: BlockStatus,
    /// The blog URL from «Платформа».
    pub url: String,
    /// Texts and settings by key (docs «Страница блога · Компания»).
    pub fields: BTreeMap<String, String>,
    pub options: guru_domain::site_audit_blog::BlogOptions,
    pub sections: Vec<BlogSectionState>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BlogSectionState {
    pub section: guru_domain::site_audit_blog::BlogSection,
    pub status: BlockStatus,
    /// Switched off («Не используется»; pill «Не нужна»).
    pub off: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SiteAuditCard {
    pub card: AuditCard,
    pub status: BlockStatus,
    pub decision: Option<Decision>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HomeAudit {
    pub page_needed: PageNeeded,
    pub page_status: BlockStatus,
    /// The home page URL from «Платформа» (the passport website).
    pub url: String,
    /// Page texts by key (docs «Главная · fields»).
    pub fields: BTreeMap<String, String>,
    pub cases: Vec<Case>,
    /// «Навигация по сегментам»: the category registry in order.
    pub categories: Vec<HomeCategory>,
    pub sections: Vec<HomeSectionState>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct HomeCategory {
    pub id: Uuid,
    pub name: String,
    /// URL from «Платформа».
    pub url: String,
    /// The registry description (hand-written or generated).
    pub description: String,
    /// CTA, shared with «Каталог (хаб)».
    pub cta: String,
    /// The CTA as stored on «Каталог (хаб)» (empty when never edited).
    pub stored_cta: String,
    /// Photo link on this card's page.
    pub image: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HomeSectionState {
    pub section: HomeSection,
    pub status: BlockStatus,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HubAudit {
    pub page_needed: PageNeeded,
    pub page_status: BlockStatus,
    /// The hub URL from «Платформа».
    pub url: String,
    /// The hub name from «Платформа» («Каталог (Хаб)» by default).
    pub name: String,
    /// Page texts by key (docs «Каталог (хаб) · fields»).
    pub fields: BTreeMap<String, String>,
    /// «Витрина категорий»: the category registry in order (image = the hub's own).
    pub categories: Vec<HomeCategory>,
    pub sections: Vec<HubSectionState>,
    /// Chosen pages of «Пагинация + перелинковка», in order.
    pub links: Vec<HubLink>,
    /// The current selection is confirmed («Готовность подтверждена»).
    pub links_approved: bool,
    /// Every project page that can be chosen, ranked for the picker.
    pub sources: Vec<LinkSource>,
    /// «Предлагаемые страницы» (keys).
    pub suggestions: Vec<String>,
    /// Pages linking to the hub.
    pub incoming: Vec<String>,
    /// Positions of the catalog (the pagination preview).
    pub products_total: u32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HubSectionState {
    pub section: HubSection,
    pub status: BlockStatus,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HubLink {
    pub key: String,
    /// The page's name; empty when the page no longer exists.
    pub name: String,
    /// URL path from «Платформа»; empty without a usable URL.
    pub path: String,
    /// The page still exists.
    pub available: bool,
    /// Pages linking to this one («ссылаются: …»).
    pub incoming: Vec<String>,
}

fn page_fields(row: Option<&PageRow>) -> BTreeMap<String, String> {
    row.and_then(|r| serde_json::from_value(r.fields.clone()).ok())
        .unwrap_or_default()
}

fn page_cases(row: Option<&PageRow>) -> Vec<Case> {
    row.and_then(|r| serde_json::from_value(r.cases.clone()).ok())
        .unwrap_or_default()
}

fn page_links(row: Option<&PageRow>) -> Vec<String> {
    row.and_then(|r| serde_json::from_value(r.links.clone()).ok())
        .unwrap_or_default()
}

fn page_approved(row: Option<&PageRow>) -> Option<Vec<String>> {
    row.and_then(|r| r.links_approved.clone())
        .and_then(|v| serde_json::from_value(v).ok())
}

/// Everything the block reads.
struct Loaded {
    decisions: HashMap<String, Decision>,
    pages: Vec<PageRow>,
    platform: Platform,
    website: String,
    categories: Vec<guru_db::catalog::CategoryRow>,
    products: Vec<guru_db::catalog::ProductRow>,
    category_pages: Vec<guru_db::site_audit_categories::CategoryPageRow>,
    landing_pages: Vec<guru_db::site_audit_landing::LandingPageRow>,
    product_pages: Vec<guru_db::site_product_pages::ProductPageRow>,
    service_pages: Vec<guru_db::site_service_pages::ServicePageRow>,
    offers: Vec<guru_db::offers::OfferRow>,
    /// Product offers (creation order), for the product-level CTA picker.
    product_offers: Vec<guru_db::product_offers::ProductOfferRow>,
    tilda: Vec<guru_db::site_tilda::TildaRow>,
    semantics: Vec<guru_db::site_semantics::SemanticsRow>,
    /// Stored «Семантика и спрос» phrases of every product (a product page query without metrics shows theirs).
    demand_rows: Vec<guru_db::product_demand::DemandRow>,
    /// (product, key) marked «Не релевантна».
    not_relevant: std::collections::HashSet<(Uuid, String)>,
    /// (category, product) in the category's order.
    category_products: Vec<(Uuid, Uuid)>,
    /// Approved product descriptions.
    approved: HashMap<Uuid, String>,
}

impl Loaded {
    async fn load(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<Loaded> {
        Self::load_for_user(state, user.id, pid).await
    }

    async fn load_for_user(state: &AppState, user_id: Uuid, pid: Uuid) -> ApiResult<Loaded> {
        let pool = &state.pool;
        Ok(Loaded {
            decisions: guru_db::site_audit::decisions(pool, user_id, pid)
                .await?
                .into_iter()
                .filter_map(|d| Some((d.card, Decision::from_key(d.decision.as_deref()?)?)))
                .collect(),
            pages: guru_db::site_audit::pages(pool, user_id, pid).await?,
            platform: guru_db::marketing::get(pool, user_id, pid)
                .await?
                .and_then(|m| serde_json::from_value(m.platform).ok())
                .unwrap_or_default(),
            website: guru_db::profiles::get(pool, user_id, pid)
                .await?
                .and_then(|p| p.website)
                .unwrap_or_default(),
            categories: guru_db::catalog::list_categories(pool, user_id, pid).await?,
            products: guru_db::catalog::list_products(pool, user_id, pid).await?,
            category_pages: guru_db::site_audit_categories::pages(pool, user_id, pid).await?,
            landing_pages: guru_db::site_audit_landing::pages(pool, user_id, pid).await?,
            product_pages: guru_db::site_product_pages::list(pool, user_id, pid).await?,
            service_pages: guru_db::site_service_pages::list(pool, user_id, pid).await?,
            offers: guru_db::offers::list(pool, user_id, pid).await?,
            product_offers: guru_db::product_offers::list_for_project(pool, user_id, pid).await?,
            tilda: guru_db::site_tilda::list(pool, user_id, pid).await?,
            semantics: guru_db::site_semantics::list(pool, user_id, pid).await?,
            demand_rows: guru_db::product_demand::list_all(pool, user_id, pid).await?,
            not_relevant: guru_db::product_demand::not_relevant(pool, user_id, pid)
                .await?
                .into_iter()
                .map(|n| (n.product_id, n.key))
                .collect(),
            category_products: guru_db::catalog::category_products(pool, user_id, pid).await?,
            approved: guru_db::product_description::list_for_project(pool, user_id, pid)
                .await?
                .into_iter()
                .filter_map(|d| Some((d.product_id, d.approved?)))
                .collect(),
        })
    }

    /// The legal rules of a card and whether a blocking question is unanswered.
    fn legal_rules(&self, card: AuditCard) -> (Vec<platform::LegalRow>, bool) {
        let p = &self.platform;
        let rows = platform::legal_rows(&p.legal, &p.fixed)
            .into_iter()
            .filter(|r| legal_pages(card).contains(&r.page))
            .collect();
        let open = platform::questions(&p.legal)
            .iter()
            .any(|q| q.blocking && !q.filled);
        (rows, open)
    }

    fn page(&self, card: AuditCard) -> Option<&PageRow> {
        self.pages.iter().find(|p| p.card == card.key())
    }

    fn hub_name(&self) -> String {
        self.platform
            .hub_name
            .clone()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| platform::DEFAULT_HUB_NAME.to_owned())
    }

    /// Categories with their resolved values; `image` is the key prefix of the page's own photo.
    fn categories(&self, image: &str) -> Vec<HomeCategory> {
        let home = page_fields(self.page(AuditCard::Home));
        let hub = page_fields(self.page(AuditCard::CatalogHub));
        let images = if image == domain::SEGMENT_IMAGE {
            &home
        } else {
            &hub
        };
        self.categories
            .iter()
            .map(|c| {
                let names: Vec<&str> = self
                    .products
                    .iter()
                    .filter(|p| {
                        p.primary_category_id == Some(c.id)
                            || p.additional_category_ids.contains(&c.id)
                    })
                    .map(|p| p.name.as_str())
                    .collect();
                let stored = hub.get(&format!("{}{}", domain::SHOWCASE_CTA, c.id));
                HomeCategory {
                    id: c.id,
                    name: c.name.clone(),
                    url: self
                        .platform
                        .categories
                        .get(&c.id)
                        .cloned()
                        .unwrap_or_default(),
                    description: domain::category_description(c.description.as_deref(), &names),
                    cta: stored
                        .cloned()
                        .unwrap_or_else(|| domain::DEFAULT_CTA.to_owned()),
                    stored_cta: stored.cloned().unwrap_or_default(),
                    image: images
                        .get(&format!("{image}{}", c.id))
                        .cloned()
                        .unwrap_or_default(),
                }
            })
            .collect()
    }

    /// Project pages for links (`megaPlatformAllPages`).
    fn sources(&self) -> Vec<LinkSource> {
        let p = &self.platform;
        let agreement_in_offer = platform::legal_rows(&p.legal, &p.fixed)
            .iter()
            .any(|r| r.page == platform::LegalPage::UserAgreement && r.in_offer);
        let mut raw: Vec<RawPage> = domain::LINK_FIXED
            .iter()
            .filter(|(id, _)| !(*id == "user_agreement" && agreement_in_offer))
            .map(|(id, name)| RawPage {
                group: "fixed",
                id: (*id).to_owned(),
                name: if *id == "catalog" {
                    self.hub_name()
                } else {
                    (*name).to_owned()
                },
                url: if *id == "home" {
                    self.website.clone()
                } else {
                    p.fixed.get(*id).cloned().unwrap_or_default()
                },
                kind: if *id == "catalog" {
                    LinkGroup::Hub
                } else {
                    LinkGroup::Company
                },
            })
            .collect();
        raw.extend(self.categories.iter().map(|c| RawPage {
            group: "categories",
            id: c.id.to_string(),
            name: c.name.clone(),
            url: p.categories.get(&c.id).cloned().unwrap_or_default(),
            kind: LinkGroup::Categories,
        }));
        raw.extend(self.products.iter().map(|x| RawPage {
            group: "products",
            id: x.id.to_string(),
            name: x.name.clone(),
            url: p.products.get(&x.id).cloned().unwrap_or_default(),
            kind: LinkGroup::Products,
        }));
        raw.extend(
            p.pages
                .iter()
                .filter(|x| !x.name.trim().is_empty())
                .map(|x| RawPage {
                    group: "custom",
                    id: x.id.to_string(),
                    name: x.name.clone(),
                    url: x.url.clone(),
                    kind: LinkGroup::Other,
                }),
        );
        domain::link_sources(raw)
    }

    fn view(&self) -> SiteAudit {
        // «Главная».
        let home_row = self.page(AuditCard::Home);
        let fields = page_fields(home_row);
        let cases = page_cases(home_row);
        let categories = self.categories(domain::SEGMENT_IMAGE);
        let cards = category_cards(&categories);
        let home_page = HomePage {
            fields: &fields,
            cases: &cases,
            categories: &cards,
        };
        let sections = HomeSection::ALL
            .into_iter()
            .map(|s| HomeSectionState {
                section: s,
                status: domain::section_status(s, &home_page).into(),
            })
            .collect();
        let needed = usage(home_row);
        let home_status = domain::page_status(needed, &self.website, &fields);

        // «Каталог (хаб)».
        let hub_row = self.page(AuditCard::CatalogHub);
        let hub_fields = page_fields(hub_row);
        let hub_categories = self.categories(domain::SHOWCASE_IMAGE);
        let hub_cards = category_cards(&hub_categories);
        let refs = page_links(hub_row);
        let approved = page_approved(hub_row);
        let sources = self.sources();
        let hub_page = HubPage {
            fields: &hub_fields,
            categories: &hub_cards,
            links: HubLinks {
                refs: &refs,
                approved: approved.as_deref(),
            },
            sources: &sources,
        };
        let hub_needed = usage(hub_row);
        let hub_url = self
            .platform
            .fixed
            .get("catalog")
            .cloned()
            .unwrap_or_default();
        // CWV moved to Gate 2 and does not report here yet (docs «Hub page status»).
        let hub_status = domain::hub_page_status(hub_needed, &hub_url, &hub_page, false);
        let hub_reasons = page_reasons(
            hub_needed,
            &hub_url,
            HubSection::ALL.into_iter().map(|s| {
                let special = (s == HubSection::Showcase).then(|| {
                    if hub_categories.is_empty() {
                        return vec![footer::Reason::NoCategories];
                    }
                    hub_categories
                        .iter()
                        .flat_map(|c| {
                            let url = guru_domain::site_audit_categories::url_issue(&c.url)
                                != guru_domain::site_audit_categories::UrlIssue::None;
                            let text = c.description.trim().is_empty() || c.cta.trim().is_empty();
                            [
                                url.then(|| footer::Reason::ShowcaseUrl {
                                    name: c.name.clone(),
                                }),
                                text.then(|| footer::Reason::ShowcaseText {
                                    name: c.name.clone(),
                                }),
                            ]
                            .into_iter()
                            .flatten()
                        })
                        .collect()
                });
                (
                    footer_key(s),
                    matches!(
                        domain::hub_section_status(s, &hub_page),
                        guru_domain::gate0::BlockStatus::Ready
                            | guru_domain::gate0::BlockStatus::NotRequired
                    ),
                    missing(s.fields(), &hub_fields),
                    special,
                )
            }),
            &hub_fields,
            footer::SectionPage::Hub,
        );
        let hub_sections = HubSection::ALL
            .into_iter()
            .map(|s| HubSectionState {
                section: s,
                status: domain::hub_section_status(s, &hub_page).into(),
            })
            .collect();
        let hub_name = self.hub_name();
        // «Категории» and the links between pages («ссылаются: …»).
        let hub_origin = Origin {
            key: domain::HUB_KEY.to_owned(),
            name: hub_name.clone(),
            refs: refs.clone(),
        };
        let (category_audit, categories_status, origins) =
            self.categories_view(&sources, vec![hub_origin]);
        let category_pages: Vec<(Uuid, BlockStatus)> = category_audit
            .pages
            .iter()
            .filter_map(|p| p.category_id.map(|id| (id, p.page_status)))
            .collect();
        let links = refs
            .iter()
            .map(|key| {
                let source = sources.iter().find(|s| &s.key == key);
                HubLink {
                    key: key.clone(),
                    name: source.map(|s| s.name.clone()).unwrap_or_default(),
                    path: source.map(|s| s.path.clone()).unwrap_or_default(),
                    available: source.is_some(),
                    incoming: incoming(&origins, key),
                }
            })
            .collect();
        let hub = HubAudit {
            page_needed: hub_needed,
            page_status: hub_status.into(),
            url: hub_url,
            name: hub_name,
            sections: hub_sections,
            links,
            links_approved: !refs.is_empty() && approved.as_deref() == Some(&refs[..]),
            suggestions: domain::suggestions(&sources, &refs)
                .into_iter()
                .map(|s| s.key.clone())
                .collect(),
            incoming: incoming(&origins, domain::HUB_KEY),
            products_total: self.products.len() as u32,
            fields: hub_fields.clone(),
            categories: hub_categories.clone(),
            sources: sources.clone(),
        };

        // «Страница блога». Publications come with Gate 3 «Блог» (not ported): the feed is empty.
        let blog_row = self.page(AuditCard::Blog);
        let blog_fields = page_fields(blog_row);
        let blog_needed = usage(blog_row);
        let blog_url = self.platform.fixed.get("blog").cloned().unwrap_or_default();
        let blog_status =
            guru_domain::site_audit_blog::page_status(blog_needed, &blog_url, &blog_fields, &[]);
        let blog = BlogAudit {
            page_needed: blog_needed,
            page_status: blog_status.into(),
            url: blog_url,
            options: guru_domain::site_audit_blog::options(&blog_fields),
            sections: guru_domain::site_audit_blog::BlogSection::ALL
                .into_iter()
                .map(|s| BlogSectionState {
                    section: s,
                    status: guru_domain::site_audit_blog::section_status(s, &blog_fields, &[])
                        .into(),
                    off: guru_domain::site_audit_blog::section_off(s, &blog_fields),
                })
                .collect(),
            fields: blog_fields,
        };

        let (delivery, delivery_status) = self.delivery_view();
        let (cookie, cookie_status, _) = self.cookie_view();
        let (landing, landing_status) = self.landing_view();

        // Cards on the shared page model.
        let rules_in_offer = platform::legal_rows(&self.platform.legal, &self.platform.fixed)
            .iter()
            .any(|r| r.page == platform::LegalPage::UserAgreement && r.in_offer);
        let mut generic_status = HashMap::new();
        let pages: Vec<GenericPageAudit> = AuditCard::ALL
            .into_iter()
            .filter_map(|card| {
                let template = guru_domain::site_audit_generic::template(card)?;
                let row = self.page(card);
                let fields = page_fields(row);
                let needed = usage(row);
                let url = self
                    .platform
                    .fixed
                    .get(platform_key(card))
                    .cloned()
                    .unwrap_or_default();
                use guru_domain::site_audit_generic as generic;
                let status = domain::page_status(needed, &url, &fields);
                let legal = generic::legal(card);
                let state = |s: &generic::Section, page: bool| GenericSectionState {
                    key: s.key.to_owned(),
                    fields: s.fields.iter().map(|f| (*f).to_owned()).collect(),
                    status: if legal && page {
                        generic::legal_section_status(s, &fields)
                    } else {
                        generic::section_status(s, &fields)
                    }
                    .into(),
                    off: legal && page && generic::section_off(s, &fields),
                };
                let mut sections: Vec<GenericSectionState> = template
                    .iter()
                    // The offer carries the site rules only while they are placed in it.
                    .filter(|s| s.key != generic::OFFER_SITE_RULES || rules_in_offer)
                    .map(|s| state(s, true))
                    .chain(generic::SETTINGS_SECTIONS.iter().map(|s| state(s, false)))
                    .collect();
                if generic::final_cta(card) {
                    sections.push(GenericSectionState {
                        key: generic::FINAL_CTA.to_owned(),
                        fields: vec![generic::FINAL_CTA.to_owned()],
                        status: generic::cta_status(&fields).into(),
                        off: fields.get(generic::CTA_MODE).map(String::as_str)
                            == Some("not_needed"),
                    });
                }
                let notice = legal.then(|| {
                    let (rows, _) = self.legal_rules(card);
                    let rules: Vec<generic::Rule> = rows.iter().map(|r| rule(r.decision)).collect();
                    let decision = self.decisions.get(card.key()).copied();
                    let mut notice = self.notice(card);
                    let card_status = if card == AuditCard::LegalUserAgreement {
                        // «Реализовано» holds while the confirmed rule is unchanged.
                        let (row, key) = self.agreement();
                        let confirmed = decision == Some(Decision::Implemented)
                            && !key.is_empty()
                            && fields.get(generic::AGREEMENT_KEY) == Some(&key);
                        let s = generic::agreement_status(&row, confirmed);
                        if s == guru_domain::gate0::BlockStatus::NotRequired {
                            notice.status_label = Some(row.label);
                        }
                        s
                    } else {
                        generic::legal_card_status(
                            status,
                            decision,
                            &rules,
                            card != AuditCard::Contacts,
                        )
                    };
                    generic_status.insert(card, (card_status, true));
                    notice
                });
                generic_status.entry(card).or_insert((status, false));
                Some(GenericPageAudit {
                    card,
                    page_needed: needed,
                    page_status: status.into(),
                    url,
                    sections,
                    fields,
                    legal: notice,
                })
            })
            .collect();

        let statuses: Vec<(AuditCard, guru_domain::gate0::BlockStatus)> = AuditCard::ALL
            .into_iter()
            .map(|card| {
                // Cards not ported yet count by their decision only (docs «Interim»).
                let page = match card {
                    AuditCard::Home => home_status,
                    AuditCard::CatalogHub => hub_status,
                    AuditCard::Categories => categories_status,
                    AuditCard::Landing => landing_status,
                    AuditCard::Blog => blog_status,
                    // The delivery status already weighs its decision and rules.
                    AuditCard::Delivery => return (card, delivery_status),
                    // The banner follows its plan only (legacy `recalculateStatusForCard`).
                    AuditCard::Cookie => return (card, cookie_status),
                    AuditCard::Header => guru_domain::site_audit_chrome::header_status(
                        &category_pages.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
                        &page_fields(self.page(AuditCard::Header)),
                    ),
                    _ => match generic_status.get(&card) {
                        // A legal card's status already weighs its decision and rules.
                        Some((status, true)) => return (card, *status),
                        Some((status, false)) => *status,
                        None => guru_domain::gate0::BlockStatus::NotStarted,
                    },
                };
                (
                    card,
                    domain::card_status(page, self.decisions.get(card.key()).copied()),
                )
            })
            .collect();
        let summary = domain::summary(&statuses.iter().map(|(_, s)| *s).collect::<Vec<_>>());
        let header = self.header_view(&statuses, &category_pages);
        let category_reasons: HashMap<Uuid, Vec<footer::Reason>> = category_audit
            .pages
            .iter()
            .filter_map(|p| {
                let id = p.category_id?;
                let reasons = page_reasons(
                    p.page_needed,
                    &p.url,
                    p.sections.iter().map(|x| {
                        let special = (x.section
                            == guru_domain::site_audit_categories::CategorySection::Products)
                            .then(|| {
                                if p.products.is_empty() {
                                    return vec![footer::Reason::NoProducts];
                                }
                                p.products
                                    .iter()
                                    .flat_map(|product| {
                                        let name = product.name.clone();
                                        [
                                            product.description.trim().is_empty().then(|| {
                                                footer::Reason::ProductDescription {
                                                    name: name.clone(),
                                                }
                                            }),
                                            (product.url_issue
                                                != guru_domain::site_audit_categories::UrlIssue::None)
                                                .then(|| footer::Reason::ProductUrl {
                                                    name,
                                                    invalid: product.url_issue
                                                        == guru_domain::site_audit_categories::UrlIssue::Invalid,
                                                }),
                                        ]
                                        .into_iter()
                                        .flatten()
                                    })
                                    .collect()
                            });
                        (
                            footer_key(x.section),
                            matches!(x.status, BlockStatus::Ready | BlockStatus::NotRequired),
                            missing(x.section.fields(), &p.fields),
                            special,
                        )
                    }),
                    &p.fields,
                    footer::SectionPage::Category,
                );
                Some((id, reasons))
            })
            .collect();
        let footer = self.footer_view(
            &statuses,
            &header,
            &hub_reasons,
            &category_reasons,
            &delivery.assessment.message,
            &cookie,
        );
        let mut audit = SiteAudit {
            status: summary.status.into(),
            ready: summary.ready,
            included: summary.included,
            excluded: summary.excluded,
            cards: statuses
                .into_iter()
                .map(|(card, status)| SiteAuditCard {
                    card,
                    status: status.into(),
                    decision: self.decisions.get(card.key()).copied(),
                })
                .collect(),
            home: HomeAudit {
                page_needed: needed,
                page_status: home_status.into(),
                url: self.website.clone(),
                sections,
                categories,
                fields,
                cases,
            },
            hub,
            categories: category_audit,
            blog,
            delivery,
            cookie,
            header,
            footer,
            landing,
            products: self.product_pages_view(),
            product_card_products: self.product_card_products(),
            services: self.service_pages_view(),
            service_page_products: self.service_page_products(),
            product_card_decision: self
                .decisions
                .get(guru_domain::site_product_page::CardKind::ProductCard.key())
                .copied(),
            service_page_decision: self
                .decisions
                .get(guru_domain::site_product_page::CardKind::ServicePage.key())
                .copied(),
            cta_choices: domain::cta_choices(self.offers.iter().map(|o| {
                [
                    o.cta_primary.as_deref(),
                    o.cta_secondary.as_deref(),
                    o.cta_alternative.as_deref(),
                ]
            })),
            tilda: self.tilda_view(),
            semantics: Vec::new(),
            pages,
        };
        audit.semantics = self.semantics_view(&audit);
        audit
    }

    /// «Футер» (`guruSiteChromeFooterV499`).
    fn footer_view(
        &self,
        statuses: &[(AuditCard, guru_domain::gate0::BlockStatus)],
        header: &HeaderAudit,
        hub_reasons: &[footer::Reason],
        category_reasons: &HashMap<Uuid, Vec<footer::Reason>>,
        delivery_message: &guru_domain::site_audit_delivery::Message,
        cookie: &CookieAudit,
    ) -> FooterAudit {
        use guru_domain::gate0::BlockStatus as Status;
        let p = &self.platform;
        let rows = platform::legal_rows(&p.legal, &p.fixed);
        let fields = page_fields(self.page(AuditCard::Footer));
        let status_of = |card: AuditCard| {
            statuses
                .iter()
                .find(|(c, _)| *c == card)
                .map_or(Status::NotStarted, |(_, s)| *s)
        };
        let state = |card: AuditCard| footer::CardState {
            status: status_of(card),
            implemented: self.decisions.get(card.key()).copied() == Some(Decision::Implemented),
        };
        let back = |s: BlockStatus| match s {
            BlockStatus::NotStarted => Status::NotStarted,
            BlockStatus::InProgress => Status::InProgress,
            BlockStatus::Ready => Status::Ready,
            BlockStatus::Problem => Status::Problem,
            BlockStatus::NotRequired => Status::NotRequired,
        };
        // «Каталог» with its categories, «На заказ», «О нас», «Блог» from the header proposal.
        let mut navigation = vec![];
        for e in header
            .entries
            .iter()
            .filter(|e| ["catalog", "on_order", "about", "blog"].contains(&e.key.as_str()))
        {
            let mut item = footer::Item::new(footer::Group::Navigation, &e.key);
            item.name = e.name.clone();
            item.status = Some(back(e.status));
            item.url = e.url.clone();
            item.card = match e.key.as_str() {
                "catalog" => Some(AuditCard::CatalogHub),
                "about" => Some(AuditCard::About),
                "blog" => Some(AuditCard::Blog),
                _ => None,
            };
            navigation.push(item);
            for c in &e.children {
                let mut child = footer::Item::new(footer::Group::Navigation, &c.key);
                child.parent = Some(e.key.clone());
                child.name = Some(c.name.clone());
                child.status = Some(back(c.status));
                child.url = c.url.clone();
                child.card = Some(AuditCard::Categories);
                navigation.push(child);
            }
        }
        let contacts_fields = page_fields(self.page(AuditCard::Contacts));
        let contact = |k: &str| contacts_fields.get(k).cloned().unwrap_or_default();
        let contacts = footer::Contacts {
            legal: contact("contacts_legal"),
            address: contact("contacts_address"),
            phone: contact("contacts_phone"),
            email: contact("contacts_email"),
        }
        .clean();
        let open_questions: Vec<platform::Question> = platform::questions(&p.legal)
            .into_iter()
            .filter(|q| q.blocking && !q.filled)
            .map(|q| q.question)
            .collect();
        let privacy_ready = self
            .page(AuditCard::Privacy)
            .map(|_| {
                let f = page_fields(self.page(AuditCard::Privacy));
                let url = p.fixed.get("privacy").cloned().unwrap_or_default();
                domain::page_status(usage(self.page(AuditCard::Privacy)), &url, &f) == Status::Ready
            })
            .unwrap_or(false);
        let cookie_settings = cookie.config.as_ref().filter(|_| cookie.approved).map(|c| {
            (
                c.text.get("reopenLabel").cloned().unwrap_or_default(),
                status_of(AuditCard::Cookie),
            )
        });
        let year = {
            use chrono::Datelike;
            let moscow = chrono::FixedOffset::east_opt(3 * 3600).expect("valid offset");
            chrono::Utc::now().with_timezone(&moscow).year()
        };
        let company_details_url = p.fixed.get("company_details").cloned().unwrap_or_default();
        let contacts_url = p.fixed.get("contacts").cloned().unwrap_or_default();
        let input = footer::Input {
            navigation,
            rows: &rows,
            company_details_url: &company_details_url,
            contacts_url: &contacts_url,
            contacts: contacts.clone(),
            card: &state,
            privacy_ready,
            fields: &fields,
            open_questions: &open_questions,
            cookie_policy: cookie
                .documents
                .iter()
                .find(|d| d.kind == guru_domain::site_audit_cookie::DocumentKind::Cookie)
                .map(|d| d.url.clone()),
            cookie_settings,
            year,
        };
        let items = footer::items(&input);
        let checks = footer::checks(&items, &fields, &open_questions);
        let legal_status = footer::legal_status(&items).into();
        let unknown = |card: AuditCard| {
            legal_pages(card).iter().any(|lp| {
                rows.iter()
                    .any(|r| r.page == *lp && r.decision == platform::Decision::Unknown)
            })
        };
        let legal_cards = items
            .iter()
            .filter_map(|i| {
                let page = i.page?;
                (page != platform::LegalPage::CompanyDetails)
                    .then_some(())
                    .and(footer::legal_card(page))
                    .map(|card| FooterLegalCard { page, card })
            })
            .collect();
        let manual_statuses = [platform::LegalPage::Offer, platform::LegalPage::Returns]
            .into_iter()
            .filter(|page| {
                rows.iter()
                    .any(|r| r.page == *page && r.decision != platform::Decision::NotRequired)
            })
            .collect();
        let items = items
            .into_iter()
            .map(|i| {
                let reasons = if i.status == Some(Status::InProgress) {
                    match (i.key.as_str(), footer::category_id(&i.key)) {
                        ("catalog", _) => hub_reasons.to_vec(),
                        (_, Some(id)) => category_reasons.get(&id).cloned().unwrap_or_default(),
                        ("delivery", _) => vec![footer::Reason::Delivery {
                            message: delivery_message.clone(),
                        }],
                        ("legal:cookie_settings", _) => vec![footer::Reason::CookieSettings],
                        _ => footer::row_reasons(&i, i.card.is_some_and(unknown), &open_questions),
                    }
                } else {
                    vec![]
                };
                FooterItem {
                    group: i.group,
                    key: i.key,
                    parent: i.parent,
                    name: i.name,
                    page: i.page,
                    status: i.status.map(Into::into),
                    url: i.url,
                    show_url: i.show_url,
                    note: i.note,
                    optional: i.optional,
                    missing_data: i.missing_data,
                    copy_text: i.copy_text,
                    card: i.card,
                    reasons,
                }
            })
            .collect();
        FooterAudit {
            fields,
            items,
            checks,
            legal_status,
            contacts_legal: contacts.legal,
            contacts_address: contacts.address,
            contacts_email: contacts.email,
            legal_cards,
            manual_statuses,
            question_open: !open_questions.is_empty(),
        }
    }

    /// «Предложение для этого проекта» of «Хедер» (`guruSiteChromeProposalV499`).
    fn header_view(
        &self,
        statuses: &[(AuditCard, guru_domain::gate0::BlockStatus)],
        category_pages: &[(Uuid, BlockStatus)],
    ) -> HeaderAudit {
        use guru_domain::site_audit_chrome as chrome;
        let status = |card: AuditCard| {
            statuses
                .iter()
                .find(|(c, _)| *c == card)
                .map_or(BlockStatus::NotStarted, |(_, s)| (*s).into())
        };
        let url = |key: &str| match key {
            "home" => self.website.clone(),
            _ => self.platform.fixed.get(key).cloned().unwrap_or_default(),
        };
        let entry = |key: &str, card: Option<AuditCard>, url_key: &str| HeaderEntry {
            key: key.to_owned(),
            name: None,
            status: card.map_or(BlockStatus::NotStarted, status),
            url: url(url_key),
            children: vec![],
        };
        let mut catalog = entry("catalog", Some(AuditCard::CatalogHub), "catalog");
        catalog.name = Some(self.hub_name());
        catalog.children = category_pages
            .iter()
            .map(|(id, page_status)| HeaderChild {
                key: format!("{}{id}", chrome::CATEGORY_PREFIX),
                name: self
                    .categories
                    .iter()
                    .find(|c| c.id == *id)
                    .map(|c| c.name.clone())
                    .unwrap_or_default(),
                status: *page_status,
                url: self
                    .platform
                    .categories
                    .get(id)
                    .cloned()
                    .unwrap_or_default(),
            })
            .collect();
        HeaderAudit {
            fields: page_fields(self.page(AuditCard::Header)),
            entries: vec![
                entry("logo", Some(AuditCard::Home), "home"),
                catalog,
                // «На заказ» comes from an on-order category of «Платформа» (not ported).
                entry("on_order", None, ""),
                entry("about", Some(AuditCard::About), "about"),
                entry("blog", Some(AuditCard::Blog), "blog"),
                entry("delivery", Some(AuditCard::Delivery), "delivery"),
                entry("contacts", Some(AuditCard::Contacts), "contacts"),
            ],
        }
    }

    /// The banner view, its card status and the key «Согласовать требования» stores.
    fn cookie_view(&self) -> (CookieAudit, guru_domain::gate0::BlockStatus, String) {
        use guru_domain::site_audit_cookie as c;
        let fields = page_fields(self.page(AuditCard::Cookie));
        let p = &self.platform;
        let rows = platform::legal_rows(&p.legal, &p.fixed);
        let row = |page| rows.iter().find(|r| r.page == page);
        let rule = row(platform::LegalPage::CookieBanner)
            .map_or(platform::Decision::Unknown, |r| r.decision);
        let privacy = row(platform::LegalPage::Privacy);
        let privacy_url = p.fixed.get("privacy").cloned().unwrap_or_default();
        let cookie_pages: Vec<String> = p
            .pages
            .iter()
            .filter(|x| c::cookie_policy_name(&x.name))
            .map(|x| x.url.clone())
            .collect();
        let documents = c::documents(&privacy_url, &cookie_pages);
        let platform_home = p.fixed.get("home").cloned();
        let home = match &platform_home {
            Some(h) => c::safe_url(h).unwrap_or_default(),
            None => c::safe_url(&self.website).unwrap_or_default(),
        };
        let questions = platform::questions(&p.legal);
        let open: Vec<platform::Question> = questions
            .iter()
            .filter(|q| !q.filled)
            .map(|q| q.question)
            .collect();
        let plan = c::plan(&c::Context {
            rule,
            privacy: privacy.map_or(platform::Decision::Unknown, |r| r.decision),
            privacy_url: &privacy_url,
            open_answers: &open,
            documents: documents.clone(),
            home: &home,
            fields: &fields,
        });
        let key = |v: serde_json::Value| match v {
            serde_json::Value::String(s) => s,
            other => other.to_string(),
        };
        let answers = c::ANSWERS
            .iter()
            .filter(|q| questions.iter().any(|x| x.question == **q))
            .map(|q| CookieAnswer {
                question: *q,
                value: match q {
                    platform::Question::ProcessesPersonalData => {
                        p.legal.processes_personal_data.map(|b| b.to_string())
                    }
                    platform::Question::DataBasis => p
                        .legal
                        .data_basis
                        .and_then(|b| serde_json::to_value(b).ok())
                        .map(key),
                    _ => p.legal.tracking_consent.map(|b| b.to_string()),
                },
            })
            .collect();
        let view = CookieAudit {
            mode: plan.mode,
            auto_mode: plan.auto_mode,
            zone: plan.zone,
            zone_auto: plan.zone_auto,
            requires_consent: plan.requires_consent,
            none_allowed: rule != platform::Decision::Required,
            needs_policy_link: plan.needs_policy_link,
            tilda: plan.tilda,
            config: plan.config,
            approved: plan.approved,
            message: plan.message,
            documents,
            home_from_platform: platform_home.is_some_and(|h| !h.trim().is_empty())
                && !home.is_empty(),
            home,
            answers,
            fields,
        };
        (view, plan.status, plan.key)
    }

    fn notice(&self, card: AuditCard) -> LegalNotice {
        let (rows, question_open) = self.legal_rules(card);
        let rules: Vec<_> = rows.iter().map(|r| rule(r.decision)).collect();
        LegalNotice {
            rules: rows
                .iter()
                .map(|r| LegalNoticeRule {
                    page: r.page,
                    label: r.label,
                })
                .collect(),
            question_open,
            exclusion_locked: guru_domain::site_audit_generic::exclusion_locked(&rules),
            needs_review: card != AuditCard::LegalUserAgreement
                && rules.contains(&guru_domain::site_audit_generic::Rule::Unknown),
            status_label: None,
            in_offer: card == AuditCard::LegalUserAgreement && rows.iter().any(|r| r.in_offer),
        }
    }

    /// The Gate 0 row of the site rules and the key «Реализовано» is confirmed against.
    fn agreement(&self) -> (platform::LegalRow, String) {
        let p = &self.platform;
        let row = platform::legal_rows(&p.legal, &p.fixed)
            .into_iter()
            .find(|r| r.page == platform::LegalPage::UserAgreement)
            .expect("legal_rows has every page");
        let functions = serde_json::to_value(p.legal.site_functions)
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default();
        let key = guru_domain::site_audit_generic::agreement_key(&functions, &row);
        (row, key)
    }

    /// «Доставка / гарантии · Компания».
    fn delivery_view(&self) -> (DeliveryAudit, guru_domain::gate0::BlockStatus) {
        use guru_domain::site_audit_delivery as d;
        use guru_domain::site_audit_generic as generic;
        let fields = page_fields(self.page(AuditCard::Delivery));
        let p = &self.platform;
        let rows = platform::legal_rows(&p.legal, &p.fixed);
        let applicability = d::Applicability {
            rows: &rows,
            services_sale: p.legal.sale_type == Some(platform::SaleType::Services),
        };
        let decision = self.decisions.get(AuditCard::Delivery.key()).copied();
        let a = d::assess(&fields, &applicability, decision);
        let link = |key: &str| p.fixed.get(key).filter(|u| d::valid_url(u)).cloned();
        let contacts = page_fields(self.page(AuditCard::Contacts));
        let mut sections: Vec<GenericSectionState> = d::SECTIONS
            .iter()
            .map(|s| {
                let active = applicability.active(s);
                GenericSectionState {
                    key: s.key.to_owned(),
                    fields: s.fields.iter().map(|f| (*f).to_owned()).collect(),
                    status: d::section_status(s, &fields, active).into(),
                    off: !active,
                }
            })
            .collect();
        sections.extend(
            generic::SETTINGS_SECTIONS
                .iter()
                .map(|s| GenericSectionState {
                    key: s.key.to_owned(),
                    fields: s.fields.iter().map(|f| (*f).to_owned()).collect(),
                    status: generic::section_status(s, &fields).into(),
                    off: false,
                }),
        );
        let view = DeliveryAudit {
            url: p.fixed.get("delivery").cloned().unwrap_or_default(),
            sections,
            assessment: DeliveryAssessment {
                confirm: a.status == guru_domain::gate0::BlockStatus::InProgress
                    && a.target.is_none(),
                message: a.message,
                done: a.done as u32,
                total: a.total as u32,
                target: a.target,
            },
            legal: self.notice(AuditCard::Delivery),
            contacts: [
                "contacts_phone",
                "contacts_messengers",
                "contacts_email",
                "contacts_address",
                "contacts_legal",
            ]
            .iter()
            .filter_map(|k| contacts.get(*k).filter(|v| !v.trim().is_empty()).cloned())
            .collect(),
            contacts_url: link("contacts"),
            documents: [
                platform::LegalPage::CompanyDetails,
                platform::LegalPage::Offer,
                platform::LegalPage::Returns,
                platform::LegalPage::Privacy,
            ]
            .into_iter()
            .filter_map(|page| link(page.key()).map(|url| DeliveryDocument { page, url }))
            .collect(),
            fields,
        };
        (view, a.status)
    }
}

fn usage(row: Option<&PageRow>) -> PageNeeded {
    row.map(|r| PageNeeded::from_key(&r.page_needed))
        .unwrap_or_default()
}

fn category_cards(categories: &[HomeCategory]) -> Vec<CategoryCard<'_>> {
    categories
        .iter()
        .map(|c| CategoryCard {
            url: &c.url,
            description: &c.description,
            cta: &c.cta,
            stored_cta: &c.stored_cta,
            image: &c.image,
        })
        .collect()
}

pub(crate) async fn build(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<SiteAudit> {
    Ok(Loaded::load(state, user, pid).await?.view())
}

fn too_long(field: &'static str, value: &str) -> ApiResult<()> {
    if value.chars().count() > domain::MAX_TEXT {
        return Err(ApiError::validation(
            field,
            format!("Не длиннее {} символов.", domain::MAX_TEXT),
        ));
    }
    Ok(())
}

/// [`too_long`] for a page field, whose cap depends on the field.
fn field_too_long(key: &str, value: &str) -> ApiResult<()> {
    let max = domain::max_chars(key);
    if value.chars().count() > max {
        return Err(ApiError::validation(
            "value",
            format!("Не длиннее {max} символов."),
        ));
    }
    Ok(())
}

fn found(ok: bool) -> ApiResult<()> {
    if ok { Ok(()) } else { Err(ApiError::NotFound) }
}

/// Cards whose page model is ported.
fn with_page(card: AuditCard) -> ApiResult<()> {
    if matches!(
        card,
        AuditCard::Home | AuditCard::CatalogHub | AuditCard::Blog
    ) || guru_domain::site_audit_generic::template(card).is_some()
    {
        Ok(())
    } else {
        Err(ApiError::validation(
            "card",
            "Страница этой карточки пока не поддерживается.",
        ))
    }
}

fn hub_only(card: AuditCard) -> ApiResult<()> {
    if card == AuditCard::CatalogHub {
        Ok(())
    } else {
        Err(ApiError::validation(
            "card",
            "Перелинковка этой карточки пока не поддерживается.",
        ))
    }
}

fn home_only(card: AuditCard) -> ApiResult<()> {
    if card == AuditCard::Home {
        Ok(())
    } else {
        Err(ApiError::validation(
            "card",
            "Страница этой карточки пока не поддерживается.",
        ))
    }
}

#[utoipa::path(get, path = "/api/projects/{id}/site-audit", tag = "analytics", params(("id" = Uuid, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_site_audit(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SiteAuditDecisionInput {
    /// `null` clears «Реализовано» / «Не учитывать».
    pub decision: Option<Decision>,
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/cards/{card}/decision", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path)), request_body = SiteAuditDecisionInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_site_audit_decision(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card)): Path<(Uuid, AuditCard)>,
    Json(input): Json<SiteAuditDecisionInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if input.decision == Some(Decision::Excluded) {
        let loaded = Loaded::load(&state, &user, id).await?;
        let (rows, _) = loaded.legal_rules(card);
        let rules: Vec<_> = rows.iter().map(|r| rule(r.decision)).collect();
        if guru_domain::site_audit_generic::exclusion_locked(&rules) {
            return Err(ApiError::validation(
                "decision",
                "Страница обязательна или требует уточнения в Gate 0.",
            ));
        }
    }
    let decision = input.decision.map(Decision::key);
    if card == AuditCard::CatalogHub && input.decision == Some(Decision::Implemented) {
        if !published::confirm_catalog(&state, &user, id).await? {
            return Err(ApiError::Busy(
                "Страница изменилась. Обновите её и подтвердите заново.",
            ));
        }
    } else {
        found(
            guru_db::site_audit::set_decision(&state.pool, user.id, id, card.key(), decision)
                .await?,
        )?;
    }
    if card == AuditCard::LegalUserAgreement && input.decision == Some(Decision::Implemented) {
        // Remember the rule «Реализовано» confirms (`siteAuditAgreementKey`).
        let (_, key) = Loaded::load(&state, &user, id).await?.agreement();
        found(
            guru_db::site_audit::set_field(
                &state.pool,
                user.id,
                id,
                card.key(),
                guru_domain::site_audit_generic::AGREEMENT_KEY,
                &key,
            )
            .await?,
        )?;
    }
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SiteAuditNeededInput {
    pub page_needed: PageNeeded,
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/cards/{card}/page-needed", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path)), request_body = SiteAuditNeededInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_site_audit_page_needed(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card)): Path<(Uuid, AuditCard)>,
    Json(input): Json<SiteAuditNeededInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    with_page(card)?;
    found(
        guru_db::site_audit::set_needed(
            &state.pool,
            user.id,
            id,
            card.key(),
            input.page_needed.key(),
        )
        .await?,
    )?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SiteAuditFieldInput {
    pub key: String,
    pub value: String,
}

#[utoipa::path(patch, path = "/api/projects/{id}/site-audit/cards/{card}/fields", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path)), request_body = SiteAuditFieldInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_site_audit_field(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card)): Path<(Uuid, AuditCard)>,
    Json(input): Json<SiteAuditFieldInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if !domain::valid_key(card, &input.key) {
        return Err(ApiError::validation("key", "Неизвестное поле страницы."));
    }
    field_too_long(&input.key, &input.value)?;
    if input.key == "trust_has_reviews" && !["", "yes", "no"].contains(&input.value.as_str()) {
        return Err(ApiError::validation(
            "value",
            "Выберите «Да», «Нет» или «Не указано».",
        ));
    }
    if card == AuditCard::Blog {
        guru_domain::site_audit_blog::check_value(&input.key, &input.value)
            .map_err(|m| ApiError::validation("value", m))?;
    }
    if (card == AuditCard::Cookie
        && !guru_domain::site_audit_cookie::check_value(&input.key, &input.value))
        || (card == AuditCard::Header
            && !guru_domain::site_audit_chrome::check_value(&input.key, &input.value))
        || (card == AuditCard::Footer
            && !guru_domain::site_audit_footer::check_value(&input.key, &input.value))
    {
        return Err(ApiError::validation("value", "Недопустимое значение."));
    }
    if guru_domain::site_audit_generic::template(card).is_some() {
        guru_domain::site_audit_generic::check_value(&input.key, &input.value)
            .map_err(|m| ApiError::validation("value", m))?;
    }
    if let Some(field) = input
        .key
        .strip_suffix(guru_domain::site_audit_generic::FLAG)
    {
        let loaded = Loaded::load(&state, &user, id).await?;
        let fields = page_fields(loaded.page(card));
        for (key, value) in
            guru_domain::site_audit_generic::flag_change(&fields, field, &input.value)
        {
            found(
                guru_db::site_audit::set_field(&state.pool, user.id, id, card.key(), &key, &value)
                    .await?,
            )?;
        }
        return Ok(Json(build(&state, &user, id).await?));
    }
    found(
        guru_db::site_audit::set_field(
            &state.pool,
            user.id,
            id,
            card.key(),
            &input.key,
            &input.value,
        )
        .await?,
    )?;
    Ok(Json(build(&state, &user, id).await?))
}

async fn load_cases(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    card: AuditCard,
) -> ApiResult<Vec<Case>> {
    let pages = guru_db::site_audit::pages(&state.pool, user.id, pid).await?;
    Ok(page_cases(pages.iter().find(|p| p.card == card.key())))
}

async fn save_cases(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    card: AuditCard,
    cases: &[Case],
) -> ApiResult<()> {
    let value = serde_json::to_value(cases).map_err(|e| ApiError::Internal(e.to_string()))?;
    found(guru_db::site_audit::set_cases(&state.pool, user.id, pid, card.key(), value).await?)
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/cards/{card}/cases", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn add_site_audit_case(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card)): Path<(Uuid, AuditCard)>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    home_only(card)?;
    let mut cases = load_cases(&state, &user, id, card).await?;
    if cases.len() >= domain::MAX_CASES {
        return Err(ApiError::validation(
            "cases",
            format!("Не больше {} кейсов.", domain::MAX_CASES),
        ));
    }
    cases.push(Case {
        id: guru_db::new_id(),
        ..Default::default()
    });
    save_cases(&state, &user, id, card, &cases).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SiteAuditCaseInput {
    pub field: CaseField,
    pub value: String,
}

#[utoipa::path(patch, path = "/api/projects/{id}/site-audit/cards/{card}/cases/{case_id}", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path), ("case_id" = Uuid, Path)), request_body = SiteAuditCaseInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn update_site_audit_case(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card, case_id)): Path<(Uuid, AuditCard, Uuid)>,
    Json(input): Json<SiteAuditCaseInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    home_only(card)?;
    too_long("value", &input.value)?;
    let mut cases = load_cases(&state, &user, id, card).await?;
    cases
        .iter_mut()
        .find(|c| c.id == case_id)
        .ok_or(ApiError::NotFound)?
        .set(input.field, input.value);
    save_cases(&state, &user, id, card, &cases).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/cards/{card}/cases/{case_id}/remove", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path), ("case_id" = Uuid, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn remove_site_audit_case(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card, case_id)): Path<(Uuid, AuditCard, Uuid)>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    home_only(card)?;
    let mut cases = load_cases(&state, &user, id, card).await?;
    let before = cases.len();
    cases.retain(|c| c.id != case_id);
    found(cases.len() < before)?;
    save_cases(&state, &user, id, card, &cases).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CategoryDescriptionInput {
    pub value: String,
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/categories/{category_id}/description", tag = "analytics",
    params(("id" = Uuid, Path), ("category_id" = Uuid, Path)), request_body = CategoryDescriptionInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_site_audit_category_description(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, category_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<CategoryDescriptionInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    too_long("value", &input.value)?;
    found(
        guru_db::catalog::set_category_description(
            &state.pool,
            user.id,
            id,
            category_id,
            &input.value,
        )
        .await?,
    )?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MoveDirection {
    Up,
    Down,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CategoryMoveInput {
    pub direction: MoveDirection,
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/categories/{category_id}/move", tag = "analytics",
    params(("id" = Uuid, Path), ("category_id" = Uuid, Path)), request_body = CategoryMoveInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn move_site_audit_category(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, category_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<CategoryMoveInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let up = matches!(input.direction, MoveDirection::Up);
    // At the edge nothing moves; an unknown category is a 404.
    let moved = guru_db::catalog::move_category(&state.pool, user.id, id, category_id, up).await?;
    if !moved
        && !guru_db::catalog::list_categories(&state.pool, user.id, id)
            .await?
            .iter()
            .any(|c| c.id == category_id)
    {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id).await?))
}

/// Max chosen pages of «Пагинация + перелинковка».
const MAX_LINKS: usize = 50;

#[derive(Debug, Deserialize, ToSchema)]
pub struct SiteAuditLinksInput {
    /// Page keys in order (`LinkSource.key`).
    pub links: Vec<String>,
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/cards/{card}/links", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path)), request_body = SiteAuditLinksInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_site_audit_links(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card)): Path<(Uuid, AuditCard)>,
    Json(input): Json<SiteAuditLinksInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    hub_only(card)?;
    let loaded = Loaded::load(&state, &user, id).await?;
    let sources = loaded.sources();
    // Pages already chosen stay valid even after they were removed from «Платформа».
    let kept = page_links(loaded.page(card));
    let mut seen = std::collections::HashSet::new();
    for key in &input.links {
        let known = sources.iter().any(|s| &s.key == key) || kept.contains(key);
        if !known || key == domain::HUB_KEY || !seen.insert(key) {
            return Err(ApiError::validation("links", "Выберите страницу проекта."));
        }
    }
    if input.links.len() > MAX_LINKS {
        return Err(ApiError::validation(
            "links",
            format!("Не больше {MAX_LINKS} страниц."),
        ));
    }
    let value =
        serde_json::to_value(&input.links).map_err(|e| ApiError::Internal(e.to_string()))?;
    found(guru_db::site_audit::set_links(&state.pool, user.id, id, card.key(), value).await?)?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/cards/{card}/links/approve", tag = "analytics",
    params(("id" = Uuid, Path), ("card" = AuditCard, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn approve_site_audit_links(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, card)): Path<(Uuid, AuditCard)>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    hub_only(card)?;
    let loaded = Loaded::load(&state, &user, id).await?;
    let sources = loaded.sources();
    let refs = page_links(loaded.page(card));
    if refs.is_empty() {
        return Err(ApiError::validation(
            "links",
            "Добавьте страницу в перелинковку.",
        ));
    }
    let valid = refs
        .iter()
        .all(|k| sources.iter().any(|s| &s.key == k && !s.path.is_empty()));
    if !valid {
        return Err(ApiError::validation(
            "links",
            "Укажите URL для всех выбранных страниц",
        ));
    }
    found(guru_db::site_audit::approve_links(&state.pool, user.id, id, card.key()).await?)?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/cookie/approve", tag = "analytics",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
/// «Согласовать требования»: stores the key of the current banner settings.
pub async fn approve_site_audit_cookie(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<SiteAudit>> {
    use guru_domain::site_audit_cookie as c;
    require_project(&state, &user, id).await?;
    let loaded = Loaded::load(&state, &user, id).await?;
    let (view, _, key) = loaded.cookie_view();
    if !matches!(view.message, c::Message::Approve | c::Message::Changed) {
        return Err(ApiError::validation(
            "cookie",
            "Сначала заполните настройки баннера.",
        ));
    }
    found(
        guru_db::site_audit::set_field(
            &state.pool,
            user.id,
            id,
            AuditCard::Cookie.key(),
            c::APPROVAL,
            &key,
        )
        .await?,
    )?;
    Ok(Json(build(&state, &user, id).await?))
}

use guru_domain::site_audit_footer as footer;

/// The serde key of a section enum.
fn footer_key<T: Serialize>(v: T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Fields of a section without a value.
fn missing(keys: &[&str], fields: &BTreeMap<String, String>) -> Vec<String> {
    keys.iter()
        .filter(|k| fields.get(**k).is_none_or(|v| v.trim().is_empty()))
        .map(|k| (*k).to_owned())
        .collect()
}

/// Why a catalog page is not ready (`guruCatalogAuditPageStatusV493` reasons): page usage, URL, then
/// each section that is not ready, with the showcase, products and trust reasons of legacy. «Заголовок и
/// описание страницы» is not listed (as in legacy) and CWV is not ported.
fn page_reasons(
    needed: PageNeeded,
    url: &str,
    // (section, done, empty fields, section-specific reasons)
    sections: impl Iterator<Item = (String, bool, Vec<String>, Option<Vec<footer::Reason>>)>,
    fields: &BTreeMap<String, String>,
    page: footer::SectionPage,
) -> Vec<footer::Reason> {
    if needed == PageNeeded::Undecided {
        return vec![footer::Reason::PageNeeded];
    }
    let mut reasons = vec![];
    if url.trim().is_empty() {
        reasons.push(footer::Reason::PageUrl);
    }
    for (section, done, mut missing, special) in sections {
        if done || section == "page_heading" {
            continue;
        }
        if let Some(special) = special {
            reasons.extend(special);
            continue;
        }
        if section == "trust" {
            // «Укажите, есть ли отзывы» first, then «Добавьте отзыв или кейс».
            missing = vec![
                if fields.get("trust_has_reviews").map(String::as_str) == Some("yes") {
                    "trust_reference".to_owned()
                } else {
                    "trust_has_reviews".to_owned()
                },
            ];
        }
        reasons.push(footer::Reason::Section {
            page,
            section,
            missing,
        });
    }
    reasons
}

//! Gate 0 «Текущее состояние маркетинговой системы · Компания» → «Платформа»: site pages, their URLs and the
//! legally required pages (docs/domain/01-gates-0-2.md).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::text::{self, TextError, URL_MAX_CHARS};

pub const NAME_MAX_CHARS: usize = 200;
pub const MAX_PAGES: usize = 50;
pub const DEFAULT_HUB_NAME: &str = "Каталог (Хаб)";

/// Keys of the fixed pages whose URL is stored here (the home page URL is the passport website).
pub const FIXED_KEYS: [&str; 14] = [
    "catalog",
    "contacts",
    "about",
    "blog",
    "not_found",
    "thank_you",
    "company_details",
    "privacy",
    "data_consent",
    "offer",
    "user_agreement",
    "returns",
    "delivery",
    "payment",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PageGroup {
    /// «Коммерческие страницы».
    Commercial,
    /// «Страницы, усиливающие конверсию».
    Conversion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PageType {
    Category,
    Product,
    #[default]
    Landing,
    Other,
}

/// A page added by hand («+ Добавить страницу»).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CustomPage {
    pub id: Uuid,
    #[serde(default)]
    pub name: String,
    pub group: PageGroup,
    #[serde(default)]
    pub page_type: PageType,
    /// For a «Товар» page: its category.
    #[serde(default)]
    pub category_id: Option<Uuid>,
    #[serde(default)]
    pub url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DataBasis {
    Consent,
    Contract,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Audience {
    B2c,
    B2b,
    Mixed,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SaleType {
    ShippedGoods,
    Goods,
    Services,
    ShippedGoodsServices,
    GoodsServices,
}

impl SaleType {
    pub(crate) fn services(self) -> bool {
        matches!(
            self,
            SaleType::Services | SaleType::ShippedGoodsServices | SaleType::GoodsServices
        )
    }
    pub(crate) fn goods(self) -> bool {
        self != SaleType::Services
    }
    fn shipped(self) -> bool {
        matches!(
            self,
            SaleType::ShippedGoods | SaleType::ShippedGoodsServices
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContractKind {
    Public,
    Individual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SiteFunctions {
    Informational,
    OwnShop,
    Service,
    Ugc,
    Aggregator,
    ConsumerAggregator,
    DigitalPlatform,
    SocialNetwork,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RulesPlacement {
    Offer,
    Page,
}

/// Answers to «Условия проекта» (empty = «Уточнить»).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct LegalAnswers {
    #[serde(default)]
    pub processes_personal_data: Option<bool>,
    #[serde(default)]
    pub data_basis: Option<DataBasis>,
    #[serde(default)]
    pub tracking_consent: Option<bool>,
    #[serde(default)]
    pub audience: Option<Audience>,
    #[serde(default)]
    pub sale_type: Option<SaleType>,
    #[serde(default)]
    pub distance_goods: Option<bool>,
    #[serde(default)]
    pub contract: Option<ContractKind>,
    #[serde(default)]
    pub site_functions: Option<SiteFunctions>,
    #[serde(default)]
    pub site_rules_placement: Option<RulesPlacement>,
}

/// The stored «Платформа».
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Platform {
    /// Name of the catalog hub page; `None` → «Каталог (Хаб)».
    #[serde(default)]
    pub hub_name: Option<String>,
    /// URL by fixed page key. A present empty value means «cleared» (no fallback).
    #[serde(default)]
    pub fixed: BTreeMap<String, String>,
    #[serde(default)]
    pub categories: BTreeMap<Uuid, String>,
    #[serde(default)]
    pub products: BTreeMap<Uuid, String>,
    #[serde(default)]
    pub pages: Vec<CustomPage>,
    #[serde(default)]
    pub legal: LegalAnswers,
    /// Hand-chosen «Интент» by page key (`crate::intent::valid_key`).
    #[serde(default)]
    pub intents: BTreeMap<String, crate::intent::ManualIntent>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PlatformError {
    #[error("{field}: {error}")]
    Text {
        field: &'static str,
        error: TextError,
    },
    #[error("unknown page key {0}")]
    UnknownKey(String),
    #[error("too many pages")]
    TooManyPages,
}

fn url(field: &'static str, v: &str) -> Result<String, PlatformError> {
    Ok(text::optional_text(Some(v), URL_MAX_CHARS)
        .map_err(|error| PlatformError::Text { field, error })?
        .unwrap_or_default())
}

/// Trim names and URLs (an emptied URL stays as an empty value); fixed keys must be known.
pub fn validate(p: Platform) -> Result<Platform, PlatformError> {
    if p.pages.len() > MAX_PAGES {
        return Err(PlatformError::TooManyPages);
    }
    let hub_name = text::optional_text(p.hub_name.as_deref(), NAME_MAX_CHARS).map_err(|error| {
        PlatformError::Text {
            field: "hub_name",
            error,
        }
    })?;
    let mut fixed = BTreeMap::new();
    for (k, v) in p.fixed {
        if !FIXED_KEYS.contains(&k.as_str()) {
            return Err(PlatformError::UnknownKey(k));
        }
        fixed.insert(k, url("url", &v)?);
    }
    let map = |m: BTreeMap<Uuid, String>| -> Result<BTreeMap<Uuid, String>, PlatformError> {
        m.into_iter()
            .map(|(k, v)| Ok((k, url("url", &v)?)))
            .collect()
    };
    let pages = p
        .pages
        .into_iter()
        .map(|page| {
            Ok(CustomPage {
                name: text::optional_text(Some(&page.name), NAME_MAX_CHARS)
                    .map_err(|error| PlatformError::Text {
                        field: "name",
                        error,
                    })?
                    .unwrap_or_default(),
                url: url("url", &page.url)?,
                page_type: if page.group == PageGroup::Conversion {
                    PageType::Landing
                } else {
                    page.page_type
                },
                category_id: if page.group == PageGroup::Commercial
                    && page.page_type == PageType::Product
                {
                    page.category_id
                } else {
                    None
                },
                ..page
            })
        })
        .collect::<Result<_, PlatformError>>()?;
    Ok(Platform {
        hub_name,
        fixed,
        categories: map(p.categories)?,
        products: map(p.products)?,
        pages,
        legal: p.legal,
        intents: p
            .intents
            .into_iter()
            .map(|(k, m)| {
                if crate::intent::valid_key(&k) {
                    Ok((k, crate::intent::clean(m)))
                } else {
                    Err(PlatformError::UnknownKey(k))
                }
            })
            .collect::<Result<_, PlatformError>>()?,
    })
}

// ---- «Юридически обязательные страницы» ----

/// Whether the answers make a legal page necessary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = LegalDecision)]
pub enum Decision {
    Required,
    Recommended,
    NotRequired,
    Unknown,
}

fn site_decision(a: &LegalAnswers) -> Decision {
    use SiteFunctions::*;
    match a.site_functions {
        Some(Informational | OwnShop) => Decision::NotRequired,
        Some(Service | Ugc | ConsumerAggregator) => Decision::Recommended,
        Some(DigitalPlatform | SocialNetwork | Both) => Decision::Required,
        Some(Aggregator) | None => Decision::Unknown,
    }
}

fn b2c(a: &LegalAnswers) -> Option<bool> {
    a.audience
        .map(|x| matches!(x, Audience::B2c | Audience::Mixed))
}

pub(crate) fn distance_retail(a: &LegalAnswers) -> bool {
    b2c(a) == Some(true)
        && a.distance_goods == Some(true)
        && a.sale_type.is_some_and(|s| s != SaleType::Services)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Question {
    ProcessesPersonalData,
    DataBasis,
    TrackingConsent,
    Audience,
    SaleType,
    DistanceGoods,
    Contract,
    SiteFunctions,
    SiteRulesPlacement,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestionState {
    pub question: Question,
    pub filled: bool,
    /// Unanswered blocking questions keep the block from «Готово».
    pub blocking: bool,
}

/// The questions shown for these answers, in order.
pub fn questions(a: &LegalAnswers) -> Vec<QuestionState> {
    let sells = a.audience.is_some_and(|x| x != Audience::None);
    let decision = site_decision(a);
    let all = [
        (
            Question::ProcessesPersonalData,
            true,
            a.processes_personal_data.is_some(),
            true,
        ),
        (
            Question::DataBasis,
            a.processes_personal_data == Some(true),
            a.data_basis.is_some(),
            true,
        ),
        (
            Question::TrackingConsent,
            a.processes_personal_data == Some(true) && a.data_basis == Some(DataBasis::Consent),
            a.tracking_consent.is_some(),
            true,
        ),
        (Question::Audience, true, a.audience.is_some(), true),
        (Question::SaleType, sells, a.sale_type.is_some(), true),
        (
            Question::DistanceGoods,
            b2c(a) == Some(true) && a.sale_type.is_some_and(|s| s != SaleType::Services),
            a.distance_goods.is_some(),
            true,
        ),
        (
            Question::Contract,
            sells && !distance_retail(a),
            a.contract.is_some(),
            true,
        ),
        (
            Question::SiteFunctions,
            true,
            a.site_functions.is_some(),
            false,
        ),
        (
            Question::SiteRulesPlacement,
            matches!(decision, Decision::Recommended | Decision::Required),
            a.site_rules_placement.is_some(),
            decision == Decision::Required,
        ),
    ];
    all.into_iter()
        .filter(|(_, shown, _, _)| *shown)
        .map(|(question, _, filled, blocking)| QuestionState {
            question,
            filled,
            blocking,
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LegalPage {
    CompanyDetails,
    Privacy,
    DataConsent,
    CookieBanner,
    Offer,
    UserAgreement,
    Returns,
    Delivery,
    Payment,
}

impl LegalPage {
    pub const ALL: [LegalPage; 9] = [
        LegalPage::CompanyDetails,
        LegalPage::Privacy,
        LegalPage::DataConsent,
        LegalPage::CookieBanner,
        LegalPage::Offer,
        LegalPage::UserAgreement,
        LegalPage::Returns,
        LegalPage::Delivery,
        LegalPage::Payment,
    ];

    pub fn key(self) -> &'static str {
        match self {
            LegalPage::CompanyDetails => "company_details",
            LegalPage::Privacy => "privacy",
            LegalPage::DataConsent => "data_consent",
            LegalPage::CookieBanner => "cookie_banner",
            LegalPage::Offer => "offer",
            LegalPage::UserAgreement => "user_agreement",
            LegalPage::Returns => "returns",
            LegalPage::Delivery => "delivery",
            LegalPage::Payment => "payment",
        }
    }

    /// Stored URL used when this page has none of its own.
    fn fallback(self) -> Option<&'static str> {
        match self {
            LegalPage::Payment => Some("delivery"),
            LegalPage::CompanyDetails => Some("contacts"),
            _ => None,
        }
    }
}

/// Label under the row name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LegalLabel {
    Required,
    NotRequired,
    Unknown,
    Recommended,
    RulesInOffer,
    RulesInOfferRequired,
    RulesRequired,
    RulesRequiredNoPlace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegalRow {
    pub page: LegalPage,
    pub decision: Decision,
    /// The cookie banner has no URL («Проверяется в аудите сайта»).
    pub banner: bool,
    /// Rules placed in the offer use the offer's URL.
    pub in_offer: bool,
    /// Fixed key whose URL this row shows and edits.
    pub url_key: &'static str,
    pub url: String,
    pub url_required: bool,
    pub needed: bool,
    pub label: LegalLabel,
    /// «Нужно уточнить» counts against readiness (not for the user agreement).
    pub blocking: bool,
    /// Returns for services only (legacy `mode: "services"`): no URL, and the delivery page drops its returns section.
    pub services_only: bool,
}

fn checks(a: &LegalAnswers) -> impl Fn(LegalPage) -> Option<bool> + '_ {
    move |page| {
        let b2c = b2c(a);
        let no_sales = a.audience == Some(Audience::None);
        let sale = if b2c.is_some() && !no_sales {
            a.sale_type
        } else {
            None
        };
        let services = sale.is_some_and(SaleType::services);
        let goods = sale.is_some_and(SaleType::goods);
        let distance = distance_retail(a);
        let needs_consent = match (a.processes_personal_data, a.data_basis) {
            (Some(false), _) => Some(false),
            (Some(true), Some(basis)) => Some(basis == DataBasis::Consent),
            _ => None,
        };
        match page {
            LegalPage::CompanyDetails | LegalPage::Payment => b2c,
            LegalPage::Privacy => a.processes_personal_data,
            LegalPage::DataConsent => needs_consent,
            LegalPage::CookieBanner => match needs_consent {
                Some(false) => Some(false),
                Some(true) => a.tracking_consent,
                None => None,
            },
            LegalPage::Delivery => {
                if no_sales {
                    Some(false)
                } else {
                    sale.map(SaleType::shipped)
                }
            }
            LegalPage::Returns => match (b2c, sale) {
                (Some(false), _) => Some(false),
                (Some(true), Some(_)) if services => Some(true),
                (Some(true), Some(_)) if !goods => Some(false),
                (Some(true), Some(_)) => a.distance_goods,
                _ => None,
            },
            LegalPage::Offer => {
                if no_sales {
                    Some(false)
                } else if b2c.is_none() {
                    None
                } else if distance || a.contract == Some(ContractKind::Public) {
                    Some(true)
                } else if a.contract == Some(ContractKind::Individual)
                    && (b2c == Some(false) || !goods || a.distance_goods == Some(false))
                    && sale.is_some()
                {
                    Some(false)
                } else {
                    None
                }
            }
            LegalPage::UserAgreement => None,
        }
    }
}

pub fn legal_rows(a: &LegalAnswers, fixed: &BTreeMap<String, String>) -> Vec<LegalRow> {
    let check = checks(a);
    LegalPage::ALL
        .into_iter()
        .map(|page| {
            if page == LegalPage::UserAgreement {
                let decision = site_decision(a);
                let uses_rules = matches!(decision, Decision::Required | Decision::Recommended);
                let placement = if uses_rules {
                    a.site_rules_placement
                } else {
                    None
                };
                let in_offer = placement == Some(RulesPlacement::Offer);
                let url_key = if in_offer { "offer" } else { "user_agreement" };
                let label = match decision {
                    Decision::NotRequired => LegalLabel::NotRequired,
                    Decision::Unknown => LegalLabel::Unknown,
                    Decision::Required if in_offer => LegalLabel::RulesInOfferRequired,
                    _ if in_offer => LegalLabel::RulesInOffer,
                    Decision::Required if placement.is_some() => LegalLabel::RulesRequired,
                    Decision::Required => LegalLabel::RulesRequiredNoPlace,
                    Decision::Recommended => LegalLabel::Recommended,
                };
                return LegalRow {
                    page,
                    decision,
                    banner: false,
                    in_offer,
                    url_key,
                    url: fixed.get(url_key).cloned().unwrap_or_default(),
                    url_required: decision == Decision::Required
                        && placement.is_some()
                        && (!in_offer || check(LegalPage::Offer) != Some(true)),
                    needed: uses_rules,
                    label,
                    blocking: false,
                    services_only: false,
                };
            }
            let decision = match check(page) {
                Some(true) => Decision::Required,
                Some(false) => Decision::NotRequired,
                None => Decision::Unknown,
            };
            let banner = page == LegalPage::CookieBanner;
            // Returns for services only (no distance sale of goods) need no URL.
            let services_only_returns = page == LegalPage::Returns
                && a.sale_type.is_some_and(SaleType::services)
                && !distance_retail(a)
                && !(a.sale_type.is_some_and(SaleType::goods) && a.distance_goods.is_none());
            let url = if banner {
                String::new()
            } else {
                fixed
                    .get(page.key())
                    .or_else(|| page.fallback().and_then(|f| fixed.get(f)))
                    .cloned()
                    .unwrap_or_default()
            };
            LegalRow {
                page,
                decision,
                banner,
                in_offer: false,
                url_key: page.key(),
                url,
                url_required: decision == Decision::Required && !banner && !services_only_returns,
                needed: decision != Decision::NotRequired,
                label: match decision {
                    Decision::Required => LegalLabel::Required,
                    Decision::NotRequired => LegalLabel::NotRequired,
                    _ => LegalLabel::Unknown,
                },
                blocking: true,
                services_only: services_only_returns,
            }
        })
        .collect()
}

/// «Требуется: N · Нужно уточнить: M · Обязательные URL: done из total», «Условия проекта заполнены: x из y».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LegalSummary {
    pub required: usize,
    pub unknown: usize,
    pub urls_done: usize,
    pub urls_total: usize,
    pub answered: usize,
    pub questions: usize,
}

pub fn legal_summary(rows: &[LegalRow], questions: &[QuestionState]) -> LegalSummary {
    let pages: Vec<&LegalRow> = rows.iter().filter(|r| r.url_required).collect();
    LegalSummary {
        required: rows
            .iter()
            .filter(|r| r.decision == Decision::Required)
            .count(),
        unknown: rows
            .iter()
            .filter(|r| r.decision == Decision::Unknown && r.blocking)
            .count(),
        urls_done: pages.iter().filter(|r| filled(&r.url)).count(),
        urls_total: pages.len(),
        answered: questions.iter().filter(|q| q.filled).count(),
        questions: questions.len(),
    }
}

/// The legal pages are ready (legacy `deriveLegalPages().ready`, read by the 5A funnel «Юридические страницы»):
/// every required URL is filled, no blocking row is «Нужно уточнить» and every blocking question is answered.
pub fn legal_ready(rows: &[LegalRow], questions: &[QuestionState]) -> bool {
    let s = legal_summary(rows, questions);
    s.urls_done == s.urls_total
        && s.unknown == 0
        && questions.iter().filter(|q| q.blocking).all(|q| q.filled)
}

fn filled(v: &str) -> bool {
    !v.trim().is_empty()
}

/// (filled, total) readiness items of «Платформа»: the home page (passport website), the catalog hub, every
/// category and position of the catalog, contacts, «О нас», the blog page, every required legal URL, every
/// blocking legal question, and every page added by hand.
pub fn readiness(
    p: &Platform,
    website: Option<&str>,
    categories: &[Uuid],
    products: &[Uuid],
) -> (usize, usize) {
    let fixed = |k: &str| p.fixed.get(k).is_some_and(|v| filled(v));
    let mut items: Vec<bool> = vec![website.is_some_and(filled), fixed("catalog")];
    items.extend(
        categories
            .iter()
            .map(|id| p.categories.get(id).is_some_and(|v| filled(v))),
    );
    items.extend(
        products
            .iter()
            .map(|id| p.products.get(id).is_some_and(|v| filled(v))),
    );
    items.extend([fixed("contacts"), fixed("about"), fixed("blog")]);
    items.extend(
        legal_rows(&p.legal, &p.fixed)
            .iter()
            .filter(|r| r.url_required)
            .map(|r| filled(&r.url)),
    );
    items.extend(
        questions(&p.legal)
            .iter()
            .filter(|q| q.blocking)
            .map(|q| q.filled),
    );
    items.extend(p.pages.iter().map(|page| filled(&page.url)));
    (items.iter().filter(|x| **x).count(), items.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    fn row(rows: &[LegalRow], page: LegalPage) -> LegalRow {
        rows.iter().find(|r| r.page == page).unwrap().clone()
    }

    /// «Платформа» → «Юридически обязательные страницы»: questions shown.
    #[test]
    fn platform_legal_questions() {
        let keys = |a: &LegalAnswers| questions(a).iter().map(|q| q.question).collect::<Vec<_>>();
        assert_eq!(
            keys(&LegalAnswers::default()),
            vec![
                Question::ProcessesPersonalData,
                Question::Audience,
                Question::SiteFunctions
            ]
        );
        let a = LegalAnswers {
            processes_personal_data: Some(true),
            data_basis: Some(DataBasis::Consent),
            audience: Some(Audience::B2c),
            sale_type: Some(SaleType::ShippedGoods),
            distance_goods: Some(true),
            site_functions: Some(SiteFunctions::DigitalPlatform),
            ..Default::default()
        };
        // Distance retail: no contract question; required rules ask where they are published (blocking).
        assert_eq!(
            keys(&a),
            vec![
                Question::ProcessesPersonalData,
                Question::DataBasis,
                Question::TrackingConsent,
                Question::Audience,
                Question::SaleType,
                Question::DistanceGoods,
                Question::SiteFunctions,
                Question::SiteRulesPlacement,
            ]
        );
        assert!(questions(&a).last().unwrap().blocking);
        assert!(!questions(&a)[6].blocking);
    }

    /// «Платформа» → «Юридически обязательные страницы»: decisions and URLs.
    #[test]
    fn platform_legal_rows() {
        let none = legal_rows(&LegalAnswers::default(), &BTreeMap::new());
        assert!(none.iter().all(|r| r.decision == Decision::Unknown));
        assert!(none.iter().all(|r| !r.url_required));

        let a = LegalAnswers {
            processes_personal_data: Some(true),
            data_basis: Some(DataBasis::Contract),
            audience: Some(Audience::B2c),
            sale_type: Some(SaleType::ShippedGoods),
            distance_goods: Some(true),
            site_functions: Some(SiteFunctions::OwnShop),
            ..Default::default()
        };
        let rows = legal_rows(
            &a,
            &fixed(&[
                ("contacts", "https://a.ru/c"),
                ("delivery", "https://a.ru/d"),
            ]),
        );
        assert_eq!(row(&rows, LegalPage::CompanyDetails).url, "https://a.ru/c");
        assert_eq!(row(&rows, LegalPage::Payment).url, "https://a.ru/d");
        assert_eq!(row(&rows, LegalPage::Privacy).decision, Decision::Required);
        assert_eq!(
            row(&rows, LegalPage::DataConsent).decision,
            Decision::NotRequired
        );
        assert_eq!(
            row(&rows, LegalPage::CookieBanner).decision,
            Decision::NotRequired
        );
        assert_eq!(row(&rows, LegalPage::Offer).decision, Decision::Required);
        assert_eq!(row(&rows, LegalPage::Returns).decision, Decision::Required);
        assert_eq!(row(&rows, LegalPage::Delivery).decision, Decision::Required);
        assert_eq!(
            row(&rows, LegalPage::UserAgreement).label,
            LegalLabel::NotRequired
        );
        // A present empty value is «cleared»: no fallback.
        let rows = legal_rows(&a, &fixed(&[("contacts", "x"), ("company_details", "")]));
        assert_eq!(row(&rows, LegalPage::CompanyDetails).url, "");

        // Services only: returns are required but need no URL; B2B individual contracts need no offer.
        let services = LegalAnswers {
            audience: Some(Audience::B2b),
            sale_type: Some(SaleType::Services),
            contract: Some(ContractKind::Individual),
            ..Default::default()
        };
        let rows = legal_rows(&services, &BTreeMap::new());
        assert_eq!(
            row(&rows, LegalPage::Returns).decision,
            Decision::NotRequired
        );
        assert_eq!(row(&rows, LegalPage::Offer).decision, Decision::NotRequired);
        let b2c_services = LegalAnswers {
            audience: Some(Audience::B2c),
            ..services
        };
        let rows = legal_rows(&b2c_services, &BTreeMap::new());
        assert_eq!(row(&rows, LegalPage::Returns).decision, Decision::Required);
        assert!(!row(&rows, LegalPage::Returns).url_required);

        // Rules in the offer use the offer URL.
        let rules = LegalAnswers {
            site_functions: Some(SiteFunctions::SocialNetwork),
            site_rules_placement: Some(RulesPlacement::Offer),
            ..Default::default()
        };
        let rows = legal_rows(&rules, &fixed(&[("offer", "https://a.ru/o")]));
        let ua = row(&rows, LegalPage::UserAgreement);
        assert_eq!(
            (ua.label, ua.url.as_str(), ua.url_required),
            (LegalLabel::RulesInOfferRequired, "https://a.ru/o", true)
        );
        let s = legal_summary(&rows, &questions(&rules));
        assert_eq!((s.required, s.urls_done, s.urls_total), (1, 1, 1));
    }

    /// «Юридически обязательные страницы» ready, as the 5A funnel «Юридические страницы» reads it
    /// (02 «Маркетинговая воронка 5A · Компания»).
    #[test]
    fn platform_legal_ready_for_marketing_funnel_5a() {
        let ready = |a: &LegalAnswers, f: &BTreeMap<String, String>| {
            legal_ready(&legal_rows(a, f), &questions(a))
        };
        // Nothing answered: blocking questions are open.
        assert!(!ready(&LegalAnswers::default(), &BTreeMap::new()));
        // No personal data, no sales: nothing is required.
        let none = LegalAnswers {
            processes_personal_data: Some(false),
            audience: Some(Audience::None),
            ..Default::default()
        };
        assert!(ready(&none, &BTreeMap::new()));
        // A required policy without its URL is not ready; with it, it is.
        let policy = LegalAnswers {
            processes_personal_data: Some(true),
            data_basis: Some(DataBasis::Contract),
            ..none
        };
        assert!(!ready(&policy, &BTreeMap::new()));
        assert!(ready(&policy, &fixed(&[("privacy", "https://a.ru/p")])));
    }

    /// «Платформа»: readiness items.
    #[test]
    fn platform_readiness() {
        let cat = Uuid::from_u128(1);
        let p = Platform {
            categories: [(cat, "https://a.ru/cat".to_owned())].into(),
            fixed: fixed(&[("catalog", " ")]),
            ..Default::default()
        };
        // home, hub, 1 category, contacts, about, blog + 2 blocking questions (personal data, audience).
        assert_eq!(readiness(&p, Some("https://a.ru"), &[cat], &[]), (2, 8));
    }

    /// «Платформа»: validation.
    #[test]
    fn platform_validation() {
        let page = CustomPage {
            id: Uuid::from_u128(7),
            name: "  Акция ".into(),
            group: PageGroup::Conversion,
            page_type: PageType::Product,
            category_id: Some(Uuid::from_u128(1)),
            url: " /akciya ".into(),
        };
        let v = validate(Platform {
            fixed: fixed(&[("contacts", "  ")]),
            pages: vec![page],
            ..Default::default()
        })
        .unwrap();
        assert_eq!(v.fixed.get("contacts").map(String::as_str), Some(""));
        assert_eq!(
            (v.pages[0].name.as_str(), v.pages[0].url.as_str()),
            ("Акция", "/akciya")
        );
        assert_eq!(
            (v.pages[0].page_type, v.pages[0].category_id),
            (PageType::Landing, None)
        );
        assert_eq!(
            validate(Platform {
                fixed: fixed(&[("home", "x")]),
                ..Default::default()
            }),
            Err(PlatformError::UnknownKey("home".into()))
        );
    }
}

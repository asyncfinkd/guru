//! Gate 1 «Структура сайта — аудит · Компания»: page cards, the «Главная» page model and the statuses.
//! docs/domain/01-gates-0-2.md «Структура сайта — аудит · Компания».

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::gate0::BlockStatus;

/// The page cards of the block, in live order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "kebab-case")]
pub enum AuditCard {
    Home,
    CatalogHub,
    Categories,
    Blog,
    About,
    Delivery,
    Contacts,
    LegalOffer,
    LegalUserAgreement,
    LegalReturns,
    Privacy,
    DataConsent,
    Cookie,
    Header,
    Footer,
    ThankYou,
    NotFound,
    Landing,
}

impl AuditCard {
    pub const ALL: [AuditCard; 18] = [
        AuditCard::Home,
        AuditCard::CatalogHub,
        AuditCard::Categories,
        AuditCard::Blog,
        AuditCard::About,
        AuditCard::Delivery,
        AuditCard::Contacts,
        AuditCard::LegalOffer,
        AuditCard::LegalUserAgreement,
        AuditCard::LegalReturns,
        AuditCard::Privacy,
        AuditCard::DataConsent,
        AuditCard::Cookie,
        AuditCard::Header,
        AuditCard::Footer,
        AuditCard::ThankYou,
        AuditCard::NotFound,
        AuditCard::Landing,
    ];

    /// Stored key.
    pub fn key(self) -> &'static str {
        match self {
            AuditCard::Home => "home",
            AuditCard::CatalogHub => "catalog-hub",
            AuditCard::Categories => "categories",
            AuditCard::Blog => "blog",
            AuditCard::About => "about",
            AuditCard::Delivery => "delivery",
            AuditCard::Contacts => "contacts",
            AuditCard::LegalOffer => "legal-offer",
            AuditCard::LegalUserAgreement => "legal-user-agreement",
            AuditCard::LegalReturns => "legal-returns",
            AuditCard::Privacy => "privacy",
            AuditCard::DataConsent => "data-consent",
            AuditCard::Cookie => "cookie",
            AuditCard::Header => "header",
            AuditCard::Footer => "footer",
            AuditCard::ThankYou => "thank-you",
            AuditCard::NotFound => "not-found",
            AuditCard::Landing => "landing",
        }
    }

    pub fn from_key(key: &str) -> Option<AuditCard> {
        AuditCard::ALL.into_iter().find(|c| c.key() == key)
    }
}

/// «Реализовано» / «Не учитывать».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Implemented,
    Excluded,
}

impl Decision {
    pub fn key(self) -> &'static str {
        match self {
            Decision::Implemented => "implemented",
            Decision::Excluded => "excluded",
        }
    }

    pub fn from_key(key: &str) -> Option<Decision> {
        match key {
            "implemented" => Some(Decision::Implemented),
            "excluded" => Some(Decision::Excluded),
            _ => None,
        }
    }
}

/// «Использование страницы»: Нужна / Не нужна / Под вопросом.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PageNeeded {
    #[default]
    Needed,
    NotNeeded,
    Undecided,
}

impl PageNeeded {
    pub fn key(self) -> &'static str {
        match self {
            PageNeeded::Needed => "needed",
            PageNeeded::NotNeeded => "not_needed",
            PageNeeded::Undecided => "undecided",
        }
    }

    pub fn from_key(key: &str) -> PageNeeded {
        match key {
            "not_needed" => PageNeeded::NotNeeded,
            "undecided" => PageNeeded::Undecided,
            _ => PageNeeded::Needed,
        }
    }
}

/// Max length of a page text and of a case field.
pub const MAX_TEXT: usize = 2000;
/// Max cases on «Главная».
pub const MAX_CASES: usize = 50;
/// Default CTA of a category card («Смотреть все»).
pub const DEFAULT_CTA: &str = "Смотреть все";

/// Prefix of the per-category image key on «Главная».
pub const SEGMENT_IMAGE: &str = "segment_image:";
/// Prefix of the per-category CTA key on «Каталог (хаб)» (shared with «Главная»).
pub const SHOWCASE_CTA: &str = "cta:";

/// Sections of the «Главная» page model, in page order, then the two settings sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum HomeSection {
    Hero,
    Segments,
    About,
    Cases,
    Process,
    Benefits,
    Reviews,
    FinalCta,
    PageHeading,
    Seo,
}

impl HomeSection {
    pub const ALL: [HomeSection; 10] = [
        HomeSection::Hero,
        HomeSection::Segments,
        HomeSection::About,
        HomeSection::Cases,
        HomeSection::Process,
        HomeSection::Benefits,
        HomeSection::Reviews,
        HomeSection::FinalCta,
        HomeSection::PageHeading,
        HomeSection::Seo,
    ];

    /// Text keys of the section; every one is required.
    pub fn fields(self) -> &'static [&'static str] {
        match self {
            HomeSection::Hero => &[
                "h1",
                "hero_usp",
                "hero_proof",
                "hero_mini_blocks",
                "primary_button",
                "secondary_button",
                "hero_visual",
            ],
            HomeSection::Segments => &["segment_title", "segment_description"],
            HomeSection::About => &["about_title", "about_facts", "about_text"],
            HomeSection::Cases => &["cases_title", "portfolio_button"],
            HomeSection::Process => &["process_title", "process_steps", "process_button"],
            HomeSection::Benefits => &["benefits_title", "benefits"],
            HomeSection::Reviews => &["reviews_title", "reviews", "reviews_button"],
            HomeSection::FinalCta => &["final_headline", "final_button", "final_alt"],
            HomeSection::PageHeading => &["page_title", "page_description"],
            HomeSection::Seo => &["seo_title", "seo_description", "seo_keywords"],
        }
    }
}

/// Optional text keys of «Главная» (they never affect a status).
const HOME_OPTIONAL: [&str; 1] = ["hero_image"];

/// A text key that a card's page accepts.
pub fn valid_key(card: AuditCard, key: &str) -> bool {
    match card {
        AuditCard::Home => {
            HOME_OPTIONAL.contains(&key)
                || HomeSection::ALL.iter().any(|s| s.fields().contains(&key))
                || uuid_suffix(key, SEGMENT_IMAGE)
        }
        AuditCard::CatalogHub => uuid_suffix(key, SHOWCASE_CTA),
        _ => false,
    }
}

fn uuid_suffix(key: &str, prefix: &str) -> bool {
    key.strip_prefix(prefix)
        .is_some_and(|id| Uuid::parse_str(id).is_ok())
}

/// A case card of «Кейсы».
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Case {
    pub id: Uuid,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub result: String,
}

/// A case field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CaseField {
    Title,
    Category,
    Result,
}

impl Case {
    pub fn set(&mut self, field: CaseField, value: String) {
        match field {
            CaseField::Title => self.title = value,
            CaseField::Category => self.category = value,
            CaseField::Result => self.result = value,
        }
    }

    fn complete(&self) -> bool {
        [&self.title, &self.category, &self.result]
            .iter()
            .all(|v| filled(v))
    }
}

/// A category card of «Навигация по сегментам» with its resolved values.
#[derive(Debug, Clone, Default)]
pub struct CategoryCard<'a> {
    /// URL from «Платформа».
    pub url: &'a str,
    pub description: &'a str,
    pub cta: &'a str,
    pub image: &'a str,
}

/// The «Главная» page as the statuses see it.
#[derive(Debug, Clone)]
pub struct HomePage<'a> {
    pub fields: &'a BTreeMap<String, String>,
    pub cases: &'a [Case],
    pub categories: &'a [CategoryCard<'a>],
}

impl HomePage<'_> {
    fn has(&self, key: &str) -> bool {
        self.fields.get(key).is_some_and(|v| filled(v))
    }
}

fn filled(v: &str) -> bool {
    !v.trim().is_empty()
}

fn count_status(filled: usize, total: usize) -> BlockStatus {
    if filled == 0 {
        BlockStatus::NotStarted
    } else if filled == total {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

/// docs «Section status».
pub fn section_status(section: HomeSection, page: &HomePage) -> BlockStatus {
    match section {
        HomeSection::Segments => {
            let title = page.has("segment_title");
            let description = page.has("segment_description");
            let cards_ready = !page.categories.is_empty()
                && page
                    .categories
                    .iter()
                    .all(|c| filled(c.url) && filled(c.description) && filled(c.cta));
            if title && description && cards_ready {
                BlockStatus::Ready
            } else if title
                || description
                || page
                    .categories
                    .iter()
                    .any(|c| filled(c.description) || filled(c.image))
            {
                BlockStatus::InProgress
            } else {
                BlockStatus::NotStarted
            }
        }
        HomeSection::Cases => {
            let title = page.has("cases_title");
            let button = page.has("portfolio_button");
            let cases_ready = !page.cases.is_empty() && page.cases.iter().all(Case::complete);
            if cases_ready && title && button {
                BlockStatus::Ready
            } else if title || button || !page.cases.is_empty() {
                BlockStatus::InProgress
            } else {
                BlockStatus::NotStarted
            }
        }
        _ => {
            let keys = section.fields();
            count_status(keys.iter().filter(|k| page.has(k)).count(), keys.len())
        }
    }
}

/// docs «Page status»: usage, the URL from «Платформа», then the SEO Title / Description and H1.
pub fn page_status(
    needed: PageNeeded,
    url: &str,
    fields: &BTreeMap<String, String>,
) -> BlockStatus {
    let has = |k: &str| fields.get(k).is_some_and(|v| filled(v));
    match needed {
        PageNeeded::NotNeeded => return BlockStatus::NotRequired,
        PageNeeded::Undecided => return BlockStatus::InProgress,
        PageNeeded::Needed => {}
    }
    if !filled(url) {
        BlockStatus::NotStarted
    } else if has("seo_title") && has("seo_description") {
        BlockStatus::Ready
    } else if has("seo_title") || has("seo_description") || has("h1") {
        BlockStatus::InProgress
    } else {
        BlockStatus::NotStarted
    }
}

/// docs «Card status»: the decision overrides the page status.
pub fn card_status(page: BlockStatus, decision: Option<Decision>) -> BlockStatus {
    match decision {
        Some(Decision::Implemented) => BlockStatus::Ready,
        Some(Decision::Excluded) => BlockStatus::NotRequired,
        None => page,
    }
}

/// The block header: «N из M блоков готово · K не учитывается» and its status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub ready: u32,
    pub included: u32,
    pub excluded: u32,
    pub status: BlockStatus,
}

pub fn summary(cards: &[BlockStatus]) -> Summary {
    let excluded = cards
        .iter()
        .filter(|s| **s == BlockStatus::NotRequired)
        .count() as u32;
    let included = cards.len() as u32 - excluded;
    let ready = cards.iter().filter(|s| **s == BlockStatus::Ready).count() as u32;
    let status = if included == 0 {
        BlockStatus::NotRequired
    } else if ready == included {
        BlockStatus::Ready
    } else if cards.iter().any(|s| *s != BlockStatus::NotStarted) {
        BlockStatus::InProgress
    } else {
        BlockStatus::NotStarted
    };
    Summary {
        ready,
        included,
        excluded,
        status,
    }
}

/// docs «Category description»: the stored text, else generated from the category's positions.
pub fn category_description(stored: Option<&str>, names: &[&str]) -> String {
    if let Some(text) = stored {
        return text.to_string();
    }
    let mut unique: Vec<&str> = Vec::new();
    for name in names.iter().map(|n| n.trim()).filter(|n| !n.is_empty()) {
        if !unique.contains(&name) {
            unique.push(name);
        }
    }
    if unique.is_empty() {
        return String::new();
    }
    let visible = &unique[..unique.len().min(4)];
    let more = unique.len() - visible.len();
    let tail = if more > 0 {
        format!(" и ещё {more} позиций")
    } else {
        String::new()
    };
    format!("В категории представлены {}{tail}.", visible.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    fn page<'a>(
        fields: &'a BTreeMap<String, String>,
        cases: &'a [Case],
        categories: &'a [CategoryCard<'a>],
    ) -> HomePage<'a> {
        HomePage {
            fields,
            cases,
            categories,
        }
    }

    #[test]
    fn site_audit_section_status() {
        let f = map(&[("about_title", "О нас"), ("about_facts", "a\nb\nc")]);
        let p = page(&f, &[], &[]);
        assert_eq!(
            section_status(HomeSection::About, &p),
            BlockStatus::InProgress
        );
        assert_eq!(
            section_status(HomeSection::Hero, &p),
            BlockStatus::NotStarted
        );
        let f = map(&[("page_title", "a"), ("page_description", " b ")]);
        assert_eq!(
            section_status(HomeSection::PageHeading, &page(&f, &[], &[])),
            BlockStatus::Ready
        );
    }

    #[test]
    fn site_audit_segments_status() {
        let empty = map(&[]);
        let described = [CategoryCard {
            description: "Пицца",
            cta: DEFAULT_CTA,
            ..Default::default()
        }];
        // A category description alone starts the section.
        assert_eq!(
            section_status(HomeSection::Segments, &page(&empty, &[], &described)),
            BlockStatus::InProgress
        );
        let f = map(&[("segment_title", "a"), ("segment_description", "b")]);
        // Every category needs a URL.
        assert_eq!(
            section_status(HomeSection::Segments, &page(&f, &[], &described)),
            BlockStatus::InProgress
        );
        let ready = [CategoryCard {
            url: "https://a.ru/pizza",
            ..described[0].clone()
        }];
        assert_eq!(
            section_status(HomeSection::Segments, &page(&f, &[], &ready)),
            BlockStatus::Ready
        );
        // No categories: never ready.
        assert_eq!(
            section_status(HomeSection::Segments, &page(&f, &[], &[])),
            BlockStatus::InProgress
        );
    }

    #[test]
    fn site_audit_cases_status() {
        let empty = map(&[]);
        let blank = [Case::default()];
        assert_eq!(
            section_status(HomeSection::Cases, &page(&empty, &[], &[])),
            BlockStatus::NotStarted
        );
        assert_eq!(
            section_status(HomeSection::Cases, &page(&empty, &blank, &[])),
            BlockStatus::InProgress
        );
        let f = map(&[("cases_title", "a"), ("portfolio_button", "b")]);
        let full = [Case {
            title: "t".into(),
            category: "c".into(),
            result: "r".into(),
            ..Default::default()
        }];
        assert_eq!(
            section_status(HomeSection::Cases, &page(&f, &full, &[])),
            BlockStatus::Ready
        );
        assert_eq!(
            section_status(HomeSection::Cases, &page(&f, &[], &[])),
            BlockStatus::InProgress
        );
    }

    #[test]
    fn site_audit_page_status() {
        let none = map(&[]);
        assert_eq!(
            page_status(PageNeeded::NotNeeded, "", &none),
            BlockStatus::NotRequired
        );
        assert_eq!(
            page_status(PageNeeded::Undecided, "", &none),
            BlockStatus::InProgress
        );
        let seo = map(&[("seo_title", "a"), ("seo_description", "b")]);
        // No URL: not started whatever is filled.
        assert_eq!(
            page_status(PageNeeded::Needed, "", &seo),
            BlockStatus::NotStarted
        );
        assert_eq!(
            page_status(PageNeeded::Needed, "https://a.ru", &seo),
            BlockStatus::Ready
        );
        let h1 = map(&[("h1", "a")]);
        assert_eq!(
            page_status(PageNeeded::Needed, "https://a.ru", &h1),
            BlockStatus::InProgress
        );
        assert_eq!(
            page_status(PageNeeded::Needed, "https://a.ru", &none),
            BlockStatus::NotStarted
        );
    }

    #[test]
    fn site_audit_card_status_and_summary() {
        assert_eq!(
            card_status(BlockStatus::NotStarted, Some(Decision::Implemented)),
            BlockStatus::Ready
        );
        assert_eq!(
            card_status(BlockStatus::Ready, Some(Decision::Excluded)),
            BlockStatus::NotRequired
        );
        let s = summary(&[
            BlockStatus::NotStarted,
            BlockStatus::NotRequired,
            BlockStatus::Ready,
        ]);
        assert_eq!(
            (s.ready, s.included, s.excluded, s.status),
            (1, 2, 1, BlockStatus::InProgress)
        );
        let s = summary(&[BlockStatus::NotStarted, BlockStatus::NotStarted]);
        assert_eq!(s.status, BlockStatus::NotStarted);
        let s = summary(&[BlockStatus::NotRequired]);
        assert_eq!((s.included, s.status), (0, BlockStatus::NotRequired));
        let s = summary(&[BlockStatus::Ready, BlockStatus::NotRequired]);
        assert_eq!(s.status, BlockStatus::Ready);
    }

    #[test]
    fn site_audit_category_description() {
        assert_eq!(category_description(Some(""), &["a"]), "");
        assert_eq!(category_description(None, &[]), "");
        assert_eq!(
            category_description(None, &["Маргарита", "Пепперони", "Маргарита"]),
            "В категории представлены Маргарита, Пепперони."
        );
        assert_eq!(
            category_description(None, &["a", "b", "c", "d", "e", "f"]),
            "В категории представлены a, b, c, d и ещё 2 позиций."
        );
    }

    #[test]
    fn site_audit_keys() {
        assert!(valid_key(AuditCard::Home, "h1"));
        assert!(valid_key(AuditCard::Home, "hero_image"));
        let id = Uuid::nil();
        assert!(valid_key(AuditCard::Home, &format!("segment_image:{id}")));
        assert!(!valid_key(AuditCard::Home, "segment_image:x"));
        assert!(valid_key(AuditCard::CatalogHub, &format!("cta:{id}")));
        assert!(!valid_key(AuditCard::CatalogHub, "h1"));
        assert_eq!(AuditCard::from_key("thank-you"), Some(AuditCard::ThankYou));
    }
}

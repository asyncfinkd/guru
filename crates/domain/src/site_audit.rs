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

/// Max length of the page field `key`: «Ключевые слова» holds «Семантика страницы» and is longer.
pub fn max_chars(key: &str) -> usize {
    if key == crate::site_audit_semantics::FIELD {
        crate::site_audit_semantics::MAX_TEXT
    } else {
        MAX_TEXT
    }
}
/// Max cases on «Главная».
pub const MAX_CASES: usize = 50;
/// Default CTA of a category card («Смотреть все»).
pub const DEFAULT_CTA: &str = "Смотреть все";

/// Prefix of the per-category image key on «Главная».
pub const SEGMENT_IMAGE: &str = "segment_image:";
/// Prefix of the per-category CTA key on «Каталог (хаб)» (shared with «Главная»).
pub const SHOWCASE_CTA: &str = "cta:";
/// Prefix of the per-category image key on «Каталог (хаб)».
pub const SHOWCASE_IMAGE: &str = "image:";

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
        AuditCard::CatalogHub => {
            HUB_OPTIONAL.contains(&key)
                || HubSection::ALL.iter().any(|s| s.fields().contains(&key))
                || uuid_suffix(key, SHOWCASE_CTA)
                || uuid_suffix(key, SHOWCASE_IMAGE)
        }
        AuditCard::Blog => crate::site_audit_blog::valid_key(key),
        AuditCard::Delivery => crate::site_audit_delivery::valid_key(key),
        AuditCard::Cookie => crate::site_audit_cookie::valid_key(key),
        AuditCard::Header => crate::site_audit_chrome::valid_header_key(key),
        AuditCard::Footer => crate::site_audit_footer::valid_key(key),
        _ => crate::site_audit_generic::valid_key(card, key),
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
    /// The CTA shown (the stored one or «Смотреть все»).
    pub cta: &'a str,
    /// The CTA as stored (empty when never edited).
    pub stored_cta: &'a str,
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

/// Sections of the «Каталог (хаб)» page model, in page order, then the two settings sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum HubSection {
    Hero,
    Showcase,
    LeadMagnet,
    Trust,
    Links,
    FinalCta,
    PageHeading,
    Seo,
}

impl HubSection {
    pub const ALL: [HubSection; 8] = [
        HubSection::Hero,
        HubSection::Showcase,
        HubSection::LeadMagnet,
        HubSection::Trust,
        HubSection::Links,
        HubSection::FinalCta,
        HubSection::PageHeading,
        HubSection::Seo,
    ];

    /// The six page sections (the page status needs each ready or not required).
    pub const PAGE: [HubSection; 6] = [
        HubSection::Hero,
        HubSection::Showcase,
        HubSection::LeadMagnet,
        HubSection::Trust,
        HubSection::Links,
        HubSection::FinalCta,
    ];

    /// Text keys of the section that count for its status.
    pub fn fields(self) -> &'static [&'static str] {
        match self {
            HubSection::Hero => &["h1", "intro"],
            HubSection::Showcase | HubSection::Links => &[],
            HubSection::LeadMagnet => &["lead_title", "lead_button"],
            HubSection::Trust => &["trust_has_reviews", "trust_reference"],
            HubSection::FinalCta => &["final_cta", "final_target"],
            HubSection::PageHeading => &["page_title", "page_description"],
            HubSection::Seo => &["seo_title", "seo_description", "seo_keywords"],
        }
    }
}

/// Texts of «Каталог (хаб)» that never affect a status.
const HUB_OPTIONAL: [&str; 2] = ["breadcrumbs_path", "lead_body"];

/// «Пагинация + перелинковка» of «Каталог (хаб)».
#[derive(Debug, Clone, Default)]
pub struct HubLinks<'a> {
    pub refs: &'a [String],
    /// The selection confirmed by «Подтвердить готовность».
    pub approved: Option<&'a [String]>,
}

/// The «Каталог (хаб)» page as the statuses see it.
#[derive(Debug, Clone)]
pub struct HubPage<'a> {
    pub fields: &'a BTreeMap<String, String>,
    pub categories: &'a [CategoryCard<'a>],
    pub links: HubLinks<'a>,
    pub sources: &'a [LinkSource],
}

/// Links needed for «Готово» without a confirmation.
pub const LINKS_TARGET: usize = 6;
/// Suggested pages offered while nothing is chosen.
pub const SUGGESTIONS: usize = 5;
/// Page key of «Каталог (хаб)» itself.
pub const HUB_KEY: &str = "fixed:catalog";

/// docs «Hub section status».
pub fn hub_section_status(section: HubSection, page: &HubPage) -> BlockStatus {
    let has = |k: &str| page.fields.get(k).is_some_and(|v| filled(v));
    match section {
        HubSection::Showcase => {
            if page.categories.is_empty() {
                BlockStatus::NotStarted
            } else if page
                .categories
                .iter()
                .all(|c| !url_path(c.url).is_empty() && filled(c.description) && filled(c.cta))
            {
                BlockStatus::Ready
            } else if page.categories.iter().any(|c| {
                filled(c.url) || filled(c.description) || filled(c.stored_cta) || filled(c.image)
            }) {
                BlockStatus::InProgress
            } else {
                BlockStatus::NotStarted
            }
        }
        HubSection::Trust => match page.fields.get("trust_has_reviews").map(String::as_str) {
            Some("no") => BlockStatus::NotRequired,
            Some("yes") if has("trust_reference") => BlockStatus::Ready,
            _ => BlockStatus::NotStarted,
        },
        HubSection::FinalCta => {
            if has("final_cta") && has("final_target") {
                BlockStatus::Ready
            } else {
                BlockStatus::NotStarted
            }
        }
        HubSection::Links => links_status(&page.links, page.sources),
        _ => {
            let keys = section.fields();
            count_status(keys.iter().filter(|k| has(k)).count(), keys.len())
        }
    }
}

/// docs «Пагинация + перелинковка»: nothing chosen → not required; every chosen page with a URL and
/// six of them (or the selection confirmed) → ready; else in progress.
pub fn links_status(links: &HubLinks, sources: &[LinkSource]) -> BlockStatus {
    if links.refs.is_empty() {
        return BlockStatus::NotRequired;
    }
    let source = |key: &String| sources.iter().find(|s| &s.key == key);
    let valid = links
        .refs
        .iter()
        .all(|k| source(k).is_some_and(|s| !s.path.is_empty()));
    let mut selected: Vec<&String> = links.refs.iter().filter(|k| source(k).is_some()).collect();
    selected.dedup();
    let approved = links.approved == Some(links.refs);
    if valid && (selected.len() >= LINKS_TARGET || approved) {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

/// docs «Hub page status». CWV moved to Gate 2: until it reports, `cwv_ready` is false and the page
/// reaches «Готово» only through «Реализовано» (as on live).
pub fn hub_page_status(
    needed: PageNeeded,
    url: &str,
    page: &HubPage,
    cwv_ready: bool,
) -> BlockStatus {
    match needed {
        PageNeeded::NotNeeded => return BlockStatus::NotRequired,
        PageNeeded::Undecided => return BlockStatus::InProgress,
        PageNeeded::Needed => {}
    }
    let statuses: Vec<BlockStatus> = HubSection::PAGE
        .iter()
        .map(|s| hub_section_status(*s, page))
        .collect();
    let seo = hub_section_status(HubSection::Seo, page);
    let has_url = filled(url);
    if has_url
        && cwv_ready
        && seo == BlockStatus::Ready
        && statuses
            .iter()
            .all(|s| matches!(s, BlockStatus::Ready | BlockStatus::NotRequired))
    {
        return BlockStatus::Ready;
    }
    let work = has_url
        || page.fields.values().any(|v| filled(v))
        || statuses.iter().any(|s| *s != BlockStatus::NotStarted);
    if work {
        BlockStatus::InProgress
    } else {
        BlockStatus::NotStarted
    }
}

/// A project page that «Пагинация + перелинковка» can link to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct LinkSource {
    /// `group:id`, e.g. `fixed:about`, `categories:<uuid>`.
    pub key: String,
    pub name: String,
    pub group: LinkGroup,
    /// URL path from «Платформа»; empty when the page has no usable URL.
    pub path: String,
}

/// The picker group of a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LinkGroup {
    /// «Категории».
    Categories,
    /// «Каталог (Хаб)».
    Hub,
    /// «Товары».
    Products,
    /// «Страницы компании».
    Company,
    /// «Другие страницы».
    Other,
}

impl LinkGroup {
    fn rank(self) -> u8 {
        match self {
            LinkGroup::Categories => 0,
            LinkGroup::Hub => 1,
            LinkGroup::Products => 3,
            LinkGroup::Company | LinkGroup::Other => 4,
        }
    }
}

/// Fixed pages offered for links, in legacy order (`megaPlatformAllPages`); the hub's name comes from «Платформа».
pub const LINK_FIXED: [(&str, &str); 14] = [
    ("home", "Главная страница"),
    ("catalog", ""),
    ("contacts", "Контакты"),
    ("delivery", "Доставка и оплата"),
    ("about", "О нас / история бренда"),
    ("blog", "СТРАНИЦА БЛОГА"),
    ("not_found", "Страница 404"),
    ("thank_you", "Страница «Спасибо»"),
    ("company_details", "Реквизиты компании"),
    ("privacy", "Политика конфиденциальности"),
    ("data_consent", "Согласие на обработку данных"),
    ("offer", "Публичная оферта"),
    ("user_agreement", "Пользовательское соглашение"),
    ("returns", "Условия возврата"),
];

/// A page before ranking: (group key, id, name, url, picker group).
pub struct RawPage {
    pub group: &'static str,
    pub id: String,
    pub name: String,
    pub url: String,
    pub kind: LinkGroup,
}

/// Ranks the pages: categories, the hub, products, the rest; source order within a rank.
pub fn link_sources(pages: Vec<RawPage>) -> Vec<LinkSource> {
    let mut out: Vec<LinkSource> = pages
        .into_iter()
        .map(|p| LinkSource {
            key: format!("{}:{}", p.group, p.id),
            name: p.name,
            group: p.kind,
            path: url_path(&p.url),
        })
        .collect();
    out.sort_by_key(|s| s.group.rank());
    out
}

/// «Предлагаемые страницы» while nothing is chosen: the first categories not yet used.
pub fn suggestions<'a>(sources: &'a [LinkSource], refs: &[String]) -> Vec<&'a LinkSource> {
    if !refs.is_empty() {
        return Vec::new();
    }
    sources
        .iter()
        .filter(|s| s.group == LinkGroup::Categories && s.key != HUB_KEY)
        .take(SUGGESTIONS)
        .collect()
}

/// The path of a page URL (`guruCatalogUrlPathV3`): absolute URLs and «/path» keep their path, query and
/// fragment; a bare slug «a/b» becomes «/a/b»; anything else (spaces, placeholders) is no URL.
pub fn url_path(value: &str) -> String {
    let text = value.trim();
    if text.is_empty() || text.chars().any(char::is_whitespace) {
        return String::new();
    }
    let lower = text.to_lowercase();
    if [
        "todo",
        "tbd",
        "placeholder",
        "url",
        "slug",
        "уточнить",
        "позже",
    ]
    .contains(&lower.as_str())
        || lower.contains("example.com")
    {
        return String::new();
    }
    let base = url::Url::parse("https://guru-local.invalid/").expect("static base");
    let parsed = if lower.starts_with("http://") || lower.starts_with("https://") {
        url::Url::parse(text)
    } else if text.starts_with('/') && !text.starts_with("//") {
        base.join(text)
    } else if text.split('/').filter(|p| !p.is_empty()).all(|p| {
        p.chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
    }) && !text.starts_with('/')
    {
        base.join(&format!("/{text}"))
    } else {
        return String::new();
    };
    let Ok(u) = parsed else {
        return String::new();
    };
    let path = u.path().trim_end_matches('/');
    let path = if path.is_empty() { "/" } else { path };
    let decoded = percent_decode(path);
    let mut out = decoded;
    if let Some(q) = u.query() {
        out.push('?');
        out.push_str(q);
    }
    if let Some(f) = u.fragment() {
        out.push('#');
        out.push_str(f);
    }
    out
}

fn percent_decode(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        if let (b'%', Some(b)) = (bytes[i], hex) {
            out.push(b);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| path.to_owned())
}

/// The role of a CTA in «Оффер и CTA · Компания».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CtaRole {
    /// «Основной».
    Primary,
    /// «Вторичный».
    Secondary,
    /// «Альтернативный».
    Alternative,
}

/// A CTA a page field can take from «Стратегическая основа · Компания».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct CtaChoice {
    pub role: CtaRole,
    pub value: String,
}

/// docs «CTA from the strategic foundation» (legacy `guruStrategicCtaChoicesV1`, company level): each company
/// offer's primary, secondary and alternative CTA in offer order; blanks dropped, repeats (case and spacing
/// ignored) kept once.
pub fn cta_choices<'a>(offers: impl IntoIterator<Item = [Option<&'a str>; 3]>) -> Vec<CtaChoice> {
    let roles = [CtaRole::Primary, CtaRole::Secondary, CtaRole::Alternative];
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for offer in offers {
        for (role, value) in roles.into_iter().zip(offer) {
            let value = value.unwrap_or("").trim();
            let key = value
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase();
            if !key.is_empty() && seen.insert(key) {
                out.push(CtaChoice {
                    role,
                    value: value.to_owned(),
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// docs «Семантика страницы»: «Ключевые слова» holds the whole list, other page texts stay at 2000.
    #[test]
    fn semantics_keywords_field_cap() {
        assert_eq!(max_chars("page_description"), 2000);
        let list = vec![
            "ф".repeat(crate::keyword::PHRASE_MAX_CHARS);
            crate::site_audit_semantics::MAX_KEYWORDS
        ];
        assert!(
            crate::site_audit_semantics::join(&list).chars().count() <= max_chars("seo_keywords")
        );
    }

    #[test]
    fn site_audit_cta_choices() {
        let c = cta_choices([
            [Some(" Заказать "), None, Some("Позвонить")],
            [Some("заказать"), Some("Узнать  цену"), Some("")],
        ]);
        assert_eq!(
            c,
            vec![
                CtaChoice {
                    role: CtaRole::Primary,
                    value: "Заказать".into()
                },
                CtaChoice {
                    role: CtaRole::Alternative,
                    value: "Позвонить".into()
                },
                CtaChoice {
                    role: CtaRole::Secondary,
                    value: "Узнать  цену".into()
                },
            ]
        );
        assert!(cta_choices([]).is_empty());
    }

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
        assert!(valid_key(AuditCard::CatalogHub, &format!("image:{id}")));
        assert!(valid_key(AuditCard::CatalogHub, "trust_has_reviews"));
        assert!(!valid_key(AuditCard::CatalogHub, "hero_usp"));
        assert_eq!(AuditCard::from_key("thank-you"), Some(AuditCard::ThankYou));
    }

    fn hub<'a>(
        fields: &'a BTreeMap<String, String>,
        categories: &'a [CategoryCard<'a>],
        refs: &'a [String],
        sources: &'a [LinkSource],
    ) -> HubPage<'a> {
        HubPage {
            fields,
            categories,
            links: HubLinks {
                refs,
                approved: None,
            },
            sources,
        }
    }

    fn source(key: &str, path: &str) -> LinkSource {
        LinkSource {
            key: key.into(),
            name: key.into(),
            group: LinkGroup::Categories,
            path: path.into(),
        }
    }

    #[test]
    fn site_audit_hub_sections() {
        let f = map(&[("trust_has_reviews", "no"), ("final_cta", "Написать")]);
        let p = hub(&f, &[], &[], &[]);
        assert_eq!(
            hub_section_status(HubSection::Trust, &p),
            BlockStatus::NotRequired
        );
        // Final CTA is all or nothing.
        assert_eq!(
            hub_section_status(HubSection::FinalCta, &p),
            BlockStatus::NotStarted
        );
        assert_eq!(
            hub_section_status(HubSection::Showcase, &p),
            BlockStatus::NotStarted
        );
        let f = map(&[("trust_has_reviews", "yes"), ("trust_reference", "Отзыв")]);
        assert_eq!(
            hub_section_status(HubSection::Trust, &hub(&f, &[], &[], &[])),
            BlockStatus::Ready
        );
        // A category with a description only: in progress; with a URL path: ready.
        let described = [CategoryCard {
            description: "a",
            cta: DEFAULT_CTA,
            ..Default::default()
        }];
        assert_eq!(
            hub_section_status(HubSection::Showcase, &hub(&f, &described, &[], &[])),
            BlockStatus::InProgress
        );
        let ready = [CategoryCard {
            url: "https://a.ru/pizza",
            ..described[0].clone()
        }];
        assert_eq!(
            hub_section_status(HubSection::Showcase, &hub(&f, &ready, &[], &[])),
            BlockStatus::Ready
        );
    }

    #[test]
    fn site_audit_hub_links() {
        let sources = vec![source("categories:a", "/a"), source("fixed:about", "")];
        assert_eq!(
            links_status(&HubLinks::default(), &sources),
            BlockStatus::NotRequired
        );
        let refs = vec!["categories:a".to_string()];
        let mut links = HubLinks {
            refs: &refs,
            approved: None,
        };
        assert_eq!(links_status(&links, &sources), BlockStatus::InProgress);
        links.approved = Some(&refs);
        assert_eq!(links_status(&links, &sources), BlockStatus::Ready);
        // A chosen page without a URL keeps it in progress even when confirmed.
        let refs = vec!["categories:a".to_string(), "fixed:about".to_string()];
        let links = HubLinks {
            refs: &refs,
            approved: Some(&refs),
        };
        assert_eq!(links_status(&links, &sources), BlockStatus::InProgress);
        let six: Vec<LinkSource> = (0..6)
            .map(|i| source(&format!("categories:{i}"), "/x"))
            .collect();
        let refs: Vec<String> = six.iter().map(|s| s.key.clone()).collect();
        let links = HubLinks {
            refs: &refs,
            approved: None,
        };
        assert_eq!(links_status(&links, &six), BlockStatus::Ready);
        assert_eq!(suggestions(&six, &[]).len(), 5);
        assert!(suggestions(&six, &refs).is_empty());
    }

    #[test]
    fn site_audit_hub_page_status() {
        let none = map(&[]);
        // «Пагинация + перелинковка» is «Не нужна» when empty, which already counts as work.
        let p = hub(&none, &[], &[], &[]);
        assert_eq!(
            hub_page_status(PageNeeded::Needed, "", &p, false),
            BlockStatus::InProgress
        );
        assert_eq!(
            hub_page_status(PageNeeded::NotNeeded, "", &p, false),
            BlockStatus::NotRequired
        );
        let f = map(&[
            ("h1", "a"),
            ("intro", "b"),
            ("lead_title", "c"),
            ("lead_button", "d"),
            ("trust_has_reviews", "no"),
            ("final_cta", "e"),
            ("final_target", "f"),
            ("seo_title", "g"),
            ("seo_description", "h"),
            ("seo_keywords", "i"),
        ]);
        let cats = [CategoryCard {
            url: "https://a.ru/c",
            description: "x",
            cta: DEFAULT_CTA,
            ..Default::default()
        }];
        let p = hub(&f, &cats, &[], &[]);
        // Without a CWV result the page stays in progress; with it, ready.
        assert_eq!(
            hub_page_status(PageNeeded::Needed, "https://a.ru/catalog", &p, false),
            BlockStatus::InProgress
        );
        assert_eq!(
            hub_page_status(PageNeeded::Needed, "https://a.ru/catalog", &p, true),
            BlockStatus::Ready
        );
    }

    #[test]
    fn site_audit_url_path() {
        assert_eq!(url_path("https://a.ru/catalog/"), "/catalog");
        assert_eq!(url_path("https://a.ru"), "/");
        assert_eq!(url_path("/pizza?x=1"), "/pizza?x=1");
        assert_eq!(url_path("pizza/hot"), "/pizza/hot");
        assert_eq!(
            url_path("https://пицца.рф/%D0%BF%D0%B8%D1%86%D1%86%D0%B0"),
            "/пицца"
        );
        assert_eq!(url_path("url не указан"), "");
        assert_eq!(url_path("todo"), "");
        assert_eq!(url_path(""), "");
    }

    #[test]
    fn site_audit_link_sources_order() {
        let raw = |group: &'static str, id: &str, kind| RawPage {
            group,
            id: id.into(),
            name: id.into(),
            url: String::new(),
            kind,
        };
        let s = link_sources(vec![
            raw("fixed", "home", LinkGroup::Company),
            raw("fixed", "catalog", LinkGroup::Hub),
            raw("categories", "c1", LinkGroup::Categories),
            raw("products", "p1", LinkGroup::Products),
            raw("categories", "c2", LinkGroup::Categories),
        ]);
        let keys: Vec<&str> = s.iter().map(|x| x.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "categories:c1",
                "categories:c2",
                "fixed:catalog",
                "products:p1",
                "fixed:home"
            ]
        );
    }
}

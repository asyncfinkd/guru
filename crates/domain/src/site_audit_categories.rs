//! «Категории · Компания» of «Структура сайта — аудит» (docs/domain/01-gates-0-2.md «Категории · Компания»).

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::gate0::BlockStatus;
use crate::site_audit::{LinkGroup, LinkSource, PageNeeded};

/// Sections of a category page, in page order, then the two settings sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CategorySection {
    Hero,
    Products,
    LeadMagnet,
    Trust,
    Links,
    FinalCta,
    PageHeading,
    Seo,
}

impl CategorySection {
    pub const ALL: [CategorySection; 8] = [
        CategorySection::Hero,
        CategorySection::Products,
        CategorySection::LeadMagnet,
        CategorySection::Trust,
        CategorySection::Links,
        CategorySection::FinalCta,
        CategorySection::PageHeading,
        CategorySection::Seo,
    ];

    /// The six page sections (the page status needs each ready or not required).
    pub const PAGE: [CategorySection; 6] = [
        CategorySection::Hero,
        CategorySection::Products,
        CategorySection::LeadMagnet,
        CategorySection::Trust,
        CategorySection::Links,
        CategorySection::FinalCta,
    ];

    /// Text keys of the section that count for its status.
    pub fn fields(self) -> &'static [&'static str] {
        match self {
            CategorySection::Hero => &["h1", "intro"],
            CategorySection::Products | CategorySection::Links => &[],
            CategorySection::LeadMagnet => &["lead_title", "lead_button"],
            CategorySection::Trust => &["trust_has_reviews", "trust_reference"],
            CategorySection::FinalCta => &["final_cta", "final_target"],
            CategorySection::PageHeading => &["page_title", "page_description"],
            CategorySection::Seo => &["seo_title", "seo_description", "seo_keywords"],
        }
    }
}

/// Texts that never affect a status.
const OPTIONAL: [&str; 6] = [
    "breadcrumbs_path",
    "lead_body",
    "lead_call",
    "trust_title",
    "final_title",
    "related_heading",
];

/// Parts of a review card «Отзыв 1–3».
pub const REVIEW_PARTS: [&str; 4] = ["name", "caption", "text", "photo"];
/// Reviews of «Блок доверия».
pub const REVIEWS: usize = 3;
/// Saved values of a product card: `product:<uuid>:<part>`.
pub const PRODUCT_PREFIX: &str = "product:";
pub const PRODUCT_PARTS: [&str; 5] = ["image", "description", "price", "order", "details"];
/// «Вторая кнопка» of «Лид-магнит врезка» until edited.
pub const DEFAULT_CALL: &str = "Позвонить";
pub const DEFAULT_ORDER: &str = "Оформить заказ";
pub const DEFAULT_DETAILS: &str = "Посмотреть подробнее";
/// Pages added by hand.
pub const MAX_PAGES: usize = 50;

/// A text key that a category page accepts.
pub fn valid_key(key: &str) -> bool {
    if OPTIONAL.contains(&key)
        || CategorySection::ALL
            .iter()
            .any(|s| s.fields().contains(&key))
    {
        return true;
    }
    if let Some(rest) = key.strip_prefix("review") {
        return rest.split_once('_').is_some_and(|(n, part)| {
            n.parse::<usize>().is_ok_and(|n| (1..=REVIEWS).contains(&n))
                && REVIEW_PARTS.contains(&part)
        });
    }
    key.strip_prefix(PRODUCT_PREFIX)
        .and_then(|rest| rest.split_once(':'))
        .is_some_and(|(id, part)| Uuid::parse_str(id).is_ok() && PRODUCT_PARTS.contains(&part))
}

/// The key of a product card's saved value.
pub fn product_key(id: Uuid, part: &str) -> String {
    format!("{PRODUCT_PREFIX}{id}:{part}")
}

/// A position of «Товары · список» as the status sees it.
#[derive(Debug, Clone, Copy)]
pub struct ProductCard<'a> {
    /// URL from «Платформа».
    pub url: &'a str,
    /// The resolved card description.
    pub description: &'a str,
}

/// What keeps a position from «Готово» («Что мешает готовности списка товаров»).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum UrlIssue {
    None,
    /// «не указан URL».
    Missing,
    /// «указан некорректный URL».
    Invalid,
}

pub fn url_issue(url: &str) -> UrlIssue {
    if !filled(url) {
        UrlIssue::Missing
    } else if crate::site_audit::url_path(url).is_empty() {
        UrlIssue::Invalid
    } else {
        UrlIssue::None
    }
}

/// docs «Товары · список»: no positions → not started; every one with a description and a usable URL → ready.
pub fn products_status(products: &[ProductCard]) -> BlockStatus {
    if products.is_empty() {
        BlockStatus::NotStarted
    } else if products
        .iter()
        .all(|p| filled(p.description) && url_issue(p.url) == UrlIssue::None)
    {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

/// A category page as the statuses see it.
#[derive(Debug, Clone)]
pub struct CategoryPage<'a> {
    pub fields: &'a BTreeMap<String, String>,
    /// A registry category: its description (the «Intro») and positions; `None` for a page added by hand.
    pub category: Option<CategoryContent<'a>>,
}

#[derive(Debug, Clone)]
pub struct CategoryContent<'a> {
    pub description: &'a str,
    pub products: &'a [ProductCard<'a>],
    /// Pages of «Пагинация + перелинковка» (`collection_refs`).
    pub links: usize,
}

fn filled(v: &str) -> bool {
    !v.trim().is_empty()
}

impl CategoryPage<'_> {
    fn has(&self, key: &str) -> bool {
        self.fields.get(key).is_some_and(|v| filled(v))
    }

    /// «Вторая кнопка» reads «Позвонить» until edited.
    pub fn lead_call(&self) -> &str {
        self.fields
            .get("lead_call")
            .map_or(DEFAULT_CALL, String::as_str)
    }
}

/// docs «Категории · section status».
pub fn section_status(section: CategorySection, page: &CategoryPage) -> BlockStatus {
    match section {
        CategorySection::Hero => {
            let intro = match &page.category {
                Some(c) => filled(c.description),
                None => page.has("intro"),
            };
            match (page.has("h1"), intro) {
                (true, true) => BlockStatus::Ready,
                (false, false) => BlockStatus::NotStarted,
                _ => BlockStatus::InProgress,
            }
        }
        CategorySection::Products => match &page.category {
            Some(c) => products_status(c.products),
            None => BlockStatus::NotStarted,
        },
        CategorySection::Trust => match page.fields.get("trust_has_reviews").map(String::as_str) {
            Some("no") => BlockStatus::NotRequired,
            Some("yes") if page.has("trust_reference") => BlockStatus::Ready,
            _ => BlockStatus::NotStarted,
        },
        CategorySection::Links => match &page.category {
            Some(c) if c.links > 0 => BlockStatus::Ready,
            Some(_) => BlockStatus::NotRequired,
            // «Нет идентификатора страницы в Платформе.»
            None => BlockStatus::InProgress,
        },
        CategorySection::FinalCta => {
            if page.has("final_cta") && page.has("final_target") {
                BlockStatus::Ready
            } else {
                BlockStatus::NotStarted
            }
        }
        _ => {
            let keys = section.fields();
            let n = keys.iter().filter(|k| page.has(k)).count();
            if n == 0 {
                BlockStatus::NotStarted
            } else if n == keys.len() {
                BlockStatus::Ready
            } else {
                BlockStatus::InProgress
            }
        }
    }
}

/// docs «Категории · page status»: as «Каталог (хаб)». CWV moved to Gate 2: until it reports the page reaches
/// «Готово» only through «Реализовано». «Позвонить» counts as work, so a needed page reads «В работе» (as on live).
pub fn page_status(
    needed: PageNeeded,
    url: &str,
    page: &CategoryPage,
    cwv_ready: bool,
) -> BlockStatus {
    match needed {
        PageNeeded::NotNeeded => return BlockStatus::NotRequired,
        PageNeeded::Undecided => return BlockStatus::InProgress,
        PageNeeded::Needed => {}
    }
    let statuses: Vec<BlockStatus> = CategorySection::PAGE
        .iter()
        .map(|s| section_status(*s, page))
        .collect();
    let seo = section_status(CategorySection::Seo, page);
    if filled(url)
        && cwv_ready
        && seo == BlockStatus::Ready
        && statuses
            .iter()
            .all(|s| matches!(s, BlockStatus::Ready | BlockStatus::NotRequired))
    {
        return BlockStatus::Ready;
    }
    let work = filled(url)
        || page.fields.values().any(|v| filled(v))
        || filled(page.lead_call())
        || statuses.iter().any(|s| *s != BlockStatus::NotStarted);
    if work {
        BlockStatus::InProgress
    } else {
        BlockStatus::NotStarted
    }
}

/// docs «Категории · card status» from its pages: all not required → not required; none started → not started;
/// all ready → ready; else in progress.
pub fn pages_status(pages: &[BlockStatus]) -> BlockStatus {
    let active: Vec<BlockStatus> = pages
        .iter()
        .copied()
        .filter(|s| *s != BlockStatus::NotRequired)
        .collect();
    if active.is_empty() && !pages.is_empty() {
        BlockStatus::NotRequired
    } else if active.iter().all(|s| *s == BlockStatus::NotStarted) {
        BlockStatus::NotStarted
    } else if active.iter().all(|s| *s == BlockStatus::Ready) {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

/// The page key of a registry category.
pub fn category_key(id: Uuid) -> String {
    format!("categories:{id}")
}

/// docs «Категории · Пагинация + перелинковка»: pages added by hand first, then every other category, most
/// shared positions first (registry order on ties). A page without URL, a page taken out and a second page with
/// the same URL are skipped.
pub fn collection_refs(
    current: &str,
    saved: &[String],
    exclusions: &[String],
    sources: &[LinkSource],
    shared: &HashMap<String, usize>,
) -> Vec<String> {
    let path = |key: &str| {
        sources
            .iter()
            .find(|s| s.key == key)
            .map(|s| s.path.as_str())
            .filter(|p| !p.is_empty())
    };
    let mut seen: HashSet<&str> = exclusions.iter().map(String::as_str).collect();
    seen.insert(current);
    let mut used: HashSet<&str> = seen.iter().filter_map(|k| path(k)).collect();
    let mut refs = Vec::new();
    let mut categories: Vec<&LinkSource> = sources
        .iter()
        .filter(|s| s.group == LinkGroup::Categories)
        .collect();
    categories.sort_by_key(|s| std::cmp::Reverse(shared.get(&s.key).copied().unwrap_or(0)));
    for key in saved
        .iter()
        .map(String::as_str)
        .chain(categories.iter().map(|s| s.key.as_str()))
    {
        let Some(p) = path(key) else { continue };
        if seen.contains(key) || used.contains(p) {
            continue;
        }
        seen.insert(key);
        used.insert(p);
        refs.push(key.to_owned());
    }
    refs
}

/// Pages the picker offers: not chosen yet, with a URL that no chosen page has.
pub fn collection_choices<'a>(
    current: &str,
    refs: &[String],
    sources: &'a [LinkSource],
) -> Vec<&'a LinkSource> {
    let path = |key: &str| {
        sources
            .iter()
            .find(|s| s.key == key)
            .map(|s| s.path.as_str())
    };
    let used: HashSet<&str> = refs
        .iter()
        .map(String::as_str)
        .chain(std::iter::once(current))
        .filter_map(path)
        .filter(|p| !p.is_empty())
        .collect();
    sources
        .iter()
        .filter(|s| {
            s.key != current
                && !refs.contains(&s.key)
                && !s.path.is_empty()
                && !used.contains(s.path.as_str())
        })
        .collect()
}

/// Adds a page (taken back from the exclusions, first in the list) or takes one out.
pub fn edit_collection(
    saved: &[String],
    exclusions: &[String],
    key: &str,
    remove: bool,
    sources: &[LinkSource],
) -> (Vec<String>, Vec<String>) {
    let rest: Vec<String> = saved.iter().filter(|k| *k != key).cloned().collect();
    if remove {
        let mut excluded = exclusions.to_vec();
        if !excluded.iter().any(|k| k == key) {
            excluded.push(key.to_owned());
        }
        return (rest, excluded);
    }
    let path = |k: &str| sources.iter().find(|s| s.key == k).map(|s| s.path.as_str());
    let target = path(key);
    let excluded = exclusions
        .iter()
        .filter(|k| *k != key && (target.is_none() || path(k) != target))
        .cloned()
        .collect();
    let mut links = vec![key.to_owned()];
    links.extend(rest);
    (links, excluded)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(key: &str, path: &str, group: LinkGroup) -> LinkSource {
        LinkSource {
            key: key.into(),
            name: key.into(),
            group,
            path: path.into(),
        }
    }

    #[test]
    fn site_audit_categories_keys() {
        let id = Uuid::nil();
        assert!(valid_key("h1"));
        assert!(valid_key("lead_call"));
        assert!(valid_key("review3_photo"));
        assert!(!valid_key("review4_name"));
        assert!(!valid_key("review1_x"));
        assert!(valid_key(&product_key(id, "price")));
        assert!(!valid_key(&format!("{PRODUCT_PREFIX}{id}:x")));
        assert!(!valid_key("cta:x"));
    }

    #[test]
    fn site_audit_categories_section_status() {
        let mut fields = BTreeMap::new();
        let products = [ProductCard {
            url: "/a",
            description: "d",
        }];
        fn page<'a>(
            fields: &'a BTreeMap<String, String>,
            products: &'a [ProductCard<'a>],
            links: usize,
        ) -> CategoryPage<'a> {
            CategoryPage {
                fields,
                category: Some(CategoryContent {
                    description: "",
                    products,
                    links,
                }),
            }
        }
        let p = page(&fields, &products, 0);
        assert_eq!(
            section_status(CategorySection::Hero, &p),
            BlockStatus::NotStarted
        );
        assert_eq!(
            section_status(CategorySection::Products, &p),
            BlockStatus::Ready
        );
        assert_eq!(
            section_status(CategorySection::Links, &p),
            BlockStatus::NotRequired
        );
        assert_eq!(
            section_status(CategorySection::Links, &page(&fields, &products, 2)),
            BlockStatus::Ready
        );
        fields.insert("h1".into(), "H".into());
        fields.insert("trust_has_reviews".into(), "yes".into());
        let p = page(&fields, &products, 0);
        assert_eq!(
            section_status(CategorySection::Hero, &p),
            BlockStatus::InProgress
        );
        // The reference has no field on live: «Да» alone never makes the block ready.
        assert_eq!(
            section_status(CategorySection::Trust, &p),
            BlockStatus::NotStarted
        );
        let manual = CategoryPage {
            fields: &fields,
            category: None,
        };
        assert_eq!(
            section_status(CategorySection::Links, &manual),
            BlockStatus::InProgress
        );
        assert_eq!(
            section_status(CategorySection::Products, &manual),
            BlockStatus::NotStarted
        );
    }

    #[test]
    fn site_audit_categories_products() {
        let card = |url, description| ProductCard { url, description };
        assert_eq!(products_status(&[]), BlockStatus::NotStarted);
        assert_eq!(products_status(&[card("/a", "")]), BlockStatus::InProgress);
        assert_eq!(
            products_status(&[card("a b", "d")]),
            BlockStatus::InProgress
        );
        assert_eq!(url_issue(""), UrlIssue::Missing);
        assert_eq!(url_issue("a b"), UrlIssue::Invalid);
        assert_eq!(url_issue("pizza"), UrlIssue::None);
    }

    #[test]
    fn site_audit_categories_page_status() {
        let fields = BTreeMap::new();
        let page = CategoryPage {
            fields: &fields,
            category: None,
        };
        // «Позвонить» counts as work.
        assert_eq!(
            page_status(PageNeeded::Needed, "", &page, false),
            BlockStatus::InProgress
        );
        let mut cleared = BTreeMap::new();
        cleared.insert("lead_call".to_owned(), String::new());
        let page = CategoryPage {
            fields: &cleared,
            category: None,
        };
        // A page added by hand has no links page: «В работе» even when empty (as on live).
        assert_eq!(
            page_status(PageNeeded::Needed, "", &page, false),
            BlockStatus::InProgress
        );
        assert_eq!(
            page_status(PageNeeded::NotNeeded, "", &page, false),
            BlockStatus::NotRequired
        );
        use BlockStatus::*;
        assert_eq!(pages_status(&[]), NotStarted);
        assert_eq!(pages_status(&[NotRequired]), NotRequired);
        assert_eq!(pages_status(&[NotRequired, Ready]), Ready);
        assert_eq!(pages_status(&[NotStarted, Ready]), InProgress);
    }

    #[test]
    fn site_audit_categories_links() {
        let sources = vec![
            src("categories:a", "/a", LinkGroup::Categories),
            src("categories:b", "/b", LinkGroup::Categories),
            src("categories:c", "/c", LinkGroup::Categories),
            src("categories:d", "", LinkGroup::Categories),
            src("fixed:about", "/about", LinkGroup::Company),
            src("fixed:same", "/c", LinkGroup::Company),
        ];
        let shared = HashMap::from([("categories:c".to_owned(), 2)]);
        let refs = collection_refs("categories:a", &[], &[], &sources, &shared);
        assert_eq!(refs, ["categories:c", "categories:b"]);
        let saved = vec!["fixed:same".to_owned(), "fixed:about".to_owned()];
        let refs = collection_refs(
            "categories:a",
            &saved,
            &["categories:b".to_owned()],
            &sources,
            &shared,
        );
        assert_eq!(refs, ["fixed:same", "fixed:about"]);
        let choices: Vec<&str> = collection_choices("categories:a", &refs, &sources)
            .iter()
            .map(|s| s.key.as_str())
            .collect();
        assert_eq!(choices, ["categories:b"]);
        let (links, excluded) = edit_collection(&[], &[], "categories:b", true, &sources);
        assert!(links.is_empty());
        assert_eq!(excluded, ["categories:b"]);
        let (links, excluded) = edit_collection(&links, &excluded, "categories:b", false, &sources);
        assert_eq!(links, ["categories:b"]);
        assert!(excluded.is_empty());
    }
}

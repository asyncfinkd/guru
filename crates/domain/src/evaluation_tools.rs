//! Gate 4 «Оценка и оптимизация» · tool catalogue (docs/domain/02-gates-3-5.md «Tool catalogue»): the measurement,
//! advertising, content and service tools a scope evaluates, grouped by platform and category as on live, without
//! the tools Gate 0 switched off.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::marketing_view::id_key;

/// An evaluation tool (legacy `G5_EVAL_TOOLS` id in snake case), in catalogue order.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvaluationTool)]
pub enum Tool {
    YandexMetrika,
    GoogleAnalytics,
    YandexSearch,
    YandexRsya,
    YandexOrganic,
    GoogleSearch,
    GoogleDisplay,
    GoogleOrganic,
    YoutubeContent,
    YoutubeVideo,
    MetaAds,
    InstagramContent,
    FacebookContent,
    VkAds,
    VkContent,
    TelegramAds,
    TelegramSeeding,
    TelegramContent,
    Email,
    Site,
    Pr,
    ArticlesCases,
    YandexBusiness,
    GoogleBusiness,
    OnlineChat,
    OnlinePayment,
    AbandonedCart,
    ReviewCollection,
    Referral,
    Loyalty,
}

/// The platform group a tool belongs to («Google · Компания», «Яндекс», …).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvaluationPlatform)]
pub enum Platform {
    Google,
    Yandex,
    Meta,
    Vk,
    Telegram,
    /// «Email-рассылка».
    Email,
    /// «Сайт и контент».
    Site,
    Pr,
    /// «Удержание и рекомендации».
    Retention,
}

/// What kind of traffic a tool measures; it decides the category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Measurement,
    Paid,
    Organic,
    Owned,
    Earned,
}

/// A category inside a platform group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvaluationCategory)]
pub enum Category {
    /// «Аналитика».
    Analytics,
    /// «Реклама».
    Ads,
    /// «Органический поиск».
    OrganicSearch,
    /// «Контент».
    Content,
    /// «Сервисы».
    Services,
    /// «Публикации».
    Publications,
}

/// Company («Общие результаты компании») or the selected product.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Company,
    Product,
}

/// The import state shown next to a tool's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvaluationImportStatus)]
pub enum ImportStatus {
    /// «Не загружено».
    NotLoaded,
    /// «Загружено».
    Loaded,
}

pub struct ToolDef {
    pub tool: Tool,
    /// The legacy id, also the tool's key for the Gate 0 visibility.
    pub id: &'static str,
    pub platform: Platform,
    pub kind: Kind,
    /// Listed only for the company: the Gate 3 company 5A tools (`pr_publications` → `pr` and `email_crm` → `email`
    /// are in the base list).
    pub company_only: bool,
}

const fn def(tool: Tool, id: &'static str, platform: Platform, kind: Kind) -> ToolDef {
    ToolDef {
        tool,
        id,
        platform,
        kind,
        company_only: false,
    }
}

const fn company(tool: Tool, id: &'static str, platform: Platform, kind: Kind) -> ToolDef {
    ToolDef {
        company_only: true,
        ..def(tool, id, platform, kind)
    }
}

/// The catalogue in legacy order: the base tools, then the company 5A tools in their stage order. Platform groups
/// and their categories appear in the order of their first tool.
pub const TOOLS: [ToolDef; 30] = [
    def(
        Tool::YandexMetrika,
        "yandex_metrika",
        Platform::Yandex,
        Kind::Measurement,
    ),
    def(
        Tool::GoogleAnalytics,
        "google_analytics",
        Platform::Google,
        Kind::Measurement,
    ),
    def(
        Tool::YandexSearch,
        "yandex_search",
        Platform::Yandex,
        Kind::Paid,
    ),
    def(
        Tool::YandexRsya,
        "yandex_rsya",
        Platform::Yandex,
        Kind::Paid,
    ),
    def(
        Tool::YandexOrganic,
        "yandex_organic",
        Platform::Yandex,
        Kind::Organic,
    ),
    def(
        Tool::GoogleSearch,
        "google_search",
        Platform::Google,
        Kind::Paid,
    ),
    def(
        Tool::GoogleDisplay,
        "google_display",
        Platform::Google,
        Kind::Paid,
    ),
    def(
        Tool::GoogleOrganic,
        "google_organic",
        Platform::Google,
        Kind::Organic,
    ),
    def(
        Tool::YoutubeContent,
        "youtube_content",
        Platform::Google,
        Kind::Organic,
    ),
    def(
        Tool::YoutubeVideo,
        "youtube_video",
        Platform::Google,
        Kind::Paid,
    ),
    def(Tool::MetaAds, "meta_ads", Platform::Meta, Kind::Paid),
    def(
        Tool::InstagramContent,
        "instagram_content",
        Platform::Meta,
        Kind::Organic,
    ),
    def(
        Tool::FacebookContent,
        "facebook_content",
        Platform::Meta,
        Kind::Organic,
    ),
    def(Tool::VkAds, "vk_ads", Platform::Vk, Kind::Paid),
    def(Tool::VkContent, "vk_content", Platform::Vk, Kind::Organic),
    def(
        Tool::TelegramAds,
        "telegram_ads",
        Platform::Telegram,
        Kind::Paid,
    ),
    def(
        Tool::TelegramSeeding,
        "telegram_seeding",
        Platform::Telegram,
        Kind::Paid,
    ),
    def(
        Tool::TelegramContent,
        "telegram_content",
        Platform::Telegram,
        Kind::Organic,
    ),
    def(Tool::Email, "email", Platform::Email, Kind::Owned),
    def(Tool::Site, "site", Platform::Site, Kind::Owned),
    def(Tool::Pr, "pr", Platform::Pr, Kind::Earned),
    company(
        Tool::ArticlesCases,
        "articles_cases",
        Platform::Site,
        Kind::Owned,
    ),
    company(
        Tool::YandexBusiness,
        "yandex_business",
        Platform::Yandex,
        Kind::Owned,
    ),
    company(
        Tool::GoogleBusiness,
        "google_business",
        Platform::Google,
        Kind::Owned,
    ),
    company(Tool::OnlineChat, "online_chat", Platform::Site, Kind::Owned),
    company(
        Tool::OnlinePayment,
        "online_payment",
        Platform::Site,
        Kind::Owned,
    ),
    company(
        Tool::AbandonedCart,
        "abandoned_cart",
        Platform::Email,
        Kind::Owned,
    ),
    company(
        Tool::ReviewCollection,
        "review_collection",
        Platform::Yandex,
        Kind::Owned,
    ),
    company(Tool::Referral, "referral", Platform::Retention, Kind::Owned),
    company(Tool::Loyalty, "loyalty", Platform::Retention, Kind::Owned),
];

pub fn def_of(tool: Tool) -> &'static ToolDef {
    TOOLS
        .iter()
        .find(|d| d.tool == tool)
        .expect("every tool has a definition")
}

/// The category of a tool: both organic search consoles under «Органический поиск», else by kind.
pub fn category(tool: Tool) -> Category {
    if matches!(tool, Tool::YandexOrganic | Tool::GoogleOrganic) {
        return Category::OrganicSearch;
    }
    match def_of(tool).kind {
        Kind::Paid => Category::Ads,
        Kind::Organic => Category::Content,
        Kind::Measurement => Category::Analytics,
        Kind::Earned => Category::Publications,
        Kind::Owned => Category::Services,
    }
}

/// «Яндекс Директ»: the placements shown inside one «Яндекс Директ» disclosure.
pub fn direct(tool: Tool) -> bool {
    matches!(tool, Tool::YandexSearch | Tool::YandexRsya)
}

/// Yandex tools outside the «Яндекс» group, listed after the groups (Метрика, Яндекс Бизнес, Сбор отзывов).
pub fn separate(tool: Tool) -> bool {
    def_of(tool).platform == Platform::Yandex && tool != Tool::YandexOrganic && !direct(tool)
}

/// A tool is shown unless Gate 0 switched it off (`marketing_view::disabled_tools`).
pub fn visible(tool: Tool, disabled: &BTreeSet<String>) -> bool {
    !disabled.contains(&id_key(def_of(tool).id))
}

/// The import state: «Загружено» once the scope holds an import of the tool, else «Не загружено»; «Поиск» shows no
/// state (its workspace has its own).
pub fn import_status(tool: Tool, loaded: bool) -> Option<ImportStatus> {
    (tool != Tool::YandexSearch).then_some(if loaded {
        ImportStatus::Loaded
    } else {
        ImportStatus::NotLoaded
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryGroup {
    pub category: Category,
    /// The «Яндекс Директ» placements (Поиск, РСЯ), shown first in one disclosure.
    pub direct: Vec<Tool>,
    pub tools: Vec<Tool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformGroup {
    pub platform: Platform,
    pub categories: Vec<CategoryGroup>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Catalog {
    pub groups: Vec<PlatformGroup>,
    /// Shown after the groups, each on its own.
    pub separate: Vec<Tool>,
}

/// The catalogue of a scope: its visible tools by platform (first-appearance order) and category (first-appearance
/// order; «Яндекс» always «Реклама», «Органический поиск»). A platform without visible tools is not listed.
pub fn catalog(scope: Scope, disabled: &BTreeSet<String>) -> Catalog {
    let mut out = Catalog::default();
    let tools = TOOLS
        .iter()
        .filter(|d| (scope == Scope::Company || !d.company_only) && visible(d.tool, disabled));
    for d in tools {
        if separate(d.tool) {
            out.separate.push(d.tool);
            continue;
        }
        let group = match out.groups.iter().position(|g| g.platform == d.platform) {
            Some(i) => &mut out.groups[i],
            None => {
                out.groups.push(PlatformGroup {
                    platform: d.platform,
                    categories: Vec::new(),
                });
                out.groups.last_mut().expect("just pushed")
            }
        };
        let category = category(d.tool);
        let entry = match group.categories.iter().position(|c| c.category == category) {
            Some(i) => &mut group.categories[i],
            None => {
                group.categories.push(CategoryGroup {
                    category,
                    direct: Vec::new(),
                    tools: Vec::new(),
                });
                group.categories.last_mut().expect("just pushed")
            }
        };
        if direct(d.tool) {
            entry.direct.push(d.tool);
        } else {
            entry.tools.push(d.tool);
        }
    }
    for g in &mut out.groups {
        if g.platform == Platform::Yandex {
            g.categories.sort_by_key(|c| c.category != Category::Ads);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn platforms(c: &Catalog) -> Vec<Platform> {
        c.groups.iter().map(|g| g.platform).collect()
    }

    fn group(c: &Catalog, p: Platform) -> &PlatformGroup {
        c.groups.iter().find(|g| g.platform == p).unwrap()
    }

    fn off(keys: &[&str]) -> BTreeSet<String> {
        keys.iter().map(|k| (*k).to_owned()).collect()
    }

    #[test]
    fn tool_catalogue_company_groups_in_live_order() {
        let c = catalog(Scope::Company, &BTreeSet::new());
        use Platform::*;
        assert_eq!(
            platforms(&c),
            [
                Google, Yandex, Meta, Vk, Telegram, Email, Site, Pr, Retention
            ]
        );
        assert_eq!(
            c.separate,
            [
                Tool::YandexMetrika,
                Tool::YandexBusiness,
                Tool::ReviewCollection
            ]
        );
        let google = group(&c, Google);
        use Category::*;
        assert_eq!(
            google
                .categories
                .iter()
                .map(|c| (c.category, c.tools.clone()))
                .collect::<Vec<_>>(),
            [
                (Analytics, vec![Tool::GoogleAnalytics]),
                (
                    Ads,
                    vec![Tool::GoogleSearch, Tool::GoogleDisplay, Tool::YoutubeVideo]
                ),
                (OrganicSearch, vec![Tool::GoogleOrganic]),
                (Content, vec![Tool::YoutubeContent]),
                (Services, vec![Tool::GoogleBusiness]),
            ]
        );
        let yandex = group(&c, Yandex);
        assert_eq!(yandex.categories.len(), 2);
        assert_eq!(yandex.categories[0].category, Ads);
        assert_eq!(
            yandex.categories[0].direct,
            [Tool::YandexSearch, Tool::YandexRsya]
        );
        assert!(yandex.categories[0].tools.is_empty());
        assert_eq!(yandex.categories[1].tools, [Tool::YandexOrganic]);
        assert_eq!(
            group(&c, Site).categories[0].tools,
            [
                Tool::Site,
                Tool::ArticlesCases,
                Tool::OnlineChat,
                Tool::OnlinePayment
            ]
        );
        assert_eq!(
            group(&c, Email).categories[0].tools,
            [Tool::Email, Tool::AbandonedCart]
        );
        assert_eq!(group(&c, Pr).categories[0].category, Publications);
        assert_eq!(
            group(&c, Telegram)
                .categories
                .iter()
                .map(|c| c.category)
                .collect::<Vec<_>>(),
            [Ads, Content]
        );
    }

    #[test]
    fn tool_catalogue_product_scope_has_no_company_tools() {
        let c = catalog(Scope::Product, &BTreeSet::new());
        use Platform::*;
        assert_eq!(
            platforms(&c),
            [Google, Yandex, Meta, Vk, Telegram, Email, Site, Pr]
        );
        assert_eq!(c.separate, [Tool::YandexMetrika]);
        assert_eq!(group(&c, Google).categories.len(), 4);
        assert_eq!(group(&c, Site).categories[0].tools, [Tool::Site]);
    }

    #[test]
    fn tool_catalogue_hides_tools_gate0_switched_off() {
        // Meta switched off: the group goes; Директ off: Поиск and РСЯ go, «Органический поиск» stays.
        let disabled = off(&[
            "meta_ads",
            "instagram_content",
            "facebook_content",
            "yandex_search",
            "yandex_rsya",
            "google_search",
        ]);
        let c = catalog(Scope::Company, &disabled);
        assert!(!platforms(&c).contains(&Platform::Meta));
        let yandex = group(&c, Platform::Yandex);
        assert_eq!(yandex.categories.len(), 1);
        assert_eq!(yandex.categories[0].category, Category::OrganicSearch);
        // `google_search` is its own key, not «google search» (= Search Console).
        let google = group(&c, Platform::Google);
        assert_eq!(
            google.categories[1].tools,
            [Tool::GoogleDisplay, Tool::YoutubeVideo]
        );
        assert!(
            google
                .categories
                .iter()
                .any(|c| c.tools == [Tool::GoogleOrganic])
        );
        // Company 5A tools follow their own keys.
        let c = catalog(
            Scope::Company,
            &off(&["yandex_business", "referral", "loyalty"]),
        );
        assert_eq!(c.separate, [Tool::YandexMetrika, Tool::ReviewCollection]);
        assert!(!platforms(&c).contains(&Platform::Retention));
    }

    #[test]
    fn tool_catalogue_import_status_loaded_after_an_import() {
        assert_eq!(import_status(Tool::YandexSearch, false), None);
        assert_eq!(
            import_status(Tool::YandexRsya, false),
            Some(ImportStatus::NotLoaded)
        );
        assert_eq!(
            import_status(Tool::Loyalty, true),
            Some(ImportStatus::Loaded)
        );
    }
}

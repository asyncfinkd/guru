//! Gate 3 «Реализация» · company 5A tools (docs/domain/02-gates-3-5.md «Company 5A tools»): eleven tool cards
//! (PR-публикации … Сбор отзывов), each with its 5A stage, service, status and — for the tools whose service
//! «требует выбора» — a chosen service. The cards are grouped as on live under «Инструменты реализации».

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::marketing::{ChannelRow, ToolStatus};
use crate::marketing_view::tool_key;
use crate::platform::Platform;
use crate::text::{self, TextError};

/// The longest chosen service name.
pub const SERVICE_MAX_CHARS: usize = 200;

/// Kotler's 5A stage of a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ToolStage)]
pub enum Stage {
    Aware,
    Appeal,
    Ask,
    Act,
    Advocate,
}

/// A company 5A tool, in live (stage) order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ImplementationTool)]
pub enum Tool {
    PrPublications,
    ArticlesCases,
    YandexOrganization,
    GoogleOrganization,
    OnlineChat,
    OnlinePayment,
    AbandonedCart,
    EmailCrm,
    ReviewCollection,
    Referral,
    Loyalty,
}

/// «… · Инструменты реализации»: the group a tool is shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ImplementationToolGroup)]
pub enum Group {
    /// «PR / публикации».
    Pr,
    /// «Блог / SEO-статья».
    Article,
    /// «Карточки организации».
    Cards,
    /// «Чат / онлайн-оплата».
    Site,
    /// «Брошенная корзина».
    Cart,
    /// «Email-рассылка».
    Email,
    /// «Сбор отзывов».
    Reviews,
    /// «Лояльность / рекомендации».
    Loyalty,
}

/// The order of the groups: the order their first tools take in the 5A stages.
pub const GROUPS: [Group; 8] = [
    Group::Pr,
    Group::Article,
    Group::Cards,
    Group::Site,
    Group::Cart,
    Group::Email,
    Group::Reviews,
    Group::Loyalty,
];

pub struct ToolDef {
    pub tool: Tool,
    /// The legacy tool id (`pr_publications`, …), also its key for the Gate 0 visibility.
    pub id: &'static str,
    pub stage: Stage,
    pub group: Group,
    /// «Сервис требует выбора»: the card has a «Сервис» field.
    pub choose_service: bool,
    /// Gate 0 channel rows this tool serves (matched on «канал платформа тип»).
    pub channel: Option<&'static str>,
}

const fn def(
    tool: Tool,
    id: &'static str,
    stage: Stage,
    group: Group,
    choose_service: bool,
    channel: Option<&'static str>,
) -> ToolDef {
    ToolDef {
        tool,
        id,
        stage,
        group,
        choose_service,
        channel,
    }
}

pub const TOOLS: [ToolDef; 11] = [
    def(
        Tool::PrPublications,
        "pr_publications",
        Stage::Aware,
        Group::Pr,
        true,
        Some(r"(?i)(?:^|\s)pr(?:\s|$)|pr-публикац|пиар"),
    ),
    def(
        Tool::ArticlesCases,
        "articles_cases",
        Stage::Appeal,
        Group::Article,
        false,
        None,
    ),
    def(
        Tool::YandexOrganization,
        "yandex_organization",
        Stage::Ask,
        Group::Cards,
        false,
        Some(r"(?i)яндекс.*(?:бизнес|карты)|yandex.*(?:business|maps)"),
    ),
    def(
        Tool::GoogleOrganization,
        "google_organization",
        Stage::Ask,
        Group::Cards,
        false,
        Some(r"(?i)google.*business"),
    ),
    def(
        Tool::OnlineChat,
        "online_chat",
        Stage::Ask,
        Group::Site,
        false,
        None,
    ),
    def(
        Tool::OnlinePayment,
        "online_payment",
        Stage::Act,
        Group::Site,
        false,
        None,
    ),
    def(
        Tool::AbandonedCart,
        "abandoned_cart",
        Stage::Act,
        Group::Cart,
        true,
        None,
    ),
    def(
        Tool::EmailCrm,
        "email_crm",
        Stage::Advocate,
        Group::Email,
        false,
        Some(r"(?i)email|e-mail|unisender|рассылк"),
    ),
    def(
        Tool::ReviewCollection,
        "review_collection",
        Stage::Advocate,
        Group::Reviews,
        false,
        Some(r"(?i)яндекс.*(?:карты|отзывы)"),
    ),
    def(
        Tool::Referral,
        "referral",
        Stage::Advocate,
        Group::Loyalty,
        false,
        None,
    ),
    def(
        Tool::Loyalty,
        "loyalty",
        Stage::Advocate,
        Group::Loyalty,
        true,
        None,
    ),
];

pub fn def_of(tool: Tool) -> &'static ToolDef {
    TOOLS
        .iter()
        .find(|d| d.tool == tool)
        .expect("every tool has a definition")
}

/// The card's status pill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ImplementationToolStatus)]
pub enum Status {
    /// «Нет реализации».
    NoImplementation,
    /// «Не начато».
    NotStarted,
    /// «Готово».
    Ready,
    /// «Не требуется».
    NotNeeded,
}

static CHANNEL_PATTERNS: LazyLock<Vec<Option<Regex>>> = LazyLock::new(|| {
    TOOLS
        .iter()
        .map(|d| {
            d.channel
                .map(|p| Regex::new(p).expect("valid tool channel pattern"))
        })
        .collect()
});

fn channel_text(row: &ChannelRow) -> String {
    [&row.channel, &row.platform, &row.kind]
        .into_iter()
        .filter(|s| !s.is_empty())
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The Gate 0 channel rows a tool serves.
pub fn served_channels(tool: Tool, channels: &[ChannelRow]) -> Vec<&ChannelRow> {
    let index = TOOLS.iter().position(|d| d.tool == tool).unwrap_or(0);
    match &CHANNEL_PATTERNS[index] {
        Some(re) => channels
            .iter()
            .filter(|row| re.is_match(&channel_text(row)))
            .collect(),
        None => Vec::new(),
    }
}

/// A tool is shown unless Gate 0 switched it off (`marketing_view::disabled_tools`).
pub fn visible(tool: Tool, disabled: &BTreeSet<String>) -> bool {
    !disabled.contains(&tool_key(def_of(tool).id))
}

/// The card status: «Не требуется» when every Gate 0 channel the tool serves is «Не требуется» (and there is at
/// least one); «Статьи / кейсы» follows its executor, the Gate 0 «Портфолио / кейсы» page (`portfolio_progress`:
/// ready with progress, else «Не начато»); every other tool «Нет реализации».
pub fn status(tool: Tool, channels: &[ChannelRow], portfolio_progress: bool) -> Status {
    let served = served_channels(tool, channels);
    if !served.is_empty()
        && served
            .iter()
            .all(|row| row.status == Some(ToolStatus::NotNeeded))
    {
        return Status::NotNeeded;
    }
    if tool == Tool::ArticlesCases {
        return if portfolio_progress {
            Status::Ready
        } else {
            Status::NotStarted
        };
    }
    Status::NoImplementation
}

/// Name of the Gate 0 «Платформа» page that executes «Статьи / кейсы».
pub const PORTFOLIO_PAGE_NAME: &str = "Портфолио / кейсы";

/// Progress of the executor of «Статьи / кейсы»: the first page added by hand to Gate 0 «Платформа» (either group)
/// whose trimmed name is exactly «Портфолио / кейсы» has a URL. No such page → no progress.
pub fn portfolio_progress(platform: &Platform) -> bool {
    platform
        .pages
        .iter()
        .find(|page| page.name.trim() == PORTFOLIO_PAGE_NAME)
        .is_some_and(|page| !page.url.trim().is_empty())
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum ToolError {
    #[error("this tool has a fixed service")]
    FixedService,
    #[error("service: {0}")]
    Text(TextError),
}

/// «Сервис»: trimmed, up to 200 characters; empty clears the choice (the card shows the default service again).
pub fn service(tool: Tool, raw: Option<&str>) -> Result<Option<String>, ToolError> {
    if !def_of(tool).choose_service {
        return Err(ToolError::FixedService);
    }
    text::optional_text(raw, SERVICE_MAX_CHARS).map_err(ToolError::Text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marketing::{ChannelEntry, InfraEntry, channel_rows, infra_rows};
    use crate::marketing_view::disabled_tools;

    fn channels(statuses: &[(&str, ToolStatus)]) -> Vec<ChannelRow> {
        channel_rows(
            &statuses
                .iter()
                .map(|(key, s)| ChannelEntry {
                    key: Some((*key).into()),
                    status: Some(*s),
                    ..Default::default()
                })
                .collect::<Vec<_>>(),
        )
    }

    fn custom(platform: &str, status: ToolStatus) -> ChannelEntry {
        ChannelEntry {
            channel: Some("PR".into()),
            platform: Some(platform.into()),
            status: Some(status),
            ..Default::default()
        }
    }

    #[test]
    fn company_5a_tools_order_and_groups() {
        let ids: Vec<&str> = TOOLS.iter().map(|d| d.id).collect();
        assert_eq!(
            ids,
            [
                "pr_publications",
                "articles_cases",
                "yandex_organization",
                "google_organization",
                "online_chat",
                "online_payment",
                "abandoned_cart",
                "email_crm",
                "review_collection",
                "referral",
                "loyalty"
            ]
        );
        // Groups appear in the order of their first tool.
        let mut seen: Vec<Group> = Vec::new();
        for d in &TOOLS {
            if !seen.contains(&d.group) {
                seen.push(d.group);
            }
        }
        assert_eq!(seen, GROUPS);
        let choose: Vec<Tool> = TOOLS
            .iter()
            .filter(|d| d.choose_service)
            .map(|d| d.tool)
            .collect();
        assert_eq!(
            choose,
            [Tool::PrPublications, Tool::AbandonedCart, Tool::Loyalty]
        );
    }

    #[test]
    fn company_5a_tools_status_without_gate0() {
        let rows = channels(&[]);
        assert_eq!(
            status(Tool::PrPublications, &rows, false),
            Status::NoImplementation
        );
        assert_eq!(
            status(Tool::YandexOrganization, &rows, false),
            Status::NoImplementation
        );
        assert_eq!(
            status(Tool::ArticlesCases, &rows, false),
            Status::NotStarted
        );
        assert_eq!(status(Tool::ArticlesCases, &rows, true), Status::Ready);
    }

    /// «Company 5A tools» → «Status»: «Статьи / кейсы» follows the Gate 0 «Портфолио / кейсы» page.
    #[test]
    fn company_5a_tools_status_articles_cases_executor() {
        use crate::platform::{CustomPage, PageGroup, PageType};
        let page = |name: &str, group: PageGroup, url: &str| CustomPage {
            id: uuid::Uuid::nil(),
            name: name.into(),
            group,
            page_type: PageType::Landing,
            category_id: None,
            url: url.into(),
        };
        let with = |pages: Vec<CustomPage>| Platform {
            pages,
            ..Default::default()
        };
        assert!(!portfolio_progress(&Platform::default()));
        // A page of that name without a URL: no progress.
        assert!(!portfolio_progress(&with(vec![page(
            "Портфолио / кейсы",
            PageGroup::Conversion,
            " "
        )])));
        // Name trimmed; either group counts.
        assert!(portfolio_progress(&with(vec![page(
            "  Портфолио / кейсы ",
            PageGroup::Conversion,
            "https://a.ru/cases"
        )])));
        assert!(portfolio_progress(&with(vec![page(
            "Портфолио / кейсы",
            PageGroup::Commercial,
            "/cases"
        )])));
        // Other names do not count (exact match, case included).
        assert!(!portfolio_progress(&with(vec![
            page("Портфолио", PageGroup::Conversion, "/p"),
            page("портфолио / кейсы", PageGroup::Conversion, "/p"),
        ])));
        // Only the first page of that name is read.
        assert!(!portfolio_progress(&with(vec![
            page("Портфолио / кейсы", PageGroup::Conversion, ""),
            page("Портфолио / кейсы", PageGroup::Conversion, "/cases"),
        ])));
        let rows = channels(&[]);
        let progress = portfolio_progress(&with(vec![page(
            "Портфолио / кейсы",
            PageGroup::Conversion,
            "/cases",
        )]));
        assert_eq!(status(Tool::ArticlesCases, &rows, progress), Status::Ready);
    }

    #[test]
    fn company_5a_tools_not_needed_when_every_served_channel_is() {
        // «Яндекс Карты» serves both the Yandex organization card and the review collection.
        let rows = channels(&[("yandex-maps", ToolStatus::NotNeeded)]);
        assert_eq!(
            served_channels(Tool::ReviewCollection, &rows).len(),
            1,
            "Геосервисы Яндекс Карты Карточка организации"
        );
        assert_eq!(
            status(Tool::YandexOrganization, &rows, false),
            Status::NotNeeded
        );
        assert_eq!(
            status(Tool::ReviewCollection, &rows, false),
            Status::NotNeeded
        );
        assert_eq!(
            status(Tool::GoogleOrganization, &rows, false),
            Status::NoImplementation
        );
        // One served channel still in use keeps the tool.
        let mut stored = vec![custom("Пиар", ToolStatus::NotNeeded)];
        let rows = channel_rows(&stored);
        assert_eq!(
            status(Tool::PrPublications, &rows, false),
            Status::NotNeeded
        );
        stored.push(custom("PR", ToolStatus::Works));
        let rows = channel_rows(&stored);
        assert_eq!(
            status(Tool::PrPublications, &rows, false),
            Status::NoImplementation
        );
        // «PR» is matched as a word only.
        let prime = ChannelEntry {
            channel: Some("Канал".into()),
            platform: Some("Prime".into()),
            status: Some(ToolStatus::NotNeeded),
            ..Default::default()
        };
        let rows = channel_rows(&[prime]);
        assert_eq!(
            status(Tool::PrPublications, &rows, false),
            Status::NoImplementation
        );
    }

    #[test]
    fn company_5a_tools_visibility_follows_gate0() {
        let none = disabled_tools(&infra_rows(&[]), &channels(&[]));
        assert!(TOOLS.iter().all(|d| visible(d.tool, &none)));
        // «Яндекс Карты» switched off hides the Yandex organization card (key yandex_business).
        let rows = channels(&[("yandex-maps", ToolStatus::NotNeeded)]);
        let disabled = disabled_tools(&infra_rows(&[]), &rows);
        assert!(!visible(Tool::YandexOrganization, &disabled));
        assert!(visible(Tool::ReviewCollection, &disabled));
        // Google switched off as a family hides the Google Business card.
        let infra: Vec<InfraEntry> = ["ga4", "search-console", "google-ads"]
            .into_iter()
            .map(|key| InfraEntry {
                key: Some(key.into()),
                status: Some(ToolStatus::NotNeeded),
                ..Default::default()
            })
            .collect();
        let disabled = disabled_tools(&infra_rows(&infra), &channels(&[]));
        assert!(!visible(Tool::GoogleOrganization, &disabled));
        // An email row switched off hides «Email-рассылки» (key email) and, with the email family, the abandoned
        // cart letters that are not in use.
        let email = ChannelEntry {
            channel: Some("Email".into()),
            platform: Some("Email-рассылка".into()),
            status: Some(ToolStatus::NotNeeded),
            ..Default::default()
        };
        let disabled = disabled_tools(&infra_rows(&[]), &channel_rows(&[email]));
        assert!(!visible(Tool::EmailCrm, &disabled));
        assert!(!visible(Tool::AbandonedCart, &disabled));
        assert!(visible(Tool::Loyalty, &disabled));
    }

    #[test]
    fn company_5a_tools_service_choice() {
        assert_eq!(
            service(Tool::PrPublications, Some("  Pressfeed  ")),
            Ok(Some("Pressfeed".into()))
        );
        assert_eq!(service(Tool::Loyalty, Some("   ")), Ok(None));
        assert_eq!(service(Tool::AbandonedCart, None), Ok(None));
        assert_eq!(
            service(Tool::EmailCrm, Some("Mailchimp")),
            Err(ToolError::FixedService)
        );
        assert_eq!(
            service(Tool::Loyalty, Some(&"я".repeat(201))),
            Err(ToolError::Text(TextError::TooLong(200)))
        );
    }
}

//! Gate 3 «Реализация» · «Контент-план · Компания» «Единый план продвижения» (docs/domain/02-gates-3-5.md
//! «Контент-план · Компания»): the planning period, «Приоритеты продвижения», «Состав базового плана», the progress
//! against the base norm, and the three directions (Знакомство / Выбор / Удержание), each a table of content formats
//! and promotion activities with their topics, the chosen final message, the volume and the platforms. Activities are
//! planned per row and topic («Запланировать»); a planned activity can dock its tool group («Открыть инструмент»).
//! Every catalog product has its own plan («Контент-план · Продукт/Услуга», [`PlanScope::Product`]): the same model
//! with only the paid activities and the whole base norm.

use std::collections::BTreeSet;

use chrono::{Datelike, Duration, NaiveDate};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::implementation_message::Stage;
use crate::implementation_tools::Group;
use crate::marketing_view::tool_key;

/// «Количество»: whole periods, 1–999.
pub const PERIOD_MAX: u32 = 999;
/// Base norm per week: short vertical videos.
pub const VIDEO_WEEKLY: u32 = 2;
/// Base norm per week: the «Выбор» format (photo / case or carousel).
pub const CHOICE_WEEKLY: u32 = 1;
/// Base norm per week: SEO articles of the blog.
pub const ARTICLE_WEEKLY: u32 = 3;
/// The company's share of the base norm, in percent (the rest belongs to the products).
pub const COMPANY_SHARE: u32 = 40;

/// Whose plan it is: the company's or one catalog product's (docs «Контент-план · Продукт/Услуга»).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanScope {
    Company,
    Product,
}

/// The activities a product plan keeps (legacy `G4_PRODUCT_PROMOTION_ROWS_V1`): the paid ones. PR, the abandoned
/// cart, email and loyalty belong to the company.
pub const PRODUCT_ACTIVITIES: [Row; 3] = [Row::PaidReach, Row::PaidSearch, Row::Retarget];

/// «Единица периода».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PlanPeriodUnit)]
pub enum PeriodUnit {
    /// «Недели».
    #[default]
    Week,
    /// «Месяцы».
    Month,
    /// «Кварталы».
    Quarter,
    /// «Годы».
    Year,
}

impl PeriodUnit {
    pub const ALL: [PeriodUnit; 4] = [Self::Week, Self::Month, Self::Quarter, Self::Year];

    pub fn key(self) -> &'static str {
        match self {
            Self::Week => "week",
            Self::Month => "month",
            Self::Quarter => "quarter",
            Self::Year => "year",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|u| u.key() == s)
    }

    /// Weeks in one unit: a month is 52/12 weeks, a quarter 13, a year 52.
    pub fn weeks(self) -> f64 {
        match self {
            Self::Week => 1.0,
            Self::Month => 52.0 / 12.0,
            Self::Quarter => 13.0,
            Self::Year => 52.0,
        }
    }
}

/// «Приоритеты продвижения» (a view setting, not stored).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PlanPriority)]
pub enum Priority {
    /// «Обязательный минимум».
    #[default]
    Base,
    /// «Повышение эффективности».
    Improve,
    /// «Масштабирование».
    Scale,
    /// «Все форматы».
    All,
}

/// «Формат для этапа «Выбор»».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PlanBaseFormat)]
pub enum BaseFormat {
    /// «Фото / кейс».
    Case,
    /// «Карусель / подборка».
    Carousel,
}

impl BaseFormat {
    pub fn key(self) -> &'static str {
        match self {
            Self::Case => "case",
            Self::Carousel => "carousel",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Self::Case, Self::Carousel]
            .into_iter()
            .find(|f| f.key() == s)
    }

    pub fn row(self) -> Row {
        match self {
            Self::Case => Row::Case,
            Self::Carousel => Row::Carousel,
        }
    }
}

/// «Основная реклама».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PlanBaseAd)]
pub enum BaseAd {
    /// «Перфоманс-реклама».
    PaidSearch,
    /// «Охватная реклама».
    PaidReach,
    /// «Без платного запуска».
    None,
}

impl BaseAd {
    pub fn key(self) -> &'static str {
        match self {
            Self::PaidSearch => "paid_search",
            Self::PaidReach => "paid_reach",
            Self::None => "none",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Self::PaidSearch, Self::PaidReach, Self::None]
            .into_iter()
            .find(|a| a.key() == s)
    }

    fn row(self) -> Option<Row> {
        match self {
            Self::PaidSearch => Some(Row::PaidSearch),
            Self::PaidReach => Some(Row::PaidReach),
            Self::None => None,
        }
    }
}

/// Kotler's 5A stage of a content format (legacy: derived from its «Основная задача»).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage5a {
    Aware,
    Appeal,
    Ask,
    Act,
    Advocate,
}

/// A row of a direction table: one of the six content formats or one of the seven promotion activities.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as = PlanRow)]
pub enum Row {
    /// «Короткое вертикальное видео» (legacy `g4-smm-format-v298-1`).
    ShortVideo,
    /// «Фото / кейс» (`…-2`).
    Case,
    /// «Карусель / подборка» (`…-3`).
    Carousel,
    /// «Блог / SEO-статья» (`…-4`, «Экспертный текст / статья»).
    Article,
    /// «Stories» (`…-5`).
    Stories,
    /// «Длинное видео» (`…-6`).
    LongVideo,
    /// «PR / публикации».
    Pr,
    /// «Охватная реклама».
    PaidReach,
    /// «Перфоманс-реклама».
    PaidSearch,
    /// «Ретаргетинг».
    Retarget,
    /// «Брошенная корзина».
    Cart,
    /// «Email-рассылка».
    Email,
    /// «Лояльность / рекомендации».
    Loyalty,
}

/// The kind of a promotion activity («Собственные», «Платные», «Внешние»).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PlanActivityKind)]
pub enum Kind {
    Owned,
    Paid,
    External,
}

/// The six content formats in source order.
pub const FORMATS: [Row; 6] = [
    Row::ShortVideo,
    Row::Case,
    Row::Carousel,
    Row::Article,
    Row::Stories,
    Row::LongVideo,
];

/// The promotion activities in legacy order («Карточки организации», «Сбор отзывов», «Чат / онлайн-оплата» are
/// support rows that live in «Рекомендации по работе с инструментами», not in the plan).
pub const ACTIVITIES: [Row; 7] = [
    Row::Pr,
    Row::PaidReach,
    Row::PaidSearch,
    Row::Retarget,
    Row::Cart,
    Row::Email,
    Row::Loyalty,
];

impl Row {
    pub fn key(self) -> &'static str {
        match self {
            Row::ShortVideo => "short_video",
            Row::Case => "case",
            Row::Carousel => "carousel",
            Row::Article => "article",
            Row::Stories => "stories",
            Row::LongVideo => "long_video",
            Row::Pr => "pr",
            Row::PaidReach => "paid_reach",
            Row::PaidSearch => "paid_search",
            Row::Retarget => "retarget",
            Row::Cart => "cart",
            Row::Email => "email",
            Row::Loyalty => "loyalty",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        FORMATS.into_iter().chain(ACTIVITIES).find(|r| r.key() == s)
    }

    pub fn is_format(self) -> bool {
        FORMATS.contains(&self)
    }

    /// The activity kind; formats have none.
    pub fn kind(self) -> Option<Kind> {
        match self {
            Row::Pr => Some(Kind::External),
            Row::PaidReach | Row::PaidSearch | Row::Retarget => Some(Kind::Paid),
            Row::Cart | Row::Email | Row::Loyalty => Some(Kind::Owned),
            _ => None,
        }
    }

    /// The 5A stage of a format, from its «Основная задача»: «Охват, новая аудитория» → aware, «Объяснение,
    /// сохранения» → appeal, «Доверие, результат» / «Глубина, поиск, доверие» / «Глубокое раскрытие темы» → ask,
    /// «Удержание, контакт» → advocate.
    pub fn stage_5a(self) -> Option<Stage5a> {
        match self {
            Row::ShortVideo => Some(Stage5a::Aware),
            Row::Carousel => Some(Stage5a::Appeal),
            Row::Case | Row::Article | Row::LongVideo => Some(Stage5a::Ask),
            Row::Stories => Some(Stage5a::Advocate),
            _ => None,
        }
    }

    /// The direction (message stage) of the row: aware → Знакомство; appeal, ask, act → Выбор; advocate →
    /// Удержание. Activities carry their own.
    pub fn direction(self) -> Stage {
        match self {
            Row::Pr | Row::PaidReach => Stage::Discover,
            Row::PaidSearch | Row::Retarget | Row::Cart => Stage::Consider,
            Row::Email | Row::Loyalty => Stage::Return,
            format => match format.stage_5a() {
                Some(Stage5a::Aware) => Stage::Discover,
                Some(Stage5a::Advocate) => Stage::Return,
                _ => Stage::Consider,
            },
        }
    }

    /// The legacy id Gate 0 visibility is checked on (`guruMarketingToolVisible`).
    fn visibility_key(self) -> &'static str {
        match self {
            Row::Pr => "pr",
            Row::PaidReach => "paidReach",
            Row::PaidSearch => "paidSearch",
            Row::Retarget => "retarget",
            Row::Cart => "abandoned_cart",
            Row::Email => "email",
            Row::Loyalty => "loyalty",
            _ => "",
        }
    }

    /// The tool group «… · Инструменты реализации» an activity of this row docks («Открыть инструмент»). Paid rows
    /// have an inline campaign editor instead.
    pub fn tool_group(self) -> Option<Group> {
        match self {
            Row::Pr => Some(Group::Pr),
            Row::Cart => Some(Group::Cart),
            Row::Email => Some(Group::Email),
            Row::Loyalty => Some(Group::Loyalty),
            _ => None,
        }
    }
}

/// The groups an activity can dock.
pub const DOCKABLE: [Group; 4] = [Group::Pr, Group::Cart, Group::Email, Group::Loyalty];

pub fn group_key(group: Group) -> Option<&'static str> {
    match group {
        Group::Pr => Some("pr"),
        Group::Cart => Some("cart"),
        Group::Email => Some("email"),
        Group::Loyalty => Some("loyalty"),
        _ => None,
    }
}

pub fn parse_group(s: &str) -> Option<Group> {
    DOCKABLE.into_iter().find(|g| group_key(*g) == Some(s))
}

/// A topic of a row («Темы»).
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as = PlanTopic)]
pub enum Topic {
    /// «Проблема → решение».
    ProblemSolution,
    /// «До / после».
    BeforeAfter,
    /// «Полезное объяснение».
    UsefulExplanation,
    /// «Процесс / backstage».
    Backstage,
    /// «Кейс / результат».
    CaseResult,
    /// «Тренд / реактивный контент».
    Trend,
    /// «Инфоповод».
    Newsbreak,
    /// «Видео / баннер».
    VideoBanner,
    /// «Поисковое объявление».
    SearchAd,
    /// «Объявление в РСЯ».
    NetworkAd,
    /// «Товар / кейс».
    ProductCase,
    /// «Триггерное письмо».
    TriggerEmail,
    /// «Полезное сообщение».
    UsefulMessage,
    /// «Предложение после покупки».
    AfterPurchaseOffer,
}

const ALL_TOPICS: [Topic; 14] = [
    Topic::ProblemSolution,
    Topic::BeforeAfter,
    Topic::UsefulExplanation,
    Topic::Backstage,
    Topic::CaseResult,
    Topic::Trend,
    Topic::Newsbreak,
    Topic::VideoBanner,
    Topic::SearchAd,
    Topic::NetworkAd,
    Topic::ProductCase,
    Topic::TriggerEmail,
    Topic::UsefulMessage,
    Topic::AfterPurchaseOffer,
];

impl Topic {
    pub fn key(self) -> &'static str {
        match self {
            Topic::ProblemSolution => "problem_solution",
            Topic::BeforeAfter => "before_after",
            Topic::UsefulExplanation => "useful_explanation",
            Topic::Backstage => "backstage",
            Topic::CaseResult => "case_result",
            Topic::Trend => "trend",
            Topic::Newsbreak => "newsbreak",
            Topic::VideoBanner => "video_banner",
            Topic::SearchAd => "search_ad",
            Topic::NetworkAd => "network_ad",
            Topic::ProductCase => "product_case",
            Topic::TriggerEmail => "trigger_email",
            Topic::UsefulMessage => "useful_message",
            Topic::AfterPurchaseOffer => "after_purchase_offer",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        ALL_TOPICS.into_iter().find(|t| t.key() == s)
    }
}

/// The topics of a row, in display order. «Перфоманс-реклама» shows «Поисковое объявление» unless Gate 0 switched
/// Yandex Search off and «Объявление в РСЯ» unless it switched РСЯ off.
pub fn topics(row: Row, disabled: &BTreeSet<String>) -> Vec<Topic> {
    use Topic::*;
    match row {
        Row::ShortVideo => vec![Trend, UsefulExplanation, Backstage, CaseResult],
        Row::Carousel => vec![UsefulExplanation, ProblemSolution, CaseResult],
        Row::Case => vec![CaseResult, BeforeAfter],
        Row::Article => vec![ProblemSolution, UsefulExplanation, CaseResult],
        Row::LongVideo | Row::Stories => vec![Backstage],
        Row::Pr => vec![Newsbreak],
        Row::PaidReach => vec![VideoBanner],
        Row::PaidSearch => [(SearchAd, "yandex_search"), (NetworkAd, "yandex_rsya")]
            .into_iter()
            .filter(|(_, key)| !disabled.contains(*key))
            .map(|(t, _)| t)
            .collect(),
        Row::Retarget => vec![ProductCase],
        Row::Cart => vec![TriggerEmail],
        Row::Email => vec![UsefulMessage],
        Row::Loyalty => vec![AfterPurchaseOffer],
    }
}

/// A platform of a content format («Площадки»).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PlanPlatform)]
pub enum Platform {
    VkClips,
    RutubeShorts,
    InstagramReels,
    Tiktok,
    YoutubeShorts,
    Vk,
    Telegram,
    Max,
    Instagram,
    Dzen,
    VkVideo,
    Rutube,
    Youtube,
    /// «Блог / Tilda Потоки» (always listed for the blog row).
    TildaBlog,
    VkAds,
    YandexRsya,
}

impl Platform {
    /// The Gate 0 content tool the platform belongs to (legacy `g4MarketingContentTool`).
    fn content_tool(self) -> Option<&'static str> {
        Some(match self {
            Platform::VkClips | Platform::Vk | Platform::VkVideo => "vk_content",
            Platform::Telegram => "telegram_content",
            Platform::InstagramReels | Platform::Instagram => "instagram",
            Platform::RutubeShorts | Platform::Rutube => "rutube",
            Platform::YoutubeShorts | Platform::Youtube => "youtube",
            Platform::Tiktok => "tiktok",
            Platform::Max => "max",
            Platform::Dzen => "dzen",
            Platform::VkAds => "vk_ads",
            Platform::YandexRsya => "yandex_rsya",
            Platform::TildaBlog => return None,
        })
    }
}

/// The platforms of a format (the format × platform matrix) that Gate 0 did not switch off; the blog row adds
/// «Блог / Tilda Потоки». Paid reach uses the enabled ad placements.
pub fn platforms(row: Row, disabled: &BTreeSet<String>) -> Vec<Platform> {
    use Platform::*;
    let all: &[Platform] = match row {
        Row::ShortVideo => &[VkClips, RutubeShorts, InstagramReels, Tiktok, YoutubeShorts],
        Row::Case => &[Vk, Telegram, Max, Instagram],
        Row::Carousel => &[Vk, Instagram],
        Row::Article => &[Dzen, Telegram, Vk, Max],
        Row::Stories => &[Vk, Telegram, Instagram],
        Row::LongVideo => &[VkVideo, Rutube, Youtube],
        Row::PaidReach => &[VkAds, YandexRsya],
        _ => &[],
    };
    let mut out: Vec<Platform> = all
        .iter()
        .copied()
        .filter(|p| {
            p.content_tool()
                .is_none_or(|tool| !disabled.contains(&tool_key(tool)))
        })
        .collect();
    if row == Row::Article {
        out.push(TildaBlog);
    }
    out
}

/// An activity row is left out of the plan when Gate 0 switched its tool off; «Перфоманс-реклама» also when both
/// Yandex Search and РСЯ are off; a product plan also leaves out every activity but the paid ones (legacy
/// `g4PromotionExcludedV1`). Formats are never left out.
pub fn excluded(row: Row, scope: PlanScope, disabled: &BTreeSet<String>) -> bool {
    if row.is_format() {
        return false;
    }
    if scope == PlanScope::Product && !PRODUCT_ACTIVITIES.contains(&row) {
        return true;
    }
    if disabled.contains(&tool_key(row.visibility_key())) {
        return true;
    }
    match row {
        Row::PaidReach => platforms(row, disabled).is_empty(),
        Row::PaidSearch => topics(row, disabled).is_empty(),
        _ => false,
    }
}

/// The saved «Состав базового плана» resolved: the «Выбор» format and the main ad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Base {
    pub format: BaseFormat,
    pub ad: BaseAd,
}

/// docs «Состав базового плана»: the saved format, else «Фото / кейс» — or «Карусель / подборка» when the case
/// format has no platform left and the carousel has one. The saved ad, else «Перфоманс-реклама» (the legacy
/// default from paid campaign budgets, Gate 0 channels and the brand goal is not ported).
pub fn base(format: Option<BaseFormat>, ad: Option<BaseAd>, disabled: &BTreeSet<String>) -> Base {
    let usable = |row: Row| !platforms(row, disabled).is_empty();
    let format = format.unwrap_or(if !usable(Row::Case) && usable(Row::Carousel) {
        BaseFormat::Carousel
    } else {
        BaseFormat::Case
    });
    Base {
        format,
        ad: ad.unwrap_or(BaseAd::PaidSearch),
    }
}

/// «Базовый план» (else «Дополнительно»): the short video, the blog, the chosen «Выбор» format and main ad; in
/// «Обязательный минимум» also «Охватная реклама».
pub fn is_base(row: Row, base: Base, priority: Priority) -> bool {
    row == Row::ShortVideo
        || row == Row::Article
        || row == base.format.row()
        || Some(row) == base.ad.row()
        || (priority == Priority::Base && row == Row::PaidReach)
}

/// Whether a row (and the activities planned in it) is shown for the priority: «Обязательный минимум» — the base
/// rows; «Повышение эффективности» — the additional rows plus the short video and «Охватная реклама»;
/// «Масштабирование» — none; «Все форматы» — all.
pub fn visible(row: Row, base: Base, priority: Priority) -> bool {
    let is_base = is_base(row, base, priority);
    match priority {
        Priority::Scale => false,
        Priority::All => true,
        Priority::Base => is_base,
        Priority::Improve => !is_base || row == Row::ShortVideo || row == Row::PaidReach,
    }
}

/// A line of «Объём контента»; `n` fills the numbered texts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = PlanVolumeLine)]
pub struct VolumeLine {
    pub text: VolumeText,
    pub n: u32,
}

/// The texts of «Объём контента».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PlanVolumeText)]
pub enum VolumeText {
    /// «N за период».
    PerPeriod,
    /// «До N за период».
    UpToPerPeriod,
    /// «N активных дней за период».
    ActiveDaysPerPeriod,
    /// «N в неделю».
    PerWeek,
    /// «+1 в неделю при недостаточном охвате».
    PlusOneWeekly,
    /// «3 статьи в неделю».
    ArticlesPerWeek,
    /// «3 активных дня в неделю».
    ActiveDaysPerWeek,
    /// «1 в месяц».
    OncePerMonth,
    /// «1–2 в месяц».
    OneTwoPerMonth,
    /// «При необходимости».
    IfNeeded,
    /// «При наличии согласий».
    WithConsents,
    /// «При готовности и бюджете».
    WhenReady,
    /// «Доступен черновик».
    DraftAvailable,
    /// «По медиаплану».
    MediaPlan,
    /// «Яндекс: от 14 дней для оплаты за просмотры».
    ReachNote,
    /// «ЕПК: контроль через 14–21 день».
    SearchNote,
    /// «При подходящей аудитории».
    AudienceNote,
    /// «По инфоповоду».
    ByNewsbreak,
    /// «По событию».
    ByEvent,
    /// Empty.
    None,
}

fn line(text: VolumeText, n: u32) -> VolumeLine {
    VolumeLine { text, n }
}

fn per_period(weeks: f64, weekly: u32) -> u32 {
    (weeks * f64::from(weekly)).round() as u32
}

/// docs «Объём контента»: the value and the note of a row for the priority and the period length in weeks.
pub fn volume(row: Row, base: Base, priority: Priority, weeks: f64) -> (VolumeLine, VolumeLine) {
    use VolumeText::*;
    let none = line(None, 0);
    match row {
        Row::ShortVideo if priority == Priority::Improve => (
            line(PerPeriod, per_period(weeks, VIDEO_WEEKLY + 1)),
            line(PlusOneWeekly, 0),
        ),
        Row::ShortVideo => (
            line(PerPeriod, per_period(weeks, VIDEO_WEEKLY)),
            line(PerWeek, VIDEO_WEEKLY),
        ),
        Row::Article => (
            line(ArticlesPerWeek, ARTICLE_WEEKLY),
            line(PerPeriod, per_period(weeks, ARTICLE_WEEKLY)),
        ),
        r if r == base.format.row() => (
            line(PerPeriod, per_period(weeks, CHOICE_WEEKLY)),
            line(PerWeek, CHOICE_WEEKLY),
        ),
        // A confirmed paid campaign (readiness and budget) would read «1 тестовая кампания»; paid campaign
        // settings are not ported, so the main ad always waits for them.
        r if Some(r) == base.ad.row() => (line(WhenReady, 0), line(DraftAvailable, 0)),
        Row::Case | Row::Carousel => (line(UpToPerPeriod, per_period(weeks, 1)), line(IfNeeded, 0)),
        Row::LongVideo => (line(OncePerMonth, 0), line(IfNeeded, 0)),
        Row::Stories => (
            line(ActiveDaysPerPeriod, per_period(weeks, 3)),
            line(ActiveDaysPerWeek, 0),
        ),
        Row::Email => (line(OneTwoPerMonth, 0), line(WithConsents, 0)),
        Row::PaidReach => (line(MediaPlan, 0), line(ReachNote, 0)),
        Row::PaidSearch => (line(MediaPlan, 0), line(SearchNote, 0)),
        Row::Retarget => (line(MediaPlan, 0), line(AudienceNote, 0)),
        Row::Pr => (line(ByNewsbreak, 0), none),
        Row::Cart | Row::Loyalty => (line(ByEvent, 0), none),
    }
}

/// The table order inside a direction: formats by 5A stage (aware, appeal, ask, act, advocate; source order within a
/// stage), then the activities of the direction.
pub fn direction_rows(direction: Stage) -> Vec<Row> {
    let order = |row: &Row| match row.stage_5a() {
        Some(Stage5a::Aware) => 0,
        Some(Stage5a::Appeal) => 1,
        Some(Stage5a::Ask) => 2,
        Some(Stage5a::Act) => 3,
        Some(Stage5a::Advocate) => 4,
        None => 5,
    };
    let mut formats: Vec<Row> = FORMATS
        .into_iter()
        .filter(|r| r.direction() == direction)
        .collect();
    formats.sort_by_key(order);
    formats
        .into_iter()
        .chain(
            ACTIVITIES
                .into_iter()
                .filter(|r| r.direction() == direction),
        )
        .collect()
}

/// «Период планирования»: from the Monday of the current week; months, quarters and years start at the first day
/// of the current month, quarter or year. `end` is the last day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Period {
    pub count: u32,
    pub unit: PeriodUnit,
    pub start: NaiveDate,
    pub end: NaiveDate,
    /// count × weeks of the unit; volumes are rounded against it.
    pub weeks: f64,
}

fn add_months(date: NaiveDate, months: u32) -> NaiveDate {
    let total = date.year() * 12 + date.month0() as i32 + months as i32;
    NaiveDate::from_ymd_opt(total.div_euclid(12), total.rem_euclid(12) as u32 + 1, 1)
        .expect("first day of a month")
}

/// docs «Период планирования».
pub fn period(count: u32, unit: PeriodUnit, today: NaiveDate) -> Period {
    let count = count.clamp(1, PERIOD_MAX);
    let monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
    let first = |month0: u32| NaiveDate::from_ymd_opt(monday.year(), month0 + 1, 1).expect("valid");
    let (start, after) = match unit {
        PeriodUnit::Week => (monday, monday + Duration::weeks(i64::from(count))),
        PeriodUnit::Month => {
            let start = first(monday.month0());
            (start, add_months(start, count))
        }
        PeriodUnit::Quarter => {
            let start = first(monday.month0() / 3 * 3);
            (start, add_months(start, count * 3))
        }
        PeriodUnit::Year => {
            let start = first(0);
            (start, add_months(start, count * 12))
        }
    };
    Period {
        count,
        unit,
        start,
        end: after - Duration::days(1),
        weeks: f64::from(count) * unit.weeks(),
    }
}

/// One line of the progress («Компания · 40%», «Продукт / Услуга · всего · 60%»; a product plan: «Продукт / Услуга ·
/// 100%»).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = PlanProgressLine)]
pub struct ProgressLine {
    /// «План».
    pub plan: u32,
    /// «Создано».
    pub created: u32,
    /// «Выполнено N%».
    pub percent: u32,
    /// «Осталось».
    pub remaining: u32,
    /// «Опубликовано».
    pub published: u32,
}

fn progress_line(plan: u32, created: u32, published: u32) -> ProgressLine {
    ProgressLine {
        plan,
        created,
        percent: if plan == 0 {
            100
        } else {
            (f64::from(created) * 100.0 / f64::from(plan)).round() as u32
        },
        remaining: plan.saturating_sub(created),
        published,
    }
}

/// «Базовая норма: N публикаций за период» and its split.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = PlanProgress)]
pub struct Progress {
    pub total: u32,
    /// «Компания · 40%»; `null` in a product plan.
    pub company: Option<ProgressLine>,
    /// «Продукт / Услуга · всего · 60%» in the company plan, «Продукт / Услуга · 100%» in a product plan.
    pub product: ProgressLine,
}

/// docs «Выполнение плана»: the base norm is the period's short videos (2 a week), «Выбор» format posts (1 a week)
/// and SEO articles (3 a week); the company plans 40% of it (rounded), the products the rest; a product plan
/// (docs «Контент-план · Продукт/Услуга») plans all of it on the product line. `created` and `published` count the
/// materials of each side made in the period.
pub fn progress(
    weeks: f64,
    scope: PlanScope,
    company: (u32, u32),
    product: (u32, u32),
) -> Progress {
    let total = per_period(weeks, VIDEO_WEEKLY)
        + per_period(weeks, CHOICE_WEEKLY)
        + per_period(weeks, ARTICLE_WEEKLY);
    let company_plan = match scope {
        PlanScope::Company => (f64::from(total) * f64::from(COMPANY_SHARE) / 100.0).round() as u32,
        PlanScope::Product => 0,
    };
    Progress {
        total,
        company: (scope == PlanScope::Company)
            .then(|| progress_line(company_plan, company.0, company.1)),
        product: progress_line(total - company_plan, product.0, product.1),
    }
}

/// The day a blog article counts for: its «Дата публикации» when it names a real day, else the day it was created
/// (from its time-ordered id).
pub fn article_day(publication_date: &str, id: Uuid) -> Option<NaiveDate> {
    crate::implementation_blog::day(publication_date).or_else(|| {
        let (secs, _) = id.get_timestamp()?.to_unix();
        chrono::DateTime::from_timestamp(i64::try_from(secs).ok()?, 0).map(|t| t.date_naive())
    })
}

/// A planned activity («Запланировать»).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    pub id: Uuid,
    pub row: Row,
    pub topic: Topic,
    /// The final message of the direction when the activity was planned.
    pub message: String,
    /// «Дата планирования».
    pub scheduled: Option<NaiveDate>,
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum PlanError {
    #[error("only promotion activities can be planned")]
    NotAnActivity,
    #[error("the row is switched off in Gate 0")]
    Excluded,
    #[error("the topic does not belong to the row")]
    UnknownTopic,
    #[error("choose the final message of the stage first")]
    NoMessage,
    #[error("this activity is already planned")]
    Duplicate,
    #[error("the planning period is 1–999 units")]
    PeriodOutOfRange,
    #[error("this activity has no tool to open")]
    NoTool,
}

/// An existing activity belongs to the active plan only while its row and topic are available.
pub fn activity_available(
    activity: &Activity,
    scope: PlanScope,
    disabled: &BTreeSet<String>,
) -> bool {
    !excluded(activity.row, scope, disabled)
        && topics(activity.row, disabled).contains(&activity.topic)
}

/// The activities of a row that the plan counts: «Перфоманс-реклама» only with its available topics.
pub fn row_activities<'a>(
    row: Row,
    activities: &'a [Activity],
    disabled: &BTreeSet<String>,
) -> Vec<&'a Activity> {
    let available = topics(row, disabled);
    activities
        .iter()
        .filter(|a| a.row == row && available.contains(&a.topic))
        .collect()
}

/// The activity of a row and topic for the current final message, if one is planned («Открыть активность» and the
/// topic's ✓).
pub fn existing<'a>(
    row: Row,
    topic: Topic,
    message: &str,
    activities: &'a [Activity],
) -> Option<&'a Activity> {
    activities
        .iter()
        .find(|a| a.row == row && a.topic == topic && a.message == message)
}

/// docs «Запланировать»: an activity row not left out of the plan, one of its topics and the chosen final message of
/// its direction (in a product plan: of the product's message); the same row, topic and message cannot be planned
/// twice. Returns the message the activity keeps.
pub fn plan(
    row: Row,
    topic: Topic,
    message: Option<&str>,
    activities: &[Activity],
    scope: PlanScope,
    disabled: &BTreeSet<String>,
) -> Result<String, PlanError> {
    if row.is_format() {
        return Err(PlanError::NotAnActivity);
    }
    if excluded(row, scope, disabled) {
        return Err(PlanError::Excluded);
    }
    if !topics(row, disabled).contains(&topic) {
        return Err(PlanError::UnknownTopic);
    }
    let message = message
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .ok_or(PlanError::NoMessage)?;
    if existing(row, topic, message, activities).is_some() {
        return Err(PlanError::Duplicate);
    }
    Ok(message.to_owned())
}

/// «Количество»: 1–999 whole units.
pub fn period_count(count: i64) -> Result<u32, PlanError> {
    u32::try_from(count)
        .ok()
        .filter(|c| (1..=PERIOD_MAX).contains(c))
        .ok_or(PlanError::PeriodOutOfRange)
}

/// «Открыть инструмент»: the group an activity docks, if its row has one.
pub fn dock_group(activity: &Activity) -> Result<Group, PlanError> {
    activity.row.tool_group().ok_or(PlanError::NoTool)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none() -> BTreeSet<String> {
        BTreeSet::new()
    }

    fn set(keys: &[&str]) -> BTreeSet<String> {
        keys.iter().map(|k| (*k).to_owned()).collect()
    }

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    const DEFAULT: Base = Base {
        format: BaseFormat::Case,
        ad: BaseAd::PaidSearch,
    };

    #[test]
    fn content_plan_direction_rows_follow_5a() {
        assert_eq!(
            direction_rows(Stage::Discover),
            [Row::ShortVideo, Row::Pr, Row::PaidReach]
        );
        assert_eq!(
            direction_rows(Stage::Consider),
            [
                Row::Carousel,
                Row::Case,
                Row::Article,
                Row::LongVideo,
                Row::PaidSearch,
                Row::Retarget,
                Row::Cart
            ]
        );
        assert_eq!(
            direction_rows(Stage::Return),
            [Row::Stories, Row::Email, Row::Loyalty]
        );
    }

    #[test]
    fn content_plan_priorities_visibility_and_level() {
        let shown = |p: Priority| -> Vec<Row> {
            Stage::ALL
                .into_iter()
                .flat_map(direction_rows)
                .filter(|r| visible(*r, DEFAULT, p))
                .collect()
        };
        // Live «Обязательный минимум»: video, «Охватная реклама», case, blog, «Перфоманс-реклама».
        assert_eq!(
            shown(Priority::Base),
            [
                Row::ShortVideo,
                Row::PaidReach,
                Row::Case,
                Row::Article,
                Row::PaidSearch
            ]
        );
        assert_eq!(
            shown(Priority::Improve),
            [
                Row::ShortVideo,
                Row::Pr,
                Row::PaidReach,
                Row::Carousel,
                Row::LongVideo,
                Row::Retarget,
                Row::Cart,
                Row::Stories,
                Row::Email,
                Row::Loyalty
            ]
        );
        assert!(shown(Priority::Scale).is_empty());
        assert_eq!(shown(Priority::All).len(), 13);
        assert!(is_base(Row::PaidReach, DEFAULT, Priority::Base));
        assert!(!is_base(Row::PaidReach, DEFAULT, Priority::All));
        let carousel = Base {
            format: BaseFormat::Carousel,
            ad: BaseAd::None,
        };
        assert!(is_base(Row::Carousel, carousel, Priority::All));
        assert!(!is_base(Row::Case, carousel, Priority::All));
        assert!(!is_base(Row::PaidSearch, carousel, Priority::All));
    }

    #[test]
    fn content_plan_volume_per_period() {
        use VolumeText::*;
        let v = |row, p, weeks| {
            let (a, b) = volume(row, DEFAULT, p, weeks);
            ((a.text, a.n), (b.text, b.n))
        };
        // One week, as on live.
        assert_eq!(
            v(Row::ShortVideo, Priority::Base, 1.0),
            ((PerPeriod, 2), (PerWeek, 2))
        );
        assert_eq!(
            v(Row::ShortVideo, Priority::Improve, 1.0),
            ((PerPeriod, 3), (PlusOneWeekly, 0))
        );
        assert_eq!(
            v(Row::Case, Priority::Base, 1.0),
            ((PerPeriod, 1), (PerWeek, 1))
        );
        assert_eq!(
            v(Row::Article, Priority::Base, 1.0),
            ((ArticlesPerWeek, 3), (PerPeriod, 3))
        );
        assert_eq!(
            v(Row::Carousel, Priority::All, 1.0),
            ((UpToPerPeriod, 1), (IfNeeded, 0))
        );
        assert_eq!(
            v(Row::Stories, Priority::All, 1.0),
            ((ActiveDaysPerPeriod, 3), (ActiveDaysPerWeek, 0))
        );
        assert_eq!(
            v(Row::PaidSearch, Priority::Base, 1.0),
            ((WhenReady, 0), (DraftAvailable, 0))
        );
        assert_eq!(
            v(Row::PaidReach, Priority::Base, 1.0),
            ((MediaPlan, 0), (ReachNote, 0))
        );
        assert_eq!(
            v(Row::Pr, Priority::All, 1.0),
            ((ByNewsbreak, 0), (None, 0))
        );
        // One month = 52/12 weeks: 8.67 → 9 videos, 13 articles.
        let month = period(1, PeriodUnit::Month, day("2026-12-06")).weeks;
        assert_eq!(v(Row::ShortVideo, Priority::Base, month).0, (PerPeriod, 9));
        assert_eq!(v(Row::Article, Priority::Base, month).1, (PerPeriod, 13));
        // A switched main ad moves the base row.
        let reach = Base {
            format: BaseFormat::Case,
            ad: BaseAd::PaidReach,
        };
        assert_eq!(
            volume(Row::PaidReach, reach, Priority::All, 1.0).0.text,
            WhenReady
        );
        assert_eq!(
            volume(Row::PaidSearch, reach, Priority::All, 1.0).1.text,
            SearchNote
        );
    }

    #[test]
    fn content_plan_planning_period() {
        // Sunday 6 December 2026: the week runs from Monday 30 November («30 ноябрь – 6 декабрь 2026»).
        let p = period(1, PeriodUnit::Week, day("2026-12-06"));
        assert_eq!(
            (p.start, p.end, p.weeks),
            (day("2026-11-30"), day("2026-12-06"), 1.0)
        );
        let p = period(2, PeriodUnit::Week, day("2026-12-07"));
        assert_eq!((p.start, p.end), (day("2026-12-07"), day("2026-12-20")));
        let p = period(1, PeriodUnit::Month, day("2026-12-06"));
        assert_eq!((p.start, p.end), (day("2026-11-01"), day("2026-11-30")));
        let p = period(2, PeriodUnit::Quarter, day("2026-12-09"));
        assert_eq!(
            (p.start, p.end, p.weeks),
            (day("2026-10-01"), day("2027-03-31"), 26.0)
        );
        let p = period(1, PeriodUnit::Year, day("2026-12-09"));
        assert_eq!((p.start, p.end), (day("2026-01-01"), day("2026-12-31")));
        assert_eq!(period_count(0), Err(PlanError::PeriodOutOfRange));
        assert_eq!(period_count(1000), Err(PlanError::PeriodOutOfRange));
        assert_eq!(period_count(999), Ok(999));
    }

    #[test]
    fn content_plan_progress_base_norm() {
        // One week: 2 + 1 + 3 = 6; company 40% → 2, products 4 (live).
        let p = progress(1.0, PlanScope::Company, (0, 0), (0, 0));
        assert_eq!(p.total, 6);
        assert_eq!(
            p.company,
            Some(ProgressLine {
                plan: 2,
                created: 0,
                percent: 0,
                remaining: 2,
                published: 0
            })
        );
        assert_eq!(p.product.plan, 4);
        let p = progress(1.0, PlanScope::Company, (3, 1), (0, 0));
        let company = p.company.unwrap();
        assert_eq!((company.percent, company.remaining), (150, 0));
        // Nothing planned reads 100%.
        assert_eq!(
            progress(0.0, PlanScope::Company, (0, 0), (0, 0))
                .product
                .percent,
            100
        );
    }

    #[test]
    fn content_plan_product_progress_whole_norm() {
        // «Контент-план · Продукт/Услуга»: one line «Продукт / Услуга · 100%» with the whole base norm (live: 6).
        let p = progress(1.0, PlanScope::Product, (5, 5), (0, 0));
        assert_eq!(p.company, Option::None);
        assert_eq!(
            p.product,
            ProgressLine {
                plan: 6,
                created: 0,
                percent: 0,
                remaining: 6,
                published: 0
            }
        );
        assert_eq!(
            progress(4.0, PlanScope::Product, (0, 0), (0, 0))
                .product
                .plan,
            24
        );
    }

    #[test]
    fn content_plan_product_activities() {
        // A product plan keeps the formats and only «Охватная реклама», «Перфоманс-реклама», «Ретаргетинг».
        for row in ACTIVITIES {
            assert_eq!(
                excluded(row, PlanScope::Product, &none()),
                !PRODUCT_ACTIVITIES.contains(&row),
                "{row:?}"
            );
            assert!(!excluded(row, PlanScope::Company, &none()));
        }
        assert!(
            FORMATS
                .iter()
                .all(|r| !excluded(*r, PlanScope::Product, &none()))
        );
        // Gate 0 visibility still applies.
        assert!(excluded(
            Row::Retarget,
            PlanScope::Product,
            &set(&["retarget"])
        ));
        assert_eq!(
            plan(
                Row::Pr,
                Topic::Newsbreak,
                Some("x"),
                &[],
                PlanScope::Product,
                &none()
            ),
            Err(PlanError::Excluded)
        );
        assert_eq!(
            plan(
                Row::Retarget,
                Topic::ProductCase,
                Some(" Маргарита "),
                &[],
                PlanScope::Product,
                &none()
            ),
            Ok("Маргарита".into())
        );
    }

    #[test]
    fn content_plan_base_composition() {
        assert_eq!(base(None, None, &none()), DEFAULT);
        // No platform left for the case format but one for the carousel → the carousel.
        let off = set(&["vk_content", "telegram_content", "max", "instagram_content"]);
        assert!(platforms(Row::Case, &off).is_empty());
        assert_eq!(base(None, None, &off).format, BaseFormat::Case);
        let off = set(&["telegram_content", "max"]);
        assert_eq!(
            platforms(Row::Case, &off),
            [Platform::Vk, Platform::Instagram]
        );
        assert_eq!(
            base(Some(BaseFormat::Carousel), Some(BaseAd::None), &none()),
            Base {
                format: BaseFormat::Carousel,
                ad: BaseAd::None
            }
        );
    }

    #[test]
    fn paid_reach_platforms_follow_gate_zero_in_both_plans() {
        for scope in [PlanScope::Company, PlanScope::Product] {
            for (disabled, expected) in [
                (none(), vec![Platform::VkAds, Platform::YandexRsya]),
                (set(&["vk_ads"]), vec![Platform::YandexRsya]),
                (set(&["yandex_rsya"]), vec![Platform::VkAds]),
                (set(&["vk_ads", "yandex_rsya"]), vec![]),
            ] {
                assert_eq!(platforms(Row::PaidReach, &disabled), expected);
                assert_eq!(
                    excluded(Row::PaidReach, scope, &disabled),
                    expected.is_empty()
                );
                assert!(platforms(Row::Case, &disabled).contains(&Platform::Vk));
            }
        }
    }

    #[test]
    fn content_plan_platforms_and_exclusion() {
        assert_eq!(
            platforms(Row::Article, &none()),
            [
                Platform::Dzen,
                Platform::Telegram,
                Platform::Vk,
                Platform::Max,
                Platform::TildaBlog
            ]
        );
        let off = set(&["tiktok", "instagram_content"]);
        assert_eq!(
            platforms(Row::ShortVideo, &off),
            [
                Platform::VkClips,
                Platform::RutubeShorts,
                Platform::YoutubeShorts
            ]
        );
        assert!(!excluded(Row::Pr, PlanScope::Company, &none()));
        assert!(excluded(Row::Pr, PlanScope::Company, &set(&["pr"])));
        assert!(excluded(
            Row::Cart,
            PlanScope::Company,
            &set(&["abandoned_cart"])
        ));
        assert!(excluded(Row::Email, PlanScope::Company, &set(&["email"])));
        assert_eq!(
            topics(Row::PaidSearch, &set(&["yandex_rsya"])),
            [Topic::SearchAd]
        );
        assert!(excluded(
            Row::PaidSearch,
            PlanScope::Company,
            &set(&["yandex_search", "yandex_rsya"])
        ));
        assert!(!excluded(
            Row::ShortVideo,
            PlanScope::Company,
            &set(&["vk_content"])
        ));
    }

    #[test]
    fn content_plan_planning_activities() {
        let id = Uuid::nil();
        let planned = Activity {
            id,
            row: Row::Pr,
            topic: Topic::Newsbreak,
            message: "Кофе свежей обжарки".into(),
            scheduled: Option::None,
        };
        let list = [planned.clone()];
        assert_eq!(
            plan(
                Row::Pr,
                Topic::Newsbreak,
                Some(" Новое "),
                &list,
                PlanScope::Company,
                &none()
            ),
            Ok("Новое".into())
        );
        assert_eq!(
            plan(
                Row::Pr,
                Topic::Newsbreak,
                Some("Кофе свежей обжарки"),
                &list,
                PlanScope::Company,
                &none()
            ),
            Err(PlanError::Duplicate)
        );
        assert_eq!(
            plan(
                Row::Pr,
                Topic::Newsbreak,
                Some("  "),
                &list,
                PlanScope::Company,
                &none()
            ),
            Err(PlanError::NoMessage)
        );
        assert_eq!(
            plan(
                Row::Pr,
                Topic::VideoBanner,
                Some("x"),
                &list,
                PlanScope::Company,
                &none()
            ),
            Err(PlanError::UnknownTopic)
        );
        assert_eq!(
            plan(
                Row::Article,
                Topic::CaseResult,
                Some("x"),
                &list,
                PlanScope::Company,
                &none()
            ),
            Err(PlanError::NotAnActivity)
        );
        assert_eq!(
            plan(
                Row::Pr,
                Topic::Newsbreak,
                Some("x"),
                &list,
                PlanScope::Company,
                &set(&["pr"])
            ),
            Err(PlanError::Excluded)
        );
        assert_eq!(
            plan(
                Row::PaidSearch,
                Topic::NetworkAd,
                Some("x"),
                &list,
                PlanScope::Company,
                &set(&["yandex_rsya"])
            ),
            Err(PlanError::UnknownTopic)
        );
        assert_eq!(
            existing(Row::Pr, Topic::Newsbreak, "Кофе свежей обжарки", &list),
            Some(&planned)
        );
        assert_eq!(
            existing(Row::Pr, Topic::Newsbreak, "Другое", &list),
            Option::None
        );
        assert_eq!(dock_group(&planned), Ok(Group::Pr));
        let paid = Activity {
            row: Row::PaidSearch,
            topic: Topic::NetworkAd,
            ..planned
        };
        assert_eq!(dock_group(&paid), Err(PlanError::NoTool));
        // «Объявление в РСЯ» switched off: the РСЯ activity is no longer counted in its row.
        let list = [paid];
        assert_eq!(row_activities(Row::PaidSearch, &list, &none()).len(), 1);
        assert!(row_activities(Row::PaidSearch, &list, &set(&["yandex_rsya"])).is_empty());
    }

    #[test]
    fn content_plan_article_day() {
        let id = Uuid::parse_str("019af0b0-0000-7000-8000-000000000000").unwrap();
        assert_eq!(article_day("2026-12-01", id), Some(day("2026-12-01")));
        // No (valid) publication date: the day the article was created.
        assert!(article_day("2026-13-01", id).is_some());
        assert_eq!(article_day("", Uuid::nil()), Option::None);
    }
}

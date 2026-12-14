//! Gate 4 «Оценка и оптимизация» · reading an evaluation report (docs/domain/02-gates-3-5.md «Import pipeline»):
//! the header row within the first 40 rows via the RU/EN alias table, the Yandex Direct preamble, the metric cells,
//! the report type and the source metadata the import is confirmed with; and the Direct campaign structure XLSX
//! («Тексты» sheet, 02 «Nine blocks» 1).
//!
//! Input is the sheets of a file as rows of cell text (CSV, or every sheet of an XLS / XLSX read by
//! `/api/spreadsheet/rows`); a later Direct / Metrika API import builds the same [`Report`].

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;
use std::sync::LazyLock;

use chrono::NaiveDate;
use regex::Regex;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::evaluation_tools::{Platform, TOOLS, Tool, def_of};

/// One sheet of an uploaded file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = EvalImportSheet)]
pub struct Sheet {
    pub name: String,
    pub rows: Vec<Vec<String>>,
}

/// A metric of an evaluation report (legacy `G5_EVAL_METRICS`), then the extra Direct metrics
/// (`G5_DIRECT_EXTRA_METRICS`; Direct-attributed revenue and orders are never payment evidence).
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalImportMetric)]
pub enum Metric {
    Impressions,
    Reach,
    Clicks,
    Visits,
    Conversions,
    Spend,
    Orders,
    ActualRevenue,
    Margin,
    Sent,
    Delivered,
    Opens,
    Unsubscribes,
    Bounces,
    Views,
    Likes,
    Comments,
    Shares,
    Calls,
    Routes,
    DirectRevenue,
    DirectOrders,
    DirectProfit,
    DirectRoi,
    DirectDrr,
    BounceRate,
    DirectCr,
    DirectCpa,
    DirectCpc,
}

/// The 20 base metrics, in legacy order.
pub const BASE_METRICS: [Metric; 20] = [
    Metric::Impressions,
    Metric::Reach,
    Metric::Clicks,
    Metric::Visits,
    Metric::Conversions,
    Metric::Spend,
    Metric::Orders,
    Metric::ActualRevenue,
    Metric::Margin,
    Metric::Sent,
    Metric::Delivered,
    Metric::Opens,
    Metric::Unsubscribes,
    Metric::Bounces,
    Metric::Views,
    Metric::Likes,
    Metric::Comments,
    Metric::Shares,
    Metric::Calls,
    Metric::Routes,
];

/// The extra Direct metric columns and their headers.
const DIRECT_EXTRAS: [(Metric, &[&str]); 9] = [
    (Metric::DirectRevenue, &["Доход", "Revenue"]),
    (
        Metric::DirectOrders,
        &["Заказы", "Оплаченные заказы", "Orders"],
    ),
    (Metric::DirectProfit, &["Прибыль", "PurchaseProfit"]),
    (Metric::DirectRoi, &["ROI"]),
    (Metric::DirectDrr, &["ДРР, %", "ДРР"]),
    (Metric::BounceRate, &["Отказы, %", "Отказы"]),
    (Metric::DirectCr, &["CR, %", "CR"]),
    (Metric::DirectCpa, &["CPA"]),
    (Metric::DirectCpc, &["CPC"]),
];

/// Metric values of a row; a missing key is an unknown value (never a zero).
pub type Metrics = BTreeMap<Metric, Decimal>;

/// A column the alias table recognises (legacy `G5_EVAL_ALIASES`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Col {
    Date,
    CampaignId,
    CampaignName,
    GroupId,
    AdId,
    Query,
    Placement,
    Position,
    Ctr,
    ProductId,
    Currency,
    TimeZone,
    AccountId,
    CampaignType,
    Tool,
    Platform,
    CompanyId,
    PeriodStart,
    PeriodEnd,
    Metric(Metric),
}

const ALIASES: &[(Col, &[&str])] = &[
    (Col::Date, &["date", "дата", "день", "дата заказа"]),
    (
        Col::CampaignId,
        &[
            "campaign id",
            "id кампании",
            "№ кампании",
            "номер кампании",
            "№ компании",
            "id campaign",
            "publication id",
            "post id",
            "page",
            "страница",
            "id публикации",
            "url",
        ],
    ),
    (
        Col::CampaignName,
        &["campaign name", "название кампании", "кампания", "название"],
    ),
    (
        Col::GroupId,
        &[
            "ad group id",
            "group id",
            "id группы",
            "№ группы",
            "номер группы",
            "id group",
        ],
    ),
    (
        Col::AdId,
        &[
            "ad id",
            "id объявления",
            "№ объявления",
            "номер объявления",
            "id ad",
        ],
    ),
    (
        Col::Query,
        &["search query", "search term", "поисковый запрос", "запрос"],
    ),
    (
        Col::Placement,
        &[
            "название площадки",
            "placement",
            "площадка",
            "условие показа",
            "место размещения",
            "ключевая фраза",
            "фраза",
            "keyword",
            "condition",
        ],
    ),
    (Col::Metric(Metric::Impressions), &["impressions", "показы"]),
    (Col::Metric(Metric::Reach), &["reach", "охват"]),
    (Col::Metric(Metric::Clicks), &["clicks", "клики"]),
    (
        Col::Metric(Metric::Visits),
        &["visits", "sessions", "визиты", "сеансы"],
    ),
    (
        Col::Metric(Metric::Conversions),
        &[
            "conversions",
            "конверсии",
            "leads",
            "лиды",
            "заявки",
            "purchases",
            "покупки",
        ],
    ),
    (
        Col::Position,
        &[
            "position",
            "average position",
            "avg position",
            "позиция",
            "средняя позиция",
            "ср. позиция",
        ],
    ),
    (Col::Ctr, &["ctr", "ctr %", "ctr, %"]),
    (
        Col::Metric(Metric::Spend),
        &[
            "cost",
            "spend",
            "расход",
            "расходы",
            "затраты",
            "расход всего",
            "total cost",
            "total spend",
        ],
    ),
    (
        Col::Metric(Metric::Orders),
        &[
            "оплаченные продажи",
            "оплаченные заказы",
            "paid orders",
            "заказы",
            "orders",
            "количество заказов",
        ],
    ),
    (
        Col::Metric(Metric::ActualRevenue),
        &[
            "revenue",
            "выручка",
            "доход",
            "сумма заказа",
            "сумма заказов",
        ],
    ),
    (
        Col::Metric(Metric::Margin),
        &["margin", "маржа", "маржинальность"],
    ),
    (
        Col::ProductId,
        &["product id", "product_id", "id продукта", "id товара"],
    ),
    (Col::Currency, &["currency", "валюта"]),
    (Col::TimeZone, &["timezone", "time zone", "часовой пояс"]),
    (
        Col::AccountId,
        &["account id", "account_id", "id кабинета", "аккаунт"],
    ),
    (Col::CampaignType, &["campaign type", "тип кампании"]),
    (Col::Tool, &["tool", "instrument", "инструмент"]),
    (Col::Platform, &["platform", "платформа"]),
    (Col::Metric(Metric::Sent), &["sent", "отправлено"]),
    (Col::Metric(Metric::Delivered), &["delivered", "доставлено"]),
    (
        Col::Metric(Metric::Opens),
        &["opens", "unique opens", "открытия"],
    ),
    (
        Col::Metric(Metric::Unsubscribes),
        &["unsubscribes", "отписки"],
    ),
    (Col::Metric(Metric::Bounces), &["bounces", "недоставлено"]),
    (Col::Metric(Metric::Views), &["views", "просмотры"]),
    (
        Col::Metric(Metric::Likes),
        &["likes", "reactions", "реакции", "лайки"],
    ),
    (Col::Metric(Metric::Comments), &["comments", "комментарии"]),
    (Col::Metric(Metric::Shares), &["shares", "репосты"]),
    (Col::Metric(Metric::Calls), &["calls", "звонки"]),
    (Col::Metric(Metric::Routes), &["routes", "маршруты"]),
    (
        Col::CompanyId,
        &["company id", "project id", "company_id", "project_id"],
    ),
    (
        Col::PeriodStart,
        &["period start", "periodstart", "начало периода"],
    ),
    (
        Col::PeriodEnd,
        &["period end", "periodend", "конец периода"],
    ),
];

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("static pattern")
}

static CURRENCY_SUFFIX: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)(?:\s*[,()]?\s*(?:руб\.?|₽|rub|usd|eur)\s*\)?)$"));
static PUNCT: LazyLock<Regex> = LazyLock::new(|| re(r"[.,;:()]"));
static SPACES: LazyLock<Regex> = LazyLock::new(|| re(r"\s+"));

/// A header as the alias table compares it (legacy `g5EvalHeader`): lower case, ё → е, no quotes, no trailing
/// currency, punctuation as spaces, single spaces.
pub fn header_key(value: &str) -> String {
    let lower = value.trim().to_lowercase().replace('ё', "е");
    let unquoted: String = lower
        .chars()
        .filter(|c| !matches!(c, '"' | '«' | '»'))
        .collect();
    let stripped = CURRENCY_SUFFIX.replace(&unquoted, "");
    let spaced = PUNCT.replace_all(&stripped, " ");
    SPACES.replace_all(&spaced, " ").trim().to_owned()
}

static CONVERSION_LIKE: LazyLock<Regex> = LazyLock::new(|| re(r"конверс|conversions|лиды|leads"));
static CONVERSION_NOT: LazyLock<Regex> = LazyLock::new(|| re(r"%|cpa|цена|стоимость|rate"));

/// Where each recognised column sits in a header row (legacy `g5EvalColumns`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Columns {
    pub index: BTreeMap<Col, usize>,
    /// More than one column reads as a conversion count: the definition is ambiguous.
    pub ambiguous_conversions: bool,
}

impl Columns {
    pub fn get(&self, col: Col) -> Option<usize> {
        self.index.get(&col).copied()
    }
    fn has_metric(&self) -> bool {
        BASE_METRICS
            .iter()
            .any(|&m| self.index.contains_key(&Col::Metric(m)))
    }
}

/// The recognised columns of a header row: per alias key the first header equal to one of its aliases; without an
/// exact conversion column, the single header that reads as a conversion count.
pub fn columns(row: &[String]) -> Columns {
    let headers: Vec<String> = row.iter().map(|h| header_key(h)).collect();
    let mut index = BTreeMap::new();
    for (col, names) in ALIASES {
        let names: Vec<String> = names.iter().map(|n| header_key(n)).collect();
        if let Some(i) = headers.iter().position(|h| names.contains(h)) {
            index.insert(*col, i);
        }
    }
    let conversions: Vec<usize> = headers
        .iter()
        .enumerate()
        .filter(|(_, h)| CONVERSION_LIKE.is_match(h) && !CONVERSION_NOT.is_match(h))
        .map(|(i, _)| i)
        .collect();
    let key = Col::Metric(Metric::Conversions);
    if !index.contains_key(&key) && conversions.len() == 1 {
        index.insert(key, conversions[0]);
    }
    Columns {
        index,
        ambiguous_conversions: conversions.len() > 1,
    }
}

/// Why a cell is not a metric value.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema, thiserror::Error,
)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = EvalImportRowProblem)]
pub enum RowProblem {
    /// «Не число: <значение>».
    #[error("not a number: {value}")]
    NotNumber { value: String },
    /// «Нужны конечные неотрицательные показатели».
    #[error("negative")]
    Negative,
    /// «Некорректная дата».
    #[error("bad date")]
    BadDate,
    /// «Маржа должна быть от 0 до 100%».
    #[error("margin over 100")]
    MarginOver100,
}

static NUMBER: LazyLock<Regex> = LazyLock::new(|| re(r"^[+-]?(?:\d+(?:\.\d*)?|\.\d+)$"));
static NUMBER_UNIT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)(?:₽|руб\.?|%)$"));
static DASH: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:[-–—−])?$"));

/// A metric cell (legacy `g5EvalNumber`): blank or a dash is unknown; spaces, a decimal comma and a trailing ₽ /
/// руб. / % are allowed; negative values are refused.
pub fn number(value: &str) -> Result<Option<Decimal>, RowProblem> {
    let text = value.trim();
    if DASH.is_match(text) {
        return Ok(None);
    }
    let compact: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '\u{a0}')
        .collect();
    let compact = compact.replacen(',', ".", 1);
    let compact = NUMBER_UNIT.replace(&compact, "").into_owned();
    if !NUMBER.is_match(&compact) {
        return Err(RowProblem::NotNumber {
            value: text.to_owned(),
        });
    }
    let normalized = compact.trim_start_matches('+');
    let normalized = normalized.strip_suffix('.').unwrap_or(normalized);
    let normalized = if normalized.starts_with('.') {
        format!("0{normalized}")
    } else if normalized.starts_with("-.") {
        normalized.replacen("-.", "-0.", 1)
    } else {
        normalized.to_owned()
    };
    let n = Decimal::from_str(&normalized).map_err(|_| RowProblem::NotNumber {
        value: text.to_owned(),
    })?;
    if n < Decimal::ZERO {
        return Err(RowProblem::Negative);
    }
    Ok(Some(n.normalize()))
}

/// A signed metric (Direct ROI and profit may be negative: «-12,5»).
fn signed(value: &str) -> Result<Option<Decimal>, RowProblem> {
    let text = value.trim();
    match text.strip_prefix('-') {
        Some(rest) if rest.trim_start().starts_with(|c: char| c.is_ascii_digit()) => {
            Ok(number(rest)?.map(|n| -n))
        }
        _ => number(text),
    }
}

static RU_DATE: LazyLock<Regex> = LazyLock::new(|| re(r"^(\d{2})[./](\d{2})[./](\d{4})$"));

/// A date cell (legacy `g5EvalDate`): `ДД.ММ.ГГГГ`, `ДД/ММ/ГГГГ` or an ISO date (time cut off).
pub fn date(value: &str) -> Option<NaiveDate> {
    let text = value.trim();
    let iso = match RU_DATE.captures(text) {
        Some(c) => format!("{}-{}-{}", &c[3], &c[2], &c[1]),
        None => text.chars().take(10).collect(),
    };
    if iso.len() != 10 {
        return None;
    }
    NaiveDate::parse_from_str(&iso, "%Y-%m-%d").ok()
}

/// What a tool name, a platform cell or a preamble says about the source (legacy `g5EvalTool`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", content = "tool", rename_all = "snake_case")]
#[schema(as = EvalImportDetectedTool)]
pub enum Detected {
    Tool(Tool),
    /// «Яндекс Директ» without the placement (Поиск or РСЯ).
    DirectFamily,
}

static T_METRIKA: LazyLock<Regex> = LazyLock::new(|| re(r"метрик|metrika"));
static T_GA: LazyLock<Regex> = LazyLock::new(|| re(r"google.*analytics|ga4"));
static T_GADS: LazyLock<Regex> = LazyLock::new(|| re(r"google.*ads"));
static T_GADS_KIND: LazyLock<Regex> = LazyLock::new(|| re(r"search|поиск|display|медий"));
static T_YANDEX: LazyLock<Regex> = LazyLock::new(|| re(r"яндекс|yandex"));
static T_YBUSINESS: LazyLock<Regex> = LazyLock::new(|| re(r"бизнес|карт|отзыв|business|maps"));
static T_GBUSINESS: LazyLock<Regex> = LazyLock::new(|| re(r"google.*business"));
static T_YOUTUBE: LazyLock<Regex> = LazyLock::new(|| re(r"youtube"));
static T_YOUTUBE_PAID: LazyLock<Regex> = LazyLock::new(|| re(r"pre.?roll|ads|платн|реклам"));
static T_GSEARCH: LazyLock<Regex> = LazyLock::new(|| re(r"google.*(?:search|поиск)"));
static T_GDISPLAY: LazyLock<Regex> = LazyLock::new(|| re(r"google.*(?:display|медий)"));
static T_GOOGLE: LazyLock<Regex> = LazyLock::new(|| re(r"google|search console"));
static T_RSYA: LazyLock<Regex> = LazyLock::new(|| re(r"рся|rsya"));
static T_DIRECT: LazyLock<Regex> = LazyLock::new(|| re(r"директ|direct|платн|реклам"));
static T_SEARCH: LazyLock<Regex> = LazyLock::new(|| re(r"поиск|search"));
static T_META_ADS: LazyLock<Regex> = LazyLock::new(|| re(r"meta.*ads|facebook.*ads"));
static T_INSTAGRAM: LazyLock<Regex> = LazyLock::new(|| re(r"instagram|инстаграм"));
static T_FACEBOOK: LazyLock<Regex> = LazyLock::new(|| re(r"facebook"));
static T_VK: LazyLock<Regex> = LazyLock::new(|| re(r"vk|вконтакте|вк(?:[^\p{L}\p{N}_]|$)"));
static T_ADS: LazyLock<Regex> = LazyLock::new(|| re(r"ads|реклам"));
static T_TELEGRAM: LazyLock<Regex> = LazyLock::new(|| re(r"telegram|телеграм"));
static T_SEEDING: LazyLock<Regex> = LazyLock::new(|| re(r"посев"));
static T_EMAIL: LazyLock<Regex> = LazyLock::new(|| re(r"email|e-mail|рассыл"));
static T_PR: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:^|[^\p{L}\p{N}_])pr(?:[^\p{L}\p{N}_]|$)|публикац"));

/// The tool a text names (legacy `g5EvalTool`); a bare «Google Ads» names no tool.
pub fn detect_tool(text: &str) -> Option<Detected> {
    let t = text.trim().to_lowercase();
    if t == "yandex_direct" {
        return Some(Detected::DirectFamily);
    }
    if let Some(d) = TOOLS.iter().find(|d| d.id == t) {
        return Some(Detected::Tool(d.tool));
    }
    let tool = |tool| Some(Detected::Tool(tool));
    if T_METRIKA.is_match(&t) {
        return tool(Tool::YandexMetrika);
    }
    if T_GA.is_match(&t) {
        return tool(Tool::GoogleAnalytics);
    }
    if T_GADS.is_match(&t) && !T_GADS_KIND.is_match(&t) {
        return None;
    }
    if T_YANDEX.is_match(&t) && T_YBUSINESS.is_match(&t) {
        return tool(Tool::YandexBusiness);
    }
    if T_GBUSINESS.is_match(&t) {
        return tool(Tool::GoogleBusiness);
    }
    if T_YOUTUBE.is_match(&t) {
        return tool(if T_YOUTUBE_PAID.is_match(&t) {
            Tool::YoutubeVideo
        } else {
            Tool::YoutubeContent
        });
    }
    if T_GSEARCH.is_match(&t) {
        return tool(Tool::GoogleSearch);
    }
    if T_GDISPLAY.is_match(&t) {
        return tool(Tool::GoogleDisplay);
    }
    if T_GOOGLE.is_match(&t) {
        return tool(Tool::GoogleOrganic);
    }
    if T_YANDEX.is_match(&t) {
        if T_RSYA.is_match(&t) {
            return tool(Tool::YandexRsya);
        }
        if T_DIRECT.is_match(&t) {
            return if T_SEARCH.is_match(&t) {
                tool(Tool::YandexSearch)
            } else {
                Some(Detected::DirectFamily)
            };
        }
        return tool(Tool::YandexOrganic);
    }
    if T_META_ADS.is_match(&t) {
        return tool(Tool::MetaAds);
    }
    if T_INSTAGRAM.is_match(&t) {
        return tool(Tool::InstagramContent);
    }
    if T_FACEBOOK.is_match(&t) {
        return tool(Tool::FacebookContent);
    }
    if T_VK.is_match(&t) {
        return tool(if T_ADS.is_match(&t) {
            Tool::VkAds
        } else {
            Tool::VkContent
        });
    }
    if T_TELEGRAM.is_match(&t) {
        return tool(if T_SEEDING.is_match(&t) {
            Tool::TelegramSeeding
        } else if t.contains("ads") {
            Tool::TelegramAds
        } else {
            Tool::TelegramContent
        });
    }
    if T_EMAIL.is_match(&t) {
        return tool(Tool::Email);
    }
    if T_PR.is_match(&t) {
        return tool(Tool::Pr);
    }
    None
}

/// The legacy platform of a tool («Яндекс» for every Direct, Метрика, Бизнес and review tool).
pub fn platform_of(tool: Tool) -> Platform {
    match tool {
        Tool::YandexBusiness | Tool::ReviewCollection => Platform::Yandex,
        Tool::GoogleBusiness => Platform::Google,
        _ => def_of(tool).platform,
    }
}

static P_YANDEX: LazyLock<Regex> = LazyLock::new(|| re(r"яндекс|yandex|метрика|metrika"));
static P_GOOGLE: LazyLock<Regex> = LazyLock::new(|| re(r"google|youtube|search console|ga4"));
static P_VK: LazyLock<Regex> = LazyLock::new(|| re(r"vk|вконтакте"));
static P_META: LazyLock<Regex> = LazyLock::new(|| re(r"meta|facebook|instagram"));

/// The platform a text proves (legacy `g5EvalPlatformEvidence`).
pub fn platform_evidence(text: &str) -> Option<Platform> {
    let t = text.trim().to_lowercase();
    if let Some(d) = TOOLS.iter().find(|d| d.id == t) {
        return Some(platform_of(d.tool));
    }
    if P_YANDEX.is_match(&t) {
        return Some(Platform::Yandex);
    }
    if P_GOOGLE.is_match(&t) {
        return Some(Platform::Google);
    }
    if P_VK.is_match(&t) {
        return Some(Platform::Vk);
    }
    if P_META.is_match(&t) {
        return Some(Platform::Meta);
    }
    if T_TELEGRAM.is_match(&t) {
        return Some(Platform::Telegram);
    }
    match detect_tool(&t) {
        Some(Detected::Tool(tool)) => Some(platform_of(tool)),
        Some(Detected::DirectFamily) => Some(Platform::Yandex),
        None => None,
    }
}

/// The report type: what the rows are and where an import puts them.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalImportReportType)]
pub enum ReportType {
    /// «Перфоманс-кампании»: campaign / group / ad statistics.
    Perf,
    /// «Поисковые запросы».
    Query,
    /// Conditions, phrases or sites («Размещение в Поиске», «Площадки РСЯ»).
    Placement,
    /// «Отчёт по размещению в поиске» of Direct.
    SearchPlacement,
    /// Orders and revenue from a CRM / AGBIS / business file.
    Business,
}

impl ReportType {
    /// Canonical snapshot priority (02 «Canonical snapshots»): perf 4 > search_placement 3 > placement 2 > query 1.
    pub fn priority(self) -> u8 {
        match self {
            Self::Perf => 4,
            Self::SearchPlacement => 3,
            Self::Placement => 2,
            Self::Query => 1,
            Self::Business => 0,
        }
    }
}

/// What a Direct report is (legacy `directReportV1.kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalImportDirectKind)]
pub enum DirectKind {
    Queries,
    Search,
    Sites,
    Rsya,
    Summary,
    Unknown,
}

/// The Direct preamble (legacy `g5DirectPreamble`): «Отчёт:», «Клиент: … (login)», «Период:», settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = EvalImportDirect)]
pub struct DirectReport {
    pub title: String,
    pub client: String,
    pub login: String,
    /// `RUB` when the spend header is in ₽ / руб.
    pub currency: String,
    /// `yandex_search` (a query column or «Размещение в поиске») or `yandex_rsya`.
    pub tool: Option<Tool>,
    pub time_zone: String,
    pub attribution: String,
    pub conversion_definition: String,
    pub vat: String,
    /// «Фильтры отчёта» / «Отбор».
    pub coverage: String,
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub sheet_name: String,
    /// 1-based row of the header within the sheet.
    pub header_row: u32,
    pub kind: DirectKind,
    /// The non-empty cells above the header (settings and filters of the export).
    pub preamble: Vec<String>,
    /// Columns that are neither metrics nor ratios (the slice of the report).
    pub dimensions: Vec<String>,
    /// The «Итого» rows.
    pub totals: Vec<Record>,
}

/// One data row of a report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = EvalImportRecord)]
pub struct Record {
    /// 1-based row in the sheet.
    pub source_row: u32,
    pub campaign_id: String,
    pub campaign_name: String,
    pub group_id: String,
    pub ad_id: String,
    pub query: String,
    pub condition_name: String,
    pub date: Option<NaiveDate>,
    pub product_id: String,
    #[schema(value_type = BTreeMap<String, String>)]
    pub metrics: Metrics,
    pub position: Option<Decimal>,
    pub ctr: Option<Decimal>,
    /// The row's cells under the header (as in the file).
    pub cells: Vec<String>,
    pub dimensions: BTreeMap<String, String>,
}

impl Record {
    pub fn metric(&self, m: Metric) -> Option<Decimal> {
        self.metrics.get(&m).copied()
    }
}

/// Company («не атрибутировано») or one product by `product_id`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalImportScope)]
pub enum MetaScope {
    #[default]
    Company,
    Product,
}

/// «Заказы без подтверждения оплаты» / «Подтверждённые оплаченные продажи».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalImportSalesDefinition)]
pub enum SalesDefinition {
    #[default]
    Orders,
    PaidSales,
}

/// «Смысл конверсии для рублёвой модели»: a confirmed lead or another goal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalImportConversionKind)]
pub enum ConversionKind {
    Lead,
    Other,
}

/// The source metadata an import is confirmed with (legacy `evaluationV1`): detected from the file, completed by
/// the tool the import starts from, checked and corrected in the preview.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = EvalImportMeta)]
pub struct Meta {
    pub tool: Option<Tool>,
    pub campaign_type: String,
    pub account_id: String,
    pub currency: String,
    pub time_zone: String,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    pub scope: MetaScope,
    pub product_id: String,
    /// «ID объекта, если он отсутствует в файле».
    pub object_id: String,
    pub conversion_definition: String,
    pub conversion_kind: Option<ConversionKind>,
    pub sales_definition: SalesDefinition,
    pub attribution: String,
    pub vat: String,
    pub coverage: String,
    pub confirmed: bool,
}

/// What the file itself proves (not editable in the preview).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = EvalImportEvidence)]
pub struct Evidence {
    pub detected_tool: Option<Detected>,
    pub detected_platform: Option<Platform>,
    /// A project id in the file.
    pub company_id: String,
    /// The Search workspace analysis of one campaign (legacy `directCompanyAnalysis`): company level, not in the
    /// nine blocks' snapshots.
    pub company_analysis: bool,
    /// The end of the requested passport period when a Direct API report covers only its completed days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_requested_end: Option<NaiveDate>,
    /// Goal-specific results of this API import. The ordinary metrics remain all-goal totals.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub direct_goals: Vec<crate::direct_goal_report::DirectGoalResult>,
    /// Search Product Gallery is a placement breakdown of the canonical campaign report.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub direct_gallery: Vec<crate::direct_gallery::DirectGalleryFact>,
    /// Scoped period totals from the bound counter's entry-page report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metrika_landing: Option<crate::metrika_landing::MetrikaLandingFact>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webmaster_landing: Option<crate::webmaster_landing::WebmasterLandingImport>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub webmaster_query_file: Vec<crate::webmaster_queries::WebmasterQueryFileRow>,
}

/// A problem of the file that blocks the import until fixed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = EvalImportParseIssue)]
pub enum ParseIssue {
    /// «В файле несколько определений конверсии. …».
    AmbiguousConversions,
    /// «Строка N: …».
    Row { row: u32, problem: RowProblem },
    /// «В файле несколько значений <поле>. …».
    MultipleValues { field: String },
}

/// A file that cannot be read as an evaluation report.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema, thiserror::Error,
)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = EvalImportParseError)]
pub enum ParseError {
    /// «Несколько листов показателей: …».
    #[error("several metric sheets")]
    MultipleSheets,
    /// «Не найдены заголовки показателей. …».
    #[error("no metric headers")]
    NoHeaders,
    /// «В файле нет показателей, включая подтверждённые нули.».
    #[error("no metrics")]
    NoMetrics,
    #[error("incomplete Webmaster query export")]
    WebmasterQueryFileIncomplete,
    /// «Не найдена строка заголовков на листе «Тексты».».
    #[error("no structure header")]
    StructureNoHeader,
    /// «Не найден реальный ID кампании в метаданных файла …».
    #[error("no structure campaign id")]
    StructureNoCampaign,
    /// «Не найден реальный ID кампании: техническое значение «N» …».
    #[error("technical campaign id {value}")]
    StructureTechnicalId { value: String },
    /// «Не найдены ID групп.».
    #[error("no groups")]
    StructureNoGroups,
    /// «Не найдены фразы.».
    #[error("no phrases")]
    StructureNoPhrases,
}

/// A parsed statistics or business report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = EvalImportReport)]
pub struct Report {
    pub file_name: String,
    pub report_type: ReportType,
    pub records: Vec<Record>,
    pub meta: Meta,
    pub evidence: Evidence,
    pub errors: Vec<ParseIssue>,
    pub source_columns: Vec<String>,
    pub direct: Option<DirectReport>,
}

impl Report {
    /// The campaign / object ids of the rows, sorted, unique (legacy `g5EvalEntityIds`).
    pub fn entity_ids(&self) -> Vec<String> {
        if self.evidence.webmaster_landing.is_some() && self.records.is_empty() {
            return vec![self.meta.object_id.clone()];
        }
        let set: BTreeSet<String> = self
            .records
            .iter()
            .map(|r| self.external_id(r).to_owned())
            .collect();
        set.into_iter().collect()
    }

    /// The row's campaign id, else the confirmed object id.
    pub fn external_id<'a>(&'a self, r: &'a Record) -> &'a str {
        if r.campaign_id.is_empty() {
            &self.meta.object_id
        } else {
            &r.campaign_id
        }
    }
}

static TOTAL: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^(?:итого|total)(?:\s*[:.]\s*)?$"));
static D_TITLE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^отч[её]т\s*:"));
static D_CLIENT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^клиент\s*:"));
static D_PERIOD: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^период\s*:"));
static D_DATES: LazyLock<Regex> = LazyLock::new(|| re(r"\d{2}\.\d{2}\.\d{4}|\d{4}-\d{2}-\d{2}"));
static D_LOGIN: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\(([a-z\d][a-z\d._-]*)\)\s*$"));
static D_RUB: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)₽|руб\.?$"));
static D_SEARCH: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)размещени[ея] в поиске"));
// Legacy writes `[\\s:]` (backslash, «s», colon) in a regex literal, so «Отчёт: Площадки РСЯ» is not recognised;
// the rewrite reads the intended whitespace (02 «Import pipeline»).
static D_RSYA: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)(?:^|[\s:])рся(?:$|[\s,.])|рекламн\S* сет[ьи] яндекса"));
static D_TZ: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^часовой пояс\s*:"));
static D_ATTR: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^(?:модель )?атрибуци[яи]\s*:"));
static D_GOAL: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^цел[ьи]\s*:"));
static D_VAT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^(?:режим )?ндс\s*:"));
static D_COVERAGE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^(?:фильтры отч[её]та|отбор)\s*:"));
static D_SETTING: LazyLock<Regex> = LazyLock::new(|| re(r"^[^:]+:\s*"));
static D_PERF: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)перф[оё]р?манс.кампани"));
static D_PLACEMENT_REPORT: LazyLock<Regex> =
    LazyLock::new(|| re(r"^отчет\s*:\s*отчет по размещению в поиске"));
static NOT_DIMENSION: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)^(?:ctr|cr|cpa|cpc|взвешенный ctr|ср[. ]|средн)"));
static LEAD_HEADER: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^(?:leads|лиды|заявки)$"));
static PAID_HEADER: LazyLock<Regex> = LazyLock::new(|| re(r"paid|оплачен"));
static PLAIN_CONVERSIONS: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^конверсии$"));

fn text_values(rows: &[Vec<String>]) -> Vec<String> {
    rows.iter().flatten().map(|v| v.trim().to_owned()).collect()
}

/// The Direct preamble above the header: needs «Отчёт:», «Клиент:» and a campaign id column.
pub fn direct_preamble(
    preamble: &[Vec<String>],
    headers: &[String],
    cols: &Columns,
) -> Option<DirectReport> {
    let values = text_values(preamble);
    let title = values.iter().find(|v| D_TITLE.is_match(v))?.clone();
    let client = values.iter().find(|v| D_CLIENT.is_match(v))?.clone();
    cols.get(Col::CampaignId)?;
    let rubles = cols
        .get(Col::Metric(Metric::Spend))
        .is_some_and(|i| D_RUB.is_match(headers[i].trim()));
    let dates: Vec<&str> = values
        .iter()
        .find(|v| D_PERIOD.is_match(v))
        .map(|p| D_DATES.find_iter(p).map(|m| m.as_str()).collect())
        .unwrap_or_default();
    let (from, to) = match dates.as_slice() {
        [a, b] => match (date(a), date(b)) {
            (Some(a), Some(b)) => (Some(a), Some(b)),
            _ => (None, None),
        },
        _ => (None, None),
    };
    let login = D_LOGIN
        .captures(&client)
        .map(|c| c[1].to_owned())
        .unwrap_or_default();
    let tool = if cols.get(Col::Query).is_some() || D_SEARCH.is_match(&title) {
        Some(Tool::YandexSearch)
    } else if D_RSYA.is_match(&title) {
        Some(Tool::YandexRsya)
    } else {
        None
    };
    let setting = |label: &Regex| {
        values
            .iter()
            .find(|v| label.is_match(v))
            .map(|v| D_SETTING.replace(v, "").into_owned())
            .unwrap_or_default()
    };
    Some(DirectReport {
        currency: if rubles { "RUB".into() } else { String::new() },
        time_zone: setting(&D_TZ),
        attribution: setting(&D_ATTR),
        conversion_definition: setting(&D_GOAL),
        vat: setting(&D_VAT),
        coverage: setting(&D_COVERAGE),
        title,
        client,
        login,
        tool,
        from,
        to,
        sheet_name: String::new(),
        header_row: 0,
        kind: DirectKind::Unknown,
        preamble: values.into_iter().filter(|v| !v.is_empty()).collect(),
        dimensions: Vec::new(),
        totals: Vec::new(),
    })
}

/// The header row within the first 40 rows (legacy `headerIndex`): the first row with a metric column; when a
/// Direct preamble («Клиент:», «Отчёт:») sits above a later row with a campaign id and metrics, that row (a «Цель:
/// Лиды» line of the preamble is not the table).
pub fn header_index(rows: &[Vec<String>]) -> Option<usize> {
    let scan = &rows[..rows.len().min(40)];
    let first = scan.iter().position(|r| columns(r).has_metric())?;
    let campaign = scan.iter().position(|r| {
        let c = columns(r);
        c.get(Col::CampaignId).is_some() && c.has_metric()
    });
    match campaign {
        Some(c) if c > first => {
            let values = text_values(&scan[..c]);
            let direct = values.iter().any(|v| D_CLIENT.is_match(v))
                && values.iter().any(|v| D_TITLE.is_match(v));
            Some(if direct { c } else { first })
        }
        _ => Some(first),
    }
}

/// What an uploaded file is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Upload {
    Report(Box<Report>),
    Structure(Box<StructureReport>),
}

/// Read an uploaded file: a sheet «Тексты» is the Direct campaign structure, anything else a report.
pub fn read(file_name: &str, sheets: &[Sheet]) -> Result<Upload, ParseError> {
    if let Some(texts) = sheets.iter().find(|s| norm(&s.name) == "тексты") {
        let regions = sheets.iter().find(|s| norm(&s.name) == "регионы");
        return parse_structure(file_name, &texts.rows, regions.map(|s| s.rows.as_slice()))
            .map(|s| Upload::Structure(Box::new(s)));
    }
    parse(file_name, sheets).map(|r| Upload::Report(Box::new(r)))
}

fn cell(row: &[String], i: Option<usize>) -> String {
    i.and_then(|i| row.get(i))
        .map(|v| v.trim().to_owned())
        .unwrap_or_default()
}

/// Parse a statistics / business report (legacy `g5EvalParse`).
pub fn parse(file_name: &str, sheets: &[Sheet]) -> Result<Report, ParseError> {
    let candidates: Vec<&Sheet> = sheets
        .iter()
        .filter(|s| header_index(&s.rows).is_some())
        .collect();
    if candidates.len() > 1 {
        return Err(ParseError::MultipleSheets);
    }
    let sheet = candidates.first().copied().or(sheets.first());
    let Some(sheet) = sheet else {
        return Err(ParseError::NoHeaders);
    };
    let source = &sheet.rows;
    let hi = header_index(source).ok_or(ParseError::NoHeaders)?;
    let headers: Vec<String> = source[hi].iter().map(|h| h.trim().to_owned()).collect();
    let keys: Vec<String> = headers.iter().map(|h| header_key(h)).collect();
    let mut cols = columns(&headers);
    let mut direct = direct_preamble(&source[..hi], &headers, &cols);
    if direct.is_some() {
        cols.index.remove(&Col::Metric(Metric::ActualRevenue));
        cols.index.remove(&Col::Metric(Metric::Orders));
    }
    let extras: Vec<(Metric, Option<usize>)> = DIRECT_EXTRAS
        .iter()
        .map(|(m, names)| {
            let names: Vec<String> = names.iter().map(|n| header_key(n)).collect();
            (*m, keys.iter().position(|k| names.contains(k)))
        })
        .collect();
    let mut metric_cols: BTreeSet<usize> = BASE_METRICS
        .iter()
        .filter_map(|&m| cols.get(Col::Metric(m)))
        .chain(cols.get(Col::Position))
        .chain(cols.get(Col::Ctr))
        .collect();
    if direct.is_some() {
        metric_cols.extend(extras.iter().filter_map(|(_, c)| *c));
    }
    let is_dimension = |i: usize, h: &str| {
        !h.is_empty() && !metric_cols.contains(&i) && !NOT_DIMENSION.is_match(h)
    };
    let mut records = Vec::new();
    let mut totals = Vec::new();
    let mut errors = Vec::new();
    if cols.ambiguous_conversions {
        errors.push(ParseIssue::AmbiguousConversions);
    }
    for (i, row) in source.iter().enumerate().skip(hi + 1) {
        let Some(lead) = row.iter().find(|v| !v.trim().is_empty()) else {
            continue;
        };
        let is_total = TOTAL.is_match(lead.trim());
        if is_total && direct.is_none() {
            continue;
        }
        let source_row = (i + 1) as u32;
        let parsed = (|| -> Result<Option<Record>, RowProblem> {
            let mut metrics = Metrics::new();
            for &m in &BASE_METRICS {
                if let Some(v) = number(&cell(row, cols.get(Col::Metric(m))))? {
                    metrics.insert(m, v);
                }
            }
            let campaign_id = cell(row, cols.get(Col::CampaignId));
            if metrics.is_empty() && !(direct.is_some() && (is_total || !campaign_id.is_empty())) {
                return Ok(None);
            }
            if direct.is_some() {
                for (m, c) in &extras {
                    let value = cell(row, *c);
                    let v = if matches!(m, Metric::DirectRoi | Metric::DirectProfit) {
                        signed(&value)?
                    } else {
                        number(&value)?
                    };
                    if let Some(v) = v {
                        metrics.insert(*m, v);
                    }
                }
            }
            let date_text = cell(row, cols.get(Col::Date));
            let parsed_date = date(&date_text);
            if !is_total && !date_text.is_empty() && parsed_date.is_none() {
                return Err(RowProblem::BadDate);
            }
            if metrics
                .get(&Metric::Margin)
                .is_some_and(|m| *m > Decimal::ONE_HUNDRED)
            {
                return Err(RowProblem::MarginOver100);
            }
            let dimensions = headers
                .iter()
                .enumerate()
                .filter(|(j, h)| is_dimension(*j, h))
                .map(|(j, h)| (h.clone(), row.get(j).cloned().unwrap_or_default()))
                .collect();
            Ok(Some(Record {
                source_row,
                campaign_id,
                campaign_name: cell(row, cols.get(Col::CampaignName)),
                group_id: cell(row, cols.get(Col::GroupId)),
                ad_id: cell(row, cols.get(Col::AdId)),
                query: cell(row, cols.get(Col::Query)),
                condition_name: cell(row, cols.get(Col::Placement)),
                date: if is_total { None } else { parsed_date },
                product_id: cell(row, cols.get(Col::ProductId)),
                metrics,
                position: number(&cell(row, cols.get(Col::Position)))?,
                ctr: number(&cell(row, cols.get(Col::Ctr)))?,
                cells: (0..headers.len())
                    .map(|j| row.get(j).cloned().unwrap_or_default())
                    .collect(),
                dimensions,
            }))
        })();
        match parsed {
            Ok(Some(r)) if is_total => totals.push(r),
            Ok(Some(r)) => records.push(r),
            Ok(None) => {}
            Err(problem) => errors.push(ParseIssue::Row {
                row: source_row,
                problem,
            }),
        }
    }
    if records.is_empty() && errors.is_empty() {
        return Err(ParseError::NoMetrics);
    }
    let data = &source[hi + 1..];
    let unique = |col: Col| -> Vec<String> {
        let set: BTreeSet<String> = data
            .iter()
            .map(|r| cell(r, cols.get(col)))
            .filter(|v| !v.is_empty())
            .collect();
        set.into_iter().collect()
    };
    let first = |col: Col| -> String {
        let u = unique(col);
        if u.len() == 1 {
            u[0].clone()
        } else {
            String::new()
        }
    };
    for (col, field) in [
        (Col::CampaignType, "campaignType"),
        (Col::Tool, "tool"),
        (Col::Platform, "platform"),
        (Col::AccountId, "accountId"),
        (Col::Currency, "currency"),
        (Col::TimeZone, "timeZone"),
        (Col::PeriodStart, "periodStart"),
        (Col::PeriodEnd, "periodEnd"),
        (Col::CompanyId, "companyId"),
    ] {
        if unique(col).len() > 1 {
            errors.push(ParseIssue::MultipleValues {
                field: field.into(),
            });
        }
    }
    let mut dates: Vec<NaiveDate> = records.iter().filter_map(|r| r.date).collect();
    dates.sort();
    let preamble = text_values(&source[..hi]).join(" ");
    let named_tool = [first(Col::Tool), first(Col::Platform)]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_else(|| preamble.clone());
    let tool_named = |text: &str| match detect_tool(text) {
        Some(Detected::Tool(t)) => Some(t),
        _ => None,
    };
    let conversion_header = cols
        .get(Col::Metric(Metric::Conversions))
        .map(|i| headers[i].clone())
        .unwrap_or_default();
    let file_product = if direct.is_none() {
        first(Col::ProductId)
    } else {
        String::new()
    };
    let site_column = keys
        .iter()
        .any(|k| ["название площадки", "площадка", "placement"].contains(&k.as_str()));
    let shorthand = direct.is_some() && cols.get(Col::Placement).is_some() && !site_column;
    let has = |m: Metric| cols.get(Col::Metric(m)).is_some();
    let mut report_type = if (has(Metric::Orders) || has(Metric::ActualRevenue))
        && ![
            Metric::Impressions,
            Metric::Clicks,
            Metric::Spend,
            Metric::Visits,
        ]
        .iter()
        .any(|&m| has(m))
    {
        ReportType::Business
    } else if cols.get(Col::Query).is_some() {
        ReportType::Query
    } else if cols.get(Col::Placement).is_some() && !shorthand {
        ReportType::Placement
    } else {
        ReportType::Perf
    };
    let period_start = date(&first(Col::PeriodStart))
        .or(direct.as_ref().and_then(|d| d.from))
        .or(dates.first().copied());
    let period_end = date(&first(Col::PeriodEnd))
        .or(direct.as_ref().and_then(|d| d.to))
        .or(dates.last().copied());
    let dimensions: Vec<String> = headers
        .iter()
        .enumerate()
        .filter(|(j, h)| is_dimension(*j, h))
        .map(|(_, h)| h.clone())
        .collect();
    let mut meta = Meta {
        tool: direct
            .as_ref()
            .and_then(|d| d.tool)
            .or_else(|| tool_named(&named_tool)),
        campaign_type: first(Col::CampaignType),
        account_id: Some(first(Col::AccountId))
            .filter(|v| !v.is_empty())
            .or(direct.as_ref().map(|d| d.login.clone()))
            .unwrap_or_default(),
        currency: Some(first(Col::Currency).to_uppercase())
            .filter(|v| !v.is_empty())
            .or(direct.as_ref().map(|d| d.currency.clone()))
            .unwrap_or_default(),
        time_zone: Some(first(Col::TimeZone))
            .filter(|v| !v.is_empty())
            .or(direct.as_ref().map(|d| d.time_zone.clone()))
            .unwrap_or_default(),
        period_start,
        period_end,
        scope: if file_product.is_empty() {
            MetaScope::Company
        } else {
            MetaScope::Product
        },
        product_id: file_product,
        conversion_definition: match &direct {
            Some(d) if !d.conversion_definition.is_empty() => d.conversion_definition.clone(),
            Some(_) if PLAIN_CONVERSIONS.is_match(&conversion_header) => String::new(),
            _ => conversion_header.clone(),
        },
        conversion_kind: LEAD_HEADER
            .is_match(&conversion_header)
            .then_some(ConversionKind::Lead),
        sales_definition: if PAID_HEADER
            .is_match(&cell(&headers, cols.get(Col::Metric(Metric::Orders))).to_lowercase())
        {
            SalesDefinition::PaidSales
        } else {
            SalesDefinition::Orders
        },
        ..Meta::default()
    };
    let mut evidence = Evidence {
        company_id: first(Col::CompanyId),
        ..Evidence::default()
    };
    if let Some(d) = &mut direct {
        meta.attribution = d.attribution.clone();
        meta.vat = d.vat.clone();
        meta.coverage = d.coverage.clone();
        evidence.detected_tool = d.tool.map(Detected::Tool);
        evidence.detected_platform = Some(Platform::Yandex);
        d.sheet_name = sheet.name.clone();
        d.header_row = (hi + 1) as u32;
        d.dimensions = dimensions;
        d.totals = totals;
        d.kind = match report_type {
            ReportType::Query => DirectKind::Queries,
            ReportType::Placement => DirectKind::Sites,
            _ => match d.tool {
                Some(Tool::YandexSearch) => DirectKind::Search,
                Some(Tool::YandexRsya) => DirectKind::Rsya,
                _ if D_PERF.is_match(&d.title) => DirectKind::Summary,
                _ => DirectKind::Unknown,
            },
        };
        // «Отчёт по размещению в поиске» (legacy `g5ParseYandexSearchPlacement`): Search placement statistics.
        if D_PLACEMENT_REPORT.is_match(&d.title.to_lowercase().replace('ё', "е")) {
            report_type = ReportType::SearchPlacement;
            meta.tool = Some(Tool::YandexSearch);
            evidence.detected_tool = Some(Detected::Tool(Tool::YandexSearch));
        }
    } else {
        let tool_text = Some(first(Col::Tool))
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| preamble.clone());
        evidence.detected_tool = detect_tool(&tool_text);
        let platform_text = [first(Col::Platform), first(Col::Tool), preamble.clone()]
            .into_iter()
            .find(|v| !v.is_empty())
            .unwrap_or_default();
        evidence.detected_platform = platform_evidence(&platform_text);
    }
    Ok(Report {
        file_name: file_name.to_owned(),
        report_type,
        records,
        meta,
        evidence,
        errors,
        source_columns: headers,
        direct,
    })
}

// ---------- Direct campaign structure («Тексты») ----------

/// A row of the «Тексты» sheet of a Direct campaign export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = EvalImportStructureRow)]
pub struct StructureRow {
    pub group_id: String,
    pub group_name: String,
    pub ad_id: String,
    pub ad_type: String,
    pub title: String,
    pub title2: String,
    pub text: String,
    pub phrase_id: String,
    pub phrase: String,
    pub landing: String,
    pub region: String,
    pub ad_status: String,
    pub phrase_status: String,
    pub group_negatives: String,
}

/// The campaign a structure file describes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = EvalImportStructureCampaign)]
pub struct StructureCampaign {
    pub id: String,
    pub name: String,
    pub campaign_type: String,
    pub currency: String,
}

/// Distinct groups, ads, phrases, landings and regions of a structure file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = EvalImportStructureCounts)]
pub struct StructureCounts {
    pub groups: u32,
    pub ads: u32,
    pub phrases: u32,
    pub landings: u32,
    pub regions: u32,
    pub rows: u32,
}

/// A parsed Direct campaign structure (legacy `g5ParseYandexStructure`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = EvalImportStructure)]
pub struct StructureReport {
    pub file_name: String,
    pub campaign: StructureCampaign,
    pub records: Vec<StructureRow>,
    pub counts: StructureCounts,
    /// Same signature → «Импорт выполнен, изменений нет».
    pub signature: String,
}

/// `g5NormHeader`: lower case, no quotes, ё → е, punctuation as spaces, single spaces.
fn norm(value: &str) -> String {
    let lower = value.trim().to_lowercase().replace('ё', "е");
    let unquoted: String = lower
        .chars()
        .filter(|c| !matches!(c, '"' | '«' | '»'))
        .collect();
    let spaced = PUNCT.replace_all(&unquoted, " ");
    SPACES.replace_all(&spaced, " ").trim().to_owned()
}

/// `g5FindCol(headers, aliases, true)`: an exact header in alias order, else the first header containing an alias.
fn find_col(headers: &[String], aliases: &[&str]) -> Option<usize> {
    let normalized: Vec<String> = headers.iter().map(|h| norm(h)).collect();
    let needles: Vec<String> = aliases.iter().map(|a| norm(a)).collect();
    needles
        .iter()
        .find_map(|n| normalized.iter().position(|h| h == n))
        .or_else(|| {
            normalized
                .iter()
                .position(|h| needles.iter().any(|n| h.contains(n.as_str())))
        })
}

/// A value next to a label in the first 10 rows (legacy `g5YandexMetaValue`).
fn meta_value(rows: &[Vec<String>], labels: &[&str]) -> String {
    let labels: Vec<String> = labels.iter().map(|l| norm(l)).collect();
    for row in rows.iter().take(10) {
        for (c, value) in row.iter().enumerate() {
            let v = norm(value);
            if labels.iter().any(|l| v.contains(l.as_str())) {
                let next = cell(row, Some(c + 1));
                return if next.is_empty() {
                    cell(row, Some(c + 2))
                } else {
                    next
                };
            }
        }
    }
    String::new()
}

static TECHNICAL_ID: LazyLock<Regex> = LazyLock::new(|| re(r"^\d{1,5}$"));
static NUMERIC: LazyLock<Regex> = LazyLock::new(|| re(r"^\d+$"));

/// Parse the «Тексты» sheet; region ids are named from the «Регионы» sheet when present.
pub fn parse_structure(
    file_name: &str,
    rows: &[Vec<String>],
    regions: Option<&[Vec<String>]>,
) -> Result<StructureReport, ParseError> {
    const EXPECTED: [&str; 4] = ["id группы", "название группы", "id объявления", "фраза"];
    let joined = |r: &Vec<String>| norm(&r.join(" "));
    let header = rows
        .get(9)
        .filter(|r| EXPECTED.iter().any(|e| joined(r).contains(e)))
        .map(|_| 9)
        .or_else(|| {
            rows.iter().take(30).position(|r| {
                let j = joined(r);
                EXPECTED.iter().filter(|e| j.contains(*e)).count() >= 2
            })
        })
        .ok_or(ParseError::StructureNoHeader)?;
    let headers = &rows[header];
    let dictionary: BTreeMap<String, String> = regions
        .unwrap_or_default()
        .iter()
        .filter_map(|r| {
            let values: Vec<String> = r
                .iter()
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
                .collect();
            let id = values.iter().find(|v| NUMERIC.is_match(v))?;
            let name = values.iter().find(|v| {
                !NUMERIC.is_match(v)
                    && !["id", "код", "регион"].contains(&v.to_lowercase().as_str())
            })?;
            Some((id.clone(), name.clone()))
        })
        .collect();
    let col = |aliases: &[&str]| find_col(headers, aliases);
    let campaign_name_col = col(&["название кампании", "кампания"]);
    let group_id = col(&["id группы", "ид группы"]);
    let group_name = col(&["название группы"]);
    let group_number = col(&["номер группы", "№ группы"]);
    let phrase_id = col(&["id фразы", "ид фразы"]);
    let phrase = col(&["фраза с минус", "фраза"]);
    let ad_id = col(&["id объявления", "ид объявления"]);
    let ad_type = col(&["тип объявления"]);
    let title = col(&["заголовок 1"]);
    let title2 = col(&["заголовок 2"]);
    let text = col(&["текст объявления", "текст"]);
    let landing = col(&["ссылка", "url"]);
    let region = col(&["регион"]);
    let ad_status = col(&["статус объявления"]);
    let phrase_status = col(&["статус фразы"]);
    let group_negatives = col(&["минус-фразы на группу"]);
    let campaign_id = meta_value(
        rows,
        &[
            "id кампании",
            "номер кампании",
            "№ кампании",
            "№ заказа",
            "номер заказа",
        ],
    );
    if campaign_id.is_empty() {
        return Err(ParseError::StructureNoCampaign);
    }
    if TECHNICAL_ID.is_match(&campaign_id) {
        return Err(ParseError::StructureTechnicalId { value: campaign_id });
    }
    let campaign_type = meta_value(rows, &["тип кампании"]);
    let currency = meta_value(rows, &["валюта"]);
    let name = Some(cell(
        rows.get(header + 1).map_or(&[][..], |r| r),
        campaign_name_col,
    ))
    .filter(|v| !v.is_empty())
    .or_else(|| Some(meta_value(rows, &["название кампании"])).filter(|v| !v.is_empty()))
    .unwrap_or_else(|| format!("Кампания {campaign_id}"));
    let mut records = Vec::new();
    for row in rows.iter().skip(header + 1) {
        let g = Some(cell(row, group_id))
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| cell(row, group_number));
        let p = cell(row, phrase_id);
        let a = cell(row, ad_id);
        if g.is_empty() && p.is_empty() && a.is_empty() {
            continue;
        }
        let region_value = cell(row, region);
        records.push(StructureRow {
            group_id: g,
            group_name: cell(row, group_name),
            ad_id: a,
            ad_type: cell(row, ad_type),
            title: cell(row, title),
            title2: cell(row, title2),
            text: cell(row, text),
            phrase_id: p,
            phrase: cell(row, phrase),
            landing: cell(row, landing),
            region: dictionary
                .get(&region_value)
                .cloned()
                .unwrap_or(region_value),
            ad_status: cell(row, ad_status),
            phrase_status: cell(row, phrase_status),
            group_negatives: cell(row, group_negatives),
        });
    }
    if !records.iter().any(|r| !r.group_id.is_empty()) {
        return Err(ParseError::StructureNoGroups);
    }
    if !records
        .iter()
        .any(|r| !r.phrase_id.is_empty() || !r.phrase.is_empty())
    {
        return Err(ParseError::StructureNoPhrases);
    }
    let distinct = |f: fn(&StructureRow) -> &str| {
        records
            .iter()
            .map(f)
            .filter(|v| !v.is_empty())
            .collect::<BTreeSet<_>>()
            .len() as u32
    };
    let phrases = match distinct(|r| &r.phrase_id) {
        0 => distinct(|r| &r.phrase),
        n => n,
    };
    let counts = StructureCounts {
        groups: distinct(|r| &r.group_id),
        ads: distinct(|r| &r.ad_id),
        phrases,
        landings: distinct(|r| &r.landing),
        regions: distinct(|r| &r.region),
        rows: records.len() as u32,
    };
    let mut lines: Vec<String> = records
        .iter()
        .map(|r| {
            [
                r.group_id.as_str(),
                &r.ad_id,
                if r.phrase_id.is_empty() {
                    &r.phrase
                } else {
                    &r.phrase_id
                },
                &r.title,
                &r.title2,
                &r.text,
                &r.landing,
                &r.region,
                &r.ad_status,
                &r.phrase_status,
                &r.group_negatives,
            ]
            .join("|")
        })
        .collect();
    lines.sort();
    Ok(StructureReport {
        file_name: file_name.to_owned(),
        campaign: StructureCampaign {
            id: campaign_id,
            name,
            campaign_type: if campaign_type.is_empty() {
                "Другое".into()
            } else {
                campaign_type
            },
            currency,
        },
        records,
        counts,
        signature: lines.join("\n"),
    })
}

#[cfg(test)]
pub(crate) mod tests;

//! «Маркетинговый календарь событий» (docs/domain/03-calendar-reports-tools.md «Маркетинговый календарь событий»):
//! the project's approved events (with yearly repetition and per-occurrence execution), the quarterly catalogue of
//! occasions with their per-owner plans, the official holidays of Russia, and the views the page shows — a quarter
//! of three months with day marks, the selected day, the period list, undated entries, «Просрочено» and
//! «Ближайшее». Gate 5 reads [`forecast_counts`].
//!
//! Everything is computed for «today» in the project time zone, which the caller passes.

use std::collections::BTreeSet;

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use regex::Regex;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::marketing_view::id_key;
use crate::passport_metrics::date as strict_date;

/// «Тип».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = CalendarEventType)]
pub enum EventType {
    /// «Кампания».
    Campaign,
    /// «Публикация / контент».
    Content,
    /// «Проверка результата».
    Review,
    /// «Внутреннее событие» (the default).
    Internal,
    /// «Внешнее событие»: needs a checked source.
    External,
}

impl EventType {
    pub fn key(self) -> &'static str {
        match self {
            EventType::Campaign => "campaign",
            EventType::Content => "content",
            EventType::Review => "review",
            EventType::Internal => "internal",
            EventType::External => "external",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [
            EventType::Campaign,
            EventType::Content,
            EventType::Review,
            EventType::Internal,
            EventType::External,
        ]
        .into_iter()
        .find(|t| t.key() == s)
    }
}

/// The execution status of an event or of one occurrence of a yearly event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = CalendarEventStatus)]
pub enum Status {
    /// «Утверждено».
    Planned,
    /// «В работе».
    Working,
    /// «Выполнено».
    Done,
    /// «Отменено».
    Cancelled,
}

impl Status {
    pub fn key(self) -> &'static str {
        match self {
            Status::Planned => "planned",
            Status::Working => "working",
            Status::Done => "done",
            Status::Cancelled => "cancelled",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [
            Status::Planned,
            Status::Working,
            Status::Done,
            Status::Cancelled,
        ]
        .into_iter()
        .find(|t| t.key() == s)
    }

    fn open(self) -> bool {
        matches!(self, Status::Planned | Status::Working)
    }
}

/// «Представление».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = CalendarScope)]
pub enum Scope {
    /// «Все события».
    #[default]
    All,
    /// «Компания»: events without products.
    Company,
    /// «Продукт/Услуга»: the events of the selected product.
    Product,
    /// «По инструментам».
    Tool,
}

/// «Показать»: the period of «План периода».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = CalendarRange)]
pub enum Range {
    /// «День».
    Day,
    /// «7 дней».
    Week,
    /// «31 день».
    Month,
    /// «Квартал».
    #[default]
    Quarter,
}

/// «Решение» of a plan for a catalogue occasion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = CalendarDecision)]
pub enum Decision {
    /// «Использовать».
    Use,
    /// «Не использовать».
    NotUse,
    /// «Под вопросом».
    Question,
}

impl Decision {
    pub fn key(self) -> &'static str {
        match self {
            Decision::Use => "use",
            Decision::NotUse => "not_use",
            Decision::Question => "question",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Decision::Use, Decision::NotUse, Decision::Question]
            .into_iter()
            .find(|t| t.key() == s)
    }
}

/// The status pill of a saved plan (legacy `gate6EventStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = CalendarPlanStatus)]
pub enum PlanStatus {
    /// «Не начато».
    NotStarted,
    /// «В работе».
    InProgress,
    /// «Готово к подготовке».
    ReadyPrepare,
    /// «Готово к запуску».
    ReadyLaunch,
    /// «Проблема».
    Problem,
    /// «Исключено».
    Excluded,
}

/// A button on an event card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = CalendarAction)]
pub enum Action {
    /// «Взять в работу».
    Working,
    /// «Отметить выполненным».
    Done,
    /// «Отменить».
    Cancelled,
    /// «Отменить серию» (yearly events).
    Series,
    /// «Создать связанную задачу».
    Task,
}

/// The status shown on a card: an event's status, or a catalogue occasion («Календарный повод»).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = CalendarCardStatus)]
pub enum CardStatus {
    Planned,
    Working,
    Done,
    Cancelled,
    /// «Календарный повод».
    Reference,
}

impl From<Status> for CardStatus {
    fn from(s: Status) -> Self {
        match s {
            Status::Planned => CardStatus::Planned,
            Status::Working => CardStatus::Working,
            Status::Done => CardStatus::Done,
            Status::Cancelled => CardStatus::Cancelled,
        }
    }
}

/// «Инструмент»: the evaluation tool ids (legacy `G5_EVAL_TOOLS`), in catalogue order.
pub const TOOLS: [&str; 33] = [
    "yandex_metrika",
    "google_analytics",
    "yandex_direct",
    "yandex_search",
    "yandex_rsya",
    "yandex_organic",
    "google_search",
    "google_display",
    "google_organic",
    "youtube_content",
    "youtube_video",
    "meta_ads",
    "instagram_content",
    "facebook_content",
    "vk_ads",
    "vk_content",
    "telegram_ads",
    "telegram_seeding",
    "telegram_content",
    "email",
    "site",
    "pr",
    "yandex_business",
    "google_business",
    "articles_cases",
    "online_chat",
    "online_payment",
    "abandoned_cart",
    "review_collection",
    "referral",
    "loyalty",
    "crm",
    "other",
];

pub fn tool_known(id: &str) -> bool {
    TOOLS.contains(&id)
}

/// A tool is offered unless Gate 0 switched it off (`marketing_view::disabled_tools`); «no tool» is always shown.
pub fn tool_visible(id: &str, disabled: &BTreeSet<String>) -> bool {
    id.is_empty() || !disabled.contains(&id_key(id))
}

/// The tools of the «Инструмент» select: every visible one.
pub fn form_tools(disabled: &BTreeSet<String>) -> Vec<&'static str> {
    TOOLS
        .into_iter()
        .filter(|t| tool_visible(t, disabled))
        .collect()
}

/// How a catalogue occasion is dated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = CalendarTemplateDate)]
pub enum TemplateDate {
    /// «4 ноября».
    Day { month: u32, day: u32 },
    /// «13–14 сентября» (never placed on a day: the year-dependent reference text has no year).
    Days { month: u32, from: u32, to: u32 },
    /// «октябрь»: a month without a day.
    Month { month: u32 },
    /// «подвижная дата» (Масленица, Пасха).
    Movable,
}

/// An occasion of the quarterly catalogue (legacy `GATE6_QUARTERS`); names and ideas are in `ru.json`
/// `calendar.templates.<key>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Template {
    pub quarter: u32,
    pub key: &'static str,
    pub date: TemplateDate,
}

const fn day(quarter: u32, key: &'static str, month: u32, day: u32) -> Template {
    Template {
        quarter,
        key,
        date: TemplateDate::Day { month, day },
    }
}

const fn month(quarter: u32, key: &'static str, month: u32) -> Template {
    Template {
        quarter,
        key,
        date: TemplateDate::Month { month },
    }
}

const fn movable(quarter: u32, key: &'static str) -> Template {
    Template {
        quarter,
        key,
        date: TemplateDate::Movable,
    }
}

pub const TEMPLATES: [Template; 27] = [
    day(1, "new_year", 1, 1),
    day(1, "christmas", 1, 7),
    day(1, "old_new_year", 1, 13),
    day(1, "epiphany", 1, 19),
    day(1, "tatiana", 1, 25),
    day(1, "valentine", 2, 14),
    movable(1, "maslenitsa_q1"),
    day(1, "defender_day", 2, 23),
    day(1, "march_8", 3, 8),
    day(2, "april_1", 4, 1),
    day(2, "cosmonautics", 4, 12),
    movable(2, "easter_q2"),
    day(2, "may_1", 5, 1),
    day(2, "may_9", 5, 9),
    day(2, "russia_day", 6, 12),
    day(2, "june_22", 6, 22),
    day(2, "youth_day", 6, 27),
    day(3, "family_day", 7, 8),
    day(3, "flag_day", 8, 22),
    day(3, "knowledge_day", 9, 1),
    day(3, "icleaning_birthday", 9, 9),
    Template {
        quarter: 3,
        key: "moscow_day",
        date: TemplateDate::Days {
            month: 9,
            from: 13,
            to: 14,
        },
    },
    month(4, "autumn_control", 10),
    day(4, "unity_day", 11, 4),
    month(4, "black_friday", 11),
    day(4, "constitution_day", 12, 12),
    month(4, "new_year_preparation", 12),
];

impl Template {
    /// The stored key of a plan: `q4__unity_day`.
    pub fn full_key(&self) -> String {
        format!("q{}__{}", self.quarter, self.key)
    }

    /// The day of the occasion in a year: «День молодёжи» is dated only in 2026 (the catalogue's reference text
    /// is year-dependent), «День города Москвы» and the movable feasts never.
    pub fn day_in(&self, year: i32) -> Option<NaiveDate> {
        match self.date {
            TemplateDate::Day { month, day } if self.key != "youth_day" || year == 2026 => {
                NaiveDate::from_ymd_opt(year, month, day)
            }
            _ => None,
        }
    }
}

pub fn template(full_key: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|t| t.full_key() == full_key)
}

/// The days the official holidays of Russia cover (Минтруд России, статья 112 ТК РФ); titles in `ru.json`
/// `calendar.holidays.<MM-DD>`. Shown only for 2026–2027 and a geography naming the country.
pub const HOLIDAYS: [&str; 14] = [
    "01-01", "01-02", "01-03", "01-04", "01-05", "01-06", "01-07", "01-08", "02-23", "03-08",
    "05-01", "05-09", "06-12", "11-04",
];

/// The catalogue occasion a holiday day belongs to: its card carries the official source instead of a separate line.
const HOLIDAY_TEMPLATES: [(&str, &str); 8] = [
    ("01-01", "new_year"),
    ("01-07", "christmas"),
    ("02-23", "defender_day"),
    ("03-08", "march_8"),
    ("05-01", "may_1"),
    ("05-09", "may_9"),
    ("06-12", "russia_day"),
    ("11-04", "unity_day"),
];

/// docs «Official holidays»: the geography must name the country explicitly («Россия», «Российская Федерация»,
/// «РФ», «Russia», «Russian Federation», optionally followed by `,` or `;`); a city or the time zone alone is not
/// enough.
pub fn russia(geography: &str) -> bool {
    let g = geography.trim().to_lowercase();
    [
        "российская федерация",
        "russian federation",
        "россия",
        "russia",
        "рф",
    ]
    .iter()
    .any(|p| {
        g.strip_prefix(p)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with([',', ';']))
    })
}

/// The official holiday of a day (`MM-DD`), if any.
pub fn holiday(date: NaiveDate, geography: &str) -> Option<&'static str> {
    if !(2026..=2027).contains(&date.year()) || !russia(geography) {
        return None;
    }
    let key = date.format("%m-%d").to_string();
    HOLIDAYS.iter().copied().find(|h| *h == key)
}

/// A quarter: three months, its first and last day, «N-й квартал YYYY».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = CalendarQuarter)]
pub struct Quarter {
    pub number: u32,
    pub year: i32,
    pub start: NaiveDate,
    pub end: NaiveDate,
    /// The first day of each month.
    pub months: Vec<NaiveDate>,
}

/// docs «Views»: «Сегодня … в HH:MM · <zone> (часовой пояс проекта)». The project time zone of the passport,
/// Europe/Moscow when unset or unknown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clock {
    pub zone: String,
    pub today: NaiveDate,
    pub time: String,
}

pub fn clock(zone: Option<&str>, now: DateTime<Utc>) -> Clock {
    let tz = zone
        .and_then(|z| z.parse::<chrono_tz::Tz>().ok())
        .unwrap_or(chrono_tz::Europe::Moscow);
    let local = now.with_timezone(&tz);
    Clock {
        zone: tz.name().to_owned(),
        today: local.date_naive(),
        time: local.format("%H:%M").to_string(),
    }
}

/// The quarter of a day, `shift` quarters away.
pub fn quarter_of(day: NaiveDate, shift: i32) -> Quarter {
    let index = day.year() * 12 + (day.month0() as i32 / 3) * 3 + shift * 3;
    let first = |i: i32| {
        NaiveDate::from_ymd_opt(i.div_euclid(12), i.rem_euclid(12) as u32 + 1, 1)
            .expect("month start")
    };
    let months: Vec<NaiveDate> = (0..3).map(|k| first(index + k)).collect();
    Quarter {
        number: (index.rem_euclid(12) / 3) as u32 + 1,
        year: index.div_euclid(12),
        start: months[0],
        end: first(index + 3) - Duration::days(1),
        months,
    }
}

/// The days «План периода» covers: «Квартал» the whole quarter, else from the selected day — the day itself, 7 or
/// 31 days — but not past the quarter's end.
pub fn period(range: Range, date: NaiveDate, quarter: &Quarter) -> (NaiveDate, NaiveDate) {
    let days = match range {
        Range::Day => 0,
        Range::Week => 6,
        Range::Month => 30,
        Range::Quarter => return (quarter.start, quarter.end),
    };
    (date, (date + Duration::days(days)).min(quarter.end))
}

/// A stored day of a yearly event: its own execution status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub date: NaiveDate,
    pub status: Status,
    pub completed_at: Option<DateTime<Utc>>,
    pub task_id: Option<Uuid>,
}

/// «Источник внешнего события».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = CalendarSource)]
pub struct ExternalSource {
    pub href: String,
    pub checked: NaiveDate,
    pub geography: String,
}

/// An approved event («Утвердить мероприятие»).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: Uuid,
    pub title: String,
    pub date: NaiveDate,
    /// «Начать подготовку».
    pub preparation: Option<NaiveDate>,
    pub kind: EventType,
    /// A [`TOOLS`] id or empty («Без инструмента»).
    pub tool: String,
    pub format: String,
    /// «Действие и подготовка».
    pub details: String,
    /// Empty = «Компания».
    pub product_ids: Vec<Uuid>,
    /// «Ежегодно в тот же день».
    pub yearly: bool,
    /// One-off events: their status. Yearly events: planned, or cancelled by «Отменить серию».
    pub status: Status,
    pub completed_at: Option<DateTime<Utc>>,
    /// The journal task «Создать связанную задачу» made (one-off events).
    pub task_id: Option<Uuid>,
    pub source: Option<ExternalSource>,
    /// Yearly events: the days with their own status.
    pub runs: Vec<Run>,
    /// Optimistic concurrency: the value of the last change.
    pub revision: String,
}

impl Event {
    fn run(&self, date: NaiveDate) -> Option<&Run> {
        self.runs.iter().find(|r| r.date == date)
    }

    /// The status of the occurrence on `date`.
    pub fn status_on(&self, date: NaiveDate) -> Status {
        if !self.yearly {
            return self.status;
        }
        match self.run(date) {
            Some(r) => r.status,
            None if self.status == Status::Cancelled => Status::Cancelled,
            None => Status::Planned,
        }
    }

    fn task_on(&self, date: NaiveDate) -> Option<Uuid> {
        if self.yearly {
            self.run(date).and_then(|r| r.task_id)
        } else {
            self.task_id
        }
    }

    fn completed_on(&self, date: NaiveDate) -> Option<DateTime<Utc>> {
        if self.yearly {
            self.run(date).and_then(|r| r.completed_at)
        } else {
            self.completed_at
        }
    }

    /// The days the event falls on within `from..=to`: its date, and for a yearly event the same day of every year
    /// from its own (29 February only in leap years).
    pub fn days(&self, from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
        let mut days = vec![self.date];
        if self.yearly {
            for year in self.date.year().max(from.year())..=to.year() {
                if let Some(d) = NaiveDate::from_ymd_opt(year, self.date.month(), self.date.day())
                    && !days.contains(&d)
                {
                    days.push(d);
                }
            }
        }
        days.retain(|d| *d >= from && *d <= to);
        days
    }

    /// The preparation day of an occurrence: as many days before it as the stored preparation is before the date.
    pub fn preparation_on(&self, date: NaiveDate) -> Option<NaiveDate> {
        self.preparation.map(|p| date - (self.date - p))
    }

    /// Something was executed: a linked task, a stored run or a completion.
    pub fn has_history(&self) -> bool {
        self.task_id.is_some() || !self.runs.is_empty() || self.status == Status::Done
    }

    fn has_tasks_or_done(&self) -> bool {
        self.task_id.is_some()
            || self
                .runs
                .iter()
                .any(|r| r.task_id.is_some() || r.status == Status::Done)
            || self.status == Status::Done
    }
}

/// A plan for a catalogue occasion («Запланировать»): per owner (`None` = «Компания»), without a year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// [`Template::full_key`].
    pub key: String,
    pub product_id: Option<Uuid>,
    pub decision: Option<Decision>,
    pub campaign: String,
    /// «Подготовка и срок»: free text; a date in it marks the preparation day.
    pub preparation: String,
}

impl Plan {
    /// A plan with nothing in it is not kept.
    pub fn empty(&self) -> bool {
        self.decision.is_none()
            && self.campaign.trim().is_empty()
            && self.preparation.trim().is_empty()
    }
}

fn ascii_word(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The deadline text in a plan's «Подготовка и срок» (legacy `gate6ExtractDeadline`): the leftmost
/// `20YY-MM-DD`, `D.M[.YY[YY]]` or «D <месяца>» (the last only before a Latin letter or digit, as legacy's `\b`).
pub fn deadline_text(text: &str) -> Option<String> {
    static PATTERNS: std::sync::OnceLock<[Regex; 3]> = std::sync::OnceLock::new();
    let [iso, numeric, words] = PATTERNS.get_or_init(|| {
        [
            Regex::new(r"^20[0-9]{2}-[0-9]{2}-[0-9]{2}").expect("regex"),
            Regex::new(r"^([0-9]{1,2}[./][0-9]{1,2}(?:[./][0-9]{2,4})?)(?:[^0-9A-Za-z_]|$)").expect("regex"),
            Regex::new(
                r"(?i)^([0-9]{1,2}\s+(?:января|февраля|марта|апреля|мая|июня|июля|августа|сентября|октября|ноября|декабря))[0-9A-Za-z_]",
            )
            .expect("regex"),
        ]
    });
    let mut prev: Option<char> = None;
    for (i, c) in text.char_indices() {
        let rest = &text[i..];
        if let Some(m) = iso.find(rest) {
            return Some(m.as_str().to_owned());
        }
        if c.is_ascii_digit() && !ascii_word(prev) {
            for re in [numeric, words] {
                if let Some(m) = re.captures(rest).and_then(|c| c.get(1)) {
                    return Some(m.as_str().to_owned());
                }
            }
        }
        prev = Some(c);
    }
    None
}

/// The day a deadline text names: `YYYY-MM-DD` or `D.M.YYYY`; a day without a year names none.
pub fn deadline_day(text: &str) -> Option<NaiveDate> {
    if let Some(d) = strict_date(text) {
        return Some(d);
    }
    let parts: Vec<&str> = text.split(['.', '/']).collect();
    match parts.as_slice() {
        [d, m, y]
            if (1..=2).contains(&d.len())
                && (1..=2).contains(&m.len())
                && y.len() == 4
                && [d, m, y]
                    .iter()
                    .all(|p| p.bytes().all(|b| b.is_ascii_digit())) =>
        {
            NaiveDate::from_ymd_opt(y.parse().ok()?, m.parse().ok()?, d.parse().ok()?)
        }
        _ => None,
    }
}

/// The preparation day of a plan, unless the plan says «Не использовать».
pub fn plan_preparation(plan: &Plan) -> Option<NaiveDate> {
    if plan.decision == Some(Decision::NotUse) {
        return None;
    }
    deadline_text(&plan.preparation).and_then(|t| deadline_day(&t))
}

/// legacy `gate6PrepReady`: «готов…» / «запущено» / «запуск готов» as a whole word in legacy's ASCII `\b` sense
/// (so only between Latin letters or digits).
fn preparation_ready(text: &str) -> bool {
    let lower = text.to_lowercase();
    [
        "готов",
        "готово",
        "готовы",
        "готова",
        "запущено",
        "запуск готов",
    ]
    .iter()
    .any(|word| {
        lower.match_indices(word).any(|(i, w)| {
            ascii_word(lower[..i].chars().next_back())
                && ascii_word(lower[i + w.len()..].chars().next())
        })
    })
}

/// docs «Plans for occasions»: the status pill of a saved plan.
pub fn plan_status(plan: &Plan, today: NaiveDate) -> PlanStatus {
    match plan.decision {
        Some(Decision::NotUse) => return PlanStatus::Excluded,
        None => return PlanStatus::NotStarted,
        _ => {}
    }
    if plan.campaign.trim().is_empty() || plan.preparation.trim().is_empty() {
        return PlanStatus::InProgress;
    }
    let ready = preparation_ready(&plan.preparation);
    let soon = deadline_text(&plan.preparation)
        .and_then(|t| strict_date(&t))
        .is_some_and(|d| (0..=7).contains(&(d - today).num_days()));
    if soon && !ready {
        PlanStatus::Problem
    } else if ready {
        PlanStatus::ReadyLaunch
    } else {
        PlanStatus::ReadyPrepare
    }
}

/// Validated fields of «Добавить действие» / «Редактировать мероприятие».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventInput {
    pub title: String,
    pub date: NaiveDate,
    pub preparation: Option<NaiveDate>,
    pub kind: EventType,
    pub tool: String,
    pub format: String,
    pub details: String,
    pub product_ids: Vec<Uuid>,
    pub yearly: bool,
    pub source: Option<ExternalSource>,
}

/// What the form sends, as text.
#[derive(Debug, Clone, Default)]
pub struct RawInput<'a> {
    pub title: &'a str,
    pub date: &'a str,
    pub preparation: &'a str,
    pub kind: &'a str,
    pub tool: &'a str,
    pub format: &'a str,
    pub details: &'a str,
    pub product_ids: &'a [Uuid],
    pub yearly: bool,
    pub source: &'a str,
    pub checked: &'a str,
    pub geography: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CalendarError {
    /// «Проверьте название, дату, срок подготовки, платформу и выбранные продукты.»
    #[error("check the title, the date, the preparation, the tool and the products")]
    Invalid,
    /// «Для внешнего события укажите ссылку на источник и дату его проверки.»
    #[error("an external event needs a source link and its check date")]
    External,
    /// «У мероприятия есть связанная задача или история выполнения. …»
    #[error("the date and the repetition are fixed by a task or an execution")]
    DateLocked,
    /// «Принадлежность и платформа зафиксированы связанной задачей или выполнением.»
    #[error("the owners and the tool are fixed by a task or an execution")]
    OwnerLocked,
    /// The action does not apply to the occurrence (closed, no such day, …).
    #[error("the action does not apply")]
    Action,
}

fn cut(s: &str, max: usize) -> String {
    s.trim().chars().take(max).collect()
}

/// docs «Events»: the form's rules (legacy `g6CalendarEventInput`). Text fields are trimmed and cut (title 220,
/// format 160, details 1000, link 1000, geography 160); an external event's geography defaults to the project's.
pub fn validate(
    raw: &RawInput<'_>,
    products: &[Uuid],
    project_geography: &str,
    today: NaiveDate,
) -> Result<EventInput, CalendarError> {
    let title = cut(raw.title, 220);
    let date = strict_date(raw.date.trim());
    let preparation = strict_date(raw.preparation.trim());
    let kind = EventType::parse(raw.kind.trim());
    let tool = raw.tool.trim();
    let mut product_ids: Vec<Uuid> = Vec::new();
    for id in raw.product_ids {
        if !product_ids.contains(id) {
            product_ids.push(*id);
        }
    }
    let (Some(date), Some(kind)) = (date, kind) else {
        return Err(CalendarError::Invalid);
    };
    if title.is_empty()
        || (!tool.is_empty() && !tool_known(tool))
        || (!raw.preparation.trim().is_empty() && preparation.is_none())
        || preparation.is_some_and(|p| p > date)
        || product_ids.iter().any(|id| !products.contains(id))
    {
        return Err(CalendarError::Invalid);
    }
    let source = if kind == EventType::External {
        let href = cut(raw.source, 1000);
        let safe = url::Url::parse(&href)
            .ok()
            .filter(|u| matches!(u.scheme(), "http" | "https"))
            .map(|u| u.to_string());
        let checked = strict_date(raw.checked.trim());
        match (safe, checked) {
            (Some(href), Some(checked)) if checked <= today => Some(ExternalSource {
                href,
                checked,
                geography: Some(cut(raw.geography, 160))
                    .filter(|g| !g.is_empty())
                    .unwrap_or_else(|| cut(project_geography, 160)),
            }),
            _ => return Err(CalendarError::External),
        }
    } else {
        None
    };
    Ok(EventInput {
        title,
        date,
        preparation,
        kind,
        tool: tool.to_owned(),
        format: cut(raw.format, 160),
        details: cut(raw.details, 1000),
        product_ids,
        yearly: raw.yearly,
        source,
    })
}

/// docs «Events»: an edit may not move the date or the repetition of an event with a task or an execution, nor
/// change its products or tool once a task or a completion exists.
pub fn check_edit(existing: &Event, input: &EventInput) -> Result<(), CalendarError> {
    if existing.has_history() && (input.date != existing.date || input.yearly != existing.yearly) {
        return Err(CalendarError::DateLocked);
    }
    let sorted = |ids: &[Uuid]| {
        let mut v = ids.to_vec();
        v.sort();
        v
    };
    if existing.has_tasks_or_done()
        && (input.tool != existing.tool
            || sorted(&input.product_ids) != sorted(&existing.product_ids))
    {
        return Err(CalendarError::OwnerLocked);
    }
    Ok(())
}

/// What an action changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// The status of the event (one-off) or of the run of `date` (yearly).
    Status {
        status: Status,
        completed_at: Option<DateTime<Utc>>,
    },
    /// «Отменить серию»: the yearly event is cancelled.
    Series,
    /// «Создать связанную задачу»: a journal task «<title>» due on the occurrence's preparation day, else its day.
    Task { title: String, due: NaiveDate },
}

/// docs «Events»: the actions of an occurrence (legacy `g6CalendarAction`). Planned → in work / done / cancelled;
/// in work → done / cancelled; a cancelled series takes nothing.
pub fn action(
    event: &Event,
    date: NaiveDate,
    action: Action,
    now: DateTime<Utc>,
) -> Result<Change, CalendarError> {
    if event.days(date, date).is_empty() || event.status == Status::Cancelled {
        return Err(CalendarError::Action);
    }
    let status = event.status_on(date);
    match action {
        Action::Task => {
            if status == Status::Cancelled || event.task_on(date).is_some() {
                return Err(CalendarError::Action);
            }
            Ok(Change::Task {
                title: event.title.clone(),
                due: event.preparation_on(date).unwrap_or(date),
            })
        }
        Action::Series if event.yearly => Ok(Change::Series),
        Action::Series => Err(CalendarError::Action),
        Action::Working | Action::Done | Action::Cancelled => {
            let next = match action {
                Action::Working => Status::Working,
                Action::Done => Status::Done,
                _ => Status::Cancelled,
            };
            let allowed = match status {
                Status::Planned => true,
                Status::Working => next != Status::Working,
                _ => false,
            };
            if !allowed {
                return Err(CalendarError::Action);
            }
            Ok(Change::Status {
                status: next,
                completed_at: (next == Status::Done).then_some(now),
            })
        }
    }
}

/// The buttons of an occurrence card.
pub fn actions(event: &Event, date: NaiveDate, task_exists: bool) -> Vec<Action> {
    let status = event.status_on(date);
    let closed =
        event.status == Status::Cancelled || matches!(status, Status::Done | Status::Cancelled);
    let mut out = Vec::new();
    if closed {
        return out;
    }
    if status == Status::Planned {
        out.push(Action::Working);
    }
    out.extend([Action::Done, Action::Cancelled]);
    if event.yearly {
        out.push(Action::Series);
    }
    if !(task_exists && event.task_on(date).is_some()) {
        out.push(Action::Task);
    }
    out
}

/// The view the page asks for.
#[derive(Debug, Clone, Default)]
pub struct ViewRequest<'a> {
    pub scope: Scope,
    pub product: Option<Uuid>,
    /// The chosen day; `None` = today.
    pub date: Option<NaiveDate>,
    pub range: Range,
    /// «Платформа»: a tool id or `None` for «Все платформы».
    pub tool: Option<&'a str>,
}

/// The project data the calendar reads.
#[derive(Debug, Clone)]
pub struct Data<'a> {
    pub today: NaiveDate,
    /// In catalogue order.
    pub products: &'a [Uuid],
    pub project_name: &'a str,
    pub geography: &'a str,
    pub events: &'a [Event],
    pub plans: &'a [Plan],
    pub disabled: &'a BTreeSet<String>,
    /// Journal tasks that still exist.
    pub tasks: &'a [Uuid],
}

/// A saved or prospective plan on an occasion card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = CalendarPlanView)]
pub struct PlanView {
    /// `null` = «Компания».
    pub owner: Option<Uuid>,
    /// `false`: the empty «Запланировать» form of the shown owner.
    pub stored: bool,
    /// «План из прежней таблицы · год не указан»: the plan has no year of its own.
    pub yearless: bool,
    /// The pill and the decision, once anything was saved.
    pub status: Option<PlanStatus>,
    pub decision: Option<Decision>,
    pub campaign: String,
    pub preparation: String,
}

/// A catalogue occasion on a card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = CalendarTemplateCard)]
pub struct TemplateCard {
    /// The stored key, `q4__unity_day`.
    pub key: String,
    /// The `ru.json` key, `unity_day`.
    pub name: String,
    /// Undated occasions: «октябрь», «27 июня», «подвижная дата».
    pub label: Option<TemplateDate>,
    /// The selected day is an official holiday of this occasion: «Россия · Минтруд России · статья 112 ТК РФ».
    pub holiday: bool,
    /// «Памятная дата · Россия · Минпросвещения России» (12 December).
    pub reference: bool,
    pub plans: Vec<PlanView>,
}

/// An event on a card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = CalendarEventCard)]
pub struct EventCard {
    pub id: Uuid,
    pub title: String,
    /// The stored date (the form; a yearly event's first day).
    pub base_date: NaiveDate,
    /// The stored «Начать подготовку».
    pub base_preparation: Option<NaiveDate>,
    /// The preparation day of this occurrence: «Подготовка к …».
    pub preparation: Option<NaiveDate>,
    /// «· срок прошёл».
    pub preparation_late: bool,
    #[serde(rename = "type")]
    pub kind: EventType,
    /// A [`TOOLS`] id, or empty.
    pub tool: String,
    pub format: String,
    pub details: String,
    pub product_ids: Vec<Uuid>,
    pub yearly: bool,
    /// «Выполнено …».
    pub completed_at: Option<DateTime<Utc>>,
    pub source: Option<ExternalSource>,
    pub actions: Vec<Action>,
    /// «Открыть задачу».
    pub task: Option<Uuid>,
    /// «Редактировать мероприятие» (not for a cancelled series or one-off).
    pub editable: bool,
    pub revision: String,
}

/// One card: an occurrence of an event or a catalogue occasion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = CalendarCard)]
pub struct Card {
    pub date: Option<NaiveDate>,
    pub status: CardStatus,
    pub event: Option<EventCard>,
    pub template: Option<TemplateCard>,
}

/// «Подготовка · …» on the selected day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = CalendarPreparation)]
pub struct Preparation {
    /// The event, or `null` for an occasion.
    pub event: Option<Uuid>,
    pub title: String,
    /// The occasion's `ru.json` key.
    pub template: Option<String>,
    pub owner: Option<Uuid>,
    /// «мероприятие …», or `null`: «дата мероприятия уточняется».
    pub event_date: Option<NaiveDate>,
}

/// Marks of a day in the quarter grid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = CalendarDayMarks)]
pub struct DayMarks {
    pub date: NaiveDate,
    /// «Мероприятие».
    pub event: bool,
    /// «Подготовка».
    pub prep: bool,
    /// «Праздник»: `MM-DD`.
    pub holiday: Option<String>,
}

/// «Ближайшее» / a «Просроченные действия» entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = CalendarDue)]
pub struct Due {
    pub date: NaiveDate,
    pub event: Uuid,
    pub title: String,
}

/// Why «ИИ · Предложить план» is unavailable (the AI planner is not ported, so it always is).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = CalendarAiLimit)]
pub enum AiLimit {
    /// «Выберите период, в котором ещё можно запланировать действия.»
    Period,
    /// «Для новых рекомендаций нужен доступный инструмент Gate 2 или Gate 3 в выбранной области.»
    Tool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = CalendarView)]
pub struct View {
    pub today: NaiveDate,
    pub quarter: Quarter,
    /// ‹ «Предыдущий квартал» / › «Следующий квартал»: the first day of that quarter (none outside 1901–2099).
    pub quarter_back: Option<NaiveDate>,
    pub quarter_forward: Option<NaiveDate>,
    /// The selected day («События …»).
    pub date: NaiveDate,
    pub scope: Scope,
    pub range: Range,
    /// The product of «Выбранный продукт» (product scope).
    pub product: Option<Uuid>,
    pub tool: Option<String>,
    /// Days of the quarter with a mark.
    pub marks: Vec<DayMarks>,
    pub next: Option<Due>,
    /// «Просрочено N»; the list shows the first 30.
    pub overdue_count: usize,
    pub overdue: Vec<Due>,
    /// An official holiday of the selected day not tied to a shown occasion: «<title> · Россия · …».
    pub day_holiday: Option<String>,
    pub day: Vec<Card>,
    pub day_preparations: Vec<Preparation>,
    pub period_from: NaiveDate,
    pub period_to: NaiveDate,
    /// «… · N»: every occurrence of the period, the selected day's included.
    pub period_count: usize,
    /// The period's occurrences not on the selected day.
    pub period: Vec<Card>,
    /// «Периоды и записи без точной даты».
    pub undated: Vec<Card>,
    /// «Платформа»: the tools the entries use (and the chosen one).
    pub tool_options: Vec<String>,
    /// «Инструмент» of the form.
    pub form_tools: Vec<String>,
    pub ai_limit: AiLimit,
}

/// A row of the calendar: an event or a catalogue occasion of the shown year.
struct Row<'a> {
    event: Option<&'a Event>,
    template: Option<&'static Template>,
    date: Option<NaiveDate>,
    plans: Vec<&'a Plan>,
    cancelled: bool,
}

struct Occurrence<'a, 'r> {
    row: &'r Row<'a>,
    date: NaiveDate,
    status: CardStatus,
    preparation: Option<NaiveDate>,
}

fn owner_visible(scope: Scope, product: Option<Uuid>, owner: Option<Uuid>) -> bool {
    (scope != Scope::Company || owner.is_none()) && (scope != Scope::Product || owner == product)
}

/// The occasions of the shown year with their visible plans, then the events (legacy `g6CalendarLegacyEntries`):
/// dated occasions of every quarter; undated ones of the shown quarter, or of any quarter once planned.
fn rows<'a>(
    data: &Data<'a>,
    scope: Scope,
    product: Option<Uuid>,
    year: i32,
    quarter: u32,
) -> Vec<Row<'a>> {
    let mut out: Vec<Row<'a>> = Vec::new();
    let order = |p: &Plan| {
        p.product_id.map_or(0, |id| {
            1 + data
                .products
                .iter()
                .position(|x| *x == id)
                .unwrap_or(usize::MAX - 1)
        })
    };
    let mut plans: Vec<&Plan> = data
        .plans
        .iter()
        .filter(|p| !p.empty())
        .filter(|p| p.product_id.is_none_or(|id| data.products.contains(&id)))
        .filter(|p| owner_visible(scope, product, p.product_id))
        .collect();
    plans.sort_by_key(|p| order(p));
    let icleaning = data.project_name.trim().eq_ignore_ascii_case("icleaning");
    let push = |t: &'static Template, plan: Option<&'a Plan>, out: &mut Vec<Row<'a>>| {
        let date = t.day_in(year);
        let i = match out
            .iter()
            .position(|r| r.template.is_some_and(|x| x.key == t.key))
        {
            Some(i) => i,
            None => {
                out.push(Row {
                    event: None,
                    template: Some(t),
                    date,
                    plans: Vec::new(),
                    cancelled: false,
                });
                out.len() - 1
            }
        };
        if let Some(p) = plan {
            out[i].plans.push(p);
        }
    };
    for p in &plans {
        if let Some(t) = TEMPLATES.iter().find(|t| t.full_key() == p.key) {
            push(t, Some(p), &mut out);
        }
    }
    for t in &TEMPLATES {
        if t.key == "icleaning_birthday" && !icleaning {
            continue;
        }
        if t.day_in(year).is_none() && t.quarter != quarter {
            continue;
        }
        push(t, None, &mut out);
    }
    for r in &mut out {
        r.cancelled =
            !r.plans.is_empty() && r.plans.iter().all(|p| p.decision == Some(Decision::NotUse));
    }
    out.extend(data.events.iter().map(|e| Row {
        event: Some(e),
        template: None,
        date: Some(e.date),
        plans: Vec::new(),
        cancelled: false,
    }));
    out
}

/// legacy `g6CalendarVisible`: tools Gate 0 switched off are hidden; a chosen platform keeps only its events (an
/// occasion's plans carry no tool, so occasions drop out); events follow the scope's owner.
fn visible(
    row: &Row<'_>,
    req: &ViewRequest<'_>,
    product: Option<Uuid>,
    disabled: &BTreeSet<String>,
) -> bool {
    let tool = req
        .tool
        .filter(|t| tool_visible(t, disabled) && !t.is_empty());
    match row.event {
        None => tool.is_none(),
        Some(e) => {
            tool_visible(&e.tool, disabled)
                && tool.is_none_or(|t| e.tool == t)
                && (req.scope != Scope::Company || e.product_ids.is_empty())
                && (req.scope != Scope::Product
                    || product.is_some_and(|p| e.product_ids.contains(&p)))
        }
    }
}

fn occurrences<'a, 'r>(
    rows: &'r [Row<'a>],
    from: NaiveDate,
    to: NaiveDate,
) -> Vec<Occurrence<'a, 'r>> {
    let mut out = Vec::new();
    for row in rows {
        match (row.event, row.date) {
            (Some(e), _) => {
                for d in e.days(from, to) {
                    out.push(Occurrence {
                        row,
                        date: d,
                        status: e.status_on(d).into(),
                        preparation: e.preparation_on(d),
                    });
                }
            }
            (None, Some(d)) if d >= from && d <= to => out.push(Occurrence {
                row,
                date: d,
                status: if row.cancelled {
                    CardStatus::Cancelled
                } else {
                    CardStatus::Reference
                },
                preparation: None,
            }),
            _ => {}
        }
    }
    out.sort_by(|a, b| {
        a.date.cmp(&b.date).then_with(|| {
            let title = |o: &Occurrence<'_, '_>| o.row.event.map(|e| e.title.to_lowercase());
            title(a).cmp(&title(b))
        })
    });
    out
}

/// The preparation days inside `from..=to`: plans' deadlines (not «Не использовать») and the preparation of open
/// event occurrences.
fn preparations(rows: &[Row<'_>], from: NaiveDate, to: NaiveDate) -> Vec<(NaiveDate, Preparation)> {
    let mut out: Vec<(NaiveDate, Preparation)> = Vec::new();
    for row in rows {
        if let Some(t) = row.template {
            for p in &row.plans {
                if let Some(d) = plan_preparation(p).filter(|d| *d >= from && *d <= to) {
                    let item = Preparation {
                        event: None,
                        title: String::new(),
                        template: Some(t.key.to_owned()),
                        owner: p.product_id,
                        event_date: row.date,
                    };
                    if !out.iter().any(|(x, y)| *x == d && *y == item) {
                        out.push((d, item));
                    }
                }
            }
        }
        if let Some(e) = row.event
            && let Some(p) = e.preparation
            && e.status != Status::Cancelled
        {
            let offset = e.date - p;
            for d in e.days(from + offset, to + offset) {
                if e.status_on(d).open() {
                    out.push((
                        d - offset,
                        Preparation {
                            event: Some(e.id),
                            title: e.title.clone(),
                            template: None,
                            owner: None,
                            event_date: Some(d),
                        },
                    ));
                }
            }
        }
    }
    out
}

fn template_card(
    row: &Row<'_>,
    req: &ViewRequest<'_>,
    product: Option<Uuid>,
    data: &Data<'_>,
) -> Option<TemplateCard> {
    let t = row.template?;
    let mut plans: Vec<PlanView> = row
        .plans
        .iter()
        .map(|p| PlanView {
            owner: p.product_id,
            stored: true,
            yearless: row.date.is_some(),
            status: Some(plan_status(p, data.today)),
            decision: p.decision,
            campaign: p.campaign.clone(),
            preparation: p.preparation.clone(),
        })
        .collect();
    let prospective = if req.scope == Scope::Product {
        product
    } else {
        None
    };
    if plans.is_empty() && (req.scope != Scope::Product || prospective.is_some()) {
        plans.push(PlanView {
            owner: prospective,
            stored: false,
            yearless: false,
            status: None,
            decision: None,
            campaign: String::new(),
            preparation: String::new(),
        });
    }
    Some(TemplateCard {
        key: t.full_key(),
        name: t.key.to_owned(),
        label: row.date.is_none().then_some(t.date),
        holiday: false,
        reference: t.key == "constitution_day" && row.date.is_some(),
        plans,
    })
}

fn event_card(
    e: &Event,
    date: NaiveDate,
    preparation: Option<NaiveDate>,
    data: &Data<'_>,
) -> EventCard {
    let status = e.status_on(date);
    let closed =
        e.status == Status::Cancelled || matches!(status, Status::Done | Status::Cancelled);
    let task = e.task_on(date).filter(|t| data.tasks.contains(t));
    EventCard {
        id: e.id,
        title: e.title.clone(),
        base_date: e.date,
        base_preparation: e.preparation,
        preparation,
        preparation_late: !closed && preparation.is_some_and(|p| p < data.today),
        kind: e.kind,
        tool: e.tool.clone(),
        format: e.format.clone(),
        details: e.details.clone(),
        product_ids: e.product_ids.clone(),
        yearly: e.yearly,
        completed_at: e.completed_on(date),
        source: e.source.clone(),
        actions: actions(e, date, task.is_some()),
        task,
        editable: e.status != Status::Cancelled,
        revision: e.revision.clone(),
    }
}

/// docs «Views»: the quarter, the selected day, the period list, the undated entries and the due lists.
pub fn view(data: &Data<'_>, req: &ViewRequest<'_>) -> View {
    let today = data.today;
    let date = req
        .date
        .filter(|d| (1901..=2099).contains(&d.year()))
        .unwrap_or(today);
    let quarter = quarter_of(date, 0);
    let product = if req.scope == Scope::Product {
        req.product
            .filter(|p| data.products.contains(p))
            .or_else(|| data.products.first().copied())
    } else {
        None
    };
    let all = rows(data, req.scope, product, date.year(), quarter.number);
    let shown: Vec<Row<'_>> = all
        .into_iter()
        .filter(|r| visible(r, req, product, data.disabled))
        .collect();
    let occ = occurrences(&shown, quarter.start, quarter.end);
    let preps = preparations(&shown, quarter.start, quarter.end);

    let mut marks: Vec<DayMarks> = Vec::new();
    let mut mark =
        |d: NaiveDate, event: bool, prep: bool| match marks.iter_mut().find(|m| m.date == d) {
            Some(m) => {
                m.event |= event;
                m.prep |= prep;
            }
            None => marks.push(DayMarks {
                date: d,
                event,
                prep,
                holiday: None,
            }),
        };
    for o in &occ {
        if o.status == CardStatus::Cancelled && o.row.template.is_none() {
            continue;
        }
        mark(o.date, true, false);
    }
    for (d, _) in &preps {
        mark(*d, false, true);
    }
    let mut day = quarter.start;
    while day <= quarter.end {
        if let Some(h) = holiday(day, data.geography) {
            match marks.iter_mut().find(|m| m.date == day) {
                Some(m) => m.holiday = Some(h.to_owned()),
                None => marks.push(DayMarks {
                    date: day,
                    event: false,
                    prep: false,
                    holiday: Some(h.to_owned()),
                }),
            }
        }
        day += Duration::days(1);
    }
    marks.sort_by_key(|m| m.date);

    let upcoming = occurrences(
        &shown,
        today - Duration::days(365),
        today + Duration::days(365),
    );
    let open =
        |o: &&Occurrence<'_, '_>| matches!(o.status, CardStatus::Planned | CardStatus::Working);
    let due = |o: &Occurrence<'_, '_>| {
        let e = o.row.event.expect("open occurrences are events");
        Due {
            date: o.date,
            event: e.id,
            title: e.title.clone(),
        }
    };
    let next = upcoming
        .iter()
        .filter(open)
        .find(|o| o.date >= today)
        .map(due);
    let overdue: Vec<Due> = upcoming
        .iter()
        .filter(open)
        .filter(|o| {
            o.date < today
                || (o.status != CardStatus::Working && o.preparation.is_some_and(|p| p < today))
        })
        .map(due)
        .collect();

    let card = |o: &Occurrence<'_, '_>| Card {
        date: Some(o.date),
        status: o.status,
        event: o
            .row
            .event
            .map(|e| event_card(e, o.date, o.preparation, data)),
        template: template_card(o.row, req, product, data),
    };
    let holiday_key = holiday(date, data.geography);
    let holiday_template = holiday_key.and_then(|h| {
        HOLIDAY_TEMPLATES
            .iter()
            .find(|(d, _)| *d == h)
            .map(|(_, t)| *t)
    });
    let on_day: Vec<Card> = occ
        .iter()
        .filter(|o| o.date == date)
        .map(|o| {
            let mut c = card(o);
            if let Some(t) = c.template.as_mut()
                && holiday_template == Some(t.name.as_str())
            {
                t.holiday = true;
            }
            c
        })
        .collect();
    let attached = on_day
        .iter()
        .any(|c| c.template.as_ref().is_some_and(|t| t.holiday));
    let (from, to) = period(req.range, date, &quarter);
    let in_period: Vec<&Occurrence<'_, '_>> = occ
        .iter()
        .filter(|o| o.date >= from && o.date <= to)
        .collect();
    let undated: Vec<Card> = shown
        .iter()
        .filter(|r| r.date.is_none())
        .map(|r| Card {
            date: None,
            status: if r.cancelled {
                CardStatus::Cancelled
            } else {
                CardStatus::Reference
            },
            event: None,
            template: template_card(r, req, product, data),
        })
        .collect();

    let tool = req
        .tool
        .filter(|t| !t.is_empty() && tool_known(t) && tool_visible(t, data.disabled));
    let used: BTreeSet<&str> = data.events.iter().map(|e| e.tool.as_str()).collect();
    let tool_options = TOOLS
        .into_iter()
        .filter(|t| tool_visible(t, data.disabled) && (used.contains(t) || tool == Some(*t)))
        .map(str::to_owned)
        .collect();
    let within = |d: NaiveDate| (1901..=2099).contains(&d.year()).then_some(d);
    View {
        today,
        date,
        quarter_back: within(quarter_of(date, -1).start),
        quarter_forward: within(quarter_of(date, 1).start),
        scope: req.scope,
        range: req.range,
        product,
        tool: tool.map(str::to_owned),
        marks,
        overdue_count: overdue.len(),
        overdue: overdue.into_iter().take(30).collect(),
        next,
        day_holiday: holiday_key.filter(|_| !attached).map(str::to_owned),
        day: on_day,
        day_preparations: preps
            .iter()
            .filter(|(d, _)| *d == date)
            .map(|(_, p)| p.clone())
            .collect(),
        period_from: from,
        period_to: to,
        period_count: in_period.len(),
        period: in_period
            .iter()
            .filter(|o| o.date != date)
            .map(|o| card(o))
            .collect(),
        undated,
        tool_options,
        form_tools: form_tools(data.disabled)
            .into_iter()
            .map(str::to_owned)
            .collect(),
        ai_limit: if to >= today {
            AiLimit::Tool
        } else {
            AiLimit::Period
        },
        quarter,
    }
}

/// docs «Gate 5 counts»: «Календарь: запланировано N, выполнено M.» over the forecast period — the occurrences of
/// the company's events (planned or in work / done) and the company plans saying «Использовать» for dated
/// occasions (planned).
pub fn forecast_counts(
    events: &[Event],
    plans: &[Plan],
    from: NaiveDate,
    to: NaiveDate,
) -> (usize, usize) {
    let (mut planned, mut done) = (0, 0);
    for e in events.iter().filter(|e| e.product_ids.is_empty()) {
        for d in e.days(from, to) {
            match e.status_on(d) {
                Status::Planned | Status::Working => planned += 1,
                Status::Done => done += 1,
                Status::Cancelled => {}
            }
        }
    }
    for p in plans
        .iter()
        .filter(|p| p.product_id.is_none() && p.decision == Some(Decision::Use))
    {
        if let Some(t) = template(&p.key) {
            planned += (from.year()..=to.year())
                .filter_map(|y| t.day_in(y))
                .filter(|d| *d >= from && *d <= to)
                .count();
        }
    }
    (planned, done)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        strict_date(s).unwrap()
    }

    fn event(title: &str, date: &str) -> Event {
        Event {
            id: Uuid::now_v7(),
            title: title.into(),
            date: d(date),
            preparation: None,
            kind: EventType::Internal,
            tool: String::new(),
            format: String::new(),
            details: String::new(),
            product_ids: Vec::new(),
            yearly: false,
            status: Status::Planned,
            completed_at: None,
            task_id: None,
            source: None,
            runs: Vec::new(),
            revision: "1".into(),
        }
    }

    fn data<'a>(
        today: &str,
        events: &'a [Event],
        plans: &'a [Plan],
        disabled: &'a BTreeSet<String>,
    ) -> Data<'a> {
        Data {
            today: d(today),
            products: &[],
            project_name: "test",
            geography: "",
            events,
            plans,
            disabled,
            tasks: &[],
        }
    }

    #[test]
    fn calendar_views_quarter_of_a_day() {
        let q = quarter_of(d("2026-12-06"), 0);
        assert_eq!((q.number, q.year), (4, 2026));
        assert_eq!((q.start, q.end), (d("2026-10-01"), d("2026-12-31")));
        assert_eq!(
            q.months,
            vec![d("2026-10-01"), d("2026-11-01"), d("2026-12-01")]
        );
        let next = quarter_of(d("2026-12-06"), 1);
        assert_eq!(
            (next.number, next.year, next.end),
            (1, 2027, d("2027-03-31"))
        );
        let prev = quarter_of(d("2026-01-15"), -1);
        assert_eq!(
            (prev.number, prev.year, prev.start),
            (4, 2025, d("2025-10-01"))
        );
        let disabled = BTreeSet::new();
        let req = ViewRequest {
            date: Some(d("2099-11-02")),
            ..Default::default()
        };
        let v = view(&data("2026-12-06", &[], &[], &disabled), &req);
        assert_eq!(
            (v.quarter_back, v.quarter_forward),
            (Some(d("2099-07-01")), None)
        );
    }

    #[test]
    fn calendar_views_period_is_capped_by_the_quarter() {
        let q = quarter_of(d("2026-12-06"), 0);
        assert_eq!(
            period(Range::Day, d("2026-12-06"), &q),
            (d("2026-12-06"), d("2026-12-06"))
        );
        assert_eq!(
            period(Range::Week, d("2026-12-06"), &q),
            (d("2026-12-06"), d("2026-12-12"))
        );
        assert_eq!(
            period(Range::Month, d("2026-12-06"), &q),
            (d("2026-12-06"), d("2026-12-31"))
        );
        assert_eq!(
            period(Range::Quarter, d("2026-12-06"), &q),
            (d("2026-10-01"), d("2026-12-31"))
        );
    }

    #[test]
    fn calendar_occasions_of_q4_as_live() {
        let disabled = BTreeSet::new();
        let v = view(
            &data("2026-12-06", &[], &[], &disabled),
            &ViewRequest::default(),
        );
        let dated: Vec<(NaiveDate, String)> = v
            .period
            .iter()
            .map(|c| (c.date.unwrap(), c.template.as_ref().unwrap().name.clone()))
            .collect();
        assert_eq!(
            dated,
            vec![
                (d("2026-11-04"), "unity_day".into()),
                (d("2026-12-12"), "constitution_day".into())
            ]
        );
        assert_eq!(v.period_count, 2);
        let undated: Vec<&str> = v
            .undated
            .iter()
            .map(|c| c.template.as_ref().unwrap().name.as_str())
            .collect();
        assert_eq!(
            undated,
            ["autumn_control", "black_friday", "new_year_preparation"]
        );
        assert!(v.day.is_empty());
        assert_eq!(v.overdue_count, 0);
        assert_eq!(v.ai_limit, AiLimit::Tool);
        let card = &v.period[1];
        assert_eq!(card.status, CardStatus::Reference);
        assert!(card.template.as_ref().unwrap().reference);
        assert_eq!(card.template.as_ref().unwrap().plans.len(), 1);
        assert!(!card.template.as_ref().unwrap().plans[0].stored);
        assert_eq!(v.marks.iter().filter(|m| m.event).count(), 2);
    }

    #[test]
    fn calendar_occasions_youth_day_and_moscow_are_undated() {
        let disabled = BTreeSet::new();
        let req = ViewRequest {
            date: Some(d("2027-04-01")),
            ..Default::default()
        };
        let v = view(&data("2026-12-06", &[], &[], &disabled), &req);
        let undated: Vec<&str> = v
            .undated
            .iter()
            .map(|c| c.template.as_ref().unwrap().name.as_str())
            .collect();
        assert_eq!(undated, ["easter_q2", "youth_day"]);
        assert_eq!(v.period_count, 6);
        let q3 = view(
            &data("2026-12-06", &[], &[], &disabled),
            &ViewRequest {
                date: Some(d("2027-07-01")),
                ..Default::default()
            },
        );
        assert_eq!(q3.undated.len(), 1);
        assert_eq!(q3.period_count, 3);
    }

    #[test]
    fn calendar_official_holidays_need_the_country() {
        assert!(russia("Россия"));
        assert!(russia("РФ, Москва"));
        assert!(russia("Russian Federation"));
        assert!(!russia("Москва"));
        assert!(!russia("Россиянин"));
        assert_eq!(holiday(d("2027-01-02"), "Россия"), Some("01-02"));
        assert_eq!(holiday(d("2028-01-02"), "Россия"), None);
        assert_eq!(holiday(d("2026-11-04"), "Москва"), None);
        let disabled = BTreeSet::new();
        let mut dt = data("2026-12-06", &[], &[], &disabled);
        dt.geography = "Россия";
        let v = view(
            &dt,
            &ViewRequest {
                date: Some(d("2026-11-04")),
                ..Default::default()
            },
        );
        assert!(v.day[0].template.as_ref().unwrap().holiday);
        assert_eq!(v.day_holiday, None);
        assert!(
            v.marks
                .iter()
                .any(|m| m.holiday.as_deref() == Some("11-04"))
        );
    }

    #[test]
    fn calendar_events_yearly_occurrences_and_runs() {
        let mut e = event("Годовщина", "2024-02-29");
        e.yearly = true;
        assert_eq!(
            e.days(d("2024-01-01"), d("2028-12-31")),
            vec![d("2024-02-29"), d("2028-02-29")]
        );
        let mut e = event("Отчёт", "2025-03-10");
        e.yearly = true;
        e.preparation = Some(d("2025-03-03"));
        e.runs.push(Run {
            date: d("2026-03-10"),
            status: Status::Done,
            completed_at: None,
            task_id: None,
        });
        assert_eq!(e.status_on(d("2026-03-10")), Status::Done);
        assert_eq!(e.status_on(d("2027-03-10")), Status::Planned);
        assert_eq!(e.preparation_on(d("2027-03-10")), Some(d("2027-03-03")));
        e.status = Status::Cancelled;
        assert_eq!(e.status_on(d("2027-03-10")), Status::Cancelled);
    }

    #[test]
    fn calendar_events_actions_follow_the_status() {
        let now = Utc::now();
        let e = event("Запуск", "2026-12-10");
        assert_eq!(
            actions(&e, d("2026-12-10"), false),
            vec![
                Action::Working,
                Action::Done,
                Action::Cancelled,
                Action::Task
            ]
        );
        assert!(matches!(
            action(&e, d("2026-12-10"), Action::Done, now),
            Ok(Change::Status {
                status: Status::Done,
                completed_at: Some(_)
            })
        ));
        assert_eq!(
            action(&e, d("2026-12-11"), Action::Done, now),
            Err(CalendarError::Action)
        );
        assert_eq!(
            action(&e, d("2026-12-10"), Action::Series, now),
            Err(CalendarError::Action)
        );
        let mut w = e.clone();
        w.status = Status::Working;
        assert_eq!(
            action(&w, d("2026-12-10"), Action::Working, now),
            Err(CalendarError::Action)
        );
        assert_eq!(actions(&w, d("2026-12-10"), false)[0], Action::Done);
        w.status = Status::Done;
        assert!(actions(&w, d("2026-12-10"), false).is_empty());
        let mut p = e.clone();
        p.preparation = Some(d("2026-12-03"));
        assert_eq!(
            action(&p, d("2026-12-10"), Action::Task, now),
            Ok(Change::Task {
                title: "Запуск".into(),
                due: d("2026-12-03")
            })
        );
        p.task_id = Some(Uuid::now_v7());
        assert_eq!(
            action(&p, d("2026-12-10"), Action::Task, now),
            Err(CalendarError::Action)
        );
        assert!(!actions(&p, d("2026-12-10"), true).contains(&Action::Task));
    }

    #[test]
    fn calendar_events_form_rules() {
        let today = d("2026-12-06");
        let product = Uuid::now_v7();
        let ok = RawInput {
            title: "  Вебинар ",
            date: "2026-12-20",
            preparation: "2026-12-10",
            kind: "content",
            tool: "vk_content",
            product_ids: &[product, product],
            ..Default::default()
        };
        let input = validate(&ok, &[product], "Россия", today).unwrap();
        assert_eq!(input.title, "Вебинар");
        assert_eq!(input.product_ids, vec![product]);
        for bad in [
            RawInput {
                title: " ",
                ..ok.clone()
            },
            RawInput {
                date: "2026-02-30",
                ..ok.clone()
            },
            RawInput {
                preparation: "2026-12-21",
                ..ok.clone()
            },
            RawInput {
                preparation: "завтра",
                ..ok.clone()
            },
            RawInput {
                tool: "myspace",
                ..ok.clone()
            },
            RawInput {
                kind: "party",
                ..ok.clone()
            },
        ] {
            assert_eq!(
                validate(&bad, &[product], "", today),
                Err(CalendarError::Invalid)
            );
        }
        assert_eq!(validate(&ok, &[], "", today), Err(CalendarError::Invalid));
        let external = RawInput {
            kind: "external",
            source: "javascript:alert(1)",
            checked: "2026-12-01",
            product_ids: &[],
            ..ok.clone()
        };
        assert_eq!(
            validate(&external, &[], "", today),
            Err(CalendarError::External)
        );
        let future = RawInput {
            source: "https://example.com/x",
            checked: "2026-12-07",
            ..external.clone()
        };
        assert_eq!(
            validate(&future, &[], "", today),
            Err(CalendarError::External)
        );
        let good = RawInput {
            checked: "2026-12-06",
            ..future
        };
        let s = validate(&good, &[], "Россия", today)
            .unwrap()
            .source
            .unwrap();
        assert_eq!(
            (s.href.as_str(), s.geography.as_str()),
            ("https://example.com/x", "Россия")
        );
    }

    #[test]
    fn calendar_events_edit_locks() {
        let mut e = event("Запуск", "2026-12-10");
        let raw = RawInput {
            title: "Запуск",
            date: "2026-12-11",
            kind: "internal",
            ..Default::default()
        };
        let moved = validate(&raw, &[], "", d("2026-12-06")).unwrap();
        assert_eq!(check_edit(&e, &moved), Ok(()));
        e.task_id = Some(Uuid::now_v7());
        assert_eq!(check_edit(&e, &moved), Err(CalendarError::DateLocked));
        let retool = validate(
            &RawInput {
                date: "2026-12-10",
                tool: "email",
                ..raw
            },
            &[],
            "",
            d("2026-12-06"),
        )
        .unwrap();
        assert_eq!(check_edit(&e, &retool), Err(CalendarError::OwnerLocked));
    }

    #[test]
    fn calendar_plans_status_and_deadline() {
        let today = d("2026-12-06");
        let plan = |decision, campaign: &str, prep: &str| Plan {
            key: "q4__unity_day".into(),
            product_id: None,
            decision,
            campaign: campaign.into(),
            preparation: prep.into(),
        };
        assert_eq!(
            plan_status(&plan(None, "", ""), today),
            PlanStatus::NotStarted
        );
        assert_eq!(
            plan_status(&plan(Some(Decision::NotUse), "x", "y"), today),
            PlanStatus::Excluded
        );
        assert_eq!(
            plan_status(&plan(Some(Decision::Use), "", "y"), today),
            PlanStatus::InProgress
        );
        assert_eq!(
            plan_status(&plan(Some(Decision::Use), "Акция", "к 2026-12-10"), today),
            PlanStatus::Problem
        );
        assert_eq!(
            plan_status(&plan(Some(Decision::Use), "Акция", "к 2027-01-10"), today),
            PlanStatus::ReadyPrepare
        );
        // Legacy's ASCII `\b` never sees a boundary around Cyrillic words.
        assert_eq!(
            plan_status(
                &plan(Some(Decision::Use), "Акция", "материалы готовы"),
                today
            ),
            PlanStatus::ReadyPrepare
        );
        assert_eq!(
            deadline_text("до 01.12.2026, потом"),
            Some("01.12.2026".into())
        );
        assert_eq!(deadline_day("01.12.2026"), Some(d("2026-12-01")));
        assert_eq!(deadline_text("до 5 декабря"), None);
        assert_eq!(deadline_text("v1.2"), None);
        assert_eq!(deadline_day("1.12"), None);
        assert_eq!(
            plan_preparation(&plan(Some(Decision::NotUse), "", "2026-11-01")),
            None
        );
        assert_eq!(
            plan_preparation(&plan(Some(Decision::Question), "", "2026-11-01")),
            Some(d("2026-11-01"))
        );
    }

    #[test]
    fn calendar_plans_owners_follow_the_scope() {
        let product = Uuid::now_v7();
        let plans = vec![
            Plan {
                key: "q4__black_friday".into(),
                product_id: Some(product),
                decision: Some(Decision::Use),
                campaign: "Скидки".into(),
                preparation: "2026-11-20".into(),
            },
            Plan {
                key: "q1__new_year".into(),
                product_id: None,
                decision: Some(Decision::NotUse),
                campaign: String::new(),
                preparation: String::new(),
            },
        ];
        let disabled = BTreeSet::new();
        let products = [product];
        let mut dt = data("2026-12-06", &[], &plans, &disabled);
        dt.products = &products;
        // All: the planned undated occasion comes first and keeps the product plan.
        let v = view(&dt, &ViewRequest::default());
        let first = v.undated[0].template.as_ref().unwrap();
        assert_eq!(first.name, "black_friday");
        assert_eq!(first.plans[0].owner, Some(product));
        assert!(first.plans[0].stored);
        assert!(v.marks.iter().any(|m| m.date == d("2026-11-20") && m.prep));
        // Company: the product plan is hidden, an empty company form instead.
        let c = view(
            &dt,
            &ViewRequest {
                scope: Scope::Company,
                ..Default::default()
            },
        );
        let bf = c
            .undated
            .iter()
            .find(|x| x.template.as_ref().unwrap().name == "black_friday")
            .unwrap();
        assert!(!bf.template.as_ref().unwrap().plans[0].stored);
        assert_eq!(bf.template.as_ref().unwrap().plans[0].owner, None);
        // A plan of a dated occasion carries no year and shows in Q1 of every year; «Не использовать» cancels it.
        let q1 = view(
            &dt,
            &ViewRequest {
                date: Some(d("2027-01-01")),
                ..Default::default()
            },
        );
        assert_eq!(q1.day[0].status, CardStatus::Cancelled);
        assert!(q1.day[0].template.as_ref().unwrap().plans[0].yearless);
        // A planned undated occasion also lists in another quarter.
        assert!(
            q1.undated
                .iter()
                .any(|x| x.template.as_ref().unwrap().name == "black_friday")
        );
    }

    #[test]
    fn calendar_views_due_and_scope() {
        let product = Uuid::now_v7();
        let mut late = event("Старт рекламы", "2026-12-01");
        late.tool = "vk_ads".into();
        let mut prep = event("Публикация", "2026-12-20");
        prep.preparation = Some(d("2026-12-01"));
        prep.product_ids = vec![product];
        let done = Event {
            status: Status::Done,
            ..event("Готово", "2026-11-10")
        };
        let events = [late, prep, done];
        let disabled = BTreeSet::new();
        let products = [product];
        let mut dt = data("2026-12-06", &events, &[], &disabled);
        dt.products = &products;
        let v = view(&dt, &ViewRequest::default());
        assert_eq!(v.overdue_count, 2);
        assert_eq!(v.next.as_ref().unwrap().title, "Публикация");
        assert_eq!(v.tool_options, vec!["vk_ads".to_string()]);
        assert_eq!(v.period_count, 5);
        let c = view(
            &dt,
            &ViewRequest {
                scope: Scope::Company,
                ..Default::default()
            },
        );
        assert_eq!(c.overdue_count, 1);
        let p = view(
            &dt,
            &ViewRequest {
                scope: Scope::Product,
                ..Default::default()
            },
        );
        assert_eq!(p.product, Some(product));
        assert_eq!(p.next.as_ref().unwrap().title, "Публикация");
        let t = view(
            &dt,
            &ViewRequest {
                tool: Some("vk_ads"),
                ..Default::default()
            },
        );
        assert_eq!(t.period_count, 1);
        assert!(t.undated.is_empty());
        // Gate 0 switched VK off: the event and its platform disappear.
        let off: BTreeSet<String> = [id_key("vk_ads")].into();
        let mut dt2 = dt.clone();
        dt2.disabled = &off;
        let o = view(&dt2, &ViewRequest::default());
        assert!(o.tool_options.is_empty());
        assert!(!o.form_tools.contains(&"vk_ads".to_string()));
        assert_eq!(o.overdue_count, 1);
    }

    #[test]
    fn calendar_gate5_counts() {
        let mut working = event("В работе", "2026-12-10");
        working.status = Status::Working;
        let done = Event {
            status: Status::Done,
            ..event("Сделано", "2026-12-11")
        };
        let product = Event {
            product_ids: vec![Uuid::now_v7()],
            ..event("Продукт", "2026-12-12")
        };
        let cancelled = Event {
            status: Status::Cancelled,
            ..event("Отменено", "2026-12-12")
        };
        let plans = [Plan {
            key: "q4__constitution_day".into(),
            product_id: None,
            decision: Some(Decision::Use),
            campaign: String::new(),
            preparation: String::new(),
        }];
        let counts = forecast_counts(
            &[working, done, product, cancelled],
            &plans,
            d("2026-12-07"),
            d("2026-12-13"),
        );
        assert_eq!(counts, (2, 1));
        assert_eq!(
            forecast_counts(&[], &plans, d("2026-12-13"), d("2026-12-20")),
            (0, 0)
        );
    }

    #[test]
    fn calendar_views_clock_in_the_project_zone() {
        let now = DateTime::parse_from_rfc3339("2026-12-06T12:38:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let c = clock(Some("Asia/Tbilisi"), now);
        assert_eq!(
            (c.zone.as_str(), c.time.as_str()),
            ("Asia/Tbilisi", "16:38")
        );
        assert_eq!(c.today, NaiveDate::from_ymd_opt(2026, 12, 6).unwrap());
        let late = DateTime::parse_from_rfc3339("2026-12-06T22:30:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let m = clock(Some("nowhere"), late);
        assert_eq!(
            (m.zone.as_str(), m.time.as_str()),
            ("Europe/Moscow", "01:30")
        );
        assert_eq!(m.today, NaiveDate::from_ymd_opt(2026, 12, 7).unwrap());
    }
}

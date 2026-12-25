//! Pure rules of the marketing calendar (React `marketing-calendar-format.ts`,
//! `marketing-calendar-query.ts` and `marketing-calendar-cards-model.ts`).

use chrono::{DateTime, Datelike, Months, Utc};
use guru_api_client::ApiError;
use guru_contracts::{
    CalendarCard, CalendarEventCard, CalendarEventInput, CalendarEventType, CalendarRange,
    CalendarScope, CalendarTemplateDate, NaiveDate, Uuid,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use super::plan_model::of_month;
use crate::queries::CalendarParams;

const MONTHS: [&str; 12] = [
    "январь",
    "февраль",
    "март",
    "апрель",
    "май",
    "июнь",
    "июль",
    "август",
    "сентябрь",
    "октябрь",
    "ноябрь",
    "декабрь",
];
const WEEKDAYS: [&str; 7] = [
    "понедельник",
    "вторник",
    "среда",
    "четверг",
    "пятница",
    "суббота",
    "воскресенье",
];

/// «октябрь»
pub fn month_name(date: NaiveDate) -> &'static str {
    MONTHS[date.month0() as usize]
}

/// «четверг, 1 октября 2026 г.»
pub fn long_day(date: NaiveDate) -> String {
    let weekday = WEEKDAYS[date.weekday().num_days_from_monday() as usize];
    let (day, month, year) = (date.day(), of_month(date), date.year());
    format!("{weekday}, {day} {month} {year} г.")
}

/// The days of a month laid out Monday first; `None` fills the days before the
/// 1st.
pub fn month_cells(first: NaiveDate) -> Vec<Option<NaiveDate>> {
    let blank = first.weekday().num_days_from_monday() as usize;
    let end = first.checked_add_months(Months::new(1));
    let days = first
        .iter_days()
        .take_while(|day| end.is_none_or(|end| *day < end));
    std::iter::repeat_n(None, blank)
        .chain(days.map(Some))
        .collect()
}

/// «4 ноября», «13–14 сентября», «октябрь»; `None` for a movable date.
pub fn template_date(date: &CalendarTemplateDate) -> Option<String> {
    let of = |month: u32, day: u32| NaiveDate::from_ymd_opt(2026, month, day);
    match *date {
        CalendarTemplateDate::Day { day, month } => {
            of(month, day).map(|date| format!("{day} {}", of_month(date)))
        }
        CalendarTemplateDate::Days { from, month, to } => {
            of(month, to).map(|date| format!("{from}–{to} {}", of_month(date)))
        }
        CalendarTemplateDate::Month { month } => {
            of(month, 1).map(|date| month_name(date).to_owned())
        }
        CalendarTemplateDate::Movable => None,
    }
}

/// «2026-12-06 16:38:00 UTC»
pub fn stamp(at: DateTime<Utc>) -> String {
    at.format("%Y-%m-%d %H:%M:%S UTC").to_string()
}

/// One card of a list: an event or an occasion on its day.
pub fn card_key(card: &CalendarCard) -> String {
    let id = match (&card.event, &card.template) {
        (Some(event), _) => event.id.to_string(),
        (None, Some(template)) => template.key.clone(),
        (None, None) => "undefined".to_owned(),
    };
    let date = card.date.map(|date| date.to_string()).unwrap_or_default();
    format!("{id}:{date}")
}

/// What the browser remembers of a project's calendar, as React writes it.
#[derive(Serialize)]
struct Stored<'a> {
    scope: CalendarScope,
    range: CalendarRange,
    #[serde(skip_serializing_if = "Option::is_none")]
    product: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date: Option<&'a str>,
}

pub fn view_key(project: Uuid) -> String {
    format!("guru-calendar-view:{project}")
}

pub fn write_view(view: &CalendarParams) -> String {
    let stored = Stored {
        scope: view.scope,
        range: view.range,
        product: view.product,
        tool: view.tool.as_deref(),
        date: view.date.as_deref(),
    };
    serde_json::to_string(&stored).unwrap_or_default()
}

pub fn read_view(raw: Option<&str>) -> CalendarParams {
    #[derive(Default, Deserialize)]
    #[serde(transparent)]
    struct Fields(serde_json::Map<String, Value>);
    impl Fields {
        fn get<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
            serde_json::from_value(self.0.get(name)?.clone()).ok()
        }
    }
    let fields: Fields = raw
        .and_then(|raw| serde_json::from_str(raw).ok())
        .unwrap_or_default();
    CalendarParams {
        scope: fields.get("scope").unwrap_or(CalendarScope::All),
        range: fields.get("range").unwrap_or(CalendarRange::Quarter),
        product: fields.get("product"),
        tool: fields.get("tool"),
        date: fields.get("date"),
    }
}

/// The key of the message for a refused change.
pub fn failure_key(error: &ApiError) -> &'static str {
    if error.status() == Some(409) {
        return "conflict";
    }
    let field = error
        .details()
        .and_then(|details| details.get("field")?.as_str());
    let known = ["event", "source", "date_locked", "owner_locked"];
    let field = known.into_iter().find(|known| Some(*known) == field);
    field.unwrap_or("unconfirmed")
}

/// An empty form for a day; without a product the event is the company's.
pub fn new_draft(
    date: NaiveDate,
    product: Option<Uuid>,
    kind: CalendarEventType,
) -> CalendarEventInput {
    CalendarEventInput {
        checked: String::new(),
        date: date.to_string(),
        details: String::new(),
        format: String::new(),
        geography: String::new(),
        preparation: String::new(),
        product_ids: product.into_iter().collect(),
        revision: None,
        source: String::new(),
        title: String::new(),
        tool: String::new(),
        r#type: kind.as_str().to_owned(),
        yearly: false,
    }
}

pub fn from_event(event: &CalendarEventCard) -> CalendarEventInput {
    let source = event.source.clone();
    let (source, checked, geography) = source
        .map(|source| (source.href, source.checked.to_string(), source.geography))
        .unwrap_or_default();
    let preparation = event.base_preparation.map(|date| date.to_string());
    CalendarEventInput {
        checked,
        date: event.base_date.to_string(),
        details: event.details.clone(),
        format: event.format.clone(),
        geography,
        preparation: preparation.unwrap_or_default(),
        product_ids: event.product_ids.clone(),
        revision: None,
        source,
        title: event.title.clone(),
        tool: event.tool.clone(),
        r#type: event.r#type.as_str().to_owned(),
        yearly: event.yearly,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    #[test]
    fn days_are_written_out() {
        assert_eq!(long_day(day("2026-10-01")), "четверг, 1 октября 2026 г.");
        assert_eq!(month_name(day("2026-10-01")), "октябрь");
        let at = "2026-12-06T16:38:00.123Z".parse().unwrap();
        assert_eq!(stamp(at), "2026-12-06 16:38:00 UTC");
    }

    #[test]
    fn a_month_starts_on_its_weekday() {
        let cells = month_cells(day("2026-10-01"));
        assert_eq!(cells.len(), 3 + 31);
        assert_eq!(cells[2], None);
        assert_eq!(cells[3], Some(day("2026-10-01")));
        assert_eq!(cells.last(), Some(&Some(day("2026-10-31"))));
        assert_eq!(month_cells(day("2027-02-01")).len(), 28);
    }

    #[test]
    fn occasions_without_a_day_have_a_label() {
        let label = |date| template_date(&date).unwrap_or_default();
        let (month, from, to) = (9, 13, 14);
        assert_eq!(
            label(CalendarTemplateDate::Days { from, month, to }),
            "13–14 сентября"
        );
        let date = CalendarTemplateDate::Day { day: 4, month: 11 };
        assert_eq!(label(date), "4 ноября");
        assert_eq!(label(CalendarTemplateDate::Month { month: 10 }), "октябрь");
        assert_eq!(template_date(&CalendarTemplateDate::Movable), None);
    }

    #[test]
    fn the_view_is_remembered_as_in_react() {
        let first = read_view(None);
        assert_eq!(write_view(&first), r#"{"scope":"all","range":"quarter"}"#);
        assert_eq!(read_view(Some("{broken")), first);
        let raw = r#"{"scope":"tool","range":"day","tool":"vk_ads","date":"2026-12-06"}"#;
        assert_eq!(write_view(&read_view(Some(raw))), raw);
        let partial = read_view(Some(r#"{"range":"week","scope":7}"#));
        assert_eq!(write_view(&partial), r#"{"scope":"all","range":"week"}"#);
    }
}

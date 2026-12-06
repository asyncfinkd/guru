//! The project task journal «Все задачи проекта» of the Reports gate (docs/domain/03-calendar-reports-tools.md
//! «Task journal»): four sections, task statuses, the daily recurring tasks, manual order, «N задач · готово X%»,
//! the sidebar units and the CSV export.
//!
//! Every operation works on the whole list of a project's tasks (a journal is small) and is pure: the caller
//! passes «today» (the control day, `passport_metrics::control_day`), «now» and new ids.

use chrono::{DateTime, Duration as Days, NaiveDate, NaiveTime, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::gate0::BlockStatus;
use crate::passport_metrics::date;
use crate::sidebar::{Owner, Unit};

/// The four sections, in the order the page shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = JournalSection)]
pub enum Section {
    /// «Новые»
    New,
    /// «Регулярные задачи»
    Regular,
    /// «В работе»
    Work,
    /// «Готово»
    Done,
}

impl Section {
    pub const ALL: [Section; 4] = [Section::New, Section::Regular, Section::Work, Section::Done];

    pub fn key(self) -> &'static str {
        match self {
            Section::New => "new",
            Section::Regular => "regular",
            Section::Work => "work",
            Section::Done => "done",
        }
    }

    pub fn parse(s: &str) -> Option<Section> {
        Section::ALL.into_iter().find(|x| x.key() == s)
    }

    fn rank(self) -> usize {
        self as usize
    }
}

/// A task status. A recurring task is always `Regular`; the others follow their section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = JournalStatus)]
pub enum Status {
    NotStarted,
    Regular,
    InProgress,
    Ready,
}

impl Status {
    pub fn key(self) -> &'static str {
        match self {
            Status::NotStarted => "not_started",
            Status::Regular => "regular",
            Status::InProgress => "in_progress",
            Status::Ready => "ready",
        }
    }

    pub fn parse(s: &str) -> Option<Status> {
        [
            Status::NotStarted,
            Status::Regular,
            Status::InProgress,
            Status::Ready,
        ]
        .into_iter()
        .find(|x| x.key() == s)
    }

    /// The export label (legacy `GATE7_STATUSES`).
    pub fn label(self) -> &'static str {
        match self {
            Status::NotStarted => "Новая",
            Status::Regular => "Регулярная",
            Status::InProgress => "В работе",
            Status::Ready => "Готово",
        }
    }

    /// The section a one-off task with this status lives in.
    fn section(self) -> Section {
        match self {
            Status::Ready => Section::Done,
            Status::InProgress => Section::Work,
            Status::Regular => Section::Regular,
            Status::NotStarted => Section::New,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: Uuid,
    pub section: Section,
    pub status: Status,
    /// «Название».
    pub task: String,
    /// «Срок»: `YYYY-MM-DD` or empty.
    pub date: String,
    /// «Результат»: what was done and what came of it.
    pub result: String,
    /// Manual order within the section (drag handle).
    pub order: i32,
    /// A daily recurring task (lives in «Регулярные задачи»).
    pub recurring: bool,
    /// A «Готово» record written by completing a recurring task: the task it came from…
    pub template_id: Option<Uuid>,
    /// …and the day it was done for.
    pub recurring_date: String,
    /// A recurring task: the last day it was completed for.
    pub last_completed: String,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum JournalError {
    #[error("task not found")]
    NotFound,
    #[error("only «Новые» and «Регулярные задачи» take new tasks")]
    Section,
    #[error("expected YYYY-MM-DD")]
    Date,
    #[error("a task moves only within its section")]
    OtherSection,
}

fn day(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

/// A new task at the top of «Новые» (`New`, due today, «Не начато») or of «Регулярные задачи» (`Regular`, a daily
/// task first due today). «+ Добавить задачу» adds an empty one; «+ Новая задача» one with the typed title.
pub fn add(
    tasks: &mut Vec<Task>,
    section: Section,
    id: Uuid,
    title: &str,
    today: NaiveDate,
    now: DateTime<Utc>,
) -> Result<(), JournalError> {
    let (status, recurring) = match section {
        Section::New => (Status::NotStarted, false),
        Section::Regular => (Status::Regular, true),
        _ => return Err(JournalError::Section),
    };
    for t in tasks.iter_mut().filter(|t| t.section == section) {
        t.order += 1;
    }
    tasks.insert(
        0,
        Task {
            id,
            section,
            status,
            task: title.to_owned(),
            date: day(today),
            result: String::new(),
            order: 0,
            recurring,
            template_id: None,
            recurring_date: String::new(),
            last_completed: String::new(),
            completed_at: None,
            created_at: now,
        },
    );
    Ok(())
}

/// The editable text fields of a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = JournalField)]
pub enum Field {
    Task,
    Date,
    Result,
}

pub fn edit(tasks: &mut [Task], id: Uuid, field: Field, value: &str) -> Result<(), JournalError> {
    if field == Field::Date && !value.is_empty() && date(value).is_none() {
        return Err(JournalError::Date);
    }
    let t = find(tasks, id)?;
    match field {
        Field::Task => t.task = value.to_owned(),
        Field::Date => t.date = value.to_owned(),
        Field::Result => t.result = value.to_owned(),
    }
    Ok(())
}

fn find(tasks: &mut [Task], id: Uuid) -> Result<&mut Task, JournalError> {
    tasks
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or(JournalError::NotFound)
}

/// The rows a section shows, in its order (03 «Task journal · Order»):
/// - «Регулярные задачи» show a recurring task only on or after its date;
/// - «Новые», «Регулярные задачи»: manual order, then creation time;
/// - «В работе»: dated tasks first by date, then manual order;
/// - «Готово»: newest completion first (no completion time → the due date at noon, then creation time).
pub fn visible(tasks: &[Task], section: Section, today: NaiveDate) -> Vec<&Task> {
    let today = day(today);
    let mut rows: Vec<&Task> = tasks
        .iter()
        .filter(|t| t.section == section)
        .filter(|t| section != Section::Regular || t.date.is_empty() || t.date <= today)
        .collect();
    let manual = |a: &&Task, b: &&Task| a.order.cmp(&b.order).then(a.created_at.cmp(&b.created_at));
    match section {
        Section::Done => {
            let when = |t: &Task| {
                t.completed_at
                    .or_else(|| {
                        date(&t.date).map(|d| {
                            Utc.from_utc_datetime(&d.and_time(NaiveTime::MIN + Days::hours(12)))
                        })
                    })
                    .unwrap_or(t.created_at)
            };
            rows.sort_by(|a, b| {
                when(b)
                    .cmp(&when(a))
                    .then(b.created_at.cmp(&a.created_at))
                    .then(manual(a, b))
            });
        }
        Section::Work => rows.sort_by(|a, b| {
            match (date(&a.date), date(&b.date)) {
                (Some(x), Some(y)) if x != y => x.cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                _ => std::cmp::Ordering::Equal,
            }
            .then(manual(a, b))
        }),
        _ => rows.sort_by(manual),
    }
    rows
}

/// Renumber the shown rows of a section 0, 1, 2, … in their shown order.
fn normalize(tasks: &mut [Task], section: Section, today: NaiveDate) {
    let ids: Vec<Uuid> = visible(tasks, section, today)
        .iter()
        .map(|t| t.id)
        .collect();
    for (i, id) in ids.into_iter().enumerate() {
        if let Some(t) = tasks.iter_mut().find(|t| t.id == id) {
            t.order = i as i32;
        }
    }
}

fn next_order(tasks: &[Task], section: Section, except: Uuid) -> i32 {
    tasks
        .iter()
        .filter(|t| t.section == section && t.id != except)
        .map(|t| t.order + 1)
        .max()
        .unwrap_or(0)
}

/// The status select of a row (03 «Task journal · Statuses»).
///
/// A one-off task takes «Новые» / «В работе» / «Готово» and moves to that section (to its end); «Готово» stamps the
/// completion time once. A recurring task takes only «Готово»: it writes a «Готово» record for its current date
/// (once per date), clears its result and is due again tomorrow. Anything else is ignored (`Ok(false)`).
pub fn set_status(
    tasks: &mut Vec<Task>,
    id: Uuid,
    status: Status,
    record_id: Uuid,
    today: NaiveDate,
    now: DateTime<Utc>,
) -> Result<bool, JournalError> {
    let t = find(tasks, id)?.clone();
    if t.recurring && t.section == Section::Regular {
        if status != Status::Ready {
            return Ok(false);
        }
        complete_recurring(tasks, &t, record_id, today, now);
        return Ok(true);
    }
    if status == Status::Regular {
        return Ok(false);
    }
    let section = status.section();
    let order = next_order(tasks, section, id);
    let task = find(tasks, id)?;
    task.status = status;
    task.section = section;
    if status == Status::Ready && task.completed_at.is_none() {
        task.completed_at = Some(now);
    }
    task.order = order;
    normalize(tasks, t.section, today);
    normalize(tasks, section, today);
    Ok(true)
}

fn complete_recurring(
    tasks: &mut Vec<Task>,
    template: &Task,
    record_id: Uuid,
    today: NaiveDate,
    now: DateTime<Utc>,
) {
    let occurrence = if template.date.is_empty() {
        day(today)
    } else {
        template.date.clone()
    };
    let done = tasks.iter().any(|t| {
        t.id != template.id && t.template_id == Some(template.id) && t.recurring_date == occurrence
    });
    if !done {
        let order = next_order(tasks, Section::Done, record_id);
        tasks.push(Task {
            id: record_id,
            section: Section::Done,
            status: Status::Ready,
            task: template.task.clone(),
            date: occurrence.clone(),
            result: template.result.clone(),
            order,
            recurring: false,
            template_id: Some(template.id),
            recurring_date: occurrence.clone(),
            last_completed: String::new(),
            completed_at: Some(now),
            created_at: now,
        });
    }
    if let Some(t) = tasks.iter_mut().find(|t| t.id == template.id) {
        t.section = Section::Regular;
        t.status = Status::Regular;
        t.date = day(today + Days::days(1));
        t.result.clear();
        t.last_completed = occurrence;
    }
    normalize(tasks, Section::Regular, today);
    normalize(tasks, Section::Done, today);
}

/// Drag a row before or after another row of the same section; the shown rows are renumbered.
pub fn reorder(
    tasks: &mut [Task],
    dragged: Uuid,
    target: Uuid,
    after: bool,
    today: NaiveDate,
) -> Result<(), JournalError> {
    let d = find(tasks, dragged)?.section;
    let t = find(tasks, target)?.section;
    if d != t {
        return Err(JournalError::OtherSection);
    }
    if dragged == target {
        return Ok(());
    }
    let mut ids: Vec<Uuid> = visible(tasks, d, today)
        .iter()
        .map(|t| t.id)
        .filter(|id| *id != dragged)
        .collect();
    let at = ids.iter().position(|id| *id == target).unwrap_or(ids.len());
    ids.insert((at + usize::from(after)).min(ids.len()), dragged);
    for (i, id) in ids.into_iter().enumerate() {
        if let Some(t) = tasks.iter_mut().find(|t| t.id == id) {
            t.order = i as i32;
        }
    }
    Ok(())
}

/// «×»: a task goes for good; the «Готово» records of a recurring task stay.
pub fn delete(tasks: &mut Vec<Task>, id: Uuid) -> Result<(), JournalError> {
    let before = tasks.len();
    tasks.retain(|t| t.id != id);
    if tasks.len() == before {
        return Err(JournalError::NotFound);
    }
    Ok(())
}

/// «N задач · готово X%» (03 «Task journal · Progress»): recurring tasks are not counted; X = round(100 · ready / N).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = JournalStats)]
pub struct Stats {
    pub total: u32,
    pub ready: u32,
    pub percent: u8,
}

pub fn stats(tasks: &[Task]) -> Stats {
    let counted: Vec<&Task> = tasks
        .iter()
        .filter(|t| t.section != Section::Regular)
        .collect();
    let total = counted.len() as u32;
    let ready = counted.iter().filter(|t| t.status == Status::Ready).count() as u32;
    let percent = if total == 0 {
        0
    } else {
        ((200 * ready + total) / (2 * total)) as u8
    };
    Stats {
        total,
        ready,
        percent,
    }
}

/// The sidebar units (00 «Gate progress in the sidebar»): every task, recurring ones included, by section and
/// manual order; key `<section>:<id>`; «Готово» → ready, otherwise the status (`regular` → not started).
pub fn sidebar_units(tasks: &[Task]) -> Vec<Unit> {
    let mut rows: Vec<&Task> = tasks.iter().collect();
    rows.sort_by(|a, b| {
        a.section
            .rank()
            .cmp(&b.section.rank())
            .then(a.order.cmp(&b.order))
    });
    rows.into_iter()
        .map(|t| {
            let status = if t.section == Section::Done {
                BlockStatus::Ready
            } else {
                match t.status {
                    Status::Ready => BlockStatus::Ready,
                    Status::InProgress => BlockStatus::InProgress,
                    Status::NotStarted | Status::Regular => BlockStatus::NotStarted,
                }
            };
            Unit::new(
                format!("{}:{}", t.section.key(), t.id),
                Owner::Company,
                status,
            )
        })
        .collect()
}

/// The exported tasks (PDF and CSV): every task, recurring ones included, oldest first (03 «Task journal · Export»).
pub fn export_order(tasks: &[Task]) -> Vec<&Task> {
    let mut rows: Vec<&Task> = tasks.iter().collect();
    rows.sort_by_key(|t| t.created_at);
    rows
}

/// The export rows «Название, Срок, Статус, Результат».
pub fn export_rows(tasks: &[Task]) -> Vec<[String; 4]> {
    export_order(tasks)
        .into_iter()
        .map(|t| {
            [
                t.task.clone(),
                t.date.clone(),
                t.status.label().to_owned(),
                t.result.clone(),
            ]
        })
        .collect()
}

pub const CSV_HEADER: [&str; 4] = ["Название", "Срок", "Статус", "Результат"];

/// The CSV file: a BOM, comma-separated, a cell with `"` `,` `;` or a line break quoted; a cell starting with
/// `= + - @` gets a leading `'` (formula-injection guard).
pub fn csv(tasks: &[Task]) -> String {
    let cell = |v: &str| {
        let v = if v.starts_with(['=', '+', '-', '@']) {
            format!("'{v}")
        } else {
            v.to_owned()
        };
        if v.contains(['"', ',', '\n', ';']) {
            format!("\"{}\"", v.replace('"', "\"\""))
        } else {
            v
        }
    };
    let mut lines = vec![CSV_HEADER.map(cell).join(",")];
    lines.extend(
        export_rows(tasks)
            .iter()
            .map(|r| r.iter().map(|c| cell(c)).collect::<Vec<_>>().join(",")),
    );
    format!("\u{feff}{}", lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        date(s).unwrap()
    }

    fn at(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    const NOW: &str = "2026-12-06T10:00:00Z";

    fn journal() -> Vec<Task> {
        let mut tasks = Vec::new();
        add(
            &mut tasks,
            Section::New,
            id(1),
            "Первая",
            d("2026-12-06"),
            at("2026-12-06T09:00:00Z"),
        )
        .unwrap();
        add(
            &mut tasks,
            Section::New,
            id(2),
            "Вторая",
            d("2026-12-06"),
            at("2026-12-06T09:01:00Z"),
        )
        .unwrap();
        tasks
    }

    fn order(tasks: &[Task], section: Section, today: &str) -> Vec<u128> {
        visible(tasks, section, d(today))
            .iter()
            .map(|t| t.id.as_u128())
            .collect()
    }

    /// 03 «Task journal · Adding»: a new task goes to the top of «Новые», due today.
    #[test]
    fn task_journal_adding() {
        let tasks = journal();
        assert_eq!(order(&tasks, Section::New, "2026-12-06"), [2, 1]);
        assert_eq!(tasks[0].date, "2026-12-06");
        assert_eq!(tasks[0].status, Status::NotStarted);
        let mut tasks = tasks;
        assert_eq!(
            add(
                &mut tasks,
                Section::Done,
                id(3),
                "",
                d("2026-12-06"),
                at(NOW)
            ),
            Err(JournalError::Section)
        );
        add(
            &mut tasks,
            Section::Regular,
            id(3),
            "",
            d("2026-12-06"),
            at(NOW),
        )
        .unwrap();
        let r = tasks.iter().find(|t| t.id == id(3)).unwrap();
        assert!(r.recurring);
        assert_eq!(r.status, Status::Regular);
    }

    /// 03 «Task journal · Statuses»: a status moves the task to its section, «Готово» stamps the completion once.
    #[test]
    fn task_journal_statuses() {
        let mut tasks = journal();
        let today = d("2026-12-06");
        assert!(set_status(&mut tasks, id(1), Status::InProgress, id(9), today, at(NOW)).unwrap());
        assert_eq!(order(&tasks, Section::Work, "2026-12-06"), [1]);
        assert_eq!(order(&tasks, Section::New, "2026-12-06"), [2]);
        assert_eq!(tasks.iter().find(|t| t.id == id(2)).unwrap().order, 0);
        set_status(&mut tasks, id(1), Status::Ready, id(9), today, at(NOW)).unwrap();
        let t = tasks.iter().find(|t| t.id == id(1)).unwrap();
        assert_eq!((t.section, t.completed_at), (Section::Done, Some(at(NOW))));
        set_status(&mut tasks, id(1), Status::NotStarted, id(9), today, at(NOW)).unwrap();
        set_status(
            &mut tasks,
            id(1),
            Status::Ready,
            id(9),
            today,
            at("2026-12-07T10:00:00Z"),
        )
        .unwrap();
        assert_eq!(
            tasks.iter().find(|t| t.id == id(1)).unwrap().completed_at,
            Some(at(NOW))
        );
        // A one-off task cannot become recurring.
        assert!(!set_status(&mut tasks, id(2), Status::Regular, id(9), today, at(NOW)).unwrap());
        assert_eq!(
            set_status(&mut tasks, id(7), Status::Ready, id(9), today, at(NOW)),
            Err(JournalError::NotFound)
        );
    }

    /// 03 «Task journal · Recurring tasks»: completing writes one «Готово» record per date and moves the task to
    /// tomorrow; it is hidden until then.
    #[test]
    fn task_journal_recurring_tasks() {
        let mut tasks = Vec::new();
        let today = d("2026-12-06");
        add(
            &mut tasks,
            Section::Regular,
            id(1),
            "Ответить на отзывы",
            today,
            at(NOW),
        )
        .unwrap();
        edit(&mut tasks, id(1), Field::Result, "Ответил на 3").unwrap();
        assert!(!set_status(&mut tasks, id(1), Status::InProgress, id(5), today, at(NOW)).unwrap());
        assert!(set_status(&mut tasks, id(1), Status::Ready, id(5), today, at(NOW)).unwrap());
        let record = tasks.iter().find(|t| t.id == id(5)).unwrap();
        assert_eq!(
            (
                record.section,
                record.status,
                record.date.as_str(),
                record.result.as_str()
            ),
            (Section::Done, Status::Ready, "2026-12-06", "Ответил на 3")
        );
        assert_eq!(record.template_id, Some(id(1)));
        let t = tasks.iter().find(|t| t.id == id(1)).unwrap();
        assert_eq!((t.date.as_str(), t.result.as_str()), ("2026-12-07", ""));
        assert_eq!(t.last_completed, "2026-12-06");
        assert!(order(&tasks, Section::Regular, "2026-12-06").is_empty());
        assert_eq!(order(&tasks, Section::Regular, "2026-12-07"), [1]);
        // Recurring tasks are not counted in «N задач»; the record is.
        assert_eq!(
            stats(&tasks),
            Stats {
                total: 1,
                ready: 1,
                percent: 100
            }
        );
        // Completing the same date twice writes no second record.
        edit(&mut tasks, id(1), Field::Date, "2026-12-06").unwrap();
        set_status(&mut tasks, id(1), Status::Ready, id(6), today, at(NOW)).unwrap();
        assert_eq!(tasks.len(), 2);
        // Deleting the recurring task keeps its records.
        delete(&mut tasks, id(1)).unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(delete(&mut tasks, id(1)), Err(JournalError::NotFound));
    }

    /// 03 «Task journal · Order»: «В работе» by date first, «Готово» newest completion first, manual drag.
    #[test]
    fn task_journal_order() {
        let mut tasks = journal();
        let today = d("2026-12-06");
        add(&mut tasks, Section::New, id(3), "Третья", today, at(NOW)).unwrap();
        assert_eq!(order(&tasks, Section::New, "2026-12-06"), [3, 2, 1]);
        reorder(&mut tasks, id(3), id(1), true, today).unwrap();
        assert_eq!(order(&tasks, Section::New, "2026-12-06"), [2, 1, 3]);
        reorder(&mut tasks, id(1), id(2), false, today).unwrap();
        assert_eq!(order(&tasks, Section::New, "2026-12-06"), [1, 2, 3]);
        edit(&mut tasks, id(1), Field::Date, "").unwrap();
        edit(&mut tasks, id(2), Field::Date, "2026-12-09").unwrap();
        edit(&mut tasks, id(3), Field::Date, "2026-12-08").unwrap();
        for n in [1, 2, 3] {
            set_status(&mut tasks, id(n), Status::InProgress, id(9), today, at(NOW)).unwrap();
        }
        assert_eq!(order(&tasks, Section::Work, "2026-12-06"), [3, 2, 1]);
        set_status(
            &mut tasks,
            id(2),
            Status::Ready,
            id(9),
            today,
            at("2026-12-06T11:00:00Z"),
        )
        .unwrap();
        set_status(
            &mut tasks,
            id(3),
            Status::Ready,
            id(9),
            today,
            at("2026-12-06T12:00:00Z"),
        )
        .unwrap();
        assert_eq!(order(&tasks, Section::Done, "2026-12-06"), [3, 2]);
        assert_eq!(
            reorder(&mut tasks, id(1), id(3), false, today),
            Err(JournalError::OtherSection)
        );
        assert_eq!(
            edit(&mut tasks, id(1), Field::Date, "2026-02-30"),
            Err(JournalError::Date)
        );
    }

    /// 03 «Task journal · Progress»: «N задач · готово X%», half up.
    #[test]
    fn task_journal_progress() {
        assert_eq!(
            stats(&[]),
            Stats {
                total: 0,
                ready: 0,
                percent: 0
            }
        );
        let mut tasks = journal();
        add(
            &mut tasks,
            Section::New,
            id(3),
            "",
            d("2026-12-06"),
            at(NOW),
        )
        .unwrap();
        add(
            &mut tasks,
            Section::New,
            id(4),
            "",
            d("2026-12-06"),
            at(NOW),
        )
        .unwrap();
        add(
            &mut tasks,
            Section::New,
            id(5),
            "",
            d("2026-12-06"),
            at(NOW),
        )
        .unwrap();
        add(
            &mut tasks,
            Section::New,
            id(6),
            "",
            d("2026-12-06"),
            at(NOW),
        )
        .unwrap();
        add(
            &mut tasks,
            Section::New,
            id(7),
            "",
            d("2026-12-06"),
            at(NOW),
        )
        .unwrap();
        add(
            &mut tasks,
            Section::New,
            id(8),
            "",
            d("2026-12-06"),
            at(NOW),
        )
        .unwrap();
        // 1 of 8 ready → 12.5 → 13.
        set_status(
            &mut tasks,
            id(1),
            Status::Ready,
            id(9),
            d("2026-12-06"),
            at(NOW),
        )
        .unwrap();
        assert_eq!(
            stats(&tasks),
            Stats {
                total: 8,
                ready: 1,
                percent: 13
            }
        );
    }

    /// 00 «Gate progress in the sidebar»: one unit per task, by section then manual order.
    #[test]
    fn gate_progress_in_the_sidebar_reports() {
        let mut tasks = journal();
        let today = d("2026-12-06");
        add(&mut tasks, Section::Regular, id(3), "", today, at(NOW)).unwrap();
        set_status(&mut tasks, id(1), Status::Ready, id(9), today, at(NOW)).unwrap();
        let units = sidebar_units(&tasks);
        let keys: Vec<&str> = units.iter().map(|u| u.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                format!("new:{}", id(2)),
                format!("regular:{}", id(3)),
                format!("done:{}", id(1))
            ]
        );
        let statuses: Vec<BlockStatus> = units.iter().map(|u| u.status).collect();
        assert_eq!(
            statuses,
            [
                BlockStatus::NotStarted,
                BlockStatus::NotStarted,
                BlockStatus::Ready
            ]
        );
    }

    /// 03 «Task journal · Export»: the CSV columns, labels, quoting and the formula guard.
    #[test]
    fn task_journal_export() {
        let mut tasks = journal();
        edit(&mut tasks, id(1), Field::Task, "=SUM(A1)").unwrap();
        edit(&mut tasks, id(2), Field::Result, "Сделано, \"всё\"").unwrap();
        set_status(
            &mut tasks,
            id(2),
            Status::InProgress,
            id(9),
            d("2026-12-06"),
            at(NOW),
        )
        .unwrap();
        assert_eq!(
            csv(&tasks),
            "\u{feff}Название,Срок,Статус,Результат\n'=SUM(A1),2026-12-06,Новая,\nВторая,2026-12-06,В работе,\"Сделано, \"\"всё\"\"\""
        );
    }
}

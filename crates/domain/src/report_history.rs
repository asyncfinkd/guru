//! Reports gate: the report sections after «Точка отсчёта» for the company and for one product
//! (docs/domain/03-calendar-reports-tools.md «Report sections (live 2.3.526)»): «История развития» (a dated event
//! log plus events read from the journal, the checkpoints and the project), «Журнал и выводы» (the counts and
//! «Действия календаря»), and the report export («Отчёт PDF» / «Отчёт CSV»).
//!
//! «Динамика результатов» reads confirmed page-level Evaluation facts. The
//! export uses those same facts for every reported period.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use chrono::{DateTime, Duration, NaiveDate, SecondsFormat, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::evaluation_tools::Tool;
use crate::goal::{GoalFields, Metric};
use crate::journal::{Section, Status, Task};
use crate::marketing_calendar::{self as calendar, Event as CalendarEvent};
use crate::report_page_facts::ReportPageFact;

// ---------- The event log ----------

/// What an entry of «История развития» records (legacy `g7ReportEvents` labels).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ReportEventKind)]
pub enum EventKind {
    /// «Создание проекта» (company only; read from the project).
    ProjectCreated,
    /// «Зафиксирована точка отсчёта» (read from the checkpoints of the scope).
    Checkpoint,
    /// A Gate 0 goal field changed: the label is the field's («Какой результат нужно получить», …).
    GoalField,
    /// «Изменена основная цель».
    GoalPrimary,
    /// «Создана задача».
    TaskCreated,
    /// «Создана регулярная задача».
    RegularTaskCreated,
    /// «Статус задачи · <название | Без названия>».
    TaskStatus,
    /// «Завершена задача».
    TaskCompleted,
    /// «Выполнена регулярная задача».
    RegularTaskCompleted,
}

impl EventKind {
    /// The kinds kept in the event log (the others are read from their records).
    pub const LOGGED: [EventKind; 7] = [
        EventKind::GoalField,
        EventKind::GoalPrimary,
        EventKind::TaskCreated,
        EventKind::RegularTaskCreated,
        EventKind::TaskStatus,
        EventKind::TaskCompleted,
        EventKind::RegularTaskCompleted,
    ];

    pub fn key(self) -> &'static str {
        match self {
            EventKind::ProjectCreated => "project_created",
            EventKind::Checkpoint => "checkpoint",
            EventKind::GoalField => "goal_field",
            EventKind::GoalPrimary => "goal_primary",
            EventKind::TaskCreated => "task_created",
            EventKind::RegularTaskCreated => "regular_task_created",
            EventKind::TaskStatus => "task_status",
            EventKind::TaskCompleted => "task_completed",
            EventKind::RegularTaskCompleted => "regular_task_completed",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [EventKind::ProjectCreated, EventKind::Checkpoint]
            .into_iter()
            .chain(EventKind::LOGGED)
            .find(|k| k.key() == s)
    }

    /// The legacy event type that stops the journal fallback from adding the same fact again.
    fn typed(self) -> Option<Typed> {
        match self {
            EventKind::TaskCreated | EventKind::RegularTaskCreated => Some(Typed::Created),
            EventKind::TaskCompleted | EventKind::RegularTaskCompleted => Some(Typed::Completed),
            _ => None,
        }
    }

    /// The gate of the source, as the export column «Источник» names it.
    fn gate(self) -> &'static str {
        match self {
            EventKind::ProjectCreated => "Паспорт",
            EventKind::GoalField | EventKind::GoalPrimary => "Gate 0",
            _ => "Gate 6",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Typed {
    Created,
    Completed,
}

/// A Gate 0 goal field whose edits are logged (legacy `G8_PROJECT_GOAL_FIELDS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalField {
    Description,
    Metric,
    TargetValue,
    Deadline,
    Budget,
    AllowedCost,
}

impl GoalField {
    pub const ALL: [GoalField; 6] = [
        GoalField::Description,
        GoalField::Metric,
        GoalField::TargetValue,
        GoalField::Deadline,
        GoalField::Budget,
        GoalField::AllowedCost,
    ];

    /// Also the i18n key `startingPoint.goal.fields.<key>`.
    pub fn key(self) -> &'static str {
        match self {
            GoalField::Description => "description",
            GoalField::Metric => "metric",
            GoalField::TargetValue => "target_value",
            GoalField::Deadline => "deadline",
            GoalField::Budget => "budget",
            GoalField::AllowedCost => "allowed_cost",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        GoalField::ALL.into_iter().find(|f| f.key() == s)
    }

    fn label(self) -> &'static str {
        match self {
            GoalField::Description => "Какой результат нужно получить",
            GoalField::Metric => "Основной показатель",
            GoalField::TargetValue => "Целевое значение",
            GoalField::Deadline => "Срок",
            GoalField::Budget => "Допустимый бюджет, ₽",
            GoalField::AllowedCost => "Допустимая стоимость результата, ₽",
        }
    }
}

/// A fixed text of the log (legacy writes them as the event's «after» value).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ReportEventNote)]
pub enum Note {
    /// «Новая задача».
    NewTask,
    /// «Регулярная задача».
    RegularTask,
    /// «Запись существующего журнала»: a journal fact with no logged event.
    JournalRecord,
}

impl Note {
    pub fn key(self) -> &'static str {
        match self {
            Note::NewTask => "new_task",
            Note::RegularTask => "regular_task",
            Note::JournalRecord => "journal_record",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Note::NewTask => "Новая задача",
            Note::RegularTask => "Регулярная задача",
            Note::JournalRecord => "Запись существующего журнала",
        }
    }
}

/// The «before» or «after» of an event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// User text, a number (decimal string) or a date (`YYYY-MM-DD`), shown as is.
    Text(String),
    /// A journal status (its export label).
    Status(Status),
    /// A goal metric (its Gate 0 label).
    Metric(Metric),
    Note(Note),
}

impl Value {
    /// `(kind, text)` as stored and sent: `text`, `task_status`, `goal_metric`, `note`.
    pub fn parts(&self) -> (&'static str, String) {
        match self {
            Value::Text(t) => ("text", t.clone()),
            Value::Status(s) => ("task_status", s.key().to_owned()),
            Value::Metric(m) => ("goal_metric", m.key().to_owned()),
            Value::Note(n) => ("note", n.key().to_owned()),
        }
    }

    pub fn from_parts(kind: &str, text: &str) -> Option<Self> {
        match kind {
            "text" => Some(Value::Text(text.to_owned())),
            "task_status" => Status::parse(text).map(Value::Status),
            "goal_metric" => Metric::from_key(text).map(Value::Metric),
            "note" => [Note::NewTask, Note::RegularTask, Note::JournalRecord]
                .into_iter()
                .find(|n| n.key() == text)
                .map(Value::Note),
            _ => None,
        }
    }

    fn label(&self) -> String {
        match self {
            Value::Text(t) => t.clone(),
            Value::Status(s) => s.label().to_owned(),
            Value::Metric(m) => metric_label(*m).to_owned(),
            Value::Note(n) => n.label().to_owned(),
        }
    }
}

/// Gate 0 «Основной показатель» labels.
fn metric_label(m: Metric) -> &'static str {
    match m {
        Metric::Leads => "Заявки",
        Metric::Sales => "Продажи",
        Metric::Revenue => "Выручка",
        Metric::Profit => "Прибыль после рекламы",
        Metric::Cpl => "CPL",
        Metric::Cpa => "CPA",
        Metric::Roi => "Окупаемость рекламы",
    }
}

/// Empty text is no value.
fn text(s: &str) -> Option<Value> {
    (!s.is_empty()).then(|| Value::Text(s.to_owned()))
}

/// An event to append to the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewEvent {
    pub kind: EventKind,
    /// The goal field key, the task title of a status change; empty otherwise.
    pub subject: String,
    /// The record the event is about (goal or task).
    pub reference: Uuid,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

/// A stored event of the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logged {
    pub id: Uuid,
    pub at: DateTime<Utc>,
    pub event: NewEvent,
}

/// «История развития» · Журнал: what one journal change logs (legacy `g7ReportAppendEvent` calls of the journal).
/// A new task logs «Создана задача» / «Создана регулярная задача»; a new «Готово» record of a recurring task logs
/// «Выполнена регулярная задача» (title → result); a one-off task whose status changed logs «Статус задачи ·
/// <название>» (old → new status) and, when it became «Готово», «Завершена задача» (title → result).
pub fn journal_log(before: &[Task], after: &[Task]) -> Vec<NewEvent> {
    let mut out = Vec::new();
    for task in after {
        let Some(old) = before.iter().find(|b| b.id == task.id) else {
            out.push(if task.template_id.is_some() {
                NewEvent {
                    kind: EventKind::RegularTaskCompleted,
                    subject: String::new(),
                    reference: task.id,
                    before: text(&task.task),
                    after: text(&task.result),
                }
            } else if task.recurring {
                NewEvent {
                    kind: EventKind::RegularTaskCreated,
                    subject: String::new(),
                    reference: task.id,
                    before: None,
                    after: Some(Value::Note(Note::RegularTask)),
                }
            } else {
                NewEvent {
                    kind: EventKind::TaskCreated,
                    subject: String::new(),
                    reference: task.id,
                    before: None,
                    after: Some(Value::Note(Note::NewTask)),
                }
            });
            continue;
        };
        if task.recurring || old.status == task.status {
            continue;
        }
        out.push(NewEvent {
            kind: EventKind::TaskStatus,
            subject: task.task.clone(),
            reference: task.id,
            before: Some(Value::Status(old.status)),
            after: Some(Value::Status(task.status)),
        });
        if task.status == Status::Ready {
            out.push(NewEvent {
                kind: EventKind::TaskCompleted,
                subject: String::new(),
                reference: task.id,
                before: text(&task.task),
                after: text(&task.result),
            });
        }
    }
    out
}

fn number(d: Option<Decimal>) -> Option<Value> {
    d.map(|d| Value::Text(d.normalize().to_string()))
}

/// «История развития» · Цель: one event per changed field of a Gate 0 goal (old → new; legacy logs a field when its
/// input changes).
pub fn goal_log(goal: Uuid, old: &GoalFields, new: &GoalFields) -> Vec<NewEvent> {
    let value = |f: &GoalFields, field: GoalField| match field {
        GoalField::Description => f.description.as_deref().and_then(text),
        GoalField::Metric => f.metric.map(Value::Metric),
        GoalField::TargetValue => number(f.target_value),
        GoalField::Deadline => f.deadline.map(|d| Value::Text(d.to_string())),
        GoalField::Budget => number(f.budget),
        GoalField::AllowedCost => number(f.allowed_cost),
    };
    GoalField::ALL
        .into_iter()
        .filter_map(|field| {
            let (before, after) = (value(old, field), value(new, field));
            (before != after).then(|| NewEvent {
                kind: EventKind::GoalField,
                subject: field.key().to_owned(),
                reference: goal,
                before,
                after,
            })
        })
        .collect()
}

/// «Изменена основная цель»: the previous primary goal → the new one, each by its description, else its id. Nothing
/// when the primary goal stays the same.
pub fn primary_log(
    previous: Option<(Uuid, Option<&str>)>,
    next: (Uuid, Option<&str>),
) -> Option<NewEvent> {
    if previous.is_some_and(|(id, _)| id == next.0) {
        return None;
    }
    let name = |(id, d): (Uuid, Option<&str>)| {
        Value::Text(
            d.filter(|d| !d.is_empty())
                .map_or_else(|| id.to_string(), str::to_owned),
        )
    };
    Some(NewEvent {
        kind: EventKind::GoalPrimary,
        subject: String::new(),
        reference: next.0,
        before: previous.map(name),
        after: Some(name(next)),
    })
}

// ---------- «История развития» ----------

/// One entry of «История развития».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEvent {
    /// A stable key: the log id, else `<kind>:<reference>`.
    pub key: String,
    pub at: DateTime<Utc>,
    pub kind: EventKind,
    pub subject: String,
    /// The project, checkpoint, goal or task the event is about.
    pub reference: Uuid,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

/// What «История развития» reads for one scope.
pub struct HistoryInput<'a> {
    /// The project and its creation (company scope only).
    pub project: Option<(Uuid, DateTime<Utc>)>,
    /// The scope's checkpoints `(id, taken_at)`.
    pub checkpoints: &'a [(Uuid, DateTime<Utc>)],
    /// The scope's logged events.
    pub logged: &'a [Logged],
    /// The scope's journal tasks (the journal is company-level: a product has none).
    pub tasks: &'a [Task],
}

/// 03 «История развития»: the project creation, the checkpoints, the logged events, then for every task without a
/// logged «created» / «completed» event the journal facts themselves («Создана задача» from its creation, unless it
/// is a «Готово» record of a recurring task; «Завершена задача» or «Выполнена регулярная задача» from its completion
/// time) with «Запись существующего журнала». Newest first; equal times keep that order.
pub fn history(input: &HistoryInput<'_>) -> Vec<HistoryEvent> {
    let mut out = Vec::new();
    if let Some((id, at)) = input.project {
        out.push(HistoryEvent {
            key: format!("project_created:{id}"),
            at,
            kind: EventKind::ProjectCreated,
            subject: String::new(),
            reference: id,
            before: None,
            after: None,
        });
    }
    for (id, at) in input.checkpoints {
        out.push(HistoryEvent {
            key: format!("checkpoint:{id}"),
            at: *at,
            kind: EventKind::Checkpoint,
            subject: String::new(),
            reference: *id,
            before: None,
            after: None,
        });
    }
    let mut recorded: HashSet<(Uuid, Typed)> = HashSet::new();
    for l in input.logged {
        if let Some(t) = l.event.kind.typed() {
            recorded.insert((l.event.reference, t));
        }
        out.push(HistoryEvent {
            key: l.id.to_string(),
            at: l.at,
            kind: l.event.kind,
            subject: l.event.subject.clone(),
            reference: l.event.reference,
            before: l.event.before.clone(),
            after: l.event.after.clone(),
        });
    }
    let record = Some(Value::Note(Note::JournalRecord));
    for t in input.tasks {
        if t.template_id.is_none() && !recorded.contains(&(t.id, Typed::Created)) {
            out.push(HistoryEvent {
                key: format!("task_created:{}", t.id),
                at: t.created_at,
                kind: EventKind::TaskCreated,
                subject: String::new(),
                reference: t.id,
                before: None,
                after: record.clone(),
            });
        }
        if let Some(at) = t.completed_at
            && !recorded.contains(&(t.id, Typed::Completed))
        {
            let kind = if t.template_id.is_some() {
                EventKind::RegularTaskCompleted
            } else {
                EventKind::TaskCompleted
            };
            out.push(HistoryEvent {
                key: format!("{}:{}", kind.key(), t.id),
                at,
                kind,
                subject: String::new(),
                reference: t.id,
                before: None,
                after: record.clone(),
            });
        }
    }
    // Stable: equal times keep the order above.
    out.sort_by_key(|a| std::cmp::Reverse(a.at));
    out
}

/// How many events «История развития» lists before «Более ранние события · N».
pub const HISTORY_SHOWN: usize = 10;

/// Where an event's «Открыть источник →» leads now (legacy `g7ReportEventRef` → `g7ReportResolveSource`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventSource {
    /// «Паспорт · Паспорт проекта».
    Passport,
    /// «Gate 6 · Исторический снимок · <время>».
    Checkpoint { id: Uuid, at: DateTime<Utc> },
    /// «Gate 6 · Задача · <название | id>» in its section.
    Task {
        id: Uuid,
        title: String,
        section: Section,
    },
    /// «Gate 0 · Цель · <описание | id>».
    Goal { id: Uuid, label: String },
    /// «Источник недоступен · <id>»: the record is gone (or outside the scope).
    Unavailable { id: Uuid },
}

/// Resolves an event's source against what exists now in the scope: its checkpoints, its tasks and the active
/// Gate 0 goals `(id, description)` (company scope only).
pub fn event_source(
    e: &HistoryEvent,
    checkpoints: &[(Uuid, DateTime<Utc>)],
    tasks: &[Task],
    goals: &[(Uuid, Option<&str>)],
) -> EventSource {
    let id = e.reference;
    let unavailable = EventSource::Unavailable { id };
    match e.kind {
        EventKind::ProjectCreated => EventSource::Passport,
        EventKind::Checkpoint => {
            checkpoints
                .iter()
                .find(|(c, _)| *c == id)
                .map_or(unavailable, |(id, at)| EventSource::Checkpoint {
                    id: *id,
                    at: *at,
                })
        }
        EventKind::GoalField | EventKind::GoalPrimary => goals
            .iter()
            .find(|(g, _)| *g == id)
            .map_or(unavailable, |(id, d)| EventSource::Goal {
                id: *id,
                label: d
                    .filter(|d| !d.is_empty())
                    .map_or_else(|| id.to_string(), str::to_owned),
            }),
        _ => tasks
            .iter()
            .find(|t| t.id == id)
            .map_or(unavailable, |t| EventSource::Task {
                id,
                title: t.task.clone(),
                section: t.section,
            }),
    }
}

// ---------- «Журнал и выводы» ----------

/// «Завершено X из N задач. Результат связан с отчётом у M завершённых задач.»
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = ReportJournalSummary)]
pub struct JournalSummary {
    /// Every task of the scope («N задач» in the section status), recurring ones included.
    pub tasks: u32,
    /// X: tasks in status «Готово».
    pub done: u32,
    /// N: tasks that are not recurring tasks themselves.
    pub total: u32,
    /// M: done tasks linked to a confirmed Evaluation report (none until Evaluation facts exist).
    pub linked: u32,
}

/// 03 «Журнал и выводы»: the counts of the scope's tasks.
pub fn journal_summary(tasks: &[Task]) -> JournalSummary {
    JournalSummary {
        tasks: tasks.len() as u32,
        done: tasks.iter().filter(|t| t.status == Status::Ready).count() as u32,
        total: tasks.iter().filter(|t| !t.recurring).count() as u32,
        linked: 0,
    }
}

/// One line of «Действия календаря».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarAction<'a> {
    pub event: &'a CalendarEvent,
    pub date: NaiveDate,
    pub status: calendar::Status,
    pub completed_at: Option<DateTime<Utc>>,
}

/// 03 «Журнал и выводы · Действия календаря» (legacy `g6CalendarLinkedItems`): the scope's events (company: no
/// products; a product: the events naming it) whose tool is not disabled in Gate 0. A one-off event is one line. A
/// yearly series: a cancelled series is one line «Отменено» on its first day; otherwise its next open day from
/// today (or from its first day, if later) within 366 days, plus every day with its own status. By date, then
/// title.
pub fn calendar_actions<'a>(
    events: &'a [CalendarEvent],
    product: Option<Uuid>,
    today: NaiveDate,
    disabled: &BTreeSet<String>,
) -> Vec<CalendarAction<'a>> {
    let mut out = Vec::new();
    for e in events {
        let in_scope = match product {
            Some(p) => e.product_ids.contains(&p),
            None => e.product_ids.is_empty(),
        };
        if !in_scope || !calendar::tool_visible(&e.tool, disabled) {
            continue;
        }
        if !e.yearly {
            out.push(CalendarAction {
                event: e,
                date: e.date,
                status: e.status,
                completed_at: e.completed_at,
            });
            continue;
        }
        let mut days: BTreeMap<NaiveDate, CalendarAction<'a>> = BTreeMap::new();
        if e.status == calendar::Status::Cancelled {
            days.insert(
                e.date,
                CalendarAction {
                    event: e,
                    date: e.date,
                    status: calendar::Status::Cancelled,
                    completed_at: None,
                },
            );
        } else {
            let from = e.date.max(today);
            if let Some(d) = e
                .days(from, from + Duration::days(366))
                .into_iter()
                .find(|d| {
                    matches!(
                        e.status_on(*d),
                        calendar::Status::Planned | calendar::Status::Working
                    )
                })
            {
                days.insert(
                    d,
                    CalendarAction {
                        event: e,
                        date: d,
                        status: e.status_on(d),
                        completed_at: None,
                    },
                );
            }
        }
        for r in &e.runs {
            days.insert(
                r.date,
                CalendarAction {
                    event: e,
                    date: r.date,
                    status: r.status,
                    completed_at: r.completed_at,
                },
            );
        }
        out.extend(days.into_values());
    }
    out.sort_by(|a, b| {
        a.date.cmp(&b.date).then_with(|| {
            a.event
                .title
                .to_lowercase()
                .cmp(&b.event.title.to_lowercase())
        })
    });
    out
}

// ---------- Export ----------

/// The 13 metrics of «Динамика результатов» (legacy `G7_REPORT_METRICS`), in order.
pub const METRICS: [&str; 13] = [
    "Показы",
    "Клики",
    "Визиты",
    "Конверсии",
    "Расходы",
    "Оплаченные продажи",
    "Выручка",
    "Результат после маркетинга",
    "Средний чек",
    "CPL",
    "CPA",
    "Конверсионность",
    "ROMI",
];

pub const EXPORT_HEADER: [&str; 8] = [
    "Раздел",
    "Показатель или событие",
    "Значение",
    "Сравнение / дата",
    "Факт / результат",
    "Основание",
    "Источник",
    "ID",
];

/// What the export reads.
pub struct ExportInput<'a> {
    pub project_name: &'a str,
    /// The product's name; `None` → «Компания».
    pub product_name: Option<&'a str>,
    /// The first checkpoint of the scope: its time and its goal description.
    pub baseline: Option<(DateTime<Utc>, Option<&'a str>)>,
    pub history: &'a [HistoryEvent],
    pub tasks: &'a [Task],
    pub page_facts: &'a [ReportPageFact],
    pub has_campaign_period: bool,
}

fn stamp(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// The label of an event as the export writes it.
pub fn event_label(e: &HistoryEvent) -> String {
    match e.kind {
        EventKind::ProjectCreated => "Создание проекта".into(),
        EventKind::Checkpoint => "Зафиксирована точка отсчёта".into(),
        EventKind::GoalField => GoalField::parse(&e.subject)
            .map_or("Изменение цели", GoalField::label)
            .into(),
        EventKind::GoalPrimary => "Изменена основная цель".into(),
        EventKind::TaskCreated => "Создана задача".into(),
        EventKind::RegularTaskCreated => "Создана регулярная задача".into(),
        EventKind::TaskStatus => format!(
            "Статус задачи · {}",
            if e.subject.is_empty() {
                "Без названия"
            } else {
                &e.subject
            }
        ),
        EventKind::TaskCompleted => "Завершена задача".into(),
        EventKind::RegularTaskCompleted => "Выполнена регулярная задача".into(),
    }
}

/// 03 «Отчёт PDF / CSV»: scope, baseline, page facts, history and completed tasks.
pub fn export_rows(input: &ExportInput<'_>) -> Vec<Vec<String>> {
    let s = |v: &str| v.to_owned();
    let mut rows = vec![EXPORT_HEADER.iter().map(|h| s(h)).collect::<Vec<_>>()];
    rows.push(vec![s("Сведения"), s("Проект"), s(input.project_name)]);
    rows.push(vec![
        s("Сведения"),
        s("Область"),
        s(input.product_name.unwrap_or("Компания")),
    ]);
    rows.push(vec![
        s("Сведения"),
        s("Период"),
        s(
            if input.page_facts.is_empty() && !input.has_campaign_period {
                "Период пока не определён"
            } else {
                "Периоды указаны по источникам"
            },
        ),
    ]);
    rows.push(vec![
        s("Точка отсчёта"),
        s("Исходная цель"),
        s(input
            .baseline
            .and_then(|(_, d)| d)
            .filter(|d| !d.is_empty())
            .unwrap_or("Исходное состояние не зафиксировано")),
    ]);
    rows.push(vec![
        s("Точка отсчёта"),
        s("Фиксация"),
        input.baseline.map(|(at, _)| stamp(at)).unwrap_or_default(),
    ]);
    if input.page_facts.is_empty() {
        for m in METRICS {
            rows.push(vec![s("Динамика"), s(m), s("Нет данных"), s("Нет данных")]);
        }
    }
    for fact in input.page_facts {
        let scope = &fact.scope;
        let placement = match scope.tool {
            Tool::YandexSearch => " · Поиск",
            Tool::YandexRsya => " · РСЯ",
            _ => "",
        };
        let level = if scope.product_id.is_some() {
            "Продукт/Услуга"
        } else {
            "Компания"
        };
        let mut source = format!(
            "{}{} · {}",
            scope.source.label(),
            placement,
            fact.source_detail
        );
        if let Some(account) = &scope.account {
            source.push_str(" · ");
            source.push_str(account);
        }
        let page = format!("{level} · {} · {}", scope.page_name, scope.page_url);
        let coverage = format!(
            "{} — {} · Данные по {}",
            fact.period.start, fact.period.end, fact.complete_through
        );
        for value in &fact.metrics {
            let comparison = value.previous.as_ref().map_or_else(
                || s("Нет сопоставимого периода"),
                |previous| {
                    let change = previous
                        .percent
                        .map_or_else(|| s("Процент не определён"), |pct| format!("{pct:+}%"));
                    format!(
                        "{} — {} · {} · {} · {}",
                        previous.period.start,
                        previous.period.end,
                        previous.value,
                        value.unit,
                        change
                    )
                },
            );
            rows.push(vec![
                s("Динамика"),
                s(value.metric.label()),
                format!("{} · {}", value.value, value.unit),
                comparison,
                coverage.clone(),
                page.clone(),
                source.clone(),
                scope
                    .campaign_id
                    .clone()
                    .unwrap_or_else(|| scope.source_id.clone()),
            ]);
        }
    }
    for e in input.history {
        let value = |v: &Option<Value>| v.as_ref().map(Value::label).unwrap_or_default();
        rows.push(vec![
            s("История"),
            event_label(e),
            stamp(e.at),
            value(&e.before),
            value(&e.after),
            s(e.kind.gate()),
            e.reference.to_string(),
        ]);
    }
    let mut done: Vec<&Task> = input
        .tasks
        .iter()
        .filter(|t| t.status == Status::Ready && t.completed_at.is_some())
        .collect();
    done.sort_by_key(|t| t.created_at);
    for t in done {
        rows.push(vec![
            s("Выполнено"),
            t.task.clone(),
            t.completed_at.map(stamp).unwrap_or_default(),
            t.result.clone(),
            s("Измеренный результат не связан"),
        ]);
    }
    rows.push(vec![
        s("Ограничение"),
        s("Совпадение во времени"),
        s("Статусы задач и даты сами по себе причинную связь не подтверждают."),
    ]);
    rows.push(vec![
        s("Ограничение"),
        s("Финансовая атрибуция"),
        s("Факты выручки и продаж сопоставляются в пределах подтверждённых источников."),
    ]);
    rows.push(vec![
        s("Следующее действие"),
        s("Проверить отклонение и связать результат с отчётом"),
    ]);
    rows
}

/// The report CSV: a BOM, comma-separated, a cell with `"` `,` `;` or a line break quoted; a cell starting (after
/// blanks) with `= + - @` gets a leading `'` (formula-injection guard).
pub fn csv(rows: &[Vec<String>]) -> String {
    let cell = |v: &str| {
        let v = if v
            .trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
            .starts_with(['=', '+', '-', '@'])
        {
            format!("'{v}")
        } else {
            v.to_owned()
        };
        if v.contains(['"', ',', '\n', '\r', ';']) {
            format!("\"{}\"", v.replace('"', "\"\""))
        } else {
            v
        }
    };
    let lines: Vec<String> = rows
        .iter()
        .map(|r| r.iter().map(|c| cell(c)).collect::<Vec<_>>().join(","))
        .collect();
    format!("\u{feff}{}", lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::Section;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn at(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    fn task(n: u128, status: Status) -> Task {
        let section = match status {
            Status::NotStarted => Section::New,
            Status::Regular => Section::Regular,
            Status::InProgress => Section::Work,
            Status::Ready => Section::Done,
        };
        Task {
            id: id(n),
            section,
            status,
            task: format!("Задача {n}"),
            date: String::new(),
            result: String::new(),
            order: 0,
            recurring: status == Status::Regular,
            template_id: None,
            recurring_date: String::new(),
            last_completed: String::new(),
            completed_at: None,
            created_at: at("2026-12-01T10:00:00Z"),
        }
    }

    #[test]
    fn istoriya_razvitiya_journal_log() {
        let before = vec![task(1, Status::NotStarted), task(2, Status::Regular)];
        let mut after = before.clone();
        after[0].status = Status::Ready;
        after[0].section = Section::Done;
        after[0].result = "Сделано".into();
        after.push(task(3, Status::NotStarted));
        after.push(task(4, Status::Regular));
        let mut record = task(5, Status::Ready);
        record.template_id = Some(id(2));
        record.task = "Ежедневно".into();
        after.push(record);
        let log = journal_log(&before, &after);
        let kinds: Vec<EventKind> = log.iter().map(|e| e.kind).collect();
        assert_eq!(
            kinds,
            vec![
                EventKind::TaskStatus,
                EventKind::TaskCompleted,
                EventKind::TaskCreated,
                EventKind::RegularTaskCreated,
                EventKind::RegularTaskCompleted,
            ]
        );
        assert_eq!(log[0].subject, "Задача 1");
        assert_eq!(log[0].before, Some(Value::Status(Status::NotStarted)));
        assert_eq!(log[0].after, Some(Value::Status(Status::Ready)));
        assert_eq!(log[1].before, Some(Value::Text("Задача 1".into())));
        assert_eq!(log[1].after, Some(Value::Text("Сделано".into())));
        assert_eq!(log[2].after, Some(Value::Note(Note::NewTask)));
        assert_eq!(log[3].after, Some(Value::Note(Note::RegularTask)));
        assert_eq!(log[4].before, Some(Value::Text("Ежедневно".into())));
        assert_eq!(log[4].after, None);
        // A title edit, a deletion: nothing.
        let mut renamed = before.clone();
        renamed[0].task = "Другое".into();
        assert!(journal_log(&before, &renamed).is_empty());
        assert!(journal_log(&before, &before[..1]).is_empty());
    }

    #[test]
    fn istoriya_razvitiya_goal_log() {
        let old = GoalFields {
            description: Some("155 заявок".into()),
            target_value: Some(Decimal::new(15500, 2)),
            ..GoalFields::default()
        };
        let new = GoalFields {
            description: Some("200 заявок".into()),
            metric: Some(Metric::Leads),
            target_value: Some(Decimal::from(155)),
            deadline: Some(day("2027-03-31")),
            ..GoalFields::default()
        };
        let log = goal_log(id(7), &old, &new);
        let fields: Vec<&str> = log.iter().map(|e| e.subject.as_str()).collect();
        // 155.00 → 155 is no change.
        assert_eq!(fields, vec!["description", "metric", "deadline"]);
        assert_eq!(log[0].before, Some(Value::Text("155 заявок".into())));
        assert_eq!(log[1].before, None);
        assert_eq!(log[1].after, Some(Value::Metric(Metric::Leads)));
        assert_eq!(log[2].after, Some(Value::Text("2027-03-31".into())));
        assert!(log.iter().all(|e| e.reference == id(7)));
    }

    #[test]
    fn istoriya_razvitiya_primary_log() {
        assert_eq!(primary_log(Some((id(1), None)), (id(1), None)), None);
        let e = primary_log(Some((id(1), Some("Старая"))), (id(2), Some(""))).unwrap();
        assert_eq!(e.kind, EventKind::GoalPrimary);
        assert_eq!(e.before, Some(Value::Text("Старая".into())));
        assert_eq!(e.after, Some(Value::Text(id(2).to_string())));
        assert_eq!(
            primary_log(None, (id(2), Some("Новая"))).unwrap().before,
            None
        );
    }

    #[test]
    fn istoriya_razvitiya_history_order_and_fallback() {
        let mut done = task(1, Status::Ready);
        done.completed_at = Some(at("2026-12-03T10:00:00Z"));
        let mut record = task(2, Status::Ready);
        record.template_id = Some(id(9));
        record.completed_at = Some(at("2026-12-04T10:00:00Z"));
        let logged_task = task(3, Status::NotStarted);
        let logged = vec![Logged {
            id: id(100),
            at: at("2026-12-02T10:00:00Z"),
            event: NewEvent {
                kind: EventKind::TaskCreated,
                subject: String::new(),
                reference: id(3),
                before: None,
                after: Some(Value::Note(Note::NewTask)),
            },
        }];
        let tasks = vec![done, record, logged_task];
        let checkpoints = vec![(id(50), at("2026-12-05T10:00:00Z"))];
        let h = history(&HistoryInput {
            project: Some((id(77), at("2026-11-30T10:00:00Z"))),
            checkpoints: &checkpoints,
            logged: &logged,
            tasks: &tasks,
        });
        let kinds: Vec<(EventKind, Uuid)> = h.iter().map(|e| (e.kind, e.reference)).collect();
        assert_eq!(
            kinds,
            vec![
                (EventKind::Checkpoint, id(50)),
                (EventKind::RegularTaskCompleted, id(2)),
                (EventKind::TaskCompleted, id(1)),
                // Task 3's own logged «created»; task 3 gets no fallback.
                (EventKind::TaskCreated, id(3)),
                // Task 1 has no logged «created»: its creation from the journal (records never get one).
                (EventKind::TaskCreated, id(1)),
                (EventKind::ProjectCreated, id(77)),
            ]
        );
        assert_eq!(h[3].key, id(100).to_string());
        assert_eq!(h[4].after, Some(Value::Note(Note::JournalRecord)));
        // Product scope: no project, no tasks → empty.
        let empty = history(&HistoryInput {
            project: None,
            checkpoints: &[],
            logged: &[],
            tasks: &[],
        });
        assert!(empty.is_empty());
    }

    #[test]
    fn istoriya_razvitiya_sources() {
        let tasks = vec![task(1, Status::InProgress)];
        let cps = vec![(id(5), at("2026-12-05T10:00:00Z"))];
        let goals = vec![(id(7), None)];
        let ev = |kind, reference| HistoryEvent {
            key: String::new(),
            at: at("2026-12-05T10:00:00Z"),
            kind,
            subject: String::new(),
            reference,
            before: None,
            after: None,
        };
        let src = |e: &HistoryEvent| event_source(e, &cps, &tasks, &goals);
        assert_eq!(
            src(&ev(EventKind::ProjectCreated, id(0))),
            EventSource::Passport
        );
        assert_eq!(
            src(&ev(EventKind::Checkpoint, id(5))),
            EventSource::Checkpoint {
                id: id(5),
                at: cps[0].1
            }
        );
        assert_eq!(
            src(&ev(EventKind::TaskStatus, id(1))),
            EventSource::Task {
                id: id(1),
                title: "Задача 1".into(),
                section: Section::Work
            }
        );
        assert_eq!(
            src(&ev(EventKind::TaskCreated, id(2))),
            EventSource::Unavailable { id: id(2) }
        );
        assert_eq!(
            src(&ev(EventKind::GoalField, id(7))),
            EventSource::Goal {
                id: id(7),
                label: id(7).to_string()
            }
        );
        assert_eq!(
            src(&ev(EventKind::GoalPrimary, id(8))),
            EventSource::Unavailable { id: id(8) }
        );
    }

    #[test]
    fn zhurnal_i_vyvody_counts() {
        let mut regular = task(1, Status::Regular);
        regular.recurring = true;
        let mut record = task(2, Status::Ready);
        record.template_id = Some(id(1));
        let tasks = vec![regular, record, task(3, Status::NotStarted)];
        assert_eq!(
            journal_summary(&tasks),
            JournalSummary {
                tasks: 3,
                done: 1,
                total: 2,
                linked: 0
            }
        );
        assert_eq!(
            journal_summary(&[]),
            JournalSummary {
                tasks: 0,
                done: 0,
                total: 0,
                linked: 0
            }
        );
    }

    fn event(n: u128, date: &str, products: Vec<Uuid>, yearly: bool) -> CalendarEvent {
        CalendarEvent {
            id: id(n),
            title: format!("Событие {n}"),
            date: day(date),
            preparation: None,
            kind: calendar::EventType::Internal,
            tool: String::new(),
            format: String::new(),
            details: String::new(),
            product_ids: products,
            yearly,
            status: calendar::Status::Planned,
            completed_at: None,
            task_id: None,
            source: None,
            runs: vec![],
            revision: String::new(),
        }
    }

    #[test]
    fn zhurnal_i_vyvody_calendar_actions() {
        let today = day("2026-12-06");
        let mut yearly = event(1, "2025-03-08", vec![], true);
        yearly.runs = vec![calendar::Run {
            date: day("2026-03-08"),
            status: calendar::Status::Done,
            completed_at: Some(at("2026-03-08T12:00:00Z")),
            task_id: None,
        }];
        let mut cancelled = event(2, "2026-01-10", vec![], true);
        cancelled.status = calendar::Status::Cancelled;
        let product = event(3, "2026-12-10", vec![id(99)], false);
        let mut tooled = event(4, "2026-12-11", vec![], false);
        tooled.tool = "vk_ads".into();
        let one_off = event(5, "2026-11-01", vec![], false);
        let events = vec![yearly, cancelled, product, tooled, one_off];
        let none = BTreeSet::new();
        let company = calendar_actions(&events, None, today, &none);
        let lines: Vec<(Uuid, NaiveDate, calendar::Status)> = company
            .iter()
            .map(|a| (a.event.id, a.date, a.status))
            .collect();
        assert_eq!(
            lines,
            vec![
                (id(2), day("2026-01-10"), calendar::Status::Cancelled),
                (id(1), day("2026-03-08"), calendar::Status::Done),
                (id(5), day("2026-11-01"), calendar::Status::Planned),
                (id(4), day("2026-12-11"), calendar::Status::Planned),
                (id(1), day("2027-03-08"), calendar::Status::Planned),
            ]
        );
        assert_eq!(company[1].completed_at, Some(at("2026-03-08T12:00:00Z")));
        let product_lines = calendar_actions(&events, Some(id(99)), today, &none);
        assert_eq!(product_lines.len(), 1);
        assert_eq!(product_lines[0].event.id, id(3));
        // A tool disabled in Gate 0 hides its events.
        let disabled: BTreeSet<String> = [crate::marketing_view::id_key("vk_ads")].into();
        let hidden = calendar_actions(&events, None, today, &disabled);
        assert_eq!(hidden.len(), 4);
        assert!(hidden.iter().all(|a| a.event.id != id(4)));
    }

    #[test]
    fn otchet_export_rows_without_slice() {
        let mut done = task(1, Status::Ready);
        done.completed_at = Some(at("2026-12-03T10:00:00Z"));
        done.result = "=SUM(A1)".into();
        let history = vec![HistoryEvent {
            key: String::new(),
            at: at("2026-12-05T16:06:25.328Z"),
            kind: EventKind::ProjectCreated,
            subject: String::new(),
            reference: id(77),
            before: None,
            after: None,
        }];
        let tasks = vec![done, task(2, Status::NotStarted)];
        let rows = export_rows(&ExportInput {
            project_name: "test",
            product_name: None,
            baseline: None,
            history: &history,
            tasks: &tasks,
            page_facts: &[],
            has_campaign_period: false,
        });
        assert_eq!(rows[0], EXPORT_HEADER.map(str::to_owned).to_vec());
        assert_eq!(rows[1], vec!["Сведения", "Проект", "test"]);
        assert_eq!(rows[2], vec!["Сведения", "Область", "Компания"]);
        assert_eq!(
            rows[3],
            vec!["Сведения", "Период", "Период пока не определён"]
        );
        assert_eq!(
            rows[4],
            vec![
                "Точка отсчёта",
                "Исходная цель",
                "Исходное состояние не зафиксировано"
            ]
        );
        assert_eq!(rows[5], vec!["Точка отсчёта", "Фиксация", ""]);
        assert_eq!(
            rows[6],
            vec!["Динамика", "Показы", "Нет данных", "Нет данных"]
        );
        assert_eq!(rows[18][1], "ROMI");
        assert_eq!(
            rows[19],
            vec![
                "История",
                "Создание проекта",
                "2026-12-05T16:06:25.328Z",
                "",
                "",
                "Паспорт",
                &id(77).to_string()
            ]
        );
        assert_eq!(
            rows[20],
            vec![
                "Выполнено",
                "Задача 1",
                "2026-12-03T10:00:00.000Z",
                "=SUM(A1)",
                "Измеренный результат не связан"
            ]
        );
        assert_eq!(rows.len(), 24);
        let product = export_rows(&ExportInput {
            project_name: "test",
            product_name: Some("Маргарита"),
            baseline: Some((at("2026-12-05T10:00:00Z"), Some("155 заявок"))),
            history: &[],
            tasks: &[],
            page_facts: &[],
            has_campaign_period: false,
        });
        assert_eq!(product[2][2], "Маргарита");
        assert_eq!(product[4][2], "155 заявок");
        assert_eq!(product[5][2], "2026-12-05T10:00:00.000Z");
        let file = csv(&rows);
        assert!(file.starts_with('\u{feff}'));
        assert!(file.contains("'=SUM(A1)"));
        assert!(
            file.contains(",Статусы задач и даты сами по себе причинную связь не подтверждают.")
        );
        assert_eq!(
            csv(&[vec![" -1".into(), "a,b".into()]]),
            "\u{feff}' -1,\"a,b\""
        );
    }

    #[test]
    fn otchet_event_labels() {
        let mut e = HistoryEvent {
            key: String::new(),
            at: at("2026-12-05T10:00:00Z"),
            kind: EventKind::TaskStatus,
            subject: String::new(),
            reference: id(1),
            before: None,
            after: None,
        };
        assert_eq!(event_label(&e), "Статус задачи · Без названия");
        e.kind = EventKind::GoalField;
        e.subject = "budget".into();
        assert_eq!(event_label(&e), "Допустимый бюджет, ₽");
        assert_eq!(Value::Metric(Metric::Roi).label(), "Окупаемость рекламы");
        for k in EventKind::LOGGED {
            assert_eq!(EventKind::parse(k.key()), Some(k));
        }
        for v in [
            Value::Text("x".into()),
            Value::Status(Status::InProgress),
            Value::Metric(Metric::Cpa),
            Value::Note(Note::JournalRecord),
        ] {
            let (k, t) = v.parts();
            assert_eq!(Value::from_parts(k, &t), Some(v));
        }
    }
}

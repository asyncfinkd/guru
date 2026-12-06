-- The project task journal «Все задачи проекта» of the Reports gate (docs/domain/03-calendar-reports-tools.md
-- «Task journal»). One row per task; a «Готово» record of a recurring task keeps the id of the task it came from
-- (cleared when that task is deleted: the records stay). Dates are kept as `YYYY-MM-DD` or empty.
create table journal_tasks (
    id                uuid primary key,
    project_id        uuid not null references projects (id) on delete cascade,
    section           text not null check (section in ('new', 'regular', 'work', 'done')),
    status            text not null check (status in ('not_started', 'regular', 'in_progress', 'ready')),
    task              text not null default '' check (char_length(task) <= 2000),
    due_date          text not null default '' check (due_date = '' or due_date ~ '^\d{4}-\d{2}-\d{2}$'),
    result            text not null default '' check (char_length(result) <= 20000),
    sort_order        integer not null default 0,
    recurring         boolean not null default false,
    template_id       uuid references journal_tasks (id) on delete set null,
    recurring_date    text not null default '' check (char_length(recurring_date) <= 10),
    last_completed    text not null default '' check (char_length(last_completed) <= 10),
    completed_at      timestamptz,
    created_at        timestamptz not null default now(),
    updated_at        timestamptz not null default now(),
    check (recurring = (section = 'regular')),
    check ((status = 'regular') = (section = 'regular'))
);

create index journal_tasks_project on journal_tasks (project_id, section, sort_order);

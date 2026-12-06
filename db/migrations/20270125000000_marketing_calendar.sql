-- «Маркетинговый календарь событий» (docs/domain/03-calendar-reports-tools.md «Маркетинговый календарь событий»),
-- shown at the bottom of Gate 3 «Реализация».

-- Approved events («Утвердить мероприятие»). `tool` is an evaluation tool id or empty; a yearly event keeps
-- `planned` or `cancelled` (series) here and the status of each day in `calendar_event_runs`. `task_id` is the
-- journal task of a one-off event («Создать связанную задачу»), written in the same transaction as the task.
create table calendar_events (
    id               uuid primary key,
    project_id       uuid not null references projects (id) on delete cascade,
    title            text not null check (char_length(title) between 1 and 220),
    event_date       date not null,
    preparation_date date check (preparation_date is null or preparation_date <= event_date),
    event_type       text not null check (event_type in ('campaign', 'content', 'review', 'internal', 'external')),
    tool             text not null default '' check (char_length(tool) <= 40),
    format           text not null default '' check (char_length(format) <= 160),
    details          text not null default '' check (char_length(details) <= 1000),
    yearly           boolean not null default false,
    status           text not null default 'planned' check (status in ('planned', 'working', 'done', 'cancelled')),
    completed_at     timestamptz,
    task_id          uuid references journal_tasks (id) on delete set null deferrable initially deferred,
    source_href      text not null default '' check (char_length(source_href) <= 2000),
    source_checked   date,
    source_geography text not null default '' check (char_length(source_geography) <= 160),
    created_at       timestamptz not null default now(),
    updated_at       timestamptz not null default now()
);
create index calendar_events_project on calendar_events (project_id, event_date);

-- «Продукты или услуги» of an event; none = «Компания». A deleted product leaves its events.
create table calendar_event_products (
    event_id   uuid not null references calendar_events (id) on delete cascade,
    product_id uuid not null references products (id) on delete cascade,
    primary key (event_id, product_id)
);

-- A day of a yearly event with its own status, completion and journal task.
create table calendar_event_runs (
    event_id     uuid not null references calendar_events (id) on delete cascade,
    run_date     date not null,
    status       text not null default 'planned' check (status in ('planned', 'working', 'done', 'cancelled')),
    completed_at timestamptz,
    task_id      uuid references journal_tasks (id) on delete set null deferrable initially deferred,
    primary key (event_id, run_date)
);

-- «Запланировать» on an occasion of the quarterly catalogue: per owner (`product_id` null = «Компания»), no year.
create table calendar_template_plans (
    id           uuid primary key,
    project_id   uuid not null references projects (id) on delete cascade,
    product_id   uuid references products (id) on delete cascade,
    template_key text not null check (char_length(template_key) between 1 and 60),
    decision     text not null default '' check (decision in ('', 'use', 'not_use', 'question')),
    campaign     text not null default '' check (char_length(campaign) <= 2000),
    preparation  text not null default '' check (char_length(preparation) <= 2000),
    created_at   timestamptz not null default now(),
    updated_at   timestamptz not null default now(),
    unique nulls not distinct (project_id, product_id, template_key)
);

-- «Примечание о периоде» (Дополнительные настройки).
create table calendar_settings (
    project_id  uuid primary key references projects (id) on delete cascade,
    period_note text not null default '' check (char_length(period_note) <= 500),
    updated_at  timestamptz not null default now()
);

-- Gate 3 «Реализация» · «Контент-план · Компания» «Единый план продвижения» (docs/domain/02-gates-3-5.md
-- «Контент-план · Компания»).

-- The plan settings: «Период планирования» and «Состав базового плана». No row = one week and the default base
-- (`null` base values follow the default rule).
create table content_plans (
    project_id   uuid primary key references projects (id) on delete cascade,
    period_count integer not null default 1 check (period_count between 1 and 999),
    period_unit  text not null default 'week' check (period_unit in ('week', 'month', 'quarter', 'year')),
    base_format  text check (base_format in ('case', 'carousel')),
    base_ad      text check (base_ad in ('paid_search', 'paid_reach', 'none')),
    updated_at   timestamptz not null default now()
);

-- Planned promotion activities («Запланировать»): a row, a topic and the final message of its direction at the time.
create table content_plan_activities (
    id             uuid primary key,
    project_id     uuid not null references projects (id) on delete cascade,
    row_key        text not null check (row_key in ('pr', 'paid_reach', 'paid_search', 'retarget', 'cart', 'email', 'loyalty')),
    topic          text not null check (char_length(topic) between 1 and 40),
    message        text not null check (char_length(message) between 1 and 240),
    scheduled_date date,
    created_at     timestamptz not null default now(),
    unique (project_id, row_key, topic, message)
);
create index content_plan_activities_project on content_plan_activities (project_id, id);

-- «Открыть инструмент»: the tool group «… · Инструменты реализации» docked under an activity. No row = the group is
-- parked (hidden); deleting the activity parks it again.
create table content_plan_tool_docks (
    project_id  uuid not null references projects (id) on delete cascade,
    tool_group  text not null check (tool_group in ('pr', 'cart', 'email', 'loyalty')),
    activity_id uuid not null references content_plan_activities (id) on delete cascade,
    primary key (project_id, tool_group)
);

-- Gate 0 «Цель проекта и ограничения» (docs/domain/01-gates-0-2.md).

create table company_goals (
    id           uuid primary key,
    project_id   uuid not null references projects (id) on delete cascade,
    description  text check (char_length(description) <= 2000),
    metric       text check (metric in ('leads', 'sales', 'revenue', 'profit', 'cpl', 'cpa', 'roi')),
    target_value numeric(16, 2) check (target_value >= 0),
    deadline     date,
    budget       numeric(14, 2) check (budget >= 0),
    allowed_cost numeric(14, 2) check (allowed_cost >= 0),
    is_primary   boolean not null default false,
    archived_at  timestamptz,
    version      bigint not null default 1,
    created_at   timestamptz not null default now(),
    updated_at   timestamptz not null default now(),
    check (not (is_primary and archived_at is not null))
);
create index company_goals_project_idx on company_goals (project_id, created_at, id);
create unique index company_goals_one_primary on company_goals (project_id) where is_primary;

-- «Экономические параметры компании».
create table project_economics (
    project_id    uuid primary key references projects (id) on delete cascade,
    average_check numeric(14, 2) check (average_check >= 0),
    target_cpa    numeric(14, 2) check (target_cpa >= 0),
    version       bigint not null default 1,
    updated_at    timestamptz not null default now()
);

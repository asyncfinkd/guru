-- Reports gate «Точка отсчёта» · Компания (docs/domain/03-calendar-reports-tools.md «Точка отсчёта (live 2.3.526)»).
-- One row per checkpoint, never edited: a frozen copy of the project name, the primary Gate 0 goal and the Gate 2
-- company readiness at the moment «Зафиксировать точку отсчёта» was pressed. The oldest row is the baseline, the
-- others are its versions. `goal_id` has no foreign key on purpose: a deleted goal reads «Источник недоступен».
-- Readiness is two parallel arrays (sidebar unit key, block status) in sidebar order.
create table report_checkpoints (
    id                 uuid primary key,
    project_id         uuid not null references projects (id) on delete cascade,
    taken_at           timestamptz not null default now(),
    name               text not null,
    goal_id            uuid,
    goal_description   text check (char_length(goal_description) <= 2000),
    goal_metric        text check (goal_metric in ('leads', 'sales', 'revenue', 'profit', 'cpl', 'cpa', 'roi')),
    goal_target        numeric(16, 2),
    goal_deadline      date,
    goal_budget        numeric(14, 2),
    goal_allowed_cost  numeric(14, 2),
    goal_updated_at    timestamptz,
    readiness_keys     text[] not null default '{}',
    readiness_statuses text[] not null default '{}',
    check (cardinality(readiness_keys) = cardinality(readiness_statuses)),
    check (readiness_statuses <@ array['not_started', 'in_progress', 'ready', 'problem', 'not_required'])
);

create index report_checkpoints_project on report_checkpoints (project_id, taken_at, id);

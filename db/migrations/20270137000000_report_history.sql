-- Reports gate: the product report and «История развития» (docs/domain/03-calendar-reports-tools.md «Report
-- sections (live 2.3.526)»).
--
-- 1. A checkpoint of «Точка отсчёта» belongs to the company (`product_id` null) or to one product.
alter table report_checkpoints
    add column product_id uuid references products (id) on delete cascade;

create index report_checkpoints_scope on report_checkpoints (project_id, product_id, taken_at, id);

-- 2. The dated event log of «История развития»: Gate 0 goal edits («<поле цели>», «Изменена основная цель») and
-- journal changes («Создана задача», «Создана регулярная задача», «Статус задачи · …», «Завершена задача»,
-- «Выполнена регулярная задача»). Rows are only appended. `ref_id` is the goal or task the event is about; it has no
-- foreign key on purpose: a deleted record reads «Источник недоступен». A value is a kind (`text`, `task_status`,
-- `goal_metric`, `note`) and its text; a missing value has neither.
create table report_events (
    id          uuid primary key,
    project_id  uuid not null references projects (id) on delete cascade,
    product_id  uuid references products (id) on delete cascade,
    at          timestamptz not null default now(),
    kind        text not null check (kind in ('goal_field', 'goal_primary', 'task_created', 'regular_task_created',
                                              'task_status', 'task_completed', 'regular_task_completed')),
    subject     text not null default '' check (char_length(subject) <= 2000),
    ref_id      uuid not null,
    before_kind text check (before_kind in ('text', 'task_status', 'goal_metric', 'note')),
    before_text text check (char_length(before_text) <= 20000),
    after_kind  text check (after_kind in ('text', 'task_status', 'goal_metric', 'note')),
    after_text  text check (char_length(after_text) <= 20000),
    check ((before_kind is null) = (before_text is null)),
    check ((after_kind is null) = (after_text is null))
);

create index report_events_scope on report_events (project_id, product_id, at);

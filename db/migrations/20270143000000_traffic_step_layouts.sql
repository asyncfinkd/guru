-- Gate 2 «Изменить» (docs/domain/01-gates-0-2.md «Gate 2 · Step editor»): a project's own step layout of a company
-- service (`guru_domain::traffic_layout::Layout`: groups, saved step forms, added steps) and the values of the
-- fields the user gave its steps (step id → field id → text). Marks stay in company_service_steps.
create table traffic_step_layouts (
    project_id   uuid not null references projects (id) on delete cascade,
    service_id   text not null check (char_length(service_id) between 1 and 64),
    layout       jsonb not null,
    field_values jsonb not null default '{}'::jsonb,
    updated_at   timestamptz not null default now(),
    primary key (project_id, service_id)
);

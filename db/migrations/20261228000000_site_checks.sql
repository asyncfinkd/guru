-- Gate 2 «Домен и HTTPS · Компания» (docs/domain/01-gates-0-2.md «Домен и HTTPS»): every automatic check of the
-- passport website, inconclusive ones included. The latest row is the block's state; all rows are «История».
-- `observation` is `guru_domain::site_check::Observation` as JSON.
create table site_checks (
    id          uuid primary key,
    project_id  uuid not null references projects (id) on delete cascade,
    target      text not null check (char_length(target) between 1 and 300),
    result      text not null check (result in ('passed', 'failed', 'unknown')),
    checked_at  timestamptz not null,
    observation jsonb not null,
    created_at  timestamptz not null default now()
);
create index site_checks_project_idx on site_checks (project_id, checked_at desc);

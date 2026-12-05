-- Gate 0 «УТП · Компания» (docs/domain/01-gates-0-2.md). One current row per project; archived rows are history.
create table company_usp (
    id            uuid primary key,
    project_id    uuid not null references projects (id) on delete cascade,
    client_gets   text check (char_length(client_gets) <= 2000),
    client_change text check (char_length(client_change) <= 2000),
    uniqueness    text check (char_length(uniqueness) <= 2000),
    strength      text check (char_length(strength) <= 2000),
    unified       text check (char_length(unified) <= 2000),
    archived_at   timestamptz,
    version       bigint not null default 1,
    created_at    timestamptz not null default now(),
    updated_at    timestamptz not null default now()
);
create unique index company_usp_current_key on company_usp (project_id) where archived_at is null;
create index company_usp_history_idx on company_usp (project_id, archived_at desc) where archived_at is not null;

set local lock_timeout = '1s';
set local statement_timeout = '5s';

create table published_content_confirmations (
    id uuid primary key,
    project_id uuid not null references projects(id) on delete cascade,
    scope text not null,
    section text not null,
    url text not null,
    fields jsonb not null,
    confirmed_at timestamptz not null default now()
);

create index published_content_confirmations_latest
    on published_content_confirmations(project_id, scope, section, confirmed_at desc, id desc);

create table published_content_checks (
    project_id uuid not null references projects(id) on delete cascade,
    scope text not null,
    checked_at timestamptz not null,
    observation jsonb not null,
    primary key(project_id, scope)
);

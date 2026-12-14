set local lock_timeout = '1s';
set local statement_timeout = '5s';

create table company_page_traffic_checks (
    project_id uuid not null references projects (id) on delete cascade,
    page_key text not null,
    kind text not null check (kind in ('url', 'counter', 'action')),
    page_url text not null,
    counter_id text,
    goal_id text,
    checked_at timestamptz not null,
    confirmed boolean not null,
    jsonb_schema_version smallint not null default 1,
    url_result jsonb,
    primary key (project_id, page_key, kind)
);

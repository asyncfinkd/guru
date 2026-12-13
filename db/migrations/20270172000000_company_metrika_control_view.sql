set local lock_timeout = '1s';
set local statement_timeout = '5s';

create table company_metrika_control_views (
    project_id uuid primary key references projects(id) on delete cascade,
    test_id uuid not null,
    site text not null,
    counter_id text not null,
    started_at timestamptz not null default now(),
    checked_at timestamptz,
    -- Metrika provides the hit time in the counter's timezone without a UTC offset.
    -- squawk-ignore prefer-timestamp-tz
    hit_at timestamp,
    status text not null default 'waiting'
        check (status in ('waiting', 'missing', 'unavailable', 'confirmed'))
);

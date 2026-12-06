-- Project passport «Показатели проекта»: the statistics the passport fetch received (docs/domain/01-gates-0-2.md
-- «Project passport · Показатели проекта» → «Facts and dynamics», docs/integrations/yandex.md «Passport fetch»).
-- One row per scope, source, role and metric: the totals of one period of the bound resource. A re-fetch of a role
-- replaces its rows. Provider data, re-fetchable: not exported.
create table passport_metric_facts (
    project_id   uuid not null references projects (id) on delete cascade,
    scope        text not null check (scope = 'company' or scope ~ '^(category|product):[0-9a-f-]{36}$'),
    source       text not null check (source in ('metrika', 'webmaster', 'direct')),
    role         text not null check (role in ('baseline', 'before', 'after')),
    metric       text not null check (char_length(metric) <= 40),
    -- The Metrika counter or the Direct ClientId the slice was read from.
    resource_id  text not null check (char_length(resource_id) <= 40),
    period_start date not null,
    period_end   date not null check (period_end >= period_start),
    value        numeric(20, 6) not null,
    -- Not sampled, not partial.
    complete     boolean not null,
    currency     text not null default '' check (char_length(currency) <= 8),
    received_at  timestamptz not null default now(),
    primary key (project_id, scope, source, role, metric)
);

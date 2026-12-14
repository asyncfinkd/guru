set local lock_timeout = '1s';
set local statement_timeout = '5s';

create table evaluation_business_leads (
    project_id uuid not null references projects(id) on delete cascade,
    source text not null,
    lead_id text not null,
    version bigint not null check (version > 0),
    context jsonb not null,
    lead jsonb not null,
    confirmed_by uuid references users(id) on delete set null,
    confirmed_at timestamptz not null default now(),
    primary key (project_id, source, lead_id, version)
);

create index evaluation_business_leads_confirmed_by_idx
    on evaluation_business_leads(confirmed_by);

create table evaluation_business_closures (
    project_id uuid not null references projects(id) on delete cascade,
    version bigint generated always as identity,
    target jsonb not null,
    basis jsonb not null,
    period_costs numeric(14,2) not null check (period_costs >= 0),
    confirmed_by uuid references users(id) on delete set null,
    confirmed_at timestamptz not null default now(),
    primary key (project_id, version)
);

create index evaluation_business_closures_confirmed_by_idx
    on evaluation_business_closures(confirmed_by);

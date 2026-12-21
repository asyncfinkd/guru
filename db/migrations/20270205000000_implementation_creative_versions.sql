set local lock_timeout = '1s';
set local statement_timeout = '5s';

-- A full creative is explicitly approved. Legacy stage choices stay intact.
create table implementation_creative_versions (
    id uuid primary key,
    project_id uuid not null references projects (id) on delete cascade,
    scope text not null,
    content jsonb not null,
    jsonb_schema_version bigint not null default 1,
    source_revision text not null,
    approved_at timestamptz not null default now()
);
create index implementation_creative_versions_scope
    on implementation_creative_versions (project_id, scope, approved_at desc, id desc);

-- Link existing calendar events without copying or moving their dates/status.
create table calendar_creative_materials (
    event_id uuid primary key references calendar_events (id) on delete cascade,
    creative_id uuid not null references implementation_creative_versions (id) on delete cascade,
    material jsonb not null,
    jsonb_schema_version bigint not null default 1
);
create index calendar_creative_materials_creative
    on calendar_creative_materials (creative_id);

-- Preserve historical promotion activities, allowing explicit version binding.
create table content_plan_creative_links (
    activity_id uuid primary key references content_plan_activities (id) on delete cascade,
    creative_id uuid not null references implementation_creative_versions (id) on delete cascade
);
create index content_plan_creative_links_creative on content_plan_creative_links (creative_id);

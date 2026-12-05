-- Gate 0 «Сегментация · Компания» (docs/domain/01-gates-0-2.md).
create table company_segments (
    id             uuid primary key,
    project_id     uuid not null references projects (id) on delete cascade,
    name           text check (char_length(name) <= 200),
    geography      text check (char_length(geography) <= 2000),
    demographics   text check (char_length(demographics) <= 2000),
    psychographics text check (char_length(psychographics) <= 2000),
    behavior       text check (char_length(behavior) <= 2000),
    need_response  text check (char_length(need_response) <= 2000),
    unified        text check (char_length(unified) <= 2000),
    is_primary     boolean not null default false,
    archived_at    timestamptz,
    version        bigint not null default 1,
    created_at     timestamptz not null default now(),
    updated_at     timestamptz not null default now(),
    check (not (is_primary and archived_at is not null))
);
create index company_segments_project_idx on company_segments (project_id, created_at, id);
create unique index company_segments_one_primary on company_segments (project_id) where is_primary;
-- Names are unique among active segments; the app stores names with whitespace collapsed.
create unique index company_segments_active_name_key on company_segments (project_id, lower(name))
    where archived_at is null and name is not null;

-- Gate 1 «Структура сайта — аудит · Лендинг · Компания» (docs/domain/01-gates-0-2.md «Лендинг · Компания»).

-- One landing page of the card: a page linked to a «Платформа» landing page (created on its first edit, until then
-- defaults) or a page added by hand (platform_page_id null, own name).
create table site_audit_landing_pages (
    id               uuid primary key,
    project_id       uuid not null references projects (id) on delete cascade,
    platform_page_id uuid,
    name             text not null default '' check (char_length(name) <= 200),
    page_needed      text not null default 'needed' check (page_needed in ('needed', 'not_needed', 'undecided')),
    fields           jsonb not null default '{}' check (jsonb_typeof(fields) = 'object'),
    created_at       timestamptz not null default now(),
    updated_at       timestamptz not null default now()
);
create unique index site_audit_landing_pages_platform_key on site_audit_landing_pages (project_id, platform_page_id);
create index site_audit_landing_pages_project_idx on site_audit_landing_pages (project_id, created_at, id);

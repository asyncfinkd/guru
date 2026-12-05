-- Gate 1 «Страница услуги · Продукт/Услуга» (docs/domain/01-gates-0-2.md «Страница услуги»): one page per service,
-- created by «+ Добавить содержимое», on the common page model.
create table site_service_pages (
    product_id   uuid primary key references products (id) on delete cascade,
    project_id   uuid not null references projects (id) on delete cascade,
    page_needed  text not null default 'needed' check (page_needed in ('needed', 'not_needed', 'undecided')),
    -- Texts, flags and notes by key (`guru_domain::site_audit_generic::valid_service_key`).
    fields       jsonb not null default '{}' check (jsonb_typeof(fields) = 'object'),
    created_at   timestamptz not null default now(),
    updated_at   timestamptz not null default now()
);
create index site_service_pages_project_idx on site_service_pages (project_id);

-- Gate 1 «Структура сайта — аудит · Категории · Компания» (docs/domain/01-gates-0-2.md).

-- One category page of the card: a row per registry category (created on its first edit, until then defaults)
-- and pages added by hand (category_id null, own name).
create table site_audit_category_pages (
    id          uuid primary key,
    project_id  uuid not null references projects (id) on delete cascade,
    category_id uuid references categories (id) on delete cascade,
    name        text not null default '' check (char_length(name) <= 200),
    page_needed text not null default 'needed' check (page_needed in ('needed', 'not_needed', 'undecided')),
    fields      jsonb not null default '{}' check (jsonb_typeof(fields) = 'object'),
    -- «Пагинация + перелинковка»: pages added by hand (keys, first = newest) and pages taken out.
    links       jsonb not null default '[]' check (jsonb_typeof(links) = 'array'),
    exclusions  jsonb not null default '[]' check (jsonb_typeof(exclusions) = 'array'),
    created_at  timestamptz not null default now(),
    updated_at  timestamptz not null default now()
);
create unique index site_audit_category_pages_category_key on site_audit_category_pages (project_id, category_id);
create index site_audit_category_pages_project_idx on site_audit_category_pages (project_id, created_at, id);

-- Order of the positions inside a category («Товары · список», ↑ / ↓), shared by every list of the category.
alter table product_categories add column rank int not null default 0;

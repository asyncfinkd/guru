-- Gate 1 «Карточка товара · Продукт/Услуга» (docs/domain/01-gates-0-2.md «Карточка товара»): one page per product,
-- created by «+ Добавить содержимое».
create table site_product_pages (
    product_id  uuid primary key references products (id) on delete cascade,
    project_id  uuid not null references projects (id) on delete cascade,
    -- Texts by key (`guru_domain::site_product_page::valid_key`).
    fields      jsonb not null default '{}' check (jsonb_typeof(fields) = 'object'),
    -- «Реализовано» / «Не учитывать» by section key.
    decisions   jsonb not null default '{}' check (jsonb_typeof(decisions) = 'object'),
    created_at  timestamptz not null default now(),
    updated_at  timestamptz not null default now()
);
create index site_product_pages_project_idx on site_product_pages (project_id);

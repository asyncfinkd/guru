-- Phase 2 slice 1: project passport and product catalog (docs/domain/01-gates-0-2.md «Passport and catalog rules»).

create table project_profiles (
    project_id    uuid primary key references projects (id) on delete cascade,
    description   text check (char_length(description) <= 2000),
    niche         text check (char_length(niche) <= 200),
    website       text check (char_length(website) <= 2000),
    what_we_sell  text check (char_length(what_we_sell) <= 200),
    geography     text check (char_length(geography) <= 200),
    owner         text check (char_length(owner) <= 200),
    average_check numeric(14, 2) check (average_check >= 0),
    start_date    date,
    timezone      text not null default 'Europe/Moscow',
    version       bigint not null default 1,
    updated_at    timestamptz not null default now()
);

create table categories (
    id         uuid primary key,
    project_id uuid not null references projects (id) on delete cascade,
    name       text not null check (length(btrim(name)) > 0 and char_length(name) <= 200),
    version    bigint not null default 1,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);
create unique index categories_project_name_key on categories (project_id, lower(name));
create index categories_project_idx on categories (project_id, created_at, id);

create table products (
    id         uuid primary key,
    project_id uuid not null references projects (id) on delete cascade,
    name       text not null check (length(btrim(name)) > 0 and char_length(name) <= 200),
    url        text check (char_length(url) <= 2000),
    version    bigint not null default 1,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);
create unique index products_project_name_key on products (project_id, lower(name));
create index products_project_idx on products (project_id, created_at, id);

-- Product ↔ category. At most one primary per product; categories and products are always in the same project
-- (checked by the app; both cascade with the project).
create table product_categories (
    product_id  uuid not null references products (id) on delete cascade,
    category_id uuid not null references categories (id) on delete cascade,
    is_primary  boolean not null default false,
    position    int not null default 0,
    primary key (product_id, category_id)
);
create unique index product_categories_one_primary on product_categories (product_id) where is_primary;
create index product_categories_category_idx on product_categories (category_id);

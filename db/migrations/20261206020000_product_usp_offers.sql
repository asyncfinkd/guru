-- Gate 0 product block → «УТП» and «Оффер и CTA · Продукт/Услуга» (docs/domain/01-gates-0-2.md).
-- The product's own УТП; no row = none (it never inherits the company's).
create table product_usp (
    product_id    uuid primary key references products (id) on delete cascade,
    project_id    uuid not null references projects (id) on delete cascade,
    client_gets   text check (char_length(client_gets) <= 2000),
    client_change text check (char_length(client_change) <= 2000),
    uniqueness    text check (char_length(uniqueness) <= 2000),
    strength      text check (char_length(strength) <= 2000),
    unified       text check (char_length(unified) <= 2000),
    version       bigint not null default 1,
    updated_at    timestamptz not null default now()
);
create index product_usp_project_idx on product_usp (project_id);

-- At most 3 per product (checked under a lock on the product row).
create table product_offers (
    id              uuid primary key,
    project_id      uuid not null references projects (id) on delete cascade,
    product_id      uuid not null references products (id) on delete cascade,
    rational        text check (char_length(rational) <= 2000),
    irrational      text check (char_length(irrational) <= 2000),
    social          text check (char_length(social) <= 2000),
    unified         text check (char_length(unified) <= 2000),
    cta_primary     text check (char_length(cta_primary) <= 200),
    cta_secondary   text check (char_length(cta_secondary) <= 200),
    cta_alternative text check (char_length(cta_alternative) <= 200),
    version         bigint not null default 1,
    created_at      timestamptz not null default now(),
    updated_at      timestamptz not null default now()
);
create index product_offers_product_idx on product_offers (product_id, created_at, id);
create index product_offers_project_idx on product_offers (project_id);

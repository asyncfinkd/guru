-- Gate 0 «Продукт, сегмент и задача клиента · Продукт/Услуга» → JTBD (docs/domain/01-gates-0-2.md).
-- At most 4 per product (checked under a lock on the product row).
create table product_jtbd (
    id             uuid primary key,
    project_id     uuid not null references projects (id) on delete cascade,
    product_id     uuid not null references products (id) on delete cascade,
    situation      text check (char_length(situation) <= 1000),
    desired_action text check (char_length(desired_action) <= 1000),
    result         text check (char_length(result) <= 1000),
    version        bigint not null default 1,
    created_at     timestamptz not null default now(),
    updated_at     timestamptz not null default now()
);
create index product_jtbd_product_idx on product_jtbd (product_id, created_at, id);
create index product_jtbd_project_idx on product_jtbd (project_id);

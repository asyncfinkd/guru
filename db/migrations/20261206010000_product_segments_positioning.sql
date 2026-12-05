-- Gate 0 product block → «Сегментация · Продукт/Услуга» and «Позиционирование · Продукт/Услуга» (docs/domain/01-gates-0-2.md).
-- No row = «Все сегменты». segment_ids null = all; otherwise the chosen company segments.
create table product_segment_selection (
    product_id  uuid primary key references products (id) on delete cascade,
    project_id  uuid not null references projects (id) on delete cascade,
    segment_ids uuid[],
    version     bigint not null default 1,
    updated_at  timestamptz not null default now()
);
create index product_segment_selection_project_idx on product_segment_selection (project_id);

-- No row = inherits the company positioning.
create table product_positioning (
    product_id     uuid primary key references products (id) on delete cascade,
    project_id     uuid not null references projects (id) on delete cascade,
    category       text check (char_length(category) <= 2000),
    key_difference text check (char_length(key_difference) <= 2000),
    basis          text check (char_length(basis) <= 2000),
    unified        text check (char_length(unified) <= 2000),
    version        bigint not null default 1,
    updated_at     timestamptz not null default now()
);
create index product_positioning_project_idx on product_positioning (project_id);

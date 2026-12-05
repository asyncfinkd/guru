-- Gate 1 «Спрос, ценность, позиционирование · Продукт/Услуга» → «Семантика и спрос»
-- (docs/domain/01-gates-0-2.md): the phrases stored in the product's analysis, their metrics and JTBD assignment.
create table product_demand_rows (
    product_id         uuid not null references products (id) on delete cascade,
    project_id         uuid not null references projects (id) on delete cascade,
    -- Normalized phrase (`guru_domain::keyword::normalize`).
    key                text not null check (char_length(key) between 1 and 400),
    phrase             text not null check (char_length(phrase) between 1 and 200),
    vol                text not null default '' check (char_length(vol) <= 64),
    query_count        text not null default '' check (char_length(query_count) <= 64),
    forecast_clicks    text not null default '' check (char_length(forecast_clicks) <= 64),
    click_price        text not null default '' check (char_length(click_price) <= 64),
    bid                text not null default '' check (char_length(bid) <= 64),
    forecast_budget    text not null default '' check (char_length(forecast_budget) <= 64),
    -- «JTBD» choice; null = automatic (JTBD №1 by concept, else «Вне JTBD»).
    target             text check (target in ('primary', 'pending', 'additional', 'company')),
    -- A removed JTBD leaves `additional` with no id, read as «Вне JTBD».
    additional_jtbd_id uuid references product_jtbd (id) on delete set null,
    position           bigint generated always as identity,
    updated_at         timestamptz not null default now(),
    primary key (product_id, key)
);
create index product_demand_rows_project_idx on product_demand_rows (project_id);

-- «Релевантность» of a product's phrase, shared with «Сравнение проектов · Продукт/Услуга».
create table product_keyword_relevance (
    product_id uuid not null references products (id) on delete cascade,
    project_id uuid not null references projects (id) on delete cascade,
    key        text not null check (char_length(key) between 1 and 400),
    rating     text not null check (rating in ('high', 'medium', 'low')),
    updated_at timestamptz not null default now(),
    primary key (product_id, key)
);
create index product_keyword_relevance_project_idx on product_keyword_relevance (project_id);

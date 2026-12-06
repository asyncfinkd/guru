-- Gate 3 «Реализация» → «Платные инструменты продукта» → «Яндекс Директ / Поиск · Продукт/Услуга»
-- (docs/domain/02-gates-3-5.md «Яндекс Директ / Поиск · Продукт/Услуга»): the product's Search campaign settings,
-- launch checklist, campaign-wide phrase exclusions and approved-plan context, and its ad groups per JTBD.
create table product_search_builds (
    product_id            uuid primary key references products (id) on delete cascade,
    project_id            uuid not null references projects (id) on delete cascade,
    segment_id            uuid references audience_segments (id) on delete set null,
    geography             text not null default '' check (char_length(geography) <= 10000),
    age                   text not null default '' check (char_length(age) <= 10000),
    gender                text not null default '' check (char_length(gender) <= 10000),
    search_queries        text not null default '' check (char_length(search_queries) <= 10000),
    interests             text not null default '' check (char_length(interests) <= 10000),
    communities           text not null default '' check (char_length(communities) <= 10000),
    customer_bases        text not null default '' check (char_length(customer_bases) <= 10000),
    site_visitors         text not null default '' check (char_length(site_visitors) <= 10000),
    lookalikes            text not null default '' check (char_length(lookalikes) <= 10000),
    utm_template          text not null default '' check (char_length(utm_template) <= 10000),
    currency              text not null default '' check (char_length(currency) <= 3),
    time_zone             text not null default '' check (char_length(time_zone) <= 64),
    conversion_definition text not null default '' check (char_length(conversion_definition) <= 10000),
    attribution_model     text not null default '' check (char_length(attribution_model) <= 10000),
    vat_mode              text not null default '' check (char_length(vat_mode) <= 10000),
    coverage              text not null default '' check (char_length(coverage) <= 10000),
    -- «Запуск» checkboxes: `campaign:<n>`, `group:<id>:<n>`, `group:<id>:ad:<n>`.
    launch_checks         text[] not null default '{}',
    -- «Исключённые для кампании»: normalized phrase keys.
    excluded_phrases      text[] not null default '{}',
    updated_at            timestamptz not null default now()
);
create index product_search_builds_project_idx on product_search_builds (project_id);

create table product_search_groups (
    id               uuid primary key,
    project_id       uuid not null references projects (id) on delete cascade,
    product_id       uuid not null references products (id) on delete cascade,
    -- The JTBD the group was created in: 'primary' or an additional JTBD id.
    jtbd_key         text not null check (char_length(jtbd_key) <= 64),
    fixed            boolean not null default false,
    fixed_at         timestamptz,
    -- Normalized phrase keys in the order they were added.
    phrases          text[] not null default '{}',
    minus            text not null default '' check (char_length(minus) <= 10000),
    desired_leads    text not null default '' check (char_length(desired_leads) <= 32),
    desired_scenario text not null default 'base' check (desired_scenario in ('cautious', 'base', 'optimistic')),
    -- `[{title, extra_title, text}]` (1–3), `["…"]` (4–50), `[{title, description, url}]` (1–8).
    ads              jsonb not null default '[{"title": "", "extra_title": "", "text": ""}]',
    callouts         jsonb not null default '["", "", "", ""]',
    sitelinks        jsonb not null default '[{"title": "", "description": "", "url": ""}]',
    created_at       timestamptz not null default now()
);
create index product_search_groups_product_idx on product_search_groups (project_id, product_id, created_at, id);

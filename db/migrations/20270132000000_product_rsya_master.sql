-- Gate 3 «Реализация» → «Платные инструменты продукта» → «Яндекс Директ / РСЯ · Продукт/Услуга» and «Яндекс Директ /
-- Мастер кампаний · Продукт/Услуга» (docs/domain/02-gates-3-5.md): the РСЯ campaign values, its ad groups (one per
-- Gate 1 JTBD) and the Мастер кампаний campaign card.
create table product_rsya_builds (
    product_id           uuid primary key references products (id) on delete cascade,
    project_id           uuid not null references projects (id) on delete cascade,
    campaign_name        text not null default '' check (char_length(campaign_name) <= 10000),
    geography            text not null default '' check (char_length(geography) <= 10000),
    launch_date          text not null default '' check (char_length(launch_date) <= 10),
    utm_template         text not null default '' check (char_length(utm_template) <= 10000),
    promotion_type       text not null default '' check (promotion_type in ('', 'скидка', 'выгода', 'кешбэк', 'подарок')),
    promotion_description text not null default '' check (char_length(promotion_description) <= 10000),
    promotion_discount   text not null default '' check (char_length(promotion_discount) <= 10000),
    promotion_code       text not null default '' check (char_length(promotion_code) <= 10000),
    promotion_from       text not null default '' check (char_length(promotion_from) <= 10),
    promotion_to         text not null default '' check (char_length(promotion_to) <= 10),
    promotion_url        text not null default '' check (char_length(promotion_url) <= 10000),
    -- «Своя оценка цены заявки, ₽» while the Search forecast is incomplete.
    expected_cpa         text not null default '' check (char_length(expected_cpa) <= 10000),
    -- «Проверка объёма конверсий»: the period, count and report link as typed, when they were entered and the
    -- goal / counter the count was entered for.
    volume_from          text not null default '' check (char_length(volume_from) <= 10),
    volume_to            text not null default '' check (char_length(volume_to) <= 10),
    volume_count         text not null default '' check (char_length(volume_count) <= 10000),
    volume_evidence      text not null default '' check (char_length(volume_evidence) <= 10000),
    volume_checked_at    timestamptz,
    volume_goal_id       text not null default '' check (char_length(volume_goal_id) <= 10000),
    volume_counter_id    text not null default '' check (char_length(volume_counter_id) <= 10000),
    -- «Свои площадки проекта»: `[{id, placement, reason}]`, at most 1000.
    placements           jsonb not null default '[]',
    -- «Проверки перед запуском»: `goal_green`, `balance_ready`.
    prelaunch_checks     text[] not null default '{}',
    updated_at           timestamptz not null default now()
);
create index product_rsya_builds_project_idx on product_rsya_builds (project_id);

create table product_rsya_groups (
    id         uuid primary key,
    project_id uuid not null references projects (id) on delete cascade,
    product_id uuid not null references products (id) on delete cascade,
    -- The group's JTBD: 'primary' or an additional JTBD id; one group per JTBD.
    jtbd_key   text not null check (char_length(jtbd_key) <= 64),
    fixed      boolean not null default false,
    fixed_at   timestamptz,
    name       text not null default '' check (char_length(name) <= 10000),
    keywords   text not null default '' check (char_length(keywords) <= 10000),
    interests  text not null default '' check (char_length(interests) <= 10000),
    -- `[{id, headings, texts, images, preview_image, cta, callouts, sitelinks}]` (1–3).
    ads        jsonb not null default '[]',
    created_at timestamptz not null default now(),
    unique (product_id, jtbd_key)
);
create index product_rsya_groups_product_idx on product_rsya_groups (project_id, product_id, created_at, id);

create table product_master_campaigns (
    product_id     uuid primary key references products (id) on delete cascade,
    project_id     uuid not null references projects (id) on delete cascade,
    decision       text not null default '' check (decision in ('', 'prepare', 'hold', 'launched')),
    launch_status  text not null default '' check (launch_status in ('', 'draft', 'ready', 'launched', 'paused')),
    campaign_name  text not null default '' check (char_length(campaign_name) <= 10000),
    objective      text not null default '' check (char_length(objective) <= 10000),
    budget         text not null default '' check (char_length(budget) <= 10000),
    utm            text not null default '' check (char_length(utm) <= 10000),
    segment_id     uuid references audience_segments (id) on delete set null,
    -- «JTBD выбранного товара для этого сегмента»: 'primary' or an additional JTBD id.
    jtbd_key       text not null default '' check (char_length(jtbd_key) <= 64),
    geography      text not null default '' check (char_length(geography) <= 10000),
    age            text not null default '' check (char_length(age) <= 10000),
    gender         text not null default '' check (char_length(gender) <= 10000),
    search_queries text not null default '' check (char_length(search_queries) <= 10000),
    interests      text not null default '' check (char_length(interests) <= 10000),
    communities    text not null default '' check (char_length(communities) <= 10000),
    customer_bases text not null default '' check (char_length(customer_bases) <= 10000),
    site_visitors  text not null default '' check (char_length(site_visitors) <= 10000),
    lookalikes     text not null default '' check (char_length(lookalikes) <= 10000),
    updated_at     timestamptz not null default now()
);
create index product_master_campaigns_project_idx on product_master_campaigns (project_id);

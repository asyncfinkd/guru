-- Gate 3 «Реализация» → «Платные инструменты продукта» → «VK Реклама» (docs/domain/02-gates-3-5.md «Таргет · VK
-- Реклама · Продукт/Услуга»): the paid-social workspace (nine stages, format plans, creative cards) and the campaign
-- card «Таргет · VK Реклама · Продукт/Услуга».
create table product_vk_workspaces (
    product_id      uuid primary key references products (id) on delete cascade,
    project_id      uuid not null references projects (id) on delete cascade,
    -- Stage values as typed: `{"<field key>": "<text>"}`; keys and values checked by `guru_domain::vk_ads`
    -- (a checkbox is "true" or ""), each value ≤ 10 000 characters.
    fields          jsonb not null default '{}',
    -- «Статус этапа»: `{"<stage key>": "needs_attention" | "problem" | "not_required"}` (absent = «Авто»).
    stage_overrides jsonb not null default '{}',
    -- «Форматы и план»: `{"<format key>": <plan 0…10000>}`.
    format_plans    jsonb not null default '{}',
    updated_at      timestamptz not null default now()
);
create index product_vk_workspaces_project_idx on product_vk_workspaces (project_id);

create table product_vk_creatives (
    id             uuid primary key,
    project_id     uuid not null references projects (id) on delete cascade,
    product_id     uuid not null references products (id) on delete cascade,
    format         text not null default '' check (format in ('', 'short_video', 'image', 'carousel', 'universal_post', 'other')),
    campaign_goal  text not null default '' check (char_length(campaign_goal) <= 10000),
    creative_angle text not null default '' check (char_length(creative_angle) <= 10000),
    -- Gate 0 references: a product offer id, `<offer id>::primary|secondary|alternative`.
    offer_ref      text not null default '' check (char_length(offer_ref) <= 200),
    cta_ref        text not null default '' check (char_length(cta_ref) <= 200),
    asset          text not null default '' check (char_length(asset) <= 10000),
    text           text not null default '' check (char_length(text) <= 10000),
    headline       text not null default '' check (char_length(headline) <= 10000),
    destination    text not null default '' check (char_length(destination) <= 10000),
    budget         text not null default '' check (char_length(budget) <= 10000),
    spend          text not null default '' check (char_length(spend) <= 10000),
    result         text not null default '' check (char_length(result) <= 10000),
    status         text not null default 'not_started' check (status in ('not_started', 'in_progress', 'ready',
                       'needs_attention', 'problem', 'not_required', 'on_moderation', 'rejected', 'launched')),
    created_at     timestamptz not null default now()
);
create index product_vk_creatives_product_idx on product_vk_creatives (project_id, product_id, created_at, id);

create table product_vk_targets (
    product_id     uuid primary key references products (id) on delete cascade,
    project_id     uuid not null references projects (id) on delete cascade,
    decision       text not null default '' check (decision in ('', 'prepare', 'hold', 'launched')),
    launch_status  text not null default '' check (launch_status in ('', 'draft', 'ready', 'launched', 'paused')),
    campaign_name  text not null default '' check (char_length(campaign_name) <= 10000),
    objective      text not null default '' check (char_length(objective) <= 10000),
    budget         text not null default '' check (char_length(budget) <= 10000),
    utm            text not null default '' check (char_length(utm) <= 10000),
    creative       text not null default '' check (char_length(creative) <= 10000),
    notes          text not null default '' check (char_length(notes) <= 10000),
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
create index product_vk_targets_project_idx on product_vk_targets (project_id);

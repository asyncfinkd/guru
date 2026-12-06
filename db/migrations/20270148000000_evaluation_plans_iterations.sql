-- Gate 4 «Оценка и оптимизация» (docs/domain/02-gates-3-5.md «Plan, fact and deviation», «Change journal»): the
-- confirmed link of a registry campaign to its Gate 3 plan (legacy `campaignRegistry[].implementationKeysByTool`,
-- «Подтверждённая связь с кампанией Gate3») and the recorded changes of «6. Журнал изменений» (legacy
-- `state.gate5.iterations`).

-- One plan per campaign and tool. `plan_key` = `<card>:<product_id>` (`crate::evaluation_plan::PlanCard`), the Gate 3
-- card «Мастер кампаний» (`master`) or «Таргет · VK Реклама» (`vk_target`) of a product.
create table evaluation_plan_links (
    campaign_id uuid not null references evaluation_campaigns (id) on delete cascade,
    project_id  uuid not null references projects (id) on delete cascade,
    tool        text not null check (char_length(tool) <= 64),
    plan_key    text not null check (char_length(plan_key) <= 128),
    updated_at  timestamptz not null default now(),
    primary key (campaign_id, tool)
);
create index evaluation_plan_links_project_idx on evaluation_plan_links (project_id);

-- A change: было → стало → гипотеза → метрика → дата проверки → статус → итог. `product_id` null = the company;
-- `campaign_id` a registry campaign (null = «Не указана», also once the campaign left the registry; its name stays in
-- `campaign_name`).
create table evaluation_iterations (
    id            uuid primary key,
    project_id    uuid not null references projects (id) on delete cascade,
    product_id    uuid references products (id) on delete cascade,
    campaign_id   uuid references evaluation_campaigns (id) on delete set null,
    campaign_name text not null default '' check (char_length(campaign_name) <= 10000),
    change_date   date not null,
    level         text not null check (level in ('campaign', 'group', 'ad', 'keyword', 'placement', 'bid', 'budget',
                                                 'strategy', 'landing', 'offer')),
    before        text not null default '' check (char_length(before) <= 10000),
    after         text not null check (char_length(after) <= 10000),
    reason        text not null default '' check (char_length(reason) <= 10000),
    hypothesis    text not null default '' check (char_length(hypothesis) <= 10000),
    target_metric text check (target_metric in ('cpa', 'cpl', 'ctr', 'cr', 'leads', 'spend', 'roas')),
    check_date    date check (check_date is null or check_date >= change_date),
    status        text not null check (status in ('planned', 'applied', 'checking', 'worked', 'not_worked',
                                                  'rollback', 'fixed')),
    outcome       text not null default '' check (char_length(outcome) <= 10000),
    created_by    uuid references users (id) on delete set null,
    created_at    timestamptz not null default now(),
    updated_at    timestamptz not null default now()
);
create index evaluation_iterations_project_idx on evaluation_iterations (project_id, created_at);

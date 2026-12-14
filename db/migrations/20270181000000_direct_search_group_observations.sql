set local lock_timeout = '1s';
set local statement_timeout = '5s';

create table direct_search_group_observations (
    project_id uuid not null references projects(id) on delete cascade,
    product_id uuid references products(id) on delete cascade,
    group_id uuid not null,
    account_id text not null,
    campaign_id uuid not null references evaluation_campaigns(id) on delete cascade,
    external_group text not null,
    page_key text not null,
    page_url text not null,
    attempted_at timestamptz not null,
    observed_at timestamptz,
    snapshot jsonb,
    primary key (project_id, group_id, account_id, campaign_id, external_group)
);

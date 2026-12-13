set local lock_timeout = '1s';
set local statement_timeout = '5s';

create table direct_ad_links (
    project_id uuid not null references projects (id) on delete cascade,
    product_id uuid references products (id) on delete cascade,
    placement text not null check (placement in ('yandex_search', 'yandex_rsya')),
    group_id uuid not null,
    local_ad text not null,
    page_key text not null,
    page_url text not null,
    account_id text not null,
    campaign_id uuid not null references evaluation_campaigns (id) on delete cascade,
    external_group text not null,
    external_ad text not null,
    primary key (project_id, placement, group_id, local_ad)
);

create index direct_ad_links_product on direct_ad_links (product_id);
create index direct_ad_links_campaign on direct_ad_links (campaign_id);

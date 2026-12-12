-- Landing confirmations belong to existing registry campaigns and apply independently by placement.
create table evaluation_campaign_landings (
    id uuid primary key,
    campaign_id uuid not null references evaluation_campaigns(id) on delete cascade,
    placement text not null check (placement in ('yandex_search', 'yandex_rsya')),
    entity_kind text not null check (entity_kind in ('campaign', 'group', 'ad')),
    entity_id text not null,
    page_key text not null,
    page_url text not null,
    product_id uuid,
    confirmed_url text not null,
    confirmed_at timestamptz not null default clock_timestamp(),
    effective_from date,
    check ((entity_kind = 'campaign') = (entity_id = ''))
);
create index evaluation_campaign_landings_lookup
    on evaluation_campaign_landings (campaign_id, placement, confirmed_at desc, id desc);

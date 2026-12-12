-- Existing approvals were all Search. Give each placement its own version history.
alter table product_search_plan_versions rename to product_paid_plan_versions;
alter table product_paid_plan_versions
    add column placement text not null default 'yandex_search',
    add constraint product_paid_plan_placement check (placement in ('yandex_search', 'yandex_rsya')),
    add constraint product_paid_plan_snapshot_placement check (
        snapshot ? 'placement' and snapshot ->> 'placement' is not distinct from placement
    );
alter table product_paid_plan_versions alter column placement drop default;

drop index product_search_plan_versions_latest_idx;
create index product_paid_plan_versions_latest_idx
    on product_paid_plan_versions (project_id, product_id, placement, approved_at desc, id desc);

-- Keep legacy card links. Approved product plans are linked by placement, product, and exact period.
alter table evaluation_plan_links
    add column period_slot text not null default '',
    add column approved_version_id uuid references product_paid_plan_versions (id) on delete cascade,
    add column landing_confirmation_id uuid references evaluation_campaign_landings (id) on delete cascade,
    drop constraint evaluation_plan_links_pkey,
    add primary key (campaign_id, tool, period_slot),
    add unique (approved_version_id),
    add check (
        (period_slot = '' and approved_version_id is null and landing_confirmation_id is null)
        or (period_slot <> '' and approved_version_id is not null and landing_confirmation_id is not null)
    );

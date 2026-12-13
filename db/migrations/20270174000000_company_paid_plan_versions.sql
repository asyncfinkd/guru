set local lock_timeout = '1s';
set local statement_timeout = '5s';

alter table product_paid_plan_versions
    -- Company rows use company_key. Product reads and the scope check still require a product.
    -- squawk-ignore ban-drop-not-null
    alter column product_id drop not null,
    add column company_key text,
    add constraint paid_plan_scope check (
        (product_id is not null and company_key is null and placement in ('yandex_search', 'yandex_rsya'))
        or (product_id is null and company_key is not null and placement in ('yandex_search', 'yandex_rsya', 'campaign'))
    ) not valid;

-- paid_plan_scope retains the original placement restriction for product rows.
-- squawk-ignore ban-drop-constraint
alter table product_paid_plan_versions drop constraint product_paid_plan_placement;

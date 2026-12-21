set local lock_timeout = '1s';
set local statement_timeout = '5s';

-- Preserve existing explicitly confirmed single-ID associations.
alter table product_ecommerce_items
    add column source_start date,
    add column source_end date,
    add column source_host text,
    add column observed_names text[] not null default '{}';

-- The previous key allowed only one row per product. The unique constraint on
-- (project_id, counter_id, item_id) still prevents conflicting product mappings.
-- squawk-ignore ban-drop-constraint
alter table product_ecommerce_items drop constraint product_ecommerce_items_pkey;

-- Before this migration there was at most one row per product. Production had
-- 0 rows (24 KiB) at review; the bounded transaction times out if the lock or
-- index build cannot complete promptly.
-- squawk-ignore adding-serial-primary-key-field
alter table product_ecommerce_items add primary key (product_id, counter_id, item_id);

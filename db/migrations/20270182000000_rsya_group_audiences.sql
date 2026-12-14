set local lock_timeout = '1s';
set local statement_timeout = '5s';

-- Group UUIDs remain unique. Several independently prepared audiences can share a JTBD.
-- squawk-ignore ban-drop-constraint
alter table product_rsya_groups drop constraint product_rsya_groups_product_id_jtbd_key_key;

alter table product_rsya_groups add column audience jsonb;
alter table company_rsya_groups add column audience jsonb;

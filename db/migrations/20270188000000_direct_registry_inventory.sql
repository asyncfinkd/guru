set local lock_timeout = '1s';
set local statement_timeout = '5s';

alter table evaluation_campaigns add column direct_inventory jsonb,
    add column inventory_only boolean not null default false;

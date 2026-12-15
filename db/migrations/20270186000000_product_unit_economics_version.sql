set local lock_timeout = '1s';
set local statement_timeout = '5s';

alter table product_unit_economics add column version bigint not null default 1;

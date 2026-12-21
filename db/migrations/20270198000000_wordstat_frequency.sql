set local lock_timeout = '1s';
set local statement_timeout = '5s';

alter table company_demand_metrics add column wordstat jsonb;
alter table product_demand_rows add column wordstat jsonb;

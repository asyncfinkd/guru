set local lock_timeout = '1s';
set local statement_timeout = '5s';

alter table forecast_periods add column plan_version_id uuid;

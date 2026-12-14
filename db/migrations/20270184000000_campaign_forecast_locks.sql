set local lock_timeout = '1s';
set local statement_timeout = '5s';

-- Company forecasts have no product. The recorded campaign and plan are retained
-- even when an operational link is subsequently removed.
-- Legacy product reads exclude campaign snapshots before company writes are enabled.
-- squawk-ignore ban-drop-not-null
alter table forecast_learning_locks alter column product_id drop not null;
alter table forecast_learning_locks add column approved_plan_version_id uuid;
alter table forecast_learning_locks add column campaign_id uuid;

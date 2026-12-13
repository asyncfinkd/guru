set local lock_timeout = '1s';
set local statement_timeout = '5s';

alter table oauth_accounts add column direct_campaign_status jsonb;

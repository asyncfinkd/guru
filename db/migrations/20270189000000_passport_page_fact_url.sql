set local lock_timeout = '1s';
set local statement_timeout = '5s';

alter table passport_metric_facts add column page_url text;

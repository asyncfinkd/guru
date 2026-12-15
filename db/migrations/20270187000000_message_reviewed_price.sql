set local lock_timeout = '1s';
set local statement_timeout = '5s';

alter table implementation_messages add column reviewed_price text;

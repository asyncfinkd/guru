set local lock_timeout = '1s';
set local statement_timeout = '5s';

alter table product_yandex
    add column manual_index_url text,
    add column manual_index_checked_at timestamptz;

-- Gate 2: the selected product's latest Webmaster recrawl task.
alter table product_yandex add column webmaster_recrawl jsonb;

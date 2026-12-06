-- «Яндекс Директ / Мастер кампаний · Продукт/Услуга»: «Креатив / объявление» and «Следующее действие»
-- (docs/domain/02-gates-3-5.md «Яндекс Директ / Мастер кампаний · Продукт/Услуга»).
alter table product_master_campaigns
    add column creative text not null default '' check (char_length(creative) <= 10000),
    add column notes    text not null default '' check (char_length(notes) <= 10000);

-- «Карточка товара» part 2 (docs/domain/01-gates-0-2.md «Карточка товара»): gallery photos with the main one, and
-- the conditions of «Доставка / оплата / гарантия». Pages created before start with two empty conditions.
alter table site_product_pages
    add column photos     jsonb not null default '[]' check (jsonb_typeof(photos) = 'array'),
    add column main_photo text  not null default '',
    add column conditions jsonb not null default '[]' check (jsonb_typeof(conditions) = 'array');

update site_product_pages
   set conditions = jsonb_build_array(
         jsonb_build_object('id', gen_random_uuid(), 'title', '', 'description', ''),
         jsonb_build_object('id', gen_random_uuid(), 'title', '', 'description', ''));

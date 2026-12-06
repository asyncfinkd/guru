-- Gate 3 «Реализация» · «Контент-план · Продукт/Услуга» and «Визуализация идей контент-плана · Продукт/Услуга»
-- (docs/domain/02-gates-3-5.md «Контент-план · Продукт/Услуга»): every catalog product has its own plan settings and
-- activities. `product_id` null = the company plan (existing rows stay the company's); a product's rows go with it.

alter table content_plans add column product_id uuid references products (id) on delete cascade;
alter table content_plans drop constraint content_plans_pkey;
alter table content_plans add constraint content_plans_scope_key unique nulls not distinct (project_id, product_id);

alter table content_plan_activities add column product_id uuid references products (id) on delete cascade;
alter table content_plan_activities drop constraint content_plan_activities_project_id_row_key_topic_message_key;
alter table content_plan_activities add constraint content_plan_activities_scope_key
    unique nulls not distinct (project_id, product_id, row_key, topic, message);
-- A product plan keeps only the paid activities (legacy `G4_PRODUCT_PROMOTION_ROWS_V1`).
alter table content_plan_activities add constraint content_plan_activities_product_rows
    check (product_id is null or row_key in ('paid_reach', 'paid_search', 'retarget'));
drop index content_plan_activities_project;
create index content_plan_activities_scope on content_plan_activities (project_id, product_id, id);

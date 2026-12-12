-- Gate 3: Search campaign dates and approved versions for each product.
alter table product_search_builds
    add column period_start date,
    add column period_end date,
    add constraint product_search_plan_period_order check (period_end >= period_start);

create table product_search_plan_versions (
    id uuid primary key,
    project_id uuid not null references projects (id) on delete cascade,
    product_id uuid not null references products (id) on delete cascade,
    approved_at timestamptz not null default clock_timestamp(),
    snapshot jsonb not null
);
create index product_search_plan_versions_latest_idx
    on product_search_plan_versions (project_id, product_id, approved_at desc, id desc);

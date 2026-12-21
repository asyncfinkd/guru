set local lock_timeout = '1s';
set local statement_timeout = '5s';

create table market_assessments (
    project_id uuid not null references projects(id) on delete cascade,
    product_id uuid references products(id) on delete cascade,
    assessment jsonb not null,
    updated_at timestamptz not null default now(),
    unique nulls not distinct (project_id, product_id)
);
create index market_assessments_product_idx on market_assessments(product_id);

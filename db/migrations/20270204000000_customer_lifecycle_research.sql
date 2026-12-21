set local lock_timeout = '1s';
set local statement_timeout = '5s';

create table customer_lifecycle_research (
    project_id uuid not null references projects(id) on delete cascade,
    product_id uuid references products(id) on delete cascade,
    segment_id uuid not null references company_segments(id) on delete cascade,
    jtbd_id uuid references product_jtbd(id) on delete cascade,
    research jsonb not null,
    version bigint not null default 1,
    updated_at timestamptz not null default now(),
    unique nulls not distinct (project_id, product_id, segment_id, jtbd_id)
);
create index customer_lifecycle_research_product_idx on customer_lifecycle_research(product_id);
create index customer_lifecycle_research_segment_idx on customer_lifecycle_research(segment_id);
create index customer_lifecycle_research_jtbd_idx on customer_lifecycle_research(jtbd_id);

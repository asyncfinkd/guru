set local lock_timeout = '1s';
set local statement_timeout = '5s';

create table product_ecommerce_items (
    product_id uuid primary key references products (id) on delete cascade,
    project_id uuid not null references projects (id) on delete cascade,
    counter_id text not null,
    item_id text not null,
    confirmed_at timestamptz not null default now(),
    unique (project_id, counter_id, item_id)
);

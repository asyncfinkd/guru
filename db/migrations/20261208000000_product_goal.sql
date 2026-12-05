-- Gate 0 «Бизнес-цель · Продукт/Услуга» (docs/domain/01-gates-0-2.md). One goal per product; saved valid or not.
create table product_goals (
    product_id    uuid primary key references products (id) on delete cascade,
    project_id    uuid not null references projects (id) on delete cascade,
    metric        text check (metric in ('leads', 'sales', 'revenue', 'profit', 'roi')),
    mode          text not null default 'range' check (mode in ('weekly', 'range')),
    start_date    date,
    end_date      date,
    weeks         numeric(8, 2),
    budget        numeric(14, 2),
    planned_sales numeric(14, 2),
    version       bigint not null default 1,
    updated_at    timestamptz not null default now()
);
create index product_goals_project_idx on product_goals (project_id);

-- Target, conditions and allowed cost kept per metric; metric '' = typed before any metric was chosen.
create table product_goal_details (
    product_id     uuid not null references product_goals (product_id) on delete cascade,
    metric         text not null check (metric in ('', 'leads', 'sales', 'revenue', 'profit', 'roi')),
    range_target   numeric(16, 2),
    weekly_target  numeric(16, 2),
    description    text check (char_length(description) <= 2000),
    allowed_cost   numeric(14, 2),
    primary key (product_id, metric)
);

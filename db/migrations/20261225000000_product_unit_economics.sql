-- Gate 1 «Юнит-экономика · Продукт/Услуга» (docs/domain/01-gates-0-2.md): the Brown price calculator of one
-- product (`guru_domain::unit_economics::Model`: materials, labor, budgets, per-unit costs, pricing). The period
-- and the sales plan come from the product's business goal and are not stored here.
create table product_unit_economics (
    product_id uuid primary key references products (id) on delete cascade,
    project_id uuid not null references projects (id) on delete cascade,
    model      jsonb not null check (jsonb_typeof(model) = 'object'),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);
create index product_unit_economics_project_idx on product_unit_economics (project_id);

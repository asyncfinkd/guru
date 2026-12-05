-- Gate 0 «Продукт/Услуга» selector: the category and product a user last chose in a project
-- (docs/domain/01-gates-0-2.md). One row per user and project; a deleted category or product reads as not chosen.
create table product_selection (
    user_id       uuid not null references users (id) on delete cascade,
    project_id    uuid not null references projects (id) on delete cascade,
    category_id   uuid references categories (id) on delete set null,
    -- «Без категории».
    uncategorized boolean not null default false,
    product_id    uuid references products (id) on delete set null,
    updated_at    timestamptz not null default now(),
    primary key (user_id, project_id),
    check (not (uncategorized and category_id is not null))
);

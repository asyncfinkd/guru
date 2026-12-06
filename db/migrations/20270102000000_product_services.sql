-- Gate 2 · Продукт/Услуга: «Посадочная товара» and «Сквозная проверка заявки» (docs/domain/01-gates-0-2.md
-- «Gate 2 · Product services»). A mark keeps the context (route, product URL, receiving system) it was made for.
create table product_service_steps (
    product_id uuid not null references products (id) on delete cascade,
    project_id uuid not null references projects (id) on delete cascade,
    service_id text not null check (service_id in ('product-landing', 'product-lead')),
    step_id    text not null check (char_length(step_id) <= 40),
    context    text not null check (char_length(context) <= 8000),
    marked_at  timestamptz not null default now(),
    primary key (product_id, service_id, step_id)
);
create index product_service_steps_project_idx on product_service_steps (project_id);

-- The chosen route («Куда ведёт трафик») and «Проверка результата» of one product service.
create table product_services (
    product_id      uuid not null references products (id) on delete cascade,
    project_id      uuid not null references projects (id) on delete cascade,
    service_id      text not null check (service_id in ('product-landing', 'product-lead')),
    route           text check (route in ('website', 'messenger', 'lead_form')),
    outcome         text check (outcome in ('passed', 'failed')),
    outcome_context text not null default '' check (char_length(outcome_context) <= 8000),
    outcome_at      timestamptz,
    primary key (product_id, service_id)
);
create index product_services_project_idx on product_services (project_id);

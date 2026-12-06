-- Gate 2 · «Яндекс · Продукт/Услуга» (docs/domain/01-gates-0-2.md «Gate 2 · Product services»): the product's own
-- values and the «Подтвердить сверку» / «Проблема» reviews with what they were made for.
create table product_yandex (
    product_id   uuid primary key references products (id) on delete cascade,
    project_id   uuid not null references projects (id) on delete cascade,
    main_action  text check (char_length(main_action) <= 500),
    indexed      text check (indexed in ('yes', 'no')),
    checked_note text check (char_length(checked_note) <= 500)
);
create index product_yandex_project_idx on product_yandex (project_id);

create table product_yandex_reviews (
    product_id  uuid not null references products (id) on delete cascade,
    project_id  uuid not null references projects (id) on delete cascade,
    service_id  text not null check (service_id in ('product-yandex-metrika', 'product-yandex-webmaster', 'product-yandex-direct')),
    step_id     text not null check (char_length(step_id) <= 40),
    result      text not null check (result in ('passed', 'failed')),
    fingerprint text not null check (char_length(fingerprint) <= 8000),
    checked_at  timestamptz not null default now(),
    primary key (product_id, service_id, step_id)
);
create index product_yandex_reviews_project_idx on product_yandex_reviews (project_id);

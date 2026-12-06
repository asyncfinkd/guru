-- Gate 1 «Спрос, ценность, позиционирование · Продукт/Услуга» (docs/domain/01-gates-0-2.md): «Импорт CSV/XLS/XLSX с
-- метриками» and «Кандидаты из карточки».

-- «Кандидаты из карточки» (legacy «Фундамент ключевых слов (середина)» of «Карточка товара»): the same phrase rows
-- as the product's Gate 0 keyword foundation, kept apart by this flag.
alter table company_keywords add column card boolean not null default false;
alter table company_keywords add constraint company_keywords_card_product check (not card or product_id is not null);

-- «Последний запуск: добавлено N» of «Кандидаты из карточки».
create table product_card_keyword_foundation (
    product_id            uuid primary key references products (id) on delete cascade,
    project_id            uuid not null references projects (id) on delete cascade,
    last_generation_added integer not null,
    last_generation_at    timestamptz not null
);
create index product_card_keyword_foundation_project_idx on product_card_keyword_foundation (project_id);

-- The product's last metrics import: «обновлено N, новых черновиков M, служебных строк K» and those rows
-- (`[{phrase, row, reason}]`, as `company_demand_imports.unmatched`).
create table product_demand_imports (
    product_id  uuid primary key references products (id) on delete cascade,
    project_id  uuid not null references projects (id) on delete cascade,
    file_name   text not null check (char_length(file_name) <= 255),
    matched     integer not null check (matched >= 0),
    created     integer not null check (created >= 0),
    unmatched   jsonb not null default '[]'::jsonb,
    imported_at timestamptz not null default now()
);
create index product_demand_imports_project_idx on product_demand_imports (project_id);

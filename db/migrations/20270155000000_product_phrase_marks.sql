-- Gate 1 «Семантика и спрос · Продукт/Услуга» ↔ «Семантика страницы» (docs/domain/01-gates-0-2.md
-- «Спрос, ценность, позиционирование · Продукт/Услуга» → «Принадлежность», «Не релевантна», «Новая из импорта»).

-- «Не релевантна»: a phrase of the product marked as not relevant, from «Семантика и спрос» or from the
-- «Семантика страницы» of the product's page. Nothing is removed: both blocks show the mark. Keyed like
-- `product_keyword_relevance` (the normalised phrase), separate from «Релевантность».
create table product_phrase_not_relevant (
    product_id uuid not null references products (id) on delete cascade,
    project_id uuid not null references projects (id) on delete cascade,
    key        text not null check (char_length(key) between 1 and 400),
    created_at timestamptz not null default now(),
    primary key (product_id, key)
);
create index product_phrase_not_relevant_project_idx on product_phrase_not_relevant (project_id);

-- «Новая из импорта»: stored by «Импорт CSV/XLS/XLSX с метриками» while not yet in the list; cleared once the user
-- decides where it goes («→ На страницу», the «JTBD» select or «Не релевантна»).
alter table product_demand_rows
    add column imported_new boolean not null default false;

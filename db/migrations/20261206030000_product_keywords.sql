-- Gate 0 product block → «Фундамент ключевых слов · Продукт/Услуга» (docs/domain/01-gates-0-2.md).
-- The same phrase list as the company's; product_id null = the company foundation.
alter table company_keywords add column product_id uuid references products (id) on delete cascade;
create index company_keywords_product_idx on company_keywords (product_id, position) where product_id is not null;

create table product_keyword_foundation (
    product_id            uuid primary key references products (id) on delete cascade,
    project_id            uuid not null references projects (id) on delete cascade,
    last_generation_added integer not null,
    last_generation_at    timestamptz not null
);
create index product_keyword_foundation_project_idx on product_keyword_foundation (project_id);

-- «Закрепить»: which product a phrase (normalised key) belongs to when several products have it.
-- Active only while that product still has the phrase.
create table keyword_ownership (
    project_id uuid not null references projects (id) on delete cascade,
    key        text not null check (char_length(key) <= 400),
    product_id uuid not null references products (id) on delete cascade,
    phrase     text not null check (char_length(phrase) <= 200),
    decided_at timestamptz not null default now(),
    primary key (project_id, key)
);

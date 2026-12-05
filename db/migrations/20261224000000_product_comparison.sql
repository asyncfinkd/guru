-- Gate 1 «Сравнение проектов · Продукт/Услуга» (docs/domain/01-gates-0-2.md): competitors of one product found by
-- its JTBD phrases, their search result, landing page, type and comparison criteria. «Удалить» archives a
-- competitor (deleted_at; data kept).
create table product_competitors (
    id          uuid primary key,
    product_id  uuid not null references products (id) on delete cascade,
    project_id  uuid not null references projects (id) on delete cascade,
    name        text not null default '' check (char_length(name) <= 4000),
    domain      text not null default '' check (char_length(domain) <= 4000),
    site_domain text not null default '' check (char_length(site_domain) <= 255),
    -- Normalized product phrases the competitor was found by.
    found       text[] not null default '{}',
    -- «Тип конкурента» chosen by hand; null = by «Похожесть предложения» and the JTBD phrases.
    kind        text check (kind in ('direct', 'substitute')),
    -- «Похожесть предложения»: null = «Не указано».
    similar_offer boolean,
    -- Free texts by key (`guru_domain::product_comparison::valid_field`).
    fields      jsonb not null default '{}' check (jsonb_typeof(fields) = 'object'),
    -- «CTA» buttons of the landing page, in order.
    ctas        text[] not null default '{}',
    -- Criteria answers (`yes | no | unknown`) and notes by criterion id.
    answers     jsonb not null default '{}' check (jsonb_typeof(answers) = 'object'),
    notes       jsonb not null default '{}' check (jsonb_typeof(notes) = 'object'),
    position    bigint generated always as identity,
    deleted_at  timestamptz,
    created_at  timestamptz not null default now(),
    updated_at  timestamptz not null default now()
);
create index product_competitors_product_idx on product_competitors (product_id, position);
create index product_competitors_project_idx on product_competitors (project_id);

-- Search state of one product phrase: «Поиск завершён» and «Показать у конкурентов».
create table product_comparison_phrases (
    product_id uuid not null references products (id) on delete cascade,
    project_id uuid not null references projects (id) on delete cascade,
    key        text not null check (char_length(key) between 1 and 400),
    finished   boolean not null default false,
    selected   boolean not null default false,
    updated_at timestamptz not null default now(),
    primary key (product_id, key)
);
create index product_comparison_phrases_project_idx on product_comparison_phrases (project_id);

-- «У нас» answers of stage 2 by criterion id.
create table product_comparison_own (
    product_id uuid primary key references products (id) on delete cascade,
    project_id uuid not null references projects (id) on delete cascade,
    answers    jsonb not null default '{}' check (jsonb_typeof(answers) = 'object'),
    updated_at timestamptz not null default now()
);
create index product_comparison_own_project_idx on product_comparison_own (project_id);

-- Gate 0 «Фундамент ключевых слов · Компания» (docs/domain/01-gates-0-2.md).
create table company_keywords (
    id                     uuid primary key,
    project_id             uuid not null references projects (id) on delete cascade,
    position               bigint generated always as identity,
    value                  text not null default '' check (char_length(value) <= 200),
    source                 text not null check (source in ('manual', 'generated', 'imported')),
    status                 text not null check (status in ('draft', 'confirmed')),
    strategy_fingerprint   text,
    strategy_source_field  text,
    strategy_source_fields text[],
    confirmed_at           timestamptz,
    version                bigint not null default 1,
    created_at             timestamptz not null default now(),
    updated_at             timestamptz not null default now()
);
create index company_keywords_project_idx on company_keywords (project_id, position);

-- «Последний запуск: добавлено N».
create table project_keyword_foundation (
    project_id            uuid primary key references projects (id) on delete cascade,
    last_generation_added integer not null,
    last_generation_at    timestamptz not null
);

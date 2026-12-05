-- Gate 0 «Текущее состояние маркетинговой системы · Компания»: «Инфраструктура» and «Каналы» (docs/domain/01-gates-0-2.md).
-- Rows are small, ordered lists validated by the domain: default rows by key (status/comment), custom rows in full.
create table company_marketing_system (
    project_id uuid primary key references projects (id) on delete cascade,
    infra      jsonb not null default '[]' check (jsonb_typeof(infra) = 'array'),
    channels   jsonb not null default '[]' check (jsonb_typeof(channels) = 'array'),
    version    bigint not null default 1,
    updated_at timestamptz not null default now()
);

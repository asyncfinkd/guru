-- Gate 0 «Цель бренда» (docs/domain/01-gates-0-2.md).
create table project_brand_purpose (
    project_id uuid primary key references projects (id) on delete cascade,
    functional text check (char_length(functional) <= 2000),
    higher     text check (char_length(higher) <= 2000),
    unified    text check (char_length(unified) <= 2000),
    version    bigint not null default 1,
    updated_at timestamptz not null default now()
);

-- Gate 0 «Позиционирование · Компания» (docs/domain/01-gates-0-2.md).
create table project_positioning (
    project_id     uuid primary key references projects (id) on delete cascade,
    category       text check (char_length(category) <= 2000),
    key_difference text check (char_length(key_difference) <= 2000),
    basis          text check (char_length(basis) <= 2000),
    unified        text check (char_length(unified) <= 2000),
    version        bigint not null default 1,
    updated_at     timestamptz not null default now()
);

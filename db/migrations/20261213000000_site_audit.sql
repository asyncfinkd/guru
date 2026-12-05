-- Gate 1 «Структура сайта — аудит · Компания» (docs/domain/01-gates-0-2.md).

-- The card decision «Реализовано» / «Не учитывать».
create table site_audit_cards (
    project_id uuid not null references projects (id) on delete cascade,
    card       text not null,
    decision   text check (decision in ('implemented', 'excluded')),
    updated_at timestamptz not null default now(),
    primary key (project_id, card)
);

-- One audited page of a card: usage, the page model texts (keys validated by the domain) and repeatable items.
create table site_audit_pages (
    project_id  uuid not null references projects (id) on delete cascade,
    card        text not null,
    page_needed text not null default 'needed' check (page_needed in ('needed', 'not_needed', 'undecided')),
    fields      jsonb not null default '{}' check (jsonb_typeof(fields) = 'object'),
    cases       jsonb not null default '[]' check (jsonb_typeof(cases) = 'array'),
    updated_at  timestamptz not null default now(),
    primary key (project_id, card)
);

-- The category registry order (↑/↓) and its description (null = generated from the category's positions).
alter table categories
    add column position    int not null default 0,
    add column description text check (char_length(description) <= 2000);

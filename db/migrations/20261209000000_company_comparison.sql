-- Gate 1 «Сравнение проектов · Компания» (docs/domain/01-gates-0-2.md «Сравнение проектов · Компания»).
-- A competitor is found by company phrases (normalized keys). It stays stored when its phrases leave the demand
-- list (it is then hidden) and when the user deletes it (deleted_at; data kept as an archive).
create table company_competitors (
    id               uuid primary key,
    project_id       uuid not null references projects (id) on delete cascade,
    name             text not null default '' check (char_length(name) <= 4000),
    domain           text not null default '' check (char_length(domain) <= 4000),
    site_domain      text not null default '' check (char_length(site_domain) <= 255),
    kind             text check (kind in ('close', 'far', 'neighbor')),
    found            text[] not null default '{}',
    serp_title       text not null default '' check (char_length(serp_title) <= 4000),
    serp_description text not null default '' check (char_length(serp_description) <= 4000),
    positioning      text not null default '' check (char_length(positioning) <= 4000),
    strengths        text not null default '' check (char_length(strengths) <= 4000),
    weaknesses       text not null default '' check (char_length(weaknesses) <= 4000),
    takeaway         text not null default '' check (char_length(takeaway) <= 4000),
    differentiate    text not null default '' check (char_length(differentiate) <= 4000),
    deleted_at       timestamptz,
    created_at       timestamptz not null default now(),
    updated_at       timestamptz not null default now()
);
create index company_competitors_project on company_competitors (project_id, created_at);

-- Search state of one company phrase: relevance, «поиск завершён», shown in the comparison.
create table company_search_phrases (
    project_id uuid not null references projects (id) on delete cascade,
    key        text not null check (char_length(key) between 1 and 500),
    relevance  text check (relevance in ('high', 'medium', 'low')),
    finished   boolean not null default false,
    selected   boolean not null default false,
    updated_at timestamptz not null default now(),
    primary key (project_id, key)
);

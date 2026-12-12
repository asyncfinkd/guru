create table company_search_groups (
    project_id uuid not null references projects (id) on delete cascade,
    id uuid not null,
    intent text not null check (intent in ('informational', 'commercial', 'transactional', 'navigational')),
    version bigint not null default 1,
    primary key (project_id, id)
);

create table company_search_group_phrases (
    project_id uuid not null,
    group_id uuid not null,
    phrase_key text not null,
    position integer not null,
    primary key (project_id, phrase_key),
    foreign key (project_id, group_id) references company_search_groups (project_id, id) on delete cascade
);

create index company_search_group_phrases_group_idx on company_search_group_phrases (project_id, group_id);

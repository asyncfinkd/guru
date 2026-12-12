create table company_group_launch (
    project_id uuid not null references projects (id) on delete cascade,
    search_group_id uuid,
    rsya_group_id uuid,
    version bigint not null default 1,
    settings jsonb not null,
    check ((search_group_id is null) <> (rsya_group_id is null)),
    unique nulls not distinct (project_id, search_group_id, rsya_group_id),
    foreign key (project_id, search_group_id) references company_search_groups (project_id, id) on delete cascade,
    foreign key (project_id, rsya_group_id) references company_rsya_groups (project_id, id) on delete cascade
);

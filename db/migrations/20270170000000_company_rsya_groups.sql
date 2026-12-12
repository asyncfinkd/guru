create table company_rsya_groups (
    project_id uuid not null references projects (id) on delete cascade,
    id uuid not null,
    version bigint not null default 1,
    name text not null default '',
    segment_id uuid,
    page_key text,
    interests text not null default '',
    primary key (project_id, id)
);

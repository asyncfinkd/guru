-- Activity log: one row per API request («кто что сделал»), written asynchronously by the HTTP layer.
-- `message` is a plain-language sentence for people; the other columns are the technical details.
-- Cross-cutting table: `project_id` is set only when the request targets a project.

create table activity_log (
    id          uuid primary key,
    created_at  timestamptz not null default now(),
    user_id     uuid references users (id) on delete set null,
    -- Copied at write time so the row stays readable after the user is renamed or deleted.
    user_email  text,
    user_name   text,
    project_id  uuid,
    action      text not null,
    message     text not null,
    method      text not null,
    path        text not null,
    route       text,
    query       text,
    status      smallint not null,
    duration_ms integer not null,
    ip          text,
    user_agent  text,
    request_id  text
);
create index activity_log_created_idx on activity_log (created_at desc);
create index activity_log_user_idx on activity_log (user_id, created_at desc);
create index activity_log_project_idx on activity_log (project_id, created_at desc) where project_id is not null;

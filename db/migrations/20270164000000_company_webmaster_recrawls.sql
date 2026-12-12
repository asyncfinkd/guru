create table company_webmaster_recrawls (
    project_id uuid not null references projects (id) on delete cascade,
    user_id text not null,
    host_id text not null,
    url text not null,
    -- Escape literal backslashes before converting the URL's text bytes to bytea.
    url_key bytea generated always as (sha256(replace(url, chr(92), repeat(chr(92), 2))::bytea)) stored,
    task_id uuid not null,
    status text not null check (status in ('queued', 'done', 'failed', 'expired'))
);

-- A normalized URL can be larger than PostgreSQL's index entry limit.
create unique index company_webmaster_recrawls_url
    on company_webmaster_recrawls (project_id, user_id, host_id, url_key);

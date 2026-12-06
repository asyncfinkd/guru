-- Background jobs (TECH.md «Background jobs», crate `guru-jobs`): a Postgres queue claimed with
-- `for update skip locked`. A worker takes a due job (queued and `run_at` passed, or running with an expired lease),
-- runs it and either finishes it (`done` / `failed`) or queues it again with a later `run_at` (a retry with backoff,
-- a Direct report Yandex is still building, the next hourly cleanup).
create table jobs (
    id            uuid primary key,
    kind          text not null check (char_length(kind) between 1 and 64),
    payload       jsonb not null default '{}'::jsonb,
    -- The project the job works for (none for maintenance); deleting the project deletes its jobs.
    project_id    uuid references projects (id) on delete cascade,
    requested_by  uuid references users (id) on delete set null,
    -- At most one unfinished job per key (one Direct import per project, one cleanup).
    dedupe_key    text check (char_length(dedupe_key) <= 200),
    status        text not null default 'queued' check (status in ('queued', 'running', 'done', 'failed')),
    run_at        timestamptz not null default now(),
    -- Claims of the current run; reset when the job is queued again on purpose (not on failure).
    attempts      integer not null default 0 check (attempts >= 0),
    max_attempts  integer not null default 5 check (max_attempts >= 1),
    -- The lease of a running job: past it, another worker may claim the job again.
    locked_until  timestamptz,
    -- The last failure (a stable code, never a token or a provider body).
    last_error    text check (char_length(last_error) <= 500),
    -- A progress note of a queued job (e.g. `report_pending`) and the result of a finished one.
    note          text check (char_length(note) <= 64),
    result        jsonb,
    created_at    timestamptz not null default now(),
    updated_at    timestamptz not null default now(),
    finished_at   timestamptz
);

create index jobs_due on jobs (run_at) where status in ('queued', 'running');
create unique index jobs_dedupe on jobs (dedupe_key) where status in ('queued', 'running');
create index jobs_project_kind on jobs (project_id, kind, created_at desc);

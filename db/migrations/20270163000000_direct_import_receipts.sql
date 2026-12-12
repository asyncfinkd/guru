-- A completed passport-period request can reuse the same active Gate 4 reports.
create table direct_import_receipts (
    project_id uuid not null references projects (id) on delete cascade,
    account_id text not null,
    date_from date not null,
    date_to date not null,
    import_ids uuid[] not null,
    result jsonb not null,
    primary key (project_id, account_id, date_from, date_to)
);

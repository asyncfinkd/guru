-- Gate 4 «Оценка и оптимизация» (docs/domain/02-gates-3-5.md «Import pipeline», «Snapshot model»): imported
-- reports and Direct campaign structures, the campaign registry, the rows, one period snapshot per campaign and
-- import, the business links and the change journal. History is never overwritten: an update supersedes the
-- previous import (`superseded_by`), whose rows, snapshots and links stay for the history and leave the views.
-- File uploads and a later Direct / Metrika API import write the same tables (`source`).

-- «0. Реестр кампаний»: key = [tool family, account, external id] (`yandex_direct` for Поиск and РСЯ).
create table evaluation_campaigns (
    id            uuid primary key,
    project_id    uuid not null references projects (id) on delete cascade,
    tool          text not null,
    family        text not null,
    account_id    text not null,
    external_id   text not null,
    name          text not null,
    campaign_type text not null default '',
    -- null = the company («не атрибутировано»).
    product_id    uuid references products (id) on delete cascade,
    created_at    timestamptz not null default now(),
    unique (project_id, family, account_id, external_id)
);
create index evaluation_campaigns_project_idx on evaluation_campaigns (project_id);

-- One upload (or API fetch). `meta` is the confirmed `EvalImportMeta` + `EvalImportEvidence`
-- ({"meta": {...}, "evidence": {...}}, crates/domain/src/evaluation_import.rs); `direct` the Direct preamble
-- (`EvalImportDirect`, with its «Итого» rows); `counts` {rows, campaigns, groups, ads, phrases, landings, regions};
-- `error` the parse / validation / commit error of a failed import («Ошибка импорта»).
create table evaluation_imports (
    id                uuid primary key,
    project_id        uuid not null references projects (id) on delete cascade,
    -- The scope the import was confirmed for: null = company.
    product_id        uuid references products (id) on delete cascade,
    kind              text not null check (kind in ('report', 'structure', 'failed')),
    source            text not null default 'file' check (source in ('file', 'api')),
    tool              text,
    report_type       text check (report_type in ('perf', 'query', 'placement', 'search_placement', 'business')),
    -- The Search workspace panel (`queries` / `search`) of a Search template import.
    search_kind       text check (search_kind in ('queries', 'search')),
    file_name         text not null check (char_length(file_name) <= 255),
    status            text not null check (status in ('imported', 'updated', 'superseded', 'unchanged', 'failed')),
    superseded_by     uuid references evaluation_imports (id) on delete set null,
    import_key        text not null default '',
    import_axis       text not null default '',
    entity_ids        text[] not null default '{}',
    digest            text not null default '',
    direct_digest     text not null default '',
    meta              jsonb not null default '{}'::jsonb,
    direct            jsonb,
    source_columns    text[] not null default '{}',
    -- Structure imports: the Direct campaign id and the row signature («Импорт выполнен, изменений нет»).
    structure_campaign text,
    signature         text not null default '',
    counts            jsonb not null default '{}'::jsonb,
    error             jsonb,
    created_by        uuid references users (id) on delete set null,
    created_at        timestamptz not null default now()
);
create index evaluation_imports_project_idx on evaluation_imports (project_id, created_at);

-- A report row (`EvalImportRecord`) with its campaign.
create table evaluation_rows (
    id          bigint generated always as identity primary key,
    import_id   uuid not null references evaluation_imports (id) on delete cascade,
    project_id  uuid not null references projects (id) on delete cascade,
    campaign_id uuid not null references evaluation_campaigns (id) on delete cascade,
    record      jsonb not null
);
create index evaluation_rows_import_idx on evaluation_rows (import_id);
create index evaluation_rows_project_idx on evaluation_rows (project_id);

-- `periodSnapshot`: the metric sums ({metric: "decimal"}; a missing key = unknown) of one campaign in one import.
create table evaluation_snapshots (
    id           uuid primary key,
    import_id    uuid not null references evaluation_imports (id) on delete cascade,
    project_id   uuid not null references projects (id) on delete cascade,
    campaign_id  uuid not null references evaluation_campaigns (id) on delete cascade,
    period_start date not null,
    period_end   date not null check (period_start <= period_end),
    report_type  text not null,
    metrics      jsonb not null,
    created_at   timestamptz not null default now()
);
create index evaluation_snapshots_project_idx on evaluation_snapshots (project_id);

-- `links`: orders, revenue, a single margin and leads of a campaign and period from a business file.
create table evaluation_links (
    id           uuid primary key,
    import_id    uuid not null references evaluation_imports (id) on delete cascade,
    project_id   uuid not null references projects (id) on delete cascade,
    campaign_id  uuid not null references evaluation_campaigns (id) on delete cascade,
    period_start date not null,
    period_end   date not null check (period_start <= period_end),
    orders       numeric,
    revenue      numeric,
    margin       numeric check (margin between 0 and 100),
    leads        numeric,
    created_at   timestamptz not null default now()
);
create index evaluation_links_project_idx on evaluation_links (project_id);

-- «1. Настройка отчётности»: the rows (`EvalImportStructureRow`) of a Direct structure import.
create table evaluation_structure_rows (
    id                bigint generated always as identity primary key,
    import_id         uuid not null references evaluation_imports (id) on delete cascade,
    project_id        uuid not null references projects (id) on delete cascade,
    campaign_external text not null,
    campaign_name     text not null,
    row               jsonb not null
);
create index evaluation_structure_rows_project_idx on evaluation_structure_rows (project_id);

-- «6. Журнал изменений»: events registered by structure imports (legacy `g5YandexRegisterChange`). They stay
-- when the import is deleted.
create table evaluation_journal (
    id                uuid primary key,
    project_id        uuid not null references projects (id) on delete cascade,
    import_id         uuid references evaluation_imports (id) on delete set null,
    campaign_external text not null,
    campaign_name     text not null,
    campaign_type     text not null default '',
    level             text not null,
    change_type       text not null,
    before            text not null default '',
    after             text not null default '',
    created_at        timestamptz not null default now()
);
create index evaluation_journal_project_idx on evaluation_journal (project_id, created_at);

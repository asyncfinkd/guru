-- Gate 1 «Спрос · Компания» (docs/domain/01-gates-0-2.md «Спрос · Компания»).
-- Metrics are kept per normalized phrase, so a word removed from the list keeps them and gets them back on return.
create table company_demand_metrics (
    project_id      uuid not null references projects (id) on delete cascade,
    key             text not null check (char_length(key) between 1 and 500),
    vol             text not null default '' check (char_length(vol) <= 64),
    query_count     text not null default '' check (char_length(query_count) <= 64),
    forecast_clicks text not null default '' check (char_length(forecast_clicks) <= 64),
    click_price     text not null default '' check (char_length(click_price) <= 64),
    bid             text not null default '' check (char_length(bid) <= 64),
    forecast_budget text not null default '' check (char_length(forecast_budget) <= 64),
    updated_at      timestamptz not null default now(),
    primary key (project_id, key)
);

-- The last metrics file import: how many words it updated and the rows it did not import.
create table company_demand_imports (
    project_id  uuid primary key references projects (id) on delete cascade,
    file_name   text not null check (char_length(file_name) <= 255),
    applied     integer not null check (applied >= 0),
    unmatched   jsonb not null default '[]'::jsonb,
    imported_at timestamptz not null default now()
);

-- Gate 5 «Стратегия и прогнозирование» «Цель и период»: the forecast period per scope (docs/domain/02-gates-3-5.md
-- «Цель и период · Исходные показатели»). scope: 'company' (product scopes come with the product forecast).
-- duration '' = nothing chosen yet. Values are kept as entered; the domain explains an invalid one.
create table forecast_periods (
    project_id uuid not null references projects (id) on delete cascade,
    scope      text not null check (scope = 'company' or scope ~ '^product:[0-9a-f-]{36}$'),
    change     text not null default '' check (char_length(change) <= 10),
    duration   text not null default '' check (duration in ('', '7', '14', '28', 'custom')),
    custom     text not null default '' check (char_length(custom) <= 10),
    updated_at timestamptz not null default now(),
    primary key (project_id, scope)
);

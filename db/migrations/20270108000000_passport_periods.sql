-- Project passport «Показатели проекта»: the evaluation period settings per scope (docs/domain/01-gates-0-2.md
-- «Project passport · Показатели проекта»). scope: 'company', 'category:<uuid>' or 'product:<uuid>'. Dates are
-- kept as entered; the domain explains an invalid one.
create table passport_periods (
    project_id uuid not null references projects (id) on delete cascade,
    scope      text not null check (scope = 'company' or scope ~ '^(category|product):[0-9a-f-]{36}$'),
    change     text not null default '' check (char_length(change) <= 10),
    duration   text not null default '28' check (duration in ('7', '14', '28', 'custom')),
    custom     text not null default '42' check (char_length(custom) <= 10),
    from_date  text not null default '' check (char_length(from_date) <= 10),
    after_date text not null default '' check (char_length(after_date) <= 10),
    updated_at timestamptz not null default now(),
    primary key (project_id, scope)
);

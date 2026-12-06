-- Gate 2 «Яндекс Метрика · Компания»: the values saved with the steps (docs/domain/01-gates-0-2.md
-- «Яндекс Метрика · Компания»). A step's confirmation keeps what it was made for in company_service_steps.value.
create table metrika_company (
    project_id      uuid primary key references projects (id) on delete cascade,
    counter_id      text check (char_length(counter_id) <= 40),
    automatic_goals text check (automatic_goals in ('yes', 'no')),
    webvisor        text check (webvisor in ('yes', 'no')),
    filter_mode     text check (filter_mode in ('ip', 'cookie', 'off')),
    updated_at      timestamptz not null default now()
);

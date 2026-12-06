-- Gate 2 «Готовность к трафику» (docs/domain/01-gates-0-2.md): the «Готово» marks of the company service steps
-- (`guru_domain::traffic_services`: Telegram Ads, Meta Ads, GA4, Search Console, Google Ads). A row is a done step;
-- ids are validated against the domain catalogue by the API.
create table company_service_steps (
    project_id uuid not null references projects (id) on delete cascade,
    service_id text not null check (char_length(service_id) between 1 and 64),
    step_id    text not null check (char_length(step_id) between 1 and 64),
    created_at timestamptz not null default now(),
    primary key (project_id, service_id, step_id)
);

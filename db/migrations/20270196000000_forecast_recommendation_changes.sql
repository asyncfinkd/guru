set local lock_timeout = '1s';
set local statement_timeout = '5s';

create table forecast_recommendation_changes (
    project_id uuid not null references projects(id) on delete cascade,
    confirmation_id uuid not null references forecast_recommendation_confirmations(id) on delete cascade,
    iteration_id uuid not null references evaluation_iterations(id) on delete cascade,
    linked_at timestamptz not null default now(),
    primary key (project_id, confirmation_id),
    unique (iteration_id)
);
create index forecast_recommendation_changes_confirmation_idx on forecast_recommendation_changes(confirmation_id);

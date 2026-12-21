set local lock_timeout = '1s';
set local statement_timeout = '5s';

create table forecast_report_changes (
    project_id uuid not null references projects(id) on delete cascade,
    forecast_id uuid not null references forecast_learning_locks(id) on delete cascade,
    iteration_id uuid not null references evaluation_iterations(id) on delete cascade,
    linked_at timestamptz not null default now(),
    primary key (project_id, iteration_id)
);
create index forecast_report_changes_forecast_idx on forecast_report_changes(forecast_id);
create index forecast_report_changes_iteration_idx on forecast_report_changes(iteration_id);

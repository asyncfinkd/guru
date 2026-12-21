set local lock_timeout = '1s';
set local statement_timeout = '5s';

-- An explicit plan selection captures the goal in effect for that campaign at the time.
create table forecast_plan_goal_bindings (
    project_id uuid not null references projects(id) on delete cascade,
    scope text not null,
    plan_id uuid not null,
    campaign_id uuid not null,
    snapshot jsonb not null,
    selected_at timestamptz not null default now(),
    primary key (project_id, scope, plan_id, campaign_id)
);

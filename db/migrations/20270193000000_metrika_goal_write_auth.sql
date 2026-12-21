set local lock_timeout = '1s';
set local statement_timeout = '5s';

alter table oauth_states
    add column upgrade_grant_id uuid,
    add column upgrade_resource_id text,
    add column upgrade_target text;

alter table metrika_company add column page_goal_evidence jsonb not null default '[]'::jsonb;

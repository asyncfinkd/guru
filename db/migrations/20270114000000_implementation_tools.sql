-- Gate 3 «Реализация» · company 5A tools (docs/domain/02-gates-3-5.md «Company 5A tools»): per scope and tool, the
-- chosen service of the tools whose service «требует выбора» (PR-публикации, Письма о брошенной корзине,
-- Программа лояльности). No row = the default service.
create table implementation_tools (
    project_id uuid not null references projects (id) on delete cascade,
    scope      text not null check (scope = 'company' or scope ~ '^product:[0-9a-f-]{36}$'),
    tool       text not null check (tool in ('pr_publications', 'abandoned_cart', 'loyalty')),
    service    text not null check (char_length(service) between 1 and 200),
    updated_at timestamptz not null default now(),
    primary key (project_id, scope, tool)
);

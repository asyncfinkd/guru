-- Gate 3 «Реализация» · «Что мы доносим до клиента» (docs/domain/02-gates-3-5.md «Что мы доносим до клиента ·
-- Компания»): per scope and stage, the three variant texts ('' = not written yet) and the chosen slot.
-- scope: 'company' (the product scope 'product:<uuid>' uses the same model when it is ported).
create table implementation_messages (
    project_id uuid not null references projects (id) on delete cascade,
    scope      text not null check (scope = 'company' or scope ~ '^product:[0-9a-f-]{36}$'),
    stage      text not null check (stage in ('discover', 'consider', 'return')),
    variants   text[] not null default array['', '', '']
               check (cardinality(variants) = 3 and array_position(variants, null) is null
                      and char_length(variants[1]) <= 240 and char_length(variants[2]) <= 240
                      and char_length(variants[3]) <= 240),
    selected   smallint check (selected between 0 and 2),
    updated_at timestamptz not null default now(),
    primary key (project_id, scope, stage),
    check (selected is null or variants[selected + 1] <> '')
);

-- Gate 1 «Структура сайта — аудит»: Tilda block codes per logical site block (docs/domain/01-gates-0-2.md «Tilda codes»).

-- One list per project and block (`<card>:<section>`): the saved codes, and what was typed while a code is invalid.
create table site_tilda_blocks (
    project_id uuid not null references projects (id) on delete cascade,
    block      text not null check (char_length(block) <= 100),
    codes      jsonb check (codes is null or jsonb_typeof(codes) = 'array'),
    draft      jsonb check (draft is null or jsonb_typeof(draft) = 'array'),
    updated_at timestamptz not null default now(),
    primary key (project_id, block)
);

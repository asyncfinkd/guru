-- Gate 1 «Целевая аудитория · Компания» (docs/domain/01-gates-0-2.md).
create table audience_segments (
    id                 uuid primary key,
    project_id         uuid not null references projects (id) on delete cascade,
    -- Linked Gate 0 company segment; at most one portrait per company segment.
    company_segment_id uuid references company_segments (id) on delete set null,
    position           bigint not null,
    name               text not null default '' check (char_length(name) <= 200),
    who                text not null default '' check (char_length(who) <= 2000),
    jtbd               text not null default '' check (char_length(jtbd) <= 2000),
    problem            text not null default '' check (char_length(problem) <= 2000),
    criteria           text not null default '' check (char_length(criteria) <= 2000),
    objections         text not null default '' check (char_length(objections) <= 2000),
    value              text not null default '' check (char_length(value) <= 2000),
    -- Fields edited by hand (they no longer fall back to the linked segment).
    manual             text[] not null default '{}',
    created_at         timestamptz not null default now(),
    updated_at         timestamptz not null default now(),
    unique (project_id, company_segment_id)
);
create index audience_segments_project_idx on audience_segments (project_id, position);

-- Where an offer or CTA version was approved, why, and the portrait's need at that moment.
alter table company_offer_versions
    add column origin   text not null default 'gate0' check (origin in ('gate0', 'gate1-target-audience')),
    add column reason              text check (char_length(reason) <= 500),
    add column audience_jtbd       text,
    add column audience_problem    text,
    add column audience_criteria   text,
    add column audience_objections text;

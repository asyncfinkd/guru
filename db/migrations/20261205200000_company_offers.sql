-- Gate 0 «Оффер и CTA · Компания» (docs/domain/01-gates-0-2.md).
create table company_offers (
    id              uuid primary key,
    project_id      uuid not null references projects (id) on delete cascade,
    segment_id      uuid references company_segments (id) on delete set null,
    rational        text check (char_length(rational) <= 2000),
    irrational      text check (char_length(irrational) <= 2000),
    social          text check (char_length(social) <= 2000),
    unified         text check (char_length(unified) <= 2000),
    cta_primary     text check (char_length(cta_primary) <= 200),
    cta_secondary   text check (char_length(cta_secondary) <= 200),
    cta_alternative text check (char_length(cta_alternative) <= 200),
    version         bigint not null default 1,
    created_at      timestamptz not null default now(),
    updated_at      timestamptz not null default now()
);
create index company_offers_project_idx on company_offers (project_id, created_at);

-- Approved wording history of the unified offer and each CTA (shown in Gate 1).
create table company_offer_versions (
    id          uuid primary key,
    offer_id    uuid not null references company_offers (id) on delete cascade,
    field       text not null check (field in ('unified', 'cta_primary', 'cta_secondary', 'cta_alternative')),
    value       text,
    rational    text,
    irrational  text,
    social      text,
    approved_at timestamptz not null default now()
);
create index company_offer_versions_offer_idx on company_offer_versions (offer_id, field, approved_at);

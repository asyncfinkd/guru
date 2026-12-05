-- Gate 0 «Текущее состояние маркетинговой системы · Компания» → «Платформа» (docs/domain/01-gates-0-2.md).
-- Page URLs, hand-added pages and the legal answers; validated by the domain.
alter table company_marketing_system
    add column platform jsonb not null default '{}' check (jsonb_typeof(platform) = 'object');

-- Gate 1 «Структура сайта — аудит»: «Семантика страницы» (docs/domain/01-gates-0-2.md «Семантика страницы»).
-- The queries themselves are the page's SEO-сниппет «Ключевые слова»; this keeps the metrics of imported queries.

-- One row per project and page (`<card>`, `categories:<id>`, `landing:<id>`): metrics by normalised query.
create table site_page_semantics (
    project_id uuid not null references projects (id) on delete cascade,
    page       text not null check (char_length(page) <= 100),
    metrics    jsonb not null default '{}' check (jsonb_typeof(metrics) = 'object'),
    updated_at timestamptz not null default now(),
    primary key (project_id, page)
);

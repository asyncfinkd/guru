-- Gate 2 «Юридическая защита · Компания» → «Проверить страницы» (docs/domain/01-gates-0-2.md «Проверка страниц»):
-- the latest answer for each checked document address (legacy `legalCheckV1.pages`, keyed by the URL without the
-- fragment). `result` is `guru_domain::legal_check::PageCheck` as JSON: status, availability, marker booleans.
-- No page text is stored.
create table legal_page_checks (
    project_id uuid not null references projects (id) on delete cascade,
    url_key    text not null check (char_length(url_key) between 1 and 4096),
    checked_at timestamptz not null,
    result     jsonb not null,
    primary key (project_id, url_key)
);

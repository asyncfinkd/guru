-- Gate 2 «Яндекс Вебмастер · Компания» automatic checks (docs/domain/01-gates-0-2.md «Яндекс Вебмастер ·
-- автоматические проверки»): the latest read of each source for the project. `kind = 'api'` holds
-- `guru_domain::webmaster_audit::ApiAudit` (Webmaster diagnostics and Sitemap rows, legacy `setupApiV1`),
-- `kind = 'pages'` holds `PageObservation` (robots.txt, Sitemap files and published pages, legacy
-- `s21.observation`). Only codes, URLs of the project site and counts are stored; never tokens or ids of the grant.
create table webmaster_checks (
    project_id uuid not null references projects (id) on delete cascade,
    kind       text not null check (kind in ('api', 'pages')),
    checked_at timestamptz not null,
    result     jsonb not null,
    primary key (project_id, kind)
);

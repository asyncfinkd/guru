-- Gate 1 «Каталог (хаб)» «Пагинация + перелинковка» (docs/domain/01-gates-0-2.md): the chosen page keys and the
-- selection whose readiness was confirmed («Подтвердить готовность»).
alter table site_audit_pages
    add column links          jsonb not null default '[]' check (jsonb_typeof(links) = 'array'),
    add column links_approved jsonb check (links_approved is null or jsonb_typeof(links_approved) = 'array');

-- Gate 1 «Семантика страницы» of «Карточка товара» / «Страница услуги» ← «Семантика и спрос»
-- (docs/domain/01-gates-0-2.md «Семантика страницы · выбор из «Семантики и спроса»»).
-- Like `metrics`, keyed by the page query's normalised text: the query was picked from the «Семантика и спрос» row
-- with that key of `product_id` (the page's own product), rated `relevance` at the time
-- (`{"<key>": {"product_id": "<uuid>", "relevance": "high" | "medium"}}`). The phrase itself, its relevance and
-- JTBD stay in «Семантика и спрос»; a link goes with its query.
alter table site_page_semantics
    add column links jsonb not null default '{}' check (jsonb_typeof(links) = 'object');

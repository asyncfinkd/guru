# PLAN.md — rewrite plan

Goal: rebuild GURU as a maintainable product — Rust + PostgreSQL in one monorepo
— **keeping the methodology and the good logic, dropping the accidental
complexity**. The legacy app is preserved on the `main_with_legacy` branch as a
reference.

Read first: [domain/00-gates-overview.md](domain/00-gates-overview.md),
[TECH.md](TECH.md).

## Principles

1. **Rebuild the product, not the code.** The unit of porting is a _behaviour
   described in `docs/domain`_, never a legacy function. If a behaviour is not
   in the docs, write the doc first.
2. **Evidence-first stays.** Unverified ≠ fact; assumptions labelled; NaN
   never 0.
3. **One source of truth per thing.** Gate order, statuses, readiness rules,
   content — each exists once, in a typed, tested place.
4. **Server owns the data.** Postgres is the store; the browser caches. No
   workspace blob in localStorage.
5. **Thin slices, always shippable.** Every phase ends with something a user can
   log into and use for real work on real projects.
6. **Delete on purpose.** Everything in the legacy audit's «drop» lists is not
   ported.
7. **Clean start, no data migration.** Existing legacy projects and their data
   are not imported (decision 2026-12-05, ADR 0002). Projects start fresh in the
   new app; legacy is only a reference for behaviour.
8. **Live site first.** The porting checklist is
   [domain/04-live-inventory.md](domain/04-live-inventory.md): every block the
   live legacy site shows (build 2.3.526) with its status. Before porting a
   block, open it on the live site and port what it shows (the last-loaded
   override), not an older `app.js` definition. A block on the live site that is
   not in the inventory is added there first.

## Day 0 — security (independent of the rewrite)

- Delete the Vercel project / disable the 5 serverless functions.
- Rotate Supabase service-role key; export `guru_workspaces` +
  `guru_workspace_versions` to cold storage; then delete `guru_yandex_tokens`.
- Revoke the OpenAI key (AI is not part of the new product). Done in an
  afternoon; audit demands it «within one to two days».

## Phase 1 — Foundation (weeks 1–2) · status: in progress

**Deliverable:** empty but deployed product with auth, projects list and CI.

Done (2026-12-05): monorepo, `GateSlug` + legacy mapping, auth
(register/login/logout/me, cookie sessions), organizations + memberships,
projects CRUD with `If-Match`, OpenAPI → TS client, web shell (login, projects,
gate navigation), CI. See ADR 0001. Deployment (2026-12-05): single VPS, see
[DEPLOY.md](DEPLOY.md). Invitations are out of scope (decision 2026-12-05).

- Monorepo skeleton per [TECH.md](TECH.md): Cargo workspace, pnpm workspaces,
  Turborepo, docker-compose, justfile, GitHub Actions.
- `crates/domain`: `GateSlug` enum + static gate definitions (slug, display
  number, title) ported from `gate-order.js` and the legacy→new mapping table.
- `crates/auth`: users, organisations, memberships, cookie sessions. No
  invitations or email.
- DB migrations:
  `users, organizations, memberships, projects, project_profiles, workspace_snapshots`.
- API: `POST /auth/*`, `GET/POST /projects`, `GET /healthz`, OpenAPI →
  `packages/api-client`.
- Web: login, projects list, project shell with gate navigation (empty gates),
  design tokens, i18n wiring.
- Deploy: VPS with nginx + systemd + PostgreSQL ([DEPLOY.md](DEPLOY.md)). Real
  users can log in.

## Phase 2 — Core data model & Gate 0 (weeks 3–5) · status: in progress

**Deliverable:** Starting point gate fully usable; catalog, strategy values,
goals, baseline; readiness computed server-side.

Done (2026-12-05): slice 1 — project passport page («Компания» facts,
«Ассортимент» with product type) and the Gate 0 shell as in legacy (Company
blocks with statuses, «категория → позиция» product selector, server-side
progress). «Цель проекта и ограничения» (goals ≤3 with archive, company
economics) , «Цель бренда», «Сегментация · Компания», «Позиционирование ·
Компания», «УТП · Компания», «Оффер и CTA · Компания», «Фундамент ключевых слов
· Компания» (CSV/XLS/XLSX import, 2026-12-06; imported Wordstat metric columns
come with Gate 1), «Текущее состояние маркетинговой системы · Компания»
(Платформа, Инфраструктура, Каналы; page intents and audit links come with
Gate 1) done. Product block («Продукт, сегмент и задача клиента»): JTBD,
per-product status, segments, positioning, USP, offers, keyword foundation and
product description done — Gate 0 is built (deferred: imported Wordstat metric
columns, page intents and audit links — with Gate 1; XLS/XLSX import and the
offer/CTA version history in «Стратегическая основа · Компания» done
2026-12-06).

- Migrations:
  `categories, products, product_categories, site_pages, strategy_values (+versions), company_goals, baseline_results, control_fixations, evidence_values, cards (generic card with data jsonb for blocks not yet modelled), ui_preferences, media_assets`.
- `crates/domain::gate0`: scoped value resolution (project → category →
  product), limits (`GATE0_STRATEGY_LIMITS`), confirmation state machine, block
  readiness rules, 5A diagnostics.
- API: CRUD for catalog, strategy values with `If-Match`, goals, baseline,
  platform (fundamental pages, legal pages, infrastructure, channels with item
  statuses); `GET /projects/:id/readiness` (the «Сейчас» engine for Gate 0 only,
  extended each phase).
- Web: Gate 0 company and product sections, shared product selector,
  confirmation UI, version history for offers/CTA, keyword foundation with CSV
  import (server-side parse via `calamine`/`csv`).
- Media: presigned upload to S3.

## Phase 3 — Analytics & Traffic readiness (weeks 6–9) · status: in progress

In progress (2026-12-05): Gate 1 page with «Стратегическая основа · Компания»
(links open Gate 0) «Спрос · Компания», «Сравнение проектов · Компания» and
«Целевая аудитория · Компания» done; «Структура сайта — аудит · Компания» in
parts: header, decisions, «Главная», «Каталог (хаб)», «Категории», «Страница
блога», «О нас», «Доставка / гарантии», «Контакты», «Публичная оферта», «Условия
возврата», «Политика ПД» and «Согласие на обработку ПД» with «Проверка согласия
в формах», «Пользовательское соглашение», «Cookie-баннер» (Gate 1 plan),
«Хедер», «Футер», «Thank you page», «404», «Лендинг» done (all 18 cards, drawn
as on live) with the company CTA picker; Tilda codes ✎, «Семантика страницы»,
the product-level CTA picker and image upload done; product scope started — the
shared «категория → позиция» picker, «Стратегическая основа · Продукт/Услуга»
and «Карточка товара» (all eight sections) and «Страница услуги» (nine sections)
with card-level decisions; «Спрос, ценность, позиционирование · Продукт/Услуга»
(«Семантика и спрос» with the metrics import and «Кандидаты из карточки»);
«Сравнение проектов · Продукт/Услуга» (with the competitor photo upload). Gate 2
started (2026-12-06): the company service steps of «Telegram Ads · кабинет»,
«Meta Ads · кабинет и пиксель», «Яндекс Бизнес», the «Google» group (GA4, Search
Console, Google Ads · конверсии) and «Приём заявок» with «Готово» marks; the
«VK» group (community and ads, 26 steps with the live guides, saved cabinet /
pixel / catalog values, fingerprints and step order); product scope: «Посадочная
товара», «Яндекс · Продукт/Услуга» (Метрика, Вебмастер, Директ; goal steps wait
for the goal registry), «События VK Рекламы» and «Сквозная проверка заявки» and
Gate 0 «Не требуется»; «Домен и HTTPS» with the automatic site check
(`crates/integrations`); «Яндекс Директ · кабинет» (Markdown guides, three-way
review); «Яндекс Метрика · Компания» (four sections, lazy-loaded guides, «Не
требуется» on optional steps, saved counter ID / автоцели / Вебвизор / filter
with «Требует повторной проверки»); «Яндекс Вебмастер · Компания» (five steps,
1.1 / 1.2 observation marks with the address recheck; OAuth and the automatic
checks not yet); «Юридическая защита» (jurisdictions, checklist, document
verdicts and «Проверить страницы» — the page HTML marker check, the AI panel
without the run, the test-lead gate); the step editor «Изменить» on the
catalogue services and «Связанные настройки». Checklist:
[domain/04-live-inventory.md](domain/04-live-inventory.md).

**Deliverable:** Gates 1 and 2 usable; Yandex Webmaster connected; site-check
live.

- Migrations:
  `audience_segments, competitors, comparison_criteria, product_comparisons, demand_phrases (+metrics), pain_maps, pain_map_items, unit_economics, unit_calculator_models, page_audit_rows, blog_articles, service_checklists (gate 2 steps with evidence + fingerprint), data_source_bindings, oauth_accounts (encrypted), site_checks`.
- `crates/domain`: Brown calculator, Bergen–Peteraf scoring, unit-economics
  derivations (allowed CPA/CPL/DRR), Gate 2 step resolution («observed problem
  overrides manual mark», fingerprint invalidation, product depends on company).
- `crates/integrations::yandex`: PKCE OAuth, Webmaster API (hosts, verification,
  summary, diagnostics, sitemaps, in-search samples, important URLs, queries
  history, recrawl with quota); account→project binding with proof tickets.
  Tokens encrypted.
- `crates/integrations::site_check`: port `probe` and `diagnose` with identical
  budgets, codes and SSRF rules; `legalTerms` regexes and `cookieSignals`
  (without headless browser).
- `packages/content`: the 26 Metrika/Webmaster/Direct `.md` guides, loaded as
  content.
- Web: Gate 1 company demand (SERP marking), target audience, competitor
  comparison, product demand workspace with XLSX import, product pages with
  block editor and Tilda codes, unit economics with Brown calculator; Gate 2
  step wizards per service, legal checklist per jurisdiction, technical SEO.
- Gate 1 in live order (details in
  [domain/01-gates-0-2.md](domain/01-gates-0-2.md)): company — Стратегическая
  основа (reuse the Gate 0 panel; links open Gate 0), Спрос · Компания,
  Сравнение проектов · Компания (SERP marking per query, competitor types,
  relevance, «НАША КОМПАНИЯ (АВТО)» column), Целевая аудитория · Компания,
  Структура сайта — аудит · Компания with all 17 cards (Главная, Каталог (хаб),
  Категории, Страница блога, О нас, Доставка / гарантии, Контакты, Публичная
  оферта, Пользовательское соглашение, Условия возврата, Политика ПД, Согласие
  на обработку ПД, Cookie-баннер, Хедер, Футер, Thank you page, 404, Лендинг;
  each with «Использование страницы», page model sections + Tilda codes,
  Семантика страницы, Заголовок и описание, SEO-сниппет, Реализовано / Не
  учитывать); product — Стратегическая основа · Продукт, Карточка товара /
  Страница услуги (8 sections), Спрос, ценность, позиционирование, Сравнение
  проектов · Продукт, Юнит-экономика («Источники выбранного продукта»). Also
  done here: Gate 0 platform «Интент» detection and the audit-card links target
  these cards.
- Gate 2 in live grouping: Домен и HTTPS; Яндекс group (Метрика · Компания —
  counted as the units «счётчик» / «цель» ✅, Вебмастер, Бизнес, Директ
  кабинет); VK group (26 steps); Telegram Ads; Meta Ads; Google group (GA4,
  Search Console, Google Ads); Приём заявок (7); Юридическая защита (17);
  product — Посадочная товара (9), Яндекс · Продукт (Метрика, Вебмастер,
  Директ), События VK Рекламы (5), Сквозная проверка заявки (5); «Ранее
  сохранённые разделы» archives (company ✅; product shows none with a product
  selected, as live). Locate «Технический SEO» on live first.
- Project passport additions (live): connecting «Подключение источников данных»
  (Yandex OAuth, token storage, API checks; the cards and guides are done
  2026-12-06). Done (2026-12-06): «Показатели проекта» — evaluation periods per
  scope, metric rows with expected sources, category «Показатели страницы
  категории» (figures come with the data sources).

## Phase 4 — Implementation & Evaluation (weeks 10–14)

**Deliverable:** campaigns planned and approved; Direct/Metrika reports
imported; before/after and decisions computed; tasks and calendar.

- Migrations:
  `campaign_plans, search_builds, rsya_builds, smm_*, product_messaging, five_a_items, paid_social_plans, plan_approvals, ad_campaigns, report_imports, report_rows, period_snapshots (daterange + exclusion), business_links, iterations, comparisons, final_decisions, optimization_cycles, tasks, calendar_events, calendar_suggestions`.
- `crates/domain::evaluation`: the import pipeline from
  [domain/02-gates-3-5.md](domain/02-gates-3-5.md) — header aliases, Direct
  preamble, validation, import axis/key, dedupe/supersede, row identity,
  canonical snapshots, granularity, non-overlap chains, before/after, decision
  rule, optimization-cycle comparison rules, diagnostics. Property tests on
  parsers; golden tests from real anonymised reports. Done (2026-12-06): the
  file import end to end (`evaluation_import` / `evaluation_ledger` /
  `evaluation_view`, `guru_db::evaluation`, preview / commit / delete / data
  routes, the Gate 4 import dialog, history, «Загружено», the nine blocks and
  the Search workspace panels); left: optimisation cycles and diagnostics,
  Metrika API fetching into the same commit. Done 2026-12-06: `crates/jobs`
  (Postgres queue with skip-locked claims, leases, backoff; worker in
  `guru-api serve`; the hourly cleanup as a job) and the Direct report import
  job (passport Direct «Обновить» → `direct_report_import` → the same commit
  with `source = 'api'`; «Последнее обновление»), see TECH.md «Background jobs»
  and integrations/yandex.md «Direct report import».
- `crates/integrations::yandex`: Metrika (counters, stat), Direct (reports with
  201/202 polling as jobs, error-code mapping, int64 ids as strings), Wordstat
  (budget debit before call).
- `crates/domain::implementation`: message review statuses, search build
  forecasts (impressions × CTR × CPC vs allowed CPL/CPA), campaign readiness,
  plan approval snapshots.
- Web: Implementation (message, 5A tools, SMM, campaigns, search/РСЯ builds with
  media upload, approve plan), Evaluation (campaign registry, import wizard,
  snapshots, before/after, decisions, cycles, Search workspace), Journal (tasks
  with recurrence), Calendar (quarter/range views, suggestions).
- Implementation as live shows it: «Что мы доносим до клиента» = 3 stages × 3
  variants (company and product; the older review-question model is not ported;
  company stages, variants, choices and status done 2026-12-06, product the same
  day; «Логика формирования» strategy, sources and the 10-question preliminary
  review done 2026-12-06 for both — «Смысловая основа и согласование», the
  variant «Источник» select, staleness and editor autosave remain), the 12
  company 5A tool blocks (the 11 tool cards done 2026-12-06: service choice,
  statuses, Gate 0 visibility; placed in the content plan as live; «Статьи /
  кейсы» follows its Gate 0 executor, the hand-added «Портфолио / кейсы»
  platform page, done 2026-12-06), «Блог · Компания» (articles as the page
  model, product links; done 2026-12-06 — the product scope and content-plan
  hookup remain), Контент-план «Единый план продвижения» (company done
  2026-12-06: period, priorities, base, progress, directions, activities, tool
  docking; AI format ideas dropped, paid editors and publications remain),
  Визуализация идей контент-плана (company done 2026-12-06: coverage, «Формат /
  активность», quarter goal, unused lists, weekly calendar with bank, filter and
  moves over activities and blog articles; publications and AI ideas remain),
  «Контент-план · Продукт/Услуга» + its visualization (done 2026-12-06: own plan
  per product, paid activities, product message, «Продукт / Услуга · 100%»;
  «Платные инструменты продукта» shell and «Яндекс Директ / Поиск ·
  Продукт/Услуга» done 2026-12-06: groups per JTBD, forecasts, launch checklist,
  plan proposal; AI prompts, strategy / allowed CPA and plan approval remain),
  «Маркетинговый календарь событий» (done 2026-12-06: events with statuses,
  yearly runs and linked tasks, quarterly occasions with plans, holidays, views,
  Gate 5 counts; suggestions and source entries remain — 03), product campaigns
  Директ РСЯ / Мастер кампаний (done 2026-12-06: РСЯ groups per JTBD, ads with
  images and Direct checks, launch with the strategy from the Search forecast,
  volume check and excluded placements; Мастер кампаний campaign card; Metrika
  goals, videos, ad preview and AI prompts remain), VK Таргет (done 2026-12-06:
  the «VK Реклама» row — product context, nine paid-social stages with Gate 0
  sources and values inherited from the card, «Статус этапа», launch buttons,
  CTR / CPL, formats and plan, creative cards, plan / fact — and the «Таргет ·
  VK Реклама» campaign card; organic SMM ideas and the Gate 0 placements list
  wait for their sources) and **VK Ретаргетинг** (document first).
- Evaluation as live shows it. Done (2026-12-06): the page skeleton, company and
  product tool groups (Google, Яндекс, Meta, ВКонтакте, Telegram, Email, Сайт и
  контент, PR, Удержание и рекомендации; Метрика, Яндекс Бизнес, Сбор отзывов
  after them) with Gate 0 visibility, «Не загружено», the export guides,
  Вебмастер «Контроль индексации и позиций» texts, the product-only selector.
  Done (2026-12-06): the active tool card (selection kept per project in the
  browser; guide, import cards, «История импортов», Gate 3 sources, the nine
  «Аналитические разделы» with statuses and empty states, Фактические
  результаты, План и прогноз, План, факт и отклонение) and the «Поиск» Search
  workspace shell (02 «Active tool»). Left: the import pipeline behind
  «Импортировать отчёт» / «Загрузить XLSX» (it fills the registry, snapshots,
  links, journal, before/after, decisions and «Загружено»), Метрика measurement,
  Яндекс Бизнес / Отзывы data.
- Global: «+ Новая задача» from any page — done 2026-12-06 with the task journal
  «Все задачи проекта» (sections, statuses, recurring tasks, order, PDF/CSV; see
  03 «Task journal»). «Источник измеренного результата» as live without reports
  — done 2026-12-06. Left: linking a result to a report snapshot (with
  Evaluation), tasks created from Forecasting / Evaluation.

## Phase 5 — Forecasting & Reports (weeks 15–17)

**Deliverable:** full methodology loop.

- Migrations: `forecasts, forecast_history, learning_loops, report_checkpoints`.
- `crates/domain::forecasting`: engine v3.2 (parameters as fact-or-assumption,
  compute routes, scenarios, P10–P90, probability) and GLL (Beta posterior
  ranges, calibration, diagnosis order, stop rule). Mirrored in
  `packages/domain-ts` for instant client preview with shared golden fixtures.
  Legacy Monte Carlo is **not** ported.
- Reports: six sections; CSV (with formula-injection guard) and PDF
  (server-side, `typst` or headless Chromium in a job). Done 2026-12-06: company
  «Точка отсчёта» (checkpoints of the project name, the primary Gate 0 goal and
  the Gate 2 company readiness; «Текущая цель»; versions; see 03 «Точка отсчёта
  (live 2.3.526)»). Done 2026-12-06: «История развития» (event log
  `report_events`: goal edits, primary goal, journal changes; plus project
  creation, checkpoints, journal fallback), «Динамика результатов», «План,
  прогноз и факт», «Эффективность и факторы» as live without data, «Журнал и
  выводы» with «Действия календаря» and «Отчёт PDF / CSV», and the product
  report (product «Точка отсчёта» with its business goal and Gate 2 units); see
  03 «Report sections (live 2.3.526)». Left: the slices, tables and events that
  read Evaluation facts / forecast history / strategy confirmation / calendar
  history; unit economics in a product checkpoint.
- Web: Forecasting workbench (5A funnel, scenarios, learning loop, audit),
  Reports.
- Forecasting as live shows it: Цель и период, Исходные показатели, «Прогноз
  Aladdin» with probability, «Рекомендации Aladdin» (Проверить / Открыть
  источник / Подтвердить, «Сброс подтверждений»), «После корректировок ·
  совместная модель», 5A stages with per-stage upstream source checklists and
  metrics, Цикл обучения, Прогноз и факт, Источники
  ([domain/02-gates-3-5.md](domain/02-gates-3-5.md)). Done 2026-12-06: company
  «Цель и период» (own forecast period, primary Gate 0 goal) and «Исходные
  показатели» (fields, links and calendar counts; budget / registry / passport
  facts wait for Evaluation and the passport sources), and the company
  «Маркетинговая воронка 5A» A1–A5 «Текущий прогноз» checklists (real upstream
  statuses, facts, links; the sidebar's company steps follow the stages) with
  the «Показатели» rail (no measurements yet); «Прогноз Aladdin», «Рекомендации
  Aladdin» (command panel and per 5A stage, Подтвердить / Сброс подтверждений)
  and «После корректировок» (rule-based; values wait for measurements). Also
  done 2026-12-06: «Объект анализа» and the product scope (goal and period,
  budget from the product goal, product checklist, «Указать бюджет периода» /
  «Уточнить …»), «Цикл обучения» (lock, journal, review, close, knowledge base),
  «Прогноз и факт» (empty: its sources are not ported) and «Источники». «После
  корректировок · совместная модель» and the per-stage «Изменение» rails are
  server-modelled (`forecasting_adjusted`: budget-ceiling correction, projection
  at the corrected budget, change after − before, status), empty until
  measurements exist (live «test» matches, verified 2026-12-06). Values,
  probabilities and Aladdin's volume ranges wait for Evaluation measurements.
- Navigator («Навигатор»): **hidden** in the sidebar (`SHOW_NAVIGATOR` in
  `apps/web-rs/src/routes/shell.rs`) until the end of the project, by the
  product owner 2026-12-06; the work below resumes then. Done 2026-12-06 per
  [domain/navigator-spec.md](domain/navigator-spec.md) — the goal catalog (3
  directions, 38 goals, 76 routes, 230 steps; form, active route with gating,
  «Что требует доработки», localStorage UI state) and «Быстрые маршруты»
  (Компания целиком, Продукт или услуга целиком, the Direct Search route;
  «Следующее действие», ◀ / ▶ / К текущему, «Вне расчёта»),
  `GET /api/projects/{id}/navigator`
  ([domain/05-navigator.md](domain/05-navigator.md)). Also done 2026-12-06: «Что
  мешает готовности · Не хватает:» lists with field / step deep links, Gate 3
  units (company path 61, product path 29 as live), Gate 4 statuses from the
  evaluation card, 27 of the 40 unavailable destinations resolved, the
  Продукт-scope sidebar lists. Left: the 13 unavailable step destinations (05
  «Unavailable addresses»). Gate header exports «Экспорт структуры и контента»,
  «Экспорт всего проекта» — done 2026-12-06 (JSON files from the server, 03
  «Gate header exports»); restore from such a file is not built.

## Phase 6 — Launch & legacy shutdown (weeks 18–19)

- Users start their projects fresh in the new app; no data is migrated from
  legacy.
- Delete `legacy/` once every behaviour we keep is covered by `docs/domain` (git
  history keeps it).

## Cross-cutting workstreams

- **Testing:** domain unit tests from day 1; `sqlx::test` integration tests per
  repository; assess each gate against the documented behavior.
- **Observability:** tracing + request ids from phase 1; error budget dashboards
  before phase 4.
- **Docs:** each phase updates `docs/domain/*` and adds `docs/schema/<table>.md`
  for every JSONB column; ADRs in `docs/adr/` for decisions that change TECH.md.
- **Content:** card instructions and guides move from `seed-data.js`/`.md` into
  `packages/content` with a build-time validator.

## Risks and mitigations

| Risk                                               | Mitigation                                                                                                |
| -------------------------------------------------- | --------------------------------------------------------------------------------------------------------- |
| Hidden behaviour in 99k lines not captured in docs | Doc-first rule; UX review per gate against legacy before coding                                           |
| Yandex API changes / access                        | Integration tests via recorded fixtures (`wiremock`); provider calls isolated in one crate                |
| Report parsing edge cases (real Direct exports)    | Collect anonymised real files early (phase 1); property + golden tests                                    |
| Scope creep from legacy UI details                 | Port behaviours from docs, not screens; UX review per gate before coding                                  |
| Single developer bottleneck                        | Phases are vertical slices; `crates/domain` and `apps/web-rs` can be worked in parallel sessions per gate |

## Definition of done (per phase)

- Migrations applied in CI from empty DB; `sqlx prepare` clean.
- OpenAPI regenerated, TS client committed.
- Domain functions for the phase have tests mirroring formulas in `docs/domain`.
- Verify the phase’s gate workflows against the documented behavior.
- Deployed; a real project exercised end-to-end by a user.

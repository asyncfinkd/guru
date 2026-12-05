# PLAN.md — rewrite plan

Goal: rebuild GURU as a maintainable product — React + Rust + PostgreSQL in one monorepo — **keeping the methodology and the good logic, dropping the accidental complexity**. The legacy app stays frozen in `legacy/` as a reference until phase 6 ends.

Read first: [domain/00-gates-overview.md](domain/00-gates-overview.md), [legacy/problems.md](legacy/problems.md), [TECH.md](TECH.md).

## Principles

1. **Rebuild the product, not the code.** The unit of porting is a *behaviour described in `docs/domain`*, never a legacy function. If a behaviour is not in the docs, write the doc first.
2. **Evidence-first stays.** Unverified ≠ fact; assumptions labelled; NaN never 0; AI never writes unreviewed text.
3. **One source of truth per thing.** Gate order, statuses, readiness rules, prompts, content — each exists once, in a typed, tested place.
4. **Server owns the data.** Postgres is the store; the browser caches. No workspace blob in localStorage.
5. **Thin slices, always shippable.** Every phase ends with something a user can log into and use for real work on real projects.
6. **Delete on purpose.** Everything in [legacy/problems.md](legacy/problems.md) «drop» lists is not ported. Legacy stays importable, not runnable.

## Day 0 — security (independent of the rewrite)

- Delete the Vercel project / disable the 5 serverless functions.
- Rotate Supabase service-role key; export `guru_workspaces` + `guru_workspace_versions` to cold storage; then delete `guru_yandex_tokens`.
- Revoke the OpenAI key. Done in an afternoon; audit demands it «within one to two days».

## Phase 1 — Foundation (weeks 1–2)

**Deliverable:** empty but deployed product with auth, projects list, CI, and the legacy app importable as a blob.

- Monorepo skeleton per [TECH.md](TECH.md): Cargo workspace, pnpm workspaces, Turborepo, docker-compose, justfile, GitHub Actions.
- `crates/domain`: `GateSlug` enum + static gate definitions (slug, display number, title) ported from `gate-order.js` and the legacy→new mapping table.
- `crates/auth`: users, organisations, memberships, cookie sessions, invitation flow. Email via SMTP (mailpit in dev).
- DB migrations: `users, organizations, memberships, projects, project_profiles, workspace_snapshots, legacy_workspaces (project_id, blob jsonb, imported_at)`.
- API: `POST /auth/*`, `GET/POST /projects`, `GET /healthz`, OpenAPI → `packages/api-client`.
- Web: login, projects list, project shell with gate navigation (empty gates), design tokens, i18n wiring.
- `crates/legacy-import` v0: accept a `guru-project-content-v1` export or `*.workspace.json`, run the legacy normalisation chain headless (Node + `vm`, scripted in `tools/legacy-normalize`), store canonical blob in `legacy_workspaces`. Nothing is split yet.
- Deploy: API image + managed Postgres + static web. Real users can log in.

## Phase 2 — Core data model & Gate 0 (weeks 3–5)

**Deliverable:** Starting point gate fully usable; catalog, strategy values, goals, baseline; readiness computed server-side.

- Migrations: `categories, products, product_categories, site_pages, strategy_values (+versions), company_goals, baseline_results, control_fixations, evidence_values, cards (generic card with data jsonb for blocks not yet modelled), ui_preferences, media_assets`.
- `crates/domain::gate0`: scoped value resolution (project → category → product), limits (`GATE0_STRATEGY_LIMITS`), confirmation state machine, block readiness rules, 5A diagnostics.
- API: CRUD for catalog, strategy values with `If-Match`, goals, baseline, platform (fundamental pages, legal pages, infrastructure, channels with item statuses); `GET /projects/:id/readiness` (the «Сейчас» engine for Gate 0 only, extended each phase).
- Web: Gate 0 company and product sections, shared product selector, confirmation UI, version history for offers/CTA, keyword foundation with CSV import (server-side parse via `calamine`/`csv`).
- Importer v1: split `project.*`, `catalogItemsV189`, `productRegistryV185`, `relationsV1`, `gate0ScopedValuesV194`, `companyGoalsV360`, card-7 platform, baseline results into tables. Everything else stays in the blob, visible read-only as «legacy data» in the UI.
- Media: presigned upload to S3; importer strips base64 and uploads.

## Phase 3 — Analytics & Traffic readiness (weeks 6–9)

**Deliverable:** Gates 1 and 2 usable; Yandex Webmaster connected; site-check live.

- Migrations: `audience_segments, competitors, comparison_criteria, product_comparisons, demand_phrases (+metrics), pain_maps, pain_map_items, unit_economics, unit_calculator_models, page_audit_rows, blog_articles, service_checklists (gate 2 steps with evidence + fingerprint), data_source_bindings, oauth_accounts (encrypted), site_checks`.
- `crates/domain`: Brown calculator, Bergen–Peteraf scoring, unit-economics derivations (allowed CPA/CPL/DRR), Gate 2 step resolution («observed problem overrides manual mark», fingerprint invalidation, product depends on company).
- `crates/integrations::yandex`: PKCE OAuth, Webmaster API (hosts, verification, summary, diagnostics, sitemaps, in-search samples, important URLs, queries history, recrawl with quota); account→project binding with proof tickets. Tokens encrypted.
- `crates/integrations::site_check`: port `probe` and `diagnose` with identical budgets, codes and SSRF rules; `legalTerms` regexes and `cookieSignals` (without headless browser).
- `packages/content`: the 26 Metrika/Webmaster/Direct `.md` guides, loaded as content.
- Web: Gate 1 company demand (SERP marking), target audience, competitor comparison, product demand workspace with XLSX import, product pages with block editor and Tilda codes, unit economics with Brown calculator; Gate 2 step wizards per service, legal checklist per jurisdiction, technical SEO.
- Importer v2: Gate 1 and 2 stores.

## Phase 4 — Implementation & Evaluation (weeks 10–14)

**Deliverable:** campaigns planned and approved; Direct/Metrika reports imported; before/after and decisions computed; tasks and calendar.

- Migrations: `campaign_plans, search_builds, rsya_builds, smm_*, product_messaging, five_a_items, paid_social_plans, plan_approvals, ad_campaigns, report_imports, report_rows, period_snapshots (daterange + exclusion), business_links, iterations, comparisons, final_decisions, optimization_cycles, tasks, calendar_events, calendar_suggestions`.
- `crates/domain::evaluation`: the import pipeline from [domain/02-gates-3-5.md](domain/02-gates-3-5.md) — header aliases, Direct preamble, validation, import axis/key, dedupe/supersede, row identity, canonical snapshots, granularity, non-overlap chains, before/after, decision rule, optimization-cycle comparison rules, diagnostics. Property tests on parsers; golden tests from real anonymised reports.
- `crates/integrations::yandex`: Metrika (counters, stat), Direct (reports with 201/202 polling as jobs, error-code mapping, int64 ids as strings), Wordstat (budget debit before call).
- `crates/domain::implementation`: message review statuses, search build forecasts (impressions × CTR × CPC vs allowed CPL/CPA), campaign readiness, plan approval snapshots.
- Web: Implementation (message, 5A tools, SMM, campaigns, search/РСЯ builds with media upload, approve plan), Evaluation (campaign registry, import wizard, snapshots, before/after, decisions, cycles, Search workspace), Journal (tasks with recurrence), Calendar (quarter/range views, suggestions).
- Importer v3: `gate4*`, `gate5`, `gate6Calendar`, `gate7Journal` with name-slug → product_id re-keying.

## Phase 5 — Forecasting, Reports, AI (weeks 15–18)

**Deliverable:** full methodology loop; AI assistance back.

- Migrations: `forecasts, forecast_history, learning_loops, report_checkpoints, ai_jobs, ai_facts`.
- `crates/domain::forecasting`: engine v3.2 (parameters as fact-or-assumption, compute routes, scenarios, P10–P90, probability) and GLL (Beta posterior ranges, calibration, diagnosis order, stop rule). Mirrored in `packages/domain-ts` for instant client preview with shared golden fixtures. Legacy Monte Carlo is **not** ported.
- Reports: six sections; CSV (with formula-injection guard) and PDF (server-side, `typst` or headless Chromium in a job).
- `crates/ai`: LLM client, pipeline (generate → cliché/dash/length filter → 8-criteria review → ≤3 rewrites), all legacy modes/domains/profiles, prompts and schemas as files, jobs with SSE progress, dedupe and cancel, per-project budget.
- Web: Forecasting workbench (5A funnel, scenarios, learning loop, audit), Reports, AI panel on Gate 0 / product card / legal / message / calendar / Search analysis with accept/reject/undo.
- Importer v4: `gate8Forecast`, AI facts.

## Phase 6 — Migration & shutdown (weeks 19–20)

- Import every real project (export from browsers → importer); checksum report per project (counts per entity, unmapped keys listed); fix importer until unmapped = 0 or explicitly accepted.
- Users work in the new app for two weeks with legacy read-only alongside.
- Delete `legacy/` (git history keeps it). Remove `legacy_workspaces` blobs after a final cold export.

## Cross-cutting workstreams

- **Testing:** domain unit tests from day 1; `sqlx::test` integration tests per repository; Playwright smoke per gate per phase; the valuable legacy smokes become Playwright specs (list in [legacy/backend.md](legacy/backend.md) §8).
- **Observability:** tracing + request ids from phase 1; error budget dashboards before phase 4.
- **Docs:** each phase updates `docs/domain/*` and adds `docs/schema/<table>.md` for every JSONB column; ADRs in `docs/adr/` for decisions that change TECH.md.
- **Content:** card instructions and guides move from `seed-data.js`/`.md` into `packages/content` with a build-time validator.

## Risks and mitigations

| Risk | Mitigation |
|---|---|
| Hidden behaviour in 99k lines not captured in docs | Importer diff reports; legacy read-only alongside in phase 6; doc-first rule |
| Yandex API changes / access | Integration tests via recorded fixtures (`wiremock`); provider calls isolated in one crate |
| Report parsing edge cases (real Direct exports) | Collect anonymised real files early (phase 1); property + golden tests |
| Scope creep from legacy UI details | Port behaviours from docs, not screens; UX review per gate before coding |
| AI cost/quality | Budget caps; editor pass with cheaper model first; prompts versioned and evaluated on fixtures |
| Single developer bottleneck | Phases are vertical slices; `crates/domain` and `apps/web` can be worked in parallel sessions per gate |

## Definition of done (per phase)

- Migrations applied in CI from empty DB; `sqlx prepare` clean.
- OpenAPI regenerated, TS client committed.
- Domain functions for the phase have tests mirroring formulas in `docs/domain`.
- Importer maps the phase's legacy keys; unmapped keys listed in the import report.
- Playwright smoke for the phase's gate(s) green.
- Deployed; a real project exercised end-to-end by a user.

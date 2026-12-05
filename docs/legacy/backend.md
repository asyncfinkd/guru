# Legacy backend inventory

Source: `legacy/api/*.js`, `legacy/local-dev-server.js`, `legacy/*.cjs`. This is what exists today; see [PLAN.md](../PLAN.md) for what replaces it.

## Architecture at a glance

Two runtimes share the same `api/*.js` handlers:

| Runtime | What it serves | Status |
|---|---|---|
| Vercel serverless (`vercel.json`, region fra1) | `supabase-test`, `workspace-sync`, `yandex-callback`, `yandex-direct`, `yandex-metrika` | **Dormant.** Frontend no longer calls sync/metrika/direct. Endpoints are unauthenticated and hold the Supabase service-role key (audit finding #1). |
| Local dev server (`local-dev-server.js`, `node:http`, binds `127.0.0.1:3000`) | Static SPA + `/api/*` + dev routes `/__build-id`, `/__live-reload`, `/__guru-save-export`, `/__guru-gpt-fill`, `/__guru-update` | **This is the real backend.** Hard-wired to `localhost:3000` and macOS Keychain. Not deployable. |

Workspaces live in the browser (IndexedDB `guru-workspaces-v1`). There is no server copy in active use.

What the frontend actually calls today:

- `POST /api/yandex-callback?integration=webmaster&phase=api` — Yandex Webmaster/Passport actions
- `POST /api/gpt?mode=site-check` — site diagnostics (NOT GPT; the handler short-circuits)
- `POST/GET /__guru-gpt-fill` — AI fill pipeline (Codex CLI)
- `POST /__guru-save-export` — write export JSON to `~/Downloads`
- `POST /__guru-update`, `GET /__build-id` — multi-tab bundle update protocol

Error conventions are inconsistent: Vercel-era handlers return HTTP 200 + `{ok:false,error}`; everything newer uses real status codes (400/403/409/429/503) with `{ok:false,error,message(ru),retryAfter?}` or `{error,message}`.

## 1. Workspace sync (Supabase PostgREST proxy) — `api/workspace-sync.js`

| Method | Params | Behaviour |
|---|---|---|
| POST | `{project_id, state, base_updated_at='', force=false}` | Preflight RPC `guru_workspace_write_metadata` (fails 503 if archive trigger missing). Conflict check unless `force`: `base_updated_at` vs row `updated_at` compared as instants (`Date.parse`), plus "incoming `state.updatedAt` older than stored". On conflict returns `{ok:false,error:'conflict',cloud_updated_at,cloud_state_updated_at,state}`. Upsert `guru_workspaces` on `project_id`. Success `{ok:true,updated_at}`. |
| GET | `?project_id` | `{ok:true,state,updated_at}` / `not_found` |
| DELETE | `?project_id` | `{ok:true}` |

Schema (`supabase_workspace_setup.sql`, `supabase_workspace_egress_migration.sql`):

- `guru_workspaces(project_id text PK, project_name, workspace_data jsonb, schema_version, updated_at, created_at)`
- `guru_workspace_versions(id identity, project_id, workspace_data, source_updated_at, saved_at)`
- Trigger `guru_workspaces_archive_version` BEFORE UPDATE OF workspace_data, `WHEN old IS DISTINCT FROM new` → inserts OLD into versions.
- RLS enabled with no policies → service_role only.
- Special registry row `project_id = '__guru_project_registry__'`.

**Preserve:** opaque JSONB per project + optimistic concurrency (instant compare) + force + conflict returns cloud state + archive-on-change in same transaction. In Postgres: table + trigger + `SELECT … FOR UPDATE`.

## 2. Yandex integrations

### Legacy Vercel flow (drop)

`api/yandex-callback.js:160-266` (when `integration≠webmaster`), `api/yandex-metrika.js`, `api/yandex-direct.js`.

- OAuth with `client_secret`, **`state = project_id` (no CSRF)**, tokens stored **plaintext** in Supabase `guru_yandex_tokens` (table not in SQL files).
- Metrika: lists counters or returns `{visits, users, pageviews, bounce_rate, avg_duration, goal_reaches, conversion_rate, sources[]}`; caches in `guru_yandex_metrika_cache`.
- Direct: `CAMPAIGN_PERFORMANCE_REPORT` TSV → `{spend, clicks, impressions, ctr, cpc, conversions, cpl}`; 201/202 → `report_queued`; caches in `guru_yandex_direct_cache`.
- No frontend caller.

### Current local Webmaster/Passport flow (preserve the logic)

Core: `yandex-webmaster.cjs` (1236 lines), `yandex-passport.cjs` (1113), `yandex-connections.cjs` (172), `local-keychain.cjs` (51). Wrapper: `api/yandex-callback.js:25-158`.

Phases of `/api/yandex-callback?integration=webmaster&phase=…`:

| Phase | Method | Purpose |
|---|---|---|
| `api` | POST | Action dispatcher. Requires `Origin: http://localhost:3000`, `X-GURU-Webmaster: 1`, JSON, `sec-fetch-site` ≠ cross-site. Body `{action, projectId /^[\w-]{1,180}$/, target (https origin, no IP/port/path), …}`. |
| `launch` | GET | One-time ticket (in-memory, max 128) → `connect` → `start` → 303 to `oauth.yandex.ru/authorize`. |
| `start` | GET | Consumes ticket (2-min TTL), sets HttpOnly SameSite=Lax cookie bound to the flow, PKCE S256, random state → 303 to Yandex. |
| `passport-launch` | GET/POST | Confirm form → 303 to Yandex. |
| `callback` | GET | Verify state + cookie binding (timing-safe), exchange code with `code_verifier`, verify scopes, identify user+host, verify host, store tokens in Keychain, return HTML with `data-guru-oauth-error`. |

Actions: `status | check | configure | connect | data | recrawl | disconnect | passport-status | passport-connect | passport-fetch | passport-discover | passport-bind`. ~70 whitelisted error codes with Russian messages (`yandex-webmaster.cjs:1140-1168`). Responses decorated with `authorizationStatus`, `siteAccessStatus`, `accessDiagnostic`, `launchEpoch`.

Webmaster `data` steps: `s31` in-search samples (paged 100, max 1000; events max 300; summary), `s32` `/important-urls`, `s33` `/search-queries/all/history`. Each → `{status:'data'|'no_statistics'|'connection_error', values, source, checkedAt, coverage}`.

Webmaster `recrawl`: ≤20 same-origin https URLs, reads `/recrawl/quota`, POSTs `/recrawl/queue` per URL, 45s deadline. Per-URL status: `queued | already_queued | quota_exceeded | invalid_url | permission_missing | host_not_verified | not_sent | unknown`.

Passport model (`yandex-connections.cjs`): one account record per source (`webmaster | metrika | direct | wordstat`); project bindings are proof-ticketed (120s) resource claims; a resource bound to another project → `resource_in_other_project`. `passport-fetch` cached 24h (240s for assessments); attempts throttled 60s (2.5s for assessments).

Token handling: refresh when within 60s of expiry, retry once on 401, mark `reauthorize` on `invalid_grant`.

### External Yandex APIs

| API | Endpoints | Auth / limits |
|---|---|---|
| OAuth | `oauth.yandex.ru/authorize`, `/token` | Webmaster: PKCE, no secret. Direct refresh: secret from Keychain. Scopes `webmaster:hostinfo webmaster:verify`, `metrika:read`, `direct:api`. Token must include `refresh_token`, `token_type=bearer`, all scopes. |
| Yandex ID | `login.yandex.ru/info?format=json` | `OAuth <token>` |
| Webmaster v4 | `/user`, `/hosts`, `/hosts/{id}/verification`, `/summary`, `/diagnostics`, `/sitemaps`, `/search-urls/in-search/samples`, `/search-urls/events/samples`, `/important-urls`, `/search-queries/all/history`, `/recrawl/quota`, `/recrawl/queue`, `/pro/serp/…`; downloads from `storage.mds.yandex.net` | 12s timeout, 1 MiB cap per response. 429 + `retryIn`/`Retry-After` clamped 60–3600s. URL export: one outstanding per resource, poll 900s, 26h timeout. |
| Metrika | `api-metrika.yandex.net/management/v1/counters`, `/counter/{id}`, `/stat/v1/data` | `per_page=100` |
| Direct v5/v501 | `/json/v5/{reports,campaigns,ads,clients,agencyclients}`, `/json/v501/{reports,changes}` | Reports `CAMPAIGN_PERFORMANCE`, `AD_PERFORMANCE`, `SEARCH_QUERY_PERFORMANCE`. 201/202 = pending (retry 30–900s). Codes 152/506 or HTTP 429 = rate limit. 54/58/3000/3001 = `direct_access_required`; 513 = `advertiser_outside_account`; 53 = revoked. Sequential report creation. int64 IDs kept as strings. Hard-coded client id `0e01043f75a840678a965001504ba56e`. |
| Cloud Wordstat | `searchapi.api.cloud.yandex.net/v2/wordstat/dynamics` | `Api-Key` + `folderId`. Data capped at `2026-10-07`; ≤90 days; ≤91 results. Per-project request budget debited *before* each call. |

## 3. GPT / AI

### `POST /api/gpt` — drop

OpenAI `gpt-4o-mini`, `max_tokens 1000`, modes `chat | fill`. **No frontend caller.** Only `?mode=site-check` is used, and it is not AI.

### `/__guru-gpt-fill` — the real AI pipeline (`gpt-fill-server.cjs`, 3159 lines)

Transport: spawns **Codex CLI** (ChatGPT subscription, no API key):
`codex exec -C <tmpdir> --skip-git-repo-check --ephemeral --ignore-user-config --sandbox read-only -c model_reasoning_effort=high --output-schema schema.json -o answer.json -` with prompt on stdin. Timeout 480s. Memo cache keyed by sha256(scope, prompt, schema, effort): 16 entries, 4 MiB, 10 min TTL, bypass with `force_refresh`.

Limits: body 1.5 MB, `MAX_FIELDS 80`, `QUALITY_MIN 4`, `REVIEW_ROUNDS 3`, `PROTOCOL 3`.

Modes: `gate0_fill | product_card | gate0_analyze | gate0_improve | gate0_changes | gate0_gaps`. `gate0_improve` dispatches by `domain`:

| domain | purpose |
|---|---|
| `company_content_idea`, `product_content_idea` | content ideas |
| `message_copy` | message copy |
| `marketing_audit` | marketing audit |
| `legal_compliance` | legal review (fetches published legal pages) |
| `project_passport` | passport improve |
| `gate4_optimization` | Direct/search-report evaluation + ad-copy validation |
| `gate7_calendar` | calendar improve |
| `unit_economics` | `complete_plan` / autofill; reads `~/Downloads/GURU-себестоимость-*.json` receipts; web search live |

`product_card`: `phase: analyze | draft`, `action: fill | rework | variant`, `profile: delivery_page | legal_page | blog_hub`.

**Pipeline for `gate0_fill`** (the core idea worth keeping):

1. **Generate.** Model outputs `{facts[], strategy_analysis{data_review, kotler|jobs|jung|bernays:{conclusion, applicability, why}, decisions[{block,decision,why}]}, fields[{id, variants[≤3], why}]}`. Variants must be different strategic hypotheses, not permutations. `format==='keywords'` fields are normalised and skip review.
2. **Deterministic cliché filter** (no model). `CLICHES` regex list: уникальный, (высоко)качественный, премиальный, эксклюзивный, неповторимый, незабываемый, стильный, идеальный, внимание к деталям, каждая деталь, продумано до мелочей, с душой, с любовью, для тех, кто ценит, «не просто…, а…», выразить себя/вкус, индивидуальность, подчеркнуть образ, атмосфера уюта, окунуться, широкий ассортимент, индивидуальный подход, целевая аудитория. `LONG_DASH` (`—` or spaced `–`) is a hard fail. Per-field length limits. Prompt also bans methodology jargon (ценность, архетип, позиционирование, сегмент, УТП) and three adjectives in a row.
3. **Editor review.** Second model call scores each variant on 8 criteria 1–5: `concrete, vivid, persuasive, distinct, strategic, grounded, natural, literate`, returns `chosen`, `issues`, `value`. Pass = all ≥4, no clichés/dashes/length problems.
4. **Rewrite rounds.** Failed → editor's `value` becomes the text, re-reviewed; up to 3 rounds. Still failing → `quality.passed=false`, never written.

Response: `{ok, fields[{id, value, why, quality{scores, issues, cliches?, revised, passed, rounds}}], violations[], facts, analysis, mode, protocol:3, metrics{model_calls, cache_hits, model_ms, total_ms}}`. All explanation strings pass through `noLongDash`.

Client (`gpt-fill.js`): writes only `passed` fields, via the same path as typing (`input` event), source «GPT (Codex)», status «Нужно подтвердить», undo as one group. Rejects responses whose `mode` ≠ request.

Progress: client polls `GET ?progress=<job>` every 1s. Server has a single global progress object with stages + ETA (moving average, assumed 40% rewrite share). Snapshot `{job, known, kind, label, finished, error, elapsed_ms, eta_ms, overdue, percent, step, steps_total, current, done[]}`.

Concurrency: single flight. Identical request key joins in-flight job (`reused_request:true`); different request → 409. Cancel via `{cancel_job, request_scope}` → SIGTERM child, requester gets 499.

## 4. Site check — `POST /api/gpt?mode=site-check` (`site-check.cjs` 918 lines, `site-check-api.cjs`)

Guards: `X-GURU-Site-Check: 1`, localhost host, same-origin. Single flight + 1.5s minimum gap (429 `busy`). Operation id lives 60s (409 `expired_operation`).

**`probe(url)`** — HTTPS/redirect/TLS, policy `public-site-v1`:
- Target: public domain only, no IP/credentials/port; rejects `.localhost .local .internal .lan .home .test .invalid .onion .arpa`; IDN → ASCII.
- **SSRF:** DNS resolved first, connection pinned; private/reserved ranges rejected (IPv4 + IPv6).
- Walks 5 entry variants (target, http/https bare, http/https www); ≤6 hops, ≤20 requests, 20s total, 4s/hop; all must converge on one final HTTPS URL; no downgrade; no off-domain redirect.
- Certificate: validity, SAN match, trust, days left, issuer, fingerprint, protocol.
- Result `{version:1, policy, target, result: passed|failed|unknown, https, certificate, httpCode, redirects, chains[], issues[{code,message,url}], requests, durationMs}`. Codes: `tls_invalid, http_error, redirect_loop, redirect_limit, redirect_target, redirect_wrong, private_address, invalid_domain, timeout, network, request_limit`.

**`diagnose(url, urls, sitemaps, opts)`** — page SEO, policy `public-pages-v1`:
- Budget 80 requests, 30s, 5s/hop, 3 workers, bodies ≤1 MiB.
- robots.txt cached per origin (404/410 = allow all). Sitemaps from robots + saved + `/sitemap.xml`; indexes expanded.
- Per page: HTTP 200 over https, decodable, is HTML, `robots_blocked`, `robots_unknown`, `noindex`/`none` (meta robots/yandex + bot-scoped `X-Robots-Tag`), `canonical_multiple`, `canonical_other`, `html_uncertain`, Tilda project id.
- Per sitemap: `sitemap_unavailable, sitemap_size_limit, sitemap_encoding, xml_format, sitemap_blocked, outside_project_entries, empty_sitemap, maps_unchecked, urls_unchecked, listed_robots_blocked, listed_noindex`.
- Optional `legalTerms`: ~35 regex detectors (personal data, operator, ИНН/ОГРН, contacts, purposes, rights, retention, cookies, 152-ФЗ, consent, GDPR, offer/terms, price, payment, delivery, returns, 14-day, refund).
- Optional `cookieSignals`: consent banners, Metrika/Webvisor, gated scripts; Tilda consent replay in headless Chrome with SHA-256 allow-listed scripts only.

Consumers: Gate 2 technical SEO, Webmaster sitemap/priority-URL steps, company services step 3 (HTTPS, legal checklist, cookie banner). Results are stored only in the browser workspace.

## 5. Dev-only routes

- `/__build-id` — build version text; 503 + `Retry-After` during update apply.
- `/__live-reload` — SSE on `fs.watch` when `LIVE_RELOAD=1`.
- `/__guru-save-export?name=guru-project-*.json` — streams body to `~/Downloads`, no overwrite (`wx`, numbered suffix). No body limit.
- `/__guru-update` (`workspace-update.cjs`) — multi-tab coordination for atomic bundle installs: phases `lock → save → seal → applying → published`, 90s deadline, tab states `idle|editing|locked|waiting|saved|sealed|error|stale`, control token compared timing-safe. Superseded `?v=` assets get 409.
- Static: allow-list by extension; refuses dot-segments, `\ \0 :`, `api/ artifacts/ node_modules/ scripts/`, realpath containment; `Host` must be `localhost:<port>`/`127.0.0.1:<port>` (DNS rebinding).

## 6. Secrets and config

Env: `NEXT_PUBLIC_SUPABASE_URL`, `SUPABASE_SERVICE_ROLE_KEY`, `NEXT_PUBLIC_SUPABASE_PUBLISHABLE_KEY`/`ANON_KEY`, `OPENAI_API_KEY`, `YANDEX_CLIENT_ID`/`SECRET`, `PORT`, `LIVE_RELOAD`, `GURU_CODEX_BIN`. Hand-rolled `.env`/`.env.local` parser.

macOS Keychain (`local-keychain.cjs`): service `com.guru-platform.yandex-webmaster.oauth.v1`, account = sha256(key), base64url JSON via `/usr/bin/security -i`, ≤3800 bytes/line, read-back verify. Holds: OAuth app config, per-project webmaster tokens, passport accounts/bindings/claims, Direct client secret, Wordstat `{folderId, remaining, apiKey}`. **darwin only.**

In-memory state lost on restart: OAuth states (10 min), tickets (2 min, max 20), launch contexts (128), passport caches (48).

## 7. Build and release

- `npm run build` = color policy check → stamp → verify bundle.
- Version `2.3.526+<sha256[:12]>` over all top-level html/css/js. `index.html` gets `?v=` on every local asset; `build-info.js` gets `displayVersion`.
- `verify-build-bundle.mjs`: 15 required assets referenced exactly once with the right version.
- `check-interface-color-policy.mjs`: chromatic colours allowed only on status-marker selectors; exits 1 otherwise.
- Vercel cache headers: `app.js`/`styles.css`/`seed-data.js` → `max-age=0, must-revalidate`; `build-info.js` → `no-cache`.
- `text-integrity.js`: fatal UTF-8 decoder; rejects invalid UTF-8, U+FFFD, unpaired surrogates on input.

## 8. Tests (`legacy/scripts/`, 286 `*-smoke.mjs`)

- 244 drive real Chrome through a hand-written CDP WebSocket client; expect a running dev server + Chrome on fixed ports (9531/9535/9444); write screenshots to `artifacts/`.
- 72 load sources into `node:vm` sandboxes (server units: stub `runCodex`, fake `spawn`, fake fetch, in-memory vault).
- Only 4 have npm scripts. No aggregate runner, no CI, no jsdom/Playwright.
- Audit: 166 copies of the same helper; some test disabled features; depend on author's temp folders.

Worth salvaging as **specifications** (not code): `local-dev-server-security-smoke.mjs` (path traversal/host checks), `yandex-webmaster-oauth-smoke.mjs` (PKCE flow), `workspace-sync-*-smoke.mjs` (conflict semantics), `delivery-complete-ai-smoke.mjs` / `ai-batch-draft-smoke.mjs` (pipeline stage behaviour), `gate2-technical-seo-smoke.mjs` (typical UI flow).

## 9. Security observations

1. CORS `*` + service_role on `workspace-sync` → anyone can read/overwrite/delete any project by `project_id` on Vercel. **Critical.**
2. No auth, no users, no tenant scoping anywhere.
3. Legacy Yandex OAuth: no CSRF, plaintext tokens, anon key fallback for writes.
4. New Webmaster flow is strong (PKCE, cookie binding, tickets, CSP) but tied to localhost + Keychain.
5. Body limits inconsistent: `/api/*` and `/__guru-save-export` unbounded locally.
6. Dev-server hardening and site-check SSRF protection are **good** and should be ported as-is.
7. 41 empty `catch` blocks (audit). Error text from providers leaks via `detail`.

## Preserve vs drop

**Preserve (as behaviour, re-implemented in Rust):**
- Workspace persistence semantics (JSONB, optimistic concurrency, archive trigger, conflict returns cloud state, registry row).
- Yandex: PKCE OAuth, scope verification, refresh/retry/reauthorize, account→project binding with proof tickets, Webmaster s31/s32/s33, recrawl ≤20 + quota, Metrika/Direct report handling incl. pending + error code mapping + int64 as string, Wordstat budget debit, rate-limit deferral, response caching.
- GPT pipeline stage order, exact `CLICHES`/`LONG_DASH` rules, all JSON schemas and prompts (as data files), single-flight + dedupe + cancel, progress/ETA, memo cache, domain/profile dispatch, "unverified never passes".
- Site-check: pinned-DNS fetcher, every budget, robots/sitemap/noindex/canonical logic, legal regexes, cookie signals, single-flight + operation id.
- Build contract `X.Y.Z+12hex` (if update UX kept), UTF-8 strictness, host/static allow-lists if Rust serves the SPA.

**Drop:**
- `api/gpt.js` chat/fill (OpenAI), `api/yandex-metrika.js`, `api/yandex-direct.js`, legacy branch of `yandex-callback.js`, tables `guru_yandex_tokens`/`*_cache`, `supabase-test`, `vercel.json`.
- Supabase PostgREST indirection and 3-shape fallback writes.
- All hot-reload machinery, `.env` parser, wrapper-in-wrapper Webmaster layering.
- macOS Keychain, terminal provisioning scripts, hard-coded `localhost:3000`.
- `/__guru-save-export` to `~/Downloads`, `~/Downloads` receipts, `/__live-reload`, `/__guru-update` harness.
- Codex CLI subprocess transport (replace with hosted LLM API; keep schema-constrained JSON, timeout, cancel).

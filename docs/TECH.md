# TECH.md — stack and engineering rules

Decisions here are binding for all new code. Change them via a PR that edits this file.

## Monorepo layout

```
guru/
├─ apps/
│  ├─ web/                 React SPA (Vite)
│  └─ api/                 Rust HTTP server binary (thin: wiring + config)
├─ crates/
│  ├─ domain/              Pure business logic & types (no IO): gates, readiness, evaluation, forecasting
│  ├─ db/                  sqlx queries, migrations runner, repository traits
│  ├─ http/                axum routers, extractors, error mapping, OpenAPI (utoipa)
│  ├─ auth/                sessions, password hashing, invitations
│  ├─ integrations/        yandex (oauth, webmaster, metrika, direct, wordstat), site-check
│  ├─ ai/                  LLM client, prompts, schemas, pipeline (generate→filter→review→rewrite)
│  ├─ jobs/                background job runner (Postgres-backed queue)
│  └─ legacy-import/       one-shot importer for legacy workspace JSON
├─ packages/
│  ├─ api-client/          TS types + fetch client generated from OpenAPI (never hand-written)
│  ├─ domain-ts/           Pure TS mirrors of client-side calculations (Brown calculator, period algebra, forecasting preview) with golden tests shared with Rust
│  ├─ ui/                  Shared React components (design system)
│  └─ content/             Static methodology content: gate/card definitions, Metrika/Webmaster guides (.md), seasons, cliché list
├─ db/
│  └─ migrations/          sqlx migrations (SQL, forward-only)
├─ docs/                   This folder
├─ legacy/                 Frozen old app. Read-only reference. Never import from it.
├─ Cargo.toml              Cargo workspace
├─ package.json            pnpm workspace root
├─ pnpm-workspace.yaml
├─ turbo.json
├─ docker-compose.yml      postgres, minio (S3), mailpit
├─ .github/workflows/      ci.yml
└─ justfile                task runner (just dev, just test, just migrate …)
```

## Backend — Rust

**Toolchain:** stable Rust (pin via `rust-toolchain.toml`), edition 2024, MSRV = latest stable − 2.

| Concern | Crate | Why |
|---|---|---|
| Async runtime | `tokio` (multi-thread) | standard |
| HTTP | `axum` 0.8 + `tower` + `tower-http` (trace, cors, compression, request-id, timeout, limit) | ergonomic, tower ecosystem |
| DB | `sqlx` 0.8 (postgres, runtime-tokio, tls-rustls, macros, migrate, chrono, uuid, json) | compile-time checked SQL, no ORM magic. `cargo sqlx prepare` output committed (`.sqlx/`) so CI builds offline |
| Serialization | `serde`, `serde_json` | |
| IDs | `uuid` v7 (time-ordered) | sortable, index-friendly |
| Time | `chrono` + `chrono-tz` | project time zones (Europe/Moscow etc.) are domain data |
| Decimal money | `rust_decimal` | never `f64` for ₽ |
| Errors | `thiserror` in libraries, `anyhow` only in `apps/api` main | typed errors map to HTTP in `crates/http` |
| Validation | `validator` + hand-written domain invariants | |
| OpenAPI | `utoipa` + `utoipa-axum` + `utoipa-swagger-ui` (dev only) | single source for TS client |
| Auth | `argon2` (password), `tower-sessions` + `tower-sessions-sqlx-store` (cookie sessions), `subtle` (constant-time compare) | cookie sessions, SameSite=Lax, HttpOnly, Secure; no JWT in browsers |
| Secrets at rest | `aes-gcm` + `hkdf`; master key from env/KMS | OAuth tokens encrypted per row with AAD = account id |
| HTTP client | `reqwest` (rustls, json, stream) | Yandex/LLM/site-check |
| DNS pinning for site-check | `hickory-resolver` + `reqwest` `resolve()` override | port the SSRF protection exactly |
| HTML parsing | `scraper` / `lol_html` | site-check meta robots, canonical |
| XML | `quick-xml` | sitemaps |
| Spreadsheets | `calamine` (read xlsx/xls/csv), `rust_xlsxwriter` (write templates) | replaces SheetJS; server-side parsing |
| CSV | `csv` | |
| Rate limiting | `governor` | per-user and per-provider |
| Background jobs | own small runner on Postgres `FOR UPDATE SKIP LOCKED` (crate `jobs`) | no extra infra; AI jobs, Yandex report polling, imports |
| Object storage | `aws-sdk-s3` (works with MinIO / R2 / S3) | media out of the DB |
| Observability | `tracing`, `tracing-subscriber` (json), `opentelemetry` + `tracing-opentelemetry`, `metrics` + `metrics-exporter-prometheus` | |
| Config | `figment` or `config` + env overrides | one `Config` struct, fail fast |
| Testing | `sqlx::test` (per-test DB), `insta` (snapshots), `proptest` (parsers), `wiremock` (Yandex/LLM stubs), `rstest` | |
| Lint/format | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo deny` (licenses/advisories), `cargo audit` | CI gates |

### Rules
- `crates/domain` has **no** `tokio`, `sqlx`, `reqwest`. Pure functions over plain types. Everything in `docs/domain/*` with a formula lives here with unit tests.
- One error type per crate; `crates/http` maps to a single JSON error shape: `{ "error": { "code": "snake_case", "message": "ru text", "details": {...}, "retry_after": 30 } }` with **real HTTP status codes**. No `200 + ok:false`.
- Every endpoint is documented with `utoipa`; `packages/api-client` is regenerated in CI and the diff must be committed (CI fails otherwise).
- Request body limits on every route (default 1 MiB; uploads via presigned S3 URLs).
- All timestamps `timestamptz` UTC in DB; project time zone applied in domain code.
- Money `numeric(14,2)`; rates `numeric(9,6)`; never float.
- Multi-tenancy: every table has `project_id`; every query is scoped by the caller's membership; enforced in repository layer, tested.
- Optimistic concurrency on mutable aggregates: `version bigint` column; clients send `If-Match`; mismatch → 409 with current state.
- Audit: `workspace_snapshots`/per-table `*_history` via triggers where history matters (strategy values, offers, plan approvals).

## Frontend — React

| Concern | Choice |
|---|---|
| Build | Vite 6, TypeScript strict, SWC |
| Framework | React 19 |
| Routing | TanStack Router (type-safe routes, loaders) |
| Server state | TanStack Query v5 + generated client from `packages/api-client` |
| Local/UI state | Zustand (small, per-feature stores); URL state for filters |
| Forms | React Hook Form + Zod schemas (Zod schemas generated from OpenAPI where possible) |
| Styling | Tailwind CSS v4 + CSS variables tokens; Radix UI primitives; `packages/ui` wraps them |
| Tables | TanStack Table (virtualised for Evaluation rows) |
| Charts | Recharts or visx (small, tree-shaken) |
| i18n | `i18next` with `ru` as the only locale initially; all strings in `packages/content/locales/ru.json` — **no Russian literals in components** |
| Dates | `date-fns` + `date-fns-tz` |
| File import | parsed **server-side**; client uploads to presigned URL then calls `/imports` |
| Tests | Vitest + Testing Library; Playwright e2e against docker-compose stack |
| Lint | ESLint (typescript-eslint, react-hooks, jsx-a11y), Prettier, `knip` (dead code) |

### Rules
- Feature folders: `apps/web/src/features/<gate-slug>/…` mirroring `docs/domain`. No file over ~400 lines; no global `window.*`.
- Components never compute domain logic; they call `packages/domain-ts` or the API.
- Status/readiness come from the API (`GET /projects/:id/readiness`), never recomputed ad hoc in the UI.
- Every user-visible string goes through i18n; keep the legacy Russian wording where it is good.
- Accessibility: keyboard-navigable, labelled inputs, no colour-only status (legacy «color policy» becomes a lint on tokens).

## Database — PostgreSQL 16

- Migrations: `sqlx migrate`, SQL files, forward-only, reviewed. Naming `YYYYMMDDHHMMSS_description.sql`.
- Extensions: `pgcrypto`, `pg_trgm` (search), `btree_gist` (period exclusion constraints).
- Period tables use `daterange` + `EXCLUDE USING gist` where non-overlap is a rule (snapshots per campaign/report kind).
- JSONB only for module bags with no FK semantics; always with a `jsonb_schema_version` column and a documented shape in `docs/schema/`.
- Row-level security is **not** used for app auth (single DB role, app enforces scope) — keep it simple and testable.
- Backups: `pg_dump` nightly + WAL archiving (managed provider). `workspace_snapshots` for user-visible version history.

## AI

- Provider-agnostic trait `LlmClient` in `crates/ai`; first implementation: Anthropic Messages API with structured output (`claude-sonnet-5-5` default, `claude-opus-5-5` for the editor pass if quality demands), fallback adapter for OpenAI-compatible endpoints.
- Prompts and JSON schemas are files under `crates/ai/prompts/` and `crates/ai/schemas/`, loaded at build time (`include_str!`) and versioned; a prompt change is a PR.
- Pipeline stages are separate functions with their own tests using recorded fixtures (`wiremock`).
- Jobs run through `crates/jobs`; progress stored in `ai_jobs.progress jsonb`; client subscribes via SSE `GET /ai/jobs/:id/events`.
- Budget: per-project monthly token cap; every call logged with tokens and cost.

## Integrations

- Yandex OAuth: PKCE, state + cookie binding, scope verification (port from `yandex-webmaster.cjs`). Redirect URI from config. Tokens encrypted in `oauth_accounts`.
- Provider calls go through `crates/integrations` with: timeout, 1 MiB response cap, 429/Retry-After handling, per-provider `governor` limiter, structured error mapping (keep legacy code tables).
- Site-check: port `probe` and `diagnose` with identical budgets and codes; DNS pinning mandatory; never follow redirects off-domain; no headless browser in v1 (cookie-consent replay dropped).
- Report polling (Direct 201/202, Webmaster exports) is a job, not a request.

## Dev workflow

- `just dev` → docker-compose (postgres, minio, mailpit) + `cargo watch -x run` + `pnpm --filter web dev`.
- `just test` → `cargo test --workspace` + `pnpm test`.
- `just gen` → regenerate OpenAPI JSON and TS client.
- Pre-commit: `cargo fmt`, `clippy`, `eslint`, `prettier`.
- Conventional commits; squash merge; `main` protected; every PR needs green CI.

## CI (GitHub Actions)

1. `rust`: fmt, clippy, `cargo sqlx prepare --check`, test with Postgres service, `cargo deny`.
2. `web`: lint, typecheck, unit tests, build, bundle-size budget (initial JS < 300 KB gz).
3. `contract`: regenerate TS client and fail on diff.
4. `e2e` (on main and nightly): Playwright against compose stack.
5. `docker`: build `apps/api` image (distroless), push on tag.

## Deployment (v1)

- API: Docker image → Fly.io or Railway (EU region; Yandex APIs are reachable), 2 instances, health `GET /healthz`, readiness `GET /readyz`.
- DB: managed Postgres (Neon / Supabase-as-Postgres / Fly Postgres), daily backups, PITR.
- Web: static build on Cloudflare Pages or Vercel, API behind same origin via proxy (`/api/*`) to keep cookies first-party.
- Object storage: Cloudflare R2 or S3.
- Secrets: platform secret store; `MASTER_KEY` for token encryption; rotate via key id column.

## Explicit non-goals for v1
- Realtime multi-user editing (optimistic concurrency + conflict UI is enough).
- Offline mode (legacy was offline-only; v1 is online with autosave and local draft recovery in IndexedDB for unsaved text only).
- Supporting the legacy `window.*` plugin style or the `/__guru-update` protocol.

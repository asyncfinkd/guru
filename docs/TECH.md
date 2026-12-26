# TECH.md — stack and engineering rules

Decisions here are binding for all new code. Change them via a PR that edits
this file.

## Monorepo layout

```
guru/
├─ apps/
│  ├─ web-rs/              Leptos SPA (Rust/WASM, Trunk)
│  └─ api/                 Rust HTTP server binary (thin: wiring + config)
├─ crates/
│  ├─ domain/              Pure business logic & types (no IO): gates, readiness, evaluation, forecasting
│  ├─ db/                  sqlx queries, migrations runner, repository traits
│  ├─ http/                axum routers, extractors, error mapping, OpenAPI (utoipa)
│  ├─ auth/                sessions, password hashing
│  ├─ integrations/        yandex (oauth, webmaster, metrika, direct, wordstat), site-check
│  ├─ ui/                  Shared Leptos components
│  └─ jobs/                background job runner (Postgres-backed queue)
├─ packages/
│  ├─ api-client/          TS types + fetch client generated from OpenAPI (never hand-written)
│  └─ content/             Static methodology content: gate/card definitions, Metrika/Webmaster guides (.md), seasons, cliché list
├─ db/
│  └─ migrations/          sqlx migrations (SQL, forward-only)
├─ docs/                   This folder
├─ legacy/                 Frozen old app. Read-only reference. Never import from it.
├─ Cargo.toml              Cargo workspace
├─ package.json            pnpm workspace root
├─ pnpm-workspace.yaml
├─ turbo.json
├─ docker-compose.yml      postgres (minio, mailpit added when needed)
├─ .github/workflows/      ci.yml
└─ justfile                task runner (just dev, just test, just migrate …)
```

## Backend — Rust

**Toolchain:** stable Rust (pin via `rust-toolchain.toml`), edition 2024, MSRV =
latest stable − 2.

| Concern                                                                                                                    | Crate                                                                                                                                                      | Why                                                                                                                                                                                                                                                       |
| -------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Async runtime                                                                                                              | `tokio` (multi-thread)                                                                                                                                     | standard                                                                                                                                                                                                                                                  |
| HTTP                                                                                                                       | `axum` 0.8 + `tower` + `tower-http` (trace, cors, compression, request-id, timeout, limit)                                                                 | ergonomic, tower ecosystem                                                                                                                                                                                                                                |
| DB                                                                                                                         | `sqlx` 0.8 (postgres, runtime-tokio, tls-rustls, macros, migrate, chrono, uuid, json)                                                                      | plain SQL, no ORM. Runtime-checked `query_as` + `FromRow`, every query covered by `sqlx::test` (ADR 0001)                                                                                                                                                 |
| Serialization                                                                                                              | `serde`, `serde_json`                                                                                                                                      |                                                                                                                                                                                                                                                           |
| IDs                                                                                                                        | `uuid` v7 (time-ordered)                                                                                                                                   | sortable, index-friendly                                                                                                                                                                                                                                  |
| Time                                                                                                                       | `chrono` + `chrono-tz`                                                                                                                                     | project time zones (Europe/Moscow etc.) are domain data                                                                                                                                                                                                   |
| Decimal money                                                                                                              | `rust_decimal`                                                                                                                                             | never `f64` for ₽                                                                                                                                                                                                                                         |
| Errors                                                                                                                     | `thiserror` in libraries, `anyhow` only in `apps/api` main                                                                                                 | typed errors map to HTTP in `crates/http`                                                                                                                                                                                                                 |
| Validation                                                                                                                 | `validator` + hand-written domain invariants                                                                                                               |                                                                                                                                                                                                                                                           |
| OpenAPI                                                                                                                    | `utoipa` (not served: no Swagger UI, no `/openapi.json`; `guru-api openapi` writes it for `pnpm gen`)                                                      | single source for TS client                                                                                                                                                                                                                               |
| Auth                                                                                                                       | `argon2` (password), own `sessions` table storing SHA-256 of a random token (ADR 0001)                                                                     | cookie sessions, SameSite=Lax, HttpOnly, Secure; no JWT in browsers                                                                                                                                                                                       |
| Roles                                                                                                                      | `users.role`: `admin` / `user` (migration 20270142)                                                                                                        | `admin` sees and edits every project; `user` only the projects of its own organizations (`guru_db::project_access` / `project_visible`). New accounts are `user`; set with `guru-api set-role --email … --role admin`. `GET /api/auth/me` returns `role`. |
| Secrets at rest                                                                                                            | `aes-gcm` + `hkdf`; master key from env/KMS                                                                                                                | OAuth tokens encrypted per row with AAD = account id                                                                                                                                                                                                      |
| HTTP client                                                                                                                | `reqwest` (rustls, json, stream)                                                                                                                           | Yandex; site-check pages (`diagnose`)                                                                                                                                                                                                                     |
| Site-check `probe` (TLS/redirects) and the legal page check (`legal_pages`: body ≤ 1 MiB, chunked, `encoding_rs` charsets) | `tokio` `lookup_host` (the system resolver, as legacy `dns.lookup`) + `tokio-rustls` (ring, Mozilla roots via `webpki-roots`) + `httparse`, pinned per hop | reqwest cannot describe a certificate it rejects nor hold the request until the certificate passes, which legacy does; the connection goes to the resolved, checked address itself, so no resolver override is needed                                     |
| Text patterns                                                                                                              | `regex` (no lookaround: a trailing `(?!x)` is written `(?:[^x]\|$)`)                                                                                       | legacy `LEGAL_TERMS` markers in `crates/domain`                                                                                                                                                                                                           |
| HTML parsing                                                                                                               | `scraper` / `lol_html`                                                                                                                                     | site-check meta robots, canonical                                                                                                                                                                                                                         |
| XML                                                                                                                        | `quick-xml`                                                                                                                                                | sitemaps                                                                                                                                                                                                                                                  |
| Spreadsheets                                                                                                               | `calamine` (read xlsx/xls/csv), `rust_xlsxwriter` (write templates)                                                                                        | replaces SheetJS; server-side parsing                                                                                                                                                                                                                     |
| CSV                                                                                                                        | `csv`                                                                                                                                                      |                                                                                                                                                                                                                                                           |
| Rate limiting                                                                                                              | `governor`                                                                                                                                                 | per-user and per-provider                                                                                                                                                                                                                                 |
| Background jobs                                                                                                            | own small runner on Postgres `FOR UPDATE SKIP LOCKED` (crate `jobs`)                                                                                       | no extra infra; Yandex report polling, imports, PDF export                                                                                                                                                                                                |
| Object storage                                                                                                             | `aws-sdk-s3` (works with MinIO / R2 / S3)                                                                                                                  | media out of the DB                                                                                                                                                                                                                                       |
| Observability                                                                                                              | `tracing`, `tracing-subscriber` (json), `opentelemetry` + `tracing-opentelemetry`, `metrics` + `metrics-exporter-prometheus`                               |                                                                                                                                                                                                                                                           |
| Config                                                                                                                     | `figment` or `config` + env overrides                                                                                                                      | one `Config` struct, fail fast                                                                                                                                                                                                                            |
| Testing                                                                                                                    | `sqlx::test` (per-test DB), `insta` (snapshots), `proptest` (parsers), `wiremock` (Yandex stubs), `rstest`                                                 |                                                                                                                                                                                                                                                           |
| Lint/format                                                                                                                | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo deny` (licenses/advisories), `cargo audit`                                                         | CI gates                                                                                                                                                                                                                                                  |

### Rules

- `crates/domain` has **no** `tokio`, `sqlx`, `reqwest`. Pure functions over
  plain types. Everything in `docs/domain/*` with a formula lives here with unit
  tests.
- One error type per crate; `crates/http` maps to a single JSON error shape:
  `{ "error": { "code": "snake_case", "message": "ru text", "details": {...}, "retry_after": 30 } }`
  with **real HTTP status codes**. No `200 + ok:false`.
- Every endpoint is documented with `utoipa`; `packages/api-client` is
  regenerated in CI and the diff must be committed (CI fails otherwise).
- Request body limits on every route (default 1 MiB; uploads via presigned S3
  URLs).
- All timestamps `timestamptz` UTC in DB; project time zone applied in domain
  code.
- Money `numeric(14,2)`; rates `numeric(9,6)`; never float.
- Multi-tenancy: every table has `project_id`; every query is scoped by the
  caller's membership; enforced in repository layer, tested.
- Optimistic concurrency on mutable aggregates: `version bigint` column; clients
  send `If-Match`; mismatch → 409 with current state.
- Request log: every `/api` request (GET included) emits one `tracing` event
  after the response (`crates/http/src/request_log.rs`): method, path, status,
  `duration_ms`, request id and `user_id` when signed in; `warn` for 5xx, `info`
  otherwise. For every method except GET it also logs `request_body`: JSON with
  the value of any key containing `password`, `token`, `secret` or `apikey`
  replaced by `***` at any depth, `<N bytes, not JSON>` for other bodies, cut at
  4000 characters. Query strings and manual Gate 4 business-confirmation request
  bodies are never logged. `/healthz`, `/readyz` are not logged. In production
  the JSON lines go journald → Alloy → Loki (`docs/DEPLOY.md`). There is no
  activity table (dropped 2026-12-05).
- Audit: `workspace_snapshots`/per-table `*_history` via triggers where history
  matters (strategy values, offers, plan approvals).

## Frontend — Rust

`apps/web-rs` (`guru-web`) is the Leptos CSR application. It shares the Axum
API's wire contract and the Russian locale. Use the
[pinned historical React reference](DEPLOY.md#historical-react-reference) for
migration-era browser tests and rollback checks.
[The migration plan](../PLAN.MD) tracks acceptance criteria.

| Concern        | Rust frontend                                                                                                                                               |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Framework      | Leptos 0.8.23 CSR and leptos_router 0.8.17, pinned with `Cargo.lock`                                                                                        |
| Build          | Rust stable with `wasm32-unknown-unknown`, Trunk 0.22.3, Tailwind CLI 4.3.5                                                                                 |
| Routing        | `guru_web::router::AppRouter`, canonical route components in `apps/web-rs/src/routes`, same project and gate URLs as React                                  |
| Configuration  | `guru_web::AppConfig` via Leptos context; local requests use browser origin and the Trunk proxy; `GURU_WEB_API_ORIGIN` configures the production API origin |
| Styles         | Shared design tokens, with explicit Tailwind sources for the Rust app and UI crate                                                                          |
| Build identity | Trunk generates a unique build ID per build, shared by the compiled WASM and `/version.json`                                                                |
| Release        | `web-release` Cargo profile optimizes the separate browser artifact for size, preserving existing server build profile                                      |

Install pinned tooling and start the frontend from the `apps/web-rs` directory.
Trunk is available from its
[official releases](https://github.com/trunk-rs/trunk/releases/tag/v0.22.3) or
`cargo install trunk --version 0.22.3 --locked`. Its config pins the compatible
wasm-bindgen, wasm-opt and Tailwind CLI downloads.

```bash
rustup target add wasm32-unknown-unknown
cd apps/web-rs
GURU_API_URL=http://127.0.0.1:58137 node scripts/trunk.mjs serve --port 5187
```

This wrapper configures `/api/` and `/healthz` proxies for the local API. Plain
`trunk serve` uses the default local API at `127.0.0.1:8080`. Use an isolated
API/database as documented below; the two frontends can run on separate ports.
For a production-style static artifact:

```bash
GURU_WEB_API_ORIGIN=https://guru-api.shamiladze.com node scripts/trunk.mjs build
```

The build is written to `apps/web-rs/dist`. Without `GURU_WEB_API_ORIGIN` the
browser's origin is used, which is appropriate for the local proxy. This command
builds artifacts only; no deployment or activation occurs.

Validate the frontend from the workspace root:

```bash
cargo fmt --all --check
cargo clippy --locked -p guru-web --all-targets -- -D warnings
cargo test --locked -p guru-web
cargo check --locked -p guru-web --target wasm32-unknown-unknown
cargo clippy --locked -p guru-web --target wasm32-unknown-unknown -- -D warnings
```

On x86_64 Linux the checksum-pinned CI installer can also install the exact
build tools locally:

```bash
bash apps/web-rs/scripts/install-tools-linux.sh
```

The `Rust web` workflow checks the WASM target and verifies the static release
on PRs and pushes to `main`. It retains the static build, size metrics, and
logs. On pushes to `main`, it publishes the verified build configured with the
production API origin. The API and OpenAPI contract jobs validate the server and
generated clients independently.

Historical browser journeys across Gates 0–6, Gate 1 autosave, and the
[paired visual harness](migration/rust-visual-harness.md) live in the pinned
checkout. Run those commands from that worktree against a disposable API and
database. The archived reports record what was checked during migration.

### Rules

- Feature folders: `apps/web-rs/src/features/<gate-slug>/…` mirroring
  `docs/domain`. No file over ~400 lines; no global `window.*`.
- Components call the API and use shared domain logic for local calculations.
- Status/readiness come from the API (`GET /projects/:id/readiness`), never
  recomputed ad hoc in the UI.
- Every user-visible string goes through i18n; keep the legacy Russian wording
  where it is good.
- Accessibility: keyboard-navigable, labelled inputs, no colour-only status
  (legacy «color policy» becomes a lint on tokens).

## Database — PostgreSQL 16

- Migrations: `sqlx migrate`, SQL files, forward-only, reviewed. Naming
  `YYYYMMDDHHMMSS_description.sql`.
- Extensions: `pgcrypto`, `pg_trgm` (search), `btree_gist` (period exclusion
  constraints).
- Period tables use `daterange` + `EXCLUDE USING gist` where non-overlap is a
  rule (snapshots per campaign/report kind).
- JSONB only for module bags with no FK semantics; always with a
  `jsonb_schema_version` column and a documented shape in `docs/schema/`.
- Row-level security is **not** used for app auth (single DB role, app enforces
  scope) — keep it simple and testable.
- Backups: `pg_dump` nightly + WAL archiving (managed provider).
  `workspace_snapshots` for user-visible version history.

## Integrations

- Yandex OAuth: PKCE, state + cookie binding, scope verification (port from
  `yandex-webmaster.cjs`). Redirect URI from config. Tokens encrypted in
  `oauth_accounts`. Env vars (`YANDEX_*`, `GURU_TOKEN_KEY`, `GURU_WEB_ORIGIN`),
  flow and codes: [integrations/yandex.md](integrations/yandex.md).
- Provider calls go through `crates/integrations` with: timeout, 1 MiB response
  cap, 429/Retry-After handling, per-provider `governor` limiter, structured
  error mapping (keep legacy code tables).
- Site-check: port `probe` and `diagnose` with identical budgets and codes; DNS
  pinning mandatory; never follow redirects off-domain; no headless browser in
  v1 (cookie-consent replay dropped).
- Report polling (Direct 201/202, Webmaster exports) is a job, not a request.

## Background jobs (`crates/jobs`, built 2026-12-06)

- Table `jobs` (`db/migrations/20270146000000_jobs.sql`): `kind`, `payload`
  jsonb, `project_id`, `requested_by`, `dedupe_key`, `status` queued / running /
  done / failed, `run_at`, `attempts` / `max_attempts` (5), `locked_until`,
  `last_error` (a code, never a secret), `note`, `result` jsonb. Not exported
  (`NOT_EXPORTED`).
- `enqueue`: a `dedupe_key` is unique among unfinished jobs; a repeat returns
  the existing job. `claim` processes the worker's registered job kinds with
  `FOR UPDATE SKIP LOCKED`. It marks expired final attempts as `failed` with
  `timeout`, then claims the oldest due job with attempts remaining. A claim
  increments `attempts` and sets `locked_until`. `finish`, `again`, and `fail`
  check the running status and attempt number before updating the row.
- A handler returns `Outcome::Done(result)`, `Outcome::Again { after, note }`
  (poll again; attempts reset) or `JobError::Retry { code, after }` (backoff 30
  s · 2ⁿ capped at 1 h, or `after`) / `JobError::Fatal(code)`. A panic is a
  retry `panic`, a run past the lease a retry `timeout`.
- `Worker` (poll 2 s, lease 5 min, 2 loops) is spawned by `guru-api serve`; on
  shutdown the HTTP server drains first, then the worker finishes its running
  jobs (30 s cap). Handlers that need `AppState` live in `crates/http/src/jobs`
  (`cleanup`, `direct_report_import`).
- `cleanup` (hourly, re-queues itself; scheduled once at start with
  `dedupe_key = cleanup`): expired sessions, expired OAuth states, jobs finished
  more than 30 days ago.

## Dev workflow

- `just dev` → docker compose (postgres) + `cargo run -p guru-api -- serve` +
  Trunk. The [root README](../README.md) lists the individual commands.
- `just test` runs the Rust workspace tests.
- `just gen` → regenerate OpenAPI JSON and TS client.
- Pre-commit: `cargo fmt`, `clippy`, `prettier`.
- Conventional commits; squash merge; `main` protected; every PR needs green CI.

### Local multi-worktree builds

Parallel worktrees on one host may share one `CARGO_TARGET_DIR` (serialised with
`flock` on a lock file) to save disk. Cargo fingerprints workspace crates by
their workspace-relative path and source mtimes, so a build from another
worktree can leave an artifact that Cargo still treats as fresh for your changed
sources. The symptom is a compile error naming items you just added or generated
(e.g. `cannot find type …` from `guru_contracts`). Workaround: `touch` the
changed sources (e.g. `crates/contracts/src/*.rs`, `crates/api-client/src/*.rs`)
before building or testing, or use a dedicated target dir. CI always builds in a
clean target and is unaffected.

## CI (GitHub Actions)

CI runs on pull requests into `main`, pushes to `main`, and manual dispatch.

The web job checks the repository with Prettier. The lockfile and generated API
files are excluded. Run `pnpm format:check` locally or `pnpm format` to apply
the format.

1. `rust` runs fmt, Clippy, and workspace tests against PostgreSQL 16, matching
   production.
2. `web` checks formatting and typechecks the generated TypeScript API client.
   The `Rust web` workflow builds and validates the WASM app and static release.
3. `contract`: regenerate TS client and fail on diff.
4. `docker`: build `apps/api` image (distroless), push on tag.

The Code quality workflow runs Knip across the pnpm workspace and fails on
findings. Run `pnpm quality:knip` locally for diagnostics.

## Deployment (v1)

One VPS (Ubuntu 24.04), shared with other apps, no Docker. Details and commands:
[DEPLOY.md](DEPLOY.md).

- Web: static build served by nginx at `https://guru.shamiladze.com`.
- API: `guru-api` binary as a systemd service on `127.0.0.1:8081`, nginx proxy
  at `https://guru-api.shamiladze.com`. Credentialed CORS for the web origin
  (`GURU_CORS_ORIGINS`); both are subdomains of one site, so `SameSite=Lax`
  session cookies still work.
- DB: the server's native PostgreSQL 16, database and role `guru`.
- TLS: certbot (Let's Encrypt) via the nginx plugin.
- Open signup is on in production (decision 2026-12-05);
  `GURU_ALLOW_SIGNUP=false` turns it off. Rate limiting on auth endpoints is
  still missing.

## Explicit non-goals for v1

- Realtime multi-user editing (optimistic concurrency + conflict UI is enough).
- Offline mode (legacy was offline-only; v1 is online with autosave and local
  draft recovery in IndexedDB for unsaved text only).
- Supporting the legacy `window.*` plugin style or the `/__guru-update`
  protocol.
- **Any AI / LLM features.** The legacy GPT fill, «ИИ» panel and Codex pipeline
  are not ported.

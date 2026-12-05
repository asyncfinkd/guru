# GURU

Marketing operating system: a gated methodology that takes a small business from «starting point» through analytics, traffic readiness, implementation, evaluation and forecasting, with Yandex (Директ / Метрика / Вебмастер) integrations.

This repository is the **rewrite** to React + Rust + PostgreSQL. Start at [docs/README.md](docs/README.md).

```
apps/api            Rust binary (serve | migrate | openapi | create-user)
apps/web            React SPA (Vite)
crates/domain       pure business logic (gates, invariants)
crates/db           Postgres pool, migrations, repositories
crates/auth         passwords, session tokens
crates/http         axum routes, errors, OpenAPI
packages/api-client generated TS client (do not edit schema.d.ts)
packages/content    Russian UI strings and methodology content
db/migrations       SQL migrations
legacy/             previous vanilla-JS app, read-only reference
```

## Run locally

Requirements: Rust stable, Node 22, pnpm 12, Docker.

```bash
cp .env.example .env
```

```bash
docker compose up -d --wait postgres
```

```bash
pnpm install
```

```bash
cargo run -p guru-api -- serve
```

```bash
pnpm --filter @guru/web dev
```

Open http://localhost:5173 and register (signup is enabled by `.env`). With [`just`](https://github.com/casey/just): `just dev`, `just test`, `just lint`, `just gen`.

## Tests

```bash
cargo test --workspace
```

```bash
pnpm --filter @guru/web test
```

Rust integration tests need `DATABASE_URL` (from `.env`) and create a throwaway database per test.

## After changing an endpoint

```bash
pnpm gen
```

Regenerates `packages/api-client/openapi.json` and `schema.d.ts`; CI fails if they are stale.

# ADR 0001 — Phase 1 foundation choices

Date: 2026-12-05 · Status: accepted

## Context

Phase 1 built the monorepo skeleton, auth and projects. A few TECH.md choices
were simplified or deferred to keep the foundation small and testable.

## Decisions

1. **Runtime-checked SQL (`sqlx::query_as` + `FromRow`) instead of compile-time
   macros.** Compile-time macros need a live database or a committed `.sqlx/`
   cache for every build, including `cargo run -- openapi` in the contract job.
   Every repository function is instead covered by `sqlx::test` integration
   tests against a real Postgres (one fresh DB per test). Revisit when query
   count makes typos costly.
2. **Own cookie sessions instead of `tower-sessions`.** A `sessions` table
   stores only SHA-256 of a random 32-byte token; the cookie `guru_session` is
   HttpOnly, SameSite=Lax, Secure in production, 30-day sliding expiry. ~60
   lines, no version coupling with axum, trivial to audit. Expired rows are
   purged hourly.
3. **Tenancy = organizations + memberships.** Registration creates a personal
   organization (owner). Projects belong to an organization; every project query
   joins `memberships`. Invitations are out of scope (decision 2026-12-05).
4. **Signup is off by default** (`GURU_ALLOW_SIGNUP=false`). Production users
   are created with `guru-api create-user`.
5. **Login timing:** unknown emails run a dummy Argon2 verify so they cost the
   same as wrong passwords.
6. **OpenAPI via `utoipa` derive with explicit `paths(...)`** (not
   `utoipa-axum`). The TS client is generated with `openapi-typescript` +
   `openapi-fetch`. CI fails when generated files are stale.
7. **Deferred at Phase 1:** MinIO in compose (Phase 2 media) and rate limiting
   with `governor` (before public deployment).
8. **Versions:** pin framework and database client versions. Upgrade
   deliberately in a separate PR.
9. **pnpm 12** installs the tooling used by the API contract package.

## Consequences

TECH.md is updated to match. Deployment listed in PLAN.md Phase 1 was not built
in this step; see PLAN.md status.

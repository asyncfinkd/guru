# GURU plan

GURU runs a Rust frontend with Leptos and WebAssembly, a Rust API with Axum and
SQLx, and PostgreSQL. The frontend and backend share typed API contracts and
Russian interface content. Domain and product requirements are in
[docs/domain](docs/domain/00-gates-overview.md) and the phased product plan is
in [docs/PLAN.md](docs/PLAN.md).

## Application

- [x] Serve login, registration, projects, passport, Navigator and all seven
      gates through the Rust frontend.
- [x] Route signed-in requests through the Rust API and preserve the existing
      account, project, product, role and authorization model.
- [x] Generate Rust client methods and types from the OpenAPI contract. CI
      verifies the 386 operations and catches stale generated bindings.
- [x] Use Rust for both the production application and the development stack.
      The frontend lives in `apps/web-rs`, the API in `apps/api` and the
      reusable Rust code in `crates`.

## Release

- [x] Publish verified Rust frontend builds automatically from `main`.
      [First automatic release](https://github.com/asyncfinkd/guru/actions/runs/51940111711).
- [x] Verify immutable WASM assets, fresh versions, and safe open-tab updates.
      [Release and operations](docs/DEPLOY.md).
- [ ] Pass the post-cleanup CI build and verify deployment with Rust-only nginx
      routing and rollback to a retained Rust release.
- [ ] Apply the reviewed host configuration and verify the frontend, API, and
      rollback in the authorized deployment window. Retain the current release
      and preceding Rust release through acceptance.
- [ ] Record signed-in production acceptance on the deployed build, covering
      company and product paths and source connections.

## Verification and performance

- [x] Capture the release-candidate interaction and visual evidence. The full
      236-case matrix matched and checks covered all seven gates, reloads,
      history, product selection and isolated accounts.
- [x] Measure the initial payload and representative interactions. The optimized
      experiment reduced the initial payload from 7.743 MB to 2.257 MB gzip, but
      it increased median narrow first-project time from 313 ms to 628 ms under
      the matched fixture.
- [ ] Resolve the initial payload and route latency regressions before accepting
      the performance work. Evaluate real startup, analytics navigation, request
      counts, table rendering, and memory.
- [ ] Complete production acceptance using the release checklist in
      [docs/DEPLOY.md](docs/DEPLOY.md).

## Working on GURU

- Use `just dev` for the local frontend, API and database, `pnpm build` for the
  frontend release, and `just test` for Rust workspace tests.
- Run formatting, Clippy, workspace tests, WASM checks, OpenAPI generation
  checks, and release lifecycle tests before publishing.
- Preserve user data and authorization boundaries. Run mutation fixtures against
  isolated databases.
- Follow the domain specifications for formulas, gate states and Russian UI
  copy. Keep translations and design tokens in `packages/content`.

See [docs/TECH.md](docs/TECH.md) for the architecture and local setup.

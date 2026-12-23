# Scoped Rust query cache (F03.1)

The application owns a single `leptos_fetch::QueryClient` in its root context.
Route components obtain `ApiQueries` from `ApiQueryContext`. Each query is
defined once and keyed by its typed request scope. The library stores successful
values and in-flight requests, deduplicates concurrent fetches, handles stale
reads and inactive-query collection, and exposes reactive observation. The
adapter adds GURU's session generation, error retention, retry and focus rules,
and dependency invalidation. It keeps callback metadata rather than a second
payload store.

## Reference behavior

The React defaults are in `apps/web/src/main.tsx` and `lib/api.ts`. Unit
Economics dependencies are in `features/analytics/unit-economics-autosave.ts`.
The Rust cache preserves these settings.

| Query policy        | Stale time  | Inactive retention | Retries |
| ------------------- | ----------- | ------------------ | ------- |
| Default             | 30 seconds  | 300 seconds        | 3       |
| Current user (`me`) | 300 seconds | 300 seconds        | 0       |
| Gate definitions    | Unlimited   | Unlimited          | 3       |

Browser retries use delays of one, two and four seconds. The native policy unit
tests check the schedule; the deployed frontend uses browser timers. Active
stale queries are considered on window focus or visibility returning to visible.
A failed refresh retains the last confirmed value and exposes the error
separately. A failed query is never fresh, as in React Query: the next window
focus, a new observer or a change to its key reads it again unless a read is
already running (`TypedQuery::refresh_failed`; leptos-fetch itself would keep
the error for the whole stale time). While a query without any data is read
again, React shows its loading state and Rust still the error. A versioned query
rejects data older than the current confirmed server version.

`leptos-fetch` 0.4.10 is pinned. Its local resource and typed query scopes work
with Leptos 0.8.23 and WASM. The library supports query invalidation, stale-time
prefetch, subscriptions and GC. The adapter supplies the application-specific
policies above.
[Library API](https://docs.rs/leptos-fetch/0.4.10/leptos_fetch/).

## Integration

- `use_api_queries()` provides shared typed queries to route components.
- `QueryCache::session_key`, `project_key`, `product_key` and `navigator_key`
  derive scope from the current authenticated session. Company queries have a
  separate key shape from product queries. Optional scope disables observation
  until the required identity is available.
- `observe(move || cache.project_key(project_id.get()))` returns a `QueryView`
  exposing data, error, initial loading and refresh state. A reactive route
  change selects the current cache entry.
- `accept_me` and `clear_session` guard against late authentication outcomes
  using the captured generation. Changing accounts advances the generation and
  cancels old private requests and erases their cached payloads. Previously
  started reads cannot publish private results into the new session. Public gate
  definitions remain cached. Empty old entries are collected normally. This also
  avoids the library's `clear()` race when an updating request is still active.
- Mutations use `mutation_succeeded` with exact family, project or product
  invalidations. Global sidebar invalidation is combined with explicit
  dependencies, avoiding duplicate overlapping invalidations. Unit Economics
  saves seed the confirmed version and invalidate the affected project summary,
  product goal, paid tools, evaluation, forecasting and sidebar.

The typed API now includes `get_navigator`, retaining its optional `product_id`
query parameter. This extends the generator from the initial F02.1 set of 24
operations to 25 operations and 60 schemas. The remaining 361 operations belong
to F02.2, and future feature slices extend the query context with typed keys and
explicit mutation dependencies.

## Reproduction

Use a disposable local API with registration enabled and an empty local
database. The probe creates two synthetic accounts and their own projects.
Configure `GURU_CORS_ORIGINS=http://127.0.0.1:58207` and non-Secure cookies for
this local HTTP fixture. Use the `wasm-bindgen` CLI corresponding to
`Cargo.lock`.

```sh
python3 crates/contracts/generate.py --check
cargo test --locked -p guru-web --lib queries::
cargo clippy --locked -p guru-web --all-targets -- -D warnings
cargo clippy --locked -p guru-web --all-targets --target wasm32-unknown-unknown -- -D warnings
cargo build --locked -p guru-web --example query_probe --target wasm32-unknown-unknown
mkdir -p /tmp/guru-f03-query-browser
wasm-bindgen --target web --out-dir /tmp/guru-f03-query-browser \
  target/wasm32-unknown-unknown/debug/examples/query_probe.wasm
python3 -m http.server 58207 --bind 127.0.0.1 --directory /tmp/guru-f03-query-browser
```

In another terminal, with Playwright Chromium installed:

```sh
GURU_QUERY_BROWSER_ORIGIN=http://127.0.0.1:58207 \
GURU_QUERY_API_ORIGIN=http://127.0.0.1:58206 \
  pnpm --filter @guru/web test:rust-query
```

The probe exercises actual anonymous and authenticated session requests, scoped
project/product observation, duplicate reads, sidebar and Unit Economics
invalidations after an actual save, company/product navigator requests, and
account separation. Additional deterministic local query sources simulate late
old-key responses, retry recovery, failed refresh with retained data, stale
version races and cache collection with a short test retention duration.

### Verification

2026-12-23 (Tbilisi), Chromium 160.0.8195.19, wasm-bindgen 0.2.130, disposable
local Axum API and PostgreSQL. The final cross-origin browser run passed with 30
API requests, including exactly one expected anonymous HTTP 401 and zero other
HTTP failures, transport failures or page exceptions. Two simultaneous project
observers shared one request per project, the same saved Unit Economics version
survived both initial and background read races, and the affected sidebar and
summary each refreshed exactly once. The delayed previous-account read could not
restore data following logout and registration of the second synthetic account.
Both company and product navigator queries returned typed responses. Native and
WASM all-target Clippy and the two native policy and invalidation tests passed.
The regression runs in the existing Rust web CI against its isolated PostgreSQL
and API service.

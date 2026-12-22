# Rust API contracts and transport (F02.1)

The initial vertical slice uses the existing Utoipa OpenAPI 3.1 document as its
wire contract. `guru-contracts` contains the data types and `guru-api-client`
contains the HTTP transport and generated operation methods. The React client
continues to use `packages/api-client/src/schema.d.ts`.

## Generator evaluation

The reference OpenAPI document contains 386 distinct operation IDs, 37 top-level
`oneOf` and six top-level `allOf` schemas. Recursive inventory of schema nodes
also found 973 type arrays containing `null`, 387 nullable `oneOf`, 42 typed
maps and 898 UUID occurrences. Its input money values include decimal strings,
for example `ProjectEconomics.average_check`, and `UnitModel.pricing.actual`
retains text as entered. `UnitCalculation` contains numbers on the existing wire
and those remain `f64` values in the transport. Financial calculation policies
are outside the transport layer. Non-JSON operation groups include
`upload_site_image` and `spreadsheet_rows` (octet-stream requests),
`get_site_image` (WebP), `export_journal_csv` and `export_report_csv` (CSV).
These groups remain part of F02.2.

Evaluated OpenAPI Generator 7.17.0 with Java 21.0.13.1 on the actual document.
The JAR SHA256 was
`25d6bd8273dd2be99979d544b62ea43f0ce1975f1aa582678b5093d1e7fcfce8`.

```sh
java -jar openapi-generator-cli-7.17.0.jar generate \
  -i packages/api-client/openapi.json -g rust -o /tmp/guru-generated \
  --additional-properties=packageName=guru-generated,useSingleRequestParameter=true,hideGenerationTimestamp=true
```

Validation reported 1,381 errors and three warnings, chiefly missing response
descriptions in the Utoipa document. The full retry with validation disabled was
stopped after over five minutes without generating source files. A second probe
used only the actual selected 24 operation paths and their 47 transitively
referenced schemas, retaining the original OpenAPI version and shape. This
completed with validation disabled and generated all 24 methods. Its default
manifest enabled native TLS and UUID v4, and its request methods lacked browser
credential inclusion. It represented defaulted Unit Economics inputs as `Option`
fields, losing the existing legacy deserialization policy, and dates as strings.
`UnitPriceStatus` became eight untagged boxed alternatives. The existing
contract uses a `kind`-tagged enum.

Progenitor currently documents OpenAPI 3.0.x and its 3.1 support issue remains
open. [Project README](https://github.com/oxidecomputer/progenitor),
[3.1 support issue](https://github.com/oxidecomputer/progenitor/issues/1268).

Openapi-to-rust supports 3.1, typed composition, media and operation selection.
Its v0.26.0 source and WASM compilation regression test were inspected. The
generated transport source uses Reqwest and lacks `fetch_credentials_include`.
The GURU session transport and legacy input defaults require adapters. The
alternative was evaluated at source level, without installing its CLI or running
its full GURU generation. [Source](https://github.com/gpu-cli/openapi-to-rust),
[Client generator documentation](https://openapi-to-rust.dev/docs/rust-client-generator).

For F02.1, `crates/contracts/generate.py` is a small deterministic adapter for
the selected operation closure. It uses only Python's standard library and the
workspace `rustfmt`. Unknown selected schema shapes fail generation and require
an explicit typed mapping. The generator verifies uniqueness of all operation
IDs, the selected path/query/header/body/status contract and the schema closure.
It embeds a SHA256 of the selected contract in both output files.

```sh
python3 crates/contracts/generate.py         # regeneration
python3 crates/contracts/generate.py --check # compare tracked files
cargo test --locked -p guru-contracts -p guru-api-client
cargo check --locked -p guru-api-client --lib --target wasm32-unknown-unknown
```

The ten input DTOs used by the Unit Economics calculator are shared directly
from `guru-contracts::unit_model`, with the original `serde`/`ToSchema`
attributes, legacy text coercions, aliases and semantic defaults. `guru-domain`
re-exports its existing names and retains its calculator/validation logic. The
shared schema tests compare all ten `PartialSchema` outputs directly with their
existing OpenAPI components. The remaining selected types and methods are
generated in `crates/contracts/src/generated.rs` and
`crates/api-client/src/operations.rs`.

## Typed client

`ApiClient::new(origin)` accepts an HTTP(S) origin. Browser requests use
`reqwest::RequestBuilder::fetch_credentials_include` with the server's existing
HttpOnly session cookie. Native verification uses a Reqwest cookie jar scoped to
that client and shared by clones. Path segments and query parameters are encoded
using `url::Url`. The JSON methods accept typed requests by reference and
optimistic-concurrency versions as `i64`, serialized to `If-Match`. Empty 204
responses are handled separately. Unexpected successful status codes and invalid
successful JSON have distinct errors. A non-JSON error still retains its status.

`ApiError` exposes `status`, `code`, `server_message`, `details`, retry delay
and authentication state. The delay uses the existing JSON `details.retry_after`
when present, or a numeric `Retry-After` header when visible. An HTTP-date
header is retained as text. Transport and serialization failures are
distinguished. Dropping an in-flight browser future aborts the local fetch via
Reqwest's abort guard. A committed server write may already have succeeded, so
callers must reconcile versioned data instead of treating cancellation as
rollback.

The initial 24 operations cover the following groups.

- Auth – register, login, logout, me.
- Projects – list (include archive), create, get, update
  (rename/archive/restore).
- Shell – gate definitions, sidebar, profile get/save, catalog, product
  selection get/save.
- Catalog – create/rename/delete category; create/update/delete product.
- Unit Economics – company summary, selected product get/save.

The remaining operations are tracked under F02.2. The initial adapter
deliberately rejects unsupported schema shapes. Each migrated feature extends
the generator or shares an existing wire type with contract, native/WASM and
real browser tests.
[F02.2 Unit Economics and project shell increment](rust-economics-contracts.md)
records the current 32-operation set, including typed JSON exports. Other binary
formats and remaining endpoint groups are tracked in F02.2.

## Real API verification

Use a disposable local PostgreSQL database and API with registration enabled.
For a real 403 check, run a second local API against the isolated database with
registration disabled. These tests create a new synthetic account and project.
No external source integrations are needed.

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58202 \
  cargo test --locked -p guru-api-client --test real_api \
  initial_operations_through_real_api -- --ignored --nocapture
GURU_CONTRACT_API_DISABLED_ORIGIN=http://127.0.0.1:58204 \
  cargo test --locked -p guru-api-client --test real_api \
  real_api_forbidden_signup -- --ignored --nocapture
```

The same journey is compiled into a WASM example. With the installed
`wasm-bindgen` CLI matching `Cargo.lock`, build and serve the probe separately
from the API. Configure the API with `GURU_CORS_ORIGINS=http://127.0.0.1:58203`,
registration enabled and non-Secure cookies for this local HTTP fixture only.

```sh
cargo build --locked -p guru-api-client --example browser_probe \
  --target wasm32-unknown-unknown
mkdir -p /tmp/guru-contract-browser
wasm-bindgen --target web --out-dir /tmp/guru-contract-browser \
  target/wasm32-unknown-unknown/debug/examples/browser_probe.wasm
python3 -m http.server 58203 --bind 127.0.0.1 --directory /tmp/guru-contract-browser
```

In another terminal, with the existing Playwright Chromium installed:

```sh
GURU_CONTRACT_BROWSER_ORIGIN=http://127.0.0.1:58203 \
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58202 \
  pnpm --filter @guru/web test:rust-contract
```

The browser test checks the actual cross-origin authenticated API journey, the
cookie's HttpOnly attribute and inclusion in subsequent requests, and verifies
that logout clears the session. Expected 4xx responses are part of the journey.
The native wire tests additionally exercise 429 (retry delay), 500/503, non-JSON
errors, decoding, transport failures and URL encoding without inducing outages
or rate limits on a real API.

### Verification on the reference backend

2026-12-22, PostgreSQL 16 isolated local database, existing reference API
contract, Chromium 160.0.8195.19 and wasm-bindgen 0.2.130. The six native unit
and wire tests passed, including a direct equality check of all ten shared model
schemas. The native real API journey exercised all 24 operations and passed in
3.06 seconds; the signup-disabled API returned the typed 403 error. The real
WASM probe passed on a credentialed cross-origin API (47 requests) and using the
same-origin development-style reverse proxy (47 requests). Both browser runs
confirmed HttpOnly cookies, persisted selection and Unit Economics,
stale-version rejection, and logout, with zero page exceptions or failed
transport. Expected 401/404/409/422 responses were exercised through actual API
requests. Native and WASM Clippy checks passed with warnings denied. The six
existing Unit Economics domain tests passed, including legacy backup and
economic limit calculation tests.

The `contract` CI job continues to regenerate the OpenAPI and TypeScript client,
compare the checked-in TypeScript/schema files and verify the Rust adapter using
`generate.py --check` against the regenerated document.

The full rebuilt API emitted OpenAPI byte-for-byte identical to the tracked
document (SHA256
`6045351e02a27cfb48ca1e58e479b5e35110bb2f3be4c4516b31d01217c9c1e3`). After
restarting the disposable API with that rebuilt binary, the native 24-operation
journey passed again in 3.69 seconds and the cross-origin WASM journey passed
again with 47 API requests.

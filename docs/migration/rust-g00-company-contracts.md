# Gate 0 company planning and brand contracts (F02.2b)

This increment selects the operations used by Gate 0's company goal and
economics, brand purpose, positioning, optional USP and segmentation blocks,
plus the company foundation panel and Gate 0 status. Company offers, keywords,
marketing system and product-specific Gate 0 panels remain separate slices.

| React consumer                                 | Typed operations                                                                                                              |
| ---------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `project-goal.tsx`                             | `list_goals`, `create_goal`, `update_goal`, `make_primary`, `archive_goal`, `restore_goal`, `get_economics`, `save_economics` |
| `brand-purpose.tsx`                            | `get_brand_purpose`, `save_brand_purpose`                                                                                     |
| `positioning.tsx`                              | `get_positioning`, `save_positioning`                                                                                         |
| `usp.tsx`                                      | `get_usp`, `save_usp`, `archive_usp`                                                                                          |
| `segmentation.tsx`                             | `list_segments`, `create_segment`, `update_segment`, `make_segment_primary`, `archive_segment`, `restore_segment`             |
| `starting-point` status and company foundation | `get_status`, `get_company_foundation`                                                                                        |

The 23 selected operations use the existing deterministic generator and typed
transport. No additional schema exceptions are required. The selected closure
now contains 55 of 386 operation IDs and 146 referenced schemas, including the
initial ten shared Unit Model types. The remaining 331 operations stay in F02.2.
Dates use `NaiveDate`, versions use `i64`, and server decimal strings retain the
original precision. The generated mutation responses distinguish JSON and empty
204 success statuses; versioned updates and USP archive retain their original
`If-Match` headers.

## Shared project queries

The root `ApiQueries` exposes `starting_point_status`, `company_foundation`,
`goals`, `economics`, `brand_purpose`, `positioning`, `usp`, and `segments`, all
keyed by the active authenticated `ProjectKey`. Economics, Brand Purpose and
Company Positioning carry monotonically increasing server versions. Goal and
segment lists have per-row versions. USP `current.version` resets to zero when
archived and to one on the next creation, so the complete USP state has no
monotonic-version comparator.

`ApiQueries.invalidate_project(key)` matches `useInvalidateProject` for these
serial React forms. The project-scoped queries are refreshed after completed
save attempts, including conflicts. Their active query observers share the same
cache and scope guards established by F03.1. Feature form controllers remain
part of G00; this increment provides their typed source and mutation transport.

## Verification

The native and WASM probe create a synthetic account and project using the real
API. The journey exercises all 23 selected operations, checks first-opening
seeds, primary switching, archive/restore and archived read-only behavior, goal
and segmentation field validation and version conflicts, save and reread of
company economics and brand fields, and USP archive/recreate with the historic
value retained. It verifies the actual company foundation and status returned by
the backend and denies a second account access to the first project.

The duplicate segment validation test uses the same normalized name for
portability across PostgreSQL fixture collations. The disposable C-locale
instance did not fold Cyrillic case-variant names. The existing backend and its
separate Unicode-case integration test are unchanged by this contract slice.

Use a disposable local API with signup enabled and its existing cookie settings.
The script creates its own account and does not use external data connections.

```sh
python3 crates/contracts/generate.py --check
cargo test --locked -p guru-contracts -p guru-api-client
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
  cargo test --locked -p guru-api-client --test real_api \
  g00_company_operations_through_real_api -- --ignored --nocapture
cargo build --locked -p guru-api-client --example browser_probe --target wasm32-unknown-unknown
mkdir -p /tmp/guru-g00-company-browser
wasm-bindgen --target web --out-dir /tmp/guru-g00-company-browser \
  target/wasm32-unknown-unknown/debug/examples/browser_probe.wasm
python3 -m http.server 58207 --bind 127.0.0.1 --directory /tmp/guru-g00-company-browser
```

In another terminal with Chromium installed, configure the local API to allow
the credentialed origin `http://127.0.0.1:58207`.

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
GURU_CONTRACT_BROWSER_ORIGIN=http://127.0.0.1:58207 \
  pnpm --filter @guru/web test:rust-g00-company-contract
```

The Chromium probe counts the 23 distinct company operation paths and methods,
asserts exact expected 401/404/409/422 responses, and checks for transport or
page exceptions. It runs in the existing Rust web CI with the other typed
contract probes.

2026-12-23, disposable PostgreSQL/API, Chromium 160.0.8195.19. The native real
API test passed in 2.10 seconds. The credentialed browser probe passed with 60
actual API requests and all 23 company operations. Exactly the expected
unauthenticated 401, three resource 404s, six version conflicts and three
validation 422s occurred. There were no unexpected HTTP failures, failed
transports or page exceptions. Native and WASM all-target Clippy and the seven
existing native transport/schema tests passed.

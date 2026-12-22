# Unit Economics and project shell API contracts (F02.2 increment)

The G01C calculator uses the already typed Unit Economics list, selected product
calculation, versioned save, current user, catalog and product selection
operations. The following additional operations cover its actual dependent
components and the project shell actions in F05.2.

| React consumer                                | Typed operation                   |
| --------------------------------------------- | --------------------------------- |
| `unit-economics.tsx` Sources                  | `get_product_foundation`          |
| `customer-lifecycle.tsx` LifecycleSummary     | `get_lifecycle`                   |
| `lead-economic-limits.tsx` LeadEconomicLimits | `get_business`                    |
| `quick-task.tsx` and `journal-query.ts`       | `add_journal_task`, `get_journal` |
| `gate-exports.tsx`                            | `export_gate`, `export_project`   |

The calculator’s product goal plan is already in `ProductUnitEconomics.plan`. A
matching approved advertising plan and its versioned economics are returned by
`BusinessEconomics.approved_plan` and `approved_source` when present. Report
fact hashes and product navigation use the existing typed catalog and product
selection operations and their local anchor conventions.

The deterministic generator now covers 32 of 386 operations and 120 referenced
schemas, including the ten initial shared Unit Model DTOs. F02.2 remains open
for the other 354 operations. The added schema support is restricted to the
observed wire contracts. `BusinessPeriodView` uses `#[serde(flatten)]` for its
existing `BusinessPeriod` and the three optional presentation fields, preserving
the canonical versus historical report variant distinction. Business decimal
values remain strings, sold-product maps have UUID keys, and confirmed legacy
serde defaults match the production business records and journal task creation.
The exported table rows are arbitrary JSON objects by design. Their contents are
represented as JSON maps inside typed export envelopes.

`JsonAttachment<T>` retains the exact pretty-printed JSON bytes, the parsed
schema and an optional server `Content-Disposition`. The frontend can save the
bytes directly and read the project gate count without re-serializing or
reformatting the file. The existing CORS policy does not expose that filename
header cross-origin. The UI uses the existing gate slug and
`guru-project-all.json` fallbacks under that condition, and the server filename
whenever the header is accessible.

## Shared queries

- `product_foundation` uses `ProductKey` and `QueryFamily::ProductFoundation`.
- `lifecycle` uses `LifecycleKey`, the existing company/product identity with an
  optional product ID. `cache.company_product_key` derives it.
- `business` uses `cache.business_key(project, product, variants)`, keeping the
  canonical and report-variant reads distinct. `variants=false` sends no query
  parameter, matching the React business query. Both entries use the Evaluation
  family, so the existing Unit Economics save invalidates them.
- `journal` is project-scoped, and `journal_created` seeds the confirmed server
  journal and invalidates report sections and the shared sidebar as before.

The F03 cache's pending-write handoff now applies to unversioned resources as
well as versioned ones. A confirmed product-selection response supersedes a
pending old GET, canceling its local future and publishing the saved selection.
An identified newer server version still wins when both outcomes are already
ready. The F05.2 controller owns serializing selection writes across views.

## Verification

The seed script uses real local APIs to create its own synthetic account,
project, segment and products, a confirmed Unit Economics calculator with
allowed CPA 800, a dated customer research record, a file-imported Direct report
and exact landing mapping, and a qualified lead with a confirmed paid order and
linked pseudonymous customer. It does not call any Yandex API or alter external
data. The read probe verifies the actual typed source context, known CPL limit
800, confirmed paid order, UUID-keyed sold-product receipts 1500, linked
customer, forecast revenue 2000 and contribution 650, distinct control-product
and company scope results, report variants, journal creation, and both export
attachments. The seed process and read checks use separate API sessions.

Run against a disposable local API with registration enabled. For cross-origin
WASM use a local static server in `GURU_CORS_ORIGINS` and non-Secure cookies for
this local HTTP fixture. The Rust web CI runs the same script and API lifecycle.

```sh
python3 crates/contracts/generate.py --check
cargo test --locked -p guru-contracts -p guru-api-client
cargo clippy --locked -p guru-api-client --all-targets --target wasm32-unknown-unknown -- -D warnings
cargo build --locked -p guru-api-client --example browser_probe --target wasm32-unknown-unknown
mkdir -p /tmp/guru-economics-contract-browser
wasm-bindgen --target web --out-dir /tmp/guru-economics-contract-browser \
  target/wasm32-unknown-unknown/debug/examples/browser_probe.wasm
python3 -m http.server 58207 --bind 127.0.0.1 --directory /tmp/guru-economics-contract-browser
```

In another terminal, with Playwright Chromium installed:

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
GURU_CONTRACT_BROWSER_ORIGIN=http://127.0.0.1:58207 \
  pnpm --filter @guru/web test:rust-economics-contract
```

For native verification, the same seed script writes a new synthetic fixture
file with mode 0600. The output path must not exist and should be outside the
repository. The native test reads that file and uses the same typed operations.

```sh
export GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206
export GURU_ECONOMICS_FIXTURE_OUTPUT=/tmp/guru-economics-contract-fixture.json
GURU_ECONOMICS_SEED_ONLY=1 pnpm --filter @guru/web test:rust-economics-contract
cargo test --locked -p guru-api-client --test real_api \
  economics_support_operations_through_real_api -- --ignored --nocapture
```

2026-12-23, local disposable PostgreSQL/API, Chromium 160.0.8195.19. The native
real API journey passed in 3.05 seconds. Both the credentialed cross-origin and
same-origin browser journeys passed with 19 real API requests each, exactly the
expected unauthenticated 401 and two invalid-resource 404s, zero unexpected HTTP
errors, page exceptions or failed transport. Native and same-origin downloads
confirmed server filenames, while the cross-origin run verified the absent
header and unchanged JSON bytes.

The expanded real query probe passed with 48 API requests, including exactly the
expected initial 401. It checked the four added shared query definitions across
projects and products, separate canonical/variant reads (each refreshed once on
Unit Economics save), a real journal mutation without a duplicate journal read,
and a real unversioned product-selection save superseding a deliberately delayed
old response. Previous-session and stale-version checks also passed. All seven
native transport/schema tests, the two query tests, and native/WASM all-target
Clippy passed with warnings denied. The final native API replay passed in 4.27
seconds including the flattened serialization check.

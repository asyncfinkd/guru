# Gate 0 product strategy, keyword and offer contracts (F02.2c)

This increment selects 37 operations needed by Gate 0's product foundation,
JTBD, product goal, segments and positioning, description review, product USP,
and the shared company/product keywords and offers panels. Product foundation
reads, catalog and selection were already typed. The company marketing system
remains a separate increment.

| React consumer                   | Typed operations                                                                                                                                                                                                                                         |
| -------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Product goal and calculator plan | `get_product_goal`, `save_product_goal`                                                                                                                                                                                                                  |
| JTBD                             | `list_jtbd`, `create_jtbd`, `update_jtbd`, `delete_jtbd`                                                                                                                                                                                                 |
| Product segments and positioning | `get_product_segments`, `save_product_segments`, `get_product_positioning`, `save_product_positioning`, `delete_product_positioning`                                                                                                                     |
| Product description              | `get_product_description`, `save_product_description`, `approve_product_description`                                                                                                                                                                     |
| Product USP                      | `get_product_usp`, `save_product_usp`, `delete_product_usp`                                                                                                                                                                                              |
| Company and product offers       | `list_offers`, `create_offer`, `update_offer`, `list_product_offers`, `list_project_product_offers`, `create_product_offer`, `update_product_offer`, `delete_product_offer`                                                                              |
| Company and product keywords     | `get_keywords`, `add_keyword`, `generate_keywords`, `import_keywords`, `update_keyword`, `confirm_keyword`, `delete_keyword`, `get_product_keywords`, `add_product_keyword`, `generate_product_keywords`, `import_product_keywords`, `set_keyword_owner` |

The selected generator closure now covers 92 of 386 operation IDs and 176
schemas. The remaining 294 operations stay in F02.2. The only new explicit
schema policy is the existing backend `#[serde(default)]` for
`ProductGoalRequest.mode`, which defaults to `Range` on legacy input. Money and
plan quantities remain decimal strings; dates, UUIDs, optional inherited values,
versions and JSON/204 success statuses stay typed and unchanged on the wire.
Keyword generation uses stored strategy text in the backend without requesting
an external source. Import calls send the existing arrays of parsed rows.

## Shared queries

The shared `ApiQueries` adds `product_goal`, `jtbd`, `product_segments`,
`product_positioning`, `product_description`, `product_usp`, `offers`,
`product_offers`, `project_product_offers`, `company_keywords`, and
`product_keywords`. Product-specific queries use `ProductKey`, and company or
aggregate lists use `ProjectKey`. `product_goal` participates in the existing
Unit Economics invalidation, so a saved calculator refreshes the product goal's
order economics. The existing project invalidation method is available for
serial Gate 0 edits.

The versioned product goal, segment selection and description records can use
the confirmed server version comparator. Product positioning and USP can be
deleted and later recreated at version one; their views do not have a
monotonically increasing version. Individual keyword, JTBD and offer rows retain
their `If-Match` versions, while their lists remain unversioned query values.

## Verification

The typed native and WASM probes create a synthetic account, project, two
products and company strategy/segment records through the real local API. The
journey checks weekly and range product goals, preservation of metric-specific
plan values, explicit segment selection and the empty selection error, versioned
JTBD, inherited and own positioning removal, product USP recreation,
company/product offers and aggregate list, keyword generation and import,
confirmed and overlapping product phrases and ownership, and a product approval
followed by a source change. It reads the actual product foundation and checks
second-product and second-account separation. All 37 newly selected operations
are exercised. No external Yandex service is called.

Use a disposable local API with signup enabled. For the browser probe configure
credentialed CORS for `http://127.0.0.1:58207` and non-Secure cookies in the
local HTTP fixture only.

```sh
python3 crates/contracts/generate.py --check
cargo test --locked -p guru-contracts -p guru-api-client
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
  cargo test --locked -p guru-api-client --test real_api \
  g00_product_operations_through_real_api -- --ignored --nocapture
cargo build --locked -p guru-api-client --example browser_probe --target wasm32-unknown-unknown
mkdir -p /tmp/guru-g00-product-browser
wasm-bindgen --target web --out-dir /tmp/guru-g00-product-browser \
  target/wasm32-unknown-unknown/debug/examples/browser_probe.wasm
python3 -m http.server 58207 --bind 127.0.0.1 --directory /tmp/guru-g00-product-browser
```

In another terminal, with Playwright Chromium installed:

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
GURU_CONTRACT_BROWSER_ORIGIN=http://127.0.0.1:58207 \
  pnpm --filter @guru/web test:rust-g00-product-contract
```

The browser test checks every selected HTTP method/path, the expected
401/404/409/422 responses and no unexpected HTTP, page or transport errors. It
runs in the existing Rust web CI along with the other real typed contract
probes. For a same-origin run, serve the same files through a local reverse
proxy that forwards `/api/` to the API and set both origins to the proxy.

2026-12-23, disposable PostgreSQL 16/API, Chromium 160.0.8195.19, wasm-bindgen
0.2.130. The generator check reproduced the committed output (92 operations, 176
schemas). Formatting, native and wasm32 all-target Clippy with warnings denied
for `guru-contracts`, `guru-api-client` and `guru-web`, and their native tests
passed. The native real API test passed in 4.67 seconds. Both the credentialed
cross-origin and same-origin browser probes passed with 81 actual API requests
each and all 37 operations. Exactly the expected unauthenticated 401, one
resource 404, seven version conflicts and two validation 422s occurred, with no
unexpected HTTP failures, failed transports or page exceptions. The F02.2b
company native test and browser probe still pass on the same build.

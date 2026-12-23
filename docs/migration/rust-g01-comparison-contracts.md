# Gate 1 comparison, audience, lifecycle and market contracts (F02.2e)

This increment selects the remaining 25 operations of G01A: «Сравнение проектов
· Компания» and «· Продукт/Услуга», «Целевая аудитория · Компания», the
«Жизненный цикл клиента» save and «Оценка рынка». React reads them in
`company-comparison.tsx`, `product-comparison.tsx`, `audience-view.ts` and its
panel, `customer-lifecycle.tsx` and `market-assessment.tsx`. The lifecycle read
was already typed, and the demand blocks were typed in F02.2d. Every G01A
operation is now typed. The G01B site audit and its semantics are separate.

| React consumer     | Typed operations                                                                                                                                                                                                               |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Company comparison | `get_company_comparison`, `add_company_competitor`, `update_company_competitor`, `remove_company_competitor`, `finish_company_search`, `set_company_competitor_found`, `set_company_search_phrase`                             |
| Product comparison | `get_product_comparison`, `add_product_competitor`, `update_product_competitor`, `delete_product_competitor`, `set_product_competitor_found`, `finish_product_phrase`, `set_product_own_answer`, `set_product_phrase_selected` |
| Target audience    | `get_target_audience`, `add_audience_segment`, `update_audience_segment`, `approve_audience_offer`, `duplicate_audience_segment`, `link_audience_segment`, `remove_audience_segment`                                           |
| Lifecycle, market  | `save_lifecycle`, `get_market`, `save_market`                                                                                                                                                                                  |

The selected generator closure now covers 138 of 386 operation IDs and 264
schemas. The remaining 248 operations stay in F02.2. The new explicit schema
policies are the existing backend `#[serde(default)]` fields of
`AudienceApproveInput.reason`, `CompetitorAddInput.name` and `.title`,
`CompetitorUpdateInput.value`, and the optional texts, CTAs, image and
`without_landing` of `ProductCompetitorInput`. Each was checked against the
route's request struct. The company and product competitor types are distinct
enums (`Kind` and `ProductCompetitorKind`). The lifecycle save sends `If-Match`,
and the lifecycle and market operations take the optional `product_id` scope.
Market estimates and money stay decimal strings, and dates stay typed. None of
these operations calls an external search or Yandex service.

## Shared queries

The shared `ApiQueries` adds `company_comparison` and `target_audience`
(`ProjectKey`), `product_comparison` (`ProductKey`) and `market` (`MarketKey`,
the company/product scope also used by lifecycle). They use the new
`CompanyComparison`, `ProductComparison`, `TargetAudience` and `Market` query
families. None of these views has a version. Their writes return the refreshed
view, except that competitor creation returns its id and the product competitor
removal returns 204. Lifecycle entries keep their `If-Match` versions in the
existing `lifecycle` query. The comparison phrases share relevance with demand,
and approving an audience offer writes the Gate 0 offer. Callers should
therefore use the existing project invalidation after these writes.

## Verification

The typed native and WASM probes create a synthetic account and project, a
product, two company segments, a Gate 0 offer linked to one of them, a company
demand phrase and a product JTBD phrase. All 25 operations are exercised.

- **Company comparison:** adding a competitor, then the same domain again
  (`already`), plus unknown phrase, invalid domain and missing name errors. Also
  covered: a text and type edit, the missing field error and an unknown
  competitor 404. Relevance and selection are shared with company demand; the
  journey also unmarks and re-marks a found competitor, finishes the phrase and
  removes a competitor (a second removal is a 404).
- **Product comparison:** adding a full competitor, then the same domain again,
  and reusing the data of a company competitor. Also covered: adding without a
  landing page, the incomplete form and unknown phrase errors, and a combined
  edit of name, price cleaning, CTAs, type, similarity, a stage-1 answer and a
  note. It confirms that stage 2 does not apply to a substitute. Then: invalid
  field and answer errors, an unknown competitor 404, found/finish/selected, our
  stage-2 answer and the stage-1 refusal, and removal with a repeated 404.
- **Target audience:** a portrait linked to the segment with the Gate 0 offer,
  the taken-segment error, an unlinked portrait, a need edit, and the refusal to
  edit a linked offer in the portrait. Approving a new unified offer records the
  portrait's need in the history and updates the Gate 0 offer. Also covered: the
  empty value and no-offer errors, linking and the taken link, duplication and
  removal with a repeated 404.
- **Lifecycle:** company research saved at version 0, a stale `If-Match` 409
  with the current version, an update, the invalid research error, and separate
  product-scope research with a product JTBD.
- **Market:** a company assessment saved and reread unchanged, the SAM above TAM
  error, a product-scope assessment and an unknown product 404.
- **Access:** logout 401 and second-account 404s.

Use a disposable local API with signup enabled. For the cross-origin browser
probe configure credentialed CORS for `http://127.0.0.1:58207` and non-Secure
cookies in the local HTTP fixture only.

```sh
python3 crates/contracts/generate.py --check
cargo test --locked -p guru-contracts -p guru-api-client
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
  cargo test --locked -p guru-api-client --test real_api \
  g01_comparison_operations_through_real_api -- --ignored --nocapture
cargo build --locked -p guru-api-client --example browser_probe --target wasm32-unknown-unknown
mkdir -p /tmp/guru-g01-comparison-browser
wasm-bindgen --target web --out-dir /tmp/guru-g01-comparison-browser \
  target/wasm32-unknown-unknown/debug/examples/browser_probe.wasm
python3 -m http.server 58207 --bind 127.0.0.1 --directory /tmp/guru-g01-comparison-browser
```

In another terminal, with Playwright Chromium installed:

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
GURU_CONTRACT_BROWSER_ORIGIN=http://127.0.0.1:58207 \
  pnpm --filter @guru/web test:rust-g01-comparison-contract
```

The browser test checks every selected HTTP method/path, the exact expected
401/404/409/422 responses and no unexpected HTTP, page or transport errors. It
runs in the existing Rust web CI along with the other real typed contract
probes. For a same-origin run, serve the same files through a local reverse
proxy that forwards `/api/` to the API and set both origins to the proxy.

2026-12-23, disposable PostgreSQL 16/API, Chromium 160.0.8195.19, wasm-bindgen
0.2.130. The generator check reproduced the committed output (138 operations,
264 schemas). Formatting, native and wasm32 all-target Clippy with warnings
denied for `guru-contracts`, `guru-api-client` and `guru-web`, and their native
tests passed. The native real API test passed in 2.91 seconds. Both the
credentialed cross-origin and same-origin browser probes passed with 89 actual
API requests each and all 25 operations. Exactly the expected unauthenticated
401, ten resource 404s, one version conflict and nineteen validation 422s
occurred, with no unexpected HTTP failures, failed transports or page
exceptions. The F02.2b, F02.2c and F02.2d native tests and browser probes still
pass on the same build.

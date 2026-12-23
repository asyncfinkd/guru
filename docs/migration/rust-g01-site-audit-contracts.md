# Gate 1 site audit: product pages and page semantics contracts (F02.2f1)

This increment starts G01B «Аудит сайта». It types the full `SiteAudit` view and
the 20 writes behind «Карточка товара», «Страница услуги», their card-level
decisions and «Семантика страницы». React reads them in `site-audit.tsx`,
`site-audit-product.tsx` and `site-audit-product-parts.tsx`,
`site-audit-service.tsx` and `site-audit-semantics.tsx`. The remaining G01B
operations (company cards, cases, links, categories, landing pages, cookie,
Tilda codes and image upload) are [F02.2f2](rust-g01-site-pages-contracts.md).

| React consumer  | Typed operations                                                                                                                                                                                                                                            |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Site audit view | `get_site_audit`                                                                                                                                                                                                                                            |
| Product card    | `add_product_page`, `set_product_page_field`, `add_product_page_photos`, `set_product_page_main_photo`, `remove_product_page_photo`, `add_product_page_condition`, `set_product_page_condition`, `remove_product_page_condition`, `copy_product_page_block` |
| Confirmations   | `set_product_page_decision` (per section), `set_product_card_decision` (per card kind)                                                                                                                                                                      |
| Service page    | `add_service_page`, `set_service_page_field`, `set_service_page_needed`                                                                                                                                                                                     |
| Page semantics  | `set_page_semantics`, `preview_page_semantics_import`, `import_page_semantics`, `analyze_page_semantics`, `get_page_semantic_sources`, `pick_page_semantic`                                                                                                 |

The selected generator closure now covers 159 of 386 operation IDs and 357
schemas; 227 operations stay in F02.2. `SiteAudit` pulls in every block view
(home, hub, categories, blog, delivery, landing, header, footer, cookie, the
generic pages, products, services, semantics and Tilda), so the f2 writes add no
new view schemas.

## Generator policies

- **Schema defaults:** the only optional non-null fields in the closure are
  `Case.title`, `Case.category` and `Case.result`. Each has `#[serde(default)]`
  on `guru_domain::site_audit::Case`, so they are listed in `DEFAULT_FIELDS`. No
  other policy was needed.
- **Enum path segments:** the card decision and section decision routes take
  `ProductCardKind` and `ProductPageSection` in the path (the f2 routes use
  `AuditCard`). The generator now accepts a required path parameter whose schema
  is a referenced string enum and writes its exact wire value with the generated
  `as_str()`. These are the same kebab-case/snake_case values the backend `Path`
  extractors deserialize.
- **Query:** `get_page_semantic_sources` takes the required `page` query
  (`product:<id>` or `service:<id>`) as `&str`, the only new query shape.

The binary site image routes (`upload_site_image` and `get_site_image`) are not
selected. The product page photo operations take the image reference that upload
returns (`/api/projects/<project>/site-images/<image>#<name>`); the backend
parses that reference and keeps the name, so the probe uses well-formed
synthetic references and never uploads bytes.

The F02.2d `g01_demand` journey no longer sends a raw request to create
«Карточка товара»: it calls typed `add_product_page` and checks that the page
appears in `SiteAudit.products`.

## Shared queries

`ApiQueries` adds `site_audit` (`ProjectKey`, the new `SiteAudit` query family).
Every write here returns the refreshed `SiteAudit` and has no version, so a
panel can replace the query value with the response. Semantic sources are read
on demand when the «Выбрать из «Семантики и спроса»» dialog opens, so they have
no shared query. Product demand writes can change a product page's semantics and
the reverse, so callers should keep using the project invalidation after these
writes.

## Verification

The typed native and WASM probes create a synthetic account and project with two
goods products and one service. All 21 operations are exercised.

- **Audit read:** which products get «Карточка товара» and which get «Страница
  услуги», and 404s for adding a page of the wrong kind.
- **Product card:** a new page with its default final CTA and two conditions;
  field edits, the unknown key, invalid value and non-image photo errors, a
  named «Смысл товара» photo and an unknown product 404.
- **Gallery:** two photos added (the first becomes main), the non-image and
  more-than-four errors, a main photo change and unknown main 404, and removal
  (main falls back) with a repeated 404.
- **Conditions:** add, title and description edits, the unknown key error, an
  unknown condition 404 and removal with a repeated 404.
- **Copy:** «Доставка» copied from another product's page; copying from the same
  page and from an empty «Смысл товара» are refused, and an unknown source is
  a 404.
- **Confirmations:** a section set to «Не учитывать», another confirmed as
  «Реализовано» (a published snapshot of the section), the first reset, an
  unknown product 404, and the card-level decisions of both card kinds.
- **Service page:** add, «Страница нужна», a field edit, the unknown key error
  and unknown product 404s.
- **Semantics:** an edit that drops blanks and repeats, the unknown page error
  and unknown product 404, import previews of a plain list and the ГУРУ format,
  add and replace imports, the empty import error, text analysis and an unknown
  service 404. Then the product's «Семантика и спрос» phrases: a rated phrase is
  offered and a phrase marked «Не релевантна» is counted but not offered. The
  card page error, a pick that records the link, a repeated pick that keeps one
  row, the linked state, and both refused picks.
- **Access:** logout 401 and second-account 404s.

Use a disposable local API with signup enabled. For the cross-origin browser
probe configure credentialed CORS for `http://127.0.0.1:58207` and non-Secure
cookies in the local HTTP fixture only.

```sh
python3 crates/contracts/generate.py --check
cargo test --locked -p guru-contracts -p guru-api-client
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
  cargo test --locked -p guru-api-client --test real_api \
  g01_site_audit_operations_through_real_api -- --ignored --nocapture
cargo build --locked -p guru-api-client --example browser_probe --target wasm32-unknown-unknown
mkdir -p /tmp/guru-g01-site-audit-browser
wasm-bindgen --target web --out-dir /tmp/guru-g01-site-audit-browser \
  target/wasm32-unknown-unknown/debug/examples/browser_probe.wasm
python3 -m http.server 58207 --bind 127.0.0.1 --directory /tmp/guru-g01-site-audit-browser
```

In another terminal, with Playwright Chromium installed:

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
GURU_CONTRACT_BROWSER_ORIGIN=http://127.0.0.1:58207 \
  pnpm --filter @guru/web test:rust-g01-site-audit-contract
```

The browser test checks every selected HTTP method/path, the exact expected
401/404/422 responses and no unexpected HTTP, page or transport errors. It runs
in the existing Rust web CI along with the other real typed contract probes. For
a same-origin run, serve the same files through a local reverse proxy that
forwards `/api/` to the API and set both origins to the proxy.

2026-12-23, disposable PostgreSQL 16/API, Chromium 160.0.8195.19, wasm-bindgen
0.2.130. The generator check reproduced the committed output (159 operations,
357 schemas). Formatting, native and wasm32 all-target Clippy with warnings
denied for `guru-contracts`, `guru-api-client` and `guru-web`, and their native
tests passed. The native real API tests for G01 site audit, demand (now with the
typed product page step) and comparison passed together in 6.5 seconds. Both the
credentialed cross-origin and same-origin browser probes passed with 77 actual
API requests each and all 21 operations. Exactly the expected unauthenticated
401, seventeen resource 404s and fourteen validation 422s occurred, with no
unexpected HTTP failures, failed transports or page exceptions. The G01 demand
probe passed both ways with its typed fixture (67 requests), and the initial,
F02.2b, F02.2c and F02.2e probes still pass on the same build.

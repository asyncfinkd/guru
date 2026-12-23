# Gate 1 company and product demand contracts (F02.2d)

This increment selects the 21 operations behind Gate 1's «Спрос · Компания» and
«Семантика и спрос · Продукт/Услуга» blocks, including the product's «Кандидаты
из карточки» panel. React reads them in `company-demand.tsx`,
`product-demand.tsx`, `product-demand-import.tsx` and
`product-card-candidates.tsx`. The comparison panels also write the product
demand relevance shared with this block. Product/company comparison, target
audience, lifecycle save and market assessment are the next G01A increment. The
site audit and its semantics (G01B) are separate.

| React consumer  | Typed operations                                                                                                                                                                                                                                                                                                                                                                               |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Company demand  | `get_company_demand`, `set_company_wordstat`, `set_company_demand_metric`, `add_company_demand_keyword`, `remove_company_demand_keyword`, `import_company_demand`                                                                                                                                                                                                                              |
| Product demand  | `get_product_demand`, `set_product_wordstat`, `set_product_demand_metric`, `add_product_demand_phrase`, `rename_product_demand_phrase`, `move_product_demand_phrase_to_candidates`, `set_product_demand_assignment`, `set_product_demand_relevance`, `add_product_demand_phrase_to_page`, `set_product_demand_not_relevant`, `remove_product_demand_phrase_from_page`, `import_product_demand` |
| Card candidates | `add_card_candidate`, `generate_card_candidates`, `import_card_candidates`                                                                                                                                                                                                                                                                                                                     |

The selected generator closure now covers 113 of 386 operation IDs and 215
schemas. The remaining 273 operations stay in F02.2. The only new explicit
schema policy is the existing backend `#[serde(default)]` for
`ProductDemandRelevanceInput.not_relevant`. Metric values stay as the typed
strings the server stores and totals. Wordstat observations carry typed dates
and counts that the server validates. Import calls send the existing arrays of
parsed rows, and none of these operations calls an external Yandex service.

## Shared queries

The shared `ApiQueries` adds `company_demand` (`ProjectKey`) and
`product_demand` (`ProductKey`), with the new `CompanyDemand` and
`ProductDemand` query families. Neither view has a version: every write returns
the whole refreshed view, so a write can replace the cached value directly. Some
product demand writes also change other project data. «Компания» assignment adds
a confirmed company keyword and fills its company metrics, and card candidates
are product keywords. Callers should use the existing project invalidation after
these writes.

## Verification

The typed native and WASM probes create a synthetic account, a project, a
product with a set continuum and one without, and two JTBD. The company journey
covers adding and the duplicate-key error, a metric and an unknown key, a
Wordstat observation with a mismatched phrase error and clearing, a metrics file
with a non-list phrase and footer, the empty file error, and removal, including
the second removal 404. The product journey checks a Gate 0 phrase's sources,
the no-type and no-page `page_blocked` states, card actions without a card page,
adding, renaming, duplicate and empty phrase errors, metrics, Wordstat,
relevance and its preserved rating under «Не релевантна», additional JTBD and
company assignments with their company metric transfer, invalid buckets, and a
metrics import into an additional JTBD that creates a «Новая из импорта» phrase.

«Карточка товара» belongs to the untyped site audit. The probe therefore creates
the product page with one plain fixture request, after approving a product
description through the typed G00 operation so the card has text. It then covers
card candidate generation, the empty manual phrase, a GURU-format import that
skips the product's Gate 0 phrase, «→ На страницу» and its removal, and «×» to
the candidates with the later metric of the parked phrase. Finally it checks an
unknown product 404, logout 401, and second-account 404s. All 21 operations are
exercised.

Use a disposable local API with signup enabled. For the cross-origin browser
probe configure credentialed CORS for `http://127.0.0.1:58207` and non-Secure
cookies in the local HTTP fixture only.

```sh
python3 crates/contracts/generate.py --check
cargo test --locked -p guru-contracts -p guru-api-client
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
  cargo test --locked -p guru-api-client --test real_api \
  g01_demand_operations_through_real_api -- --ignored --nocapture
cargo build --locked -p guru-api-client --example browser_probe --target wasm32-unknown-unknown
mkdir -p /tmp/guru-g01-demand-browser
wasm-bindgen --target web --out-dir /tmp/guru-g01-demand-browser \
  target/wasm32-unknown-unknown/debug/examples/browser_probe.wasm
python3 -m http.server 58207 --bind 127.0.0.1 --directory /tmp/guru-g01-demand-browser
```

In another terminal, with Playwright Chromium installed:

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
GURU_CONTRACT_BROWSER_ORIGIN=http://127.0.0.1:58207 \
  pnpm --filter @guru/web test:rust-g01-demand-contract
```

The browser test checks every selected HTTP method/path, the exact expected
401/404/422 responses and no unexpected HTTP, page or transport errors. It runs
in the existing Rust web CI along with the other real typed contract probes. For
a same-origin run, serve the same files through a local reverse proxy that
forwards `/api/` to the API and set both origins to the proxy.

2026-12-23, disposable PostgreSQL 16/API, Chromium 160.0.8195.19, wasm-bindgen
0.2.130. The generator check reproduced the committed output (113 operations,
215 schemas). Formatting, native and wasm32 all-target Clippy with warnings
denied for `guru-contracts`, `guru-api-client` and `guru-web`, and their native
tests passed. The native real API test passed in 2.66 seconds. Both the
credentialed cross-origin and same-origin browser probes passed with 67 actual
API requests each and all 21 operations. Exactly the expected unauthenticated
401, six resource 404s and thirteen validation 422s occurred, with no unexpected
HTTP failures, failed transports or page exceptions. The F02.2b and F02.2c
native tests and browser probes still pass on the same build.

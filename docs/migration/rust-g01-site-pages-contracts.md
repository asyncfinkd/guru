# Gate 1 site audit: company cards, categories, landing, cookie and media contracts (F02.2f2)

This increment types the rest of G01B «Аудит сайта»: the writes behind the
company page cards, «Кейсы», «Пагинация + перелинковка», categories, landing
pages, the cookie banner and Tilda codes, plus the image upload that every photo
field uses. The `SiteAudit` read and the product page, service page and
semantics writes are [F02.2f1](rust-g01-site-audit-contracts.md). Every site
audit write is now typed. One shared operation that G01B also calls is not:
`spreadsheet_rows` reads XLS/XLSX files for the semantics import, as it does for
keywords, demand, card candidates and evaluation imports.

| React consumer              | Typed operations                                                                                                                                       |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Page cards                  | `set_site_audit_decision`, `set_site_audit_page_needed`, `set_site_audit_field`                                                                        |
| «Кейсы» of «Главная»        | `add_site_audit_case`, `update_site_audit_case`, `remove_site_audit_case`                                                                              |
| Links of «Каталог (хаб)»    | `set_site_audit_links`, `approve_site_audit_links`                                                                                                     |
| Registry categories         | `set_site_audit_category_description`, `move_site_audit_category`, `move_category_product`                                                             |
| «Категории» pages           | `add_category_page`, `rename_category_page`, `set_category_page_needed`, `set_category_page_field`, `edit_category_page_links`, `remove_category_page` |
| «Лендинг» pages             | `add_landing_page`, `rename_landing_page`, `set_landing_page_needed`, `set_landing_page_field`, `remove_landing_page`                                  |
| Cookie banner, Tilda, media | `approve_site_audit_cookie`, `set_site_tilda_codes`, `upload_site_image`                                                                               |

The selected generator closure now covers 184 of 386 operation IDs and 368
schemas; 202 operations stay in F02.2. The 11 new schemas are ten request inputs
and enums and `UploadedImage`: the views were already part of `SiteAudit`.

F02.2f1 counted 24 remaining operations and left out both image routes.
`upload_site_image` is the 25th operation here because the G01B photo fields
cannot work without it. `get_site_image` stays unselected: the UI only uses it
as an `<img>` source, which needs a URL and not a typed response.

## Generator policies

- **Binary body:** `BINARY_BODIES` lists `upload_site_image`. OpenAPI types its
  `application/octet-stream` body as an array of bytes, while the wire is the
  file itself, as React sends it. The generator accepts only that exact body
  shape, takes `Vec<u8>` and sends it through the client's `bytes_body`. Another
  binary operation needs an explicit entry. A transport test checks the exact
  bytes, content type and encoded name.
- **Query:** the optional `name` query of a binary upload is always sent as
  `&str`, as in React.
- **Path segments:** the card routes use the F02.2f1 enum path policy with
  `AuditCard`, which adds the kebab-case values such as `catalog-hub`.

No new schema default was needed.

## Shared queries

There is no new query: each write except the upload returns the refreshed
`SiteAudit` and has no version, so a panel can replace the `site_audit` value
with the response. Moving a category or product and editing a category
description change the project catalog too, so callers should also use the
project invalidation after those writes. The upload changes no query; its
`value` goes into an image field with a second write. Scaling to 1200 px WebP
stays in the browser code of the panel, as in React.

## Verification

The typed native and WASM probes create a synthetic account and project with a
website, two categories and two products. All 25 operations are exercised.

- **Cards:** «Не учитывать» and back to undecided, «Реализовано» for a page and
  for the catalog (which stores its published snapshot), and the refused
  exclusion of a legal page while the Gate 0 answers are open. A page set to «Не
  нужна» and a card without page usage. Text edits, a field flag that keeps the
  text as its note, and the unknown key, too long and invalid value errors.
- **Upload:** a named GIF whose value is stored in `hero_image`, the
  percent-encoded file name, and the not-an-image and over 900 KB errors.
- **Cases:** add, all three fields, removal, an unsupported card and unknown
  case 404s.
- **Hub links:** the empty approval error, a selection and its approval, another
  selection that drops the approval, a page without URL that blocks a new one,
  and the repeated, unknown page and unsupported card errors.
- **Registry categories:** description edit with its length error, category and
  product moves that stop at the edge, and 404s for an unknown category and a
  product outside the category.
- **Category pages:** a page added by hand, renamed and set to «Не нужна»; a
  registry page's text and product card price; link add and removal; the
  registry name, field, link and page errors, and 404s including the removal of
  a registry page.
- **Landing pages:** the default page (nil id) stored by its first edit, rename,
  usage, add and remove, the last page that cannot be removed, field and name
  errors, and unknown page 404s.
- **Cookie:** approval blocked by the open Gate 0 answer, approved after the
  zone and category are chosen, and «Настройки изменились» after a later edit.
- **Tilda:** normalized codes, an invalid code kept as a draft over the saved
  codes, a valid save that drops the draft, and block and row errors.
- **Access:** logout 401 and second-account 404s, including the upload.

The limits of 50 cases, links, category pages and landing pages are not
exercised here.

Use a disposable local API with signup enabled. For the cross-origin browser
probe configure credentialed CORS for `http://127.0.0.1:58207` and non-Secure
cookies in the local HTTP fixture only.

```sh
python3 crates/contracts/generate.py --check
cargo test --locked -p guru-contracts -p guru-api-client
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
  cargo test --locked -p guru-api-client --test real_api \
  g01_site_pages_operations_through_real_api -- --ignored --nocapture
cargo build --locked -p guru-api-client --example browser_probe --target wasm32-unknown-unknown
mkdir -p /tmp/guru-g01-site-pages-browser
wasm-bindgen --target web --out-dir /tmp/guru-g01-site-pages-browser \
  target/wasm32-unknown-unknown/debug/examples/browser_probe.wasm
python3 -m http.server 58207 --bind 127.0.0.1 --directory /tmp/guru-g01-site-pages-browser
```

In another terminal, with Playwright Chromium installed:

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
GURU_CONTRACT_BROWSER_ORIGIN=http://127.0.0.1:58207 \
  pnpm --filter @guru/web test:rust-g01-site-pages-contract
```

The browser test checks every selected HTTP method/path, the exact expected
401/404/422 responses and no unexpected HTTP, page or transport errors. It runs
in the existing Rust web CI along with the other real typed contract probes. For
a same-origin run, serve the same files through a local reverse proxy that
forwards `/api/` to the API and set both origins to the proxy.

2026-12-23, disposable PostgreSQL 16/API, Chromium 160.0.8195.19, wasm-bindgen
0.2.130. The generator check reproduced the committed output (184 operations,
368 schemas) and the built API still emits the committed OpenAPI document.
Formatting, native and wasm32 all-target Clippy with warnings denied for
`guru-contracts`, `guru-api-client` and `guru-web`, and their native tests
passed. All nine native real API tests passed together in 7.4 seconds. Both the
credentialed cross-origin and same-origin browser probes passed with 104 actual
API requests each and all 25 operations. Exactly the expected unauthenticated
401, nineteen resource 404s and twenty-eight validation 422s occurred, with no
unexpected HTTP failures, failed transports or page exceptions. The initial and
F02.2a–F02.2f1 contract probes still pass both ways on the same build.

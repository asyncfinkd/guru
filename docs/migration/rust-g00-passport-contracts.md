# Gate 0 marketing system, passport metrics, Yandex sources and spreadsheet contracts (F02.2g1)

This increment types the rest of Gate 0 and the project passport, and the shared
spreadsheet parser that earlier increments left out.

| React consumer                       | Typed operations                                                                                                                                                                                       |
| ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| «Маркетинговая система»              | `get_marketing_system`, `save_marketing_system`                                                                                                                                                        |
| «Показатели проекта»                 | `get_passport_metrics`, `set_passport_period`, `fetch_passport_metrics`                                                                                                                                |
| Yandex source cards                  | `get_yandex_sources`, `connect_yandex_source`, `discover_yandex_resource`, `bind_yandex_resource`, `check_yandex_access`, `disconnect_yandex_source`, `set_direct_advertiser`, `get_webmaster_summary` |
| «Обновить» of Direct                 | `get_direct_import`, `start_direct_import`                                                                                                                                                             |
| XLS/XLSX imports in Gates 0, 1 and 4 | `spreadsheet_rows`                                                                                                                                                                                     |

The selected generator closure now covers 200 of 386 operation IDs and 441
schemas; 186 operations stay in F02.2. The OAuth callback is a browser redirect
outside OpenAPI, so it is not a typed operation.

## OpenAPI correction

Two backend enums were both published as `Decision`: the site audit decision
(`implemented`, `excluded`) and the legal page decision (`required`,
`recommended`, `not_required`, `unknown`). Only the first stayed in the
document, so `LegalRow.decision` was documented with values the API never sends.
The typed client found this by failing to decode a real `MarketingSystem`. The
legal enum is now named `LegalDecision`. This is a schema name only: the JSON on
the wire is the same. `openapi.json` and the TypeScript types were regenerated;
no React code reads that field. A scan of the `ToSchema` types found no other
shared name.

## Generator policies

- **Binary body:** `spreadsheet_rows` joins `BINARY_BODIES`. It has no `name`
  query.
- **Path segment:** `PATH_ENUMS` types the `source` segment, a plain string in
  OpenAPI, as the existing `YandexSource`. Wordstat is a member without OAuth
  actions, for which the server answers 404.
- **Map keys:** Utoipa inlines the key enum of `PageIntent.examples`.
  `MAP_KEY_ENUMS` maps it to `Intent`, and generation fails if the inline values
  and that enum differ.
- **Variant names:** `VARIANT_NAMES` names the numeric values of
  `PassportPeriodLength` `Days7`, `Days14` and `Days28`.
- **Query:** `metrika_write` is an optional boolean, like `variants`.
- **Defaults:** the `PlatformInput` collections, `CustomPage` texts and type,
  `ManualIntent.secondary`, `PassportPeriodInput.value` and
  `AuxiliaryReport.retained` have `#[serde(default)]` in the backend.
  `PassportScope.source_coverage` is left out by the server when empty.

## Shared queries

`ApiQueries` adds `marketing_system` (with the server version comparator),
`passport_metrics`, `yandex_sources`, `direct_import` and `webmaster_summary`,
all by `ProjectKey`. `webmaster_summary` does not retry, as in React.

- `yandex_changed` refreshes the three Yandex reads together, like the React
  `yandex` key prefix. React calls it after every source action, also a refused
  one.
- The marketing system save uses the existing `invalidate_project`.
- Period and fetch responses replace `passport_metrics`. After a Webmaster fetch
  React also refreshes evaluation and the products' traffic readiness: use
  `passport_fetched`, added with the
  [Gate 2 contracts](rust-g02-traffic-contracts.md).
- Polling belongs to the panels: every 3 s while `fetching`, every 2 s while the
  Direct job is queued or running.

## Verification

The journey has two halves. All 16 operations are exercised.

- **Without a provider**, on a new account: a two-sheet workbook with a blank
  row and an offset column, and an unreadable file; a full marketing system save
  with the server's corrections, a conflict whose details decode as the current
  state, and key, page, length and count errors; company, category and product
  periods, manual and automatic starts and their errors; source cards without a
  site and without a grant, Wordstat 404s, logout 401 and second-account 404s.
- **With grants:** one, several and no matching resources, a refused and an
  accepted choice, an access check, a managed Direct advertiser, the Webmaster
  summary, authorize URLs with and without the write scope, passport facts and
  their comparison, a finished Direct import with its reports, a new import, and
  a disconnect.

No request reaches Yandex. `apps/web/e2e/rust-yandex-stub.mjs` is a loopback
provider with synthetic data, and the API is pointed at it with the existing
`YANDEX_API_BASE`. The probe obtains the grants through the real connect and
callback routes and lets the real worker finish the imports before the typed
reads. An unknown stub request fails the probe. So these checks prove the
contract between the client and the API, not that Yandex itself still answers
this way. Not exercised: the 503 `not_configured` answer of an API without
Yandex credentials, provider rate limits and outages, and an agency account.

Start a disposable local API with signup enabled, non-Secure cookies, CORS for
`http://127.0.0.1:58207` and:

```sh
YANDEX_API_BASE=http://127.0.0.1:58138
YANDEX_CLIENT_ID=synthetic-client
YANDEX_CLIENT_SECRET=synthetic-secret
YANDEX_REDIRECT_URI=http://127.0.0.1:58206/api/integrations/yandex/callback
GURU_TOKEN_KEY="$(openssl rand -base64 32)"
```

Build and serve `browser_probe` as in
[F02.2f2](rust-g01-site-pages-contracts.md#verification), then run the browser
probe, which serves the stub itself:

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
GURU_CONTRACT_BROWSER_ORIGIN=http://127.0.0.1:58207 \
  pnpm --filter @guru/web test:rust-g00-passport-contract
```

The native test needs a seed, used once, and the stub. In one terminal:

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 GURU_PASSPORT_SEED_ONLY=1 \
GURU_PASSPORT_FIXTURE_OUTPUT=/tmp/guru-passport.json \
  pnpm --filter @guru/web test:rust-g00-passport-contract
```

In another, once the file exists:

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
GURU_PASSPORT_FIXTURE_OUTPUT=/tmp/guru-passport.json \
  cargo test --locked -p guru-api-client --test real_api g00_passport -- --ignored
```

2026-12-23, disposable PostgreSQL 16/API, Chromium 160.0.8195.19, wasm-bindgen
0.2.130. The generator check reproduced the committed output (200 operations,
441 schemas) and the built API emits the committed OpenAPI document. Formatting,
native and wasm32 all-target Clippy with warnings denied for `guru-contracts`,
`guru-api-client` and `guru-web`, and their native tests passed. All eleven
native real API tests passed together in 8.2 seconds. Both the credentialed
cross-origin and same-origin browser probes passed with 92 actual API requests
each. Exactly the expected unauthenticated 401, twenty-one resource 404s, twelve
409s and eleven validation 422s occurred, with no unexpected HTTP failures,
failed transports or page exceptions. The eight earlier contract probes still
pass both ways on the same build.

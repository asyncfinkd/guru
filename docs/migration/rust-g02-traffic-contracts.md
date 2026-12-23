# Gate 2 traffic readiness contracts (F02.2g2)

This increment types all 41 `traffic-readiness` operations.

| React consumer                        | Typed operations                                                                                                                                       |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Company checklist and step editor     | `get_traffic_readiness`, `set_service_step`, `set_service_layout`, `set_step_field`, `get_step_guide`                                                  |
| Metrika and VK values                 | `set_metrika_fields`, `set_metrika_primary_goal`, `get_metrika_goals`, `set_vk_fields`                                                                 |
| Metrika control view and page goals   | `get_metrika_control_view`, `act_on_metrika_control_view`, `get_page_goals`, `act_page_goal`                                                           |
| Legal protection, «Домен и HTTPS»     | `set_legal_scope`, `set_legal_step`, `run_legal_check`, `run_site_check`                                                                               |
| Webmaster                             | `set_webmaster_step`, `run_webmaster_audit`, `run_webmaster_pages`, `act_on_company_webmaster_recrawl`                                                 |
| Company pages for Direct              | `get_company_page_traffic`, `check_company_page_traffic`, `get_company_page_tracking`                                                                  |
| Published page content                | `get_comparison`, `check_comparison`                                                                                                                   |
| Product landing, lead check and VK    | `get_product_traffic`, `set_product_step`, `set_product_route`, `set_product_outcome`, `set_product_event`                                             |
| «Яндекс · Продукт/Услуга»             | `set_product_yandex_review`, `set_product_yandex_values`, `set_product_yandex_goal`, `run_product_webmaster_check`, `act_on_product_webmaster_recrawl` |
| Product Direct check, Ecommerce items | `get_product_direct_tracking`, `run_product_direct_utm_check`, `get_item`, `verify_items`, `confirm_item`                                              |

The selected generator closure now covers 241 of 386 operation IDs and 598
schemas; 145 operations stay in F02.2.

## OpenAPI correction

`MetrikaControlView.hit_at` and `PageGoalTest.hit_at` were published as
`date-time`, but Metrika gives the hit in the counter's local time and the API
sends it without an offset (`2026-12-21T20:59:00`), which is not a valid
`date-time`. Both are now documented as plain strings with that explanation. The
JSON on the wire is the same, and the TypeScript type was already `string`.
These are the only published `NaiveDateTime` fields.

## Generator policies

- **Unions:** internally tagged unions may use `action` as well as `kind`.
- **Text segments:** `TEXT_PATHS` types the server-defined service, step, field
  and page keys as `&str`. Unknown keys answer 404. The `page_key` query is also
  `&str`.
- **Flattened schemas:** `FLATTENED` names the `#[serde(flatten)]` field of an
  `allOf` schema: `BusinessPeriodView.period` and
  `SiteCheckUrlCertificate.certificate`.
- **Open maps:** `OPEN_MAPS` allows `MetrikaGoalOption.criteria`, which passes
  the provider's goal conditions through, next to `ExportTable` rows.
- **Presence:** `PRESENCE_FIELDS` types `ProductYandexValuesInput.indexed` as
  `Option<Option<ProductIndexed>>`. The server keeps the saved answer when the
  field is absent and clears it when it is null.
- **Default:** the server leaves out an empty `ProductDirectTracking.omissions`.

## Shared queries

| Query                  | Key                                       | Policy                                                                   |
| ---------------------- | ----------------------------------------- | ------------------------------------------------------------------------ |
| `traffic_readiness`    | `ProjectKey`                              | default                                                                  |
| `company_page_traffic` | `ProjectKey`                              | default                                                                  |
| `step_guide`           | `StepGuideKey` (service, step)            | never stale                                                              |
| `product_traffic`      | `ProductKey`                              | default; the panel polls every 2.5 s while the index state is `checking` |
| `metrika_control_view` | `ControlViewKey` (counter)                | default                                                                  |
| `metrika_goals`        | `ProjectKey`                              | 60 s, no retry                                                           |
| `metrika_page_goals`   | `ProjectKey`                              | no retry                                                                 |
| `direct_tracking`      | `DirectTrackingKey` (page, shown context) | always stale, no retry, no focus refetch                                 |
| `ecommerce_item`       | `ProductKey`                              | default                                                                  |
| `published_content`    | `PublishedContentKey`                     | always stale                                                             |

Most writes answer the whole checklist, which replaces its query. The rest
follows the React handlers:

- `metrika_saved`: also the company page checks and, for the primary goal, the
  passport metrics.
- `control_view_changed`: also the company page checks.
- `page_goals_changed` and `traffic_changed`: after page goal creation and after
  a company recrawl batch, refused ones included. `traffic_changed` covers the
  company page checks too, as React's key prefix does.
- `passport_fetched`: a Webmaster passport fetch also refreshes evaluation and
  the products' traffic readiness.
- An Ecommerce confirmation replaces `ecommerce_item`. React also refreshes the
  product's `ecommerce-visits`; that query comes with evaluation.
- React reads the product Direct tracking only on its button and drops the
  answer on leaving. The panel must not subscribe to `direct_tracking` before
  the click.

## Verification

The journey has two halves. All 41 operations are exercised.

- **Without a provider**, on a new account: company service steps, their results
  and their refusals, a custom layout with a restored step and field value,
  Metrika and VK values, legal scope, steps and page check, the site check and
  its cooldown (429), Webmaster steps, crawl and audit, company page evidence,
  product steps, route, outcome, event and Yandex reviews, the three states of
  the index answer, refusals without a grant, logout 401, and second-account
  404s for all 40 project operations.
- **With grants:** the Webmaster audit reports, goals of the bound counter, a
  lead check with a Metrika proof, a confirmed control view and the page
  evidence it gives, page goal inventory, Ecommerce item verification, grouping
  and removal, and Direct tracking of a product and a company page.

`apps/web/e2e/rust-yandex-stub.mjs` now also serves a third synthetic site with
its host, counter, goals, items and campaigns, and answers Direct requests for
the selected campaigns only. The grant and import setup that both provider
probes share moved to `apps/web/e2e/rust-yandex-seed.mjs`. An unknown stub
request fails the probe. So these checks prove the contract between the client
and the API, not that Yandex itself still answers this way.

The checked sites are `roastery.example` and `traffic.example`, reserved names
that do not resolve. The site, legal, UTM and Webmaster checks therefore store
real inconclusive observations. Not reachable without a public page, and so not
exercised through the API: passed site checks and certificates, content
comparison results, page goal preview, creation and tests, and accepted recrawl
tasks. `tests/wire.rs` decodes a page goal test, a recrawl task and a
certificate from the documented DTO shapes instead.

Start the disposable API and build `browser_probe` as in
[F02.2g1](rust-g00-passport-contracts.md#verification), then:

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
GURU_CONTRACT_BROWSER_ORIGIN=http://127.0.0.1:58207 \
  pnpm --filter @guru/web test:rust-g02-traffic-contract
```

The native test needs a seed, used once, and the stub. In one terminal:

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 GURU_TRAFFIC_SEED_ONLY=1 \
GURU_TRAFFIC_FIXTURE_OUTPUT=/tmp/guru-traffic.json \
  pnpm --filter @guru/web test:rust-g02-traffic-contract
```

In another, once the file exists:

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
GURU_TRAFFIC_FIXTURE_OUTPUT=/tmp/guru-traffic.json \
  cargo test --locked -p guru-api-client --test real_api g02_traffic -- --ignored
```

Both provider seeds use the same stub port, so run them one after the other.

2026-12-23, disposable PostgreSQL 16/API, Chromium 160.0.8195.19, wasm-bindgen
0.2.130. The generator check reproduced the committed output (241 operations,
598 schemas; no earlier generated type changed) and the built API emits the
committed OpenAPI document. Formatting, native and wasm32 all-target Clippy with
warnings denied for `guru-contracts`, `guru-api-client` and `guru-web`, and
their native tests passed. All thirteen native real API tests passed. Both the
credentialed cross-origin and same-origin browser probes passed with 227 actual
API requests each. Exactly the expected two unauthenticated 401s, fifty-eight
resource 404s, sixteen 409s, forty-two validation 422s and one cooldown 429
occurred, with no unexpected HTTP failures, failed transports or page
exceptions. The nine earlier contract probes still pass both ways on the same
build.

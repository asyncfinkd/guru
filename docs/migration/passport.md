# X01b — Project passport

The whole passport page `/projects/{id}/passport` in Rust.

| React (`features/passport`)                          | Rust (`features/passport`)              |
| ---------------------------------------------------- | --------------------------------------- |
| `passport-page.tsx`: page, «Компания»                | `page.rs`, `company.rs`                 |
| `passport-page.tsx`: «Ассортимент», `catalog-groups` | `assortment.rs`, `catalog_groups.rs`    |
| `passport-sources.tsx`                               | `sources.rs`, `source_actions.rs`       |
| `passport-source-panels.tsx`, webmaster summary      | `source_panels.rs`                      |
| `passport-direct-auxiliary.tsx`                      | `direct_auxiliary.rs`                   |
| `passport-metrics.tsx`, `passport-metric-rows.tsx`   | `metrics.rs`, `metric_rows.rs`          |
| `*-model.ts`, `passport-direct-import.ts`            | `model.rs`                              |
| `refetchInterval`                                    | `TypedQuery::poll` (`queries/cache.rs`) |

`model.rs` and `catalog_groups.rs` have no browser code; the cases of
`catalog-groups.test.ts`, `passport-sources.test.ts` and
`passport-direct-import.test.ts` run as native tests. The two component tests
(`passport-metric-rows`, `passport-direct-auxiliary`) are covered by the pairs.

## Behaviour to know

- **A field that is removed while it has the focus also gets `blur`.** React
  ignores events during its own updates, a Leptos `on:blur` does not. A form
  that a conflict replaces, a date input that a new saved value replaces and an
  editor that moves with its product would save half-typed text. Their handlers
  first check that they are still current. Checking only that the form's signals
  still exist is not enough: the element is removed before its owner is
  disposed.
- `TypedQuery::poll` reads again a fixed time after the last answer and not in a
  hidden tab, like `refetchInterval`. The metrics poll every 3 s while
  `fetching`, the Direct import every 2 s while its job is queued or running.
- `passport_fetched` no longer refreshes the sidebar: in React this request is
  not a mutation.
- A create form closes after the catalog has been read again, as React's
  `await invalidate()` does.
- Period buttons are disabled while a period is being saved. A click that ends
  the editing of a date therefore does nothing on either side, unless it is
  shorter than a timer tick: then React sends it too.

## Kept as in React

- The navigator step «Подтвердить точку отсчёта» opens the passport, but its
  target `#passport-metrics-company` does not exist there, so nothing is opened
  or focused.
- A refused delete of a category or product shows no message.
- Two period requests at the same moment can lose one setting in the API: each
  reads the settings, changes its own and writes all of them. The page prevents
  it by disabling the controls; the API is not changed here.

## Reproduction

Start the API with a Yandex client whose addresses point to the stub: any
`YANDEX_CLIENT_ID` and `YANDEX_CLIENT_SECRET`, a random `GURU_TOKEN_KEY` (32
bytes, base64), `YANDEX_API_BASE` on a free local port, `YANDEX_REDIRECT_URI` on
the API's own `/api/integrations/yandex/callback` and `GURU_WEB_ORIGIN` on the
React origin. The script starts the stub (`e2e/rust-yandex-stub.mjs`) itself.

```sh
GURU_PASSPORT_OUTPUT=/path/to/evidence \
GURU_PASSPORT_API_ORIGIN=http://127.0.0.1:5356 \
YANDEX_API_BASE=http://127.0.0.1:5357 \
GURU_PASSPORT_REACT_ORIGIN=http://127.0.0.1:5358 \
GURU_PASSPORT_RUST_ORIGIN=http://127.0.0.1:5359 \
  pnpm --filter @guru/web test:rust-passport-pair
```

`GURU_PASSPORT_SCENARIO` runs one scenario, or the journey alone with
`behavior`.

The journey holds the browser's clock with Playwright, whose timer ids start at
10¹². Rust keeps an id as `i32`, so it could not clear such a timer and a poll
never stopped. The script gives out small ids, as a browser does. Other tests
which hold the clock and check a cleared timer need the same.

## Verified results (2026-12-24)

Production React preview against the optimized Trunk build on one isolated API:

- 120/120 exact pairs, without masks, tolerance or retries: 30 states ×
  light/dark × 1440/390 (`manifest.json` SHA-256
  `7f897c3ffc5d1b9c90a8e2058d1abc1048a014552a1c90bec39b53a772b6a86f`, build
  `68d741563ab0-my0qpqn8-9f91bc8c`). Evidence:
  `guru-rust-baseline-evidence/X01b/passport`.
- Identical 52-step journey: texts and states of the page, focus, URLs, dialogs
  and every write with its body and version. It edits the company through a
  conflict, the assortment and the periods, connects Metrika and Direct through
  the stub, waits for the worker's statistics, disconnects, and enters the page
  by the address Gate 4 links to and from the navigator.
- Native and WASM Clippy, formatting and the native tests.

The regression runs of the other pages are listed in the pull request.

## Not verified

- Real Yandex accounts: the journey uses the stub, and «not configured» and
  provider limits are shown by changing the real answer in the browser, the same
  way on both sides.
- The journey compares request bodies without `null` values: the API reads an
  absent key and `null` alike.
- The connection time of a source is compared by its format in the pairs only;
  the two journeys run at different minutes.

# Gate 1 market assessment and lifecycle research in Leptos (G01Ab)

G01Ab ports «Объём рынка (TAM / SAM / SOM)» and «Период принятия решения и
жизненный цикл клиента», each for the company and for the selected product, from
`apps/web/src/features/analytics` to `apps/web-rs/src/features/analytics`. It
also adds the product group «Спрос и аудитория» with the product foundation
panel. The blocks use the typed F02.2e contracts
([comparison contracts](rust-g01-comparison-contracts.md)).

| React reference                                     | Rust                                      |
| --------------------------------------------------- | ----------------------------------------- |
| `market-assessment.tsx` (`MarketAssessmentBlock`)   | `market_assessment.rs`                    |
| `customer-lifecycle.tsx` (`LifecycleResearchBlock`) | `lifecycle_research.rs`                   |
| `customer-lifecycle.tsx` (`Measurements`)           | `customer_lifecycle.rs`, shared with G01C |
| `gate1-page.tsx` (product demand group)             | `product.rs`                              |
| uncontrolled fields (`defaultValue`, `FormData`)    | `forms/uncontrolled.rs`, also Wordstat's  |

`MarketForecastBoundary` and `MarketOutcome` of `market-assessment.tsx` belong
to the forecast of Gate 5 (G05).

## Behavior

- Both forms are uncontrolled. `DefaultInput` keeps what a field has ever held
  when the server value changes; a field that was always empty takes the new
  value. `DefaultSelect` and the checkbox use their first value only.
- The market form lives as long as the block shows data: it survives saves and
  refreshes. A research form starts again with every new `version` of its entry,
  and the form of a new research with every new number of entries.
- **A keyed remount needs `<For>`.** A closure that returns the same type of
  view rebuilds the existing elements, so an uncontrolled field keeps its old
  text. Where React uses `key`, use `<For each=move || [key]>`. The product
  groups of the page are keyed by the product in this way; otherwise text typed
  for one product would appear in the form of the next one.
- **One text node per JSX piece.** React writes `{name} · {trigger}` as several
  text nodes and Chromium shapes each on its own. A line formatted into one
  string has other pixels. `texts` in `customer_lifecycle.rs` keeps them apart;
  this also corrected the measurements that Unit Economics shows.
- A save stores the answer (`ApiQueries::market_saved`, `lifecycle_saved`) and
  refreshes the forecasts of the project and the sidebar. Unit Economics reads
  the same lifecycle query and shows the saved research at once.
- A save under way is not cancelled by leaving the gate.

## React behavior kept as it is

These look like defects of the reference and are reproduced on purpose:

- A period with only one bound, or a forecast with only one of its two required
  values, is refused with «Что-то пошло не так. Попробуйте ещё раз.» The
  prepared text `lifecycle.incomplete_form` never appears, because
  `errorMessage` shows only texts of the API.
- «Сохранено» under the market form stays when the form is edited again.
- Follow-up text is lost if «Удалить последний сценарий» is pressed by mistake.
- A failed background read replaces both blocks, with the typed text.

## Gaps

- After a lifecycle save React also refreshes the message logic of Gate 3. That
  query has no Rust counterpart before G03A, which has to add it to
  `lifecycle_saved`.
- Values that the typed request cannot hold (an estimate without its date, a
  year with more than four digits, a fraction of a day): React sends the request
  and the API answers with a plain 422. Rust shows the same text in the same
  place without a request. The journey checks this one difference explicitly.

## Verification

2026-12-23, Chromium 160.0.8195.19, one disposable API and PostgreSQL, the
production React build and the optimized Trunk build. Both scripts take
`GURU_REFERENCE_ORIGIN` and `GURU_RUST_ORIGIN`.

- `GURU_G00_OUTPUT=<dir> pnpm --filter @guru/web test:rust-g01ab-pair`: 48/48
  exact pairs (light/dark × 1440/390, 12 states) with equal texts, values,
  opened blocks and disabled buttons. Decoded RGBA, no masks or tolerance; React
  is captured twice and was reproducible in every pair. Complete Gate 1 pages
  are compared; the React blocks which are not ported yet are hidden.
- The state with measurements answers the read with prepared values, because
  linked customers come from confirmed sales, which this page cannot create.
- `pnpm --filter @guru/web test:rust-g01ab-journey`: identical observations with
  11 writes and their bodies, plus the two requests described under Gaps. It
  covers native validation, refusals, a version conflict, typing during a save,
  values changed in another window, follow-ups, the reads after a save, a failed
  read, a save in flight while leaving the gate, a direct link and another
  product chosen with unsaved text. The page runs on a controlled clock, because
  data is read again only after 30 seconds.
- The journey found that forms were not started again after a save or for
  another product (see the keyed remount above); the pairs found the joined text
  nodes.
- Existing checks on the same build: company demand pairs 60/60 and its journey
  (its Wordstat form now uses the shared fields), Gate 1 page pairs 56/56, gate
  header pairs 36/36, the Gate 1 page and Unit Economics journeys, the autosave
  journey, the three Gate 0 journeys and the foundation smoke.

# Gate 1 company demand in Leptos (G01Aa)

G01Aa ports the first two blocks of Gate 1 «Спрос и аудитория · Компания» from
`apps/web/src/features/analytics` to `apps/web-rs/src/features/analytics`: the
company foundation panel and «Спрос · Компания» with the confirmed Wordstat
frequency. It uses the typed F02.2d contracts
([demand contracts](rust-g01-demand-contracts.md)).

| React reference                                                 | Rust                                        |
| --------------------------------------------------------------- | ------------------------------------------- |
| `gate1-page.tsx` (company demand group, `DemandBlock`)          | `company.rs`                                |
| `company-demand.tsx`                                            | `company_demand.rs`                         |
| `wordstat-frequency.tsx` (`FrequencyReadout`, `WordstatEditor`) | `wordstat_frequency.rs`                     |
| `demand-view.ts`, `demand-sort.ts`                              | `demand_view.rs`, `demand_sort.rs`          |
| `starting-point/company-foundation.tsx`                         | the Gate 0 `CompanyFoundationPanel`, reused |
| React's keyed reordering of the rows                            | `keyed_rows.rs`                             |

`WordstatFilters` follows with the product demand block, its first user in Rust.

## Behavior

- Every write goes through one `Serial` queue for the block. Its answer is the
  whole block: `ApiQueries::company_demand_saved` stores it and refreshes every
  other query of the project (`Invalidation::ProjectExcept`), so the block
  itself is not read again. A failed write refreshes everything.
- Errors of metrics, Wordstat, × and import are shown above the table. Errors of
  «+ Добавить слово» appear only in the status text beside the button. A failed
  read replaces the block with its alert. The typed new word, the messages and
  the queue belong to the block and survive that.
- A metric cell saves on blur if its text differs from the server value. Only a
  new server value of the same cell replaces what was typed.
- Import reads CSV in the browser and sends XLS/XLSX to the typed
  `spreadsheet_rows` operation; the first sheet is used.
- The order is kept per project in the browser and is shared through
  `use_demand_sort` with the company comparison (G01Ac).
- `KeyedRows`: a saved query count can move rows while another cell has the
  focus or a button is pressed. React moves only the rows that fall behind an
  earlier one, ignores the blur caused by the move and restores the focus.
  `<For>` moves other rows and lets that blur through, which would lose the
  focus and save half-typed text. The component therefore uses `<For>` only to
  add and remove rows and applies the order itself. Use it for the other
  sortable tables of G01A.
- The Wordstat form is uncontrolled, as in React: a field that has held a value
  keeps it when the server value changes, and the form stays open after a save.

## React behavior kept as it is

These look like defects of the reference and are reproduced on purpose:

- After «Снять подтверждение» the open form still shows the withdrawn values.
- Text typed into «Новое ключевое слово» while an earlier word is being added is
  cleared when that request succeeds.
- A press on a button is lost if the save caused by the same press moves its row
  away from the pointer.
- A failed background read hides the whole block, with unsaved cell texts.

## Gaps

- «Без оценки релевантности · N» does nothing yet. In React it opens the
  comparison with the unrated phrases, which G01Ac ports; `DemandBlock` has the
  `on_unrated` callback for it.
- A year with more than four digits in a Wordstat date: React sends the request
  and the API answers 422. The typed Rust request cannot hold such a date, so
  the same text appears in the same place without a request. The journey checks
  this one difference explicitly.

## Verification

2026-12-23, Chromium 160.0.8195.19, one disposable API and PostgreSQL, the
production React build and the optimized Trunk build. Both scripts take
`GURU_REFERENCE_ORIGIN` and `GURU_RUST_ORIGIN`.

- `GURU_G01A_OUTPUT=<dir> pnpm --filter @guru/web test:rust-g01a-demand-pair`:
  60/60 exact pairs (light/dark × 1440/390, 15 states) with equal texts, values,
  titles, disabled buttons and scroll positions. Decoded RGBA, no masks or
  tolerance; React is captured twice and was reproducible in every pair.
  Captured: the group heading, the foundation panel and the demand block. Both
  have the same page offset.
- `pnpm --filter @guru/web test:rust-g01a-demand-journey`: identical
  observations with 25 writes. It covers serial metric saves, rows moved while
  another cell is typed in or a button is pressed, values and rows changed in
  another window, the Wordstat form, add and remove, CSV and XLSX import with
  their errors, exported bytes, the clipboard, failed reads, going back with an
  unsaved cell and a save queued while leaving the gate.
- The journey also opens a Gate 0 block from a link of the foundation panel.
- Existing checks on the same build: Gate 1 page pairs 56/56 (its script now
  hides the `WorkflowGroup`s on both pages), gate header pairs 36/36, the Gate 1
  page, Unit Economics autosave and cache journeys, the three Gate 0 journeys
  and the foundation smoke.
- The journey found that the shared cache kept a failed read fresh for 30
  seconds; see [the query cache](rust-query-cache.md).

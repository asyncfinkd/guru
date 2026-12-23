# Gate 1 company comparison in Leptos (G01Ac)

G01Ac ports «Сравнение проектов · Компания» from
`apps/web/src/features/analytics` to `apps/web-rs/src/features/analytics` and
connects «Без оценки релевантности» of the demand block. It uses the typed
F02.2e contracts ([comparison contracts](rust-g01-comparison-contracts.md)).

| React reference                                 | Rust                              |
| ----------------------------------------------- | --------------------------------- |
| `comparison-view.ts` and its tests              | `comparison_view.rs`              |
| `company-comparison.tsx`: block, editor, writes | `company_comparison.rs`           |
| «Поисковый запрос», the form of a competitor    | `company_comparison/guide.rs`     |
| «Компании», «Запросы и релевантность»           | `company_comparison/overviews.rs` |
| «Конкуренты в сравнении»                        | `company_comparison/matches.rs`   |
| The columns and «Что вставить в Яндекс»         | `company_comparison/columns.rs`   |
| Selects, saved inputs, copy buttons             | `company_comparison/controls.rs`  |

## Behavior

- Every write goes through one `Serial` queue and answers with the whole block:
  `ApiQueries::company_comparison_saved` stores it and refreshes the project
  except the comparison and the demand block. `Invalidation::ProjectExcept` now
  takes several families.
- The chosen phrase, the notice, the open form and its text belong to the editor
  and survive a failed read. The filters of the overviews do not.
- The order of the phrases is that of «Ключевые слова компании»
  (`use_demand_sort`).
- «Без оценки релевантности» starts «Запросы и релевантность» again with its
  filter on every click, then opens it and scrolls there. Opening it this way is
  not remembered by the browser.
- Checkboxes and selects show the saved value until the server has answered.
  Their handlers put it back themselves, because a signal that does not change
  updates nothing.
- «Что вставить в Яндекс» uses `KeyedRows`: a new relevance moves the row whose
  select has the focus.

## React behavior kept as it is

These look like defects of the reference and are reproduced on purpose:

- A refused domain in «Данные и запросы» shows the raw key
  `analytics.comparison.matches.domainInvalid` under the field: the text is
  missing in `ru.json`. It also appears for any other failure of that save.
- Text typed into the form while its request is under way is cleared when that
  request succeeds.
- The notice of the guide stays after later actions that do not set another one.

## Verification

2026-12-24, Chromium 160.0.8195.19, one disposable API and PostgreSQL, the
production React build and the optimized Trunk build. The scripts take
`GURU_REFERENCE_ORIGIN` and `GURU_RUST_ORIGIN`.

- `GURU_G00_OUTPUT=<dir> pnpm --filter @guru/web test:rust-g01ac-pair`: 68/68
  exact pairs (light/dark × 1440/390, 17 states) with equal texts, values,
  opened blocks and disabled buttons. Decoded RGBA, no masks or tolerance.
  Complete Gate 1 pages without a product are compared; the React blocks which
  are not ported yet are hidden.
- The state with unclassified competitors and own texts answers the read with an
  adjusted copy of the real answer, because the API no longer accepts a
  competitor without a type.
- `pnpm --filter @guru/web test:rust-g01ac-journey`: identical observations of
  the whole block, the focus and the requests after 61 steps with 20 writes. It
  covers the form with its refusals, native validation and a known competitor,
  failed saves, saves queued one after another, typing during a save, a row that
  moves while its select has the focus, «Без оценки релевантности», values
  changed in another window, a failed read, and leaving during a save.
- The journey compares request bodies without `null` and without an empty
  `value`: Rust sends them where React leaves the key out, and the API treats
  both the same.
- The journey found that choosing the empty type left the select empty in Rust
  (see the selects above).
- Existing checks: company demand pairs 60/60, G01Ab pairs 48/48, Unit Economics
  pairs 56/56, gate page pairs 36/36, navigator pairs 72/72, project shell pairs
  44/44, and the journeys of Gate 0 (four), company demand, G01Ab, the Gate 1
  page, Unit Economics and autosave. They ran before the rebase onto G02a
  (#375), which adds only Gate 2 code and its route.
- After that rebase: these 68 pairs, this journey, the Gate 2 journey and the
  foundation smoke on a new optimized build, Clippy (native and WASM) and 78
  unit tests.

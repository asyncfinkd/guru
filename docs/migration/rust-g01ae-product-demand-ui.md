# Gate 1 product demand in Leptos (G01Ae)

G01Ae ports «Спрос, ценность, позиционирование · Продукт/Услуга» from
`apps/web/src/features/analytics` to `apps/web-rs/src/features/analytics`. It
uses the typed F02.2e contracts
([demand contracts](rust-g01-demand-contracts.md)).

| React reference                                       | Rust                              |
| ----------------------------------------------------- | --------------------------------- |
| `product-demand-view.ts` and its tests                | `product_demand_view.rs`          |
| `ProductDemandBlock`, feedback, benchmarks, new query | `product_demand.rs`               |
| `DemandFilterBar`, `DemandListControls`, import       | `product_demand/controls.rs`      |
| `DemandPhraseTable`, `PhraseRow`                      | `product_demand/table.rs`         |
| `SourceCell`                                          | `product_demand/source.rs`        |
| `JtbdContext`                                         | `product_demand/context.rs`       |
| `CopyButton`, `RelevanceSelect`, `MetricInputs`       | `product_demand/cells.rs`         |
| Card candidates                                       | `product_demand/card.rs`          |
| The text and status of a keyword in Gate 0            | `starting_point/keyword_draft.rs` |

The candidates of the card and the Gate 0 keywords use the same draft, status
and import dialog. The CSV export and the file reading are those of the company
demand block.

`WordstatFilters` is not part of this block: React uses it only in the
implementation gate (`company-search.tsx`, `search-groups.tsx`).

## Behavior

- Every write answers with the whole block; the other blocks of the project
  (Gate 0 keywords and JTBD, company demand) are read again.
- The tab, the search, the filters, the sorting, «Отменить» and the messages
  belong to the block.
- A row that moves in the sorted list during a save keeps the focus and the text
  typed meanwhile.
- Selects, radio buttons and checkboxes show the saved value until the server
  has answered.

## React behavior kept as it is

These look like defects of the reference and are reproduced on purpose:

- «+ JTBD» chooses the tab of the new JTBD before its data has arrived, so the
  filter falls back to «Все».
- Two parts of a JTBD saved at once carry the same version, so the second one
  gets a conflict.

## Verification

2026-12-24, one disposable API and PostgreSQL, the production React build and
the optimized Trunk build. The scripts take `GURU_REFERENCE_ORIGIN` and
`GURU_RUST_ORIGIN`.

- `GURU_G00_OUTPUT=<dir> pnpm --filter @guru/web test:rust-g01ae-pair`: 92/92
  exact pairs (light/dark × 1440/390, 23 states). Decoded RGBA, no masks or
  tolerance. The 8 pairs of the loading and failed states were captured in a
  second run on the same build, after their anchor in the script was corrected.
- `pnpm --filter @guru/web test:rust-g01ae-journey`: identical observations
  after 94 steps with 48 writes.
- `pnpm --filter @guru/web test:rust-dialog-focus-journey`: identical focus in
  54 closings of the ported dialogs, panels and forms that open in place.
- Foundation smoke, 139 unit tests, native and WASM Clippy (also with 1.101).

React never returns the focus when a modal closes, also not to the button that
opened it. The shared `Dialog` therefore no longer does so; it is used by the
three keyword imports and, not modal, by the CTA picker of a product offer.

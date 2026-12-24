# Gate 1 product comparison in Leptos (G01Af)

G01Af ports «Сравнение проектов · Продукт/Услуга» from
`apps/web/src/features/analytics` to `apps/web-rs/src/features/analytics`. It
uses the typed F02.2e contracts
([comparison contracts](rust-g01-comparison-contracts.md)).

| React reference                                   | Rust                             |
| ------------------------------------------------- | -------------------------------- |
| `product-comparison-view.ts`, its tests, CTA rows | `product_comparison_view.rs`     |
| `product-comparison.tsx`: block, writes           | `product_comparison.rs`          |
| `Guide`, `QueryNavigator`                         | `product_comparison/guide.rs`    |
| `CompetitorForm`                                  | `product_comparison/form.rs`     |
| `Match`, `MatchPanel`, `Ctas`                     | `product_comparison/matches.rs`  |
| `Queries`                                         | `product_comparison/queries.rs`  |
| `Grid`, its toolbar and cards                     | `product_comparison/grid.rs`     |
| `ComparisonCriteria`                              | `product_comparison/criteria.rs` |
| `Choice`                                          | `product_comparison/controls.rs` |
| `product-comparison-photo.tsx`                    | `product_comparison/photo.rs`    |
| `uploadSiteImage` (`lib/api.ts`)                  | `forms/site_image.rs`            |

`comparison_controls.rs` holds what both comparisons use: the relevance select,
the checkbox and the text field that show the saved value, and list items by
their key. `forms/site_image.rs` is the one photo upload of this block and of
the site audit (G01B), whose `image_src` this block uses.

## Behavior

- Every write goes through one `Serial` queue. Most answer with the whole block,
  which is stored without reading anything else; a removal and an addition read
  the block again; the relevance is shared with «Семантика и спрос» and reads
  the whole project again, as does any failed write.
- The chosen phrase, the notice, the open form and «Отменить» belong to the
  block and survive a failed read. The texts of the form, the filters and the
  page of the columns do not.
- Radio buttons, checkboxes and the select show the saved value until the server
  has answered. The browser moves the mark itself, so the handler puts it back.
- «Цена» in the form keeps digits and one separator. The handler writes the
  cleaned value into the field, because an unchanged signal would not.
- A photo is scaled to at most 560 px and encoded as WebP in the browser, with
  the same canvas calls as in React.
- A field that is removed or moved while it has the focus gets `blur` too, and
  React ignores that. The company demand cells, both comparisons and the site
  audit save through the shared `on_leave` (`forms/blur.rs`), which now also
  ignores moved rows; `KeyedRows` no longer has a check of its own. Before this,
  a failed read could save half-typed text in the merged G01Aa and G01Ac blocks.
- «Отмена» of a removal keeps the focus on the button that then reads «Критерии
  сравнения», because React keeps that element.
- On a screen up to 700 px wide the columns show one competitor per page.

## React behavior kept as it is

These look like defects of the reference and are reproduced on purpose:

- «Фото сохранено» appears also when the server has refused the new photo; the
  error is shown at the top of the block at the same time.
- Text typed into the form while its request is under way is lost when that
  request succeeds.
- «Копировать ссылку на сайт» gives no answer, neither for success nor for a
  failure.

## Verification

2026-12-24, Chromium 160.0.8195.19, one disposable API and PostgreSQL, the
production React build and the optimized Trunk build. The scripts take
`GURU_REFERENCE_ORIGIN` and `GURU_RUST_ORIGIN`.

- `GURU_G00_OUTPUT=<dir> pnpm --filter @guru/web test:rust-g01af-pair`: 88/88
  exact pairs (light/dark × 1440/390, 22 states) with equal texts, values,
  opened blocks and disabled buttons. Decoded RGBA, no masks or tolerance.
  Complete Gate 1 pages with a selected product are compared; the React blocks
  which are not ported yet are hidden.
- `pnpm --filter @guru/web test:rust-g01af-journey`: identical observations of
  the whole block, the focus and the requests after 97 steps with 53 writes. It
  covers the guide, the form with its refusals and photos, marks with
  «Отменить», saves queued one after another, typing during a save, the columns
  and criteria, values changed in another window, a failed read and leaving
  during a save. The stored pictures are equal byte by byte.
- The journey compares request bodies without `null` and `not_relevant: false`:
  Rust sends them where React leaves the key out, and the API treats both the
  same.
- The journeys of G01Ac and G01Ab and the foundation smoke passed on the same
  build. The G01Ac journey now also leaves half-typed text in a field during a
  failed read.
- Playwright's fake clock gives timer ids that do not fit into the 32 bits of
  the WASM bindings, so a Rust timer could not be cleared in a test.
  `installClock` in `rust-g00-gate0-page.mjs` gives small ids, as browsers do.
- These numbers are from the head on top of G02c (#379). The results after the
  integration of the site audit (#380), with which the block shares the photo
  upload and the blur guard, are in the pull request.

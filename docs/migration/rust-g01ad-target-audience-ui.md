# Gate 1 target audience in Leptos (G01Ad)

G01Ad ports «Целевая аудитория · Компания» from
`apps/web/src/features/analytics` to `apps/web-rs/src/features/analytics`. It
uses the typed F02.2e contracts
([comparison contracts](rust-g01-comparison-contracts.md)).

| React reference                                | Rust                               |
| ---------------------------------------------- | ---------------------------------- |
| `audience-view.ts` and its tests               | `audience_view.rs`                 |
| `target-audience.tsx`: block, tabs, writes     | `target_audience.rs`               |
| `AudienceBlock` in `gate1-page.tsx`            | `AudienceCard`, same file          |
| `Panel`, the link to a Gate 0 segment          | `target_audience/panel.rs`         |
| `AudienceRow`, `AudienceRowValue`, its actions | `target_audience/row.rs`           |
| `ApproveEditor`                                | `target_audience/approve.rs`       |
| `starting-point/offer-history.tsx`             | `starting_point/offer_history.rs`  |
| `requestPortrait`                              | `segments.rs` of Gate 0, since G00 |

The offer history moved out of the Gate 0 foundation panel, which had its own
copy of `history()`; both blocks use the same code now.

## Behavior

- Every write except an approval goes through one `Serial` queue and answers
  with the whole block; everything else of the project is read again. An
  approval is sent at once and shows its error in its own form.
- The chosen tab, the queue and the error belong to the block and survive a
  failed read. Open editors do not.
- Another tab gets a new panel (React's `key`), so its editors are closed. A
  read keeps the panel and an editor with its text.
- Expanded rows and open histories are remembered per portrait and field.
- A text is saved on blur with the shared `forms/blur.rs`, so an editor that a
  failed read removes is not saved.

## React behavior kept as it is

These look like defects of the reference and are reproduced on purpose:

- «Открыть связанный портрет» in Gate 0 does not open the block.
  `requestPortrait` writes the old key `guru:open:…`, which `LazyDetails`
  ignores for a signed-in user. The portrait is remembered and chosen when the
  user opens the block.
- The panel scrolls into view 0.6 s after the first tab the user picks, not only
  on arrival from Gate 0.

## Verification

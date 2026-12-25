# Gate 3 paid tools on Leptos (G03B)

The React reference is `apps/web/src/features/implementation`. The operations
are in [the contracts](rust-g03b-ads-contracts.md).

## G03Bb Product tools with «Мастер кампаний» and VK Ads

| React                                          | Leptos                                             |
| ---------------------------------------------- | -------------------------------------------------- |
| `product-paid-tools.tsx`: rows and retargeting | `product_tools.rs`                                 |
| `master-card.tsx`, `vk-target.tsx`             | `campaign_card.rs` over `campaign_model.rs`        |
| `vk-row.tsx`, `vk-query.ts`                    | `vk.rs`                                            |
| `vk-stage.tsx`, `vk-stage-model.ts`            | `vk_stage.rs`                                      |
| `vk-creative.tsx`                              | `vk_creative.rs`                                   |
| The fields and selects of all of them          | `tool_fields.rs`: `LeaveField`, `Pick`, `ToolPill` |

- The block is in the product's plan. «Яндекс Директ / Поиск» (G03Bc) and the
  РСЯ card (G03Be) are not there yet; their places are marked in the code.
- **Rows:** a channel is hidden only when Gate 0 marks it «не нужен». The Direct
  placements swap places when Search and РСЯ are both shown. Without РСЯ «Мастер
  кампаний» is open from the start.
- **One card, two tools:** «Мастер кампаний» and «Таргет · VK Реклама» have the
  same fields under two generated types. `Campaign` holds either; the places
  where the React cards differ (texts, rows of a field, open targeting) stay
  different.
- **Saving:** a field saves when the user leaves it with another text, a select
  and a checkbox at once. Until the answer comes a select shows the saved value,
  as React's controlled one. A refused text stays in its field.
- **A new creative card** opens by itself; the card added before it closes.
- The dictionary has no `implementation.paidTools.master.note`, so the reference
  shows this key under the VK campaign card. Leptos does the same.
- Ideas of the organic SMM are always empty on the server; «Создать из идеи»
  does nothing without one, as in React.
- **The chosen product:** every saved choice now refreshes the sidebar, on every
  page with the product picker (`forms/product_selection.rs`), as React's
  handler of saved changes does.

### Checks

- `test:rust-g03bb-product-tools-journey`: React and Rust observations are
  identical.
- `test:rust-g03bb-product-tools-pair`: 88 exact pairs, 22 states × light and
  dark × 1440 and 390 px.
- The older journeys that change the product are identical too: Gate 0 product
  (G00b), Gate 1 product demand (G01Ae) and comparison (G01Af), site audit home
  (G01Ba), product services (G02f), G03Ab, G05Ab; also G03Ac, G03Ad, G03Ae and
  G03Ag.
- All of them ran on one fast build (LTO off, 16 codegen units) that also held
  G03Bc to G03Be: 1649 s, peak memory 7329 MB, WASM 25,181,981 bytes.

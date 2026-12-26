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

- The block is in the product's plan. G03Bc and G03Be add its Search and РСЯ
  cards.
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

## G03Bc «Яндекс Директ / Поиск · Продукт/Услуга»: audience and groups

| React                                                       | Leptos                                                                            |
| ----------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `product-paid-tools.tsx`: `SearchCard`, `Audience`          | `search.rs`, which has all writes of the card                                     |
| `paid-tools-step.tsx`                                       | `paid_step.rs`                                                                    |
| `search-groups.tsx`                                         | `search_groups.rs`, `search_editor.rs`, `search_phrases.rs`, `search_forecast.rs` |
| `search-summary.tsx`                                        | `search_summary.rs`                                                               |
| `direct-search-group.tsx` and the gallery of a Direct group | `search_direct.rs`, `direct_gallery.rs`                                           |
| The text of an ad with its length; the number formats       | `draft_field.rs`, `tool_numbers.rs`                                               |

- **Every write** returns all paid tools of the product. The answer replaces the
  shared query and refreshes the product visualization. Search, РСЯ and «Мастер
  кампаний» share a serial save queue. With overlapping blur saves, React can
  apply an older response last and show stale text. Leptos sends the next write
  after the previous response has been applied. The Search journey holds the
  first write's response and checks both edits on screen and on the isolated
  server.
- **Groups:** one editor is open at a time, and it is remembered with its step.
  A new group opens at once. A fixed group is shown but cannot be edited.
- **Rows without an id** (ads and quick links) keep their field while its text
  is saved. Callouts are told apart by their text, repeated ones by their
  occurrence.
- **What Direct knows of a group** is read once the editor opens. A failed
  refresh keeps the last facts and shows the error.

## G03Bd «Яндекс Директ / Поиск · Продукт/Услуга»: launch and approved plan

| React                                                    | Leptos                                                               |
| -------------------------------------------------------- | -------------------------------------------------------------------- |
| `search-launch.tsx`: the checklist and its groups        | `search_launch.rs`, `search_launch_group.rs`                         |
| `search-launch.tsx`: `SearchPlanStep`                    | `search_plan.rs`                                                     |
| `order-limit-plan.tsx`                                   | `order_limit.rs`                                                     |
| `direct-launch-status.tsx`, `DirectGalleryPlacements`    | `direct_status.rs`                                                   |
| `direct-strategy-summary.tsx`                            | `direct_strategy.rs`                                                 |
| `direct-ad-links.tsx` and the comparison of an ad        | `direct_links.rs`, `direct_comparison.rs`                            |
| `evaluation/approved-comparison.tsx`: the campaign field | `approved_campaign.rs`                                               |
| `lead-economic-limits.tsx` for one placement             | `features/lead_economic_limits.rs`, now with an optional `placement` |

- **Checks:** a box shows the saved state until the answer comes. A refused one
  is not ticked.
- **The plan** cannot be approved with an unsaved period or while another write
  of the card is running. A refused approval reads the block again, because the
  forecast may have changed.
- **Links to ads** are read when their block opens. Other ads or another address
  in GURU are another question to Direct. A failed reading marks the shown
  result as outdated, and this is remembered.

## G03Be «Яндекс Директ / РСЯ · Продукт/Услуга»: groups

| React                                                 | Leptos             |
| ----------------------------------------------------- | ------------------ |
| `rsya-card.tsx`, `rsya-query.ts`: the product's saves | `rsya.rs`          |
| `rsya-groups.tsx`, `rsya-competitor-sites.tsx`        | `rsya_groups.rs`   |
| `rsya-audience.tsx`: `RsyaAudienceFields`             | `rsya_audience.rs` |
| `rsya-ads.tsx`, `adIssue`                             | `rsya_ads.rs`      |
| `rsya-images.tsx`, `uploadAdImage`, `measureLink`     | `rsya_images.rs`   |

- **Opening the card by hand** starts its first group. Restoring or revealing
  the card does not. When only РСЯ is shown in its row, the card opens with the
  row.
- **The audience** is a draft until its button saves it. Empty key phrases mean
  «switched off», absent ones mean «not chosen».
- **Callouts and quick links** can have empty rows that only the page knows. A
  text typed into one stores it.
- **Pictures** are uploaded as they are (JPG, PNG or GIF up to 900 KB) and
  measured in the browser. Several files are added one after another, because
  every edit reads the stored group. A link that does not load is saved with an
  unknown size.
- A link with a broken `%` sequence is not added. React also reports «URI
  malformed» to the console; Leptos does not.

## G03Bf «Яндекс Директ / РСЯ · Продукт/Услуга»: launch and plan

| React                                                    | Leptos                 |
| -------------------------------------------------------- | ---------------------- |
| `rsya-launch.tsx`: `RsyaLaunchStep`                      | `rsya_launch.rs`       |
| `rsya-launch.tsx`: `LaunchGroup`; the audience's summary | `rsya_launch_group.rs` |
| `rsya-strategy.tsx`                                      | `rsya_strategy.rs`     |
| `rsya-plan.tsx`                                          | `rsya_plan.rs`         |

- The state of the campaigns, the strategy, the links to ads and the campaign of
  Gate 4 are the components of G03Bd with the РСЯ placement.
- **The plan's form** starts from the approved version, or from the start day of
  the campaign. Another version or start day starts it anew. It cannot be
  approved while another write of the card is running.
- «Открыть шаг 2» opens the goal step of Gate 2, which the page there brings
  into view.

## Product ads verification

The G03Bc browser journey ran against the isolated API with the React reference
and Rust Web
[CI release artifact](https://github.com/asyncfinkd/guru/actions/runs/51913935048).
The Rust build ID was `71677e8ffae3-my433xa1-1eef7e9f`. The local preview mapped
the artifact's synthetic API origin to the isolated API proxy and served the
compiled WASM and CSS as built. Foundation smoke passed 12 routes, three
redirects and four theme states.

| Slice | Browser journey                                                        | Exact React/Rust pairs |
| ----- | ---------------------------------------------------------------------- | ---------------------- |
| G03Bc | Normal observations matched. The held-response save regression passed. | 72 (18 states)         |
| G03Bd | Matched on `0b4f090eddae-my2kpwh4-011af974`.                           | 80 (20 states)         |
| G03Be | Matched on `0b4f090eddae-my2kpwh4-011af974`.                           | 52 (13 states)         |
| G03Bf | Matched on `0b4f090eddae-my2kpwh4-011af974`.                           | 52 (13 states)         |

Every capture state ran in light and dark themes at 1440 and 390 pixels. The
G03Be pairs used the earlier product group build
`075aff0bed6f-my2b90tj-3dcdf948`. The updated shared Wordstat readout also
passed four paired desktop and mobile captures of the filled company demand view
and four of the filled product demand view.

Run the `test:rust-g03bc-search-groups-*`, `test:rust-g03bd-search-launch-*`,
`test:rust-g03be-rsya-groups-*` and `test:rust-g03bf-rsya-launch-*` scripts in
`@guru/web` with the local origins and output directory from the
[visual harness](rust-visual-harness.md).

## G03Bg Company Search and РСЯ groups

`company_search.rs` groups confirmed phrases by intent and opens the editor for
one group at a time. `company_groups_model.rs` builds the available and assigned
phrase choices. `company_rsya.rs` edits the segment, landing page, interests and
offer. Both cards use `group_budget.rs` to show the calculated estimates.

## G03Bh Company launch and plan

`company_launch.rs` selects one company Search or РСЯ group and opens its
preparation settings. The company launch draft uses the shared РСЯ image fields
and retains the selected preview. It reads a comparison for the selected landing
from Gate 2 and uses the existing Direct state, strategy and ad-link components.
`company_paid_plan.rs` shows the plan, shared budget and approved versions for
the selected group.

The company group and launch journeys match on the isolated API. They cover
group selection and draft saves, refused versions, Direct facts, plan approvals
and the links back to their sources. A focused browser check opened and focused
all five paid product targets in both frontends.

All 60 group pairs and all 60 launch pairs matched across light and dark themes
at 1440 and 390 pixels. The group matrix used build
`125dc653a632-my43phtq-7047ccb2`. The launch matrix and both matching journeys
used `60be2248f5b6-my457ftf-ab9a5dda`, whose runtime source and stylesheet match
[PR #426's standalone build](https://github.com/asyncfinkd/guru/actions/runs/51920369761).
The three previously different approved-plan date states also matched on that PR
build at 390 px in dark mode.

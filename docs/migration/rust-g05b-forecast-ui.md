# Gate 5 forecasting in Leptos (G05)

React reference: `apps/web/src/features/forecasting`. The typed operations and
shared queries are in
[rust-g05a-forecast-contracts.md](rust-g05a-forecast-contracts.md); the slices
are listed in PLAN.MD.

## G05Ab: the page, the overview, «Прогноз и факт» and «Источники»

`features/forecasting/page.rs` has the header with «Объект анализа», the exports
and the two workflow groups. `overview.rs`, `history.rs` and `sources.rs` port
their React blocks; `overview_model.rs`, `priority_target.rs` and `targets.rs`
have the rules with unit tests. `features/evaluation` starts with the fragments
of Gate 4 and the number and date formats that other gates use.

- The page keeps its own object per project. Choosing a product also saves the
  shared selection of the other gates; a refused save does not change the page.
- The navigator opens a product's step with that product, also while the page is
  shown. This is not remembered.
- Another object starts a new section with its own remembered disclosures; a
  product that no longer exists shows the company.
- A recommendation is shown only for the same plan, goal and fact as the card. A
  failed refresh replaces the card with its error, as in React; a successful one
  keeps the card's button and its focus.
- A link of the card to a product's block selects the product first. Links to
  Gates 4 and 5 and those of the company are plain links.

Open decision: when the catalog cannot be read, React never settles. Its section
mounts, a block inside it reads the catalog again, the page returns to the
loading state, and so on about every seven seconds, with the error visible for
about 0.1 s. The Leptos page shows the error and the company's forecast after
the usual three retries.

Checks of 2026-12-25, on an optimized build from before the last rebase onto
main:

- `test:rust-g05ab-page-journey`: React and Rust observations are identical.
- `test:rust-g05ab-page-pair`: 72 exact pairs, 18 states × light and dark × 1440
  and 390.
- The foundation smoke (12 routes, 3 redirects, 4 theme states) and the Gate 1
  Unit Economics journey pass.

The approved plan, its recommendation and the locked forecasts are synthetic
answers of the API in these checks.

## G05Ac: goal, period, inputs and the market limits

`command.rs` has «Цель и период» and «Исходные показатели»; `plan_context.rs`,
`baseline.rs` and `market_boundary.rs` port the blocks inside and after them.
`features/reports` starts with the measured results of pages, which the reports
of Gate 6 also show.

- Only the period writes. One save is pending for all of its controls; the date
  and the days are saved on blur, and another saved value starts a new field.
- The approved plan stays the saved one until the server has accepted another.
- While the forecast is being read again, the market limits wait for it instead
  of showing the previous result.
- «Подтверждённый бизнес» uses the shared read-only Gate 4 cohort view (G04Ag).

On 2026-12-26, the optimized CI artifact `a20ae03e4f23-my4309ja-f5872ab4` used
the exact Git tree of [PR #419]. A browser fixture mapped its synthetic API
origin to the isolated local API. The WASM and CSS hashes matched the CI
artifact.

- `test:rust-g05ac-command-pair`: 64 exact screenshot and browser state pairs,
  16 states × light and dark × 1440 and 390.
- `test:rust-g05ac-command-journey` and `test:rust-g05ab-page-journey`:
  identical React and Rust observations. The Gate 1 Unit Economics journey
  opened the actual Gate 5 command panel.
- The foundation smoke passed 12 routes, 3 redirects and 4 theme states. Native,
  WASM, web and contract CI passed. [Rust web CI]

[PR #419]: https://github.com/asyncfinkd/guru/pull/419
[Rust web CI]: https://github.com/asyncfinkd/guru/actions/runs/51913697649

## G05Ad: «Прогноз Aladdin» and «Рекомендации Aladdin»

`aladdin.rs` has both blocks and «После корректировок», `current_forecast.rs`
the forecast of the approved plan with its evidence, `priority_card.rs` and
`priority_evidence.rs` the recommended action, its alternatives and history.

- The recommended action is shown only with the plan, goal and fact it was
  computed from.
- «Сброс подтверждений», «Подтвердить» and the link to a recorded change answer
  with the whole block; the sidebar is read again.
- Open disclosures, the chosen change and the focus stay during a refresh.
- React's `PriorityActionCard` is only used with `detailsOnly`, so only that
  form is ported; the action itself is in the overview.

On 2026-12-26, the optimized CI artifact `05695fbd1b8f-my44x7a7-997d1741`
matched the verified merge tree of [PR #424]. The browser fixture directed API
calls to the isolated local API, and the WASM and CSS hashes matched the CI
artifact.

- `test:rust-g05ad-aladdin-pair`: 72 exact screenshot and browser state pairs,
  18 states × light and dark × 1440 and 390.
- `test:rust-g05ad-aladdin-journey` and `test:rust-g05ac-command-journey`:
  identical React and Rust observations. Refused writes complete after Chromium
  has applied the disabled button and its focus transition.
- The foundation smoke passed 12 routes, 3 redirects and 4 theme states. Native,
  WASM, web and contract CI passed. [Aladdin CI]

[PR #424]: https://github.com/asyncfinkd/guru/pull/424
[Aladdin CI]: https://github.com/asyncfinkd/guru/actions/runs/51919155646

## G05Ae: «Маркетинговая воронка 5A»

`funnel.rs` has the stages with their checklist and «Показатели»,
`stage_aladdin.rs` each stage's recommendations and «После корректировок», and
`traffic/ecommerce_report.rs` the Ecommerce visits of a product, which Gate 4
also shows.

- A stage keeps its controls and their focus while its answers are read again;
  each recommendation has its own save and error.
- The visits are read for the measured days of the plan, else for those of the
  initial facts, and again for every kind of traffic. Metrika's refusal is shown
  at once, without retries.
- The link to the confirmation of the items opens Gate 2 with that product.
- «Подтверждённые заявки, заказы, оплаты и возвраты» of «Act» uses the same
  read-only cohort view as the forecast inputs.

## G05Af: «Цикл обучения»

`learning.rs` has the lock form, the fixed forecasts with their journal and the
knowledge base, `learning_review.rs` the diagnosis and the decision, and
`campaign_lock.rs` the forecast of an approved campaign.

- The company has only the campaign forecast; the cycles belong to a product.
- Fixing a campaign forecast stays pending until the locks have been read again.
- Typed hypotheses, journal fields and the note of a closed cycle stay during a
  refresh. A saved journal entry empties its form; the lock form keeps its text.

On 2026-12-26, the optimized application artifact
`f136b7d633b3-my46p2gb-02d10522` for [PR #428] matched 64 funnel and 68 learning
screenshot and browser state pairs. Both behavior journeys and foundation smoke
passed. The matching browser and proxy workflow checks passed on the merge head.
[Final CI]

[PR #428]: https://github.com/asyncfinkd/guru/pull/428
[Final CI]: https://github.com/asyncfinkd/guru/actions/runs/51926749453

## G05Ag and X02.2: shared cohorts and complete-page comparisons

The inputs and the Act stage use G04Ag's confirmed-business period query and
read-only view. The query follows the chosen company or product and reads only
current variants. Each disclosure keeps its own selected cohort.

`test:rust-g05-complete-page-pair` captures five unmasked Gate 5 page states in
light and dark at 1440 and 390. The matrix includes the company overview, open
command, Aladdin, funnel and learning views in both scopes, and the two expanded
business disclosures with real imported and confirmed business fixture data.

The same unmasked suite matched all 12 overview, expanded company and reviewed
product pairs on the #428 baseline. The eight expanded-business pairs recorded
six pixel and state differences and two narrow company page-height differences.

The optimized follow-up artifact `3dc9f435a1ee-my48ag19-a51b8b3f` matched all 20
unmasked screenshot and browser state pairs. That includes all eight expanded
confirmed-business cases. The command, funnel and learning journeys matched
React against the isolated API. The Gate 6 efficiency journey also verified the
same confirmed cohort, paid item, payment, refund and closed lead without
browser writes. Foundation smoke passed. [Follow-up build]

[Follow-up build]: https://github.com/asyncfinkd/guru/actions/runs/51929360902

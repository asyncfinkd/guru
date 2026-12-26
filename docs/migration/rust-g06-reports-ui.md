# Gate 6 reports in Leptos (G06b–G06f)

The Gate 6 page, ported from `apps/web/src/features/reports`. The company's
report and the report of the product chosen in «Продукт/Услуга» have the same
sections. All data and refreshes come from the queries of
[G06a](rust-g06a-report-contracts.md).

The fixture `rust-g06-fixture.mjs` seeds both sides through the API. The pairs
give snapshots, events and confirmed actions fixed times and ids in the answers,
because the server takes them from its clock.

Verified against production React on one isolated API, on an optimized build
without LTO (16 codegen units) of the whole stack G06b–G06e, with main
`0cf12ee0`. Pairs cover light and dark themes at 1440 and 390 px.

## «Точка отсчёта» (G06b)

- The first snapshot, its later versions with the newest first, their sources,
  «Текущая цель» and «Зафиксировать точку отсчёта» with its held, refused,
  repeated and unchanged answers.
- `CompanyGoalMetricLink` opens the metric of the current goal in Gate 0; Gate 5
  uses it as well.
- **Fixed on the way:** a saved product selection did not read the sidebar
  again. React's global handler does that after every successful mutation, so
  `SelectionMutations` now does it for every picker.
- **Verified:** 52/52 exact pairs (13 scenes); journey with 21 identical
  observations and 6 identical writes.

## «Журнал и выводы» with «Все задачи проекта» (G06c)

- **Rows:** a text is saved when it loses the focus. The date and the status
  show what is saved until the answer comes. Each row and each section shows the
  error of its own last write.
- **Order:** a dragged row is dropped before or after another one of its
  section.
- **Open sections** keep React's storage key, shared with «+ Новая задача» of
  the sidebar. A sidebar step opens a section without remembering it.
- **Results:** a result that is open with its row has the height of its text;
  one opened later keeps two lines until its text changes. That is how React
  behaves, so it is reproduced.
- **PDF** opens a printable page in a new window; **CSV** is the server's file.
  Both exist for the journal and for the report.
- **Verified:** 68/68 exact pairs (17 scenes); journey with 37 identical
  observations and 28 identical writes, printed pages and files included.

## «История развития» and «Действия календаря» (G06d)

- The last ten events and «Более ранние события», each with its source while the
  record exists. The list stays open when a journal edit or a new snapshot adds
  events.
- «Открыть в календаре» keeps the action's day and scope as the calendar's view
  under React's storage key.
- **Verified:** 24/24 exact pairs (6 scenes); journey with 15 identical
  observations.

## «Динамика результатов» and «План, прогноз и факт» (G06e)

- `ReportPageFacts` with the formats and Gate 4 fragments it needs comes
  unchanged from the Gate 5 slice G05Ac, which shows the same facts.
- Campaign comparisons: the metrics table, the goal with its intervals and their
  evidence, links to the exact report, and linking a change to its forecast.
- **Test data:** these results need imported Direct reports, an approved plan
  and a stored forecast. The checks put them into the server's answers and
  answer the link request themselves. The API's own tests cover the real writes.
- **Verified:** 24/24 exact pairs (6 scenes); journey with 11 identical
  observations and 4 identical writes.

## «Эффективность и факторы» (G06f)

The report reads the confirmed business cohorts of the company and selected
product through the existing Gate 4 contract. The shared selection model
preserves the campaign, placement, landing, report and date boundaries. A
product report can show sold-product evidence from a different acquisition
scope. Its acquisition totals are shown for its own cohorts.

The section shows the period identity, confirmed counts and money, economic
limits, sold products and read-only ledger history through the shared business
components in `features/evaluation`. The editable Gate 4 business and finance
workflow is tracked separately in G04Ag.

`pnpm --filter @guru/web test:rust-g06f-efficiency-pair` captures the complete
report across both themes and viewport sizes, including empty, loaded, pending
and failed business reads, selection, and a cross-product ledger. The fixture
seeds the reports through the isolated API and supplies stable representative
business cohorts for the paired comparisons.

`pnpm --filter @guru/web test:rust-g06f-efficiency-journey` imports a genuine
Direct report into the isolated API, confirms a product landing and records a
sale, payment, refund and closed lead. It compares the company and product
reports, including selection between saved records, and checks that viewing the
reports sends no writes.

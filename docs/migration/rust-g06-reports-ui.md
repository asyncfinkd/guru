# Gate 6 reports in Leptos (G06b–G06e)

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

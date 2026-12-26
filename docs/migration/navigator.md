# X01a — Navigator routes

The rest of the navigator panel after the selection form (F05.2b3): the goal
route, the quick routes «Компания целиком» and «Продукт или услуга целиком», the
product sidebar lists and the deep links.

| React (`features/navigator`)            | Rust                                     |
| --------------------------------------- | ---------------------------------------- |
| `navigator-route.tsx`                   | `GoalRoute` (`navigator/routes.rs`)      |
| `navigator-quick.tsx`                   | `QuickRoute` (`navigator/routes.rs`)     |
| `navigator-missing.tsx`                 | `MissingDetails` (`navigator/routes.rs`) |
| `navTarget` (`navigator-anchors.ts`)    | `nav_target` (`navigator/targets.rs`)    |
| `navigator-*-model.ts`, `unit-title.ts` | `navigator/targets.rs`                   |
| `product-sidebar.ts`, `GateLink`        | `ProductSidebar`, `routes/shell.rs`      |
| `use-open-target.ts`, `revealTarget`    | `navigator/open_target.rs` (G01C.2b)     |

`targets.rs` has no browser code, so the cases of `navigator.test.ts` and
`navigator-missing.test.ts` run as native tests.

## Behaviour to know when porting a gate

- `nav_target(gate, key, level, product)` is the only list of step addresses. A
  gate page must give its blocks the ids and `data-*` attributes used there;
  then steps, «Не хватает:» lines and sidebar lists open them without changes.
- A gate that keeps the target in a lazily mounted group needs `parent`: it is
  opened first, and is revealed itself if the target does not appear.
- Opening a product step first saves the shared product selection, then changes
  the route, then opens, focuses and scrolls to the block.
- A click in a company list only opens the block and leaves the focus on the
  link; a navigator step also moves the focus into the block.
- Until the product's steps have loaded, the sidebar shows the company lists.
- Another view, product or goal mounts the panel area again, so the focus and
  the chosen source gate are reset, as in React.

`LeadEconomicLimits` had a second copy in `analytics/unit_economics.rs`; both
users now share `features/lead_economic_limits.rs`.

## Not verified yet

The remaining Gate 1 and Gate 2 destinations still need browser checks. The Gate
4 Search card can be opened and focused, while its dedicated workspace and exact
Direct report link remain in G04Af. The Gate 4 finance quick step reaches the
scope, and its confirmed business and customer destinations remain in G04Ag. The
Gate 6 company efficiency destination remains in G06f and depends on G04Ag.

The two passport steps are checked on the real page by the X01b journey
([passport.md](passport.md)).

Gate 2 company services: the G02a journey opens three of them and one missing
step of each on the real page, with the focus inside
([rust-g02-traffic-ui.md](rust-g02-traffic-ui.md)). Its other blocks follow with
their slices.

## Verified destinations (2026-12-26)

The behavior journey additionally checks that focus moves into the actual Gate 1
product demand, Gate 2 product lead check, and Gate 3 product message blocks. It
also opens the actual company and product «Журнал и выводы» sections from the
Calendar and Reporting goal route. The product case selects a different catalog
product and checks the saved selection through the API. Only the goal-route
prerequisites are marked complete in the browser fixture.

The expanded journey opens and focuses all five paid product cards in Gate 3. It
checks the actual company and product import scopes in Gate 4 and opens a file
chooser from the product РСЯ report card. Gate 5 checks the selected product's
overview and the company and product Aladdin recommendations with the
corresponding analysis object selected. Gate 6 also opens the actual product
«План, прогноз и факт» section and checks the saved product selection.

### Gate 4 Search and confirmed finance

The product Search destination opened its real XLSX chooser. Both finance quick
routes focused the right scope. Each Search report-fact address opened its
finance disclosure with the seeded confirmed report, and «К заявкам» opened the
corresponding confirmed ledger. Product navigation restored the selected product
after the fixture deliberately switched to another one.

The paired journey matched React `b27c48569d13-react-shell` and the integrated
Leptos build `68e3c50e2219-my48nugq-cdfc40b1` against one isolated API.
[Standalone build](https://github.com/asyncfinkd/guru/actions/runs/51930395797)

### Gate 5 awareness

The Gate 5 awareness quick route now focuses the actual stage in both scopes,
opens «Маркетинговая воронка 5A» and exposes its Aladdin recommendations. The
product route checks both «Объект анализа» and the shared saved selection. The
full journey matched 48 states on the merged Gate 5 app build
`f136b7d633b3-my46p2gb-02d10522` against the same isolated API.
[Standalone build](https://github.com/asyncfinkd/guru/actions/runs/51924289068)

### Gate 6 confirmed report efficiency

The company «Оценка результатов» route opened and focused «Эффективность и
факторы». The same paired journey verified the seeded report identity, sold
products and recorded refund in its read-only confirmed ledger.

```sh
pnpm --filter @guru/web test:rust-navigator-confirmed-destinations
```

## Reproduction

The stack is the one of [project-shell.md](project-shell.md).

```sh
GURU_NAVIGATOR_OUTPUT=/path/to/evidence \
  pnpm --filter @guru/web test:rust-navigator-pair
```

`GURU_NAVIGATOR_SCENARIO` runs one scenario, or the journey alone with
`behavior`. The panel scrolls inside itself, so the pairs use viewports high
enough to show all of it, and the script fails if anything stays hidden.

## Verified results (2026-12-23)

Production React preview against the optimized Trunk build on one isolated API:

- 72/72 exact pairs, without masks, tolerance or retries: 18 states × light/dark
  × 1440/390. Goal route on both levels, with open lists, past its first steps,
  unavailable, external, without a gate, complete, with a deleted product and
  loading; quick routes with fields, steps, a blocking decision, no product,
  loading, the product sidebar lists and all steps done.
- The complete, advanced and loading states change the real `/navigator`
  response in the browser, the same way on both sides.
- Identical 27-step journey: texts and states of the whole sidebar, focus, URLs,
  requests, the stored navigator state and disclosures. It opens targets on Gate
  0 (goal step, missing field, next action, company and product list steps) and
  Gate 1 (company demand, Unit Economics).

The journey found two faults that the native tests could not: a comparison that
the view macro read as the end of a tag, and a `<select>` that kept its focus
because Leptos rebuilds a view of the same type in place.

## Waiting before a capture

`settleVisualPage` now also waits until no `/api/` request is open.
`networkidle` resolves at once after the first idle moment of a page, so a
sidebar or navigator response that came after an action could be missing from
one side. Scenarios with a held response already opt out with
`waitForNetworkIdle: false`.

Evidence: `guru-rust-baseline-evidence/X01a/` (`paired/manifest.json` with the
captures and the journey, `regressions/`).

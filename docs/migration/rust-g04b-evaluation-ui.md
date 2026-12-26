# Gate 4 evaluation in Leptos (G04)

React reference: `apps/web/src/features/evaluation`. The typed operations and
shared queries are in
[rust-g04a-evaluation-contracts.md](rust-g04a-evaluation-contracts.md); the
slices are listed in PLAN.MD.

## G04Ab: the page, its tools, the product picker and the export guide

`page.rs` has the company's and the product's part, `tool_groups.rs` the groups
with their cards and the Webmaster checklist, `picker.rs` the product picker and
`guide_panel.rs` the export guide. `active_tool.rs` and `export_guide.rs` have
the rules and texts with unit tests; the choice of a tool is stored under the
same preference, in the same form, as in React.

- One tool of the company or of the selected product is active. A click on its
  open card only closes it. Every product keeps its own choice.
- A link to a tool, a fact, a linked change or a registry opens the tool without
  changing the remembered choice.
- The picker writes the shared selection of all gates; the choice is shown while
  it is being saved, and a refused one goes back.
- A refresh keeps the open guides and the focus.

## G04Ac: reports and import history

The tool card and «Дополнительный импорт и история» share `ImportFlow`. The
browser reads CSV, TSV and TXT, and the spreadsheet API parses XLS and XLSX. The
preview shows the source metadata, attribution, warnings and matching versions.
Confirming a report can create, skip or revise a version. The history includes
refused files and supports deleting an import and its associated data.

The import journey feeds both frontends real CSV and XLSX files against an
isolated API. It covers changing the metadata, confirming or cancelling, an
import that completes after its card closes, and both answers to the deletion
dialog. The screenshot fixture uses fixed API responses for dates and
intermediate states such as an import in progress.

The browser checks use the same local setup as the
[paired visual harness](rust-visual-harness.md). Set `GURU_REFERENCE_ORIGIN` and
`GURU_RUST_ORIGIN` to the two local frontends. For each screenshot command, set
`GURU_G00_OUTPUT` to a separate output directory.

```sh
pnpm --filter @guru/web test:rust-g04ab-page-journey
pnpm --filter @guru/web test:rust-g04ac-imports-journey
pnpm --filter @guru/web test:rust-g04ab-page-pair
pnpm --filter @guru/web test:rust-g04ac-imports-pair
```

## Browser evidence

The 2026-12-26 checks used the production React reference at `e1b04380`. The
[CI standalone build](https://github.com/asyncfinkd/guru/actions/runs/51915105404)
`fdb3fe7ddd2e-my43ibrw-b6b3baf6` ran against the same isolated API. A local
fixture script mapped the build's synthetic API hostname to the loopback proxy
and preserved the WASM and CSS assets.

- The foundation smoke passed 12 routes, 3 redirects and 4 theme states.
- The Gate 4 page journey matched its observed UI states, stored preferences,
  focus, requests and writes. The registry link opens the disclosures that
  contain its tool without writing preferences.
- Both journeys and the foundation smoke passed again on local optimized build
  `176c87f70fdf-my44a483-b578cff0` with the registry link correction.
- The page matched all 52 pairs (13 states × light and dark × 1440 and 390 px).
- The import UI matched all 60 pairs (15 states × light and dark × 1440 and 390
  px). The import journey matched the displayed states, parsed spreadsheet data,
  report requests, writes and deletion confirmations.
- The import journey records background catalog reads separately. Their timing
  varies with cache freshness.
- When a failed company tools read is already retrying as the saved product
  loads, Rust can finish the older retry sequence in the background. The active
  scope shows the same error and recovery as React.

## G04Ad: plan and fact

The active card reads observation rows, plan lines, and comparable periods from
the shared evaluation query. It uses the approved-comparison endpoint for the
applicable Direct placement and the existing plan-link mutation to confirm or
clear a campaign's plan. Metrika shows confirmed landing values, Ecommerce
visits for the selected product and the existing lifecycle summary. Webmaster
shows coverage, daily totals, and exact query-to-URL evidence with links to the
source semantics in Gate 1.

The plan-fact journey seeds a Gate 3 campaign card and imports a real RSYA
report. It compares plan-link confirmation, a refused removal, persistence after
reload and unlinking against one isolated API. The paired visual fixture covers
fact and comparison tables, plan links, selected Direct goal data, and Metrika,
Ecommerce and Webmaster landing results.

```sh
pnpm --filter @guru/web test:rust-g04ad-plan-facts-journey
pnpm --filter @guru/web test:rust-g04ad-plan-facts-pair
```

The optimized local build `a10281df8557-my46l1al-9cd2757e` passed all 28
full-page pairs in light and dark themes at 1440 and 390 CSS pixels. Each pair
matched its React reference pixel-for-pixel, with identical browser-visible
state and repeated reference captures. The build used `web-release` with LTO
disabled and 16 codegen units for local verification. The paired journey and
foundation smoke passed against the same isolated API.

## G04Ae: campaign registry and change journal

The active card renders the scoped analytical disclosures, the campaign registry
with its four filters, and Direct landing confirmation at campaign, group, and
ad level. The change journal shows imported structure events and supports
creating, editing, and deleting iterations. The comparison disclosures show the
current and previous report windows, evidence, and measured change.

The local optimized build `93d8800e8dd0-my47e8ob-27612aec` matched all 32
full-page pairs in light and dark themes at 1440 and 390 CSS pixels. The pairs
cover the company analytical readouts, landing choices and ambiguity, journal
editing and comparison, plus the product iteration form. The build used
`web-release` with LTO disabled and 16 codegen units. The paired browser journey
confirmed a landing and verified iteration creation, editing, reload, and
deletion against an isolated API. Foundation smoke passed.

```sh
pnpm --filter @guru/web test:rust-g04ae-analysis-journey
pnpm --filter @guru/web test:rust-g04ae-analysis-pair
```

## G04Af: Search and exact Direct reports

The Search workspace presents saved report revisions, campaign selection, XLSX
preview and confirmation, report levels and pagination, campaign goals, gallery
facts, and date-specific economic diagnostics. The exact Direct report route
uses the campaign, placement, landing, report ID and dates. It can open an
archived version, retain the saved product selection and report when the
requested evidence is unavailable.

The paired XLSX journey matched 18 states and 12 real import requests. Its
narrow build matched all 52 control pairs in both themes and viewports. The
integrated paired journey verified current, archived and unavailable exact
report routes with the real API, including dismissing a report and restoring the
saved product. The report matrix exercises partial API facts, pagination,
confirmed zero values, and the economic limits of the selected saved version.

## G04Ag: confirmed business and finance

Search and РСЯ share the same report selection in the ledger and finance. The
ledger records verified leads, orders, items, payments, refunds, costs and
customer links with optimistic version checks. It preserves unsaved fields when
the operator cancels a report change. Finance reads the selected report and
opens its corresponding ledger. Report scope, acquisition and sold-product
totals follow the same selection used by the read-only Gate 6 report.

The integrated
[standalone build](https://github.com/asyncfinkd/guru/actions/runs/51930395797)
matched the paired API journeys for Search and РСЯ. The РСЯ journey verifies 15
sequential ledger updates and a separate profit confirmation. The Search journey
verifies a write, a refreshed lead count and a retained finance selection after
opening the report again. Both run against one isolated API.

The
[follow-up standalone build](https://github.com/asyncfinkd/guru/actions/runs/51932904484)
`007fe36fd51c-my49gvbn-efc0575a` matched all 24 full-card Search report pairs
and all 28 Gate 4 business and exact-report pairs. The latter cover company
finance, product ledger edits, the customer link form, current Search deep
links, and archived РСЯ deep links. Both matrices compare matching visible
state, repeatable React references and exact pixels across light and dark themes
at 1440 and 390 CSS pixels.

```sh
pnpm --filter @guru/web test:rust-g04af-search-controls-journey
pnpm --filter @guru/web test:rust-g04af-search-controls-pair
pnpm --filter @guru/web test:rust-g04af-search-reports-pair
pnpm --filter @guru/web test:rust-g04af-exact-journey
pnpm --filter @guru/web test:rust-g04ag-business-journey
pnpm --filter @guru/web test:rust-g04ag-business-pair
```

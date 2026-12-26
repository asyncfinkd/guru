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

## Remaining Gate 4 slices

G04Ad covers plan, facts and landing metrics. G04Ae covers the campaign registry
and iteration journal. G04Af ports the Search workspace and exact Direct report
links. G04Ag covers confirmed business and its links to customers and economic
limits.

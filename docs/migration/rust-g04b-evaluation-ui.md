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

## Not ported yet

The active card shows only the guide, the Gate 3 sources and the disabled AI
button. Its imports are G04Ac, the plan and the facts G04Ad, the analysis
sections G04Ae, the Search workspace and the links to one exact report G04Af,
and confirmed business G04Ag.

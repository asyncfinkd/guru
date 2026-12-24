# Gate 3 marketing and content in Leptos (G03A)

React reference: `apps/web/src/features/implementation`. The typed operations
and shared queries are in
[rust-g03a-content-contracts.md](rust-g03a-content-contracts.md); the slices are
listed in PLAN.MD.

## G03Ab: the page and «Что мы доносим до клиента»

`features/implementation/page.rs` has the header with the exports, the company
section and the section of the selected product. `message.rs`,
`message_logic.rs` and `creative.rs` port the message block for both; `model.rs`
has their rules with unit tests.

- The logic is read on its first open. React gives that block no name, so it is
  not remembered; the disclosures inside it are.
- A fact links to the block of its field: the company's blocks, or the
  product's, with «Продукт/Услуга» of Gate 0 as the fallback there. A fact
  without a gate is plain text.
- The creative editor starts from the approved version, or from the proposal of
  the server. Another approved version starts a new editor. The approved version
  cannot be approved again until the draft or its sources change.
- One variant is edited at a time in all stages. An answered save replaces the
  message and reads the plan, the visualization and the materials of the same
  scope again.
- Another product starts new forms.

Checks of 2026-12-24: the journey is identical in React and Rust, and all 80
pairs are exact (20 states × light/dark × 1440/390). The pairs hide the React
blocks that are listed below as not ported.

## G03Ac: «Контент-план»

`plan.rs`, `plan_direction.rs` and `plan_activity.rs` port the plan of the
company and of a product, `tools.rs` the company's tools, `reveal.rs` the jumps
between blocks. `plan_model.rs` has the rules with unit tests.

- While another priority loads, the shown plan stays and the period is locked.
- The period is saved 400 ms after the last change and a tool's service after
  500 ms. `later.rs` saves a waiting change at once when its form leaves, also
  to another gate or product. A count that is not a whole number is not saved.
- The saves of the period, of the base plan and of the services run one after
  another, each kind on its own, as with React's mutation `scope`.
- A change of the plan stays pending until the plan has been read again, as in
  React. A new activity opens and gets the focus then.
- A tool group appears at the activity it was opened at. A product's plan has no
  tool groups.
- «Открыть исполнитель» marks the «Портфолио / кейсы» page in Gate 0, or shows
  the platform block when there is no such page.
- «К плану и календарю ↓» and «Сформировать идею» lead to the visualization and
  the materials, which are not ported yet; until then they do nothing.

Checks of 2026-12-24: the journey is identical in React and Rust, and all 88
pairs are exact (22 states × light/dark × 1440/390). The four pairs of
`tool-refused` come from a second run on the same build, after a wrong selector
in the script was corrected. The journey of G03Ab is identical on this build
too.

## Not ported yet

The creative materials, the plan's visualization, the blog and the marketing
calendar are the next slices of G03A. The paid tools at the end of the plan and
the links `#g4-…-direct-search` and `#g4-…-direct-rsya` come with G03B.

As in every Rust save, the answer shows before the sidebar has been read again;
see «Known difference» in [rust-g02-traffic-ui.md](rust-g02-traffic-ui.md).

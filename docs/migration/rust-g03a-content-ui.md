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

## Not ported yet

The content plan, its materials and visualization, the blog and the marketing
calendar are the next slices of G03A. The links `#g4-…-direct-search` and
`#g4-…-direct-rsya` open cards of the paid tools and come with G03B.

As in every Rust save, the answer shows before the sidebar has been read again;
see «Known difference» in [rust-g02-traffic-ui.md](rust-g02-traffic-ui.md).

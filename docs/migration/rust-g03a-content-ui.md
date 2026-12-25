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

Checks of 2026-12-24: the journey is identical in React and Rust, and all 88
pairs are exact (22 states × light/dark × 1440/390). The four pairs of
`tool-refused` come from a second run on the same build, after a wrong selector
in the script was corrected. The journey of G03Ab is identical on this build
too.

## G03Ad: «Версии утверждённого креатива»

`materials.rs` lists the versions prepared for the plan and `material_form.rs`
has their form, for the company and a product. `material_model.rs` has the rules
with unit tests.

- A version needs an approved creative that is not stale and at least one
  offered format. Without them a saved version shows its texts only.
- Another format writes the texts anew until one of them, the stage or the
  context was changed by hand. A stage that was set and taken back counts as a
  change. A saved version and an event of the calendar keep their texts.
- An event of the calendar brings its texts and its day, which is then locked.
  Without a clear format it cannot be bound.
- The stage is recommended once the goal, the segment and, for a product with
  jobs, the job are known.
- Another saved revision or another approved creative starts a new form.
- A failed read shows only the error, also when an earlier answer is known.

Checks of 2026-12-25: the journey is identical in React and Rust, and all 52
pairs are exact (13 states × light/dark × 1440/390). They ran on one build that
holds G03Ad to G03Ag, without LTO and with 16 codegen units; the scripts of a
slice hide the blocks that follow it.

## G03Ae: «Визуализация идей контент-плана»

`visualization.rs` ports the summary, `visualization_paid.rs` the Direct
placements of a product and `visualization_week.rs` the week with its bank. The
labels, filters and moves are in `plan_model.rs` with unit tests.

- The plan and its visualization share one priority per company or product. The
  shown week and the filter of kinds are not remembered.
- While another week or priority loads, the shown one stays; a failed read of a
  view that is not known shows only the error.
- An activity is dated with its list, «В банк» or by dragging. It can be dropped
  only in the calendar of its own plan, and its own day changes nothing. A
  refused date is not reported, as in React.
- «Открыть» switches the plan to «Все форматы» when its priority hides the
  activity, then opens and focuses it.
- Both lists of unused formats and topics share one remembered choice, as do the
  rules of all rows.

Checks of 2026-12-25: the journey is identical in React and Rust, and all 68
pairs are exact (17 states × light/dark × 1440/390). They ran on one build that
holds G03Ad to G03Ag, without LTO and with 16 codegen units; the scripts of a
slice hide the blocks that follow it.

## G03Af: «Блог · Компания»

`blog.rs` has the block inside the group «Блог / SEO-статья» of the company's
plan, `blog_article.rs` one article as a page and `blog_parts.rs` its fields,
pictures and saved text. `blog_model.rs` has the rules with unit tests.

- A field is saved when it is left and its text differs from the saved one.
  Another saved text starts the field anew; a refused one stays typed and is
  sent again when the field is left once more.
- The API knows contents and questions by position. Their rows keep an identity
  of their own, so removing one does not rebuild the others.
- An upload that ends after the page was left still saves the picture.
- «Редактировать», «Предпросмотр» and the width are not remembered. The open
  questions are remembered by their number for all articles, as in React.
- Every answer replaces the block and reads the plan, its visualization and its
  materials again.

Checks of 2026-12-24: the journey is identical in React and Rust, and all 44
pairs are exact (11 states × light/dark × 1440/390). They ran on one build that
holds G03Ad to G03Ag, with the release profile; the scripts of a slice hide the
blocks that follow it.

## G03Ag: «Маркетинговый календарь событий»

`calendar.rs` has the block with its view, the quarter and the settings,
`calendar_day.rs` the selected day, `calendar_cards.rs` the cards of events and
occasions and `calendar_form.rs` the form of an event. `calendar_model.rs` has
the rules with unit tests.

- The browser remembers the view of each project under the key of React,
  `guru-calendar-view:<project>`. Today is not remembered as a chosen day.
- The shown view stays while another one loads, and a control shows the old
  value until then, as React's controlled fields do.
- A change stays pending until the calendar has been read again. The message of
  its outcome is one line above the events of the day. Nothing is reported when
  the event has moved to another day, because its form is replaced then; an
  earlier message stays, as in React.
- Another day, another product of the view or «Добавить публикацию» starts a new
  form. The source of an external event opens by itself until it has a link.
- «Открыть версию материала» opens the activity or the material in the plan, of
  the event's first product if it has one.
- Gate 5 «Календарь» and `#marketing-calendar` lead to the heading.

Checks of 2026-12-25: the journey is identical in React and Rust, and all 56
pairs are exact (14 states × light/dark × 1440/390). They ran on one build that
holds G03Ad to G03Ag, without LTO and with 16 codegen units; the scripts of a
slice hide the blocks that follow it.

## Not ported yet

The paid tools at the end of the plan and the links `#g4-…-direct-search` and
`#g4-…-direct-rsya` come with G03B.

As in every Rust save, the answer shows before the sidebar has been read again;
see «Known difference» in [rust-g02-traffic-ui.md](rust-g02-traffic-ui.md).

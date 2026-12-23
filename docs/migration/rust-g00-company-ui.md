# Gate 0 in Leptos (G00a–G00c)

G00a, G00b1, G00b2 and G00c port Gate 0 «Стартовая точка» from
`apps/web/src/features/starting-point` to the Rust frontend
(`apps/web-rs/src/features/starting_point`). They consume the typed F02.2b and
F02.2c contracts ([company](rust-g00-company-contracts.md),
[product](rust-g00-product-contracts.md)) through the shared query cache.

## Scope

| React reference                                                                                                                                              | Rust                                    |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------- |
| `gate0-page.tsx` `CompanySection`, `Block`, `BasicInfo`, `SectionHeader`; `lazy-details.tsx`; `status-pill.tsx`; `gates/workflow-group.tsx`; `skeletons.tsx` | `company.rs`                            |
| `project-goal.tsx` (goals, primary/archive/restore, economics)                                                                                               | `goals.rs`                              |
| `brand-purpose.tsx`, `positioning.tsx`                                                                                                                       | `statements.rs`                         |
| `usp.tsx`                                                                                                                                                    | `usp.rs`                                |
| `segmentation.tsx`, `segment-visibility.ts`                                                                                                                  | `segments.rs`, `company_model.rs`       |
| `company-foundation.tsx`, `offer-history.tsx`                                                                                                                | `foundation.rs`                         |
| `offers.tsx`                                                                                                                                                 | `offers.rs`                             |
| `keywords.tsx` (company list, import dialog), `use-keyword-draft.ts`                                                                                         | `keywords.rs`                           |
| `keyword-csv.ts`                                                                                                                                             | `keyword_csv.rs`                        |
| `gate0-page.tsx` `Gate0Page`, `ProductSection`                                                                                                               | `gate.rs`                               |
| `product.tsx` (block, JTBD, chosen segments)                                                                                                                 | `product.rs`                            |
| `product.tsx` positioning, `product-offers.tsx` УТП, `product-description.tsx`                                                                               | `product_statements.rs`                 |
| `product-offers.tsx` offers and «Из существующих», `cta-choices.ts`                                                                                          | `product_offers.rs`, `product_model.rs` |
| `product-goal.tsx`                                                                                                                                           | `product_goal.rs`, `product_model.rs`   |
| `product-foundation.tsx`                                                                                                                                     | `foundation.rs`                         |
| `keywords.tsx` (product list, overlaps)                                                                                                                      | `keywords.rs`, `product_model.rs`       |
| `evaluation/lead-economic-limits.tsx`                                                                                                                        | `features/lead_economic_limits.rs`      |
| `marketing.tsx`                                                                                                                                              | `marketing.rs`, `marketing_model.rs`    |
| `platform.tsx`, `platform-url.ts`                                                                                                                            | `platform.rs`, `marketing_model.rs`     |
| `intent.tsx`                                                                                                                                                 | `intent.rs`                             |
| `lib/autosave.ts`, `field-error.ts`                                                                                                                          | `forms/serial_save.rs`                  |

The company section renders all nine company blocks with their titles and
statuses from `starting_point_status`, in the three workflow groups, plus the
«Стратегическая основа · Компания» panel: basic info, project goal and
constraints (with company economics), brand purpose, segmentation, positioning
and USP (G00a), offer and CTA and keyword foundation (G00b1), marketing system
(G00c).

Elements, classes and strings follow the React components. Domain values come
from the API; the Rust side only converts drafts to request bodies.

## Form model

`forms/serial_save.rs` is the shared primitive for Gate 0 blur-save forms, the
port of `useSerial`, `orNull`, `decimalOrNull`, `isConflict`, `fieldError` and
`SaveState`:

- each form keeps its draft, the last saved draft and the server version (or,
  for goals and segments, the latest saved row, updated from newer refetched
  versions like the React `useLayoutEffect`);
- on blur an unchanged draft is ignored, otherwise the save is queued in a
  `Serial` queue so each request sends the version the previous one returned;
- a 409 response loads `details.current` into the draft and shows the conflict
  alert (economics shows it under the status line, as in React);
- the queue and the saved version outlive the form, like the React promise chain
  and refs: a save queued by the blur that leaves the gate is still sent;
- a 422 marks the field named in `details.field`; other errors show the server
  message or the generic text;
- after each attempt, including conflicts, `ApiQueries::invalidate_project`
  refreshes the project queries, so statuses, the foundation panel and lists
  update like `useInvalidateProject`.

A refetch updates the mounted elements instead of recreating them, which is what
React's keyed reconciliation does: forms, action buttons, archive lists, the
passport link and the foundation rows depend on the values they show, not on the
query record. Otherwise the refresh after a blur save would drop a draft, the
focus, an open CTA history or the click that caused the blur.

React sends «Сделать основной» and «Архивировать»/«Удалить» without `unwrap`, so
an HTTP error there is not shown (a failed transport is). `response_ignored` in
`goals.rs` keeps that behavior; «+ Добавить» and «Восстановить» do show it.

`company_model.rs` holds the pure parts with native tests: drafts built from the
typed values, request bodies (`orNull`, `decimalOrNull`, goal metric/date), the
segment chip visibility rule, the archived-name check and the USP variant text.

`LazyDetails` mounts a block body on the first open and keeps it mounted. The
open state is the remembered disclosure preference in the project scope; the
legacy unscoped `guru:open:*` fallback (no signed-in user) is not needed inside
the authenticated project route.

## Offers and keywords (G00b1)

- An offer's segment select saves at once; the texts and CTAs save on blur with
  the same queue. A segment that is archived leaves the select empty with
  «Сегмент недоступен», as in React.
- A keyword row keeps its own draft and queue. A conflict restores the server
  phrase and says so; the × request ignores an HTTP error, the other actions
  show it.
- `keyword_csv.rs` is pure and has the cases of `keyword-csv.test.ts` as native
  tests. In the browser the letter/digit classes of file names and duplicate
  keys come from the browser's own `RegExp`, as in React.
- **Gap:** choosing an XLS/XLSX file shows «Не удалось прочитать файл.» instead
  of importing it. It needs the typed `spreadsheet_rows` operation (F02.2g);
  `parse_keyword_tables` already takes several sheets.

## Product path (G00b2)

- The shared picker ([product-picker.md](product-picker.md)) gets its readiness
  and option suffix from `starting_point_status`. It renders the blocks anew for
  each product, so drafts, queues and open states never pass to another one.
- JTBD, offers, positioning, УТП and description use the serial blur saves. A
  blank positioning or УТП (version 0) saves nothing, so the product keeps
  inheriting; «Переопределить» copies the company text, × deletes the own one.
- The description replaces the text on a refetch only while it is not edited.
  Any 409 loads the current version.
- The segment boxes follow the saved choice; the last one cannot be cleared.
- The goal saves 600 ms after typing stops, on blur, and at once for choices and
  dates. A conflict keeps the draft and locks the form until the user picks a
  version. Leaving the form sends a pending edit. As in React, the save
  refreshes only forecasts, unit economics and this product's report
  (`product_goal_saved`), not the project or the sidebar.
- `guru_ui::TextField` writes a native input's value only when it differs, as
  React does. Writing "" back while «1.» is typed erased the number.
- React renders adjacent expressions as separate text nodes and the browser
  shapes each on its own. Text that must match to the pixel keeps the same split
  (the goal's week list, the lead limits).
- Removing a focused field blurs it after its form is disposed. Blur handlers
  therefore read the draft with `try_get_untracked`; before, going back or
  switching the product while typing stopped the app. This also fixes the
  company blocks.
- **Known difference:** a date input accepts a five-digit year, which the typed
  request cannot hold. For the company goal's deadline React sends it and shows
  the API's refusal; Rust shows the same error without the request.

## Marketing system (G00c)

- Pages, tools and channels are one document with one version. Typing changes
  the form; the blur, a choice or a button saves the whole document. As in
  React, a refetch does not replace the form; the answer to a save brings the
  legal model, the page intents, and each row's visibility and source.
- A failed save keeps the form and is not sent again until something changes. A
  conflict loads the current version and drops the edit.
- «Из названия» builds the address from the site's origin and the transliterated
  name, with `-2`, `-3`… when another page has it. A legal row without an
  address shows the server's fallback; a cleared one stays empty.
- The intent badge and the choices in its panel change only with the server's
  answer; until then, and after a failure, the old choice stays checked.
- **Reference defect, kept:** all intent badges share one remembered preference,
  so a click opens every panel at once, also after a reload. Each panel closes
  on a mouse press outside itself, so a press inside one closes all of them. An
  intent can be changed only from the keyboard. Rust behaves the same.

## Spreadsheet import (G00c)

The company and product keyword lists send an XLS or XLSX file to
`POST /api/spreadsheet/rows` and read every sheet with the rules of the CSV
import. The browser dialog shows the API's message for an unreadable file.

The API returns the sheets of an `.xls` file in alphabetical order, not in
workbook order as its contract says (`.xlsx` is right). Both frontends show the
same order.

## Page

`gate.rs` is the whole Gate 0 page inside the project shell
([project-shell.md](project-shell.md)) with the shared header
([gate-page.md](gate-page.md)). A status error replaces the page; while the
status loads, both sections show their skeletons.

«Портрет ЦА» in a segment opens its Gate 1 portrait: it stores the same request
as React and goes to Gate 1. Showing that portrait belongs to Gate 1 (G01Ad).

## Verification of G00c (2026-12-23)

The stack, the React reference build and the commands are those of G00a below,
plus `test:rust-g00-marketing-journey` and `test:rust-g00-marketing-pair`.
Candidate: optimized Trunk release `8fc6f530810a-my0gf8bg-afb02c82`, built from
this work with `main` at `e6652013` (G01Aa) merged. #371, merged afterwards,
changes only the API. The React sources are unchanged since the reference build.

- Formatting, native and WASM Clippy with `-D warnings`, 55/55 `guru-web` unit
  tests, ESLint, knip and the optimized Trunk release passed (WASM 8,811,374
  bytes, 2,819,595 gzip).
- Foundation proxy smoke: 12 routes, 3 redirects, 4 theme states.
- All four Gate 0 journeys: React and Rust observations are identical, apart
  from the five-digit year above. The Gate 1 Unit Economics journey is identical
  too. The new journey covers pages, legal answers, tools, channels and intents,
  a conflict, failed saves, focus while a save refreshes, a segment's portrait
  link, leaving the gate with a queued save, and XLSX and XLS import for the
  company and a product, with an unreadable file and a failed request.
- Pairs: 252/252 exact decoded-RGBA pairs with equal states, without a mask or
  tolerance, in light/dark × 1440/390: 16 new states (64), 24 product states
  (96) and 23 company states (92). New: the marketing system loading, without
  its catalog, failed, empty, filled, with details, without questions, saved, in
  conflict, invalid and with a failed save; intent panels and their edit; the
  portrait link; and the import dialogs for XLSX (company) and XLS (product).
- Auth pages with the changed `rust-auth-pair.mjs` (partial raster disabled):
  68/68 exact and all five auth behaviours pass.

The pair runner now also waits until API requests have been quiet for 400 ms. In
`marketing-conflict` React itself was captured both before and after the refresh
that follows a save.

An earlier run on the build before the last fix had one differing pair,
`light-1440-cta-picker`: Rust focused the CTA search one animation frame after
React. The search and a phrase added by «+ Добавить вручную» are now focused on
mount. The product and keyword journeys check both without animation frames; the
checks failed on the build before the fix.

Evidence on the build host, in `/tmp/guru-agent-c/g00c`: `marketing/`,
`product/` and `company/` (`manifest.json` SHA-256
`a16f214eee6596005a56ddd6cbb2b64705eb7ebbb729dfb2bc6739c790f7e601`,
`cebb21750b57402aaa870217bede4256422950eca399e4d45a00664f08f76edb` and
`de484429875357becab04a686d0e05016dcbde3a22107d74951859f19994fc67`), five
`*-journey.log`, three `pairs-*.log`, `smoke.log`, `auth.log`, `checks.log` and
`trunk.log`. The differing pair is in `superseded/product/`.

## Verification of G00b2 (2026-12-23)

The stack, the React reference build and the commands are those of G00a below,
plus `test:rust-g00-product-journey` and `test:rust-g00-product-pair`.
Candidate: optimized Trunk release `bab894970f87-my08lund-c700a2f2`, built from
this work with `main` at `2e97c0c5` (F05.2b4 and F02.2g2) merged. The React
sources are unchanged since the reference build.

- Formatting, native and WASM Clippy with `-D warnings`, 48/48 `guru-web` unit
  tests, ESLint, knip and the optimized Trunk release passed (WASM 7,980,535
  bytes, 2,564,096 gzip).
- Foundation proxy smoke: 12 routes, 3 redirects, 4 theme states.
- All three journeys: React and Rust observations are identical, apart from the
  five-digit year above, which the product journey removes from React's list of
  writes. The journeys now list writes in the order they were sent; the
  selection and goal saves of one product switch are sorted by path, because
  they run side by side.
- Pairs: 188/188 exact decoded-RGBA pairs with equal states, without a mask or
  tolerance, in light/dark × 1440/390: 24 states of the product path (96) and
  the 23 company states (92).

The pairs cover the whole page: shell, gate header and both sections, over the
full scroll height. Exceptions are the open popovers, where the viewport is
compared, and the import dialogs, where the dialog element is compared. Shell
geometry and the section's position must also equal React's. Every React
reference was captured at least twice with identical bytes. In
`goal-lead-limits` both sides receive the same fixed `/evaluation/business`
response.

Evidence on the build host, in `/tmp/guru-agent-c/g00b2`: `product/` and
`company/` (`manifest.json` SHA-256
`83462a52926ae2e5db6d136982770837a8b3a8b49f84f8b3485e9a624f5062c3` and
`a8196abd116903fcc2b7310dc49501461a97c5b7afc165af75b29c1a2415c486`), three
`*-journey.log`, `pairs-product.log`, `pairs-company.log`, `smoke.log`,
`checks.log` and `trunk.log`.

## Verification of G00b1 (2026-12-23)

The stack, the React reference build and the commands are those of G00a below,
plus `pnpm --filter @guru/web test:rust-g00-offers-keywords-journey`. Candidate:
optimized Trunk release `d6c455b14f63-mxzzn00u-9f059729`, built from `main` at
`d6c455b1` plus this work. The React sources are unchanged since the reference
build.

- Formatting, native and WASM Clippy with `-D warnings`, 37/37 `guru-web` unit
  tests, ESLint, knip and the optimized Trunk release passed (WASM 5,908,947
  bytes, 1,967,949 gzip).
- Foundation proxy smoke: 12 routes, 3 redirects, 4 theme states.
- Both journeys: React and Rust observations are identical. The new one covers
  offers (add, serial saves, segment choice, conflict and retry), keywords
  (generate, focus on the added row, edit during a refetch, confirm, remove,
  conflict), CSV export bytes and file name, import (wrong type, empty file,
  cancel, add, dismissed and accepted replacement), buttons pressed while a blur
  save refreshes the project, and leaving the gate with a queued phrase.
- Pairs: 92/92 exact decoded-RGBA pairs with equal states, without a mask or
  tolerance: 23 states × light/dark × 1440/390. New states: five offers, offer
  validation, segment error, offer conflict, failed offer requests, keyword
  errors, and the import dialog for our own and an external CSV; the loading,
  load error, empty and filled states now include both blocks. In the import
  states the dialog element is compared, in the others the company section. The
  segment error is a fixed 422 response on both sides.

Evidence on the build host, in `/tmp/guru-agent-c/g00b1`: `paired/`
(`manifest.json` SHA-256
`fdb06829a33d97cdf5cf684ee68a15843cecdbbe9fbc08b153c4e5eb10554469`),
`journey-a.log`, `journey-b.log`, `pairs.log`, `smoke.log`, `checks.log` and
`trunk.log`.

## Verification of G00a (2026-12-23)

Isolated stack: disposable PostgreSQL 16 database `guru_agent_c_g00` on
`127.0.0.1:5400`, the worktree's `guru-api` on `5401` (signup enabled,
non-Secure cookies), the production React build `cf12b069360e-react-g00a` on
`5402` and the optimized Trunk release `72f49c1c3f7e-mxzxw9ke-bee939d0` on
`5403`, both by `vite preview` with `/api` proxied to the same API. Chromium
160.0.8195.19.

```sh
cargo fmt --all --check
cargo test --locked -p guru-web --lib
cargo clippy --locked -p guru-web --all-targets -- -D warnings
cargo clippy --locked -p guru-web --all-targets --target wasm32-unknown-unknown -- -D warnings
(cd apps/web-rs && node scripts/trunk.mjs build)
GURU_RUST_WEB_URL=http://127.0.0.1:5403 GURU_CHECK_PROXY=1 node apps/web/e2e/rust-foundation.mjs
GURU_REFERENCE_ORIGIN=http://127.0.0.1:5402 GURU_RUST_ORIGIN=http://127.0.0.1:5403 \
  pnpm --filter @guru/web test:rust-g00-company-journey
GURU_REFERENCE_ORIGIN=http://127.0.0.1:5402 GURU_RUST_ORIGIN=http://127.0.0.1:5403 \
  GURU_G00_OUTPUT=/path/to/evidence pnpm --filter @guru/web test:rust-g00-company-pair
```

Results on `main` at `beb7447b` plus this work. The React sources are unchanged
since the reference build.

- Formatting, native and WASM Clippy with `-D warnings`, 31/31 `guru-web` unit
  tests and the optimized Trunk release passed (WASM 5,658,363 bytes, 1,890,867
  gzip).
- Foundation proxy smoke: 12 routes, 3 redirects, 4 theme states.
- Journey: React and Rust observations are identical, including the 19 project
  writes with their paths, `If-Match` values and statuses. It covers serial
  saves, invalidation, reload, first goal, segment conflict, typing during a
  refetch, pressing and focusing controls while a blur save refreshes the
  project, and leaving the gate with a queued save.
- Pairs: 60/60 exact decoded-RGBA pairs with equal text, inputs, open details,
  pressed, disabled and invalid states, without a mask or tolerance: 15 states ×
  light/dark × 1440/390. The states are section loading, block bodies loading,
  economics loading, load errors, offer and CTA history, action error, economics
  conflict, collapsed, empty open, filled open, segment filter, validation,
  saved, conflict and failed request. Every React reference was captured twice
  with identical bytes.

Evidence on the build host, in `/tmp/guru-agent-c/final`: `paired/` (screenshots
and `manifest.json`, SHA-256
`bbc17e9d9770e68ceac2d4cf7e5290fba12ccd3055e16dc9a6b6208e7c28db3e`),
`journey.log`, `pairs.log`, `smoke.log`, `checks-head.log` and `trunk.log`.

How the pairs are made comparable, and what they do not cover:

- G00a and G00b1 compared only the company `<section>`; since G00b2 the whole
  page is compared. Since F05.2b4 the candidate has the real gate header and
  needs no spacer. (The runs before that used empty spacers for the parts that
  were not ported yet; the pair now asserts that the real shell has React's
  geometry instead.)
- Both browsers run with `--disable-partial-raster`; with partial raster, two
  React captures of the same state could differ on anti-aliased edges.
- In the offer history state both sides receive the same fixed history and
  keywords in the real `company-foundation` response, since approval times
  differ between seeds and Gate 1 approvals need a portrait.

After moving the section into the F05.2b3 shell, both journeys and all 92 pairs
passed again, exact (`manifest.json` SHA-256
`ae075bad2bf9a9256471a971aeb311efe9a8d60080cadfbca496e5b4852889ce`); see
[project-shell.md](project-shell.md).

The browser checks found these defects in the first version of the port, all
fixed here: a save queued by leaving the gate was dropped; the economics form
remounted on every refetch, losing its conflict alert and unsaved text; buttons
and rows were recreated by a refetch, losing focus and the click in progress;
and HTTP errors of «Сделать основной» and «Архивировать» were shown although
React does not show them.

## Outside Gate 0

Every path of `starting-point` that Gate 0 runs is ported. These parts of the
folder run only on other gates and are ported there:

- `company-goal-metric-link.tsx`: Gate 5 (`forecasting/company-command.tsx`,
  G05) and the reports (`reports/report-baseline.tsx`, G06);
- `LazyDetails` with `anchor` (`hashOpens`): the Gate 1 site audit blocks opened
  by the address hash (G01B) and published content
  (`traffic/published-content.tsx`, G02).

# Gate 0 company section in Leptos (G00a, G00b1)

G00a and G00b1 port the company path of Gate 0 «Стартовая точка» from
`apps/web/src/features/starting-point` to the Rust frontend
(`apps/web-rs/src/features/starting_point`). It consumes the typed F02.2b
contracts ([company contracts](rust-g00-company-contracts.md)) through the
shared query cache.

## Scope

| React reference                                                                                                                                              | Rust                              |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------- |
| `gate0-page.tsx` `CompanySection`, `Block`, `BasicInfo`, `SectionHeader`; `lazy-details.tsx`; `status-pill.tsx`; `gates/workflow-group.tsx`; `skeletons.tsx` | `company.rs`                      |
| `project-goal.tsx` (goals, primary/archive/restore, economics)                                                                                               | `goals.rs`                        |
| `brand-purpose.tsx`, `positioning.tsx`                                                                                                                       | `statements.rs`                   |
| `usp.tsx`                                                                                                                                                    | `usp.rs`                          |
| `segmentation.tsx`, `segment-visibility.ts`                                                                                                                  | `segments.rs`, `company_model.rs` |
| `company-foundation.tsx`, `offer-history.tsx`                                                                                                                | `foundation.rs`                   |
| `offers.tsx`                                                                                                                                                 | `offers.rs`                       |
| `keywords.tsx` (company list, import dialog), `use-keyword-draft.ts`                                                                                         | `keywords.rs`                     |
| `keyword-csv.ts`                                                                                                                                             | `keyword_csv.rs`                  |
| `lib/autosave.ts`, `field-error.ts`                                                                                                                          | `forms/serial_save.rs`            |

The company section renders all nine company blocks with their titles and
statuses from `starting_point_status`, in the three workflow groups, plus the
«Стратегическая основа · Компания» panel. Eight block bodies are migrated: basic
info, project goal and constraints (with company economics), brand purpose,
segmentation, positioning and USP (G00a), offer and CTA and keyword foundation
(G00b1). The marketing system body follows in G00c; its summary and status are
already complete.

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

## Mount and shell boundary

`routes/starting_point.rs` renders `CompanySection` as the first section of the
page stack inside the F05.2b3 project shell
([project-shell.md](project-shell.md)), which provides the header, sidebar, main
column and disclosure scopes. The gate header, exports, progress and product
section are still to come. The route wrapper carries
`data-route="gate-starting-point-company"` with the build and API origin
attributes; the foundation smoke expects it, the company heading, the
segmentation block and the foundation panel on Starting Point, and the
placeholder marker on the remaining gates.

Known differences until the remaining slices land:

- «Портрет ЦА» in a segment always shows the unlinked text; the link to a Gate 1
  portrait needs the target audience query (G01A).
- «→ Gate 0 · …» links in the foundation panel scroll within the page; the Gate
  1 jump fallback belongs to the Gate 1 panel.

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

- Only the company `<section>` is compared. The candidate gets an empty spacer
  in place of the gate header, which is not ported yet. (The runs before F05.2b3
  also used spacers for the app header and sidebar height; the pair now asserts
  that the real shell has React's geometry instead.)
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

## Remaining

- G00b2: the product path (picker section, product block with the product
  keyword list and its overlaps, product goal, product foundation panel).
- G00c: the marketing system body and XLS/XLSX keyword import, both after the
  F02.2g contracts; add the gate header with exports and progress, remove the
  alignment spacer, and re-run the pairs on full pages.
- Gate 1 portrait link in segments (with G01A).

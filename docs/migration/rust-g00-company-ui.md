# Gate 0 company section in Leptos (G00a)

G00a ports the company path of Gate 0 «Стартовая точка» from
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
| `lib/autosave.ts`, `field-error.ts`                                                                                                                          | `forms/serial_save.rs`            |

The company section renders all nine company blocks with their titles and
statuses from `starting_point_status`, in the three workflow groups, plus the
«Стратегическая основа · Компания» panel. Six block bodies are migrated: basic
info, project goal and constraints (with company economics), brand purpose,
segmentation, positioning and USP. The bodies of offer and CTA, keyword
foundation and the marketing system follow in G00b with the product path; their
summaries and statuses are already complete.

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

## Mount and shell boundary

F05.2b owns the project shell and the gate page (header, gate exports, progress,
product section). Until it lands, `routes/starting_point.rs` mounts
`CompanySection` in an interim frame that copies the React `ProjectLayout` main
column, its sticky sidebar scroller (empty) and the disclosure scopes. The route
wrapper carries `data-route="gate-starting-point-company"` with the build and
API origin attributes; the foundation smoke expects it, the company heading, the
segmentation block and the foundation panel on Starting Point, and the
placeholder marker on the remaining gates. Replace `StartingPointGate` with the
shell's gate page and keep `CompanySection` as its first section.

Known differences until the remaining slices land:

- «Портрет ЦА» in a segment always shows the unlinked text; the link to a Gate 1
  portrait needs the target audience query (G01A).
- «→ Gate 0 · …» links in the foundation panel scroll within the page; the Gate
  1 jump fallback belongs to the Gate 1 panel.

## Verification (2026-12-23)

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

- Only the company `<section>` is compared. The candidate gets empty spacers
  above it and the React sidebar scroller's height, because the app header, gate
  header and sidebar content belong to F05.2b.
- Both browsers run with `--disable-partial-raster`; with partial raster, two
  React captures of the same state could differ on anti-aliased edges.
- In the offer history state both sides receive the same fixed history and
  keywords in the real `company-foundation` response, since approval times
  differ between seeds and Gate 1 approvals need a portrait.

The browser checks found these defects in the first version of the port, all
fixed here: a save queued by leaving the gate was dropped; the economics form
remounted on every refetch, losing its conflict alert and unsaved text; buttons
and rows were recreated by a refetch, losing focus and the click in progress;
and HTTP errors of «Сделать основной» and «Архивировать» were shown although
React does not show them.

## Remaining (G00b and later)

- G00b: offer and CTA, keyword foundation, marketing system, and the product
  path (picker section, product block, product goal, product foundation panel).
- Mount in the F05.2b gate page and remove the interim frame and alignment;
  re-run the pairs on full pages.
- Gate 1 portrait link in segments (with G01A).

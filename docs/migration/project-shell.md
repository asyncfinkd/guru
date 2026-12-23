# F05.2b3 — Project shell

The React reference is `apps/web/src/routes/project-layout.tsx` with
`gate-page.tsx`, `features/navigator/navigator-panel.tsx` and
`features/reports/quick-task.tsx`. The Rust shell is
`apps/web-rs/src/routes/shell.rs`, mounted by `ProjectLayout` under the existing
`AuthGuard`.

Ported:

- `ProjectDisclosureScope` for the signed-in user and project, the F05.1b
  `AppHeader`, the «← Все проекты» link, the project name, and the sidebar frame
  with the «Ворота» toggle below `lg`. The toggle shows «+»/«−» and is wired up
  with `aria-expanded`/`aria-controls`.
- The `sidebar` disclosure scope, plus a per-path scope around the routed main
  area. When the project query fails, an alert replaces the main area: the
  server message, or «Страница не найдена.» if there is none (this includes an
  invalid project id).
- «+ Новая задача» (`features/quick_task.rs`). The composer is focused on open
  and stays open with an empty title. Saving creates the task in «Новые» through
  the typed journal mutation, updates the shared cache (journal, report
  sections, sidebar) and writes React's `guru.journal.open.<identity>` section
  memory. Server errors show an alert. «Закрыть» resets the composer.
- The «Паспорт проекта» link with React's active classes and `aria-current`.
- The gate list from `/api/gates` (`in_navigation`). Each link shows the
  progress line from the sidebar query («K блоков, прогресс X%»; Gate 6 only
  with blocks). The expandable block list's open state is remembered in
  `gate:<slug>:company`. List items show status dots and screen-reader status.
  Gate 3 has the extra «Визуализация» link. A step click records the navigator's
  company step and reveals its anchor (F05.2a).
- Navigator panel (`features/navigator/panel.rs`), built on the merged navigator
  store (#352): the «Выбор маршрута» form (Направление → Цель with groups →
  Уровень → Продукт или услуга, or the empty-catalog text with a catalog link),
  the outcome line, «Открыть маршрут» and «Вернуться к текущей цели». Also the
  remembered «Быстрые маршруты» disclosure with its three buttons and their
  state changes. The navigator query follows React's product selection. The
  per-view scope name (`disclosure_scope`) is ready for the X01 routes; the form
  itself has no disclosures.
- Mount stability as in React: gate navigation and background refetches keep the
  shell, composer text and focus; editing the navigator form keeps its controls
  mounted; closing the composer during a save detaches it from that save.
- `GatePage` for a slug outside `/api/gates`: `<p class="text-ink-muted">`
  inside the shell, once the gate list has loaded. The `calendar` redirect to
  `implementation#marketing-calendar` and the project index redirect are kept.
  An unknown `/projects/:id/...` path renders the root not-found page without
  the shell, exactly like TanStack Router.

`guru-ui` exports `use_controlled_select` (the controlled `<select>` behaviour
from F05.2b2) for the navigator's native selects.

## Deferred

- X01: the active goal route (`navigator-route.tsx`), the «Компания целиком» and
  «Продукт или услуга целиком» quick routes (`navigator-quick.tsx`, missing-data
  panels) and the step addresses (`navTarget` in `navigator-anchors.ts`). The
  opening itself (`use_open_target`, `reveal_target`) is ported in
  `features/navigator/open_target.rs` since G01C.2b. When the stored navigator
  view is `route` (with an active route), `company` or `product`, the scoped
  area stays empty. The product-scope sidebar lists (`product-sidebar.ts`),
  shown only in the `product` view, are deferred with them.
- The gate placeholder card in `GatePage` cannot be reached in React: every slug
  in `/api/gates` has a page or redirect, so there is nothing to pair.
- The remaining gate content and the passport page belong to the gate and
  passport slices. Their routes still render the foundation marker in the
  shell's main area; the shared gate header and exports are in
  [gate-page.md](gate-page.md).
- With an invalid (non-UUID) project id, Rust shows the same page and errors but
  answers locally: the alert appears without React's failing requests and their
  retry delay, and «Создать задачу» fails without a `POST`.

## Reproduction

Use the isolated loopback stack from [react-reference.md](react-reference.md):
disposable PostgreSQL, the current API with signup enabled and insecure cookies,
the production React build served by `vite preview` (same-origin `/api` proxy),
and the optimized Trunk build (`node scripts/trunk.mjs build`) served by a
static SPA server with an `/api/` proxy to the same API. Then:

```sh
GURU_SHELL_OUTPUT=/path/to/evidence \
GURU_SHELL_REACT_ORIGIN=http://127.0.0.1:5354/ \
GURU_SHELL_RUST_ORIGIN=http://127.0.0.1:5355/ \
GURU_SHELL_API_ORIGIN=http://127.0.0.1:5351 \
  pnpm --filter @guru/web test:rust-project-shell-pair
```

The script registers a disposable account and creates a project with a category
and two products, plus a project with an empty catalog. Captures use fresh
contexts with the S0.3 settings (fixed clock, ru-RU, Europe/Moscow, device scale
factor 1) at light/dark × 1440 × 900 / 390 × 844. It compares decoded RGBA and
the captured state, with no masks or tolerance. Every full-page Rust capture
needs a verified same-origin WASM response.

Full-page states:

- gate not found
- sidebar block list expanded (with the mobile toggle opened)
- navigator product goal with outcome
- navigator with an empty catalog
- quick task open with text
- quick task server error
- project not found
- invalid project id with a failed quick task
- unknown `/projects/:id/unknown/page`

On the real gate and passport routes, the main content is owned by other
workstreams, so only the sidebar panel region is captured there.

Each state is captured once and must be exact; there are no retries. Both sides
run Chromium with `--disable-partial-raster`. Without it, Chromium repaints only
the invalidated part of an existing tile, and each frontend on its own
alternates between two rasters of the same page (18–55 anti-aliased
border-corner pixels, at most 2/255 per channel). In a diagnostic run with the
default raster, 40 of 44 states had an exact pair within four attempts, and in
`quick-task-open` React and Rust produced the same two image hashes in swapped
order. With the flag, two states captured five times gave one hash per state for
all ten captures.

The behaviour pass runs the same steps in React and Rust and requires identical
results:

- index and calendar redirects
- block list toggle and step click
- navigator form and route opening
- quick-task focus, empty-title guard and save (`POST` body)
- composer text kept across gate navigation and, with focus, across a
  window-focus refetch of stale queries
- closing the composer during a held save, then typing a new task
- focus kept on a navigator select while the form is edited
- the sidebar's accessibility tree, link targets, `aria-current` and titles
- passport `aria-current`
- back link
- the complete resulting `localStorage` (navigator store, disclosure
  preferences, journal sections)

## Verified results (2026-12-23)

Isolated stack: PostgreSQL 16 on `127.0.0.1:5350`, `guru-api` on `5351`, the
production React build on `5354` and the optimized Trunk build (`web-release`,
build `f9a1bc810ab4-my00qppm-2dc5b1f1`, WASM 6,255,946 bytes) on `5355`. Results
on `main` at `f9a1bc81` plus this work:

- Shell pairs: 44/44 exact (11 states × light/dark × 1440/390), 0 differing
  pixels and equal state, all on the first capture.
- Behaviour pass: identical in React and Rust for every step listed above,
  including both `POST` bodies, the sidebar accessibility tree and the resulting
  `localStorage`; no page errors.
- Gate 0 company section inside the shell: 92/92 exact section pairs, now also
  asserting React's header height and sidebar height; the company and
  offers/keywords journey observations are identical.
- Unit Economics inside the shell: 28/28 exact element pairs with equal state
  and exported files; the autosave journey passed on React and on Rust, and the
  shared-cache journey passed on both.
- Foundation proxy smoke on the optimized build: 12 routes, 3 redirects, 4 theme
  states.
- `cargo fmt --check`, native workspace Clippy and WASM Clippy with
  `-D warnings`; `guru-web`, `guru-ui`, `guru-contracts` and `guru-api-client`
  tests: 52 passed (10 ignored ones need a live API).

Evidence: `guru-rust-baseline-evidence/F05.2/project-shell-f9a1bc81/` — `shell/`
(88 PNGs, `manifest.json` SHA-256
`6cee385072e7eca1a028c3a0281400dd494d428c07f7010710e904d46904260b`), `g00/`,
`ue/` and the run logs. The default-raster diagnostic is in
`F05.2/project-shell/partial-raster-diagnostic/`.

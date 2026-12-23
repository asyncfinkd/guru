# F05.2b2 — Shared gate product picker and root not-found route

The React reference is
`apps/web/src/features/starting-point/product-picker.tsx`, which every gate uses
for «Для какой категории / какого продукта фиксируем данные?». The Rust port is
`apps/web-rs/src/features/product_picker.rs` (pure catalog/category/filter
rules, unit-tested) and `product_picker/ui.rs` (the Leptos component). It reads
the shared catalog and selection queries and writes through the single serial
`SelectionMutations` context from F05.2b1, so a choice is visible immediately in
every picker and the navigator while earlier saves are still in flight. Each
gate supplies its own `readiness` and option `suffix`; the children callback
receives the selected product and the full catalog inside the `product:<id>`
disclosure scope, exactly as React.

Ported behaviour: catalog-ordered categories plus «Без категории» only when it
has products; deleted/empty categories resolve to «Выберите категорию»; choosing
a category resets the filter and saves its first product; the product select is
disabled until a category is chosen; placeholder precedence `pickCategoryFirst`
→ `noProducts` → `noFiltered` → `chooseProduct`; ready counts in option labels,
the summary and the «Все / Заполнены / Не заполнены» buttons; the «Проект →
Категория → Продукт» path; the loading skeleton and the catalog error alert.

`guru-ui` `SelectField` now reproduces React's controlled `<select value>`: the
value is re-applied after every option-list change and, when no option matches
(for example the selected product hidden by «Не заполнены»), the first option is
shown. Previously Leptos patched the option elements in place and the hidden
product's `<option>` was reused for another product, leaving the wrong product
selected (found by the paired capture: 864 pixels, maximum delta 230).

The root not-found page now ports React's `notFoundComponent`
(`<p class="p-10 text-ink-muted">Страница не найдена.</p>` in the root outlet,
no session check) instead of the foundation placeholder. Unknown paths such as
`/projects` render it for anonymous and signed-in users.

## Reproduction

Use only disposable loopback services. Start PostgreSQL 16 on a scratch data
directory and the current API with signup enabled and insecure cookies, as in
[react-reference.md](react-reference.md) (example ports: database 5350, API
5351).

React fixture (production build of `apps/web/e2e/product-picker/` with the
application Vite config) and the production React application, both with the
same-origin `/api` preview proxy:

```sh
cd apps/web
GURU_PICKER_REACT_DIST=/tmp/picker/react-picker npx vite build --config e2e/product-picker/vite.config.mjs
GURU_API_URL=http://127.0.0.1:5351 GURU_PICKER_REACT_DIST=/tmp/picker/react-picker \
  npx vite preview --config e2e/product-picker/vite.config.mjs --port 5352 --outDir /tmp/picker/react-picker
npx vite build --outDir /tmp/picker/react-app
GURU_API_URL=http://127.0.0.1:5351 npx vite preview --outDir /tmp/picker/react-app --host 127.0.0.1 --port 5354
```

Optimized Rust builds (the fixture is the feature-gated bin
`guru-web-picker-fixture`; its Tailwind source list equals the app's, and both
builds produce the same CSS file hash):

```sh
(cd apps/web-rs/visual/product-picker && trunk build --release --cargo-profile web-release --dist /tmp/picker/rust-picker)
(cd apps/web-rs && node scripts/trunk.mjs build --dist /tmp/picker/rust-app)
```

Serve both directories on 5353 and 5355 with a static SPA server that proxies
`/api/` to the API (`trunk serve --release` in `visual/product-picker` does this
for the fixture with its `Trunk.toml`). Then:

```sh
GURU_PICKER_OUTPUT=/path/to/evidence pnpm --filter @guru/web test:rust-product-picker-pair
```

The script registers a disposable account through the real API, creates two
projects (one with categories «Керамика» and «Пустая категория», products A, B,
a long-named additional-category product and uncategorized C; one empty), sets
the server selection before each state and captures React and Rust in fresh
contexts at light/dark × 1440 × 900 / 390 × 844 with the S0.3 settings (fixed
clock, ru-RU, Europe/Moscow, scale 1). It compares every decoded RGBA channel
and the captured state (route relative to each fixture root, scroll, document
size, fonts, theme, select values); there is no mask or tolerance. Each Rust
capture requires a verified same-origin WASM response.

States: loading skeleton (held catalog), empty catalog, no selection, selected
product with path, «Заполнены» and «Не заполнены» filters (the latter hides the
selected product), no products for the filter, empty category, «Без категории»,
catalog error and the not-found page (anonymous `/projects`, signed-in
`/missing/page`). The behaviour pass performs the same category, product,
filter, «Без категории», reload and «Выберите категорию» actions on both and
requires identical PUT bodies, option lists, pressed filter, reloaded values and
disabled state. `GURU_PICKER_SCENARIO` and `GURU_PICKER_COMBINATION` isolate a
subset.

## Verified results (2026-12-23)

- `cargo fmt`, native and `wasm32-unknown-unknown` all-target Clippy with
  `-D warnings` for `guru-web` and `guru-ui`, and their unit tests (guru-web 21,
  guru-ui 4) passed. The optimized Trunk release of the application and of the
  fixture succeeded with identical CSS (`styles-2eb6aa945c7e62f6.css`).
- Chromium 160 against the isolated API: all 48 pairs (12 states, light/dark,
  1440/390) were pixel-exact on the first run, with equal captured state and a
  verified WASM response for every Rust capture. The behaviour pass produced
  identical writes and DOM state in React and Rust, with no page errors.
- Before the `SelectField` fix the light-1440 «Не заполнены» pair differed (864
  pixels, maximum channel delta 230, the product select showing B instead of
  React's placeholder); that run is retained as raw evidence.
- Because `SelectField` is shared, the F04.1 `guru-ui` visual fixture was re-run
  on its optimized build (`F05.2/ui-visual-select-recheck/`, manifest SHA-256
  `e12e68cbaac46d9f34d4152b0a6ff48da5fe3cfa67ef1512cea34fa011eba975`): 18 of 20
  pairs exact, including the select initial/edited states; the other two are the
  documented native modal-backdrop pixels (7 and 2, delta one), each reproduced
  by an independent React repeat.
- The F01 proxy smoke (`GURU_CHECK_PROXY=1 test:rust-foundation`) passed on the
  optimized build: 12 routes, three redirects, four theme states.

Evidence: `guru-rust-baseline-evidence/F05.2/picker-paired/` (96 PNGs, run log,
`manifest.json` SHA-256
`5b099f95ce2aa2fa0a34d68988477e07cb244f061fa494da347dcadb8ced170c`) and
`F05.2/picker-initial-light-1440/` (the pre-fix difference).

## Remaining F05.2b work

- Project shell (`ProjectLayout`): reuse F05.1b `AppHeader`, back link, project
  name, sidebar frame with mobile disclosure, passport link, gate list
  (`GateLink` progress, expandable block lists, product-step lists), main outlet
  with per-path disclosure scope and the project error alert.
- Depends on X01 `NavigatorPanel`/product sidebar and the G06 `QuickTask`, which
  the React shell always renders; a pixel-exact shell pair requires them.
- `GatePage` not-found within the shell (`<p class="text-ink-muted">`), gate
  placeholder card, history and calendar redirect parity.
- Done in [gate-page.md](gate-page.md): gate exports
  (`features/gates/gate-exports.tsx`, `export-format.ts`) and `WorkflowGroup`.
- Mounting the picker inside each gate page is owned by the gate workstreams.

# G01C.2 / F03.2c — Unit Economics calculator in Leptos

The React reference is `apps/web/src/features/analytics/unit-economics.tsx` with
its `LifecycleSummary` (`customer-lifecycle.tsx`) and `LeadEconomicLimits`
(`evaluation/lead-economic-limits.tsx`) children. The Rust port lives in
`apps/web-rs/src/features/analytics/`:

| File                       | Contents                                                                                                                                                                                                                                                                   |
| -------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `unit_economics.rs`        | `UnitEconomicsBlock`: header/progress/status, «Показать все направления» with directions and remembered open product, the calculator (plan, cost, price, result and check phases), alerts, autosave status, JSON/CSV export, JSON import, print, reset, Sources and limits |
| `unit_economics_fields.rs` | Typed `UnitField` bindings addressed by stable row ID, their API validation paths, and the React-ordered JSON export                                                                                                                                                       |
| `customer_lifecycle.rs`    | Read-only `LifecycleSummary` measurements (stage filtering, distributions, ru-RU percent format)                                                                                                                                                                           |

DOM elements, classes, Russian dictionary keys and the presentation helpers of
G01C.1 are reused unchanged. No formula is computed in the frontend: every
result comes from the typed `ProductUnitEconomics.calc`.

## State, cache and conflicts

- Each input reads its value from one `Memo<UnitModel>` (the local draft if
  present, otherwise the confirmed server model) and writes through
  `UnitField::set`. Row lists are keyed `For` loops by row ID, so typing, focus
  and caret survive saves, refetches and removal of an earlier row; the
  calculator only remounts on a new user/product, exactly like the React keys.
- `UnitEconomicsAutosave` (F03.2b2) is mounted per calculator. Its success
  callback calls `ApiQueries::unit_economics_saved` (version-guarded seed of the
  product calculator plus the React invalidations: project list, product goal,
  evaluation, forecast, paid tools and sidebar). "Отбросить черновик…" seeds the
  409 response's `current` snapshot through the same version guard. Mount
  cleanup cancels pending debounces; the session predicate blocks writes after
  logout or an account change.
- Conflict export: the conflicting draft stays the displayed model, and
  «Экспортировать JSON» downloads it before the saved version is loaded. The
  file matches `JSON.stringify(complete(model), null, 2)` byte for byte,
  including React's product key order (`quality_loss` before the rows).
- Import uses the browser `JSON.parse` for the original error message, rejects
  non-objects with the existing `invalidImport` text and deserializes through
  the shared DTO (legacy numeric/camelCase forms included).

## Mount and shell boundary

`routes/analytics.rs` is an interim Gate 1 mount used until F05.2b provides the
project shell, header, sidebar, product picker and remaining Gate 1 blocks. It
reproduces only the geometry of the React main column (`lg:w-72` aside, main
padding, `flex-col gap-10` page, `mt-2 … gap-4` product stack) and the
disclosure scopes (`ProjectDisclosureScope` → pathname → `product:<id>`), so the
block has the same width and localStorage keys. It renders the block for the
saved product selection. F05.2b should replace `AnalyticsGate` with its gate
page and render `<ProductScope><UnitEconomicsBlock/></ProductScope>` as the last
product child. Its wrapper carries `data-route="gate-unit-economics"` with the
build and API origin attributes; the foundation smoke (`rust-foundation.mjs`)
seeds a selected product and expects that marker and the rendered block on
Analytics, and the placeholder marker on the other gates.

Two destinations remain simplified until the navigator open-target (F05.2)
exists: the «Gate 4 · …» / «Gate 5 · …» buttons navigate to the gate URL with
the target hash without first saving the product selection or revealing the
nested section, and «Открыть бизнес-цель» scrolls to `gate0-block-product-goal`
when present, otherwise navigates to the Gate 0 URL with that hash.

## Verification (2026-12-23)

Isolated stack: disposable PostgreSQL 16 database `guru_agent_c_ue` on
`127.0.0.1:5400`, the worktree's `guru-api` on `5401` (signup enabled,
non-Secure cookies), the production React build `c8aa18d29728-react-g01c` served
by `vite preview` on `5402`, and the optimized Trunk release (`web-release`,
build `c8aa18d29728-mxzrt0cp-99034cf9`) served from `apps/web-rs/dist` by
`vite preview --outDir ../web-rs/dist` on `5403`. Both frontends proxy `/api`
same-origin to the one API. Chromium 160.0.8195.19.

```sh
cargo fmt --all --check
cargo test --locked -p guru-web --lib
cargo clippy --locked -p guru-web --all-targets -- -D warnings
cargo clippy --locked -p guru-web --all-targets --target wasm32-unknown-unknown -- -D warnings
(cd apps/web-rs && node scripts/trunk.mjs build)
GURU_JOURNEY_ORIGIN=http://127.0.0.1:5402 pnpm --filter @guru/web test:unit-economics-autosave
GURU_JOURNEY_ORIGIN=http://127.0.0.1:5403 pnpm --filter @guru/web test:unit-economics-autosave
GURU_REFERENCE_ORIGIN=http://127.0.0.1:5402 GURU_RUST_ORIGIN=http://127.0.0.1:5403 \
  pnpm --filter @guru/web test:rust-unit-economics-journey
GURU_REFERENCE_ORIGIN=http://127.0.0.1:5402 GURU_RUST_ORIGIN=http://127.0.0.1:5403 \
  GURU_G01C_OUTPUT=/path/to/evidence pnpm --filter @guru/web test:rust-unit-economics-pair
```

- The unmodified React autosave journey passed against both the React reference
  and the Rust candidate: immediate reload before the debounce recovered and
  saved the draft, two tabs produced a 409 that kept the saved price and the
  conflicting draft across a reload until «Отбросить черновик», an aborted
  request offered «Повторить сохранение» and the retry saved, and an in-flight
  response did not discard a newer edit.
- The cache journey observed identical behavior on both frontends after a real
  save: the header status changed from «Не начато» to «В работе», the save
  status returned to «Изменения сохраняются…», the project Unit Economics list
  was refetched exactly once and the saved product calculator was not refetched.
- Paired screenshots: all 28 pairs (7 states × light/dark × 1440/390) were exact
  in every decoded RGBA channel, with equal element size, state and
  byte-identical exported JSON (conflict draft) and CSV files.
  `paired/manifest.json` SHA-256
  `e3013e488f8a1c0013a56644b4c0cf3e67bb1f937ed05dd9e0e7752630b16c70`. The
  earlier full run (`initial-pointer-hover/`) had 26 exact pairs; both 390 px
  «Показать все направления» pairs differed in a 15 × 20 px area because the
  pointer, left at the clicked checkbox, hovered a number input (spin buttons)
  after the candidate was aligned. The script now parks the pointer outside the
  block on both sides before capture.

Each pair seeds its own project with identical data through the real API, logs
in through the same account, opens `/projects/<id>/gates/analytics`, performs
the state's action and screenshots `#unit-economics-block` (fixed clock, ru-RU,
Europe/Moscow, reduced motion, scale 1). States: fresh calculator, saved
calculator collapsed, all subsections open, validation errors (fees 120 %),
«Показать все направления», concurrent-tab conflict (with the conflict JSON
export) and failed request (with the CSV export). Exported files are compared by
name and SHA-256; inputs, open disclosures, text, theme, font and element size
are compared as state. Every decoded RGBA channel must be equal.

Element offset: the React gate page renders the not yet migrated company and
product blocks above Unit Economics. An unaligned diagnostic run (retained as
`unaligned-diagnostic`) had equal geometry and state, but 21–124 pixels of
anti-aliased rounded corners differed by a channel delta of 1–5, because
Chromium rasterizes those edges relative to the document position. The verified
run therefore inserts an empty spacer before the candidate's main content so the
block's document offset equals the React offset; the block and its pixels are
not modified, nothing is masked and no tolerance is applied.
`GURU_G01C_UNALIGNED=1` reproduces the diagnostic run. Once F05.2b renders the
real page above the block this alignment becomes unnecessary.

Evidence: `/var/lib/rex/projects/guru-rust-baseline-evidence/G01C/` (`paired/`
with PNGs, exported files and `manifest.json`, `paired.log`,
`unaligned-diagnostic/`, `initial-pointer-hover/`, `autosave-react.log`,
`autosave-rust.log`, `cache-journey.log` and `builds.json`).

After rebasing onto F05.1b (#354) and adding the route marker, everything was
re-run on the rebuilt stack (React `5b24043596e1-react-g01c`, Trunk
`5b24043596e1-mxzt9byq-f5d24116`): the foundation proxy smoke (12 routes, 3
redirects, 4 theme states), the React autosave journey on Rust, the cache
journey and again 28/28 exact pairs (`rebased-paired/manifest.json` SHA-256
`45ac346298fb0912a5376eb196d6e972949406d9e904f6c5250f821c511b8b73`; logs
prefixed `rebased-`).

The final run after rebasing onto F05.2b2 (#357), as merged in #355, rebuilt the
stack (React `5cdde62e151a-react-g01c`, Trunk `5cdde62e151a-mxztwgnk-5014d8a8`)
and passed native and WASM Clippy, the `guru-web` unit tests and the optimized
Trunk release, the foundation proxy smoke (12 routes, 3 redirects, 4 theme
states), the React autosave journey on Rust, the cache journey and 28/28 exact
pairs (`final/paired/manifest.json` SHA-256
`c9136d470f724264e0c1e22e2a1c2f73de9eeb646e82c2f8ea7d0b6f000a0f98`; logs in
`final/`).

## Remaining (G01C.2b)

- Mount inside the F05.2b gate page with the real product picker and remove the
  interim frame and spacer alignment; re-run the pair on full pages.
- Navigator open-target behavior of the destination links and the Gate 0 jump
  fallback (F05.2).
- Browser checks of JSON import (valid, invalid JSON, non-object), reset
  confirmation and print, and a pair of the error/loading skeleton states.

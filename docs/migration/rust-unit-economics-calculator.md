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

`routes/analytics.rs` is the Gate 1 page (`gate1-page.tsx`) inside the project
shell ([project-shell.md](project-shell.md)): the shared gate header
([gate-page.md](gate-page.md)), the «Компания» and «Продукт/Услуга» headings,
the product picker and, for the selected product, Unit Economics in its final
place. Comments mark where the G01A and G01B `WorkflowGroup`s go. The picker
provides the `product:<id>` disclosure scope. The wrapper carries
`data-route="gate-unit-economics"` with the build and API origin attributes for
the foundation smoke (`rust-foundation.mjs`).

- Route fragments open their block as in React (`hash_anchor`); those of blocks
  that are not ported yet find nothing.
- «Gate 4 · …» and «Gate 5 · …» use `use_open_target`
  (`features/navigator/open_target.rs`): it saves the product selection, stops
  if a newer choice is pending, opens the gate and reveals the block. Gate 5
  takes the product with `take_navigator_forecast_product`.
- «Открыть бизнес-цель» uses `jump` (`features/gates/jump.rs`). While Gate 1 is
  mounted, `use_gate0_jump_fallback` opens blocks that are not on it on Gate 0.

## Verification of G01C.2a (2026-12-23)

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

After moving the block into the F05.2b3 project shell, the autosave journey
(React and Rust), the cache journey and all 28 pairs passed again, exact; see
[project-shell.md](project-shell.md). They passed again with the shared gate
header above the block ([gate-page.md](gate-page.md)).

## Verification of G01C.2b (2026-12-23)

Same kind of stack as [gate-page.md](gate-page.md), production React against the
optimized Trunk build.

```sh
GURU_G01C_OUTPUT=/path/to/evidence pnpm --filter @guru/web test:rust-unit-economics-pair
pnpm --filter @guru/web test:rust-gate1-economics-journey
```

- **Pairs:** 56/56 exact, light/dark × 1440/390, 14 states: the seven of G01C.2a
  plus no selected product, block and calculator loading and error, import error
  and print media. The screenshot is the whole page with the shell. There is no
  spacer, mask, tolerance or retry.
- **What the pairs do not cover:** the G01A/G01B groups are not ported, so the
  script hides them on the React page with `display: none`. These are therefore
  not pairs of the complete Gate 1 page.
- **Journey**, identical on both sides: picker change and reload; nine imported
  files (accepted, empty, invalid JSON, not an object, wrong row type); reset
  dismissed and confirmed; print; both gate links, also for another product,
  with a failed selection save and with a newer choice; «Открыть бизнес-цель»;
  the `#unit-economics-block` fragment.
- **Stand-ins:** Gate 4 and Gate 5 are not ported, so on Rust the journey adds
  elements with the ids of the React blocks. Navigation, saved selection and
  opening are real; repeat without stand-ins when those blocks land.

Known differences:

- After an import or reset Rust sends the completed model and React only the
  given fields. The API fills the same defaults and the saved models are equal.
- For JSON with a wrong field type, the text after «Не удалось прочитать JSON:»
  is the parser's own message, which differs from React's JavaScript error.

These results are from the tree rebased onto #368 (Trunk build
`02402d626ba1-my0ar1ts-27b73e59`). Regressions on the same build: shell 44/44,
gate header and exports 36/36 and Gate 0 product section 96/96 exact; the
foundation smoke, the Unit Economics autosave and cache journeys and the three
Gate 0 journeys passed; fmt, native and WASM Clippy with `-D warnings`; 62 unit
tests passed, 14 ignored. The Gate 0 company section was 91/92 in the first run
(one Rust capture still showed the sidebar percentage from before the save),
16/16 when that state was repeated and 92/92 in a full repeat.

Two waits in the new scripts were corrected after failures on the busy build
host: the journey reads the selection only after the second save is answered,
and the loading states are captured only when every request except the held one
has finished.

Evidence: `guru-rust-baseline-evidence/G01C/gate1-mount-368/`
(`gate1-full/manifest.json` SHA-256
`21f127b64742d7f8da01d0b3914024ff27c8f6a1746d544a1fd06f187faced02`).

## Verification of G01C.2c (2026-12-25)

Pairs of the complete Gate 1 page with G01A and G01B, nothing hidden on either
side. Production React against the optimized Trunk build of `10733847` (G01Bg).

```sh
GURU_G00_OUTPUT=/path/to/evidence pnpm --filter @guru/web test:rust-gate1-page-pair
```

- **Pairs:** 40/40 exact, light/dark × 1440/390, 10 states, without masks or
  tolerance: an empty project with and without a selected product; one project
  with data in every block, as it loads; the same with the demand groups of the
  company and the product opened (`company-open`), the product's demand group
  alone, the audit with «Главная», the product card, the service page of a
  product without a type, and Unit Economics; and the page whose demand,
  comparison, audience and audit reads fail.
- **Long pages:** Chromium draws at most 16384 px in one picture, and the
  longest page here has 30951 px. The pair runner takes a page above 16000 px in
  several pictures and compares each. The 36 pairs of G01Bb, which also capture
  single elements and floating panels, are exact with the changed runner.
- Not repeated: the stand-ins of the G01C.2b journey for the Gate 4 and Gate 5
  blocks stay until those gates are ported.

Evidence: `guru-rust-baseline-evidence/G01C/complete-page/`.

## Gate 5 cross-gate verification (2026-12-26)

The paired Unit Economics browser journey passed with the real «Исходные
показатели» section in Gate 5. It opens the section for another product, saves
that selection, and checks its visibility and focus. The same journey covers a
failed selection save and a newer choice that cancels navigation.

Production React `2e97c0c5a98b-my08m0cq` and the G05Ac CI release
`a20ae03e4f23-my4309ja-f5872ab4` (the same tree as `26dc1174`, PR #419) used one
isolated API. The local bootstrap pointed the CI build at that API and kept its
WASM and CSS bytes intact. The Gate 4 finance target still uses the fixture
until its actual view lands.

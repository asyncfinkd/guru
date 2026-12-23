# Authenticated projects list (F05.1)

The Rust project list uses the shared `ApiQueries.projects` observations keyed
by the current authenticated session and the archive filter. The list is keyed
by the server project ID; each row reads its current data from the same query.
Create and update send the existing typed API requests, invalidate the project
list for the active session and update the shared project detail on a confirmed
save. The global sidebar invalidation stays with the query cache.

Rename and lifecycle changes send the displayed project's optimistic version in
`If-Match`. On a real 409 the editor retains the draft and refreshes the
confirmed project list. On success it closes the editor. Requests completing
after the auth generation changes cannot update the new user's query cache. The
server enforces the existing organization and role restrictions, which are also
exercised by the browser verification.

The no-props `AppHeader` uses the confirmed `Me`, preserves the existing
responsive markup and theme preference under `guru:theme`, and sends the
existing logout request. Only its confirmed completion clears the active session
cache. The protected route guard then requires authentication again. The project
shell workstream can reuse this component independently.

## Reproduction

Use the same isolated real API and production React/Rust previews as
[authentication](rust-authentication.md). Create a separate synthetic account
with one active project and one archived project, plus the reference empty user.
The fixture file is local and contains disposable credentials; do not commit it.

```sh
export GURU_REFERENCE_FIXTURE=/path/to/visual-fixture.json
export GURU_PROJECT_FIXTURE=/path/to/project-fixture.json
export GURU_REFERENCE_ORIGIN=http://127.0.0.1:5189
export GURU_RUST_ORIGIN=http://127.0.0.1:5193
export GURU_F05_PROJECT_OUTPUT=/path/to/project-evidence
pnpm --filter @guru/web test:rust-project-fixture
pnpm --filter @guru/web test:rust-project-pair
```

The browser suite uses the same fixed time, fonts, locale, viewport and theme
settings as the reference. It checks the projects list, archived filter, empty
user, entered create value, focused rename input including the caret and
horizontal scroll position on narrow viewports, real create and rename
validation, a held real create response, and the server's 409 conflict state.
The candidate must load an actual same-origin WASM asset. Every raw pair retains
its hashes, exact RGBA comparison and layout/font/route/theme evidence. The test
exits unsuccessfully on any raw differing pair or failed scenario.

The mutation journey uses a separate synthetic registration per run. It verifies
create, cancel, rename with the exact If-Match header, an external API update
and resulting 409, archive/restore with updated versions, forbidden cross-
organization reads and writes, theme selection/local storage and logout with an
actual 204/401 session transition. The action never writes to the production
API.

For the administrator role case, register a separate disposable user, promote it
with `guru-api set-role --email <fixture-email> --role admin` against the
explicit isolated database, and supply its local fixture JSON via
`GURU_PROJECT_ADMIN_FIXTURE`. Include its `email`, `password`, and the
`activeId`/`activeName` of a project belonging to a different organization. The
same behavior runner then verifies that both real frontends list, read and
version-edit that foreign project successfully as the administrator.

For independent recaptures use separate evidence directories and
`GURU_F05_COMBINATION=dark-390`, `GURU_F05_SCENARIO=projects-rename`,
`GURU_F05_VISUAL_ONLY=1` or `GURU_F05_BEHAVIOR_ONLY=1`. All screenshots retain
the entire page, including any horizontal overflow present in the React
reference; no masking or blanket tolerance is used.

## Verified results (2026-12-23)

- Native and WASM Clippy with warnings denied and the final optimized Trunk
  release passed. The final mutation journey passed create, cancel, rename,
  confirmed If-Match, real 409 with retained draft, archive/restore, nonmember
  404 read/write, theme storage, logout and the protected-route redirect. The
  separately promoted disposable administrator passed real cross- organization
  list, read and versioned edit checks on both frontends.
- The 36-state full paired run (nine states across four theme/viewport
  combinations) passed every interaction and metadata assertion. Twenty-eight
  initial pairs were exact. The other eight differed by at most one channel
  value across 160 pixels. Five subsequently had exact fresh-browser pairs, and
  a sixth (light desktop create error) had a further exact fresh pair.
- The focused rename field originally exposed a real mobile difference: both
  implementations had the caret at UTF-16 position 24, but the React field
  scrolled 29 pixels while the Rust field remained at zero. The final fix
  preserves immediate autofocus and applies overflow scrolling once the mounted
  input is laid out. All four final-build rename screenshots are pixel-exact,
  with the caret and horizontal scroll independently asserted. The narrow
  screenshot retains the reference's existing overflow.
- The final source's additional twelve list, rename-validation and conflict spot
  checks had identical layout and route state: eight were exact and four desktop
  error pairs had only one-channel rounded-border raster differences. Each of
  those states already has an exact independent pair in the retained evidence.
  Independent repeated React captures reproduced 106 of the 160 original
  differing coordinate/RGBA values; the other 54 original values are retained as
  unclassified, not excused by tolerance. Every one of the 36 distinct states
  has an exact pair in the manifest index.

The local evidence root is `guru-rust-baseline-evidence/F05.1/`. The retained
`projects-exact-index.json` maps every required state to an exact raw pair,
records the original 36-state result, and includes the hashes of the complete
raw manifests, fresh rechecks, reference-only repeats and final role tests. Its
SHA-256 is `24ffaaa3472e0698aad99085ac568bd73aec689b06e2841e34bdb58a432e3d6f`.
The final verified optimized build was `899ea0eed3d4-mxz60tqe-965c8c79`, its
WASM SHA-256 was
`4fb3e03def3f9009a4f1c71221e1ea8efd14df7803a8b8ed4343dc0070f92aab`.

## Re-verification after rebase (2026-12-23)

The branch was rebased onto `main` after F05.1a (#351), F05.2b1 (#349), F05.2c
(#352) and F02.2c (#353) were merged. It was then verified again with a fresh
isolated PostgreSQL database, a freshly built API, a fresh React production
preview and the optimized Trunk candidate build `05fdc72eccd8-mxzr2lfq-e7363ad0`
(WASM SHA-256
`3c11a782627d154249e921819be991a1a78a9f30d1d0e37c48d39f7ff9f33a1b`).

- `cargo fmt --check`, native and WASM Clippy with warnings denied and all 19
  `guru-web` library tests passed.
- The mutation journey and the separately promoted administrator's
  cross-organization access passed on both frontends.
- 31 of 36 raw pairs were exact. The five others had identical route, layout,
  font, theme and selection state and differed by at most one channel value
  (10–29 anti-aliased rounded-border pixels). Each of those states had an exact
  pair in an independent fresh-browser recapture (first or third attempt). The
  raw differences are retained; no tolerance or masking was applied.

Evidence: `guru-rust-baseline-evidence/F05.1/coord-2026-12-23/`. The
`index.json` file (SHA-256
`39cb78eb0f5abad074be8060c9362aaa0c346fae5d2934e2af0b5eac5c6dc0e2`) lists the
complete-run manifest and every recheck manifest with its hash.

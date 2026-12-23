# Authentication routes (F05.1)

The Rust frontend uses the existing Russian dictionary, GURU design tokens and
shared field, card, button and alert components for login and registration. The
form action submits the generated `LoginRequest` or `RegisterRequest` to the
existing API. The browser continues to own the HttpOnly session cookie.

Both routes capture the current auth epoch before sending a request and accept
successful `Me` responses through the shared query cache before navigation.
Protected routes observe the same `Me` query and mount their content only once
its confirmed user matches the active session. A confirmed 401 redirects to
login with the original relative pathname, query and fragment. The login
redirect also rejects network-path and backslash-prefixed destinations. A
non-authentication refresh failure can retain the previously confirmed session.

The complete F05.1 acceptance additionally requires the authenticated header,
logout and projects lifecycle screens, tracked in the separate projects slice.

## Reproduction

Use the isolated PostgreSQL fixture from the React reference workflow. Run the
real API twice against that disposable database, with `GURU_ALLOW_SIGNUP=true`
and `GURU_ALLOW_SIGNUP=false`. Serve the production React reference and
optimized Trunk candidate against each corresponding API origin. The visual
harness uses fresh Chromium contexts, the reference fixed time, real network
responses, Russian locale, Moscow timezone and the same light/dark settings and
viewport sizes as S0.3. Never point these fixture-creating tests at a deployed
API.

```sh
export GURU_REFERENCE_FIXTURE=/path/to/visual-fixture.json
export GURU_REFERENCE_ORIGIN=http://127.0.0.1:5189
export GURU_REFERENCE_SIGNUP_DISABLED_ORIGIN=http://127.0.0.1:5190
export GURU_RUST_ORIGIN=http://127.0.0.1:5191
export GURU_RUST_SIGNUP_DISABLED_ORIGIN=http://127.0.0.1:5192
export GURU_F05_OUTPUT=/path/to/auth-evidence
pnpm --filter @guru/web test:rust-auth-pair
```

The pair command captures 17 states at 1440 × 900 and 390 × 844 in both themes.
It checks field labels, `required`, autocomplete, actual API error code/message,
field-level associations, submit-by-Enter, pending controls and cleanup, the
password hint, wrapped registration name, generic network errors and the
collapsed/expanded session-load error disclosure. Pending screens hold the real
error response until after the screenshot. The candidate must receive a
successful same-origin WASM response. Each pair records PNG hashes, dimensions,
route, scroll, layout, font/theme/selection state and exact decoded RGBA
differences. It exits unsuccessfully if any raw pair differs.

The same command runs five separate browser behaviors for links, registration
error recovery, the protected route redirect, login and registration session
success. It registers a disposable account and checks the actual authenticated
`/me` and project list response. Optional `GURU_F05_COMBINATION=light-1440`,
`GURU_F05_SCENARIO=login-initial`, `GURU_F05_VISUAL_ONLY=1` or
`GURU_F05_BEHAVIOR_ONLY=1` isolate a subset and use a separate evidence
directory.

Chromium runs with `--disable-partial-raster`. With partial raster, two captures
of the same page could differ by a few pixels on anti-aliased edges (12 of 68
pairs on 2026-12-23); with it disabled all 68 were exact.

For a raw differing pair, both commands below retain the original PNGs and
manifest. They create separate repeat evidence directories and never mask pixels
or apply a general tolerance:

```sh
pnpm --filter @guru/web test:rust-auth-repeat
pnpm --filter @guru/web test:rust-auth-recheck
```

`test:rust-auth-repeat` independently re-renders the exact reference state and
checks that every candidate RGBA value at a differing coordinate is also
observed in the reference. `test:rust-auth-recheck` independently re-captures
both frontends, retaining every raw result (up to four tries per differing
state). It requires an exact repeat and fails on unresolved states. The raw
initial difference manifest remains part of the evidence even if an independent
repeat is exact.

The foundation smoke now registers a real user and creates a real project in its
isolated API proxy run before checking protected routes. The separate configured
origin static artifact covers public routes and theme painting because its
configured API hostname is intentionally unavailable.

```sh
cargo test --locked -p guru-web --lib routes::auth::tests
cargo clippy --locked -p guru-web --all-targets -- -D warnings
cargo clippy --locked -p guru-web --all-targets --target wasm32-unknown-unknown -- -D warnings
```

## Verified results (2026-12-23)

- Native and WASM Clippy with warnings denied, both focused auth unit tests, and
  the optimized Trunk release passed.
- The first final-cache real browser run captured all 60 form states with a
  successful same-origin WASM response per candidate. Forty initial pairs were
  exact. The remaining 20 were one-value channel differences with identical
  geometry, font, selection and route metadata. Eighteen states had an exact
  independent pair within the four recaptures; the last two had exact fresh
  browser pairs. Thus all 60 distinct form states have an exact pair, while the
  original differences remain available.
- The earlier 60-state exploratory run recorded 381 differing coordinates, each
  with maximum channel delta one. Independently repeated React captures
  reproduced 371 exact candidate RGBA values. Ten original values in the mobile
  login-network-error case were not independently observed in React. Eight of
  ten fresh-browser pairs of that state were exact. Those ten values remain
  explicitly unclassified in the raw evidence; no tolerance was applied.
- The later session-load error disclosure addition retained the original CSS
  SHA-256 `db9c0fe18a64867bd77ff6d9f2bc0785a5c755844c9773b2e80c2ec6507547f6`.
  Its eight new states (collapsed and expanded, both themes and viewports) were
  all exact. Eight login/register initial state spot checks on that optimized
  build were exact as well. This gives 68 distinct required auth states with an
  exact real React/Rust pair.
- All five browser behavior checks passed again on the final optimized build.
  The authenticated foundation smoke verified 12 routes, three redirects and
  four theme states on the shared-cache build.

The local evidence root is `guru-rust-baseline-evidence/F05.1/` in the migration
workspace. Raw PNGs and unmasked diff PNGs stay in their respective directories.
The following manifest SHA-256 values identify the principal results:

| Directory                         | SHA-256 of `manifest.json`                                         |
| --------------------------------- | ------------------------------------------------------------------ |
| `verified-light-1440`             | `9c8a7f6a59b3d9d6437328cfe7b788c98d65f18a46e7fc993e5873e60884a259` |
| `verified-light-1440-rechecks`    | `075966209016e2452d27652856ef30277b14239b8ae345eea4539b9f30db443f` |
| `verified-light-390`              | `419b638b6e1682b2a471449fe5bc64ebb572f0d651157e8e4618d1f14ba56067` |
| `verified-light-390-rechecks`     | `3c5e466481a02be5d290a2dc78e9eb593cfb58d7f91b75ff9172caca59f3918e` |
| `verified-dark-1440`              | `0e64a524b2bccb62b605a5f8f5d1a82ff4384cd38a072d425ba39e3e4e6d2948` |
| `verified-dark-1440-rechecks`     | `add339885adb9bfab558840aaa80136cb6be27c6376aae29af006a0192d8d2f1` |
| `verified-dark-390`               | `f913926a4a53d2700f8289564b12165d81dbc97ed18a756b2ed7f6b7aa99a2b4` |
| `verified-dark-390-rechecks`      | `cc328ca0d075aab95683dc447a601de94ed0cd70cab9c14ac82b6fc600774439` |
| `fresh-light-empty-name`          | `98ca3a152aedb4bc9b10d1cfde2bce0e4ac1584f8995e9636319f6a5da94576b` |
| `fresh-light-empty-name-rechecks` | `fd687953c77ebb3077865fb606c625405455d50ecd0b6a386ca6345f4ce9bd03` |
| `fresh-dark-invalid-email`        | `bea026c1fab84fe42484839471beabc7838bb9f7d51bad38b75b0ca683b27019` |
| `paired`                          | `12f4f0d1b9624a2fa91cd9dda6cbe2c292f005e2977b2b942ab9d72a4fb6b94f` |
| `paired-reference-repeats`        | `7200890d1fd3c14828faed45be9e4b23414c22c2b15dabec2776ac82c791ac2e` |
| `paired-network-fresh-browser`    | `1446967b5175f6320a214de56827502e729b8da7358ed168f013daecd1354675` |
| `session-final-behavior`          | `7a5d16ec28d1e119d04196dc9f1533e2da602fe3dc508851aca2843bdd8f830d` |

The sixteen final-build session-error/initial-form manifests are indexed by
local `session-final-index.json` (SHA-256
`1dc10fbaba9e77984591956e998e3730e5881716112c73781afc4203b9bb6014`).

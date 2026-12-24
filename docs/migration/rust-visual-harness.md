# X02.1.2 — Paired visual verification

The shared browser harness uses the real S0.3 fixture and the same actions for
React and Rust. The archived [React reference](react-visual-reference.md)
remains the source of visual states. Each migrated slice must obtain its own
successful paired result before its visual acceptance checkbox is completed.

## Capture equivalent product states

Restore the S0.3 custom PostgreSQL fixture dump into two disposable databases
and run the respective local APIs and frontend builds against these identical
copies. This preserves project, product and category IDs, timestamps, account
selection and synthetic data for pixel comparisons. Use loopback origins only,
with the provider credentials absent. Follow
[reference setup](react-visual-reference.md) for the existing fixture and
production-mode React build, and [TECH.md](../TECH.md) for the Rust build.
Record the full commit hash of each actual build. Its `/version.json` must carry
that commit prefix. A new capture verifies the build before and after the
browser journeys.

From the repository root, capture the same slice against each local frontend:

```bash
GURU_REFERENCE_ORIGIN=http://127.0.0.1:5187 \
GURU_REFERENCE_FIXTURE=/path/to/visual-fixture.json \
GURU_REFERENCE_OUTPUT=/path/to/evidence/react \
GURU_VISUAL_IMPLEMENTATION=react \
GURU_VISUAL_REVISION=<full-react-source-commit> \
GURU_VISUAL_REFERENCE_REVISION=<agreed-react-source-commit> \
GURU_VISUAL_SLICE=auth-projects \
pnpm --filter @guru/web test:visual:capture
```

```bash
GURU_REFERENCE_ORIGIN=http://127.0.0.1:5188 \
GURU_REFERENCE_FIXTURE=/path/to/visual-fixture.json \
GURU_REFERENCE_OUTPUT=/path/to/evidence/rust \
GURU_VISUAL_IMPLEMENTATION=rust \
GURU_VISUAL_REVISION=<full-rust-source-commit> \
GURU_VISUAL_REFERENCE_REVISION=<agreed-react-source-commit> \
GURU_VISUAL_SLICE=auth-projects \
pnpm --filter @guru/web test:visual:capture
```

The fixture files contain synthetic account credentials, so keep them outside
the checkout and out of shared results. The capture manifests contain only
fixture IDs, evidence and build metadata. Available slices are `auth-projects`,
`shell`, `passport`, `gate:starting-point`, `gate:analytics`,
`gate:traffic-readiness`, `gate:implementation`, `gate:evaluation`,
`gate:forecasting`, `gate:reports` and `all`. A feature slice still uses the
real login/account workflow; its auth and required product states must actually
be available. The archived S0.3 command `test:reference:visual` remains
available with its original manifest format and resume behavior.

Both builds use the same Playwright/Chromium, light and dark themes, desktop
1440×900 and narrow 390×844, scale factor 1, ru-RU locale, Europe/Moscow
timezone and fixed browser time. Each capture waits for stable layout, fonts,
decoded images and network settling, then records exact URL, scroll, document
geometry, font metadata, selected options, open disclosures and screenshot
dimensions. Browser exceptions, missing required states, unexpected API
responses and writes outside the existing auth/selection fixture flow fail the
journey. Identified Rust captures additionally require evidence of a loaded
same-origin WASM asset for every screenshot. The browser helper records complete
successful WASM responses with the correct MIME type, independent of fixed-clock
resource timing. Evidence persists through SPA navigation and resets for new
full documents; cached revalidation requires a previously verified asset.

## Verify pairs

```bash
pnpm --filter @guru/web test:visual:compare \
  --react /path/to/evidence/react/manifest.json \
  --rust /path/to/evidence/rust/manifest.json \
  --output /path/to/evidence/comparison
```

The comparator accepts an archived, complete S0.3 React `manifest.json` as the
reference for a matching Rust slice, or a new identified React capture of the
same slice. It revalidates the bytes, SHA-256, PNG dimensions, completeness of
journeys and all declared theme/viewport combinations. It verifies the same
reference revision, browser, fixture, environment and per-capture state.
Missing/extra states, mismatched metadata or any differing decoded RGBA channel
fail the comparison. Encoded byte equality is a shortcut for exact pixel
equality; different PNG encodings are compared in Chromium canvas. A changed
image produces a red-on-white diff PNG, changed-pixel count, maximum channel
delta, bounds and the first 128 exact coordinate/color pairs. There is no
blanket tolerance or screenshot masking.

The command writes `comparison.json` and any diff images, exits nonzero on
invalid evidence or differences, and distinguishes `matched-slice` from
`matched-full-journey`. Both input manifests and paired screenshots remain the
primary evidence. The React archive can be verified independently without any
migration acceptance claim:

```bash
pnpm --filter @guru/web test:visual:compare \
  --validate-reference /path/to/S0.3/screenshots/manifest.json
```

## Additional feature scenarios

`apps/web/e2e/visual-browser.mjs` exports `openVisualPage`, `captureVisualPage`,
`capturePair`, `comparePng` and `visualStateDifferences`. Feature tests can pass
separate reference/candidate origins and explicit per-page actions to
`capturePair`. Each action receives its own isolated page/context/origin and can
return screenshot options and a cleanup callback invoked after capture before
closing its context. A verified held-response test can set
`waitForNetworkIdle: false` to capture a genuine pending state while still
waiting for stable layout and fonts. The return value contains paired image
bytes, captured state, loaded WASM resources and exact differences for the
feature's evidence and assertions.

For a full page Chromium can shrink the viewport to 1 × 1 for a moment. The
narrow layout then hides the project sidebar, and a focused field in it is
blurred: 11 of 300 captures of the open quick task in React and 14 of 300 in
Rust lost the focus ring. `focusedScreenshot` takes such a picture again. With
it, 300 captures of each side had identical bytes (15 and 22 were repeated). Use
it instead of `page.screenshot` for full pages.

`pnpm --filter @guru/web test:visual:checker` runs the browser utility
regressions in the dedicated Rust web CI workflow. It verifies one-channel
differences, dimension and capture state mismatches, missing captures, tampered
PNGs, fixture mismatch, required Rust WASM evidence, fixed-clock and SPA/full
navigation response tracking, and paired context cleanup. These are checker
tests; feature parity requires the matching actual product screens.

## Harness validation evidence — 2026-12-22

Local evidence is stored outside the checkout at
`/var/lib/rex/projects/guru-rust-baseline-evidence/X02.1.2/` with the two React
`auth-projects` recaptures, their manifests, exact pixel diagnostics and checker
logs. The original S0.3 manifest and all 236 PNGs independently verified; its
SHA-256 remains
`1b7d93b681ed45986ccc2416b4c04c64a57ab216e6bd07ae688ebacf6e1a9493`. The legacy
resume command against a separate copy retained that exact hash.

The new identified slice captured 28 actual React screenshots in each of two
runs against the restored synthetic fixture and the original production-mode
React artifact `0757f439681b-react-reference`. Every route, scroll, document,
font, selected option, disclosure state and dimension matched the archived
reference. The first run reproduced 27 of 28 PNGs byte-identically; the second
reproduced 26 of 28. The only observed differences were React-to-React repeats
of `auth-login-error`:

| Capture           | Changed pixels | Maximum channel delta | Inclusive bounds (x/y) |
| ----------------- | -------------: | --------------------: | ---------------------- |
| First, light 1440 |             26 |                     1 | (528,311)–(911,573)    |
| Second, light 390 |             26 |                     1 | (16,283)–(373,545)     |
| Second, dark 1440 |             20 |                     1 | (528,311)–(911,573)    |

The changing combinations and identical recorded state establish a concrete
React recapture variation; the harness retains exact red diff images and
coordinate/color JSON. No pixel allowance is applied. These validation runs
establish the capture and comparison tooling. Actual Rust route parity remains
pending for F05 and the feature workstreams.

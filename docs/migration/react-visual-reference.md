# S0.3 — React visual and performance reference

The reference is the React/API source tree from
`0757f439681b8b280b9328cd1d8dd28463d22a03`, which is unchanged in the merged
migration documentation revision `fdcbdf9f17eece40667675bc8640af78b4258a48`. The
screenshots and timings use a production-mode Vite build of those sources, not
the development server. The local preview proxies the existing API to the same
origin. The production React site remains the visual specification.

## Reproduction

Follow the isolated PostgreSQL/API setup in [S0.2](react-reference.md). Start
with a fresh disposable database, no Yandex credentials, all services bound to
loopback. Set `GURU_REFERENCE_OUTPUT` to an evidence directory outside the
checkout. Seed the synthetic fixture through the real API:

```sh
export GURU_REFERENCE_OUTPUT=/var/lib/rex/projects/guru-rust-baseline-evidence/S0.3
GURU_REFERENCE_API=http://127.0.0.1:58137 pnpm --filter @guru/web test:reference:fixture
```

The fixture creates separate synthetic visual and performance accounts, each
with a populated and an empty project, plus an account with no projects. The
populated project has a primary product, control product, service, category,
company and product goals, a saved Unit Economics calculator, imported demand
phrases, product/page semantics and a calendar event. The performance fixture
imports 150 CSV demand rows alongside two page-semantic phrases. Display values
and fixture order are fixed. Account passwords and generated IDs are stored only
in local mode-0600 fixture files; they are synthetic. A pre-capture PostgreSQL
custom-format dump preserves the exact fixture IDs, timestamps and initial
selection for paired future Rust captures. Restore that dump into an isolated
database when pixel comparison is required, rather than regenerating
identifiable rows with different timestamps.

Build and serve the React reference:

```sh
pnpm install --frozen-lockfile
GURU_BUILD_ID=0757f439681b-react-reference VITE_API_URL= pnpm --filter @guru/web build
GURU_API_URL=http://127.0.0.1:58137 pnpm --filter @guru/web preview --host 127.0.0.1 --port 5187 --strictPort
```

Capture screenshots using the visual fixture. Browser libraries on the local
host use the same Playwright dependency path documented in S0.2:

```sh
GURU_REFERENCE_ORIGIN=http://127.0.0.1:5187 \
  GURU_REFERENCE_FIXTURE="$GURU_REFERENCE_OUTPUT/visual-fixture.json" \
  GURU_REFERENCE_OUTPUT="$GURU_REFERENCE_OUTPUT/screenshots" \
  pnpm --filter @guru/web test:reference:visual
```

Run the performance harness against its separate account after visual capture is
finished, with no build or screenshot jobs contending for CPU:

```sh
GURU_REFERENCE_ORIGIN=http://127.0.0.1:5187 \
  GURU_REFERENCE_FIXTURE="$GURU_REFERENCE_OUTPUT/performance-fixture.json" \
  GURU_REFERENCE_OUTPUT="$GURU_REFERENCE_OUTPUT/performance.json" \
  pnpm --filter @guru/web test:reference:performance
```

### Measuring the Rust candidate

Set `GURU_REFERENCE_FRONTEND=rust` and `GURU_REFERENCE_DIST` to the release
assets served at `GURU_REFERENCE_ORIGIN`. Run the same command against both
frontends with the same fixture, browser, viewport and network setup. For an
alternate React release directory, set `GURU_REFERENCE_DIST` with the default
frontend. Use separate output files and measure each frontend while the host is
idle.

The report includes the detected WASM bytes in the compressed initial payload.
Memory records CDP JavaScript heap, backing storage, DOM counters and exported
WASM linear memory capacity separately. The paired harness uses the same
navigation, input and dense demand-table checks in both runs.

## Results

### Visual capture

All four journeys passed on 2026-12-22: light 1440 × 900, light 390 × 844, dark
1440 × 900, and dark 390 × 844. Each has 59 captures, for a total of 236 PNGs
(68 full-page). The route coverage includes login/register and invalid login,
populated/empty projects and rename, navigator/sidebar, passport and empty
passport, seven gates with company/product/control and expanded states, service
Gate 1, calendar and its redirect, and not-found. Gate 5's company, product and
control scopes each have full-page captures. Repeated projects captures matched
SHA-256 exactly in every configuration. All 236 image files, PNG dimensions and
hashes were verified independently; see the
[visual reference index](react-visual-index.md).

The fixture DB snapshot was created before the journeys. Chromium 160.0.8195.19
/ Playwright 1.66.0 used fixed browser time `2026-12-22T12:00:00.000Z`, ru-RU
locale, Europe/Moscow timezone, scale factor 1, settled network, loaded fonts
and disabled screenshot animations. The real rendered font on this host was
DejaVu Sans Regular/Bold (system fallback from the existing CSS stack). Capture
the later Rust counterpart under the same font/browser conditions. No screenshot
masking or CSS overrides were applied. Each journey recorded zero page
exceptions, allowed authentication and product-selection requests only, one
intentional bad-login HTTP 401 and three HTTP 409 responses from
`/traffic-readiness/metrika/goals` with `binding_required` on the disconnected
fixture.

The current React reference has horizontal overflow at width 390: project rename
form document width 460, populated/empty/expanded passport width 532, in both
themes. The original layout is captured in the baseline. One Chromium process
disconnected during the first dark/mobile pass; the completed runs were
hash-verified and that combination was rerun in a fresh browser. The final
manifest contains four passed journeys.

### Production-style browser performance

Three cold browser contexts per viewport, light theme, Russian locale, Moscow
timezone, no network/CPU throttling, loopback Vite preview and debug local API.
Host: AMD EPYC, 8 logical CPUs, 25.2 GB RAM. `usableMs` is measured from the
Playwright action through the expected rendered UI and two animation frames;
request counts settle separately after a 250 ms quiet window. The numbers
include automation overhead and describe this reproducible local environment.

| Initial asset    | Raw bytes | Gzip bytes | Brotli bytes |
| ---------------- | --------: | ---------: | -----------: |
| Entry JavaScript | 1,085,718 |    305,861 |      247,679 |
| CSS              |    57,613 |     11,364 |        9,511 |
| JS + CSS         | 1,143,331 |    317,225 |      257,190 |

Initial gzip including HTML (605 B) and version manifest (61 B) is 317,891 B;
WASM is 0 B. Sizes above use Node gzip level 9 and Brotli recompression for
future comparison. Actual cold preview resource encoded transfer was 306,236 B
JS / 11,386 B CSS, with 300 B headers per resource. The complete lazy-chunk
inventory is in the performance report.

| Visible route/action    | 1440 median ms | 390 median ms | Total/API requests |
| ----------------------- | -------------: | ------------: | -----------------: |
| Cold login page         |          512.9 |         358.5 |              4 / 0 |
| Login submit → projects |          433.9 |         359.1 |              2 / 2 |
| Open project            |          595.6 |         558.3 |            12 / 10 |
| Analytics               |          702.8 |         417.7 |            14 / 14 |
| Traffic readiness       |        1,348.7 |         964.5 |              4 / 4 |
| Implementation          |          470.0 |         409.9 |            16 / 16 |
| Evaluation              |          550.0 |         498.1 |              3 / 3 |
| Forecasting             |          225.0 |         267.3 |              6 / 6 |
| Reports                 |          449.1 |         422.2 |              5 / 5 |
| Passport                |          202.0 |         327.5 |              5 / 4 |

The dense seeded Gate 1 demand grid rendered 152 rows × 11 columns and 4,440
grid descendants. Filtering to zero rows and restoring all rows had median
latencies 165.5/651.5 ms desktop and 163.7/542.9 ms mobile, with zero requests.
Controlled project input keydown-to-second-frame median/p95 was 19.7/56.1 ms
desktop and 15.4/34.5 ms mobile (30 key events each). CDP `JSHeapUsedSize` after
the first project was 9,968,552/9,982,964 B desktop/mobile, and after all routes
and the grid 18,809,664/18,808,812 B; no forced garbage collection. Zero page
exceptions across six samples, 12 console errors corresponding to 12 expected
disconnected Metrika goal HTTP 409 responses, and six login POSTs as the only
writes. Full per-run raw data, p95 and memory counters are retained.

### Evidence and verification

Evidence is retained on the shared host in
`/var/lib/rex/projects/guru-rust-baseline-evidence/S0.3/`:

- `screenshots/manifest.json`, all PNGs and `platform-fonts.json` identify the
  exact visual reference and fonts. Manifest SHA-256:
  `1b7d93b681ed45986ccc2416b4c04c64a57ab216e6bd07ae688ebacf6e1a9493`.
- `performance.json` contains six verified samples, aggregate metrics, actual
  requests, browser errors and bundle inventory. SHA-256:
  `86510525546dce2341de08d263bc92c9a26afe93b5a05755690ce22889e56017`.
- `reference-fixture.dump` and its `.sha256` file preserve the synthetic
  pre-capture database, with `visual-fixture.json` and
  `performance-fixture.json` stored locally (mode 0600). The fixture has 125
  successful migrations, four synthetic projects and zero OAuth accounts. API,
  preview and PostgreSQL test services were stopped after capture.
- `web-build.log`, environment and database summary record the production build
  and local setup.

These are the React reference artifacts. Paired React/Rust comparisons will use
the same fixtures, screenshot harness and measurements during the implementation
stages.

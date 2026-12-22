# G01C.1 — Unit Economics view model

`apps/web/src/features/analytics/unit-economics-view.ts` is the reference. The
Rust presentation helpers in
`apps/web-rs/src/features/analytics/unit_economics_view.rs` reuse the generated
`UnitCalculation`, `UnitIssue` and `ProductUnitEconomics` results and the shared
`UnitModel` input DTO. No calculator formula is repeated in the frontend. Shared
input defaults replace the React `complete` helper; the seven new row kinds
preserve the original ID format and per-row defaults, including the Russian
default purchase/usage units, budget category and zero loss. Typed fields will
be updated directly by the Rust form, including each row's ID.

The browser formats Russian money and quantities with `Intl.NumberFormat`,
including two-decimal currency precision, up to two decimals for quantities,
locale grouping and negative zero. Markup uses the browser's numeric conversion
and the existing comma substitution. The calculation status, goal date and first
validation issue per input retain the existing view rules. CSV uses the original
row order, translation keys, BOM, quoted cells and CRLF, including JavaScript
number strings and empty values. The download uses a browser Blob and revokes
its object URL after the click.

## Verification

Native Rust tests exercise the shared defaults, every row kind and removal, goal
date formatting, first validation errors and issue wording. Native and WASM
Clippy passed. A browser WASM example compared against the actual React
TypeScript reference functions using a real isolated API response, including
numeric edge cases, markup strings, all seven row defaults and unique IDs, three
calculation states, exact CSV bytes (quotes, semicolon, fractional and large
numeric values, BOM and CRLF) and the Chromium downloaded file.

Reproduce the browser comparison by compiling the `unit_economics_view_probe`
example for `wasm32-unknown-unknown`, running
`wasm-bindgen --target web --out-name probe` into a temporary directory, serving
an `index.html` from that directory and running:

```sh
GURU_UNIT_VIEW_PROBE_ORIGIN=http://127.0.0.1:58209 \
GURU_UNIT_VIEW_API_ORIGIN=http://127.0.0.1:58206 \
pnpm --filter @guru/web test:rust-unit-economics-view
```

The probe requires an isolated, loopback API with registration enabled. It
creates a unique synthetic account, project, category and product, then compares
its response shape. The screen, typed form bindings, query/cache integration,
remaining Unit Economics subcomponents and visual pairing remain in the G01C
feature checklist.

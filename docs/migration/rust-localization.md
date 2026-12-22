# F04.2 — Russian localization adapter

The adapter in `apps/web-rs/src/i18n.rs` uses the pinned Rust `i18next` crate
(0.1.0), which accepts the existing `packages/content/locales/ru.json` directly.
One dictionary serves both frontends. The crate implements key resolution,
Russian cardinal forms, interpolation, nested `$t(...)` references, fallback
values and `returnObjects`. The Leptos-specific `leptos_i18n` library instead
requires compile-time translation identifiers and a format conversion for the
current arrays, dynamic keys and i18next plural groups. Using the compatible
Rust port keeps the same dictionary and existing lookup semantics.

Use `t(key)` for plain texts, `translate(key, Options { ... })` for interpolated
texts and counts, and `translate_value(key, Options { ... })` for dictionaries
or arrays. Options accept `count`, string `args`, and a JSON `default_value`.
Like the existing React setup (`escapeValue: false`), text is rendered as text
by Leptos. The adapter enables `returnEmptyString` to preserve the current empty
hints and placeholders. A library hook preserves the current message for object
keys without `returnObjects`. Non-finite counts require a small bridge because
JSON cannot represent them; the library resolves the `other` form and
interpolates the original count text. The library enables ordered JSON objects.
The typed API client boxes HTTP error bodies to keep `ApiError` compact under
that shared Cargo feature. The error accessors and wire envelope are unchanged.
Native and WASM Clippy and the three API wire tests passed with both modules.

The existing i18next namespace separator is `:`. Two current footer dictionary
keys contain this character and return the suffix (`cookie_policy` or
`seller_line`) in React. The library reproduces that current lookup behavior.

## Verification

The library-backed adapter passed its three native unit tests and the reference
comparison in a temporary crate. The real current i18next runtime generated
9,632 reference cases, covering all literal string keys, all dictionary arrays,
representative objects, every complete Russian plural-key group with
integer/fractional/negative cases, interpolation, nesting and missing defaults.
The adapter matched every expected result. The generator was re-run and the
corpus matched byte for byte. A temporary wasm-bindgen probe also exercised all
9,632 cases in Chromium using the same Rust adapter source, with zero
mismatches.

The adapter was then integrated into the F01 `guru-web` crate and verified with
five app unit tests, the exhaustive integration test, native and WASM Clippy
(`-D warnings`), WASM check and production-mode Trunk build. The release build
produced a valid version manifest and static WASM assets. As the F01 shell does
not call the adapter yet, its build does not measure the cost of the full
dictionary in translated feature routes.

Reproduce the integrated checks from the workspace:

```sh
export GURU_I18N_REFERENCE_CASES=/tmp/guru-i18n-cases.json
pnpm --filter @guru/web test:reference:i18n
cargo test --locked -p guru-web --lib
cargo test --locked -p guru-web --test i18n_reference -- --ignored --nocapture
cargo check --locked --target wasm32-unknown-unknown -p guru-web
```

The exhaustive test requires the generated corpus; the ordinary unit tests run
without Node or any generated duplicate dictionary. The integration step must
verify these commands in the actual F01 app crate before F04.2 is checked.

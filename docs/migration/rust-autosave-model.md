# F03.2a — Serializable autosave draft model

The React references are `apps/web/src/lib/autosave.ts` and
`apps/web/src/features/analytics/unit-economics-autosave.ts`. The pure state
machine lives at `apps/web-rs/src/forms/autosave.rs` and is generic over the
editable model and the transport error. It preserves the React calculator's
sessionStorage key and JSON draft fields (`id`, `version`, `model`, `delay`),
500 ms debounce, immediate save fallback on storage failure, and serial request
snapshots. Valid persisted versions are within JavaScript's safe integer range;
old drafts without a delay save immediately.

The caller persists each edit synchronously, schedules the current draft ID, and
starts a request only if the scheduled ID is still current and no other save or
error blocks it. A successful response removes the sent draft or updates the
newer draft's version while preserving its model. A returned `StorageUpdate`
must use a compare-and-set on the persisted draft ID, so a late response from a
previous component mount cannot remove a newer local draft. Cache updates use
`accepts_saved_version` to avoid overwriting newer server snapshots. A failed
request retains the draft; retry clears the request error. A conflict survives
subsequent edits until the user explicitly chooses a saved snapshot or retries,
preserving the original base version. The model has no browser dependency.

## Verification and remaining integration

Six focused native transition tests passed both in an isolated crate and in the
actual F01 Leptos app. Native/WASM Clippy with `-D warnings` and
`wasm32-unknown-unknown` check also passed. They cover reload recovery, serial
saves and latest-edit rebasing, concurrent-tab conflict preservation, retry,
stale timers/older mount storage identity, monotonic cache versions, failed
storage and legacy draft parsing.

F03.2b1 implements the WASM `BrowserDraftStorage` adapter in
`apps/web-rs/src/forms/browser_storage.rs`. The actual Chromium probe verified
reload, tab isolation, stale compare-and-set rejection, accepted version
rebasing, clearing, malformed JSON and denied storage access. Native and WASM
Clippy passed. To reproduce, compile the `draft_storage_probe` example for
`wasm32-unknown-unknown`, run `wasm-bindgen --target web --out-name probe` into
a temporary directory, serve that directory with an `index.html`, then run
`GURU_DRAFT_PROBE_ORIGIN=http://127.0.0.1:5197 pnpm --filter @guru/web test:rust-browser-drafts`.
F03.2b2 adds `UnitEconomicsAutosave` in
`apps/web-rs/src/forms/unit_economics_autosave.rs`. Leptos browser timeouts
schedule the current immutable draft ID, and the typed client sends the exact
`If-Match` version. A recovered draft schedules automatically. Closing the form
cancels the timer; an already-started request can reconcile its original storage
identity. The caller supplies a current-session predicate and separate callbacks
for successful mutations and choosing the conflict snapshot, so the query layer
can preserve its existing invalidation semantics.

The `unit_economics_autosave_probe` example runs the real controller against an
isolated API. Chromium verified an immediate reload before the debounce, serial
saves with a deliberately held real response, consecutive `If-Match` versions, a
concurrent-tab 409 preserving the original draft and the server snapshot, retry
after a transport failure, and cancellation of debounced saves when the mount
closes or its session becomes stale. To reproduce, compile the example for
`wasm32-unknown-unknown`, run `wasm-bindgen --target web --out-name probe` in a
temporary directory, serve it with an `index.html`, and run
`GURU_AUTOSAVE_PROBE_ORIGIN=http://127.0.0.1:58208 GURU_AUTOSAVE_API_ORIGIN=http://127.0.0.1:58206 pnpm --filter @guru/web test:rust-unit-economics-autosave`
against a loopback isolated API with registration enabled and the fixture origin
in CORS. The probe creates a unique synthetic account and fixture.

F03.2c connected these callbacks to the shared query cache, conflict draft
export and actual Unit Economics view, and the unmodified React autosave journey
passed against the Rust release build. See
[the calculator integration](rust-unit-economics-calculator.md).

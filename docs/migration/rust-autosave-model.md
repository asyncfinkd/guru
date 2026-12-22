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
F03.2b2 will integrate per-draft timers and the actual `If-Match` request with
the shared typed API client. F03.2c will connect query invalidation and conflict
draft export to the Unit Economics view and run the existing real-browser
autosave journey. The parent F03.2 remains unchecked until those integrations
are verified. No feature route or API behavior has been changed by the pure
model.

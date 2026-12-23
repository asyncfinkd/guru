# Shared serial product selection

The React `lib/product-selection.ts` mutation uses a project-wide serial scope.
The Rust app owns one `SelectionMutations` context. Every picker and navigator
uses it; a new choice is immediately visible even when an earlier request is
still in flight. Success seeds the corresponding typed selection cache, which
cancels older in-flight reads. Failure removes the failed pending choice; the
latest remaining choice or the last confirmed server value is displayed.
Changing the authenticated session clears pending selections and prevents queued
writes from the old session from starting.

## Verification

Native and WASM all-target Clippy passed. A real Chromium WASM probe against an
isolated API and PostgreSQL passed twice, including after integrating the
unversioned query write/read race fix. It creates a synthetic account, project,
category and four products. The test holds a successful PUT response, remounts
the picker, queues the next change, verifies server execution order and
optimistic state throughout, then simulates a failed transport and logout with a
queued mutation. No browser page errors occurred.

Run against a disposable local API with registration enabled, HTTP cookies and
`GURU_CORS_ORIGINS=http://127.0.0.1:58208`.

```sh
cargo build --locked -p guru-web --target wasm32-unknown-unknown --example selection_probe
mkdir -p /tmp/guru-selection-probe
wasm-bindgen --target web --out-name probe --out-dir /tmp/guru-selection-probe \
  target/wasm32-unknown-unknown/debug/examples/selection_probe.wasm
printf '<!doctype html><meta charset="utf-8">' > /tmp/guru-selection-probe/index.html
python3 -m http.server 58208 --bind 127.0.0.1 --directory /tmp/guru-selection-probe
```

In another terminal:

```sh
GURU_SELECTION_PROBE_ORIGIN=http://127.0.0.1:58208 \
GURU_SELECTION_API_ORIGIN=http://127.0.0.1:58206 \
  pnpm --filter @guru/web test:rust-product-selection
```

F05.2 continues with the actual shared picker, navigator actions and project
shell, including paired browser captures.

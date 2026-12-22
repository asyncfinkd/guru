# Navigator preferences in the Rust frontend

The project shell can use `features::navigator::NavigatorStore::for_project` to
share a reactive state between the navigator panel and sidebar. The Rust model
retains the existing `guru.navigator.v1:<projectId>` localStorage key and
camelCase JSON fields. Opening a form route checks the selected product against
the catalog; changing direction, goal or level resets only dependent form
fields. Route and quick-step keys preserve independent positions.

Constructing or rendering a store performs no writes. A user update refreshes
the last stored preference before applying its change, writes only a changed
state and emits the same `guru:navigator` event as the React store. Same-tab
consumers share a reactive signal; other tabs synchronize through storage
events. The last mounted store handle releases its event listeners. Malformed
records recover to defaults. If reads or writes are denied, preferences remain
usable in memory for the mounted view. API-derived progress and readiness are
never persisted.

The model and adapter are ready for F05.2 integration. The navigator panel,
sidebar route targets, catalog queries and visual acceptance still belong to the
shell/feature integration.

## Verification

Three native state-model tests and native/WASM all-target Clippy passed. The
browser parity test imports the **actual React navigator store and hook** from
the existing frontend and drives a compiled WASM probe of the new Leptos
signals. It compares all rendered state and parsed localStorage across two
consumers per project, separate projects and two tabs for each implementation.
Exercised form reset/validation, active route keys, remembered quick steps,
no-op writes, cross-tab reactive updates, reload, interchange of React/Rust
storage records, partial/malformed records and read/write denial in the Rust
adapter. All browser checks passed with zero page errors. The test is part of
the dedicated Rust web CI.

Run locally in three terminals, from the repository root.

```sh
cargo build --locked -p guru-web --target wasm32-unknown-unknown --example navigator_store_probe
mkdir -p /tmp/guru-navigator-probe
wasm-bindgen --target web --out-name probe --out-dir /tmp/guru-navigator-probe \
  target/wasm32-unknown-unknown/debug/examples/navigator_store_probe.wasm
printf '<!doctype html><meta charset="utf-8">' > /tmp/guru-navigator-probe/index.html
python3 -m http.server 58224 --bind 127.0.0.1 --directory /tmp/guru-navigator-probe
```

```sh
pnpm --filter @guru/web exec vite --host 127.0.0.1 --port 58223 --strictPort
```

```sh
pnpm --filter @guru/web test:rust-navigator-store
```

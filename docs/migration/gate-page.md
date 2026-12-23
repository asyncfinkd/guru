# F05.2b4 — Shared gate page UI

`apps/web-rs/src/features/gates` ports the parts that every gate page shares
(React `apps/web/src/features/gates`).

| React reference        | Rust                                  |
| ---------------------- | ------------------------------------- |
| page `<header>`        | `GateHeader` (`gate_header.rs`)       |
| `gate-exports.tsx`     | `GateExports` (`gate_exports.rs`)     |
| `export-format.ts`     | `export_format.rs`                    |
| `workflow-group.tsx`   | `WorkflowGroup` (`workflow_group.rs`) |
| `routes/gate-page.tsx` | `GateRoute` (`routes/mod.rs`)         |

## Using it in a gate page

```rust
use crate::features::gates::{GateHeader, WorkflowGroup};

view! {
    <div class="flex flex-col gap-10">
        <GateHeader gate project />
        // sections of the gate
        <WorkflowGroup title=t("gates.workflow.demand") scope="company"
            label_id="gate1-workflow-company-demand">…</WorkflowGroup>
    </div>
}
```

- `GateRoute` waits for `/api/gates`, like React's `GatePage`, and passes the
  `GateDefinition` and project id to the page. To add a gate, extend `gate_page`
  in `routes/mod.rs`.
- `GateHeader` is the header of Gates 0–4 and 6: «Ворота N», the title and the
  exports. Its optional child comes after the exports; Gate 0 passes its
  progress line or skeleton.
- Gate 5 has a different header (`gate5-page.tsx`) and uses `GateExports` on its
  own, below the overview. Until G05 it shows only the foundation marker.
- `label_id` replaces React's `useId` and must be unique on the page.
- Gates 2, 3, 4 and 6 show the real header above the foundation marker until
  their pages are ported.

## Export behaviour

- The file is saved with the server's exact bytes under the name from
  `Content-Disposition`, else `<gate>.json` or `guru-project-all.json`.
- A failed gate export shows the browser dialog with the server message or the
  generic text. The project export shows progress, result and error in the
  status panel and ignores clicks while one is running.
- Leaving the gate does not cancel an export; the file is still saved.
- `export_format.rs` rounds ties up like JavaScript `toFixed(1)`.

Known difference: Rust decodes a gate file with its typed contract before saving
it. React saves any successful response without reading it, so a file that broke
the API contract would be saved by React and reported as an error by Rust.

## Reproduction

The stack is the one of [project-shell.md](project-shell.md).

```sh
GURU_GATE_OUTPUT=/path/to/evidence \
GURU_REFERENCE_ORIGIN=http://127.0.0.1:5354 GURU_RUST_ORIGIN=http://127.0.0.1:5355 \
  pnpm --filter @guru/web test:rust-gate-page-pair
```

Each capture covers the full page width, including the shell, from the top of
the page to the bottom of the gate header; the blocks below belong to the gate
workstreams. Every state is captured once with `--disable-partial-raster` and
must be exact, without masks, tolerance or retries. The header's position, size,
accessibility tree and focused button must also be equal. For the progress and
result panels the script holds the response and sets the elapsed time to 2.08 s.

## Verified results (2026-12-23)

Production React build against the optimized Trunk build
`71fe7bd3ea82-my025aav-e92dcc46` on one isolated API:

- 36/36 exact pairs, light/dark × 1440/390: the header of Gates 0, 1, 2, 3, 4
  and 6, and the export progress, result and error panels.
- Identical behaviour: exact downloaded bytes and names for six gates and the
  project, fallback names, both dialogs, button titles and labels, one request
  while running, repeat download, close, four failure kinds (server message,
  aborted request, non-JSON error, non-JSON success) and leaving during an
  export.
- Regressions: shell 44/44, Gate 0 company section 92/92 (now without any
  alignment spacer, at React's own offset) and Unit Economics 28/28 exact; the
  Gate 0 company and offers/keywords journeys, the Unit Economics autosave and
  cache journeys and the foundation smoke passed.
- fmt, native and WASM Clippy with `-D warnings`; 55 unit tests passed; of the
  12 ignored ones 11 need a live API and one needs generated i18n reference
  cases.

Evidence: `guru-rust-baseline-evidence/F05.2/gate-page/` (`paired/manifest.json`
SHA-256 `8f264fb2be716d70b73b339d6426bbf5296d26722c007ab6962805842112f256`).

# Migration integration inventory

On 2026-12-26, the inventory was reconciled from the Stage 0 baseline
`0757f439681b` to `e1b043804be9` (PR #416).

- React source, unit tests and Russian translations are byte-identical across
  these revisions. The inventory still has 303 source files, 89 test files and
  8,751 translation leaves. The browser directory gained migration journeys,
  comparison tools and fixtures. The existing browser journeys
  `gate-journeys.mjs` and `unit-economics-autosave.mjs` are unchanged.
- Both revisions expose the same 386 OpenAPI operations over 330 paths. Each
  operation ID has a generated TypeScript client entry and a generated Rust
  method. There are 1,249 OpenAPI component schemas, of which 1,246 are in the
  Rust generator's operation closure. The generator reuses 10 domain types.
- OpenAPI adds `LegalDecision` to `LegalSummary` and documents the
  timezone-local Metrika hit timestamps as strings without an offset. Those wire
  shapes are reflected in the regenerated Rust and TypeScript contracts.
- PR #416 passed the contract, Rust, web and Rust web checks, including the
  release WASM, isolated API proxy and browser jobs. Feature screenshots and
  journeys are tracked in the individual migration evidence files.

## Reproduction

```sh
python3 docs/migration/frontend_inventory.py --previous 0757f439 --revision e1b04380
python3 crates/contracts/generate.py --check
```

The inventory includes the `.xls` and `.xlsx` browser fixtures and compares
committed file contents byte for byte. It shows a dash in the line-count column
for files with binary contents. The same script still reproduces the
[archived Stage 0 inventory](react-inventory.md) exactly.

## Remaining integration checks

Repeat the inventory at the integrated release candidate. Gate 3 ads and launch,
Gate 4 evaluation, Gate 5 decisions, and the final Gate 6 section still have
open slices. Re-run the cross-gate Unit Economics journey once it can open the
actual `command-inputs` target in Gate 5 and the finance target inside the
active Gate 4 tool card. Check the remaining Navigator destinations when their
owning blocks land.

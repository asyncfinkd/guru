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

## Integrated source check

Reconciliation from `0757f439681b` through the integrated Gate 4 candidate
`a54b5b697c4d` found 303 React source files, 89 React unit test files, and 8,751
translation leaves. The only React source change is the two-line Blog disclosure
anchor in `site-audit-blog.tsx` from PR #432. The two original browser journeys
remain byte-identical. The OpenAPI inventory still has 386 operations over 330
paths, with the same contract-generation coverage as PR #416.

```sh
python3 docs/migration/frontend_inventory.py --previous 0757f439 --revision a54b5b69
python3 crates/contracts/generate.py --check
```

## Application checks

- The integrated Gate 4 browser journey reaches both finance scopes, opens the
  actual Search XLSX chooser and reaches the matching confirmed ledger. Gate 6
  navigation opens the confirmed efficiency view and reads its recorded refund.
  Gate 5 awareness and Aladdin destinations are covered separately.
  [Navigator evidence](navigator.md)
- The role and session run used the same fixtures through the production-mode
  React reference and integrated Leptos artifact
  `007fe36fd51c-my49gvbn-efc0575a`. The project mutation journey passed,
  including version conflicts, archive and restore, nonmember 404 responses and
  logout. Both frontends passed cross-organization reads and versioned writes
  with a disposable administrator. The successful run used a fresh database.
  Both browser runs in the previous accumulated fixture, which contained 18,148
  projects, exceeded the projects list selector waits.
  [Role fixture instructions](rust-projects.md)
- Firefox 162.0 and WebKit 27.2 opened all gates on the same Leptos artifact.
  Both read the populated product Search ledger and its finance totals of 1,400
  RUB received and 100 RUB refunded, with zero project writes in the browser.
  [Standalone artifact](https://github.com/asyncfinkd/guru/actions/runs/51932904484)

The release candidate still needs the consolidated interaction and visual
regressions, release performance measurements, and staged activation and
rollback evidence.

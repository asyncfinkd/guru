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

- The cross-gate Unit Economics journey imports and saves a product model in
  Gate 1. Both frontends show the same 1,569.50 RUB allowed CPA in the real Gate
  5 forecast command. The real Gate 4 finance report shows 1,400 RUB received
  and 100 RUB refunded, and its lead ledger shows 1,569.50 RUB CPA and 784.75
  RUB CPL for the confirmed cohort. The test uses the forecast and finance links
  and asserts that their actual destinations receive focus. Run
  `pnpm --filter @guru/web test:rust-gate1-economics-journey` with the same
  isolated API and both frontend origins.
- Private nginx staging published the integrated candidate
  `0730b1ad5e0c-51937369291-1` over the Gate 5 build
  `6d5b21db189a-my49sdpw-77f86384` while a login request was held. The open tab
  sent one login request, applied the new WASM and kept its session. The version
  guard matched eight visual and browser-state pairs. Rust and React rollback
  preserved prior assets, session, product selection and deep link. HTML and
  version manifests used no-store. Current and previous JS, CSS and WASM were
  byte-identical through gzip, with correct MIME and immutable headers. An
  unknown asset returned 404. All 11 release lifecycle tests passed on the
  candidate source.
  [Candidate artifact](https://github.com/asyncfinkd/guru/actions/runs/51937369291)

## Release candidate verification

PR #439 merged into `main` as `232eabad9fd67a4fb0de1770743b7d1b34df1581`. The
tested pull request merge ref and this squash commit share Git tree
`f9b843533bd51dc1b6eef5528c771fb574645055`. The contract generator confirmed 386
implemented operations, 1,246 generated model schemas and 10 shared domain
types. CI passed native Rust, web, contract, WebAssembly and browser jobs, plus
Cargo Deny, Gitleaks, Squawk, Knip and React Doctor.
[Candidate checks](https://github.com/asyncfinkd/guru/pull/439/checks)

The retained standalone build `0730b1ad5e0c-51937369291-1` passed the foundation
routes and themes, the confirmed Navigator destinations, the Gate 6 efficiency
journey, and the exact Search and confirmed finance journeys in Gate 4. The
saved Unit Economics journey above also passed on this artifact. Gate 4 matched
24 Search report and 28 business/finance screenshot and browser-state pairs.
Gate 5 matched 20 full-page pairs. Firefox 162.0 and WebKit 27.2 opened all
gates on the same build and read the seeded Gate 4 and Gate 5 finance views with
zero browser exceptions or project writes.
[Standalone artifact](https://github.com/asyncfinkd/guru/actions/runs/51937369291)

The Gate 1 full-page company disclosure exposed a missing uploaded photo on the
standalone preview. The paired test now serves image GETs for the synthetic API
host from the authenticated loopback fixture. The original image URL, response
bytes, and generated WASM are preserved. The company disclosure, product
disclosure, and product card cases each matched every RGBA pixel and the browser
state when repeated at 1440 × 900 in light mode.

The seven-gate browser journey passed 25 company and product scope and reload
checks, plus four history checks. Gate 6 matched all 196 unmasked full-page
pixel pairs across both themes and viewport widths. One baseline read-error case
had a transient browser-state mismatch after the identical capture. The same
case matched on an isolated rerun with identical PNG hashes.

## First automatic production release

The `main` push for PR #439 published `232eabad9fd6-51940111711-1` after all
three Rust web lanes passed. The public JS, CSS and WASM matched the tested
artifact checksums. The production nginx site now includes the checked-in Rust
snippet. The public app and manifest use `no-store`, and fingerprinted WASM
returns `application/wasm` and immutable caching. Chromium verified three public
routes and four theme states. Firefox and WebKit verified login, registration
and the protected-route redirect at both widths. The production API readiness
check returned `ok`.
[Deployment](https://github.com/asyncfinkd/guru/actions/runs/51940111711)

The remaining interaction and visual results, release performance measurements,
and production acceptance are tracked in Stage 4 and Stage 5 of
[PLAN.MD](../../PLAN.MD).

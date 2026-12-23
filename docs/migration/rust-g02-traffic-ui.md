# Gate 2 in Leptos (G02)

G02 ports Gate 2 «Готовность к трафику» from `apps/web/src/features/traffic` to
`apps/web-rs/src/features/traffic`. The typed operations and shared queries are
in [rust-g02-traffic-contracts.md](rust-g02-traffic-contracts.md); the slices
are in PLAN.MD.

| React reference                                       | Rust module               |
| ----------------------------------------------------- | ------------------------- |
| `gate2-page.tsx` page and groups                      | `page.rs`                 |
| `gate2-page.tsx` `ServiceBlock` and its steps         | `service.rs`              |
| `traffic-view.ts`, `retired-cards-model.ts`           | `view.rs`                 |
| `traffic-ui.tsx`, `related-settings`, `retired-cards` | `ui.rs`                   |
| `markdown.ts`, `markdown-guide.tsx`                   | `markdown.rs`, `guide.rs` |
| `direct-passport-evidence.tsx`                        | `guide.rs`                |

## Behavior (G02a)

- Every mark answers the whole checklist, which replaces the shared query. A
  checkbox or button changes only with that answer; until then the marks of the
  service are disabled. A failed mark shows its error until the next one.
- The first step that is neither ready nor «Не требуется» opens its guide. A
  choice made by hand wins and is remembered.
- A Markdown guide is read once, when it is first shown.
- «Готово» of a reviewed step stays disabled while the values or steps it needs
  are missing; a saved mark can always be removed.
- A service that Gate 0 marks as «Не требуется» is not shown.
- A route fragment opens its block. Only the Yandex group is opened for it, as
  in React; a block of another closed group stays closed.

## Not ported yet

Comments in the code mark the places. Until then the page has no «Изменить», no
step fields or values, no domain, legal and Webmaster blocks, no company pages
for Direct and no product services under the product picker.

## Verification

`pnpm --filter @guru/web test:rust-g02-traffic-journey` and
`test:rust-g02-traffic-pair` compare the React reference
(`GURU_REFERENCE_ORIGIN`) with the Rust build (`GURU_RUST_ORIGIN`) on one local
API. Optimized build `83c157e29f2d-my0kr5qt-7994a520`:

- Pairs: 72/72 exact (18 states × light/dark × 1440/390), no masks or tolerance
  (`manifest.json` SHA-256
  `167e44754d2cb3e4a4f783f740bf59f27bd758b0b4d54ed979c59e2ac80d086f`). The
  unported React blocks listed in `e2e/rust-g02-fixture.mjs` are hidden with
  `display: none`. The Metrika and VK services are compared closed: their steps
  hold unported fields and get their pairs with G02b and G02e. No product is
  selected.
- The three Direct proof states with a provider result use the same prepared
  `direct_passport` on both sides.
- The journey is identical: marks of every kind, a mark in flight, a failed mark
  and its retry, guides read once, guide links, remembered blocks, fragments,
  leaving the gate with a mark in flight, and the navigator links to three
  company services and one step of each.
- The gate header pairs (36/36) and the foundation smoke pass on the same build.
- Native tests cover the view rules and the Markdown parser. Its output was also
  equal to the TypeScript parser's for the 54 guides in `crates/domain/content`
  and 4,000 random documents (a one-off comparison, not kept as a test).
- WASM: 9,565,000 bytes, 3,072,179 with gzip.

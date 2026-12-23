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

@@V@@

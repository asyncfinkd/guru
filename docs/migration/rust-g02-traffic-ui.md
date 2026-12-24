# Gate 2 in Leptos (G02)

G02 ports Gate 2 «Готовность к трафику» from `apps/web/src/features/traffic` to
`apps/web-rs/src/features/traffic`. The typed operations and shared queries are
in [rust-g02-traffic-contracts.md](rust-g02-traffic-contracts.md); the slices
are in PLAN.MD.

| React reference                                       | Rust module                             |
| ----------------------------------------------------- | --------------------------------------- |
| `gate2-page.tsx` page and groups                      | `page.rs`                               |
| `gate2-page.tsx` `ServiceBlock` and its steps         | `service.rs`                            |
| `traffic-view.ts`, `retired-cards-model.ts`           | `view.rs`                               |
| `traffic-ui.tsx`, `related-settings`, `retired-cards` | `ui.rs`                                 |
| `markdown.ts`, `markdown-guide.tsx`                   | `markdown.rs`, `guide.rs`               |
| `direct-passport-evidence.tsx`                        | `guide.rs`                              |
| `step-editor.tsx`, `step-editor-view.ts`              | `step_editor.rs`, `step_editor_view.rs` |
| `vk-field.tsx`                                        | `vk_field.rs`                           |
| `useMutation` of the checklist                        | `save.rs`                               |
| `domain-block.tsx`, `domain-view.ts`                  | `domain.rs`, `domain_view.rs`           |
| `legal-block.tsx`, `legal-view.ts`                    | `legal.rs`, `legal_view.rs`             |
| `published-content.tsx`                               | `published_content.rs`                  |
| `webmaster-block.tsx`, `webmaster-view.ts`            | `webmaster.rs`, `webmaster_view.rs`     |
| `webmaster-company-recrawl.tsx`                       | `recrawl.rs`                            |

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
- A block remembered as open builds its body once. The shared `LazyDetails` and the
  guide used to build it again on the first `toggle`, and a link to a block inside
  a remembered group then neither opened it nor scrolled to it. The G02a journey
  checks both; on the build without the fix it fails.

## Behavior (G02b)

- `save.rs` is one React mutation: the answer always reaches the shared query,
  even after the block is gone; the pending state, the error and what follows a
  save belong to the latest call of a mounted block.
- One step form is open on the page. It belongs to the page, not to the editor:
  «Готово» of the service hides it and «Изменить» shows it again with the saved
  texts. A save that ends after the editor is closed does not close the form.
- «+ Добавить шаг» pressed again in the same group keeps the typed text.
- Every saved change reads the sidebar progress again (`save.rs`), as React's
  `MutationCache` does. G02a and G02b did not do it before G02c.
- A field that is removed while it has the focus also gets `blur`.
  `forms/blur.rs::on_leave` drops that text, as React does; `on:blur` of a field
  which saves uses it.
- A step's own fields are saved on blur when changed. As in React, a refused
  value stays in the field without an error.
- The VK values show the saved value until the answer, then the new one, and are
  disabled meanwhile. A refused value is dropped with an error.

## Behavior (G02c)

- «Детали проверки» and the history print the check as `JSON.stringify` does.
  React shows the keys in the order of the API answer; the generated types sort
  them, so `domain_view.rs` writes them in the order of
  `guru_domain::site_check::Observation`. A new field there has to be added too.
- The chips of the scope follow the saved scope. A refused change stays shown
  next to its error, as in React, until the saved scope changes.
- All steps of the legal block share one remembered state for «Как сделать» and
  one for «Подробности»: opening one opens them all. This is React's behavior.
- «ИИ» stays disabled: the review does not exist yet.
- «Сверка страницы» is read when it is opened and again on every return. It is
  the first user of `LazyDetails` with `anchor`: the address hash opens the
  block on mount. The Gate 1 site audit (G01B) needs the same. The component
  takes a product too; the product page itself comes with G02f.
- A query with a zero stale time is read on every mount and focus, but not after
  its own answer or a save. leptos-fetch refetches in both cases, so
  `queries/cache.rs` invalidates such a query itself.
- Its links open blocks of the Gate 1 site audit, which is not ported yet
  (G01B); until then they only open the gate.

## Behavior (G02d)

- «Проверить Вебмастер» and the «Проверить» buttons of the steps block each
  other; the marks and «Проверить подключение» are independent.
- «Проверить подключение» and the recrawl stay pending until the page has been
  read again, as React's `onSettled`, also after a refused request.
- The recrawl sends its batches one after another. A refused batch gives each of
  its pages the error and the next one is still sent. While a run lasts, its own
  answers win over the saved statuses, afterwards the saved ones do.
- Another connected account or site starts the selection and the answers anew.
- The details of all steps share one remembered state, as in React.
- `metrikaAuditFact` of `webmaster-view.ts` belongs to a Metrika step (G02e).

## Not ported yet

Comments in the code mark the places. Until then the page has no Metrika values,
goals or page goals, no company pages for Direct and no product services under
the product picker.

## Verification (G02a)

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

## Verification (G02b)

`pnpm --filter @guru/web test:rust-g02b-editor-journey` and
`test:rust-g02b-editor-pair`, optimized build `a24a9add52f7-my0pbwc1-6e0d6f61`:

- Pairs: 64/64 exact (16 states × light/dark × 1440/390): the editor of plain
  and grouped services, both forms, deleting, a failed and a pending save, saved
  layouts with their fields, and both VK services open with and without values.
  The `deleted` state keeps its message past the 6 seconds on both sides.
- The 72 G02a pairs are exact again, now with «Изменить» and the VK fields
  visible. Metrika is still compared closed (G02e).
- Both journeys are identical. The G02b journey covers the behavior above,
  refused and held saves, «Отменить» and the end of its 6 seconds, and the focus
  of a form and of the delete question without an animation frame.
- WASM: 9,741,302 bytes, 3,134,802 with gzip.

## Verification (G02c)

`pnpm --filter @guru/web test:rust-g02c-site-journey` and
`test:rust-g02c-site-pair`, optimized build `1b5aa20b9651-my0txmpw-4ee54e76`:

- Pairs: 76/76 exact (19 states × light/dark × 1440/390) of «Домен и HTTPS»,
  «Юридическая защита» and the published content of the company. The answers of
  the network checks are prepared, the marks are real.
- The 72 G02a and the 64 G02b pairs and the 36 header pairs are exact again.
- The three journeys are identical. The G02c journey counts the reads of the
  published content and of the sidebar; the G02b journey now also removes a
  field with half-typed text.
- WASM: 11,189,980 bytes, 3,594,144 with gzip.

## Verification (G02d)

`pnpm --filter @guru/web test:rust-g02d-webmaster-journey` and
`test:rust-g02d-webmaster-pair`, optimized build
`914db0166ba5-my11jfw6-a6cff4d1`:

- Pairs: 76/76 exact (19 states × light/dark × 1440/390) of «Яндекс Вебмастер ·
  Компания». The answers of the crawl and of the Webmaster API are prepared, the
  marks are real.
- The G02d journey is identical, also with the first read after a page load: it
  keeps the selection and the answers of the recrawl. The G02a, G02b and G02c
  journeys are identical again and the foundation smoke passes.
- WASM: 11,467,625 bytes, 3,687,047 with gzip.

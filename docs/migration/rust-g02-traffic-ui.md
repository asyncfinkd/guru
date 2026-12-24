# Gate 2 in Leptos (G02)

G02 ports Gate 2 «Готовность к трафику» from `apps/web/src/features/traffic` to
`apps/web-rs/src/features/traffic`. The typed operations and shared queries are
in [rust-g02-traffic-contracts.md](rust-g02-traffic-contracts.md); the slices
are in PLAN.MD.

| React reference                                                             | Rust module                             |
| --------------------------------------------------------------------------- | --------------------------------------- |
| `gate2-page.tsx` page and groups                                            | `page.rs`                               |
| `gate2-page.tsx` `ServiceBlock` and its steps                               | `service.rs`                            |
| `traffic-view.ts`, `retired-cards-model.ts`                                 | `view.rs`                               |
| `traffic-ui.tsx`, `related-settings`, `retired-cards`                       | `ui.rs`                                 |
| `markdown.ts`, `markdown-guide.tsx`                                         | `markdown.rs`, `guide.rs`               |
| `direct-passport-evidence.tsx`                                              | `guide.rs`                              |
| `step-editor.tsx`, `step-editor-view.ts`                                    | `step_editor.rs`, `step_editor_view.rs` |
| `vk-field.tsx`                                                              | `vk_field.rs`                           |
| `useMutation` of the checklist                                              | `save.rs`                               |
| `domain-block.tsx`, `domain-view.ts`                                        | `domain.rs`, `domain_view.rs`           |
| `legal-block.tsx`, `legal-view.ts`                                          | `legal.rs`, `legal_view.rs`             |
| `published-content.tsx`                                                     | `published_content.rs`                  |
| `webmaster-block.tsx`, `webmaster-view.ts`                                  | `webmaster.rs`, `webmaster_view.rs`     |
| `webmaster-company-recrawl.tsx`                                             | `recrawl.rs`                            |
| `metrika-field.tsx`, `metrika-control-view.tsx`, `metrika-primary-goal.tsx` | `metrika.rs`                            |
| `metrika-page-goals.tsx`                                                    | `page_goals.rs`, `page_goals_view.rs`   |
| `company-page-traffic.tsx` (`CompanyPageTraffic`)                           | `page_traffic.rs`                       |
| `product-direct-tracking.tsx`, `product-utm.tsx`                            | `direct_tracking.rs`, `utm.rs`          |
| `product-services.tsx`                                                      | `product.rs`, `product_outcome.rs`      |
| `product-yandex.tsx` group, services and reviews                            | `product_yandex.rs`                     |
| `product-yandex.tsx` `Sources`                                              | `product_yandex_sources.rs`             |
| `product-yandex.tsx` `ProductGoal`, `product-metrika-goal-details.tsx`      | `product_goal.rs`                       |
| `ecommerce-evidence.tsx` (`EcommerceItemConfirmation`)                      | `ecommerce.rs`                          |
| `rsya-goal-step.ts`                                                         | `rsya_goal.rs`                          |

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
- A block remembered as open builds its body once. The shared `LazyDetails` and
  the guide used to build it again on the first `toggle`, and a link to a block
  inside a remembered group then neither opened it nor scrolled to it. The G02a
  journey checks both; on the build without the fix it fails.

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

## Behavior (G02e)

- A step's value is saved on its own: the counter on blur, the others on choice.
  Until the answer the field shows the saved value.
- A new counter and any change of the primary goal read the company page checks
  again; the primary goal also reads the passport metrics again.
- The control view hides its result during every read and belongs to one
  counter.
- The goals of the counter are read on «Выбрать цель из Метрики», or at once
  when a goal is saved: only the bound counter tells a goal of another one.
- The page goals are checked and created one after another. Creating, testing
  and their failures stay pending until the list has been read again.
- `#g2-company-page-traffic/<page>` opens the company pages at that page. A
  choice holds until the address changes.
- The Direct settings are read by the button only, and again by each click.
- A primary goal without a state is sent as `null`; React omits the field. The
  API reads both alike.

## Behavior (G02f)

- The chosen product opens its own services. Another product starts them anew:
  nothing typed or refused for the first one stays.
- A mark, the route, the result and the VK event save apart and keep their
  errors apart; any of them blocks the whole service.
- A landing step proved by another block has no mark but a link that opens it.
- The proof of Metrika belongs to its binding: a new one clears what was
  confirmed. The result is sent with `metrika: null` where React omits the
  field; the API reads both alike.
- The published content of the product is `published_content.rs` of G02c.

## Behavior (G02g)

- The product is read again every 2.5 s while Webmaster updates the index state,
  but not in a hidden tab.
- A review, the fields, the Webmaster check, the URL check and the recrawl save
  apart. Any of them blocks the reviews; the fields wait only for the fields,
  the URL check and the recrawl. The recrawl shows its error in place, for the
  URL it was sent for.
- The goal list is the shared query of the company goal. «Повторить» and
  «Обновить список» read it again.
- The comparison with Direct belongs to the shown URL, counter, goal and
  account. Leaving these values drops it, also when they come back
  (`gcTime: 0`).
- The Ecommerce form keeps its text and period after a check. Changing either
  drops the found IDs. The unused optional fields are sent as `null`; React
  omits them, the API reads both alike.
- `#g2-rsya-product-goal` waits for the goal picker, puts the goal step at the
  top and corrects later shifts until the user scrolls, clicks or types.

## Known difference: the order after a save

React's global `MutationCache` waits for the sidebar read before a mutation
shows its answer and ends its pending state. The Rust saves that call
`mutation_succeeded` show the answer at once and read the sidebar beside it;
that is shared code, also outside Gate 2. The journeys compare the page after
all requests have ended, so they do not show the difference.

## Not ported yet

`CompanyLaunchPageTraffic` belongs to Gate 3, `EcommerceEvidence` with its
report to Gates 4 and 5.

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

## Verification (G02e)

`pnpm --filter @guru/web test:rust-g02e-metrika-journey` and
`test:rust-g02e-metrika-pair`, optimized build `d819507cbc94-my175jwl-05029ac3`:

- Pairs: 128/128 exact (32 states × light/dark × 1440/390) of «Яндекс Метрика ·
  Компания» and the company pages. The answers of Metrika and Direct are
  prepared.
- The G02e journey is identical, also for a link to a company page inside the
  remembered Yandex group and for the single read after the page goals are
  created. The G02a to G02d journeys are identical again and the foundation
  smoke passes.
- The pairs of G02a (72), G02b (64), G02c (76), G02d (76) and the gate header
  (36) are exact again.
- WASM: 11,907,221 bytes, 3,814,343 with gzip.

## Verification (G02f)

`pnpm --filter @guru/web test:rust-g02f-product-journey` and
`test:rust-g02f-product-pair`, optimized build `c49d8d66fbe8-my19oz8m-fe4b3979`:

- Pairs: 80/80 exact (20 states × light/dark × 1440/390) of the product section.
- The G02f journey is identical. It leaves out the read of the Metrika goals:
  the product Yandex group makes it, and G02g counts it again. The G02a to G02e
  journeys are identical again.
- WASM: 12,109,335 bytes, 3,879,229 with gzip.

## Verification (G02g)

`pnpm --filter @guru/web test:rust-g02g-yandex-journey` and
`test:rust-g02g-yandex-pair`, optimized build `9862ca37d791-my1gnzoj-c79363ad`:

- Pairs: 72/72 exact (18 states × light/dark × 1440/390) of «Яндекс ·
  Продукт/Услуга». The answers of Metrika, Webmaster and Direct are prepared.
- The G02g journey is identical, also in the interval between two reads while
  the index is being checked. It leaves out when the first of these reads
  starts: see the order after a save above.
- WASM: 13,309,236 bytes, 4,282,371 with gzip.

# Gate 1 site audit in Leptos (G01B)

The React site audit has about 11,000 lines, so G01B is split into G01Ba–G01Bg
(see `PLAN.MD`). All its operations are typed by F02.2f
([audit contracts](rust-g01-site-audit-contracts.md),
[page contracts](rust-g01-site-pages-contracts.md)); G01Bb also needs the shared
spreadsheet reader.

## G01Ba: the block, the shared parts and «Главная»

The code is in `apps/web-rs/src/features/analytics/site_audit`.

| React reference                                              | Rust       |
| ------------------------------------------------------------ | ---------- |
| `site-audit-view.ts`, `isCtaKey`, `site-audit-text.ts` rules | `view.rs`  |
| `AuditBlock` of `gate1-page.tsx`, `SiteAuditBlock`           | `block.rs` |
| `useSiteAudit`, `SiteAuditContext`                           | `state.rs` |
| `PageTop`, `SectionFrame`, `Decisions`, `Group`, `AuditPill` | `parts.rs` |
| `TildaDialog`                                                | `tilda.rs` |
| `Image`, `uploadSiteImage`                                   | `image.rs` |
| `CtaPicker`                                                  | `cta.rs`   |
| `Text`, `LocField`, `SiteInput`, `SiteText`, `SiteCtaField`  | `text.rs`  |
| `site-audit-company.tsx`, `SiteFrame`                        | `site.rs`  |
| `HomeCard` and its sections                                  | `home.rs`  |

### Behavior

- Every write goes through one queue and answers with the whole block.
  `ApiQueries::site_audit_saved` stores it and refreshes the rest of the
  project. The queue (`SerialQueue`) also takes work after the page has gone: an
  upload or the 0.8 second pause of the Tilda dialog may end then.
- Fields use the shared `on_leave` (`forms/blur.rs`), so text in a field that is
  replaced or removed is not saved, as in React. A category card that
  `KeyedRows` moves stays connected; the shared guard also ignores that blur.
- `SiteInput` starts again when its saved value changes, as React's `key`;
  `DraftText` keeps the newer text while an older save is confirmed, as
  `useSiteAuditText`.
- `#site-audit` and hashes inside it open the block (`LazyDetails` with
  `anchor`, from G02c). The hash now comes from the router: for a link inside
  the application `window.location` changes only after its page is rendered.
- `KeyedRows::row` now serves any element.

### React behavior kept as it is

- A text typed into a field whose saved value changes in another window is lost
  in the texts typed in place; a page setting (`Text`) keeps it.

### Verification of G01Ba

2026-12-24, Chromium 160.0.8195.19, one disposable API and PostgreSQL, the
production React build and the optimized Trunk build of `c3206e23`.

- `GURU_G00_OUTPUT=<dir> pnpm --filter @guru/web test:rust-g01ba-home-pair`:
  80/80 exact pairs (light/dark × 1440/390, 20 states) with equal texts, values,
  opened blocks and disabled buttons. Decoded RGBA, no masks or tolerance.
  Complete Gate 1 pages without a product are compared; the React blocks which
  are not ported yet are hidden.
- `pnpm --filter @guru/web test:rust-g01ba-home-journey`: identical observations
  of the block, the Tilda dialog, the focus and the requests after 74 steps with
  43 writes, in two runs.
- The position after a scroll to `#site-audit` is compared only within 100 px:
  the blocks above still load, and React itself stopped 84 px above to 14 px
  below the top. The scroll calls are the same in both.
- The navigator target of «Главная» was checked with its sidebar link, which
  uses the same target. The navigator panel cannot show this step before the
  earlier ones are ready.
- Not verified: a link inside the application to `#site-audit-…`; its first
  source is the forecast page (G05).

## G01Bb: «Семантика страницы»

`PageSemanticsSection` and `ImportDialog` of `site-audit-semantics.tsx` are in
`semantics.rs`; every page card mounts it with its own page key. Picking the
queries of a product comes with the first page that offers it (G01Bf).

- A typed query is saved 0.8 seconds after the last key, or on blur. The editor
  keeps the newest text while an older save is confirmed, and takes other saved
  queries only when nothing is being typed.
- The import uses the shared spreadsheet reader through `read_table`, which
  G01Aa's company demand import now shares.
- The new row gets the focus in the next animation frame, so checks wait for it.

### Verification of G01Bb

2026-12-24, Chromium, one disposable API and PostgreSQL, the production React
build and the optimized Trunk build of `fe51846b`.

- `test:rust-g01bb-semantics-pair`: 36/36 exact pairs (light/dark × 1440/390, 9
  states), without masks or tolerance.
- `test:rust-g01bb-semantics-journey`: identical observations after 29 steps
  with 17 writes.
- Regressions: G01Ba 80/80 pairs and its journey, company demand (shares
  `read_table`) 60/60 pairs and its journey, gate page 36/36 pairs, foundation
  smoke.

## G01Bc: «Каталог (хаб)», «Категории» and «Страница блога»

| React reference                                           | Rust                                    |
| --------------------------------------------------------- | --------------------------------------- |
| `site-audit-hub.tsx`                                      | `hub.rs`                                |
| `site-audit-categories.tsx`                               | `categories.rs`, `category_products.rs` |
| `site-audit-blog.tsx`                                     | `blog.rs`                               |
| `LinkItem`, `PagePicker`, `PaginationPreview`             | `links.rs`                              |
| `pagination`                                              | `view.rs`                               |
| `SiteSettings`, `SiteSetting` of `site-audit-company.tsx` | `site.rs`                               |

- `AuditCardFrame` is the frame of every page card (status, content, decisions)
  and `PageTexts` its texts by key; «Главная» uses them too. `CategoryGrid` is
  shared by «Главная», where a category can be moved, and the hub.
- Every text of the hub has the id `catalog-hub-field-<key>`: the navigator
  targets of G01Bg open them.
- The settings of all product cards share one remembered preference, as in
  React.

These look like defects of the reference and are reproduced on purpose:

- «Использование страницы в проекте» of a category page cannot be changed. React
  reads the choice inside the queued save, after the controlled select has got
  its saved value back, and so sends the saved value again. The same select of
  the hub and the blog works.
- On a page 360 to 430 px wide the usage select covers the button «›», which
  opens a category page: it can only be pressed with the keyboard there.

### Verification of G01Bc

2026-12-24, Chromium, one disposable API and PostgreSQL, the production React
build and the optimized Trunk build of `3f9c5747`.

- `test:rust-g01bc-pages-pair`: 60/60 exact pairs (light/dark × 1440/390, 15
  states), without masks or tolerance.
- `test:rust-g01bc-pages-journey`: identical observations after 79 steps with 52
  writes.
- Regressions: G01Ba 80/80 pairs and G01Bb 36/36 pairs, and both journeys.
- The target audience (G01Ad) was merged after this build, so these pairs were
  taken without it in both applications.

## G01Bd: document pages, delivery, header and landing

| React reference                                        | Rust          |
| ------------------------------------------------------ | ------------- |
| `site-audit-generic.tsx`                               | `generic.rs`  |
| `Flagged`, `FlagSelect`, `ElementGrid`, `ElementField` | `elements.rs` |
| `site-audit-delivery.tsx`                              | `delivery.rs` |
| `site-audit-header.tsx`                                | `header.rs`   |
| `site-audit-landing.tsx`                               | `landing.rs`  |

- `GenericPageCard` draws «О нас», «Контакты», the four legal cards, «Согласие»,
  «Thank you page» and «404» from the page the API returns, in its order.
- `CardDetails` is the fold of a card without the decisions; `AuditCardFrame`
  adds them. `LazyDetails` takes an empty anchor for a card without one.
- The link to the decisions inside «Доставка / гарантии» is the browser's own
  jump within the page: the router does not handle it.

### Verification of G01Bd

2026-12-24, Chromium, one disposable API and PostgreSQL, the production React
build and the optimized Trunk build of `d846c15b`. The branch differs from that
build only by the typed Gate 3 operations of #393 and the Clippy fixes of #396.

- `test:rust-g01bd-cards-pair`: 84/84 exact pairs (light/dark × 1440/390, 21
  states), without masks or tolerance. The target audience (G01Ad) is on these
  pages, closed; the cookie banner and the footer (G01Be) are hidden in both
  applications.
- `test:rust-g01bd-cards-journey`: identical observations after 62 steps with 40
  writes.
- Regressions: G01Ba 80/80, G01Bb 36/36 and G01Bc 60/60 pairs, and the three
  journeys. The G01Bc pairs now have the target audience on the page.
- WASM and native Clippy and the unit tests pass on the same commit.

## G01Be: cookie banner and footer

| React reference                             | Rust               |
| ------------------------------------------- | ------------------ |
| `site-audit-cookie.tsx`                     | `cookie.rs`        |
| `T972Editor` and `Preview` of the same file | `cookie_widget.rs` |
| `site-audit-footer.tsx`                     | `footer.rs`        |

- With these two every company card of the audit is in Leptos.
- The preview of the banner changes nothing: its choices are not saved.
- How the last copying went is a state of the whole banner card, as in React:
  the notice stays when the card changes from the widget to the plain layout.

### Verification of G01Be

2026-12-24, Chromium, one disposable API and PostgreSQL, the production React
build and the optimized Trunk build of `982b36e7`. That is the branch of G01Bf,
which contains G01Be; #392, #394 and #397 were merged after this build.

- `test:rust-g01be-banner-pair`: 52/52 exact pairs (light/dark × 1440/390, 13
  states), without masks or tolerance.
- `test:rust-g01be-banner-journey`: identical observations after 43 steps with
  20 writes. On the build before, it found that the copy notice was lost.
- WASM and native Clippy and the unit tests pass on the same commit.

## G01Bf: «Страница услуги» and the queries of a product

| React reference                                          | Rust               |
| -------------------------------------------------------- | ------------------ |
| `site-audit-service.tsx`                                 | `service.rs`       |
| `site-audit-service-site.tsx`                            | `service_site.rs`  |
| `site-audit-service-media.tsx`                           | `service_media.rs` |
| `LinkNote`, `SourcePicker` of `site-audit-semantics.tsx` | `sources.rs`       |

- A photo change that was refused stays on the screen with «Повторить
  сохранение»; the API refuses a change made from an older state.
- Cards with photos keep their text and photos together when the list text
  changes elsewhere.

### Verification of G01Bf

2026-12-24, Chromium, one disposable API and PostgreSQL, the production React
build and the optimized Trunk build of `982b36e7`; #392, #394 and #397 were
merged after this build.

- `test:rust-g01bf-service-pair`: 48/48 exact pairs (light/dark × 1440/390, 12
  states), without masks or tolerance. The product demand (G01Ae) and the
  product card (G01Bg) are hidden in both applications.
- `test:rust-g01bf-service-journey`: identical observations after 61 steps with
  40 writes.
- WASM and native Clippy and the unit tests pass on the same commit.

## G01Bg: «Карточка товара» and the links to the places of the audit

| React reference                                     | Rust               |
| --------------------------------------------------- | ------------------ |
| `ProductCardBlock`, the frame of `ServicePageBlock` | `product_card.rs`  |
| `site-audit-product.tsx`                            | `product.rs`       |
| `site-audit-product-parts.tsx`                      | `product_parts.rs` |

- `ProductPageCard` is the frame of both product cards; a product without a type
  has both.
- Every text of the card has the id `product-card-field-<key>` and every block
  `product-card-section-<name>`. Links such as `#product-card-price` open the
  card, also before it has a page; a closed block inside stays closed, as in
  React.

### Verification of G01Bg

2026-12-24, Chromium, one disposable API and PostgreSQL, the production React
build and the optimized Trunk build of `10733847`. No app code changed after it.

- `test:rust-g01bg-card-pair`: 48/48 exact pairs (light/dark × 1440/390, 12
  states), without masks or tolerance. Nothing on the page is hidden any more.
- `test:rust-g01bg-card-journey`: identical observations after 71 steps with 44
  writes. It also follows 15 links to places of the audit and compares the
  opened blocks and the scroll position.
- WASM and native Clippy 1.101 and the unit tests pass on the same commit.

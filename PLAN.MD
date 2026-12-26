# GURU Rust frontend migration

**Status** — Ready for implementation. This is the execution plan for the Rust
frontend migration.

**Goal** — Deliver GURU's complete existing web product as a maintainable
Rust/WebAssembly SPA using Leptos, with the current Axum API, PostgreSQL data,
established methodology, and user workflows. **The existing React frontend is
the visual specification. The Rust frontend must reproduce it 1:1, including its
interactive states and responsive layouts.** Parallel AI agents should be able
to implement independent slices immediately.

Read this file and [docs/README.md](docs/README.md),
[docs/TECH.md](docs/TECH.md), and the applicable domain documentation before
changing code. [docs/PLAN.md](docs/PLAN.md) is the existing product rewrite
plan. This file covers the new frontend migration. In the first infrastructure
PR, update the frontend sections of `docs/TECH.md` and the documentation index
to record the new stack and the coexistence period. Keep the existing product
methodology and engineering rules applicable throughout the migration.

## Execution stages and progress tracker

**Resume from this section at the start of every agent session.** This is the
shared record of migration progress. The checkboxes below represent actual
implemented and verified work. The initial state is all unchecked. The rest of
this document provides the technical requirements and acceptance criteria.

### How to work and hand off

- Read this tracker, the latest integration branch and the latest handoff before
  selecting work. Pick the next unchecked task whose required interfaces are
  available. If multiple tasks are independent, work on them in parallel.
- Before starting, write the task ID, owner (agent/session or branch), and
  status `in progress` in the handoff log. When the task is partially complete,
  mark the completed sub-items and leave the parent task unchecked. Record the
  precise remaining work, files, missing interfaces and last successful test
  commands.
- Mark `[x]` only when the corresponding listed work is implemented, integrated
  and verified. For a visual deliverable, Section 6's mandatory 1:1 visual
  parity and the paired screenshot comparison must pass. Link or identify the
  commit/PR, tests and evidence for the completed work. Mark the parent stage
  completed once all its child items are checked. Treat the tracker as a record
  of results, not a substitute for verification.
- At the end of each session, update this file in the same branch/PR as the
  work, even if the task is unfinished. Write a handoff entry with the next
  actionable unchecked item. For parallel branches, merge progress entries and
  checkboxes from the current integration branch without reverting another
  agent's completed work. A coordinator can reconcile simultaneous changes.
- The stage order below describes integration dependencies. An agent may start
  later-stage independent models, tests, component ports and other useful work
  immediately while foundation tasks are being implemented. Select tasks by
  readiness and ownership rather than waiting for an entire stage to finish.

### Stage 0 — Baseline and regression reference

- [x] **S0 — Baseline captured.**
  - [x] S0.1 Identify the current integration revision and reconcile the
        feature, source-file, test and API operation inventory with Section 1.
  - [x] S0.2 Establish an isolated local API/DB and runnable existing React
        reference. Run and record the available browser journeys.
  - [x] S0.3 Capture reference screenshots of each route and representative
        component/state variants, including both themes and viewport sizes, with
        a deterministic fixture. Record the baseline payload and performance
        metrics described in Section 10. Update this inventory as feature agents
        capture additional views during migration.

### Stage 1 — Shared Rust frontend foundation

- [ ] **S1 — Foundation integrated.**
  - [x] F01 App/build skeleton, Cargo workspace, pinned tooling, Trunk dev
        proxy, route/context entry points, Tailwind build, release build and
        version ID.
  - [x] F02.1 WASM-compatible generated/shared contracts for the initial
        vertical slice. Typed API client with cookie auth, JSON/error decoding
        and reproducible generation.
  - [x] F02.2 All current operation groups are typed, generated/shared and
        checked for WASM compatibility. See the
        [integration inventory](docs/migration/integration-inventory.md) for the
        full operation count and the last checks.
    - [x] F02.2a Unit Economics source and project shell contracts.
    - [x] F02.2b Gate 0 company planning, brand and segment contracts.
    - [x] F02.2c Gate 0 product strategy, keyword and offer contracts.
    - [x] F02.2d Gate 1 company and product demand contracts.
    - [x] F02.2e Gate 1 comparison, target audience, lifecycle and market
          contracts.
    - [x] F02.2f1 Gate 1 site audit read, product/service pages and page
          semantics contracts.
    - [x] F02.2f2 Gate 1 site audit company cards, categories, landing pages,
          cookie, Tilda and image upload contracts.
    - [x] F02.2g1 Gate 0 marketing system, passport metrics, Yandex source and
          spreadsheet contracts.
    - [x] F02.2g2 Gate 2 company and product traffic readiness contracts.
  - [x] F03.1 Shared query cache, scoped keys, invalidation, focus refetch and
        mutation handling.
  - [x] F03.2 Shared form state, serial autosave, version handling, conflict
        recovery and browser storage primitives.
    - [x] F03.2a Pure serial draft model and persisted format; native tests and
          WASM compilation verified in the F01 app crate.
    - [x] F03.2b Browser storage, timers, typed transport and version handling.
      - [x] F03.2b1 WASM sessionStorage adapter and actual Chromium checks.
      - [x] F03.2b2 Browser timers and typed transport integration.
    - [x] F03.2c Conflict export, query invalidation and actual Unit Economics
          browser journey.
  - [ ] F04.1 GURU UI primitives and exact existing design tokens, Tailwind,
        accessibility and Light/Dark/system themes with 1:1 visual verification.
    - [x] F04.1a Port and pair-check Button variants, Card, FieldShell,
          TextField, TextAreaField, SelectField, native checkbox, Alert,
          Skeleton and both shared status-pill styles against React.
    - [x] F04.1b Port and pair-check scoped remembered Disclosure, anchored
          Popover, native modal Dialog, common choice buttons and compact table
          rows. Verify keyboard interaction, focus and exact pixels.
    - [x] F04.1c Pair-check native title tooltip semantics, confirmations and
          empty table rows using a separate shared-fixture state.
    - [ ] F04.1d Feature-owner slices retain exact row/list actions, alternate
          selection/tab variants, inline dialogs and the new-version overlay,
          including their browser behavior and paired visual states. Complete
          remaining component-specific loading, validation and interaction
          states as their owning features are migrated.
      - [x] F04.1d1 New-version overlay, manifest polling, and safe reload after
            pending saves. The real browser journey and all eight paired
            desktop/mobile light/dark states passed in
            [#425](https://github.com/asyncfinkd/guru/pull/425).
  - [x] F04.2 Russian i18n and compatible interpolation/plurals from the
        existing dictionary, without duplicate translation sources.
    - [x] F04.2a Rust locale adapter and matching reference cases, verified in
          isolated native/WASM compilation.
    - [x] F04.2b Integrate the adapter with the F01 app crate and rerun checks
          against its workspace lock and browser build.
  - [ ] X02.1 Repeatable native/WASM build/test/contract jobs, local run
        commands and paired React/Rust browser visual-regression harness.
    - [x] X02.1.1 Dedicated checksum-pinned Rust browser target and release
          build CI, isolated API proxy and standalone artifact smoke, asset
          metrics and retained results.
    - [ ] X02.1.2 Paired React/Rust browser visual-regression harness and
          integrated workflow coverage.
      - [x] X02.1.2a Shared paired capture, manifest/hash/state and exact RGBA
            comparison, reusable feature actions and checker regressions.
      - [ ] X02.1.2b Actual migrated route and interaction visual pairs
            evidenced across the full integrated product workflows.
  - [ ] X02.1a Prepare the dual frontend infrastructure in Section 11.
    - [x] Publish the existing React build at `old.guru.shamiladze.com` with
          DNS, TLS and nginx.
    - [x] Reserve `guru.shamiladze.com` for Rust at `/var/www/guru-rust`;
          temporarily redirect HTML routes to `old.guru.shamiladze.com` until a
          complete Rust build is present. Existing React assets remain
          accessible on the original domain.
    - [x] Configure API CORS for both domains, set the interim OAuth return
          origin to the working React host, and verify HTTPS, static assets, API
          health and CORS preflight.
    - [x] Make OAuth return to the initiating trusted frontend origin and test
          both hosts against the isolated API with a stub OAuth provider.
    - [x] Publish the first verified Rust foundation release at
          `guru.shamiladze.com` and keep React on `old.guru.shamiladze.com`.
    - [x] Add an independent, reproducible static Rust deployment command
          targeting `/var/www/guru-rust` with release directories and atomic
          activation; preserve the React deploy destination.
    - [x] Verify the first Rust foundation release's asset/version manifest,
          WASM MIME type, 12 routes, two redirects and four theme states in the
          public browser.
    - [ ] Verify actual browser login, navigation with migrated data and
          rollback to the old frontend after F05. Keep the old site available
          throughout migration. The
          [isolated browser rollback check](docs/DEPLOY.md#independent-rust-frontend-release)
          covers login, URL and cookie continuity, the selected product and
          restoring Rust. Repeat on the accepted production release.

### Stage 2 — End-to-end vertical slice

- [ ] **S2 — First real GURU workflow passes.**
  - [x] F05.1 Auth (register, login, logout, session handling) and projects
        list, create/edit/archive, with existing UI and role restrictions.
    - [x] F05.1a Login/register, protected route guard and session errors, with
          real API/browser and exact paired visual evidence.
    - [x] F05.1b Authenticated header/logout and project list, creation,
          versioned rename/archive/restore, roles and paired browser evidence.
  - [ ] F05.2 Project shell, sidebar, gate navigation, product selection,
        anchors, history and shared gate UI/exports.
    - [x] F05.2a Sidebar anchor mappings, title keys and lazy browser reveal.
    - [ ] F05.2b Shared product selection, project shell and gate navigation,
          exports, quick tasks and actual visual/functional parity.
    - [x] F05.2b1 Shared serial product-selection mutation and real browser
          behavior.
    - [x] F05.2b2 Shared gate product picker, controlled `SelectField` and the
          root not-found route, with exact paired screenshots (48/48) and
          identical real-API behavior.
    - [x] F05.2b3 Project shell: header, sidebar frame and toggle, quick task,
          passport link, gate list with progress and block lists, navigator
          form/quick-route controls, in-shell not-found, project error and
          redirects, with exact paired screenshots (44/44) and identical
          behavior.
    - [x] F05.2b4 Shared gate page UI: gate header with exports and progress,
          `WorkflowGroup` and the `GatePage` route, with exact paired
          screenshots (36/36) and identical export behavior.
    - [x] F05.2c Navigator UI preference state and browser storage parity.
  - [x] G01C Unit Economics calculator and view model, autosave/draft recovery,
        version conflicts, evidence from the original concurrent-tab, reload and
        failed-request browser scenario, and 1:1 screenshots.
    - [x] G01C.1 Shared view model, row defaults and browser number/CSV/download
          comparison against the real React reference.
    - [x] G01C.2 Actual calculator view, typed input bindings, query cache and
          conflict export, followed by complete paired browser verification.
      - [x] G01C.2a Calculator, directions, Sources, lead limits and lifecycle
            summary in Leptos with typed bindings, shared cache, autosave and
            conflict export; React autosave journey, cache journey and exact
            paired element screenshots on the interim Gate 1 mount.
      - [x] G01C.2b Mount inside the F05.2b gate page with the product picker,
            navigator open-target links and import/reset/print browser checks;
            exact page pairs with React's unported G01A/G01B groups hidden.
      - [x] G01C.2c Pairs of the complete Gate 1 page, after G01A and G01B.
  - [ ] S2.1 Verify the complete vertical slice against the real API, including
        Rust release WASM, shared cache invalidation, navigation and visual
        diffs. Record any corrections to the shared interfaces before further
        integration. The Gate 5 command destination is verified on the real
        page. The Gate 4 finance destination remains open.

### Stage 3 — All product features

- [ ] **S3 — All GURU features migrated and integrated.**
  - [x] G00 Starting Point / Gate 0, company and product paths.
    - [x] G00a Company section: goals and economics, brand purpose,
          segmentation, positioning, USP and the company foundation panel in
          Leptos with the shared serial blur-save primitive; journey and exact
          paired screenshots on the interim Gate 0 mount.
    - [x] G00b Remaining company blocks and the product path.
      - [x] G00b1 Offer and CTA and keyword foundation (company), with CSV
            export and import; journey and exact paired screenshots on the
            interim mount.
      - [x] G00b2 Product path: picker section, product block with the product
            keyword list, product goal and product foundation panel, in the
            F05.2b gate page; journey and exact full-page pairs of both paths.
    - [x] G00c Marketing system body, XLS/XLSX keyword import and the segment's
          portrait link; journey and exact full-page pairs.
  - [x] G01A Analytics / Gate 1 demand, comparison, audience and lifecycle.
    - [x] G01Aa Company demand: foundation panel, «Спрос · Компания» with the
          Wordstat frequency, CSV/XLS/XLSX import, export and the shared
          `KeyedRows` row order; journey and exact paired screenshots.
    - [x] G01Ab Market assessment and lifecycle research, company and product
          scope, with the product foundation panel
          ([evidence](docs/migration/rust-g01ab-market-lifecycle-ui.md)).
    - [x] G01Ac Company comparison «Сравнение проектов · Компания», including
          the unrated phrases opened from the demand block
          ([evidence](docs/migration/rust-g01ac-company-comparison-ui.md)).
    - [x] G01Ad Target audience · Company, with the Gate 0 «Портрет ЦА» link
          ([evidence](docs/migration/rust-g01ad-target-audience-ui.md)).
    - [x] G01Ae Product demand: table, JTBD/company assignment, card candidates
          and import. `WordstatFilters` belongs to the implementation gate.
          ([evidence](docs/migration/rust-g01ae-product-demand-ui.md)).
    - [x] G01Af Product comparison «Сравнение проектов · Продукт/Услуга»
          ([evidence](docs/migration/rust-g01af-product-comparison-ui.md)).
  - [x] G01B Analytics / Gate 1 site audit, semantic checks and confirmation.
        Includes blocks opened by the address hash (`hashOpens` in
        `starting-point/lazy-details-model.ts`), which G02 also uses.
    - [x] G01Ba Audit group and block «Структура сайта — аудит · Компания»,
          `hashOpens`, the save queue, shared parts with the Tilda dialog,
          pictures and the CTA picker, and the card «Главная» without its
          semantics ([evidence](docs/migration/rust-g01b-site-audit-ui.md)).
    - [x] G01Bb «Семантика страницы» with its import, in «Главная».
    - [x] G01Bc «Каталог (хаб)», categories and blog.
    - [x] G01Bd Generic pages, delivery, header and landing.
    - [x] G01Be Cookie banner and footer.
    - [x] G01Bf Service page with its media, and picking a product's queries in
          «Семантика страницы».
    - [x] G01Bg Product card, and the navigator targets of the whole audit.
  - [x] G02 Traffic readiness / Gate 2, source integration and checks.
    - [x] G02a Page and groups, company services with steps, marks, guides and
          the Direct passport proof, related settings, archive; journey and
          exact paired screenshots.
          [Evidence](docs/migration/rust-g02-traffic-ui.md).
    - [x] G02b Step editor («Изменить»), the steps' own fields and the VK
          values. [Evidence](docs/migration/rust-g02-traffic-ui.md).
    - [x] G02c «Домен и HTTPS», «Юридическая защита» and the published content
          of the company. [Evidence](docs/migration/rust-g02-traffic-ui.md).
    - [x] G02d «Яндекс Вебмастер · Компания» with crawl, audit and recrawl.
          [Evidence](docs/migration/rust-g02-traffic-ui.md).
    - [x] G02e Metrika values, primary goal, page goals and control view;
          company pages for Direct.
    - [x] G02f Product services: landing, lead check, VK, UTM and published
          content.
    - [x] G02g «Яндекс · Продукт/Услуга», product Direct check and Ecommerce;
          the link from РСЯ to the product goal.
  - [x] G03A Implementation / Gate 3 marketing, content, messaging and calendar.
    - [x] G03Aa The 43 typed operations, shared queries and their refreshes.
          [Evidence](docs/migration/rust-g03a-content-contracts.md).
    - [x] G03Ab Gate 3 page with its groups and product picker; «Что мы доносим
          до клиента», the message logic and the creative editor.
    - [x] G03Ac «Контент-план», company and product: period, base, directions,
          activities and the tool groups opened at them.
    - [x] G03Ad Creative materials of the plan, with their form.
    - [x] G03Ae Plan visualization: week, bank, quarter and paid placements.
    - [x] G03Af «Блог · Компания» with the article editor.
    - [x] G03Ag «Маркетинговый календарь событий» and the links to it.
  - [x] G03B Implementation / Gate 3 ads, creative/launch and campaign
        workflows.
    - [x] G03Ba The 52 typed operations, shared queries and their refreshes.
          [Evidence](docs/migration/rust-g03b-ads-contracts.md).
    - [x] G03Bb Product tools with «Мастер кампаний» and VK Ads: campaign card,
          stages, formats and creatives.
          [Evidence](docs/migration/rust-g03b-ads-ui.md).
    - [x] G03Bc Product Search groups: phrases, ads, budget and the group's
          facts in Direct.
    - [x] G03Bd Product Search launch: checks, strategy, ad links, launch
          status, product gallery and plan.
    - [x] G03Be Product РСЯ groups: audience, ads, images and competitor sites.
    - [x] G03Bf Product РСЯ launch: strategy, placements, links and plan.
          [Product ads evidence](docs/migration/rust-g03b-ads-ui.md).
    - [x] G03Bg Company Search and РСЯ groups.
    - [x] G03Bh Company launch, plan and shared budget, and the links to every
          paid tool. [Company ads evidence](docs/migration/rust-g03b-ads-ui.md).
  - [x] G04 Evaluation / Gate 4, metrics, imports, period comparisons and facts.
    - [x] G04Aa The 17 typed operations, shared queries and their refreshes.
          [Evidence](docs/migration/rust-g04a-evaluation-contracts.md).
    - [x] G04Ab Gate 4 page with its tool groups, product picker, the active
          tool's card and the export guide.
          [Evidence](docs/migration/rust-g04b-evaluation-ui.md).
    - [x] G04Ac Report imports: the import dialog, previews, errors and removal.
          [Evidence](docs/migration/rust-g04b-evaluation-ui.md).
    - [x] G04Ad Plan and fact: plan link, comparisons, Direct goals, Metrika and
          Webmaster landing facts.
          [Evidence](docs/migration/rust-g04b-evaluation-ui.md).
    - [x] G04Ae Campaign registry with its landings, iteration journal and
          comparisons. [Evidence](docs/migration/rust-g04b-evaluation-ui.md).
    - [x] G04Af Search workspace and the exact Direct report link. The paired
          checks cover XLSX, historical reports and economic limits.
          [Evidence](docs/migration/rust-g04b-evaluation-ui.md).
    - [x] G04Ag Confirmed business with customer links and economic limits. Both
          placements share their selected report with finance and passed real
          API writes and full-page comparisons.
          [Evidence](docs/migration/rust-g04b-evaluation-ui.md).
      - [ ] G04Ag.1 Shared cohort selection and read-only report summary, in
            progress on `migration/g04-confirmed-business`. The editable
            business and finance panels follow on the same selection model.
  - [x] G05 Forecasting / Gate 5, sources, campaign lock, forecasts and
        learning. Includes `starting-point/company-goal-metric-link.tsx`, which
        G06 also uses.
    - [x] G05Aa The 18 typed operations, shared queries and their refreshes.
          [Evidence](docs/migration/rust-g05a-forecast-contracts.md).
    - [x] G05Ab Gate 5 page with «Объект анализа», the overview card, exports,
          «Прогноз и факт» and «Источники».
          [Evidence](docs/migration/rust-g05b-forecast-ui.md).
    - [x] G05Ac Command panel: goal, period, inputs, plan progress, baseline
          facts and the market boundary.
          [Evidence](docs/migration/rust-g05b-forecast-ui.md).
    - [x] G05Ad The Aladdin forecast of the panel with its evidence,
          recommendations and priority actions.
          [Evidence](docs/migration/rust-g05b-forecast-ui.md).
    - [x] G05Ae «Маркетинговая воронка 5A» with each stage's recommendations.
          [Evidence](docs/migration/rust-g05b-forecast-ui.md).
    - [x] G05Af «Цикл обучения» with the campaign forecast lock.
          [Evidence](docs/migration/rust-g05b-forecast-ui.md).
    - [x] G05Ag Read-only confirmed business in the forecast inputs and the Act
          stage, using G04Ag and verified in the integrated Gate 5 pairs.
          [Evidence](docs/migration/rust-g05b-forecast-ui.md).
  - [x] G06 Reports / Gate 6, report views, period attribution and exports.
    - [x] G06a The 10 typed operations with the site image and health probes,
          shared queries and their refreshes.
          [Evidence](docs/migration/rust-g06a-report-contracts.md).
    - [x] G06b Gate 6 page with its groups, exports and product picker; «Точка
          отсчёта» of the company and a product with its checkpoints.
          [Evidence](docs/migration/rust-g06-reports-ui.md).
    - [x] G06c «Журнал и выводы» with the report's PDF and CSV; «Все задачи
          проекта»: the four sections, row edits, drag order, results, PDF and
          CSV. [Evidence](docs/migration/rust-g06-reports-ui.md).
    - [x] G06d «История развития» and the calendar actions of «Журнал и выводы».
          [Evidence](docs/migration/rust-g06-reports-ui.md).
    - [x] G06e «Динамика результатов» and «План, прогноз и факт» with goal
          intervals and linked changes. G04 and G05 also use the page facts.
          [Evidence](docs/migration/rust-g06-reports-ui.md).
    - [x] G06f «Эффективность и факторы», with confirmed business results. All
          28 full-page visual and UI-state pairs match. The paired real API
          journey reads the correct confirmed results without browser writes.
          [Evidence](docs/migration/rust-g06-reports-ui.md).
  - [x] X01 Navigator and Passport complete.
    - [x] X01a Navigator: goal route, both quick routes, «Не хватает:» panels,
          product sidebar lists and deep links.
          [Status](docs/migration/navigator.md).
      - [x] X01a.1 All views and lists; targets on the ported Gate 0 and Gate 1
            (company demand, Unit Economics) blocks.
      - [x] X01a.2 Verified real-page Navigator targets through Gates 1–6,
            including the Search XLSX chooser, company and product finance, the
            5A awareness stage, and the confirmed efficiency report. The matched
            journeys also check focus and saved product selection.
            [Evidence](docs/migration/navigator.md).
    - [x] X01b Passport page (`features/passport`): company, assortment,
          metrics, Yandex sources and the Direct import; journey and exact
          paired screenshots. [Evidence](docs/migration/passport.md).
  - [ ] X03.1 Integrate gate pages, cross-feature dependencies, and reconcile
        original source/test inventory including updates made during migration.
  - [ ] S3.1 Every feature has passed its assigned API-backed functional checks
        and strict 1:1 visual comparisons from Section 6. Link the evidence for
        each workstream in the handoff log.

### Stage 4 — Full verification and stabilization

- [ ] **S4 — Rust frontend release candidate verified.**
  - [ ] X03.2 All current browser journeys pass, including company/product
        paths, history, reload, autosave, failed writes and account/role
        isolation.
  - [ ] X03.3 Existing behavior tests have equivalent coverage, backend/contract
        tests pass, and added coverage verifies remaining critical workflows.
  - [ ] X02.2 Full paired React/Rust screenshot and pixel-diff pass across
        gates, themes, responsive layouts and interaction states. No intentional
        or unexplained visual differences remain.
  - [ ] X02.3 Release payload, navigation, input latency, tables, memory and
        request-count metrics measured against the React baseline. Resolve
        material regressions and confirm browser compatibility.
  - [ ] X03.4 Native formatting, Clippy, tests, WASM checks, release build and
        security/quality workflows pass from a clean checkout. Reconcile all
        outstanding handoffs and confirm the applicable Section 12 criteria.

### Stage 5 — Release and transition

- [ ] **S5 — Migration complete.**
  - [ ] X02.4 Deploy a verified staged Rust build with proper WASM asset
        serving, caching, version manifest, active-tab behavior and tested
        frontend rollback.
  - [ ] X03.5 Complete staging acceptance and activate the Rust frontend through
        the existing authorized release process. Verify production functionality
        and visual parity against the reference.
  - [ ] X03.6 Retire obsolete React runtime files/tooling following production
        acceptance, retain shared translations, contracts and browser tests, and
        update documentation and normal development commands.
  - [ ] S5.1 Confirm all applicable Section 12 acceptance checkboxes are
        completed, and record the release/rollback artifacts and final
        verification.

### Session handoff log

Append a short entry for every working session, PR or meaningful partial
handoff. Update an active entry when possible. Keep unfinished items visible so
the next agent can resume without reconstructing the previous conversation.

| Task ID | Status      | Agent / branch                     | Completed work and evidence (commit/PR, tests, screenshot diff)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | Remaining work / next action                                                                                                                                                                                                                                                                                                                                                                                                                              |
| ------- | ----------- | ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| X03.2   | in progress | Calendar anchor                    | 2026-12-26. The Stage 4 journey found that late layout growth could move the focused calendar outside the viewport. The same issue reproduced on both frontends.                                                                                                                                                                                                                                                                                                                                                                                             | Recheck the calendar link against a build with the anchor fix.                                                                                                                                                                                                                                                                                                                                                                                            |
| X01a.2  | done        | `migration/x01a2-gate5-awareness`  | 2026-12-26. Gate 5 company and product awareness routes open and focus the real stage. The paired journey matched all 48 steps. [Evidence](docs/migration/navigator.md#verified-destinations-2026-12-26).                                                                                                                                                                                                                                                                                                                                                    | Gate 4 Search and finance and Gate 6 efficiency are tracked separately.                                                                                                                                                                                                                                                                                                                                                                                   |
| X01a.2  | in progress | `migration/x01a2-gate1-gate2`      | 2026-12-26: Checking the remaining Gate 1 and Gate 2 real-page Navigator destinations.                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | Run the paired browser journey on the merged artifact and record verified destinations.                                                                                                                                                                                                                                                                                                                                                                   |
| G03B    | done        | PR #426                            | 2026-12-26: G03Bg company groups and G03Bh company launch, shared budgets and paid-tool links landed. Both isolated browser journeys match, 60/60 group and 60/60 launch pairs are exact, and all five paid product targets open and focus in both frontends. [Evidence](docs/migration/rust-g03b-ads-ui.md).                                                                                                                                                                                                                                                | X03.1 integrated gate verification.                                                                                                                                                                                                                                                                                                                                                                                                                       |
| G03B    | done        | PR #418                            | 2026-12-26: G03Bc–G03Bf product Search and РСЯ complete. Their isolated browser journeys match, with 72, 80, 52 and 52 exact pairs. G03Bc also verified the held-response save queue and eight Gate 1 Wordstat pairs. [Evidence](docs/migration/rust-g03b-ads-ui.md).                                                                                                                                                                                                                                                                                        | Company ads completed in PR #426.                                                                                                                                                                                                                                                                                                                                                                                                                         |
| S0.1    | done        | `migration/rust-frontend-baseline` | 2026-12-22: reconciled `91c80f38b0df` → `0757f439681b`; [complete file, test and API operation inventory](docs/migration/react-inventory.md). Verified deterministic regeneration, 386 distinct operation IDs matching the TS client, and all initial counts. Reference revision passed PR #328 CI, including Rust, web and contract.                                                                                                                                                                                                                        | S0.2 completed in the next session. S0.3 remains unchecked until screenshots and performance evidence are captured.                                                                                                                                                                                                                                                                                                                                       |
| F05.2b2 | done        | `migration/product-picker`         | 2026-12-23: picker, controlled select and root not-found. Production React vs optimized Trunk on isolated API: 48/48 exact RGBA pairs (12 states × light/dark × 1440/390), identical PUT/behavior pass, F01 proxy smoke, native/WASM Clippy, 25 tests. [Evidence](docs/migration/product-picker.md).                                                                                                                                                                                                                                                         | F05.2b remainder: project shell (reuse `AppHeader`), gate links, gate-page not-found/placeholder, exports; shell needs X01 navigator and G06 quick task.                                                                                                                                                                                                                                                                                                  |
| F05.2b3 | done        | `migration/project-shell`          | 2026-12-23: shell, quick task, gate links, navigator form. Production React vs optimized Trunk on isolated API: 44/44 exact RGBA pairs on first capture (11 states × light/dark × 1440/390); identical redirects, writes, sidebar accessibility tree, focus/refetch behavior and localStorage. Migrated gate sections re-run in the shell: Gate 0 company 92/92 and Unit Economics 28/28 exact, with their journeys. Foundation smoke, fmt, native/WASM Clippy, tests. [Evidence](docs/migration/project-shell.md).                                          | X01 goal/quick routes, product sidebar and deep links; gate/passport pages; gate exports/`WorkflowGroup`.                                                                                                                                                                                                                                                                                                                                                 |
| F05.2b4 | done        | `migration/gate-page`              | 2026-12-23: `features/gates` header, exports and `WorkflowGroup`, used by Gates 0–4 and 6. 36/36 exact pairs, identical downloads, dialogs and panel states; regressions exact (shell 44/44, Gate 0 company 92/92 without a spacer, Unit Economics 28/28) with their journeys. Foundation smoke, fmt, native/WASM Clippy, tests. [Evidence](docs/migration/gate-page.md).                                                                                                                                                                                    | G01C.2b on this header; G05 places `GateExports` below its own header; X01 navigator views complete F05.2b.                                                                                                                                                                                                                                                                                                                                               |
| X01a.2  | in progress | Navigator destinations             | 2026-12-26: verified the real Gate 4 company and product reporting scopes, the РСЯ report file chooser, and focus on the Search card. Gate 5 company and product Aladdin controls and the product overview passed. Gate 6 comparison and both journals opened and focused. [Evidence](docs/migration/navigator.md).                                                                                                                                                                                                                                          | The dedicated Search workspace and exact report link (G04Af), finance and business (G04Ag), 5A targets (G05Ae), and report efficiency (G06f) remain open.                                                                                                                                                                                                                                                                                                 |
| X01a    | done        | `migration/navigator-routes`       | 2026-12-23: goal route, both quick routes, «Не хватает:», product sidebar lists, step addresses; one shared `LeadEconomicLimits`. 72/72 exact pairs (18 states × light/dark × 1440/390) and an identical 27-step journey. `settleVisualPage` waits for open API requests. Exact regressions: shell 44/44, gate page 36/36, Gate 1 56/56, company demand 60/60, Gate 0 company 92/92 and product 96/96, with their journeys; foundation smoke, fmt, native/WASM Clippy, 71 tests. [Evidence](docs/migration/navigator.md).                                    | X01a.2: each gate port checks the navigator targets on its real page.                                                                                                                                                                                                                                                                                                                                                                                     |
| X01b    | done        | `migration/passport`               | 2026-12-24: whole passport page. 120/120 exact pairs (30 states × light/dark × 1440/390) and an identical 52-step journey with a Yandex stub, on an isolated API. New `TypedQuery::poll` (React `refetchInterval`). A field which is replaced while being edited no longer saves half-typed text. fmt, native/WASM Clippy, tests; regressions are listed in the pull request. [Evidence](docs/migration/passport.md).                                                                                                                                        | X01a.2 with each gate. Gates 3 and 5: guard `blur` handlers of fields that can be replaced; `poll` for reads with a running job.                                                                                                                                                                                                                                                                                                                          |
| F05.2   | in progress | `migration/product-selection`      | 2026-12-23: F05.2b1 real Chromium/API serial saves, remount, optimistic state, transport failure and cancellation passed. [Evidence](docs/migration/product-selection.md).                                                                                                                                                                                                                                                                                                                                                                                   | Integrate the actual picker and navigator.                                                                                                                                                                                                                                                                                                                                                                                                                |
| S0.2    | done        | `migration/rust-frontend-baseline` | 2026-12-22: isolated PostgreSQL 16, exact API/React reference at `0757f439681b`; 125 migrations, 25 gate + 4 history checks, four autosave scenarios all passed; zero business writes in gate navigation. [Commands, environment and evidence](docs/migration/react-reference.md).                                                                                                                                                                                                                                                                           | S0.3: capture deterministic light/dark, desktop/narrow reference states and measure production-style bundle and browser performance.                                                                                                                                                                                                                                                                                                                      |
| X02.1a  | in progress | Server infrastructure / 2026-12-22 | React host DNS/TLS/nginx/CORS and API health verified. Published production-configured Rust foundation `4d18c8e1e6ff-mxz3r6vn-f9ee886a` at `https://guru.shamiladze.com`, source `4d18c8e1e6ff`. Local and public Chromium smoke both passed (12 routes, two redirects, four theme states, expected API origin and build ID); public WASM returned `application/wasm`, old React login HTTP 200. See Section 11.                                                                                                                                             | Migrate real F05 screens and verify authenticated flows, production dual-origin OAuth and rollback.                                                                                                                                                                                                                                                                                                                                                       |
| X02.1a  | in progress | `migration/rust-static-deployment` | Independent manifest-verified static release, atomic symlink activation and rollback, retained hashed Rust and React assets, repo nginx snippets. Eight local release lifecycle tests passed; actual foundation artifact served through temporary nginx with correct WASM MIME/gzip/immutable headers, fresh HTML/version, old asset fallback, missing static 404 and React rollback.                                                                                                                                                                        | Integrate and verify the accepted production Rust application and full browser journeys.                                                                                                                                                                                                                                                                                                                                                                  |
| S0.3    | done        | `migration/react-visual-baseline`  | 2026-12-22: production React build, isolated fixture and 236 screenshot hashes verified (59 each at light/dark × 1440/390; 68 full-page), six performance samples. [Visual index](docs/migration/react-visual-index.md), [results and reproduction](docs/migration/react-visual-reference.md). Recorded existing narrow overflow and disconnected-source 409s.                                                                                                                                                                                               | Foundation tasks F01, F02.1, F04.1 and F04.2 may proceed in independent worktrees. Paired visual verification remains required for each Rust feature.                                                                                                                                                                                                                                                                                                     |
| X02.1.2 | in progress | `migration/rust-visual-harness`    | Exact PNG/RGBA and state comparator, reusable paired actions, real build/fixture manifests and checker CI. Three Chromium utility tests passed, all 236 archived S0.3 PNGs verified, two 28-state real React recaptures checked. [Commands and evidence](docs/migration/rust-visual-harness.md).                                                                                                                                                                                                                                                             | Feature agents capture and compare actual Rust routes and interaction states (X02.1.2b).                                                                                                                                                                                                                                                                                                                                                                  |
| F05.1   | done        | `migration/leptos-projects`        | 2026-12-23: F05.1a (#351) plus F05.1b header/logout, project list, create, versioned rename/archive/restore. Rebased on main: fmt, native/WASM Clippy, 19 lib tests; real mutation journey, nonmember 404s, admin cross-org access on both frontends; all 36 project states have exact React/Rust pairs. [Evidence](docs/migration/rust-projects.md).                                                                                                                                                                                                        | F05.2b shell reuses `AppHeader`; X02.1a verifies production login after deploy.                                                                                                                                                                                                                                                                                                                                                                           |
| F05.2c  | done        | `migration/rust-navigator-store`   | Three native tests, native/WASM Clippy and real React/WASM Chromium parity for form resets, project/route keys, same- and cross-tab reactive storage, legacy/malformed records and denied storage. [Evidence](docs/migration/navigator-store.md).                                                                                                                                                                                                                                                                                                            | Integrate the panel, sidebar and typed navigator queries.                                                                                                                                                                                                                                                                                                                                                                                                 |
| F01     | done        | `migration/leptos-app-foundation`  | 2026-12-22: Leptos 0.8.23/router 0.8.17, Trunk 0.22.3, Tailwind 4.3.5 pinned. Native and WASM check/Clippy green, 2 native tests passed. Release-mode Trunk dev proxy and standalone configured API origin passed Chromium smoke (12 routes, 2 redirects, 4 theme states, build/manifest match, real isolated Axum health and unauth session). Static release: WASM 244,280 bytes (98,742 gzip), JS 24,211 (5,793 gzip), CSS 5,502 (1,904 gzip). Commands in [TECH.md](docs/TECH.md).                                                                        | F02/F03/F04 shared client, state, primitives and locale; F05 replaces foundation route markers with actual screens. X02 owns full CI/parity, deployment and reload safeguards.                                                                                                                                                                                                                                                                            |
| F03.2   | in progress | `migration/rust-autosave-model`    | 2026-12-22: pure serial autosave model and legacy sessionStorage format implemented; six native tests, Native/WASM Clippy and WASM compile passed in the F01 app crate. [Model and next steps](docs/migration/rust-autosave-model.md).                                                                                                                                                                                                                                                                                                                       | F03.2b1: actual WASM sessionStorage adapter and Chromium checks passed (reload, isolated tabs, stale/accepted compare-and-set, clear, malformed storage and denied access). F03.2b2: actual Chromium WASM/isolated API reload, held-response serial saves, If-Match, two-tab conflict/use-saved, transport retry and closed-form/session cancellation passed. F03.2c: connect conflict export/cache and verify the actual Unit Economics browser journey. |
| F03.2   | done        | `migration/unit-economics-view`    | 2026-12-23: F03.2c conflict draft JSON export, `unit_economics_saved` invalidation and the actual Unit Economics browser journey (reload, two-tab 409, failed request/retry, in-flight edit) passed on the Rust release build. [Evidence](docs/migration/rust-unit-economics-calculator.md).                                                                                                                                                                                                                                                                 | None for F03.2; feature forms reuse the primitives.                                                                                                                                                                                                                                                                                                                                                                                                       |
| F05.2   | in progress | PR #345                            | 2026-12-23: exact React sidebar mappings/title keys; native tests, native/WASM Clippy and Chromium lazy details/smooth scroll passed. [Evidence](docs/migration/project-sidebar-anchors.md).                                                                                                                                                                                                                                                                                                                                                                 | F05.2b integrates serial selection, shell, navigator, exports and real paired checks.                                                                                                                                                                                                                                                                                                                                                                     |
| G01C    | in progress | PR #344                            | 2026-12-23: exact React/Chromium number, markup, status, row and CSV/download outputs; native and WASM Clippy green. [Evidence](docs/migration/unit-economics-view-model.md).                                                                                                                                                                                                                                                                                                                                                                                | G01C.2 actual calculator UI, typed form/cache and paired browser journeys.                                                                                                                                                                                                                                                                                                                                                                                |
| G01C    | in progress | `migration/unit-economics-view`    | 2026-12-23: G01C.2a Leptos calculator, typed `UnitField` bindings, shared-cache autosave and conflict export on the interim Gate 1 mount. Native/WASM Clippy, unit tests and optimized Trunk passed; unmodified React autosave journey passed on Rust; cache journey matched React; 28/28 exact element pairs (light/dark × 1440/390, 7 states) with byte-identical JSON/CSV exports. [Evidence](docs/migration/rust-unit-economics-calculator.md).                                                                                                          | G01C.2b: mount in the F05.2b gate page with the picker, navigator open-target links, import/reset/print checks, full-page pairs.                                                                                                                                                                                                                                                                                                                          |
| G01C    | done        | `migration/gate1-economics-mount`  | 2026-12-23: G01C.2b Gate 1 page with both headings, product picker and Unit Economics in place, `use_open_target`/`reveal_target` and the Gate 0 jump fallback. 56/56 exact page pairs (14 states × light/dark × 1440/390) with the unported G01A/G01B groups hidden on React; import, reset, print and link journey identical, with stand-ins for the unported target blocks. Regressions exact (shell 44/44, gate header 36/36, Gate 0 company 92/92 on the full repeat and product 96/96). [Evidence](docs/migration/rust-unit-economics-calculator.md).  | G01C.2c, 2026-12-25: the complete Gate 1 page, nothing hidden, 40/40 exact pairs.                                                                                                                                                                                                                                                                                                                                                                         |
| G00     | in progress | `migration/g00-company-ui`         | 2026-12-23: G00a Gate 0 company section (nine blocks with statuses, six migrated bodies, foundation panel) on the interim mount with `forms/serial_save.rs`. Native/WASM Clippy, unit tests and optimized Trunk passed; foundation smoke passed; React/Rust journey (serial If-Match, invalidation, reload, first goal, conflict, refetch stability, save queued while leaving) identical; 60/60 exact section pairs (light/dark × 1440/390, 15 states). [Evidence](docs/migration/rust-g00-company-ui.md).                                                  | G00b: offer/CTA, keyword foundation, marketing system, product path; F05.2b gate page mount and full-page pairs.                                                                                                                                                                                                                                                                                                                                          |
| G00     | in progress | `migration/g00b-starting-point`    | 2026-12-23: G00b1 company offer/CTA and keyword foundation with CSV export/import. Native/WASM Clippy, 37/37 unit tests and optimized Trunk passed; foundation smoke passed; both React/Rust journeys identical; 92/92 exact section pairs (light/dark × 1440/390, 23 states). XLS/XLSX import shows a read error until G00c. [Evidence](docs/migration/rust-g00-company-ui.md).                                                                                                                                                                             | G00b2: product path. G00c: marketing system, XLS/XLSX import, F05.2b gate page mount and full-page pairs.                                                                                                                                                                                                                                                                                                                                                 |
| G00     | in progress | `migration/g00b2-product-path`     | 2026-12-23: G00b2 Gate 0 product path in the real shell and gate header. Native/WASM Clippy, 48/48 unit tests and optimized Trunk passed; foundation smoke passed; three React/Rust journeys identical except the documented five-digit year; 188/188 exact full-page pairs (light/dark × 1440/390; 24 product and 23 company states). [Evidence](docs/migration/rust-g00-company-ui.md).                                                                                                                                                                    | G00c: marketing system body and XLS/XLSX import (F02.2g1 contracts are on `main`).                                                                                                                                                                                                                                                                                                                                                                        |
| G00     | done        | `migration/g00c-marketing-import`  | 2026-12-23: G00c marketing system, XLS/XLSX keyword import and portrait link. Native/WASM Clippy, 55/55 unit tests and optimized Trunk passed; foundation smoke passed; four React/Rust journeys identical except the documented five-digit year; 252/252 exact pairs (light/dark × 1440/390: 16 new, 24 product and 23 company states); auth pairs 68/68 with partial raster disabled. [Evidence](docs/migration/rust-g00-company-ui.md).                                                                                                                   | Parts of `starting-point` used only by other gates: see G01Ad, G01B and G05.                                                                                                                                                                                                                                                                                                                                                                              |
| G01A    | done        | `migration/g01ae-product-demand`   | 2026-12-24, exact pairs: G01Aa company demand 60/60 ([evidence](docs/migration/rust-g01a-demand-ui.md)); G01Ab market and lifecycle research 48/48; G01Ac company comparison 68/68; G01Af product comparison 88/88; G01Ad target audience 56/56; G01Ae product demand 92/92 ([evidence](docs/migration/rust-g01ae-product-demand-ui.md)). Each journey is identical on React and Rust. The focus after 54 closings of the ported dialogs, panels and forms is identical: React never returns it when a modal closes, so the shared `Dialog` does not either. | None; the complete Gate 1 page is G01C.2c.                                                                                                                                                                                                                                                                                                                                                                                                                |
| G01B    | done        | `migration/g01b-site-audit`        | 2026-12-24, G01B split into G01Ba–G01Bg, exact pairs and identical journeys ([evidence](docs/migration/rust-g01b-site-audit-ui.md)): G01Ba audit group, shared parts and «Главная» 80/80; G01Bb «Семантика страницы» 36/36; G01Bc hub, categories and blog 60/60; G01Bd document pages, delivery, header, landing 84/84; G01Be cookie banner and footer 52/52; G01Bf service page 48/48; G01Bg product card and audit links 48/48.                                                                                                                           |
| G02     | in progress | `migration/g02a-traffic-readiness` | 2026-12-24: G02 split into slices. G02a page, company services, marks, guides and archive; 72/72 exact pairs (light/dark × 1440/390, 18 states) and an identical journey. [Evidence](docs/migration/rust-g02-traffic-ui.md).                                                                                                                                                                                                                                                                                                                                 | G02b: step editor, step fields and VK values.                                                                                                                                                                                                                                                                                                                                                                                                             |
| G02     | in progress | `migration/g02b-step-editor`       | 2026-12-24: G02b step editor, the steps' own fields and VK values; 64/64 exact pairs (light/dark × 1440/390, 16 states), the 72 G02a pairs again and two identical journeys. [Evidence](docs/migration/rust-g02-traffic-ui.md).                                                                                                                                                                                                                                                                                                                              | G02c: domain and HTTPS, legal protection.                                                                                                                                                                                                                                                                                                                                                                                                                 |
| G02     | in progress | `migration/g02c-domain-legal`      | 2026-12-24: G02c domain and HTTPS, legal protection and the company's published content; 76/76 exact pairs (light/dark × 1440/390, 19 states), the G02a and G02b pairs again and three identical journeys. Every Gate 2 save reads the sidebar again. [Evidence](docs/migration/rust-g02-traffic-ui.md).                                                                                                                                                                                                                                                     | G02d: Yandex Webmaster.                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| G02     | in progress | `migration/g02d-webmaster`         | 2026-12-24: G02d Webmaster connection, crawl, audit and company recrawl; 76/76 exact pairs (light/dark × 1440/390, 19 states) and four identical Gate 2 journeys. [Evidence](docs/migration/rust-g02-traffic-ui.md).                                                                                                                                                                                                                                                                                                                                         | G02e: Metrika.                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| G02     | in progress | `fix/lazy-details-body-once`       | 2026-12-24: a block remembered as open builds its body once in Gates 0–2, and a link to a block inside a remembered group opens it. [Evidence](docs/migration/rust-g02-traffic-ui.md).                                                                                                                                                                                                                                                                                                                                                                       | G02e: Metrika.                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| G02     | in progress | `migration/g02e-metrika`           | 2026-12-24: G02e Metrika values, primary goal, page goals, control view and company pages; 128/128 exact pairs (light/dark × 1440/390, 32 states) and five identical Gate 2 journeys. [Evidence](docs/migration/rust-g02-traffic-ui.md).                                                                                                                                                                                                                                                                                                                     | G02f: product services.                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| G02     | in progress | `migration/g02f-product-services`  | 2026-12-24: G02f product services: landing, lead check, VK, UTM and published content; 80/80 exact pairs (light/dark × 1440/390, 20 states) and six identical Gate 2 journeys. [Evidence](docs/migration/rust-g02-traffic-ui.md).                                                                                                                                                                                                                                                                                                                            | G02g: product Yandex group.                                                                                                                                                                                                                                                                                                                                                                                                                               |
| G02     | in progress | `migration/g02g-product-yandex`    | 2026-12-24: G02g product Yandex group, the last slice of Gate 2; 72/72 exact pairs (light/dark × 1440/390, 18 states) and an identical journey. Rust shows a saved answer before the sidebar is read, React after it: open decision. [Evidence](docs/migration/rust-g02-traffic-ui.md).                                                                                                                                                                                                                                                                      | G03A: contracts, then slices.                                                                                                                                                                                                                                                                                                                                                                                                                             |
| G03A    | done        | `migration/g03ag-calendar`         | 2026-12-25: G03Ag «Маркетинговый календарь событий» and the links to it, the last slice of G03A; 56/56 exact pairs (14 states) and an identical journey. Rust shows a saved answer before the sidebar is read, React after it: open decision. [Evidence](docs/migration/rust-g03a-content-ui.md).                                                                                                                                                                                                                                                            | G03B ads and launch                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| G03B    | in progress | `migration/g03ba-ads-contracts`    | 2026-12-25: G03B split into slices. G03Ba types its 52 operations with queries and refreshes; native and Chromium probes pass (327 requests, all operations), including approved plans and an ad linked through the Yandex stub. [Evidence](docs/migration/rust-g03b-ads-contracts.md).                                                                                                                                                                                                                                                                      | G03Bb product tools, then the other slices.                                                                                                                                                                                                                                                                                                                                                                                                               |
| G05Ac   | done        | PR #419                            | 2026-12-26: merged the company and product command panel. The optimized CI artifact matched 64/64 exact React/Rust screenshot and state pairs. The G05Ac and G05Ab behavior journeys, Gate 1 Unit Economics destination and foundation smoke passed. [Evidence](docs/migration/rust-g05b-forecast-ui.md).                                                                                                                                                                                                                                                    | G05Ad Aladdin forecast, then the 5A funnel and learning loop.                                                                                                                                                                                                                                                                                                                                                                                             |
| G05     | in progress | `migration/g05ab-gate5-page`       | 2026-12-25: G05Ab ports the Gate 5 page with its overview card, exports, «Прогноз и факт» and «Источники». The React/Rust journey is identical and 72 paired screenshots are exact; the Gate 1 economics journey is still identical. One open decision: the page when the catalog cannot be read. [Evidence](docs/migration/rust-g05b-forecast-ui.md).                                                                                                                                                                                                       | G05Ac command panel, then the Aladdin block, the 5A funnel and the learning loop.                                                                                                                                                                                                                                                                                                                                                                         |
| G05Ad   | done        | PR #424                            | 2026-12-26: merged the Aladdin forecast, evidence and priority actions. The optimized CI artifact matched 72/72 exact React/Rust screenshot and state pairs. The Aladdin and preceding command journeys and foundation smoke passed. [Evidence](docs/migration/rust-g05b-forecast-ui.md).                                                                                                                                                                                                                                                                    | G05Ae and G05Af shared release verification.                                                                                                                                                                                                                                                                                                                                                                                                              |
| G05Ae   | done        | PR #428                            | 2026-12-26: merged the 5A funnel and stage recommendations, with 64 exact screenshot and browser state pairs and identical behavior. [Evidence](docs/migration/rust-g05b-forecast-ui.md).                                                                                                                                                                                                                                                                                                                                                                    | G05Ag shared business cohorts in Act.                                                                                                                                                                                                                                                                                                                                                                                                                     |
| G05Af   | done        | PR #428                            | 2026-12-26: merged the learning loop and campaign lock, with 68 exact screenshot and browser state pairs and identical behavior. [Evidence](docs/migration/rust-g05b-forecast-ui.md).                                                                                                                                                                                                                                                                                                                                                                        | G05Ag complete Gate 5 page pairs.                                                                                                                                                                                                                                                                                                                                                                                                                         |
| G05Ag   | done        | `migration/g05-confirmed-business` | 2026-12-26: both disclosures use the G04Ag read-only cohort view. X02.2 Gate 5 coverage matched 20/20 unmasked complete-page pairs, including eight expanded business cases. Command, funnel, learning and the real Gate 6 business journey passed. [Evidence](docs/migration/rust-g05b-forecast-ui.md).                                                                                                                                                                                                                                                     | Continue complete-page verification on the other gates.                                                                                                                                                                                                                                                                                                                                                                                                   |
| G04     | in progress | `migration/g04aa-evaluation`       | 2026-12-24: G04Aa types the 17 Gate 4 operations with queries and refreshes; native and Chromium probes pass (72 requests, all operations). [Evidence](docs/migration/rust-g04a-evaluation-contracts.md).                                                                                                                                                                                                                                                                                                                                                    | G04Ab the Gate 4 page with its tool groups, picker, active card and guide.                                                                                                                                                                                                                                                                                                                                                                                |
| G04A    | done        | PR #422                            | 2026-12-26: G04Ab page, tool selection and guides, G04Ac report imports and history. 52/52 page pairs and 60/60 import pairs are exact. Both paired browser journeys and foundation smoke pass. [Evidence](docs/migration/rust-g04b-evaluation-ui.md).                                                                                                                                                                                                                                                                                                       | G04Ad: plan and fact, approved comparisons, Direct goals and landing metrics.                                                                                                                                                                                                                                                                                                                                                                             |
| G04Ad   | done        | PR #430                            | 2026-12-26: verified the plan and fact sections, Direct goal results, and Metrika and Webmaster landing facts. The paired plan-link journey, all 28 visual pairs, and foundation smoke pass. [Evidence](docs/migration/rust-g04b-evaluation-ui.md).                                                                                                                                                                                                                                                                                                          | G04Ae: the campaign registry, landing confirmation, iteration journal and comparisons.                                                                                                                                                                                                                                                                                                                                                                    |
| G04Ae   | done        | PR #433                            | 2026-12-26: matched 32/32 company and product analytical screenshot pairs. The real registry and iteration journey and foundation smoke pass. [Evidence](docs/migration/rust-g04b-evaluation-ui.md).                                                                                                                                                                                                                                                                                                                                                         | G04Af: Search workspace and the exact Direct report link.                                                                                                                                                                                                                                                                                                                                                                                                 |
| G06     | in progress | `migration/g06a-reports-contracts` | 2026-12-25: G06 split into slices. G06a types the 10 Gate 6 operations, the site image and the health probes, with queries and refreshes; native and Chromium probes pass (71 requests, all operations). [Evidence](docs/migration/rust-g06a-report-contracts.md).                                                                                                                                                                                                                                                                                           | G06b the Gate 6 page with «Точка отсчёта».                                                                                                                                                                                                                                                                                                                                                                                                                |
| X02.1a  | in progress | PR #340                            | Dual-origin OAuth return persisted per trusted attempt, with isolated API tests for both origins and invalid origin fallbacks. [Details](docs/integrations/yandex.md).                                                                                                                                                                                                                                                                                                                                                                                       | Verify production OAuth at cutover.                                                                                                                                                                                                                                                                                                                                                                                                                       |
| X02.1.1 | done        | `migration/rust-web-ci`            | 2026-12-22: checksum-pinned tool installer, independent wasm32 check/Clippy, real isolated Axum/PostgreSQL Trunk proxy and standalone configured-origin release. [GitHub run](https://github.com/asyncfinkd/guru/actions/runs/51145582809) passed (10m 9s); both Chromium smoke passes verified 12 routes, 2 redirects, 4 theme states, unique build IDs. Retained artifacts `guru-rust-web-results` and `guru-rust-web-smoke-build`, including SHA-256/gzip metrics. All nine PR333 checks passed.                                                          | X02.1.2 paired React/Rust visual harness and actual migrated product journeys remain open; X02.1a deployment tasks are independent.                                                                                                                                                                                                                                                                                                                       |
| F02.1   | done        | `migration/rust-api-client`        | 2026-12-22: 24 typed operations, 47 schemas (10 shared input DTOs), deterministic Rust generation and CI check. Native and WASM checks/Clippy green; native transport/schema 6/6 and existing domain economics 6/6. Full rebuilt API OpenAPI byte-identical; actual native and WASM journeys on isolated API, 47 requests each cross-/same-origin with credentialed HttpOnly cookies and stale-version rejection. [Generator evaluation and verification](docs/migration/rust-api-contracts.md).                                                             | F02.2 covers remaining 362 operations; F03/F05 use the typed client with runtime API origin.                                                                                                                                                                                                                                                                                                                                                              |
| F02.2a  | done        | `migration/rust-econ-contracts`    | 2026-12-23: seven G01C/F05.2 source and shell operations, 32/386 total. Native and same-/cross-origin WASM (19 requests each), expanded 48-request cache regression and unversioned save race pass. [Contract and reproduction](docs/migration/rust-economics-contracts.md).                                                                                                                                                                                                                                                                                 | G01C/F05.2 consume the typed sources and shell actions. 354 operations remain in F02.2.                                                                                                                                                                                                                                                                                                                                                                   |
| F02.2b  | done        | `migration/rust-g00-company`       | 2026-12-23: 23 G00 company planning, brand and segment operations; 55/386 total. Native actual API and 60-request WASM browser journey pass all operations, conflicts, validation and isolation. [Contract and reproduction](docs/migration/rust-g00-company-contracts.md).                                                                                                                                                                                                                                                                                  | G00 forms consume typed project queries. Remaining G00 offers, keywords, marketing and product panels are separate; 331 F02.2 operations remain.                                                                                                                                                                                                                                                                                                          |
| F02.2c  | done        | `migration/rust-g00-product`       | 2026-12-23: 37 G00 product goal, JTBD, segments/positioning, description, USP, offers and keyword operations; 92/386 total, 176 schemas. Native actual API and same-/cross-origin WASM (81 requests each) pass all operations, conflicts, validation and isolation. [Contract and reproduction](docs/migration/rust-g00-product-contracts.md).                                                                                                                                                                                                               | G00 product panels and shared keyword/offer panels consume typed product/project queries. Company marketing system is a separate increment; 294 F02.2 operations remain.                                                                                                                                                                                                                                                                                  |
| F02.2d  | done        | `migration/rust-g01-contracts`     | 2026-12-23: 21 G01A company demand, product demand and card candidate operations; 113/386 total, 215 schemas. Native actual API and same-/cross-origin WASM (67 requests each) pass all operations, validation and isolation. [Contract and reproduction](docs/migration/rust-g01-demand-contracts.md).                                                                                                                                                                                                                                                      | G01A demand blocks consume typed `company_demand`/`product_demand` queries. Next G01A increment: company/product comparison, target audience, lifecycle save and market (25 operations). G01B site audit is separate; 273 F02.2 operations remain.                                                                                                                                                                                                        |
| F02.2e  | done        | `migration/rust-g01a-rest`         | 2026-12-23: remaining 25 G01A company/product comparison, target audience, lifecycle save and market operations; 138/386 total, 264 schemas. Native actual API and same-/cross-origin WASM (89 requests each) pass all operations, conflicts, validation and isolation. [Contract and reproduction](docs/migration/rust-g01-comparison-contracts.md).                                                                                                                                                                                                        | Every G01A operation is typed; G01A screens consume typed comparison, audience, lifecycle and market queries. G01B site audit and semantics are the next Gate 1 increment; 248 F02.2 operations remain.                                                                                                                                                                                                                                                   |
| F02.2f1 | done        | `migration/rust-g01b-contracts`    | 2026-12-23: full G01B `SiteAudit` read plus 20 product page, service page, card decision and page semantics operations; 159/386 total, 357 schemas. g01_demand now creates its product page with typed `add_product_page`. Native actual API and same-/cross-origin WASM (77 requests each) pass all operations, confirmations, validation and isolation. [Contract and reproduction](docs/migration/rust-g01-site-audit-contracts.md).                                                                                                                      | Product/service page and semantics panels consume the typed `site_audit` query. F02.2f2: the remaining 24 G01B card, category, landing, cookie and Tilda operations; 227 F02.2 operations remain.                                                                                                                                                                                                                                                         |
| F02.2f2 | done        | `migration/rust-f02-2f2`           | 2026-12-23: remaining 25 G01B site audit writes (company cards, cases, hub links, categories, category and landing pages, cookie approval, Tilda codes) with the raw-body image upload; 184/386 total, 368 schemas. Native actual API and same-/cross-origin WASM (104 requests each) pass all operations, validation and isolation. [Contract and reproduction](docs/migration/rust-g01-site-pages-contracts.md).                                                                                                                                           | Every G01B site audit write is typed; G01B screens consume the typed `site_audit` query. The shared `spreadsheet_rows` parser is still untyped and needed for XLS/XLSX imports in G00, G01 and G04; 202 F02.2 operations remain.                                                                                                                                                                                                                          |
| F02.2g1 | done        | `migration/rust-f02-2g`            | 2026-12-23: 16 Gate 0/passport operations (marketing system, passport metrics, Yandex sources, Direct import) with the shared `spreadsheet_rows`; 200/386 total, 441 schemas. OpenAPI had two enums named `Decision`; the legal one is now `LegalDecision` (schema name only). Native actual API and same-/cross-origin WASM (92 requests each) pass; provider paths use a loopback Yandex stub. [Contract and reproduction](docs/migration/rust-g00-passport-contracts.md).                                                                                 | Gate 0 and passport panels consume the typed `marketing_system`, `passport_metrics`, `yandex_sources`, `direct_import` and `webmaster_summary` queries. F02.2g2: 41 traffic readiness (Gate 2) operations; 186 F02.2 operations remain.                                                                                                                                                                                                                   |
| F02.2g2 | done        | `migration/rust-f02-2g2`           | 2026-12-23: all 41 Gate 2 traffic readiness operations; 241/386 total, 598 schemas. OpenAPI published two offset-less `hit_at` times as `date-time`; now plain strings (same JSON). Native actual API and same-/cross-origin WASM (227 requests each) pass all operations, conflicts, validation and isolation; provider paths use the loopback Yandex stub. [Contract and reproduction](docs/migration/rust-g02-traffic-contracts.md).                                                                                                                      | Gate 2 panels consume the typed `traffic_readiness`, `product_traffic` and related queries. Remaining F02.2 operations: 145 (implementation 91, forecasting 18, evaluation 17, reports 10, calendar 6, health 2, site image 1).                                                                                                                                                                                                                           |
| F04.1   | in progress | `migration/leptos-ui-primitives`   | 2026-12-22: shared crate native/WASM Clippy and 4 tests passed. Optimized Trunk fixture with 36 actual React/Rust states (33 exact, 30 same-coordinate RGB delta≤1 pixels independently reproduced in reference), zero unexplained pixels and all tested interactions. React Escape modal focus defect documented, Leptos restores focus per Section 6. [Reproduction and precise evidence](crates/ui/visual/README.md).                                                                                                                                     | F04.1d feature-specific row actions, variants and remaining component states. Parent remains unchecked.                                                                                                                                                                                                                                                                                                                                                   |
| F04.2   | done        | `migration/rust-localization`      | 2026-12-22: pinned Rust i18next; 9,632 native and Chromium WASM reference cases matched. Native/WASM Clippy, API wire tests and Trunk release passed. [Evidence](docs/migration/rust-localization.md).                                                                                                                                                                                                                                                                                                                                                       | Feature components use the existing dictionary; measure localization payload as routes are linked.                                                                                                                                                                                                                                                                                                                                                        |
| F03.1   | done        | `migration/rust-query-cache`       | 2026-12-23: single leptos-fetch cache, session/project/product keys, React retry/stale policies and exact dependencies. Native/WASM Clippy and 2/2 query unit tests passed. Actual Chromium on isolated API (30 requests; exactly one expected 401; zero unexpected HTTP, transport or page errors) covered dedup, scope transitions, real save/invalidation, focus, retry/error retention, GC, both write/read races and logout with pending read. [Design and reproduction](docs/migration/rust-query-cache.md).                                           | F03.2c and F05 consume the shared cache. Typed navigator is one F02.2 increment; 25 typed operations, 60 schemas, 361 operations remain.                                                                                                                                                                                                                                                                                                                  |
| X03.1   | in progress | `migration/overnight-integration`  | 2026-12-26: [React and API inventory reconciled through #416](docs/migration/integration-inventory.md). All 386 operations are generated for Rust and TypeScript. The archived Stage 0 inventory still reproduces exactly.                                                                                                                                                                                                                                                                                                                                   | Verify the actual Gate 4 finance and Gate 5 command targets from Gate 1 and rerun the inventory at the release candidate.                                                                                                                                                                                                                                                                                                                                 |

Use `in progress`, `blocked`, or `done` for task status after taking a task. For
a partially completed feature, add smaller checkboxes beneath its current stage
entry as needed and record the exact next step in this log. If blocked, record
the actual blocker and continue other available work. Keep the parent checkbox
unchecked until all sub-items and their evidence are complete.

## 1. Baseline and scope

The initial inventory was measured against local `origin/main` at
`91c80f38b0df3d96280eaf59742e96264ea1eada` on 2026-12-22. S0.1 reconciled that
inventory against the latest integration revision,
`0757f439681b8b280b9328cd1d8dd28463d22a03` (PR #328), on 2026-12-22. This is the
React/API reference for S0.2 and S0.3. PR #329 (`501256601dbd`) updated the
migration plan without changing the executable reference. The
[full reproducible inventory](docs/migration/react-inventory.md) records every
web file and API operation, the changed files, and the added or changed
contracts. Use the latest intended integration revision when starting future
work. Do not copy the baseline checkout over ongoing work.

| Item                                                              |  Initial baseline | Current reference |
| ----------------------------------------------------------------- | ----------------: | ----------------: |
| Web source files (TS, TSX, CSS, excluding declarations and tests) |               301 |               303 |
| Web source lines                                                  |            84,382 |            85,311 |
| Web test files                                                    |                88 |                89 |
| Web test lines                                                    |            10,685 |            11,099 |
| Files using `useQuery`                                            |               115 |               116 |
| Files using `useMutation`                                         |                51 |                51 |
| OpenAPI version                                                   |             3.1.0 |             3.1.0 |
| API paths / operations / component schemas                        | 329 / 385 / 1,246 | 330 / 386 / 1,248 |
| Documented `If-Match` parameters                                  |                27 |                27 |
| Russian translation leaves                                        |             8,727 |             8,751 |

The committed React router defines `/login`, `/register`, the authenticated
projects list `/`, `/projects/$projectId` (redirects to Starting Point),
`/projects/$projectId/passport`, and `/projects/$projectId/gates/$gateSlug`. The
latter dispatches all seven canonical gates, with `calendar` redirecting to the
Implementation gate at `#marketing-calendar`. Navigator is enabled inside the
project layout. These paths, the 89 unit/component test files, and the two
executable Playwright journeys are part of the reference. The latest changes add
exact Direct report deep links, shared business-period selection and
campaign-filtered business/finance views (G04/G06). No Rust UI has been
implemented or visually verified in S0.1.

Scope includes every shipped route, gate, company and product workflow,
integration control, table, chart, import/export, error and empty state,
interaction, accessibility behavior, and existing browser test. The browser
remains an SPA. Treat the current React application as the executable behavioral
and visual reference, and domain documentation as the authority for business
rules. Resolve differences against current API behavior and the relevant
business documentation. Preserve current users, organizations, projects,
credentials, history, and PostgreSQL data through cutover.

## 2. Technology decisions

| Concern               | Selection and implementation notes                                                                                                                                                |
| --------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Application framework | Leptos 0.8 stable family, client-side rendering, real HTML DOM                                                                                                                    |
| Routing               | `leptos_router`, typed parameters, links, nested layouts and URL search/hash                                                                                                      |
| Build                 | Trunk for development and initial static production build, Tailwind CLI, Cargo workspace. Evaluate `cargo-leptos`/WASM splitting if the initial payload requires route splitting. |
| Server state          | `leptos-fetch` 0.4.x (Leptos 0.8 compatibility), one query client per authenticated application context                                                                           |
| Local state           | Leptos signals, memos, actions and `reactive_stores` with keyed fields                                                                                                            |
| Browser utilities     | `leptos-use`, `gloo` utilities, `web-sys`, `wasm-bindgen`, `wasm-bindgen-futures` with only needed features                                                                       |
| Wire contract         | Existing Utoipa OpenAPI 3.1, Rust typed client, shared DTO/domain crates where suitable                                                                                           |
| HTTP                  | `reqwest` with WASM-compatible features and credentialed browser fetch, or `gloo-net` for browser-specific operations                                                             |
| Data                  | `serde`, `serde_json`, `uuid`, `chrono`, `rust_decimal` with the existing wire semantics                                                                                          |
| UI                    | Existing GURU design tokens, Tailwind CSS 4 and own reusable components. Evaluate SingleStage or Leptix for individual difficult primitives.                                      |
| Data tables           | Semantic HTML tables, typed row/column models, `leptos-struct-table` when virtualization or pagination fits an actual screen                                                      |
| Localization          | Existing `packages/content/locales/ru.json`, pinned Rust `i18next` library; maintain i18next interpolation/plural behavior                                                        |
| Charts                | Existing chart design and data semantics rendered using accessible HTML/SVG with Rust, browser integration where measurement requires it                                          |
| Errors                | Typed error enums and contextual `Result`, root and local error boundaries, structured tracing and browser diagnostics                                                            |
| Testing               | Rust unit tests, `wasm-bindgen-test` for browser primitives, current Playwright suites and visual/browser regression tests                                                        |
| Deployment            | Static build on the current nginx-based deployment with current Axum API and PostgreSQL                                                                                           |

Pin verified, mutually compatible releases in the workspace manifest and
`Cargo.lock`. Check stable compiler and `wasm32-unknown-unknown` compatibility
before adding dependencies. Leptos 0.9 and Dioxus 0.8 prereleases are outside
the initial selection. Keep the app and UI code readable, use ordinary Rust
before introducing custom macros or additional framework abstractions, and
preserve the existing user-facing design rather than introducing a new component
library's default theme.

References for agents implementing the stack:

- [Leptos Book](https://book.leptos.dev/) and
  [stable releases](https://github.com/leptos-rs/leptos/releases)
- [Leptos router](https://book.leptos.dev/router/16_routes.html),
  [WASM size and lazy loading](https://book.leptos.dev/deployment/binary_size.html),
  [Trunk](https://github.com/trunk-rs/trunk)
- [Leptos Fetch](https://docs.rs/leptos-fetch/latest/leptos_fetch/),
  [Reactive Stores](https://docs.rs/reactive_stores/latest/reactive_stores/),
  [Leptos Use](https://docs.rs/leptos-use/latest/leptos_use/)
- [SingleStage](https://singlestage.doordesk.net/),
  [Leptix](https://leptix.rantai.dev/),
  [Leptos Struct Table](https://docs.rs/leptos-struct-table/latest/leptos_struct_table/)
- [OpenAPI Generator Rust client](https://openapi-generator.tech/docs/generators/rust/),
  [reqwest WASM request credentials](https://docs.rs/reqwest/latest/wasm32-unknown-unknown/src/reqwest/wasm/request.rs.html),
  [Gloo Net](https://docs.rs/gloo-net/latest/gloo_net/)
- [Leptos i18n](https://docs.rs/leptos_i18n/latest/leptos_i18n/),
  [Tailwind source detection](https://tailwindcss.com/docs/detecting-classes-in-source-files),
  [wasm-bindgen browser tests](https://wasm-bindgen.github.io/wasm-bindgen/wasm-bindgen-test/browsers.html)

## 3. Repository layout and ownership

Build the new app alongside `apps/web` so original and new builds can run
against the same API. The following layout is the initial target. Keep the crate
and source boundaries small and adapt directory details to the implemented
interfaces.

```text
apps/
  web/                 # React reference during migration
  web-rs/
    Cargo.toml         # guru-web
    Trunk.toml
    index.html
    src/
      main.rs
      app.rs
      router.rs
      i18n.rs
      styles.css
      queries/
      forms/
      browser/
      routes/
      features/
        gates/
        starting_point/
        analytics/
        traffic/
        implementation/
        evaluation/
        forecasting/
        reports/
        navigator/
        passport/
crates/
  domain/             # existing pure domain rules
  contracts/          # guru-contracts, WASM-safe wire DTOs where shared/generated
  api-client/         # guru-api-client, transport and typed operations
  ui/                 # guru-ui, reusable Leptos components
  http/               # existing Axum API
  db/                 # existing database code
  auth/               # existing authentication
  integrations/       # existing provider integrations
  jobs/               # existing background jobs
packages/
  content/locales/ru.json
  api-client/openapi.json
```

Dependency direction is
`guru-web -> guru-ui + guru-api-client + guru-contracts + selected pure domain modules`.
`guru-http` may also use `guru-contracts`. Keep `guru-contracts` independent of
Axum, Tokio, SQLx, browser types, credentials, and server internals. Use
native-only and WASM-only Cargo feature gates where a shared crate genuinely
requires platform-specific code. Verify that `cargo test --workspace` on native
and the WASM target both work. Avoid pulling the complete backend or unnecessary
domain/HTML parsing machinery into the browser.

## 4. API client and contract strategy

Existing sources are `crates/http/src/openapi.rs`, `crates/http/src/routes/`,
`crates/http/src/error.rs`, `packages/api-client/openapi.json`,
`packages/api-client/src/index.ts`, `apps/web/src/lib/api.ts` and
`docs/TECH.md`.

1. Evaluate reproducible Rust code generation against the actual OpenAPI 3.1
   document. Start with OpenAPI Generator's Rust client. Compare another
   maintained 3.1-capable generator if the first fails to represent the schema
   or WASM transport. Progenitor's 3.0 assumptions need explicit verification
   before use. Verify all 386 operation IDs, 37 `oneOf`, 6 `allOf` top-level
   schemas, nullable fields, maps, UUIDs, numbers encoded as strings, and binary
   media. Regeneration must be deterministic and checked by CI. Generated code
   may be split into modules to keep builds manageable.
2. Prefer reusing existing Rust DTOs for endpoints where sharing is
   straightforward. Move only wire-safe types into `guru-contracts`, with
   appropriate Serialize/Deserialize derives and the existing schema names. Keep
   the emitted OpenAPI contract compatible. Avoid a mass rewrite of backend
   routes just to share a type. Generate the remainder from the contract while
   retaining one authoritative wire representation per operation. Fix generator
   errors through explicit mapping, template settings or a narrowly scoped typed
   adapter. Record such decisions in the contract workstream.
3. Provide a central client configured by runtime/build-time API origin. Every
   operation uses typed request and response data, including typed
   path/query/header parameters, and a typed `ApiError` exposing HTTP status,
   server error code/message/details/retry delay and transport/decoding
   failures. Keep cookies and current logout and auth redirect behavior.
   Production currently uses separate `guru.shamiladze.com` and
   `guru-api.shamiladze.com` origins and the API's existing CORS configuration.
   Development proxies `/api` and `/healthz` to the local API. Use credentialed
   fetch in both configurations and retain HttpOnly session semantics.
4. Verify 200/201/204, 401, 403, 404, 409, 422, 429 and server errors. Preserve
   JSON envelopes, empty bodies, text/CSV exports, binary upload/download,
   content-type and filename handling, cancellation, and URL encoding. Confirm
   optimistic concurrency (`If-Match`) against the real backend. Shared types
   alone do not replace wire-contract tests.
5. Initial usable client must cover login, logout, `me`, projects, project
   details, gate definitions, sidebar, catalog, product selection and Unit
   Economics. Expand remaining operations in independent groups as feature
   agents need them. Each generated or shared operation must compile for WASM,
   and each user path must exercise the real API. Keep the existing `pnpm gen`
   contract check while React remains available and add a Rust generation/check
   command.

## 5. Query state, forms and save behavior

Read `apps/web/src/main.tsx`, `apps/web/src/lib/api.ts`,
`apps/web/src/lib/autosave.ts`, all feature-specific `*-query.ts` files and
`features/analytics/unit-economics-autosave.ts` before implementing common
interfaces.

### Server state

- Provide one shared `QueryClient` in application context. Define typed query
  scopes and keys for `me`, project list, project details, profile, catalog,
  sidebar, selected product, navigator and feature data.
- Preserve the existing default stale interval (30 seconds),
  refetch-on-window-focus, `me` lifetime (5 minutes) and long-lived gate
  definitions. Provide deduplication, loading/refresh/error state, retry policy
  and garbage collection. Use `leptos-fetch` for this and add integration
  behavior only where its public API lacks a required GURU capability.
- Scope every project/product query with the relevant IDs. Enable dependent
  queries only when their required parameters exist. Late data from a previous
  product, project or user must never appear in the current selection. Reset
  private cached state at logout or account change.
- Centralize mutation-triggered invalidation. In the current React root, every
  successful mutation refreshes sidebar queries. Maintain this rule and the
  specific dependent invalidations in existing feature query files. Support
  project-level invalidation, exact refresh, and version-aware cache updates.
  Avoid unnecessary refetch storms.
- Preserve data during background refresh where the existing UI does.
  Distinguish initial pending, refreshed data, mutation pending, retriable
  errors and empty results. Keep saved versions monotonic when responses arrive
  out of order.

### Editable state and autosave

- Use typed draft/view models, local signals/stores and pure functions for
  calculations and conversion. Editable field state has to represent incomplete
  text (empty, `-`, comma decimal, in-progress typing) until validated. Preserve
  the existing decimal parser and null semantics. Use `Decimal` for financial
  values per `docs/TECH.md`.
- Provide reusable serialized saves, version tracking, debouncing, errors and
  conflict handling. A save for an aggregate must send the version from the
  latest successful prior save. Keep the latest draft while an earlier request
  is in flight. Handle failures, retries and navigation without losing edits or
  rolling back newer data.
- Port Unit Economics draft behavior exactly from its reference and test. Drafts
  are scoped by tab/session, user, project and product. Reconcile recovered
  drafts with the server and keep a conflicting draft available for JSON export;
  do not silently overwrite a different tab's confirmed data. Do not use a
  workspace-wide browser storage blob.
- Use stable keys for editable lists and rows, including unsaved entries. Keep
  focus/cursor, disclosure, selection and typed values through rerenders and
  server refresh. Use explicit state transitions where asynchronous paths
  compete. Any cancellation of a request must distinguish local cancellation
  from whether the server already committed the operation.
- Preserve permission checks, form submission with keyboard, field-level server
  validation, save indicators and user-facing Russian error messages. Trigger
  import/export and long-running jobs from existing API contracts. Keep
  source/evidence confirmation workflow and readiness values
  server-authoritative.

## 6. Shared UI foundation

### Mandatory 1:1 visual parity

The frontend migration has a strict visual parity requirement. Every Rust screen
and component must reproduce the existing GURU React frontend 1:1. The current
React build at the agreed integration revision is the visual reference for each
slice. Carry its exact DOM semantics, CSS classes, design tokens, assets and
layout rules into Leptos wherever practicable. The implementation technology may
change. The appearance and interaction design must match the reference.

This requirement applies to every route and gate, the project shell, sidebar,
header, login/register, company and product selectors, navigator, passport,
reports, cards, forms, interactive tables, charts, dialogs, popovers, tooltips,
notifications, disclosure panels and all shared components. Preserve the
reference typography, font weights, sizes, line heights, colors, borders, radii,
shadows, spacing, padding, alignment, column widths, density, icon shapes/sizes,
scrollbars, responsive breakpoints, wrapping, overflow, sticky positioning,
animations and focus/hover/active/disabled styles. Preserve exact Russian
wording, ordering and hierarchy, both Light and Dark themes, and all loading,
empty, error, validation, saved, conflict and expanded/collapsed states. Reuse
existing assets and CSS, and port existing interactions as closely as possible.

- Capture the reference screenshot before implementing each visual slice and
  compare it with the Rust build after implementation. Use the same browser and
  browser version, viewport, device scale factor, fonts, theme, fixture data,
  route, selected product, scroll position and interaction state. Test at the
  existing supported desktop and narrow viewport widths.
- Build a reusable Playwright visual-regression harness that runs both frontends
  on isolated equivalent test fixtures. Record paired screenshots and pixel
  diffs for representative views and all distinct component states. Capture the
  full page plus relevant component-level or scrolled views where the page is
  larger than the viewport.
- Require zero intentional or unexplained visual differences. Make the
  comparison deterministic by freezing time, stabilizing fixtures and waiting
  for fonts/data/animations. Where browser rendering produces minor
  nondeterministic pixel differences, document the exact source and narrowly
  scope the comparison allowance. Never mask layout, content, spacing or styling
  differences or use a blanket tolerance to hide regressions.
- Correct visual discrepancies before completing the slice. An existing
  screenshot or a new Rust baseline alone is insufficient proof of equivalence.
  If the current React design changes during migration, update the reference to
  the integration revision and verify both implementations against it.
- Use third-party primitives solely as implementation building blocks where
  their rendered output can be made identical to GURU. Retain the GURU styles
  and actual UI behavior. Any intentional visual change requires a separate
  product/design decision outside this migration.

### Component implementation

Reference `apps/web/src/components/ui/index.tsx`, `components/ui/popover.tsx`,
`components/disclosure.tsx`, `components/new-version.tsx`, `styles.css`,
`index.html`, `lib/theme.ts`, `routes/app-header.tsx` and
`routes/project-layout.tsx`.

Implement current primitives with stable public props and semantic HTML: Button
and variants, FieldShell, TextField (including growing text behavior), TextArea,
Select, checkbox, Card, status badges, error/pending states, disclosure, dialog,
popover, tabs, tooltip, list/row actions, confirmation, and table primitives.
Inventory the actual current exports and usages before choosing signatures. Use
existing GURU classes and colors. Status colors have their existing semantics.
Preserve the ability to compose primitives in feature components, including
attribute forwarding and accessible names.

- Copy existing Tailwind tokens and dark mode CSS as the initial stylesheet.
  Configure Tailwind `@source` for the Rust app and UI crate, including all Rust
  files containing utility classes. Static class mappings or explicit source
  definitions are necessary for generated/dynamic classes. Keep the `guru:theme`
  preference and first-paint theme initialization.
- Follow HTML browser semantics and the existing accessibility rules. Implement
  focus trapping/return, Escape and outside-click handling, keyboard navigation,
  disabled states, labelled controls and ARIA associations where relevant. Check
  zoom, small screens and overflow on dense tables.
- Keep every displayed string in the existing Russian translation dictionary,
  including interpolation, plural forms and dynamic names. Test representative
  plural and interpolation variants from the current i18next JSON. Use the
  pinned Rust `i18next` adapter for existing dynamic keys, plurals and arrays.
  Avoid duplicate translation files and do not rewrite wording during migration.
  Load large gate dictionaries separately if initial WASM payload warrants it.
- Preserve URL navigation, anchors, back/forward, redirects, project selection,
  sidebar hierarchy, loading and unavailable states. Use `GateSlug` and the
  documented legacy/display-number mapping. Preserve existing route and hash
  contracts, especially the Calendar redirect into Implementation.
- Keep the existing `/version.json` behavior. Emit a unique build ID per build
  in the application and manifest. Check immediately, periodically while visible
  (30-second interval), and on focus/visibility/online. Handle failed lazy
  chunks if split. Preserve pending mutation/debounce grace and draft safeguards
  before reload.

## 7. Execution workstreams

Use this list as the task queue. The coordinator can assign every independent
task to a separate agent/worktree and start tasks as soon as the relevant shared
interface is present. Start baseline inventory, client, app shell, UI
primitives, model/test migration and CI work concurrently. Feature agents can
inventory and port pure model functions, tests, and HTML component structure
while shared interfaces are being landed. Keep shared ownership clear and
resolve API changes with the owning agent. Avoid duplicating the query client or
UI framework privately within each feature.

For every workstream, track each current source file as ported, covered by an
equivalent shared implementation, or intentionally removed with a documented
equivalent outcome. Use the current test inventory as the parity checklist, not
just the headline counts from Section 1. Keep changes scoped to the task, with
small reviewable commits and runnable tests. Report any missing dependency and
continue independent work.

| ID   | Owner scope                                                                      | Dependencies for end-to-end integration   | Deliverable                                                                                                                                           |
| ---- | -------------------------------------------------------------------------------- | ----------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| F01  | App/build foundation (`apps/web-rs`, workspace, routing/context)                 | —                                         | WASM SPA, login/projects/project shell, dev proxy, Tailwind pipeline, build ID, integration entry points                                              |
| F02  | API contract/client (`crates/contracts`, `crates/api-client`)                    | —                                         | Reproducible typed WASM client, error and cookie handling, real GURU API tests, remaining operation groups                                            |
| F03  | Shared query/form state (`queries`, `forms`, `browser`)                          | F01/F02 minimal API                       | Scoped queries, invalidation and mutation handling, serial autosave and draft recovery incl. Unit Economics scenario                                  |
| F04  | UI + i18n (`crates/ui`, styles, localization)                                    | F01 minimal app                           | Port shared design primitives, Russian locale handling, dark mode and accessibility                                                                   |
| F05  | Auth, Projects, Shell and Gates (`routes`, `features/gates`)                     | F01–F04 interfaces                        | Complete login/register/logout, auth routing, project list and selection, gate sidebar, product selection, exports and anchors                        |
| G00  | Starting Point (`features/starting-point`)                                       | F02–F05 interfaces                        | Complete Gate 0 for company/product                                                                                                                   |
| G01A | Analytics demand, comparison, audience and lifecycle                             | F02–F05 interfaces                        | Demand/Wordstat, product/company comparison, audience, customer lifecycle, market assessment, import and related interactions                         |
| G01B | Analytics site audit                                                             | F02–F05 interfaces                        | All site-audit blocks, category/product/service pages, Tilda, media, semantic/text checks and confirmations                                           |
| G01C | Analytics Unit Economics                                                         | F02–F05 interfaces, F03 autosave          | Calculator and view-model tests, draft recovery, concurrent-tab and failed-save scenarios                                                             |
| G02  | Traffic readiness (`features/traffic`)                                           | F02–F05 interfaces                        | Marketing channels, Metrika/Webmaster/Direct connectivity, product and company readiness, checks and confirmations                                    |
| G03A | Implementation marketing and content (`features/implementation`)                 | F02–F05 interfaces                        | Marketing logic, messaging, creative material, content-plan/calendar, company blog, order limits and other non-ad-specific blocks                     |
| G03B | Implementation ads and launch (`features/implementation`)                        | F02–F05 interfaces                        | Company/product launch, paid plan, Search/RSYA/VK, groups, links, comparisons, strategy, drafts, launch status and associated controls                |
| G04  | Evaluation (`features/evaluation`)                                               | F02–F05 interfaces                        | Imports and exports, periods and reports, confirmed business, plan/fact, analysis and tool workspaces, source facts and iteration comparisons/journal |
| G05  | Forecasting (`features/forecasting`)                                             | F02–F05 interfaces                        | Sources and baselines, campaign forecast lock, funnel, company command/Aladdin, learning, targets, priorities and supporting models                   |
| G06  | Reports (`features/reports`)                                                     | F02–F05 interfaces                        | Full Gate 6 report views, period facts, formatting, exported content and status                                                                       |
| X01  | Navigator and Passport (`features/navigator`, `features/passport`)               | F02–F05 interfaces                        | Catalog goal routes, readiness, step links, quick routes, project details, metrics, catalog actions and company/product contexts                      |
| X02  | CI, parity harness, deployment (`.github/workflows`, `deploy`, `justfile`, docs) | F01 minimal app, all features for cutover | Repeatable builds, contract/test checks, both frontends runnable, parity results, bundle measurements and reversible release                          |
| X03  | Integration coordinator                                                          | All workstreams                           | Reconcile source inventory, merge and test slices, follow API/schema changes, resolve cross-feature behavior, readiness and production cutover        |

G01A/B/C and G03A/B should assign files explicitly before edits in their shared
feature directories. The owner of a gate page (`gate1-page`, `gate3-page`)
integrates subcomponents as they land. Further split any large task by stable
component/module boundaries where agents are available.

### Gate and feature reference map

| Existing feature folder | Files including tests at baseline | Domain source and important behavior                                                                                                         |
| ----------------------- | --------------------------------: | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `starting-point`        |                                37 | `docs/domain/01-gates-0-2.md`, product/company selection, profiles, foundation, goals, product description, offers/USP, strategy and history |
| `analytics`             |                                68 | Same domain document, demand, target audience, audit/evidence and economics                                                                  |
| `traffic`               |                                52 | Same domain document + `docs/integrations/yandex.md`, traffic readiness and source state                                                     |
| `implementation`        |                                88 | `docs/domain/02-gates-3-5.md` and `03-calendar-reports-tools.md`, delivery, ads, campaign/group/creative workflows and calendar              |
| `evaluation`            |                                35 | `docs/domain/02-gates-3-5.md`, report imports, confirmed metrics, source comparisons and business decisions                                  |
| `forecasting`           |                                27 | Same domain document, period math, forecasts, frozen snapshots, learning, priorities                                                         |
| `reports`               |                                15 | `docs/domain/03-calendar-reports-tools.md`, period/report attribution and exports                                                            |
| `gates`                 |                                 8 | `docs/domain/00-gates-overview.md`, shared exports/anchors/workflow grouping                                                                 |
| `navigator`             |                                15 | `docs/domain/05-navigator.md` and `navigator-spec.md`, goal catalog and route navigation                                                     |
| `passport`              |                                18 | `docs/domain/01-gates-0-2.md` and actual Passport components/API                                                                             |

For every gate, inspect [the live inventory](docs/domain/04-live-inventory.md)
and current React source, including the corresponding `.test.ts`/`.test.tsx`
files. Use gate slugs `starting-point`, `analytics`, `traffic-readiness`,
`implementation`, `evaluation`, `forecasting`, `reports`. Calendar is embedded
in Implementation. `GateSlug` is the canonical identifier. Use display numbers
only for presentation.

## 8. Implementation procedure for feature agents

1. Read the workstream, current feature directory, tests, relevant domain
   sections and API specs. Identify source endpoints, project/product scopes,
   dependent data, client state, mutations, drafts, UI and translations. Capture
   current reference screenshots for every visual slice and run relevant React
   scenarios against the isolated test backend.
2. Port pure view models, parsers, formatting, calculations and tests first.
   Reuse verified functions from `guru-domain` for domain computations. Keep
   UI-only transformations in ordinary testable Rust modules. Maintain the
   existing behavior for null/missing/zero, decimal rounding, time zones,
   confirmed/unconfirmed evidence and dates.
3. Build Rust UI components with shared primitives and typed client/query
   interfaces. Preserve 1:1 visual parity, selector semantics, roles, labels,
   anchors, deep links, focus and input behavior. Use existing translation keys
   and content. Capture current API calls and compare with the new
   implementation.
4. Wire the slice into the route/page, verify real backend requests, reload
   persistence, company/product context, unavailable/empty/error cases, and
   relevant concurrent edit paths. Confirm invalidation updates sidebar and
   downstream views after successful writes. Test read and write behaviors with
   isolated data.
5. Run relevant native tests, WASM compile/build, existing equivalent browser
   scenarios and updated/new tests covering the slice. Run paired React/Rust
   visual comparisons for the assigned slice and resolve every unexplained
   difference. Record the source-file inventory, tests performed,
   screenshot/diff artifacts and known gaps with file paths. Mark the task ready
   for integration when its entire assigned user workflow and 1:1 visual parity
   are verified.

### Reference entry points

- React routes: `apps/web/src/router.tsx`, `routes/gate-page.tsx`,
  `routes/project-layout.tsx`, `routes/projects-page.tsx`,
  `routes/auth-pages.tsx`, `routes/app-header.tsx`.
- Root state/queries: `apps/web/src/main.tsx`, `lib/api.ts`, `lib/autosave.ts`,
  `lib/product-selection.test.tsx`, `lib/editable-list-keys.ts`,
  `lib/list-keys.ts`.
- API: `packages/api-client/openapi.json` and `src/index.ts`; use `pnpm gen`
  after a legitimate endpoint contract change.
- Current source tests: `apps/web/src/**/*.test.ts` and `*.test.tsx`.
- Current browser journeys: `apps/web/e2e/gate-journeys.mjs` and
  `apps/web/e2e/unit-economics-autosave.mjs`.
- Current build/pipeline: `apps/web/vite.config.ts`, `deploy/deploy.sh`,
  `deploy/nginx-guru.conf`, `.github/workflows/ci.yml`,
  `.github/workflows/e2e.yml`.

## 9. Development and verification

Establish a repeatable local setup in F01/X02. Commands below express the
intended interface and use the proposed crate name; add the
scripts/configuration as part of those workstreams. Pin tooling, keep the Cargo
and WASM checks reproducible, and use existing local development conventions. An
example isolated stack based on `docs/TECH.md`:

```bash
rustup target add wasm32-unknown-unknown
pnpm install --frozen-lockfile
pnpm --filter @guru/web exec playwright install --with-deps chromium
docker compose up -d --wait postgres
docker compose exec -T postgres createdb -U guru guru_rust_web_e2e
```

Run the current API with a dedicated database and test cookie configuration:

```bash
DATABASE_URL=postgres://guru:guru@127.0.0.1:5432/guru_rust_web_e2e \
  GURU_BIND=127.0.0.1:58137 GURU_ALLOW_SIGNUP=true GURU_COOKIE_SECURE=false \
  cargo run -p guru-api -- serve
```

Start the Rust frontend (`apps/web-rs` directory) with a proxy to that API using
the installed, pinned Trunk and Tailwind tooling. The production API origin must
be configurable independently from the local proxy. For example, the F01
implementation should make the following equivalent command work:

```bash
GURU_API_URL=http://127.0.0.1:58137 node scripts/trunk.mjs serve --address 127.0.0.1 --port 5187
```

Run the React counterpart separately with another local frontend port and
equivalent fixture setup when comparing results. Use the same API version for
both frontends and equivalent fresh data. For tests that mutate records, create
independent projects or use isolated databases. Agents should use distinct
databases and ports for concurrent E2E jobs. Do not run mutation fixtures
against production.

Run the Cargo validation commands from the workspace root as the crates become
available:

```bash
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo check --locked --target wasm32-unknown-unknown -p guru-web
cargo clippy --locked --target wasm32-unknown-unknown -p guru-web -- -D warnings
```

Run a release build using the new frontend's build definition (initially
`node scripts/trunk.mjs build` from `apps/web-rs`). Use `wasm-bindgen-test` via
`wasm-pack test --headless --chrome` or a configured wasm-bindgen runner for
browser-specific Rust integration tests. Keep native unit tests free of browser
runtime dependencies. Add `just` targets or an equivalent simple documented
entry point for dev, build, client generation, native/WASM tests and browser
journeys.

The existing Playwright scripts accept `GURU_JOURNEY_ORIGIN`, making it possible
to target Rust with the original executable scenarios:

```bash
GURU_JOURNEY_ORIGIN=http://127.0.0.1:5187 pnpm --filter @guru/web test:journeys
GURU_JOURNEY_ORIGIN=http://127.0.0.1:5187 pnpm --filter @guru/web test:unit-economics-autosave
```

Preserve or migrate the scripts to a shared E2E location with a compatible
command and keep testing React during coexistence. Port behavior assertions, not
implementation-specific React internals. Add equivalent tests where existing
test selectors depend on implementation details. Use current names/roles and
compatible anchors; do not weaken assertions to make a port pass. The existing
two-path journeys cover all gates, returning to a product, a control product,
history, reload, sidebar state and backend writes. The autosave script checks
concurrent tabs, reload and a failed request. Run both against the Rust build
and keep their result/log artifacts. Supplement them with targeted tests for
provider-connected fixtures and any uncovered shipped workflows. Cover
authentication/authorization, CSV/binary uploads/downloads, delayed replies,
conflicts and validation errors. Backend API/integration tests remain
applicable.

## 10. Performance and quality

Establish baseline measurements on the current production-style React build and
compare equivalent Rust builds with the same API fixture, browser version,
viewport and network conditions. Capture compressed initial assets (JavaScript +
WASM + CSS), usable login/projects time, route navigation, request count,
largest gate-table rendering, input latency, memory, and browser console errors.
Existing CI checks initial JavaScript under 300 KiB gzip, so retain that React
check during the transition and add a combined initial WASM/JS budget based on
the measured Rust shell. Publish the new baseline with justification and
investigate material regressions. Confirm realistic browser results instead of
assuming Rust/WebAssembly is inherently faster.

- Keep release optimizations scoped to the web build. Measure
  `opt-level = "s"`/`"z"`, LTO, stripping and `wasm-opt` with actual release
  bytes and latency before selecting settings. Do not alter backend release
  behavior just to optimize WASM.
- Enable only needed crate features and browser bindings. Inspect
  `cargo tree --target wasm32-unknown-unknown`, remove unnecessary server
  dependencies, and use `twiggy` or equivalent when investigating binary size.
  Preserve production diagnostics with working panic/error reporting and
  suitable build identifiers.
- Start with a Trunk CSR build. If the combined initial payload becomes
  excessive, evaluate Leptos lazy routes/functions and the
  `cargo-leptos --split` build path. Keep baseline and split measurements and
  verify production asset loading, old-build behavior, and deployment. Use
  distinct gate navigation components for lazy-loading boundaries where
  beneficial while keeping public URLs compatible.
- Use reactive stores/keyed lists so edits update affected fields and rows. Use
  virtualization for genuinely large row sets while retaining keyboard access
  and editable cell state. Preserve scrolling, responsive layouts and native
  accessibility. Measure before introducing complex caching or virtualization
  where existing tables are small.
- Keep `cargo fmt`, `clippy -D warnings`, contract regeneration, native tests,
  WASM build, browser tests and current quality/security CI checks green. Add a
  dedicated Rust frontend CI job and use dependency caching keyed by
  target/toolchain and lockfile. Continue security auditing for relevant Rust
  and remaining build/test dependencies.

## 11. Rollout and deployment

Current deployment is described by `docs/DEPLOY.md`, `deploy/deploy.sh` and
`deploy/nginx-guru.conf`. The existing nginx serves `/var/www/guru` with SPA
fallback and immutable `/assets/` files. The API is served on its own origin via
nginx and systemd. The Rust build can be served as static artifacts on the same
infrastructure.

### Frontend domains and current server layout

The owner has selected two web domains on 2026-12-22. Use the existing VPS,
nginx, Axum service and PostgreSQL. WebAssembly runs in the browser, so Rust is
a static deployment. The following server configuration is already in place.

| Domain                    | Runtime / purpose                                                                       | nginx root                        |
| ------------------------- | --------------------------------------------------------------------------------------- | --------------------------------- |
| `guru.shamiladze.com`     | New Rust frontend; temporary redirect to old until the first complete Rust build exists | `/var/www/guru-rust`              |
| `old.guru.shamiladze.com` | Existing React application and visual/behavior reference                                | `/var/www/guru`                   |
| `guru-api.shamiladze.com` | Shared Axum API                                                                         | Reverse proxy to `127.0.0.1:8081` |

There is no separate Rust preview hostname. The main domain is reserved for Rust
immediately. Publish the first verified Rust build at that domain when
available, while the React domain remains available for full existing
functionality and 1:1 comparison. Stage 5 measures final product acceptance and
retirement of obsolete source/tooling, after all feature slices pass.

### Server handoff (implemented 2026-12-22)

- Cloudflare A record `old.guru.shamiladze.com` points to `13.140.172.130`, DNS
  only. The existing main/API records are retained. The nested old host has an
  independent Let's Encrypt public certificate, installed via HTTP-01 webroot
  `/var/www/guru-acme`. Its nginx site is `/etc/nginx/sites-available/guru-old`,
  enabled through `sites-enabled`.
- React is served unmodified from `/var/www/guru`, currently build
  `0757f439681b-mxyzrj0i`; existing `deploy/deploy.sh` still publishes React to
  that directory, so subsequent React releases are served by the old domain.
- The TLS server block for `guru.shamiladze.com` in
  `/etc/nginx/sites-available/guru` serves `/var/www/guru-rust`. That directory
  has been created and initially contains no Rust build. nginx redirects HTML
  routes to `https://old.guru.shamiladze.com$request_uri` via a temporary
  no-store 302 while either `index.html` or `version.json` is missing. This
  preserves deep links/query strings. Publish both files with complete assets
  and the redirect ceases automatically. Existing React `/assets/` requests on
  the main domain fall back to `/var/www/guru` for already-open tabs, and the
  version manifest falls back to the old build until a Rust manifest exists.
- First Rust foundation release is live as of 2026-12-22. Build
  `4d18c8e1e6ff-mxz3r6vn-f9ee886a` was compiled from main commit `4d18c8e1e6ff`
  with `GURU_WEB_API_ORIGIN=https://guru-api.shamiladze.com` and
  `node scripts/trunk.mjs build`. Artifacts are stored at
  `/var/www/guru-rust-releases/4d18c8e1e6ff-mxz3r6vn-f9ee886a`, and
  `/var/www/guru-rust` is the active symlink. Both index and version manifest
  are present, so nginx serves Rust directly. Verified the existing foundation
  smoke test locally and publicly (12 routes, two redirects, four theme states);
  public WASM is served with the correct MIME type. This is the F01 foundation
  marker, and actual user workflows still need the F05 and feature workstreams.
  React remains available at old. Future releases should populate a new release
  directory, verify it and atomically replace the active link. The existing
  React deploy target stays independent.
- `/etc/guru/guru.env` includes both origins in `GURU_CORS_ORIGINS` and sets
  `GURU_WEB_ORIGIN=https://old.guru.shamiladze.com` during the initial
  transition. The API was restarted and `/readyz` and public `/healthz` returned
  `ok`.
- Verified `nginx -t`, HTTPS 200 on the old login route and CSS/JS assets,
  primary 302 preserving the full path and query through Cloudflare, previous
  asset fallback on primary, API auth unauthenticated 401 and credentialed
  preflight from old including `If-Match`. Public DNS resolvers (Cloudflare and
  Google) returned the new IP; the VPS's pre-existing negative DNS cache can
  temporarily require
  `curl --resolve old.guru.shamiladze.com:443:13.140.172.130`.
- A headless Chromium smoke test with the new DNS address explicitly resolved
  followed the main-domain redirect to the React login page (HTTP 200), rendered
  the login form, received the expected API 401 with the old-origin CORS header,
  and recorded zero page errors. All current React asset URLs also returned HTTP
  200 on the main domain.
- Backup files exist at `/etc/nginx/sites-available/guru.before-rust-frontend`
  and `/etc/guru/guru.env.before-rust-frontend`. Preserve their restricted
  permissions. Authenticated login/OAuth flows and actual Rust release
  publication remain to be verified. No Rust application build was present at
  infrastructure setup time.

### Deployment requirements and next actions

- The independent frontend-only Rust deployment command is
  `just deploy-rust-web` (see [Deployment](docs/DEPLOY.md)). It builds, stages,
  verifies and atomically activates a versioned artifact at
  `/var/www/guru-rust`. The current React deploy remains separate, and retained
  fingerprinted assets remain accessible through subsequent Rust releases and
  React fallback. The repository nginx snippets and release lifecycle were
  verified against an actual foundation build in temporary local directories.
  Production activation of subsequent accepted builds and authenticated workflow
  verification remain separate rollout steps.
- Both frontend builds use `https://guru-api.shamiladze.com` for requests. The
  existing `GURU_CORS_ORIGINS` allows both HTTPS origins with credentials. Keep
  HttpOnly cookies, verify login, `/api/auth/me`, logout and write preflights
  including `If-Match` from both hosts. nginx already has `application/wasm`
  MIME support; verify Rust assets, compression, SPA deep links, missing asset
  404s and version-manifest caching after publishing.
- Yandex OAuth associates the initiating trusted browser origin with the
  server-side attempt and revalidates it against the configured CORS allowlist
  before redirecting. The registered API callback URI is unchanged. Existing
  attempts without an origin and removed or untrusted origins use the configured
  `GURU_WEB_ORIGIN` fallback; set it to `https://guru.shamiladze.com` upon the
  accepted Rust cutover. Isolated PostgreSQL/API tests with a stub OAuth
  provider passed for concurrent attempts on both allowed origins, successful
  and denied callbacks, untrusted origins, old attempts and changed allowlists.
  The existing Metrika authorization/discovery/refresh/disconnect regression
  also passed. Production OAuth verification remains part of the cutover.
- Use the shared API/database for deliberate, authorized reference and Rust
  browsing. Run automated write-path regression fixtures on an isolated local or
  staging API/database. Never replay destructive scenarios against real user
  projects. No second production API or database is required for the frontend.
- Verify frontend and API health, auth, selected projects, `/version.json` and
  OAuth after publishing Rust. To roll back, restore the previous complete Rust
  release or temporarily redirect the main domain to old, without changing the
  API or data. Keep the React reference domain available throughout migration
  and the rollback window.

### Deployment procedure

1. Build the Rust app into its designated directory and use both configured
   hosts for side-by-side testing. Run both frontends against the same API
   contract. Keep existing application URLs, cookie policy and backend
   integrations compatible. No database migration is needed for the frontend
   rewrite itself.
2. Ensure the static server sends `.wasm` as `application/wasm`, supports
   compression (Brotli/gzip where configured), immutable caching for
   fingerprinted assets, no-cache for HTML/version manifests and correct SPA
   fallback for deep links. Missing static assets should return proper 404s.
   Check that the generated build's asset paths match nginx's cache/location
   rules. Preserve security headers, CORS and the existing certificate-managed
   nginx settings.
3. Publish complete, versioned artifacts with an atomic activation or safe
   equivalent. Keep previous bundles during a transition so active browser tabs
   can finish loading; publish the matching `version.json` after all required
   files are available. Confirm that a deployment during unsaved edits follows
   the existing NewVersionGate contract and draft safeguards. Maintain a
   rollback to the immediately preceding known-good frontend artifact without
   requiring database changes.
4. Exercise both frontend builds with identical test fixtures, review
   cross-browser interaction, paired visual regression results and bundle
   measurements, resolve all visual and functional parity failures and verify
   the staged Rust build. Complete final acceptance using the release process
   after the criteria below are met. Preserve an immediate rollback during
   transition.
5. When Rust has passed production acceptance and the migration's final scope is
   complete, remove obsolete React source, React-only build/lint configurations
   and obsolete JS client generation while retaining shared translation data,
   OpenAPI source and browser testing. Update `docs/TECH.md`, `docs/DEPLOY.md`,
   `docs/README.md`, workspace scripts, CI, packaging and contributor
   instructions. Keep minimal Node tooling if required by Playwright or
   Tailwind. The production application source should be Rust; generated
   WebAssembly bootstrap and build/test tooling may use JavaScript.

## 12. Definition of done

A feature is done when all assigned current user behaviors are implemented,
verified against the real API and integrated into the Rust navigation. A passing
build alone does not establish parity. The migration is complete when all of the
following hold:

- [ ] Every current shipped React route, gate, component behavior and
      integration has an equivalent in Rust, verified with a reconciled
      file/feature inventory.
- [ ] Existing accounts, roles, projects, existing PostgreSQL data and history
      work through the Rust frontend. Cookie auth, account switching and project
      isolation are correct.
- [ ] All required API operations use typed contracts with reproducible
      generation/sharing and compatible native/WASM builds. HTTP status/data
      semantics match the existing API.
- [ ] All company/product gate paths, navigator and passport work through
      navigation, anchors, reload, back/forward, selection and
      source-confirmation states.
- [ ] Autosave, retries, concurrent tabs, stale versions, failed requests,
      optimistic state, dependent cache invalidation and new-version reload
      behavior preserve edits and consistent state.
- [ ] Domain formulas, money, period handling, confirmation, nulls and
      server-owned readiness remain consistent with documented methodology and
      test fixtures.
- [ ] All existing frontend behavior tests have equivalent coverage, current
      Playwright journeys pass, and added integration scenarios cover actual
      user flows across the seven gates. Relevant backend tests pass.
- [ ] Every route, gate, component and interaction state has 1:1 visual parity
      with the current React reference, including GURU design tokens, Russian
      copy, labels, dark/light/system theme, responsive layout, keyboard/focus
      behavior and accessibility. Paired Playwright screenshots and pixel diffs
      show zero intentional or unexplained visual differences under the
      deterministic comparison procedure in Section 6.
- [ ] Rust formatting, Clippy, native tests, WASM checks, release build,
      contracts, browser tests and security/quality workflows pass from a clean
      checkout. Known baseline failures are recorded with their evidence and
      resolved if caused by this migration.
- [ ] Release artifacts and real browser performance are measured and within the
      justified agreed baseline, with appropriate static caching and no broken
      lazy chunks or unexplained console errors.
- [ ] The normal deployment process serves the Rust application, verifies the
      API and frontend health, and supports a tested frontend rollback. The
      original React runtime has been retired following production acceptance
      and documentation has been updated.

## 13. Instructions to give any agent

For normal sessions, use this short prompt:

```text
Read PLAN.MD, resume the next unchecked available task, implement it with
strict 1:1 visual and functional parity, verify it, and update the stage
checkboxes and handoff log before ending the session.
```

Use the following detailed prompt for a coordinator or for an individual agent.
Specify a workstream from Section 7 or let a coordinator choose the next
available task. Agents working in separate worktrees should receive this
document as well as an up-to-date integration revision.

```text
Implement the GURU Rust frontend migration according to PLAN.MD at the
repository root. Read the file, docs/README.md, the applicable domain docs
and current docs/TECH.md. Use the existing React app in apps/web as the
behavioral and visual reference, and the actual Axum API as the contract.

Workstream: <workstream ID or slice from Section 7>.

Read the execution-stage tracker and latest handoff. Inspect the current
integration branch, existing changes, source files and related tests. Pick a
ready unchecked task or resume your assigned in-progress task. Implement the assigned slice in Rust/Leptos using the shared
app, client, query, form, UI and localization interfaces from the plan.
Reuse existing Rust domain logic where appropriate. Preserve all behavior,
including saves, conflicts, company/product selection, translations, errors,
readiness and API contracts. Visual parity with the existing React app is
mandatory: reproduce the UI 1:1, including responsive layouts and interaction
states, and verify paired screenshots under Section 6. Reuse its exact styles,
assets and design tokens. All unexplained visual differences must be fixed. Coordinate any missing shared interface with its
owner. Start independent portions immediately and avoid duplicating shared
infrastructure. Keep changes scoped to the assigned files.

Run the relevant native and WASM checks and browser tests, including actual
API-backed functionality. Fix recoverable problems. Report changed files,
source-file and behavior parity, paired visual diff results, test results,
outstanding gaps and any shared interface change. Continue until the assigned scope meets Section 12.
Update PLAN.MD checkboxes and the session handoff log before ending; leave
unfinished tasks unchecked with the precise remaining work and next step.
Do not treat unimplemented functionality or placeholders as completed work.
```

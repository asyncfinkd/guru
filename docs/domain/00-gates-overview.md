# GURU domain: the gate methodology

GURU (ГУРУ) is a **marketing operating system** for small/medium businesses
working mainly with Yandex (Директ, Метрика, Вебмастер) plus VK/Telegram/Google.
A marketer walks a project through numbered **gates** (ворота). Each gate is a
set of **blocks/cards** (блоки) with fields, a status, and **evidence**
(доказательство). The product's value is the methodology: a fixed order of
questions, readiness checks between gates, and before/after measurement.

Language of the product UI and all content: **Russian**. Keep Russian labels;
code and docs in English.

## The numbering trap (critical)

Storage IDs (`gate-0…gate-8`) and the **displayed** gate number differ. The only
source of truth is `legacy/gate-order.js` (`GURU_GATE_ORDER`). The seed file,
comments and file prefixes mix both systems.

| storage id                       | displayed                                                                                        | name (RU / EN)                                       | legacy code                         |
| -------------------------------- | ------------------------------------------------------------------------------------------------ | ---------------------------------------------------- | ----------------------------------- |
| gate-0                           | 0                                                                                                | Точка отсчёта / Starting point                       | app.js, gate0-*, platform-relations |
| gate-1                           | 1                                                                                                | Аналитика / Analytics                                | gate1-_, page-semantics, site-_     |
| gate-2                           | 2                                                                                                | Готовность к трафику / Traffic readiness             | gate2-*                             |
| **gate-4**                       | **3**                                                                                            | Реализация / Implementation                          | gate4-*                             |
| **gate-5**                       | **4**                                                                                            | Оценка и оптимизация / Evaluation & optimization     | gate5-optimization.js               |
| **gate-3** (gate-8 is `aliasOf`) | **5**                                                                                            | Стратегия и прогнозирование / Strategy & forecasting | gate3-readonly-5a, gate8-*          |
| gate-6                           | 7 (hidden from nav; embedded at the bottom of the gate-4 page — slug `calendar` redirects there) | Маркетинговый календарь / Marketing calendar         | app.js                              |
| gate-7                           | **6** (legacy showed 8)                                                                          | Отчёты и журнал выполнения / Reports & journal       | app.js                              |

Legacy showed Reports as 8 and skipped 6. **The rewrite numbers the visible
gates 0–6 without gaps** (decision 2026-12-05): Reports is 6; the calendar keeps
7 but is hidden from navigation.

**In the rewrite:** use stable slugs that match the displayed order and drop the
alias: `starting-point`, `analytics`, `traffic-readiness`, `implementation`,
`evaluation`, `forecasting`, `calendar`, `reports`. Keep a mapping table for
importing legacy workspaces.

## Cross-cutting concepts

### Company vs product scope (Компания / Продукт-Услуга)

Every gate renders two sections: **Компания** (whole project) and **Продукт /
Услуга** (one catalog item chosen with a shared selector «категория → позиция»).
The product catalog lives in Gate 0 «Платформа» (`megaMarketing.platformV2`:
`catalogItemsV189` = products, `productRegistryV185` = categories; relations
owned by `platform-relations.js`).

Product strategy values are **scoped records** (`gate0ScopedValuesV194`) with
scope `project | category | product`, inherited project → category → product.
Company-only fields (`company_offer`, `brand_purpose`) are always
project-scoped.

### Confirmation status

Every strategy record carries `draft | needs_confirmation | confirmed`. Only
**confirmed** data flows downstream (e.g. only confirmed keywords from Gate 0
reach Gate 1 demand).

### Block status vocabulary

Blocks: `not_started | in_progress | ready | needs_review | problem` (+
`not_required`). Items (tools, pages, channels):
`works | needs_improvement | broken | missing | not_needed` (Работает / Требует
улучшения / Не работает / Отсутствует / Не требуется).

### Readiness and the «Сейчас» (Now) guide

Each block has a readiness rule. `now-guide.js` builds a registry of every
readiness unit across gates, computes completion, and deep-links to the first
missing field. The pre-launch path («preflight») = all gates before
Implementation + Implementation's product campaigns; everything after is «после
запуска». A special route `search-launch` is a step list for launching one
Search campaign for a product (goal → costs → allowed CPL → budget → phrases →
landing → Metrika goal → test lead → reconcile → group → draft check → lead
accounting → verdict «Допуск заблокирован / Подготовка подтверждена»).

**Rewrite:** the «Навигатор» panel follows the approved goal catalog
([navigator-spec.md](navigator-spec.md)); the legacy scopes survive as «Быстрые
маршруты» and `search-launch` is replaced by the catalog route «Яндекс Директ ·
Поиск» (product). Readiness of every step is read from the sidebar's unit
statuses. See [05-navigator.md](05-navigator.md).

### Company and product workflows

Each gate keeps the company and product workflow in the same relative order
where the blocks have the same purpose. Group names identify the scope. The
existing cards provide their own readiness and counts. Shared calendars and the
company journal appear once.

| Gate | Workflow groups                                                                                      |
| ---- | ---------------------------------------------------------------------------------------------------- |
| 0    | Starting data and goals, audience and offer, company infrastructure                                  |
| 1    | Demand and audience, relevant page audit, product unit economics                                     |
| 2    | Website or product page and lead checks, then connected platforms                                    |
| 3    | Message, content and launch. The marketing calendar is shared.                                       |
| 4    | Results by source and placement. Each active source retains its checks, measurements and evaluation. |
| 5    | Goal and model inputs, then forecast decisions, learning and sources                                 |
| 6    | Baseline, history and results, then tasks and exports                                                |

Each card keeps its existing anchor and remembered disclosure. The Gate 1
product unit-economics links open the selected product's Direct finance in Gate
4 and its forecast inputs in Gate 5. The links describe where to check those
values. Gate 5 remembers the user's explicit analysis object per project.

### Gate progress in the sidebar («N блоков, прогресс X%»)

Every visible gate in the left menu shows «N блоков, прогресс X%» (live
2.3.526). One formula for all gates; only the list of counted units differs per
gate.

- Normalize each unit status:
  `ready | ready_prepare | ready_launch | done | works` → ready;
  `not_required | excluded | not_needed` → not_required; `problem | broken` →
  problem; `in_progress | needs_review | needs_improvement` → in_progress;
  anything else (including a task's `regular`) → not_started.
- N = number of units. X = round(100 · (ready + not_required + 0.5 ·
  (in_progress + problem)) / N); N = 0 → «0 блоков, прогресс 0%».
- **`problem` counts as half done**, the same as `in_progress`. So a gate whose
  units are all `problem` shows 50% (this is why Forecasting shows «5 блоков,
  прогресс 50%» for a product with nothing filled). Keep this as on the live
  site.
- «Product» units are always for the product currently selected in the shared
  selector; no product selected → those units are not counted.

| Gate (displayed · storage)  | Counted units                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | Status of a unit                                                 | Doc                     |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------- | ----------------------- |
| 0 · gate-0                  | the 9 counted Gate 0 blocks (company blocks + the selected product's block)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | per block                                                        | 01 «Gate 0 statuses»    |
| 1 · gate-1                  | selected product's map; «Спрос · Компания» route; unit economics; «Сравнение проектов» (only when it has rows); «Целевая аудитория»; every site-audit card (excluded cards → not_required)                                                                                                                                                                                                                                                                                                                                                                   | per block                                                        | 01 Gate 1               |
| 2 · gate-2                  | Gate 2 cards whose title does not start with «N. »                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | per card                                                         | 01 Gate 2               |
| 3 · gate-4                  | live 2.3.526 counts **company and product units together** (19 on the test project): «Что мы доносим до клиента» company and product, the 11 company 5A tools, «Блог · Компания», one campaign per product × launch channel and «Ретаргетинг · VK Реклама» (product). Campaigns: Yandex Search channel: status from the search build (touched groups, phrases, forecast, ads); other channels: `decision = hold` → not_required; launched with a landing URL → ready; no operational field filled → not_started; else in_progress/problem by required fields | per campaign                                                     | 02 Implementation       |
| 4 · gate-5                  | exactly **6** units: Настройка отчётности, Импорт данных и снимки периодов, Рекламная оценка, Связка с бизнесом, Финансовая оценка, Журнал изменений (see 02 «Navigator block statuses»). Реестр кампаний, Сравнение до/после and Финальное решение have statuses but are **not** counted in the sidebar                                                                                                                                                                                                                                                     | rules in 02                                                      | 02 Evaluation           |
| 5 · gate-3 (gate-8 alias)   | the **5** 5A stages of the selected product's journey (Aware, Appeal, Ask, Act, Advocate); no product → 0 units                                                                                                                                                                                                                                                                                                                                                                                                                                              | all cells filled → ready; some → in_progress; none → **problem** | 02 «Product 5A journey» |
| 6 · gate-7 (legacy shows 8) | one unit per **journal task**; tasks in «Готово» → ready, others by task status (`regular` → not_started). No tasks → gate number and title only                                                                                                                                                                                                                                                                                                                                                                                                             | per task                                                         | 03 Task journal         |
| 7 · gate-6 calendar         | hidden from the menu; not shown                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | —                                                                | 03                      |

### Sidebar block lists (disclosure per gate)

Live 2.3.526 (`now-guide.js` `nowGuideRender`): each gate row is «N. Название» +
«K блоков, прогресс X%» (a link to the gate) and, when the gate has steps, a
separate disclosure button «Показать блоки гейта «N. Название»» / «Скрыть блоки
гейта «…»» (the chevron turns 90°). The list is collapsed by default and not
remembered.

- **What is listed:** the navigator's path for its scope, gate by gate. The
  navigator scope defaults to **Компания**, so the list shows the gate's
  **company-owned** counted units. Units of mixed ownership («Вне расчёта»: Gate
  0 «Текущее состояние маркетинговой системы»; Gate 1 «Категории», «Страница
  блога», «Публичная оферта», «Пользовательское соглашение», «Условия возврата»)
  are counted in K but never listed. Product units are listed only in the
  Продукт / Услуга scope (the navigator's «Продукт или услуга целиком», 05
  «Quick routes»; rewrite: while that quick route is shown for a product, each
  gate lists the product's path steps and a click opens the step for that
  product). The USP block is neither counted nor listed.
- **Titles:** the display name plus the level, «Базовые сведения · Компания»
  (legacy `GuruBlockTitles.displayName`; the Gate 1 company comparison is
  «Сравнение проекта · Компания»).
- **Status:** a dot, filled for «Готово» / «Не требуется», hollow otherwise (the
  rewrite adds the status as hidden text).
- **Click:** opens the gate, opens the block (and the group that holds it) and
  scrolls to it. On live it also makes the step the navigator's current step
  (rewrite: the current step of «Компания целиком», 05 «Quick routes»).
- Company lists on live: Gate 0 — 7 blocks (Базовые сведения … Фундамент
  ключевых слов); Gate 1 — Спрос, (Сравнение проекта when it has answers),
  Целевая аудитория, the 13 company site-audit cards; Gate 2 — the 14 company
  services; Gate 3 — 13 company blocks + «Визуализация идей контент-плана ·
  Компания»; Gate 4 — the 6 evaluation blocks; Gate 5 — the 5 company 5A stages
  («В работе» until complete) + «Прогноз · Компания»; Reports — company tasks
  (none → no disclosure).
- **Rewrite** (`crates/domain/src/sidebar.rs`, `GET /api/projects/{id}/sidebar`,
  `apps/web/src/routes/project-layout.tsx`): K, X% and the steps come from the
  server; the client renders them and reloads the list after every saved change.
  Gate 2 counts «Яндекс Метрика · Компания» as the two live units «Яндекс
  Метрика · счётчик» and «Яндекс Метрика · конверсионная цель» (01 «Яндекс
  Метрика · Компания», sidebar units), so 14 company units as on live. Gate 3
  counts the company message, the visible 5A tools and «Блог · Компания» (live
  order, «Блог» after «Статьи / кейсы») plus, with a selected product, its
  message and campaigns (РСЯ, Мастер кампаний, Таргет VK, Поиск — dropped when
  the Gate 0 channel is «Не требуется» — and the static «Ретаргетинг · VK
  Реклама», «Не начато»); a tool «Нет реализации» / «Не начато» is «Не начато»,
  «Не требуется» stays. The list is the company units + «Визуализация идей
  контент-плана · Компания» (a link without a status). Gate 4 counts the six
  navigator blocks of the selected product from its imported data (no product →
  6 × «Не начато», legacy `getGate5BlockStatus`; 02 «Gate 4 in the sidebar»).
  Gate 5 the selected product's 5 stages as «Проблема» (50%, no product → 0; the
  company steps follow the company «Маркетинговая воронка 5A» stages, 02).
  Reports counts the journal tasks (03 «Task journal»); a task step is titled by
  its «Название» («Задача» when empty) and opens its row inside its section.
  Gate 1 «Юнит-экономика» and «Карточка товара» / «Страница услуги» are counted
  only with a selected product (a product whose card page was added counts its
  sections not marked «Не учитывать», as on live).

### 5A model (Kotler)

Aware → Appeal → Ask → Act → Advocate (Узнал / Понравился / Изучает / Покупает /
Рекомендует). It is the backbone of Gate 0 diagnostics, the Implementation map,
the Forecasting workbench funnel, and the read-only 5A map.

### Before / after periods

`GuruPassportPeriods` (platform-relations.js): a change date, a duration
7/14/28/custom (1–550 days); baseline ends before the change, evaluation starts
after; statuses «Ожидается начало оценки / Предварительные / Ожидается
статистика». Used by Evaluation cycles, Forecasting and Reports.

### Evidence-first rule

The newer code consistently refuses to treat unverified things as facts:
selecting a product is not evidence; Direct-attributed revenue is not payment
evidence; unknown actuals are `NaN`, never 0. **Keep this principle.**

### Disclosure preferences

The last manual open or closed choice for project disclosures is stored in the
current browser. Preferences belong to the signed-in user, project, section, and
block. Product disclosures also use the selected product ID. A saved closed
choice takes precedence over the block's initial state. Opening a block from a
direct link or the navigator is temporary and does not change its preference.

## Gate flow (inputs → outputs)

```
Gate 0 Starting point ── strategy records, catalog, URLs, goal, baseline, confirmed keywords
   │
   ▼
Gate 1 Analytics ── confirmed phrases + metrics, competitors, allowed CPL/CPA, page structure
   │
   ▼
Gate 2 Traffic readiness ── Metrika counter/goal register, Webmaster status, legal, CRM readiness
   │
   ▼
Gate 3 Implementation (gate-4) ── messages, content system, campaigns + approved plan snapshot
   │
   ▼
Gate 4 Evaluation (gate-5) ── report snapshots per campaign/period, business links, decisions, iterations
   │
   ▼
Gate 5 Forecasting (gate-3/8) ── parameters from facts, scenarios, probability, learning loop
   │
   ├──▶ Calendar (gate-6) ── events, suggestions
   └──▶ Reports & journal (gate-7) ── baseline checkpoints, dynamics, plan/forecast/actual, tasks
```

Detailed per-gate docs: [01-gates-0-2.md](01-gates-0-2.md),
[02-gates-3-5.md](02-gates-3-5.md),
[03-calendar-reports-tools.md](03-calendar-reports-tools.md).

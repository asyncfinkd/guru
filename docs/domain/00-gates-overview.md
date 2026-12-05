# GURU domain: the gate methodology

GURU (ГУРУ) is a **marketing operating system** for small/medium businesses working mainly with Yandex (Директ, Метрика, Вебмастер) plus VK/Telegram/Google. A marketer walks a project through numbered **gates** (ворота). Each gate is a set of **blocks/cards** (блоки) with fields, a status, and **evidence** (доказательство). The product's value is the methodology: a fixed order of questions, readiness checks between gates, and before/after measurement.

Language of the product UI and all content: **Russian**. Keep Russian labels; code and docs in English.

## The numbering trap (critical)

Storage IDs (`gate-0…gate-8`) and the **displayed** gate number differ. The only source of truth is `legacy/gate-order.js` (`GURU_GATE_ORDER`). The seed file, comments and file prefixes mix both systems.

| storage id | displayed | name (RU / EN) | legacy code |
|---|---|---|---|
| gate-0 | 0 | Точка отсчёта / Starting point | app.js, gate0-*, platform-relations |
| gate-1 | 1 | Аналитика / Analytics | gate1-*, page-semantics, site-* |
| gate-2 | 2 | Готовность к трафику / Traffic readiness | gate2-* |
| **gate-4** | **3** | Реализация / Implementation | gate4-* |
| **gate-5** | **4** | Оценка и оптимизация / Evaluation & optimization | gate5-optimization.js |
| **gate-3** (gate-8 is `aliasOf`) | **5** | Стратегия и прогнозирование / Strategy & forecasting | gate3-readonly-5a, gate8-* |
| gate-6 | 7 (hidden from nav; embedded in gate-4 page) | Маркетинговый календарь / Marketing calendar | app.js |
| gate-7 | **6** (legacy showed 8) | Отчёты и журнал выполнения / Reports & journal | app.js |

Legacy showed Reports as 8 and skipped 6. **The rewrite numbers the visible gates 0–6 without gaps** (decision 2026-12-05): Reports is 6; the calendar keeps 7 but is hidden from navigation.

**In the rewrite:** use stable slugs that match the displayed order and drop the alias: `starting-point`, `analytics`, `traffic-readiness`, `implementation`, `evaluation`, `forecasting`, `calendar`, `reports`. Keep a mapping table for importing legacy workspaces.

## Cross-cutting concepts

### Company vs product scope (Компания / Продукт-Услуга)
Every gate renders two sections: **Компания** (whole project) and **Продукт / Услуга** (one catalog item chosen with a shared selector «категория → позиция»). The product catalog lives in Gate 0 «Платформа» (`megaMarketing.platformV2`: `catalogItemsV189` = products, `productRegistryV185` = categories; relations owned by `platform-relations.js`).

Product strategy values are **scoped records** (`gate0ScopedValuesV194`) with scope `project | category | product`, inherited project → category → product. Company-only fields (`company_offer`, `brand_purpose`) are always project-scoped.

### Confirmation status
Every strategy record carries `draft | needs_confirmation | confirmed`. Only **confirmed** data flows downstream (e.g. only confirmed keywords from Gate 0 reach Gate 1 demand).

### Block status vocabulary
Blocks: `not_started | in_progress | ready | needs_review | problem` (+ `not_required`).
Items (tools, pages, channels): `works | needs_improvement | broken | missing | not_needed` (Работает / Требует улучшения / Не работает / Отсутствует / Не требуется).

### Readiness and the «Сейчас» (Now) guide
Each block has a readiness rule. `now-guide.js` builds a registry of every readiness unit across gates, computes completion, and deep-links to the first missing field. The pre-launch path («preflight») = all gates before Implementation + Implementation's product campaigns; everything after is «после запуска». A special route `search-launch` is a step list for launching one Search campaign for a product (goal → costs → allowed CPL → budget → phrases → landing → Metrika goal → test lead → reconcile → group → draft check → lead accounting → verdict «Допуск заблокирован / Подготовка подтверждена»).

### 5A model (Kotler)
Aware → Appeal → Ask → Act → Advocate (Узнал / Понравился / Изучает / Покупает / Рекомендует). It is the backbone of Gate 0 diagnostics, the Implementation map, the Forecasting workbench funnel, and the read-only 5A map.

### Before / after periods
`GuruPassportPeriods` (platform-relations.js): a change date, a duration 7/14/28/custom (1–550 days); baseline ends before the change, evaluation starts after; statuses «Ожидается начало оценки / Предварительные / Ожидается статистика». Used by Evaluation cycles, Forecasting and Reports.

### Evidence-first rule
The newer code consistently refuses to treat unverified things as facts: selecting a product is not evidence; Direct-attributed revenue is not payment evidence; unknown actuals are `NaN`, never 0. **Keep this principle.**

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

Detailed per-gate docs: [01-gates-0-2.md](01-gates-0-2.md), [02-gates-3-5.md](02-gates-3-5.md), [03-calendar-reports-tools.md](03-calendar-reports-tools.md).

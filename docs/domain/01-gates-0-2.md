# Gates 0–2: Starting point, Analytics, Traffic readiness

Storage ids `gate-0`, `gate-1`, `gate-2`; displayed numbers match. See [00-gates-overview.md](00-gates-overview.md) for shared concepts.

---

## Gate 0 · Точка отсчёта (Starting point)

**Question answered:** what do we sell, to whom, why, with what message, and what does the marketing system look like *today* — so later changes can be compared before/after.

### Blocks (company scope, fixed order)

1. **Паспорт проекта** (project passport): name, site, niche, product/service, geography, average check, owners, start date, timezone.
2. **Цель проекта и ограничения** (goal & constraints): result definition, metric (`leads | sales | revenue | profit | roi`), target value, deadline, max budget ₽, allowed cost per result ₽. Several goals allowed, one primary (`companyGoalsV360`). Consumed by Forecasting as hard gates.
3. **Company strategy chain** in fixed order: Цель бренда (brand purpose) → Сегментация (≤5 segments) → Позиционирование → УТП → Оффер и CTA (≤5 offers, each linked to a segment; CTA primary/secondary/alternative with version history) → Фундамент ключевых слов (keyword foundation).
4. **Текущее состояние маркетинговой системы / «Платформа»** (card-7, `megaMarketing.platformV2`):
   - Fundamental site pages: главная, product/catalog, form/cart, contacts, trust blocks, privacy policy, mobile.
   - Legal pages: реквизиты, policy, consent, offer, returns.
   - Infrastructure: Метрика, GA4, CRM, UTM, calltracking, notifications, Вебмастер, GSC; ad accounts Директ / Google Ads / VK Ads / Meta / Telegram.
   - Channels.
   - **Product catalog:** categories (`productRegistryV185`, ids confusingly prefixed `product-`) and products/positions (`catalogItemsV189`) with URLs; relations product↔category (primary + additional) owned by `platform-relations.js`.
   - Each row has an item status (`works | needs_improvement | broken | missing | not_needed`). `gate0-marketing-source-links.js` maps every infrastructure row to its owning Gate 2 block so statuses don't drift.
5. **Текущие результаты** (baseline results): traffic, impressions, clicks, CTR, leads, calls, total leads, conversion, cost, CPL, CPA; sources Метрика / Директ / GA4 / Google Ads / CRM; per company and per product.
6. **Диагностика точки отсчёта** (read-only diagnostics): company grouped Каналы / Инфраструктура / Базовые элементы сайта; product: positioning, offers, landing, results. Built on 5A.
7. **Контрольная дата фиксации** (control fixation date): date → object → state → proof → status.

### Passport and catalog rules (rewrite, Phase 2 slice 1)

**Passport** (`project_profiles`, 1:1 with a project, created on first save). Fields: description, niche, website, what we sell (product/service), geography, owner, average check ₽, start date, timezone. All optional except timezone (default `Europe/Moscow`).
- Text fields: trimmed, inner whitespace kept, empty → not set; description ≤ 2000 chars, others ≤ 200.
- Website and product URLs: trimmed; scheme added (`https://`) when missing; only `http`/`https` with a host; ≤ 2000 chars.
- Average check: money, `numeric(14,2)`, ≥ 0, at most 2 decimals; sent as a decimal string.
- Timezone: an IANA name (`Europe/Moscow`, `Asia/Tbilisi`, …).
- Saved with `If-Match: <version>` like projects (version 0 = never saved).

**Catalog.** Categories and products belong to a project. Legacy names: categories were `productRegistryV185`, products `catalogItemsV189`.
- Names: trimmed, inner whitespace collapsed, 1–200 chars, unique per project ignoring case (separately for categories and for products).
- A product has at most one **primary** category and any number of **additional** ones; the primary is never also listed as additional; all must belong to the same project. A product without categories is allowed («без категории»).
- Deleting a category removes it from products; a product whose primary category is deleted keeps its additional categories and has no primary.
- Order: creation order (manual reordering later).
- Edits use `If-Match: <version>` per category / product.

### Product hub (card-2 «Продукт, сегмент и задача клиента»), per selected product
- JTBD ≤4 («Когда…, я хочу…, чтобы…»), segments ≤5, positioning 1, USP 1, offers ≤3 (each: rational / irrational / social part + CTA), product description, product keyword foundation.
- All values are scoped records (`gate0ScopedValuesV194`) with `draft | needs_confirmation | confirmed`, inherited project → category → product.
- Keyword entries `{value, source: manual|generated|imported, status: draft|confirmed|rejected}`; CSV import. Only confirmed keywords flow to Gate 1.

### Readiness
Per-block rule (`guruGate0BlockReadiness`): product block needs every JTBD part and every offer part filled.

### Outputs
Strategy records, catalog, URLs, goal, baseline, confirmed keywords → every later gate.

---

## Gate 1 · Аналитика (Analytics)

**Question answered:** is there demand, who is the audience, who are the competitors, are the site pages right, what may a lead cost.

### Company scope
- **Стратегическая основа · Компания:** read-only summary of Gate 0 company strategy.
- **Спрос · Компания (company demand):** phrases come *only* from confirmed Gate 0 keyword foundation («demand is a projection of the foundation, never a second word bank»). Per phrase the user searches the SERP, marks competitor domains found, rates relevance `high | medium | low | unrated`. Competitor types: близкий (close), дальний (far), сосед по выдаче (SERP neighbour).
- **Целевая аудитория · Компания:** one row per segment with zones Потребность (хотят / мешает / выбирают по / сомневаются), Выгоды (rational / irrational / social), = Единый оффер компании (offer + primary/secondary/alternative CTA).
- **SEO-аудит:** read-only roll-up of site audit, Вебмастер, redirects, project comparison; beginner guidance; yes/no on interactive tool (calculator/quiz).
- **Аудит сайта (site audit):** page templates with recommended section structure — ГЛАВНАЯ, КАТАЛОГ (ХАБ), КАТЕГОРИИ, СТРАНИЦА УСЛУГИ, КАРТОЧКА ТОВАРА, БЛОГ, О НАС, КОНТАКТЫ, ДОСТАВКА/ГАРАНТИИ, ПОЛИТИКА, 404, THANK YOU PAGE (Metrika goal page), ЛЕНДИНГ, ХЕДЕР, ФУТЕР; universal blocks Сниппет (Title/Description), Финальный CTA; legal: cookie banner, consent in forms. Each audited card gets an explicit decision `implemented | excluded`. Technical SEO checks (robots, redirects, meta robots, CWV via PageSpeed LCP<2.5s CLS<0.1 Perf≥70, alt, SSL) **moved to Gate 2**; Gate 1 keeps the archive.

### Product scope
- **Page cards** (Карточка товара / Страница услуги): structured blocks (hero, gallery, …), Tilda block codes per logical block, per-page keyword list (`page-semantics`), SEO snippet, indexation check. Delivery/guarantee and legal page editors with audits.
- **Product demand workspace:** merges confirmed phrases from Gate 0 foundation + Gate 1 foundation + page semantics. Per-phrase metrics imported from CSV/XLSX of Wordstat / Директ budget forecast: `kw, vol, queryCount, forecastClicks, clickPrice, bid, forecastBudget`. Phrases assigned to main and additional JTBDs. CSV export.
- **Competitor comparison per product** (Bergen–Peteraf model): competitors added per phrase or JTBD, typed `Прямой | Заменитель | Потенциальный | Не конкурент | Не классифицирован`. Criteria group 1 (market commonality): same audience, region, business type, sales channels, ad queries. Group 2 (offer/resource parity): closes the client's task, category parity, clear offer/CTA, delivery, trust. Scoring: per group-2 criterion, «own yes / competitor no» +1, «own no / competitor yes» −1.
- **Unit economics per product:** sections revenue/AOV → margin → LTV → allowed DRR (ad-cost share of revenue) → target CPA/CPL → ad limits. Live AOV and margin come from the embedded **Brown price calculator** (`GuruBrownCalculator`):
  - full cost = materials + labour + budget/volume + extras + individual + quality loss
  - break-even = full / (1 − fee); markup price = full·(1+markup)/(1−fee)
  - recommended price = ceil(max(breakEven, markupPrice)/step)·step, step ∈ {10, 50, 100, 500}
  - published to Forecasting: `aov`, `marginPercent = (aov·(1−fee) − (full − adPer)) / aov`
  - Exposes `allowedCpa / allowedCpl / targetDrr / ltv` to Implementation.
- **Blog as a system** (`gate1-blog-system.js`, actually rendered in Implementation).

### Hidden / retired
«Спрос: семантика, кластеризация, намерения» 7-step Директ-Поиск and 7-step РСЯ method (cards 39–53) — `hidden: true`. Old 10-step competitor research flow — archived.

### Outputs
Confirmed phrases + metrics, competitors, allowed CPL/CPA, page URLs and structure → Implementation search build and message checks; Forecasting economics.

---

## Gate 2 · Готовность к трафику (Traffic readiness)

**Question answered:** does measurement, lead capture, search visibility and legal infrastructure work *before* paying for traffic («бренд не слепой»).

### Model
A numbered **step wizard / checklist per service**, split Company / Product. A step is done when the user marks it, when required evidence is present, or via an auto/reference resolver. **An observed problem overrides a manual mark.** If source data changes, the saved mark is invalidated via a context fingerprint. Product steps depend on company steps being ready.

### Company services
| Service | Steps (summary) |
|---|---|
| Домен и HTTPS | address, platform (Tilda/Vercel/WordPress), registrar, DNS, opens, HTTPS, redirect — auto-checked by site-check `probe` |
| Яндекс Метрика · счётчик | create, ID, install, check, `_ym_debug=2` test visit |
| Конверсионная цель | action, type, name, ID, real test, report |
| Metrika unified | company source register, goals quality audit, goal-type guides 3.1.1–4.2 (order, lead, payment, call, booking, registration, popup lead, add-to-cart, phone click, site search, key section visit, multiple product views, pageview count, visit duration, content analytics, tag manager) |
| Яндекс Вебмастер | 1.1 main address, 1.2 rights, 2.1 indexing, 2.2 sitemap, 3.1 search pages, 3.2 priority URLs, 3.3 visibility, 3.4 indexing launch — backed by Webmaster API |
| Яндекс Бизнес | org card |
| Яндекс Директ · кабинет | 1.1 main account, 1.2 representatives |
| VK community (6 steps), VK Реклама + pixel | |
| Telegram Ads, Meta Ads + pixel, GA4, Google Search Console, Google Ads conversions | |
| Приём заявок / CRM | system, connect, fields, UTM, test lead, receive, retention |
| Юридическая защита | checklist per jurisdiction: RU (152-ФЗ, consumer law, 38-ФЗ), EU (GDPR/ePrivacy), GE, other. Checks published legal pages via site-check `legalTerms`; cookie banner via `cookieSignals` |
| Технический SEO | robots, redirects, meta robots, canonical, sitemap, noindex — via site-check `diagnose` |

### Product services
| Service | Steps |
|---|---|
| Посадочная (landing) | route: site / messenger / lead form; URL, opens, mobile, CTA, action |
| Метрика продукта | inherits company counter |
| Product conversion goal | binds to a company goal |
| События VK Рекламы | |
| **Сквозная проверка заявки** (end-to-end lead test) | action → received → source/product → analytics match |
| Yandex product workflow | |

### Integrations
Yandex Webmaster OAuth + API (hosts, pages in search, events, diagnostics like `NO_SITEMAPS`, `DNS_ERROR`, recrawl). Site-check (DNS/TLS/HTTP, sitemap, robots, cookie signals, legal markers). See [../legacy/backend.md](../legacy/backend.md).

### Outputs
Metrika counter/goal register (read by Implementation), readiness statuses consumed by Implementation's launch checks.

### Content assets to keep
The 16 Metrika guides, 8 Webmaster guides and 2 Direct guides exist as `.md` files (verbatim user-provided copy) duplicated into `*-copy.js`. **Keep the `.md` as the single source; load as content in the new app.**

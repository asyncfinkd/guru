# Calendar, Reports & journal, and gate-independent tools

## Маркетинговый календарь событий (Marketing calendar) — storage `gate-6`, displayed 7

Hidden from nav; rendered at the bottom of the Implementation page.

**Entries** (`gate6Calendar.entries`): type `Кампания | Публикация-контент | Проверка результата | Внутреннее | Внешнее событие`; status `Утверждено | В работе | Выполнено | Отменено`; tool (an evaluation tool key); format; date / endDate; `repeat: yearly` with per-occurrence statuses; productIds; preparation date (campaign −7 days, content −2 days); history.

**Views:** quarter, range (day/week/month), tool filter. Clock in project time zone. Shows «next» and «overdue»; marks event, preparation and legacy-plan days.

**Seed content:** six seasons (Зима, Ранняя весна, Весна→Лето, Лето, Осень, Поздняя осень→Зима) each with phase description and «Поведенческие факторы / Что здесь продаётся»; dated Russian holidays and movable feasts (Масленица, Пасха). Keep as a static content catalogue.

**Suggestions:** rule-based from source facts in other gates (`origin: rules`). Ranked, capped at 18; approve/reject decisions stored. Forecasting can push `forecastActions` into the calendar.

---

## Отчёты и журнал выполнения (Reports & execution journal) — storage `gate-7`, displayed 6 (legacy: 8)

### Task journal
Sections: Новые / Регулярные задачи / В работе / Готово. Task: `task, where, date, result, status (not_started | regular | in_progress | ready), order, completedAt, campaign_id, directControlV1 (link to an Evaluation cycle), reportResultLink`. A recurring task, once completed, writes a record into Готово and moves to the next day; shown only on/after its date. Overdue = date < today and not ready. Tasks created from Forecasting recommendations and Evaluation decisions. Exports CSV / PDF (print).

**Sidebar count:** the gate's «N блоков» is the number of journal tasks (not the six report sections). Tasks in «Готово» count as ready, others by status (`regular` counts as not started). A new project has no tasks → «0 блоков, прогресс 0%». Formula: 00 «Gate progress in the sidebar».

### Report panel (company and product scope), six sections
1. **Точка отсчёта** — versioned checkpoint snapshot («fix baseline» button; also from Passport).
2. **История развития** — dated events from Evaluation, Calendar, Journal with jump links.
3. **Динамика результатов** — metrics over comparable periods with trend: impressions, clicks, visits, conversions, spend, orders, revenue, profit («Результат после маркетинга»), averageCheck, CPL, CPA, conversionRate, ROMI.
4. **План, прогноз и факт** — goal vs saved forecast vs actual with deviations.
5. **Эффективность и факторы** — costs, financial result, «coincidences» between events and results (with the caveat that timing alone does not prove causation).
6. **Журнал и выводы** — embedded task journal.

Export CSV/PDF. CSV cells starting with `= + - @` are prefixed with `'` (formula-injection guard) — keep.

---

## Gate-independent tools

| Tool | What it does | Rewrite note |
|---|---|---|
| **«Сейчас» guide** (`now-guide.js`) | Registry of every readiness unit across gates; completion %, current step, missing list, deep link to the exact field. Preflight vs after-launch split. `search-launch` route (12 steps → verdict). | Becomes a server-computed `readiness` endpoint + a client panel. Readiness rules live in domain code, not UI. |
| **Project passport / data sources** (`passportSourcesV1`) | Public proof of Yandex bindings per source (`webmaster | metrika | direct | wordstat`): target, connectionId, resource id/account, Direct ownership. | `data_source_bindings` table; credentials separate and encrypted. |
| **Platform relations** | Single owner of product↔category relations; period algebra; Brown calculator. | Relations → `product_categories` table. Periods and Brown → domain module. |
| **Brown price calculator** (`prototip_roi_brown.html`) | Standalone/iframe calculator: План продаж, Себестоимость, Цена, Финансовый результат, Проверка. Stores in `localStorage brown-roi-calculator-v1:<key>` (not project-scoped!). Posts `{aov, margin}` to parent. | Becomes a React component with model persisted in `unit_economics`. |
| **Site block editor / Tilda blocks** | Captions, CTA, delivery & legal page editors and audits; Tilda block codes per logical block projected into every page editor. | Part of Analytics product pages. |
| **Platform deletion** | Confirmed deletion of product/category by stable id; builds a plan across all stores («Что будет изменено»); backup first; CAS write. | Becomes FK cascades + a dry-run endpoint that lists affected rows. |
| **Project restore** | Restore from export (`guru-project-content-v1`) or `*.workspace.json`; always creates a new project «… (восстановлено DD.MM.YYYY)». | Import endpoint; legacy importer (see data-model doc). |
| **Export** | `guru-project-content-v1` (full workspace + global stores + per-gate content + diagnostics), CSVs, Gate 7 CSV/PDF. | JSON export endpoint; CSV/PDF server-side. |
| **Company offer versions / CTA sync** | Version history of company offer and CTAs; read-only CTA picker from offer records. | `strategy_value_versions` table. |
| **Upstream links** | Read-only projection of Implementation Search metrics back into earlier gates. | Query, not stored. |
| **Access code** | `ACCESS_CODE = "1111"` in localStorage is the only «auth». | Replace with real auth. |

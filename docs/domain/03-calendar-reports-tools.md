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

Live 2.3.526 (legacy `app.js` «v1.81 — простой список задач», mounted by `g7ReportMount` under the company report as «Все задачи проекта»). The journal is company-level only: a task has no product (legacy v2.3.0 note «схема не содержит product_id»); the product report only reads back tasks linked to a product («Для этого продукта пока нет задач с подтверждённой связью.»).

**Page texts.** Heading «Все задачи проекта»; toolbar «+ Добавить задачу», «N задач · готово X%» (Russian plural of «задача»), «PDF», «CSV». Sections, each a disclosure «<Название> · Компания» with a hint and «N · Открыть ↓» / «N · Свернуть ↑» (N = rows the section shows); closed by default, the open state is remembered:
- «Новые» — «Задачи, которые ещё не взяты в работу.»
- «Регулярные задачи» — «Ежедневные задачи: после выполнения запись уходит в «Готово», а задача переносится на следующий день.»; under its rows «+ Добавить регулярную задачу».
- «В работе» — «Задачи, которые выполняются сейчас.»
- «Готово» — «Завершённые задачи и их результат.»

Empty section: «В разделе «<Название>» задач пока нет.» Rows: header «Название · Срок · Статус»; a row is a drag handle («Перетащить задачу»), «Название» (placeholder «Название задачи»), «Срок» (date), the status select («Переместить задачу в раздел»), «Результат ↓» («Результат ✓» when filled; opens «Результат», placeholder «Что сделано и какой получен результат»), «×» («Удалить задачу»). The `where` field is kept in legacy data but not shown.

**Adding.** «+ Добавить задачу»: an empty task at the top of «Новые» (status «Новая», due today; the others in the section move down), «Новые» opens, the title gets focus. «+ Добавить регулярную задачу»: the same at the top of «Регулярные задачи» as a recurring task. **«+ Новая задача»** (sidebar, any page): a composer «Новая задача» with «Что нужно сделать?», «Создать задачу» / «Закрыть»; an empty title only refocuses; otherwise the same as «+ Добавить задачу» with the typed (trimmed) title, and «Новые» opens.

**Statuses.** The select of a one-off task: «Новые» (`not_started`) / «В работе» (`in_progress`) / «Готово» (`ready`); choosing one moves the task to the end of that section and renumbers both sections; «Готово» stamps the completion time once (moving back keeps it). A recurring task offers «Регулярная» / «Готово». Export labels: Новая, Регулярная, В работе, Готово.

**Recurring tasks.** «Готово» on a recurring task writes a «Готово» record (same title and result, date = the task's date or today, linked to the task and that date) unless one exists for that date, then the task gets date = tomorrow and an empty result. «Регулярные задачи» shows a recurring task only when its date is empty or ≤ today. Deleting a recurring task asks «Удалить регулярную задачу? Она больше не будет появляться. Уже выполненные записи в «Готово» сохранятся.»; its records stay. Other tasks: «Удалить задачу без возможности восстановления?».

**Order.** «Новые», «Регулярные задачи»: manual order (drag within the section), then creation time. «В работе»: dated tasks first by date, then manual order. «Готово»: newest completion first (no completion time → the due date at noon, then creation time).

**Progress.** «N задач · готово X%»: N = tasks outside «Регулярные задачи» (records of recurring tasks included), X = round(100 · ready / N), 0 without tasks.

**Export.** Columns «Название, Срок, Статус, Результат», every task (recurring ones included). CSV: comma-separated, a cell with `"` `,` `;` or a line break quoted, UTF-8 with BOM; PDF: a print window «<N. Gate> · Задачи и результаты» with the same table (blocked pop-up: «Браузер заблокировал окно печати. Разрешите всплывающие окна и повторите экспорт.»).

**Rewrite** (`crates/domain/src/journal.rs`, `journal_tasks`, `/api/projects/{id}/journal…`, `apps/web/src/features/reports/`): as above, with these choices — «today» is the Moscow control day (legacy: the browser's date); the CSV is made by the server (`GET …/journal/export.csv`, file `guru-tasks.csv`, legacy `guru-gate7-tasks.csv`) and also gets the formula-injection guard below; tasks export oldest first (legacy: array order); the open sections are remembered per browser. Not ported yet: «Источник измеренного результата» under «Результат» (links a task to an Evaluation report snapshot; needs Evaluation), tasks created by Forecasting / Evaluation / Calendar, the journal events in «История развития», and the report sections around the journal other than «Точка отсчёта».

**Sidebar count:** the gate's «N блоков» is the number of journal tasks (not the six report sections). Tasks in «Готово» count as ready, others by status (`regular` counts as not started). A new project has no tasks → «0 блоков, прогресс 0%». Formula: 00 «Gate progress in the sidebar».

### Report panel (company and product scope), six sections
1. **Точка отсчёта** — versioned checkpoint snapshot («fix baseline» button; also from Passport). Company scope ported: «Точка отсчёта (live 2.3.526)» below.
2. **История развития** — dated events from Evaluation, Calendar, Journal with jump links.
3. **Динамика результатов** — metrics over comparable periods with trend: impressions, clicks, visits, conversions, spend, orders, revenue, profit («Результат после маркетинга»), averageCheck, CPL, CPA, conversionRate, ROMI.
4. **План, прогноз и факт** — goal vs saved forecast vs actual with deviations.
5. **Эффективность и факторы** — costs, financial result, «coincidences» between events and results (with the caveat that timing alone does not prove causation).
6. **Журнал и выводы** — embedded task journal.

Export CSV/PDF. CSV cells starting with `= + - @` are prefixed with `'` (formula-injection guard) — keep.

### Точка отсчёта (live 2.3.526)
Legacy `g7ReportBaselineHtml` / `g7ReportCapture` / `g7ReportSources` (`app.js`), checked on the live test project 2026-12-06 (read-only).

**Section.** A disclosure, open by default: «Точка отсчёта», status «Нет снимка» (no checkpoint) / «Зафиксировано», lead «Первый подтверждённый снимок и его версии.».

**Body, top to bottom.**
- No checkpoint: «**Исходное состояние не зафиксировано.** Можно зафиксировать первую доступную точку отсчёта сегодня.» Otherwise the first checkpoint (the baseline), shown as below.
- «Текущая цель: <описание | Нет данных>[ · <цель> <показатель>]» — the primary active Gate 0 goal (legacy `g8StrictGoalV3`): the metric is the chosen one or the one the description names (02 «Цель и период · Исходные показатели», «Goal»); the target part only with a target value; ru-RU number, ≤ 2 decimals; metric label as Gate 0 «Основной показатель» («Результат» without a metric).
- Under it the source line «Текущий источник · Gate 0 · Цель · <описание цели, else its id>» with «Открыть источник →» (opens Gate 0 «Цель проекта и ограничения»). No active primary goal → «Текущий источник · Источник не установлен», no link. (Live test project: «Текущая цель: Нет данных», «Gate 0 · Цель · company-goal-…»: legacy creates an empty goal with every project; ours has none until one is added.)
- «Показатели в Паспорте проекта →» (opens the passport «Показатели проекта»).
- With more than one checkpoint: «Последующие версии · N», the later ones newest first.
- «Текущий срез: …» — only with a confirmed fact slice (Evaluation; never shown yet).
- The button «Зафиксировать точку отсчёта» (no checkpoint) / «Зафиксировать новую версию»; after a failed save «Повторить сохранение снимка» and «Сохранение точки отсчёта не подтверждено. Повторите попытку.» Under it a status line.

**A checkpoint (legacy `g7ReportSources`).** A frozen copy taken when the button is pressed: identity (project name), the goal as «Текущая цель» reads it (id, description, metric, target, deadline, budget, allowed cost, update time), the fact period and metrics of the current slice, the fact snapshot ids, current campaign plans, the five newest saved forecasts, confirmed project-scope strategy decisions, Gate 2 company readiness (id + status), unit economics (product scope only). If the content equals the last checkpoint's: nothing is saved, «Предыдущая версия содержит те же данные.». Checkpoints are never edited or deleted; any time, any number.

Shown as: «**Исторический снимок** · YYYY-MM-DD HH:MM:SS UTC · <имя | Проект>»; «**Цель** <описание | Нет данных>[ · <цель> <показатель>][ · до YYYY-MM-DD]»; with a budget «Бюджет цели: <сумма> · валюта в цели не указана»; «<период | Период пока не определён> · N источников факта · N планов · N прогнозов»; a table «Показатель · На момент фиксации» when there are facts; a disclosure «Состав и источники снимка»: «Сохранённые значения на дату снимка. Переход открывает источник; его текущее содержимое могло измениться.», the sources (one → a single line, several → «Источники · N») each «Источник исторического снимка · <источник>» with «Открыть источник →», then one line per strategy decision, per readiness block («<блок> · <статус>»), per plan, per forecast, unit economics, and «Источники факта: <ids | Нет данных>». A source is resolved **now**: a goal that no longer exists (archived, deleted) reads «Источник недоступен · <id>»; the label uses the goal's current description.

**Rewrite** (`crates/domain/src/report_baseline.rs`, `report_checkpoints`, `GET /api/projects/{id}/report/baseline`, `POST …/report/baseline/checkpoints` → `recorded | unchanged`, `apps/web/src/features/reports/report-baseline.tsx`). Company scope only. A checkpoint stores the project name, the goal and the **Gate 2 company units of the sidebar** (key + status; legacy stores its internal Gate 2 card ids) and shows each readiness line as «<название блока> · <статус>» with a link to the block (legacy shows the card id). Because Evaluation facts, campaign plans, saved forecasts, strategy confirmation and the product scope are not ported, a checkpoint has no period, facts, plans, forecasts or strategy lines: always «Период пока не определён · 0 источников факта · 0 планов · 0 прогнозов» and «Источники факта: Нет данных». A capture locks the project row, so two presses never store the same content twice. Not ported: the passport baseline capture («Исторический снимок отчёта →», product scope with facts), the product report.

### Other sections (live 2.3.526, empty project) — not ported
Each is a disclosure «<Название>» with a status and a lead, closed by default («Журнал и выводы» open):
- **История развития** — «N событий», «Датированные события и переходы к источникам.»; empty: «Для этого уровня пока нет подтверждённых датированных событий.». Events (newest first, 10 shown, then «Более ранние события · N»): «Создание проекта» (source «Паспорт · Паспорт проекта»), «Зафиксирована точка отсчёта», goal field edits (before → after, logged on change), «Создана задача» / «Завершена задача» / «Выполнена регулярная задача», imports, calendar history, «Зафиксирован прогноз», «Подтверждено стратегическое решение», Evaluation decisions. Needs a dated event log.
- **Динамика результатов** — «Нет сопоставимого среза», «Фактические показатели за сопоставимые периоды.»; empty: «Сопоставимых подтверждённых отчётов пока нет.» + «Открыть источники факта →» (Gate 4).
- **План, прогноз и факт** — «Без снимков прогноза», «Цель, сохранённый прогноз и отклонения.»; empty: «Период пока не определён. Для отклонения используется первый доступный ориентир: исторический план или сохранённый прогноз. Цель приведена справочно, пока не подтверждены её период и охват.», «Нет данных для сопоставления в выбранном срезе.», «Исторический прогноз для этого уровня отсутствует.», «Прогноз сопоставляется только при совпадении кампании, периода, валюты, часового пояса и определения показателя.», «Источники · 0» / «Источник сопоставления · Источник не установлен».
- **Эффективность и факторы** — «Нет подтверждённых данных», «Затраты, финансовый результат и основания для выводов.»; paragraphs «Факт.», «Совпадение во времени.», «Гипотезы.», «Причинная связь.», «Следующее действие.» and the profit/ROMI caveat; «Источники · 0».
- **Журнал и выводы** — «N задач», «Выполнение задач, результаты и отчёт за период.»; «Завершено X из N задач. Результат связан с отчётом у M завершённых задач.», «Отчёт PDF», «Отчёт CSV», then «Все задачи проекта» (the journal above).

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

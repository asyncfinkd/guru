# Calendar, Reports & journal, and gate-independent tools

## Маркетинговый календарь событий (Marketing calendar) — storage `gate-6`, displayed 7

Legacy `g6Calendar*` / `g6Quarter*` / `GATE6_QUARTERS` (`app.js`), checked on
the live test project 2026-12-06 (build 2.3.526, read-only). Hidden from nav: a
panel at the bottom of Gate 3 «Реализация» (after the product section), heading
«Маркетинговый календарь событий». Gate 5 «Календарь» opens Gate 3 and focuses
that heading (rewrite: the `calendar` gate slug redirects to
`implementation#marketing-calendar`). The view (scope, range, selected day,
product, platform) is a browser setting per project, not project data.

**Layout, top to bottom.**

- «N-й квартал YYYY»; «Сегодня YYYY-MM-DD в HH:MM · <зона> (часовой пояс
  системы)» (rewrite: the passport time zone, Europe/Moscow by default —
  «(часовой пояс проекта)»); «[Ближайшее · <дата> · <название> · ]Просрочено N».
- «Представление»: «Все события» (default) / «Компания» / «Продукт/Услуга» (adds
  «Выбранный продукт», default the first product) / «По инструментам».
- ‹ («Предыдущий квартал»), «Сегодня», › («Следующий квартал»): the first day of
  the previous / next quarter (only 1901–2099). Three month grids Пн…Вс; a day
  button is «четверг, 1 октября 2026 г.[ · мероприятия][ · подготовка][ ·
  праздник]», `aria-pressed` on the selected day, `aria-current=date` on today.
  Legend «Мероприятие · Подготовка · Подсказка по данным · ИИ · Праздник» and
  «Официальный справочник охватывает федеральные даты России при явно указанной
  стране. Календарные поводы, сохранённые планы и рекомендации показаны
  отдельно.»
- «Актуальный период»: «Показать» День / 7 дней / 31 день / Квартал (default).
  «События <дата>»; the button «ИИ · Предложить план» (disabled) with the scope
  name («Компания» or the product) and the reason: «Выберите период, в котором
  ещё можно запланировать действия.» (the period ended before today) or «Для
  новых рекомендаций нужен доступный инструмент Gate 2 или Gate 3 в выбранной
  области.»; a status line; the day's entries (open), its preparations
  «Подготовка · <название>[ · <продукт>] · мероприятие <дата> | дата мероприятия
  уточняется» with «Открыть мероприятие»; an official holiday not tied to a
  shown occasion «<праздник> · Россия · Минтруд России · статья 112 ТК РФ»; else
  «Событий на этот день нет.». «Добавить публикацию» opens the form with
  «Публикация / контент» and focuses «Название». Disclosure «Добавить действие»
  / «Мероприятие, публикация или другая запись» with the form.
- «Актуальные рекомендации»: «В этом периоде пока нет рекомендаций с
  подтверждёнными источниками и сроками.»
- «План периода», «<с> — <по> · N» (N counts every occurrence of the period, the
  selected day's included); the period's other occurrences, else «Все записи
  периода показаны выше в выбранном дне.» / «В этом периоде пока нет
  мероприятий.».
- Disclosure «Дополнительные настройки» / «Инструмент и переход к другой дате»:
  «Платформа» («Все платформы» + the tools the shown entries use), «Выбранная
  дата» (1901-01-01…2099-12-31), «Примечание о периоде» + «Сохранить
  примечание», «Паспорт проекта →», «Стратегия и каналы →».
- Disclosures «Просроченные действия» N («<дата> · <название>» + «Перейти», 30
  shown) and «Периоды и записи без точной даты» N, only when not empty.

**Form** (legacy `g6CalendarForm`): «Название» (≤ 220), «Дата выполнения»
(default the selected day), «Начать подготовку», «Тип» Кампания / Публикация /
контент / Проверка результата / Внутреннее событие (default) / Внешнее событие,
«Инструмент» «Без инструмента» + the 33 evaluation tools (Gate 0 «Маркетинговая
система» hides the disabled ones), «Формат» (≤ 160), «Продукты или услуги»
(multi-select, «Выберите несколько позиций с ⌘ или Ctrl. Пустой выбор означает
«Компания».», preset to the scope's product), «Повторение» Один раз / Ежегодно в
тот же день, «Действие и подготовка» (≤ 1000), disclosure «Источник внешнего
события»: «Ссылка», «Дата проверки», «География события». «Утвердить
мероприятие» / «Сохранить изменения».

**A card** (legacy `g6CalendarRow`): title, pill (event «Утверждено» / «В
работе» / «Выполнено» / «Отменено»; occasion «Календарный повод»), «<дата> ·
<продукты | Компания> · <инструмент | тип>[ · <формат ≠ инструмент>]» (an
occasion: only its date, or its catalogue date when undated). Event body:
«Маркетинговые действия пока не запланированы.» (no details, no tool),
«Подготовка к <дата>[ · срок прошёл]», «Выполнено YYYY-MM-DD HH:MM:SS UTC», the
details, «Указанный источник · проверен <дата>[ · <география>]», the buttons
«Взять в работу», «Отметить выполненным», «Отменить», «Отменить серию», «Создать
связанную задачу» / «Открыть задачу», disclosure «Редактировать мероприятие».
Occasion body: «Россия · Минтруд России · статья 112 ТК РФ» (an official holiday
on the selected day), «Памятная дата · Россия · Минпросвещения России» (12
December), «Идея из квартального шаблона · <идея>», «Точный день для этого
периода не подтверждён.» (undated), and one plan block per owner.

**Messages:** «Изменение сохранено.», «Проверьте название, дату, срок
подготовки, платформу и выбранные продукты.», «Для внешнего события укажите
ссылку на источник и дату его проверки.», «Событие изменилось. Снова откройте
его перед редактированием.», «У мероприятия есть связанная задача или история
выполнения. Изменение даты или повторения требует нового события.»,
«Принадлежность и платформа зафиксированы связанной задачей или выполнением.»,
«Запись не подтверждена. Повторите сохранение этого изменения.».

### Rules

Unit tests in `crates/domain/src/marketing_calendar.rs` are named
`calendar_<section>_…` after these sections.

**Views.** Today and the clock come from the project time zone. The quarter is
that of the selected day; the period is the selected day, 7 or 31 days from it,
or the whole quarter, capped by the quarter's end. Scopes: «Все события» — the
company and every product; «Компания» — company entries; «Продукт/Услуга» — the
chosen product's entries; «По инструментам» — entries with a tool. «Платформа»
keeps the entries of one tool. A tool disabled in Gate 0 hides its entries and
its form option. «Ближайшее» is the first open occurrence from today;
«Просрочено» counts open occurrences whose day, or preparation day, has passed.
Same-day order: occasions first, then events by title.

**Occasions.** The quarterly catalogue (27 occasions in four quarters; names and
ideas in `ru.json` `calendar.templates`) is shown for the selected day's year.
Dated ones land on their day; «День молодёжи» only in 2026 (the reference text
is year-dependent); «День города Москвы» (13–14 сентября), the month occasions
and the movable feasts (Масленица, Пасха) are undated. The catalogue's season
phases and hints are not shown live.

**Plans for occasions.** «Запланировать» / «Изменить план»: «Решение» (Выбрать
решение / Использовать / Не использовать / Под вопросом), «Кампания»,
«Подготовка и срок», «Сохранить план»; per owner (company or a product), without
a year — a saved plan reads «План из прежней таблицы · год не указан» on a dated
occasion. A plan block: the owner, the pill (Не начато / В работе / Готово к
подготовке / Готово к запуску / Проблема / Исключено — legacy
`gate6EventStatus`) with the decision text, «План · <кампания>» or
«Маркетинговые действия пока не запланированы.», «Подготовка · <текст>». Every
scope shows the saved plans; with none, the company form, or the chosen
product's in the product scope. An empty plan is removed. A deadline in
«Подготовка и срок» (`20YY-MM-DD`, `D.M[.YY]`, «D <месяца>») marks a preparation
day.

**Official holidays.** Shown only for 2026–2027 and a passport geography naming
Russia: the non-working days of Минтруд (01-01…01-08, 02-23, 03-08, 05-01,
05-09, 06-12, 11-04) mark the grid as «Праздник»; on the selected day the
occasion of that day carries the Минтруд line, otherwise a separate holiday
line.

**Events.** A one-off event has one status; a yearly event repeats on the same
day from its first year and each day has its own status, completion and task.
Actions: planned → в работе / выполнено / отменено; в работе → выполнено /
отменено; done and cancelled occurrences take nothing; «Отменить серию» cancels
a yearly event (no more actions, no edit). «Создать связанную задачу» adds a
journal task «<название>» (section «Новые») due on the occurrence's preparation
day, else its day, in the same transaction; then «Открыть задачу» (a deleted
task offers the button again). An external event needs an http(s) link and a
check date not after today; its geography defaults to the passport's. Edits need
the revision the page read (else «Событие изменилось…»); with a task or a done
occurrence the date and the repetition are locked, and with a task or a
completion the products and the tool.

**Gate 5 counts.** «Календарь: запланировано N, выполнено M.» (02 «Цель и период
· Исходные показатели»): over the forecast period (`timing.after`), company
occurrences planned or in work vs done, plus dated company plans with
«Использовать».

**Rewrite** (`crates/domain/src/marketing_calendar.rs`;
`db/migrations/20270125000000_marketing_calendar.sql`: `calendar_events`,
`calendar_event_products`, `calendar_event_runs`, `calendar_template_plans`,
`calendar_settings`;
`GET /api/projects/{id}/calendar?scope&product&date&range&tool`,
`POST …/calendar/events`, `PUT …/calendar/events/{event}`,
`POST …/calendar/events/{event}/actions`, `PUT …/calendar/plans`,
`PUT …/calendar/note`;
`apps/web/src/features/implementation/marketing-calendar*.tsx`). **Not ported:**
rule-based and AI suggestions («Подсказка по данным», «ИИ · Предложить план»,
approval, the AI permission step) — their sources (campaigns, ideas,
publications, Evaluation, forecasts) are not ported, so the recommendations list
is always empty (live shows none either); content-plan, campaign and publication
source entries and «Перейти к плану» (live content-plan activities have no
title, so live lists none); the Gate 3 tool panels «Действия из календаря» and
the «Открыть инструмент Gate 3» / «Действие в Gate 8» links; the event history;
the «Повторить сохранение» retry flow; product geography for holidays; exact
`localeCompare("ru")` ordering.

---

## Отчёты и журнал выполнения (Reports & execution journal) — storage `gate-7`, displayed 6 (legacy: 8)

### Task journal

Sections: Новые / Регулярные задачи / В работе / Готово. Task:
`task, where, date, result, status (not_started | regular | in_progress | ready), order, completedAt, campaign_id, directControlV1 (link to an Evaluation cycle), reportResultLink`.
A recurring task, once completed, writes a record into Готово and moves to the
next day; shown only on/after its date. Overdue = date < today and not ready.
Tasks created from Forecasting recommendations and Evaluation decisions. Exports
CSV / PDF (print).

Live 2.3.526 (legacy `app.js` «v1.81 — простой список задач», mounted by
`g7ReportMount` under the company report as «Все задачи проекта»). The journal
is company-level only: a task has no product (legacy v2.3.0 note «схема не
содержит product_id»); the product report only reads back tasks linked to a
product («Для этого продукта пока нет задач с подтверждённой связью.»).

**Page texts.** Heading «Все задачи проекта»; toolbar «+ Добавить задачу», «N
задач · готово X%» (Russian plural of «задача»), «PDF», «CSV». Sections, each a
disclosure «<Название> · Компания» with a hint and «N · Открыть ↓» / «N ·
Свернуть ↑» (N = rows the section shows); closed by default, the open state is
remembered:

- «Новые» — «Задачи, которые ещё не взяты в работу.»
- «Регулярные задачи» — «Ежедневные задачи: после выполнения запись уходит в
  «Готово», а задача переносится на следующий день.»; under its rows «+ Добавить
  регулярную задачу».
- «В работе» — «Задачи, которые выполняются сейчас.»
- «Готово» — «Завершённые задачи и их результат.»

Empty section: «В разделе «<Название>» задач пока нет.» Rows: header «Название ·
Срок · Статус»; a row is a drag handle («Перетащить задачу»), «Название»
(placeholder «Название задачи»), «Срок» (date), the status select («Переместить
задачу в раздел»), «Результат ↓» («Результат ✓» when filled; opens «Результат»,
placeholder «Что сделано и какой получен результат»), «×» («Удалить задачу»).
The `where` field is kept in legacy data but not shown.

**Adding.** «+ Добавить задачу»: an empty task at the top of «Новые» (status
«Новая», due today; the others in the section move down), «Новые» opens, the
title gets focus. «+ Добавить регулярную задачу»: the same at the top of
«Регулярные задачи» as a recurring task. **«+ Новая задача»** (sidebar, any
page): a composer «Новая задача» with «Что нужно сделать?», «Создать задачу» /
«Закрыть»; an empty title only refocuses; otherwise the same as «+ Добавить
задачу» with the typed (trimmed) title, and «Новые» opens.

**Statuses.** The select of a one-off task: «Новые» (`not_started`) / «В работе»
(`in_progress`) / «Готово» (`ready`); choosing one moves the task to the end of
that section and renumbers both sections; «Готово» stamps the completion time
once (moving back keeps it). A recurring task offers «Регулярная» / «Готово».
Export labels: Новая, Регулярная, В работе, Готово.

**Recurring tasks.** «Готово» on a recurring task writes a «Готово» record (same
title and result, date = the task's date or today, linked to the task and that
date) unless one exists for that date, then the task gets date = tomorrow and an
empty result. «Регулярные задачи» shows a recurring task only when its date is
empty or ≤ today. Deleting a recurring task asks «Удалить регулярную задачу? Она
больше не будет появляться. Уже выполненные записи в «Готово» сохранятся.»; its
records stay. Other tasks: «Удалить задачу без возможности восстановления?».

**Order.** «Новые», «Регулярные задачи»: manual order (drag within the section),
then creation time. «В работе»: dated tasks first by date, then manual order.
«Готово»: newest completion first (no completion time → the due date at noon,
then creation time).

**Progress.** «N задач · готово X%»: N = tasks outside «Регулярные задачи»
(records of recurring tasks included), X = round(100 · ready / N), 0 without
tasks.

**Export.** Columns «Название, Срок, Статус, Результат», every task (recurring
ones included). CSV: comma-separated, a cell with `"` `,` `;` or a line break
quoted, UTF-8 with BOM; PDF: a print window «<N. Gate> · Задачи и результаты»
with the same table (blocked pop-up: «Браузер заблокировал окно печати.
Разрешите всплывающие окна и повторите экспорт.»).

**Источник измеренного результата** (legacy `g7ReportTaskLinkEditor`, under
«Результат» of an open row): a select «Источник измеренного результата» with
«Без подтверждённой связи» and the confirmed Evaluation report snapshots of the
task's scope (`<кампания> · <с> — <по> · <источник>`; an old link to a vanished
snapshot: «Источник недоступен · <id>» / «Историческая версия отчёта · <id>»),
then «Результат связан с подтверждённым отчётом.» or «Текст результата описывает
действие. Измеренный результат ещё не связан.», then «Источник результата ·
<источник | Источник не установлен>». A link change logs «Связь задачи с
результатом».

**Rewrite** (`crates/domain/src/journal.rs`, `journal_tasks`,
`/api/projects/{id}/journal…`, `apps/web/src/features/reports/`): as above, with
these choices — «today» is the Moscow control day (legacy: the browser's date);
the CSV is made by the server (`GET …/journal/export.csv`, file
`guru-tasks.csv`, legacy `guru-gate7-tasks.csv`) and also gets the
formula-injection guard below; tasks export oldest first (legacy: array order);
the open sections are remembered per browser. «Источник измеренного результата»
is shown as live shows it without imported reports: only «Без подтверждённой
связи», «Текст результата описывает действие…», «Источник результата · Источник
не установлен» (Evaluation snapshots are not ported, so there is nothing to link
and nothing is stored). Every journal change appends its «История развития»
events in the same transaction (see «Report sections»). Not ported yet: linking
a result to a snapshot, tasks created by Forecasting / Evaluation.

**Sidebar count:** the gate's «N блоков» is the number of journal tasks (not the
six report sections). Tasks in «Готово» count as ready, others by status
(`regular` counts as not started). With no tasks, the sidebar shows the gate
number and title. Formula: 00 «Gate progress in the sidebar».

### Report panel (company and product scope), six sections (summary; the live details follow)

1. **Точка отсчёта** — versioned checkpoint snapshot («fix baseline» button;
   also from Passport). Company scope ported: «Точка отсчёта (live 2.3.526)»
   below.
2. **История развития** — dated events from Evaluation, Calendar, Journal with
   jump links.
3. **Динамика результатов** — metrics over comparable periods with trend:
   impressions, clicks, visits, conversions, spend, orders, revenue, profit
   («Результат после маркетинга»), averageCheck, CPL, CPA, conversionRate, ROMI.
4. **План, прогноз и факт** — goal vs saved forecast vs actual with deviations.
5. **Эффективность и факторы** — costs, financial result, «coincidences» between
   events and results (with the caveat that timing alone does not prove
   causation).
6. **Журнал и выводы** — embedded task journal.

Export CSV/PDF. CSV cells starting with `= + - @` are prefixed with `'`
(formula-injection guard) — keep.

### Точка отсчёта (live 2.3.526)

Legacy `g7ReportBaselineHtml` / `g7ReportCapture` / `g7ReportSources`
(`app.js`), checked on the live test project 2026-12-06 (read-only).

**Section.** A disclosure, open by default: «Точка отсчёта», status «Нет снимка»
(no checkpoint) / «Зафиксировано», lead «Первый подтверждённый снимок и его
версии.».

**Body, top to bottom.**

- No checkpoint: «**Исходное состояние не зафиксировано.** Можно зафиксировать
  первую доступную точку отсчёта сегодня.» Otherwise the first checkpoint (the
  baseline), shown as below.
- «Текущая цель» shows the primary active Gate 0 goal and its saved target and
  metric. With no saved metric, the company report shows «Основной показатель не
  выбран» and a link to the field in Gate 0. Existing checkpoints display their
  saved metric.
- Under it the source line «Текущий источник · Gate 0 · Цель · <описание цели,
  else its id>» with «Открыть источник →» (opens Gate 0 «Цель проекта и
  ограничения»). No active primary goal → «Текущий источник · Источник не
  установлен», no link. (Live test project: «Текущая цель: Нет данных», «Gate 0
  · Цель · company-goal-…»: legacy creates an empty goal with every project;
  ours has none until one is added.)
- «Показатели в Паспорте проекта →» (opens the passport «Показатели проекта»).
- With more than one checkpoint: «Последующие версии · N», the later ones newest
  first.
- «Текущий срез: …» — only with a confirmed fact slice (Evaluation; never shown
  yet).
- The button «Зафиксировать точку отсчёта» (no checkpoint) / «Зафиксировать
  новую версию»; after a failed save «Повторить сохранение снимка» and
  «Сохранение точки отсчёта не подтверждено. Повторите попытку.» Under it a
  status line.

**A checkpoint (legacy `g7ReportSources`).** A frozen copy taken when the button
is pressed: identity (project name), the goal as «Текущая цель» reads it (id,
description, metric, target, deadline, budget, allowed cost, update time), the
fact period and metrics of the current slice, the fact snapshot ids, current
campaign plans, the five newest saved forecasts, confirmed project-scope
strategy decisions, Gate 2 company readiness (id + status), unit economics
(product scope only). If the content equals the last checkpoint's: nothing is
saved, «Предыдущая версия содержит те же данные.». Checkpoints are never edited
or deleted; any time, any number.

Shown as: «**Исторический снимок** · YYYY-MM-DD HH:MM:SS UTC · <имя | Проект>»;
«**Цель** <описание | Нет данных>[ · <цель> <показатель>][ · до YYYY-MM-DD]»;
with a budget «Бюджет цели: <сумма> · валюта в цели не указана»; «<период |
Период пока не определён> · N источников факта · N планов · N прогнозов»; a
table «Показатель · На момент фиксации» when there are facts; a disclosure
«Состав и источники снимка»: «Сохранённые значения на дату снимка. Переход
открывает источник; его текущее содержимое могло измениться.», the sources (one
→ a single line, several → «Источники · N») each «Источник исторического снимка
· <источник>» with «Открыть источник →», then one line per strategy decision,
per readiness block («<блок> · <статус>»), per plan, per forecast, unit
economics, and «Источники факта: <ids | Нет данных>». A source is resolved
**now**: a goal that no longer exists (archived, deleted) reads «Источник
недоступен · <id>»; the label uses the goal's current description.

**Rewrite** (`crates/domain/src/report_baseline.rs`, `report_checkpoints`,
`GET /api/projects/{id}/report/baseline?product=`,
`POST …/report/baseline/checkpoints?product=` → `recorded | unchanged`,
`apps/web/src/features/reports/report-baseline.tsx`). Company scope below; the
product scope is described in «Report sections · Product report». A checkpoint
stores the project name, the goal and the **Gate 2 company units of the
sidebar** (key + status; legacy stores its internal Gate 2 card ids) and shows
each readiness line as «<название блока> · <статус>» with a link to the block
(legacy shows the card id). Because Evaluation facts, campaign plans, saved
forecasts, strategy confirmation and the product scope are not ported, a
checkpoint has no period, facts, plans, forecasts or strategy lines: always
«Период пока не определён · 0 источников факта · 0 планов · 0 прогнозов» and
«Источники факта: Нет данных». A capture locks the project row, so two presses
never store the same content twice. Not ported: the passport baseline capture
(«Исторический снимок отчёта →», product scope with facts).

### Report sections (live 2.3.526)

Legacy `g7ReportPanel` / `g7ReportEvents` / `g7ReportExportRows` /
`g7ReportCalendarHtml` (`app.js`), checked on the live test project «test»
2026-12-06 (read-only; company with one history event, product «Маргарита» with
none). Unit tests in `crates/domain/src/report_history.rs` are named after these
sections (`istoriya_razvitiya_…`, `zhurnal_i_vyvody_…`, `otchet_…`).

**Page.** Two scopes, each with the six sections: «Компания» (the journal «Все
задачи проекта» sits inside «Журнал и выводы»), then «Продукт/Услуга» with the
shared product selector («Для какой категории / какого продукта фиксируем
данные?», filters, «Проект → Категория → Продукт»); without a product «Выберите
продукт или услугу из Паспорта проекта.». Each section is a disclosure
«<Название>» with a status pill and a lead; «Точка отсчёта» and «Журнал и
выводы» are open by default, the others closed.

**Динамика результатов · Gate 4.** A complete page result appears with the
source, exact dates, end of coverage and the source page. Paid clicks, organic
clicks, entry visits, target visits, qualified leads and paid orders keep their
own definitions and units. Reports display confirmed company pages separately
and select the same product URL for a product report. A percentage uses an
earlier non-overlapping, equally long period with the same scope and measurement
basis. One complete period is enough to show the result. PDF and CSV use the
same rows as the report. Viewing a report leaves imports and the baseline
untouched.

**Without Evaluation facts** the sections read:

- **История развития** — status «N событий» (no plural, as live), «Датированные
  события и переходы к источникам.»; empty: «Для этого уровня пока нет
  подтверждённых датированных событий.». Otherwise an ordered list (newest
  first; 10 shown, the rest under «Более ранние события · N»): «YYYY-MM-DD
  HH:MM:SS UTC», the event, «<до> → <после>» (empty parts left out), and
  «Источник исторического события · <источник>» with «Открыть источник →».
- **Динамика результатов** — «Нет сопоставимого среза», «Фактические показатели
  за сопоставимые периоды.»; «Сопоставимых подтверждённых отчётов пока нет.» +
  «Открыть источники факта →» (Gate 4 «Оценка»).
- **План, прогноз и факт** shows the approved Gate 4 comparison and the Gate 5
  pre-start snapshot for the same object, page, campaign, placement, dates and
  reporting basis. Deviations are calculated separately as fact minus plan and
  fact minus forecast. A zero reference leaves the percentage empty. The plan,
  forecast, fact and the reason a comparison is unavailable remain visible
  independently. The initial checkpoint goal stays historical. Without a frozen
  goal, the matching saved goal must precede the period to supply its rules.
- **Условия цели** uses the saved goal version and its exact intervals. With a
  minimum of 10 per week, 5 followed by 15 meets the total of 20 and misses the
  first interval. 10 followed by 10 meets both conditions. A whole-period fact
  alone leaves each interval unknown. An unfinished or incompletely measured
  interval cannot establish success. Screen, PDF and CSV use the same
  measurement and status rows, including the report, approved version and
  forecast capture time.
- **Эффективность и факторы** — «Нет подтверждённых данных», «Затраты,
  финансовый результат и основания для выводов.»; «**Факт.** Подтверждённых
  финансовых данных для выбранного среза пока нет.», «**Совпадение во времени.**
  В периоде нет датированных действий, пригодных для сопоставления.»,
  «**Гипотезы.** Проверьте сезонность, изменения цены, воронки и состава трафика
  при обнаружении отклонения.», «**Причинная связь.** Для подтверждения нужны
  результаты эксперимента или другие достаточные основания. Даты и статусы задач
  сами по себе её не устанавливают.», «**Следующее действие.** Подтвердить
  источники факта и финансовую атрибуцию.», «Прибыль и ROMI зависят от
  подтверждённой маржи и расходов. Продажи и выручка остаются в рамках источника
  атрибуции, общая выручка по нескольким каналам не суммируется.», «Источники ·
  0» → «Текущий источник · Источник не установлен».
- **Журнал и выводы** — «N задач» (plural; pill ready with tasks), «Выполнение
  задач, результаты и отчёт за период.»; «Завершено X из N задач. Результат
  связан с отчётом у M завершённых задач.», «Отчёт PDF», «Отчёт CSV», «Действия
  календаря» (only when there are some), then the company «Все задачи проекта»
  or, for a product, its linked tasks (the journal is company-level: always «Для
  этого продукта пока нет задач с подтверждённой связью.»).

With a confirmed slice legacy adds a «Отчётный срез» selector, the metric table
«Показатель · Точка отсчёта · Предыдущий период · Выбранный период · Изменение»
with trends, the plan/forecast/fact table per campaign, the campaign finance
table and the events that fall into the period («Совпадение во времени»); these
wait for Evaluation.

**История развития — events** (legacy `g7ReportEvents`). Read from records:
«Создание проекта» (company only; the project's creation time; source «Паспорт ·
Паспорт проекта» → the passport) and «Зафиксирована точка отсчёта» (each
checkpoint of the scope; source «Gate 6 · Исторический снимок · <время>» → the
checkpoint). Logged when they happen (an append-only log in the same transaction
as the change):

- a Gate 0 goal field edit — the field's label («Какой результат нужно
  получить», «Основной показатель», «Целевое значение», «Срок», «Допустимый
  бюджет, ₽», «Допустимая стоимость результата, ₽»), old → new value; one event
  per changed field (legacy: per input change). «Изменена основная цель»: the
  previous primary goal → the new one (description, else id). Source «Gate 0 ·
  Цель · <описание | id>» → Gate 0 «Цель проекта и ограничения»;
- journal changes — «Создана задача» (→ «Новая задача»), «Создана регулярная
  задача» (→ «Регулярная задача»), «Статус задачи · <название | Без названия>»
  (old → new export status) and, on «Готово», «Завершена задача» (title →
  result); a recurring completion «Выполнена регулярная задача» (title →
  result). Source «Gate 6 · Задача · <название | id>» → the task row. For a task
  with no logged «created» / «completed» event (tasks made before the log
  existed), the journal itself gives «Создана задача» (its creation; not for
  «Готово» records of recurring tasks) and «Завершена задача» / «Выполнена
  регулярная задача» (its completion time), each «→ Запись существующего
  журнала». A source that no longer exists (deleted task, archived goal) reads
  «Источник недоступен · <id>» without a link. Sorted newest first; equal times
  keep the order: project, checkpoints, logged events, journal facts.

**Действия календаря** (legacy `g6CalendarLinkedItems`). The scope's calendar
events (company: events without products; a product: events naming it) whose
tool is not disabled in Gate 0. A one-off event is one line on its date with its
status. A yearly event: a cancelled series is one line «Отменено» on its first
date; otherwise its next open occurrence (planned / in work) from today — or
from its first date, if later — within 366 days, plus every day with its own
stored status. By date, then title. Lines are grouped «План и текущие статусы»
(not done) and «Подтверждённое выполнение» (done): «<название>», «<дата> · <тип>
· <формат> · <инструмент> · <Запланировано | В работе | Выполнено | Отменено>[ ·
подтверждено <время>]», «Открыть в календаре →» (opens the calendar on that day
in the scope).

**Export** («Отчёт PDF» / «Отчёт CSV», legacy `g7ReportExportRows`). Columns
«Раздел, Показатель или событие, Значение, Сравнение / дата, Факт / результат,
Основание, Источник, ID». Rows: «Сведения» Проект / Область (product name or
«Компания») / Период («Период пока не определён»); «Точка отсчёта» «Исходная
цель» (the first checkpoint's goal description, else «Исходное состояние не
зафиксировано») and «Фиксация» (its time or empty); «Динамика» — the 13 metrics
(Показы, Клики, Визиты, Конверсии, Расходы, Оплаченные продажи, Выручка,
Результат после маркетинга, Средний чек, CPL, CPA, Конверсионность, ROMI) with
«Нет данных», «Нет данных»; «История» — every event (label, ISO time, before,
after, gate, id); «Выполнено» — every task in «Готово» with a completion time
(title, time, result, «Измеренный результат не связан»); «Ограничение»
«Совпадение во времени» / «Статусы задач и даты сами по себе причинную связь не
подтверждают.», «Ограничение» «Финансовая атрибуция» / «Факты выручки и продаж
сопоставляются в пределах подтверждённых источников.», «Следующее действие» /
«Проверить отклонение и связать результат с отчётом». CSV: BOM, comma-separated,
quoted as the journal's, a cell starting (after blanks) with `= + - @` gets `'`.
PDF: a print window «<N. Gate> · Отчёт» / «<N. Gate> · Отчёт за период» with the
same table (blocked pop-up: the journal's message).

**Rewrite** (`crates/domain/src/report_history.rs`;
`db/migrations/20270137000000_report_history.sql`: `report_events`,
`report_checkpoints.product_id`; `GET /api/projects/{id}/report?product=`,
`GET …/report/export.csv?product=` (file `guru-report.csv`, legacy
`guru-gate8-report.csv`), `GET|POST …/report/baseline[/checkpoints]?product=`;
`apps/web/src/features/reports/report-sections.tsx`). Choices: event labels, the
gate column and the source gate use the rewrite's numbering («Gate 6», legacy
«Gate 8»); a goal metric reads as its Gate 0 label (legacy: the raw key); the
event values are stored typed (text, journal status, goal metric, fixed note).
**Product report:** «Точка отсчёта» of a product stores the product name, its
Gate 0 «Бизнес-цель» as «Цель» (description, metric, target, end date, budget,
allowed cost; source «Gate 0 · Цель · <описание | название продукта>» →
«Бизнес-цель · Продукт/Услуга») and its Gate 2 product services as readiness;
its other sections read only the product's checkpoints and calendar events (no
product events are logged yet). **Not ported:** everything that reads Evaluation
facts, finance links, campaign plans or saved forecasts (the slice, its tables,
«Зафиксирован прогноз», «Импорт фактических результатов», «Принята
рекомендация», «Выполнено изменение кампании», «Совпадение во времени» entries,
«Связь задачи с результатом»); calendar history events and «Добавлено действие в
календарь» (the calendar keeps no history); «Подтверждено стратегическое
решение» / «Статус стратегии · …» (strategy confirmation is not ported); unit
economics in a product checkpoint; the source record panels legacy opens for
records without an editor; remembering which sections are open.

The current goal line shows the saved product period and its total. A plan with
a target per seven days also shows that minimum. A primary company goal can show
its own saved deadline. When no period is available, the line says «Период не
указан». Historical checkpoints keep their saved goal format.

---

## Gate header exports (live 2.3.526)

**Live.** Every gate page (seen on «0. Точка отсчёта» and «8. Отчёты и журнал
выполнения»; the toolbar is attached on every gate view, not on the project
passport) has a toolbar row right under the gate title with two secondary
buttons: **«Экспорт структуры и контента»** (aria-label «Экспортировать
структуру, контент и диагностику <legacy gate id>», tooltip «Скачать структуру,
контент и диагностику <id>») and **«Экспорт всего проекта»** (aria-label
«Экспортировать весь проект с диагностикой», tooltip «Скачать все Gate,
глобальные хранилища, журналы миграций и свежую диагностику»). Both download a
pretty-printed (2-space) JSON file built from the browser workspace on click;
nothing is saved or changed (the export runs on a clone and suppresses
autosave). Checked on live with the project «test»; the files themselves were
not downloaded (format read from legacy `app.js` «v2.2.3 — read-only export
diagnostics» and `gate8-company.js`).

- **«Экспорт структуры и контента»** → `<slug of the legacy gate id>.json` (e.g.
  `gate-0.json`), format `guru-gate-content-v1`: `exportedAt`, `exportedGateId`,
  `project {id, name}`, `gate` = `structure` (the gate's stored cards with
  fields and statuses after a status recalculation), `content` = the workspace
  keys the gate screen uses (`project` and `sharedEvidence` always, plus e.g.
  `demandV130`, `gate4…`, `gate7Journal`), `diagnostics` (schema
  `guru-under-hood-diagnostics-v1`: per card raw vs recalculated status, the
  navigation readiness inputs and summary, a runtime unit model, code references
  with `app.js` line numbers); Gate 1 adds `resolvedSections` (Компания /
  Продукт / Услуга card ids and synthetic screen blocks), Прогноз adds
  `resolvedForecast`. Failure: `alert` «Структура и контент Gate не
  экспортировались. Ошибка: …».
- **«Экспорт всего проекта»** →
  `guru-project-<slug of the project name>-all.json` (slug: lower case, Russian
  transliterated, other runs → `-`, ≤ 80 chars), format
  `guru-project-content-v1`: `exportedAt`, `project`, `gateCount`, `layout` (how
  to read the file), `gates[]` in navigation order (each `guru-gate-content-v1`
  with `navigation {id, position, number, name, title}`, `structure`,
  `contentKeys` — content is not repeated), `globalStores` (scoped Gate 0
  values, product registry and bindings, shared evidence, every `*migrationLogs`
  found), `workspace` (the whole lossless workspace once),
  `diagnostics.gates[id]`. While building, a status panel «Экспорт проекта…» /
  «Собираю все Gate, данные и диагностику. Проект не изменяется.» (the button is
  disabled); then «Файл сформирован: <file>, <size>» (size «N Б» / «N КБ»
  rounded / «N,N МБ»), «Браузер получил файл на скачивание.», «Если его нет в
  «Загрузках», сохраните его через диалог.», «Gate: N. Время: X,X с.» with
  «Сохранить как…», «Скачать ещё раз», «Закрыть»; on failure «Проект не
  экспортирован», «Ошибка: …», «Данные проекта не изменены.». On localhost
  legacy posts the file to its dev server (`/__guru-save-export`, written to
  `~/Downloads`).
- **Restore.** The project launcher's «Восстановить из копии»
  (`project-restore.js`) accepts `guru-project-content-v1` (it needs the legacy
  `workspace` object) or a `*.workspace.json` and always creates a new project
  «<name> (восстановлено DD.MM.YYYY)».

**Rewrite** (`crates/domain/src/export.rs`, `crates/db/src/export.rs`,
`crates/http/src/routes/export.rs`,
`apps/web/src/features/gates/gate-exports.tsx`). The same two buttons under the
title of each of the seven gate pages; the server assembles the file from the
database:

- `GET /api/projects/{id}/export/gates/{gate}` (gate slug; the calendar has no
  page and gives 404) → `<gate-slug>.json`, format `guru-gate-export-v1`:
  `exported_at`, `project {id, name}`, `gate {slug, number, title}`, `structure`
  (the gate's sidebar entry: block count, progress, the company-scope blocks
  with statuses — the rewrite's readiness; the selected product's units are
  counted as in the sidebar), `content` = `[{table, rows}]`: the project tables
  (`projects`, `project_profiles`, `categories`, `products`,
  `product_categories`, `passport_periods` — legacy's always-present `project`
  key), then the gate's own tables. «Оценка и оптимизация» exports its report
  imports (`evaluation_*`); the Yandex grants (`oauth_accounts`, `oauth_states`)
  are never exported.
- `GET /api/projects/{id}/export/project` → `guru-project-<slug>-all.json`,
  format `guru-project-export-v1`: `exported_at`, `project`, `gate_count` (7),
  `project_tables`, `gates[]` in navigation order (`gate`, `structure`,
  `content_tables` = the names of its own tables), `content` = every exported
  table once.
- Which table belongs to which gate, and how it reaches the project (own
  `project_id`, or through a parent such as `blog_articles` / `calendar_events`
  / `forecast_learning_locks` / `products` / `company_offers`), is
  `export::TABLES`; the marketing calendar's tables are Implementation's. Never
  exported: `users`, `sessions`, `organizations`, `memberships`, the per-user
  `product_selection`, the migration ledger; columns left out:
  `projects.organization_id`, `projects.created_by`, `site_images.bytes` (images
  keep name and type). A test fails when a new table is neither mapped nor
  excluded. Rows are JSON objects of the stored columns, in a stable order (by
  content), all read in one read-only repeatable-read snapshot and scoped by
  membership (another user: 404).
- The panel of «Экспорт всего проекта» as live (progress, «Файл сформирован…»,
  «Браузер получил файл на скачивание.», «Gate: N. Время: X,X с.», «Скачать ещё
  раз», «Закрыть», the error lines); a failed gate export shows the live
  `alert`.
- Not ported: legacy diagnostics (raw vs recalculated statuses, runtime models,
  code references) — the `structure` statuses are the rewrite's readiness;
  `globalStores` / migration logs (no such stores); «Сохранить как…»
  (`showSaveFilePicker`), the localhost `~/Downloads` route. The rewrite's slug
  drops «ъ», «ь» (legacy turns them into `-`).
- **Restore compatibility:** none. The files are not `guru-project-content-v1`
  (no legacy `workspace`), so legacy «Восстановить из копии» rejects them
  («Неизвестный формат…»), and the rewrite has no restore from a file yet; a
  restore would read `guru-project-export-v1`.

---

## Gate-independent tools

| Tool                                                      | What it does                                                                                                                                                                                                   | Rewrite note                                                                                                                                                                                                                                                    |
| --------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **«Сейчас» guide** (`now-guide.js`)                       | Registry of every readiness unit across gates; completion %, current step, missing list, deep link to the exact field. Preflight vs after-launch split. `search-launch` route (12 steps → verdict).            | Done 2026-12-06 as the «Навигатор» goal catalog + «Быстрые маршруты» (`GET /api/projects/{id}/navigator`, [05-navigator.md](05-navigator.md)); `search-launch` replaced by the catalog route «Яндекс Директ · Поиск». The per-block missing-field lists remain. |
| **Project passport / data sources** (`passportSourcesV1`) | Public proof of Yandex bindings per source (`webmaster                                                                                                                                                         | metrika                                                                                                                                                                                                                                                         | direct | wordstat`): target, connectionId, resource id/account, Direct ownership. | `data_source_bindings` table; credentials separate and encrypted. |
| **Platform relations**                                    | Single owner of product↔category relations; period algebra; Brown calculator.                                                                                                                                  | Relations → `product_categories` table. Periods and Brown → domain module.                                                                                                                                                                                      |
| **Brown price calculator** (`prototip_roi_brown.html`)    | Standalone/iframe calculator: План продаж, Себестоимость, Цена, Финансовый результат, Проверка. Stores in `localStorage brown-roi-calculator-v1:<key>` (not project-scoped!). Posts `{aov, margin}` to parent. | Becomes a React component with model persisted in `unit_economics`.                                                                                                                                                                                             |
| **Site block editor / Tilda blocks**                      | Captions, CTA, delivery & legal page editors and audits; Tilda block codes per logical block projected into every page editor.                                                                                 | Part of Analytics product pages.                                                                                                                                                                                                                                |
| **Platform deletion**                                     | Confirmed deletion of product/category by stable id; builds a plan across all stores («Что будет изменено»); backup first; CAS write.                                                                          | Becomes FK cascades + a dry-run endpoint that lists affected rows.                                                                                                                                                                                              |
| **Project restore**                                       | Restore from export (`guru-project-content-v1`) or `*.workspace.json`; always creates a new project «… (восстановлено DD.MM.YYYY)».                                                                            | Import endpoint; legacy importer (see data-model doc). Not built; the rewrite's `guru-project-export-v1` is not legacy-compatible («Gate header exports»).                                                                                                      |
| **Export**                                                | `guru-project-content-v1` (full workspace + global stores + per-gate content + diagnostics), CSVs, Gate 7 CSV/PDF.                                                                                             | Gate header exports done 2026-12-06 as JSON endpoints («Gate header exports» above); CSV/PDF server-side.                                                                                                                                                       |
| **Company offer versions / CTA sync**                     | Version history of company offer and CTAs; read-only CTA picker from offer records.                                                                                                                            | `strategy_value_versions` table.                                                                                                                                                                                                                                |
| **Upstream links**                                        | Read-only projection of Implementation Search metrics back into earlier gates.                                                                                                                                 | Query, not stored.                                                                                                                                                                                                                                              |
| **Access code**                                           | `ACCESS_CODE = "1111"` in localStorage is the only «auth».                                                                                                                                                     | Replace with real auth.                                                                                                                                                                                                                                         |

The «Эффективность и факторы» section also reads the confirmed business outcomes
of the selected company or product shown in Gate 4. The period is the
application cohort from the confirmed Direct report. Subsequent receipts and
refunds retain their operation dates and update that cohort. Net profit appears
only for a completely confirmed set of amounts and expenses.

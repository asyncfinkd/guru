# Gates 0–2: Starting point, Analytics, Traffic readiness

Storage ids `gate-0`, `gate-1`, `gate-2`; displayed numbers match. See
[00-gates-overview.md](00-gates-overview.md) for shared concepts.

---

## Gate 0 · Точка отсчёта (Starting point)

**Question answered:** what do we sell, to whom, why, with what message, and
what does the marketing system look like _today_ — so later changes can be
compared before/after.

Source of truth for this section: the live legacy render (`renderGateTable`
override `legacy/app.js:22634`, card order `app.js:61197`, statuses
`guruGate0BlockReadiness` `app.js:61314`, sidebar `now-guide.js:1115`). Earlier
docs listed results, diagnostics and the fixation date as Gate 0 blocks; in the
current product they live in the **Passport** (see below), not in the gate.

### Project passport («Паспорт проекта») — a page of its own, outside the gates

Opened from the sidebar («Паспорт проекта»); ends with «Открыть стратегию в Gate
0 →».

1. **Компания** (fields save automatically): «Название проекта» (= project
   name), «Сфера деятельности» (niche), «Сайт», «География», «Краткое описание
   деятельности» (optional).
2. **Ассортимент**: «Добавить категорию» («Название категории»), «Добавить
   продукт/услугу» («Название продукта или услуги», «Тип продукта или услуги»,
   «Категория»). Shown grouped by category (collapsible), «Без категории» last
   when non-empty; a product appears in full under its primary category and as a
   link «Name ↗» under additional ones. «Редактировать», «Удалить» per entry.
   - Product type (continuum): «Не указан», «Чистый товар», «Товар с
     сопровождающей услугой», «Гибрид», «Услуга с сопровождающим товаром»,
     «Чистая услуга».
3. **Подключение источников данных** (ported 2026-12-06 with the Yandex
   connection; flow, codes and storage in
   [integrations/yandex.md](../integrations/yandex.md)): «Укажите адрес сайта
   проекта.» when the project has no site; four sources Яндекс Вебмастер /
   Метрика / Вордстат / Директ, each «Не подключён» / «Подключён» with
   «Подключить» / «Обновить» and two toggles, one open at a time per source:
   - «Подключить» runs the next step for the source: Yandex OAuth (PKCE, state
     bound to a cookie), then finding the project resource (Webmaster host = the
     site, Metrika counter = «ID счётчика» of Gate 2 or the counters of the
     site, Direct advertiser), «Выберите ресурс проекта» when several are found.
     «Обновить» re-checks the rights; on Директ it starts the statistics import
     instead (2026-12-06, a background job: «Обновляем…», then «Данные
     обновлены.» / «Директ формирует отчёт, повтор запланирован.» / «Директ
     ограничил частоту запросов, повтор запланирован.» / «Ошибка получения: …» /
     «Ошибка получения: автоматические повторы исчерпаны. …»;
     [integrations/yandex.md](../integrations/yandex.md) «Direct report
     import»). Вордстат runs no request: «Нужны каталог Yandex Cloud и серверный
     ключ…» (no Cloud key) or the budget text, and opens the guide. Without the
     server OAuth app or token key: «Не настроено: на сервере нет
     OAuth-приложения Яндекса или ключа шифрования токенов.» and «Подключить» is
     disabled.
   - «Как предоставить доступ»: except Вордстат, «Сайт проекта · <site>» /
     «Счётчик проекта · <bound counter or «ID счётчика» of Gate 2> · из настроек
     проекта» / «Рекламный кабинет · <advertiser login> | Не подтверждён»,
     «Логин получателя · <authorized login> | Не подтверждён» with «Скопировать
     логин» (Direct: role and the role note), and the status: «Укажите адрес
     сайта проекта.», «Права подтверждены через API…», «Права ещё не
     проверены…», «Текущая проверка не подтвердила доступ.» + the code text, or
     «Для проверки нужен авторизованный аккаунт в «Подключении источников
     данных».»; then «Что сделать», «Где нажать / Как проверить» (first «Открыть
     …» with the service link), «Сверка» and the help links, texts as legacy
     `GURU_PASSPORT_DELEGATION`.
   - «Подробности»: Аккаунт (login · role, else «Не авторизован»; Вордстат: the
     server key), Ресурс проекта (name · site · account · №id, else «Не
     привязан»), Доступ через API («Подтверждён» / «Отклонён» / «Не
     подтверждён»), Последняя проверка, Последнее обновление (Директ: the time
     of the newest API import + « · данные по <последний день>», else «Не
     выполнялось»; the other sources have no import yet), Диагностика (the last
     code); the resource choice; «Проверить права», «Авторизовать заново»,
     «Отключить».
   - The line under a card: the last action's result, else «Доступ истёк или
     отозван…» for a revoked grant, else the last error, texts as legacy
     `GURU_PASSPORT_SOURCE_ACTIONS`. «Показатели проекта» below.
4. Metrics: «Текущие результаты», «Диагностика точки отсчёта» (company,
   product), «Контрольная дата фиксации» — later slice.

#### Project passport · Показатели проекта (ported 2026-12-06)

After «Подключение источников данных». Scopes: the company, then «Продукты и
услуги» grouped like «Ассортимент» (per category «N позиций»): «Показатели
страницы категории» for each real category, a product in full under its primary
category and as «Name ↗» (opens it) under additional ones.

- **Период оценки** per scope (legacy `GuruPassportPeriods`, stored per scope):
  «Дата изменений»; «Продолжительность» 7 дн. «Оперативный контроль» / 14 дн.
  «Промежуточная оценка» / 28 дн. «Основной период оценки» (default) / «Своя»
  «При недостаточной статистике или длительном цикле продаж» with «Количество
  дней» (whole 1–550, default 42). A new change date or duration sets «Начало
  исходного периода» = change − N days and «Начало оценки» = change + 1;
  «Уточнить периоды и методология» (opens by itself when a start was moved) lets
  both starts be moved, «Восстановить автоматические даты» resets them; the two
  methodology paragraphs follow.
- Periods: baseline `[from, from+N−1]`, evaluation `[after, after+N−1]`; reasons
  in order «Укажите целое число дней от 1 до 550.», «Укажите фактическую дату
  внесения изменений.», «Укажите начало исходного периода и периода оценки.»,
  «Дата окончания выходит за допустимые границы.», «Исходный период должен
  закончиться до даты изменения.», «Период оценки начинается после дня
  изменения.». With a plan: elapsed = days from the evaluation start to today
  (Moscow), clamped to 0…N; «Прошло E из N дней», «Осталось R дн.», status
  «Ожидается начало оценки» / «Предварительные» / «Ожидается статистика»,
  replaced by «Нет подключённых источников» once E > 0 with nothing tracked;
  «Данные получены за 0 из E прошедших дней. Полнота проверяется по каждому
  показателю.»
- **Rows** «Исходные показатели / Текущие показатели / Динамика (% · направление
  изменения)», each «Ожидаемый источник: …». Company: Трафик · визиты,
  Посетители (Метрика); Показы / Клики / CTR / Средняя позиция · органический
  поиск (Вебмастер); Показы / Клики / CTR · реклама (Директ); Заявки, Звонки
  (Метрика); Лиды всего, Конверсия (Расчёт GURU); Расход (Директ); CPL, CPA
  (Расчёт); Целевые визиты / Достижения · подтверждённая цель Метрики, Конверсия
  · целевые визиты / визиты (Метрика); Оплаченные продажи, Выручка, Прибыль,
  Средний чек (Учёт продаж / CRM); ROMI, ДРР (Расчёт). A page has «Визиты /
  Посетители с входом через страницу», Просмотры страницы, Уникальные посетители
  страницы, Отказы / Глубина просмотра · входные визиты, Длительность входных
  визитов, then the company rows from the organic ones on.
- Value text (both cells): on a page without a confirmed landing «Нет
  подтверждённого URL в Gate 0» (or «Общий URL нескольких позиций · данные не
  распределяются») for Метрика/Вебмастер rows; page Заявки / Звонки — the
  product lead / call texts; goal rows without a confirmed goal «Не настроена
  подтверждённая цель в Gate 2»; other source rows «Источник не подключён»;
  computed and sales rows «Нет данных». «Динамика» says «Не оценено» with the
  same text, or «Цель или соответствие не подтверждены» / «Не хватает исходных
  величин» / «Нет подтверждённого учёта продаж».
- Landing: the «Платформа» URL of the product / category on the site's origin
  (no credentials or fragment, UTM tags dropped, not the home page), unique
  among all catalog pages; «Посадочная страница категории / продукта / услуги ·
  Gate 0» shows it or «URL берётся из существующих данных. Адрес не
  подтверждён.».
- **Sources in the rows** (legacy `guruPassportV7ScopeModel` phase): a Метрика /
  Вебмастер / Директ row whose source is not «Подключён» says «Источник не
  подключён»; connected without confirmed periods «Нет данных»; with periods
  «Получение данных» while the passport fetch runs, «Ошибка получения» / «Ошибка
  получения: <code text>» after a failed one, a provider notice (e.g. «Отчёт ещё
  уточняется Директом…»), else «Ожидается статистика». Pages only know the
  connection (their figures are not fetched yet).
- **Facts and dynamics** (company scope, ported 2026-12-06, Webmaster organic
  rows and Metrika goal rows 2026-12-07; `passport_assessment`; fetch:
  integrations/yandex.md «Passport fetch»). Windows: the whole baseline; the
  available evaluation days = evaluation start … min(end, yesterday); the pair =
  the last d baseline days and the first d evaluation days, d = the days the
  source is complete through. Slices `baseline` / `before` / `after` per source.
  Per row: right = the newest `after` slice, left = the `before` slice paired
  with it (else the slice equal to the planned baseline, else the newest).
  Comparison (legacy `guruPassportV7Comparison` + `guruPassportMeasureDelta`):
  both sides; periods confirmed; neither partial («Неполный срез»); right = the
  available pair through its end and left = its baseline side («Фактические
  срезы за другие даты»); equal lengths, baseline before evaluation, one source,
  one currency («Различаются источники, охват или методика»). Two API slices
  that are not a pair → «Полнота сопоставимых периодов не подтверждена
  источником». Change d = right − left (rounded to 1e-8): headline «Без
  изменений» (d = 0 on a zero base), the relative change ±x% (positive base),
  else «Не рассчитано»; «Рост / Снижение / Не изменился · ±d <unit>» (п. п. for
  %, ₽, поз., с); tone good / bad by direction (volume rows — визиты,
  посетители, показы, клики — are neutral with «Изменение объёма»; Расход,
  Средний чек, Глубина, Длительность neutral with «Оценка зависит от цели»; a
  positive change on a non-positive base «Процент не определяется при
  неположительной базе»). A ratio whose denominator side is 0 (CTR ← показы,
  конверсия ← визиты, …) is «Не рассчитано» with «Знаменатель равен нулю».
  Tracked: визиты, посетители (Метрика connected), органика показы / клики
  (Вебмастер connected), реклама показы / клики (Директ connected, company
  only); coverage N = the longest compared run of a tracked metric («Данные
  получены за N из E прошедших дней»); column headers = the compared run's
  periods « · N дн.» (else «Не определён»). Status: «Итоговые» when the period
  is over and every tracked metric is compared over all N days; «Получение
  данных» while a fetch runs; «Нет подключённых источников» once E > 0 with
  nothing tracked; «Часть показателей подтверждена» when only Direct is final;
  else the period status. A value cell shows the value with its unit, «<period>
  · доступный срез» when its period differs from the header, «Неполный срез»; a
  known row shows its source instead of «Ожидаемый источник: …» and «Даты и
  источник» (Исходный / Текущий срез: period · source · API · received).
- Product/category Direct facts use the scope's own confirmed dates, account,
  landing and campaign placement. Refresh requests the missing distinct baseline
  and elapsed current windows. Complete exact slices or disjoint complete daily
  slices can be reused; overlapping aggregate reports cannot be clipped or
  summed. Source coverage reports received days against the full baseline and
  elapsed current days in Moscow. For example, 08–12 December is five of the
  fifteen completed days of a 07–29 December evaluation as of 22 December.
  Unconfirmed assignments and missing reports leave the corresponding metrics
  unknown. Auxiliary goal reports are independent of core traffic metrics.
- Site-scan redirects of landings and manual / report baselines (legacy
  `guruPassportMetricModel` fallbacks) are not ported yet.

### Gate page: two sections

**Компания** — «Проект целиком: сведения, цель, платформа, инфраструктура,
каналы — без привязки к конкретному продукту.» Collapsible blocks (closed by
default), each with a status pill, in this order:

| #   | Block (as shown)                                                                        | Key                  | Counted |
| --- | --------------------------------------------------------------------------------------- | -------------------- | ------- |
| 1   | Базовые сведения · Компания                                                             | `basic-info`         | yes     |
| 2   | Цель проекта и ограничения                                                              | `project-goal`       | yes     |
| 3   | Цель бренда                                                                             | `brand-purpose`      | yes     |
| 4   | Сегментация · Компания                                                                  | `segmentation`       | yes     |
| 5   | Позиционирование · Компания                                                             | `positioning`        | yes     |
| 6   | УТП · Компания (optional, «Не требуется» when untouched)                                | `usp`                | **no**  |
| 7   | Оффер и CTA · Компания                                                                  | `offer`              | yes     |
| 8   | Фундамент ключевых слов · Компания                                                      | `keyword-foundation` | yes     |
| 9   | Текущее состояние маркетинговой системы · Компания (platform, infrastructure, channels) | `marketing-system`   | yes     |

Above the blocks: a read-only summary «Стратегическая основа · Компания» (built
with the strategy slice).

**Продукт/Услуга** — «Один селектор «категория → позиция» ниже управляет всеми
блоками этого раздела.»

- «Для какой категории фиксируем данные?» — categories as «Name · X/Y готово»,
  plus «Без категории · X/Y готово» when uncategorised products exist; under it
  «Продуктов/услуг: N · Заполнено: R · Требуют заполнения: N−R».
- «Для какого продукта фиксируем данные?» — disabled until a category is chosen;
  options suffixed « · ✓ Заполнен» / « · В работе» / « · Не начато». Changing
  the category selects its first product. The chosen category and product are
  saved on the server per user and project
  (`GET/PUT /projects/{id}/product-selection`, as legacy kept them in the
  workspace); a saved category or product that was deleted reads as not chosen.
- Filter chips «Все N» / «Заполнены N» / «Не заполнены N» over the chosen
  category's products («Заполнены» = product block ready).
- Gate 0 only **selects** products; the catalog is edited in the Passport (and
  later in the platform tree).
- One counted block: **Продукт, сегмент и задача клиента · Продукт/Услуга**
  (`product`) for the selected product — JTBD ≤4, segments (picked from company
  segments), positioning 1, USP 1, offers ≤3 (rational / irrational / social +
  unified offer + CTA primary/secondary/alternative), keyword foundation,
  product description. Values inherit project → category → product with
  `draft | needs_confirmation | confirmed`.
- Between the selector and the product block, for the selected product (legacy
  `guruV194ProductSelectHtml`, in this order): **Бизнес-цель · Продукт/Услуга**
  and **Стратегическая основа · Продукт/Услуга**. Neither is counted.

### Бизнес-цель · Продукт/Услуга (not counted)

Legacy `g5DirectGoalEditor` (`gate5-optimization.js`, the last-loaded
definition). One business goal per product; Forecasting and Evaluation read it
later («Gate 0 → Бизнес-цель продукта»). Header «Бизнес-цель · Продукт/Услуга»
with a save note: «Автосохранение» (nothing saved), «Сохраняется…», «Сохранено»
(the plan is valid), «Черновик сохранён» (saved but not valid), «Не удалось
сохранить». Every edit is saved, valid or not
(`crates/domain/src/product_goal.rs`,
`GET/PUT /projects/{id}/products/{product_id}/goal`, `If-Match`, 0 = none yet).
If another tab saves first, the editor keeps the local draft and pauses
autosave. The user can preview the saved goal, discard the draft, or explicitly
replace the saved version. Replacement uses the version shown in the preview and
asks again if the goal has since changed. A new saved version refreshes the
dependent company and product forecasts, the product's reports, and unit
economics for that product and its project summary.

- **Fields:** «Показатель» («Выберите показатель», «Заявки», «Продажи»,
  «Выручка», «Прибыль», «Окупаемость»); «Период оценки» («По 7 дней» = `weekly`,
  «По датам» = `range`; default `range`); the target, labelled «Минимум заявок /
  продаж / выручки / прибыли» + « в неделю» (weekly) or « за период» (+ «, ₽»
  for money), «Окупаемость за период, %» for ROI, «Целевое значение» without a
  metric; «План продаж за весь период, ед.» (hidden without a metric and for
  «Продажи»; hint «Сколько изделий или оказаний услуги запланировано за весь
  период. Нужно для юнит-экономики, не заменяет целевой показатель.»); «Условия
  цели» (placeholder «Какой результат засчитывается», ≤ 2000); «Начало периода»;
  «Конец периода» (range) or «Длительность, недель» (weekly); «Бюджет на весь
  период, ₽» («Не задан»); «Допустимая стоимость результата, ₽» («Не задана»).
- **Per-metric details:** the target, «Условия цели» and «Допустимая стоимость
  результата» are kept per metric (switching the metric shows that metric's
  values; a weekly and a period target are kept apart). Values typed before any
  metric is chosen move to the first metric chosen.
- **Kinds:** «Заявки», «Продажи» = count; «Выручка», «Прибыль» = money;
  «Окупаемость» = rate (always a period target, may be negative).
- **Plan** («План на период»): weekly target applies to count and money in
  `weekly` mode. End = start + 7·weeks − 1 days (weekly) or the entered end.
  Target total = target × weeks (weekly target) or the target. Errors: target
  «Введите целое число от 1.» (count: integer ≥ 1) / «Укажите число с точностью
  до двух знаков.» (money < 0); end «Укажите дату не раньше начала периода.»;
  weeks «Укажите целое число недель, которое помещается в период расчёта.»;
  budget, allowed cost «Укажите сумму от 0 ₽ с точностью до копеек.»; planned
  sales «Введите целое число от 1.». Missing, in order: «показатель», «целевое
  значение», «начало периода», «длительность» (weekly) / «конец периода». Valid
  = nothing missing and no error.
  - With a plan: the total («40 заявок», «150 000 ₽», «12 %»), «dd.mm.yyyy –
    dd.mm.yyyy · минимум каждые 7 дней» or « · цель за весь период»; weekly
    target: «Цели по неделям» rows «from – to · ≥ value» (more than 4 weeks: the
    first two, «…», the last). Without: «Пока без плана» and «Заполните: …» (or
    the weeks error).
  - Count metrics only: «Средняя стоимость заявки / продажи, чтобы уложиться в
    бюджет» = «до» ⌊budget·100 / total⌋ / 100 ₽ («Нужен план на период» /
    «Укажите бюджет на весь период»); «Экономический предел · Gate 1» — the
    unit-economics limit, not built yet: «Нужен лимит заявки / продажи с
    подтверждённым источником в юнит-экономике». When the allowed cost × total
    exceeds the budget: «При средней цене X на выполнение плана потребуется Y.»
  - Footer «Достижимость цели оценивается в Gate 5.»
- Not ported: legacy's chooser between several migrated goals of one product (we
  keep one per product).

### Стратегическая основа · Продукт/Услуга (read-only, not counted)

Legacy `guruStrategicFoundationHtmlV237`. Header «Стратегическая основа ·
Продукт/Услуга» with the product name; a preview of the filled values among
«Основная задача клиента (JTBD)» (the first JTBD sentence), «Сегмент ЦА» (the
first chosen segment's unified wording), and «Оффер» (the first offer's unified
wording) or, without one, «УТП»; «Показать подробности» / «Свернуть подробности»
around nine numbered steps
(`GET /projects/{id}/products/{product_id}/foundation`):

1. «JTBD» — a card per JTBD with a filled sentence, the first «№1 · Основной
   JTBD», others «№N · Дополнительный JTBD», with «N финальных» (final keywords
   from Gate 1 — not built yet, so 0) and «→ Открыть JTBD в источнике». No JTBD
   → «Выберите основной JTBD». No final keywords → «Финальные ключевые слова не
   сформированы».
2. «Сегмент ЦА» — a row per chosen company segment with a unified wording
   («Сегмент ЦА», or «Сегмент ЦА N» when several), the company segment's name
   above (else «Основной сегмент» / «Дополнительный сегмент N»), extras «Кто»
   (demographics) and «Потребность» (need/response), and «Другие характеристики»
   with «География», «Ценности» (psychographics), «Поведение»; → «Gate 0 · ЦА
   компании». None → one empty «Сегмент ЦА».
3. «Поисковый интент» — the product page's intent from «Платформа» (hand-chosen,
   else detected) without the «+N»; extra «Дополнительно» = secondary intents
   joined by « · »; complete at confidence ≥ 60; → «Gate 0 · Платформа».
4. «УТП» — the product's own unified USP.
5. «Оффер + CTA» — the first product offer's unified wording with its filled
   CTAs («Основной CTA», «Вторичный CTA», «Альтернативный CTA»); complete =
   wording + primary CTA; empty → «Оффер не заполнен в источнике».
6. «Название продукта/услуги» — the catalog name; → «Паспорт проекта ·
   Ассортимент».
7. «Утверждённое описание» — the approved description; complete when its status
   is «Готово».
8. «Посадочная страница» — the product page URL from «Платформа»; → «Gate 1–2»
   in legacy, here → «Gate 0 · Платформа».
9. «Позиционирование» — own unified wording, else the company's; the source says
   «Продукт/Услуга» or «Весь проект».

Empty values read «Не заполнено в источнике». Row status: complete → «Готово»,
anything entered → «В работе», else «Не начато». Each «→ …» opens and scrolls to
the source block.

### Стратегическая основа · Компания (read-only, not counted)

At the top of the company section (legacy
`guruStrategicFoundationCompanyHtmlV310`; the same panel opens Gate 1). Header
«Стратегическая основа · Компания» with a status pill, a preview of the filled
values among «Цель проекта» (primary goal), «Сегмент» (primary segment's unified
wording), «Позиционирование», «УТП», and «Показать подробности» / «Свернуть
подробности» around seven numbered steps (`crates/domain/src/foundation.rs`,
`GET /projects/{id}/company-foundation`):

1. «Цель бренда · Компания» — row «Цель бренда» (unified wording), → «Gate 0 ·
   Цель бренда».
2. «Цели проекта · Компания» — a row per active goal, primary first («Основная
   цель», «Дополнительная цель N»), with «Основной показатель», «Целевое
   значение», «Срок», «Допустимый бюджет, ₽», «Допустимая стоимость результата,
   ₽» («Не заполнено»); without goals one empty «Основная цель». → «Открыть цель
   в Gate 0».
3. «Сегменты · Компания» — a row per active segment, primary first («Основной
   сегмент», «Дополнительный сегмент N»), value = unified wording, → «Открыть
   сегмент в Gate 0»; none → an empty «Основной сегмент» → «Gate 0 · Сегментация
   · Компания».
4. «Позиционирование · Компания» — row «Позиционирование».
5. (no heading) row «УТП · Компания»; untouched → «Необязательно».
6. «Оффер и CTA · Компания» — a row «Единый оффер» per offer (primary segment's
   first, then other active segments', then unlinked; by creation) with the
   segment label above (name, else «Основной сегмент» / «Дополнительный сегмент
   N»; «Сегмент архивирован»; «Сегмент не выбран») and «Основной / Вторичный /
   Альтернативный CTA»; empty wording → «Оффер не заполнен в источнике». None →
   empty «Оффер 1».
   - **Version history** (legacy `company-offer-versions.js`,
     `guruCompanyOfferHistoryHtmlV1` / `guruCompanyCtaHistoryHtmlV1`; each offer
     row carries `history`, oldest first): the wording is a button («Показать
     историю оффера») that toggles «История оффера», also reachable from a clock
     icon (title «История оффера») shown only when the offer has unified-offer
     versions. Each CTA with versions of its own gets a clock icon «История:
     <CTA label>» that toggles that CTA's history inline. Entries are the same
     as in Gate 1 «Целевая аудитория · Компания» → «Approving the offer and
     CTAs»: newest first, «Актуальная версия» / «Предыдущая версия», date-time
     ru-RU («Дата не указана»), text («Пустой оффер» / «Пустой CTA»), «Было: …»,
     the reason (Gate 0 versions «Уточнено в Gate 0 · Оффер и CTA»), and for the
     offer the collapsible «Потребность на момент утверждения» and «Выгоды Gate
     0 на момент утверждения» when filled. Read-only: legacy has no restore or
     compare. Legacy's virtual first version «Состояние Gate 0 до включения
     истории» only covers offers saved before history existed; every save here
     is versioned, so it does not apply.
7. «Фундамент ключевых слов · Компания» — a collapsible «Подтверждённые фразы» /
   «Подтверждённых фраз пока нет» with «N ключевых слов» (1 ключевое слово, 2–4
   ключевых слова), → the block.

Empty values read «Не заполнено в источнике». Row status: complete → «Готово»
(brand purpose / positioning: unified filled; goal: all six fields; segment: all
seven; offer: the offer block's completeness), anything entered → «В работе»,
else «Не начато». Each «→ …» opens the block and scrolls to it. Panel status:
ready when there is an active segment and an offer with a wording and a primary
CTA linked to an active segment; otherwise in progress when brand purpose,
segmentation, positioning, offers or the goal has started or any company keyword
phrase exists (USP excluded); else not started.

### Цель проекта и ограничения (`project-goal`)

Company-wide; the single source of the project goal used later by Forecasting
(gate-8).

- **Goals:** up to **3 active** goals, exactly one of them «Основная цель» while
  any is active; the others «Дополнительная цель 1/2» (primary first, then
  creation order). Each goal has:

| Field          | Label                              | Type                                                                                                                                       | Hint                                                                                                    |
| -------------- | ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------- |
| `description`  | Какой результат нужно получить     | text ≤ 2000                                                                                                                                | Определите критерий зачёта результата (например, заявка с действующим контактом) и дату начала периода. |
| `metric`       | Основной показатель                | one of Заявки `leads`, Продажи `sales`, Выручка `revenue`, Прибыль после рекламы `profit`, CPL `cpl`, CPA `cpa`, Окупаемость рекламы `roi` | Выберите один итоговый показатель…                                                                      |
| `target_value` | Целевое значение                   | number ≥ 0, ≤ 2 decimals                                                                                                                   | Цель за весь период в единицах показателя.                                                              |
| `deadline`     | Срок                               | date                                                                                                                                       | Последний день периода; начальную дату укажите в описании.                                              |
| `budget`       | Допустимый бюджет, ₽               | money                                                                                                                                      | Максимальный рекламный расход за тот же период.                                                         |
| `allowed_cost` | Допустимая стоимость результата, ₽ | money                                                                                                                                      | Максимум за один засчитанный результат.                                                                 |

- Actions: «+ Добавить цель» (disabled as «Максимум 3 активные цели»; a new goal
  is primary only when no goal is active), «Сделать основной», «Архивировать»
  (archiving the primary makes the oldest remaining active goal primary), «Архив
  целей · N» with «Восстановить» (only while fewer than 3 are active; restored
  goal is primary only when none is active). Archived goals without a
  description show «Цель без формулировки».
- A project with no goals at all shows one empty «Основная цель»; it is created
  on the first saved field.
- Fields save automatically; each goal is versioned (`If-Match`).
- Note under the block: only the primary goal drives Forecasting KPIs;
  additional goals change neither forecast nor budget.
- **Экономические параметры компании** (collapsible): «Средний чек», «Целевой
  CPA» — money, project-level, versioned separately.
- **Status:** no active goal has any field filled → «Не начато»; all 6 fields of
  the primary goal filled → «Готово»; otherwise «В работе». Economics do not
  affect the status.

### Цель бренда (`brand-purpose`)

Company-wide («Весь проект»). Lead: «Опишите практическую пользу бренда и более
высокий смысл, затем вручную соберите из них единую формулировку цели бренда.»

| Field        | Label                           | Hint                                                                                      | Placeholder                                                                     |
| ------------ | ------------------------------- | ----------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| `functional` | Функциональная цель             | Какую практическую пользу бренд создаёт для клиентов и общества.                          | Например: помогать выбирать долговечные вещи с понятным происхождением          |
| `higher`     | Высшая цель                     | Какое позитивное изменение бренд стремится поддерживать в долгосрочной перспективе.       | Например: сделать осознанное потребление естественной частью повседневной жизни |
| `unified`    | Единая формулировка цели бренда | Самостоятельная формулировка — функциональная и высшая цели автоматически не склеиваются. | Сформулируйте цель бренда одним предложением                                    |

- Text, trimmed, ≤ 2000 chars each; the unified text is written by hand, never
  glued from the other two.
- Saved automatically, versioned (`If-Match`, 0 = never saved).
- **Status:** none filled → «Не начато»; all three → «Готово»; otherwise «В
  работе».

### Сегментация · Компания (`segmentation`)

Lead: «Зафиксируйте основной сегмент компании и при необходимости до четырёх
дополнительных. Активные сегменты доступны продуктовым блокам через область
«Весь проект».» Header «Сегменты компании» · «N из 5 активных · один основной
сегмент.»; filter chips «Все» + one per segment (view only, not saved; clicking
a segment from «Все» shows only it, further clicks add/remove, never empty).

Each segment, titled by its name or «Основной сегмент» / «Дополнительный сегмент
N», badge «Основной»/«Дополнительный»:

| Field            | Label                                | Hint                                                                         | Placeholder                                               |
| ---------------- | ------------------------------------ | ---------------------------------------------------------------------------- | --------------------------------------------------------- |
| `name`           | Название сегмента                    | Короткое понятное название.                                                  | Частные покупатели (primary) / Корпоративные клиенты      |
| `geography`      | География                            | Где находится клиент.                                                        | Например: Москва и Московская область                     |
| `demographics`   | Демография / характеристики компании | Кто этот клиент.                                                             | Например: женщины 25–40 лет / владельцы малого бизнеса    |
| `psychographics` | Психография                          | Какие у него ценности, установки, интересы и образ жизни.                    | Например: ценит индивидуальность и осознанное потребление |
| `behavior`       | Поведение                            | Как он выбирает, покупает и использует продукт.                              | Например: изучает отзывы и сравнивает предложения         |
| `need_response`  | Потребность / реакция                | Что для него важно и на какое предложение он реагирует.                      | Например: реагирует на персонализацию и понятные сроки    |
| `unified`        | Единая формулировка сегмента         | Самостоятельная формулировка — пять полей выше автоматически не склеиваются. | Сформулируйте целевой сегмент одним предложением          |

Below the name: «Портрет ЦА: не связан с этим сегментом. Мотивы и сомнения
хранятся в портрете Gate 1.», or «Открыть связанный портрет» when a Gate 1
portrait is linked (see «Целевая аудитория · Компания»).

- Name ≤ 200 chars, other fields ≤ 2000; trimmed. Names are unique among
  **active** segments of the project (case-insensitive, whitespace collapsed):
  «Название сегмента уже используется в этом проекте.»
- Up to **5 active** segments: «+ Добавить сегмент» / «Максимум 5 активных
  сегментов». A new segment is primary only when none is active. «Сделать
  основным».
- «Удалить» archives after confirmation «Удалить сегмент «X»? Он исчезнет из
  продуктов и связанных разделов. Запись сохранится для восстановления.»
  Archiving the primary makes the oldest active segment primary (legacy left the
  project without a primary; the rewrite keeps exactly one while any is active).
- «Архив сегментов · N»: unified text or «Сегмент без формулировки»;
  «Восстановить» only below 5 active and when no active segment has the same
  name («Название уже занято активным сегментом»). Restored segment is primary
  only when none is active.
- With no segments the block shows only «+ Добавить сегмент». Fields save
  automatically; each segment is versioned.
- **Status:** no active segment, or none has any field → «Не начато»; every
  active segment has all 7 fields → «Готово»; otherwise «В работе».

### Позиционирование · Компания (`positioning`)

Company-wide («Весь проект»). Lead: «Зафиксируйте позиционирование один раз для
всего проекта. Эти же данные доступны в продуктовом входе при выборе области
«Весь проект».»

| Field            | Label                                | Hint                                                                     | Placeholder                                                |
| ---------------- | ------------------------------------ | ------------------------------------------------------------------------ | ---------------------------------------------------------- |
| `category`       | Категория                            | С чем клиент сравнивает компанию.                                        | Например: авторская одежда и подарки                       |
| `key_difference` | Ключевое отличие                     | Чем компания отличается от конкурентов или альтернатив.                  | Например: превращаем винтажные материалы в уникальные вещи |
| `basis`          | Основание                            | Какой факт подтверждает это отличие.                                     | Например: каждую вещь создаёт мастер вручную               |
| `unified`        | Единая формулировка позиционирования | Одно короткое предложение, синтез трёх полей выше. Ориентир: 10–15 слов. | Сформулируйте позиционирование одним коротким предложением |

- Text, trimmed, ≤ 2000 chars each. Saved automatically, versioned (`If-Match`,
  0 = never saved).
- «Ключевое отличие» is reused later by competitor comparison (Gate 1).
- **Status:** none filled → «Не начато»; all four → «Готово»; otherwise «В
  работе».

### УТП · Компания (`usp`)

Company-wide, optional (small «Необязательно» on top). Not counted in gate
progress.

| Field           | Label                    | Hint                                                                          | Placeholder                                                          |
| --------------- | ------------------------ | ----------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| `client_gets`   | Что получает клиент      | Какой продукт, возможность или конкретное преимущество он получает.           | Например: уникальную вещь, созданную вручную                         |
| `client_change` | Что меняется для клиента | Что становится лучше, проще, выгоднее, безопаснее или значимее после покупки. | Например: может выразить свою индивидуальность без массового дизайна |
| `uniqueness`    | Уникальность             | Чем эта выгода отличается от предложений конкурентов или альтернатив.         | Например: каждая вещь существует в единственном экземпляре           |
| `strength`      | Сила предложения         | Почему эта выгода достаточно важна, чтобы повлиять на выбор клиента.          | Например: позволяет подарить вещь с личной историей                  |
| `unified`       | Единая формулировка УТП  | Одно предложение, синтез 4 полей выше. Ориентир: 8-15 слов, ~50-100 символов. | Сформулируйте УТП одним предложением                                 |

Under the unified label an example: «Пример (Domino's, доставка пиццы, 1979):
«Пицца за 30 минут — или бесплатно». (Позже отменили из-за аварий курьеров —
обещание должно быть реально выполнимым.)»

- Text, trimmed, ≤ 2000 chars each. Autosaved, versioned (`If-Match`, 0 = no
  current УТП).
- At most one current УТП per project. «Удалить УТП» (shown when any field is
  filled; confirm «Убрать УТП из действующей стратегии компании?») moves it to
  history and leaves an empty form. History is shown read-only under
  «Сохранённые варианты УТП» as the unified line and the parts joined by « · »,
  newest first.
- **Status:** nothing filled → «Не требуется» (legacy label «Необязательно»);
  unified filled → «Готово»; otherwise «В работе».
- Legacy's «Требуется сверка» / «Подтвердить УТП» only reconcile imported legacy
  copies; with no import (ADR 0002) they do not apply.

### Оффер и CTA · Компания (`offer`)

Lead: «Сформулируйте предложение, укажите основной CTA и свяжите оффер с
сегментом. До пяти активных офферов.» Header «Офферы компании», «N из 5
активных».

- Up to **5** offers per project, in creation order. «+ Добавить оффер»
  (disabled «Максимум 5 активных офферов» at 5). Legacy has no delete and no
  user archive (its archive only held migrated overflow), so neither exists
  here.
- Each offer is a collapsible «Оффер N» (the first open by default) with «Для
  сегмента:» — a select of the **active** company segments (primary first, named
  like in «Сегментация», placeholder «Выберите сегмент»). If the linked segment
  was deleted, the offer shows «Сегмент недоступен» and the placeholder becomes
  «Выберите другой активный сегмент»; the link is kept until changed. Only an
  active segment (or the current link) can be chosen.
- Three lenses (label / hint / placeholder):
  - `rational` Рациональное / «Что объективно получает клиент: выгода, цена,
    качество, скорость, удобство, гарантия, экономия, функциональность.» /
    «Например: бесплатная доставка и гарантия на 12 месяцев»
  - `irrational` Иррациональное / «Какой внутренний мотив затрагивается:
    желание, страх, статус, безопасность, контроль, признание, принадлежность,
    самовыражение и т. д.» / «Например: уверенность, что подарок действительно
    запомнится»
  - `social` Социальное / «Какой социальный фактор усиливает выбор: мнение
    группы, авторитет, экспертность, репутация, социальная норма, статусная
    среда, подтверждение другими.» / «Например: выбор подтверждён отзывами
    покупателей»
- `unified` «Единый оффер компании» / «Одно предложение, синтез трёх линз выше.
  Ориентир: 12-20 слов, ~80-140 символов.» / example «Пример (Sears, розничная
  торговля по каталогу, XIX век): «Удовлетворение гарантировано — или вернём
  деньги».» / placeholder «Сформулируйте единый оффер одним предложением».
- CTA levels (single-line, ≤ 200 chars; placeholder = example; a «Превью» button
  shows the value or the example):
  - `cta_primary` Основной CTA / «Главное действие к целевому результату.
    Пример: Купить.» / «Купить»
  - `cta_secondary` Вторичный CTA / «Более лёгкий шаг для клиента, который ещё
    не готов к основному действию. Пример: Узнать подробнее.» / «Узнать
    подробнее»
  - `cta_alternative` Альтернативный CTA / «Другой путь продолжить
    взаимодействие. Пример: Связаться.» / «Связаться»
- Texts trimmed, ≤ 2000 chars. Autosaved, versioned per offer (`If-Match`).
- **Versions:** each save that changes the unified offer or a CTA appends a
  version (field, new value, time; offer versions also keep the three lenses at
  that moment). They are shown in «Стратегическая основа · Компания» step 6 (on
  the Gate 0 and Gate 1 pages) and in Gate 1 «Целевая аудитория · Компания»
  («История оффера», «История: <CTA>»); the «Оффер и CTA» form itself shows no
  history, as in legacy.
- **Status:** no offers, or nothing filled in any (segment, lenses, unified,
  CTAs) → «Не начато»; every offer has all three lenses, the unified offer, the
  primary CTA and an **active** segment → «Готово»; otherwise «В работе».

### Фундамент ключевых слов · Компания (`keyword-foundation`)

Lead: «Соберите кандидатов из четырёх единых формулировок стратегии компании.
Подтвердите только те фразы, которые должны стать источником компанийной таблицы
спроса в Gate 1.» Head «Весь проект», then «Фундамент ключевых слов · Компания»
with «Кандидаты из единых формулировок сегментации, позиционирования, цели
бренда и оффера компании. Только 2–4 слова; в Gate 1 попадают только
подтверждённые фразы.» Summary «N предложено · M подтверждено» (non-empty
phrases only).

A list of phrases, in the order they were added. Each phrase has a **source**
(`manual` «Вручную», `generated` «Сгенерировано», `imported` «Импортировано»)
and a **status** (`draft` «Черновик», `confirmed` «Подтверждено»). Phrases are ≤
200 chars, trimmed; empty rows are allowed while typing and are not counted.

- **«Сгенерировать кандидатов»** (disabled, with «Сначала заполните хотя бы одну
  единую формулировку стратегии компании.», when every source is empty).
  Sources, in this order: the unified line of every active segment, of
  positioning, of brand purpose and of every offer.
  - Tokens: lower-case, `ё`→`е`, words of letters/digits (inner hyphens or
    dashes kept), dropping one-letter non-numbers and the stop words
    (prepositions, pronouns, auxiliaries and «клиент», «клиента», «клиенты»,
    «хочет», «хотят», «нужно», «становится», «получить», «получает»,
    «благодаря»; full list in `crates/domain/src/keyword.rs`).
  - Candidates: every run of 2–4 consecutive tokens of each text, minus phrases
    already in the list (normalised: lower-case, `ё`→`е`, punctuation → space).
    Ranked by: number of distinct sources containing it (desc), occurrences
    (desc), closeness of length to 3 words, first appearance.
  - Selection, at most **15** per run: first up to `min(2, ⌊15 / k⌋)` rounds
    where each of the `k` sources that has a text of ≥ 2 tokens takes its best
    unselected candidate, then the rest by rank.
  - New phrases are `generated` / `draft` and remember the strategy fingerprint
    (FNV-1a of the four sources' texts). A generated draft whose fingerprint
    differs from the current one shows «Стратегия изменилась с момента
    генерации». After a run: «Последний запуск: добавлено N».
- **«+ Добавить вручную»** adds an empty `manual` / `confirmed` row and focuses
  it. Rows are edited in place (placeholder «Введите ключевую фразу»), autosaved
  on blur.
- **«✓ Подтвердить»** on a draft; **×** removes a phrase.
- **«Экспорт CSV»**: `keyword-foundation-company-<project-slug>.csv` with
  columns `phrase,source,status` (non-empty phrases).
- **«Импорт CSV/XLS/XLSX»** (file picker `.csv,.xls,.xlsx`; another extension →
  «Выберите файл CSV, XLS или XLSX.»; an unreadable workbook → the server's «Не
  удалось прочитать файл. Сохраните его как CSV, XLS или XLSX.»; no phrase → «В
  файле не найдено ни одной непустой фразы.»). A CSV is one table; an XLS/XLSX
  is read on the server (`POST /api/spreadsheet/rows` → `sheets`) and **every
  sheet** is a table, in workbook order, each from the first column of its used
  range (legacy SheetJS). Each table detects its own header and «Итого»; repeats
  are dropped across all tables; the dialog says «Формат ГУРУ» when any table
  has our header (`parseKeywordTables`). Rules per table: our format
  (`phrase,source,status` header keeps source and status) or any table whose
  first column holds phrases (an optional header «phrase», «keyword»,
  «keywords», «query», «фраза», «запрос», «ключевая фраза», «ключевое слово»;
  rows from «Итого» on are ignored) → `imported` / `draft`. Delimiter `,` `;` or
  tab, detected from the first line. Empty rows and in-file duplicates are
  dropped. Then a dialog «как применить N фраз?»: «Добавить к существующим»
  (case-insensitive duplicates skipped) or «Заменить полностью» (asks «Заменить
  удалит N уже подтверждённых слов — продолжить?» when there are confirmed
  phrases).
  - Not ported, by design: legacy also keeps the metric columns of an imported
    row on the phrase (`importedMetricsV1`: volume, query count, clicks, click
    price, bid, budget, traffic, plus `importColumnsV1`), but no live screen
    reads them for this list — the Gate 1 «Спрос · Компания» rows take their
    metrics from their own table (`gate1CompanyBrandDemandReconcileV345`), and
    the only reader is «Семантика страницы», which keeps its own copy (ported
    there). Nothing user-visible depends on them.
  - Wordstat: this block has no Wordstat control on the live site (Wordstat
    appears only in the passport and Gate 1 demand, and needs a Yandex API key
    we do not have), so nothing is ported here.
- **Status:** no non-empty phrase → «Не начато»; all non-empty phrases confirmed
  → «Готово»; otherwise «В работе».

### Текущее состояние маркетинговой системы · Компания (`marketing-system`)

Three sections: «Платформа», «Инфраструктура», «Каналы».

**«Платформа»** — «Основной сайт и ассортимент задаются в Паспорте. Здесь
настраиваются конкретные страницы и их назначение.» Every page has a URL field
(placeholder «Вставьте ссылку», any text ≤ 2000, trimmed). An emptied URL is
kept as «cleared» (no fallback).

- **«Из названия»** (shown while the URL is empty and the name gives a slug; not
  for the home page): slug = lower-case name, Cyrillic transliterated
  (`а→a … ё→yo, ж→zh, х→kh, ц→c, ч→ch, ш→sh, щ→shch, ъ/ь→"", ы→y, э→eh, ю→yu, я→ya`),
  anything else but `a-z0-9` → `-`, collapsed and trimmed. Address
  `<origin of the passport website>/<slug>` (or `/<slug>` without a valid
  http(s) site), with `-2`, `-3`… while another page already has the same
  origin + path (trailing `/` ignored).
- «Фундаментальные страницы»: «Главная страница» (its URL is the passport
  website, a link to the passport, «Указать сайт в Паспорте» when empty) and
  «Контакты».
- «Коммерческие страницы» (Страница / Тип / Что это / URL): the catalog hub
  («Каталог (Хаб)», name editable), then every passport category followed by its
  positions (a position appears under each of its categories; «Что это» = its
  continuum), then «Без категории» positions. Names link to the passport; the
  catalog itself is edited there (legacy drag-and-drop and the position picker
  stay in the passport). Then hand-added pages: name, type «Категория» / «Товар»
  (with its category) / «Лендинг» / «Другая», URL, ×; category and position
  pages come before «Дополнительные страницы».
- «Юридически обязательные страницы»: a disclosure «Требуется: N · Нужно
  уточнить: M · Обязательные URL: d из p» / «Условия проекта заполнены: x из y»
  with «Условия проекта для проверки по законодательству России. Ответы
  используются в Gate 1 и Gate 2.» and the questions («Уточнить» = unanswered):
  - Персональные данные: «Сайт обрабатывает персональные данные?» (Да/Нет); if
    yes «Каково основание обработки?» (согласие / только договор / иное); if
    consent «Инструментам аналитики или рекламы нужно согласие?».
  - Бизнес-модель: «Кто покупает товары или услуги?» (B2C / B2B / B2C и B2B /
    Продаж нет).
  - Тип реализации (when there are sales): «Что реализует компания?» (товары с
    доставкой / без доставки / услуги / товары с доставкой и услуги / товары без
    доставки и услуги); for B2C with goods «Физлица могут купить товар
    дистанционно?»; unless that is a distance sale, «Как покупатель знакомится с
    условиями договора?» (публичная оферта / индивидуальный договор).
  - Использование сайта: «Как пользователи используют сайт?» (9 modes → rules
    not required / recommended / required / unknown; never blocking); when rules
    are recommended or required «Где опубликованы или будут опубликованы
    правила?» (в оферте / отдельная страница; blocking only when required).
  - Rows (Страница или элемент / URL страницы или раздела), each with its
    decision label and «Когда требуется» (legal explanation + «Источник» link):
    «Контакты и сведения о продавце» (B2C; URL falls back to Контакты),
    «Политика обработки персональных данных» (personal data), «Согласие на
    обработку персональных данных» (basis = consent), «Cookie-баннер с
    согласием» (consent and tracking consent; no URL, «Проверяется в аудите
    сайта»), «Публичная оферта» (distance retail or a public offer; not for no
    sales or an individual contract outside B2C goods), «Пользовательское
    соглашение» (by site mode; in the offer → «Используется адрес оферты»),
    «Условия возврата» (B2C services, or goods sold at a distance; services-only
    returns need no URL), «Доставка / гарантии» (goods with delivery), «Оплата»
    (B2C; URL falls back to Доставка). Rows that are not needed are dimmed. Full
    rules: `crates/domain/src/platform.rs`.
  - Note: «Политика должна быть доступна публично. Для остальных сведений
    укажите адрес страницы, где они размещены. Согласие оформляется отдельно от
    других подтверждений.»
- «Страницы, усиливающие конверсию»: «О нас / история бренда», «СТРАНИЦА БЛОГА»,
  then hand-added pages (name, URL, «Добавлено вручную», ×). «Портфолио / кейсы»
  (live 2.3.526): there is no portfolio block or case list in Gate 0 — a
  hand-added page named exactly «Портфолио / кейсы» (trimmed; either group) is
  the executor of the Gate 3 tool «Статьи / кейсы · Tilda Потоки», which reads
  «Готово» once that page has a URL (02 «Company 5A tools»).
- «Служебные страницы»: «Страница 404», «Страница «Спасибо»».
- Every platform table has «Интент» and «Источник» columns. «Источник» is a
  «Карточка аудита» link to Gate 1 (cookie banner: «Баннер» in the intent
  column; service pages: no source; hand-added conversion pages: «Добавлено
  вручную»).

#### «Интент» (search intent of a platform page)

- Keys: `fixed:<key>` (home, contacts, catalog, about, blog, not_found,
  thank_you, legal page keys), `category:<id>`, `product:<id>`, `custom:<id>`.
  Manual choices live in `platform.intents` (primary + up to 2 secondary);
  unknown keys → 422.
- Detection (`intent::detect`): 404 → «—»; home → navigational + commercial 88;
  contacts (or name with контакт/адрес/телефон) → navigational + transactional
  85; about → navigational + informational 82; delivery → informational +
  transactional 78; legal pages → informational 76; blog → informational 85;
  hub/category → commercial + transactional 82; «цены» → commercial +
  transactional 83; product → transactional + commercial 82; landing → 64 (45
  for «лендинг»/«без названия»); anything else 45.
- Label: primary name, «+N» for secondaries; confidence < 60 or no primary →
  «Требует проверки». Confidence: ≥ 80 «Высокая», ≥ 60 «Средняя», else «Требует
  проверки». Manual choice → 100, «Поисковое намерение выбрано вручную.»
- Popover: per intent its description and three example queries built from the
  page name; «Почему так определено»; «Изменить» (saved on choice); «Вернуть
  автоопределение» for manual ones.

Row status (shared options): «Выбрать» (empty), «Работает» `works`, «Требует
улучшения» `needs_improvement`, «Не работает» `broken`, «Отсутствует» `missing`,
«Не требуется» `not_needed`. «Не работает» and «Отсутствует» highlight the row.

- **«Инфраструктура · Компания»** — «Подключены ли аналитика, настроены ли цели,
  есть ли CRM, размечены ли ссылки.» Default rows (group → name, hint):
  - Аналитика: Яндекс Метрика («счётчик установлен, цели настроены, вебвизор
    включён»), Google Analytics 4 («счётчик установлен, конверсии настроены»).
  - Лиды и коммуникации: CRM («подключена, воронка настроена, лиды
    фиксируются»), UTM-разметка («шаблон UTM зафиксирован, все ссылки
    размечены»), Коллтрекинг («номера подменяются, звонки фиксируются в
    аналитике»), Уведомления о заявках («Email / Telegram уведомления приходят
    мгновенно»).
  - SEO-инфраструктура: Яндекс Вебмастер («сайт подтверждён, sitemap отправлен,
    ошибки проверены»), Google Search Console («сайт подтверждён, sitemap
    отправлен, индексация проверена»).
  - Рекламные кабинеты: Яндекс Директ («аккаунт создан, доступы выданы, счёт
    пополнен»), Google Ads («аккаунт создан, доступы выданы»), VK Ads / Meta Ads
    («аккаунт создан, пиксель установлен»), Telegram Ads («аккаунт создан,
    пополнен»).
  - «+ Добавить инструмент» asks «Название элемента:» and appends a custom row
    (name ≤ 200) after the defaults; only custom rows have ×.
- **«Каналы · Компания»** — «Что сейчас запущено — Яндекс Директ, VK, SEO, SMM,
  геосервисы.» Default rows (group = channel → platform, type, materials):
  Платная реклама (Яндекс Директ Поиск / РСЯ / Мастер кампаний, Google Ads
  Search / Display, VK Ads Таргет, Meta Ads Feed / Reels, Telegram Ads Посевы /
  Ads), Органика (SEO Страницы сайта), Геосервисы (Яндекс Карты, Google Business
  Profile — Карточка организации), SMM (VK, Telegram, Instagram, YouTube);
  materials as in legacy (`crates/domain/src/marketing.rs`). Default rows:
  status only.
  - «+ Добавить канал» appends a custom row; its «Элемент» («Название канала» =
    type), «Платформа» and «Роль / назначение» (= channel) are inputs, with ×.
    At most 30 custom rows per section.
- **Таблицы** (the live legacy override `gate0-marketing-source-links.js`;
  `crates/domain/src/marketing_view.rs`). Both sections use one table «Элемент /
  Платформа / Роль / назначение / Статус / Источник» with group rows, and «N из
  M работают» over the shown rows.
  - Infrastructure cells: platform/role by name — Метрика Яндекс/Аналитика, GA4
    Google/Аналитика, CRM —/Работа с лидами, UTM —/Атрибуция, Коллтрекинг
    —/Аналитика звонков, Уведомления Email / Telegram/Уведомления о лидах,
    Вебмастер Яндекс/SEO, GSC Google/SEO, the ad accounts Яндекс / Google / VK /
    Meta / Telegram/Рекламный кабинет; other names show «—» and their group. The
    hint is the role tooltip, the comment the name tooltip. CRM's platform cell
    is the comment input «Система приёма заявок» (other comments are kept but no
    longer edited).
  - Channel cells: element = type, platform, role = channel group, materials as
    the role tooltip.
  - «Источник»: «Gate 2 ↗» (Готовность к трафику) for every default
    infrastructure row (labels: «Яндекс Метрика · счётчик проекта», «Google
    Analytics 4», «Приём заявок · Компания», «UTM-разметка», «Коллтрекинг»,
    «Email-уведомления», «Яндекс Вебмастер», «Google Search Console», «<кабинет>
    · рекламный кабинет»); «Gate 3 ↗» (Реализация) for Директ Поиск / РСЯ /
    Мастер кампаний, VK Ads Таргет (product plan) and the two organization cards
    (company). Legacy's button says «Gate 4» (its storage id) while its tooltip
    says Gate 3; we show the displayed number. Other rows, custom rows and
    hidden rows show «—» («Связанный блок не указан»). Title «Открыть: Gate N ·
    <label>».
  - **Visibility** («Неиспользуемые инструменты · N», collapsed, below the
    table): a row is hidden when its status is «Не требуется» or its tool is
    switched off project-wide. Tool keys come from normalised names via aliases
    (e.g. «Яндекс Вебмастер» → yandex_organic; channels by platform + type:
    Директ Поиск → yandex_search, Telegram «Контент / посевы» →
    telegram_content). Per table the decision is the status of the tool's rows
    (a working duplicate wins, then «Не требуется»); infrastructure overrides
    channels. Switched off: tools decided «Не требуется»; a family (Google: GA4,
    GSC, Google Ads + campaigns, Business, YouTube; Meta: Meta Ads, Instagram,
    Facebook; Telegram: Ads, seeding, content) when all its anchors (Google:
    GA4, GSC, Google Ads; Meta Ads; Telegram Ads) are off — members that work
    stay unless their parent is off; email when two of Google/Meta/Telegram are
    off and email was never decided; a family's members when the family is off;
    campaigns of a switched-off Google Ads / Яндекс Директ.
- The whole block is one document saved with `If-Match` (default rows by key,
  custom rows in order).
- **Status:** items = every infrastructure and channel row's status («Не
  требуется» counts as chosen) plus the «Платформа» items: the home page
  (passport website), the catalog hub URL, every category and position URL,
  «Контакты», «О нас», the blog page, every required legal URL, every blocking
  legal question, and every hand-added page's URL. None filled → «Не начато»;
  all → «Готово»; otherwise «В работе». (So a passport website alone puts the
  block «В работе», as in legacy.)

### Продукт, сегмент и задача клиента · Продукт/Услуга (`product`)

For the product chosen in the selector. Parts, in order: JTBD, «Сегментация ·
Продукт/Услуга», «Позиционирование · Продукт/Услуга», «УТП», «Оффер и CTA ·
Продукт/Услуга», «Фундамент ключевых слов · Продукт/Услуга», «Описание
продукта/услуги». All seven parts are built.

- **Inheritance:** segments and positioning resolve to the product's own
  records, else the company's (segments: the company segments chosen for the
  product, all by default). The USP, offers and the keyword foundation never
  inherit from the company. (Legacy also had category-scope records; they only
  came from migrated data, which we do not import — ADR 0002.)
- **JTBD** — head «JTBD» / «Когда…, я хочу…, чтобы…», counter «JTBD · N из 4».
  Each JTBD: «В какой ситуации» («В какой ситуации у клиента возникает
  потребность», e.g. «нужно выбрать подарок близкому человеку»), «Какой клиент
  хочет» («Что клиент хочет сделать или получить», e.g. «найти небанальный
  подарок»), «Получить результат» («Зачем ему это, какой конечный результат
  нужен», e.g. «подарок вызвал искреннюю радость»), each ≤ 1000, trimmed; ×
  removes it. «Единая формулировка JTBD» («Когда…, клиент хочет…, чтобы…», with
  the Christensen / McDonald's example) is built from the parts: «Когда
  {situation}, клиент хочет {desired_action}, чтобы {result}.» with «…» for
  empty parts. «+ Добавить JTBD» adds an empty one; at 4: «Лимит: 4 JTBD».
- **Сегментация · Продукт/Услуга** — head «Сегменты компании», «N из M для
  продукта · данные обновляются вместе с компанией.» «Изменить выбор» opens «Все
  сегменты» plus a checkbox per active company segment. At least one stays
  checked (unchecking the last is ignored; 422 `segment_ids` «Выберите хотя бы
  один сегмент.»); checking every one = «Все сегменты». Default (nothing saved)
  = all. A chosen segment that is archived drops out; none left → «Выберите
  сегменты компании для продукта.»; no company segments → «Добавьте сегменты в
  «Сегментация · Компания».» The chosen segments are shown read-only with the
  company fields (name, badge «Основной»/«Дополнительный», five parts, unified);
  with more than one, the «Все» / per-segment chips filter what is shown (view
  only, not saved). Legacy «Сохранённые уточнения продукта» only came from
  migrated data — not ported (ADR 0002).
- **Позиционирование · Продукт/Услуга** («Категория + отличие от конкурентов») —
  the same four fields as the company positioning, hints speak of «продукт»;
  under the unified field the Avis example «Пример (Avis, прокат автомобилей,
  1962): «Мы всего лишь №2. Поэтому стараемся больше».». No own record → a box
  «Унаследовано: Весь проект» with the company unified wording (else its filled
  parts joined by « · ») and «Общее значение проекта», button «Переопределить
  для продукта» (copies the company values into an own record), plus an empty
  form: typing creates the own record. Own record → × «Удалить позиционирование»
  drops it and the product inherits again. Versioned (`If-Match`, 0 = none).
- **УТП** («Главное обещание выбора») — the product's own, never inherited from
  the company: the same five fields, hints and Domino's example as «УТП ·
  Компания». An empty form until something is typed; then × «Удалить УТП» drops
  it (no history for products). Versioned (`If-Match`, 0 = none).
- **Оффер и CTA · Продукт/Услуга** («Один оффер с собственным CTA в одной
  записи») — up to 3 offers per product, never inherited. Each «Оффер N» (×
  «Удалить оффер») has the company offer's lenses «Рациональное» /
  «Иррациональное» / «Социальное», «Единый оффер» (Sears example) and «Основной
  / Вторичный / Альтернативный CTA» with previews; no segment link. Text ≤ 2000,
  CTA ≤ 200, trimmed. «+ Добавить оффер» with «Офферы · N из 3» once there is
  one; at 3: «Лимит: 3 оффера». Each CTA has «Из существующих»: a panel «{CTA} ·
  Из существующих», «Выбор заменит только это поле. Источник останется без
  изменений.», search «Поиск по CTA или источнику», choices grouped «Продукты и
  услуги» (same product first, then others by name) and «Компания», each
  «value» + «owner · Оффер N»; one entry per owner and wording (case and spaces
  ignored); the field's current value is disabled with « · Уже в поле»; empty:
  «Сохранённых вариантов этого уровня пока нет. Введите CTA в поле.» / «Ничего
  не найдено. Попробуйте другой запрос.»; «Вариантов: N». Picking fills only
  this field and saves.
- **Фундамент ключевых слов · Продукт/Услуга** — the same list, actions and CSV
  rules as «Фундамент ключевых слов · Компания», but per product and never
  inherited («Кандидаты из единых формулировок JTBD, сегмента, позиционирования,
  УТП и оффера этого продукта. Только 2–4 слова, без автоматической записи в
  Gate 1.»; summary third item «Только этот продукт»; empty strategy: «Сначала
  заполните хотя бы одну единую формулировку стратегии.»).
  - Sources, in order: `jtbd` (each JTBD sentence without placeholders),
    `segments` (the chosen company segments, primary first), `positioning` (own,
    else the company's), `usp`, `offers` (the product's offers) — their unified
    texts; the fingerprint is over these five.
  - Export `keyword-foundation-<product-slug>.csv`; the import dialog title
    «Фундамент ключевых слов · как применить N фраз?», «Заменить полностью» hint
    «Текущий список будет заменён содержимым файла.»
  - **Overlaps** with other products' phrases: exact (same normalised phrase) or
    possible meaning overlap (both have ≥ 2 distinct stems — Russian stem: drop
    the first matching ending of a fixed list when ≥ 4 letters remain — at most
    one word apart in count, and every stem of the shorter one is shared). A
    badge «Точно N · Похоже M» (N/M = products) opens «Ключевое слово», a radio
    list «Закрепить за продуктом или услугой» (this product «Проверяемый
    запрос», then each related product with «Точное совпадение: …» / «Возможное
    смысловое пересечение: …») and «Отмена» / «Закрепить» («Изменить
    закрепление» when pinned). Pinning stores the decision for the normalised
    phrase; when the chosen product has no exact phrase yet it is added there
    with the same source and status (every source row stays). A decision is
    active only while the chosen product still has the phrase.
  - A phrase pinned to another product shows «За другим продуктом» (title
    «Закреплено за X; исходный статус сохранён») and is left out of «N
    предложено · M подтверждено».
- **Описание продукта/услуги** — one approved text per product, the one every
  channel reads. Hint «Ориентир: 1 абзац, 2–3 предложения, 200–300 знаков. Что
  это и для кого → задача → выгода → отличие с доказательством. …»; its own
  status pill; «Из: …» lists the filled sources (else «Сначала заполните данные
  анализа продукта»); «Итоговая формулировка» (placeholder «Описание появится из
  заполненных источников», meter «N симв. · ориентир 200–300»), «Обновить из
  анализа» and «Утвердить описание» («Утверждено» when nothing needs approval).
  Draft and approved text ≤ 2000.
  - Sources, in order: «Каталог» (the catalog description), «ЦА» (the chosen
    company segments, primary first), «JTBD» (filled sentences),
    «Позиционирование» (own, else the company's, when its unified wording is
    filled), «УТП» and «Оффер и выгоды» (the product's own, with a unified
    wording), «Ключевые слова» (own confirmed phrases not pinned to another
    product).
  - Synthesis (`description::synthesize`): up to five sentences — (1) the first
    offer, else the catalog description, else «{name} — {descriptor}»
    (descriptor = positioning category, else the first keyword not containing
    the name), else the name; (2) the USP, else the positioning; (3) the offer's
    rational benefit, else «Что получает клиент»; (4) the positioning basis,
    else the USP uniqueness; (5) the first segment's «Потребность / реакция»,
    else the first JTBD result. Trailing `. ! ? ;` and spaces cut, duplicates
    (case and spaces ignored) dropped, each ends with «.»; when the first
    sentence lacks the name it becomes «{name} — {first letter lowercased}…». No
    sources → empty.
  - The editor shows the product's own draft, else the approved text, else the
    synthesis. Typing saves a draft (an emptied field stays empty). «Обновить из
    анализа» replaces it with the synthesis, asking «Заменить сохранённые правки
    новым черновиком из анализа?» when the text differs from both. «Утвердить
    описание» stores the trimmed text as approved (empty → 422 `text`), drops
    the draft and remembers a signature of the sources.
  - Notes, first match: «Источники обновились · проверьте формулировку»
    (approved and the sources changed since), «Правки сохранены как черновик»
    (approved and the draft differs), «Утверждено для всех каналов», else
    «Черновик из анализа · проверьте и утвердите»; while typing «Черновик
    сохранён» (or the edited note when approved).
  - Own status: no approved text → «В работе» with a draft, else «Не начато»;
    approved → «Готово», «В работе» when edited or the sources changed. For the
    product block only an edit counts: a source change alone keeps the part
    complete.
- **Status** (per product; also shown in the product selector): every part
  complete → «Готово»; anything filled (including inherited company values) → «В
  работе»; else «Не начато». JTBD is complete when there is at least one and
  each has all three parts; segments, positioning and USP when a resolved
  unified wording is filled; offers when there is at least one and each has
  «Единый оффер» and «Основной CTA»; the keyword foundation when at least one
  phrase of its own (not pinned elsewhere) is confirmed; the description when an
  approved text is unedited.

### Block statuses and gate progress

- Statuses: «Не начато», «В работе», «Готово», «Проблема», «Не требуется».
- **Базовые сведения**: required facts are name, niche, website, geography
  (description optional). None filled → «Не начато»; all four → «Готово»;
  otherwise «В работе».
- **Цель проекта и ограничения**, **Цель бренда**, **Сегментация · Компания**,
  **Позиционирование · Компания**, **УТП · Компания**, **Оффер и CTA ·
  Компания**, **Фундамент ключевых слов · Компания**, **Текущее состояние
  маркетинговой системы · Компания**: see their sections above.
- Other blocks: rules land with their slices; until then «Не начато».
- **Gate progress** (sidebar «N блоков, прогресс X%»): N = counted blocks (9 for
  Gate 0); X = round(100 · (ready + not_required + 0.5 · (in_progress +
  problem)) / N).
- The product block counts for the selected product; with no product it is «Не
  начато».

### Passport and catalog rules (rewrite)

- Text fields trimmed, empty → not set; description ≤ 2000 chars, other facts
  ≤ 200. Website: scheme `https://` added when missing, only `http`/`https` with
  a host, stored as typed (Cyrillic domains stay readable).
- Passport is saved with `If-Match: <version>` (version 0 = never saved).
  Project name is saved through the project itself.
- Category and product names: trimmed, inner whitespace collapsed, 1–200 chars,
  unique per project ignoring case.
- A product has at most one primary category and any number of additional ones;
  the primary is never also additional; all in the same project; no category is
  allowed. Deleting a category unlinks it; a product whose primary is deleted
  keeps the additional ones and has no primary.
- Order: creation order. Edits use `If-Match: <version>`.
- The project time zone (IANA, default `Europe/Moscow`) is stored with the
  passport but not shown; the calendar uses it.

---

## Gate 1 · Аналитика (Analytics)

**Question answered:** is there demand, who is the audience, who are the
competitors, are the site pages right, what may a lead cost.

### Company scope

- **Стратегическая основа · Компания:** read-only summary of Gate 0 company
  strategy.
- **Спрос · Компания (company demand)** — see the section below. (Live legacy no
  longer has the SERP marking here; that is «Сравнение проектов · Компания».)
- **Сравнение проектов · Компания** — see the section below.
- **Целевая аудитория · Компания** — see the section below.
- **Структура сайта — аудит · Компания** (17 page cards) — see the section
  below. Technical SEO checks (robots, redirects, meta robots, CWV via PageSpeed
  LCP<2.5s CLS<0.1 Perf≥70, alt, SSL) **moved to Gate 2**.
- **SEO-аудит:** not a block on live 2.3.526 (older docs called it a read-only
  roll-up of site audit, Вебмастер, redirects, project comparison). Locate it on
  the live site before porting anything from it.
- Live inventory and porting status of every block:
  [04-live-inventory.md](04-live-inventory.md).

### Спрос · Компания

The company demand summary displays the number of unrated queries from the
entire company comparison list. Its button opens the existing comparison query
list filtered to «Не оценена». An unavailable comparison source is shown
separately from a count of zero.

- **Rows:** one per _confirmed_ company phrase of «Фундамент ключевых слов ·
  Компания», in list order, matched by normalized phrase. A repeated phrase
  (same normalized key) is listed under «Повторяющиеся подтверждённые фразы не
  включены в расчёт: …» and not counted. It is one shared list with Gate 0: «+
  Добавить слово» adds a `manual` confirmed phrase (or confirms an existing
  draft with the same key); empty → «Введите ключевое слово», already listed →
  «Это слово уже есть в списке». «×» deletes every company phrase with that key.
- **Metrics** (free text, trimmed, ≤ 64 chars), stored per normalized phrase, so
  a removed word keeps its metrics and gets them back when it returns: Объём
  показов/мес, Примерное количество запросов, Переходы/мес, Цена клика, руб.,
  Ставка, руб., Примерный бюджет, руб.
- **Confirmed Wordstat frequency (company and product demand):** the same
  normalized phrase key owns a separate manual observation (source = Wordstat,
  nonnegative frequency, region, exact inclusive report dates, query type and
  operator pattern, receipt date). The query type describes comparable report
  settings, e.g. quoted queries with fixed words; use the same description for
  equivalent operator settings. Existing «Примерное количество запросов» remains
  the legacy estimate and is never automatically confirmed as Wordstat. No paid
  API request is involved. Gate 1 and Gate 3 derive the band from the same
  observations. Within each scope, group valid observations by region, exact
  dates and query type; sort frequencies ascending. For \(n\) observations the
  lower threshold is the zero-based element at floor((n − 1) / 3), and the upper
  threshold is at ceil(2 × (n − 1) / 3). Values below the lower threshold and at
  it when thresholds differ are НЧ; values above the upper threshold and at it
  when thresholds differ are ВЧ; all others are СЧ. With equal thresholds, tied
  values on the threshold are СЧ. Missing, invalid or no longer matching
  observations are shown as unconfirmed. Always show cohort size and both
  thresholds. Intent/JTBD and relevance remain independent of frequency.
- **Status:** no words → «Не начато» («Добавьте ключевые слова»); every word has
  all six metrics (0 is a value) → «Готово»; else «В работе». Header: «Метрики
  заполнены: N из M слов».
- **Итого:** numbers are read leniently (spaces dropped, `,`→`.`, other
  characters removed, unparsable → 0). Volume, queries, clicks and budget are
  summed; price and bid are click-weighted averages over rows with a value and
  clicks > 0, «—» when there are none. Shown with up to 2 decimals without
  trailing zeros; budget always with 2 decimals.
- **Sort** by «Примерное количество запросов»: by default descending; none /
  ascending / descending; empty or non-numeric values last, ties keep list
  order.
- **Import with metrics** «Импорт CSV / XLS / XLSX с метриками» (XLS/XLSX: the
  first sheet, read on the server by `POST /api/spreadsheet/rows`): the header
  is the first row with ≥ 2 filled cells whose second cell is not a number (rows
  above it are metadata). Columns by header words: показ+месяц → volume;
  количество/число запросов → queries; переход+месяц → clicks; цена клика / CPC
  → price; ставк / bid → bid; бюджет → budget; «Объём трафика» only counts for
  validity. Rows from «Итого» on are a footer. A row needs a phrase and only
  numeric-like metrics (`12`, `1 200,5`, `15%`, `40 ₽`); the first occurrence of
  a phrase wins. Only current confirmed phrases are updated (the file never adds
  words); a column the file lacks keeps the stored value. «Последний импорт:
  обновлено N; не импортировано M.» and the «Не импортировано» list (metadata,
  header, total and footer rows are not listed).
- **Export CSV** `brand-demand-company-<slug>.csv`: «Ключевое слово» + the six
  metric headers. «Копировать все слова»: one phrase per line.
- Not ported: «Исторический спрос · Яндекс Вордстат» (needs the Wordstat
  connection).

### Сравнение проектов · Компания

Header: «Компания · <project>», «Выберите ключевые слова, отметьте найденных по
ним конкурентов и сходство бизнеса. Сравните поисковую выдачу, посадочные
страницы и предложения прямых конкурентов.», «N колонок», Развернуть ↓ /
Свернуть ↑.

- **Поисковый запрос** (one query at a time over the «Спрос · Компания» words):
  «Обработано N из M», «Запрос K из M», hint «Скопируйте запрос, проверьте
  выдачу и отметьте найденные компании. Отметки сохраняются сразу. Затем
  завершите поиск и оцените релевантность.»; the phrase with its frequency
  («Частотность не указана» / «N запросов»); «+ Конкурент», «Копировать»,
  «Завершить поиск по выбранному запросу», «Следующий поисковый запрос».
  Relevance `high | medium | low | unrated` (Высокая / Средняя / Низкая / Не
  оценена) is rated only after the search is finished.
- **Компании · N**: «Сверху компании, которые чаще всего встречаются в ваших
  запросах, сначала близкие.» Table Конкурент / Тип / «Найден в запросах ↓»,
  filter by type, «Ничего не найдено. Сбросьте фильтр.» Types: Не
  классифицирован / Близкий конкурент (`close`) / Дальний конкурент (`far`) /
  Сосед по выдаче (`neighbor`).
- **Запросы без конкурентов · N** (list).
- **Запросы и релевантность · N**: Итог «С близкими конкурентами», «Только
  дальние и соседи», «Без данных»; «Сверху запросы, где вы встречаете близких
  конкурентов. Ниже те, где только дальние и соседи по выдаче.»; filter by
  relevance; table Запрос / «Близкие ↓» / Дальние / Соседи; «Показано N из M».
- **Конкуренты в сравнении** («Найденных конкурентов пока нет.») and the
  **Сравнение · Компания** columns. The first column «НАША КОМПАНИЯ (АВТО)»
  comes from Gate 0 and the Gate 1 «Главная» card: «Как выглядит в поиске»
  (snippet title, landing URL, description), «Регион» (Gate 0, «Открыть источник
  →»), «Что вставить в Яндекс» («Фраз: N · оценено: N · выбрано: N»; per phrase
  Копировать and Релевантность), «Позиционирование», … One column per competitor
  follows.
- Legacy overrides drawing it: `gate1-competitor-workflow.js`,
  `gate1-competitor-table-v540.js`, `gate1-company-keyword-filter.js`,
  `gate1-company-query-relevance.js`. Port from the live UI.

#### Behaviour (live 2.3.526: `gate1-company-analysis.js`, `gate1-company-keyword-filter.js`, `gate1-company-query-relevance.js`, helpers in `gate1-competitor-table-v540.js`)

**Phrases.** The block works over the rows of «Спрос · Компания» (same keys,
same order), with frequency = «Примерное количество запросов» as a number (none
→ «Частотность не указана», else «N запросов» with ru-RU grouping). Per phrase
the project stores: relevance `high | medium | low` or none, «search finished»,
«selected» (shown in the comparison). A phrase is **processed** when it is rated
and finished.

**Competitor record:** name, domain as typed, normalized site domain, type, the
phrases it was found by, search-result title and description, Позиционирование,
Сильные стороны, Слабые стороны, Что нам взять, Чем отличаться. Title in lists:
name → site domain → typed domain → «Конкурент N». Types: «Близкий конкурент»
(`close`, «Похожий ассортимент и та же аудитория / задача клиента»), «Дальний
конкурент» (`far`, «Другой ассортимент, но та же задача клиента»), «Сосед по
выдаче» (`neighbor`, «Найден по запросу, но решает другую задачу»); none → «Не
классифицирован» («Без типа» in per-query counts).

**Domain normalization** (used for matching and display): trim; a non-http
scheme → invalid; the host as typed (port and trailing dot removed, before URL
parsing) must contain a dot; parse as URL (prefix `https://` when there is no
scheme); user/password → invalid; host lower-cased, trailing dot and leading
`www.` removed; every label `[a-z0-9]([a-z0-9-]*[a-z0-9])?` (IDN becomes
punycode). Invalid → empty. Two competitors are the same company when their
normalized domains are equal.

**Visibility of competitors.** Shown (and counted in «N колонок») unless deleted
by the user or archived: a competitor is archived while none of its found
phrases is an active demand phrase **and** it has found phrases or a domain
(blank drafts stay). When one of its phrases comes back, it is shown again with
all data. «Удалить» asks «Удалить «<name / domain / конкурента>» из сравнения?
Сохранённые данные останутся в архиве.» and archives it (data kept, not shown).

**Search guide «Поисковый запрос».** Order: the one chosen in «Спрос · Компания»
«Сортировка по «Примерное количество запросов»» (shared screen state per
project, kept in the browser; default descending; none = demand list order;
phrases without a frequency last, ties keep list order). Current phrase (screen
state): the chosen one, else the first unrated phrase in that order, else the
first. Header «Обработано P из M» with a progress bar and «Запрос K из M» (K =
position in that order); it opens a list of all phrases in that order, each «N.
phrase», «Обработан / Не обработан» and «Найдено по запросу / Близкие конкуренты
/ Дальние конкуренты / Соседи по выдаче» counts; choosing one switches the
current phrase (refused with «Сначала добавьте конкурента или отмените ввод.»
while the competitor form has typed values).

- Text «Скопируйте запрос, проверьте выдачу и отметьте найденные компании.
  Отметки сохраняются сразу. Затем завершите поиск и оцените релевантность.»,
  the phrase and its frequency.
- Buttons: «+ Конкурент» (toggles the form), «Копировать» (the phrase),
  «Завершить поиск по выбранному запросу» (disabled «Поиск завершён» when
  finished), «Следующий поисковый запрос» (enabled only when the current phrase
  is finished and rated and there are ≥ 2 phrases; title «Сначала завершите
  поиск и оцените релевантность» / «Перейти к следующему запросу»).
- **Finish:** refused while the form has typed values; marks the phrase
  finished; if some competitor is found by it and it is not selected, selects
  it. Notice «Поиск завершён. Оцените релевантность.»
- **Next:** candidates = unrated phrases (all phrases if none) in the guide
  order; go to the one after the current (cyclic; the first when the current is
  not a candidate).
- Not finished: «После завершения поиска оцените релевантность запроса.» and
  «Отметки компаний уже сохранены. Завершите поиск, чтобы оценить
  релевантность.» Finished: the «Релевантность» select (Не оценено / Высокая /
  Средняя / Низкая), the button «Показать у конкурентов» / «Убрать из сравнения»
  (toggles selected), counts «Найдено по запросу: N · Близкий конкурент ·
  Дальний конкурент · Сосед по выдаче» (+ «Без типа» when > 0), and
  «Релевантность оценена. Можно перейти к следующему запросу.» / «Поиск
  завершён. Оцените релевантность, чтобы перейти дальше.»
- **Marking** a competitor found / not found for a phrase (here or in its panel)
  saves at once and makes that phrase **not finished** again.
- **Form «+ Конкурент»:** Домен (required), Заголовок в выдаче, Название, Тип
  конкурента (radio with hints); «Добавить конкурента» / «Отмена». Domain
  invalid → «Введите корректный домен или адрес сайта» (digits only → note
  «Число без доменной зоны не является адресом сайта. Укажите домен, например
  example.ru.»). Domain of an existing competitor → the button becomes «Отметить
  для запроса» (or disabled «Уже отмечен»), note «<name> уже в сравнении.
  Отметка сохранится сразу.» / «<name> уже отмечен для этого запроса.», and
  submitting only marks it for the current phrase («Компания отмечена для
  текущего запроса и сохранена. Завершите поиск.» / «Этот домен уже отмечен для
  текущего запроса. Повторно добавлять не нужно.»). New: «Введите название
  конкурента», «Введите заголовок из выдачи», «Выберите тип конкурента» when
  missing; it is added, found by the current phrase, typed; «Конкурент добавлен
  и связан с запросом. Завершите поиск.»
- No phrases: «Поисковый запрос», «Добавьте ключевые слова компании в блоке
  «Спрос».» and a link to the Gate 0 keyword foundation.

**«Компании · N»** (open by default; screen state): hint «Сверху компании,
которые чаще всего встречаются в ваших запросах, сначала близкие.», search
«Конкурент или запрос» (matches name, domain, found phrases), type buttons «Все
N» and one per present type label with its count (order Близкий, Дальний, Сосед,
then others), «Фильтр активен» + «Сбросить», head «Конкурент» / «Тип» / «Найден
в запросах» (click sorts; the same column flips direction; default found desc,
name starts asc; ties keep list order). Row: name, domain («Домен не указан»),
type, «N из M», «Топ-5» for the first five when sorted found desc; click expands
the found phrases (each jumps to that phrase) or «Нет отмеченных запросов».
Empty → «Ничего не найдено. Сбросьте фильтр.» Then **«Запросы без конкурентов ·
N»** (phrases no competitor was found by; each jumps to it; hidden when 0).

- Jumping to a phrase («Перейти к запросу» too) is refused with «Сначала
  завершите текущий поиск и оцените релевантность.» unless the current phrase is
  finished and rated.

**«Запросы и релевантность · N»** (open by default): «Итог»: «С близкими
конкурентами» (phrases with ≥ 1 close), «Только дальние и соседи» (no close, ≥ 1
far or neighbor), «Без данных» (others) and «Сверху запросы, где вы встречаете
близких конкурентов. Ниже те, где только дальние и соседи по выдаче.» Search
«Запрос или компания»; relevance buttons «Все N», then Высокая / Средняя /
Низкая / Не оценена with counts (only present ones). Head «Запрос» / «Близкие» /
«Дальние» / «Соседи»: default sort close desc, far desc, neighbor desc, list
order; clicking a number column sorts by it (desc, a second click asc), «Запрос»
returns to default. Rows grouped by relevance in that order («Высокая · N» …).
Cells: empty when the phrase was not searched (not finished and nobody found),
«–» for 0. Expanding shows «company · type» or «Компании не найдены» and
«Перейти к запросу». Footer «Показано N из M», «Фильтр активен», «Сбросить».

**«Конкуренты в сравнении»** (open by default): per competitor a checkbox
«Найден по запросу» for the current phrase, title, domain, a type select (Не
классифицирован / the three types), «Удалить», and «Данные и запросы · N»
opening: Домен (invalid → «Введите домен или URL сайта либо магазина.», value
not saved), Заголовок в выдаче, Название, and «По каким запросам найден · N из
M» with a checkbox per phrase. Empty: «Найденных конкурентов пока нет.»

**«Сравнение · Компания»** columns: filter «Все · N», «Близкие конкуренты · N»,
«Дальние конкуренты · N», «Соседи по выдаче · N» (hidden when 0); pages of 3
competitors with «Конкуренты a–b из N», ‹ ›, and a range select (hidden when ≤
3).

- Own column «Наша компания (авто)», project name, «Данные компании из Gate 0 и
  главной страницы Gate 1»: «Как выглядит в поиске» from the Gate 1 «Главная»
  card (page-settings title, landing URL from Gate 0 «Платформа», description;
  placeholders «Заголовок результата поиска», «Адрес посадочной страницы»,
  «Описание из поисковой выдачи»; until the «Главная» card is ported only the
  landing URL is known) · «Регион: <Gate 0 geography>» or «Не заполнено в Gate
  0» + «Открыть источник →» · «Что вставить в Яндекс» («Фраз: N · оценено: R ·
  выбрано: S»; phrases sorted high, medium, unrated, low, then frequency desc,
  then text; each: pick button = toggle selected, frequency, «Копировать»,
  «Релевантность») · «Позиционирование» from Gate 0.
- Competitor column: title, «Удалить», domain link with «Копировать ссылку»
  («Скопировано» / «Не удалось скопировать»), «Тип: …», «Как выглядит в поиске»
  (title, description; «Предпросмотр по введённым данным · фактический вид в
  поиске может отличаться»), Позиционирование, Сильные стороны, Слабые стороны,
  and for close and far also «Что нам взять», «Чем отличаться» (placeholder
  «Впишите ответ»).

**Status.** Analysed competitors = close and far. Required answer per analysed
competitor: the search-result text (title or description). total = analysed
count; none filled → not started; all → ready; else in progress. Header:
«Сравнение проектов · Компания», «Компания · <project>», «Выберите ключевые
слова, отметьте найденных по ним конкурентов и сходство бизнеса. Сравните
поисковую выдачу, посадочные страницы и предложения прямых конкурентов.», status
pill and «filled/total ответов близких и дальних конкурентов · » only when
total > 0, then «N колонок». The block counts in Gate 1 progress only when
total > 0.

**Rewrite deviations.** «Поисковый запрос» follows the order chosen in «Ключевые
слова компании» «Сортировка по «Примерное количество запросов»» (product
decision 2026-12-05; see «Search guide»); legacy used unrated first, then
frequency desc, then text for the current phrase and «Следующий поисковый
запрос», and the demand list order for the list and «Запрос K из M». Legacy
seeds three blank competitor columns («Конкурент 1–3», no domain, no phrases)
into every project; the rewrite starts with none (they carry no data and no
phrase can find them).

### Целевая аудитория · Компания

Live 2.3.526: `gate1-company-target-audience.js`, model in `app.js`
(`TARGET_AUDIENCE_*`, `targetAudienceResolvedValue`, `targetAudienceStatus`),
offer and CTA history in `company-offer-versions.js`.

**Model.** The block keeps its own list of audience **portraits** (legacy
`state.targetAudience.segments`), separate from the Gate 0 company segments. A
portrait may be linked to one **active** Gate 0 company segment; a company
segment has at most one portrait. Portrait fields: `name`, `who`, `jtbd`,
`problem`, `criteria`, `objections`, `value`, plus the set of fields the user
edited by hand.

**Resolved values.** For each field:

- `value` of a portrait whose linked segment is active and has a company offer
  («Оффер и CTA · Компания», the first offer with that segment) is always the
  offer's unified wording. A different text stored in the portrait is kept and
  shown in the offer history as «Ранее сохранено в этом портрете, без
  утверждения:».
- Otherwise a hand-edited field is the stored text, even when empty; a stored
  non-empty text wins next.
- Otherwise, from the linked active segment: `name` ← segment name, `who` ←
  «Демография», `value` ← unified offer; other fields stay empty.
- Benefits (`rational`, `irrational`, `social`) and the CTAs are read from the
  linked offer, never stored in the portrait.

**Header.** «Целевая аудитория · Компания», «Кого мы хотим привлечь и почему
этот человек покупает», status pill and «filled/total». Collapsed by default.
Body intro: «Здесь хранится логика аудитории. География, возраст, пол и способы
таргетинга задаются отдельно внутри конкретной рекламной кампании.»

**Tabs** («Сегменты аудитории»): «Сегмент N» per portrait in order; then «+
<company segment name>» (or «+ Сегмент Gate 0») for each active company segment
without a portrait, which creates a portrait linked to it; then «+ Добавить
сегмент» (an empty, unlinked portrait). No portraits → «Сегментов пока нет.
Добавьте первый сегмент.»

**Panel** of the active portrait (the chosen tab, else the first):

- Name button (resolved name or «Добавить название»), click → inline editor,
  saved on blur.
- Subline: `who` (when it differs from the name) and the linked segment's
  «География», joined by « · ».
- Actions: «Связать с сегментом компании» (popover «Сегмент компании · Gate 0»
  select: «Не связан» + active company segments; a segment linked to another
  portrait is refused; Escape closes), «Открыть связанный сегмент в Gate 0»
  (when linked), «Дублировать сегмент», «Удалить сегмент».
- «Дублировать» inserts a copy right after the original: every resolved field
  copied as hand-edited, name «<name> - копия» («Сегмент - копия» when empty),
  unlinked.
- «Удалить» removes the portrait at once (no confirmation in legacy) and selects
  the first remaining one. Legacy also clears campaign links to it (Gate 3
  launch campaigns; ported with them).

**Zones and rows** (label · source):

- «Потребность»: Хотят `jtbd` · Мешает `problem` · Выбирают по `criteria` ·
  Сомневаются `objections` — portrait text, editable.
- «+ Выгоды»: Рациональное · Иррациональное · Социальное — from the linked
  offer, read-only, icon «Открыть источник: Оффер компании · Gate 0».
- «= Единый оффер компании»: Оффер `value` · Основной CTA · Вторичный CTA ·
  Альтернативный CTA.
- Items: a text splits into items by line breaks and «;»; `jtbd` items are
  de-duplicated (case-insensitive, spaces collapsed). The row shows the first
  item (`criteria`: the first three joined by « · ») and «· ещё N» with a
  chevron; clicking expands the rest as a list.
- Empty editable row → «Добавить» (click opens the editor). A benefit/offer/CTA
  row with no source → «Нет данных» with a link icon: «Сегмент компании не
  связан» (focuses the link popover, or opens Gate 0 «Сегментация ЦА» when there
  are no company segments) or «Для сегмента нет оффера Gate 0» (opens Gate 0
  «Оффер и CTA»).
- Plain fields save on blur; a changed value marks the field hand-edited.
- `value` without a linked offer is editable only when the portrait already has
  its own value; otherwise «Нет данных».

**Approving the offer and CTAs.** With a linked offer the Оффер and CTA rows
show the current wording; the edit icon («Уточнить оффер» / «Уточнить
<CTA label>») opens an editor: textarea «Новая версия оффера» / «Новая версия
<CTA label>», «Основание изменения (по желанию)», «Утвердить» / «Отмена».

- Empty text → «Введите оффер.» / «Введите CTA.»; unchanged text closes the
  editor without a version.
- Approval writes the offer's field in Gate 0 and appends a version: origin
  «Целевая аудитория», reason (default «Уточнено в Целевой аудитории»). An offer
  version also keeps the portrait's four need fields and the offer's three
  lenses at that moment.
- Clicking the wording toggles the **history** («История оффера» / «История:
  <CTA label>»), newest first: «Актуальная версия» / «Предыдущая версия»,
  date-time (ru-RU), text (empty: «Пустой оффер» / «Пустой CTA»), «Было:
  <previous>», the reason (Gate 0 versions: «Уточнено в Gate 0 · Оффер и CTA»),
  and for the offer «Потребность на момент утверждения» (Хотят/Мешает/Выбирают
  по/Сомневаются) and «Выгоды Gate 0 на момент утверждения» (the three lenses),
  each only when filled.
- Deviation: Gate 0 autosaves while typing. Consecutive Gate 0 changes of one
  field within 10 minutes fold into a single version (legacy recorded one
  version per blur).

**Status.** Required per portrait: name, Хотят, Мешает, Выбирают по,
Сомневаются, Мы предлагаем (resolved `value`). total = portraits × 6; filled =
non-empty resolved values. None filled → «Не начато»; all → «Готово»; else «В
работе». No portraits → «Не начато», 0/0.

**Gate 0 link.** In «Сегментация ЦА · Компания» each segment reads «Портрет ЦА:
Открыть связанный портрет. Мотивы и сомнения хранятся в портрете Gate 1.» when a
portrait is linked (opens Gate 1, the block and that portrait's tab), else
«Портрет ЦА: не связан с этим сегментом. …».

Not stored per user: open/closed state and expanded rows stay in the browser.

### Структура сайта — аудит · Компания

Header «N из M блоков готово · K не учитывается» and a status (live shows «0 из
17 блоков готово · 1 не учитывается» because one of its 18 cards is excluded).
Intro: «Служебные страницы — не формальность, а сигналы доверия: есть ли адрес,
реквизиты, условия гарантии, кто автор материала. По ним и поисковик, и человек
решают, можно ли верить сайту. Задача — закрыть эти страницы реальным
содержанием, а не пустыми заглушками.» Link «← Gate 1 · структура сайта».

**Block header and card status** (rewrite; legacy
`gate1-site-audit-decisions.js`, `pageStructureStatus`):

- The block has 18 cards (`AuditCard`, live order below). K = cards whose status
  is «Не учитывается» (`not_required`); M = 18 − K; N = cards that are ready.
  Block status: M = 0 → not required; N = M → ready; any card not «Не начато» →
  «В работе»; else «Не начато».
- **Card decision** «Реализовано» / «Не учитывать» (two checkboxes, at most one
  ticked; unticking clears). It overrides the page status: Реализовано →
  «Готово», Не учитывать → «Не учитывается» (pill text for `not_required` on a
  card). Legal-rule overrides (cards whose Gate 0 legal row is required /
  unknown) come with the legal cards.
- **Page status** of a page card: «Использование страницы» Не нужна → not
  required; Под вопросом → «В работе»; no URL → «Не начато»; SEO Title and
  Description both filled → «Готово»; any of SEO Title, SEO Description, H1 → «В
  работе»; else «Не начато». Page sections do **not** feed the card status. The
  CWV branch of legacy (`problem` / `needs_attention`) moved to Gate 2 and is
  dropped.
- Interim (until each card is ported): a card without a page model counts by its
  decision only (else «Не начато»), so the header reads «0 из 18» where live
  reads «0 из 17 · 1 не учитывается».
- Usage «Не нужна» / «Под вопросом» hide the page model; the decision stays.
- **Rendering** (as on live, same primitives as «Карточка товара»): the sections
  are drawn the way the page will look, with the texts typed in place.
  «Главная», «Каталог (хаб)», «Категории» and «Страница блога» are a site-like
  canvas: H1/H2 headings, page texts, CTA buttons with a «CTA» caption, grey
  photo stand-ins, category, product, review and fact cards, empty states as
  small chips, and section settings (Есть отзывы/кейсы, blog options) on a row
  under the frame. The legal cards, «Контакты» and «Доставка / гарантии» are a
  document page (H1 + lead in the first screen, H2 + H3 + text below). «О нас»,
  «Thank you page», «404» and «Лендинг» are a 12-column grid of element cards
  (heading 7, content 8, media 5, action 4, standard 6, compact 4 columns;
  element flag on the right). «Хедер» and «Футер» are boxed guides (reference,
  numbered proposal with bordered rows, «Нет на сайте» on the right). «Заголовок
  и описание страницы» and «SEO-сниппет» stay plain forms. «Cookie-баннер» keeps
  its workspace.

**«Главная · Компания»** (`card-21`, rewrite):

- URL = the passport website (the home URL of «Платформа»), read only: «URL не
  указан» + «из Платформы» (opens the Gate 0 platform).
- «Страница «Главная»» / «Текст и изображения редактируются прямо в макете.»;
  group «Первый экран» = section 1, «Контент ниже по скроллу» = sections 2–7,
  Финальный CTA, «Заголовок и описание страницы», «SEO-сниппет». The first
  section of 1–Финальный CTA that is not ready opens initially.
- Tilda labels: 2 «Tilda: ST305N / ST340», 7 «Tilda: TS201 / TS207», Финальный
  CTA «Tilda: CN102 + BF310N + CR12», others «код Tilda требует уточнения»;
  «Заголовок и описание страницы» «не блок Tilda: Настройки страницы → Главное»;
  SEO-сниппет «не блок Tilda — поля Title/Description в настройках страницы».
- **Fields** (label · hint; every listed text is required for its section; a
  section is «Не начато» with none filled, «Готово» with all, else «В работе»):
  - 1 Герой-экран: H1 · 10–90 знаков; УТП · 1 ясное обещание результата;
    Соцдоказательство · Рейтинг / логотипы / кейс / цифра; Мини-блок: доставка /
    сроки / гарантия / оплата · Коротко по пунктам; CTA (Основная кнопка ·
    Главное действие); CTA (Альтернативная кнопка · Мягкое действие); Визуал ·
    Что показываем на первом экране. Image «Добавить изображение · по желанию»
    (optional; «Вставить URL» → «Изображение · прямая ссылка на файл»).
  - 2 Навигация по сегментам: H2: Заголовок секции · Объясняет логику выбора;
    Описание контента · Коротко объясняет, что можно выбрать в этом разделе; one
    card per category of the registry, in registry order: photo («Ссылка на
    фото», optional), name («Название — из раздела «Категории»»), ↑ / ↓ (moves
    the category in the registry — every list of categories follows), «Описание
    · Продукт/Услуга» with «N симв. · ориентир 100–180» (the registry
    description, see below), CTA (default «Смотреть все», shared with «Каталог
    (хаб)»). Empty: «Категории пока не добавлены». Status: ready when title,
    description and every category has a URL (Платформа), a description and a
    CTA (no categories → never ready); «В работе» when title, description, any
    category description or any photo is present.
  - 3 О компании: H2 · Смысл доверия; «Факт 1–3» · Цифры / опыт / масштаб
    (stored as three lines; any other line count shows one «3 фактоида» area);
    Короткий текст · 2–4 предложения.
  - 4 Кейсы: H2 · Реальные результаты / Наши работы; cards «Кейс N» (Название
    кейса · Что было создано или сделано, Категория · К какому направлению
    относится кейс, Результат · Что получил клиент; «Убрать кейс»); «+ Добавить
    кейс» (≤ 50); CTA (CTA на портфолио · Кнопка или ссылка). Status: ready when
    title, CTA and at least one case with all three fields (all cases complete);
    «В работе» when title, CTA or any case is present.
  - 5 Процесс работы: H2 · Процесс простым языком; 3–5 шагов · H3: название
    шага + что происходит + срок; CTA под схемой · Следующее действие.
  - 6 Выгоды: H2 · Почему выбирают нас / Что вы получите; 3 конкретные выгоды ·
    H3: формулировка выгоды.
  - 7 Отзывы: H2 · Отзывы клиентов / Что говорят о нас; Отзывы · Виджет или 3
    цитаты; CTA читать все отзывы · Кнопка или ссылка.
  - Финальный CTA: Заголовок · Повтор главного оффера; CTA (Основная кнопка ·
    Максимально конкретное действие); CTA (Альтернативное действие · WhatsApp /
    Telegram / звонок, если нужно).
  - Заголовок и описание страницы: Заголовок · 40-60 знаков, максимум 65. Смысл
    в первых 2 словах.; Описание · 1 предложение максимум. Смысл в первых 2
    словах.
  - SEO-сниппет: Title · 20–90 знаков. SEO-заголовок страницы.; Description ·
    70–155 знаков. SEO-описание страницы.; Ключевые слова · Основные ключевые
    слова для страницы.
- Texts ≤ 2000 characters; saved on leaving the field.
- **Category description** (registry, `guruCategoryDescriptionV1`): a
  hand-written text (an emptied one stays empty) or, until edited, «В категории
  представлены A, B, C, D и ещё N позиций.» from the distinct names of the
  category's positions (first four; empty without positions).
- Not ported yet: «Показать инструкцию».

**«Каталог (хаб) · Компания»** (`card-22-hub`, rewrite; legacy
`guruCatalogAuditPageStatusV493`, `gate1-catalog-links`):

- URL = «Платформа» fixed page «Каталог» (read only, «URL не указан» + «из
  Платформы»). Hub name = the platform name of that page, else «Каталог (Хаб)».
- «Страница каталога» / «Нажмите на текст или изображение, чтобы изменить его
  прямо в макете.»; «Первый экран» = section 1, «Контент ниже по скроллу» = 2–6,
  then «Заголовок и описание страницы» and «SEO-сниппет» (same fields as
  «Главная»).
- **Sections** (label · hint):
  - 1 Герой (ST340 / ST340A / ST340B): Текст пути · Главная → Каталог →
    Категория (optional); H1 · Название категории + гео/уточнение; Intro · 2–3
    предложения. All required ones filled → «Готово», some → «В работе».
  - 2 Витрина категорий (ST305N / ST340 · альт. SV402 / TE210): one card per
    registry category (registry order, no arrows): «Картинка-образ · ссылка на
    изображение» (optional, stored per hub), name, registry description (shared
    with «Главная»), CTA «CTA · действие для перехода в категорию» (shared with
    «Главная», default «Смотреть все»). No categories → «Категории не
    добавлены», «Не начато». Ready when every category has a URL (Платформа), a
    description and a CTA; «В работе» when any URL, description, stored CTA or
    image is present.
  - 3 Лид-магнит врезка (BF504 + T183/T188): Заголовок врезки · Не знаете что
    выбрать?; Текст врезки (optional); Кнопка · Получить консультацию.
  - 4 Блок доверия (TS201 / TS207): «Есть отзывы/кейсы» Не указано / Да / Нет.
    Нет → «Не требуется» («Блок скрыт — отзывы/кейсы не используются»); Да +
    «Текст или ссылка на отзыв/кейс» → «Готово»; else «Не начато» («Укажите,
    есть ли отзывы/кейсы»).
  - 5 Пагинация + перелинковка (TL04 + IX03): «Смотрите также» list of project
    pages, «Выбрано N из 6 · Осталось K». Empty → «Не требуется» (pill «Не
    нужна»). Ready when every selected page has a URL and (6 or more are
    selected, or «Подтвердить готовность» was pressed for exactly this list);
    else «В работе». Changing the list drops the confirmation unless the list is
    unchanged.
    - Sources (picker «+ Добавить страницу», grouped and confirmed with
      «Подтвердить»): Категории (registry, path from «Платформа»), Товары,
      Страницы компании (fixed platform pages: Главная страница, Контакты,
      Доставка и оплата, О нас / история бренда, СТРАНИЦА БЛОГА, Страница 404,
      Страница «Спасибо», Реквизиты компании, Политика конфиденциальности,
      Согласие на обработку данных, Публичная оферта, Пользовательское
      соглашение — hidden when the Gate 0 legal row is «в оферте», Условия
      возврата), Другие страницы (custom platform pages). The hub itself is not
      selectable. With an empty list the first 5 categories are offered as
      «Предлагаемые страницы».
    - Each selected page: name, path (or «нет URL в Платформе · Указать» → Gate
      0 platform), «ссылаются: …» (pages whose lists contain it), «×» removes.
      Below: «Товары A-B из N» (pagination preview, up to 12 per page, the rest
      split evenly; «· пагинация не нужна» for one page), «На страницу «…»
      ссылаются: …», and the note on crawlable pagination.
    - URL path: absolute URLs reduce to their path (trailing slash trimmed,
      percent-decoded), a bare slug becomes `/slug`; whitespace or placeholders
      are not a URL.
    - Errors: unknown page / the hub / duplicates / > 50 → «Выберите страницу
      проекта.»; confirming an empty list → «Добавьте страницу в перелинковку.»;
      a page without URL → «Укажите URL для всех выбранных страниц».
  - 6 Финальный CTA (CN102 + BF310N + CR12): Текст кнопки / призыва; Куда ведёт
    · Следующий шаг: написать / заказать / задать вопрос. Both → «Готово», else
    «Не начато».
- **Hub page status**: «Не нужна» → not required; «Под вопросом» → «В работе»;
  ready only if URL, every section 1–6 ready or not required, SEO Title +
  Description filled and CWV ready. CWV has no UI on live, so without
  «Реализовано» the hub never reaches «Готово» (kept as live). «В работе» when
  URL, any field or any section is not «Не начато» — the empty links section is
  «Не требуется», so a needed hub always reads «В работе», as on live.

**«Категории · Компания»** (`card-22`, rewrite; legacy
`guruCategoryAuditRowsV491`, `guruCatalogAuditPageStatusV493`,
`guruCategorySectionContentV510`, `guruCategoryProductsV510`,
`guruCatalogCollectionRefsV6`):

- **Pages**: one per registry category, in registry order (name read only «из
  Платформы» + «Копировать»; it exists while the category does; its stored row
  is created on the first edit), then pages added with «+ Добавить страницу»
  (own name «Название страницы», removable with ×, at most 50). Each page row:
  name, › (opens the page), status, «Использование страницы в проекте» (Нужна /
  Не нужна / Под вопросом). Inside: URL (category URL from «Платформа»; a page
  added by hand has none) and, when needed, «Страница категории» with «Первый
  экран» = 1 and «Контент ниже по скроллу» = 2–6, «Заголовок и описание
  страницы», «SEO-сниппет».
- **Sections** (label · hint):
  - 1 Герой (ME605 + TL03A): Текст пути · Путь по разделам (optional); H1 ·
    Название и уточнение; Intro · 2–3 предложения — on a category page this is
    the registry description (shared with «Главная» / «Каталог (хаб)»; generated
    until edited). Both → «Готово», one → «В работе».
  - 2 Товары · список (ST340): the category's positions in category order (↑ /
    ↓, shared by every list of the category). Card: photo («Фото можно добавить
    позже»), name, ↗ (opens «Платформа»), description («Описание карточки не
    заполнено»), price, «Оформить заказ» / «Посмотреть подробнее»; «Настроить
    карточку»: Прямая ссылка на фото, Описание, Цена, Кнопка заказа, Кнопка
    подробностей (stored on this page). Description = the card's own, else the
    approved product description, else the product's description. Status: no
    positions → «Не начато» («В этой категории пока нет товаров или услуг.»);
    every position with a description and a usable URL → «Готово»; else «В
    работе» with «Что мешает готовности списка товаров»: ««X»: нет описания.» →
    «Заполнить описание» (opens the card field), ««X»: не указан URL.» / «указан
    некорректный URL.» → «Указать / Исправить URL в Платформе». A page added by
    hand has no positions.
  - 3 Лид-магнит врезка (BF303 + BF502N): kicker «Помощь с выбором»; H2:
    Заголовок врезки · Не знаете что выбрать?; Текст врезки (optional); CTA
    (Кнопка · Получить консультацию); CTA «Вторая кнопка» (optional, «Позвонить»
    until edited). Title + button → «Готово», one → «В работе».
  - 4 Блок доверия (TS203): kicker «Отзывы и кейсы»; H2: Заголовок блока
    доверия; three reviews (Фото отзыва · по желанию, Имя, Подпись, Текст
    отзыва); «Есть отзывы/кейсы» Не указано / Да / Нет («Нет» → «Не требуется»,
    note «Блок не показывается на странице: отзывов пока нет.»). Live quirk
    kept: «Готово» needs «Да» and the reference text, which has no field on this
    card, so the block is never ready (the reviews do not count).
  - 5 Пагинация + перелинковка (TL04 + IX03): on a category page the links are
    the pages added by hand (newest first), then every other category, most
    shared positions first (registry order on ties); pages without URL, pages
    taken out (×) and a second page with the same URL are skipped. Progress
    «Связанные страницы: N», else «Связанные страницы исключены из
    перелинковки.» (another category could be added) or «Нет других коллекций с
    URL в Платформе.». H2: Заголовок · Короткий заголовок раздела (optional),
    «Смотрите также», link cards as on the hub, «+ Добавить страницу» (only
    pages with a URL not linked yet; adding takes it back from the exclusions),
    «Товары A-B из N» for the category's positions, «На страницу «…» ссылаются:
    …», the pagination note. Status: any link → «Готово», none → «Не требуется»
    (pill «Не нужна»). A page added by hand: «Нет идентификатора страницы в
    Платформе.», «В работе». «ссылаются» counts the hub and every category page.
  - 6 Финальный CTA (CN102+BF310N+CR12): Текст призыва (optional); CTA (Текст
    кнопки / призыва); Куда ведёт. CTA + target → «Готово», else «Не начато».
- **Page status**: as the hub (URL, sections 1–6 ready or not required, SEO,
  CWV; CWV not reported → only «Реализовано» makes the card ready). «Позвонить»
  and the links section count as work, so a needed page always reads «В работе»
  (as on live).
- **Card status** from its pages: all «Не нужна» → not required; none started →
  «Не начато»; all ready → «Готово»; else «В работе». The decision overrides it.
- Not ported yet: drag of positions (↑ / ↓ only), «Показать инструкцию», URL
  slug suggestion.

**«Страница блога · Компания»** (`card-25`, rewrite; legacy
`gate1-blog-system.js` `guruBlogHubOptionsV2`, `guruBlogHubStatusV2`,
`guruBlogHubPageStatusV2`, `guruBlogHubModelV2`):

- One page (the blog hub). URL = «Платформа» fixed page «Блог» (read only).
  «Использование страницы» Нужна / Не нужна / Под вопросом. «Первый экран» = 1,
  «Контент ниже по скроллу» = 2–4, «Заголовок и описание страницы»,
  «SEO-сниппет», footer «Шапка и подвал наследуются от компании. Точное
  соответствие Tilda зависит от шаблона и его настроек.»
- Every section shows its task, a help link (1 «Обложка · CR01» →
  help-ru.tilda.cc/mobile-version; 2–4 the list component «Список страниц ·
  IX01/IX02» → /index or «Потоки и CMS · FD101N» → /feeds) and its settings
  below. A switched-off section reads «Не используется. При необходимости
  включите этот блок ниже.», pill «Не нужна», and counts as ready.
- **Settings** (stored as page values; any stored value counts as work): Обложка
  Нет / Да (until chosen: on when a cover URL exists; on → URL обложки, ALT
  обложки, Пропорции обложки); Хлебные крошки Нет / Да (until chosen: on when
  the path is filled); Использовать рубрики (default Нет); Способ вывода Список
  страниц · IX / Потоки и CMS · FD101N; Компонент списка IX01 / IX02 (IX only);
  Даты публикаций (default Нет); Навигация Не требуется / Показать ещё · IX (FD:
  only «Штатная навигация выбранного FD в Tilda», always off); Публикаций за
  один раз 3 / 6 / 12 (default 6, when navigation is on).
- **Sections**:
  - 1 Герой: «Главная → Блог» (when breadcrumbs are on), Главный заголовок блога
    (H1), Описание блога, cover preview. Checks: H1, description, + cover URL
    when cover is on, + path when breadcrumbs are on.
  - 2 Рубрики публикаций: «Все» + rubric filters of the publications («В
    существующих публикациях рубрики не указаны.»). Check: a publication with a
    link has a rubric.
  - 3 Лента публикаций: Заголовок ленты публикаций + publication cards
    («Публикаций пока нет. Создайте статью в Gate 3 → Компания → Инструменты
    компании → Блог.»). Checks: title, at least one publication with a public
    link, and for each title, summary, image, link (+ date when dates are on).
  - 4 Навигация по публикациям: «Показать ещё» + «Размер порции: N. Модель
    списка IX; опубликованное поведение настраивается в Tilda.» Check: a
    publication with a link exists.
  - Section status from its checks: all → «Готово», some → «В работе», none →
    «Не начато».
- **Page status**: Не нужна → not required; Под вопросом → «В работе»; sections
  1–4 ready, URL and SEO ready → «Готово» (no CWV here); else «В работе» when
  H1, SEO texts or any page value is filled, else «Не начато». The decision
  overrides it.
- Publications come from Gate 3 «Блог · Компания» (articles ported, see 02; the
  feed does not read them yet): the feed is empty, so the page reaches «Готово»
  only through «Реализовано» for now. Not ported yet: the Gate 3 article links
  («Открыть статьи в Gate 3 →», «Редактировать в Gate 3»), preview mode.

**Семантика страницы** (legacy `page-semantics.js`;
`crates/domain/src/site_audit_semantics.rs`): on every page of «Главная»,
«Каталог (хаб)», each «Категории» page, «Страница блога», «О нас», «Доставка /
гарантии», «Контакты», the five legal cards, «Thank you page», «404» and each
«Лендинг» page (not «Cookie-баннер», «Хедер», «Футер»), a closed section right
before «Заголовок и описание страницы»: title, the query count, «Анализировать
текст», «+», «Импорт CSV/XLS/XLSX», «Экспорт CSV», «Копировать все», one input
per query with ×, and «Запросов пока нет. Анализируйте текст страницы или
добавьте фразу.» while empty. The list _is_ the SEO-сниппет «Ключевые слова»
(`seo_keywords`): it reads as the field split on `,` `;` and line breaks,
trimmed, repeats dropped (normalised as in the keyword foundation), and every
change writes it back joined with «, » (up to 1000 queries; «Ключевые слова» is
therefore not held to the 2000-character cap of the other page texts but to 1000
× (200 + 2)) (`PUT /projects/{id}/site-audit/semantics`, page `<card>`,
`categories:<page id>` or `landing:<page id>`); typing in «Ключевые слова»
changes the list. «+» focuses the first empty row or adds one; × removes the
query and its metrics; a query retyped in place keeps its metrics. The editor
confirms the change after a successful response. If autosave fails, the draft
stays in the form and can be sent again with «Повторить сохранение».

- **Анализировать текст** (`guruPageSemanticsCandidatesV1`,
  `POST …/semantics/analyze`): fills the list up to 30 queries. Texts: the page
  name (category and landing pages, the hub name), «Заголовок» and «Описание» of
  the page, the category description, then every other field and repeatable item
  whose key has none of keyword / semantic / status / image / photo / url / href
  / source / id / flag / mode / created / updated / proof / result / comment /
  schema / legacy / archiv / snapshot / destination; blanks, links
  (`http(s)://`, `data:`) and repeated texts are skipped. Candidates are the
  keyword foundation's 2–4-word n-grams ranked by distinct fields, occurrences,
  size closest to 3, first seen, without the per-source balancing: first up to 8
  from the descriptions, then the rest from every text. Field order follows the
  stored keys (legacy follows its object order), so ties may pick differently.
- **Импорт CSV/XLS/XLSX** (`guruV248ParseKeywordTables`): the file's rows (CSV,
  or the first sheet of XLS / XLSX — legacy reads every sheet) are counted first
  (`POST …/semantics/import/preview`); none → «В файле не найдено ни одной
  непустой фразы.»; else the dialog «Семантика страницы · как применить N фраз?»
  with the format line (ГУРУ `phrase,source,status` / external), «Страница:
  <name>. …», **Добавить к существующим** / **Заменить полностью**, «Отмена».
  Data start after the first row whose first cell is phrase / keyword / keywords
  / query / фраза / запрос / ключевая фраза / ключевое слово and end at «Итого»;
  the first column is the query (repeats dropped); metric columns are recognised
  as in «Спрос · Компания» and kept as typed (`site_page_semantics`), merged
  into the metrics of the same query (a replace starts from none). Under each
  query: «Показы · Запросы · Переходы · Цена клика · Ставка · Бюджет · Трафик»
  that are filled.
- **Экспорт CSV**: `page-semantics-<page name slug>.csv` with «Ключевое слово»,
  the six «Спрос» metric headers and «Объём трафика». **Копировать все**: the
  queries, one per line.
- Deviations: a query containing `,` or `;` is split (legacy keeps such imported
  phrases whole); product pages («Карточка товара») use the page key
  `product:<product id>`.
- **Выбор из «Семантики и спроса»** (rewrite, 2026-12-07; only «Карточка товара»
  `product:<product id>` and «Страница услуги» `service:<product id>`;
  `crates/domain/src/page_semantic_link.rs`): «Выбрать из «Семантики и спроса»»
  next to «Анализировать текст» opens «Фразы из «Семантики и спроса» · <товар>»
  — the rows of the page's own product's «Семантика и спрос»
  (`GET …/site-audit/semantics/sources?page=`). A row counts as a source only
  through something other than this page itself (Gate 0, «Кандидаты из
  карточки», stored in the analysis, or the product's other page): a query of
  this page alone feeds «Семантика и спрос» but is not its own source.
  - **Offer, by «Релевантность» only** (not frequency, page text or JTBD):
    «Высокая» offered; «Средняя» behind «Показать фразы с оценкой «Средняя»
    (N)»; «Низкая» and «Не оценено» never offered, only counted («Не
    предлагаются: «Низкая» — N, «Не оценено» — M…»). Each row: phrase, its
    sources, relevance, and «Добавить», «Связать с источником» (the page already
    has the query typed, imported or analysed — its text and metrics stay, only
    the link is written) or «Выбрана». Nothing is added without the click; a
    pick fills no H1 / Title / Description and changes no status or progress.
  - **Pick** (`POST …/site-audit/semantics/pick` `{page, key}`): appends the
    phrase to the list once (a second pick of the same row changes nothing),
    refuses «Низкая» / «Не оценено» and rows of another product, and records the
    link in `site_page_semantics.links` next to the metrics: by the query's
    normalised text = the «Семантика и спрос» row key (the identifier rows,
    relevance and Gate 3 groups already use within a product), with the product
    id and the relevance at the time. The page key carries the page and product,
    so the same text in another product or on the product's other page is a
    different link. Why a column: the list itself is only the «Ключевые слова»
    text, and text matching cannot tell a picked query from a typed one or
    notice a removed source.
  - **A picked query** shows its text read-only («Текст фразы задаётся в
    «Семантике и спросе»») with «Из «Семантики и спроса» · <sources> ·
    Релевантность: X». It is never removed silently; when it is no longer
    recommended it says why: «Оценка снизилась: «Высокая» → «Средняя»…» (rated
    lower than when picked), «Оценка «Низкая» / «Не оценено»: фраза больше не
    рекомендуется…», «Источник удалён из «Семантики и спроса»…». «×» removes the
    query and its link; a link goes with its query (edits, «Анализировать текст»
    and the import keep the links of the queries still there).
  - **«Не релевантна»** (docs «Семантика и спрос ↔ Семантика страницы»): every
    query of a product's page has the checkbox «Не релевантна» and shows «Не
    релевантна · …» when marked here or in «Семантика и спрос»; the query stays.
    A marked phrase is not offered («Не релевантна» — N in «Не предлагаются…»)
    and cannot be picked; a picked one says «Фраза отмечена «Не релевантна»…».
    Phrases «→ На страницу» adds from «Семантика и спрос» are plain queries, not
    links.
  - Gate 3 «Яндекс Директ / Поиск» needs no change: its groups already take the
    product's JTBD phrases from the same «Семантика и спрос» rows by key
    (checked 2026-12-07), and Search and SEO need not share a set.

**Image upload** (legacy `guruHubImageFromFileV502`;
`crates/domain/src/site_image.rs`): every image of the audit — «Главная» hero
and «Навигация по сегментам» photos, «Каталог (хаб)» «Витрина категорий», the
«Категории» review photos and the blog cover — shows a preview that uploads on
click («Загрузить изображение»; «Добавить изображение · по желанию» while
empty), with the direct link under «Вставить URL» / «Ссылка на фото». Only PNG,
JPEG, WebP and GIF («Выберите PNG, JPEG, WebP или GIF.»); the page scales the
file to at most 1200 px on the long side and sends WebP at 0.82
(`POST /projects/{id}/site-images?name=…`, raw body, ≤ 900 KB, type checked by
its first bytes). The image is stored in `site_images` (members only,
`GET /projects/{id}/site-images/{image}`) and the field keeps
`/api/projects/<id>/site-images/<image>#<file name>`; the preview shows the file
name under it (legacy `imageName`) and the link input stays empty for an
uploaded image. Legacy keeps the image inline as a `data:` URL; a value it
accepts (http(s), a site path, a `data:image` URL) still shows. Category product
card photos stay links (legacy has no upload there).

**Tilda codes ✎** (legacy `guruTildaOpenV528`, `guruTildaParseCodesV528`): every
page-model section that is a Tilda block (not «Заголовок и описание страницы»,
«SEO-сниппет», «Семантика страницы» or a «не блок Tilda» row) shows, on the
right of its title, the Tilda label, «✎» («Изменить коды Tilda») and the status
pill. «✎» opens «Блоки Tilda · <section>»: one row per code (drag handle or ↑ /
↓ to reorder, ×), «+ Добавить код», «Закрыть»; first rows come from the saved
draft, else the saved codes, else the codes parsed from the label («Tilda:
ST305N / ST340» → ST305N, ST340; «требует уточнения» → one empty row). Changes
save by themselves (800 ms after typing, on blur, remove, reorder, close).
«Изменения записаны» appears after the server confirms the codes. Closing waits
for the pending save, and a failed save keeps the dialog and its draft open with
«Повторить сохранение». Saving (`PUT /projects/{id}/site-audit/tilda`, block
`<card>:<section>`, stored in `site_tilda_blocks`): each row is upper-cased and
split on spaces , ; / +; blanks dropped, repeats once; a code is a letter or
digit then up to 31 letters, digits, `_` or `-`. A bad code keeps the rows as a
draft and shows «Проверьте код «…»…»; good codes replace the label with «Tilda:
A / B», none → «Коды Tilda не указаны». At most 50 rows per block.

**CTA from the strategic foundation** (legacy `strategic-cta-sync.js`,
`guruStrategicCtaChoicesV1`, `guruStrategicCtaIsPageKeyV1`): every CTA or button
text of the audit cards — a field whose key has `cta` or `button` and none of
target / url / link / mode / status / present / implemented / flag / note /
check / enabled / needed, plus the CTA of the home / hub category cards — keeps
its text input and gets «⌄» («Выбрать CTA из стратегической основы»); clicking
the field or «⌄» opens «Стратегическая основа · Компания»: each company offer's
«Основной», «Вторичный», «Альтернативный» CTA in offer order, blanks dropped,
repeats (case and spacing ignored) once; the current value is disabled; none →
«CTA пока не зафиксированы в стратегической основе.» Picking a CTA saves it as
the field's text. The offer's current CTA is used (legacy takes its last stored
version, equal after blur). **Product level:** «Кнопка заказа» and «Кнопка
подробностей» of each product card in «Категории» («Товары · список», «Настроить
карточку») get the same «⌄» with «Стратегическая основа · Продукт/Услуга»: only
that product's own offers (Gate 0 «Офферы» of the product, creation order) —
never the category's or the company's (`CategoryProduct.cta_choices`); «Карточка
товара» likewise (`ProductPageAudit.cta_choices`).

**Common page model** (`card-26` «О нас», rewrite; legacy `v22TemplateForCard`,
`g1PreserveFlagTextOnStatusChange`): numbered sections of text fields, each with
its label · hint.

- «О нас · Компания»: 1 Герой + факты (H1 · Формулировка миссии; Фото команды
  или процесса · Реальное фото; 3–4 фактоида · Год / объём / отличие / локация)
  · 2 Люди + процесс (Основатель · Фото + речь 3–5 строк; Команда · Фото + роли;
  Backstage · Фото/видео процесса + что делает результат системным) · 3
  Доверие + CTA (Лого-стена клиентов · Кого показываем; Сертификаты / награды /
  лицензии · Проверяемые доказательства; Финальный CTA · Следующее действие). No
  Tilda labels. URL from «Платформа» (`about`).
- «Thank you page ⚠️ · Компания» (`card-31`, template `thankyou`): 1
  Подтверждение заявки (H1 · Спасибо + зелёная галочка; Текст подтверждения ·
  Кто / когда / как свяжется; Прогрев · Telegram / портфолио / полезный контент;
  Цель в Метрике · URL /thank-you → цель). URL from «Платформа» (`thank_you`).
- «404 · Компания» (`card-30`, template `notfound`): 1 Выход из тупика (H1 ·
  Страница не найдена, нейтрально; Поиск по сайту · Есть / нет; Кнопка на
  главную · Текст кнопки; Топ-разделы · 3–6 ссылок). URL from «Платформа»
  (`not_found`).
- «Лендинг · Компания» (`card-32`, template `landing`; legacy repeatable
  `pageRows`, `megaPlatformReconcileManualAuditRows`,
  `megaPlatformAuditUrlKey`): **pages** — every «Платформа» commercial page of
  type «Лендинг» (name and URL from «Платформа», read-only, no ×), then the
  pages added by hand («+ Добавить страницу», own name, URL «из Платформы» empty
  — the legacy `audit:<id>` Platform URL row is not ported); with neither, one
  default page «Лендинг» (stored on its first edit; adding next to it stores it
  too, so the card shows two). × removes a page added by hand and is disabled
  while the card has one page. Each page: «Использование страницы», URL, 1 Герой
  (H1 · Результат + для кого + срок/условия; Подзаголовок; Визуал;
  Соцдоказательство; Мини-блок; Кнопка) · 2 Быстрый соцдок (Логотипы / партнёры
  / СМИ; 3 цифры) · 3 Боли (H2; 3–5 болей; Переход к решению) · 4 Оффер /
  Решение (H2; Описание продукта/услуги; Формула результата; CTA повтор) · 5 Как
  это работает (H2; 3–5 шагов) · 6 Результаты / Кейсы (2–4 кейса; Цитата
  клиента; CTA повтор) · 7 Пакеты / Вариации (2–4 варианта; Рекомендованный
  вариант) · 8 Цена / Форма захвата (Цена / условия; Форма; Обещание ответа) · 9
  FAQ (5–8 вопросов; Кнопка) · Финальный CTA (Заголовок; Основная кнопка;
  Альтернативное действие), every text with «Статус элемента»; then «Заголовок и
  описание страницы» and «SEO-сниппет». Page status: the shared rule. **Card
  status** from its pages (as «Категории»): all «Не нужна» → not required; none
  started → «Не начато»; all ready → «Готово»; else «В работе»; the decision
  overrides it.
- **Field status** («Статус элемента», stored as `<key>__flag`): Выбрать /
  Работает / Требует улучшения / Не работает / Отсутствует / Не требуется.
  «Требует улучшения» adds «Вариант улучшения» (`<key>__flagNote`, placeholder
  «Опишите улучшенную версию»). «Не работает» / «Отсутствует» make the field
  edit the note instead of the text. Changing the flag: leaving «Не работает» /
  «Отсутствует» with a note copies the note into the text; entering them with an
  empty note copies the text into the note.
- **Section status:** its texts all filled → «Готово», some → «В работе», none →
  «Не начато». Flags do not count. «Заголовок и описание страницы» and
  «SEO-сниппет» count the same way over their fields.
- **Page status:** the shared rule (no URL → «Не начато»; SEO title +
  description → «Готово»; any of them or H1 → «В работе»); the card status
  follows «Реализовано» / «Не учитывать» first.
- Not ported: «Показать инструкцию».

**Legal page cards** on the same model (`GATE1_LEGAL_EDITOR`,
`guruGate1LegalSections`, `guruDeliverySectionHtmlV1`, `g1LegalAuditRules`,
`recalculateStatusForCard` v631). First «Контакты · Компания» (`card-27`, kind
`company_details`, URL from «Платформа» `contacts`):

- Sections: 1 Первый экран (H1 страницы · Краткое описание) · 2 Связь (Телефон ·
  Мессенджеры · Email · Часы работы) · 3 Карта + реквизиты (Интерактивная карта
  · Адрес + схема проезда · Юрлицо + ИНН + ОГРН · Форма). The fields have no
  flag select. Each section has «Копировать все» and a fold «Назначение и
  компонент»: the task, the component link («Обложка · CR01» for the first, else
  «Текстовый блок · TX01» · «пример компонента ↗»), the hierarchy and standard,
  the checklist, «Нужна ли секция» (Нужна / Не нужна, `<section>__mode`),
  «Результат секции» (`__result`) and «Доказательство» (`__proof`), both with
  «Статус элемента».
- **Legal section status** (`v22SectionStatus`): «Не нужна» → «Готово» (pill «Не
  нужна»); else its texts, the result and the proof all filled → «Готово», some
  → «В работе», none → «Не начато».
- After «SEO-сниппет»: «Финальный CTA» — «Нужен ли финальный CTA» (Нужен / Не
  нужен, «Если CTA не нужен, он не влияет на готовность страницы.»), «Текст
  финального CTA» with «Статус элемента»; «Не нужен» or a filled text →
  «Готово». Then «Связанные источники» (the other legal pages and «Доставка /
  гарантии»).
- **Notice** at the top: each Gate 0 legal row of the card («Контакты и сведения
  о продавце · <метка>», the help text, «Источник»), then «Открыть незаполненное
  поле в Gate 0» while a blocking question is unanswered, else «Открыть условия
  проекта в Gate 0».
- **Other legal pages** (same section model; «1. Первый экран» with H1
  страницы + Краткое описание, then one text per section; the hero fold reads
  «Кратко объяснить назначение для посетителя.» and the others «Иерархия: H2
  раздела → H3 → текст и ссылки. Тексты сверены с источниками компании и
  действующими настройками страницы.»; «Финальный CTA» only on «Контакты» and
  «Политика», the cards on an existing template; «Связанные источники» lists
  every other legal page and «Доставка / гарантии»):
  - «Публичная оферта» (`card-legal-offer`, URL `offer`): 2 Стороны и предмет ·
    3 Заказ и оплата · 4 Исполнение, возврат и обращения · 5 Правила
    использования сайта (only while the Gate 0 site rules are placed in the
    offer).
  - «Условия возврата» (`card-legal-returns`, URL `returns`): 2 Условия возврата
    · 3 Порядок обращения и возврата денег.
  - «Политика обработки персональных данных» (`card-29`, URL `privacy`): 2
    Юридическая защита сбора данных (Кто мы · Какие данные · Cookies · Права
    пользователя, with a checklist).
  - «Согласие на обработку персональных данных» (`card-37`, URL `data_consent`):
    2 Объём согласия · 3 Срок и отзыв; then the fold «Проверка согласия в
    формах» (`CONSENT_V130_PLACES`): «Правовая зона» (— / РФ / ЕС / UK / РФ +
    ЕС) and a table of 10 places (Главная, Страница услуги, Лендинг, Карточка
    товара, Корзина / оформление, Контакты, Футер, Попап / виджет, Регистрация /
    ЛК, Другое) with their form types and the columns ПДн (Есть / Нет / Не
    требуется), Политика (Ссылка есть / Ссылки нет / Не требуется), Реклама
    (Есть отдельно / Нет / Не требуется), Статус (the «Статус элемента» values),
    Источник («скрин / ссылка»). Stored as `forms_zone` and
    `forms_<place>_<column>`; the table does not change the card status (as on
    live, where the card follows its rule).
- **Legal card status:** on every legal card but «Контакты», all rules «Не
  требуется» → «Не учитывается» first. Then an unknown rule → «В работе» and the
  pill reads «Нужно уточнить»; else «Реализовано» → «Готово»; «Не учитывать» →
  «Не учитывается» only when no rule is required or unknown (otherwise the
  checkbox is disabled and the API refuses it); a required rule never leaves the
  card «Не учитывается»; otherwise the page status.
- **«Пользовательское соглашение»** (`card-legal-user-agreement`, URL
  `user_agreement`; legacy `siteAuditAgreementKey`): 1 Первый экран (H1,
  вступление) · 2 Доступ и использование сайта · 3 Права сторон и материалы · 4
  Обращения и изменение правил. Its status ignores the generic legal rule: the
  Gate 0 row is not «Нужна отдельная страница с правилами» → «Не учитывается»
  and the pill reads that row's label (e.g. «Не известно»), with no «Нужно
  уточнить»; required with no URL → «Не начато»; «Реализовано» → «Готово» only
  while the confirmation key still matches (`agreement_key` = site functions +
  `|page|` + the https URL, stored when «Реализовано» is set; changing the
  functions or the URL drops the card back to «В работе»); else «В работе». When
  the Gate 0 row is «в оферте», the offer card shows «Правила использования
  сайта» (`offer_site_rules`) and this card only links to it («Открыть правила в
  публичной оферте»).
- **«Cookie-баннер с согласием»** (`card-35`; legacy `cookieV130Plan`,
  `cookieT972Config`, `guruCookieBannerEditor`, `guruCookieT972Editor`): no
  «Использование страницы» and no «Реализовано / Не учитывать» (a stored
  decision only shows «Прежняя отметка · …»); the status follows the banner
  plan. Inputs: the Gate 0 «Cookie-баннер» rule, the privacy rule and URL, the
  open Gate 0 answers (Обработка ПД → Основание → Согласие для аналитики),
  documents (privacy URL + a single platform page named «Политика cookie /
  использования cookie / …», http(s) only), the main address (Platform
  «Главная», else the passport; `*.tilda.ws|ru|cc` → Tilda). Gate 2 is not
  ported: its countries default to «РФ» (the zone reads «РФ · из Gate 2»), the
  platform and integrations are unknown, so T972 is used for every mode with
  actions. Zone: by hand (`cookie_zone`) or РФ; consent is required for ЕС /
  РФ + ЕС, or РФ with the rule «Нужно»; optional = rule «Не требуется» outside
  the EU; uncertain = РФ with an unknown rule. Automatic mode: optional → «Без
  баннера»; consent required (or uncertain on Tilda) → «Принять + Отклонить +
  Настроить»; else «Только уведомление» (`cookie_mode` overrides). Status, first
  match: optional and no mode chosen → «Не учитывается»; uncertain → «В работе»,
  «Уточните применимость согласия в Gate 0.» with a link to the first open
  answer; no banner while the rule is «Нужно», or consent required without
  accept + reject → «Проблема»; privacy «Нужно» without an http(s) URL → «В
  работе»; an empty text (heading, intro, the mode's buttons, the policy caption
  when a document exists or privacy is «Нужно») → «В работе»; with T972: not
  three actions, no optional category while consent is required, an empty widget
  text, an enabled category without title or description → «В работе»; agreed
  («Согласовать требования» stores the settings key `cookie_approval`, route
  `POST …/site-audit/cookie/approve`) and unchanged → «Готово»; else «В работе»
  («Настройки изменились…» once agreed before). T972 texts
  (`legal_cookie_banner_<key>`) have defaults (Использование cookie, Принять
  все, Отклонить, Настроить, Настройки cookie, Сохранить выбор, category titles
  and descriptions); a stored value, even empty, replaces the default; the
  widget text defaults to «Мы используем обязательные cookie…» plus the enabled
  optional categories. Categories (`cookie_category_<id>` = Используются / Не
  используются) are off unless chosen. Without T972 the card shows «Макет
  баннера» (Заголовок, Текст уведомления, the mode's buttons, links, «Подпись
  ссылки на политику», «Копировать для сайта», «Дополнительные настройки»),
  «Настройка для Tilda» (T657) and «Сценарий и источники»; with T972 the six
  steps Виджет · Категории cookie · Ссылки на документы · Повторное открытие
  настроек (+ zone and mode) · Предпросмотр и согласование · Публикация и
  проверка. The «Проверка на сайте» checks belong to Gate 2.
- **«Хедер»** (`card-site-header-v497`; legacy `guruSiteChromeProposalV499`,
  `guruSiteChromeHeaderV499`, `guruSiteChromeStatusV497`): 1 Эталонный хедер
  (static reference) · 2 Предложение для этого проекта: Логотип → Главная ·
  Каталог (the hub's name; the registry categories nested with their category
  page status and Platform URL) · На заказ (an on-order category is not ported:
  «Не начато», no URL) · О нас · Блог · Доставка и оплата · Контакты, each with
  its card's status (decisions included) and Platform URL, and a «Есть на сайте»
  check (`check:<key>` = "yes"; categories `check:category:<id>`). Optional:
  «Утилитарный слой» (Телефон, Часы работы, Поиск, Корзина / избранное /
  аккаунт) and «СПЕЦИАЛ» with «Название пункта» (`special_name`, editable only
  while «Показать СПЕЦИАЛ» is checked). Status: every main item and nested
  category checked → «Готово», else «Не начато» (the items' own statuses and the
  optional checks do not count); then «Реализовано / Не учитывать» as on other
  page cards.
- **«Футер»** (`card-site-footer-v497`; legacy
  `guruSiteChromeFooterProposalV499`, `guruSiteChromeFooterAssessmentV499`,
  `guruFooterRowReadinessHtmlV499`, `guruSiteChromeSellerV499`): the status
  follows the decision only («Реализовано» → «Готово», «Не учитывать» → «Не
  учитывается», else «Не начато»). «Проверки футера» (hidden when excluded):
  unanswered blocking Gate 0 questions, then the blockers of required items
  whose source is not ready, then required items without a «Есть на сайте» check
  (`check:<key>`). Groups: **Навигация** — «Каталог» with its categories, «На
  заказ», «О нас», «Блог» from the header proposal (rows without a URL dropped,
  except Каталог and О нас); **Покупателям** — «Доставка и оплата» when the
  delivery row has a URL or is «Нужно» (optional unless required, or combined
  with a required payment on the same URL), «Оплата» when shown and on another
  URL; **Юридическая информация** — company details (required or a Platform
  «Реквизиты» URL), privacy, offer, returns (not for services-only without a
  URL) when required or with a URL, data consent when required; status: unknown
  rule → «В работе», legacy hand status «Готово» (`offer_status` /
  `return_status`) → «Готово», else the card's; ready source = details always,
  privacy page «Готово» or «Реализовано», offer / returns hand status or
  «Реализовано», consent card «Готово» or «Реализовано»; blockers: no http(s) or
  `/path` URL, the open questions of an unknown rule, «Результат аудита … не
  подтверждён»; with the cookie banner required also «Политика cookie» and the
  agreed T972 reopen link (optional); the user agreement on its own page when
  filled or required (optional); **Контакты и доверие** — «Телефон и электронная
  почта» (when seller details are required or a contacts URL / phone / email
  exists; required only with seller details; «Не хватает данных» without both),
  «Соцсети и мессенджеры», «Отзывы и подтверждения доверия» (optional); **Нижняя
  строка футера** when seller details are required: «© <year> <name>. ИНН …,
  ОГРН/ОГРНИП …, <address>» parsed from «Контакты» (name before the first
  ИНН/ОГРН/КПП token or after «Наименование: / ФИО ИП:»; values like «нет», «—»,
  «н/д» count as empty), ready with name, ИНН, ОГРН/ОГРНИП and address. A row «в
  работе» lists its reasons (first, then «Остальные причины (N)»): hub /
  category pages — page usage undecided, no URL, each section not ready
  (showcase: no categories, a category URL, its description or button; products:
  none, a product without description or URL; trust: «наличие отзывов» then
  «подтверждающий отзыв»; other sections: their empty fields; «Заголовок и
  описание страницы» not listed; CWV not ported); delivery — its status
  sentence; cookie settings — «Проверка настроек cookie не завершена»; others —
  blockers, else the open questions of an unknown rule, else «не подтверждён».
  «Реквизиты и готовность документов» pill: no required legal item → «Не
  требуется», all complete → «Готово», else «Не начато»; it lists the «Контакты»
  values, buttons to the legal cards, the legacy offer / returns status selects
  (when their rule applies) and the Gate 0 terms link. Also «Что показать в
  футере» (`contact_social`).

**«Доставка / гарантии · Компания»** (`card-28`, rewrite; legacy
`guruDeliverySectionsV1`, `guruDeliveryContentV1`, `guruDeliveryAudit`,
`guruDeliveryAuditSummaryHtml`, `guruDeliveryLinksV1`,
`guruDeliveryReferencesV2`). No «Использование страницы»: only the URL from
«Платформа» (`delivery`).

- Sections («Первый экран»: 1; «Контент ниже по скроллу»: the rest, then
  «Заголовок и описание страницы» and «SEO-сниппет»): 1 Герой (H1 страницы,
  Краткое описание) · 2 Доставка (География, Способы получения, Сроки,
  Стоимость, Получение заказа) · 3 Оплата (Способы оплаты, Момент оплаты,
  Подтверждение) · 4 Возврат и обмен (Отмена заказа, Возврат качественного
  товара, Товар с недостатками, Сроки и обращение, Передача возвращаемого
  товара) · 5 Гарантии (Применимые гарантии, Рассмотрение недостатков, Права
  покупателя, Предъявление требований) · 6 Контакты и обращения (Обращение к
  продавцу; then the seller contacts from «Контакты», «Контакты продавца ↗» and
  the document links «Сведения о продавце», «Публичная оферта», «Условия
  возврата», «Конфиденциальность» when their «Платформа» URL is a site link).
  Each section has «Копировать все», «Правовые основания: …» links and the fold
  «Назначение и компонент» (task, CR01 / TX01 link, «Иерархия … Tilda: … Это
  готовность содержания, не юридическое заключение.»). At the end the fold
  «Правовые основания и ограничения».
- **Applicable sections:** «Доставка», «Оплата», «Возврат и обмен» follow their
  Gate 0 row: «Не требуется» drops the section (also returns for services only);
  «Гарантии» drop out when only services are sold. A dropped section's pill is
  «Не требуется».
- **Section status:** its texts all filled → «Готово», some → «В работе», none →
  «Не начато».
- **Card status** («Как считается статус»: «Заполнено разделов: N из M.» over
  the applicable sections, then the message): both Gate 0 rows (Доставка /
  гарантии, Оплата) «Не требуется» → «Не учитывается»; any «Нужно уточнить» → «В
  работе» (pill «Нужно уточнить»; «Открыть условия проекта в Gate 0»);
  «Реализовано» → «Готово»; «Не учитывать» is disabled while a row is required
  or unknown; a required row without a site link URL (a path `/…` or http(s)) →
  «Укажите в Платформе адрес для «…»» («Открыть поле URL в Gate 0»), «В работе»
  once anything is filled else «Не начато»; then «Заполните
  «<first empty field>»» over the applicable fields plus SEO Title and
  Description; all filled → «Готово». «Подтвердить результат проверки сайта»
  shows while «В работе» without a Gate 0 link. CWV is not ported.

**Common parts of a page card** (most cards):

- «Использование страницы»: Нужна / Не нужна / Под вопросом (some cards only
  Нужна / Не нужна).
- URL from Gate 0 «Платформа» («URL не указан · из Платформы»).
- A page model («Текст и изображения редактируются прямо в макете.») split into
  «Первый экран» and «Контент ниже по скроллу»: numbered sections, each with its
  Tilda block code (or «код Tilda требует уточнения»), ✎ edit, status, fields
  with length hints, «Копировать все», and the decision **Реализовано / Не
  учитывать**.
- «Финальный CTA» (Tilda CN102 + BF310N + CR12): Заголовок «Повтор главного
  оффера», CTA.
- **Семантика страницы** (page-semantics): count, «Анализировать текст», «+»,
  Импорт CSV/XLS/XLSX, Экспорт CSV, Копировать все; empty «Запросов пока нет.
  Анализируйте текст страницы или добавьте фразу.»
- **Заголовок и описание страницы** («не блок Tilda: Настройки страницы →
  Главное»): Заголовок «40-60 знаков, максимум 65. Смысл в первых 2 словах.»,
  Описание «1 предложение максимум. Смысл в первых 2 словах.»
- **SEO-сниппет** («не блок Tilda — поля Title/Description в настройках
  страницы»): Title «20–90 знаков», Description «70–155 знаков», Ключевые слова.
- Card decision **Реализовано / Не учитывать**; a card set to «Не учитывать» is
  counted as «не учитывается» in the header.

**Cards** in live order (legacy id; sections with Tilda codes):

- **Главная · Компания** (`card-21`): 1 Герой-экран (H1 10–90 знаков, УТП,
  Соцдоказательство, мини-блок доставка / сроки / гарантия / оплата, CTA,
  изображение, Визуал) · 2 Навигация по сегментам ST305N / ST340 (categories) ·
  3 О компании (3 факта, короткий текст) · 4 Кейсы («+ Добавить кейс», CTA) · 5
  Процесс работы (3–5 шагов, CTA) · 6 Выгоды (3) · 7 Отзывы TS201 / TS207 ·
  Финальный CTA.
- **Каталог (хаб) · Компания** (`card-22-hub`): 1 Герой ST340 / ST340A / ST340B
  · 2 Витрина категорий ST305N / ST340 (альт. SV402 / TE210) · 3 Лид-магнит
  врезка BF504 + T183/T188 · 4 Блок доверия TS201 / TS207 · 5 Пагинация +
  перелинковка TL04 + IX03 · 6 Финальный CTA.
- **Категории · Компания** (`card-22`): 1 Герой ME605 + TL03A · 2 Товары ·
  список ST340 · 3 Лид-магнит врезка BF303 + BF502N · 4 Блок доверия TS203 · 5
  Пагинация + перелинковка (IX01 / IX02; «Список страниц · IX» / «Потоки и CMS ·
  FD101N»; «Показать ещё · IX») · 6 Финальный CTA.
- **Страница блога · Компания** (`card-25`): 1 Герой · 2 Рубрики публикаций · 3
  Лента публикаций · 4 Навигация по публикациям.
- **О нас · Компания** (`card-26`): 1 Герой + факты · 2 Люди + процесс · 3
  Доверие + CTA · Финальный CTA.
- **Доставка / гарантии · Компания** (`card-28`): «Как считается статус»
  («Заполнено разделов: N из 6…», links to the Gate 0 conditions); legal notes
  «Доставка / гарантии · Нужно уточнить» and «Оплата · Нужно уточнить» with
  sources. 1 Герой (CR01) · 2 Доставка (География, Способы получения, Сроки,
  Стоимость, Получение заказа; TX01) · 3 Оплата (Способы оплаты, Момент оплаты,
  Подтверждение) · 4 Возврат и обмен (Отмена заказа, Возврат качественного
  товара, Товар с недостатками, Сроки и обращение, Передача возвращаемого
  товара) · 5 Гарантии (Применимые гарантии, Рассмотрение недостатков, Права
  покупателя, Предъявление требований) · 6 Контакты и обращения. Each with
  «Правовые основания» (Закон № 2300-1 ст. 9, 10, 16.1, 18–22, 26.1; Правила №
  657; КС РФ № 7-П от 17.02.2026), «Назначение и компонент», «Иерархия». Closing
  block «Правовые основания и ограничения» («Основания сверены 25.11.2026…»).
- **Контакты · Компания** (`card-27`): 1 Первый экран · 2 Связь · 3 Карта +
  реквизиты · Финальный CTA.
- **Публичная оферта · Компания** (`card-legal-offer`): 1 Первый экран · 2
  Стороны и предмет · 3 Заказ и оплата · 4 Исполнение, возврат и обращения.
- **Пользовательское соглашение · Компания** (`card-legal-user-agreement`): 1
  Первый экран · 2 Доступ и использование сайта · 3 Права сторон и материалы · 4
  Обращения и изменение правил.
- **Условия возврата · Компания** (`card-legal-returns`): 1 Первый экран · 2
  Условия возврата · 3 Порядок обращения и возврата денег.
- **Политика обработки персональных данных · Компания** (`card-29`): 1 Первый
  экран · 2 Юридическая защита сбора данных · Финальный CTA.
- **Согласие на обработку персональных данных · Компания** (`card-37`): 1 Первый
  экран · 2 Объём согласия · 3 Срок и отзыв.
- **Cookie-баннер с согласием · Компания** (`card-35`): «Уточните применимость
  согласия в Gate 0.»; «Макет баннера» (Заголовок, Текст уведомления,
  «Копировать для сайта»); «Дополнительные настройки» (Текст; Кнопки и ссылка —
  «Указание для черновика», «Дополнительный источник»); «Настройка для Tilda»
  (T657 steps and help links); «Сценарий и источники»: Правовая зона
  (Автоматически · по Gate 2 / РФ / ЕС / UK / РФ + ЕС / Другая правовая зона),
  Согласуемые действия посетителя (Автоматически · Только уведомление / Без
  баннера · только необходимые cookie / Только уведомление / Принять / Принять +
  Настроить / Принять + Отклонить / Принять + Отклонить + Настроить), Основной
  адрес (Паспорт), URL политики (Gate 0), Обработка персональных данных (Gate
  0).
- **Хедер · Компания** (`card-site-header-v497`): 1 Эталонный хедер (утилитарный
  ряд Телефон · Часы работы · Поиск · Корзина / избранное / аккаунт; Логотип →
  /, Каталог ▾ хаб + категории, На заказ, О нас, Блог, Доставка и оплата,
  Контакты, СПЕЦИАЛ) · 2 Предложение для этого проекта (items with status and
  URL from the cards, «Нет на сайте» checkbox, «Показать СПЕЦИАЛ», Название
  пункта; «галочки не меняют статусы страниц»).
- **Футер: навигация, доверие и юридическая база · Компания**
  (`card-site-footer-v497`): 1 Эталонный футер · 2 Предложение для этого
  проекта.
- **Thank you page ⚠️ · Компания** (`card-31`): 1 Подтверждение заявки (the
  Metrika goal page).
- **404 · Компания** (`card-30`): 1 Выход из тупика.
- **Лендинг · Компания** (`card-32`): 1 Герой · 2 Быстрый соцдок · 3 Боли · 4
  Оффер / Решение · 5 Как это работает · 6 Результаты / Кейсы · 7 Пакеты /
  Вариации · 8 Цена / Форма захвата · 9 FAQ · Финальный CTA.

Card statuses: Не начато / В работе / Готово / Нужно уточнить / Не известно
(legal cards take «Нужно уточнить / Не известно» from the Gate 0 legal model).
Section values: Работает / Требует улучшения / Не работает / Отсутствует / Не
требуется. «Вне расчёта» (navigator): Gate 1 `card-22`, `card-25`,
`card-legal-offer`, `card-legal-user-agreement`, `card-legal-returns` and Gate 0
`card-7` are not counted in readiness (mixed ownership).

### Product scope

Live order: Стратегическая основа · Продукт/Услуга → Страница услуги and/or
Карточка товара (a product without a continuum shows both, «Страница услуги»
first) → Спрос, ценность, позиционирование → Сравнение проектов · Продукт/Услуга
→ Юнит-экономика.

- **Стратегическая основа · Продукт/Услуга:** read-only summary of the selected
  product's Gate 0 strategy («Показать подробности»), like the company panel.
- **Selector (same as Gate 0, one saved choice for every gate):** «Для какой
  категории…» / «Для какого продукта…», filters, path «Проект → Категория →
  Продукт» (legacy `guruV194ProductSelectHtml`). Gate 1 product options end in
  «✓ Заполнен» or «Не заполнен» (Gate 1 product readiness; every product counts
  as «Не заполнен» until all Gate 1 product blocks are ported). Placeholders:
  «Выберите категорию» / «Сначала создайте категорию», «Сначала выберите
  категорию» / «В категории пока нет продуктов» / «По фильтру продуктов нет» /
  «Выберите продукт».
- **Карточка товара · Продукт/Услуга** (legacy `card-24`, v2.3.31 layout
  `productCardSectionsV253`; `crates/domain/src/site_product_page.rs`, table
  `site_product_pages`, part of `GET …/site-audit` as `products`):
  - **Which products** (`gate1LandingPreferredKindV235`): goods («Чистый
    продукт», «Продукт с сервисом») and products without a continuum; services
    get **Страница услуги · Продукт/Услуга** instead.
  - **No page yet:** header pill «Не начато», «У позиции «X» пока нет
    содержимого в блоке «КАРТОЧКА ТОВАРА».» and «+ Добавить содержимое»
    (`POST …/site-audit/product-pages/{product}`) — content is created only by
    this explicit Add; a new page starts with «CTA · Текст кнопки» «Отправить
    заявку» and «Куда ведёт» «Попап BF502N с формой»
    (`goatProductCardMigrateRowV514`).
  - **Sections**, each with its Tilda codes and «✎» (block `product:<section>`),
    its status and «Реализовано» / «Не учитывать»:
    1. ГЕРОЙ ТОВАРА ST210 — «Текст пути · Главная → Каталог → Категория →
       Товар»: Главная, the hub name, the product's primary category («Категория
       не указана в Платформе» without one), the product; each with a link when
       its «Платформа» URL is an http(s) URL or a site path joined to the
       «Главная» URL (`goatProductBreadcrumbsV549`). Главное фото + Миниатюры
       фото; H1 · Название товара; Цена · Текущая цена и старая зачёркнутая,
       если есть; «CTA · В корзину / Купить» — two buttons, empty → «Оформить
       заказ» / «Задать вопрос»; Краткое описание · 2–3 коротких буллита о
       товаре.
    2. ГАЛЕРЕЯ ИЗДЕЛИЯ GL17 — «Фото · среди снимков минимум один «в масштабе»…»;
       photos.
    3. ДОСТАВКА / ОПЛАТА / ГАРАНТИЯ SV501 — Заголовок, Описание, «Условие N»
       (Заголовок, Описание, ×), «+ Добавить условие», «Скопировать из
       карточки».
    4. СМЫСЛ ТОВАРА TE205+BF101 — Заголовок, Текст, «Фото · Иллюстрация смысла
       товара», Текст кнопки, «Скопировать из карточки».
    5. КАК СОЗДАЁТСЯ VD04 — «Процесс создания · Только изготовление и
       производство».
    6. ОТЗЫВЫ TS203 — «H2: Заголовок блока доверия», three reviews (round photo,
       Имя, Подпись, Текст отзыва), «Есть отзывы/кейсы» Да / Нет («Не указано»
       while unanswered; a second click clears).
    7. ФИНАЛЬНЫЙ CTA BF302 + BF502N — the form as the visitor sees it (heading,
       description, Имя, Телефон with the mask «+7 (XXX) XXX-XX-XX», Тема
       обращения, consent with the «Согласие на обработку ПД» link from
       «Платформа» or «URL согласия не указан в Платформе», button); empty texts
       show `GOAT_PRODUCT_FINAL_CTA_DEFAULTS_V552`; «Редактировать тексты и CTA»
       edits Заголовок, Описание, Имя, Телефон, Тема обращения, Согласие,
       Документ, CTA, Куда ведёт.
    8. ПОХОЖИЕ ИЗДЕЛИЯ ST340 — three «Изображение товара» placeholders.
    9. Семантика страницы (page `product:<product id>`), Заголовок и описание
       страницы, SEO-сниппет («не блок Tilda: Title и Description страницы»).
  - **Look (as live, `site-block-editor.css` + `styles.css`
    `goat-product-*-v515`; checked against the live site's computed styles):**
    every section box holds a white page frame (11 px radius, padding
    `clamp(14px, 2.4vw, 28px)`) with the block drawn as on the published product
    page, each field in place with its caption above (label 14.5 px semi-bold,
    hint 11 px muted; inputs 15 px in 42 px boxes, textareas from 52 px), then
    «Реализовано» / «Не учитывать» (13 px bold, 20 px boxes) under a rule.
    Section heads: numbered blocks in capitals with the Tilda code in a pill,
    «✎», status; «Заголовок и описание страницы» / «SEO-сниппет» in normal case
    with the plain «не блок Tilda…» note. **1 Герой:** «Текст пути» as a bold
    path in a field box; two columns (`minmax(270px,.92fr) / 1.08fr`, one column
    when narrow): «Главное фото» a grey 4:3 box with the «Фото товара · Главное
    фото изделия» tile, 60 px thumbnails («Миниатюры фото» dashed while empty)
    and «+ Добавить фото»; H1 a 40 px heading input, Цена, «CTA · В корзину /
    Купить» two buttons (filled / outlined) with the text typed in them, «⌄» and
    «→», «Краткое описание» with a bullet. **2 Галерея:** muted caption, 4:3
    photos in ≥ 180 px columns (grey «Фото изделия» tile while empty), «+
    Добавить фото». **3 Доставка:** «Заголовок» as a 32 px H2 input («Заголовок
    не заполнен»), Описание, «Условие N» cards (14 px radius, half width in one
    column on a wide page, full width when narrow, round ×), «+ Добавить
    условие» pill. **4 Смысл товара:** Заголовок, Текст, a tinted photo panel
    («Фото · Иллюстрация смысла товара» + «+ Добавить фото», «▧ Фото пока не
    добавлено» or the photo with ×), Текст кнопки. **5 Как создаётся:** the one
    text. **6 Отзывы:** H2 field, review cards two per row (84 px round photo),
    then «Есть отзывы/кейсы» Да / Нет pills under a rule outside the page. **7
    Финальный CTA:** the centred form (32 px heading, muted 20 px lead, boxed
    fields up to 680 px, consent with the document link or «URL согласия не
    указан в Платформе», dark «Отправить заявку»), then «Редактировать тексты и
    CTA» with the fields in two columns (heading, description and «Куда ведёт»
    full width; empty fields show the defaults as placeholders). **8 Похожие
    изделия:** caption and three grey 4:3 «Изображение товара» tiles (one column
    when narrow).
  - **Texts from the catalog** (`guruProductHeroFieldValueV1`): an empty H1
    shows the product name and an empty «Краткое описание» the approved product
    description — resolved on read, never stored.
  - **CTA picker:** the hero buttons, «Текст кнопки» of «Смысл товара» and the
    `final_cta_*` texts except «Документ» (the legacy `productFinalCta*` keys
    match `guruStrategicCtaIsPageKeyV1`; the heading does not) get «⌄» with
    «Стратегическая основа · Продукт/Услуга» — that product's own offers.
  - **Status** (`goatProductCardStatusV514`): a section is «Готово» with
    «Реализовано», «Не учитывается» with «Не учитывать», otherwise «В работе» —
    whatever is typed. The card: «Не начато» without a page; «Готово» when every
    counted section is; otherwise «В работе». The card-level decision (below)
    overrides it.
  - **Card-level decision** (`G1_SITE_AUDIT_DECISION_IDS_V631` includes
    `card-23` and `card-24`): «Реализовано» / «Не учитывать» at the end of the
    card (group «Решение по блоку <title>»), one per card for every product,
    kept with the company cards' decisions (keys `product-card` /
    `service-page`, `PUT …/site-audit/product-cards/{kind}/decision`);
    «Реализовано» → «Готово», «Не учитывать» → «Не учитывается»
    (`site_audit::card_status`).
  - **Галерея · photos** (`v22ProductGalleryPhotos`,
    `goatProductCardPhotoGridV515`): one list of at most four uploaded images
    (JPG / PNG / WebP, sent as WebP like every audit image) shared by the hero
    (main photo large, all as thumbnails) and «Галерея изделия»; «+ Добавить
    фото» takes several files, more than fit → «В карточке можно хранить не
    более 4 фотографий.», at four → «Добавлено максимум: 4»; a thumbnail click
    makes it the main photo; × removes it (the main photo falls back to the
    first). **Photo names** (`guruMediaNormalizeNameV490`): a file named only by
    a UUID or a 32-digit hex id becomes «<товар> — фото N<ext>», N the smallest
    unused; other names are kept. «Смысл товара» takes one photo («+ Добавить
    фото», ×).
  - **Conditions** (`productCardEnsureDeliveryStructureV255`): a page starts
    with two empty «Условие N»; «+ Добавить условие» (at most 20); × asks
    «Удалить эту карточку?».
  - **Reviews:** three cards, each with «Фото · Круглое…» («+ Добавить фото» /
    «Заменить фото», «Удалить фото», «Фото не заполнено»), Имя, Подпись, Текст
    отзыва (placeholders «Имя не заполнено», «Подпись не заполнена», «Текст
    отзыва не заполнен»). Stored as page texts
    `review_<1..3>_<photo|name|caption|text>`; photo texts must be images
    uploaded to this project.
  - **Скопировать из карточки** (`goatProductDeliveryCopyV550`,
    `goatProductMeaningCopyV560`): in «Доставка / оплата / гарантия» and «Смысл
    товара», when another product's page has content in that block: «Выберите
    товар» and «Скопировать блок» (disabled until chosen); if this block has
    content, «Заменить содержимое блока «…» данными товара «X»? …» first.
    Delivery copies the title, description and the filled conditions (two empty
    ones when none); «Смысл товара» copies title, text, button and photo.
  - **Dropped on purpose:** legacy's «Без категории» list of rows not bound to a
    product (here every page belongs to a product, so no such rows exist).
- **Страница услуги · Продукт/Услуга** (legacy `card-23`, template
  `v22PageTemplates().service`, rendered with the common page model like
  «Лендинг»; `site_audit_generic::SERVICE`, table `site_service_pages`, part of
  `GET …/site-audit` as `services`):
  - **Which products** (`gate1LandingPreferredKindV235`): «Гибрид», «Сервис с
    продуктом», «Чистый сервис» and products without a continuum
    (`service_page_products`).
  - **No page yet:** «У позиции «X» пока нет содержимого в блоке «СТРАНИЦА
    УСЛУГИ».» and «+ Добавить содержимое»
    (`POST …/site-audit/service-pages/{product}`).
  - **Page row:** the product name read-only «из Платформы», the page status
    pill, «Использование страницы» (Нужна / Не нужна / Под вопросом,
    `PUT …/page-needed`) and the product URL from «Платформа» (megaPlatform
    drops this head only for `card-24`). Page status as on the company pages
    (`site_audit::page_status`).
  - **Sections** (each text with «Статус элемента» and its note, as «Лендинг»;
    Tilda ✎ block `service:<section>`): 1. Герой (H1, Подзаголовок, Соцдок,
    Мини-блок, Кнопка) · 2. Боли → Решение (H2, 2–3 формулы, Кнопка) · 3. Кейсы
    (2–4 кейса, Отзывы клиентов, Формат) · 4. Как работаем (H2, 3–5 шагов,
    Видео-демо, Кнопки) · 5. Вариации / Пакеты (Общий заголовок, подзаголовок,
    текст, Карточка) · 6. Цена (H2, Цена + что входит, Бонус, Гарантия + условия
    оплаты, Калькулятор, Кнопки) · 7. FAQ (6–10 вопросов, Кнопка) · 8. Контакты
    / Связаться (Форма, Телефон, Мессенджеры, Часы работы) · 9. Финальный
    экран + другие услуги (Заголовок, Доверие, Кнопка, 3–6 карточек); then
    Семантика страницы (page `service:<product id>`), Заголовок и описание
    страницы, SEO-сниппет. Button texts get the CTA picker by the common key
    rule.
  - **Card-level decision:** as «Карточка товара» (`service-page`).
  - **Look — site-like page, fields in place (rewrite, new design; legacy
    rendered the generic template; same pattern as «Карточка товара» «Look»):**
    the nine sections sit in a browser-window frame with the product URL from
    «Платформа»; section heads as the product card (numbered titles in capitals,
    «✎», status). Each section box holds the page frame (`SiteFrame`) with the
    block drawn as on the published service page and **every text typed in
    place** — no separate preview and no field list. Above each text: its
    caption (bold label, muted hint) and, on the right, a compact «Статус
    элемента» pill (Выбрать / Работает / Требует улучшения / Не работает /
    Отсутствует / Не требуется, toned by value); «Требует улучшения» adds the
    dashed «Вариант улучшения» note under the text, «Не работает» /
    «Отсутствует» edit the note in the text's place, «Не требуется» dims it (as
    `Flagged`). **1 Герой** (variant A, chosen by the product owner 2026-12-06 —
    the common service-site hero): two columns — left, aligned left: Соцдок as a
    tinted round badge, H1 as a 40 px heading (placeholder: the catalog name),
    Подзаголовок as the lead, Кнопка as a filled button with the text typed in
    it («⌄» CTA picker, «→»), Мини-блок as a «✓» line; right: a 4:5 «Фото
    результата или мастера» stand-in (no stored photo field; presentation only).
    Below 860 px one column with the photo first (16:9). **2 Боли → Решение:**
    H2 as a 32 px heading, «Боль → Решение» cards (three columns on a wide
    page), Кнопка. **3 Кейсы:** Формат as a round badge, case cards with a 16:9
    «Фото кейса · До / после» stand-in, review cards with a round avatar
    stand-in (two columns). **4 Как работаем:** H2, numbered step cards, the
    video as a 16:9 stand-in with ▶ and its text under it, Кнопки. **5 Вариации
    / Пакеты:** centred heading, lead and text, «Пакет N» cards. **6 Цена:** H2,
    «Вариант N» price cards (the first outlined in brand colour), Бонус as an
    amber «Бонус» strip, guarantee / payment as «✓» rows, Калькулятор as a
    dashed panel with a slider stand-in, Кнопки. **7 FAQ:** «Вопрос N» accordion
    rows with «+», Кнопка. **8 Контакты:** the form card (its text, then Имя,
    Телефон with the «+7 (XXX) XXX-XX-XX» mask, Сообщение, «Отправить»; the form
    inputs are not stored) beside Телефон as a large brand-coloured number,
    Мессенджеры as a badge, Часы работы. **9 Финальный экран:** a brand-coloured
    band (captions, inputs and the inverse button on it), then «Другие услуги»
    cards with a 16:9 «Изображение услуги» stand-in. **List texts as cards**
    (`siteCards` / `joinSiteCards`): a list stays one stored text; its cards are
    its blocks split by an empty line, else its lines; each card is typed in its
    own box, × removes it, «+ Добавить карточку / пункт / вопрос» adds an empty
    one; the text is joined back one card per line, or with empty lines between
    cards once a card has several lines; empty cards are dropped. While a list
    is shorter than its template («2–3», «3–5»…) empty cards fill it. Two-column
    and three-column layouts collapse to one column on a narrow page. Theme
    tokens only, so the page reads in light and dark themes. «Заголовок и
    описание страницы» / «SEO-сниппет» use the site-like heads and fields too.
    Presentation only: fields, saves, statuses and decisions are unchanged.
- **Спрос, ценность, позиционирование · Продукт/Услуга** (legacy
  `gate1-product-demand-workspace.js` over
  `guruGate1SelectedProductCompletionV282`;
  `crates/domain/src/product_demand.rs`, tables `product_demand_rows`,
  `product_keyword_relevance`, `GET …/products/{product}/demand`):
  - **Header:** «Товар: X · N из 3 блоков готово» and the status. The three
    blocks: Фундамент (a confirmed product phrase in Gate 0), Спрос (phrases
    stored in the analysis that have a metric, each with all six), JTBD (the
    main JTBD written). «Готово» with all three; «В работе» with any Gate 0
    product phrase, a stored phrase with a metric or the main JTBD; else «Не
    начато». Additional JTBD are optional.
  - **One list** (`g1pdSourcesV1`), by normalized phrase, in this order:
    confirmed Gate 0 product phrases the product owns («Закрепить» to another
    product drops them), «Семантика страницы» of «Страница услуги» then
    «Карточка товара» (with their imported metrics), phrases stored in the
    analysis. Each row shows its sources as links «Gate 0 ↗» / «Семантика
    страницы ↗» (open Gate 0 / the page card). A stored phrase with page metrics
    shows «Семантика страницы · Показы: … · Трафик: …».
  - **Metrics:** six inputs per row (placeholder «–»); a value typed for a
    phrase not yet stored stores it with its page metrics first
    (`g1pdEnsureDemandRowV2`). The shown value is the stored one, an empty
    stored value shows the page metric. Stored phrases: the text is editable.
    Nothing is deleted from this block: «×» (every row) moves the phrase to
    «Кандидаты из карточки» with its data (below).
  - **JTBD** (Gate 0 owns them, 1 + 3): JTBD №1 is the product's first Gate 0
    JTBD (its sentence; «Не заполнено в источнике»), №2–4 the others. Tabs «Все
    N», «JTBD №1 N», «JTBD №k N», «Вне JTBD N»; «+ JTBD» (up to three
    additional; disabled «Сначала задайте основной JTBD в Gate 0» without a
    JTBD) creates a Gate 0 JTBD and opens its tab; an additional tab edits В
    какой ситуации / Что клиент хочет / Какой результат нужен, shows «Единая
    формулировка JTBD» and «Удалить JTBD» (its phrases go «Вне JTBD», the tab
    switches to «Вне JTBD»). Texts above the table: «Все связанные фразы в одном
    списке…», «Здесь остаются неназначенные фразы…», «JTBD №1 · основной /
    Формулировка из Gate 0 · только чтение»; «Фундамент ключевых слов
    (Финальный) · N фраз ↗».
  - **Buckets** (`guruGate1JtbdBucketV274`, `guruGate1PrimaryJtbdMatchV267`):
    only stored or confirmed phrases are grouped (page-only phrases stay «Вне
    JTBD»). The JTBD choice in «Источник» (Вне JTBD / JTBD №1 / JTBD №k;
    «Компания» no longer offered for a product, an old stored «Компания» reads
    «Вне JTBD») stores the choice; without one, a phrase sharing a concept with
    the main JTBD or (with a main JTBD) the product name goes to JTBD №1, never
    by the category name's concepts. Concepts: words lower-cased, `ё` → `е`,
    stop words and JTBD template words dropped, numbers and words under 4
    letters dropped except 4-digit years, fixed cores (подар, коз, символ,
    новогод, авторск; связан… dropped), otherwise the case ending is cut while 4
    letters remain. A choice of a removed JTBD reads «Вне JTBD». After a move:
    «Фраза «X» перенесена. Отменить» (not after «Компания»). **«Компания»** adds
    the phrase to «Фундамент ключевых слов · Компания» as confirmed (confirming
    a company draft with the same text) and fills the company metrics that are
    empty with the product's (`guruGate1TransferKeywordToCompanyV555`); the
    phrase stays in the list under «Вне JTBD».
  - **Table:** Ключевое слово, the six metrics and Релевантность sortable
    (default «Примерное количество запросов» ↓; a click on the active column
    flips, another starts ↓; empty values last), ⧉ copies the phrase,
    «Релевантность» Не оценено / Высокая / Средняя / Низкая (product-wide per
    phrase, shared with «Сравнение проектов · Продукт/Услуга»), «JTBD». Empty
    texts: «Фраз пока нет. Добавьте их в источнике или в анализе.», «Ничего не
    найдено», «Все фразы назначены в JTBD», «В этом JTBD пока нет фраз». «Поиск
    по фразам», «Экспорт CSV»
    (`keyword-foundation-final-<товар>[-outside-jtbd|-<товар>-primary-jtbd|-<товар>-additional-jtbd-<id8>].csv`,
    the visible rows), «Копировать все» («Скопировано N фраз»), «+ Добавить
    запрос в анализ».
  - **«Итого по выборке»** of the tab: sums of volumes, clicks and budget;
    click-weighted price and bid; then the benchmarks
    (`guruGate1GroupBenchmarksHtmlV277`): CTR (clicks / impressions: ≥ 10 %
    «Здоровый CTR…», ≥ 5 % «Средний CTR», else «Низкий CTR…»; no impressions →
    «Недостаточно данных для CTR»), «Фраз с показами ≥ 50: N из M» (none → «Все
    данные группы ориентировочные, не окончательные»; under half → the
    low-volume hint), the group size against 5–15 phrases, with a «Карточка
    товара» price «Цена клика ≈ X% от цены товара» (reference only), «Аномалии:
    N» (queries > 0 with impressions 0; also marked on the row).
  - **Import with metrics** «Импорт CSV/XLS/XLSX с метриками» (in the tools row
    after «Копировать все»; legacy `g1pdToolsHtmlV2` →
    `guruGate1FinalApplyParsedRowsV280`;
    `crates/domain/src/product_demand_import.rs` `plan`,
    `POST …/products/{product}/demand/import`): the file (CSV, or the first
    sheet of XLS / XLSX via `POST /api/spreadsheet/rows`) is read by the company
    import's rules (`demand::parse_file`: header row, metric columns, «Итого»
    footer, numeric-like metrics, first occurrence wins). Unlike the company
    import the file **adds phrases**: every valid data row is stored in the
    analysis (as a stored phrase of the list) with the metrics the file has (a
    missing column or an empty cell keeps the stored value). A phrase is matched
    by normalized text against the list itself (Gate 0, «Кандидаты из карточки»,
    «Семантика страницы», the analysis) and the product's other Gate 0 and card
    phrases, any status; a known phrase keeps the list's text. An unknown one is
    stored as **«Новая из импорта»** and nothing else: no keyword draft is made
    (rewrite, 2026-12-07, product owner: the user checks the imported phrases
    and decides per row where each goes — «Источник» (JTBD and / or «Семантика
    страницы») or «Релевантность» «Не релевантна» — which clears the mark).
    Imported from an additional JTBD tab, every data phrase is put into that
    JTBD; from other tabs the choices stay. A file without a filled row: «В
    файле нет непустых строк.» After an import: «Последний импорт: обновлено N,
    новых фраз M, служебных строк K» (N = rows of known phrases, M = «Новая из
    импорта») and «Не сопоставлено: K» listing every row that was not data
    (metadata, header above metadata, «Итого» and below, invalid metrics, no
    phrase) with «Служебные строки не попали в таблицу спроса.»
  - **«Семантика и спрос» ↔ «Семантика страницы»** (rewrite, 2026-12-07, product
    owner; legacy only reads the page into the list): the block is where the
    user researches which phrases the product keeps, so both directions update
    at once (every write refreshes both blocks). Nothing is removed by the sync.
    - **Columns, nothing under the phrase** (redesign 2026-12-07, product owner:
      every mark and action lives in a column of the row, none is repeated):
      Ключевое слово, the six metrics, ⧉, «Релевантность», «Источник», «×».
    - **Источник** replaces the «JTBD» column (`product_demand::membership`):
      the button reads «JTBD №k» / the additional JTBD name or «Вне JTBD», with
      «· Семантика страницы» when the query is on the product's page (framed
      when both); below it the origin — source links «Gate 0 ↗» / «Семантика
      страницы ↗», «Импорт · новая» for a phrase the file brought, else
      «Анализ». The button opens a popover: the JTBD choice (Вне JTBD / JTBD №1
      / JTBD №k — **no «Компания»**: the company and a product are parallel and
      do not cross) and the checkbox «Семантика страницы». The system fills both
      by itself (concept bucket, the page list); the user overrides by hand.
      Filter «Источник» (Любой / JTBD / Семантика страницы / JTBD и Семантика
      страницы / Вне JTBD, не на странице) and «Только новые из импорта (N)»
      narrow the tab; the export adds «Релевантность» (with «Не релевантна») and
      «Источник» (the import reads only the phrase and the metrics).
    - **«Семантика страницы» ticked** (`POST …/demand/phrases/to-page`): appends
      the phrase once to the «Семантика страницы» of the product's one page
      (`site_product_page::semantics_page`: «Карточка товара» for «Чистый
      продукт» / «Продукт с сервисом», «Страница услуги» for «Гибрид» / «Сервис
      с продуктом» / «Чистый сервис»). Disabled with «Сначала выберите тип
      продукта…» while the continuum is unset (both pages are shown then) and
      «Сначала добавьте содержимое страницы продукта.» before «+ Добавить
      содержимое». The query is plain text on the page (no «Семантика и спрос»
      link, so it stays editable).
    - **«Семантика страницы» unticked** (`POST …/demand/phrases/from-page`):
      removes the query from the product's page; the phrase stays in the list —
      it is stored in the analysis first with its page metrics (empty stored
      metrics take the page ones), so nothing is lost.
    - **Не релевантна** is the last value of «Релевантность» (Не оценено /
      Высокая / Средняя / Низкая / Не релевантна; `PUT …/demand/relevance` with
      `not_relevant`, table `product_phrase_not_relevant`; sorts below
      «Низкая»). Also settable from a product page query in «Семантика
      страницы»; the phrase stays in the list, in its JTBD and on the page (in
      «Ключевые слова»), struck through. Only a phrase of the list can be
      marked; choosing it clears «Импорт · новая».
    - **«×» → «Кандидаты из карточки»** (`POST …/demand/phrases/to-candidates`;
      2026-12-07, product owner: this block is where phrases and their potential
      are analysed, so it has every tool, and a phrase not needed is never
      deleted here): on every row. The phrase is stored in the analysis first
      (page metrics fill its empty values), then the row is **parked**
      (`product_demand_rows.parked`, «Импорт · новая» cleared) with its metrics,
      JTBD and rating; its query leaves the product's page; its Gate 0 phrase of
      the product (first one) becomes the card draft (other Gate 0 rows with the
      same phrase are deleted), else its card phrase goes back to draft, else a
      manual card draft is added. A parked row does not put the phrase into the
      list by itself: it comes back with all its data as soon as a source has
      the phrase again — «✓ Подтвердить» in «Кандидаты из карточки», the phrase
      back in Gate 0 or on the page — or when «+ Добавить запрос в анализ» types
      it again. Deleting the candidate deletes its parked data. The metrics
      import un-parks the phrases it writes.
    - **Page metrics:** a product page query without imported metrics of its own
      shows the phrase's stored «Семантика и спрос» metrics (what the metrics
      import wrote).
  - **Кандидаты из карточки** («Кандидаты из карточки · Gate 1», a closed
    section at the end of the workspace; legacy
    `guruGate1MiddleKeywordFoundationHtmlV257`, «Фундамент ключевых слов
    (середина)»): **every product** (rewrite 2026-12-07, product owner: «×» of
    the analysis moves phrases here, services included; legacy showed it only
    with a «Карточка товара»); «Сгенерировать кандидатов» needs the «Карточка
    товара» texts (disabled otherwise). **The table of «Спрос, ценность,
    позиционирование»** (same columns, product owner): Ключевое слово (edited as
    a Gate 0 phrase, dashed while a draft), the six metrics and «Релевантность»
    (editable, `PUT …/demand/metric` / `…/relevance` with the candidate's key; a
    value typed here is kept parked for when it is confirmed), ⧉, «Источник»
    («Из анализа» for a phrase «×» moved, else Вручную / Сгенерировано /
    Импортировано; Черновик / Подтверждено, «✓ Подтвердить», «Точно / Похоже»
    overlaps, the stale note), «×» (deletes the candidate and its data), «Итого
    по выборке» of the list. The same phrase list as «Фундамент ключевых слов ·
    Продукт/Услуга» (`company_keywords` rows flagged `card`; edit / confirm /
    delete through `/projects/{id}/keywords/{keyword_id}`): «Фундамент ключевых
    слов (середина)», «Кандидаты из Героя, Смысла, условий доставки, процесса
    создания и SEO-сниппета этого товара.», «N предложено · M подтверждено ·
    Только этот продукт» (proposed: filled phrases shown; confirmed: the
    product's own), «Сгенерировать кандидатов» (disabled with «Сначала заполните
    хотя бы одно поле карточки товара.» when every source is empty), «+ Добавить
    вручную», «Экспорт CSV» (`keyword-foundation-middle-<товар>.csv`,
    `phrase,source,status`), «Импорт CSV/XLS/XLSX», «Последний запуск: добавлено
    N», «Кандидатов пока нет.»; rows as in Gate 0 (no overlap badge; «За другим
    продуктом» for a phrase pinned elsewhere).
    - **Сгенерировать кандидатов** (`guruGate1MiddleSnapshotV257`,
      `guruKeywordFoundationGenerateV257` without a limit): sources hero (H1,
      «Краткое описание», both resolved from the catalog when empty), meaning
      (Заголовок, Текст), delivery (Заголовок, Описание, each «Условие N» title
      and description), creation, SEO-сниппет (Title, Description); the SEO
      «Ключевые слова» come first as written, then every 2–4-word phrase ranked
      as in Gate 0 (`keyword::ranked`, unbalanced); nothing already in this list
      or in the product's Gate 0 list. New phrases are `generated` drafts with
      the card fingerprint (over the five sources and the SEO keywords) —
      «Стратегия изменилась с момента генерации» when the card texts changed.
    - **Импорт CSV/XLS/XLSX:** the phrase file is read as «Семантика страницы»
      reads one (`site_audit_semantics::parse_import`; ГУРУ
      `phrase,source,status` keeps source and status, else `imported` /
      `draft`); «Фундамент ключевых слов (середина) · как применить N фраз?»,
      «Товар: X. Пустые строки и повторы внутри файла уже исключены.», «Добавить
      к существующим» / «Заменить полностью» («Текущий список будет заменён
      содержимым файла.», also clears «Последний запуск»). Phrases already in
      the product's Gate 0 list are skipped; none → «В файле не найдено ни одной
      непустой фразы.»
    - Phrases put into an additional JTBD leave the list, its counts and its
      export (`guruGate1MiddleVisibleEntriesV281`). Confirmed phrases the
      product owns join the demand list after the Gate 0 ones with the source
      link «Gate 1 ↗» (opens this section) and count for the «Фундамент» block.
  - **Duplicate-phrase decisions across JTBD** (legacy «Повторяющиеся ключевые
    слова», `guruGate1DuplicatePhrasesV562`): legacy shows the panel only when a
    phrase belongs to several JTBD groups, which comes from Gate 4 group
    memberships or from old query groups. Here a phrase has exactly one JTBD
    choice (the import from an additional tab moves it too), so a duplicate
    cannot arise and the panel is not built.
  - **Deviations:** totals follow the tab, not the search text; a phrase is
    added through an input under the table rather than an empty row; «Отменить»
    stores the previous group as an explicit choice. Metrics import: legacy puts
    new candidates of a service onto the «Страница услуги» row, where no editor
    shows them; here they go to the Gate 0 product list. «Кандидаты из карточки»
    shows an empty row after «+ Добавить вручную» (legacy hides empty rows, so
    its added row never appears); its import reads the first sheet of XLS / XLSX
    (legacy: every sheet).
  - **Not ported yet:** Gate 4 rows (and so the Gate 4 JTBD memberships behind
    duplicate decisions).
- **Сравнение проектов · Продукт/Услуга** (live 2.3.526:
  `gate1-product-comparison-workspace.js`,
  `gate1-product-comparison-criteria.js`, Bergen helpers in
  `gate1-competitor-table-v540.js`; `crates/domain/src/product_comparison.rs`,
  tables `product_competitors`, `product_comparison_phrases`,
  `product_comparison_own`, `GET …/products/{product}/comparison`):
  - **Header:** «Сравнение проектов · Продукт/Услуга», the product, status pill,
    «filled/total ответов прямых конкурентов · N колонок», «Развернуть ↓» /
    «Свернуть ↑» (closed by default).
  - **Phrases** (`g1BergenJtbdsV543`): JTBD №1 when its sentence is written,
    then the written additional JTBD; each with the «Семантика и спрос» phrases
    of its group (stored or confirmed phrases assigned to it, by hand or by
    concept), by «Примерное количество запросов» (descending, none last), then
    text. Without phrases: «Добавьте ключевые слова продукта в блоке «Семантика
    и спрос».» and «Открыть источник →».
  - **«Поисковый запрос»:** the current phrase is the chosen one, else
    unfinished first, by frequency, by text. «Обработано P из M» (finished and
    rated), «Запрос K из M» (list position), the list of phrases with «Найдено
    по запросу» and the four type counts. «Скопируйте запрос, проверьте выдачу и
    отметьте найденных конкурентов. Затем завершите поиск и оцените
    релевантность.» Buttons «+ Конкурент», «Копировать», «Завершить поиск по
    выбранному запросу» (disabled «Поиск завершён»), «Следующий поисковый
    запрос» (enabled when finished, rated or nobody found, and at least two
    phrases; goes to the next phrase in list order, cyclic). Marking found does
    **not** reopen the search (unlike the company block). Finished:
    «Релевантность» (shared with «Семантика и спрос») and «Показать у
    конкурентов» / «Убрать из сравнения», counts «Найдено по запросу: N» +
    Прямые конкуренты / Заменители / Потенциальные / Не конкуренты / Не
    классифицированы; else «После завершения поиска оцените релевантность
    запроса.»
  - **Form «+ Конкурент»** (four sections: Мини-версия поисковой выдачи —
    Заголовок в выдаче, Домен, Описание, Рейтинг ★, Количество отзывов, Цена;
    Тип конкурента «Прямой» / «Заменитель»; Мини-версия посадочной страницы —
    address, Наименование, О продукте, CTA rows «+ Добавить CTA», Цена;
    Похожесть предложения Да / Нет / Не указано). Domain invalid → «Введите
    корректный домен или адрес сайта». A domain of this product's competitor
    marks it found («Существующий конкурент отмечен для текущего запроса.»,
    button «Отметить для запроса»); of another product's or the company's
    competitor → «Уже есть в сравнении <продукта «X» / компании>: <name>.
    Сохранённые данные будут использованы без повторного ввода.», button
    «Использовать данные конкурента»: a new competitor with its name, domain and
    texts but no type and no similarity («Данные конкурента использованы и
    связаны с текущим запросом.»). New: «Добавить без посадочной страницы» needs
    the title («Укажите заголовок в выдаче»); «Добавить конкурента» needs title,
    name, type and similarity («Укажите название, заголовок в выдаче, тип
    конкурента и похожесть предложения»); «Конкурент отмечен для текущего
    запроса.» Price keeps digits and one separator.
  - **«Конкуренты в сравнении · N»** (all competitors) with «Найдено по запросу:
    N»: name, «domain · Найден по N запросу/запросам», «Редактировать» / «Скрыть
    данные» (the four sections editable, saved on leaving a field, plus «По
    каким запросам найден · X из Y» checkboxes of the other phrases), «Критерии
    сравнения ↗», menu ⋯ «Отметить найденным» / «Убрать из найденных» (««X»
    убран из найденных · Отменить» for 6 s) and «Удалить…» → «Удалить «X»?»
    Отмена / Удалить (archived, data kept).
  - **«Запросы и релевантность · N»** (closed by default): «Найти запрос»,
    relevance segments Все / Высокая / Средняя / Низкая / Не оценена with
    counts, columns Запрос / Релевантность / Найдено конкурентов / Запросов
    sortable (default Запросов ↓; the same column flips, another starts ↓; ties
    by text), a row opens its competitors «name · type» («Конкуренты не
    найдены») and «Перейти к запросу»; «Ничего не найдено. Сбросьте фильтр.»,
    «Показано N из M», «Сбросить».
  - **Type** (`g1BergenTypeV543`): the chosen «Прямой» / «Заменитель»; else with
    «Похожесть предложения» Да → Прямой when found by a phrase of some JTBD,
    else Потенциальный; Нет → Заменитель / Не конкурент; not answered → Не
    классифицирован. Note under the choice: «Выбран вручную» / «Определён
    автоматически» / «Тип не определён», + « · этап 2 доступен» (direct) / « ·
    этап 2 не требуется» (substitute).
  - **«Сравнение»:** filters «Все · N», «Прямые конкуренты · N», «Заменители ·
    N», two columns per page «Конкуренты a–b из N» ‹ › (one on a screen up to
    700 px, legacy `g1ProductComparisonPageSize`). The label column and «Мы»
    plus the page's competitors share the block width (legacy
    `minmax(0, 190px) repeat(n, minmax(0, 1fr))`): columns never grow with their
    text, long texts and addresses wrap inside them, and only a block narrower
    than the column minimums scrolls sideways (issue #3: columns sized to their
    text pushed the competitors off screen). Rows: Кто («Мы» · product · page
    address «Адрес не указан» · «Наш продукт»; competitor «Конкурент N» name
    input, domain link + copy, «▲ N преимуществ · ▼ N отставаний · нужен ответ
    N»), Что клиент видит в поиске (search card; empty → «Не заполнено · Открыть
    источник»), Тип конкурента, Что клиент видит после клика (landing card:
    address, photo, Наименование, О продукте, CTA, Цена, ours also «Ссылка на
    сайт целиком»), Похожесть предложения, Критерии сравнения, «Проверено: дата
    и источник» (Дата, URL / скриншот, «Открыть источник ↗»).
  - **«Мы»** (`g1BergenOwnProductPreviewV602`) from «Карточка товара»: title /
    name = H1 or the product name, description = «Краткое описание» or «Смысл
    товара», price, CTA = the two hero buttons (else the product offer CTA),
    main photo, reviews = written reviews, details = delivery text, page address
    from «Платформа».
  - **Criteria** (`G1PC_CRITERIA_V603`), «Детали» per row (our source with
    «Открыть источник →», per competitor «Заметка» and «Прежние поля: …»
    editable): Этап 1 «Кто конкурент» — Та же аудитория (Gate 0 product
    segments), Тот же регион (passport geography), Тот же тип бизнеса и
    производство (passport niche · «Как создаётся»), Те же каналы продаж (page
    address; Gate 4 channels later), Те же запросы в рекламе (the phrases); «Наш
    ориентир из источника» shows the source, «Совпадает с нами?» Да / Нет /
    Неизвестно. Этап 2 «Насколько он силён» — Закрывает задачу клиента (JTBD +
    positioning), Паритет («Как создаётся», «Краткое описание», catalog
    description), Понятный оффер и CTA (product offer · CTA), Доставка (delivery
    text and conditions), Доверие (reviews, delivery text); «У нас» defaults to
    Да when the source has text, else Неизвестно; «У него» Да / Нет /
    Неизвестно, «не требуется» for a substitute. «Та же аудитория» defaults to
    Да when the competitor is found by a JTBD phrase (Нет otherwise) while the
    product has JTBD. ▲ our yes / their no, ▼ our no / their yes. Count: stage-2
    «У нас» answers + every required competitor answer; «Готово» when all
    answered, else «В работе» («0 из 5 ответов» with no competitors).
  - **Status** (`projectComparisonProductStatus`): direct competitors × 23
    answers (Bergen fields; «advertisements» = search title or description,
    «similarity» = answered); 0 → «Не начато», all → «Готово», else «В работе».
    Once any criteria answer is stored and the 23 answers are not all filled,
    the criteria count replaces it.
  - **Product photo** (`g1BergenLandingPhotoV575`,
    `g1BergenPrepareSearchPhotoV569`; stored as the competitor field `image`, a
    `site_image` value of this project, else 422 «Выберите JPG, PNG или WebP.»):
    the tile «Загрузка фотографии продукта» in the «+ Конкурент» form (sent with
    the competitor) and in the editor's search section (with × «Удалить фото
    продукта»), and the photo of a competitor's landing card in «Сравнение»
    («Загрузить фото продукта» / «Заменить фото»). JPG, PNG or WebP only
    («Выберите JPG, PNG или WebP.»), ≤ 12 MB («Фото должно быть не больше 12
    МБ.»); scaled to 560 px (WebP) and uploaded through
    `POST /projects/{id}/site-images`; status «Подготавливаю фото…» → «Фото
    сохранено» / «Фото удалено» / «Не удалось загрузить фото.». The search card
    shows the photo read-only. «Мы» shows the main photo of «Карточка товара»
    (its upload stays in the card). Deviation: legacy stored a ≤ 180 KB JPEG
    data URL in the workspace; ours is a server image.
  - **Deviations / not ported yet:** «Ещё объявления», the archived «прежняя
    запись» texts (no legacy data), Gate 4 channels in «Те же каналы продаж»;
    the company-scope Bergen table. Columns per page are always two (legacy: one
    under 700 px).
- **Юнит-экономика · Продукт/Услуга** (live: `g1RenderUnitEconomics` + the
  v2.2.1 product filter in `app.js`, calculator page `prototip_roi_brown.html`,
  maths `GuruBrownCalculator` in `platform-relations.js`; ours:
  `crates/domain/src/unit_economics.rs`, table `product_unit_economics`,
  `GET /projects/{id}/unit-economics`,
  `GET/PUT /projects/{id}/products/{product}/unit-economics`):
  - **Header:** «R из D направлений · P из N продуктов / услуг готово»
    (directions = catalog categories; a direction is ready when all its products
    are, «Не начато» without products); «Показать все направления» shows every
    direction with its products, else only the selected product. «ИИ · Помочь
    заполнить» is dropped.
  - **Calculator** (one per product, saved on the server; legacy kept it in the
    browser). Period and «План продаж, ед.» come from the product's business
    goal: start, end (computed in weekly mode), the sales target for a «Продажи»
    goal, else «Плановые продажи» (a whole number ≥ 1). First opening: «Название
    в расчёте» = product name, «Тип единицы» = Услуга for service continuums,
    «Ваша плановая цена» = the card price when it is a plain number.
  - **Formulas** (`calculate`): material unit cost = cost ÷ qty; capital =
    (start + end) ÷ 2 × unit cost; hour cost = cost ÷ hours; usage converts
    within one unit group (г = 0.001 кг, мл = 0.001 л; area = width × length),
    used = usage ÷ (1 − loss%, max 95; zero divisor → 0.05); budget per unit = Σ
    budgets ÷ plan; full cost = materials + work + budget per unit + extras +
    individual + quality loss; break-even = full ÷ (1 − fee); markup price =
    full × (1 + markup%) ÷ (1 − fee); recommended = ceil(max ÷ step) × step,
    step ∈ {10, 50, 100, 500} else 100.
  - **Status** (`readiness`): nothing saved or entered → «Не начато»; complete →
    «Готово»; else «В работе».
  - **Published to the forecast:** your price else the recommended one; margin =
    (price × (1 − fee) − (full − advertising per unit)) ÷ price.
  - **Web** (`apps/web/src/features/analytics/unit-economics.tsx`): sections 1–5
    as on live with every row card (purchased materials, work, per-unit
    materials and work, extra materials, per-unit costs, quality loss, period
    budgets), the breakdown, Brown price, financial result and checks; edits
    autosave to the server (debounced PUT, the answer brings the calculation).
    «Открыть бизнес-цель» opens the Gate 0 goal. «Файлы и печать»: JSON
    export/import (import goes through server validation), CSV export (legacy
    rows), print, «Сбросить расчёт» (PUT `{}`, with a confirm). «Источники
    выбранного продукта»: segment, JTBD, intent from the Gate 0 foundation, card
    price, the published price and margin; «Допустимый CPA» is «Не указано»
    until the forecast is ported.
  - **Differences from live:** saved on the server, not in the browser
    («Изменения сохраняются на сервере…»); «ИИ · Помочь заполнить» and «+
    Добавить продукт / услугу» are dropped (products are added in the Gate 0
    catalog).
- **Page cards** (Карточка товара / Страница услуги): structured blocks (hero,
  gallery, …), Tilda block codes per logical block, per-page keyword list
  (`page-semantics`), SEO snippet, indexation check. Delivery/guarantee and
  legal page editors with audits.
- **Product demand workspace:** merges confirmed phrases from Gate 0
  foundation + Gate 1 foundation + page semantics. Per-phrase metrics imported
  from CSV/XLSX of Wordstat / Директ budget forecast:
  `kw, vol, queryCount, forecastClicks, clickPrice, bid, forecastBudget`.
  Phrases assigned to main and additional JTBDs. CSV export.
- **Competitor comparison per product** (Bergen–Peteraf model): competitors
  added per phrase or JTBD, typed
  `Прямой | Заменитель | Потенциальный | Не конкурент | Не классифицирован`.
  Criteria group 1 (market commonality): same audience, region, business type,
  sales channels, ad queries. Group 2 (offer/resource parity): closes the
  client's task, category parity, clear offer/CTA, delivery, trust. Scoring: per
  group-2 criterion, «own yes / competitor no» +1, «own no / competitor yes» −1.
- **Unit economics per product:** sections revenue/AOV → margin → LTV → allowed
  DRR (ad-cost share of revenue) → target CPA/CPL → ad limits. Live AOV and
  margin come from the embedded **Brown price calculator**
  (`GuruBrownCalculator`):
  - full cost = materials + labour + budget/volume + extras + individual +
    quality loss
  - break-even = full / (1 − fee); markup price = full·(1+markup)/(1−fee)
  - recommended price = ceil(max(breakEven, markupPrice)/step)·step, step ∈ {10,
    50, 100, 500}
  - published to Forecasting: `aov`,
    `marginPercent = (aov·(1−fee) − (full − adPer)) / aov`
  - Exposes `allowedCpa / allowedCpl / targetDrr / ltv` to Implementation.
- **Blog as a system** (`gate1-blog-system.js`, actually rendered in
  Implementation).

### Hidden / retired

«Спрос: семантика, кластеризация, намерения» 7-step Директ-Поиск and 7-step РСЯ
method (cards 39–53) — `hidden: true`. Old 10-step competitor research flow —
archived.

### Outputs

Confirmed phrases + metrics, competitors, allowed CPL/CPA, page URLs and
structure → Implementation search build and message checks; Forecasting
economics.

---

## Gate 2 · Готовность к трафику (Traffic readiness)

Company pages have separate advertising readiness evidence. Gate 2 uses the same
URL and UTM request and redirect rules as the product check. A verified company
control view is reused only for the same page and counter. A manual conversion
confirmation records the current page, counter and goal. The cabinet-level steps
have their own progress and remain the source of access readiness. Gate 3 reads
the same checks for the selected launch page. Direct settings are compared only
for campaigns confirmed for that company page.

For «Яндекс Бизнес», initial Gate 2 readiness counts the organization's listing,
access, completed details and correct site link. «Ответьте на отзывы» remains
available with its saved history but is excluded from readiness counts and
status. Ongoing review handling belongs to Gate 4.

**Question answered:** does measurement, lead capture, search visibility and
legal infrastructure work _before_ paying for traffic («бренд не слепой»).

### Model

A numbered **step wizard / checklist per service**, split Company / Product. A
step is done when the user marks it, when required evidence is present, or via
an auto/reference resolver. **An observed problem overrides a manual mark.** If
source data changes, the saved mark is invalidated via a context fingerprint.
Product steps depend on company steps being ready.

### Live structure (2.3.526) — port this, the tables below are background

- Company header «Техническая основа компании · N из K блоков готово · X%», K =
  every Gate 2 unit of the sidebar (14 company units + the selected product's 6:
  «0 из 20 блоков готово · 0%» on live; the rewrite shows the title without the
  count yet); «Пошаговая настройка и проверка технической основы.» Blocks: Домен
  и HTTPS · group **Яндекс** «Аналитика, поиск, карты и реклама · N из 4
  разделов» (Метрика · счётчик, Метрика · конверсионная цель, Вебмастер, Бизнес,
  Директ · кабинет) · group **VK** «N из 26 шагов · N из 2 разделов» · Telegram
  Ads · кабинет (4 шага) · Meta Ads · кабинет и пиксель (4) · group **Google**
  «Готово N из 3 сервисов» (GA4, Search Console, Google Ads · конверсии) · Приём
  заявок (7 шагов, «Укажите систему приёма заявок в Gate 0») · Юридическая
  защита (17 шагов, «Открыть поле URL политики в Gate 0») · «Ранее сохранённые
  разделы · 16 карточек» (archive). Each service: «Открыть сервис ↗»,
  «Изменить».
- «Технический SEO» is **not** a company block on live — locate it before
  porting.
- Product: «Проверка целевого маршрута и заявок для выбранной позиции.»,
  breadcrumb, «Готовность выбранного продукта · N из 6 готово»: Посадочная
  товара (9 шагов, URL) · group **Яндекс · Продукт/Услуга** «Аналитика, поиск и
  реклама выбранного продукта · N из 3 разделов» (Метрика, Вебмастер, Директ) ·
  События VK Рекламы (5) · Сквозная проверка заявки (5) · «Ранее сохранённые
  разделы · 6 карточек».
- Inventory: [04-live-inventory.md](04-live-inventory.md).

### Status of the port

- **Company services, step checklists** (`guru_domain::traffic_services`, table
  `company_service_steps`, `GET /api/projects/{id}/traffic-readiness`,
  `PUT …/services/{service_id}/steps/{step_id}`): «Telegram Ads · кабинет»,
  «Meta Ads · кабинет и пиксель», «Яндекс Бизнес» (in the «Яндекс» group; titled
  groups «Карточка организации» / «Сайт и отзывы», steps 01–05) and the «Google»
  group (Google Analytics 4, Google Search Console, Google Ads · конверсии) with
  the live step texts, «Как сделать» guides and links, «Справка ↗», «Адрес сайта
  из Gate 0» (passport website) and «Открыть сервис ↗».
  - A step is done when marked «Готово» (a checkbox in plain lists of up to 4
    steps, a «Готово» button in numbered sections «1. …» / «1.1»). Service
    status: «Не требуется» → all steps done «Готово» → some done «В работе» →
    «Не начато».
  - «Не требуется» comes from Gate 0 «Текущее состояние маркетинговой системы»:
    Telegram Ads — the «Telegram Ads» infrastructure row, or every «Telegram
    Ads» channel; Meta Ads and Google Ads — every channel of the platform (at
    least one row); GA4 and Search Console — their infrastructure row; Яндекс
    Бизнес — the «Яндекс Карты · Карточка организации» channel. A service that
    is not needed counts no done steps and is left out of the group.
  - «Google»: «Готово N из M сервисов» over the needed ones, «K из T вне
    расчёта»; «Готово» when all needed are ready, «В работе» when any is
    started.
  - **«Приём заявок»** (sections «Система заявок», «Передача данных», «Проверка
    заявки»): step 1.1 needs the receiving system from Gate 0 (the comment of
    the «CRM» infrastructure row, shown as «CRM из Gate 0»); without it the step
    shows «Требует проверки», keeps a saved mark that does not count, and the
    header reads «Проверено N из 7 шагов · Укажите систему приёма заявок в Gate
    0». Step 3.2 has two results, «Заявка получена» (done) and «Не получена»
    (failed → the service and its section are «Проблема»); a failed result is
    accepted only on such a step (422 otherwise). «Не требуется» from the «CRM»
    infrastructure row.
  - Service status (all services): «Не требуется» → any failed step «Проблема» →
    all steps ready «Готово» → some ready «В работе» → «Не начато». Groups: a
    problem wins over «Готово».
  - **«Домен и HTTPS»** (first company block; `guru_domain::site_check`,
    `guru_integrations::site_check`, table `site_checks`,
    `POST /api/projects/{id}/traffic-readiness/site-check`, state in `domain` of
    the GET): «Адрес:» the host of the passport website («Не указан в Паспорте
    проекта» → «Проверить сайт» disabled; 422 from the API), «Проверить сайт»
    («Проверяем…»), «Общий результат:» «Не проверено» / «Результат устарел —
    проверьте сайт повторно» / «Готово» / «Требует внимания» / «Не удалось
    проверить», the facts «HTTPS: Работает», «Сертификат: Действителен» (dates
    and trust), «Домен: Совпадает», «Срок действия: N дн.», «Переадресации:
    Корректны» (each «Проблема» / «Не проверено» otherwise), «<дата> · Снимок
    действителен до 24 часов…», the issue messages once each; «Детали проверки»:
    every entry chain hop by hop (`url → code → location`, the chain's message),
    «HTTP конечной страницы: … Запросов: … Время: … мс.», the note, the
    certificates as JSON, «Проверка результата · История: N» (newest first, each
    «<дата> · <результат>» opening its JSON), «SSL Labs · дополнительная
    диагностика ↗» and the closing note. The legacy dump «Сохранённые настройки
    и прежние пользовательские значения» is not ported (no legacy values exist
    here).
    - **The check** (legacy `probe`): the target is `https://<host>/` of the
      passport website (IDN → punycode; no login, no port, no IP, at least one
      dot, LDH labels, not
      `.localhost/.local/.internal/.lan/.home/.test/.invalid/.onion/.arpa` →
      `invalid_domain`). Entry addresses: the target, `http://bare/`,
      `https://bare/`, `http://www.bare/`, `https://www.bare/` (no repeats).
      Each chain: ≤ 6 hops, staying on `bare` / `www.bare` without login or port
      (`redirect_target`), no URL twice (`redirect_loop`), ≤ 20 requests in all
      (`request_limit`), 20 s in all and 4 s per hop (`timeout`). Every hop
      resolves DNS; any non-public address (the legacy IPv4/IPv6 denylist, IPv6
      only 2000::/3) → `private_address`; the connection goes to the first,
      pinned address. HTTPS: no request until the certificate is trusted
      (Mozilla roots), in date and names the host (`tls_invalid`, with the
      reasons «Срок сертификата истёк…», «Срок действия сертификата ещё не
      начался…», «Сертификат не соответствует домену…», «Цепочка сертификатов не
      доверена или неполна…»). 301/302/303/307/308 follow `Location` (none →
      `redirect_wrong`; HTTPS → HTTP → `redirect_wrong`); other non-2xx →
      `http_error`; a 2xx on HTTP → `redirect_wrong`. Every passing variant must
      end on the canonical chain's final URL (`redirect_wrong`). Failed chains:
      `tls_invalid`, `http_error`, `redirect_loop`, `redirect_limit`,
      `redirect_wrong`; the rest are inconclusive. Result: any failed → failed;
      all passed → passed; else unknown. `https` passes when every hop of the
      canonical chain had a good certificate and it ended 2xx; `redirects` when
      all chains passed.
    - **Status** (legacy `g2AutoSiteStatus`): no check → «Не начато»; the latest
      check is stale (another policy or address, 24 hours old, or a passed check
      with a certificate expired since) → «В работе»; failed → «Проблема»;
      passed → «Готово»; inconclusive → «В работе». A check that cannot start
      (unusable address, network) is still kept as an inconclusive check with
      its message. One check at a time per project and not more often than every
      1.5 s (429 «Проверка уже выполняется. Подождите и повторите.»).
  - **«Яндекс Директ · кабинет»** (in the «Яндекс» group after «Яндекс Бизнес»):
    one section «1. Создание и настройка кабинета» with 1.1 «Основной рекламный
    кабинет» and 1.2 «Доступы и представители». «Как сделать» is the live
    Markdown guide (`crates/domain/content/direct-*.md`: headings, lists,
    tables, links), where the «Коричное яблоко» sample results are replaced, as
    on live, by «Данные выбранного проекта» (Проект, Основной адрес сайта =
    passport website, a note). Step 1.1 uses the stored Passport API
    confirmation for the current site and cabinet and shows its time. When the
    evidence is unavailable, the existing manual marks remain available. Step
    1.2 shows personal access from the grant connected by the current user,
    including their role when available. Its description and «Как сделать»
    address the current user’s access. The guide follows the shown status and
    gives no extra steps once access is confirmed. Product Direct reviews keep
    their result for the same stored ClientId and unchanged product inputs. A
    review without a provable link to the current ClientId requires another
    check when a cabinet is confirmed. «Не требуется» (label «Не требуется»)
    from the Gate 0 «Яндекс Директ» infrastructure row or when every «Яндекс
    Директ» channel is not needed. Not ported: the legacy-only fields of the old
    Директ record («Рабочий логин кабинета», payer country / currency / email /
    phone, «Главный представитель по ранее сохранённым данным»), the «Требует
    повторной проверки» state they fed (a mark made for another login or
    address), the ✓ marker and «Прежние результаты и история». The company
    headers for Метрика, Вебмастер and Директ use the same readiness placement
    as the product headers. The name and progress are on the left, while service
    links or connection information precede the single readiness status on the
    right.

  - **«Яндекс Метрика · Компания»** (first in the «Яндекс» group, under the
    sub-heading «Метрика»; legacy `gate2-metrika-unified.js`, which replaces the
    older «счётчик» / «конверсионная цель» wizard cards on the page — live
    2.3.526 shows only this block — while the sidebar and the navigator still
    count those two units, see «Sidebar units» below). Always shown (legacy
    mounts it whatever Gate 0 says). Header «N из M разделов готово · K не
    требуется» and «Открыть Метрику ↗». Four sections, each with «N из M шагов»
    (ready steps of those not marked «Не требуется»), a status and the purpose
    line:
    1. «Подключение счётчика» — «Найти счётчик, установить его и подтвердить
       передачу визитов.»: 1.1 Найти или создать счётчик, 1.2 Сохранить ID
       счётчика, 1.3 Подключить счётчик к сайту, 1.4 Проверить установку и
       передачу данных.
    2. «Базовые настройки» — «Параметры счётчика, автоцели, Вебвизор, фильтры и
       доступ.»: 2.1 Проверить параметры счётчика, 2.2 Проверить автоматические
       цели, 2.3 Настроить Вебвизор, 2.4 Настроить внутренние визиты, 2.5
       Проверить учёт роботов, 2.6 Проверить права доступа.
    3. «Конверсионные цели» with sub-groups «3.1. Основные конверсии» (3.1.1
       Оформленный заказ … 3.1.7 Полученная заявка из окна (Pop-up)), «3.2.
       Промежуточные конверсии» (3.2.1 Добавление товара в корзину, 3.2.2 Клик
       по номеру телефона), «3.3. Поведенческие цели» (3.3.1 Поиск по сайту …
       3.3.5 Продолжительность визита).
    4. «Дополнительные инструменты» — «Контентная аналитика и Яндекс Тег
       Менеджер при необходимости.»: 4.1 Контентная аналитика, 4.2 Яндекс Тег
       Менеджер.
    - Sections 1–2: «Как сделать» is the live guide («Где нажать / Как
      проверить», «Сверка», «Официальная справка ↗» and the extra links;
      `crates/domain/content/metrika/s*.md`), buttons «Подтвердить сверку» /
      «Проблема». 1.1, 1.3 and 2.1 show «Адрес сайта из Gate 0». Sections 3–4:
      the verbatim Markdown guides (`crates/domain/content/metrika/<goal>.md`,
      byte-identical to legacy), buttons «Готово» / «Требует проверки» /
      «Проблема», and «Не требуется» on every step but 3.1.1 (legacy
      `G2MU_OPTIONAL_STEPS`). Guides load when «Как сделать» opens
      (`GET /api/traffic-readiness/guides/{service}/{step}`).
    - Status (legacy `g2muAggregate`, for a section and for the block over its
      sections): all «Не требуется» → «Не требуется»; a «Проблема» wins; a
      «Требует проверки» → «Требует повторной проверки»; all ready or not needed
      → «Готово»; any ready → «В работе»; else «Не начато». A step marked «Не
      требуется» counts as done and is left out of «M шагов»; a section of only
      such steps is «Не требуется» and is left out of «M разделов».
    - **Saved values** (`crates/domain/src/metrika_company.rs`, table
      `metrika_company`, `PUT /api/projects/{id}/traffic-readiness/metrika`;
      legacy `g2muFields`): 1.2 «ID счётчика» (text ≤ 40, trimmed; counts only
      as digits), 2.2 «Автоматические цели» and 2.3 «Вебвизор» (Не указано / Вкл
      / Откл), 2.4 «Фактический режим в Метрике» (Не указано / Только фильтр по
      IP / «Не учитывать мои визиты» включено / Выключен; only the last-but-one
      counts). The counter ID saves on leaving the field, the selects on change.
      «Подтвердить сверку» is refused (422) while the step's value does not
      count (legacy `g2muRequiredValues`).
    - **«Результат проверки счётчика»** on 1.4 (Найден / Не найден / Не
      проверено; legacy `counterCheck`): 1.4 «Подтвердить сверку» sets «Найден»,
      «Проблема» «Не найден»; clearing keeps it; another counter ID clears it.
      1.4 is ready only with «Найден»; a result without a 1.4 mark needs a
      recheck. Step 1.4 can also create a unique control URL for the user to
      open once. The connected counter must match the ID from step 1.2. The
      Metrika report must return an unsampled pageview for the exact URL before
      GURU shows proof. The hit time uses the counter's timezone. A test without
      proof can be checked for two days. Changing the site or counter hides
      proof tied to the previous configuration. The user can still confirm the
      manual check in this step.
      [Metrika Reporting API](https://yandex.ru/dev/metrika/ru/stat/openapi/data_1)
    - **What a confirmation was made for** (legacy `g2muFingerprint`): every
      mark keeps the inputs of its step — 1.1 the site; 1.2 the counter ID; 1.3
      site, counter, platform; 1.4 site, counter, counter check, platform;
      2.1/2.5/2.6 site and counter; 2.2/2.3 their value; 2.4 site, counter,
      filter mode; sections 3–4 site, counter, platform (+ goal and e-commerce
      values). The site is the Gate 0 «Платформа» home page, else the passport
      website. A result saved for other inputs → «Требует повторной проверки»; a
      value entered without a confirmation (1.2, 2.2, 2.3, 2.4) → «Требует
      повторной проверки»; a confirmation without its required value → «В
      работе». These count like «Требует проверки» in the section and block
      status.
    - **Sidebar units** (legacy `g2s4Units` → `g2wStatus` →
      `g2MetrikaCompanyStatusV374`; `metrika_company::unit_statuses`): Gate 2
      counts the block as two company units in place of one, «Яндекс Метрика ·
      счётчик · Компания» (`company-counter`) and «Яндекс Метрика ·
      конверсионная цель · Компания» (`company-goal`), so «14» company units and
      «N из 20» with a product, as on live. Counter = the block rule over
      1.1–1.4, 2.1–2.3, 2.6 (2.4 «внутренние визиты» and 2.5 «роботы» belong to
      neither unit); goal = the block rule over sections 3–4, and «В работе»
      instead of «Готово» while section 1 is not «Готово». «Требует повторной
      проверки» counts as «В работе» in both. The sidebar link of the counter
      opens step 1.2, of the goal section 3 (legacy anchors
      `#g2-metrika-company-counter`, `#g2-metrika-company-goals`). Nothing is
      stored for the units: they are read from the block's saved marks and
      values, so existing data keeps working.
    - **«Главная цель для паспорта проекта»** (added 2026-12-07; not on live
      2.3.526, which hides the legacy steps 3.3 «ID цели» / 3.6 «Работает» that
      set `primaryGoal`; `crates/http/src/routes/metrika_goal.rs`,
      `apps/web/src/features/traffic/metrika-primary-goal.tsx`, columns
      `metrika_company.primary_goal_*`). A panel at the top of section 3: «По
      этой цели «Показатели проекта» считают целевые визиты, достижения и
      конверсию…», the goal «<name> · ID <id>» with «Работает» / «Не работает» /
      «Не проверено», «Выбрать цель из Метрики» / «Выбрать другую цель» (a
      select of the active goals of the counter bound in the passport,
      `GET …/traffic-readiness/metrika/goals`; Deleted / Archived goals are left
      out), «Работает», «Не работает», «Сбросить цель».
      `PUT …/traffic-readiness/metrika/primary-goal {goal_id, state}`: a new
      goal is checked against the counter's goals (else 422), takes its name
      from Metrika and starts unchecked; `goal_id: ""` clears it; Metrika not
      «Подключён» → 409 (the panel: «Подключите Яндекс Метрику в паспорте
      проекта…» + «Открыть паспорт проекта →»). A goal of another counter than
      the bound one: «Цель выбрана для другого счётчика (…). Выберите цель
      счётчика … заново.» `PUT …/traffic-readiness/metrika` keeps the goal. The
      goal's name and ID enter the fingerprints of 3.1.2–3.3.5 (legacy
      `goal.name`, `goal.goalId`), so their marks need a re-check after another
      goal is picked. The passport reads the goal once it «Работает» for the
      bound counter (`metrika_company::confirmed_goal`, legacy
      `guruPassportV7Goal`).
    - Not ported yet: the Gate 2 platform (always empty in the fingerprints),
      the platform-specific install text and the Tilda variant of 1.3, the 2.4
      «Создать тестовые ссылки» test, the goal condition, «Другие сохранённые
      цели» and the e-commerce values of sections 3–4, «Проверено <дата>» and
      the step markers.
  - The «Яндекс» group shows sub-headings «Метрика», «Поиск и карты», «Реклама»
    and «N из M разделов готово · K не требуется» over its four services (legacy
    `g2yCompanyRefreshSummary`; «Поиск и карты» holds «Яндекс Вебмастер» and
    «Яндекс Бизнес»). The shared «Проверить Яндекс» summary is intentionally
    omitted, unlike live 2.3.526; its results remain in the Webmaster and
    Metrika steps below.
  - **«Яндекс Вебмастер · Компания»** (under «Поиск и карты», first; legacy
    `gate2-webmaster-unified.js` → `g2wmDiagnosticStepHtml`;
    `crates/domain/src/webmaster_company.rs`, marks in `company_service_steps`
    with service `company-webmaster`,
    `PUT /api/projects/{id}/traffic-readiness/webmaster/steps/{step_id}`,
    `apps/web/src/features/traffic/webmaster-block.tsx`). Header: status, «N из
    5 шагов», the connection label («Подключение ещё не проверено» / «Подключён»
    / …), «Подключить Яндекс Вебмастер» (a link to the passport while not
    connected), «Открыть сервис ↗». Live shows five steps in three sections (the
    `gate2-webmaster-*.md` guides and steps 3.1–3.3 are not shown on live
    2.3.526; 3.1–3.3 belong to the Gate 4 monitoring): 1 «Подключение сайта»
    (1.1 Основной адрес сайта, 1.2 Подтверждение прав), 2 «Доступность для
    индексирования» (2.1 Проверка доступности страниц, 2.2 Проверка Sitemap), 3
    «Подготовка к индексации» (3.4 Первичный запуск индексирования всех
    страниц); «0 из 1 шага» / «0 из 2 шагов»; «Контроль индексации и позиций в
    Gate 4» (opens Gate 4; hidden when not needed).
    - 1.1 / 1.2 (the user's observation in the service): «Как сделать» =
      «Сверьте фактическое состояние в сервисе.», «Где нажать / Как проверить»
      with the step path, «Открыть настройку ↗», «Сверка» (confirmed: the path
      only); «Текущее состояние: <status>», «Результат: Требуется подключение:
      авторизованный API Яндекс Вебмастера недоступен.» (confirmed: «Ранее
      подтверждено пользователем. Ручное подтверждение сохранено.»; 1.1 adds «
      HTTPS уже подтверждён общей проверкой домена.» when «Домен и HTTPS» is
      «Готово»), «Следующее действие: Откройте сервис и проверьте факт для
      выбранного сайта.», «Открыть Яндекс Вебмастер ↗»; with a usable passport
      website (`g2AutoSiteTarget`) «Критерий успеха: …» and «Подтвердить
      успешную проверку в сервисе»; «Снять подтверждение» with a saved mark
      (works only on a confirmed step); «Зафиксировать ошибку или отсутствие
      данных»: «В сервисе обнаружена ошибка» / «Данных пока нет».
    - Step state (legacy `g2wmStepStatus`): Gate 0 «Яндекс Вебмастер»
      infrastructure row or the «SEO · Страницы сайта» channel «Не требуется» →
      every step «Не требуется» (marks refused, 422); a mark saved for another
      main address (Gate 0 «Платформа» home page, else the passport website;
      plus the Gate 2 platform, not ported, empty) → «Требует повторной
      проверки»; error → «Проблема»; «Данных пока нет» → «Требует проверки»;
      confirmed: 1.1 without an `https://` main address → «В работе», without a
      usable passport website → «Требует проверки», else «Готово». «Подтвердить»
      without a site and clearing an unconfirmed step → 422. Section and block
      (`g2wmAggregate`): all not needed → «Не требуется»; a problem wins; all
      ready → «Готово»; any ready / in progress / needs check / recheck → «В
      работе»; else «Не начато».
    - 2.1, 2.2, 3.4 are automatic checks (section «Яндекс Вебмастер ·
      автоматические проверки» below). Before the first run: «Текущее состояние:
      Требует действия», «Результат: Автоматическая проверка ещё не выполнена.»,
      «Проверить» enabled; after a run: «Готово» / «Проблема» / «Не удалось
      проверить», the passed count («Проверено страниц: N…»), the first page
      problem «<url>: <текст>» with «Следующее действие: Исправьте…», «Успешные
      результаты · N», and the page / Sitemap report under «Детали проверки».
    - «Открыть настройку ↗» of the automatic steps opens the matching «Яндекс
      Вебмастер» section, never a registrar help page: 2.2 → «Файлы Sitemap»
      (`https://webmaster.yandex.ru/site/indexing/sitemap/`), 3.4 → «Переобход
      страниц» (`https://webmaster.yandex.ru/site/indexing/reindex/`); Вебмастер
      asks which site. The link only navigates: it runs no check, sends no URL
      and leaves the saved result and state as they are. 2.1 shows the page list
      instead of the link.
    - 3.4 checks the technical availability of the published pages and Sitemap.
      Once a current check confirms a company page can be indexed, the step
      offers it for an explicit recrawl request through the connected Webmaster
      host. Users can select individual pages or the whole list. The request
      keeps one task and status per URL, reuses queued tasks, and reports which
      URLs could not be sent when access or quota runs out. The optional «Обход
      по счётчикам» help link remains part of «Как сделать».
    - «Детали проверки, источники и история»: the source line, «Результат HTTP
      не равен присутствию в поиске.», «Страницы без опубликованного URL: N»
      (legacy `g2wmIndexingPages`: home, hub, «Контакты», «Доставка и оплата»,
      «О нас / история бренда», «СТРАНИЦА БЛОГА» even when empty, then
      categories, products and added pages; service and legal pages and `#`
      parts left out; an address counts as published when it is an absolute
      http(s) URL outside `tilda.cc`) with «Открыть Платформу →» (Gate 0), «API
      Вебмастера · SEO Tilda», «История и сохранённые пользовательские отметки:»
      with the saved mark (`{}` without one). 2.1 shows «Данные появятся после
      проверки…» and «Sitemap · официальный источник».
    - Panel «Подключение Яндекс Вебмастера» now reads the passport grant:
      «Яндекс ID · авторизован / требуется повторная авторизация», «Данные сайта
      · доступны / сайт не найден / права не подтверждены»; «Проверить
      Вебмастер» runs `POST …/traffic-readiness/webmaster/audit` (API read and
      crawl), each automatic step's «Проверить» runs `POST …/webmaster/pages`
      (crawl only); the first unfinished step can be opened from this panel,
      away from the block progress; the API error, «API Вебмастера · <время>»
      and «Открыть Яндекс Вебмастер ↗» appear here once; «Управление через
      Паспорт проекта», «Проверить подключение» (passport check).
    - The Step 2.1 report shows confirmed page problems and repair guidance for
      the current observation. The saved check details show inconclusive checks,
      their causes, and URLs whose check never started. If the check expires,
      these details stay visible and are labeled as the previous result. Older
      snapshots show recoverable addresses with an unknown cause and count
      addresses omitted from the saved data.
    - Not ported: the Webmaster OAuth settings («Настройки OAuth-приложения»),
      the Tilda-specific guides of the reports, the legacy `html_uncertain`
      heuristics, the history of earlier marks.

#### Яндекс Вебмастер · автоматические проверки

Legacy `readSetupAudit`, `g2wmSetupApiStatus`, `g2wmSetupSitemapIssue` (API) and
`site-check.cjs` `diagnose` + `discover`, `g2wmDiagnosticResult`,
`g2wmAutomaticStepStatus` (crawl). Pure rules in
`crates/domain/src/webmaster_audit.rs` (tests `webmaster_automatic_checks_*`),
the crawl in `crates/integrations/src/webmaster_pages.rs`, the API read
`webmaster_setup_audit`, stored per project in `webmaster_checks` (`kind` `api`
| `pages`, latest read only).

- **API read** (`/diagnostics` and `/sitemaps?limit=100` of the bound, verified
  host; each part on its own, a failed part is «unavailable»). Account, host and
  verification errors become `host_not_found`, `host_not_verified`,
  `permission_missing`, `authorization_required`, `rate_limit`. A read counts
  only for the current main address and for 24 h.
  - 1.1 / 1.2: connected (1.1 also when only verification is missing) →
    «Готово», but 1.1 without an `https://` main address → «Требует проверки»;
    `host_not_found` / `host_not_verified` / `permission_missing` → «Проблема»;
    other errors leave the user's mark.
  - Sitemap issue: `ERRORS_IN_SITEMAPS` or a file with errors → «errors» (2.2
    «Проблема», 3.4 «Требует проверки»); `NO_SITEMAPS` → «undiscovered» (2.2 /
    3.4 «Требует проверки»).
- **Crawl** (bounded discovery and per-batch budgets of 30 s and 80 requests, 5
  s a hop, only the site's own names; policy `webmaster-pages-v3`): robots.txt
  (404 / 410 = no rules; the `YandexBot` group, else `Yandex`, else `*`; longest
  match wins, `Allow` wins a tie, `*` and `$` supported), the `Sitemap:` files
  it declares or `/sitemap.xml` (at most 8, indexes expanded, only on the site's
  own names; codes `sitemap_unavailable`, `sitemap_blocked`, `xml_unsupported`,
  `xml_format`, `sitemap_namespace`, `xml_limit`, or a transport code), then the
  pages (Passport home, the published Gate 0 pages, Sitemap locations; batches
  of up to 40, three at a time). Exclude the Gate 0 `not_found` URL from the
  page set for steps 2.1 and 3.4, even if it appears in a Sitemap. A 404
  response on any ordinary URL still fails the page check. A single run proceeds
  through all batches and stores the result after each batch. If interrupted,
  the next run reuses completed batches for the same current inputs and matching
  URL order. A partial result cannot mark the page check ready.
  - A page fails on `http_error`, `not_html`, `robots_blocked`, `noindex` (meta
    or `X-Robots-Tag`, also `none`), `canonical_other`, `canonical_multiple`,
    `https_required`; transport codes (`network`, `timeout`, …) and an
    unreadable robots.txt make it «unknown». Technical pages (TECHNICAL fixed
    pages) are not required to be indexable.
  - The Sitemap fails on a failed file or a passing indexable page missing from
    the read files (`url_missing`); it is «partial» while a file could not be
    read.
  - Verdicts: 2.1 = pages, 2.2 = Sitemap, 3.4 = both. Any failure → «Проблема»;
    all passed on a complete run → «Готово»; else «Требует проверки». An
    observation counts for 24 h and only while the main address and the page
    list (`settings`) are unchanged; otherwise the step is «Требует повторной
    проверки».
  - The home page's Metrika IDs (`ym(ID, "init"`, `mc.yandex.ru/watch/ID`)
    appear as a separate HTML result under company Metrika step 1.4 when a
    current crawl result exists. Label this source as an automatic HTML check
    and explain that it does not measure visit delivery. Label the separate
    manual result as user-confirmed; neither source changes the other or the
    data-transfer status; no line appears when Webmaster is not needed and no
    result exists. Full API diagnostics are shown with step 2.1, including
    Sitemap issues; API Sitemap rows appear with step 2.2 without repeating the
    diagnostics list.
- **Step state** (legacy `g2wmStepStatus`): «Не требуется» first; then a crawl
  «Проблема»; else the API state; else the crawl state; else the user's mark
  (1.1 / 1.2 only — 2.1 / 2.2 / 3.4 refuse marks with 422).
- The old shared audit summary is removed from the «Яндекс» group; its existing
  audit action and results are retained in the relevant blocks: API
  status/time/link in «Подключение Яндекс Вебмастера», diagnostics in 2.1,
  Sitemap rows in 2.2, and the current home-page counter result in company
  Metrika step 1.4. No new endpoint or check is introduced.
  - **«Юридическая защита · Компания»** (after «Приём заявок»; legacy
    `company-safety` with `G2L_*`, `crates/domain/src/legal_protection.rs`). A
    checklist of the site's legal duties; documents are not written here. Header
    «Проверено N из M шагов» (+ «· Открыть поле URL политики в Gate 0» when the
    policy is needed and has no URL), «Открыть политику ↗» / «URL политики не
    указан».
    - **«Применимое законодательство»**: chips Россия / Европейский союз /
      Грузия / Другая юрисдикция (tooltip = their laws). Until «Подтвердить»,
      Russia applies («Пока применяется Россия…»); after it every chip change is
      saved and the laws are listed. With Russia: «Уточните условия проекта.
      <first unanswered blocking Gate 0 question>» and «Пользовательское
      соглашение · <Gate 0 label>. Открыть условия использования сайта»; «Не
      требуется по ответам в Платформе Gate 0: …» lists the documents the
      answers drop.
    - Sections (only applicable steps shown): 1 «Применимое законодательство»
      (ready = confirmed choice and no open Gate 0 question); 2 «Защита сайта» —
      HTTPS (ready when the current «Домен и HTTPS» check passed HTTPS; «Не
      проверено»), «Проверьте опубликованную политику» («Требует проверки»
      without the policy URL, else «Готово»), «Проверьте согласия и ссылки рядом
      с формой» — both only when a policy is needed (Gate 0 says personal data
      are processed, or a non-Russian jurisdiction is chosen); 3 «Документы и
      сведения» — policy, consent, company details, offer, user agreement,
      returns, payment, delivery, cookie banner; 4 «Обязанности по закону» —
      Роскомнадзор, localisation, ad marking (Russia), processors (EU), local
      review (other); 5 «Проверка формы» — spam protection («Готово»), test lead
      («Работает» / «Не работает» → «Проблема»).
    - A document's requirements per jurisdiction (law, «Источник ↗», required
      markers) follow legacy `g2LegalRequirements`: Russia drops a document that
      Gate 0 marks not required; delivery and offer use the contract texts
      unless the sale is distance retail; the policy adds «cookie» when the
      banner is required; returns for services only use ст. 32, goods and
      services add it. Its verdict: no URL → «Указать URL в Gate 0»; not https →
      «Исправить URL»; on another domain than the passport website → «Открыть
      страницу и сверить» and confirm by hand; same domain → «Страница ещё не
      проверялась.»; the rules without a chosen place → «Укажите, где
      опубликованы обязательные правила.»; returns for services only (Russia
      alone) → «Право на отказ указано в договоре». «Сведения есть, подтвердить
      вручную» is saved for the current URL (or the contract) and lapses when
      the URL changes.
    - **Проверка страниц** («Проверить страницы» / «Повторить проверку»; legacy
      `g2LegalRun` + `diagnose` with `pageOnly`, `legalTerms`;
      `crates/domain/src/legal_check.rs`,
      `crates/integrations/src/legal_pages.rs`). Targets: the HTTPS URLs of the
      shown documents on the site of the passport website (bare and `www.`
      names), without the fragment, ≤ 40; none (or an unusable website) → 422
      «Нет адресов для проверки: укажите https-адрес сайта в Паспорте и URL
      страниц в Gate 0.». Each page is fetched with the «Домен и HTTPS»
      transport (DNS pinned to a public address, trusted certificate, no
      cookies, `Accept-Encoding: identity`): ≤ 6 redirects staying on the two
      names, HTTPS never downgraded, 80 requests and 30 s in all, 5 s a hop,
      three pages at a time, one check per project at a time (429). Only a 200
      body is read, ≤ 1 MiB, identity encoding, decoded by its `charset` (UTF-8
      by default; anything cut, compressed or undecodable is not read). It
      counts as HTML when the type is `text/html` / `application/xhtml+xml` and
      it has `<html>`, `<head>` or `<body>`. The text is the markup without
      comments and `script`/`style`/`template`/`svg` blocks, tags as spaces,
      `&nbsp;` and `&amp; &quot; &apos; &lt; &gt;` / numeric entities decoded,
      spaces collapsed (`<noscript>` kept). Markers are the fixed legacy
      `LEGAL_TERMS` patterns (case-insensitive; e.g. ИНН = «ИНН» + 10 or 12
      digits not followed by a digit; «ООО/АО/ИП» not inside a Cyrillic word).
      The latest answer per URL is stored (`legal_page_checks`: URL, HTTP
      status, available = 200 over HTTPS, found markers) — never page text.
      Verdict after the hand-confirmation and other-host checks: no stored
      answer, or a 200 that was not readable HTML → «Страница ещё не
      проверялась.» («Проверить страницы»); no answer → «Ответ страницы не
      получен: сеть или время ожидания. Повторите проверку.» («Повторить
      проверку»); not 200/HTTPS → «Страница не открылась (HTTP N)…» («Исправить
      URL в Gate 0»); markers missing → «Найдено N из M. Не найдено: …»
      («Открыть страницу и дополнить документ ↗»); the user agreement with all
      markers → «…найдены признаки правил. Сверьте содержание…» («Открыть
      правила и сверить ↗», still confirmed by hand); otherwise ready, «Страница
      открывается, найдены все обязательные сведения: M.». «Подробнее» shows
      «Адрес: … Проверка: <время>, ответ получен / не получен (HTTP N).», each
      required marker with ✓ / — and «Повторить проверку» for a page on the
      site.
    - **«Страница в GURU: «<card>» в Gate 1»** before «Адрес: URL «…» в
      Платформе Gate 0» (legacy `g2LegalPageCardId`): details → «Контакты»,
      policy → «Политика обработки персональных данных», consent → «Согласие…»,
      offer → «Публичная оферта», returns → «Условия возврата», user agreement →
      its card (or the offer card when the rules sit in the offer), delivery and
      payment → «Доставка / гарантии», cookie → «Cookie-баннер с согласием»; the
      title drops « · Компания». The link opens Gate 1 at `#site-audit-<card>`:
      the audit block and that card open and it scrolls into view (`LazyDetails`
      `anchor`).
    - **«Проверка сайта и документов · ИИ»** panel (before «Все пункты
      проверки»; legacy `g2LegalAiHtml`, `g2LegalWhatHtml`): without an HTTPS
      passport website «Укажите HTTPS-адрес сайта в Паспорте проекта.» with
      «Открыть Паспорт проекта»; the «Что проверяет ИИ» disclosure lists the
      documents and duties of the shown items (`legal_protection::ai_scope`) and
      the note. The «ИИ» run itself is not ported (button disabled).
    - **«Проверьте форму тестовой заявкой»** (legacy `g2wCanConfirm`,
      `g2ServiceBlockVerificationHint`; `testGate` in `legal-view.ts`):
      «Работает» is disabled until every other shown step is ready; the hint
      «Шаг N «…» · <status>. Выполните проверку и нажмите «Готово».» with
      «Открыть шаг N»; without a result «Проверка ещё не выполнена.».
    - Not ported yet: the AI run, the cookie item's Gate 1 plan and audit (it
      stays «Не готово» with «Согласуйте требования к баннеру в Gate 1.»), the
      date of the verification stamp, «Изменить» on this block.
  - **«VK»** (after the «Яндекс» group; legacy `g2VkBlockHtml`,
    `gate2-vk-community.js`, `gate2-vk-ads-v3.js`). Group header «VK», status,
    «N из 26 шагов · N из 2 разделов готово»; sub-headings «Сообщество» and
    «Реклама», each one service of numbered sections. Always shown. Every step
    has the «Как сделать» guide as on live
    (`crates/domain/content/vk/<step>.md`, project values of the live sample
    replaced by the «Данные выбранного проекта» box or neutral text) and
    «Готово» / «Требует проверки» / «Проблема».
    - «Сообщество VK · Компания» («Открыть сервис ↗» vk.ru), 10 steps: 1
      «Подключение сообщества» (1.1 Найти или создать сообщество, 1.2 Права
      администратора), 2 «Базовые настройки» (2.1 Основные данные), 3
      «Оформление и навигация» (2.2 Оформление, 3.1 Меню и ссылки — live
      numbering), 4 «Связь с клиентами» (3.2 Сообщения — may be marked «Не
      требуется»), 5 «Синхронизация товаров» (admin, goods section, source,
      ready).
    - «VK Реклама и пиксель · Компания» (no service link, as on live), 16 steps:
      1 «Подключение рекламного кабинета» (кабинет и ID, права, маршрут), 2
      «Базовые настройки» (реквизиты, оплата), 3 «Пиксель сайта» (seven steps:
      create / reuse / ID / install / publish / visit / install check), 4
      «Проверка установки» (cookie, duplicate, second page), 5 «Итоговая
      сверка».
    - Status as for the other three-way services; the group (`vkGroup` in
      `traffic-view.ts`): both not needed → «Не требуется», any «Проблема», both
      ready (or not needed) → «Готово», anything started → «В работе», else «Не
      начато».
    - **Values** (legacy `record.values`; `crates/domain/src/vk_company.rs`,
      table `vk_company`, `PUT /api/projects/{id}/traffic-readiness/vk`):
      «Название или ID кабинета» (ads 1.1), «ID пикселя / Top.Mail.ru» (ads
      3.1), «Каталог Tilda → VK нужен?» Требует решения / Да / Не требуется with
      «Причина «Не требуется»» and the note above section 5, «Результат проверки
      каталога (необязательно)» (5.4). Saved on blur / change.
    - **What a confirmation is made for** (legacy `g2VkFingerprint`): community
      steps — project name + site; ads 1.1–2.2 — project + cabinet; pixel steps
      and the other ads steps — also site, pixel ID and every product's route;
      catalog steps — the catalog decision and reason (5.4 also the evidence).
      Other values → «Требует повторной проверки».
    - **Order** (legacy `g2VkCanPass`, «Готово» disabled otherwise, 422 from the
      API): 1.2 needs 1.1; 2.1 and 3.2 need 1.1 and 1.2; 2.2 also 2.1; 3.1 also
      the site; ads 1.1 a numeric cabinet ID, 1.2 ← 1.1, 2.1 ← 1.2, 2.2 ← 2.1,
      the route and installation checks ← ads 1.1; catalog 5.1–5.3 need the
      previous catalog step, 1.1 and 1.2 («Сначала отметьте шаг 5.N.», «Сначала
      подтвердите сообщество в шаге 1.1.», «Сначала подтвердите права в шаге
      1.2.»). A confirmation whose prerequisites are gone is «Требует повторной
      проверки». «Не требуется» on 3.2 counts only after 1.1.
    - **Cascades**: catalog «Не требуется» → the four catalog steps «Не
      требуется» with a reason, «Требует проверки» without («Выберите «Да»,
      чтобы отмечать шаги каталога.»); «Готово» on 5.1 or 5.4 without a decision
      sets «Да». Every product leading to a messenger or a native lead form →
      the pixel steps and the installation checks «Не требуется». A saved pixel
      ID without a confirmation → 3.1 «Требует проверки».
    - Not ported yet: the community candidate (URL / ID) and company profile in
      the fingerprints, 1.1 «нет сообщества», VK use from the legacy wizard and
      the ads final verification («Работает» with its own fingerprint).
  - **«Ранее сохранённые разделы · 16 карточек»** (last under the company
    blocks; legacy `g2wLegacyHtml`, relabelled by `g2s4MoveLegacyCards`;
    `apps/web/src/features/traffic/retired-cards.tsx`). A read-only disclosure
    of retired legacy cards; static content, nothing stored. As live 2.3.526
    shows it: summary «Ранее сохранённые разделы» with «16 карточек» (legacy
    counts the cards present before some of them move into «Связанные
    настройки»; the number is kept as live shows it); two section rows
    «Техническая доступность · Компания» «0 из 4 готово» and «Поисковая
    инфраструктура · Компания» «0 из 6 готово», «Не начато» (on live their
    bodies are empty when opened, so they are plain rows here); heading «Ранее
    сохранённые карточки» and the ten retired section headers «1. Платформа
    бренда, где бренд вообще существует · Компания» … «10. Юридическая и
    техническая защита · Компания», each «Не начато», title only (no body, no
    actions). Statuses are always «Не начато»: the legacy card fields behind
    them are not migrated. Product scope: with a product selected live shows no
    archive (every product card moves into its block), so none is rendered; the
    «6 карточек» noted earlier is the state without a selected product, where
    the rewrite shows no product blocks.
  - **Step editor «Изменить»** (legacy `gate2-step-editor.js`;
    `crates/domain/src/traffic_layout.rs`, table `traffic_step_layouts`,
    `PUT /api/projects/{id}/traffic-readiness/services/{service_id}/layout`,
    `PUT …/services/{service_id}/steps/{step_id}/fields/{field_id}`;
    `apps/web/src/features/traffic/step-editor.tsx`). On «Яндекс Бизнес»,
    «Telegram Ads», «Meta Ads», GA4, Search Console, Google Ads and «Приём
    заявок» (the `EDITABLE` services). The header button «Изменить» / «Готово»
    switches the block to edit mode: each step is a row «01» … · circle · what ·
    «Поля: …» / «Без полей» · «Изменить» / «Удалить»; each group ends with «+
    Добавить шаг», an empty group shows «Шагов нет».
    - The form («Изменить шаг» / «Новый шаг»): Что сделать (required: «Укажите,
      что нужно сделать.»), Где нажать, Как проверить, Если не получилось,
      Сверка, «Справка (ссылка)» (http/https only), «Поля шага». A step with
      system fields («CRM из Gate 0», «Адрес сайта из Gate 0») shows «Поля шага
      заданы системой: …» and cannot have its own; otherwise «+ Поле» rows
      Название (empty → «Поле») / Тип (Текст / Число / Ссылка) / «Удалить поле».
      «Отмена» / «Готово»; Escape cancels; one form open on the page at a time.
    - Stored per project and service:
      `{groups[{title, steps}], edits{id: form}, added[], template_ids}`
      (validated: known or added ids only, each once, limits on lengths and
      counts). A saved edit replaces the template title with «Что сделать»;
      changed «Где нажать» / «Как проверить» replace the rich guide but keep its
      links. Template steps newer than the saved layout land in «Дополнительно».
      Empty groups are hidden outside edit mode.
    - «Удалить» of a step with data (a mark, a field value, a system value) asks
      «Удалить шаг «…»? Данные шага будут удалены.»; the toast «Шаг удалён ·
      Отменить» undoes for 6 s (restores the mark and values). Deleting drops
      the step's mark and values on the server.
    - Field values are saved on blur, per step and field (`field_values`);
      values of removed fields are pruned.
  - **«Связанные настройки»** (legacy `g2s4MoveLegacyCards` + `g2RelatedHtml`;
    `crates/domain/src/traffic_related.rs`, `related` in the GET;
    `apps/web/src/features/traffic/related-settings.tsx`): under «Домен и
    HTTPS», the editable services and «Юридическая защита», a closed disclosure
    of the retired legacy cards that moved into the block: title · Компания,
    status, «Заменено блоком «X»», «← Открыть источник в Gate N · <label>». A
    card mirrored from a Gate 0 infrastructure row takes its status from it
    (Работает → Готово, Не требуется, Требует доработки → В работе, Не работает
    / Отсутствует → Проблема); the others are «Не начато» (their legacy fields
    are not migrated).
  - Not yet: «Изменить» on «Домен и HTTPS», «Юридическая защита» and the product
    blocks; «Связанные настройки» of «Яндекс Директ · кабинет» (its UTM card
    depends on Gate 3) and of the product blocks; the company header «N из 20
    блоков готово»; —

### Gate 2 · Product services

Section «Продукт/Услуга» — «Проверка целевого маршрута и заявок для выбранной
позиции.» — with the shared «категория → позиция» picker (`ProductPicker`;
options show the product name alone, as on live). For the chosen product (legacy
`gate2-product-services-step4.js`, `g2wStatus`;
`crates/domain/src/product_traffic.rs`, tables `product_service_steps`,
`product_services`,
`GET/PUT /api/projects/{id}/products/{product_id}/traffic-readiness…`):

- «Готовность выбранного продукта · N из 6 готово»: the six product units
  (Посадочная товара, Яндекс Метрика / Вебмастер / Директ · Продукт, События VK
  Рекламы, Сквозная проверка заявки); each ready service counts.
- **«Посадочная товара · Продукт/Услуга»** — «N из 9 шагов», «Открыть маршрут»
  (the product URL from Gate 0 «Платформа») or «URL не указан». Steps 01–09,
  each a checkbox: «Маршрут» (01 route with the «Куда ведёт трафик» select Сайт
  / Мессенджер / Нативная лид-форма, default Сайт; 02 address; 03 open),
  «Действие клиента» (04 mobile, 05 CTA, 06 action), «Техническая проверка» (07
  indexing, 08 photos, 09 speed — «Подтвердить вручную», «Не проверено», «Данные
  проверки · Не начато», the guides with the product URL; disabled while there
  is no URL, «Страниц для проверки пока нет…»).
- **Ecommerce item ID verification (product Metrika, conversion step):** one
  product may have several exact item IDs in the project's connected counter,
  including textual IDs. A read of Metrika item ID/name dimensions for the
  selected domain and explicit source period shows the observed IDs and names.
  An unsampled inventory with matching report scope is required. The user
  explicitly chooses the IDs that belong to this product; a historical observed
  ID alone does not establish a current SKU association. Save each confirmed ID
  with its counter, source domain, period, observed names and confirmation time.
  Recheck the source when the domain changes. The same ID in a project and
  counter cannot belong to two products. Existing single-ID associations remain
  readable with their original confirmation; an association lacking saved source
  metadata is marked accordingly.
- **«Сквозная проверка заявки · Продукт/Услуга»** — «Действие клиента» (01 open,
  02 action, 03 receive with «Сервис заявок из Gate 0»), «Сверка заявки» (04
  source, 05 compare); «Проверка результата» with the product line, the
  instructions and «Работает» / «Не работает»; the hint «Шаг 1.1 «…» · Требует
  проверки…» for the first step that does not count; «Статус рассчитывается по
  выполненным шагам.».
- **«События VK Рекламы · Продукт/Услуга»** (legacy `product-vk`, wizard unit
  `productVk`) — after the Yandex group; sections «1. Общий пиксель компании»
  (01 «Сверьте пиксель компании» with «ID пикселя компании» from the «VK» group
  or «ID не указан» ↗), «2. Событие продукта» (02 «Выберите целевое событие»
  with the «Событие VK» field, saved on blur; 03 «Настройте передачу события»),
  «3. Контрольное действие» (04 with «Адрес продукта из Gate 0»), «4.
  Подтверждение конверсии» (05). Each step has a heading, the text, «Как
  сделать» and «Справка ↗». Plain marks (no context). «Проверка результата» with
  the VK instructions (cabinet ID, project, site, pixel ID, top.mail.ru), the
  step list, «Tilda: текущий пиксель VK ↗», «Top.Mail: контрольные данные ↗» and
  «Ожидаемый результат: Выполнено событие <событие>…».
  - Status (legacy `g2wStatus` without a checklist): Gate 0 «VK Ads» row or
    every «VK Ads» channel «Не требуется» → «Не требуется»; every step marked
    (02 also needs the event), «Работает» saved for the current event + company
    pixel ID + product URL + route, and the company «VK Реклама и пиксель» ready
    → «Готово»; «Не работает» for the current inputs → «Проблема»; any mark,
    result or event → «В работе». «Работает» is refused (422) until the steps
    count and the company block is ready; a result for other inputs shows
    «Результат относится к другому событию…».
- **Marks and context** (legacy `checklistContext`): a mark is saved with what
  it was made for — landing steps 01–06: route + product URL; technical checks:
  product URL + the audit status (always «не начато» here); the lead test:
  route + URL + receiving system (+ the Metrika goal, empty until ported). A
  mark counts only while that context is current; an old one shows «Отметка
  сделана для другого маршрута…». Validity: steps 02 (landing) and 01 (lead)
  need an https URL, 03 (lead) the receiving system.
- **Status**: landing — every step counts and the URL is https → «Готово»; any
  counting step or a chosen route → «В работе»; else «Не начато». Lead test —
  Gate 0 «CRM» «Не требуется» → «Не требуется»; «Приём заявок» «Проблема», the
  Gate 0 «CRM» row «Не работает» / «Отсутствует», or «Не работает» saved for the
  current context → «Проблема»; complete → «Готово»; any counting step or any
  mark (even stale) → «В работе». «Работает» is accepted only when complete (422
  otherwise); «Не работает» any time; a result for another context shows
  «Результат относится к другому маршруту…».
- **«Яндекс · Продукт/Услуга»** (legacy `gate2-yandex-product.js`;
  `crates/domain/src/product_yandex.rs`, tables `product_yandex`,
  `product_yandex_reviews`,
  `PUT …/traffic-readiness/yandex/{service_id}/steps/{step_id}`,
  `PUT …/traffic-readiness/yandex/values`) — after «Посадочная товара»;
  «Аналитика, поиск и реклама выбранного продукта», «N из M разделов готово · K
  не требуется». Three services: Метрика (counter, goal, conversion), Вебмастер
  (indexing), Директ (readiness, «Параметры URL ↗»). Each step: «Как сделать»
  («Где нажать / Как проверить», «Сверка», «Официальная справка Яндекса ↗»), its
  source lines (URL продукта · Платформа Gate 0, ID счётчика · компания,
  «Основное действие продукта · сохранённое поле», «Существующая цель компании»,
  «Тест заявки · сквозная проверка», «Электронная коммерция · компания»,
  «Страница в индексе» Да / Нет with «Когда и что проверялось» (the Вебмастер
  step shows only the selected product: no company status line, issue #15),
  «Кабинет Директа · компания», «Цель · Продукт/Услуга»), «Подтвердить сверку» /
  «Проблема», «Проверено <дата>».
  - Applicable only for route «Сайт»; Вебмастер is «Не требуется» when the
    company «Яндекс Вебмастер» or the Gate 0 «Страницы сайта» / SEO is «Не
    требуется»; Директ needs the company «Яндекс Директ».
  - «Подтвердить сверку» needs the sources (legacy `g2ypPrerequisites`): counter
    — https URL, a numeric counter ID and the company counter check «Найден»;
    Вебмастер — a successful current technical check of the exact Gate 0 product
    URL, independent of the stored «Страница в индексе» field; goal (step 2) —
    the main action and the product goal; Директ — URL, a numeric counter ID and
    the product goal saved in Метрика step 2 (issue #5; the hint names each
    missing one with its link, the Директ fingerprint carries the goal so
    another goal asks for «Повторная сверка»); conversion (issue #9) — the
    product URL, a saved product goal belonging to the currently passport-bound
    counter, and a completed «Сквозная проверка заявки» for this product. No new
    order lookup in Метрика is made; an already verified real order can support
    the lead check. Missing reasons appear in URL → goal → lead-check order and
    link to their respective steps. Company «Электронная коммерция · компания»
    does not gate conversion confirmation. «Проблема» any time.
  - When saving a successful «Сквозная проверка заявки», the operator can
    confirm that the selected Metrika goal was reached in that same test and
    separately confirm the pageview. The evidence records the exact product,
    URL, counter, goal and action together with the existing result. Use it for
    Metrika step 3 and for step 1 only when the corresponding observation was
    confirmed. Changing the binding makes this evidence inapplicable. Historical
    checklist results without this exact evidence do not confirm either step.
  - **Product goal** (issue #4;
    `PUT …/products/{product_id}/traffic-readiness/yandex/goal`, columns
    `product_yandex.goal_id / goal_name / goal_counter`): «Существующая цель
    компании» lists the **active goals of the counter bound in the passport**
    (`GET …/traffic-readiness/metrika/goals`), independent of the company
    «Главная цель» and its «Работает» check. GURU does not judge whether a goal
    fits the product form (neither by name nor by type): the user picks it and
    confirms the match in «Сверка». The name is taken from Metrika; an ID the
    counter does not list → 422, Metrika not «Подключён» → 409. A blocked list
    says why: «Загружаем цели счётчика…» (not loaded yet), Metrika not connected
    → «Открыть паспорт проекта →», a load error → «Повторить», loaded with no
    active goals → «Открыть цели в Метрике ↗» / «Обновить список»; a saved goal
    missing from the list → «Ранее выбранная цель … не найдена…». The goal is
    part of the step 2 and 3 fingerprints (changing it asks for a recheck); step
    3 «Выбранная цель» shows it as «<name> · ID <id>». Step 2 also shows the
    type and reach criteria returned by Metrika for the saved goal on the active
    counter. For missing details, it shows an unavailable state and a link to
    the counter’s goals. The manual match confirmation remains separate.
  - Product Webmaster reuses current full technical evidence for the selected
    URL from the company crawl or the product's own check (24 hours). Otherwise
    `POST …/yandex/webmaster-check` checks only that URL and robots.txt with the
    same page rules. A redirect to a different path or query, noindex, robots
    blocking or a non-HTTPS result cannot confirm readiness. A missing or
    inconclusive result does not pass. The saved product evidence is independent
    of search presence and does not request recrawling.
  - The connected Webmaster card's «Обновить» in the Passport queues one
    deduplicated check for all current product URLs from Gate 0. For the bound
    site, an exact URL in the available search list or a positive monitoring
    result confirms «Да». A negative monitoring result can confirm «Нет» and an
    exclusion reason. The absence of a URL and historical removal events provide
    no current proof. Contradictory or incomplete results keep the previous
    confirmation for that URL, with its source and check time. If there is no
    confirmation, the field shows «Не проверено». The manual note is preserved.
    Before the first refresh, the manual selector also shows a confirmation only
    for the current Gate 0 URL. After a URL change it shows «Не проверено» until
    the new address is confirmed. Editing the note preserves the saved
    confirmation, including its original address and date. The check never adds
    a page to monitoring.
    [Search samples](https://yandex.ru/dev/webmaster/doc/ru/reference/hosts-indexing-insearch-samples)
    ·
    [Important page monitoring](https://yandex.ru/dev/webmaster/doc/ru/reference/host-id-important-urls)
  - `POST …/yandex/webmaster-recrawl` runs only from a product action. Sending
    checks the current Gate 0 URL and robots.txt, then uses the project's bound
    Webmaster host and reuses an existing queued task for that URL. The task ID
    and status belong to the product. Refreshing reads that task without
    changing the product's manual index fields.
  - Product campaign tracking names each unavailable campaign and distinguishes
    another advertiser's registry entry from a campaign missing from the
    Passport's confirmed list. «Найти кампании» recognizes both the verified
    advertiser's login and client ID and still checks Direct access and the
    campaign's advertised site.
  - **Директ «Цель · Продукт/Услуга»** (issue #5; legacy «Цель · компания»): the
    selected product's goal from Метрика step 2 as «<name> · ID <id>», else «Не
    выбрана»; the link opens Метрика step 2 of the same product even with no
    goal. The company «Главная цель» of the passport is never shown here;
    «Кабинет Директа · компания» and «ID счётчика · компания» are unchanged.
    Директ confirmation and fingerprint are unchanged by #5.
  - **Директ «Проверить URL с тестовыми UTM»** (issue #30): uses the saved
    product URL from Gate 0 and checks the final address, HTTP status, and
    retention of the test tags. The check requires HTTP 200 on the same product
    landing and preserved tags. Its last result appears only for the URL it
    checked. This technical result is separate from campaign readiness,
    analytics goals, and attribution.
  - **Why it cannot be confirmed** (`ProductYandexStep.missing`,
    `product_yandex::missing`): the counter step names a missing URL, counter ID
    or counter check «Найден»; the goal step names the empty main action and the
    missing goal; conversion names missing URL, goal, goal/counter mismatch and
    unfinished lead check in that order. Each reason links to its source step.
  - A review stores the fingerprint of its sources; when they change it shows
    «Данные источника изменились…» and the step is «Повторная сверка» (block
    «Требует внимания»). Block status: every step not needed → «Не требуется»;
    any problem → «Проблема»; any recheck → «Требует внимания»; all ready →
    «Готово»; any review → «В работе».
- Not ported yet: the product goal select («Выбранная цель»; the company main
  goal is in «Яндекс Метрика · Компания»), «Электронная коммерция» value, «Ранее
  сохранённые данные Метрики», the technical audit editor behind steps 07–09
  (Meta Robots, images, CWV fields), «Изменить», «Связанные настройки», the Gate
  2 platform line («Платформа: не выбрана; размещение: не указано»), product
  readiness in the picker («0/N готово» counts nothing), «Ранее сохранённые
  разделы».

### Company services

| Service                                                                            | Steps (summary)                                                                                                                                                                                                                                                                            |
| ---------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Домен и HTTPS                                                                      | address, platform (Tilda/Vercel/WordPress), registrar, DNS, opens, HTTPS, redirect — auto-checked by site-check `probe`                                                                                                                                                                    |
| Яндекс Метрика · счётчик                                                           | create, ID, install, check, `_ym_debug=2` test visit                                                                                                                                                                                                                                       |
| Конверсионная цель                                                                 | action, type, name, ID, real test, report                                                                                                                                                                                                                                                  |
| Metrika unified                                                                    | company source register, goals quality audit, goal-type guides 3.1.1–4.2 (order, lead, payment, call, booking, registration, popup lead, add-to-cart, phone click, site search, key section visit, multiple product views, pageview count, visit duration, content analytics, tag manager) |
| Яндекс Вебмастер                                                                   | 1.1 main address, 1.2 rights, 2.1 indexing, 2.2 sitemap, 3.1 search pages, 3.2 priority URLs, 3.3 visibility, 3.4 indexing launch — backed by Webmaster API                                                                                                                                |
| Яндекс Бизнес                                                                      | org card                                                                                                                                                                                                                                                                                   |
| Яндекс Директ · кабинет                                                            | 1.1 main account, 1.2 representatives                                                                                                                                                                                                                                                      |
| VK community, VK Реклама + pixel                                                   | 10 + 16 steps in five sections each (see «VK» above)                                                                                                                                                                                                                                       |
| Telegram Ads, Meta Ads + pixel, GA4, Google Search Console, Google Ads conversions |                                                                                                                                                                                                                                                                                            |
| Приём заявок / CRM                                                                 | system, connect, fields, UTM, test lead, receive, retention                                                                                                                                                                                                                                |
| Юридическая защита                                                                 | checklist per jurisdiction: RU (152-ФЗ, consumer law, 38-ФЗ), EU (GDPR/ePrivacy), GE, other. Checks published legal pages via site-check `legalTerms`; cookie banner via `cookieSignals`                                                                                                   |
| Технический SEO                                                                    | robots, redirects, meta robots, canonical, sitemap, noindex — via site-check `diagnose`                                                                                                                                                                                                    |

### Product services

| Service                                             | Steps                                                                |
| --------------------------------------------------- | -------------------------------------------------------------------- |
| Посадочная (landing)                                | route: site / messenger / lead form; URL, opens, mobile, CTA, action |
| Метрика продукта                                    | inherits company counter                                             |
| Product conversion goal                             | binds to a company goal                                              |
| События VK Рекламы                                  |                                                                      |
| **Сквозная проверка заявки** (end-to-end lead test) | action → received → source/product → analytics match                 |
| Yandex product workflow                             |                                                                      |

### Integrations

Yandex Webmaster OAuth + API (hosts, pages in search, events, diagnostics like
`NO_SITEMAPS`, `DNS_ERROR`, recrawl). Site-check (DNS/TLS/HTTP, sitemap, robots,
cookie signals, legal markers).

### Outputs

Metrika counter/goal register (read by Implementation), readiness statuses
consumed by Implementation's launch checks.

### Content assets to keep

The 16 Metrika guides, 8 Webmaster guides and 2 Direct guides exist as `.md`
files (verbatim user-provided copy) duplicated into `*-copy.js`. **Keep the
`.md` as the single source; load as content in the new app.**

### Market size and boundaries (Gate 1, #244)

Each company and product can store one independently sourced market assessment.
The category, segment/JTBD, geography, inclusive period, unit and
offering/service conditions define the population. TAM and SAM each have an
optional nonnegative range, source/date, method, assumptions and fact/hypothesis
status. Missing values stay unknown. Company market values must describe the
deduplicated population; product rows and search phrases are never aggregated
into market sales. Search frequency remains separate evidence about search
demand, not buyers or orders.

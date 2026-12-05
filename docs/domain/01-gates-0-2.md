# Gates 0–2: Starting point, Analytics, Traffic readiness

Storage ids `gate-0`, `gate-1`, `gate-2`; displayed numbers match. See [00-gates-overview.md](00-gates-overview.md) for shared concepts.

---

## Gate 0 · Точка отсчёта (Starting point)

**Question answered:** what do we sell, to whom, why, with what message, and what does the marketing system look like *today* — so later changes can be compared before/after.

Source of truth for this section: the live legacy render (`renderGateTable` override `legacy/app.js:22634`, card order `app.js:61197`, statuses `guruGate0BlockReadiness` `app.js:61314`, sidebar `now-guide.js:1115`). Earlier docs listed results, diagnostics and the fixation date as Gate 0 blocks; in the current product they live in the **Passport** (see below), not in the gate.

### Project passport («Паспорт проекта») — a page of its own, outside the gates
Opened from the sidebar («Паспорт проекта»); ends with «Открыть стратегию в Gate 0 →».
1. **Компания** (fields save automatically): «Название проекта» (= project name), «Сфера деятельности» (niche), «Сайт», «География», «Краткое описание деятельности» (optional).
2. **Ассортимент**: «Добавить категорию» («Название категории»), «Добавить продукт/услугу» («Название продукта или услуги», «Тип продукта или услуги», «Категория»). Shown grouped by category (collapsible), «Без категории» last when non-empty; a product appears in full under its primary category and as a link «Name ↗» under additional ones. «Редактировать», «Удалить» per entry.
   - Product type (continuum): «Не указан», «Чистый товар», «Товар с сопровождающей услугой», «Гибрид», «Услуга с сопровождающим товаром», «Чистая услуга».
3. Data sources (Вебмастер, Метрика, Вордстат, Директ) — Phase 3.
4. Metrics: «Текущие результаты», «Диагностика точки отсчёта» (company, product), «Контрольная дата фиксации» — later slice.

### Gate page: two sections
**Компания** — «Проект целиком: сведения, цель, платформа, инфраструктура, каналы — без привязки к конкретному продукту.» Collapsible blocks (closed by default), each with a status pill, in this order:

| # | Block (as shown) | Key | Counted |
|---|---|---|---|
| 1 | Базовые сведения · Компания | `basic-info` | yes |
| 2 | Цель проекта и ограничения | `project-goal` | yes |
| 3 | Цель бренда | `brand-purpose` | yes |
| 4 | Сегментация · Компания | `segmentation` | yes |
| 5 | Позиционирование · Компания | `positioning` | yes |
| 6 | УТП · Компания (optional, «Не требуется» when untouched) | `usp` | **no** |
| 7 | Оффер и CTA · Компания | `offer` | yes |
| 8 | Фундамент ключевых слов · Компания | `keyword-foundation` | yes |
| 9 | Текущее состояние маркетинговой системы · Компания (platform, infrastructure, channels) | `marketing-system` | yes |

Above the blocks: a read-only summary «Стратегическая основа · Компания» (built with the strategy slice).

**Продукт/Услуга** — «Один селектор «категория → позиция» ниже управляет всеми блоками этого раздела.»
- «Для какой категории фиксируем данные?» — categories as «Name · X/Y готово», plus «Без категории · X/Y готово» when uncategorised products exist; under it «Продуктов/услуг: N · Заполнено: R · Требуют заполнения: N−R».
- «Для какого продукта фиксируем данные?» — disabled until a category is chosen; options suffixed « · ✓ Заполнен» / « · В работе» / « · Не начато». Changing the category selects its first product. The chosen category and product are saved on the server per user and project (`GET/PUT /projects/{id}/product-selection`, as legacy kept them in the workspace); a saved category or product that was deleted reads as not chosen.
- Filter chips «Все N» / «Заполнены N» / «Не заполнены N» over the chosen category's products («Заполнены» = product block ready).
- Gate 0 only **selects** products; the catalog is edited in the Passport (and later in the platform tree).
- One counted block: **Продукт, сегмент и задача клиента · Продукт/Услуга** (`product`) for the selected product — JTBD ≤4, segments (picked from company segments), positioning 1, USP 1, offers ≤3 (rational / irrational / social + unified offer + CTA primary/secondary/alternative), keyword foundation, product description. Values inherit project → category → product with `draft | needs_confirmation | confirmed`.
- Between the selector and the product block, for the selected product (legacy `guruV194ProductSelectHtml`, in this order): **Бизнес-цель · Продукт/Услуга** and **Стратегическая основа · Продукт/Услуга**. Neither is counted.

### Бизнес-цель · Продукт/Услуга (not counted)
Legacy `g5DirectGoalEditor` (`gate5-optimization.js`, the last-loaded definition). One business goal per product; Forecasting and Evaluation read it later («Gate 0 → Бизнес-цель продукта»). Header «Бизнес-цель · Продукт/Услуга» with a save note: «Автосохранение» (nothing saved), «Сохраняется…», «Сохранено» (the plan is valid), «Черновик сохранён» (saved but not valid), «Не удалось сохранить». Every edit is saved, valid or not (`crates/domain/src/product_goal.rs`, `GET/PUT /projects/{id}/products/{product_id}/goal`, `If-Match`, 0 = none yet).
- **Fields:** «Показатель» («Выберите показатель», «Заявки», «Продажи», «Выручка», «Прибыль», «Окупаемость»); «Период оценки» («По 7 дней» = `weekly`, «По датам» = `range`; default `range`); the target, labelled «Минимум заявок / продаж / выручки / прибыли» + « в неделю» (weekly) or « за период» (+ «, ₽» for money), «Окупаемость за период, %» for ROI, «Целевое значение» without a metric; «План продаж за весь период, ед.» (hidden without a metric and for «Продажи»; hint «Сколько изделий или оказаний услуги запланировано за весь период. Нужно для юнит-экономики, не заменяет целевой показатель.»); «Условия цели» (placeholder «Какой результат засчитывается», ≤ 2000); «Начало периода»; «Конец периода» (range) or «Длительность, недель» (weekly); «Бюджет на весь период, ₽» («Не задан»); «Допустимая стоимость результата, ₽» («Не задана»).
- **Per-metric details:** the target, «Условия цели» and «Допустимая стоимость результата» are kept per metric (switching the metric shows that metric's values; a weekly and a period target are kept apart). Values typed before any metric is chosen move to the first metric chosen.
- **Kinds:** «Заявки», «Продажи» = count; «Выручка», «Прибыль» = money; «Окупаемость» = rate (always a period target, may be negative).
- **Plan** («План на период»): weekly target applies to count and money in `weekly` mode. End = start + 7·weeks − 1 days (weekly) or the entered end. Target total = target × weeks (weekly target) or the target. Errors: target «Введите целое число от 1.» (count: integer ≥ 1) / «Укажите число с точностью до двух знаков.» (money < 0); end «Укажите дату не раньше начала периода.»; weeks «Укажите целое число недель, которое помещается в период расчёта.»; budget, allowed cost «Укажите сумму от 0 ₽ с точностью до копеек.»; planned sales «Введите целое число от 1.». Missing, in order: «показатель», «целевое значение», «начало периода», «длительность» (weekly) / «конец периода». Valid = nothing missing and no error.
  - With a plan: the total («40 заявок», «150 000 ₽», «12 %»), «dd.mm.yyyy – dd.mm.yyyy · минимум каждые 7 дней» or « · цель за весь период»; weekly target: «Цели по неделям» rows «from – to · ≥ value» (more than 4 weeks: the first two, «…», the last). Without: «Пока без плана» and «Заполните: …» (or the weeks error).
  - Count metrics only: «Средняя стоимость заявки / продажи, чтобы уложиться в бюджет» = «до» ⌊budget·100 / total⌋ / 100 ₽ («Нужен план на период» / «Укажите бюджет на весь период»); «Экономический предел · Gate 1» — the unit-economics limit, not built yet: «Нужен лимит заявки / продажи с подтверждённым источником в юнит-экономике». When the allowed cost × total exceeds the budget: «При средней цене X на выполнение плана потребуется Y.»
  - Footer «Достижимость цели оценивается в Gate 5.»
- Not ported: legacy's chooser between several migrated goals of one product (we keep one per product).

### Стратегическая основа · Продукт/Услуга (read-only, not counted)
Legacy `guruStrategicFoundationHtmlV237`. Header «Стратегическая основа · Продукт/Услуга» with the product name; a preview of the filled values among «Основная задача клиента (JTBD)» (the first JTBD sentence), «Сегмент ЦА» (the first chosen segment's unified wording), and «Оффер» (the first offer's unified wording) or, without one, «УТП»; «Показать подробности» / «Свернуть подробности» around nine numbered steps (`GET /projects/{id}/products/{product_id}/foundation`):
1. «JTBD» — a card per JTBD with a filled sentence, the first «№1 · Основной JTBD», others «№N · Дополнительный JTBD», with «N финальных» (final keywords from Gate 1 — not built yet, so 0) and «→ Открыть JTBD в источнике». No JTBD → «Выберите основной JTBD». No final keywords → «Финальные ключевые слова не сформированы».
2. «Сегмент ЦА» — a row per chosen company segment with a unified wording («Сегмент ЦА», or «Сегмент ЦА N» when several), the company segment's name above (else «Основной сегмент» / «Дополнительный сегмент N»), extras «Кто» (demographics) and «Потребность» (need/response), and «Другие характеристики» with «География», «Ценности» (psychographics), «Поведение»; → «Gate 0 · ЦА компании». None → one empty «Сегмент ЦА».
3. «Поисковый интент» — the product page's intent from «Платформа» (hand-chosen, else detected) without the «+N»; extra «Дополнительно» = secondary intents joined by « · »; complete at confidence ≥ 60; → «Gate 0 · Платформа».
4. «УТП» — the product's own unified USP.
5. «Оффер + CTA» — the first product offer's unified wording with its filled CTAs («Основной CTA», «Вторичный CTA», «Альтернативный CTA»); complete = wording + primary CTA; empty → «Оффер не заполнен в источнике».
6. «Название продукта/услуги» — the catalog name; → «Паспорт проекта · Ассортимент».
7. «Утверждённое описание» — the approved description; complete when its status is «Готово».
8. «Посадочная страница» — the product page URL from «Платформа»; → «Gate 1–2» in legacy, here → «Gate 0 · Платформа».
9. «Позиционирование» — own unified wording, else the company's; the source says «Продукт/Услуга» or «Весь проект».

Empty values read «Не заполнено в источнике». Row status: complete → «Готово», anything entered → «В работе», else «Не начато». Each «→ …» opens and scrolls to the source block.

### Стратегическая основа · Компания (read-only, not counted)
At the top of the company section (legacy `guruStrategicFoundationCompanyHtmlV310`; the same panel opens Gate 1). Header «Стратегическая основа · Компания» with a status pill, a preview of the filled values among «Цель проекта» (primary goal), «Сегмент» (primary segment's unified wording), «Позиционирование», «УТП», and «Показать подробности» / «Свернуть подробности» around seven numbered steps (`crates/domain/src/foundation.rs`, `GET /projects/{id}/company-foundation`):
1. «Цель бренда · Компания» — row «Цель бренда» (unified wording), → «Gate 0 · Цель бренда».
2. «Цели проекта · Компания» — a row per active goal, primary first («Основная цель», «Дополнительная цель N»), with «Основной показатель», «Целевое значение», «Срок», «Допустимый бюджет, ₽», «Допустимая стоимость результата, ₽» («Не заполнено»); without goals one empty «Основная цель». → «Открыть цель в Gate 0».
3. «Сегменты · Компания» — a row per active segment, primary first («Основной сегмент», «Дополнительный сегмент N»), value = unified wording, → «Открыть сегмент в Gate 0»; none → an empty «Основной сегмент» → «Gate 0 · Сегментация · Компания».
4. «Позиционирование · Компания» — row «Позиционирование».
5. (no heading) row «УТП · Компания»; untouched → «Необязательно».
6. «Оффер и CTA · Компания» — a row «Единый оффер» per offer (primary segment's first, then other active segments', then unlinked; by creation) with the segment label above (name, else «Основной сегмент» / «Дополнительный сегмент N»; «Сегмент архивирован»; «Сегмент не выбран») and «Основной / Вторичный / Альтернативный CTA»; empty wording → «Оффер не заполнен в источнике». None → empty «Оффер 1».
7. «Фундамент ключевых слов · Компания» — a collapsible «Подтверждённые фразы» / «Подтверждённых фраз пока нет» with «N ключевых слов» (1 ключевое слово, 2–4 ключевых слова), → the block.

Empty values read «Не заполнено в источнике». Row status: complete → «Готово» (brand purpose / positioning: unified filled; goal: all six fields; segment: all seven; offer: the offer block's completeness), anything entered → «В работе», else «Не начато». Each «→ …» opens the block and scrolls to it. Panel status: ready when there is an active segment and an offer with a wording and a primary CTA linked to an active segment; otherwise in progress when brand purpose, segmentation, positioning, offers or the goal has started or any company keyword phrase exists (USP excluded); else not started.

### Цель проекта и ограничения (`project-goal`)
Company-wide; the single source of the project goal used later by Forecasting (gate-8).
- **Goals:** up to **3 active** goals, exactly one of them «Основная цель» while any is active; the others «Дополнительная цель 1/2» (primary first, then creation order). Each goal has:

| Field | Label | Type | Hint |
|---|---|---|---|
| `description` | Какой результат нужно получить | text ≤ 2000 | Определите критерий зачёта результата (например, заявка с действующим контактом) и дату начала периода. |
| `metric` | Основной показатель | one of Заявки `leads`, Продажи `sales`, Выручка `revenue`, Прибыль после рекламы `profit`, CPL `cpl`, CPA `cpa`, Окупаемость рекламы `roi` | Выберите один итоговый показатель… |
| `target_value` | Целевое значение | number ≥ 0, ≤ 2 decimals | Цель за весь период в единицах показателя. |
| `deadline` | Срок | date | Последний день периода; начальную дату укажите в описании. |
| `budget` | Допустимый бюджет, ₽ | money | Максимальный рекламный расход за тот же период. |
| `allowed_cost` | Допустимая стоимость результата, ₽ | money | Максимум за один засчитанный результат. |

- Actions: «+ Добавить цель» (disabled as «Максимум 3 активные цели»; a new goal is primary only when no goal is active), «Сделать основной», «Архивировать» (archiving the primary makes the oldest remaining active goal primary), «Архив целей · N» with «Восстановить» (only while fewer than 3 are active; restored goal is primary only when none is active). Archived goals without a description show «Цель без формулировки».
- A project with no goals at all shows one empty «Основная цель»; it is created on the first saved field.
- Fields save automatically; each goal is versioned (`If-Match`).
- Note under the block: only the primary goal drives Forecasting KPIs; additional goals change neither forecast nor budget.
- **Экономические параметры компании** (collapsible): «Средний чек», «Целевой CPA» — money, project-level, versioned separately.
- **Status:** no active goal has any field filled → «Не начато»; all 6 fields of the primary goal filled → «Готово»; otherwise «В работе». Economics do not affect the status.

### Цель бренда (`brand-purpose`)
Company-wide («Весь проект»). Lead: «Опишите практическую пользу бренда и более высокий смысл, затем вручную соберите из них единую формулировку цели бренда.»

| Field | Label | Hint | Placeholder |
|---|---|---|---|
| `functional` | Функциональная цель | Какую практическую пользу бренд создаёт для клиентов и общества. | Например: помогать выбирать долговечные вещи с понятным происхождением |
| `higher` | Высшая цель | Какое позитивное изменение бренд стремится поддерживать в долгосрочной перспективе. | Например: сделать осознанное потребление естественной частью повседневной жизни |
| `unified` | Единая формулировка цели бренда | Самостоятельная формулировка — функциональная и высшая цели автоматически не склеиваются. | Сформулируйте цель бренда одним предложением |

- Text, trimmed, ≤ 2000 chars each; the unified text is written by hand, never glued from the other two.
- Saved automatically, versioned (`If-Match`, 0 = never saved).
- **Status:** none filled → «Не начато»; all three → «Готово»; otherwise «В работе».

### Сегментация · Компания (`segmentation`)
Lead: «Зафиксируйте основной сегмент компании и при необходимости до четырёх дополнительных. Активные сегменты доступны продуктовым блокам через область «Весь проект».»
Header «Сегменты компании» · «N из 5 активных · один основной сегмент.»; filter chips «Все» + one per segment (view only, not saved; clicking a segment from «Все» shows only it, further clicks add/remove, never empty).

Each segment, titled by its name or «Основной сегмент» / «Дополнительный сегмент N», badge «Основной»/«Дополнительный»:

| Field | Label | Hint | Placeholder |
|---|---|---|---|
| `name` | Название сегмента | Короткое понятное название. | Частные покупатели (primary) / Корпоративные клиенты |
| `geography` | География | Где находится клиент. | Например: Москва и Московская область |
| `demographics` | Демография / характеристики компании | Кто этот клиент. | Например: женщины 25–40 лет / владельцы малого бизнеса |
| `psychographics` | Психография | Какие у него ценности, установки, интересы и образ жизни. | Например: ценит индивидуальность и осознанное потребление |
| `behavior` | Поведение | Как он выбирает, покупает и использует продукт. | Например: изучает отзывы и сравнивает предложения |
| `need_response` | Потребность / реакция | Что для него важно и на какое предложение он реагирует. | Например: реагирует на персонализацию и понятные сроки |
| `unified` | Единая формулировка сегмента | Самостоятельная формулировка — пять полей выше автоматически не склеиваются. | Сформулируйте целевой сегмент одним предложением |

Below the name: «Портрет ЦА: не связан с этим сегментом. Мотивы и сомнения хранятся в портрете Gate 1.», or «Открыть связанный портрет» when a Gate 1 portrait is linked (see «Целевая аудитория · Компания»).

- Name ≤ 200 chars, other fields ≤ 2000; trimmed. Names are unique among **active** segments of the project (case-insensitive, whitespace collapsed): «Название сегмента уже используется в этом проекте.»
- Up to **5 active** segments: «+ Добавить сегмент» / «Максимум 5 активных сегментов». A new segment is primary only when none is active. «Сделать основным».
- «Удалить» archives after confirmation «Удалить сегмент «X»? Он исчезнет из продуктов и связанных разделов. Запись сохранится для восстановления.» Archiving the primary makes the oldest active segment primary (legacy left the project without a primary; the rewrite keeps exactly one while any is active).
- «Архив сегментов · N»: unified text or «Сегмент без формулировки»; «Восстановить» only below 5 active and when no active segment has the same name («Название уже занято активным сегментом»). Restored segment is primary only when none is active.
- With no segments the block shows only «+ Добавить сегмент». Fields save automatically; each segment is versioned.
- **Status:** no active segment, or none has any field → «Не начато»; every active segment has all 7 fields → «Готово»; otherwise «В работе».

### Позиционирование · Компания (`positioning`)
Company-wide («Весь проект»). Lead: «Зафиксируйте позиционирование один раз для всего проекта. Эти же данные доступны в продуктовом входе при выборе области «Весь проект».»

| Field | Label | Hint | Placeholder |
|---|---|---|---|
| `category` | Категория | С чем клиент сравнивает компанию. | Например: авторская одежда и подарки |
| `key_difference` | Ключевое отличие | Чем компания отличается от конкурентов или альтернатив. | Например: превращаем винтажные материалы в уникальные вещи |
| `basis` | Основание | Какой факт подтверждает это отличие. | Например: каждую вещь создаёт мастер вручную |
| `unified` | Единая формулировка позиционирования | Одно короткое предложение, синтез трёх полей выше. Ориентир: 10–15 слов. | Сформулируйте позиционирование одним коротким предложением |

- Text, trimmed, ≤ 2000 chars each. Saved automatically, versioned (`If-Match`, 0 = never saved).
- «Ключевое отличие» is reused later by competitor comparison (Gate 1).
- **Status:** none filled → «Не начато»; all four → «Готово»; otherwise «В работе».

### УТП · Компания (`usp`)
Company-wide, optional (small «Необязательно» on top). Not counted in gate progress.

| Field | Label | Hint | Placeholder |
|---|---|---|---|
| `client_gets` | Что получает клиент | Какой продукт, возможность или конкретное преимущество он получает. | Например: уникальную вещь, созданную вручную |
| `client_change` | Что меняется для клиента | Что становится лучше, проще, выгоднее, безопаснее или значимее после покупки. | Например: может выразить свою индивидуальность без массового дизайна |
| `uniqueness` | Уникальность | Чем эта выгода отличается от предложений конкурентов или альтернатив. | Например: каждая вещь существует в единственном экземпляре |
| `strength` | Сила предложения | Почему эта выгода достаточно важна, чтобы повлиять на выбор клиента. | Например: позволяет подарить вещь с личной историей |
| `unified` | Единая формулировка УТП | Одно предложение, синтез 4 полей выше. Ориентир: 8-15 слов, ~50-100 символов. | Сформулируйте УТП одним предложением |

Under the unified label an example: «Пример (Domino's, доставка пиццы, 1979): «Пицца за 30 минут — или бесплатно». (Позже отменили из-за аварий курьеров — обещание должно быть реально выполнимым.)»

- Text, trimmed, ≤ 2000 chars each. Autosaved, versioned (`If-Match`, 0 = no current УТП).
- At most one current УТП per project. «Удалить УТП» (shown when any field is filled; confirm «Убрать УТП из действующей стратегии компании?») moves it to history and leaves an empty form. History is shown read-only under «Сохранённые варианты УТП» as the unified line and the parts joined by « · », newest first.
- **Status:** nothing filled → «Не требуется» (legacy label «Необязательно»); unified filled → «Готово»; otherwise «В работе».
- Legacy's «Требуется сверка» / «Подтвердить УТП» only reconcile imported legacy copies; with no import (ADR 0002) they do not apply.

### Оффер и CTA · Компания (`offer`)
Lead: «Сформулируйте предложение, укажите основной CTA и свяжите оффер с сегментом. До пяти активных офферов.» Header «Офферы компании», «N из 5 активных».

- Up to **5** offers per project, in creation order. «+ Добавить оффер» (disabled «Максимум 5 активных офферов» at 5). Legacy has no delete and no user archive (its archive only held migrated overflow), so neither exists here.
- Each offer is a collapsible «Оффер N» (the first open by default) with «Для сегмента:» — a select of the **active** company segments (primary first, named like in «Сегментация», placeholder «Выберите сегмент»). If the linked segment was deleted, the offer shows «Сегмент недоступен» and the placeholder becomes «Выберите другой активный сегмент»; the link is kept until changed. Only an active segment (or the current link) can be chosen.
- Three lenses (label / hint / placeholder):
  - `rational` Рациональное / «Что объективно получает клиент: выгода, цена, качество, скорость, удобство, гарантия, экономия, функциональность.» / «Например: бесплатная доставка и гарантия на 12 месяцев»
  - `irrational` Иррациональное / «Какой внутренний мотив затрагивается: желание, страх, статус, безопасность, контроль, признание, принадлежность, самовыражение и т. д.» / «Например: уверенность, что подарок действительно запомнится»
  - `social` Социальное / «Какой социальный фактор усиливает выбор: мнение группы, авторитет, экспертность, репутация, социальная норма, статусная среда, подтверждение другими.» / «Например: выбор подтверждён отзывами покупателей»
- `unified` «Единый оффер компании» / «Одно предложение, синтез трёх линз выше. Ориентир: 12-20 слов, ~80-140 символов.» / example «Пример (Sears, розничная торговля по каталогу, XIX век): «Удовлетворение гарантировано — или вернём деньги».» / placeholder «Сформулируйте единый оффер одним предложением».
- CTA levels (single-line, ≤ 200 chars; placeholder = example; a «Превью» button shows the value or the example):
  - `cta_primary` Основной CTA / «Главное действие к целевому результату. Пример: Купить.» / «Купить»
  - `cta_secondary` Вторичный CTA / «Более лёгкий шаг для клиента, который ещё не готов к основному действию. Пример: Узнать подробнее.» / «Узнать подробнее»
  - `cta_alternative` Альтернативный CTA / «Другой путь продолжить взаимодействие. Пример: Связаться.» / «Связаться»
- Texts trimmed, ≤ 2000 chars. Autosaved, versioned per offer (`If-Match`).
- **Versions:** each save that changes the unified offer or a CTA appends a version (field, new value, time; offer versions also keep the three lenses at that moment). They are shown later in Gate 1 («История оффера»); Gate 0 only records them.
- **Status:** no offers, or nothing filled in any (segment, lenses, unified, CTAs) → «Не начато»; every offer has all three lenses, the unified offer, the primary CTA and an **active** segment → «Готово»; otherwise «В работе».

### Фундамент ключевых слов · Компания (`keyword-foundation`)
Lead: «Соберите кандидатов из четырёх единых формулировок стратегии компании. Подтвердите только те фразы, которые должны стать источником компанийной таблицы спроса в Gate 1.» Head «Весь проект», then «Фундамент ключевых слов · Компания» with «Кандидаты из единых формулировок сегментации, позиционирования, цели бренда и оффера компании. Только 2–4 слова; в Gate 1 попадают только подтверждённые фразы.» Summary «N предложено · M подтверждено» (non-empty phrases only).

A list of phrases, in the order they were added. Each phrase has a **source** (`manual` «Вручную», `generated` «Сгенерировано», `imported` «Импортировано») and a **status** (`draft` «Черновик», `confirmed` «Подтверждено»). Phrases are ≤ 200 chars, trimmed; empty rows are allowed while typing and are not counted.

- **«Сгенерировать кандидатов»** (disabled, with «Сначала заполните хотя бы одну единую формулировку стратегии компании.», when every source is empty). Sources, in this order: the unified line of every active segment, of positioning, of brand purpose and of every offer.
  - Tokens: lower-case, `ё`→`е`, words of letters/digits (inner hyphens or dashes kept), dropping one-letter non-numbers and the stop words (prepositions, pronouns, auxiliaries and «клиент», «клиента», «клиенты», «хочет», «хотят», «нужно», «становится», «получить», «получает», «благодаря»; full list in `crates/domain/src/keyword.rs`).
  - Candidates: every run of 2–4 consecutive tokens of each text, minus phrases already in the list (normalised: lower-case, `ё`→`е`, punctuation → space). Ranked by: number of distinct sources containing it (desc), occurrences (desc), closeness of length to 3 words, first appearance.
  - Selection, at most **15** per run: first up to `min(2, ⌊15 / k⌋)` rounds where each of the `k` sources that has a text of ≥ 2 tokens takes its best unselected candidate, then the rest by rank.
  - New phrases are `generated` / `draft` and remember the strategy fingerprint (FNV-1a of the four sources' texts). A generated draft whose fingerprint differs from the current one shows «Стратегия изменилась с момента генерации». After a run: «Последний запуск: добавлено N».
- **«+ Добавить вручную»** adds an empty `manual` / `confirmed` row and focuses it. Rows are edited in place (placeholder «Введите ключевую фразу»), autosaved on blur.
- **«✓ Подтвердить»** on a draft; **×** removes a phrase.
- **«Экспорт CSV»**: `keyword-foundation-company-<project-slug>.csv` with columns `phrase,source,status` (non-empty phrases).
- **«Импорт CSV»**: our format (`phrase,source,status` header keeps source and status) or any table whose first column holds phrases (an optional header «phrase», «keyword», «keywords», «query», «фраза», «запрос», «ключевая фраза», «ключевое слово»; rows from «Итого» on are ignored) → `imported` / `draft`. Delimiter `,` `;` or tab, detected from the first line. Empty rows and in-file duplicates are dropped. Then a dialog «как применить N фраз?»: «Добавить к существующим» (case-insensitive duplicates skipped) or «Заменить полностью» (asks «Заменить удалит N уже подтверждённых слов — продолжить?» when there are confirmed phrases).
  - Legacy also reads XLS/XLSX and keeps Wordstat metric columns for the Gate 1 demand table; that arrives with Gate 1.
- **Status:** no non-empty phrase → «Не начато»; all non-empty phrases confirmed → «Готово»; otherwise «В работе».

### Текущее состояние маркетинговой системы · Компания (`marketing-system`)
Three sections: «Платформа», «Инфраструктура», «Каналы».

**«Платформа»** — «Основной сайт и ассортимент задаются в Паспорте. Здесь настраиваются конкретные страницы и их назначение.» Every page has a URL field (placeholder «Вставьте ссылку», any text ≤ 2000, trimmed). An emptied URL is kept as «cleared» (no fallback).
- **«Из названия»** (shown while the URL is empty and the name gives a slug; not for the home page): slug = lower-case name, Cyrillic transliterated (`а→a … ё→yo, ж→zh, х→kh, ц→c, ч→ch, ш→sh, щ→shch, ъ/ь→"", ы→y, э→eh, ю→yu, я→ya`), anything else but `a-z0-9` → `-`, collapsed and trimmed. Address `<origin of the passport website>/<slug>` (or `/<slug>` without a valid http(s) site), with `-2`, `-3`… while another page already has the same origin + path (trailing `/` ignored).
- «Фундаментальные страницы»: «Главная страница» (its URL is the passport website, a link to the passport, «Указать сайт в Паспорте» when empty) and «Контакты».
- «Коммерческие страницы» (Страница / Тип / Что это / URL): the catalog hub («Каталог (Хаб)», name editable), then every passport category followed by its positions (a position appears under each of its categories; «Что это» = its continuum), then «Без категории» positions. Names link to the passport; the catalog itself is edited there (legacy drag-and-drop and the position picker stay in the passport). Then hand-added pages: name, type «Категория» / «Товар» (with its category) / «Лендинг» / «Другая», URL, ×; category and position pages come before «Дополнительные страницы».
- «Юридически обязательные страницы»: a disclosure «Требуется: N · Нужно уточнить: M · Обязательные URL: d из p» / «Условия проекта заполнены: x из y» with «Условия проекта для проверки по законодательству России. Ответы используются в Gate 1 и Gate 2.» and the questions («Уточнить» = unanswered):
  - Персональные данные: «Сайт обрабатывает персональные данные?» (Да/Нет); if yes «Каково основание обработки?» (согласие / только договор / иное); if consent «Инструментам аналитики или рекламы нужно согласие?».
  - Бизнес-модель: «Кто покупает товары или услуги?» (B2C / B2B / B2C и B2B / Продаж нет).
  - Тип реализации (when there are sales): «Что реализует компания?» (товары с доставкой / без доставки / услуги / товары с доставкой и услуги / товары без доставки и услуги); for B2C with goods «Физлица могут купить товар дистанционно?»; unless that is a distance sale, «Как покупатель знакомится с условиями договора?» (публичная оферта / индивидуальный договор).
  - Использование сайта: «Как пользователи используют сайт?» (9 modes → rules not required / recommended / required / unknown; never blocking); when rules are recommended or required «Где опубликованы или будут опубликованы правила?» (в оферте / отдельная страница; blocking only when required).
  - Rows (Страница или элемент / URL страницы или раздела), each with its decision label and «Когда требуется» (legal explanation + «Источник» link): «Контакты и сведения о продавце» (B2C; URL falls back to Контакты), «Политика обработки персональных данных» (personal data), «Согласие на обработку персональных данных» (basis = consent), «Cookie-баннер с согласием» (consent and tracking consent; no URL, «Проверяется в аудите сайта»), «Публичная оферта» (distance retail or a public offer; not for no sales or an individual contract outside B2C goods), «Пользовательское соглашение» (by site mode; in the offer → «Используется адрес оферты»), «Условия возврата» (B2C services, or goods sold at a distance; services-only returns need no URL), «Доставка / гарантии» (goods with delivery), «Оплата» (B2C; URL falls back to Доставка). Rows that are not needed are dimmed. Full rules: `crates/domain/src/platform.rs`.
  - Note: «Политика должна быть доступна публично. Для остальных сведений укажите адрес страницы, где они размещены. Согласие оформляется отдельно от других подтверждений.»
- «Страницы, усиливающие конверсию»: «О нас / история бренда», «СТРАНИЦА БЛОГА», then hand-added pages (name, URL, «Добавлено вручную», ×).
- «Служебные страницы»: «Страница 404», «Страница «Спасибо»».
- Every platform table has «Интент» and «Источник» columns. «Источник» is a «Карточка аудита» link to Gate 1 (cookie banner: «Баннер» in the intent column; service pages: no source; hand-added conversion pages: «Добавлено вручную»).

#### «Интент» (search intent of a platform page)
- Keys: `fixed:<key>` (home, contacts, catalog, about, blog, not_found, thank_you, legal page keys), `category:<id>`, `product:<id>`, `custom:<id>`. Manual choices live in `platform.intents` (primary + up to 2 secondary); unknown keys → 422.
- Detection (`intent::detect`): 404 → «—»; home → navigational + commercial 88; contacts (or name with контакт/адрес/телефон) → navigational + transactional 85; about → navigational + informational 82; delivery → informational + transactional 78; legal pages → informational 76; blog → informational 85; hub/category → commercial + transactional 82; «цены» → commercial + transactional 83; product → transactional + commercial 82; landing → 64 (45 for «лендинг»/«без названия»); anything else 45.
- Label: primary name, «+N» for secondaries; confidence < 60 or no primary → «Требует проверки». Confidence: ≥ 80 «Высокая», ≥ 60 «Средняя», else «Требует проверки». Manual choice → 100, «Поисковое намерение выбрано вручную.»
- Popover: per intent its description and three example queries built from the page name; «Почему так определено»; «Изменить» (saved on choice); «Вернуть автоопределение» for manual ones.


Row status (shared options): «Выбрать» (empty), «Работает» `works`, «Требует улучшения» `needs_improvement`, «Не работает» `broken`, «Отсутствует» `missing`, «Не требуется» `not_needed`. «Не работает» and «Отсутствует» highlight the row.

- **«Инфраструктура · Компания»** — «Подключены ли аналитика, настроены ли цели, есть ли CRM, размечены ли ссылки.» Default rows (group → name, hint):
  - Аналитика: Яндекс Метрика («счётчик установлен, цели настроены, вебвизор включён»), Google Analytics 4 («счётчик установлен, конверсии настроены»).
  - Лиды и коммуникации: CRM («подключена, воронка настроена, лиды фиксируются»), UTM-разметка («шаблон UTM зафиксирован, все ссылки размечены»), Коллтрекинг («номера подменяются, звонки фиксируются в аналитике»), Уведомления о заявках («Email / Telegram уведомления приходят мгновенно»).
  - SEO-инфраструктура: Яндекс Вебмастер («сайт подтверждён, sitemap отправлен, ошибки проверены»), Google Search Console («сайт подтверждён, sitemap отправлен, индексация проверена»).
  - Рекламные кабинеты: Яндекс Директ («аккаунт создан, доступы выданы, счёт пополнен»), Google Ads («аккаунт создан, доступы выданы»), VK Ads / Meta Ads («аккаунт создан, пиксель установлен»), Telegram Ads («аккаунт создан, пополнен»).
  - «+ Добавить инструмент» asks «Название элемента:» and appends a custom row (name ≤ 200) after the defaults; only custom rows have ×.
- **«Каналы · Компания»** — «Что сейчас запущено — Яндекс Директ, VK, SEO, SMM, геосервисы.» Default rows (group = channel → platform, type, materials): Платная реклама (Яндекс Директ Поиск / РСЯ / Мастер кампаний, Google Ads Search / Display, VK Ads Таргет, Meta Ads Feed / Reels, Telegram Ads Посевы / Ads), Органика (SEO Страницы сайта), Геосервисы (Яндекс Карты, Google Business Profile — Карточка организации), SMM (VK, Telegram, Instagram, YouTube); materials as in legacy (`crates/domain/src/marketing.rs`). Default rows: status only.
  - «+ Добавить канал» appends a custom row; its «Элемент» («Название канала» = type), «Платформа» and «Роль / назначение» (= channel) are inputs, with ×. At most 30 custom rows per section.
- **Таблицы** (the live legacy override `gate0-marketing-source-links.js`; `crates/domain/src/marketing_view.rs`). Both sections use one table «Элемент / Платформа / Роль / назначение / Статус / Источник» with group rows, and «N из M работают» over the shown rows.
  - Infrastructure cells: platform/role by name — Метрика Яндекс/Аналитика, GA4 Google/Аналитика, CRM —/Работа с лидами, UTM —/Атрибуция, Коллтрекинг —/Аналитика звонков, Уведомления Email / Telegram/Уведомления о лидах, Вебмастер Яндекс/SEO, GSC Google/SEO, the ad accounts Яндекс / Google / VK / Meta / Telegram/Рекламный кабинет; other names show «—» and their group. The hint is the role tooltip, the comment the name tooltip. CRM's platform cell is the comment input «Система приёма заявок» (other comments are kept but no longer edited).
  - Channel cells: element = type, platform, role = channel group, materials as the role tooltip.
  - «Источник»: «Gate 2 ↗» (Готовность к трафику) for every default infrastructure row (labels: «Яндекс Метрика · счётчик проекта», «Google Analytics 4», «Приём заявок · Компания», «UTM-разметка», «Коллтрекинг», «Email-уведомления», «Яндекс Вебмастер», «Google Search Console», «<кабинет> · рекламный кабинет»); «Gate 3 ↗» (Реализация) for Директ Поиск / РСЯ / Мастер кампаний, VK Ads Таргет (product plan) and the two organization cards (company). Legacy's button says «Gate 4» (its storage id) while its tooltip says Gate 3; we show the displayed number. Other rows, custom rows and hidden rows show «—» («Связанный блок не указан»). Title «Открыть: Gate N · <label>».
  - **Visibility** («Неиспользуемые инструменты · N», collapsed, below the table): a row is hidden when its status is «Не требуется» or its tool is switched off project-wide. Tool keys come from normalised names via aliases (e.g. «Яндекс Вебмастер» → yandex_organic; channels by platform + type: Директ Поиск → yandex_search, Telegram «Контент / посевы» → telegram_content). Per table the decision is the status of the tool's rows (a working duplicate wins, then «Не требуется»); infrastructure overrides channels. Switched off: tools decided «Не требуется»; a family (Google: GA4, GSC, Google Ads + campaigns, Business, YouTube; Meta: Meta Ads, Instagram, Facebook; Telegram: Ads, seeding, content) when all its anchors (Google: GA4, GSC, Google Ads; Meta Ads; Telegram Ads) are off — members that work stay unless their parent is off; email when two of Google/Meta/Telegram are off and email was never decided; a family's members when the family is off; campaigns of a switched-off Google Ads / Яндекс Директ.
- The whole block is one document saved with `If-Match` (default rows by key, custom rows in order).
- **Status:** items = every infrastructure and channel row's status («Не требуется» counts as chosen) plus the «Платформа» items: the home page (passport website), the catalog hub URL, every category and position URL, «Контакты», «О нас», the blog page, every required legal URL, every blocking legal question, and every hand-added page's URL. None filled → «Не начато»; all → «Готово»; otherwise «В работе». (So a passport website alone puts the block «В работе», as in legacy.)

### Продукт, сегмент и задача клиента · Продукт/Услуга (`product`)
For the product chosen in the selector. Parts, in order: JTBD, «Сегментация · Продукт/Услуга», «Позиционирование · Продукт/Услуга», «УТП», «Оффер и CTA · Продукт/Услуга», «Фундамент ключевых слов · Продукт/Услуга», «Описание продукта/услуги». All seven parts are built.

- **Inheritance:** segments and positioning resolve to the product's own records, else the company's (segments: the company segments chosen for the product, all by default). The USP, offers and the keyword foundation never inherit from the company. (Legacy also had category-scope records; they only came from migrated data, which we do not import — ADR 0002.)
- **JTBD** — head «JTBD» / «Когда…, я хочу…, чтобы…», counter «JTBD · N из 4». Each JTBD: «В какой ситуации» («В какой ситуации у клиента возникает потребность», e.g. «нужно выбрать подарок близкому человеку»), «Какой клиент хочет» («Что клиент хочет сделать или получить», e.g. «найти небанальный подарок»), «Получить результат» («Зачем ему это, какой конечный результат нужен», e.g. «подарок вызвал искреннюю радость»), each ≤ 1000, trimmed; × removes it. «Единая формулировка JTBD» («Когда…, клиент хочет…, чтобы…», with the Christensen / McDonald's example) is built from the parts: «Когда {situation}, клиент хочет {desired_action}, чтобы {result}.» with «…» for empty parts. «+ Добавить JTBD» adds an empty one; at 4: «Лимит: 4 JTBD».
- **Сегментация · Продукт/Услуга** — head «Сегменты компании», «N из M для продукта · данные обновляются вместе с компанией.» «Изменить выбор» opens «Все сегменты» plus a checkbox per active company segment. At least one stays checked (unchecking the last is ignored; 422 `segment_ids` «Выберите хотя бы один сегмент.»); checking every one = «Все сегменты». Default (nothing saved) = all. A chosen segment that is archived drops out; none left → «Выберите сегменты компании для продукта.»; no company segments → «Добавьте сегменты в «Сегментация · Компания».» The chosen segments are shown read-only with the company fields (name, badge «Основной»/«Дополнительный», five parts, unified); with more than one, the «Все» / per-segment chips filter what is shown (view only, not saved). Legacy «Сохранённые уточнения продукта» only came from migrated data — not ported (ADR 0002).
- **Позиционирование · Продукт/Услуга** («Категория + отличие от конкурентов») — the same four fields as the company positioning, hints speak of «продукт»; under the unified field the Avis example «Пример (Avis, прокат автомобилей, 1962): «Мы всего лишь №2. Поэтому стараемся больше».». No own record → a box «Унаследовано: Весь проект» with the company unified wording (else its filled parts joined by « · ») and «Общее значение проекта», button «Переопределить для продукта» (copies the company values into an own record), plus an empty form: typing creates the own record. Own record → × «Удалить позиционирование» drops it and the product inherits again. Versioned (`If-Match`, 0 = none).
- **УТП** («Главное обещание выбора») — the product's own, never inherited from the company: the same five fields, hints and Domino's example as «УТП · Компания». An empty form until something is typed; then × «Удалить УТП» drops it (no history for products). Versioned (`If-Match`, 0 = none).
- **Оффер и CTA · Продукт/Услуга** («Один оффер с собственным CTA в одной записи») — up to 3 offers per product, never inherited. Each «Оффер N» (× «Удалить оффер») has the company offer's lenses «Рациональное» / «Иррациональное» / «Социальное», «Единый оффер» (Sears example) and «Основной / Вторичный / Альтернативный CTA» with previews; no segment link. Text ≤ 2000, CTA ≤ 200, trimmed. «+ Добавить оффер» with «Офферы · N из 3» once there is one; at 3: «Лимит: 3 оффера». Each CTA has «Из существующих»: a panel «{CTA} · Из существующих», «Выбор заменит только это поле. Источник останется без изменений.», search «Поиск по CTA или источнику», choices grouped «Продукты и услуги» (same product first, then others by name) and «Компания», each «value» + «owner · Оффер N»; one entry per owner and wording (case and spaces ignored); the field's current value is disabled with « · Уже в поле»; empty: «Сохранённых вариантов этого уровня пока нет. Введите CTA в поле.» / «Ничего не найдено. Попробуйте другой запрос.»; «Вариантов: N». Picking fills only this field and saves.
- **Фундамент ключевых слов · Продукт/Услуга** — the same list, actions and CSV rules as «Фундамент ключевых слов · Компания», but per product and never inherited («Кандидаты из единых формулировок JTBD, сегмента, позиционирования, УТП и оффера этого продукта. Только 2–4 слова, без автоматической записи в Gate 1.»; summary third item «Только этот продукт»; empty strategy: «Сначала заполните хотя бы одну единую формулировку стратегии.»).
  - Sources, in order: `jtbd` (each JTBD sentence without placeholders), `segments` (the chosen company segments, primary first), `positioning` (own, else the company's), `usp`, `offers` (the product's offers) — their unified texts; the fingerprint is over these five.
  - Export `keyword-foundation-<product-slug>.csv`; the import dialog title «Фундамент ключевых слов · как применить N фраз?», «Заменить полностью» hint «Текущий список будет заменён содержимым файла.»
  - **Overlaps** with other products' phrases: exact (same normalised phrase) or possible meaning overlap (both have ≥ 2 distinct stems — Russian stem: drop the first matching ending of a fixed list when ≥ 4 letters remain — at most one word apart in count, and every stem of the shorter one is shared). A badge «Точно N · Похоже M» (N/M = products) opens «Ключевое слово», a radio list «Закрепить за продуктом или услугой» (this product «Проверяемый запрос», then each related product with «Точное совпадение: …» / «Возможное смысловое пересечение: …») and «Отмена» / «Закрепить» («Изменить закрепление» when pinned). Pinning stores the decision for the normalised phrase; when the chosen product has no exact phrase yet it is added there with the same source and status (every source row stays). A decision is active only while the chosen product still has the phrase.
  - A phrase pinned to another product shows «За другим продуктом» (title «Закреплено за X; исходный статус сохранён») and is left out of «N предложено · M подтверждено».
- **Описание продукта/услуги** — one approved text per product, the one every channel reads. Hint «Ориентир: 1 абзац, 2–3 предложения, 200–300 знаков. Что это и для кого → задача → выгода → отличие с доказательством. …»; its own status pill; «Из: …» lists the filled sources (else «Сначала заполните данные анализа продукта»); «Итоговая формулировка» (placeholder «Описание появится из заполненных источников», meter «N симв. · ориентир 200–300»), «Обновить из анализа» and «Утвердить описание» («Утверждено» when nothing needs approval). Draft and approved text ≤ 2000.
  - Sources, in order: «Каталог» (the catalog description), «ЦА» (the chosen company segments, primary first), «JTBD» (filled sentences), «Позиционирование» (own, else the company's, when its unified wording is filled), «УТП» and «Оффер и выгоды» (the product's own, with a unified wording), «Ключевые слова» (own confirmed phrases not pinned to another product).
  - Synthesis (`description::synthesize`): up to five sentences — (1) the first offer, else the catalog description, else «{name} — {descriptor}» (descriptor = positioning category, else the first keyword not containing the name), else the name; (2) the USP, else the positioning; (3) the offer's rational benefit, else «Что получает клиент»; (4) the positioning basis, else the USP uniqueness; (5) the first segment's «Потребность / реакция», else the first JTBD result. Trailing `. ! ? ;` and spaces cut, duplicates (case and spaces ignored) dropped, each ends with «.»; when the first sentence lacks the name it becomes «{name} — {first letter lowercased}…». No sources → empty.
  - The editor shows the product's own draft, else the approved text, else the synthesis. Typing saves a draft (an emptied field stays empty). «Обновить из анализа» replaces it with the synthesis, asking «Заменить сохранённые правки новым черновиком из анализа?» when the text differs from both. «Утвердить описание» stores the trimmed text as approved (empty → 422 `text`), drops the draft and remembers a signature of the sources.
  - Notes, first match: «Источники обновились · проверьте формулировку» (approved and the sources changed since), «Правки сохранены как черновик» (approved and the draft differs), «Утверждено для всех каналов», else «Черновик из анализа · проверьте и утвердите»; while typing «Черновик сохранён» (or the edited note when approved).
  - Own status: no approved text → «В работе» with a draft, else «Не начато»; approved → «Готово», «В работе» when edited or the sources changed. For the product block only an edit counts: a source change alone keeps the part complete.
- **Status** (per product; also shown in the product selector): every part complete → «Готово»; anything filled (including inherited company values) → «В работе»; else «Не начато». JTBD is complete when there is at least one and each has all three parts; segments, positioning and USP when a resolved unified wording is filled; offers when there is at least one and each has «Единый оффер» and «Основной CTA»; the keyword foundation when at least one phrase of its own (not pinned elsewhere) is confirmed; the description when an approved text is unedited.

### Block statuses and gate progress
- Statuses: «Не начато», «В работе», «Готово», «Проблема», «Не требуется».
- **Базовые сведения**: required facts are name, niche, website, geography (description optional). None filled → «Не начато»; all four → «Готово»; otherwise «В работе».
- **Цель проекта и ограничения**, **Цель бренда**, **Сегментация · Компания**, **Позиционирование · Компания**, **УТП · Компания**, **Оффер и CTA · Компания**, **Фундамент ключевых слов · Компания**, **Текущее состояние маркетинговой системы · Компания**: see their sections above.
- Other blocks: rules land with their slices; until then «Не начато».
- **Gate progress** (sidebar «N блоков, прогресс X%»): N = counted blocks (9 for Gate 0); X = round(100 · (ready + not_required + 0.5 · (in_progress + problem)) / N).
- The product block counts for the selected product; with no product it is «Не начато».

### Passport and catalog rules (rewrite)
- Text fields trimmed, empty → not set; description ≤ 2000 chars, other facts ≤ 200. Website: scheme `https://` added when missing, only `http`/`https` with a host, stored as typed (Cyrillic domains stay readable).
- Passport is saved with `If-Match: <version>` (version 0 = never saved). Project name is saved through the project itself.
- Category and product names: trimmed, inner whitespace collapsed, 1–200 chars, unique per project ignoring case.
- A product has at most one primary category and any number of additional ones; the primary is never also additional; all in the same project; no category is allowed. Deleting a category unlinks it; a product whose primary is deleted keeps the additional ones and has no primary.
- Order: creation order. Edits use `If-Match: <version>`.
- The project time zone (IANA, default `Europe/Moscow`) is stored with the passport but not shown; the calendar uses it.

---

## Gate 1 · Аналитика (Analytics)

**Question answered:** is there demand, who is the audience, who are the competitors, are the site pages right, what may a lead cost.

### Company scope
- **Стратегическая основа · Компания:** read-only summary of Gate 0 company strategy.
- **Спрос · Компания (company demand)** — see the section below. (Live legacy no longer has the SERP marking here; that is «Сравнение проектов · Компания».)
- **Сравнение проектов · Компания** — see the section below.
- **Целевая аудитория · Компания** — see the section below.
- **Структура сайта — аудит · Компания** (17 page cards) — see the section below. Technical SEO checks (robots, redirects, meta robots, CWV via PageSpeed LCP<2.5s CLS<0.1 Perf≥70, alt, SSL) **moved to Gate 2**.
- **SEO-аудит:** not a block on live 2.3.526 (older docs called it a read-only roll-up of site audit, Вебмастер, redirects, project comparison). Locate it on the live site before porting anything from it.
- Live inventory and porting status of every block: [04-live-inventory.md](04-live-inventory.md).

### Спрос · Компания
- **Rows:** one per *confirmed* company phrase of «Фундамент ключевых слов · Компания», in list order, matched by normalized phrase. A repeated phrase (same normalized key) is listed under «Повторяющиеся подтверждённые фразы не включены в расчёт: …» and not counted. It is one shared list with Gate 0: «+ Добавить слово» adds a `manual` confirmed phrase (or confirms an existing draft with the same key); empty → «Введите ключевое слово», already listed → «Это слово уже есть в списке». «×» deletes every company phrase with that key.
- **Metrics** (free text, trimmed, ≤ 64 chars), stored per normalized phrase, so a removed word keeps its metrics and gets them back when it returns: Объём показов/мес, Примерное количество запросов, Переходы/мес, Цена клика, руб., Ставка, руб., Примерный бюджет, руб.
- **Status:** no words → «Не начато» («Добавьте ключевые слова»); every word has all six metrics (0 is a value) → «Готово»; else «В работе». Header: «Метрики заполнены: N из M слов».
- **Итого:** numbers are read leniently (spaces dropped, `,`→`.`, other characters removed, unparsable → 0). Volume, queries, clicks and budget are summed; price and bid are click-weighted averages over rows with a value and clicks > 0, «—» when there are none. Shown with up to 2 decimals without trailing zeros; budget always with 2 decimals.
- **Sort** by «Примерное количество запросов»: by default descending; none / ascending / descending; empty or non-numeric values last, ties keep list order.
- **Import with metrics** «Импорт CSV / XLS / XLSX с метриками» (XLS/XLSX: the first sheet, read on the server by `POST /api/spreadsheet/rows`): the header is the first row with ≥ 2 filled cells whose second cell is not a number (rows above it are metadata). Columns by header words: показ+месяц → volume; количество/число запросов → queries; переход+месяц → clicks; цена клика / CPC → price; ставк / bid → bid; бюджет → budget; «Объём трафика» only counts for validity. Rows from «Итого» on are a footer. A row needs a phrase and only numeric-like metrics (`12`, `1 200,5`, `15%`, `40 ₽`); the first occurrence of a phrase wins. Only current confirmed phrases are updated (the file never adds words); a column the file lacks keeps the stored value. «Последний импорт: обновлено N; не импортировано M.» and the «Не импортировано» list (metadata, header, total and footer rows are not listed).
- **Export CSV** `brand-demand-company-<slug>.csv`: «Ключевое слово» + the six metric headers. «Копировать все слова»: one phrase per line.
- Not ported: «Исторический спрос · Яндекс Вордстат» (needs the Wordstat connection).

### Сравнение проектов · Компания
Header: «Компания · <project>», «Выберите ключевые слова, отметьте найденных по ним конкурентов и сходство бизнеса. Сравните поисковую выдачу, посадочные страницы и предложения прямых конкурентов.», «N колонок», Развернуть ↓ / Свернуть ↑.
- **Поисковый запрос** (one query at a time over the «Спрос · Компания» words): «Обработано N из M», «Запрос K из M», hint «Скопируйте запрос, проверьте выдачу и отметьте найденные компании. Отметки сохраняются сразу. Затем завершите поиск и оцените релевантность.»; the phrase with its frequency («Частотность не указана» / «N запросов»); «+ Конкурент», «Копировать», «Завершить поиск по выбранному запросу», «Следующий поисковый запрос». Relevance `high | medium | low | unrated` (Высокая / Средняя / Низкая / Не оценена) is rated only after the search is finished.
- **Компании · N**: «Сверху компании, которые чаще всего встречаются в ваших запросах, сначала близкие.» Table Конкурент / Тип / «Найден в запросах ↓», filter by type, «Ничего не найдено. Сбросьте фильтр.» Types: Не классифицирован / Близкий конкурент (`close`) / Дальний конкурент (`far`) / Сосед по выдаче (`neighbor`).
- **Запросы без конкурентов · N** (list).
- **Запросы и релевантность · N**: Итог «С близкими конкурентами», «Только дальние и соседи», «Без данных»; «Сверху запросы, где вы встречаете близких конкурентов. Ниже те, где только дальние и соседи по выдаче.»; filter by relevance; table Запрос / «Близкие ↓» / Дальние / Соседи; «Показано N из M».
- **Конкуренты в сравнении** («Найденных конкурентов пока нет.») and the **Сравнение · Компания** columns. The first column «НАША КОМПАНИЯ (АВТО)» comes from Gate 0 and the Gate 1 «Главная» card: «Как выглядит в поиске» (snippet title, landing URL, description), «Регион» (Gate 0, «Открыть источник →»), «Что вставить в Яндекс» («Фраз: N · оценено: N · выбрано: N»; per phrase Копировать and Релевантность), «Позиционирование», … One column per competitor follows.
- Legacy overrides drawing it: `gate1-competitor-workflow.js`, `gate1-competitor-table-v540.js`, `gate1-company-keyword-filter.js`, `gate1-company-query-relevance.js`. Port from the live UI.

#### Behaviour (live 2.3.526: `gate1-company-analysis.js`, `gate1-company-keyword-filter.js`, `gate1-company-query-relevance.js`, helpers in `gate1-competitor-table-v540.js`)
**Phrases.** The block works over the rows of «Спрос · Компания» (same keys, same order), with frequency = «Примерное количество запросов» as a number (none → «Частотность не указана», else «N запросов» with ru-RU grouping). Per phrase the project stores: relevance `high | medium | low` or none, «search finished», «selected» (shown in the comparison). A phrase is **processed** when it is rated and finished.

**Competitor record:** name, domain as typed, normalized site domain, type, the phrases it was found by, search-result title and description, Позиционирование, Сильные стороны, Слабые стороны, Что нам взять, Чем отличаться. Title in lists: name → site domain → typed domain → «Конкурент N». Types: «Близкий конкурент» (`close`, «Похожий ассортимент и та же аудитория / задача клиента»), «Дальний конкурент» (`far`, «Другой ассортимент, но та же задача клиента»), «Сосед по выдаче» (`neighbor`, «Найден по запросу, но решает другую задачу»); none → «Не классифицирован» («Без типа» in per-query counts).

**Domain normalization** (used for matching and display): trim; a non-http scheme → invalid; the host as typed (port and trailing dot removed, before URL parsing) must contain a dot; parse as URL (prefix `https://` when there is no scheme); user/password → invalid; host lower-cased, trailing dot and leading `www.` removed; every label `[a-z0-9]([a-z0-9-]*[a-z0-9])?` (IDN becomes punycode). Invalid → empty. Two competitors are the same company when their normalized domains are equal.

**Visibility of competitors.** Shown (and counted in «N колонок») unless deleted by the user or archived: a competitor is archived while none of its found phrases is an active demand phrase **and** it has found phrases or a domain (blank drafts stay). When one of its phrases comes back, it is shown again with all data. «Удалить» asks «Удалить «<name / domain / конкурента>» из сравнения? Сохранённые данные останутся в архиве.» and archives it (data kept, not shown).

**Search guide «Поисковый запрос».** Order: the one chosen in «Спрос · Компания» «Сортировка по «Примерное количество запросов»» (shared screen state per project, kept in the browser; default descending; none = demand list order; phrases without a frequency last, ties keep list order). Current phrase (screen state): the chosen one, else the first unrated phrase in that order, else the first. Header «Обработано P из M» with a progress bar and «Запрос K из M» (K = position in that order); it opens a list of all phrases in that order, each «N. phrase», «Обработан / Не обработан» and «Найдено по запросу / Близкие конкуренты / Дальние конкуренты / Соседи по выдаче» counts; choosing one switches the current phrase (refused with «Сначала добавьте конкурента или отмените ввод.» while the competitor form has typed values).
- Text «Скопируйте запрос, проверьте выдачу и отметьте найденные компании. Отметки сохраняются сразу. Затем завершите поиск и оцените релевантность.», the phrase and its frequency.
- Buttons: «+ Конкурент» (toggles the form), «Копировать» (the phrase), «Завершить поиск по выбранному запросу» (disabled «Поиск завершён» when finished), «Следующий поисковый запрос» (enabled only when the current phrase is finished and rated and there are ≥ 2 phrases; title «Сначала завершите поиск и оцените релевантность» / «Перейти к следующему запросу»).
- **Finish:** refused while the form has typed values; marks the phrase finished; if some competitor is found by it and it is not selected, selects it. Notice «Поиск завершён. Оцените релевантность.»
- **Next:** candidates = unrated phrases (all phrases if none) in the guide order; go to the one after the current (cyclic; the first when the current is not a candidate).
- Not finished: «После завершения поиска оцените релевантность запроса.» and «Отметки компаний уже сохранены. Завершите поиск, чтобы оценить релевантность.» Finished: the «Релевантность» select (Не оценено / Высокая / Средняя / Низкая), the button «Показать у конкурентов» / «Убрать из сравнения» (toggles selected), counts «Найдено по запросу: N · Близкий конкурент · Дальний конкурент · Сосед по выдаче» (+ «Без типа» when > 0), and «Релевантность оценена. Можно перейти к следующему запросу.» / «Поиск завершён. Оцените релевантность, чтобы перейти дальше.»
- **Marking** a competitor found / not found for a phrase (here or in its panel) saves at once and makes that phrase **not finished** again.
- **Form «+ Конкурент»:** Домен (required), Заголовок в выдаче, Название, Тип конкурента (radio with hints); «Добавить конкурента» / «Отмена». Domain invalid → «Введите корректный домен или адрес сайта» (digits only → note «Число без доменной зоны не является адресом сайта. Укажите домен, например example.ru.»). Domain of an existing competitor → the button becomes «Отметить для запроса» (or disabled «Уже отмечен»), note «<name> уже в сравнении. Отметка сохранится сразу.» / «<name> уже отмечен для этого запроса.», and submitting only marks it for the current phrase («Компания отмечена для текущего запроса и сохранена. Завершите поиск.» / «Этот домен уже отмечен для текущего запроса. Повторно добавлять не нужно.»). New: «Введите название конкурента», «Введите заголовок из выдачи», «Выберите тип конкурента» when missing; it is added, found by the current phrase, typed; «Конкурент добавлен и связан с запросом. Завершите поиск.»
- No phrases: «Поисковый запрос», «Добавьте ключевые слова компании в блоке «Спрос».» and a link to the Gate 0 keyword foundation.

**«Компании · N»** (open by default; screen state): hint «Сверху компании, которые чаще всего встречаются в ваших запросах, сначала близкие.», search «Конкурент или запрос» (matches name, domain, found phrases), type buttons «Все N» and one per present type label with its count (order Близкий, Дальний, Сосед, then others), «Фильтр активен» + «Сбросить», head «Конкурент» / «Тип» / «Найден в запросах» (click sorts; the same column flips direction; default found desc, name starts asc; ties keep list order). Row: name, domain («Домен не указан»), type, «N из M», «Топ-5» for the first five when sorted found desc; click expands the found phrases (each jumps to that phrase) or «Нет отмеченных запросов». Empty → «Ничего не найдено. Сбросьте фильтр.» Then **«Запросы без конкурентов · N»** (phrases no competitor was found by; each jumps to it; hidden when 0).
- Jumping to a phrase («Перейти к запросу» too) is refused with «Сначала завершите текущий поиск и оцените релевантность.» unless the current phrase is finished and rated.

**«Запросы и релевантность · N»** (open by default): «Итог»: «С близкими конкурентами» (phrases with ≥ 1 close), «Только дальние и соседи» (no close, ≥ 1 far or neighbor), «Без данных» (others) and «Сверху запросы, где вы встречаете близких конкурентов. Ниже те, где только дальние и соседи по выдаче.» Search «Запрос или компания»; relevance buttons «Все N», then Высокая / Средняя / Низкая / Не оценена with counts (only present ones). Head «Запрос» / «Близкие» / «Дальние» / «Соседи»: default sort close desc, far desc, neighbor desc, list order; clicking a number column sorts by it (desc, a second click asc), «Запрос» returns to default. Rows grouped by relevance in that order («Высокая · N» …). Cells: empty when the phrase was not searched (not finished and nobody found), «–» for 0. Expanding shows «company · type» or «Компании не найдены» and «Перейти к запросу». Footer «Показано N из M», «Фильтр активен», «Сбросить».

**«Конкуренты в сравнении»** (open by default): per competitor a checkbox «Найден по запросу» for the current phrase, title, domain, a type select (Не классифицирован / the three types), «Удалить», and «Данные и запросы · N» opening: Домен (invalid → «Введите домен или URL сайта либо магазина.», value not saved), Заголовок в выдаче, Название, and «По каким запросам найден · N из M» with a checkbox per phrase. Empty: «Найденных конкурентов пока нет.»

**«Сравнение · Компания»** columns: filter «Все · N», «Близкие конкуренты · N», «Дальние конкуренты · N», «Соседи по выдаче · N» (hidden when 0); pages of 3 competitors with «Конкуренты a–b из N», ‹ ›, and a range select (hidden when ≤ 3).
- Own column «Наша компания (авто)», project name, «Данные компании из Gate 0 и главной страницы Gate 1»: «Как выглядит в поиске» from the Gate 1 «Главная» card (page-settings title, landing URL from Gate 0 «Платформа», description; placeholders «Заголовок результата поиска», «Адрес посадочной страницы», «Описание из поисковой выдачи»; until the «Главная» card is ported only the landing URL is known) · «Регион: <Gate 0 geography>» or «Не заполнено в Gate 0» + «Открыть источник →» · «Что вставить в Яндекс» («Фраз: N · оценено: R · выбрано: S»; phrases sorted high, medium, unrated, low, then frequency desc, then text; each: pick button = toggle selected, frequency, «Копировать», «Релевантность») · «Позиционирование» from Gate 0.
- Competitor column: title, «Удалить», domain link with «Копировать ссылку» («Скопировано» / «Не удалось скопировать»), «Тип: …», «Как выглядит в поиске» (title, description; «Предпросмотр по введённым данным · фактический вид в поиске может отличаться»), Позиционирование, Сильные стороны, Слабые стороны, and for close and far also «Что нам взять», «Чем отличаться» (placeholder «Впишите ответ»).

**Status.** Analysed competitors = close and far. Required answer per analysed competitor: the search-result text (title or description). total = analysed count; none filled → not started; all → ready; else in progress. Header: «Сравнение проектов · Компания», «Компания · <project>», «Выберите ключевые слова, отметьте найденных по ним конкурентов и сходство бизнеса. Сравните поисковую выдачу, посадочные страницы и предложения прямых конкурентов.», status pill and «filled/total ответов близких и дальних конкурентов · » only when total > 0, then «N колонок». The block counts in Gate 1 progress only when total > 0.

**Rewrite deviations.** «Поисковый запрос» follows the order chosen in «Ключевые слова компании» «Сортировка по «Примерное количество запросов»» (product decision 2026-12-05; see «Search guide»); legacy used unrated first, then frequency desc, then text for the current phrase and «Следующий поисковый запрос», and the demand list order for the list and «Запрос K из M». Legacy seeds three blank competitor columns («Конкурент 1–3», no domain, no phrases) into every project; the rewrite starts with none (they carry no data and no phrase can find them).

### Целевая аудитория · Компания
Live 2.3.526: `gate1-company-target-audience.js`, model in `app.js` (`TARGET_AUDIENCE_*`, `targetAudienceResolvedValue`, `targetAudienceStatus`), offer and CTA history in `company-offer-versions.js`.

**Model.** The block keeps its own list of audience **portraits** (legacy `state.targetAudience.segments`), separate from the Gate 0 company segments. A portrait may be linked to one **active** Gate 0 company segment; a company segment has at most one portrait. Portrait fields: `name`, `who`, `jtbd`, `problem`, `criteria`, `objections`, `value`, plus the set of fields the user edited by hand.

**Resolved values.** For each field:
- `value` of a portrait whose linked segment is active and has a company offer («Оффер и CTA · Компания», the first offer with that segment) is always the offer's unified wording. A different text stored in the portrait is kept and shown in the offer history as «Ранее сохранено в этом портрете, без утверждения:».
- Otherwise a hand-edited field is the stored text, even when empty; a stored non-empty text wins next.
- Otherwise, from the linked active segment: `name` ← segment name, `who` ← «Демография», `value` ← unified offer; other fields stay empty.
- Benefits (`rational`, `irrational`, `social`) and the CTAs are read from the linked offer, never stored in the portrait.

**Header.** «Целевая аудитория · Компания», «Кого мы хотим привлечь и почему этот человек покупает», status pill and «filled/total». Collapsed by default. Body intro: «Здесь хранится логика аудитории. География, возраст, пол и способы таргетинга задаются отдельно внутри конкретной рекламной кампании.»

**Tabs** («Сегменты аудитории»): «Сегмент N» per portrait in order; then «+ <company segment name>» (or «+ Сегмент Gate 0») for each active company segment without a portrait, which creates a portrait linked to it; then «+ Добавить сегмент» (an empty, unlinked portrait). No portraits → «Сегментов пока нет. Добавьте первый сегмент.»

**Panel** of the active portrait (the chosen tab, else the first):
- Name button (resolved name or «Добавить название»), click → inline editor, saved on blur.
- Subline: `who` (when it differs from the name) and the linked segment's «География», joined by « · ».
- Actions: «Связать с сегментом компании» (popover «Сегмент компании · Gate 0» select: «Не связан» + active company segments; a segment linked to another portrait is refused; Escape closes), «Открыть связанный сегмент в Gate 0» (when linked), «Дублировать сегмент», «Удалить сегмент».
- «Дублировать» inserts a copy right after the original: every resolved field copied as hand-edited, name «<name> - копия» («Сегмент - копия» when empty), unlinked.
- «Удалить» removes the portrait at once (no confirmation in legacy) and selects the first remaining one. Legacy also clears campaign links to it (Gate 3 launch campaigns; ported with them).

**Zones and rows** (label · source):
- «Потребность»: Хотят `jtbd` · Мешает `problem` · Выбирают по `criteria` · Сомневаются `objections` — portrait text, editable.
- «+ Выгоды»: Рациональное · Иррациональное · Социальное — from the linked offer, read-only, icon «Открыть источник: Оффер компании · Gate 0».
- «= Единый оффер компании»: Оффер `value` · Основной CTA · Вторичный CTA · Альтернативный CTA.
- Items: a text splits into items by line breaks and «;»; `jtbd` items are de-duplicated (case-insensitive, spaces collapsed). The row shows the first item (`criteria`: the first three joined by « · ») and «· ещё N» with a chevron; clicking expands the rest as a list.
- Empty editable row → «Добавить» (click opens the editor). A benefit/offer/CTA row with no source → «Нет данных» with a link icon: «Сегмент компании не связан» (focuses the link popover, or opens Gate 0 «Сегментация ЦА» when there are no company segments) or «Для сегмента нет оффера Gate 0» (opens Gate 0 «Оффер и CTA»).
- Plain fields save on blur; a changed value marks the field hand-edited.
- `value` without a linked offer is editable only when the portrait already has its own value; otherwise «Нет данных».

**Approving the offer and CTAs.** With a linked offer the Оффер and CTA rows show the current wording; the edit icon («Уточнить оффер» / «Уточнить <CTA label>») opens an editor: textarea «Новая версия оффера» / «Новая версия <CTA label>», «Основание изменения (по желанию)», «Утвердить» / «Отмена».
- Empty text → «Введите оффер.» / «Введите CTA.»; unchanged text closes the editor without a version.
- Approval writes the offer's field in Gate 0 and appends a version: origin «Целевая аудитория», reason (default «Уточнено в Целевой аудитории»). An offer version also keeps the portrait's four need fields and the offer's three lenses at that moment.
- Clicking the wording toggles the **history** («История оффера» / «История: <CTA label>»), newest first: «Актуальная версия» / «Предыдущая версия», date-time (ru-RU), text (empty: «Пустой оффер» / «Пустой CTA»), «Было: <previous>», the reason (Gate 0 versions: «Уточнено в Gate 0 · Оффер и CTA»), and for the offer «Потребность на момент утверждения» (Хотят/Мешает/Выбирают по/Сомневаются) and «Выгоды Gate 0 на момент утверждения» (the three lenses), each only when filled.
- Deviation: Gate 0 autosaves while typing. Consecutive Gate 0 changes of one field within 10 minutes fold into a single version (legacy recorded one version per blur).

**Status.** Required per portrait: name, Хотят, Мешает, Выбирают по, Сомневаются, Мы предлагаем (resolved `value`). total = portraits × 6; filled = non-empty resolved values. None filled → «Не начато»; all → «Готово»; else «В работе». No portraits → «Не начато», 0/0.

**Gate 0 link.** In «Сегментация ЦА · Компания» each segment reads «Портрет ЦА: Открыть связанный портрет. Мотивы и сомнения хранятся в портрете Gate 1.» when a portrait is linked (opens Gate 1, the block and that portrait's tab), else «Портрет ЦА: не связан с этим сегментом. …».

Not stored per user: open/closed state and expanded rows stay in the browser.

### Структура сайта — аудит · Компания
Header «N из M блоков готово · K не учитывается» and a status (live shows «0 из 17 блоков готово · 1 не учитывается» because one of its 18 cards is excluded). Intro: «Служебные страницы — не формальность, а сигналы доверия: есть ли адрес, реквизиты, условия гарантии, кто автор материала. По ним и поисковик, и человек решают, можно ли верить сайту. Задача — закрыть эти страницы реальным содержанием, а не пустыми заглушками.» Link «← Gate 1 · структура сайта».

**Block header and card status** (rewrite; legacy `gate1-site-audit-decisions.js`, `pageStructureStatus`):
- The block has 18 cards (`AuditCard`, live order below). K = cards whose status is «Не учитывается» (`not_required`); M = 18 − K; N = cards that are ready. Block status: M = 0 → not required; N = M → ready; any card not «Не начато» → «В работе»; else «Не начато».
- **Card decision** «Реализовано» / «Не учитывать» (two checkboxes, at most one ticked; unticking clears). It overrides the page status: Реализовано → «Готово», Не учитывать → «Не учитывается» (pill text for `not_required` on a card). Legal-rule overrides (cards whose Gate 0 legal row is required / unknown) come with the legal cards.
- **Page status** of a page card: «Использование страницы» Не нужна → not required; Под вопросом → «В работе»; no URL → «Не начато»; SEO Title and Description both filled → «Готово»; any of SEO Title, SEO Description, H1 → «В работе»; else «Не начато». Page sections do **not** feed the card status. The CWV branch of legacy (`problem` / `needs_attention`) moved to Gate 2 and is dropped.
- Interim (until each card is ported): a card without a page model counts by its decision only (else «Не начато»), so the header reads «0 из 18» where live reads «0 из 17 · 1 не учитывается».
- Usage «Не нужна» / «Под вопросом» hide the page model; the decision stays.

**«Главная · Компания»** (`card-21`, rewrite):
- URL = the passport website (the home URL of «Платформа»), read only: «URL не указан» + «из Платформы» (opens the Gate 0 platform).
- «Страница «Главная»» / «Текст и изображения редактируются прямо в макете.»; group «Первый экран» = section 1, «Контент ниже по скроллу» = sections 2–7, Финальный CTA, «Заголовок и описание страницы», «SEO-сниппет». The first section of 1–Финальный CTA that is not ready opens initially.
- Tilda labels: 2 «Tilda: ST305N / ST340», 7 «Tilda: TS201 / TS207», Финальный CTA «Tilda: CN102 + BF310N + CR12», others «код Tilda требует уточнения»; «Заголовок и описание страницы» «не блок Tilda: Настройки страницы → Главное»; SEO-сниппет «не блок Tilda — поля Title/Description в настройках страницы».
- **Fields** (label · hint; every listed text is required for its section; a section is «Не начато» with none filled, «Готово» with all, else «В работе»):
  - 1 Герой-экран: H1 · 10–90 знаков; УТП · 1 ясное обещание результата; Соцдоказательство · Рейтинг / логотипы / кейс / цифра; Мини-блок: доставка / сроки / гарантия / оплата · Коротко по пунктам; CTA (Основная кнопка · Главное действие); CTA (Альтернативная кнопка · Мягкое действие); Визуал · Что показываем на первом экране. Image «Добавить изображение · по желанию» (optional; «Вставить URL» → «Изображение · прямая ссылка на файл»).
  - 2 Навигация по сегментам: H2: Заголовок секции · Объясняет логику выбора; Описание контента · Коротко объясняет, что можно выбрать в этом разделе; one card per category of the registry, in registry order: photo («Ссылка на фото», optional), name («Название — из раздела «Категории»»), ↑ / ↓ (moves the category in the registry — every list of categories follows), «Описание · Продукт/Услуга» with «N симв. · ориентир 100–180» (the registry description, see below), CTA (default «Смотреть все», shared with «Каталог (хаб)»). Empty: «Категории пока не добавлены». Status: ready when title, description and every category has a URL (Платформа), a description and a CTA (no categories → never ready); «В работе» when title, description, any category description or any photo is present.
  - 3 О компании: H2 · Смысл доверия; «Факт 1–3» · Цифры / опыт / масштаб (stored as three lines; any other line count shows one «3 фактоида» area); Короткий текст · 2–4 предложения.
  - 4 Кейсы: H2 · Реальные результаты / Наши работы; cards «Кейс N» (Название кейса · Что было создано или сделано, Категория · К какому направлению относится кейс, Результат · Что получил клиент; «Убрать кейс»); «+ Добавить кейс» (≤ 50); CTA (CTA на портфолио · Кнопка или ссылка). Status: ready when title, CTA and at least one case with all three fields (all cases complete); «В работе» when title, CTA or any case is present.
  - 5 Процесс работы: H2 · Процесс простым языком; 3–5 шагов · H3: название шага + что происходит + срок; CTA под схемой · Следующее действие.
  - 6 Выгоды: H2 · Почему выбирают нас / Что вы получите; 3 конкретные выгоды · H3: формулировка выгоды.
  - 7 Отзывы: H2 · Отзывы клиентов / Что говорят о нас; Отзывы · Виджет или 3 цитаты; CTA читать все отзывы · Кнопка или ссылка.
  - Финальный CTA: Заголовок · Повтор главного оффера; CTA (Основная кнопка · Максимально конкретное действие); CTA (Альтернативное действие · WhatsApp / Telegram / звонок, если нужно).
  - Заголовок и описание страницы: Заголовок · 40-60 знаков, максимум 65. Смысл в первых 2 словах.; Описание · 1 предложение максимум. Смысл в первых 2 словах.
  - SEO-сниппет: Title · 20–90 знаков. SEO-заголовок страницы.; Description · 70–155 знаков. SEO-описание страницы.; Ключевые слова · Основные ключевые слова для страницы.
- Texts ≤ 2000 characters; saved on leaving the field.
- **Category description** (registry, `guruCategoryDescriptionV1`): a hand-written text (an emptied one stays empty) or, until edited, «В категории представлены A, B, C, D и ещё N позиций.» from the distinct names of the category's positions (first four; empty without positions).
- Not ported yet: image upload (links only), the «⌄ Выбрать CTA из стратегической основы» picker, ✎ «Изменить коды Tilda», «Показать инструкцию», «Семантика страницы».

**«Каталог (хаб) · Компания»** (`card-22-hub`, rewrite; legacy `guruCatalogAuditPageStatusV493`, `gate1-catalog-links`):
- URL = «Платформа» fixed page «Каталог» (read only, «URL не указан» + «из Платформы»). Hub name = the platform name of that page, else «Каталог (Хаб)».
- «Страница каталога» / «Нажмите на текст или изображение, чтобы изменить его прямо в макете.»; «Первый экран» = section 1, «Контент ниже по скроллу» = 2–6, then «Заголовок и описание страницы» and «SEO-сниппет» (same fields as «Главная»).
- **Sections** (label · hint):
  - 1 Герой (ST340 / ST340A / ST340B): Текст пути · Главная → Каталог → Категория (optional); H1 · Название категории + гео/уточнение; Intro · 2–3 предложения. All required ones filled → «Готово», some → «В работе».
  - 2 Витрина категорий (ST305N / ST340 · альт. SV402 / TE210): one card per registry category (registry order, no arrows): «Картинка-образ · ссылка на изображение» (optional, stored per hub), name, registry description (shared with «Главная»), CTA «CTA · действие для перехода в категорию» (shared with «Главная», default «Смотреть все»). No categories → «Категории не добавлены», «Не начато». Ready when every category has a URL (Платформа), a description and a CTA; «В работе» when any URL, description, stored CTA or image is present.
  - 3 Лид-магнит врезка (BF504 + T183/T188): Заголовок врезки · Не знаете что выбрать?; Текст врезки (optional); Кнопка · Получить консультацию.
  - 4 Блок доверия (TS201 / TS207): «Есть отзывы/кейсы» Не указано / Да / Нет. Нет → «Не требуется» («Блок скрыт — отзывы/кейсы не используются»); Да + «Текст или ссылка на отзыв/кейс» → «Готово»; else «Не начато» («Укажите, есть ли отзывы/кейсы»).
  - 5 Пагинация + перелинковка (TL04 + IX03): «Смотрите также» list of project pages, «Выбрано N из 6 · Осталось K». Empty → «Не требуется» (pill «Не нужна»). Ready when every selected page has a URL and (6 or more are selected, or «Подтвердить готовность» was pressed for exactly this list); else «В работе». Changing the list drops the confirmation unless the list is unchanged.
    - Sources (picker «+ Добавить страницу», grouped and confirmed with «Подтвердить»): Категории (registry, path from «Платформа»), Товары, Страницы компании (fixed platform pages: Главная страница, Контакты, Доставка и оплата, О нас / история бренда, СТРАНИЦА БЛОГА, Страница 404, Страница «Спасибо», Реквизиты компании, Политика конфиденциальности, Согласие на обработку данных, Публичная оферта, Пользовательское соглашение — hidden when the Gate 0 legal row is «в оферте», Условия возврата), Другие страницы (custom platform pages). The hub itself is not selectable. With an empty list the first 5 categories are offered as «Предлагаемые страницы».
    - Each selected page: name, path (or «нет URL в Платформе · Указать» → Gate 0 platform), «ссылаются: …» (pages whose lists contain it), «×» removes. Below: «Товары A-B из N» (pagination preview, up to 12 per page, the rest split evenly; «· пагинация не нужна» for one page), «На страницу «…» ссылаются: …», and the note on crawlable pagination.
    - URL path: absolute URLs reduce to their path (trailing slash trimmed, percent-decoded), a bare slug becomes `/slug`; whitespace or placeholders are not a URL.
    - Errors: unknown page / the hub / duplicates / > 50 → «Выберите страницу проекта.»; confirming an empty list → «Добавьте страницу в перелинковку.»; a page without URL → «Укажите URL для всех выбранных страниц».
  - 6 Финальный CTA (CN102 + BF310N + CR12): Текст кнопки / призыва; Куда ведёт · Следующий шаг: написать / заказать / задать вопрос. Both → «Готово», else «Не начато».
- **Hub page status**: «Не нужна» → not required; «Под вопросом» → «В работе»; ready only if URL, every section 1–6 ready or not required, SEO Title + Description filled and CWV ready. CWV has no UI on live, so without «Реализовано» the hub never reaches «Готово» (kept as live). «В работе» when URL, any field or any section is not «Не начато» — the empty links section is «Не требуется», so a needed hub always reads «В работе», as on live.
- Not ported yet: image upload, the CTA picker, ✎ Tilda codes, «Семантика страницы».

**«Категории · Компания»** (`card-22`, rewrite; legacy `guruCategoryAuditRowsV491`, `guruCatalogAuditPageStatusV493`, `guruCategorySectionContentV510`, `guruCategoryProductsV510`, `guruCatalogCollectionRefsV6`):
- **Pages**: one per registry category, in registry order (name read only «из Платформы» + «Копировать»; it exists while the category does; its stored row is created on the first edit), then pages added with «+ Добавить страницу» (own name «Название страницы», removable with ×, at most 50). Each page row: name, › (opens the page), status, «Использование страницы в проекте» (Нужна / Не нужна / Под вопросом). Inside: URL (category URL from «Платформа»; a page added by hand has none) and, when needed, «Страница категории» with «Первый экран» = 1 and «Контент ниже по скроллу» = 2–6, «Заголовок и описание страницы», «SEO-сниппет».
- **Sections** (label · hint):
  - 1 Герой (ME605 + TL03A): Текст пути · Путь по разделам (optional); H1 · Название и уточнение; Intro · 2–3 предложения — on a category page this is the registry description (shared with «Главная» / «Каталог (хаб)»; generated until edited). Both → «Готово», one → «В работе».
  - 2 Товары · список (ST340): the category's positions in category order (↑ / ↓, shared by every list of the category). Card: photo («Фото можно добавить позже»), name, ↗ (opens «Платформа»), description («Описание карточки не заполнено»), price, «Оформить заказ» / «Посмотреть подробнее»; «Настроить карточку»: Прямая ссылка на фото, Описание, Цена, Кнопка заказа, Кнопка подробностей (stored on this page). Description = the card's own, else the approved product description, else the product's description. Status: no positions → «Не начато» («В этой категории пока нет товаров или услуг.»); every position with a description and a usable URL → «Готово»; else «В работе» with «Что мешает готовности списка товаров»: ««X»: нет описания.» → «Заполнить описание» (opens the card field), ««X»: не указан URL.» / «указан некорректный URL.» → «Указать / Исправить URL в Платформе». A page added by hand has no positions.
  - 3 Лид-магнит врезка (BF303 + BF502N): kicker «Помощь с выбором»; H2: Заголовок врезки · Не знаете что выбрать?; Текст врезки (optional); CTA (Кнопка · Получить консультацию); CTA «Вторая кнопка» (optional, «Позвонить» until edited). Title + button → «Готово», one → «В работе».
  - 4 Блок доверия (TS203): kicker «Отзывы и кейсы»; H2: Заголовок блока доверия; three reviews (Фото отзыва · по желанию, Имя, Подпись, Текст отзыва); «Есть отзывы/кейсы» Не указано / Да / Нет («Нет» → «Не требуется», note «Блок не показывается на странице: отзывов пока нет.»). Live quirk kept: «Готово» needs «Да» and the reference text, which has no field on this card, so the block is never ready (the reviews do not count).
  - 5 Пагинация + перелинковка (TL04 + IX03): on a category page the links are the pages added by hand (newest first), then every other category, most shared positions first (registry order on ties); pages without URL, pages taken out (×) and a second page with the same URL are skipped. Progress «Связанные страницы: N», else «Связанные страницы исключены из перелинковки.» (another category could be added) or «Нет других коллекций с URL в Платформе.». H2: Заголовок · Короткий заголовок раздела (optional), «Смотрите также», link cards as on the hub, «+ Добавить страницу» (only pages with a URL not linked yet; adding takes it back from the exclusions), «Товары A-B из N» for the category's positions, «На страницу «…» ссылаются: …», the pagination note. Status: any link → «Готово», none → «Не требуется» (pill «Не нужна»). A page added by hand: «Нет идентификатора страницы в Платформе.», «В работе». «ссылаются» counts the hub and every category page.
  - 6 Финальный CTA (CN102+BF310N+CR12): Текст призыва (optional); CTA (Текст кнопки / призыва); Куда ведёт. CTA + target → «Готово», else «Не начато».
- **Page status**: as the hub (URL, sections 1–6 ready or not required, SEO, CWV; CWV not reported → only «Реализовано» makes the card ready). «Позвонить» and the links section count as work, so a needed page always reads «В работе» (as on live).
- **Card status** from its pages: all «Не нужна» → not required; none started → «Не начато»; all ready → «Готово»; else «В работе». The decision overrides it.
- Not ported yet: photo upload (links only; review photos too), drag of positions (↑ / ↓ only), the CTA picker, ✎ Tilda codes, «Показать инструкцию», «Семантика страницы», URL slug suggestion.

**«Страница блога · Компания»** (`card-25`, rewrite; legacy `gate1-blog-system.js` `guruBlogHubOptionsV2`, `guruBlogHubStatusV2`, `guruBlogHubPageStatusV2`, `guruBlogHubModelV2`):
- One page (the blog hub). URL = «Платформа» fixed page «Блог» (read only). «Использование страницы» Нужна / Не нужна / Под вопросом. «Первый экран» = 1, «Контент ниже по скроллу» = 2–4, «Заголовок и описание страницы», «SEO-сниппет», footer «Шапка и подвал наследуются от компании. Точное соответствие Tilda зависит от шаблона и его настроек.»
- Every section shows its task, a help link (1 «Обложка · CR01» → help-ru.tilda.cc/mobile-version; 2–4 the list component «Список страниц · IX01/IX02» → /index or «Потоки и CMS · FD101N» → /feeds) and its settings below. A switched-off section reads «Не используется. При необходимости включите этот блок ниже.», pill «Не нужна», and counts as ready.
- **Settings** (stored as page values; any stored value counts as work): Обложка Нет / Да (until chosen: on when a cover URL exists; on → URL обложки, ALT обложки, Пропорции обложки); Хлебные крошки Нет / Да (until chosen: on when the path is filled); Использовать рубрики (default Нет); Способ вывода Список страниц · IX / Потоки и CMS · FD101N; Компонент списка IX01 / IX02 (IX only); Даты публикаций (default Нет); Навигация Не требуется / Показать ещё · IX (FD: only «Штатная навигация выбранного FD в Tilda», always off); Публикаций за один раз 3 / 6 / 12 (default 6, when navigation is on).
- **Sections**:
  - 1 Герой: «Главная → Блог» (when breadcrumbs are on), Главный заголовок блога (H1), Описание блога, cover preview. Checks: H1, description, + cover URL when cover is on, + path when breadcrumbs are on.
  - 2 Рубрики публикаций: «Все» + rubric filters of the publications («В существующих публикациях рубрики не указаны.»). Check: a publication with a link has a rubric.
  - 3 Лента публикаций: Заголовок ленты публикаций + publication cards («Публикаций пока нет. Создайте статью в Gate 3 → Компания → Инструменты компании → Блог.»). Checks: title, at least one publication with a public link, and for each title, summary, image, link (+ date when dates are on).
  - 4 Навигация по публикациям: «Показать ещё» + «Размер порции: N. Модель списка IX; опубликованное поведение настраивается в Tilda.» Check: a publication with a link exists.
  - Section status from its checks: all → «Готово», some → «В работе», none → «Не начато».
- **Page status**: Не нужна → not required; Под вопросом → «В работе»; sections 1–4 ready, URL and SEO ready → «Готово» (no CWV here); else «В работе» when H1, SEO texts or any page value is filled, else «Не начато». The decision overrides it.
- Publications come from Gate 3 «Блог» (not ported): the feed is empty, so the page reaches «Готово» only through «Реализовано» for now. Not ported yet: cover upload, the Gate 3 article links («Открыть статьи в Gate 3 →», «Редактировать в Gate 3»), preview mode, ✎ Tilda codes, «Семантика страницы».

**Common page model** (`card-26` «О нас», rewrite; legacy `v22TemplateForCard`, `g1PreserveFlagTextOnStatusChange`): numbered sections of text fields, each with its label · hint.
- «О нас · Компания»: 1 Герой + факты (H1 · Формулировка миссии; Фото команды или процесса · Реальное фото; 3–4 фактоида · Год / объём / отличие / локация) · 2 Люди + процесс (Основатель · Фото + речь 3–5 строк; Команда · Фото + роли; Backstage · Фото/видео процесса + что делает результат системным) · 3 Доверие + CTA (Лого-стена клиентов · Кого показываем; Сертификаты / награды / лицензии · Проверяемые доказательства; Финальный CTA · Следующее действие). No Tilda labels. URL from «Платформа» (`about`).
- **Field status** («Статус элемента», stored as `<key>__flag`): Выбрать / Работает / Требует улучшения / Не работает / Отсутствует / Не требуется. «Требует улучшения» adds «Вариант улучшения» (`<key>__flagNote`, placeholder «Опишите улучшенную версию»). «Не работает» / «Отсутствует» make the field edit the note instead of the text. Changing the flag: leaving «Не работает» / «Отсутствует» with a note copies the note into the text; entering them with an empty note copies the text into the note.
- **Section status:** its texts all filled → «Готово», some → «В работе», none → «Не начато». Flags do not count. «Заголовок и описание страницы» and «SEO-сниппет» count the same way over their fields.
- **Page status:** the shared rule (no URL → «Не начато»; SEO title + description → «Готово»; any of them or H1 → «В работе»); the card status follows «Реализовано» / «Не учитывать» first.
- Not ported: «Семантика страницы», the CTA picker, «Показать инструкцию».

**Legal page cards** on the same model (`GATE1_LEGAL_EDITOR`, `guruGate1LegalSections`, `guruDeliverySectionHtmlV1`, `g1LegalAuditRules`, `recalculateStatusForCard` v631). First «Контакты · Компания» (`card-27`, kind `company_details`, URL from «Платформа» `contacts`):
- Sections: 1 Первый экран (H1 страницы · Краткое описание) · 2 Связь (Телефон · Мессенджеры · Email · Часы работы) · 3 Карта + реквизиты (Интерактивная карта · Адрес + схема проезда · Юрлицо + ИНН + ОГРН · Форма). The fields have no flag select. Each section has «Копировать все» and a fold «Назначение и компонент»: the task, the component link («Обложка · CR01» for the first, else «Текстовый блок · TX01» · «пример компонента ↗»), the hierarchy and standard, the checklist, «Нужна ли секция» (Нужна / Не нужна, `<section>__mode`), «Результат секции» (`__result`) and «Доказательство» (`__proof`), both with «Статус элемента».
- **Legal section status** (`v22SectionStatus`): «Не нужна» → «Готово» (pill «Не нужна»); else its texts, the result and the proof all filled → «Готово», some → «В работе», none → «Не начато».
- After «SEO-сниппет»: «Финальный CTA» — «Нужен ли финальный CTA» (Нужен / Не нужен, «Если CTA не нужен, он не влияет на готовность страницы.»), «Текст финального CTA» with «Статус элемента»; «Не нужен» or a filled text → «Готово». Then «Связанные источники» (the other legal pages and «Доставка / гарантии»).
- **Notice** at the top: each Gate 0 legal row of the card («Контакты и сведения о продавце · <метка>», the help text, «Источник»), then «Открыть незаполненное поле в Gate 0» while a blocking question is unanswered, else «Открыть условия проекта в Gate 0».
- **Other legal pages** (same section model; «1. Первый экран» with H1 страницы + Краткое описание, then one text per section; the hero fold reads «Кратко объяснить назначение для посетителя.» and the others «Иерархия: H2 раздела → H3 → текст и ссылки. Тексты сверены с источниками компании и действующими настройками страницы.»; «Финальный CTA» only on «Контакты» and «Политика», the cards on an existing template; «Связанные источники» lists every other legal page and «Доставка / гарантии»):
  - «Публичная оферта» (`card-legal-offer`, URL `offer`): 2 Стороны и предмет · 3 Заказ и оплата · 4 Исполнение, возврат и обращения · 5 Правила использования сайта (only while the Gate 0 site rules are placed in the offer).
  - «Условия возврата» (`card-legal-returns`, URL `returns`): 2 Условия возврата · 3 Порядок обращения и возврата денег.
  - «Политика обработки персональных данных» (`card-29`, URL `privacy`): 2 Юридическая защита сбора данных (Кто мы · Какие данные · Cookies · Права пользователя, with a checklist).
  - «Согласие на обработку персональных данных» (`card-37`, URL `data_consent`): 2 Объём согласия · 3 Срок и отзыв; then the fold «Проверка согласия в формах» (`CONSENT_V130_PLACES`): «Правовая зона» (— / РФ / ЕС / UK / РФ + ЕС) and a table of 10 places (Главная, Страница услуги, Лендинг, Карточка товара, Корзина / оформление, Контакты, Футер, Попап / виджет, Регистрация / ЛК, Другое) with their form types and the columns ПДн (Есть / Нет / Не требуется), Политика (Ссылка есть / Ссылки нет / Не требуется), Реклама (Есть отдельно / Нет / Не требуется), Статус (the «Статус элемента» values), Источник («скрин / ссылка»). Stored as `forms_zone` and `forms_<place>_<column>`; the table does not change the card status (as on live, where the card follows its rule).
- **Legal card status:** on every legal card but «Контакты», all rules «Не требуется» → «Не учитывается» first. Then an unknown rule → «В работе» and the pill reads «Нужно уточнить»; else «Реализовано» → «Готово»; «Не учитывать» → «Не учитывается» only when no rule is required or unknown (otherwise the checkbox is disabled and the API refuses it); a required rule never leaves the card «Не учитывается»; otherwise the page status.
- **«Пользовательское соглашение»** (`card-legal-user-agreement`, URL `user_agreement`; legacy `siteAuditAgreementKey`): 1 Первый экран (H1, вступление) · 2 Доступ и использование сайта · 3 Права сторон и материалы · 4 Обращения и изменение правил. Its status ignores the generic legal rule: the Gate 0 row is not «Нужна отдельная страница с правилами» → «Не учитывается» and the pill reads that row's label (e.g. «Не известно»), with no «Нужно уточнить»; required with no URL → «Не начато»; «Реализовано» → «Готово» only while the confirmation key still matches (`agreement_key` = site functions + `|page|` + the https URL, stored when «Реализовано» is set; changing the functions or the URL drops the card back to «В работе»); else «В работе». When the Gate 0 row is «в оферте», the offer card shows «Правила использования сайта» (`offer_site_rules`) and this card only links to it («Открыть правила в публичной оферте»).
- **«Cookie-баннер с согласием»** (`card-35`; legacy `cookieV130Plan`, `cookieT972Config`, `guruCookieBannerEditor`, `guruCookieT972Editor`): no «Использование страницы» and no «Реализовано / Не учитывать» (a stored decision only shows «Прежняя отметка · …»); the status follows the banner plan. Inputs: the Gate 0 «Cookie-баннер» rule, the privacy rule and URL, the open Gate 0 answers (Обработка ПД → Основание → Согласие для аналитики), documents (privacy URL + a single platform page named «Политика cookie / использования cookie / …», http(s) only), the main address (Platform «Главная», else the passport; `*.tilda.ws|ru|cc` → Tilda). Gate 2 is not ported: its countries default to «РФ» (the zone reads «РФ · из Gate 2»), the platform and integrations are unknown, so T972 is used for every mode with actions. Zone: by hand (`cookie_zone`) or РФ; consent is required for ЕС / РФ + ЕС, or РФ with the rule «Нужно»; optional = rule «Не требуется» outside the EU; uncertain = РФ with an unknown rule. Automatic mode: optional → «Без баннера»; consent required (or uncertain on Tilda) → «Принять + Отклонить + Настроить»; else «Только уведомление» (`cookie_mode` overrides). Status, first match: optional and no mode chosen → «Не учитывается»; uncertain → «В работе», «Уточните применимость согласия в Gate 0.» with a link to the first open answer; no banner while the rule is «Нужно», or consent required without accept + reject → «Проблема»; privacy «Нужно» without an http(s) URL → «В работе»; an empty text (heading, intro, the mode's buttons, the policy caption when a document exists or privacy is «Нужно») → «В работе»; with T972: not three actions, no optional category while consent is required, an empty widget text, an enabled category without title or description → «В работе»; agreed («Согласовать требования» stores the settings key `cookie_approval`, route `POST …/site-audit/cookie/approve`) and unchanged → «Готово»; else «В работе» («Настройки изменились…» once agreed before). T972 texts (`legal_cookie_banner_<key>`) have defaults (Использование cookie, Принять все, Отклонить, Настроить, Настройки cookie, Сохранить выбор, category titles and descriptions); a stored value, even empty, replaces the default; the widget text defaults to «Мы используем обязательные cookie…» plus the enabled optional categories. Categories (`cookie_category_<id>` = Используются / Не используются) are off unless chosen. Without T972 the card shows «Макет баннера» (Заголовок, Текст уведомления, the mode's buttons, links, «Подпись ссылки на политику», «Копировать для сайта», «Дополнительные настройки»), «Настройка для Tilda» (T657) and «Сценарий и источники»; with T972 the six steps Виджет · Категории cookie · Ссылки на документы · Повторное открытие настроек (+ zone and mode) · Предпросмотр и согласование · Публикация и проверка. The «Проверка на сайте» checks belong to Gate 2.
- **«Хедер»** (`card-site-header-v497`; legacy `guruSiteChromeProposalV499`, `guruSiteChromeHeaderV499`, `guruSiteChromeStatusV497`): 1 Эталонный хедер (static reference) · 2 Предложение для этого проекта: Логотип → Главная · Каталог (the hub's name; the registry categories nested with their category page status and Platform URL) · На заказ (an on-order category is not ported: «Не начато», no URL) · О нас · Блог · Доставка и оплата · Контакты, each with its card's status (decisions included) and Platform URL, and a «Есть на сайте» check (`check:<key>` = "yes"; categories `check:category:<id>`). Optional: «Утилитарный слой» (Телефон, Часы работы, Поиск, Корзина / избранное / аккаунт) and «СПЕЦИАЛ» with «Название пункта» (`special_name`, editable only while «Показать СПЕЦИАЛ» is checked). Status: every main item and nested category checked → «Готово», else «Не начато» (the items' own statuses and the optional checks do not count); then «Реализовано / Не учитывать» as on other page cards.

**«Доставка / гарантии · Компания»** (`card-28`, rewrite; legacy `guruDeliverySectionsV1`, `guruDeliveryContentV1`, `guruDeliveryAudit`, `guruDeliveryAuditSummaryHtml`, `guruDeliveryLinksV1`, `guruDeliveryReferencesV2`). No «Использование страницы»: only the URL from «Платформа» (`delivery`).
- Sections («Первый экран»: 1; «Контент ниже по скроллу»: the rest, then «Заголовок и описание страницы» and «SEO-сниппет»): 1 Герой (H1 страницы, Краткое описание) · 2 Доставка (География, Способы получения, Сроки, Стоимость, Получение заказа) · 3 Оплата (Способы оплаты, Момент оплаты, Подтверждение) · 4 Возврат и обмен (Отмена заказа, Возврат качественного товара, Товар с недостатками, Сроки и обращение, Передача возвращаемого товара) · 5 Гарантии (Применимые гарантии, Рассмотрение недостатков, Права покупателя, Предъявление требований) · 6 Контакты и обращения (Обращение к продавцу; then the seller contacts from «Контакты», «Контакты продавца ↗» and the document links «Сведения о продавце», «Публичная оферта», «Условия возврата», «Конфиденциальность» when their «Платформа» URL is a site link). Each section has «Копировать все», «Правовые основания: …» links and the fold «Назначение и компонент» (task, CR01 / TX01 link, «Иерархия … Tilda: … Это готовность содержания, не юридическое заключение.»). At the end the fold «Правовые основания и ограничения».
- **Applicable sections:** «Доставка», «Оплата», «Возврат и обмен» follow their Gate 0 row: «Не требуется» drops the section (also returns for services only); «Гарантии» drop out when only services are sold. A dropped section's pill is «Не требуется».
- **Section status:** its texts all filled → «Готово», some → «В работе», none → «Не начато».
- **Card status** («Как считается статус»: «Заполнено разделов: N из M.» over the applicable sections, then the message): both Gate 0 rows (Доставка / гарантии, Оплата) «Не требуется» → «Не учитывается»; any «Нужно уточнить» → «В работе» (pill «Нужно уточнить»; «Открыть условия проекта в Gate 0»); «Реализовано» → «Готово»; «Не учитывать» is disabled while a row is required or unknown; a required row without a site link URL (a path `/…` or http(s)) → «Укажите в Платформе адрес для «…»» («Открыть поле URL в Gate 0»), «В работе» once anything is filled else «Не начато»; then «Заполните «<first empty field>»» over the applicable fields plus SEO Title and Description; all filled → «Готово». «Подтвердить результат проверки сайта» shows while «В работе» without a Gate 0 link. CWV is not ported.

**Common parts of a page card** (most cards):
- «Использование страницы»: Нужна / Не нужна / Под вопросом (some cards only Нужна / Не нужна).
- URL from Gate 0 «Платформа» («URL не указан · из Платформы»).
- A page model («Текст и изображения редактируются прямо в макете.») split into «Первый экран» and «Контент ниже по скроллу»: numbered sections, each with its Tilda block code (or «код Tilda требует уточнения»), ✎ edit, status, fields with length hints, «Копировать все», and the decision **Реализовано / Не учитывать**.
- «Финальный CTA» (Tilda CN102 + BF310N + CR12): Заголовок «Повтор главного оффера», CTA.
- **Семантика страницы** (page-semantics): count, «Анализировать текст», «+», Импорт CSV/XLS/XLSX, Экспорт CSV, Копировать все; empty «Запросов пока нет. Анализируйте текст страницы или добавьте фразу.»
- **Заголовок и описание страницы** («не блок Tilda: Настройки страницы → Главное»): Заголовок «40-60 знаков, максимум 65. Смысл в первых 2 словах.», Описание «1 предложение максимум. Смысл в первых 2 словах.»
- **SEO-сниппет** («не блок Tilda — поля Title/Description в настройках страницы»): Title «20–90 знаков», Description «70–155 знаков», Ключевые слова.
- Card decision **Реализовано / Не учитывать**; a card set to «Не учитывать» is counted as «не учитывается» in the header.

**Cards** in live order (legacy id; sections with Tilda codes):
- **Главная · Компания** (`card-21`): 1 Герой-экран (H1 10–90 знаков, УТП, Соцдоказательство, мини-блок доставка / сроки / гарантия / оплата, CTA, изображение, Визуал) · 2 Навигация по сегментам ST305N / ST340 (categories) · 3 О компании (3 факта, короткий текст) · 4 Кейсы («+ Добавить кейс», CTA) · 5 Процесс работы (3–5 шагов, CTA) · 6 Выгоды (3) · 7 Отзывы TS201 / TS207 · Финальный CTA.
- **Каталог (хаб) · Компания** (`card-22-hub`): 1 Герой ST340 / ST340A / ST340B · 2 Витрина категорий ST305N / ST340 (альт. SV402 / TE210) · 3 Лид-магнит врезка BF504 + T183/T188 · 4 Блок доверия TS201 / TS207 · 5 Пагинация + перелинковка TL04 + IX03 · 6 Финальный CTA.
- **Категории · Компания** (`card-22`): 1 Герой ME605 + TL03A · 2 Товары · список ST340 · 3 Лид-магнит врезка BF303 + BF502N · 4 Блок доверия TS203 · 5 Пагинация + перелинковка (IX01 / IX02; «Список страниц · IX» / «Потоки и CMS · FD101N»; «Показать ещё · IX») · 6 Финальный CTA.
- **Страница блога · Компания** (`card-25`): 1 Герой · 2 Рубрики публикаций · 3 Лента публикаций · 4 Навигация по публикациям.
- **О нас · Компания** (`card-26`): 1 Герой + факты · 2 Люди + процесс · 3 Доверие + CTA · Финальный CTA.
- **Доставка / гарантии · Компания** (`card-28`): «Как считается статус» («Заполнено разделов: N из 6…», links to the Gate 0 conditions); legal notes «Доставка / гарантии · Нужно уточнить» and «Оплата · Нужно уточнить» with sources. 1 Герой (CR01) · 2 Доставка (География, Способы получения, Сроки, Стоимость, Получение заказа; TX01) · 3 Оплата (Способы оплаты, Момент оплаты, Подтверждение) · 4 Возврат и обмен (Отмена заказа, Возврат качественного товара, Товар с недостатками, Сроки и обращение, Передача возвращаемого товара) · 5 Гарантии (Применимые гарантии, Рассмотрение недостатков, Права покупателя, Предъявление требований) · 6 Контакты и обращения. Each with «Правовые основания» (Закон № 2300-1 ст. 9, 10, 16.1, 18–22, 26.1; Правила № 657; КС РФ № 7-П от 17.02.2026), «Назначение и компонент», «Иерархия». Closing block «Правовые основания и ограничения» («Основания сверены 25.11.2026…»).
- **Контакты · Компания** (`card-27`): 1 Первый экран · 2 Связь · 3 Карта + реквизиты · Финальный CTA.
- **Публичная оферта · Компания** (`card-legal-offer`): 1 Первый экран · 2 Стороны и предмет · 3 Заказ и оплата · 4 Исполнение, возврат и обращения.
- **Пользовательское соглашение · Компания** (`card-legal-user-agreement`): 1 Первый экран · 2 Доступ и использование сайта · 3 Права сторон и материалы · 4 Обращения и изменение правил.
- **Условия возврата · Компания** (`card-legal-returns`): 1 Первый экран · 2 Условия возврата · 3 Порядок обращения и возврата денег.
- **Политика обработки персональных данных · Компания** (`card-29`): 1 Первый экран · 2 Юридическая защита сбора данных · Финальный CTA.
- **Согласие на обработку персональных данных · Компания** (`card-37`): 1 Первый экран · 2 Объём согласия · 3 Срок и отзыв.
- **Cookie-баннер с согласием · Компания** (`card-35`): «Уточните применимость согласия в Gate 0.»; «Макет баннера» (Заголовок, Текст уведомления, «Копировать для сайта»); «Дополнительные настройки» (Текст; Кнопки и ссылка — «Указание для черновика», «Дополнительный источник»); «Настройка для Tilda» (T657 steps and help links); «Сценарий и источники»: Правовая зона (Автоматически · по Gate 2 / РФ / ЕС / UK / РФ + ЕС / Другая правовая зона), Согласуемые действия посетителя (Автоматически · Только уведомление / Без баннера · только необходимые cookie / Только уведомление / Принять / Принять + Настроить / Принять + Отклонить / Принять + Отклонить + Настроить), Основной адрес (Паспорт), URL политики (Gate 0), Обработка персональных данных (Gate 0).
- **Хедер · Компания** (`card-site-header-v497`): 1 Эталонный хедер (утилитарный ряд Телефон · Часы работы · Поиск · Корзина / избранное / аккаунт; Логотип → /, Каталог ▾ хаб + категории, На заказ, О нас, Блог, Доставка и оплата, Контакты, СПЕЦИАЛ) · 2 Предложение для этого проекта (items with status and URL from the cards, «Нет на сайте» checkbox, «Показать СПЕЦИАЛ», Название пункта; «галочки не меняют статусы страниц»).
- **Футер: навигация, доверие и юридическая база · Компания** (`card-site-footer-v497`): 1 Эталонный футер · 2 Предложение для этого проекта.
- **Thank you page ⚠️ · Компания** (`card-31`): 1 Подтверждение заявки (the Metrika goal page).
- **404 · Компания** (`card-30`): 1 Выход из тупика.
- **Лендинг · Компания** (`card-32`): 1 Герой · 2 Быстрый соцдок · 3 Боли · 4 Оффер / Решение · 5 Как это работает · 6 Результаты / Кейсы · 7 Пакеты / Вариации · 8 Цена / Форма захвата · 9 FAQ · Финальный CTA.

Card statuses: Не начато / В работе / Готово / Нужно уточнить / Не известно (legal cards take «Нужно уточнить / Не известно» from the Gate 0 legal model). Section values: Работает / Требует улучшения / Не работает / Отсутствует / Не требуется. «Вне расчёта» (navigator): Gate 1 `card-22`, `card-25`, `card-legal-offer`, `card-legal-user-agreement`, `card-legal-returns` and Gate 0 `card-7` are not counted in readiness (mixed ownership).

### Product scope
Live order: Стратегическая основа · Продукт/Услуга → Карточка товара (or Страница услуги) → Спрос, ценность, позиционирование → Сравнение проектов · Продукт/Услуга → Юнит-экономика.
- **Стратегическая основа · Продукт/Услуга:** read-only summary of the selected product's Gate 0 strategy («Показать подробности»), like the company panel.
- **Карточка товара · Продукт/Услуга** (goods; services get **Страница услуги · Продукт/Услуга**): «У позиции «X» пока нет содержимого в блоке «КАРТОЧКА ТОВАРА». + Добавить содержимое» — content is created only by an explicit Add. Sections: 1 ГЕРОЙ ТОВАРА ST210 (путь Главная → Каталог (Хаб) → Категория → Товар from Платформа; главное фото + миниатюры; H1; Цена — текущая и старая; CTA «В корзину / Купить»; краткое описание 2–3 буллита) · 2 ГАЛЕРЕЯ ИЗДЕЛИЯ GL17 (at least one photo «в масштабе») · 3 ДОСТАВКА / ОПЛАТА / ГАРАНТИЯ SV501 (заголовок, описание, условия with «+ Добавить условие») · 4 СМЫСЛ ТОВАРА TE205+BF101 (заголовок, текст, фото, текст кнопки) · 5 КАК СОЗДАЁТСЯ VD04 · 6 ОТЗЫВЫ TS203 (3 отзыва: фото, имя, подпись, текст; «Есть отзывы/кейсы» Да / Нет / Не указано) · 7 ФИНАЛЬНЫЙ CTA BF302 + BF502N (form preview Имя, Телефон, Тема обращения, consent with the consent URL from Платформа; «Редактировать тексты и CTA») · 8 ПОХОЖИЕ ИЗДЕЛИЯ ST340; then Семантика страницы, Заголовок и описание страницы, SEO-сниппет — each with Реализовано / Не учитывать. Without a category: «Без категории — Выберите категорию у позиции ниже…».
- **Спрос, ценность, позиционирование · Продукт/Услуга:** «Товар: X · N из 3 блоков готово». «Семантика и спрос»: «N фраз · N в JTBD · N вне JTBD · N без оценки релевантности»; tabs Все / JTBD №k / Вне JTBD, «+ JTBD», Поиск по фразам, Экспорт CSV, Копировать все, Импорт CSV/XLS/XLSX с метриками; table Ключевое слово + the six metrics (sortable) + ⧉ + Релевантность + JTBD; «Итого по выборке»; «Недостаточно данных для CTR», «Фраз с показами ≥ 50: N из M», «Все данные группы ориентировочные, не окончательные», «Меньше рекомендуемого минимума (5-15 фраз)…», «Аномалии: …» (queries > 0 with impressions 0); «+ Добавить запрос в анализ». The other two sub-blocks: verify on the live site with data before porting.
- **Сравнение проектов · Продукт/Услуга:** «0/0 ответов прямых конкурентов · N колонок», «Развернуть ↓»; columns «Мы · <product>», «Критерии сравнения» with «Наш источник» per row (criteria below).
- **Юнит-экономика · Продукт/Услуга (live):** header «N из M направлений · N из M продуктов / услуг готово»; «Показать все направления» («Показывает другие продукты и услуги, кроме выбранной позиции.»); per product «Направление · <категория>»; **«Источники выбранного продукта»**: Допустимый CPA · экономический предел («Предел затрат на привлечение по расчёту. Не фактический CPA и не лимит из бизнес-цели.»), Сегмент · Gate 0, JTBD · Gate 0, Поисковый интент · Gate 0, Цена карточки · Gate 1 («Используется при первом открытии расчёта»), Цена для прогноза, Маржинальность для прогноза, % («Маржа после комиссий и без повторного вычета рекламы»); «+ Добавить продукт / услугу». «ИИ · Помочь заполнить» is dropped.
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

### Live structure (2.3.526) — port this, the tables below are background
- Company header «Техническая основа компании · N из 14 блоков готово · X%»; «Пошаговая настройка и проверка технической основы.» Blocks: Домен и HTTPS · group **Яндекс** «Аналитика, поиск, карты и реклама · N из 4 разделов» (Метрика · счётчик, Метрика · конверсионная цель, Вебмастер, Бизнес, Директ · кабинет) · group **VK** «N из 26 шагов · N из 2 разделов» · Telegram Ads · кабинет (4 шага) · Meta Ads · кабинет и пиксель (4) · group **Google** «Готово N из 3 сервисов» (GA4, Search Console, Google Ads · конверсии) · Приём заявок (7 шагов, «Укажите систему приёма заявок в Gate 0») · Юридическая защита (17 шагов, «Открыть поле URL политики в Gate 0») · «Ранее сохранённые разделы · 16 карточек» (archive). Each service: «Открыть сервис ↗», «Изменить».
- «Технический SEO» is **not** a company block on live — locate it before porting.
- Product: «Проверка целевого маршрута и заявок для выбранной позиции.», breadcrumb, «Готовность выбранного продукта · N из 6 готово»: Посадочная товара (9 шагов, URL) · group **Яндекс · Продукт/Услуга** «Аналитика, поиск и реклама выбранного продукта · N из 3 разделов» (Метрика, Вебмастер, Директ) · События VK Рекламы (5) · Сквозная проверка заявки (5) · «Ранее сохранённые разделы · 6 карточек».
- Inventory: [04-live-inventory.md](04-live-inventory.md).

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

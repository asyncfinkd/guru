# «Навигатор»

The navigator panel in the left sidebar (above the gate list). **Canonical catalog and UX:**
[navigator-spec.md](navigator-spec.md) (approved by the product owner; written for the legacy app — this doc says how
the rewrite implements it). The legacy panel (`now-guide.js` `nowGuideRender`, live 2.3.526) survives as
«Быстрые маршруты».

Code: `crates/domain/src/navigator/` (catalog data + pure readiness), `GET /api/projects/{id}/navigator?product_id=`
(`crates/http/src/routes/navigator.rs`), `apps/web/src/features/navigator/`.

## Catalog

Static data in `crates/domain/src/navigator/catalog.rs`, texts verbatim from the spec §5:

- **3 directions** — «Фундаментальная подготовка» (`foundation`), «Практическая реализация» (`practice`),
  «Оценка, оптимизация и управление» (`management`).
- **38 goals** with stable keys: `business market offer economics site leads tracking` · `seo webmaster gsc
  ybusiness gbp` · `direct rsya gsearch display gyoutube vkads tgads seeds meta` · `vksmm tgsmm max dzen youtube
  rutube tiktok instagram facebook` · `pr reviews mail loyalty` · `results optimization strategy calendar`.
  «Практическая реализация» keeps its four subgroups (Органическое продвижение и локальный поиск, Платная реклама,
  SMM и видеоконтент, PR, коммуникации и удержание) as `<optgroup>`s; they are not an extra choice.
- **76 level routes** (Компания and Продукт/Услуга per goal, each with its own result description), **230 steps**
  (101 company, 129 product). Each step: action title (a verb), gate, block address, «Проверка», «Внешний шаг»
  (14 steps), and its resolved target. Per-goal counts and order are asserted by `catalog_goals_and_step_counts`;
  e.g. «Яндекс Директ · Поиск» at the product level visits Gate 0 → 1 → 2 → 3 → 4 → 5 → 3 → 4.
- **«Что требует доработки»** — the route's known gaps (24 routes), shown in a collapsed section of the route; never
  steps.

## Step addresses

Every step's address is resolved to this build (`Target`):

| Target | Count | Meaning |
|---|---|---|
| `Units([...])` | 91 | Sidebar unit keys of the step's gate (00 «Gate progress in the sidebar»); `prefix*` and `product-page` (the selected product's «Карточка товара» sections or «Страница услуги») are groups. The deep link opens the first unit not done. |
| `Block(key)` | 98 | A native block that exists but has no readiness status of its own (Gate 3 content plan / visualization / blog / tools / calendar, Gate 4 tool cards, Gate 0 «Бизнес-цель · Продукт/Услуга», «Стратегическая основа · Продукт/Услуга», the passport catalog, Gate 5 «Рекомендации Aladdin», the Gate 2 blocks behind external steps). |
| `SourceGate` | 1 | «Оптимизация и гипотезы» · Продукт/Услуга step 2 («Gate 0–3, исходный блок»): the navigator asks for «Исходный гейт» and opens that gate; it does not guess the block. |
| `Missing(reason)` | 40 | The destination is not in this build; listed below. |

`step_addresses_resolve` (domain) checks that every unit key exists for its gate and every block key is mapped;
`navigator.test.ts` checks that every block key has an element.

Block keys → element (web `navigator-anchors.ts`): `product-catalog` → passport `#passport-product-<id>`;
`product-goal` → `#gate0-block-product-goal`; `product-foundation` → `#gate0-product-foundation`; `plan` /
`plan:<row>` → `#g4-company-plan` or `#g4-product-plan` (by level) and its `[data-plan-row]`; `visualization` →
`#g4-<level>-visualization`; `blog`, `tools` → `#g4-company-blog`, `#g4-company-tools` (inside the company plan);
`calendar` → `#marketing-calendar`; `tool:<tool>` → `section[data-gate-scope=<level>] [data-evaluation-tool=<tool>]`;
`recommendations` → `#command-recommendations`; Gate 1/2 product units → `#product-demand-block`,
`#product-comparison-block`, `#unit-economics-block`, `#product-card-block`, `#service-page-block`, `#g2-<service>`;
company units → the sidebar anchors (00 «Sidebar block lists»). A product target first sets the shared
«категория → позиция» selection (the same `PUT /product-selection` the selectors use), then opens the gate, opens
the block and its ancestors, scrolls to it and moves focus there.

### Unavailable addresses (this build)

| Goal | Level | Gate | Block | Step | Why |
|---|---|---|---|---|---|
| `business` | Компания | Gate 0 | Текущие результаты | Подтвердить точку отсчёта | В Gate 0 нет блока «Текущие результаты»: исходные показатели ещё не перенесены. |
| `tracking` | Продукт/Услуга | Gate 2 | Общий счётчик или пиксель | Сверить событие GA4 или Meta | Продуктовых проверок GA4 и Meta в Gate 2 нет: шаг сверяется только во внешнем сервисе. |
| `direct` | Продукт/Услуга | Gate 3 | Поиск | Собрать поисковую кампанию | Блок «Поиск» (сборка поисковой кампании) в Gate 3 ещё не перенесён. |
| `direct` | Продукт/Услуга | Gate 4 | Оценка и оптимизация | Проверить готовность учёта | Блоки «Оценки и оптимизации» (Настройка отчётности, импорт, сравнение периодов) ещё не перенесены. |
| `direct` | Продукт/Услуга | Gate 5 | Стратегия и прогнозирование | Получить допуск Aladdin | Продуктовый раздел Gate 5 «Стратегия и прогнозирование» ещё не перенесён. |
| `direct` | Продукт/Услуга | Gate 3 | Яндекс Директ → Поиск | Подтвердить запуск во внешнем кабинете | Блок «Яндекс Директ → Поиск» в Gate 3 ещё не перенесён: сопровождать запуск во внешнем кабинете негде. |
| `direct` | Продукт/Услуга | Gate 4 | Поиск → Импорт отчёта | Загрузить первый отчёт | Импорт отчёта Поиска в Gate 4 ещё не перенесён. |
| `rsya` | Продукт/Услуга | Gate 3 | РСЯ | Собрать кампанию в РСЯ | Блок «РСЯ» в Gate 3 ещё не перенесён. |
| `rsya` | Продукт/Услуга | Gate 3 | Ретаргетинг | Отделить возврат посетителей | Блок «Ретаргетинг» продукта в Gate 3 ещё не перенесён. |
| `gsearch` | Продукт/Услуга | Gate 3 | Внешний Google Ads | Собрать поисковую кампанию | В GURU нет блока сопровождения Google Ads: кампания собирается во внешнем кабинете. |
| `display` | Продукт/Услуга | Gate 3 | Внешний Google Ads | Собрать баннерную кампанию | В GURU нет блока сопровождения Google Ads: кампания собирается во внешнем кабинете. |
| `gyoutube` | Продукт/Услуга | Gate 3 | Внешний Google Ads | Собрать видеокампанию | В GURU нет блока сопровождения Google Ads: кампания собирается во внешнем кабинете. |
| `vkads` | Продукт/Услуга | Gate 3 | VK Реклама | Настроить цель и аудиторию | Блок «VK Реклама» продукта в Gate 3 ещё не перенесён. |
| `vkads` | Продукт/Услуга | Gate 3 | VK Реклама | Подготовить креатив и бюджет | Блок «VK Реклама» продукта в Gate 3 ещё не перенесён. |
| `vkads` | Продукт/Услуга | Gate 3 | Внешний VK Реклама | Подтвердить запуск в кабинете | В GURU нет блока сопровождения запуска в кабинете VK Рекламы. |
| `tgads` | Продукт/Услуга | Gate 3 | Telegram Ads | Подготовить объект и сообщение | Блок «Telegram Ads» продукта в Gate 3 ещё не перенесён. |
| `tgads` | Продукт/Услуга | Gate 3 | Telegram Ads | Проверить параметры запуска | Блок «Telegram Ads» продукта в Gate 3 ещё не перенесён. |
| `tgads` | Продукт/Услуга | Gate 3 | Внешний Telegram Ads | Подтвердить запуск | В GURU нет блока сопровождения запуска в кабинете Telegram Ads. |
| `meta` | Продукт/Услуга | Gate 3 | Meta Ads | Собрать кампанию | Блок «Meta Ads» продукта в Gate 3 ещё не перенесён. |
| `meta` | Продукт/Услуга | Gate 3 | Meta Ads | Проверить трекинг и настройки | Блок «Meta Ads» продукта в Gate 3 ещё не перенесён. |
| `meta` | Продукт/Услуга | Gate 3 | Внешний кабинет Meta Ads | Подтвердить запуск | В GURU нет блока сопровождения запуска в кабинете Meta Ads. |
| `mail` | Компания | Gate 4 | Оценка и оптимизация | Импортировать отчёт рассылки | Импорт отчётов в Gate 4 («Импортировать отчёт») ещё не перенесён. |
| `mail` | Продукт/Услуга | Gate 3 | Внешний сервис рассылок | Подтвердить подготовку писем и триггера | В GURU нет блока сопровождения внешнего сервиса рассылок. |
| `loyalty` | Компания | Gate 6 | Журнал и выводы | Подтвердить выполнение и результат | Раздел «Журнал и выводы» в Gate 6 ещё не перенесён. |
| `results` | Компания | Gate 4 | Платформа и инструмент → Импортировать отчёт | Подтвердить источник и период | Импорт отчётов в Gate 4 («Импортировать отчёт») ещё не перенесён. |
| `results` | Компания | Gate 4 | Фактические результаты | Сверить фактические показатели | Блок «Фактические результаты» в Gate 4 ещё не перенесён (появляется после импорта отчётов). |
| `results` | Компания | Gate 6 | Эффективность и факторы | Подготовить сводку по каналам | Раздел «Эффективность и факторы» в Gate 6 ещё не перенесён. |
| `results` | Продукт/Услуга | Gate 3 | План выбранного инструмента | Утвердить план | План выбранного инструмента (редактор плана кампании) в Gate 3 ещё не перенесён. |
| `results` | Продукт/Услуга | Gate 4 | Импортировать отчёт | Подтвердить отчёт по продукту | Импорт отчётов в Gate 4 («Импортировать отчёт») ещё не перенесён. |
| `results` | Продукт/Услуга | Gate 4 | План, факт и отклонение | Сравнить план и факт | Блок «План, факт и отклонение» в Gate 4 ещё не перенесён. |
| `optimization` | Компания | Gate 4 | План, факт и отклонение → ИИ · Анализ и оптимизация | Найти значимые отклонения | Блок «План, факт и отклонение» в Gate 4 ещё не перенесён. |
| `optimization` | Продукт/Услуга | Gate 4 | Отчёт и рекомендации | Выявить узкое место и сформулировать одну гипотезу | Блок «Отчёт и рекомендации» в Gate 4 ещё не перенесён. |
| `optimization` | Продукт/Услуга | Gate 4 | Оценка и оптимизация | Сравнить сопоставимые периоды | Блоки «Оценки и оптимизации» (Настройка отчётности, импорт, сравнение периодов) ещё не перенесены. |
| `strategy` | Компания | Gate 4 | Фактические результаты | Сверить подтверждённые факты | Блок «Фактические результаты» в Gate 4 ещё не перенесён (появляется после импорта отчётов). |
| `strategy` | Продукт/Услуга | Gate 4 | Оценка и оптимизация | Проверить готовность измерения | Блоки «Оценки и оптимизации» (Настройка отчётности, импорт, сравнение периодов) ещё не перенесены. |
| `strategy` | Продукт/Услуга | Gate 5 | Стратегия и прогнозирование | Сверить прогноз и допуск | Продуктовый раздел Gate 5 «Стратегия и прогнозирование» ещё не перенесён. |
| `calendar` | Компания | Gate 6 | Журнал и выводы | Сформировать отчёт за период | Раздел «Журнал и выводы» в Gate 6 ещё не перенесён. |
| `calendar` | Продукт/Услуга | Gate 4 | Фактические результаты | Подтвердить факты по выбранному продукту | Блок «Фактические результаты» в Gate 4 ещё не перенесён (появляется после импорта отчётов). |
| `calendar` | Продукт/Услуга | Gate 6 | План, прогноз и факт | Сверить план, прогноз и факт | Раздел «План, прогноз и факт» в Gate 6 ещё не перенесён. |
| `calendar` | Продукт/Услуга | Gate 6 | Журнал и выводы | Зафиксировать следующее действие | Раздел «Журнал и выводы» в Gate 6 ещё не перенесён. |

## Readiness of a step

Only the source statuses count — the same unit statuses the sidebar uses (`gates::collect`, shared by
`GET /sidebar` and `GET /navigator`), plus the Gate 0 USP block and «Сравнение проектов · Компания» (statuses that
exist but are not always counted). Opening, viewing or rendering a step confirms nothing.

- **Done** («Выполнено»): every source unit is «Готово» or «Не требуется» («Не учитывать» on a card is «Не
  требуется»).
- **Open**: has a source status and is not done — a required step.
- **No source** («Без статуса»): `Block`, `SourceGate`, or a unit absent in this context. Shown and linked, **not
  counted and not blocking** (a diagnosed gap; no new domain status is invented). External steps fall here unless
  they map to a unit.
- **Unavailable**: `Missing` — shown with its reason, never counted, never done, not blocking.

## Progress and passing

- «Выполнено X из Y»: X = done steps, Y = steps with a source status (done + open); the bar is round(100·X/Y).
- The **current** step is the first open step. The viewed step may be any step up to it; «Далее ▶» stops at it
  («Сначала выполните текущий шаг»); the list «Маршрут цели» shows «Выполнено / Текущий / Осталось» (and
  «Недоступно» / «Без статуса»), future steps visible but not selectable. The gate menu is never restricted.
- «Маршрут завершён» when there is at least one step with a status and none is open; then «Выбрать следующую цель».
  No automatic switch.
- Repeated visits of a gate keep the catalog order.

## UI

Panel «Навигатор» (`navigator-panel.tsx`):

1. Form «Выбор маршрута»: «Направление» → «Цель» (that direction's goals, subgroups as `<optgroup>`) → «Уровень»
   («Компания» / «Продукт/Услуга») → «Продукт или услуга» (product level only; the project catalog; an empty catalog
   shows «В каталоге проекта пока нет продуктов и услуг…» with «Открыть каталог продуктов» and blocks the launch) →
   the level's result → «Открыть маршрут» (enabled when the applicable fields are filled). A new direction clears goal,
   level and product; a new goal clears level and product; «Компания» drops the product. Editing the form never resets
   progress. «Вернуться к текущей цели» when a route is active.
2. Active route: direction, goal, «Уровень: …», the product; «Маршрут завершён»; «Шаг N из M» + list status; gate,
   source status, «Внешний шаг»; the step title as the link (→ opens the block); «Блок: …», «Проверка: …»; the
   unavailable reason or «Без статуса источника…»; «Исходный гейт» chooser for `SourceGate`; «Выполнено X из Y» + bar;
   ◀ Назад / Далее ▶ / К текущему; «Маршрут цели»; «Что требует доработки»; «Как считается готовность»; «Сменить
   цель». One active route per project.
3. «Быстрые маршруты» (collapsed): «Компания целиком», «Продукт или услуга целиком», «Запуск поисковой кампании в
   Яндекс Директе». The third opens the catalog route `direct` at the product level (the same route and state, not a
   second passage).

### UI state

`localStorage["guru.navigator.v1:<projectId>"]`: the view, the form, the active route `{goal, level, productId}`, the
viewed step per route context `goal:level[:productId]`, the viewed quick step per `company` / `product:<id>`, the
quick product. Written only by user actions (never on render); progress is never stored — it is re-read from the
sources on every load and after every saved change (the query lives under the project key, invalidated by every
autosave).

## Quick routes

Legacy `nowGuideScopeModel` / `nowGuideRender` (live 2.3.526):

- **«Компания целиком»** — the sidebar's company steps gate by gate (00 «Sidebar block lists»); **«Продукт или услуга
  целиком»** — the chosen product's units (Gate 0 product block, Gate 1 page / demand / comparison / unit economics,
  the six Gate 2 product services, the five Gate 5 stages).
- Texts: area («Компания» / product name), current step title (link), «Шаг N из M», status; «Выполнено N из M · X%» +
  bar (X = round(100·N/M), «Готово» and «Не требуется» count); «Все шаги области выполнены» or «Gate N · Название»;
  «Как считается готовность» → «Выполнено: «Готово» и «Не требуется». Порядковый номер шага не участвует в проценте.
  Взвешенная готовность к запуску по предполётным шагам этой области: X% — промежуточные статусы учитываются
  частично.» (the sidebar formula over the Gate 0–2 steps); «Следующее действие» + the first step not done →;
  ◀ Назад / Далее ▶ (free) / К текущему (back to the first step not done); «Вне расчёта: N» — «Смешанные блоки или
  неоднозначная принадлежность. Исходные связи сохранены.» with «Gate N · Название» per unit (legacy printed raw ids).
- The current step is the remembered one while it is on the path, else the first step not done. Clicking a step in the
  sidebar's gate list makes it the current step of «Компания целиком».
- Gaps vs live: Gate 3 has no units yet, so the company path has 48 steps on an empty project (live: 61 on the test
  project — Gate 3's 13 company blocks); the per-block «Что мешает готовности · Не хватает:» / «Что заполнить» lists
  (legacy `nowGuideMissingDetails`, field-level deep links) are not ported; the legacy 12-step `search-launch` route
  is replaced by the catalog's «Яндекс Директ · Поиск» product route, as the spec requires.
- Live verification: the live site asked for its access code in a fresh browser tab, which the agent may not enter;
  the texts above come from the legacy source (`now-guide.js`).

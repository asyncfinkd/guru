# Live legacy inventory — what the site actually shows

Checked against the live legacy site (guru-platform-navy.vercel.app, build **2.3.526**) on 2026-12-05, with a test project that has one category and one product. **This list is the porting checklist.** A block that is on the live site must be in the rewrite (or be listed under «Dropped on purpose»), and it must be ported as the live site shows it, not as an older `app.js` definition.

Rule (see memory «Legacy: live version first»): before porting a block, open it on the live site, find the override that draws it last, port that.

Legend for **Rewrite**: ✅ done · 🟡 in progress · ⬜ not started.
**Doc**: where the behaviour is described; **gap** = the doc misses what the live site shows and must be written before coding.

---

## Cross-cutting (every page)

| Live element | Rewrite | Doc | Notes |
|---|---|---|---|
| Sidebar gate list «N. Название · K блоков, прогресс X%» with a disclosure per gate listing its blocks (deep links) | 🟡 counts, progress and the Компания-scope lists with deep links ✅ (Gates 0–2, 4, 5, Reports); Gate 3 (not ported) shows no count; Gate 2 counts Метрика as the live units «счётчик» / «конверсионная цель» (14 company units, as live); product-scope lists come with the navigator | 00 «Gate progress in the sidebar», «Sidebar block lists» | Block list per gate = the navigator's steps of that gate. |
| **«Навигатор»** panel: scope Компания / Продукт-Услуга; route «Запуск поисковой кампании в Яндекс Директе»; «Шаг N из 61»; status; «Выполнено N из 61 · X%» bar; «Что мешает готовности · Не хватает:» (deep links to the field); «Как считается готовность» («Выполнено: «Готово» и «Не требуется». Порядковый номер шага не участвует в проценте…»); «Следующее действие»; ◀ Назад / Далее ▶ / К текущему; «Вне расчёта: N» (blocks with mixed ownership, listed) | 🟡 rebuilt per the approved spec (navigator-spec.md): goal catalog 3 / 38 / 76 / 230 with form, active route, gating, «Что требует доработки», deep links ✅; «Быстрые маршруты» Компания целиком / Продукт или услуга целиком (Шаг N из M, Выполнено N из M · X%, «Как считается готовность», «Следующее действие», ◀ / ▶ / К текущему, «Вне расчёта», sidebar click → current step) ✅; the Direct quick route = catalog route `direct` (product) ✅. Gaps: «Что мешает готовности · Не хватает:» field lists ⬜; company path 48 steps on an empty project (Gate 3 has no units yet; live 61); 40 step destinations not in this build (05 «Unavailable addresses») | 05-navigator.md, navigator-spec.md, 00 «Readiness and the Сейчас guide» | `GET /api/projects/{id}/navigator`; statuses from the sidebar units. |
| «+ Новая задача» (quick task from any page → journal) | ✅ | 03 «Task journal · Adding» | Composer in the sidebar; opens «Новые» on the journal. |
| Gate header: «Экспорт структуры и контента», «Экспорт всего проекта» | ⬜ | 03 Export | |
| Product selector «Для какой категории…» / «Для какого продукта…», filters Все / Заполнены / Не заполнены, breadcrumb «Проект → Категория → Продукт» (Gates 2, 3) | ✅ Gates 0, 1 (one shared picker; Gate 1 suffix «✓ Заполнен» / «Не заполнен») · ⬜ others | 00 | Gate 4 uses a product-only selector «Для какого продукта / услуги оцениваем трафик?» (✅). |
| «Автосохранение локально» / «Сохранено локально: HH:MM» | n/a | — | Server autosave; we show our own save state. |
| «Ранее сохранённые разделы · N карточек» (archive of retired cards; Gates 2) | ✅ Gate 2 company | 01 «Gate 2 · Status of the port» | Read-only static archive; see the Gate 2 rows. |

## Project passport (outside the gates)

| Live element | Rewrite | Doc |
|---|---|---|
| Компания facts, Ассортимент (categories, products with type, category) | ✅ | 01 «Project passport» |
| **Подключение источников данных**: Яндекс Вебмастер / Метрика / Вордстат / Директ — «Подключить», «Как предоставить доступ», «Подробности»; «Укажите адрес сайта проекта.» | 🟡 cards, guides with the project site / counter, «Подробности»; connecting (OAuth, tokens, API checks) ⬜ | 01 «Project passport» item 3 |
| **Показатели проекта**: «Период оценки» (Дата изменений; Продолжительность 7/14/28/Своя with purposes «Оперативный контроль», «Промежуточная оценка», «Основной период оценки», «При недостаточной статистике или длительном цикле продаж»; «Уточнить периоды и методология» with manual dates and «Восстановить автоматические даты»); «Исходный период / Период оценки»; per metric: Исходные / Текущие / Динамика with «Ожидаемый источник» (Трафик · визиты, Посетители — Метрика; Показы / Клики · органический поиск — Вебмастер; …) | 🟡 periods per scope (company, category page, product), metric rows with expected sources and why values are missing; figures wait for the data sources | 01 «Project passport · Показатели проекта», 00 «Before / after periods» |
| Per category: «Показатели страницы категории»; «Открыть стратегию в Gate 0 →» | ✅ category scopes (the Gate 0 link ends the page) | 01 «Project passport · Показатели проекта» |

---

## Gate 0 · Точка отсчёта

| Scope | Live block | Rewrite | Doc |
|---|---|---|---|
| Company | Стратегическая основа · Компания | ✅ | 01 |
| Company | Базовые сведения · Компания | ✅ | 01 |
| Company | Цель проекта и ограничения · Компания | ✅ | 01 |
| Company | Цель бренда · Компания | ✅ | 01 |
| Company | Сегментация · Компания | ✅ | 01 |
| Company | Позиционирование · Компания | ✅ | 01 |
| Company | УТП · Компания | ✅ | 01 |
| Company | Оффер и CTA · Компания | ✅ (version history of the offer and each CTA in «Стратегическая основа · Компания» step 6 ✅) | 01 |
| Company | Фундамент ключевых слов · Компания | ✅ (Импорт CSV/XLS/XLSX ✅, every sheet; imported metric columns ⬜; no Wordstat control on this block live) | 01 |
| Company | Текущее состояние маркетинговой системы · Компания (Платформа with Интент/Источник, Инфраструктура, Каналы) | ✅ | 01 |
| Product | Продукт, сегмент и задача клиента · Продукт/Услуга | ✅ | 01 |

## Gate 1 · Аналитика

Details of every block: [01-gates-0-2.md «Gate 1»](01-gates-0-2.md#gate-1--аналитика-analytics).

| Scope | Live block | Rewrite | Doc |
|---|---|---|---|
| Company | Стратегическая основа · Компания (same panel as Gate 0; links open Gate 0) | ✅ | 01 |
| Company | Спрос · Компания | ✅ | 01 «Спрос · Компания» |
| Company | Сравнение проектов · Компания (SERP marking per query, competitors, relevance) | ✅ (own column's snippet title/description wait for the Gate 1 «Главная» card) | 01 «Сравнение проектов · Компания» |
| Company | Целевая аудитория · Компания | ✅ (campaign links to a portrait come with Gate 3 launch campaigns) | 01 «Целевая аудитория · Компания» |
| Company | Структура сайта — аудит · Компания (17 page cards) | 🟡 header, decisions, «Главная», «Каталог (хаб)», «Категории», «Страница блога», «О нас», «Доставка / гарантии», «Контакты», «Публичная оферта», «Условия возврата», «Политика ПД», «Согласие на обработку ПД», «Пользовательское соглашение», «Cookie-баннер» (plan; its site check comes with Gate 2), «Хедер», «Футер», «Thank you page», «404», «Лендинг» done (all cards), company and product CTA pickers, Tilda codes ✎, «Семантика страницы» and image upload done | 01 «Структура сайта — аудит» |
| Product | Стратегическая основа · Продукт/Услуга | ✅ | 01 «Стратегическая основа · Продукт» — the Gate 0 panel, reused |
| Product | Карточка товара · Продукт/Услуга (goods) / Страница услуги · Продукт/Услуга (services) | ✅ Карточка товара: Add, 8 sections + semantics/heading/SEO with texts, decisions, statuses, path, final CTA form, product CTA picker, Tilda ✎, photos, delivery conditions, review cards, «Скопировать из карточки», card decision done, every section drawn as the live site-like page (frame, in-place fields, captions, buttons, photo tiles, cards, centred form) (Карточка товара ✅); Страница услуги: Add, page row, 9 sections + semantics/heading/SEO, flags, card decision done ✅ | 01 «Карточка товара» |
| Product | Спрос, ценность, позиционирование · Продукт/Услуга («0 из 3 блоков готово»; «Семантика и спрос» workspace) | 🟡 header/status, one phrase list with sources, metrics, JTBD tabs and moves (incl. «Компания»), relevance, sort, search, export, copy, totals and benchmarks done; «Импорт CSV/XLS/XLSX с метриками» (last import, «Не сопоставлено») and «Кандидаты из карточки» (generate, add, export, import) done; duplicate decisions n/a (one assignment per phrase) | 01 «Product demand workspace» — gap: the other two sub-blocks, verify with data |
| Product | Сравнение проектов · Продукт/Услуга («0/0 ответов прямых конкурентов · N колонок», criteria) | 🟡 search guide, form with reuse, competitors, «Запросы и релевантность», comparison grid, criteria, status done; photo upload ⬜ | 01 «Competitor comparison per product» |
| Product | Юнит-экономика · Продукт/Услуга («N из M направлений · … готово», «Показать все направления», «Источники выбранного продукта») | ✅ calculator (sections 1–5, server-saved), status, directions, sources; «Допустимый CPA» shows «Не указано» until the forecast is ported; «ИИ · Помочь заполнить» dropped |
| — | «SEO-аудит» roll-up (in older docs) | — | **Not a block on live 2.3.526** — check where it lives before porting. |

## Gate 2 · Готовность к трафику

Header «Техническая основа компании · N из 14 блоков готово · X%». Company services are grouped.

| Scope | Live block / group | Steps shown | Rewrite | Doc |
|---|---|---|---|---|
| Company | Домен и HTTPS | | ✅ | 01 |
| Company | **Яндекс** group «Аналитика, поиск, карты и реклама · N из 4 разделов»: Яндекс Метрика · счётчик; Яндекс Метрика · конверсионная цель; Яндекс Вебмастер; Яндекс Бизнес; Яндекс Директ · кабинет | | 🟡 Яндекс Бизнес ✅ (steps, «Готово», Gate 0 «Яндекс Карты · Карточка организации»); Директ · кабинет ✅ (1.1 / 1.2 with the live Markdown guides, «Готово» / «Требует проверки» / «Проблема»); Яндекс Метрика · Компания ✅ (live 2.3.526 shows one block «Яндекс Метрика · Компания» with 4 sections, 26 steps, guides, «Подтвердить сверку» / «Не требуется», «Требует повторной проверки»; saved values 1.2 / 2.2 / 2.3 / 2.4, the 1.4 counter check and the fingerprint recheck ✅; «счётчик» and «конверсионная цель» are its two sidebar / navigator units, counted and linked as on live ✅; platform, goal registry ⬜); group sub-headings and «N из 4 разделов» ✅; Вебмастер · Компания 🟡 (5 steps in 3 sections, 1.1 / 1.2 observation marks with the address fingerprint, «Не требуется», «Страницы без опубликованного URL» ✅; OAuth / API and the automatic checks 2.1 / 2.2 / 3.4 ⬜); «Проверить Яндекс» ⬜ | 01 |
| Company | **VK** group «0 из 26 шагов · 0 из 2 разделов» | 26 | ✅ sections, 26 steps, live guides, three-way review, group header, saved values (кабинет, пиксель, каталог), fingerprints, step order, catalog / pixel cascades; community candidate and the ads final verification ⬜ | 01 «VK» |
| Company | Telegram Ads · кабинет | 4 | ✅ steps, «Готово», Gate 0 «Не требуется»; «Изменить» (step editor) ⬜ | 01 «Gate 2 · Status of the port» |
| Company | Meta Ads · кабинет и пиксель | 4 | ✅ (as Telegram Ads) | 01 «Gate 2 · Status of the port» |
| Company | **Google** group «Готово N из 3 сервисов»: Google Analytics 4; Google Search Console; Google Ads · конверсии | | ✅ sections, steps, «Готово», group summary; «Изменить» and «Связанные настройки» ⬜ | 01 |
| Company | Приём заявок · Компания («Проверено N из 7 шагов · Укажите систему приёма заявок в Gate 0») | 7 | ✅ 3 sections, 7 steps, «Требует проверки» without the Gate 0 CRM, «Заявка получена» / «Не получена» («Проблема»); «Изменить», «Связанные настройки» ⬜ | 01 |
| Company | Юридическая защита · Компания («Проверено N из 17 шагов», «URL политики не указан») | 17 | 🟡 jurisdictions, 5 sections, requirements, document verdicts, manual confirmations, «Проверить страницы» (page HTML markers), «Страница в GURU» card links ✅; AI review, cookie plan/audit, verification summary ⬜ | 01 |
| Company | Ранее сохранённые разделы · 16 карточек | 2 section rows + 10 cards | ✅ static, as live (all «Не начато», titles only) | 01 «Gate 2 · Status of the port» |
| Company | «Технический SEO» (in older docs) | | — | **Not a company block on live** — check where it lives (site-check / Webmaster?) before porting. |
| Product | «Готовность выбранного продукта · N из 6 готово» | | ✅ | 01 «Gate 2 · Product services» |
| Product | Посадочная товара · Продукт/Услуга | 9 | ✅ route, 9 checkboxes with context-bound marks, technical guides; the audit editor of 07–09 ⬜ | 01 «Gate 2 · Product services» |
| Product | Яндекс · Продукт/Услуга «Аналитика, поиск и реклама выбранного продукта · N из 3 разделов»: Яндекс Метрика · Продукт; Яндекс Вебмастер · Продукт; Яндекс Директ · Продукт | 5 | ✅ source lines, «Подтвердить сверку» / «Проблема» with fingerprint recheck, main action, index; the goal registry ⬜ (goal steps cannot be confirmed) | 01 «Gate 2 · Product services» |
| Product | События VK Рекламы · Продукт/Услуга | 5 | ✅ four sections, «Событие VK», company pixel, «Проверка результата» with the VK instructions; the platform line ⬜ | 01 «Gate 2 · Product services» |
| Product | Сквозная проверка заявки · Продукт/Услуга | 5 | ✅ steps, «Проверка результата» Работает / Не работает, Gate 0 CRM rules | 01 «Gate 2 · Product services» |
| Product | Ранее сохранённые разделы · 6 карточек | | ✅ not rendered: live 2.3.526 shows no product archive once a product is selected (every card moves into its block); 6 cards only without a selected product, where the rewrite shows no product blocks | 01 «Gate 2 · Status of the port» |

## Gate 3 · Реализация (storage gate-4)

| Scope | Live block | Rewrite | Doc |
|---|---|---|---|
| Company | **Что мы доносим до клиента · Компания** — status «Черновик», «Выбрано N из 3»; three stages Знакомство («Первое касание · кто мы и какую ценность создаём») / Выбор («Помочь оценить предложение и перейти к действию») / Удержание («Повторный контакт · напомнить о ценности»), each a carousel of 3 variants (01 Суть бренда или продукта / 02 Через эмоцию / 03 Через аудиторию; 01 От потребности / 02 Через аргумент / 03 Через действие; 01 Новый повод / 02 Через ценность / 03 Мягкое приглашение) with Выбрать / Редактировать; «Логика формирования + Проверка и источники», «Итоговое сообщение», «Источники сообщения»; needs a current offer («Gate 0 · Оффер компании ↗») | ✅ stages, variants, «Редактировать» / «Выбрать», status and count, «Источники сообщения», «Логика формирования»: «Стратегическая основа», «Исходные данные и источники», «Сверка с 10 вопросами маркетинга» (preliminary assessment), «Методологическая основа»; «Смысловая основа и согласование» (draft / approval), the formal draft check, the «Источник» select, staleness and editor autosave ⬜; «Сверить с ИИ» dropped | 02 «Что мы доносим до клиента · Компания» |
| Company | PR-публикации · Сервис требует выбора | ✅ card, «Сервис» field (the title follows it), status, Gate 0 visibility and «Не требуется»; placed as live: «Открыть инструмент» docks it under a planned activity of «Контент-план · Компания» | 02 «Company 5A tools» |
| Company | Статьи / кейсы · Tilda Потоки | ✅ card, «Не начато», «Открыть исполнитель» → Gate 0; progress from the Gate 0 «Портфолио / кейсы» page ⬜ (not ported); placed as live: «Блог / SEO-статья · Инструменты реализации» under «Контент-план · Компания» | 02 «Company 5A tools» |
| Company | Блог · Компания (live: inside «Контент-план · Компания» → «Блог / SEO-статья · Инструменты реализации») — «N статей · архитектура хаба и шаблон», «Статьи блога», «+ Добавить статью», the article page model | ✅ articles, page model editor with preview / mobile, TOC, FAQ, visual blocks, cover / photo upload, settings, product links, status; placed inside the plan as live; the product scope, «Подготовить статью» from an idea, Gate 1 `card-25` extra pages and the hub feed ⬜ | 02 «Блог · Компания» |
| Company | Письма о брошенной корзине · Внешний сервис - требует выбора | ✅ card, «Сервис» field (the title follows it), status, Gate 0 visibility and «Не требуется»; placed as live: «Открыть инструмент» docks it under a planned activity of «Контент-план · Компания» | 02 «Company 5A tools» |
| Company | Email-рассылки · Unisender | ✅ card, status, Gate 0 visibility and «Не требуется»; placed as live: «Открыть инструмент» docks it under a planned activity of «Контент-план · Компания» | 02 «Company 5A tools» |
| Company | Реферальная программа · Промокоды Tilda | ✅ card, status, Gate 0 visibility and «Не требуется»; placed as live: «Открыть инструмент» docks it under a planned activity of «Контент-план · Компания» | 02 «Company 5A tools» |
| Company | Программа лояльности · Внешний сервис - требует выбора | ✅ card, «Сервис» field (the title follows it), status, Gate 0 visibility and «Не требуется»; placed as live: «Открыть инструмент» docks it under a planned activity of «Контент-план · Компания» | 02 «Company 5A tools» |
| Company | Карточка организации · Яндекс Бизнес / Яндекс Карты | ✅ card, status, Gate 0 visibility and «Не требуется»; placed as live: «Рекомендации по работе с инструментами» inside «Контент-план · Компания» | 02 «Company 5A tools» |
| Company | Карточка организации · Google Business Profile | ✅ card, status, Gate 0 visibility and «Не требуется»; placed as live: «Рекомендации по работе с инструментами» inside «Контент-план · Компания» | 02 «Company 5A tools» |
| Company | Онлайн-чат · JivoChat (виджет Tilda) | ✅ card, status, Gate 0 visibility and «Не требуется»; placed as live: «Рекомендации по работе с инструментами» inside «Контент-план · Компания» | 02 «Company 5A tools» |
| Company | Онлайн-оплата · ЮKassa / CloudPayments / Т-Банк / Робокасса | ✅ card, status, Gate 0 visibility and «Не требуется»; placed as live: «Рекомендации по работе с инструментами» inside «Контент-план · Компания» | 02 «Company 5A tools» |
| Company | Сбор отзывов · Яндекс Отзывы и Яндекс Карты | ✅ card, status, Gate 0 visibility and «Не требуется»; placed as live: «Рекомендации по работе с инструментами» inside «Контент-план · Компания» | 02 «Company 5A tools» |
| Company | Контент-план · Компания «Единый план продвижения» — period, «Приоритеты продвижения», «Состав базового плана», «Базовая норма», directions Знакомство / Выбор / Удержание with formats and activities, «Запланировать», activity cards, «Открыть инструмент», blog group under the plan | ✅ all of it except: AI «Сформировать идею» (dropped) and everything on format ideas, paid campaign editors, the legacy main-ad default, publications («Опубликовано»), product progress | 02 «Контент-план · Компания» |
| Company | Визуализация идей контент-плана · Компания — «Календарь показывает запланированные активности всех приоритетов.», «N идей», «Что нужно сделать» (period · priority, «Базовая норма», «Запланировано в базовом объёме», «Формат / активность» table with «Период обучения / контроль», «Q4 2026 · Основные публикации 0/50», «В банке», «Форматы без использования 21», «Темы без использования 6»), «Недельный календарь идей» (week select, ← / «Текущая неделя» / →, «Все / Собственные / Платные / Внешние», «Банк идей» + Monday–Sunday) | ✅ all of it over the plan's activities and the «Блог · Компания» articles: priority shared with the plan, coverage, summary rows and control texts, quarter goal, unused lists, week navigation, kind filter, bank / days, «Открыть», «День активности», «В банк», drag and drop; «К плану и календарю ↓» enabled. ⬜ AI format ideas («N идей» stays 0), publications («Факт» «Нет данных», quarter «0/…», the unused lists always full), the marketing calendar entries, paid campaign confirmation | 02 «Визуализация идей контент-плана · Компания» |
| Company | Маркетинговый календарь событий (embedded) — quarter grid with marks, «Представление», «Показать», selected day, «Добавить действие» / «Добавить публикацию», «План периода», occasions of the quarterly catalogue with per-owner plans, official holidays, «Дополнительные настройки», «Просроченные действия», «Периоды и записи без точной даты» | 🟡 events (create, edit, statuses, yearly runs, series, linked journal task), occasions and plans, holidays, views, period note and the Gate 5 counts ✅; rule / AI suggestions, content-plan and campaign source entries, Gate 3 «Действия из календаря», event history wait for their sources | 03 «Маркетинговый календарь событий» |
| Product | Что мы доносим до клиента · Продукт/Услуга (same 3×3 model and texts; «<позиция> · Выбрано N из 3»; «Gate 0 · Оффер продукта ↗») | ✅ product selector, stages, variants, «Редактировать» / «Выбрать», status and count, «Источники сообщения» (product offer), «Логика формирования» as for the company (with the Gate 0 «Стратегическая основа · Продукт/Услуга» panel in «Стратегическая основа»); the same remaining parts ⬜ | 02 «Что мы доносим до клиента · Продукт/Услуга» |
| Product | Контент-план · Продукт/Услуга «Единый план продвижения» (own period, base, priorities; formats + «Охватная реклама» / «Перфоманс-реклама» / «Ретаргетинг»; «Продукт / Услуга · 100%»; «Платные инструменты продукта · Поиск, РСЯ, ретаргетинг»); Визуализация идей контент-плана · Продукт/Услуга | ✅ both as the company blocks over the product's own plan and message: period, base, priorities, rows, progress line, planning, cards «№N · Продукт/Услуга · …», calendar over the product's activities. ✅ «Платные инструменты продукта» shell (cards, Gate 0 subtitles, «Нет реализации»). ⬜ its РСЯ / Мастер / VK editors, product SMM publications, «Блог · Продукт/Услуга» | 02 «Контент-план · Продукт/Услуга …» |
| Product | Яндекс Директ / Поиск · Продукт/Услуга | ✅ audience segment + targeting, groups per Gate 1 JTBD (phrases, exclusions, forecast, cost statuses, risk, scenarios, desired result, minus, ads, callouts, sitelinks, fixation, duplicate, delete, launch rank), launch summary, control plan, launch checklist (16 + 9 + 12 per group, auto rows), weekly budget / target CPA, UTM, plan proposal and context. ⬜ AI prompt cards, phrase metric editing / CSV in the card, strategy + allowed CPA, plan approval | 02 «Яндекс Директ / Поиск · Продукт/Услуга» |
| Product | Яндекс Директ / РСЯ · Продукт/Услуга | ⬜ header only («Медиа · Gate 0: …», «Не начато») | 02 РСЯ build |
| Product | Яндекс Директ / Мастер кампаний · Продукт/Услуга | ⬜ header only | 02 Campaigns |
| Product | Таргет · VK Реклама · Продукт/Услуга | ⬜ header only (+ the VK paid section summary) | 02 Paid social |
| Product | **Ретаргетинг · VK Реклама · Продукт/Услуга** | ✅ static card «Нет реализации» (live has no editor) | **gap** |
| — | Telegram / Meta paid-social forms (in older docs) | — | **Not product blocks on live** — check before porting. |

## Gate 4 · Оценка и оптимизация (storage gate-5)

| Scope | Live block | Rewrite | Doc |
|---|---|---|---|
| Company | Tool groups: Google · Компания, Яндекс, Meta · Компания, ВКонтакте · Компания, Telegram · Компания, Email-рассылка · Компания, Сайт и контент · Компания, PR · Компания, Удержание и рекомендации · Компания | 🟡 groups, categories, «Яндекс Директ» (Поиск, РСЯ), tool cards with «Не загружено» and their lines, Gate 0 visibility, «Как выгрузить и импортировать отчёт» for every tool, Вебмастер «Контроль индексации и позиций» 3.1–3.3 (texts; checks disabled) ✅; the active tool (click a header; saved per project in the browser; default «Яндекс Директ → Поиск») with its full card and the Search workspace shell ✅; import («Импортировать отчёт», file inputs, «Загрузить XLSX» disabled), «Загружено», «ИИ · Анализ и оптимизация» (no AI) ⬜ | 02 «Tool catalogue», «Active tool» |
| Company | Яндекс Метрика («Не загружено»; «Сравнить страницы, визиты и выбранную цель; это измерение сайта, не отчёт рекламного кабинета.») | 🟡 card and export guide (listed after the groups) ✅; measurement ⬜ | 02 «Tool catalogue» |
| Company | Яндекс Бизнес / Карты / Отзывы — «Яндекс Бизнес: карточка организации»; Сбор отзывов — «Отзывы: проверяемые результаты организации» | 🟡 cards and export guides (after Метрика) ✅; reviews and organization data ⬜ | 02 «Tool catalogue» |
| Company + Product | Navigator blocks: Настройка отчётности, Импорт данных и снимки периодов, Рекламная оценка, Связка с бизнесом, Финансовая оценка, Журнал изменений | 🟡 all nine «Аналитические разделы» in the active card with titles, statuses (rules in domain; all «Не начато» without imports), leads, empty states, registry filters, finance KPIs and checks ✅; their data (registry, snapshots, links, journal, before/after, decisions) waits for the import pipeline ⬜ | 02 «Nine blocks», «Active tool» — **verified 2026-12-06**: all nine («0. Реестр кампаний · Компания» … «8. Финальное решение · Компания») are not on the page by default; they appear only inside the **active tool card** (the one whose header was clicked; default «Яндекс Директ → Поиск», which shows the Search workspace instead), in «Аналитические разделы» after «Импортировать отчёт», «Дополнительный импорт и история» and «История импортов», followed by «Фактические результаты», «План и прогноз», «План, факт и отклонение» |
| Product | Product-only selector «Для какого продукта / услуги оцениваем трафик?» («Направление → Товар из единого каталога Gate 0. Хранение и фильтрация — только по product_id.») | ✅ selector (option groups by category, shared selection), «Выберите продукт или услугу.», the product tool groups «… · Продукт/Услуга» and Метрика with product guides; the same gaps as the company groups | 02 «Live structure», «Tool catalogue» |

## Gate 5 · Стратегия и прогнозирование (storage gate-3)

| Scope | Live block | Rewrite | Doc |
|---|---|---|---|
| Company | **Цель и период**: «Цель не подтверждена», Цель / Целевой показатель / Период; Дата изменений, Длительность 7/14/28/Своя (1–550 дней); Исходный период / Период прогноза | ✅ (company and product; «Объект анализа» ✅) | 02 «Цель и период · Исходные показатели», «Прогноз · Продукт/Услуга» |
| Company | **Исходные показатели**: Бюджет на период, ₽; Желаемый CPL, ₽; «Кампании в реестре оценки: N»; links Паспорт проекта · Кампании · Календарь | 🟡 fields, «Желаемый CPL» from the goal, links ✅; calendar counts ✅ (03 «Gate 5 counts»); budget = the sum of the products' goal budgets for the period ✅; registry count and passport facts wait for Evaluation / passport sources (always 0 / empty) | 02 «Цель и период · Исходные показатели» |
| Company | **Прогноз Aladdin** (Целевой показатель, «Вероятность достижения цели») and **Рекомендации Aladdin** (each with Проверить / Открыть источник / Подтвердить; «Сброс подтверждений»; «Подтверждение рекомендации не означает её выполнение.») | ✅ rule-based (no AI): guidance Задать период / Уточнить бизнес-цель / Проверить измерения Паспорта / Связать факт с целью + «Уточнить дату материала» (blog), command links, «После корректировок · совместная модель», Подтвердить / Сброс (signature-bound, stored); value/probability always «Недостаточно данных» / «Не определена» (no measurement source); rules needing Evaluation / competitor research / message staleness / SMM publications never fire | 02 «Прогноз и рекомендации Aladdin · Компания» |
| Company | **После корректировок · совместная модель** | ⬜ | gap |
| Company | **Маркетинговая воронка 5A** A1–A5. Per stage: «Текущий прогноз» checklist of upstream sources (A1: Цель бренда, ЦА компании, SMM-стратегия компании, Каналы; A2: Позиционирование бренда, Оффер и CTA, Обязательные страницы сайта; A3: Сравнение проектов · Компания, Блок доверия на сайте, Фундамент ключевых слов; A4: Яндекс Метрика · Компания, Юридические страницы; A5: подтверждённые инструменты), «Показатели» (A1 Показы, Расходы; A2 Клики, CPC, CTR; A3 Заявки, Клик → заявка, CPL; A4 Продажи, CPA, Выручка, Прибыль; A5 Реферальные продажи, Повторные покупки) with the «what data is needed» texts, «Рекомендации Aladdin», «После корректировок» (Изменение) | 🟡 checklist ✅ (real source statuses, facts, order, stage status, links; feeds the sidebar's Gate 5 company steps), «Показатели» rail ✅ (always «Недостаточно данных»: no measurement source ported); per-stage «Рекомендации Aladdin» / «После корректировок» ✅ (02 «Прогноз и рекомендации Aladdin · Компания»); «Платформа» page statuses and SMM-стратегия not in the rewrite (always «Требует проверки», as live) | 02 «Маркетинговая воронка 5A · Компания» |
| Company | Цикл обучения («Выберите продукт: цикл обучения ведётся по продукту.») | ✅ | 02 «Цикл обучения · Продукт/Услуга» |
| Company | Прогноз и факт («Нет сохранённых прогнозов.») | ✅ empty as live without data; its sources (measured confirm snapshot, Gate 6 report forecasts, Gate 3 approved plan) are not ported | 02 «Прогноз и факт» |
| Company | Источники (BlackRock · Aladdin Risk · Яндекс · Прогноз бюджета, the page's links with their gate, «gate8-evidence-model-v3.2 · клиентский путь 5A») | ✅ (rewrite gates and targets: links sharing a page show once) | 02 «Источники» |
| Product | «Объект анализа» → product: Цель и период, Исходные показатели (budget from the product goal; «Кампании в реестре оценки: 0 · группы Поиска: закреплено 0, в черновике 0»; + CPC, Юнит-экономика) | 🟡 ✅ except the registry / Search group counts (0 until Evaluation and Директ Поиск feed them) | 02 «Прогноз · Продукт/Услуга» |
| Product | Узнал / Понравился / Изучает / Покупает / Рекомендует · Продукт/Услуга: checklist (Сегмент ЦА, JTBD, Каналы привлечения, Медийная реклама, SMM и посевы · Позиционирование, УТП, Оффер и CTA, Мини-версия поисковой выдачи · Сравнение с конкурентами, Спрос / ключевые слова · Посадочная страница, Доставка и оплата, Яндекс Метрика · Продукт, Кампании продукта · —), rail, «Рекомендации Aladdin» (+ Указать бюджет периода, Уточнить …), Подтвердить / Сброс | 🟡 ✅; campaign items always open (Gate 3 product campaigns not ported); demand observations fact and the Метрика card gap not ported; the sidebar's product steps stay «Product 5A journey» | 02 «Прогноз · Продукт/Услуга» |
| Product | Цикл обучения: 1. Фиксация до запуска · 2. Журнал исполнения · 3–5. Разбор, обновление, решение · Закрыть цикл · 6. База знаний | 🟡 ✅ (locks, journal, review, close, knowledge, priors from closed cycles); Aladdin's impressions / average check / derived volumes and the Директ report facts wait for Evaluation snapshots | 02 «Цикл обучения · Продукт/Услуга» |

## Gate 6 · Отчёты и журнал выполнения (storage gate-7; legacy shows 8)

| Scope | Live block | Rewrite | Doc |
|---|---|---|---|
| Company | Точка отсчёта (снимок, «Зафиксировать точку отсчёта», «Текущая цель», «Показатели в Паспорте проекта →») | 🟡 checkpoints (name, goal, Gate 2 company readiness), «Нет снимка» / «Зафиксировано», «Текущая цель» and its source, versions, «Предыдущая версия содержит те же данные.», links ✅; fact / plan / forecast / strategy / economics parts of a snapshot wait for their sources ⬜ | 03 «Точка отсчёта (live 2.3.526)» |
| Company | История развития · Динамика результатов · План, прогноз и факт · Эффективность и факторы · Журнал и выводы (Отчёт PDF / CSV) | ⬜ not thin: История needs a dated event log (goal edits, task created/completed, checkpoints, imports, calendar, forecasts); the others read Evaluation facts and saved forecasts. Empty-state texts recorded in 03 | 03 «Report panel» |
| Company | Все задачи проекта: «+ Добавить задачу», «N задач · готово X%», PDF/CSV; Новые / Регулярные задачи / В работе / Готово · Компания (each «N · Открыть ↓») | 🟡 list, add (also recurring), title / date / result, statuses, recurring completion, drag order, delete, counts, PDF/CSV, sidebar units ✅; «Источник измеренного результата» (needs Evaluation) ⬜ | 03 «Task journal» |
| Product | Same report for the selected product («Выберите продукт или услугу из Паспорта проекта.») | ⬜ | 03 |

---

## Dropped on purpose

- AI generation («Сгенерировать варианты с ИИ», «ИИ · Помочь заполнить», «Учитывать раздел при генерации ИИ») — AI is not part of the new product (PLAN Day 0). The fields stay; the AI buttons do not.
- Legacy debug lines («Единый company-only источник: …»).
- Local-mode banners («Локальный режим · данные в этом браузере», build number).

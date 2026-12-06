# Gates 3–5: Implementation, Evaluation, Forecasting

Displayed 3 = storage `gate-4`; displayed 4 = storage `gate-5`; displayed 5 = storage `gate-3` (+ alias `gate-8`). See [00-gates-overview.md](00-gates-overview.md).

---

## Gate 3 · Реализация (Implementation) — storage `gate-4`

**Question answered:** turn the strategy into launch-ready messages, content and campaigns per 5A stage, then confirm «can we go to paid traffic».

### Live structure (2.3.526) — port this; the numbered list below is an older description
- Company («Общая стратегическая основа проекта — без привязки к конкретному продукту или кампании.»): **Что мы доносим до клиента · Компания** — status «Черновик», «Выбрано N из 3», «Логика формирования + Проверка и источники», «Итоговое сообщение», «Источники сообщения», needs a current offer («Gate 0 · Оффер компании ↗»); three stages, each a carousel of three variants with Выбрать / Редактировать («Свайп / ← →»): Этап 01 Знакомство «Первое касание · кто мы и какую ценность создаём» (01 Суть бренда или продукта, 02 Через эмоцию, 03 Через аудиторию) · Этап 02 Выбор «Помочь оценить предложение и перейти к действию» (01 От потребности, 02 Через аргумент, 03 Через действие) · Этап 03 Удержание «Повторный контакт · напомнить о ценности» (01 Новый повод, 02 Через ценность, 03 Мягкое приглашение). AI generation is dropped.
- Company 5A tools as separate blocks: PR-публикации · Сервис требует выбора; Статьи / кейсы · Tilda Потоки; Блог; Письма о брошенной корзине · Внешний сервис - требует выбора; Email-рассылки · Unisender; Реферальная программа · Промокоды Tilda; Программа лояльности · Внешний сервис - требует выбора; Карточка организации · Яндекс Бизнес / Яндекс Карты; Карточка организации · Google Business Profile; Онлайн-чат · JivoChat (виджет Tilda); Онлайн-оплата · ЮKassa / CloudPayments / Т-Банк / Робокасса; Сбор отзывов · Яндекс Отзывы и Яндекс Карты.
- Контент-план · Компания «Единый план продвижения»; Визуализация идей контент-плана · Компания; Маркетинговый календарь событий (embedded).
- Product («Селектор и стратегическая основа относятся к выбранной позиции каталога.»): Что мы доносим до клиента · Продукт/Услуга (same model, «Gate 0 · Оффер продукта ↗»); Контент-план · Продукт/Услуга; Визуализация идей контент-плана · Продукт/Услуга; Яндекс Директ / Поиск; Яндекс Директ / РСЯ; Яндекс Директ / Мастер кампаний; Таргет · VK Реклама; **Ретаргетинг · VK Реклама** (not described below — write it before porting). Telegram / Meta paid-social forms are not product blocks on live.
- Inventory: [04-live-inventory.md](04-live-inventory.md).

### Что мы доносим до клиента · Компания (live 2.3.526)
Storage: `implementation_messages` (project, scope `company` | `product:<uuid>`, stage, three variant texts, chosen slot). Domain: `crates/domain::implementation_message`. The product block: «Что мы доносим до клиента · Продукт/Услуга» below.
- **Stages** (keys `discover` / `consider` / `return`), each with three variant slots and the labels listed above. An empty slot shows «Формулировка пока не задана».
- **«Редактировать»** opens an editor under the stage (one editor at a time): «Текст варианта» (maxlength 240, counter «N / 240»), «Применить вариант», «Закрыть». The text is trimmed; empty → refused; > 240 characters → refused; the same text is a no-op. Editing a chosen variant keeps the choice. Applying closes the editor.
- **«Выбрать»** (disabled while the slot has no text) chooses the variant for its stage; on the chosen card it reads «Снять выбор» and clears the choice. The card status reads «Выбран для этапа» / «Вариант»; the stage head reads «Выбран №N» / «Не выбран»; above the carousel «Итоговое сообщение выбрано» + the full text, or «Сообщение не выбрано».
- **Card text:** whitespace collapsed, cut to 110 characters at the last space past half the limit (hard cut otherwise) + «…».
- **Carousel:** the focused card starts at the chosen one, else 02; ‹ › (disabled at the ends), dots, «0N / 03», «Свайп / ← →», ← → Home End on the focused carousel. Only the focused card is interactive.
- **Status and count:** «Выбрано N из 3» counts stages with a chosen variant that has text. N = 0 → not started, pill «Черновик» (variants without a choice stay «Черновик»); N = 3 → ready, «Выбрано»; else in progress, «Выбрано». (Live adds «Согласовано» / «Требует пересмотра» after «Сверить и подтвердить» and source changes — not ported.)
- **«Источники сообщения»** under «Итоговое сообщение»: until a current company offer exists — an offer with its unified wording whose segment, when it names one, is active and described — «Для генерации нужен актуальный оффер с доступными связями в стратегической основе.» + «Gate 0 · Оффер компании ↗». The AI button «Сгенерировать варианты с ИИ» and «Вариант ИИ» suggestions are dropped (TECH.md: no AI).
- **«Логика формирования + Проверка и источники»:** ported — «Методологическая основа» (Котлер и Келлер, Модель 5A, Кристенсен, Юнг, Бернейс, Apple / Джобс with their links). Not ported yet: «Стратегическая основа» (Gate 0 facts: Цель бренда, Цели компании, Сегмент, Позиционирование, Оффер, Действие клиента), «Исходные данные и источники» (facts from Gate 0–2 with Подтверждено / Гипотеза / Нет данных, «Источники без данных · N»), «Смысловая основа и согласование» (8 questions Кому? … Что должен сделать клиент?, summary rows, «Собрать черновик», «Сверить и подтвердить»), «Сверка с 10 вопросами маркетинга» (the review below), the variant editor's «Источник» select (facts with a value) and «Источник изменился» staleness, the editor draft autosave.

### Что мы доносим до клиента · Продукт/Услуга (live 2.3.526)
The same model, stored per catalog product (scope `product:<uuid>`, API `/projects/:id/products/:product_id/implementation/message`, `Scope::Product` in `crates/domain::implementation_message`). Differences from the company block:
- It sits in the product section («Продукт/Услуга», «Селектор и стратегическая основа относятся к выбранной позиции каталога.») under the shared «категория → позиция» selector (one selection for every gate); nothing is shown until a product is selected. Each product has its own variants and choices; the company's are separate.
- Title «Что мы доносим до клиента · Продукт/Услуга»; the count reads «<название позиции> · Выбрано N из 3» (the company block: «Компания · Выбрано N из 3»).
- Stage names, purposes, variant labels, statuses, empty states, the editor and the carousel are the company ones word for word.
- **Current offer:** one of the product's own offers (Gate 0 «Оффер и CTA · Продукт/Услуга») with its unified wording. Product offers name no segment in the rewrite, so no segment condition applies (legacy builds offer × JTBD × segment bindings; with no JTBD or segment links on the offer every offer with text gives at least one). Until then «Для генерации нужен актуальный оффер с доступными связями в стратегической основе.» + «Gate 0 · Оффер продукта ↗» (opens the Gate 0 product block).
- «Логика формирования + Проверка и источники»: as for the company only «Методологическая основа» is ported. Not ported: the product «Стратегическая основа · Продукт/Услуга» (JTBD, Сегмент ЦА, Поисковый интент, УТП, Оффер + CTA, Название продукта/услуги, Утверждённое описание, Посадочная страница, Позиционирование) and the rest listed for the company.
- The selector's per-product readiness for Gate 3 is not computed yet (every product counts as not ready, «0/N готово»).
- Message rows of a deleted product are not removed (no foreign key on the scope); they are unreachable.

### Company 5A tools (live 2.3.526)
Storage: `implementation_tools` (project, scope `company`, tool, chosen service). Domain: `crates/domain::implementation_tools`. API: `GET /api/projects/{id}/implementation/tools`, `PUT …/tools/service`.
- **Placement on live:** the tool cards live inside «Контент-план · Компания». Each plan-linked group «<group> · Инструменты реализации» (PR / публикации, Блог / SEO-статья — «Статьи / кейсы» and «Блог · Компания», Брошенная корзина, Email-рассылка, Лояльность / рекомендации) is first built into «Рекомендации по работе с инструментами» and then parked in a hidden pool, from which it docks under an idea of its plan row («Открыть инструмент»); Блог / SEO-статья sits under the plan by default. «Рекомендации по работе с инструментами» (collapsed) keeps «Карточки организации», «Чат / онлайн-оплата», «Сбор отзывов» and the five 5A stage explanations (Aware … Advocate; texts in `ru.json` `implementation.tools.stages`). **Rewrite:** as live since the content plan was ported — see «Контент-план · Компания» «Tool docking».
- **Tools** (stage · title · service · note): aware PR-публикации · «Сервис требует выбора»; appeal Статьи / кейсы · Tilda Потоки; ask Карточка организации · Яндекс Бизнес / Яндекс Карты, Карточка организации · Google Business Profile, Онлайн-чат · JivoChat (виджет Tilda); act Онлайн-оплата · ЮKassa / CloudPayments / Т-Банк / Робокасса («Платёжные системы Tilda»), Письма о брошенной корзине · «Внешний сервис — требует выбора» («Tilda не умеет отправлять письма о брошенной корзине»); advocate Email-рассылки · Unisender, Сбор отзывов · Яндекс Отзывы и Яндекс Карты, Реферальная программа · Промокоды Tilda, Программа лояльности · «Внешний сервис — требует выбора» («В Tilda нет программы лояльности»). Card title «<title> · <service> · Компания»; the service also shows under it, then the note.
- **«Сервис»** (only PR-публикации, Письма о брошенной корзине, Программа лояльности): input «Название выбранного сервиса», saved while typing; the title and caption show the typed service, empty → the default service. Trimmed, ≤ 200 characters; other tools refuse a service.
- **Visibility:** a card is hidden when Gate 0 switched its tool off (`marketing_view::disabled_tools` on the tool id: `yandex_organization` → `yandex_business`, `google_organization` → `google_business`, `email_crm` → `email`, `abandoned_cart` goes with the email family). A group without visible cards is not shown.
- **Status:** «Не требуется» when the tool serves Gate 0 channels (rows whose «канал платформа тип» matches, case-insensitive: PR `(^|\s)pr(\s|$)|pr-публикац|пиар`; Yandex card `яндекс.*(бизнес|карты)|yandex.*(business|maps)`; Google card `google.*business`; email `email|e-mail|unisender|рассылк`; reviews `яндекс.*(карты|отзывы)`) and every such row is «Не требуется». Otherwise «Статьи / кейсы» follows its executor, the Gate 0 «Портфолио / кейсы» platform page (status, URL or comment set → «Готово», else «Не начато»), with «Открыть исполнитель» → Gate 0 «Текущее состояние маркетинговой системы»; every other tool «Нет реализации». The Gate 0 «Портфолио / кейсы» row is not ported yet, so the rewrite always shows «Не начато».
- Not ported: legacy saved implementations from the old Gate 3 5A map (`gate4.implementations` linked through `gate3Gate4StructureV290`: embedded cards and their status), the organization cards' «Сохранённая запись · <product>» (a product campaign record of the matching channel → «Готово»), «Действия из календаря · N» (calendar), the docking of the blog group under AI article ideas.

### Контент-план · Компания (live 2.3.526)
Legacy `gate4-funnel-readiness.js` (`g4SmmStrategyHtmlV298` with `companyPlan`, `g4SmmFormatsProjectionHtmlV305`, `g4SmmCompanyPeriodHtmlV1`) and `gate4-five-a.js` (`G4_COMPANY_PROMOTION_*`, `g4CompanyPromotion*`); storage `gate4SmmStrategyV298` (`planningPeriod`, `promotionBase`), `gate4SmmContentV299.ideas` (activities carry `promotionRowId`, `promotionTopic`, `messageStageV1`, `messageTextV1`, `scheduledDate`), `ui.g4PromotionToolIdeaV1` (tool placement). Rewrite storage: `content_plans` (period, base), `content_plan_activities`, `content_plan_tool_docks`. Domain: `crates/domain::content_plan`. API: `GET /projects/{id}/implementation/plan?priority=`, `PUT …/plan/period`, `PUT …/plan/base`, `POST …/plan/activities`, `PATCH` / `DELETE …/plan/activities/{activity}`, `PUT …/plan/tools`.
- **Header:** «Контент-план · Компания», «Единый план продвижения» (no status pill). Body: «Единый план продвижения», the period bar, the priorities, the progress, the three direction sections, «Блог / SEO-статья · Инструменты реализации» under the plan, then «Рекомендации по работе с инструментами» (collapsed).
- **Период планирования:** «Количество» (1–999) × «Единица периода» (Недели / Месяцы / Кварталы / Годы; a month = 52/12 weeks, a quarter 13, a year 52). The period starts on the Monday of the current week; months, quarters and years start on the first day of that Monday's month, quarter or year. Label «30 ноябрь – 6 декабрь 2026» (month names in the nominative, as legacy `Intl` `month: long`), «1–30 ноябрь 2026» inside one month. The rewrite takes «today» in UTC (legacy: the browser's day).
- **Приоритеты продвижения** (a view setting, not stored; default «Обязательный минимум»): hints «3 публикации других форматов и 3 SEO-статьи в неделю. Одна кампания при готовности и бюджете.» / «Подключайте дополнительные форматы по цели и доступным ресурсам.» / «Используйте подтверждённые результаты Gate 4 для оценки возможности масштабирования.» / none. «К плану и календарю ↓» (to the visualization — not ported, disabled). **Базовый план** rows: the short video, the blog, the «Выбор» format, the main ad, and in «Обязательный минимум» also «Охватная реклама»; the other rows read «Дополнительно». Shown rows: Обязательный минимум — the base rows; Повышение эффективности — the additional rows + the short video + «Охватная реклама»; Масштабирование — none (instead «Масштабирование пока не рекомендовано», «Для компании пока нет подтверждённого прибыльного результата кампании в Gate 4.», «К оценке эффективности», «Открыть все форматы»; Gate 4 results are not ported, so this is always the text); Все форматы — all. A direction without shown rows is hidden; planned activities follow their row.
- **Состав базового плана** (collapsed): «Формат для этапа «Выбор»» (Фото / кейс · Карусель / подборка; default the case — the carousel when the case has no platform left and the carousel has one) and «Основная реклама» (Перфоманс-реклама · Охватная реклама · Без платного запуска; saved, else «Перфоманс-реклама» — the legacy default from paid campaign budgets, Gate 0 channels, company semantics and the brand goal is not ported), «Ориентиры зависят от спроса, бюджета и ресурсов проекта.», «Готовность к трафику · Gate 2».
- **Выполнение плана:** «Базовая норма: N публикаций за период» = round(weeks × 2) videos + round(weeks × 1) «Выбор» posts + round(weeks × 3) articles; «Компания · 40%» plans round(N × 0.4), «Продукт / Услуга · всего · 60%» the rest; each line «План», «Создано», «Выполнено N%» (created / plan, 100% when the plan is 0), «Осталось», «Опубликовано». Rewrite: company «Создано» = ready «Блог · Компания» articles whose «Дата публикации» (else creation day) falls in the period; «Опубликовано» and the product side stay 0 (SMM publications and the product plan are not ported).
- **Directions** «Знакомство», «Выбор», «Удержание» (the message stages). Columns: Основная задача · Формат · Темы · Итоговое сообщение · Действие · Объём контента · Идеи · Площадки. Rows: the formats by 5A stage of their task (aware → Знакомство; appeal / ask / act → Выбор; advocate → Удержание), then the activities: Знакомство — Короткое вертикальное видео, PR / публикации, Охватная реклама; Выбор — Карусель / подборка, Фото / кейс, Блог / SEO-статья, Длинное видео, Перфоманс-реклама, Ретаргетинг, Брошенная корзина; Удержание — Stories, Email-рассылка, Лояльность / рекомендации. Tasks, topics, platforms and kinds («Собственные», «Платные», «Внешние») in `ru.json` `implementation.plan`. Volumes (weeks = period length): video round(w×2) «за период» / «2 в неделю» (improve: round(w×3), «+1 в неделю при недостаточном охвате»); blog «3 статьи в неделю» / round(w×3) «за период»; the «Выбор» format round(w) / «1 в неделю»; the main ad «При готовности и бюджете» / «Доступен черновик»; the other of case / carousel «До N за период» / «При необходимости»; long video «1 в месяц»; stories «N активных дней за период» / «3 активных дня в неделю»; email «1–2 в месяц» / «При наличии согласий»; paid «По медиаплану» with «Яндекс: от 14 дней для оплаты за просмотры» / «ЕПК: контроль через 14–21 день» / «При подходящей аудитории»; PR «По инфоповоду»; cart and loyalty «По событию». «Итоговое сообщение» = the chosen variant of the stage in «Что мы доносим до клиента · Компания», else «Сообщение не выбрано» and «Перейти к этапу ↗» under the section.
- **Gate 0 visibility:** format platforms Gate 0 switched off are dropped (the blog adds «Блог / Tilda Потоки»); an activity row is left out when Gate 0 switched its tool off (`pr`, `paidReach`, `paidSearch`, `retarget`, `abandoned_cart`, `email`, `loyalty`); «Перфоманс-реклама» lists «Поисковое объявление» unless `yandex_search` and «Объявление в РСЯ» unless `yandex_rsya` is off, and is left out when both are.
- **Topics and actions:** a topic button selects (again: clears) the row's topic (view state). Format rows: «Сформировать идею» is the AI idea generator — dropped (TECH.md), the button stays disabled. Activity rows: «Запланировать» (disabled without a topic or a message; paid rows add «Черновик · запуск отдельно») plans an activity with the row, the topic and the current message; when one exists for that topic and message the topic shows ✓ and the button reads «Открыть активность» (opens the card). The same row, topic and message cannot be planned twice. «Идеи» counts the row's activities («Перфоманс-реклама»: of its available topics).
- **Сформированные идеи:** the direction's activities in planning order, else «Пока нет идей». Card: «Идея №N» (N = place among all planned activities), «№N · Компания · <row> · <topic>», «✓ <topic> → <message>», «Удалить активность» (confirm «Удалить идею со всеми данными? В GURU это действие необратимо.»), «<row> · <platforms> · Запланировано | Черновик», «Дата планирования». Paid: «Подтвердите готовность кампании и бюджет в рекламном кабинете. Планирование не запускает рекламу.», «Связанный органический материал» (only «Без привязки» — format ideas are AI-made and not ported).
- **Tool docking («Открыть инструмент»):** an activity of PR / публикации, Брошенная корзина, Email-рассылка, Лояльность / рекомендации (when its group has a visible tool) shows «Открыть инструмент» (`aria-expanded`); it docks the group «… · Инструменты реализации» under the activity (one place per group; again: parks it). Undocked groups are parked (hidden pool); deleting the activity parks its group. «Блог / SEO-статья · Инструменты реализации» («Статьи / кейсы · Tilda Потоки» + «Блог · Компания») sits under the plan. «Рекомендации по работе с инструментами» keeps «Карточки организации», «Чат / онлайн-оплата», «Сбор отзывов» and the five 5A stage texts.
- Not ported: AI format ideas and everything on them (scenario, platform texts, publications, readiness, «Подготовить статья» → blog), the paid campaign editors («Добавить настройки», channel / budget / «Цель измерения», Gate 2 readiness context, the «1 тестовая кампания» volume), the legacy `ad` default, «Визуализация идей контент-плана» (calendar, filters, bank), the marketing calendar, «Действия из календаря», the product plan («Контент-план · Продукт/Услуга»), sidebar steps into the docked tools.

### Блог · Компания (live 2.3.526)
Legacy `gate1-blog-system.js` (`gate4BlogHtmlV304`, `gate1BlogCompanyHtmlV304`, `guruBlogModelV1`, `gate1BlogArticleReadyV304`; storage `gate1BlogV304.articles`). Live renders the block inside «Контент-план · Компания» → «Блог / SEO-статья · Инструменты реализации» (next to «Статьи / кейсы · Tilda Потоки»); the sidebar step «Блог · Компания» opens it there. The rewrite mounts it there too (see «Контент-план · Компания»). Storage: `blog_articles` (+ `blog_article_fields`, `blog_article_blocks`, `blog_article_products`). Domain: `crates/domain::implementation_blog`. API: `GET /projects/{id}/implementation/blog`, `POST …/blog/articles`, `PATCH …/blog/articles/{article}` (one edit per call).
- **Header:** «Блог · Компания», «N статей · архитектура хаба и шаблон» (no plural forms, as live), status pill. Body: «Статьи блога» + «Главная страница блога настраивается в Gate 1. Здесь — содержимое отдельных статей.», «+ Добавить статью»; empty: «Добавьте статью, чтобы начать редактирование прямо в макете.».
- **Status:** no articles → «Не начато»; every article ready → «Готово»; else «В работе». An article is ready with Заголовок, Краткое описание, Дата публикации, Время чтения, a filled table-of-contents entry, a FAQ entry with both question and answer, the author's name and role (values trimmed).
- **Article editor** (one per article, in creation order): toolbar = the title or «Новая статья», «Редактировать» / «Предпросмотр», «Компьютер» / «Мобильный» (390 px), note «Модель шаблона GURU. Точное соответствие Tilda требует её шаблона и настроек. Предпросмотр не означает публикацию.». The page: breadcrumbs («Главная → Блог → Статья»), H1 «Главный заголовок статьи», «Краткое описание статьи», byline (Имя автора · Дата публикации · Время чтения, мин.), cover (preview, «Выбрать изображение», «Подпись к обложке»; ratio 16/9 · 3/2 · 4/3 · 1/1, else 16/9), «Вступление к статье», the table of contents (each «Раздел статьи» with «Удалить раздел», disabled on the last), the saved main text, the visual blocks, the FAQ (each a disclosure: «Вопрос», «Ответ», «Удалить вопрос», disabled on the last), the author card (Имя, Должность автора, Об авторе, «Страница автора ↗» when the link is safe), the CTA («Текст CTA / кнопки», «Перейти →» when the link is safe). Below: «SEO, изображения и настройки» (SEO Title, SEO Description, Публичный URL, URL обложки, ALT обложки, Пропорции обложки, Ссылка CTA, Дата обновления, Ссылка автора, «Фотография N» URL / ALT per photo block, «Сохранённый основной текст …»), «+ Раздел оглавления», «+ Вопрос FAQ», «Связанные товары и услуги» (a checkbox per catalog product with a name; none → «Сначала добавьте товары или услуги в единый каталог.»).
- **Editing:** every field is stored as typed (an empty value removes it; ≤ 10 000 characters, the main text ≤ 200 000). In edit mode each page field is an inline textarea saved on blur; preview shows the values (empty → the label in italics), the date as a long Russian date when it is a real `YYYY-MM-DD` day, the reading time as «N мин. чтения», and hides the inline editors, block tools, add buttons, upload and remove buttons.
- **Visual blocks:** «+ Абзац» / «+ H2» / «+ H3» / «+ Фотография» append a block; each has «↑» / «↓» (disabled at the ends) and «Удалить блок»; text blocks keep a text («Текст абзаца» / «Подзаголовок»), photos a link, ALT and caption («Подпись к фотографии»). Images upload like the site audit («Image upload», `site_images`).
- **Saved text:** blank lines split parts; a part that is exactly `![ALT](URL "Подпись")` is a figure; otherwise each non-empty line is a paragraph, or a heading when it starts with `## ` / `### `; `[label](url)` is a link when safe.
- **Safe link** (legacy `guruBlogSafeLinkV1`): `#anchor`, or an http(s) URL without user/password; otherwise only the label shows.
- **Product links:** ticking adds the product with status «Не начато» (the status is edited in «Блог · Продукт/Услуга», not ported); unticking removes it; deleting a product drops its links.
- Not ported yet: «Блог · Продукт/Услуга» (link picker, «Живой контекст выбранного товара», link status); the content-plan hookup («Подготовить статью» from an idea, `promotionScheduledDate`); extra Gate 1 blog pages (`card-25` rows after the hub) listed here as «page» entries; legacy HTML bodies (imported text with tags shows as plain lines); the Gate 1 hub feed reading these articles («Открыть статьи в Gate 3 →»); the sidebar unit.

### Company section
1. **Коммуникация / сообщение** (message model). Review questions, each with status `confirmed | hypothesis | missing | conflict` derived from source facts: client problem, ideal client + choice situation, end result, benefit, value vs client cost, positioning vs competitors, LTV, marketing hypothesis + measurable result, repeat sales, forecast factors. User writes a main thesis + ≥2 supporting messages → message lines for three stages Знакомство / Выбор / Удержание (limits 110 chars / 14 words). Approved versions store evidence fingerprints and flag «changes» when sources change.
2. **Company 5A tools:** PR publications; articles/cases (Tilda Потоки); org cards Яндекс Бизнес / Google Business; JivoChat; online payment (ЮKassa / CloudPayments / Т-Банк / Робокасса); abandoned-cart email; Unisender; review collection; Tilda promo-code referral; loyalty. Grouped by platform.
3. **SMM strategy + content system:** format × platform matrix (VK Клипы, RUTUBE/YouTube Shorts, Reels, TikTok, posts, carousels, Дзен articles, stories, long video) with aspect ratios; formats ordered by 5A; weekly targets blog ×3, video ×2; idea pipeline (James Webb Young 5 stages: collection → digestion → incubation → insight → verification); publications calendar with quarterly totals vs targets; promotion plan rows grouped discover / consider / return.
4. **Blog as a system.** See «Блог · Компания» above.

### Product section
- Product message + content plan.
- **Campaigns:** Яндекс Директ Поиск, РСЯ, Мастер кампаний, VK таргет. Required fields: decision, product, name, objective, landing URL, budget, UTM, launch status. `hold` → not_required; `launched` + URL → ready.
- **Search build:** semantic core, negative phrases, ad groups, ads, sitelinks. Per group: impressions forecast (Wordstat / Директ budget forecast), clicks ≈ impressions × CTR (5–10% norm), budget ≈ clicks × CPC. Totals compared with allowed CPL/CPA from Gate 1 unit economics. **«Утвердить план» (approve plan)** snapshots the forecast (period, currency, tz, conversion definition, impressions, clicks, conversions, spend) into `gate4Production.campaigns[key].planHistoryV1` — Evaluation compares facts against this.
- **РСЯ build:** groups (audience type), ads with images/video (currently base64 inside the workspace, up to 10 MB each — move to object storage), exclusions, conversion volume check.
- **Product SMM** (ideas, publications, media).
- **Paid social:** VK / Telegram / Meta staged forms (goal → audience with Gate 0 segment → placements → format → creative with Gate 0 JTBD / positioning / USP / offer / CTA refs).
- **Upstream links:** saved Search groups, phrases and JTBDs (`vol`, `forecastClicks`, `forecastBudget`) projected read-only back into earlier gates; conflicts reported.

### Launch readiness (seed checks, now 5A-framed)
Product & offer fixed, priority segment chosen, target action chosen, landing built for the segment, page meaning-frame, psycho-layer architecture on landing, forms work, mobile OK, Metrika goals, UTM, lead/status transfer; creative frame, **3×3 creative matrix** (creatives per psychological layer), minimum creative pack, creatives↔page link; ad entities assembled, landings matched to demand type, **budget & stop criterion**, pre-launch QA, sales-manager processing → «Запусковая готовность подтверждена».

### Embedded calendar
The marketing calendar (storage `gate-6`) renders at the bottom of this page. See [03-calendar-reports-tools.md](03-calendar-reports-tools.md).

### Inputs / outputs
In: Gate 0 strategy, Gate 1 phrases + economics, Gate 2 Metrika/goal statuses. Out: campaigns + approved plans → Evaluation and Forecasting.

---

## Gate 4 · Оценка и оптимизация (Evaluation & optimization) — storage `gate-5`

**Question answered:** the working cycle кампания → период → метрики → изменение → сравнение → решение. **History is never overwritten.** Scoped per product; company-only spend counted only at company level.

### Live structure (2.3.526)
- Company («Общие результаты компании. Расходы без привязки к продукту учитываются только здесь.»): tool groups Google · Компания, Яндекс, Meta · Компания, ВКонтакте · Компания, Telegram · Компания, Email-рассылка · Компания, Сайт и контент · Компания, PR · Компания, Удержание и рекомендации · Компания; Яндекс Метрика («Сравнить страницы, визиты и выбранную цель; это измерение сайта, не отчёт рекламного кабинета.»); Яндекс Бизнес / Карты / Отзывы («Яндекс Бизнес: карточка организации»); Сбор отзывов («Отзывы: проверяемые результаты организации»).
- Navigator blocks (company and product): Настройка отчётности, Импорт данных и снимки периодов, Рекламная оценка, Связка с бизнесом, Финансовая оценка, Журнал изменений. These six are the units the sidebar counts (statuses below). Реестр кампаний, Сравнение до/после and Финальное решение have statuses but are not counted; **verify** where they appear on the live page before porting.
- Product: product-only selector «Для какого продукта / услуги оцениваем трафик?» («Направление → Товар из единого каталога Gate 0. Хранение и фильтрация — только по product_id.»), «Фактические данные, привязанные к выбранному продукту.»
- Inventory: [04-live-inventory.md](04-live-inventory.md).

### Navigator block statuses (counted in the sidebar: the first six)
Statuses use the selected scope's data (company or `product_id`).
- **Настройка отчётности** (`setup`): any saved campaign, group or ad setup → ready; else not_started.
- **Импорт данных и снимки периодов** (`input`): no imported report rows → not_started; reports and at least one period snapshot tied to a campaign → ready; reports only → in_progress.
- **Рекламная оценка** (`ad`): any perf, query or placement report rows → ready; else not_started.
- **Связка с бизнесом** (`bridge`): a saved business link → ready; leads known but no link → in_progress; else not_started.
- **Финансовая оценка** (`finance`): financial result complete → ready; spend and leads known → in_progress; else not_started.
- **Журнал изменений** (`journal`): at least one iteration → ready; else not_started.
- Not counted in the sidebar, used inside the page: **Реестр кампаний** (`registry`, any campaign → ready), **Сравнение до/после** (`compare`, a campaign with comparable before/after snapshots → ready), **Финальное решение** (`decision`, a campaign with a spend decision → ready). The page's own «progress» = ready of all nine / 9.

### Tool catalogue
Яндекс Метрика, GA4, Директ (Поиск/РСЯ), organic, Google Ads, YouTube, Meta, VK, Telegram, email, site, PR, Яндекс Бизнес, CRM, … (`G5_EVAL_TOOLS`).

### Methodology (seed)
- Daily: report №1 (overall campaign slice), №5 (does the strategy have enough data); today/yesterday + 7 days.
- Weekly: №2 search queries, №3 search targetings, №4 ads; 7 days (14 if low volume).
- Every 2–3 weeks: №6 before/after with equal-length periods, №7 lead quality / business result. Evidence: Расход, Конверсии, CPA, Ценность конверсий, Было/Стало CPA, Лиды, Клиенты, CAC, Выручка.

### Nine blocks
| # | Block | Content |
|---|---|---|
| 0 | Реестр кампаний | Campaign passport: GURU id, cabinet id, platform, type (Поиск/РСЯ/ЕПК/Медийная/Ретаргетинг/PMax), objective, landing, status, launch/stop dates, parent; version links old → replacement. Registry key = `[toolFamily, account, externalId]`. |
| 1 | Настройка отчётности | Cabinet structure (campaigns, groups, ads, phrases) imported from Direct structure XLSX («Тексты» sheet). |
| 2 | Импорт данных и снимки периодов | Each upload = snapshot of one campaign for one period (below). |
| 3 | Рекламная оценка | Query / condition / placement evaluation. Decisions: Оставить / Минусовать / Проверить / Отключить / Усилить. |
| 4 | Связка с бизнесом | Lead → order → revenue from a CRM/business file («links»). |
| 5 | Финансовая оценка | CPA = spend/leads; CAC = spend/orders; ROAS = revenue/spend; ДРР = spend/revenue; ROI = (revenue·margin − spend)/spend; ROI is `null` when margin is missing. |
| 6 | Журнал изменений (iterations) | Было → стало → гипотеза → дата проверки → итог. Levels Кампания … Оффер. Statuses Запланировано … Зафиксировано. |
| 7 | Сравнение до / после | Automatic per campaign (below). |
| 8 | Финальное решение | Rule-based recommendation (below). |

### Import pipeline (the most valuable logic to re-implement)
**File reading:** CSV or XLSX (single sheet with metrics, else fail). All cells pass UTF-8 integrity check.

**Header detection:** within first 40 rows via alias table RU/EN (`G5_EVAL_ALIASES`). **Direct preamble** detection requires «Отчёт:» and «Клиент:»; reads login «(login)», «Период:» dates, currency (₽ → RUB), Часовой пояс, Атрибуция, Цель, НДС, «Фильтры отчёта/Отбор» (coverage). Tool inferred: `yandex_search` if query column or «Размещение в поиске»; `yandex_rsya` if РСЯ. Extra Direct metrics: directRevenue, directOrders, directProfit, ROI, ДРР, Отказы, CR, CPA, CPC — **Direct-attributed revenue/orders are discarded as payment evidence.**

**Report types:** payload `type ∈ business | query | placement | perf` (+ legacy `search_placement`); Direct `kind ∈ queries | search | sites | rsya | summary`, each with Yandex setup instructions.

**Validation** requires: known tool + account id; 3-letter ISO currency if money present; IANA time zone; valid period with row dates inside it; conversion definition; Direct header matches confirmed metadata; product ownership via `product_id` in file or existing registry link (**selecting a product is not evidence**); explicit `confirmed`. Entity sets may not partially overlap a previous import.

**Snapshot model:**
- Import axis = [tool, account, type, periodStart, periodEnd, currency, tz, conversionDefinition, conversionKind] + attribution/VAT/coverage/kind/dimensions for Direct. Import key = axis + sorted entity ids.
- Duplicate with identical rows → `unchanged`. Otherwise skipped unless mode `update`; on update old doc gets `supersededBy`, status «Заменён после подтверждения», old rows copied to `previousData`.
- Row identity = (campaign, date, group, ad, query, condition, dimensions); two different rows with same identity = error.
- Import refuses to merge ambiguous ids, change attribution of an existing campaign, or mix tools for one campaign.
- Per campaign writes one `periodSnapshot {campaignId, importId, periodStart, periodEnd, reportType, metric sums}` — a sum is `null` if any row's value is null; reach kept only for single-row files.
- Business files write `links {orders, actualRevenue, margin (single value only), leads}`.

**Canonical snapshots:** one per (campaign, start, end). Priority perf 4 > search_placement 3 > placement 2 > query 1; ties → newest `updatedAt`.

**Granularity:** 1 day = day; ≤7 = week; ≤31 = month; else period.

**Before/after (block 7):** snapshots of one campaign filtered by selected period; latest per (reportType, start, end); bucketed by (reportType, granularity); greedy chain of non-overlapping snapshots within bucket; needs ≥2; prefer finest granularity, then more snapshots, then latest end. Compare last two on CPA → «Лучше / Хуже / Без изменений»; <2 → «Недостаточно данных для сравнения».

**Decision rule (block 8)** on latest canonical snapshot + link with same periodEnd: no spend or no leads → Проверить; weak queries (spend>0, 0 conversions) → Минусовать слабые запросы; ROI>0 → Масштабировать; ROI<0 → Остановить / проверить; else Продолжить.

### Yandex Direct «Search» workspace
- Two fixed XLSX templates «GURU · 01 · Поиск · Поисковые запросы» and «GURU · 02 · Поиск · Эффективность». Preparation enforces exactly one numeric campaign id, integer ids, one «Итого» row, valid period, placement proven Search-only.
- Direct API import (`passport-fetch`) accepts perf split SEARCH/AD_NETWORK + queries into the same model.
- **Optimization cycles** per campaign: phases Оптимизация → Ожидание данных → Оценка результата → Завершён. Measurement window = last change + learning days + 1; scheduled check = start + period length + conversion lag (lag must be confirmed for conversion/CPA/revenue metrics). Next measurement must have same report kind, same comparison key (account, currency, tz, goal, attribution, VAT, coverage), same dimensions, same period length, start after baseline and change, completed day in report tz. Result = after − before; success = >0 for «increase», <0 for «decrease».
- **Diagnostics:** total ≠ detail → reconcile; clicks>0 with 0 conversions → verify goal; missing goal/attribution/VAT → metadata; query rows without text → query-gap.
- Cycle groups: add / keep / revise / pause keywords, negative candidates, РСЯ placements, audiences, creatives.

### Inputs / outputs
In: campaigns + approved plans (Implementation), goals, economics. Out: canonical snapshots + business links → Forecasting; decisions → tasks in Reports journal; events → Calendar.

---

## Gate 5 · Стратегия и прогнозирование (Strategy & forecasting) — storage `gate-3` / `gate-8`

**Question answered:** given the goal, budget and observed facts, what result is likely, how confident are we, and what should change.

Three generations exist in legacy; **only 4c is active**. The README's Monte Carlo description is stale.

### 4a. Legacy Monte Carlo v2.1 (superseded, documented for reference)
2000 runs; benchmark cpc 60, ctr 2%, siteConversion 2%, saleConversion 20%, uncertainty 0.35. Triangular quantile map {min, center, max}. Fact distribution: center = median, u = clamp(max(0.2·√(2/n), 1.28·(sd/mean)/√n, n<5 ? 0.15 : 0.05), 0.05, 0.35) → floors n=2 20%, n=3 16.3%, n=4 15%, n≥5 → 5%. Chain clicks = traffic·ctr; leads = clicks·cvr; sales = leads·saleCvr; revenue = sales·avgCheck; cost = revenue·(1−margin); profit = revenue − budget − cost; CPL/CPA; ROI = profit/budget. Seeded PRNG (mulberry32, FNV-1a seed). One shared «quality» draw for ctr/siteConversion/saleConversion. Scenarios at percentiles 50/80/20/5; ranges P10/P50/P90; sensitivity ×1.1 ranked by |Δprobability|. Missing-data navigator with hard gates (`goalResult`), impact ordering. Reliability низкая/средняя/высокая by periods/completeness/facts.

### 4b. Engine v3.2 «evidence-first, no benchmarks» (computation still used by export/now-guide)
- Observations = canonical Evaluation snapshots of **one** campaign of the selected product joined with business link of exactly the same period; non-overlapping (longest wins); multiple campaigns → user must pick one, never mixed.
- Parameters: each is a **fact** (ratio of sums over observations) if available, else an explicit **assumption** from Implementation plan or Gate 1 economics: cpc = Σspend/Σclicks; clickToLead = Σleads/Σclicks; leadToSale; clickToSale; cpl; cpa; averageCheck = Σrevenue/Σsales; margin, allowedCpa, allowedCpl (Gate 1); budget (Implementation plan).
- Compute: futureSpend = budget | budget − actualSpend (current) | 0 (past). clicks = futureSpend/cpc; leads = futureSpend/cpl else clicks·clickToLead; sales = futureSpend/cpa else leads·leadToSale else clicks·clickToSale; revenue = sales·avgCheck; actuals added, unknown = NaN; profit = revenue·margin − spend; ROI = profit/spend. Route recorded.
- Scenarios need ≥2 per-period observations: favorable q0.25 cost / q0.75 rates; unfavorable inverse; stress = observed max cost / min rate; custom overrides (changing cpc or conversion invalidates fact cpl/cpa).
- Range P10–P90 of per-period outcome samples scaled to planned spend (≥3 samples). Probability = empirical share meeting target.
- Status: errors → problem; no value → not_started; uses assumptions → in_progress; else ready. Six launch checks. Recommendation currently only «cost over allowed limit».
- Company view: per-product contributions summed, never allocating budget implicitly; ambiguous multi-product campaigns excluded.
- Audit (read-only «итоговая проверка»): 7 company + 7 product questions with status and source links.

### 4c. Active UI: 5A funnel workbench + learning loop (GLL)
- Scope select (Компания or product); command panel (goal, budget, period, sources); «Маркетинговая воронка 5A» with metrics per stage; history; sources.
- Period model: `GuruPassportPeriods` (change date, duration 7/14/28/custom, baseline before, evaluation after).
- Facts: only confirmed snapshots in RUB, Europe/Moscow, matching account/tool; sales/revenue only with `salesDefinition === 'paid_sales'`; baseline period must be fully, contiguously covered.
- Pace estimate: actual-to-date + (basis value / basis days)·remaining days, per series from Passport API rows (Метрика, Вебмастер, Директ).
- Probability needs ≥3 non-overlapping comparable periods with same length and spend = budget.
- **GLL learning loop** (6 steps): fix before launch → execution journal → miss diagnosis → model update → decision → knowledge base.
  - Rate ranges: Beta(k+0.5, n−k+0.5) posterior P10/P50/P90, widened by calibration factor f (a, b divided by f²).
  - Count ranges = point ± 1.2816·(sd/mean of daily rate)·point·f.
  - Calibration: if 80%-interval coverage < 0.8 with ≥5 cases, f = min(4, 1.2816 / z((1+cov)/2)).
  - Bayesian update prior weight 50.
  - Diagnosis order: data → execution (spend < 80% budget) → volume (binomial CDF ≥ 0.05) → first broken 5A link → external.
  - Decision: stop if P(cost > allowed) > 0.9 via Beta CDF at CPC/allowed.
  - Locks immutable, identified by content hash.

### Read-only 5A map (gate-3 original)
Узнал / Понравился / Изучает / Покупает / Рекомендует per company and product, projecting Gate 0 platform/strategy and Implementation SMM/channels/campaigns; each item ready/gap with deep link; «N из 5 этапов». Its renderer is overwritten by the workbench at runtime; keep as a section of the new Forecasting page.

### Live structure (2.3.526) — the page to port
- **Цель и период**: «Цель не подтверждена»; Цель / Целевой показатель / Период; Дата изменений; Длительность 7 / 14 / 28 дн. / Своя («Укажите целое число дней от 1 до 550.»); Исходный период / Период прогноза; «Для проверки достижения цели укажите показатель, целевое значение. Открыть цель».
- **Исходные показатели**: Бюджет на период, ₽; Желаемый CPL, ₽; «Нет сопоставимых измерений за точный период.»; «Кампании в реестре оценки: N»; links Паспорт проекта · Кампании · Календарь.
- **Прогноз Aladdin**: Целевой показатель, «Вероятность достижения цели» («Нет достаточной выборки сопоставимых периодов для этой цели.»). **Рекомендации Aladdin**: a list (e.g. «Задать период прогноза», «Уточнить бизнес-цель»), each with Проверить / Открыть источник / Подтвердить, an instruction and «После сохранения Gate 5 повторно проверит расчёт.»; «Сброс подтверждений»; «Подтверждение рекомендации не означает её выполнение.» **После корректировок · совместная модель** (Изменение per metric; «Численный эффект появится при подтверждённом изменении бюджета и измеренной эффективности.»).
- **Маркетинговая воронка 5A**, per stage: status; «Текущий прогноз» — checklist of upstream sources with status and «Источник» link: A1 Aware: Цель бренда, ЦА компании, SMM-стратегия компании, Каналы · A2 Appeal: Позиционирование бренда, Оффер и CTA, Обязательные страницы сайта · A3 Ask: Сравнение проектов · Компания, Блок доверия на сайте, Фундамент ключевых слов · A4 Act: Яндекс Метрика · Компания, Юридические страницы · A5 Advocate: confirmed tools («Нет подтверждённых инструментов.»). «Показатели»: A1 Показы, Расходы · A2 Клики, CPC, CTR · A3 Заявки, Клик → заявка, CPL · A4 Продажи, CPA, Выручка, Прибыль · A5 Реферальные продажи, Повторные покупки — each with its «what data is needed» text (e.g. «Для CPC и CTR нужны расходы, показы и клики из одного рекламного отчёта. Знаменатель должен быть больше нуля.»). Then «Рекомендации Aladdin» and «После корректировок» per stage.
- **Цикл обучения** («Выберите продукт: цикл обучения ведётся по продукту.»), **Прогноз и факт** («Нет сохранённых прогнозов.»), **Источники** («BlackRock · Aladdin Risk · Яндекс · Прогноз бюджета»).
- Product: Узнал (Aware) / Понравился (Appeal) / Изучает (Ask) / Покупает (Act) / Рекомендует (Advocate) / Прогноз · Продукт/Услуга.
- Inventory: [04-live-inventory.md](04-live-inventory.md).

### Цель и период · Исходные показатели (live 2.3.526)
Legacy `gate8-workbench.js` `gsfV14Command` / `gsfV14Period` / `g8StrictGoalV3`. The page opens with a selector «Объект анализа» (Компания / products by category); the company view is described here. Rewrite: `crates/domain/src/forecasting.rs`, `GET /api/projects/{id}/forecast/company`, `PUT …/forecast/company/period`, `apps/web/src/features/forecasting`.

**Forecast period** (its own setting per scope, legacy `gate8Forecast.companyForecast.forecastPeriodV14 = {change, duration, custom}`; not the passport's period):
- Controls: «Дата изменений» (date), «Длительность» buttons «7 дн.» / «14 дн.» / «28 дн.» / «Своя» (group «Продолжительность»), «Дней» (number 1–550, step 1; read-only unless «Своя», then shows the typed days, otherwise the chosen length). **No default**: nothing is pressed and «Дней» is empty until the user picks a duration. Each change saves only its own value; switching to «Своя» keeps the days typed earlier.
- n = the chosen length, or the «Своя» number (a whole number 1–550). Исходный период = the n days ending the day before the change; Период прогноза = the n days starting the day after (always the automatic windows, no manual starts). Same maths and messages as the passport (01 «Project passport · Показатели проекта», `passport_metrics::plan`): no/invalid duration → «Укажите целое число дней от 1 до 550.»; no date → «Укажите фактическую дату внесения изменений.»; status «Не настроено» / «Ожидается начало оценки» / «Предварительные» / «Ожидается статистика» (no «Нет подключённых источников» here).
- Shown: «Период» + status; «Исходный период» / «Период прогноза» as «DD.MM.YYYY – DD.MM.YYYY» or «Не определено»; when set, a bar «Прошедшие полные дни» and «X из N дней завершено», otherwise the reason.

**Goal** («Цель», `g8StrictGoalV3`): the **primary active company goal** of Gate 0. Metric = the goal's «Основной показатель», else the one its description names (first match: CPL «cpl», «цена заявк/лид», «стоимост…заявк/лид»; CPA «cpa», «стоимост…продаж/клиент/заказ»; ROI «окуп», «roi»; Прибыль «прибыл»; Выручка «выруч»; Продажи «продаж/заказ/покуп»; Заявки «заяв/лид/обращен/звон»).
- **Confirmed** (valid) = a metric and a target value → header «Данные GURU», else «Цель не подтверждена».
- **Current** = valid, the period is set, the deadline is the last day of the forecast period and not before today.
- «Цель»: a disabled select showing the metric (Заявки, Продажи, Выручка, Прибыль, CPL, CPA, ROI) or «Не определена». «Целевой показатель»: read-only, the target only while current, placeholder «Укажите значение и срок в бизнес-цели».
- Line under the period: valid → «Сохранённая цель: <target with unit> · срок <DD.MM.YYYY | Не определено>.» + «Сверьте срок с выбранным периодом.» when not current; not valid → «Для проверки достижения цели укажите <показатель, целевое значение, срок до <end of forecast period> — the missing ones; the deadline only when the period is set>.» Then the link «Открыть цель» (Gate 0 «Цель проекта и ограничения»). Units: ₽ for CPL/CPA/Выручка/Прибыль, % for ROI; numbers ru-RU with up to 2 decimals.

**Исходные показатели**:
- «Бюджет на период, ₽» (read-only, placeholder «Нужен бюджет на период прогноза»): the sum of every product's approved budget for the exact forecast period (a signed campaign plan, or the product goal's budget whose start/deadline match the period); empty when the period is not set, there are no products, or any product has none.
- «Желаемый CPL, ₽» (read-only, placeholder «Укажите допустимую стоимость заявки в цели»): the goal's «Допустимая стоимость результата» when the metric is Заявки.
- Evidence lines: measured passport facts for exactly the baseline / forecast period (none → «Нет сопоставимых измерений за точный период.»); «Кампании в реестре оценки: N» (Evaluation's campaign registry); while the period is set «Календарь: запланировано N, выполнено M.» (calendar events of the forecast period, planned/working vs done); links «Паспорт проекта» · «Кампании» (Gate 3 campaigns) · «Календарь».
- **Rewrite status:** Evaluation (campaign registry, product budgets), the calendar and the passport data sources are not ported, so the rewrite always shows N = 0, an empty budget, «запланировано 0, выполнено 0» and «Нет сопоставимых измерений за точный период.»; the «Объект анализа» selector and the product view are not ported (only Компания).

### Product 5A journey (what the sidebar counts for this gate)
For the selected product, five stages; each stage is a list of cells, a cell is filled when its value is non-empty text. Stage status: all cells filled → ready; some → in_progress; none → **problem** (so an empty product shows 50%). Overall: all ready → ready; any problem → problem; else in_progress.
- **Aware / узнал** («Клиент встречает конкретный продукт в релевантном канале.»): Сегмент; JTBD / задача; Каналы привлечения.
- **Appeal / понравился** («Позиционирование и предложение делают продукт привлекательным.»): Позиционирование; УТП; Оффер; Карточка продукта.
- **Ask / изучает** («Клиент изучает посадочную, запросы и доказательства выбора.»): Посадочная; Запросы и язык клиента; Доверие / доказательства.
- **Act / покупает** («Оффер, CTA и карточка переводят выбор в покупку или заявку.»): Оффер; CTA; Цена / действие; Точка конверсии.
- **Advocate / рекомендует** («Результат использования становится основанием для повтора и рекомендации.»): Результат клиента; Повтор / LTV; Основания рекомендовать.
- Values come from the product's scoped strategy (segments, JTBD, positioning, USP, offers + CTA from Gate 0), the Gate 1 product card (summary, trust, price), landing (Gate 1 card → Implementation campaign landing → Gate 0 product landing), queries (Implementation saved search groups → Gate 0/1 product keywords → Gate 1 analytics), channels (Implementation → Gate 0 project), repeat/LTV from Gate 1 unit economics. Each cell shows its source label and a deep link. «Результат клиента» and «Основания рекомендовать» have no active source on the live site («Источник удалён из активной карточки продукта») and stay empty.

### Rewrite guidance
Implement **4b + 4c** as a pure, tested domain module (`packages/domain-ts` for UI, mirrored in Rust `crates/domain` for server-side recalculation). Drop 4a. Keep the evidence-first rule: no benchmarks, assumptions always labelled, NaN never 0.

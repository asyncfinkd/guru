# Gates 3–5: Implementation, Evaluation, Forecasting

Displayed 3 = storage `gate-4`; displayed 4 = storage `gate-5`; displayed 5 =
storage `gate-3` (+ alias `gate-8`). See
[00-gates-overview.md](00-gates-overview.md).

---

## Gate 3 · Реализация (Implementation) — storage `gate-4`

**Question answered:** turn the strategy into launch-ready messages, content and
campaigns per 5A stage, then confirm «can we go to paid traffic».

### Live structure (2.3.526) — port this; the numbered list below is an older description

- Company («Общая стратегическая основа проекта — без привязки к конкретному
  продукту или кампании.»): **Что мы доносим до клиента · Компания** — status
  «Черновик», «Выбрано N из 3», «Логика формирования + Проверка и источники»,
  «Итоговое сообщение», «Источники сообщения», needs a current offer («Gate 0 ·
  Оффер компании ↗»); three stages, each a carousel of three variants with
  Выбрать / Редактировать («Свайп / ← →»): Этап 01 Знакомство «Первое касание ·
  кто мы и какую ценность создаём» (01 Суть бренда или продукта, 02 Через
  эмоцию, 03 Через аудиторию) · Этап 02 Выбор «Помочь оценить предложение и
  перейти к действию» (01 От потребности, 02 Через аргумент, 03 Через действие)
  · Этап 03 Удержание «Повторный контакт · напомнить о ценности» (01 Новый
  повод, 02 Через ценность, 03 Мягкое приглашение). AI generation is dropped.
- Company 5A tools as separate blocks: PR-публикации · Сервис требует выбора;
  Статьи / кейсы · Tilda Потоки; Блог; Письма о брошенной корзине · Внешний
  сервис - требует выбора; Email-рассылки · Unisender; Реферальная программа ·
  Промокоды Tilda; Программа лояльности · Внешний сервис - требует выбора;
  Карточка организации · Яндекс Бизнес / Яндекс Карты; Карточка организации ·
  Google Business Profile; Онлайн-чат · JivoChat (виджет Tilda); Онлайн-оплата ·
  ЮKassa / CloudPayments / Т-Банк / Робокасса; Сбор отзывов · Яндекс Отзывы и
  Яндекс Карты.
- Контент-план · Компания «Единый план продвижения»; Визуализация идей
  контент-плана · Компания; Маркетинговый календарь событий (embedded).
- Product («Селектор и стратегическая основа относятся к выбранной позиции
  каталога.»): Что мы доносим до клиента · Продукт/Услуга (same model, «Gate 0 ·
  Оффер продукта ↗»); Контент-план · Продукт/Услуга; Визуализация идей
  контент-плана · Продукт/Услуга; Яндекс Директ / Поиск; Яндекс Директ / РСЯ;
  Яндекс Директ / Мастер кампаний; Таргет · VK Реклама; **Ретаргетинг · VK
  Реклама** (not described below — write it before porting). Telegram / Meta
  paid-social forms are not product blocks on live.
- Inventory: [04-live-inventory.md](04-live-inventory.md).

### Единый креатив и его материалы (#223)

The current Gate 3 message block approves one complete creative for the company
or the selected product/service. Its headline, description, CTA, prepared photo
or video link and landing link are saved as an immutable version, together with
its scoped Gate 0–2 source revision. The proposal is a hypothesis pending
comparable results. Missing LTV or repeat-purchase data does not prevent
approval of a first-order creative. A changed source marks the related version
and its materials for review. Reapproval creates a new version and never
replaces manually edited material text.

The earlier three stage choices remain available as alternatives. Existing
activities and calendar publications retain their text, date, status and media.
The user may explicitly associate an older activity or calendar publication with
the approved version. Newly prepared format/platform materials are backed by the
original marketing calendar event, so a date change is reflected in both
calendar views without another publication. Prepared campaign materials are
shown apart from owned publication coverage. Company and product scope are
explicit and the shared calendar includes scheduled activities across all
owners. The company РСЯ launch can store references for three prepared video
ratios without changing the images or the launch/publication status.

The legacy controls described below remain for reviewing the saved alternatives
and existing plan records. Selecting all three alternatives does not approve the
full creative.

### Что мы доносим до клиента · Компания (live 2.3.526)

Storage: `implementation_messages` (project, scope `company` | `product:<uuid>`,
stage, three variant texts, chosen slot). Domain:
`crates/domain::implementation_message`. The product block: «Что мы доносим до
клиента · Продукт/Услуга» below.

- **Stages** (keys `discover` / `consider` / `return`), each with three variant
  slots and the labels listed above. An empty slot shows «Формулировка пока не
  задана».
- **«Редактировать»** opens an editor under the stage (one editor at a time):
  «Текст варианта» (maxlength 240, counter «N / 240»), «Применить вариант»,
  «Закрыть». The text is trimmed; empty → refused; > 240 characters → refused;
  the same text is a no-op. Editing a chosen variant keeps the choice. Applying
  closes the editor.
- **«Выбрать»** (disabled while the slot has no text) chooses the variant for
  its stage; on the chosen card it reads «Снять выбор» and clears the choice.
  The card status reads «Выбран для этапа» / «Вариант»; the stage head reads
  «Выбран №N» / «Не выбран»; above the carousel «Итоговое сообщение выбрано» +
  the full text, or «Сообщение не выбрано».
- **Card text:** whitespace collapsed, cut to 110 characters at the last space
  past half the limit (hard cut otherwise) + «…».
- **Carousel:** the focused card starts at the chosen one, else 02; ‹ ›
  (disabled at the ends), dots, «0N / 03», «Свайп / ← →», ← → Home End on the
  focused carousel. Only the focused card is interactive.
- **Status and count:** «Выбрано N из 3» counts stages with a chosen variant
  that has text. N = 0 → not started, pill «Черновик» (variants without a choice
  stay «Черновик»); N = 3 → ready, «Выбрано»; else in progress, «Выбрано». (Live
  adds «Согласовано» / «Требует пересмотра» after «Сверить и подтвердить» and
  source changes — not ported.)
- **«Источники сообщения»** under «Итоговое сообщение»: until a current company
  offer exists — an offer with its unified wording whose segment, when it names
  one, is active and described — «Для генерации нужен актуальный оффер с
  доступными связями в стратегической основе.» + «Gate 0 · Оффер компании ↗».
  The AI button «Сгенерировать варианты с ИИ» and «Вариант ИИ» suggestions are
  dropped (TECH.md: no AI).
- **«Логика формирования + Проверка и источники»:** ported — «Стратегическая
  основа», «Исходные данные и источники», «Смысловая основа и согласование»
  (read-only: the question rail and the summary), «Сверка с 10 вопросами
  маркетинга» (the preliminary GURU assessment) and «Методологическая основа»
  (Котлер и Келлер, Модель 5A, Кристенсен, Юнг, Бернейс, Apple / Джобс with
  their links); rules in «Логика формирования · факты сообщения» below. Not
  ported yet: the draft and approval part of «Смысловая основа и согласование»
  («Собрать черновик» → editor «Бренд-обещание» / «Опорное сообщение 1–3» each
  with «Источник», «Черновик сохраняется автоматически.», «Сверить и
  подтвердить» → «Подтвердить», «История и изменения»; it needs draft and
  approval storage), the formal check line of the 10 questions once a draft
  exists, the variant editor's «Источник» select (facts with a value and no
  list) and «Источник изменился» staleness (needs per-variant source snapshots),
  the variant editor draft autosave. «Сверить с ИИ» is dropped (TECH.md: no AI).

### Логика формирования · факты сообщения (live 2.3.526, compared 2026-12-06)

Legacy `gate4-five-a.js` `g4MessageFacts`, `g4MessageCompanyFacts`,
`g4MessageProductFacts`, `g4MessageBindingOptions`, `g4MessageStrategyHtml`,
`g4MessageSourcesHtml`, `g4MessageReview`, `g4MessageAuditRows`,
`g4MessageCriteriaHtml`. Domain: `crates/domain::implementation_message_logic`;
API `GET /api/projects/{id}/implementation/message/logic` and
`GET /api/projects/{id}/products/{product_id}/implementation/message/logic`
(read-only, no storage). The disclosures inside «Логика формирования + Проверка
и источники», in order: «Стратегическая основа», «Исходные данные и источники»,
«Смысловая основа и согласование», «Сверка с 10 вопросами маркетинга»,
«Методологическая основа». All closed by default (legacy remembers each one's
state per browser); the facts load on the first open.

**Facts.** Each fact has a label, a value (its non-empty trimmed parts joined by
« · »; a list fact keeps every entry and shows the first ones), a certainty —
Подтверждено / Гипотеза / Нет данных (no value) / Противоречие — and the gate of
the field it opens («Gate N»; none when there is nothing to open). Records the
rewrite cannot «confirm» (segments, offers, JTBD, positioning — legacy
`confirmation_status` and offer versions) stay Гипотеза.

**Binding.** Legacy builds offer × JTBD × segment bindings and lets the AI pick
one; without AI the message is bound only when exactly one binding exists.
Company: every offer with text × the described active segments (only its own
segment when it names one; an offer whose segment is not described or not active
gives none; no segments → the offer alone). Product: offers with text × JTBD
with text × the product's segments (product offers and JTBD name no links in the
rewrite, so every combination counts). Without a single binding the binding
facts (company: Сегмент компании, Потребность аудитории компании, Рациональный
аргумент бренда, Эмоциональный мотив · гипотеза, Социальное подтверждение ·
проверить, Оффер компании, Действие клиента; product: Сегмент выбранной позиции,
Задача клиента · JTBD, Рациональный аргумент продукта, Эмоциональный мотив ·
гипотеза, Оффер продукта, Действие клиента) stay empty, as on live before
generation.

**Company facts** (Gate 0 unless noted): Цель бренда · Компания (unified); Цели
компании (active goals with a description: description · metric key · target ·
deadline · allowed cost); Сегмент компании (bound segment) and Потребность
аудитории компании (its «need response»); Сегменты компании (only with more than
one active segment: their wordings); Практическая польза бренда (brand
«functional»); Рациональный аргумент бренда / Эмоциональный мотив · гипотеза /
Социальное подтверждение · проверить (bound offer rational / irrational /
social); Позиционирование компании (unified); УТП компании (only with a value;
Подтверждено when the block is ready); Оффер компании and Действие клиента
(bound offer, primary CTA); Офферы и действия по сегментам (only with more than
one offer: «segment label · offer · CTA» of offers with text whose segment, if
any, is active); Профиль компании (passport niche · description · geography);
Подтверждённые поисковые фразы компании (confirmed phrases, Подтверждено);
Поисковые намерения аудитории компании (the confirmed phrases and the demand
phrases with «Запросы» > 0, case-insensitive repeats dropped, grouped by query
intent — markers: Информационное «как, что, почему, зачем, когда, инструкция,
советы, объяснение, обзор, что такое», Транзакционное «заказать, купить,
записаться, вызвать, оформить, оставить заявку, заказ», Коммерческое «цены,
цена, стоимость, прайс, лучший…, сравнить, сравнение, отзывы, условия, сколько
стоит», Навигационное «контакты, адрес, телефон, официальный сайт, режим работы»
as whole words — largest group first, «Без явного маркера намерения» last, each
«<intent> · <count> · <first three>»; Подтверждено when any phrase has an
intent); Показатель и целевое значение (primary goal metric · target, both
needed); Цель, срок и бюджет · допущения (primary goal description · deadline ·
budget, deadline and budget needed); Цели компании, Показатель и Цель, срок и
бюджет always carry the Gate 0 badge, even without a goal (as on live); Gate 1:
Наблюдения по спросу · Gate 1 («phrase · Запросы» with Запросы > 0,
Подтверждено), Альтернативы в сравнении (competitor domains), Наблюдения о
предложениях конкурентов («domain · positioning · strengths · weaknesses» for
competitors with notes), Оффер и действие на главной странице (Gate 1 home hero
fields — not ported, always Нет данных; source badge Gate 1); Gate 2: Сайт
компании (the Gate 0 platform home page, else the passport website; Подтверждено
when «Домен и HTTPS» is ready), Проверка маршрута клиента (only with a URL and
the domain service needed: «Маршрут проверен.» / «Проверка выявила проблему
маршрута.» (Противоречие) / «Доступность текущего маршрута не подтверждена.»),
Проверка получения заявки (unless «Заявки» is not needed: «Последняя проверка на
текущих настройках пройдена.» / «На текущих настройках проверка не пройдена.»
(Противоречие) / «После последней проверки настройки изменились.» / «Тест пока
не подтверждён.»), Проверка целевого действия в аналитике (unless the Metrika
goal unit is not needed: the goal name (company goal registry not ported: empty)
· «Целевое действие проверено.» / «Проверка выявила проблему цели.»
(Противоречие) / «Работа целевого действия не подтверждена.»).

**Product facts:** Цель бренда · Компания and Цели компании (the company's);
Сегмент выбранной позиции, Задача клиента · JTBD (the bound JTBD sentence),
Рациональный аргумент продукта, Эмоциональный мотив · гипотеза, Оффер продукта,
Действие клиента (binding); Описание позиции (the approved description;
Подтверждено when ready; an approved description of a block that is not ready
reads «Требует пересмотра»); Отличие продукта (own USP, else own positioning);
Позиционирование продукта (own record only); УТП продукта (only with a value);
Основной поисковый интент (only with a value: «Поисковый интент» of
«Стратегическая основа · Продукт/Услуга»); Подтверждённые поисковые фразы
позиции (confirmed phrases not pinned to another product, Подтверждено); Gate 1:
Наблюдения по спросу · Gate 1 (product demand phrases with «Показы» > 0 as
«phrase · Показы»; the value shows the first 8), Альтернативы в сравнении /
Наблюдения о предложениях конкурентов (the product comparison), Результат для
клиента, Условия, доставка и гарантии, Цена для клиента (Gate 1 product page
context fields — not ported, Нет данных, no gate), LTV · модель продукта,
Сценарий повторной покупки, Целевой ориентир по стоимости действия, Конверсия
заявки в продажу · вход прогноза (unit LTV and ad limits — not ported, Нет
данных); Gate 2: Маршрут продукта (the product URL; Подтверждено when
«Посадочная страница» is ready), Проверка маршрута клиента («Проверка текущего
маршрута не завершена.» when unconfirmed), Проверка получения заявки (from the
«Заявки» outcome: current «Работает» / «Не работает», saved for an older route →
«После последней проверки настройки изменились.», none → «Тест пока не
подтверждён.»), Проверка целевого действия в аналитике («Основное действие» ·
the current Метрика conversion test, step 3. Only Ready confirms the action.
Problem reports a conflict. NotNeeded omits the fact. All other states are
unconfirmed). With a bound JTBD only the phrases of its JTBD tab (the main JTBD
→ «primary», another → its additional tab) stay in the phrases and observations.
«Общие боли и барьеры продукта · Gate 1» needs the Gate 1 analysis map — not
ported, never shown.

**«Стратегическая основа»:** company — the rows Цель бренда · Компания, Цели
компании, Сегмент компании, Сегменты компании, Позиционирование компании, УТП
компании, Оффер компании, Офферы и действия по сегментам, Действие клиента
(Сегменты / Офферы / УТП only with a value). Product — the Gate 0 panel
«Стратегическая основа · Продукт/Услуга» (JTBD, Сегмент ЦА, Поисковый интент,
УТП, Оффер + CTA, Название продукта/услуги, Утверждённое описание, Посадочная
страница, Позиционирование) and under it Цель бренда · Компания and Цели
компании.

**Source row:** «Gate N», the label (a link to the field; aria «Открыть источник
· Gate N · <label>»), the status «<kind> · <certainty>» where kind is empty for
strategy rows, «Исследование» for phrases, observations and competitors,
«Аналитический вывод» for LTV, repeat purchase, forecast, metric and intent,
otherwise «Факт» (Подтверждено) / «Гипотеза» (Гипотеза) / none; «Требует
пересмотра» replaces the certainty for a description under review. The text: a
list shows its first three entries (cut to 180 characters at a word) and «Полный
список · N»; a value is cut to 180 characters with «Полный текст»; no value →
«Нет данных».

**«Исходные данные и источники»** («N фрагмент / фрагмента / фрагментов» = facts
outside the strategy with a value), in the reading order Потребность / задача,
Сегмент, Результат, Выгода, Эмоция, Отличие, Позиционирование, УТП, Оффер,
Действие, Цель бренда, Доказательство, Описание, Профиль компании, Сегменты,
Офферы, Цели, Прогноз, Показатель, Интент, Фразы, Наблюдения, Оффер на главной,
Цена, Альтернативы, Наблюдения о конкурентах, Боли и барьеры, LTV, Повторная
покупка, Маршрут, Проверка маршрута, Проверка заявки, Проверка цели (strategy
facts excluded): «Нажмите на название источника, чтобы открыть его поле в GURU.»
(or «В этом контексте пока нет исходных данных.»), the rows with a value, then
«Источники без данных · N» with the empty ones.

**«Смысловая основа и согласование»** (legacy `g4MessageDecisionHtml`,
`g4MessageLogicChainHtml`, `g4MessageSummaryHtml`; domain `formulation`,
`summary`; read-only — without draft storage the state is «no draft, nothing
generated»):

- **Rail** (`G4_MESSAGE_FORMULATION`, test `message_logic_formulation_rail`):
  Кому? [Сегмент, Уточнение аудитории] · Зачем клиенту? [Потребность, Эмоция,
  Отзывы клиентов] · Что ищет? [Интент, Фразы, Наблюдения] · Чего хотим
  добиться? (always the three stages «Знакомство · Первое касание · кто мы и
  какую ценность создаём», «Выбор · …», «Удержание · …») · Что предлагаем?
  [Оффер, Выгода, УТП, Отличие, Позиционирование] · Почему поверят?
  [Доказательство, Проверка маршрута, Проверка заявки — only confirmed ones] ·
  Как сказать? [none] · Что должен сделать клиент? [Действие]. Each question
  shows its facts with a value («<value cut to 160> <certainty>», «Требует
  пересмотра» for a description under review) and their source buttons «Gate N ·
  <label> ↗»; without one: «Связка определяется при генерации итогового
  сообщения.» (Кому / Зачем / Что предлагаем / Действие while several bindings
  exist and none is chosen), «Подтверждённых доказательств пока нет.» (Почему
  поверят?), else «Недостаточно данных.».
- **Summary** (test `message_logic_summary_without_draft`): «Кому и в какой
  ситуации» — Сегмент and Потребность with a value (each cut to 150 with «Полный
  текст»); with one of them «Ситуация выбора не описана.» / «Сегмент не
  указан.» + the source button of the other; with none «Уточните сегмент и
  задачу клиента.» + «Gate 0 · Сегмент … ↗». Product: then «Основной поисковый
  интент · <value> · гипотеза». «Главное сообщение» — the bound offer (260) +
  «Исходная формулировка», else «Добавьте исходный оффер или соберите
  черновик.» + the offer button. «Почему это важно» — «Добавьте опорные
  сообщения в черновик.». «Почему нам можно верить» — a confirmed proof (135) +
  «Доказательство ↗», else «Пока не подтверждено.» + «Уточнить доказательство ↗»
  (only when the proof has a field: the company). «Предлагаемое действие
  клиента» — the action (100) + «Источник действия ↗», else «Целевое действие не
  указано.» + the action button. Then «Выбор варианта сразу обновляет итоговое
  сообщение. Здесь можно отдельно сверить источники.».
- Not ported: «Собрать черновик» and everything after it (needs draft storage).

**«Сверка с 10 вопросами маркетинга»** (preliminary assessment; the AI check
«Сверить с ИИ» and its saved verdicts are dropped): the intro «Автоматически
проверяются заполненность, повторы и актуальность указанных источников. …»,
«Формальная проверка станет доступна после создания черновика.» (no draft
storage yet), «Предварительная оценка GURU по данным Gate 0–2 · <n · Готово / n
· Частично / n · Не подтверждён / n · Противоречие>» (non-zero only), «Как
присваиваются статусы?» (Готово · достаточные подтверждённые данные; Частично ·
есть предметный ответ с пробелом; Не подтверждён · отсутствуют критические
данные; Противоречие · значимые источники расходятся; Требует пересмотра ·
использованный источник изменился), then ten questions «01 … 10» with a pill:
Проблема клиента [problem]; Идеальный клиент и ситуация выбора [audience,
problem, demand; company also intent]; Конечный результат для клиента [result];
Выгода клиента [benefit]; Ценность с учётом издержек клиента [benefit, price];
Конкурентное позиционирование [difference, competitors]; LTV [ltv];
Маркетинговая гипотеза и измеримый результат [audience, problem, offer, action,
metric]; Повторные продажи [repeat]; Прогнозируемые факторы [forecast]. Verdict:
a source in conflict → Противоречие («Выбранный оффер связан с неактуальным
сегментом. Сверьте сегмент в исходном оффере.»); a source absent from the scope
or empty → Не подтверждён («Нет исходных данных — <labels>.»; absent labels:
Поисковые намерения аудитории, Цена или издержки клиента, Данные для модели LTV,
Сценарий повторной покупки); all confirmed → Готово («Все источники, необходимые
для вопроса, подтверждены.»); otherwise Частично (the question's hint). Body:
«Ответ» (up to two sources with a value «<label> · <value cut to 105>», else «В
источниках этого контекста нет ответа.»), «Почему — <verdict>», «Чтобы получить
статус «Готово»» (the hint; «Сохраните актуальные подтверждения источников.»
when ready), «Где исправить» (the sources with a field: «Gate N · <label> ↗»,
«Паспорт проекта · …» for the profile, «… · Юнит-экономика этой позиции» for
unit facts; else «В этом контексте нет адресного поля для исправления.»),
«Основание» (the sources with a value, else «Проверяемых сведений по вопросу
пока нет.»).

### Что мы доносим до клиента · Продукт/Услуга (live 2.3.526)

The same model, stored per catalog product (scope `product:<uuid>`, API
`/projects/:id/products/:product_id/implementation/message`, `Scope::Product` in
`crates/domain::implementation_message`). Differences from the company block:

- It sits in the product section («Продукт/Услуга», «Селектор и стратегическая
  основа относятся к выбранной позиции каталога.») under the shared «категория →
  позиция» selector (one selection for every gate); nothing is shown until a
  product is selected. Each product has its own variants and choices; the
  company's are separate.
- Title «Что мы доносим до клиента · Продукт/Услуга»; the count reads «<название
  позиции> · Выбрано N из 3» (the company block: «Компания · Выбрано N из 3»).
- Stage names, purposes, variant labels, statuses, empty states, the editor and
  the carousel are the company ones word for word.
- **Current offer:** one of the product's own offers (Gate 0 «Оффер и CTA ·
  Продукт/Услуга») with its unified wording. Product offers name no segment in
  the rewrite, so no segment condition applies (legacy builds offer × JTBD ×
  segment bindings; with no JTBD or segment links on the offer every offer with
  text gives at least one). Until then «Для генерации нужен актуальный оффер с
  доступными связями в стратегической основе.» + «Gate 0 · Оффер продукта ↗»
  (opens the Gate 0 product block).
- «Логика формирования + Проверка и источники»: ported as for the company.
  «Стратегическая основа» shows the product's «Стратегическая основа ·
  Продукт/Услуга» summary (JTBD, Сегмент ЦА, Поисковый интент, УТП, Оффер + CTA,
  Название продукта/услуги, Утверждённое описание, Посадочная страница,
  Позиционирование — the Gate 0 panel itself) and under it the rows «Цель бренда
  · Компания» and «Цели компании». Not ported: the same parts as for the
  company.
- The selector's per-product readiness for Gate 3 is not computed yet (every
  product counts as not ready, «0/N готово»).
- Message rows of a deleted product are not removed (no foreign key on the
  scope); they are unreachable.

### Company 5A tools (live 2.3.526)

Storage: `implementation_tools` (project, scope `company`, tool, chosen
service). Domain: `crates/domain::implementation_tools`. API:
`GET /api/projects/{id}/implementation/tools`, `PUT …/tools/service`.

- **Placement on live:** the tool cards live inside «Контент-план · Компания».
  Each plan-linked group «<group> · Инструменты реализации» (PR / публикации,
  Блог / SEO-статья — «Статьи / кейсы» and «Блог · Компания», Брошенная корзина,
  Email-рассылка, Лояльность / рекомендации) is first built into «Рекомендации
  по работе с инструментами» and then parked in a hidden pool, from which it
  docks under an idea of its plan row («Открыть инструмент»); Блог / SEO-статья
  sits under the plan by default. «Рекомендации по работе с инструментами»
  (collapsed) keeps «Карточки организации», «Чат / онлайн-оплата», «Сбор
  отзывов» and the five 5A stage explanations (Aware … Advocate; texts in
  `ru.json` `implementation.tools.stages`). **Rewrite:** as live since the
  content plan was ported — see «Контент-план · Компания» «Tool docking».
- **Tools** (stage · title · service · note): aware PR-публикации · «Сервис
  требует выбора»; appeal Статьи / кейсы · Tilda Потоки; ask Карточка
  организации · Яндекс Бизнес / Яндекс Карты, Карточка организации · Google
  Business Profile, Онлайн-чат · JivoChat (виджет Tilda); act Онлайн-оплата ·
  ЮKassa / CloudPayments / Т-Банк / Робокасса («Платёжные системы Tilda»),
  Письма о брошенной корзине · «Внешний сервис — требует выбора» («Tilda не
  умеет отправлять письма о брошенной корзине»); advocate Email-рассылки ·
  Unisender, Сбор отзывов · Яндекс Отзывы и Яндекс Карты, Реферальная программа
  · Промокоды Tilda, Программа лояльности · «Внешний сервис — требует выбора»
  («В Tilda нет программы лояльности»). Card title «<title> · <service> ·
  Компания»; the service also shows under it, then the note.
- **«Сервис»** (only PR-публикации, Письма о брошенной корзине, Программа
  лояльности): input «Название выбранного сервиса», saved while typing; the
  title and caption show the typed service, empty → the default service. Leaving
  the card within the app sends any pending edit. Trimmed, ≤ 200 characters;
  other tools refuse a service.
- **Visibility:** a card is hidden when Gate 0 switched its tool off
  (`marketing_view::disabled_tools` on the tool id: `yandex_organization` →
  `yandex_business`, `google_organization` → `google_business`, `email_crm` →
  `email`, `abandoned_cart` goes with the email family). A group without visible
  cards is not shown.
- **Status:** «Не требуется» when the tool serves Gate 0 channels (rows whose
  «канал платформа тип» matches, case-insensitive: PR
  `(^|\s)pr(\s|$)|pr-публикац|пиар`; Yandex card
  `яндекс.*(бизнес|карты)|yandex.*(business|maps)`; Google card
  `google.*business`; email `email|e-mail|unisender|рассылк`; reviews
  `яндекс.*(карты|отзывы)`) and every such row is «Не требуется». Otherwise
  «Статьи / кейсы» follows its executor, the Gate 0 «Портфолио / кейсы» platform
  page, with «Открыть исполнитель» → Gate 0 «Текущее состояние маркетинговой
  системы»; every other tool «Нет реализации».
- **Executor «Портфолио / кейсы»** (live 2.3.526
  `g3ExecutionGate0ExtraResultV282`;
  `implementation_tools::portfolio_progress`): live has no dedicated portfolio
  block, cards or sidebar unit. The executor is a page added by hand in Gate 0
  «Платформа» (usually «Страницы, усиливающие конверсию» → «+ Добавить
  страницу») whose trimmed name is exactly «Портфолио / кейсы» (either group
  counts; only the first such page is read). Progress → «Готово», else «Не
  начато» (also when no such page exists). Legacy progress is «status set, URL
  or comment filled»; hand-added pages have no status or comment field on live
  (nor in the rewrite), so progress = its URL is filled. «Открыть исполнитель»
  (legacy `g3ExecutionHrefV282` + `g3ProductJourneyFocusSource`, target
  `gate0-extra`) goes to Gate 0, opens «Текущее состояние маркетинговой
  системы», brings the «Портфолио / кейсы» row to the centre, highlights it for
  ~4 s and focuses its URL field; without such a page it brings the block into
  view (`apps/web/src/features/implementation/executor-reveal.ts`). Note: legacy
  aims at the row's status field, which hand-added rows do not render on live
  2.3.526, so live itself only opens the card; the rewrite focuses the row as
  the legacy code intends.
- Not ported: legacy saved implementations from the old Gate 3 5A map
  (`gate4.implementations` linked through `gate3Gate4StructureV290`: embedded
  cards and their status), the organization cards' «Сохранённая запись ·
  <product>» (a product campaign record of the matching channel → «Готово»),
  «Действия из календаря · N» (calendar), the docking of the blog group under AI
  article ideas.

### Контент-план · Компания (live 2.3.526)

Legacy `gate4-funnel-readiness.js` (`g4SmmStrategyHtmlV298` with `companyPlan`,
`g4SmmFormatsProjectionHtmlV305`, `g4SmmCompanyPeriodHtmlV1`) and
`gate4-five-a.js` (`G4_COMPANY_PROMOTION_*`, `g4CompanyPromotion*`); storage
`gate4SmmStrategyV298` (`planningPeriod`, `promotionBase`),
`gate4SmmContentV299.ideas` (activities carry `promotionRowId`,
`promotionTopic`, `messageStageV1`, `messageTextV1`, `scheduledDate`),
`ui.g4PromotionToolIdeaV1` (tool placement). Rewrite storage: `content_plans`
(period, base), `content_plan_activities`, `content_plan_tool_docks`. Domain:
`crates/domain::content_plan`. API:
`GET /projects/{id}/implementation/plan?priority=`, `PUT …/plan/period`,
`PUT …/plan/base`, `POST …/plan/activities`, `PATCH` /
`DELETE …/plan/activities/{activity}`, `PUT …/plan/tools`.

- **Header:** «Контент-план · Компания», «Единый план продвижения» (no status
  pill). Body: «Единый план продвижения», the period bar, the priorities, the
  progress, the three direction sections, «Блог / SEO-статья · Инструменты
  реализации» under the plan, then «Рекомендации по работе с инструментами»
  (collapsed).
- **Период планирования:** «Количество» (1–999) × «Единица периода» (Недели /
  Месяцы / Кварталы / Годы; a month = 52/12 weeks, a quarter 13, a year 52). The
  period starts on the Monday of the current week; months, quarters and years
  start on the first day of that Monday's month, quarter or year. Label «30
  ноябрь – 6 декабрь 2026» (month names in the nominative, as legacy `Intl`
  `month: long`), «1–30 ноябрь 2026» inside one month. The rewrite takes «today»
  in UTC (legacy: the browser's day). The company and product forms save both
  fields together after a short pause and send any pending save on navigation.
- **Приоритеты продвижения** (a view setting, not stored; default «Обязательный
  минимум»): hints «3 публикации других форматов и 3 SEO-статьи в неделю. Одна
  кампания при готовности и бюджете.» / «Подключайте дополнительные форматы по
  цели и доступным ресурсам.» / «Используйте подтверждённые результаты Gate 4
  для оценки возможности масштабирования.» / none. «К плану и календарю ↓» opens
  «Визуализация идей контент-плана · Компания» at «Что нужно сделать». The
  priority is shared with the visualization. **Базовый план** rows: the short
  video, the blog, the «Выбор» format, the main ad, and in «Обязательный
  минимум» also «Охватная реклама»; the other rows read «Дополнительно». Shown
  rows: Обязательный минимум — the base rows; Повышение эффективности — the
  additional rows + the short video + «Охватная реклама»; Масштабирование — none
  (instead «Масштабирование пока не рекомендовано», «Для компании пока нет
  подтверждённого прибыльного результата кампании в Gate 4.», «К оценке
  эффективности», «Открыть все форматы»; Gate 4 results are not ported, so this
  is always the text); Все форматы — all. A direction without shown rows is
  hidden; planned activities follow their row.
- **Состав базового плана** (collapsed): «Формат для этапа «Выбор»» (Фото / кейс
  · Карусель / подборка; default the case — the carousel when the case has no
  platform left and the carousel has one) and «Основная реклама»
  (Перфоманс-реклама · Охватная реклама · Без платного запуска; saved, else
  «Перфоманс-реклама» — the legacy default from paid campaign budgets, Gate 0
  channels, company semantics and the brand goal is not ported), «Ориентиры
  зависят от спроса, бюджета и ресурсов проекта.», «Готовность к трафику · Gate
  2».
- **Выполнение плана:** «Базовая норма: N публикаций за период» = round(weeks
  × 2) videos + round(weeks × 1) «Выбор» posts + round(weeks × 3) articles;
  «Компания · 40%» plans round(N × 0.4), «Продукт / Услуга · всего · 60%» the
  rest; each line «План», «Создано», «Выполнено N%» (created / plan, 100% when
  the plan is 0), «Осталось», «Опубликовано». Rewrite: company «Создано» = ready
  «Блог · Компания» articles whose «Дата публикации» (else creation day) falls
  in the period; «Опубликовано» and the product side's «Создано» /
  «Опубликовано» stay 0: legacy fills them only from SMM publications (company
  ones and those of every product plan), which are not ported. The product plans
  do not change the company's «Продукт / Услуга · всего · 60%» «План» (it is the
  rest of the company's own base norm).
- **Directions** «Знакомство», «Выбор», «Удержание» (the message stages).
  Columns: Основная задача · Формат · Темы · Итоговое сообщение · Действие ·
  Объём контента · Идеи · Площадки. Rows: the formats by 5A stage of their task
  (aware → Знакомство; appeal / ask / act → Выбор; advocate → Удержание), then
  the activities: Знакомство — Короткое вертикальное видео, PR / публикации,
  Охватная реклама; Выбор — Карусель / подборка, Фото / кейс, Блог / SEO-статья,
  Длинное видео, Перфоманс-реклама, Ретаргетинг, Брошенная корзина; Удержание —
  Stories, Email-рассылка, Лояльность / рекомендации. Tasks, topics, platforms
  and kinds («Собственные», «Платные», «Внешние») in `ru.json`
  `implementation.plan`. The reach ad row and its draft cards use the Gate 0
  availability of VK Ads and РСЯ. When both placements are disabled, the reach
  recommendation is hidden in both plans. Volumes (weeks = period length): video
  round(w×2) «за период» / «2 в неделю» (improve: round(w×3), «+1 в неделю при
  недостаточном охвате»); blog «3 статьи в неделю» / round(w×3) «за период»; the
  «Выбор» format round(w) / «1 в неделю»; the main ad «При готовности и бюджете»
  / «Доступен черновик»; the other of case / carousel «До N за период» / «При
  необходимости»; long video «1 в месяц»; stories «N активных дней за период» /
  «3 активных дня в неделю»; email «1–2 в месяц» / «При наличии согласий»; paid
  «По медиаплану» with «Яндекс: от 14 дней для оплаты за просмотры» / «ЕПК:
  контроль через 14–21 день» / «При подходящей аудитории»; PR «По инфоповоду»;
  cart and loyalty «По событию». «Итоговое сообщение» = the chosen variant of
  the stage in «Что мы доносим до клиента · Компания», else «Сообщение не
  выбрано» and «Перейти к этапу ↗» under the section.
- **Gate 0 visibility:** format platforms Gate 0 switched off are dropped (the
  blog adds «Блог / Tilda Потоки»); an activity row is left out when Gate 0
  switched its tool off (`pr`, `paidReach`, `paidSearch`, `retarget`,
  `abandoned_cart`, `email`, `loyalty`); «Перфоманс-реклама» lists «Поисковое
  объявление» unless `yandex_search` and «Объявление в РСЯ» unless `yandex_rsya`
  is off, and is left out when both are.
- **Topics and actions:** a topic button selects (again: clears) the row's topic
  (view state). Format rows: «Сформировать идею» is the AI idea generator —
  dropped (TECH.md), the button stays disabled. Activity rows: «Запланировать»
  (disabled without a topic or a message; paid rows add «Черновик · запуск
  отдельно») plans an activity with the row, the topic and the current message;
  when one exists for that topic and message the topic shows ✓ and the button
  reads «Открыть активность» (opens the card). The same row, topic and message
  cannot be planned twice. «Идеи» counts the row's activities
  («Перфоманс-реклама»: of its available topics).
- **Сформированные идеи:** the direction's activities in planning order, else
  «Пока нет идей». Card: «Идея №N» (N = place among all planned activities), «№N
  · Компания · <row> · <topic>», «✓ <topic> → <message>», «Удалить активность»
  (confirm «Удалить идею со всеми данными? В GURU это действие необратимо.»),
  «<row> · <platforms> · Запланировано | Черновик», «Дата планирования». Paid:
  «Подтвердите готовность кампании и бюджет в рекламном кабинете. Планирование
  не запускает рекламу.», «Связанный органический материал» (only «Без привязки»
  — format ideas are AI-made and not ported).
- **Tool docking («Открыть инструмент»):** an activity of PR / публикации,
  Брошенная корзина, Email-рассылка, Лояльность / рекомендации (when its group
  has a visible tool) shows «Открыть инструмент» (`aria-expanded`); it docks the
  group «… · Инструменты реализации» under the activity (one place per group;
  again: parks it). Undocked groups are parked (hidden pool); deleting the
  activity parks its group. «Блог / SEO-статья · Инструменты реализации»
  («Статьи / кейсы · Tilda Потоки» + «Блог · Компания») sits under the plan.
  «Рекомендации по работе с инструментами» keeps «Карточки организации», «Чат /
  онлайн-оплата», «Сбор отзывов» and the five 5A stage texts.
- Not ported: AI format ideas and everything on them (scenario, platform texts,
  publications, readiness, «Подготовить статья» → blog), the paid campaign
  editors («Добавить настройки», channel / budget / «Цель измерения», Gate 2
  readiness context, the «1 тестовая кампания» volume), the legacy `ad` default,
  the marketing calendar, «Действия из календаря», sidebar steps into the docked
  tools. The product plan: «Контент-план · Продукт/Услуга» below.

### Яндекс Директ / Поиск · Компания

The company paid tools below the content plan group confirmed Gate 0 phrases by
the existing search intent rules. A new draft starts with the unused phrases of
the selected intent whose company Gate 1 relevance is high or medium. The editor
saves only the checked phrases. The project keeps one assignment per company
phrase key, and released phrases become available to another group.

### Яндекс Директ / РСЯ · Компания

The company paid tools include an РСЯ draft editor. It saves the selected
company segment, platform page and manually entered interests. Current company
offers and the visible Gate 1 competitor domains are read from their sources
whenever the editor opens. Competitor domains are shown as separate
recommendations beside the interests field.

### Подготовка запуска · Компания

The Search and РСЯ cards prepare one saved company group at a time for manual
transfer to Direct. «2 Запуск» is present before the first group is created,
with «Сначала создайте группу» inside the disclosure. Search selects a company
platform page in launch settings and РСЯ uses the page saved on its group. The
resulting URL keeps the source page, existing query parameters and fragment, and
adds missing tracking parameters. Headline, ad text, offer and optional campaign
values are versioned for each group. The cabinet, counter and confirmed company
goal come from the current Gate 2 evidence. The company launch view reads the
comparison for the selected page automatically through the Gate 2 read endpoint.
It uses the campaigns currently linked to that page and the current cabinet,
counter and goal. The comparison is read-only.

Company РСЯ ads use the product image editor for uploads and direct image links.
The existing launch draft saves the images and preview choice on the selected
group. Missing images and individual image validation issues keep the group in
progress while its draft can still be saved.

Each company placement header shows its local preparation status. A confirmed
empty group list is «Не начато». All saved groups need complete launch settings,
a final landing URL and confirmed measurement for «Готово». Incomplete groups
show «В работе». If the group or launch data is unavailable, the header shows
«Нет данных».

The ad link in «2 Запуск» compares the saved GURU ad with a fresh Direct
observation for that exact account, campaign, group and ad. The comparison shows
the saved GURU revision, source time, and both values when a field differs. URL
destination and parameters are evaluated separately. Query order is immaterial,
including repeated parameter names, while dynamic placeholders are compared as
templates. Absent or ambiguous source fields stay unknown. A failed refresh or
invalidated ad link withdraws the previous confirmation. When the browser cannot
complete the refresh request, the last comparison is marked stale until the same
launch group is successfully checked again. The action button is an independent
field and has an unknown state when Direct does not return it.

The company and product Direct launch sections show the last campaign state from
«Проверить права» in the Passport. The campaign must belong to the bound
advertiser and match the selected product or the confirmed page and placement.
The read includes the campaign ID and its last successful check time. If the
latest refresh failed, the saved state is marked stale. Impressions require
confirmed Gate 4 detail for the exact page and placement. Local preparation
continues to use the launch settings.
[Direct Campaigns.get](https://yandex.ru/dev/direct/doc/ru/campaigns/get)

«Связь с объявлением Директа» is available inside the company and product Search
and РСЯ launch groups. The user selects an existing Direct group and ad for one
saved GURU ad. Candidates use the current Gate 4 registry confirmation for the
exact advertiser, placement and page. An ad confirmation takes priority over its
group and campaign confirmations. Confirmed report rows or a read-only Direct
inventory identify the ad and its parent group. An unavailable or changed
confirmation prevents the association from appearing as current.
[Direct Ads.get](https://yandex.ru/dev/direct/doc/ru/ads/get)

«Утвердить план» saves a version for the selected company group and placement in
the existing paid plan version history. It records the saved page, period and
confirmed company goal. Users enter approved budgets, clicks and conversions
explicitly. A budget for the entire campaign is a separate version that Search
and РСЯ plans for the same period can reference. The placement budget stays
empty until an allocation is approved. A later change to the draft page or goal
leaves the stored versions available. Gate 4 can link the existing company
version to a campaign using the confirmed company page key and URL, the same
placement and the exact period. Shared campaign budgets remain separate from
placement amounts. Click deviations require complete page-attributed facts;
budget and conversion deviations also require matching reporting definitions.

### Визуализация идей контент-плана · Компания (live 2.3.526)

Legacy `gate4-funnel-readiness.js` (`g4SmmVisualizationHtml` with `companyPlan`,
`g4SmmActionSummaryHtmlV299`, `g4SmmWeekCalendarHtmlV322`) and `gate4-five-a.js`
(`g4CompanyPromotionCalendar`, `…SummaryRows`, `…CoverageHtml`, `…CalendarCard`,
`…WeekControl`, `…SetFilter`, `G4_PROMOTION_CONTROL`); storage: the content
plan's ideas (`scheduledDate`),
`gate1BlogV304.articles[].promotionScheduledDate`,
`gate4SmmContentV299.calendarWeekStart`. Live places the block right after
«Контент-план · Компания». Rewrite: reads the content plan (period, priority,
base composition, activities) and «Блог · Компания»; storage
`content_plan_article_dates` (an article's calendar day; a row with no day = the
bank). Domain: `crates/domain::content_plan_calendar`. API:
`GET /projects/{id}/implementation/plan/visualization?priority=&week=`,
`PUT …/plan/articles/{article}`; activity days use
`PATCH …/plan/activities/{activity}`.

- **Header:** «Визуализация идей контент-плана · Компания» (closed by default,
  no status). Body: «Календарь показывает запланированные активности всех
  приоритетов.» and «N идей» (formulated format ideas — AI-made, not ported:
  always «0 идей»).
- **Что нужно сделать:** «<period label> · <priority>» (the plan's «Приоритеты
  продвижения»: one view setting for both blocks), the plan's progress («Базовая
  норма …», company / product lines), «Запланировано в базовом объёме: N из M
  публикаций» — per base row (short video, the «Выбор» format, the blog) the
  items on a day of the period, capped at the row's period target (round(weeks ×
  2 / 1 / 3)); M = the base norm. Under it «Реклама: готовность и бюджет не
  подтверждены» (or «Без платного запуска» when «Основная реклама» is none; paid
  readiness is not ported, so the confirmed variants never show), a progress bar
  and «Запланированные позиции по общим ориентирам форматов.».
- **Формат / активность** (columns План · В банке · Запланировано · Факт ·
  Период обучения / контроль): the plan rows shown for the priority, ordered
  short video, PR, «Охватная реклама», carousel, case, blog, long video,
  «Перфоманс-реклама», retarget, cart, Stories, email, loyalty (live
  «Обязательный минимум»: video, «Охватная реклама», case, blog,
  «Перфоманс-реклама»). Each: the label button (scrolls to and marks the plan
  row) + «Базовый план» / «Дополнительно», «План» = the first line of the row's
  «Объём контента», «В банке», «Запланировано» (items on a day of the period;
  Stories: distinct days «N дн.»), «Факт» «Нет данных» (needs publications), and
  a disclosure with the control rule text and links (`ru.json`
  `implementation.viz.control`). «Масштабирование»: one row «Условия
  масштабирования показаны в контент-плане. Все существующие активности доступны
  в календаре.».
- **Quarter:** «Q<n> <year> · Основные публикации» (the quarter of the shown
  week's Monday), «<published>/<goal>», «Осталось: N», progress; goal =
  round(weekly × 12 / 10) × 10 with the strategy default weekly 3 short videos +
  1 carousel → 50; published 0 (publications not ported). «В банке: N».
- **Форматы без использования N** / **Темы без использования N** (disclosures):
  every format × platform pair of the strategy matrix (21: format names as in
  the strategy, the blog as «Экспертный текст / статья») and the six strategy
  topics; publications of the last 90 / 21 days would remove entries (not
  ported, so the lists are always full; empty texts «Все предусмотренные пары
  использовались» / «Все темы использовались за последние три недели»).
- **Недельный календарь идей:** «<week> · понедельник–воскресенье» («30 ноября –
  6 декабря 2026», «1–7 декабря 2026», across years with both years); «Неделя»
  select — the weeks from the Monday of the period start through the period end
  (more than 52 → a date field), plus the shown week when outside; «←» /
  «Текущая неделя» / «→». The shown week is a view setting (legacy stores it in
  the workspace); without a choice it is the current week, or the period's first
  week when the current week lies entirely outside the period. Filter «Все /
  Собственные / Платные / Внешние» (view only) hides cards and recounts the
  columns.
- **Items:** planned activities («Идея №N», kind from the row) and «Блог ·
  Компания» articles (owned, row «Блог / SEO-статья»; title or «Статья без
  названия»; listed once they have a title, a summary / introduction, a safe
  http(s) public URL or a day). An article's day is its calendar day once chosen
  here, else its «Дата публикации».
- **Банк идей** («Ещё не размещены»): items without a day or with a day outside
  the planning period; the days Monday–Sunday («Понедельник» + «30 ноября») show
  the items of that day inside the period. Counts «N идея / идеи / идей», empty
  «Банк пуст» / «Нет активностей» and «Нет подходящих активностей».
- **Card:** title, «<kind> · <row label>[ · <day> when in the bank]», «Открыть»
  (activity: opens its card in the plan, switching the plan to «Все форматы»
  when its row is hidden; article: opens its editor in «Блог / SEO-статья ·
  Инструменты реализации»), «День активности» select («Банк идей», the shown
  week's days and the period's days up to 36, plus the item's own day; days
  outside the period read «<date> · вне периода»), «В банк» for an activity with
  a day; activities also drag and drop onto a day or the bank.
- Not ported: format ideas (AI) and SMM publications (so «Факт», published
  counts and unused lists stay empty / full, and «Выполнено» / «Опубликовано»
  never show on cards), the marketing calendar entries and their «Открыть», paid
  campaign confirmation. The product visualization: «Контент-план ·
  Продукт/Услуга» below.

### Контент-план · Продукт/Услуга and Визуализация идей контент-плана · Продукт/Услуга (live 2.3.526)

Legacy `gate4-five-a.js` (`g4ProductPlanRenderV1`, `g4ProductPlanSectionHtmlV1`,
`g4PlanBeginV1` / `g4PlanEndV1`, `g4PromotionExcludedV1`,
`G4_PRODUCT_PROMOTION_ROWS_V1`, `g4CompanyPromotionProgress` with
`g4PlanProductIdV1`): the company plan code run against one product's store
`gate4ProductSmmV523.byProduct[<product>]` (`strategy`, `content`). Rewrite: the
same tables with `product_id` (`content_plans`, `content_plan_activities`; null
= the company; a product's rows go with it). Domain: `content_plan::PlanScope`,
`PRODUCT_ACTIVITIES`. API: the company endpoints under
`/projects/{id}/products/{product_id}/implementation/plan` (`GET`,
`PUT …/period`, `PUT …/base`, `POST …/activities`, `PATCH` /
`DELETE …/activities/{activity}`, `GET …/visualization`); no `…/tools`, no
`…/articles`.

- **Placement:** in the product section under «Что мы доносим до клиента ·
  Продукт/Услуга» for the product chosen in the shared selector: «Контент-план ·
  Продукт/Услуга» («Единый план продвижения»), then «Визуализация идей
  контент-плана · Продукт/Услуга». Both closed by default.
- **Own plan per product:** its own «Период планирования», «Состав базового
  плана» and activities; defaults as for the company (one week, «Фото / кейс»,
  «Перфоманс-реклама»). «Приоритеты продвижения» is a view setting per product,
  shared by the product's two blocks (default «Обязательный минимум»).
- **Rows:** the six formats and only the paid activities «Охватная реклама»,
  «Перфоманс-реклама», «Ретаргетинг» (PR, «Брошенная корзина», «Email-рассылка»,
  «Лояльность / рекомендации» belong to the company). Live «Все форматы»:
  Знакомство — video, «Охватная реклама»; Выбор — carousel, case, blog, long
  video, «Перфоманс-реклама», «Ретаргетинг»; Удержание — Stories. Gate 0
  visibility, volumes, base / additional and priorities as for the company.
- **Message:** «Итоговое сообщение» and «Запланировать» use the product's chosen
  variants (`product:<uuid>`); «Перейти к этапу ↗» goes to the product message
  stage.
- **Progress:** «Базовая норма: N публикаций за период» and one line «Продукт /
  Услуга · 100%» with the whole norm as «План» (live, one week: 6); «Создано» /
  «Опубликовано» count the product's SMM publications (not ported: 0). The
  blog's articles are the company's and do not count here.
- **Cards:** «№N · Продукт/Услуга · <row> · <topic>», N = place among the
  product's activities; no «Открыть инструмент» (paid rows have none). Under the
  plan «Платные инструменты продукта · Поиск, РСЯ, ретаргетинг» (collapsed; see
  «Яндекс Директ / Поиск · Продукт/Услуга»). No «Блог / SEO-статья · Инструменты
  реализации», no «Рекомендации по работе с инструментами».
- **Visualization:** as the company's over the product's activities only — no
  blog articles (legacy `g4CompanyPromotionBlogCalendar` is empty in a product
  plan). «Формат / активность» lists the rows available in the selected product
  plan and priority. The weekly calendar includes available activities from all
  priorities. Switching a tool off hides its activities while keeping their
  saved dates and history. Quarter goal 50, the unused lists full, «0 идей».
- Not ported: nothing of «Платные инструменты продукта» besides the static
  «Ретаргетинг · VK Реклама» (Поиск, РСЯ, Мастер кампаний and Таргет · VK
  Реклама are ported — sections below), the marketing calendar's product
  entries, the per-product Gate 3 readiness in the selector.

### Яндекс Директ / Поиск · Продукт/Услуга (live 2.3.526)

A Search group's edit view can display a saved read of its linked Direct group.
Live keywords, group and campaign negatives, and each ad's variants, callouts
and sitelinks are shown alongside the preparation draft. A prepared title or
text can match the corresponding variant of the same responsive ad. Refreshing
the group creates no prepared ads and does not change planning or
launch-readiness checks.

Legacy `app.js` «Gate 4 / Поиск» (`g4sbV128Forecast`, `G4_V392_COST_STATUS`,
`g4sbV392PhraseCost`, `g4sbV395BudgetRisk`, `g4sbV140ConversionScenarios`,
`g4sbV140ForecastAssessment`, `g4sbGroupSaveReadiness`, `g4sbGroupReadiness`,
`g4sbV166JtbdReadiness`, `g4sbV407SavedDuplicateCount`,
`g4sbV405LaunchSummaryData`, `g4sbV419Period`, `g4sbV419ForecastTotals`,
`g4sbV421Checkpoint`, `g4sbV429OptimizationModel`, `g4sbV431WeeklyBudgetModel`,
`g4sbV435TargetCpaModel`, `g4sbV407GroupPhraseState`, `g4sbV407LaunchModel`,
`g4sbV131LaunchPriorities`, `G4SB_V406_*_LAUNCH_ITEMS`, `g4spProductProposal`).
Rewrite: domain `search_build`; tables `product_search_builds` (settings, launch
checks, campaign exclusions, plan context) and `product_search_groups` (groups
per JTBD); API
`GET /projects/{id}/products/{product_id}/implementation/paid-tools`,
`PUT …/implementation/search/{field,segment,checks,exclusions}`,
`POST …/search/groups`, `PUT` / `DELETE …/search/groups/{group}`,
`PUT …/groups/{group}/{phrase,fixed}`, `POST …/groups/{group}/duplicate`.

- **Placement («Платные инструменты продукта · Поиск, РСЯ, ретаргетинг»):** a
  collapsed block at the end of «Контент-план · Продукт/Услуга». Live order: the
  paid-reach rows «Яндекс Директ | РСЯ | Баннер, видео | Не начато» (cards
  «Яндекс Директ / РСЯ · Продукт/Услуга» «Медиа · Gate 0: <status> ·
  <materials>» and «Яндекс Директ / Мастер кампаний · Продукт/Услуга») and «VK
  Реклама | Лента, клипы | Карусель, баннер, видео | Не начато» (the VK paid
  section «Аудитория → размещения → креатив → запуск 0 / 9 этапов», «План /
  факт» and the card «Таргет · VK Реклама · Продукт/Услуга»); then «Яндекс
  Директ / Поиск · Продукт/Услуга» «Поиск · Gate 0: <status> · <materials>»;
  then the static «Ретаргетинг · VK Реклама · Продукт/Услуга» «Пиксель VK,
  динамический ретаргетинг» «Нет реализации». «Gate 0: …» is the channel's
  status in «Текущее состояние маркетинговой системы» («Не указан» without one);
  a card whose channel is «Не требуется» is hidden.
- **Single РСЯ card:** manually opening the Direct networks row also opens the
  РСЯ card when it is the only available tool in that row. The card can still be
  closed separately. When Мастер кампаний is also available, the row leaves the
  choice to the user.
- **Direct links:** `#g4-product-direct-search` and `#g4-product-direct-rsya`
  resolve after the selected product's paid tools load. The link opens the
  target and its ancestor disclosures, including the РСЯ platform row when
  applicable, and scrolls the card into view.
- **Card status (docs «Статус карточки»):** no fixed group → «Не начато»; every
  fixed group has phrases, the three forecast values (impressions, clicks,
  budget) and an ad title → «Готово к запуску»; otherwise «В работе».
- **Audience («Аудитория и настройки канала»):** «Сегмент аудитории» = one Gate
  1 «Целевая аудитория» portrait (none → the link «Сначала создайте сегмент…»);
  «Настройки поиска аудитории в канале» = nine free texts (География, Возраст,
  Пол, Поисковые запросы, Интересы, Сообщества, Клиентские базы, Посетители
  сайта, Похожие аудитории), ≤ 10 000 characters each.
- **Groups («1 JTBD и группы»):** one card per written Gate 1 JTBD of the
  product (main, then additional), its phrases = the JTBD's Gate 1 phrases;
  metrics per phrase = the effective Gate 1 «Объём показов/мес» (impressions),
  «Переходы/мес» (clicks), «Примерный бюджет» (budget) — read-only here. «+
  Создать группу объявлений» creates an editing group named after the JTBD with
  the JTBD's phrases not flagged «Не релевантна» in Gate 1, not excluded for the
  campaign and not held by another group (≤ 200), one empty ad, four empty
  callouts, one empty sitelink. A phrase belongs to one group: «Добавить»
  refuses a phrase of another group or an excluded one; «Исключить» moves a
  phrase to «Исключённые для кампании» (it leaves every group, stays in Gate 1),
  «Вернуть» only lifts the exclusion. Limits: ads ≤ 3 (title ≤ 56, extra title ≤
  30, text ≤ 81), callouts ≤ 50 (≤ 25 characters; at least one input stays),
  sitelinks ≤ 8 (title ≤ 30, description ≤ 60). «Дублировать» makes an editing
  copy without phrases; «Удалить» only for an editing group (its launch checks
  go with it); a fixed group refuses edits until «Вернуть в редактирование».
- **Frequency and intent grouping (company and product):** read the confirmed
  Wordstat observation and cohort band by the original Gate 1 phrase key (see
  «Спрос · Компания»). Frequency and query intent filters expose unconfirmed
  values explicitly; relevance and the JTBD remain independent. An explicit
  phrase move between editing groups is atomic, keeping one membership per
  phrase while preserving the original demand metrics. An empty company source
  draft keeps its identity and settings; its launch preparation is unavailable
  until phrases are assigned again. For company search the existing group
  forecast assessment also reads Gate 1 impressions, clicks and budget. The
  campaign forecast aggregates the distinct assigned phrases. Scenario leads are
  hypotheses at the existing scenario rates, with coverage shown for partial
  metrics and no Wordstat frequency treated as conversion evidence. The 30-day
  group budget is the forecast; a separate enforced Direct spending limit needs
  a separate campaign.
- **Copy group phrases:** copy the current group’s phrases in order, one per
  line. Show «Скопировано» for two seconds after the browser confirms the
  clipboard write. On a rejected or unavailable write, show the error and keep
  the button available for retry.
- **Group forecast («4. Прогноз группы», 30 days):** over the group's distinct
  phrases impressions / clicks / budget = sums of the known values (none known →
  «—»), coverage «Заполнено: показы a из n …». Group CPC = budget ÷ clicks.
  Phrase cost: CPC = budget ÷ clicks, index = phrase CPC ÷ group CPC;
  «Переплата» index ≥ 1.5, «Норма» ≥ 0.5, «Недобор» < 0.5 with ≥ 3 clicks,
  «Низкий охват» < 0.5 with fewer, «Нулевой спрос» without impressions, «—»
  without data. «Бюджет в зоне риска» = the budget of the «Переплата» phrases
  and its share of the group budget. Scenarios 3 / 5 / 8 %: leads = clicks ×
  rate, CPA = budget ÷ leads. «Бюджет под желаемый результат»: required clicks =
  desired leads ÷ rate, required budget = desired leads × scenario CPA; demand
  is insufficient when the clicks are below the required ones. Statuses:
  impressions / clicks «Справочно», budget «Ниже технического минимума» under
  300 ₽ (or 50 ₽ a day), phrases «Превышен лимит» over 200, clicks above
  impressions «Ошибка данных». Overall pill «Не готово» (an error), «Не начато»
  (no strategy is chosen on the product card — always), «Готово к тесту» /
  «Готово к запуску».
- **Fixation (docs «Фиксация группы»):** «Зафиксировать группу» needs a phrase,
  minus phrases, two ads with a title and a text, four callouts within 66
  characters in total, no forecast error and ≤ 200 phrases; otherwise «Не
  хватает: ключевых фраз (0 из 1), минус-фраз, объявлений (N из 2), уточнений (N
  из 4), сократить уточнения (N из 66 символов)». Group pill (docs
  `g4sbGroupReadiness`): phrases, the three forecast values and an ad title →
  «Готово», else «В работе». JTBD pill: fixed groups all ready and no editing
  group with content → ready; any fixed group or editing work → in progress;
  else not started. «Дубли фраз продукта (включая черновики)» counts a phrase
  once per extra group holding it. «Запуск №N»: fixed groups with all three
  forecast values, ranked by CPC ↑, clicks ↓, impressions ↓, then order.
- **Итоговая сводка перед запуском (fixed groups only):** budget = sum of known
  group budgets; weekly leads per scenario = Σ group leads ÷ 4.33; the period is
  today … today + 29 (live has no campaign dates on the product card: «Источник
  периода: 30-дневная база текущего бюджета»); period budget = budget × days ÷
  30, per day and per week (× 7); period leads = weekly × days ÷ 7, «примерно 1
  заявка каждые 7 ÷ weekly дня»; «Цель 10/неделю» reached when base weekly ≥ 10
  (needs clicks for every group). «Бюджет в зоне риска, суммарно» only when
  every group has risk and budget. Recommendations: risk share > 30 %, goal
  missed, groups with < 2 complete ads, groups without callouts, duplicates.
- **План контроля после запуска:** day 7 / 14 expectations = the 30-day totals ×
  day ÷ 30 (day-7 leads = base weekly), CTR = clicks ÷ impressions, CPC = budget
  ÷ clicks, CVR 5 %, CPA = budget ÷ base 30-day leads; «Итог периода» = period
  totals. Facts are «—» until Gate 4 imports.
- **Запуск («2 Запуск», «Готово N из M»):** manual checks: 16 campaign items,
  per fixed group 9 group items and 12 ad items (numbered 1–11, 14); automatic
  rows: weekly base leads ≥ 10, no duplicates between fixed groups (needs a
  group), and per fixed group «Готовность фраз» (no «Переплата», «Недобор»,
  «Нулевой спрос» or missing metrics) and callouts ready. Empty: «Готово 0 из
  18». «Предложено системой» name «Яндекс Директ / Поиск - <товар>». «Бюджет - В
  неделю» = budget ÷ 4.33 + (clicks still missing for 10 cautious leads after
  moving the overpaid budget to the campaign CPC, capped by the «Недобор»
  impression reserve) × «Недобор» CPC; target CPA = that weekly budget ÷ 10.
  «Ссылка в объявлении» = the product's Gate 0 landing without query / fragment;
  «Итоговая ссылка с UTM» = landing + `?`/`&` + the campaign's UTM template
  (empty → the recommended template to copy).
- **Утверждённый план → Gate 4:** the current forecast scales the fixed groups'
  30-day figures to the saved inclusive period. Clicks and budget require values
  for every phrase. Missing figures remain blank. Approval requires the Search
  launch checks, ready fixed groups, a landing page, the Gate 2 product goal on
  the current counter, and complete comparison settings (ISO currency, IANA time
  zone, conversion definition, attribution and VAT). The weekly lead target is
  advisory. The snapshot records the exact current forecast and its scope,
  including whether the selected goal has been tested. The external campaign ID
  is optional at approval. Identical repeat approvals reuse the latest version.
  Later forecasts and approvals preserve earlier versions in
  `product_paid_plan_versions`. Gate 4 comparison still needs to consume those
  versions.
- Not ported: AI prompt cards («Промпт для …») and the prompt lines of the
  checklist (TECH.md: no LLM); editing phrase metrics, adding / removing phrases
  and CSV import / export inside the card (Gate 1 owns them); strategy choice
  and allowed CPA (the forecast stays «Не начато», «Допустимый CPA пока не
  рассчитан»); the Direct currency from Gate 2; the РСЯ, Мастер кампаний and VK
  Таргет editors (sections below); Ретаргетинг has no editor live either.

### Яндекс Директ / РСЯ · Продукт/Услуга (live 2.3.526)

- **План РСЯ на период:** explicitly confirm the start, end and total budget in
  rubles under «Дата начала и окончания». The saved launch date can prefill the
  start. The approval records the product landing, РСЯ groups, effective
  campaign settings and the product goal on the currently connected Metrika
  counter. Click and conversion forecasts remain unknown. The weekly
  recommendation does not supply the period budget. РСЯ and Search have separate
  histories in `product_paid_plan_versions`; approvals preserve old versions and
  repeated identical submissions reuse the latest one.
- The paid-reach row shows the same status as the РСЯ card when it contains that
  card alone. A row containing «Мастер кампаний» shows statuses on the
  individual cards. Legacy `app.js` (`g4RsyaChannelCardV289`,
  `g4RsyaGroupCardReadinessV458`, `g4RsyaGroupIssuesV289`,
  `g4RsyaGroupStatusV289`, `g4RsyaAdIssuesV289`, `g4RsyaTextIssuesV289`,
  `g4RsyaImageFamilyV465`, `g4RsyaImageIssuesV289`,
  `g4RsyaCtaRecommendationV479`, `g4RsyaGroupGate1DefaultsV456`,
  `g4RsyaVolumeAssessmentV363`, `g4RsyaDirectPanelModelV533`,
  `g4RsyaCampaignIssuesV289`, `g4RsyaCampaignStatusV289`,
  `g4RsyaLaunchModelV528`, `g4RsyaLaunchBodyV453`,
  `g4RsyaPlacementDuplicateV536`, `G4_RSYA_PROMOTION_TYPES_V457`, the 54 starter
  placements). Compared with live 2.3.526 on 2026-12-06 (an empty product: card,
  groups step, launch step). Rewrite: domain `rsya_build`; tables
  `product_rsya_builds` (campaign values, volume check, own placements, checks)
  and `product_rsya_groups` (one per JTBD, ads as JSON); API (every write
  returns the whole `ProductPaidTools`):
  `PUT …/implementation/rsya/{field,checks}`, `POST …/rsya/placements`, `PUT` /
  `DELETE …/rsya/placements/{placement}`, `POST …/rsya/groups`, `PUT` /
  `DELETE …/rsya/groups/{group}`, `PUT …/rsya/groups/{group}/fixed`,
  `POST …/rsya/groups/{group}/duplicate`.
- **Card:** in the paid-reach row «Яндекс Директ | РСЯ | Баннер, видео» of
  «Платные инструменты продукта». Header «Яндекс Директ / РСЯ · Продукт/Услуга»,
  «Медиа · Gate 0: <status> · <materials>», pill Не начато / В работе / Готово.
  Body: «1 JTBD и группы · Продукт/Услуга» («1 группа · 1 объявление», Russian
  plural forms; open by default), «2 Запуск · Продукт/Услуга» («Готово N из M»;
  closed). Live hides the role line («Aware → Appeal …») and the step intro by
  CSS, so neither is shown. **Opening the card of a product without groups
  creates the first group** (legacy does it while rendering the open card): for
  the first JTBD without a group, else with no JTBD (`POST …/rsya/groups` with
  an empty `jtbd`, allowed only while the product has no group).
- **Статус карточки (docs «Статус кампании РСЯ», `card_status`):** not started
  until a group has content or a campaign value (name, geography, dates, UTM,
  promotion, own estimate, volume check, placements, checks) or the Gate 2
  counter is set; «Готово» when the campaign level has no issue and every group
  is ready; else «В работе».
- **Сайты конкурентов из Gate 1:** the group editor shows the same normalized
  domains as the launch step, from the selected product’s comparison. With no
  sites it links to that product’s comparison in Gate 1. This recommendation
  leaves manual interests and group readiness unchanged.
- **Группы РСЯ (`group_fixation_needs_audience_and_complete_ad`):** one Gate 1
  JTBD can serve several groups with independent IDs, audiences and ads. «+
  Добавить группу» creates a draft with an empty ad for the selected JTBD.
  «Дублировать» copies ads with fresh IDs into a new draft and leaves the new
  group's audience open for preparation. One Direct group can be linked to one
  local РСЯ group through the existing verified ad association. The shared
  campaign budget stays at campaign level. A fixed group refuses edits until
  «Вернуть в редактирование». Only an unfixed group with another group remaining
  can be removed.
- **Фиксация группы РСЯ (`card_readiness`):** «Зафиксировать группу» needs a
  positive audience condition and one complete ad (a heading, a text and an
  image with a file); «Для фиксации: условия аудитории, объявление с заголовком,
  текстом и изображением». Group pill «Готово» / «В работе». The launch status
  of a group (`group_status`): not started until anything is filled (the JTBD
  name counts), ready without group issues («Добавьте название группы», «Сегмент
  аудитории / Задача клиента / Оффер: заполните источник Gate 0/1», «Добавьте
  хотя бы одно условие подбора аудитории», «Добавьте объявление», «… до 3
  неархивных комбинаторных объявлений») and ad issues, else in progress.
- **Фундамент группы:** JTBD «зафиксирован» (the JTBD text), «Продукт /
  категория» (the product), the product's first Gate 1 segment portrait and its
  offer (Gate 1 product foundation).
- **Условия аудитории:** a group can record a segment, inclusion and exclusion
  rules, competitor domains and a confirmed on/off autotargeting state. Missing
  conditions stay unknown. Gate 1 keyword suggestions
  (`default_keywords_take_normal_phrases`) remain available to select
  explicitly. The editor and launch use the group's saved phrases, including
  phrases saved by older groups. Until selected, Gate 1 suggestions stay in the
  editor. Competitor suggestions and unrelated audience settings are never
  applied automatically. Product and company launch read the conditions from the
  selected group. Company groups use their company segment and page and do not
  require a product JTBD.

- **Ограничения Директа (`limits_heading_text_and_words`):** heading ≤ 56
  characters, a word ≤ 22; text ≤ 81 regular characters plus ≤ 15 narrow
  punctuation marks `! , . ; : "`, a word ≤ 23; link ≤ 1024 and http(s) with a
  host; callout ≤ 25, all callouts ≤ 132 (desktop) and ≤ 76 for mobile; sitelink
  title ≤ 30 without `! ? [ ]`, description ≤ 60. Per ad: headings ≤ 7, texts ≤
  3, images ≤ 5, callouts ≤ 50, sitelinks ≤ 8; ads ≤ 3 per group; one heading
  and one text always stay.
- **Изображения (`images_family_and_size`):** family 16:9 (ratio within 0.02 of
  16/9) or 3:4 … 4:3, else unsupported, unknown without a size. Issues: JPG /
  PNG / GIF only, ≤ 10 MB, 16:9 from 1080×607 to 5000×2812, other sides 450 …
  5000, the proportion, «Размеры файла неизвестны», no file, a page link instead
  of a file. «Загрузить файлы» uploads the original file through `site_images`
  (no rescale; the page measures width, height, size, type); «Добавить ссылку»
  keeps a direct link (the page measures the size when the image loads). A
  stored image must be an http(s) URL or this project's site image. «В
  предпросмотре» marks one image; «Заменить», «Удалить», «Название файла».
- **Проверка объявления (`ad_check_lists_every_issue`):** «Готово к переносу»
  without issues; issues name the field (1-based): headings / texts required and
  within limits, «Основная ссылка» = the product's Gate 0 landing, at least one
  ready image and each image's issues, counts, callouts and their total («Общая
  длина уточнений больше 132 симв.», «Для мобильного показа … до 76 симв.»),
  each touched sitelink (title, URL required, description). «Совпадает со
  ссылкой N, Яндекс не рекомендует дублировать адреса» for a repeated sitelink
  URL. «Кнопка действия»: Без кнопки / Автоматически (текст выбирает Директ) /
  Узнать больше / Перейти на сайт; «Рекомендация» from the offer's CTA: купить /
  заказать / заявка, консультация, расчёт, связаться / скачать / подписаться /
  записаться, else «Подробнее». Empty callouts and sitelinks are page slots, not
  data. «Итоговая ссылка с UTM» = the Search rule with the РСЯ template.
- **Редактирование группы РСЯ (`edits_respect_limits`):** one edit per call
  (name, keywords, interests, ad add / duplicate / remove, an item of a list,
  «+» of a list, «×» of an item, a sitelink field, the button, image add / set,
  preview); texts ≤ 10 000 characters; the limits above refuse the edit.
- **Проверка объёма конверсий (`volume_check_seven_fresh_days_for_the_goal`):**
  «Начало периода», «Конец периода», «Достижений выбранной цели», «Ссылка на
  отчёт Метрики». Complete when the period is exactly seven days ending
  yesterday or the day before, entered within 7 days, for the campaign goal and
  the Gate 2 counter, with a valid report link. Messages: «Не проверено…»,
  «Период должен включать ровно семь завершённых дней.», «Проверка устарела…»,
  «Период, цель или счётчик изменились…», «Нужна корректная ссылка…»,
  «Недостаточно: N из 10…», «Подтверждено вручную: N…». Pill: Не подтверждено /
  Меньше 10 / 10–20 подтверждено / >20 подтверждено. Entering a value stamps the
  time, the goal and the counter.
- **Стратегия РСЯ (`strategy_from_search_forecast`):** from every Search group
  of the product: expected lead price = Σ Search budgets ÷ Σ base-scenario leads
  (30 days), conversion price = expected × 2, weekly budget = price × 10,
  «Минимум для 10 конверсий» = expected × 10 (kopecks rounded up). An incomplete
  forecast («нет сохранённых групп Поиска…», «группа N: прогноз бюджета у a из n
  фраз», …) falls back to «Своя оценка цены заявки, ₽». «Максимум конверсий»,
  «Оптимизация кликов» with a confirmed volume under 10 a week. Budget pill:
  «Нужно заполнить Search-прогноз», «Проверьте минимум Директа: 300 ₽ в неделю и
  0,9 ₽ за конверсию», «Бюджета достаточно для обучения». «Что вставить в
  Директ»: Обычная, the strategy, За клики, «В неделю · X ₽», «Средняя цена
  конверсии», the Gate 2 counter, the goal.
- **Запуск РСЯ (`campaign_issues_and_launch_count`,
  `launch_names_dates_and_extras`):** campaign issues: geography, volume check,
  Search forecast, budget, counter and goal for «Максимум конверсий», price
  under 0,9 ₽, empty own placement N. «Готово N из M» = the campaign level +
  each ready group. «Шаг 1 · Кампания»: 1 Страница сайта, 2 Название кампании
  (suggested «<тип> - <товар> - <платформа>» from the Gate 0 channel), 3 Данные
  компании ПРОПУСТИТЬ, 4 «Ручная настройка · только Рекламная сеть Яндекса», 5
  Стратегия + «Проверки перед запуском» («Цель в Директе зелёная, не серая»,
  «Запуск в понедельник» read from the date, «На балансе аккаунта хватает на
  недельный бюджет»), 6 ПРОПУСТИТЬ, 7 Дата начала (default the next Monday), 8
  ПРОПУСТИТЬ, 9 Параметры URL (recommended
  `utm_source=yandex&utm_medium=cpc&utm_campaign={campaign_id}&utm_content={ad_id}&utm_term={source}`),
  10 Промоакция (скидка / выгода / кешбэк / подарок, description, size, promo
  code, dates, page), 11 ПРОПУСТИТЬ, 12 Расширенные (Корректировки, Минус-фразы
  — не заполнять; Мониторинг — включить; Запрет показов). «Шаг 2 · Группа»:
  «Групп всего: N · Зафиксировано: M», «География для всех групп», per group
  rows 1–11 (География, prepared audience, Автотаргетинг, Ключевые фразы,
  Минус-фразы, Сегменты and their conditions, «Интересы и привычки» = the
  interests saved in that group, with «N из 30» or «Не заполнять» for an empty
  field, Быстрые ссылки and Уточнения = unique values over the group's ads,
  Параметры URL, Корректировки) and «Шаг 3 · Объявление N» (Ссылка, Заголовки,
  Тексты, Изображения, Кнопка).
- **Стратегия · Директ:** the launch shows the preparation recommendation,
  approved version, and Direct settings as separate values. Only a confirmed
  placement with one campaign and the same dated period, currency, and VAT basis
  supports an amount difference. A weekly limit remains a weekly limit, and a
  shared campaign or package limit has its own scope. Failed reads and
  observations older than the approved version cannot establish a match.

- **Запрет показов (`placements_starter_and_own`):** «54 стартовые площадки · N
  своих», «Копировать» (starter + own, one per line, unique), «Показать
  стартовый список»; «Свои площадки проекта · N из 1000», «+ Добавить площадку»
  (Площадка / домен, Причина исключения, ×), «Пока нет исключённых площадок.
  Пустой список допустим.»; a repeat of a starter or another own placement is
  flagged.
- Not ported: AI prompt cards (TECH.md: no LLM); the Metrika goal registry (no
  goal → the volume check never completes and «Максимум конверсий» lacks its
  goal, so the campaign level never reaches «Готово»); videos (not in the live
  editor UI); the four-format ad preview; product gallery photos («Фото товара
  из проекта»); uploads over 900 KB (the `site_images` limit; legacy kept up to
  10 MB inline — use «Добавить ссылку»); «Проверка и перенос» package copy.

### Яндекс Директ / Мастер кампаний · Продукт/Услуга (live 2.3.526)

Legacy `app.js` generic campaign card (`g4CampaignRowHtml`,
`g4CampaignAudienceHtml`, `g4CampaignStatus`, `g4CampaignStatusLabel`). Rewrite:
domain `master_campaign`; table `product_master_campaigns`; API
`PUT …/implementation/master/{field,segment}` (returns `ProductPaidTools`).

- **Card** (open by default, as on live; the role line and the italic «Готово,
  когда …» note are hidden by live CSS and not shown): «Яндекс Директ / Мастер
  кампаний · Продукт/Услуга», «Яндекс Директ / Мастер кампаний». Fields first,
  in the live order: Решение («—» / Готовим запуск / Не запускаем сейчас /
  Запущено), Статус запуска («—» / Черновик / Готово к запуску / Запущено /
  Пауза), Название кампании, Оффер / цель (placeholder the offer, else its CTA,
  else «Дать охват и привести аудиторию к офферу»), Посадочная («URL не указан»,
  «← из Платформы»), Бюджет / лимит («бюджет, CPA/CPL»), UTM, **Креатив /
  объявление** («баннер, видео, пост»), **Следующее действие** («что нужно
  закрыть перед запуском»; both stored in `product_master_campaigns.creative` /
  `notes`). Then «Аудитория и настройки канала» + «Сегмент отвечает на вопрос
  «кого и почему», настройки ниже — как найти его в этом канале.»: «Сегмент
  аудитории» (empty option «Не задано» as on live, Gate 1 portraits; choosing
  one clears the JTBD); without a chosen segment the link «Сначала создайте
  сегмент в «Целевой аудитории» Этапа 01, затем выберите его здесь →»; with one
  «JTBD выбранного товара для этого сегмента» («— выберите один JTBD —») and the
  summary «Кто это / Потребность / JTBD / Главная ценность» (prompts «Заполните
  у выбранного сегмента», «Выберите JTBD выбранного товара»); «Настройки поиска
  аудитории в канале» (open) with the nine targeting texts of the Search card.
  Название кампании placeholder «Media · <платформа> · <тип> · <товар>».
- **Статус кампании (`campaign_status_rules`, `campaign_defaults`):** «Не
  запускаем сейчас» → «Не требуется» (pill «Не запускаем»); «Запущено» with a
  landing → «Готово» («Запущено»); nothing operational (decision, name,
  objective, landing, budget, UTM, creative, launch status) → «Не начато»; every
  required field with «Готово к запуску» → «Готово»; else «В работе».
- Not ported: AI prompts; the campaign's link to Gate 4 evaluation.

### Таргет · VK Реклама · Продукт/Услуга (live 2.3.526)

Checked on the live site 2026-12-06 (project «test», product «Маргарита»;
read-only). Legacy `gate4-paid-smm.js` (`G4_PAID_SMM_PLATFORMS_V1`,
`G4_PAID_SMM_STAGES_V1.vk`, `g4PaidSmmUpstreamV1`, `g4PaidSmmEffectiveFieldsV1`,
`g4PaidSmmFieldValidV1`, `g4PaidSmmCreativeValidV1`, `g4PaidSmmStageStatusV1`,
`g4PaidSmmCanReadyV1`, `g4PaidSmmPlatformHtmlV1`, `g4PaidSmmContextHtmlV1`,
`g4PaidSmmUpdateV1`), `gate4-five-a.js` (`g4FivePaidPlatformStatusV545`,
`g4FivePaidRowStatusV545`, `g4FiveCleanUnprotectedControlsV523`) and the generic
campaign card of `app.js` (`g4CampaignRowHtml`, `g4CampaignStatus`,
`g4Gate3ChannelRole`, `g4DefaultCampaignObjective`). Rewrite: domain `vk_ads`;
tables `product_vk_workspaces` (stage values, overrides, format plans),
`product_vk_creatives`, `product_vk_targets`; API (every write returns the whole
`VkAds`): `GET /projects/{id}/products/{product_id}/implementation/vk`,
`PUT …/vk/{field,stage-status,plan,launch}`, `POST …/vk/creatives`, `PUT` /
`DELETE …/vk/creatives/{creative}`, `PUT …/vk/target/{field,segment}`.

- **Row:** «VK Реклама | Лента, клипы | Карусель, баннер, видео | <pill> | ›» in
  the paid-reach slot of «Платные инструменты продукта» (hidden when the Gate 0
  channel «VK Ads · Таргет» is «Не требуется»). Body: the paid-social section,
  then the card «Таргет · VK Реклама · Продукт/Услуга».
- **Статус строки VK Реклама (`vk_row_status`):** the workspace is ready (every
  stage before «Запуск» «Готово») → «Готово»; the workspace has a typed value or
  a creative card, or the card is «В работе» / «Готово» → «В работе»; else «Не
  начато» (a card «Не запускаем сейчас» does not start the row).
- **Context («Данные выбранного продукта · Gate 0»):** the product name;
  «Сегмент» (first Gate 0 segment of the product), «Оффер» (first product offer:
  unified, else rational), «Действие» (its first CTA), «Страница» (the Gate 0
  product URL); «Нет источника» when empty.
- **Section header:** «VK Реклама» «Аудитория → размещения → креатив → запуск»,
  «N / 9 этапов» (closed by default); inside «Готово N из 9» with a progress
  bar. N = stages «Готово», «Запущено» or «Не требуется».
- **Stages** (`*` = required): 1 «Цель и объект продвижения» — Цель кампании*,
  Объект продвижения*, Целевое действие*, Landing / URL*; 2 «Аудитория и
  таргетинг» — Сегмент из Gate 0*, География*, Возраст*, Пол* (Любой / Женский /
  Мужской), Интересы, Ключевые фразы, Сообщества, Ретаргетинг; 3 «Размещения» —
  hint «В карте каналов нет списка размещений. Укажите доступные места из
  текущего кабинета VK Реклама.», Выбор размещений* (Автоматический / Ручной),
  Размещения из текущего кабинета*; 4 «Рекламный формат» — Формат* (Короткое
  видео / Изображение / Карусель / Универсальная запись / Другой формат),
  Особенности формата; 5 «Креатив и оффер» — Рекламная идея / креатив* (a card),
  JTBD / Позиционирование / УТП из Gate 0, Оффер из Gate 0*, CTA из Gate 0*
  («Основной · …»); 6 «Бюджет и стратегия» — Бюджет, ₽*, Начало / Конец
  периода*, Стратегия*, Оптимизация*, Ставка / ограничение стоимости; 7
  «Проверка и модерация» — Маркировка*, two checkboxes*, Модерация* (Не
  отправлено / На модерации / Одобрено / Отклонено), hint «Фактический статус
  модерации отмечается после проверки в рекламном кабинете.»; 8 «Запуск» —
  Статус запуска (Не начато / Готово к запуску / Запущено / Пауза), Дата
  фактического запуска, buttons «Готово к запуску» and «Зафиксировать запуск»,
  hints; 9 «Аналитика и оптимизация» — Показы, Клики, Лиды, Расход, ₽, Вывод,
  Следующая корректировка, «CTR: … · CPL / CPA: …». Every stage but «Запуск» has
  «Статус этапа» (Авто / Требует внимания / Проблема / Не требуется).
- **Наследование значений (`inheritance_first_source_wins`):** first source
  wins: «Объект продвижения» = the product name («↳ Выбранный продукт»),
  «Landing / URL» = the Gate 0 product URL («↳ Gate 0 · URL продукта»), «Целевое
  действие» = the first product CTA («↳ Gate 0 · CTA продукта»); then the
  «Таргет · VK Реклама» card («↳ Gate 4 · кампания выбранного продукта», the
  live label): Оффер / цель → Цель кампании, География, Возраст, Пол (all / any
  / female / male or the exact Russian choice), Интересы, Поисковые запросы →
  Ключевые фразы, Сообщества, Посетители сайта → Ретаргетинг, a plain-number
  «Бюджет / лимит» → Бюджет.
- **Действующие значения (`effective_values_defaults`):** a typed value wins
  over an inherited one; an empty Gate 0 select takes its first record («↳ Gate
  0 · продукт», positioning inherited from the company «↳ Gate 0 · проект»);
  with exactly one creative card «Рекламная идея / креатив» is that card («↳
  Единственный креатив этой платформы»); an empty «Формат» takes the chosen
  card's format («↳ Выбранный рекламный креатив»). Gate 0 sources: segments =
  the product's chosen company segments with a unified wording, JTBD = the
  product's JTBD sentences, positioning / УТП = the product's (or the company's
  positioning), offers / CTA = the product's offers. A stored record that is
  gone shows «Источник удалён · выберите заново».
- **Проверка значения (`value_checks`):** filled (a checkbox ticked); Бюджет a
  number above zero; Landing / URL `^https?://\S+\.\S+`; Конец периода not
  before Начало. A required value that fails, or a Gate 0 record that is gone,
  is marked.
- **Готовность креатива (`creative_readiness`):** status «Готово» or «Запущено»,
  a VK format, a text, a budget above zero, a visual, a heading and an http(s)
  address (the card's Destination URL, else the stage landing).
- **Статус этапа (`stage_statuses`):** a manual «Статус этапа» wins. «Запуск»: a
  launch status while the stages are not ready → «Требует внимания»; «Запущено»
  with a date → «Запущено»; «Готово к запуску» → «Готово»; else «Не начато».
  «Аналитика»: Показы, Расход and Вывод → «Готово». «Проверка и модерация»:
  «Отклонено» / «На модерации» from Модерация. Otherwise: every required field
  filled (a Gate 0 record that exists, a ready creative card) — and for
  «Проверка» Модерация «Одобрено» → «Готово»; any field filled → «В работе»;
  else «Не начато». The product name is always inherited, so stage 1 starts «В
  работе».
- **Готово к запуску / Изменение значения (`edits_and_launch`):** «Готово к
  запуску» (button or status) needs stages 1–7 «Готово»; «Зафиксировать запуск»
  / «Запущено» also needs «Дата фактического запуска». Selects take only their
  options; dates are real days; numbers parse; texts ≤ 10 000 characters.
- **Форматы и план (`formats_and_plan_fact`):** per format «План» (0…10 000),
  «Готово: N» (ready cards of the format), status (no plan and no card → «Не
  начато»; plan met → «Готово»; else «В работе»), the cards' creative angles.
  **План / факт:** План креативов = Σ plans, Готово = ready cards, Запущено =
  ready cards «Запущено», Потрачено = Σ card spend (₽), Результат = the card
  results « · »-joined or «—».
- **Карточка креатива:** «Карточки рекламных креативов · N», «+ Креатив» (a card
  «Не начато» with the typed «Цель кампании», opened), «Использовать идею из
  органического SMM» / «Создать из идеи», «Креативов пока нет.». A card: summary
  (heading, else text, else «Новый креатив»; format or «Формат не выбран»;
  status), Цель кампании (else the stage value with its note), Формат,
  Креативный угол, Оффер из Gate 0, CTA из Gate 0 (the first record by default),
  Визуал / ссылка на файл, Текст, Заголовок, Destination URL (else the stage
  landing), Бюджет, Потрачено, Результат, Статус (9 values), hint «Для статуса
  «Готово» нужны формат, текст, адрес, бюджет, визуал и заголовок.», «Удалить
  карточку» (confirm «Удалить рекламный креатив?»; clears the stage choice).
  «Готово» / «Запущено» are refused unless the card is ready; «Запущено» also
  needs the stage launch «Запущено». At most 100 cards.
- **Аналитика и оптимизация (`analytics_ratios`):** CTR = clicks ÷ impressions ×
  100, CPL / CPA = spend ÷ leads (typed values, both non-zero; shown with two
  decimals, «—» otherwise).
- **Карточка кампании «Таргет · VK Реклама · Продукт/Услуга»
  (`target_card_status`):** «VK Реклама», role «Aware → Appeal: охват, интерес,
  доказательство»; Решение («—» / Готовим запуск / Не запускаем сейчас /
  Запущено), Статус запуска («—» / Черновик / Готово к запуску / Запущено /
  Пауза), Название кампании (placeholder «Media · VK Ads · Таргет · <товар>»),
  Оффер / цель (placeholder the offer, else its CTA, else «Дать охват и привести
  аудиторию к офферу»), Посадочная «URL не указан» «← из Платформы», Бюджет /
  лимит, UTM, Креатив / объявление («баннер, видео, пост»), Следующее действие;
  «Аудитория и настройки канала» as the Мастер кампаний card (the empty options
  read «Не задано» on live; empty summary cells «Заполните у выбранного
  сегмента» / «Выберите JTBD выбранного товара»); the note «Готово, когда …».
  Status: the Мастер кампаний rule, where «Креатив / объявление» also makes the
  card operational («В работе»).
- Not ported: organic SMM ideas («Выбрать идею» lists nothing, as on live
  without AI: product SMM ideas come only from the dropped AI «Сформировать
  идею»); the Gate 0 «availablePlacements» list of the VK channel (no such
  field: the hint always says there is none); the budget placeholder «CPA … /
  CPL …» from Gate 1 economics; the Telegram Ads / Meta Ads workspaces (not on
  the live product page); AI prompts.

### Блог · Компания (live 2.3.526)

Legacy `gate1-blog-system.js` (`gate4BlogHtmlV304`, `gate1BlogCompanyHtmlV304`,
`guruBlogModelV1`, `gate1BlogArticleReadyV304`; storage
`gate1BlogV304.articles`). Live renders the block inside «Контент-план ·
Компания» → «Блог / SEO-статья · Инструменты реализации» (next to «Статьи /
кейсы · Tilda Потоки»); the sidebar step «Блог · Компания» opens it there. The
rewrite mounts it there too (see «Контент-план · Компания»). Storage:
`blog_articles` (+ `blog_article_fields`, `blog_article_blocks`,
`blog_article_products`). Domain: `crates/domain::implementation_blog`. API:
`GET /projects/{id}/implementation/blog`, `POST …/blog/articles`,
`PATCH …/blog/articles/{article}` (one edit per call).

- **Header:** «Блог · Компания», «N статей · архитектура хаба и шаблон» (no
  plural forms, as live), status pill. Body: «Статьи блога» + «Главная страница
  блога настраивается в Gate 1. Здесь — содержимое отдельных статей.», «+
  Добавить статью»; empty: «Добавьте статью, чтобы начать редактирование прямо в
  макете.».
- **Status:** no articles → «Не начато»; every article ready → «Готово»; else «В
  работе». An article is ready with Заголовок, Краткое описание, Дата
  публикации, Время чтения, a filled table-of-contents entry, a FAQ entry with
  both question and answer, the author's name and role (values trimmed).
- **Article editor** (one per article, in creation order): toolbar = the title
  or «Новая статья», «Редактировать» / «Предпросмотр», «Компьютер» / «Мобильный»
  (390 px), note «Модель шаблона GURU. Точное соответствие Tilda требует её
  шаблона и настроек. Предпросмотр не означает публикацию.». The page:
  breadcrumbs («Главная → Блог → Статья»), H1 «Главный заголовок статьи»,
  «Краткое описание статьи», byline (Имя автора · Дата публикации · Время
  чтения, мин.), cover (preview, «Выбрать изображение», «Подпись к обложке»;
  ratio 16/9 · 3/2 · 4/3 · 1/1, else 16/9), «Вступление к статье», the table of
  contents (each «Раздел статьи» with «Удалить раздел», disabled on the last),
  the saved main text, the visual blocks, the FAQ (each a disclosure: «Вопрос»,
  «Ответ», «Удалить вопрос», disabled on the last), the author card (Имя,
  Должность автора, Об авторе, «Страница автора ↗» when the link is safe), the
  CTA («Текст CTA / кнопки», «Перейти →» when the link is safe). Below: «SEO,
  изображения и настройки» (SEO Title, SEO Description, Публичный URL, URL
  обложки, ALT обложки, Пропорции обложки, Ссылка CTA, Дата обновления, Ссылка
  автора, «Фотография N» URL / ALT per photo block, «Сохранённый основной текст
  …»), «+ Раздел оглавления», «+ Вопрос FAQ», «Связанные товары и услуги» (a
  checkbox per catalog product with a name; none → «Сначала добавьте товары или
  услуги в единый каталог.»).
- **Editing:** every field is stored as typed (an empty value removes it; ≤ 10
  000 characters, the main text ≤ 200 000). In edit mode each page field is an
  inline textarea saved on blur; preview shows the values (empty → the label in
  italics), the date as a long Russian date when it is a real `YYYY-MM-DD` day,
  the reading time as «N мин. чтения», and hides the inline editors, block
  tools, add buttons, upload and remove buttons.
- **Visual blocks:** «+ Абзац» / «+ H2» / «+ H3» / «+ Фотография» append a
  block; each has «↑» / «↓» (disabled at the ends) and «Удалить блок»; text
  blocks keep a text («Текст абзаца» / «Подзаголовок»), photos a link, ALT and
  caption («Подпись к фотографии»). Images upload like the site audit («Image
  upload», `site_images`).
- **Saved text:** blank lines split parts; a part that is exactly
  `![ALT](URL "Подпись")` is a figure; otherwise each non-empty line is a
  paragraph, or a heading when it starts with `## ` / `### `; `[label](url)` is
  a link when safe.
- **Safe link** (legacy `guruBlogSafeLinkV1`): `#anchor`, or an http(s) URL
  without user/password; otherwise only the label shows.
- **Product links:** ticking adds the product with status «Не начато» (legacy
  edits it in «Блог · Продукт/Услуга», which live never shows); unticking
  removes it; deleting a product drops its links.
- «Блог · Продукт/Услуга» is not on live: legacy builds it
  (`gate4BlogHtmlV304("product")`), but Gate 3 only ever renders the company
  block (`gate4-five-a.js`), and the refresh only re-renders blocks already on
  the page — so it is not ported (checked on live 2.3.526, 2026-12-06).
- Not ported yet: the content-plan hookup («Подготовить статью» from an idea,
  `promotionScheduledDate`); extra Gate 1 blog pages (`card-25` rows after the
  hub) listed here as «page» entries; legacy HTML bodies (imported text with
  tags shows as plain lines); the Gate 1 hub feed reading these articles
  («Открыть статьи в Gate 3 →»); the sidebar unit.

### Company section

1. **Коммуникация / сообщение** (message model). Review questions, each with
   status `confirmed | hypothesis | missing | conflict` derived from source
   facts: client problem, ideal client + choice situation, end result, benefit,
   value vs client cost, positioning vs competitors, LTV, marketing hypothesis +
   measurable result, repeat sales, forecast factors. User writes a main
   thesis + ≥2 supporting messages → message lines for three stages Знакомство /
   Выбор / Удержание (limits 110 chars / 14 words). Approved versions store
   evidence fingerprints and flag «changes» when sources change.
2. **Company 5A tools:** PR publications; articles/cases (Tilda Потоки); org
   cards Яндекс Бизнес / Google Business; JivoChat; online payment (ЮKassa /
   CloudPayments / Т-Банк / Робокасса); abandoned-cart email; Unisender; review
   collection; Tilda promo-code referral; loyalty. Grouped by platform.
3. **SMM strategy + content system:** format × platform matrix (VK Клипы,
   RUTUBE/YouTube Shorts, Reels, TikTok, posts, carousels, Дзен articles,
   stories, long video) with aspect ratios; formats ordered by 5A; weekly
   targets blog ×3, video ×2; idea pipeline (James Webb Young 5 stages:
   collection → digestion → incubation → insight → verification); publications
   calendar with quarterly totals vs targets; promotion plan rows grouped
   discover / consider / return.
4. **Blog as a system.** See «Блог · Компания» above.

### Product section

- Product message + content plan.
- **Campaigns:** Яндекс Директ Поиск, РСЯ, Мастер кампаний, VK таргет. Required
  fields: decision, product, name, objective, landing URL, budget, UTM, launch
  status. `hold` → not_required; `launched` + URL → ready.
- **Search build:** semantic core, negative phrases, ad groups, ads, sitelinks.
  Per group: impressions forecast (Wordstat / Директ budget forecast), clicks ≈
  impressions × CTR (5–10% norm), budget ≈ clicks × CPC. Totals compared with
  allowed CPL/CPA from Gate 1 unit economics. **«Утвердить план» (approve
  plan)** snapshots the forecast (period, currency, tz, conversion definition,
  impressions, clicks, conversions, spend) into
  `gate4Production.campaigns[key].planHistoryV1` — Evaluation compares facts
  against this.
- **РСЯ build:** see «Яндекс Директ / РСЯ · Продукт/Услуга» (images go through
  `site_images`).
- **Product SMM** (ideas, publications, media).
- **Paid social:** VK / Telegram / Meta staged forms (goal → audience with Gate
  0 segment → placements → format → creative with Gate 0 JTBD / positioning /
  USP / offer / CTA refs). Live shows only VK on the product page: see «Таргет ·
  VK Реклама · Продукт/Услуга».
- **Upstream links:** saved Search groups, phrases and JTBDs (`vol`,
  `forecastClicks`, `forecastBudget`) projected read-only back into earlier
  gates; conflicts reported.

### Launch readiness (seed checks, now 5A-framed)

Product & offer fixed, priority segment chosen, target action chosen, landing
built for the segment, page meaning-frame, psycho-layer architecture on landing,
forms work, mobile OK, Metrika goals, UTM, lead/status transfer; creative frame,
**3×3 creative matrix** (creatives per psychological layer), minimum creative
pack, creatives↔page link; ad entities assembled, landings matched to demand
type, **budget & stop criterion**, pre-launch QA, sales-manager processing →
«Запусковая готовность подтверждена».

### Embedded calendar

The marketing calendar (storage `gate-6`) renders at the bottom of this page.
See [03-calendar-reports-tools.md](03-calendar-reports-tools.md).

### Inputs / outputs

In: Gate 0 strategy, Gate 1 phrases + economics, Gate 2 Metrika/goal statuses.
Out: campaigns + approved plans → Evaluation and Forecasting.

---

## Gate 4 · Оценка и оптимизация (Evaluation & optimization) — storage `gate-5`

**Question answered:** the working cycle кампания → период → метрики → изменение
→ сравнение → решение. **History is never overwritten.** Scoped per product;
company-only spend counted only at company level.

### Live structure (2.3.526)

- Company («Общие результаты компании. Расходы без привязки к продукту
  учитываются только здесь.»): tool groups Google · Компания, Яндекс, Meta ·
  Компания, ВКонтакте · Компания, Telegram · Компания, Email-рассылка ·
  Компания, Сайт и контент · Компания, PR · Компания, Удержание и рекомендации ·
  Компания; Яндекс Метрика («Сравнить страницы, визиты и выбранную цель; это
  измерение сайта, не отчёт рекламного кабинета.»); Яндекс Бизнес / Карты /
  Отзывы («Яндекс Бизнес: карточка организации»); Сбор отзывов («Отзывы:
  проверяемые результаты организации»).
- Navigator blocks (company and product): Настройка отчётности, Импорт данных и
  снимки периодов, Рекламная оценка, Связка с бизнесом, Финансовая оценка,
  Журнал изменений. These six are the units the sidebar counts (statuses below).
  Реестр кампаний, Сравнение до/после and Финальное решение have statuses but
  are not counted. **Where they sit (verified on live 2026-12-06):** nowhere on
  the page by default. All nine blocks («0. Реестр кампаний · Компания» … «8.
  Финальное решение · Компания», each «Не начато» with its lead line — see
  «Active tool» below) appear only **inside the active tool card**, in a group
  «Аналитические разделы» after «Импортировать отчёт». Only one tool is active
  at a time (legacy `g5EvalView`, remembered as `ui.g5EvalToolView`); clicking a
  tool's header makes it the active one. The default active tool is «Яндекс
  Директ → Поиск» (product scope when a product is selected, else company),
  whose card shows the Search workspace instead, so a fresh page shows no
  navigator block at all.
- Product: product-only selector «Для какого продукта / услуги оцениваем
  трафик?» («Направление → Товар из единого каталога Gate 0. Хранение и
  фильтрация — только по product_id.»), «Фактические данные, привязанные к
  выбранному продукту.»; without a product «Выберите продукт или услугу.». The
  select lists «Выберите продукт / услугу» then one option group per category
  (products by their primary category), «Без категории» last; the choice is the
  project's shared product selection. With a product: the same tool groups
  titled «… · Продукт/Услуга» (no company 5A tools) and Яндекс Метрика.
- Inventory: [04-live-inventory.md](04-live-inventory.md).

### Active tool (live 2.3.526)

Ported 2026-12-06 (`crates/domain/src/evaluation_card.rs`, the `blocks` /
`finance_checks` / `first_tool` / `gate3_sources` of each catalogue in
`GET /api/projects/{id}/evaluation/tools`,
`apps/web/src/features/evaluation/active-tool.ts`, `active-card.tsx`,
`analysis-blocks.tsx`). Legacy `g5EvalView`, `g5EvalActivateInstrument`,
`g5EvalToolHtml`, `g5SearchWorkspace`, `renderGate5Finance`, `g5FinanceChecks`.

- **Selection** (verified on live 2026-12-06): exactly one tool of either scope
  is active. Clicking a tool's header makes it the active one and opens its card
  (other open tool cards close); clicking the header of the open active card
  only closes it (it stays active). Live keeps the choice
  `{scope, productId, tool}` as a view preference (`ui.g5EvalToolView`);
  clicking changes no project data. The rewrite keeps it per project in this
  browser (`localStorage` `guru.evaluation.active.<project>`), never on the
  server.
- **Which tool is active:** the saved choice when its scope still matches
  (company with no product id, or the selected product) and the tool is still
  listed (Gate 0 visibility); else «Яндекс Директ → Поиск» of the selected
  product, then of the company; else the first visible tool of the product, then
  of the company, in catalogue order (`first_tool`; Метрика comes first). A
  fresh page therefore opens «Поиск» of the selected product (company without a
  product). The active card is rendered open; its parent groups stay as they
  were.
- **A non-active card** shows only its header (live keeps the export guide and
  «Импортировать отчёт» in the closed card; they are reachable only by
  activating it, so the rewrite renders them in the active card only).
- **The active card** (any tool but «Поиск»), in order: (company Вебмастер)
  «Контроль индексации и позиций»; «Как выгрузить и импортировать отчёт»;
  «Импортировать отчёт»; «Дополнительный импорт и история» («Единая точка
  загрузки: структура кампании, перфоманс-кампании, поисковые запросы,
  размещение в Поиске, площадки РСЯ и бизнес-данные CRM / AGBIS. Файл проходит
  путь: распознавание → предпросмотр → подтверждённый импорт.», «Загрузить XLSX
  / XLS / CSV / TSV / TXT», «Файл не выбран», the note, table Дата / Файл / Тип
  / Статус / Кампания / Группы / объявления / фразы / Действие, «Истории
  импортов пока нет.»); «История импортов · N» (open; «Отчёты пока не
  импортированы.»); **company only**, one line per Gate 3 company 5A tool
  feeding the tool, «<название> · <сервис> · источник Gate3» with the tool's
  static service (pr ← PR-публикации, articles_cases ← Статьи / кейсы,
  yandex_business ← Карточка организации · Яндекс Бизнес / Яндекс Карты,
  google_business ← Карточка организации · Google Business Profile, online_chat,
  online_payment, abandoned_cart, email ← Email-рассылки · Unisender,
  review_collection, referral, loyalty); «Аналитические разделы»; «Фактические
  результаты» («Нет подтверждённых показателей этого инструмента. Импортируйте
  отчёт; неизвестные значения не заменяются нулями.»); «План и прогноз»
  («Открыть связанные инструменты Gate3» → Gate 3 Реализация); «План, факт и
  отклонение» («Для сравнения плана, прогноза и факта нужны совпадающие период,
  источник и определения.»); «ИИ · Анализ и оптимизация».
- **«Аналитические разделы»**: «N. <блок> · Компания» / «· Продукт/Услуга» (N =
  0 … 8), status pill (below), lead line, and the body live shows before any
  import: 0 Реестр — filters Кампания / Период / Тип кампании / Платформа with
  only «Все кампании / периоды / типы / платформы», «Сбросить фильтры», «Реестр
  формируется автоматически из импортированных файлов по ID кампании Яндекс
  Директа.», table (Кампания / ID … Источник / комментарий) «Кампании появятся
  автоматически после импорта файла с ID кампании Яндекс Директа.»; 1 Настройка
  — «Распознанная структура» «Кампаний: 0. Групп: 0. Объявлений: 0. Фраз: 0.»,
  the link key note, table «Структура ещё не импортирована.»; 2 Импорт — «Цели
  продуктов из данных Gate 4» («Отдельные цели продуктов не загружены. Цель
  компании из Gate 0 сюда не переносится.»), «Типы импорта: …», report cards
  Перфоманс-кампании / Поисковые запросы / Размещение в Поиске (each «Не
  загружен» + «Чтобы добавить или обновить данные, используйте единый блок
  «Импорт Яндекс Директ» выше.»), «Источник: структура кампании» «Не загружен»,
  «Снимки периодов», table «Снимки появятся автоматически после импорта
  статистического отчёта.»; 3 Рекламная оценка — campaign table «Отчёт рекламы
  ещё не загружен.», «Проблемные зоны», problems table «Строки рекламной оценки
  появятся после импорта статистического отчёта.»; 4 Связка — «Нет
  бизнес-данных: заказы и выручка не импортированы.», table «Загрузите CRM /
  AGBIS / бизнес-файл через универсальный импорт.»; 5 Финансовая оценка — KPIs
  CPA / CPL (расход / конверсии), CAC (расход / заказы), ROAS (выручка /
  расход), DRR (расход / выручка), each «Недостаточно данных»; «Недостаточно
  данных: нужны расход, заказы и выручка по выбранной кампании.», «ROI:
  Недостаточно данных. …»; then the **finance checks**: no spend → «Не начато ·
  Нет загруженных рекламных отчётов.»; no business link → «В работе · Нет
  бизнес-данных: заказы и выручка не импортированы.»; neither → «Готово ·
  Критичных финансовых проблем не найдено.»; 6 Журнал — note, table «События
  появятся автоматически после импорта.»; 7 Сравнение — «Автоматическое
  сравнение по кампаниям», table «Кампаний по текущему фильтру нет.»; 8
  Финальное решение — «Решение по каждой кампании», table «Кампаний по текущему
  фильтру нет.». Texts in `ru.json` `evaluation.active` / `evaluation.blocks`.
- **«Поиск» as the active tool** shows the Search workspace instead: panels
  «Поисковые запросы» («Запросы пользователей, ключевые и минус-фразы.») and
  «Эффективность» («Трафик, расходы и измеримые результаты Поиска.»), each
  «Отчёт не загружен», «Загрузить XLSX», «ИИ · Анализ и оптимизация» (disabled
  on live), disclosures История загрузок / Все показатели / Динамика /
  Результаты анализа («Загрузите XLSX этого инструмента.») and «Как получить
  отчёт» (Что сделать: open the saved template «GURU · 01 · Поиск · Поисковые
  запросы» / «GURU · 02 · Поиск · Эффективность», 14 completed days; Где нажать:
  «Статистика → Мои отчёты», one campaign, «Площадки → Тип площадки → Поиск»,
  the panel's slice rule, links «Мастер отчётов · справка Яндекса» and
  «Сохранение отчёта»; Сверка: campaign id, dates, placement, currency, goals,
  attribution, the «Итого» row). Texts in `ru.json` `evaluation.search`.
- **Import** (ported 2026-12-06, «Import pipeline» below): «Импортировать отчёт»
  opens the file picker with the tool as the entry; «Проверка источника и
  принадлежности» shows the detected metadata, editable, the issues, «Совпадений
  с активными версиями: N» and «Первые строки исходного отчёта»; «Импортировать»
  is enabled once there are no issues, «Продолжить» re-checks the corrections,
  «Отменить» drops the file. After an import the card shows «Загружено» +
  «Последняя загрузка: <дата и время>», «История импортов · N» lists the tool's
  imports («<файл> · <дата> · <статус> · период отчёта: <начало> — <конец>»),
  «Дополнительный импорт и история» takes any file (no entry) and lists the last
  12 imports of the scope (Дата / Файл / Тип / Статус / Кампания / Группы /
  объявления / фразы / «Удалить», confirm «Удалить импорт «<файл>» и данные,
  созданные из него?»), the nine blocks and «Фактические результаты» (the tool's
  canonical snapshots per campaign, then business links of periods without one)
  fill from the scope's data. The registry is fed **only** by imported files
  (statistics with a campaign id, and Direct structures merged by campaign id),
  not by Gate 3 campaigns.
- **Ported 2026-12-06 (second pass):** «План и прогноз», «План, факт и
  отклонение», the journal's recorded changes, the registry ids line, «ИИ ·
  Анализ и оптимизация» (disabled), the sidebar counts — sections «Plan, fact
  and deviation», «Change journal» and «Gate 4 in the sidebar» below; «История
  загрузок → Открыть» in the Search workspace.
- **Not ported:** the «Связанные цели, семантика, материалы и исторические
  прогнозы» disclosure under «План и прогноз» (live prints the raw JSON of goals
  / strategy / Gate 1 rows / plans / structure / forecasts — a debugging dump);
  «Рекомендации и инструкции» (filled only by the AI answer); the registry's
  «Родительская» stays «—» (live never sets `parentId` / version links from any
  flow it exposes); persistence of the open state of the active card and its
  blocks.

### Plan, fact and deviation (live 2.3.526)

Ported 2026-12-06 (`crates/domain/src/evaluation_plan.rs`,
`crates/db/src/evaluation_plans.rs`,
`crates/http/src/routes/evaluation_plans.rs`, `evaluation_data.rs`,
`apps/web/src/features/evaluation/plan-fact.tsx`). Legacy `g5EvalPlan`,
`g5EvalCard`, `g5EvalDeviation`, `g5EvalFinance`, `g5EvalDynamics`,
`g5EvalTotals`, `g5EvalActivities`.

- **Where live takes plan lines from:** `gate4Production.campaigns` = the Gate 3
  product cards «Яндекс Директ / Мастер кампаний» (Gate 0 channel «Яндекс Директ
  | РСЯ» → tool «РСЯ») and «Таргет · VK Реклама» (→ «VK Реклама»). A card is a
  plan line once any of name, budget, objective, launch status or notes is
  filled. Plan id `master:<product_id>` / `vk_target:<product_id>`.
  `GET …/evaluation/data` returns them as `plans` (the scope's product, all
  products at company level).
- **«План и прогноз»:** per observation of the tool, «<инструмент> ·
  <кампания>», the reason the plan is not comparable, «Подтверждённая связь с
  кампанией Gate3» (select «Связь не подтверждена» + the plan lines of the
  campaign's product; `PUT /api/projects/{id}/evaluation/plan-links`
  `{campaign_id, tool, plan_key|null}` → 204, 422 when the plan is not a line of
  the campaign's product; table `evaluation_plan_links`), the forecast line
  (none: Gate 5 forecasts are not linked), «Прогноз не является историческим
  фактом.», then the tool's plan lines («<название> · <статус запуска> · бюджет
  <бюджет> · ID <id>»; the launch status is shown as its label where live prints
  the raw value) and «Открыть связанные инструменты Gate3».
- **Comparable plan** (`plan_check`): no link → «Нет подтверждённой связи с
  планом Gate3 по ID кампании и инструменту.»; a link but no approved plan, or a
  plan whose period, currency, time zone or conversion definition differ →
  «Период, валюта, часовой пояс или определение не совпадают.»; an approved plan
  for another tool → «Область плана не подтверждена для этого места показа.».
  Connecting the approved Gate 3 product Search versions to the campaign and
  period is pending, so the linked plan column stays empty with «не совпадают».
- **Товарная галерея на поиске.** В Gate 3 выбор места показов читается из
  настроек ЕПК или пакетной стратегии Директа. Подготовка объявления, выбор
  места показов и результат модерации отображаются отдельно.
  [Требования Яндекса](https://yandex.ru/support/direct/ru/product-gallery/about)
  зависят от того, ведёт объявление на отдельный товар или каталог. Для
  товарного объявления проверяются способ генерации, состояние фида и доступные
  поля фильтра. В [`ads.get`](https://yandex.ru/dev/direct/doc/ru/ads/get) у
  `ShoppingAd` товарные условия читаются из `FeedFilterConditions`, а условия
  каталога из `ListingFeedFilterConditions`. У отдельного `ListingAd` условия
  каталога находятся в `FeedFilterConditions`. Если прежнее чтение сохранило
  только общий признак, состояние фильтра уточняется при новом чтении Директа.
  Наличие отдельного предложения проверяется в Директе, если его нет в ответе
  API. Для страницы услуги этот шаг не нужен.
- **Фактические результаты товарной галереи.** В Gate 4 данные
  [блока `PRODUCT_GALLERY`](https://yandex.ru/dev/direct/doc/ru/report-format)
  сохраняются в импорте Поиска для той же кампании и периода. Показы, клики и
  расход галереи входят в итог Поиска. Ноль появляется, когда Директ вернул
  полный разрез по блокам показа кампании.

- **Пары «запрос — URL» Вебмастера.** Обновление паспорта сохраняет только
  строки, полученные с
  [точным фильтром по URL или запросу](https://yandex.ru/dev/webmaster/doc/ru/reference/host-query-analytics),
  для органического поиска по всем устройствам и регионам. На Gate 4 фраза и
  целевая страница берутся из семантики Gate 1. Поле частотности требует
  подтверждённого источника Wordstat. Импорт «Объём показов/мес» из прогноза
  Директа остаётся в семантике Gate 1. Пропущенный день не считается нулём.
  Изменения рассчитаны при полном покрытии двух соседних периодов одинаковой
  длины. Если источник показывает другой URL, рекомендация Gate 5 открывает
  фактические результаты для этой страницы. Сама рекомендация не меняет
  семантику или рейтинг страницы.
- **Файл Вебмастера.** В «Дополнительный импорт и история» выберите
  «Органический поиск», подтвердите компанию или продукт и укажите ID
  подключенного сайта Вебмастера.
  [Расширенная выгрузка](https://yandex.ru/dev/webmaster/doc/ru/reference/enhanced-export)
  содержит дату, хост, URL, запрос, регион, показы, клики и позицию.
  Региональные результаты из файла остаются отдельными от отчёта API и итогов по
  странице. Частичный отчёт сохраняет только полученные строки.

- **«Фактические результаты»:** a card per observation (title, «<с> — <по> ·
  <валюта> · <часовой пояс> · <вид> · <продукт>», «Источник … · ID … ·
  определение …», table Показатель / единица · Факт). Rows (`card_metrics`):
  base metrics except margin / orders / revenue that are a paid tool's six
  traffic metrics, or known, or impressions / clicks of any tool but email;
  unknown stays «—». In product Metrika results and the Gate 5 product funnel,
  Ecommerce item events retain their independent visit totals from the existing
  counter and confirmed Gate 2 item association. For several confirmed IDs, a
  single visit-count report per event uses an EXISTS filter on the item-event
  set: the exact ID is in the confirmed set and the same event has the selected
  type (detail, add, purchase). Metrika counts unique matching visits across the
  IDs; do not sum per-ID visit totals. Preserve the domain, completed period and
  last-transition Search / Network / organic / all scope. An absent event row
  stays unknown, an explicit zero row is zero, and sampled or unfinished data
  cannot establish exact counts. They are separate stages, not confirmed
  sequential transitions: no loss or conversion percentage is calculated without
  the same-visit order of events. Payment is confirmed separately by the
  business linkage. Both Gate 4 and Gate 5 link to the same product's existing
  Gate 2 Metrika confirmation step.
- **«План, факт и отклонение»:** «Совокупно · <инструмент>» totals of
  observations sharing period, currency, time zone and definition (a sum is
  unknown if any part is); per observation the table Показатель · План · Факт ·
  Отклонение (absolute = fact − plan, relative = (fact − plan) / |plan|, unknown
  when plan or fact is unknown or plan = 0), «Динамика сопоставимого периода»
  (the latest earlier observation of the same campaign, length, currency, zone,
  definition and tool; else «Нет сопоставимого предыдущего периода.») and
  «Финансовая оценка» from the newest matching business link: gross = revenue ·
  margin / 100, result = gross − spend, CPA = spend / conversions, CAC = spend /
  paid sales (only «оплаченные продажи»), ROAS = revenue / spend, ДРР = spend /
  revenue, ROMI = (gross − spend) / spend.
- **«ИИ · Анализ и оптимизация»:** live sends the confirmed facts, plan and
  forecast to its AI service (`guruAiRequest`). The button is shown disabled
  with «ИИ-анализ в GURU отключён …» (TECH.md: no AI in v1); its
  recommendations, accepted actions and «Рекомендации и инструкции» are not
  ported.

### Change journal (live 2.3.526)

Ported 2026-12-06 (`crates/domain/src/evaluation_iteration.rs`, table
`evaluation_iterations`, `apps/web/src/features/evaluation/journal.tsx`). Legacy
`renderGate5Journal`, `G5_CHANGE_LEVELS`, `G5_CHANGE_STATUSES`,
`G5_TARGET_METRICS`.

- Columns: Дата события · Кампания · Тип · Уровень · Было · Стало · Событие ·
  Источник · Метрика · Проверка · Статус · Итог. Structure events: Статус
  «Зафиксировано», Итог «Источник: импорт файла», Метрика / Проверка «—».
  Recorded changes: Событие = причина, Источник = гипотеза, the target metric,
  the check date, the status and the outcome. Newest first.
- Levels Кампания / Группа / Объявление / Ключ / Площадка / Ставка / Бюджет /
  Стратегия / Посадочная / Оффер; statuses Запланировано / Внесено / Проверяется
  / Сработало / Не сработало / Откатить / Зафиксировано; metrics CPA / CPL / CTR
  / CR / Лиды / Расход / ROAS.
- **Rewrite addition:** live creates iterations only by accepting an AI
  recommendation (and from structure imports); it has no manual form. With AI
  disabled the rewrite adds «Добавить изменение» (campaign from the registry or
  «Не указана», dates, level, было / стало / причина / гипотеза, metric, status,
  итог) with «Изменить» / «Удалить». Validation
  (`evaluation_iteration::validate`): «Стало» required, texts ≤ 10 000
  characters, check date not before the change date. Routes
  `POST /api/projects/{id}/evaluation/iterations` (201), `PUT` /
  `DELETE …/iterations/{iteration_id}`; the product must be the project's.
- For a recorded RSYA change, «По записям журнала» uses the saved Passport
  duration for that scope and two exact, complete windows on either side of the
  change day. Both windows must end by the requested check date and the later
  window must have closed. The change day is skipped. Use the same verified
  campaign landing, placement, goal, time zone and compatible report settings.
  Report totals are used only when their detail supports the whole selected
  page.
- Compare the selected metric. CPA divides spend by the specific goal's
  conversions, CTR divides clicks by impressions, and CR divides the same goal's
  conversions by clicks. CPL, qualified leads, and ROAS use confirmed business
  records from the same scope. The displayed change is after minus before, with
  the relative percentage available only for a positive baseline. Other applied
  changes in the two windows are listed as possible influences. This comparison
  keeps the manual outcome and status as saved.
- **Registry:** each row shows the name and «GURU: — · кабинет: <id>» as live;
  «Родительская» is «—».

### Webmaster organic results by page

The Passport Webmaster refresh adds exact company and product URLs to the Gate 4
organic search import history. The automatic facts use the bound host's standard
organic search, across all devices and regions. Gate 4 shows dates with observed
clicks and impressions in the selected evaluation period, with the company
period used if a product has no confirmed period. With no confirmed period, the
view shows the last 14 completed Moscow days. Missing days are excluded from the
subtotal and appear as incomplete coverage. CTR is 100 × clicks / impressions
when impressions are positive. Average position is weighted by impressions when
all days with impressions have a position. An unavailable source retains
previous facts, and the file import remains available to supplement the history.

### Gate 4 in the sidebar

`sidebar::evaluation(product)` counts the six navigator blocks of the **selected
product** from its imported data (the same statuses as the product scope of the
page); without a selected product all six are «Не начато» (live reads the
product projection only). The step list uses the same statuses. The sidebar and
Navigator compute these statuses from distinct report, setup and journal keys
plus the shared campaign, snapshot and business data. The Evaluation page loads
the detailed rows for its tables and analysis.

### Navigator block statuses (counted in the sidebar: the first six)

Statuses use the selected scope's data (company or `product_id`).

- **Настройка отчётности** (`setup`): any saved campaign, group or ad setup →
  ready; else not_started.
- **Импорт данных и снимки периодов** (`input`): no imported report rows →
  not_started; reports and at least one period snapshot tied to a campaign →
  ready; reports only → in_progress.
- **Рекламная оценка** (`ad`): any perf, query or placement report rows → ready;
  else not_started.
- **Связка с бизнесом** (`bridge`): a saved business link → ready; leads known
  but no link → in_progress; else not_started.
- **Финансовая оценка** (`finance`): financial result complete → ready; spend
  and leads known → in_progress; else not_started.
- **Журнал изменений** (`journal`): at least one journal row (structure event or
  recorded change) of the scope → ready; else not_started.
- Not counted in the sidebar, used inside the page: **Реестр кампаний**
  (`registry`, any campaign → ready), **Сравнение до/после** (`compare`, a
  campaign with comparable before/after snapshots → ready), **Финальное
  решение** (`decision`, a campaign with a spend decision → ready). The page's
  own «progress» = ready of all nine / 9.

### Tool catalogue

Ported 2026-12-06 (`crates/domain/src/evaluation_tools.rs`,
`GET /api/projects/{id}/evaluation/tools`, `apps/web/src/features/evaluation`).
Legacy `G5_EVAL_TOOLS`, `g5EvalCatalog`, `g5EvalPlatforms`, `g5EvalToolHtml`,
`g5EvalExportGuideBody`.

- **Catalogue order:** yandex_metrika, google_analytics, yandex_search,
  yandex_rsya, yandex_organic, google_search, google_display, google_organic,
  youtube_content, youtube_video, meta_ads, instagram_content, facebook_content,
  vk_ads, vk_content, telegram_ads, telegram_seeding, telegram_content, email,
  site, pr; then, **company only**, the Gate 3 company 5A tools in stage order:
  articles_cases, yandex_business, google_business, online_chat, online_payment,
  abandoned_cart, review_collection, referral, loyalty (PR-публикации → pr and
  Email-рассылки → email are already listed). `yandex_direct` («Кампании и все
  места показа») is in the legacy list but is shown only through its legacy
  Direct route; CRM and «Другой инструмент» are not listed.
- **Platforms:** Google, Яндекс, Meta, ВКонтакте, Telegram, Email-рассылка
  (email, abandoned_cart), Сайт и контент (site, articles_cases, online_chat,
  online_payment), PR, Удержание и рекомендации (referral, loyalty); Яндекс for
  Метрика, Директ, Вебмастер, Бизнес, Сбор отзывов. Groups appear in the order
  of their first tool. Title «<платформа> · Компания» / «· Продукт/Услуга»;
  **«Яндекс» has no suffix** in either scope.
- **Categories** (order of first tool; Яндекс always Реклама, Органический
  поиск): Вебмастер and Search Console → «Органический поиск»; else by kind:
  paid «Реклама», organic «Контент», measurement «Аналитика», earned
  «Публикации», owned «Сервисы».
- **Яндекс:** Поиск and РСЯ sit in one «Яндекс Директ» disclosure under
  «Реклама»; Метрика, Яндекс Бизнес / Карты / Отзывы and Сбор отзывов are listed
  **after all groups**, each on its own.
- **Visibility:** a tool is hidden when Gate 0 switched it off (01 «Visibility»,
  `marketing_view::disabled_tools`); the key is the tool id itself when it is an
  alias key (`google_search` stays `google_search`), else the normalised id. A
  group without visible tools disappears.
- **Card** (collapsed): name (labels: Поиск, РСЯ, Яндекс Вебмастер, Google
  Search Console, else the tool name), state «Не загружено» / «Загружено» (+
  «Последняя загрузка: …»; none for Поиск), and a line: none for Поиск / РСЯ /
  Вебмастер, the report title for a tool without a confirmed export, else the
  first report's purpose. Body: (company Вебмастер only) «Контроль индексации и
  позиций» = Gate 2 Вебмастер steps 3.1–3.3 «Проверьте страницы в поиске /
  приоритетные URL / видимость и позиции», each «Требует наблюдения», «Как
  сделать», «Нажмите «Проверить».», «Проверка ещё не выполнялась.», «Проверить»,
  «Открыть Яндекс Вебмастер ↗», plus «Открыть подключение в Gate 2»; then «Как
  выгрузить и импортировать отчёт»; «Импортировать отчёт». Поиск has an empty
  body unless it is the active tool (Search workspace).
- **Export guide** (built when opened): context line «<платформа> → <имя
  инструмента> · Компания: <проект> | Продукт / Услуга: <имя> · product_id: <id>
  · кампания: <№ | не выбрана> · кабинет: <id | определяется источником> ·
  <период | период ещё не выбран: …>», then one disclosure per report «<title>[
  · экспорт не подтверждён]» with «Что сделать / Где нажать / Как проверить /
  Сверка (инструкция)». Reports: Директ Поиск — Общая эффективность кампаний,
  Поисковые запросы, Таргетинги / условия показа, Объявления; РСЯ — Общая
  эффективность кампаний, Объявления, Площадки РСЯ; Вебмастер, Метрика, GSC
  (запросы + страницы), GA4, Google Ads Search / Display, YouTube контент /
  видеореклама, Unisender — confirmed tables with their own steps, column
  mapping and limits; every other tool one «подтверждённый подготовленный» file
  with a confirmation step and its limit. Steps end with the shared downloads →
  columns → mapping → sheets → «Вернитесь в Gate4 → <scope> → <path>» → import →
  preview → ownership (company: unattributed stays with the company; product:
  product_id must be in the file) → repeat → confirm → results; checks = limit +
  six shared checks. Help links: the report source (+ the Директ CSV note for
  Директ). Texts in `ru.json` `evaluation.guide` / `evaluation.reports`; live
  writes «проверена18.11.2026», «30мин–2ч», «1000примеров», «500строк», «в0»
  without spaces (a legacy text-integrity artefact) — the rewrite keeps the
  spaces.
- «Загружено» (green) once the scope holds a report or structure import of the
  tool (`import_status`; a failed import does not count), with «Последняя
  загрузка: …» in the active card.
- **Not ported yet:** campaign and period filters in the guide context, the
  Вебмастер checks («Проверить» disabled), the coverage / manual marks / history
  under steps 3.1–3.3. The active tool is ported (below).

### Methodology (seed)

- Daily: report №1 (overall campaign slice), №5 (does the strategy have enough
  data); today/yesterday + 7 days.
- Weekly: №2 search queries, №3 search targetings, №4 ads; 7 days (14 if low
  volume).
- Every 2–3 weeks: №6 before/after with equal-length periods, №7 lead quality /
  business result. Evidence: Расход, Конверсии, CPA, Ценность конверсий,
  Было/Стало CPA, Лиды, Клиенты, CAC, Выручка.

### Nine blocks

| #   | Block                           | Content                                                                                                                                                                                                                                       |
| --- | ------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0   | Реестр кампаний                 | Campaign passport: GURU id, cabinet id, platform, type (Поиск/РСЯ/ЕПК/Медийная/Ретаргетинг/PMax), objective, landing, status, launch/stop dates, parent; version links old → replacement. Registry key = `[toolFamily, account, externalId]`. |
| 1   | Настройка отчётности            | Cabinet structure (campaigns, groups, ads, phrases) imported from Direct structure XLSX («Тексты» sheet).                                                                                                                                     |
| 2   | Импорт данных и снимки периодов | Each upload = snapshot of one campaign for one period (below).                                                                                                                                                                                |
| 3   | Рекламная оценка                | Query / condition / placement evaluation. Decisions: Оставить / Минусовать / Проверить / Отключить / Усилить.                                                                                                                                 |
| 4   | Связка с бизнесом               | Lead → order → revenue from a CRM/business file («links»).                                                                                                                                                                                    |
| 5   | Финансовая оценка               | CPA = spend/leads; CAC = spend/orders; ROAS = revenue/spend; ДРР = spend/revenue; ROI = (revenue·margin − spend)/spend; ROI is `null` when margin is missing.                                                                                 |
| 6   | Журнал изменений (iterations)   | Было → стало → гипотеза → дата проверки → итог. Levels Кампания … Оффер. Statuses Запланировано … Зафиксировано.                                                                                                                              |
| 7   | Сравнение до / после            | Automatic per campaign (below).                                                                                                                                                                                                               |
| 8   | Финальное решение               | Rule-based recommendation (below).                                                                                                                                                                                                            |

### Import pipeline (the most valuable logic to re-implement)

**File reading:** CSV or XLSX (single sheet with metrics, else fail). All cells
pass UTF-8 integrity check. A successfully recorded import refreshes Evaluation,
Sidebar, Navigator and Forecasting for the same project. Refused files refresh
the Evaluation import history.

**Header detection:** within first 40 rows via alias table RU/EN
(`G5_EVAL_ALIASES`). **Direct preamble** detection requires «Отчёт:» and
«Клиент:»; reads login «(login)», «Период:» dates, currency (₽ → RUB), Часовой
пояс, Атрибуция, Цель, НДС, «Фильтры отчёта/Отбор» (coverage). Tool inferred:
`yandex_search` if query column or «Размещение в поиске»; `yandex_rsya` if РСЯ.
Extra Direct metrics: directRevenue, directOrders, directProfit, ROI, ДРР,
Отказы, CR, CPA, CPC — **Direct-attributed revenue/orders are discarded as
payment evidence.**

**Report types:** payload `type ∈ business | query | placement | perf` (+ legacy
`search_placement`); Direct `kind ∈ queries | search | sites | rsya | summary`,
each with Yandex setup instructions.

**Validation** requires: known tool + account id; 3-letter ISO currency if money
present; IANA time zone; valid period with row dates inside it; conversion
definition; Direct header matches confirmed metadata; product ownership via
`product_id` in file or existing registry link (**selecting a product is not
evidence**); explicit `confirmed`. Entity sets may not partially overlap a
previous import.

**Snapshot model:**

- Import axis = [tool, account, type, periodStart, periodEnd, currency, tz,
  conversionDefinition, conversionKind] +
  attribution/VAT/coverage/kind/dimensions for Direct. Import key = axis +
  sorted entity ids.
- Duplicate with identical rows → `unchanged`. Otherwise skipped unless mode
  `update`; on update old doc gets `supersededBy`, status «Заменён после
  подтверждения», old rows copied to `previousData`.
- Row identity = (campaign, date, group, ad, query, condition, dimensions); two
  different rows with same identity = error.
- Import refuses to merge ambiguous ids, change attribution of an existing
  campaign, or mix tools for one campaign.
- Per campaign writes one
  `periodSnapshot {campaignId, importId, periodStart, periodEnd, reportType, metric sums}`
  — a sum is `null` if any row's value is null; reach kept only for single-row
  files.
- Business files write
  `links {orders, actualRevenue, margin (single value only), leads}`.

**Canonical snapshots:** one per (campaign, start, end). Priority perf 4 >
search_placement 3 > placement 2 > query 1; ties → newest `updatedAt`.

**Granularity:** 1 day = day; ≤7 = week; ≤31 = month; else period.

**Direct landing confirmation in the registry:** the existing campaign stores
separate confirmations for Search and the ad network, scoped to its Direct
account. Use a matching Gate 0 URL from the report or connected advertiser, or
verify and enter the actual Direct URL. Campaign and group links require
confirmation of a shared destination. Row attribution uses only campaign
performance detail with confirmed group or ad links. Campaign totals, query rows
and duplicate group subtotals stay out of page results. First independent
confirmations can use existing detailed reports. Reassignments become effective
on the next full Moscow reporting day and retain the earlier mapping. Reports
spanning a change need dated rows to attribute the affected detail. **Approved
product Search and РСЯ comparisons:** the same plan link is available from the
approved Gate 3 version and the Gate 4 report. The campaign, cabinet and
placement come from the registry; the immutable version must match its confirmed
product page and exact reporting period. A valid version was approved before the
period began. Only page-level fact with proven report coverage can produce
deviations. Compare counts in the same time zone, and check currency and VAT for
spend. Conversion comparison requires the selected goal identity and
attribution. The РСЯ approval form confirms the budget before VAT and records
the existing Direct report coverage for РСЯ and its reporting time zone in the
approved version. Earlier budgets without confirmed settings continue to show
their approved amount and available fact.

**Search workspace and Direct API:** uploaded XLSX revisions and matching
reports already received from the API appear in the same Search panels. A
multi-campaign API report is opened by its import and campaign, with separate
facts for each campaign. Partial reports retain the requested end date and show
the actual last covered day. Only complete comparable revisions can enter the
Search trend, and partial views omit plan deviation.

**Before/after (block 7):** snapshots of one campaign filtered by selected
period; latest per (reportType, start, end); bucketed by (reportType,
granularity); greedy chain of non-overlapping snapshots within bucket; needs ≥2;
prefer finest granularity, then more snapshots, then latest end. Compare last
two on CPA → «Лучше / Хуже / Без изменений»; <2 → «Недостаточно данных для
сравнения».

**Decision rule (block 8)** on latest canonical snapshot + link with same
periodEnd: no spend or no leads → Проверить; weak queries (spend>0, explicitly
zero conversions) → Минусовать слабые запросы; a linked sale without margin →
Проверить; ROI as in block 5 (0% margin gives −100% ROI). Unknown conversions
give a row verdict of Проверить and never trigger query exclusion. ROI>0 →
Масштабировать; ROI<0 → Остановить / проверить; else Продолжить.

**Rewrite (ported 2026-12-06):** `crates/domain/src/evaluation_import.rs`
(reading, header aliases, Direct preamble, numbers, tool detection, «Тексты»
structure), `evaluation_ledger.rs` (entry, validation issues, axis / key /
digest, duplicates, commit plan, Search template checks, structure journal),
`evaluation_view.rs` (canonical snapshots, granularity, chains, before/after,
decision, finance, ad verdicts, observations, Search facts and trend); tables
`evaluation_imports`, `evaluation_campaigns`, `evaluation_rows`,
`evaluation_snapshots`, `evaluation_links`, `evaluation_structure_rows`,
`evaluation_journal` (`db/migrations/20270136000000_evaluation_imports.sql`,
`guru_db::evaluation`); routes
`POST /api/projects/{id}/evaluation/imports/preview` (writes nothing),
`POST …/imports` (commit; a refused file is kept as «Ошибка импорта»),
`DELETE …/imports/{import_id}`, `GET …/evaluation/data?product_id=` (history,
tool states, the nine blocks, Search panels) and `?product_id=` on
`…/evaluation/tools` (block statuses from the scope's data). The browser reads
the sheets (XLSX / XLS via `/api/spreadsheet/rows`, CSV / TSV / TXT locally);
the server re-parses and decides. A later Direct / Metrika API import builds the
same `Report` and calls the same `commit` (`source = 'api'`).

- **Statuses:** Импортирован / Обновлён с историей (the new import of an update)
  / Заменён после подтверждения (the replaced one; its rows, snapshots and links
  stay, out of the views) / Импорт выполнен, изменений нет (same rows: a history
  entry, nothing written) / Ошибка импорта. A skipped repeat («Повторный период»
  = keep) writes nothing: «Уже импортировано. Существующий снимок оставлен без
  изменений.».
- **Scope:** company views read every campaign of the project; a product reads
  the campaigns attributed to its `product_id` (and the company-level Search
  analyses).
- **Direct structure** («Тексты» sheet): allowed from «Поиск» / «РСЯ» or
  «Дополнительный импорт»; same signature → «Импорт выполнен, изменений нет»;
  otherwise the previous structure of the campaign is replaced and the
  differences are journalled (group / ad / phrase added or removed; title, text,
  landing, region, phrase status, group negatives changed) followed by
  «Импортирован файл структуры»; journal events stay when an import is deleted.
- **Delete:** removes the import and the data created from it; imports it
  replaced become active again; registry campaigns left without data leave the
  registry.
- **Deviations from legacy:** the РСЯ title regex reads the intended `[\s:]`
  (legacy's `[\\s:]` misses «Отчёт: Площадки РСЯ»); the original XLSX is not
  kept (the Search message is «Отчёт сохранён.» instead of «Отчёт и оригинал
  XLSX сохранены.»); Search row ownership is simplified to the row's own
  `product_id`, else its campaign's registered product; legacy registry
  migrations (old `gate5` campaign records) are not imported; parsing failures
  in the preview are recorded as «Ошибка импорта» only when the file is
  submitted (the picker submits a refused file at once, as live shows the
  alert). Rows per file are capped at 20 000 and a request at the 1 MiB body
  limit.
- **Tools:** Директ Поиск / РСЯ and Метрика are covered by the parser tests and
  the API tests (preview → import → unchanged → update → failed; Метрика from
  the card; Search workspace; structure + journal + delete); every other tool
  goes through the same generic path (alias headers, a confirmed account /
  currency / time zone / conversion definition). Not ported: the optimisation
  cycles and diagnostics of the Search workspace (below), Direct / Metrika API
  fetching.
- **API import (Direct, ported 2026-12-06):** the passport Direct «Обновить»
  enqueues the job `direct_report_import`
  ([integrations/yandex.md](../integrations/yandex.md) «Direct report import»).
  The window is fixed when requested from the confirmed company passport period
  and ends at the last completed day in Europe/Moscow. The last 30 completed
  days are used when no period is confirmed. Gate 4 keeps the actual coverage
  for partial periods and calculates deviations only for complete observations.
  Overlapping Direct aggregates are counted once. Reports:
  `AD_PERFORMANCE_REPORT` (CampaignId, CampaignName, AdGroupId, AdId,
  AdNetworkType, Impressions, Clicks, Cost, Conversions; one row per entity for
  the whole window) and `SEARCH_QUERY_PERFORMANCE_REPORT` (CampaignId,
  CampaignName, AdGroupId, Query, Impressions, Clicks, Cost, Conversions), money
  in currency units without VAT; the TSV is checked as legacy `directTsv`
  (header, field set, «--» = empty, ≤ 12 000 lines; else `api_schema`). Perf is
  split by AdNetworkType: SEARCH → `yandex_search` perf, AD_NETWORK →
  `yandex_rsya` perf; queries → `yandex_search` query. Each slice becomes a
  Direct export (preamble «Отчёт / Клиент: <login> (<login>) / Период / Часовой
  пояс: Europe/Moscow / Атрибуция: модель по умолчанию API Директа / Цель: все
  цели / НДС: без НДС / Фильтры отчёта» + the alias headers;
  `crates/domain/src/evaluation_api.rs`) and goes through the same `parse` →
  `commit` as a file with `source = 'api'`, the company entry and «Повторный
  период» = update (same rows = «Импорт выполнен, изменений нет»; revised
  numbers = «Обновлён с историей»). A campaign already in the registry keeps its
  product; new campaigns are company-level. A refused slice is kept as «Ошибка
  импорта» (`source = 'api'`). «Последнее обновление» = the newest
  `source = 'api'` import (+ «данные по <periodEnd>»). Known edge: a campaign
  that first appears in a later window with the same axis is refused as a
  partial overlap (as a file would be).

### Yandex Direct «Search» workspace

- Two fixed XLSX templates «GURU · 01 · Поиск · Поисковые запросы» and «GURU ·
  02 · Поиск · Эффективность». Preparation enforces exactly one numeric campaign
  id, integer ids, one «Итого» row, valid period, placement proven Search-only.
- Direct API import (`passport-fetch`) accepts perf split SEARCH/AD_NETWORK +
  queries into the same model (ported: «API import» above).
- **Optimization cycles** per campaign: phases Оптимизация → Ожидание данных →
  Оценка результата → Завершён. Measurement window = last change + learning
  days + 1; scheduled check = start + period length + conversion lag (lag must
  be confirmed for conversion/CPA/revenue metrics). Next measurement must have
  same report kind, same comparison key (account, currency, tz, goal,
  attribution, VAT, coverage), same dimensions, same period length, start after
  baseline and change, completed day in report tz. Result = after − before;
  success = >0 for «increase», <0 for «decrease».
- **Rewrite (2026-12-06):** «Загрузить XLSX» → «Проверяем XLSX…» → «Проверка
  XLSX перед сохранением» («<файл> · №<id> · <с> — <по> · N строк», the
  placement confirmation when the file does not prove Search itself,
  «Подтверждаю, что фильтры и охват совпадают …» when the same report exists) →
  «Сохраняем отчёт…» → «Отчёт сохранён.» / «Такой отчёт уже сохранён. Дубликат
  не добавлен.»; a refused file shows «<файл> — <причина>» and «Проверьте
  параметры выгрузки.». The loaded panel shows «Отчёт загружен», the source
  lines, «Уровень анализа» (whole campaign or one group), Расход / Показы /
  Клики / CTR / CPC / Конверсии / CPA (the official «Итого» wins for additive
  metrics), «История загрузок», «Все показатели» (all 14 metrics, the row-sum
  minus «Итого» differences, rows without a query, the raw rows in pages of 50
  with «Итого»), «Динамика» (the previous comparable report: same comparison
  key, length and dimensions, ending before this one; else why not). A Search
  analysis is company level: it is listed in the registry and history, not as a
  period snapshot of the nine blocks. «История загрузок» lists every saved
  revision (file, «<кабинет> · №<id> · <с> — <по> · <дата>», « · архив» for a
  replaced one) with «Открыть» / «Открыт»; opening one loads it
  (`GET /api/projects/{id}/evaluation/search/{import_id}?product_id=`) with its
  levels, rows and dynamics; «Оригинал XLSX не сохраняется …». «Результаты
  анализа» shows live's prompt and the disabled «ИИ · Анализ и оптимизация»
  (live sends the rows to its AI service).
- **Not ported (cycles and diagnostics):** on live an optimisation cycle starts
  only by accepting an AI action in «Результаты анализа»
  (`g5DirectAcceptAction`), so with AI disabled there is no entry point; the
  diagnostics (`g5DirectDiagnostics`) are rendered only in the Direct workspace
  reached through the legacy Direct route of the navigator
  (`g5EvalSelectDirectRoute`), not from the Gate 4 page.
- **Diagnostics:** total ≠ detail → reconcile; clicks>0 with 0 conversions →
  verify goal; missing goal/attribution/VAT → metadata; query rows without text
  → query-gap.
- Cycle groups: add / keep / revise / pause keywords, negative candidates, РСЯ
  placements, audiences, creatives.

### Inputs / outputs

In: campaigns + approved plans (Implementation), goals, economics. Out:
canonical snapshots + business links → Forecasting; decisions → tasks in Reports
journal; events → Calendar.

---

## Gate 5 · Стратегия и прогнозирование (Strategy & forecasting) — storage `gate-3` / `gate-8`

**Question answered:** given the goal, budget and observed facts, what result is
likely, how confident are we, and what should change.

Three generations exist in legacy; **only 4c is active**. The README's Monte
Carlo description is stale.

### Compact decision view (#212)

The first card presents the selected company or product, the current scoped
campaign and placement when known, the goal and deadline, confirmed fact and
conditional forecast. The goal-gap status is a presentation of the current
server estimate, including a missed mandatory interval or unknown input. The
single priority action uses the Aladdin decision for that same goal version,
plan, period and observed report evidence. A mismatched recommendation is not
shown as the current next action. When the main goal is missing, its Gate 0
editor is the source to open.

The goal/period and calculation basis, source boundaries, recommendations and
5A, learning, history, exports and source navigation stay available. Detailed
sections remember manual expansion per company/product scope. A direct source
link reveals its target even inside a collapsed section. Reading the overview
never writes progress or changes the historical forecast.

### 4a. Legacy Monte Carlo v2.1 (superseded, documented for reference)

2000 runs; benchmark cpc 60, ctr 2%, siteConversion 2%, saleConversion 20%,
uncertainty 0.35. Triangular quantile map {min, center, max}. Fact distribution:
center = median, u = clamp(max(0.2·√(2/n), 1.28·(sd/mean)/√n, n<5 ? 0.15 :
0.05), 0.05, 0.35) → floors n=2 20%, n=3 16.3%, n=4 15%, n≥5 → 5%. Chain clicks
= traffic·ctr; leads = clicks·cvr; sales = leads·saleCvr; revenue =
sales·avgCheck; cost = revenue·(1−margin); profit = revenue − budget − cost;
CPL/CPA; ROI = profit/budget. Seeded PRNG (mulberry32, FNV-1a seed). One shared
«quality» draw for ctr/siteConversion/saleConversion. Scenarios at percentiles
50/80/20/5; ranges P10/P50/P90; sensitivity ×1.1 ranked by |Δprobability|.
Missing-data navigator with hard gates (`goalResult`), impact ordering.
Reliability низкая/средняя/высокая by periods/completeness/facts.

### 4b. Engine v3.2 «evidence-first, no benchmarks» (computation still used by export/now-guide)

- Observations = canonical Evaluation snapshots of **one** campaign of the
  selected product joined with business link of exactly the same period;
  non-overlapping (longest wins); multiple campaigns → user must pick one, never
  mixed.
- Parameters: each is a **fact** (ratio of sums over observations) if available,
  else an explicit **assumption** from Implementation plan or Gate 1 economics:
  cpc = Σspend/Σclicks; clickToLead = Σleads/Σclicks; leadToSale; clickToSale;
  cpl; cpa; averageCheck = Σrevenue/Σsales; margin, allowedCpa, allowedCpl (Gate
  1); budget (Implementation plan).
- Compute: futureSpend = budget | budget − actualSpend (current) | 0 (past).
  clicks = futureSpend/cpc; leads = futureSpend/cpl else clicks·clickToLead;
  sales = futureSpend/cpa else leads·leadToSale else clicks·clickToSale; revenue
  = sales·avgCheck; actuals added, unknown = NaN; profit = revenue·margin −
  spend; ROI = profit/spend. Route recorded.
- Scenarios need ≥2 per-period observations: favorable q0.25 cost / q0.75 rates;
  unfavorable inverse; stress = observed max cost / min rate; custom overrides
  (changing cpc or conversion invalidates fact cpl/cpa).
- Range P10–P90 of per-period outcome samples scaled to planned spend (≥3
  samples). Probability = empirical share meeting target.
- Status: errors → problem; no value → not_started; uses assumptions →
  in_progress; else ready. Six launch checks. Recommendation currently only
  «cost over allowed limit».
- Company view: per-product contributions summed, never allocating budget
  implicitly; ambiguous multi-product campaigns excluded.
- Audit (read-only «итоговая проверка»): 7 company + 7 product questions with
  status and source links.

### 4c. Active UI: 5A funnel workbench + learning loop (GLL)

- Scope select (Компания or product); command panel (goal, budget, period,
  sources); «Маркетинговая воронка 5A» with metrics per stage; history; sources.
- Period model: `GuruPassportPeriods` (change date, duration 7/14/28/custom,
  baseline before, evaluation after).
- Facts: only confirmed snapshots in RUB, Europe/Moscow, matching account/tool;
  sales/revenue only with `salesDefinition === 'paid_sales'`; baseline period
  must be fully, contiguously covered.
- Pace estimate: actual-to-date + (basis value / basis days)·remaining days, per
  series from Passport API rows (Метрика, Вебмастер, Директ).
- Probability needs ≥3 non-overlapping comparable periods with same length and
  spend = budget.
- **GLL learning loop** (6 steps): fix before launch → execution journal → miss
  diagnosis → model update → decision → knowledge base.
  - Rate ranges: Beta(k+0.5, n−k+0.5) posterior P10/P50/P90, widened by
    calibration factor f (a, b divided by f²).
  - Count ranges = point ± 1.2816·(sd/mean of daily rate)·point·f.
  - Calibration: if 80%-interval coverage < 0.8 with ≥5 cases, f = min(4, 1.2816
    / z((1+cov)/2)).
  - Bayesian update prior weight 50.
  - Diagnosis order: data → execution (spend < 80% budget) → volume (binomial
    CDF ≥ 0.05) → first broken 5A link → external.
  - Decision: stop if P(cost > allowed) > 0.9 via Beta CDF at CPC/allowed.
  - Locks immutable, identified by content hash.

### Read-only 5A map (gate-3 original)

Узнал / Понравился / Изучает / Покупает / Рекомендует per company and product,
projecting Gate 0 platform/strategy and Implementation SMM/channels/campaigns;
each item ready/gap with deep link; «N из 5 этапов». Its renderer is overwritten
by the workbench at runtime; keep as a section of the new Forecasting page.

### Live structure (2.3.526) — the page to port

- **Цель и период**: «Цель не подтверждена»; Цель / Целевой показатель / Период;
  Дата изменений; Длительность 7 / 14 / 28 дн. / Своя («Укажите целое число дней
  от 1 до 550.»); Исходный период / Период прогноза; «Для проверки достижения
  цели укажите показатель, целевое значение. Открыть цель».
- **Исходные показатели**: Бюджет на период, ₽; Желаемый CPL, ₽; «Нет
  сопоставимых измерений за точный период.»; «Кампании в реестре оценки: N»;
  links Паспорт проекта · Кампании · Календарь. For a product, the registry
  count opens the same list that it counts. A campaign directly assigned to the
  product is listed under that assignment; other campaigns can appear through
  Gate 4's confirmed page detail for an enabled placement. The page evidence is
  checked inside the baseline window when it is set, and against the active
  confirmation when no window is set. Campaigns appear once by registry ID. The
  list carries no campaign spend.
- **Прогноз Aladdin**: Целевой показатель, «Вероятность достижения цели» («Нет
  достаточной выборки сопоставимых периодов для этой цели.»). **Рекомендации
  Aladdin**: a list (e.g. «Задать период прогноза», «Уточнить бизнес-цель»),
  each with Проверить / Открыть источник / Подтвердить, an instruction and
  «После сохранения Gate 5 повторно проверит расчёт.»; «Сброс подтверждений»;
  «Подтверждение рекомендации не означает её выполнение.» **После корректировок
  · совместная модель** (Изменение per metric; «Численный эффект появится при
  подтверждённом изменении бюджета и измеренной эффективности.»).
- **Маркетинговая воронка 5A**, per stage: status; «Текущий прогноз» — checklist
  of upstream sources with status and «Источник» link: A1 Aware: Цель бренда, ЦА
  компании, SMM-стратегия компании, Каналы · A2 Appeal: Позиционирование бренда,
  Оффер и CTA, Обязательные страницы сайта · A3 Ask: Сравнение проектов ·
  Компания, Блок доверия на сайте, Фундамент ключевых слов · A4 Act: Яндекс
  Метрика · Компания, Юридические страницы · A5 Advocate: confirmed tools («Нет
  подтверждённых инструментов.»). «Показатели»: A1 Показы, Расходы · A2 Клики,
  CPC, CTR · A3 Заявки, Клик → заявка, CPL · A4 Продажи, CPA, Выручка, Прибыль ·
  A5 Реферальные продажи, Повторные покупки — each with its «what data is
  needed» text (e.g. «Для CPC и CTR нужны расходы, показы и клики из одного
  рекламного отчёта. Знаменатель должен быть больше нуля.»). Then «Рекомендации
  Aladdin» and «После корректировок» per stage. Company checklist and rail in
  detail: «Маркетинговая воронка 5A · Компания» below.
- **Цикл обучения** («Выберите продукт: цикл обучения ведётся по продукту.»),
  **Прогноз и факт** («Нет сохранённых прогнозов.»), **Источники** («BlackRock ·
  Aladdin Risk · Яндекс · Прогноз бюджета»).
- Product: Узнал (Aware) / Понравился (Appeal) / Изучает (Ask) / Покупает (Act)
  / Рекомендует (Advocate) / Прогноз · Продукт/Услуга.
- Inventory: [04-live-inventory.md](04-live-inventory.md).

### Цель и период · Исходные показатели (live 2.3.526)

Legacy `gate8-workbench.js` `gsfV14Command` / `gsfV14Period` / `g8StrictGoalV3`.
The page opens with a selector «Объект анализа» (Компания / products by
category); the company view is described here. Rewrite:
`crates/domain/src/forecasting.rs`, `GET /api/projects/{id}/forecast/company`,
`PUT …/forecast/company/period`, `apps/web/src/features/forecasting`.

**Forecast period** (its own setting per scope, legacy
`gate8Forecast.companyForecast.forecastPeriodV14 = {change, duration, custom}`;
not the passport's period):

- Controls: «Дата изменений» (date), «Длительность» buttons «7 дн.» / «14 дн.» /
  «28 дн.» / «Своя» (group «Продолжительность»), «Дней» (number 1–550, step 1;
  read-only unless «Своя», then shows the typed days, otherwise the chosen
  length). **No default**: nothing is pressed and «Дней» is empty until the user
  picks a duration. Each change saves only its own value; switching to «Своя»
  keeps the days typed earlier.
- n = the chosen length, or the «Своя» number (a whole number 1–550). Исходный
  период = the n days ending the day before the change; Период прогноза = the n
  days starting the day after (always the automatic windows, no manual starts).
  Same maths and messages as the passport (01 «Project passport · Показатели
  проекта», `passport_metrics::plan`): no/invalid duration → «Укажите целое
  число дней от 1 до 550.»; no date → «Укажите фактическую дату внесения
  изменений.»; status «Не настроено» / «Ожидается начало оценки» /
  «Предварительные» / «Ожидается статистика» (no «Нет подключённых источников»
  here).
- Shown: «Период» + status; «Исходный период» / «Период прогноза» as «DD.MM.YYYY
  – DD.MM.YYYY» or «Не определено»; when set, a bar «Прошедшие полные дни» and
  «X из N дней завершено», otherwise the reason.

**Goal** («Цель»): the primary active company goal of Gate 0. The forecast reads
the saved «Основной показатель». Until the user chooses one, the forecast shows
«Основной показатель не выбран» with a link to the field and withholds
metric-dependent results.

- **Confirmed** (valid) = a metric and a target value → header «Данные GURU»,
  else «Цель не подтверждена».
- **Current** = valid, the period is set, the deadline is the last day of the
  forecast period and not before today.
- «Цель»: a disabled select showing the metric (Заявки, Продажи, Выручка,
  Прибыль, CPL, CPA, ROI) or «Не определена». «Целевой показатель»: read-only,
  the target only while current, placeholder «Укажите значение и срок в
  бизнес-цели».
- Line under the period: valid → «Сохранённая цель: <target with unit> · срок
  <DD.MM.YYYY | Не определено>.» + «Сверьте срок с выбранным периодом.» when not
  current; not valid → «Для проверки достижения цели укажите <показатель,
  целевое значение, срок до <end of forecast period> — the missing ones; the
  deadline only when the period is set>.» Then the link «Открыть цель» (Gate 0
  «Цель проекта и ограничения»). Units: ₽ for CPL/CPA/Выручка/Прибыль, % for
  ROI; numbers ru-RU with up to 2 decimals.

**Исходные показатели**:

- **Подтверждённые исходные показатели · Gate 4:** the command panel reads saved
  page results for the exact completed baseline period. Company pages and
  product pages remain separate. Gate 5 uses the selected approved plan, or the
  only approved plan for the forecast period when its page and campaign link are
  confirmed. It reads the matching campaign account, page and placement with
  comparable report coverage, currency, VAT and time zone. Qualified leads and
  paid orders come from the same confirmed business cohort and report. Direct or
  Metrika goal hits keep their own measurement definition. With 2,000 ₽ and four
  verified qualified leads, the baseline CPL is 500 ₽. If the campaign scope
  needs confirmation, the panel links to the existing campaign plans. The panel
  and model read the same baseline. Learning entries and saved forecast
  snapshots retain their original values.

- «Бюджет на период, ₽» (read-only, placeholder «Нужен бюджет на период
  прогноза»): the sum of every product's approved budget for the exact forecast
  period (a signed campaign plan, or the product goal's budget whose
  start/deadline match the period); empty when the period is not set, there are
  no products, or any product has none.
- «Желаемый CPL, ₽» (read-only, placeholder «Укажите допустимую стоимость заявки
  в цели»): the goal's «Допустимая стоимость результата» when the metric is
  Заявки.
- Evidence lines: measured passport facts for exactly the baseline / forecast
  period (none → «Нет сопоставимых измерений за точный период.»); «Кампании в
  реестре оценки: N» (Evaluation's campaign registry); while the period is set
  «Календарь: запланировано N, выполнено M.» (calendar events of the forecast
  period, planned/working vs done); links «Паспорт проекта» · «Кампании» (Gate 3
  campaigns) · «Календарь».
- **Rewrite status:** the calendar counts are real (03 «Маркетинговый календарь
  событий», «Gate 5 counts»). Campaign counts use the Gate 4 registry for the
  selected scope. The company shows the project-wide registry; each product
  shows its own campaigns plus counts of its saved fixed and draft Search
  groups. Multiple reports for the same registered campaign count once. Counts
  come from successful reads. The passport data sources still show «Нет
  сопоставимых измерений за точный период.»; the budget is the sum of the
  products' goal budgets (see «Прогноз · Продукт/Услуга»). The «Объект анализа»
  selector and the product view: «Прогноз · Продукт/Услуга» below.

### Маркетинговая воронка 5A · Компания (live 2.3.526)

Legacy `gate3-readonly-5a.js` (`companyStages`, `stageModels`, exposed as
`guruStrategyScopeAssessment`) read by `gate8-workbench.js` (`gsfV14Evidence`,
`gsfV14Stages`). Rewrite: `crates/domain/src/forecasting_funnel.rs`,
`GET /api/projects/{id}/forecast/company/funnel`,
`apps/web/src/features/forecasting/company-funnel.tsx` (after «Цель и период» /
«Исходные показатели»).

Heading «Маркетинговая воронка 5A», note «Подтверждение рекомендации не означает
её выполнение.» Five stages: «A1 Aware · Осведомлённость», «A2 Appeal ·
Привлекательность», «A3 Ask · Изучение», «A4 Act · Действие», «A5 Advocate ·
Рекомендации»; each a status pill «Готовность подтверждена» (complete) /
«Требует проверки».

**«Текущий прогноз»** — the checklist; per item its label, «Готовность
подтверждена» / «Требует проверки», a detail and the link «Источник». An item is
ready only when its source is «Готово» (`ready`); the status comes from the
source block's own rule, never a copy:

| Stage | Item                          | Source and rule                                                                                                                                                                  | Gap text                                        | Link                                             |
| ----- | ----------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------- | ------------------------------------------------ |
| A1    | Цель бренда                   | Gate 0 «Цель бренда» block status                                                                                                                                                | Не задана цель бренда                           | Gate 0 block                                     |
| A1    | ЦА компании                   | Gate 0 «Сегментация» block status                                                                                                                                                | Не завершена сегментация компании               | Gate 0 block                                     |
| A1    | SMM-стратегия компании        | Gate 3; legacy hard-codes «not ready»                                                                                                                                            | У блока нет статуса «Готово»                    | Gate 3                                           |
| A1    | Каналы                        | Gate 3 company channels; legacy hard-codes «not ready»                                                                                                                           | У блока нет общего статуса «Готово»             | Gate 3 5A tools                                  |
| A2    | Позиционирование бренда       | Gate 0 «Позиционирование» block status                                                                                                                                           | Не завершено позиционирование бренда            | Gate 0 block                                     |
| A2    | Оффер и CTA                   | Gate 0 «Оффер» block status                                                                                                                                                      | Не завершены оффер и CTA                        | Gate 0 block                                     |
| A2    | Обязательные страницы сайта   | «Платформа» rows Главная / Страница продукта / Контакты all «Работает»                                                                                                           | Не все обязательные страницы готовы             | Gate 0 «Текущее состояние маркетинговой системы» |
| A3    | Фундамент ключевых слов       | Gate 0 block status                                                                                                                                                              | Не подтверждены ключевые слова                  | Gate 0 block                                     |
| A3    | Сравнение проектов · Компания | Gate 1 «Сравнение проектов · Компания» status                                                                                                                                    | Сравнение проектов не готово                    | Gate 1 block                                     |
| A3    | Блок доверия на сайте         | «Платформа» row «Блоки доверия (отзывы, гарантии, сертификаты)» «Работает»                                                                                                       | Блок доверия не готов                           | Gate 0 marketing system                          |
| A4    | Яндекс Метрика · Компания     | Gate 2 service (legacy: its 4 cards counter / goals / internal filter / robots all ready)                                                                                        | Не все проверки Метрики готовы                  | Gate 2 service                                   |
| A4    | Юридические страницы          | Gate 0 legal rules ready (`platform::legal_ready`, legacy `deriveLegalPages().ready`): every required URL filled, no blocking «Нужно уточнить», every blocking question answered | Не все обязательные юридические страницы готовы | Gate 0 marketing system                          |
| A5    | — (confirmed tools)           | none in the company scope                                                                                                                                                        | «Нет подтверждённых инструментов.»              | —                                                |

- Order inside a stage: open items first, then ready ones (each in the table
  order) — so a ready «Фундамент ключевых слов» moves below «Сравнение проектов»
  and «Блок доверия», as on live.
- Stage complete = at least one item and all ready (A5 never is).
- Detail: the item's fact if it has one, else the gap text while open, else its
  origin («Gate 0 · Цель бренда», «Gate 0 · ЦА компании», «Gate 3 ·
  SMM-стратегия компании», «Gate 3 · Каналы компании», «Gate 0 ·
  Позиционирование бренда», «Gate 0 · Оффер и CTA», «Gate 0 · Платформа», «Gate
  1 · Сравнение проектов», «Gate 0 · Фундамент ключевых слов», «Gate 2 · Яндекс
  Метрика · Компания»).
- Facts (legacy `g4MessageCompanyFacts`, shown «<certainty> · <values joined by
  « · »>», certainty «Гипотеза» / «Противоречие» / «Подтверждённый источник»):
  Цель бренда = the brand text (Гипотеза); ЦА компании = the segment of the
  first offer, else the first active segment (primary first) — «Противоречие»
  when that offer names a segment that is no longer active, else Гипотеза; Оффер
  и CTA = the first offer's text, same certainty; Фундамент ключевых слов = the
  first 4 confirmed phrases (trimmed, case-insensitive repeats dropped),
  «Подтверждённый источник» (live: «Подтверждённый источник · купить пиццу ·
  доставка пиццы»). Legacy also «confirms» a segment with `confirmation_status`
  and an offer whose last saved version equals its text; the rewrite has
  neither, so they stay Гипотеза.
- The sidebar's Gate 5 company steps are these stages: complete → «Готово», else
  «В работе» (legacy `now-guide.js`), then «Прогноз».

**«Показатели»** per stage (the rail beside the checklist): A1 Показы, Расходы ·
A2 Клики, CPC, CTR · A3 Заявки, Клик → заявка, CPL · A4 Продажи, CPA, Выручка,
Прибыль · A5 Реферальные продажи, Повторные покупки; each «Недостаточно данных»
until measured, then the need text and «Открыть источник»:

- A1 «Нужны показы и расходы за весь период для этого объекта.» → Паспорт
  проекта;
- A2 «Для CPC и CTR нужны расходы, показы и клики из одного рекламного отчёта.
  Знаменатель должен быть больше нуля.» → Паспорт проекта;
- A3 «Для CPL и конверсии нужны расход, клики и подтверждённые заявки из одной
  кампании за совпадающие даты.» → Gate 4 import;
- A4 «Для расчёта продаж и выручки свяжите оплаченные заказы и выручку с
  кампанией за тот же период. Для прибыли нужна маржа.» → Gate 4 import;
- A5 «Выделите в учёте повторные заказы и продажи по рекомендации, укажите
  продукт и даты.» → Gate 3 company 5A stage.

**Rewrite status / gaps:**

- The «Платформа» pages have no row status in the rewrite (live 2.3.526 only
  edits URLs there), so «Обязательные страницы сайта» and «Блок доверия на
  сайте» always read «Требует проверки» — as on the live test project.
- «SMM-стратегия компании» (Gate 3) is not ported; the item is always open, as
  live hard-codes it.
- «Яндекс Метрика · Компания» reads the one Gate 2 service status (the rewrite
  has one unit, legacy 4 cards); ready only when «Готово».
- «Сравнение проектов · Компания» is always listed (legacy lists it while
  `projectComparison` exists, which it does once Gate 1 was opened).
- A5 legacy also lists saved answers of its old Gate 3 5A archive (`gate3_5a`:
  «Прежний ответ», fields, tool statuses) as «Сохранённая запись»; that legacy
  data is not migrated, so A5 is empty.
- Metrics: no measurement source (Evaluation snapshots, passport API rows) is
  ported, so every metric is «Недостаточно данных».
- The stage's «Рекомендации Aladdin» and «После корректировок · Изменение»:
  «Прогноз и рекомендации Aladdin · Компания» below. The product scope («Объект
  анализа»), «Цикл обучения», «Прогноз и факт» and «Источники»: the sections
  after it.

### Прогноз и рекомендации Aladdin · Компания (live 2.3.526)

Legacy `gate8-workbench.js` `gsfV14Command` (`total`), `gsfV14Guidance`,
`gsfV14ContentDecisions`, `gsfV14Decisions`, `gsfV14Stages`, `gsfV14Signature`,
the `data-gsf-confirm` / `data-gsf-reset` handler. **Aladdin is a rule set, not
an AI call** (the name is only a label; «Источники» credits «BlackRock · Aladdin
Risk»): nothing here was dropped as AI. Rewrite:
`crates/domain/src/forecasting_aladdin.rs`,
`GET /api/projects/{id}/forecast/company/aladdin`, `POST …/aladdin/confirm`,
`POST …/aladdin/reset`, `apps/web/src/features/forecasting/company-aladdin.tsx`
(inside the command panel after «Исходные показатели», and under every 5A
stage).

**Прогноз Aladdin** (and the same block «После корректировок · совместная
модель» inside «Рекомендации Aladdin»): a status pill, the KPI (label = the goal
metric — Заявки / Продажи / Выручка / Прибыль / CPL / CPA / ROI — else «Целевой
показатель»), «Вероятность достижения цели», a note and a link.

- Value: the measured or pace-estimated goal metric of the forecast period;
  status «Фактический результат» (past) / «Оценка при сохранении темпа» / «Цель
  не подтверждена на этот период» / «Цель достижима по расчёту» / «Ниже цели»,
  else «Недостаточно данных». Probability (`gsfV14Probability`, product scope
  only): goal current, Заявки or Продажи, the period not started, ≥ 3
  non-overlapping comparable periods of the same length and spend = budget → «N
  %» + «Эмпирическая доля по N периодам с тем же бюджетом.», else «Не
  определена» + «Нет достаточной выборки сопоставимых периодов для этой цели.».
- Note when there is no value: `[missing, next.basis].join(" ")` then the link
  «<next.name>» to where `next` is fixed; `next` = the first guidance item.
  `missing`: no period → the period message (so live shows «Укажите целое число
  дней от 1 до 550. Укажите целое число дней от 1 до 550.» — the period reason
  twice, once as `missing` and once as the basis of «Задать период прогноза»); a
  period and products → «<first product>: <reason>» with reason «Нет полного
  сопоставимого факта за завершённую часть периода» (a forecast day has passed)
  / «Нет утверждённого бюджета на точный период» / «Нет полного сопоставимого
  исходного периода»; a period and no products → «Не хватает подтверждённого
  измерения выбранного показателя.».
- «После корректировок · совместная модель»: the adjusted value needs a
  confirmed budget change and measured effect; without it «Недостаточно данных»,
  «Не определена», note «Численный эффект появится при подтверждённом изменении
  бюджета и измеренной эффективности.» + the `next` link. The model and its
  rules: «После корректировок · совместная модель (live 2.3.526)» below.

**Рекомендации Aladdin** (command panel): heading, «Сброс подтверждений» (always
enabled), a line linking the first four recommendations (stage order, «Оставить»
excluded) joined « · », then the «После корректировок» block above. Each
recommendation also shows under its 5A stage («Рекомендации Aladdin»): name +
type pill («Проверить» / «Изменить» / «Оставить»), the action, the basis, the
effect, «Открыть источник» and «Подтвердить». A stage without items:
«Недостаточно данных для рекомендации.». Beside them the rail «После
корректировок» / «Изменение»: every stage metric «Недостаточно данных» and «—»
(change = after − before when both are measured, «Без изменений», «п. п.» for
%), «Для оценки изменения нужен измеренный эффект корректировки.» + «Открыть
источник» (the stage's measurement source, as the «Показатели» rail).

Company recommendations, in this order (all «Проверить», stage A1 Aware; effect
«После сохранения Gate 5 повторно проверит расчёт.» for the guidance):

| Id / name                                                         | When                                                                                                                                              | Action · basis                                                                                                                                                                                                                                                                                                                                                        | Link                     |
| ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------ |
| `set-period` «Задать период прогноза»                             | no forecast period                                                                                                                                | «Укажите дату изменений и выберите длительность в блоке «Цель и период».» · the period message                                                                                                                                                                                                                                                                        | «Цель и период»          |
| `set-goal` «Уточнить бизнес-цель»                                 | the goal is not confirmed, or the period is set, the goal is not current and the period has not ended                                             | «В Gate 0 откройте цель для «компании». Выберите показатель, укажите целевое значение и срок[ <last forecast day>]. Сохраните цель.» · «Для проверки достижения цели укажите <показатель, целевое значение, срок до …> \| даты выбранного периода.»                                                                                                                   | Gate 0 goal              |
| `load-measurements` «Проверить измерения Паспорта»                | the period is set and no measurement or pace estimate exists                                                                                      | «В Паспорте откройте «Период оценки» для компании. Выберите N дн., укажите дату изменений <date> и сверьте даты и полноту показателей подключённых источников.» · «Для расчёта нужны показы и клики Директа либо визиты Метрики за <baseline>[. Для прошедших дней также нужен факт за <forecast start – start + elapsed − 1>][. Последний полный срез Паспорта: …].» | Паспорт проекта          |
| `measure-outcome` «Связать факт с целью»                          | the period is set and the goal metric (any goal metric) is unmeasured                                                                             | «В разделе оценки выберите кампанию для «компании». Сверьте <расход, клики и подтверждённые заявки (Заявки, CPL) \| расход и оплаченные заказы, для выручки — суммы оплат, для прибыли — также маржу> за <baseline> и загрузите отчёт для той же кампании и периода.» · «Для показателя «<metric>» нужна единая серия по этой области оценки.»                        | Gate 4 import            |
| `source-publication-["article","<id>"]` «Уточнить дату материала» | the first «Блог · Компания» article (creation order) with a title and no valid «Дата публикации» (legacy checks an undated SMM publication first) | «Сверьте дату с фактическим размещением. Для запланированного материала задайте дату плана и проверьте ссылку после выхода.» · «У материала «<title: trimmed, first line, ≤ 150 chars>» отсутствует дата публикации.»; effect «Сопоставьте дату публикации и переходы на посадочную за выбранный период.»                                                             | Gate 3 «Блог · Компания» |

Legacy rules that need sources the rewrite lacks (they never fire): «Изменить»
«CPA/CPL выше предела» (measured cost over the goal's allowed cost), «Бюджет
периода» (product budget correction), «Повторные покупки и рекомендации»
(measured sales), «Сверить охват отчёта поисковых запросов» (Evaluation query
reports), «Проверить полноту поисковой статистики» (partial Webmaster rows),
«Проверить сопоставимость цен конкурентов» / «Отделить конкурента в выдаче от
прямого аналога» (Gate 1 competitor research fields), «Сверить версию рекламного
сообщения» (message staleness), the undated SMM publication; the product-only
ones (foundations, search / network groups, landing, conversion, sales,
economics, message, budget) belong to the product scope.

**Подтвердить / Сброс подтверждений:** «Подтвердить» is enabled only while the
forecast period is set and the item is not confirmed; it then reads
«Подтверждено ✓» (`aria-pressed`). A confirmation stores the signature, the
recommendation id, the decision and the forecast period (legacy also appends a
forecast snapshot to the history when the outcome is measured — feeds «Прогноз и
факт», not ported). The signature binds it to the scope, the goal (metric,
target, deadline), the period and the recommendation's content, so any change
shows it unconfirmed again (going back restores it). Confirming twice changes
nothing. «Сброс подтверждений» withdraws every active confirmation of the scope
(kept with `withdrawn_at`). «Подтверждение рекомендации не означает её
выполнение.»

**Rewrite status:** no measurement source (Evaluation snapshots, passport rows,
pace estimates) is ported, so the value is always «Недостаточно данных», the
probability «Не определена», the after model empty, and the product reason is
«Нет полного сопоставимого факта…», «Нет утверждённого бюджета на точный период»
(no product budget for the period, «Прогноз · Продукт/Услуга») or «Нет полного
сопоставимого исходного периода». Live «test» (no period, no goal) matches:
«Задать период прогноза · Уточнить бизнес-цель», «Подтвердить» disabled.

### После корректировок · совместная модель (live 2.3.526)

Legacy `gate8-workbench.js` `gsfV14Product` (`correction`), `g8ComputeV3`,
`gsfV14Decisions` (the reset of `model.after`), `gsfV14Command` `total(true)`,
`gsfV14Stages` `rail(…, true)`, `gsfV14Delta`. Rewrite:
`crates/domain/src/forecasting_adjusted.rs`, the `after` field of
`GET /api/projects/{id}/forecast/company/aladdin` and
`…/products/{product_id}/aladdin` (schemas `AdjustedForecast`, `AdjustedStage`,
`AdjustedRow`, `AdjustedChange`, `AdjustedStatus`, `AdjustedUnit`),
`apps/web/src/features/forecasting/company-aladdin.tsx` (`AfterBody`,
`StageAladdin`), `adjusted-format.ts`. Live «test» (2026-12-06, no period, no
goal): the block shows «Недостаточно данных» · Целевой показатель «Недостаточно
данных» · «Вероятность достижения цели» «Не определена» / «Нет достаточной
выборки сопоставимых периодов для этой цели.» · «Численный эффект появится при
подтверждённом изменении бюджета и измеренной эффективности.» + «Задать период
прогноза»; every stage rail «После корректировок» / «Изменение» lists the stage
metrics «Недостаточно данных» / «—» and «Для оценки изменения нужен измеренный
эффект корректировки.» + «Открыть источник».

- **Scope.** The joint model is the forecast after a supported correction. The
  only supported correction is the **budget ceiling of one product**; the
  company has no correction of its own (legacy reads `after` only for a
  product), so the company block is always empty. Any open «Изменить»
  recommendation other than «Бюджет периода» empties the model (a diagnostic is
  not an implemented intervention).
- **Budget correction rule** (`budget_correction`): the forecast period has not
  ended, the product forecast has no reason it cannot be computed (comparable
  baseline measured, completed days measured, approved budget, one campaign),
  the product goal is set for exactly the forecast period (`goalBudget`), its
  budget is below the plan budget, and, once days have passed, the measured
  spend is still ≤ the goal budget. The adjusted budget is then the goal budget.
- **Projection** (`project`, legacy `g8ComputeV3` before the period end) at
  budget B: future spend = B (inside the period: max(0, B − measured spend);
  unknown if days are measured but spend is not); clicks = future ÷ CPC; leads =
  future ÷ CPL, else clicks × click→lead; sales = future ÷ CPA, else leads ×
  lead→sale, else clicks × click→sale; revenue = sales × average check; a zero
  future spend gives zero volumes; measured completed days are added (an
  unmeasured one leaves the total unknown); spend = future + measured; CPL =
  spend ÷ leads, CPA = spend ÷ sales (denominator > 0); profit = revenue ×
  margin % − spend; ROI = profit ÷ spend × 100. Rails: impressions = clicks ÷
  baseline CTR × 100 while no day is measured; CTR = clicks ÷ impressions × 100;
  CPC = spend ÷ clicks; click→lead = leads ÷ clicks × 100.
- **View** (`view`): value = the goal metric of the joint model; status
  «Недостаточно данных» (no value) / «Фактический результат» (period ended) /
  «Цель не подтверждена на этот период» / «Цель достижима по расчёту» (CPL / CPA
  ≤ target, others ≥) / «Ниже цели» (problem pill). Note: with a value, the
  change of the goal metric; without, «Численный эффект…» + the first guidance
  link. Probability: legacy samples comparable periods at the corrected budget
  (product only); no evidence is ported, so «Не определена». Rails: per stage
  metric the value and «Изменение» = after − before («—» if either is
  unmeasured, «Без изменений» if |Δ| < 1e-8, signed, «п. п.» for %); the «Для
  оценки изменения…» note shows while any metric is unmeasured. Referral and
  repeat sales have no model.
- **Confirmations.** «Подтвердить» and «Сброс подтверждений» do not recalculate
  the model (legacy only stores the confirmation and, with a measured outcome, a
  «Прогноз и факт» snapshot); the model follows the goal budget, the plan budget
  and the measurements.
- **Rewrite status:** no measurement source and no signed Gate 3 plan budget are
  ported, so the product correction never applies and both scopes show the live
  empty state.

### Источник периода и темп выполнения цели

Gate 5 can reuse a dated Gate 0 product goal or a signed Gate 3 campaign plan
for the exact page and placement. An explicitly configured manual period takes
precedence. Several approved versions require a selection for campaign-level
calculations. A period read from a goal or plan has no comparison window until a
change date is supplied. The company budget roll-up continues to use the
existing formula for an unscoped company forecast.

A weekly goal retains its saved version and minimum for each seven-day interval.
Each interval uses only completed days with confirmed outcomes for the selected
campaign. For a minimum of 10 and 4 qualified leads after 4 completed days, the
remaining 6 leads over 3 days require 2 per day. The observed pace is 1 per day.
An open interval remains in progress even while below the minimum. If the goal
period has no suitable approved campaign plan, Gate 5 explains the missing plan
and links to that scope's campaign plans in Gate 3.

The selected plan's remaining budget equals its signed limit minus measured
spend for the same scope, complete dates, currency, VAT and reporting basis. A
negative balance remains visible. Pacing against the remaining minimum applies
to a single interval or the final weekly interval after all earlier minima are
confirmed. With 900 ₽ for 6 remaining results, the available budget per result
is 150 ₽. At a confirmed cost of 200 ₽ per result, the projected shortfall is
300 ₽. The economic limit continues to come from the saved goal or business
economics. A whole-plan budget is kept intact across weekly intervals.

### Прогноз · Продукт/Услуга (live 2.3.526)

Legacy `gate8-workbench.js` with a product scope (`gsfV14Model` /
`gsfV14Command` / `gsfV14Guidance` / `gsfV14ContentDecisions`),
`gate3-readonly-5a.js` `productStages`, `gate5-optimization.js`
`g8ProductGoalV4` (`g5DirectGoalSnapshot`). Rewrite:
`crates/domain/src/forecasting.rs` (`product_goal`, `product_budget`),
`forecasting_product.rs`, `forecasting_aladdin.rs` (`product_recommendations`,
`product_missing`),
`GET|PUT /api/projects/{id}/forecast/products/{product_id}[/period|/funnel|/aladdin[/confirm|/reset]]`
(the company response shapes), `apps/web/src/features/forecasting` (`scope.ts`,
the scope-aware panels).

- **«Объект анализа»** (toolbar select): «Компания», then one optgroup per
  category with its products («Без категории» last; a product is listed under
  its primary category). Choosing a product also writes the shared product
  selection, so «Источник» opens that product's blocks in the other gates. The
  rewrite opens on «Компания» each time (legacy keeps the last view in the
  browser).
- **Цель и период** as the company's, with the product's own period (scope
  `product:<id>`) and goal: Gate 0 «Бизнес-цель · Продукт/Услуга» counts as a
  goal only while its plan is valid (a draft is no goal); the target is the plan
  total, the deadline the plan's last day, «Желаемый CPL» the goal's allowed
  cost. «Открыть цель» → Gate 0 «Бизнес-цель · Продукт/Услуга».
- **Исходные показатели**: «Бюджет на период, ₽» = the goal's budget when the
  goal is current and its start is the first forecast day (legacy also takes a
  signed Gate 3 campaign plan — not ported). The company budget is the sum of
  its products' budgets while the company period is set (`company_budget`; a
  product without one leaves it empty). Evidence line «Кампании в реестре
  оценки: N · группы Поиска: закреплено F, в черновике D» counts the selected
  product’s Gate 4 registry entries and its stored Gate 3 Search groups by
  status. Links Паспорт проекта · Кампании · Календарь, with the period set also
  CPC (Gate 3) and Юнит-экономика (Gate 1). The calendar counts are the
  company's (legacy adds the product's own quarterly cards).
- **Маркетинговая воронка 5A**, titles «Узнал (Aware) · Продукт/Услуга» …
  «Рекомендует (Advocate) · Продукт/Услуга», checklist (open items first, a
  ready item shows its fact or origin):

| Stage | Item                                                          | Ready when                                                    | Gap                                                                                         |
| ----- | ------------------------------------------------------------- | ------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| A1    | Сегмент ЦА · JTBD                                             | the product's «Продукт, сегмент и задача клиента» is «Готово» | «Не завершён блок сегмента ЦА» · «Не завершён блок JTBD»                                    |
| A1    | Каналы привлечения · Медийная реклама · SMM и посевы          | Gate 3 product campaigns (not ported: always open)            | «Нет готовых каналов привлечения» · «Медийная реклама не готова» · «SMM и посевы не готовы» |
| A2    | Позиционирование · УТП · Оффер и CTA                          | as Сегмент ЦА                                                 | «Не завершено позиционирование» · «Не завершено УТП» · «Не завершены оффер и CTA»           |
| A2    | Мини-версия поисковой выдачи                                  | Gate 1 «Сравнение проектов · Продукт/Услуга» is «Готово»      | «Сравнение с конкурентами не готово»                                                        |
| A3    | Сравнение с конкурентами                                      | as above                                                      | same                                                                                        |
| A3    | Спрос / ключевые слова                                        | never (legacy: always «в работе»)                             | «У продуктового блока спроса нет статуса «Готово»»                                          |
| A4    | Посадочная страница                                           | Gate 2 «Посадочная товара» is «Готово» or «Не требуется»      | «Посадочная страница или маршрут трафика не готовы»                                         |
| A4    | Доставка и оплата (only with a Gate 1 «Карточка товара» page) | its «Доставка» section is «Реализовано»                       | «Доставка и оплата не готовы»                                                               |
| A4    | Яндекс Метрика · Продукт                                      | Gate 2 «Яндекс Метрика · Продукт/Услуга» is «Готово»          | «Не все проверки Метрики готовы»                                                            |
| A4    | Кампании продукта                                             | Gate 3 product campaigns (not ported: always open)            | «Не все кампании продукта готовы»                                                           |
| A5    | —                                                             | —                                                             | «Нет подтверждённых инструментов.»                                                          |

Facts: Сегмент ЦА = the first company segment the product uses (primary first),
JTBD = its first sentence, Позиционирование / УТП = the product's own unified
wording, Оффер = its first product offer. Rails: A1–A2 → Паспорт проекта, A3–A4
→ Gate 4, A5 → Gate 3. Not ported: legacy reads the Gate 1 demand observations
as the A3 fact and names the first Метрика card's gap («Не задана главная
конверсия» …); the sidebar's product Gate 5 steps stay the «Product 5A journey»
below.

- **Рекомендации Aladdin**: the guidance, then «Указать бюджет периода»
  (`set-budget`, after «Уточнить бизнес-цель», while the period is set, has not
  ended and the product has no budget for it: «В бизнес-цели продукта задайте
  начало и срок <period>. Введите согласованную сумму в поле «Допустимый бюджет,
  ₽» и сохраните цель.» · «Для бюджетного прогноза продукта нет подтверждённой
  суммы на этот период.»), then per stage «Уточнить …» for every open Gate 0
  item without a value (`source-foundation-["<field>",""]`): «Уточнить сегмент
  аудитории» / «задачу покупателя» / «позиционирование» / «отличие продукта» /
  «оффер и действие покупателя» — «Откройте поле «<item>» выбранного продукта.
  Внесите <what> и укажите подтверждение из исследования покупателей или
  спроса.» · basis = the item's gap · «Сверьте формулировку с запросами и
  откликом на тот же оффер.», then «Уточнить дату материала» for the product's
  linked articles. Texts name the product («для «Маргарита»»). The note's first
  sentence is the product's own reason without its name. Confirmations are
  stored per product scope. Product rules that need unported sources never fire
  (search / network groups, landing, conversion, sales, economics, message,
  campaign budget).
- Live «Маргарита» (no period, no goal) matches: «Задать период прогноза ·
  Уточнить бизнес-цель · Уточнить сегмент аудитории · Уточнить задачу
  покупателя» on the command line, A2 «Уточнить позиционирование · Уточнить
  отличие продукта · Уточнить оффер и действие покупателя», A3–A5 «Недостаточно
  данных для рекомендации.»

### Фиксация до запуска · Кампания

The existing Gate 5 learning cycle can freeze a forecast for the exact company
page or product, approved campaign plan, Direct campaign and placement. If the
plan has several eligible campaigns, the user confirms one. The candidate uses
the existing projection with the approved budget and measured efficiency of the
same confirmed page, campaign and placement. The source period comes from the
configured completed comparison window, or from the most recent complete
equal-duration report preceding the plan. Forecasts require compatible currency,
VAT, time zone and report coverage. Newly approved company budgets can confirm
that basis in the Gate 3 form.

An immutable record retains the approved version, source report, metrics and
units, goal version and capture time. The server checks the plan and the
candidate revision and accepts the initial capture before the first day.
Reopening or retrying returns the saved record. Gate 6 can read the original
scope and assumptions after subsequent edits. A legacy product forecast without
channel attribution remains in the existing product learning cycle.

### Цикл обучения · Продукт/Услуга (live 2.3.526)

Legacy `gate8-workbench.js` `GURU-LEARNING-LOOP-V1` (`GllMath`, `gllAladdin`,
`gllBuildLock`, `gllDiagnose`, `gllUpdate`, `gllDecision`, `gllKnowledge`,
`gllSection`, `gllLockView`). Rewrite:
`crates/domain/src/forecasting_learning.rs` (the statistics are `f64`: Beta
posteriors and normal quantiles have no exact decimal form),
`crates/db/src/forecast_learning.rs`, migration
`20270128000000_forecast_learning_loop.sql`,
`GET /api/projects/{id}/forecast/products/{product_id}/learning`,
`POST …/learning/lock`, `POST …/learning/{lock_id}/journal`,
`POST …/learning/{lock_id}/close`,
`apps/web/src/features/forecasting/learning-loop.tsx`. The company view shows
«Выберите продукт: цикл обучения ведётся по продукту.»

- Method line: «Прогноз фиксируется до запуска по каждому звену и больше не
  редактируется. Разбор, обновление модели и решение считаются после окончания
  периода.»
- **1. Фиксация до запуска** (open while nothing is fixed): «Период: <forecast
  period | Не определено>. Цель: <metric target | Недостаточно данных>. Прогноз
  Aladdin: P10 – P50 – P90 (80%-диапазон)[, расширен калибровкой ×f]. Вес в нише
  «<primary category | Без категории>» / Канал не указан: гипотеза X%, Aladdin
  Y%.» Table Звено | Этап 5A | Моя гипотеза | Прогноз Aladdin over Бюджет (—, ₽)
  · Показы (Узнал, шт.) · CTR (Понравился, %) · Конверсия сайта (клик → заявка)
  (Покупает, %) · Конверсия в продажу (заявка → продажа) (Покупает, %) · Средний
  чек (Покупает, ₽); «Что решили делать»; «Зафиксировать прогноз до запуска»,
  disabled with «Нет цели продукта (показатель и целевое значение).» / «Нет
  точного периода прогноза.» / «Период прогноза уже начался.», else «После
  фиксации прогноз нельзя изменить.» The goal shows the metric's label (legacy
  prints its raw key).
- Typed values: spaces dropped, the first «,» is a decimal point, empty = none,
  not a number ≥ 0 → «Проверьте значение «<link>».»; rates are typed in % and
  stored as shares, over 100 % → «<link>» не может быть больше 100%.»
- Aladdin's column: the product budget for the period (P50 only); CTR and the
  two conversions from the last closed cycle's posterior of the product (Beta(a,
  b) of the update, widened by the niche's calibration); impressions, the
  average check and the derived clicks / leads / sales / revenue need the
  baseline's campaign facts (no Evaluation snapshots are ported) → «Недостаточно
  данных». Channel is always «Канал не указан» (no campaign tool).
- Refusals (422, `field` = code): no goal «Нельзя зафиксировать прогноз без
  цели: укажите показатель и целевое значение в цели продукта.», no period
  «Нельзя зафиксировать прогноз без точного периода.», started «Период прогноза
  уже начался: фиксация возможна только до запуска.», nothing at all
  «Недостаточно данных: нет ни гипотезы, ни прогноза Aladdin ни по одному
  звену.», the same content hash «Такой прогноз уже зафиксирован.»; success
  «Прогноз зафиксирован. Изменить его нельзя.»
- A lock stores the model version, product, niche, channel, calibration,
  weights, goal (metric, target, deadline, allowed cost), forecast and baseline
  periods, the chain, the derived values, «Что решили делать» and the FNV-1a
  hash (UTF-16 code units, 8 hex digits) of {product, period, goal, chain,
  derived, plan}; it is never updated, and the same promise is refused twice. A
  changed body shows «Внимание: содержимое снимка не совпадает с контрольной
  суммой.»
- Each lock: «Прогноз от DD.MM.YYYY · <period> · заявки <range> · цикл закрыт |
  период завершён | ожидает факта»; «Зафиксирован <date time> · <version> ·
  <niche> / <channel>. Что решили делать: …»; table Звено | Этап 5A | Гипотеза |
  Aladdin P10 – P50 – P90 | Факт («После периода» until the period has ended).
- **2. Журнал исполнения**: entries «DD.MM.YYYY: <field> — <value>; …» or
  «Записей нет.»; the form while the cycle is open: Дата записи, Потрачено ₽,
  Дата запуска, Публикаций, Объявления прошли модерацию, Цель Метрики
  срабатывает, Тестовая заявка дошла до CRM (Не проверено / Да / Нет), Показы
  (если нет отчёта Директа), Клики, Заявки, Продажи, Выручка ₽, Отказы %,
  Внешние факторы, Комментарий; «Добавить запись» → «Запись журнала сохранена.»;
  «Проверьте числа в журнале.», «Журнал: заполните хотя бы одно поле.», closed
  «Цикл закрыт: журнал не дополняется.» The facts of a cycle are the last filled
  journal value per field (legacy prefers the Директ report of the campaign —
  not ported).
- **3–5. Разбор, обновление, решение** — before the end: «Разбор, обновление
  модели и решение будут доступны после DD.MM.YYYY.» After it, the steps (each
  «в порядке / найдена причина / не подтверждено / недостаточно данных»): Данные
  (goal not firing / test lead lost / zero leads unconfirmed → measurement miss)
  → Факт (no leads fact or forecast: stop) or Результат (in or above the leads
  range: stop) → Исполнение (moderation failed, spend < 80 % of the budget) →
  Объём (binomial P(≤ k of n at p) ≥ 0.05 → volume miss with the clicks needed:
  one event with 95 % for zero, else ⌈(1.645·√(p(1−p))/(p − k/n))²⌉) → the first
  5A link below its P10 (Показы, CTR, Изучает · bounce has no range, the
  conversions, the average check) → Внешние факторы. «Тип промаха: Измерение |
  Исполнение | Объём | Звено | Внешний фактор | нет промаха | не определён». «4.
  Обновление модели: <link>: было p (вес w), факт k из n → mean (p10 – p90); …
  Попадание в 80%-диапазон: h из t. Ближе к факту: гипотеза — x, Aladdin — y.»
  (prior weight 50, or a + b of the lock's range when smaller; a measurement
  miss updates nothing). «5. Решение»: Остановить when P(cost > allowed) =
  I_{CPC/allowed}(a, b) > 0.9 over a Beta posterior of the target rate (sales:
  site × sale conversion), else Масштабировать / Добрать объём / Чинить звено:
  измерение | исполнение | <stage> / Недостаточно данных.
- «Закрыть цикл и сохранить в базу знаний» (only after the period: «Период
  прогноза ещё не закончился.»; again «Цикл уже закрыт.») stores the review;
  «Цикл закрыт DD.MM.YYYY. Что изменили: …»
- **6. База знаний**: per niche / channel over every closed cycle of the
  project: Циклов, Попадание в 80% («h из t»), Калибровка ×f (coverage < 0.8
  over ≥ 5 cases → f = min(4, 1.2816 / z((1 + cov)/2))), Вес гипотезы / Aladdin
  ((wins + 1)/(total + 2)), CTR / Конверсия сайта / Конверсия в продажу (ratios
  of the summed facts, measurement misses excluded, a missing fact counts as 0),
  Промахи; «Нормы считаются по закрытым циклам этого проекта.» or «Закрытых
  циклов пока нет.»

### Прогноз и факт (live 2.3.526)

Legacy `gsfV14History` lists saved forecasts with their measured outcome: the
snapshot «Подтвердить» appends when the recommendation's outcome is measured,
Gate 6 report forecasts and the Gate 3 approved plan's initial forecast. The
history has no measured value or report forecast and does not yet include
approved product Search plans, so the panel shows «Нет сохранённых прогнозов.»
as live does without data (`ForecastHistory`); no snapshot is stored on
«Подтвердить».

### Источники (live 2.3.526)

Legacy `gsfV14Render` sources: the links «BlackRock · Aladdin Risk»
(blackrock.com/aladdin/platforms/products/aladdin-risk) · «Яндекс · Прогноз
бюджета» (yandex.ru/support/direct/ru/impressions/budget-estimation), then every
link the page shows, once per target (the first label wins), in render order:
the command links, «Открыть цель», the note's recommendation and the command
recommendations, then per stage the checklist «Источник», the rail «Открыть
источник», the stage recommendations and the after-rail; each with its gate
(«Паспорт проекта» for the passport); last line «gate8-evidence-model-v3.2 ·
клиентский путь 5A». Rewrite: `forecastSources` in
`apps/web/src/features/forecasting/targets.ts` (+ test). Differences: the gate
is the rewrite's («Ворота 3» for the calendar, which live labels Gate 7), and
targets are the rewrite's pages, so links that share a page and anchor here
(e.g. «SMM-стратегия компании» and «Кампании», «CPC» and «Кампании») show once.

### Product 5A journey (what the sidebar counts for this gate)

For the selected product, five stages; each stage is a list of cells, a cell is
filled when its value is non-empty text. Stage status: all cells filled → ready;
some → in_progress; none → **problem** (so an empty product shows 50%). Overall:
all ready → ready; any problem → problem; else in_progress.

- **Aware / узнал** («Клиент встречает конкретный продукт в релевантном
  канале.»): Сегмент; JTBD / задача; Каналы привлечения.
- **Appeal / понравился** («Позиционирование и предложение делают продукт
  привлекательным.»): Позиционирование; УТП; Оффер; Карточка продукта.
- **Ask / изучает** («Клиент изучает посадочную, запросы и доказательства
  выбора.»): Посадочная; Запросы и язык клиента; Доверие / доказательства.
- **Act / покупает** («Оффер, CTA и карточка переводят выбор в покупку или
  заявку.»): Оффер; CTA; Цена / действие; Точка конверсии.
- **Advocate / рекомендует** («Результат использования становится основанием для
  повтора и рекомендации.»): Результат клиента; Повтор / LTV; Основания
  рекомендовать.
- Values come from the product's scoped strategy (segments, JTBD, positioning,
  USP, offers + CTA from Gate 0), the Gate 1 product card (summary, trust,
  price), landing (Gate 1 card → Implementation campaign landing → Gate 0
  product landing), queries (Implementation saved search groups → Gate 0/1
  product keywords → Gate 1 analytics), channels (Implementation → Gate 0
  project), repeat/LTV from Gate 1 unit economics. Each cell shows its source
  label and a deep link. «Результат клиента» and «Основания рекомендовать» have
  no active source on the live site («Источник удалён из активной карточки
  продукта») and stay empty.

### Rewrite guidance

Implement **4b + 4c** as a pure, tested domain module (`packages/domain-ts` for
UI, mirrored in Rust `crates/domain` for server-side recalculation). Drop 4a.
Keep the evidence-first rule: no benchmarks, assumptions always labelled, NaN
never 0.

### Confirmed business outcomes for Direct

The Gate 4 business link can also record a workshop's confirmation of a
particular application, order, received payment or refund from Tilda or another
order ledger. Select the Direct account, campaign, placement, confirmed Gate 0
landing, and imported reporting period. A manually verified link is required for
each application. Store only source record IDs, dates, status and amounts.

A record is keyed by source and application ID within the project. Order,
payment and refund IDs identify operations in the business ledger across lead
sources. Qualification is reviewed per application. Duplicate, spam and test are
exclusion reasons. Unreviewed applications are counted separately. Orders
awaiting payment remain linked to the qualified application. Only a recorded
receipt contributes to received money. Payments, cancellations and refunds are
dated independently. Revisions preserve earlier confirmations and prevent stale
edits from replacing current records. Repeating a confirmation leaves the
current revision intact.

Confirmed metrics are per campaign, placement, landing, attribution and period
of application. Later payments and refunds remain in the application cohort.
Advertising spend comes once from the confirmed page detail for that period.
Qualified CPL is this spend divided by the number of unique qualified
applications. Cost per paid order uses the number of orders with a retained
payment and no cancellation. These ratios need a known spend and positive
denominator. Amounts from recorded payments and refunds are shown separately
from the orders count and the Direct goal count.

Net profit equals confirmed receipts minus refunds, advertising spend, verified
order expenses and any additional costs for the period. Enter a confirmed zero
for a cost category that does not apply. Enter packaging, seller-paid shipping,
commissions, fixed expenses and taxes separately only when not already included
in another cost. The operator confirms the completeness of the exact set of
records before net profit is shown. Changes to monetary facts or report
replacement require fresh confirmation. Recording sold item evidence retains the
existing confirmed financial result of the cohort.

The landing product describes acquisition. Confirmed order positions identify
sold products independently, with stable line IDs, product IDs, quantities and
optional amounts. Legacy orders keep their existing campaign and company
results. Their sold product remains unknown until an operator verifies the
composition. A paid order containing multiple products contributes once to the
campaign and company and once to each explicitly confirmed sold product. A
cross-product sale does not allocate the acquisition campaign's spend to the
sold product. The acquisition product's CPA and lead-to-sale conversion require
confirmed sold product evidence. Received money can be assigned to a
single-product complete order, or to multiple products when confirmed
allocations reconcile exactly to the net payment; otherwise it stays at order
level. Direct purchases are identified by their source order ID and count
towards confirmed orders and finance without inventing a qualified application.
Gate 5 displays the same business outcomes in its inputs, alongside the current
forecast assumptions.

### Monetary current goal forecasts (Gate 5, #210)

The selected approved campaign, landing, placement, report basis and complete
reporting period identify the source of the existing current forecast. Revenue
is confirmed receipts less confirmed refunds dated through the last complete
day, with sold-product allocation from the business ledger. Profit uses the
closed business financial result with verified costs and advertising spend. A
closure that includes later activity cannot establish earlier profit. For a
product, the entire financial cohort must belong to that sold product before its
profit is used. Monetary goals use RUB evidence on the matching approved report
basis. ROI is confirmed net profit divided by corresponding positive advertising
spend, multiplied by 100. It is a rate, so the unchanged-efficiency scenario
retains the measured ratio instead of adding daily percentages.

Monetary actuals require the complete elapsed acquisition cohort. Earlier weekly
cash cutoffs are used for their own minimums, not added to stand in for the
whole period: later payments may belong to earlier acquisition cohorts. An
undated cancellation with retained payments cannot establish sold-product
revenue at a prior cutoff; dated company receipts are preserved. A verified
fully refunded product position can establish zero.

For additive monetary goals, the same observed daily pace extends to the end of
the goal period, limited by the measured monetary result per unit of advertising
spend and the approved budget when those facts are available. Negative profit
continues as a loss under the same efficiency assumption. A budget ceiling
limits additional loss as well as positive results. Secondary order, revenue and
profit outcomes use the same canonical projection and corresponding confirmed
observed ratios. Missing or incompatible evidence remains unknown. The cohort
ledger and historical forecast snapshots remain unchanged.

### Attainable market share (Gate 5, #244)

The current business forecast owns expected sales. The market calculation
accepts orders or RUB revenue, with matching inclusive dates and units, only
when the user has confirmed the forecast covers the defined market population.
The upper bound of confirmed capacity, serviceable market and total market
boundaries caps the projection. The smallest binding boundary is reported. A
confirmed nonzero market range yields a share range `sales / high × 100` through
`sales / low × 100` when sales are within that range. Unknown, hypothetical or
incomparable denominators yield no share. The current assessment never mutates
prior locked forecasts. For TAM 10,000, SAM 2,000, projected sales 40 and
capacity 30, the constrained result is 30 orders, 1.5% of SAM and 0.3% of TAM.
If the selected goal uses another unit (orders, revenue or profit), a confirmed
nonzero observed economic ratio allows an equivalent comparison in the
assessment's unit. The binding market cap then changes the same canonical
forecast and its derived monetary outcomes. It never replaces a confirmed
actual. The amount and profit corresponding to the constrained order forecast
are shown only when the observed economics support them. A customer-count market
assessment cannot be compared to orders or revenue without customer evidence.

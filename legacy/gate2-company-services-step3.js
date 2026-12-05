/* Gate 2 company services added in step 3. Existing wizard cards remain the storage source. */
const G2S3_DOC = Object.freeze({
  telegram: "https://ads.telegram.org/faq",
  meta: "https://help-ru.tilda.cc/facebook-pixel",
  ga4: "https://support.google.com/analytics/answer/9304153",
  ga4Tilda: "https://help-ru.tilda.cc/statistics/google-analytics",
  gsc: "https://support.google.com/webmasters/answer/9008080",
  googleAds: "https://support.google.com/google-ads/answer/1722022",
  forms: "https://help-ru.tilda.cc/forms",
  formSettings: "https://help-ru.tilda.cc/forms/settings",
  formErrors: "https://help-ru.tilda.cc/forms/errors",
  leads: "https://help-ru.tilda.cc/leads",
  tildaHttps: "https://tilda.cc/ru/answers/a/https/",
});

const G2S3_WEBSITE_LINK = { label: "Открыть поле «Сайт» в Паспорте", passport: "website" };
const g2s3StepLink = (stepId, label) => ({ stepId, label });

function g2s3Gate0Url(workspace = state) {
  return megaPlatformUrl("fixed", "home", workspace) || "";
}
function g2s3PrivacyUrl(workspace = state) {
  return megaPlatformUrl("fixed", "privacy", workspace) || "";
}
function g2s3CrmName(workspace = state) {
  return String(g2c2Marketing(workspace).infra?.find((row) => row.name === "CRM")?.comment || "").trim();
}
function g2s3Applicability(infraName, channelPlatform = "", workspace = state) {
  if (g2c2InfraStatus(infraName, workspace) === "not_needed") return "not_needed";
  if (channelPlatform) {
    const rows = (g2c2Marketing(workspace).channels || [])
      .filter((row) => row.platform === channelPlatform);
    if (rows.length && rows.every((row) => guruCanonStatus(row.status) === "not_needed"))
      return "not_needed";
  }
  return "required";
}
function g2s3AllChannelsNotNeeded(platform, workspace = state) {
  const rows = (g2c2Marketing(workspace).channels || [])
    .filter((row) => row.platform === platform);
  return rows.length > 0 && rows.every((row) => guruCanonStatus(row.status) === "not_needed")
    ? "not_needed" : "required";
}
function g2s3SiteContext() {
  const url = g2s3Gate0Url();
  return { label: `Адрес сайта из ${guruGateLabel("gate-0")}`, value: url || "URL не указан", href: url };
}
function g2s3DomainHttpsDone(workspace = state) {
  return g2wRecord(g2wDef("domain"), "", false, workspace)?.steps?.https?.result === "done";
}
function g2s3DomainHttpsLabel(workspace = state) {
  return g2s3DomainHttpsDone(workspace) ? "Выполнено" : "Не выполнено";
}
g2ServiceBlockRegister({
  id: "company-vk", cardId: "g2-marketing-vk-ads", scope: "company",
  title: "VK", afterUnit: "goal", serviceUrl: "https://vk.ru/",
  // A community can be used independently of the VK Ads account in Gate 0.
  gate0Applicability: () => "required",
  statusResolver: () => "not_started",
  emptyStepScaffold: true,
  steps: [],
});

g2ServiceBlockRegister({
  id: "company-telegram-ads", cardId: "g2-marketing-telegram-ads", scope: "company",
  title: "Telegram Ads · кабинет", afterUnit: "goal", serviceUrl: "https://ads.telegram.org/auth",
  gate0Applicability: ({ workspace }) => g2s3Applicability("Telegram Ads", "Telegram Ads", workspace),
  includeInReadiness: true,
  steps: [
    { step_id: "auth", title: "Войдите в Telegram Ads", what: "Войдите по номеру телефона в международном формате и подтвердите вход в Telegram.",
      where: "ads.telegram.org/auth", how: "Кабинет открывается.", source_url: G2S3_DOC.telegram },
    { step_id: "channels", title: "Найдите подходящие каналы", what: "Убедитесь, что есть подходящие тематике публичные каналы: объявления показываются в публичных каналах от 1000 подписчиков, каналы выбираются вручную.",
      where: "Кабинет → список каналов.", how: "Подходящие каналы найдены.", source_url: G2S3_DOC.telegram },
    { step_id: "ad", title: "Создайте тестовое объявление", what: "Создайте тестовое объявление: текст до 160 символов, ссылка на Telegram, список каналов.",
      where: "Кабинет → создание объявления.", how: "Объявление сохраняется.", source_url: G2S3_DOC.telegram },
    { step_id: "payment", title: "Проверьте пополнение и баланс", what: "Проверьте доступный в вашем кабинете способ пополнения и баланс перед запуском.",
      where: "Telegram Ads → кабинет → «Бюджет» / баланс.", how: "Доступный баланс показан в кабинете.",
      source_url: G2S3_DOC.telegram },
  ],
});

g2ServiceBlockRegister({
  id: "company-meta-ads", cardId: "g2-marketing-meta-ads", scope: "company",
  title: "Meta Ads · кабинет и пиксель", afterUnit: "goal", serviceUrl: "https://business.facebook.com/",
  notice: "Meta Platforms признана экстремистской организацией, деятельность запрещена в РФ (решение суда от 21.03.2022, по справке Tilda).",
  gate0Applicability: ({ workspace }) => g2s3AllChannelsNotNeeded("Meta Ads", workspace),
  notNeededReason: `Не требуется: все каналы отмечены «Не требуется» в ${guruGateLabel("gate-0")}`,
  includeInReadiness: true,
  steps: [
    { step_id: "pixel", what: "Создайте пиксель.",
      where: "Менеджер рекламы Facebook → Events Manager → «Пиксели» → создать, задать название.",
      how: "Пиксель виден в списке.", source_url: G2S3_DOC.meta },
    { step_id: "id", what: "Скопируйте ID пикселя.", where: "Страница «Обзор» (Overview).",
      how: "ID скопирован.", source_url: G2S3_DOC.meta },
    { step_id: "install", what: "Вставьте ID, сохраните и переопубликуйте все страницы.",
      where: "Для Tilda: Настройки сайта → Аналитика → поле Facebook Pixel.",
      how: "ID сохранён, страницы опубликованы.", source_url: G2S3_DOC.meta },
    { step_id: "events", what: "Tilda сама передаёт PageView, Lead, ViewContent, AddToCart, InitiateCheckout. Последние три зависят от настроек блоков Tilda.",
      where: "Events Manager → пиксель.", how: "События поступают.", source_url: G2S3_DOC.meta },
  ],
});

const G2S3_GOOGLE_TAG_ASSISTANT = { label: "Открыть Google Tag Assistant", href: "https://tagassistant.google.com/" };

function g2s3GoogleInfraLinks(name, workspace) {
  const { card, row } = g0MarketingInfraRow(name, workspace);
  return row ? [{
    label: `Открыть статус ${name} в Gate 0`,
    source: { key: "I", gateId: "gate-0", cardId: card.id, itemId: name, title: name },
  }] : [];
}

function g2s3GoogleAdsChannelLinks({ workspace }) {
  const types = new Set((g2c2Marketing(workspace).channels || [])
    .filter(row => row.platform === "Google Ads" && row.type).map(row => row.type));
  return [...types].map(type => ({
    label: `Открыть статус Google Ads · ${type} в Gate 0`,
    source: { key: "I", gateId: "gate-0", cardId: "card-7", itemId: type, title: "Google Ads", field: "channel-status" },
  }));
}

const G2S3_GA4_CHECK_LINK = {
  label: "Открыть проверку визита в GA4", serviceId: "company-ga4", stepId: "check", returnToVerification: true,
};

function g2s3GoogleCheckLink(serviceId, stepId, label) {
  return { serviceId, stepId, label, returnToVerification: true };
}

g2ServiceBlockRegister({
  id: "company-ga4", cardId: "g2-marketing-ga4", scope: "company",
  title: "Google Analytics 4", afterUnit: "goal", serviceUrl: "https://analytics.google.com/",
  gate0Applicability: ({ workspace }) => g2s3Applicability("Google Analytics 4", "", workspace),
  applicabilityLinks: ({ workspace }) => g2s3GoogleInfraLinks("Google Analytics 4", workspace),
  notNeededReason: `${guruGateLabel("gate-0")}: Не требуется`,
  includeInReadiness: true, sectioned: true, defaultSectionTitle: "Настройка аналитики",
  stepGroups: [
    { title: "Ресурс и веб-поток", steps: ["account", "property", "stream"] },
    { title: "Установка и проверка", steps: ["install", "check"] },
  ],
  steps: [
    { step_id: "account", title: "Откройте аккаунт Google Analytics", what: "Выберите аккаунт компании, в котором будут храниться данные сайта.",
      where: "analytics.google.com", how: "Аккаунт открыт.", source_url: G2S3_DOC.ga4,
      instructionSections: g2s3SequentialGuide([
        { text: "Войдите в Google Analytics под рабочим аккаунтом Google. Если аналитика уже настроена, выберите аккаунт компании в верхнем меню.", links: [{ label: "Открыть Google Analytics", href: "https://analytics.google.com/" }] },
        { text: "Если аккаунта компании ещё нет и у вас есть разрешение его создать, откройте «Администратор» → «Создать» → «Аккаунт». Введите понятное название компании и проверьте настройки предоставления данных." },
        { text: "Проверьте, что нужный аккаунт виден и открывается. Если доступа нет, попросите администратора добавить ваш рабочий адрес. Нажмите «Готово», когда можете открыть нужный аккаунт." },
      ]) },
    { step_id: "property", title: "Выберите или создайте ресурс GA4", what: "Сверьте ресурс сайта, его часовой пояс и валюту отчётов.",
      where: "«Администратор» → создать ресурс.", how: "Ресурс виден.", source_url: G2S3_DOC.ga4,
      instructionSections: g2s3SequentialGuide([
        { text: "Откройте «Администратор» и проверьте, что выбран аккаунт компании. Просмотрите существующие ресурсы. Если нужный ресурс уже есть, откройте его настройки.", links: [g2s3StepLink("account", "Открыть шаг выбора аккаунта")] },
        { text: "Если ресурса для сайта ещё нет, выберите «Создать» → «Ресурс». Введите название, выберите часовой пояс и валюту отчётов. Укажите сведения о компании и цели, если мастер их запрашивает." },
        { text: "Убедитесь, что ресурс появился в нужном аккаунте и его настройки совпадают с настройками проекта. После этого нажмите «Готово»." },
      ]) },
    { step_id: "stream", title: "Настройте веб-поток для сайта", what: "Выберите поток для рабочего домена и найдите идентификатор измерения с префиксом G-.",
      where: "«Администратор» → «Потоки данных» → «Добавить поток» → «Веб».",
      how: "Поток создан, виден Measurement ID с префиксом G-.", source_url: G2S3_DOC.ga4,
      context: g2s3SiteContext,
      instructionSections: g2s3SequentialGuide([
        { text: "Сверьте опубликованный адрес сайта с полем «Сайт» в Паспорте проекта. Заполните или исправьте адрес там, если он пуст или устарел.", links: [G2S3_WEBSITE_LINK] },
        { text: "В выбранном ресурсе откройте «Администратор» → «Сбор и редактирование данных» → «Потоки данных». Откройте поток рабочего сайта. Если его нет, выберите «Добавить поток» → «Веб», введите адрес и название, затем проверьте параметры расширенного измерения." },
        { text: "В сведениях о потоке проверьте домен и скопируйте идентификатор G- для установки. Нажмите «Готово», когда подтвердите, что это поток нужного сайта." },
      ]) },
    { step_id: "install", title: "Установите тег GA4 на сайт", what: "Подключите выбранный веб-поток и проверьте, какой идентификатор загружается на опубликованной странице.",
      where: "Tilda → «Настройки сайта» → «Аналитика» → «Google Analytics» → ID G- → «Сохранить»; список страниц → «Опубликовать все страницы».",
      how: "На опубликованной странице установлен тег с этим Measurement ID.", source_url: G2S3_DOC.ga4Tilda,
      instructionSections: g2s3SequentialGuide([
        { text: "Возьмите идентификатор G- из веб-потока. Выясните, как на сайте установлен тег. Если GA4 уже подключён через Google Tag Manager, проверьте существующий тег и опубликованную версию контейнера.", links: [g2s3StepLink("stream", "Открыть шаг настройки веб-потока")] },
        { text: "При прямом подключении в Tilda откройте «Настройки сайта» → «Аналитика» → «Google Analytics». Вставьте G-, сохраните, откройте «Настроить» и проверьте «Включить gtag.js». Сохраните изменения и опубликуйте все страницы." },
        { text: "Откройте опубликованный сайт через Tag Assistant. Сверьте найденный идентификатор с веб-потоком. Если тег отсутствует, проверьте публикацию и выбранный способ установки. Если тег срабатывает дважды, оставьте один способ подключения. Нажмите «Готово» после сверки.", links: [G2S3_GOOGLE_TAG_ASSISTANT] },
      ]) },
    { step_id: "check", title: "Проверьте контрольный визит", what: "Убедитесь, что выбранный ресурс GA4 получает события с опубликованного сайта.",
      where: "GA4 → «Реальное время».", how: "Визит виден. Данные могут появиться через 30 минут.",
      source_url: "https://support.google.com/analytics/answer/9271392?hl=ru",
      instructionSections: g2s3SequentialGuide([
        { text: "Откройте нужный ресурс GA4 и перейдите в «Отчёты» → «В реальном времени». В другой вкладке откройте рабочий сайт, перейдите на узнаваемую страницу и запишите время визита." },
        { text: "В отчёте найдите просмотр по заголовку страницы или событие page_view, совпадающее по времени. Если на сайте уже есть трафик, используйте отдельную тестовую страницу или Tag Assistant, чтобы отличить свой визит." },
        { text: "Если визит не появился, проверьте выбранный ресурс, тег на опубликованной странице, настройки согласия и фильтры тестового трафика. Повторите тест. Нажмите «Готово», когда найдёте данные своего визита.", links: [g2s3GoogleCheckLink("company-ga4", "install", "Открыть шаг установки тега GA4")] },
      ]) },
  ],
});

g2ServiceBlockRegister({
  id: "company-gsc", cardId: "g2-marketing-gsc", scope: "company",
  title: "Google Search Console", afterUnit: "goal", serviceUrl: "https://search.google.com/search-console/",
  gate0Applicability: ({ workspace }) => g2s3Applicability("Google Search Console", "", workspace),
  applicabilityLinks: ({ workspace }) => g2s3GoogleInfraLinks("Google Search Console", workspace),
  includeInReadiness: true, sectioned: true, defaultSectionTitle: "Подключение Search Console",
  stepGroups: [
    { title: "Ресурс сайта", steps: ["add"] },
    { title: "Подтверждение владения", steps: ["verify"] },
  ],
  steps: [
    { step_id: "add", title: "Добавьте сайт в Search Console", what: "Выберите ресурс, который охватывает нужный адрес, протоколы и поддомены сайта.",
      where: "Search Console → добавить ресурс.", how: "Ресурс в списке.",
      source_url: "https://support.google.com/webmasters/answer/34592?hl=ru", context: g2s3SiteContext,
      instructionSections: g2s3SequentialGuide([
        { text: "Откройте Search Console под рабочим аккаунтом Google. Сверьте рабочий адрес с Паспортом проекта. Если ресурс уже виден в списке, откройте его и проверьте охват.", links: [G2S3_WEBSITE_LINK] },
        { text: "Если нужного ресурса нет, в меню выбора ресурсов нажмите «Добавить ресурс». Для всех протоколов и поддоменов выберите доменный ресурс и введите домен без https://. Для одного префикса выберите «Ресурс с префиксом в URL» и введите полный адрес, включая https://." },
        { text: "Проверьте значение в окне добавления и нажмите «Продолжить». Нажмите «Готово» в GURU, когда выбран правильный ресурс и открылась его настройка или проверка прав." },
      ]) },
    { step_id: "verify", title: "Подтвердите владение сайтом", what: "Проверьте, что у нужного ресурса подтверждено право собственности.",
      where: "Страница подтверждения ресурса.", how: "После «Verify» статус «Подтверждено».",
      source_url: G2S3_DOC.gsc, troubleshooting: "попросите текущего владельца выдать вам доступ.",
      reconciliation: "после подтверждения не удаляйте файл, тег или DNS-запись.",
      instructionSections: g2s3SequentialGuide([
        { text: "Откройте нужный ресурс. Если он уже подтверждён, откройте «Настройки» → «Подтверждение права собственности» и сверьте статус.", links: [g2s3GoogleCheckLink("company-gsc", "add", "Открыть шаг добавления ресурса")] },
        { text: "Для доменного ресурса используйте DNS. Скопируйте запись, которую показал Google, и добавьте её у провайдера DNS. Для URL-префикса можно выбрать доступный способ, например HTML-файл, HTML-тег, Google Analytics, Tag Manager или DNS." },
        { text: "Нажмите «Подтвердить». Если Google не нашёл запись, сравните её имя, тип и значение с выданными, затем дождитесь обновления DNS и повторите проверку. Если доступа к сайту или DNS нет, обратитесь к владельцу." },
        { text: "Нажмите «Готово», когда статус владения подтверждён у этого ресурса. Оставьте используемую запись, файл или тег на месте." },
      ]) },
  ],
});

g2ServiceBlockRegister({
  id: "company-google-ads", cardId: "g2-marketing-google-ads", scope: "company",
  title: "Google Ads · конверсии", afterUnit: "goal", serviceUrl: "https://ads.google.com/",
  gate0Applicability: ({ workspace }) => g2s3AllChannelsNotNeeded("Google Ads", workspace),
  applicabilityLinks: g2s3GoogleAdsChannelLinks,
  notNeededReason: `Не требуется: все каналы отмечены «Не требуется» в ${guruGateLabel("gate-0")}`,
  includeInReadiness: true, sectioned: true, defaultSectionTitle: "Настройка конверсий",
  stepGroups: [
    { title: "Источник и действия-конверсии", steps: ["source", "action"] },
    { title: "Подключение и проверка", steps: ["install", "status"] },
  ],
  steps: [
    { step_id: "source", title: "Выберите источник конверсий", what: "Укажите, как Ads будет получать события сайта — через тег Google, связанный ресурс GA4 или оба источника.",
      where: "Google Ads → конверсии → «Website».", how: "Источник выбран.", source_url: G2S3_DOC.googleAds,
      context: g2s3SiteContext,
      instructionSections: g2s3SequentialGuide([
        { text: "Войдите в нужный кабинет Google Ads. Откройте «Цели» → «Конверсии» → «Сводка», начните настройку конверсий на сайте и проверьте рабочий домен.", links: [G2S3_WEBSITE_LINK] },
        { text: "Выберите тег Google для событий, отправляемых непосредственно в Ads. Если будете импортировать событие из GA4, выберите связанный ресурс этого сайта. Включайте два источника, если можете различить их события.", links: [G2S3_GA4_CHECK_LINK] },
        { text: "Если ресурс GA4 отсутствует в списке, проверьте связь аккаунтов и свои разрешения в обоих сервисах. Нажмите «Готово», когда убедитесь, что Ads использует нужный источник." },
      ]) },
    { step_id: "action", title: "Настройте действия-конверсии", what: "Проверьте, какие действия используются для ставок, а какие записываются для наблюдения.",
      where: "Google Ads → конверсии.", how: "Действия созданы, Primary выбран осознанно.",
      source_url: "https://support.google.com/google-ads/answer/16560108?hl=ru",
      instructionSections: g2s3SequentialGuide([
        { text: "Составьте список нужных действий, например отправка рабочей формы или подтверждённая покупка. В сводке конверсий найдите существующие действия, чтобы повторно их не создавать." },
        { text: "Добавьте отсутствующие действия. Для импорта выберите ключевое событие из связанного ресурса GA4. Для тега Google настройте событие сайта для этого действия.", links: [g2s3StepLink("source", "Открыть шаг выбора источника")] },
        { text: "Проверьте свойства каждого действия. Основное (Primary) используется для оптимизации ставок в применимых целях, дополнительное (Secondary) — для наблюдения. Если одно действие передаётся двумя способами, проверьте, какое из них должно участвовать в оптимизации. После сверки нажмите «Готово»." },
      ]) },
    { step_id: "install", title: "Подключите передачу конверсий с сайта", what: "Проверьте установку тега или передачу события из связанного ресурса GA4 для выбранного маршрута.",
      where: "Сайт.", how: "Тег на странице.", source_url: G2S3_DOC.googleAds,
      instructionSections: g2s3SequentialGuide([
        { text: "Сверьте способ передачи, который выбрали для действия-конверсии. Для тега Ads откройте инструкцию установки в настройках действия и сравните указанные идентификатор и ярлык с настройкой сайта.", links: [g2s3StepLink("source", "Открыть шаг выбора источника")] },
        { text: "Если используете Google Tag Manager, проверьте тег Google, триггер нужного действия и Conversion Linker (связывание конверсий), если он нужен в вашей схеме. Опубликуйте проверенную версию контейнера или изменения сайта." },
        { text: "Если используете только импорт, проверьте, что GA4 получает событие, оно отмечено как ключевое и указано в правильном действии Ads. Для прямого тега сверяйте запуск на опубликованной странице через Tag Assistant. После сверки нажмите «Готово».", links: [G2S3_GA4_CHECK_LINK, G2S3_GOOGLE_TAG_ASSISTANT] },
      ]) },
    { step_id: "status", title: "Проверьте тестовую конверсию", what: "Выполните целевое действие на рабочем сайте и проверьте, что нужное событие передано по выбранному маршруту.",
      where: "Google Tag Assistant и Google Ads → действие-конверсия.", how: "Статус «Активно».",
      source_url: "https://support.google.com/google-ads/answer/10029865?hl=ru",
      troubleshooting: "Для нового тега статус может обновиться после первой зарегистрированной конверсии или успешного теста.",
      instructionSections: g2s3SequentialGuide([
        { text: "Откройте опубликованный сайт и выполните одно тестовое целевое действие. Для прямого тега запустите сеанс Tag Assistant и сравните идентификатор события с действием в Ads. Для импорта найдите то же событие в связанном ресурсе GA4.", links: [G2S3_GOOGLE_TAG_ASSISTANT, G2S3_GA4_CHECK_LINK] },
        { text: "В Ads откройте «Цели» → «Конверсии» → «Сводка». Найдите именно проверяемое действие и проверьте статус. Если сводка ещё обновляется, ориентируйтесь на результат теста в Tag Assistant или событие GA4 и настройку импорта." },
        { text: "Если ожидаемое событие отсутствует, проверьте публикацию, правильность триггера и выбранный источник. Повторите тест после исправления. Нажмите «Готово», когда подтверждена передача нужного события.", links: [g2s3GoogleCheckLink("company-google-ads", "install", "Открыть шаг подключения конверсий")] },
      ]) },
  ],
});

const G2S3_CRM_FIELD_LINK = Object.freeze({
  label: "Открыть поле CRM в Gate 0",
  source: { key: "I", gateId: "gate-0", cardId: "card-7", itemId: "CRM", title: "CRM", field: "comment" },
});

const G2S3_TILDA_PROJECTS_LINK = { label: "Открыть список сайтов Tilda", href: "https://tilda.cc/projects/" };

function g2s3SequentialGuide(ordered) {
  return [{ inline: true, ordered }];
}

g2ServiceBlockRegister({
  id: "company-leads", cardId: "card-122", scope: "company", wizardUnitId: "crm",
  title: "Приём заявок", afterUnit: "goal", serviceUrl: "https://tilda.cc/",
  verificationStepId: "receive", compactVerification: true,
  verificationInput: {
    stepId: "system", key: "crmName", link: G2S3_CRM_FIELD_LINK,
    hint: () => `Укажите систему приёма заявок в ${guruGateLabel("gate-0")} → «Маркетинг» → «Инфраструктура» → строка «CRM», поле «Платформа».`,
  },
  gate0Applicability: ({ workspace }) => g2s3Applicability("CRM", "", workspace),
  statusResolver: () => g2wStatus(g2wDef("crm")),
  steps: [
    { step_id: "system", title: "Определите систему приёма заявок", what: "Выберите получателя для форм сайта: «Заявки» Tilda, Email, Telegram, amoCRM или Битрикс24. Сервисы работают при активной подписке.",
      where: "Tilda: Настройки сайта → нужный сервис.", how: "Способ выбран.", source_url: G2S3_DOC.forms,
      instructionSections: g2s3SequentialGuide([
        { text: "Решите, где вы будете открывать новые обращения. Если проверяете их в панели сайта, выберите «Заявки» Tilda. Если команда уже обрабатывает обращения в почте, Telegram или CRM, укажите сервис, который она использует." },
        { text: "Убедитесь, что у ответственного сотрудника есть доступ к выбранному месту. Для почты проверьте нужный ящик, для Telegram — нужный чат, для CRM — нужный аккаунт." },
        { text: "Откройте поле CRM. В строке «CRM» введите в поле «Платформа» фактическое название получателя, например «Заявки Tilda» или «Битрикс24». Нажмите Tab или щёлкните за пределами поля, чтобы GURU сохранил ввод.", links: [G2S3_CRM_FIELD_LINK] },
        { text: "В той же строке CRM нажмите «Gate 2 ↗» в колонке «Источник». Откройте «Система заявок» и проверьте, что в шаге 1.1 показано введённое название. Если ещё не поставили ручную отметку, нажмите «Готово»." },
      ]),
      context: () => ({ label: `CRM из ${guruGateLabel("gate-0")}`, value: g2s3CrmName() || `Не указана в ${guruGateLabel("gate-0")}` }) },
    { step_id: "connect", title: "Подключите получателя к форме", what: "Привяжите выбранный сервис к нужной форме, чтобы отправки попадали к получателю.",
      where: "Настройки сайта → сервис → заполнить поля → активировать. Затем на странице: настройки блока формы → отметить сервис → сохранить.",
      how: "Сервис отмечен в блоке формы.", source_url: G2S3_DOC.forms,
      instructionSections: g2s3SequentialGuide([
        { text: "Уточните, какой приёмщик указан в GURU. В списке сайтов Tilda откройте проект с тем же доменом, что и рабочая форма.", links: [g2s3StepLink("system", "Открыть шаг «Определите систему приёма заявок»"), G2S3_TILDA_PROJECTS_LINK] },
        { text: "Для отдельного приёмщика откройте «Настройки сайта» → «Формы». Если приёмщик уже подключён, проверьте его аккаунт или адрес. Если его нет, выберите нужный сервис и завершите настройку. Для встроенных «Заявок» Tilda проверьте в «Общих настройках форм», что сохранение заявок включено." },
        { text: "Если используете отдельный приёмщик, откройте редактор страницы с нужной формой. Нажмите «Контент» у блока формы, отметьте нужный приёмщик, сохраните изменения и опубликуйте страницу. Повторите для каждой рабочей формы, которая должна отправлять заявки туда же." },
        { text: "Убедитесь, что форма сохранила нужный приёмщик или что для встроенных «Заявок» включено хранение. Отметьте шаг «Готово». Фактическую доставку проверьте тестовой отправкой.", links: [g2s3StepLink("send", "Открыть шаг «Отправьте тестовую заявку»")] },
      ]) },
    { step_id: "fields", title: "Сверьте поля тестовой заявки", what: "Сопоставьте имя, контакт, источник и страницу обращения в форме и у получателя.",
      where: "Tilda → ваш сайт → «Заявки» → открыть тестовую заявку; затем открыть её в подключённом сервисе.",
      how: "Контактные поля и страница отправки совпадают в заявке и сервисе.", source_url: G2S3_DOC.formSettings,
      instructionSections: g2s3SequentialGuide([
        { text: "Если ещё не отправляли тестовую заявку, сделайте это и запишите имя, контакт, адрес страницы и время отправки.", links: [g2s3StepLink("send", "Открыть шаг «Отправьте тестовую заявку»")] },
        { text: "В панели нужного сайта Tilda нажмите «Заявки» в верхнем меню. Найдите строку по тестовой пометке и времени, затем откройте её. Адрес страницы можно посмотреть в «Системных данных»." },
        { text: "Если настроен внешний приёмщик, откройте тот же тест в указанном ящике, чате или CRM. Сравните имя и контакт с тем, что ввели в форму. Проверьте страницу и источник в тех местах, куда они должны передаваться." },
        { text: "Если обязательное поле потерялось, проверьте настройки поля в «Контенте» формы и его соответствие полю у приёмщика. После изменения опубликуйте страницу и отправьте новый тест. Нажмите «Готово», когда нужные поля совпадают." },
      ]) },
    { step_id: "utm", title: "Проверьте UTM и привязку к продукту", what: "Убедитесь, что заявка содержит ожидаемые метки и идентификатор продукта, если форма передаёт эти данные.",
      where: "Tilda → ваш сайт → «Заявки» → открыть тестовую заявку с UTM-ссылки; затем открыть её в подключённом сервисе.",
      how: "В заявке есть ожидаемые UTM и идентификатор продукта, если они передаются формой.",
      source_url: G2S3_DOC.formSettings,
      instructionSections: g2s3SequentialGuide([
        { text: "UTM-метки — параметры ссылки, по которым видно, откуда пришёл посетитель. Если форма должна передавать эти метки, откройте её страницу в новой приватной вкладке по тестовой ссылке. К адресу без параметров добавьте ?utm_source=check&utm_medium=test&utm_campaign=guru, а если параметры уже есть — добавьте метки через &." },
        { text: "Отправьте форму с отличимой пометкой, например «Тест UTM». Если форма должна передавать товар или услугу, отправьте заявку с нужной страницы или выберите нужный товар в форме.", links: [g2s3StepLink("send", "Открыть инструкцию по тестовой отправке")] },
        { text: "Найдите запись по пометке и времени. В данных заявки или у настроенного приёмщика найдите значения UTM. Сравните их с тестовой ссылкой. Для привязки к продукту сравните полученный ID с ожидаемым значением." },
        { text: "Если обязательные данные отсутствуют, проверьте параметры ссылки и настройки передачи у приёмщика. Для ID проверьте соответствующее поле формы. Повторите тест. Если маршрутом предусмотрена только передача контактов, проверьте именно её. Отметьте «Готово» после проверки ожидаемых данных.", links: [{ label: "Справка Tilda о метках", href: "https://help-ru.tilda.cc/statistics" }] },
      ]) },
    { step_id: "send", title: "Отправьте тестовую заявку", what: "Опубликуйте страницу и заполните рабочую форму. Запишите пометку и время отправки для поиска заявки.",
      where: "Опубликуйте страницу в Tilda. На опубликованном адресе откройте форму, укажите тестовую пометку и отправьте её.", how: "Форма показала сообщение об успешной отправке. Запишите адрес страницы и время теста.", source_url: G2S3_DOC.forms,
      instructionSections: g2s3SequentialGuide([
        { text: "В редакторе Tilda откройте страницу с рабочей формой. Если вы меняли форму, нажмите «Опубликовать». Для теста откройте именно опубликованную страницу с формой.", links: [G2S3_TILDA_PROJECTS_LINK] },
        { text: "Сверьте домен с адресом сайта в GURU. Если адрес отсутствует или устарел, откройте поле «Сайт» в Паспорте проекта и укажите опубликованный адрес. Если форма расположена на отдельной странице, используйте её полный адрес.",
          links: [{ label: "Открыть поле «Сайт» в Паспорте", passport: "website" }] },
        { text: "Заполните обязательные поля формы тестовыми данными. В качестве имени или сообщения укажите заметную пометку, например «Тест GURU 14:35». Используйте контакт, доступный вам для теста. Нажмите кнопку отправки один раз." },
        { text: "Проверьте сообщение об успешной отправке. Если форма выделила незаполненное поле, заполните его и повторите отправку. Запишите пометку, адрес страницы и точное время, отметьте шаг «Готово» и проверьте доставку.", links: [g2s3StepLink("receive", "Открыть шаг «Подтвердите получение заявки»")] },
      ]),
      context: g2s3SiteContext },
    { step_id: "receive", title: "Подтвердите получение заявки", what: "Убедитесь, что тестовая заявка дошла до выбранного получателя.",
      where: "Откройте «Заявки» в проекте Tilda и подключённый сервис. Найдите отправку по тестовой пометке и времени.",
      how: "Сверьте запись в Tilda с обращением у получателя и укажите результат проверки.", source_url: G2S3_DOC.leads,
      instructionSections: g2s3SequentialGuide([
        { text: "Отправьте тестовую заявку, если ещё этого не сделали. Возьмите пометку и время отправки.", links: [g2s3StepLink("send", "Открыть шаг «Отправьте тестовую заявку»")] },
        { text: "Откройте выбранного получателя. В панели Tilda нажмите «Заявки», в почте или Telegram найдите сообщение, в CRM — новую запись. Сверьте пометку, время и контакт." },
        { text: "Если записи нет, проверьте «Журнал ошибок» в заявках Tilda. Для почты проверьте также «Спам».", links: [{ label: "Справка Tilda по ошибкам отправки", href: G2S3_DOC.formErrors }] },
        { text: "Отметьте выполненную проверку круглым маркером и нажмите «Заявка получена» или «Не получена» по фактическому результату." },
      ]) },
    { step_id: "storage", title: "Проверьте срок хранения заявок", what: "Сверьте выбранный срок хранения. По умолчанию заявки хранятся один месяц.",
      where: "Настройки сайта → Формы → Общие настройки форм (1, 7, 60, 90 дней или не хранить).",
      how: "Срок выбран осознанно.", source_url: G2S3_DOC.leads,
      instructionSections: g2s3SequentialGuide([
        { text: "В списке сайтов Tilda откройте проект, к которому относится рабочая форма.", links: [G2S3_TILDA_PROJECTS_LINK] },
        { text: "Откройте «Настройки сайта» → «Формы» → «Общие настройки форм». Найдите настройку срока хранения заявок и посмотрите текущее значение." },
        { text: "Сверьте срок с тем, сколько времени команде нужно для обработки обращений. Если обращения нужно хранить дольше, убедитесь, что они поступают в выбранный внешний сервис. Если приёмщик — «Заявки» Tilda, убедитесь, что хранение включено." },
        { text: "Если изменили срок, сохраните настройки и откройте их повторно, чтобы проверить значение. Когда срок сверён, вернитесь в GURU и отметьте «Готово»." },
      ]) },
  ],
});

const G2S3_DOMAIN_CHECK_LINK = {
  label: "Открыть «Проверить сайт» в блоке «Домен и HTTPS»", serviceId: "company-domain", siteCheck: true,
};
const G2S3_POLICY_LINK = {
  label: "Открыть поле URL политики в Gate 0",
  source: { key: "F", gateId: "gate-0", cardId: "card-7", itemId: "privacy", field: "url" },
};
const G2S3_LEAD_RESULT_LINK = {
  label: "Открыть шаг «Подтвердите получение заявки»", serviceId: "company-leads", stepId: "receive", returnToVerification: true,
};

g2ServiceBlockRegister({
  id: "company-safety", cardId: "card-134", scope: "company", wizardUnitId: "safety",
  title: "Юридическая защита", afterUnit: "goal",
  serviceUrl: () => g2s3PrivacyUrl(), serviceLabel: "Открыть политику",
  serviceUnavailableLabel: "URL политики не указан",
  statusResolver: ({ workspace }) => g2wStatus(g2wDef("safety"), "", workspace),
  verificationStepId: "test",
  inlineVerificationGuide: true,
  verificationProgressText: "Подтвердить результат проверки формы",
  verificationPrerequisite: {
    stepId: "https", ready: () => g2s3DomainHttpsDone(), link: G2S3_DOMAIN_CHECK_LINK,
    hint: () => "В блоке «Домен и HTTPS» нажмите «Проверить сайт». Дождитесь успешного результата HTTPS.",
  },
  verificationInput: {
    stepId: "policy", key: "privacyUrl", link: G2S3_POLICY_LINK,
    hint: () => "Укажите HTTPS-адрес опубликованной политики в Gate 0 → «Платформа» → «Юридически обязательные страницы».",
  },
  steps: [
    {
      step_id: "https", title: "Проверьте HTTPS на рабочем сайте",
      what: "Убедитесь, что рабочий сайт открывается по защищённому адресу. Результат берётся из блока «Домен и HTTPS».",
      where: "Gate 2 → «Домен и HTTPS» → «Проверить сайт».",
      how: "В результате проверки HTTPS отображается как работающий.",
      source_url: G2S3_DOC.tildaHttps, resultType: "reference",
      doneResolver: ({ workspace }) => g2s3DomainHttpsDone(workspace),
      context: () => ({ label: "HTTPS в блоке «Домен и HTTPS»", value: g2s3DomainHttpsLabel(), link: G2S3_DOMAIN_CHECK_LINK }),
      instructionSections: g2s3SequentialGuide([
        { text: "Откройте проверку сайта. Сверьте показанный домен с опубликованным адресом. Если адрес пуст или относится к другому сайту, исправьте его в Паспорте проекта.", links: [G2S3_DOMAIN_CHECK_LINK, G2S3_WEBSITE_LINK] },
        { text: "Нажмите «Проверить сайт» и дождитесь результата. Найдите строку «HTTPS». После успешной проверки здесь появится отметка автоматически." },
        { text: "Если проверка выявила проблему или результат устарел, раскройте «Детали проверки». Сверьте указанный адрес и передайте сообщение об ошибке тому, кто управляет сайтом. После исправления запустите проверку снова." },
      ]),
    },
    {
      step_id: "policy", title: "Проверьте опубликованную политику",
      what: "Откройте страницу политики по адресу из Платформы. Сверьте её с документом, утверждённым для этого сайта.",
      where: "Gate 0 → «Платформа» → «Юридически обязательные страницы» → URL политики.",
      how: "Опубликованная страница открывается по HTTPS без входа в кабинет.",
      source_url: G2S3_DOC.formSettings,
      context: () => ({ label: `URL политики из ${guruGateLabel("gate-0")}`,
        value: g2s3PrivacyUrl() || "URL политики не указан", href: g2s3PrivacyUrl() }),
      instructionSections: g2s3SequentialGuide([
        { text: "Откройте опубликованную политику в браузере без входа в редактор. Если ссылка устарела или отсутствует, скопируйте рабочий адрес из строки браузера и вставьте его в поле URL политики в GURU.", links: [G2S3_POLICY_LINK] },
        { text: "Проверьте, что адрес начинается с https://, документ открывается целиком и относится к этой компании. Сверьте версию с документом, который утвердил ответственный за сайт." },
        { text: "Если по ссылке открывается страница входа, черновик или ошибка, опубликуйте нужную страницу и проверьте её ещё раз. Нажмите «Готово», когда опубликованная версия открывается по сохранённому адресу." },
      ]),
    },
    {
      step_id: "consent", title: "Проверьте согласия и ссылки рядом с формой",
      what: "Убедитесь, что посетитель видит предусмотренные для формы условия и может открыть документы до отправки.",
      where: "Опубликованная страница → форма → текст, ссылки и поля согласия.",
      how: "Предусмотренные элементы видны, ссылки открываются, обязательные поля проверяются.",
      source_url: G2S3_DOC.formSettings,
      instructionSections: g2s3SequentialGuide([
        { text: "Откройте опубликованную страницу и найдите форму, которую будут заполнять посетители. Прочитайте текст рядом с кнопкой отправки. Откройте ссылки в тексте и сверяйте политику с проверенным адресом.", links: [g2s3StepLink("policy", "Открыть шаг «Проверьте опубликованную политику»")] },
        { text: "Если для этой формы предусмотрено отдельное согласие, убедитесь, что его поле видно и галочка изначально снята. Для обязательной галочки заполните остальные обязательные поля тестовыми данными и проверьте, что отправка без галочки останавливается." },
        { text: "Если поле или ссылка отсутствуют, в редакторе Tilda откройте «Контент» блока формы → «Поля для ввода». Сверьте тип «Галочка», утверждённый текст и настройку обязательности. После изменения опубликуйте страницу и повторите проверку." },
        { text: "Повторите проверку на рабочих формах, к которым относится настройка. Отметьте «Готово», когда предусмотренные элементы видны, ссылки работают и форма соблюдает проверенную настройку." },
      ]),
    },
    {
      step_id: "spam", title: "Проверьте защиту формы от спама",
      what: "Уточните, какая защита включена для формы, и проверьте, что она пропускает обычную заявку.",
      where: "Настройки форм сайта и журнал ошибок приёмщика.",
      how: "Настройка защиты сверена, обычная отправка доступна.",
      source_url: G2S3_DOC.formErrors,
      instructionSections: g2s3SequentialGuide([
        { text: "Откройте настройки рабочей формы и выясните, какой способ защиты используется. В Tilda настройки форм находятся в «Настройки сайта» → «Формы» → «Общие настройки форм». Если защиту обеспечивает другой сервис, проверьте её в этом сервисе." },
        { text: "На опубликованной странице выполните одну обычную тестовую отправку. Если сервис показывает проверку, пройдите её как посетитель. Для теста используйте свой доступный контакт.", links: [g2s3StepLink("test", "Открыть шаг тестовой заявки")] },
        { text: "Если отправка отклонена, запишите время и сообщение. В Tilda откройте «Заявки» → «Журнал ошибок» и найдите запись по времени. Исправьте причину и повторите тест. Нажмите «Готово», когда проверены настройка и обычная отправка." },
      ]),
    },
    {
      step_id: "test", title: "Проверьте форму тестовой заявкой",
      what: "Отправьте заявку с опубликованной страницы, найдите её у получателя и зафиксируйте итог.",
      where: "Опубликованная форма сайта и фактический получатель заявки.",
      how: "Получена именно та заявка, которую отправили с проверяемой формы.",
      source_url: G2S3_DOC.leads,
      context: g2s3SiteContext,
      instructionSections: g2s3SequentialGuide([
        { text: "Откройте опубликованную страницу с проверяемой формой. Введите тестовое имя или пометку и контакт, который вам доступен. Выполните предусмотренные действия в форме, нажмите кнопку отправки и запишите время." },
        { text: "В почте, чате, CRM или списке заявок Tilda найдите запись с той же пометкой, временем и контактом. Если не знаете, где искать, откройте инструкцию приёма заявок.", links: [G2S3_LEAD_RESULT_LINK] },
        { text: "Если форма показала ошибку или запись не появилась, проверьте журнал ошибок и подключение приёмщика. Если у вас нет доступа к приёмщику, сначала уточните результат у его владельца." },
        { text: "Отметьте выполненный шаг. Нажмите «Работает», если нашли свою заявку, или «Не работает», если тест выявил ошибку." },
      ]),
    },
  ],
});

const g2s3PreviousWizardCardHtml = g2wCardHtml;
g2wCardHtml = function (def, productId = "") {
  if (def?.scope === "company" && ["vk", "crm", "safety"].includes(def.id)) return "";
  return g2s3PreviousWizardCardHtml.apply(this, arguments);
};

const g2s3PreviousApplicability = g2wApplicability;
g2wApplicability = function (def, productId = "", workspace = state) {
  if (def?.scope === "company" && def.id === "vk")
    return g2s3Applicability("VK Ads", "VK Ads", workspace);
  if (def?.scope === "company" && def.id === "crm")
    return g2s3Applicability("CRM", "", workspace);
  return g2s3PreviousApplicability.apply(this, arguments);
};

const g2s3PreviousFieldValid = g2wFieldValid;
g2wFieldValid = function (def, productId, key, workspace = state) {
  if (def?.id === "crm" && key === "crmName") return Boolean(g2s3CrmName(workspace));
  if (def?.id === "safety" && key === "privacyUrl" && !g2LegalHasPolicy(workspace)) return true;
  return g2s3PreviousFieldValid.apply(this, arguments);
};

const g2s3PreviousInputs = g2wInputs;
g2wInputs = function (def, productId = "", workspace = state) {
  const inputs = g2s3PreviousInputs.apply(this, arguments);
  if (def?.id === "vk") {
    const steps = g2wRecord(def, productId, false, workspace)?.steps || {};
    const search = String(steps.existing?.params?.value || "").trim();
    const report = String(steps.visit?.params?.value || "").trim();
    return JSON.stringify([inputs, search, report]);
  }
  if (def?.id === "crm") return JSON.stringify([inputs, g2s3CrmName(workspace)]);
  if (def?.id === "safety") return JSON.stringify([inputs, g2s3DomainHttpsDone(workspace)]);
  return inputs;
};

const g2s3PreviousCanConfirm = g2wCanConfirm;
function g2s3VkDataEvidence(workspace = state) {
  const steps = g2wRecord(g2wDef("vk"), "", false, workspace)?.steps || {};
  return ["existing", "visit"].every((id) =>
    steps[id]?.result === "done" && Boolean(String(steps[id].params?.value || "").trim()));
}
g2wCanConfirm = function (def, productId = "", workspace = state) {
  if (def?.id === "vk" && !g2s3VkDataEvidence(workspace)) return false;
  if (def?.id === "crm" && !g2s3CrmName(workspace)) return false;
  if (def?.id !== "safety") return g2s3PreviousCanConfirm.apply(this, arguments);
  const withoutHttps = { ...def, steps: def.steps.filter((step) => step[0] !== "https") };
  return g2s3DomainHttpsDone(workspace) &&
    g2wFieldValid(def, productId, "privacyUrl", workspace) &&
    g2s3PreviousCanConfirm(withoutHttps, productId, workspace);
};

const g2s3PreviousStatus = g2wStatus;
g2wStatus = function (def, productId = "", workspace = state) {
  if (def?.id === "crm") {
    const status = g2s3PreviousStatus.apply(this, arguments);
    return status === "ready" && !g2s3CrmName(workspace) ? "in_progress" : status;
  }
  if (def?.id === "vk") {
    const status = g2s3PreviousStatus.apply(this, arguments);
    return status === "ready" && !g2s3VkDataEvidence(workspace) ? "in_progress" : status;
  }
  if (def?.id !== "safety") return g2s3PreviousStatus.apply(this, arguments);
  const withoutHttps = { ...def, steps: def.steps.filter((step) => step[0] !== "https") };
  const status = g2s3PreviousStatus(withoutHttps, productId, workspace);
  if (status === "ready" && (!g2s3DomainHttpsDone(workspace) ||
    !g2wFieldValid(def, productId, "privacyUrl", workspace))) return "in_progress";
  if (status === "not_started" && g2s3DomainHttpsDone(workspace)) return "in_progress";
  return status;
};

const g2s3PreviousProgress = g2wProgress;
g2wProgress = function (def, productId = "") {
  if (def?.id !== "safety") return g2s3PreviousProgress.apply(this, arguments);
  const checks = g2wStepChecks(def, productId);
  const done = checks.filter(g2SectionedStepReady).length;
  return `${done} из ${checks.length} шагов`;
};

const g2s3PreviousRefresh = g2wRefresh;
g2wRefresh = function () {
  const result = g2s3PreviousRefresh.apply(this, arguments);
  const status = document.querySelector('[data-g2sb-id="company-safety"] [data-g2sb-step-id="https"] .g2sb-context strong');
  if (status) status.textContent = g2s3DomainHttpsLabel();
  return result;
};

/* Gate 2 «Юридическая защита · Компания»: чек-лист законной работы сайта по
   выбранному законодательству. Документы здесь не создаются и не редактируются:
   проверяются URL в Платформе Gate 0, ответ опубликованной страницы и
   обязательные сведения в её исходном HTML (существующая проверка сайта,
   флаг legalTerms, сервер возвращает только признаки). Выбор законодательства
   и ручные подтверждения — шаги существующей записи блока (card-134 →
   g2SetupWizardV1.company.steps, с историей), результат проверки страниц —
   record.legalCheckV1. Новых миграций нет.
   Расширение: добавьте юрисдикцию в G2L_JURISDICTIONS и её требования в
   поле jur нужных пунктов G2L_ITEMS. */
const G2L_SERVICE_ID = "company-safety";
const G2L_SCOPE_STEP = "legal_scope";
const G2L_AI_ID = "legal_ai";
const G2L_DEFAULT = Object.freeze(["ru"]);
const G2L_JURISDICTIONS = Object.freeze([
  { id: "ru", label: "Россия", laws: "152-ФЗ «О персональных данных», Закон «О защите прав потребителей», 38-ФЗ «О рекламе»" },
  { id: "eu", label: "Европейский союз", laws: "GDPR, Директива ePrivacy 2002/58/EC, Директивы 2011/83/EU и 2000/31/EC" },
  { id: "ge", label: "Грузия", laws: "Закон «О защите персональных данных», Закон «О защите прав потребителей»" },
  { id: "other", label: "Другая юрисдикция", laws: "Базовый набор документов, требования сверяются с местным законом вручную" },
]);
const G2L_SOURCES = Object.freeze({
  pd152: GURU_LEGAL_PD,
  consumerRu: GURU_LEGAL_CONSUMER,
  retailRu: GURU_LEGAL_RETAIL,
  ads38: "https://www.consultant.ru/document/cons_doc_LAW_58968/",
  rkn: "https://pd.rkn.gov.ru/",
  gdpr: "https://eur-lex.europa.eu/eli/reg/2016/679/oj",
  eprivacy: "https://eur-lex.europa.eu/eli/dir/2002/58/oj",
  consumerEu: "https://eur-lex.europa.eu/eli/dir/2011/83/oj",
  ecommerceEu: "https://eur-lex.europa.eu/eli/dir/2000/31/oj",
  georgia: "https://matsne.gov.ge/",
});
const G2L_MARKERS = Object.freeze({
  pd: "упоминание персональных данных", operator: "оператор или контролёр данных",
  company: "наименование организации или ИП", inn: "ИНН", ogrn: "ОГРН или ОГРНИП",
  regno: "регистрационный или налоговый номер", email: "email", phone: "телефон", address: "адрес",
  purposes: "цели обработки", rights: "права субъекта данных", retention: "срок хранения или обработки",
  cookies: "cookie и сервисы аналитики", law152: "ссылка на 152-ФЗ", consent: "текст согласия",
  withdraw: "порядок отзыва согласия", legal_basis: "правовые основания обработки",
  recipients: "получатели или передача третьим лицам", complaint: "право на жалобу в надзорный орган",
  offer: "условия договора или оферты", price: "цена", payment: "порядок оплаты",
  delivery: "доставка или сроки исполнения", returns: "возврат", period: "срок возврата",
  site_rules: "правила пользования сайтом или платформой", user_duties: "права и обязанности сторон",
  moderation_rules: "порядок модерации или мониторинга", user_appeals: "порядок рассмотрения обращений",
  days14: "срок отказа 14 дней", withdrawal_right: "право на отказ от договора", refund: "возврат денег",
});
const G2L_AUDIT_CARDS = Object.freeze({
  company_details: "card-27", privacy: "card-29", data_consent: "card-37",
  offer: "card-28", returns: "card-28", delivery: "card-28", payment: "card-28",
});
const G2L_ITEMS = Object.freeze([
  { id: "legal_privacy", kind: "page", page: "privacy", name: "Политика обработки персональных данных",
    title: "Проверьте полноту политики обработки данных", jur: {
      ru: { law: "152-ФЗ, ч. 2 ст. 18.1: публичный доступ к политике, в том числе со страниц, на которых собираются данные", source: G2L_SOURCES.pd152,
        markers: ["operator", "pd", "purposes", "rights", "retention", "law152"] },
      eu: { law: "GDPR, ст. 13: сведения для субъекта данных при сборе", source: G2L_SOURCES.gdpr,
        markers: ["operator", "email", "purposes", "legal_basis", "recipients", "retention", "rights", "complaint"] },
      ge: { law: "Закон Грузии «О защите персональных данных»: информирование субъекта данных", source: G2L_SOURCES.georgia,
        markers: ["operator", "email", "purposes", "legal_basis", "rights", "retention"] },
      other: { law: "Базовые сведения политики конфиденциальности", markers: ["operator", "email", "purposes", "rights"] } } },
  { id: "legal_consent_doc", kind: "page", page: "data_consent", name: "Согласие на обработку персональных данных",
    title: "Проверьте согласие на обработку персональных данных", jur: {
      ru: { law: "152-ФЗ, ст. 9: согласие конкретное, информированное и сознательное; с 1 сентября 2025 года — отдельный документ", source: G2L_SOURCES.pd152,
        markers: ["consent", "operator", "pd", "purposes", "retention", "withdraw"] } } },
  { id: "legal_details", kind: "page", page: "company_details", name: "Реквизиты компании",
    title: "Проверьте реквизиты продавца или исполнителя", jur: {
      ru: { law: "Закон «О защите прав потребителей», ст. 9 и 26.1: наименование, адрес, регистрационные данные продавца", source: G2L_SOURCES.consumerRu,
        markers: ["company", "inn", "ogrn", "address", "email", "phone"] },
      eu: { law: "Директива 2000/31/EC, ст. 5: наименование, адрес, email, регистрационный и налоговый номер", source: G2L_SOURCES.ecommerceEu,
        markers: ["company", "address", "email", "regno"] },
      ge: { law: "Закон Грузии «О защите прав потребителей»: сведения о продавце до заключения договора", source: G2L_SOURCES.georgia,
        markers: ["company", "regno", "address", "email", "phone"] },
      other: { law: "Базовые сведения о продавце", markers: ["company", "address", "email"] } } },
  { id: "legal_offer", kind: "page", page: "offer", name: "Публичная оферта",
    title: "Проверьте оферту или условия договора", jur: {
      ru: { law: "ГК РФ, ст. 437 и Правила № 657: доступ к условиям оферты до заключения дистанционного розничного договора", source: G2L_SOURCES.retailRu,
        markers: ["offer"] },
      eu: { law: "Директива 2011/83/EU, ст. 6: информация до заключения дистанционного договора", source: G2L_SOURCES.consumerEu,
        markers: ["offer", "price", "payment", "delivery", "withdrawal_right"] },
      ge: { law: "Закон Грузии «О защите прав потребителей»: информация до заключения дистанционного договора", source: G2L_SOURCES.georgia,
        markers: ["offer", "price", "payment", "delivery"] },
      other: { law: "Базовые условия продажи", markers: ["offer", "price", "payment"] } } },
  { id: "legal_user_agreement", kind: "page", page: "user_agreement", name: "Пользовательское соглашение",
    title: "Проверьте опубликованные правила использования", jur: { ru: {} } },
  { id: "legal_returns", kind: "page", page: "returns", name: "Условия возврата",
    title: "Проверьте условия возврата", jur: {
      ru: { law: "Закон «О защите прав потребителей», ст. 26.1: отказ от товара до передачи и в течение 7 дней после неё", source: G2L_SOURCES.consumerRu,
        markers: ["returns", "period", "refund"] },
      eu: { law: "Директива 2011/83/EU, ст. 9–11: право отказа 14 дней и порядок отказа", source: G2L_SOURCES.consumerEu,
        markers: ["withdrawal_right", "days14", "refund"] },
      ge: { law: "Закон Грузии «О защите прав потребителей»: отказ от дистанционного договора", source: G2L_SOURCES.georgia,
        markers: ["returns", "period", "refund"] },
      other: { law: "Базовые условия возврата", markers: ["returns", "period"] } } },
  { id: "legal_payment", kind: "page", page: "payment", name: "Оплата",
    title: "Проверьте цену и способы оплаты", jur: {
      ru: { law: "Закон «О защите прав потребителей», ст. 10 и 16.1: сведения о цене и оплате до заключения договора", source: G2L_SOURCES.consumerRu,
        markers: ["price", "payment"] } } },
  { id: "legal_delivery", kind: "page", page: "delivery", name: "Доставка и гарантии",
    title: "Проверьте условия доставки", jur: {
      ru: { law: "Закон «О защите прав потребителей», ст. 26.1 и Правила № 657: условия доставки дистанционно проданного товара", source: G2L_SOURCES.retailRu,
        markers: ["delivery"] },
      eu: { law: "Директива 2011/83/EU, ст. 6: способ оплаты, доставки и срок исполнения", source: G2L_SOURCES.consumerEu,
        markers: ["delivery", "payment"] },
      ge: { law: "Закон Грузии «О защите прав потребителей»: условия оплаты и исполнения", source: G2L_SOURCES.georgia,
        markers: ["delivery", "payment"] },
      other: { law: "Базовые условия доставки и оплаты", markers: ["delivery", "payment"] } } },
  { id: "legal_cookie", kind: "cookie", name: "Cookie-баннер с согласием",
    title: "Проверьте согласие на обработку данных через cookie", jur: {
      ru: { law: "152-ФЗ, ст. 6 и 9: когда для инструментов выбрано основание «согласие», проверьте его получение до начала такой обработки", source: G2L_SOURCES.pd152 },
      eu: { law: "Директива ePrivacy, ст. 5(3): согласие до установки необязательных cookie, отказ так же доступен, как согласие", source: G2L_SOURCES.eprivacy },
      ge: { law: "Закон Грузии «О защите персональных данных»: прозрачное основание обработки данных посетителей", source: G2L_SOURCES.georgia },
      other: { law: "Уведомление о cookie по местным требованиям" } } },
  { id: "legal_rkn", kind: "manual", title: "Проверьте уведомление Роскомнадзора об обработке данных",
    check: "Компания есть в реестре операторов персональных данных, сведения в уведомлении совпадают с сайтом и формами.",
    action: { label: "Открыть реестр операторов", href: G2L_SOURCES.rkn }, jur: {
      ru: { law: "152-ФЗ, ст. 22: уведомление уполномоченного органа до начала обработки", source: G2L_SOURCES.rkn } } },
  { id: "legal_localization", kind: "manual", title: "Проверьте, где хранятся заявки с персональными данными",
    check: "Первичная запись и хранение данных граждан РФ из форм выполняются в базах на территории РФ: CRM, почта, хранилище заявок.",
    action: { label: "Открыть систему заявок в «Приёме заявок»", serviceId: "company-leads", stepId: "system" }, jur: {
      ru: { law: "152-ФЗ, ч. 5 ст. 18: базы данных граждан РФ находятся на территории РФ", source: G2L_SOURCES.pd152 } } },
  { id: "legal_ads", kind: "manual", title: "Проверьте маркировку интернет-рекламы",
    check: "Каждое объявление помечено «Реклама», содержит сведения о рекламодателе и токен erid. Данные переданы через оператора рекламных данных.",
    action: { label: "Открыть блок «Яндекс Директ»", serviceId: "company-yandex-direct" }, jur: {
      ru: { law: "38-ФЗ «О рекламе», ст. 18.1: маркировка интернет-рекламы и учёт в ЕРИР", source: G2L_SOURCES.ads38 } } },
  { id: "legal_eu_processors", kind: "manual", title: "Проверьте договоры с обработчиками данных",
    check: "С сервисами форм, CRM, почты и аналитики заключены договоры обработки данных. Для передачи за пределы ЕЭЗ есть основание.",
    action: { label: "Открыть систему заявок в «Приёме заявок»", serviceId: "company-leads", stepId: "system" }, jur: {
      eu: { law: "GDPR, ст. 28 и 44–49: договор с обработчиком, передача за пределы ЕЭЗ", source: G2L_SOURCES.gdpr } } },
  { id: "legal_other_review", kind: "manual", title: "Сверьте документы с местным законодательством",
    check: "Юрист или ответственный сверил документы сайта с требованиями страны: персональные данные, права потребителей, реклама.",
    action: { label: "Открыть поле URL политики в Gate 0", source: { key: "F", gateId: "gate-0", cardId: "card-7", itemId: "privacy", field: "url" } }, jur: {
      other: { law: "Требования выбранной страны к сайту, документам и рекламе" } } },
]);
const G2L_ITEM_IDS = new Set(G2L_ITEMS.map((item) => item.id));
const G2L_GROUPS = Object.freeze([
  { title: "Применимое законодательство", steps: [G2L_SCOPE_STEP] },
  { title: "Защита сайта", steps: ["https", "policy", "consent"] },
  { title: "Документы и сведения", steps: G2L_ITEMS.filter((item) => item.kind !== "manual").map((item) => item.id) },
  { title: "Обязанности по закону", steps: G2L_ITEMS.filter((item) => item.kind === "manual").map((item) => item.id) },
  { title: "Проверка формы", steps: ["spam", "test"] },
]);
let g2LegalFormOnly = 0;
let g2LegalPending = null;
const g2LegalUi = { error: "", projectId: "" };

function g2LegalConfig() { return G2_SERVICE_BLOCK_CONFIGS.get(G2L_SERVICE_ID) || null; }
function g2LegalRecord(workspace = state) {
  const config = g2LegalConfig();
  return config ? g2ServiceBlockRecord(config, "", false, workspace) : null;
}
function g2LegalJurisdiction(id) { return G2L_JURISDICTIONS.find((item) => item.id === id) || null; }
function g2LegalExplicit(workspace = state) {
  const saved = g2LegalRecord(workspace)?.steps?.[G2L_SCOPE_STEP];
  if (saved?.result !== "done") return null;
  const ids = String(saved.params?.value || "").split(",").map((id) => id.trim()).filter((id) => g2LegalJurisdiction(id));
  return ids.length ? [...new Set(ids)] : null;
}
function g2LegalSelected(workspace = state) { return g2LegalExplicit(workspace) || [...G2L_DEFAULT]; }
function g2LegalKey(url) {
  try { const parsed = new URL(String(url || "").trim()); parsed.hash = ""; return parsed.href; } catch { return ""; }
}
function g2LegalHttps(url) {
  try { return new URL(String(url || "").trim()).protocol === "https:"; } catch { return false; }
}
function g2LegalHost(url) {
  try { return new URL(url).hostname.replace(/^www\./, "").toLowerCase(); } catch { return ""; }
}
function g2LegalHome(workspace = state) { return String(g2wCompanyValue("homeUrl", workspace) || "").trim(); }
function g2LegalSameHost(url, workspace = state) {
  const home = g2LegalHost(g2LegalHome(workspace));
  return Boolean(home) && g2LegalHost(url) === home;
}
function g2LegalRule(id, workspace = state) {
  return deriveLegalPages(workspace).rows.find(row => row.id === id);
}
function g2LegalPageUrl(item, workspace = state) {
  const rule = g2LegalRule(item.page, workspace);
  return item.page === "user_agreement" && !rule?.placement ? "" : String(rule?.url || "").trim();
}
function g2LegalRequirements(item, workspace = state) {
  const ruleId = item.kind === "cookie" ? "cookie_banner" : item.page;
  const rule = ruleId ? g2LegalRule(ruleId, workspace) : null;
  const cookiePlanned = item.kind === "cookie" && g2LegalCookieCard(workspace)?.cookieV130?.planV1?.actionModel;
  if (item.page === "user_agreement") {
    if (rule?.decision !== "required" || !g2LegalSelected(workspace).includes("ru")) return [];
    const result = [];
    if (rule.mode === "digital_platform" || rule.mode === "both")
      result.push({ jur: "ru", law: "289-ФЗ, п. 1 ч. 1 ст. 4: обеспечьте свободный и открытый доступ к правилам пользования цифровой платформой",
        source: GURU_SITE_RULES_PLATFORM, markers: ["site_rules"] });
    if (rule.mode === "social_network" || rule.mode === "both")
      result.push({ jur: "ru", law: "149-ФЗ, ч. 1–3 ст. 10.6: опубликуйте правила на русском языке в открытом доступе. Сверьте права и обязанности сторон, требования к публикациям, порядок мониторинга и рассмотрения обращений в срок до 30 календарных дней",
        source: GURU_SITE_RULES_SOCIAL, markers: ["site_rules", "user_duties", "moderation_rules", "user_appeals"] });
    return result;
  }
  const privacy = item.id === "legal_rkn" || item.id === "legal_localization" || item.id === "legal_eu_processors"
    ? g2LegalRule("privacy", workspace) : null;
  return g2LegalSelected(workspace).filter(id => item.jur[id] && privacy?.needed !== false &&
    (id !== "ru" || rule?.needed !== false || cookiePlanned)).map(id => {
    const entry = item.jur[id];
    if (id === "ru" && item.page === "delivery" && rule?.mode !== "distance_retail")
      return { jur: id, law: "Условия доставки по договору: согласуйте способ, срок и место передачи товара", markers: ["delivery"] };
    if (id === "ru" && item.page === "offer" && rule?.mode !== "distance_retail")
      return { jur: id, law: "ГК РФ, ст. 437: проверьте общие условия публичного предложения и способ их принятия", markers: ["offer"] };
    if (id === "ru" && item.id === "legal_privacy" && g2LegalRule("cookie_banner", workspace)?.decision === "required")
      return { jur: id, ...entry, markers: [...entry.markers, "cookies"] };
    if (id === "ru" && item.page === "returns" && rule?.mode === "services")
      return { jur: id, law: "Закон «О защите прав потребителей», ст. 32: право отказаться от договора оказания услуг с оплатой фактических расходов исполнителя", source: G2L_SOURCES.consumerRu, markers: ["withdrawal_right"] };
    if (id === "ru" && item.page === "returns" && rule?.mode === "goods_services")
      return { jur: id, ...entry, law: entry.law + ". Для услуг действует ст. 32: право отказаться от договора с оплатой фактических расходов исполнителя",
        markers: [...entry.markers, "withdrawal_right"] };
    return { jur: id, ...entry };
  });
}
function g2LegalVisible(item, workspace = state) {
  return g2LegalRequirements(item, workspace).length > 0;
}
function g2LegalHasPolicy(workspace = state) {
  return g2LegalRule("privacy", workspace)?.needed !== false || g2LegalSelected(workspace).some(id => id !== "ru");
}
function g2LegalPendingQuestion(workspace = state) {
  return g2LegalSelected(workspace).includes("ru") ? deriveLegalPages(workspace).questions.find(question => question.blocking && !question.filled) : null;
}
function g2LegalServiceContract(item, workspace = state) {
  return item.page === "returns" && g2LegalSelected(workspace).every(id => id === "ru") &&
    g2LegalRule("returns", workspace)?.mode === "services";
}
function g2LegalVisibleIds(workspace = state) {
  return G2L_ITEMS.filter((item) => g2LegalVisible(item, workspace)).map((item) => item.id);
}
function g2LegalFieldSource(page, workspace = state) {
  const rule = page === "user_agreement" ? g2LegalRule(page, workspace) : null;
  if (rule && !rule.placement)
    return { key: "F", gateId: "gate-0", cardId: "card-7", itemId: rule.questionKey, field: "legal-answer" };
  return { key: "F", gateId: "gate-0", cardId: "card-7", itemId: rule?.urlId || page, field: "url" };
}
function g2LegalCookieCard(workspace = state) {
  return workspace?.gates?.find((gate) => gate.id === "gate-1")?.cards?.find((card) => card.id === "card-35") || null;
}

// Pure verdict: reads GURU data and the saved page check, never writes.
function g2LegalVerdict(item, workspace = state) {
  const requirements = g2LegalRequirements(item, workspace);
  const saved = g2LegalRecord(workspace)?.steps?.[item.id];
  if (item.kind === "manual") {
    const ready = saved?.result === "done";
    return { ready, requirements, result: ready ? "Отмечено как проверенное." : "Не отмечено. Проверьте и нажмите «Готово»." };
  }
  if (item.kind === "cookie") {
    const card = g2LegalCookieCard(workspace);
    const plan = card ? cookieV130Plan(card, workspace) : null;
    const audit = plan?.approval ? cookieV130Audit(card, workspace, plan) : null;
    const ready = audit?.status === "ready";
    const result = audit?.reason || (card ? "Согласуйте требования к баннеру в Gate 1."
      : `Карточка «Cookie-баннер» в ${guruGateLabel("gate-1")} не найдена.`);
    return { ready, requirements, result, plan, audit, manual: saved?.result === "done", card };
  }
  const markers = [...new Set(requirements.flatMap((entry) => entry.markers || []))];
  const url = g2LegalPageUrl(item, workspace);
  const key = g2LegalKey(url);
  const serviceContract = !url && g2LegalServiceContract(item, workspace);
  const check = key ? g2LegalRecord(workspace)?.legalCheckV1?.pages?.[key] || null : null;
  const agreement = item.page === "user_agreement" ? g2LegalRule(item.page, workspace) : null;
  const manualValue = serviceContract ? "service-contract" : agreement ? guruSiteRulesConfirmationKey(agreement) : key;
  const manual = Boolean(manualValue) && saved?.result === "done" && saved.params?.value === manualValue;
  const legal = check?.legal && typeof check.legal === "object" ? check.legal : null;
  const found = legal ? markers.filter((id) => legal[id] === true) : [];
  const missing = markers.filter((id) => !found.includes(id));
  const sameHost = g2LegalSameHost(url, workspace);
  let code = "ready", result = "";
  if (serviceContract) {
    if (!manual) code = "service_contract";
    result = manual ? "Право на отказ от договора подтверждено вручную." : "Проверьте право на отказ в договоре с клиентом или укажите страницу с условиями.";
  } else if (agreement && !agreement.placement) {
    code = "no_url"; result = "Укажите, где опубликованы обязательные правила.";
  } else if (!url) { code = "no_url"; result = `URL страницы «${item.name}» не указан в Платформе ${guruGateLabel("gate-0")}.`; }
  else if (!g2LegalHttps(url)) { code = "not_https"; result = "Адрес страницы должен начинаться с https://."; }
  else if (manual) result = "Сведения подтверждены вручную для текущего адреса.";
  else if (!sameHost) { code = "other_host"; result = "Страница на другом домене. Автоматическая проверка проверяет только домен сайта из Паспорта. Сверьте сведения и подтвердите вручную."; }
  else if (!check || (check.available && !legal)) { code = "unchecked"; result = "Страница ещё не проверялась."; }
  else if (!check.available && !check.code) { code = "no_answer"; result = "Ответ страницы не получен: сеть или время ожидания. Повторите проверку."; }
  else if (!check.available) { code = "unavailable"; result = `Страница не открылась (HTTP ${check.code}). Проверьте адрес и публикацию.`; }
  else if (missing.length) { code = "incomplete"; result = `Найдено ${found.length} из ${markers.length}. Не найдено: ${missing.map((id) => G2L_MARKERS[id]).join(", ")}.`; }
  else if (agreement) {
    code = "manual_review";
    result = "Страница открывается, найдены признаки правил. Сверьте содержание и открытый доступ, затем подтвердите проверку.";
  } else result = `Страница открывается, найдены все обязательные сведения: ${markers.length}.`;
  return { ready: code === "ready", state: code, result, requirements, markers, found, missing, url, key, check, manual, manualValue, serviceContract, sameHost };
}

function g2LegalGuideLink(link, config = g2LegalConfig()) {
  if (link?.serviceId && !G2_SERVICE_BLOCK_CONFIGS.has(link.serviceId)) return "";
  return config ? g2ServiceBlockGuideLink(config, link) : "";
}
function g2LegalRunButton(label = "Проверить страницы") {
  const busy = Boolean(g2LegalPending);
  const disabled = busy || g2LegalCheckPending || !g2LegalHttps(g2LegalHome()) || !g2wCanEdit(g2wDef("safety"), "");
  return `<button type="button" class="g2sb-auto" data-g2l-run ${disabled ? "disabled" : ""}>${busy ? "Проверяется…" : escapeHtml(label)}</button>`;
}
function g2LegalAuditButton(cardId, label) {
  return `<button type="button" class="small-btn" data-open-audit-page="${escapeAttr(cardId)}">${escapeHtml(label)}</button>`;
}
function g2LegalPageCardId(item, workspace = state) {
  if (item.page === "user_agreement" && g2LegalRule(item.page, workspace)?.placement === "offer") return "card-legal-offer";
  if (typeof GATE1_LEGAL_AUDIT_CARDS !== "undefined") {
    const id = GATE1_LEGAL_AUDIT_CARDS[item.page];
    if (id && workspace?.gates?.find(gate => gate.id === "gate-1")?.cards?.some(card => card.id === id)) return id;
  }
  return item.kind === "cookie" ? "card-35" : G2L_AUDIT_CARDS[item.page] || "";
}
// Direct link to the page card inside GURU (Gate 1), opened by the existing data-open-audit-page handler.
function g2LegalPageLink(item, workspace = state) {
  const cardId = g2LegalPageCardId(item, workspace);
  const card = cardId ? workspace?.gates?.find((gate) => gate.id === "gate-1")?.cards?.find((entry) => entry.id === cardId) : null;
  if (!card) return "";
  const raw = String((typeof guruPageCardTitleV2 === "function" ? guruPageCardTitleV2(card) : card.title) || item.name || "").trim();
  const title = raw === raw.toUpperCase() ? raw.charAt(0) + raw.slice(1).toLowerCase() : raw;
  return `<a class="g2l-page-link" href="${escapeAttr(g2SourceHrefV267({ gateId: "gate-1" }))}" data-open-audit-page="${escapeAttr(cardId)}">«${escapeHtml(title)}» в ${escapeHtml(guruGateLabel("gate-1"))}</a>`;
}
function g2LegalPagesHtml(item, workspace = state) {
  const page = g2LegalPageLink(item, workspace);
  const field = item.kind === "page"
    ? g2LegalGuideLink({ label: `URL «${item.name}» в Платформе ${guruGateLabel("gate-0")}`, source: g2LegalFieldSource(item.page, workspace) }) : "";
  const parts = [page ? `<span>Страница в GURU:</span> ${page}` : "", field ? `<span>Адрес:</span> ${field}` : ""].filter(Boolean);
  return parts.length ? `<p class="g2l-pages" data-g2l-pages>${parts.join(" · ")}</p>` : "";
}
function g2LegalExternal(href, label) {
  const safe = g2ServiceBlockSafeHref(href);
  return safe ? `<a class="g2sb-help" href="${escapeAttr(safe)}" target="_blank" rel="noopener noreferrer">${escapeHtml(label)} ↗</a>` : "";
}
function g2LegalLawsHtml(requirements) {
  return `<ul class="g2l-laws">${requirements.map((entry) => `<li><strong>${escapeHtml(g2LegalJurisdiction(entry.jur)?.label || entry.jur)}.</strong> ${escapeHtml(entry.law)}${entry.source ? ` ${g2LegalExternal(entry.source, "Источник")}` : ""}</li>`).join("")}</ul>`;
}
function g2LegalAction(item, verdict) {
  if (verdict.ready) return "";
  if (item.kind === "manual") return item.action.href ? g2LegalExternal(item.action.href, item.action.label) : g2LegalGuideLink(item.action);
  if (item.kind === "cookie") return verdict.audit?.next !== "restart" ? cookieV130NextAction(verdict.audit || { next: "" }) : "";
  const field = (label) => g2LegalGuideLink({ label, source: g2LegalFieldSource(item.page) });
  if (verdict.state === "service_contract") return field("Указать URL, если условия опубликованы");
  if (verdict.state === "no_url") return field(item.page === "user_agreement" && !g2LegalRule(item.page)?.placement
    ? "Указать, где опубликованы правила" : `Указать URL в ${guruGateLabel("gate-0")}`);
  if (verdict.state === "not_https" || verdict.state === "unavailable") return field(`Исправить URL в ${guruGateLabel("gate-0")}`);
  if (verdict.state === "unchecked") return g2LegalRunButton();
  if (verdict.state === "no_answer") return g2LegalRunButton("Повторить проверку");
  if (verdict.state === "manual_review") return g2LegalExternal(verdict.url, "Открыть правила и сверить");
  return g2LegalExternal(verdict.url, verdict.state === "other_host" ? "Открыть страницу и сверить" : "Открыть страницу и дополнить документ");
}
function g2LegalDetailsHtml(item, verdict) {
  const parts = [`<h6>Требования</h6>${g2LegalLawsHtml(verdict.requirements)}`];
  if (item.kind === "page") {
    const checked = verdict.check?.checkedAt ? new Date(verdict.check.checkedAt).toLocaleString("ru-RU") : "не проверялась";
    parts.push(`<h6>Проверка страницы</h6><p>Адрес: ${verdict.url ? escapeHtml(verdict.url) : "не указан"}. Проверка: ${escapeHtml(checked)}${verdict.check ? `, ответ ${verdict.check.available ? "получен" : `не получен${verdict.check.code ? ` (HTTP ${verdict.check.code})` : ""}`}` : ""}.</p>`);
    if (verdict.markers.length) parts.push(`<ul class="g2l-markers">${verdict.markers.map((id) => `<li data-g2l-marker="${escapeAttr(id)}" data-found="${verdict.found.includes(id)}">${verdict.found.includes(id) ? "✓" : "—"} ${escapeHtml(G2L_MARKERS[id])}</li>`).join("")}</ul>`);
    parts.push(`<p class="g2l-note">Проверяется исходный HTML опубликованной страницы. Текст, который подгружают скрипты, не учитывается. Признаки показывают наличие сведений, но не заменяют юридическую оценку.</p>`);
    const actions = [verdict.url && g2LegalSameHost(verdict.url) ? g2LegalRunButton("Повторить проверку") : "",
      (verdict.serviceContract || (verdict.key && g2LegalHttps(verdict.url))) ? `<button type="button" data-g2l-confirm="${escapeAttr(item.id)}" data-g2l-value="${verdict.manual ? "pending" : "done"}">${verdict.manual ? "Снять ручное подтверждение" : verdict.serviceContract ? "Право на отказ указано в договоре" : "Сведения есть, подтвердить вручную"}</button>` : ""].filter(Boolean).join("");
    if (actions) parts.push(`<div class="g2mu-actions">${actions}</div>`);
  } else if (item.kind === "cookie") {
    if (verdict.manual)
      parts.push(`<div class="g2mu-actions"><button type="button" data-g2l-confirm="${escapeAttr(item.id)}" data-g2l-value="pending">Снять прежнее ручное подтверждение</button></div>`);
  } else {
    parts.push(`<h6>Что проверить</h6><p>${escapeHtml(item.check)}</p>`);
  }
  return parts.join("");
}
function g2LegalCookiePlanHtml(plan) {
  if (!plan?.approval) return "";
  const mode = plan.mode === "none" ? "Без баннера · только необходимые cookie"
    : COOKIE_V130_MODELS.find(([key]) => key === plan.mode)?.[1];
  const labels = { heading: "Заголовок", intro: "Уведомление", accept: "Принятие", reject: "Отказ",
    settings: "Настройки", policy: "Подпись ссылки на политику" };
  const config = plan.config && !plan.legacy ? plan.config : null;
  const text = config
    ? [...COOKIE_T972_WIDGET_FIELDS, COOKIE_T972_REOPEN_FIELD].map(([key, label]) => [label, config.text[key]])
    : plan.text.map(([key, value]) => [labels[key], value]);
  return `<details class="g2l-details" data-ui-keeper-key="cookie-approved-plan"><summary>Согласовано в Gate 1</summary>
    <p>${escapeHtml(mode)} · ${escapeHtml(COOKIE_V130_ZONES.find(([key]) => key === plan.zone)?.[1])}</p>
    ${plan.legacy ? "<p>Прежнее согласование охватывает тексты баннера.</p>" : ""}
    ${text.length ? `<dl>${text.map(([label, value]) => `<dt>${escapeHtml(label)}</dt><dd>${escapeHtml(value)}</dd>`).join("")}</dl>` : ""}
    ${config ? `<h6>Категории</h6><dl>${config.categories.filter(c => c.enabled).map(c =>
      `<dt>${escapeHtml(c.title)}</dt><dd>${escapeHtml(c.description)}</dd>`).join("")}</dl>
      <p>Постоянный виджет ${config.widgetAlways ? "включён" : "выключен"}. Ссылка для повторного открытия <code>${escapeHtml(config.reopenUrl)}</code>.</p>` : ""}
    ${plan.mode !== "none" ? plan.documents.map((doc, index) => `<p>${g2LegalExternal(doc.url, !index && config?.policy || doc.name)}</p>`).join("") : ""}
  </details>`;
}

function g2LegalItemHtml(item, workspace = state) {
  const verdict = g2LegalVerdict(item, workspace);
  const error = !verdict.ready && verdict.state === "unchecked" && g2LegalUi.error && g2LegalUi.projectId === activeProjectId
    ? `<p class="g2l-error" role="alert">${escapeHtml(g2LegalUi.error)}</p>` : "";
  const action = g2LegalAction(item, verdict);
  const cookie = item.kind === "cookie" && verdict.card ? g2LegalCookiePlanHtml(verdict.plan) +
    cookieV130FieldsHtml(verdict.card, verdict.plan, g2wCanEdit(g2wDef("safety"), "")) : "";
  return `<div class="g2l-verdict" data-g2l-item="${escapeAttr(item.id)}" data-g2l-verdict="${verdict.ready ? "ready" : "not_ready"}">
    ${g2LegalPagesHtml(item, workspace)}<p class="g2l-result" data-g2l-result>${escapeHtml(verdict.result)}</p>${error}
    ${action ? `<div class="g2mu-actions g2l-action">${action}</div>` : ""}
    ${cookie}
    <details class="g2l-details" data-ui-keeper-key="${escapeAttr(`g2l:details:${item.id}`)}"><summary>Подробности</summary>${g2LegalDetailsHtml(item, verdict)}</details></div>`;
}
function g2LegalScopeHtml(workspace = state) {
  const selected = g2LegalSelected(workspace);
  const explicit = Boolean(g2LegalExplicit(workspace));
  const editable = g2wCanEdit(g2wDef("safety"), "");
  const question = g2LegalPendingQuestion(workspace);
  const agreement = selected.includes("ru") ? g2LegalRule("user_agreement", workspace) : null;
  const hidden = G2L_ITEMS.filter(item => item.page !== "user_agreement" && selected.some(id => item.jur[id]) && !g2LegalVisible(item, workspace));
  return `<div class="g2l-verdict" data-g2l-item="${G2L_SCOPE_STEP}" data-g2l-verdict="${explicit && !question ? "ready" : "not_ready"}">
    <fieldset class="g2l-chips" data-g2l-scope><legend>Применимое законодательство</legend>${G2L_JURISDICTIONS.map((entry) =>
      `<label class="g2l-chip" title="${escapeAttr(entry.laws)}"><input type="checkbox" data-g2l-jurisdiction="${escapeAttr(entry.id)}" ${selected.includes(entry.id) ? "checked" : ""} ${editable ? "" : "disabled"}><span>${escapeHtml(entry.label)}</span></label>`).join("")}
      ${explicit ? "" : `<button type="button" class="btn secondary" data-g2l-scope-confirm ${editable ? "" : "disabled"}>Подтвердить</button>`}</fieldset>
    <p class="g2l-result" data-g2l-result>${escapeHtml(explicit ? selected.map((id) => g2LegalJurisdiction(id).laws).join("; ") + "."
      : "Пока применяется Россия. Отметьте страны, где работает сайт и находятся клиенты, и нажмите «Подтвердить».")}</p>
    ${question ? `<p class="g2l-note">Уточните условия проекта. ${guruLegalProjectLink(question.label, question.key)}</p>` : ""}
    ${agreement ? `<p class="g2l-note" data-g2l-agreement-scope>Пользовательское соглашение · ${escapeHtml(agreement.label)}. ${guruLegalProjectLink("Открыть условия использования сайта", agreement.questionKey)}</p>` : ""}
    ${hidden.length ? `<p class="g2l-note">Не требуется по ответам в Платформе ${escapeHtml(guruGateLabel("gate-0"))}: ${hidden.map((item) => g2LegalPageLink(item, workspace) || escapeHtml(item.name || item.title)).join(", ")}.</p>` : ""}
  </div>`;
}

function g2LegalGuide(item) {
  if (item.page === "user_agreement") return [
    { text: "Укажите в Платформе, где опубликованы правила. Используйте адрес существующего документа или оферты.", links: [
      { label: "Открыть поле в Gate 0", source: g2LegalFieldSource(item.page) },
    ] },
    { text: "Запустите «Проверить страницы». Проверьте, что правила можно открыть без регистрации и платы." },
    { text: "Сверьте документ с перечисленными требованиями. В «Подробностях» нажмите «Сведения есть, подтвердить вручную»." },
  ];
  if (item.kind === "page") return [
    { text: `Откройте поле URL «${item.name}» в Платформе. Укажите адрес страницы или раздела, где доступны нужные сведения.`, links: [{ label: `Открыть поле в ${guruGateLabel("gate-0")}`, source: g2LegalFieldSource(item.page) }] },
    { text: "Нажмите «Проверить страницы». GURU откроет опубликованные адреса и найдёт в HTML обязательные сведения для выбранного законодательства." },
    { text: "Если сведений не хватает, дополните документ на сайте, опубликуйте его и повторите проверку. Если сведения есть, но записаны иначе, сверьте текст и подтвердите вручную в «Подробностях»." },
  ];
  if (item.kind === "cookie") return [
    { text: "Раскройте «Согласовано в Gate 1» и сверьте сценарий, текст и подписи. Ссылка на карточку требований расположена под инструкцией." },
    { text: "Выполните проверку на опубликованном сайте в приватном окне. Запишите наблюдения и доказательство в этом шаге." },
  ];
  return [
    { text: item.check, links: [item.action] },
    { text: "Если требование выполнено, нажмите «Готово». Если нет, передайте задачу ответственному и вернитесь после исправления." },
  ];
}
function g2LegalStep(item) {
  const what = ({ workspace }) => g2LegalRequirements(item, workspace)
    .map((entry) => `${g2LegalJurisdiction(entry.jur)?.label}: ${entry.law}`).join(". ") + ".";
  return {
    step_id: item.id, title: item.title, what, g2LegalItem: true,
    where: item.kind === "page" ? `${guruGateLabel("gate-0")} → «Платформа» → «Юридически обязательные страницы» → «${item.name}».`
      : item.kind === "cookie" ? "Опубликованный сайт и проверка в этом шаге." : "Документы и сервисы компании.",
    how: item.kind === "manual" ? item.check : "Результат обновляется по данным GURU и проверке опубликованной страницы.",
    source_url: ({ workspace }) => g2LegalRequirements(item, workspace).find((entry) => entry.source)?.source || "",
    resultType: item.kind === "manual" ? "checkbox" : "reference",
    pendingLabel: "Не готово",
    ...(item.kind === "cookie" ? { uiStatusResolver: ({ workspace }) => g2LegalVerdict(item, workspace).audit?.status } : {}),
    ...(item.kind === "manual" ? {} : { doneResolver: ({ workspace }) => g2LegalVerdict(item, workspace).ready }),
    customField: ({ workspace }) => g2LegalItemHtml(item, workspace),
    instructionSections: () => g2s3SequentialGuide(g2LegalGuide(item)),
  };
}

(function g2LegalRegister() {
  const base = g2LegalConfig();
  if (!base || base.steps.some((step) => step.step_id === G2L_SCOPE_STEP)) return;
  const scope = {
    step_id: G2L_SCOPE_STEP, title: "Выберите применимое законодательство",
    what: "Чек-лист строится по законам стран, где работает сайт и находятся клиенты.",
    where: "Начало блока «Юридическая защита».", how: "Выбор сохранён.",
    resultType: "reference", pendingLabel: "Не готово", g2LegalItem: true,
    doneResolver: ({ workspace }) => Boolean(g2LegalExplicit(workspace)) && !g2LegalPendingQuestion(workspace),
    customField: () => `<p class="g2l-note">Законодательство выбирается в начале блока.</p>`,
    instructionSections: () => g2s3SequentialGuide([
      { text: "Отметьте страны, где зарегистрирована компания и где находятся клиенты сайта. Можно выбрать несколько вариантов." },
      { text: "Нажмите «Подтвердить» или измените отметку. Чек-лист ниже перестроится сразу." },
      { text: "Если нужной страны нет, выберите «Другая юрисдикция»: GURU проверит базовые документы, а соответствие местному закону отметьте вручную." },
    ]),
  };
  const original = base.steps.filter((step) => !G2L_ITEM_IDS.has(step.step_id));
  const byId = new Map(original.map((step) => [step.step_id, step]));
  const legal = new Map(G2L_ITEMS.map((item) => [item.id, g2LegalStep(item)]));
  const ordered = G2L_GROUPS.flatMap((group) => group.steps).map((id) => id === G2L_SCOPE_STEP ? scope : byId.get(id) || legal.get(id)).filter(Boolean);
  for (const step of original) if (!ordered.includes(step)) ordered.push(step);
  g2ServiceBlockRegister({ ...base, steps: ordered, visibleSteps: g2LegalVisibleSteps,
    leadHtml: ({ workspace = state } = {}) => g2LegalCompactHtml(workspace),
    stepsLabel: ({ done, total }) => `Все пункты проверки · ${done} из ${total}`,
    stepGroups: G2L_GROUPS.map((group) => ({ title: group.title, steps: [...group.steps] })) });
})();

// Called by g2StepServiceConfig: the checklist follows the selected jurisdictions,
// hidden steps keep their saved answers.
function g2LegalVisibleSteps({ config, workspace = state }) {
  const visible = new Set(g2LegalVisibleIds(workspace));
  const hasPolicy = g2LegalHasPolicy(workspace);
  const steps = config.steps.filter(step => {
    if (step.step_id === G2L_SCOPE_STEP) return !g2LegalFormOnly;
    if (G2L_ITEM_IDS.has(step.step_id)) return !g2LegalFormOnly && visible.has(step.step_id);
    if (step.step_id === "policy" || step.step_id === "consent") return hasPolicy;
    return true;
  });
  let stepGroups = config.stepGroups;
  if (config.g2StepLayout && stepGroups) {
    const placed = new Set(stepGroups.flatMap((group) => group.steps || []));
    const extra = G2L_GROUPS.map((group) => ({ title: group.title, steps: group.steps.filter((id) => !placed.has(id)) }))
      .filter((group) => group.steps.length);
    const first = extra.filter((group) => group.steps.includes(G2L_SCOPE_STEP));
    stepGroups = [...first, ...stepGroups.map((group) => ({ ...group, steps: [...(group.steps || [])] })),
      ...extra.filter((group) => !first.includes(group))];
  }
  return { ...config, steps, stepGroups };
}

// The final form test does not wait for the legal documents; the block status still does.
const g2LegalPreviousCanConfirm = g2wCanConfirm;
g2wCanConfirm = function (def) {
  if (def?.id !== "safety") return g2LegalPreviousCanConfirm.apply(this, arguments);
  g2LegalFormOnly += 1;
  try { return g2LegalPreviousCanConfirm.apply(this, arguments); }
  finally { g2LegalFormOnly -= 1; }
};

// The standard block refresh updates statuses only; keep each verdict text and action current too.
function g2LegalRefreshFields(block, workspace = state) {
  for (const node of block.querySelectorAll("[data-g2l-item]")) {
    if (node.contains(document.activeElement)) continue;
    const id = node.dataset.g2lItem;
    const item = G2L_ITEMS.find((entry) => entry.id === id);
    const html = id === G2L_SCOPE_STEP ? g2LegalScopeHtml(workspace) : id === G2L_AI_ID ? g2LegalAiHtml(workspace)
      : item ? g2LegalItemHtml(item, workspace) : "";
    if (!html) continue;
    g2LegalReplaceField(node, html);
  }
}
function g2LegalReplaceField(node, html) {
  const template = document.createElement("template");
  template.innerHTML = html.trim();
  const next = template.content.firstElementChild;
  if (!next || next.isEqualNode(node)) return node;
  const openKeys = new Set([...node.querySelectorAll("details[open][data-ui-keeper-key]")]
    .map((details) => details.dataset.uiKeeperKey));
  for (const details of next.querySelectorAll("details[data-ui-keeper-key]")) {
    if (openKeys.has(details.dataset.uiKeeperKey)) details.open = true;
  }
  if (openKeys.size && next.isEqualNode(node)) return node;
  node.replaceWith(next);
  return next;
}
const g2LegalPreviousServiceRefresh = g2ServiceBlockRefresh;
g2ServiceBlockRefresh = function (block, config) {
  const result = g2LegalPreviousServiceRefresh.apply(this, arguments);
  if (config?.id === G2L_SERVICE_ID && block) {
    g2LegalRefreshFields(block);
    const summary = block.querySelector(".g2sb-steps-more > summary");
    const meter = block.querySelector(".g2u-progress");
    if (summary && meter && typeof config.stepsLabel === "function") {
      const label = config.stepsLabel({ done: meter.value, total: meter.max });
      if (summary.textContent !== label) summary.textContent = label;
    }
  }
  return result;
};

function g2LegalRerender() {
  if (typeof activeView !== "undefined" && activeView === "gate" && activeGateId === "gate-2") renderGate();
}
// Same record shape and history contract as g2ServiceBlockStore.
function g2LegalWriteStep(stepId, result, value) {
  const config = g2LegalConfig();
  if (!config || !state || !activeProjectId || !g2wCanEdit(g2wDef("safety"), "")) return false;
  g2ServiceBlockEnsureCard(config);
  const record = g2ServiceBlockRecord(config, "", true);
  if (!record) return false;
  const previous = record.steps[stepId];
  if (previous && previous.result === result && String(previous.params?.value || "") === value) return false;
  if (previous) record.history.push({ ...previous, params: { ...previous.params } });
  record.steps[stepId] = {
    step_id: stepId, scope: "company", project_id: guruV194ProjectId(), product_id: "", result,
    params: { value, ...(previous?.params?.customFields ? { customFields: previous.params.customFields } : {}) },
    verification_type: "self_reported_action", source_url: "", checked_at: new Date().toISOString(),
  };
  guruGateReadinessCache.delete("gate-2");
  g2ServiceBlockScheduleCommit(config.wizardUnitId, config.id, g2wAffectsProductReadiness(config.wizardUnitId), false);
  if (typeof nowGuideMarkWorkspaceChanged === "function") nowGuideMarkWorkspaceChanged();
  return true;
}

function g2LegalTargets(workspace = state) {
  const urls = new Set();
  for (const item of G2L_ITEMS) {
    if (item.kind !== "page" || !g2LegalVisible(item, workspace)) continue;
    const url = g2LegalPageUrl(item, workspace);
    if (g2LegalHttps(url) && g2LegalSameHost(url, workspace)) urls.add(g2LegalKey(url));
  }
  return [...urls].filter(Boolean).slice(0, 40);
}
async function g2LegalRun({ combined = false } = {}) {
  const def = g2wDef("safety");
  if (g2LegalPending || (g2LegalCheckPending && !combined) || !g2wCanEdit(def, "")) return;
  const workspace = state, projectId = activeProjectId, home = g2LegalHome(workspace), urls = g2LegalTargets(workspace);
  if (!g2LegalHttps(home) || !urls.length) {
    g2LegalUi.error = "Нет адресов для проверки: укажите https-адрес сайта в Паспорте и URL страниц в Gate 0.";
    g2LegalUi.projectId = projectId;
    g2LegalRerender();
    return;
  }
  g2LegalPending = { workspace, projectId };
  if (!combined) g2LegalRerender();
  let data = null, error = "";
  try {
    const response = await fetch("/api/gpt?mode=site-check", { method: "POST", cache: "no-store",
      headers: { "Content-Type": "application/json", "X-GURU-Site-Check": "1" },
      body: JSON.stringify({ projectId: String(projectId), kind: "pages", url: home, urls, sitemaps: [], pageOnly: true, legalTerms: true }),
      signal: AbortSignal.timeout(33000) });
    data = await response.json();
    if (!response.ok || data.version !== 1 || data.projectId !== String(projectId) || !Array.isArray(data.pages))
      throw Error(data?.message || "Проверка страниц недоступна. Повторите позже.");
  } catch (e) {
    error = e?.name === "TimeoutError" ? "Время проверки истекло. Повторите." : e?.message || "Проверка страниц недоступна.";
  }
  try {
    // A late response never writes into another project.
    if (state !== workspace || activeProjectId !== projectId) return;
    g2LegalUi.error = error;
    g2LegalUi.projectId = projectId;
    if (error) return;
    const config = g2LegalConfig();
    g2ServiceBlockEnsureCard(config, workspace);
    const record = g2ServiceBlockRecord(config, "", true, workspace);
    const store = record.legalCheckV1 && typeof record.legalCheckV1 === "object" ? record.legalCheckV1 : { version: 1, pages: {} };
    store.pages = store.pages && typeof store.pages === "object" ? store.pages : {};
    const wanted = new Set(urls);
    for (const page of data.pages) {
      const key = g2LegalKey(page?.input || page?.url);
      if (!wanted.has(key)) continue;
      store.pages[key] = {
        url: String(page.url || ""), code: Number.isInteger(page.code) ? page.code : null, available: page.available === true,
        legal: page.legal && typeof page.legal === "object"
          ? Object.fromEntries(Object.keys(G2L_MARKERS).map((id) => [id, page.legal[id] === true])) : null,
        issues: (Array.isArray(page.issues) ? page.issues : []).map((issue) => String(issue?.code || "")).filter(Boolean).slice(0, 10),
        checkedAt: String(data.checkedAt || new Date().toISOString()),
      };
    }
    store.version = 1;
    store.checkedAt = String(data.checkedAt || new Date().toISOString());
    record.legalCheckV1 = store;
    g2wSave();
    if (typeof nowGuideMarkWorkspaceChanged === "function") nowGuideMarkWorkspaceChanged();
  } finally {
    if (g2LegalPending?.workspace === workspace) g2LegalPending = null;
    if (!combined && state === workspace && activeProjectId === projectId) g2LegalRerender();
  }
}

document.addEventListener("change", (event) => {
  const input = event.target?.closest?.("[data-g2l-jurisdiction]");
  if (!input) return;
  const ids = [...input.closest("[data-g2l-scope]").querySelectorAll("[data-g2l-jurisdiction]")]
    .filter((node) => node.checked).map((node) => node.dataset.g2lJurisdiction);
  if (!ids.length) { input.checked = true; return; }
  if (g2LegalWriteStep(G2L_SCOPE_STEP, "done", ids.join(","))) g2LegalRerender();
});
document.addEventListener("click", (event) => {
  if (event.target?.closest?.("[data-g2l-run]")) { event.preventDefault(); void g2LegalRun(); return; }
  if (event.target?.closest?.("[data-g2l-scope-confirm]")) {
    event.preventDefault();
    const ids = [...document.querySelectorAll("[data-g2l-scope] [data-g2l-jurisdiction]")]
      .filter((node) => node.checked).map((node) => node.dataset.g2lJurisdiction);
    if (ids.length && g2LegalWriteStep(G2L_SCOPE_STEP, "done", ids.join(","))) g2LegalRerender();
    return;
  }
  const confirm = event.target?.closest?.("[data-g2l-confirm]");
  if (!confirm) return;
  event.preventDefault();
  const item = G2L_ITEMS.find((entry) => entry.id === confirm.dataset.g2lConfirm);
  if (!item) return;
  const verdict = g2LegalVerdict(item);
  const value = item.kind === "page" ? verdict.manualValue : "manual";
  if (!value || item.kind === "cookie" && confirm.dataset.g2lValue === "done") return;
  if (g2LegalWriteStep(item.id, confirm.dataset.g2lValue === "done" ? "done" : "pending", value)) g2LegalRerender();
});


/* «ИИ»: черновик юридического заключения по текстам юридических страниц GURU
   (строки страниц Gate 1) для выбранного законодательства. Существующий механизм
   GPT (guruGptRequest → /__guru-gpt-fill, gate0_improve, domain legal_compliance).
   Заключение — черновик: статусы чек-листа не меняются, факты не дополняются.
   Хранение — record.legalAiV1 { draft, confirmed, history } в записи блока. */
const G2L_AI_ROW_FIELDS = Object.freeze([["h1", "Заголовок H1"], ["title", "Title"], ["description", "Описание"],
  ["body", "Текст страницы"], ["offer", "Предложение"], ["finalCta", "Финальный призыв"]]);
const G2L_AI_VERDICTS = Object.freeze({ compliant: "Соответствует", partial: "Соответствует частично",
  non_compliant: "Не соответствует", insufficient_data: "Недостаточно данных" });
const G2L_AI_PAGE_VERDICTS = Object.freeze({ complete: "Обязательные положения есть", incomplete: "Есть пропуски или ошибки",
  absent: "Текста страницы нет в GURU", unclear: "Нужна ручная сверка" });
let g2LegalAiPending = null;
const g2LegalAiUi = { error: "", projectId: "" };

function g2LegalAiCardTitle(card, fallback) {
  const raw = String((typeof guruPageCardTitleV2 === "function" ? guruPageCardTitleV2(card) : card?.title) || fallback || "").trim();
  return raw === raw.toUpperCase() ? raw.charAt(0) + raw.slice(1).toLowerCase() : raw;
}
function g2LegalAiSources(cardId, row) {
  if (!row) return [];
  const own = G2L_AI_ROW_FIELDS.map(([key, label]) => ({ id: `${cardId}:${key}`, label, text: String(row[key] || "").trim() }));
  const context = Object.entries(row.contextFields && typeof row.contextFields === "object" ? row.contextFields : {})
    .filter(([, value]) => typeof value === "string").map(([key, value]) => ({ id: `${cardId}:context:${key}`, label: key, text: value.trim() }));
  return [...own, ...context].filter((source) => source.text).map((source) => ({ ...source, text: source.text.slice(0, 6000) })).slice(0, 30);
}
// Pure: reads GURU data only.
function g2LegalAiPayload(workspace = state) {
  const gate1 = workspace?.gates?.find((gate) => gate.id === "gate-1");
  const pages = new Map();
  for (const item of G2L_ITEMS) {
    if (item.kind !== "page" || !g2LegalVisible(item, workspace)) continue;
    let cardId = g2LegalPageCardId(item, workspace);
    let card = cardId ? gate1?.cards?.find((entry) => entry.id === cardId) : null;
    let sources = g2LegalAiSources(cardId, card?.pageRows?.[0]);
    // Older projects may keep the terms on the delivery page. A blank new
    // editor must not change the sources or invalidate an existing review.
    const sharedAgreement = item.page === "offer" && g2LegalRule("user_agreement", workspace)?.placement === "offer";
    if (item.page !== "user_agreement" && !sharedAgreement && G2L_AUDIT_CARDS[item.page] !== cardId) {
      sources = sources.filter(source => !/__(?:mode|result|proof)$/.test(source.id));
      const hasText = sources.some(source => source.id === `${cardId}:body` ||
        source.id.startsWith(`${cardId}:context:legal_${item.page}_`));
      if (!hasText) {
        cardId = G2L_AUDIT_CARDS[item.page];
        card = gate1?.cards?.find((entry) => entry.id === cardId);
        sources = g2LegalAiSources(cardId, card?.pageRows?.[0]);
      }
    }
    if (item.page === "user_agreement" || sharedAgreement)
      sources = sources.filter(source => !/__(?:mode|result|proof)$/.test(source.id));
    const key = card ? cardId : `platform:${item.page}`;
    if (!pages.has(key)) pages.set(key, { id: key, name: card ? g2LegalAiCardTitle(card, item.name) : item.name, urls: [],
      requirements: [], auto: { found: [], missing: [] }, sources });
    const page = pages.get(key), verdict = g2LegalVerdict(item, workspace);
    if (verdict.url && !page.urls.includes(verdict.url)) page.urls.push(verdict.url);
    for (const entry of verdict.requirements) page.requirements.push({ document: item.name,
      jurisdiction: g2LegalJurisdiction(entry.jur)?.label || entry.jur, law: entry.law, required: (entry.markers || []).map((id) => G2L_MARKERS[id]) });
    if (verdict.check?.legal) {
      for (const id of verdict.found) if (!page.auto.found.includes(G2L_MARKERS[id])) page.auto.found.push(G2L_MARKERS[id]);
      for (const id of verdict.missing) if (!page.auto.missing.includes(G2L_MARKERS[id])) page.auto.missing.push(G2L_MARKERS[id]);
    }
  }
  const contacts = gate1?.cards?.find((card) => card.id === "card-27")?.pageRows?.[0]?.contextFields || {};
  const facts = [["name", "Название проекта", workspace?.project?.name], ["website", "Сайт", g2LegalHome(workspace)],
    ...Object.entries(contacts).map(([key, value]) => [`contacts:${key}`, `Контакты · ${key}`, value])]
    .filter(([, , value]) => typeof value === "string" && value.trim())
    .map(([id, label, value]) => ({ id: `fact:${id}`, label, text: value.trim().slice(0, 600) }));
  return { projectId: String(workspace?.project?.id || activeProjectId || ""),
    jurisdictions: g2LegalSelected(workspace).map((id) => { const entry = g2LegalJurisdiction(id); return { id, label: entry.label, laws: entry.laws }; }),
    pages: [...pages.values()], facts };
}
function g2LegalAiFingerprint(payload) {
  const text = JSON.stringify(payload);
  let first = 5381, second = 2166136261;
  for (let index = 0; index < text.length; index++) {
    const code = text.charCodeAt(index);
    first = (Math.imul(first, 33) + code) >>> 0;
    second = Math.imul(second ^ code, 16777619) >>> 0;
  }
  return `${text.length}:${first.toString(36)}:${second.toString(36)}`;
}
function g2LegalAiStore(workspace = state) { return g2LegalRecord(workspace)?.legalAiV1 || null; }
function g2LegalAiDate(value) { const date = new Date(value); return Number.isFinite(date.getTime()) ? date.toLocaleString("ru-RU") : ""; }

function g2LegalAiPageHtml(page, payload, workspace) {
  const source = payload.pages.find((entry) => entry.id === page.page_id);
  const cardId = workspace?.gates?.find((gate) => gate.id === "gate-1")?.cards
    ?.some((card) => card.id === page.page_id) ? page.page_id : "";
  const name = escapeHtml(source?.name || page.page_id);
  const link = cardId ? `<a class="g2l-page-link" href="${escapeAttr(g2SourceHrefV267({ gateId: "gate-1" }))}" data-open-audit-page="${escapeAttr(cardId)}">«${name}» в ${escapeHtml(guruGateLabel("gate-1"))}</a>` : `«${name}»`;
  const list = (items, render) => items?.length ? `<ul>${items.map(render).join("")}</ul>` : "";
  const criteria = Array.isArray(page.criteria) ? page.criteria : [];
  const by = (status) => criteria.filter((item) => item.status === status);
  const law = (item) => item.law ? ` (${escapeHtml(item.law)})` : "";
  const quote = (item) => item.quote ? ` Цитата: «${escapeHtml(item.quote)}»` : "";
  return `<li data-g2l-ai-page="${escapeAttr(page.page_id)}" data-g2l-ai-verdict="${escapeAttr(page.verdict)}"><strong>${link}</strong> · ${escapeHtml(G2L_AI_PAGE_VERDICTS[page.verdict] || page.verdict)}
    ${criteria.length ? `<p>Контрольные критерии: есть ${by("present").length} из ${criteria.length}.</p>` : ""}
    ${by("missing").length || page.extra_missing?.length ? `<p>Нет обязательных положений:</p>${list([...by("missing").map((item) => `${escapeHtml(item.criterion)}${law(item)}`), ...(page.extra_missing || []).map((item) => `${escapeHtml(item.text)}${law(item)}`)], (html) => `<li>${html}</li>`)}` : ""}
    ${by("unclear").length ? `<p>Не удалось подтвердить по тексту:</p>${list(by("unclear"), (item) => `<li>${escapeHtml(item.criterion)}${law(item)}</li>`)}` : ""}
    ${page.errors?.length ? `<p>Ошибки в тексте:</p>${list(page.errors, (error) => `<li>${escapeHtml(error.text)}${law(error)}.${quote(error)}</li>`)}` : ""}
    ${page.verdict === "absent" ? `<p>Заполните страницу в ${escapeHtml(guruGateLabel("gate-1"))} и запустите проверку снова.</p>` : ""}</li>`;
}
function g2LegalAiProgressHtml(progress) {
  return guruGptProgressBarHtml(progress) + guruGptProgressLines(progress).map((line) => `<p>${escapeHtml(line)}</p>`).join("");
}

function g2LegalAiHtml(workspace = state) { return g2LegalReportHtml(workspace); }

// A draft result updates this panel, preserving the unfinished manual form and other open controls.
function g2LegalAiPanels() {
  const selector = `[data-g2l-item="${G2L_AI_ID}"]`;
  const cached = guruGateViewCache.get("gate-2");
  const detached = cached && cached.projectId === activeProjectId ? cached.fragment.querySelector(selector) : null;
  return [document.querySelector(selector), detached].filter(Boolean);
}

function g2LegalAiRefresh() {
  for (const node of g2LegalAiPanels()) {
    const active = document.activeElement;
    const focus = node.contains(active);
    const disclosure = focus ? active.closest("details[data-ui-keeper-key]") : null;
    const next = g2LegalReplaceField(node, g2LegalAiHtml());
    if (!focus || node === next) continue;
    const summary = disclosure ? [...next.querySelectorAll("details[data-ui-keeper-key]")]
      .find((details) => details.dataset.uiKeeperKey === disclosure.dataset.uiKeeperKey)?.querySelector("summary") : null;
    const confirm = active.matches("[data-g2l-ai-confirm]") ? next.querySelector("[data-g2l-ai-confirm]") : null;
    (summary || confirm || next.querySelector("[data-gpt-request-cancel]") ||
      next.querySelector("[data-g2l-check]:enabled") || next.querySelector("[data-g2l-result]"))?.focus({ preventScroll: true });
  }
}

function g2LegalAiWrite(change) {
  const config = g2LegalConfig();
  if (!config || !state || !activeProjectId || !g2wCanEdit(g2wDef("safety"), "")) return false;
  g2ServiceBlockEnsureCard(config);
  const record = g2ServiceBlockRecord(config, "", true);
  if (!record) return false;
  const store = record.legalAiV1 && typeof record.legalAiV1 === "object" ? record.legalAiV1 : { draft: null, confirmed: null, history: [] };
  store.history = Array.isArray(store.history) ? store.history : [];
  if (!change(store)) return false;
  store.history = store.history.slice(-20);
  record.legalAiV1 = store;
  guruGateReadinessCache.delete("gate-2");
  g2ServiceBlockScheduleCommit(config.wizardUnitId, config.id, false, false);
  return true;
}
async function g2LegalAiRun() {
  if (g2LegalAiPending || typeof guruGptRequest !== "function" || !g2wCanEdit(g2wDef("safety"), "")) return;
  const workspace = state, projectId = activeProjectId, payload = g2LegalAiPayload(workspace), fingerprint = g2LegalAiFingerprint(payload);
  if (!payload.pages.length) return;
  const serialized = JSON.stringify(payload);
  const pending = { workspace, projectId, job: "", progress: null };
  g2LegalAiPending = pending;
  g2LegalAiUi.error = "";
  let stopProgress;
  let result = null, error = "";
  try {
    result = await guruGptRequest({ mode: "gate0_improve", domain: "legal_compliance", project: payload },
      { onStart: ({ job }) => {
        pending.job = job;
        g2LegalAiRefresh();
        stopProgress = guruGptOnProgress((progress) => {
          if (progress?.job !== job) return;
          pending.progress = progress;
          if (state !== workspace || activeProjectId !== projectId) return;
          const html = g2LegalAiProgressHtml(progress);
          for (const panel of g2LegalAiPanels()) {
            const box = panel.querySelector("[data-g2l-ai-progress]");
            if (box) box.innerHTML = html;
          }
        });
      } });
    if (result?.legal_profile !== 2 || !Array.isArray(result.pages))
      throw Error("Сервер ИИ не поддерживает юридическую проверку. Перезапустите локальный сервер после обновления GURU.");
  } catch (e) {
    error = e?.name === "AbortError" ? "Проверка отменена." : e?.message || "ИИ недоступен. Повторите позже.";
  }
  try {
    // A late answer never writes into another project or over changed pages.
    if (state !== workspace || activeProjectId !== projectId) return;
    g2LegalAiUi.projectId = projectId;
    g2LegalAiUi.error = error;
    if (error) return;
    if (JSON.stringify(g2LegalAiPayload(workspace)) !== serialized) {
      g2LegalAiUi.error = "Данные страниц изменились во время проверки. Запустите ИИ снова.";
      return;
    }
    // Quotes come back as offsets into the texts sent from this page: shown verbatim, never from model text.
    const texts = new Map(payload.pages.flatMap((page) => page.sources.map((item) => [item.id, { page: page.id, text: item.text }])));
    const cite = (pageId, item) => {
      const source = texts.get(String(item?.source_id || "")), start = Number(item?.start), length = Number(item?.length);
      if (!source || source.page !== pageId || !Number.isInteger(start) || !Number.isInteger(length) || start < 0 || length < 1 || start + length > source.text.length) return null;
      return { source_id: String(item.source_id), quote: source.text.slice(start, start + length) };
    };
    const pages = result.pages.filter((page) => payload.pages.some((entry) => entry.id === page?.page_id)).map((page) => ({
      page_id: page.page_id, verdict: G2L_AI_PAGE_VERDICTS[page.verdict] ? page.verdict : "unclear",
      criteria: (page.criteria || []).slice(0, 40).map((item) => {
        const proof = item.status === "present" ? cite(page.page_id, item.evidence) : null;
        return { criterion: String(item.criterion || ""), law: String(item.law || ""), document: String(item.document || ""),
          status: item.status === "present" && !proof ? "unclear" : ["present", "missing", "unclear"].includes(item.status) ? item.status : "unclear",
          ...(proof || {}), ...(item.reason ? { reason: String(item.reason) } : {}) };
      }),
      extra_missing: (page.extra_missing || []).slice(0, 8).map((item) => ({ law: String(item.law || ""), text: String(item.text || "") })),
      errors: (page.errors || []).map((item) => { const proof = cite(page.page_id, item);
        return proof ? { text: String(item.text || ""), law: String(item.law || ""), ...proof } : null; }).filter(Boolean).slice(0, 10),
    }));
    g2LegalAiWrite((store) => {
      if (store.draft) store.history.push({ ...store.draft, kind: "draft" });
      store.draft = { at: new Date().toISOString(), fingerprint, jurisdictions: payload.jurisdictions.map((entry) => entry.id),
        verdict: G2L_AI_VERDICTS[result.verdict] ? result.verdict : "insufficient_data", summary: String(result.summary || ""), pages,
        questions: (result.questions || []).map((question) => ({ question: String(question.question || ""), why: String(question.why || "") })).slice(0, 5),
        model_used: result.model_used !== false, source: result.model_used === false ? "Правила GURU без модели" : "GPT (Codex) · черновик" };
      return true;
    });
    if (typeof nowGuideMarkWorkspaceChanged === "function") nowGuideMarkWorkspaceChanged();
  } finally {
    stopProgress?.();
    if (g2LegalAiPending === pending) g2LegalAiPending = null;
    g2LegalAiRefresh();
  }
}
function g2LegalAiConfirm(value) {
  const payload = g2LegalAiPayload(state), fingerprint = g2LegalAiFingerprint(payload);
  return g2LegalAiWrite((store) => {
    if (!store.draft || store.draft.fingerprint !== fingerprint) return false;
    if (store.confirmed) store.history.push({ ...store.confirmed, kind: "confirmed" });
    store.confirmed = value === "done" ? { ...store.draft, confirmed_at: new Date().toISOString(), project_id: guruV194ProjectId() } : null;
    return true;
  });
}
document.addEventListener("click", (event) => {
  if (event.target?.closest?.("[data-g2l-ai]")) { event.preventDefault(); void g2LegalAiRun(); return; }
  const confirm = event.target?.closest?.("[data-g2l-ai-confirm]");
  if (!confirm) return;
  event.preventDefault();
  if (g2LegalAiConfirm(confirm.dataset.g2lAiConfirm)) g2LegalAiRefresh();
});

/* Компактный вид «Юридическая защита · Компания»: законодательство, что проверяет ИИ,
   одна кнопка «ИИ» и итог «проблема · где · что сделать · основание». Прежние пункты,
   их ID, ручные отметки и история не меняются и доступны в свёрнутом списке. */
const G2L_SITE_SERVICES = Object.freeze({
  metrika: { name: "Яндекс Метрика", pattern: /метрик|metrika/i },
  vk: { name: "пиксель VK", pattern: /\bvk\b|вконтакт|\bвк\b|top\.mail|mail\.ru/i },
  google: { name: "Google Analytics", pattern: /google/i },
  meta: { name: "пиксель Meta", pattern: /\bmeta\b|facebook/i },
  tilda: { name: "Tilda (сайт и заявки из форм)", pattern: /tilda|тильд/i },
  uploadcare: { name: "Uploadcare (файлы из форм)", pattern: /uploadcare/i },
  google_fonts: { name: "Google Fonts", pattern: /google/i },
  recaptcha: { name: "Google reCAPTCHA", pattern: /google|recaptcha/i },
  jivo: { name: "JivoSite", pattern: /jivo|живо/i },
  youtube: { name: "YouTube", pattern: /youtube|google/i },
});
const G2L_TRACKERS = Object.freeze(["metrika", "vk", "google", "meta"]);
const G2L_RISK = Object.freeze({ high: ["problem", "Высокий риск"], medium: ["in_progress", "Средний риск"], low: ["not_started", "Низкий риск"] });
let g2LegalCheckPending = null;
const g2LegalCheckUi = { errors: [], projectId: "" };

function g2LegalPlatformFixed(id, workspace = state) {
  const card = workspace?.gates?.find((gate) => gate.id === "gate-0")?.cards?.find(isMegaMarketingCard);
  return String(card?.megaMarketing?.platformV2?.urlsV1?.fixed?.[id] || "").trim();
}
function g2LegalSiteTargets(workspace = state) {
  return [g2LegalHome(workspace), g2LegalPlatformFixed("contacts", workspace)]
    .filter((url) => g2LegalHttps(url) && g2LegalSameHost(url, workspace)).map(g2LegalKey)
    .filter((url, index, list) => url && list.indexOf(url) === index);
}
function g2LegalItemByPage(page) { return G2L_ITEMS.find((item) => item.page === page) || null; }

// Forms, counters and third-party services of the published site. Writes only legalCheckV1.site.
async function g2LegalSiteRun(workspace, projectId) {
  const home = g2LegalHome(workspace), urls = g2LegalSiteTargets(workspace);
  if (!g2LegalHttps(home) || !urls.length) return "Укажите https-адрес сайта в Паспорте проекта.";
  let data;
  try {
    const response = await fetch("/api/gpt?mode=site-check", { method: "POST", cache: "no-store",
      headers: { "Content-Type": "application/json", "X-GURU-Site-Check": "1" },
      body: JSON.stringify({ projectId: String(projectId), kind: "pages", url: home, urls, sitemaps: [], pageOnly: true, cookieSignals: true }),
      signal: AbortSignal.timeout(33000) });
    data = await response.json();
    if (!response.ok || data.version !== 1 || data.projectId !== String(projectId) || !Array.isArray(data.pages))
      throw Error(data?.message || "Проверка сайта недоступна. Повторите позже.");
  } catch (e) {
    return e?.name === "TimeoutError" ? "Время проверки сайта истекло. Повторите." : e?.message || "Проверка сайта недоступна.";
  }
  if (state !== workspace || activeProjectId !== projectId) return "";
  const config = g2LegalConfig();
  g2ServiceBlockEnsureCard(config, workspace);
  const record = g2ServiceBlockRecord(config, "", true, workspace);
  const store = record.legalCheckV1 && typeof record.legalCheckV1 === "object" ? record.legalCheckV1 : { version: 1, pages: {} };
  const list = (value, limit) => (Array.isArray(value) ? value : []).map(String).slice(0, limit);
  const count = (value) => Number.isInteger(value) && value >= 0 ? value : 0;
  const matched = data.pages.filter((page) => urls.includes(g2LegalKey(page?.input || page?.url)));
  if (!matched.length) return "Сайт не вернул данные для проверки. Повторите позже.";
  store.site = { checkedAt: String(data.checkedAt || new Date().toISOString()),
    pages: matched.map((page) => {
      const cookie = page.facts?.cookie || {}, forms = cookie.forms || {};
      return { url: String(page.url || page.input || ""), code: Number.isInteger(page.code) ? page.code : null, available: page.available === true,
        banners: list(cookie.banners, 6), integrations: list(cookie.integrations, 10), external: list(cookie.external, 12),
        webvisor: cookie.webvisor === true, gated: count(cookie.gated), unmarked: count(cookie.unmarked),
        deferred: typeof cookie.runtime?.deferred === "boolean" ? cookie.runtime.deferred : null,
        forms: { total: count(forms.total), personal: count(forms.personal), consent: count(forms.consent),
          preChecked: count(forms.preChecked), bare: count(forms.bare), links: list(forms.links, 10) } };
    }) };
  store.version = 1;
  record.legalCheckV1 = store;
  g2wSave();
  return "";
}

function g2LegalRefreshChecklist() {
  const selector = '[data-g2sb-id="company-safety"]';
  const config = g2LegalConfig();
  const cached = guruGateViewCache.get("gate-2");
  const detached = cached?.projectId === activeProjectId ? cached.fragment.querySelector(selector) : null;
  for (const block of [document.querySelector(selector), detached]) {
    if (block) g2ServiceBlockRefresh(block, config, "");
  }
}

// One button: site signals → published legal pages → AI review of the GURU texts.
async function g2LegalCheckAll() {
  if (g2LegalCheckPending || g2LegalPending || g2LegalAiPending || !g2wCanEdit(g2wDef("safety"), "")) return;
  const workspace = state, projectId = activeProjectId;
  const alive = () => state === workspace && activeProjectId === projectId;
  const pending = { workspace, projectId, stage: "site" };
  const errors = [];
  g2LegalCheckPending = pending;
  g2LegalUi.error = "";
  g2LegalAiUi.error = "";
  try {
    g2LegalAiRefresh();
    g2LegalRefreshChecklist();
    const siteError = await g2LegalSiteRun(workspace, projectId);
    if (siteError) errors.push(siteError);
    if (!alive()) return;
    if (g2LegalTargets(workspace).length) {
      pending.stage = "pages";
      g2LegalAiRefresh();
      // site-check accepts one request per 1.5 s.
      await new Promise((resolve) => setTimeout(resolve, 1600));
      if (!alive()) return;
      await g2LegalRun({ combined: true });
      if (g2LegalUi.error) errors.push(g2LegalUi.error);
    }
    if (!alive()) return;
    if (g2LegalAiPayload(workspace).pages.length) {
      pending.stage = "ai";
      g2LegalAiRefresh();
      await g2LegalAiRun();
      if (g2LegalAiUi.error) errors.push(g2LegalAiUi.error);
    }
  } finally {
    if (g2LegalCheckPending === pending) g2LegalCheckPending = null;
    if (alive()) {
      g2LegalCheckUi.errors = [...new Set(errors)];
      g2LegalCheckUi.projectId = projectId;
      g2LegalUi.error = "";
      g2LegalAiUi.error = "";
      if (typeof nowGuideMarkWorkspaceChanged === "function") nowGuideMarkWorkspaceChanged();
    }
    g2LegalAiRefresh();
    if (alive()) g2LegalRefreshChecklist();
  }
}

// Pure: findings from saved checks and the current AI draft.
function g2LegalFindings(workspace = state) {
  const selected = g2LegalSelected(workspace), ru = selected.includes("ru"), eu = selected.includes("eu");
  const record = g2LegalRecord(workspace), site = record?.legalCheckV1?.site || null;
  const pages = Array.isArray(site?.pages) ? site.pages : [];
  const problems = [], manual = [], ok = [];
  const add = (risk, title, where, fix, basis = "") => problems.push({ risk, title, where, fix, basis });
  const law = (ruText, euText) => [ru && ruText, eu && euText].filter(Boolean).join("; ");
  const siteLink = (url) => /^https?:\/\//i.test(String(url || "")) ? `<a href="${escapeAttr(url)}" target="_blank" rel="noopener noreferrer">${escapeHtml(url.replace(/^https?:\/\//, ""))} ↗</a>` : "";
  const privacy = g2LegalItemByPage("privacy"), consent = g2LegalItemByPage("data_consent");
  const privacyWhere = [privacy && g2LegalPageLink(privacy, workspace), siteLink(privacy ? g2LegalPageUrl(privacy, workspace) : "")].filter(Boolean).join(" · ")
    || "Политика обработки персональных данных";
  const payload = g2LegalAiPayload(workspace);
  const policyText = payload.pages.filter((page) => page.requirements.some((entry) => entry.document === privacy?.name))
    .flatMap((page) => page.sources.map((source) => source.text)).join("\n");
  const names = (ids) => ids.map((id) => G2L_SITE_SERVICES[id]?.name || id).join(", ");

  if (site) {
    const home = pages[0];
    if (home && !home.available) add("high", home.code ? `Сайт не открылся при проверке (HTTP ${home.code})` : "Сайт не ответил при проверке",
      siteLink(home.url), "Проверьте адрес сайта в Паспорте и публикацию, затем нажмите «ИИ» снова.");
    const preChecked = pages.filter((page) => page.forms?.preChecked);
    if (preChecked.length) add("high",
      `Галочка согласия на обработку данных стоит заранее: форм ${preChecked.reduce((sum, page) => sum + page.forms.preChecked, 0)}`,
      preChecked.map((page) => siteLink(page.url)).join(", "),
      "В настройках каждой формы выключите отметку по умолчанию у чекбокса согласия. Посетитель должен поставить галочку сам.",
      law("152-ФЗ, ч. 1 ст. 9: согласие конкретное, информированное и сознательное", "GDPR, ст. 4(11) и 7: заранее отмеченная галочка не является согласием"));
    else if (pages.some((page) => page.forms?.consent)) ok.push("Галочки согласия в формах не стоят заранее.");
    const needConsent = consent && g2LegalVisible(consent, workspace);
    const bare = pages.filter((page) => page.forms?.bare);
    if (needConsent && bare.length) add("high", `Форма с телефоном или email без чекбокса согласия на обработку данных: форм ${bare.reduce((sum, page) => sum + page.forms.bare, 0)}`,
      bare.map((page) => siteLink(page.url)).join(", "),
      "Добавьте в форму обязательный чекбокс согласия без отметки по умолчанию и ссылку на документ согласия. Если согласие оформлено иначе, сверьте форму вручную.",
      law("152-ФЗ, ч. 1 ст. 9: согласие оформляется отдельно от других документов", "GDPR, ст. 7: согласие нужно получить до обработки"));
    const known = new Set(G2L_ITEMS.filter((item) => item.kind === "page").map((item) => g2LegalKey(g2LegalPageUrl(item, workspace))).filter(Boolean));
    const consentUrl = consent ? g2LegalPageUrl(consent, workspace) : "";
    const target = consentUrl || (privacy ? g2LegalPageUrl(privacy, workspace) : "");
    const wrong = [...new Set(pages.flatMap((page) => page.forms?.links || []))]
      .filter((link) => g2LegalSameHost(link, workspace) && !known.has(g2LegalKey(link)));
    if (known.size && wrong.length) add("medium", "Ссылка в форме ведёт на адрес, которого нет среди юридических документов в Платформе",
      wrong.map(siteLink).join(", "),
      target ? `Откройте ссылку. Если документ не открывается или это не согласие, замените ссылку в форме на ${target}.` : "Укажите в форме ссылку на документ согласия, опубликованный на сайте.",
      law("152-ФЗ, ч. 1 ст. 9: согласие должно быть информированным", "GDPR, ст. 7(2): условия согласия доступны до его получения"));

    const integrations = [...new Set(pages.flatMap((page) => page.integrations || []))];
    const external = [...new Set(pages.flatMap((page) => page.external || []))];
    const trackers = integrations.filter((id) => G2L_TRACKERS.includes(id));
    const homeLink = siteLink(home?.url || "");
    if (trackers.length) {
      const banner = pages.some((page) => page.banners?.length);
      const deferred = pages.map((page) => page.deferred).find((value) => typeof value === "boolean");
      const unmarked = pages.some((page) => page.unmarked > 0);
      const basis = law("152-ФЗ, ст. 6 и 9: обработка данных посетителей по согласию", "ePrivacy, ст. 5(3): согласие до установки необязательных cookie");
      if (!banner && external.includes("tilda")) add("high", `Счётчики работают без баннера согласия: ${names(trackers)}`, homeLink,
        "Добавьте баннер согласия на cookie и запускайте счётчики только после «Принять». Требования — в карточке «Cookie-баннер» Gate 1.", basis);
      else if (!banner) add("low", `GURU не нашёл баннер согласия на cookie, а счётчики подключены: ${names(trackers)}`, homeLink,
        "Откройте сайт в приватном окне: до «Принять» счётчики не должны загружаться. Если баннера нет, добавьте его по карточке «Cookie-баннер» Gate 1.", basis);
      else if (deferred === false) add("high", `Счётчики запускаются до согласия посетителя: ${names(trackers)}`, homeLink,
        "В настройках баннера отметьте скрипты счётчиков как аналитические, чтобы они запускались только после «Принять».", basis);
      else if (deferred === true || !unmarked && pages.some((page) => page.gated > 0)) ok.push(`Счётчики ждут согласия посетителя: ${names(trackers)}.`);
      else add("low", "Не удалось подтвердить, что счётчики ждут согласия", homeLink,
        "Откройте сайт в приватном окне и убедитесь, что Метрика и пиксели не загружаются до «Принять».", basis);
    }
    if (pages.some((page) => page.webvisor)) {
      if (!policyText) add("low", "Вебвизор записывает действия посетителей: проверьте, что политика об этом сообщает", privacyWhere,
        "Заполните текст политики в GURU и нажмите «ИИ» снова, либо сверьте политику вручную.");
      else if (!/вебвизор|webvisor|запис\S* (?:действ|сеанс|сесси)/i.test(policyText)) add("medium",
        "Вебвизор записывает действия посетителей, включая ввод в формы, а политика об этом не сообщает", privacyWhere,
        "Добавьте в политику: «Яндекс Метрика с Вебвизором записывает действия посетителя на сайте». Или отключите в счётчике запись содержимого полей форм.",
        law("152-ФЗ, ч. 2 ст. 5: данные собираются только для заявленных целей", "GDPR, ст. 13: информирование о целях обработки"));
    }
    const shared = [...trackers, ...external].filter((id) => G2L_SITE_SERVICES[id]);
    if (shared.length && policyText) {
      const missing = shared.filter((id) => !G2L_SITE_SERVICES[id].pattern.test(policyText));
      if (missing.length) add("medium", `Политика не называет сервисы, которые получают данные посетителей: ${names(missing)}`, privacyWhere,
        `Добавьте в политику раздел «Кому передаются данные»: ${names(missing)}. Для каждого сервиса укажите цель и состав данных.`,
        law("152-ФЗ, ч. 3 ст. 6 и ст. 18.1: поручение обработки и содержание политики", "GDPR, ст. 13(1)(e) и 28: получатели и обработчики данных"));
      else ok.push("Политика называет сервисы, которые получают данные посетителей.");
    }
    if (external.includes("google_fonts") && (ru || eu)) add("medium", "Шрифты загружаются с серверов Google и передают IP-адрес посетителя до согласия", homeLink,
      "Подключите шрифты с собственного домена сайта вместо fonts.googleapis.com.",
      law("152-ФЗ, ст. 12: трансграничная передача данных требует уведомления Роскомнадзора", "GDPR, ст. 6 и 44: передача IP-адреса без правового основания"));
    if (external.includes("uploadcare") && (ru || eu)) add("medium", "Файлы из формы загружаются в сервис Uploadcare", homeLink,
      "Выясните, где сервис хранит файлы. Если за пределами страны — уведомите надзорный орган о трансграничной передаче и укажите сервис в политике, либо уберите загрузку файлов из формы.",
      law("152-ФЗ, ст. 12 и ч. 5 ст. 18: трансграничная передача и хранение данных граждан РФ", "GDPR, ст. 28 и 44: обработчик и передача за пределы ЕЭЗ"));
  }

  for (const item of G2L_ITEMS) {
    if (!g2LegalVisible(item, workspace)) continue;
    const verdict = g2LegalVerdict(item, workspace);
    const basis = verdict.requirements.map((entry) => entry.law).filter(Boolean).join("; ");
    if (item.kind === "manual" || verdict.state === "service_contract" || verdict.state === "manual_review" || verdict.state === "other_host") {
      if (verdict.ready || verdict.manual) { ok.push(`${item.title}: отмечено.`); continue; }
      manual.push({ item, text: item.kind === "manual" ? item.check : verdict.result, basis });
      continue;
    }
    if (item.kind === "cookie") {
      if (verdict.ready) ok.push("Cookie-баннер соответствует требованиям Gate 1.");
      else manual.push({ item, text: verdict.result, basis, cardId: verdict.card?.id || "" });
      continue;
    }
    const where = [g2LegalPageLink(item, workspace), siteLink(verdict.url)].filter(Boolean).join(" · ")
      || g2LegalGuideLink({ label: `Открыть поле «${item.name}» в ${guruGateLabel("gate-0")}`, source: g2LegalFieldSource(item.page, workspace) });
    if (verdict.state === "no_url") add("high", `Нет страницы «${item.name}»`, where,
      `Опубликуйте документ на сайте и укажите его адрес в Платформе ${guruGateLabel("gate-0")}.`, basis);
    else if (verdict.state === "not_https") add("medium", `Страница «${item.name}» открывается без https`, where, "Укажите адрес с https:// и опубликуйте страницу по защищённому адресу.", basis);
    else if (verdict.state === "unavailable") add("high", `Страница «${item.name}» не открывается (HTTP ${verdict.check?.code})`, where,
      "Проверьте адрес в Платформе и публикацию страницы.", basis);
    else if (verdict.state === "no_answer") add("low", `Страница «${item.name}» не ответила при проверке`, where, "Нажмите «ИИ» ещё раз.", basis);
    else if (verdict.state === "incomplete") add("medium", `«${item.name}»: на опубликованной странице не найдены обязательные сведения`, where,
      `Добавьте в документ: ${verdict.missing.map((id) => G2L_MARKERS[id]).join(", ")}.`, basis);
    else if (verdict.ready) ok.push(`«${item.name}» опубликован, обязательные сведения найдены.`);
  }

  const store = g2LegalAiStore(workspace), draft = store?.draft || null;
  const current = Boolean(draft && draft.fingerprint === g2LegalAiFingerprint(payload));
  if (current) for (const page of draft.pages || []) {
    const source = payload.pages.find((entry) => entry.id === page.page_id);
    const name = source?.name || page.page_id;
    const cardId = String(page.page_id || "").startsWith("card-") ? page.page_id : "";
    const where = cardId ? `<a class="g2l-page-link" href="${escapeAttr(g2SourceHrefV267({ gateId: "gate-1" }))}" data-open-audit-page="${escapeAttr(cardId)}">«${escapeHtml(name)}» в ${escapeHtml(guruGateLabel("gate-1"))}</a>` : escapeHtml(name);
    const criteria = Array.isArray(page.criteria) ? page.criteria : [];
    const missing = [...criteria.filter((item) => item.status === "missing").map((item) => item.criterion),
      ...(page.extra_missing || []).map((item) => item.text)].filter(Boolean);
    const laws = [...new Set([...criteria.filter((item) => item.status === "missing").map((item) => item.law),
      ...(page.extra_missing || []).map((item) => item.law)].filter(Boolean))].join("; ");
    if (page.verdict === "absent") add("medium", `Текста «${name}» нет в GURU: ИИ не может проверить содержание`, where,
      `Заполните страницу в ${guruGateLabel("gate-1")} тем же текстом, что на сайте, и нажмите «ИИ» снова.`, laws);
    else if (missing.length) add("medium", `«${name}»: нет обязательных положений (${missing.length})`, where, `Добавьте в документ: ${missing.join("; ")}.`, laws);
    for (const error of page.errors || []) add("medium", `«${name}»: ${error.text}`, where, `Исправьте фрагмент: «${error.quote}».`, error.law || "");
    const unclear = criteria.filter((item) => item.status === "unclear");
    if (page.verdict !== "absent" && unclear.length) add("low", `«${name}»: ИИ не подтвердил по тексту положений: ${unclear.length}`, where,
      `Сверьте вручную: ${unclear.map((item) => item.criterion).join("; ")}.`, [...new Set(unclear.map((item) => item.law))].join("; "));
    if (page.verdict === "complete" && !(page.errors || []).length) ok.push(`«${name}»: обязательные положения есть (ИИ).`);
  }
  const order = { high: 0, medium: 1, low: 2 };
  problems.sort((first, second) => order[first.risk] - order[second.risk]);
  return { problems, manual, ok, site, draft, current, questions: current ? draft.questions || [] : [] };
}

function g2LegalWhatHtml(workspace = state) {
  const selected = g2LegalSelected(workspace);
  const docs = G2L_ITEMS.filter((item) => item.kind === "page" && g2LegalVisible(item, workspace)).map((item) => item.name.toLowerCase());
  const duties = G2L_ITEMS.filter((item) => item.kind === "manual" && g2LegalVisible(item, workspace));
  const laws = selected.map((id) => g2LegalJurisdiction(id)?.laws).filter(Boolean).join("; ");
  const lines = [
    docs.length ? `Документы: ${docs.join(", ")} — опубликованы ли на сайте и есть ли обязательные положения (${laws}).` : "",
    "Формы заявок: галочка согласия не стоит заранее, ссылки ведут на опубликованные согласие и политику.",
    "Cookie и счётчики: Метрика и пиксели ждут согласия, Вебвизор и сервисы названы в политике.",
    "Внешние сервисы: шрифты, загрузка файлов, чаты и видео, которые передают данные посетителей третьим лицам.",
    duties.length ? `Вне сайта GURU не видит, отметьте вручную: ${duties.map((item) => item.title.replace(/^Проверьте\s+/i, "").replace(/^Сверьте\s+/i, "")).join("; ")}.` : "",
  ].filter(Boolean);
  return `<details class="g2u-guide g2l-disclosure" data-ui-keeper-key="g2l:check-scope"><summary>Что проверяет ИИ</summary>
    <div class="g2u-guide-content"><ul class="g2l-laws">${lines.map((line) => `<li>${escapeHtml(line)}</li>`).join("")}</ul>
      <p class="g2l-note">ИИ готовит черновик технической сверки. Ручные отметки и реквизиты сохраняются.</p></div></details>`;
}

function g2LegalFindingHtml(finding) {
  const [status, label] = G2L_RISK[finding.risk] || G2L_RISK.low;
  return `<li class="g2l-finding" data-g2l-risk="${escapeAttr(finding.risk)}"><div class="g2l-finding-title"><strong>${escapeHtml(finding.title)}</strong><span class="status-pill status-${status}">${escapeHtml(label)}</span></div>
    <dl>${finding.where ? `<dt>Где</dt><dd>${finding.where}</dd>` : ""}<dt>Что сделать</dt><dd>${escapeHtml(finding.fix)}</dd>${finding.basis ? `<dt>Основание</dt><dd>${escapeHtml(finding.basis)}</dd>` : ""}</dl></li>`;
}
function g2LegalManualHtml(entry, editable) {
  const { item } = entry;
  const action = item.kind === "cookie"
    ? entry.cardId ? `<a class="g2l-page-link" href="${escapeAttr(g2SourceHrefV267({ gateId: "gate-1" }))}" data-open-audit-page="${escapeAttr(entry.cardId)}">Карточка «Cookie-баннер» в ${escapeHtml(guruGateLabel("gate-1"))}</a>` : ""
    : item.action ? g2LegalGuideLink(item.action) : "";
  const confirm = item.kind !== "cookie" && editable
    ? `<button type="button" class="small-btn" data-g2l-confirm="${escapeAttr(item.id)}" data-g2l-value="done">Проверено</button>` : "";
  return `<li class="g2l-finding" data-g2l-manual="${escapeAttr(item.id)}"><p><strong>${escapeHtml(item.title || item.name)}</strong></p>
    <dl><dt>Что сделать</dt><dd>${escapeHtml(entry.text || "")}</dd>${action ? `<dt>Где</dt><dd>${action}</dd>` : ""}${entry.basis ? `<dt>Основание</dt><dd>${escapeHtml(entry.basis)}</dd>` : ""}</dl>${confirm}</li>`;
}

const G2L_CHECK_STAGES = Object.freeze({ site: "Проверяю формы, счётчики и сервисы на сайте…",
  pages: "Проверяю опубликованные юридические страницы…", ai: "ИИ проверяет тексты документов…" });
// The single report panel (data-g2l-item = legal_ai): run button, progress, findings, confirmation.
function g2LegalReportHtml(workspace = state) {
  const editable = g2wCanEdit(g2wDef("safety"), "");
  const pending = g2LegalCheckPending?.workspace === workspace && g2LegalCheckPending.projectId === activeProjectId ? g2LegalCheckPending : null;
  const aiPending = g2LegalAiPending?.workspace === workspace && g2LegalAiPending.projectId === activeProjectId ? g2LegalAiPending : null;
  const busy = Boolean(pending || g2LegalPending || g2LegalAiPending);
  const report = g2LegalFindings(workspace);
  const { problems, manual, ok, site, draft, current } = report;
  const store = g2LegalAiStore(workspace), confirmed = store?.confirmed || null;
  const isConfirmed = Boolean(confirmed && draft && confirmed.at === draft.at && current);
  const pagesChecked = g2LegalRecord(workspace)?.legalCheckV1?.checkedAt;
  const checked = [site?.checkedAt, draft?.at, pagesChecked].filter(Boolean).sort().at(-1);
  const errors = pending ? [] : [...new Set([...(g2LegalCheckUi.projectId === activeProjectId ? g2LegalCheckUi.errors : []),
    g2LegalUi.projectId === activeProjectId ? g2LegalUi.error : "", g2LegalAiUi.projectId === activeProjectId ? g2LegalAiUi.error : ""].filter(Boolean))];
  const siteReady = g2LegalHttps(g2LegalHome(workspace));
  const status = pending ? G2L_CHECK_STAGES[pending.stage]
    : g2LegalPending ? G2L_CHECK_STAGES.pages
    : aiPending ? G2L_CHECK_STAGES.ai
    : !siteReady ? "Укажите HTTPS-адрес сайта в Паспорте проекта."
    : errors.length ? checked ? "Проверка завершилась с замечаниями. Ниже доступны сохранённые результаты." : "Проверку не удалось завершить."
    : isConfirmed ? `Заключение подтверждено ${g2LegalAiDate(confirmed.confirmed_at)}.`
    : checked ? `Последняя проверка · ${g2LegalAiDate(checked)}` : "Нажмите «ИИ», чтобы проверить сайт и юридические документы.";
  const stale = draft && !current && !pending ? `<p class="g2l-note">Тексты документов или законодательство изменились после проверки ИИ. Нажмите «ИИ» снова.</p>` : "";
  const progress = aiPending?.job ? `<div class="guru-gpt-progress-box">
    <div data-g2l-ai-progress>${g2LegalAiProgressHtml(aiPending.progress)}</div>
    <div><button type="button" class="btn secondary" data-gpt-request-cancel="${escapeAttr(aiPending.job)}">Отменить проверку ИИ</button></div>
  </div>` : "";
  const payload = draft ? g2LegalAiPayload(workspace) : null;
  const details = draft ? `<details class="g2u-guide g2l-disclosure" data-ui-keeper-key="g2l:report:documents">
    <summary>Заключение по документам</summary>
    <div class="g2u-guide-content">
      ${draft.summary ? `<p class="g2l-result">${escapeHtml(draft.summary)}</p>` : ""}
      <p class="g2l-note">${escapeHtml(draft.source || "Черновик проверки")}</p>
      <ul class="g2l-ai-pages">${(draft.pages || []).map((page) => g2LegalAiPageHtml(page, payload, workspace)).join("")}</ul>
    </div></details>` : "";
  const confirm = draft && current && !busy && editable
    ? `<div><button type="button" class="btn secondary" data-g2l-ai-confirm="${isConfirmed ? "pending" : "done"}">${isConfirmed ? "Снять подтверждение" : "Подтвердить заключение"}</button></div>` : "";
  const body = checked && !busy ? `
    ${problems.length ? `<section class="g2l-report-group"><h6>Что исправить · ${problems.length}</h6><ul class="g2l-findings">${problems.map(g2LegalFindingHtml).join("")}</ul></section>`
      : !errors.length ? `<p class="g2l-result">Проблем по проверенным пунктам не найдено.</p>` : ""}
    ${manual.length ? `<section class="g2l-report-group"><h6>Проверьте вручную · ${manual.length}</h6><ul class="g2l-findings">${manual.map((entry) => g2LegalManualHtml(entry, editable)).join("")}</ul></section>` : ""}
    ${report.questions.length ? `<section class="g2l-report-group"><h6>ИИ просит уточнить</h6><ul class="g2l-laws">${report.questions.map((question) => `<li>${escapeHtml(question.question)}${question.why ? ` ${escapeHtml(question.why)}` : ""}</li>`).join("")}</ul></section>` : ""}
    ${ok.length ? `<details class="g2u-guide g2l-disclosure" data-ui-keeper-key="g2l:report:ok"><summary>В порядке · ${ok.length}</summary>
      <div class="g2u-guide-content"><ul class="g2l-laws">${ok.map((line) => `<li>${escapeHtml(line)}</li>`).join("")}</ul></div></details>` : ""}
    ${details}${confirm}` : "";
  return `<section class="g2l-verdict g2l-report" data-g2l-item="${G2L_AI_ID}" data-g2l-ai-state="${busy ? "pending" : isConfirmed ? "confirmed" : draft ? current ? "draft" : "stale" : checked ? "checked" : "empty"}">
    <div class="g2l-ai-head">
      <h5>Проверка сайта и документов</h5>
      <button type="button" class="btn secondary" aria-label="ИИ · Проверить сайт и юридические документы" aria-busy="${busy}" data-g2l-check ${editable && !busy && siteReady ? "" : "disabled"}>ИИ</button>
    </div>
    <p class="g2l-result" data-g2l-result role="status" tabindex="-1">${escapeHtml(status)}</p>
    ${siteReady ? "" : `<div><button type="button" class="btn secondary" data-passport-source="website">Открыть поле «Сайт» в Паспорте проекта</button></div>`}
    ${progress}${errors.map((error) => `<p class="g2l-error" role="alert">${escapeHtml(error)}</p>`).join("")}${stale}${body}
    ${g2LegalWhatHtml(workspace)}
  </section>`;
}

function g2LegalCompactHtml(workspace = state) {
  return `<section class="g2l-compact" data-g2l-compact>${g2LegalScopeHtml(workspace)}${g2LegalAiHtml(workspace)}</section>`;
}

document.addEventListener("click", (event) => {
  if (!event.target?.closest?.("[data-g2l-check]")) return;
  event.preventDefault();
  void g2LegalCheckAll();
});

/* Reusable Gate 2 service block. Service configs are registered by callers;
   this module does not add any service to the working Gate 2 screen. */
const G2_SERVICE_BLOCK_CONFIGS = new Map();
const G2_SERVICE_BLOCK_INPUT_START = new WeakMap();
const g2ServiceBlockCardId = (config) => config.cardId || `g2-service-${config.id}`;

function g2ServiceBlockSafeText(value) {
  return String(value ?? "").replace(/\u2014/g, " - ");
}

function g2ServiceBlockSafeHref(value) {
  const href = String(value || "").trim();
  if (/^#[a-z0-9_-]+$/i.test(href)) return href;
  try {
    const url = new URL(href);
    return ["http:", "https:"].includes(url.protocol) ? url.href : "";
  } catch { return ""; }
}

function g2ServiceBlockValue(value, config, step, productId = "", workspace = state) {
  return typeof value === "function" ? value({ config, step, product_id: productId, workspace }) : value;
}

function g2ServiceBlockStepValue(config, step, key, productId = "", workspace = state) {
  return g2ServiceBlockValue(step[key], config, step, productId, workspace) || "";
}

function g2ServiceBlockRegister(config) {
  if (!config || !/^[a-z][a-z0-9-]*$/.test(config.id || "") ||
      !["company", "product"].includes(config.scope) ||
      !config.title || !Array.isArray(config.steps) ||
      (!config.steps.length && !config.emptyStepScaffold))
    throw new TypeError(`Некорректный конфиг блока сервиса ${guruGateLabel("gate-2")}`);
  if (typeof config.serviceUrl !== "function" && !/^https:\/\//.test(config.serviceUrl || ""))
    throw new TypeError("Для сервиса нужен адрес HTTPS");
  const ids = new Set();
  for (const step of config.steps) {
    const source = step && typeof step.source_url === "function" ? "" : step?.source_url || "";
    if (!step || !/^[a-z][a-z0-9_-]*$/.test(step.step_id || "") ||
        ids.has(step.step_id) || !step.what || !step.where || !step.how ||
        (source && !/^https:\/\//.test(source)) ||
        !["checkbox", "text", "reference"].includes(step.resultType || "checkbox"))
      throw new TypeError(`Некорректный шаг блока сервиса ${guruGateLabel("gate-2")}`);
    ids.add(step.step_id);
  }
  if ([...G2_SERVICE_BLOCK_CONFIGS.values()].some((item) =>
    item.id !== config.id && item.scope === config.scope &&
    g2ServiceBlockCardId(item) === g2ServiceBlockCardId(config)))
    throw new TypeError(`У сервисов одной области ${guruGateLabel("gate-2")} должен быть разный cardId`);
  G2_SERVICE_BLOCK_CONFIGS.set(config.id, config);
  return config;
}

function g2ServiceBlockEnsureCard(config, workspace = state) {
  const gate = g2wGate(workspace);
  if (!gate) throw new TypeError(`${guruGateLabel("gate-2")} отсутствует`);
  const cardId = g2ServiceBlockCardId(config);
  let card = gate.cards.find((item) => item.id === cardId);
  if (!card) {
    card = { id: cardId, title: config.title, instruction: "", status: "not_started",
      evidence: "", pages: "", notes: "", generatedBy: "gate2-service-block", fields: {} };
    gate.cards.push(card);
  }
  return card;
}

function g2ServiceBlockApplicability(config, productId = "", workspace = state) {
  const result = typeof config.gate0Applicability === "function"
    ? config.gate0Applicability({ workspace, product_id: productId })
    : "required";
  return result === "not_needed" ? "not_needed" : "required";
}

function g2ServiceBlockRecord(config, productId = "", create = false, workspace = state) {
  return g2wRecord({ cardId: g2ServiceBlockCardId(config), scope: config.scope }, productId, create, workspace);
}

function g2ServiceBlockReferenceReview(config, step, record, productId, workspace = state) {
  if (typeof step.manualReferenceReview !== "function") return null;
  const { key, status } = g2ServiceBlockValue(step.manualReferenceReview, config, step, productId, workspace);
  const review = record?.steps?.[step.step_id];
  const current = Boolean(key && review?.params?.referenceReviewKey === key);
  // An observed problem wins over both old and newly attempted manual marks.
  const done = Boolean(key && (current ? review.result === "done" : status === "ready"));
  return { key, done, status: status === "problem" ? "problem" : done ? "ready" : "pending",
    label: status === "problem" ? "Проблема" : done ? current ? "Готово · вручную" : "Готово" : "Не проверено" };
}

function g2ServiceBlockStepDone(config, step, record, productId = "", workspace = state) {
  if (step.requireEvidence && !String(record?.steps?.[step.step_id]?.params?.value || "").trim()) return false;
  const review = g2ServiceBlockReferenceReview(config, step, record, productId, workspace);
  if (review) return review.done;
  if (step.checklistContext) {
    if (typeof step.doneResolver !== "function" && record?.steps?.[step.step_id]?.result !== "done") return false;
    const current = g2ServiceBlockValue(step.checklistContext, config, step, productId, workspace);
    const saved = record?.steps?.[step.step_id]?.params?.checklistContextV1 ??
      g2ServiceBlockValue(config.legacyChecklistContext, config, step, productId, workspace);
    if (saved !== current) return false;
  }
  return typeof step.doneResolver === "function"
    ? Boolean(step.doneResolver({ config, step, product_id: productId, workspace }))
    : record?.steps?.[step.step_id]?.result === "done";
}

function g2ServiceBlockStatus(config, productId = "", workspace = state) {
  if (typeof g2StepServiceConfig === "function") config = g2StepServiceConfig(config, productId, workspace);
  if (g2ServiceBlockApplicability(config, productId, workspace) === "not_needed") return "not_needed";
  if (typeof config.statusResolver === "function")
    return config.statusResolver({ config, product_id: productId, workspace });
  const record = g2ServiceBlockRecord(config, productId, false, workspace);
  const done = config.steps.filter((step) => guruReadinessValue(
    g2ServiceBlockStepDone(config, step, record, productId, workspace),
    { serviceId: config.id, stepId: step.step_id })).length;
  const results = config.sectioned ? config.steps.map(step => record?.steps?.[step.step_id]?.result) : [];
  if (results.includes("failed")) return "problem";
  return done === config.steps.length ? "ready" : done || results.includes("pending") ? "in_progress" : "not_started";
}

function g2ServiceBlockStatusLabel(config, status, productId = "", workspace = state) {
  if (status === "not_needed") return g2ServiceBlockSafeText(
    g2ServiceBlockValue(config.notNeededReason, config, null, productId, workspace) || `Не требуется по ${guruGateLabel("gate-0")}`);
  return { ready: "Готово", in_progress: "В работе", not_started: "Не начато",
    problem: "Проблема" }[status] || "Не начато";
}

// Presentation of the existing final confirmation. No facts are inferred or saved here.
function g2ResultVerificationGuide(config, productId = "", workspace = state) {
  const id = config.wizardUnitId || (config.id === "company-vk" ? "vk" : "");
  const def = g2wDef(id);
  const record = def ? g2wRecord(def, productId, false, workspace) : null;
  const company = g2wRecord(g2wDef("domain"), "", false, workspace)?.values || {};
  const value = (key, fallback = "не указано") => String(record?.values?.[key] || "").trim() || fallback;
  const home = g2c2DomainWebsite(workspace) || "";
  const product = workspace?.project?.catalogItemsV189?.find(item => item.id === productId);
  const platform = String(company.platform || "").trim();
  const crm = g2s3CrmName(workspace);
  const counter = g2MetrikaCompanyCounterV374(workspace);
  const goals = g2MetrikaCompanyGoalsV374(workspace);
  const goalRef = def && ["productGoal", "lead"].includes(id) ? g2wValue(g2wDef("productGoal"), productId, "goalRefId", workspace) : "";
  const goal = goalRef ? goals.find(item => item.entryId === goalRef) : def?.scope === "product" ? null : goals[0];
  const vk = g2wRecord(g2wDef("vk"), "", false, workspace)?.values || {};
  const landing = g2wRecord(g2wDef("landing"), productId, false, workspace)?.values || {};
  const route = landing.route || "website";
  const canonical = def?.scope === "product" ? g2wValue(g2wDef("landing"), productId, "productUrl", workspace) : home;
  const oldRoute = String(landing.routeUrl || "").trim();
  const normalize = text => { try { return new URL(text).href; } catch (_) { return String(text || "").trim(); } };
  const routeConflict = def?.scope === "product" && route !== "website" && oldRoute && normalize(oldRoute) !== normalize(canonical);
  const url = routeConflict ? "" : canonical;
  const tildaHosted = platform === "tilda" && /tilda|тильд/i.test(String(company.hosting || "")) && !/экспорт|внешн|external/i.test(String(company.hosting || ""));
  const routeName = { website: "сайт", messenger: "мессенджер", lead_form: "нативная лид-форма" }[route] || "маршрут не определён";
  const docs = [];
  const doc = (label, href) => docs.push({ label, href });
  let how = [], expected = "";
  const scope = def?.scope === "product" ? `Продукт: ${product?.name || "не выбран"} (${productId || "ID отсутствует"}). Маршрут: ${routeName}.` : "Область: Компания.";
  const domainContext = id === "domain" ? g2c2DomainInstructionContext(workspace) : null;
  const context = `${scope} Адрес: ${url || "URL не указан или требует сверки"}.${routeConflict ? ` Расхождение: адрес из Платформы ${canonical || "не указан"}; сохранённый адрес маршрута ${oldRoute}. Сначала согласуйте правильный URL в существующем источнике, не переносите факты сайта на другой маршрут.` : ""} Платформа: ${platform || "не выбрана"}; размещение: ${company.hosting || "не указано"}.${domainContext ? ` ${domainContext.summary}` : ""}`;
  const prerequisite = "При расхождении адресов сначала согласуйте фактический маршрут с владельцем; до этого не выполняйте тест и не переносите доказательство. Сначала завершите необходимые шаги выше и сравните адрес, проект и идентификаторы с открытым кабинетом. Если данные отсутствуют, относятся к другому сайту или нет доступа, не подтверждайте результат. Работающую настройку повторно создавать не нужно.";
  if (id === "domain") {
    const ssl = record?.technicalSeoV1?.cards?.["card-20"]?.sslV130 || {};
    how = [
      ...g2c2DomainAccessActions(workspace),
      `Сверьте домен сохранённой SSL-проверки: ${ssl.domain || "не указан"}. При расхождении с основным адресом остановите перенос фактов; прежнее доказательство не заменяется автоматически.`,
      "Откройте ниже существующий шаг «Сначала проверьте DNS и оператора зоны»: выполните его ветку по реальным NS. NIC.RU: Активные услуги → Домены → этот домен → DNS; Tilda DNS: Настройки сайта → Домен → «DNS управляется через Тильду» → «управлению». Полная последовательность и критерии находятся в этом шаге, повторять настройку не требуется.",
      domainContext.tilda ? "В том же проекте Tilda откройте Настройки сайта → SEO → Настройка HTTPS. Прочитайте состояние действующего подключения; ожидается «Защищенный протокол для сайта подключен». При пустом размещении сначала подтвердите обслуживание опубликованного сайта Tilda в шаге 03; для экспортированной копии этот статус не доказательство." : "Откройте ниже шаг HTTPS: независимая последовательность Chrome/SSL Labs проверяет опубликованный адрес без изменения хостинга. Точный путь изменения SSL неизвестной платформы не подтверждён; он не заменяется вымышленным кабинетом.",
      "Откройте ссылку на шаг HTTPS и выполните общую проверку HTTP-кода, SAN, срока, цепочки и отчёта SSL Labs у существующих полей. Затем откройте шаг переадресаций: отдельно HTTP → HTTPS, WWW и только предусмотренные старые страницы.",
      "Сохраните ссылку на завершённый отчёт SSL Labs по проверяемому домену в поле «Доказательство» в шаге HTTPS. Главная страница SSL Labs не подтверждает результат.",
    ];
    expected = "HTTPS доступен без предупреждений; сертификат действителен, SAN покрывает проверяемое имя, срок больше 0 полных дней, цепочка доверенная. Конечная страница отвечает 200; предусмотренные перенаправления ведут на выбранный основной адрес без циклов. 304 означает ответ о кеше: повторите с Disable cache, не заменяйте код на 200 вручную. Не выдавайте расхождение с прежним эталоном WWW/301 за необходимость перенастроить правильный сайт.";
    doc("Tilda: HTTPS", "https://help-ru.tilda.cc/https"); doc("Chrome: запросы", "https://developer.chrome.com/docs/devtools/network/reference"); doc("SSL Labs", "https://www.ssllabs.com/ssltest/");
  } else if (["crm", "lead"].includes(id)) {
    how = [routeConflict ? "Остановите проверку: URL выбранного маршрута расходится с Платформой. Согласуйте источник с владельцем, не используйте сайт вместо мессенджера/нативной формы." : `Откройте ${url || "адрес выбранного маршрута из Платформы Gate 0; пока URL неизвестен — не подтверждайте результат"}.`,
      "Выполните одно согласованное тестовое действие с узнаваемой пометкой только после сверки адреса; запишите время отправки, не используйте чужие персональные данные."];
    const webForm = id === "crm" || route === "website";
    if (!webForm) how.push(route === "messenger" ? "В выбранном мессенджере откройте нужный диалог и найдите тестовое сообщение по пометке/времени. Проверьте имя получателя и продукт; запись Tilda не заменяет результат в этом диалоге." : "Откройте кабинет сервиса выбранной нативной лид-формы и найдите контрольную отправку по форме, пометке/ID и времени. Если сервис или путь к результатам неизвестен, получите его у владельца по действующему шагу маршрута; результат пока не подтверждён.");
    if (webForm && (tildaHosted || config.verificationStepId && (!platform || platform === "tilda"))) how.push("Откройте https://tilda.cc/login/, войдите → выберите этот проект → Заявки → Поиск; введите тестовую пометку/время, найдите отправку и откройте её.");
    if (/битрикс|bitrix/i.test(crm)) {
      how.push("Откройте адрес своего портала Битрикс24 из закладки или письма владельца и авторизуйтесь; чужой пример адреса не используйте.", "Перейдите CRM → Лиды или Сделки, согласно настроенной приёмной сущности → Фильтр + Поиск; введите тестовую пометку/контакт и откройте найденную карточку.");
      doc("Битрикс24: поиск в CRM", "https://helpdesk.bitrix24.ru/open/25505108/");
    } else if (/amo/i.test(crm)) {
      how.push("Откройте адрес вашего аккаунта amoCRM и авторизуйтесь; адрес получите у владельца, если его нет в закладках.", "Нажмите Сделки → Поиск и фильтр; найдите контрольную отправку по пометке/контакту и откройте карточку.");
      doc("amoCRM: поиск сделки", "https://www.amocrm.ru/support/leads/search_and_view_lead");
    } else if (webForm && /tilda|тильд|заявк/i.test(crm) && tildaHosted) {
      how.push("В открытой заявке Tilda сравните контактные поля, страницу и источник с выполненным действием.");
    } else {
      how.push(`Получатель из Gate 0: ${crm || "не указан"}. Откройте его рабочий кабинет/почту/чат по адресу владельца и найдите именно эту отправку по времени и тестовой пометке. Если сервис или его путь неизвестен, остановитесь и уточните доступ; кнопки неизвестного провайдера не выдумываются.`);
    }
    how.push("Сравните источник/UTM и выбранный продукт, если они предусмотрены настройкой. Для сквозной проверки также сопоставьте событие аналитики в соответствующем шаге ниже.");
    expected = "Тестовое обращение получено в выбранной системе, его поля/страница/источник и продукт совпадают с отправкой; требуемая сверка с аналитикой выполнена. Одна отметка «отправлено» без полученного обращения не подтверждает настройку.";
    doc("Tilda: заявки", "https://help-ru.tilda.cc/leads"); doc("Tilda: формы", "https://help-ru.tilda.cc/forms");
  } else if (id === "safety") {
    const privacy = megaPlatformUrl("fixed", "privacy", workspace) || "";
    how = [`Откройте опубликованную политику по адресу ${privacy || "из существующего поля Платформы Gate 0; пока URL не указан"}.`,
      `Откройте страницу с формой: ${home || "URL сайта не указан"}.`,
      "Пройдите существующие шаги «Юридической защиты» по ссылкам ниже: HTTPS, ссылка на политику, элементы согласия/уведомления, защита от спама и согласованная тестовая заявка.",
      "Откройте полученную тестовую заявку у фактического получателя и сравните её с отправкой; точный путь находится в блоке «Приём заявок».",
      "Сверьте, что тест проходил на опубликованной форме текущего проекта и проверенная политика открывается именно из неё."];
    expected = "Опубликованные адреса открываются; предусмотренные элементы формы доступны, согласованный тест проходит без ошибки и заявка получена. Это техническая проверка существующих шагов, не юридическая оценка содержания документов.";
    doc("Tilda: формы", "https://help-ru.tilda.cc/forms");
  } else if (id === "landing") {
    how = [routeConflict ? "Остановите проверку: сохранённая ссылка мессенджера/лид-формы не совпадает с адресом Платформы. Согласуйте URL в существующем источнике с владельцем, затем повторите инструкцию; не открывайте сайт как доказательство другого маршрута." : `Откройте ${url || "URL текущего продукта из Платформы Gate 0; сначала уточните его в существующем источнике"}.`,
      route === "website" ? "В Chrome на Mac нажмите Option + Command + I → переключатель Device toolbar (Command + Shift + M); выберите мобильный размер и просмотрите страницу." : "Откройте выбранный мессенджер или нативную лид-форму; войдите своим тестовым аккаунтом, если сервис этого требует. Не переносите сюда результат проверки сайта вместо выбранного маршрута.",
      "Найдите основной призыв к действию и выполните одно согласованное тестовое действие для этого продукта.",
      "Сверьте, куда попал пользователь/обращение, по существующим шагам маршрута ниже; один открывшийся адрес ещё не подтверждает весь маршрут.",
      "Если это закрытый диалог или нативная форма, найдите тестовое обращение по пометке и времени отправки в выбранном сервисе."];
    expected = "Открыт маршрут именно выбранного продукта, содержимое читается на мобильном размере, основной CTA заметен и согласованное целевое действие завершилось успешно. Для мессенджера/лид-формы не требуется придумывать HTTP/SSL-проверку как для сайта.";
    doc("Chrome: мобильный режим", "https://developer.chrome.com/docs/devtools/device-mode");
  } else if (["counter", "productCounter", "goal", "productGoal"].includes(id)) {
    const isGoal = id === "goal" || id === "productGoal";
    how = ["Откройте https://metrika.yandex.ru/ и войдите Яндекс ID с доступом к нужному счётчику.",
      `Выберите счётчик ID ${counter || "не указан в компании — сначала определите его"}; сравните его сайт с ${url || "адресом из текущей области"}.`,
      ...(isGoal ? [
        `Откройте Настройка → Цели и найдите цель ${goal?.name || "из существующего шага"} с ID ${goal?.goalId || "пока не указан"}; название без ID недостаточно.`,
        "Откройте проверяемый адрес с параметром _ym_debug=2 (если уже есть ?, добавьте &); выполните согласованное целевое действие.",
        "На странице нажмите значок панели отладки → Events и найдите событие этой цели; затем в Метрике откройте отчёт Конверсии и сопоставьте достижение с временем теста. Если панель отсутствует, используйте альтернативу из официальной проверки цели ниже.",
      ] : [
        "Откройте Настройка → Проверка счётчика и введите проверяемый адрес в поле; используйте именно выбранный счётчик, не значение URL по умолчанию.",
        "Дождитесь открытия страницы и сообщения о наличии счётчика; затем выполните контрольный визит и проверьте его в отладчике согласно существующим шагам ниже.",
      ]),
      "Откройте конкретный отчёт и сравните ID счётчика, URL и время теста. Главная страница Метрики не подтверждает результат."];
    expected = isGoal ? "Срабатывает именно выбранная цель нужного счётчика при согласованном действии, а не произвольный просмотр страницы. Достижение и время/URL теста согласованы; мгновенное появление данных в отчёте не обещается." : "На нужной странице подтверждён счётчик с указанным ID и зафиксирован контрольный визит. Введённые цифры ID без фактического теста не подтверждают работу.";
    doc(isGoal ? "Метрика: проверка цели" : "Метрика: проверка счётчика", isGoal ? "https://yandex.ru/support/metrica/ru/general/check-goal.html" : "https://yandex.ru/support/metrica/ru/general/check-counter");
  } else if (["vk", "productVk"].includes(id)) {
    const website = id === "productVk" ? route === "website" : typeof g2VkPixelNotNeeded === "function" ? !g2VkPixelNotNeeded(workspace) : true;
    how = ["Откройте https://ads.vk.com/ и авторизуйтесь с доступом к нужному рекламному кабинету.",
      `Сравните кабинет с ID ${vk.vkAccount || "не указан"} и проектом ${workspace?.project?.name || "без названия"}; данные чужого кабинета не подтверждают этот проект.`,
      ...(config.id === "company-vk" ? ["Сверьте права доступа, реквизиты и готовность оплаты рекламного кабинета."] : []),
      ...(website ? [
        `Откройте Сайты → домен сайта ${home || "не указан"} → Настройка → Код пикселя; сопоставьте числовой ID с уже заполненным GURU. Подходящий пиксель повторно не создавайте.`,
        tildaHosted ? `Пиксель из GURU: ${vk.pixelId || "ID не указан"}. В Tilda откройте Настройки сайта → Аналитика и сравните уже сохранённый MAIL.RU COUNTER ID (VK PIXEL).` : `Пиксель из GURU: ${vk.pixelId || "ID не указан"}. Проверьте его установленный код по официальной инструкции фактической платформы ${platform || "(сначала определите платформу)"}, без повторной установки работающего пикселя.`,
        "Выполните контрольный визит/нужное событие и откройте https://top.mail.ru/ → Мои счётчики → нужный ID → Real-Time → Обзор; сопоставьте URL и время.",
      ] : ["Маршрут не использует сайт. Откройте существующие шаги о мессенджере/нативной лид-форме по ссылкам ниже и проверьте результат в выбранном маршруте. Используйте действующие условия неприменимости пикселя; не создавайте сайт или пиксель ради подтверждения." ]),
      ...(!website && config.id === "company-vk" ? ["Укажите причину отметки «Не требуется» для пикселя."] : []),
      "Откройте подробную инструкцию нужного шага по ссылке ниже; если интерфейс отличается, сверяйтесь с официальной справкой, не выбирайте результат наугад.",
      "Убедитесь, что наблюдаемый результат относится к выбранному кабинету, пикселю или нативному маршруту и совпадает со временем теста."];
    expected = id === "productVk" ? `Выполнено событие ${value("vkEvent")} для этого продукта, оно зарегистрировано в правильном общем пикселе. Название события без поступления данных не подтверждает работу.` : "Подтверждены необходимые шаги рекламного кабинета и, когда сайт используется, один правильный пиксель и поступление контрольных данных. Для неприменимого маршрута сохранены предусмотренные объяснения, без ложного заявления о тесте сайта.";
    doc("Tilda: текущий пиксель VK", "https://help-ru.tilda.cc/vk-pixel"); doc("Top.Mail: контрольные данные", "https://help-ru.tilda.cc/statistics/mail-ru");
  } else if (id === "webmaster") {
    how = ["Откройте https://webmaster.yandex.ru/ и войдите Яндекс ID с правами на этот сайт.", `В Мои сайты выберите ровно ${home || "адрес из Платформы Gate 0"}, учитывая протокол и WWW.`, "Откройте Права доступа и прочитайте существующее подтверждение; не добавляйте сайт и не меняйте DNS заново, если права уже подтверждены.", "Пройдите действующие шаги проверки индексации и доступности. Сверьте результат в отчёте конкретного сайта, а не на главной странице сервиса."];
    expected = "Права и требуемые проверки подтверждены именно для выбранной версии сайта; отсутствие данных или доступа не является успешной индексацией.";
    doc("Вебмастер: сайт и доступ", "https://yandex.ru/support/webmaster/ru/service/quick-start");
  } else {
    how = ["Откройте сервис по ссылке блока и войдите в аккаунт текущего проекта, если требуется.", "Последовательно откройте инструкции существующих шагов по ссылкам ниже: используйте их точный путь/поля и введённые значения.", "Сверьте отчёт или итог проверки с текущей настройкой. Если сервис или путь неизвестен, уточните официальную инструкцию у владельца. Результат пока не подтверждён."];
    expected = "Выполнены критерии именно этих шагов, результаты относятся к выбранному проекту и области. Универсальный HTTP-код для разных сервисов не применяется.";
  }
  let effective = config;
  if (typeof g2StepServiceConfig === "function" && config.id && config.steps) effective = g2StepServiceConfig(config, productId, workspace);
  const verificationStep = g2ServiceBlockVerificationStep(effective);
  let refs = (effective.steps || []).filter(step => step.step_id !== verificationStep).map(step => ({ id: step.step_id,
    label: verificationStep ? g2UnifiedStepTitle(effective, step, productId, workspace)
      : g2ServiceBlockStepValue(effective, step, "what", productId, workspace), kind: "service" }));
  if (config.id === "company-vk" && typeof G2_VK_SECTIONS !== "undefined") refs = G2_VK_SECTIONS.filter(section => section.area === "ads").flatMap(section => section.steps.map(step => ({ id: step.id, label: step.title, kind: "vk" })));
  if (!refs.length && def && !verificationStep) {
    const effectiveDef = typeof g2StepWizardDef === "function" ? g2StepWizardDef(def, productId, workspace) : def;
    refs = effectiveDef.steps.map(step => ({ id: step[0], label: step[1], kind: "wizard" }));
  }
  const purpose = def?.reportChecklistOutcome
    ? "После фактического теста отметьте выполненные шаги. Отдельно запишите результат, если нашли проблему или повторили проверку после исправления."
    : `Подтвердите результат настройки «${config.title || def?.title || "текущий блок"}» после фактического теста.`;
  return { id, context, purpose, prerequisite, how, expected, docs, refs };
}
function g2UnifiedStepTitle(config, step, productId, workspace = state) {
  const title = config.g2StepLayout?.edits?.[step.step_id]?.what === undefined
    ? g2ServiceBlockStepValue(config, step, "title", productId, workspace) : "";
  return title || g2ServiceBlockStepValue(config, step, "what", productId, workspace);
}

function g2ServiceBlockVerificationStep(config) {
  if (!config.verificationStepId) return "";
  return config.steps.find(step => step.step_id === config.verificationStepId)?.step_id ||
    config.steps.at(-1)?.step_id || "";
}

function g2ResultVerificationParts(config, productId = "", workspace = state) {
  const guide = g2ResultVerificationGuide(config, productId, workspace);
  const escape = text => escapeHtml(String(text || ""));
  const link = ({ label, href }) => { const safe = g2ServiceBlockSafeHref(href); return safe ? `<a href="${escapeAttr(safe)}" target="_blank" rel="noopener noreferrer">${escape(label)} ↗</a>` : ""; };
  const identity = `${config.id || guide.id}:${productId || "company"}`;
  const section = (id, title, content) => `<details class="g2v-guide-section" data-g2v-section="${id}" data-ui-keeper-key="${escapeAttr(`g2-result:${identity}:${id}`)}"><summary>${escape(title)}</summary><div>${content}</div></details>`;
  const what = section("what", "Что сделать (инструкция)", `<p>${escape(guide.purpose)}</p><p>${escape(guide.prerequisite)}</p>`);
  const inline = Boolean(g2ServiceBlockVerificationStep(config));
  const how = section("how", "Где нажать / Как проверить (инструкция)", `<ol>${guide.how.map(text => `<li>${escape(text)}</li>`).join("")}</ol><p>Подробные инструкции шагов — единый источник действий:</p><ul>${guide.refs.map(ref => `<li><a href="#" data-g2v-step="${escapeAttr(ref.id)}" data-g2v-kind="${escapeAttr(ref.kind)}">${escape(ref.label)}</a></li>`).join("")}</ul><p>Не вводите пароли, токены и коды доступа. Сверьте проект, адрес, идентификаторы и дату. Если интерфейс отличается, используйте первоисточник или поддержку сервиса; не придумывайте результат.</p>${guide.docs.map(link).join("")}`);
  const check = section("check", "Сверка (инструкция)", `<p><b>Ожидаемый результат:</b> ${escape(guide.expected)}</p><ul><li>«Работает» — фактический тест успешен и все обязательные шаги завершены. Само заполнение полей не подтверждает результат.</li><li>«Не работает» — тест показал проблему. Исправьте причину у владельца или провайдера, затем повторите затронутый тест.</li><li>Без подтверждения — нет доступа, сведений или проверка не завершена. Отсутствие результата не превращайте в подтверждённую ошибку.</li><li>Если настройки изменились, прежнее подтверждение может устареть: перепроверьте актуальные данные. Повторное подтверждение сохраняет историю по действующим правилам GURU.</li></ul>`);
  const heading = inline || config.id === "company-vk" ? "" : `<strong>Проверка результата</strong><p>${escape(guide.purpose)}</p>`;
  return { key: JSON.stringify(guide), header: `${heading}<p class="g2v-context">${escape(guide.context)}</p>`, instructions: what + how, check };
}
function g2ResultVerificationRefresh(block, config, productId = "", workspace = state) {
  if (config.compactVerification || config.inlineVerificationGuide) return;
  const footer = block.matches?.(".g2w-verify, [data-g2v-owner]") ? block : block.querySelector("[data-g2v-owner]");
  if (!footer) return;
  const parts = g2ResultVerificationParts(config, productId, workspace);
  if (footer.dataset.g2vContext === parts.key) return;
  const open = new Map([...footer.querySelectorAll("[data-g2v-section]")].map(node => [node.dataset.g2vSection, node.open]));
  for (const key of ["header", "instructions", "check"]) {
    const node = footer.querySelector(`[data-g2v-part="${key}"]`);
    if (node) node.innerHTML = parts[key];
  }
  for (const node of footer.querySelectorAll("[data-g2v-section]")) if (open.has(node.dataset.g2vSection)) node.open = open.get(node.dataset.g2vSection);
  footer.dataset.g2vContext = parts.key;
}
// Local navigation reuses the existing step instructions. Confirmation handlers are untouched.
document.addEventListener("click", event => {
  const link = event.target.closest?.("[data-g2v-step], [data-g2v-back]");
  if (!link) return;
  const block = link.closest("[data-g2sb-id], [data-g2w-card-view]");
  const footer = block?.querySelector("[data-g2v-owner]");
  if (!block || (!footer && !link.hasAttribute("data-g2v-guide-link"))) return;
  event.preventDefault();
  if (link.hasAttribute("data-g2v-back")) {
    link.remove(); block.querySelectorAll(".g2v-target").forEach(node => node.classList.remove("g2v-target"));
    const form = footer.matches(".g2w-verify") ? footer : footer.querySelector(".g2w-verify") || footer;
    for (let parent = form.parentElement; parent && parent !== block.parentElement; parent = parent.parentElement)
      if (parent.matches("details")) parent.open = true;
    g2ServiceBlockResultAction(form)?.focus({ preventScroll: true });
    form.scrollIntoView({ block: "start", behavior: "instant" });
    return;
  }
  const id = CSS.escape(link.dataset.g2vStep), kind = link.dataset.g2vKind;
  const target = kind === "vk" ? block.querySelector(`[data-g2vk-step="${id}"]`) : kind === "wizard" ? [...block.querySelectorAll("[data-g2w-step]")].find(node => node.dataset.g2wStep === link.dataset.g2vStep)?.closest("li") : block.querySelector(`[data-g2sb-step-id="${id}"]`);
  if (!target) return;
  for (let parent = target; parent && parent !== block.parentElement; parent = parent.parentElement) if (parent.matches("details")) parent.open = true;
  const guide = target.querySelector(".g2u-guide, .g2mu-guide, .instruction-toggle");
  if (guide?.matches("details")) guide.open = true;
  const previousBack = block.querySelector("[data-g2v-back]");
  block.querySelectorAll(".g2v-target").forEach(node => node.classList.remove("g2v-target")); target.classList.add("g2v-target");
  if (link.hasAttribute("data-g2v-guide-link")) {
    if (previousBack) target.append(previousBack);
    guide?.querySelector("summary")?.focus({ preventScroll: true });
    target.scrollIntoView({ block: "start", behavior: "instant" });
    return;
  }
  previousBack?.remove();
  const back = document.createElement("button"); back.type = "button"; back.className = "g2v-back"; back.dataset.g2vBack = ""; back.textContent = "Вернуться к подтверждению"; target.append(back);
  back.focus({ preventScroll: true }); target.scrollIntoView({ block: "start", behavior: "instant" });
});

function g2ServiceBlockResultAction(form) {
  return form?.querySelector('[data-g2w-verify="passed"]:not(:disabled), [data-g2vk-final-result="passed"]:not(:disabled)') ||
    form?.querySelector('[data-g2w-verify="failed"], [data-g2vk-final-result="failed"]');
}

function g2ServiceBlockCompanyTarget({ serviceId, stepId, siteCheck, verification }) {
  const block = document.querySelector(`[data-g2sb-id="${CSS.escape(serviceId)}"][data-g2sb-product-id=""]`);
  if (verification) return g2ServiceBlockResultAction(block?.querySelector(".g2w-verify"));
  if (siteCheck) return block?.querySelector("[data-g2-auto-site]");
  if (stepId) {
    const step = block?.querySelector(`[data-g2sb-step-id="${CSS.escape(stepId)}"]`);
    if (step) return step;
    const verification = block?.querySelector("[data-g2u-inline-verification]:not([hidden])");
    if (verification) return verification.closest("[data-g2sb-step-id]");
  }
  return block?.querySelector(":scope > summary");
}

function g2ServiceBlockRevealCompanyTarget(node) {
  const guide = node.querySelector(".g2u-guide");
  if (guide) guide.open = true;
  const panel = node.disabled ? node.closest("[data-g2-auto-site-panel]") : null;
  if (panel) panel.tabIndex = -1;
  const destination = panel || guide?.querySelector("summary") || node;
  g3ProductJourneyRevealSource(destination);
  if (destination.matches("summary, [data-g2w-verify]")) destination.focus({ preventScroll: true });
}

document.addEventListener("click", event => {
  const link = event.target.closest?.("[data-g2v-company-target]");
  if (!link) return;
  event.preventDefault();
  const target = JSON.parse(link.dataset.g2vCompanyTarget);
  const origin = link.closest("[data-g2sb-id]");
  const originId = origin?.dataset.g2sbId;
  const originStep = link.closest("[data-g2sb-step-id]");
  const originStepId = originStep?.dataset.g2sbStepId;
  const previousBack = originStep?.querySelector(":scope > [data-g2v-company-back]");
  const returnToFooter = Boolean(link.closest(".g2w-verify") || originStep?.querySelector(".g2w-verify:not([hidden])"));
  const workspace = state;
  const reveal = node => {
    if (state !== workspace || !target.back || !originId || !node) return;
    document.querySelectorAll("[data-g2v-company-back]").forEach(button => button.remove());
    const back = document.createElement("button");
    back.type = "button";
    back.className = "g2v-back";
    back.dataset.g2vCompanyBack = "";
    back.textContent = "Вернуться к подтверждению";
    const host = node.closest("[data-g2-auto-site-panel]")?.parentElement || node.closest("[data-g2sb-step-id]");
    if (host) host.append(back); else node.after(back);
    back.addEventListener("click", () => {
      if (state !== workspace) return;
      back.remove();
      const restore = (attempt = 0) => {
        if (state !== workspace || activeView !== "gate" || activeGateId !== "gate-2") return;
        const node = g2ServiceBlockCompanyTarget({ serviceId: originId, stepId: originStepId, verification: returnToFooter });
        if (!node) {
          if (attempt < 30) setTimeout(() => restore(attempt + 1), 50);
          return;
        }
        if (previousBack) (node.closest("[data-g2sb-step-id]") || node.parentElement).append(previousBack);
        g2ServiceBlockRevealCompanyTarget(node);
      };
      guruNavigateToGate("gate-2");
      restore();
    }, { once: true });
  };
  if (target.source) {
    const source = target.source;
    g2PrepareSourceV267(source);
    guruInvalidateGateViewCache();
    guruNavigateToGate(source.gateId);
    g2FocusSourceV267(source, 0, reveal);
    return;
  }
  const node = g2ServiceBlockCompanyTarget(target);
  if (!node) return;
  g2ServiceBlockRevealCompanyTarget(node);
  reveal(node);
});

function g2ServiceBlockVerificationHint(config, productId, canConfirm) {
  if (canConfirm) return "";
  const def = g2wDef(config.wizardUnitId);
  const record = g2wRecord(def, productId);
  if (def?.reportChecklistOutcome && g2wChecklistDependencyFailed(def, state))
    return 'Устраните зафиксированную проблему в блоке «Приём заявок». ' +
      g2ServiceBlockGuideLink(config, { label: "Открыть блок", serviceId: "company-leads" });
  if (record?.auto?.result === "failed" && record.auto.fingerprint === g2wAutoInputs(def, productId))
    return "Устраните причину ошибки автоматической проверки и повторите её.";
  const checks = g2wStepChecks(def, productId);
  const verificationStep = g2ServiceBlockVerificationStep(config);
  const input = config.verificationInput;
  const prerequisite = config.verificationPrerequisite;
  if (prerequisite && !checks.some(check => check.id === prerequisite.stepId) && !prerequisite.ready())
    return g2ServiceBlockInputHintHtml(config, prerequisite, true);
  if (input && !checks.some(check => check.id === input.stepId) && !g2wFieldValid(def, productId, input.key))
    return g2ServiceBlockInputHintHtml(config, input, Boolean(config.inlineVerificationGuide));
  const groups = g2UnifiedStepGroups(config).filter(group => group.steps.length);
  for (const [groupIndex, group] of groups.entries()) {
    for (const [stepIndex, step] of group.steps.entries()) {
      const check = checks.find(item => item.id === step.step_id);
      if (!check || g2SectionedStepReady(check)) continue;
      const number = `${groupIndex + 1}.${stepIndex + 1}`;
      const title = g2UnifiedStepTitle(config, step, productId);
      const status = step.resultType === "reference" ? "Требует проверки" : !check.valid && check.done
        ? "Отметка «Готово» сохранена" : g2SectionedStepLabel(check, record, step.step_id);
      if (prerequisite?.stepId === step.step_id && !check.done)
        return `${escapeHtml(`Шаг ${number} «${title}» · ${status}. `)}${g2ServiceBlockInputHintHtml(config, prerequisite, true)}`;
      const current = step.step_id === verificationStep;
      const instruction = !check.valid && input ? input.hint() + (check.done ? "" : " Затем подтвердите выбор здесь.")
        : current && config.compactVerification ? "После сверки отметьте шаг круглым маркером."
        : current ? "После сверки нажмите «Готово» в этом шаге." : "Выполните проверку и нажмите «Готово».";
      const message = escapeHtml(`Шаг ${number} «${title}» · ${status}. ${instruction}`);
      if (!check.valid && input?.stepId === step.step_id && input.link)
        return `${message} ${g2ServiceBlockGuideLink(config, input.link, Boolean(config.inlineVerificationGuide))}`;
      return current ? message
        : `${message} <a href="#" data-g2v-step="${escapeAttr(step.step_id)}" data-g2v-kind="service">Открыть шаг ${number}</a>`;
    }
  }
  return "";
}

function g2ServiceBlockRefreshVerificationControls(form, config, productId) {
  const passed = form?.querySelector('[data-g2w-verify="passed"]');
  if (!passed) return;
  const def = g2wDef(config.wizardUnitId);
  const canConfirm = g2wCanConfirm(def, productId);
  passed.disabled = !canConfirm;
  const hint = form.querySelector("[data-g2u-verify-hint]");
  if (!hint) return;
  const effective = typeof g2StepServiceConfig === "function" ? g2StepServiceConfig(config, productId) : config;
  const html = g2ServiceBlockVerificationHint(effective, productId, canConfirm);
  if (hint.innerHTML !== html) hint.innerHTML = html;
  hint.hidden = !html;
}

function g2ServiceBlockVerificationHtml(config, productId, inline = false) {
  const def = g2wDef(config.wizardUnitId);
  if (!def || def.checklistFields && !def.reportChecklistOutcome) return "";
  const verification = g2wRecord(def, productId)?.verification;
  const compact = config.compactVerification;
  const parts = inline || compact || config.inlineVerificationGuide ? null : g2ResultVerificationParts(config, productId);
  const canConfirm = g2wCanConfirm(def, productId);
  const intro = parts ? `<div data-g2v-part="header">${parts.header}</div>
    <div data-g2v-part="instructions">${parts.instructions}</div>` : "";
  const owner = inline ? ` data-g2u-inline-verification${compact ? ' tabindex="-1"' : ""}${g2ServiceBlockApplicability(config, productId) === "not_needed" ? " hidden" : ""}` : ` data-g2v-owner="${escapeAttr(config.id || def.id)}" data-g2v-context="${escapeAttr(parts?.key || "")}"`;
  const showHint = inline || compact || config.inlineVerificationGuide || def.reportChecklistOutcome;
  const hint = showHint ? g2ServiceBlockVerificationHint(config, productId, canConfirm) : "";
  return `<div class="g2w-verify g2sb-verification"${owner}>${intro}
    ${parts ? `<div data-g2v-part="check">${parts.check}</div>` : ""}
    <div class="g2w-verify-actions"><button type="button" data-g2w-verify="passed" data-g2w-card="${escapeAttr(def.id)}" data-g2w-product="${escapeAttr(productId)}" ${canConfirm ? "" : "disabled"}>${compact ? "Заявка получена" : "Работает"}</button>
    <button type="button" data-g2w-verify="failed" data-g2w-card="${escapeAttr(def.id)}" data-g2w-product="${escapeAttr(productId)}">${compact ? "Не получена" : "Не работает"}</button></div>
    ${showHint ? `<small class="g2w-verification-state" aria-live="polite" data-g2u-verify-hint ${hint ? "" : "hidden"}>${hint}</small>` : ""}
    <small class="g2w-verification-state" data-g2w-verify-state ${compact && !verification ? "hidden" : ""}>${escapeHtml(g2wVerificationLabel(def, productId))}</small>
    ${compact ? "" : `<small class="g2w-verification-state" data-g2w-auto-state>${escapeHtml(g2wAutoLabel(def, productId))}</small>`}</div>`;
}

function g2ServiceBlockFieldParts(config, step, productId, record) {
  const saved = record?.steps?.[step.step_id];
  const value = String(saved?.params?.value || "");
  const context = g2ServiceBlockValue(step.context, config, step, productId);
  const contextHtml = (Array.isArray(context) ? context : context ? [context] : []).map((item) => {
    const href = g2ServiceBlockSafeHref(item.href);
    return `<div class="g2sb-context"><span>${escapeHtml(g2ServiceBlockSafeText(item.label))}</span>${href
      ? `<a href="${escapeAttr(href)}">${escapeHtml(g2ServiceBlockSafeText(item.value || "Не указано"))}</a>`
      : `<strong>${escapeHtml(g2ServiceBlockSafeText(item.value || "Не указано"))}</strong>`}
      ${item.link ? g2ServiceBlockGuideLink(config, item.link) : ""}</div>`;
  }).join("");
  const wizardDef = config.wizardUnitId ? g2wDef(config.wizardUnitId) : null;
  const wizardStep = wizardDef?.steps.find((item) => item[0] === step.step_id);
  const fieldKeys = step.existingFields || (step.existingField && wizardStep?.[2] ? [wizardStep[2]] : []);
  const customField = g2ServiceBlockValue(step.customField, config, step, productId);
  const existingField = customField ? `<div class="g2sb-existing-field">${customField}</div>` : wizardDef && fieldKeys.length ? `<div class="g2sb-existing-field">${fieldKeys.map((key) => {
    const sourceStep = wizardDef.steps.find((item) => item[2] === key);
    if (!sourceStep) return "";
    const label = g2ServiceBlockValue(step.fieldLabels?.[key], config, step, productId);
    const fieldStep = label ? sourceStep.map((item, index) => index === 3 ? label : item) : sourceStep;
    return g2wFieldHtml(wizardDef, productId, fieldStep, { suppressProviderDocs: true });
  }).join("")}</div>` : "";
  return { value, contextHtml, existingField: existingField +
    (typeof g2StepCustomFieldsHtml === "function" ? g2StepCustomFieldsHtml(config, step, productId, record) : ""), wizardDef };
}

function g2UnifiedStepState(config, step, record, productId = "") {
  const review = g2ServiceBlockReferenceReview(config, step, record, productId);
  if (review) return review.status;
  if (typeof step.uiStatusResolver === "function") {
    const status = step.uiStatusResolver({ config, step, product_id: productId, workspace: state });
    if (["ready", "not_required", "not_needed"].includes(status)) return "ready";
    if (status === "problem") return "problem";
    return "pending";
  }
  return g2ServiceBlockStepDone(config, step, record, productId) ? "ready" : "pending";
}
const G2_UNIFIED_GROUPS = Object.freeze({
  "company-yandex-business": [["Карточка организации", ["add", "rights", "info"]], ["Сайт и отзывы", ["site", "reviews"]]],
  "company-yandex-direct": [["Кабинет и Метрика", ["account", "counter", "link", "access"]], ["Запуск", ["yclid", "payment"]]],
  "company-ga4": [["Ресурс и поток", ["account", "property", "stream"]], ["Установка и проверка", ["install", "check"]]],
  "company-leads": [["Система заявок", ["system", "connect"]], ["Передача данных", ["fields", "utm"]], ["Проверка заявки", ["send", "receive", "storage"]]],
  "company-safety": [["Защита сайта", ["https", "policy", "consent"]], ["Проверка формы", ["spam", "test"]]],
  "product-landing": [["Маршрут", ["route", "url", "open"]], ["Действие клиента", ["mobile", "cta", "action"]], ["Техническая проверка", ["indexing", "meta", "images", "cwv"]]],
  "product-counter": [["Счётчик и страница", ["inherit", "open", "code"]], ["Контрольный визит", ["visit", "report"]]],
  "product-goal": [["Цель продукта", ["action", "select", "id"]], ["Проверка конверсии", ["test", "report"]]],
  "product-vk": [["Пиксель и событие", ["inherit", "event", "install"]], ["Проверка события", ["test", "report"]]],
  "product-lead": [["Действие клиента", ["open", "action", "receive"]], ["Сверка заявки", ["source", "compare"]]],
});
function g2UnifiedStepGroups(config) {
  if (config.steps.length <= 4 && !config.g2StepLayout && !config.sectioned) return [{ title: "", steps: config.steps }];
  const planned = config.stepGroups || G2_UNIFIED_GROUPS[config.id]?.map(([title, steps]) => ({ title, steps }));
  if (!planned?.length)
    return [{ title: "", steps: config.steps }];
  const seen = new Set();
  const grouped = planned.map((group) => ({ title: group.title, steps: group.steps
    .map((id) => config.steps.find((step) => step.step_id === id))
    .filter((step) => {
      if (!step || seen.has(step.step_id)) return false;
      seen.add(step.step_id);
      return true;
  }) }));
  const remaining = config.steps.filter((step) => !seen.has(step.step_id));
  if (remaining.length) grouped.push({ title: "Дополнительно", steps: remaining });
  return grouped;
}
function g2UnifiedGuideText(value) {
  return escapeHtml(g2ServiceBlockSafeText(value).replace(/справа/gi, (match) =>
    match[0] === match[0].toUpperCase() ? "Ниже" : "ниже"));
}
function g2WebmasterGuideHtml(where, how, troubleshooting, reconciliation) {
  const actions = g2ServiceBlockSafeText(where).split(/\n+/).map((line) =>
    line.replace(/^\s*\d+[.)]\s*/, "").trim()).filter(Boolean);
  const numbered = actions.length ? `<ol class="g2u-guide-actions">${actions.map((action) =>
    `<li>${g2UnifiedGuideText(action)}</li>`).join("")}</ol>` : "";
  const detail = [how, troubleshooting].filter(Boolean).map((value) =>
    `<p>${g2UnifiedGuideText(value)}</p>`).join("");
  return `<div class="g2u-guide-item"><span>Где нажать / Как проверить</span>${numbered}${detail}</div>
    <div class="g2u-guide-item"><span>Сверка</span><p>${g2UnifiedGuideText(reconciliation || "Сравните фактический результат с данными GURU.")}</p></div>`;
}
function g2ServiceBlockGuideLink(config, { label, href, source, stepId, passport, serviceId, siteCheck, verification, returnToVerification }, back = false) {
  back ||= Boolean(returnToVerification);
  if (serviceId || source && back) {
    const target = escapeAttr(JSON.stringify({ serviceId, stepId, siteCheck, verification, source, back }));
    const url = source ? g2SourceHrefV267(source) : `#g2sb-${serviceId}-company`;
    return `<a href="${escapeAttr(url)}" data-g2v-company-target="${target}">${escapeHtml(label)}</a>`;
  }
  if (source) return g2SourceLinkHtmlV267(source, label, config.cardId);
  if (stepId) return config.steps.some(step => step.step_id === stepId)
    ? `<a href="#" data-g2v-step="${escapeAttr(stepId)}" data-g2v-kind="service" data-g2v-guide-link>${escapeHtml(label)}</a>` : "";
  if (passport) return `<button type="button" class="small-btn" data-passport-source="${escapeAttr(passport)}">${escapeHtml(label)}</button>`;
  const safe = g2ServiceBlockSafeHref(href);
  return safe ? `<a class="g2sb-help" href="${escapeAttr(safe)}" target="_blank" rel="noopener noreferrer">${escapeHtml(label)} ↗</a>` : "";
}

function g2ServiceBlockInputHintHtml(config, input, back = false) {
  return `${escapeHtml(input.hint())}${input.link ? ` ${g2ServiceBlockGuideLink(config, input.link, back)}` : ""}`;
}

function g2UnifiedInstructionSectionsHtml(config, step, sections, productId = "") {
  return sections.map(section => {
    const paragraphs = values => (values || []).map(text => `<p>${g2UnifiedGuideText(text)}</p>`).join("");
    const list = (values, tag) => values?.length ? `<${tag}>${values.map(text => `<li>${g2UnifiedGuideText(text)}</li>`).join("")}</${tag}>` : "";
    const link = item => g2ServiceBlockGuideLink(config, item);
    if (section.inline) {
      const actions = section.ordered.map(({ text, links = [] }) => {
        const linksHtml = links.map(link).filter(Boolean).join(" ");
        return `<li>${g2UnifiedGuideText(text)}${linksHtml ? ` ${linksHtml}` : ""}</li>`;
      }).join("");
      return `<div class="g2u-guide-item"><ol class="g2u-guide-actions">${actions}</ol>${(section.links || []).map(link).join("")}</div>`;
    }
    return `<details class="g2u-guide-item" data-g2-instruction-section="${escapeAttr(section.id)}" data-ui-keeper-key="${escapeAttr(`g2-guide-section:${config.id}:${productId}:${step.step_id}:${section.id}`)}"><summary>${escapeHtml(section.title)}</summary><div>${paragraphs(section.paragraphs)}${list(section.ordered, "ol")}${paragraphs(section.after)}${list(section.bullets, "ul")}${section.urls?.length ? `<ul>${section.urls.map(href => `<li>${link({ label: href, href })}</li>`).join("")}</ul>` : ""}${(section.links || []).map(link).join("")}</div></details>`;
  }).join("");
}
function g2UnifiedCardPanelHtml({ card, scope, status, title, body, hint = "", className = "" }) {
  return `<details id="${escapeAttr(card.id)}" class="g2-check-row g2sb-block g2u-block g2u-panel ${className}" data-card="${escapeAttr(card.id)}" data-g2-scope-kind="${escapeAttr(scope)}" data-ui-keeper-key="g2-panel:${escapeAttr(scope)}:${escapeAttr(card.id)}" ${status === "in_progress" || status === "problem" ? "open" : ""}>
    <summary class="g2-check-title g2sb-header"><span class="g2sb-title">${escapeHtml(title)}</span><span class="g2sb-status status-pill status-${escapeAttr(status)}" data-status="${escapeAttr(status)}">${escapeHtml(STATUS_LABELS[status] || status)}</span></summary>
    <div class="g2sb-body">${hint ? `<p class="g2u-purpose">${escapeHtml(hint)}</p>` : ""}${body}</div>
  </details>`;
}
const G2_STRUCTURED_STEP_BLOCKS = new Set([
  "company-yandex-business", "company-yandex-direct", "company-webmaster",
  "company-ga4", "company-gsc", "company-google-ads", "company-telegram-ads", "product-vk",
]);
function g2SectionedStepChecks(config, productId, record) {
  if (config.verificationStepId)
    return new Map(g2wStepChecks(g2wDef(config.wizardUnitId), productId).map(check => [check.id, check]));
  if (!config.sectioned) return null;
  return new Map(config.steps.map(step => [step.step_id, {
    done: g2ServiceBlockStepDone(config, step, record, productId), valid: true,
  }]));
}

function g2ChecklistStepChecks(config, productId) {
  const def = config.wizardUnitId && g2wDef(config.wizardUnitId);
  return def?.checklistFields ? new Map(g2wStepChecks(def, productId).map(check => [check.id, check])) : null;
}

function g2SectionedStepReady(check) {
  return Boolean(check?.done && check.valid);
}

function g2SectionedStepLabel(check, record, id) {
  if (check && !check.valid) return "Требует проверки";
  if (check?.done) return "Готово";
  const result = record?.steps?.[id]?.result;
  return result === "failed" ? "Проблема" : result ? "Требует проверки" : "Не начато";
}

function g2SectionedGroupProgress(config, group, record, productId, blockStatus, verificationStep, checks) {
  const done = blockStatus === "not_needed" ? 0 : group.steps.filter(step => g2SectionedStepReady(checks.get(step.step_id))).length;
  const requiresCheck = blockStatus !== "not_needed" && group.steps.some(step => checks.get(step.step_id)?.valid === false);
  const count = `${requiresCheck ? "Проверено " : ""}${done} из ${group.steps.length} ${group.steps.length === 1 ? "шага" : "шагов"}`;
  if (blockStatus === "not_needed") return { count, status: "not_needed" };
  const results = config.sectioned ? group.steps.map(step => record?.steps?.[step.step_id]?.result) : [];
  if (results.includes("failed")) return { count, status: "problem" };
  if (group.steps.some(step => step.step_id === verificationStep)) {
    if (blockStatus === "problem") return { count, status: "problem" };
    if (done === group.steps.length && blockStatus !== "ready") {
      const result = record?.verification;
      const def = g2wDef(config.wizardUnitId);
      const input = config.verificationInput;
      const valid = !input || g2wFieldValid(def, productId, input.key);
      const current = valid && result?.fingerprint === g2wInputs(def, productId);
      if (result?.result === "passed" && current) return { count, status: "ready" };
      const action = result && !current ? "Требуется повторное подтверждение" : "Итог не подтверждён";
      return { count: `${count} · ${action}`, status: "in_progress" };
    }
  }
  const started = done || requiresCheck || results.includes("pending");
  return { count, status: done === group.steps.length ? "ready" : started ? "in_progress" : "not_started" };
}

function g2SectionedGroupHtml(config, group, index, productId, record, blockStatus, verificationStep, currentId, checks) {
  const { count, status } = g2SectionedGroupProgress(config, group, record, productId, blockStatus, verificationStep, checks);
  const key = `g2u-section:${config.id}:${productId}:${group.steps[0].step_id}`;
  const open = group.steps.some(step => step.step_id === currentId);
  const steps = group.steps.map((step, stepIndex) => g2UnifiedStepHtml(config, step, stepIndex, productId, record,
    blockStatus === "not_needed", currentId, `${index + 1}.${stepIndex + 1}`, verificationStep, checks.get(step.step_id))).join("");
  return `<details class="g2mu-section g2u-group" data-g2u-section="${index}" data-ui-keeper-key="${escapeAttr(key)}" ${open ? "open" : ""}>
    <summary><h4>${index + 1}. ${escapeHtml(group.title || config.defaultSectionTitle || "Настройка")}</h4><span class="g2mu-section-meta">
      <span data-g2u-section-count>${count}</span><span class="status-pill status-${status}" data-g2u-section-status>${escapeHtml(g2wStatusLabel(status))}</span>
    </span></summary><ol>${steps}</ol></details>`;
}

function g2UnifiedStepFrame({ id, index, status, circle, badge = "", title, description = "", structured = false, content = "", guide = "", guideLinks = "", guideHidden = false, open = false, keeperKey, extraClass = "", number = "", verification = null }) {
  const instructions = `<details class="g2u-guide" data-ui-keeper-key="${escapeAttr(keeperKey)}" ${open ? "open" : ""} ${guideHidden ? "hidden" : ""}><summary>Как сделать</summary><div class="g2u-guide-content">${guide}${guideLinks}</div></details>`;
  const heading = structured
    ? `<h5>${g2UnifiedGuideText(title)}</h5>${description ? `<p>${g2UnifiedGuideText(description)}</p>` : ""}`
    : `<small>Что сделать</small><strong>${g2UnifiedGuideText(title)}</strong>`;
  return `<li class="g2sb-step g2u-step ${extraClass} ${status === "ready" ? "is-done" : ""}" data-g2sb-step-id="${escapeAttr(id)}" data-g2u-step-state="${status}"${verification ? ` data-g2v-owner="${escapeAttr(verification.owner)}" data-g2v-context="${escapeAttr(verification.key)}"` : ""}>
    <div class="g2u-step-head"><span class="g2u-index">${number || String(index + 1).padStart(2, "0")}</span>${circle}<div class="g2u-title">${heading}</div>${badge}</div>
    <div class="g2u-step-body">${structured ? instructions + content : content + instructions}</div></li>`;
}
function g2UnifiedStepHtml(config, step, index, productId, record, notNeeded, currentId, number = "", verificationStep = "", check) {
  const { value, contextHtml, existingField, wizardDef } = g2ServiceBlockFieldParts(config, step, productId, record);
  const review = step.manualReferenceReview ? g2ServiceBlockReferenceReview(config, step, record, productId) : null;
  const status = review ? notNeeded ? "pending" : review.status
    : check ? !notNeeded && g2SectionedStepReady(check) ? "ready" : "pending"
    : g2UnifiedStepState(config, step, record, productId);
  const marked = review ? !notNeeded && review.done : check ? !notNeeded && check.done : status === "ready";
  const cannotMark = notNeeded || (review ? !review.key : step.confirmAfterText && !value);
  const automatic = Boolean(review) || step.resultType === "reference" || typeof step.uiStatusResolver === "function";
  const manual = Boolean(review) || !automatic && ((step.resultType || "checkbox") === "checkbox" || step.confirmAfterText);
  const what = g2ServiceBlockStepValue(config, step, "what", productId);
  const where = g2ServiceBlockStepValue(config, step, "where", productId);
  const how = g2ServiceBlockStepValue(config, step, "how", productId);
  const structured = Boolean(number) || G2_STRUCTURED_STEP_BLOCKS.has(config.id);
  const title = structured && config.g2StepLayout?.edits?.[step.step_id]?.what === undefined
    ? g2ServiceBlockStepValue(config, step, "title", productId) : "";
  const description = structured ? title ? what : how || where : "";
  const troubleshooting = g2ServiceBlockStepValue(config, step, "troubleshooting", productId);
  const reconciliation = g2ServiceBlockStepValue(config, step, "reconciliation", productId);
  const help = g2ServiceBlockSafeHref(g2ServiceBlockStepValue(config, step, "source_url", productId));
  const defaultSections = g2ServiceBlockValue(step.instructionSections, config, step, productId);
  const inlineGuide = defaultSections?.find(section => section.inline);
  const edits = config.g2StepLayout?.edits?.[step.step_id];
  const template = inlineGuide && edits && G2_SERVICE_BLOCK_CONFIGS.get(config.id)?.steps.find(item => item.step_id === step.step_id);
  const customInstructions = template &&
    ((edits.where !== undefined && edits.where !== template.where) ||
      (edits.how !== undefined && edits.how !== template.how));
  const sections = customInstructions ? null : defaultSections;
  const retainedLinks = customInstructions ? inlineGuide.ordered.flatMap(action => action.links || [])
    .map(link => g2ServiceBlockGuideLink(config, link)).filter(Boolean).join(" ") : "";
  const guide = sections ? g2UnifiedInstructionSectionsHtml(config, step, sections, productId) : config.id === "company-webmaster" && step.webmasterGuidance
    ? g2WebmasterGuideHtml(where, how, troubleshooting, reconciliation)
    : [["Где нажать", where], ["Как проверить", how], ["Если не получилось", troubleshooting],
      ["Сверка", reconciliation]].filter(([, text]) => text).map(([label, text]) =>
      `<div class="g2u-guide-item"><span>${label}</span><p>${g2UnifiedGuideText(text)}</p></div>`).join("");
  const additionalHelp = config.id === "company-webmaster" && step.webmasterGuidance
    ? g2ServiceBlockValue(step.additionalHelp, config, step, productId) || [] : [];
  const guideLinks = sections && !sections.some(section => section.inline) ? "" : [help ? { label: "Справка", href: help } : null, ...additionalHelp]
    .filter(Boolean).map(({ label, href }) => ({ label, href: g2ServiceBlockSafeHref(href) }))
    .filter(({ href }) => href).map(({ label, href }) =>
      `<a class="g2sb-help" href="${escapeAttr(href)}" target="_blank" rel="noopener noreferrer">${escapeHtml(label)} ↗</a>`).join("");
  const circle = manual
    ? `<input class="g2u-step-toggle" type="checkbox" ${step.confirmAfterText ? `data-g2sb-confirm="${escapeAttr(step.step_id)}"` : `data-g2sb-step="${escapeAttr(step.step_id)}"`} aria-label="${review ? "Подтвердить вручную. " : ""}Шаг ${number || index + 1}: ${escapeAttr(g2ServiceBlockSafeText(number ? title || what : what))}" ${marked ? "checked" : ""} ${marked && check?.valid === false ? "data-g2u-mark-pending" : ""} ${cannotMark ? "disabled" : ""} ${review && !review.key && !notNeeded ? `title="${review.status === "problem" ? "Сначала устраните зафиксированную проблему" : "Сначала укажите адрес страницы в Gate 0"}"` : ""}>`
    : `<span class="g2u-step-circle" data-g2u-step-circle data-status="${status}" role="img" aria-label="${status === "ready" ? "Готово" : status === "problem" ? "Проблема" : step.pendingLabel || "Не проверено"}">${status === "ready" ? "✓" : status === "problem" ? "!" : ""}</span>`;
  const badge = number && !automatic ? `<span class="g2mu-step-status" data-g2u-manual-status>${escapeHtml(notNeeded ? "Не требуется" : g2SectionedStepLabel(check, record, step.step_id))}</span>` : automatic ? `<span class="g2u-step-badge" data-g2u-step-badge data-status="${status}">${review && !notNeeded ? review.label : status === "ready" ? "Готово" : status === "problem" ? "Проблема" : escapeHtml(step.pendingLabel || "Не проверено")}</span>` : "";
  const textResult = step.resultType === "text"
    ? `<label class="g2sb-result"><span>${escapeHtml(step.resultLabel || "Результат")}</span><input type="text" data-g2sb-step="${escapeAttr(step.step_id)}" value="${escapeAttr(value)}" placeholder="${escapeAttr(step.resultPlaceholder || "Введите результат")}" ${notNeeded ? "disabled" : ""}></label>` : "";
  const autoCheck = g2ServiceBlockValue(step.autoCheck, config, step, productId) && wizardDef && !notNeeded
    ? `<button type="button" class="g2sb-auto" data-g2w-auto="${escapeAttr(wizardDef.id)}" data-g2w-product="${escapeAttr(productId)}">Проверить URL</button>` : "";
  const hasVerification = step.step_id === verificationStep;
  const compact = hasVerification && config.compactVerification;
  const parts = hasVerification && !compact && !config.inlineVerificationGuide ? g2ResultVerificationParts(config, productId) : null;
  const retainStepGuide = step.step_id !== config.verificationStepId || config.g2StepLayout?.edits?.[step.step_id];
  const stepGuide = parts ? `${retainStepGuide ? guide + guideLinks : ""}<div data-g2v-part="header">${parts.header}</div>
    <div data-g2v-part="instructions">${parts.instructions}</div><div data-g2v-part="check">${parts.check}</div>` : guide;
  const mark = number && manual && !compact ? `<div class="g2u-step-actions"><button type="button" data-g2u-mark aria-pressed="${marked}" ${cannotMark ? "disabled" : ""}>Готово</button></div>` : "";
  const resultForm = hasVerification ? g2ServiceBlockVerificationHtml(config, productId, true) : "";
  const input = config.verificationInput;
  const inputHint = input?.stepId === step.step_id
    ? `<small data-g2u-step-hint ${notNeeded || check?.valid !== false ? "hidden" : ""}><span data-g2u-mark-saved ${marked ? "" : "hidden"}>Отметка сохранена. </span>${g2ServiceBlockInputHintHtml(config, input)}</small>` : "";
  return g2UnifiedStepFrame({ id: step.step_id, index, status, circle, badge, title: title || what, description, structured,
    content: `${contextHtml}${existingField}${textResult}${autoCheck}${mark}${inputHint}${resultForm}`, guide: stepGuide,
    guideLinks: parts ? "" : [retainedLinks, guideLinks].filter(Boolean).join(" "), number, verification: hasVerification ? { owner: config.id, key: parts?.key || "" } : null,
    open: currentId === step.step_id, keeperKey: `g2u-guide:${config.id}:${productId}:${step.step_id}` });
}
function g2UnifiedProgressLabel(config, done, status, productId) {
  const count = `${done} из ${config.steps.length} шагов`;
  if (!config.verificationStepId || status === "not_needed") return count;
  const input = config.verificationInput;
  if (input && !g2wFieldValid(g2wDef(config.wizardUnitId), productId, input.key))
    return config.inlineVerificationGuide ? `Проверено ${count}` : `Проверено ${count} · Укажите систему приёма заявок в Gate 0`;
  if (done !== config.steps.length) return count;
  if (status === "problem") return `${count} · Итоговая проверка выявила проблему`;
  return status === "in_progress" && !config.verificationProgressText ? `${count} · Подтвердите результат тестовой заявки` : count;
}

function g2UnifiedProgressHtml(config, done, status, productId) {
  const label = escapeHtml(g2UnifiedProgressLabel(config, done, status, productId));
  if (status === "not_needed" && config.applicabilityLinks) {
    const links = g2ServiceBlockValue(config.applicabilityLinks, config, null, productId)
      .map(link => g2ServiceBlockGuideLink(config, link)).join(" · ");
    if (links) return `${label} · ${links}`;
  }
  if (config.sectioned && ["in_progress", "problem"].includes(status)) {
    const record = g2ServiceBlockRecord(config, productId);
    const next = config.steps.find(step => !g2ServiceBlockStepDone(config, step, record, productId));
    if (next) return `${label} · ${g2ServiceBlockGuideLink(config, {
      stepId: next.step_id, label: `Открыть шаг «${g2UnifiedStepTitle(config, next, productId)}»`,
    })}`;
  }
  const input = config.verificationInput;
  if (config.inlineVerificationGuide && input?.link && status !== "not_needed" &&
    !g2wFieldValid(g2wDef(config.wizardUnitId), productId, input.key))
    return `${label} · ${g2ServiceBlockGuideLink(config, input.link)}`;
  if (config.verificationProgressText && status === "in_progress" && done === config.steps.length) {
    const stepId = g2ServiceBlockVerificationStep(config);
    const target = stepId ? { stepId } : { serviceId: config.id, verification: true };
    return `${label} · ${g2ServiceBlockGuideLink(config, { label: config.verificationProgressText, ...target })}`;
  }
  return label;
}

function g2UnifiedBlockHtml(config, productId = "") {
  if (typeof g2StepServiceConfig === "function") config = g2StepServiceConfig(config, productId);
  if (config.scope === "product" && !productId) throw new TypeError("Блоку продукта нужен product_id");
  const record = g2ServiceBlockRecord(config, productId);
  const status = g2ServiceBlockStatus(config, productId);
  const notNeeded = status === "not_needed";
  const sections = g2SectionedStepChecks(config, productId, record);
  const checklist = g2ChecklistStepChecks(config, productId);
  const checks = sections || checklist;
  const done = checks ? notNeeded ? 0 : [...checks.values()].filter(g2SectionedStepReady).length
    : config.steps.filter(step => g2ServiceBlockStepDone(config, step, record, productId)).length;
  const serviceUrl = g2ServiceBlockSafeHref(g2ServiceBlockValue(config.serviceUrl, config, null, productId));
  const serviceLabel = g2ServiceBlockValue(config.serviceLabel, config, null, productId) || "Открыть сервис";
  const headingId = `g2sb-${config.id}-${productId || "company"}`;
  const groups = g2UnifiedStepGroups(config);
  const currentId = config.steps
    .find(step => checks ? !g2SectionedStepReady(checks.get(step.step_id)) : g2UnifiedStepState(config, step, record, productId) !== "ready")?.step_id || "";
  const verificationStep = g2ServiceBlockVerificationStep(config);
  const editing = typeof g2StepEditingHtml === "function" && g2StepIsEditing("service", config.id, productId);
  // Optional compact layout: a lead summary first, the full step list behind one disclosure.
  const stepsLabel = !editing && typeof config.stepsLabel === "function"
    ? String(config.stepsLabel({ config, product_id: productId, done, total: config.steps.length }) || "") : "";
  let index = 0;
  return `<details class="g2sb-block g2u-block ${notNeeded ? "is-not-needed" : ""}" data-g2sb-id="${escapeAttr(config.id)}" data-g2sb-product-id="${escapeAttr(productId)}" data-ui-keeper-key="g2sb:${escapeAttr(config.scope)}:${escapeAttr(productId)}:${escapeAttr(config.id)}">
    <summary class="g2sb-header"><span class="g2sb-header-main"><span class="g2sb-heading"><strong id="${escapeAttr(headingId)}" class="g2sb-title">${escapeHtml(g2ServiceBlockSafeText(config.title))}</strong><span class="g2sb-status" data-g2sb-status data-status="${status}" aria-live="polite">${escapeHtml(g2ServiceBlockStatusLabel(config, status, productId))}</span></span><span class="g2sb-progress" data-g2sb-progress>${g2UnifiedProgressHtml(config, done, status, productId)}</span><progress class="g2u-progress" value="${done}" max="${config.steps.length}" aria-label="Готовность блока"></progress></span>
    <span class="g2step-heading-actions">${serviceUrl ? `<a href="${escapeAttr(serviceUrl)}" target="_blank" rel="noopener noreferrer">${escapeHtml(g2ServiceBlockSafeText(serviceLabel))} ↗</a>` : `<span class="g2sb-help-note">${escapeHtml(g2ServiceBlockSafeText(config.serviceUnavailableLabel || "Адрес сервиса не указан"))}</span>`}${typeof g2StepHeaderButton === "function" ? g2StepHeaderButton("service", config.id, productId) : ""}</span></summary>
    <div class="g2sb-body">${config.notice ? `<p class="g2sb-notice">${escapeHtml(g2ServiceBlockSafeText(g2ServiceBlockValue(config.notice, config, null, productId)))}</p>` : ""}
      ${typeof config.leadHtml === "function" && !editing ? config.leadHtml({ config, product_id: productId, record, status }) : ""}
      ${stepsLabel ? `<details class="g2sb-steps-more" data-ui-keeper-key="g2sb-steps:${escapeAttr(config.scope)}:${escapeAttr(productId)}:${escapeAttr(config.id)}"><summary>${escapeHtml(stepsLabel)}</summary>` : ""}<div class="g2sb-steps">${editing ? g2StepEditingHtml("service", config, productId, groups, record)
        : sections ? groups.filter(group => group.steps.length).map((group, groupIndex) =>
          g2SectionedGroupHtml(config, group, groupIndex, productId, record, status, verificationStep, currentId, checks)).join("")
        : groups.map(group => `<section class="g2u-group">${group.title ? `<h4>${escapeHtml(group.title)}</h4>` : ""}<ol>${group.steps.map((step) => g2UnifiedStepHtml(config, step, index++, productId, record, notNeeded, currentId, "", "", checklist?.get(step.step_id))).join("")}</ol></section>`).join("")}</div>${stepsLabel ? "</details>" : ""}
      ${config.wizardUnitId && !notNeeded && !verificationStep ? g2ServiceBlockVerificationHtml(config, productId) : ""}
    </div></details>`;
}
function g2UnifiedWizardStepHtml(def, productId, step, index, record, currentId) {
  const id = step[0], done = record?.steps?.[id]?.result === "done";
  const doc = step.g2StepEdit?.source_url !== undefined
    ? g2ServiceBlockSafeHref(step.g2StepEdit.source_url) : g2wDocForStep(step, state, def);
  const openUrl = g2wOpenUrl(def, productId, step);
  const openLabel = def.id === "counter" ? "Открыть с отладкой" : "Открыть адрес";
  const links = `${g2wHasOpenStep(def, step) ? `<a data-g2w-open-step="${escapeAttr(id)}" ${openUrl ? `href="${escapeAttr(openUrl)}"` : "hidden"} target="_blank" rel="noopener noreferrer">${openLabel} ↗</a>` : ""}
    <a data-g2w-doc-step="${escapeAttr(id)}" ${doc ? `href="${escapeAttr(doc)}"` : "hidden"} target="_blank" rel="noopener noreferrer">${[G2W_DOC.metrika, G2W_DOC.vk, G2W_DOC.webmaster].includes(doc) ? "Открыть сервис" : "Инструкция"} ↗</a>`;
  const circle = `<input class="g2u-step-toggle" type="checkbox" data-g2w-step="${escapeAttr(id)}" data-g2w-card="${escapeAttr(def.id)}" data-g2w-product="${escapeAttr(productId)}" aria-label="Шаг ${index + 1}: ${escapeAttr(step[1])}" ${done ? "checked" : ""}>`;
  const auto = step[5] === "auto" ? `<button type="button" class="g2sb-auto" data-g2w-auto="${escapeAttr(def.id)}" data-g2w-product="${escapeAttr(productId)}">Проверить URL</button>` : "";
  const custom = typeof g2StepWizardFieldsHtml === "function" ? g2StepWizardFieldsHtml(def, productId, step, record) : "";
  const instructions = def.id === "domain"
    ? g2UnifiedInstructionSectionsHtml({ id: "company-domain" }, { step_id: id }, g2c2DomainProtectionSections(id), productId)
    : typeof g2StepWizardInstructionsHtml === "function" ? g2StepWizardInstructionsHtml(step) : "";
  return g2UnifiedStepFrame({ id, index, status: done ? "ready" : "pending", circle,
    title: step[1], content: `${g2wFieldHtml(def, productId, step)}${custom}${auto}`, guide: instructions, guideLinks: links,
    guideHidden: !instructions && !doc && !(g2wHasOpenStep(def, step) && openUrl),
    open: id === currentId, keeperKey: `g2u-guide:wizard:${def.id}:${productId}:${id}`, extraClass: "g2w-step" });
}
function g2UnifiedWizardCardHtml(def, productId = "", knownStatus = "") {
  if (typeof g2StepWizardDef === "function") def = g2StepWizardDef(def, productId);
  const status = knownStatus || g2wStatus(def, productId);
  const applicable = g2wApplicability(def, productId);
  const record = g2wRecord(def, productId);
  const done = def.steps.filter(([id]) => record?.steps?.[id]?.result === "done").length;
  const current = def.steps.find(([id]) => record?.steps?.[id]?.result !== "done")?.[0] || "";
  const groups = g2UnifiedStepGroups({ id: `wizard-${def.id}`, steps: def.steps.map(([id]) => ({ step_id: id })), g2StepLayout: def.g2StepLayout,
    stepGroups: def.g2StepLayout?.groups || (def.id === "counter"
      ? [{ title: "Счётчик", steps: ["create", "id", "install"] }, { title: "Проверка", steps: ["check", "visit"] }]
      : [{ title: "Действие", steps: ["action", "add", "type"] }, { title: "Данные цели", steps: ["name", "id"] }, { title: "Проверка", steps: ["test", "report"] }]) });
  const source = G2W_DOC.metrika;
  let index = 0;
  return `<details class="g2w-card g2sb-block g2u-block g2u-wizard ${status === "not_needed" ? "is-not-needed" : ""}" data-g2w-card-view="${escapeAttr(def.id)}" data-g2w-product-id="${escapeAttr(productId)}" data-ui-keeper-key="g2w:${escapeAttr(def.scope)}:${escapeAttr(productId)}:${escapeAttr(def.id)}" ${status === "in_progress" ? "open" : ""}>
    <summary class="g2sb-header"><span class="g2sb-header-main"><span class="g2sb-heading"><strong class="g2sb-title">${escapeHtml(def.title)} · Компания</strong><span class="g2sb-status status-pill status-${status}" data-status="${status}" aria-live="polite">${escapeHtml(g2wStatusLabel(status))}</span></span><small class="g2u-purpose">${escapeHtml(def.purpose)}</small><span class="g2w-card-meta"><span class="g2sb-progress">${done} из ${def.steps.length} шагов</span></span><progress class="g2u-progress" value="${done}" max="${Math.max(1, def.steps.length)}" aria-label="Готовность блока"></progress></span><span class="g2step-heading-actions"><a href="${escapeAttr(source)}" target="_blank" rel="noopener noreferrer">Открыть сервис ↗</a>${typeof g2StepHeaderButton === "function" ? g2StepHeaderButton("wizard", def.id, productId) : ""}</span></summary>
    <div class="g2w-card-body g2sb-body">${applicable === "not_needed" ? '<p class="g2w-note">Канал или сайт для этого маршрута не используется. Настройка не снижает готовность.</p>' : applicable === "pending" ? '<p class="g2w-note">Сначала выберите продукт или укажите, используется ли канал.</p>' : `<div class="g2sb-steps">${typeof g2StepEditingHtml === "function" && g2StepIsEditing("wizard", def.id, productId) ? g2StepEditingHtml("wizard", def, productId, groups, record) : groups.map(group => `<section class="g2u-group">${group.title ? `<h4>${escapeHtml(group.title)}</h4>` : ""}<ol>${group.steps.map(({ step_id }) => g2UnifiedWizardStepHtml(def, productId, def.steps.find(([id]) => id === step_id), index++, record, current)).join("")}</ol></section>`).join("")}</div>${g2ServiceBlockVerificationHtml({ wizardUnitId: def.id }, productId)}`}</div>
  </details>`;
}
function g2ServiceBlockHtml(config, productId = "") {
  g2ServiceBlockRegister(config);
  return g2UnifiedBlockHtml(config, productId);
}

function g2ServiceBlockMountRegistered() {
  const workspace = document.querySelector(".g2w-workspace");
  if (!workspace || !G2_SERVICE_BLOCK_CONFIGS.size) return;
  const productId = guruV194SelectedProduct(state)?.id || "";
  const afterUnits = new Map();
  for (const config of G2_SERVICE_BLOCK_CONFIGS.values()) {
    if (config.customMount || !guruMarketingSetupCardVisible(g2ServiceBlockCardId(config), state)) continue;
    if (config.scope === "product" && !productId) continue;
    const scope = workspace.querySelector(`[data-g2-scope="${config.scope}"]`);
    if (!scope || scope.querySelector(`[data-g2sb-id="${CSS.escape(config.id)}"]`)) continue;
    const legacy = scope?.querySelector(":scope > .g2w-additional");
    const html = g2ServiceBlockHtml(config, config.scope === "product" ? productId : "");
    const before = config.beforeUnit && scope.querySelector(`[data-g2w-card-view="${CSS.escape(config.beforeUnit)}"]`);
    const after = config.afterUnit && scope.querySelector(`[data-g2w-card-view="${CSS.escape(config.afterUnit)}"]`);
    if (before) before.insertAdjacentHTML("beforebegin", html);
    else if (after) {
      const anchor = afterUnits.get(config.afterUnit) || after;
      anchor.insertAdjacentHTML("afterend", html);
      afterUnits.set(config.afterUnit, anchor.nextElementSibling);
    } else if (legacy) legacy.insertAdjacentHTML("beforebegin", html);
    else scope.insertAdjacentHTML("beforeend", html);
  }
  queueMicrotask(() => {
    for (const block of document.querySelectorAll('.g2w-workspace .g2u-block')) {
      if (block.querySelector('.g2u-guide[open]')) continue;
      if (block.classList.contains('g2u-wizard')) {
        const def = g2wDef(block.dataset.g2wCardView);
        const record = def && g2wRecord(def, block.dataset.g2wProductId || '');
        const current = def?.steps.find(([id]) => record?.steps?.[id]?.result !== 'done')?.[0];
        if (current) block.querySelector(`[data-g2sb-step-id="${CSS.escape(current)}"] .g2u-guide`)?.setAttribute('open', '');
        continue;
      }
      const config = G2_SERVICE_BLOCK_CONFIGS.get(block.dataset.g2sbId);
      if (!config || config.verificationStepId) continue;
      const productId = block.dataset.g2sbProductId || '';
      const record = g2ServiceBlockRecord(config, productId);
      const current = config.steps.find(step => g2UnifiedStepState(config, step, record, productId) !== 'ready');
      block.querySelector(`[data-g2sb-step-id="${CSS.escape(current?.step_id || '')}"] .g2u-guide`)?.setAttribute('open', '');
    }
  });
}

const g2ServiceBlockPreviousLegacy = g2wLegacyHtml;
g2wLegacyHtml = function (gate, scope, visibleIds) {
  if (!gate?.cards?.some((card) => card.generatedBy === "gate2-service-block"))
    return g2ServiceBlockPreviousLegacy.apply(this, arguments);
  return g2ServiceBlockPreviousLegacy.call(this, {
    ...gate, cards: gate.cards.filter((card) => card.generatedBy !== "gate2-service-block"),
  }, scope, visibleIds);
};

const g2ServiceBlockPreviousRender = renderGate2Redesign;
renderGate2Redesign = function (gate, cards) {
  const result = g2ServiceBlockPreviousRender.apply(this, arguments);
  if (gate?.id === "gate-2") g2ServiceBlockMountRegistered();
  return result;
};

function g2SectionedServiceRefresh(block, config, productId, record, status, checks) {
  const verificationStep = g2ServiceBlockVerificationStep(config);
  if (!verificationStep && !config.sectioned) return;
  const groups = g2UnifiedStepGroups(config).filter(group => group.steps.length);
  for (const section of block.querySelectorAll("[data-g2u-section]")) {
    const group = groups[section.dataset.g2uSection];
    if (!group) continue;
    const progress = g2SectionedGroupProgress(config, group, record, productId, status, verificationStep, checks);
    section.querySelector("[data-g2u-section-count]").textContent = progress.count;
    const badge = section.querySelector("[data-g2u-section-status]");
    badge.textContent = g2wStatusLabel(progress.status);
    badge.className = `status-pill status-${progress.status}`;
  }
  for (const row of block.querySelectorAll("[data-g2sb-step-id]")) {
    const id = row.dataset.g2sbStepId;
    const check = checks.get(id);
    const badge = row.querySelector("[data-g2u-manual-status]");
    if (badge) badge.textContent = status === "not_needed" ? "Не требуется" : g2SectionedStepLabel(check, record, id);
    const hint = row.querySelector("[data-g2u-step-hint]");
    if (hint) {
      hint.hidden = status === "not_needed" || check?.valid !== false;
      hint.querySelector("[data-g2u-mark-saved]").hidden = !check?.done;
    }
    const mark = row.querySelector("[data-g2u-mark]");
    const control = row.querySelector('.g2u-step-toggle[type="checkbox"]');
    if (control) {
      control.checked = status !== "not_needed" && Boolean(check?.done);
      control.toggleAttribute("data-g2u-mark-pending", control.checked && check?.valid === false);
    }
    if (mark && control) {
      mark.disabled = control.disabled;
      mark.setAttribute("aria-pressed", String(control.checked));
    }
  }
}

function g2ServiceBlockRefresh(block, config, productId) {
  if (typeof g2StepServiceConfig === "function") config = g2StepServiceConfig(config, productId);
  const status = g2ServiceBlockStatus(config, productId);
  const record = g2ServiceBlockRecord(config, productId);
  const sections = g2SectionedStepChecks(config, productId, record);
  const checks = sections || g2ChecklistStepChecks(config, productId);
  const done = checks ? status === "not_needed" ? 0 : [...checks.values()].filter(g2SectionedStepReady).length
    : config.steps.filter(step => g2ServiceBlockStepDone(config, step, record, productId)).length;
  const statusNode = block.querySelector("[data-g2sb-status]");
  const progressNode = block.querySelector("[data-g2sb-progress]");
  if (statusNode) statusNode.textContent = g2ServiceBlockStatusLabel(config, status, productId);
  if (progressNode) {
    const progress = g2UnifiedProgressHtml(config, done, status, productId);
    if (progressNode.innerHTML !== progress) progressNode.innerHTML = progress;
  }
  if (block.classList.contains("g2u-block")) {
    if (statusNode) statusNode.dataset.status = status;
    const meter = block.querySelector(".g2u-progress");
    if (meter) meter.value = done;
  }
  block.classList.toggle("is-not-needed", status === "not_needed");
  for (const step of config.steps) {
    const control = [...block.querySelectorAll("[data-g2sb-step]")]
      .find((node) => node.dataset.g2sbStep === step.step_id);
    const row = block.querySelector(`[data-g2sb-step-id="${CSS.escape(step.step_id)}"]`);
    const review = g2ServiceBlockReferenceReview(config, step, record, productId);
    const ready = review ? status !== "not_needed" && review.done : checks ? status !== "not_needed" && g2SectionedStepReady(checks.get(step.step_id))
      : g2ServiceBlockStepDone(config, step, record, productId);
    row?.classList.toggle("is-done", ready);
    if (block.classList.contains("g2u-block") && row) {
      const stepState = review ? status === "not_needed" ? "pending" : review.status
        : checks ? ready ? "ready" : "pending" : g2UnifiedStepState(config, step, record, productId);
      row.dataset.g2uStepState = stepState;
      const circle = row.querySelector("[data-g2u-step-circle]");
      const badge = row.querySelector("[data-g2u-step-badge]");
      const label = review && status !== "not_needed" ? review.label : stepState === "ready" ? "Готово" : stepState === "problem" ? "Проблема" : step.pendingLabel || "Не проверено";
      if (circle) { circle.dataset.status = stepState; circle.textContent = stepState === "ready" ? "✓" : stepState === "problem" ? "!" : ""; circle.setAttribute("aria-label", label); }
      if (badge) { badge.dataset.status = stepState; badge.textContent = label; }
    }
    if (control) {
      control.disabled = status === "not_needed" || Boolean(review && !review.key);
      if (step.checklistContext && control.type === "checkbox") control.checked = Boolean(checks?.get(step.step_id)?.done);
      if (review) {
        control.checked = ready;
        control.title = !review.key && status !== "not_needed" ? review.status === "problem"
          ? "Сначала устраните зафиксированную проблему" : "Сначала укажите адрес страницы в Gate 0" : "";
      }
    }

    const confirmation = row?.querySelector("[data-g2sb-confirm]");
    if (confirmation) confirmation.disabled = status === "not_needed" ||
      !String(record?.steps?.[step.step_id]?.params?.value || "").trim();
  }
  if (block.classList.contains("g2u-block") && !sections) {
    const current = config.steps.find(step => checks ? !g2SectionedStepReady(checks.get(step.step_id))
      : g2UnifiedStepState(config, step, record, productId) !== "ready")?.step_id;
    for (const guide of block.querySelectorAll(".g2u-guide")) {
      const row = guide.closest("[data-g2sb-step-id]");
      if (row?.dataset.g2sbStepId === current && !block.querySelector(".g2u-guide[open]")) guide.open = true;
    }
  }
  if (sections) g2SectionedServiceRefresh(block, config, productId, record, status, sections);
  if (config.id === "company-domain") g2c2DomainRefreshInstructions(block);
  if (config.wizardUnitId) {
    g2ResultVerificationRefresh(block, config, productId);
    const def = g2wDef(config.wizardUnitId);
    const passed = block.querySelector('[data-g2w-verify="passed"]');
    if (passed) {
      const form = passed.closest(".g2w-verify");
      if (form?.hasAttribute("data-g2u-inline-verification")) form.hidden = status === "not_needed";
      g2ServiceBlockRefreshVerificationControls(form, config, productId);
    }
    const verification = block.querySelector("[data-g2w-verify-state]");
    if (verification) {
      verification.textContent = g2wVerificationLabel(def, productId);
      if (config.compactVerification) verification.hidden = !record?.verification;
    }
    const auto = block.querySelector("[data-g2w-auto-state]");
    if (auto) auto.textContent = g2wAutoLabel(def, productId);
  }
}

function g2ServiceBlockRefreshInputStep(block, config, step, record, productId) {
  if (config.verificationStepId || config.sectioned || step.checklistContext) {
    g2ServiceBlockRefresh(block, config, productId);
    return;
  }
  const row = block.querySelector(`[data-g2sb-step-id="${CSS.escape(step.step_id)}"]`);
  const progress = block.querySelector("[data-g2sb-progress]");
  if (!row || !progress) return;
  const wasDone = row.classList.contains("is-done");
  const done = g2ServiceBlockStepDone(config, step, record, productId);
  if (wasDone === done) return;
  row.classList.toggle("is-done", done);
  if (block.classList.contains("g2u-block")) row.dataset.g2uStepState = done ? "ready" : "pending";
  const count = Math.max(0, (Number.parseInt(progress.textContent, 10) || 0) + (done ? 1 : -1));
  progress.textContent = `${count} из ${config.steps.length} шагов`;
  if (block.classList.contains("g2u-block")) {
    const meter = block.querySelector(".g2u-progress");
    if (meter) meter.value = count;
  }
  if (!config.statusResolver) {
    const status = count === config.steps.length ? "ready" : count ? "in_progress" : "not_started";
    const label = block.querySelector("[data-g2sb-status]");
    if (label) label.textContent = g2ServiceBlockStatusLabel(config, status, productId);
  }
}

const g2ServiceBlockPreviousRefresh = g2wRefresh;
g2wRefresh = function (options = {}) {
  const result = g2ServiceBlockPreviousRefresh.apply(this, arguments);
  const affected = g2wAffectedIds(options.changedCardId, options.field);
  document.querySelectorAll(".g2w-workspace [data-g2sb-id]").forEach((block) => {
    const config = G2_SERVICE_BLOCK_CONFIGS.get(block.dataset.g2sbId);
    if (config && (!affected || affected.has(config.wizardUnitId) || config.id === options.changedServiceId))
      g2ServiceBlockRefresh(block, config, block.dataset.g2sbProductId || "");
  });
  return result;
};

let g2ServiceBlockPendingCommit = null;
function g2ServiceBlockFlushCommit(refreshUi = true) {
  const pending = g2ServiceBlockPendingCommit;
  if (!pending) return;
  g2ServiceBlockPendingCommit = null;
  clearTimeout(pending.timer);
  guruQueueWorkspaceSave({ durable: true, workspace: pending.workspace, projectId: pending.projectId });
  if (refreshUi && state === pending.workspace && activeProjectId === pending.projectId && activeGateId === "gate-2") {
    g2wRefresh({ changedCardId: pending.changedCardId, changedServiceId: pending.changedServiceId,
      stepToggle: pending.stepToggle });
    if (pending.refreshProductSelector && typeof guruV194ScheduleProductSelectorRefreshV1 === "function")
      guruV194ScheduleProductSelectorRefreshV1();
  }
}
function g2ServiceBlockScheduleCommit(changedCardId, changedServiceId, refreshProductSelector, stepToggle = false) {
  if (!state || !activeProjectId) return;
  // A tab closed before the scheduled flush must still save this edit.
  if (typeof _guruTabDirty !== "undefined") _guruTabDirty = true;
  if (g2ServiceBlockPendingCommit && (g2ServiceBlockPendingCommit.workspace !== state ||
      g2ServiceBlockPendingCommit.projectId !== activeProjectId)) g2ServiceBlockFlushCommit();
  if (g2ServiceBlockPendingCommit) {
    if (g2ServiceBlockPendingCommit.changedCardId !== changedCardId)
      g2ServiceBlockPendingCommit.changedCardId = "";
    if (g2ServiceBlockPendingCommit.changedServiceId !== changedServiceId)
      g2ServiceBlockPendingCommit.changedServiceId = "";
    g2ServiceBlockPendingCommit.refreshProductSelector ||= refreshProductSelector;
    g2ServiceBlockPendingCommit.stepToggle &&= stepToggle;
    clearTimeout(g2ServiceBlockPendingCommit.timer);
    g2ServiceBlockPendingCommit.timer = setTimeout(g2ServiceBlockFlushCommit, 180);
    return;
  }
  const pending = { workspace: state, projectId: activeProjectId,
    changedCardId, changedServiceId, refreshProductSelector, stepToggle,
    timer: null };
  g2ServiceBlockPendingCommit = pending;
  pending.timer = setTimeout(g2ServiceBlockFlushCommit, 180);
}
window.addEventListener("pagehide", () => g2ServiceBlockFlushCommit(false));

function g2ServiceBlockStore(target, commit) {
  const block = target.closest("[data-g2sb-id]");
  const baseConfig = G2_SERVICE_BLOCK_CONFIGS.get(block?.dataset.g2sbId);
  const productId = block?.dataset.g2sbProductId || "";
  const config = typeof g2StepServiceConfig === "function" ? g2StepServiceConfig(baseConfig, productId) : baseConfig;
  const step = config?.steps.find((item) => item.step_id === (target.dataset.g2sbStep || target.dataset.g2sbConfirm));
  if (!block || !step || (config.scope === "product" && !productId) ||
      g2ServiceBlockApplicability(config, productId) === "not_needed") return;
  const review = g2ServiceBlockReferenceReview(config, step, g2ServiceBlockRecord(config, productId), productId);
  if (review && (!review.key || target.type !== "checkbox" ||
      (config.scope === "product" && guruV194SelectedProduct(state)?.id !== productId))) {
    if (target.type === "checkbox") target.checked = review.done;
    return;
  }
  g2ServiceBlockEnsureCard(config);
  const record = g2ServiceBlockRecord(config, productId, true);
  if (!record) return;
  const previous = record.steps[step.step_id];
  const isText = target.type === "text";
  const isConfirmation = Boolean(target.dataset.g2sbConfirm);
  const value = isText ? target.value.trim() : isConfirmation ? String(previous?.params?.value || "") : "";
  const result = isText ? (step.confirmAfterText
    ? value && value === String(previous?.params?.value || "") && previous?.result === "done" ? "done" : "pending"
    : value ? "done" : "pending") : (target.checked ? "done" : "pending");
  const wizardDef = config.wizardUnitId ? g2wDef(config.wizardUnitId) : null;
  const wizardStep = wizardDef?.steps.find((item) => item[0] === step.step_id);
  const baseline = isText ? G2_SERVICE_BLOCK_INPUT_START.get(target) : previous;
  const checklistContext = step.checklistContext && g2ServiceBlockValue(step.checklistContext, config, step, productId);
  if (commit && baseline && (baseline.result !== result ||
      (checklistContext && baseline.params?.checklistContextV1 !== checklistContext) ||
      String(baseline.params?.value || "") !== value ||
      (review && baseline.params?.referenceReviewKey !== review.key)))
    (record.history ||= []).push({ ...baseline, params: { ...baseline.params } });
  record.steps[step.step_id] = {
    step_id: step.step_id, scope: config.scope, project_id: guruV194ProjectId(),
    product_id: productId, result, params: { ...(review ? { referenceReviewKey: review.key } : {}),
      ...(checklistContext ? { checklistContextV1: checklistContext } : {}), ...(isText || isConfirmation ? { value } : wizardStep?.[2]
      ? { [wizardStep[2]]: g2wValue(wizardDef, productId, wizardStep[2]) } : {}),
      ...(previous?.params?.customFields ? { customFields: previous.params.customFields } : {}) },
    verification_type: review ? "manual_technical_review" : step.verification_type || "self_reported_action",
    source_url: g2ServiceBlockSafeHref(g2ServiceBlockStepValue(config, step, "source_url", productId)),
    checked_at: new Date().toISOString(),
  };
  if (commit) {
    G2_SERVICE_BLOCK_INPUT_START.delete(target);
    guruGateReadinessCache.delete("gate-2");
    g2ServiceBlockScheduleCommit(config.wizardUnitId || "__service_only__", config.id,
      config.scope === "product" || g2wAffectsProductReadiness(config.wizardUnitId),
      target.type === "checkbox" && !step.uiStatusResolver && !step.doneResolver);
    if (target.type === "checkbox" && !step.uiStatusResolver && !step.doneResolver) {
      // The queued refresh recomputes dependent and automatic statuses after
      // the browser paints. Manual feedback needs only this row right now.
      g2ServiceBlockRefreshInputStep(block, config, step, record, productId);
      if (config.verificationStepId || config.sectioned || step.checklistContext) return;
      const row = block.querySelector(`[data-g2sb-step-id="${CSS.escape(step.step_id)}"]`);
      const circle = row?.querySelector("[data-g2u-step-circle]");
      const badge = row?.querySelector("[data-g2u-step-badge]");
      const stepState = result === "done" ? "ready" : "pending";
      if (row) row.dataset.g2uStepState = stepState;
      if (circle) {
        circle.dataset.status = stepState;
        circle.textContent = stepState === "ready" ? "✓" : "";
        circle.setAttribute("aria-label", stepState === "ready" ? "Готово" : "Не проверено");
      }
      if (badge) {
        badge.dataset.status = stepState;
        badge.textContent = stepState === "ready" ? "Готово" : "Не проверено";
      }
      const current = [...block.querySelectorAll("[data-g2sb-step-id]")]
        .find(item => item.dataset.g2uStepState !== "ready")?.dataset.g2sbStepId;
      for (const guide of block.querySelectorAll(".g2u-guide"))
        guide.open = guide.closest("[data-g2sb-step-id]")?.dataset.g2sbStepId === current;
    } else nowGuideWithReadPass(() => {
      g2ServiceBlockRefresh(block, config, productId);
      if (!review && block.classList.contains("g2u-block") && !config.verificationStepId && !config.sectioned) {
        const current = config.steps
          .find(item => g2UnifiedStepState(config, item, record, productId) !== "ready")?.step_id;
        for (const guide of block.querySelectorAll(".g2u-guide"))
          guide.open = guide.closest("[data-g2sb-step-id]")?.dataset.g2sbStepId === current;
      }
    });
  } else {
    flashSaving({ skipProductSelectorRefresh: true });
    g2ServiceBlockRefreshInputStep(block, config, step, record, productId);
  }
}

document.addEventListener("focusin", (event) => {
  const target = event.target?.closest?.('[data-g2sb-step][type="text"]');
  if (!target) return;
  const block = target.closest("[data-g2sb-id]");
  const config = G2_SERVICE_BLOCK_CONFIGS.get(block?.dataset.g2sbId);
  const previous = config && g2ServiceBlockRecord(config, block.dataset.g2sbProductId || "")
    ?.steps?.[target.dataset.g2sbStep];
  if (previous) G2_SERVICE_BLOCK_INPUT_START.set(target, { ...previous, params: { ...previous.params } });
});
document.addEventListener("input", (event) => {
  const target = event.target?.closest?.('[data-g2sb-step][type="text"]');
  if (target) {
    g2ServiceBlockStore(target, false);
    const confirm = target.closest("[data-g2sb-step-id]")?.querySelector("[data-g2sb-confirm]");
    if (confirm) {
      confirm.disabled = !target.value.trim();
      if (confirm.disabled) confirm.checked = false;
    }
  }
});
document.addEventListener("click", (event) => {
  const mark = event.target?.closest?.("[data-g2u-mark]");
  if (mark) mark.closest("[data-g2sb-step-id]")?.querySelector('.g2u-step-toggle[type="checkbox"]')?.click();
});
document.addEventListener("change", (event) => {
  const target = event.target?.closest?.("[data-g2sb-step], [data-g2sb-confirm]");
  if (target) g2ServiceBlockStore(target, true);
});

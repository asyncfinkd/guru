/* ================================================================
   v2.3.94 — Gate 4 строится вокруг той же карты 5A, что и Gate 3.

   Важный инвариант: этот слой меняет только представление. Карточки
   card-147..169, все instructionRows и записи campaigns остаются в
   исходных хранилищах и продолжают адресоваться стабильными ключами.
   ================================================================ */

const G4_FUNNEL_READINESS_VERSION_V294 = "gate4-funnel-readiness-v294";

/* ================================================================
   v2.3.98 — единая SMM-стратегия проекта в Aware.

   Хранилище намеренно находится в корне workspace, а не в product-
   scoped структурах Gate 4: стратегия создаётся один раз на проект и
   остаётся той же при переключении категории или товара.
   ================================================================ */

const G4_SMM_STRATEGY_VERSION_V298 = "gate4-smm-strategy-v298";
const G4_SMM_PRINCIPLE_V298 =
  "Одно вертикальное видео = одна единица контента, даже если опубликовано на нескольких площадках.";
const G4_SMM_THRESHOLDS_NOTE_V298 =
  "Применяется к просмотрам, сохранениям, подпискам и заявкам. Сравнение — с типичным результатом аккаунта, не с абсолютным числом.";

/* One registry for format/platform capability. Unknown limits stay null: they
   must not silently become invented publication rules. */
const SMM_FORMAT_PLATFORM_MATRIX = Object.freeze(([
  [1, "vk", "VK Клипы", "Клипы", "video", "9:16", null, null, "vertical-video", "Первые кадры должны объяснять, зачем смотреть дальше."],
  [1, "rutube", "RUTUBE Shorts", "Shorts", "video", "9:16", null, null, "vertical-video", "Проверьте кадрирование короткой вертикальной версии."],
  [1, "instagram", "Instagram Reels", "Reels", "video", "9:16", null, null, "reels", "Ключевые элементы держите в safe zone."],
  [1, "tiktok", "TikTok", "Видео", "video", "9:16", null, null, "vertical-video", "Хук должен работать с первых секунд; оставьте место для интерфейса."],
  [1, "youtube", "YouTube Shorts", "Shorts", "video", "9:16", null, 180, "shorts", "Учитывайте название и вертикальную композицию."],
  [2, "vk", "ВКонтакте", "Фото / кейс", "image", null, null, null, "feed", ""],
  [2, "telegram", "Telegram", "Пост с фото", "image", null, null, null, "message", ""],
  [2, "max", "MAX", "Пост с фото", "image", null, null, null, "message", ""],
  [2, "instagram", "Instagram", "Публикация", "image", null, null, null, "feed", ""],
  [3, "vk", "ВКонтакте", "Карусель", "image", null, null, null, "carousel", ""],
  [3, "instagram", "Instagram", "Карусель", "image", null, null, null, "carousel", ""],
  [4, "dzen", "Дзен", "Статья", "optional", null, null, null, "article", ""],
  [4, "telegram", "Telegram", "Пост", "optional", null, null, null, "message", ""],
  [4, "vk", "ВКонтакте", "Статья / пост", "optional", null, null, null, "article", ""],
  [4, "max", "MAX", "Пост", "optional", null, null, null, "message", ""],
  [5, "vk", "ВКонтакте", "История", "image-or-video", "9:16", null, null, "story", "Оставьте пространство для элементов интерфейса."],
  [5, "telegram", "Telegram", "История канала", "image-or-video", "9:16", null, null, "story", "Для истории канала нужны доступ и права администратора."],
  [5, "instagram", "Instagram", "Stories", "image-or-video", "9:16", null, null, "story", "Оставьте пространство для элементов интерфейса."],
  [6, "vk", "VK Видео", "Длинное видео", "video", null, null, null, "video", ""],
  [6, "rutube", "RUTUBE", "Длинное видео", "video", null, null, null, "video", ""],
  [6, "youtube", "YouTube", "Длинное видео", "video", null, null, null, "video", ""],
]).map(([number, platform_id, display_name, native_format, media_type, aspect_ratio, duration_min, duration_max, preview_model, platform_notes]) => {
  const isShorts = number === 1 && platform_id === "youtube";
  const source_url = isShorts ? "https://support.google.com/youtube/answer/12779649?co=GENIE.Platform%3DAndroid&hl=en"
    : number === 1 && platform_id === "tiktok" ? "https://ads.tiktok.com/business/en/creative-codes"
      : number === 5 && platform_id === "telegram" ? "https://telegram.org/blog/channel-stories" : "";
  // These parts describe the visible reading order, not extra persisted content.
  // The format/platform pair is the only preview key; a platform alone is not enough.
  const preview_parts = number === 1 ? platform_id === "youtube"
    ? ["media", "video_controls", "author", "title", "caption"]
    : ["media", "video_controls", "author", "caption"]
    : number === 2 ? platform_id === "instagram"
      ? ["author", "media", "actions", "caption"]
      : platform_id === "telegram" ? ["author", "media", "caption", "reactions", "views", "comments"]
        : platform_id === "max" ? ["author", "media", "caption", "reactions", "views"]
          : ["author", "media", "caption", "actions"]
      : number === 3 ? platform_id === "instagram"
        ? ["author", "media", "carousel_position", "actions", "caption"]
        : ["author", "media", "carousel_position", "caption", "actions"]
        : number === 4 ? platform_id === "dzen"
          ? ["author", "title", "media", "caption", "actions"]
          : platform_id === "telegram" ? ["author", "media", "caption", "reactions", "views", "comments"]
            : platform_id === "max" ? ["author", "media", "caption", "reactions", "views"]
              : ["author", "media", "caption", "actions"]
          : number === 5 ? ["media", "story_progress", "author", "caption"]
            : platform_id === "youtube" ? ["media", "author", "title", "caption", "actions"]
              : ["author", "media", "caption", "actions"];
  const needsMedia = media_type !== "optional";
  const title_supported = platform_id === "youtube" || platform_id === "dzen";
  const link_supported = !["instagram", "tiktok"].includes(platform_id);
  const orientation = isShorts ? "square-or-vertical" : aspect_ratio === "9:16" ? "vertical" : null;
  const validation_rules = Object.freeze({ media_kind: media_type, orientation,
    duration_max_seconds: duration_max, title_max_characters: platform_id === "youtube" ? 100 : null });
  const chrome = number === 1 ? ({
    vk: { top: "Клипы", actions: ["♡", "◌", "↗"] },
    rutube: { top: "RUTUBE Shorts", actions: ["♡", "◌", "↗"] },
    instagram: { top: "Reels", actions: ["♡", "◌", "↗", "♫"] },
    tiktok: { top: "Для вас", actions: ["♡", "◌", "↗", "♫"] },
    youtube: { top: "Shorts", actions: ["♡", "◌", "↗", "⋮"] },
  })[platform_id] : number === 5 ? { top: display_name, actions: [] } : { top: "", actions: [] };
  const preview_chrome = Object.freeze({ top: chrome.top, actions: Object.freeze(chrome.actions) });
  return Object.freeze({ format_id: `g4-smm-format-v298-${number}`, platform_id, display_name,
    supported: true, native_format, aspect_ratio: isShorts ? "square-or-vertical" : aspect_ratio,
    duration_min, duration_max, media_type,
    native_content_type: native_format,
    duration: Object.freeze({ min_seconds: duration_min, max_seconds: duration_max }),
    media_requirements: Object.freeze({ kind: media_type, orientation }),
    title_model: Object.freeze({ supported: title_supported, max_characters: validation_rules.title_max_characters }),
    text_model: Object.freeze({ supported: true }),
    link_model: Object.freeze({ supported: link_supported, placement: link_supported ? "text" : null }),
    cta_model: Object.freeze({ supported: true, placement: "text" }),
    validation_rules, preview_renderer: `smm-${number}-${platform_id}`,
    preview_parts: Object.freeze(preview_parts), preview_chrome,
    title_supported,
    title_max: platform_id === "youtube" ? 100 : null,
    description_supported: true, link_supported,
    cta_supported: true, safe_zone: Boolean(aspect_ratio),
    platform_notes, preview_model, source_url, verified_at: source_url ? "2026-10-15" : null });
}));
const G4_SMM_MISSING_ASSETS_V529 = new Set();

function g4SmmMatrixRowsV529(formatId) {
  return SMM_FORMAT_PLATFORM_MATRIX.filter((row) => row.format_id === guruV185Text(formatId));
}

function g4SmmPairProfileV529(formatId, platformId) {
  return g4SmmMatrixRowsV529(formatId)
    .find((row) => row.platform_id === g4SmmPlatformIdV529(platformId)) || null;
}

function g4SmmFormatLegacyPlatformsV529(format) {
  const supported = new Set(g4SmmMatrixRowsV529(format?.id).map((row) => row.platform_id));
  return guruV185Text(format?.platforms).split(",").map((value) => value.trim())
    .filter((value) => value && !supported.has(g4SmmPlatformIdV529(value)));
}

function g4SmmPlatformIdV529(value) {
  const label = guruV185Text(value).toLocaleLowerCase("ru-RU");
  if (/^vk|вконтакте|клипы/.test(label)) return "vk";
  if (/rutube/.test(label)) return "rutube";
  if (/instagram|reels/.test(label)) return "instagram";
  if (/tiktok/.test(label)) return "tiktok";
  if (/youtube/.test(label)) return "youtube";
  if (/telegram/.test(label)) return "telegram";
  if (/^max$/i.test(label)) return "max";
  if (/дзен/.test(label)) return "dzen";
  return label;
}

const G4_SMM_DEFAULT_FORMATS_V298 = Object.freeze([
  Object.freeze({
    id: "g4-smm-format-v298-1",
    format: "Короткое вертикальное видео",
    task: "Охват, новая аудитория",
  }),
  Object.freeze({
    id: "g4-smm-format-v298-2",
    format: "Фото / кейс",
    task: "Доверие, результат",
  }),
  Object.freeze({
    id: "g4-smm-format-v298-3",
    format: "Карусель / подборка",
    task: "Объяснение, сохранения",
  }),
  Object.freeze({
    id: "g4-smm-format-v298-4",
    format: "Экспертный текст / статья",
    task: "Глубина, поиск, доверие",
  }),
  Object.freeze({
    id: "g4-smm-format-v298-5",
    format: "Stories",
    task: "Удержание, контакт",
  }),
  Object.freeze({
    id: "g4-smm-format-v298-6",
    format: "Длинное видео",
    task: "Глубокое раскрытие темы",
  }),
].map((row) => Object.freeze({ ...row,
  enabledPlatformIds: Object.freeze(g4SmmMatrixRowsV529(row.id).map((entry) => entry.platform_id)),
  platforms: g4SmmMatrixRowsV529(row.id).map((entry) => entry.display_name).join(", "),
})));

const G4_SMM_DEFAULT_TOPICS_V298 = Object.freeze([
  "Проблема → решение",
  "До / после",
  "Полезное объяснение",
  "Процесс / backstage",
  "Кейс / результат",
  "Тренд / реактивный контент",
]);

function g4SmmStrategyEnsureV298(workspace = state) {
  if (!workspace || typeof workspace !== "object") return null;
  const current = workspace.gate4SmmStrategyV298;
  const strategy = current && typeof current === "object" && !Array.isArray(current)
    ? current
    : {};
  strategy.version = G4_SMM_STRATEGY_VERSION_V298;
  strategy.volume = strategy.volume && typeof strategy.volume === "object"
    ? strategy.volume
    : {};
  const volumeDefaults = {
    shortVideos: 3,
    carousels: 1,
    cases: 1,
    storiesMin: 5,
    storiesMax: 7,
  };
  Object.entries(volumeDefaults).forEach(([key, value]) => {
    if (!Number.isFinite(Number(strategy.volume[key]))) strategy.volume[key] = value;
    else strategy.volume[key] = Math.max(0, Number(strategy.volume[key]));
  });
  strategy.planningPeriod = strategy.planningPeriod && typeof strategy.planningPeriod === "object"
    ? strategy.planningPeriod
    : {};
  const planningCount = Number(strategy.planningPeriod.count);
  strategy.planningPeriod.count = Number.isFinite(planningCount) && planningCount > 0
    ? Math.min(999, Math.round(planningCount))
    : 1;
  if (!["week", "month", "quarter", "year"].includes(strategy.planningPeriod.unit))
    strategy.planningPeriod.unit = "week";
  if (!Array.isArray(strategy.formats)) {
    strategy.formats = G4_SMM_DEFAULT_FORMATS_V298.map((row) => ({ ...row }));
  } else {
    strategy.formats = strategy.formats.map((row, index) => {
      const id = guruV185Text(row?.id) || `g4-smm-format-v298-${index + 1}`;
      const allowed = new Set(g4SmmMatrixRowsV529(id).map((pair) => pair.platform_id));
      const oldIds = guruV185Text(row?.platforms).split(",").map(g4SmmPlatformIdV529);
      const ids = Array.isArray(row?.enabledPlatformIds) ? row.enabledPlatformIds : oldIds;
      return { id, format: guruV185Text(row?.format), task: guruV185Text(row?.task),
        platforms: guruV185Text(row?.platforms),
        enabledPlatformIds: g3ProductJourneyUnique(ids.map(g4SmmPlatformIdV529)
          .filter((platformId) => allowed.has(platformId))) };
    });
  }
  if (!Array.isArray(strategy.topics)) {
    strategy.topics = G4_SMM_DEFAULT_TOPICS_V298.map((value, index) => ({
      id: `g4-smm-topic-v298-${index + 1}`,
      value,
    }));
  } else {
    strategy.topics = strategy.topics.map((row, index) => ({
      id: guruV185Text(row?.id) || `g4-smm-topic-v298-${index + 1}`,
      value: guruV185Text(typeof row === "string" ? row : row?.value),
    }));
  }
  strategy.thresholds = strategy.thresholds && typeof strategy.thresholds === "object"
    ? strategy.thresholds
    : {};
  const thresholdDefaults = { weakMax: 70, normalMax: 130, strongMax: 200 };
  Object.entries(thresholdDefaults).forEach(([key, value]) => {
    if (!Number.isFinite(Number(strategy.thresholds[key]))) strategy.thresholds[key] = value;
    else strategy.thresholds[key] = Math.max(0, Number(strategy.thresholds[key]));
  });
  /* v2.3.109 — устаревший общий список ядра/дистрибуции удалён.
     Рабочие площадки хранятся только в соответствующих форматах. */
  if (Object.prototype.hasOwnProperty.call(strategy, "platforms")) delete strategy.platforms;
  workspace.gate4SmmStrategyV298 = strategy;
  workspace.project = workspace.project || {};
  const log = workspace.project._gate4SmmStrategyLogV298;
  if (log?.id !== G4_SMM_STRATEGY_VERSION_V298) {
    workspace.project._gate4SmmStrategyLogV298 = {
      id: G4_SMM_STRATEGY_VERSION_V298,
      status: "initialized",
      scope: "company_project",
      productScoped: false,
      defaultFormats: G4_SMM_DEFAULT_FORMATS_V298.length,
      defaultTopics: G4_SMM_DEFAULT_TOPICS_V298.length,
      createdAt: new Date().toISOString(),
    };
  }
  return strategy;
}

function g4SmmStrategyQuarterV298(weekly) {
  return Math.round((Math.max(0, Number(weekly) || 0) * 12) / 10) * 10;
}

function g4SmmStrategyTotalsV298(strategy = g4SmmStrategyEnsureV298()) {
  const volume = strategy?.volume || {};
  const weeklyMin =
    Math.max(0, Number(volume.shortVideos) || 0) +
    Math.max(0, Number(volume.carousels) || 0);
  const weeklyMax = weeklyMin + Math.max(0, Number(volume.cases) || 0);
  return {
    weeklyMin,
    weeklyMax,
    quarterMin: g4SmmStrategyQuarterV298(weeklyMin),
    quarterMax: g4SmmStrategyQuarterV298(weeklyMax),
  };
}

function g4SmmStrategyRangeV298(min, max) {
  return Number(min) === Number(max) ? String(min) : `${min}-${max}`;
}

function g4SmmStrategyTotalTextV298(strategy = g4SmmStrategyEnsureV298()) {
  const total = g4SmmStrategyTotalsV298(strategy);
  return `Итого: ${g4SmmStrategyRangeV298(total.weeklyMin, total.weeklyMax)} основных публикаций в неделю, ≈${g4SmmStrategyRangeV298(total.quarterMin, total.quarterMax)} за квартал`;
}

const G4_SMM_PERIOD_UNITS_V304 = Object.freeze([
  Object.freeze({ key: "week", label: "Недели", weeks: 1, forms: ["неделю", "недели", "недель"] }),
  Object.freeze({ key: "month", label: "Месяцы", weeks: 52 / 12, forms: ["месяц", "месяца", "месяцев"] }),
  Object.freeze({ key: "quarter", label: "Кварталы", weeks: 13, forms: ["квартал", "квартала", "кварталов"] }),
  Object.freeze({ key: "year", label: "Годы", weeks: 52, forms: ["год", "года", "лет"] }),
]);

function g4SmmPeriodUnitV304(unit) {
  return G4_SMM_PERIOD_UNITS_V304.find((item) => item.key === unit) ||
    G4_SMM_PERIOD_UNITS_V304[0];
}

function g4SmmPeriodPluralV304(value, forms) {
  const number = Math.abs(Math.round(Number(value) || 0));
  const mod100 = number % 100;
  const mod10 = number % 10;
  if (mod100 >= 11 && mod100 <= 14) return forms[2];
  if (mod10 === 1) return forms[0];
  if (mod10 >= 2 && mod10 <= 4) return forms[1];
  return forms[2];
}

function g4SmmPeriodProjectionV304(strategy = g4SmmStrategyEnsureV298()) {
  const count = Math.max(1, Math.round(Number(strategy?.planningPeriod?.count) || 1));
  const unit = g4SmmPeriodUnitV304(strategy?.planningPeriod?.unit);
  const weeks = count * unit.weeks;
  const volume = strategy?.volume || {};
  const project = (value) => Math.max(0, Math.round((Number(value) || 0) * weeks));
  const range = (min, max) => g4SmmStrategyRangeV298(project(min), project(max));
  const totals = g4SmmStrategyTotalsV298(strategy);
  const approximate = Number.isInteger(weeks) ? "" : "≈";
  return {
    count,
    unit,
    weeks,
    approximate,
    label: `${count} ${g4SmmPeriodPluralV304(count, unit.forms)}`,
    rows: [
      { label: "Короткие вертикальные видео", weekly: volume.shortVideos, projected: project(volume.shortVideos) },
      { label: "Карусели / полезные публикации", weekly: volume.carousels, projected: project(volume.carousels) },
      { label: "Кейсы / результаты", weekly: volume.cases, projected: project(volume.cases) },
      {
        label: "Stories · активные дни",
        weekly: g4SmmStrategyRangeV298(volume.storiesMin, volume.storiesMax),
        projected: range(volume.storiesMin, volume.storiesMax),
      },
    ],
    total: range(totals.weeklyMin, totals.weeklyMax),
  };
}

function g4SmmPeriodProjectionHtmlV304(strategy = g4SmmStrategyEnsureV298()) {
  const projection = g4SmmPeriodProjectionV304(strategy);
  return `<div class="g4-smm-table-wrap-v298">
    <table class="mini-table typed-table g4-smm-period-table-v304">
      <thead><tr><th>Тип контента</th><th>Норма в неделю</th><th>За ${escapeHtml(projection.label)}</th></tr></thead>
      <tbody>${projection.rows.map((row) => `<tr><td>${escapeHtml(row.label)}</td><td>${escapeHtml(row.weekly)}</td><td><strong>${projection.approximate}${escapeHtml(row.projected)}</strong></td></tr>`).join("")}</tbody>
    </table>
  </div>
  <p class="g4-smm-total-v298" data-g4-smm-total-v298>Итого за ${escapeHtml(projection.label)}: ${projection.approximate}${escapeHtml(projection.total)} основных публикаций</p>
  <p class="g1-task">Расчётный период: ${projection.weeks.toLocaleString("ru-RU", { maximumFractionDigits: 2 })} нед. Результат округляется до целых единиц контента.</p>`;
}

function g4SmmRefreshPeriodProjectionV304({ refreshCards = false } = {}) {
  const target = g4PlanDomV1().querySelector("[data-g4-smm-period-projection-v304]");
  if (!target) return;
  const strategy = g4SmmStrategyEnsureV298();
  const companyPlan = target.hasAttribute("data-g4-smm-company-period");
  if (companyPlan && !refreshCards) {
    const projection = g4SmmPeriodProjectionV304(strategy);
    g4CompanyPromotionSyncPriority(undefined, false);
    target.querySelector("[data-g4-smm-period-note]").textContent = g4SmmFormatsPeriodNoteV305(projection);
    target.closest("[data-g4-smm-strategy-v298]").querySelector("[data-g4-smm-period-label]").textContent =
      g4ProductSmmPeriodV2({}, strategy).dateLabel;
    return;
  }
  const selectedProduct = !companyPlan && typeof g4ProductPickSelected === "function"
    ? g4ProductPickSelected(state)
    : null;
  const productId = selectedProduct && typeof g4ProductPickKey === "function"
    ? g4ProductPickKey(selectedProduct, state)
    : guruV185Text(selectedProduct?.id);
  const tools = companyPlan ? new Map([...target.querySelectorAll("[data-g4-promotion-tools]")]
    .map(node => [node.dataset.g4PromotionTools, node])) : null;
  target.innerHTML = g4SmmFormatsProjectionHtmlV305(
    strategy,
    { productId, content: g4SmmContentEnsureV299(), companyPlan },
  );
  if (tools) g4CompanyPromotionRestoreToolSlots(target, tools);
}

function g4SmmStrategyThresholdLabelsV298(strategy = g4SmmStrategyEnsureV298()) {
  const thresholds = strategy?.thresholds || {};
  const weak = Math.max(0, Number(thresholds.weakMax) || 0);
  const normal = Math.max(weak, Number(thresholds.normalMax) || weak);
  const strong = Math.max(normal, Number(thresholds.strongMax) || normal);
  return {
    weak: `< ${weak}% медианы аккаунта`,
    normal: `${weak}-${normal}%`,
    strong: `${normal}-${strong}%`,
    veryStrong: `> ${strong}%`,
  };
}

/* v2.3.103 — порядок единой таблицы следует 5A по смыслу поля
   «Основная задача». Исходный массив и его стабильные id не меняются. */
const G4_SMM_FORMAT_STAGE_ORDER_V303 = Object.freeze([
  "aware",
  "appeal",
  "ask",
  "act",
  "advocate",
]);
const G4_SMM_FORMAT_STAGE_RULES_V303 = Object.freeze([
  Object.freeze({ stage: "advocate", pattern: /удерж|лояль|повтор|рекоменд|адвокат|отзыв|сообществ|контакт/ }),
  Object.freeze({ stage: "act", pattern: /конверс|продаж|покуп|заяв|лид|оплат|оформлен|целев.*действ/ }),
  Object.freeze({ stage: "aware", pattern: /охват|нов.*аудитор|узнаваем|привлеч|видимост|перв.*контакт|показ/ }),
  Object.freeze({ stage: "appeal", pattern: /объяснен|сохранен|интерес|вовлеч|перв.*впечат|ценност|выдел/ }),
  Object.freeze({ stage: "ask", pattern: /довер|результат|глуб|поиск|изуч|сравнен|вопрос|доказ|кейс|эксперт/ }),
]);

function g4SmmFormatStageV303(format) {
  const task = guruV185Text(format?.task).toLocaleLowerCase("ru-RU");
  if (!task) return "";
  return G4_SMM_FORMAT_STAGE_RULES_V303.find((rule) => rule.pattern.test(task))?.stage || "";
}

function g4SmmFormatsOrderedBy5AV303(formats) {
  return (Array.isArray(formats) ? formats : [])
    .map((format, sourceIndex) => ({ format, sourceIndex, stage: g4SmmFormatStageV303(format) }))
    .sort((left, right) => {
      const leftStage = G4_SMM_FORMAT_STAGE_ORDER_V303.indexOf(left.stage);
      const rightStage = G4_SMM_FORMAT_STAGE_ORDER_V303.indexOf(right.stage);
      const leftOrder = leftStage < 0 ? G4_SMM_FORMAT_STAGE_ORDER_V303.length : leftStage;
      const rightOrder = rightStage < 0 ? G4_SMM_FORMAT_STAGE_ORDER_V303.length : rightStage;
      return leftOrder - rightOrder || left.sourceIndex - right.sourceIndex;
    });
}

/* v2.3.105 — объём хранится по-прежнему в strategy.volume, но
   отображается в строке соответствующего формата по стабильному id. */
const G4_SMM_FORMAT_VOLUME_V305 = Object.freeze({
  "g4-smm-format-v298-1": Object.freeze({ minKey: "shortVideos", maxKey: "shortVideos", unit: "content" }),
  "g4-smm-format-v298-2": Object.freeze({ minKey: "cases", maxKey: "cases", unit: "content" }),
  "g4-smm-format-v298-3": Object.freeze({ minKey: "carousels", maxKey: "carousels", unit: "content" }),
  "g4-smm-format-v298-5": Object.freeze({ minKey: "storiesMin", maxKey: "storiesMax", unit: "days" }),
});

/* v2.3.108 — темы встроены в строки форматов. Связи используют
   стабильные id, а исходный справочник strategy.topics не меняется. */
const G4_SMM_FORMAT_TOPICS_V308 = Object.freeze({
  "g4-smm-format-v298-1": Object.freeze([
    "g4-smm-topic-v298-6",
    "g4-smm-topic-v298-3",
    "g4-smm-topic-v298-4",
    "g4-smm-topic-v298-5",
  ]),
  "g4-smm-format-v298-3": Object.freeze([
    "g4-smm-topic-v298-3",
    "g4-smm-topic-v298-1",
    "g4-smm-topic-v298-5",
  ]),
  "g4-smm-format-v298-2": Object.freeze([
    "g4-smm-topic-v298-5",
    "g4-smm-topic-v298-2",
  ]),
  "g4-smm-format-v298-4": Object.freeze([
    "g4-smm-topic-v298-1",
    "g4-smm-topic-v298-3",
    "g4-smm-topic-v298-5",
  ]),
  "g4-smm-format-v298-6": Object.freeze(["g4-smm-topic-v298-4"]),
  "g4-smm-format-v298-5": Object.freeze(["g4-smm-topic-v298-4"]),
});

function g4SmmFormatTopicsV308(format, strategy) {
  const topicIds = G4_SMM_FORMAT_TOPICS_V308[guruV185Text(format?.id)] || [];
  const topicsById = new Map((strategy?.topics || []).map((topic) => [guruV185Text(topic?.id), topic]));
  return topicIds.map((id) => topicsById.get(id)).filter(Boolean);
}

function g4SmmFormatVolumeV305(format, strategy, projection) {
  const binding = G4_SMM_FORMAT_VOLUME_V305[guruV185Text(format?.id)];
  if (!binding) {
    return {
      weekly: "",
      projected: "Не задан отдельно",
      note: "Формат сохранён; отдельной нормы в стратегии нет",
    };
  }
  const min = Math.max(0, Number(strategy?.volume?.[binding.minKey]) || 0);
  const max = Math.max(min, Number(strategy?.volume?.[binding.maxKey]) || min);
  const weekly = g4SmmStrategyRangeV298(min, max);
  const projected = g4SmmStrategyRangeV298(Math.round(min * projection.weeks), Math.round(max * projection.weeks));
  const suffix = binding.unit === "days" ? " активных дней" : "";
  return {
    weekly: `${weekly}${suffix} в неделю`,
    projected: `${projection.approximate}${projected}${suffix} за ${projection.label}`,
    note: `Норма: ${weekly}${suffix} в неделю`,
  };
}

function g4SmmFormatsTotalTextV305(projection) {
  return `Итого за ${projection.label}: ${projection.approximate}${projection.total} основных публикаций`;
}

function g4SmmFormatsPeriodNoteV305(projection) {
  return `Расчётный период: ${projection.weeks.toLocaleString("ru-RU", { maximumFractionDigits: 2 })} нед. Результат округляется до целых единиц контента.`;
}

function g4SmmFormatsProjectionHtmlV305(
  strategy = g4SmmStrategyEnsureV298(),
  options = {},
) {
  const projection = g4SmmPeriodProjectionV304(strategy);
  const content = options?.content || (typeof g4SmmContentEnsureV299 === "function"
    ? g4SmmContentEnsureV299()
    : null);
  const companyPlan = options.companyPlan;
  const priority = companyPlan ? g4CompanyPromotionPriority(strategy) : null;
  const messages = companyPlan ? g4MessageChoices(g4MessageRecord(g4PlanMessageContextV1())) : [];
  const productId = companyPlan ? "" : guruV185Text(options?.productId);
  const ideas = Array.isArray(content?.ideas) ? content.ideas : [];
  const rows = g4SmmFormatsOrderedBy5AV303(strategy.formats).map(entry => ({
    ...entry,
    ideaCount: companyPlan ? g4SmmCompanyFormatIdeas(ideas, entry.format.id).length :
      ideas.filter(idea => guruV185Text(idea?.primaryTaskFormatId) === guruV185Text(entry.format.id) &&
        (!productId || guruV185Text(idea?.productId) === productId)).length,
  }));
  const tableHtml = (entries, extra = "") => `<div class="g4-smm-table-wrap-v298">
    <table class="mini-table typed-table g4-smm-table-v298"${companyPlan ? " data-g4-smm-company-formats" : ""}>
      <thead><tr><th>Основная задача</th><th>Формат</th><th>Темы</th>${companyPlan ? "<th>Итоговое сообщение</th><th>Действие</th>" : ""}<th>Объём контента</th><th>Идеи</th><th>Площадки</th></tr></thead>
      <tbody>${entries.map(({ format: row, stage, ideaCount }) => {
        const [projected, note] = companyPlan ? g4CompanyPromotionVolume(row.id, priority, projection.weeks) : [];
        const volume = companyPlan ? { projected, note } : g4SmmFormatVolumeV305(row, strategy, projection);
        const topics = g4SmmFormatTopicsV308(row, strategy);
        const direction = companyPlan && G4_SMM_COMPANY_DIRECTION_BY_5A_V1[stage];
        const availableMessage = guruV185Text(messages.find(line => line.stage === direction)?.text);
        const company = direction ? g4SmmCompanyIdeaRow(direction, row.id, ideas, availableMessage, strategy) : null;
        const platforms = companyPlan ? g4CompanyPromotionFormatPlatforms(row) : g4SmmFormatPlatformsV299(row);
        const ready = Boolean(row.task && row.format && platforms.length);
        const topicHtml = topics.map((topic) => {
          return `<span class="g4-smm-format-topic-row-v345" data-g4-smm-format-topic-v308="${escapeAttr(topic.id)}">
          ${company ? `<button type="button" class="small-btn g4-smm-company-topic" data-g4-smm-company-topic="${escapeAttr(topic.id)}"
            aria-pressed="${company.topicId === topic.id}"${company.request?.busy ? " disabled" : ""}>${escapeHtml(topic.value)}<span class="g4-smm-company-used" aria-label="Тема использована"${company.used.has(topic.id) ? "" : " hidden"}>✓</span></button>`
            : `<span class="g4-smm-format-topic-label-v345">${escapeHtml(topic.value)}</span>`}
          ${companyPlan ? "" : `<button type="button" class="small-btn g4-smm-topic-idea-add-v345"
            data-g4-smm-topic-idea-add-v345
            data-g4-smm-format-id-v345="${escapeAttr(row.id)}"
            data-g4-smm-topic-id-v345="${escapeAttr(topic.id)}"
            data-g4-smm-product-id-v345="${escapeAttr(productId)}"
            ${productId ? "" : "disabled"}>+ Новая идея</button>`}
        </span>`;
        }).join("");
        return `<tr data-g4-smm-format-row-v298="${escapeAttr(row.id)}" data-g4-smm-format-stage-v303="${escapeAttr(stage)}"${companyPlan ? g4CompanyPromotionVisibilityAttrs(row.id, priority) : ""}${company && ready ? " data-g4-smm-company-context-ready" : ""}>
          <td>${escapeHtml(row.task) || "—"}</td>
          <td>${escapeHtml(companyPlan ? g4CompanyPromotionFormatLabel(row) : row.format) || "—"}${companyPlan ? g4CompanyPromotionLevelHtml(row.id, priority) : ""}</td>
          <td><span class="g4-smm-format-topics-v308">${topicHtml || "—"}</span></td>
          ${companyPlan ? (company ? g4SmmCompanyIdeaControlsHtml(company, ready) : "<td>—</td><td>—</td>") : ""}
          <td data-g4-smm-format-volume-v305="${escapeAttr(row.id)}"><span class="g4-smm-format-volume-v305"${companyPlan ? " data-g4-promotion-volume" : ""}><b>${escapeHtml(volume.projected)}</b><small>${escapeHtml(volume.note)}</small></span></td>
          <td><span class="g4-smm-format-idea-count-v345" data-g4-smm-format-idea-count-v345="${escapeAttr(row.id)}">${ideaCount}</span></td>
          <td>${escapeHtml(platforms.join(" · ")) || "—"}${g4SmmFormatLegacyPlatformsV529(row).length ? `<small title="Не поддерживается для формата"> · ${escapeHtml(g4SmmFormatLegacyPlatformsV529(row).join(", "))}</small>` : ""}</td>
        </tr>`;
      }).join("")}${extra}</tbody>
    </table>
  </div>`;
  const tables = companyPlan
    ? g4SmmCompanyPeriodHtmlV1(strategy, rows, ideas, content, tableHtml, messages, priority, projection.weeks)
    : tableHtml(rows);
  return `${companyPlan ? g4CompanyPromotionPriorityHtml(priority) +
    g4CompanyPromotionProgressHtml(options.progress || g4CompanyPromotionProgress(content, strategy)) : ""}${tables}
  ${companyPlan ? "" : `<p class="g4-smm-total-v298" data-g4-smm-total-v298>${escapeHtml(g4SmmFormatsTotalTextV305(projection))}</p>`}
  <p class="g1-task" data-g4-smm-period-note>${escapeHtml(g4SmmFormatsPeriodNoteV305(projection))}</p>`;
}

function g4SmmStrategyHtmlV298(activeProduct = null, companyPlan = false, progress) {
  const strategy = g4SmmStrategyEnsureV298();
  if (!strategy) return "";
  const collapseKey = "g4-smm-strategy-company-v298";
  const collapsed = !companyPlan && g1CollapsedSet().has(collapseKey);
  const activeProductId = guruV185Text(activeProduct?.id);
  const content = g4SmmContentEnsureV299();
  const periodWeekLabel = content ? g4SmmCalendarWeekLabelV322(content) : "";
  return `<section class="g1-card g4-smm-strategy-v298${companyPlan ? "" : " g1-card-collapsible"}${collapsed ? " is-collapsed" : ""}" data-g4-smm-strategy-v298 data-g4-smm-scope-v298="company-project" data-g4-smm-readonly-v300="true">
    ${companyPlan ? "" : `<div class="g1-card-header-static g1-card-collapse-header" data-g1-collapse data-g1-collapse-key="${collapseKey}">
      <span class="g1-section-left"><span class="g4-smm-idea-title-line-v343"><span class="g1-card-title">SMM-стратегия</span><span class="g4-smm-idea-collapse-mark-v343" aria-hidden="true"></span></span><span class="g1-section-progress">Компания · зафиксированный справочник</span></span>
    </div>`}
    <div class="g1-card-body g1-card-collapse-body">
      <section class="g4-smm-section-v298" data-g4-smm-part-v298="formats">
        <h4>${companyPlan ? "Единый план продвижения" : "Форматы, темы, объём контента и площадки"}</h4>
        <div class="g4-smm-period-bar-v345">
          <div><strong>Период планирования</strong><small data-g4-smm-period-label>${escapeHtml(companyPlan ? g4ProductSmmPeriodV2({}, strategy).dateLabel : periodWeekLabel)}</small></div>
          <div class="g4-smm-period-controls-v304">
            <label class="g1-field"><span>Количество</span><input class="g1-input is-filled" type="number" min="1" max="999" step="1" value="${escapeAttr(strategy.planningPeriod.count)}" data-g4-smm-period-count-v304 /></label>
            <label class="g1-field"><span>Единица периода</span><select class="g1-input is-filled" data-g4-smm-period-unit-v304>${G4_SMM_PERIOD_UNITS_V304.map((item) => `<option value="${escapeAttr(item.key)}" ${item.key === strategy.planningPeriod.unit ? "selected" : ""}>${escapeHtml(item.label)}</option>`).join("")}</select></label>
          </div>
        </div>
        <div class="g4-smm-period-projection-v304" data-g4-smm-period-projection-v304${companyPlan ? " data-g4-smm-company-period" : ""}>${g4SmmFormatsProjectionHtmlV305(strategy, { productId: activeProductId, content, companyPlan, progress })}</div>
      </section>

      ${companyPlan ? "" : `
      <section class="g4-smm-section-v298" data-g4-smm-part-v298="principle">
        <h4>Правило учёта</h4>
        <p class="g4-smm-principle-v298">${escapeHtml(G4_SMM_PRINCIPLE_V298)}</p>
      </section>
      ${g4SmmContentSystemHtmlV299(activeProduct)}`}
    </div>
  </section>`;
}

const __g4SmmPrevMigrateWorkspaceV298 = migrateWorkspace;
migrateWorkspace = function (workspace, projectId) {
  const migrated = __g4SmmPrevMigrateWorkspaceV298(workspace, projectId);
  g4SmmStrategyEnsureV298(migrated);
  return migrated;
};

const __g4SmmPrevFreshWorkspaceV298 = createFreshWorkspace;
createFreshWorkspace = function (meta) {
  const workspace = __g4SmmPrevFreshWorkspaceV298(meta);
  g4SmmStrategyEnsureV298(workspace);
  return workspace;
};

/* ================================================================
   v2.3.99 — SMM-контент-система Gate 4.

   Все записи этого модуля находятся только в gate4SmmContentV299.
   Источники Gate 0–3 ниже читаются напрямую и никогда не ensure/migrate:
   просмотр карточки идеи не должен нормализовать или дополнять чужой Gate.
   ================================================================ */

const G4_SMM_CONTENT_VERSION_V299 = "gate4-smm-content-v299";
const G4_SMM_TITLE_DECOUPLING_MIGRATION_V331 = "gate4-smm-title-decoupling-v331";
const G4_SMM_LACONIC_TITLE_CLEANUP_MIGRATION_V334 = "gate4-smm-laconic-title-cleanup-v334";
const G4_SMM_IDEA_STAGES_V299 = Object.freeze([
  Object.freeze({ key: "collection", label: "1. Сбор материала" }),
  Object.freeze({ key: "digestion", label: "2. Переваривание" }),
  Object.freeze({ key: "incubation", label: "3. Инкубация" }),
  Object.freeze({ key: "insight", label: "4. Озарение" }),
  Object.freeze({ key: "verification", label: "5. Проверка и доработка" }),
]);
const G4_SMM_IDEA_STAGE_EXPLANATIONS_V311 = Object.freeze({
  collection: "Прежде чем родится идея, мозгу нужно сырьё — конкретное (всё о продукте, задаче, аудитории) и общее (широкий кругозор, чужие примеры, далёкие темы). Чем больше материала собрано, тем выше шанс, что два случайных факта соединятся во что-то новое. Задача этапа — набрать достаточно, не экономить на этом шаге.",
  digestion: "Собранные факты нужно мысленно покрутить — сопоставить, поискать связи между тем, что на первый взгляд не связано. Это неторопливая, внутренняя работа, её нельзя ускорить усилием воли. Задача этапа — не искать готовый ответ, а дать фактам столкнуться друг с другом в голове.",
  incubation: "Когда сознательные усилия исчерпаны, нужно отложить задачу совсем — переключиться на что-то другое, что увлекает. В это время подсознание продолжает работать без твоего участия. Задача этапа — перестать напрягаться специально, а не додумывать через силу.",
  insight: "Идея приходит сама, часто неожиданно и не в момент работы над задачей — в душе, на прогулке, во сне. Это не мистика, а закономерный итог первых трёх этапов. Задача этапа — просто заметить идею и сразу записать, пока она не забылась.",
  verification: "Сырая идея почти всегда нуждается в доработке под реальные условия — бюджет, площадку, аудиторию. Здесь же идею проверяют на других людях и честной обратной связи. Задача этапа — довести идею до практической, рабочей формы, а не оставить красивой мыслью.",
});
const G4_SMM_PUBLICATION_STATUSES_V299 = Object.freeze([
  Object.freeze(["not_started", "Не начато"]),
  Object.freeze(["in_progress", "В работе"]),
  Object.freeze(["ready", "Готово"]),
  Object.freeze(["published", "Опубликовано"]),
  Object.freeze(["cancelled", "Отменено"]),
]);
const G4_SMM_STORYBOARD_PHASES_V344 = Object.freeze([
  Object.freeze({
    key: "hook",
    field: "hook",
    label: "Хук",
    shortTime: "0–2 сек",
    longTime: "Старт",
    purpose: "Остановить просмотр.",
    reason: "Зритель решает сразу.",
    action: "Результат, проблема, вопрос или яркая деталь.",
  }),
  Object.freeze({
    key: "promise",
    field: "promise",
    label: "Обещание",
    shortTime: "2–5 сек",
    longTime: "После хука",
    purpose: "Дать причину смотреть дальше.",
    reason: "Зрителю нужна ясность.",
    action: "Что зритель узнает или увидит.",
  }),
  Object.freeze({
    key: "reveal",
    field: "storyboard",
    label: "Раскрытие",
    shortTime: "5–30 сек",
    longTime: "Основная часть",
    purpose: "Показать смысл.",
    reason: "Интерес держит новая информация.",
    action: "Процесс, этапы, сравнение или аргументы.",
  }),
  Object.freeze({
    key: "proof",
    field: "proof",
    label: "Доказательство",
    shortTime: "30–40 сек",
    longTime: "Перед финалом",
    purpose: "Вызвать доверие.",
    reason: "Словам нужен факт.",
    action: "Итог, до/после, цифра или отзыв.",
  }),
  Object.freeze({
    key: "cta",
    field: "cta",
    label: "CTA",
    shortTime: "Последние 2–4 сек",
    longTime: "Финал",
    purpose: "Направить действие.",
    reason: "Один призыв не рассеивает внимание.",
    action: "Сохранить, написать, перейти или подписаться.",
  }),
]);
const G4_SMM_PUBLICATION_PACKAGE_FIELDS_V344 = Object.freeze([
  Object.freeze({ key: "caption", label: "Подпись", norm: "150–350 знаков", task: "Контекст, ключевая фраза, один CTA", type: "textarea", rows: 5 }),
  Object.freeze({ key: "firstLine", label: "Первая строка", norm: "До 100 знаков", task: "Дополняет хук, видна без раскрытия текста", type: "textarea", rows: 2 }),
  Object.freeze({ key: "hashtags", label: "Хэштеги", norm: "0–3", task: "Уточняют тему, не создают охват сами", type: "input", placeholder: "#ручнаяработа #подарок" }),
  Object.freeze({ key: "cover", label: "Обложка", norm: "3–6 слов", task: "Помогает выбрать ролик в профиле", type: "input", placeholder: "Как рождается символ года" }),
  Object.freeze({ key: "shortsTitle", label: "Shorts-заголовок", norm: "40–70 знаков", task: "Поисковый смысл, без кликбейта", type: "input", placeholder: "Как сшить авторский подарок к Новому году" }),
]);
// Режимы редактирования — только состояние текущего интерфейса. После
// перезагрузки сохранённые идеи и публикации снова открываются read-only.
const g4SmmIdeaEditingIdsV330 = new Set();
const g4SmmPublicationEditingIdsV328 = new Set();
const G4_SMM_RESULT_METRICS_V299 = Object.freeze([
  Object.freeze(["views", "Охват / просмотры"]),
  Object.freeze(["reactions", "Реакции"]),
  Object.freeze(["saves", "Сохранения"]),
  Object.freeze(["forwards", "Пересылки"]),
  Object.freeze(["subscriptions", "Подписки"]),
  Object.freeze(["applications", "Заявки"]),
]);

function g4SmmContentEnsureV299(workspace = state) {
  if (!workspace || typeof workspace !== "object") return null;
  const current = workspace.gate4SmmContentV299;
  const content = current && typeof current === "object" && !Array.isArray(current)
    ? current
    : {};
  content.version = G4_SMM_CONTENT_VERSION_V299;
  content.ideas = Array.isArray(content.ideas) ? content.ideas : [];
  content.publications = Array.isArray(content.publications)
    ? content.publications
    : [];
  content.ideas = content.ideas.map((idea, index) => ({
    id: guruV185Text(idea?.id) || `g4-smm-idea-v299-${index + 1}`,
    name: String(idea?.name || ""),
    productId: guruV185Text(idea?.productId),
    stage: G4_SMM_IDEA_STAGES_V299.some((item) => item.key === idea?.stage)
      ? idea.stage
      : "collection",
    digestionNotes: String(idea?.digestionNotes || ""),
    primaryTaskFormatId: guruV185Text(idea?.primaryTaskFormatId),
    topicId: guruV185Text(idea?.topicId),
    insight: String(idea?.insight || ""),
    ...(idea?.messageStageV1 ? { messageStageV1: guruV185Text(idea.messageStageV1) } : {}),
    ...(typeof idea?.messageTextV1 === "string" ? { messageTextV1: idea.messageTextV1 } : {}),
    ...(idea?.messageRefV1 ? { messageRefV1: idea.messageRefV1 } : {}),
    ...(idea?.messageCombinationV1 ? { messageCombinationV1: idea.messageCombinationV1 } : {}),
    ...(idea?.promotionRowId ? { promotionRowId: guruV185Text(idea.promotionRowId),
      ...(idea.promotionTopic ? { promotionTopic: guruV185Text(idea.promotionTopic) } : {}), promotionSourceIdeaId: guruV185Text(idea.promotionSourceIdeaId) } : {}),
    scenarioByFormatV548: idea?.scenarioByFormatV548 && typeof idea.scenarioByFormatV548 === "object" &&
      !Array.isArray(idea.scenarioByFormatV548) ? { ...idea.scenarioByFormatV548 } : {},
    selectedPlatformIds: Array.isArray(idea?.selectedPlatformIds)
      ? g3ProductJourneyUnique(idea.selectedPlatformIds.map(g4SmmPlatformIdV529))
      : Array.isArray(idea?.platforms) ? g3ProductJourneyUnique(idea.platforms.map(g4SmmPlatformIdV529)) : null,
    legacyPlatforms: g3ProductJourneyUnique([
      ...(Array.isArray(idea?.legacyPlatforms) ? idea.legacyPlatforms : []),
      ...(Array.isArray(idea?.platforms) ? idea.platforms.filter((value) =>
        !g4SmmMatrixRowsV529(idea?.primaryTaskFormatId).some((row) => row.platform_id === g4SmmPlatformIdV529(value))) : []),
    ]),
    base: idea?.base && typeof idea.base === "object" && !Array.isArray(idea.base)
      ? { title: String(idea.base.title || ""), text: String(idea.base.text || ""),
        media: idea.base.media && typeof idea.base.media === "object" ? { ...idea.base.media } : null,
        cta: String(idea.base.cta || ""), link: String(idea.base.link || "") }
      : null,
    baseEdited: Array.isArray(idea?.baseEdited) ? g3ProductJourneyUnique(idea.baseEdited) : [],
    platformOverrides: idea?.platformOverrides && typeof idea.platformOverrides === "object" && !Array.isArray(idea.platformOverrides)
      ? { ...idea.platformOverrides } : {},
    planningPeriodStart: g4SmmDateValueV299(idea?.planningPeriodStart)
      ? guruV185Text(idea.planningPeriodStart)
      : "",
    scheduledDate: g4SmmDateValueV299(idea?.scheduledDate)
      ? guruV185Text(idea.scheduledDate)
      : "",
    publicationId: guruV185Text(idea?.publicationId),
    createdAt: guruV185Text(idea?.createdAt) || new Date().toISOString(),
    updatedAt: guruV185Text(idea?.updatedAt) || guruV185Text(idea?.createdAt) || new Date().toISOString(),
  }));
  const migrations = Array.isArray(content.migrations)
    ? g3ProductJourneyUnique(content.migrations)
    : [];
  const decoupleLegacyIdeaTitles = !migrations.includes(G4_SMM_TITLE_DECOUPLING_MIGRATION_V331);
  const cleanupGeneratedPublicationTitles = !migrations.includes(G4_SMM_LACONIC_TITLE_CLEANUP_MIGRATION_V334);
  content.calendarWeekStart = g4SmmWeekStartIsoV322(content.calendarWeekStart);
  content.publications = content.publications.map((publication, index) => {
    const status = G4_SMM_PUBLICATION_STATUSES_V299.some(
      ([key]) => key === publication?.status,
    ) ? publication.status : "not_started";
    const results = publication?.results && typeof publication.results === "object"
      ? publication.results
      : {};
    const storedTitle = String(publication?.title || "");
    const sourceIdea = content.ideas.find((idea) => idea.id === guruV185Text(publication?.sourceIdeaId));
    let title = decoupleLegacyIdeaTitles && sourceIdea &&
      guruV185Text(storedTitle) === guruV185Text(sourceIdea.insight)
      ? ""
      : storedTitle;
    if (cleanupGeneratedPublicationTitles) {
      const normalizedTitle = guruV185Text(title);
      const generatedPrefix = [publication?.formatLabel, publication?.topicLabel]
        .map((value) => guruV185Text(value))
        .filter(Boolean)
        .join("+");
      const copiedIdeaName = sourceIdea && normalizedTitle === guruV185Text(sourceIdea.name);
      const generatedFormatTopicName = generatedPrefix &&
        (normalizedTitle === generatedPrefix || normalizedTitle.startsWith(`${generatedPrefix}+`));
      if (copiedIdeaName || generatedFormatTopicName) title = "";
    }
    return {
      id: guruV185Text(publication?.id) || `g4-smm-publication-v299-${index + 1}`,
      sourceIdeaId: guruV185Text(publication?.sourceIdeaId),
      productId: guruV185Text(publication?.productId),
      topicId: guruV185Text(publication?.topicId),
      topicLabel: guruV185Text(publication?.topicLabel),
      formatId: guruV185Text(publication?.formatId),
      formatLabel: guruV185Text(publication?.formatLabel),
      platforms: Array.isArray(publication?.platforms)
        ? g3ProductJourneyUnique(publication.platforms)
        : [],
      platformIds: g3ProductJourneyUnique((Array.isArray(publication?.platformIds)
        ? publication.platformIds : publication?.platforms || []).map(g4SmmPlatformIdV529).filter(Boolean)),
      date: guruV185Text(publication?.date),
      link: String(publication?.link || ""),
      status,
      title,
      description: String(publication?.description || ""),
      creativeBrief: {
        hook: String(publication?.creativeBrief?.hook || ""),
        promise: String(publication?.creativeBrief?.promise || ""),
        storyboard: String(publication?.creativeBrief?.storyboard || ""),
        proof: String(publication?.creativeBrief?.proof || ""),
        cta: String(publication?.creativeBrief?.cta || ""),
        durationSeconds:
          publication?.creativeBrief?.durationSeconds === 0 ||
          guruV185Text(publication?.creativeBrief?.durationSeconds)
            ? String(publication.creativeBrief.durationSeconds)
            : "",
        checks: Object.fromEntries(G4_SMM_STORYBOARD_PHASES_V344.map((phase) => [
          phase.key,
          Boolean(publication?.creativeBrief?.checks?.[phase.key]),
        ])),
      },
      publicationPackage: Object.fromEntries(G4_SMM_PUBLICATION_PACKAGE_FIELDS_V344.map((field) => [
        field.key,
        String(publication?.publicationPackage?.[field.key] || ""),
      ])),
      content: String(publication?.content || ""),
      results: Object.fromEntries(
        G4_SMM_RESULT_METRICS_V299.map(([key]) => [
          key,
          results[key] === 0 || guruV185Text(results[key]) ? String(results[key]) : "",
        ]),
      ),
      sourceContext: publication?.sourceContext && typeof publication.sourceContext === "object"
        ? publication.sourceContext
        : null,
      createdAt: guruV185Text(publication?.createdAt) || new Date().toISOString(),
      updatedAt: guruV185Text(publication?.updatedAt) || guruV185Text(publication?.createdAt) || new Date().toISOString(),
    };
  });
  const strategy = g4SmmStrategyEnsureV298(workspace);
  content.ideas.forEach((idea) => {
    const publication = content.publications.find((row) => row.id === idea.publicationId || row.sourceIdeaId === idea.id);
    const format = (strategy?.formats || []).find((row) => row.id === idea.primaryTaskFormatId);
    if (!Array.isArray(idea.selectedPlatformIds)) {
      const oldSelection = publication?.platforms?.length ? publication.platforms
        : format ? g4SmmFormatPlatformsV299(format) : [];
      idea.selectedPlatformIds = g3ProductJourneyUnique(oldSelection.map(g4SmmPlatformIdV529));
    }
    const supported = new Set(g4SmmMatrixRowsV529(idea.primaryTaskFormatId).map((row) => row.platform_id));
    idea.legacyPlatforms = g3ProductJourneyUnique([...idea.legacyPlatforms,
      ...(publication?.platforms || []).filter((value) => !supported.has(g4SmmPlatformIdV529(value))),
      ...idea.selectedPlatformIds.filter((id) => !supported.has(id))]);
    if (!idea.base) idea.base = {
      title: guruV185Text(publication?.title),
      text: guruV185Text(publication?.publicationPackage?.caption) || guruV185Text(publication?.content),
      media: null, cta: guruV185Text(publication?.creativeBrief?.cta), link: guruV185Text(publication?.link),
    };
  });
  if (decoupleLegacyIdeaTitles) migrations.push(G4_SMM_TITLE_DECOUPLING_MIGRATION_V331);
  if (cleanupGeneratedPublicationTitles) migrations.push(G4_SMM_LACONIC_TITLE_CLEANUP_MIGRATION_V334);
  content.migrations = migrations;
  content.audit = content.audit && typeof content.audit === "object"
    ? content.audit
    : {
      id: G4_SMM_CONTENT_VERSION_V299,
      storage: "Gate 4 only · workspace.gate4SmmContentV299",
      upstreamMode: "live_read_only",
      createdAt: new Date().toISOString(),
    };
  workspace.gate4SmmContentV299 = content;
  return content;
}

const __g4SmmContentPrevMigrateWorkspaceV299 = migrateWorkspace;
migrateWorkspace = function (workspace, projectId) {
  const migrated = __g4SmmContentPrevMigrateWorkspaceV299(workspace, projectId);
  g4SmmContentEnsureV299(migrated);
  return migrated;
};

const __g4SmmContentPrevFreshWorkspaceV299 = createFreshWorkspace;
createFreshWorkspace = function (meta) {
  const workspace = __g4SmmContentPrevFreshWorkspaceV299(meta);
  g4SmmContentEnsureV299(workspace);
  return workspace;
};

function g4SmmContentTouchV299(record = null) {
  const content = state?.gate4SmmContentV299 || g4SmmContentEnsureV299();
  if (!content) return;
  const now = new Date().toISOString();
  if (record) record.updatedAt = now;
  content.updatedAt = now;
  flashSaving();
  g4CompanyPromotionScheduleProgress();
}

/* Direct read of already prepared Gate 0 scoped values. Unlike
   guruV194Resolve this function never creates the backing array. */
function g4SmmScopedRecordsReadOnlyV299(product, field, workspace = state) {
  const rows = Array.isArray(workspace?.project?.gate0ScopedValuesV194)
    ? workspace.project.gate0ScopedValuesV194
    : [];
  const categoryId = product ? megaPlatformProductCategoryId(product, workspace) : "";
  const exact = (scope) => rows.filter((record) => {
    if (record?.field !== field || record?.scope !== scope) return false;
    if (record.archived_at && (field === "usp" || (field === "segments" && scope === "project"))) return false;
    if (scope === "project") return true;
    if (scope === "category")
      return Boolean(categoryId) && record.category_id === categoryId;
    return Boolean(product?.id) && record.product_id === product.id;
  });
  const productRows = exact("product");
  if (productRows.length) return { scope: "product", records: productRows };
  const categoryRows = exact("category");
  if (categoryRows.length) return { scope: "category", records: categoryRows };
  if (field === "usp") {
    const record = product ? null : guruCompanyUspStateV1(workspace).record;
    return { scope: product ? "product" : "project", records: record ? [record] : [] };
  }
  return { scope: "project", records: exact("project") };
}

function g4SmmScopedValueReadOnlyV299(product, field, workspace = state) {
  const resolved = g4SmmScopedRecordsReadOnlyV299(product, field, workspace);
  const values = resolved.records.map((record) => {
    if (field === "jtbd") {
      const structured = guruV194JtbdSentence(guruV194JtbdParts(record));
      return structured || guruV185Text(record?.value);
    }
    return guruV185Text(record?.value);
  });
  return {
    scope: resolved.scope,
    value: g3ProductJourneyUnique(values).join("\n"),
  };
}

function g4SmmProductPageReadOnlyV299(product, workspace = state) {
  const cards = (workspace?.gates || []).flatMap((gate) => gate?.cards || []);
  const source = product?.source || {};
  const findInCard = (card) => {
    if (!card) return null;
    const rows = Array.isArray(card.pageRows) ? card.pageRows : [];
    if (source.rowId) {
      const byId = rows.find((row) => guruV185Text(row?.id) === guruV185Text(source.rowId));
      if (byId) return byId;
    }
    if (Number.isInteger(Number(source.rowIndex)) && rows[Number(source.rowIndex)])
      return rows[Number(source.rowIndex)];
    return rows.find((row) => guruV185Text(row?.catalogItemIdV189) === product?.id) || null;
  };
  const sourceCard = source.cardId
    ? cards.find((card) => card?.id === source.cardId)
    : null;
  const direct = findInCard(sourceCard);
  if (direct) return { card: sourceCard, row: direct };
  for (const card of cards) {
    const row = (card?.pageRows || []).find(
      (candidate) => guruV185Text(candidate?.catalogItemIdV189) === product?.id,
    );
    if (row) return { card, row };
  }
  return { card: null, row: null };
}

function g4SmmFinalKeywordsReadOnlyV299(product, workspace = state) {
  const maps = Array.isArray(workspace?.painV130?.productMaps)
    ? workspace.painV130.productMaps
    : [];
  let itemData = null;
  for (const map of maps) {
    if (map?.items && Object.prototype.hasOwnProperty.call(map.items, product?.id)) {
      itemData = map.items[product.id];
      break;
    }
  }
  if (!itemData) return [];
  const values = new Map();
  (Array.isArray(itemData.demandRows) ? itemData.demandRows : []).forEach((row) => {
    if (!guruV185Text(row?.finalFoundationImportedAtV259)) return;
    const value = guruV185Text(row?.kw);
    const key = guruV247KeywordNormalize(value);
    if (key && !values.has(key)) values.set(key, value);
  });
  return [...values.values()];
}

function g4SmmProductsReadOnlyV299(workspace = state) {
  const rows = Array.isArray(workspace?.project?.catalogItemsV189)
    ? workspace.project.catalogItemsV189
    : [];
  return rows.filter((product) => guruV185Text(product?.id) && guruV185Text(product?.name));
}

function g4SmmProductReadOnlyV299(productId, workspace = state) {
  const id = guruV185Text(productId);
  return g4SmmProductsReadOnlyV299(workspace).find((product) => product.id === id) || null;
}

function g4SmmCompanyWorkflowSources(workspace = state, binding, revision = false) {
  const keys = ["companyProfile", "goal", "brand", "audience", "problem", "difference", "usp", "result", "offer",
    "benefit", "emotion", "proof", "action", "demand", "observations", "siteOffer"];
  const live = guruReadinessInspect(workspace, view =>
    g4MessageCompanyFacts(view, guruStrategicFoundationContextCompanyV310(view), revision ? null : binding)).status || {};
  const model = revision && binding?.sources ? { ...live, ...binding.sources } : live;
  return keys.flatMap(key => {
    const fact = model[key];
    return fact?.value ? [[key, fact.label, {
      value: fact.value,
      source: fact.target?.gateId ? guruGateLabel(fact.target.gateId) : "Данные компании",
      target: fact.target,
      complete: fact.status === "confirmed",
      confirmed: fact.status === "confirmed",
    }]] : [];
  });
}

function g4SmmIdeaMessageV1(idea, workspace = state) {
  if (!idea?.messageRefV1) return null;
  const context = { ...g4PlanMessageContextV1(), projectId: guruV194ProjectId(workspace) };
  return g4MessageByRef(g4MessageRecord(context, workspace), idea.messageRefV1, context);
}

function g4SmmIdeaCompanyMaterial(idea, workspace = state, sources) {
  const related = Boolean(idea?.messageRefV1 || idea?.messageTextV1);
  const binding = g4SmmIdeaMessageV1(idea, workspace)?.sourceBindingV1;
  sources = related ? g4SmmCompanyWorkflowSources(workspace, binding || null, true) :
    sources || g4SmmCompanyWorkflowSources(workspace);
  const facts = [
    ["brand_purpose", "Цель бренда"],
    ["segments", "Сегмент компании"],
    ["positioning", "Позиционирование компании"],
    ["company_offer", "Оффер компании"],
  ].filter(([key]) => !related || !["segments", "company_offer"].includes(key)).map(([key, label]) => [key, label, {
    value: g4SmmScopedValueReadOnlyV299(null, key, workspace).value,
    source: `${guruGateLabel("gate-0")} · ${label}`,
  }]);
  const material = [
    ["message", "Исходное сообщение", { value: idea?.messageTextV1, source: "Итоговое сообщение · Компания" }],
    ...facts,
  ].filter(([, , field]) => field.value);
  const existing = new Set(material.map(([, , field]) => guruV185Text(field.value)));
  for (const source of sources) {
    const text = guruV185Text(source[2].value);
    if (!existing.has(text) || source[0] === "usp") {
      existing.add(text);
      material.push(source);
    }
  }
  return material;
}

function g4SmmIdeaMaterialV299(idea, workspace = state) {
  const strategy = g4SmmStrategyEnsureV298(workspace);
  const product = idea?.messageStageV1 && !g4PlanProductIdV1 ? null : g4SmmProductReadOnlyV299(idea?.productId || g4PlanProductIdV1, workspace);
  const general = {
    formats: (strategy?.formats || []).map((row) => ({
      id: row.id,
      format: row.format,
      task: row.task,
      platforms: row.platforms,
    })),
    topics: (strategy?.topics || []).map((row) => ({ id: row.id, value: row.value })),
  };
  if (!product) return { product: null, keywords: [], general,
    concrete: g4SmmIdeaCompanyMaterial(idea, workspace).map(([key, label, field]) =>
      ({ key, label, source: field.source, value: field.value, scope: "company" })),
  };
  const binding = g4SmmIdeaMessageV1(idea, workspace)?.sourceBindingV1;
  const jtbd = binding ? binding.sources.problem : g4SmmScopedValueReadOnlyV299(product, "jtbd", workspace);
  const segment = binding ? binding.sources.audience : g4SmmScopedValueReadOnlyV299(product, "segments", workspace);
  const positioning = g4SmmScopedValueReadOnlyV299(product, "positioning", workspace);
  const usp = g4SmmScopedValueReadOnlyV299(product, "usp", workspace);
  const offer = binding ? binding.sources.offer : g4SmmScopedValueReadOnlyV299(product, "offers", workspace);
  const page = g4SmmProductPageReadOnlyV299(product, workspace);
  const creation = guruV185Text(page.row?.contextFields?.productCreationV253);
  const keywords = g4SmmFinalKeywordsReadOnlyV299(product, workspace);
  const row = (key, label, source, resolved) => ({
    key,
    label,
    source,
    value: guruV185Text(resolved?.value ?? resolved),
    scope: guruV185Text(resolved?.scope),
  });
  return {
    product: { id: product.id, name: product.name },
    concrete: [
      row("jtbd", "JTBD", "Gate 0", jtbd),
      row("segment", "Сегмент", "Gate 0", segment),
      row("positioning", "Позиционирование", "Gate 0", positioning),
      row("usp", "УТП", "Gate 0", usp),
      row("offer", "Оффер", "Gate 0–1", offer),
      row("creation", "Как создаётся", "Gate 1 · Карточка товара", creation),
    ],
    keywords,
    general,
  };
}

function g4SmmCaptureIdeaContextV299(idea, workspace = state) {
  const material = g4SmmIdeaMaterialV299(idea, workspace);
  return {
    capturedAt: new Date().toISOString(),
    product: material.product ? { ...material.product } : null,
    concrete: material.concrete.map((row) => ({ ...row })),
    keywords: material.keywords.slice(),
    formats: material.general.formats.map((row) => ({ ...row })),
    topics: material.general.topics.map((row) => ({ ...row })),
  };
}

function g4SmmDateValueV299(value) {
  const text = guruV185Text(value);
  if (!/^\d{4}-\d{2}-\d{2}$/.test(text)) return null;
  const date = new Date(`${text}T12:00:00`);
  return Number.isFinite(date.getTime()) ? date : null;
}

function g4SmmTodayV299(now = new Date()) {
  const pad = (value) => String(value).padStart(2, "0");
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

const G4_SMM_WEEKDAYS_V322 = Object.freeze([
  Object.freeze(["Понедельник", "Пн"]),
  Object.freeze(["Вторник", "Вт"]),
  Object.freeze(["Среда", "Ср"]),
  Object.freeze(["Четверг", "Чт"]),
  Object.freeze(["Пятница", "Пт"]),
  Object.freeze(["Суббота", "Сб"]),
  Object.freeze(["Воскресенье", "Вс"]),
]);

function g4SmmIsoDateV322(date) {
  return g4SmmTodayV299(date);
}

function g4SmmWeekStartIsoV322(value = "", now = new Date()) {
  const parsed = g4SmmDateValueV299(value);
  return g4SmmIsoDateV322(g4SmmStartOfWeekV299(parsed || now));
}

function g4SmmCalendarWeekStartV322(content = g4SmmContentEnsureV299(), now = new Date()) {
  return g4SmmStartOfWeekV299(g4SmmDateValueV299(content?.calendarWeekStart) || now);
}

function g4SmmCalendarDaysV322(content = g4SmmContentEnsureV299(), now = new Date()) {
  const start = g4SmmCalendarWeekStartV322(content, now);
  return G4_SMM_WEEKDAYS_V322.map(([label, short], index) => {
    const date = new Date(start);
    date.setDate(start.getDate() + index);
    return { label, short, date, value: g4SmmIsoDateV322(date) };
  });
}

function g4SmmCalendarWeekLabelV322(content = g4SmmContentEnsureV299(), now = new Date()) {
  const days = g4SmmCalendarDaysV322(content, now);
  const first = days[0]?.date;
  const last = days[6]?.date;
  if (!first || !last) return "";
  const month = (date) => new Intl.DateTimeFormat("ru-RU", { day: "numeric", month: "long" })
    .format(date).replace(/^\d+\s*/, "");
  if (first.getFullYear() !== last.getFullYear())
    return `${first.getDate()} ${month(first)} ${first.getFullYear()} – ${last.getDate()} ${month(last)} ${last.getFullYear()}`;
  const year = last.getFullYear();
  return first.getMonth() === last.getMonth()
    ? `${first.getDate()}–${last.getDate()} ${month(last)} ${year}`
    : `${first.getDate()} ${month(first)} – ${last.getDate()} ${month(last)} ${year}`;
}

function g4SmmIdeaCountLabelV322(count) {
  const value = Math.max(0, Number(count) || 0);
  const mod100 = value % 100;
  const mod10 = value % 10;
  const noun = mod100 >= 11 && mod100 <= 14
    ? "идей"
    : mod10 === 1
      ? "идея"
      : mod10 >= 2 && mod10 <= 4
        ? "идеи"
        : "идей";
  return `${value} ${noun}`;
}

function g4SmmStartOfWeekV299(now = new Date()) {
  const date = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const shift = (date.getDay() + 6) % 7;
  date.setDate(date.getDate() - shift);
  return date;
}

function g4SmmStartOfQuarterV299(now = new Date()) {
  return new Date(now.getFullYear(), Math.floor(now.getMonth() / 3) * 3, 1);
}

function g4SmmPublicationIsRecentV299(publication, since, until = new Date()) {
  const date = g4SmmDateValueV299(publication?.date);
  const inclusiveUntil = new Date(until);
  inclusiveUntil.setHours(23, 59, 59, 999);
  return Boolean(date && date >= since && date <= inclusiveUntil);
}

function g4SmmPublicationFormatV299(publication, strategy = g4SmmStrategyEnsureV298()) {
  return (strategy?.formats || []).find((row) => row.id === publication?.formatId) || null;
}

function g4SmmPublicationTopicV299(publication, strategy = g4SmmStrategyEnsureV298()) {
  return (strategy?.topics || []).find((row) => row.id === publication?.topicId) || null;
}

function g4SmmPublicationFormatLabelV299(publication, strategy = g4SmmStrategyEnsureV298()) {
  return guruV185Text(g4SmmPublicationFormatV299(publication, strategy)?.format) ||
    guruV185Text(publication?.formatLabel);
}

function g4SmmPublicationCardTitleV331(
  publication,
  index,
) {
  return guruV185Text(publication?.title) || `Публикация №${index + 1}`;
}

function g4SmmPublicationTopicLabelV299(publication, strategy = g4SmmStrategyEnsureV298()) {
  return guruV185Text(g4SmmPublicationTopicV299(publication, strategy)?.value) ||
    guruV185Text(publication?.topicLabel);
}

function g4SmmFormatPlatformsV299(format) {
  const allowed = g4SmmMatrixRowsV529(format?.id);
  if (!allowed.length) return g3ProductJourneyUnique(
    guruV185Text(format?.platforms).split(",").map((value) => value.trim()));
  const enabled = new Set((Array.isArray(format?.enabledPlatformIds) ? format.enabledPlatformIds
    : guruV185Text(format?.platforms).split(",")).map(g4SmmPlatformIdV529).filter(Boolean));
  return allowed.filter((row) => enabled.has(row.platform_id)).map((row) => row.display_name);
}

function g4SmmIdeaPlatformRowsV529(idea) {
  const ids = Array.isArray(idea?.selectedPlatformIds) ? idea.selectedPlatformIds : [];
  return ids.map((id) => g4SmmPairProfileV529(idea?.primaryTaskFormatId, id))
    .filter(Boolean);
}

function g4SmmIdeaPlatformsV529(idea) {
  const rows = g4SmmIdeaPlatformRowsV529(idea);
  const known = new Set(rows.map((row) => row.platform_id));
  return [...rows.map((row) => row.display_name),
    ...(idea?.selectedPlatformIds || []).filter((id) => !known.has(id))
      .map((id) => idea.legacyPlatforms?.find((value) => g4SmmPlatformIdV529(value) === id) || id)];
}

function g4SmmPublicationPlatformIdsV532(publication) {
  return g3ProductJourneyUnique((Array.isArray(publication?.platformIds)
    ? publication.platformIds : publication?.platforms || []).map(g4SmmPlatformIdV529).filter(Boolean));
}

function g4SmmIdeaEffectiveContentV529(idea, platformId = "") {
  const base = idea?.base || {};
  const override = idea?.platformOverrides?.[platformId] || {};
  return {
    title: override.title ?? (base.title || ""),
    text: override.text ?? (base.text || guruV185Text(idea?.insight)),
    media: override.media ?? base.media ?? null,
    cta: override.cta ?? base.cta ?? "",
    link: override.link ?? base.link ?? "",
  };
}

function g4SmmMediaCheckV529(media, row) {
  if (media?.assetId && G4_SMM_MISSING_ASSETS_V529.has(media.assetId))
    return { ready: false, status: "adaptation", reason: "Медиа недоступно · загрузите заново" };
  const rules = row.validation_rules || { media_kind: row.media_type, orientation: row.aspect_ratio === "9:16" ? "vertical" : null,
    duration_max_seconds: row.duration_max };
  if (rules.media_kind === "optional" && !media?.assetId) return { ready: true, status: "ready", reason: "" };
  if (!media?.assetId) return { ready: false, status: "adaptation", reason: "Добавьте фото или видео" };
  if (!["image", "video"].includes(media.kind))
    return { ready: false, status: "adaptation", reason: "Нужен файл фото или видео" };
  if (rules.media_kind === "video" && media.kind !== "video")
    return { ready: false, status: "adaptation", reason: "Нужен видеофайл" };
  if (rules.media_kind === "image" && media.kind !== "image")
    return { ready: false, status: "adaptation", reason: "Нужно фото" };
  if (rules.orientation === "square-or-vertical" && media.width && media.height && media.width > media.height)
    return { ready: false, status: "adaptation", reason: "Нужен квадратный или вертикальный вариант" };
  if (rules.orientation === "vertical" && media.width && media.height && media.width / media.height > 0.68)
    return { ready: false, status: "adaptation", reason: "Нужен вертикальный вариант 9:16" };
  if (rules.duration_max_seconds && media.duration && media.duration > rules.duration_max_seconds)
    return { ready: false, status: "adaptation", reason: `Видео длиннее ${rules.duration_max_seconds} сек` };
  return { ready: true, status: "ready", reason: "" };
}

function g4SmmIdeaReadinessV529(idea) {
  const rows = g4SmmIdeaPlatformRowsV529(idea);
  const items = rows.map((row) => {
    const value = g4SmmIdeaEffectiveContentV529(idea, row.platform_id);
    const media = g4SmmMediaCheckV529(value.media, row);
    const nativeTitle = idea?.platformOverrides?.[row.platform_id]?.title ?? idea?.base?.title ?? "";
    const titleModel = row.title_model || { supported: row.title_supported, max_characters: row.title_max };
    const reason = !guruV185Text(value.text) ? "Добавьте текст"
      : titleModel.supported && !guruV185Text(nativeTitle) ? "Добавьте название"
        : titleModel.max_characters && nativeTitle.length > titleModel.max_characters ? `Название длиннее ${titleModel.max_characters} символов`
          : media.reason;
    return { row, ready: !reason, status: reason ? "adaptation" : "ready", reason };
  });
  const known = new Set(rows.map((row) => row.platform_id));
  (idea?.selectedPlatformIds || []).filter((id) => !known.has(id)).forEach((id) =>
    items.push({ row: { platform_id: id,
      display_name: idea.legacyPlatforms?.find((value) => g4SmmPlatformIdV529(value) === id) || id,
      native_format: "Прежняя площадка",
      preview_model: "legacy", media_type: "optional", supported: false,
      platform_notes: "Сохранено из прежних данных; для текущего формата площадка не поддерживается." },
    ready: false, status: "unsupported", reason: "Не поддерживается для формата" }));
  return { items, ready: items.filter((item) => item.ready).length, total: items.length,
    complete: Boolean(items.length) && items.every((item) => item.ready) };
}

function g4SmmPublicationKindV299(publication, strategy = g4SmmStrategyEnsureV298()) {
  const value = g4SmmPublicationFormatLabelV299(publication, strategy).toLocaleLowerCase("ru-RU");
  if (/коротк.*вертик|reels|short/.test(value)) return "videos";
  if (/карусел|подборк|полезн.*публик/.test(value)) return "carousels";
  if (/кейс|результат|до\s*\/\s*после/.test(value)) return "cases";
  return "other";
}

function g4SmmIdeaKindV322(idea, strategy = g4SmmStrategyEnsureV298()) {
  const format = (strategy?.formats || []).find((row) =>
    guruV185Text(row?.id) === guruV185Text(idea?.primaryTaskFormatId),
  );
  return format
    ? g4SmmPublicationKindV299({ formatId: format.id, formatLabel: format.format }, strategy)
    : "other";
}

function g4SmmPublishedV299(content = g4SmmContentEnsureV299()) {
  return (content?.publications || []).filter((publication) => publication.status === "published");
}

function g4SmmComparableHistoryV299(publication, content, now = new Date()) {
  const cutoff = new Date(now.getTime() - 90 * 24 * 60 * 60 * 1000);
  const formatId = guruV185Text(publication?.formatId);
  const formatLabel = g4SmmPublicationFormatLabelV299(publication).toLocaleLowerCase("ru-RU");
  if (!formatId && !formatLabel) return [];
  return g4SmmPublishedV299(content).filter((candidate) => {
    if (candidate.id === publication.id || !g4SmmPublicationIsRecentV299(candidate, cutoff, now))
      return false;
    if (formatId && candidate.formatId) return candidate.formatId === formatId;
    return g4SmmPublicationFormatLabelV299(candidate).toLocaleLowerCase("ru-RU") === formatLabel;
  });
}

function g4SmmMetricNumberV299(value) {
  if (value === "" || value === null || value === undefined) return null;
  const number = Number(value);
  return Number.isFinite(number) && number >= 0 ? number : null;
}

function g4SmmMetricVerdictV299(publication, metricKey, content = g4SmmContentEnsureV299()) {
  const value = g4SmmMetricNumberV299(publication?.results?.[metricKey]);
  if (value === null) return { status: "empty", label: "Факт не указан" };
  const history = g4SmmComparableHistoryV299(publication, content);
  if (history.length < 3)
    return { status: "insufficient", label: "Недостаточно данных для сравнения", historyCount: history.length };
  const values = history
    .map((candidate) => g4SmmMetricNumberV299(candidate?.results?.[metricKey]))
    .filter((number) => number !== null);
  if (values.length < 3)
    return { status: "insufficient", label: "Недостаточно данных для сравнения", historyCount: values.length };
  const average = values.reduce((sum, number) => sum + number, 0) / values.length;
  if (!(average > 0))
    return { status: "insufficient", label: "Недостаточно данных для сравнения", historyCount: values.length };
  const ratio = (value / average) * 100;
  const thresholds = g4SmmStrategyEnsureV298()?.thresholds || {};
  const weak = Math.max(0, Number(thresholds.weakMax) || 70);
  const normal = Math.max(weak, Number(thresholds.normalMax) || 130);
  const strong = Math.max(normal, Number(thresholds.strongMax) || 200);
  const verdict = ratio < weak
    ? ["weak", "Слабый"]
    : ratio < normal
      ? ["normal", "Нормальный"]
      : ratio <= strong
        ? ["strong", "Сильный"]
        : ["very_strong", "Очень сильный"];
  return {
    status: verdict[0],
    label: verdict[1],
    ratio,
    average,
    historyCount: values.length,
  };
}

function g4SmmContentSummaryV299(
  content = g4SmmContentEnsureV299(),
  strategy = g4SmmStrategyEnsureV298(),
  now = new Date(),
) {
  const published = g4SmmPublishedV299(content);
  const weekStart = g4SmmCalendarWeekStartV322(content, now);
  const weekEnd = new Date(weekStart);
  weekEnd.setDate(weekStart.getDate() + 6);
  const quarterStart = g4SmmStartOfQuarterV299(now);
  const last90 = new Date(now.getTime() - 90 * 24 * 60 * 60 * 1000);
  const last21 = new Date(now.getTime() - 21 * 24 * 60 * 60 * 1000);
  const week = published.filter((publication) =>
    g4SmmPublicationIsRecentV299(publication, weekStart, weekEnd),
  );
  const quarter = published.filter((publication) =>
    g4SmmPublicationIsRecentV299(publication, quarterStart, now),
  );
  const targets = {
    videos: Math.max(0, Number(strategy?.volume?.shortVideos) || 0),
    carousels: Math.max(0, Number(strategy?.volume?.carousels) || 0),
    cases: Math.max(0, Number(strategy?.volume?.cases) || 0),
  };
  const counts = Object.fromEntries(
    Object.keys(targets).map((key) => [
      key,
      week.filter((publication) => g4SmmPublicationKindV299(publication, strategy) === key).length,
    ]),
  );
  const formulatedIdeas = (content?.ideas || []).filter((idea) => guruV185Text(idea?.insight));
  const scheduledIdeas = formulatedIdeas.filter((idea) => {
    const date = g4SmmDateValueV299(idea?.scheduledDate);
    return Boolean(date && date >= weekStart && date <= weekEnd);
  });
  const plannedCounts = Object.fromEntries(
    Object.keys(targets).map((key) => [
      key,
      scheduledIdeas.filter((idea) => g4SmmIdeaKindV322(idea, strategy) === key).length,
    ]),
  );
  const scheduledDays = new Set(scheduledIdeas.map((idea) => idea.scheduledDate)).size;
  const unscheduled = formulatedIdeas.filter((idea) => !g4SmmDateValueV299(idea?.scheduledDate));
  const unclassified = scheduledIdeas.filter((idea) =>
    !Object.prototype.hasOwnProperty.call(targets, g4SmmIdeaKindV322(idea, strategy)),
  );
  const recent90 = published.filter((publication) =>
    g4SmmPublicationIsRecentV299(publication, last90, now),
  );
  const unusedPairs = [];
  (strategy?.formats || []).forEach((format) => {
    g4SmmFormatPlatformsV299(format).forEach((platform) => {
      const used = recent90.some((publication) => {
        const sameFormat = publication.formatId
          ? publication.formatId === format.id
          : g4SmmPublicationFormatLabelV299(publication, strategy).toLocaleLowerCase("ru-RU") ===
            guruV185Text(format.format).toLocaleLowerCase("ru-RU");
        return sameFormat && (publication.platforms || []).some(
          (value) => g4SmmPlatformIdV529(value) === g4SmmPlatformIdV529(platform),
        );
      });
      if (!used) unusedPairs.push({ formatId: format.id, format: format.format, platform });
    });
  });
  const recent21 = published.filter((publication) =>
    g4SmmPublicationIsRecentV299(publication, last21, now),
  );
  const staleTopics = (strategy?.topics || []).filter((topic) =>
    !recent21.some((publication) => publication.topicId
      ? publication.topicId === topic.id
      : g4SmmPublicationTopicLabelV299(publication, strategy).toLocaleLowerCase("ru-RU") ===
        guruV185Text(topic.value).toLocaleLowerCase("ru-RU")),
  );
  const quarterTotals = g4SmmStrategyTotalsV298(strategy);
  return {
    week: { counts, targets },
    plan: {
      counts: plannedCounts,
      total: scheduledIdeas.length,
      days: scheduledDays,
      unscheduled: unscheduled.length,
      unclassified: unclassified.length,
      weekLabel: g4SmmCalendarWeekLabelV322(content, now),
    },
    quarter: {
      published: quarter.filter((publication) =>
        ["videos", "carousels", "cases"].includes(g4SmmPublicationKindV299(publication, strategy)),
      ).length,
      targetMin: quarterTotals.quarterMin,
      targetMax: quarterTotals.quarterMax,
    },
    unusedPairs,
    staleTopics,
  };
}

function g4SmmGateStructureAuditV299(workspace = state) {
  return Object.fromEntries(["gate-0", "gate-1", "gate-2", "gate-3"].map((gateId) => {
    const gate = (workspace?.gates || []).find((item) => item?.id === gateId);
    const cards = Array.isArray(gate?.cards) ? gate.cards : [];
    return [gateId, {
      cards: cards.length,
      instructionRows: cards.reduce((sum, card) => sum + (Array.isArray(card?.instructionRows) ? card.instructionRows.length : 0), 0),
      pageRows: cards.reduce((sum, card) => sum + (Array.isArray(card?.pageRows) ? card.pageRows.length : 0), 0),
      exactJson: JSON.stringify(gate || null),
    }];
  }));
}

function g4SmmIdeaStageV299(idea) {
  return G4_SMM_IDEA_STAGES_V299.find((stage) => stage.key === idea?.stage) ||
    G4_SMM_IDEA_STAGES_V299[0];
}

function g4SmmIdeaStageVisualV299(idea) {
  if (idea?.stage === "verification" && idea?.publicationId) return "ready";
  if (idea?.stage === "incubation") return "not_required";
  if (idea?.stage === "collection") return "not_started";
  return "in_progress";
}

function g4SmmPublicationVisualV299(status) {
  if (status === "published" || status === "ready") return "ready";
  if (status === "in_progress") return "in_progress";
  if (status === "cancelled") return "not_required";
  return "not_started";
}

function g4SmmPublicationStatusLabelV299(status) {
  return G4_SMM_PUBLICATION_STATUSES_V299.find(([key]) => key === status)?.[1] ||
    "Не начато";
}

/* Этап идеи читает только уже существующие записи. Полный продуктовый
   snapshot подготавливает Gate 0 для других экранов и потому здесь не нужен. */
function g4SmmIdeaFoundationSnapshotReadOnlyV529(product, workspace = state) {
  const scoped = Object.fromEntries(
    ["segments", "jtbd", "positioning", "usp", "offers", "cta"].map((field) => {
      const resolved = g4SmmScopedRecordsReadOnlyV299(product, field, workspace);
      const value = g3ProductJourneyUnique(resolved.records.map((record) =>
        field === "jtbd"
          ? guruV194JtbdSentence(guruV194JtbdParts(record)) || guruV185Text(record?.value)
          : guruV185Text(record?.value),
      )).join("\n");
      return [field, { field, ...resolved, value }];
    }),
  );
  const page = g4SmmProductPageReadOnlyV299(product, workspace);
  const mega = workspace?.gates?.find((gate) => gate.id === "gate-0")?.cards
    ?.find(isMegaMarketingCard)?.megaMarketing;
  const landing = guruV185Text(mega?.platformV2?.urlsV1?.products?.[product.id]);
  return {
    product,
    page,
    scoped,
    landing,
    campaigns: [],
    jtbd: scoped.jtbd.value,
    segment: scoped.segments.value,
    positioning: scoped.positioning.value,
    usp: scoped.usp.value,
  };
}

function g4SmmIdeaMaterialHtmlV299(idea, companySources) {
  const product = idea?.messageStageV1 && !g4PlanProductIdV1 ? null : g4SmmProductReadOnlyV299(idea?.productId || g4PlanProductIdV1);
  if (!product) {
    const material = g4SmmIdeaCompanyMaterial(idea, state, companySources);
    return `<div class="g4-smm-material-v299">${material.length
      ? `<div class="guru-strategic-flow-v286 g4-smm-idea-foundation-v313" data-g4-smm-idea-foundation-v313>
          ${material.map(([, label, field]) => guruStrategicRowV286(label, field)).join("")}
        </div>`
      : '<span class="g4-smm-empty-v299">Пока нет исходных материалов компании.</span>'}</div>`;
  }

  const message = g4SmmIdeaMessageV1(idea);
  if (message?.sourceBindingV1) {
    const material = g4SmmIdeaMaterialV299(idea).concrete.filter(field => field.value);
    const stale = g4MessageLineStale(message, g4MessageModel("product", product));
    return `<div class="g4-smm-material-v299">
      ${stale ? '<p class="g4-message-muted">Показана использованная редакция. Источники требуют сверки.</p>' : ""}
      <div class="guru-strategic-flow-v286 g4-smm-idea-foundation-v313" data-g4-smm-idea-foundation-v313>
        ${material.map(field => guruStrategicRowV286(field.label, field)).join("")}
      </div></div>`;
  }

  /* Одна модель и один шаблон цепочки со «Стратегической основой»:
     этап идеи всегда отражает текущие Gate 0–3 выбранного продукта. */
  const snapshot = g4SmmIdeaFoundationSnapshotReadOnlyV529(product);
  const model = guruStrategicFoundationModelV286(product, {
    snapshot,
    readOnly: true,
  });
  const creationField = {
    value: guruV185Text(snapshot.page.row?.contextFields?.productCreationV253),
    source: "Gate 1 · Карточка товара",
    target: g3ProductJourneyPageTarget(model.snapshot, {
      contextKey: "productCreationV253",
      sectionKey: "productCreationV253",
    }),
  };
  return `<div class="g4-smm-material-v299">
    <div class="guru-strategic-flow-v286 g4-smm-idea-foundation-v313" data-g4-smm-idea-foundation-v313 data-guru-strategic-product-flow>
      ${guruStrategicFoundationFlowHtmlV529(model)}
    </div>
    <section class="g4-smm-material-extra-v529" aria-label="Дополнительный материал">
      <strong class="guru-strategic-step-title-v529">Дополнительный материал</strong>
      ${guruStrategicRowV286("Как создаётся", creationField)}
    </section>
  </div>`;
}

/* Маршрут — производная от стабильных связей стратегии, а не поле идеи.
   В каждой паре: название шага и ожидаемый результат для зрителя. */
const G4_SMM_DIGESTION_ROADMAPS_V527 = Object.freeze({
  "1:6": [
    ["Узнаваемый тренд / событие", "Зритель сразу узнаёт актуальный повод и останавливается."],
    ["Связь с продуктом", "Становится понятно, почему этот повод относится к продукту."],
    ["Собственный поворот", "Появляется оригинальный взгляд бренда, а не повтор тренда."],
    ["Продукт в действии", "В кадре видно применение продукта в контексте повода."],
    ["Эмоциональный финал", "Одна законченная эмоция или мысль завершает ролик."],
    ["CTA", "Зрителю предложено одно конкретное действие после просмотра."],
  ],
  "1:3": [
    ["Вопрос / проблема в первых секундах", "Знакомый вопрос даёт причину остановиться и смотреть дальше."],
    ["Короткий ответ", "Зритель сразу понимает главный вывод объяснения."],
    ["2-3 доказательства или шага", "Факты или последовательность показывают, почему ответ верен."],
    ["Наглядный пример", "На продукте или ситуации видно, как работает объяснение."],
    ["Итог одной фразой", "Одна законченная мысль остаётся после ролика."],
    ["CTA сохранить / посмотреть", "Предложено одно конкретное действие: сохранить или узнать больше."],
  ],
  "1:4": [
    ["Будущий результат", "Первый кадр показывает итог и даёт причину смотреть процесс."],
    ["Исходный материал", "Зритель понимает, с чем команда начала работу."],
    ["Ключевые этапы", "Видна последовательность действий без лишних деталей."],
    ["Самая интересная деталь", "Выделен момент, который отличает этот процесс."],
    ["Финальная сборка", "Показано, как отдельные действия складываются в результат."],
    ["Готовое изделие", "Итог виден целиком и завершает историю процесса."],
    ["CTA", "Предложено одно конкретное следующее действие."],
  ],
  "1:5": [
    ["Результат первым кадром", "Сразу показать зрителю итог и дать причину продолжить просмотр."],
    ["Что было нужно", "Быстро объяснить исходную ситуацию или задачу."],
    ["Что сделали", "Показать главное действие или решение."],
    ["Ключевой момент", "Выделить то, что сильнее всего повлияло на результат."],
    ["Итог крупно", "Ещё раз ясно показать конечный результат."],
    ["Подтверждение", "Дать факт, визуальное доказательство, деталь или сравнение."],
    ["CTA", "Предложить одно конкретное следующее действие."],
  ],
  "3:3": [
    ["Обложка с конкретной пользой", "Первый слайд обещает ясный результат просмотра подборки."],
    ["Контекст", "Зритель понимает, к какой ситуации относится объяснение."],
    ["Главный принцип", "Названо правило, которое связывает следующие шаги."],
    ["Шаг 1", "Показано первое применимое действие."],
    ["Шаг 2", "Показано следующее действие и его связь с первым."],
    ["Шаг 3", "Последнее действие завершает последовательность."],
    ["Пример", "На конкретном случае видно применение принципа."],
    ["Итог / чек-лист", "Короткая сводка помогает восстановить весь маршрут."],
    ["CTA сохранить", "Предложено сохранить подборку для дальнейшего применения."],
  ],
  "3:1": [
    ["Проблема на обложке", "Знакомая проблема побуждает открыть подборку."],
    ["Как она проявляется", "Зритель узнаёт конкретные признаки своей ситуации."],
    ["Почему возникает", "Объяснена причина, а не только внешний симптом."],
    ["Что обычно делают", "Показан распространённый подход и его ограничение."],
    ["Правильный подход", "Сформулирован принцип более подходящего решения."],
    ["Решение по шагам", "Действия выстроены в понятной последовательности."],
    ["Результат", "Видно, что изменилось после применения решения."],
    ["CTA", "Предложено одно конкретное следующее действие."],
  ],
  "3:5": [
    ["Результат на обложке", "Итог кейса даёт причину листать дальше."],
    ["Исходная ситуация", "Зритель понимает начальные условия."],
    ["Задача", "Ясно, какой результат требовалось получить."],
    ["Решение", "Назван выбранный подход к задаче."],
    ["Процесс", "Показаны ключевые действия по порядку."],
    ["Важная деталь", "Выделено решение, заметно повлиявшее на итог."],
    ["Итог", "Финальный результат показан ясно и целиком."],
    ["Что можно вынести из кейса", "Одна полезная мысль связывает кейс с опытом зрителя."],
    ["CTA", "Предложено одно конкретное следующее действие."],
  ],
  "2:5": [
    ["Сильное итоговое фото", "Первый кадр показывает результат и привлекает внимание."],
    ["Что за изделие / задача", "Подпись даёт необходимый контекст без догадок."],
    ["Что сделали", "Названы основные действия, приведшие к результату."],
    ["Особенность работы", "Показана деталь, отличающая этот кейс."],
    ["Итог", "Финальное фото и одна мысль завершают историю."],
    ["CTA", "Предложено одно конкретное следующее действие."],
  ],
  "2:2": [
    ["До", "Исходное фото ясно показывает начальное состояние."],
    ["Что требовало изменения", "Зритель понимает конкретную проблему или задачу."],
    ["Что сделали", "Показаны действия между двумя состояниями."],
    ["После", "Сопоставимое фото показывает результат без дополнительных обещаний."],
    ["Что изменилось", "Названы заметные отличия и практический эффект."],
    ["Деталь крупным планом", "Факт или визуальная деталь подтверждает изменение."],
    ["CTA", "Предложено одно конкретное следующее действие."],
  ],
  "4:1": [
    ["Проблема в заголовке", "Заголовок помогает читателю узнать свою задачу."],
    ["Почему это важно", "Показаны последствия проблемы для читателя."],
    ["Причина", "Объяснён источник проблемы, а не только её признак."],
    ["Типичные ошибки", "Читатель видит, какие действия не приводят к решению."],
    ["Решение", "Сформулирован подход, который устраняет причину."],
    ["Пошаговые рекомендации", "Подход разложен на применимые действия."],
    ["Пример", "Конкретный случай подтверждает, как работает решение."],
    ["Вывод", "Одна законченная мысль подводит итог статье."],
    ["CTA", "Предложено одно конкретное следующее действие."],
  ],
  "4:3": [
    ["Вопрос в заголовке", "Читатель сразу узнаёт вопрос, на который отвечает статья."],
    ["Короткий ответ сразу", "Главный вывод доступен без чтения всей статьи."],
    ["Что нужно знать", "Дан контекст, без которого ответ легко понять неверно."],
    ["Основные принципы", "Показаны правила, объясняющие ответ."],
    ["Примеры", "Конкретные случаи служат доказательством принципов."],
    ["Практическое применение", "Читатель понимает, как использовать знание."],
    ["Краткий вывод", "Одна законченная мысль завершает объяснение."],
  ],
  "4:5": [
    ["Результат в заголовке / лиде", "Итог кейса даёт причину читать статью."],
    ["Исходная ситуация", "Описаны начальные условия проекта."],
    ["Задача", "Ясно, какого результата нужно было достичь."],
    ["Ограничения", "Показаны условия, повлиявшие на выбор решения."],
    ["Решение", "Назван выбранный подход и его логика."],
    ["Процесс", "Основные действия изложены по порядку."],
    ["Результат", "Показано, что получилось на практике."],
    ["Доказательства", "Факты, цифры или примеры подтверждают итог."],
    ["Вывод", "Одна законченная мысль завершает кейс."],
  ],
  "6:4": [
    ["Результат и обещание видео", "Зритель видит итог и понимает, что узнает дальше."],
    ["Исходная задача", "Дан контекст начала работы."],
    ["Подготовка", "Показаны материалы и решения перед стартом."],
    ["Последовательный процесс", "Этапы работы идут в понятном порядке."],
    ["Ключевые решения", "Выделено, почему были выбраны важные действия."],
    ["Ошибки / сложности", "Показано, что мешало и как это преодолели."],
    ["Финальная сборка", "Видно, как работа складывается в готовое целое."],
    ["Результат", "Итог показан и подтверждён конкретными деталями."],
    ["Вывод", "Одна законченная мысль завершает историю."],
    ["CTA", "Предложено одно конкретное следующее действие."],
  ],
  "5:4": [
    ["Что сегодня создаём", "Первая история задаёт цель и повод следить за процессом."],
    ["Первый этап", "Показано, с чего начинается работа."],
    ["Интересная деталь", "Выделен момент, который удерживает внимание."],
    ["Следующий этап", "Зритель видит развитие процесса, а не разрозненные кадры."],
    ["Интерактив / вопрос", "Один вопрос вовлекает зрителя в происходящее."],
    ["Почти готово", "Показано приближение к обещанному итогу."],
    ["Результат", "Готовый итог ясно виден и завершает историю."],
    ["CTA / ссылка", "Предложено одно действие или переход по ссылке."],
  ],
});

function g4SmmDigestionRoadmapV527(formatId, topicId) {
  const format = /^g4-smm-format-v298-([1-6])$/.exec(guruV185Text(formatId))?.[1];
  const topic = /^g4-smm-topic-v298-([1-6])$/.exec(guruV185Text(topicId))?.[1];
  return G4_SMM_DIGESTION_ROADMAPS_V527[`${format}:${topic}`] || null;
}

function g4SmmDigestionRoadmapHtmlV527(idea, strategy) {
  const format = (strategy?.formats || []).find((row) => row.id === idea?.primaryTaskFormatId);
  const topic = g4SmmFormatTopicsV308(format, strategy).find((row) => row.id === idea?.topicId);
  const steps = format && topic ? g4SmmDigestionRoadmapV527(format.id, topic.id) : null;
  const adaptations = g3ProductJourneyUnique(g4SmmIdeaPlatformRowsV529(idea)
    .filter((row) => row.platform_notes)
    .map((row) => `${row.display_name}: ${row.platform_notes}`));
  return `<section class="g4-smm-digestion-roadmap-v527" aria-label="Дорожная карта" data-g4-smm-digestion-roadmap-v527>
    <div class="g4-smm-digestion-column-head-v527"><h4>Дорожная карта</h4><small>${format && topic ? `${escapeHtml(format.format)} · ${escapeHtml(topic.value)}` : "Формат + тема"}</small></div>
    ${steps ? '<strong class="g4-smm-route-label-v529">Основной маршрут материала</strong>' : ""}
    ${steps ? `<ol class="g4-smm-digestion-steps-v527">${steps.map(([title, description]) => `<li><strong>${escapeHtml(title)}</strong><span>${escapeHtml(description)}</span></li>`).join("")}</ol>`
      : `<p class="g4-smm-empty-v299">${format && topic ? "Для этой связки формат и тема маршрут пока не задан." : "Выберите формат и тему — маршрут появится автоматически."}</p>`}
    ${adaptations.length ? `<div class="g4-smm-adaptations-v529"><strong>Адаптация для площадок</strong>${adaptations.map((note) => `<p>${escapeHtml(note)}</p>`).join("")}</div>` : ""}
  </section>`;
}

/* Стадия 2 хранит только стабильные id формата и темы. Сводка и маршрут
   всегда читаются из актуальной стратегии, а мысли остаются в идее. */
function g4SmmIdeaSelectorsHtmlV527(idea, locked = false, strategy = g4SmmStrategyEnsureV298()) {
  if (!strategy) return "";
  const selectedId = guruV185Text(idea?.primaryTaskFormatId);
  const selected = (strategy.formats || []).find((row) =>
    guruV185Text(row?.id) === selectedId,
  ) || null;
  const topics = selected ? g4SmmFormatTopicsV308(selected, strategy) : [];
  const selectedTopicId = guruV185Text(idea?.topicId);
  const selectedTopic = topics.find((topic) => guruV185Text(topic?.id) === selectedTopicId) || null;
  return `<div class="g4-smm-idea-primary-selectors-v345 g4-smm-digestion-selectors-v527">
      <label class="g1-field">
        <span>Формат идеи</span>
        <select class="g1-input ${selected ? "is-filled" : "is-empty"}" data-g4-smm-idea-field-v299="primaryTaskFormatId" data-g4-smm-idea-id-v299="${escapeAttr(idea.id)}" ${locked ? "disabled" : ""}>
          <option value="">Выберите формат</option>
          ${g4SmmFormatsOrderedBy5AV303(strategy.formats).map(({ format: row }) => `<option value="${escapeAttr(row.id)}" ${guruV185Text(row.id) === selectedId ? "selected" : ""}>${escapeHtml(row.format)}</option>`).join("")}
        </select>
      </label>
      <label class="g1-field">
        <span>Тема</span>
        <select class="g1-input ${selectedTopic ? "is-filled" : "is-empty"}" data-g4-smm-idea-field-v299="topicId" data-g4-smm-idea-id-v299="${escapeAttr(idea.id)}" ${!selected || locked ? "disabled" : ""}>
          <option value="">Выберите тему</option>
          ${topics.map((topic) => `<option value="${escapeAttr(topic.id)}" ${guruV185Text(topic.id) === selectedTopicId ? "selected" : ""}>${escapeHtml(topic.value)}</option>`).join("")}
        </select>
      </label>
      <div class="g4-smm-idea-platform-picker-v529"><strong>Площадки идеи</strong><span class="g4-smm-platform-chips-v335">${selected ? g4SmmMatrixRowsV529(selected.id).map((row) => `<label class="g4-smm-platform-option-v530"><input type="checkbox" data-g4-smm-idea-platform-v529="${escapeAttr(row.platform_id)}" data-g4-smm-idea-id-v529="${escapeAttr(idea.id)}" ${(idea.selectedPlatformIds || []).includes(row.platform_id) ? "checked" : ""} ${locked ? "disabled" : ""}><span>${escapeHtml(row.display_name)}</span></label>`).join("") : "Выберите формат"}</span></div>
    </div>`;
}

function g4SmmIdeaPrimaryTaskHtmlV315(idea, strategy = g4SmmStrategyEnsureV298(), company = false) {
  if (!strategy) return "";
  const selected = (strategy.formats || []).find((row) =>
    guruV185Text(row?.id) === guruV185Text(idea?.primaryTaskFormatId),
  ) || null;
  const projection = g4SmmPeriodProjectionV304(strategy);
  const volume = selected ? g4SmmFormatVolumeV305(selected, strategy, projection) : null;
  const selectedTopic = selected ? g4SmmFormatTopicsV308(selected, strategy).find((topic) =>
    guruV185Text(topic?.id) === guruV185Text(idea?.topicId),
  ) : null;
  return `<section class="g4-smm-idea-primary-task-v315" data-g4-smm-idea-primary-task-v315 aria-label="Основная задача">
    <div class="g4-smm-digestion-column-head-v527"><h4>Основная задача</h4><small>Из выбранной стратегии</small></div>
    ${selected ? `<div class="g4-smm-idea-task-details-v316" data-g4-smm-idea-primary-task-live-v315="${escapeAttr(selected.id)}">
      <div><strong>Основная задача</strong><span>${escapeHtml(selected.task) || "—"}</span></div>
      <div><strong>Формат</strong><span>${escapeHtml(company ? g4CompanyPromotionFormatLabel(selected) : selected.format) || "—"}</span></div>
      <div><strong>Тема</strong><span>${escapeHtml(selectedTopic?.value) || "Не выбрана"}</span></div>
      <div><strong>Объём контента</strong><span class="g4-smm-format-volume-v305"><b>${escapeHtml(volume.projected)}</b><small>${escapeHtml(volume.note)}</small></span></div>
      <div><strong>${company ? "Площадки идеи" : "Площадки"}</strong><span>${escapeHtml((company ? g4SmmCompanyWorkflowPlatformNames(idea) : g4SmmIdeaPlatformsV529(idea)).join(", ")) || "—"}</span></div>
    </div>` : `<p class="g4-smm-empty-v299">${company ? "Формат исходной идеи недоступен." : "Выберите основную задачу — здесь появится связанная строка SMM-стратегии."}</p>`}
  </section>`;
}

function g4SmmPublicationForIdeaV324(idea, content = g4SmmContentEnsureV299()) {
  if (!idea || !content) return null;
  return (idea.publicationId
    ? content.publications.find((item) => item.id === idea.publicationId)
    : null) || content.publications.find((item) => item.sourceIdeaId === idea.id) || null;
}

function g4SmmIdeaTitleExcerpt(insight) {
  const text = guruV185Text(insight).replace(/^идея\s*:\s*/iu, "");
  for (const part of text.split(/[\r\n]+|(?<=[.!?])\s+/u)) {
    const sentence = part.trim().replace(/[.!?]+$/u, "");
    const words = [...sentence.matchAll(/[\p{L}\p{N}]+(?:[-‑][\p{L}\p{N}]+)*/gu)];
    if (words.length < 4 || /https?:\/\/|www\./iu.test(sentence)) continue;
    if (words.length <= 9 && sentence.length <= 110) return sentence;
    if (words.length > 9) {
      const end = words[8].index + words[8][0].length;
      if (end <= 109) return sentence.slice(0, end) + "…";
    }
  }
  return "";
}

function g4SmmIdeaNameV332(idea, index, productName = "") {
  const name = guruV185Text(idea?.name).replace(/\s*·\s*(?:Компания|Продукт\s*\/\s*Услуга)$/iu, "");
  if (name && name !== guruV185Text(productName) && !/^идея(?:\s*№\s*\d+)?$/iu.test(name)) return name;
  return g4SmmIdeaTitleExcerpt(idea?.insight) || g4SmmIdeaTitleExcerpt(idea?.base?.text) || name || `Идея №${index + 1}`;
}

function g4SmmIdeaComparisonKey(value) {
  return guruV185Text(value).toLocaleLowerCase("ru").replace(/[^\p{L}\p{N}]+/gu, " ").trim();
}

function g4SmmGeneratedIdeaTitle(result, ideas, productName = "") {
  const name = guruV185Text(result?.title) || g4SmmIdeaTitleExcerpt(result?.insight);
  const key = g4SmmIdeaComparisonKey(name);
  if (key && ideas.some((idea, index) => g4SmmIdeaComparisonKey(g4SmmIdeaNameV332(idea, index, productName)) === key))
    throw Error("Такое название идеи уже есть. Попробуйте сформировать идею ещё раз.");
  return name;
}

function g4SmmIdeaMetadata(idea, index, strategy, company, combination) {
  const activity = company && G4_COMPANY_PROMOTION_BY_ID.get(idea.promotionRowId);
  const format = strategy.formats.find(row => row.id === idea.primaryTaskFormatId);
  const topic = format && g4SmmFormatTopicsV308(format, strategy).find(row => row.id === idea.topicId);
  return [`№${index + 1}`, company && !g4PlanProductIdV1 ? "Компания" : "Продукт/Услуга",
    activity?.label || (format && (company ? g4CompanyPromotionFormatLabel(format) : format.format)),
    combination?.topic || activity?.topic || topic?.value].filter(Boolean).join(" · ");
}

/* A scenario is a working outline, not a platform-imposed duration or a completion gate.
   Drafts are keyed by the strategy format ID so switching formats preserves both drafts. */
const G4_SMM_SCENARIOS_V548 = Object.freeze({
  "g4-smm-format-v298-1": {
    title: "Сценарий короткого видео", marker: "Время", visual: "Кадр и текст на экране", support: "Звук / озвучка", add: "Добавить кадр",
    source: "https://ads.tiktok.com/business/en/creative-codes",
    rows: [
      ["hook", "0–3 сек", "Хук", "Что зритель увидит сразу?", "Первая фраза или звук"],
      ["promise", "3–6 сек", "Обещание", "Почему стоит досмотреть?", "Обещание пользы"],
      ["body", "6–20 сек", "Раскрытие", "Действия, детали и титры", "Реплики и звуки"],
      ["proof", "20–26 сек", "Результат", "Доказательство или итог", "Что подтверждает результат?"],
      ["cta", "26–30 сек", "Действие", "Финальный кадр и призыв", "Одна следующая реплика"],
    ],
  },
  "g4-smm-format-v298-2": {
    title: "Сценарий фото / кейса", marker: "Блок", visual: "Кадр / доказательство", support: "Подпись / смысл", add: "Добавить блок",
    source: "https://ads.tiktok.com/business/library/Image_Ads_Carousel_Ads_Playbook.pdf",
    rows: [
      ["focus", "1", "Главный кадр", "Какое фото покажет суть?", "Короткий тезис"],
      ["context", "2", "Контекст", "Что было до или какая была задача?", "Факт без преувеличения"],
      ["process", "3", "Решение", "Что сделали? Как это показать?", "Важная деталь процесса"],
      ["result", "4", "Результат", "Проверяемое подтверждение", "Итог и следующее действие"],
    ],
  },
  "g4-smm-format-v298-3": {
    title: "Сценарий карусели", marker: "Слайд", visual: "Изображение и текст", support: "Смысл слайда", add: "Добавить слайд",
    source: "https://ads.tiktok.com/business/library/Image_Ads_Carousel_Ads_Playbook.pdf",
    rows: [
      ["cover", "1", "Обложка", "Первый визуал и короткий заголовок", "Причина листать дальше"],
      ["problem", "2", "Контекст", "Проблема или исходная ситуация", "Один понятный тезис"],
      ["detail", "3", "Объяснение", "Шаг, пример или сравнение", "Что нового узнаёт зритель?"],
      ["proof", "4", "Доказательство", "Факт, результат или деталь", "Почему этому можно доверять?"],
      ["cta", "5", "Финал", "Вывод и призыв", "Одно следующее действие"],
    ],
  },
  "g4-smm-format-v298-4": {
    title: "План экспертного текста", marker: "Раздел", visual: "Заголовок и содержание", support: "Факт / пример", add: "Добавить раздел",
    source: "https://developers.google.com/search/docs/fundamentals/creating-helpful-content",
    rows: [
      ["question", "1", "Вопрос", "Какую задачу решает текст?", "Для кого это важно?"],
      ["answer", "2", "Короткий ответ", "Главный вывод в начале", "На чём основан вывод?"],
      ["explain", "3", "Разбор", "Шаги, нюансы и ограничения", "Собственный опыт или источник"],
      ["example", "4", "Пример", "Конкретная ситуация или кейс", "Проверяемые данные"],
      ["finish", "5", "Итог", "Что читатель может сделать дальше?", "Один ясный вывод"],
    ],
  },
  "g4-smm-format-v298-5": {
    title: "Сценарий Stories", marker: "Экран", visual: "Кадр и текст", support: "Интерактив / действие", add: "Добавить экран",
    rows: [
      ["start", "1", "Зацепка", "Первый экран и вопрос", "Повод смотреть дальше"],
      ["context", "2", "Контекст", "Деталь из процесса или ситуации", "Опрос или реакция, если уместно"],
      ["value", "3", "Польза", "Результат или полезное наблюдение", "Что зритель узнал?"],
      ["action", "4", "Действие", "Финальный экран", "Ответ, переход или другая цель"],
    ],
  },
  "g4-smm-format-v298-6": {
    title: "Сценарий длинного видео", marker: "Таймкод", visual: "Кадр / содержание", support: "Тезис / озвучка", add: "Добавить главу",
    source: "https://support.google.com/youtube/answer/9884579?hl=ru",
    rows: [
      ["intro", "00:00", "Вступление", "Вопрос и обещание выпуска", "Зачем смотреть?"],
      ["context", "", "Контекст", "Исходная ситуация и план", "Что нужно знать зрителю?"],
      ["part", "", "Основная часть", "Процесс, этапы и детали", "Ключевые объяснения"],
      ["proof", "", "Результат", "Покажите итог и ограничения", "Чем подтверждается вывод?"],
      ["finish", "", "Завершение", "Короткое резюме", "Следующее действие"],
    ],
  },
});

const G4_SMM_SHORT_VIDEO_FORMAT = "g4-smm-format-v298-1";
const G4_SMM_COMPANY_SHORT_VIDEO_ROWS = [
  ["Покажите объект внимания в первом кадре", "Короткий хук для зрителя"],
  ["Покажите, какую пользу зритель получит", "Что зритель узнает или увидит"],
  ["Покажите последовательность действий и важные детали", "Короткие пояснения к действиям"],
  ["Покажите итог или видимое подтверждение", "Что видно в результате"],
  ["Покажите финальный кадр с местом для текста", "Одно следующее действие"],
];

function g4SmmScenarioDraftV548(idea, formatId) {
  if (!idea.scenarioByFormatV548 || typeof idea.scenarioByFormatV548 !== "object" ||
    Array.isArray(idea.scenarioByFormatV548)) idea.scenarioByFormatV548 = {};
  const drafts = idea.scenarioByFormatV548;
  if (!drafts[formatId] || typeof drafts[formatId] !== "object" || Array.isArray(drafts[formatId]))
    drafts[formatId] = { rows: {}, extraRows: [] };
  if (!drafts[formatId].rows || typeof drafts[formatId].rows !== "object") drafts[formatId].rows = {};
  if (!Array.isArray(drafts[formatId].extraRows)) drafts[formatId].extraRows = [];
  return drafts[formatId];
}

function g4SmmScenarioConfigV548(format, companyPlan = false) {
  if (companyPlan && format.id === G4_SMM_SHORT_VIDEO_FORMAT) {
    const config = G4_SMM_SCENARIOS_V548[format.id];
    return { ...config, visual: "Кадр на экране", support: "Текст на экране", textField: "screenText",
      rows: config.rows.map(([id, marker, label], index) => [id, marker, label, ...G4_SMM_COMPANY_SHORT_VIDEO_ROWS[index]]) };
  }
  return G4_SMM_SCENARIOS_V548[format.id] || {
    title: `План: ${format.format || "Свой формат"}`, marker: "Блок", visual: "Что показать или рассказать", support: "Ключевой смысл", add: "Добавить блок",
    rows: [["start", "1", "Начало", "Как начнётся материал?", "Зачем смотреть дальше?"], ["main", "2", "Основная часть", "Главная мысль и детали", "Чем подтвердить?"], ["finish", "3", "Финал", "Как завершить?", "Следующее действие"]],
  };
}

function g4SmmScenarioSetFieldV548(idea, format, rowId, field, value, extra) {
  if (!idea || !format || idea.primaryTaskFormatId !== format.id ||
    !["marker", "label", "visual", "support", "screenText"].includes(field)) return false;
  const draft = g4SmmScenarioDraftV548(idea, format.id);
  let row;
  if (extra) row = draft.extraRows.find((item) => item?.id === rowId);
  else if (field !== "label" && g4SmmScenarioConfigV548(format).rows.some(([id]) => id === rowId))
    row = draft.rows[rowId] ||= {};
  if (!row) return false;
  row[field] = String(value);
  return true;
}

function g4SmmScenarioAddRowV548(idea, format) {
  if (!idea || !format || idea.primaryTaskFormatId !== format.id) return false;
  g4SmmScenarioDraftV548(idea, format.id).extraRows.push({
    id: makeId("g4-smm-scenario-row"), marker: "", label: "", visual: "", support: "",
  });
  return true;
}

function g4SmmScenarioRemoveRowV548(idea, format, rowId) {
  if (!idea || !format || idea.primaryTaskFormatId !== format.id) return false;
  const rows = g4SmmScenarioDraftV548(idea, format.id).extraRows;
  const index = rows.findIndex((row) => row?.id === rowId);
  if (index < 0) return false;
  rows.splice(index, 1);
  return true;
}

function g4SmmScenarioHtmlV548(idea, strategy, locked, companyContent = null) {
  const format = (strategy?.formats || []).find((row) => row.id === idea.primaryTaskFormatId);
  if (!format) return '<p class="g4-smm-scenario-empty-v548">Выберите формат в «Переваривании» — здесь появится подходящий сценарий.</p>';
  const config = g4SmmScenarioConfigV548(format, Boolean(companyContent));
  const textField = config.textField || "support";
  const draft = idea.scenarioByFormatV548?.[format.id] || {};
  const savedRows = draft.rows && typeof draft.rows === "object" ? draft.rows : {};
  const extras = Array.isArray(draft.extraRows) ? draft.extraRows.filter((row) => row && typeof row === "object" && guruV185Text(row.id)) : [];
  const disabled = locked ? "disabled" : "";
  const attributes = (rowId, field, extra = false) => `data-g4-smm-scenario-field-v548="${field}" data-g4-smm-scenario-idea-v548="${escapeAttr(idea.id)}" data-g4-smm-scenario-format-v548="${escapeAttr(format.id)}" data-g4-smm-scenario-row-v548="${escapeAttr(rowId)}" ${extra ? 'data-g4-smm-scenario-extra-v548="true"' : ""}`;
  const rowHtml = (rowId, defaults, saved, extra = false) => {
    const [marker, label, visual, support] = defaults;
    const current = saved && typeof saved === "object" ? saved : {};
    return `<tr data-g4-smm-scenario-item-v548="${escapeAttr(rowId)}">
      <td data-label="${escapeAttr(config.marker)}"><input type="text" value="${escapeAttr(current.marker ?? marker)}" placeholder="${escapeAttr(config.marker)}" aria-label="${escapeAttr(config.marker)}: ${escapeAttr(current.label ?? label)}" ${attributes(rowId, "marker", extra)} ${disabled}></td>
      <th scope="row" data-label="Часть и назначение">${extra ? `<input type="text" value="${escapeAttr(current.label ?? label)}" placeholder="Название блока" aria-label="Название блока" ${attributes(rowId, "label", true)} ${disabled}>` : escapeHtml(label)}</th>
      <td data-label="${escapeAttr(config.visual)}"><textarea rows="2" placeholder="${escapeAttr(visual)}" aria-label="${escapeAttr(config.visual)}: ${escapeAttr(current.label ?? label)}" ${attributes(rowId, "visual", extra)} ${disabled}>${escapeHtml(current.visual || "")}</textarea></td>
      <td data-label="${escapeAttr(config.support)}"><textarea rows="2" placeholder="${escapeAttr(support)}" aria-label="${escapeAttr(config.support)}: ${escapeAttr(current.label ?? label)}" ${attributes(rowId, textField, extra)} ${disabled}>${escapeHtml(current[textField] || "")}</textarea>${extra && !locked ? `<button type="button" class="g4-smm-scenario-remove-v548" data-g4-smm-scenario-remove-v548="${escapeAttr(rowId)}" data-g4-smm-scenario-idea-v548="${escapeAttr(idea.id)}" data-g4-smm-scenario-format-v548="${escapeAttr(format.id)}" aria-label="Удалить блок">Удалить</button>` : ""}</td>
    </tr>`;
  };
  return `<section class="g4-smm-scenario-v548" data-g4-smm-scenario-v548="${escapeAttr(format.id)}">
    <div class="g4-smm-scenario-head-v548"><div><strong>${escapeHtml(config.title)}</strong><small>Редактируемый план · добавляйте нужные блоки</small></div>${config.source ? `<a href="${escapeAttr(config.source)}" target="_blank" rel="noopener noreferrer">Источник ↗</a>` : ""}</div>
    <div class="g4-smm-scenario-table-wrap-v548"><table><thead><tr><th>${escapeHtml(config.marker)}</th><th>Часть и назначение</th><th>${escapeHtml(config.visual)}</th><th>${escapeHtml(config.support)}</th></tr></thead><tbody>${config.rows.map(([id, ...defaults]) => rowHtml(id, defaults, savedRows[id])).join("")}${extras.map((row) => rowHtml(row.id, ["", "Новый блок", "Опишите содержание", config.textField ? "Текст для зрителя" : "Укажите смысл"], row, true)).join("")}</tbody></table></div>
    ${locked ? "" : `<button type="button" class="small-btn g4-smm-scenario-add-v548" data-g4-smm-scenario-add-v548="${escapeAttr(format.id)}" data-g4-smm-scenario-idea-v548="${escapeAttr(idea.id)}">+ ${escapeHtml(config.add)}</button>`}
    ${config.textField && !locked ? g4SmmCompanyScenarioActionHtml(idea, companyContent, strategy) : ""}
  </section>`;
}

function g4SmmIdeaReadinessHtml(idea) {
  const readiness = g4SmmIdeaReadinessV529(idea);
  return `<div class="g4-smm-readiness-v529"><strong>Готово ${readiness.ready} из ${readiness.total} площадок</strong>${readiness.items.map(({ row, ready, reason }) =>
    `<span class="${ready ? "is-ready" : "is-pending"}">${escapeHtml(row.display_name)} · ${ready ? "готово" : escapeHtml(reason)}</span>`).join("")}</div>`;
}

function g4SmmCompanyWorkflowPlatformNames(idea) {
  const saved = idea.messageCombinationV1?.platforms;
  if (Array.isArray(saved) && saved.length) return saved;
  const platforms = g4SmmIdeaPlatformsV529(idea);
  return idea.primaryTaskFormatId === G4_COMPANY_PROMOTION_ARTICLE ? [...platforms, "Блог / Tilda Потоки"] : platforms;
}

function g4SmmCompanyWorkflowPlatformId(name) {
  return /tilda/iu.test(name) ? "tilda" : g4SmmPlatformIdV529(name);
}

function g4SmmCompanyWorkflowPreview(idea, strategy, publication) {
  const format = strategy.formats.find(row => row.id === idea.primaryTaskFormatId);
  const topic = strategy.topics.find(row => row.id === idea.topicId);
  const platforms = g4SmmCompanyWorkflowPlatformNames(idea);
  if (!format || !platforms.length)
    return '<p class="g4-smm-empty-v299">Для этой идеи нет сохранённых площадок для предпросмотра.</p>';
  const caption = guruV185Text(publication?.publicationPackage?.caption);
  const body = guruV185Text(publication?.content);
  const baseText = guruV185Text(idea.base?.text);
  const edited = [caption, body].find(value => value && value !== baseText);
  const text = publication?.status === "published" ? caption || body : edited;
  const title = guruV185Text(publication?.title) || guruV185Text(idea.base?.title) ||
    guruV185Text(idea.name) || g4SmmIdeaTitleExcerpt(idea.insight);
  return `<div class="g4-smm-company-previews">${platforms.map(label => {
    const id = g4SmmCompanyWorkflowPlatformId(label);
    const profile = g4SmmPairProfileV529(format.id, id);
    const draft = g4SmmIdeaEffectiveContentV529(idea, id);
    const value = { ...draft, text: text || draft.text };
    const previewIdea = { ...idea, base: { ...idea.base, title } };
    const preview = profile ? g4ProductSmmNativePreviewV532(profile, value, null, format, topic, previewIdea) :
      `<div class="g4-smm-company-publication-preview"><strong>${escapeHtml(title)}</strong><p>${escapeHtml(value.text || "Текст пока не подготовлен.")}</p></div>`;
    return `<article class="g4-smm-pair-card-v529" data-g4-smm-company-preview-platform="${escapeAttr(id)}">
      <header><strong>${escapeHtml(label)}</strong><span>${escapeHtml(profile?.native_format || g4CompanyPromotionFormatLabel(format))}</span></header>
      ${preview}</article>`;
  }).join("")}</div>`;
}

const g4SmmCompanyRefinements = new Map();

function g4SmmCompanyRefinementKey(ideaId, projectId = activeProjectId) {
  return JSON.stringify([projectId, ideaId]);
}

function g4SmmCompanyRefinementAvailable(idea, content, strategy, locked, scenarioOnly = false) {
  if (locked || content.ideas.filter(row => row.id === idea.id).length !== 1 ||
      g4SmmCompanyIdeaDependentPublications(content, idea).some(row => row.status === "published")) return false;
  if ((state.gate1BlogV304?.articles || []).some(article => article.sourceIdeaId === idea.id &&
      g4CompanyPromotionBlogPublished({ kind: "planned", id: article.id, data: article }))) return false;
  const combination = g4SmmCompanyDraftSource(idea, strategy, scenarioOnly);
  return combination && combination.formatId === idea.primaryTaskFormatId && combination.topicId === idea.topicId &&
    g4SmmCompanyWorkflowPlatformNames(idea).length > 0;
}

function g4SmmCompanyScenarioFeedback(available, request) {
  if (request?.scenarioOnly) return g4SmmCompanyIdeaFeedbackHtml(request, "Готовится сценарий…");
  return available ? "" : "Для генерации нужны замысел, тема, итоговое сообщение и площадки идеи. Опубликованные материалы защищены от перезаписи.";
}

function g4SmmCompanyScenarioActionHtml(idea, content, strategy) {
  if (g4PlanProductIdV1) return "";
  const available = g4SmmCompanyRefinementAvailable(idea, content, strategy, false, true);
  const request = g4SmmCompanyRefinements.get(g4SmmCompanyRefinementKey(idea.id));
  return `<div class="g4-smm-company-refinement g4-smm-scenario-add-v548">
    <button type="button" class="small-btn" data-g4-smm-company-scenario="${escapeAttr(idea.id)}"${available && !request?.busy ? "" : " disabled"}>Сформировать сценарий с ИИ</button>
    <span class="g4-smm-company-idea-feedback" data-g4-smm-company-scenario-feedback>${g4SmmCompanyScenarioFeedback(available, request)}</span>
  </div>`;
}

function g4SmmCompanyRefinementHtml(idea, content, strategy, locked) {
  if (g4PlanProductIdV1) return "";
  const request = g4SmmCompanyRefinements.get(g4SmmCompanyRefinementKey(idea.id));
  const enabled = g4SmmCompanyRefinementAvailable(idea, content, strategy, locked) &&
    Boolean(guruV185Text(idea.digestionNotes)) && !request?.busy;
  return `<div class="g4-smm-company-refinement">
    <button type="button" class="small-btn" data-g4-smm-company-refine="${escapeAttr(idea.id)}" aria-label="Доработать идею с ИИ"${enabled ? "" : " disabled"}>ИИ</button>
    <span class="g4-smm-company-idea-feedback" data-g4-smm-company-refine-feedback>${g4SmmCompanyIdeaFeedbackHtml(request?.scenarioOnly ? null : request)}</span>
  </div>`;
}

function g4SmmIdeaHtmlV299(idea, index, content, strategy, companyPlan = false, priority, companySources) {
  if (companyPlan && idea.promotionRowId) return g4CompanyPromotionCardHtml(idea, index, content, strategy, priority);
  const product = companyPlan || idea.messageStageV1 ? null : g4SmmProductReadOnlyV299(idea.productId);
  const publication = g4SmmPublicationForIdeaV324(idea, content);
  const publicationIndex = publication
    ? Math.max(0, content.publications.findIndex((item) => item.id === publication.id))
    : -1;
  const workflowEditing = Boolean(publication) && (
    g4SmmIdeaEditingIdsV330.has(idea.id) ||
    g4SmmPublicationEditingIdsV328.has(publication.id)
  );
  const editing = !publication || workflowEditing;
  const locked = Boolean(publication) && !editing;
  const title = g4SmmIdeaNameV332(idea, index, product?.name);
  const collapseKey = `g4-smm-idea-workflow-${idea.id}`;
  const collapsed = typeof g1CollapsedSet === "function" && g1CollapsedSet().has(collapseKey);
  const combination = companyPlan ? g4SmmCompanyIdeaCombination(idea, strategy) : null;
  const notes = (verification = false) => `<label class="g1-field g4-smm-digestion-thoughts-v316">
    <span class="g4-smm-digestion-column-head-v527"><strong>Мысли / связи</strong><small>${verification ? "Замечания и предложения" : "Черновик наблюдений"}</small></span>
    <textarea class="g1-input g4-smm-digestion-notes-v315 ${guruV185Text(idea.digestionNotes) ? "is-filled" : "is-optional"}" rows="${verification ? 4 : 14}"
      data-g4-smm-idea-field-v299="digestionNotes" data-g4-smm-idea-id-v299="${escapeAttr(idea.id)}"
      placeholder="${verification ? "Что уточнить или изменить в публикации?" : "Фиксируйте наблюдения, ассоциации, конфликты, сильные детали, возможные повороты и идеи для каждого этапа дорожной карты."}"
      ${locked ? "disabled" : ""}>${escapeHtml(idea.digestionNotes)}</textarea></label>`;
  const ideaHtml = `<article class="g1-card g1-card-collapsible g4-smm-idea-v299 ${collapsed ? "is-collapsed" : ""} ${locked ? "is-locked" : "is-editing"}" data-g4-smm-idea-card-v299="${escapeAttr(idea.id)}"${companyPlan ? " data-g4-smm-company-idea-card" : ""}${companyPlan || idea.messageStageV1 ? ` data-ui-keeper-key="${escapeAttr(collapseKey)}"` : ""} data-g4-smm-idea-editing-v330="${editing ? "true" : "false"}">
    <div class="g1-card-header-static g1-card-collapse-header g4-smm-idea-collapse-head-v343" data-g1-collapse data-g1-collapse-key="${escapeAttr(collapseKey)}">
      <span class="g1-section-left"><span class="g4-smm-idea-title-line-v343"><span class="g1-card-title" data-g4-smm-idea-card-title-v332>${escapeHtml(title)}</span>${companyPlan
        ? '<button type="button" class="g4-smm-idea-collapse-mark-v343 g4-smm-idea-toggle" data-g4-smm-idea-toggle aria-label="Развернуть или свернуть идею"></button>'
        : '<span class="g4-smm-idea-collapse-mark-v343" aria-hidden="true"></span>'}</span><span class="g1-section-progress" data-g4-smm-idea-meta>${escapeHtml(g4SmmIdeaMetadata(idea, index, strategy, companyPlan || !product, combination))}</span>${combination ? `<span class="g4-smm-company-combination" data-g4-smm-company-combination><span class="g4-smm-company-used" aria-label="Идея сформирована">✓</span> <strong>${escapeHtml(combination.topic)}</strong> <span aria-hidden="true">→</span> ${escapeHtml(combination.message)}</span>` : ""}</span>
      ${publication || companyPlan ? `<span class="g4-smm-workflow-header-actions-v342">
        ${publication ? `<span class="status-pill status-${escapeAttr(g4SmmPublicationVisualV299(publication.status))}">${escapeHtml(g4SmmPublicationStatusLabelV299(publication.status))}</span><button type="button" class="small-btn" data-g4-smm-workflow-mode-v342="${workflowEditing ? "save" : "edit"}" data-g4-smm-idea-id-v299="${escapeAttr(idea.id)}" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}">${workflowEditing ? "Завершить редактирование" : "Редактировать"}</button>` : ""}
        ${companyPlan ? `<button type="button" class="small-btn" data-g4-smm-company-delete-idea="${escapeAttr(idea.id)}">Удалить идею</button>` : ""}
      </span>` : ""}
    </div>
    <div class="g1-card-body g1-card-collapse-body">
      <section class="g4-smm-idea-stage-v299" data-g4-smm-idea-stage-view-v299="collection">
        <div class="g4-smm-idea-stage-head-v299"><strong>1. Сбор материала</strong><small>${companyPlan ? "Исходные данные компании из GURU" : "Только live read-only: Gate 0–3"}</small></div>
        ${g3ProductJourneyStageExplanationHtmlV296("collection", "gate4-idea", G4_SMM_IDEA_STAGE_EXPLANATIONS_V311.collection)}
        ${g4SmmIdeaMaterialHtmlV299(companyPlan && idea.productId && !g4PlanProductIdV1 ? { ...idea, productId: "" } : idea, companySources)}
      </section>

      <section class="g4-smm-idea-stage-v299" data-g4-smm-idea-stage-view-v299="digestion">
        <div class="g4-smm-idea-stage-head-v299"><strong>2. Переваривание</strong><small>${companyPlan ? "Параметры и маршрут из контент-плана" : "Черновик связей и наблюдений — не финальный результат"}</small></div>
        ${g3ProductJourneyStageExplanationHtmlV296("digestion", "gate4-idea", G4_SMM_IDEA_STAGE_EXPLANATIONS_V311.digestion)}
        ${companyPlan ? "" : g4SmmIdeaSelectorsHtmlV527(idea, locked, strategy)}
        <div class="g4-smm-digestion-layout-v316${companyPlan ? " g4-smm-company-digestion" : ""}" data-g4-smm-digestion-layout-v316>
          ${g4SmmIdeaPrimaryTaskHtmlV315(idea, strategy, companyPlan)}
          ${g4SmmDigestionRoadmapHtmlV527(idea, strategy)}
          ${companyPlan ? "" : notes()}
        </div>
      </section>

      <section class="g4-smm-idea-stage-v299" data-g4-smm-idea-stage-view-v299="incubation">
        <div class="g4-smm-idea-stage-head-v299"><strong>3. Инкубация</strong><span class="status-pill status-not_required">Отложено</span></div>
        ${g3ProductJourneyStageExplanationHtmlV296("incubation", "gate4-idea", G4_SMM_IDEA_STAGE_EXPLANATIONS_V311.incubation)}
        <p class="g1-task">Идея может ждать без обязательных полей. Другие стадии остаются доступными.</p>
      </section>

      <section class="g4-smm-idea-stage-v299" data-g4-smm-idea-stage-view-v299="insight">
        <div class="g4-smm-idea-stage-head-v299"><strong>4. Озарение</strong><small>Суть идеи и сценарий выбранного формата</small></div>
        ${g3ProductJourneyStageExplanationHtmlV296("insight", "gate4-idea", G4_SMM_IDEA_STAGE_EXPLANATIONS_V311.insight)}
        <label class="g1-field"><span>Название идеи</span><small>Короткое имя исходной идеи; название публикации задаётся отдельно.</small><input class="g1-input ${guruV185Text(idea.name) ? "is-filled" : "is-empty"}" type="text" value="${escapeAttr(idea.name || "")}" data-g4-smm-idea-field-v299="name" data-g4-smm-idea-id-v299="${escapeAttr(idea.id)}" placeholder="${escapeAttr(g4SmmIdeaTitleExcerpt(idea.insight) || "Например: Коза из ткани")}" ${locked ? "disabled" : ""} /></label>
        <label class="g1-field"><span>Идея</span><textarea class="g1-input ${guruV185Text(idea.insight) ? "is-filled" : "is-empty"}" rows="2" data-g4-smm-idea-field-v299="insight" data-g4-smm-idea-id-v299="${escapeAttr(idea.id)}" placeholder="Суть будущей публикации" ${locked ? "disabled" : ""}>${escapeHtml(idea.insight)}</textarea></label>
        ${g4SmmScenarioHtmlV548(idea, strategy, locked, companyPlan ? content : null)}
      </section>

      <section class="g4-smm-idea-stage-v299" data-g4-smm-idea-stage-view-v299="verification">
        <div class="g4-smm-idea-stage-head-v299"><strong>5. Проверка и доработка</strong><small>Переход к рабочей карточке публикации без повторного ввода</small></div>
        ${g3ProductJourneyStageExplanationHtmlV296("verification", "gate4-idea", G4_SMM_IDEA_STAGE_EXPLANATIONS_V311.verification)}
        ${companyPlan ? `<div data-g4-smm-company-preview>${g4SmmCompanyWorkflowPreview(idea, strategy, publication)}</div>
          ${notes(true)}${g4SmmCompanyRefinementHtml(idea, content, strategy, locked)}` : ""}
        ${g4SmmIdeaReadinessHtml(idea)}
        ${publication
          ? `<div class="g4-smm-idea-saved-actions-v330"><span class="status-pill status-ready g4-smm-publication-saved-v329">Сохранено как публикация</span></div>`
          : `<button type="button" class="small-btn add-inline-btn" data-g4-smm-idea-convert-v299="${escapeAttr(idea.id)}">Создать публикацию</button>`}
        ${companyPlan && !idea.productId && idea.primaryTaskFormatId === G4_COMPANY_PROMOTION_ARTICLE && guruV185Text(idea.insight)
          ? `<button type="button" class="small-btn" data-g4-promotion-prepare-blog="${escapeAttr(idea.id)}">${g4CompanyPromotionBlogArticle(idea.id) ? "Открыть статью" : "Подготовить статью"}</button>` : ""}
      </section>
      ${publication ? g4SmmPublicationHtmlV299(publication, publicationIndex, content, strategy, { embedded: true, editing: workflowEditing, fixedRouting: companyPlan }) : ""}
    </div>
  </article>`;
  return `<div class="g4-smm-idea-workflow-v324" data-g4-smm-idea-workflow-v324="${escapeAttr(idea.id)}"${companyPlan ? g4CompanyPromotionVisibilityAttrs(idea.primaryTaskFormatId, priority) : ""}>${ideaHtml}${companyPlan ? g4CompanyPromotionIdeaToolHtml(idea) : ""}</div>`;
}

function g4SmmMetricFormatV299(value) {
  const number = Number(value);
  if (!Number.isFinite(number)) return "—";
  return new Intl.NumberFormat("ru-RU", { maximumFractionDigits: 1 }).format(number);
}

function g4SmmMetricVerdictHtmlV299(publication, metricKey, content) {
  const verdict = g4SmmMetricVerdictV299(publication, metricKey, content);
  const detail = Number.isFinite(verdict.ratio)
    ? `${Math.round(verdict.ratio)}% от среднего ${g4SmmMetricFormatV299(verdict.average)} · ${verdict.historyCount} публикации`
    : verdict.historyCount !== undefined
      ? `История этого формата: ${verdict.historyCount} из необходимых 3 публикаций`
      : "";
  return `<div class="g4-smm-verdict-v299 is-${escapeAttr(verdict.status)}" data-g4-smm-verdict-v299="${escapeAttr(metricKey)}" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}"><strong>${escapeHtml(verdict.label)}</strong>${detail ? `<small>${escapeHtml(detail)}</small>` : ""}</div>`;
}

function g4SmmPublicationPlatformsV299(publication, strategy) {
  const format = (strategy?.formats || []).find((row) => row.id === publication?.formatId);
  const options = new Map();
  (publication?.platforms || []).forEach((value) => options.set(g4SmmPlatformIdV529(value), value));
  (format ? g4SmmFormatPlatformsV299(format) : []).forEach((value) => {
    const id = g4SmmPlatformIdV529(value);
    if (!options.has(id)) options.set(id, value);
  });
  return [...options.values()].sort((left, right) => left.localeCompare(right, "ru"));
}

function g4SmmPublicationVideoKindV325(publication, strategy) {
  const format = g4SmmPublicationFormatV299(publication, strategy);
  const id = guruV185Text(format?.id || publication?.formatId);
  const label = guruV185Text(format?.format || publication?.formatLabel).toLocaleLowerCase("ru-RU");
  if (id === "g4-smm-format-v298-1" || label === "короткое вертикальное видео") return "short";
  if (id === "g4-smm-format-v298-6" || label === "длинное видео") return "long";
  return "";
}

function g4SmmTextLengthV344(value) {
  return Array.from(String(value || "").trim()).length;
}

function g4SmmWordCountV344(value) {
  return String(value || "").trim().split(/\s+/).filter(Boolean).length;
}

function g4SmmHashtagCountV344(value) {
  return (String(value || "").match(/#[\p{L}\p{N}_-]+/gu) || []).length;
}

function g4SmmPackageMetricV344(key, value) {
  const present = Boolean(guruV185Text(value));
  const length = g4SmmTextLengthV344(value);
  if (key === "caption") return {
    state: !present ? "empty" : length >= 150 && length <= 350 ? "ready" : "problem",
    label: `${length} · норма 150–350`,
  };
  if (key === "firstLine") return {
    state: !present ? "empty" : length <= 100 ? "ready" : "problem",
    label: `${length} / 100`,
  };
  if (key === "hashtags") {
    const count = g4SmmHashtagCountV344(value);
    return {
      state: !present ? "empty" : count <= 3 ? "ready" : "problem",
      label: `${count} / 3`,
    };
  }
  if (key === "cover") {
    const count = g4SmmWordCountV344(value);
    return {
      state: !present ? "empty" : count >= 3 && count <= 6 ? "ready" : "problem",
      label: `${count} слов · норма 3–6`,
    };
  }
  if (key === "shortsTitle") return {
    state: !present ? "empty" : length >= 40 && length <= 70 ? "ready" : "problem",
    label: `${length} · норма 40–70`,
  };
  if (key === "link") return {
    state: present ? "ready" : "empty",
    label: present ? "1 маршрут задан" : "Маршрут не задан",
  };
  return { state: present ? "ready" : "empty", label: "" };
}

function g4SmmPackageCounterHtmlV344(key, value) {
  const metric = g4SmmPackageMetricV344(key, value);
  return `<span class="g4-smm-package-counter-v344 is-${escapeAttr(metric.state)}-v344" data-g4-smm-package-counter-v344="${escapeAttr(key)}">${escapeHtml(metric.label)}</span>`;
}

function g4SmmStoryboardPhaseHtmlV344(publication, phase, index, videoKind) {
  const brief = publication.creativeBrief || {};
  const value = String(brief[phase.field] || "");
  const done = Boolean(brief.checks?.[phase.key]);
  const time = videoKind === "short" ? phase.shortTime : phase.longTime;
  return `<article class="g4-smm-shot-v344 ${done ? "is-done-v344" : ""}" data-g4-smm-shot-v344="${escapeAttr(phase.key)}" data-g4-smm-brief-order-v334="${escapeAttr(phase.field)}">
    <header class="g4-smm-shot-head-v344"><span>${String(index + 1).padStart(2, "0")}</span><div><strong>${escapeHtml(phase.label)}</strong><small>${escapeHtml(time)}</small></div></header>
    <dl class="g4-smm-shot-purpose-v344">
      <div><dt>Назначение</dt><dd>${escapeHtml(phase.purpose)}</dd></div>
      <div><dt>Почему</dt><dd>${escapeHtml(phase.reason)}</dd></div>
      <div><dt>Что происходит</dt><dd>${escapeHtml(phase.action)}</dd></div>
    </dl>
    <label class="g4-smm-shot-input-v344"><span>Что будет в кадре</span><textarea class="g1-input ${guruV185Text(value) ? "is-filled" : "is-optional"}" rows="4" data-g4-smm-brief-field-v325="${escapeAttr(phase.field)}" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}" placeholder="Опишите кадр, текст или действие">${escapeHtml(value)}</textarea></label>
    <label class="v23-check g4-smm-shot-check-v344"><input type="checkbox" data-g4-smm-brief-check-v344="${escapeAttr(phase.key)}" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}" ${done ? "checked" : ""} /><span>Этап готов</span></label>
  </article>`;
}

function g4SmmPackageFieldHtmlV344(publication, field) {
  const value = String(publication.publicationPackage?.[field.key] || "");
  const control = field.type === "textarea"
    ? `<textarea class="g1-input ${guruV185Text(value) ? "is-filled" : "is-optional"}" rows="${field.rows || 3}" data-g4-smm-package-field-v344="${escapeAttr(field.key)}" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}" placeholder="${escapeAttr(field.placeholder || "Введите текст")}">${escapeHtml(value)}</textarea>`
    : `<input class="g1-input ${guruV185Text(value) ? "is-filled" : "is-optional"}" type="text" value="${escapeAttr(value)}" data-g4-smm-package-field-v344="${escapeAttr(field.key)}" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}" placeholder="${escapeAttr(field.placeholder || "Введите текст")}" />`;
  return `<label class="g4-smm-package-field-v344" data-g4-smm-package-order-v344="${escapeAttr(field.key)}">
    <span class="g4-smm-package-field-head-v344"><strong>${escapeHtml(field.label)}</strong><em>${escapeHtml(field.norm)}</em></span>
    <small>${escapeHtml(field.task)}</small>
    ${control}
    ${g4SmmPackageCounterHtmlV344(field.key, value)}
  </label>`;
}

function g4SmmPublicationPreviewHtmlV344(publication, videoKind) {
  const brief = publication.creativeBrief || {};
  const packageData = publication.publicationPackage || {};
  const product = g4SmmProductReadOnlyV299(publication.productId);
  return `<aside class="g4-smm-post-preview-v344" data-g4-smm-post-preview-v344="${escapeAttr(publication.id)}">
    <header><div><strong>Предпросмотр</strong><small>Примерная композиция публикации</small></div><span>9:16</span></header>
    <div class="g4-smm-reel-frame-v344">
      <span class="g4-smm-reel-format-v344">REEL / SHORT</span>
      <strong data-g4-smm-preview-slot-v344="cover">${escapeHtml(guruV185Text(packageData.cover) || "Текст на обложке")}</strong>
      <p data-g4-smm-preview-slot-v344="hook">${escapeHtml(guruV185Text(brief.hook) || "Первый кадр и хук")}</p>
      <small><span>▶</span> <span data-g4-smm-preview-slot-v344="durationSeconds">${escapeHtml(guruV185Text(brief.durationSeconds) ? `${brief.durationSeconds} сек` : videoKind === "short" ? "20–45 сек" : "Без лимита")}</span></small>
    </div>
    <div class="g4-smm-post-copy-v344">
      <strong>${escapeHtml(product?.name || "Название профиля")}</strong>
      <b data-g4-smm-preview-slot-v344="firstLine">${escapeHtml(guruV185Text(packageData.firstLine) || "Первая строка дополнит хук")}</b>
      <p data-g4-smm-preview-slot-v344="caption">${escapeHtml(guruV185Text(packageData.caption) || "Подпись даст контекст, объяснит смысл и направит к одному действию.")}</p>
      <span data-g4-smm-preview-slot-v344="hashtags">${escapeHtml(guruV185Text(packageData.hashtags) || "#тема #формат")}</span>
      <a data-g4-smm-preview-slot-v344="link">${escapeHtml(guruV185Text(publication.link) || "Ссылка / маршрут")}</a>
    </div>
    <div class="g4-smm-shorts-title-v344"><span>Shorts</span><strong data-g4-smm-preview-slot-v344="shortsTitle">${escapeHtml(guruV185Text(packageData.shortsTitle) || "Поисковый заголовок для YouTube Shorts")}</strong></div>
  </aside>`;
}

function g4SmmPublicationCreativeBriefHtmlV325(publication, content, strategy) {
  const videoKind = g4SmmPublicationVideoKindV325(publication, strategy);
  if (!videoKind) return "";
  const brief = publication.creativeBrief || {};
  const doneCount = G4_SMM_STORYBOARD_PHASES_V344.filter((phase) => brief.checks?.[phase.key]).length;
  const durationHint = videoKind === "short"
    ? "Рабочий диапазон: 20–45 секунд"
    : "Без строгого лимита, ориентируйся на полноту раскрытия темы";
  const packageFields = G4_SMM_PUBLICATION_PACKAGE_FIELDS_V344.map((field) =>
    g4SmmPackageFieldHtmlV344(publication, field),
  );
  const linkMetric = g4SmmPackageCounterHtmlV344("link", publication.link);
  packageFields.splice(2, 0, `<label class="g4-smm-package-field-v344" data-g4-smm-package-order-v344="link" data-g4-smm-publication-order-v334="link">
    <span class="g4-smm-package-field-head-v344"><strong>Ссылка</strong><em>1 маршрут</em></span>
    <small>Только для заявки, товара или связанного материала</small>
    <input class="g1-input ${guruV185Text(publication.link) ? "is-filled" : "is-optional"}" type="url" value="${escapeAttr(publication.link || "")}" placeholder="https://…?utm_source=…" data-g4-smm-publication-field-v299="link" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}" />
    ${linkMetric}
  </label>`);
  return `<section class="g4-smm-creative-brief-v325 g4-smm-production-v344 g4-smm-publication-group-v335" data-g4-smm-creative-brief-v325="${escapeAttr(publication.id)}" data-g4-smm-production-v344="${escapeAttr(publication.id)}" data-g4-smm-video-kind-v325="${escapeAttr(videoKind)}">
    <header class="g4-smm-publication-group-head-v335"><strong>Производство ролика</strong><small>Раскадровка → готовая публикация</small></header>

    <section class="g4-smm-production-stage-v344" data-g4-smm-production-stage-v344="storyboard">
      <header class="g4-smm-production-stage-head-v344"><span>1</span><div><strong>Раскадровка ролика</strong><small>${videoKind === "short" ? "Чек-лист ролика, 20–45 секунд" : "Логика ролика без жёсткого лимита"}</small></div><em data-g4-smm-production-progress-v344>${doneCount}/5 готово</em></header>
      <label class="g4-smm-duration-v344"><span><strong>Хронометраж</strong><small>${escapeHtml(durationHint)}</small></span><span><input class="g1-input ${guruV185Text(brief.durationSeconds) ? "is-filled" : "is-optional"}" type="number" min="1" step="1" inputmode="numeric" value="${escapeAttr(brief.durationSeconds || "")}" data-g4-smm-brief-field-v325="durationSeconds" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}" /><b>сек</b></span></label>
      <div class="g4-smm-storyboard-scroll-v344"><div class="g4-smm-storyboard-track-v344">
        ${G4_SMM_STORYBOARD_PHASES_V344.map((phase, index) => g4SmmStoryboardPhaseHtmlV344(publication, phase, index, videoKind)).join("")}
      </div></div>
      <div class="g4-smm-publication-content-v335 g4-smm-final-script-v344">
        <label class="g1-field" data-g4-smm-publication-order-v334="content"><span>Финальный сценарий</span><small>Соберите пять этапов в цельный текст и монтажный план.</small><textarea class="g1-input ${guruV185Text(publication.content) ? "is-filled" : "is-empty"}" rows="7" data-g4-smm-publication-field-v299="content" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}" placeholder="Финальный текст, реплики, кадры и монтажные указания">${escapeHtml(publication.content)}</textarea></label>
      </div>
    </section>

    <section class="g4-smm-production-stage-v344" data-g4-smm-production-stage-v344="publication">
      <header class="g4-smm-production-stage-head-v344"><span>2</span><div><strong>Публикация глазами пользователя</strong><small>Первый кадр даёт охват, удержание ведёт дальше, подпись объясняет смысл и действие.</small></div></header>
      <div class="g4-smm-package-layout-v344">
        <div class="g4-smm-package-editor-v344">
          <div class="g4-smm-package-fields-v344">${packageFields.join("")}</div>
          <div class="g4-smm-caption-formula-v344"><strong>Формула подписи</strong><span>что произошло → почему это важно → что сделать дальше</span></div>
          <p class="g4-smm-package-note-v344">Ссылку ведите в профиль, товар или связанное видео. Для внешнего маршрута обязательны UTM-метки. Instagram допускает до 5 ссылок в профиле; заголовок YouTube Shorts ограничен 100 знаками. <a href="https://www.instagram.com/p/Cr0CCHtOhcn/" target="_blank" rel="noopener noreferrer">Instagram</a> · <a href="https://support.google.com/youtube/answer/10343433" target="_blank" rel="noopener noreferrer">YouTube</a></p>
        </div>
        ${g4SmmPublicationPreviewHtmlV344(publication, videoKind)}
      </div>
    </section>
  </section>`;
}

function g4SmmPublicationPackageRefreshV344(publicationId) {
  const { record: publication } = g4SmmContentRecordV299("publication", publicationId);
  const root = document.querySelector(`[data-g4-smm-production-v344="${CSS.escape(publicationId)}"]`);
  if (!publication || !root) return;
  const brief = publication.creativeBrief || {};
  const packageData = publication.publicationPackage || {};
  const values = { ...packageData, link: publication.link };
  Object.entries(values).forEach(([key, value]) => {
    const metric = g4SmmPackageMetricV344(key, value);
    const counter = root.querySelector(`[data-g4-smm-package-counter-v344="${CSS.escape(key)}"]`);
    if (!counter) return;
    counter.textContent = metric.label;
    counter.className = `g4-smm-package-counter-v344 is-${metric.state}-v344`;
  });
  G4_SMM_STORYBOARD_PHASES_V344.forEach((phase) => {
    root.querySelector(`[data-g4-smm-shot-v344="${CSS.escape(phase.key)}"]`)
      ?.classList.toggle("is-done-v344", Boolean(brief.checks?.[phase.key]));
  });
  const progress = root.querySelector("[data-g4-smm-production-progress-v344]");
  if (progress) progress.textContent = `${G4_SMM_STORYBOARD_PHASES_V344.filter((phase) => brief.checks?.[phase.key]).length}/5 готово`;
  const previewValues = {
    cover: guruV185Text(packageData.cover) || "Текст на обложке",
    hook: guruV185Text(brief.hook) || "Первый кадр и хук",
    durationSeconds: guruV185Text(brief.durationSeconds)
      ? `${brief.durationSeconds} сек`
      : root.dataset.g4SmmVideoKindV325 === "short" ? "20–45 сек" : "Без лимита",
    firstLine: guruV185Text(packageData.firstLine) || "Первая строка дополнит хук",
    caption: guruV185Text(packageData.caption) || "Подпись даст контекст, объяснит смысл и направит к одному действию.",
    hashtags: guruV185Text(packageData.hashtags) || "#тема #формат",
    link: guruV185Text(publication.link) || "Ссылка / маршрут",
    shortsTitle: guruV185Text(packageData.shortsTitle) || "Поисковый заголовок для YouTube Shorts",
  };
  Object.entries(previewValues).forEach(([key, value]) => {
    const slot = root.querySelector(`[data-g4-smm-preview-slot-v344="${CSS.escape(key)}"]`);
    if (slot) slot.textContent = value;
  });
}

function g4SmmPublicationHtmlV299(publication, index, content, strategy, options = {}) {
  const embedded = Boolean(options.embedded);
  const visual = g4SmmPublicationVisualV299(publication.status);
  const format = g4SmmPublicationFormatV299(publication, strategy);
  const topic = g4SmmPublicationTopicV299(publication, strategy);
  const title = g4SmmPublicationCardTitleV331(publication, index, strategy, content);
  const laconicTitle = guruV185Text(publication.title);
  const videoKind = g4SmmPublicationVideoKindV325(publication, strategy);
  const sourceIdea = (content?.ideas || []).find((idea) => idea.id === publication.sourceIdeaId) || null;
  const meaning = guruV185Text(sourceIdea?.insight);
  const platformOptions = g4SmmPublicationPlatformsV299(publication, strategy);
  const editing = typeof options.editing === "boolean"
    ? options.editing
    : g4SmmPublicationEditingIdsV328.has(publication.id);
  const showRoutingControls = !embedded || editing;
  const showFormatControls = showRoutingControls && !options.fixedRouting;
  const titleField = `<label class="g1-field" data-g4-smm-publication-order-v334="title"><span>Лаконичное название</span><small>Вводится вручную и не повторяет текст идеи, тему или формат.</small><input class="g1-input ${laconicTitle ? "is-filled" : "is-optional"}" type="text" value="${escapeAttr(publication.title || "")}" data-g4-smm-publication-field-v299="title" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}" placeholder="Например: Из ткани в символ года" /></label>`;
  const routingFields = showFormatControls ? `
    <label class="g1-field" data-g4-smm-publication-order-v334="topic"><span>Тема публикации</span><small>Конкретная тема для этого материала.</small><select class="g1-input ${publication.topicId ? "is-filled" : "is-empty"}" data-g4-smm-publication-field-v299="topicId" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}"><option value="">Выберите тему</option>${strategy.topics.map((row) => `<option value="${escapeAttr(row.id)}" ${row.id === publication.topicId ? "selected" : ""}>${escapeHtml(row.value)}</option>`).join("")}${publication.topicId && !topic ? `<option value="${escapeAttr(publication.topicId)}" selected>${escapeHtml(publication.topicLabel || "Удалённая из стратегии тема")}</option>` : ""}</select></label>
    <label class="g1-field" data-g4-smm-publication-order-v334="format"><span>Формат публикации</span><small>Рабочий формат конкретного материала.</small><select class="g1-input ${publication.formatId ? "is-filled" : "is-empty"}" data-g4-smm-publication-field-v299="formatId" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}"><option value="">Выберите формат</option>${strategy.formats.map((row) => `<option value="${escapeAttr(row.id)}" ${row.id === publication.formatId ? "selected" : ""}>${escapeHtml(row.format)}</option>`).join("")}${publication.formatId && !format ? `<option value="${escapeAttr(publication.formatId)}" selected>${escapeHtml(publication.formatLabel || "Удалённый из стратегии формат")}</option>` : ""}</select></label>` : "";
  const platformField = showFormatControls
    ? `<label class="g1-field g4-smm-platform-select-v299" data-g4-smm-publication-order-v334="platforms"><span>Площадки публикации</span><small>Из формата подставляются автоматически; выбор можно изменить.</small><span class="g4-smm-platform-chips-v335 ${publication.platforms.length ? "is-filled" : "is-empty"}">${platformOptions.map((value) => { const compatible = g4SmmMatrixRowsV529(publication.formatId).some((row) => row.platform_id === g4SmmPlatformIdV529(value)); const selected = publication.platforms.includes(value); return `<label title="${compatible ? "Подходит" : "Не поддерживается для формата · сохранено из прежних данных"}"><input type="checkbox" value="${escapeAttr(value)}" ${selected ? "checked" : ""} ${!compatible && !selected ? "disabled" : ""} data-g4-smm-platform-option-v335 data-g4-smm-publication-field-v299="platforms" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}" /><span>${escapeHtml(value)}</span></label>`; }).join("")}</span></label>`
    : "";
  const statusField = showRoutingControls
    ? `<label class="g1-field" data-g4-smm-publication-order-v334="status"><span>Статус</span><select class="g1-input is-filled" data-g4-smm-publication-field-v299="status" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}">${G4_SMM_PUBLICATION_STATUSES_V299.map(([key, label]) => `<option value="${escapeAttr(key)}" ${key === publication.status ? "selected" : ""}>${escapeHtml(label)}</option>`).join("")}</select></label>`
    : "";
  const descriptionField = `<label class="g1-field" data-g4-smm-publication-order-v334="description"><span>Описание</span><small>Краткое описание материала для невидео-формата.</small><textarea class="g1-input ${guruV185Text(publication.description) ? "is-filled" : "is-optional"}" rows="3" data-g4-smm-publication-field-v299="description" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}">${escapeHtml(publication.description)}</textarea></label>`;
  const linkField = `<label class="g1-field" data-g4-smm-publication-order-v334="link"><span>Ссылка</span><input class="g1-input ${publication.link ? "is-filled" : "is-optional"}" type="url" value="${escapeAttr(publication.link)}" placeholder="https://" data-g4-smm-publication-field-v299="link" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}" /></label>`;
  const conceptGroup = embedded
    ? (!videoKind ? `<section class="g4-smm-publication-group-v335"><header class="g4-smm-publication-group-head-v335"><strong>Описание</strong><small>Только для невидео-формата</small></header><div class="g4-smm-publication-concept-v335">${descriptionField}</div></section>` : "")
    : `<section class="g4-smm-publication-group-v335">
        <header class="g4-smm-publication-group-head-v335"><strong>Замысел</strong><small>Связь с исходной идеей</small></header>
        <div class="g4-smm-publication-concept-v335">
          <div class="g1-field g4-smm-publication-meaning-v334" data-g4-smm-publication-order-v334="meaning"><span>Смысл</span><small>Живьём из стадии 4 «Озарение» исходной Карточки идеи.</small><div class="g4-smm-brief-meaning-v325 ${meaning ? "is-filled" : "is-empty"}" data-g4-smm-brief-meaning-v325="${escapeAttr(publication.sourceIdeaId)}">${escapeHtml(meaning || (sourceIdea ? "Идея пока не сформулирована" : "Исходная Карточка идеи не найдена"))}</div></div>
          ${videoKind ? "" : descriptionField}
        </div>
      </section>`;
  const body = `<fieldset class="g1-card-body g4-smm-publication-lock-v328" ${editing ? "" : "disabled"}>
      <section class="g4-smm-publication-group-v335">
        <header class="g4-smm-publication-group-head-v335"><strong>Основное</strong><small>${embedded ? "Уникальные данные публикации" : "Название и место в контентной системе"}</small></header>
        <div class="g4-smm-publication-fields-v299">
          ${titleField}${routingFields}
        </div>
      </section>
      <section class="g4-smm-publication-group-v335">
        <header class="g4-smm-publication-group-head-v335"><strong>Размещение</strong><small>Где и когда выходит материал</small></header>
        <div class="g4-smm-publication-fields-v299">
          ${platformField}
          <label class="g1-field" data-g4-smm-publication-order-v334="date"><span>Дата</span><input class="g1-input ${publication.date ? "is-filled" : "is-optional"}" type="date" value="${escapeAttr(publication.date)}" data-g4-smm-publication-field-v299="date" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}" /></label>
          ${videoKind ? "" : linkField}
          ${statusField}
        </div>
      </section>
      ${conceptGroup}
      ${g4SmmPublicationCreativeBriefHtmlV325(publication, content, strategy)}
      ${videoKind ? "" : `<section class="g4-smm-publication-group-v335">
        <header class="g4-smm-publication-group-head-v335"><strong>Материал</strong><small>Финальный текст или сценарий</small></header>
        <div class="g1-fields-grid g4-smm-publication-content-v335">
        <label class="g1-field" data-g4-smm-publication-order-v334="content"><span>Содержимое</span><textarea class="g1-input ${guruV185Text(publication.content) ? "is-filled" : "is-empty"}" rows="7" data-g4-smm-publication-field-v299="content" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}" placeholder="Текст, сценарий или описание готового креатива">${escapeHtml(publication.content)}</textarea></label>
        </div>
      </section>`}
    </fieldset>`;
  if (embedded) {
    return `<section class="g4-smm-publication-v299 g4-smm-publication-embedded-v342 ${editing ? "is-editing" : "is-locked"}" data-g4-smm-publication-card-v299="${escapeAttr(publication.id)}" data-g4-smm-publication-editing-v328="${editing ? "true" : "false"}">
      <header class="g4-smm-publication-embedded-head-v342"><div><strong>Рабочая часть публикации</strong><small>Продолжение этой же карточки идеи · без повторного контекста</small></div></header>
      ${body}
    </section>`;
  }
  return `<article class="g1-card g4-smm-publication-v299 ${editing ? "is-editing" : "is-locked"}" data-g4-smm-publication-card-v299="${escapeAttr(publication.id)}" data-g4-smm-publication-editing-v328="${editing ? "true" : "false"}">
    <div class="g1-card-header-static">
      <span class="g1-section-left"><span class="g1-card-title" data-g4-smm-publication-card-title-v331>${escapeHtml(title)}</span><span class="g1-section-progress">${escapeHtml(g4SmmProductReadOnlyV299(publication.productId)?.name || "Бренд")}</span></span>
      <span class="g4-smm-publication-header-actions-v328"><span class="status-pill status-${escapeAttr(visual)}">${escapeHtml(g4SmmPublicationStatusLabelV299(publication.status))}</span><button type="button" class="small-btn" data-g4-smm-publication-mode-v328="${editing ? "save" : "edit"}" data-g4-smm-publication-id-v299="${escapeAttr(publication.id)}">${editing ? "Завершить редактирование" : "Редактировать"}</button></span>
    </div>
    ${body}
  </article>`;
}

function g4SmmCalendarIdeaHtmlV322(idea, strategy, content, inBank = false) {
  const format = (strategy?.formats || []).find((row) =>
    guruV185Text(row?.id) === guruV185Text(idea?.primaryTaskFormatId),
  );
  const product = idea?.messageStageV1 ? null : g4SmmProductReadOnlyV299(idea?.productId);
  return `<article class="g4-smm-calendar-idea-v322 ${inBank ? "is-in-bank-v339" : ""}" draggable="true" tabindex="0" data-g4-smm-calendar-idea-v322="${escapeAttr(idea.id)}" data-g4-smm-calendar-drag-v339="${escapeAttr(idea.id)}">
    <div><strong>${escapeHtml(g4SmmIdeaNameV332(idea, content.ideas.indexOf(idea)))}</strong><small>${escapeHtml([format?.task, format?.format, product?.name || "Бренд"].filter(Boolean).join(" · "))}</small></div>
    ${inBank
      ? '<span class="g4-smm-calendar-drag-hint-v339">Перетащите в день</span>'
      : `<button type="button" class="small-btn" data-g4-smm-calendar-unschedule-v322="${escapeAttr(idea.id)}" title="Вернуть идею в банк, не удаляя карточку">В банк</button>`}
  </article>`;
}

function g4SmmWeekCalendarHtmlV322(content, strategy, promotion = null) {
  const days = g4SmmCalendarDaysV322(content);
  const formulated = (promotion ? [] : content?.ideas || [])
    .filter((idea) => guruV185Text(idea?.insight))
    .slice()
    .sort((left, right) =>
      g4SmmIdeaNameV332(left, content.ideas.indexOf(left)).localeCompare(
        g4SmmIdeaNameV332(right, content.ideas.indexOf(right)),
        "ru",
      ),
    );
  const dateLabel = new Intl.DateTimeFormat("ru-RU", { day: "numeric", month: "long" });
  const unscheduled = promotion ? promotion.items.filter(item => g4CompanyPromotionInBank(item, promotion.period)) :
    formulated.filter(idea => !g4SmmDateValueV299(idea.scheduledDate));
  const filter = promotion ? g4CompanyPromotionCurrentFilter() : "";
  const dateOptions = promotion ? g4CompanyPromotionDateOptions(days, promotion.period) : null;
  const render = (item, inBank = false) => promotion
    ? g4CompanyPromotionCalendarCard(item, inBank, dateOptions, promotion.period, filter)
    : g4SmmCalendarIdeaHtmlV322(item, strategy, content, inBank);
  const visibleCount = items => promotion && filter ? items.filter(item => item.kind === filter).length : items.length;
  const bankCount = visibleCount(unscheduled);
  return `<section class="g4-smm-week-calendar-v322" data-g4-smm-week-calendar-v322 data-g4-smm-week-start-v322="${escapeAttr(days[0]?.value || "")}">
    <div class="g4-smm-week-calendar-head-v322">
      <div><h5>Недельный календарь идей</h5><p class="g1-task">${escapeHtml(g4SmmCalendarWeekLabelV322(content))} · понедельник–воскресенье</p></div>
      <div class="g4-smm-week-calendar-controls-v322">
        ${promotion ? g4CompanyPromotionWeekControl(content, promotion) : ""}
        <button type="button" class="small-btn" data-g4-smm-week-shift-v322="-7" aria-label="Предыдущая неделя">←</button>
        <button type="button" class="small-btn" data-g4-smm-week-today-v322>Текущая неделя</button>
        <button type="button" class="small-btn" data-g4-smm-week-shift-v322="7" aria-label="Следующая неделя">→</button>
      </div>
    </div>
    ${promotion ? `<div class="g4-promotion-filters" role="group" aria-label="Тип активности">${[["", "Все"], ...Object.entries(G4_COMPANY_PROMOTION_KINDS).filter(([key]) => key !== "support")].map(([key, label]) =>
      `<button type="button" class="small-btn" data-g4-promotion-filter="${key}" aria-pressed="${filter === key}">${label}</button>`).join("")}</div>` : ""}
    <div class="g4-smm-week-days-v322">
      <section class="g4-smm-week-day-v322 g4-smm-idea-bank-v339 ${unscheduled.length ? "has-ideas" : "is-empty"}" data-g4-smm-calendar-drop-v339="bank">
        <header><div><strong>Банк идей</strong><span>Ещё не размещены</span></div><small${promotion ? " data-g4-promotion-visible-count" : ""}>${promotion ? g4CompanyPromotionCountLabel(bankCount, true) : bankCount ? g4SmmIdeaCountLabelV322(bankCount) : "Банк пуст"}</small></header>
        <div class="g4-smm-calendar-ideas-v322">${unscheduled.map(item => render(item, true)).join("")}</div>
        ${promotion ? `<p class="g4-smm-calendar-empty-v339" data-g4-promotion-empty${bankCount ? " hidden" : ""}>Нет подходящих активностей</p>` :
          bankCount ? "" : '<p class="g4-smm-calendar-empty-v339">Новые сформулированные идеи появятся здесь.</p>'}
      </section>
      ${days.map((day) => {
        const scheduled = promotion ? promotion.items.filter(item => item.date === day.value && !g4CompanyPromotionInBank(item, promotion.period)) :
          formulated.filter(idea => idea.scheduledDate === day.value);
        const count = visibleCount(scheduled);
        return `<section class="g4-smm-week-day-v322 ${scheduled.length ? "has-ideas" : "is-empty"}" data-g4-smm-week-day-v322="${escapeAttr(day.value)}" data-g4-smm-calendar-drop-v339="${escapeAttr(day.value)}">
          <header><div><strong>${escapeHtml(day.label)}</strong><span>${escapeHtml(dateLabel.format(day.date))}</span></div><small${promotion ? " data-g4-promotion-visible-count" : ""}>${promotion ? g4CompanyPromotionCountLabel(count, false) : count ? g4SmmIdeaCountLabelV322(count) : "Нет идей"}</small></header>
          <div class="g4-smm-calendar-ideas-v322">${scheduled.map(item => render(item)).join("")}</div>
          ${promotion ? `<p class="g4-smm-calendar-empty-v339" data-g4-promotion-empty${count ? " hidden" : ""}>Нет подходящих активностей</p>` :
            count ? "" : '<p class="g4-smm-calendar-empty-v339">Перетащите идею сюда</p>'}
        </section>`;
      }).join("")}
    </div>
  </section>`;
}

function g4SmmSummaryTargetStatusV341(count, target) {
  const current = Math.max(0, Number(count) || 0);
  const goal = Math.max(0, Number(target) || 0);
  if (goal === 0 || current >= goal) {
    return {
      visual: "ready",
      label: current > goal ? `Сверх плана: ${current - goal}` : "Выполнено",
    };
  }
  return {
    visual: current / goal >= .5 ? "attention" : "problem",
    label: `Недобор: ${goal - current}`,
  };
}

function g4SmmSummaryTargetRowHtmlV341(label, count, target, scope) {
  const status = g4SmmSummaryTargetStatusV341(count, target);
  return `<div class="pv181-group-benchmark-item-v277 is-${status.visual}-v277 g4-smm-summary-target-v341" data-pv181-group-benchmark-v277="g4-smm-${escapeAttr(scope)}" data-g4-smm-summary-target-v341="${escapeAttr(scope)}">
    <span class="pv181-group-benchmark-dot-v277" aria-hidden="true"></span>
    <div><strong>${escapeHtml(label)}</strong><span class="g4-smm-summary-fraction-v341">${count}/${target}</span><span class="g4-smm-summary-status-v341">${escapeHtml(status.label)}</span></div>
  </div>`;
}

function g4SmmSummaryCompactStatusV346(planned, fact, target) {
  const goal = Math.max(0, Number(target) || 0);
  const plannedCount = Math.max(0, Number(planned) || 0);
  const factCount = Math.max(0, Number(fact) || 0);
  if (goal === 0 || factCount >= goal)
    return { visual: "ready", label: factCount > goal ? `Сверх плана: ${factCount - goal}` : "Выполнено" };
  if (plannedCount >= goal)
    return { visual: "attention", label: `Запланировано · факт ${factCount}/${goal}` };
  return {
    visual: plannedCount || factCount ? "attention" : "problem",
    label: `Недобор: ${Math.max(0, goal - Math.max(plannedCount, factCount))}`,
  };
}

function g4SmmActionSummaryHtmlV299(content, strategy, promotion = null, priority = promotion ? g4CompanyPromotionPriority(strategy) : null,
  progress = promotion ? g4CompanyPromotionProgress(content, strategy, promotion) : null) {
  const summary = g4SmmContentSummaryV299(content, strategy);
  const rows = promotion ? g4CompanyPromotionSummaryRows(content, strategy, promotion, priority) : [
    ["videos", "Видео", "g4-smm-format-v298-1"],
    ["carousels", "Карусели", "g4-smm-format-v298-3"],
    ["cases", "Кейсы", "g4-smm-format-v298-2"],
  ].map(([key, label, formatId]) => {
    const target = summary.week.targets[key];
    const planned = summary.plan.counts[key];
    const fact = summary.week.counts[key];
    const status = g4SmmSummaryCompactStatusV346(planned, fact, target);
    return `<tr class="g4-smm-summary-row-v346 is-${escapeAttr(status.visual)}-v346"
      data-g4-smm-summary-format-focus-v346="${escapeAttr(formatId)}">
      <td><span class="g4-smm-summary-dot-v346" aria-hidden="true"></span><strong>${escapeHtml(label)}</strong></td>
      <td>${target}</td>
      <td>${planned}</td>
      <td>${fact}</td>
      <td><span class="g4-smm-summary-status-v346">${escapeHtml(status.label)}</span></td>
    </tr>`;
  }).join("");
  const quarterTarget = Math.max(0, Number(summary.quarter.targetMin) || 0);
  const quarterPublished = Math.max(0, Number(summary.quarter.published) || 0);
  const quarterProgress = quarterTarget > 0
    ? Math.min(100, Math.round((quarterPublished / quarterTarget) * 100))
    : 100;
  const weekStart = g4SmmCalendarWeekStartV322(content);
  const quarterLabel = `Q${Math.floor(weekStart.getMonth() / 3) + 1} ${weekStart.getFullYear()}`;
  return `<section class="g4-smm-action-summary-v299 g4-smm-action-summary-compact-v346" data-g4-smm-action-summary-v299>
    <div class="g4-smm-idea-stage-head-v299">
      <strong>Что нужно сделать</strong>
      <small>${escapeHtml(promotion ? `${promotion.period.dateLabel} · ${G4_COMPANY_PROMOTION_PRIORITIES[priority.mode][0]}` : `${summary.plan.weekLabel} · план, идеи и фактические публикации`)}</small>
    </div>
    ${promotion ? g4CompanyPromotionProgressHtml(progress) + g4CompanyPromotionCoverageHtml(promotion, priority, progress) : ""}
    <div class="g4-smm-summary-table-wrap-v346">
      <table class="mini-table typed-table g4-smm-summary-table-v346">
        <thead><tr>${promotion ? "<th>Формат / активность</th><th>План</th><th>В банке</th><th>Запланировано</th><th>Факт</th><th>Период обучения / контроль</th>" : "<th>Формат</th><th>План</th><th>Идеи</th><th>Факт</th><th>Статус</th>"}</tr></thead>
        <tbody>${rows}</tbody>
      </table>
    </div>
    <div class="g4-smm-summary-meta-row-v346">
      <section class="g4-smm-quarter-compact-v346">
        <div>
          <strong>${escapeHtml(quarterLabel)} · Основные публикации</strong>
          <span>${quarterPublished}/${quarterTarget}</span>
          <small>Осталось: ${Math.max(0, quarterTarget - quarterPublished)}</small>
        </div>
        <div class="g4-smm-quarter-progress-v346" aria-label="Прогресс квартальной цели">
          <span style="width:${quarterProgress}%"></span>
        </div>
      </section>
      <div class="g4-smm-summary-bank-v346">
        <span>В банке: <strong>${promotion ? promotion.items.filter(item => g4CompanyPromotionInBank(item, promotion.period)).length : summary.plan.unscheduled}</strong></span>
        ${summary.plan.unclassified ? `<span>Без задачи: <strong>${summary.plan.unclassified}</strong></span>` : ""}
      </div>
    </div>
    <div class="g4-smm-summary-signals-v346">
      <details class="gate1-final-unmatched-v259" data-g4-smm-unused-pairs-v299>
        <summary>Форматы без использования <strong>${summary.unusedPairs.length}</strong> <span>›</span></summary>
        <div class="gate1-final-unmatched-list-v259">${summary.unusedPairs.map((pair) => `<span>${escapeHtml(pair.format)} → ${escapeHtml(pair.platform)}</span>`).join("") || "<span>Все предусмотренные пары использовались</span>"}</div>
      </details>
      <details class="gate1-final-unmatched-v259" data-g4-smm-stale-topics-v299>
        <summary>Темы без использования <strong>${summary.staleTopics.length}</strong> <span>›</span></summary>
        <div class="gate1-final-unmatched-list-v259">${summary.staleTopics.map((topic) => `<span>${escapeHtml(topic.value)}</span>`).join("") || "<span>Все темы использовались за последние три недели</span>"}</div>
      </details>
    </div>
  </section>`;
}

const G4_SMM_COMPANY_DIRECTION_BY_5A_V1 = Object.freeze({
  aware: "discover", appeal: "consider", ask: "consider", act: "consider", advocate: "return",
});

const G4_SMM_COMPANY_IDEA_UI = new Map();

function g4SmmCompanyIdeaUi(direction, projectId = activeProjectId) {
  const key = JSON.stringify(g4PlanProductIdV1 ? [projectId, direction, g4PlanProductIdV1] : [projectId, direction]);
  if (!G4_SMM_COMPANY_IDEA_UI.has(key)) G4_SMM_COMPANY_IDEA_UI.set(key, {});
  return G4_SMM_COMPANY_IDEA_UI.get(key);
}

function g4SmmCompanyIdeaFeedbackHtml(request, progress = "Готовится идея…") {
  if (request?.busy) return `<span role="status">${escapeHtml(progress)}</span>
    ${request.job ? `<button type="button" class="small-btn" data-gpt-request-cancel="${escapeAttr(request.job)}">Отменить</button>` : ""}`;
  return request?.error ? `<span role="alert">${escapeHtml(request.error)}</span>` : "";
}

function g4SmmCompanyIdeaCombination(idea, strategy) {
  const snapshot = idea.messageCombinationV1;
  const { formatId, topicId } = snapshot ?? { formatId: idea.primaryTaskFormatId, topicId: idea.topicId };
  const message = guruV185Text(idea.messageTextV1);
  if (!formatId || !topicId || !message || !G4_MESSAGE_STAGES.some(({ id }) => id === idea.messageStageV1))
    return null;
  const format = strategy.formats.find(row => row.id === formatId);
  if (!format || (!snapshot && G4_SMM_COMPANY_DIRECTION_BY_5A_V1[g4SmmFormatStageV303(format)] !== idea.messageStageV1))
    return null;
  const topic = g4SmmFormatTopicsV308(format, strategy).find(row => row.id === topicId);
  return topic ? { formatId, topicId, message, topic: topic.value } : null;
}

function g4SmmCompanyIdeaDirection(idea, strategy) {
  if (G4_MESSAGE_STAGES.some(({ id }) => idea.messageStageV1 === id)) return idea.messageStageV1;
  const format = strategy.formats.find(row => row.id === idea.primaryTaskFormatId);
  return G4_SMM_COMPANY_DIRECTION_BY_5A_V1[g4SmmFormatStageV303(format)];
}

function g4SmmCompanyFormatIdeas(ideas, formatId) {
  return ideas.filter(idea => idea.primaryTaskFormatId === formatId && guruV185Text(idea.insight));
}

function g4SmmIdeaMessageMatches(idea, text, selected) {
  return idea.messageRefV1 ? idea.messageRefV1 === selected?.messageRefV1 : guruV185Text(idea.messageTextV1) === text;
}

function g4SmmCompanyIdeaRow(direction, formatId, ideas, message, strategy) {
  const ui = g4SmmCompanyIdeaUi(direction);
  const topicId = ui.rows?.get(formatId);
  const used = new Set();
  let existing;
  const selected = g4SmmCompanyLiveMessage(direction);
  for (const idea of ideas) {
    if (idea.messageStageV1 !== direction) continue;
    const source = g4SmmCompanyIdeaCombination(idea, strategy);
    if (source?.formatId !== formatId) continue;
    used.add(source.topicId);
    if (!existing && source.topicId === topicId && g4SmmIdeaMessageMatches(idea, message, selected)) existing = idea;
  }
  const count = g4SmmCompanyFormatIdeas(ideas, formatId).length;
  return { direction, topicId, message, request: ui.request, used, existing, count,
    existingTitle: existing ? g4SmmIdeaNameV332(existing, ideas.indexOf(existing)) : "" };
}

function g4SmmCompanyIdeaAction(row, ready) {
  const open = Boolean(row.existing);
  const text = open ? "✓ Идея сформирована" : "Сформировать идею";
  const disabled = !row.topicId || !row.message || (!open && !ready) || Boolean(row.request?.busy);
  return { text, open, disabled };
}

function g4SmmCompanyIdeaControlsHtml(row, ready) {
  const { text, open, disabled } = g4SmmCompanyIdeaAction(row, ready);
  return `<td>
    <span class="g4-smm-company-message${row.message ? "" : " g4-message-muted"}" data-g4-smm-company-message>${escapeHtml(row.message || g4MessageStageStateV1(row.direction).label)}</span>
  </td><td>
    <button type="button" class="small-btn g4-smm-company-synth" data-g4-smm-company-idea-add
      ${open ? `data-g4-smm-company-existing aria-label="Открыть идею: ${escapeAttr(row.existingTitle)}"` : ""}${disabled ? " disabled" : ""}>${text}</button>
    <small class="g4-smm-company-existing-hint" data-g4-smm-company-existing-hint${open ? "" : " hidden"}>${escapeHtml(row.existingTitle)}</small>
  </td>`;
}

function g4SmmSyncCompanyIdeaAction(section, availableMessage) {
  const available = guruV185Text(availableMessage);
  const direction = section.dataset.g4SmmCompanyDirection;
  const ideas = state.gate4SmmContentV299?.ideas || [];
  const strategy = state.gate4SmmStrategyV298;
  for (const tr of section.querySelectorAll("[data-g4-smm-company-formats] [data-g4-smm-format-row-v298]")) {
    const row = g4SmmCompanyIdeaRow(direction, tr.dataset.g4SmmFormatRowV298, ideas, available, strategy);
    tr.querySelectorAll("[data-g4-smm-company-topic]").forEach(topic => {
      topic.setAttribute("aria-pressed", String(topic.dataset.g4SmmCompanyTopic === row.topicId));
      topic.querySelector(".g4-smm-company-used").hidden = !row.used.has(topic.dataset.g4SmmCompanyTopic);
      topic.disabled = Boolean(row.request?.busy);
    });
    tr.querySelector("[data-g4-smm-format-idea-count-v345]").textContent = row.count;
    const message = tr.querySelector("[data-g4-smm-company-message]");
    message.textContent = available || g4MessageStageStateV1(direction).label;
    message.classList.toggle("g4-message-muted", !available);
    const synth = tr.querySelector("[data-g4-smm-company-idea-add]");
    const { text, open, disabled } = g4SmmCompanyIdeaAction(row, tr.hasAttribute("data-g4-smm-company-context-ready"));
    synth.textContent = text;
    synth.toggleAttribute("data-g4-smm-company-existing", open);
    synth.disabled = disabled;
    if (open) synth.setAttribute("aria-label", `Открыть идею: ${row.existingTitle}`);
    else synth.removeAttribute("aria-label");
    const hint = tr.querySelector("[data-g4-smm-company-existing-hint]");
    hint.hidden = !open;
    hint.textContent = row.existingTitle;
  }
  g4CompanyPromotionSync(section, available);
  g4MessagePatchStageLinkV1(section.querySelector(":scope > [data-g4-smm-company-stage-link]"), direction, available);
  for (const action of section.querySelectorAll("[data-g4-smm-company-scenario]")) {
    const idea = ideas.find(row => row.id === action.dataset.g4SmmCompanyScenario);
    if (idea && !idea.messageCombinationV1 && !guruV185Text(idea.messageTextV1))
      g4SmmSyncCompanyRefinement(action.closest(G4_SMM_COMPANY_IDEA_CARD), idea, state.gate4SmmContentV299, strategy);
  }
  const { request } = g4SmmCompanyIdeaUi(direction);
  const feedback = section.querySelector("[data-g4-smm-company-idea-feedback]");
  if (request?.busy && request.job && feedback.querySelector("[data-gpt-request-cancel]")?.dataset.gptRequestCancel === request.job) return;
  feedback.innerHTML = g4SmmCompanyIdeaFeedbackHtml(request);
}

function g4SmmCompanyPeriodHtmlV1(strategy, rows, ideas, content, tableHtml, messages, priority, weeks) {
  const sources = ideas.length ? g4SmmCompanyWorkflowSources() : [];
  const directions = G4_MESSAGE_STAGES.map(({ id, title }) => {
    const message = guruV185Text(messages.find(line => line.stage === id)?.text);
    const formats = rows.filter(({ stage }) => G4_SMM_COMPANY_DIRECTION_BY_5A_V1[stage] === id);
    const extra = G4_COMPANY_PROMOTION_ROWS.filter(row => row.direction === id && !g4PromotionExcludedV1(row.id));
    const visible = [...formats.map(row => row.format.id), ...extra.map(row => row.id)].some(rowId => g4CompanyPromotionVisible(rowId, priority));
    let visibleCards = false;
    const cards = ideas.map((idea, index) => {
      if (g4PromotionExcludedV1(idea.promotionRowId) || g4SmmCompanyIdeaDirection(idea, strategy) !== id) return "";
      visibleCards ||= g4CompanyPromotionVisible(idea.promotionRowId || idea.primaryTaskFormatId, priority);
      return g4SmmIdeaHtmlV299(idea, index, content, strategy, true, priority, sources);
    }).join("");
    return `<section class="g4-smm-content-section-v299" data-g4-smm-company-direction="${id}"${visible ? "" : " hidden"}>
      <div class="g4-smm-content-section-head-v299"><h4>${escapeHtml(title)}</h4></div>
      ${tableHtml(formats, g4CompanyPromotionRowsHtml(id, content, message, priority, weeks))}
      <div class="g4-smm-idea-list-v299 g4-promotion-stage-ideas" role="group" aria-label="Сформированные идеи · ${escapeAttr(title)}">
        <h5>Сформированные идеи</h5>${cards}<p class="g4-message-muted" data-g4-smm-company-no-ideas${visibleCards ? " hidden" : ""}>Пока нет идей</p>
      </div>
      <a href="#g4-${g4PlanProductIdV1 ? "product" : "company"}-message-${id}" data-g4-smm-company-stage-link aria-label="Перейти к этапу «${escapeAttr(title)}»"${message ? " hidden" : ""}>Перейти к этапу ↗</a>
      <div class="g4-smm-company-idea-feedback" data-g4-smm-company-idea-feedback>${g4SmmCompanyIdeaFeedbackHtml(g4SmmCompanyIdeaUi(id).request)}</div>
    </section>`;
  }).join("");
  const unclassified = rows.filter(({ stage }) => !G4_SMM_COMPANY_DIRECTION_BY_5A_V1[stage]);
  return `${directions}${g4CompanyPromotionToolPoolHtml()}${unclassified.length ? `<div data-g4-promotion-unclassified${["all", "improve"].includes(priority.mode) ? "" : " hidden"}><h4>Форматы без направления</h4>${tableHtml(unclassified)}</div>` : ""}
    <div class="g4-promotion-scale" data-g4-promotion-scale${priority.mode === "scale" ? "" : " hidden"}>${priority.mode === "scale" ? g4CompanyPromotionScaleHtml() : ""}</div>`;
}

function g4SmmContentSystemHtmlV299(activeProduct = null) {
  const content = g4SmmContentEnsureV299();
  const strategy = g4SmmStrategyEnsureV298();
  if (!content || !strategy) return "";
  const ideaCards = content.ideas.map((idea, index) =>
    g4SmmIdeaHtmlV299(idea, index, content, strategy)).join("");
  return `<div class="g4-smm-content-system-v299" data-g4-smm-content-system-v299>
      <section class="g4-smm-content-section-v299" data-g4-smm-ideas-v299>
        <div class="g4-smm-content-section-head-v299"><div><h4>Карточки идей · метод Джеймса Уэбба Янга</h4><p class="g1-task">Пять стадий доступны одновременно и не блокируют друг друга.</p></div><span>${content.ideas.length}</span></div>
        <div class="g4-smm-new-idea-v299">
          <button type="button" class="small-btn add-inline-btn" data-g4-smm-idea-add-v299 ${activeProduct?.id ? "" : "disabled"}>+ Новая идея</button>
        </div>
        <div class="g4-smm-idea-list-v299">${ideaCards || '<div class="g1-empty">Идей пока нет. Создайте первую карточку.</div>'}</div>
      </section>
      ${g4SmmVisualizationHtml(content, strategy)}
  </div>`;
}

function g4SmmVisualizationHtml(content, strategy, companyPlan = false,
  promotion = companyPlan ? g4CompanyPromotionCalendar(content, strategy) : null, progress) {
  const linkedPublicationIds = new Set(
    content.ideas.map(idea => g4SmmPublicationForIdeaV324(idea, content)?.id).filter(Boolean),
  );
  const orphanPublications = content.publications.map((publication, index) =>
    linkedPublicationIds.has(publication.id) ? "" : g4SmmPublicationHtmlV299(publication, index, content, strategy)).join("");
  const uncategorized = companyPlan ? content.ideas.map((idea, index) =>
    g4SmmCompanyIdeaDirection(idea, strategy) && !g4PromotionExcludedV1(idea.promotionRowId) ? "" :
      g4SmmIdeaHtmlV299(idea, index, content, strategy, true)).join("") : "";
  return `<section class="g4-smm-content-section-v299" data-g4-smm-publications-v299${companyPlan ? " data-g4-smm-company-visualization" : ""}>
    <div class="g4-smm-content-section-head-v299">${companyPlan ? '<p class="g1-task">Календарь показывает запланированные активности всех приоритетов.</p>' :
      '<div><h4>Визуализация идей SMM-стратегии</h4><p class="g1-task">Банк сформулированных идей и недельный календарь с переносом drag-and-drop.</p></div>'}
      <span data-g4-smm-formulated-count>${g4SmmIdeaCountLabelV322(content.ideas.filter(idea => guruV185Text(idea?.insight)).length)}</span>
    </div>
    ${g4SmmActionSummaryHtmlV299(content, strategy, promotion, undefined, progress)}
    ${g4SmmWeekCalendarHtmlV322(content, strategy, promotion)}
    ${orphanPublications ? `<div class="g4-smm-publication-list-v299" data-g4-smm-orphan-publications-v324><strong>Публикации без исходной карточки идеи</strong>${orphanPublications}</div>` : ""}
    ${uncategorized ? `<div class="g4-smm-idea-list-v299">${uncategorized}</div>` : ""}
  </section>`;
}

function g4SmmContentSystemRefreshV310() {
  const current = g4PlanDomV1().querySelector("[data-g4-smm-content-system-v299]");
  if (current) current.outerHTML = g4SmmContentSystemHtmlV299(g4ProductPickSelected(state));
  const visualization = g4PlanDomV1().querySelector("[data-g4-smm-company-visualization]");
  if (visualization) {
    visualization.outerHTML = g4SmmVisualizationHtml(g4SmmContentEnsureV299(), g4SmmStrategyEnsureV298(), true);
    g4SmmRefreshPeriodProjectionV304({ refreshCards: true });
    window.GuruBlockTitles?.refresh(els.contentArea);
  }
}

function g4SmmPlanningRefreshV322() {
  const content = g4SmmContentEnsureV299();
  const strategy = g4SmmStrategyEnsureV298();
  if (!content || !strategy) return;
  const calendar = g4PlanDomV1().querySelector("[data-g4-smm-week-calendar-v322]");
  const promotion = calendar?.closest("[data-g4-smm-company-visualization]") ? g4CompanyPromotionCalendar(content, strategy) : null;
  if (calendar) calendar.outerHTML = g4SmmWeekCalendarHtmlV322(content, strategy, promotion);
  const summary = g4PlanDomV1().querySelector("[data-g4-smm-action-summary-v299]");
  if (summary) g4SmmReplaceActionSummaryV299(summary, content, strategy, promotion);
  if (promotion) g4CompanyPromotionRefreshCards(content, strategy);
  const count = g4PlanDomV1().querySelector("[data-g4-smm-formulated-count]");
  if (count) count.textContent = g4SmmIdeaCountLabelV322(content.ideas.filter((idea) => guruV185Text(idea?.insight)).length);
}

function g4SmmReplaceActionSummaryV299(summary, content, strategy, promotion, priority = promotion ? g4CompanyPromotionPriority(strategy) : null) {
  const open = new Set([...summary.querySelectorAll("details[open][data-ui-keeper-key]")].map(node => node.dataset.uiKeeperKey));
  const template = document.createElement("template");
  const progress = promotion ? g4CompanyPromotionProgress(content, strategy, promotion) : null;
  template.innerHTML = g4SmmActionSummaryHtmlV299(content, strategy, promotion, priority, progress);
  for (const node of template.content.querySelectorAll("details[data-ui-keeper-key]")) node.open = open.has(node.dataset.uiKeeperKey);
  summary.replaceWith(template.content);
  if (progress) g4CompanyPromotionRefreshProgress(progress);
}

function g4SmmCreateIdeaV299(productId = "", seed = {}) {
  const content = g4SmmContentEnsureV299();
  if (!content) return null;
  const idea = g4SmmNewIdeaV299(productId, seed, g4SmmStrategyEnsureV298());
  content.ideas.push(idea);
  g4SmmContentTouchV299(idea);
  return idea;
}

function g4SmmNewIdeaV299(productId, seed, strategy) {
  const now = new Date().toISOString();
  const sourceFormat = strategy?.formats?.find((row) => row.id === guruV185Text(seed?.primaryTaskFormatId));
  return {
    id: makeId("g4-smm-idea"),
    name: guruV185Text(seed.name),
    productId: guruV185Text(productId),
    stage: "collection",
    digestionNotes: "",
    primaryTaskFormatId: guruV185Text(seed?.primaryTaskFormatId),
    topicId: guruV185Text(seed?.topicId),
    insight: seed.insight || "",
    ...(seed.messageStageV1 ? { messageStageV1: seed.messageStageV1 } : {}),
    ...(typeof seed.messageTextV1 === "string" ? { messageTextV1: seed.messageTextV1 } : {}),
    ...(seed.messageRefV1 ? { messageRefV1: seed.messageRefV1 } : {}),
    ...(seed.messageCombinationV1 ? { messageCombinationV1: seed.messageCombinationV1 } : {}),
    ...(seed.promotionRowId ? { promotionRowId: seed.promotionRowId,
      ...(seed.promotionTopic ? { promotionTopic: seed.promotionTopic } : {}), promotionSourceIdeaId: "" } : {}),
    scenarioByFormatV548: {},
    selectedPlatformIds: sourceFormat ? g4SmmFormatPlatformsV299(sourceFormat).map(g4SmmPlatformIdV529) : [],
    legacyPlatforms: [],
    base: { title: "", text: "", media: null, cta: "", link: "" },
    baseEdited: [],
    platformOverrides: {},
    planningPeriodStart: g4SmmDateValueV299(seed?.planningPeriodStart)
      ? guruV185Text(seed.planningPeriodStart)
      : "",
    scheduledDate: g4SmmDateValueV299(seed?.scheduledDate) ? guruV185Text(seed.scheduledDate) : "",
    publicationId: "",
    createdAt: now,
    updatedAt: now,
  };
}

function g4SmmPublicationFromIdeaV299(idea, { company = false } = {}) {
  const content = g4SmmContentEnsureV299();
  if (!content || !idea) return null;
  const storedIdea = content.ideas.find((row) => row.id === idea.id) || idea;
  const existing = storedIdea.publicationId
    ? content.publications.find((publication) => publication.id === storedIdea.publicationId)
    : null;
  if (existing) return existing;
  const now = new Date().toISOString();
  const strategy = g4SmmStrategyEnsureV298();
  const sourceFormat = (strategy?.formats || []).find((row) =>
    guruV185Text(row?.id) === guruV185Text(storedIdea.primaryTaskFormatId),
  ) || null;
  const sourceTopic = sourceFormat
    ? g4SmmFormatTopicsV308(sourceFormat, strategy).find((topic) =>
      guruV185Text(topic?.id) === guruV185Text(storedIdea.topicId),
    ) || null
    : null;
  const publication = {
    id: makeId("g4-smm-publication"),
    sourceIdeaId: storedIdea.id,
    productId: storedIdea.productId,
    topicId: guruV185Text(sourceTopic?.id),
    topicLabel: guruV185Text(sourceTopic?.value),
    formatId: guruV185Text(sourceFormat?.id),
    formatLabel: guruV185Text(sourceFormat?.format),
    platforms: g4SmmIdeaPlatformsV529(storedIdea),
    platformIds: [...(storedIdea.selectedPlatformIds || [])],
    date: "",
    link: guruV185Text(storedIdea.base?.link),
    status: "not_started",
    title: guruV185Text(storedIdea.base?.title),
    description: company ? "" : storedIdea.digestionNotes,
    creativeBrief: {
      hook: "",
      promise: "",
      storyboard: "",
      proof: "",
      cta: guruV185Text(storedIdea.base?.cta),
      durationSeconds: "",
      checks: Object.fromEntries(G4_SMM_STORYBOARD_PHASES_V344.map((phase) => [phase.key, false])),
    },
    publicationPackage: Object.fromEntries(G4_SMM_PUBLICATION_PACKAGE_FIELDS_V344.map((field) =>
      [field.key, field.key === "caption" ? guruV185Text(storedIdea.base?.text) : ""])),
    content: guruV185Text(storedIdea.base?.text),
    results: Object.fromEntries(G4_SMM_RESULT_METRICS_V299.map(([key]) => [key, ""])),
    sourceContext: g4SmmCaptureIdeaContextV299(storedIdea),
    createdAt: now,
    updatedAt: now,
  };
  content.publications.push(publication);
  storedIdea.publicationId = publication.id;
  storedIdea.stage = "verification";
  storedIdea.updatedAt = now;
  g4SmmContentTouchV299(publication);
  return publication;
}

function g4SmmContentRecordV299(kind, id) {
  const content = g4SmmContentEnsureV299();
  if (!content) return { content: null, record: null };
  const rows = kind === "idea" ? content.ideas : content.publications;
  return {
    content,
    record: rows.find((row) => row.id === guruV185Text(id)) || null,
  };
}

function g4SmmIdeaCanEditV330(idea, content = g4SmmContentEnsureV299()) {
  if (!idea) return false;
  return !g4SmmPublicationForIdeaV324(idea, content) || g4SmmIdeaEditingIdsV330.has(idea.id);
}

function g4SmmRefreshPublicationVerdictsV299() {
  const content = g4SmmContentEnsureV299();
  if (!content) return;
  document.querySelectorAll("[data-g4-smm-verdict-v299]").forEach((node) => {
    const publication = content.publications.find(
      (row) => row.id === node.dataset.g4SmmPublicationIdV299,
    );
    const metricKey = node.dataset.g4SmmVerdictV299;
    if (!publication || !G4_SMM_RESULT_METRICS_V299.some(([key]) => key === metricKey)) return;
    node.outerHTML = g4SmmMetricVerdictHtmlV299(publication, metricKey, content);
  });
}

document.addEventListener("input", (event) => {
  const target = event.target;
  if (target?.matches?.("[data-g4-smm-period-count-v304]")) {
    const count = Number(target.value);
    if (!Number.isFinite(count) || count <= 0) return;
    const strategy = g4SmmStrategyEnsureV298();
    strategy.planningPeriod.count = Math.min(999, Math.round(count));
    const company = target.closest("[data-gate-scope=company]");
    if (company) g4CompanyPromotionAlignWeek(strategy);
    g4SmmRefreshPeriodProjectionV304();
    if (company) g4SmmPlanningRefreshV322();
    saveState();
    return;
  }
  const ideaField = target?.dataset?.g4SmmIdeaFieldV299;
  const ideaId = target?.dataset?.g4SmmIdeaIdV299;
  const scenarioField = target?.dataset?.g4SmmScenarioFieldV548;
  if (scenarioField) {
    const { content, record } = g4SmmContentRecordV299("idea", target.dataset.g4SmmScenarioIdeaV548);
    const format = g4SmmStrategyEnsureV298()?.formats.find((row) => row.id === target.dataset.g4SmmScenarioFormatV548);
    if (!g4SmmIdeaCanEditV330(record, content) || !g4SmmScenarioSetFieldV548(record,
      format, target.dataset.g4SmmScenarioRowV548, scenarioField, target.value,
      target.dataset.g4SmmScenarioExtraV548 === "true")) return;
    g4SmmContentTouchV299(record);
    if (typeof guruPersistStateFast === "function") guruPersistStateFast({ quiet: true, cloud: false });
    return;
  }
  if (ideaField && ideaId && ["name", "digestionNotes", "insight"].includes(ideaField)) {
    const { content, record } = g4SmmContentRecordV299("idea", ideaId);
    if (!record || !g4SmmIdeaCanEditV330(record, content)) return;
    const wasFormulated = ideaField === "insight" && Boolean(guruV185Text(record.insight));
    const ideaIndex = content.ideas.indexOf(record);
    const previousTitle = g4SmmIdeaNameV332(record, ideaIndex);
    record[ideaField] = target.value;
    const companyCard = target.closest(G4_SMM_COMPANY_IDEA_CARD);
    g4SmmContentTouchV299(record);
    /* Название, «Мысли / связи» и «Идея» — рабочий авторский ввод. Поля пишем
       локально на каждом input, чтобы hard reload не попадал в 450-мс окно
       общего debounce. Облачная отправка остаётся одна, от flashSaving. */
    if (ideaField === "name" || ideaField === "insight") {
      const title = g4SmmIdeaNameV332(record, ideaIndex);
      const ideaCardTitle = document.querySelector(
        `[data-g4-smm-idea-card-v299="${CSS.escape(ideaId)}"] [data-g4-smm-idea-card-title-v332]`,
      );
      if (ideaCardTitle)
        ideaCardTitle.textContent = title;
      if (ideaField === "name") g4SmmPlanningRefreshV322();
      if (title !== previousTitle && record.messageStageV1) {
        const section = g4PlanDomV1().querySelector(`[data-g4-smm-company-direction="${CSS.escape(record.messageStageV1)}"]`);
        if (section) g4SmmSyncCompanyIdeaAction(section, g4SmmCompanyLiveMessage(record.messageStageV1)?.text);
      }
    }
    if (ideaField === "insight") {
      document.querySelectorAll(`[data-g4-smm-brief-meaning-v325="${CSS.escape(ideaId)}"]`).forEach((node) => {
        node.textContent = guruV185Text(record.insight) || "Идея пока не сформулирована";
        node.classList.toggle("is-filled", Boolean(guruV185Text(record.insight)));
        node.classList.toggle("is-empty", !guruV185Text(record.insight));
      });
      g4SmmPlanningRefreshV322();
      if (wasFormulated !== Boolean(guruV185Text(record.insight))) {
        const projection = g4PlanDomV1().querySelector("[data-g4-smm-company-period]");
        const row = projection?.querySelector(`[data-g4-smm-format-row-v298="${CSS.escape(record.primaryTaskFormatId)}"]`);
        const section = row?.closest("[data-g4-smm-company-direction]");
        if (section) g4SmmSyncCompanyIdeaAction(section, g4SmmCompanyLiveMessage(section.dataset.g4SmmCompanyDirection)?.text);
      }
    }
    if (companyCard) {
      const strategy = state.gate4SmmStrategyV298;
      if (ideaField === "insight") {
        const dock = companyCard.parentElement.querySelector(":scope > [data-g4-promotion-idea-tool]");
        if (dock) {
          dock.hidden = !guruV185Text(record.insight);
          if (dock.hidden) g4CompanyPromotionParkTool(dock);
        }
      }
      if (ideaField !== "name") g4SmmSyncCompanyRefinement(companyCard, record, content, strategy);
      if (ideaField !== "digestionNotes") g4SmmRefreshCompanyWorkflowPreview(companyCard, record, content, strategy);
    }
    if (typeof guruPersistStateFast === "function")
      guruPersistStateFast({ quiet: true, cloud: false });
    return;
  }

  const publicationId = target?.dataset?.g4SmmPublicationIdV299;
  const briefField = target?.dataset?.g4SmmBriefFieldV325;
  if (publicationId && briefField && ["hook", "promise", "storyboard", "proof", "cta", "durationSeconds"].includes(briefField)) {
    const { record } = g4SmmContentRecordV299("publication", publicationId);
    if (!record) return;
    record.creativeBrief = record.creativeBrief && typeof record.creativeBrief === "object"
      ? record.creativeBrief
      : { hook: "", promise: "", storyboard: "", proof: "", cta: "", durationSeconds: "", checks: {} };
    record.creativeBrief[briefField] = target.value;
    g4SmmContentTouchV299(record);
    if (typeof guruPersistStateFast === "function")
      guruPersistStateFast({ quiet: true, cloud: false });
    g4SmmPublicationPackageRefreshV344(publicationId);
    return;
  }
  const packageField = target?.dataset?.g4SmmPackageFieldV344;
  if (publicationId && packageField && G4_SMM_PUBLICATION_PACKAGE_FIELDS_V344.some((field) => field.key === packageField)) {
    const { content, record } = g4SmmContentRecordV299("publication", publicationId);
    if (!record) return;
    record.publicationPackage = record.publicationPackage && typeof record.publicationPackage === "object"
      ? record.publicationPackage
      : {};
    record.publicationPackage[packageField] = target.value;
    g4SmmContentTouchV299(record);
    if (typeof guruPersistStateFast === "function")
      guruPersistStateFast({ quiet: true, cloud: false });
    g4SmmPublicationPackageRefreshV344(publicationId);
    if (packageField === "caption") g4SmmRefreshCompanyWorkflowFromPublication(target, content);
    return;
  }
  const publicationField = target?.dataset?.g4SmmPublicationFieldV299;
  if (publicationId && publicationField && ["title", "description", "content", "link", "date"].includes(publicationField)) {
    const { content, record } = g4SmmContentRecordV299("publication", publicationId);
    if (!record) return;
    record[publicationField] = target.value;
    g4SmmContentTouchV299(record);
    if (publicationField === "title") {
      const publicationIndex = Math.max(0, content.publications.findIndex((row) => row.id === publicationId));
      const cardTitle = document.querySelector(
        `[data-g4-smm-publication-card-v299="${CSS.escape(publicationId)}"] [data-g4-smm-publication-card-title-v331]`,
      );
      if (cardTitle)
        cardTitle.textContent = g4SmmPublicationCardTitleV331(
          record,
          publicationIndex,
        );
    }
    /* Карточка контента — рабочий длинный ввод. Сохраняем актуальный снимок
       локально на каждом input, чтобы hard reload не мог попасть в 450-мс
       окно общего debounce. Облачная запись остаётся одна, от flashSaving. */
    if (typeof guruPersistStateFast === "function")
      guruPersistStateFast({ quiet: true, cloud: false });
    g4SmmPublicationPackageRefreshV344(publicationId);
    if (["title", "content"].includes(publicationField)) g4SmmRefreshCompanyWorkflowFromPublication(target, content);
    if (record.status === "published" && !record.productId && record.formatId === G4_COMPANY_PROMOTION_ARTICLE &&
        ["date", "link"].includes(publicationField)) g4SmmPlanningRefreshV322();
    return;
  }

  const metricKey = target?.dataset?.g4SmmPublicationResultV299;
  if (publicationId && metricKey && G4_SMM_RESULT_METRICS_V299.some(([key]) => key === metricKey)) {
    const { record } = g4SmmContentRecordV299("publication", publicationId);
    if (!record) return;
    record.results[metricKey] = target.value;
    g4SmmContentTouchV299(record);
    if (typeof guruPersistStateFast === "function")
      guruPersistStateFast({ quiet: true, cloud: false });
    g4SmmRefreshPublicationVerdictsV299();
  }
});

document.addEventListener("change", (event) => {
  const target = event.target;
  if (target?.closest?.(G4_SMM_COMPANY_IDEA_CARD) &&
      (target.matches("[data-g4-smm-idea-platform-v529]") ||
        ["primaryTaskFormatId", "topicId", "productId"].includes(target.dataset.g4SmmIdeaFieldV299) ||
        ["formatId", "topicId", "platforms"].includes(target.dataset.g4SmmPublicationFieldV299))) return;
  if (target?.matches?.("[data-g4-smm-idea-platform-v529]")) {
    const { content, record } = g4SmmContentRecordV299("idea", target.dataset.g4SmmIdeaIdV529);
    if (!record || !g4SmmIdeaCanEditV330(record, content)) return;
    const id = target.dataset.g4SmmIdeaPlatformV529;
    if (!g4SmmMatrixRowsV529(record.primaryTaskFormatId).some((row) => row.platform_id === id)) return;
    const selected = new Set(record.selectedPlatformIds || []);
    if (target.checked) selected.add(id); else selected.delete(id);
    record.selectedPlatformIds = [...selected];
    const publication = g4SmmPublicationForIdeaV324(record, content);
    if (publication) {
      publication.platforms = g4SmmIdeaPlatformsV529(record);
      publication.platformIds = [...record.selectedPlatformIds];
    }
    g4SmmContentTouchV299(record);
    saveState();
    renderGate();
    return;
  }
  const storyboardCheck = target?.dataset?.g4SmmBriefCheckV344;
  const storyboardPublicationId = target?.dataset?.g4SmmPublicationIdV299;
  if (storyboardCheck && storyboardPublicationId && G4_SMM_STORYBOARD_PHASES_V344.some((phase) => phase.key === storyboardCheck)) {
    const { record } = g4SmmContentRecordV299("publication", storyboardPublicationId);
    if (!record) return;
    record.creativeBrief = record.creativeBrief && typeof record.creativeBrief === "object"
      ? record.creativeBrief
      : { checks: {} };
    record.creativeBrief.checks = record.creativeBrief.checks && typeof record.creativeBrief.checks === "object"
      ? record.creativeBrief.checks
      : {};
    record.creativeBrief.checks[storyboardCheck] = Boolean(target.checked);
    g4SmmContentTouchV299(record);
    if (typeof guruPersistStateFast === "function")
      guruPersistStateFast({ quiet: true, cloud: false });
    g4SmmPublicationPackageRefreshV344(storyboardPublicationId);
    return;
  }
  if (target?.matches?.("[data-g4-smm-period-count-v304], [data-g4-smm-period-unit-v304]")) {
    const strategy = g4SmmStrategyEnsureV298();
    if (target.matches("[data-g4-smm-period-count-v304]")) {
      const count = Number(target.value);
      strategy.planningPeriod.count = Number.isFinite(count) && count > 0
        ? Math.min(999, Math.round(count))
        : 1;
    } else {
      strategy.planningPeriod.unit = G4_SMM_PERIOD_UNITS_V304.some((item) => item.key === target.value)
        ? target.value
        : "week";
    }
    if (target.closest("[data-gate-scope=company]")) g4CompanyPromotionAlignWeek(strategy);
    saveState();
    renderGate();
    return;
  }
  const calendarDate = target?.dataset?.g4SmmCalendarPlaceV322;
  if (calendarDate) {
    const { record: idea } = g4SmmContentRecordV299("idea", target.value);
    if (!idea || (!idea.promotionRowId && !guruV185Text(idea.insight)) || !g4SmmDateValueV299(calendarDate)) return;
    idea.scheduledDate = calendarDate;
    g4SmmContentTouchV299(idea);
    if (typeof guruPersistStateFast === "function")
      guruPersistStateFast({ quiet: false, durable: true });
    g4SmmPlanningRefreshV322();
    return;
  }
  const ideaId = target?.dataset?.g4SmmIdeaIdV299;
  const ideaField = target?.dataset?.g4SmmIdeaFieldV299;
  if (ideaId && ideaField === "productId") {
    const { content, record } = g4SmmContentRecordV299("idea", ideaId);
    if (!record || !g4SmmIdeaCanEditV330(record, content)) return;
    record[ideaField] = target.value;
    g4SmmContentTouchV299(record);
    renderGate();
    return;
  }
  if (ideaId && ideaField === "primaryTaskFormatId") {
    const { content, record } = g4SmmContentRecordV299("idea", ideaId);
    if (!record || !g4SmmIdeaCanEditV330(record, content)) return;
    const strategy = g4SmmStrategyEnsureV298();
    const oldSelected = record.selectedPlatformIds || [];
    record.primaryTaskFormatId = (strategy?.formats || []).some((row) =>
      guruV185Text(row?.id) === target.value,
    ) ? target.value : "";
    const selectedFormat = (strategy?.formats || []).find((row) =>
      guruV185Text(row?.id) === record.primaryTaskFormatId,
    );
    const compatible = new Set(g4SmmMatrixRowsV529(record.primaryTaskFormatId).map((row) => row.platform_id));
    record.legacyPlatforms = g3ProductJourneyUnique([...(record.legacyPlatforms || []),
      ...oldSelected.filter((id) => !compatible.has(id))]);
    record.selectedPlatformIds = selectedFormat ? g4SmmFormatPlatformsV299(selectedFormat).map(g4SmmPlatformIdV529) : [];
    const allowedTopics = selectedFormat ? g4SmmFormatTopicsV308(selectedFormat, strategy) : [];
    if (!allowedTopics.some((topic) => guruV185Text(topic?.id) === guruV185Text(record.topicId)))
      record.topicId = "";
    const linkedPublication = g4SmmPublicationForIdeaV324(record, content);
    if (linkedPublication) {
      linkedPublication.formatId = record.primaryTaskFormatId;
      linkedPublication.formatLabel = guruV185Text(selectedFormat?.format);
      linkedPublication.topicId = record.topicId;
      linkedPublication.topicLabel = guruV185Text(allowedTopics.find((topic) => topic.id === record.topicId)?.value);
      linkedPublication.platforms = g4SmmIdeaPlatformsV529(record);
      linkedPublication.platformIds = [...record.selectedPlatformIds];
    }
    g4SmmContentTouchV299(record);
    saveState();
    renderGate();
    return;
  }
  if (ideaId && ideaField === "topicId") {
    const { content, record } = g4SmmContentRecordV299("idea", ideaId);
    if (!record || !g4SmmIdeaCanEditV330(record, content)) return;
    const strategy = g4SmmStrategyEnsureV298();
    const selectedFormat = (strategy?.formats || []).find((row) =>
      guruV185Text(row?.id) === guruV185Text(record.primaryTaskFormatId),
    );
    const allowedTopics = selectedFormat ? g4SmmFormatTopicsV308(selectedFormat, strategy) : [];
    record.topicId = allowedTopics.some((topic) => guruV185Text(topic?.id) === target.value)
      ? target.value
      : "";
    const linkedPublication = g4SmmPublicationForIdeaV324(record, content);
    if (linkedPublication) {
      linkedPublication.topicId = record.topicId;
      linkedPublication.topicLabel = guruV185Text(allowedTopics.find((topic) => topic.id === record.topicId)?.value);
    }
    g4SmmContentTouchV299(record);
    saveState();
    renderGate();
    return;
  }

  const publicationId = target?.dataset?.g4SmmPublicationIdV299;
  const publicationField = target?.dataset?.g4SmmPublicationFieldV299;
  if (!publicationId || !publicationField) return;
  const { content, record } = g4SmmContentRecordV299("publication", publicationId);
  if (!record) return;
  const strategy = g4SmmStrategyEnsureV298();

  if (publicationField === "platforms") {
    if (target.matches("[data-g4-smm-platform-option-v335]")) {
      const card = target.closest("[data-g4-smm-publication-card-v299]");
      record.platforms = [...card.querySelectorAll("[data-g4-smm-platform-option-v335]:checked")]
        .map((option) => option.value);
    } else {
      record.platforms = [...target.selectedOptions].map((option) => option.value);
    }
    record.platformIds = record.platforms.map(g4SmmPlatformIdV529);
    const idea = content.ideas.find((row) => row.id === record.sourceIdeaId || row.publicationId === record.id);
    if (idea) idea.selectedPlatformIds = g3ProductJourneyUnique(record.platforms.map(g4SmmPlatformIdV529));
  } else if (publicationField === "formatId") {
    record.formatId = target.value;
    const format = (strategy?.formats || []).find((row) => row.id === record.formatId);
    record.formatLabel = guruV185Text(format?.format) || record.formatLabel;
    record.platforms = format ? g4SmmFormatPlatformsV299(format) : record.platforms;
    record.platformIds = record.platforms.map(g4SmmPlatformIdV529);
    const idea = content.ideas.find((row) => row.id === record.sourceIdeaId || row.publicationId === record.id);
    if (idea) {
      idea.primaryTaskFormatId = record.formatId;
      idea.selectedPlatformIds = record.platforms.map(g4SmmPlatformIdV529);
    }
  } else if (publicationField === "topicId") {
    record.topicId = target.value;
    const topic = (strategy?.topics || []).find((row) => row.id === record.topicId);
    record.topicLabel = guruV185Text(topic?.value) || record.topicLabel;
  } else if (["status", "date", "link"].includes(publicationField)) {
    record[publicationField] = target.value;
  } else {
    return;
  }
  g4SmmContentTouchV299(record);
  renderGate();
});

function g4SmmCalendarDragCleanupV339() {
  document.querySelectorAll(".is-g4-smm-dragging-v339").forEach((node) =>
    node.classList.remove("is-g4-smm-dragging-v339"),
  );
  document.querySelectorAll(".is-g4-smm-drag-over-v339").forEach((node) =>
    node.classList.remove("is-g4-smm-drag-over-v339"),
  );
}

document.addEventListener("dragstart", (event) => {
  const card = event.target?.closest?.("[data-g4-smm-calendar-drag-v339]");
  if (!card || !event.dataTransfer) return;
  const ideaId = guruV185Text(card.dataset.g4SmmCalendarDragV339);
  if (!ideaId) return;
  event.dataTransfer.effectAllowed = "move";
  event.dataTransfer.setData("text/g4-smm-idea", ideaId);
  event.dataTransfer.setData("text/plain", ideaId);
  card.classList.add("is-g4-smm-dragging-v339");
});

document.addEventListener("dragover", (event) => {
  const target = event.target?.closest?.("[data-g4-smm-calendar-drop-v339]");
  if (!target) return;
  event.preventDefault();
  if (event.dataTransfer) event.dataTransfer.dropEffect = "move";
  document.querySelectorAll(".is-g4-smm-drag-over-v339").forEach((node) => {
    if (node !== target) node.classList.remove("is-g4-smm-drag-over-v339");
  });
  target.classList.add("is-g4-smm-drag-over-v339");
});

document.addEventListener("dragleave", (event) => {
  const target = event.target?.closest?.("[data-g4-smm-calendar-drop-v339]");
  if (!target || target.contains(event.relatedTarget)) return;
  target.classList.remove("is-g4-smm-drag-over-v339");
});

document.addEventListener("drop", (event) => {
  const target = event.target?.closest?.("[data-g4-smm-calendar-drop-v339]");
  if (!target) return;
  event.preventDefault();
  const ideaId = guruV185Text(
    event.dataTransfer?.getData("text/g4-smm-idea") ||
    event.dataTransfer?.getData("text/plain"),
  );
  const { record: idea } = g4SmmContentRecordV299("idea", ideaId);
  if (!idea || (!idea.promotionRowId && !guruV185Text(idea.insight))) {
    g4SmmCalendarDragCleanupV339();
    return;
  }
  const destination = guruV185Text(target.dataset.g4SmmCalendarDropV339);
  idea.scheduledDate = destination === "bank" ? "" : destination;
  g4SmmContentTouchV299(idea);
  if (typeof guruPersistStateFast === "function")
    guruPersistStateFast({ quiet: false, durable: true });
  g4SmmCalendarDragCleanupV339();
  g4SmmPlanningRefreshV322();
});

document.addEventListener("dragend", g4SmmCalendarDragCleanupV339);

function g4SmmCompanyIdeaTopic(direction, formatId, topicId) {
  const strategy = g4SmmStrategyEnsureV298();
  const format = strategy.formats.find(row => row.id === formatId);
  if (G4_SMM_COMPANY_DIRECTION_BY_5A_V1[g4SmmFormatStageV303(format)] !== direction) return null;
  const topic = g4SmmFormatTopicsV308(format, strategy).find(row => row.id === topicId);
  if (!topic) return null;
  const platforms = g4CompanyPromotionFormatPlatforms(format);
  const label = g4CompanyPromotionFormatLabel(format);
  return format.task && label && platforms.length
    ? { formatId, topicId, task: format.task, format: label, topic: topic.value, platforms } : null;
}

const G4_SMM_COMPANY_IDEA_CARD = "[data-g4-smm-company-idea-card]";

function g4SmmPresentCompanyIdea(idea, direction, workspace) {
  const section = g4PlanDomV1().querySelector(`[data-g4-smm-company-direction="${direction}"]`);
  const list = section?.querySelector(":scope > .g4-smm-idea-list-v299");
  if (!list) return;
  const content = workspace.gate4SmmContentV299;
  const priority = g4CompanyPromotionPriority(workspace.gate4SmmStrategyV298, workspace);
  if (g4CompanyPromotionVisible(idea.primaryTaskFormatId, priority)) list.querySelector("[data-g4-smm-company-no-ideas]").hidden = true;
  list.insertAdjacentHTML("beforeend",
    g4SmmIdeaHtmlV299(idea, content.ideas.length - 1, content, workspace.gate4SmmStrategyV298, true, priority));
  const card = list.lastElementChild.querySelector(G4_SMM_COMPANY_IDEA_CARD);
  workspace.ui ||= {};
  workspace.ui.g1DisclosureOpenV512 ||= {};
  workspace.ui.g1DisclosureOpenV512[guruDisclosureKeyV512(card)] = true;
  card.classList.remove("is-collapsed");
  window.GuruBlockTitles?.refresh(card);

  if (g4PlanDomV1().querySelector(".is-g4-smm-dragging-v339")) {
    document.addEventListener("dragend", () => {
      if (state === workspace && activeGateId === "gate-4") g4SmmPlanningRefreshV322();
    }, { once: true });
  } else g4SmmPlanningRefreshV322();
}

function g4SmmCompanyLiveMessage(direction) {
  const context = g4PlanMessageContextV1();
  const line = g4MessageChoices(g4MessageRecord(context)).find(choice => choice.stage === direction);
  return line && (line.messageRefV1 ? line : { ...line,
    messageRefV1: g4MessageStageRef({ ...context, projectId: guruV194ProjectId(state) }, line) });
}

// Confirmed facts of one level only: company context, or JTBD and phrases of one product.
function g4SmmCompanyIdeaFacts(scope = g4PlanProductIdV1 ? "product" : "company",
  product = g4PlanProductIdV1 ? guruV194Product(g4PlanProductIdV1, state) : null, message = null) {
  const snapshot = message?.sourceBindingV1;
  const facts = g4MessageFacts(scope, product, message ? snapshot || null : undefined);
  const keys = ["audience", "offer", "demand", "observations"];
  if (facts.audience?.status !== "conflict" && facts.offer?.status !== "conflict") keys.push("problem");
  return Object.fromEntries(keys.flatMap(key =>
    facts[key]?.status === "confirmed" && facts[key].value ? [[key, facts[key].value.slice(0, 500).trim()]] : []));
}

function g4SmmCompanyWorkflowRequest(format, platforms, facts, message = null) {
  const config = g4SmmScenarioConfigV548(format, true);
  const shortVideo = config.textField === "screenText";
  const steps = config.rows.map(([id, marker, label, visual, guidance]) =>
    ({ id, marker, label, visual, [config.textField || "support"]: guidance }));
  const profiles = platforms.map(label => {
    const id = g4SmmCompanyWorkflowPlatformId(label);
    const row = g4SmmPairProfileV529(format.id, id);
    return { id, label, format: row?.native_format || g4CompanyPromotionFormatLabel(format),
      guidance: guruV185Text(row?.platform_notes).slice(0, 400) };
  });
  const context = g4SmmCompanyWorkflowSources(state, message ? message.sourceBindingV1 || null : undefined)
    .filter(([key]) => !Object.hasOwn(facts, key))
    .map(([, label, field]) => ({ label, value: guruV185Text(field.value).slice(0, 500), confirmed: field.confirmed }));
  const limits = profiles.map(({ id }) => g4SmmPairProfileV529(format.id, id)?.duration_max).filter(Number.isFinite);
  return { steps, profiles, context, ...(shortVideo ? { shortVideo: true, maxSeconds: limits.length ? Math.min(...limits) : null } : {}) };
}

function g4SmmCompanyWorkflowResult(result, workflow) {
  const text = (value, limit) => typeof value === "string" && value.trim() && value.length <= limit;
  const check = (rows, expected, fields) => Array.isArray(rows) && rows.length === expected.length &&
    new Set(rows.map(row => row?.id)).size === expected.length &&
    expected.every(({ id }) => rows.some(row => row?.id === id &&
      Object.entries(fields).every(([field, limit]) => text(row[field], limit))));
  const scenarioOnly = workflow.revision?.scenarioOnly;
  const textField = workflow.shortVideo ? "screenText" : "support";
  if (!check(result?.scenario, workflow.steps, { marker: 80, visual: 1400, [textField]: workflow.shortVideo ? 160 : 1400 }) ||
      (!scenarioOnly && (!text(result.title, 110) || !text(result.publicationText, 4500) ||
        !check(result.platformDrafts, workflow.profiles, { text: 4500 }))))
    throw Error(scenarioOnly ? "ИИ не вернул полный сценарий. Попробуйте ещё раз." :
      "ИИ не вернул полный сценарий и тексты для площадок. Попробуйте ещё раз.");
  if (workflow.shortVideo) {
    const indexed = new Map(result.scenario.map(row => [row.id, row]));
    let end = 0;
    for (const { id } of workflow.steps) {
      const range = /^(\d{1,4})\s*[-–]\s*(\d{1,4})\s*сек$/u.exec(indexed.get(id).marker.trim());
      if (!range || Number(range[1]) !== end || Number(range[2]) <= end ||
          (workflow.maxSeconds !== null && Number(range[2]) > workflow.maxSeconds))
        throw Error("ИИ вернул несогласованные интервалы кадров. Попробуйте ещё раз.");
      end = Number(range[2]);
    }
  }
  return result;
}

function g4SmmApplyCompanyScenario(idea, rows, shortVideo) {
  const draft = g4SmmScenarioDraftV548(idea, idea.primaryTaskFormatId);
  const textField = shortVideo ? "screenText" : "support";
  for (const row of rows)
    draft.rows[row.id] = { ...draft.rows[row.id], marker: row.marker.trim(), visual: row.visual.trim(),
      [textField]: row[textField].trim() };
}

function g4SmmApplyCompanyWorkflow(idea, result, workflow) {
  g4SmmApplyCompanyScenario(idea, result.scenario, workflow.shortVideo);
  idea.base = { ...idea.base, title: idea.name, text: result.publicationText.trim() };
  idea.platformOverrides = { ...idea.platformOverrides, ...Object.fromEntries(result.platformDrafts.map(({ id, text }) =>
    [id, { ...idea.platformOverrides?.[id], text: text.trim() }])) };
}

function g4SmmCompanyDraftSource(idea, strategy, scenarioOnly) {
  const source = g4SmmCompanyIdeaCombination(idea, strategy);
  if (!scenarioOnly) return source;
  if (idea.primaryTaskFormatId !== G4_SMM_SHORT_VIDEO_FORMAT || !guruV185Text(idea.insight)) return null;
  if (source) return source;
  if (idea.messageCombinationV1 || guruV185Text(idea.messageTextV1)) return null;
  const format = strategy.formats.find(row => row.id === idea.primaryTaskFormatId);
  const direction = g4SmmCompanyIdeaDirection(idea, strategy);
  const topic = format && g4SmmFormatTopicsV308(format, strategy).find(row => row.id === idea.topicId);
  const message = guruV185Text(g4SmmCompanyLiveMessage(direction)?.text);
  return topic && message ? { formatId: format.id, topicId: topic.id, topic: topic.value, message } : null;
}

function g4SmmCompanyRefinementInput(idea, content, strategy, scenarioOnly) {
  if (!idea) return null;
  if (!g4SmmCompanyRefinementAvailable(idea, content, strategy, !g4SmmIdeaCanEditV330(idea, content), scenarioOnly)) return null;
  const notes = guruV185Text(idea.digestionNotes);
  if ((!scenarioOnly && !notes) || notes.length > 8000) return null;
  const combination = g4SmmCompanyDraftSource(idea, strategy, scenarioOnly);
  const format = strategy.formats.find(row => row.id === combination.formatId);
  if (!format || format.id !== idea.primaryTaskFormatId || combination.topicId !== idea.topicId) return null;
  const platforms = g4SmmCompanyWorkflowPlatformNames(idea);
  const message = g4SmmIdeaMessageV1(idea) || (idea.messageTextV1 ? { text: idea.messageTextV1 } :
    g4SmmCompanyLiveMessage(g4SmmCompanyIdeaDirection(idea, strategy)));
  if (message?.sourceBindingV1 && g4MessageLineStale(message, g4MessageModel("company", null))) return null;
  const facts = g4SmmCompanyIdeaFacts("company", null, message);
  const workflow = g4SmmCompanyWorkflowRequest(format, platforms, facts, message);
  const draft = JSON.stringify({
    title: idea.name, insight: idea.insight, draftTitle: idea.base?.title, publicationText: idea.base?.text,
    scenario: idea.scenarioByFormatV548?.[format.id],
    captions: workflow.profiles.map(({ id }) => [id, idea.platformOverrides?.[id]?.text || ""]),
  });
  return {
    direction: g4SmmCompanyIdeaDirection(idea, strategy), task: format.task, message: combination.message,
    format: g4CompanyPromotionFormatLabel(format), topic: combination.topic, platforms, facts,
    workflow: { ...workflow, revision: { ideaId: idea.id, notes, draft, ...(scenarioOnly ? { scenarioOnly: true } : {}) } },
  };
}

function g4SmmSyncCompanyRefinement(card, idea, content, strategy) {
  if (!card) return;
  const request = g4SmmCompanyRefinements.get(g4SmmCompanyRefinementKey(idea.id));
  const locked = !g4SmmIdeaCanEditV330(idea, content);
  const refine = card.querySelector("[data-g4-smm-company-refine]");
  if (refine) {
    refine.disabled = Boolean(request?.busy) || !guruV185Text(idea.digestionNotes) ||
      !g4SmmCompanyRefinementAvailable(idea, content, strategy, locked);
    card.querySelector("[data-g4-smm-company-refine-feedback]").innerHTML =
      g4SmmCompanyIdeaFeedbackHtml(request?.scenarioOnly ? null : request);
  }
  const scenario = card.querySelector("[data-g4-smm-company-scenario]");
  if (scenario) {
    const available = g4SmmCompanyRefinementAvailable(idea, content, strategy, locked, true);
    scenario.disabled = Boolean(request?.busy) || !available;
    card.querySelector("[data-g4-smm-company-scenario-feedback]").innerHTML =
      g4SmmCompanyScenarioFeedback(available, request);
  }
}

function g4SmmRefreshCompanyWorkflowPreview(card, idea, content, strategy) {
  const target = card?.querySelector("[data-g4-smm-company-preview]");
  if (!target) return;
  target.innerHTML = g4SmmCompanyWorkflowPreview(idea, strategy, g4SmmPublicationForIdeaV324(idea, content));
  void g4ProductSmmHydrateMediaV529(target);
}

function g4SmmRefreshCompanyWorkflowFromPublication(target, content) {
  const card = target.closest(G4_SMM_COMPANY_IDEA_CARD);
  const idea = card && content.ideas.find(row => row.id === card.dataset.g4SmmIdeaCardV299);
  if (idea) g4SmmRefreshCompanyWorkflowPreview(card, idea, content, state.gate4SmmStrategyV298);
}

async function g4SmmRefineCompanyIdea(id, scenarioOnly = false) {
  const workspace = state;
  const projectId = activeProjectId;
  const key = g4SmmCompanyRefinementKey(id, projectId);
  if (g4SmmCompanyRefinements.get(key)?.busy || megaPlatformDeleteWritesLockedV1.has(projectId)) return;
  const read = () => {
    const content = workspace.gate4SmmContentV299;
    const strategy = workspace.gate4SmmStrategyV298;
    const idea = content.ideas.find(row => row.id === id);
    const owned = idea ? g4SmmCompanyIdeaDependentPublications(content, idea) : [];
    const publication = owned.length === 1 && content.publications.filter(row => row.id === owned[0].id).length === 1
      ? owned[0] : null;
    return { content, strategy, idea, publication };
  };
  const mounted = () => state === workspace && activeProjectId === projectId && activeGateId === "gate-4" &&
    els.contentArea.querySelector(`${G4_SMM_COMPANY_IDEA_CARD}[data-g4-smm-idea-card-v299="${CSS.escape(id)}"]`);
  const sync = () => {
    const card = mounted();
    const { idea, content, strategy } = read();
    if (card && idea) g4SmmSyncCompanyRefinement(card, idea, content, strategy);
  };
  const before = read();
  const input = g4SmmCompanyRefinementInput(before.idea, before.content, before.strategy, scenarioOnly);
  if (!input) {
    const line = g4SmmIdeaMessageV1(before.idea);
    const error = guruV185Text(before.idea?.digestionNotes).length > 8000 ? "Сократите замечания до 8000 символов." :
      line?.sourceBindingV1 && g4MessageLineStale(line, g4MessageModel("company", null))
        ? "Сверьте источники исходного сообщения перед доработкой идеи." : "";
    if (error) {
      g4SmmCompanyRefinements.set(key, { scenarioOnly, error });
      sync();
    }
    return;
  }
  const prompt = scenarioOnly
    ? "Передать замысел, черновик и связанные сведения компании для генерации сценария? Сгенерированный сценарий заменит время, кадр и текст в пяти основных строках."
    : "Передать замечания, черновик и связанные сведения компании для доработки идеи?";
  if (!window.confirm(prompt + " Запрос использует лимит Codex и может расходовать средства при включённой платной тарификации.")) return;
  const request = { busy: true, job: "", scenarioOnly };
  g4SmmCompanyRefinements.set(key, request);
  sync();
  try {
    const revision = input.workflow.revision;
    const workflow = { ...input.workflow, revision: { ...revision, draft: revision.draft.slice(0, 20000) } };
    const result = await guruGptRequest({
      mode: "gate0_improve", domain: "company_content_idea", consent: true, force_refresh: true,
      project: { projectId, scope: "company", productId: "", ...input, workflow },
      request_scope: [projectId, "gate-4", "company_content_idea", input.direction, id].join("|"),
    }, { onStart: entry => { request.job = entry.job; sync(); } });
    if (state !== workspace || activeProjectId !== projectId || megaPlatformDeleteWritesLockedV1.has(projectId))
      throw Error("Контекст проекта изменился. Доработка не сохранена.");
    if (g4PlanProductIdV1) throw Error("План продукта занят другим действием. Запустите доработку ещё раз.");
    const { idea, content, strategy, publication } = read();
    if (before.publication?.id !== publication?.id ||
        JSON.stringify(g4SmmCompanyRefinementInput(idea, content, strategy, scenarioOnly)) !== JSON.stringify(input))
      throw Error("Идея или замечания изменились. Запустите доработку ещё раз.");
    const insight = guruV185Text(result?.insight);
    if (result?.company_content_idea !== 1 || (!scenarioOnly && (!insight || insight.length > 600)))
      throw Error(scenarioOnly ? "ИИ не вернул сценарий. Попробуйте ещё раз." :
        "ИИ не вернул доработанную идею. Попробуйте ещё раз.");
    g4SmmCompanyWorkflowResult(result, workflow);
    if (scenarioOnly) {
      g4SmmApplyCompanyScenario(idea, result.scenario, workflow.shortVideo);
    } else {
      const base = idea.base || {};
      idea.name = g4SmmGeneratedIdeaTitle(result, content.ideas.filter(row => row.id !== id));
      idea.insight = insight;
      g4SmmApplyCompanyWorkflow(idea, result, workflow);
      if (publication) {
        if (publication.title === base.title) publication.title = idea.base.title;
        if (publication.content === base.text) publication.content = idea.base.text;
        if (publication.publicationPackage.caption === base.text) publication.publicationPackage.caption = idea.base.text;
      }
    }
    g4SmmContentTouchV299(idea);
    nowGuideMarkWorkspaceChanged();
    guruQueueWorkspaceSave({ workspace, projectId, durable: true });
    const card = mounted();
    const scenario = card?.querySelector("[data-g4-smm-scenario-v548]");
    if (scenario) scenario.outerHTML = g4SmmScenarioHtmlV548(idea, strategy, false, content);
    if (card && !scenarioOnly) {
      card.querySelector("[data-g4-smm-idea-card-title-v332]").textContent = g4SmmIdeaNameV332(idea, content.ideas.indexOf(idea));
      for (const field of ["name", "insight"]) {
        const editor = card.querySelector(`[data-g4-smm-idea-field-v299="${field}"]`);
        if (editor) editor.value = idea[field];
      }
      const readiness = card.querySelector(".g4-smm-readiness-v529");
      if (readiness) readiness.outerHTML = g4SmmIdeaReadinessHtml(idea);
      if (publication && card.querySelector(`[data-g4-smm-publication-card-v299="${CSS.escape(publication.id)}"]`)) {
        const fields = { "[data-g4-smm-publication-field-v299='title']": publication.title,
          "[data-g4-smm-publication-field-v299='content']": publication.content,
          "[data-g4-smm-package-field-v344='caption']": publication.publicationPackage.caption };
        for (const [selector, value] of Object.entries(fields)) {
          const editor = card.querySelector(selector);
          if (editor) editor.value = value;
        }
        g4SmmPublicationPackageRefreshV344(publication.id);
      }
      g4SmmRefreshCompanyWorkflowPreview(card, idea, content, strategy);
      const section = card.closest("[data-g4-smm-company-direction]");
      if (section) g4SmmSyncCompanyIdeaAction(section, g4SmmCompanyLiveMessage(idea.messageStageV1)?.text);
      g4SmmPlanningRefreshV322();
    }
  } catch (error) {
    request.error = error.name === "AbortError" ? "Доработка отменена." : error.message || "Не удалось доработать идею.";
  } finally {
    request.busy = false;
    request.job = "";
    if (!request.error) g4SmmCompanyRefinements.delete(key);
    sync();
  }
}

async function g4SmmOpenCompanyIdeaV1(direction, formatId) {
  const workspace = state;
  const projectId = activeProjectId;
  // A product plan uses the same flow with its own message, facts and store.
  const productId = g4PlanProductIdV1;
  const domain = productId ? "product_content_idea" : "company_content_idea";
  const messageForDirection = () => g4SmmCompanyLiveMessage(direction);
  const sync = () => {
    if (activeProjectId !== projectId || activeGateId !== "gate-4") return;
    const run = () => {
      const section = g4PlanDomV1().querySelector(`[data-g4-smm-company-direction="${direction}"]`);
      if (section) g4SmmSyncCompanyIdeaAction(section, messageForDirection()?.text);
    };
    if (productId && g4PlanProductIdV1 !== productId) g4PlanWithProductV1(productId, run, { render: true });
    else run();
  };
  let planToken = null;
  const ui = g4SmmCompanyIdeaUi(direction, projectId);
  const selected = messageForDirection();
  const available = guruV185Text(selected?.text);
  const readRow = () => g4SmmCompanyIdeaRow(
    direction, formatId, workspace.gate4SmmContentV299.ideas, available, workspace.gate4SmmStrategyV298,
  );
  const { topicId, message, existing } = readRow();
  if (!projectId || !topicId || !message || ui.request?.busy || megaPlatformDeleteWritesLockedV1.has(projectId)) return;
  if (existing) {
    g4CompanyPromotionReveal(existing.id);
    return;
  }
  const context = g4SmmCompanyIdeaTopic(direction, formatId, topicId);
  if (!context) return;
  const scope = productId ? "product" : "company";
  const product = productId ? guruV194Product(productId, workspace) : null;
  const messageNeedsReview = line => line?.sourceBindingV1 && g4MessageLineStale(line, g4MessageModel(scope, product));
  if (messageNeedsReview(selected)) {
    ui.request = { error: "Сверьте источники итогового сообщения перед формированием идеи." };
    sync();
    return;
  }
  if (!window.confirm(productId ? "Передать выбранные параметры и сведения этого продукта или услуги из GURU, чтобы подготовить идею? Запрос использует лимит Codex и может расходовать средства при включённой платной тарификации." : "Передать выбранные параметры и относящиеся к идее сведения компании из GURU, чтобы подготовить сценарий и тексты для площадок? Запрос использует лимит Codex и может расходовать средства при включённой платной тарификации.")) return;
  const facts = g4SmmCompanyIdeaFacts(scope, product, selected);
  const format = workspace.gate4SmmStrategyV298.formats.find(row => row.id === formatId);
  const workflow = productId ? undefined : g4SmmCompanyWorkflowRequest(format, context.platforms, facts, selected);
  const request = { busy: true, job: "" };
  ui.request = request;
  sync();
  try {
    const result = await guruGptRequest({
      mode: "gate0_improve", domain, consent: true, force_refresh: true,
      project: { projectId, scope: productId ? "product" : "company", productId, direction, message, task: context.task,
        format: context.format, topic: context.topic, platforms: context.platforms, facts, ...(workflow ? { workflow } : {}) },
      request_scope: [projectId, "gate-4", domain, ...(productId ? [productId] : []), direction].join("|"),
    }, { onStart: entry => { request.job = entry.job; sync(); } });
    if (productId && !(planToken = g4PlanBeginV1(productId))) throw Error("План продукта занят другим действием. Сформируйте идею заново.");
    // A product-plan event scope still open after its dispatch must not receive company ideas.
    if (!productId && g4PlanProductIdV1) throw Error("План продукта занят другим действием. Сформируйте идею заново.");
    if (state !== workspace || activeProjectId !== projectId || megaPlatformDeleteWritesLockedV1.has(projectId))
      throw Error("Контекст проекта изменился. Идея не сохранена.");
    const current = messageForDirection();
    if (current?.index !== selected.index || current?.messageRefV1 !== selected.messageRefV1 || guruV185Text(current?.text) !== message ||
        messageNeedsReview(current) || JSON.stringify(g4SmmCompanyIdeaTopic(direction, formatId, topicId)) !== JSON.stringify(context) ||
        JSON.stringify(g4SmmCompanyIdeaFacts(scope, product, current)) !== JSON.stringify(facts) || !productId &&
        JSON.stringify(g4SmmCompanyWorkflowRequest(workspace.gate4SmmStrategyV298.formats.find(row => row.id === formatId),
          context.platforms, facts, current)) !== JSON.stringify(workflow))
      throw Error("Исходное сообщение или данные формата изменились. Сформируйте идею заново.");
    const duplicate = readRow().existing;
    if (duplicate) {
      if (activeGateId === "gate-4") g4CompanyPromotionReveal(duplicate.id);
      return;
    }
    const insight = typeof result?.insight === "string" ? result.insight.trim() : "";
    const ideaKey = text => guruV185Text(text).replace(/\s+/gu, " ").toLocaleLowerCase("ru");
    const key = ideaKey(insight);
    if (result?.[domain] !== 1 || !insight || insight.length > 600 || key === ideaKey(message))
      throw Error("ИИ не вернул отдельную идею. Попробуйте ещё раз.");
    if (workflow) g4SmmCompanyWorkflowResult(result, workflow);
    const content = workspace.gate4SmmContentV299;
    if (g4SmmCompanyFormatIdeas(content.ideas, formatId).some(idea => ideaKey(idea.insight) === key))
      throw Error("ИИ вернул повторную идею. Попробуйте ещё раз.");
    const idea = g4SmmNewIdeaV299(productId || "", {
      name: g4SmmGeneratedIdeaTitle(result, content.ideas),
      messageStageV1: direction, messageTextV1: message, messageRefV1: selected.messageRefV1, insight,
      messageCombinationV1: { formatId, topicId, platforms: context.platforms },
      primaryTaskFormatId: formatId, topicId,
    }, workspace.gate4SmmStrategyV298);
    if (workflow) g4SmmApplyCompanyWorkflow(idea, result, workflow);
    content.ideas.push(idea);
    g4SmmContentTouchV299();
    try {
      if (activeGateId === "gate-4") g4SmmPresentCompanyIdea(idea, direction, workspace);
    } finally {
      nowGuideMarkWorkspaceChanged();
      guruQueueWorkspaceSave({ workspace, projectId, durable: true });
    }
  } catch (error) {
    request.error = error.name === "AbortError" ? "Создание идеи отменено." : error.message || "Не удалось создать идею.";
  } finally {
    g4PlanEndV1(planToken);
    request.busy = false;
    request.job = "";
    if (!request.error) delete ui.request;
    sync();
  }
}

function g4SmmCompanyIdeaDependentPublications(content, idea) {
  // The saved source wins. An old reverse link is sufficient only when
  // the publication has no source and no other idea claims it.
  const legacyId = idea.publicationId;
  const hasOtherOwner = legacyId && content.ideas.some(item => item.id !== idea.id && item.publicationId === legacyId);
  return content.publications.filter(item => item.sourceIdeaId === idea.id ||
    (item.id === legacyId && !item.sourceIdeaId && !hasOtherOwner));
}

function g4SmmDeleteCompanyIdea(content, idea, publications, workspace) {
  const ownedPublications = new Set(publications);
  content.ideas = content.ideas.filter(item => item !== idea);
  for (const item of content.ideas) {
    if (item.promotionSourceIdeaId === idea.id) item.promotionSourceIdeaId = "";
  }
  content.publications = content.publications.filter(item => !ownedPublications.has(item));
  const retainedIds = new Set(content.publications.map(item => item.id));
  const removedIds = new Set(publications.map(item => item.id).filter(id => !retainedIds.has(id)));
  const detached = content.ideas.filter(item => removedIds.has(item.publicationId));
  for (const item of detached) item.publicationId = "";
  const collapseKey = `g4-smm-idea-workflow-${idea.id}`;
  const keeper = `|data-ui-keeper-key:${collapseKey}`;
  for (const preferences of [workspace.ui?.g1DisclosureOpenV512, workspace.ui?.disclosureOpenV512]) {
    for (const key of Object.keys(preferences || {})) {
      if (key.endsWith(keeper) || key.includes(`${keeper}/`)) delete preferences[key];
    }
  }
  if (Array.isArray(workspace.g1Collapsed)) workspace.g1Collapsed = workspace.g1Collapsed.filter(key => key !== collapseKey);
  g4SmmIdeaEditingIdsV330.delete(idea.id);
  for (const id of removedIds) g4SmmPublicationEditingIdsV328.delete(id);
  return detached.length > 0 || publications.some(item => retainedIds.has(item.id));
}

function g4SmmRefreshCompanyAfterDelete(card, content, idea, publications, refreshCards) {
  if (refreshCards) {
    g4SmmContentSystemRefreshV310();
    return;
  }
  const list = card.closest(".g4-smm-idea-list-v299");
  const workflow = card.closest("[data-g4-smm-idea-workflow-v324]");
  const direction = list?.parentElement.dataset.g4SmmCompanyDirection;
  g4CompanyPromotionParkTool(workflow.querySelector(":scope > [data-g4-promotion-idea-tool], [data-g4-promotion-paid-dock]"));
  workflow.remove();
  if (direction) g4CompanyPromotionUpdateEmpty(list);
  else if (list && !list.children.length) list.remove();
  const company = g4PlanDomV1();
  const cards = new Map([...company.querySelectorAll(G4_SMM_COMPANY_IDEA_CARD)].map(node => [node.dataset.g4SmmIdeaCardV299, node]));
  const strategy = state.gate4SmmStrategyV298;
  content.ideas.forEach((remaining, index) => {
    const card = cards.get(remaining.id);
    const title = card?.querySelector("[data-g4-smm-idea-card-title-v332]");
    if (title) title.textContent = g4SmmIdeaNameV332(remaining, index);
    const meta = card?.querySelector("[data-g4-smm-idea-meta]");
    if (meta) meta.textContent = g4SmmIdeaMetadata(remaining, index, strategy, true, g4SmmCompanyIdeaCombination(remaining, strategy));
  });
  for (const publication of publications) {
    const node = company.querySelector(`[data-g4-smm-orphan-publications-v324] [data-g4-smm-publication-card-v299="${CSS.escape(publication.id)}"]`);
    const orphans = node?.parentElement;
    node?.remove();
    if (orphans?.children.length === 1) orphans.remove();
  }
  for (const section of company.querySelectorAll("[data-g4-smm-company-direction]"))
    g4SmmSyncCompanyIdeaAction(section, g4SmmCompanyLiveMessage(section.dataset.g4SmmCompanyDirection)?.text);
  const formatId = idea.primaryTaskFormatId;
  const count = company.querySelector(`[data-g4-smm-format-idea-count-v345="${CSS.escape(formatId)}"]`);
  if (count) count.textContent = g4SmmCompanyFormatIdeas(content.ideas, formatId).length;
  g4SmmPlanningRefreshV322();
  window.GuruBlockTitles?.refresh(company);
}

document.addEventListener("click", (event) => {
  const ideaToggle = event.target?.closest?.("[data-g4-smm-idea-toggle]");
  if (ideaToggle && activeGateId === "gate-4") {
    ideaToggle.closest("[data-g1-collapse]")?.click();
    return;
  }
  const header = event.target?.closest?.("[data-g1-collapse]");
  if (header?.parentElement.matches(`${G4_SMM_COMPANY_IDEA_CARD}:not(.is-collapsed)`))
    void g4ProductSmmHydrateMediaV529(header.parentElement.querySelector("[data-g4-smm-company-preview]"));
  const revise = event.target?.closest?.("[data-g4-smm-company-refine], [data-g4-smm-company-scenario]");
  if (revise && !revise.disabled && activeGateId === "gate-4" &&
      revise.closest('[data-gate-scope="company"]') && els.contentArea.contains(revise)) {
    const scenarioId = revise.dataset.g4SmmCompanyScenario;
    void g4SmmRefineCompanyIdea(scenarioId || revise.dataset.g4SmmCompanyRefine, Boolean(scenarioId));
    return;
  }
  const deleteIdea = event.target?.closest?.("[data-g4-smm-company-delete-idea]");
  if (deleteIdea) {
    if (activeGateId !== "gate-4" || !els.contentArea.contains(deleteIdea) ||
        !g4PlanOwnerV1(deleteIdea) || megaPlatformDeleteWritesLockedV1.has(activeProjectId)) return;
    const workspace = state;
    const projectId = activeProjectId;
    const { content, record: idea } = g4SmmContentRecordV299("idea", deleteIdea.dataset.g4SmmCompanyDeleteIdea);
    if (!idea) return;
    if (content.ideas.some(item => item !== idea && item.id === idea.id)) {
      window.alert("У нескольких идей совпадает идентификатор. Удаление этой записи требует восстановления её связей.");
      return;
    }
    const article = g4CompanyPromotionBlogArticle(idea.id, workspace);
    const dependent = g4SmmCompanyIdeaDependentPublications(content, idea);
    const published = article ? dependent.filter(item => item.status === "published") : [];
    const publications = dependent.filter(item => !published.includes(item));
    const prompt = publications.length ? `Удалить идею и её публикации (${publications.length}) со всеми данными? В GURU это действие необратимо.` :
      "Удалить идею со всеми данными? В GURU это действие необратимо.";
    event.preventDefault();
    if (!window.confirm(prompt + (article ? " Статья блога и подтверждённые публикации сохранятся." : ""))) return;
    const card = deleteIdea.closest(G4_SMM_COMPANY_IDEA_CARD);
    const refreshCards = g4SmmDeleteCompanyIdea(content, idea, publications, workspace);
    if (published.length) {
      const url = guruBlogSafeLinkV1(article.public_url);
      const source = published.find(item => !url || !guruBlogSafeLinkV1(item.link) || guruBlogSafeLinkV1(item.link) === url);
      if (source) article.sourcePublicationId = source.id;
      for (const item of published) item.sourceIdeaId = "";
    }
    for (const article of workspace.gate1BlogV304?.articles || [])
      if (article.sourceIdeaId === idea.id) delete article.sourceIdeaId;
    g4SmmContentTouchV299();
    nowGuideMarkWorkspaceChanged();
    guruQueueWorkspaceSave({ workspace, projectId, durable: true });
    g4SmmRefreshCompanyAfterDelete(card, content, idea, publications, refreshCards || published.length > 0);
    return;
  }
  const scenarioButton = event.target?.closest?.("[data-g4-smm-scenario-add-v548], [data-g4-smm-scenario-remove-v548]");
  if (scenarioButton) {
    const { content, record } = g4SmmContentRecordV299("idea", scenarioButton.dataset.g4SmmScenarioIdeaV548);
    const format = g4SmmStrategyEnsureV298()?.formats.find((row) => row.id === scenarioButton.dataset.g4SmmScenarioFormatV548 || row.id === scenarioButton.dataset.g4SmmScenarioAddV548);
    if (!g4SmmIdeaCanEditV330(record, content)) return;
    const changed = scenarioButton.dataset.g4SmmScenarioAddV548
      ? g4SmmScenarioAddRowV548(record, format)
      : g4SmmScenarioRemoveRowV548(record, format, scenarioButton.dataset.g4SmmScenarioRemoveV548);
    if (!changed) return;
    g4SmmContentTouchV299(record);
    saveState();
    renderGate();
    g4SmmContentSystemRefreshV310();
    return;
  }
  const workflowModeButton = event.target?.closest?.("[data-g4-smm-workflow-mode-v342]");
  if (workflowModeButton) {
    event.preventDefault();
    const ideaId = guruV185Text(workflowModeButton.dataset.g4SmmIdeaIdV299);
    const publicationId = guruV185Text(workflowModeButton.dataset.g4SmmPublicationIdV299);
    const { content, record: idea } = g4SmmContentRecordV299("idea", ideaId);
    const publication = g4SmmContentRecordV299("publication", publicationId).record;
    if (!idea || !publication || g4SmmPublicationForIdeaV324(idea, content)?.id !== publication.id) return;
    if (workflowModeButton.dataset.g4SmmWorkflowModeV342 === "edit") {
      g4SmmIdeaEditingIdsV330.add(ideaId);
      g4SmmPublicationEditingIdsV328.add(publicationId);
    } else {
      g4SmmIdeaEditingIdsV330.delete(ideaId);
      g4SmmPublicationEditingIdsV328.delete(publicationId);
      if (typeof guruPersistStateFast === "function") guruPersistStateFast({ quiet: true });
    }
    renderGate();
    g4SmmContentSystemRefreshV310();
    requestAnimationFrame(() => document.querySelector(
      `[data-g4-smm-idea-workflow-v324="${CSS.escape(ideaId)}"]`,
    )?.scrollIntoView({ behavior: "smooth", block: "nearest" }));
    return;
  }

  const ideaModeButton = event.target?.closest?.("[data-g4-smm-idea-mode-v330]");
  if (ideaModeButton) {
    event.preventDefault();
    const ideaId = guruV185Text(ideaModeButton.dataset.g4SmmIdeaIdV299);
    const { content, record: idea } = g4SmmContentRecordV299("idea", ideaId);
    if (!idea || !g4SmmPublicationForIdeaV324(idea, content)) return;
    if (ideaModeButton.dataset.g4SmmIdeaModeV330 === "edit") {
      g4SmmIdeaEditingIdsV330.add(ideaId);
    } else {
      g4SmmIdeaEditingIdsV330.delete(ideaId);
      if (typeof guruPersistStateFast === "function") guruPersistStateFast({ quiet: true });
    }
    renderGate();
    // Режим редактирования не меняет workspace, поэтому обычный кэш Gate
    // может вернуть прежнюю разметку. Принудительно обновляем только SMM-блок.
    g4SmmContentSystemRefreshV310();
    requestAnimationFrame(() => document.querySelector(
      `[data-g4-smm-idea-card-v299="${CSS.escape(ideaId)}"]`,
    )?.scrollIntoView({ behavior: "smooth", block: "nearest" }));
    return;
  }

  const publicationModeButton = event.target?.closest?.("[data-g4-smm-publication-mode-v328]");
  if (publicationModeButton) {
    event.preventDefault();
    const publicationId = guruV185Text(publicationModeButton.dataset.g4SmmPublicationIdV299);
    if (!g4SmmContentRecordV299("publication", publicationId).record) return;
    if (publicationModeButton.dataset.g4SmmPublicationModeV328 === "edit") {
      g4SmmPublicationEditingIdsV328.add(publicationId);
    } else {
      g4SmmPublicationEditingIdsV328.delete(publicationId);
      if (typeof guruPersistStateFast === "function") guruPersistStateFast({ quiet: true });
    }
    renderGate();
    // Режим редактирования не меняет workspace, поэтому обычный кэш Gate
    // может вернуть прежнюю разметку. Принудительно обновляем только SMM-блок.
    g4SmmContentSystemRefreshV310();
    requestAnimationFrame(() => document.querySelector(
      `[data-g4-smm-publication-card-v299="${CSS.escape(publicationId)}"]`,
    )?.scrollIntoView({ behavior: "smooth", block: "nearest" }));
    return;
  }

  const summaryFormatRow = event.target?.closest?.("[data-g4-smm-summary-format-focus-v346]");
  if (summaryFormatRow && !event.target.closest(".g4-promotion-control,a")) {
    const formatId = guruV185Text(summaryFormatRow.dataset.g4SmmSummaryFormatFocusV346);
    const formatRow = g4PlanDomV1().querySelector(`[data-g4-smm-format-row-v298="${CSS.escape(formatId)}"], [data-g4-promotion-row="${CSS.escape(formatId)}"]`);
    if (formatRow) {
      g4CompanyPromotionEnsureVisible(formatRow);
      const plan = formatRow.closest('details[data-g4-platform-v1="smm"][data-g4-platform-scope-v1="company"]');
      if (plan && !plan.open) plan.querySelector(":scope > summary").click();
      formatRow.scrollIntoView({ behavior: "smooth", block: "center" });
      formatRow.classList.add("is-focus-v346");
      setTimeout(() => formatRow.classList.remove("is-focus-v346"), 1400);
    }
    return;
  }

  const weekShift = event.target?.closest?.("[data-g4-smm-week-shift-v322]");
  const weekToday = event.target?.closest?.("[data-g4-smm-week-today-v322]");
  if (weekShift || weekToday) {
    event.preventDefault();
    const content = g4SmmContentEnsureV299();
    const start = weekToday
      ? g4SmmStartOfWeekV299(new Date())
      : g4SmmCalendarWeekStartV322(content);
    if (weekShift) start.setDate(start.getDate() + Number(weekShift.dataset.g4SmmWeekShiftV322 || 0));
    content.calendarWeekStart = g4SmmIsoDateV322(start);
    g4SmmContentTouchV299();
    if (typeof guruPersistStateFast === "function") guruPersistStateFast({ quiet: true });
    g4SmmPlanningRefreshV322();
    return;
  }

  const unscheduleButton = event.target?.closest?.("[data-g4-smm-calendar-unschedule-v322]");
  if (unscheduleButton) {
    event.preventDefault();
    const { record: idea } = g4SmmContentRecordV299(
      "idea",
      unscheduleButton.dataset.g4SmmCalendarUnscheduleV322,
    );
    if (!idea) return;
    idea.scheduledDate = "";
    g4SmmContentTouchV299(idea);
    if (typeof guruPersistStateFast === "function")
      guruPersistStateFast({ quiet: false, durable: true });
    g4SmmPlanningRefreshV322();
    return;
  }

  const companyControl = event.target?.closest?.(
    "[data-g4-smm-company-topic], [data-g4-smm-company-idea-add]",
  );
  if (companyControl) {
    if (activeGateId !== "gate-4" || companyControl.disabled || !els.contentArea.contains(companyControl)) return;
    const section = companyControl.closest("[data-g4-smm-company-direction]");
    const tr = companyControl.closest("[data-g4-smm-format-row-v298]");
    if (!g4PlanOwnerV1(section) || !tr) return;
    const direction = section.dataset.g4SmmCompanyDirection;
    const formatId = tr.dataset.g4SmmFormatRowV298;
    if (companyControl.hasAttribute("data-g4-smm-company-idea-add")) {
      void g4SmmOpenCompanyIdeaV1(direction, formatId);
      return;
    }
    const ui = g4SmmCompanyIdeaUi(direction);
    ui.rows ||= new Map();
    const topicId = companyControl.dataset.g4SmmCompanyTopic;
    if (ui.rows.get(formatId) === topicId) ui.rows.delete(formatId);
    else ui.rows.set(formatId, topicId);
    g4SmmSyncCompanyIdeaAction(section, g4SmmCompanyLiveMessage(direction)?.text);
    return;
  }

  const topicIdeaButton = event.target?.closest?.("[data-g4-smm-topic-idea-add-v345]");
  if (topicIdeaButton) {
    event.preventDefault();
    const selectedProduct = g4ProductPickSelected(state);
    const productId = guruV185Text(topicIdeaButton.dataset.g4SmmProductIdV345) ||
      (selectedProduct ? g4ProductPickKey(selectedProduct, state) : "");
    if (!productId) return;
    const strategy = g4SmmStrategyEnsureV298();
    const formatId = guruV185Text(topicIdeaButton.dataset.g4SmmFormatIdV345);
    const topicId = guruV185Text(topicIdeaButton.dataset.g4SmmTopicIdV345);
    const format = (strategy?.formats || []).find((row) => guruV185Text(row?.id) === formatId);
    if (!format || !g4SmmFormatTopicsV308(format, strategy).some((topic) =>
      guruV185Text(topic?.id) === topicId))
      return;
    const seed = { primaryTaskFormatId: formatId, topicId };
    const idea = g4SmmCreateIdeaV299(productId, seed);
    renderGate();
    requestAnimationFrame(() => document.querySelector(
      `[data-g4-smm-idea-card-v299="${CSS.escape(idea?.id || "")}"]`,
    )?.scrollIntoView({ behavior: "smooth", block: "center" }));
    return;
  }

  const addButton = event.target?.closest?.("[data-g4-smm-idea-add-v299]");
  if (addButton) {
    event.preventDefault();
    const selectedProduct = g4ProductPickSelected(state);
    const productId = selectedProduct
      ? g4ProductPickKey(selectedProduct, state)
      : "";
    if (!productId) return;
    const idea = g4SmmCreateIdeaV299(productId);
    renderGate();
    requestAnimationFrame(() => document.querySelector(
      `[data-g4-smm-idea-card-v299="${CSS.escape(idea?.id || "")}"]`,
    )?.scrollIntoView({ behavior: "smooth", block: "center" }));
    return;
  }

  const convertButton = event.target?.closest?.("[data-g4-smm-idea-convert-v299]");
  if (!convertButton) return;
  event.preventDefault();
  const { record: idea } = g4SmmContentRecordV299(
    "idea",
    convertButton.dataset.g4SmmIdeaConvertV299,
  );
  if (!idea) return;
  const publication = g4SmmPublicationFromIdeaV299(idea, { company: Boolean(convertButton.closest(G4_SMM_COMPANY_IDEA_CARD)) });
  renderGate();
  g4SmmContentSystemRefreshV310();
  requestAnimationFrame(() => document.querySelector(
    `[data-g4-smm-publication-card-v299="${CSS.escape(publication?.id || "")}"]`,
  )?.scrollIntoView({ behavior: "smooth", block: "start" }));
});

const G4_FUNNEL_STAGE_META_V294 = Object.freeze({
  aware: Object.freeze({ title: "Aware / узнал", order: 1 }),
  appeal: Object.freeze({ title: "Appeal / понравился", order: 2 }),
  ask: Object.freeze({ title: "Ask / изучает", order: 3 }),
  act: Object.freeze({ title: "Act / покупает", order: 4 }),
  advocate: Object.freeze({ title: "Advocate / рекомендует", order: 5 }),
});

/* Карточка остаётся одной сущностью. Все её строки располагаются вместе,
   а рабочие значения по-прежнему живут по card.id + row.key. */
const G4_FUNNEL_CARD_STAGE_V294 = Object.freeze({
  "card-148": "act",
  "card-151": "act",
  "card-152": "ask",
  "card-153": "ask",
  "card-154": "ask",
  "card-155": "ask",
  "card-156": "ask",
  "card-157": "ask",
  "card-158": "ask",
  "card-159": "ask",
  "card-160": "appeal",
  "card-161": "appeal",
  "card-162": "appeal",
  "card-163": "appeal",
  "card-164": "act",
  "card-165": "act",
  "card-166": "act",
  "card-167": "act",
  "card-168": "act",
  "card-169": "act",
});

/* Только подтверждённые смысловые связи. Отсутствие записи означает
   законно ручную строку: её поля status/result/link/comment не меняются. */
const G4_FUNNEL_ROW_SOURCES_V294 = Object.freeze({
  "card-151": Object.freeze({
    "crm_crm": Object.freeze(["crm"]),
    "выбрать_1_главное_действие_заявка_звонок_сообщение_заказ_бронирование": Object.freeze(["cta"]),
    "итоговый_результат_блока": Object.freeze(["cta"]),
  }),
  "card-152": Object.freeze({
    "формы_формы": Object.freeze(["forms"]),
    "проверить_что_на_странице_есть_оффер_для_кого_в_чем_польза_почему_доверять_примеры_кейсы_cta_контакты_форма": Object.freeze(["page"]),
    "итоговый_результат_блока": Object.freeze(["page"]),
  }),
  "card-153": Object.freeze({
    "проверить_порядок_блоков_проблема_задача_решение_выгоды_доверие_снятие_возражений_действие": Object.freeze(["page"]),
    "итоговый_результат_блока": Object.freeze(["page"]),
  }),
  "card-154": Object.freeze({
    "итоговый_результат_блока": Object.freeze(["page"]),
  }),
  "card-155": Object.freeze({
    "crm_crm": Object.freeze(["crm"]),
    "формы_формы": Object.freeze(["forms", "contacts"]),
    "итоговый_результат_блока": Object.freeze(["forms", "contacts", "crm"]),
  }),
  "card-156": Object.freeze({
    "pagespeed_insights_pagespeed_insights": Object.freeze(["mobile"]),
    "проверить_первый_экран_читаемость_текста_кнопки_формы_скорость_отступы_порядок_блоков": Object.freeze(["mobile", "page"]),
    "итоговый_результат_блока": Object.freeze(["mobile", "page"]),
  }),
  "card-157": Object.freeze({
    "яндекс_метрика_яндекс_метрика": Object.freeze(["analytics"]),
    "crm_crm": Object.freeze(["crm"]),
    "проверить_счетчик_цели_на_формы_клики_по_телефону_мессенджеры_thank_you_page_событие_отправки": Object.freeze(["analytics"]),
    "итоговый_результат_блока": Object.freeze(["analytics"]),
  }),
  "card-158": Object.freeze({
    "яндекс_директ_яндекс_директ": Object.freeze(["yandex_channel"]),
    "crm_crm": Object.freeze(["crm"]),
    "utm_utm": Object.freeze(["utm"]),
    "зафиксировать_единый_шаблон_меток_для_всех_кампаний_и_проверить_что_параметры_доходят_до_аналитики_crm": Object.freeze(["utm", "analytics", "crm"]),
  }),
  "card-159": Object.freeze({
    "crm_crm": Object.freeze(["crm"]),
    "проверить_путь_лида_форма_уведомление_crm_таблица_статус_продажа_отказ": Object.freeze(["forms", "crm"]),
    "итоговый_результат_блока": Object.freeze(["crm"]),
  }),
  "card-164": Object.freeze({
    "яндекс_директ_яндекс_директ": Object.freeze(["yandex_channel"]),
  }),
  "card-166": Object.freeze({
    "яндекс_директ_яндекс_директ": Object.freeze(["yandex_channel"]),
  }),
  "card-168": Object.freeze({
    "crm_crm": Object.freeze(["crm"]),
    "зафиксировать_кто_отвечает_как_быстро_отвечает_что_пишет_говорит_первым_сообщением_как_ставится_статус": Object.freeze(["crm"]),
    "итоговый_результат_блока": Object.freeze(["crm"]),
  }),
  "card-169": Object.freeze({
    "crm_crm": Object.freeze(["crm"]),
    "оффер": Object.freeze(["offer"]),
    "сегмент": Object.freeze(["segment"]),
    "страница": Object.freeze(["page"]),
    "формы": Object.freeze(["forms"]),
    "аналитика": Object.freeze(["analytics"]),
    "обработка_лида": Object.freeze(["crm"]),
  }),
});

const G4_FUNNEL_SOURCE_LABELS_V294 = Object.freeze({
  product: `${guruGateLabel("gate-0")} · выбранный продукт`,
  segment: `${guruGateLabel("gate-0")} · Сегмент`,
  positioning: `${guruGateLabel("gate-0")} · Позиционирование`,
  usp: `${guruGateLabel("gate-0")} · УТП`,
  offer: `${guruGateLabel("gate-0")} · Оффер`,
  price: `${guruGateLabel("gate-1")} · Карточка товара · Цена`,
  cta: `${guruGateLabel("gate-1")} · Карточка товара · Финальный CTA`,
  page: `${guruGateLabel("gate-1")} · Карточка товара`,
  forms: `${guruGateLabel("gate-2")} · Формы`,
  crm: `${guruGateLabel("gate-2")} · CRM и обработка лидов`,
  contacts: `${guruGateLabel("gate-0")} · Контакты`,
  mobile: `${guruGateLabel("gate-0")} · Мобильная версия`,
  analytics: `${guruGateLabel("gate-0")} · Яндекс Метрика`,
  utm: `${guruGateLabel("gate-0")} · UTM-разметка`,
  yandex_channel: `${guruGateLabel("gate-0")} · Яндекс Директ`,
});

const G4_FUNNEL_ENCODING_REPAIRS_V294 = Object.freeze([
  Object.freeze(["Пр��дукт", "Продукт"]),
  Object.freeze(["фо��мы", "формы"]),
  Object.freeze(["тел��фона", "телефона"]),
  Object.freeze(["на ��ыходе", "на выходе"]),
  Object.freeze(["объявлени��м", "объявлением"]),
  Object.freeze(["обработ��а", "обработка"]),
  Object.freeze(["н�� странице", "на странице"]),
  Object.freeze(["стра��ица", "страница"]),
  Object.freeze(["��разу", "сразу"]),
  Object.freeze(["объявл��ния", "объявления"]),
  Object.freeze(["стран��цы", "страницы"]),
  Object.freeze(["о��ъявление", "объявление"]),
  Object.freeze(["сай��", "сайт"]),
  Object.freeze(["б��оки", "блоки"]),
  Object.freeze(["Отв��чает", "Отвечает"]),
  Object.freeze(["пе��евод", "перевод"]),
]);

function g4FunnelRepairTextV294(value) {
  let next = String(value ?? "");
  G4_FUNNEL_ENCODING_REPAIRS_V294.forEach(([broken, fixed]) => {
    next = next.split(broken).join(fixed);
  });
  return g4FixBannerEncodingV522(next);
}

function g4FunnelRepairWorkspaceV294(workspace = state) {
  const cards = workspace?.gates
    ?.find((gate) => gate.id === "gate-4")
    ?.cards?.filter((card) => G4_FUNNEL_CARD_STAGE_V294[card.id]) || [];
  const before = {
    cards: cards.length,
    rows: cards.reduce(
      (sum, card) => sum + (Array.isArray(card.instructionRows) ? card.instructionRows.length : 0),
      0,
    ),
    campaigns: Object.keys(workspace?.gate4Production?.campaigns || {}).length,
  };
  const repaired = [];
  const repair = (owner, field) => {
    if (!owner || typeof owner[field] !== "string") return;
    const previous = owner[field];
    const next = g4FunnelRepairTextV294(previous);
    if (next === previous) return;
    owner[field] = next;
    repaired.push({ field, from: previous, to: next });
  };
  cards.forEach((card) => {
    repair(card, "title");
    repair(card, "instruction");
    (Array.isArray(card.instructionRows) ? card.instructionRows : []).forEach((row) => {
      ["element", "tool", "serviceLabel", "comment", "methodHint"].forEach((field) =>
        repair(row, field),
      );
    });
  });
  const after = {
    cards: cards.length,
    rows: cards.reduce(
      (sum, card) => sum + (Array.isArray(card.instructionRows) ? card.instructionRows.length : 0),
      0,
    ),
    campaigns: Object.keys(workspace?.gate4Production?.campaigns || {}).length,
  };
  if (workspace?.project) {
    const previousLog = workspace.project._gate4FunnelRestructureLogV294;
    if (
      repaired.length ||
      previousLog?.id !== G4_FUNNEL_READINESS_VERSION_V294 ||
      previousLog?.cardsAfter !== after.cards ||
      previousLog?.rowsAfter !== after.rows ||
      previousLog?.campaignsAfter !== after.campaigns
    ) workspace.project._gate4FunnelRestructureLogV294 = {
      id: G4_FUNNEL_READINESS_VERSION_V294,
      status: "completed",
      cardsBefore: before.cards,
      cardsAfter: after.cards,
      rowsBefore: before.rows,
      rowsAfter: after.rows,
      campaignsBefore: before.campaigns,
      campaignsAfter: after.campaigns,
      deletedCards: 0,
      deletedRows: 0,
      deletedCampaigns: 0,
      repairedEncoding: repaired.length,
      updatedAt: new Date().toISOString(),
    };
  }
  return { before, after, repaired };
}

const __g4FunnelPrevMigrateWorkspaceV294 = migrateWorkspace;
migrateWorkspace = function (workspace, projectId) {
  const migrated = __g4FunnelPrevMigrateWorkspaceV294(workspace, projectId);
  g4FunnelRepairWorkspaceV294(migrated);
  return migrated;
};

const __g4FunnelPrevFreshWorkspaceV294 = createFreshWorkspace;
createFreshWorkspace = function (meta) {
  const workspace = __g4FunnelPrevFreshWorkspaceV294(meta);
  g4FunnelRepairWorkspaceV294(workspace);
  return workspace;
};

function g4FunnelReadinessStageV294(cardId) {
  return G4_FUNNEL_CARD_STAGE_V294[cardId] || "outside";
}

function g4FunnelReadinessRowTokensV294(card, row) {
  return G4_FUNNEL_ROW_SOURCES_V294[card?.id]?.[row?.key] || [];
}

function g4FunnelSourceStatusV294(value, fallback = "") {
  const canonical = guruCanonStatus(fallback);
  if (guruStatusIsBad(canonical)) return "problem";
  if (guruStatusIsOk(canonical)) return "ready";
  if (canonical || g3ExecutionHasMeaningfulValueV282(value)) return "in_progress";
  return "not_started";
}

function g4FunnelGate0RowSourceV294(snapshot, collection, name, label) {
  const gate = state?.gates?.find((item) => item.id === "gate-0");
  const card = gate?.cards?.find(isMegaMarketingCard) || null;
  const marketing = card?.megaMarketing || {};
  const rows = collection === "fundamental"
    ? marketing.platformV2?.fundamental || []
    : collection === "channels"
      ? marketing.channels || []
      : marketing.infra || [];
  const index = rows.findIndex((row) => {
    if (collection !== "channels") return guruV185Text(row?.name) === name;
    return new RegExp(name, "i").test(
      g3AutoJoin([row?.channel, row?.platform, row?.type], " "),
    );
  });
  const row = index >= 0 ? rows[index] : null;
  const statusLabel = row && guruStatusIsSet(row.status)
    ? guruStatusLabel(row.status)
    : "";
  const value = row
    ? g3AutoJoin(
        collection === "channels"
          ? [row.channel, row.platform, row.type, statusLabel]
          : [row.url, row.comment, row.hint, statusLabel],
        " · ",
      )
    : "";
  return {
    token: label,
    label: G4_FUNNEL_SOURCE_LABELS_V294[label],
    status: row ? g4FunnelSourceStatusV294(value, row.status) : "not_started",
    value,
    target: card
      ? {
          gateId: "gate-0",
          kind: "gate0-readiness-row-v294",
          productId: snapshot.product.id,
          cardId: card.id,
          collection,
          index: Math.max(index, 0),
        }
      : null,
  };
}

function g4FunnelGate2SourceV294(snapshot, resolver, label) {
  const ids = resolver === "forms"
    ? ["card-92"]
    : ["card-122", "card-123", "card-124", "card-126"];
  const gate = state?.gates?.find((item) => item.id === "gate-2");
  const cards = ids
    .map((id) => gate?.cards?.find((card) => card.id === id))
    .filter(Boolean);
  /* Не вызываем g2CardStatus: его законный fallback L может читать эту
     же readiness-карточку Gate 4. Берём только независимые ветки M/F/I/G1,
     чтобы автоматизация не образовывала цикл Gate 4 → Gate 2 → Gate 4. */
  const independentStatus = (card) => {
    const manual = guruV185Text(card?.fields?.g2Check);
    if (manual) return g4FunnelSourceStatusV294("", manual);
    const rule = G2_SYNC_RULES.find((candidate) => {
      candidate.match.lastIndex = 0;
      return candidate.match.test(String(card?.title || ""));
    }) || {};
    const gate0 = g2Gate0Item(rule);
    if (gate0?.status) return g4FunnelSourceStatusV294("", gate0.status);
    const gate1 = rule.g1 ? g2FindGateCard("gate-1", rule.g1) : null;
    if (gate1?.status && gate1.status !== "not_started")
      return gate1.status === "ready"
        ? "ready"
        : gate1.status === "problem"
          ? "problem"
          : "in_progress";
    return "not_started";
  };
  const statuses = cards.map(independentStatus);
  const status = statuses.some((item) => item === "problem")
    ? "problem"
    : statuses.some((item) => item === "ready")
      ? "ready"
      : statuses.some((item) => item === "in_progress")
        ? "in_progress"
        : "not_started";
  const values = cards.map((card, index) =>
    `${card.title}: ${STATUS_LABELS[statuses[index]] || statuses[index]}`,
  );
  return {
    token: label,
    label: G4_FUNNEL_SOURCE_LABELS_V294[label],
    status,
    value: values.join(" · "),
    target: cards[0]
      ? { gateId: "gate-2", kind: "gate2-card", productId: snapshot.product.id, cardId: cards[0].id }
      : null,
  };
}

function g4FunnelScopedSourceV294(snapshot, field, token) {
  const resolved = snapshot.scoped?.[field] || {};
  return {
    token,
    label: G4_FUNNEL_SOURCE_LABELS_V294[token],
    status: g4FunnelSourceStatusV294(resolved.value),
    value: guruV185Text(resolved.value),
    target: g3ProductJourneyScopedTarget(snapshot, field),
  };
}

function g4FunnelPrimitiveSourceV294(token, snapshot) {
  if (token === "product")
    return {
      token,
      label: G4_FUNNEL_SOURCE_LABELS_V294[token],
      status: snapshot.product?.id ? "ready" : "not_started",
      value: snapshot.product?.name || "",
      target: {
        gateId: "gate-0",
        kind: "gate0-scoped",
        productId: snapshot.product.id,
        field: "offers",
        scope: "product",
      },
    };
  if (token === "segment") return g4FunnelScopedSourceV294(snapshot, "segments", token);
  if (token === "positioning") return g4FunnelScopedSourceV294(snapshot, "positioning", token);
  if (token === "usp") return g4FunnelScopedSourceV294(snapshot, "usp", token);
  if (token === "offer") return g4FunnelScopedSourceV294(snapshot, "offers", token);
  if (token === "price") {
    const value = guruV185Text(snapshot.page?.row?.contextFields?.productPrice);
    return {
      token,
      label: G4_FUNNEL_SOURCE_LABELS_V294[token],
      status: g4FunnelSourceStatusV294(value),
      value,
      target: g3ProductJourneyPageTarget(snapshot, {
        contextKey: "productPrice",
        sectionKey: "productHeroV253",
      }),
    };
  }
  if (token === "cta") {
    const resolved = g3ExecutionResolveV282({ resolver: "cta" }, snapshot);
    return {
      token,
      label: G4_FUNNEL_SOURCE_LABELS_V294[token],
      status: resolved.status,
      value: snapshot.cta,
      target: resolved.target,
    };
  }
  if (token === "page") {
    const resolved = g3ExecutionResolveV282({ resolver: "product_card" }, snapshot);
    return {
      token,
      label: G4_FUNNEL_SOURCE_LABELS_V294[token],
      status: resolved.status,
      value: g3AutoJoin([snapshot.landing, snapshot.cardSummary], " · "),
      target: resolved.target,
    };
  }
  if (token === "forms") return g4FunnelGate2SourceV294(snapshot, "forms", token);
  if (token === "crm") return g4FunnelGate2SourceV294(snapshot, "crm", token);
  if (token === "contacts")
    return g4FunnelGate0RowSourceV294(snapshot, "fundamental", "Контакты (телефон, адрес, мессенджер)", token);
  if (token === "mobile")
    return g4FunnelGate0RowSourceV294(snapshot, "fundamental", "Мобильная версия", token);
  if (token === "analytics")
    return g4FunnelGate0RowSourceV294(snapshot, "infra", "Яндекс Метрика", token);
  if (token === "utm")
    return g4FunnelGate0RowSourceV294(snapshot, "infra", "UTM-разметка", token);
  if (token === "yandex_channel")
    return g4FunnelGate0RowSourceV294(snapshot, "channels", "яндекс.*директ", token);
  return {
    token,
    label: G4_FUNNEL_SOURCE_LABELS_V294[token] || token,
    status: "not_started",
    value: "",
    target: null,
  };
}

function g4FunnelRowSourceV294(card, row, snapshot) {
  const tokens = g4FunnelReadinessRowTokensV294(card, row);
  if (!tokens.length) return null;
  const sources = tokens.map((token) => g4FunnelPrimitiveSourceV294(token, snapshot));
  const statuses = sources.map((source) => source.status);
  const status = statuses.some((item) => item === "problem")
    ? "problem"
    : statuses.every((item) => item === "ready")
      ? "ready"
      : statuses.some((item) => item === "ready" || item === "in_progress")
        ? "in_progress"
        : "not_started";
  return {
    tokens,
    sources,
    status,
    value: sources
      .filter((source) => guruV185Text(source.value))
      .map((source) => `${source.label.replace(/^Gate [0-3] · /, "")}: ${source.value}`)
      .join(" · "),
  };
}

function g4FunnelSourceLinksHtmlV294(source) {
  const seen = new Set();
  return source.sources
    .filter((item) => item.target)
    .map((item) => {
      const key = JSON.stringify(item.target);
      if (seen.has(key)) return "";
      seen.add(key);
      return `<a class="small-btn g4-funnel-source-v294" href="${escapeAttr(
        g3ExecutionHrefV282(item.target),
      )}" data-g3-execution-target-v282="${escapeAttr(key)}">Открыть · ${escapeHtml(
        item.label.replace(/^Gate [0-3] · /, ""),
      )}</a>`;
    })
    .join("");
}

function g4FunnelManualRowHtmlV294(card, row, product) {
  const values =
    g4ReadinessProductRowV225(product.id, card.id, row.key, state) || {};
  const attrs = `data-g4-readiness-product-id="${escapeAttr(product.id)}" data-g4-readiness-card-id="${escapeAttr(card.id)}" data-g4-readiness-row-key="${escapeAttr(row.key)}"`;
  return `<tr class="g4-funnel-readiness-row-v294 is-manual" data-g4-readiness-row-key-view="${escapeAttr(row.key)}" data-g4-funnel-row-mode-v294="manual">
    <td data-label="Элемент"><strong>${escapeHtml(row.element || "")}</strong>${row.methodHint ? `<small class="g4-readiness-method-hint">Методическая подсказка: ${escapeHtml(row.methodHint)}</small>` : ""}</td>
    <td data-label="Сервис">${g4ReadinessServiceHtmlV225(row)}</td>
    <td data-label="Ссылка / отчёт"><input ${attrs} data-g4-readiness-row-field="link" value="${escapeAttr(values.link || "")}" placeholder="ссылка, если нужна" /></td>
    <td data-label="Статус"><select ${attrs} data-g4-readiness-row-field="status">${instructionStatusOptionsHtml(values.status || "")}</select></td>
    <td data-label="Результат"><input ${attrs} data-g4-readiness-row-field="result" value="${escapeAttr(values.result || "")}" placeholder="результат проверки" /></td>
    <td data-label="Комментарий"><input ${attrs} data-g4-readiness-row-field="comment" value="${escapeAttr(values.comment || "")}" placeholder="краткое уточнение" /></td>
  </tr>`;
}

function g4FunnelAutoRowHtmlV294(card, row, product, source) {
  const label = STATUS_LABELS[source.status] || source.status;
  const sourceNames = source.sources.map((item) => item.label).join(" · ");
  return `<tr class="g4-funnel-readiness-row-v294 is-automatic" data-g4-readiness-row-key-view="${escapeAttr(row.key)}" data-g4-funnel-row-mode-v294="automatic" data-g4-funnel-source-v294="${escapeAttr(source.tokens.join(","))}">
    <td data-label="Элемент"><strong>${escapeHtml(row.element || "")}</strong>${row.methodHint ? `<small class="g4-readiness-method-hint">Методическая подсказка: ${escapeHtml(row.methodHint)}</small>` : ""}</td>
    <td data-label="Источник"><span class="g4-funnel-source-label-v294">${escapeHtml(sourceNames)}</span></td>
    <td data-label="Открыть источник"><div class="g4-funnel-source-links-v294">${g4FunnelSourceLinksHtmlV294(source)}</div></td>
    <td data-label="Статус"><span class="status-pill status-${escapeAttr(source.status)}">${escapeHtml(label)}</span><small class="g4-funnel-auto-note-v294">автоматически</small></td>
    <td data-label="Живое значение"><span class="g4-funnel-live-value-v294">${escapeHtml(source.value || "Источник пока не заполнен")}</span></td>
    <td data-label="Режим"><span class="g4-funnel-auto-note-v294">Читается из источника; сохранённые ручные поля не удалены.</span></td>
  </tr>`;
}

function g4FunnelCardStatusV294(card, product, snapshot) {
  const rows = g4ReadinessTemplateRowsV225(card);
  const statuses = rows.map((row) => {
    const source = g4FunnelRowSourceV294(card, row, snapshot);
    if (source) return source.status;
    const values =
      g4ReadinessProductRowV225(product.id, card.id, row.key, state) || {};
    const target = field => ({
      selector: `[data-g4-readiness-product-id="${CSS.escape(product.id)}"][data-g4-readiness-card-id="${CSS.escape(card.id)}"][data-g4-readiness-row-key="${CSS.escape(row.key)}"][data-g4-readiness-row-field="${field}"]`,
      label: `${row.element}: ${field === "status" ? "Статус" : "Результат"}`,
      group: { key: `${card.id}-${field}`, label: `${field === "status" ? "Статус" : "Результат"}: не заполнено`, row: row.key, total: rows.length },
    });
    const checked = guruReadinessValue(guruStatusIsOk(values.status), target("status"));
    const result = guruReadinessValue(guruV185Text(values.result), target("result"));
    if (!g4ReadinessRowHasValueV225(values)) return "not_started";
    if (guruStatusIsBad(values.status)) return "problem";
    if (checked && result) return "ready";
    return "in_progress";
  });
  if (statuses.some((status) => status === "problem")) return "problem";
  if (statuses.length && statuses.every((status) => status === "ready")) return "ready";
  if (statuses.some((status) => status === "ready" || status === "in_progress"))
    return "in_progress";
  return "not_started";
}

function g4FunnelReadinessCardHtmlV294(card, product, snapshot) {
  const rows = g4ReadinessTemplateRowsV225(card);
  const sources = rows.map((row) => g4FunnelRowSourceV294(card, row, snapshot));
  const automatic = sources.filter(Boolean).length;
  const status = g4FunnelCardStatusV294(card, product, snapshot);
  const stage = g4FunnelReadinessStageV294(card.id);
  return `<details class="g1-card g4-readiness-card-v225 g4-funnel-readiness-card-v294 g4-readiness-state-${status}" data-g4-readiness-card="${escapeAttr(card.id)}" data-g4-funnel-card-stage-v294="${escapeAttr(stage)}" data-ui-keeper-key="g4-readiness-${escapeAttr(product.id)}-${escapeAttr(card.id)}">
    <summary class="g1-card-header g4-readiness-card-head-v225">
      <span class="g1-section-left g4-readiness-card-title-v225"><strong class="g1-card-title">${escapeHtml(card.title)}</strong><small class="g1-section-progress">${rows.length} строк · ${automatic} автоматически · ${rows.length - automatic} вручную</small></span>
      <span class="status-pill status-${status}" data-g4-readiness-status="${escapeAttr(card.id)}">${escapeHtml(STATUS_LABELS[status] || status)}</span>
      <span class="g4-readiness-toggle-v225">Открыть</span>
    </summary>
    <div class="g1-card-body g4-readiness-card-body-v225">
      ${card.instruction ? `<details class="instruction-toggle g4-readiness-instruction-v225"><summary>Показать инструкцию</summary><div class="instruction-text">${escapeHtml(card.instruction)}</div></details>` : ""}
      <div class="g4-readiness-table-wrap"><table class="mini-table typed-table g4-readiness-table g4-funnel-readiness-table-v294">
        <thead><tr><th>Элемент</th><th>Источник / сервис</th><th>Ссылка / отчёт</th><th>Статус</th><th>Результат</th><th>Комментарий / режим</th></tr></thead>
        <tbody>${rows.map((row, index) => sources[index]
          ? g4FunnelAutoRowHtmlV294(card, row, product, sources[index])
          : g4FunnelManualRowHtmlV294(card, row, product)).join("")}</tbody>
      </table></div>
    </div>
  </details>`;
}

function g4FunnelReadinessCardsForStageV294(cards, stageKey) {
  return cards.filter((card) => g4FunnelReadinessStageV294(card.id) === stageKey);
}

function g4FunnelChannelFallbackStageV294(channel) {
  const label = g4LaunchChannelLabel(channel);
  if (channel.launchType === "media") return "aware";
  if (channel.launchType === "smm") return /контент/i.test(label) ? "appeal" : "aware";
  if (channel.launchType === "search") return "ask";
  return "act";
}

function g4FunnelChannelMatchesMapItemV294(item, channel) {
  if (g4Gate3MapChannelMatchesV290(item, channel)) return true;
  const label = g4LaunchChannelLabel(channel);
  if (item?.resolver === "seo")
    return /seo|карты|business|maps/i.test(label);
  if (
    (item?.resolver === "media_campaign" || item?.resolver === "media_creatives") &&
    /мастер\s+кампан/i.test(label)
  )
    return true;
  return false;
}

function g4FunnelChannelPlacementV294(model, channels) {
  const byKey = new Map();
  const itemChannels = new Map();
  const items = [];
  let changed = false;
  (model?.stageOrder || []).forEach((stageKey) => {
    const stage = model.stages?.[stageKey];
    (stage?.groups || []).forEach((group) =>
      (group.items || []).forEach((item) => {
        items.push({ item, stageKey });
        const binding = g3Gate4EnsureChannelBindingsV290(item, channels);
        changed = changed || binding.changed;
        binding.channels.forEach((channel) => {
          if (!byKey.has(channel.key)) byKey.set(channel.key, stageKey);
        });
      }),
    );
  });
  channels.forEach((channel) => {
    if (byKey.has(channel.key)) return;
    const matches = items.filter(({ item }) =>
      g4FunnelChannelMatchesMapItemV294(item, channel),
    );
    matches.forEach(({ item }) => {
      item.channelKeys = [...new Set([...(item.channelKeys || []), channel.key])];
      changed = true;
    });
    if (matches.length) byKey.set(channel.key, matches[0].stageKey);
    else byKey.set(channel.key, g4FunnelChannelFallbackStageV294(channel));
  });
  const knownKeys = new Set(channels.map((channel) => channel.key));
  items.forEach(({ item }) => {
    const keys = (item.channelKeys || []).filter((key) => knownKeys.has(key));
    if (!keys.length) return;
    itemChannels.set(
      item.instanceId,
      channels.filter((channel) => keys.includes(channel.key)),
    );
  });
  const boundKeys = new Set(
    [...itemChannels.values()].flat().map((channel) => channel.key),
  );
  return { byKey, itemChannels, boundKeys, changed };
}

function g4FunnelSyntheticChannelItemV294(channel, stageKey) {
  return g3Gate4NormalizeItemV290(
    {
      id: `channel-${channel.key}`,
      instanceId: `g4-funnel-channel-${channel.key}`,
      label: g4LaunchChannelLabel(channel),
      resolver: "channel",
    },
    stageKey,
  );
}

function g4FunnelOrphanCampaignChannelV294(productId, stateKey) {
  const prefix = `${normalizeAspectKey(productId)}_`;
  const channelKey = stateKey.startsWith(prefix)
    ? stateKey.slice(prefix.length)
    : stateKey;
  return {
    key: channelKey,
    channel: "Сохранённая кампания вне текущей карты",
    platform: "Историческая запись",
    type: channelKey.replaceAll("_", " "),
    materials: "Данные сохранены без удаления; требуется отдельное решение.",
    launchType: "other",
  };
}

function g4FunnelReadinessGroupHtmlV294(stageKey, cards, product, snapshot) {
  if (!cards.length) return "";
  const rows = cards.reduce(
    (sum, card) => sum + g4ReadinessTemplateRowsV225(card).length,
    0,
  );
  return `<div class="g4-funnel-readiness-group-v294" data-g4-funnel-readiness-stage-v294="${escapeAttr(stageKey)}">
    <div class="g4-map-group-head-v290"><h4>Проверки и основа реализации</h4><span>${cards.length} карточек · ${rows} строк</span></div>
    <div class="g4-map-list-v290">${cards.map((card) =>
      g4FunnelReadinessCardHtmlV294(card, product, snapshot)).join("")}</div>
  </div>`;
}

function g4FunnelStageHtmlV294(context, model, stage, stageIndex, cards, placement) {
  const mediaChannels = g4AwareMediaChannelsV522(context.channels);
  const mediaKeys = new Set(mediaChannels.map((channel) => channel.key));
  const stageChannels = context.channels.filter((channel) =>
    placement.byKey.get(channel.key) === stage.key &&
    (stage.key !== "aware" || channel.launchType === "smm" ||
      mediaKeys.has(channel.key)),
  );
  const fallbackChannels = stageChannels.filter(
    (channel) => !placement.boundKeys.has(channel.key),
  );
  const bannerItems = stage.key === "aware" ? g4AwareBannerItemsV522(stage) : [];
  const visibleGroups = stage.key === "aware"
    ? g4AwareVisibleGroupsV522(stage.groups)
    : stage.groups || [];
  const groups = visibleGroups.map((group) =>
    `<div class="g4-map-group-v290" data-g4-map-group-v290="${escapeAttr(group.id)}">
      <div class="g4-map-group-head-v290"><h4>${escapeHtml(group.title)}</h4><span>${group.items.length}</span></div>
      <div class="g4-map-list-v290">${group.items.map((item) => {
        const boundChannels = placement.itemChannels.get(item.instanceId);
        const toolOptions = stage.key === "aware" &&
          item.resolver === "media_campaign"
          ? {
              awareMedia: true,
              channels: mediaChannels,
              bannerItems,
            }
          : boundChannels?.length
            ? { channels: boundChannels }
            : {};
        if (!context.smmStrategyRendered && item.id === "smm_seeding") {
          toolOptions.afterTitleHtml = g4SmmStrategyHtmlV298(context.product);
          context.smmStrategyRendered = true;
        }
        return g4Gate3MapToolHtmlV290(
          context,
          item,
          toolOptions,
        );
      }).join("") || '<div class="g1-empty">В этой группе пока нет инструментов.</div>'}</div>
    </div>`,
  ).join("");
  const fallback = fallbackChannels.length
    ? `<div class="g4-map-group-v290" data-g4-funnel-channel-group-v294="${escapeAttr(stage.key)}"><div class="g4-map-group-head-v290"><h4>Каналы кампаний</h4><span>${fallbackChannels.length}</span></div><div class="g4-map-list-v290">${fallbackChannels.map((channel) =>
        g4Gate3MapToolHtmlV290(
          context,
          g4FunnelSyntheticChannelItemV294(channel, stage.key),
          { channels: [channel] },
        )).join("")}</div></div>`
    : "";
  return `<section class="g4-map-stage-v290 g4-funnel-stage-v294" data-g4-map-stage-v290="${escapeAttr(stage.key)}">
    <header><span>${stageIndex + 1}</span><h3>${escapeHtml(stage.title)}</h3><small>${cards.length} карточек · ${stageChannels.length} каналов</small></header>
    ${g3ProductJourneyStageExplanationHtmlV296(stage.key, "gate4")}
    ${g4FunnelReadinessGroupHtmlV294(stage.key, cards, context.product, context.snapshot)}
    ${groups}${fallback}
  </section>`;
}

function g4FunnelMapHtmlV294(product, channels, campaigns) {
  g4FunnelRepairWorkspaceV294(state);
  channels.forEach(g4RepairBannerFieldsV522);
  Object.values(campaigns || {}).forEach(g4RepairBannerFieldsV522);
  const productId = g4ProductPickKey(product);
  const model = g3Gate4StructureForProductV290(productId);
  const snapshot = g3ProductJourneySnapshot(product);
  const cards = g4ReadinessAllCardsV225(state);
  const placement = g4FunnelChannelPlacementV294(model, channels);
  const context = {
    product,
    productId,
    snapshot,
    channels,
    campaigns,
    renderedCampaigns: new Set(),
    renderedImplementations: new Set(),
    smmStrategyRendered: false,
    bindingsChanged: placement.changed,
  };
  const stages = (model.stageOrder || [])
    .map((stageKey) => model.stages?.[stageKey])
    .filter(Boolean);
  const active = stages.map((stage, index) =>
    g4FunnelStageHtmlV294(
      context,
      model,
      stage,
      index,
      g4FunnelReadinessCardsForStageV294(cards, stage.key),
      placement,
    ),
  ).join("");

  const aware = model.stages?.aware;
  const visibleAwareIds = new Set(g4AwareVisibleGroupsV522(aware?.groups)
    .flatMap((group) => group.items.map((item) => item.instanceId)));
  const bannerItems = g4AwareBannerItemsV522(aware);
  const bannerIds = new Set(bannerItems.map((item) => item.instanceId));
  bannerItems.forEach((item) => {
    if (item.implementationId && channels.some((channel) =>
      g4AwareMediaChannelV522(channel) &&
      (!item.channelKeys?.length || item.channelKeys.includes(channel.key))))
      context.renderedImplementations.add(item.implementationId);
  });
  const hiddenAware = (aware?.groups || [])
    .flatMap((group) => group.items || [])
    .filter((item) => !visibleAwareIds.has(item.instanceId) &&
      !bannerIds.has(item.instanceId));
  const outsideRows = [...(model.outside || []), ...hiddenAware].map((item) =>
    g4Gate3MapToolHtmlV290(context, item, {
      outside: true,
      restorable: (model.outside || []).includes(item),
      channels: hiddenAware.includes(item) ? [] : undefined,
    }),
  );
  Object.entries(campaigns || {}).forEach(([stateKey, campaign]) => {
    if (
      guruV185Text(campaign?.product) !== productId ||
      context.renderedCampaigns.has(stateKey)
    )
      return;
    const channel = g4FunnelOrphanCampaignChannelV294(productId, stateKey);
    if (g4CampaignStateKey(productId, channel.key) !== stateKey) return;
    const synthetic = g3Gate4NormalizeItemV290(
      {
        id: `orphan-campaign-${channel.key}`,
        instanceId: `outside-campaign-${channel.key}`,
        label: g4LaunchChannelLabel(channel),
        resolver: "channel",
      },
      "outside",
    );
    outsideRows.push(
      g4Gate3MapToolHtmlV290(context, synthetic, {
        outside: true,
        channels: [channel],
      }),
    );
  });
  g3Gate4EnsureImplementationIdsV290().forEach((implementation) => {
    if (context.renderedImplementations.has(implementation.id)) return;
    const synthetic = g3Gate4NormalizeItemV290(
      {
        id: `implementation-${implementation.id}`,
        instanceId: `outside-implementation-${implementation.id}`,
        label: implementation.channel || implementation.name || "Реализация",
        resolver: "implementation",
        implementationId: implementation.id,
      },
      "outside",
    );
    outsideRows.push(
      g4Gate3MapToolHtmlV290(context, synthetic, { outside: true }),
    );
  });
  if (context.bindingsChanged) g3Gate4ScheduleBindingSaveV290();
  return `<div class="g4-map-v290 g4-funnel-map-v294" data-g4-map-product-v290="${escapeAttr(productId)}" data-g4-funnel-version-v294="${G4_FUNNEL_READINESS_VERSION_V294}">
    ${active}
    ${outsideRows.length ? `<details class="g4-map-outside-v290"><summary>Вне текущей карты · ${outsideRows.length}</summary><div class="g4-map-list-v290">${outsideRows.join("")}</div></details>` : ""}
  </div>`;
}

g4CampaignLaunchCenterHtml = function (options = {}) {
  const products = g4ProductPickProducts();
  const product = g4ProductPickSelected();
  const picker = options.omitPicker
    ? ""
    : g4ProductPickPickerHtml(products, product);
  if (!products.length)
    return `${picker}<div class="g3-product-journey-empty"><strong>Нет продуктов или услуг</strong><span>Сначала добавьте позицию в ${guruGateLabel("gate-0")}.</span></div>`;
  if (!product)
    return `${picker}<div class="g3-product-journey-empty"><strong>Продукт не выбран</strong></div>`;
  const channels = g4LaunchChannels();
  const campaigns = g4EnsureLaunchCampaigns();
  return `<div class="g1-route">${picker}${g4FunnelMapHtmlV294(product, channels, campaigns)}</div>`;
};

/* Живой статус используется не только в Gate 4, но и всеми уже
   существующими потребителями readinessV225 (например, Gate 2). */
const __g4FunnelPrevCardStatusV294 = g4ReadinessCardStatusV225;
g4ReadinessCardStatusV225 = function (card, productId = "", workspace = state) {
  if (workspace !== state || !card || !G4_FUNNEL_CARD_STAGE_V294[card.id])
    return __g4FunnelPrevCardStatusV294(card, productId, workspace);
  const product = guruV194Product(productId, workspace);
  if (!product) return __g4FunnelPrevCardStatusV294(card, productId, workspace);
  return g4FunnelCardStatusV294(card, product, g3ProductJourneySnapshot(product));
};

const __g4FunnelPrevPrepareSourceV294 = g3ProductJourneyPrepareSource;
g3ProductJourneyPrepareSource = function (target) {
  __g4FunnelPrevPrepareSourceV294(target);
  if (target?.kind !== "gate0-readiness-row-v294") return;
  const product = guruV194Product(target.productId, state);
  if (product) {
    const ui = guruV194Ui(state);
    ui.selectedCategoryId = guruV185Text(product.categoryId) || "__uncategorized__";
    ui.selectedProductId = product.id;
  }
  state._gate0Open = state._gate0Open || {};
  if (target.cardId) state._gate0Open[target.cardId] = true;
};

const __g4FunnelPrevFindSourceV294 = g3ProductJourneyFindSource;
g3ProductJourneyFindSource = function (target) {
  const previous = __g4FunnelPrevFindSourceV294(target);
  if (previous || target?.kind !== "gate0-readiness-row-v294") return previous;
  const esc = (value) => CSS.escape(String(value ?? ""));
  const index = Number.isFinite(Number(target.index)) ? Number(target.index) : 0;
  const selector = target.collection === "fundamental"
    ? `[data-mega-card="${esc(target.cardId)}"][data-mega-pv2="fundamental"][data-mega-idx="${index}"][data-mega-field="status"]`
    : `[data-mega-card="${esc(target.cardId)}"][data-mega-section="${esc(target.collection)}"][data-mega-idx="${index}"][data-mega-field="status"]`;
  return document.querySelector(selector) || document.querySelector(
    `[data-card-row="${esc(target.cardId)}"]`,
  );
};

function g4FunnelReadinessAuditV294(product = g4ProductPickSelected()) {
  if (!product) return null;
  const cards = g4ReadinessAllCardsV225(state);
  const channels = g4LaunchChannels();
  const storedCampaigns = Object.entries(state?.gate4Production?.campaigns || {})
    .filter(([, campaign]) => guruV185Text(campaign?.product) === product.id);
  const model = g3Gate4StructureForProductV290(product.id);
  const placement = g4FunnelChannelPlacementV294(model, channels);
  const snapshot = g3ProductJourneySnapshot(product);
  const broken = [];
  const scan = (kind, id, value) => {
    if (/\uFFFD|Ã|Â|Ð|Ñ|â€|ðŸ/.test(String(value || "")))
      broken.push({ kind, id, value: String(value || "") });
  };
  cards.forEach((card) => {
    scan("card", card.id, card.title);
    scan("instruction", card.id, card.instruction);
    g4ReadinessTemplateRowsV225(card).forEach((row) => {
      ["element", "tool", "serviceLabel", "comment", "methodHint"].forEach((field) =>
        scan(`row.${field}`, `${card.id}/${row.key}`, row[field]),
      );
    });
  });
  return {
    version: G4_FUNNEL_READINESS_VERSION_V294,
    product: { id: product.id, name: product.name },
    counts: {
      cards: cards.length,
      rows: cards.reduce((sum, card) => sum + g4ReadinessTemplateRowsV225(card).length, 0),
      channels: channels.length,
      automaticRows: cards.reduce((sum, card) => sum + g4ReadinessTemplateRowsV225(card).filter((row) => g4FunnelReadinessRowTokensV294(card, row).length).length, 0),
      storedCampaigns: storedCampaigns.length,
      campaignsOutsideCurrentMap: storedCampaigns.filter(
        ([stateKey]) => !channels.some(
          (channel) => g4CampaignStateKey(product.id, channel.key) === stateKey,
        ),
      ).length,
    },
    cards: cards.map((card) => ({
      id: card.id,
      title: card.title,
      stage: g4FunnelReadinessStageV294(card.id),
      rows: g4ReadinessTemplateRowsV225(card).map((row) => {
        const source = g4FunnelRowSourceV294(card, row, snapshot);
        return {
          key: row.key,
          element: row.element,
          mode: source ? "automatic" : "manual",
          source: source ? source.sources.map((item) => item.label) : [],
          status: source?.status || "manual",
        };
      }),
    })),
    channels: channels.map((channel) => ({
      key: channel.key,
      label: g4LaunchChannelLabel(channel),
      stage: placement.byKey.get(channel.key),
      source: `${guruGateLabel("gate-0")} · Каналы → gate4Production.campaigns[product_id/channel_key]`,
    })),
    brokenEncoding: broken,
    deletions: { cards: 0, rows: 0, channels: 0, fields: 0 },
  };
}

/* ================================================================
   v2.3.235 — «Вне воронки — предусловие» выведено из рабочего UI.

   card-147/149/150 остаются в исходной схеме workspace, чтобы старые
   экспорты не теряли методику. Любые ранее введённые рабочие значения
   дополнительно архивируются здесь и исключаются из прогресса,
   readiness-диагностики и рендера воронки.
   ================================================================ */
const G4_PREREQUISITE_RETIREMENT_V468 =
  "gate4-prerequisite-retirement-v468";

function g4PrerequisiteCloneV468(value) {
  if (value === undefined) return undefined;
  return JSON.parse(JSON.stringify(value));
}

function g4PrerequisiteHasStoredValueV468(value) {
  if (Array.isArray(value))
    return value.some((item) => g4PrerequisiteHasStoredValueV468(item));
  if (value && typeof value === "object")
    return Object.values(value).some((item) =>
      g4PrerequisiteHasStoredValueV468(item),
    );
  return Boolean(guruV185Text(value));
}

function g4PrerequisiteLegacySnapshotV468(workspace) {
  const gate = workspace?.gates?.find((item) => item.id === "gate-4");
  const store = workspace?.gate4Production?.readinessV225 || {};
  const byProduct = store.byProduct || {};
  const legacyUnassigned = store.legacyUnassigned || {};
  const cards = {};

  GATE4_RETIRED_PREREQUISITE_CARD_IDS_V468.forEach((cardId) => {
    const card = gate?.cards?.find((item) => item.id === cardId);
    const templateRows = card ? g4ReadinessLegacyUserValuesV225(card) : {};
    const templateStatus =
      card?.status && card.status !== "not_started" ? card.status : "";
    const productValues = Object.fromEntries(
      Object.entries(byProduct)
        .map(([productId, productCards]) => [
          productId,
          g4PrerequisiteCloneV468(productCards?.[cardId]),
        ])
        .filter(([, value]) => g4PrerequisiteHasStoredValueV468(value)),
    );
    const unassigned = g4PrerequisiteCloneV468(legacyUnassigned[cardId]);
    const snapshot = {
      ...(Object.keys(templateRows).length ? { templateRows } : {}),
      ...(templateStatus ? { templateStatus } : {}),
      ...(Object.keys(productValues).length ? { byProduct: productValues } : {}),
      ...(g4PrerequisiteHasStoredValueV468(unassigned)
        ? { legacyUnassigned: unassigned }
        : {}),
    };
    if (Object.keys(snapshot).length) cards[cardId] = snapshot;
  });
  return cards;
}

function g4PrerequisiteRetirementAuditV468(workspace = state) {
  const cards = g4PrerequisiteLegacySnapshotV468(workspace);
  const archive =
    workspace?.gate4Production?.readinessV225
      ?.legacyRetiredPrerequisiteV468 || {};
  return {
    id: G4_PREREQUISITE_RETIREMENT_V468,
    retiredCardIds: [...GATE4_RETIRED_PREREQUISITE_CARD_IDS_V468],
    activeReadinessCardIds: g4ReadinessAllCardsV225(workspace).map(
      (card) => card.id,
    ),
    currentLegacyCards: cards,
    currentLegacyCardCount: Object.keys(cards).length,
    archivedSnapshots: Array.isArray(archive.snapshots)
      ? archive.snapshots.length
      : 0,
    archivePath:
      "state.gate4Production.readinessV225.legacyRetiredPrerequisiteV468",
  };
}

function g4PrerequisiteRetireWorkspaceV468(workspace) {
  if (!workspace?.project) return { changed: false, reason: "no_project" };
  const store = g4ReadinessStoreV225(workspace);
  const cards = g4PrerequisiteLegacySnapshotV468(workspace);
  const archive = (store.legacyRetiredPrerequisiteV468 =
    store.legacyRetiredPrerequisiteV468 &&
    typeof store.legacyRetiredPrerequisiteV468 === "object"
      ? store.legacyRetiredPrerequisiteV468
      : {});
  archive.id = G4_PREREQUISITE_RETIREMENT_V468;
  archive.cardIds = [...GATE4_RETIRED_PREREQUISITE_CARD_IDS_V468];
  archive.snapshots = Array.isArray(archive.snapshots)
    ? archive.snapshots
    : [];
  const exactCards = JSON.stringify(cards);
  const alreadyArchived = archive.snapshots.some(
    (snapshot) => JSON.stringify(snapshot?.cards || {}) === exactCards,
  );
  let changed = false;
  if (Object.keys(cards).length && !alreadyArchived) {
    archive.snapshots.push({
      capturedAt: new Date().toISOString(),
      cards,
    });
    changed = true;
  }

  const log = workspace.project._gate4PrerequisiteRetirementLogV468;
  if (!log || log.id !== G4_PREREQUISITE_RETIREMENT_V468 || changed) {
    workspace.project._gate4PrerequisiteRetirementLogV468 = {
      id: G4_PREREQUISITE_RETIREMENT_V468,
      status: Object.keys(cards).length
        ? "completed_with_legacy_archive"
        : "completed",
      retiredCardIds: [...GATE4_RETIRED_PREREQUISITE_CARD_IDS_V468],
      removedFromUi: true,
      removedFromProgress: true,
      removedFromActiveReadinessDiagnostics: true,
      legacyCardCount: Object.keys(cards).length,
      archivePath:
        "state.gate4Production.readinessV225.legacyRetiredPrerequisiteV468",
      updatedAt: new Date().toISOString(),
    };
    changed = true;
  }
  return {
    changed,
    legacyCardCount: Object.keys(cards).length,
    archivedSnapshots: archive.snapshots.length,
  };
}

const __g4PrerequisitePrevAllCardsV468 = g4ReadinessAllCardsV225;
g4ReadinessAllCardsV225 = function (workspace = state) {
  return __g4PrerequisitePrevAllCardsV468(workspace).filter(
    (card) =>
      !GATE4_RETIRED_PREREQUISITE_CARD_ID_SET_V468.has(card.id),
  );
};

const __g4PrerequisitePrevMigrateWorkspaceV468 = migrateWorkspace;
migrateWorkspace = function (workspace, projectId) {
  const migrated = __g4PrerequisitePrevMigrateWorkspaceV468(
    workspace,
    projectId,
  );
  g4PrerequisiteRetireWorkspaceV468(migrated);
  return migrated;
};

const __g4PrerequisitePrevFreshWorkspaceV468 = createFreshWorkspace;
createFreshWorkspace = function (meta) {
  const workspace = __g4PrerequisitePrevFreshWorkspaceV468(meta);
  g4PrerequisiteRetireWorkspaceV468(workspace);
  return workspace;
};

if (state) {
  g4FunnelRepairWorkspaceV294(state);
  g4SmmStrategyEnsureV298(state);
  g4SmmContentEnsureV299(state);
  g4PrerequisiteRetireWorkspaceV468(state);
}

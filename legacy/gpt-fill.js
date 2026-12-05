/* «Заполнить с GPT» в Gate 0 «Точка отсчёта».

   Работает на одном уровне: «Компания» или «Продукт/Услуга» выбранного
   продукта (позиционирование, УТП, части JTBD и сегментов, черновик
   описания); для продукта поля компании — контекст только для чтения. Работает только в локальном режиме (npm run dev): страница
   отправляет данные и пустые поля на /__guru-gpt-fill, дев-сервер
   спрашивает GPT через Codex по подписке ChatGPT.

   Для каждого поля модель получает его блок, вопрос, требования
   («Ориентир»), пример формата, унаследованное значение и лимиты длины;
   сервер проверяет лимиты и просит исправить нарушения.

   Запись идёт тем же путём, что ручной ввод: значение подставляется в поле
   и отправляется событие input. Заполняются только пустые поля (и
   неутверждённый автоматический черновик описания). Затронутые записи
   получают источник «GPT (Codex)» и статус «Нужно подтвердить», а блоки
   продукта — отметку «Заполнено GPT». Каждый текст перед записью проходит
   проверку редактором на сервере (конкретность, выразительность,
   убедительность, отличимость, стратегическая точность, естественность,
   грамотность, лимиты) и исправления; не прошедшие
   проверку не записываются. Всё заполнение можно отменить одной кнопкой.

   JTBD и «Оффер и CTA», унаследованные от категории или проекта, полей
   продукта не имеют: их части берутся из шаблона записи, а сама запись
   создаётся кнопкой приложения «+ Добавить…» только когда ответ готов.
   «Фундамент ключевых слов» получает кандидатов (черновики) — в Gate 1 они
   не попадают, пока их не подтвердят. */
const GURU_GPT_FILL_COMPANY_KINDS = [
  { kind: "brand_purpose", group: "Цель бренда · Компания", field: "gate0CompanyBrandPurposeField" },
  { kind: "positioning", group: "Позиционирование · Компания", field: "gate0CompanyPositioningField" },
  { kind: "segment", group: "Сегмент · Компания", field: "gate0CompanySegmentationField", record: "gate0CompanySegmentationId" },
  { kind: "offer", group: "Оффер и CTA · Компания", field: "gate0CompanyOfferField", record: "gate0CompanyOfferId" },
];
const GURU_GPT_FILL_SOURCE = Object.freeze({ type: "gpt", label: "GPT (Codex) · черновик" });
// Блоки продукта, для которых GPT создаёт собственную запись продукта.
const GURU_GPT_FILL_NEW_RECORD_ROWS = ["jtbd", "offers"];
let guruGptFillRunning = false;
let guruGptFillUndo = null;

function guruGptFillIsLocal() {
  return /^(localhost|127\.0\.0\.1|\[::1\])$/.test(location.hostname);
}

function guruGptFillDataAttr(name) {
  return name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
}

function guruGptFillText(node) {
  // innerText keeps the line breaks between a block's title and subtitle.
  return String(node?.innerText || node?.textContent || "").replace(/\s*\n+\s*/g, " · ").replace(/\s+/g, " ").trim();
}

// Лимиты из подсказок блока: «Ориентир: 8-15 слов, ~50-100 символов», «200–300 знаков».
function guruGptFillLimits(text) {
  const limits = {};
  const words = text.match(/(\d+)\s*[-–]\s*(\d+)\s*слов/i);
  const chars = text.match(/(\d+)\s*[-–]\s*(\d+)\s*(?:символ|знак)/i);
  if (words) Object.assign(limits, { words_min: Number(words[1]), words_max: Number(words[2]) });
  if (chars) Object.assign(limits, { chars_min: Number(chars[1]), chars_max: Number(chars[2]) });
  return Object.keys(limits).length ? limits : null;
}

// Подсказки поля: вопрос (<small>), название (<strong>), требования, пример.
function guruGptFillLabelMeta(element) {
  const label = element.closest("label");
  const smalls = label ? [...label.querySelectorAll("small")].map(guruGptFillText).filter(Boolean) : [];
  const name = guruGptFillText(label?.querySelector("strong")) || guruGptFillText(label?.querySelector("span")) ||
    element.getAttribute("aria-label") || "";
  const example = guruGptFillText(label?.querySelector(".gate0-unified-example-v246")) || element.placeholder || "";
  return { name, question: smalls.join(" "), example };
}

function guruGptFillShortBlock(field) {
  return String(field.block || "").split(" · ").slice(0, 2).join(" · ");
}

function guruGptFillCompanyFields() {
  const selector = GURU_GPT_FILL_COMPANY_KINDS.map((kind) => `[data-${guruGptFillDataAttr(kind.field)}]`).join(",");
  return [...document.querySelectorAll(`#contentArea :is(${selector})`)]
    .filter((element) => element.matches("input, textarea") && !element.disabled && !element.readOnly)
    .map((element) => {
      const kind = GURU_GPT_FILL_COMPANY_KINDS.find((item) => element.dataset[item.field] !== undefined);
      const key = element.dataset[kind.field];
      const recordId = kind.record ? element.dataset[kind.record] || "" : "";
      const meta = guruGptFillLabelMeta(element);
      return {
        id: `company:${kind.kind}:${recordId || "project"}:${key}`,
        section: "company",
        block: kind.group,
        name: meta.name || key,
        question: meta.question,
        example: meta.example,
        limits: guruGptFillLimits(`${meta.question} ${meta.example}`),
        value: element.value || "",
        target: !(element.value || "").trim(),
        record_id: `company:${kind.kind}:${recordId || "project"}`,
        locate: { type: "company", kind: kind.kind, key, recordId },
      };
    });
}

// Части записи JTBD/оффера с подсказками — из того же шаблона, что рисует
// приложение. Шаблон рисуется вне экрана, данные проекта не меняются.
function guruGptFillTemplateFields(row, product) {
  const box = document.createElement("div");
  box.style.cssText = "position:absolute;left:-10000px;top:0;width:800px;visibility:hidden";
  box.innerHTML = guruV194RecordHtml({ id: `gate0-gptfill-${row}`, field: row, value: "" }, product, true);
  document.body.appendChild(box);
  try {
    return [...box.querySelectorAll("input[data-gate0-scope-record-field], textarea[data-gate0-scope-record-field]")]
      .map((element) => ({ key: element.dataset.gate0ScopeRecordField, meta: guruGptFillLabelMeta(element) }));
  } finally {
    box.remove();
  }
}

function guruGptFillAddButton(row) {
  return document.querySelector(`#contentArea section[data-gate0-scope-field-row="${CSS.escape(row)}"] [data-gate0-scope-add="${CSS.escape(row)}"][data-gate0-scope-add-level="product"]`);
}

function guruGptFillKeywordRecord(productId) {
  return guruGptFillStore().find((record) => record.field === "keyword_foundation" &&
    record.scope === "product" && record.product_id === productId && !record.archived_at) || null;
}

function guruGptFillProductFields() {
  const product = guruV194SelectedProduct(state);
  if (!product) return [];
  const fields = [];
  for (const section of document.querySelectorAll("#contentArea section.gate0-scope-field-v194[data-gate0-scope-field-row]")) {
    const row = section.dataset.gate0ScopeFieldRow;
    const head = guruGptFillText(section.querySelector(".gate0-scope-field-head-v194"));
    const inherited = guruGptFillText(section.querySelector(".gate0-inherited-v194"));
    for (const element of section.querySelectorAll("input[data-gate0-scope-record-field], textarea[data-gate0-scope-record-field]")) {
      if (element.disabled || element.readOnly) continue;
      const key = element.dataset.gate0ScopeRecordField;
      const meta = guruGptFillLabelMeta(element);
      fields.push({
        id: `product:${row}:${element.dataset.gate0ScopeRecord}:${key}`,
        section: "product",
        block: head,
        // У CTA нет заголовка — берём первую фразу подсказки, а не служебный ключ.
        name: meta.name || meta.question.split(/[.:]/)[0].trim() || key,
        question: meta.question,
        example: meta.example,
        inherited,
        limits: guruGptFillLimits(`${meta.question} ${meta.example}`),
        value: element.value || "",
        target: !(element.value || "").trim(),
        record_id: `product:${row}:${element.dataset.gate0ScopeRecord}`,
        locate: { type: "product", row, key, recordId: element.dataset.gate0ScopeRecord },
      });
    }
    // Унаследованные JTBD/оффер: полей продукта нет, есть «+ Добавить…».
    if (GURU_GPT_FILL_NEW_RECORD_ROWS.includes(row) &&
      !section.querySelector("[data-gate0-scope-record-field]") && guruGptFillAddButton(row)) {
      for (const { key, meta } of guruGptFillTemplateFields(row, product)) {
        fields.push({
          id: `product:${row}:new:${key}`,
          section: "product",
          block: head,
          // У CTA нет заголовка — берём первую фразу подсказки.
          name: meta.name || meta.question.split(/[.:]/)[0].trim() || key,
          question: meta.question,
          example: meta.example,
          inherited,
          limits: guruGptFillLimits(`${meta.question} ${meta.example}`),
          value: "",
          target: true,
          record_id: `product:${row}:new`,
          locate: { type: "product-new", row, key, recordId: "" },
        });
      }
    }
    if (row === "keyword_foundation") {
      const keywords = guruGptFillKeywordRecord(product.id)?.keywords || [];
      const active = keywords.filter((keyword) => guruV247KeywordText(keyword) && keyword.status !== "rejected");
      fields.push({
        id: "product:keyword_foundation:list:keywords",
        section: "product",
        block: head,
        name: "Ключевые фразы — кандидаты для подтверждения",
        question: head,
        example: "",
        inherited: "",
        format: "keywords",
        items_min: 8,
        items_max: 15,
        existing: keywords.map(guruV247KeywordText).filter(Boolean),
        limits: null,
        value: active.map(guruV247KeywordText).join("\n"),
        target: !active.length,
        locate: { type: "keywords" },
      });
    }
    if (row === "product_description") {
      const draft = section.querySelector("textarea[data-product-description-draft]");
      if (!draft) continue;
      const text = guruGptFillText(section);
      // Описание не утверждено и в поле — автоматический черновик (или пусто).
      const unapproved = section.querySelector("[data-product-description-approve]") &&
        (!draft.value.trim() || /Черновик из анализа/i.test(text));
      fields.push({
        id: "product:product_description:draft:value",
        section: "product",
        block: head,
        name: "Описание продукта/услуги (черновик до утверждения)",
        question: head,
        example: "",
        inherited: "",
        limits: guruGptFillLimits(head),
        value: draft.value || "",
        target: Boolean(unapproved),
        locate: { type: "description" },
      });
    }
  }
  return fields;
}

function guruGptFillCollect() {
  return [...guruGptFillCompanyFields(), ...guruGptFillProductFields()];
}

function guruGptFillFind(field) {
  const locate = field.locate;
  if (locate.type === "company") {
    const kind = GURU_GPT_FILL_COMPANY_KINDS.find((item) => item.kind === locate.kind);
    let selector = `#contentArea [data-${guruGptFillDataAttr(kind.field)}="${CSS.escape(locate.key)}"]`;
    if (kind.record) selector += `[data-${guruGptFillDataAttr(kind.record)}="${CSS.escape(locate.recordId)}"]`;
    return document.querySelector(selector);
  }
  if (locate.type === "description")
    return document.querySelector('#contentArea section[data-gate0-scope-field-row="product_description"] textarea[data-product-description-draft]');
  if (locate.type === "keywords") return document.querySelector('#contentArea section[data-gate0-scope-field-row="keyword_foundation"]');
  if (locate.type === "product-new" && !locate.recordId) return null;
  const rowSelector = `#contentArea section[data-gate0-scope-field-row="${CSS.escape(locate.row)}"]`;
  const fieldSelector = `[data-gate0-scope-record-field="${CSS.escape(locate.key)}"]`;
  // Черновик позиционирования/УТП после первого ввода получает id новой записи.
  return document.querySelector(`${rowSelector} ${fieldSelector}[data-gate0-scope-record="${CSS.escape(locate.recordId)}"]`) ||
    (String(locate.recordId).startsWith("gate0-draft-") ? document.querySelector(`${rowSelector} ${fieldSelector}`) : null);
}

// Хранилище стратегических записей Gate 0. Функции чтения (guruV194Records
// и др.) могут отдавать нормализованные копии, поэтому пометка и отмена
// работают с самим массивом по id.
function guruGptFillStore() {
  return Array.isArray(state?.project?.gate0ScopedValuesV194) ? state.project.gate0ScopedValuesV194 : [];
}

function guruGptFillRecordId(field) {
  const locate = field.locate;
  if (locate.type === "company") {
    if (locate.kind === "brand_purpose") return guruV349ProjectBrandPurposeRecord(state, false)?.id || "";
    if (locate.kind === "positioning") return guruV308ProjectPositioningRecord(state, false)?.id || "";
    return locate.recordId || "";
  }
  if (locate.type !== "product" && locate.type !== "product-new") return "";
  const id = guruGptFillFind(field)?.dataset.gate0ScopeRecord || locate.recordId;
  return String(id).startsWith("gate0-draft-") ? "" : id;
}

function guruGptFillRecord(field) {
  const id = guruGptFillRecordId(field);
  return id ? guruGptFillStore().find((item) => item.id === id) || null : null;
}

// Только то, что уже известно о проекте и выбранном продукте.
/* Уровень работы ИИ в Gate 0. Данные компании и продукта не смешиваются:
   «company» — только поля компании (данные продукта не передаются);
   «product» — пишутся только поля выбранного продукта, поля компании идут
   как контекст только для чтения. Без уровня — прежнее поведение (оба). */
function guruGptFillScopeFields(fields, section) {
  if (section === "company") return fields.filter((field) => field.section === "company");
  if (section === "product") return fields.map((field) => field.section === "product" ? field : { ...field, target: false });
  return fields;
}

function guruGptFillProjectContext(options = {}) {
  const project = state?.project || {};
  const text = (value) => (typeof guruV185Text === "function" ? guruV185Text(value) : String(value || "").trim());
  const list = (items, pick) => (Array.isArray(items) ? items : []).map(pick).map(text).filter(Boolean).slice(0, 40);
  let website = "";
  try { website = megaPlatformUrl("fixed", "home", state) || ""; } catch (_) {}
  const product = guruV194SelectedProduct(state);
  const context = Object.fromEntries(Object.entries({
    name: project.name,
    niche: project.niche,
    website,
    geography: project.geography,
    what_we_sell: [project.whatSell, project.whatSellExtra].map(text).filter(Boolean).join("\n"),
    description: project.description,
    client_result: project.clientResult,
    target_segment: project.targetSegment,
    usp: product && options.section !== "company" ? "" : guruCompanyUspValueV1(state),
    offer: [project.offer, project.currentOffers].map(text).filter(Boolean).join("\n"),
    positioning_statement: project.positioningStatement,
    primary_target_action: project.primaryTargetAction,
    categories: list(project.productRegistryV185, (item) => item?.name),
    products: list(project.catalogItemsV189, (item) => item?.name),
  }).map(([key, value]) => [key, Array.isArray(value) ? value : text(value)])
    .filter(([, value]) => (Array.isArray(value) ? value.length : value)));
  if (product && options.section !== "company") {
    context.selected_product = typeof guruGptCardProduct === "function" ? guruGptCardProduct(product) : { name: product.name };
    // Gate 0 сам формирует «Стратегическую основу», поэтому готовую основу как
    // источник правды не получает: только исходные данные проекта и продукта
    // и уже заполненные поля Gate 0 (их передаёт список полей).
    if (typeof guruGptCardSiblings === "function") context.siblings = guruGptCardSiblings(product);
  }
  return context;
}

function guruGptFillSnapshot() {
  const product = guruV194SelectedProduct(state);
  const overrides = state?.project?.productScopedOverridesV194;
  return {
    productId: product?.id || "",
    ids: new Set(guruGptFillStore().map((record) => record.id)),
    byId: new Map(guruGptFillStore().map((record) => [record.id, structuredClone(record)])),
    hadOverride: Boolean(product && overrides && Object.prototype.hasOwnProperty.call(overrides, product.id)),
    override: product && overrides?.[product.id] ? structuredClone(overrides[product.id]) : null,
    // Карточки Gate 0 приложение само упорядочивает, когда появляется запись
    // (например, цели бренда). Отмена возвращает и этот порядок.
    cardOrder: (state?.gates?.find((gate) => gate.id === "gate-0")?.cards || []).map((card) => card.id),
    // Служебные данные ИИ (отпечатки источников, факты, конспект) — gpt-panel.js.
    hadAi: Boolean(state?.project && Object.prototype.hasOwnProperty.call(state.project, "aiGate0V1")),
    ai: state?.project?.aiGate0V1 ? structuredClone(state.project.aiGate0V1) : null,
    touched: new Set(),
  };
}

// Отмена: снимки по продуктам откатываются от последнего к первому.
function guruGptFillRestore(parts) {
  [...parts].reverse().forEach(guruGptFillRestorePart);
  flashSaving();
  guruInvalidateGateViewCache();
  renderGate();
}

function guruGptFillRestorePart(undo) {
  const store = guruGptFillStore();
  const belongs = (record) => undo.touched.has(record.id) || (undo.productId && record.product_id === undo.productId);
  for (let index = store.length - 1; index >= 0; index -= 1) {
    const record = store[index];
    if (!belongs(record)) continue;
    if (!undo.ids.has(record.id)) {
      store.splice(index, 1); // создана заполнением
      continue;
    }
    const before = undo.byId.get(record.id);
    if (JSON.stringify(before) === JSON.stringify(record)) continue;
    Object.keys(record).forEach((key) => delete record[key]);
    Object.assign(record, structuredClone(before));
  }
  const overrides = state?.project?.productScopedOverridesV194;
  if (overrides && undo.productId) {
    if (undo.hadOverride) overrides[undo.productId] = structuredClone(undo.override);
    else delete overrides[undo.productId];
  }
  if (state?.project && "hadAi" in undo) {
    if (undo.hadAi) state.project.aiGate0V1 = structuredClone(undo.ai);
    else delete state.project.aiGate0V1;
  }
  const gate0 = state?.gates?.find((gate) => gate.id === "gate-0");
  const order = undo.cardOrder || [];
  if (gate0 && order.length) {
    // Карточки компании, созданные заполнением, убираем; остальным — прежний порядок.
    gate0.cards = gate0.cards.filter((card) => order.includes(card.id) || !String(card.id).startsWith("gate0-company-"));
    const position = (card) => (order.includes(card.id) ? order.indexOf(card.id) : order.length);
    gate0.cards.sort((a, b) => position(a) - position(b));
  }
}

/* Пакетная запись в поля Gate 0. Каждое событие input приложение завершает
   синхронизацией легаси-зеркал (guruV194SyncLegacy), которая пересчитывает
   весь каталог: в проекте с 65 продуктами ~0,3 с на поле, и запись десятка
   полей подряд замораживала страницу на секунды. Внутри пакета синхронизация
   откладывается и выполняется один раз в конце — итоговое состояние то же. */
let guruGptBatchSyncOriginal = null;
function guruGptBatchWrites(run) {
  if (guruGptBatchSyncOriginal) return run();
  const original = guruGptBatchSyncOriginal = guruV194SyncLegacy;
  let pending = false;
  guruV194SyncLegacy = function (workspace = state) {
    if (workspace === state) { pending = true; return undefined; }
    return original.apply(this, arguments);
  };
  try {
    return run();
  } finally {
    guruV194SyncLegacy = original;
    guruGptBatchSyncOriginal = null;
    if (pending) original(state);
  }
}

// Шаги, которым нужна синхронизация сразу (создание записи кнопкой «+ Добавить»).
function guruGptBatchImmediate(run) {
  const original = guruGptBatchSyncOriginal;
  if (!original) return run();
  const deferred = guruV194SyncLegacy;
  original(state);
  guruV194SyncLegacy = original;
  try { return run(); } finally { guruV194SyncLegacy = deferred; }
}

function guruGptFillWrite(field, value) {
  const element = guruGptFillFind(field);
  if (!element) return false;
  element.value = value;
  element.dispatchEvent(new Event("input", { bubbles: true }));
  element.dispatchEvent(new Event("change", { bubbles: true }));
  return true;
}

// Новая запись JTBD/оффера продукта — штатной кнопкой «+ Добавить…»
// (тот же обработчик, что при клике пользователя). Возвращает id записи.
function guruGptFillCreateRecord(row, knownIds) {
  const button = guruGptFillAddButton(row);
  if (!button) return "";
  guruGptBatchImmediate(() => button.click());
  const created = [...document.querySelectorAll(`#contentArea section[data-gate0-scope-field-row="${CSS.escape(row)}"] [data-gate0-scope-record]`)]
    .map((element) => element.dataset.gate0ScopeRecord)
    .find((id) => id && !knownIds.has(id));
  if (document.activeElement?.closest?.(`section[data-gate0-scope-field-row="${CSS.escape(row)}"]`)) document.activeElement.blur();
  return created || "";
}

// Кандидаты в фундамент ключевых слов: черновики, как у «Сгенерировать
// кандидатов»; фразы, закреплённые за другим продуктом, пропускаются.
function guruGptFillWriteKeywords(product, text) {
  const values = String(text || "").split("\n").map((line) => guruV185Text(line)).filter(Boolean)
    .filter((value) => guruKeywordOwnedByProductV1(value, product.id, state));
  if (!values.length) return 0;
  const record = guruV247KeywordFoundationRecord(product, true, state);
  if (!record) return 0;
  record.keywords = Array.isArray(record.keywords) ? record.keywords : [];
  const seen = new Set(record.keywords.map(guruV247KeywordText).map(guruV247KeywordNormalize).filter(Boolean));
  const now = new Date().toISOString();
  let added = 0;
  for (const value of values) {
    const key = guruV247KeywordNormalize(value);
    if (!key || seen.has(key)) continue;
    seen.add(key);
    record.keywords.push(guruV247KeywordEntry({ value, source: "generated", status: "draft", generated_by: "gpt", generated_at: now }));
    added += 1;
  }
  if (!added) return 0;
  record.updated_at = now;
  guruV194SyncLegacy(state);
  guruInvalidateGateViewCache();
  guruV194RefreshFieldHtml("keyword_foundation", product);
  guruStrategicFoundationRefreshV245(product.id);
  return added;
}

const guruGptFillSleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function guruGptFillOpenGate0() {
  if (activeView === "gate" && activeGateId === "gate-0") return;
  guruNavigateToGate("gate-0");
  // Gate 0 отрисовывается после перехода; ждём поля.
  for (let attempt = 0; attempt < 50 && !guruGptFillCollect().length; attempt += 1) await guruGptFillSleep(100);
}

// Выбор продукта — так же, как в селекторе продукта Gate 0. ready —
// признак, что раздел отрисован для этого продукта (по умолчанию Gate 0).
async function guruGptFillSelectProduct(productId, ready = null) {
  const product = guruV194Product(productId, state);
  if (!product) return false;
  const ui = guruV194Ui(state);
  ui.selectedProductId = product.id;
  if (!megaPlatformProductCategoryIds(product).includes(ui.selectedCategoryId))
    ui.selectedCategoryId = megaPlatformProductCategoryId(product) || "__uncategorized__";
  guruNavigationSyncUrlV269();
  renderGate();
  for (let attempt = 0; attempt < 60; attempt += 1) {
    if (guruV194SelectedProduct(state)?.id === productId && (ready ? ready(productId) :
      document.querySelector(`#contentArea [data-product-description-id="${CSS.escape(productId)}"]`))) return true;
    await guruGptFillSleep(100);
  }
  return false;
}

// Ошибки, после которых следующие продукты тоже не заполнятся.
/* ---------- Ход работы GPT в реальном времени ----------
   Любой запрос к GPT идёт через guruGptRequest: страница раз в секунду
   спрашивает сервер о фактическом состоянии задачи (этап, раунд проверки,
   число текстов, длительность завершённых этапов, оценка оставшегося времени
   по измеренным длительностям) и рассылает его событием «guru-gpt-progress».
   Этап «Сохранение данных» выполняется на странице и отмечается здесь же.
   Индикатор показывает только то, что сообщил сервер или сделала страница. */
let guruGptProgressNow = null;

function guruGptProgressEmit(progress) {
  guruGptProgressNow = progress;
  window.dispatchEvent(new CustomEvent("guru-gpt-progress", { detail: progress }));
}

function guruGptOnProgress(listener) {
  const handler = (event) => listener(event.detail);
  window.addEventListener("guru-gpt-progress", handler);
  return () => window.removeEventListener("guru-gpt-progress", handler);
}

const guruGptPendingV3=new Map();
function guruGptRequest(body,options={}){
 const projectId=typeof activeProjectId==='undefined'?'':activeProjectId,gateId=typeof activeGateId==='undefined'?'':activeGateId;
 const productId = body.request_scope ? '' :
   body.page?.id || body.product?.id || (typeof guruV194SelectedProduct === 'function' ? guruV194SelectedProduct(state)?.id : '') || '';
 const payload={...body,request_scope:body.request_scope||[projectId,gateId,body.profile||body.domain||body.mode||'gate0_fill',productId].join('|')};
 const stable=value=>Array.isArray(value)?value.map(stable):value&&typeof value==='object'?Object.fromEntries(Object.keys(value).sort().filter(k=>k!=='job').map(k=>[k,stable(value[k])])):value;
 const key=JSON.stringify(stable(payload)),existing=guruGptPendingV3.get(key);
 if(existing){options.onStart?.(existing);return existing.promise;}
 const job=`job-${Date.now().toString(36)}-${Math.random().toString(36).slice(2,10)}`,controller=new AbortController();let cancelling;
 const entry={job,scope:payload.request_scope,cancel:()=>{if(!cancelling){cancelling=fetch('/__guru-gpt-fill',{method:'POST',headers:{'Content-Type':'application/json','X-Guru-Gpt-Fill':'1'},body:JSON.stringify({mode:payload.mode||'gate0_fill',request_scope:payload.request_scope,cancel_job:job})}).then(r=>r.json()).catch(()=>({cancelled:false}));controller.abort();}return cancelling;}};
 entry.promise=guruGptRequestRunV3(payload,job,controller).finally(()=>{if(guruGptPendingV3.get(key)===entry)guruGptPendingV3.delete(key)});guruGptPendingV3.set(key,entry);options.onStart?.(entry);return entry.promise;
}
document.addEventListener('click',event=>{const button=event.target.closest?.('[data-gpt-request-cancel]');if(!button)return;const entry=[...guruGptPendingV3.values()].find(e=>e.job===button.dataset.gptRequestCancel);if(entry){event.preventDefault();void entry.cancel();}});
async function guruGptRequestRunV3(body,job,controller) {
  guruGptProgressNow = null;
  let stopped = false;
  let timer = 0;
  const poll = async () => {
    if (stopped) return;
    try {
      const response = await fetch(`/__guru-gpt-fill?progress=${encodeURIComponent(job)}`, { headers: { "X-Guru-Gpt-Fill": "1" }, cache: "no-store" });
      const progress = await response.json();
      if (!stopped && progress?.known && progress.job === job) guruGptProgressEmit(progress);
    } catch (_) {}
    if (!stopped) timer = setTimeout(poll, 1000);
  };
  timer = setTimeout(poll, 250);
  try {
    const response = await fetch("/__guru-gpt-fill", {
      method: "POST",
      headers: { "Content-Type": "application/json", "X-Guru-Gpt-Fill": "1" },
      body: JSON.stringify({ ...body, job }),
      signal:controller.signal,
    });
    if (response.status === 404) throw new Error("локальный сервер без поддержки GPT: перезапустите npm run dev");
    const result = await response.json().catch(() => ({}));
    if (!response.ok || !result.ok) throw new Error(result.error || `сервер ответил ${response.status}`);
    // Сервер обязан подтвердить, что выполнил именно этот режим. Старый сервер
    // молча подменял незнакомый режим заполнением — это ошибка, а не «готово».
    const mode = body.mode || "gate0_fill";
    if (result.mode !== mode)
      throw new Error(`сервер GPT работает со старой версией кода и не выполнил «${mode}». Перезапустите npm run dev один раз — дальше сервер подхватывает обновления сам`);
    return result;
  } finally {
    stopped = true;
    clearTimeout(timer);
  }
}

// Этап на странице (после ответа сервера): запись в поля.
function guruGptProgressLocal(label, finished = false) {
  const base = guruGptProgressNow || { done: [], elapsed_ms: 0 };
  const done = [...(base.done || [])];
  if (base.current) done.push({ ...base.current, ms: base.current.elapsed_ms });
  guruGptProgressEmit({ ...base, done, finished, percent: finished ? 100 : 99, eta_ms: 0, overdue: false, steps_exact: true,
    step: done.length + (finished ? 0 : 1), steps_total: done.length + (finished ? 0 : 1),
    current: finished ? null : { kind: "save", label, elapsed_ms: 0 } });
}

function guruGptProgressTime(ms) {
  const seconds = Math.max(0, Math.round((Number(ms) || 0) / 1000));
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}

function guruGptProgressLines(progress) {
  if (!progress) return ["Отправка данных в GPT…"];
  const lines = [];
  if (progress.current) lines.push(`Этап ${progress.step} из ${progress.steps_exact === false ? "~" : ""}${progress.steps_total}: ${progress.current.label}, идёт ${guruGptProgressTime(progress.current.elapsed_ms)}`);
  for (const step of progress.done || []) {
    const result = step.failed ? " · не выполнен" : step.accepted != null
      ? ` · принято ${step.accepted}${step.pending ? `, на исправление ${step.pending}` : ""}` : "";
    lines.push(`✓ ${step.label}: ${guruGptProgressTime(step.ms)}${result}`);
  }
  if (!progress.finished) lines.push(`Прошло ${guruGptProgressTime(progress.elapsed_ms)} · ` + (progress.overdue
    ? "текущий этап идёт дольше оценки, ждём ответа модели"
    : `осталось ≈ ${guruGptProgressTime(progress.eta_ms)}`) +
    (progress.estimated_from === "default" ? " (оценка по умолчанию, уточнится после первых этапов)" : " (по измеренной длительности этапов)"));
  if (progress.steps_exact === false && !progress.finished)
    lines.push("~ число раундов исправлений зависит от проверки редактора и уточняется по ходу.");
  return lines;
}

function guruGptProgressBarHtml(progress) {
  const percent = Math.max(0, Math.min(100, Math.round(progress?.percent || 0)));
  return `<div class="guru-gpt-progress" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="${percent}" aria-label="Ход работы GPT"><span style="width:${percent}%"></span></div>`;
}

function guruGptProgressHtml(progress) {
  return `${guruGptProgressBarHtml(progress)}${!progress?.finished&&guruGptPendingV3.size?`<button type="button" class="btn secondary" data-gpt-request-cancel="${escapeAttr(progress?.job||[...guruGptPendingV3.values()][0].job)}">Отменить генерацию</button>`:""}${guruGptProgressLines(progress).map((line) => `<p>${escapeHtml(line)}</p>`).join("")}`;
}

// Панель хода работы поверх общей панели результата (без полей ввода).
function guruGptProgressPanel({ title, lines = [], actions = [], progress = guruGptProgressNow }) {
  if (progress === false) return guruExportResultPanelV223({ tone: "progress", title, lines, actions });
  const panel = guruExportResultPanelV223({ tone: "progress", title, lines: [...lines, ...guruGptProgressLines(progress)], actions });
  panel.querySelector(".guru-export-result-title")?.insertAdjacentHTML("afterend", guruGptProgressBarHtml(progress));
  return panel;
}

function guruGptFillFatal(message) {
  return /лимит подписки|не авторизован|не найден|перезапустите|сменился|ещё выполняется/i.test(String(message));
}

/* Один продукт (и пустые поля «Компании»): собрать поля, получить тексты
   (генерация → проверка качества → исправления на сервере), записать только
   прошедшие проверку. Снимок для отмены добавляется в parts. */
async function guruGptFillProductPass(parts, onStart, options = {}) {
  const fields = guruGptFillScopeFields(guruGptFillCollect(), options.section);
  const targets = fields.filter((field) => field.target);
  const product = guruV194SelectedProduct(state);
  const report = { product, targets: targets.length, filled: [], skipped: [], quality: [], analysis: null };
  if (!targets.length) return report;
  onStart?.(targets.length);
  guruGptProgressNow = null;
  const result = await guruGptRequest({
    project: guruGptFillProjectContext(options),
    fields: fields.map(({ locate, target, ...field }) => ({ ...field, target })),
  });
  if ((guruV194SelectedProduct(state)?.id || "") !== (product?.id || "") || activeGateId !== "gate-0")
    throw new Error("пока GPT отвечал, сменился продукт или раздел — запустите заполнение ещё раз");
  guruGptProgressLocal(`Сохранение данных: запись принятых текстов в поля (${(result.fields || []).filter((item) => item.value && item.quality?.passed !== false).length})`);
  // Дать странице показать этап сохранения до синхронной записи.
  await new Promise((resolve) => requestAnimationFrame(() => setTimeout(resolve, 0)));

  const answers = new Map(result.fields.map((item) => [item.id, item]));
  report.analysis = result.analysis || null;
  const violations = new Set(result.violations || []);
  const undo = guruGptFillSnapshot();
  const { filled, skipped } = report;
  const newRecords = new Map();
  guruGptBatchWrites(() => {
    for (const field of targets) {
      const answer = answers.get(field.id);
      const label = `${guruGptFillShortBlock(field)} · ${field.name}`;
      if (!answer?.value) { skipped.push(`${label}: ${answer?.why || "нет ответа"}`); continue; }
      if (answer.quality && !answer.quality.passed) {
        skipped.push(`${label}: не прошёл проверку качества${answer.quality.cliches?.length ? ` — штампы: ${answer.quality.cliches.join(", ")}` : ""}${answer.quality.issues?.length ? ` (${answer.quality.issues.at(-1)})` : ""}`);
        continue;
      }
      if (violations.has(field.id)) { skipped.push(`${label}: не уложился в лимит длины`); continue; }
      if (field.locate.type === "keywords") {
        const added = guruGptFillWriteKeywords(product, answer.value);
        if (added) { field.name = `${field.name}: ${added}`; filled.push(field); }
        else skipped.push(`${label}: нет новых фраз из 2–4 слов`);
        continue;
      }
      if (field.locate.type === "product-new") {
        if (!newRecords.has(field.locate.row)) {
          // Пока ждали ответа, у продукта могла появиться своя запись.
          const own = document.querySelector(`#contentArea section[data-gate0-scope-field-row="${CSS.escape(field.locate.row)}"] [data-gate0-scope-record-field]`);
          newRecords.set(field.locate.row, own ? "" : guruGptFillCreateRecord(field.locate.row, undo.ids));
        }
        field.locate.recordId = newRecords.get(field.locate.row);
        if (!field.locate.recordId) { skipped.push(`${label}: у продукта уже есть своя запись или лимит`); continue; }
      }
      const element = guruGptFillFind(field);
      if (!element) { skipped.push(`${label}: поле не найдено`); continue; }
      if (field.locate.type !== "description" && element.value.trim()) continue; // заполнено, пока ждали ответа
      guruGptFillWrite(field, answer.value);
      filled.push(field);
      if (answer.quality) report.quality.push(answer.quality);
    }
  });
  const marked = new Set();
  for (const field of filled) {
    if (field.locate.type === "keywords") continue;
    if (field.locate.type === "description") {
      // Отметка «Заполнено GPT» держится, пока текст не правили.
      const description = guruGptFillStore().find((item) => item.field === "product_description" &&
        item.product_id === product?.id && !item.archived_at);
      if (description) {
        undo.touched.add(description.id);
        description.gpt_draft = { text: guruV185Text(description.draft ?? description.value), at: new Date().toISOString() };
      }
      continue;
    }
    const record = guruGptFillRecord(field);
    if (!record) continue;
    undo.touched.add(record.id);
    if (marked.has(record.id)) continue;
    marked.add(record.id);
    // Прежние поля источника (например, legacy_path) сохраняются.
    record.source = { ...(record.source && typeof record.source === "object" ? record.source : {}), ...GURU_GPT_FILL_SOURCE };
    record.confirmation_status = "needs_confirmation";
    record.updated_at = new Date().toISOString();
  }
  // Записи, созданные заполнением (из черновиков продукта, описание).
  guruGptFillStore().forEach((record) => { if (!undo.ids.has(record.id)) undo.touched.add(record.id); });
  if (filled.length) parts.push(undo);
  flashSaving();
  guruInvalidateGateViewCache();
  renderGate();
  guruGptProgressLocal("Сохранение данных", true);
  return report;
}

// Критерии редактора (ключи оценок с сервера) и их подписи.
const GURU_GPT_FILL_QUALITY_LABELS = {
  concrete: "конкретность", vivid: "выразительность", persuasive: "убедительность",
  distinct: "отличимость", strategic: "стратегическая точность", grounded: "достоверность", natural: "естественность", literate: "грамотность",
};

// Как GPT сформировал основу: вывод каждой методики и её применимость.
// Показывается в отчёте, чтобы было видно, на чём построены формулировки.
const GURU_GPT_FILL_METHODS = [["kotler", "Котлер"], ["jobs", "Джобс"], ["jung", "Юнг"], ["bernays", "Бернейс"]];
const GURU_GPT_FILL_APPLICABILITY = { high: "работает сильно", medium: "работает частично", low: "почти не применима" };
function guruGptFillAnalysisLines(analysis, productName = "") {
  if (!analysis) return [];
  const prefix = productName ? `«${productName}» · ` : "";
  return [
    `${prefix}Стратегический анализ:`,
    ...GURU_GPT_FILL_METHODS.filter(([key]) => analysis[key]?.conclusion)
      .map(([key, label]) => `◦ ${label} (${GURU_GPT_FILL_APPLICABILITY[analysis[key].applicability] || "—"}): ${analysis[key].conclusion}`),
    ...(analysis.decisions || []).slice(0, 6).map((item) => `→ ${item.block}: ${item.decision}`),
  ];
}

// Сводка проверки качества по принятым текстам.
function guruGptFillQualityLine(qualities) {
  const passed = qualities.filter((quality) => quality?.passed && quality.scores);
  if (!passed.length) return "";
  const average = (key) => (passed.reduce((sum, quality) => sum + (quality.scores[key] || 0), 0) / passed.length).toFixed(1);
  const revised = passed.filter((quality) => quality.revised).length;
  const rounds = Math.max(...passed.map((quality) => quality.rounds || 1));
  const keys = Object.keys(GURU_GPT_FILL_QUALITY_LABELS).filter((key) => passed.some((quality) => key in quality.scores));
  return `Проверка качества: принято текстов ${passed.length} (из трёх вариантов на поле), переписано редактором ${revised}, раундов проверки до ${rounds}. ` +
    `Средние оценки из 5: ${keys.map((key) => `${GURU_GPT_FILL_QUALITY_LABELS[key]} ${average(key)}`).join(", ")}.`;
}

const GURU_GPT_FILL_NOTE = "Блоки отмечены «Заполнено GPT». Записи — «Нужно подтвердить», ключевые фразы — кандидаты до подтверждения, описание — черновик до «Утвердить описание». Уже заполненные поля не менялись.";

function guruGptFillUndoAction(parts) {
  guruGptFillUndo = parts.length ? parts : null;
  return parts.length ? [{
    label: "Отменить заполнение",
    run: () => {
      if (!guruGptFillUndo || guruGptFillRunning) return;
      guruGptFillRestore(guruGptFillUndo);
      guruGptFillUndo = null;
      guruExportResultPanelV223({ tone: "neutral", title: "Заполнение отменено", lines: ["Поля и записи возвращены к состоянию до GPT."] });
    },
  }] : [];
}

async function guruGptFillRun(options = {}) {
  if (guruGptFillRunning || !state) return;
  await guruGptFillOpenGate0();
  const targets = guruGptFillScopeFields(guruGptFillCollect(), options.section).filter((field) => field.target);
  const product = options.section === "company" ? null : guruV194SelectedProduct(state);
  const where = options.section === "company" ? "«Компания»" : options.section === "product"
    ? `«Продукт/Услуга»${product ? ` (${product.name})` : ""}` : `«Компания» и «Продукт/Услуга»${product ? ` (${product.name})` : ""}`;
  if (!targets.length) {
    guruExportResultPanelV223({
      tone: "neutral",
      title: "Пустых полей нет",
      lines: [`В разделе ${where} все поля Gate 0 уже заполнены.`],
    });
    return;
  }
  guruGptFillRunning = true;
  const started = performance.now();
  const head = [`Пустых полей: ${targets.length} · ${where}.`];
  guruGptProgressNow = null;
  const show = () => guruGptProgressPanel({ title: "GPT заполняет Gate 0…", lines: head });
  show();
  const off = guruGptOnProgress(show);
  try {
    const parts = [];
    const { filled, skipped, quality, analysis } = await guruGptFillProductPass(parts, null, options);
    off();
    const seconds = ((performance.now() - started) / 1000).toFixed(0);
    guruExportResultPanelV223({
      tone: filled.length ? "success" : "neutral",
      title: filled.length ? `GPT заполнил полей: ${filled.length} из ${targets.length}` : "GPT ничего не заполнил",
      lines: [
        ...filled.map((field) => `✓ ${guruGptFillShortBlock(field)} · ${field.name}`),
        ...skipped.map((line) => `— ${line}`),
        guruGptFillQualityLine(quality),
        ...guruGptFillAnalysisLines(analysis),
        `${GURU_GPT_FILL_NOTE} Время: ${seconds} с.`,
      ].filter(Boolean),
      actions: guruGptFillUndoAction(parts),
    });
  } catch (error) {
    off();
    console.error("GPT не заполнил поля", error);
    guruExportResultPanelV223({ tone: "error", title: "GPT не заполнил поля", lines: [`Ошибка: ${error?.message || error}`, "Данные проекта не изменены."] });
  } finally {
    off();
    guruGptFillRunning = false;
  }
}

// Массового заполнения нет ни в Gate 0, ни в карточке Gate 1: компания и
// каждый продукт проверяются по очереди и лично.

// Кнопку «ИИ» ставит gpt-panel.js (переопределяет эту функцию).
function guruGptFillEnsureButton() {}

const __guruGptFillPrevEnsureToolbar = guruDebugEnsureToolbarButtonV119;
guruDebugEnsureToolbarButtonV119 = function () {
  const result = __guruGptFillPrevEnsureToolbar.apply(this, arguments);
  guruGptFillEnsureButton();
  return result;
};

/* Отметка «Заполнено GPT» в заголовке блока продукта. Хранится в самих
   данных (источник записи, пометка ключевых фраз, текст черновика
   описания), поэтому переживает перерисовку и перезагрузку и исчезает
   при отмене заполнения. Статусы готовности приложения не меняются. */
function guruGptFillBlockFilled(field, product) {
  const records = guruGptFillStore().filter((record) => record.field === field &&
    record.product_id === product.id && record.scope === "product" && !record.archived_at);
  if (field === "keyword_foundation")
    return records.some((record) => (record.keywords || []).some((keyword) =>
      keyword?.generated_by === "gpt" && keyword.status !== "rejected" && guruV247KeywordText(keyword)));
  if (field === "product_description")
    return records.some((record) => record.gpt_draft?.text &&
      record.gpt_draft.text === guruV185Text(record.draft ?? record.value));
  return records.some((record) => record.source?.type === "gpt");
}

const GURU_GPT_FILL_STATUS_HTML = '<span class="guru-gpt-status" data-guru-gpt-status>Заполнено GPT</span>';

const __guruGptFillPrevFieldHtml = guruV194FieldHtml;
guruV194FieldHtml = function (field, product) {
  const html = __guruGptFillPrevFieldHtml.apply(this, arguments);
  if (!product?.id || html.includes("data-guru-gpt-status") || !guruGptFillBlockFilled(field, product)) return html;
  const template = document.createElement("template");
  template.innerHTML = html;
  const head = template.content.querySelector(".gate0-scope-field-head-v194");
  if (!head) return html;
  head.insertAdjacentHTML("beforeend", GURU_GPT_FILL_STATUS_HTML);
  return template.innerHTML;
};

// Правка описания вручную снимает отметку (как и статус «Утверждено»).
document.addEventListener("input", (event) => {
  const section = event.target?.closest?.('#contentArea section[data-gate0-scope-field-row="product_description"]');
  if (!section || !event.target.matches("[data-product-description-draft]")) return;
  queueMicrotask(() => {
    const product = guruV194SelectedProduct(state);
    const pill = section.querySelector("[data-guru-gpt-status]");
    const filled = Boolean(product && guruGptFillBlockFilled("product_description", product));
    if (pill && !filled) pill.remove();
    if (!pill && filled) section.querySelector(".gate0-scope-field-head-v194")?.insertAdjacentHTML("beforeend", GURU_GPT_FILL_STATUS_HTML);
  });
});

// Field adapters own the facts and the write. The same launch and apply checks
// cover company and product fields in the configured gate order.
const guruAiFieldAdaptersV1 = new Map();

function guruAiFieldButtonV1(key, rowId, productId) {
  if (!guruGptFillIsLocal() || !guruAiFieldAdaptersV1.has(key)) return "";
  return `<button type="button" class="btn secondary" data-guru-ai-field="${escapeAttr(key)}"
    data-guru-ai-row="${escapeAttr(rowId)}" data-guru-ai-product="${escapeAttr(productId)}">ИИ</button>`;
}

function guruAiFieldBlockedGateV1(gates, gateId, readiness) {
  const current = GURU_GATE_ORDER.findIndex(gate => gate.id === gateId);
  const byId = new Map(gates.map(gate => [gate.id, gate]));
  if (current < 0 || !byId.has(gateId)) return gateId;
  for (const { id } of GURU_GATE_ORDER.slice(0, current)) {
    const gate = byId.get(id);
    if (!gate) return id;
    const { total, done } = readiness(gate);
    if (!total || done !== total) return id;
  }
  return "";
}

function guruAiFieldSelectProductV1(productId, workspace) {
  if (!productId) return;
  const ui = guruV194Ui(workspace);
  const categories = megaPlatformProductCategoryIds(productId, workspace);
  ui.selectedProductId = productId;
  if (!categories.includes(ui.selectedCategoryId)) ui.selectedCategoryId = categories[0] || "__uncategorized__";
}

function guruAiFieldGateV1(session) {
  return guruGptIsolatedRead(view => {
    guruAiFieldSelectProductV1(session.productId, view);
    return { blocked: guruAiFieldBlockedGateV1(view.gates, session.adapter.gateId, guruGateReadiness) };
  }).blocked;
}

function guruAiFieldCurrentV1(session) {
  return session.dialog.isConnected && state === session.workspace &&
    activeProjectId === session.projectId && activeGateId === session.adapter.gateId;
}

function guruAiFieldTargetV1(session) {
  return guruAiFieldCurrentV1(session) ? session.adapter.resolve(session) : null;
}

function guruAiFieldRequestBodyV1(session, target) {
  return { ...target.body, request_scope: [session.projectId, session.adapter.gateId,
    session.key, session.rowId, session.productId].join("|") };
}

function guruAiFieldRenderV1(session) {
  const { dialog, busy, draft, blocked, error, test, unavailable } = session;
  const canTest = blocked && session.adapter.gateId === "gate-1" && guruGptFillIsLocal();
  dialog.innerHTML = `<header><strong id="guru-ai-field-title">ИИ · ${escapeHtml(session.title)}</strong>
    <button type="button" class="btn secondary" data-guru-ai-field-action="close">Закрыть</button></header>
    ${error ? `<p role="alert">${escapeHtml(error)}</p>` : ""}
    ${unavailable ? "" : busy ? '<p role="status">Готовится черновик…</p>' : draft
      ? `${test ? '<p>Тест Gate 1</p>' : ""}<p data-guru-ai-field-draft>${escapeHtml(draft)}</p>
        <button type="button" class="primary-btn" data-guru-ai-field-action="apply">Применить</button>`
      : blocked
        ? `<p>Для штатного заполнения завершите ${escapeHtml(guruGateLabel(blocked))}.</p>
          <button type="button" class="btn secondary" data-guru-ai-field-action="gate">Открыть ${escapeHtml(guruGateLabel(blocked))}</button>
          ${canTest ? '<button type="button" class="btn secondary" data-guru-ai-field-action="test">Тест Gate 1</button>' : ""}`
        : '<button type="button" class="primary-btn" data-guru-ai-field-action="generate">Подготовить черновик</button>'}`;
}

async function guruAiFieldGenerateV1(session, test) {
  if (session.busy || !guruAiFieldCurrentV1(session)) return;
  session.error = "";
  session.draft = "";
  try {
    session.blocked = guruAiFieldGateV1(session);
    if (test ? session.adapter.gateId !== "gate-1" || !guruGptFillIsLocal() : Boolean(session.blocked)) return;
    const target = guruAiFieldTargetV1(session);
    if (!target) throw new Error("Поле уже заполнено или стало недоступно.");
    if (target.missingFacts) throw new Error(target.missingFacts);
    const body = guruAiFieldRequestBodyV1(session, target);
    session.stamp = guruAiHash(body);
    session.test = test;
    session.busy = true;
    guruAiFieldRenderV1(session);
    const result = await guruGptRequest(body, { onStart: request => { session.cancel = request.cancel; } });
    if (!guruAiFieldCurrentV1(session)) return;
    const answer = result.draft && result.fields?.find(field => field.id === target.fieldId);
    if (!answer?.value?.trim() || answer.needs_confirmation || !answer.quality?.passed ||
        !Array.isArray(answer.evidence) || !answer.evidence.length ||
        !target.acceptEvidence(answer.evidence))
      throw new Error(answer?.missing?.join(" · ") || "Для заполнения поля не хватает подтверждённых сведений.");
    session.draft = answer.value.trim();
  } catch (error) {
    session.error = error.message;
  } finally {
    session.cancel = null;
    session.busy = false;
    if (guruAiFieldCurrentV1(session)) guruAiFieldRenderV1(session);
  }
}

function guruAiFieldApplyV1(session) {
  if (session.busy || !session.draft || !guruAiFieldCurrentV1(session)) return;
  try {
    session.blocked = guruAiFieldGateV1(session);
    if (session.blocked && !session.test) throw new Error("Готовность предыдущего гейта изменилась.");
    const target = guruAiFieldTargetV1(session);
    if (!target || guruAiHash(guruAiFieldRequestBodyV1(session, target)) !== session.stamp)
      throw new Error("Поле или исходные сведения изменились. Подготовьте новый черновик.");
    if (!target.write(session.draft)) throw new Error("Не удалось записать значение.");
    session.dialog.close();
  } catch (error) {
    session.draft = "";
    session.error = error.message;
    guruAiFieldRenderV1(session);
  }
}

document.addEventListener("click", event => {
  const button = event.target?.closest?.("[data-guru-ai-field]");
  if (!button || !guruGptFillIsLocal() || document.querySelector("[data-guru-ai-field-dialog]")) return;
  const key = button.dataset.guruAiField;
  const adapter = guruAiFieldAdaptersV1.get(key);
  if (!adapter || adapter.gateId !== activeGateId) return;
  const dialog = document.createElement("dialog");
  dialog.dataset.guruAiFieldDialog = "";
  dialog.setAttribute("aria-labelledby", "guru-ai-field-title");
  const session = { key, adapter, dialog, workspace: state, projectId: activeProjectId,
    productId: button.dataset.guruAiProduct, rowId: button.dataset.guruAiRow, title: adapter.label };
  document.body.append(dialog);
  try {
    const target = guruAiFieldTargetV1(session);
    if (!target) throw new Error("Поле уже заполнено или стало недоступно.");
    session.title = target.title;
    session.blocked = guruAiFieldGateV1(session);
  } catch (error) {
    session.unavailable = true;
    session.error = error.message;
  }
  dialog.addEventListener("close", () => {
    dialog.remove();
    void session.cancel?.();
  }, { once: true });
  dialog.addEventListener("click", click => {
    const action = click.target.closest("[data-guru-ai-field-action]")?.dataset.guruAiFieldAction;
    if (action === "close") dialog.close();
    else if (action === "gate" && guruAiFieldCurrentV1(session)) {
      guruAiFieldSelectProductV1(session.productId, state);
      dialog.close();
      guruNavigateToGate(session.blocked);
      guruScheduleUiPreferenceSave();
    }
    else if (action === "generate" || action === "test") void guruAiFieldGenerateV1(session, action === "test");
    else if (action === "apply") guruAiFieldApplyV1(session);
  });
  guruAiFieldRenderV1(session);
  dialog.showModal();
});

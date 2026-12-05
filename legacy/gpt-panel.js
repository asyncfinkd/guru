/* Единая панель «ИИ» — Gate 0 «Точка отсчёта».

   Одна кнопка «ИИ» в панели инструментов вместо прежних «Заполнить с GPT»
   и «Заполнить все продукты с GPT». Внутри работает прежняя логика записи
   (gpt-fill.js): структура блоков, статусы и путь записи не меняются.

   Gate 0 формирует «Стратегическую основу», поэтому ИИ здесь не просто
   заполняет пустые поля, а работает с основой как с системой. Уровни
   независимы: «Компания» или «Продукт/Услуга» выбранного продукта (данные
   компании для продукта — контекст только для чтения). Массовой обработки
   нет: компания и каждый продукт проверяются по очереди и лично.
   - Контекст — что ИИ возьмёт: заполненность уровня, ответы на вопросы о
     фактах, смысловой конспект.
   - Заполнить пустые — только поля выбранного уровня (анализ по Котлеру,
     Джобсу, Юнгу и Бернейсу, редактор).
   - Проанализировать и улучшить — смысловой конспект, противоречия, общие
     слова, вопросы о фактах, оценка каждого поля уровня и улучшения слабых
     текстов; замена только по «Принять». Ответы на вопросы сохраняются в
     служебных данных проекта (project.aiGate0V1.facts) и идут в контекст
     ИИ во всех следующих гейтах.
   - Изменения в системе — карта связей (GURU_AI_LINKS) говорит, от каких
     текстов основы зависит каждый текст. Для каждого текста хранится
     отпечаток источников, на которых он написан или подтверждён. Если
     источник изменился, текст помечается «Источники изменились» (локально,
     без запросов к модели). ИИ сравнивает «было» и «стало» по смыслу и
     либо снимает пометку (текст верен), либо предлагает точечную правку:
     «Принять», «Оставить как есть», «Открыть блок». Заполненный текст без
     согласия пользователя не меняется никогда.

   Все расчёты источников — на изолированном представлении проекта
   (guruGptIsolatedRead), отрисовка ничего не записывает. Служебные данные
   пишутся только при действиях пользователя: правка в Gate 0, запуск ИИ,
   «Принять», «Оставить как есть», «Сохранить ответы». Как и всё GPT-заполнение,
   работает только в локальном режиме (npm run dev). */

// Карта связей Gate 0: текст → тексты основы, от которых он зависит.
const GURU_AI_LINKS = Object.freeze({
  "company:brand_purpose": [],
  "company:positioning": ["company:brand_purpose"],
  "company:segments": ["company:brand_purpose", "company:positioning"],
  "company:offers": ["company:segments", "company:positioning"],
  "product:segments": ["company:segments"],
  "product:jtbd": ["product:segments", "company:segments"],
  "product:positioning": ["company:positioning", "product:jtbd"],
  "product:usp": ["product:positioning", "product:jtbd"],
  "product:offers": ["product:usp", "product:jtbd", "company:offers"],
  "product:product_description": ["product:usp", "product:jtbd", "product:positioning"],
});

const GURU_AI_LABELS = Object.freeze({
  "passport:company": "Сведения компании в Паспорте",
  "passport:assortment": "Ассортимент в Паспорте",
  "passport:product": "Сведения о позиции в Паспорте",
  "company:brand_purpose": "Цель бренда · Компания",
  "company:positioning": "Позиционирование · Компания",
  "company:segments": "Сегменты · Компания",
  "company:offers": "Оффер и CTA · Компания",
  "product:segments": "Сегмент ЦА · Продукт/Услуга",
  "product:jtbd": "JTBD · Продукт/Услуга",
  "product:positioning": "Позиционирование · Продукт/Услуга",
  "product:usp": "УТП · Продукт/Услуга",
  "product:offers": "Оффер и CTA · Продукт/Услуга",
  "product:product_description": "Описание · Продукт/Услуга",
});

// Поля Gate 0 на странице (gpt-fill.js) → текст карты связей.
const GURU_AI_COMPANY_KIND_KEYS = Object.freeze({
  brand_purpose: "company:brand_purpose", positioning: "company:positioning",
  segment: "company:segments", offer: "company:offers",
});


let guruAiPanelState = null;
let guruAiRevision = 0;
let guruAiChangedCache = null;

/* ---------- Служебные данные ---------- */

function guruAiStore(create = false) {
  const project = state?.project;
  if (!project) return null;
  if (!project.aiGate0V1 || typeof project.aiGate0V1 !== "object") {
    if (!create) return null;
    project.aiGate0V1 = { links: {}, facts: [], summaries: {} };
  }
  const store = project.aiGate0V1;
  if (create) {
    store.links ||= {};
    store.facts ||= [];
    store.summaries ||= {};
  }
  return store;
}

function guruAiPassportChanged(productIds, company) {
  const store = guruAiStore(true);
  const changes = (store.passportChanges ||= { revision: 0, products: {} });
  const revision = ++changes.revision;
  if (company === true) changes.company = revision;
  if (company === "assortment") changes.assortment = revision;
  for (const id of new Set(productIds)) changes.products[id] = revision;
  guruAiInvalidate();
}

function guruAiPassportRevisions(key, productId) {
  const changes = guruAiStore(false)?.passportChanges;
  return {
    "passport:company": changes?.company || 0,
    ...(key.startsWith("company:") ? { "passport:assortment": changes?.assortment || 0 }
      : { "passport:product": changes?.products?.[productId] || 0 }),
  };
}

function guruAiPassportProductFacts(product, workspace = state) {
  if (!product) return {};
  const ids = megaPlatformProductCategoryIds(product.id, workspace);
  const categories = (workspace.project?.productRegistryV185 || []).filter((item) => ids.includes(item.id)).map((item) => item.name);
  return { name: product.name, continuum: product.continuum || "",
    description: product.description || "", categories };
}

function guruAiPassportSourceText(key, productId) {
  if (key === "passport:company")
    return guruPassportCompanyFacts().filter(({ value }) => value).map(({ label, value }) => `${label} — ${value}`).join("\n") || "Сведения отсутствуют";
  if (key === "passport:product") {
    const product = guruAiPassportProductFacts((state.project?.catalogItemsV189 || []).find((item) => item.id === productId));
    return [product.name, GURU_PRODUCT_CONTINUUMS_V187.find(([value]) => value === product.continuum)?.[1],
      product.description, product.categories?.join(", ")].filter(Boolean).join("\n") || "Сведения отсутствуют";
  }
  return (state.project?.productRegistryV185 || []).map(({ name }) => name).filter(Boolean).join(", ") || "Категории отсутствуют";
}

function guruAiHash(value) {
  const text = typeof value === "string" ? value : JSON.stringify(value ?? null);
  let hash = 0x811c9dc5;
  for (let index = 0; index < text.length; index += 1) {
    hash ^= text.charCodeAt(index);
    hash = Math.imul(hash, 0x01000193);
  }
  return (hash >>> 0).toString(36);
}

function guruAiText(value) {
  return typeof guruV185Text === "function" ? guruV185Text(value) : String(value ?? "").trim();
}

// Текст записи: единая формулировка и все её части (JTBD, оффер, сегмент…).
function guruAiRecordText(record) {
  if (!record) return "";
  const parts = [guruAiText(record.value)];
  // Части записи могут лежать на нескольких уровнях (например, CTA оффера).
  const visit = (value, depth) => {
    if (depth > 3 || !value || typeof value !== "object" || Array.isArray(value)) return;
    for (const part of Object.values(value)) {
      if (typeof part === "string") { if (guruAiText(part)) parts.push(guruAiText(part)); }
      else visit(part, depth + 1);
    }
  };
  for (const [key, value] of Object.entries(record))
    if (!["source", "approved_sources", "gpt_draft", "history", "versions"].includes(key)) visit(value, 1);
  return [...new Set(parts.filter(Boolean))].join(" | ");
}

/* Тексты основы компании и продукта: value — действующий текст (в том числе
   унаследованный: он тоже источник), own — текст принадлежит этому уровню и
   может зависеть от источников. Только чтение, на изолированной копии. */
function guruAiTexts(productId) {
  return guruGptIsolatedRead((workspace) => {
    const value = {};
    const own = {};
    const brand = guruV349ProjectBrandPurposeRecord(workspace, false);
    const positioning = guruV308ProjectPositioningRecord(workspace, false);
    const segments = guruCompanySegmentsV360(workspace);
    const offers = guruCompanyOffersV360(workspace);
    value["company:brand_purpose"] = guruAiRecordText(brand);
    value["company:positioning"] = guruAiRecordText(positioning);
    value["company:segments"] = segments.map(guruAiRecordText).filter(Boolean).join("\n");
    value["company:offers"] = offers.map(guruAiRecordText).filter(Boolean).join("\n");
    for (const key of ["company:brand_purpose", "company:positioning", "company:segments", "company:offers"])
      own[key] = Boolean(value[key]);
    const product = productId ? guruV194Product(productId, workspace) : null;
    if (product) {
      for (const field of ["segments", "jtbd", "positioning", "usp", "offers"]) {
        const resolved = guruV194Resolve(field, product, workspace);
        value[`product:${field}`] = (resolved.records || []).map(guruAiRecordText).filter(Boolean).join("\n");
        own[`product:${field}`] = resolved.scope === "product" && Boolean(value[`product:${field}`]);
      }
      const record = guruProductDescriptionRecordV1(product, false, workspace);
      const description = guruAiText(record?.confirmation_status === "confirmed" ? record.value : record?.draft ?? record?.value);
      value["product:product_description"] = description;
      own["product:product_description"] = Boolean(description);
    }
    return { value, own };
  });
}

function guruAiStoreKey(key, productId) {
  return key.startsWith("product:") ? `${productId}:${key}` : key;
}

function guruAiSourcesOf(key, texts) {
  return Object.fromEntries((GURU_AI_LINKS[key] || []).map((source) => [source, texts.value[source] || ""]));
}

// Отпечатки для текстов, у которых их ещё нет: отправная точка отслеживания.
function guruAiEnsureBaselines(productId, texts = null) {
  const current = texts || guruAiTexts(productId);
  if (!current) return false;
  let added = false;
  for (const key of Object.keys(GURU_AI_LINKS)) {
    if (!current.own[key] || (key.startsWith("product:") && !productId)) continue;
    const store = guruAiStore(true);
    const storeKey = guruAiStoreKey(key, productId);
    if (store.links[storeKey]) continue;
    store.links[storeKey] = { sources: guruAiSourcesOf(key, current), at: new Date().toISOString() };
    added = true;
  }
  return added;
}

// Текст проверен (написан, подтверждён, оставлен как есть): новый отпечаток.
function guruAiMarkReviewed(key, productId, texts = null) {
  const current = texts || guruAiTexts(productId);
  if (!current) return;
  guruAiStore(true).links[guruAiStoreKey(key, productId)] =
    { sources: guruAiSourcesOf(key, current), passportRevisions: guruAiPassportRevisions(key, productId), at: new Date().toISOString() };
  guruAiInvalidate();
}

function guruAiInvalidate() {
  guruAiRevision += 1;
  guruAiChangedCache = null;
}

/* Тексты, у которых изменились источники (выбранный продукт и компания). */
function guruAiChanged(productId = guruV194SelectedProduct(state)?.id || "") {
  const projectId = state?.project?.id || activeProjectId || "";
  if (guruAiChangedCache && guruAiChangedCache.revision === guruAiRevision &&
      guruAiChangedCache.productId === productId && guruAiChangedCache.projectId === projectId &&
      guruAiChangedCache.workspace === state) return guruAiChangedCache.list;
  const store = guruAiStore(false);
  const links = store?.links || {};
  const list = [];
  const texts = (store?.passportChanges || Object.keys(links).length) ? guruAiTexts(productId) : null;
  if (texts) {
    for (const key of Object.keys(GURU_AI_LINKS)) {
      if (!texts.own[key] || (key.startsWith("product:") && !productId)) continue;
      const baseline = links[guruAiStoreKey(key, productId)];
      const now = guruAiSourcesOf(key, texts);
      const before = { ...(baseline?.sources || now) };
      const changed = Object.keys(now).filter((source) =>
        guruAiHash(before[source] || "") !== guruAiHash(now[source] || ""));
      for (const [source, revision] of Object.entries(guruAiPassportRevisions(key, productId))) {
        if (revision <= (baseline?.passportRevisions?.[source] || 0)) continue;
        changed.push(source);
        before[source] = "Факт изменён после предыдущей проверки";
        now[source] = guruAiPassportSourceText(source, productId);
      }
      if (changed.length) list.push({ key, productId, before, now, changed, text: texts.value[key] });
    }
  }
  guruAiChangedCache = { revision: guruAiRevision, productId, projectId, workspace: state, list };
  return list;
}

/* ---------- Пометка «Источники изменились» ---------- */

const GURU_AI_CHANGED_HTML = '<span class="guru-gpt-status guru-ai-changed" data-guru-ai-changed title="Источники этого текста изменились. Откройте «ИИ»: проверка связанных текстов.">Источники изменились</span>';

function guruAiCompanyHead(key) {
  const kind = Object.entries(GURU_AI_COMPANY_KIND_KEYS).find(([, value]) => value === key)?.[0];
  const config = GURU_GPT_FILL_COMPANY_KINDS.find((item) => item.kind === kind);
  if (!config) return null;
  const field = document.querySelector(`#contentArea [data-${guruGptFillDataAttr(config.field)}]`);
  return field?.closest("details.gate0-card")?.querySelector(":scope > summary") || null;
}

function guruAiRefreshMarks() {
  if (!guruGptFillIsLocal() || activeView !== "gate" || activeGateId !== "gate-0" || !state?.project) return;
  const changed = new Set(guruAiChanged().map((item) => item.key));
  const heads = [];
  for (const section of document.querySelectorAll("#contentArea section.gate0-scope-field-v194[data-gate0-scope-field-row]")) {
    const head = section.querySelector(".gate0-scope-field-head-v194");
    if (head) heads.push([`product:${section.dataset.gate0ScopeFieldRow}`, head]);
  }
  for (const key of Object.values(GURU_AI_COMPANY_KIND_KEYS)) {
    const head = guruAiCompanyHead(key);
    if (head) heads.push([key, head]);
  }
  for (const [key, head] of heads) {
    const pill = head.querySelector(":scope > [data-guru-ai-changed]");
    if (changed.has(key) && !pill) head.insertAdjacentHTML("beforeend", GURU_AI_CHANGED_HTML);
    if (!changed.has(key) && pill) pill.remove();
  }
  const button = document.querySelector("#workspaceToolbar [data-guru-ai]");
  if (button) button.textContent = changed.size ? `ИИ · изменений ${changed.size}` : "ИИ";
}

let guruAiMarksQueued = false;
function guruAiQueueMarks() {
  if (guruAiMarksQueued) return;
  guruAiMarksQueued = true;
  setTimeout(() => {
    guruAiMarksQueued = false;
    guruAiRefreshMarks();
    if (guruAiPanelState && document.getElementById("guruAiPanel") && !guruAiPanelState.saving) guruAiRenderSoon();
  }, 0);
}

// Ключ карты связей для поля Gate 0 на странице.
function guruAiKeyOfElement(element) {
  const row = element.closest?.("#contentArea section[data-gate0-scope-field-row]")?.dataset.gate0ScopeFieldRow;
  if (row) return GURU_AI_LINKS[`product:${row}`] ? `product:${row}` : "";
  for (const kind of GURU_GPT_FILL_COMPANY_KINDS)
    if (element.dataset?.[kind.field] !== undefined) return GURU_AI_COMPANY_KIND_KEYS[kind.kind] || "";
  return "";
}

/* Правка в Gate 0. До первой правки продукта фиксируем отпечатки (иначе
   нечего было бы сравнивать). После правки текст считается проверенным
   пользователем — его отпечаток обновляется, а зависимые тексты получают
   пометку. Пересчёт — после паузы в наборе, а не на каждую клавишу. */
const guruAiTrackedV1 = new WeakMap();
function guruAiTrackBeforeEdit() {
  const productId = guruV194SelectedProduct(state)?.id || "";
  let tracked = guruAiTrackedV1.get(state);
  if (!tracked) guruAiTrackedV1.set(state, tracked = new Set());
  if (tracked.has(productId)) return productId;
  tracked.add(productId);
  try { guruAiEnsureBaselines(productId); } catch (error) { console.warn("ИИ: отпечатки не сохранены", error); }
  return productId;
}

const guruAiReviewedPendingV1 = new Map();
let guruAiReviewedTimerV1 = 0;
function guruAiAfterEdit(productId, key) {
  if (key) guruAiReviewedPendingV1.set(`${productId}\n${key}`, { productId, key });
  clearTimeout(guruAiReviewedTimerV1);
  guruAiReviewedTimerV1 = setTimeout(() => {
    const items = [...guruAiReviewedPendingV1.values()];
    guruAiReviewedPendingV1.clear();
    const current = guruV194SelectedProduct(state)?.id || "";
    items.filter((item) => item.productId === current || item.key.startsWith("company:"))
      .forEach((item) => guruAiMarkReviewed(item.key, current));
    guruAiInvalidate();
    guruAiQueueMarks();
  }, 350);
}

for (const type of ["input", "change"]) {
  window.addEventListener(type, (event) => {
    const element = event.target;
    if (guruAiBatchWriting || !guruGptFillIsLocal() || activeView !== "gate" || activeGateId !== "gate-0" || !element?.closest?.("#contentArea") ||
        !element.matches?.("input, textarea, select")) return;
    const productId = guruAiTrackBeforeEdit();
    guruAiAfterEdit(productId, guruAiKeyOfElement(element));
  }, true);
}

// Кнопки Gate 0 («+ Добавить», удаление, утверждение) тоже меняют основу.
window.addEventListener("click", (event) => {
  if (!guruGptFillIsLocal() || activeView !== "gate" || activeGateId !== "gate-0" ||
      !event.target.closest?.("#contentArea button")) return;
  guruAiAfterEdit(guruAiTrackBeforeEdit(), "");
}, true);

const __guruAiPrevFieldHtml = guruV194FieldHtml;
guruV194FieldHtml = function (field, product) {
  const html = __guruAiPrevFieldHtml.apply(this, arguments);
  if (!guruGptFillIsLocal() || !product?.id || html.includes("data-guru-ai-changed") ||
      !guruAiChanged(product.id).some((item) => item.key === `product:${field}`)) return html;
  const template = document.createElement("template");
  template.innerHTML = html;
  const head = template.content.querySelector(".gate0-scope-field-head-v194");
  if (!head) return html;
  head.insertAdjacentHTML("beforeend", GURU_AI_CHANGED_HTML);
  return template.innerHTML;
};

/* ---------- Контекст ИИ: факты и конспект ---------- */

function guruAiFacts(productId) {
  return (guruAiStore(false)?.facts || [])
    .filter((fact) => guruAiText(fact.answer) && (!fact.product_id || fact.product_id === productId))
    .map((fact) => ({ question: fact.question, answer: fact.answer }));
}

// Отпечаток всей основы: конспект актуален, пока он не изменился.
function guruAiFingerprint(productId) {
  const texts = guruAiTexts(productId);
  return texts ? guruAiHash(texts.value) : "";
}

function guruAiSummary(productId) {
  const summary = guruAiStore(false)?.summaries?.[productId || "company"];
  if (!summary) return { status: "none", summary: null };
  return { status: summary.fingerprint === guruAiFingerprint(productId) ? "fresh" : "stale", summary };
}

// Для запросов ИИ: факты и (только актуальный) конспект.
function guruAiContextFor(productId) {
  const context = {};
  const facts = guruAiFacts(productId);
  if (facts.length) context.confirmed_facts = facts;
  const unanswered = guruAiStore(false)?.unanswered?.[productId || "company"];
  if (unanswered?.length) context.unanswered_questions = unanswered;
  // Все уже заданные вопросы (с ответом и без): повторно не спрашивать.
  const asked = [...facts.map((fact) => fact.question), ...(unanswered || [])];
  if (asked.length) context.asked_questions = [...new Set(asked)];
  const { status, summary } = guruAiSummary(productId);
  if (status === "fresh") context.meaning_summary = { company: summary.company, product: summary.product };
  return context;
}

const __guruAiPrevProjectContext = guruGptFillProjectContext;
guruGptFillProjectContext = function (options = {}) {
  const context = __guruAiPrevProjectContext.apply(this, arguments);
  // Уровень «Компания»: только факты и конспект компании.
  const product = options.section === "company" ? null : guruV194SelectedProduct(state);
  if (product) context.selected_product = { ...context.selected_product, ...guruAiPassportProductFacts(product) };
  return { ...context, ...guruAiContextFor(product?.id || "") };
};

// Следующие гейты получают те же факты и конспект вместе с основой.
const __guruAiPrevFoundation = guruGptStrategicFoundation;
guruGptStrategicFoundation = function (product) {
  const foundation = __guruAiPrevFoundation.apply(this, arguments);
  const extra = guruAiContextFor(product?.id || "");
  foundation.company.passport = Object.fromEntries(guruPassportCompanyFacts().map(({ key, value }) => [key, value]));
  if (product) foundation.product.catalog_facts = guruAiPassportProductFacts(product);
  if (extra.confirmed_facts) foundation.product.confirmed_facts = extra.confirmed_facts;
  if (extra.meaning_summary) foundation.meaning_summary = extra.meaning_summary;
  return foundation;
};

// После заполнения всё написанное согласовано: отпечатки по текущим источникам.
const __guruAiPrevProductPass = guruGptFillProductPass;
guruGptFillProductPass = async function () {
  const report = await __guruAiPrevProductPass.apply(this, arguments);
  if (report?.filled?.length) {
    const productId = report.product?.id || "";
    const texts = guruAiTexts(productId);
    const keys = new Set(report.filled.map((field) => field.locate.type === "company"
      ? GURU_AI_COMPANY_KIND_KEYS[field.locate.kind]
      : field.locate.type === "description" ? "product:product_description" : `product:${field.locate.row}`));
    for (const key of keys) if (key && GURU_AI_LINKS[key] && texts?.own[key]) guruAiMarkReviewed(key, productId, texts);
    guruAiEnsureBaselines(productId, texts);
    flashSaving();
  }
  return report;
};

/* ---------- Запросы к серверу ---------- */

// Запрос к GPT с ходом работы в реальном времени (guruGptRequest, gpt-fill.js).
function guruAiRequest(body) {
  return guruGptRequest(body);
}

// Обновляется только блок индикатора: ответы в полях панели не теряются.
guruGptOnProgress((progress) => {
  const box = document.querySelector("#guruAiPanel [data-guru-ai-progress]");
  if (box) box.innerHTML = guruGptProgressHtml(progress);
});

function guruAiFieldsOf(key, fields) {
  return fields.filter((field) => {
    const locate = field.locate;
    if (locate.type === "company") return GURU_AI_COMPANY_KIND_KEYS[locate.kind] === key;
    if (locate.type === "description") return key === "product:product_description";
    return locate.type === "product" && `product:${locate.row}` === key;
  });
}

function guruAiShort(text, max = 220) {
  const value = guruAiText(text).replace(/\s*\n+\s*/g, " · ");
  return value.length > max ? `${value.slice(0, max - 1)}…` : value;
}

/* ---------- Панель ----------
   Два независимых уровня (s.scope):
   - «company» — только данные компании: заполнение, анализ, улучшения,
     изменения и вопросы по компании; данные продуктов не передаются;
   - «product» — только данные выбранного продукта/услуги; данные компании
     (например, сегменты) идут как контекст только для чтения и не меняются.
   Массовой обработки нет: компания и каждый продукт проверяются по очереди. */

function guruAiPanelElement() {
  let panel = document.getElementById("guruAiPanel");
  if (!panel) {
    panel = document.createElement("section");
    panel.id = "guruAiPanel";
    panel.className = "guru-gpt-card guru-ai-panel";
    panel.setAttribute("role", "dialog");
    panel.setAttribute("aria-label", "ИИ · Gate 0");
    document.body.appendChild(panel);
  }
  return panel;
}

// Ключ результатов и конспекта уровня: «company» или id продукта.
function guruAiOwner(s) {
  return s.scope === "company" ? "company" : s.productId;
}

function guruAiFieldsOfScope(fields, s) {
  return fields.filter((field) => field.section === (s.scope === "company" ? "company" : "product"));
}

async function guruAiPanelOpen() {
  if (!state?.project || guruGptFillRunning) return;
  await guruGptFillOpenGate0();
  const product = guruV194SelectedProduct(state);
  const productId = product?.id || "";
  // ИИ читает поля со страницы: поля выбранного продукта должны быть отрисованы.
  if (productId && !document.querySelector("#contentArea section[data-gate0-scope-field-row]"))
    await guruGptFillSelectProduct(productId);
  const previous = guruAiPanelState;
  if (!previous || previous.domain === "unit" || previous.productId !== productId || previous.workspace !== state) {
    guruAiPanelState = { workspace: state, productId, productName: product?.name || "",
      scope: previous?.workspace === state && previous.scope === "company" ? "company" : productId ? "product" : "company",
      busy: "", error: "", message: "", analysis: null, review: null, answers: {}, improveEdits: {}, undo: [] };
  }
  // Отправная точка отслеживания изменений для этого продукта и компании.
  if (guruAiEnsureBaselines(productId)) flashSaving();
  guruAiInvalidate();
  guruAiRender();
  if(guruAiPanelState.domain!=='unit'&&!guruAiPanelState.busy)void guruAiDraftV3(guruAiPanelState,guruGptFillCollect().some(f=>f.section===guruAiPanelState.scope&&f.target)?'fill':'improve');
}

function guruAiPanelClose() {
  document.getElementById("guruAiPanel")?.remove();
}

/* ---------- Интерфейс панели ----------
   Принципы (Apple Human Interface Guidelines): один выделенный следующий шаг;
   состояние видно сразу, без поиска; подтверждение — только при замене
   текстов, остальное — с возможностью отмены; промежуточные результаты
   (конспект, оценка полей, факты) — в одном свёрнутом блоке «Подробнее».
   Панель отвечает на пять вопросов: что ИИ сделал, что предложил, что ждёт
   решения, что принято и сохранено, закончен ли процесс. */

function guruAiSummaryHtml(title, summary) {
  if (!summary) return "";
  const rows = [["client", "Клиент"], ["task", "Задача"], ["promise", "Обещание"], ["difference", "Отличие"], ["proof", "Доказательство"], ["tone", "Тон"]]
    .filter(([key]) => guruAiText(summary[key]));
  if (!rows.length) return "";
  return `<div class="guru-ai-summary"><b>${guruGptCardEscape(title)}</b>${rows.map(([key, label]) =>
    `<p><span>${label}:</span> ${guruGptCardEscape(summary[key])}</p>`).join("")}</div>`;
}

// Тексты выбранного уровня, у которых изменились источники.
function guruAiChangesOfScope(s) {
  return guruAiChanged(s.productId).filter((change) => change.key.startsWith(s.scope === "company" ? "company:" : "product:"));
}

/* Результаты уровня хранятся в служебных данных проекта:
   project.aiGate0V1.reviews.company — компания, reviews[productId] — продукт.
   Это только предложения: тексты основы меняются лишь по «Принять». */
function guruAiReviews(create = false) {
  const store = guruAiStore(create);
  if (!store) return null;
  if (create) store.reviews ||= {};
  return store.reviews || null;
}

function guruAiReviewOf(s, create = false) {
  if (s.domain === "unit") return guruAiSessionStore(s, create)?.reviews?.[s.productId] || null;
  const owner = guruAiOwner(s);
  const reviews = guruAiReviews(create);
  let review = reviews?.[owner];
  if (review && review.scope !== s.scope) review = null;
  if (!review && create) review = reviews[owner] = { scope: s.scope, stage: "done", at: new Date().toISOString(), items: [], accepted: 0 };
  return review || null;
}

// Правки уровня (улучшения, заполнения, согласование связанных текстов).
function guruAiImprovementItems(s) {
  const owner = guruAiOwner(s);
  const review = guruAiReviewOf(s);
  if (!review || (review.stage === "awaiting_facts" && s.domain !== "unit")) return [];
  return (review.items || []).filter(item=>!review.draftV3||!item.needs_confirmation||(item.proposal&&item.value)).map((item) => ({ ...item, key: `${owner}|${item.id}`, owner }));
}

const GURU_AI_LENS_LABELS = Object.freeze({
  purpose: "назначение поля", limits: "лимиты", consistency: "связи с другими полями", kotler: "Котлер",
  jobs: "Джобс", jung: "Юнг", bernays: "Бернейс", language: "язык и штампы",
});

// Факты уровня: компании — без продукта, продукта — только этого продукта.
function guruAiScopeFacts(s) {
  const productId = s.scope === "company" ? "" : s.productId;
  return guruAiSessionStore(s, false)?.facts?.filter((fact) => (fact.product_id || "") === productId) || [];
}

/* Сохранение ответов как фактов уровня: новый вопрос — новая запись, тот же
   вопрос — обновление ответа. Возвращает число реально изменённых фактов. */
function guruAiSaveFactEntries(s, entries) {
  const store = guruAiSessionStore(s, true);
  const productId = s.scope === "company" ? "" : s.productId;
  const period = s.domain === "unit" ? guruAiUnitSnapshot(s).model.business : null;
  const sourcePeriod = period?.periodStart && period?.periodEnd ? {start:period.periodStart,end:period.periodEnd} : null;
  const now = new Date().toISOString();
  let saved = 0;
  for (const entry of entries) {
    const answer = guruAiText(entry.answer);
    const question = guruAiText(entry.question);
    if (!question) continue;
    const fact = store.facts.find((item) => (item.product_id || "") === productId &&
      (s.domain === "unit" && entry.id ? item.id === entry.id : item.question === question &&
      (s.domain !== "unit" || JSON.stringify(item.source_period || null) === JSON.stringify(sourcePeriod))));
    if (fact) {
      if (answer && fact.answer !== answer) { fact.answer = answer; fact.at = now; saved += 1; }
      continue;
    }
    if (!answer) continue;
    store.facts.push({ id: `fact-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 6)}`, question, answer,
      why: entry.why || "", field_ids: entry.field_ids || [], product_id: productId, at: now, ...(s.domain === "unit" ? {source_period:sourcePeriod} : {}) });
    saved += 1;
  }
  // Отвеченное больше не считается «без ответа».
  const unanswered = store.unanswered?.[guruAiOwner(s)];
  if (unanswered) store.unanswered[guruAiOwner(s)] = unanswered.filter((question) =>
    !store.facts.some((fact) => (fact.product_id || "") === productId && fact.question === question));
  return saved;
}

// Работа ИИ, приостановленная до ответов о фактах: заполнение или улучшение.
function guruAiPending(s) {
  const owner = guruAiOwner(s);
  const store = guruAiSessionStore(s, false);
  const fill = store?.pendingFill?.[owner];
  if (fill && !fill.nonblockingDraft && fill.scope === s.scope) return { kind: "fill", questions: fill.questions || [], at: fill.at };
  const review = guruAiReviewOf(s);
  if (review?.stage === "awaiting_facts") return { kind: "improve", questions: review.questions || [], at: review.at };
  return null;
}

function guruAiFieldNames(fieldIds, fieldsById) {
  return (fieldIds || []).map((id) => fieldsById.get(id)).filter(Boolean).map((field) => field.name).join(", ");
}

/* Состояние уровня — одна модель для карточки состояния и следующего шага. */
// Отпечаток текстов уровня: изменились после анализа — результаты устарели.
function guruAiLevelFingerprint(s) {
  if (s.domain === "unit") return guruAiUnitSnapshot(s).serialized;
  return guruAiFingerprint(s.scope === "company" ? "" : s.productId);
}

function guruAiStatus(s, fields) {
  if (s.domain === "unit") return guruAiUnitStatus(s, fields);
  const review = guruAiReviewOf(s);
  const pending = guruAiPending(s);
  const stale = Boolean(review?.fingerprint && review.stage !== "awaiting_facts" && guruAiLevelFingerprint(s) !== review.fingerprint);
  // Порядок предложений = порядок полей в Gate 0.
  const order = new Map(fields.map((field, index) => [field.id, index]));
  const items = stale ? [] : guruAiImprovementItems(s).sort((a, b) => (order.get(a.id) ?? 999) - (order.get(b.id) ?? 999));
  const changes = guruAiChangesOfScope(s);
  const owner = guruAiOwner(s);
  const summary = guruAiSummary(owner === "company" ? "" : owner);
  const empty = guruAiFieldsOfScope(fields, s).filter((field) => field.target).length;
  const evaluations = review?.evaluations || [];
  let next;
  if (s.busy) next = "busy";
  else if (pending) next = "continue";
  else if (stale) next = "stale";
  else if (items.length) next = "accept";
  else if (changes.length) next = "sync";
  else if (review && ["analyzed", "applying"].includes(review.stage)) next = "apply";
  else next = "improve";
  return {
    review, pending, items, changes, empty, next, stale,
    analyzed: Boolean(review?.evaluated || review?.evaluations?.length),
    stale: summary.status === "stale",
    keep: evaluations.filter((item) => item.verdict === "keep").length,
    facts: guruAiScopeFacts(s).length,
    accepted: review?.accepted || 0,
  };
}

// Склонение: 1 правка, 2 правки, 5 правок.
function guruAiPlural(count, one, few, many) {
  const mod10 = count % 10;
  const mod100 = count % 100;
  const word = mod10 === 1 && mod100 !== 11 ? one : mod10 >= 2 && mod10 <= 4 && (mod100 < 12 || mod100 > 14) ? few : many;
  return `${count} ${word}`;
}

function guruAiStatusHtml(s, status) {
  const { review, pending, items, changes, next } = status;
  if(review?.draftV3)return '<section class="guru-ai-status"><p role="status">Сгенерировано '+(review.items||[]).filter(i=>i.value).length+' полей. Требуют подтверждения: '+(review.items||[]).filter(i=>i.needs_confirmation).length+'.</p>'+(s.undo.length?'<button type="button" class="guru-ai-link" data-guru-ai-undo>Отменить применение</button>':'')+'</section>';
  if (s.domain === "unit") {
    const title = s.busy || (status.stale ? "Расчёт изменился после заполнения" : review ? "Заполнение по источникам завершено" : "Автоматическое заполнение по источникам");
    return `<section class="guru-ai-status"><p class="guru-ai-headline" role="status">${guruGptCardEscape(title)}</p>${s.undo.length ? '<button type="button" class="guru-ai-link" data-guru-ai-undo>Отменить заполнение</button>' : ''}</section>`;
  }
  const time = (at) => at ? new Date(at).toLocaleString("ru-RU", { day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit" }) : "";
  // Итог процесса — одна строка: закончен ли он и что делать дальше.
  const headline = next === "busy" ? "ИИ работает…"
    : next === "continue" ? `Нужны факты: ${guruAiPlural(pending.questions.length, "вопрос", "вопроса", "вопросов")}. Ответьте, и ИИ продолжит`
      : next === "accept" ? `Ждут вашего решения: ${guruAiPlural(items.length, "правка", "правки", "правок")}`
        : next === "sync" ? `Связанные тексты изменились: ${changes.length}. Проверьте их согласованность`
          : next === "apply" ? "Анализ готов. Осталось подготовить правки"
            : next === "stale" ? "Основа изменилась после анализа: прежние правки сняты, проверьте снова"
            : status.analyzed && !status.stale ? "✓ Готово: уровень проверен, все решения приняты"
              : status.stale ? "Основа изменилась после проверки. Проверьте снова"
                : "Ещё не проверялось";
  const done = status.analyzed
    ? `✓ Проверено полей: ${review.evaluated || 0}, точных ${status.keep}${review.at ? ` · ${time(review.at)}` : ""}`
    : "○ Проверка ещё не запускалась";
  const facts = pending
    ? `? Известно фактов: ${status.facts}, нужны ответы: ${pending.questions.length}`
    : `✓ Известно фактов: ${status.facts}`;
  const decisions = `${items.length ? `✎ Ждут решения: ${items.length}` : "✓ Нерешённых правок нет"}${status.accepted ? ` · принято и сохранено: ${status.accepted}` : ""}`;
  return `<section class="guru-ai-status" data-guru-ai-status data-next="${next}">
    <p class="guru-ai-headline" role="status">${guruGptCardEscape(headline)}</p>
    <ul class="guru-ai-checklist">
      <li>${guruGptCardEscape(done)}</li>
      <li>${guruGptCardEscape(facts)}</li>
      <li>${guruGptCardEscape(decisions)}${s.undo.length ? ` <button type="button" class="guru-ai-link" data-guru-ai-undo ${s.busy ? "disabled" : ""}>Отменить принятые</button>` : ""}</li>
    </ul>
  </section>`;
}

// Вопросы о фактах — только когда ИИ без них не может продолжить.
function guruAiPendingHtml(s, status, fieldsById) {
  const { pending } = status;
  const note = s.domain === "unit" ? "Один вопрос за раз. Укажите известные значения; если сведений нет, так и напишите. Расчёт не изменится до принятия предложений." : "ИИ изучил данные и остановился: без этих фактов текст не будет достоверным. Работа продолжится с того же места. Пустой ответ означает «неизвестно»: ИИ не будет это придумывать.";
  return `<section class="guru-ai-section" data-guru-ai-pending>
    <p class="guru-gpt-card-note">${guruGptCardEscape(note)}</p>
    ${pending.questions.map((question, index) => `<label class="guru-gpt-card-instruction">
      <span>${guruGptCardEscape(question.question)}</span>
      ${question.field_ids?.length ? `<small>Нужно для: ${guruGptCardEscape(guruAiFieldNames(question.field_ids, fieldsById))}</small>` : ""}
      <textarea data-guru-ai-pending-answer="${index}" rows="2" placeholder="Ответ или оставьте пустым">${guruGptCardEscape(s.pendingAnswers?.[index] ?? "")}</textarea>
    </label>`).join("")}
    <div class="guru-gpt-card-actions">
      <button type="button" class="primary-btn" data-guru-ai-continue="answers" ${s.busy ? "disabled" : ""}>Продолжить</button>
      <button type="button" class="guru-ai-link" data-guru-ai-cancel-pending ${s.busy ? "disabled" : ""}>Отменить</button>
    </div>
  </section>`;
}

// Единый список правок: улучшение, заполнение, согласование связанного текста.
function guruAiProposalsHtml(s, status, fieldsById) {
  const items = status.items;
  return `<section class="guru-ai-section" data-guru-ai-improvements>
    <ol class="guru-ai-proposals">${items.map((item) => {
      const field = fieldsById.get(item.id);
      const stale = field && guruAiText(field.value) !== guruAiText(item.current);
      const label = item.kind === "sync" ? "Согласовать" : guruAiText(item.current) ? "Улучшить" : "Заполнить";
      return `<li class="guru-ai-proposal-item" data-guru-ai-improvement="${guruGptCardEscape(item.key)}">
        <div class="guru-ai-proposal-head"><b>${guruGptCardEscape(`${label}: ${item.name}`)}</b><small>${guruGptCardEscape(item.block)}</small></div>
        ${guruAiText(item.current) ? `<small class="guru-ai-before">Было: ${guruGptCardEscape(item.current)}</small>` : ""}
        ${s.domain === "unit" && field?.kind === "row" ? guruAiUnitPreview(field, item.value) : `<textarea data-guru-ai-improve-edit="${guruGptCardEscape(item.key)}" rows="2" aria-label="${s.domain === "unit" ? "Предлагаемое значение" : "Предлагаемый текст"}: ${guruGptCardEscape(item.name)}">${guruGptCardEscape(s.improveEdits?.[item.key] ?? item.value)}</textarea>`}
        ${item.why ? `<small>${guruGptCardEscape(item.why)}</small>` : ""}
        ${stale ? "<small><b>Поле уже изменено после анализа: правка устарела.</b></small>" : !field ? `<small>${s.domain === "unit" ? "Поле больше не существует в этом расчёте." : "Поле не на экране: откройте его раздел в Gate 0."}</small>` : ""}
        <div class="guru-gpt-card-actions">
          ${stale || !field ? "" : `<button type="button" class="btn secondary" data-guru-ai-improve-accept="${guruGptCardEscape(item.key)}" ${s.busy ? "disabled" : ""}>${item.proposal ? "Оставить предложенное" : "Принять"}</button>`}
          <button type="button" class="guru-ai-link" data-guru-ai-improve-reject="${guruGptCardEscape(item.key)}" ${item.proposal && field && !stale ? `data-guru-ai-own="${guruGptCardEscape(item.id)}"` : ""} ${s.busy ? "disabled" : ""}>${stale ? "Убрать" : item.proposal ? "Свой вариант" : item.kind === "sync" ? "Оставить как есть" : "Отклонить"}</button>
          ${field ? `<button type="button" class="guru-ai-link" data-guru-ai-improve-open="${guruGptCardEscape(item.id)}">Показать поле</button>` : ""}
          ${s.domain === "unit" ? '<button type="button" class="guru-ai-link" data-guru-ai-correct>Исправить ответ</button>' : ""}
        </div>
      </li>`;
    }).join("")}</ol>
  </section>`;
}

// Главное действие — одно и всегда видно; подпись говорит, что произойдёт.
function guruAiPrimaryHtml(s, status) {
  const { next, items, changes, review } = status;
  if (next === "busy" || next === "continue") return "";
  const label = status.review?.draftV3&&next==="accept"?`Применить (${items.filter((item)=>!item.proposal).length})`:s.domain === "unit" && s.error ? "Повторить запрос" : next === "accept" ? `Принять все (${items.length})`
    : next === "stale" ? "Проверить снова по актуальным данным"
    : next === "sync" ? `Проверить связанные тексты (${changes.length})`
      : next === "apply" ? "Подготовить правки"
        : status.analyzed ? "Проверить снова" : s.domain === "unit" ? "Заполнить по источникам" : "Проверить и улучшить";
  const hint = s.domain === "unit" ? "ИИ заполнит пустые поля по данным выбранного продукта. Основание каждого значения появится в результате." : next === "accept" ? "Тексты заменятся в полях со статусом «Нужно подтвердить». Можно отменить."
    : next === "sync" ? "ИИ сравнит, что изменилось в источниках, и предложит правку только там, где текст устарел."
      : next === "apply" ? "Правки по готовому анализу и сохранённым фактам, без повторного анализа."
        : "ИИ оценит каждое поле, при нехватке фактов задаст вопросы и предложит правки. Ничего не заменится без вашего решения.";
  const fill = s.domain !== "unit" && status.empty && next !== "accept"
    ? `<button type="button" class="guru-ai-link" data-guru-ai-fill ${s.busy ? "disabled" : ""}>Заполнить пустые сразу (${status.empty})</button>` : "";
  return `<section class="guru-ai-section guru-ai-primary">
    <button type="button" class="primary-btn" data-guru-ai-primary="${next}" ${s.busy ? "disabled" : ""}>${guruGptCardEscape(label)}</button>
    <small>${guruGptCardEscape(hint)}</small>
    ${fill}
  </section>`;
}

/* «Подробнее»: всё промежуточное и справочное — в одном свёрнутом блоке.
   Факты здесь можно поправить; вопросы появляются только когда нужны. */
function guruAiDetailsHtml(s, status, fieldsById) {
  const review = status.review;
  const facts = guruAiScopeFacts(s);
  const evaluations = review?.evaluations || [];
  const verdictLabel = { keep: "✓ точный текст", improve: "✎ есть недостатки", empty: "○ пусто" };
  const time = (at) => at ? new Date(at).toLocaleTimeString("ru-RU", { hour: "2-digit", minute: "2-digit" }) : "";
  const parts = [
    review?.summary ? guruAiSummaryHtml("Смысловой конспект", s.scope === "company" ? review.summary.company : review.summary.product) : "",
    evaluations.length ? `<div class="guru-ai-summary"><b>Оценка каждого поля (${evaluations.length})</b>${evaluations.map((item) =>
      `<p><b>${guruGptCardEscape(verdictLabel[item.verdict] || item.verdict)}</b> · ${guruGptCardEscape(item.name)}${item.issues?.length && item.verdict !== "empty" ? `<br><small>${guruGptCardEscape(item.issues.join(" "))}</small>` : ""}</p>`).join("")}</div>` : "",
    review?.rejected?.length ? `<div class="guru-ai-summary"><b>Правки, которые редактор не пропустил (${review.rejected.length})</b>${review.rejected.map((item) =>
      `<p>${guruGptCardEscape(item.name)}<br><small>${guruGptCardEscape(item.reason)}</small></p>`).join("")}</div>` : "",
    facts.length ? `<div class="guru-ai-summary" data-guru-ai-questions><b>Факты (${facts.length})</b>
      ${facts.map((fact) => `<label class="guru-gpt-card-instruction">
        <span>${guruGptCardEscape(fact.question)}</span>
        ${s.domain === "unit" && fact.source_period ? `<small>Ответ за период ${guruGptCardEscape(fact.source_period.start)} — ${guruGptCardEscape(fact.source_period.end)}. Для другого периода подтвердите сведения заново.</small>` : ""}
        <textarea data-guru-ai-answer="${guruGptCardEscape(fact.id)}" rows="2" ${s.busy ? "disabled" : ""}>${guruGptCardEscape(s.answers[fact.id] ?? fact.answer)}</textarea>
        <small data-guru-ai-fact-feedback>✓ Записано${fact.at ? ` в ${time(fact.at)}` : ""}</small>
      </label>`).join("")}
      <p class="guru-gpt-card-status">Изменения в фактах сохраняются автоматически.</p>
    </div>` : "",
  ].filter(Boolean);
  if (!parts.length) return "";
  return `<details class="guru-ai-details" data-guru-ai-details ${s.detailsOpen ? "open" : ""}>
    <summary>Подробнее: конспект, оценка полей, факты</summary>
    ${parts.join("")}
  </details>`;
}

// Перерисовка панели — не чаще раза в кадр: сбор полей и разметка дорогие.
let guruAiRenderFrame = 0;
function guruAiRenderSoon() {
  if (guruAiRenderFrame) return;
  guruAiRenderFrame = requestAnimationFrame(() => { guruAiRenderFrame = 0; guruAiRender(); });
}

function guruAiRender() {
  const s = guruAiPanelState;
  if (!s) return;
  if (guruAiRenderFrame) { cancelAnimationFrame(guruAiRenderFrame); guruAiRenderFrame = 0; }
  if (s.workspace !== state || activeGateId !== (s.domain === "unit" ? "gate-1" : "gate-0") || (guruV194SelectedProduct(state)?.id || "") !== s.productId) {
    guruAiPanelClose();
    return;
  }
  if (!s.productId) s.scope = "company";
  // Поля со страницы собираются один раз на перерисовку.
  const fields = s.domain === "unit" ? guruAiUnitFields(s) : guruGptFillCollect();
  const fieldsById = new Map(fields.map((field) => [field.id, field]));
  const status = guruAiStatus(s, fields);
  const panel = guruAiPanelElement();
  const scroll = panel.scrollTop;
  const priceEditor = document.activeElement?.matches('#guruAiPanel [data-unit-sale-price]') ? document.activeElement : null;
  const selection = priceEditor && [priceEditor.selectionStart,priceEditor.selectionEnd];
  panel.setAttribute("aria-label", s.domain === "unit" ? "ИИ · Юнит-экономика" : "ИИ · Gate 0");
  panel.innerHTML = `
    <header class="guru-gpt-card-head">
      <div><strong>ИИ · ${guruGptCardEscape(s.domain === "unit" ? "Юнит-экономика" : guruGateLabel("gate-0"))}</strong><span>${s.domain === "unit" ? guruGptCardEscape(s.productName) : "Стратегическая основа: заполнение и проверка"}</span></div>
      <button type="button" class="btn secondary" data-guru-ai-close>Закрыть</button>
    </header>
    ${s.domain === "unit" ? "" : `<div class="guru-ai-segmented" role="radiogroup" aria-label="Уровень">
      <button type="button" role="radio" aria-checked="${s.scope === "company"}" data-guru-ai-scope="company" ${s.busy ? "disabled" : ""}>Компания</button>
      <button type="button" role="radio" aria-checked="${s.scope === "product"}" data-guru-ai-scope="product" ${s.busy || !s.productId ? "disabled" : ""}>${s.productName ? guruGptCardEscape(s.productName) : "Продукт не выбран"}</button>
    </div>`}
    ${s.domain === "unit" ? guruAiUnitPriceHtml(s) : ""}
    ${guruAiStatusHtml(s, status)}
    ${s.domain === "unit" && !status.stale && status.review?.findings?.length ? `<section class="guru-ai-section"><b>Результат проверки источников</b>${status.review.findings.map(x=>`<p>${guruGptCardEscape(x)}</p>`).join("")}</section>` : ""}
    ${s.busy ? `<div class="guru-gpt-progress-box" data-guru-ai-progress>${s.saving ? `<p>${guruGptCardEscape(s.busy)}</p>` : guruGptProgressHtml(guruGptProgressNow)}</div>` : ""}
    ${s.error ? `<p class="guru-gpt-card-status is-error" role="alert">Ошибка: ${guruGptCardEscape(s.error)}</p>` : ""}
    ${s.message && !s.busy ? `<p class="guru-gpt-card-note" data-guru-ai-message>${guruGptCardEscape(s.message)}</p>` : ""}
    ${status.next === "continue" ? guruAiPendingHtml(s, status, fieldsById) : ""}
    ${guruAiPrimaryHtml(s, status)}
    ${status.items.length ? guruAiProposalsHtml(s, status, fieldsById) : ""}
    ${s.domain!=="unit"?guruAiDraftNotesV3(s):""}
    ${s.domain === "unit" ? (status.review?.uncovered?.length && !status.stale ? `<details class="guru-ai-details"><summary>Поля без подтверждённых значений (${status.review.uncovered.length})</summary>${status.review.uncovered.map(name=>'<p>'+guruGptCardEscape(name)+'</p>').join('')}</details>` : "") : guruAiDetailsHtml(s, status, fieldsById)}
    ${s.domain === "unit" ? guruAiUnitResultHtml(s) : ""}`;
  if(selection){
    const editor=panel.querySelector('[data-unit-sale-price]:not(:disabled)');
    if(editor){editor.focus({preventScroll:true});editor.setSelectionRange(...selection);}
  }
  panel.scrollTop = scroll;
}

/* ---------- Действия ---------- */

/* «Заполнить пустые»: сначала ИИ изучает данные уровня и ищет факты, без
   которых пустые поля не написать достоверно. Если они нужны — работа
   приостанавливается с вопросами, после ответов продолжается заполнением. */
async function guruAiRunFill(){return guruAiDraftV3(guruAiPanelState,'fill');}
async function guruAiDraftV3(s,kind='improve',onlyIds){
 if(!s||s.busy||s.domain==='unit')return;guruAiCheckContext(s);
 const section=s.scope==='company'?'company':'product',fields=guruGptFillScopeFields(guruGptFillCollect(),section),project=guruGptFillProjectContext({section}),fingerprint=guruAiLevelFingerprint(s),owner=guruAiOwner(s),review=guruAiReviewOf(s,true),sourceHash=guruAiHash(project);
 if(!onlyIds&&review.draftV3&&review.fingerprint===fingerprint&&review.draftSourceHash===sourceHash){s.message='Использован сохранённый черновик; неизменившиеся поля повторно не запрашивались.';guruAiRender();return;}
 let targets=fields.filter(f=>f.section===section&&(kind!=='fill'||f.target));
 if(onlyIds)targets=targets.filter(f=>onlyIds.includes(f.id));else if(review.draftV3&&review.draftSourceHash===sourceHash)targets=targets.filter(f=>review.draftInputs?.[f.id]!==guruAiHash(f.value));
 if(!targets.length){s.message='Нет новых полей для подготовки.';guruAiRender();return;}
 const ids=new Set(targets.map(f=>f.id));Object.assign(s,{busy:'Генерация черновика',error:'',message:''});guruAiRender();
 try{const result=await guruGptRequest({mode:kind==='fill'?'gate0_fill':'gate0_improve',phase:'draft',project,fields:fields.map(({locate,...f})=>({...f,target:ids.has(f.id),evaluate:ids.has(f.id)}))});guruAiCheckContext(s);if(guruAiPanelState!==s||fingerprint!==guruAiLevelFingerprint(s))throw Error('Исходные тексты изменились. Существующие значения сохранены.');
  const byId=new Map(fields.map(f=>[f.id,f])),answers=new Map((result.fields||[]).map(f=>[f.id,f])),items=(review.items||[]).filter(i=>!ids.has(i.id));
  for(const f of targets){const a=answers.get(f.id)||{value:'',needs_confirmation:true,missing:['ИИ не вернул поле']};items.push({id:f.id,kind:f.value?'improve':'fill',section:f.section,block: guruGptFillShortBlock(f),name:f.name,current:f.value,value:a.value||'',why:a.proposal&&a.value?'Предложение ИИ, не действует до подтверждения. Основание: '+(a.basis||''):(a.missing||[]).join('; '),proposal:Boolean(a.proposal&&a.value),basis:a.basis||'',needs_confirmation:a.needs_confirmation,missing:a.missing||[],source_ids:a.source_ids||[]});}
  Object.assign(review,{draftV3:true,stage:'done',scope:s.scope,fingerprint,items,questions:result.questions||[],draftSourceHash:sourceHash,draftInputs:{...(review.draftInputs||{}),...Object.fromEntries(fields.filter(f=>f.section===section).map(f=>[f.id,guruAiHash(f.value)]))},evaluated:targets.length,empty:targets.filter(f=>!f.value).length,failed:items.filter(i=>i.needs_confirmation).length,at:new Date().toISOString(),metrics:result.metrics});
  const pending= guruAiStore(false)?.pendingFill?.[owner];if(pending)pending.nonblockingDraft=true;
  flashSaving();s.message='Сгенерировано '+items.filter(i=>i.value).length+' полей. Требуют подтверждения: '+review.failed+'.';
 }catch(error){if(guruAiPanelState===s)s.error=error.name==='AbortError'?'Генерация отменена':error.message;}finally{if(guruAiPanelState===s){s.busy='';guruAiRender();}}
}
function guruAiDraftNotesV3(s){
 const review=guruAiReviewOf(s);if(!review?.draftV3)return '';
 const pending=(review.items||[]).filter(i=>i.needs_confirmation);return '<details class="guru-ai-section"><summary>Требуют подтверждения '+pending.length+'</summary>'+pending.map(i=>'<p>'+guruGptCardEscape(i.name)+': '+guruGptCardEscape((i.missing||[]).join('; '))+'</p>').join('')+(review.questions||[]).map((q,i)=>'<label>'+guruGptCardEscape(q.question)+'<textarea data-guru-ai-draft-answer="'+i+'"></textarea></label>').join('')+((review.questions||[]).length?'<button type="button" class="btn secondary" data-guru-ai-draft-answers>Учесть ответы</button>':'')+'</details>';
}
document.addEventListener('click',event=>{if(!event.target.closest?.('[data-guru-ai-draft-answers]'))return;const s=guruAiPanelState,review=s&&guruAiReviewOf(s);if(!review||s.busy)return;const entries=(review.questions||[]).map((q,i)=>({...q,answer:document.querySelector('[data-guru-ai-draft-answer="'+i+'"]')?.value||''})).filter(q=>guruGptDeliveryKnownAnswerV2(q.answer));if(!entries.length)return;guruAiSaveFactEntries(s,entries);flashSaving();void guruAiDraftV3(s,'improve',[...new Set(entries.flatMap(q=>q.field_ids||[]))]);});

// Вопросы без ответа: ИИ не подставляет вместо них предположения.
function guruAiMarkUnanswered(s, questions) {
  const store = guruAiSessionStore(s, true);
  store.unanswered ||= {};
  const owner = guruAiOwner(s);
  store.unanswered[owner] = [...new Set([...(store.unanswered[owner] || []), ...questions.map((question) => question.question)])].slice(-20);
}

/* Продолжение приостановленной работы: ответы сохраняются как факты уровня
   и сразу идут в контекст ИИ, работа продолжается с того же этапа. */
async function guruAiContinue(withAnswers) {
  const s = guruAiPanelState;
  const pending = guruAiPending(s);
  if (!pending) return;
  const answers = pending.questions.map((question, index) => ({ ...question,
    answer: withAnswers ? guruAiText(document.querySelector(`#guruAiPanel [data-guru-ai-pending-answer="${index}"]`)?.value ?? s.pendingAnswers?.[index] ?? "") : "" }));
  if (s.domain === "unit" && !guruAiUnitAnswerValid(s, answers)) return;
  const saved = withAnswers ? guruAiSaveFactEntries(s, answers) : 0;
  guruAiMarkUnanswered(s, answers.filter((item) => !item.answer));
  s.pendingAnswers = {};
  const store = guruAiSessionStore(s, true);
  if (pending.kind === "fill") {
    delete store.pendingFill?.[guruAiOwner(s)];
    flashSaving();
    guruAiPanelClose();
    await guruGptFillRun({ section: s.scope === "company" ? "company" : "product" });
    return;
  }
  // Вопросы закрыты сразу: этап фактов завершён, идёт подготовка правок.
  const review = guruAiReviewOf(s);
  if (review) review.stage = "applying";
  flashSaving();
  await guruAiRunImproveApply(saved);
}

function guruAiCancelPending() {
  const s = guruAiPanelState;
  const pending = guruAiPending(s);
  const store = guruAiSessionStore(s, true);
  if (pending?.kind === "fill") delete store.pendingFill?.[guruAiOwner(s)];
  if (pending?.kind === "improve") delete guruAiSessionStore(s, true).reviews[guruAiOwner(s)];
  if (s.domain === "unit") { s.pendingAnswers = {}; const drafts = guruAiSessionStore(s, true).drafts; drafts[s.productId] = { answers: s.answers, pendingAnswers: {}, improveEdits: {} }; }
  s.message = s.domain === "unit" ? "Работа ИИ отменена, значения калькулятора не менялись." : "Работа ИИ отменена, тексты не менялись.";
  flashSaving();
  guruAiRender();
}

/* Анализ и улучшение одного уровня в два этапа.
   Этап 1 (analyze): анализ, оценка каждого поля, вердикты и вопросы о
   недостающих фактах. Если вопросы есть — работа приостанавливается.
   Этап 2 (apply): улучшения по сохранённым вердиктам с учётом ответов;
   анализ не повторяется. Компания: передаются только поля компании.
   Продукт: оцениваются поля продукта, поля компании — контекст только для
   чтения. Тексты не меняются: результаты — в project.aiGate0V1.reviews. */
function guruAiImproveFields(s) {
  const collected = guruGptFillCollect();
  const company = s.scope === "company";
  // Ключевые фразы — отдельный список кандидатов; поля без своей записи
  // (унаследованный JTBD/оффер) заполняет «Заполнить пустые» через «+ Добавить».
  const fields = collected.filter((field) => !["keywords", "product-new"].includes(field.locate.type) &&
    (company ? field.section === "company" : true));
  if (!company && !fields.some((field) => field.section === "product"))
    throw new Error("поля «Продукт/Услуга» не отрисованы: выберите продукт в Gate 0 и запустите ещё раз");
  return { fields, company, inheritedEmpty: company ? 0 : collected.filter((field) => field.locate.type === "product-new").length,
    payload: fields.map(({ id, record_id, section, block, name, question, example, value, inherited, limits }) =>
      ({ id, record_id, section, block, name, question, example, value, inherited, limits, evaluate: company || section === "product" })) };
}

function guruAiCheckContext(s) {
  if (s.workspace !== state) throw new Error("Проект изменился: запустите заново");
  if ((guruV194SelectedProduct(state)?.id || "") !== s.productId || activeGateId !== (s.domain === "unit" ? "gate-1" : "gate-0"))
    throw new Error("пока ИИ работал, сменился продукт или раздел: запустите ещё раз");
}

async function guruAiImproveAnalyze(s) {
  if (s.domain === "unit") return guruAiUnitExchange(s, "analyze");
  const { fields, company, inheritedEmpty, payload } = guruAiImproveFields(s);
  const result = await guruAiRequest({ mode: "gate0_improve", phase: "analyze",
    project: guruGptFillProjectContext({ section: company ? "company" : "product" }), fields: payload });
  guruAiCheckContext(s);
  const section = company ? "company" : "product";
  const byId = new Map(fields.map((field) => [field.id, field]));
  // Вердикт по каждому полю — чтобы работу ИИ можно было проверить.
  const evaluations = (result.evaluations || []).map((item) => {
    const field = byId.get(item.id);
    return field?.section === section ? { id: item.id, section, block: guruGptFillShortBlock(field), name: field.name,
      verdict: field.value.trim() ? item.verdict : "empty", issues: item.issues || [] } : null;
  }).filter(Boolean);
  const saved = guruAiScopeFacts(s);
  const questions = (result.questions || []).filter((question) => !saved.some((fact) => fact.question === question.question));
  const review = {
    scope: s.scope, stage: questions.length ? "awaiting_facts" : "analyzed", at: new Date().toISOString(),
    evaluated: result.evaluated || 0, judged: result.judged ?? 0, empty: result.empty || 0, inheritedEmpty,
    improve: result.weak ?? evaluations.filter((item) => item.verdict === "improve").length,
    evaluations, verdicts: (result.verdicts || []).filter((item) => byId.get(item.id)?.section === section),
    summary: result.summary || null, findings: result.findings || [], questions,
    items: [], rejected: [], failed: 0, accepted: 0,
    fingerprint: guruAiLevelFingerprint(s),
  };
  const owner = guruAiOwner(s);
  guruAiReviews(true)[owner] = review;
  if (result.summary) {
    guruAiStore(true).summaries[owner] = { ...result.summary, fingerprint: guruAiFingerprint(company ? "" : s.productId), at: review.at };
  }
  guruAiEnsureBaselines(s.productId);
  flashSaving();
  return review;
}

async function guruAiImproveApply(s) {
  if (s.domain === "unit") return guruAiUnitExchange(s, "apply");
  const owner = guruAiOwner(s);
  const review = guruAiReviews(false)?.[owner];
  if (!review || review.scope !== s.scope) throw new Error("нет результатов анализа: запустите «Проанализировать и улучшить»");
  // Тексты уровня изменились после анализа: вердикты и конспект устарели.
  if (review.fingerprint && guruAiLevelFingerprint(s) !== review.fingerprint)
    throw new Error("основа изменилась после анализа: запустите «Проверить снова», чтобы ИИ учёл последние данные");
  const { fields, company, payload } = guruAiImproveFields(s);
  const section = company ? "company" : "product";
  const byId = new Map(fields.map((field) => [field.id, field]));
  const verdicts = (review.verdicts || []).filter((item) => byId.has(item.id));
  let improvements = [];
  if (verdicts.length) {
    const result = await guruAiRequest({ mode: "gate0_improve", phase: "apply", verdicts, summary: review.summary, judged: review.judged,
      project: guruGptFillProjectContext({ section }), fields: payload });
    guruAiCheckContext(s);
    improvements = (result.improvements || []).filter((item) => byId.get(item.id)?.section === section);
  }
  const passed = improvements.filter((item) => item.value && item.quality?.passed);
  Object.assign(review, {
    stage: "done",
    failed: improvements.length - passed.length,
    items: passed.map((item) => {
      const field = byId.get(item.id);
      return { id: item.id, kind: guruAiText(item.current) ? "improve" : "fill", section: field.section, block: guruGptFillShortBlock(field), name: field.name,
        current: item.current || "", value: item.value, why: item.why || "", issues: item.issues || [], lens: item.lens || [],
        scores: item.quality?.scores || null, revised: Boolean(item.quality?.revised) };
    }),
    // Не предложено — с причиной: замечание редактора или нехватка фактов.
    rejected: improvements.filter((item) => !passed.includes(item)).map((item) => {
      const field = byId.get(item.id);
      return { id: item.id, block: guruGptFillShortBlock(field), name: field.name,
        reason: item.value ? item.quality?.issues?.at(-1) || "не прошло проверку редактора" : item.why || "ИИ не смог написать текст без выдуманных фактов" };
    }),
  });
  flashSaving();
  return review;
}

// Итог — только проверяемые цифры: что проверено, что предложено.
function guruAiImproveSummary(review, ms, factsSaved = 0) {
  if (review.domain === "unit") return `Предложений: ${review.items.length}; следующих вопросов: ${review.questions.length}. Значения пока не записаны.`;
  const items = review.items || [];
  return [
    `Готово за ${guruGptProgressTime(ms)}: проверено полей ${review.evaluated}, пустых ${review.empty}${factsSaved ? `, учтены новые факты: ${factsSaved}` : ""}.`,
    items.length ? `Предложено правок: ${items.length}.` : "Правок не требуется.",
    review.failed ? `Ещё ${review.failed} правок редактор не пропустил (см. «Подробнее»).` : "",
    review.judged < review.evaluated ? `По ${review.evaluated - review.judged} полям ИИ не дал оценку: проверьте снова.` : "",
    review.inheritedEmpty ? `Полей без своей записи: ${review.inheritedEmpty}, их заполняет «Заполнить пустые сразу».` : "",
  ].filter(Boolean).join(" ");
}

async function guruAiRunImprove() {
  const s = guruAiPanelState;
  if(s.domain!=='unit')return guruAiDraftV3(s,'improve');
  if(s.busy)return;
  const before=guruAiUnitSnapshot(s).serialized, priorReview=guruAiReviewOf(s), undoCount=s.undo.length;
  Object.assign(s, { busy: `ИИ изучает ${s.scope === "company" ? "компанию" : `продукт «${s.productName}»`}: оценка каждого поля и поиск недостающих фактов`, error: "", message: "", improveEdits: {}, pendingAnswers: {} });
  guruAiRender();
  try {
    await guruAiImproveAnalyze(s);
    await guruAiUnitFillPlan(s,before,priorReview,undoCount);
  } catch (error) {
    s.error = error?.message || String(error);
  } finally {
    s.busy = "";
    if (guruAiPanelState === s && document.getElementById("guruAiPanel")) guruAiRender();
  }
}

async function guruAiRunImproveApply(factsSaved) {
  const s = guruAiPanelState;
  const started = s.improveStarted || performance.now();
  Object.assign(s, { busy: `ИИ улучшает слабые и заполняет пустые поля${factsSaved ? ` с учётом новых фактов: ${factsSaved}` : ""}`, error: "", message: "" });
  guruAiRender();
  try {
    const review = await guruAiImproveApply(s);
    if (guruAiPanelState !== s) return;
    s.message = guruAiImproveSummary(review, performance.now() - started, factsSaved);
  } catch (error) {
    s.error = error?.message || String(error);
    const review = guruAiReviewOf(s);
    if (review?.stage === "applying") review.stage = "analyzed";
  } finally {
    s.busy = "";
    s.improveStarted = 0;
    guruAiRender();
  }
}

// Отметка записанного ИИ текста — как у заполнения: источник GPT, «Нужно подтвердить».
function guruAiMarkWritten(field, productId, undo) {
  if (field.locate.type === "description") {
    const description = guruGptFillStore().find((item) => item.field === "product_description" &&
      item.product_id === productId && !item.archived_at);
    if (description) {
      undo.touched.add(description.id);
      description.gpt_draft = { text: guruV185Text(description.draft ?? description.value), at: new Date().toISOString() };
    }
    return;
  }
  const record = guruGptFillRecord(field);
  if (!record) return;
  undo.touched.add(record.id);
  record.source = { ...(record.source && typeof record.source === "object" ? record.source : {}), ...GURU_GPT_FILL_SOURCE };
  record.confirmation_status = "needs_confirmation";
  record.updated_at = new Date().toISOString();
}

// Ключ карты связей для поля (чтобы проверить запись по данным проекта).
function guruAiLinkKeyOfField(field) {
  if (field.locate.type === "company") return GURU_AI_COMPANY_KIND_KEYS[field.locate.kind] || "";
  if (field.locate.type === "description") return "product:product_description";
  return field.locate.row ? `product:${field.locate.row}` : "";
}

/* Запись принятых текстов. Почему раньше «зависало»: на каждое принятое поле
   страница заново собирала все поля Gate 0 (тяжёлое чтение разметки),
   панель перерисовывалась несколько раз, затем перерисовывался весь Gate 0
   — несколько секунд без отклика, а на большом проекте — дольше. Теперь:
   сначала видимый этап «Сохранение…», затем все записи пакетом (отслеживание
   правок приостановлено, тяжёлая синхронизация приложения — один раз,
   guruGptBatchWrites), одна проверка по данным проекта, одно сохранение,
   точечное обновление отметок вместо полной перерисовки Gate 0. Успех
   засчитывается, только если текст действительно оказался в данных. */
let guruAiBatchWriting = false;
async function guruAiWriteAccepted(s, entries) {
  if (s.domain === "unit") return guruAiUnitWrite(s, entries);
  s.saving = true;
  s.busy = `Сохранение: ${entries.length} ${entries.length === 1 ? "текст" : "текстов"}…`;
  guruAiRender();
  await new Promise((resolve) => requestAnimationFrame(() => setTimeout(resolve, 0)));
  guruAiCheckContext(s);
  const productId = s.productId;
  guruAiTrackBeforeEdit();
  const undo = guruGptFillSnapshot();
  const written = [],directSaved=[],newRecords=new Map();
  const failed = [];
  guruAiBatchWriting = true;
  try {
    guruGptBatchWrites(() => {
      for (const entry of entries) {
        if (!entry.value) { failed.push(`${entry.field.name}: пустой текст`); continue; }
        if(entry.field.locate.type==='keywords'){if(guruGptFillWriteKeywords(guruV194SelectedProduct(state),entry.value))directSaved.push(entry);else failed.push(entry.field.name+': нет новых кандидатов');continue;}
        if(entry.field.locate.type==='product-new'){
          const row=entry.field.locate.row;if(!newRecords.has(row)){const own=document.querySelector('#contentArea section[data-gate0-scope-field-row="'+CSS.escape(row)+'"] [data-gate0-scope-record-field]');newRecords.set(row,own?'':guruGptFillCreateRecord(row,undo.ids));}
          const id=newRecords.get(row);if(!id){failed.push(entry.field.name+': запись изменилась или достигнут лимит');continue;}entry.field.locate.recordId=id;
        }
        if (!guruGptFillWrite(entry.field, entry.value)) { failed.push(`${entry.field.name}: поле не найдено на странице`); continue; }
        guruAiMarkWritten(entry.field, productId, undo);
        written.push(entry);
      }
    });
  } finally {
    guruAiBatchWriting = false;
  }
  // Проверка по данным проекта, а не по полю на экране.
  const texts = guruAiTexts(productId);
  const normalize = (text) => guruAiText(text).replace(/\s+/g, " ");
  const saved = [...directSaved];
  for (const entry of written) {
    const key = guruAiLinkKeyOfField(entry.field);
    if (texts && normalize(texts.value[key]).includes(normalize(entry.value))) saved.push(entry);
    else failed.push(`${entry.field.name}: значение не сохранилось в данных проекта`);
  }
  if (written.length||directSaved.length) {
    s.undo.push(undo);
    for (const key of new Set(saved.map((entry) => guruAiLinkKeyOfField(entry.field))))
      if (GURU_AI_LINKS[key] && texts?.own[key]) guruAiMarkReviewed(key, productId, texts);
    flashSaving();
    guruInvalidateGateViewCache();
    guruAiRefreshGptMarks(saved.map((entry) => entry.field));
  }
  s.saving = false;
  s.busy = "";
  return { saved, failed };
}

// «Заполнено GPT» в заголовках затронутых блоков — без перерисовки Gate 0.
function guruAiRefreshGptMarks(fields) {
  const product = guruV194SelectedProduct(state);
  for (const field of fields) {
    if (field.section !== "product" || !product) continue;
    const row = field.locate.type === "description" ? "product_description" : field.locate.row;
    const head = document.querySelector(`#contentArea section[data-gate0-scope-field-row="${CSS.escape(row)}"] .gate0-scope-field-head-v194`);
    if (head && !head.querySelector("[data-guru-gpt-status]") && guruGptFillBlockFilled(row, product))
      head.insertAdjacentHTML("beforeend", GURU_GPT_FILL_STATUS_HTML);
  }
  guruAiRefreshMarks();
}

function guruAiImprovementRemove(keys) {
  if (guruAiPanelState?.domain === "unit") {
    const review = guruAiReviewOf(guruAiPanelState);
    if (review) review.items = review.items.filter(item => !keys.includes(`${guruAiPanelState.productId}|${item.id}`));
    for (const key of keys) delete guruAiPanelState.improveEdits[key];
    return;
  }
  const reviews = guruAiReviews(false);
  if (!reviews) return;
  for (const key of keys) {
    const [owner, ...rest] = key.split("|");
    const id = rest.join("|");
    const review = reviews[owner];
    if (review?.items) review.items = review.items.filter((item) => item.id !== id);
    if (guruAiPanelState?.improveEdits) delete guruAiPanelState.improveEdits[key];
  }
}

async function guruAiImprovementAccept(keys) {
  const s = guruAiPanelState;
  const items = guruAiImprovementItems(s).filter((item) => keys.includes(item.key));
  const fieldsById = new Map((s.domain === "unit" ? guruAiUnitFields(s) : guruGptFillCollect()).map((field) => [field.id, field]));
  const entries = [];
  const skipped = [];
  for (const item of items) {
    const field = fieldsById.get(item.id);
    const value = guruAiText(s.improveEdits?.[item.key] ?? item.value);
    if (!field) { skipped.push(`${item.name}: поле не на экране`); continue; }
    if (guruAiText(field.value) !== guruAiText(item.current)) { skipped.push(`${item.name}: текст уже изменён`); continue; }
    entries.push({ field, value, key: item.key, linkKey: item.linkKey, evidence: item.evidence });
  }
  const { saved, failed } = entries.length ? await guruAiWriteAccepted(s, entries) : { saved: [], failed: [] };
  guruAiImprovementRemove(saved.map((entry) => entry.key));
  const review = guruAiReviewOf(s);
  if (review && saved.length) {
    review.accepted = (review.accepted || 0) + saved.length;
    // Принятые правки ИИ — результат этой проверки, а не новое изменение
    // основы: конспект остаётся актуальным, повторная проверка не нужна.
    const owner = guruAiOwner(s);
    const summary = s.domain === "unit" ? null : guruAiStore(false)?.summaries?.[owner];
    if (summary) summary.fingerprint = guruAiFingerprint(owner === "company" ? "" : owner);
    review.fingerprint = guruAiLevelFingerprint(s);
    if(review.draftV3){review.draftSourceHash=guruAiHash(guruGptFillProjectContext({section:s.scope==='company'?'company':'product'}));review.draftInputs=Object.fromEntries(guruGptFillCollect().filter(f=>f.section===s.scope).map(f=>[f.id,guruAiHash(f.value)]));}
  }
  if (saved.length) flashSaving();
  const problems = [...skipped, ...failed];
  s.message = `Сохранено: ${saved.length} из ${items.length}. ${s.domain === "unit" ? "Калькулятор пересчитан." : "Поля отмечены «Нужно подтвердить»."}` +
    (problems.length ? ` Не сохранены: ${problems.join("; ")}.` : "");
  s.error = saved.length || !problems.length ? "" : "Ни один текст не сохранён.";
  guruAiRender();
}

function guruAiImprovementReject(key) {
  const s = guruAiPanelState;
  const item = guruAiImprovementItems(s).find((entry) => entry.key === key);
  // «Оставить как есть» для связанного текста: он проверен, пометка снимается.
  if (item?.kind === "sync" && item.linkKey) guruAiMarkReviewed(item.linkKey, s.productId);
  guruAiImprovementRemove([key]);
  s.message = item?.kind === "sync" ? "Текст оставлен как есть и отмечен проверенным." : "Правка отклонена, текст не изменён.";
  flashSaving();
  guruAiRender();
}

/* Связанные тексты: после правки источника ИИ сравнивает «было» и «стало».
   Текст по-прежнему верен — пометка снимается сама. Устарел — правка
   попадает в общий список правок (вид «Согласовать») и принимается так же. */
async function guruAiRunReview() {
  const s = guruAiPanelState;
  const changes = guruAiChangesOfScope(s);
  const fields = guruGptFillCollect();
  const fieldsById = new Map(fields.map((field) => [field.id, field]));
  const items = changes.map((change) => ({
    key: change.key,
    block: GURU_AI_LABELS[change.key] || change.key,
    text_fields: guruAiFieldsOf(change.key, fields).filter((field) => field.value.trim())
      .map(({ id, name, value, limits }) => ({ id, name, value, limits })),
    sources_before: Object.fromEntries(Object.entries(change.before).map(([key, value]) => [GURU_AI_LABELS[key] || key, value])),
    sources_now: Object.fromEntries(Object.entries(change.now).map(([key, value]) => [GURU_AI_LABELS[key] || key, value])),
  })).filter((item) => item.text_fields.length);
  if (!items.length) {
    // Текстов на экране нет: проверять нечего, пометки снимаются.
    changes.forEach((change) => guruAiMarkReviewed(change.key, s.productId));
    flashSaving();
    guruAiRender();
    return;
  }
  Object.assign(s, { busy: `ИИ проверяет связанные тексты: ${items.length}`, error: "", message: "" });
  guruAiRender();
  try {
    const result = await guruAiRequest({ mode: "gate0_changes",
      project: guruGptFillProjectContext({ section: s.scope === "company" ? "company" : "product" }), items });
    if (guruAiPanelState !== s) return;
    const texts = guruAiTexts(s.productId);
    const review = guruAiReviewOf(s, true);
    review.items ||= [];
    review.rejected ||= [];
    let ok = 0;
    let proposed = 0;
    for (const verdict of result.items || []) {
      const edits = (verdict.changes || []).filter((edit) => edit.quality?.passed !== false && fieldsById.has(edit.id));
      if (verdict.verdict === "ok" || !edits.length) {
        guruAiMarkReviewed(verdict.key, s.productId, texts);
        if (verdict.verdict === "ok") ok += 1;
        else review.rejected.push({ id: verdict.key, block: GURU_AI_LABELS[verdict.key] || verdict.key, name: GURU_AI_LABELS[verdict.key] || verdict.key,
          reason: `Связанный текст устарел, но достоверную правку ИИ не предложил: ${verdict.why}` });
        continue;
      }
      for (const edit of edits) {
        const field = fieldsById.get(edit.id);
        review.items = review.items.filter((item) => item.id !== edit.id);
        review.items.push({ id: edit.id, kind: "sync", linkKey: verdict.key, section: field.section, block: GURU_AI_LABELS[verdict.key] || guruGptFillShortBlock(field),
          name: field.name, current: field.value, value: edit.value, why: verdict.why, issues: [], lens: ["consistency"],
          scores: edit.quality?.scores || null, revised: Boolean(edit.quality?.revised) });
        proposed += 1;
      }
    }
    flashSaving();
    s.message = `Связанные тексты проверены: верны ${ok}, предложено правок ${proposed}.`;
  } catch (error) {
    s.error = error?.message || String(error);
  } finally {
    s.busy = "";
    guruAiInvalidate();
    guruAiRefreshMarks();
    guruAiRender();
  }
}

function guruAiUndo() {
  const s = guruAiPanelState;
  if (!s?.undo.length) return;
  if (s.domain === "unit") {
    try { const undo = s.undo.at(-1); guruAiUnitApi(s).undo(undo.before, undo.after); s.undo.pop(); guruAiSessionStore(s, true).undos[s.productId] = s.undo; const review = guruAiReviewOf(s); if (undo.priorReview) guruAiSessionStore(s,true).reviews[s.productId]=undo.priorReview; else if (review) { review.items=[]; review.questions=[]; review.stage="analyzed"; review.fingerprint=guruAiLevelFingerprint(s); } s.message = "Принятые изменения отменены."; flashSaving(); } catch (error) { s.error = error.message; }
    guruAiRender(); return;
  }
  guruGptFillRestore(s.undo);
  s.undo = [];
  s.message = "Принятые правки отменены.";
  guruAiInvalidate();
  guruAiQueueMarks();
}

function guruAiOpenElement(element) {
  if (!element) return;
  element.closest("details")?.setAttribute("open", "");
  element.scrollIntoView({ block: "center", behavior: "smooth" });
  element.focus?.({ preventScroll: true });
}

function guruAiOpenBlock(key) {
  const field = guruAiFieldsOf(key, guruGptFillCollect())[0];
  guruAiOpenElement(field ? guruGptFillFind(field) : key.startsWith("product:")
    ? document.querySelector(`#contentArea section[data-gate0-scope-field-row="${CSS.escape(key.slice(8))}"]`)
    : guruAiCompanyHead(key));
}

function guruAiAutosaveFact(s, input) {
  if (s.busy || s.workspace !== state ||
      s.scope !== "company" && guruV194SelectedProduct(state)?.id !== s.productId) return;
  const fact = guruAiScopeFacts(s).find(item => item.id === input.dataset.guruAiAnswer);
  if (!fact) return;
  const feedback = input.closest("label").querySelector("[data-guru-ai-fact-feedback]");
  const answer = guruAiText(input.value);
  if (!answer) {
    if (feedback) feedback.textContent = "Введите ответ. Пустое поле не заменяет сохранённый факт.";
    return;
  }
  if (answer !== fact.answer) {
    fact.answer = answer;
    fact.at = new Date().toISOString();
    if (s.domain === "unit") {
      const review = guruAiReviewOf(s);
      if (review) Object.assign(review, { items: [], questions: [], stage: "analyzed" });
      s.improveEdits = {};
    }
    flashSaving();
  }
  if (feedback) feedback.textContent = "Автосохранение";
}

document.addEventListener("click", (event) => {
  const target = event.target;
  const unitButton = target.closest?.("[data-guru-ai-unit]");
  if (unitButton) { guruAiUnitOpen(unitButton.dataset.guruAiUnit); return; }
  if (!target.closest?.("#guruAiPanel")) return;
  const s = guruAiPanelState;
  if (!s) return;
  const data = (name) => target.closest(`[${name}]`)?.getAttribute(name);
  if (target.closest("[data-guru-ai-close]")) { guruAiPanelClose(); return; }
  if (s.busy) return;
  if (data("data-guru-ai-scope") != null) {
    const scope = data("data-guru-ai-scope");
    if (scope !== s.scope && !(scope === "product" && !s.productId))
      Object.assign(s, { scope, error: "", message: "", answers: {}, improveEdits: {}, pendingAnswers: {}, factsStatus: "" });
    guruAiRender();
    return;
  }
  if (data("data-guru-ai-primary") != null) {
    const next = data("data-guru-ai-primary");
    if (next === "accept") guruAiImprovementAccept(guruAiStatus(s, s.domain === "unit" ? guruAiUnitFields(s) : guruGptFillCollect()).items.filter((item) => !item.proposal).map((item) => item.key));
    else if (next === "sync") guruAiRunReview();
    else if (next === "apply") guruAiRunImproveApply(0);
    else if (next === "stale") guruAiRunImprove();
    else guruAiRunImprove();
    return;
  }
  if (target.closest("[data-guru-ai-fill]")) { guruAiRunFill(); return; }
  if (data("data-guru-ai-improve-accept") != null) { guruAiImprovementAccept([data("data-guru-ai-improve-accept")]); return; }
  // «Свой вариант»: предложение снимается, открывается само поле Gate 0 для обычной правки.
  if (data("data-guru-ai-improve-reject") != null) { const own = data("data-guru-ai-own"); guruAiImprovementReject(data("data-guru-ai-improve-reject")); if (own) { const field = guruGptFillCollect().find((item) => item.id === own); guruAiOpenElement(field && guruGptFillFind(field)); } return; }
  if (target.closest("[data-guru-ai-correct]") && s.domain === "unit") { s.detailsOpen = true; guruAiRender(); document.querySelector("#guruAiPanel [data-guru-ai-answer]")?.focus(); return; }
  if (data("data-guru-ai-improve-open") != null) {
    if (s.domain === "unit") { guruAiUnitApi(s).open(data("data-guru-ai-improve-open")); return; }
    const field = guruGptFillCollect().find((item) => item.id === data("data-guru-ai-improve-open"));
    guruAiOpenElement(field && guruGptFillFind(field));
    return;
  }
  if (target.closest("[data-guru-ai-undo]")) { guruAiUndo(); return; }
  if (data("data-guru-ai-continue") != null) { guruAiContinue(data("data-guru-ai-continue") === "answers"); return; }
  if (target.closest("[data-guru-ai-cancel-pending]")) { guruAiCancelPending(); return; }
  if (data("data-guru-ai-open") != null) { guruAiOpenBlock(data("data-guru-ai-open")); return; }
});

// «Подробнее» остаётся раскрытым между перерисовками.
document.addEventListener("toggle", (event) => {
  if (event.target?.matches?.("#guruAiPanel [data-guru-ai-details]") && guruAiPanelState)
    guruAiPanelState.detailsOpen = event.target.open;
}, true);

document.addEventListener("input", (event) => {
  if(event.target.matches?.("#guruAiPanel [data-unit-sale-price]") && guruAiPanelState?.domain==="unit"){
    guruAiPanelState.saleDraft=event.target.value;
    return;
  }
  const input = event.target.closest?.("#guruAiPanel [data-guru-ai-answer]");
  if (input && guruAiPanelState?.workspace === state) {
    guruAiPanelState.answers[input.dataset.guruAiAnswer] = input.value;
    if (!event.isComposing) guruAiAutosaveFact(guruAiPanelState, input);
  }
  const pending = event.target.closest?.("#guruAiPanel [data-guru-ai-pending-answer]");
  if (pending && guruAiPanelState) (guruAiPanelState.pendingAnswers ||= {})[pending.dataset.guruAiPendingAnswer] = pending.value;
  // Правка текста предложения до «Принять» переживает перерисовку панели.
  const edit = event.target.closest?.("#guruAiPanel [data-guru-ai-improve-edit]");
  if (edit && guruAiPanelState) (guruAiPanelState.improveEdits ||= {})[edit.dataset.guruAiImproveEdit] = edit.value;
  if (guruAiPanelState?.domain === "unit" && (input || pending || edit)) {
    const s = guruAiPanelState;
    guruAiSessionStore(s, true).drafts[s.productId] = {answers:s.answers,pendingAnswers:s.pendingAnswers||{},improveEdits:s.improveEdits||{}};
    flashSaving();
  }
});

/* ---------- Кнопка «ИИ» и перерисовка ---------- */

// Одна кнопка вместо «Заполнить с GPT» и «Заполнить все продукты с GPT».
guruGptFillEnsureButton = function () {
  const bar = document.getElementById("workspaceToolbar");
  if (!bar) return;
  bar.querySelectorAll("[data-guru-gpt-fill], [data-guru-gpt-fill-all]").forEach((button) => button.remove());
  const visible = guruGptFillIsLocal() && activeView === "gate" && activeGateId === "gate-0";
  let button = bar.querySelector("[data-guru-ai]");
  if (!visible) {
    button?.remove();
    if (guruAiPanelState && (guruAiPanelState.domain !== "unit" || activeGateId !== "gate-1" || guruV194SelectedProduct(state)?.id !== guruAiPanelState.productId)) guruAiPanelClose();
    return;
  }
  if (!button) {
    button = document.createElement("button");
    button.type = "button";
    button.className = "btn secondary debug-export-btn";
    button.setAttribute("data-guru-ai", "1");
    button.textContent = "ИИ";
    button.title = "ИИ для Gate 0: заполнить пустые поля, проанализировать основу, проверить изменения (Codex, подписка ChatGPT)";
    bar.appendChild(button);
  }
  button.onclick = guruAiPanelOpen;
  guruAiQueueMarks();
};

const __guruAiPrevFlashSaving = flashSaving;
flashSaving = function () {
  guruAiInvalidate();
  return __guruAiPrevFlashSaving.apply(this, arguments);
};


/* Unit economics profile of the existing Gate0 assistant. Only field mapping,
   validation, context and the native write path are domain-specific. */
function guruAiSessionStore(s, create = false) {
  if (s.domain !== "unit") return guruAiStore(create);
  if (s.workspace !== state) { if (create) throw Error("Проект изменился"); return null; }
  const project = state.project;
  if (!project.aiUnitEconomicsV1 && create) project.aiUnitEconomicsV1 = { facts: [], reviews: {}, drafts: {}, undos: {}, unanswered: {} };
  return project.aiUnitEconomicsV1 || null;
}
function guruAiUnitFrame(s) {
  guruAiCheckContext(s);
  return [...document.querySelectorAll('iframe[data-unit-calculator-product]')].find(el => el.dataset.unitCalculatorProduct === s.productId);
}
function guruAiUnitApi(s) {
  const frame = guruAiUnitFrame(s), api = frame?.contentWindow?.GuruUnitAssistant;
  if (!api || api.snapshot().productId !== s.productId) throw Error("Откройте расчёт выбранного продукта и дождитесь загрузки");
  return api;
}
const guruAiUnitSnapshot = s => guruAiUnitApi(s).snapshot();
function guruAiUnitFields(s) {
  const snapshot=guruAiUnitSnapshot(s),facts=guruAiScopeFacts(s).filter(f=>guruAiUnitFactCurrent(f,snapshot.model.business));
  return snapshot.fields.map(f=>{const invalid=snapshot.calculation.errors.some(e=>e.path===f.path);
    const confirmed=!invalid&&f.value!==''&&facts.some(fact=>fact.field_ids?.includes(f.id)&&guruAiText(fact.answer)===f.value);
    return {...f,section:'product',target:f.value===''||invalid,confirmed,invalid,verification:confirmed?'user_answer':'existing_value_not_confirmed',question:f.name};
  });
}
const fieldsCount = s => guruAiUnitFields(s).filter(f => f.kind !== 'row' && f.value !== '').length;
function guruAiUnitOpen(productId) {
  if (!guruGptFillIsLocal() || guruGptFillRunning || activeGateId !== 'gate-1' || guruV194SelectedProduct(state)?.id !== productId) return;
  const s = { domain:'unit',scope:'product',workspace:state,productId,productName:guruV194SelectedProduct(state).name,busy:'',error:'',message:'',answers:{},improveEdits:{},pendingAnswers:{},undo:[] };
  if(guruAiPanelState?.domain==='unit' && guruAiPanelState.busy && guruAiPanelState.productId===productId)return;
  const frame=guruAiUnitFrame(s);
  if(!frame)return;
  if(!frame.contentWindow?.GuruUnitAssistant){
    frame.addEventListener('load',()=>{if(s.workspace===state && activeGateId==='gate-1' && guruV194SelectedProduct(state)?.id===productId)guruAiUnitOpen(productId);},{once:true});
    return;
  }
  const store = guruAiSessionStore(s, false), draft = store?.drafts?.[productId];
  s.answers = {...draft?.answers};s.pendingAnswers = {...draft?.pendingAnswers};s.improveEdits = {...draft?.improveEdits};s.undo = store?.undos?.[productId] || [];
  guruAiPanelState = s;
  s.priceMode=Boolean(guruAiReviewOf(s)?.priceMode);
  void guruAiRunImprove();
}
function guruAiUnitStatus(s, fields) {
  const saved=guruAiReviewOf(s);
  // Older reviews contain an interview and proposals that were never accepted.
  const review=saved?.sourceAutofill && saved.stage==='done' ? saved : null;
  const stale=Boolean(review && review.fingerprint!==guruAiLevelFingerprint(s));
  return {review,pending:null,items:[],changes:[],next:s.busy?'busy':s.error?'retry':stale?'stale':'improve',stale,analyzed:Boolean(review)};
}
// A purchase quantity and its unit may have been recorded as one answer to two fields.
function guruAiUnitPrimaryFacts(facts, snapshot) {
  const sources=[];
  for(const fact of facts){
    const ids=fact.field_ids||[], raw=String(fact.answer||'').trim();
    if(!raw)continue;
    const source={id:fact.id,text:raw,original:raw,title:'Сохранённые данные продукта',question:fact.question};
    if(ids.length===1){
      const field=snapshot.fields.find(f=>f.id===ids[0]);
      if(!field)continue;
      if(field.id==='append:individual'){
        // Accept an explicitly labelled per-unit total in a primary record. A bare amount
        // does not distinguish an invoice for the period from the cost of one item.
        const match=raw.match(/^((?:полная |готовая )?себестоимость (?:на (?:одну )?единицу|одной (?:единицы|штуки|услуги)|одного (?:изделия|товара)|за единицу)(?: по расч[её]ту мастерской)?)\s*[:=—]\s*(\d+(?:[ \u00a0\u202f]\d{3})*(?:[.,]\d{1,2})?)\s*(?:₽|руб\.?|RUB)$/iu);
        if(match && !/(?:^|\s)(?:не|от|до|без|около|примерно|возможно|ориентир)(?:\s|$)/iu.test(match[1])){
          const amount=Number(match[2].replace(/\s/g,'').replace(',','.'));
          if(Number.isFinite(amount)&&amount>0){
            sources.push({...source,field_ids:ids,measureUnit:'₽',unitCostTotal:true,value:JSON.stringify({name:match[1].trim(),amount})});
            continue;
          }
        }
      }
      sources.push({...source,field_ids:ids,measureUnit:field.measureUnit});
      continue;
    }
    const qty=ids.find(id=>id.endsWith(':qty'));
    if(ids.length!==2 || !qty || !ids.includes(qty.slice(0,-3)+'unit'))continue;
    const field=snapshot.fields.find(f=>f.id===qty);
    if(!field)continue;
    const match=raw.match(/^(\d+(?:[.,]\d+)?)\s*(квадратн(?:ых|ый|ого)\s+метр(?:а|ов)?|кв\.?\s*м|м²|м2|кг|г|мл|л|м|шт\.?)$/iu);
    if(!match)continue;
    const unit=/^(квадрат|кв\.|кв\s|м[²2])/iu.test(match[2])?'м²':match[2].replace(/^шт\.?$/iu,'шт.');
    const companion=qty.slice(0,-3)+'unit';
    sources.push({...source,id:source.id+':qty',field_ids:[qty],text:match[1]+' '+unit,measureUnit:unit,value:match[1].replace(',','.'),companion});
    if(field.untouchedUnit && field.measureUnit!==unit)sources.push({...source,id:source.id+':unit',field_ids:[companion],text:unit,value:unit,companion:qty});
  }
  return sources;
}
function guruAiUnitContext(s) {
  const product = guruV194Product(s.productId, state), snapshot = guruAiUnitSnapshot(s);
  const foundation = guruGptStrategicFoundation(product);
  const params = new URL(guruAiUnitFrame(s).src).searchParams;
  const activeFacts = guruAiScopeFacts(s).filter(f => guruAiUnitFactCurrent(f,snapshot.model.business));
  const historicalFacts = guruAiScopeFacts(s).filter(f => !activeFacts.includes(f));
  const applicable=activeFacts.filter(f=>!f.source_period || (!snapshot.model.business.periodStart || f.source_period.start===snapshot.model.business.periodStart) &&
    (!snapshot.model.business.periodEnd || f.source_period.end===snapshot.model.business.periodEnd));
  const sources=guruAiUnitPrimaryFacts(applicable,snapshot);
  const cardPrice=params.get('price'), cost=params.get('unitcost'), model=snapshot.model;
  if (cardPrice && Number(cardPrice)>0) sources.push({id:'card:price',title:'Карточка продукта · цена',text:cardPrice+' ₽',field_ids:['pricing.actual'],measureUnit:'₽',value:cardPrice});
  if (cost && Number(cost)>=0 && !model.budgets.length && (!Number(model.product.qualityLoss) || model.product.aiPlanBasis?.qualityLoss) && model.product.individual.filter(r=>!snapshot.activeIndividualIds || snapshot.activeIndividualIds.includes(r.id)).every(r=>r.aiPlanBasis?.amount && r.aiPlanBasis?.name) && !model.product.work.length && !model.product.baseMaterials.length && !model.product.extraMaterials.length) {
    const row={name:'Себестоимость из сохранённого расчёта',amount:Number(cost)};
    sources.push({id:'card:unitcost',unitCostTotal:true,title:'Юнит-экономика продукта · себестоимость единицы',text:cost+' ₽',field_ids:['append:individual'],measureUnit:'₽',value:JSON.stringify(row)});
  }
  let offerUrl='';
  if ((!model.pricing.actual || model.pricing.aiPlanBasis?.actual) && !cardPrice) {
    const registry=guruPassportCatalogLandings(state,guruPassportSourceTarget(state),product.id);
    if (registry.row && registry.rows.filter(row=>row.url===registry.row.url).length===1) offerUrl=registry.row.url;
  }
  return {project_id:s.workspace.project.id,selected_product:{id:product.id,name:product.name,type:model.product.type},currency:'RUB',strategy:foundation,gate1_price:cardPrice,offer_url:offerUrl,
    ...(s.priceMode?{analysis_task:'Разобрать затраты при заданной итоговой цене. Сохранить цену владельца.',price_breakdown:snapshot.sale}:{}),
    calculation:model,existing_inputs:snapshot.fields.filter(f=>f.kind!=='row').map(({id,value})=>({id,value})),native_results:snapshot.results,
    missing:s.priceMode?snapshot.sale.gaps:snapshot.calculation.missing,errors:snapshot.calculation.errors,
    historical_facts:historicalFacts,confirmed_facts:activeFacts, sources};
}
function guruAiUnitForeignCurrency(text) {
  return (String(text).match(/\p{Sc}/gu)||[]).some(symbol=>symbol!=='₽') || /\b(?:USD|EUR|GBP|CNY|JPY|CHF|CAD|AUD|NZD|INR|KZT|BYN|UAH|TRY|KRW|AED|RUR)\b|доллар|евро|юан|тенге|гривн|фунт|иен/i.test(text);
}
function guruAiUnitAnswerValid(s, answers) {
  for (const entry of answers) {
    if (guruAiUnitForeignCurrency(entry.answer)) {s.error='Все суммы расчёта — в рублях. Укажите сумму в ₽; курс не предполагается.';guruAiRender();return false;}
    if (/^-\s*\d/.test(entry.answer)) {s.error='Отрицательное значение не подходит. Исправьте ответ или укажите, что данных нет.';guruAiRender();return false;}
  }
  return true;
}
function guruAiUnitFactCurrent(fact,period) {
  const datesOnly=fact.field_ids?.length && fact.field_ids.every(id=>['business.periodStart','business.periodEnd'].includes(id));
  return Boolean(datesOnly || (fact.source_period && period.periodStart && period.periodEnd && fact.source_period.start===period.periodStart && fact.source_period.end===period.periodEnd));
}
function guruAiUnitEvidence(s, entry, context=guruAiUnitContext(s)) {
  const sources=new Map(context.sources.map(x=>[x.id,x])),evidence=entry.evidence||[];
  if(!evidence.length||evidence.some(e=>!sources.has(e.source)||!e.quote||!sources.get(e.source).text.includes(e.quote)))throw Error('Предложение без подтверждённого источника: '+entry.field.name);
  if(entry.field.type!=='date'&&evidence.some(e=>{const source=sources.get(e.source);return /^field:business\.period(?:Start|End)$/.test(e.source)||(source.field_ids?.length&&source.field_ids.every(id=>['business.periodStart','business.periodEnd'].includes(id)))}))throw Error('Ответ о датах не подтверждает расходы. Подтвердите сумму для текущего периода.');
  const text=evidence.map(e=>e.quote).join(' ').replace(/(?<=\d)[\s\u00a0\u202f]+(?=\d)/g,'');
  const full=evidence.map(e=>sources.get(e.source).text).join(' ');
  if(guruAiUnitForeignCurrency(full))throw Error('Источник содержит другую валюту: укажите подтверждённую сумму в рублях');
  const numbers=(text.match(/[+-]?\d+(?:[.,]\d+)?/g)||[]).map(x=>Number(x.replace(',','.')));
  const nativeUnits=guruAiUnitSnapshot(s).units;
  const meta=unit=>{
    const u=String(unit||'').trim().toLocaleLowerCase('ru-RU').replace(/\./g,'');
    if(/^(?:ч|час(?:а|ов)?|h|hr|hrs|hours?)$/.test(u))return {group:'time',factor:1};
    if(/^(?:мин|min)/.test(u))return {group:'time',factor:1/60};
    if(/^(?:см|cm)$/.test(u))return {group:'length',factor:1/100};
    if(/^(?:мм|mm)$/.test(u))return {group:'length',factor:1/1000};
    if(/^(?:₽|руб(?:ль|ля|лей)?|rub)$/.test(u))return {group:'currency',factor:1};
    if(u==='%')return {group:'percent',factor:1};
    const key=/^(?:м(?:етр(?:а|ов)?)?|m)$/.test(u)?'м':/^(?:[мm][²2]|кв\s*м)$/.test(u)?'м²':/^(?:кг|kg|килограмм(?:а|ов)?)$/.test(u)?'кг':/^(?:г|g|гр|грамм(?:а|ов)?)$/.test(u)?'г':/^(?:л|l|литр(?:а|ов)?)$/.test(u)?'л':/^(?:мл|ml)$/.test(u)?'мл':/^(?:шт|штук(?:а|и)?|ед(?:иниц(?:а|ы)?)?)$/.test(u)?'шт.':/^уп$/.test(u)?'уп.':unit;
    return nativeUnits[key];
  };
  const unitPattern='minutes?|min|hours?|hrs?|h|kg|ml|l|g|m[²2]|m|мин(?:ут(?:а|ы|у|ой|ами|ах)?)?|час(?:а|ов)?|ч|см|cm|мм|mm|м[²2]|кв\\.?\\s*м|метр(?:а|ов)?|мл|литр(?:а|ов)?|л|кг|килограмм(?:а|ов)?|грамм(?:а|ов)?|гр|г|штук(?:а|и)?|шт\\.?|ед(?:иниц(?:а|ы)?)?\\.?|уп\\.?|руб(?:ль|ля|лей)?\\.?|RUB|₽|%|м';
  const pairPattern=new RegExp('([+-]?\\d+(?:[ \u00a0\u202f]\\d{3})*(?:[.,]\\d+)?)\\s*(?:[а-яё]+\\s+){0,2}?('+unitPattern+')(?![\\p{L}²])','giu');
  const pairs=[];
  for(const e of evidence){
    const citedNumbers=(e.quote.replace(/(?<=\d)[\s\u00a0\u202f]+(?=\d)/g,'').match(/[+-]?\d+(?:[.,]\d+)?/g)||[]).map(x=>Number(x.replace(',','.')));
    const source=sources.get(e.source), raw=source.text, all=[...raw.matchAll(pairPattern)];
    const occurrences=[];let offset=0,index;
    while((index=raw.indexOf(e.quote,offset))!==-1){
      const end=index+e.quote.length;
      if((/\d/.test(raw[index-1]||'')&&/\d/.test(e.quote[0]))||(/\d/.test(raw[end]||'')&&/\d/.test(e.quote.at(-1))))throw Error('Цитата обрезает число: уточните источник');
      const selected=all.filter(m=>m.index<end&&m.index+m[1].length>index)
        .map(m=>({number:Number(m[1].replace(/[\s\u00a0\u202f]/g,'').replace(',','.')),unit:meta(m[2])})).filter(x=>x.unit);
      occurrences.push(selected);offset=index+Math.max(1,e.quote.length);
    }
    const signature=list=>JSON.stringify(list.map(x=>[x.number,x.unit.group,x.unit.factor]).sort());
    if(occurrences.some(list=>signature(list)!==signature(occurrences[0])))throw Error('Цитата неоднозначна: включите конкретное число и его единицу');
    const found=occurrences[0]||[];
    pairs.push(...found);
    if(!found.length){
      let unit=meta(source.measureUnit);
      if(source.question){
        const words=new RegExp('(?:^|[^\\p{L}])('+unitPattern+')(?![\\p{L}²])','giu');
        const hints=[...source.question.matchAll(words)].map(m=>meta(m[1])).filter(x=>x&&(!unit||x.group===unit.group));
        const factors=[...new Set(hints.map(x=>x.group+':'+x.factor))];
        if(factors.length>1)throw Error('В вопросе несколько единиц. Укажите единицу явно в ответе.');
        if(factors.length===1)unit=hints[0];
      }
      if(unit)pairs.push(...citedNumbers.map(number=>({number,unit})));
    }
  }
  let value=entry.value;if(entry.field.kind==='row'){try{value=JSON.parse(value)}catch{throw Error('Некорректная статья затрат')}}
  const targetUnit=(key,row)=>{
    if(entry.field.kind!=='row'&&entry.field.measureUnit)return entry.field.measureUnit;
    if(key==='hours')return 'ч';if(['width','length'].includes(key))return 'м';
    if(['cost','amount','qualityLoss','actual','round'].includes(key))return '₽';if(['loss','markup','fees'].includes(key))return '%';
    if(['qty','start','end'].includes(key))return row?.unit;
    if(key==='usage')return row?.usageUnit||row?.unit||guruAiUnitSnapshot(s).model.materials.find(m=>m.id===row?.materialId)?.unit;
    return null;
  };
  const grounded=(value,key='',row=null)=>{
    if(value&&typeof value==='object')return Object.entries(value).every(([k,v])=>grounded(v,k,value));
    if(['materialId','laborId','name','category'].includes(key))return true;
    if(['unit','usageUnit'].includes(key)){
      const wanted=meta(value), pattern=new RegExp('(?:^|[^\\p{L}])('+unitPattern+')(?![\\p{L}²])','giu');
      const units=[...[...full.matchAll(pattern)].map(m=>meta(m[1])),...evidence.map(e=>meta(sources.get(e.source).measureUnit))].filter(Boolean);
      return Boolean(wanted&&units.some(found=>found.group===wanted.group&&found.factor===wanted.factor));
    }
    if(entry.field.type==='date')return text.includes(String(value));
    const n=Number(String(value).replace(',','.'));if(!Number.isFinite(n))return true;
    const rawTarget=targetUnit(key,row);if(key==='usage'&&!rawTarget)throw Error('Укажите единицу расхода в предложении');
    const target=meta(rawTarget);
    if(target&&pairs.length){
      const compatible=pairs.filter(p=>p.unit.group===target.group),values=[...new Set(compatible.map(p=>p.number*p.unit.factor/target.factor))];
      const slots=entry.field.kind==='row'?Object.entries(row).filter(([k,v])=>Number.isFinite(Number(v))&&meta(targetUnit(k,row))?.group===target.group).length:1;
      if(values.length>Math.max(1,slots))throw Error('В цитате несколько значений одной размерности. Уточните конкретное значение поля.');
      return compatible.some(p=>Math.abs(p.number*p.unit.factor/target.factor-n)<=Number.EPSILON*Math.max(1,Math.abs(n))*8);
    }
    return numbers.includes(n);
  };
  if(!grounded(value,entry.field.key))throw Error('Число или единица не подтверждены ответом: '+entry.field.name+'. Уточните значение, не используйте оценку ИИ.');
}
async function guruAiUnitExchange(s, phase) {
  const snapshot=guruAiUnitSnapshot(s), context=guruAiUnitContext(s), fields=guruAiUnitFields(s);
  const targets=fields.filter(f=>(f.value==='' || f.estimated || f.key==='unit' && f.untouchedUnit && context.sources.some(source=>source.companion && source.field_ids[0]===f.id)) && (!s.priceMode || f.id!=='pricing.actual' || f.estimated));
  const result=await guruAiRequest({mode:'gate0_improve',domain:'unit_economics',phase,source_autofill:true,project:context,fields:targets});
  guruAiCheckContext(s);
  if(guruAiPanelState!==s || !document.getElementById('guruAiPanel')) throw Error('Панель расчёта закрыта.');
  if(result.unit_profile!==1 || !result.source_autofill) throw Error('Сервер ещё не поддерживает заполнение по источникам.');
  const current=guruAiUnitContext(s);
  if(guruAiUnitSnapshot(s).serialized!==snapshot.serialized || JSON.stringify(current.sources)!==JSON.stringify(context.sources) || current.offer_url!==context.offer_url) throw Error('Расчёт или источник изменился во время анализа. Запустите заполнение ещё раз.');
  if(result.offer && context.offer_url && result.offer.url===context.offer_url && /^\d+(?:\.\d+)?$/.test(result.offer.price) && Number(result.offer.price)>0)
    context.sources.push({id:'official:offer',title:'Опубликованная цена продукта · '+context.offer_url,text:result.offer.price+' ₽',value:result.offer.price,measureUnit:'₽',field_ids:['pricing.actual']});
  if(result.receipt){
    const r=result.receipt, period=snapshot.model.business;
    if((!period.periodStart||period.periodStart===r.start) && (!period.periodEnd||period.periodEnd===r.end)){
      const title='Расчёт мастерской · '+r.start+' — '+r.end;
      for(const [id,value] of [['business.periodStart',r.start],['business.periodEnd',r.end]])
        context.sources.push({id:'receipt:'+id,title,text:value,value,field_ids:[id]});
      if(!r.conflict && Number.isFinite(r.amount) && r.amount>0)context.sources.push({id:'receipt:cost',title,text:r.amount+' ₽',value:JSON.stringify({name:r.name,amount:r.amount}),
        measureUnit:'₽',unitCostTotal:true,field_ids:['append:individual']});
    }
  }
  const findings=result.receipt?.conflict?['Суммы мастерской за выбранный период расходятся. Расчёт с оценками ИИ является плановым.']:[], entries=[];
  for(const field of targets){
    const refs=context.sources.filter(source=>source.field_ids?.length===1 && source.field_ids[0]===field.id);
    if(!refs.length)continue;
    const values=new Map();
    for(const source of refs){
      // A fact about several fields cannot establish which number belongs to each.
      // Direct entries and straightforward numeric answers are independently usable.
      const raw=source.text.trim();
      // Only an affirmative literal or an explicitly labelled record authorizes writing a number.
      // In particular a model cannot turn “не 10 %” or a price range into a fee.
      const literal=raw.replace(/^(?:(?:по (?:смет[еы]|накладной|сч[её]ту|договору|расч[её]ту мастерской))\s*[:—-]\s*)/iu,'');
      const numeric=literal.match(/^(\d{1,3}(?:[ \u00a0\u202f]\d{3})+|\d+)(?:([.,]\d+))?\s*(₽|руб(?:\.|л(?:ь|я|ей))?|RUB|%|шт\.?|штук(?:а|и)?|ед\.?|ч|час(?:а|ов)?|мин(?:ут(?:а|ы)?)?|кг|г|м²|м|см|мм|л|мл)?$/iu);
      let value=source.value;
      const proposals=(result.improvements||[]).filter(item=>item.id===field.id && item.evidence?.length && item.evidence.every(e=>e.source===source.id && e.quote && raw.includes(e.quote)));
      if(value===undefined){
        if(field.type==='number' && numeric)value=proposals.length===1?proposals[0].value:(numeric[1]+(numeric[2]||'')).replace(/\s/g,'').replace(',','.');
        else if(field.type==='date' && /^\d{4}-\d{2}-\d{2}$/.test(raw))value=raw;
        else if(field.type==='select' && field.options?.includes(raw))value=raw;
        else if(field.type==='text' && raw.length<=150 && !/[?!]/.test(raw) && !/^(?:да|нет|не |возможно|наверное|неизвестно)/iu.test(raw))value=raw;
        else if(field.kind==='row' && proposals.length===1 && raw===proposals[0].value)value=raw;
      }
      if(value===undefined || !String(value).trim())break;
      const evidence=[{source:source.id,quote:raw}];
      if(field.kind==='row' && !source.value && raw!==String(value))break;
      if(['text','select'].includes(field.type) && !raw.includes(String(value)))break;
      const destination=source.companion && field.untouchedUnit && field.key==='qty'?{...field,measureUnit:source.measureUnit}:field;
      try{guruAiUnitEvidence(s,{field:destination,value:String(value),evidence},context);}
      catch{break;}
      values.set(source.id,{id:field.id,value:String(value),source,field});
    }
    const distinct=new Set([...values.values()].map(item=>{
      if(field.type!=='number')return item.value;
      const unit=field.key==='qty' && field.untouchedUnit && item.source.companion ? item.source.measureUnit : field.measureUnit;
      return JSON.stringify([Number(item.value),unit]);
    }));
    if(values.size!==refs.length || distinct.size!==1){findings.push(field.name+' — источники расходятся или не подтверждают однозначное значение.');continue;}
    entries.push([...values.values()].find(item=>item.source.companion)||values.values().next().value);
  }
  const store=guruAiSessionStore(s,true), previous=guruAiReviewOf(s), applied=[];
  let fingerprint=snapshot.serialized;
  // Apply independently valid fields; keep linked dates atomic and a single undo for this run.
  const dates=entries.filter(item=>item.id==='business.periodStart'||item.id==='business.periodEnd');
  const batches=dates.length?[dates]:[], grouped=new Set(dates);
  for(const entry of entries){
    if(grouped.has(entry))continue;
    const needsPair=entry.source.companion && entry.field.untouchedUnit &&
      (entry.field.key==='unit' || entry.field.measureUnit!==entry.source.measureUnit);
    if(needsPair){
      const pair=entries.find(item=>item.id===entry.source.companion && item.source.companion===entry.id);
      if(!pair || grouped.has(pair)){findings.push(entry.field.name+' — пара «количество и единица» не подтверждена целиком.');continue;}
      batches.push([entry,pair]);grouped.add(pair);
    }else batches.push([entry]);
    grouped.add(entry);
  }
  const allocations=entries.some(e=>/^(?:append:(?:budgets|materials|labor|individual|work|baseMaterials|extraMaterials)|product\.qualityLoss|(?:budgets|individual|extraMaterials|work|baseMaterials):)/.test(e.id) && !e.source.unitCostTotal);
  const activeIndividual=snapshot.model.product.individual.filter(row=>!snapshot.activeIndividualIds || snapshot.activeIndividualIds.includes(row.id));
  const containsWholeCost=activeIndividual.some(row=>row.unitCostSource || (/себестоим|все.{0,8}затрат|готов.{0,8}затрат/i.test(row.name)&&Number(row.amount)>0));
  const costModel=snapshot.model;
  const replaceable=activeIndividual.length===1 && activeIndividual[0].aiPlanBasis?.amount && activeIndividual[0].aiPlanBasis?.name ? activeIndividual[0].id : null;
  const hasCostRows=(activeIndividual.length && !replaceable) || costModel.product.work.length || costModel.product.baseMaterials.length ||
    costModel.product.extraMaterials.length || costModel.budgets.length || (Number(costModel.product.qualityLoss)!==0 && !(replaceable && costModel.product.aiPlanBasis?.qualityLoss));

  for(const batch of batches){
    if(batch.some(e=>e.source.unitCostTotal && (allocations || hasCostRows) || !e.source.unitCostTotal && containsWholeCost && /^(?:append:(?:budgets|individual)|budgets:.*:amount|product\.qualityLoss)$/.test(e.id))){
      findings.push('Расходы не объединены автоматически: источник не разделяет готовую себестоимость и дополнительные статьи.');continue;
    }
    if(result.receipt && batch.some(e=>e.source.id==='receipt:cost')){
      const b=guruAiUnitSnapshot(s).model.business;
      if(b.periodStart!==result.receipt.start || b.periodEnd!==result.receipt.end)continue;
    }
    let written;
    try{written=guruAiUnitApi(s).commit(batch.map(({id,value,source})=>source.unitCostTotal
      ? {id,value,replaceEstimate:replaceable,costBasis:source.id==='card:unitcost'?'product':'period'} : {id,value}),fingerprint,{},true);}
    catch(error){findings.push(batch.map(item=>item.field.name).join(', ')+' — '+error.message);continue;}
    fingerprint=written.after;
    for(const entry of batch)applied.push({id:entry.id,name:entry.field.name,value:entry.value,source:entry.source.title,quote:entry.source.original||entry.source.text});
  }
  if(applied.length){s.undo.push({before:snapshot.serialized,after:fingerprint,priorReview:previous?.sourceAutofill?{...previous}:null});store.undos[s.productId]=s.undo;}
  const remaining=guruAiUnitSnapshot(s);
  const gaps=s.priceMode?remaining.sale.gaps:[...remaining.calculation.missing,...remaining.calculation.errors.map(e=>e.text)];
  const unchanged=(previous?.applied||[]).filter(old=>!applied.some(entry=>entry.id===old.id) &&
    (previous.fingerprint===snapshot.serialized || snapshot.fields.some(field=>field.id===old.id && field.value===old.value)));
  applied.unshift(...unchanged);
  const uncovered=remaining.fields.filter(field=>field.kind==='scalar' && field.value==='').map(field=>field.name);
  const review={domain:'unit',scope:'product',sourceAutofill:true,priceMode:Boolean(s.priceMode),stage:'done',questions:[],items:[],applied,
    fingerprint,at:new Date().toISOString(),findings:[...applied.map(x=>x.name+' ← '+x.source+' · '+x.quote),...findings,...gaps.map(gap=>'Для расчёта отсутствуют данные · '+gap)],uncovered:[...new Set(uncovered)]};
  store.reviews[s.productId]=review;
  s.message='Автоматически заполнено полей: '+(applied.length-unchanged.length)+'.';
  if(result.model_unavailable)s.message+=' Анализ текста недоступен. Структурированные источники обработаны.';
  flashSaving();
  return review;
}
function guruAiUnitPlanFields(snapshot){
  const model=snapshot.model, product=model.product, ids=new Set(snapshot.activeIndividualIds);
  const fields=snapshot.fields.filter(field=>field.kind==='scalar' && field.value==='' &&
    (!field.id.startsWith('individual:') || ids.has(decodeURIComponent(field.id.split(':')[1]))));
  const add=kind=>fields.push(snapshot.fields.find(f=>f.id==='append:'+kind));
  if(!ids.size && !product.work.length && !product.baseMaterials.length && !product.extraMaterials.length)add('individual');
  for(const [key,kind] of [['materialId','materials'],['laborId','labor']]){
    if(!model[kind].length && fields.some(f=>f.key===key))add(kind);
  }
  return fields;
}
async function guruAiUnitFillPlan(s,before,priorReview,undoCount){
  guruAiCheckContext(s);
  if(guruAiPanelState!==s)throw Error('Панель расчёта закрыта.');
  const snapshot=guruAiUnitSnapshot(s), fields=guruAiUnitPlanFields(snapshot), review=guruAiReviewOf(s);
  const sourceFindings=review.findings.filter(text=>text.includes('расходятся') || text.includes('не объединены'));
  let pending=fields;
  for(let phase=0;pending.length && phase<3;phase++){
    const current=guruAiUnitSnapshot(s);
    // Material selection determines whether the calculator exposes count or width and length.
    const refs=pending.filter(f=>f.key==='materialId' || f.key==='laborId');
    const fields=refs.length ? pending.filter(f=>refs.includes(f) || ['append:materials','append:labor','business.periodStart','business.periodEnd'].includes(f.id)) : pending;
    const context=guruAiUnitContext(s);
    // Browser-local day keeps the planning horizon aligned with the user's calendar.
    const today=new Date(),day=[today.getFullYear(),String(today.getMonth()+1).padStart(2,'0'),String(today.getDate()).padStart(2,'0')].join('-');
    const result=await guruAiRequest({mode:'gate0_improve',domain:'unit_economics',phase:'complete_plan',project:{...context,day},fields});
    guruAiCheckContext(s);
    if(guruAiPanelState!==s || !document.getElementById('guruAiPanel'))throw Error('Панель расчёта закрыта.');
    if(current.serialized!==guruAiUnitSnapshot(s).serialized || JSON.stringify(context)!==JSON.stringify(guruAiUnitContext(s)))throw Error('Расчёт или источник изменился во время заполнения. Повторите запуск для актуальных данных.');
    const plan=new Map((result.plan||[]).map(entry=>[entry.id,entry]));
    if(plan.size!==fields.length || !fields.every(f=>typeof plan.get(f.id)?.value==='string' && plan.get(f.id).value.trim() && typeof plan.get(f.id).basis==='string' && plan.get(f.id).basis.trim()))
      throw Error('ИИ вернул неполный набор полей. Плановые оценки не сохранены.');
    const entries=fields.map(f=>({id:f.id,value:plan.get(f.id).value,estimate:plan.get(f.id).basis}));
    const written=guruAiUnitApi(s).commit(entries,current.serialized,{},true);
    if(s.undo.length===undoCount)s.undo.push({before,after:written.after,priorReview:priorReview?.sourceAutofill?priorReview:null});
    else s.undo[s.undo.length-1].after=written.after;
    guruAiSessionStore(s,true).undos[s.productId]=s.undo;
    review.fingerprint=written.after;
    for(const f of fields)review.applied.push({id:f.id,name:f.name,value:plan.get(f.id).value,source:'Плановая оценка ИИ',quote:plan.get(f.id).basis});
    pending=guruAiUnitPlanFields(guruAiUnitSnapshot(s));
  }
  const done=guruAiUnitSnapshot(s), unfilled=guruAiUnitPlanFields(done);
  review.uncovered=unfilled.map(f=>f.name);
  review.completePlan=unfilled.length===0 && done.calculation.ready;
  review.findings=review.applied.map(x=>x.name+' ← '+x.source+' · '+x.quote).concat(sourceFindings,done.calculation.missing,done.calculation.errors.map(e=>e.text));
  s.message=review.completePlan?'Все поля расчёта заполнены.':('Расчёт требует проверки: '+[...review.uncovered,...done.calculation.missing,...done.calculation.errors.map(e=>e.text)].join(' · '));
  flashSaving();
}
async function guruAiUnitWrite(s, entries) {
  const review=guruAiReviewOf(s);if(!review)return {saved:[],failed:['Нет анализа']};
  try {
    guruAiCheckContext(s);entries.forEach(e=>guruAiUnitEvidence(s,e));
    for (const entry of entries.filter(e=>e.field.kind==='row')) {
      const value=JSON.parse(entry.value);
      for (const [key,kind] of [['materialId','materials'],['laborId','labor']])
        if (value[key]==='@new:'+kind && review.items.some(item=>item.id==='append:'+kind) && !entries.some(e=>e.field.id==='append:'+kind))
          throw Error('Сначала примите новую запись за период или примите связанные предложения вместе');
    }
    const result=guruAiUnitApi(s).commit(entries.map(e=>({id:e.field.id,value:e.value})),review.fingerprint,review.bindings);
    review.bindings=result.created;review.fingerprint=result.after;s.undo.push({before:result.before,after:result.after});guruAiSessionStore(s,true).undos[s.productId]=s.undo;
    flashSaving();
    return {saved:entries,failed:[]};
  }catch(error){return {saved:[],failed:[error.message]};}
}
function guruAiUnitPreview(field,value) {
  try {const row=JSON.parse(value), model=guruAiUnitSnapshot(guruAiPanelState).model;return '<dl class="guru-ai-summary">'+Object.entries(row).map(([key,value])=>{let shown=value;if(key==='materialId'||key==='laborId')shown=String(value).startsWith('@new:')?'Новая запись из предложения выше':(model[key==='materialId'?'materials':'labor'].find(x=>x.id===value)?.name||'Запись не найдена');return `<dt>${guruGptCardEscape(field.labels[key]||key)}</dt><dd>${guruGptCardEscape(shown)}</dd>`}).join('')+'</dl>';}catch{return '<p role="alert">Некорректное предложение статьи затрат</p>';}
}
function guruAiUnitPriceHtml(s) {
  const snapshot=guruAiUnitSnapshot(s),sale=snapshot.sale;
  if(s.saleDraft===undefined)s.saleBase=snapshot.serialized;
  const value=s.saleDraft??snapshot.model.pricing.actual??'';
  const money=n=>Number.isFinite(n)?n.toLocaleString('ru-RU',{style:'currency',currency:'RUB'}):'Нет подтверждённых данных';
  const row=(label,n)=>`<p><span>${guruGptCardEscape(label)}</span> <b>${money(n)}</b></p>`;
  return `<form class="guru-ai-section" data-unit-price-form>
    <label class="guru-gpt-card-instruction"><span>Итоговая цена за единицу, ₽</span>
      <input type="text" inputmode="decimal" required data-unit-sale-price value="${guruGptCardEscape(value)}" ${s.busy?'disabled':''}></label>
    <button type="submit" class="btn secondary" ${s.busy?'disabled':''}>Разобрать цену с ИИ</button>
    ${Number.isFinite(sale.price)&&sale.price>0?`<div class="guru-ai-summary"><b>Состав цены ${money(sale.price)} за единицу</b>
      ${sale.rows.map(item=>row(item.label,item.amount)).join('')}
      ${row('Комиссии и налоги',sale.retained)}${row('Плановая чистая прибыль',sale.netProfit)}
      ${Number.isFinite(sale.knownRemainder)?row('Остаток после известных затрат и удержаний',sale.knownRemainder)+'<small>Из остатка предстоит вычесть дополнительные расходы, если они не включены в себестоимость.</small>':''}
      </div><small>Прибыль после всех введённых затрат и удержаний.</small>`:''}
    ${sale.gaps.length&&Number.isFinite(sale.price)?`<p>Для полного расчёта отсутствуют данные · ${sale.gaps.map(guruGptCardEscape).join(' · ')}.</p>`:''}
  </form>`;
}

document.addEventListener('submit', event=>{
  const form=event.target;
  if(!form.matches?.('#guruAiPanel [data-unit-price-form]'))return;
  event.preventDefault();
  const s=guruAiPanelState;
  if(s?.domain!=='unit'||s.busy)return;
  try {
    guruAiUnitApi(s).setSalePrice(form.querySelector('[data-unit-sale-price]').value,s.saleBase);
    delete s.saleDraft;
    s.priceMode=true;
    guruAiRunImprove();
  } catch(error) {
    s.error=error.message;
    if(guruAiPanelState===s && s.workspace===state && guruV194SelectedProduct(state)?.id===s.productId)s.saleBase=guruAiUnitSnapshot(s).serialized;
    guruAiRender();
  }
});

function guruAiUnitResultHtml(s) {
  const snapshot=guruAiUnitSnapshot(s);
  return `<details class="guru-ai-details" ${snapshot.calculation.ready?'open':''}><summary>Финансовый результат штатного калькулятора</summary>${snapshot.calculation.ready?snapshot.results.map(r=>`<p><b>${guruGptCardEscape(r.name)}</b>: ${guruGptCardEscape(r.value)}</p>`).join(''):`<p>Пока не хватает данных: ${guruGptCardEscape([...snapshot.calculation.missing,...snapshot.calculation.errors.map(e=>e.text)].join('; '))}</p>`}<p>Прибыль учитывает введённые затраты и удержания. В Gate8 цена и маржа передаются штатно; рекламу прогноз вычитает отдельно. CPA и ROMI требуют данных о рекламе и продажах.</p></details>`;
}
window.addEventListener('message', event => {if(event.origin===location.origin&&event.data?.type==='guru-brown-calculator-data'&&guruAiPanelState?.domain==='unit'&&document.getElementById('guruAiPanel'))guruAiRenderSoon();});


/* Factual profile of the same GURU assistant transport. Only the Passport
   fields and catalogue identifiers are supplied to this profile. */
function guruAiPassportSnapshot(scope, productId) {
  if (!["company", "catalog", "product"].includes(scope)) return null;
  const categories = (state.project.productRegistryV185 || []).map(({ id, name }) => ({ id, name }));
  const items = state.project.catalogItemsV189 || [];
  const item = items.find(({ id }) => id === productId);
  if (scope === "product" && !item) return null;
  const fields = scope === "company" ? guruPassportCompanyFacts().map(({ key, label, value, optional }) => ({ id: key, label, value, optional }))
    : item ? [
      { id: "product-name", label: "Название", value: item.name },
      { id: "description", label: "Фактическое описание", value: item.description || "" },
      { id: "continuum", label: "Тип продукта / услуги", value: GURU_PRODUCT_CONTINUUMS_V187.find(([key]) => key === item.continuum)?.[1] || "" },
      { id: "classification", label: "Категории", value: megaPlatformProductCategoryIds(item.id, state).map((id) => categories.find((entry) => entry.id === id)?.name).filter(Boolean).join(", ") },
    ] : [];
  const sources = fields.filter(({ value }) => value.trim()).map(({ id, value }) => ({ id: `field:${id}`, value }));
  if (scope !== "company") sources.push(...categories.map(({ id, name }) => ({ id: `category:${id}`, value: name })));
  if (scope === "catalog") sources.push(...items.filter(({ name }) => name).map(({ id, name }) => ({ id: `product:${id}`, value: name })));
  const memberships = scope === "catalog" ? items.filter(({ name }) => name).map(({ id }) => ({
    product_id: id, category_ids: megaPlatformProductCategoryIds(id, state),
  })) : [];
  return { scope, fields, sources, categories: scope === "product" ? categories : [], memberships };
}

function guruAiPassportProposalValid(item, snapshot) {
  if (!item || typeof item.value !== "string" || typeof item.quote !== "string" ||
      !item.value.trim() || !item.quote.trim()) return false;
  const source = snapshot.sources.find(({ id }) => id === item.source_id);
  if (!source || !source.value.includes(item.quote)) return false;
  if (item.id === "classification") return snapshot.scope === "product" &&
    item.source_id.startsWith("field:") && item.source_id !== "field:classification" &&
    snapshot.categories.some(({ id }) => id === item.value);
  // The writeable text is a literal fact already present at this level.
  return item.source_id.startsWith("field:") && item.source_id !== "field:continuum" &&
    item.source_id !== "field:classification" && ["name", "niche", "geography", "website", "product-name", "description"].includes(item.id) &&
    snapshot.fields.some(({ id, value }) => id === item.id && value !== item.value) &&
    (item.id !== "website" || /^https?:\/\/[^\s]+$/i.test(item.value)) &&
    item.quote.includes(item.value.trim());
}

async function guruAiPassportReview(button) {
  const scope = button.dataset.passportAi;
  const productId = button.closest("[data-passport-product]")?.dataset.passportProduct;
  const workspace = state;
  const snapshot = guruAiPassportSnapshot(scope, productId);
  const output = button.nextElementSibling;
  if (!snapshot || !output?.hasAttribute("data-passport-ai-result")) return;
  const fingerprint = JSON.stringify(snapshot);
  button.disabled = true;
  output.textContent = "Проверяю сведения…";
  try {
    const answer = await guruAiRequest({ mode: "gate0_improve", domain: "project_passport", project: snapshot });
    if (workspace !== state || !output.isConnected) return;
    if (answer.passport_profile !== 1) throw new Error("Сервер не подтвердил профиль Паспорта.");
    if (fingerprint !== JSON.stringify(guruAiPassportSnapshot(scope, productId))) {
      output.textContent = "Сведения изменились во время проверки. Запустите проверку снова.";
      return;
    }
    const proposals = (answer.proposals || []).filter((item) => guruAiPassportProposalValid(item, snapshot) &&
      (item.id !== "classification" || !megaPlatformProductCategoryIds(productId, state).includes(item.value)));
    const message = (text) => `<li>${escapeHtml(text)}</li>`;
    const issues = (answer.findings || []).filter(({ text, source_ids }) =>
      typeof text === "string" && source_ids?.length && source_ids.every((id) => snapshot.sources.some((source) => source.id === id)));
    const questions = (answer.questions || []).filter(({ id, text }) =>
      typeof text === "string" && snapshot.fields.some((field) => field.id === id && !field.optional && !field.value.trim()));
    output.innerHTML = `<section class="guru-ai-section" aria-label="Проверка сведений">
      ${issues.length || questions.length ? `<ul>${issues.map(({ text }) => message(text)).join("")}${questions.map(({ text }) => message(text)).join("")}</ul>` : ""}
      ${proposals.length ? `<ul class="guru-ai-proposals">${proposals.map((item, index) => {
        const field = snapshot.fields.find(({ id }) => id === item.id);
        const value = item.id === "classification" ? snapshot.categories.find(({ id }) => id === item.value)?.name : item.value;
        return `<li class="guru-ai-proposal-item"><strong>${escapeHtml(field.label)}</strong><p>${escapeHtml(value)}</p><small>Основание: ${escapeHtml(item.quote)}</small><div class="guru-gpt-card-actions"><button type="button" class="small-btn" data-passport-accept="${index}">Принять</button><button type="button" class="small-btn" data-passport-reject>Отклонить</button></div></li>`;
      }).join("")}</ul>` : ""}
      ${!issues.length && !questions.length && !proposals.length ? "<p>Нет замечаний или предложений по переданным сведениям.</p>" : ""}
      <p role="status" data-passport-ai-message></p>
    </section>`;
    output.onclick = (event) => {
      const accept = event.target.closest("[data-passport-accept]");
      const reject = event.target.closest("[data-passport-reject]");
      if (reject) { reject.closest("li")?.remove(); return; }
      if (!accept) return;
      const status = output.querySelector("[data-passport-ai-message]");
      if (workspace !== state || fingerprint !== JSON.stringify(guruAiPassportSnapshot(scope, productId))) {
        status.textContent = "Исходные сведения изменились. Проверьте их снова.";
        return;
      }
      const item = proposals[Number(accept.dataset.passportAccept)];
      const applied = item.id === "classification" ? guruPassportSetMembership(productId, item.value, true)
        : guruPassportWriteField(item.id, item.value, productId);
      if (!applied) { status.textContent = "Поле осталось прежним. Проверьте допустимость значения."; return; }
      if (productId) {
        guruPassportRefreshCatalog();
        guruPassportFocus(item.id === "classification" ? "" : item.id, productId);
      } else {
        const field = guruPassportLocate(item.id);
        if (field) field.value = item.value;
        accept.closest("li").remove();
        status.textContent = "Принято.";
      }
    };
  } catch (error) {
    if (output.isConnected) output.textContent = `Проверка не выполнена. ${error.message}`;
  } finally {
    button.disabled = false;
  }
}

document.addEventListener("click", (event) => {
  const button = event.target?.closest?.("[data-passport-ai]");
  if (button && activeView === "project") guruAiPassportReview(button);
});

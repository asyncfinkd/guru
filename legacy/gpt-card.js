/* ИИ для блока «Карточка товара · Продукт/Услуга» (Gate 1).

   ИИ собирает досье выбранного продукта: «Стратегическая основа» из Gate 0
   (guruGptStrategicFoundation: основной JTBD, сегмент, интент, УТП, оффер,
   описание, позиционирование, основа компании), проверенные факты от
   пользователя (общие с Gate 0), реальный спрос по JTBD и данные о
   конкурентах из Gate 1, поля и цену карточки, семантику страницы.

   Тот же порядок, что в Gate 0: анализ досье (бриф карточки по Котлеру,
   Джобсу, Юнгу и Бернейсу, оценка каждого заполненного поля, вопросы о
   недостающих фактах) → при нехватке фактов пауза с вопросами → тексты по
   брифу и фактам без повторного анализа → редактор (восемь критериев, в
   том числе достоверность; без длинных тире). Пустые поля заполняются,
   слабые улучшаются; разделы «Не учитывать» не трогаются.

   Панель: состояние, одна главная кнопка следующего шага, единый список
   текстов («Принять», «Отклонить», «Другой вариант»), «Подробнее» с брифом.
   Ничего не записывается без «Принять»; принятое можно отменить. Запись —
   тем же путём, что ручной ввод; записанное ИИ отмечается в строке карточки
   (guruGptFilledV1), а разделы — отметкой «Заполнено GPT». Массового
   заполнения нет: каждый продукт проверяется по очереди. Работает только в
   локальном режиме (npm run dev). */

// Поля карточки, которые GPT пишет. Цена, отзывы, карточки условий
// доставки, поля формы, семантика и CTA из стратегии Gate 0 — только контекст.
// limits — запасные ограничения длины; цифры из подсказки поля в
// интерфейсе («20–90 знаков», «максимум 65») главнее.
const GURU_GPT_CARD_TITLE_LIMITS = Object.freeze({ words_max: 8 });
const GURU_GPT_CARD_TEXT_LIMITS = Object.freeze({ words_max: 60 });
const GURU_GPT_CARD_FIELDS = [
  { attr: "data-goat-product-row-field-v514", key: "h1", label: "H1 · Название товара", limits: { words_max: 10 } },
  { attr: "data-page-context-key", key: "productHeroShortDescriptionV254", label: "Герой товара · Краткое описание", limits: { words_max: 45 } },
  { attr: "data-page-context-key", key: "productDeliveryGuaranteeTitleV255", label: "Доставка / оплата / гарантия · Заголовок", limits: GURU_GPT_CARD_TITLE_LIMITS },
  { attr: "data-page-context-key", key: "productDeliveryGuaranteeV253", label: "Доставка / оплата / гарантия · Описание", facts: true, limits: GURU_GPT_CARD_TEXT_LIMITS },
  { attr: "data-page-context-key", key: "productMeaningTitleV256", label: "Смысл товара · Заголовок", limits: GURU_GPT_CARD_TITLE_LIMITS },
  { attr: "data-page-context-key", key: "productMeaningV253", label: "Смысл товара · Текст", limits: GURU_GPT_CARD_TEXT_LIMITS },
  { attr: "data-page-context-key", key: "productCreationV253", label: "Как создаётся · Процесс создания", facts: true, limits: GURU_GPT_CARD_TEXT_LIMITS },
  { attr: "data-page-context-key", key: "productReviewsTitleV514", label: "Блок доверия · Заголовок H2", limits: GURU_GPT_CARD_TITLE_LIMITS },
  { attr: "data-goat-product-row-field-v514", key: "finalCta", label: "Финальная форма · Заголовок", limits: GURU_GPT_CARD_TITLE_LIMITS },
  { attr: "data-page-context-key", key: "page_settings_title_v513", label: "Страница · Заголовок" },
  { attr: "data-page-context-key", key: "page_settings_description_v513", label: "Страница · Описание", limits: { words_max: 30 } },
  { attr: "data-gate1-page-field", key: "title", label: "SEO · Title" },
  { attr: "data-gate1-page-field", key: "description", label: "SEO · Description" },
];
let guruGptCardState = null;
const guruGptCardSessions = new WeakMap();

// Company blog is a page profile of this same assistant, not a catalogue item.
const GURU_GPT_BLOG_FIELDS = [
  {attr:'data-blog-field-v1',key:'h1',label:'Герой блога · H1',limits:{words_max:10}},
  {attr:'data-blog-field-v1',key:'contextFields.blogSummary',label:'Герой блога · Описание блога',limits:GURU_GPT_CARD_TEXT_LIMITS},
  {attr:'data-blog-field-v1',key:'contextFields.blogLead',label:'Герой блога · Описание блога',limits:GURU_GPT_CARD_TEXT_LIMITS},
  {attr:'data-blog-field-v1',key:'contextFields.blogHubFeedTitleV2',label:'Лента публикаций · Заголовок',limits:GURU_GPT_CARD_TITLE_LIMITS},
  ...GURU_GPT_CARD_FIELDS.filter(field=>['page_settings_title_v513','page_settings_description_v513','title','description'].includes(field.key)),
];
const GURU_GPT_PAGE_CARDS = {blog_hub:'card-25',delivery_page:'card-28', ...GATE1_LEGAL_AUDIT_CARDS};
function* guruGptCardProfiles() {
  for(const profile of ['product','blog_hub','delivery_page']) yield profile;
  yield* Object.keys(GATE1_LEGAL_EDITOR);
}
const GURU_GPT_DELIVERY_FIELDS = [...guruDeliverySectionsV1().flatMap(s=>s.fields.map(f=>({attr:f.kind==='row'?'data-gate1-page-field':'data-page-context-key',key:f.key||f.field,label:s.title+' · '+f.label,limits:f.kind==='row'?{words_max:12}:f.key==='deliveryIntroV1'?{words_max:100}:{words_max:650},facts:true}))),...GURU_GPT_CARD_FIELDS.filter(f=>['page_settings_title_v513','page_settings_description_v513','title','description'].includes(f.key))];
function guruGptCardPageLabel(profile){return GATE1_LEGAL_EDITOR[profile]?.label || (profile==='delivery_page'?'Доставка / гарантии':profile==='blog_hub'?'Страница блога':'Карточка товара');}
function guruGptCardSubject(profile=guruGptCardState?.profile||'product') {
  if(!GURU_GPT_PAGE_CARDS[profile])return profile==='product'?guruV194SelectedProduct(state):null;
  const card=state?.gates?.find(gate=>gate.id==='gate-1')?.cards?.find(card=>card.id===GURU_GPT_PAGE_CARDS[profile]),row=card?.pageRows?.[0];
  return row?{id:'page:'+profile+':'+row.id,name:guruGptCardPageLabel(profile)+' · Компания',pageProfile:profile,cardId:card.id,rowId:row.id}:null;
}
function guruGptCardCurrent(s) {
  return Boolean(s&&s===guruGptCardState&&s.workspace===state&&s.projectId===activeProjectId&&activeGateId==='gate-1'&&guruGptCardSubject(s.profile)?.id===s.productId);
}
function guruGptCardLeave(s) {
  if (guruGptCardState !== s || guruGptCardCurrent(s)) return;
  guruGptDraftRestoreV3();
  if (s.busy || s.saving) {
    void s.draftCancel?.();
    // Keep undo and editor inputs, while late responses still hold the old session.
    const next = { ...s, busy: "", saving: false, draftCancel: null, draftJob: "", draftProgress: null };
    guruGptCardState = next;
    guruGptCardSessions.get(s.workspace)?.set(s.productId, next);
  }
  document.getElementById("guruGptCard")?.remove();
}
function guruGptCardById(id) {const subject=guruGptCardSubject();return subject?.pageProfile&&subject.id===id?subject:guruV194Product(id,state);}
function guruGptCardRegistry(article) {
  const cardId = article?.dataset.card;
  const editor = GATE1_LEGAL_EDITOR[guruGate1LegalKind(cardId)];
  if (editor) {
    const card = findCard(cardId);
    if (!card) return [];
    const fields = v22TemplateForCard(card).sections.flatMap(section => section.fields.map(field => ({
      attr: field.kind === "row" ? "data-gate1-page-field" : "data-page-context-key",
      key: field.key || field.field, label: section.title + " · " + field.label,
      limits: { words_max: field.kind === "row" ? 12 : 650 }, facts: true,
      ...(cardId === GATE1_LEGAL_AUDIT_CARDS.footer ? { section: section.key } : {}),
      ...(cardId === GATE1_LEGAL_AUDIT_CARDS.cookie_banner ? {
        templateHint: field.standard, limits: { words_max: field.key.endsWith("_intro") ? 50 : 9 },
      } : {}),
    })));
    const metadata = editor.urlKey ? GURU_GPT_CARD_FIELDS.filter(field =>
      ["page_settings_title_v513", "page_settings_description_v513", "title", "description"].includes(field.key)) : [];
    return [...fields, ...metadata];
  }
  return cardId==='card-28'?GURU_GPT_DELIVERY_FIELDS:cardId==='card-25'?GURU_GPT_BLOG_FIELDS:GURU_GPT_CARD_FIELDS;
}
function guruGptCardKey(field) {return field.attr==='data-blog-field-v1'?field.key.split('.').at(-1):field.key;}
function guruGptCardBlogStrategy() {
  // Reuse the factual company projection; disclosure/navigation state is excluded.
  const basis=guruGptStrategicFoundation(null);
  return {...basis,project:{...basis.project,website:megaPlatformUrl('fixed','home',state)},confirmed_facts:typeof guruAiFacts==='function'?guruAiFacts(''):[]};
}
async function guruGptCardRequest(payload,options) {const result=await guruGptRequest(payload,options);if((GURU_GPT_PAGE_CARDS[payload.profile]||payload.profile==='legal_page')&&result.profile!==payload.profile)throw Error('Сервер не подтвердил профиль страницы. Повторите запрос после обновления GURU.');return result;}

function guruGptCardArticle(profile=guruGptCardState?.profile||'product') {
  if(GURU_GPT_PAGE_CARDS[profile])return document.querySelector('#contentArea article.g1-card[data-card="'+GURU_GPT_PAGE_CARDS[profile]+'"]')||null;
  return [...document.querySelectorAll("#contentArea article.g1-card[data-card]")]
    .find((card) => card.querySelector('[data-v22-site-section="goat-product-hero-v514"]')) || null;
}

function guruGptCardElement(article, field) {
  return [...article.querySelectorAll(`[${field.attr}="${CSS.escape(field.key)}"]`)]
    .find((element) => element.matches("input, textarea") && !element.disabled && !element.readOnly) || null;
}

// Подсказка поля в интерфейсе: «ЗаголовокЗаголовок секции…», «Title 20–90 знаков…».
function guruGptCardHint(element) {
  const label = element.closest("label");
  if (!label) return "";
  return [...label.childNodes].filter((node) => node !== element && !node.contains?.(element))
    .map((node) => String(node.textContent || "").replace(/\s+/g, " ").trim()).filter(Boolean).join(" · ");
}

function guruGptCardLimits(field, hint) {
  const limits = { ...(field.limits || {}) };
  const parsed = typeof guruGptFillLimits === "function" ? guruGptFillLimits(hint) : null;
  if (parsed) {
    if (parsed.chars_max) delete limits.words_max; // в подсказке — знаки, их и держим
    Object.assign(limits, parsed);
  }
  const maximum = hint.match(/максимум\s+(\d+)/i);
  if (maximum) limits.chars_max = Number(maximum[1]);
  return Object.keys(limits).length ? limits : null;
}

function guruGptCardFields(article=guruGptCardArticle()) {
  if (!article) return [];
  const cardId = article.dataset.card;
  const legal = guruGate1LegalKind(cardId);
  const profile = legal || (cardId==='card-28'?'delivery_page':cardId==='card-25'?'blog_hub':'product');
  const page = legal || profile === "delivery_page" ? findCard(cardId)?.pageRows?.[0] : null;
  return guruGptCardRegistry(article).map((field) => {
    if (profile === "footer") {
      const hint = field.label;
      return { ...field, profile, id: `${field.attr}:${field.key}`,
        value: String(page?.contextFields?.[field.key] ?? ""), block: field.label,
        excluded: !page || page.contextFields?.[field.section + "__mode"] === "not_needed",
        hint, limits: guruGptCardLimits(field, hint) };
    }
    const element = guruGptCardElement(article, field);
    if (!element) return null;
    const section = element.closest("[data-v22-site-section]");
    const hint = [guruGptCardHint(element), field.templateHint].filter(Boolean).join(" · ");
    return {
      ...field,
      profile,
      id: `${field.attr}:${field.key}`,
      value: guruGptDraftFieldValueV3({...field,profile},element),
      section: section?.dataset.v22SiteSection || "",
      block: String(section?.querySelector(".v22-section-title")?.textContent || field.label).replace(/\s+/g, " ").trim(),
      // Раздел помечен «Не учитывать» — массовое заполнение его пропускает.
      excluded: Boolean(element.closest("[data-cookie-archived]") || section?.querySelector("input[data-goat-product-exclude-v553]:checked")) ||
        page?.contextFields?.[(section?.dataset.v22SiteSection || "") + "__mode"] === "not_needed",
      hint,
      limits: guruGptCardLimits(field, hint),
    };
  }).filter(Boolean);
}

// Остальное содержимое карточки — контекст (только чтение).
function guruGptCardContext(article, writable) {
  const ids = new Set(writable.map((field) => `${field.attr}=${field.key}`));
  return [...article.querySelectorAll("input, textarea")]
    .filter((element) => element.type !== "checkbox" && element.type !== "file" && (element.value || "").trim())
    .filter((element) => !element.matches("[data-page-semantic-input-v1]"))
    .filter((element) => !guruGptCardRegistry(article).some((field) => ids.has(`${field.attr}=${field.key}`) &&
      element.getAttribute(field.attr) === field.key))
    .map((element) => ({
      label: (element.closest("label")?.querySelector("span")?.textContent ||
        element.closest("[data-v22-site-section]")?.querySelector("h3, h4, strong")?.textContent || "").trim().replace(/\s+/g, " ").slice(0, 80),
      value: element.value.slice(0, 600),
    }))
    .slice(0, 60);
}

/* «Стратегическая основа» — главный контекст ИИ во всех гейтах после Gate 0.
   Gate 0 её формирует, следующие гейты читают. Основа собирается теми же
   функциями, что строят блок «Стратегическая основа» на экране
   (guruStrategicFoundationModelV286, guruStrategicFoundationContextCompanyV310),
   поэтому ИИ видит ровно то же, что пользователь: основной JTBD, сегменты со
   всеми характеристиками (препятствия, критерии выбора), поисковый интент,
   УТП, оффер и CTA, утверждённое описание, посадочную страницу,
   позиционирование, а также незаполненные шаги (gaps). Только чтение. */
/* Чтение данных проекта для ИИ без единой записи. Блоки на экране при первом
   показе нормализуют записи и создают пустые служебные контейнеры; здесь
   расчёт идёт на изолированном представлении проекта (тот же приём, что у
   расчёта готовности). Исключение внутри — исключение наружу. */
function guruGptIsolatedRead(calculate) {
  const run = () => {
    const inspected = guruReadinessInspect(state, (view) => nowGuideGate12WithView(() => calculate(view), view));
    if (inspected.unresolved || !inspected.status) throw new Error("данные проекта не прочитаны");
    return inspected.status;
  };
  return typeof nowGuideWithReadPass === "function" ? nowGuideWithReadPass(run) : run();
}

function guruGptStrategicFoundation(product) {
  const text = (value) => (typeof guruV185Text === "function" ? guruV185Text(value) : String(value || "").trim());
  const pairs = (items) => Object.fromEntries((items || [])
    .map(({ label, value }) => [text(label), text(value)]).filter(([label, value]) => label && value));
  const filled = (field) => {
    const value = text(field?.value);
    const hasCta = field?.cta !== undefined || Array.isArray(field?.ctas);
    return field?.complete === undefined ? (hasCta ? Boolean(value && text(field.cta)) : Boolean(value)) : Boolean(field.complete);
  };
  const isolated = guruGptIsolatedRead;
  const productPart = (workspace) => {
    const item = guruV194Product(product.id, workspace);
    if (!item) return { gaps: ["Продукт не найден"] };
    const model = guruStrategicFoundationModelV286(item, { readOnly: true });
    const { fields } = model;
    const gaps = [];
    const part = {
      name: text(fields.name.value),
      jtbd: model.descriptors.map((descriptor) => ({
        text: text(descriptor.text),
        main: descriptor.id === model.primaryId,
        keywords: (descriptor.entries || []).map((entry) => text(entry.value)).filter(Boolean).slice(0, 12),
        offer: descriptor.assignedOffer
          ? { value: text(descriptor.assignedOffer.offer), cta: pairs(descriptor.assignedOffer.ctas) } : null,
      })).filter((entry) => entry.text),
      segments: (model.segmentRows.length ? model.segmentRows : [fields.segment]).map((row) => ({
        value: text(row.value),
        segment: text(row.segmentLabel),
        characteristics: pairs(row.characteristics),
      })).filter((entry) => entry.value),
      search_intent: [text(fields.intent.value), ...(fields.intent.extras || []).map(({ value }) => text(value))].filter(Boolean).join(" · "),
      usp: text(fields.usp.value),
      offer: { value: text(fields.offer.value), cta: pairs(fields.offer.ctas) },
      approved_description: text(fields.description.value),
      landing: text(fields.landing.value),
      positioning: text(fields.positioning.value),
      gaps,
    };
    // Когда каждый элемент основы менялся в последний раз: при противоречии
    // между элементами приоритет у более позднего утверждённого изменения.
    const records = (workspace.project?.gate0ScopedValuesV194 || []).filter((record) =>
      record && !record.archived_at && record.product_id === item.id);
    const latest = (field) => records.filter((record) => record.field === field)
      .map((record) => String(record.approved_at || record.updated_at || "")).filter(Boolean).sort().at(-1) || "";
    part.updated = Object.fromEntries([["jtbd", "jtbd"], ["segments", "segments"], ["usp", "usp"], ["offer", "offers"],
      ["positioning", "positioning"], ["approved_description", "product_description"]]
      .map(([key, field]) => [key, latest(field)]).filter(([, value]) => value));
    if (!part.jtbd.length) gaps.push("JTBD не заполнен");
    else if (!model.primaryId) gaps.push("Не выбран основной JTBD");
    if (!model.keywordModel.finalEntries.length) gaps.push("Финальные ключевые слова не сформированы");
    [["segment", "Сегмент ЦА"], ["intent", "Поисковый интент"], ["usp", "УТП"], ["offer", "Оффер + CTA"],
      ["description", "Утверждённое описание"], ["landing", "Посадочная страница"], ["positioning", "Позиционирование"]]
      .forEach(([key, label]) => {
        const field = key === "segment" && model.segmentRows.length ? model.segmentRows[0] : fields[key];
        if (!filled(field)) gaps.push(`${label}: не готово`);
      });
    return part;
  };
  const companyPart = (workspace) => {
    const context = guruStrategicFoundationContextCompanyV310(workspace);
    const { fields } = context;
    return {
      brand_purpose: text(fields.brandPurpose.value),
      positioning: text(fields.positioning.value),
      ...(fields.usp?.value ? { usp: text(fields.usp.value) } : {}),
      segments: context.segmentRows.map((row) => ({ value: text(row.value), main: Boolean(row.primary) })).filter((entry) => entry.value),
      offers: context.offerRows.map((row) => ({ value: text(row.value), segment: text(row.segmentLabel), cta: pairs(row.ctas) }))
        .filter((entry) => entry.value),
      goals: context.goalRows.map((row) => ({ value: text(row.value), main: Boolean(row.primary), details: pairs(row.extras) }))
        .filter((entry) => entry.value),
      keywords: (context.keywordFoundation?.entries || []).map((entry) => text(entry?.value ?? entry)).filter(Boolean).slice(0, 20),
    };
  };
  const result = { source: "Стратегическая основа", product: {}, company: {} };
  if (product) {
    try { result.product = isolated(productPart); } catch (error) {
      console.warn("Стратегическая основа продукта не собрана для GPT", error);
      result.product = { gaps: ["Стратегическая основа продукта недоступна"] };
    }
  }
  try { result.company = isolated(companyPart); } catch (error) {
    console.warn("Стратегическая основа компании не собрана для GPT", error);
  }
  const project = state?.project || {};
  result.project = Object.fromEntries(Object.entries({
    name: project.name, niche: project.niche, geography: project.geography,
    description: project.description, client_result: project.clientResult,
  }).map(([key, value]) => [key, text(value)]).filter(([, value]) => value));
  return result;
}

// Контекст карточки товара (Gate 1) — «Стратегическая основа» продукта и компании.
function guruGptCardStrategy(product) {
  if(product?.pageProfile)return guruGptCardBlogStrategy();
  return guruGptStrategicFoundation(product);
}

// Другие товары той же категории — для «теста подмены» у редактора.
function guruGptCardSiblings(product) {
  let categoryIds = [];
  try { categoryIds = megaPlatformProductCategoryIds(product, state); } catch (_) {}
  const all = guruV194Products(state).filter((item) => item.id !== product?.id);
  const same = all.filter((item) => {
    try { return megaPlatformProductCategoryIds(item, state).some((id) => categoryIds.includes(id)); } catch (_) { return false; }
  });
  return (same.length ? same : all).map((item) => item.name).filter(Boolean).slice(0, 20);
}

function guruGptCardProduct(product) {
  if(product?.pageProfile)return {name:product.name,pageProfile:product.pageProfile};
  let category = "";
  try {
    const categoryId = megaPlatformProductCategoryIds(product, state)[0];
    category = (state?.project?.productRegistryV185 || []).find((item) => item.id === categoryId)?.name || "";
  } catch (_) {}
  return { name: product?.name || "", category, continuum: product?.continuum || "" };
}

function guruGptCardEscape(value) {
  return escapeHtml(String(value ?? ""));
}

function guruGptFooterRowRef(field) {
  if (field.attr !== "data-page-context-key" || field.key !== "legal_footer_intro" || !guruGptCardArticle("footer")) return null;
  const cardId = GATE1_LEGAL_AUDIT_CARDS.footer;
  const row = state?.gates?.find(gate => gate.id === "gate-1")?.cards?.find(card => card.id === cardId)?.pageRows?.[0];
  return row ? { cardId, row } : null;
}

// Объект, в котором поле хранится: contextFields строки страницы или сама строка.
function guruGptCardStore(field) {
  if (field.profile === "footer") return guruGptFooterRowRef(field)?.row.contextFields || null;
  const article = guruGptCardArticle(field.profile);
  const element = article && guruGptCardElement(article, field);
  if (!element) return null;
  if(field.attr==='data-blog-field-v1'){
    const model=element.closest('[data-blog-model-v1]'),entry=model&&guruBlogResolveV1(model.dataset.blogSourceV1,model.dataset.blogIdV1);
    if(!entry||entry.kind!=='hub'||!guruBlogAllowedV1(entry,field.key))return null;
    return field.key.startsWith('contextFields.')?entry.data.contextFields:entry.data;
  }
  const cardId = element.dataset.pageContextCardId || element.dataset.goatProductCardIdV514 || element.dataset.gate1PageCardId;
  const index = Number(element.dataset.pageContextIndex ?? element.dataset.goatProductPageIndexV514 ?? element.dataset.gate1PageIndex);
  const row = state?.gates?.find((gate) => gate.id === "gate-1")?.cards?.find((card) => card.id === cardId)?.pageRows?.[index];
  if (!row) return null;
  return field.attr === "data-page-context-key" ? (row.contextFields || null) : row;
}

// Строка карточки (продукт) по полю на странице.
function guruGptCardRowRef(field) {
  if (field.profile === "footer") return guruGptFooterRowRef(field);
  const article = guruGptCardArticle(field.profile);
  const element = article && guruGptCardElement(article, field);
  if (!element) return null;
  if(field.attr==='data-blog-field-v1'){
    const model=element.closest('[data-blog-model-v1]'),entry=model&&guruBlogResolveV1(model.dataset.blogSourceV1,model.dataset.blogIdV1);
    if(!entry||entry.kind!=='hub'||!guruBlogAllowedV1(entry,field.key))return null;
    return {cardId:entry.card.id,row:entry.data};
  }
  const cardId = element.dataset.pageContextCardId || element.dataset.goatProductCardIdV514 || element.dataset.gate1PageCardId;
  const index = Number(element.dataset.pageContextIndex ?? element.dataset.goatProductPageIndexV514 ?? element.dataset.gate1PageIndex);
  const row = state?.gates?.find((gate) => gate.id === "gate-1")?.cards?.find((card) => card.id === cardId)?.pageRows?.[index];
  return row ? { cardId, row } : null;
}

// Отметка «записано GPT»: текст поля, пока его не правили вручную.
function guruGptCardMark(field, text) {
  const ref = guruGptCardRowRef(field);
  if (!ref) return;
  ref.row.guruGptFilledV1 = { ...(ref.row.guruGptFilledV1 || {}), [field.id]: String(text) };
}

function guruGptCardUnmark(field) {
  const ref = guruGptCardRowRef(field);
  const marks = ref?.row.guruGptFilledV1;
  if (!marks || !(field.id in marks)) return;
  delete marks[field.id];
  if (!Object.keys(marks).length) delete ref.row.guruGptFilledV1;
}

function guruGptCardQualityText(quality) {
  if (!quality) return "";
  if (!quality.passed) return `Проверка: не пройдена${quality.cliches?.length ? ` — штампы: ${quality.cliches.join(", ")}` : ""}${quality.issues?.length ? ` — ${quality.issues.at(-1)}` : ""}. Не выбрано.`;
  const scores = quality.scores || {};
  return `Проверка редактора: ${Object.entries(GURU_GPT_FILL_QUALITY_LABELS).filter(([key]) => key in scores)
    .map(([key, label]) => `${label} ${scores[key]}`).join(", ")}${quality.revised ? " · исправлено" : ""}.`;
}

function guruGptFooterWrite(ref, key, value) {
  updatePageContextField({ type: "input", target: { value, dataset: {
    pageContextCardId: ref.cardId, pageContextIndex: "0", pageContextKey: key,
  } } });
}

function guruGptCardWrite(field, value) {
  if (field.profile === "footer") {
    const ref = guruGptFooterRowRef(field);
    if (!ref) return false;
    guruGptFooterWrite(ref, field.key, value);
    return true;
  }
  const article = guruGptCardArticle(field.profile);
  const element = article && guruGptCardElement(article, field);
  if (!element) return false;
  element.value = value;
  element.dispatchEvent(new Event("input", { bubbles: true }));
  if (!guruGate1BatchedPageCards || field.attr === "data-blog-field-v1")
    element.dispatchEvent(new Event("change", { bubbles: true }));
  return true;
}


/* ---------- Досье продукта для ИИ ----------
   Всё, что известно о продукте, кроме полей самой карточки: реальный спрос
   по JTBD (фразы и частоты из блока «Спрос») и данные о конкурентах из
   «Сравнения» (оффер, доставка, доверие, выводы «что взять», «чем
   отличаться»). Только чтение, на изолированной копии проекта. */
function guruGptCardDossier(product) {
  if(product?.pageProfile==='delivery_page')return {demand:[],competitors:[],fulfilment:guruDeliveryContextV1()};
  if(product?.pageProfile){const card=findCard("card-25");return {demand:[],competitors:[],publications:guruBlogHubSourcesV2(card).map(({title,summary,url})=>({title,summary,url}))};}
  const text = (value) => guruV185Text(value);
  try {
    return guruGptIsolatedRead(() => {
      const model = typeof g1ProductComparisonModel === "function" ? g1ProductComparisonModel(product.id) : null;
      if (!model) return { demand: [], competitors: [] };
      // Все фразы блока «Спрос» с показами; привязка к JTBD — где она есть.
      const jtbdOf = new Map();
      for (const group of model.jtbds || []) for (const phrase of group.phrases || [])
        if (!jtbdOf.has(phrase.key)) jtbdOf.set(phrase.key, text(group.text || group.title || ""));
      const number = (value) => Number(String(value ?? "").replace(/\s+/g, "").replace(",", ".")) || null;
      const context = typeof guruGate1FinalPainContextV259 === "function" ? guruGate1FinalPainContextV259(product, false, { readOnly: true }) : null;
      const entries = typeof g1pdSourcesV1 === "function" ? g1pdSourcesV1(product, context?.itemData) : [];
      const demand = entries.map((entry) => ({
        phrase: text(entry.text),
        impressions: number(entry.demand?.row?.vol ?? entry.metrics?.vol),
        queries: number(entry.demand?.row?.queryCount ?? entry.metrics?.queryCount),
        jtbd: jtbdOf.get(entry.key) || "",
      })).filter((entry) => entry.phrase)
        .sort((a, b) => (b.impressions ?? -1) - (a.impressions ?? -1)).slice(0, 20);
      const competitors = (model.entry?.competitors || []).slice(0, 8).map((competitor) => {
        const notes = {};
        for (const [key, value] of Object.entries(competitor.bergenV543 || {})) {
          if (typeof value === "string" && text(value) && Object.keys(notes).length < 14) notes[key] = text(value).slice(0, 240);
        }
        return { name: text(competitor.name || competitor.title), url: text(competitor.url || competitor.landing || ""),
          type: typeof g1ProductComparisonType === "function" ? g1ProductComparisonType(competitor, model.jtbds) : "", notes };
      }).filter((competitor) => competitor.name);
      return { demand, competitors };
    });
  } catch (error) {
    console.warn("ИИ: спрос и конкуренты не прочитаны", error);
    return { demand: [], competitors: [] };
  }
}

// Основа Gate 0 + факты пользователя + уже заданные вопросы (повторно не спрашивать).
function guruGptCardStrategyFull(product) {
  const strategy = guruGptCardStrategy(product);
  if (typeof guruAiContextFor === "function") {
    const extra = guruAiContextFor(product.pageProfile?"":product.id);
    if (extra.unanswered_questions) strategy.unanswered_questions = extra.unanswered_questions;
    if (extra.asked_questions) strategy.asked_questions = extra.asked_questions;
  }
  if(product.pageProfile==='delivery_page'){
    strategy.confirmed_facts=(strategy.confirmed_facts||[]).filter(f=>guruGptDeliveryKnownAnswerV2(f.answer));
    if(strategy.product?.confirmed_facts)strategy.product={...strategy.product,confirmed_facts:strategy.product.confirmed_facts.filter(f=>guruGptDeliveryKnownAnswerV2(f.answer))};
  }
  return strategy;
}

/* Отпечаток досье: основа Gate 0, факты, спрос и конкуренты. Тексты самой
   карточки в него не входят (их меняет «Принять»). Если после анализа
   отпечаток изменился, бриф и предложения построены на устаревших данных:
   они снимаются, нужен новый анализ. Так любое изменение в предыдущих
   гейтах автоматически доходит до карточки. */
function guruGptCardFingerprint(product, { withFacts = true } = {}) {
  if (product?.pageProfile && typeof guruGptLegalDossier === "function" && GATE1_LEGAL_EDITOR[product.pageProfile]) {
    const strategy = guruGptCardBlogStrategy();
    return guruAiHash({ company: strategy.company, project: strategy.project,
      ...(withFacts ? { facts: strategy.confirmed_facts } : {}), ...guruGptLegalDossier(product) });
  }
  if(product?.pageProfile){const strategy=guruGptCardBlogStrategy();const {confirmed_facts,...basis}=strategy;const {confirmed_facts:duplicateFacts,...productBasis}=basis.product||{};basis.product=productBasis;const card=findCard(product.cardId),row=card?.pageRows?.[0],delivery=product.pageProfile==='delivery_page';return guruAiHash({basis,semantics:row?guruPageSemanticsValuesV1(row):[],options:delivery?guruDeliveryContextV1():guruBlogHubOptionsV2(row),url:megaPlatformUrl('fixed',delivery?'delivery':'blog',state),publications:guruGptCardDossier(product).publications,...(withFacts?{confirmed_facts}:{})});}
  const strategy = guruGptCardStrategy(product);
  const dossier = guruGptCardDossier(product);
  const { gaps, confirmed_facts, ...productPart } = strategy.product || {};
  const facts = withFacts && typeof guruAiFacts === "function" ? guruAiFacts(product.id) : [];
  return typeof guruAiHash === "function"
    ? guruAiHash({ product: productPart, company: strategy.company, project: strategy.project, facts, dossier }) : "";
}

/* ---------- Результаты ИИ по карточке ----------
   project.aiGate1CardV1[productId]: этап, бриф, оценка полей, вопросы,
   предложения. Это только предложения: тексты меняются лишь по «Принять». */
function guruGptCardReview(productId, create = false) {
  const project = state?.project;
  if (!project) return null;
  if (!project.aiGate1CardV1 && create) project.aiGate1CardV1 = {};
  const store = project.aiGate1CardV1 || {};
  if (!store[productId] && create) store[productId] = { stage: "done", at: new Date().toISOString(), items: [], accepted: 0 };
  return store[productId] || null;
}

// Поля, которые ИИ пишет: без разделов, отмеченных «Не учитывать».
function guruGptCardTargets(article = guruGptCardArticle()) {
  return guruGptCardFields(article).filter((field) => !field.excluded);
}

function guruGptDeliveryKnownAnswerV2(value) {
  const text=String(value||'').trim();
  return Boolean(text)&&!/^(?:не знаю|неизвестно|пока не знаю|не определено|пока нет информации|нет данных)(?:[.!?,;\s]|$)/i.test(text);
}

function guruGptLegalSources(subject) {
  const sources = [];
  for (const profile of ["delivery_page", ...Object.keys(GATE1_LEGAL_EDITOR)]) {
    const document = guruGptCardSubject(profile);
    if (!document || document.cardId === subject.cardId) continue;
    const card = findCard(document.cardId), row = card?.pageRows?.[0];
    const saved = guruGptCardReview(document.id)?.items || [];
    const fields = v22TemplateForCard(card).sections.flatMap(section => {
      if (row.contextFields?.[section.key + "__mode"] === "not_needed") return [];
      if (profile === "cookie_banner" && section.key === "legal_cookie_banner_actions")
        return guruCookieBannerActiveFields(card, section);
      return section.fields.filter(field => field.kind !== "row");
    });
    for (const field of fields) {
      const value = String(row.contextFields?.[field.key] ?? "").trim();
      if (!value) continue;
      const id = "data-page-context-key:" + field.key;
      const accepted = saved.some(item => item.id === id && item.applied &&
        guruGptDraftTextV3(item.value).trim() === value);
      if (!accepted && guruGptDraftTextV3(row.guruGptFilledV1?.[id]).trim() === value) continue;
      sources.push({ source: (accepted ? "approved." : "saved_document.") + profile + "." + field.key,
        label: document.name + " · " + field.label, value: value.slice(0, 6000) });
    }
    if (String(row.body || "").trim()) sources.push({ source: "saved_document." + profile + ".body",
      label: document.name, value: String(row.body).trim().slice(0, 6000) });
  }
  return sources;
}

function guruGptLegalDossier(subject) {
  const kind = subject.pageProfile;
  const editor = GATE1_LEGAL_EDITOR[kind];
  const url = kind === "cookie_banner" ? cookieV130Home(state)
    : megaPlatformUrl("fixed", editor.urlKey || "home", state);
  const jurisdictions = g2LegalSelected().map(id => {
    const { label, laws } = g2LegalJurisdiction(id);
    return { id, label, laws };
  });
  const agreement = deriveLegalPages(state).rows.find(row => row.id === "user_agreement");
  const items = G2L_ITEMS.filter(entry => entry.page === kind ||
    kind === "cookie_banner" && entry.kind === "cookie" ||
    kind === "offer" && agreement?.placement === "offer" && entry.page === "user_agreement");
  const extra = kind === "cookie_banner" ? ["понятный текст уведомления", "ссылка на политику", "подписи доступных действий"]
    : ["ссылка на политику", "переход к реквизитам компании"];
  const requirements = items.flatMap(item => g2LegalRequirements(item).map(entry => ({
    document: item.name, jurisdiction: g2LegalJurisdiction(entry.jur).label, law: entry.law,
    required: entry.markers?.map(id => G2L_MARKERS[id]) || extra,
  })));
  if (!requirements.length) requirements.push({
    document: editor.label, jurisdiction: jurisdictions.map(entry => entry.label).join(", "),
    law: "Сверка содержания с данными и настройками проекта",
    required: items.length ? ["назначение документа", "к кому и к чему он относится", "порядок обращения"] : extra,
  });
  const delivery = guruDeliveryContextV1();
  const selectedSources = guruGptLegalSources(subject);
  const sources = [];
  const omitted = [...delivery.omitted];
  let remaining = 120000;
  const collect = source => {
    if (source.value.length > remaining) {
      omitted.push({ source: source.source, reason: "Источник не вошёл в объём черновика." });
      return;
    }
    remaining -= source.value.length;
    sources.push(source);
  };
  for (const question of deriveLegalPages(state).questions) {
    if (!question.filled) continue;
    collect({ source: "platform." + question.key, label: question.label,
      value: question.options.find(([value]) => value === question.value)[1] });
  }
  for (const source of selectedSources.filter(source => source.source.startsWith("approved."))) collect(source);
  for (const source of delivery.sources.filter(source => !/^gate-1\.card-(?:27|29):/.test(source.source))) collect(source);
  for (const source of selectedSources.filter(source => source.source.startsWith("saved_document."))) collect(source);
  const cookie = findCard(GATE1_LEGAL_AUDIT_CARDS.cookie_banner)?.cookieV130;
  if (kind === "cookie_banner" && cookie) {
    const card = findCard(subject.cardId);
    const plan = cookieV130Plan(card);
    const mode = guruCookieBannerDraftMode(card);
    const actions = COOKIE_V130_MODELS.find(([key]) => key === mode)?.[1];
    if (actions) sources.push({ source: "banner.actionModel", label: "Согласуемые действия баннера", value: actions });
    const zone = COOKIE_V130_ZONES.find(([key]) => key === plan.zone)?.[1];
    if (zone) sources.push({ source: "banner.zone", label: "Правовая зона", value: zone });
    const { integrations, tilda } = cookieV130Setup(card, state, url, plan.requiresConsent, plan.ruRule);
    if (tilda) sources.push({ source: "banner.platform", label: "Платформа", value: "Tilda" });
    if (integrations.length) sources.push({ source: "banner.integrations", label: "Интеграции из GURU и разметки, без подтверждения работы",
      value: integrations.join(", ") });
    const row = card.pageRows?.[0];
    for (const section of v22TemplateForCard(card).sections) {
      if (v22SectionMode(row, section) === "not_needed") continue;
      for (const [suffix, label] of [["result", "Комментарий к черновику"], ["proof", "Дополнительный источник"]]) {
        const value = String(row?.contextFields?.[section.key + "__" + suffix] || "").trim();
        if (value) sources.push({ source: "banner." + section.key + "." + suffix, label, value: value.slice(0, 1200) });
      }
    }
  }
  const documents = ["contacts", "company_details", "privacy", "data_consent", "offer", "returns", "delivery"]
    .map(key => ({ key, url: megaPlatformUrl("fixed", key, state) })).filter(document => document.url);
  if (kind === "cookie_banner") {
    documents.splice(0, documents.length, ...cookieV130Docs(state).map(doc => ({
      key: doc.name === "Политика cookie" ? "cookie_policy" : "privacy", url: doc.url,
    })));
  } else if (agreement?.url && agreement.placement !== "offer")
    documents.push({ key: "user_agreement", url: agreement.url });
  const row = findCard(subject.cardId)?.pageRows?.[0];
  const sectionModes = Object.entries(row?.contextFields || {}).filter(([key]) => key.endsWith("__mode"));
  const cookieActions = kind === "cookie_banner" && cookie ?
    COOKIE_V130_ACTIONS[guruCookieBannerDraftMode(findCard(subject.cardId))] || [] : null;
  const legacyText = String(row?.body || "").trim().slice(0, 6000);
  return { page: { id: subject.rowId, cardId: subject.cardId, kind, name: editor.label, url,
    ...(cookieActions ? { cookieActions } : {}) },
    jurisdictions, requirements, sectionModes, legacyText,
    fulfilment: { sources, documents, omitted } };
}

function guruGptCardPayloadBase(product, article) {
  if (GATE1_LEGAL_EDITOR[product?.pageProfile]) {
    const { page, fulfilment, requirements, jurisdictions, legacyText } = guruGptLegalDossier(product);
    const strategy = guruGptCardStrategyFull(product);
    if (page.kind === "cookie_banner") strategy.project = { ...strategy.project, website: page.url };
    return { mode: "product_card", profile: "legal_page", page,
      strategy, fulfilment, requirements, jurisdictions,
      context: legacyText ? [{ label: "Ранее сохранённый текст", value: legacyText }] : [] };
  }
  if(product?.pageProfile){const delivery=product.pageProfile==='delivery_page',dossier=guruGptCardDossier(product);return {mode:'product_card',profile:product.pageProfile,page:{id:product.rowId,cardId:product.cardId,name:product.name,url:megaPlatformUrl('fixed',delivery?'delivery':'blog',state)},strategy:guruGptCardStrategyFull(product),semantics:guruPageSemanticsValuesV1(findCard(product.cardId).pageRows[0]),publications:dossier.publications,fulfilment:delivery?{...dossier.fulfilment,page_fields:guruGptCardFields(article).filter(f=>!f.excluded).map(f=>({...guruGptCardTargetPayload(f),origin:guruGptCardRowRef(f)?.row.guruGptFilledV1?.[f.id]===f.value?'ai_accepted':'user'})),pending_questions:[...(guruGptCardReview(product.id)?.questions||[]),...(guruGptCardReview(product.id)?.deliveryPendingQuestions||[])],review_findings:Object.entries(guruGptCardReview(product.id)?.deliveryAuditsV2||{}).filter(([id,a])=>a.missing_facts?.length||a.contradictions?.length||a.questions?.length).map(([id,a])=>({id,missing_facts:a.missing_facts||[],contradictions:a.contradictions||[],questions:a.questions||[]}))}:dossier.fulfilment,context:guruGptCardContext(article,guruGptCardRegistry(article))};}
  const dossier = guruGptCardDossier(product);
  return {
    mode: "product_card",
    product: guruGptCardProduct(product),
    strategy: guruGptCardStrategyFull(product),
    siblings: guruGptCardSiblings(product),
    semantics: [...article.querySelectorAll("[data-page-semantic-input-v1]")].map((element) => element.value.trim()).filter(Boolean),
    context: guruGptCardContext(article, GURU_GPT_CARD_FIELDS),
    demand: dossier.demand,
    competitors: dossier.competitors,
  };
}

const guruGptCardTargetPayload = (field) => ({ id: field.id, label: field.label, block: field.block || "", hint: field.hint || "",
  limits: field.limits || null, current: field.current ?? field.value ?? "", previous: field.previous || "",
  needs_facts: Boolean(field.facts), issues: field.issues || [] });

// Ответ сервера по полю → предложение в списке.
function guruGptCardItemOf(field, answer, verdict) {
  return { id: field.id, label: field.label, block: field.block, current: field.value || "",
    kind: field.value?.trim() ? "improve" : "fill", value: answer.value, why: answer.why || "", fit: answer.strategy_fit || "",
    ...(field.profile==='delivery_page'?{audit:answer.quality?.audit||null}:{}), issues: verdict?.issues || [], scores: answer.quality?.scores || null, revised: Boolean(answer.quality?.revised) };
}

/* ---------- Панель ---------- */

function guruGptCardPanel() {
  let panel = document.getElementById("guruGptCard");
  if (!panel) {
    panel = document.createElement("section");
    panel.id = "guruGptCard";
    panel.className = "guru-gpt-card guru-ai-panel";
    panel.setAttribute("role", "dialog");
    panel.setAttribute("aria-label", 'ИИ · '+guruGptCardPageLabel(guruGptCardState?.profile));
    document.body.appendChild(panel);
  }
  return panel;
}

// Ход работы GPT: обновляется только блок индикатора, поля панели не трогаются.
guruGptOnProgress((progress) => {
  const s = guruGptCardState;
  if (s?.draftMode) {
    if (!guruGptCardCurrent(s) || !s.draftJob || progress?.job !== s.draftJob) return;
    s.draftProgress = progress;
    const steps = document.querySelector("#guruGptCard [data-gpt-draft-progress-steps]");
    if (steps) steps.innerHTML = guruGptCardDraftProgressSteps(progress);
    return;
  }
  const box = document.querySelector("#guruGptCard [data-gpt-progress]");
  if (box) box.innerHTML = guruGptProgressHtml(progress);
});

function guruGptCardDraftProgressSteps(progress) {
  return guruGptProgressBarHtml(progress) + guruGptProgressLines(progress).map(line => `<p>${escapeHtml(line)}</p>`).join("");
}

function guruGptCardDraftStarted(s, entry) {
  Object.assign(s, { draftCancel: entry.cancel, draftJob: entry.job, draftProgress: null });
  guruGptCardRender();
}

function guruGptCardDraftFinished(s) {
  Object.assign(s, { busy: "", draftCancel: null, draftJob: "", draftProgress: null });
}

// Порядок предложений = порядок полей в карточке (от «Героя» до SEO-сниппета).
function guruGptCardFieldOrder() {
  const article = guruGptCardArticle();
  const fields = guruGptCardFields();
  const located = fields.map((field) => ({ id: field.id, element: article && guruGptCardElement(article, field) }))
    .filter((entry) => entry.element);
  located.sort((a, b) => (a.element.compareDocumentPosition(b.element) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1));
  return new Map(located.map((entry, index) => [entry.id, index]));
}

function guruGptCardStatus(s, fields) {
  const review = guruGptCardReview(s.productId);
  // Данные предыдущих гейтов изменились после анализа — результаты устарели.
  const stale = Boolean(review?.fingerprint && review.stage !== "awaiting_facts" &&
    guruGptCardFingerprint(guruGptCardById(s.productId)) !== review.fingerprint);
  const order = guruGptCardFieldOrder();
  const items = review?.stage === "awaiting_facts" || stale ? []
    : [...(review?.items || [])].sort((a, b) => (order.get(a.id) ?? 999) - (order.get(b.id) ?? 999));
  let next;
  if (s.busy) next = "busy";
  else if (stale) next = "stale";
  else if (review?.stage === "awaiting_facts") next = "continue";
  else if (items.length) next = "accept";
  else if (review && ["analyzed", "applying"].includes(review.stage)) next = "apply";
  else next = "improve";
  const evaluations = review?.evaluations || [];
  return { review, items, next, stale, empty: fields.filter((field) => !field.value.trim()).length,
    analyzed: Boolean(evaluations.length), keep: evaluations.filter((item) => item.verdict === "keep").length,
    facts: typeof guruAiFacts === "function" ? guruAiFacts(s.profile!=='product'?'':s.productId).filter((fact) => fact).length : 0 };
}

function guruGptCardStatusHtml(s, status) {
  const { review, items, next } = status;
  const plural = typeof guruAiPlural === "function" ? guruAiPlural : (count, one) => `${count} ${one}`;
  const time = (at) => at ? new Date(at).toLocaleString("ru-RU", { day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit" }) : "";
  const headline = next === "busy" ? "ИИ работает…"
    : next === "continue" ? `Нужны факты: ${plural(review.questions.length, "вопрос", "вопроса", "вопросов")}. Ответьте, и ИИ продолжит`
      : next === "accept" ? `Ждут вашего решения: ${plural(items.length, "текст", "текста", "текстов")}`
        : next === "apply" ? "Анализ готов. Осталось подготовить тексты"
          : next === "stale" ? "Данные Gate 0 или Gate 1 изменились после анализа: прежние тексты сняты, проверьте снова"
          : s.profile==='delivery_page'&&status.analyzed&&(review.rejected?.length||status.empty||review.deliveryPendingQuestions?.length)?'Страница ещё не завершена: остаются неподготовленные условия (см. ниже)'
          : status.analyzed && review.rejected?.length
            ? `✓ Решения приняты. Без текста: ${plural(review.rejected.length, "поле", "поля", "полей")}, нужна основа Gate 0 или факты (см. «Подробнее»)`
            : status.analyzed ? (s.profile==='delivery_page'?'Предложения обработаны. Проверьте полноту и самопроверку страницы ниже':'✓ Готово: карточка проверена, все решения приняты') : "Ещё не проверялась";
  const lines = [
    status.analyzed ? `✓ Проверено полей: ${status.review.evaluated || 0}, точных ${status.keep}, пустых ${status.review.empty || 0}${review.at ? ` · ${time(review.at)}` : ""}`
      : `○ Полей карточки: ${s.fieldsCount}, пустых ${status.empty}`,
    next === "continue" ? `? Известно фактов: ${status.facts}, нужны ответы: ${review.questions.length}` : `✓ Известно фактов о продукте: ${status.facts}`,
    `${items.length ? `✎ Ждут решения: ${items.length}` : "✓ Нерешённых текстов нет"}${review?.accepted ? ` · принято и сохранено: ${review.accepted}` : ""}`,
  ];
  return `<section class="guru-ai-status" data-gpt-card-status data-next="${next}">
    <p class="guru-ai-headline" role="status">${guruGptCardEscape(headline)}</p>
    <ul class="guru-ai-checklist">${lines.map((line, index) => `<li>${guruGptCardEscape(line)}${index === 2 && s.undo ? ` <button type="button" class="guru-ai-link" data-gpt-card-undo ${s.busy ? "disabled" : ""}>Отменить принятые</button>` : ""}</li>`).join("")}
      ${s.gaps?.length ? `<li>${guruGptCardEscape(`○ Основа Gate 0 не готова: ${s.gaps.join(" · ")}`)}</li>` : ""}
      ${review?.conflicts?.length && !status.stale ? `<li>${guruGptCardEscape(`⚠ Противоречия в основе: ${review.conflicts.length}. Тексты написаны по более поздней формулировке; исправьте источник в Gate 0 (см. «Подробнее»)`)}</li>` : ""}</ul>
  </section>`;
}

function guruGptCardQuestionsHtml(s, status, fieldsById) {
  const questions = status.review.questions || [];
  return `<section class="guru-ai-section" data-gpt-card-pending>
    <p class="guru-gpt-card-note">ИИ изучил данные и остановился: без этих фактов тексты не будут достоверными. Работа продолжится с того же места. Пустой ответ означает «неизвестно»: ИИ не будет это придумывать.</p>
    ${questions.map((question, index) => `<label class="guru-gpt-card-instruction">
      <span>${guruGptCardEscape(question.question)}</span>
      ${question.field_ids?.length ? `<small>Нужно для: ${guruGptCardEscape(question.field_ids.map((id) => fieldsById.get(id)?.label).filter(Boolean).join(", "))}</small>` : ""}
      <textarea data-gpt-card-answer="${index}" rows="2" placeholder="Ответ или оставьте пустым">${guruGptCardEscape(s.answers?.[index] ?? "")}</textarea>
    </label>`).join("")}
    <div class="guru-gpt-card-actions">
      <button type="button" class="primary-btn" data-gpt-card-continue ${s.busy ? "disabled" : ""}>Продолжить</button>
      <button type="button" class="guru-ai-link" data-gpt-card-cancel ${s.busy ? "disabled" : ""}>Отменить</button>
    </div>
  </section>`;
}

function guruGptCardPrimaryHtml(s, status) {
  const { next, items } = status;
  if (next === "busy" || next === "continue") return "";
  const label = next === "accept" ? `Принять все (${items.length})`
    : next === "apply" ? "Подготовить тексты" : next === "stale" ? "Проверить снова по актуальным данным"
      : status.analyzed ? "Проверить снова" : s.profile!=='product'?"Проверить и улучшить страницу":"Проверить и улучшить карточку";
  const hint = next === "accept" ? (s.profile!=='product'?"Тексты запишутся в поля страницы. Можно отменить.":"Тексты запишутся в поля карточки. Можно отменить.")
    : next === "stale" ? "ИИ заново соберёт досье по последним утверждённым данным и составит новый бриф."
    : next === "apply" ? "Тексты по готовому брифу и фактам, без повторного анализа."
      : s.profile!=='product'?"ИИ изучит данные компании и страницы. Недостающие условия уточнит; предложения изменят поля только после принятия.":"ИИ соберёт досье продукта (основа Gate 0, факты, спрос, конкуренты), оценит каждое поле, при нехватке фактов задаст вопросы и предложит тексты. Ничего не заменится без вашего решения.";
  return `<section class="guru-ai-section guru-ai-primary">
    <button type="button" class="primary-btn" data-gpt-card-primary="${next}" ${s.busy ? "disabled" : ""}>${guruGptCardEscape(label)}</button>
    <small>${guruGptCardEscape(hint)}</small>
    ${next === "accept" ? "" : `<label class="guru-gpt-card-instruction"><span>Пожелание к текстам (необязательно)</span>
      <textarea data-gpt-card-instruction rows="1" placeholder="Например: короче, теплее, сильнее про подарок близкому">${guruGptCardEscape(s.instruction)}</textarea></label>`}
  </section>`;
}

function guruGptCardProposalsHtml(s, status, fieldsById) {
  return `<section class="guru-ai-section" data-gpt-card-proposals>
    <ol class="guru-ai-proposals">${status.items.map((item) => {
      const field = fieldsById.get(item.id);
      const stale = field && guruV185Text(field.value) !== guruV185Text(item.current);
      return `<li class="guru-ai-proposal-item" data-gpt-card-item="${guruGptCardEscape(item.id)}">
        <div class="guru-ai-proposal-head"><b>${guruGptCardEscape(`${item.kind === "fill" ? "Заполнить" : "Улучшить"}: ${item.label}`)}</b>${item.issues?.length && item.kind !== "fill" ? `<small>${guruGptCardEscape(item.issues.join(" "))}</small>` : ""}</div>
        ${guruV185Text(item.current) ? `<small class="guru-ai-before">Было: ${guruGptCardEscape(item.current)}</small>` : ""}
        <textarea data-gpt-card-edit="${guruGptCardEscape(item.id)}" rows="2" aria-label="Предлагаемый текст: ${guruGptCardEscape(item.label)}">${guruGptCardEscape(s.edits?.[item.id] ?? item.value)}</textarea>
        ${item.why ? `<small>${guruGptCardEscape(item.why)}</small>` : ""}
        ${stale ? "<small><b>Поле уже изменено после анализа: текст устарел.</b></small>" : !field ? "<small>Поле не на экране: откройте карточку товара.</small>" : ""}
        <div class="guru-gpt-card-actions">
          ${stale || !field ? "" : `<button type="button" class="btn secondary" data-gpt-card-accept="${guruGptCardEscape(item.id)}" ${s.busy ? "disabled" : ""}>Принять</button>`}
          <button type="button" class="guru-ai-link" data-gpt-card-reject="${guruGptCardEscape(item.id)}" ${s.busy ? "disabled" : ""}>${stale ? "Убрать" : "Отклонить"}</button>
          ${stale || !field ? "" : `<button type="button" class="guru-ai-link" data-gpt-card-variant="${guruGptCardEscape(item.id)}" ${s.busy ? "disabled" : ""}>Другой вариант</button>`}
          ${field ? `<button type="button" class="guru-ai-link" data-gpt-card-show="${guruGptCardEscape(item.id)}">Показать поле</button>` : ""}
        </div>
      </li>`;
    }).join("")}</ol>
  </section>`;
}

function guruGptCardDetailsHtml(s, status) {
  const review = status.review;
  if (!review?.brief && !review?.evaluations?.length && !review?.rejected?.length && !review?.conflicts?.length) return "";
  const brief = review.brief || {};
  const list = (items) => (items || []).filter(Boolean).map((item) => `<p>· ${guruGptCardEscape(item)}</p>`).join("");
  const verdictLabel = { keep: "✓ точный текст", improve: "✎ есть недостатки" };
  const fieldsById = new Map(guruGptCardFields().map((field) => [field.id, field]));
  return `<details class="guru-ai-details" data-gpt-card-details ${s.detailsOpen ? "open" : ""}>
    <summary>Подробнее: бриф ${s.profile!=='product'?'страницы':'карточки'}, оценка полей</summary>
    ${review.brief ? `<div class="guru-ai-summary"><b>Бриф ${s.profile!=='product'?'страницы':'карточки'}</b>
      ${brief.big_idea ? `<p><span>Главная идея:</span> ${guruGptCardEscape(brief.big_idea)}</p>` : ""}
      ${brief.key_message ? `<p><span>Ключевое сообщение:</span> ${guruGptCardEscape(brief.key_message)}</p>` : ""}
      ${brief.tone ? `<p><span>Тон:</span> ${guruGptCardEscape(brief.tone)}</p>` : ""}
      ${brief.social_meaning ? `<p><span>Социальный смысл:</span> ${guruGptCardEscape(brief.social_meaning)}</p>` : ""}
      ${brief.proof_points?.length ? `<p><span>Доказательства:</span></p>${list(brief.proof_points)}` : ""}
      ${brief.objections?.length ? `<p><span>Возражения:</span></p>${list(brief.objections)}` : ""}
      ${brief.search_words?.length ? `<p><span>Как ищут:</span> ${guruGptCardEscape(brief.search_words.join(", "))}</p>` : ""}
    </div>` : ""}
    ${review.conflicts?.length ? `<div class="guru-ai-summary"><b>Противоречия в основе (${review.conflicts.length})</b>${review.conflicts.map((item) =>
      `<p>${guruGptCardEscape(item.text)}<br><small>${guruGptCardEscape(`Где: ${item.sources.join(", ")}. Актуально: ${item.actual}`)}</small></p>`).join("")}</div>` : ""}
    ${review.evaluations?.length ? `<div class="guru-ai-summary"><b>Оценка полей</b>${review.evaluations.filter((item) => fieldsById.get(item.id)?.value.trim()).map((item) =>
      `<p><b>${guruGptCardEscape(verdictLabel[item.verdict] || item.verdict)}</b> · ${guruGptCardEscape(fieldsById.get(item.id)?.label || item.id)}${item.verdict === "improve" && item.issues?.length ? `<br><small>${guruGptCardEscape(item.issues.join(" "))}</small>` : ""}</p>`).join("")}</div>` : ""}
    ${review.rejected?.length ? `<div class="guru-ai-summary"><b>Поля без текста и почему (${review.rejected.length})</b>${review.rejected.map((item) =>
      `<p>${guruGptCardEscape(item.label)}<br><small>${guruGptCardEscape(item.reason)}</small></p>`).join("")}</div>` : ""}
    ${s.profile==='delivery_page'&&review.deliveryAuditsV2?'<div class="guru-ai-summary"><b>Самопроверка содержания</b>'+Object.entries(review.deliveryAuditsV2).map(([id,a])=>'<p>'+guruGptCardEscape(fieldsById.get(id)?.label||id)+': '+(a.passed?'пройдена':'нужна доработка')+'<br><small>'+guruGptCardEscape((a.issues||[]).join('; '))+'</small></p>').join('')+'</div>':''}
  </details>`;
}

function guruGptDeliveryCompletenessV2(s,fields){
 const review=guruGptCardReview(s.productId),audits=review?.deliveryAuditsV2||{},items=review?.items||[];
 const missing=fields.filter(f=>!f.value.trim()&&!items.some(i=>i.id===f.id&&i.audit?.passed));
 const fresh=review?.fingerprint===guruGptCardFingerprint(guruGptCardSubject());
 const checked=fresh?fields.filter(f=>{const item=items.find(i=>i.id===f.id),audit=audits[f.id];return audit?.passed&&audit.checked_text===(item?.value||f.value)}).length:0;
 const outstanding=(review?.questions?.length||0)+(review?.deliveryPendingQuestions?.length||0);
 const text=!fresh?'Исходные данные изменились или ещё не проверены. Проверьте всю страницу снова.':!fields.length?'Нет применимых полей для проверки.':outstanding?'Нужны уточнения: '+outstanding:missing.length?'Страница неполная. Не подготовлены: '+missing.map(f=>f.label).join('; '):checked===fields.length?'Полнота и самопроверка пройдены для всех полей. Запись — после принятия предложений.':'Тексты заполнены не полностью проверенными предложениями; требуется проверка всей страницы.';
 return '<section class="guru-ai-status" data-delivery-completeness-v2><p role="status">'+guruGptCardEscape(text)+'</p><small>Самопроверка содержания: '+checked+' из '+fields.length+'. '+(review?.deliveryPendingQuestions?.length?'После ответа появится следующее необходимое уточнение.':'')+'</small></section>';
}

function guruGptCardRender() {
  const s = guruGptCardState;
  if(s?.draftMode)return guruGptDraftRenderV3();
  if (!s) return;
  const product = guruGptCardSubject();
  if (!product || !guruGptCardCurrent(s)) { document.getElementById("guruGptCard")?.remove(); return; }
  const panel = guruGptCardPanel();
  panel.setAttribute("aria-label",'ИИ · '+guruGptCardPageLabel(s.profile));
  const fields = guruGptCardTargets();
  s.fieldsCount = fields.length;
  const fieldsById = new Map(fields.map((field) => [field.id, field]));
  const status = guruGptCardStatus(s, fields);
  const scroll = panel.scrollTop;
  panel.innerHTML = `
    <header class="guru-gpt-card-head">
      <div><strong>ИИ · ${guruGptCardPageLabel(s.profile)}</strong><span>${guruGptCardEscape(s.product.name)}${s.product.category ? ` · ${guruGptCardEscape(s.product.category)}` : ""}</span></div>
      <button type="button" class="btn secondary" data-gpt-card-close>Закрыть</button>
    </header>
    ${guruGptCardStatusHtml(s, status)}
    ${s.profile==='delivery_page'?guruGptDeliveryCompletenessV2(s,fields):''}
    ${s.profile==='delivery_page'?'<p class="guru-gpt-card-note">ИИ готовит проект условий. Коммерческие сведения требуют подтверждения продавца; юридическая проверка и публикация автоматически не выполняются. Основания доступны в подробностях страницы.</p>':''}
    ${s.busy ? `<div class="guru-gpt-progress-box" data-gpt-progress>${s.saving ? `<p>${guruGptCardEscape(s.busy)}</p>` : guruGptProgressHtml(guruGptProgressNow)}</div>` : ""}
    ${s.error ? `<p class="guru-gpt-card-status is-error" role="alert">Ошибка: ${guruGptCardEscape(s.error)}</p>` : ""}
    ${s.message && !s.busy ? `<p class="guru-gpt-card-note">${guruGptCardEscape(s.message)}</p>` : ""}
    ${status.next === "continue" ? guruGptCardQuestionsHtml(s, status, fieldsById) : ""}
    ${guruGptCardPrimaryHtml(s, status)}
    ${status.items.length ? guruGptCardProposalsHtml(s, status, fieldsById) : ""}
    ${guruGptCardDetailsHtml(s, status)}`;
  panel.scrollTop = scroll;
}

/* Draft is a proposal projection over the same WYSIWYG controls. Row data
   remains authoritative until the existing write/undo path is invoked. */
function guruGptDraftFieldValueV3(field,element){
 if(!element?.dataset.gptDraftV3)return element?.value||'';
 const store=guruGptCardStore(field),key=guruGptCardKey(field);
 return store&&Object.prototype.hasOwnProperty.call(store,key)?String(store[key]??''):element._guruDraftOriginalV3?.hadKey?'':element._guruDraftOriginalV3?.value||'';
}
function guruGptDraftRestoreV3(){
 const s=guruGptCardState;
 const current = guruGptCardCurrent(s) ? guruGptCardArticle(s.profile) : null;
 const fields = current ? guruGptCardRegistry(current) : [];
 const cached = guruGateViewCache.get("gate-1");
 const nodes = [...document.querySelectorAll('[data-gpt-draft-v3]')];
 if (cached?.projectId === s?.projectId && cached?.fragment) {
   nodes.push(...cached.fragment.querySelectorAll('[data-gpt-draft-v3]'));
 }
 for(const element of nodes){
  const field = current?.contains(element) ? fields.find(f => element.getAttribute(f.attr) === f.key) : null;
  element.value=field?guruGptDraftFieldValueV3({...field,profile:s.profile},element):element._guruDraftOriginalV3?.value||'';
  element.placeholder=element._guruDraftOriginalV3?.placeholder||'';delete element.dataset.gptDraftV3;delete element._guruDraftOriginalV3;
  element.closest('label')?.querySelector('[data-gpt-draft-badge-v3]')?.remove();
 }
}
function guruGptDraftPaintV3(){
 const s=guruGptCardState;if(!guruGptCardCurrent(s))return;
 const review=guruGptCardReview(s.productId);if(!review?.draftV3||review.previewVisible===false||s.applyingDraft||review.draftFingerprint!==guruGptCardFingerprint(guruGptCardSubject()))return;
 const fields=new Map(guruGptCardTargets().map(f=>[f.id,f]));
 for(const item of review.items||[]){
  if(item.applied||item.dismissed||!guruGptDraftDependenciesCurrent(item,fields))continue;const field=fields.get(item.id),element=field&&guruGptCardElement(guruGptCardArticle(),field);if(!element||guruGptDraftTextV3(field.value)!==guruGptDraftTextV3(item.current)||(!item.needs_confirmation&&guruGptDraftTextV3(item.value)===guruGptDraftTextV3(field.value)))continue;
  if(!element.dataset.gptDraftV3){const store=guruGptCardStore(field);element._guruDraftOriginalV3={value:element.value,placeholder:element.placeholder,hadKey:Boolean(store&&Object.prototype.hasOwnProperty.call(store,guruGptCardKey(field)))};element.dataset.gptDraftV3=item.id;}
  if(document.activeElement!==element)element.value=item.value||field.value;
  if(!element.value)element.placeholder='Требует подтверждения';
  const label=element.closest('label');if(label){let badge=label.querySelector('[data-gpt-draft-badge-v3]');if(!badge){badge=document.createElement('div');badge.dataset.gptDraftBadgeV3='';label.append(badge)}const html=guruGptDraftBadgeHtmlV3(item);if(badge.innerHTML!==html)badge.innerHTML=html;}
  for(let parent=element.parentElement;parent&&parent!==guruGptCardArticle();parent=parent.parentElement)if(parent.matches('details'))parent.open=true;
  if(element.tagName==='TEXTAREA'){element.style.height='auto';element.style.height=element.scrollHeight+'px';}
 }
}
// Под полем: основание предложения ИИ и два действия; при нехватке факта — что именно не найдено.
function guruGptDraftBadgeHtmlV3(item){
 const id=guruGptCardEscape(item.id),keep='<button type="button" class="btn secondary" data-gpt-draft-keep-v3="'+id+'">Оставить предложенное</button>',own='<button type="button" class="btn secondary" data-gpt-draft-own-v3="'+id+'">Свой вариант</button>';
 if(item.manuallyEdited)return '<span>Ваш вариант · сохраните кнопкой «Применить»</span>';
 if(!item.value)return '<span>Нет в данных GURU: '+guruGptCardEscape((item.missing||[]).join('; ')||'нужен факт компании')+'</span>'+own;
 if(item.proposal)return '<span>Предложение ИИ · не действует до подтверждения. Основание: '+guruGptCardEscape(item.basis||'')+'</span>'+keep+own;
 if(item.needs_confirmation)return '<span>Требует подтверждения'+((item.missing||[]).length?': '+guruGptCardEscape(item.missing.join('; ')):'')+'</span>'+keep+own;
 return '<span>Черновик</span>';
}
function guruGptDraftTextV3(value) {
  return String(value ?? "").replace(/\r\n?/g, "\n");
}

function guruGptDraftDependenciesCurrent(item, fields) {
  return Object.entries(item.dependencyInputs || {}).every(([id, value]) =>
    fields.has(id) && guruGptDraftTextV3(fields.get(id).value) === guruGptDraftTextV3(value));
}

function guruGptDraftBatchPlan(items) {
  const planned = new Map(items.map(item => [item.id, guruGptDraftTextV3(item.value)]));
  const applicable = items.filter(item => Object.entries(item.dependencyInputs || {}).every(([id, value]) =>
    !planned.has(id) || planned.get(id) === guruGptDraftTextV3(value)));
  return { applicable, withheld: items.length - applicable.length };
}

function guruGptDraftStatsV3(s) {
  const review = guruGptCardReview(s.productId);
  const fields = new Map(guruGptCardTargets(guruGptCardArticle(s.profile)).map(field => [field.id, field]));
  const fresh = review?.draftFingerprint === guruGptCardFingerprint(guruGptCardSubject(s.profile));
  const items = (review?.items || []).filter(item => fields.has(item.id) && !item.dismissed);
  const pending = items.filter(item => !item.applied);
  const matches = item => guruGptDraftTextV3(fields.get(item.id).value) === guruGptDraftTextV3(item.value);
  const current = item => guruGptDraftTextV3(fields.get(item.id).value) === guruGptDraftTextV3(item.current) &&
    guruGptDraftDependenciesCurrent(item, fields);
  const conflicts = pending.filter(item => !guruGptDraftDependenciesCurrent(item, fields) || !matches(item) && !current(item));
  const ready = fresh ? pending.filter(item => item.value && (!item.needs_confirmation || item.manuallyEdited) &&
    current(item) && !matches(item)) : [];
  const legal = Boolean(s.profile && GATE1_LEGAL_EDITOR[s.profile]);
  const approvable = fresh && legal ? pending.filter(item => item.value && current(item) &&
    (!item.needs_confirmation || item.proposal || item.manuallyEdited)) : [];
  return { review, fields, items, fresh, ready, conflicts, legal, approvable,
    generated: items.filter(item => item.value).length,
    confirmation: pending.filter(item => item.needs_confirmation).length,
    proposals: pending.filter(item => item.proposal && item.value).length,
  };
}

function guruGptDraftActionHtmlV3(t) {
  if (t.approvable.some(item => item.proposal && !item.manuallyEdited))
    return `<button type="button" class="primary-btn" data-gpt-draft-accept-all>Принять все предложения</button>`;
  if (t.ready.length) return `<button type="button" class="primary-btn" data-gpt-draft-apply-v3>Применить (${t.ready.length})</button>`;
  const note = !t.fields.size ? "Откройте карточку, чтобы увидеть поля черновика."
    : !t.fresh ? "Исходные сведения изменились. Обновите черновик."
    : t.conflicts.length ? "Поля изменились после генерации. Обновите черновик, чтобы учесть правки."
    : t.legal && t.confirmation ? "Для оставшихся полей нужны сведения из источников. Доступен «Свой вариант»."
    : t.confirmation ? "Подтвердите предложения или уточните сведения в черновике."
    : t.generated ? (t.fields.values().next().value?.profile === "footer"
      ? "Черновик обработан. Сохранённый текст доступен в окне ИИ."
      : "Черновик обработан. В карточке показаны сохранённые тексты.") : "В черновике пока нет текстов для применения.";
  return `<span data-gpt-draft-apply-state>${note}</span>`;
}
// «Свой вариант»: поле возвращается к сохранённому значению и обычному редактору GURU; решение запоминается.
function guruGptRevealComponentField(element) {
  const editor = element?.closest('[data-legal-page-model="cookie_banner"], [data-legal-page-model="footer"]');
  if (!editor) return;
  for (let details = element.closest("details"); details && (editor.contains(details) || details.contains(editor));
       details = details.parentElement?.closest("details")) details.open = true;
}

function guruGptDraftOwnV3(id){
 const s=guruGptCardState,r=guruGptCardReview(s.productId),item=r?.items?.find(i=>i.id===id);if(!item)return;
 if (s.profile === "footer") {
   const editor = document.querySelector("#guruGptCard [data-gpt-footer-draft-editor]");
   if (editor) {
     editor.open = true;
     editor.querySelector("textarea").focus();
   }
   return;
 }
 const field=guruGptCardTargets().find(f=>f.id===id),element=field&&guruGptCardElement(guruGptCardArticle(),field);
 if(element?.dataset.gptDraftV3){element.value=guruGptDraftFieldValueV3({...field,profile:s.profile},element);element.placeholder=element._guruDraftOriginalV3?.placeholder||'';delete element.dataset.gptDraftV3;delete element._guruDraftOriginalV3;element.closest('label')?.querySelector('[data-gpt-draft-badge-v3]')?.remove();}
 Object.assign(item,{dismissed:true,ownVariant:true});flashSaving();
 if (GATE1_LEGAL_EDITOR[s.profile]) {
   const panel = document.getElementById("guruGptCard");
   if (panel) panel.hidden = true;
 }
 s.message='Впишите свой вариант в поле «'+item.label+'»: он сохраняется как обычная правка.';
 if(element){guruGptRevealComponentField(element);element.focus();element.select?.();}guruGptDraftBarV3();
}
function guruGptDraftBarV3(t, s = guruGptCardState) {
  if (!s || s.workspace !== state || s.projectId !== activeProjectId || activeGateId !== "gate-1" ||
      guruGptCardSubject(s.profile)?.id !== s.productId) return;
  const bar = guruGptCardArticle(s.profile)?.querySelector(".guru-gpt-card-bar");
  if (!bar) return;
  let actions = bar.querySelector("[data-gpt-draft-actions-v3]");
  if (!actions) {
    actions = document.createElement("div");
    actions.dataset.gptDraftActionsV3 = "";
    bar.append(actions);
  }
  const stats = t || guruGptDraftStatsV3(s);
  const undo = s.undo?.length ? '<button type="button" class="btn secondary" data-gpt-draft-undo-v3>Отменить применение</button>' : "";
  const message = s.applyingDraft ? "Сохранение…" : "Генерация…";
  const html = s.busy ? `<span role="status">${message}</span>` +
    (s.draftCancel ? '<button type="button" class="btn secondary" data-gpt-draft-cancel-v3>Отменить</button>' : "") : stats.review?.draftV3
    ? `<span role="status">Сгенерировано ${stats.generated} из ${stats.fields.size} · Требуют подтверждения ${stats.confirmation}${stats.proposals ? " · Предложений ИИ " + stats.proposals : ""}</span>
      ${guruGptDraftActionHtmlV3(stats)}<button type="button" class="btn secondary" data-gpt-draft-details-v3>Уточнения и детали</button>${undo}
      ${s.applyNotice ? `<span class="guru-gpt-apply-notice" role="${s.applyProblem ? "alert" : "status"}">${escapeHtml(s.applyNotice)}</span>` : ""}`
    : "";
  if (actions.innerHTML !== html) actions.innerHTML = html;
}
function guruGptFooterDraftEditor() {
  const [field] = guruGptCardFields();
  const row = field && guruGptFooterRowRef(field)?.row;
  if (!row) return "";
  const ctx = row.contextFields || {};
  const notes = [["Ранее сохранённый текст", row.body], ["Источник", ctx[field.section + "__proof"]],
    ["Заметка", ctx[field.section + "__result"]]].filter(([, text]) => text);
  return `<details data-gpt-footer-draft-editor>
    <summary>Текст футера</summary>
    <form data-gpt-footer-draft-form>
      <label>Сохранённый текст<textarea name="text" rows="3">${escapeHtml(field.value)}</textarea></label>
      <small role="status">Изменения сохраняются автоматически.</small>
    </form>
    ${field.excluded ? '<button type="button" class="btn secondary" data-gpt-footer-include>Учитывать текст при генерации</button>' : ""}
    ${notes.map(([label, text]) => `<details><summary>${label}</summary><p>${escapeHtml(text)}</p></details>`).join("")}
  </details>`;
}

function guruGptLegalDraftSummary(t, s) {
  const pending = t.fresh ? t.items.filter(item => !item.applied && !t.conflicts.includes(item)) : [];
  const rows = (items, title, format) => items.length
    ? `<details><summary>${title} (${items.length})</summary>${items.map(format).join("")}</details>` : "";
  const entry = (item, controls) => `<details><summary>${escapeHtml(item.label)}</summary>
    <p>${escapeHtml(item.value || (item.missing || []).join(" · "))}</p>${controls}</details>`;
  const proposals = pending.filter(item => item.proposal && item.value);
  const grounded = pending.filter(item => !item.proposal && item.value && !item.needs_confirmation);
  const unresolved = pending.filter(item => !item.value || item.needs_confirmation && !item.proposal && !item.manuallyEdited);
  const links = (entries, title, label) => rows(entries, title, source => {
    if (!String(source.url).startsWith("https://")) return "";
    return `<p><a target="_blank" rel="noopener noreferrer" href="${escapeAttr(source.url)}">${escapeHtml(label(source))}</a></p>`;
  });
  const own = item => `<button type="button" class="btn secondary" data-gpt-draft-own-v3="${escapeAttr(item.id)}">Свой вариант</button>`;
  const groundedActions = item => s.profile === "footer" ? own(item) : "";
  return rows(proposals, "Предложения ИИ", item => entry(item, guruGptDraftBadgeHtmlV3(item))) +
    rows(grounded.filter(item => !item.legal_citations?.length), "Черновик по данным GURU и документам", item => entry(item, groundedActions(item))) +
    rows(grounded.filter(item => item.legal_citations?.length), "Тексты с правовыми ссылками", item => entry(item, groundedActions(item))) +
    rows(unresolved, "Сведения для заполнения", item => entry(item, own(item))) +
    rows(guruGptLegalDossier(guruGptCardSubject()).requirements, "Юридические требования", requirement =>
      `<p>${escapeHtml(requirement.jurisdiction ? requirement.jurisdiction + " · " : "")}${escapeHtml(requirement.law)}</p>`) +
    links(t.review?.legalReferences || [], "Правовые источники", ref => ref.name) +
    links(t.review?.publications || [], "Страницы компании", source =>
      source.available ? source.url : source.url + " · текст недоступен");
}

function guruGptDraftRenderV3(){
 const s=guruGptCardState;if(!guruGptCardCurrent(s))return;const panel=guruGptCardPanel(),t=guruGptDraftStatsV3(s),r=t.review;
 const legalProfile=Boolean(GATE1_LEGAL_EDITOR[s.profile]);
 const legalCurrent=!legalProfile||(Boolean(r?.legalAuditStamp)&&r.legalAuditStamp===guruAiHash(guruGptLegalReviewInput()));
 if(!t.fresh)guruGptDraftRestoreV3();panel.hidden=false;
 panel.innerHTML='<header class="guru-gpt-card-head"><strong>ИИ · '+guruGptCardEscape(guruGptCardPageLabel(s.profile))+'</strong><button type="button" class="btn secondary" data-gpt-card-close>Закрыть</button></header>'+
 (s.applyingDraft?'<p role="status">Сохранение…</p>':s.busy?'<div class="guru-gpt-progress-box"><div data-gpt-draft-progress-steps>'+guruGptCardDraftProgressSteps(s.draftProgress)+'</div>'+
   (s.draftJob?'<div><button type="button" class="btn secondary" data-gpt-request-cancel="'+escapeAttr(s.draftJob)+'">Отменить генерацию</button></div>':'')+'</div>':'<p role="status">Сгенерировано '+t.generated+' из '+t.fields.size+' полей. Требуют подтверждения: '+t.confirmation+(t.proposals?', из них предложений ИИ: '+t.proposals:'')+'.</p>')+
 (s.error?'<p role="alert">'+guruGptCardEscape(s.error)+'</p>':'')+(s.message?'<p>'+guruGptCardEscape(s.message)+'</p>':'')+
 (!s.busy&&s.profile==="footer"?guruGptFooterDraftEditor():"")+
 (!s.busy&&r?.draftV3?(t.ready.length&&s.profile!=="footer"?'<p>Предложения показаны в модели страницы.</p>':'')+guruGptDraftActionHtmlV3(t)+
 (s.undo?.length?'<button type="button" class="btn secondary" data-gpt-draft-undo-v3>Отменить применение</button>':'')+
 (legalProfile?guruGptLegalDraftSummary(t, s):'')+
 (!legalProfile&&(r.questions||[]).length?'<details open data-gpt-draft-questions-v3><summary>Нужны сведения ('+r.questions.length+')</summary>'+(r.questions||[]).map((q,i)=>'<label>'+guruGptCardEscape(q.question)+'<textarea data-gpt-card-answer="'+i+'" rows="2">'+guruGptCardEscape(s.answers?.[i]||'')+'</textarea></label>').join('')+'<button type="button" class="btn secondary" data-gpt-draft-answers-v3>Учесть ответы</button></details>':'')+
 '<details><summary>Проверки, источники и настройки</summary><p>Юридическое подтверждение: '+(legalCurrent&&r.legalConfirmed?'пройдено':r.legalAuditStamp&&!legalCurrent?'нужна повторная сверка':'не выполнено')+'.</p>'+t.items.filter(i=>i.needs_confirmation&&!i.applied).map(i=>'<p>'+guruGptCardEscape(i.label)+': '+guruGptCardEscape(i.proposal&&i.value?'предложение ИИ — '+(i.basis||''):(i.missing||[]).join('; '))+'</p>').join('')+(r.legalResults||[]).filter(f=>!f.quality?.passed).map(f=>'<p>'+guruGptCardEscape(f.id)+': '+guruGptCardEscape((f.quality?.audit?.issues||f.quality?.issues||[]).join('; '))+'</p>').join('')+'<details><summary>Источники черновика</summary>'+t.items.map(i=>'<p>'+guruGptCardEscape(i.label)+': '+guruGptCardEscape((i.source_ids||[]).join(', '))+'</p>').join('')+'</details>'+'<label>Пожелание<textarea data-gpt-card-instruction>'+guruGptCardEscape(s.instruction||'')+'</textarea></label><button type="button" class="btn secondary" data-gpt-draft-refresh-v3>Обновить черновик</button>'+(s.profile==='delivery_page'||legalProfile?'<button type="button" class="btn secondary" data-gpt-draft-legal-v3>Юридическая проверка</button>':'')+'<p>Данные до применения остаются в исходных полях.</p></details>':'');
 guruGptDraftBarV3(t);guruGptDraftPaintV3();
}
function guruGptDraftOrigin(field, review) {
  const accepted = review?.items?.some(item => item.id === field.id && item.applied &&
    guruGptDraftTextV3(item.value) === guruGptDraftTextV3(field.value));
  if (accepted && GATE1_LEGAL_EDITOR[field.profile]) return "approved";
  return guruGptCardRowRef(field)?.row.guruGptFilledV1?.[field.id] === field.value ? "ai_accepted" : "user";
}

function guruGptDraftPayloadV3(subject,fields=guruGptCardTargets()){
 const payload = guruGptCardPayloadBase(subject, guruGptCardArticle());
 const review = guruGptCardReview(subject.id);
 payload.fulfilment = { ...payload.fulfilment, page_fields: fields.map(field => ({
   ...guruGptCardTargetPayload(field), origin: guruGptDraftOrigin(field, review),
 })) };
 return payload;
}
function guruGptDraftSourceHashesV3(payload){
 const map=new Map((payload.fulfilment?.sources||[]).map(f=>[f.source,String(f.value||'')]));
 for(const key of ['company','project','product'])map.set('strategy.'+key,JSON.stringify(payload.strategy?.[key]||{}));
 map.set('project',JSON.stringify(payload.project||payload.strategy?.project||{}));
 for(const [i,f]of(payload.context||[]).entries())if(f.value)map.set('context.'+i,String(f.value));
 for(const [i,f]of(payload.strategy?.confirmed_facts||[]).entries())if(guruGptDeliveryKnownAnswerV2(f.answer))map.set('confirmed_fact.'+i,String(f.answer));
 for(const d of payload.fulfilment?.documents||[]){map.set('document.'+d.key,d.url);if(!map.has(d.key))map.set(d.key,d.url)}
 for(const f of payload.fulfilment?.page_fields||[])if(f.current&&f.origin!=='ai_accepted')map.set(f.id,String(f.current));
 return Object.fromEntries([...map].map(([key,value])=>[key,guruAiHash(value)]));
}
async function guruGptCardDraftV3(options={}){
 const s=guruGptCardState;if(!guruGptCardCurrent(s)||s.busy)return;
 const started=performance.now(),subject=guruGptCardSubject(),fields=guruGptCardTargets(),fingerprint=guruGptCardFingerprint(subject),base= guruGptCardFingerprint(subject,{withFacts:false}),review=guruGptCardReview(s.productId,true),prior=new Map((review.items||[]).map(i=>[i.id,i]));
 const legal = Boolean(GATE1_LEGAL_EDITOR[s.profile]);
 const retained = legal ? new Set(fields.filter(field => {
   const item = prior.get(field.id);
   return item?.applied && guruGptDraftTextV3(item.value) === guruGptDraftTextV3(field.value) ||
     item?.ownVariant && field.value && guruGptDraftTextV3(item.current) !== guruGptDraftTextV3(field.value);
 }).map(field => field.id)) : new Set();
 const payload=guruGptDraftPayloadV3(subject,fields);const sourceHashes=guruGptDraftSourceHashesV3(payload),engine=window.GURU_BUILD_INFO?.version||'';
 const unchanged=review.draftV3&&review.draftFingerprint===fingerprint&&(review.draftInstruction||'')===(s.instruction||'');
 let requested=options.ids?fields.filter(f=>options.ids.includes(f.id)):unchanged&&!options.force?fields.filter(f=>{const old=prior.get(f.id);return !old||(!old.applied&&(!old.ownVariant||legal)&&old.current!==f.value)}):fields;
 // Утверждённые пользователем ответы (применённые или свой вариант) повторно не запрашиваются, кроме явного «Обновить черновик».
 if(!options.ids&&!options.force&&!legal)requested=requested.filter(f=>!prior.get(f.id)?.applied&&!prior.get(f.id)?.ownVariant);
 const requestedIdsV3=new Set(requested.map(f=>f.id)),changedSources=new Set(Object.keys({...review.sourceHashes,...sourceHashes}).filter(k=>review.sourceHashes?.[k]!==sourceHashes[k]));
 let expanded=true;while(expanded){expanded=false;for(const item of review.items||[]){if(requestedIdsV3.has(item.id)||(!options.force&&(item.applied||item.ownVariant)))continue;if((item.source_ids||[]).some(id=>requestedIdsV3.has(id)||requestedIdsV3.has(id.replace(/^field\./,''))||changedSources.has(id))){requestedIdsV3.add(item.id);expanded=true}}}
 requested=fields.filter(f=>requestedIdsV3.has(f.id)&&!retained.has(f.id));
 if(!requested.length){
  if(legal && review.draftFingerprint !== fingerprint && fields.length && fields.every(field => retained.has(field.id))){
    review.draftFingerprint=fingerprint;review.sourceHashes=sourceHashes;flashSaving();
  }
  review.previewVisible=true;review.metrics={...review.metrics,last_model_calls:0,reused_fields:fields.length};s.message='';guruGptCardRender();return;}
 const contextMs=performance.now()-started,editStamps=new Map((review.items||[]).map(i=>[i.id,i.editRevision||0]));
 Object.assign(s,{busy:'Генерация черновика',error:'',message:'',applyNotice:'',applyProblem:false,draftMode:true});guruGptCardRender();
 try{
  const result=await guruGptCardRequest({...payload,phase:'draft',action:'fill',instruction:s.instruction||'',force_refresh:Boolean(options.force),targets:requested.map(field=>({...guruGptCardTargetPayload(field),origin:guruGptDraftOrigin(field,review)}))},{onStart:entry=>guruGptCardDraftStarted(s,entry)});
  if(!guruGptCardCurrent(s))return;
  if(fingerprint!==guruGptCardFingerprint(subject))throw Error('Исходные сведения изменились во время генерации. Черновик не применён; запустите снова.');
  const now=new Map(guruGptCardTargets().map(f=>[f.id,f])),answers=new Map((result.fields||[]).map(f=>[f.id,f])),requestedIds=new Set(requested.map(f=>f.id));
  const items=[...(review.items||[]).filter(i=>!requestedIds.has(i.id)&&(options.ids||unchanged||i.applied||i.ownVariant))];
  const inputFields = new Map(fields.map(field => [field.id, field.value]));
  const changedInputs = new Set(fields.filter(field =>
    now.get(field.id)?.value !== field.value ||
    (prior.get(field.id)?.editRevision || 0) !== (editStamps.get(field.id) || 0)).map(field => field.id));
  for (const field of requested) {
    const old = prior.get(field.id);
    if (old && (old.editRevision || 0) !== (editStamps.get(field.id) || 0)) { items.push(old); continue; }
    const answer = answers.get(field.id) || { value: "", needs_confirmation: true,
      missing: ["ИИ не вернул поле; остальные результаты сохранены"] };
    const dependencies = [...(answer.source_ids || []), ...(answer.evidence || []).map(entry => entry.source_id)]
      .map(id => String(id).replace(/^field\./, ""));
    const dependencyInputs = legal ? Object.fromEntries(dependencies.filter(id => id !== field.id && inputFields.has(id))
      .map(id => [id, inputFields.get(id)])) : null;
    const ownChanged = changedInputs.has(field.id);
    const dependentChanged = dependencies.some(id => changedInputs.has(id));
    const conflict = ownChanged || dependentChanged;
    items.push({ id: field.id, key: field.key, attr: field.attr, label: field.label, block: field.block,
      current: field.value, value: legal && conflict ? "" : answer.value || "",
      needs_confirmation: conflict || Boolean(answer.needs_confirmation),
      proposal: !conflict && Boolean(answer.proposal && answer.value), basis: String(answer.basis || ""),
      missing: ownChanged ? ["Сохранена ручная правка исходного поля"]
        : dependentChanged ? ["Связанное поле изменилось. Обновите черновик."] : answer.missing || [],
      source_ids: answer.source_ids || [], evidence: answer.evidence || [],
      legal_citations: answer.legal_citations || [], ...(dependencyInputs ? { dependencyInputs } : {}), applied: false });
  }
  const questions=[...(options.ids?(review.questions||[]).filter(q=>!q.field_ids?.some(id=>requestedIds.has(id))):[]),...(result.questions||[])],merged=new Map();
  for(const q of questions){const key=String(q.question||'').trim().toLocaleLowerCase('ru');if(!key)continue;const old=merged.get(key);if(old)old.field_ids=[...new Set([...old.field_ids,...q.field_ids])];else merged.set(key,{question:q.question,field_ids:q.field_ids||[]});}
  Object.assign(review,{draftV3:true,draftEngine:engine,sourceHashes,stage:'draft',items,questions:legal?(review.questions||[]):[...merged.values()],...(legal?{publications:result.publications||[],legalReferences:result.legal_references||[]}:{}),draftFingerprint:fingerprint,baseFingerprint:base,draftInstruction:s.instruction||'',previewVisible:true,legalConfirmed:false,at:new Date().toISOString(),metrics:{...result.metrics,context_ms:Math.round(contextMs),client_ms:Math.round(performance.now()-started),requested:requested.length,reused:fields.length-requested.length}});
  flashSaving();s.message=legal?'Черновик готов. Примите предложения вместе или внесите свои изменения.':'Черновик готов. Подтверждённое данными можно применить; по остальным полям ИИ предложил варианты — оставьте предложенное или впишите свой.';
 }catch(error){if(!guruGptCardCurrent(s))return;if(error.name==='AbortError'){s.message='Генерация отменена. Исходные значения сохранены.';s.draftCancelledV3=true;}else s.error=error.message||String(error);}
 finally{if(guruGptCardCurrent(s)){guruGptCardDraftFinished(s);guruGptCardRender();if(!legal&&!s.error&&!s.draftCancelledV3)guruGptCardPanel().hidden=true;s.draftCancelledV3=false;}}
}
// options.ids + confirm: пользователь нажал «Оставить предложенное» — предложение переносится в поле тем же путём записи/undo.
function guruGptDraftApplyV3({ ids, confirm, allProposals } = {}) {
  const s = guruGptCardState;
  if (!guruGptCardCurrent(s) || s.busy) return;
  const t = guruGptDraftStatsV3(s);
  const panelWasOpen = document.getElementById("guruGptCard")?.hidden === false;
  if (!t.review?.draftV3 || !t.fresh) {
    s.error = "Исходные сведения изменились. Обновите черновик.";
    guruGptCardRender();
    return;
  }
  const selected = allProposals ? t.approvable : ids ? t.items.filter(item => ids.includes(item.id) && item.value && !item.applied && !t.conflicts.includes(item) &&
    guruGptDraftTextV3(t.fields.get(item.id)?.value) === guruGptDraftTextV3(item.current)) : t.ready;
  if (!selected.length) {
    if (panelWasOpen) guruGptCardRender();
    else guruGptDraftBarV3(t);
    return;
  }

  const { applicable, withheld } = guruGptDraftBatchPlan(selected);
  const started = performance.now();
  const undo = [...(s.undo || [])];
  const saved = [];
  Object.assign(s, { applyingDraft: true, busy: "Сохранение", error: "", message: "", applyNotice: "", applyProblem: false });
  try {
    guruGptDraftRestoreV3();
    guruGate1BatchPageEdits(() => guruGptBatchWrites(() => {
      for (const item of applicable) {
        const field = t.fields.get(item.id);
        const key = guruGptCardKey(field);
        const store = guruGptCardStore(field);
        const ref = guruGptCardRowRef(field);
        const oldValue = String(store?.[key] ?? "");
        if (!store || !ref || guruGptDraftTextV3(oldValue) !== guruGptDraftTextV3(item.current)) continue;
        const value = guruGptDraftTextV3(item.value);
        const changed = value !== guruGptDraftTextV3(oldValue);
        const previous = { field, value: oldValue, written: value, changed,
          cardId: ref.cardId, rowId: ref.row.id,
          hadKey: Object.hasOwn(store, key), hadMark: ref.row.guruGptFilledV1?.[field.id],
          draftItem: item, decision: { applied: item.applied, needs_confirmation: item.needs_confirmation,
            confirmedByUser: item.confirmedByUser } };
        if (changed) {
          if (!guruGptCardWrite(field, value) || String(guruGptCardStore(field)?.[key] ?? "") !== value) continue;
          if (item.manuallyEdited) guruGptCardUnmark(field);
          else guruGptCardMark(field, value);
        }
        item.applied = true;
        if (confirm) item.confirmedByUser = true;
        item.needs_confirmation = false;
        undo.push(previous);
        saved.push(item);
      }
    }));
  } catch (error) {
    console.error("Применение черновика", error);
  } finally {
    s.applyingDraft = false;
    s.busy = "";
    if (saved.length) {
      s.undo = undo;
      t.review.accepted = (t.review.accepted || 0) + saved.length;
      t.review.metrics = { ...t.review.metrics, apply_ms: Math.round(performance.now() - started) };
      flashSaving();
    }
    const failed = applicable.length - saved.length;
    s.applyProblem = failed > 0 || withheld > 0;
    s.applyNotice = (saved.length ? (confirm && !allProposals ? "Предложение подтверждено." : `Применено полей: ${saved.length}.`) : "") +
      (failed ? ` Проверьте исходные значения и повторите применение. Осталось полей: ${failed}.` : "") +
      (withheld ? ` Поля со ссылками на изменяемые условия оставлены без изменений (${withheld}). Обновите черновик.` : "");
    if (saved.length)
      t.review.sourceHashes = guruGptDraftSourceHashesV3(guruGptDraftPayloadV3(guruGptCardSubject()));
    if (panelWasOpen) {
      if (s.applyProblem) s.error = s.applyNotice.trim();
      else s.message = s.applyNotice;
      guruGptCardRender();
    } else {
      guruGptDraftBarV3();
      guruGptDraftPaintV3();
    }
  }
}
async function guruGptDraftAnswersV3(){
 const s=guruGptCardState,r=s&&guruGptCardReview(s.productId);if(!guruGptCardCurrent(s)||s.busy||!r)return;
 const entries=(r.questions||[]).map((q,i)=>({...q,answer:String(document.querySelector('#guruGptCard [data-gpt-card-answer="'+i+'"]')?.value||s.answers?.[i]||'').trim()})).filter(q=>guruGptDeliveryKnownAnswerV2(q.answer));if(!entries.length){s.message='Добавьте известные сведения; остальные поля уже доступны в модели.';guruGptCardRender();return;}
 guruAiSaveFactEntries(s.profile==='product'?{scope:'product',productId:s.productId}:{scope:'company',productId:''},entries);flashSaving();s.answers={};
 const ids=[...new Set(entries.flatMap(q=>q.field_ids||[]))];if(r.baseFingerprint===guruGptCardFingerprint(guruGptCardSubject(),{withFacts:false}))await guruGptCardDraftV3({ids});else await guruGptCardDraftV3();
}
function guruGptLegalReviewInput() {
  const subject = guruGptCardSubject();
  const { page, requirements, jurisdictions, fulfilment, legacyText } = guruGptLegalDossier(subject);
  const review = guruGptCardReview(subject.id);
  const sources = guruGptCardTargets().map(field => {
    const item = review?.items.find(entry => entry.id === field.id);
    const useDraft = item?.value && !item.applied && !item.dismissed && field.value === item.current;
    return { id: field.id, label: field.label, text: useDraft ? item.value : field.value };
  }).filter(source => source.text.trim());
  if (legacyText) sources.push({ id: page.cardId + ":body", label: "Ранее сохранённый текст", text: legacyText });
  return { projectId: activeProjectId, jurisdictions,
    pages: [{ id: page.cardId, name: page.name, urls: page.url ? [page.url] : [], requirements, sources }],
    facts: fulfilment.sources.slice(0, 20).map(({ source, label, value }) => ({ id: source, label, text: value })) };
}

async function guruGptLegalReviewDraft(s) {
  const review = guruGptCardReview(s.productId);
  if (!review) return;
  const input = guruGptLegalReviewInput();
  const stamp = guruAiHash(input);
  Object.assign(s, { busy: "Юридическая проверка", error: "", message: "" });
  guruGptCardRender();
  try {
    const result = await guruGptRequest({ mode: "gate0_improve", domain: "legal_compliance", project: input },
      { onStart: entry => guruGptCardDraftStarted(s, entry) });
    if (!guruGptCardCurrent(s)) return;
    if (stamp !== guruAiHash(guruGptLegalReviewInput())) throw Error("Текст или исходные данные изменились. Запустите проверку снова.");
    if (result.legal_profile !== 2 || !Array.isArray(result.pages)) throw Error("Сервер не вернул юридическое заключение.");
    const page = result.pages.find(entry => entry.page_id === input.pages[0].id);
    review.legalConfirmed = Boolean(page && result.verdict === "compliant" && result.model_used !== false);
    review.legalAuditStamp = stamp;
    const issues = [...(page?.criteria || []).filter(item => item.status !== "present").map(item => item.criterion),
      ...(page?.extra_missing || []).map(item => item.text), ...(page?.errors || []).map(item => item.text)];
    review.legalResults = [{ id: input.pages[0].name, quality: { passed: review.legalConfirmed,
      issues: [...new Set([result.summary, ...issues].filter(Boolean))] } }];
    flashSaving();
    s.message = review.legalConfirmed ? "По тексту найдено подтверждение проверенных положений." :
      "В заключении есть замечания. Откройте «Проверки, источники и настройки».";
  } catch (error) {
    if (guruGptCardCurrent(s)) s.error = error.name === "AbortError" ? "Проверка отменена" : error.message;
  } finally {
    if (guruGptCardCurrent(s)) {
      guruGptCardDraftFinished(s);
      guruGptCardRender();
    }
  }
}

async function guruGptDraftLegalV3(){
 const s=guruGptCardState;if(!guruGptCardCurrent(s)||s.busy)return;
 if(GATE1_LEGAL_EDITOR[s.profile])return guruGptLegalReviewDraft(s);
 const r=guruGptCardReview(s.productId),subject=guruGptCardSubject(),article=guruGptCardArticle(),stamp=guruGptCardFingerprint(subject);s.busy='Юридическая проверка';guruGptCardRender();
 try{const fields=guruGptCardTargets().map(f=>({...guruGptCardTargetPayload(f),current:r?.items.find(i=>i.id===f.id)?.value||f.value,audit_only:true}));const result=await guruGptCardRequest({...guruGptCardPayloadBase(subject,article),action:'fill',targets:fields},{onStart:entry=>guruGptCardDraftStarted(s,entry)});if(!guruGptCardCurrent(s)||stamp!==guruGptCardFingerprint(subject))return;r.legalResults=result.fields;r.legalConfirmed=result.fields.length===fields.length&&result.fields.every(f=>f.quality?.passed);flashSaving();s.message=r.legalConfirmed?'Юридическая проверка пройдена.':'Остались замечания юридической проверки; см. детали.';}catch(e){if(guruGptCardCurrent(s))s.error=e.name==='AbortError'?'Проверка отменена':e.message}finally{if(guruGptCardCurrent(s)){guruGptCardDraftFinished(s);guruGptCardRender();}}
}
function guruGptOwnDraftItem(element) {
  const s = guruGptCardState;
  if (!element.matches?.("[data-gpt-draft-v3]") || !guruGptCardCurrent(s) ||
      !guruGptCardArticle(s.profile)?.contains(element)) return null;
  return guruGptCardReview(s.productId)?.items.find(item => item.id === element.dataset.gptDraftV3) || null;
}
window.addEventListener("input", event => {
  const element = event.target;
  const item = guruGptOwnDraftItem(element);
  if (!item) return;
  event.stopImmediatePropagation();
  Object.assign(item, { value: element.value, editRevision: (item.editRevision || 0) + 1,
    manuallyEdited: true, needs_confirmation: true });
  flashSaving();
  if (element.tagName === "TEXTAREA") {
    element.style.height = "auto";
    element.style.height = element.scrollHeight + "px";
  }
  guruGptDraftBarV3();
}, true);
window.addEventListener("change", event => {
  if (guruGptOwnDraftItem(event.target)) event.stopImmediatePropagation();
}, true);
document.addEventListener("input", event => {
  const input = event.target.closest?.("#guruGptCard [data-gpt-footer-draft-form] textarea[name=text]");
  if (!input || event.isComposing) return;
  const s = guruGptCardState;
  if (s?.profile !== "footer" || !guruGptCardCurrent(s) || s.busy) return;
  const [field] = guruGptCardFields();
  const ref = field && guruGptFooterRowRef(field);
  const value = input.value;
  if (!ref || value === field.value) return;
  guruGptFooterWrite(ref, field.key, value);
  guruGptCardUnmark(field);
  const item = guruGptCardReview(s.productId)?.items.find(item => item.id === field.id);
  if (item && !item.applied) Object.assign(item, { dismissed: true, ownVariant: true });
  flashSaving();
  guruGptDraftBarV3();
}, true);

document.addEventListener("click", event => {
  if (!event.target.closest?.("#guruGptCard [data-gpt-footer-include]")) return;
  const s = guruGptCardState;
  if (s?.profile !== "footer" || !guruGptCardCurrent(s) || s.busy) return;
  const [field] = guruGptCardFields();
  const ref = field && guruGptFooterRowRef(field);
  if (!ref || !field.excluded) return;
  guruGptFooterWrite(ref, field.section + "__mode", "needed");
  s.message = "Текст будет учтён при следующей генерации.";
  guruGptCardRender();
}, true);
document.addEventListener('click',event=>{const button=event.target.closest?.('[data-gpt-draft-accept-all],[data-gpt-draft-apply-v3],[data-gpt-draft-details-v3],[data-gpt-draft-cancel-v3],[data-gpt-draft-refresh-v3],[data-gpt-draft-answers-v3],[data-gpt-draft-undo-v3],[data-gpt-draft-legal-v3],[data-gpt-draft-keep-v3],[data-gpt-draft-own-v3]');if(!button)return;event.preventDefault();event.stopImmediatePropagation();const s=guruGptCardState;
 // Кнопки у поля действуют только для черновика своей страницы.
 if (button.matches("[data-gpt-draft-keep-v3],[data-gpt-draft-own-v3]")) {
   if (!guruGptCardCurrent(s) || s.busy) return;
   const fromPanel = Boolean(button.closest("#guruGptCard")) && Boolean(GATE1_LEGAL_EDITOR[s.profile]);
   if (!fromPanel && !guruGptCardArticle(s.profile)?.contains(button)) return;
   if (button.dataset.gptDraftKeepV3) guruGptDraftApplyV3({ ids: [button.dataset.gptDraftKeepV3], confirm: true });
   else guruGptDraftOwnV3(button.dataset.gptDraftOwnV3);
   return;
 }
 // A bar of another page keeps its last summary; its actions first switch AI to that page (saved draft, 0 model calls).
 const opener = button.closest(".guru-gpt-card-bar")?.querySelector("[data-gpt-card-open]");
 if (opener && (opener.dataset.gptCardOpen !== guruGptCardState?.profile || !guruGptCardCurrent(guruGptCardState))) {
   if (!guruGptCardOpen(opener.dataset.gptCardOpen, { generate: false })) return;
 }
 const active = guruGptCardState;
 if (!guruGptCardCurrent(active)) return;
 if (button.matches("[data-gpt-draft-cancel-v3]")) { void active.draftCancel?.(); return; }
 if (active.busy) return;
 if (button.matches("[data-gpt-draft-accept-all]")) guruGptDraftApplyV3({ allProposals: true, confirm: true });
 else if (button.matches("[data-gpt-draft-apply-v3]")) guruGptDraftApplyV3();
 else if (button.matches("[data-gpt-draft-details-v3]")) guruGptCardRender();
 else if (button.matches("[data-gpt-draft-refresh-v3]")) void guruGptCardDraftV3({ force: true });
 else if (button.matches("[data-gpt-draft-answers-v3]") && !GATE1_LEGAL_EDITOR[active.profile]) void guruGptDraftAnswersV3();
 else if (button.matches("[data-gpt-draft-legal-v3]")) void guruGptDraftLegalV3();
 else if (button.matches("[data-gpt-draft-undo-v3]")) {
   guruGptDraftRestoreV3();
   const review = guruGptCardReview(active.productId);
   if (!review) return;
   const panelWasOpen = document.getElementById("guruGptCard")?.hidden === false;
   guruGptCardUndo();
   review.sourceHashes = guruGptDraftSourceHashesV3(guruGptDraftPayloadV3(guruGptCardSubject()));
   review.previewVisible = false;
   active.applyNotice = active.message;
   active.applyProblem = false;
   flashSaving();
   guruGptDraftRestoreV3();
   if (panelWasOpen) guruGptCardRender();
   else {
     const panel = document.getElementById("guruGptCard");
     if (panel) panel.hidden = true;
     guruGptDraftBarV3();
   }
 }
},true);

/* ---------- Действия ---------- */

// Этап 1: досье, бриф, оценка полей, вопросы о фактах. Тексты не меняются.
async function guruGptCardAnalyze() {
  const s = guruGptCardState;
  if(!guruGptCardCurrent(s)){guruGptCardLeave(s);return;}
  const article = guruGptCardArticle();
  const product = guruGptCardSubject();
  if (!article || !product) { s.error = "Откройте карточку товара выбранного продукта в Gate 1."; guruGptCardRender(); return; }
  const fields = guruGptCardTargets();
  const requestedFingerprint=guruGptCardFingerprint(product),requestedBase= guruGptCardFingerprint(product,{withFacts:false});
  Object.assign(s, { busy: s.profile!=='product'?"ИИ изучает страницу и данные компании":"ИИ собирает досье продукта, оценивает поля и ищет недостающие факты", error: "", message: "", edits: {}, answers: {} });
  guruGptCardRender();
  const started = performance.now();
  try {
    const result = await guruGptCardRequest({ ...guruGptCardPayloadBase(product, article), phase: "analyze",
      targets: fields.map((field) => guruGptCardTargetPayload({ ...field, current: field.value })) });
    if (!guruGptCardCurrent(s)) {guruGptCardLeave(s);return;}
    if(requestedFingerprint!==guruGptCardFingerprint(product)){s.busy='';s.message='Исходные данные изменились во время анализа. Проверьте страницу снова.';guruGptCardRender();return;}
    const saved = typeof guruAiFacts === "function" ? guruAiFacts(s.profile!=='product'?'':s.productId).filter(f=>s.profile!=='delivery_page'||guruGptDeliveryKnownAnswerV2(f.answer)).map((fact) => fact.question) : [];
    const allQuestions = (result.questions || []).filter((question) => !saved.includes(question.question));
    const questions=s.profile==='delivery_page'?allQuestions.slice(0,1):allQuestions;
    const review = guruGptCardReview(s.productId, true);
    Object.assign(review, {
      fingerprint: requestedFingerprint,
      baseFingerprint: requestedBase,
      stage: questions.length ? "awaiting_facts" : "analyzed", at: new Date().toISOString(),
      brief: result.brief || null, conflicts: result.conflicts || [], facts: result.facts || [], evaluations: result.evaluations || [], verdicts: result.verdicts || [],
      questions, ...(s.profile==='delivery_page'?{deliveryPendingQuestions:allQuestions.slice(1)}:{}), evaluated: result.evaluated || 0, empty: result.empty || 0, judged: result.judged || 0,
      items: [], rejected: [], accepted: 0,
    });
    flashSaving();
    s.message = `Анализ готов за ${guruGptProgressTime(performance.now() - started)}: недостатки в полях: ${(result.verdicts || []).filter((item) => item.issues?.[0] !== "Поле не заполнено.").length}, пустых: ${result.empty || 0}.`;
    if (!questions.length) { s.busy = ""; await guruGptCardApplyPhase(0, started); return; }
  } catch (error) {
    if(!guruGptCardCurrent(s)){guruGptCardLeave(s);return;}
    s.error = error?.message || String(error);
  }
  s.busy = "";
  guruGptCardRender();
}

// An incomplete model answer is retried once for only the missing fields.
// Existing explicit refusals/quality failures remain visible and are never bypassed.
async function guruGptCardFillResponses(payload,s,subject,stamp) {
  const wanted=new Map(payload.targets.map(field=>[String(field.id),field])),answers=new Map();
  const receive=async request=>{
    const result=await guruGptCardRequest(request);
    if(!guruGptCardCurrent(s)){guruGptCardLeave(s);return false;}
    if(stamp!==guruGptCardFingerprint(subject))throw Error('Исходные данные изменились во время подготовки текстов. Запустите анализ снова.');
    const requested=new Set(request.targets.map(field=>String(field.id)));
    if(s.profile==='delivery_page'){s.deliveryKeptAudits=(result.page_audit?.fields||[]).filter(f=>!wanted.has(String(f.id)));}
    for(const answer of Array.isArray(result.fields)?result.fields:[])if(answer&&requested.has(String(answer.id))&&wanted.has(String(answer.id)))answers.set(String(answer.id),answer);
    return true;
  };
  if(!await receive(payload))return null;
  const missing=payload.targets.filter(field=>!answers.has(String(field.id)));
  let failure='';
  if(missing.length){
    s.busy=`ИИ дополняет пропущенные поля: ${missing.map(field=>field.label).join(', ')}`;guruGptCardRender();
    try{if(!await receive({...payload,targets:missing}))return null;}
    catch(error){
      if(!guruGptCardCurrent(s)){guruGptCardLeave(s);return null;}
      if(stamp!==guruGptCardFingerprint(subject))throw error;
      failure=error?.message||String(error);
    }
  }
  for(const field of missing)if(!answers.has(String(field.id)))answers.set(String(field.id),{id:String(field.id),value:'',why:failure?`ИИ не подготовил поле «${field.label}»: ${failure}`:`ИИ не вернул текст поля «${field.label}» после повторного запроса. Поле осталось без изменений.`});
  return [...answers.values()];
}

// Этап 2: тексты по брифу и фактам, без повторного анализа; затем редактор.
async function guruGptCardApplyPhase(factsSaved = 0, started = performance.now()) {
  const s = guruGptCardState;
  if(!guruGptCardCurrent(s)){guruGptCardLeave(s);return;}
  const article = guruGptCardArticle();
  const product = guruGptCardSubject();
  const review = guruGptCardReview(s.productId);
  if (!article || !product || !review) return;
  const fields = new Map(guruGptCardTargets().map((field) => [field.id, field]));
  const verdicts = (review.verdicts || []).filter((verdict) => fields.has(verdict.id));
  // Ответы на вопросы — новые факты, они ожидаемы. Любое другое изменение
  // после анализа (Gate 0, спрос, конкуренты) означает устаревший бриф.
  if (review.baseFingerprint && guruGptCardFingerprint(product, { withFacts: false }) !== review.baseFingerprint) {
    s.message = "Данные изменились после анализа: запустите проверку снова, чтобы бриф учёл последние утверждённые данные.";
    guruGptCardRender();
    return;
  }
  const requestedFingerprint=guruGptCardFingerprint(product);
  review.fingerprint = requestedFingerprint;
  review.stage = "applying";
  Object.assign(s, { busy: `ИИ пишет тексты ${s.profile!=='product'?'страницы':'карточки'}${factsSaved ? ` с учётом новых фактов: ${factsSaved}` : ""}`, error: "" });
  guruGptCardRender();
  try {
    let answers = [];
    if(s.profile==='delivery_page')s.deliveryKeptAudits=[];
    if (verdicts.length || (s.profile==='delivery_page'&&fields.size)) {
      const result = await guruGptCardFillResponses({ ...guruGptCardPayloadBase(product, article), action: "fill",
        instruction: s.instruction || "", brief: review.brief, conflicts: review.conflicts || [], archetype: review.brief?.archetype || "", big_idea: review.brief?.big_idea || "",
        targets: s.profile==='delivery_page'?[...fields.values()].map(field=>({...guruGptCardTargetPayload({...field,current:field.value,issues:verdicts.find(v=>v.id===field.id)?.issues||[]}),audit_only:!verdicts.some(v=>v.id===field.id)})):verdicts.map((verdict) => guruGptCardTargetPayload({ ...fields.get(verdict.id), current: fields.get(verdict.id).value, issues: verdict.issues })) },s,product,requestedFingerprint);
      if (!result || !guruGptCardCurrent(s)) {guruGptCardLeave(s);return;}
      if(requestedFingerprint!==guruGptCardFingerprint(product))throw Error('Исходные данные изменились во время подготовки текстов. Запустите анализ снова.');
      answers = result;
    }
    const byVerdict = new Map(verdicts.map((verdict) => [verdict.id, verdict]));
    const passed = answers.filter((answer) => answer.value && answer.quality?.passed !== false && (s.profile!=='delivery_page'||(answer.quality?.audit?.passed===true&&answer.quality.audit.checked_text===answer.value)) && fields.has(answer.id));
    Object.assign(review, {
      stage: "done",
      items: passed.filter(a=>s.profile!=='delivery_page'||a.value!==fields.get(a.id).value).map((answer) => guruGptCardItemOf(fields.get(answer.id), answer, byVerdict.get(answer.id))),
      rejected: answers.filter((answer) => !passed.includes(answer) && fields.has(answer.id)).map((answer) => ({
        id: answer.id, label: fields.get(answer.id).label,
        reason: answer.value ? answer.quality?.issues?.at(-1) || "не прошло проверку редактора" : answer.why || "ИИ не смог написать текст без выдуманных фактов" })),
    });
    if(s.profile==='delivery_page')review.deliveryAuditsV2={...Object.fromEntries((s.deliveryKeptAudits||[]).map(a=>[a.id,a])),...Object.fromEntries(answers.filter(a=>a.quality?.audit).map(a=>[a.id,{...a.quality.audit,passed:a.quality.passed===true&&a.quality.audit.passed===true}]))};
    if(s.profile==='delivery_page'){
      const pending=new Map();
      for(const a of answers.filter(a=>a.quality?.passed!==true)){
        const audit=a.quality?.audit||{},questions=audit.questions?.length?audit.questions:(audit.missing_facts||[]).map(f=>'Уточните: '+String(f).replace(/[.!?]$/,'')+'?');
        for(const text of questions){const question=String(text).trim();if(!question)continue;const key=question.toLocaleLowerCase('ru').replace(/\s+/g,' '),existing=pending.get(key);if(existing){if(!existing.field_ids.includes(a.id))existing.field_ids.push(a.id)}else pending.set(key,{question,field_ids:[a.id]});}
      }
      if(pending.size){const questions=[...pending.values()];review.questions=questions.slice(0,1);review.deliveryPendingQuestions=questions.slice(1);review.stage='awaiting_facts';}
    }
    flashSaving();
    s.message = `${s.profile==='delivery_page'?'Проверка завершена':'Готово'} за ${guruGptProgressTime(performance.now() - started)}: предложено текстов ${review.items.length}${review.rejected.length ? `, ещё ${review.rejected.length} полей не подготовлено (см. «Подробнее»)` : ""}${factsSaved ? `, учтены новые факты: ${factsSaved}` : ""}.`;
  } catch (error) {
    if(!guruGptCardCurrent(s)){guruGptCardLeave(s);return;}
    s.error = error?.message || String(error);
    review.stage = "analyzed";
  } finally {
    s.busy = "";
    guruGptCardRender();
  }
}

// Ответы на вопросы — факты продукта (общие с Gate 0); работа продолжается.
async function guruGptCardContinue() {
  const s = guruGptCardState;
  if(!guruGptCardCurrent(s))return;
  const review = guruGptCardReview(s.productId);
  if (!review) return;
  const scope = s.profile!=='product'?{scope:"company",productId:""}:{ scope: "product", productId: s.productId };
  const entries = (review.questions || []).map((question, index) => ({ ...question,
    answer: guruV185Text(document.querySelector(`#guruGptCard [data-gpt-card-answer="${index}"]`)?.value ?? s.answers?.[index] ?? "") }));
  const known=entries.filter(entry=>s.profile!=='delivery_page'||guruGptDeliveryKnownAnswerV2(entry.answer));
  const saved = typeof guruAiSaveFactEntries === "function" ? guruAiSaveFactEntries(scope, known) : 0;
  if (typeof guruAiMarkUnanswered === "function") guruAiMarkUnanswered(scope, entries.filter(entry=>!entry.answer||(s.profile==='delivery_page'&&!guruGptDeliveryKnownAnswerV2(entry.answer))).map(entry=>({...entry,answer:''})));
  review.stage = "applying";
  s.answers = {};
  flashSaving();
  if(s.profile==='delivery_page'){if(!entries.some(e=>guruGptDeliveryKnownAnswerV2(e.answer))){review.stage='awaiting_facts';s.message='Условие пока неизвестно. Страница остаётся неполной; подтвердите его, когда появятся данные.';guruGptCardRender();return;}await guruGptCardAnalyze();return;}
  await guruGptCardApplyPhase(saved);
}

function guruGptCardCancel() {
  const s = guruGptCardState;
  if(!guruGptCardCurrent(s))return;
  delete state.project.aiGate1CardV1?.[s.productId];
  s.message = "Работа ИИ отменена, тексты не менялись.";
  flashSaving();
  guruGptCardRender();
}

/* Принятие текстов. Запись — тем же путём, что ручной ввод, пакетом; успех
   засчитывается, только если текст оказался в данных карточки. */
async function guruGptCardAccept(ids) {
  const s = guruGptCardState;
  if(!guruGptCardCurrent(s))return;
  const review = guruGptCardReview(s.productId);
  if (!review) return;
  const items = (review.items || []).filter((item) => ids.includes(item.id));
  s.saving = true;
  s.busy = `Сохранение: ${items.length}…`;
  guruGptCardRender();
  await new Promise((resolve) => requestAnimationFrame(() => setTimeout(resolve, 0)));
  if(!guruGptCardCurrent(s)){guruGptCardLeave(s);return;}
  if(review.fingerprint&&review.fingerprint!==guruGptCardFingerprint(guruGptCardSubject())){s.saving=false;s.busy='';s.message='Предложения устарели: исходные данные изменились. Проверьте страницу снова.';guruGptCardRender();return;}
  const fields = new Map(guruGptCardTargets().map((field) => [field.id, field]));
  const undo = s.undo ? [...s.undo] : [];
  const saved = [];
  const problems = [];
  guruGptBatchWrites(() => {
    for (const item of items) {
      const field = fields.get(item.id);
      const value = guruV185Text(s.edits?.[item.id] ?? item.value);
      if (!field) { problems.push(`${item.label}: поле не на экране`); continue; }
      if (guruV185Text(field.value) !== guruV185Text(item.current)) { problems.push(`${item.label}: текст уже изменён`); continue; }
      const store = guruGptCardStore(field);
      const hadKey = Boolean(store && Object.prototype.hasOwnProperty.call(store, guruGptCardKey(field)));
      const ref = guruGptCardRowRef(field);
      const hadMark = ref?.row.guruGptFilledV1?.[field.id];
      if (!value || !ref || !guruGptCardWrite(field, value)) { problems.push(`${item.label}: не записано`); continue; }
      if (guruV185Text(guruGptCardStore(field)?.[guruGptCardKey(field)]) !== value) { problems.push(`${item.label}: значение не сохранилось в данных`); continue; }
      guruGptCardMark(field, value);
      if(s.profile==='delivery_page'&&(!item.audit?.passed||item.audit.checked_text!==value)){
        (review.deliveryAuditsV2||={})[item.id]={passed:false,checked_text:value,issues:['Текст изменён вручную после проверки; требуется повторная самопроверка.']};
      }
      undo.push({ field, value: field.value, written: value, hadKey, hadMark, cardId: ref.cardId, rowId: ref.row.id });
      saved.push(item.id);
    }
  });
  review.items = review.items.filter((item) => !saved.includes(item.id));
  review.accepted = (review.accepted || 0) + saved.length;
  saved.forEach((id) => { delete s.edits?.[id]; });
  if (saved.length) { s.undo = undo; flashSaving(); guruGptCardDecorate(); }
  s.saving = false;
  s.busy = "";
  s.message = `Сохранено: ${saved.length} из ${items.length}.${problems.length ? ` Не сохранены: ${problems.join("; ")}.` : ""}`;
  guruGptCardRender();
}

function guruGptCardReject(id) {
  const s = guruGptCardState;
  if(!guruGptCardCurrent(s))return;
  const review = guruGptCardReview(s.productId);
  if (!review) return;
  review.items = (review.items || []).filter((item) => item.id !== id);
  s.message = "Текст отклонён, поле не изменено.";
  flashSaving();
  guruGptCardRender();
}

// «Другой вариант» — для одного текста, с тем же брифом.
async function guruGptCardVariant(id) {
  const s = guruGptCardState;
  if(!guruGptCardCurrent(s))return;
  const review = guruGptCardReview(s.productId);
  const item = review?.items?.find((entry) => entry.id === id);
  const field = guruGptCardTargets().find((entry) => entry.id === id);
  const article = guruGptCardArticle();
  const product = guruGptCardSubject();
  if (!item || !field || !article || !product) return;
  // Бриф устарел — вариант по нему тоже был бы устаревшим.
  if (review.fingerprint && guruGptCardFingerprint(product) !== review.fingerprint) {
    s.message = "Данные изменились после анализа: запустите проверку снова.";
    guruGptCardRender();
    return;
  }
  Object.assign(s, { busy: `Другой вариант: ${item.label}`, error: "", message: "" });
  guruGptCardRender();
  try {
    const result = await guruGptCardRequest({ ...guruGptCardPayloadBase(product, article), action: "variant",
      instruction: s.instruction || "", brief: review.brief, conflicts: review.conflicts || [], archetype: review.brief?.archetype || "", big_idea: review.brief?.big_idea || "",
      targets: [guruGptCardTargetPayload({ ...field, current: field.value, previous: s.edits?.[id] ?? item.value, issues: item.issues })] });
    if(!guruGptCardCurrent(s))return;
    if(review.fingerprint&&review.fingerprint!==guruGptCardFingerprint(product)){s.message='Предложение устарело: проверьте страницу снова.';return;}
    const answer = (result.fields || []).find((entry) => entry.id === id);
    if (answer?.value && answer.quality?.passed !== false && (s.profile!=='delivery_page'||(answer.quality?.audit?.passed===true&&answer.quality.audit.checked_text===answer.value))) {
      Object.assign(item, { value: answer.value, why: answer.why || item.why, scores: answer.quality?.scores || null,...(s.profile==='delivery_page'?{audit:answer.quality.audit}:{}) });
      if(s.profile==='delivery_page')(review.deliveryAuditsV2||={})[id]=answer.quality.audit;
      delete s.edits?.[id];
      s.message = "Новый вариант готов.";
    } else s.message = `Другой вариант не прошёл редактора: ${answer?.quality?.issues?.at(-1) || answer?.why || "нет ответа"}. Оставлен прежний.`;
    flashSaving();
  } catch (error) {
    s.error = error?.message || String(error);
  } finally {
    s.busy = "";
    guruGptCardRender();
  }
}

function guruGptCardUndo() {
  const s = guruGptCardState;
  if (!guruGptCardCurrent(s) || !s.undo) return;
  const review = guruGptCardReview(s.productId);
  let skipped = 0;
  guruGate1BatchPageEdits(() => guruGptBatchWrites(() => {
    for (const entry of [...s.undo].reverse()) {
      const { field, cardId, rowId, written, value } = entry;
      const ref = guruGptCardRowRef(field);
      const key = guruGptCardKey(field);
      const store = guruGptCardStore(field);
      if (!ref || ref.cardId !== cardId || ref.row.id !== rowId || !store || guruGptDraftTextV3(store[key]) !== guruGptDraftTextV3(written)) {
        skipped++;
        continue;
      }
      if (entry.changed !== false) {
        if (!guruGptCardWrite(field, value) || guruGptDraftTextV3(store[key]) !== guruGptDraftTextV3(value)) {
          skipped++;
          continue;
        }
        if (!entry.hadKey && store[key] === "") delete store[key];
        else if (store[key] !== value) store[key] = value;
        if (entry.hadMark === undefined) guruGptCardUnmark(field);
        else guruGptCardMark(field, entry.hadMark);
      }
      if (review?.items?.includes(entry.draftItem)) Object.assign(entry.draftItem, entry.decision);
    }
  }));
  flashSaving();
  guruGptCardDecorate();
  Object.assign(s, { undo: null, message: skipped ? `Последующие изменения сохранены в полях: ${skipped}. Остальные действия отменены.` : "Применение отменено. Прежние значения восстановлены." });
  guruGptCardRender();
}

function guruGptCardOpen(profile = "product", { generate = true } = {}) {
  const product = guruGptCardSubject(profile);
  if (!product) return false;
  const previous = guruGptCardState;
  if (!guruGptCardCurrent(previous) || previous.productId !== product.id || previous.profile !== profile) {
    if (guruGptCardCurrent(previous) && previous.busy) {
      previous.message = "Дождитесь завершения или отмените текущий запрос перед открытием другой карточки.";
      guruGptCardRender();
      return false;
    }
    if (previous) guruGptDraftRestoreV3();
    document.getElementById("guruGptCard")?.remove();
    let sessions = guruGptCardSessions.get(state);
    if (!sessions) guruGptCardSessions.set(state, sessions = new Map());
    const review = guruGptCardReview(product.id);
    guruGptCardState = sessions.get(product.id) || { profile, workspace: state, projectId: activeProjectId, productId: product.id,
      product: guruGptCardProduct(product), instruction: review?.draftInstruction || "", undo: null,
      busy: "", error: "", message: "", edits: {}, answers: {} };
    sessions.set(product.id, guruGptCardState);
  }
  const s = guruGptCardState;
  s.gaps = product.pageProfile ? [] : guruGptStrategicFoundation(product).product.gaps || [];
  s.draftMode = true;
  if (generate) {
    guruGptCardRender();
    if (!s.busy) void guruGptCardDraftV3();
  }
  return true;
}

document.addEventListener("click", (event) => {
  const target = event.target;
  if (target.closest?.("[data-gpt-card-open]")) { event.preventDefault(); guruGptCardOpen(target.closest("[data-gpt-card-open]").dataset.gptCardOpen||"product"); return; }
  if (!target.closest?.("#guruGptCard")) return;
  const s = guruGptCardState;
  const data = (name) => target.closest(`[${name}]`)?.getAttribute(name);
  if (target.closest("[data-gpt-card-close]")) { document.getElementById("guruGptCard")?.remove(); return; }
  if (!s || s.busy) return;
  if (data("data-gpt-card-primary") != null) {
    const next = data("data-gpt-card-primary");
    if (next === "accept") guruGptCardAccept(guruGptCardStatus(s, guruGptCardTargets()).items.map((item) => item.id));
    else if (next === "apply") guruGptCardApplyPhase(0);
    else guruGptCardAnalyze();
  } else if (target.closest("[data-gpt-card-continue]")) guruGptCardContinue();
  else if (target.closest("[data-gpt-card-cancel]")) guruGptCardCancel();
  else if (data("data-gpt-card-accept") != null) guruGptCardAccept([data("data-gpt-card-accept")]);
  else if (data("data-gpt-card-reject") != null) guruGptCardReject(data("data-gpt-card-reject"));
  else if (data("data-gpt-card-variant") != null) guruGptCardVariant(data("data-gpt-card-variant"));
  else if (data("data-gpt-card-show") != null) {
    const field = guruGptCardTargets().find((entry) => entry.id === data("data-gpt-card-show"));
    const element = field && guruGptCardElement(guruGptCardArticle(), field);
    element?.closest("details")?.setAttribute("open", "");
    guruGptRevealComponentField(element);
    element?.scrollIntoView({ block: "center", behavior: "smooth" });
    element?.focus?.({ preventScroll: true });
  } else if (target.closest("[data-gpt-card-undo]")) guruGptCardUndo();
});

document.addEventListener("input", (event) => {
  const s = guruGptCardState;
  if (!s || !event.target.closest?.("#guruGptCard")) return;
  const target = event.target;
  if (target.matches("[data-gpt-card-instruction]")) s.instruction = target.value;
  else if (target.matches("[data-gpt-card-edit]")) (s.edits ||= {})[target.dataset.gptCardEdit] = target.value;
  else if (target.matches("[data-gpt-card-answer]")) (s.answers ||= {})[target.dataset.gptCardAnswer] = target.value;
});

document.addEventListener("toggle", (event) => {
  if (event.target?.matches?.("#guruGptCard [data-gpt-card-details]") && guruGptCardState)
    guruGptCardState.detailsOpen = event.target.open;
}, true);

// Кнопка в начале блока «Карточка товара»; блок часто перерисовывается.
function guruGptCardEnsureButton() {
  if (!/^(localhost|127\.0\.0\.1|\[::1\])$/.test(location.hostname) || activeGateId !== "gate-1") return;
  for(const profile of guruGptCardProfiles()){
    const article=guruGptCardArticle(profile);if(!article)continue;
    const body=article.querySelector(':scope > .g1-card-body');if(!body)continue;
    if(profile==='user_agreement'&&!body.querySelector('[data-legal-page-model="user_agreement"]'))continue;
    const mount = profile === "cookie_banner" ? body.querySelector("[data-cookie-gpt-slot]")
      : profile === "footer" ? body.querySelector("[data-footer-gpt-slot]") : body;
    if (!mount) continue;
    const existing=article.querySelector('[data-gpt-card-open]')?.closest('.guru-gpt-card-bar');
    if(existing){if(existing.parentElement!==mount)mount.prepend(existing);continue;}
    const bar=document.createElement('div');bar.className='guru-gpt-card-bar';
    const legal = GATE1_LEGAL_EDITOR[profile];
    if (legal) bar.dataset.gptLegalBar = "";
    bar.innerHTML=`<button type="button" class="btn secondary" data-gpt-card-open="${profile}">${profile==='product'?'ИИ · тексты карточки':'ИИ'}</button>`;
    if (profile !== "footer") {
      const caption = document.createElement("span");
      caption.textContent = legal ? "Черновик по данным компании"
        : profile === "product" ? "Досье продукта: основа Gate 0, факты, спрос и конкуренты. Каждый текст проверяет редактор"
        : profile === "blog_hub" ? "Тексты страницы блога по данным компании"
        : "Тексты доставки, оплаты, возврата и гарантий по данным компании";
      bar.append(caption);
    }
    mount.prepend(bar);
    const subject = guruGptCardSubject(profile);
    if (subject && guruGptCardReview(subject.id)?.draftV3) {
      const session = guruGptCardSessions.get(state)?.get(subject.id);
      guruGptDraftBarV3(null, session || { profile, workspace: state, projectId: activeProjectId, productId: subject.id });
    }
  }
}

let guruGptCardEnsureQueued = false;
new MutationObserver(() => {
  if (guruGptCardEnsureQueued) return;
  guruGptCardEnsureQueued = true;
  requestAnimationFrame(() => { guruGptCardEnsureQueued = false; if(guruGptCardState&&!guruGptCardCurrent(guruGptCardState))guruGptCardLeave(guruGptCardState); guruGptCardEnsureButton(); guruGptCardDecorate(); });
}).observe(document.getElementById("contentArea") || document.body, { childList: true, subtree: true });

/* Отметка «Заполнено GPT» в заголовке раздела карточки: в разделе есть поле,
   текст которого записал GPT и который с тех пор не правили. */
function guruGptCardDecorate() {
  for(const profile of guruGptCardProfiles()){
  const article = guruGptCardArticle(profile);
  if (!article) continue;
  const fields = guruGptCardFields(article);
  const marks = fields.length ? guruGptCardRowRef(fields[0])?.row.guruGptFilledV1 || {} : {};
  const filled = new Set(fields.filter((field) => field.value.trim() && marks[field.id] === field.value).map((field) => field.section));
  for (const section of article.querySelectorAll("[data-v22-site-section]")) {
    const summary = section.querySelector(":scope > summary") || section.querySelector("summary");
    if (!summary) continue;
    const pill = summary.querySelector("[data-guru-gpt-status]");
    const want = filled.has(section.dataset.v22SiteSection);
    if (want && !pill) summary.insertAdjacentHTML("beforeend", GURU_GPT_FILL_STATUS_HTML);
    if (!want && pill) pill.remove();
  }
  }
}

document.addEventListener("input", (event) => {
  if (!event.target?.closest?.("#contentArea [data-v22-site-section]")) return;
  queueMicrotask(guruGptCardDecorate);
});

const GURU_CATEGORY_AI_FACT_FIELDS_V1 = {
  segments: "Сегмент", jtbd: "Задача клиента", usp: "УТП", offers: "Оффер",
  positioning: "Позиционирование", product_description: "Утверждённое описание",
};

function guruCategoryAiSourcesV1(product) {
  const records = (state.project?.gate0ScopedValuesV194 || [])
    .filter(record => record?.scope === "product" && record.product_id === product.id &&
      !record.archived_at && record.confirmation_status === "confirmed" &&
      Object.hasOwn(GURU_CATEGORY_AI_FACT_FIELDS_V1, record.field) && guruV185Text(record.value))
    .map(record => GURU_CATEGORY_AI_FACT_FIELDS_V1[record.field] + ": " + guruV185Text(record.value));
  const answers = (guruAiStore(false)?.facts || [])
    .filter(fact => fact?.product_id === product.id && guruGptDeliveryKnownAnswerV2(fact.answer))
    .map(fact => [guruV185Text(fact.question), guruV185Text(fact.answer)].filter(Boolean).join(" · "));
  return [
    { source: "verified.product.passport", value: guruV185Text(guruAiPassportProductFacts(product).description) },
    { source: "verified.product.confirmed", value: records.join("\n") },
    { source: "verified.product.answers", value: answers.join("\n") },
  ].filter(source => source.value);
}

guruAiFieldAdaptersV1.set("category-description", {
  gateId: "gate-1",
  label: "Описание товара в коллекции",
  resolve(session) {
    const row = findCard("card-22")?.pageRows?.find(row => row.id === session.rowId);
    if (!row?.categoryId || ["not_needed", "undecided"].includes(row.pageNeeded) ||
        v22SectionMode(row, { key: "catalog_filters" }) === "not_needed") return null;
    const current = guruCategoryProductsV510(row).find(item => item.id === session.productId);
    const product = guruV194Product(session.productId, state);
    const input = document.getElementById(guruCategoryProductDescriptionIdV6(row, session.productId));
    if (!current || current.description || !product || !input || input.disabled || input.readOnly) return null;
    const fieldId = "category-product-description";
    const sources = guruCategoryAiSourcesV1(product);
    const allowed = new Map(sources.map(source => [source.source, source.value]));
    const company = Object.fromEntries(guruPassportCompanyFacts()
      .filter(fact => ["name", "niche", "description"].includes(fact.key) && guruV185Text(fact.value))
      .map(({ label, value }) => [label, value]));
    return {
      fieldId, title: current.name,
      missingFacts: sources.length ? "" : "Добавьте подтверждённые сведения о товаре в Gate 0.",
      acceptEvidence: evidence => evidence.every(item => {
        const quote = guruV185Text(item?.quote).replace(/\s+/g, " ");
        return quote && allowed.get(item.source_id)?.replace(/\s+/g, " ").includes(quote);
      }),
      body: {
        mode: "product_card", phase: "draft", action: "fill",
        product: { ...guruGptCardProduct(product), id: product.id },
        strategy: { source: "Подтверждённые сведения Gate 0", company, product: { name: product.name } },
        fulfilment: { sources },
        context: [{ label: "Коллекция", value: String(row.name || "") }],
        instruction: "Напиши описание одного товара для списка коллекции. Котлер: определи сегмент и подтверждённое отличие. Джобс: выбери одну задачу клиента. Юнг: соблюдай тон бренда из strategy.company, при его отсутствии пиши нейтрально. Бернейс: используй только подтверждённый сценарий выбора или подарка. Не называй методологии в тексте. Для фактов и evidence используй только источники verified.product.*. При отсутствии фактов верни пустой текст и перечисли недостающие сведения.",
        targets: [{ id: fieldId, label: "Описание товара в коллекции", block: "Товары · список",
          hint: "Одно-два коротких предложения на основе проверенных сведений о данном товаре.",
          limits: { words_max: 55 }, current: "", needs_facts: true }],
      },
      write(value) {
        input.value = value;
        input.dispatchEvent(new Event("input", { bubbles: true }));
        input.dispatchEvent(new Event("change", { bubbles: true }));
        return row.contextFields?.catalogProductCardsV516?.[product.id]?.description === value;
      },
    };
  },
});

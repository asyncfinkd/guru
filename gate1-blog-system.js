/* ================================================================
   Gate 4 · Блог как система (хранилище v304 сохранено).

   Это отдельная модель планирования блога. Она не добавляет карточки в
   данные статей и не меняет ID card-25 или данные других Gate.
   Компания хранит архитектуру хаба и карточки статей; product_links[]
   связывает одну статью с несколькими product_id и хранит статус связи.
   ================================================================ */

const GATE1_BLOG_SYSTEM_V304 = "gate1-blog-system-v304";
const GATE1_BLOG_STATUSES_V304 = [
  ["not_started", "Не начато"],
  ["in_progress", "В работе"],
  ["ready", "Готово"],
  ["published", "Опубликовано"],
];

function gate1BlogTextV304(value) {
  return String(value ?? "").trim();
}

function gate1BlogIdV304(prefix) {
  return typeof makeId === "function"
    ? makeId(prefix)
    : `${prefix}-${Date.now()}-${Math.random().toString(16).slice(2)}`;
}

function gate1BlogStoreV304(workspace = state, readOnly = false) {
  if (readOnly) workspace = { gate1BlogV304: structuredClone(workspace?.gate1BlogV304 || {}) };
  if (!workspace || typeof workspace !== "object") return null;
  const store = workspace.gate1BlogV304 && typeof workspace.gate1BlogV304 === "object"
    ? workspace.gate1BlogV304
    : {};
  workspace.gate1BlogV304 = store;
  store.version = GATE1_BLOG_SYSTEM_V304;
  store.hub = store.hub && typeof store.hub === "object" ? store.hub : {};
  store.hub.title = gate1BlogTextV304(store.hub.title) || "Блог";
  store.hub.path = gate1BlogTextV304(store.hub.path) || "/blog";
  store.hub.description = String(store.hub.description || "");
  store.articles = Array.isArray(store.articles) ? store.articles : [];
  store.articles = store.articles.map((article, index) => {
    const normalized = article && typeof article === "object" ? article : {};
    normalized.id = gate1BlogTextV304(normalized.id) || `gate1-blog-article-legacy-${index}`;
    normalized.title = String(normalized.title || "");
    normalized.summary = String(normalized.summary || "");
    normalized.publication_date = String(normalized.publication_date || "");
    normalized.updated_date = String(normalized.updated_date || "");
    normalized.reading_minutes = String(normalized.reading_minutes || "");
    normalized.toc = Array.isArray(normalized.toc) && normalized.toc.length
      ? normalized.toc.map((entry, index) => ({
          ...entry, id: gate1BlogTextV304(entry?.id) || `${normalized.id}-toc-${index}`,
          title: String(entry?.title || ""),
        }))
      : [{ id: `${normalized.id}-toc-0`, title: "" }];
    normalized.faq = Array.isArray(normalized.faq) && normalized.faq.length
      ? normalized.faq.map((entry, index) => ({
          ...entry, id: gate1BlogTextV304(entry?.id) || `${normalized.id}-faq-${index}`,
          question: String(entry?.question || ""),
          answer: String(entry?.answer || ""),
        }))
      : [{ id: `${normalized.id}-faq-0`, question: "", answer: "" }];
    normalized.author = normalized.author && typeof normalized.author === "object"
      ? normalized.author
      : {};
    normalized.author.name = String(normalized.author.name || "");
    normalized.author.role = String(normalized.author.role || "");
    normalized.author.credentials = String(normalized.author.credentials || "");
    normalized.author.social_url = String(normalized.author.social_url || "");
    const seenProducts = new Set();
    normalized.product_links = (Array.isArray(normalized.product_links)
      ? normalized.product_links
      : []).reduce((links, link) => {
        const productId = gate1BlogTextV304(link?.product_id);
        if (!productId || seenProducts.has(productId)) return links;
        seenProducts.add(productId);
        const status = GATE1_BLOG_STATUSES_V304.some(([key]) => key === link?.status)
          ? link.status
          : "not_started";
        links.push({ ...link, product_id: productId, status });
        return links;
      }, []);
    return normalized;
  });
  return store;
}

function gate1BlogNewArticleV304() {
  return {
    id: gate1BlogIdV304("gate1-blog-article"),
    title: "",
    summary: "",
    publication_date: "",
    updated_date: "",
    reading_minutes: "",
    toc: [{ id: gate1BlogIdV304("gate1-blog-toc"), title: "" }],
    faq: [{ id: gate1BlogIdV304("gate1-blog-faq"), question: "", answer: "" }],
    author: { name: "", role: "", credentials: "", social_url: "" },
    product_links: [],
  };
}

function gate1BlogArticleV304(articleId) {
  return gate1BlogStoreV304(state)?.articles.find(
    (article) => article.id === gate1BlogTextV304(articleId),
  ) || null;
}

function gate1BlogStatusLabelV304(status) {
  return GATE1_BLOG_STATUSES_V304.find(([key]) => key === status)?.[1] || "Не начато";
}

function gate1BlogArticleReadyV304(article) {
  const check = (value, key, label, extra = "") => guruReadinessValue(gate1BlogTextV304(value), {
    selector: `[data-gate1-blog-article-id-v304="${CSS.escape(article.id)}"][${key}]${extra}`,
    label: `${article.title || "Статья"}: ${label}`,
  });
  const values = [
    check(article?.title, 'data-gate1-blog-article-field-v304="title"', "Заголовок"),
    check(article?.summary, 'data-gate1-blog-article-field-v304="summary"', "Краткое описание для списка хаба"),
    check(article?.publication_date, 'data-gate1-blog-article-field-v304="publication_date"', "Дата публикации"),
    check(article?.reading_minutes, 'data-gate1-blog-article-field-v304="reading_minutes"', "Время чтения, мин."),
    article?.toc?.some((entry) => gate1BlogTextV304(entry.title)) ||
      check("", 'data-gate1-blog-toc-index-v304="0"', "Оглавление"),
    article?.faq?.some((entry) => gate1BlogTextV304(entry.question) && gate1BlogTextV304(entry.answer)) ||
      [check(article?.faq?.[0]?.question, 'data-gate1-blog-faq-field-v304="question"', "FAQ: Вопрос", '[data-gate1-blog-faq-index-v304="0"]'),
        check(article?.faq?.[0]?.answer, 'data-gate1-blog-faq-field-v304="answer"', "FAQ: Ответ", '[data-gate1-blog-faq-index-v304="0"]')].every(Boolean),
    check(article?.author?.name, 'data-gate1-blog-author-field-v304="name"', "Имя"),
    check(article?.author?.role, 'data-gate1-blog-author-field-v304="role"', "Должность"),
  ];
  return values.every(Boolean);
}

function gate1BlogCompanyStatusV304(store) {
  if (!store?.articles.length) return "not_started";
  return store.articles.map(gate1BlogArticleReadyV304).every(Boolean) ? "ready" : "in_progress";
}

function gate1BlogProductStatusV304(articles, productId) {
  const statuses = articles
    .map((article) => article.product_links.find((link) => link.product_id === productId)?.status)
    .filter(Boolean);
  if (!statuses.length) {
    guruReadinessValue(false, { selector: '[data-gate1-blog-link-select-v304]', label: "Статьи для продукта: выберите существующую статью" });
    return "not_started";
  }
  return statuses.every((status) => status === "ready" || status === "published")
    ? "ready"
    : "in_progress";
}

function gate1BlogAccordionV304(scope) {
  const key = `gate1-blog-v304-${scope}`;
  const subblocks = getGate1AccordionState().subblocks;
  if (!Object.prototype.hasOwnProperty.call(subblocks, key)) subblocks[key] = true;
  return { key, open: Boolean(subblocks[key]) };
}

function gate1BlogSectionV304(scope, title, note, status, body) {
  const section = document.createElement("details");
  section.className = "g1-section gate1-blog-section-v304 is-open";
  section.open = true;
  section.dataset.gate4BlogScope = scope;
  // Preserve disclosure preferences from the blog's former position in the content plan.
  if (scope === "company")
    section.dataset.uiKeeperKey = `g4:platform:${state?.project?.id || ""}:company::smm/div.g4-platform-body-v1.g2sb-body:0/details.g1-section.gate1-blog-section-v304:0`;
  section.dataset[`gate1Blog${scope === "company" ? "Company" : "Product"}V304`] = "1";
  section.innerHTML = `<summary class="g1-section-header">
    <span class="g1-section-left">
      <span class="g1-section-title">${escapeHtml(title)}</span>
      <span class="g1-section-progress">${escapeHtml(note)}</span>
    </span>
    <span class="status-pill status-${escapeAttr(status)}">${escapeHtml(STATUS_LABELS[status] || status)}</span>
    <span class="gate4-blog-disclosure" aria-hidden="true"></span>
  </summary>
  <div class="g1-section-body gate1-blog-body-v304">${body}</div>`;
  return section;
}

// Gate 4 owns the editor location. The existing storage key and product links
// stay unchanged, so moving the workspace requires no data migration.
function gate4BlogHtmlV304(scope, product = null) {
  if (scope === "product" && !product?.id) return "";
  const store = gate1BlogStoreV304(state, true);
  const linked = product ? store.articles.filter(article =>
    article.product_links.some(link => link.product_id === product.id)) : [];
  const block = gate1BlogSectionV304(scope,
    scope === "company" ? "Блог · Компания" : "Блог · Продукт/Услуга",
    scope === "company" ? `${store.articles.length} статей · архитектура хаба и шаблон`
      : `${product.name} · ${linked.length} связанных статей`,
    scope === "company" ? gate1BlogCompanyStatusV304(store)
      : gate1BlogProductStatusV304(store.articles, product.id),
    scope === "company" ? gate1BlogCompanyHtmlV304(store)
      : gate1BlogProductHtmlV304(store, product));
  if (scope === "product" && typeof gate1SeoGuideBlogProductV307 === "function") {
    const host = document.createElement("div");
    host.append(block);
    gate1SeoGuideBlogProductV307(host);
  }
  return block.outerHTML;
}

function gate1BlogProductsV304() {
  const products = state?.project?.catalogItemsV189;
  return Array.isArray(products)
    ? products.filter((product) => gate1BlogTextV304(product?.id) && gate1BlogTextV304(product?.name))
    : [];
}

function gate1BlogSelectedProductV304() {
  const productId = gate1BlogTextV304(
    state?.project?.gate0ScopeUiV194?.selectedProductId,
  );
  return gate1BlogProductsV304().find((product) => product.id === productId) || null;
}

function gate1BlogLiveValuesV304(field, product) {
  const records = Array.isArray(state?.project?.gate0ScopedValuesV194)
    ? state.project.gate0ScopedValuesV194
    : [];
  const categoryId = megaPlatformProductCategoryId(product, state);
  const valuesAt = (scope) => records.filter((record) => {
    if (record?.field !== field || record?.scope !== scope) return false;
    if (field === "segments" && scope === "project" && record.archived_at) return false;
    if (scope === "product") return record.product_id === product.id;
    if (scope === "category") return Boolean(categoryId) && record.category_id === categoryId;
    return scope === "project";
  }).map((record) => gate1BlogTextV304(record.value)).filter(Boolean);
  return valuesAt("product").length
    ? valuesAt("product")
    : valuesAt("category").length
      ? valuesAt("category")
      : valuesAt("project");
}

function gate1BlogHubRowsV304(articles) {
  if (!articles.length)
    return '<div class="gate1-blog-empty-v304">Статей пока нет. После добавления здесь появится будущий список хаба.</div>';
  return `<div class="gate1-blog-hub-table-v304">
    <div class="gate1-blog-hub-row-v304 is-head"><span>Дата публикации</span><span>Название</span><span>Краткое описание</span></div>
    ${articles.map((article) => `<div class="gate1-blog-hub-row-v304" data-gate1-blog-hub-article-v304="${escapeAttr(article.id)}">
      <span>${escapeHtml(article.publication_date || "Не задана")}</span>
      <strong>${escapeHtml(article.title || "Без названия")}</strong>
      <span>${escapeHtml(article.summary || "Описание пока не заполнено")}</span>
    </div>`).join("")}
  </div>`;
}

function gate1BlogProductChecklistV304(article, products) {
  if (!products.length)
    return '<div class="gate1-blog-empty-v304">Сначала добавьте товары или услуги в единый каталог.</div>';
  const linked = new Set(article.product_links.map((link) => link.product_id));
  return `<div class="gate1-blog-product-checklist-v304">
    ${products.map((product) => `<label>
      <input type="checkbox" data-gate1-blog-product-link-v304="${escapeAttr(product.id)}" data-gate1-blog-article-id-v304="${escapeAttr(article.id)}" ${linked.has(product.id) ? "checked" : ""}>
      <span>${escapeHtml(product.name || "Товар")}</span>
    </label>`).join("")}
  </div>`;
}

function gate1BlogArticleEditorV304(article,index,products){return guruBlogModelV1({kind:'planned',id:article.id,data:article},false);}

function gate1BlogCompanyHtmlV304(store){
  const products=gate1BlogProductsV304(),card=state.gates?.find(g=>g.id==='gate-1')?.cards?.find(c=>c.id==='card-25');
  return `<section class="gate1-blog-panel-v304"><div class="gate1-blog-panel-head-v304"><div><strong>Статьи блога</strong><span>Главная страница блога настраивается в Gate 1. Здесь — содержимое отдельных статей.</span></div><button type="button" class="small-btn add-inline-btn" data-gate1-blog-create-v304>+ Добавить статью</button></div>
    <div class="gate1-blog-article-list-v304">${store.articles.map((article,index)=>gate1BlogArticleEditorV304(article,index,products)).join('')}${(card?.pageRows||[]).slice(1).map(row=>guruBlogModelV1({kind:'page',id:row.id,data:row,card},false)).join('')}${!store.articles.length&&!(card?.pageRows?.length>1)?'<p class="gate1-blog-empty-v304">Добавьте статью, чтобы начать редактирование прямо в макете.</p>':''}</div></section>`;
}

function gate1BlogLiveContextV304(product) {
  if (!product) return "";
  const fields = [
    ["jtbd", "JTBD"],
    ["segments", "Сегмент"],
    ["positioning", "Позиционирование"],
    ["usp", "УТП"],
  ];
  const rows = fields.map(([field, label]) => {
    const values = gate1BlogLiveValuesV304(field, product);
    return values.length
      ? `<div><span>${escapeHtml(label)}</span><strong>${escapeHtml(values.join(" · "))}</strong></div>`
      : "";
  }).filter(Boolean);
  return `<section class="gate1-blog-context-v304"><div><strong>Живой контекст выбранного товара</strong><small>Читается из существующих JTBD, сегментов и стратегии; повторного ввода нет.</small></div>${rows.length ? rows.join("") : '<div class="gate1-blog-empty-v304">Контекст товара пока не заполнен в исходных данных.</div>'}</section>`;
}

function gate1BlogStatusOptionsV304(current) {
  return GATE1_BLOG_STATUSES_V304.map(([key, label]) =>
    `<option value="${escapeAttr(key)}" ${key === current ? "selected" : ""}>${escapeHtml(label)}</option>`,
  ).join("");
}

function gate1BlogProductHtmlV304(store, product) {
  if (!product)
    return '<div class="gate1-blog-empty-v304">Выберите категорию и товар в общем селекторе выше.</div>';
  const linkedArticles = store.articles.filter((article) =>
    article.product_links.some((link) => link.product_id === product.id),
  );
  const available = store.articles.filter((article) =>
    !article.product_links.some((link) => link.product_id === product.id),
  );
  return `${gate1BlogLiveContextV304(product)}
    <section class="gate1-blog-panel-v304">
      <div class="gate1-blog-panel-head-v304"><div><strong>Статьи для «${escapeHtml(product.name || "Товар") }»</strong><span>Связь хранится по product_id; одна статья может относиться к нескольким товарам.</span></div></div>
      <div class="gate1-blog-link-picker-v304">
        <select class="g1-input" data-gate1-blog-link-select-v304>
          <option value="">${available.length ? "Выберите существующую статью" : "Все статьи уже привязаны"}</option>
          ${available.map((article) => `<option value="${escapeAttr(article.id)}">${escapeHtml(article.title || "Без названия")}</option>`).join("")}
        </select>
        <button type="button" class="small-btn" data-gate1-blog-link-selected-v304="${escapeAttr(product.id)}" ${available.length ? "" : "disabled"}>Привязать статью</button>
      </div>
      <div class="gate1-blog-linked-list-v304">${linkedArticles.length
        ? linkedArticles.map((article) => {
            const link = article.product_links.find((entry) => entry.product_id === product.id);
            return `<article data-gate1-blog-linked-article-v304="${escapeAttr(article.id)}">
              <div><span>${escapeHtml(article.publication_date || "Дата не задана")} · ${escapeHtml(article.reading_minutes ? `${article.reading_minutes} мин.` : "время не задано")}</span><strong>${escapeHtml(article.title || "Без названия")}</strong><p>${escapeHtml(article.summary || "Краткое описание пока не заполнено")}</p></div>
              <label><span>Статус</span><select class="g1-input status-${escapeAttr(link.status)}" data-gate1-blog-link-status-v304 data-gate1-blog-article-id-v304="${escapeAttr(article.id)}" data-gate1-blog-product-id-v304="${escapeAttr(product.id)}">${gate1BlogStatusOptionsV304(link.status)}</select></label>
            </article>`;
          }).join("")
        : '<div class="gate1-blog-empty-v304">К выбранному товару пока не привязана ни одна статья.</div>'}</div>
    </section>`;
}

function gate1BlogFindDividerV304(root, title) {
  if (typeof gate1SeoFindDividerV298 === "function")
    return gate1SeoFindDividerV298(root, title);
  return [...root.querySelectorAll(":scope > .gate0-section-heading")].find(
    (node) => node.querySelector(".gate0-section-heading-title")?.textContent?.trim() === title,
  ) || null;
}

// Gate 1 собирается несколькими независимыми проекциями. Упорядочиваем уже
// созданные DOM-узлы, не меняя gate.cards и сохранённые данные разделов.
function gate1BlogOrderProductSectionsV368(root) {
  const selector = root?.querySelector?.(
    ':scope > [data-guru-product-context="gate1-product-pages"]',
  );
  if (!selector) return;
  const gate = state?.gates?.find((item) => item.id === "gate-1");
  const landingKinds = new Map((gate?.cards || [])
    .map((card) => [card.id, gate1LandingCardKindV234(card)])
    .filter(([, kind]) => kind === "product" || kind === "service"));
  const landings = [...root.children]
    .filter((node) => node.matches("[data-card]") && landingKinds.has(node.dataset.card))
    .sort((a, b) => Number(landingKinds.get(a.dataset.card) === "product") -
      Number(landingKinds.get(b.dataset.card) === "product"));
  const section = (key) => root.querySelector(
    `:scope > .g1-section > [data-gate1-toggle-section="${key}"]`,
  )?.closest(".g1-section");
  const sequence = [
    ...landings,
    root.querySelector(':scope > [data-g1-seo-central-v298="product"]'),
    section("pain_jtbd_offer"),
    root.querySelector(":scope > .project-comparison-product-v309"),
    section("unit_economics"),
  ];
  let anchor = selector;
  sequence.filter((node) => node && node.parentElement === root).forEach((node) => {
    anchor.insertAdjacentElement("afterend", node);
    anchor = node;
  });
}

function gate1BlogInjectV304() {
  if (activeGateId !== "gate-1") return;
  gate1BlogOrderProductSectionsV368(els.contentArea?.querySelector?.(".g1-redesign"));
}

function gate1BlogRefreshV304() {
  if (activeGateId !== "gate-4") return;
  const product = g4ProductPickSelected(state);
  els.contentArea.querySelectorAll("[data-gate4-blog-scope]").forEach(block => {
    const template = document.createElement("template");
    template.innerHTML = gate4BlogHtmlV304(block.dataset.gate4BlogScope, product);
    const next = template.content.firstElementChild;
    if (next) { next.open = block.open; block.replaceWith(next); }
  });
  // Click actions (create/link/remove) do not emit an input event. Publish the
  // same readiness update as normal editing, without rebuilding Gate 4.
  nowGuideScheduleGate12Refresh({ target: els.contentArea });
  g4CompanyPromotionScheduleProgress();
}

const __gate1BlogPrevRenderV304 = renderGate1Accordion;
renderGate1Accordion = function (gate, cards) {
  const result = __gate1BlogPrevRenderV304.apply(this, arguments);
  gate1BlogInjectV304();
  return result;
};

document.addEventListener("click", (event) => {
  const create = event.target?.closest?.("[data-gate1-blog-create-v304]");
  const addToc = event.target?.closest?.("[data-gate1-blog-add-toc-v304]");
  const removeToc = event.target?.closest?.("[data-gate1-blog-remove-toc-v304]");
  const addFaq = event.target?.closest?.("[data-gate1-blog-add-faq-v304]");
  const removeFaq = event.target?.closest?.("[data-gate1-blog-remove-faq-v304]");
  const linkSelected = event.target?.closest?.("[data-gate1-blog-link-selected-v304]");
  if (!create && !addToc && !removeToc && !addFaq && !removeFaq && !linkSelected) return;
  const store = gate1BlogStoreV304(state);
  if (create) store.articles.push(gate1BlogNewArticleV304());
  if (addToc) gate1BlogArticleV304(addToc.dataset.gate1BlogAddTocV304)?.toc.push({
    id: gate1BlogIdV304("gate1-blog-toc"),
    title: "",
  });
  if (removeToc) {
    const article = gate1BlogArticleV304(removeToc.dataset.gate1BlogRemoveTocV304);
    if (article?.toc.length > 1) article.toc.splice(Number(removeToc.dataset.gate1BlogIndexV304), 1);
  }
  if (addFaq) gate1BlogArticleV304(addFaq.dataset.gate1BlogAddFaqV304)?.faq.push({
    id: gate1BlogIdV304("gate1-blog-faq"),
    question: "",
    answer: "",
  });
  if (removeFaq) {
    const article = gate1BlogArticleV304(removeFaq.dataset.gate1BlogRemoveFaqV304);
    if (article?.faq.length > 1) article.faq.splice(Number(removeFaq.dataset.gate1BlogIndexV304), 1);
  }
  if (linkSelected) {
    const select = linkSelected.closest(".gate1-blog-link-picker-v304")
      ?.querySelector("[data-gate1-blog-link-select-v304]");
    const article = gate1BlogArticleV304(select?.value);
    const productId = linkSelected.dataset.gate1BlogLinkSelectedV304;
    if (article && productId && !article.product_links.some((link) => link.product_id === productId))
      article.product_links.push({ product_id: productId, status: "not_started" });
  }
  flashSaving();
  gate1BlogRefreshV304();
  if (create?.closest('[data-gate4-blog-scope="company"]')) g4SmmPlanningRefreshV322();
});

document.addEventListener("input", (event) => {
  const hub = event.target?.closest?.("[data-gate1-blog-hub-field-v304]");
  const articleField = event.target?.closest?.("[data-gate1-blog-article-field-v304]");
  const authorField = event.target?.closest?.("[data-gate1-blog-author-field-v304]");
  const tocField = event.target?.closest?.("[data-gate1-blog-toc-index-v304]");
  const faqField = event.target?.closest?.("[data-gate1-blog-faq-field-v304]");
  if (!hub && !articleField && !authorField && !tocField && !faqField) return;
  if (hub) gate1BlogStoreV304(state).hub[hub.dataset.gate1BlogHubFieldV304] = hub.value;
  const target = articleField || authorField || tocField || faqField;
  const article = target ? gate1BlogArticleV304(target.dataset.gate1BlogArticleIdV304) : null;
  if (articleField && article)
    article[articleField.dataset.gate1BlogArticleFieldV304] = articleField.value;
  if (authorField && article)
    article.author[authorField.dataset.gate1BlogAuthorFieldV304] = authorField.value;
  if (tocField && article?.toc[Number(tocField.dataset.gate1BlogTocIndexV304)])
    article.toc[Number(tocField.dataset.gate1BlogTocIndexV304)].title = tocField.value;
  if (faqField && article?.faq[Number(faqField.dataset.gate1BlogFaqIndexV304)])
    article.faq[Number(faqField.dataset.gate1BlogFaqIndexV304)][faqField.dataset.gate1BlogFaqFieldV304] = faqField.value;
  flashSaving();
});

document.addEventListener("change", (event) => {
  const productLink = event.target?.closest?.("[data-gate1-blog-product-link-v304]");
  const statusSelect = event.target?.closest?.("[data-gate1-blog-link-status-v304]");
  if (!productLink && !statusSelect) return;
  const target = productLink || statusSelect;
  const article = gate1BlogArticleV304(target.dataset.gate1BlogArticleIdV304);
  if (!article) return;
  if (productLink) {
    const productId = productLink.dataset.gate1BlogProductLinkV304;
    const index = article.product_links.findIndex((link) => link.product_id === productId);
    if (productLink.checked && index < 0)
      article.product_links.push({ product_id: productId, status: "not_started" });
    if (!productLink.checked && index >= 0) article.product_links.splice(index, 1);
  }
  if (statusSelect) {
    const link = article.product_links.find(
      (entry) => entry.product_id === statusSelect.dataset.gate1BlogProductIdV304,
    );
    if (link && GATE1_BLOG_STATUSES_V304.some(([key]) => key === statusSelect.value))
      link.status = statusSelect.value;
  }
  flashSaving();
  gate1BlogRefreshV304();
});

if (activeGateId === "gate-1") gate1BlogInjectV304();

// Blog uses the same inline page components as Home/Catalog. Adapters reference
// existing records; rendering never migrates, merges or copies authored content.
function guruBlogResolveV1(kind,id,workspace=state){
  if(kind==='planned'){const data=workspace.gate1BlogV304?.articles?.find(a=>a.id===id);return data?{kind,id,data}:null;}
  const card=workspace.gates?.find(g=>g.id==='gate-1')?.cards?.find(c=>c.id==='card-25'),data=card?.pageRows?.find(r=>r.id===id);
  return data?{kind,id,data,card}:null;
}
function guruBlogPathsV1(entry){return entry.kind==='planned'?{title:'title',summary:'summary',lead:'introduction',body:['body','body_text','content'].find(k=>typeof entry.data[k]==='string')||'body',cover:'cover_url',alt:'cover_alt',caption:'cover_caption',ratio:'cover_ratio',author:'author.name',role:'author.role',credentials:'author.credentials',social:'author.social_url',date:'publication_date',updated:'updated_date',minutes:'reading_minutes',crumbs:'breadcrumbs',toc:'toc',faq:'faq',cta:'cta_text',ctaUrl:'cta_url',seoTitle:'seo_title',seoDescription:'seo_description',url:'public_url'}:
  {title:'h1',summary:'contextFields.blogSummary',lead:'contextFields.blogLead',body:'contextFields.blogBodyStructure',cover:'contextFields.blogCover',alt:'contextFields.blogCoverAlt',caption:'contextFields.blogCoverCaption',ratio:'contextFields.blogCoverRatio',author:'contextFields.blogAuthorName',role:'contextFields.blogAuthorRole',credentials:'contextFields.blogAuthorCredentials',social:'contextFields.blogAuthorUrl',date:'contextFields.blogDate',updated:'contextFields.blogUpdated',minutes:'contextFields.blogReadingMinutes',crumbs:'contextFields.blogBreadcrumbs',toc:'contextFields.blogToc',faq:'contextFields.blogFaq',cta:'contextFields.blogBottomCta',ctaUrl:'contextFields.blogBottomCtaUrl',seoTitle:'title',seoDescription:'description',url:'url'};}
function guruBlogGetV1(entry,path){return path.split('.').reduce((v,key)=>v?.[key],entry.data)??'';}
function guruBlogAllowedV1(entry,path){return entry.kind==='hub'&&/^contextFields\.blogHub(?:Method|IndexCode|Cover|Breadcrumbs|Rubrics|Navigation|FeedTitle|Dates|PageSize)V2$/.test(path)||Object.values(guruBlogPathsV1(entry)).includes(path)||entry.kind==='planned'&&/^(?:toc\.\d+\.title|faq\.\d+\.(?:question|answer))$/.test(path)||entry.kind==='page'&&/^contextFields\.blog(?:Meta|ProTips|Visuals|MidCta|Conclusion|AuthorCard|Related)$/.test(path);}
function guruBlogSetV1(entry,path,value){if(!guruBlogAllowedV1(entry,path))return false;const keys=path.split('.');let target=entry.data;for(const key of keys.slice(0,-1)){if(!target[key]||typeof target[key]!=='object')target[key]={};target=target[key];}target[keys.at(-1)]=value;return true;}
function guruBlogBlocksV1(entry){const value=entry.kind==='planned'?entry.data.visualBlocksV1:entry.data.contextFields?.blogBlocksV1;return Array.isArray(value)?value:[];}
function guruBlogBlocksWritableV1(entry){const value=entry.kind==='planned'?entry.data.visualBlocksV1:entry.data.contextFields?.blogBlocksV1;return value===undefined||Array.isArray(value);}
function guruBlogSafeLinkV1(raw){const value=String(raw||'').trim();if(/^#[\w-]+$/.test(value))return value;try{const u=new URL(value);return ['http:','https:'].includes(u.protocol)&&!u.username&&!u.password?u.href:''}catch{return '';}}
function guruBlogTextV1(text){return escapeHtml(String(text||'')).replace(/\[([^\]\n]+)\]\(([^)\s]+)\)/g,(_m,label,raw)=>{const href=guruBlogSafeLinkV1(raw.replaceAll('&amp;','&'));return href?`<a href="${escapeAttr(href)}" target="_blank" rel="noopener noreferrer">${label}</a>`:label;});}
function guruBlogBodyV1(raw){
  const text=String(raw||'');if(!text.trim())return '';
  if(/<(?:p|h[23]|figure|ul|ol|div|img)\b/i.test(text)&&typeof document!=='undefined'){
    const template=document.createElement('template');template.innerHTML=text;
    const walk=node=>{if(node.nodeType===3)return escapeHtml(node.textContent);if(node.nodeType!==1)return '';const tag=node.tagName.toLowerCase();if(['script','style','iframe','object','embed','svg','math','template','noscript'].includes(tag))return '';const body=[...node.childNodes].map(walk).join('');if(tag==='img'){const src=guruHubImageSrcV502(node.getAttribute('src'));return src?`<img src="${escapeAttr(src)}" alt="${escapeAttr(node.getAttribute('alt')||'')}" loading="lazy">`:'';}if(tag==='a'){const href=guruBlogSafeLinkV1(node.getAttribute('href'));return href?`<a href="${escapeAttr(href)}" target="_blank" rel="noopener noreferrer">${body}</a>`:body;}return ['p','h2','h3','ul','ol','li','figure','figcaption','blockquote','strong','em','br'].includes(tag)?`<${tag}>${body}${tag==='br'?'':`</${tag}>`}`:body;};
    return [...template.content.childNodes].map(walk).join('');
  }
  return text.split(/\n\s*\n/).map(part=>{const image=/^!\[([^\]]*)\]\((\S+?)(?:\s+"([^"]*)")?\)$/.exec(part.trim());if(image){const src=guruHubImageSrcV502(image[2]);return src?`<figure><img src="${escapeAttr(src)}" alt="${escapeAttr(image[1])}" loading="lazy">${image[3]?'<figcaption>'+escapeHtml(image[3])+'</figcaption>':''}</figure>`:'';}return part.split('\n').map(line=>{const h=/^(#{2,3})\s+(.+)$/.exec(line);return h?`<h${h[1].length}>${guruBlogTextV1(h[2])}</h${h[1].length}>`:`<p>${guruBlogTextV1(line)}</p>`;}).join('');}).join('');
}
function guruBlogDisplayV1(entry,path,value){
  const p=guruBlogPathsV1(entry);if(!value)return '';
  if(path===p.minutes)return value+' мин. чтения';
  if(path===p.date&&/^\d{4}-\d{2}-\d{2}$/.test(value)){const date=new Date(value+'T12:00:00');if(Number.isFinite(date.getTime())&&date.getFullYear()===Number(value.slice(0,4))&&date.getMonth()+1===Number(value.slice(5,7))&&date.getDate()===Number(value.slice(8,10)))return date.toLocaleDateString('ru-RU',{day:'numeric',month:'long',year:'numeric'});}
  return value;
}
function guruBlogFieldV1(entry,path,label,options={}){
  const value=String(guruBlogGetV1(entry,path)),attrs=`data-blog-field-v1="${escapeAttr(path)}"`;
  let legacy='';if(entry.kind==='planned'){if(['title','summary','publication_date','updated_date','reading_minutes'].includes(path))legacy=` data-gate1-blog-article-id-v304="${escapeAttr(entry.id)}" data-gate1-blog-article-field-v304="${path}"`;else if(/^toc\.\d+\.title$/.test(path))legacy=` data-gate1-blog-article-id-v304="${escapeAttr(entry.id)}" data-gate1-blog-toc-index-v304="${path.split('.')[1]}"`;else if(/^faq\.\d+\.(question|answer)$/.test(path))legacy=` data-gate1-blog-article-id-v304="${escapeAttr(entry.id)}" data-gate1-blog-faq-index-v304="${path.split('.')[1]}" data-gate1-blog-faq-field-v304="${path.split('.')[2]}"`;else if(path.startsWith('author.'))legacy=` data-gate1-blog-article-id-v304="${escapeAttr(entry.id)}" data-gate1-blog-author-field-v304="${path.slice(7)}"`;}
  const control=guruHubInlineFieldV507({id:'card-25'},0,path,value,label,'',{attrs:attrs+legacy,multiline:options.multiline!==false,rows:options.rows||1,placeholder:label});
  const valueView=`<span data-blog-value-v1="${escapeAttr(path)}" class="guru-blog-render-value-v1${value?'':' is-placeholder'}" ${value?'':'data-blog-placeholder-v1'}>${value?escapeHtml(guruBlogDisplayV1(entry,path,value)):escapeHtml(label)}</span>`;
  return entry.kind==='hub'?control+valueView:`<span class="guru-blog-field-v1">${control}${valueView}</span>`;
}
function guruBlogImageV1(entry,block=null){
  const paths=guruBlogPathsV1(entry),src=guruHubImageSrcV502(block?block.src:guruBlogGetV1(entry,paths.cover)),alt=block?.alt??guruBlogGetV1(entry,paths.alt),caption=block?.caption??guruBlogGetV1(entry,paths.caption),key=block?.id||'cover';
  return `<figure class="guru-blog-image-v1 ${block?'':'is-cover'}" data-blog-image-v1="${escapeAttr(key)}"><div data-blog-image-view-v1>${src?`<img src="${escapeAttr(src)}" alt="${escapeAttr(alt)}" loading="lazy">`:'<span class="guru-blog-image-empty-v1" data-blog-placeholder-v1>Добавить '+(block?'фотографию':'обложку')+'</span>'}</div><label class="guru-blog-image-upload-v1"><input type="file" accept="image/png,image/jpeg,image/webp,image/gif" data-blog-upload-v1="${escapeAttr(key)}" aria-label="Загрузить ${block?'фотографию':'обложку'}"><span>Выбрать изображение</span></label><figcaption>${block?guruBlogBlockFieldV1(block,'caption','Подпись к фотографии'):guruBlogFieldV1(entry,paths.caption,'Подпись к обложке')}</figcaption></figure>`;
}
function guruBlogBlockFieldV1(block,field,label){return `<span class="guru-blog-field-v1"><label class="guru-hub-inline-edit-v507"><textarea data-blog-block-id-v1="${escapeAttr(block.id)}" data-blog-block-field-v1="${field}" aria-label="${escapeAttr(label)}" placeholder="${escapeAttr(label)}" rows="1">${escapeHtml(block[field]||'')}</textarea></label><span class="guru-blog-render-value-v1${block[field]?'':' is-placeholder'}" data-blog-block-value-v1="${escapeAttr(block.id)}" data-blog-block-value-field-v1="${field}">${escapeHtml(block[field]||label)}</span></span>`;}
function guruBlogBlockHtmlV1(entry,block,index,count){
  const content=block.type==='image'?guruBlogImageV1(entry,block):['h2','h3','paragraph'].includes(block.type)?`<${block.type==='paragraph'?'p':block.type}>${guruBlogBlockFieldV1(block,'text',block.type==='paragraph'?'Текст абзаца':'Подзаголовок')}</${block.type==='paragraph'?'p':block.type}>`:`<p>${escapeHtml(block.text||'Сохранённый блок')}</p>`;
  return `<section data-blog-block-v1="${escapeAttr(block.id)}" class="guru-blog-block-v1"><div class="guru-blog-block-tools-v1"><button type="button" class="small-btn" data-blog-move-v1="${escapeAttr(block.id)}" data-blog-direction-v1="-1" ${index===0?'disabled':''} aria-label="Переместить блок вверх">↑</button><button type="button" class="small-btn" data-blog-move-v1="${escapeAttr(block.id)}" data-blog-direction-v1="1" ${index===count-1?'disabled':''} aria-label="Переместить блок вниз">↓</button><button type="button" class="small-btn" data-blog-remove-v1="${escapeAttr(block.id)}">Удалить блок</button></div>${content}</section>`;
}
function guruBlogMetadataV1(entry){
  const p=guruBlogPathsV1(entry),field=(path,label)=>`<label class="g1-field"><span>${label}</span><input class="g1-input" data-blog-field-v1="${escapeAttr(path)}" ${entry.kind==='planned'&&path==='updated_date'?'data-gate1-blog-article-id-v304="'+escapeAttr(entry.id)+'" data-gate1-blog-article-field-v304="updated_date"':entry.kind==='planned'&&path==='author.social_url'?'data-gate1-blog-article-id-v304="'+escapeAttr(entry.id)+'" data-gate1-blog-author-field-v304="social_url"':''} aria-label="${label}" value="${escapeAttr(guruBlogGetV1(entry,path))}"></label>`,blocks=guruBlogBlocksV1(entry);
  const legacy=entry.kind==='page'?['blogMeta','blogProTips','blogVisuals','blogMidCta','blogConclusion','blogAuthorCard','blogRelated'].filter(k=>guruBlogGetV1(entry,'contextFields.'+k)).map(k=>`<label class="g1-field"><span>Сохранённое поле ${k}</span><textarea data-blog-field-v1="contextFields.${k}">${escapeHtml(guruBlogGetV1(entry,'contextFields.'+k))}</textarea></label>`).join(''):'';
  return `<details class="guru-blog-metadata-v1"><summary>SEO, изображения и настройки</summary><div class="gate1-blog-fields-grid-v304">${field(p.seoTitle,'SEO Title')}${field(p.seoDescription,'SEO Description')}${field(p.url,'Публичный URL')}${field(p.cover,'URL обложки')}${field(p.alt,'ALT обложки')}${field(p.ratio,'Пропорции обложки: 16/9, 3/2, 4/3, 1/1')}${field(p.ctaUrl,'Ссылка CTA')}${field(p.updated,'Дата обновления')}${field(p.social,'Ссылка автора')}
    ${blocks.filter(b=>b.type==='image').map(b=>`<fieldset data-blog-image-settings-v1="${escapeAttr(b.id)}"><legend>Фотография ${blocks.indexOf(b)+1}</legend><label>URL<input data-blog-block-id-v1="${escapeAttr(b.id)}" data-blog-block-field-v1="src" value="${escapeAttr(b.src||'')}"></label><label>ALT<input data-blog-block-id-v1="${escapeAttr(b.id)}" data-blog-block-field-v1="alt" value="${escapeAttr(b.alt||'')}"></label></fieldset>`).join('')}
    <label class="g1-field gate1-blog-wide-v304"><span>Сохранённый основной текст (поддерживаются абзацы, ## и ###, ссылки и ![ALT](URL "Подпись"))</span><textarea rows="6" data-blog-field-v1="${escapeAttr(p.body)}">${escapeHtml(guruBlogGetV1(entry,p.body))}</textarea></label>${legacy}</div></details>`;
}
function guruBlogLegacyPageControlsV1(entry){
  if(entry.kind!=='page')return '';
  const index=entry.card.pageRows.findIndex(r=>r.id===entry.id),row=structuredClone(entry.data),card={...entry.card,blogArticleContextV2:true,pageRows:entry.card.pageRows.map((r,i)=>i===index?row:r)};
  return `<details class="guru-blog-legacy-v1"><summary>Сохранённые настройки статьи и проверка результата</summary>${__guruBlogPreviousRouteV1(card,row,index)}</details>`;
}
function guruBlogModelV1(entry,hub=false){
  if(hub)return guruBlogHubModelV2(entry);
  const p=guruBlogPathsV1(entry),field=(key,label,options)=>guruBlogFieldV1(entry,p[key],label,options),blocks=guruBlogBlocksV1(entry),ratio=String(guruBlogGetV1(entry,p.ratio));
  const byline=entry.kind==='page'&&guruBlogGetV1(entry,'contextFields.blogMeta')&&!guruBlogGetV1(entry,p.author)&&!guruBlogGetV1(entry,p.date)?`<p>${escapeHtml(guruBlogGetV1(entry,'contextFields.blogMeta'))}</p>`:`<div class="guru-blog-byline-v1"><span>${field('author','Имя автора')}</span><time>${field('date','Дата публикации')}</time><span>${field('minutes','Время чтения, мин.')}</span></div>`;
  const articles=hub?[...(state.gate1BlogV304?.articles||[]).map(data=>({kind:'planned',id:data.id,data})),...(entry.card?.pageRows||[]).slice(1).map(data=>({kind:'page',id:data.id,data,card:entry.card}))]:[];
  const cards=articles.map(a=>{const paths=guruBlogPathsV1(a),image=guruHubImageSrcV502(guruBlogGetV1(a,paths.cover));return `<article class="guru-blog-hub-card-v1">${image?`<img src="${escapeAttr(image)}" alt="${escapeAttr(guruBlogGetV1(a,paths.alt))}">`:'<span class="guru-blog-card-image-empty-v1" data-blog-placeholder-v1>Обложка статьи</span>'}<h2>${escapeHtml(guruBlogGetV1(a,paths.title)||a.data.name||'Заголовок статьи')}</h2><p>${escapeHtml(guruBlogGetV1(a,paths.summary)||guruBlogGetV1(a,paths.lead)||'Описание статьи не заполнено')}</p><button type="button" class="small-btn" data-blog-open-articles-v1 data-blog-entry-kind-v1="${a.kind}" data-blog-entry-id-v1="${escapeAttr(a.id)}">Открыть статью →</button></article>`;}).join('');
  const faq=entry.kind==='planned'?(entry.data.faq||[]).map((q,i)=>`<details class="guru-blog-faq-item-v1"><summary>${guruBlogFieldV1(entry,`faq.${i}.question`,'Вопрос')}</summary>${guruBlogFieldV1(entry,`faq.${i}.answer`,'Ответ',{rows:2})}<button type="button" class="small-btn guru-blog-structure-remove-v1" data-gate1-blog-remove-faq-v304="${escapeAttr(entry.id)}" data-gate1-blog-index-v304="${i}" ${entry.data.faq.length<=1?'disabled':''}>Удалить вопрос</button></details>`).join(''):guruBlogBodyV1(guruBlogGetV1(entry,p.faq));
  const toc=entry.kind==='planned'?`<ol>${(entry.data.toc||[]).map((t,i)=>`<li>${guruBlogFieldV1(entry,`toc.${i}.title`,'Раздел статьи')}<button type="button" class="small-btn guru-blog-structure-remove-v1" data-gate1-blog-remove-toc-v304="${escapeAttr(entry.id)}" data-gate1-blog-index-v304="${i}" ${entry.data.toc.length<=1?'disabled':''}>Удалить раздел</button></li>`).join('')}</ol>`:guruBlogFieldV1(entry,p.toc,'Оглавление',{rows:2});
  return `<article class="gate1-blog-article-editor-v304 guru-blog-model-v1" data-blog-model-v1 data-blog-source-v1="${entry.kind}" data-blog-id-v1="${escapeAttr(entry.id)}" data-blog-mode-v1="edit" data-blog-device-v1="desktop" ${entry.kind==='planned'?'data-gate1-blog-article-v304="'+escapeAttr(entry.id)+'" data-gate1-blog-hub-article-v304="'+escapeAttr(entry.id)+'"':''} ${hub?'data-blog-hub-v1':''}><div class="guru-blog-model-toolbar-v1"><strong>${hub?'Главная страница блога':escapeHtml(entry.data.title||entry.data.h1||entry.data.name||'Новая статья')}</strong><div><button type="button" class="small-btn" data-blog-mode-button-v1="edit" aria-pressed="true">Редактировать</button><button type="button" class="small-btn" data-blog-mode-button-v1="preview" aria-pressed="false">Предпросмотр</button><button type="button" class="small-btn" data-blog-device-button-v1="desktop" aria-pressed="true">Компьютер</button><button type="button" class="small-btn" data-blog-device-button-v1="mobile" aria-pressed="false">Мобильный</button></div></div><p class="guru-blog-model-note-v1">Модель шаблона GURU. Точное соответствие Tilda требует её шаблона и настроек. Предпросмотр не означает публикацию.</p><div class="guru-blog-viewport-v1"><div class="guru-hub-preview-page-v504 guru-blog-page-v1" style="--blog-cover-ratio:${['16/9','3/2','4/3','1/1'].includes(ratio)?ratio:'16/9'}"><nav class="guru-blog-breadcrumbs-v1" aria-label="Хлебные крошки">${field('crumbs',hub?'Главная → Блог':'Главная → Блог → Статья')}</nav><header><h1>${field('title',hub?'Главный заголовок блога':'Главный заголовок статьи',{rows:2})}</h1><p class="guru-blog-dek-v1">${field('summary',hub?'Описание блога':'Краткое описание статьи',{rows:2})}</p>${hub?'':byline}</header>${guruBlogImageV1(entry)}<div class="guru-blog-introduction-v1">${field('lead',hub?'Вступление блога':'Вступление к статье',{rows:3})}</div>${hub?`<div class="guru-blog-story-v1" data-blog-legacy-body-v1>${guruBlogBodyV1(guruBlogGetV1(entry,p.body))}</div><div class="guru-blog-hub-grid-v1">${cards||'<p data-blog-placeholder-v1>Карточки появятся после создания статей в Gate 3 → Компания → Инструменты компании → Блог.</p>'}</div>`:`<nav class="guru-blog-toc-v1" aria-label="Оглавление">${toc}</nav><div class="guru-blog-story-v1"><div data-blog-legacy-body-v1>${guruBlogBodyV1(guruBlogGetV1(entry,p.body))}</div>${entry.kind==='page'?'<aside class="guru-blog-protip-v1">'+guruBlogBodyV1(guruBlogGetV1(entry,'contextFields.blogProTips'))+'</aside>':''}<div data-blog-blocks-v1>${blocks.map((b,i)=>guruBlogBlockHtmlV1(entry,b,i,blocks.length)).join('')}</div><div class="guru-blog-add-v1">${['paragraph','h2','h3','image'].map(type=>`<button type="button" class="small-btn" data-blog-add-v1="${type}" ${guruBlogBlocksWritableV1(entry)?'':'disabled'}>${({paragraph:'+ Абзац',h2:'+ H2',h3:'+ H3',image:'+ Фотография'})[type]}</button>`).join('')}</div></div>${entry.kind==='page'?'<aside class="guru-blog-mid-cta-v1">'+guruBlogBodyV1(guruBlogGetV1(entry,'contextFields.blogMidCta'))+'</aside>':''}<section class="guru-blog-faq-v1" ${entry.kind==='page'?'data-blog-legacy-field-v1="contextFields.blogFaq"':''}>${faq}</section>${entry.kind==='page'?'<section>'+guruBlogBodyV1(guruBlogGetV1(entry,'contextFields.blogConclusion'))+'</section>':''}<aside class="guru-blog-author-v1">${field('author','Имя автора')}${field('role','Должность автора')}${field('credentials','Об авторе')}<span data-blog-social-view-v1>${guruBlogSafeLinkV1(guruBlogGetV1(entry,p.social))?'<a href="'+escapeAttr(guruBlogSafeLinkV1(guruBlogGetV1(entry,p.social)))+'" target="_blank" rel="noopener noreferrer">Страница автора ↗</a>':''}</span>${entry.kind==='page'?guruBlogBodyV1(guruBlogGetV1(entry,'contextFields.blogAuthorCard')):''}</aside>${entry.kind==='page'?'<nav aria-label="Читать далее">'+guruBlogBodyV1(guruBlogGetV1(entry,'contextFields.blogRelated'))+'</nav>':''}`}<section class="guru-hub-preview-cta-v504 guru-blog-cta-v1">${field('cta','Текст CTA / кнопки',{rows:1})}<span data-blog-cta-view-v1>${guruBlogSafeLinkV1(guruBlogGetV1(entry,p.ctaUrl))?'<a class="guru-blog-cta-link-v1" href="'+escapeAttr(guruBlogSafeLinkV1(guruBlogGetV1(entry,p.ctaUrl)))+'" target="_blank" rel="noopener noreferrer">Перейти →</a>':''}</span></section></div></div>${guruBlogMetadataV1(entry)}${hub?'':entry.kind==='planned'?`<div class="guru-blog-structure-actions-v1"><button type="button" class="small-btn" data-gate1-blog-add-toc-v304="${escapeAttr(entry.id)}">+ Раздел оглавления</button><button type="button" class="small-btn" data-gate1-blog-add-faq-v304="${escapeAttr(entry.id)}">+ Вопрос FAQ</button></div>`:''}${guruBlogLegacyPageControlsV1(entry)}${entry.kind==='planned'?'<section class="gate1-blog-links-v304"><strong>Связанные товары и услуги</strong>'+gate1BlogProductChecklistV304(entry.data,gate1BlogProductsV304())+'</section>':''}<p data-blog-error-v1 role="alert" hidden></p></article>`;
}
function guruBlogSaveV1(entry){
  if(entry.card){recalculateStatusForCard(entry.card);g1RefreshSectionBadges(entry.card);g1PointUpdateBadge(entry.card,{nav:false});}
  guruGateReadinessCache.delete('gate-1');guruGateReadinessCache.delete('gate-4');gate1ScheduleDurablePersist();flashSaving();nowGuideMarkWorkspaceChanged();nowGuideScheduleGate12Refresh({target:els.contentArea});
  g4CompanyPromotionScheduleProgress();
}
function guruBlogRefreshValuesV1(model,entry){
  for(const input of model.querySelectorAll('[data-blog-field-v1]'))if(input!==document.activeElement)input.value=String(guruBlogGetV1(entry,input.dataset.blogFieldV1));
  for(const span of model.querySelectorAll('[data-blog-value-v1]')){const value=String(guruBlogGetV1(entry,span.dataset.blogValueV1));span.textContent=guruBlogDisplayV1(entry,span.dataset.blogValueV1,value)||model.querySelector(`[data-blog-field-v1="${CSS.escape(span.dataset.blogValueV1)}"]`)?.getAttribute('placeholder')||'';span.classList.toggle('is-placeholder',!value);}
  for(const span of model.querySelectorAll('[data-blog-block-value-v1]')){const id=span.dataset.blogBlockValueV1,key=span.dataset.blogBlockValueFieldV1,block=guruBlogBlocksV1(entry).find(b=>b.id===id);if(block){span.textContent=block[key]||model.querySelector(`[data-blog-block-id-v1="${CSS.escape(id)}"][data-blog-block-field-v1="${key}"]`)?.getAttribute('placeholder')||'';span.classList.toggle('is-placeholder',!block[key]);}}
  for(const node of model.querySelectorAll('[data-blog-legacy-field-v1]'))node.innerHTML=guruBlogBodyV1(guruBlogGetV1(entry,node.dataset.blogLegacyFieldV1));
  const p=guruBlogPathsV1(entry),legacy=model.querySelector('[data-blog-legacy-body-v1]');if(legacy)legacy.innerHTML=guruBlogBodyV1(guruBlogGetV1(entry,p.body));
  for(const figure of model.querySelectorAll('[data-blog-image-v1]')){const block=figure.dataset.blogImageV1==='cover'?null:guruBlogBlocksV1(entry).find(b=>b.id===figure.dataset.blogImageV1);if(figure.dataset.blogImageV1!=='cover'&&!block)continue;const src=guruHubImageSrcV502(block?block.src:guruBlogGetV1(entry,p.cover)),alt=block?.alt??guruBlogGetV1(entry,p.alt);figure.querySelector('[data-blog-image-view-v1]').innerHTML=src?`<img src="${escapeAttr(src)}" alt="${escapeAttr(alt)}" loading="lazy">`:'<span class="guru-blog-image-empty-v1" data-blog-placeholder-v1>Добавить изображение</span>';}
  for(const [selector,path,label] of [['[data-blog-cta-view-v1]',p.ctaUrl,'Перейти →'],['[data-blog-social-view-v1]',p.social,'Страница автора ↗']]){const node=model.querySelector(selector),href=guruBlogSafeLinkV1(guruBlogGetV1(entry,path));if(node)node.innerHTML=href?`<a href="${escapeAttr(href)}" target="_blank" rel="noopener noreferrer">${label}</a>`:'';}
  const ratio=String(guruBlogGetV1(entry,p.ratio));model.querySelector('.guru-blog-page-v1')?.style.setProperty('--blog-cover-ratio',['16/9','3/2','4/3','1/1'].includes(ratio)?ratio:'16/9');
}
function guruBlogModelContextV1(control){const model=control.closest('[data-blog-model-v1]');return model?{model,entry:guruBlogResolveV1(model.dataset.blogSourceV1,model.dataset.blogIdV1)}:null;}
function guruBlogReplaceModelV1(model,entry){const mode=model.dataset.blogModeV1,device=model.dataset.blogDeviceV1,open=model.querySelector('.guru-blog-metadata-v1')?.open,template=document.createElement('template');const hub=model.hasAttribute('data-blog-hub-v1');template.innerHTML=hub?pageStructureCardHtml(entry.card,entry.data,0,false):guruBlogModelV1(entry,false);const next=hub?template.content.querySelector('[data-blog-hub-v1]'):template.content.firstElementChild;next.dataset.blogModeV1=mode;next.dataset.blogDeviceV1=device;if(next.querySelector('.guru-blog-metadata-v1'))next.querySelector('.guru-blog-metadata-v1').open=open;guruBlogHubRestoreDetailsV2(model,next);model.replaceWith(next);for(const b of next.querySelectorAll('[data-blog-mode-button-v1],[data-blog-device-button-v1]'))b.setAttribute('aria-pressed',String(b.dataset.blogModeButtonV1===mode||b.dataset.blogDeviceButtonV1===device));return next;}
document.addEventListener('input',event=>{
  const control=event.target.closest?.('[data-blog-field-v1],[data-blog-block-field-v1]');if(!control)return;const c=guruBlogModelContextV1(control);if(!c?.entry)return;
  if(control.hasAttribute('data-blog-field-v1')){if(!guruBlogSetV1(c.entry,control.dataset.blogFieldV1,control.value))return;}
  else{const block=guruBlogBlocksV1(c.entry).find(b=>b.id===control.dataset.blogBlockIdV1),field=control.dataset.blogBlockFieldV1;if(!block||!['text','src','alt','caption'].includes(field))return;block[field]=control.value;}
  const imageKey=control.dataset.blogFieldV1===guruBlogPathsV1(c.entry).cover?'cover':control.dataset.blogBlockFieldV1==='src'?control.dataset.blogBlockIdV1:'';if(imageKey){const upload=[...c.model.querySelectorAll('[data-blog-upload-v1]')].find(n=>n.dataset.blogUploadV1===imageKey);if(upload)upload.guruBlogImageAttemptV1=(upload.guruBlogImageAttemptV1||0)+1;}
  const inCompanyPlan = activeGateId === 'gate-4' && c.model.closest('[data-gate4-blog-scope="company"]');
  const paths = guruBlogPathsV1(c.entry);
  if (inCompanyPlan && control.dataset.blogFieldV1 === paths.date && !g4CompanyPromotionBlogPublished(c.entry))
    c.entry.data.promotionScheduledDate = control.value;
  guruBlogRefreshValuesV1(c.model,c.entry);guruBlogHubRefreshBadgesV2(c.model,c.entry);guruBlogSaveV1(c.entry);
  if (inCompanyPlan && [paths.title, paths.summary, paths.lead, paths.date, paths.url].includes(control.dataset.blogFieldV1))
    g4SmmPlanningRefreshV322();
});
document.addEventListener('click',event=>{
  const button=event.target.closest?.('[data-blog-add-v1],[data-blog-move-v1],[data-blog-remove-v1],[data-blog-mode-button-v1],[data-blog-device-button-v1]');
  if(button){const c=guruBlogModelContextV1(button);if(!c?.entry||button.disabled)return;
    if(button.dataset.blogModeButtonV1||button.dataset.blogDeviceButtonV1){const mode=button.dataset.blogModeButtonV1;if(mode){c.model.dataset.blogModeV1=mode;guruBlogHubPreviewV2(c.model,mode);}else c.model.dataset.blogDeviceV1=button.dataset.blogDeviceButtonV1;for(const b of c.model.querySelectorAll('[data-blog-mode-button-v1],[data-blog-device-button-v1]'))b.setAttribute('aria-pressed',String(b.dataset.blogModeButtonV1===c.model.dataset.blogModeV1||b.dataset.blogDeviceButtonV1===c.model.dataset.blogDeviceV1));return;}
    if(!guruBlogBlocksWritableV1(c.entry))return;
    let blocks=guruBlogBlocksV1(c.entry);if(button.dataset.blogAddV1){const type=button.dataset.blogAddV1;if(!['paragraph','h2','h3','image'].includes(type))return;if(c.entry.kind==='planned')c.entry.data.visualBlocksV1=blocks;else(c.entry.data.contextFields||={}).blogBlocksV1=blocks;blocks.push({id:gate1BlogIdV304('blog-block'),type,...(type==='image'?{src:'',alt:'',caption:''}:{text:''})});}
    else{const id=button.dataset.blogMoveV1||button.dataset.blogRemoveV1,index=blocks.findIndex(b=>b.id===id);if(index<0)return;if(button.dataset.blogRemoveV1)blocks.splice(index,1);else{const target=index+Number(button.dataset.blogDirectionV1);if(target<0||target>=blocks.length)return;[blocks[index],blocks[target]]=[blocks[target],blocks[index]];}}
    guruBlogReplaceModelV1(c.model,c.entry);guruBlogSaveV1(c.entry);return;
  }
  const open = event.target.closest?.('[data-blog-open-articles-v1]');
  if (open) {
    event.preventDefault();
    const kind = open.dataset.blogEntryKindV1;
    const id = open.dataset.blogEntryIdV1;
    const blog = '[data-gate4-blog-scope="company"]';
    const selector = id && kind
      ? `${blog} [data-blog-source-v1="${CSS.escape(kind)}"][data-blog-id-v1="${CSS.escape(id)}"]`
      : `${blog} > summary`;
    nowGuideOpen({ id: 'gate1-blog-v304-company', unitId: 'gate1-blog-v304-company', gateId: 'gate-4',
      kind: 'gate4-blog', scope: 'company', productId: '', selector });
  }
});
document.addEventListener('change',async event=>{
  const control=event.target.closest?.('[data-blog-upload-v1]');if(!control?.files?.[0])return;const c=guruBlogModelContextV1(control);if(!c?.entry)return;const file=control.files[0];control.value='';
  const attempt=(control.guruBlogImageAttemptV1||0)+1;control.guruBlogImageAttemptV1=attempt;
  const workspace=state,projectId=activeProjectId,key=control.dataset.blogUploadV1,original=c.entry.data,block=key==='cover'?null:guruBlogBlocksV1(c.entry).find(b=>b.id===key),priorSrc=block?block.src:guruBlogGetV1(c.entry,guruBlogPathsV1(c.entry).cover),current=()=>control.guruBlogImageAttemptV1===attempt&&(block?block.src:guruBlogGetV1(c.entry,guruBlogPathsV1(c.entry).cover))===priorSrc&&state===workspace&&activeProjectId===projectId&&c.model.isConnected&&guruBlogResolveV1(c.entry.kind,c.entry.id)?.data===original&&(key==='cover'||guruBlogBlocksV1(c.entry).includes(block));
  const error=c.model.querySelector('[data-blog-error-v1]');try{const src=await guruHubImageFromFileV502(file);if(!current())return;if(block)block.src=src;else guruBlogSetV1(c.entry,guruBlogPathsV1(c.entry).cover,src);error.hidden=true;guruBlogRefreshValuesV1(c.model,c.entry);guruBlogSaveV1(c.entry);}catch(e){if(current()){error.textContent=e.message||'Не удалось загрузить изображение.';error.hidden=false;}}finally{if(control.guruBlogImageAttemptV1===attempt)control.value='';}
});
const __guruBlogPreviousRouteV1=v22RouteSectionsHtml;
v22RouteSectionsHtml=function(card,row,index){
  if(card?.id!=='card-25')return __guruBlogPreviousRouteV1.apply(this,arguments);
  if(index>0)return `<p>Редактирование статьи находится в Gate 3 → Компания → Инструменты компании → Блог.</p><button type="button" class="small-btn" data-blog-open-articles-v1>Открыть статьи →</button>`;
  return guruBlogModelV1({kind:'hub',id:row.id,data:row,card},true);
};
// Reuse the existing refresh path, retaining the viewport choice across FAQ/link edits.
const __guruBlogPreviousRefreshV1=gate1BlogRefreshV304;
gate1BlogRefreshV304=function(){const preferences=[...els.contentArea.querySelectorAll('[data-blog-model-v1]')].map(n=>({id:n.dataset.blogIdV1,kind:n.dataset.blogSourceV1,mode:n.dataset.blogModeV1,device:n.dataset.blogDeviceV1}));const result=__guruBlogPreviousRefreshV1.apply(this,arguments);for(const p of preferences){const n=[...els.contentArea.querySelectorAll('[data-blog-model-v1]')].find(n=>n.dataset.blogIdV1===p.id&&n.dataset.blogSourceV1===p.kind);if(n){n.dataset.blogModeV1=p.mode;n.dataset.blogDeviceV1=p.device;}}return result;};

// Existing page fields remain another view of the same row, never a copied model.
document.addEventListener('input',event=>{const input=event.target.closest?.('[data-gate1-page-card-id="card-25"],[data-page-context-card-id="card-25"]');if(!input)return;const card=findCard('card-25'),index=Number(input.dataset.gate1PageIndex??input.dataset.pageContextIndex),row=card?.pageRows?.[index];if(!row)return;for(const model of els.contentArea.querySelectorAll('[data-blog-model-v1]'))if(model.dataset.blogIdV1===row.id&&['hub','page'].includes(model.dataset.blogSourceV1))guruBlogRefreshValuesV1(model,{kind:model.dataset.blogSourceV1,id:row.id,data:row,card});});

/* Gate1 hub: the existing page model/inline editor and source records, no migration. */
function guruBlogHubOptionsV2(row) {
  const f=row?.contextFields||{};
  return {method:f.blogHubMethodV2==='fd'?'fd':'ix',indexCode:f.blogHubIndexCodeV2==='IX02'?'IX02':'IX01',
    cover:f.blogHubCoverV2===undefined?Boolean(guruHubImageSrcV502(f.blogCover)):f.blogHubCoverV2==='yes',
    breadcrumbs:f.blogHubBreadcrumbsV2===undefined?Boolean(f.blogBreadcrumbs):f.blogHubBreadcrumbsV2==='yes',
    rubrics:f.blogHubRubricsV2==='yes',navigation:f.blogHubNavigationV2==='more'&&f.blogHubMethodV2!=='fd',
    dates:f.blogHubDatesV2==='yes',pageSize:Math.max(1,Math.min(50,Number(f.blogHubPageSizeV2)||6))};
}
function guruBlogHubSourcesV2(card,workspace=state) {
  const entries=[...(workspace?.gate1BlogV304?.articles||[]).map(data=>({kind:'planned',id:data.id,data})),
    ...(card?.pageRows||[]).slice(1).map(data=>({kind:'page',id:data.id,data,card}))];
  // Read through both existing registries; never persist a second publication list.
  const sources=entries.map(entry=>{const p=guruBlogPathsV1(entry),data=entry.data;
    const raw=entry.kind==='page'?megaPlatformAuditUrl(card,data,workspace):guruBlogGetV1(entry,p.url);
    return {...entry,title:entry.kind==='page'?(data.title||data.h1||data.name||''):data.title||'',
      summary:guruBlogGetV1(entry,p.summary)||guruBlogGetV1(entry,p.lead)||data.description||'',
      image:guruHubImageSrcV502(guruBlogGetV1(entry,p.cover)),alt:guruBlogGetV1(entry,p.alt),
      date:guruBlogGetV1(entry,p.date),url:/^https?:\/\//i.test(String(raw||'').trim())?guruBlogSafeLinkV1(raw):'',
      rubric:String(data.section||data.rubric||data.contextFields?.blogRubric||'').trim()};});
  const result=[],byUrl=new Map();for(const source of sources){const prior=source.url&&byUrl.get(source.url);if(prior){prior.references.push(source);continue;}const item={...source,references:[source]};result.push(item);if(source.url)byUrl.set(source.url,item);}return result;
}
function guruBlogHubSectionsV2(){return [
  {key:'blog_hub_hero',title:'1. Герой',task:'Представить блог: H1 и краткое описание; обложка и хлебные крошки — по необходимости.',fields:[rowField('h1','H1','Название блога'),ctxField('blogSummary','Описание блога','Кратко о публикациях')]},
  {key:'blog_hub_rubrics',title:'2. Рубрики публикаций',task:'Помочь выбрать тему; используются существующие рубрики публикаций.',fields:[]},
  {key:'blog_hub_feed',title:'3. Лента публикаций',task:'Показать карточки существующих статей с реальными ссылками на публикации.',fields:[ctxField('blogHubFeedTitleV2','Заголовок ленты','Публикации')]},
  {key:'blog_hub_navigation',title:'4. Навигация по публикациям',task:'Показать ещё: штатная возможность выбранного списка страниц IX.',fields:[]}
];}
const __guruBlogHubTemplateV2=v22TemplateForCard;
v22TemplateForCard=function(card){return guruBlogHubCardV2(card)?{type:'Страница блога',orientir:'Главная блога: первый экран и лента публикаций. Статьи редактируются в Gate 3.',sections:guruBlogHubSectionsV2()}:__guruBlogHubTemplateV2.apply(this,arguments);};
const __guruBlogHubContextV2=pageTemplateContext;
pageTemplateContext=function(card){return guruBlogHubCardV2(card)?'blog_hub':__guruBlogHubContextV2.apply(this,arguments);};
const __guruBlogHubModeV2=v22SectionMode;
v22SectionMode=function(row,section){const o=guruBlogHubOptionsV2(row);if(section?.key==='blog_hub_rubrics')return o.rubrics?'needed':'not_needed';if(section?.key==='blog_hub_navigation')return o.navigation?'needed':'not_needed';return __guruBlogHubModeV2.apply(this,arguments);};
function guruBlogHubStatusV2(card,row,key,workspace=state){
  const o=guruBlogHubOptionsV2(row),f=row.contextFields||{},sources=guruBlogHubSourcesV2(card,workspace).filter(s=>s.url);
  if(key==='blog_hub_rubrics'&&!o.rubrics||key==='blog_hub_navigation'&&!o.navigation)return 'ready';
  let checks=[];
  if(key==='blog_hub_hero')checks=[row.h1,f.blogSummary||f.blogLead,...(o.cover?[guruHubImageSrcV502(f.blogCover)]:[]),...(o.breadcrumbs?[f.blogBreadcrumbs]:[])];
  if(key==='blog_hub_feed')checks=[f.blogHubFeedTitleV2,sources.length>0,...sources.flatMap(s=>[s.title,s.summary,s.image,s.url,...(o.dates?[s.date]:[])])];
  if(key==='blog_hub_rubrics')checks=[sources.some(s=>s.rubric)];
  if(key==='blog_hub_navigation')checks=[sources.length>0];
  const filled=checks.map(v=>Boolean(String(v||'').trim()));
  return filled.length&&filled.every(Boolean)?'ready':filled.some(Boolean)?'in_progress':'not_started';
}
const __guruBlogHubSectionStatusV2=v22SectionStatus;
v22SectionStatus=function(row,section){
  if(!section?.key?.startsWith('blog_hub_'))return __guruBlogHubSectionStatusV2.apply(this,arguments);
  const card=state?.gates?.find(g=>g.id==='gate-1')?.cards?.find(c=>c.id==='card-25');
  return guruBlogHubStatusV2(card,row,section.key);
};
function guruBlogHubPageStatusV2(card,workspace=state,row=card?.pageRows?.[0]){
  if(!row)return 'not_started';
  if(row.pageNeeded==='not_needed')return 'not_required';if(row.pageNeeded==='undecided')return 'in_progress';
  // Gate1 measures preparation; published technical checks remain in Gate2.
  // Content readiness is scoped to the hub, never to the progress of standalone articles.
  const f=row.contextFields||{},content=guruBlogHubSectionsV2().every(section=>guruBlogHubStatusV2(card,row,section.key,workspace)==='ready');
  const seo=v22SectionStatus(row,{key:'seo_snippet',fields:[rowField('title','Title',''),rowField('description','Description',''),ctxField('seoKeywords','Ключевые слова','')]});
  if(content&&megaPlatformAuditUrl(card,row,workspace)&&seo==='ready')return 'ready';
  return row.h1||row.title||row.description||Object.values(f).some(Boolean)?'in_progress':'not_started';
}
const __guruBlogHubPageStatusV2=pageStructureStatus;
pageStructureStatus=function(row){const card=state?.gates?.find(g=>g.id==='gate-1')?.cards?.find(c=>c.id==='card-25');return card?.pageRows?.[0]===row||row?.id&&card?.pageRows?.[0]?.id===row.id?guruBlogHubPageStatusV2(card,state,row):__guruBlogHubPageStatusV2.apply(this,arguments);};
const __guruBlogHubRecalcV2=recalculateStatusForCard;
recalculateStatusForCard=function(card,workspace=state){if(guruBlogHubCardV2(card)){card.status=guruBlogHubPageStatusV2(card,workspace);return;}return __guruBlogHubRecalcV2.apply(this,arguments);};
const __guruBlogHubPagesV2=gate1PageStructureHtml;
gate1PageStructureHtml=function(card){if(!guruBlogHubCardV2(card))return __guruBlogHubPagesV2.apply(this,arguments);const row=card.pageRows?.[0];return `<div class="typed-block pages-block contextual-pages">${row?pageStructureCardHtml(card,row,0,false):'<p>Страница блога ещё не настроена.</p>'}</div>`;};
function guruBlogHubControlV2(entry,key,label,options,value){return `<label>${label}<select data-blog-hub-option-v2="${key}" aria-label="${label}">${options.map(([v,t])=>`<option value="${v}" ${v===String(value)?'selected':''}>${t}</option>`).join('')}</select></label>`;}
function guruBlogHubCardsV2(entry){const o=guruBlogHubOptionsV2(entry.data);return guruBlogHubSourcesV2(entry.card).map((a,i)=>`<article class="guru-blog-hub-card-v1" data-blog-hub-card-v2 data-blog-rubric-v2="${escapeAttr(a.rubric)}" ${o.navigation&&i>=o.pageSize?'hidden':''}>
  ${a.image?`<img src="${escapeAttr(a.image)}" alt="${escapeAttr(a.alt)}" loading="lazy">`:'<span class="guru-blog-card-image-empty-v1" data-blog-placeholder-v1>Обложка статьи не добавлена</span>'}
  <h3>${a.url?`<a href="${escapeAttr(a.url)}" target="_blank" rel="noopener noreferrer">${escapeHtml(a.title||'Заголовок статьи')}</a>`:escapeHtml(a.title||'Заголовок статьи')}</h3>
  <p>${escapeHtml(a.summary||'Описание статьи не заполнено')}</p>${o.dates&&a.date?`<time>${escapeHtml(guruBlogDisplayV1(a,guruBlogPathsV1(a).date,a.date))}</time>`:''}
  ${a.url?`<a href="${escapeAttr(a.url)}" target="_blank" rel="noopener noreferrer">Читать →</a>`:'<small data-blog-placeholder-v1>Публичный URL не указан; черновик</small>'}
  ${a.references.map(ref=>`<button type="button" class="small-btn guru-blog-hub-edit-v2" data-blog-open-articles-v1 data-blog-entry-kind-v1="${ref.kind}" data-blog-entry-id-v1="${escapeAttr(ref.id)}">Редактировать в Gate 3${a.references.length>1?" · "+escapeHtml(ref.kind==='page'?'страница':'план статьи'):""} →</button>`).join('')}</article>`).join('');}
function guruBlogHubSectionV2(entry,section,content,component,source,controls=""){
  const row=entry.data,base=v22RouteSectionHtml(entry.card,row,0,section,false),opening=base.match(/^<details[^>]*>/)?.[0]||'<details>',summary=base.match(/<summary>[\s\S]*?<\/summary>/)?.[0]||'',off=v22SectionMode(row,section)==='not_needed';
  return `${opening.replace('<details',`<details data-guru-inline-section-v506 data-v22-site-section="${section.key}" data-blog-hub-section-v2="${section.key}" ${off?'data-blog-hub-off-v2':''}`)}${summary}<div class="route-section-body v22-section-body guru-hub-inline-body-v507" style="grid-template-columns:minmax(0,1fr)"><p class="guru-blog-hub-purpose-v2">${escapeHtml(section.task)}</p><p class="guru-category-page-tilda-v493"><a href="${source}" target="_blank" rel="noopener noreferrer">${escapeHtml(component.split(' → ')[0].split(' · ').slice(0,2).join(' · '))}</a></p>${off?'<p class="guru-blog-hub-settings-v2">Не используется. При необходимости включите этот блок ниже.</p>':content}${guruHubInlineCompactV507(entry.card,row,0,section,controls)}</div></details>`;
}
function guruBlogHubModelV2(entry){
  const row=entry.data,f=row.contextFields||{},o=guruBlogHubOptionsV2(row),p=guruBlogPathsV1(entry),field=(path,label,opts)=>guruBlogFieldV1(entry,path,label,opts),sources=guruBlogHubSourcesV2(entry.card),sections=guruBlogHubSectionsV2(),code=o.method==='fd'?'FD101N':o.indexCode,component=o.method==='fd'?'Потоки и CMS · FD101N':'Список страниц · '+code,doc=o.method==='fd'?'https://help-ru.tilda.cc/feeds':'https://help-ru.tilda.cc/index',wrap=html=>`<div class="guru-hub-preview-page-v504 guru-hub-inline-editor-v507 guru-blog-page-v1">${html}</div>`;
  const hero=wrap(`<header>${o.breadcrumbs?`<nav class="guru-blog-breadcrumbs-v1" aria-label="Хлебные крошки">${field(p.crumbs,'Главная → Блог')}</nav>`:''}<h1>${field(p.title,'Главный заголовок блога',{rows:2})}</h1><p class="guru-blog-dek-v1">${field(f.blogSummary||!f.blogLead?p.summary:p.lead,'Описание блога',{rows:2})}</p></header>${o.cover?guruBlogImageV1(entry):''}`);
  const rubrics=[...new Set(sources.map(a=>a.rubric).filter(Boolean))];
  const rubric=wrap(`<nav class="guru-blog-rubrics-v2" aria-label="Рубрики публикаций"><button type="button" data-blog-hub-filter-v2="" aria-pressed="true">Все</button>${rubrics.map(r=>`<button type="button" data-blog-hub-filter-v2="${escapeAttr(r)}" aria-pressed="false">${escapeHtml(r)}</button>`).join('')}${rubrics.length?'':'<p data-blog-placeholder-v1>В существующих публикациях рубрики не указаны.</p>'}</nav>`);
  const feed=wrap(`<h2>${field('contextFields.blogHubFeedTitleV2','Заголовок ленты публикаций')}</h2><div class="guru-blog-hub-grid-v1">${guruBlogHubCardsV2(entry)||'<p data-blog-placeholder-v1>Публикаций пока нет. Создайте статью в Gate 3 → Компания → Инструменты компании → Блог.</p>'}</div>`);
  const more=wrap(`<button type="button" class="small-btn" data-blog-hub-more-v2 ${sources.length<=o.pageSize?'hidden':''}>Показать ещё</button><small>Размер порции: ${o.pageSize}. Модель списка IX; опубликованное поведение настраивается в Tilda.</small>`);
  const control=(key,label,options,value)=>guruBlogHubControlV2(entry,key,label,options,value),yesno=[['no','Нет'],['yes','Да']];
  const imageSettings=o.cover?['cover','alt','ratio'].map(k=>`<label>${({cover:'URL обложки',alt:'ALT обложки',ratio:'Пропорции обложки'})[k]}<input data-blog-field-v1="${p[k]}" value="${escapeAttr(guruBlogGetV1(entry,p[k]))}"></label>`).join(''):'';
  const visual=[
    guruBlogHubSectionV2(entry,sections[0],hero,'Обложка · CR01 · заголовок и описание, фон по желанию','https://help-ru.tilda.cc/mobile-version',control('Cover','Обложка',yesno,o.cover?'yes':'no')+control('Breadcrumbs','Хлебные крошки',yesno,o.breadcrumbs?'yes':'no')+imageSettings),
    guruBlogHubSectionV2(entry,sections[1],rubric,component+(o.method==='fd'?' → Разделы':' → ссылки на страницы рубрик'),doc,control('Rubrics','Использовать рубрики',yesno,o.rubrics?'yes':'no')),
    guruBlogHubSectionV2(entry,sections[2],feed,component+' · карточки публикаций',doc,control('Method','Способ вывода',[['ix','Список страниц · IX'],['fd','Потоки и CMS · FD101N']],o.method)+(o.method==='ix'?control('IndexCode','Компонент списка',[['IX01','IX01'],['IX02','IX02']],o.indexCode):'')+control('Dates','Даты публикаций',yesno,o.dates?'yes':'no')),
    guruBlogHubSectionV2(entry,sections[3],more,component+' → «Показать ещё»'+(o.method==='fd'?' (в модели не включено)':''),doc,control('Navigation','Навигация',o.method==='ix'?[['none','Не требуется'],['more','Показать ещё · IX']]:[['none','Штатная навигация выбранного FD в Tilda']],o.navigation?'more':'none')+(o.navigation?control('PageSize','Публикаций за один раз',[['3','3'],['6','6'],['12','12']],String(o.pageSize)):''))
  ];
  const heading=document.createElement('template');heading.innerHTML=guruPageHeadingSectionV513(entry.card,row,0);const headingNote=heading.content.querySelector('summary > .guru-category-page-tilda-v493');if(headingNote)heading.content.querySelector('.v22-section-body')?.prepend(headingNote);
  return `<article class="guru-blog-hub-v2 product-card-seven-v253 guru-hub-page-groups-v503" data-blog-model-v1 data-blog-hub-v1 data-blog-source-v1="hub" data-blog-id-v1="${escapeAttr(entry.id)}" data-blog-mode-v1="edit" data-blog-device-v1="desktop">
    <section class="product-card-group-v253 product-card-group-first-v253"><h3>Первый экран</h3>${visual[0]}</section>
    <section class="product-card-group-v253 product-card-group-content-v253"><h3>Контент ниже по скроллу</h3>${visual.slice(1).join('')}
      ${heading.innerHTML}${v22SeoSnippetSection(entry.card,row,0,false)}${v22TechnicalControlHtml(entry.card,row,0)}</section>
    <p class="muted">Шапка и подвал наследуются от компании. Точное соответствие Tilda зависит от шаблона и его настроек.</p>
    <div><button type="button" class="small-btn guru-blog-hub-manage-v2" data-blog-open-articles-v1>Открыть статьи в Gate 3 →</button></div><p data-blog-error-v1 role="alert" hidden></p></article>`;
}
function guruBlogHubRestoreDetailsV2(previous,next){if(!next.hasAttribute('data-blog-hub-v1'))return;for(const n of previous.querySelectorAll('[data-blog-hub-section-v2]')){const target=next.querySelector(`[data-blog-hub-section-v2="${n.dataset.blogHubSectionV2}"]`);if(target){target.open=n.open;if(n.dataset.blogEditOpenV2!==undefined)target.dataset.blogEditOpenV2=n.dataset.blogEditOpenV2;}}guruBlogHubPreviewV2(next,next.dataset.blogModeV1);}
function guruBlogHubPreviewV2(model,mode){if(!model.hasAttribute('data-blog-hub-v1'))return;for(const d of model.querySelectorAll('[data-blog-hub-section-v2]')){if(mode==='preview'){if(d.dataset.blogEditOpenV2===undefined)d.dataset.blogEditOpenV2=String(d.open);d.open=true;}else if(d.dataset.blogEditOpenV2!==undefined){d.open=d.dataset.blogEditOpenV2==='true';delete d.dataset.blogEditOpenV2;}}}
function guruBlogHubRefreshBadgesV2(model,entry){if(entry.kind!=='hub')return;for(const section of guruBlogHubSectionsV2()){const d=model.querySelector(`[data-blog-hub-section-v2="${section.key}"]`),badge=d?.querySelector(':scope > summary .v22-section-status');if(badge){const status=v22SectionStatus(entry.data,section);badge.textContent=v22SectionMode(entry.data,section)==='not_needed'?'Не требуется':STATUS_LABELS[status]||status;badge.className=badge.className.replace(/\bstatus-[\w-]+\b/g,'').trim()+' status-'+status;d.className=d.className.replace(/\bstatus-[\w-]+\b/g,'').trim()+' status-'+status;}}}
document.addEventListener('change',event=>{const input=event.target.closest?.('[data-blog-hub-option-v2]');if(!input)return;const c=guruBlogModelContextV1(input);if(c?.entry?.kind!=='hub')return;const key=input.dataset.blogHubOptionV2,path='contextFields.blogHub'+key+'V2';if(!guruBlogSetV1(c.entry,path,input.value))return;guruBlogReplaceModelV1(c.model,c.entry);guruBlogSaveV1(c.entry);});
document.addEventListener('click',event=>{const button=event.target.closest?.('[data-blog-hub-more-v2],[data-blog-hub-filter-v2]');if(!button)return;const c=guruBlogModelContextV1(button);if(c?.entry?.kind!=='hub')return;const o=guruBlogHubOptionsV2(c.entry.data),model=c.model;if(button.hasAttribute('data-blog-hub-filter-v2')){model.dataset.blogFilterV2=button.dataset.blogHubFilterV2;model.dataset.blogVisibleV2=String(o.pageSize);for(const b of model.querySelectorAll('[data-blog-hub-filter-v2]'))b.setAttribute('aria-pressed',String(b===button));}else model.dataset.blogVisibleV2=String((Number(model.dataset.blogVisibleV2)||o.pageSize)+o.pageSize);let i=0;for(const card of model.querySelectorAll('[data-blog-hub-card-v2]')){const match=!model.dataset.blogFilterV2||card.dataset.blogRubricV2===model.dataset.blogFilterV2;card.hidden=!match||(o.navigation&&i>=Number(model.dataset.blogVisibleV2||o.pageSize));if(match)i++;}const more=model.querySelector('[data-blog-hub-more-v2]');if(more)more.hidden=!o.navigation||i<=Number(model.dataset.blogVisibleV2||o.pageSize);});

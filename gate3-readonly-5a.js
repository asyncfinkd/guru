/* Gate 3 is a read-only projection of source blocks. Never call an ensure
   helper on the live workspace while assembling this map. */
(() => {
  const STAGES = [
    ["aware", "Узнал (Aware)", "Клиент впервые встречает компанию или продукт."],
    ["appeal", "Понравился (Appeal)", "Клиент замечает предложение и хочет узнать больше."],
    ["ask", "Изучает (Ask)", "Клиент ищет ответы и сравнивает варианты."],
    ["act", "Покупает (Act)", "Клиент переходит к заказу и его результат можно измерить."],
    ["advocate", "Рекомендует (Advocate)", "Клиент делится опытом и рекомендует выбор."],
  ];
  const selection = new WeakMap();
  const stageKey = (scope, id, stage) => `${scope}:${id || "project"}:${stage}`;
  const text = (value) => String(value ?? "").trim();
  const gate = (id, workspace = state) => workspace?.gates?.find((row) => row.id === id);
  const card = (id, cardId, workspace = state) => gate(id, workspace)?.cards?.find((row) => row.id === cardId);
  let projectionView = null;
  const checked = (calculate) => projectionView ? calculate(projectionView) : guruReadinessInspect(state, calculate).status;
  function projection(calculate) {
    if (projectionView) return calculate();
    return nowGuideWithReadPass(() => nowGuidePlainRead(view => {
      projectionView = view;
      try { return calculate(); } finally { projectionView = null; }
    }));
  }
  const sourceModels = new WeakMap();
  function modelCache() {
    const source = nowGuideSourceWorkspaceV1(state);
    const version = `${nowGuideWorkspaceRevision}:${source?._guruDurableMutationAt || ""}:${g6CalendarClock().day}`;
    let cached = sourceModels.get(source);
    if (!cached || cached.version !== version) sourceModels.set(source, cached = { version, products: new Map() });
    return cached;
  }
  function modelsForScope(scope, productId = "") {
    const cached = modelCache();
    if (scope === "company") return cached.company ||= projection(() => stageModels(companyStages(), companyArchive()));
    if (!cached.products.has(productId)) cached.products.set(productId, projection(() => {
      const product = checked(view => guruV194Products(view).find(row => row.id === productId));
      return product ? stageModels(productStages(product)) : [];
    }));
    return cached.products.get(productId);
  }
  const asStatus = (value) => typeof value === "object" ? value?.status : value;
  const item = (label, source, target, status, gap) => ({ label, source, target, ready: asStatus(status) === "ready", gap });
  const productTarget = (product, field) => {
    const resolved = checked((view) => guruV194Resolve(field, guruV194Product(product.id, view), view));
    const record = resolved?.records?.[0];
    return { gateId: "gate-0", kind: "gate0-scoped", productId: product.id,
      field, scope: resolved?.scope || "product", recordId: record?.id || "" };
  };
  const companyTarget = (kind, cardId, field = "unified") => ({ gateId: "gate-0", kind, cardId, field });
  const companyCardItem = (label, kind, cardId, status, gap, field) =>
    card("gate-0", cardId) ? item(label, `${guruGateLabel("gate-0")} · ${label}`, companyTarget(kind, cardId, field), checked(status), gap) : null;
  const sourcePlatform = () => gate("gate-0")?.cards?.find(isMegaMarketingCard);
  const platformTarget = (kind, cardId, extra = {}) => ({ gateId: "gate-0", kind, cardId, ...extra });
  const platformRows = () => sourcePlatform()?.megaMarketing?.platformV2?.fundamental || [];
  const fixedPage = (name) => platformRows().find((row) => text(row?.name) === name);
  const platformFixedItem = (label, names, gap) => {
    const source = sourcePlatform();
    if (!source) return null;
    const rows = names.map(fixedPage).filter(Boolean);
    if (!rows.length) return null;
    const firstMissing = rows.find((row) => guruCanonStatus(row.status) !== "works") || rows[0];
    return item(label, `${guruGateLabel("gate-0")} · Платформа`, platformTarget("gate0-fundamental", source.id,
      { rowName: firstMissing.name }), rows.every((row) => guruCanonStatus(row.status) === "works") ? "ready" : "in_progress", gap);
  };
  const allReady = (rows) => rows.length && rows.every((row) => row === "ready") ? "ready" : "in_progress";

  function companyStages() {
    const s = Object.fromEntries(STAGES.map(([key]) => [key, []]));
    const add = (key, row) => { if (row) s[key].push(row); };
    add("aware", companyCardItem("Цель бренда", "gate0-company-brand-purpose",
      GURU_GATE0_COMPANY_BRAND_PURPOSE_CARD_ID_V349, (view) => guruV349CompanyBrandPurposeStatus(view), "Не задана цель бренда"));
    add("aware", companyCardItem("ЦА компании", "gate0-company-segmentation",
      GURU_GATE0_COMPANY_SEGMENTATION_CARD_ID_V309, (view) => guruV309CompanySegmentationStatus(view), "Не завершена сегментация компании"));
    if (typeof g4SmmStrategyHtmlV298 === "function") add("aware", item("SMM-стратегия компании",
      `${guruGateLabel("gate-4")} · SMM-стратегия компании`, { gateId: "gate-4", kind: "gate4-company-smm" },
      "in_progress", "У блока нет статуса «Готово»"));
    if (typeof G4_FIVE_A_COMPANY_V523 !== "undefined") add("aware", item("Каналы",
      `${guruGateLabel("gate-4")} · Каналы компании`, { gateId: "gate-4", kind: "gate4-company-stage", stage: "aware" },
      "in_progress", "У блока нет общего статуса «Готово»"));
    add("appeal", companyCardItem("Позиционирование бренда", "gate0-company-positioning",
      GURU_GATE0_COMPANY_POSITIONING_CARD_ID_V308, (view) => guruV308CompanyPositioningStatus(view), "Не завершено позиционирование бренда"));
    add("appeal", companyCardItem("Оффер и CTA", "gate0-company-offer",
      GURU_GATE0_COMPANY_OFFER_CARD_ID_V347, (view) => guruV347CompanyOfferStatus(view), "Не завершены оффер и CTA", "offer"));
    add("appeal", platformFixedItem("Обязательные страницы сайта",
      ["Главная страница", "Страница продукта / услуги / каталог", "Контакты (телефон, адрес, мессенджер)"],
      "Не все обязательные страницы готовы"));
    add("ask", companyCardItem("Фундамент ключевых слов", "gate0-company-keyword-foundation",
      GURU_GATE0_COMPANY_KEYWORD_FOUNDATION_CARD_ID_V351, (view) => guruCompanyKeywordFoundationStatusV351(view), "Не подтверждены ключевые слова"));
    if (state?.projectComparison) add("ask", item("Сравнение проектов · Компания",
      `${guruGateLabel("gate-1")} · Сравнение проектов`, { gateId: "gate-1", kind: "gate1-project-comparison" },
      checked((view) => projectComparisonStatus(view.projectComparison)), "Сравнение проектов не готово"));
    add("ask", platformFixedItem("Блок доверия на сайте", ["Блоки доверия (отзывы, гарантии, сертификаты)"], "Блок доверия не готов"));
    const metriks = ["g2-metrika-company-counter", "g2-metrika-company-goals", "g2-metrika-company-internal-filter", "g2-metrika-company-robots"]
      .map((id) => card("gate-2", id)).filter(Boolean);
    if (metriks.length) {
      const statuses = metriks.map((source) => checked((view) => g2MetrikaCompanyStatusV374(card("gate-2", source.id, view))));
      const missing = metriks[statuses.findIndex((status) => status !== "ready")] || metriks[0];
      add("act", item("Яндекс Метрика · Компания", `${guruGateLabel("gate-2")} · Яндекс Метрика · Компания`,
        { gateId: "gate-2", kind: "gate2-card", cardId: missing.id }, allReady(statuses), "Не все проверки Метрики готовы"));
    }
    const platform = sourcePlatform();
    if (platform) add("act", item("Юридические страницы", `${guruGateLabel("gate-0")} · Платформа`,
      platformTarget("gate0-legal", platform.id), deriveLegalPages(state).ready ? "ready" : "in_progress",
      "Не все обязательные юридические страницы готовы"));
    return s;
  }

  function productStages(product) {
    const s = Object.fromEntries(STAGES.map(([key]) => [key, []]));
    const add = (key, row) => { if (row) s[key].push(row); };
    const gate0Product = gate("gate-0")?.cards?.find((row) => v116PassportDef(row)?.key === "product_segment_client_task");
    const gate0Status = gate0Product
      ? checked((view) => guruGate0ProductBlockStatus(card("gate-0", gate0Product.id, view), view, product.id)) : null;
    const strategic = (key, label, field, gap) => {
      if (gate0Product) add(key, item(label, `${guruGateLabel("gate-0")} · Продукт, сегмент и задача клиента`,
        productTarget(product, field), gate0Status, gap));
    };
    strategic("aware", "Сегмент ЦА", "segments", "Не завершён блок сегмента ЦА");
    strategic("aware", "JTBD", "jtbd", "Не завершён блок JTBD");
    const campaignRows = Object.values(state?.gate4Production?.campaigns || {})
      .filter((row) => row?.product === product.id && row.decision !== "hold");
    const campaignStatus = (row) => g4CampaignStatus(row);
    const campaignItem = (key, label, match, gap, area) => {
      if (typeof G4_FIVE_A_STAGES_V523 === "undefined") return;
      const rows = campaignRows.filter(match);
      add(key, item(label, `${guruGateLabel("gate-4")} · ${label}`,
        { gateId: "gate-4", kind: "gate4-product-stage", productId: product.id, stage: "aware", area },
        allReady(rows.map(campaignStatus)), gap));
    };
    campaignItem("aware", "Каналы привлечения", () => true, "Нет готовых каналов привлечения");
    campaignItem("aware", "Медийная реклама", (row) => /media|display|баннер|медийн/i.test(`${row.channelKey || ""} ${row.channel || ""}`),
      "Медийная реклама не готова", "media");
    campaignItem("aware", "SMM и посевы", (row) => /smm|social|telegram|vk|посев/i.test(`${row.channelKey || ""} ${row.channel || ""}`),
      "SMM и посевы не готовы", "paid_social");
    strategic("appeal", "Позиционирование", "positioning", "Не завершено позиционирование");
    strategic("appeal", "УТП", "usp", "Не завершено УТП");
    strategic("appeal", "Оффер и CTA", "offers", "Не завершены оффер и CTA");
    const comparison = state?.projectComparison?.productsById?.[product.id];
    const comparisonStatus = comparison
      ? checked((view) => projectComparisonProductStatus(view.projectComparison?.productsById?.[product.id])) : null;
    if (comparison) {
      const target = { gateId: "gate-1", kind: "gate1-project-comparison", productId: product.id };
      add("appeal", item("Мини-версия поисковой выдачи", `${guruGateLabel("gate-1")} · Сравнение`, target,
        comparisonStatus, "Сравнение с конкурентами не готово"));
      add("ask", item("Сравнение с конкурентами", `${guruGateLabel("gate-1")} · Сравнение`, target,
        comparisonStatus, "Сравнение с конкурентами не готово"));
    }
    const demandRow = (state?.painV130?.productMaps || []).find((row) =>
      row?.items?.[product.id] || row?.product_id === product.id);
    if (demandRow) add("ask", item("Спрос / ключевые слова", `${guruGateLabel("gate-1")} · Спрос / ключевые слова`,
      { gateId: "gate-1", kind: "gate1-keywords", productId: product.id }, "in_progress",
      "У продуктового блока спроса нет статуса «Готово»"));
    const platform = sourcePlatform();
    if (platform) {
      const landing = checked(view => diag5ALandingStatusV348(guruV194Product(product.id, view), view));
      add("act", item("Посадочная страница", `${guruGateLabel("gate-2")} · Посадочная товара`,
        { gateId: "gate-2", kind: "gate2-card", cardId: "card-90", productId: product.id },
        ["works", "not_needed"].includes(landing) ? "ready" : "in_progress",
        "Посадочная страница или маршрут трафика не готовы"));
    }
    const page = g3ProductJourneyPageSource(product);
    if (page.row && page.card) {
      const rowIndex = page.card.pageRows.indexOf(page.row);
      add("act", item("Доставка и оплата", `${guruGateLabel("gate-1")} · Карточка продукта`,
        { gateId: "gate-1", kind: "gate1-page", cardId: page.card.id, rowIndex,
          rowId: page.row.id, sectionKey: "delivery", contextKey: "productDeliveryGuaranteeV253" },
        goatProductCardStatusV514(page.row, "delivery"), "Доставка и оплата не готовы"));
    }
    const metrika = ["g2-metrika-product-counter", "g2-metrika-goals-primary", "g2-metrika-product-goals"]
      .map((id) => card("gate-2", id)).filter(Boolean);
    if (metrika.length) {
      const statuses = metrika.map((source) => checked((view) =>
        g2MetrikaProductStatusV367(card("gate-2", source.id, view), product.id, view)));
      const missing = metrika[statuses.findIndex((status) => status !== "ready")] || metrika[0];
      add("act", item("Яндекс Метрика · Продукт", `${guruGateLabel("gate-2")} · Яндекс Метрика · Продукт`,
        { gateId: "gate-2", kind: "gate2-card", cardId: missing.id, productId: product.id },
        allReady(statuses), missing.id === "g2-metrika-goals-primary" ? "Не задана главная конверсия" : "Не все проверки Метрики готовы"));
    }
    if (typeof G4_FIVE_A_STAGES_V523 !== "undefined") add("act", item("Кампании продукта", `${guruGateLabel("gate-4")} · Кампании продукта`,
      { gateId: "gate-4", kind: "gate4-product-stage", productId: product.id, stage: "act" },
      allReady(campaignRows.map(campaignStatus)), "Не все кампании продукта готовы"));
    productArchive(product).forEach(({ stage, row }) => add(stage, row));
    return s;
  }

  function productArchive(product) {
    const model = state?.gate3Gate4StructureV290?.byProduct?.[product.id] || {};
    const root = model.stages || {};
    const saved = (stage) => [
      ...(root[stage]?.groups || []).flatMap((group) => group.items || []),
      ...(model.outside || []).filter((entry) => entry.previousStageKey === stage),
    ];
    return STAGES.flatMap(([stage]) => saved(stage)
      .filter((entry) => entry?.label && (String(entry.toolId || "").startsWith("custom-")
        || entry.implementationId || entry.channelKeys?.length || entry.observedChannelKeys?.length))
      .map((entry) => ({ stage, row: { label: entry.label, archive: true,
        archiveId: `product:${product.id}:${entry.instanceId || entry.id || entry.label}`,
        source: `${guruGateLabel("gate-3")} · сохранённый инструмент`,
        target: { gateId: "gate-3", kind: "gate3-archive", productId: product.id,
          archiveId: `product:${product.id}:${entry.instanceId || entry.id || entry.label}`, stage },
        gap: "Сохранённая запись; статус этапа не меняет" } })));
  }

  function companyArchive() {
    const root = state?.gate3_5a || {};
    return Object.fromEntries(STAGES.map(([stage]) => {
      const saved = root[stage] || {};
      const def = G3_5A_STEPS.find((entry) => entry.key === stage);
      const rows = [];
      if (text(saved.answer)) rows.push({ label: "Прежний ответ", value: saved.answer });
      Object.entries(saved.fields || {}).forEach(([key, values]) =>
        (Array.isArray(values) ? values : [values]).filter(text).forEach((value) =>
          rows.push({ label: def?.fields?.find((field) => field.k === key)?.label || key, value })));
      Object.entries(saved.toolStatuses || {}).filter(([, status]) => status && status !== "unused")
        .forEach(([name, status]) => rows.push({ label: name, value: status }));
      return [stage, rows.map((row, index) => ({ ...row, archive: true,
        archiveId: `company:${stage}:${index}`,
        source: `${guruGateLabel("gate-3")} · сохранённая запись`,
        target: { gateId: "gate-3", kind: "gate3-archive", stage,
          archiveId: `company:${stage}:${index}` } }))];
    }));
  }

  function stageModels(rows, archive = {}) {
    return STAGES.map(([key, title, definition]) => {
      const entries = rows[key] || [];
      const counted = entries.filter((entry) => !entry.archive);
      const complete = counted.length > 0 && counted.every((entry) => entry.ready);
      return { key, title, definition, entries: [...counted.filter((entry) => !entry.ready),
        ...counted.filter((entry) => entry.ready), ...entries.filter((entry) => entry.archive), ...(archive[key] || [])],
        done: counted.filter((entry) => entry.ready).length, total: counted.length, complete };
    });
  }
  const count = (stages) => stages.filter((stage) => stage.complete).length;
  window.guruStrategyScopeAssessment = modelsForScope;
  function jump(entry) {
    if (!entry.target) return "";
    const gateLabel = guruGateLabel(entry.target.gateId);
    const source = entry.source === gateLabel + " · " + entry.label ? gateLabel : entry.source;
    return `<button type="button" class="g3ro-link g2sb-help" aria-label="${escapeAttr(`Перейти: ${gateLabel}, ${entry.label}`)}" data-g4-jump-target="${escapeAttr(JSON.stringify(entry.target))}">Перейти: ${escapeHtml(source)} ${entry.ready || entry.archive ? "↗" : "→"}</button>`;
  }
  const rowHtml = (entry, next) => `<li class="g3ro-item g2u-step${entry.ready ? " is-done" : ""}${entry.archive ? " is-archive" : ""}"${entry.archiveId ? ` data-g3ro-archive-id="${escapeAttr(entry.archiveId)}"` : ""}>
    <span class="${entry.archive ? "g3ro-archive-mark" : "g2u-step-circle"}"${entry.ready ? ' role="img" aria-label="Сделано"' : ' aria-hidden="true"'}>${entry.ready ? "✓" : entry.archive ? "·" : ""}</span>
    <div class="g3ro-item-copy g2u-title">
      ${entry === next ? '<span class="g3ro-next g2sb-progress">Следующий шаг</span>' : ""}
      <strong>${escapeHtml(entry.label)}</strong>
      ${entry.archive ? `<small>${escapeHtml(entry.value || entry.gap || "Сохранённый инструмент")}</small>` : entry.ready ? "" : `<small>${escapeHtml(entry.gap || "Блок не готов")}</small>`}
      ${jump(entry)}
    </div>
  </li>`;
  function stageHtml(scope, id, stage, next) {
    const key = stageKey(scope, id, stage.key);
    const defaultOpen = next && stage.entries.includes(next) ? " data-g3ro-default-open open" : "";
    return `<details class="g3ro-stage g2vk-service" data-g3ro-stage="${escapeAttr(key)}" data-ui-keeper-key="${escapeAttr("g3ro:" + key)}"${defaultOpen}>
      <summary class="g3ro-stage-head g2vk-service-header" data-g3ro-stage-toggle${scope === "product" ? ` data-g3-product-stage-toggle="${escapeAttr(stage.key)}"` : ""}>
        <span class="g2vk-service-main">
          <span class="g2vk-service-heading"><strong>${stage.title}</strong>
            <span class="g3ro-badge status-pill ${stage.complete ? "is-done status-ready" : "is-missing status-in_progress"}">${stage.complete ? "Сделано" : "Не сделано"}</span>
          </span>
          <span class="g3ro-stage-count g2vk-service-progress">${stage.done} из ${stage.total}</span>
        </span>
      </summary>
      <div class="g3ro-stage-body g2vk-service-body"><p class="g2u-purpose">${escapeHtml(stage.definition)}</p>
        ${stage.entries.length ? `<ul class="g3ro-items">${stage.entries.map(entry => rowHtml(entry, next)).join("")}</ul>` : '<p class="g2u-purpose">Раздела в системе пока нет</p>'}
      </div>
    </details>`;
  }
  function mapHtml(scope, id, title, stages, selector = "") {
    const next = stages.flatMap(stage => stage.entries).find(entry => !entry.ready && !entry.archive && entry.target);
    return `<section class="g3ro-map guru-gate-scope-v230" data-g3ro-scope="${scope}">
      ${gate0SectionHeadingHtml(title, "", scope, `${count(stages)} из 5 этапов`)}
      ${selector}
      <div class="g3ro-stages g2sb-block g2u-block g2vk-subservice">
        ${stages.map(stage => stageHtml(scope, id, stage, next)).join("")}
      </div>
    </section>`;
  }

  function productSelector(products, selected, models) {
    const categories = state?.project?.productRegistryV185 || [];
    const groups = new Map();
    products.forEach((product) => {
      const id = product.categoryId || "";
      if (!groups.has(id)) groups.set(id, []);
      groups.get(id).push(product);
    });
    const options = [...groups].map(([id, members]) => {
      const label = categories.find((row) => row.id === id)?.name || "Без категории";
      return `<optgroup label="${escapeAttr(label)}">${members.map((product) =>
        `<option value="${escapeAttr(product.id)}"${product.id === selected.id ? " selected" : ""}>${escapeHtml(product.name)}${product.id === selected.id ? "" : ` · ${count(models.get(product.id))} из 5`}</option>`).join("")}</optgroup>`;
    }).join("");
    return `<div class="g3ro-picker"><select class="g1-input" data-g3ro-product aria-label="Продукт/Услуга">${options}</select></div>`;
  }

  renderGate3Redesign = function (options = {}) {
    // An explicit full refresh also serves import/legacy callers which have
    // already changed a source without dispatching an input event.
    if (!options.productOnly) nowGuideMarkWorkspaceChanged();
    const mounted = els.contentArea.querySelector("[data-gate3-readonly-5a]");
    if (mounted?.dataset.g3roProjectId === activeProjectId)
      guruCapturePendingDisclosurePreferences(mounted, "details[data-g3ro-stage][data-guru-disclosure-key-v512]");
    const products = checked((view) => guruV194Products(view)) || [];
    const requested = state?.project?.gate0ScopeUiV194?.selectedProductId || selection.get(state);
    const product = products.find((row) => row.id === requested) || products[0];
    if (product) selection.set(state, product.id);
    const buildModels = () => new Map(products.map(row => [row.id, modelsForScope("product", row.id)]));
    const models = products.every(row => modelCache().products.has(row.id)) ? buildModels() : projection(buildModels);
    const company = modelsForScope("company");
    const productHtml = product ? mapHtml("product", product.id, "Продукт/Услуга", models.get(product.id),
      productSelector(products, product, models)) : `<section class="g3ro-map guru-gate-scope-v230" data-g3ro-scope="product">${gate0SectionHeadingHtml("Продукт/Услуга", "", "product")}<div class="guru-gate-scope-empty-v230"><p class="g2u-purpose">Добавьте продукт в ${guruGateLabel("gate-0")}.</p></div></section>`;
    const previousProduct = mounted?.querySelector('[data-g3ro-scope="product"]');
    if (options.productOnly && previousProduct && product) {
      const template = document.createElement("template");
      template.innerHTML = productHtml;
      const nextProduct = template.content.firstElementChild;
      const picker = previousProduct.querySelector("[data-g3ro-product]");
      const nextPicker = nextProduct.querySelector("[data-g3ro-product]");
      // Retain the native control (including focus/UA state). Only its
      // options and the selected product's read-only map need updating.
      if (picker && nextPicker) {
        picker.innerHTML = nextPicker.innerHTML;
        picker.value = product.id;
        nextPicker.replaceWith(picker);
      }
      previousProduct.replaceWith(nextProduct);
      guruApplyDisclosureStateV512(nextProduct, { force: true });
      guruSyncGateScopeV526();
      // The chosen product changed; source fields did not. Read fresh menu
      // summaries without recalculating every product's stored statuses.
      guruGateReadinessCache = new Map();
      renderGateNav({ recalculate: false });
    } else {
      els.contentArea.innerHTML = `<div class="g3ro guru-company-product-layout-v230" data-gate3-readonly-5a data-g3ro-project-id="${escapeAttr(activeProjectId)}">${mapHtml("company", "project", "Компания", company)}${productHtml}</div>`;
      guruApplyDisclosureStateV512(els.contentArea, { force: true });
      renderGateNav();
    }
  };

  // Source edits can happen in any Gate. Always rebuild this projection when
  // returning, even when the shared navigation cache holds an older view.
  const priorRestoreCachedGateView = guruRestoreCachedGateView;
  guruRestoreCachedGateView = function (gateId) {
    return gateId === "gate-3" ? false : priorRestoreCachedGateView(gateId);
  };

  document.addEventListener("change", (event) => {
    const select = event.target?.closest?.("[data-g3ro-product]");
    if (!select) return;
    selection.set(state, select.value);
    const product = guruV194Products(state).find(row => row.id === select.value);
    if (product) {
      const ui = guruV194Ui(state);
      ui.selectedProductId = product.id;
      ui.selectedCategoryId = megaPlatformProductCategoryIds(product, state)[0] || "__uncategorized__";
      guruV194PersistProductSelectionV1(state);
    }
    nowGuideMarkWorkspaceChanged({ selectionOnly: true });
    renderGate3Redesign({ productOnly: true });
    els.contentArea.querySelector("[data-g3ro-product]")?.focus({ preventScroll: true });
  }, true);
  // The shared Now guide still points at Gate 3 stage keys. Open the new
  // read-only row without mounting its former inline editor.
  if (typeof nowGuideReveal34 === "function") {
    const priorReveal34 = nowGuideReveal34;
    nowGuideReveal34 = function (item) {
      if (item?.gateId !== "gate-3") return priorReveal34(item);
      const button = document.querySelector(`[data-g3ro-scope="${item.scope || "product"}"] [data-g3-product-stage-toggle="${CSS.escape(item.id)}"]`);
      const detail = button?.closest("details");
      if (detail && !detail.open) detail.open = true;
    };
  }

  const metrikaProductSteps = new Map([
    ["g2-metrika-product-counter", "counter"],
    ["g2-metrika-goals-primary", "goal"],
    ["g2-metrika-product-goals", "conversion"],
  ]);
  const metrikaCompanyCards = new Set(["g2-metrika-company-counter", "g2-metrika-company-goals",
    "g2-metrika-company-internal-filter", "g2-metrika-company-robots"]);
  const priorPrepare = g3ProductJourneyPrepareSource;
  g3ProductJourneyPrepareSource = function (target) {
    priorPrepare(target);
    if (!target) return;
    if (["gate0-fundamental", "gate0-legal"].includes(target.kind)) {
      state._gate0Open = state._gate0Open || {};
      state._gate0Open[target.cardId] = true;
    }
    if (target.productId && (target.kind === "gate4-product-stage" ||
        (target.kind === "gate2-card" && metrikaProductSteps.has(target.cardId)))) {
      const product = guruV194Product(target.productId, state);
      if (product) {
        const ui = guruV194Ui(state);
        ui.selectedProductId = product.id;
        ui.selectedCategoryId = product.categoryId || "__uncategorized__";
      }
    }
    if (target.kind === "gate3-archive" && target.productId) selection.set(state, target.productId);
  };
  const priorFind = g3ProductJourneyFindSource;
  g3ProductJourneyFindSource = function (target) {
    const previous = priorFind(target);
    if (previous || !target) return previous;
    const esc = (value) => CSS.escape(String(value ?? ""));
    if (target.kind === "gate0-fundamental") {
      const rows = platformRows();
      const index = rows.findIndex((row) => text(row.name) === target.rowName);
      return document.querySelector(`[data-mega-card="${esc(target.cardId)}"][data-mega-pv2="fundamental"][data-mega-idx="${index}"][data-mega-field="status"]`)
        || document.querySelector(`[data-card-row="${esc(target.cardId)}"]`);
    }
    if (target.kind === "gate0-legal") return document.querySelector("[data-mega-legal-block]");
    if (target.kind === "gate2-card") {
      if (metrikaCompanyCards.has(target.cardId)) return document.getElementById(target.cardId);
      const step = metrikaProductSteps.get(target.cardId);
      if (step && target.productId) return document.querySelector(
        `[data-g2sb-id="product-yandex-metrika"][data-g2sb-product-id="${esc(target.productId)}"] [data-g2yp-step="${step}"]`);
    }
    if (target.kind === "gate3-archive") return document.querySelector(`[data-g3ro-archive-id="${esc(target.archiveId)}"]`);
    if (target.kind === "gate1-keywords") return document.querySelector(
      `[data-gate1-direct-product-v265="${esc(target.productId)}"]`)
      || document.querySelector(`[data-pv181-demand-product-v262="${esc(target.productId)}"]`)
      || document.querySelector('[data-gate1-toggle-section="pain_jtbd_offer"]')
        ?.closest("section")?.querySelector(".pv181-keyword-empty");
    if (target.kind === "gate4-map-implementation" && target.instanceId)
      return document.querySelector(`[data-g4-map-instance-v290="${esc(target.instanceId)}"]`);
    if (target.kind === "gate4-company-smm") return document.querySelector("[data-g4-smm-strategy-v298], .g4-smm-strategy-v298");
    if (target.kind === "gate4-company-stage") return document.querySelector(`[data-g4five-company-v523] [data-g4-map-stage-v290="${esc(target.stage)}"]`);
    if (target.kind === "gate4-product-stage") {
      const direction = G4_SMM_COMPANY_DIRECTION_BY_5A_V1[target.stage];
      return document.querySelector(
        `[data-g4-product-plan-v1="${esc(target.productId)}"] [data-g4-smm-company-direction="${direction}"]`);
    }
    return null;
  };
})();

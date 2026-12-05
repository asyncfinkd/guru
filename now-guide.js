/* «Сейчас»: временное состояние просмотра, без собственного хранилища. */
let nowGuideReviewKey = "";
let nowGuideContextKey = "";
let nowGuideNavigationTicket = 0;
let nowGuideCancelNavigation = null;
let nowGuideNavigationDispatchDepth = 0;
let nowGuideHighlightedNode = null;
let nowGuideHighlightTimer = 0;
let nowGuideDisplayedPath = [];
let nowGuideDisplayedAllBlocks = [];
let nowGuideDisplayedMissing = [];
let nowGuideGate1NavigationPending = false;
let nowGuideGate1PassiveCalculators = false;
const nowGuideEditedCalculatorWindows = new WeakSet();

// Embedded calculators publish their initial defaults on load. Opening the
// guide is a read action; publish results only after a calculator edit.
function nowGuideInvalidateNavigation(cancelCalendar = true) {
  nowGuideNavigationTicket += 1;
  nowGuideCancelNavigation?.();
  if (cancelCalendar) g6CalendarBrowseRevision += 1;
}
function nowGuideBindCalculatorEdits() {
  if (!nowGuideGate1PassiveCalculators) return;
  document.querySelectorAll("iframe[data-brown-calculator]").forEach((frame) => {
    if (frame.dataset.nowGuideCalculatorBound) return;
    frame.dataset.nowGuideCalculatorBound = "1";
    frame.addEventListener("load", () => {
      const edited = () => nowGuideEditedCalculatorWindows.add(frame.contentWindow);
      const doc = frame.contentDocument;
      if (!doc) return;
      doc.addEventListener("input", edited, true);
      doc.addEventListener("change", edited, true);
      doc.addEventListener("click", (event) => {
        if (event.target.closest('[data-add], [data-remove], [data-action="reset"]')) edited();
      }, true);
    });
  });
}
const nowGuidePreviousApplyBrownCalculatorData = guruApplyBrownCalculatorData;
guruApplyBrownCalculatorData = function (payload) {
  if (nowGuideGate1PassiveCalculators) {
    const edited = [...document.querySelectorAll("iframe[data-brown-calculator]")].some((frame) =>
      new URL(frame.src, location.href).searchParams.get("key") === String(payload?.key || "") &&
      nowGuideEditedCalculatorWindows.has(frame.contentWindow));
    if (!edited) return;
  }
  return nowGuidePreviousApplyBrownCalculatorData.apply(this, arguments);
};
const nowGuideExpanded = new Set();
const nowGuideEphemeralGate7Sections = new Set();
const NOW_STAGE_NAMES = {
  aware: "Узнал (Aware)", appeal: "Понравился (Appeal)",
  ask: "Изучает (Ask)", act: "Покупает (Act)",
  advocate: "Рекомендует (Advocate)",
};
const NOW_GATE_NAMES = {
  "gate-0": "Компания", "gate-1": "Аналитика",
  "gate-2": "Готовность к трафику", "gate-3": "Стратегия и прогнозирование",
  "gate-4": "Реализация", "gate-5": "Оценка и оптимизация",
  "gate-6": "Реализация · Календарь", "gate-7": "Отчёты и задачи",
  "gate-8": "Прогноз",
};
const NOW_GATE5_BLOCKS = [
  ["setup", "Настройка отчётности"], ["input", "Импорт данных и снимки периодов"],
  ["ad", "Рекламная оценка"], ["bridge", "Связка с бизнесом"],
  ["finance", "Финансовая оценка"], ["journal", "Журнал изменений"],
];

// Gate 0 progress uses the visible required path. Company USP has a card and
// status on the page, but never changes the required path or its progress.
function nowGuideGate0Cards(gate) {
  const displayGate = { id: "gate-0", cards: [...(gate.cards || [])] };
  guruV350NormalizeCompanyStrategyCardOrder({ gates: [displayGate] });
  const visible = displayGate.cards.filter((item) =>
    !item._merged &&
    !guruCompanyUspIsCardV1(item) &&
    !(typeof isOfferPsychCard === "function" && isOfferPsychCard(item)) &&
    !(typeof guruPassportMovedGate0CardV527 === "function" &&
      guruPassportMovedGate0CardV527(item)));
  const company = (item) => GATE0_COMPANY_SECTION_TITLES.includes(item.title) ||
    guruV349IsCompanyBrandPurposeCard(item) ||
    guruV351IsCompanyKeywordFoundationCard(item) ||
    gate0DiagnosticScope(item) === "company";
  const product = (item) => GATE0_PRODUCT_SECTION_TITLES.includes(item.title) ||
    gate0DiagnosticScope(item) === "product";
  return [
    ...visible.filter(company),
    ...visible.filter((item) => !company(item) && product(item)),
    ...visible.filter((item) => !company(item) && !product(item)),
  ];
}

function nowGuideSelectedProductFields(workspace = state) {
  const productId = workspace?.project?.gate0ScopeUiV194?.selectedProductId || "";
  const product = productId && guruV194Products(workspace).find((item) => item.id === productId);
  if (!product) return null;
  const categoryId = product.categoryId || "";
  const fields = new Map();
  const allowed = new Set(["jtbd", "segments", "positioning", "usp", "offers"]);
  for (const record of workspace?.project?.gate0ScopedValuesV194 || []) {
    if (!record || !allowed.has(record.field) || record.archived_at) continue;
    const scope = record.scope;
    const rank = scope === "product" && record.product_id === productId ? 3 :
      scope === "category" && categoryId && record.category_id === categoryId ? 2 :
      scope === "project" ? 1 : 0;
    if (!rank) continue;
    const entry = fields.get(record.field);
    if (!entry || rank > entry.rank) fields.set(record.field, {
      rank, filled: Boolean(String(record.value || "").trim()),
    });
    else if (rank === entry.rank && String(record.value || "").trim()) entry.filled = true;
  }
  return fields;
}

function nowGuideGate0MergedCards(gate, owner) {
  // Read the saved statuses of merged cards without changing project data.
  // Legacy search focus had only a hidden flag; its visible company block is
  // the keyword foundation. Offers follow positioning into the product block.
  const owners = {
    "card-4": "card-2", "card-5": "card-2",
    "card-6": "gate0-company-keyword-foundation",
    "card-8": "card-7", "card-9": "card-7",
  };
  const cards = gate.cards || [];
  const ownerId = (card) => {
    let id = card._mergedInto || owners[card.id];
    const visited = new Set([card.id]);
    while (id && !visited.has(id)) {
      visited.add(id);
      const target = cards.find((item) => item.id === id);
      if (!target) return owners[card.id];
      if (!target._merged) return target.id;
      id = target._mergedInto || owners[target.id];
    }
    return owners[card.id];
  };
  return cards.filter((card) => card._merged && ownerId(card) === owner.id);
}

// Compatibility entry points read the same visible-block assessment. Legacy
// merged statuses remain in exports but cannot lower a visible block's status.
function nowGuideGate0MergedStatus(gate, owner, status) {
  return guruNormBlockStatus(status);
}

function nowGuideGate0ProductStatus(card, selectedFields) {
  return guruGate0BlockReadiness(card).status || card.status;
}

function nowGuideGate0Inspect(card) {
  return guruGate0BlockReadiness(card);
}

function nowGuideMissingNode(check, root = document.getElementById("contentArea")) {
  if (!root) return null;
  if (check.members?.length) {
    const candidates = check.members.map(member => ({ member, node: nowGuideMissingNode(member, root) })).filter(entry => entry.node);
    candidates.sort((a, b) => a.node === b.node ? 0 : a.node.compareDocumentPosition(b.node) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1);
    if (candidates.length) {
      // Only transient guide metadata changes. The group follows the first
      // missing cell in the table's current visible order, including sorting.
      const { label, groupedCount, members } = check;
      Object.assign(check, candidates[0].member, { label, groupedCount, members });
      return candidates[0].node;
    }
  }
  if (check.scopeField) return [...root.querySelectorAll(
    `[data-gate0-scope-field-row="${CSS.escape(check.scopeField)}"] [data-gate0-scope-record]`,
  )].find((node) => !node.disabled && !String(node.value || "").trim()) || null;
  try { return check.selector ? root.querySelector(check.selector) : null; }
  catch (_) { return null; }
}

function nowGuideGate0Missing(item) {
  const gate = state.gates.find((gate) => gate.id === item.gateId);
  const owner = gate?.cards.find((card) => card.id === item.id);
  if (!owner) return { items: [{ fallback: true, label: "Заполните блок" }], unresolved: [item.id] };
  const missing = [];
  const unresolved = [];
  for (const source of [owner]) {
    if (source._merged) {
      if (!["ready", "not_required"].includes(guruNormBlockStatus(source.status))) unresolved.push(source.id);
      continue;
    }
    const assessment = nowGuideGate0Inspect(source);
    const sourceStatus = source === owner ? assessment.status : guruNormBlockStatus(source.status);
    if (["ready", "not_required"].includes(sourceStatus)) continue;
    // A hidden legacy field has no editable counterpart merely because its
    // owner contains a similarly named product or company field.
    if (!assessment.missing.length || assessment.unresolved) {
      unresolved.push(source.id);
      continue;
    }
    for (const check of assessment.missing) {
      const node = nowGuideMissingNode(check);
      if (document.querySelector(`details.gate0-card[data-card-row="${CSS.escape(owner.id)}"]`) &&
          (!node || node.disabled || node.readOnly)) {
        unresolved.push(source.id);
        continue;
      }
      missing.push({ ...check, label: nowGuideSafeText(check.label), cardId: owner.id });
    }
  }
  const unique = [...new Map(missing.map((check) => [check.selector || check.scopeField, check])).values()];
  if (unresolved.length || !unique.length) unique.push({ fallback: true, label: "Заполните блок" });
  return { items: unique, unresolved };
}

// Other gates can register a provider without changing rendering or focus.
const nowGuideMissingProviders = new Map([["gate-0", nowGuideGate0Missing], ["gate-1", nowGuideGate1Missing], ["gate-2", nowGuideGate2Missing], ["gate-3", nowGuideGate3Missing], ["gate-4", nowGuideGate4Missing]]);
function nowGuideMissingDetails(item) {
  const provider = item && nowGuideMissingProviders.get(item.gateId);
  if (!provider) return null;
  if (item.id === GURU_SITE_FOOTER_ID_V497) {
    if (item.status === "ready") return { text: "Отмечено «Реализовано»", items: [], unresolved: [] };
    if (item.status === "not_required") return { text: "Отмечено «Не учитывать»", items: [], unresolved: [] };
    return { reasons: [{
      reason: "Решение по футеру не выбрано.",
      label: "Выберите «Реализовано» или «Не учитывать»",
      selector: "#g1-site-audit-implemented-" + item.id,
    }], items: [], unresolved: [] };
  }
  if (item.status === "not_required") return { text: "Не требуется", items: [], unresolved: [] };
  if (item.status === "ready") return { text: "Всё заполнено", items: [], unresolved: [] };
  const details = provider(item);
  return { ...details, items: nowGuideGroupMissing(details.items) };
}

function nowGuideMissingHtml(item, details = nowGuideMissingDetails(item)) {
  nowGuideDisplayedMissing = details?.items || [];
  if (!details) return "";
  if (details.text) return `<div class="now-guide-missing" aria-live="polite">${details.text}</div>`;
  if (details.reasons?.length) return `<div class="now-guide-missing" aria-live="polite">${guruFooterReasonListV499(details.reasons)}</div>`;
  return `<div class="now-guide-missing" aria-live="polite"><span>Не хватает:</span><ul>${details.items.slice(0, 3)
    .map((check, index) => `<li>${check.informational ? escapeHtml(check.label) : `<button type="button" data-now-missing="${index}">${escapeHtml(check.label)}</button>`}</li>`).join("")}</ul>${details.items.length > 3
    ? `<span>и ещё ${details.items.length - 3} групп</span>` : ""}</div>`;
}

// Gate 1 and Gate 2 readers also isolate legacy calculators which read the
// global workspace. No normalisation or deferred save escapes this view.
function nowGuideGate12WithView(calculate, view) {
  const live = state;
  if (view !== live && !nowGuidePrivateSourcesV1.has(view))
    nowGuidePrivateSourcesV1.set(view, nowGuideSourceWorkspaceV1(live));
  const microtask = window.queueMicrotask;
  const frame = window.requestAnimationFrame;
  const idle = window.requestIdleCallback;
  const preferences = guruScheduleUiPreferenceSave;
  // A product selector overlays the selected product on an already isolated
  // Gate 1/2 view. Nested readiness readers must reuse that private overlay:
  // cloning the entire workspace for every product blocks the main thread.
  if (nowGuideReadPass) {
    let privateViews = nowGuideReadPass.get("gate12-private-views");
    if (!privateViews) nowGuideReadPass.set("gate12-private-views", privateViews = new WeakSet());
    privateViews.add(view);
  }
  state = view;
  window.queueMicrotask = () => {};
  window.requestAnimationFrame = () => 0;
  window.requestIdleCallback = () => 0;
  guruScheduleUiPreferenceSave = () => {};
  try { return calculate(view); }
  finally {
    state = live;
    window.queueMicrotask = microtask;
    window.requestAnimationFrame = frame;
    window.requestIdleCallback = idle;
    guruScheduleUiPreferenceSave = preferences;
  }
}
function nowGuideGate12Read(calculate, workspace = state) {
  const previous = guruReadinessCollector;
  const missing = [];
  try {
    return nowGuideWithReadPass(() => {
      const view = nowGuidePrivateView(workspace);
      const status = guruExportWithoutPersistenceV223(() =>
        nowGuideGate12WithView((view) => {
          guruReadinessCollector = missing;
          return calculate(view);
        }, view));
      return { status, missing };
    });
  } catch (_) {
    return { status: null, missing: [], unresolved: true };
  } finally { guruReadinessCollector = previous; }
}

function nowGuideGate1Items(gate) {
  return nowGuideGate12Read((workspace) => {
    const source = workspace.gates.find((item) => item.id === gate.id);
    const sections = getGate1Sections(source, source.cards).filter((section) => !section.hidden);
    const productId = workspace.project?.gate0ScopeUiV194?.selectedProductId || "";
    const product = productId ? guruV194Product(productId, workspace) : null;
    const relevant = (card) => gate1LandingCardRelevantV235(card, product, { workspace });
    const descriptor = (card) => ({ id: card.id, title: guruPageCardTitleV2(card), kind: "card" });
    const groups = { seo: [], structure: [], legal: [] };
    for (const card of sections.find((section) => section.key === "site_audit")?.allInnerCards || []) {
      if (card._merged || !relevant(card) || !getGate1CardMode(card) || getGate1CardMode(card) === "page_audit_summary") continue;
      (groups[gate1CompanyAuditGroupV299(card)] || groups.structure).push(descriptor(card));
    }
    const section = (id, title, calculate) => ({ id, title, kind: "gate1-section", calculate });
    const items = [
      section("company_demand_positioning", "Спрос", "company-demand"),
      ...groups.seo,
      ...(projectComparisonStatus().total
        ? [{ id: "project-comparison", title: "Сравнение проекта", kind: "comparison" }]
        : []),
      section("gate1-seo-v300-company-webmaster", "Яндекс Вебмастер · Компания", "webmaster-company"),
      { id: "interactive-tool", title: "Собственный интерактивный инструмент", kind: "gate1-tool" },
      { id: "target-audience", title: "Целевая аудитория", kind: "audience" },
      ...(groups.legal.length ? gate1CompanyStructureOrder(groups.structure, groups.legal, card => card.id) : groups.structure),
      ...sections.filter((entry) => entry.bare).flatMap((entry) => entry.allInnerCards || [])
        .filter((card) => !card._merged && relevant(card) && getGate1CardMode(card)).map(descriptor),
    ];
    if (productId) items.push(
      section("gate1-seo-v300-product-webmaster", "Яндекс Вебмастер · Продукт/Услуга", "webmaster-product"),
      section("pain_jtbd_offer", "Спрос, ценность, позиционирование · Продукт/Услуга", "product-demand"),
      { id: "project-comparison-product", title: "Сравнение проектов · Продукт/Услуга", kind: "product-comparison", productId },
    );
    const productCard = source.cards.find((card) => card.id === "card-24");
    const productRow = productId && productCard && relevant(productCard)
      ? productCard.pageRows?.find((row) => row.catalogItemIdV189 === productId) : null;
    if (productRow) {
      GOAT_PRODUCT_COUNTED_SECTIONS_V553.forEach((section, index) => {
        if (!goatProductSectionExcludedV553(productRow, section)) items.push({
          id: `card-24:${section}`, title: GOAT_PRODUCT_COUNTED_SECTION_TITLES_V553[index], kind: "product-card-section",
          section, productId,
        });
      });
    }
    if (sections.some((entry) => entry.key === "unit_economics"))
      items.push({ id: "unit-economics", title: "Юнит-экономика", kind: "unit" });
    return [...new Map(items.map((item) => [`${item.kind}:${item.id}`, item])).values()];
  }).status || [];
}

let nowGuideGate1Trace = null;
function nowGuideGate1PageTarget(row, field, title = "") {
  if (!nowGuideGate1Trace?.card) return undefined;
  const { card, rows } = nowGuideGate1Trace;
  const index = rows.indexOf(row);
  if (index < 0) return undefined;
  const key = field.kind === "row" ? field.field : field.key;
  return { selector: field.kind === "row"
      ? `[data-gate1-page-card-id="${CSS.escape(card.id)}"][data-gate1-page-index="${index}"][data-gate1-page-field="${CSS.escape(key)}"]`
      : `[data-page-context-card-id="${CSS.escape(card.id)}"][data-page-context-index="${index}"][data-page-context-key="${CSS.escape(key)}"]`,
    label: `${guruPageRowNameV2(card, row, card.pageRows?.indexOf(row))}: ${title || field.label || key}` };
}

function nowGuideGate1UnitTarget(data, step, field) {
  const entry = nowGuideGate1Trace?.unitEntries?.find(({ item }) => item.steps?.[step.key] === data);
  return entry ? { selector: `[data-uv130-item="${entry.index}"][data-uv130-step="${CSS.escape(step.key)}"][data-uv130-field="${CSS.escape(field.k)}"]`,
    label: `${entry.item.name}: ${field.l}` } : undefined;
}

function nowGuideGate1EditorHtml(item) {
  return nowGuideGate12Read((workspace) => {
    if (item.kind === "card") return cardUserFieldsHtml(workspace.gates.find((gate) => gate.id === "gate-1").cards.find((card) => card.id === item.id));
    if (item.kind === "gate1-tool") return gate1SeoInteractiveToolHtmlV305(gate1SeoInteractiveToolStoreV305(workspace));
    if (item.kind === "comparison") return projectComparisonHtml();
    if (item.kind === "product-comparison") return projectComparisonProductHtml();
    if (item.kind === "audience") return targetAudienceHtml();
    if (item.kind === "unit") return g1RenderUnitEconomics();
    if (item.calculate === "company-demand") return gate1CompanySemanticsHtmlV264(workspace);
    if (item.calculate === "product-demand") return g1RenderPainOffer();
    if (item.calculate === "webmaster-company") return gate1WebmasterCompanyHtmlV295();
    if (item.calculate === "webmaster-product") return gate1WebmasterProductHtmlV295();
    if (item.calculate === "blog-company") return gate1BlogCompanyHtmlV304(gate1BlogStoreV304(workspace, true));
    if (item.calculate === "blog-product") return gate1BlogProductHtmlV304(gate1BlogStoreV304(workspace, true), guruV194SelectedProduct(workspace));
    return "";
  }).status || "";
}

function nowGuideGate1Assessment(item, workspace = state) {
  return nowGuideGate12Read((view) => {
    const previous = nowGuideGate1Trace;
    try {
      if (item.kind === "product-card-section") {
        const row = view.gates.find((gate) => gate.id === "gate-1")?.cards
          .find((card) => card.id === "card-24")?.pageRows
          ?.find((entry) => entry.catalogItemIdV189 === item.productId);
        return row && !goatProductSectionExcludedV553(row, item.section)
          ? goatProductCardStatusV514(row, item.section) : null;
      }
      if (item.kind === "card") {
        const card = view.gates.find((gate) => gate.id === "gate-1")?.cards.find((card) => card.id === item.id);
        if (!card) return null;
        const rows = [...(card.pageRows || [])];
        nowGuideGate1Trace = { card, rows };
        // Product page editors show only the selected product's content.
        if (gate1LandingCardKindV234(card)) {
          const id = view.project?.gate0ScopeUiV194?.selectedProductId;
          const visibleRows = rows.filter((row) => row.catalogItemIdV189 === id);
          if (!visibleRows.length) return "not_started";
          const savedRows = card.pageRows;
          const savedStatus = card.status;
          card.pageRows = visibleRows;
          try {
            recalculateStatusForCard(card, view);
            return card.status;
          } finally {
            card.pageRows = savedRows;
            card.status = savedStatus;
          }
        }
        recalculateStatusForCard(card, view);
        return card.status;
      }
      if (item.kind === "gate1-tool") return gate1SeoInteractiveToolStatusV305(gate1SeoInteractiveToolStoreV305(view));
      if (item.kind === "comparison") return projectComparisonStatus().status;
      if (item.kind === "product-comparison") return projectComparisonProductStatus(ensureProjectComparisonProduct(item.productId)).status;
      if (item.kind === "audience") return targetAudienceStatus(ensureTargetAudience()).status;
      if (item.kind === "unit") {
        const id = view.project?.gate0ScopeUiV194?.selectedProductId;
        const entries = (ensureUnitV130().items || []).map((item, index) => ({ item, index }))
          .filter(({ item }) => item.product_id === id);
        nowGuideGate1Trace = { unitEntries: entries };
        if (gate1FilterShowAll(view) || !id) return getUnitEconomicsStatus();
        return uv130AggregateStatus(entries.map(({ item }) => uv130ItemStatus(item)));
      }
      if (item.calculate === "company-demand") return gate1CompanyDemandPositioningCompletionV357(view).status;
      if (item.calculate === "product-demand") return getPainOfferStatus();
      if (item.calculate === "webmaster-company") return gate1WebmasterOverallV295(view).readiness;
      if (item.calculate === "webmaster-product") {
        const id = view.project?.gate0ScopeUiV194?.selectedProductId;
        const value = guruReadinessValue(gate1WebmasterProductV295(id, view, false)?.landingIndexed,
          { selector: '[data-g1-webmaster-product-v295="landingIndexed"]', label: "Результат" });
        return value === "yes" ? "ready" : value === "no" ? "problem" : "not_started";
      }
      if (item.calculate === "blog-company") return gate1BlogCompanyStatusV304(gate1BlogStoreV304(view, true));
      if (item.calculate === "blog-product") return gate1BlogProductStatusV304(
        gate1BlogStoreV304(view, true).articles, view.project?.gate0ScopeUiV194?.selectedProductId || "");
      return null;
    } finally { nowGuideGate1Trace = previous; }
  }, workspace);
}

function nowGuideGate1Missing(item) {
  if (item.kind === "product-card-section") return {
    items: [{ selector: `[data-goat-product-section-card-v514="${CSS.escape(item.section)}"] > summary`,
      label: `Заполните блок «${item.title}»` }], unresolved: [],
  };
  const assessment = nowGuideGate1Assessment(item);
  if (item.id === "card-28") {
    const card = findCard(item.id);
    if (card && guruDeliveryAudit(card).target)
      return { items: [{ selector: "[data-delivery-audit-summary] a", label: "Откройте исходные данные в Gate 0" }], unresolved: [] };
  }
  const template = document.createElement("template");
  template.innerHTML = nowGuideGate1EditorHtml(item);
  const checks = assessment.missing.filter(Boolean).flatMap((check) => {
    const node = nowGuideMissingNode(check, template.content);
    if (!node || node.disabled || node.readOnly || (node.tagName === "SELECT" && node.options.length < 2)) return [];
    const label = check.label || node.closest("label")?.querySelector("span, strong")?.textContent || "Заполните поле";
    return [{ ...check, label: nowGuideSafeText(label) }];
  });
  const unique = [...new Map(checks.filter((check) => check.selector).map((check) => [check.selector, check])).values()];
  return unique.length ? { items: unique, unresolved: [] }
    : { items: [{ fallback: true, label: "Заполните блок" }], unresolved: [item.id] };
}

function nowGuideGate2Missing(item) {
  const result = nowGuideGate12Read((workspace) => {
    const unit = g2s4Units(workspace).find((unit) => unit.id === item.id && unit.productId === (item.productId || ""));
    if (!unit) return null;
    return unit.def ? g2wStatus(unit.def, unit.productId, workspace)
      : g2ServiceBlockStatus(unit.config, unit.productId, workspace);
  });
  const config = G2_SERVICE_BLOCK_CONFIGS.get(item.id);
  const wizardId = config?.wizardUnitId || item.wizardId;
  const root = config ? `[data-g2sb-id="${CSS.escape(item.id)}"]`
    : `[data-g2w-card-view="${CSS.escape(wizardId)}"]`;
  const checks = result.missing.filter((check) => check && (
    check.serviceId === item.id || check.wizardId === wizardId)).map((check) => {
    if (check.stepId) {
      const index = config ? config.steps.findIndex((step) => step.step_id === check.stepId)
        : g2wDef(wizardId).steps.findIndex((step) => step[0] === check.stepId);
      if (index < 0) return null;
      const name = config ? nowGuideGate12Read((workspace) =>
        g2ServiceBlockStepValue(config, config.steps[index], "what", item.productId, workspace)).status
        : g2wDef(wizardId).steps[index][1];
      return { selector: config ? `${root} [data-g2sb-step-id="${CSS.escape(check.stepId)}"]`
        : `${root} .g2w-step:nth-child(${index + 1})`,
        label: `Шаг ${String(index + 1).padStart(2, "0")}: ${nowGuideSafeText(name)}`, step: true };
    }
    if (item.id === "company-domain" && typeof g2AutoSiteRun === "function")
      return { selector: `${root} [data-g2-auto-site]`, label: "Проверить сайт: получить актуальный результат автоматически", step: true };
    return { selector: `${root} .g2w-verify`, label: "Проверка результата: подтвердите работу настройки", step: true };
  }).filter(Boolean);
  const unique = [...new Map(checks.map((check) => [check.selector, check])).values()];
  return unique.length ? { items: unique, unresolved: [] }
    : { items: [{ fallback: true, label: "Заполните блок" }], unresolved: [item.id] };
}

function nowGuideGate1Node(item) {
  const root = document.getElementById("contentArea");
  if (!root) return null;
  if (item.kind === "product-card-section") return root.querySelector(
    `[data-card="card-24"] [data-goat-product-section-card-v514="${CSS.escape(item.section)}"] > summary`)
    || root.querySelector('[data-card="card-24"] > .g1-card-header');
  if (item.kind === "card") return root.querySelector(`[data-card="${CSS.escape(item.id)}"] > .g1-card-header`);
  if (item.kind === "gate1-tool") return root.querySelector("[data-g1-seo-interactive-tool-v305] > header");
  if (item.kind === "gate1-section") return root.querySelector(`[data-gate1-toggle-section="${CSS.escape(item.id)}"]`);
  if (item.kind === "product-comparison") return root.querySelector("[data-project-comparison-product-toggle]");
  if (item.kind === "unit") return root.querySelector('[data-gate1-toggle-section="unit_economics"]');
  return root.querySelector(item.kind === "comparison" ? "[data-project-comparison-toggle]" : "[data-target-audience-toggle]");
}

function nowGuideGate1Refresh(items, assessed = false) {
  if (activeGateId !== "gate-1") return;
  if (!nowGuideReadPass) return nowGuideWithReadPass(() => nowGuideGate1Refresh(items, assessed));
  items ||= nowGuideGate1Items(state.gates.find((gate) => gate.id === "gate-1"));
  for (const item of items) {
    if (item.kind === "product-card-section") continue;
    const header = nowGuideGate1Node(item);
    const badge = header?.querySelector(".status-pill");
    if (!badge) continue;
    const status = assessed ? item.status : nowGuideGate1Assessment(item).status;
    if (!status) continue;
    badge.className = `status-pill status-${guruNormBlockStatus(status)}`;
    badge.textContent = item.kind === "card" ? g1CardStatusLabel({ ...findCard(item.id), status })
      : STATUS_LABELS[status] || nowGuideStatusText(guruNormBlockStatus(status));
  }
}

// Guide disclosure is DOM state. Legacy accordion preferences and project
// data are not written when the guide opens a lazily rendered editor.
function nowGuideGate1Reveal(item) {
  let header = nowGuideGate1Node(item);
  if (!header) return false;
  const article = header.closest("[data-card]");
  const cardToggle = article?.querySelector(":scope > [data-gate1-toggle-card]");
  if (cardToggle && cardToggle.getAttribute("aria-expanded") !== "true") {
    if (!gate1ToggleMountedAccordionV302(cardToggle, true, "card")) return false;
    guruAutosizeProgressively(gate1AccordionBodyV302(article, "card"));
  }
  if (item.kind === "product-card-section") {
    const block = article?.querySelector(
      `[data-goat-product-section-card-v514="${CSS.escape(item.section)}"]`);
    if (block) { block.open = true; header = block.querySelector(":scope > summary"); }
  }
  const section = header.closest(".g1-section");
  if (section && !section.querySelector(":scope > .g1-section-body") && item.kind === "gate1-section") {
    const html = nowGuideGate12Read(() => item.calculate === "company-demand"
      ? gate1CompanySemanticsHtmlV264(state)
      : item.calculate === "product-demand" ? g1RenderPainOffer() : "").status;
    if (html) {
      section.insertAdjacentHTML("beforeend", `<div class="g1-section-body"><div class="g1-route">${html}</div></div>`);
      bindCardInputs(); bindPainOfferRouteEvents();
    }
  }
  // Unit content is also lazy; use its existing renderer and bind handlers
  // after leaving the protected read view.
  if (section && item.kind === "unit" && !section.querySelector(":scope > .g1-section-body")) {
    const html = nowGuideGate12Read(() => g1RenderUnitEconomics()).status;
    section.insertAdjacentHTML("beforeend", `<div class="g1-section-body">${html}</div>`);
    bindUnitEconomicsRouteEvents();
  }
  window.GuruBlockTitles?.refresh(section || article || els.contentArea);
  for (let parent = header.parentElement; parent && parent !== els.contentArea; parent = parent.parentElement) {
    if (parent.matches(".g1-section, .analytics-subblock, .g1-card")) {
      parent.classList.add("is-open");
      parent.classList.remove("is-collapsed");
      const body = parent.querySelector(":scope > .g1-section-body, :scope > .g1-card-body, :scope > .pv140-product-body, :scope > .project-comparison-body, :scope > .target-audience-body");
      if (body) body.hidden = false;
      parent.querySelector(":scope > button[aria-expanded]")?.setAttribute("aria-expanded", "true");
    }
  }
  nowGuideBindCalculatorEdits();
  return true;
}

// A read pass shares the existing render cache. Its results never survive a
// render/input cycle and are never written to the workspace.
let nowGuideReadPass = null;
let nowGuideRegistryCache = null;
let nowGuideMissingPresentationV1 = null;
let nowGuideWorkspaceRevision = 0;
let nowGuideNavigationSnapshot = null;
let nowGuideNavigationSnapshotActive = false;
let nowGuideNextWorkspaceId = 0;
const nowGuidePrivateSourcesV1 = new WeakMap();
function nowGuideSourceWorkspaceV1(workspace = state) {
  return nowGuidePrivateSourcesV1.get(workspace) || workspace;
}
function nowGuideIsImplementationPicker(node) {
  return activeView === "gate" && activeGateId === "gate-4" &&
    Boolean(node?.matches?.("[data-gate0-scope-product-select], [data-gate0-scope-category-select], [data-g4-product-pick-select]"));
}
function nowGuideIsProductSelectionV1(node) {
  return Boolean(node?.matches?.('[data-gate0-scope-product-select], [data-gate0-scope-category-select], [data-g3ro-product], [data-g4-product-pick-select], [data-g5-product-pick-select], [data-g6-product-pick-select], [data-g8-product-pick-select], [data-g6-calendar-view][name="productId"], [data-g6-calendar-view][name="scope"]'));
}
let nowGuideScopeCacheV1 = null;
const nowGuideRegistryHistoryV1 = new WeakMap();
const nowGuideWorkspaceIds = new WeakMap();
function nowGuideMarkWorkspaceChanged(options = {}) {
  if (!options.selectionOnly) nowGuideWorkspaceRevision += 1;
  nowGuideNavigationSnapshot = null;
  nowGuideReadPass?.delete("data-versions");
  if (!options.keepMissingDetails) nowGuideMissingPresentationV1 = null;
}
// A revision belongs to the screen, not the project. Input, saves and
// programmatic changes all invalidate the guide without serializing a large
// workspace just to decide whether its cached assessment is still current.
for (const type of ["input", "change"])
  window.addEventListener(type, event => {
    if (!event.target?.closest?.("#contentArea") || event.target.closest("[data-g4-message-editor], [data-g4-message-review], [data-stage-form]") ||
        event.target.closest("[data-company-competitor-form], [data-company-filter-search], [data-company-query-search], [data-mega-platform-picker], " + GURU_PASSPORT_DRAFT_SELECTOR)) return;
    nowGuideMarkWorkspaceChanged({ selectionOnly: nowGuideIsProductSelectionV1(event.target), keepMissingDetails: Boolean(event.target.matches?.(
      "[data-goat-product-implemented-v554], [data-goat-product-exclude-v553]")) });
  }, true);
let nowGuideSearchSaveFrame = 0;
function nowGuideSearchAfterSave() {
  if (nowGuideSearchSaveFrame || state?.ui?.nowGuideV1?.goal !== "search-launch") return;
  nowGuideSearchSaveFrame = requestAnimationFrame(() => {
    nowGuideSearchSaveFrame = 0;
    const panel = document.getElementById("nowGuide");
    const area = state?.gates && nowGuideArea();
    if (state?.ui?.nowGuideV1?.goal !== "search-launch" || area?.scope !== "product" ||
        panel?.querySelector("[data-now-search-action]")?.dataset.product !== area.productId) return;
    const position = nowGuidePlainRead(view => nowGuideSearchPosition(view,area.productId));
    nowGuideUpdateSearchPanel(panel,area,position);
  });
}
const nowGuidePreviousFlashSaving = flashSaving;
flashSaving = function (...args) {
  nowGuideMarkWorkspaceChanged({ keepMissingDetails: Boolean(args[0]?.productSelectorProductId) });
  nowGuideSearchAfterSave();
  return nowGuidePreviousFlashSaving.apply(this, args);
};
const nowGuidePreviousSaveState = saveState;
saveState = function (...args) {
  nowGuideMarkWorkspaceChanged();
  nowGuideSearchAfterSave();
  return nowGuidePreviousSaveState.apply(this, args);
};
// Product selection or input inside a temporary projection also invalidates
// its private view before the next assessment in the same read pass.
for (const type of ["input", "change"]) document.addEventListener(type, (event) => {
  if (event.target?.closest?.("#contentArea") && !event.target.closest(GURU_PASSPORT_DRAFT_SELECTOR + ", [data-g4-message-editor], [data-g4-message-review], [data-stage-form]")) {
    nowGuideReadPass?.delete("gate12-views");
    nowGuideReadPass?.delete("data-versions");
  }
}, true);
function nowGuideWithReadPass(calculate) {
  if (nowGuideReadPass) return calculate();
  const previousCache = guruRenderReadCacheV470;
  nowGuideReadPass = new Map();
  guruRenderReadCacheV470 ||= guruCreateRenderReadCacheV470();
  try { return calculate(); }
  finally { nowGuideReadPass = null; guruRenderReadCacheV470 = previousCache; }
}
function nowGuidePrivateView(workspace) {
  if (nowGuideNavigationSnapshot?.view === workspace) return workspace;
  if (nowGuideReadPass.get("gate12-private-views")?.has(workspace)) return workspace;
  let views = nowGuideReadPass.get("gate12-views");
  if (!views) nowGuideReadPass.set("gate12-views", views = new WeakMap());
  const ui = workspace?.project?.gate0ScopeUiV194;
  const context = `${ui?.selectedProductId || ""}:${ui?.selectedCategoryId || ""}:${nowGuideWorkspaceRevision}:${nowGuideSourceWorkspaceV1(state)?._guruDurableMutationAt || ""}:${g6CalendarClock().day}`;
  if (nowGuideNavigationSnapshotActive &&
      nowGuideNavigationSnapshot?.workspace === workspace &&
      nowGuideNavigationSnapshot.context === context)
    return nowGuideNavigationSnapshot.view;
  let entry = views.get(workspace);
  if (!entry || entry.context !== context) {
    entry = { context, view: guruExportDiagnosticCloneV223(workspace) };
    nowGuidePrivateSourcesV1.set(entry.view, nowGuideSourceWorkspaceV1(workspace));
    views.set(workspace, entry);
    views.set(entry.view, entry);
  }
  if (nowGuideNavigationSnapshotActive && workspace === state)
    nowGuideNavigationSnapshot = { workspace, context, view: entry.view };
  return entry.view;
}
function nowGuidePlainRead(calculate) {
  return nowGuideWithReadPass(() => guruExportWithoutPersistenceV223(() => nowGuideGate12WithView(calculate,
    nowGuidePrivateView(state))));
}

function nowGuidePlainAssessment(calculate) {
  const missing = [];
  const previous = guruReadinessCollector;
  let status;
  try {
    status = nowGuidePlainRead(() => {
      guruReadinessCollector = missing;
      return calculate();
    });
  } finally { guruReadinessCollector = previous; }
  return { status, missing };
}

function nowGuideDataVersion() {
  let versions = nowGuideReadPass?.get("data-versions");
  if (!versions && nowGuideReadPass) nowGuideReadPass.set("data-versions", versions = new WeakMap());
  const ui = state?.project?.gate0ScopeUiV194;
  const context = `${activeProjectId || ""}:${ui?.selectedProductId || ""}:${ui?.selectedCategoryId || ""}:${nowGuideWorkspaceRevision}:${nowGuideSourceWorkspaceV1(state)?._guruDurableMutationAt || ""}:${g6CalendarClock().day}`;
  if (!state || typeof state !== "object") return `empty:${context}`;
  const previous = versions?.get(state);
  if (previous?.context === context) return previous.version;
  const source = nowGuideSourceWorkspaceV1(state);
  if (!nowGuideWorkspaceIds.has(source)) nowGuideWorkspaceIds.set(source, ++nowGuideNextWorkspaceId);
  const version = `${nowGuideWorkspaceIds.get(source)}:${context}`;
  versions?.set(state, { context, version });
  return version;
}

function nowGuideGroupMissing(items) {
  const groups = new Map();
  const unique = [...new Map((items || []).map(check => [check.selector || check.scopeField || check.label, check])).values()];
  let tables;
  for (const check of unique) {
    let group = check.group;
    if (!group && check.selector) {
      const node = nowGuideMissingNode(check);
      const row = node?.closest("tr");
      const table = row?.closest("table");
      const cell = node?.closest("td");
      if (table && cell) {
        tables ||= [...document.querySelectorAll("#contentArea table")];
        const column = [...row.children].indexOf(cell);
        const heading = table.querySelector("thead tr")?.children[column];
        // Comparison headers contain edit controls and a Delete button. Only
        // the competitor name belongs in the guide's missing-field summary.
        const label = (heading?.querySelector(".g1bp-head-actions-v543 strong") || heading)?.textContent.trim();
        if (label) group = { key: `table-${tables.indexOf(table)}-${column}`, label: `${label}: не заполнено`,
          row: [...table.rows].indexOf(row), total: table.querySelectorAll("tbody tr").length };
      }
      // Structured list editors expose stable field and record identifiers.
      if (!group) {
        const field = check.selector.match(/\[data-([^\]]*(?:field|key|col))="([^"]+)"\]/g)?.at(-1);
        const record = check.selector.match(/\[data-([^\]]*(?:record|row-id|index|item))="([^"]+)"\]/)?.[0];
        if (field && record) group = { key: check.selector.replace(record, "[row]").replace(/index="\d+"/g, 'index="row"'),
          row: record, label: check.label.replace(/^(?:.*: запись \d+, |.*: |.*?, )/, "") + ": не заполнено" };
      }
    }
    const key = group?.key || Symbol();
    if (!groups.has(key)) groups.set(key, { first: check, group, rows: new Set(), members: [] });
    groups.get(key).rows.add(group?.row ?? check.selector ?? check.scopeField ?? key);
    groups.get(key).members.push(check);
  }
  return [...groups.values()].map(({ first, group, rows, members }) => {
    if (!group || rows.size === 1) return first;
    const count = rows.size;
    const label = group.noun === "слов" ? `Спрос: у ${count} из ${group.total} слов нет метрик`
      : group.key === "catalog-url-products" ? `Каталог: URL не указан у ${count} товаров`
      : `${group.label} у ${count}${group.total ? ` из ${group.total}` : ""} записей`;
    return { ...first, label, groupedCount: count, members };
  });
}

function nowGuideGate3Stages() {
  return nowGuidePlainRead(() => {
    const product = g3ProductJourneySelected(state);
    return product ? g3ProductJourneyStages(g3ProductJourneySnapshot(product)) : [];
  }) || [];
}
const nowGuidePreviousJourneyStages = g3ProductJourneyStages;
g3ProductJourneyStages = function (...args) {
  return nowGuidePreviousJourneyStages.apply(this, args).map(stage => ({ ...stage,
    title: activeGateId === "gate-3" ? NOW_STAGE_NAMES[stage.key] || stage.title : stage.title }));
};
function nowGuideSourceHint(target, label) {
  if (!target) return null;
  const path = nowGuideDisplayedAllBlocks.length ? nowGuideDisplayedAllBlocks : nowGuideDisplayedPath;
  const owner = target.gateId === "gate-0" ? path.find(item => item.gateId === target.gateId &&
    item.id === (target.cardId || (target.kind === "gate0-scoped" ? "card-2" : "card-7")))
    : target.kind === "gate1-unit" ? path.find(item => item.gateId === "gate-1" && item.kind === "unit")
    : target.kind === "gate1-page" ? path.find(item => item.gateId === "gate-1" && item.id === target.cardId)
    : target.kind === "gate1-analysis" ? path.find(item => item.gateId === "gate-1" && item.calculate === "product-demand")
    : target.kind === "gate4-campaign" ? path.find(item => item.gateId === "gate-4" && item.id === target.channelKey) : null;
  if (!owner) return null;
  let checks = owner.gateId === "gate-0" ? guruGate0BlockReadiness(findCard(owner.id)).missing
    : owner.gateId === "gate-1" ? nowGuideGate1Assessment(owner).missing : [];
  if (target.kind === "gate0-landing") checks = checks.filter(check => check?.selector?.includes(`data-mega-url-id="${CSS.escape(target.productId)}"`) || check?.selector?.includes(`data-mega-product-id="${CSS.escape(target.productId)}"`));
  if (target.kind === "gate0-channel") checks = checks.filter(check => check?.selector?.includes(`data-mega-section="channels"`) && check.selector.includes(`data-mega-idx="${target.channelIndex || 0}"`));
  if (target.kind === "gate1-page") checks = checks.filter(check => check?.selector?.includes(`index="${target.rowIndex}"`) &&
    (!(target.contextKey || target.rowField) || check.selector.includes(`="${CSS.escape(target.contextKey || target.rowField)}"`)));
  if (target.kind === "gate1-unit") checks = checks.filter(check => check?.selector?.includes(`data-uv130-step="${target.step || "ltv"}"`));
  if (target.kind === "gate0-scoped") checks = checks.filter(check =>
    (target.recordId && check?.selector?.includes(CSS.escape(target.recordId))) || check?.scopeField === target.field ||
    check?.selector?.includes(`data-gate0-scope-add="${CSS.escape(target.field)}"`) ||
    check?.selector?.includes(`data-gate0-scope-draft="${CSS.escape(target.field)}"`));
  const editor = document.createElement("template");
  editor.innerHTML = owner.gateId === "gate-1" ? nowGuideGate1EditorHtml(owner)
    : owner.gateId === "gate-0" ? nowGuidePlainRead(() => cardUserFieldsHtml(findCard(owner.id))) : "";
  const check = checks.find(check => {
    if (!check?.selector && !check?.scopeField) return false;
    const node = editor ? nowGuideMissingNode(check, editor.content) : nowGuideMissingNode(check);
    return node && !node.disabled && !node.readOnly && node.matches("input,textarea,select,button");
  });
  if (!check) return null;
  const name = nowGuideSafeText(check.label);
  return { ...check, label: name.startsWith(label) ? name : `${label}: ${name}`, sourceItem: owner };
}
function nowGuideGate3Missing(item) {
  const stage = nowGuideGate3Stages().find(stage => stage.key === item.id);
  const items = [], unresolved = [];
  for (const cell of stage?.cells || []) {
    if (guruV185Text(cell.value)) continue;
    const check = nowGuideSourceHint(cell.target, cell.label);
    if (check) items.push(check);
    else if (item.id === "advocate") {
      // Describe the source already shown by this cell. A retired editor
      // cannot be made actionable by linking to an unrelated product field.
      const removed = /источник удалён/i.test(cell.source || "");
      items.push({ informational: true, label: `${cell.label}: ${removed ? "источник удалён" :
        `${nowGuideSafeText(cell.source)}. Нет поля для заполнения: нужно решение`}` });
      unresolved.push(cell.label);
    } else unresolved.push(cell.label);
  }
  if (item.id !== "advocate" && (unresolved.length || !items.length)) items.push({ fallback: true, label: "Заполните блок" });
  return { items, needsDecision: item.id === "advocate" && items.length > 0 && items.every(check => check.informational),
    unresolved: unresolved.length ? [item.id] : [] };
}

let nowGuideGate4Trace = null;
function nowGuideGate4CampaignTarget(field, label = "") {
  const item = nowGuideGate4Trace;
  if (!item) return undefined;
  return { selector: `[data-g4c2-product="${CSS.escape(item.productId)}"][data-g4c2-key="${CSS.escape(item.id)}"][data-g4c2-field="${field}"]`, field, label };
}
function nowGuideGate4SearchTarget(product, row, index, field) {
  const prefix = `[data-g4sb-product="${CSS.escape(product)}"]`;
  return { selector: ["col2", "col3", "col4"].includes(field)
    ? `${prefix}[data-g4sb-group="${index}"][data-g4sb-col="${field}"]`
    : `${prefix}[data-g4sb-unit-toggle="${CSS.escape(row.clusterId || "")}"]`,
    searchGroup: row.clusterId || "", step: !field.startsWith("col"),
    label: field === "phrases" ? "Кластер-группа: добавьте ключевые фразы" : field === "ad0" ? "Кластер-группа: добавьте объявление" :
      ({ col2: "Прогноз показов", col3: "Прогноз кликов", col4: "Бюджет без НДС" })[field],
    group: { key: `search-${field}`, label: ({ col2: "Прогноз показов", col3: "Прогноз кликов", col4: "Бюджет без НДС", phrases: "Ключевые фразы", ad0: "Объявление" })[field] + ": не заполнено", row: index } };
}
// The actual page renderer is also the registry: no hidden legacy card or
// duplicate presentation of a campaign can create another navigation unit.
function nowGuideGate4Items() {
  const key = `gate4:${state?.project?.gate0ScopeUiV194?.selectedProductId || ""}`;
  if (nowGuideReadPass?.has(key)) return nowGuideReadPass.get(key);
  const items = nowGuidePlainRead(() => {
    const template = document.createElement("template");
    template.innerHTML = gate4ProductionHtml();
    const productId = state?.project?.gate0ScopeUiV194?.selectedProductId || "";
    const channels = g4LaunchChannels();
    const seen = new Set(), result = [];
    for (const node of template.content.querySelectorAll('[data-g4-message-scope], [data-g4five-tool-v523], [data-g4camp-toggle], [data-gate4-blog-scope]')) {
      // A host and its inner card may carry the same tool marker. Campaign
      // hosts are represented by their own existing header, once per key.
      if (node.matches('[data-g4five-tool-v523]') && (node.matches('.g4five-campaign-host-v523') || node.querySelector('[data-g4camp-toggle]'))) continue;
      const messageScope = node.dataset.g4MessageScope;
      if (messageScope) {
        const status = node.querySelector(".status-pill");
        const raw = [...status.classList].find(name => name.startsWith("status-") && name !== "status-pill")?.slice(7);
        result.push({ id: "customer-message", title: G4_MESSAGE_TITLE, kind: "gate4-message", scope: messageScope,
          productId: node.dataset.productId, status: guruNormBlockStatus(raw), pageBadge: status.textContent,
          selector: `[data-g4-message-scope="${messageScope}"] > summary` });
        continue;
      }
      const linked = node.classList.contains('g4five-linked-tool-v523');
      const header = node.matches('[data-g4camp-toggle]') ? node : node.querySelector(':scope > .g1-card-header-static, :scope > summary, :scope > .g1-card-header') ||
        (linked ? node.querySelector(':scope > .g1-card > .g1-card-header-static') : null);
      const badge = header?.querySelector('.status-pill');
      if (!badge) continue;
      const channel = node.matches('[data-g4camp-toggle]') ? channels.find(channel => g4CampaignStateKey(productId, channel.key) === node.dataset.g4campToggle) : null;
      if (node.matches('[data-g4camp-toggle]') && !channel) continue;
      const blog = node.dataset.gate4BlogScope;
      const scope = blog || (node.closest('[data-g4five-company-v523]') ? 'company' : 'product');
      const kind = blog ? 'gate4-blog' : channel ? 'channel' : 'gate4-tool';
      const id = blog ? `gate1-blog-v304-${blog}` : channel?.key || node.dataset.g4fiveToolV523;
      const identity = `${scope}:${kind}:${id}`;
      if (seen.has(identity)) continue;
      seen.add(identity);
      const raw = [...badge.classList].find(name => name.startsWith('status-') && name !== 'status-pill')?.slice(7);
      const status = guruNormBlockStatus(raw);
      const title = header.querySelector('.g1-card-title, .g1-section-title')?.textContent.trim() || id;
      const toolScope = scope === "company" ? "[data-g4five-company-v523]"
        : `[data-g4-product-plan-v1="${CSS.escape(productId)}"]`;
      const selector = blog ? `[data-gate4-blog-scope="${blog}"] > summary` : channel ? `[data-g4camp-toggle="${CSS.escape(node.dataset.g4campToggle)}"]`
        : `${toolScope} [data-g4five-tool-v523="${CSS.escape(id)}"]${linked ? ' > .g1-card' : ''} > .g1-card-header-static`;
      result.push({ id, title, kind, scope, productId: scope === 'product' ? productId : '', status,
        selector, pageBadge: badge.textContent.trim(), rawStatus: raw });
    }
    return result;
  }) || [];
  nowGuideReadPass?.set(key, items);
  return items;
}
function nowGuideGate4Missing(item) {
  if (item.kind === "gate4-blog") return nowGuideGate1Missing({ ...item, calculate: `blog-${item.scope}` });
  if (item.kind !== 'channel') return nowGuideGate4ControlHints(item);
  const assessment = nowGuidePlainAssessment(() => {
    const channel = g4LaunchChannels().find(channel => channel.key === item.id);
    const campaign = g4EnsureLaunchCampaigns()[g4CampaignStateKey(item.productId, item.id)] || {};
    const build = g4IsYandexSearchChannel(channel) ? ensureGate4SearchBuild(item.productId) : null;
    guruReadinessCollector.length = 0;
    const previous = nowGuideGate4Trace;
    nowGuideGate4Trace = item;
    try {
      return build ? g4sbCampaignStatus(item.productId, campaign, build) : g4CampaignStatus(campaign);
    } finally { nowGuideGate4Trace = previous; }
  });
  const editor = nowGuideGate4EditorTemplate(item);
  const items = assessment.missing.filter(check => check?.selector &&
    (check.selector.includes(`data-g4c2-key="${CSS.escape(item.id)}"`) || check.selector.includes(`data-g4sb-product="${CSS.escape(item.productId)}"`))).map(check => {
    const node = nowGuideMissingNode(check) || nowGuideMissingNode(check, editor);
    const label = check.label || node?.closest('label')?.querySelector('span')?.textContent.trim() || check.field;
    return node ? { ...check, label: nowGuideSafeText(label) } : null;
  }).filter(Boolean);
  return items.length ? { items, unresolved: [] } : nowGuideGate4ControlHints(item);
}

let nowGuideProtectedGate = "";
let nowGuideDestinationReadDepth = 0;

// Legacy render readers initialise data and disclosure preferences.
// A guide visit only needs their values, never those writes.
const nowGuidePreviousLandingView = gate1ApplyLandingViewV234;
gate1ApplyLandingViewV234 = function (gate) {
  if (!nowGuideDestinationReadDepth) return nowGuidePreviousLandingView.apply(this, arguments);
  return nowGuidePlainRead(view => nowGuidePreviousLandingView.call(this,
    view.gates.find(source => source.id === gate.id)));
};
const nowGuidePreviousCategoryAudit = guruCategoryAuditRowsV491;
guruCategoryAuditRowsV491 = function (workspace = state) {
  if (!nowGuideDestinationReadDepth || workspace !== state)
    return nowGuidePreviousCategoryAudit.apply(this, arguments);
  return nowGuidePlainRead(view => nowGuidePreviousCategoryAudit.call(this, view));
};
const nowGuidePreviousApplyDisclosures = guruApplyDisclosureStateV512;
guruApplyDisclosureStateV512 = function (...args) {
  if (activeView !== "gate" || activeGateId !== nowGuideProtectedGate || guruUserEditDispatchActive)
    return nowGuidePreviousApplyDisclosures.apply(this, args);
  return nowGuidePlainRead(() => nowGuidePreviousApplyDisclosures.apply(this, args));
};
const nowGuidePreviousRenderDestination = renderGate;
renderGate = function (...args) {
  return nowGuideWithReadPass(() => {
    // Capture the data version before legacy readers temporarily project
    // Gate 5/6 for the selected product. Those projections are not edits.
    if (activeGateId === "gate-8") nowGuideDataVersion();
    if (activeView !== "gate" || activeGateId !== nowGuideProtectedGate || guruUserEditDispatchActive)
      return nowGuidePreviousRenderDestination.apply(this, args);
    nowGuideDestinationReadDepth += 1;
    try {
      return guruExportWithoutPersistenceV223(() => nowGuideGate12WithView(
        () => nowGuidePreviousRenderDestination.apply(this, args), state));
    }
    finally { nowGuideDestinationReadDepth -= 1; }
  });
};
function nowGuideOpenAncestors(node) {
  if (node.closest("[data-g4-smm-company-period]")) node = g4CompanyPromotionEnsureVisible(node);
  for (let parent = node; parent && parent !== els.contentArea; parent = parent.parentElement) {
    if (parent.matches("details") && !parent.open) {
      parent._guruRenderedOpen = true;
      parent.dataset.guruDisclosureExpectedV512 = "1";
      parent.open = true;
    }
    if (parent.hidden) parent.hidden = false;
    if (parent.matches(".g1-section, .g1-card, .g8-forecast-section")) {
      parent.classList.add("is-open");
      parent.querySelector(":scope > button[aria-expanded]")?.setAttribute("aria-expanded", "true");
      const body = parent.querySelector(":scope > .g1-section-body, :scope > .g1-card-body, :scope > .g8-workbench-section-body");
      if (body) body.hidden = false;
    }
    parent.classList.remove("is-collapsed", "gate0-section-content-hidden");
  }
  return node;
}
function nowGuideReveal34(item) {
  const header = nowGuideFindNode(item);
  if (!header) return;
  if (item.gateId === "gate-3") {
    const article = header.closest("[data-g3-product-stage]");
    if (!article.querySelector(":scope > .g1-card-body")) {
      const stage = nowGuideGate3Stages().find(stage => stage.key === item.id);
      if (stage) {
        const html = nowGuidePlainRead(() => `<div class="g1-card-body">${g3ProductJourneyStageExplanationHtmlV296(stage.key)}<p class="g1-task">${escapeHtml(stage.subtitle)}</p><div class="g3-product-journey-grid">${stage.cells.map((cell,index) => g3ProductJourneyCellHtml(cell,index,stage)).join("")}</div>${g3ExecutionBlockHtmlV282(stage)}</div>`);
        article.insertAdjacentHTML("beforeend", html);
      }
    }
    article.classList.add("is-open");
    article.querySelectorAll("select option").forEach(option => {
      if (NOW_STAGE_NAMES[option.value]) option.textContent = NOW_STAGE_NAMES[option.value];
    });
    const toggle = header.querySelector(".g1-section-toggle");
    if (toggle) toggle.textContent = "Свернуть";
  } else if (item.kind === "channel") {
    nowGuidePlainRead(() => {
      g4EnsureLaunchUiState().rows[g4CampaignStateKey(item.productId, item.id)] = true;
      g4FiveFastCampaignToggleV546(header, true);
    });
  }
  nowGuideOpenAncestors(header);
  if (item.kind === "gate4-blog") guruAutosizeProgressively(header.parentElement);
}
function nowGuideGate4EditorTemplate(item, revealSteps = false) {
  const html = nowGuidePlainRead(() => {
    const channel = g4LaunchChannels().find(channel => channel.key === item.id);
    const campaign = g4EnsureLaunchCampaigns()[g4CampaignStateKey(item.productId, item.id)] || {};
    g4EnsureLaunchUiState().rows[g4CampaignStateKey(item.productId, item.id)] = true;
    if (revealSteps && g4IsYandexRsyaChannel(channel)) {
      const data = ensureGate4RsyaV289(item.productId);
      data.ui.workflowStepOpenV453 = { ...data.ui.workflowStepOpenV453, groups: true, launch: true };
    }
    if (revealSteps && g4IsYandexSearchChannel(channel)) {
      const data = ensureGate4SearchBuild(item.productId);
      data.searchStepOpen = { ...data.searchStepOpen, clusters: true, launch: true };
    }
    return g4CampaignRowHtml(channel, campaign, 0, item.productId);
  });
  const template = document.createElement("template");
  template.innerHTML = html || "";
  return template.content;
}
// Guidance about existing controls is deliberately separate from readiness.
// It neither adds required fields nor changes the block's status calculator.
function nowGuideGate4Controls(item) {
  let root;
  if (item.kind === "channel") root = nowGuideGate4EditorTemplate(item, true);
  else {
    const key = `gate4-editors:${item.productId || "company"}`;
    root = nowGuideReadPass?.get(key);
    if (!root) {
      const template = document.createElement("template");
      template.innerHTML = nowGuidePlainRead(() => gate4ProductionHtml());
      root = template.content;
      nowGuideReadPass?.set(key, root);
    }
    root = root.querySelector(item.selector)?.parentElement;
  }
  if (!root) return [];
  return [...root.querySelectorAll("input,textarea,select")].filter(node =>
    !node.disabled && !node.readOnly && !["hidden", "file", "checkbox", "radio"].includes(node.type) &&
    (node.tagName !== "SELECT" || [...node.options].some(option => option.value))).map(node => {
    const attributes = [...node.attributes].filter(attribute => attribute.name.startsWith("data-"));
    if (!attributes.length) return null;
    const owner = item.kind === "channel" ?
      `:is(.g1-card,.g4-campaign-shell):has(> ${item.selector})` : item.selector.replace(/ > \.g1-card-header-static$/, "");
    const selector = `${owner} ${node.tagName.toLowerCase()}${attributes.map(attribute =>
      `[${attribute.name}="${CSS.escape(attribute.value)}"]`).join("")}`;
    const label = nowGuideSafeText(node.closest("label")?.querySelector("span")?.textContent ||
      node.getAttribute("aria-label") || node.getAttribute("placeholder"));
    if (!label) return null;
    const step = node.closest(".g1-card")?.querySelector(":scope > [data-g4rsya-v453-step], :scope > [data-g4sb-step]");
    return { selector, label, value: node.value, tag: node.tagName,
      statusControl: attributes.some(attribute => /field/.test(attribute.name) && attribute.value === "status"),
      options: node.options ? [...node.options].map(option => ({ value: option.value, label: nowGuideSafeText(option.textContent) })) : [],
      campaignStep: step?.dataset.g4rsyaV453Step || step?.dataset.g4sbStep,
      campaignStepAttribute: step?.hasAttribute("data-g4rsya-v453-step") ? "data-g4rsya-v453-step" : "data-g4sb-step" };
  }).filter(Boolean);
}
function nowGuideGate4ControlHints(item) {
  const controls = nowGuideGate4Controls(item);
  const status = controls.find(control => control.statusControl);
  const candidates = status ? [status] : controls.filter(control => !String(control.value || "").trim());
  if (!controls.length) return { text: "Нет поля для заполнения: нужно решение", items: [], needsDecision: true, unresolved: [item.id] };
  const items = (candidates.length ? candidates : controls.slice(0, 1)).map(control => ({ ...control,
    label: control.statusControl ? "Выберите статус реализации" :
      `${control.tag === "SELECT" ? "Выберите" : control.value ? "Проверьте поле" : "Заполните поле"} «${control.label}»` }));
  return { items, unresolved: [] };
}
function nowGuideGate4RevealMissing(item, missing) {
  if (missing.campaignStep) nowGuidePlainRead(() => {
    const rsya = missing.campaignStepAttribute === "data-g4rsya-v453-step";
    const data = rsya ? ensureGate4RsyaV289(item.productId) : ensureGate4SearchBuild(item.productId);
    if (rsya) data.ui.workflowStepOpenV453 = { ...data.ui.workflowStepOpenV453, [missing.campaignStep]: true };
    else data.searchStepOpen = { ...data.searchStepOpen, [missing.campaignStep]: true };
    const step = nowGuideFindNode(item)?.parentElement.querySelector(`[${missing.campaignStepAttribute}="${CSS.escape(missing.campaignStep)}"]`);
    if (step) g4FiveFastCampaignStepToggleV546(step, true);
  });
  if (!missing.searchGroup) return;
  const header = nowGuideFindNode(item);
  nowGuidePlainRead(() => {
    const build = ensureGate4SearchBuild(item.productId);
    build.searchStepOpen ||= {};
    build.searchStepOpen.clusters = true;
    const step = header?.parentElement.querySelector('[data-g4sb-step="clusters"]');
    if (step) g4FiveFastCampaignStepToggleV546(step, true);
    build.clusterListOpen ||= {};
    build.clusterListOpen[missing.searchGroup] = true;
    const group = els.contentArea.querySelector(`[data-g4sb-product="${CSS.escape(item.productId)}"][data-g4sb-unit-toggle="${CSS.escape(missing.searchGroup)}"]`);
    if (group) g4FiveFastSearchUnitToggleV546(group, true);
  });
}
// Rendering a guide destination can call legacy ensure helpers. The DOM is
// retained, while all normalisation stays on a private workspace.
const nowGuidePreviousRenderGateTable34 = renderGateTable;
renderGateTable = function (gate, cards) {
  if (gate.id !== nowGuideProtectedGate || !["gate-0", "gate-2", "gate-3", "gate-4"].includes(gate.id))
    return nowGuidePreviousRenderGateTable34.apply(this, arguments);
  return nowGuidePlainRead(view => {
    const source = view.gates.find(source => source.id === gate.id);
    return nowGuidePreviousRenderGateTable34.call(this, source, source.cards);
  });
};
const nowGuidePreviousStageOptions = g3Gate4StageOptionsV290;
g3Gate4StageOptionsV290 = function (selected, model) {
  if (activeGateId !== "gate-3") return nowGuidePreviousStageOptions.apply(this, arguments);
  return (model?.stageOrder || []).map(key => `<option value="${escapeAttr(key)}" ${key === selected ? "selected" : ""}>${escapeHtml(NOW_STAGE_NAMES[key] || model.stages[key]?.title || key)}</option>`).join("");
};
const nowGuidePreviousRenderJourney = renderGate3Redesign;
renderGate3Redesign = function (gate, cards) {
  if (nowGuideProtectedGate !== "gate-3") return nowGuidePreviousRenderJourney.apply(this, arguments);
  return nowGuidePlainRead(view => {
    const source = view.gates.find(source => source.id === "gate-3");
    return nowGuidePreviousRenderJourney.call(this, source, source.cards);
  });
};

// The existing Gate 4 menu counted every product. Use the same campaign
// calculator for the product selected by the shared product_id control.
const nowGuidePreviousGateBlockStatuses = guruGateBlockStatuses;
guruGateBlockStatuses = function (gate) {
  // Gate 8 also reads these aggregates. Reuse their canonical assessment
  // instead of rendering Gate 4 or recalculating every Gate 1 editor again.
  // Input/change already tells us that the snapshot is dirty. Comparing its
  // complete JSON here blocks every keystroke and blur before the next paint.
  // Read the live canonical assessment instead; full snapshots are reused
  // outside the edit dispatch, when the ordinary refresh publishes them.
  if (!guruUserEditDispatchActive && nowGuideRegistryCache && ["gate-0", "gate-1", "gate-3", "gate-4"].includes(gate?.id) &&
      nowGuideRegistryCache.version === nowGuideDataVersion())
    return nowGuideRegistryCache.items.filter(item => item.gateId === gate.id).map(item => item.status);
  if (gate?.id === "gate-0") {
    const cards = nowGuideGate0Cards(gate);
    return cards.map((card) => guruGate0BlockReadiness(card).status || card.status);
  }
  if (gate?.id === "gate-1") return nowGuideGate1Items(gate)
    .map((item) => nowGuideGate1Assessment(item).status || "not_started");
  if (gate?.id === "gate-3") return nowGuideGate3Stages().map(g3ProductJourneyStageStatus);
  if (gate?.id === "gate-4") return nowGuideWithReadPass(() => nowGuideGate4Items().map(item => item.status));
  return nowGuidePreviousGateBlockStatuses(gate);
};

function nowGuideSafeText(value) {
  return String(value || "").replace(/\u2014/g, "-")
    .replace(/[\u{1F000}-\u{1FFFF}\u{2600}-\u{27BF}]/gu, "").trim();
}

function nowGuideDisplayTitle(item) {
  const title = nowGuideSafeText(item.title);
  if (!window.GuruBlockTitles || !item.gateId || ["gate-6", "gate-7"].includes(item.gateId))
    return title;
  const scope = item.scope || (item.productId ? "product" : "company");
  return window.GuruBlockTitles.displayName(title, scope, item.gateId);
}

function nowGuideDescriptors(gate, statuses) {
  const id = gate.id;
  const card = (item) => ({ id: item.id, title: item.title, kind: "card", status: item.status });
  if (id === "gate-0") return nowGuideGate0Cards(gate)
    .map((item, index) => ({ ...card(item), status: statuses[index] }));
  if (id === "gate-1") return nowGuideGate1Items(gate)
    .map((item, index) => ({ ...item, status: statuses[index] }));
  if (id === "gate-2") {
    return g2s4Readiness(state).units.map((unit) => ({ id: unit.id,
      title: unit.title, kind: unit.def ? "wizard" : "service",
      wizardId: unit.def?.id || "", status: unit.status,
      scope: unit.scope, productId: unit.productId }));
  }
  if (id === "gate-3") {
    const keys = nowGuideGate3Stages().map(stage => stage.key);
    const productId = state?.project?.gate0ScopeUiV194?.selectedProductId || "";
    return keys.map((key, index) => ({ id: key, title: NOW_STAGE_NAMES[key],
      kind: "stage", productId, status: statuses[index] }));
  }
  if (id === "gate-4") return nowGuideGate4Items().map((item, index) => ({ ...item, status: statuses[index] }));
  if (id === "gate-5") return NOW_GATE5_BLOCKS.map(([key, title], index) =>
    ({ id: key, title, kind: "gate5", status: statuses[index] }));
  if (id === "gate-6") return GATE6_QUARTERS.flatMap((quarter) => quarter.events.map((event) => ({
    id: gate6QuarterEventKey(quarter.key, event.key), title: event.name || event.title,
    kind: "event", quarter: quarter.key,
  }))).map((item, index) => ({ ...item, status: statuses[index] }));
  if (id === "gate-7") {
    const tasks = ensureGate7State().tasks;
    const statusById = new Map(tasks.map((task, index) => [task.id, statuses[index]]));
    const order = new Map(GATE7_BASE_SECTIONS.map((section, index) => [section.id, index]));
    return [...tasks].sort((a, b) => (order.get(a.sectionId) ?? 99) - (order.get(b.sectionId) ?? 99) ||
      Number(a.order || 0) - Number(b.order || 0)).map((task) => ({
      id: task.id, title: task.task || task.title || "Задача", kind: "task",
      section: task.sectionId, status: statusById.get(task.id),
    }));
  }
  if (id === "gate-8") return statuses.map((status, index) => ({
    id: String(index), title: "Прогноз проекта", kind: "forecast", status,
  }));
  return [];
}

function nowGuideBuildAllBlocks() {
  if (!state?.gates) return [];
  // The screen revision includes unsaved edits and product selection. It is
  // kept outside the project so guide caching never changes source data.
  const version = nowGuideDataVersion();
  if (nowGuideRegistryCache?.version === version)
    return nowGuideRegistryCache.items.map(item => ({ ...item }));
  // Порядок гейтов — из единого списка GURU_GATE_ORDER (gate-order.js).
  const source = nowGuideSourceWorkspaceV1(state);
  const history = nowGuideRegistryHistoryV1.get(source);
  if (history?.has(version)) {
    nowGuideRegistryCache = { version, items: history.get(version) };
    return nowGuideRegistryCache.items.map(item => ({ ...item }));
  }
  const items = nowGuidePlainRead(() => guruOrderedGates(state.gates)
    .flatMap((gate) => {
      const statuses = guruGateBlockStatuses(gate);
      const items = nowGuideDescriptors(gate, statuses);
      // A unit without a readiness status is outside the path.
      return items.filter((item) => item.status !== undefined && item.status !== null)
        .map((item) => ({ ...item, gateId: gate.id,
          key: `${gate.id}:${item.kind}:${item.productId || ""}:${item.id}`,
          status: guruNormBlockStatus(item.status) }));
    }));
  nowGuideRegistryCache = { version, items };
  const recent = history || new Map();
  recent.set(version, items);
  while (recent.size > 4) recent.delete(recent.keys().next().value);
  nowGuideRegistryHistoryV1.set(source, recent);
  return items.map(item => ({ ...item }));
}

// The registry still covers every visible block. The preflight journey is a
// projection of that registry, without changing any gate's readiness units.
// The path ends inside «Реализация» (gate-4): every gate placed before it in
// GURU_GATE_ORDER, then that gate's product campaigns.
// Everything placed after it is «после запуска».
function nowGuideIsPreflight(item) {
  if (!item) return false;
  if (guruGatePosition(item.gateId) < guruGatePosition("gate-4")) return true;
  return item.gateId === "gate-4" &&
    item.scope === "product" && item.kind === "channel";
}
function nowGuidePreflightPath(all = nowGuideBuildAllBlocks()) {
  const beforeGate4 = all.filter(item => item.gateId !== "gate-4" && nowGuideIsPreflight(item));
  const gate4 = all.filter(item => item.gateId === "gate-4" && nowGuideIsPreflight(item));
  return [...beforeGate4, ...gate4];
}
// Ownership is explicit. A display label is never an ownership signal.
function nowGuideArea() {
  const scope = state?.ui?.nowGuideV1?.scope === "product" ? "product" : "company";
  const id = state?.project?.gate0ScopeUiV194?.selectedProductId || "";
  const product = (state?.project?.catalogItemsV189 || []).find(row => row.id === id && String(row.name || "").trim());
  return { scope, productId: scope === "product" && product ? id : "", product,
    label: scope === "company" ? "Компания" : product?.name || "Продукт / Услуга",
    key: scope === "company" ? "company" : `product:${product?.id || ""}` };
}
function nowGuideRemember(item) {
  const area = nowGuideArea();
  const ui = ((state.ui ||= {}).nowGuideV1 ||= {});
  (ui.lastStep ||= {})[area.key] = item.key;
  guruScheduleUiPreferenceSave();
}
function nowGuideSetScope(scope) {
  if (!["company", "product"].includes(scope)) return;
  if (scope === "company") document.querySelector("[data-gsf-search-verdict]")?.remove();
  nowGuideInvalidateNavigation();
  ((state.ui ||= {}).nowGuideV1 ||= {}).scope = scope;
  nowGuideReviewKey = "";
  guruScheduleUiPreferenceSave();
  nowGuideRender();
}
function nowGuideItemOwner(item, productId) {
  if (["company", "project"].includes(item.scope) && item.productId) return null;
  if (item.scope === "company" || item.scope === "project") return { scope: "company", productId: "" };
  if (item.scope === "product" && item.productId) return { scope: "product", productId: item.productId };
  if (item.productId) return { scope: "product", productId: item.productId };
  if (item.gateId === "gate-0") {
    if (["card-1", "card-11", "gate0-project-goal", "gate0-company-brand-purpose", "gate0-company-segmentation",
      "gate0-company-positioning", "gate0-company-offer", "gate0-company-keyword-foundation"].includes(item.id))
      return { scope: "company", productId: "" };
    const card = state.gates.find(g => g.id === item.gateId)?.cards.find(row => row.id === item.id);
    const scope = card?.diagnosticScope;
    if (["card-2", "gate0-product-diagnostic"].includes(item.id) || scope === "product")
      return { scope: "product", productId };
    if (scope === "company") return { scope: "company", productId: "" };
  }
  if (item.gateId === "gate-1") {
    if (["product-card-section", "product-comparison", "unit"].includes(item.kind) ||
      ["card-23", "card-24"].includes(item.id) || ["product-demand", "webmaster-product", "blog-product"].includes(item.calculate))
      return { scope: "product", productId };
    if (["audience", "comparison", "gate1-tool"].includes(item.kind) ||
      ["company-demand", "webmaster-company", "blog-company"].includes(item.calculate) ||
      ["card-21", "card-22-hub", "card-26", "card-27", "card-28", "card-29", "card-30", "card-31", "card-32",
        "card-35", "card-37", "card-site-header-v497", "card-site-footer-v497"].includes(item.id))
      return { scope: "company", productId: "" };
  }
  return null;
}
function nowGuideLegacyCalendar(all, area) {
  const base = g6CalendarLegacyBase(state);
  const buckets = [["", base], ...Object.entries(base.byProduct || {})];
  const wanted = area.scope === "product" ? area.productId : "";
  const known = new Set((state.project.catalogItemsV189 || []).map(row => row.id));
  const path = [], ambiguous = [];
  for (const item of all.filter(row => row.gateId === "gate-6" && row.kind === "event")) {
    const matches = [];
    for (const [bucketId, bucket] of buckets) {
      const record = bucket?.events?.[item.id];
      if (!record || !Object.values(record).some(value => typeof value === "string" && value.trim())) continue;
      const owner = g6CalendarProjectOwners(record);
      const productId = owner || bucketId;
      if (owner === null || owner && bucketId && owner !== bucketId || productId && !known.has(productId)) {
        ambiguous.push({ gateId: item.gateId, id: item.id }); continue;
      }
      if (productId === wanted) matches.push(record);
    }
    if (matches.length > 1) ambiguous.push({ gateId: item.gateId, id: item.id });
    else if (matches.length === 1) path.push({ ...item, scope: area.scope, productId: wanted,
      status: gate6EventStatus(g6CalendarLegacyValues(matches[0])) });
  }
  return { path, ambiguous };
}
function nowGuideScopedRead(calculate) {
  return nowGuideWithReadPass(() => {
    const view = guruExportDiagnosticCloneV223(state);
    nowGuidePrivateSourcesV1.set(view, nowGuideSourceWorkspaceV1(state));
    return guruExportWithoutPersistenceV223(() => nowGuideGate12WithView(calculate, view));
  });
}
function nowGuideScopeModel(all = nowGuideBuildAllBlocks()) {
  const area = nowGuideArea();
  const productId = area.product?.id || "";
  const version = `${nowGuideWorkspaceRevision}:${nowGuideSourceWorkspaceV1(state)?._guruDurableMutationAt || ""}:${g6CalendarClock().day}`;
  const source = nowGuideSourceWorkspaceV1(state);
  if (nowGuideScopeCacheV1?.source !== source || nowGuideScopeCacheV1.version !== version)
    nowGuideScopeCacheV1 = { source, version, models: new Map() };
  const key = `${area.key}:${area.scope === "product" ? state.project.gate0ScopeUiV194?.selectedCategoryId || "" : ""}:` +
    all.filter(item => nowGuideItemOwner(item, productId)?.scope === area.scope)
      .map(item => `${item.key}=${item.status}`).join("|");
  const cached = nowGuideScopeCacheV1.models.get(key);
  if (cached) return { ...cached, area, path: cached.path.map(item => ({ ...item })) };
  const orderedGateIds = guruOrderedGates(state.gates).filter(gate=>!guruGateMeta(gate.id)?.aliasOf).map(gate => gate.id);
  const ownerId = area.scope === "product" ? area.productId : "";
  const calendarItems = typeof g6CalendarLinkedItems === "function" ? g6CalendarLinkedItems(state, ownerId) : [];
  const legacyCalendar = nowGuideLegacyCalendar(all, area);
  const confirmedTasks = new Set((state.gate7Journal?.tasks || []).filter(task => g7ReportTaskHasScope(task, ownerId)).map(task => task.id));
  const model = nowGuideScopedRead(() => {
    const ambiguous = [...legacyCalendar.ambiguous];
    const replacements = new Map();
    const make = (gateId, rows) => replacements.set(gateId, rows.map(row => ({ ...row, gateId,
      key: `${gateId}:${row.kind}:${row.scope}:${row.productId || ""}:${row.id}`, status: guruNormBlockStatus(row.status) })));
    const scope = area.scope;
    const ownerId = scope === "product" ? area.productId : "";
    if (typeof window.guruStrategyScopeAssessment === "function")
      make("gate-3", window.guruStrategyScopeAssessment(scope, ownerId).map(stage => ({
        id: stage.key, title: stage.title, kind: "stage", scope, productId: ownerId,
        status: stage.complete ? "ready" : "in_progress", scoped: true })));
    // Use the existing calculators against an isolated, ID-filtered view.
    // No aggregate Gate status or live source record is changed.
    const previousG5 = state.gate5;
    const g5 = ensureGate5State();
    const owned = g5.campaignRegistry.filter(row => g7ReportCampaignProduct(row) === ownerId);
    for (const row of g5.campaignRegistry) if (g7ReportCampaignProduct(row) === null)
      ambiguous.push({ gateId: "gate-5", id: row.id });
    state.gate5 = g5EvalLegacyProjection({ ...g5, campaignRegistry: owned }, { scope: "product", productId: ownerId, tool: "" });
    state.gate5.ui.filters = { campaignId: "", type: "", platform: "", periodFrom: "", periodTo: "", periodRange: "" };
    make("gate-5", NOW_GATE5_BLOCKS.map(([id, title]) => ({ id, title, kind: "gate5", scope,
      productId: ownerId, status: getGate5BlockStatus(id), scoped: true })));
    state.gate5 = previousG5;
    // Native calendar projection includes the next recurring occurrence and
    // explicit history; the occurrence date is part of its stable identity.
    make("gate-6", [...legacyCalendar.path, ...calendarItems.map(({ row, date, status }) => ({
      id: row.id, date, title: row.title, kind: "calendar", scope, productId: ownerId,
      status: ({ done: "ready", cancelled: "not_required", working: "in_progress", planned: "not_started" })[status],
    })).map(row => ({ ...row, id: `${row.id}@${row.date}`, eventId: row.id }))]);
    const order = new Map(GATE7_BASE_SECTIONS.map((row, i) => [row.id, i]));
    const tasks = ensureGate7State().tasks;
    const valid = tasks.filter(task => {
      const ids = [task.product_id, task.productId, task.forecastLink?.product_id, task.reportResultLink?.productId].filter(Boolean);
      if (ids.some(id => id !== ids[0])) { ambiguous.push({ gateId: "gate-7", id: task.id }); return false; }
      return confirmedTasks.has(task.id);
    });
    make("gate-7", valid.sort((a,b) => (order.get(a.sectionId) ?? 99) - (order.get(b.sectionId) ?? 99) || Number(a.order || 0) - Number(b.order || 0))
      .map(task => ({ id: task.id, title: task.task || task.title || "Задача", kind: "task", scope, productId: ownerId,
        section: task.sectionId, status: task.sectionId === "done" ? "ready" : gate7TaskStatus(task) })));
    let forecastStatus;
    if (scope === "company") {
      const a = g8CompanyAnalysisV4();
      forecastStatus = a.period.start > a.period.end ? "problem" : a.selected.complete && Number.isFinite(a.selected.value) ? "ready"
        : Number.isFinite(a.selected.value) ? "in_progress" : "not_started";
    } else if (ownerId) {
      ensureGate8Workspace().product_id = ownerId;
      forecastStatus = g8CalculationStateV3(g8ProductStatusV4()).systemStatus;
    }
    if(forecastStatus)make("gate-3",[...(replacements.get("gate-3")||[]),
      {id:"expect",title:"Прогноз",kind:"forecast",scope,productId:ownerId,status:forecastStatus}]);
    const rows = [];
    for (const gateId of orderedGateIds) {
      if (replacements.has(gateId)) { rows.push(...replacements.get(gateId)); continue; }
      for (const item of all.filter(row => row.gateId === gateId)) {
        const owner = nowGuideItemOwner(item, productId);
        if (!owner) { ambiguous.push({ gateId: item.gateId, id: item.id }); continue; }
        if (owner.scope === scope && (scope !== "product" || owner.productId === ownerId)) rows.push({ ...item, ...owner });
      }
    }
    return { area, ambiguous: [...new Map(ambiguous.map(row => [`${row.gateId}:${row.id}`, row])).values()],
      path: scope === "product" && !ownerId ? [] : rows.filter(item => !(item.gateId === "gate-1" && item.id === "card-24" &&
        rows.some(child => child.kind === "product-card-section" && child.productId === item.productId))) };
  });
  nowGuideScopeCacheV1.models.set(key, model);
  while (nowGuideScopeCacheV1.models.size > 4) nowGuideScopeCacheV1.models.delete(nowGuideScopeCacheV1.models.keys().next().value);
  return { ...model, path: model.path.map(item => ({ ...item })) };
}
function nowGuideCompletion(path) {
  const total = path.length;
  const done = path.filter(item => ["ready", "not_required"].includes(item.status)).length;
  return { total, done, percent: total ? Math.round(done / total * 100) : 0 };
}

function nowGuideBuildPath() {
  return nowGuideScopeModel().path;
}
function nowGuideAfterLaunch(all = nowGuideBuildAllBlocks()) {
  return all.filter(item => !nowGuideIsPreflight(item));
}
function nowGuideLaunchReadiness(path = nowGuidePreflightPath()) {
  return guruReadinessFromStatuses(path.map(item => item.status));
}
// Preserve the existing weighted project/preflight readiness. The scoped
// card reports completed steps separately, without changing this formula.
guruProjectReadiness = function () { return nowGuideLaunchReadiness(); };

function nowGuideCurrent(path) {
  const area = nowGuideArea();
  const context = `${activeProjectId || ""}:${area.key}`;
  if (context !== nowGuideContextKey) {
    nowGuideInvalidateNavigation();
    nowGuideContextKey = context;
    nowGuideReviewKey = state.ui?.nowGuideV1?.lastStep?.[area.key] || "";
    nowGuideExpanded.clear();
    nowGuideEphemeralGate7Sections.clear();
  }
  if (!nowGuideReviewKey || !path.some((item) => item.key === nowGuideReviewKey))
    nowGuideReviewKey = (path.find((item) => !["ready", "not_required"].includes(item.status)) || path[0])?.key || "";
  return path.find((item) => item.key === nowGuideReviewKey) || null;
}

function nowGuideStatusText(status) {
  return { ready: "Готово", not_required: "Не требуется", in_progress: "В работе",
    problem: "Проблема", not_started: "Не начато" }[status] || "Не начато";
}

function nowGuideSetGateExpanded(button, expanded) {
  const gateId = button.dataset.nowDisclosure;
  const list = document.getElementById(button.getAttribute("aria-controls"));
  if (!list) return;
  if (expanded) nowGuideExpanded.add(gateId);
  else nowGuideExpanded.delete(gateId);
  list.hidden = !expanded;
  button.setAttribute("aria-expanded", String(expanded));
  const title = state?.gates?.find(gate => gate.id === gateId)?.title || gateId;
  const label = `${expanded ? "Скрыть" : "Показать"} блоки гейта «${nowGuideSafeText(title)}»`;
  button.setAttribute("aria-label", label);
  button.title = label;
}

// The route reads the same product sources as the editors. Only the choice
// of route is a UI preference; completing a step never writes a second fact.
function nowGuideSearchCostStatus(unit, workspace, productId, goal) {
  const item = unit.item;
  if (!item) return {status:"missing"};
  const scope = { projectId: workspace.project?.id || null, productId };
  try {
    const raw = localStorage.getItem(GuruBrownCalculator.storageKey(uv130CalculatorKey(item)));
    const saved = raw && JSON.parse(raw);
    if (saved && GuruBrownCalculator.valid(saved)) {
      const model = GuruBrownCalculator.withGoalPlan(saved, uv130GoalPlan(workspace, productId));
      if (model.budgets.length && !model.business.volume) return {status:"volume"};
      const result = GuruBrownCalculator.calculate(model, scope);
      if (!Number.isFinite(result.sale.netProfit)) return {status:"missing"};
      const datedCost = model.budgets.length || GuruBrownCalculator.currentIndividual(model,scope).some(row=>row.unitCostSource?.period);
      if (datedCost && goal.start && goal.end &&
          !(model.business.periodStart && model.business.periodStart <= goal.start && model.business.periodEnd >= goal.end))
        return {status:"period",fieldId:"business.periodStart"};
      let fieldId = "";
      const estimated = (row, group, fields) => {
        const key = fields.find(key => row?.aiPlanBasis?.[key]);
        if (!key) return false;
        fieldId = row.id ? group + ":" + encodeURIComponent(row.id) + ":" + key : group + "." + key;
        return true;
      };
      const product = model.product;
      const usedMaterials = new Set(product.baseMaterials.map(row => row.materialId));
      const usedLabor = new Set(product.work.map(row => row.laborId));
      const estimates = estimated(model.pricing, "pricing", ["actual","fees"]) || estimated(product, "product", ["qualityLoss"]) ||
        (model.budgets.length && estimated(model.business, "business", ["volume"])) ||
        model.budgets.some(row => estimated(row, "budgets", ["amount"])) ||
        model.materials.some(row => usedMaterials.has(row.id) && estimated(row, "materials", ["unit","qty","cost"])) ||
        model.labor.some(row => usedLabor.has(row.id) && estimated(row, "labor", ["cost","hours"])) ||
        result.base.some(row => estimated(row, "baseMaterials", row.isArea
          ? ["materialId","width","length","loss"] : ["materialId","usage","usageUnit","loss"])) ||
        product.work.some(row => estimated(row, "work", ["laborId","hours"])) ||
        product.extraMaterials.some(row => estimated(row, "extraMaterials", ["unit","qty","cost","usageUnit","usage","loss"])) ||
        GuruBrownCalculator.currentIndividual(model, scope).some(row => estimated(row, "individual", ["amount"]));
      if (estimates) return {status:"estimated",fieldId};
      // Advertising already budgeted in Brown is included in the unit cost.
      const beforeAdvertising = result.sale.netProfit + (Number.isFinite(result.adPer) ? result.adPer : 0);
      if (beforeAdvertising <= 0) return {status:"loss"};
      const conversionValue = String(item.steps?.adLimits?.leadToSale || "").trim();
      const ratio = conversionValue.match(/^1\s+из\s+(\d+)$/i);
      const percent = g8NumericV3(conversionValue, {maximum:100});
      const share = ratio && Number(ratio[1]) > 0 ? 1 / Number(ratio[1]) : percent.valid && percent.value >= 0 && percent.value <= 100 && conversionValue ? percent.value / 100 : null;
      // Without a verified conversion rate the per-order sum is only an upper bound.
      return {status:"ready", upperBound:beforeAdvertising * (share ?? 1)};
    }
  } catch { return {status:"missing"}; }
  // Old projects can carry a documented advertising limit without a Brown model.
  const limit = item.steps?.adLimits;
  return {status: limit?.source && limit.leadToSale && g8NumericV3(unit.allowedCpl).value > 0 ? "ready" : "missing"};
}

function* nowGuideSearchSteps(workspace, productId) {
  const product = guruV194Product(productId, workspace);
  if (!product) {
    yield {gateId:"gate-0", title:"Выберите товар или услугу в каталоге.", catalog:true, last:true};
    return;
  }
  const source = (gateId, kind, extra = {}) => ({gateId, kind, productId, ...extra});
  let gateId = "gate-0";
  const step = (title, target, ready = false) => ({gateId, title, target, ready:Boolean(ready)});
  const goal = g5DirectGoalSnapshot(g5DirectBusinessGoal(workspace, productId)) || {};
  yield step("Задайте цель продукта: заявки из Поиска, количество и даты.",
    source("gate-0","gsf-product-goal",{field:goal.metric !== "leads" ? "metric" : !(goal.target > 0) ? "target" : !goal.start ? "start" : "end"}),
    goal.metric === "leads" && goal.target > 0 && goal.start && goal.end >= goal.start);

  gateId = "gate-1";
  const unit = gate8ExactEconomicsV230(productId);
  const cpl = g8NumericV3(unit.allowedCpl);
  const hasCpl = cpl.valid && cpl.value > 0;
  const costs = nowGuideSearchCostStatus(unit, workspace, productId, goal);
  const calculator = source("gate-1","gate1-unit-calculator-v3",{itemIndex:g8UnitItemIndexV3(productId),calculatorFieldId:costs.fieldId,calculatorPath:costs.fieldId ? undefined : "pricing.actual"});
  const costTarget = costs.status === "volume" ? source("gate-0","gsf-product-goal",{field:"plannedSales"}) : calculator;
  const exceedsLimit = value => Number.isFinite(costs.upperBound) && value > costs.upperBound;
  const costTitle = costs.status === "volume" ? "Укажите план продаж в бизнес-цели, чтобы распределить общие расходы." :
    costs.status === "period" ? "Проверьте период себестоимости и расходов в калькуляторе: он должен покрывать даты цели." :
    costs.fieldId === "product.qualityLoss" ? "Подтвердите потери качества на единицу в калькуляторе по расчёту мастерской." :
    costs.status === "estimated" ? "Сверьте выделенную оценку в калькуляторе с фактическим значением." :
    costs.status === "loss" ? "Проверьте цену и затраты. По текущему расчёту с продажи не остаётся прибыли для оплаты рекламы." :
    hasCpl && exceedsLimit(cpl.value) ? "Сверьте рекламный лимит с прибылью от продажи и конверсией в оплату." :
    "Проверьте себестоимость изделия и цену продажи в калькуляторе выбранного продукта.";
  yield step(costTitle, costTarget, costs.status === "ready" && !(hasCpl && exceedsLimit(cpl.value)));
  const tooHigh = exceedsLimit(goal.allowedCost) || (hasCpl && goal.allowedCost > cpl.value);
  const cplTitle = tooHigh ? "Снизьте цену заявки в цели до допустимой по юнит-экономике." :
    "Укажите допустимую цену заявки: из прибыли с заказа вычтите прибыль, которую хотите сохранить, и умножьте остаток на долю заявок, дошедших до оплаты.";
  yield step(cplTitle, hasCpl && !goal.allowedCost ? calculator : source("gate-0","gsf-product-goal",{field:"allowedCost"}), !tooHigh && (hasCpl || goal.allowedCost > 0));
  yield step("Укажите согласованный рекламный бюджет на период цели.", source("gate-0","gsf-product-goal",{field:"budget"}), goal.budget > 0);
  const facts = g4MessageFacts("product",product,undefined,workspace);
  yield step("Подтвердите поисковые фразы, по которым покупатель ищет этот продукт.", facts.demand.target, facts.demand.items?.length > 0);
  gateId = "gate-2";
  const metrika = g2ypSource(productId, workspace, "product-yandex-metrika");
  yield step("Укажите адрес страницы, с которой покупатель отправит заявку.", source("gate-2","service",{serviceId:"product-landing",stepId:"open"}), !!metrika.url);
  yield step("Выберите цель Метрики для отправки заявки.", source("gate-2","service",{serviceId:"product-yandex-metrika",stepId:"goal"}), !!metrika.goal?.goalId);
  yield step("Отправьте тестовую заявку и подтвердите её получение в мастерской.", source("gate-2","service",{serviceId:"product-lead",stepId:"receive"}), metrika.leadPassed);
  yield step("Сверьте полученную тестовую заявку с достижением цели в Метрике.", source("gate-2","service",{serviceId:"product-yandex-metrika",stepId:"conversion"}),
    g2ypStepStatus("product-yandex-metrika","conversion",productId,workspace,metrika) === "ready");
  gateId = "gate-4";
  const group = gsfV14SearchGroups(workspace,productId).search.find(row => row.hasPhrases && row.headings.length && row.texts.length);
  const search = group ? source("gate-4","gsf-search-group",{groupId:group.id}) : source("gate-4","search-editor");
  yield step("Подготовьте и закрепите поисковую группу с фразами и объявлением.", search, !!group);
  const checks = workspace.gate4SearchBuild?.[normalizeAspectKey(productId)]?.launchChecklistV406 || {};
  const unchecked = checks["campaign:3"] !== true ? "campaign:3" : "campaign:4";
  yield step("В черновике Директа сверьте места показа и стратегию с разделом запуска GURU.",
    source("gate-4","gsf-search-check",{field:unchecked}), checks["campaign:3"] === true && checks["campaign:4"] === true);

  gateId = "gate-5";
  const campaigns = (workspace.gate5?.campaignRegistry || []).filter(campaign => !campaign.archived_at &&
    gate5CampaignProductIdV230(campaign) === productId && campaign.evaluation?.tool === "yandex_search");
  const hasSearchReport = workspace.gate5?.yandexDirect?.imports?.some(doc => !doc.supersededBy &&
    doc.directReportV1?.kind === "search" && doc.evaluation?.confirmed === true);
  const reports = goal.start && goal.end && hasSearchReport ? g5DirectProductItems(workspace, productId).filter(row =>
    row.doc.directReportV1.kind === "search" && row.snapshot.periodStart >= goal.start &&
    row.snapshot.periodEnd <= goal.end && row.doc.evaluation?.confirmed === true) : [];
  const measurement = reports.find(row => row.snapshot.periodStart === goal.start && row.snapshot.periodEnd === goal.end &&
    row.doc.evaluation.conversionKind === "lead" && [metrika.goal?.name,metrika.goal?.goalId].filter(Boolean)
      .includes(row.doc.evaluation.conversionDefinition));
  const plans = g4spImportPlans({scope:"product",productId,tool:"yandex_search"},workspace);
  const scopedPlans = plans.filter(([, record]) => record.periodStart === goal.start && record.periodEnd === goal.end &&
    record.conversionKind === "lead" && record.planGoalV1?.goalId && record.planGoalV1.goalId === metrika.goal?.goalId &&
    record.conversionDefinition && record.currency && record.timeZone);
  const plan = scopedPlans.find(([, record]) =>
    (!record.businessGoalV1 || ["metric","target","start","end","budget","allowedCost"].every(key=>record.businessGoalV1[key] === goal[key])) &&
    g4spStatus(record,g4spProposal({productId},workspace)).key === "ready");
  const reportTarget = id => source("gate-5","gsf-search-tracking",{campaignId:id || ""});
  // Gate 4 already reads approved Gate 3 report settings before the first import.
  yield step("Проверьте учёт заявок Поиска по продукту и периоду. Для новой кампании утвердите в плане определение конверсии, валюту и часовой пояс.",
    plan || measurement ? reportTarget(measurement?.campaign.id) : source("gate-4","gsf-search-plan"), !!(plan || measurement));

  gateId = "gate-3";
  const fixes = ["routeCheck","leadCheck","metricCheck"].map(key => facts[key])
    .filter(fact => fact?.status === "conflict" && fact.target)
    .map(fact => ({title:fact.value || fact.label,target:{...fact.target,productId}}));
  const active = campaigns.find(campaign => {
    const delivery = campaign.evaluation.deliveryV1;
    if (!campaign.evaluation.confirmed || campaign.evaluation.conversionKind !== "lead" || delivery?.status !== "active" || !delivery.confirmedAt) return false;
    const day = g5DirectDateInZone(delivery.confirmedAt, campaign.evaluation.timeZone || "Europe/Moscow");
    return day >= goal.start && day <= goal.end && g5DirectApprovedPlan(workspace,campaign,"yandex_search",goal.start,goal.end,{productId});
  });
  if (goal.budget > 0 && scopedPlans.some(([,record]) => Number.isFinite(record.spend) && record.spend > goal.budget)) {
    fixes.push({title:"Расход утверждённого плана Поиска превышает бюджет цели за тот же период. Сверьте план кампании.",
      target:source("gate-4","gsf-search-plan")});
  }
  const observed = reports.find(row=>row.facts.impressions > 0);
  const followup = observed ? {title:"Сверьте показы и расход по отчёту Поиска за выбранный период.",target:reportTarget(observed.campaign.id)} :
    active ? {title:"Загрузите первый отчёт Поиска Директа для сверки заявок и расхода.",target:reportTarget(active.id)} : null;
  yield {...step("Откройте итоговый допуск Aladdin.",source("gate-3","gsf-search-verdict")),last:true,fixes,followup};
}

function nowGuideSearchRoute(workspace, productId) {
  const steps = [...nowGuideSearchSteps(workspace, productId)];
  const last = steps[steps.length - 1];
  if (!last.catalog) {
    const missing = steps.slice(0,-1).filter(step => !step.ready);
    last.blockers = [...last.fixes, ...missing];
    last.ready = !last.blockers.length;
    last.verdict = last.ready ? "Подготовка подтверждена. Включение показов в Директе требует вашего подтверждения." :
      "Допуск заблокирован. " + last.blockers[0].title;
  }
  return steps;
}

let nowGuideSearchCursor = null;
function nowGuideSearchPosition(workspace, productId, move = 0, displayed = null) {
  const steps = nowGuideSearchRoute(workspace, productId);
  const first = steps.findIndex(action => !action.ready);
  const required = first < 0 ? steps.length - 1 : first;
  const key = JSON.stringify([activeProjectId,productId,required,steps[required].title,steps[required].ready]);
  const from = nowGuideSearchCursor?.key === key ? nowGuideSearchCursor.index : required;
  if (displayed && (displayed.index !== from || displayed.title !== steps[from]?.title)) return null;
  const index = move === "current" ? required : Math.max(0,Math.min(steps.length - 1,from + move));
  return {key,index,required,action:steps[index],steps};
}

function nowGuideOpenSearchStep(action) {
  if (action.catalog) return guruNavigateToGate("gate-0");
  const target = action.target;
  const product = guruV194Product(target.productId, state);
  if (!product) return;
  return gsfV14Navigate(target);
}

function nowGuideUpdateSearchPanel(panel, area, search, heading = "") {
  if (!panel.querySelector("[data-now-search-action]")) {
    panel.innerHTML = heading + `
      <strong class="now-guide-area" data-now-area></strong>
      <div class="now-guide-block">Запуск поисковой кампании в Яндекс Директе</div>
      <select class="g1-input" data-now-search-product aria-label="Продукт или услуга"></select>
      <div class="now-guide-gate"></div>
      <button type="button" class="now-guide-link" data-now-search-action></button>
      <div class="now-guide-actions">
        <button type="button" data-now-search-move="back">◀ Назад</button>
        <button type="button" data-now-search-move="next">Далее ▶</button>
      </div><button type="button" class="now-guide-link" data-now-search-move="current">К текущему</button><div data-now-search-tree></div>`;
  }
  const action = panel.querySelector("[data-now-search-action]");
  const controls = panel.querySelector(".now-guide-actions");
  const label = panel.querySelector("[data-now-area]");
  if (label.textContent !== area.label) label.textContent = area.label;
  const step = panel.querySelector(".now-guide-gate");
  const caption = `${guruGateLabel(search.action.gateId)} · Шаг ${search.index + 1} · ${search.index === search.required ? "Текущий" : "Просмотр"}`;
  if (step.textContent !== caption) step.textContent = caption;
  if (action.dataset.action !== search.action.title) {
    action.dataset.action = search.action.title;
    action.textContent = search.action.title + " →";
  }
  action.dataset.product = controls.dataset.product = area.productId;
  const picker = panel.querySelector("[data-now-search-product]");
  const options = '<option value="">Выберите продукт или услугу</option>' + (state.project?.catalogItemsV189 || [])
    .filter(row => row.id && row.name?.trim()).map(row =>
      `<option value="${escapeAttr(row.id)}">${escapeHtml(row.name)}</option>`).join("");
  if (picker._options !== options) { picker.innerHTML = options; picker._options = options; }
  picker.value = area.productId;
  const tree = panel.querySelector("[data-now-search-tree]");
  const groups = search.steps.reduce((map,row) => {
    if (!map.has(row.gateId)) map.set(row.gateId,[]);
    map.get(row.gateId).push(row);
    return map;
  },new Map());
  const done = search.steps.filter(row => row.ready).length;
  const treeHtml = !area.productId ? "" : `<small>Выполнено ${done} из ${search.steps.length} · Осталось ${search.steps.length-done}</small>` +
    [...groups].map(([gate,rows]) => `<details class="now-guide-unassigned" data-search-gate="${gate}" ${gate===search.steps[search.required].gateId?"open":""}>
      <summary>${escapeHtml(guruGateTitle(gate))} · ${rows.filter(row=>row.ready).length}/${rows.length}</summary>
      <ul>${rows.map(row => {
        const index = search.steps.indexOf(row);
        const status = row.ready ? "Выполнено" : index===search.required ? "Текущий шаг" : "Осталось";
        return `<li><button type="button" class="now-guide-link" data-now-search-index="${index}" ${index===search.required?'aria-current="step"':""}>
          ${status} · ${escapeHtml(row.title)}</button></li>`;
      }).join("")}</ul></details>`).join("") + `<p>${escapeHtml(search.steps.at(-1).verdict)}</p>`;
  if (tree._html !== treeHtml) { tree.innerHTML = treeHtml; tree._html = treeHtml; }
  const summary = document.querySelector("[data-gsf-workspace] #summary");
  if (summary && area.productId && gsfV14Scopes.get(state)?.productId === area.productId) {
    let verdict = summary.querySelector("[data-gsf-search-verdict]");
    if (!verdict) {
      verdict = document.createElement("div");
      verdict.className = "method";
      verdict.dataset.gsfSearchVerdict = "";
      verdict.tabIndex = -1;
      summary.querySelector("h2").after(verdict);
    }
    const html = gsfV14SearchVerdictHtml(search.steps.at(-1),gsfV14Refs());
    if (verdict._current !== html) { verdict.innerHTML=html; verdict._current=html; }
  }
  controls.dataset.index = String(search.index);
  controls.querySelector('[data-now-search-move="back"]').disabled = search.index === 0;
  controls.querySelector('[data-now-search-move="next"]').disabled = !!search.action.last;
}

// The calculator saves in a separate document. Confirming an estimate can leave
// both the amount and the margin identical while changing the required step.
let nowGuideSearchStorageRefresh = 0;
const nowGuideSearchChangedKeys = new Set();
window.addEventListener("storage", event => {
  if (state?.ui?.nowGuideV1?.goal !== "search-launch" || event.storageArea !== localStorage) return;
  if (event.key !== null && !event.key.startsWith(GuruBrownCalculator.storageKey() + ":")) return;
  nowGuideSearchChangedKeys.add(event.key);
  if (nowGuideSearchStorageRefresh) return;
  nowGuideSearchStorageRefresh = setTimeout(() => {
    nowGuideSearchStorageRefresh = 0;
    const keys = new Set(nowGuideSearchChangedKeys);
    nowGuideSearchChangedKeys.clear();
    const area = state?.gates && nowGuideArea();
    const panel = document.getElementById("nowGuide");
    if (area?.scope !== "product" || !area.productId || state.ui?.nowGuideV1?.goal !== "search-launch" ||
        panel?.querySelector("[data-now-search-action]")?.dataset.product !== area.productId) return;
    const search = nowGuidePlainRead(view => {
      const item = gate8ExactEconomicsV230(area.productId).item;
      if (!item || !(keys.has(null) || keys.has(GuruBrownCalculator.storageKey(uv130CalculatorKey(item))))) return null;
      return nowGuideSearchPosition(view, area.productId);
    });
    if (search) nowGuideUpdateSearchPanel(panel, area, search);
  }, 100);
});

function nowGuideRender(path, registry, options = {}) {
  const panel = document.getElementById("nowGuide");
  if (!panel || !state?.gates) return;
  return nowGuideWithReadPass(() => {
  const all = registry || nowGuideBuildAllBlocks();
  const model = nowGuideScopeModel(all);
  path = model.path;
  const area = model.area;
  nowGuideDisplayedAllBlocks = all;
  nowGuideDisplayedPath = path;
  const previousContext = nowGuideContextKey;
  const current = nowGuideCurrent(path);
  if (previousContext !== nowGuideContextKey) options = { ...options, onlyGateId: null };
  const summary = nowGuideCompletion(path);
  const finished = summary.total > 0 && summary.done === summary.total;
  const index = current ? path.findIndex((item) => item.key === current.key) : -1;
  const reuseMissing = options.reuseMissingDetails && nowGuideMissingPresentationV1?.workspace === state &&
    nowGuideMissingPresentationV1.projectId === activeProjectId &&
    nowGuideMissingPresentationV1.key === current?.key &&
    nowGuideMissingPresentationV1.status === current?.status &&
    nowGuideMissingPresentationV1.finished === finished;
  const missingDetails = current && !finished && !current.scoped && ["gate-0", "gate-1", "gate-2", "gate-4"].includes(current.gateId)
    ? reuseMissing ? nowGuideMissingPresentationV1.details : nowGuideMissingDetails(current) : null;
  nowGuideMissingPresentationV1 = { workspace: state, projectId: activeProjectId,
    key: current?.key, status: current?.status, finished, details: missingDetails };
  const showMissing = missingDetails?.reasons?.length ||
    (current?.status === "in_progress" && missingDetails?.items.some(check => !check.fallback && !check.informational));
  nowGuideDisplayedMissing = [];
  const next = path.find(item => !["ready", "not_required"].includes(item.status));
  const progress = `<div class="now-guide-gate" data-now-count>Выполнено ${summary.done} из ${summary.total} · ${summary.percent}%</div>
    <div class="now-guide-track" role="progressbar" aria-valuenow="${summary.percent}" aria-valuemin="0" aria-valuemax="100" aria-label="Выполнено ${summary.done} из ${summary.total}"><span style="width:${summary.percent}%"></span></div>`;
  const searchMode = state.ui?.nowGuideV1?.goal === "search-launch" && area.scope === "product";
  const search = searchMode && nowGuidePlainRead(view => nowGuideSearchPosition(view, area.productId));
  const heading = `<h2>Навигатор</h2><div class="now-guide-scope" role="group" aria-label="Область навигатора"><button type="button" data-now-scope="company" aria-pressed="${area.scope === "company"}">Компания</button><button type="button" data-now-scope="product" aria-pressed="${area.scope === "product"}">Продукт / Услуга</button></div>
    <button type="button" class="now-guide-link" data-now-search-goal aria-pressed="${searchMode}">${searchMode ? "Закрыть цель" : "Запуск поисковой кампании в Яндекс Директе"}</button>`;
  if (searchMode) nowGuideUpdateSearchPanel(panel, area, search, heading);
  else panel.innerHTML = heading + `
    <strong class="now-guide-area" data-now-area>${escapeHtml(area.label)}</strong>
    ${current ? `<div class="now-guide-block" data-now-title>${escapeHtml(nowGuideDisplayTitle(current))}</div><div class="now-guide-meta"><span data-now-position>Шаг ${index + 1} из ${path.length}</span><span class="now-guide-status is-${current.status}" data-now-status>${escapeHtml(nowGuideStatusText(current.status))}</span></div>` : ""}
    ${progress}${finished ? `<strong class="now-guide-finished">Все шаги области выполнены</strong>` : current ? `${missingDetails ? `<details class="now-guide-unassigned"${showMissing ? " open" : ""}><summary>${showMissing ? "Что мешает готовности" : "Что заполнить"}</summary>${nowGuideMissingHtml(current, missingDetails)}</details>` : ""}<div class="now-guide-gate">${guruGateLabel(current.gateId)} · ${escapeHtml(NOW_GATE_NAMES[current.gateId] || "")}</div>` : `<div class="now-guide-block">${area.scope === "product" && !area.productId ? "Выберите продукт или услугу в каталоге" : "В этой области пока нет шагов"}</div>`}
    ${area.scope === "product" ? `<button type="button" class="now-guide-link" data-now-catalog>${area.productId ? "Открыть каталог продуктов" : "Выбрать продукт / услугу"}</button>` : ""}
    <details class="now-guide-unassigned"><summary>Как считается готовность</summary><p>Выполнено: «Готово» и «Не требуется». Порядковый номер шага не участвует в проценте. Взвешенная готовность к запуску по предполётным шагам этой области: ${nowGuideLaunchReadiness(path.filter(nowGuideIsPreflight)).percent}% — промежуточные статусы учитываются частично.</p></details>
    ${next ? `<div class="now-guide-gate">Следующее действие</div><button type="button" class="now-guide-link" data-now-action>${escapeHtml(nowGuideDisplayTitle(next))} →</button>` : ""}
    ${current ? `<div class="now-guide-actions"><button type="button" data-now-prev ${index === 0 ? "disabled" : ""}>◀ Назад</button><button type="button" data-now-next ${index + 1 >= path.length ? "disabled" : ""}>Далее ▶</button></div><button type="button" class="now-guide-link" data-now-current>К текущему</button>` : ""}
    ${model.ambiguous.length ? `<details class="now-guide-unassigned"><summary>Вне расчёта: ${model.ambiguous.length}</summary><p>Смешанные блоки или неоднозначная принадлежность. Исходные связи сохранены.</p><ul>${model.ambiguous.map(row => `<li>${escapeHtml(guruGateLabel(row.gateId))} · ${escapeHtml(row.id)}</li>`).join("")}</ul></details>` : ""}`;
  const nav = document.getElementById("gateNav");
  if (!nav) return;
  if (options.selectionOnly && previousContext === nowGuideContextKey) {
    nav.querySelectorAll("[data-now-step]").forEach(button => {
      const selected = button.dataset.nowStep === current?.key;
      button.classList.toggle("is-current", selected);
      if (selected) button.setAttribute("aria-current", "step");
      else button.removeAttribute("aria-current");
    });
    nav.querySelectorAll(".gate-btn[data-gate-id]").forEach(button =>
      button.classList.toggle("now-guide-gate-current", button.dataset.gateId === current?.gateId));
    const disclosure = nav.querySelector(`[data-now-disclosure="${CSS.escape(current?.gateId || "")}"]`);
    if (disclosure) nowGuideSetGateExpanded(disclosure, true);
    return;
  }
  nav.querySelectorAll("[data-now-children]").forEach((node) => {
    if (!options.onlyGateId || node.dataset.nowChildren === options.onlyGateId) node.remove();
  });
  nav.querySelectorAll(".gate-btn[data-gate-id]").forEach((button) => {
    const gateId = button.dataset.gateId;
    if (options.onlyGateId && gateId !== options.onlyGateId) return;
    const children = path.filter((item) => item.gateId === gateId);
    // Navigation and disclosure are separate sibling buttons. The existing
    // gate button retains its original navigation listener and identity.
    button.removeAttribute("aria-expanded");
    let row = button.closest(".now-guide-gate-row");
    if (!children.length) {
      button.classList.remove("now-guide-gate-current");
      if (row) row.replaceWith(button);
      return;
    }
    if (!row) {
      row = document.createElement("div");
      row.className = "now-guide-gate-row";
      button.before(row);
      row.append(button);
    }
    let disclosure = row.querySelector("[data-now-disclosure]");
    if (!disclosure) {
      disclosure = document.createElement("button");
      disclosure.type = "button";
      disclosure.className = "now-guide-disclosure";
      disclosure.dataset.nowDisclosure = gateId;
      disclosure.innerHTML = '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="m9 5 7 7-7 7"/></svg>';
      row.append(disclosure);
    }
    button.classList.toggle("now-guide-gate-current",
      children.some((item) => item.key === current?.key));
    const expanded = nowGuideExpanded.has(gateId);
    const list = document.createElement("div");
    list.id = `now-guide-children-${gateId}`;
    list.className = "now-guide-children";
    list.dataset.nowChildren = gateId;
    list.innerHTML = children.map((item) => `<button type="button" class="now-guide-child ${item.key === current?.key ? "is-current" : ""}" data-now-step="${escapeAttr(item.key)}" title="${escapeAttr(nowGuideDisplayTitle(item))}"><span class="now-guide-dot ${item.status === "ready" || item.status === "not_required" ? "is-done" : ""}"></span><span>${escapeHtml(nowGuideDisplayTitle(item))}</span></button>`).join("");
    if (gateId === "gate-4" && area.scope === "company") {
      const title = nowGuideDisplayTitle({ gateId, scope: "company", title: G4_COMPANY_PROMOTION_VISUALIZATION });
      list.insertAdjacentHTML("beforeend", `<button type="button" class="now-guide-child" data-now-g4-visualization><span>${escapeHtml(title)}</span></button>`);
    }
    row.insertAdjacentElement("afterend", list);
    disclosure.setAttribute("aria-controls", list.id);
    nowGuideSetGateExpanded(disclosure, expanded);
  });
  });
}

function nowGuideSelect(item, path = nowGuideBuildPath()) {
  const area = nowGuideArea();
  if (!item || item.scope !== area.scope || area.scope === "product" && item.productId !== area.productId || !path.some(row => row.key === item.key)) return;
  // Establish the project/product context before choosing the requested
  // step. The first render after a product switch otherwise resets the key
  // and leaves the guide on a different block from the one scrolled into view.
  nowGuideCurrent(path);
  nowGuideNavigationSnapshotActive = true;
  nowGuideNavigationSnapshot = null;
  nowGuideReviewKey = item.key;
  nowGuideRemember(item);
  nowGuideExpanded.add(item.gateId);
  const reuseMenu = path === nowGuideDisplayedPath;
  nowGuideRender(path, reuseMenu ? nowGuideDisplayedAllBlocks : undefined, { selectionOnly: reuseMenu });
  nowGuideOpen(item);
}

function nowGuideFindNode(item) {
  const root = document.getElementById("contentArea");
  if (!root) return null;
  const attr = (value) => CSS.escape(String(value));
  if (item.gateId === "gate-1") return nowGuideGate1Node(item);
  if (item.gateId === "gate-4" && item.selector) return root.querySelector(item.selector);
  if (item.kind === "card") {
    const card = root.querySelector(`[data-card="${attr(item.id)}"], [data-card-row="${attr(item.id)}"]`);
    return card?.matches("details.gate0-card")
      ? card.querySelector(":scope > summary") || card
      : card?.querySelector(":scope > .g1-card-header, :scope > .work-card-header") || card;
  }
  if (item.kind === "wizard") {
    const card = root.querySelector(`[data-g2w-card-view="${attr(item.wizardId)}"][data-g2w-product-id="${attr(item.productId || "")}"]`);
    if (card) return card.querySelector(":scope > summary") || card;
    // The company wizard was replaced by the unified Metrika block. Its
    // historic anchors still identify the exact counter/goals source.
    const anchor = ({ counter: "g2-metrika-company-counter", goal: "g2-metrika-company-goals" })[item.wizardId];
    const source = anchor && root.querySelector(`#${attr(anchor)}`);
    return source?.querySelector(":scope > summary, :scope > .g2mu-step-heading") || source || null;
  }
  if (item.kind === "service") {
    const card = root.querySelector(`[data-g2sb-id="${attr(item.id)}"][data-g2sb-product-id="${attr(item.productId || "")}"]`);
    return card?.querySelector(":scope > summary") || card;
  }
  if (item.kind === "stage") return root.querySelector(
    `[data-g3ro-stage="${attr(`${item.scope || "product"}:${item.productId || "project"}:${item.id}`)}"] > summary`);
  if (item.kind === "channel") return root.querySelector(`[data-g4camp-toggle="${attr(g4CampaignStateKey(item.productId, item.id))}"]`);
  if (item.kind === "gate5") {
    const owner = item.scoped ? root.querySelector(`[data-g5-eval-legacy-blocks="${attr(JSON.stringify([item.scope, item.productId || ""]))}"]`) : root;
    return owner?.querySelector(`[data-gate5-open="${attr(item.id)}"]`) || null;
  }
  if (item.kind === "event") {
    const card = root.querySelector(`[data-g6-event-detail="${attr(item.id)}"]`);
    return card?.querySelector(":scope > summary") || card;
  }
  if (item.kind === "calendar") return [...root.querySelectorAll("[data-g6-day-content] [data-g6-calendar-event]")]
    .find(node => node.dataset.g6CalendarEvent === item.eventId && node.dataset.date === item.date)?.querySelector(":scope > summary") || null;
  if (item.kind === "task") return root.querySelector(`[data-g7-task="${attr(item.id)}"]`);
  if (item.kind === "forecast") return root.querySelector(item.scope === "company" ? '[data-g8-company-section="expect"] > summary' : '[data-g8-v3-section="expect"] > button');
  if (item.kind === "map") {
    const card = root.querySelector(`[data-pv140-map-index="${attr(item.id)}"]`);
    return card?.querySelector(":scope > .pv140-product-head") || card || null;
  }
  if (item.kind === "demand") return root.querySelector('[data-gate1-toggle-section="demand_semantics"]');
  if (item.kind === "unit") return root.querySelector('[data-gate1-toggle-section="unit_economics"]');
  if (item.kind === "comparison") return root.querySelector("[data-project-comparison-toggle]");
  if (item.kind === "audience") return root.querySelector("[data-target-audience-toggle]");
  const candidates = [...root.querySelectorAll("h2,h3,h4,.g1-card-title,.subblock-title,.work-card-title")];
  return candidates.find((node) => nowGuideSafeText(
    node.dataset.guruBlockTitleOriginal || node.textContent,
  ) === nowGuideSafeText(item.title)) || null;
}

function nowGuideReveal(item) {
  const root = document.getElementById("contentArea");
  if (!root) return false;
  if (item.gateId === "gate-6" && typeof g6CalendarEnsureMounted === "function") g6CalendarEnsureMounted();
  if (item.kind === "calendar") {
    const view = root.querySelector("[data-g6-unified]")?.g6Calendar?.view;
    if (!view) return false;
    if (view.date !== item.date || view.scope !== item.scope || view.productId !== (item.productId || "") || view.tool)
      g6CalendarChangeView({ date: item.date, scope: item.scope, productId: item.productId || "", tool: "",
        quarterSelected: item.date !== g6CalendarClock().day });
  }
  if (item.gateId === "gate-1") nowGuideGate1Reveal(item);
  if (item.gateId === "gate-3" || item.gateId === "gate-4") nowGuideReveal34(item);
  if (item.gateId === "gate-6" && item.kind === "event") {
    const view = root.querySelector("[data-g6-unified]")?.g6Calendar?.view;
    if (view && (view.scope !== item.scope || item.scope === "product" && view.productId !== item.productId)) {
      g6CalendarChangeView({ scope: item.scope, productId: item.productId });
      return false;
    }
    g6CalendarRevealLegacy(item.id);
  }
  let node = nowGuideFindNode(item);
  if (node) {
    const closedSection = node.closest(".g1-section:not(.is-open), .analytics-subblock:not(.is-open)");
    if (closedSection && item.gateId !== "gate-1") {
      const toggle = closedSection.querySelector(":scope > [data-gate1-toggle-section]");
      if (toggle) { toggle.click(); return false; }
    }
    const hiddenGate0Section = node.closest(".gate0-section-content-hidden");
    if (hiddenGate0Section) {
      let heading = hiddenGate0Section.previousElementSibling;
      while (heading && !heading.matches("[data-gate0-section-heading]"))
        heading = heading.previousElementSibling;
      if (heading?.dataset.gate0SectionHeading)
        gate0SetSectionOpen(heading.dataset.gate0SectionHeading, true);
    }
    const service = node.closest("details.g2sb-block, details.g2w-card");
    if (service && !service.open) {
      service._guruRenderedOpen = true;
      service.dataset.guruDisclosureExpectedV512 = "1";
      service.open = true;
    }
    const closedGate0Card = node.closest("details.gate0-card:not([open])");
    if (closedGate0Card) {
      closedGate0Card._guruRenderedOpen = true;
      closedGate0Card.open = true;
    }
    node = nowGuideOpenAncestors(node);
    if (!node) return false;
    if (nowGuideHighlightedNode) nowGuideHighlightedNode.classList.remove("now-guide-highlight");
    clearTimeout(nowGuideHighlightTimer);
    nowGuideHighlightedNode = node;
    node.classList.add("now-guide-highlight");
    node.scrollIntoView({ behavior: "instant", block: "start" });
    nowGuideHighlightTimer = setTimeout(() => {
      node.classList.remove("now-guide-highlight");
      if (nowGuideHighlightedNode === node) nowGuideHighlightedNode = null;
    }, 2400);
    return true;
  }
  if (item.gateId === "gate-1") {
    const gate = state?.gates?.find((gate) => gate.id === "gate-1");
    const cardSection = item.kind === "card" && gate
      ? getGate1Sections(gate, gate.cards).find((entry) =>
        entry.allInnerCards?.some((card) => card.id === item.id))?.key : "";
    const sectionKey = item.kind === "map" ? "pain_jtbd_offer" :
      cardSection || "site_audit";
    const section = root.querySelector(`[data-gate1-toggle-section="${CSS.escape(sectionKey)}"]`);
    if (section && !section.closest(".g1-section, .analytics-subblock")?.classList.contains("is-open")) {
      section.click();
      return false;
    }
  }
  if (item.gateId === "gate-7") {
    const section = root.querySelector(`[data-g7-toggle-section="${CSS.escape(item.section || "")}"]`);
    if (section && !section.closest(".gate7-section")?.classList.contains("is-open")) {
      nowGuideEphemeralGate7Sections.add(item.section);
      renderGate();
      return false;
    }
  }
  return false;
}

function nowGuideOpen(item, missing = null) {
  if (!item) return;
  if (item.gateId === "gate-0" && typeof guruPassportOpenLegacyMetricTarget === "function" &&
      guruPassportOpenLegacyMetricTarget({ gateId: item.gateId, cardId: item.id, productId: item.productId })) {
    nowGuideInvalidateNavigation();
    return;
  }
  if (item.kind === "task") g8PrepareSourceV3({ kind: "gate7-task-v1", taskId: item.id });
  let contextChanged = false;
  if (item.kind === "gate5" && item.scoped) {
    contextChanged = g5EvalSelectDirectRoute(item.scope, item.productId);
    if (contextChanged) guruInvalidateGateViewCache("gate-5");
  }
  if (missing?.sourceItem) return nowGuideOpen(missing.sourceItem, { ...missing, sourceItem: null });
  nowGuideInvalidateNavigation();
  if (!nowGuideNavigationSnapshotActive) {
    nowGuideNavigationSnapshotActive = true;
    nowGuideNavigationSnapshot = null;
  }
  if (item.kind === "calendar") {
    const current = g6CalendarEntries().find(row => row.id === item.eventId);
    if (current?.date && current.date !== item.date && current.repeat !== "yearly") {
      item = { ...item, date: current.date };
      g6CalendarMessage(state, "Плановая дата события изменилась. Показана актуальная карточка.");
    }
  }
  const destinationGate = item.gateId === "gate-6" ? "gate-4" : item.gateId;
  nowGuideProtectedGate = destinationGate;
  const projectId = activeProjectId;
  const areaKey = nowGuideArea().key;
  const ticket = ++nowGuideNavigationTicket;
  nowGuideGate1NavigationPending = item.gateId === "gate-1";
  if (nowGuideGate1NavigationPending) nowGuideGate1PassiveCalculators = true;
  const sameGate = activeView === "gate" && activeGateId === destinationGate;
  const needsRender = contextChanged || !nowGuideFindNode(item);
  // Selecting an already mounted step is a local disclosure operation. Keep
  // its inputs, handlers and independent open blocks instead of rebuilding.
  nowGuideNavigationDispatchDepth += 1;
  try {
    if (sameGate && needsRender && guruRenderedGateId === destinationGate) renderGate();
    else guruNavigateToGate(destinationGate);
  } finally { nowGuideNavigationDispatchDepth -= 1; }
  document.getElementById("appShell")?.classList.remove("sidebar-open");
  document.body.style.overflow = "";
  let observer;
  let deadline;
  const cancel = () => {
    observer?.disconnect();
    clearTimeout(deadline);
    if (nowGuideCancelNavigation === cancel) {
      nowGuideCancelNavigation = null;
      nowGuideNavigationSnapshotActive = false;
      nowGuideNavigationSnapshot = null;
      nowGuideGate1NavigationPending = false;
    }
  };
  nowGuideCancelNavigation = cancel;
  const valid = () => ticket === nowGuideNavigationTicket && activeView === "gate" &&
    activeGateId === destinationGate && activeProjectId === projectId && nowGuideArea().key === areaKey;
  const seek = () => {
    if (!valid()) { cancel(); return; }
    if (guruRenderedGateId === destinationGate && nowGuideReveal(item)) {
      observer?.disconnect();
      clearTimeout(deadline);
      nowGuideGate1NavigationPending = false;
      nowGuideNavigationSnapshotActive = false;
      nowGuideNavigationSnapshot = null;
      if (missing && !missing.fallback) {
        if (item.gateId === "gate-4") nowGuideGate4RevealMissing(item, missing);
        const field = nowGuideMissingNode(missing);
        if (field) {
          for (let parent = field.parentElement; parent && parent !== els.contentArea; parent = parent.parentElement) {
            if (["gate-1", "gate-2", "gate-3", "gate-4"].includes(item.gateId)) {
              if (parent.hidden) parent.hidden = false;
              if (parent.matches(".target-audience-panel, .uv130-item, .g1-card, .unit-direction-group")) {
                parent.classList.add("is-open"); parent.classList.remove("is-collapsed");
              }
            }
            if (parent.matches("details") && !parent.open) {
              parent._guruRenderedOpen = true;
              if (["gate-1", "gate-2", "gate-3", "gate-4"].includes(item.gateId)) parent.dataset.guruDisclosureExpectedV512 = "1";
              parent.open = true;
            }
          }
          if (nowGuideHighlightedNode) nowGuideHighlightedNode.classList.remove("now-guide-highlight");
          nowGuideHighlightedNode = field;
          field.classList.add("now-guide-highlight");
          clearTimeout(nowGuideHighlightTimer);
          nowGuideHighlightTimer = setTimeout(() => {
            field.classList.remove("now-guide-highlight");
            if (nowGuideHighlightedNode === field) nowGuideHighlightedNode = null;
          }, 2400);
          field.scrollIntoView({ behavior: "instant", block: "center" });
          if (!missing.step) field.focus({ preventScroll: true });
          if (nowGuideCancelNavigation === cancel) nowGuideCancelNavigation = null;
          return;
        }
        nowGuideRender(nowGuideDisplayedPath);
      }
      // Run after the renderer's queued layout/anchor callbacks. A later
      // user command invalidates both frames, including same-Gate jumps.
      requestAnimationFrame(() => requestAnimationFrame(() => {
        if (!valid()) return;
        const node = nowGuideFindNode(item);
        if (!node) return;
        if (!node.classList.contains("now-guide-highlight")) nowGuideReveal(item);
        const rect = node.getBoundingClientRect();
        if (rect.top < 0 || rect.bottom > window.innerHeight)
          node.scrollIntoView({ behavior: "instant", block: "start" });
      }));
      if (nowGuideCancelNavigation === cancel) nowGuideCancelNavigation = null;
      return;
    }
  };
  observer = new MutationObserver(seek);
  observer.observe(els.contentArea, { childList: true, subtree: true, attributes: true,
    attributeFilter: ["open", "hidden", "class"] });
  deadline = setTimeout(cancel, 15000);
  seek();
}

const nowGuidePreviousRenderGateNav = renderGateNav;
renderGateNav = function (...args) {
  // Gate 1 input and blur share the deferred assessment below. Rebuilding
  // navigation here would synchronously assess every gate between cells.
  if (activeGateId === "gate-1" && guruUserEditDispatchActive) return;
  // Fast Gate transitions only change the selected menu button. Entering a
  // read pass here used to prepare an entire workspace view for that toggle.
  if (guruFastGateNavigation) return nowGuidePreviousRenderGateNav.apply(this, args);
  const renderNavigation = () => {
    const result = nowGuidePreviousRenderGateNav.apply(this, args);
    if (!(guruUserEditDispatchActive && guruUserEditEventType === "input") && !guruFastGateNavigation)
      nowGuideRender();
    return result;
  };
  // Navigation in these two gates reads legacy derived statuses through a
  // private view. A menu render must not synchronise other gates' evidence.
  if (["gate-1", "gate-2", "gate-3", "gate-4"].includes(activeGateId) && !guruUserEditDispatchActive)
    return nowGuideWithReadPass(() => nowGuidePlainRead(renderNavigation));
  return nowGuideWithReadPass(renderNavigation);
};

// Intent is monotonic: away-and-back must not revive an old scroll frame.
// Native calendar links allocate their own revision before calling this
// function, so external Gate navigation cancels the guide ticket only.
const nowGuidePreviousNavigate = guruNavigateToGate;
guruNavigateToGate = function (...args) {
  if (!nowGuideNavigationDispatchDepth) nowGuideInvalidateNavigation(false);
  return nowGuidePreviousNavigate.apply(this, args);
};
const nowGuidePreviousNavigateProject = guruNavigateToProject;
guruNavigateToProject = function (...args) {
  if (!nowGuideNavigationDispatchDepth) nowGuideInvalidateNavigation();
  return nowGuidePreviousNavigateProject.apply(this, args);
};
document.addEventListener("change", event => {
  if (nowGuideIsProductSelectionV1(event.target)) nowGuideInvalidateNavigation();
}, true);

document.getElementById("nowGuide")?.addEventListener("change", event => {
  if (!event.target.matches("[data-now-search-product]")) return;
  const product = guruV194Product(event.target.value,state);
  if (!product) { event.target.value = nowGuideArea().productId; return; }
  if (typeof g5FlushGoalSave === "function") g5FlushGoalSave();
  const ui = guruV194Ui(state);
  ui.selectedProductId = product.id;
  const categories = megaPlatformProductCategoryIds(product,state);
  if (!categories.includes(ui.selectedCategoryId)) ui.selectedCategoryId = categories[0] || "__uncategorized__";
  guruV194PersistProductSelectionV1(state);
  nowGuideSearchCursor = null;
  nowGuideMarkWorkspaceChanged({selectionOnly:true});
  nowGuideRender();
  document.querySelector("#nowGuide [data-now-search-action]")?.click();
});

document.getElementById("nowGuide")?.addEventListener("click", (event) => {
  const button = event.target.closest("button");
  if (!button) return;
  if (button.hasAttribute("data-now-search-goal")) {
    const ui = ((state.ui ||= {}).nowGuideV1 ||= {});
    const close = ui.goal === "search-launch" && ui.scope === "product";
    nowGuideSearchCursor = null;
    if (close) {
      delete ui.goal;
      document.querySelector("[data-gsf-search-verdict]")?.remove();
    }
    else ui.goal = "search-launch";
    nowGuideSetScope("product");
    if (!close && nowGuideArea().productId) document.querySelector("#nowGuide [data-now-search-action]")?.click();
    return;
  }
  if (button.hasAttribute("data-now-search-action") || button.hasAttribute("data-now-search-move") || button.hasAttribute("data-now-search-index")) {
    const area = nowGuideArea();
    if (area.scope !== "product" || state.ui?.nowGuideV1?.goal !== "search-launch") return;
    const displayed = button.closest("#nowGuide").querySelector("[data-now-search-action]");
    const panel = button.closest("#nowGuide").querySelector("[data-index]");
    if (displayed.dataset.product !== area.productId) return nowGuideRender();
    const move = button.dataset.nowSearchMove;
    const jump = button.hasAttribute("data-now-search-index");
    const offset = jump ? Number(button.dataset.nowSearchIndex)-Number(panel.dataset.index) : move === "back" ? -1 : move === "next" ? 1 : move === "current" ? "current" : 0;
    const position = nowGuidePlainRead(view => nowGuideSearchPosition(view, area.productId, offset, {
      index:Number(panel.dataset.index), title:displayed.dataset.action
    }));
    if (!position) return nowGuideRender();
    nowGuideSearchCursor = position.index === position.required ? null : {key:position.key,index:position.index};
    const action = position.action;
    if (move || jump) nowGuideUpdateSearchPanel(button.closest("#nowGuide"), area, position);
    document.getElementById("appShell")?.classList.remove("sidebar-open");
    document.body.style.overflow = "";
    nowGuideOpenSearchStep(action);
    return;
  }
  if (button.hasAttribute("data-now-scope")) { nowGuideSetScope(button.dataset.nowScope); return; }
  if (button.hasAttribute("data-now-catalog")) { guruNavigateToGate("gate-0"); return; }
  const path = nowGuideDisplayedPath;
  if (button.hasAttribute("data-now-action")) { nowGuideSelect(path.find(item => !["ready", "not_required"].includes(item.status)), path); return; }
  const current = nowGuideCurrent(path);
  const index = path.findIndex((item) => item.key === current?.key);
  if (button.hasAttribute("data-now-missing")) {
    nowGuideOpen(current, nowGuideDisplayedMissing[Number(button.dataset.nowMissing)]);
    return;
  }
  if (button.hasAttribute("data-now-launch")) {
    nowGuideOpen(path.find(item => item.gateId === "gate-4" && item.kind === "channel")); return;
  }
  if (button.hasAttribute("data-now-after")) {
    nowGuideOpen(nowGuideAfterLaunch(nowGuideDisplayedAllBlocks).find(item => !["ready", "not_required"].includes(item.status))); return;
  }
  if (button.hasAttribute("data-now-current")) {
    nowGuideSelect(path.find((item) => !["ready", "not_required"].includes(item.status)) || path[0], path);
  } else if (button.hasAttribute("data-now-prev")) {
    nowGuideSelect(path[index - 1], path);
  } else if (button.hasAttribute("data-now-next")) {
    nowGuideSelect(path[index + 1], path);
  }
});

let nowGuideMissingRefreshTimer = 0;
let nowGuideMissingRefreshIdle = 0;
let nowGuideMissingRefreshEpoch = 0;
function nowGuideScheduleMissingRefresh(event) {
  if (nowGuideIsImplementationPicker(event.target)) return;
  if (event.target?.matches?.("[data-goat-product-implemented-v554], [data-goat-product-exclude-v553]")) return;
  // Picker and Passport drafts stay outside project data until Save is pressed.
  if (event.target?.closest?.("[data-mega-platform-picker], " + GURU_PASSPORT_DRAFT_SELECTOR)) return;
  if (!event.target?.closest?.("#contentArea") || nowGuideCurrent(nowGuideDisplayedPath)?.gateId !== "gate-0") return;
  const workspace = state;
  const projectId = activeProjectId;
  const gateId = activeGateId;
  const epoch = ++nowGuideMissingRefreshEpoch;
  clearTimeout(nowGuideMissingRefreshTimer);
  if (nowGuideMissingRefreshIdle && typeof cancelIdleCallback === "function")
    cancelIdleCallback(nowGuideMissingRefreshIdle);
  nowGuideMissingRefreshIdle = 0;
  const refresh = () => nowGuideWithReadPass(() => {
    nowGuideMissingRefreshIdle = 0;
    if (epoch !== nowGuideMissingRefreshEpoch || state !== workspace ||
        activeProjectId !== projectId || activeGateId !== gateId) return;
    const gate = state?.gates?.find((gate) => gate.id === "gate-0");
    if (!gate) return;
    const statuses = guruGateBlockStatuses(gate);
    const ids = nowGuideGate0Cards(gate).map((card) => card.id);
    // Publish this one assessment to all three Gate 0 status surfaces in
    // the same input cycle, without rebuilding or saving the form.
    ids.forEach((id, index) => {
      const badge = document.querySelector(`details.gate0-card[data-card-row="${CSS.escape(id)}"] .gate0-card-status`);
      if (!badge) return;
      const status = guruNormBlockStatus(statuses[index]);
      badge.className = `gate0-card-status status-${status}`;
      badge.textContent = STATUS_LABELS[status] || status;
    });
    const readiness = guruReadinessFromStatuses(statuses);
    guruGateReadinessCache.set(gate.id, readiness);
    const menu = document.querySelector('[data-gate-id="gate-0"] .small');
    if (menu) menu.textContent = `${readiness.total} блоков, прогресс ${readiness.percent}%`;
    const path = nowGuideDisplayedPath.map((item) => item.gateId === "gate-0"
      ? { ...item, status: guruNormBlockStatus(statuses[ids.indexOf(item.id)]) } : item);
    if (path.some((item, index) => item.status !== nowGuideDisplayedPath[index]?.status)) {
      const registry = nowGuideDisplayedAllBlocks.map((item) => item.gateId === gate.id
        ? { ...item, status: guruNormBlockStatus(statuses[ids.indexOf(item.id)]) } : item);
      nowGuideRender(path, registry);
    } else {
      nowGuideDisplayedPath = path;
      const html = nowGuideMissingHtml(nowGuideCurrent(path));
      const current = document.querySelector("#nowGuide .now-guide-missing");
      if (current && current.outerHTML !== html) current.outerHTML = html;
    }
  });
  nowGuideMissingRefreshTimer = setTimeout(() => {
    nowGuideMissingRefreshTimer = 0;
    if (epoch !== nowGuideMissingRefreshEpoch) return;
    if (typeof requestIdleCallback === "function")
      nowGuideMissingRefreshIdle = requestIdleCallback(refresh, { timeout: 800 });
    else setTimeout(refresh, 0);
  }, event.type === "change" ? 150 : 350);
}
let nowGuideGate12RefreshTimer = 0;
let nowGuideGate12RefreshIdle = 0;
let nowGuideGate12RefreshEpoch = 0;
let nowGuideGate1RefreshTimer = 0;
let nowGuideGate1RefreshIdle = 0;
let nowGuideGate1RefreshTask = null;
function nowGuideQueueGate1Refresh(task = nowGuideGate1RefreshTask) {
  nowGuideGate1RefreshTask = task;
  clearTimeout(nowGuideGate1RefreshTimer);
  if (nowGuideGate1RefreshIdle && typeof cancelIdleCallback === "function")
    cancelIdleCallback(nowGuideGate1RefreshIdle);
  nowGuideGate1RefreshIdle = 0;
  if (!task) return;
  nowGuideGate1RefreshTimer = setTimeout(() => {
    nowGuideGate1RefreshTimer = 0;
    const run = () => {
      nowGuideGate1RefreshIdle = 0;
      if (Date.now() - guruLastUserEditAt < 400) {
        nowGuideQueueGate1Refresh();
        return;
      }
      const pending = nowGuideGate1RefreshTask;
      nowGuideGate1RefreshTask = null;
      pending?.();
    };
    if (typeof requestIdleCallback === "function")
      nowGuideGate1RefreshIdle = requestIdleCallback(run, { timeout: 1000 });
    else nowGuideGate1RefreshTimer = setTimeout(run, 0);
  }, 400);
}
for (const type of ["pointerdown", "keydown", "focusin"])
  document.addEventListener(type, event => {
    if (activeGateId === "gate-1" && nowGuideGate1RefreshTask && event.target?.closest?.("#contentArea"))
      nowGuideQueueGate1Refresh();
  }, true);
function nowGuideScheduleGate12Refresh(event) {
  if (nowGuideIsImplementationPicker(event.target)) return;
  // Product-card decisions already publish their own section status and
  // update the cached guide registry. Reassessing every Gate 1 block here
  // clones the full workspace and delays the next interaction.
  if (event.target?.matches?.("[data-goat-product-implemented-v554], [data-goat-product-exclude-v553]")) return;
  if (event.target?.closest?.("[data-mega-platform-picker], " + GURU_PASSPORT_DRAFT_SELECTOR)) return;
  // The add-competitor form is only a draft until submit. Its keystrokes do
  // not alter readiness and must not start a costly Gate 1 assessment.
  if (event.target?.closest?.("[data-company-competitor-form]")) return;
  if (!event.target?.closest?.("#contentArea") ||
      (!["gate-1", "gate-2", "gate-3", "gate-4"].includes(activeGateId) &&
       !(activeGateId === "gate-0" && nowGuideCurrent(nowGuideDisplayedPath)?.gateId === "gate-3"))) return;
  nowGuideQueueGate12ReadinessRefresh(event.type);
}
// Native edits and programmatic confirmations publish through the same queue.
// The queue reads current results; it never changes or saves project records.
let nowGuideGate12PendingRefresh = null;
function nowGuideQueueGate12ReadinessRefresh(reason = "change", gateId = activeGateId) {
  const workspace = state, projectId = activeProjectId, viewGateId = activeGateId;
  const productId = state?.project?.gate0ScopeUiV194?.selectedProductId;
  let pending = nowGuideGate12PendingRefresh;
  if (!pending || pending.workspace !== workspace || pending.projectId !== projectId ||
      pending.viewGateId !== viewGateId || pending.productId !== productId)
    nowGuideGate12PendingRefresh = pending = { workspace, projectId, viewGateId, productId, gates: new Set(), commit: false };
  pending.gates.add(gateId);
  pending.commit ||= reason === "commit";
  const refresh = () => nowGuideWithReadPass(() => {
    nowGuideGate12RefreshIdle = 0;
    if (nowGuideGate12PendingRefresh !== pending) return;
    nowGuideGate12PendingRefresh = null;
    if (state !== workspace || activeProjectId !== projectId || activeGateId !== viewGateId ||
        state?.project?.gate0ScopeUiV194?.selectedProductId !== productId) return;
    let path = nowGuideDisplayedPath, registry = nowGuideDisplayedAllBlocks;
    const identity = item => `${item.kind}:${item.productId || ""}:${item.id}`;
    // Retain every source requested in this batch, including an offscreen
    // Gate 2 result followed by an edit in the currently displayed gate.
    for (const id of new Set([...pending.gates, "gate-3"])) {
      const gate = state.gates.find(gate => gate.id === id);
      if (!gate || !["gate-0", "gate-1", "gate-2", "gate-3", "gate-4"].includes(id)) continue;
      const statuses = guruGateBlockStatuses(gate);
      const descriptors = nowGuideDescriptors(gate, statuses);
      const byId = new Map(descriptors.map(item => [identity(item), { ...item, status: guruNormBlockStatus(item.status) }]));
      path = path.map(item => item.gateId === id ? { ...item, ...byId.get(identity(item)) } : item);
      registry = registry.map(item => item.gateId === id ? { ...item, ...byId.get(identity(item)) } : item);
      const summary = guruReadinessFromStatuses(statuses);
      guruGateReadinessCache.set(id, summary);
      const menu = document.querySelector(`[data-gate-id="${id}"] .small`);
      if (menu) menu.textContent = `${summary.total} блоков, прогресс ${summary.percent}%`;
      if (id === "gate-1" && viewGateId === id) nowGuideGate1Refresh(descriptors, true);
      if (id === "gate-4" && viewGateId === id) descriptors.forEach(item => {
        // Both canonical campaign views use this same assessment.
        els.contentArea.querySelectorAll(item.selector).forEach(header => {
          const badge = header.querySelector(".status-pill");
          if (!badge) return;
          [...badge.classList].filter(name => name !== "status-pill" && name.startsWith("status-")).forEach(name => badge.classList.remove(name));
          badge.classList.add(`status-${item.rawStatus || item.status}`);
          badge.textContent = item.pageBadge;
        });
      });
    }
    nowGuideRender(path, registry);
  });
  const epoch = ++nowGuideGate12RefreshEpoch;
  clearTimeout(nowGuideGate12RefreshTimer);
  if (nowGuideGate12RefreshIdle && typeof cancelIdleCallback === "function") cancelIdleCallback(nowGuideGate12RefreshIdle);
  nowGuideGate12RefreshIdle = 0;
  const run = () => { if (epoch === nowGuideGate12RefreshEpoch) refresh(); };
  if (viewGateId === "gate-1" && pending.gates.has("gate-1")) nowGuideQueueGate1Refresh(run);
  else nowGuideGate12RefreshTimer = setTimeout(() => {
    nowGuideGate12RefreshTimer = 0;
    if (epoch !== nowGuideGate12RefreshEpoch) return;
    if (typeof requestIdleCallback === "function")
      nowGuideGate12RefreshIdle = requestIdleCallback(run, { timeout: pending.commit ? 100 : 800 });
    else setTimeout(run, 0);
  }, pending.commit ? 0 : reason === "change" ? 150 : 350);
}

document.addEventListener("input", nowGuideScheduleGate12Refresh);
document.addEventListener("change", nowGuideScheduleGate12Refresh);

// Gate 2 also commits from asynchronous URL checks, confirmation buttons and
// service actions. Those paths have no native input/change event.
const nowGuidePreviousG2Refresh = g2wRefresh;
g2wRefresh = function (...args) {
  const result = nowGuidePreviousG2Refresh.apply(this, args);
  if (state?.gates && nowGuideSourceWorkspaceV1(state) === state) {
    nowGuideMarkWorkspaceChanged();
    nowGuideQueueGate12ReadinessRefresh("commit", "gate-2");
  }
  return result;
};


// Cached pages retain editable nodes and drafts. Refresh Gate 2's derived
// presentation after reattachment so an offscreen result cannot restore a
// stale status or a disabled "checking" button from the detached DOM.
const nowGuidePreviousRestoreGateView = guruRestoreCachedGateView;
guruRestoreCachedGateView = function (gateId) {
  const restored = nowGuidePreviousRestoreGateView.apply(this, arguments);
  if (restored && gateId === "gate-2") {
    if (typeof g2AutoSiteRefresh === "function") g2AutoSiteRefresh();
    else g2wRefresh();
  }
  return restored;
};

let nowGuideProductDecisionRenderQueuedV554 = false;
function nowGuideProductDecisionChangedV554(productId, section, status) {
  if (!productId || !GOAT_PRODUCT_COUNTED_SECTION_SET_V553.has(section) ||
      state?.project?.gate0ScopeUiV194?.selectedProductId !== productId ||
      !nowGuideDisplayedAllBlocks.length) return;
  const key = `gate-1:product-card-section:${productId}:card-24:${section}`;
  const all = nowGuideDisplayedAllBlocks.slice();
  const currentIndex = all.findIndex((item) => item.key === key);
  if (status === "excluded") {
    if (currentIndex >= 0) all.splice(currentIndex, 1);
  } else if (currentIndex >= 0) {
    all[currentIndex] = { ...all[currentIndex], status };
  } else {
    const order = GOAT_PRODUCT_COUNTED_SECTIONS_V553.indexOf(section);
    const item = { id: `card-24:${section}`, title: GOAT_PRODUCT_COUNTED_SECTION_TITLES_V553[order], kind: "product-card-section",
      section, productId, gateId: "gate-1", key, status };
    let insert = all.findIndex((entry) => entry.gateId === "gate-1" &&
      entry.kind === "product-card-section" && entry.productId === productId &&
      GOAT_PRODUCT_COUNTED_SECTIONS_V553.indexOf(entry.section) > order);
    if (insert < 0) {
      let before = -1;
      for (let index = 0; index < all.length; index++) {
        const entry = all[index];
        if (entry.gateId === "gate-1" && entry.kind === "product-card-section" &&
            entry.productId === productId) before = index;
      }
      insert = before >= 0 ? before + 1 : all.findIndex((entry) =>
        (entry.gateId === "gate-1" && entry.id === "unit-economics") ||
        guruGatePosition(entry.gateId) > guruGatePosition("gate-1"));
    }
    all.splice(insert < 0 ? all.length : insert, 0, item);
  }
  nowGuideDisplayedAllBlocks = all;
  nowGuideDisplayedPath = nowGuideScopeModel(all).path;
  nowGuideRegistryCache = { version: nowGuideDataVersion(), items: all };
  if (nowGuideProductDecisionRenderQueuedV554) return;
  nowGuideProductDecisionRenderQueuedV554 = true;
  const workspace = state;
  const projectId = activeProjectId;
  requestAnimationFrame(() => setTimeout(() => {
    nowGuideProductDecisionRenderQueuedV554 = false;
    if (state !== workspace || activeProjectId !== projectId) return;
    const nav = document.getElementById("gateNav");
    const scrollTop = nav?.scrollTop || 0;
    nowGuideRender(nowGuideDisplayedPath, nowGuideDisplayedAllBlocks,
      { onlyGateId: "gate-1", reuseMissingDetails: true });
    if (nav) nav.scrollTop = scrollTop;
  }, 0));
}
const nowGuidePreviousRenderGate1 = renderGate1Accordion;
renderGate1Accordion = function (...args) {
  let result;
  if (nowGuideGate1NavigationPending) {
    // Some legacy rendering migrations use structuredClone. A plain private
    // workspace supports them while keeping the live project unchanged.
    const html = nowGuideWithReadPass(() => guruExportWithoutPersistenceV223(() => nowGuideGate12WithView((workspace) => {
      const gate = workspace.gates.find((gate) => gate.id === "gate-1");
      const ids = new Set((args[1] || gate.cards).map((card) => card.id));
      nowGuidePreviousRenderGate1.call(this, gate, gate.cards.filter((card) => ids.has(card.id)));
      return els.contentArea.innerHTML;
    }, nowGuidePrivateView(state))));
    if (html) {
      // Rebind controls against the live workspace after rendering the
      // private view; no event handler retains a scratch model.
      els.contentArea.innerHTML = html;
      els.contentArea.querySelectorAll("*").forEach((node) => {
        for (const attribute of [...node.attributes])
          if (/^data-.*-bound(?:-|$)/.test(attribute.name)) node.removeAttribute(attribute.name);
      });
      bindGate1Accordion(); bindDemandRouteEvents(); bindPainOfferRouteEvents();
      bindUnitEconomicsRouteEvents(); bindCardInputs();
    }
  } else {
    nowGuideGate1PassiveCalculators = false;
    result = nowGuidePreviousRenderGate1.apply(this, args);
  }
  nowGuideBindCalculatorEdits();
  nowGuideGate1Refresh();
  return result;
};

document.addEventListener("input", nowGuideScheduleMissingRefresh);
document.addEventListener("change", nowGuideScheduleMissingRefresh);

document.getElementById("gateNav")?.addEventListener("click", (event) => {
  if (event.target.closest("[data-now-g4-visualization]")) {
    g4CompanyPromotionOpenVisualization();
    return;
  }
  const disclosure = event.target.closest("[data-now-disclosure]");
  if (disclosure) {
    nowGuideSetGateExpanded(disclosure, disclosure.getAttribute("aria-expanded") !== "true");
    return;
  }
  const child = event.target.closest("[data-now-step]");
  if (child) {
    const path = nowGuideDisplayedPath;
    const item = path.find(item => item.key === child.dataset.nowStep);
    nowGuideSelect(item, path);
    return;
  }
});

if (state?.gates) {
  guruGateReadinessCache = new Map();
  renderGateNav({ recalculate: false });
}

let nowGuideScopeRefreshTimer = 0;
let nowGuideImplementationRefreshTicket = 0;
function nowGuideScheduleScopeRefresh(event) {
  if (!event.target?.closest?.("#contentArea")) return;
  if (event.target.closest("[data-mega-platform-picker], [data-company-competitor-form], " + GURU_PASSPORT_DRAFT_SELECTOR)) return;
  const calendarPicker = event.target.matches('[data-g6-calendar-view][name="productId"]');
  const calendarScope = event.target.matches('[data-g6-calendar-view][name="scope"]') && ["company", "product"].includes(event.target.value);
  if (calendarPicker) {
    const product = (state.project.catalogItemsV189 || []).find(row => row.id === event.target.value);
    const ui = (state.project.gate0ScopeUiV194 ||= {});
    ui.selectedProductId = product?.id || "";
    ui.selectedCategoryId = product ? megaPlatformProductCategoryIds(product, state)[0] || "__uncategorized__" : "";
    guruV194PersistProductSelectionV1(state);
  }
  if (calendarScope) {
    ((state.ui ||= {}).nowGuideV1 ||= {}).scope = event.target.value;
    guruScheduleUiPreferenceSave();
  }
  const productPicker = calendarPicker || event.target.matches("[data-gate0-scope-product-select], [data-gate0-scope-category-select], [data-g3ro-product], [data-g4-product-pick-select], [data-g5-product-pick-select], [data-g6-product-pick-select], [data-g8-product-pick-select]");
  const implementationPicker = nowGuideIsImplementationPicker(event.target);
  if (implementationPicker && event.type !== "change") return;
  if (productPicker) {
    ((state.ui ||= {}).nowGuideV1 ||= {}).scope = "product";
    guruScheduleUiPreferenceSave();
  }
  // Existing Gate 0–3 refreshers cover edited source blocks. Later Gates
  // need the same existing render path after their native writes settle.
  if (!productPicker && !calendarScope && !["gate-5", "gate-8", "gate-6", "gate-7"].includes(activeGateId) &&
      !(activeGateId === "gate-0" && !["gate-0", "gate-3"].includes(nowGuideCurrent(nowGuideDisplayedPath)?.gateId))) return;
  const workspace = state, projectId = activeProjectId;
  const ticket = implementationPicker ? ++nowGuideImplementationRefreshTicket : 0;
  clearTimeout(nowGuideScopeRefreshTimer);
  const refresh = () => {
    if (state !== workspace || activeProjectId !== projectId ||
        (ticket && ticket !== nowGuideImplementationRefreshTicket)) return;
    if (implementationPicker && guruUserEditDispatchActive) {
      // The regular edit guard can decline navigation updates during input.
      // Keep the pending selection rather than silently dropping its menu.
      setTimeout(refresh, 0);
      return;
    }
    if (calendarScope && nowGuideArea().scope === "product") {
      const calendar = els.contentArea.querySelector("[data-g6-unified]")?.g6Calendar;
      if (calendar?.workspace === workspace) {
        const product = (state.project.catalogItemsV189 || []).find(row => row.id === calendar.view.productId);
        const ui = (state.project.gate0ScopeUiV194 ||= {});
        ui.selectedProductId = product?.id || "";
        ui.selectedCategoryId = product ? megaPlatformProductCategoryIds(product, state)[0] || "__uncategorized__" : "";
        guruV194PersistProductSelectionV1(state);
      }
    }
    nowGuideMarkWorkspaceChanged({ selectionOnly: productPicker || calendarScope });
    if (implementationPicker) {
      // A prior edit may not have reached the background readiness pass yet.
      // Keep the canonical full refresh while any such update is pending.
      if (_saveTimer || guruDerivedRefreshRequired || guruPassportPendingGateRefresh.get(workspace)?.size) {
        renderGateNav();
        return;
      }
      // Selection alone did not edit any cards. Use one read-only registry for
      // both the Navigator and freshly computed product-dependent badges.
      nowGuideWithReadPass(() => {
        nowGuideBuildAllBlocks();
        guruGateReadinessCache = new Map();
        renderGateNav({ recalculate: false });
      });
    } else nowGuideRender();
  };
  if (implementationPicker) {
    // The Gate 3 body already uses the new product. Publish the exact menu
    // and Guide after its first paint, even if the user has left this Gate.
    requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(refresh, 0)));
  } else nowGuideScopeRefreshTimer = setTimeout(refresh, productPicker || calendarScope ? 0 : 240);
}
window.addEventListener("input", nowGuideScheduleScopeRefresh, true);
window.addEventListener("change", nowGuideScheduleScopeRefresh, true);

// Calendar actions commit asynchronously and do not emit input/change.
// Publish readiness only after the existing guarded write confirms success.
const nowGuidePreviousCalendarCommit = g6CalendarCommit;
g6CalendarCommit = async function (...args) {
  const workspace = state, projectId = activeProjectId;
  const confirmed = await nowGuidePreviousCalendarCommit.apply(this, args);
  if (confirmed === true && state === workspace && activeProjectId === projectId) {
    nowGuideMarkWorkspaceChanged();
    nowGuideRender();
  }
  return confirmed;
};

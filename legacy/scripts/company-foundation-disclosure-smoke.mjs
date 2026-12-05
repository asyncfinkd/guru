import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";

const productRun = process.env.GURU_PRODUCT_FOUNDATION_BROWSER === "1";
const browserRun = productRun || process.env.GURU_COMPANY_FOUNDATION_BROWSER === "1";
const source = await readFile(new URL("../app.js", import.meta.url), "utf8");
const selector = "[data-guru-strategic-foundation-company]";
const details = selector + " > .guru-strategic-foundation-details";
const steps = ["brand-purpose", "goals", "segments", "positioning", "usp", "offers", "keywords"];

const start = source.indexOf("function guruStrategicFoundationCompanyHtmlV310(");
const end = source.indexOf("function guruStrategicFoundationCompanyRefreshV310(", start);
const shared = source.slice(source.indexOf("function guruStrategicFoundationPreviewHtml("),
  source.indexOf("function guruStrategicFoundationContextCompanyV310("));
const company = {
  projectId: "test",
  status: "ready",
  goalRows: [{ value: "Дополнительная цель" }, { primary: true, value: "Основная цель" }],
  segmentRows: [{ value: "Дополнительный сегмент" }, { primary: true, value: "Основной сегмент" }],
  fields: {
    brandPurpose: {}, targetAudience: {}, companyOffer: {}, positioning: { value: "<стратегия>" },
    usp: { value: "Проверочное УТП" },
  },
  keywordFoundation: { entries: [{ value: "подтверждённое слово" }], count: 1 },
  offerRows: [],
};
const escape = value => String(value ?? "").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
const html = runInNewContext(shared + source.slice(start, end) + "\nguruStrategicFoundationCompanyHtmlV310({})", {
  G8_PROJECT_GOAL_CARD_ID: "goal",
  activeGateId: "gate-0",
  STATUS_LABELS: { ready: "Готово" },
  escapeHtml: escape, escapeAttr: escape,
  guruStrategicFoundationContextCompanyV310: () => company,
  guruStrategicRowV286: (_, row) => escape(row.value),
  guruStrategicStepV529: (_, key, label, body) => '<section data-step="' + key + '">' + body + "</section>",
  guruStrategicSourceButtonV286: () => "<button>Источник</button>",
  guruStrategicCountLabelV286: String,
});
const preview = html.match(/<dl[^>]*>([\s\S]*?)<\/dl>/)[1];
assert.match(preview, /Основная цель[\s\S]*Основной сегмент[\s\S]*&lt;стратегия&gt;/);
assert.doesNotMatch(preview, /Дополнительн|подтверждённое слово/);
assert.match(html, /<details class="guru-strategic-foundation-details" data-ui-keeper-key="company-strategic-foundation" data-strategic-foundation-gate="gate-0">\s*<summary>/);
assert.deepEqual([...html.matchAll(/data-step="([^"]+)"/g)].map(match => match[1]), steps);
assert.match(html, /data-step="usp">[^]*?Проверочное УТП[\s\S]*?data-step="offers"/);
console.log("PASS company foundation: compact escaped summary and a separate USP before offers");
const productHtml = runInNewContext(shared + "\nguruStrategicFoundationHtmlV237({id:'product-a'})", {
  activeGateId: "gate-2", escapeHtml: escape, escapeAttr: escape,
  guruStrategicFoundationModelV286: () => ({
    primaryId: "a", descriptors: [{ id: "a", text: "Основная задача" }, { id: "b", text: "Другая задача" }],
    fields: { name: { value: "<Товар>" }, segment: { value: "Аудитория" }, offer: { value: "" }, usp: { value: "УТП" } },
  }),
  guruStrategicFoundationFlowHtmlV529: () => "<p>Полные данные</p>",
});
assert.match(productHtml, /&lt;Товар&gt;[\s\S]*Основная задача[\s\S]*Аудитория[\s\S]*УТП/);
assert.doesNotMatch(productHtml, /Другая задача/);
assert.match(productHtml, /data-ui-keeper-key="product-strategic-foundation:product-a" data-strategic-foundation-gate="gate-2"/);
assert(productHtml.indexOf("Полные данные") > productHtml.indexOf("</summary>"));
console.log("PASS product foundation: primary values, escaped name, per-product key and retained full data");

class Cdp {
  constructor(url) {
    this.socket = new WebSocket(url);
    this.id = 0;
    this.pending = new Map();
    this.ready = new Promise((resolve, reject) => {
      this.socket.addEventListener("open", resolve, { once: true });
      this.socket.addEventListener("error", reject, { once: true });
    });
    this.socket.addEventListener("message", event => {
      const message = JSON.parse(event.data);
      const task = this.pending.get(message.id);
      if (!task) return;
      this.pending.delete(message.id);
      clearTimeout(task.timer);
      if (message.error) task.reject(new Error(message.error.message));
      else task.resolve(message.result);
    });
  }
  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      const id = ++this.id;
      const timer = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error("CDP timed out: " + method));
      }, 15000);
      this.pending.set(id, { resolve, reject, timer });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }
  close() { this.socket.close(); }
}

if (browserRun) {
  const appUrl = process.env.GURU_APP_URL || "http://localhost:3000/";
  const debugUrl = "http://127.0.0.1:" + process.env.GURU_CHROME_DEBUG_PORT;
  const browser = new Cdp((await (await fetch(debugUrl + "/json/version")).json()).webSocketDebuggerUrl);
  const { browserContextId } = await browser.call("Target.createBrowserContext");
  let page;
  const evaluate = async expression => {
    const response = await page.call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (response.exceptionDetails) throw new Error(response.exceptionDetails.exception?.description || response.exceptionDetails.text);
    return response.result.value;
  };
  const find = query => "document.querySelector(" + JSON.stringify(query) + ")";
  const waitFor = async expression => {
    for (let i = 0; i < 140; i += 1) {
      if (await evaluate("Boolean(" + expression + ")")) return;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    throw new Error("Timed out: " + expression);
  };
  const resize = width => page.call("Emulation.setDeviceMetricsOverride", {
    width, height: 950, deviceScaleFactor: 1, mobile: false,
  });
  const visit = async gate => {
    await evaluate("guruNavigateToGate(" + JSON.stringify(gate) + "); true");
    await waitFor("guruRenderedGateId === " + JSON.stringify(gate));
  };
  const openTab = async () => {
    const { targetId } = await browser.call("Target.createTarget", { url: "about:blank", browserContextId });
    const tabs = await (await fetch(debugUrl + "/json")).json();
    page = new Cdp(tabs.find(tab => tab.id === targetId).webSocketDebuggerUrl);
    await page.call("Page.enable");
    await page.call("Runtime.enable");
    await page.call("Page.bringToFront");
    await page.call("Emulation.setFocusEmulationEnabled", { enabled: true });
    await resize(1280);
    await page.call("Page.addScriptToEvaluateOnNewDocument", { source: [
      "window.auditErrors = [];",
      "addEventListener('error', event => auditErrors.push(event.message));",
      "addEventListener('unhandledrejection', event => auditErrors.push(String(event.reason)));",
      "const originalFetch = fetch.bind(window);",
      "window.fetch = (input, init) => {",
      "  const url = new URL(input?.url || input, location.href);",
      "  if (url.origin !== location.origin || url.pathname.startsWith('/api/') || url.pathname === '/__guru-gpt-fill')",
      "    throw Error('External call in synthetic test');",
      "  return originalFetch(input, init);",
      "};",
    ].join("\n") });
    await page.call("Page.navigate", { url: appUrl });
    await waitFor("document.readyState === 'complete' && typeof guruStrategicFoundationCompanyHtmlV310 === 'function'");
    await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
  };
  const verifyProduct = async () => {
    const run = (fn, ...args) => evaluate("(" + fn.toString() + ")(..." + JSON.stringify(args) + ")");
    const order = await run(() => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      const meta = { id: "product-foundation-synthetic", name: "Компактная стратегическая основа", lifecycleStatus: "active" };
      projects = [meta]; activeProjectId = meta.id; state = createFreshWorkspace(meta);
      const category = guruV189CreateCategory("Проверочная категория", state);
      const secondCategory = guruV189CreateCategory("Вторая категория", state);
      state.project.catalogItemsV189 = [
        { id: "product-a", name: "Авторский набор", categoryId: category.id, continuum: "pure_product" },
        { id: "service-b", name: "Услуга по упаковке", categoryId: category.id, continuum: "pure_service" },
      ];
      for (const id of ["product-a", "service-b"]) {
        megaPlatformSetProductCategoryIds(id, id === "product-a" ? [category.id, secondCategory.id] : [category.id], state);
        megaPlatformSetUrl("products", id, "https://example.test/" + id, state);
      }
      state.project.gate0ScopeUiV194 = { selectedCategoryId: category.id, selectedProductId: "product-a" };
      const record = (id, field, value, productId = "product-a", extra = {}) => ({
        id, project_id: meta.id, scope: "product", category_id: "", product_id: productId, field, value, ...extra,
      });
      state.project.gate0ScopedValuesV194 = [
        record("jtbd-a", "jtbd", "Подарить набор близкому человеку"),
        record("segment-a", "segments", "Покупатели авторских подарков"),
        record("position-a", "positioning", "Авторские подарки ручной работы"),
        record("offer-a", "offers", "Набор с индивидуальной упаковкой", "product-a", { offer: { ctaV2: { primary: "Заказать набор" } } }),
        record("segment-b", "segments", "Организаторы мероприятий", "service-b"),
        record("usp-b", "usp", "Упаковка по эскизу клиента", "service-b"),
      ];
      prepareSystemCards(state);
      saveProjects();
      els.launcher.hidden = true; els.appShell.hidden = false;
      activeView = "gate"; activeGateId = "gate-0"; nowGuideMarkWorkspaceChanged(); renderGate();
      return GURU_GATE_ORDER.map(gate => gate.id);
    });
    const panel = "[data-guru-strategic-foundation]";
    const details = find(panel + " > .guru-strategic-foundation-details");
    const preview = find(panel + " > .guru-strategic-foundation-preview");
    const summary = find(panel + " > details > summary");
    const flow = find(panel + " [data-guru-strategic-product-flow]");
    const visible = ".checkVisibility({contentVisibilityAuto:true})";
    const found = [];
    const heights = [];
    const data = () => guruV194Records(state).filter(row => ["product-a", "service-b"].includes(row.product_id))
      .map(({ id, field, value, product_id }) => ({ id, field, value, product_id }));
    const originalData = await run(data);
    for (const gate of order) {
      await visit(gate);
      const count = await run(panel => document.querySelectorAll(panel).length, panel);
      if (!count) continue;
      found.push(gate);
      assert.equal(count, 1, gate + " renders one product foundation");
      assert(await evaluate("!" + details + ".open && !" + flow + visible), gate + " starts compact");
      assert(await evaluate(preview + ".textContent.includes('Покупатели авторских подарков') && " +
        preview + ".textContent.includes('Подарить набор близкому человеку') && " +
        preview + ".textContent.includes('Набор с индивидуальной упаковкой')"), gate + " shows primary values");
      const closed = await evaluate(find(panel) + ".offsetHeight");
      if (gate === "gate-0") {
        assert(await evaluate(summary + ".focus(); document.activeElement === " + summary));
        await page.call("Input.dispatchKeyEvent", { type: "keyDown", key: " ", code: "Space", text: " ", windowsVirtualKeyCode: 32 });
        await page.call("Input.dispatchKeyEvent", { type: "keyUp", key: " ", code: "Space", windowsVirtualKeyCode: 32 });
      } else {
        await evaluate(summary + ".click(); true");
      }
      await waitFor(details + ".open && " + flow + visible);
      const open = await evaluate(find(panel) + ".offsetHeight");
      assert(open > closed * 2);
      heights.push(closed + "/" + open);
      assert.deepEqual(await run(panel => [...document.querySelectorAll(panel + " [data-guru-strategic-step]")]
        .map(node => node.dataset.guruStrategicStep), panel),
      ["jtbd", "segment", "intent", "usp", "offer", "name", "description", "landing", "positioning"]);
    }
    assert.deepEqual(found, ["gate-0", "gate-1", "gate-4"]);
    await visit("gate-4");
    const jtbd = find(panel + " [data-guru-strategic-jtbd-v286]");
    assert(await evaluate(details + ".open"));
    await evaluate(jtbd + ".open = true; " + summary + ".focus(); guruStrategicFoundationRefreshV245('product-a'); true");
    assert(await evaluate(details + ".open && " + jtbd + ".open && document.activeElement === " + summary),
      "pending nested toggle and keyboard focus survive refresh");
    await visit("gate-1");
    await waitFor(jtbd + ".open");
    await evaluate(jtbd + ".open = false; guruNavigateToGate('gate-4'); true");
    await waitFor("guruRenderedGateId === 'gate-4'");
    assert(await evaluate("els.contentArea.dataset.guruViewCache === 'hit' && !" + jtbd + ".open"),
      "cached Gate follows the latest JTBD choice from another Gate");
    await evaluate("guruStrategicFoundationRefreshV245('product-a'); true");
    assert(await evaluate("!" + jtbd + ".open"), "refresh cannot revive stale JTBD bits");
    await resize(420);
    assert(await evaluate(find(panel) + ".scrollWidth <= " + find(panel) + ".clientWidth + 1"));
    await resize(1280);
    const sourceLink = find(panel + ' [data-guru-strategic-step="positioning"] [data-g4-jump-target]');
    await evaluate(sourceLink + ".click(); true");
    await waitFor("guruRenderedGateId === 'gate-0' && document.activeElement?.dataset.gate0ScopeRecord === 'position-a'");
    assert(await run(() => {
      const category = document.querySelector('[data-gate0-scope-category-select="product_segment_client_task"]');
      const firstCategory = category.value;
      const jtbdSelector = '[data-guru-strategic-foundation] [data-guru-strategic-jtbd-v286]';
      document.querySelector(jtbdSelector).open = true;
      category.value = [...category.options].find(option => option.textContent.includes("Вторая категория")).value;
      category.dispatchEvent(new Event("change", { bubbles: true }));
      const retained = document.querySelector('[data-guru-strategic-foundation]').dataset.productId === "product-a"
        && document.querySelector(jtbdSelector).open;
      category.value = firstCategory;
      category.dispatchEvent(new Event("change", { bubbles: true }));
      return retained;
    }), "category switching retains a pending disclosure for the same product");
    const select = async id => {
      await run(id => {
        const select = document.querySelector('[data-gate0-scope-product-select="product_segment_client_task"]');
        select.value = id;
        select.dispatchEvent(new Event("change", { bubbles: true }));
        return true;
      }, id);
      await waitFor(find(panel) + "?.dataset.productId === " + JSON.stringify(id));
    };
    assert(await evaluate(details + ".open"));
    await select("service-b");
    assert(await evaluate("!" + details + ".open && " + preview + ".textContent.includes('Упаковка по эскизу клиента')"));
    await select("product-a");
    await waitFor(details + ".open");
    await select("service-b");
    assert(await evaluate("!" + details + ".open"), "product disclosure has a separate preference");
    await evaluate(summary + ".click(); true");
    await waitFor(details + ".open");
    await select("product-a");
    assert(await evaluate(details + ".open"));
    assert.deepEqual(await run(data), originalData);
    // Let the actual preference autosave settle. Explicitly enqueueing
    // another write can race with the debounce and report a superseded save.
    await waitFor("!guruUiPreferencePending && !guruUiPreferenceInFlight.size && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size");
    assert.deepEqual(await evaluate("auditErrors"), []);
    page.close();
    await openTab();
    await run(async () => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      await openProject("product-foundation-synthetic");
      return true;
    });
    await visit("gate-0");
    assert(await evaluate(details + ".open"));
    await select("service-b");
    await waitFor(details + ".open");
    await visit("gate-1");
    assert(await evaluate("!" + details + ".open"), "a product's disclosure is separate in each Gate");
    assert.deepEqual(await run(data), originalData);
    assert.deepEqual(await evaluate("auditErrors"), []);
    console.log("PASS product foundation: three Gates, keyboard, narrow layout, nested disclosure, source focus, product and service switching, durable reopen");
    console.log("Foundation height at 1280 px (collapsed/expanded, CSS px): " + heights.join(", "));
    if (new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("window.GURU_BUILD_INFO.version"));
  };
  const verifyCompany = async () => {
    const order = await evaluate([
      "(() => {",
      "  rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();",
      "  const meta = { id: 'company-foundation-disclosure-synthetic', name: 'Синтетическая компания', lifecycleStatus: 'active' };",
      "  projects = [meta]; activeProjectId = meta.id; state = createFreshWorkspace(meta);",
      "  const record = (id, field, value, extra = {}) => ({ id, project_id: meta.id, scope: 'project', field, value, ...extra });",
      "  state.project.gate0ScopedValuesV194 = [",
      "    record('purpose', 'brand_purpose', 'Выбирать подарки проще'),",
      "    record('segment-main', 'segments', 'Покупатели авторских подарков', { is_primary: true, segment_name: 'Частные покупатели' }),",
      "    record('position', 'positioning', 'Мастерская авторских подарков '.repeat(8).trim()),",
      "    record('offer', 'company_offer', 'Подарки для близких', { segment_id: 'segment-main', offer: { ctaV2: { primary: 'Заказать' } } }),",
      "  ];",
      "  state.project.companyGoalsV360 = [{ id: 'goal-main', is_primary: true, goalDescription: 'Получить 20 заказов', goalMetric: 'sales' }];",
      "  guruCompanyKeywordFoundationRecordV351(state, true).keywords = [{ id: 'kw1', value: 'подарки на заказ', status: 'confirmed' }];",
      "  prepareSystemCards(state);",
      "  els.launcher.hidden = true; els.appShell.hidden = false;",
      "  activeView = 'gate'; activeGateId = 'gate-0'; nowGuideMarkWorkspaceChanged(); renderGate();",
      "  saveProjects();",
      "  return GURU_GATE_ORDER.map(gate => gate.id);",
      "})()",
    ].join("\n"));
    const shown = [];
    const heights = [];
    const summary = find(details + " > summary");
    const flow = find(details + " > .guru-strategic-flow-v286");
    const visible = "?.checkVisibility({contentVisibilityAuto:true})";
    for (const gate of order) {
      await visit(gate);
      const count = await evaluate("document.querySelectorAll(" + JSON.stringify(selector) + ").length");
      if (!count) continue;
      shown.push(gate);
      assert.equal(count, 1);
      assert(await evaluate("!" + find(details) + ".open && !" + flow + visible), gate + " is collapsed by default");
      assert(await evaluate(find(selector + " .guru-strategic-foundation-preview").concat(".textContent.includes('Получить 20 заказов')")), gate + " exposes the primary goal");
      assert(await evaluate(find(details + " .guru-strategic-foundation-show") + visible), gate + " shows the disclosure label");
      const closedHeight = await evaluate(find(selector) + ".offsetHeight");
      if (gate === "gate-0") {
        assert(await evaluate(summary + ".focus(); document.activeElement === " + summary), "the native summary can receive keyboard focus");
        await page.call("Input.dispatchKeyEvent", { type: "keyDown", key: " ", code: "Space", text: " ", windowsVirtualKeyCode: 32 });
        await page.call("Input.dispatchKeyEvent", { type: "keyUp", key: " ", code: "Space", windowsVirtualKeyCode: 32 });
      } else {
        await evaluate(summary + ".click(); true");
      }
      assert(await evaluate(find(details) + ".open"), gate + " toggles the native disclosure");
      await waitFor(find(details) + ".open && " + flow + visible);
      const openHeight = await evaluate(find(selector) + ".offsetHeight");
      assert(openHeight > closedHeight * 2, gate + " substantially reduces the initial height");
      heights.push(closedHeight + "/" + openHeight);
      assert(await evaluate(find(details + " .guru-strategic-foundation-hide") + visible), gate + " has an explicit collapse label");
      assert.deepEqual(await evaluate("[..." + flow + ".querySelectorAll('[data-guru-strategic-step]')].map(node => node.dataset.guruStrategicStep)"), steps);
      assert(await evaluate(flow + ".textContent.includes('подарки на заказ') && " + flow + ".textContent.includes('Подарки для близких')"));
    }
    assert.deepEqual(shown, ["gate-0", "gate-1", "gate-4"], "all screens containing the shared company block");
    await visit("gate-4");
    assert(await evaluate(find(details) + ".open"), "restore disclosure after returning to a Gate");
    await resize(420);
    const panel = find(selector);
    assert(await evaluate(panel + ".scrollWidth <= " + panel + ".clientWidth + 1"), "no horizontal overflow in expanded narrow view");
    await evaluate(summary + ".click(); true");
    assert(await evaluate("!" + find(details) + ".open && !" + flow + visible + " && " +
      panel + ".scrollWidth <= " + panel + ".clientWidth + 1"), "collapse restores narrow preview");
    await resize(1280);
    await evaluate(summary + ".focus(); " + summary + ".click(); guruStrategicFoundationCompanyRefreshV310(); true");
    assert(await evaluate(find(details) + ".open && document.activeElement === " + summary), "a pending toggle and keyboard focus survive refresh");
    const sourceButton = find(details + ' [data-guru-strategic-step="positioning"] [data-g4-jump-target]');
    await evaluate(sourceButton + ".click(); true");
    await waitFor("guruRenderedGateId === 'gate-0' && document.activeElement?.matches('[data-gate0-company-positioning-field=unified]')");
    const positioning = find("[data-gate0-company-positioning-field=unified]");
    await evaluate(positioning + ".select(); true");
    await page.call("Input.insertText", { text: "Новое позиционирование из Gate 0" });
    await evaluate("document.activeElement.blur(); true");
    await visit("gate-1");
    await waitFor(find(selector + " .guru-strategic-foundation-preview") + ".textContent.includes('Новое позиционирование из Gate 0')");
    assert(await evaluate(find(details) + ".open"), "source edit and cache invalidation preserve the target Gate disclosure");
    await visit("gate-0");
    const offerButton = find(details + ' [data-guru-strategic-step="offers"] [data-g4-jump-target]');
    const offerField = "[data-gate0-company-offer-id=offer][data-gate0-company-offer-field=offer]";
    await evaluate(offerButton + ".click(); true");
    await waitFor("document.activeElement?.matches(" + JSON.stringify(offerField) + ")");
    await evaluate("document.activeElement.select(); true");
    await page.call("Input.insertText", { text: "Новый оффер для близких" });
    // The source jump scrolls smoothly to the distant offer field. Scroll
    // back to the top using the actual scroll containers, leaving it focused.
    const clickPoint = await evaluate("(async () => { const button = window.firstSummary = " + summary +
      "; for (let node = button.parentElement; node; node = node.parentElement) node.scrollTo({top:0,behavior:'instant'});" +
      "window.scrollTo({top:0,behavior:'instant'}); await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));" +
      "const rect = button.getBoundingClientRect(); return {x:rect.x+rect.width/2,y:rect.y+rect.height/2}; })()");
    await page.call("Input.dispatchMouseEvent", { type: "mouseMoved", ...clickPoint });
    const target = await evaluate("(() => { const point = " + JSON.stringify(clickPoint) +
      "; const hit = document.elementFromPoint(point.x,point.y); return { target:hit?.closest('summary') === firstSummary, offerFocused:document.activeElement.matches(" +
      JSON.stringify(offerField) + ") }; })()");
    assert.deepEqual(target, { target: true, offerFocused: true }, "the pointer is aimed at the summary while the offer still has focus");
    await page.call("Input.dispatchMouseEvent", { type: "mousePressed", button: "left", clickCount: 1, ...clickPoint });
    await page.call("Input.dispatchMouseEvent", { type: "mouseReleased", button: "left", clickCount: 1, ...clickPoint });
    const afterClick = await evaluate("({sameSummary:firstSummary === " + summary + ",open:" + find(details) +
      ".open,offer:guruCompanyOffersV360(state).find(row => row.id === 'offer').value})");
    assert.deepEqual(afterClick, { sameSummary: true, open: false, offer: "Новый оффер для близких" },
      "one native click collapses even when it also commits the offer");
    const offerHistory = find(details + " .gate0-company-foundation-offer-v360 > .company-offer-history");
    await evaluate(summary + ".click(); " + offerHistory + ".querySelector('summary').click(); true");
    assert(await evaluate(offerHistory + ".open && " + offerHistory + ".textContent.includes('Новый оффер для близких')"));
    const outgoingKeys = await evaluate("(() => { const disclosure = " + find(details) + "; const before = " + offerHistory +
      ".dataset.guruDisclosureKeyV512; guruNavigateToGate('gate-1'); guruStrategicFoundationCompanyRefreshV310(); const history = " +
      offerHistory + "; disclosure.open = false; return { before, after: history.dataset.guruDisclosureKeyV512, open: history.open }; })()");
    assert(outgoingKeys.before.startsWith("gate-0|"));
    assert.equal(outgoingKeys.after, outgoingKeys.before, "outgoing nested disclosure key stays tied to its Gate");
    assert(outgoingKeys.open, "offer history remains expanded during refresh");
    await waitFor("guruRenderedGateId === 'gate-1'");
    assert(await evaluate(find(details) + ".open"), "closing the outgoing Gate 0 cannot close Gate 1");
    const stored = await evaluate([
      "(async () => {",
      "  saveProjects();",
      "  if (!await guruQueueWorkspaceSave({durable:true})) throw Error('Synthetic save failed');",
      "  return { strategy: guruV194Records(state).filter(r => ['purpose','segment-main','position','offer'].includes(r.id)), goals: state.project.companyGoalsV360, status: guruCompanyStrategyStatusV360(state) };",
      "})()",
    ].join("\n"));
    assert.equal(stored.strategy.length, 4);
    assert.deepEqual(await evaluate("auditErrors"), []);
    page.close();
    await openTab();
    await evaluate("(async () => { rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); await openProject('company-foundation-disclosure-synthetic'); return true; })()");
    await visit("gate-1");
    assert(await evaluate(find(details) + ".open"), "disclosure preference survived durable save and reopen");
    assert.deepEqual(await evaluate("({ strategy: guruV194Records(state).filter(r => ['purpose','segment-main','position','offer'].includes(r.id)), goals: state.project.companyGoalsV360, status: guruCompanyStrategyStatusV360(state) })"), stored);
    assert.deepEqual(await evaluate("auditErrors"), []);
    console.log("PASS company foundation: all three Gates, native keyboard disclosure, narrow layout, direct source edit, focus and durable reopen");
    console.log("Foundation height at 1280 px (collapsed/expanded, CSS px): " + heights.join(", "));
    if (new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("window.GURU_BUILD_INFO.version"));
  };
  try {
    await openTab();
    await (productRun ? verifyProduct() : verifyCompany());
  } finally {
    page?.close();
    await browser.call("Target.disposeBrowserContext", { browserContextId });
    browser.close();
  }
}

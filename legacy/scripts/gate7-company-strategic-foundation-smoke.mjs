import assert from "node:assert/strict";

const browserRun = process.env.GURU_REPORT_JOURNAL_BROWSER === "1";
const browserPort = process.env.GURU_CHROME_DEBUG_PORT || "39771";
const appUrl = process.env.GURU_APP_URL || `http://localhost:${process.env.GURU_DEV_PORT || "36771"}/`;
const fixtureId = "report-journal-synthetic";
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

class Cdp {
  constructor(url) {
    this.socket = new WebSocket(url);
    this.sequence = 0;
    this.pending = new Map();
    this.ready = new Promise((resolve, reject) => {
      this.socket.addEventListener("open", resolve, { once: true });
      this.socket.addEventListener("error", reject, { once: true });
    });
    this.socket.addEventListener("message", (event) => {
      const message = JSON.parse(event.data);
      if (message.method === "Page.javascriptDialogOpening") {
        console.error("UNEXPECTED SYNTHETIC DIALOG", message.params.type, message.params.message);
        this.call("Page.handleJavaScriptDialog", { accept: false }).catch(() => {});
      }
      if (!message.id) return;
      const pending = this.pending.get(message.id);
      if (!pending) return;
      this.pending.delete(message.id);
      if (message.error) pending.reject(new Error(message.error.message));
      else pending.resolve(message.result);
    });
  }
  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      const id = ++this.sequence;
      const timeout = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error(`CDP timeout: ${method}`));
      }, 20000);
      this.pending.set(id, {
        resolve: (value) => { clearTimeout(timeout); resolve(value); },
        reject: (error) => { clearTimeout(timeout); reject(error); },
      });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }
  close() { this.socket.close(); }
}

let browser;
let page;
let browserContextId;
let targetId;
const evaluate = async (expression) => {
  const response = await page.call("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true })
    .catch((error) => { throw new Error(error.message + " during " + expression.slice(0, 130)); });
  if (response.exceptionDetails) throw new Error(response.exceptionDetails.exception?.description || response.exceptionDetails.text);
  return response.result.value;
};
const waitFor = async (expression, timeout = 15000) => {
  const started = Date.now();
  while (Date.now() - started < timeout) {
    if (await evaluate(`Boolean(${expression})`)) return;
    await wait(100);
  }
  throw new Error(`Timeout: ${expression}; diagnostics ` + JSON.stringify(await evaluate(`({gate:typeof activeGateId==='undefined'?'':activeGateId,view:typeof activeView==='undefined'?'':activeView,errors:window.smokeErrors,body:document.body.innerText.slice(-900)})`)));
};

async function press(key) {
  const code = key === " " ? "Space" : key;
  const windowsVirtualKeyCode = key === " " ? 32 : 13;
  await page.call("Input.dispatchKeyEvent", { type: key === "Enter" ? "keyDown" : "rawKeyDown", key, code, windowsVirtualKeyCode,
    nativeVirtualKeyCode: key === "Enter" ? 36 : 49, ...(key === "Enter" ? { text: "\r" } : {}) });
  await page.call("Input.dispatchKeyEvent", { type: "keyUp", key, code, windowsVirtualKeyCode, nativeVirtualKeyCode: key === "Enter" ? 36 : 49 });
}

async function click(selector) {
  const point = await evaluate(`(async () => {
    const node = document.querySelector(${JSON.stringify(selector)});
    if (!node) throw new Error("Missing control " + ${JSON.stringify(selector)});
    for (let frame = 0; frame < 20; frame++) {
      const target = document.querySelector(${JSON.stringify(selector)});
      target.scrollIntoView({ block: "center", behavior: "instant" });
      await new Promise(resolve => requestAnimationFrame(resolve));
      const box = target.getBoundingClientRect();
      const x = box.x + box.width / 2;
      const y = box.y + box.height / 2;
      if (box.width && box.height && target.contains(document.elementFromPoint(x, y))) return { x, y };
    }
    throw new Error("Control is not clickable: " + ${JSON.stringify(selector)});
  })()`);
  for (const type of ["mousePressed", "mouseReleased"])
    await page.call("Input.dispatchMouseEvent", { type, ...point, button: "left", clickCount: 1 });
}
const company = '[data-g7-report] [data-gate-scope="company"]';
const product = '[data-g7-report] [data-gate-scope="product"]';
const section = (scope, key) => `${scope} [data-g7-report-section="${key}"]`;
const currentProject = JSON.stringify(fixtureId);
const expectText = async (selector, text) =>
  assert.match(await evaluate(`document.querySelector(${JSON.stringify(selector)}).textContent`), text);
const expectOrder = async (scope) =>
  assert.deepEqual(await evaluate(`[...document.querySelector(${JSON.stringify(scope)}).querySelectorAll("[data-g7-report-section]")].map(el=>el.dataset.g7ReportSection)`),
    ["baseline", "history", "dynamics", "comparison", "efficiency", "journal"]);

try {
  const base = `http://127.0.0.1:${browserPort}/json`;
  const version = await (await fetch(`${base}/version`)).json();
  browser = new Cdp(version.webSocketDebuggerUrl);
  await browser.ready;
  ({ browserContextId } = await browser.call("Target.createBrowserContext"));
  ({ targetId } = await browser.call("Target.createTarget", { url: "about:blank", browserContextId }));
  const targets = await (await fetch(base)).json();
  assert(targets.find((item) => item.id === targetId)?.webSocketDebuggerUrl);
  page = new Cdp(targets.find((item) => item.id === targetId).webSocketDebuggerUrl);
  await page.ready;
  await page.call("Page.enable");
  await page.call("Page.bringToFront");
  await page.call("Emulation.setFocusEmulationEnabled", { enabled:true });
  await page.call("Emulation.setDeviceMetricsOverride", { width: 620, height: 720, deviceScaleFactor: 1, mobile: false });
  await page.call("Page.addScriptToEvaluateOnNewDocument", { source: `(() => {
    window.smokeDocument = Math.random();
    window.smokeErrors = [];
    addEventListener("error", event => smokeErrors.push(event.message));
    addEventListener("unhandledrejection", event => smokeErrors.push(String(event.reason)));
    const fetchOriginal = window.fetch.bind(window);
    window.fetch = (input, init) => {
      const url = new URL(input?.url || input, location.href);
      if (/^\\/(api\\/|__guru-gpt-fill)/.test(url.pathname)) throw new Error("External request in Gate 8 smoke " + url.pathname);
      return fetchOriginal(input, init);
    };
  })()` });
  await page.call("Page.navigate", { url: appUrl });
  await waitFor('document.readyState === "complete" && typeof g7ReportMount === "function" && window.smokeErrors');
  await evaluate('Promise.resolve(window.guruLocalBundleReady).then(() => true)');
  await waitFor('!document.body.inert');
  await evaluate(`(() => {
    rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
    const id = ${currentProject};
    const date = (period, day) => "2026-0" + period + "-" + String(day).padStart(2, "0");
    const meta = { id, name: "Отчётная лаборатория", lifecycleStatus: "active", createdAt: "2025-12-12T08:00:00Z" };
    projects = [meta];
    activeProjectId = id;
    state = createFreshWorkspace(meta);
    state.project.catalogItemsV189 = Array.from({ length: ${process.env.GURU_REPORT_SOURCES_BROWSER === "1" ? 6 : 65} }, (_, index) =>
      ({ id: "p" + index, name: "Продукт " + index, continuum: "pure_product" }));
    state.project.companyGoalsV360 = [{ id: "target", is_primary: true, goalDescription: "Первоначальная цель", goalMetric: "sales", goalTargetValue: 9,
      goalBudget: "12000", goalDeadline: date(3,7), goalAllowedCost: "2000" }];
    state.gate5 = gate5BlankState();
    const axis = { tool: "yandex_search", accountId: "acc", currency: "RUB", timeZone: "Europe/Moscow", conversionDefinition: "Целевые заявки",
      conversionKind: "lead", salesDefinition: "paid_sales", confirmed: true };
    const campaign = (id, productId, cabinetId) => ({ id, product_id: productId, name: id, cabinetId, evaluation: axis });
    state.gate5.campaignRegistry = [campaign("Company", "", "100"), campaign("Product A", "p0", "200"),
      campaign("Product B", "p1", "300"), campaign("Duplicate A", "p2", "400"), campaign("Duplicate B", "p3", "400"),
      campaign("Mixed ownership", "p2", "500")];
    state.gate5.campaignRegistry.at(-1).productId = "p4";
    const add = (campaignId, period, spend, conversions, clicks, overrides = {}) => {
      const id = campaignId + "-" + period;
      const row = { id, campaignId, importId: "run-" + period, periodStart: date(period,1), periodEnd: date(period,7),
        createdAt: date(period,8) + "T10:30:00Z", reportType: "perf", source: "Отчёт " + period, spend, conversions, clicks, ...overrides, evaluation: axis };
      state.gate5.periodSnapshots.push(row);
      return row;
    };
    for (const period of [1,2,3]) {
      add("Company", period, period * 100, period, period * 20);
      add("Product A", period, period === 1 ? 0 : period * 500, period === 1 ? 0 : period * 2, period === 1 ? 0 : period * 60);
      add("Product B", period, period * 800, period * 3, period * 80);
      state.gate5.yandexDirect.imports.push({ id: "run-" + period, importedAt: date(period,8) + "T10:30:00Z", fileName: "Import " + period });
    }
    add("Product A", 3, 987654, 99, 100, { id: "same-campaign-secondary-source", reportType: "query" });
    add("Duplicate A", 4, 46, 5, 10);
    add("Duplicate B", 4, 54, 5, 10);
    add("Mixed ownership", 5, 58, 5, 12);
    state.gate5.links.push({ id: "business-a", campaignId: "Product A", periodStart: date(3,1), periodEnd: date(3,7),
      createdAt: date(3,9), actualRevenue: 6000, orders: 3, margin: 50, evaluation: axis });
    state.gate5.links.push({ id: "wrong-axis", campaignId: "Product A", periodStart: date(3,1), periodEnd: date(3,7),
      createdAt: date(3,10), actualRevenue: 9000000, orders: 333, margin: 90,
      evaluation: { ...axis, conversionDefinition: "Другая конверсия" } });
    state.gate5.goals = [{ id: "product-goal", product_id: "p0", description: "Цель продукта А", metric: "sales", targetValue: 4,
      createdAt: date(1,3), budget: 1300 }];
    state.gate8Forecast.byProduct.p0 = { history: [{ id: "forecast-a", product_id: "p0", tool: axis.tool, currency: axis.currency, timeZone: axis.timeZone,
      metricDefinition: axis.conversionDefinition, salesDefinition:"paid_sales", campaignId: "Product A", forecastPeriod: { start: date(3,1), end: date(3,7) },
      createdAt: date(2,22), metric: "sales", result: { value: 2 }, assumptions: [{ key: "budget", value: 1300 }] }] };
    state.gate8Forecast.byProduct.p1 = { history: [{ id: "forecast-b", product_id: "p1",
      forecastPeriod: { start: date(3,1), end: date(3,7) }, createdAt: date(2,23), metric: "sales", result: { value: 90 } }] };
    state.gate5.iterations.push({ id: "action-a", product_id: "p0", sourceSnapshotId: "Product A-2",
      createdAt: date(3,2) + "T12:30:00Z", analysisAt: date(3,1), changeType: "Сохранённая рекомендация" });
    state.gate7Journal = { tasks: [
      { id: "legacy", task: "Прежняя задача", status: "not_started", sectionId: "new", createdAt: date(1,3) + "T09:00:00Z" },
      { id: "native-linked", product_id: "p0", campaign_id: "Product A", task: "Действие продукта А", status: "in_progress", sectionId: "work",
        createdAt: date(2,3), forecastLink: { gate: "gate-8", product_id: "p0", campaignId: "Product A" } },
    ], ui: { openSections: { new: true, regular: true, work: true, done: true } } };
    const ui = guruV194Ui(state);
    ui.selectedCategoryId = "__uncategorized__";
    ui.selectedProductId = "p0";
    saveProjects();
    els.launcher.hidden = true; els.appShell.hidden = false;
    activeView = "gate"; activeGateId = "gate-7";
    const start = performance.now();
    renderGate();
    return performance.now() - start;
  })()`);
  await waitFor('document.querySelector("[data-g7-report]")');
  await expectOrder(company);
  await expectOrder(product);
  await expectText(section(company, "baseline"), /Исходное состояние не зафиксировано/);
  await expectText(section(product, "baseline"), /Исходное состояние не зафиксировано/);
  assert.equal(await evaluate("Boolean(state.gate7Journal.reportingV1)"), false);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(company)}).querySelector('.guru-strategic-flow-v286') === null`), true);
  const bodyWidth = await evaluate(`[innerWidth, document.documentElement.scrollWidth,
    document.querySelector(${JSON.stringify(company)}).getBoundingClientRect().width]`);
  assert(bodyWidth[2] <= bodyWidth[0]);

  const history = section(company, "history");
  await click(history + " > summary");
  await waitFor(`document.querySelector(${JSON.stringify(history)}).open`);
  await evaluate(`document.querySelector(${JSON.stringify(history + " > summary")}).focus()`);
  await press("Enter");
  await waitFor(`!document.querySelector(${JSON.stringify(history)}).open`);
  await evaluate(`document.querySelector(${JSON.stringify(history + " > summary")}).focus()`);
  await press(" ");
  await waitFor(`document.querySelector(${JSON.stringify(history)}).open`);
  await evaluate('renderGate()');
  await waitFor(`document.querySelector(${JSON.stringify(history)}).open`);
  console.log("PASS six sections per scope, no synthetic baseline, native mouse/Enter/Space and rerender");

  await evaluate(`(() => {
    const events = g7ReportView(null, g7ReportObs()).events;
    if (events.filter((row) => row.label === "Импорт фактических результатов").length !== 3) throw new Error(JSON.stringify(events));
    if (events.some((row) => row.label === "Выполнено изменение кампании")) throw new Error("Invented campaign action");
    const all = g7ReportObs();
    const company = g7ReportSeries(all, "");
    const a = g7ReportSeries(all, "p0");
    const b = g7ReportSeries(all, "p1");
    const p2 = g7ReportSeries(all, "p2");
    const march = company.find((r) => r.start === "2026-03-01");
    const marchA = a.find((r) => r.start === "2026-03-01");
    const februaryA = a.find((r) => r.start === "2026-02-01");
    const januaryA = a.find((r) => r.start === "2026-01-01");
    if (march.metrics.spend !== 4200 || march.metrics.revenue !== null || march.metrics.conversions !== null ||
        februaryA.metrics.revenue !== null || januaryA.metrics.spend !== 0 || januaryA.metrics.romi !== null) throw new Error("Bad totals " + JSON.stringify(march));
    if (marchA.metrics.spend !== 1500 || marchA.metrics.orders !== 3 || marchA.metrics.profit !== 1500 ||
        marchA.metrics.romi !== 1 || marchA.metrics.cpl !== 250 || b.find((r) => r.start==="2026-03-01").metrics.spend !== 2400 ||
        p2.some((r) => r.start === "2026-05-01") || !p2.find((r) => r.start === "2026-04-01").blocked) throw new Error("Incorrect attribution");
    const result = g7ReportView(guruV194SelectedProduct(state), all);
    const previous = result.previous.map((r) => r.start);
    if (JSON.stringify(previous) !== '["2026-01-01","2026-02-01"]') throw new Error(JSON.stringify(previous));
    const comparison = g7ReportComparisonRows(result).find((r) => r.key === "orders");
    if (comparison.predicted !== 2 || comparison.actual !== 3 || !comparison.source.includes("forecast-a")) throw new Error(JSON.stringify(comparison));
    if (g7ReportComparisonRows(result).some((r) => r.source.includes("forecast-b"))) throw new Error("Unrelated forecast");
  })()`);
  const nativeSnapshot = await evaluate(`(() => {
    const original = g8AnalysisV3;
    const data = state.gate8Forecast.byProduct.p0;
    const analysis = {
      context: { product: {id:"p0",name:"Продукт 0"}, campaignId: "Product A" }, data,
      period: {start:"2027-01-01",end:"2027-01-07"}, compact: {scenario:"base"},
      metric:"sales",selectedValue:2,selectedCalculation:{used:[]},
      observations:[{ id:"Product A-1" },{ id:"Product A-2" }],
    };
    if (Object.keys(g8SnapshotMeasurementV3({ ...analysis, observations:[{id:"unknown-source"}] })).length)
      throw new Error("Unknown measurement provenance");
    g8AnalysisV3 = () => analysis;
    try { g8StoreSnapshotV3(); } finally { g8AnalysisV3 = original; }
    return data.history.at(-1);
  })()`);
  assert.deepEqual([nativeSnapshot.tool, nativeSnapshot.currency, nativeSnapshot.timeZone, nativeSnapshot.metricDefinition,
    nativeSnapshot.conversionKind, nativeSnapshot.sourceSnapshotIds],
    ["yandex_search", "RUB", "Europe/Moscow", "Целевые заявки", "lead", ["Product A-1", "Product A-2"]]);
  await expectText(section(product, "efficiency"), /Гипотезы.*Причинная связь/s);
  assert(await evaluate(`document.querySelector(${JSON.stringify(section(product, "dynamics"))}).querySelectorAll("canvas").length >= 2`));
  console.log("PASS phases, actual zero vs missing, replay-free chronology, compatible series, prospect/actual, ROMI and attribution");

  await evaluate('window.smokeCommit = guruPersistStateFast; guruPersistStateFast = async () => false; true');
  await click(section(company, "baseline") + " [data-g7-report-checkpoint]");
  await waitFor('!g7ReportPending.has(state) && g7ReportUnconfirmed.get(state)?.has("company")');
  await expectText(section(company, "baseline"), /Сохранение точки отсчёта не подтверждено/);
  assert.equal(await evaluate('g7ReportCheckpoints("company").length'), 0);
  const retryId = await evaluate('g7ReportStore().checkpoints.company[0].id');
  await evaluate(`guruPersistStateFast = window.smokeCommit; document.querySelector(${JSON.stringify(section(company, "baseline") + " [data-g7-report-checkpoint]")}).click(); true`);
  await waitFor('g7ReportCheckpoints("company").length === 1 && !g7ReportPending.has(state)');
  assert.equal(await evaluate('g7ReportCheckpoints("company")[0].id'), retryId);
  const first = await evaluate('JSON.stringify(g7ReportStore().checkpoints.company[0])');
  await click(section(company, "baseline") + " [data-g7-report-checkpoint]");
  await expectText(section(company, "baseline"), /Предыдущая версия содержит те же данные/);
  await click(section(company, "baseline") + ' [data-g7-report-target="goal"]');
  await waitFor('activeGateId === "gate-0" && document.querySelector("[data-g8-company-goal-id]")');
  await evaluate(`(() => {
    const el = document.querySelector('[data-g8-company-goal-id="target"][data-g8-company-goal-field="goalDescription"]');
    el.focus();
    el.value = "Изменённая цель"; el.dispatchEvent(new Event("input", { bubbles: true })); el.dispatchEvent(new Event("change", { bubbles: true }));
    el.blur();
    guruNavigateToGate("gate-7");
  })()`);
  await waitFor('activeGateId === "gate-7" && document.querySelector("[data-g7-report]")');
  await expectText(section(company, "baseline"), /Изменённая цель/);
  assert.equal(await evaluate('g7ReportStore().events.filter((row) => row.before === "Первоначальная цель" && row.after === "Изменённая цель").length'), 1);
  await click(section(company, "baseline") + " [data-g7-report-checkpoint]");
  await waitFor('g7ReportStore().checkpoints.company.length === 2 && !g7ReportPending.has(state)');
  assert.equal(await evaluate('JSON.stringify(g7ReportStore().checkpoints.company[0])'), first);
  console.log("PASS real snapshot commit, immutable initial version, duplicate guard, Gate 0 goal edit and history");

  await click(company + ' [data-g7-task="native-linked"] [data-g7-toggle-result]');
  await evaluate(`(() => {
    const row = document.querySelector('[data-g7-task="native-linked"]');
    const result = row.querySelector('[data-g7-task-field="result"]');
    result.value = "Сделано: материалы обновлены";
    result.dispatchEvent(new Event("input", { bubbles: true }));
    const source = row.querySelector("[data-g7-report-task-result]");
    source.focus();
    source.value = "Product A-3";
    source.dispatchEvent(new Event("change", { bubbles: true }));
  })()`);
  await evaluate(`(() => {
    const el = document.querySelector('[data-g7-task="native-linked"] [data-g7-status-select]');
    el.focus();
    el.value = "ready"; el.dispatchEvent(new Event("change", { bubbles: true }));
  })()`);
  const completedState = await evaluate('state.gate7Journal.tasks.find((task) => task.id === "native-linked")');
  assert.equal(completedState.status, "ready");
  assert.equal(completedState.result, "Сделано: материалы обновлены");
  assert.equal(completedState.reportResultLink?.snapshotId, "Product A-3");
  await waitFor(`document.querySelector(${JSON.stringify(section(product, "journal"))}).textContent.includes("Сделано: материалы обновлены")`);
  await expectText(section(product, "journal"), /Сделано: материалы обновлены/);
  await expectText(section(product, "journal"), /Product A-3/);
  await expectText(section(product, "history"), /Статус задачи/);
  await evaluate(`(() => {
    const gate = state.gate5;
    const i = gate.periodSnapshots.findIndex((row) => row.id === "Product A-3");
    const row = gate.periodSnapshots[i];
    const doc = gate.yandexDirect.imports.find((doc) => doc.id === row.importId);
    doc.previousData = { snapshots: [row] };
    doc.supersededBy = "run-3-replacement";
    gate.periodSnapshots[i] = { ...row, id: "Product A-3-replacement", importId: "run-3-replacement", spend: 1600 };
    gate.yandexDirect.imports.push({ id: "run-3-replacement", importedAt: "2026-03-11T10:30:00Z", fileName: "Import 3 replacement" });
    const view = g7ReportView(guruV194SelectedProduct(state), g7ReportObs());
    if (g7ReportTaskEvidence(view.tasks[0], view.all)?.historical !== true ||
        !view.events.some((event) => event.ref === "run-3" && event.after.includes("срез заменён")) ||
        view.current.metrics.spend !== 1600) throw new Error("Broken replacement history");
    const withPlan = { ...view, checkpoints: [{ at:"2026-02-22T12:00:00Z", plans: [{
      id:"historical-plan", campaignId:"Product A", tool:"yandex_search", start:"2026-03-01", end:"2026-03-07",
      currency:"RUB", timeZone:"Europe/Moscow", definition:"Целевые заявки", values:{ spend:1400 },
    }] }] };
    const plan = g7ReportComparisonRows(withPlan).find((row) => row.key === "spend");
    if (plan.planned !== 1400 || plan.actual !== 1600 || !plan.source.includes("historical-plan")) throw new Error(JSON.stringify(plan));
    renderGate();
  })()`);
  await click(company + " [data-g7-add-task]");
  assert.equal(await evaluate("state.gate7Journal.tasks.length"), 3);
  await click(company + " [data-g7-add-regular]");
  const regular = await evaluate(`(() => {
    const task = state.gate7Journal.tasks.find((t) => t.isRecurringTemplate);
    document.querySelector('[data-g7-task="' + task.id + '"] [data-g7-toggle-result]').click();
    const source = document.querySelector('[data-g7-task="' + task.id + '"] [data-g7-report-task-result]');
    source.focus();
    source.value = "Company-3";
    source.dispatchEvent(new Event("change", { bubbles: true }));
    if (task.reportResultLink?.snapshotId !== "Company-3") throw new Error("No link for recurring occurrence");
    const status = document.querySelector('[data-g7-task="' + task.id + '"] [data-g7-status-select]');
    status.focus();
    status.value = "ready";
    status.dispatchEvent(new Event("change", { bubbles: true }));
    return task.id;
  })()`);
  assert.equal(await evaluate(`state.gate7Journal.tasks.filter((t) => t.recurringTemplateId === ${JSON.stringify(regular)}).length`), 1);
  assert.deepEqual(await evaluate(`state.gate7Journal.tasks.filter((t) => t.id === ${JSON.stringify(regular)} || t.recurringTemplateId === ${JSON.stringify(regular)})
    .map((t) => [Boolean(t.isRecurringTemplate), t.reportResultLink?.snapshotId || ""]).sort()`), [[false, "Company-3"], [true, ""]]);
  await expectText(section(company, "history"), /Выполнена регулярная задача/);
  console.log("PASS original add/edit/status/recurrence and linked actual result, legacy task remains accessible");

  console.log("STEP export clicks");
  const csv = await evaluate(`(() => {
    window.smokeExports = [];
    downloadText = (file, text) => smokeExports.push({ file, text });
    openPrintableReport = (text) => smokeExports.push({ file: "print", text });
    const root = document.querySelector(${JSON.stringify(company)});
    for (const selector of ["[data-g7-export-csv]", "[data-g7-export-pdf]", "[data-g7-report-export='csv']", "[data-g7-report-export='pdf']"])
      root.querySelector(selector).click();
    return smokeExports.map((e) => [e.file, e.text.includes("Прежняя задача"), e.text.includes("Отчётная лаборатория"), e.text.includes("Первоначальная цель")]);
  })()`);
  assert.deepEqual(csv, [["guru-gate7-tasks.csv", true, false, false], ["print", true, false, false],
    ["guru-gate8-report.csv", false, true, true], ["print", false, true, true]]);
  console.log("PASS export clicks; STEP product switch");
  const switching = await evaluate(`(() => {
    const el = document.querySelector('[data-gate0-scope-product-select="gate7-report-journal"]');
    const start = performance.now();
    el.value = "p1"; el.dispatchEvent(new Event("change", { bubbles: true }));
    return { ms: performance.now() - start, options: el.options.length };
  })()`);
  assert(switching.options >= (process.env.GURU_REPORT_SOURCES_BROWSER === "1" ? 6 : 65) && switching.ms < 3000, JSON.stringify(switching));
  await expectText(section(product, "journal"), /нет задач с подтверждённой связью/);
  await expectText(section(product, "comparison"), /forecast-b/);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(section(product, "comparison"))}).textContent.includes("forecast-a")`), false);
  console.log('STEP durable save before reopen');
  await evaluate('guruPersistStateFast({durable:true})');
  console.log('PASS durable save; STEP reopen');
  if (process.env.GURU_REPORT_SOURCES_BROWSER !== "1") {
    const oldDoc = await evaluate("window.smokeDocument");
    await evaluate("void guruReloadAfterSave(); true");
    await wait(500);
    await waitFor(`window.smokeDocument !== ${oldDoc} && Number.isFinite(window.smokeDocument) && document.readyState === "complete" && typeof openProject === "function" && !document.body.inert`);
  }
  await evaluate(`(async () => { await openProject(${currentProject}); guruNavigateToGate("gate-7"); })()`);
  console.log('PASS openProject; STEP report render');
  await waitFor('document.querySelector("[data-g7-report]")');
  assert.equal(await evaluate('state.gate7Journal.tasks.find((t) => t.id === "native-linked").reportResultLink.snapshotId'), "Product A-3");
  assert.equal(await evaluate('JSON.stringify(g7ReportStore().checkpoints.company[0])'), first);
  assert.equal(await evaluate('g7ReportStore().checkpoints.company.length'), 2);
  assert.deepEqual(await evaluate('state.gates.map(({id}) => id).sort()'), Array.from({length:9}, (_, i) => "gate-" + i));
  if (process.env.GURU_REPORT_SOURCES_BROWSER === "1") {
    console.log('STEP source fixture');
    await page.call("Emulation.setDeviceMetricsOverride", { width:420, height:820, deviceScaleFactor:1, mobile:false });
    await evaluate(`(() => {
      guruV194Ui(state).selectedProductId = "p0";
      const campaign = state.gate5.campaignRegistry.find(row=>row.id==="Product A");
      campaign.implementationKeysByTool = { yandex_search:"p0::source-channel" };
      state.gate4Production.campaigns["p0::source-channel"] = { tool:"yandex_search", product_id:"p0", budget:1400,
        periodStart:"2026-03-01", periodEnd:"2026-03-07", currency:"RUB", timeZone:"Europe/Moscow", conversionDefinition:"Целевые заявки" };
      state.project.gate0ScopedValuesV194.push({ id:"source-strategy", scope:"product", product_id:"p0", field:"jtbd",
        value:"Стратегический контекст", confirmation_status:"confirmed", confirmed_at:"2026-01-01" });
      (state.gate6Calendar ||= {}).entries = [{ id:"source-event", title:"Проверка исходного события", date:"2026-03-03", productIds:["p0"],
        type:"review", status:"planned", tool:"yandex_search", repeat:"none", history:[{ id:"source-event-history", at:"2026-03-01T10:00:00Z",
          action:"Создано мероприятие", date:"2026-03-03", title:"Первоначальное название", productIds:["p0"], status:"planned" }] }];
      guruInvalidateGateViewCache(); renderGate();
    })()`);
    await click(section(product,"baseline")+' [data-g7-report-checkpoint]');
    await waitFor('g7ReportCheckpoints("product:p0").length===1 && !g7ReportPending.has(state)');
    const sourceSnapshot = await evaluate('JSON.stringify(g7ReportCheckpoints("product:p0")[0])');
    for (const scope of [company,product]) {
      await expectOrder(scope);
      for (const key of ["baseline","history","dynamics","comparison","efficiency","journal"]) {
        const selector=section(scope,key);
        const before=await evaluate(`document.querySelector(${JSON.stringify(selector)}).open`);
        await click(selector+' > summary');
        assert.equal(await evaluate(`document.querySelector(${JSON.stringify(selector)}).open`),!before,selector+" mouse "+JSON.stringify(await evaluate(`(()=>{const n=document.querySelector(${JSON.stringify(selector+' > summary')});const b=n.getBoundingClientRect();return [b.x,b.y,b.width,b.height,document.elementFromPoint(b.x+b.width/2,b.y+b.height/2)?.outerHTML.slice(0,120)]})()`)));
        await evaluate(`document.querySelector(${JSON.stringify(selector+' > summary')}).focus()`);
        await press('Enter');
        assert.equal(await evaluate(`document.querySelector(${JSON.stringify(selector)}).open`),before);
        await press(' ');
        assert.equal(await evaluate(`document.querySelector(${JSON.stringify(selector)}).open`),!before);
      }
    }
    assert.equal(await evaluate('document.documentElement.scrollWidth <= innerWidth'),true);
    console.log('PASS all twelve report disclosures by mouse/Enter/Space at 420px, native G2 service/status components');
    async function sourceClick(kind,id,scope=product) {
      const parents=await evaluate(`(() => {
        document.querySelectorAll('[data-smoke-source]').forEach(node=>delete node.dataset.smokeSource);
        document.querySelectorAll('[data-smoke-disclosure]').forEach(node=>delete node.dataset.smokeDisclosure);
        const button=[...document.querySelector(${JSON.stringify(scope)}).querySelectorAll('[data-g7-report-ref]')]
          .find(node=>{const ref=JSON.parse(node.dataset.g7ReportRef);return ref.kind===${JSON.stringify(kind)}&&ref.id===${JSON.stringify(id)}});
        if(!button)throw Error('Missing rendered source '+${JSON.stringify(kind+':'+id)});
        button.dataset.smokeSource='active';
        const parents=[];
        for(let el=button.parentElement;el;el=el.parentElement)if(el.matches('details')&&!el.open)parents.unshift(el);
        return parents.map((el,i)=>{el.dataset.smokeDisclosure=String(i);return i});
      })()`);
      for(const i of parents)await click('[data-smoke-disclosure="'+i+'"] > summary');
      await click('[data-smoke-source="active"]');
    }
    async function back() {
      await evaluate('guruNavigateToGate("gate-7")');
      await waitFor('document.querySelector("[data-g7-report]")');
      assert.equal(await evaluate('guruV194SelectedProduct(state).id'),'p0');
    }
    const beforeSources=await evaluate('JSON.stringify([state.gate5.periodSnapshots,state.gate5.links,state.gate5.goals,state.project.companyGoalsV360,state.gate7Journal.tasks,state.gate6Calendar.entries])');
    await sourceClick('fact','Product A-3-replacement');
    await waitFor(`activeGateId==="gate-5" && document.querySelector('[data-g5-eval-observation="Product A-3-replacement"]')`);
    await waitFor(`document.querySelector('[data-g5-eval-observation="Product A-3-replacement"]').getBoundingClientRect().height>0`);
    assert.equal(await evaluate('guruV194SelectedProduct(state).id'),'p0');
    await back();
    await sourceClick('fact','Product A-3');
    await waitFor(`activeGateId==="gate-5" && document.querySelector('[data-g7-source-record="Product A-3"]')`);
    await wait(150);
    assert.equal(await evaluate(`document.querySelector('[data-g7-source-record="Product A-3"]').open`),true);
    assert.equal(await evaluate(`document.querySelector('[data-g7-source-record="Product A-3"] td').getBoundingClientRect().height>0`),true);
    await expectText('[data-g7-source-record="Product A-3"]',/1[ \u00a0\u202f]?500|1500/);
    await back();
    await sourceClick('finance','business-a');
    await waitFor(`document.querySelector('[data-g7-source-record="business-a"]')`);
    await back();
    await sourceClick('forecast','forecast-a');
    await waitFor(`activeGateId==="gate-8" && document.querySelector('[data-g7-source-record="forecast-a"]')`);
    await expectText('[data-g7-source-record="forecast-a"]',/2026-02-22/);
    await back();
    await sourceClick('plan','p0::source-channel');
    await waitFor(`activeGateId==="gate-4" && document.querySelector('[data-g7-source-record="p0::source-channel"]')`);
    await back();
    await sourceClick('goal','product-goal');
    await waitFor(`activeGateId==="gate-5" && (document.querySelector('[data-g5-goal-record="product-goal"]') || document.querySelector('[data-g7-source-record="product-goal"]'))`);
    await back();
    await sourceClick('strategy','source-strategy');
    await waitFor(`activeGateId==="gate-0" && (document.querySelector('[data-gate0-scope-record="source-strategy"]') || document.querySelector('[data-g7-source-record="source-strategy"]'))`);
    await back();
    const readiness=await evaluate('g7ReportCheckpoints("product:p0")[0].readiness[0]?.id');
    assert(readiness);
    await sourceClick('readiness',readiness);
    await waitFor('activeGateId==="gate-2"');
    await waitFor(`document.querySelector('[data-g2sb-id="'+${JSON.stringify(readiness)}+'"]') || document.querySelector('[data-g7-source-record="'+${JSON.stringify(readiness)}+'"]')`);
    await back();
    await evaluate(`state.gate7Journal.ui.openSections[state.gate7Journal.tasks.find(row=>row.id==="native-linked").sectionId]=false; gate7Rerender(); true`);
    await sourceClick('task','native-linked');
    await waitFor(`activeGateId==="gate-7" && document.querySelector('[data-g7-task="native-linked"]')`);
    await back();
    await sourceClick('calendar','source-event');
    await waitFor(`activeGateId==="gate-4" && document.querySelector('[data-g6-calendar-event="source-event"]')`);
    await back();
    const companyCheckpoint=await evaluate('g7ReportCheckpoints("company")[0].id');
    await sourceClick('checkpoint',companyCheckpoint,company);
    await waitFor(`document.querySelector('[data-g7-report-checkpoint-id="'+${JSON.stringify(companyCheckpoint)}+'"]')`);
    assert.equal(await evaluate('JSON.stringify(g7ReportCheckpoints("product:p0")[0])'),sourceSnapshot);
    assert.equal(await evaluate('JSON.stringify([state.gate5.periodSnapshots,state.gate5.links,state.gate5.goals,state.project.companyGoalsV360,state.gate7Journal.tasks,state.gate6Calendar.entries])'),beforeSources);
    assert.equal(await evaluate('JSON.stringify(g7ReportStore().checkpoints.company[0])'),first);
    await evaluate(`(() => {
      const old=g7ReportCheckpoints("product:p0")[0];
      state.gate8Forecast.byProduct.p0.history=[];
      old.facts.push("unknown-historical-source");
      guruInvalidateGateViewCache();renderGate();
      if(!document.querySelector('[data-g7-report]').textContent.includes('Источник недоступен · unknown-historical-source'))throw Error('Missing unavailable state');
      const ref={kind:'fact',id:'missing'};
      if(g7ReportSource(ref).includes('data-g7-report-ref'))throw Error('Invented link');
      if(!g7ReportSource(null).includes('Источник не установлен'))throw Error('Missing unknown state');
    })()`);
    console.log('PASS actual source clicks: current/archived fact, finance, plan, forecast, goals, strategy, readiness, exact task/checkpoint/calendar, product context, immutable historical/source values and unavailable record');
    await evaluate('guruPersistStateFast({durable:true})');
    await evaluate(`(async()=>{state=null;await openProject(${currentProject});guruNavigateToGate("gate-7")})()`);
    await waitFor('document.querySelector("[data-g7-report]")');
    await expectText(section(product,'baseline'),/unknown-historical-source/);
    const shot=await page.call('Page.captureScreenshot',{format:'png',captureBeyondViewport:false});
    if(process.env.GURU_REPORT_SCREENSHOT) (await import('node:fs')).writeFileSync(process.env.GURU_REPORT_SCREENSHOT,Buffer.from(shot.data,'base64'));
    console.log('PASS source metadata after durable save/reopen at 420px');
  }
  assert.deepEqual(await evaluate("window.smokeErrors"), []);
  console.log(`PASS previous exports and period report, save/reopen, stable Gate 0–8, 65 products (switch ${Math.round(switching.ms)} ms)`);
  if (browserRun && new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("window.GURU_BUILD_INFO?.version"));
} finally {
  if (page) page.close();
  if (browser && targetId) await browser.call("Target.closeTarget", { targetId }).catch(() => {});
  if (browser && browserContextId) await browser.call("Target.disposeBrowserContext", { browserContextId }).catch(() => {});
  if (browser) browser.close();
}

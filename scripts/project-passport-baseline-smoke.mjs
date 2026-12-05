import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import vm from "node:vm";

const working = process.env.GURU_PASSPORT_BROWSER === "1";
const browserPort = process.env.GURU_CHROME_DEBUG_PORT || "9381";
const appUrl = process.env.GURU_APP_URL || `http://localhost:${process.env.GURU_APP_PORT || "3191"}/`;
const projectId = "passport-foundation-smoke";
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function checkAssistantProfile() {
  const source = await readFile(new URL("../gpt-fill-server.cjs", import.meta.url), "utf8");
  const start = source.indexOf("const passportRowSchema");
  const end = source.indexOf("const LEGAL_AI_SCHEMA", start);
  assert(start >= 0 && end > start);
  const prepared = { findings: [
    { text: "Уточните назначение", source_ids: ["field:product-name"] },
    { text: "Без основания", source_ids: ["field:missing"] },
  ], questions: [
    { id: "description", text: "Из чего изготовлен товар?" },
    { id: "product-name", text: "Как называется?" },
  ], proposals: [
    { id: "classification", value: "ceramics", source_id: "field:product-name", quote: "Керамическая кружка" },
    { id: "description", value: "Доставка за час", source_id: "field:product-name", quote: "Керамическая кружка" },
    { id: "classification", value: "invented", source_id: "field:product-name", quote: "Керамическая кружка" },
    { id: "offers", value: "Керамическая кружка", source_id: "field:product-name", quote: "Керамическая кружка" },
  ] };
  let prompt = "";
  const context = vm.createContext({ running: false, progressStart() {}, progressFinish() {},
    runCodex: async (received) => { prompt = received; return { answer: prepared }; } });
  const handler = vm.runInContext(source.slice(start, end) + "\nhandlePassportImprove", context);
  let result;
  await handler({ project: { scope: "product",
    fields: [{ id: "product-name", label: "Название", value: "Керамическая кружка" }, { id: "description", label: "Описание", value: "" },
      { id: "offers", label: "Не передавать", value: "STRATEGY_ONLY_SENTINEL" }],
    sources: [{ id: "category:ceramics", value: "Керамика" }, { id: "product:other", value: "OTHER_PRODUCT_SENTINEL" }],
  } }, {}, (_res, status, payload) => { assert.equal(status, 200); result = payload; });
  assert.deepEqual(JSON.parse(JSON.stringify(result.findings)), [prepared.findings[0]]);
  assert.deepEqual(JSON.parse(JSON.stringify(result.questions)), [prepared.questions[0]]);
  assert.deepEqual(JSON.parse(JSON.stringify(result.proposals)), [prepared.proposals[0]]);
  assert(!prompt.includes("STRATEGY_ONLY_SENTINEL") && !prompt.includes("OTHER_PRODUCT_SENTINEL"));
  assert.equal(context.running, false);
  console.log("PASS factual assistant profile and source validation");
}

await checkAssistantProfile();
if (!working) process.exit(0);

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
      if (message.method === "Runtime.consoleAPICalled" && message.params.args[0]?.value?.startsWith?.("PROFILE STEP"))
        console.log(message.params.args[0].value);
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
      }, process.env.GURU_PASSPORT_PROFILE === "1" ? 150000 : 20000);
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
  throw new Error(`Timeout: ${expression}`);
};

try {
  const version = await (await fetch(`http://127.0.0.1:${browserPort}/json/version`)).json();
  browser = new Cdp(version.webSocketDebuggerUrl);
  await browser.ready;
  ({ browserContextId } = await browser.call("Target.createBrowserContext"));
  ({ targetId } = await browser.call("Target.createTarget", { url: "about:blank", browserContextId }));
  const targets = await (await fetch(`http://127.0.0.1:${browserPort}/json`)).json();
  page = new Cdp(targets.find((item) => item.id === targetId).webSocketDebuggerUrl);
  await page.ready;
  await page.call("Page.enable");
  if (process.env.GURU_PASSPORT_PROFILE === "1") await page.call("Runtime.enable");
  await page.call("Page.bringToFront");
  await page.call("Page.addScriptToEvaluateOnNewDocument", { source: `{
    const nativeFetch = window.fetch.bind(window);
    const json = (data) => new Response(JSON.stringify(data), { headers: { "Content-Type": "application/json" } });
    window.passportRequests = [];
    window.fetch = async (input, init) => {
      const path = new URL(input, location.href).pathname;
      if (path.startsWith("/api/")) return json({ ok: true, projects: [], workspaces: [] });
      if (path !== "/__guru-gpt-fill") return nativeFetch(input, init);
      if (init?.method !== "POST") return json({ known: false });
      const body = JSON.parse(init.body);
      window.passportRequests.push(body);
      if (body.domain === "project_passport") {
        const facts = body.project;
        const product = facts.scope === "product";
        return json({ ok: true, mode: body.mode, passport_profile: 1,
          findings: [], questions: product ? [{ id: "continuum", text: "В каком виде продаётся позиция?" }] : [],
          proposals: product ? [
            { id: "classification", value: "passport-b", source_id: "field:product-name", quote: "Керамическая кружка" },
            { id: "description", value: "Выдуманный материал", source_id: "field:product-name", quote: "Керамическая кружка" },
          ] : facts.scope === "company" ? [{ id: "niche", value: "Производство керамики", source_id: "field:niche", quote: "Производство керамики. Внутренняя пометка" }] : [],
        });
      }
      return json({ ok: true, mode: body.mode, evaluations: [], questions: [] });
    };
  }` });
  await callViewport(1250);
  await page.call("Page.navigate", { url: appUrl });
  await waitFor('document.readyState === "complete" && typeof guruAiPassportReview === "function"');
  await evaluate(`(() => {
    rememberAccessUnlocked();
    setAccessState(true);
    bootstrapAppOnce();
    scheduleCloudSync = () => {};
    scheduleProjectsCloudSync = () => {};
    const meta = { id: "${projectId}", name: "Проверка", lifecycleStatus: "active", createdAt: new Date().toISOString() };
    projects = [meta];
    activeProjectId = meta.id;
    state = createFreshWorkspace(meta);
    state.project.id = meta.id;
    Object.assign(state.project, { name: "Старая студия", niche: "Старая сфера", geography: "Старый регион", website: "https://legacy.example.test",
      averageCheck: "5600", targetCpa: "1400", controlFixationDate: "2026-10-15", whatSell: "Чашки",
      productRegistryV185: [{ id: "passport-a", name: "Чашки", legacyNames: ["Чайные чашки"] }, { id: "passport-b", name: "Керамика", legacyNames: [] }],
      catalogItemsV189: [{ id: "passport-product", name: "Керамическая кружка", description: "Кружка из керамики", continuum: "" },
        { id: "passport-other", name: "Льняная салфетка", description: "Из льна", continuum: "pure_product" }] });
    megaPlatformSetProductCategoryIds("passport-product", ["passport-a"], state);
    megaPlatformSetProductCategoryIds("passport-other", ["passport-a"], state);
    delete megaPlatformUrlStore(state).fixed.home;
    megaPlatformMigrateUrls(state);
    const ui = guruV194Ui(state);
    ui.selectedCategoryId = "passport-a";
    ui.selectedProductId = "passport-product";
    const records = guruV194Records(state);
    records.push({ id: "passport-jtbd", project_id: meta.id, category_id: "", product_id: "passport-product", scope: "product",
      field: "jtbd", value: "Утверждённая стратегия", confirmation_status: "confirmed" });
    records.push({ id: "passport-other-jtbd", project_id: meta.id, category_id: "", product_id: "passport-other", scope: "product",
      field: "jtbd", value: "Иная утверждённая стратегия", confirmation_status: "confirmed" });
    const historicalCards = state.gates.map(({ id: gateId }) => {
      const gate = state.gates.find((entry) => entry.id === gateId);
      const card = gate.cards?.[0];
      const entry = card || gate;
      entry.notes = "Отчёт " + gateId;
      return [gateId, card?.id, entry.notes];
    });
    window.passportHistoricalCards = historicalCards;
    g8CompanyStateV4().history.push({ id: "passport-forecast-history", metric: "sales", value: 17, period: { start: "2026-03-01", end: "2026-03-30" } });
    window.passportPreserved = () => historicalCards.every(([gateId, id, notes]) => {
      const gate = state.gates.find((entry) => entry.id === gateId);
      return (id ? gate.cards.find((card) => card.id === id) : gate)?.notes === notes;
    }) && g8CompanyStateV4().history.some(({ id, value }) => id === "passport-forecast-history" && value === 17);
    els.launcher.hidden = true;
    els.appShell.hidden = false;
    activeView = "project";
    activeGateId = "gate-0";
    renderProject();
    return true;
  })()`);
  await waitFor('document.querySelector("[data-passport-foundation]")');
  if (process.env.GURU_PASSPORT_PROFILE === "1") await profileAssortment();
  else await verifyPassport();

} finally {
  if (page) page.close();
  if (browser && targetId) await browser.call("Target.closeTarget", { targetId }).catch(() => {});
  if (browser && browserContextId) await browser.call("Target.disposeBrowserContext", { browserContextId }).catch(() => {});
  if (browser) browser.close();
}

async function verifyPassport() {
  const first = await evaluate(`(() => {
    const root = document.querySelector("[data-passport-foundation]");
    return { fields: [...root.querySelectorAll("[data-passport-company] [data-passport-field]")].map((node) => node.dataset.passportField),
      oldWebsite: root.querySelector('[data-passport-field="website"]').value,
      unwanted: Boolean(root.querySelector("[data-passport-gate0-baseline], [data-guru-strategic-foundation], [data-project=targetCpa]")),
      diagnostics: [...root.querySelectorAll("[data-gate0-diagnostic-scope]")].every(node => node.closest("[data-passport-metrics]")) &&
        Boolean(root.querySelector("[data-passport-metrics] [data-gate0-diagnostic-scope=company]")),
      products: root.querySelectorAll("[data-passport-product]").length };
  })()`);
  assert.deepEqual(first, { fields: ["name", "niche", "website", "geography", "description"],
    oldWebsite: "https://legacy.example.test", unwanted: false, diagnostics: true, products: 2 });
  console.log("PASS Passport fields and legacy homepage");
  const categoryStyles = await evaluate(`(() => {
    const groups = [...document.querySelectorAll("[data-passport-category]")];
    const style = (node, names) => names.map((name) => getComputedStyle(node)[name]);
    const properties = ["borderTop", "borderRight", "borderBottom", "borderLeft", "borderRadius", "backgroundColor", "boxShadow", "padding"];
    const signatures = groups.map((group) => {
      const summary = group.querySelector(":scope > summary");
      const heading = summary.querySelector("strong");
      const markup = [...group.children].map((element) => [element.tagName, element.className]);
      const closed = style(group, properties);
      group.open = true;
      summary.focus();
      const opened = style(group, properties);
      const header = style(summary, ["padding", "gap", "outlineWidth", "outlineStyle", "outlineOffset"]);
      const type = style(heading, ["fontSize", "fontWeight", "lineHeight"]);
      group.open = false;
      return { markup, closed, opened, header, type };
    });
    document.activeElement?.blur();
    const catalog = document.querySelector("[data-passport-catalog]");
    return { signatures, reviewOutside: Boolean(catalog.querySelector(":scope > [data-passport-catalog-review]")),
      order: groups.map((group) => group.dataset.passportCategory) };
  })()`);
  assert.deepEqual(categoryStyles.order, ["passport-a", "passport-b"]);
  assert.equal(categoryStyles.reviewOutside, true);
  assert.deepEqual(categoryStyles.signatures[0], categoryStyles.signatures[1]);
  console.log("PASS identical category structure, borders, spacing and focus styles");

  await evaluate(`(() => {
    window.passportSet = (selector, value, type = "input") => {
      const field = document.querySelector(selector);
      field.value = value;
      field.dispatchEvent(new Event(type, { bubbles: true }));
    };
    passportSet('[data-passport-field="name"]', 'Студия Керамика');
    passportSet('[data-passport-field="niche"]', 'Производство керамики. Внутренняя пометка');
    passportSet('[data-passport-field="website"]', 'https://studio.example.test');
    passportSet('[data-passport-field="geography"]', 'Казань');
    passportSet('[data-passport-company] [data-passport-field="description"]', 'Изготавливаем керамическую посуду.');
    document.querySelector('[data-passport-ai="company"]').click();
  })()`);
  await waitFor('document.querySelector("[data-passport-company] [data-passport-accept]")');
  const companyAi = await evaluate(`(() => {
    const request = passportRequests.at(-1);
    const value = state.project.niche;
    document.querySelector("[data-passport-company] [data-passport-accept]").click();
    return { domain: request.domain, fields: request.project.fields.map(({ id }) => id),
      body: JSON.stringify(request), before: value, after: state.project.niche };
  })()`);
  assert.equal(companyAi.domain, "project_passport");
  assert.deepEqual(companyAi.fields, first.fields);
  assert.equal(companyAi.before, "Производство керамики. Внутренняя пометка");
  assert.equal(companyAi.after, "Производство керамики");
  assert.doesNotMatch(companyAi.body, /Утверждённая стратегия|5600|1400/);

  await evaluate(`(() => {
    const card = document.querySelector('[data-passport-product="passport-product"]');
    card.closest('[data-passport-category]').open = true;
    card.open = true;
    card.querySelector('[data-passport-ai="product"]').click();
  })()`);
  await waitFor('document.querySelector("[data-passport-product] [data-passport-accept]")');
  const productAi = await evaluate(`(() => {
    const root = document.querySelector('[data-passport-product="passport-product"]');
    const before = megaPlatformProductCategoryIds('passport-product');
    const proposals = root.querySelectorAll("[data-passport-accept]").length;
    const text = root.querySelector("[data-passport-ai-result]").textContent;
    root.querySelector("[data-passport-accept]").click();
    return { before, proposals, text, after: megaPlatformProductCategoryIds("passport-product"),
      fact: guruV194Product("passport-product").description, other: megaPlatformProductCategoryIds("passport-other") };
  })()`);
  assert.deepEqual(productAi.before, ["passport-a"]);
  assert.deepEqual(productAi.after, ["passport-a", "passport-b"]);
  assert.deepEqual(productAi.other, ["passport-a"]);
  assert.equal(productAi.fact, "Кружка из керамики");
  assert.equal(productAi.proposals, 1);
  assert.match(productAi.text, /В каком виде продаётся позиция/);
  assert.doesNotMatch(productAi.text, /Выдуманный материал/);
  await evaluate(`(() => {
    const review = document.querySelector("[data-passport-ai=catalog]");
    document.querySelector("[data-passport-category]").open = true;
    review.click();
  })()`);
  await waitFor('passportRequests.at(-1)?.project?.scope === "catalog"');
  const membershipPayload = await evaluate('passportRequests.at(-1).project.memberships');
  assert.deepEqual(membershipPayload, [{ product_id: "passport-product", category_ids: ["passport-a", "passport-b"] },
    { product_id: "passport-other", category_ids: ["passport-a"] }]);

  const changed = await evaluate(`(() => {
    const product = document.querySelector('[data-passport-product="passport-product"]');
    product.querySelector("[data-passport-edit]").click();
    product.querySelector('[data-passport-membership="passport-a"]').click();
    const group = document.querySelector('[data-passport-category="passport-b"]');
    group.querySelector(":scope > div [data-passport-edit]").click();
    passportSet('[data-passport-category="passport-b"] [data-passport-field="category-name"]', 'Посуда из керамики', 'change');
    return { categories: megaPlatformProductCategoryIds("passport-product"),
      unrelated: megaPlatformProductCategoryIds("passport-other"),
      catalog: state.project.productRegistryV185.find(({ id }) => id === "passport-b")?.name,
      preserved: passportPreserved(), strategy: guruV194Records(state).find(({ id }) => id === "passport-jtbd")?.value,
      id: document.querySelector('[data-passport-category="passport-b"] [data-passport-product]')?.dataset.passportProduct,
      singleEditor: document.querySelectorAll('[data-passport-product="passport-product"]').length };
  })()`);
  assert.deepEqual(changed, { categories: ["passport-b"], unrelated: ["passport-a"],
    catalog: "Посуда из керамики", preserved: true, strategy: "Утверждённая стратегия", id: "passport-product", singleEditor: 1 });
  console.log("PASS canonical catalogue and scoped AI suggestions");

  await callViewport(420);
  const created = await evaluate(`(() => {
    const timeOrigin = performance.timeOrigin;
    const catalog = () => document.querySelector("[data-passport-catalog]");
    const trigger = (kind) => catalog().querySelector('[data-passport-create-open="' + kind + '"]');
    const group = (id) => catalog().querySelector('[data-passport-category="' + id + '"]');
    const count = (id) => group(id).querySelector("summary .g2u-purpose").textContent.trim();
    const opened = () => [...catalog().querySelectorAll("[data-passport-create]")]
      .filter((form) => form.getClientRects().length).map((form) => form.dataset.passportCreate);
    const open = (kind) => {
      trigger(kind).click();
      return document.getElementById(trigger(kind).getAttribute("aria-controls"));
    };
    const submit = (form) => form.querySelector('[type="submit"]').click();
    const cancel = (form) => form.querySelector("[data-passport-create-cancel]").click();
    for (const details of catalog().querySelectorAll("[data-passport-category]")) details.open = false;
    const initial = { forms: opened(), actions: [...catalog().querySelectorAll("button")]
      .filter((button) => button.checkVisibility()).map((button) => button.textContent.trim()),
      originalCounts: [count("passport-a"), count("passport-b")] };
    const cancelledCategory = open("category");
    cancelledCategory.elements.name.value = "Отменённая категория";
    cancel(cancelledCategory);
    const categoryCancel = opened().length === 0 && document.activeElement === trigger("category");
    const abandonedCategory = open("category");
    abandonedCategory.elements.name.value = "Отменённая категория";
    const abandonedProduct = open("product");
    const switched = opened();
    abandonedProduct.elements.name.value = "Отменённый товар";
    abandonedProduct.elements.continuum.value = "pure_service";
    abandonedProduct.elements.category.value = "passport-a";
    const controls = Array.from(abandonedProduct.querySelectorAll("label")).map((label) => label.getBoundingClientRect());
    const mobile = { width: innerWidth, scrollWidth: document.documentElement.scrollWidth,
      bounds: controls.map(({ x, y, width, height, right }) => ({ x, y, width, height, right })) };
    cancel(abandonedProduct);
    const cancelled = { forms: opened(), focus: document.activeElement === trigger("product"),
      expanded: trigger("product").getAttribute("aria-expanded") };
    const category = open("category");
    const categoryFocus = document.activeElement === category.elements.name && trigger("category").getAttribute("aria-expanded") === "true";
    const categoryReset = category.elements.name.value === "";
    category.elements.name.value = "Чашки";
    submit(category);
    const duplicate = { forms: opened(), error: category.querySelector('[role="status"]').textContent };
    category.elements.name.value = "Лён";
    submit(category);
    const categoryId = guruV185Registry(state).find(({ name }) => name === "Лён")?.id;
    const newGroup = { forms: opened(), count: count(categoryId), collapsed: !group(categoryId).open };

    const add = (name, type, categoryId) => {
      const form = open("product");
      const draftReset = form.elements.name.value === "" && form.elements.continuum.value === "" && form.elements.category.value === "";
      form.elements.name.value = name;
      form.elements.continuum.value = type;
      form.elements.category.value = categoryId;
      submit(form);
      const item = guruV189CatalogItems(state).find((entry) => entry.name === name);
      const editor = group(categoryId).querySelector('[data-passport-product="' + item?.id + '"]');
      const summary = editor?.querySelector("summary");
      return { id: item?.id, continuum: item?.continuum, categories: megaPlatformProductCategoryIds(item),
        forms: opened(), visible: group(categoryId).open && Boolean(summary?.checkVisibility()),
        editorClosed: editor?.open === false, focused: document.activeElement === summary,
        count: count(categoryId), draftReset };
    };
    const product = add("Салфетка новая", "pure_product", categoryId);
    const service = add("Мастер-класс", "pure_service", categoryId);

    const emptyCategory = open("category");
    emptyCategory.elements.name.value = "Пустая категория";
    submit(emptyCategory);
    const emptyId = guruV185Registry(state).find(({ name }) => name === "Пустая категория")?.id;
    return { timeOrigin, sameDocument: timeOrigin === performance.timeOrigin, mobile, initial, switched,
      cancelled, categoryCancel, categoryFocus, categoryReset, duplicate, newGroup, categoryId, emptyId,
      product, service, emptyCount: count(emptyId), cancelledEntries: [
        ...guruV185Registry(state), ...guruV189CatalogItems(state)].some(({ name }) => name.startsWith("Отменённ")) };
  })()`);
  assert.deepEqual(created.initial, { forms: [], actions: ["Добавить категорию", "Добавить продукт/услугу"],
    originalCounts: ["1 позиция", "1 позиция"] });
  assert.deepEqual(created.switched, ["product"]);
  assert.deepEqual(created.cancelled, { forms: [], focus: true, expanded: "false" });
  assert(created.categoryCancel && created.categoryFocus && created.categoryReset && !created.cancelledEntries);
  assert.deepEqual(created.duplicate, { forms: ["category"], error: "Категория с таким названием уже есть." });
  assert.deepEqual(created.newGroup, { forms: [], count: "0 позиций", collapsed: true });
  const { width, scrollWidth, bounds } = created.mobile;
  assert.equal(width, 420);
  assert(scrollWidth <= width + 1, JSON.stringify(created.mobile));
  assert.equal(bounds.length, 3);
  assert(bounds.every((rect, i) => rect.width > 0 && rect.right <= width && (!i || rect.y >= bounds[i - 1].y + bounds[i - 1].height)), JSON.stringify(bounds));
  assert.equal(created.sameDocument, true);
  const categorySummary = '[data-passport-category="' + created.categoryId + '"] > summary';
  const toggleCategory = () => evaluate('document.querySelector(' + JSON.stringify(categorySummary) + ').click(); true');
  const categoryOpen = 'document.querySelector(' + JSON.stringify(categorySummary) + ').parentElement.open';
  if (!await evaluate(categoryOpen)) await toggleCategory();
  assert.equal(await evaluate(categoryOpen), true);
  await toggleCategory();
  assert.equal(await evaluate(categoryOpen), false);
  await toggleCategory();
  assert.equal(await evaluate(categoryOpen), true);
  for (const [position, continuum, count] of [[created.product, "pure_product", "1 позиция"], [created.service, "pure_service", "2 позиции"]]) {
    assert(position.id);
    assert.equal(await evaluate(`Boolean(document.querySelector('[data-passport-metric-scope="${position.id}"]'))`), true);
    assert.deepEqual(position, { id: position.id, continuum, categories: [created.categoryId], forms: [], visible: true, editorClosed: true, focused: true, count, draftReset: true });
  }
  assert.equal(created.emptyCount, "0 позиций");
  console.log("PASS catalogue creation, validation, cancellation, counts and vertical layout at 420 px");
  await callViewport(1250);

  await evaluate('document.querySelector("[data-passport-gate0]").click(); true');
  await waitFor('activeGateId === "gate-0" && activeView === "gate" && document.querySelector(".gate0-vertical")');
  const gate = await evaluate(`(() => {
    const root = document.querySelector(".gate0-vertical");
    const aim = guruGptFillProjectContext();
    const review = guruAiChanged("passport-product");
    const facts = guruGptStrategicFoundation(guruV194Product("passport-product"));
    return { fundamentals: [...root.querySelectorAll(".project-passport-sync dd")].map((node) => node.textContent),
      noRepeat: !root.querySelector('[data-project-inline="website"], input[data-mega-url-id="home"], [data-mega-platform-rename-product], [data-passport-field]'),
      diagnostics: ["gate0-landing-check-v215", "card-11", "card-12", "card-10", "gate0-product-diagnostic"]
        .every(id => !root.querySelector('[data-card-row="' + id + '"]')),
      economics: [root.querySelector('[data-project-inline="averageCheck"]')?.value, root.querySelector('[data-project-inline="targetCpa"]')?.value],
      niche: aim.niche, site: aim.website, product: aim.selected_product?.description, categories: facts.product.catalog_facts?.categories,
      review: review.some((entry) => entry.key === "product:jtbd" && entry.changed.includes("passport:product")) };
  })()`);
  console.log("Gate 0 readback:", JSON.stringify(gate));
  assert.deepEqual(gate, { fundamentals: ["Студия Керамика", "Производство керамики", "https://studio.example.test", "Казань", "Изготавливаем керамическую посуду."],
    noRepeat: true, diagnostics: true, economics: ["5600", "1400"], niche: "Производство керамики",
    site: "https://studio.example.test", product: "Кружка из керамики", categories: ["Посуда из керамики"], review: true });
  assert.equal(await evaluate(`(() => {
    const target = guruStrategicProductIntentFieldV1(guruV194Product("passport-product")).target;
    return target.kind === "gate0-platform-product" && g3ProductJourneyFindSource(target)?.matches("[data-mega-intent-open]");
  })()`), true);
  await waitFor('document.querySelector("[data-guru-ai]")');
  await evaluate('document.querySelector("[data-guru-ai]").click(); true');
  await waitFor('document.querySelector("#guruAiPanel")');
  // The Gate 0 strategy path must use its existing domain and payload.
  await evaluate('guruAiImproveAnalyze(guruAiPanelState).then(() => true)');
  const request = await evaluate('passportRequests.at(-1)');
  assert.equal(request.domain, undefined);
  assert.equal(request.mode, "gate0_improve");
  assert.equal(request.phase, "analyze");
  assert.equal(request.project.geography, "Казань");
  assert(request.fields.length > 0);
  await evaluate(`(() => {
    guruAiPanelClose();
    const field = guruStrategicFoundationModelV286(guruV194Product("passport-product")).fields.name;
    const links = [...document.querySelectorAll("[data-g4-jump-target]")];
    const link = links.find((node) => {
      const target = JSON.parse(node.dataset.g4JumpTarget);
      return target.kind === field.target.kind && target.productId === "passport-product";
    });
    if (!link) throw new Error("Не найден переход к названию продукта");
    link.click();
  })()`);
  await waitFor('activeView === "project" && document.activeElement?.dataset.passportField === "product-name"');
  assert.equal(await evaluate('document.activeElement.closest("[data-passport-product]").dataset.passportProduct'), "passport-product");
  await evaluate('document.querySelector("[data-passport-gate0]").click(); true');
  await waitFor('activeGateId === "gate-0" && activeView === "gate" && document.querySelector(".gate0-vertical")');
  await evaluate('g3ProductJourneyFocusSource({ kind: "gate0-catalog" }); true');
  await waitFor('activeView === "project" && document.activeElement?.closest("[data-passport-create=product]:not([hidden])")');
  await evaluate('guruPassportFocus("catalog-category"); true');
  await waitFor('document.activeElement?.closest("[data-passport-create=category]:not([hidden])")');
  assert.equal(await evaluate('document.querySelector("[data-passport-create=product]").hidden'), true);
  await evaluate('document.querySelector("[data-passport-create=category] [data-passport-create-cancel]").click(); true');
  await callViewport(600);
  assert.equal(await evaluate('document.documentElement.scrollWidth > innerWidth + 1'), false);
  console.log("PASS Gate 0 reads Passport; strategy assistant and diagnostics retained");

  await evaluate('saveProjects(); true');
  await waitFor('!guruPassportPendingWrites.size && !guruWorkspaceIdbWrites.size && !_guruTabDirty');
  const localSaved = await evaluate(`JSON.parse(localStorage.getItem(WORKSPACE_STORAGE_PREFIX + activeProjectId)).project.catalogItemsV189
    .some(({ id }) => id === "${created.service.id}")`);
  assert.equal(localSaved, true);
  const localDeleted = await evaluate(`(async () => {
    document.querySelector('[data-passport-create-open="category"]').click();
    const form = document.querySelector('[data-passport-create="category"]');
    form.elements.name.value = "Локальная категория для удаления";
    form.requestSubmit();
    await guruPassportWaitForWrites(activeProjectId);
    const category = guruV185Registry(state).find(({ name }) => name === "Локальная категория для удаления");
    const row = document.querySelector('[data-passport-category="' + category.id + '"]');
    row.open = true;
    row.querySelector("[data-passport-delete]").click();
    document.querySelector("[data-platform-delete-confirm]").click();
    await megaPlatformDeletePendingV1.get(activeProjectId);
    const stored = JSON.parse(localStorage.getItem(WORKSPACE_STORAGE_PREFIX + activeProjectId));
    return !stored.project.productRegistryV185.some(({ id }) => id === category.id) && !row.isConnected;
  })()`);
  assert.equal(localDeleted, true);
  const managed = await evaluate(`(async () => {
    guruWorkspaceIdbMode.add(activeProjectId);
    const categoryId = "${created.categoryId}";
    const productId = "${created.product.id}";
    const serviceId = "${created.service.id}";
    const catalog = document.querySelector("[data-passport-catalog]");
    const group = (id) => catalog.querySelector('[data-passport-category="' + id + '"]');
    const product = (id) => catalog.querySelector('[data-passport-product="' + id + '"]');
    const action = (entry, attr) => {
      entry.open = true;
      const parent = entry.parentElement.closest("[data-passport-category]");
      if (parent) parent.open = true;
      entry.querySelector(":scope > div > div > [" + attr + "]").click();
    };
    const edit = (entry) => {
      action(entry, "data-passport-edit");
      return entry.querySelector(":scope > div > div > form");
    };
    const save = (form) => form.querySelector('[type="submit"]').click();
    const cancel = (form) => form.querySelector("[data-passport-create-cancel]").click();
    const field = (form, key) => form.querySelector('[data-passport-field="' + key + '"]');
    const dialog = () => document.querySelector(".mega-platform-delete-dialog[open]");
    const confirmDelete = async () => {
      const button = dialog().querySelector("[data-platform-delete-confirm]");
      button.click();
      button.click();
      const operation = megaPlatformDeletePendingV1.get(activeProjectId);
      if (!operation) throw new Error("Не запущено удаление");
      await operation.catch(() => null);
      return !dialog();
    };
    const cancelDelete = () => dialog().querySelector("[data-platform-delete-cancel]").click();
    const unaffected = group("passport-b");
    const snapshot = () => guruStorageWriteVersions.get(WORKSPACE_STORAGE_PREFIX + activeProjectId);
    const warmVersion = snapshot();
    const untouched = edit(product(productId));
    save(untouched);
    const unchangedWriteVersion = snapshot() === warmVersion;

    const draft = edit(product(productId));
    field(draft, "description").value = "Текст, который отменяется";
    field(draft, "description").dispatchEvent(new InputEvent("input", { bubbles: true }));
    field(draft, "description").dispatchEvent(new Event("change", { bubbles: true }));
    const draftOnly = !guruV189CatalogItemById(productId).description && snapshot() === warmVersion && !_guruTabDirty;
    cancel(draft);
    const productCancelled = !product(productId).querySelector("[data-passport-edit-form]") &&
      !guruV189CatalogItemById(productId).description && !_guruTabDirty;
    const categoryDraft = edit(group(categoryId));
    field(categoryDraft, "category-name").value = "Название для отмены";
    const nextDraft = edit(product(productId));
    const oneForm = catalog.querySelectorAll("[data-passport-edit-form]").length === 1 &&
      !group(categoryId).querySelector(":scope > div > div > form");
    cancel(nextDraft);
    const categoryCancelled = guruV185Registry(state).find(({ id }) => id === categoryId).name === "Лён";

    const category = edit(group(categoryId));
    field(category, "category-name").value = "Текстиль";
    save(category);
    const renamedCategory = group(categoryId).querySelector("summary strong").textContent;
    const inPlaceCategory = unaffected === group("passport-b");
    const existingRow = product(productId);
    const initialForm = edit(existingRow);
    field(initialForm, "product-name").value = "Салфетка льняная";
    field(initialForm, "description").value = "Материал — лён".repeat(50);
    save(initialForm);
    const sameProductNode = product(productId) === existingRow;
    const renamedProduct = existingRow.querySelector("summary strong").textContent;
    const secondForm = edit(product(productId));
    const durableWriteVersion = snapshot();
    field(secondForm, "description").value += " и хлопок";
    field(secondForm, "description").dispatchEvent(new InputEvent("input", { bubbles: true }));
    const pendingWriteKept = snapshot() === durableWriteVersion;
    secondForm.querySelector('[data-passport-membership="' + categoryId + '"]').checked = false;
    secondForm.querySelector('[data-passport-membership="passport-a"]').checked = true;
    save(secondForm);
    const moved = product(productId).closest("[data-passport-category]").dataset.passportCategory;
    const service = edit(product(serviceId));
    field(service, "product-name").value = "Урок керамики";
    field(service, "description").value = "Индивидуальное занятие";
    save(service);
    const serviceData = guruV189CatalogItemById(serviceId).continuum;
    const savedFormsClosed = !catalog.querySelector("[data-passport-edit-form]");

    const create = (kind, name, type, id) => {
      catalog.querySelector('[data-passport-create-open="' + kind + '"]').click();
      const form = catalog.querySelector('[data-passport-create="' + kind + '"]');
      form.elements.name.value = name;
      if (kind === "product") {
        form.elements.continuum.value = type;
        form.elements.category.value = id;
      }
      save(form);
      return (kind === "product" ? guruV189CatalogItems(state) : guruV185Registry(state)).find((row) => row.name === name).id;
    };
    guruV185Binding("passport-a", state).audiences = [{ text: "Коллекционеры" }];
    guruV185SyncPrimaryAudienceMirror(state, guruV185Registry(state));
    state.project.goalDescription = "Цель всей компании";
    const temporaryCategory = create("category", "Для удаления", "", "");
    const temporaryEdit = edit(group(temporaryCategory));
    field(temporaryEdit, "category-name").value = "На удаление после переименования";
    save(temporaryEdit);
    guruV187EnsureProductCards(state);
    const temporaryProduct = create("product", "Удаляемый товар", "pure_product", temporaryCategory);
    const temporaryService = create("product", "Удаляемая услуга", "pure_service", temporaryCategory);
    const categoryName = guruV185Registry(state).find(({ id }) => id === temporaryCategory).name;
    guruV185Binding(temporaryCategory).jtbd = "Задача только удаляемой категории";
    const strategy = { id: "delete-category-jtbd", category_id: temporaryCategory, scope: "category", field: "jtbd", value: "Категория" };
    guruV194Records(state).push(strategy);
    state.painV130 ||= {};
    state.painV130.productMaps ||= [];
    state.painV130.productMaps.push({ category_id: temporaryCategory, product: categoryName, what: "Только спрос категории",
      items: { [temporaryProduct]: { product_id: temporaryProduct, jtbd: "Спрос сохранённого товара" } } });
    state.unitV130 ||= { items: [] };
    state.unitV130.items.push({ id: "delete-category-unit", catalogKind: "direction", productKey: categoryName },
      { id: "keep-unit", product_id: temporaryService, catalogKind: "service", directionKey: categoryName, steps: { revenue: { avgCheck: "4321" } } });
    const keptServiceId = temporaryService;
    action(product(temporaryProduct), "data-passport-delete");
    const beforeCancel = state;
    cancelDelete();
    const deleteCancelled = state === beforeCancel && Boolean(guruV189CatalogItemById(temporaryProduct));

    const emptyToRemove = create("category", "Пустая для удаления", "", "");
    action(group(emptyToRemove), "data-passport-delete");
    const emptyDeleted = await confirmDelete() && !group(emptyToRemove) && !guruV185Registry(state).some(({ id }) => id === emptyToRemove);
    action(group(temporaryCategory), "data-passport-delete");
    const categoryPreview = { canConfirm: Boolean(dialog().querySelector("[data-platform-delete-confirm]")), text: dialog().textContent };
    const categoryDeleted = await confirmDelete() && !group(temporaryCategory) &&
      !guruV185Registry(state).some(({ id }) => id === temporaryCategory) &&
      state.project.targetSegment === "Коллекционеры" && state.project.goalDescription === "Цель всей компании";
    const categoryLinksRemoved = !state.project.productBindingsV185[temporaryCategory] &&
      !guruV194Records(state).some(({ id }) => id === "delete-category-jtbd") &&
      !state.unitV130.items.some(({ id }) => id === "delete-category-unit") &&
      state.painV130.productMaps.some((row) => !row.category_id && !row.what && row.items?.[temporaryProduct]?.jtbd === "Спрос сохранённого товара") &&
      state.unitV130.items.some(({ id, product_id, directionKey, steps }) =>
        id === "keep-unit" && product_id === keptServiceId && !directionKey && steps.revenue.avgCheck === "4321");
    const survivors = [temporaryProduct, temporaryService].map((id) => ({ id, categories: megaPlatformProductCategoryIds(id),
      visibleInUncategorized: product(id)?.closest("[data-passport-category]")?.dataset.passportCategory === "" }));

    const historicId = create("product", "Позиция с журналом", "pure_product", categoryId);
    (g7ReportStore(true).checkpoints ||= {})["product:" + historicId] = [{ id: "passport-g7-history", label: "Проверка сохранения" }];
    (g7ReportStore(true).checkpoints)["product:" + temporaryProduct] = [{ id: "delete-checkpoint" }];
    (g7ReportStore(true).events ||= []).push({ id: "delete-event", productId: temporaryProduct, label: "Удалить вместе с товаром" },
      { id: "keep-shared-event", calendarProductIds: [historicId, temporaryProduct], label: "Сохранить общий отчёт" });
    (guruAiStore(true).reviews ||= {})[temporaryProduct] = { at: "2026-11-27", kind: "test-review" };
    (state.gate8Forecast.byProduct ||= {})[temporaryProduct] = { goal: "Удаляемый прогноз" };
    state.gate4PaidSmmV1 = { byProduct: { [temporaryProduct]: { productId: temporaryProduct, categoryId, creativeCards: ["Старый макет"] },
      [historicId]: { productId: historicId, categoryId, creativeCards: ["Сохранённый макет"] } } };
    (state.gate4Rsya ||= {})[normalizeAspectKey(temporaryProduct)] = { groups: [
      { id: "delete-rsya-group", product_id: temporaryProduct, ads: [] },
      { id: "keep-rsya-group", product_id: historicId, ads: [{ id: "keep-rsya-ad" }] },
    ] };
    state.gate5 ||= {};
    (state.gate5.campaignRegistry ||= []).push({ id: "delete-campaign", product_id: temporaryProduct, cabinetId: "shared-number", name: "Кампания товара" },
      { id: "keep-campaign", product_id: historicId, cabinetId: "shared-number", name: "Другая кампания" });
    (state.gate5.periodSnapshots ||= []).push({ id: "delete-campaign-snapshot", campaignId: "delete-campaign", period: { start: "2026-10-01", end: "2026-10-02" } },
      { id: "keep-campaign-snapshot", product_id: historicId, campaignId: "shared-number", period: { start: "2026-10-01", end: "2026-10-02" } });
    (state.gate7Journal.tasks ||= []).push({ id: "keep-shared-task", label: "Сохранить задачу", calendarProductIds: [temporaryProduct, historicId],
      reportResultLink: { productId: temporaryProduct, campaignId: "delete-campaign", snapshotId: "delete-campaign-snapshot" } });
    const disclosureKey = "g2yp:metrika:" + temporaryProduct;
    ((state.ui ||= {}).disclosureOpenV512 ||= {})[disclosureKey] = true;
    // Commit the fixture normally so both the current record and backup can be compared.
    if (!await guruQueueWorkspaceSave({ durable: true })) throw new Error("Не удалось сохранить исходную фикстуру");
    const snapshotBefore = await guruWorkspaceIdbReadV1(activeProjectId);
    const stableWorkspace = state;
    const write = guruWorkspaceIdbWriteV1;
    const outside = JSON.parse(snapshotBefore.serialized);
    outside.updatedAt = new Date(Date.now() + 15000).toISOString();
    outside._guruTabId = "synthetic-other-tab";
    outside.project.name = "Чужая правка";
    const outsideSerialized = JSON.stringify(outside);
    await write(activeProjectId, outsideSerialized);
    guruStoredWorkspaceV1.delete(activeProjectId);
    action(product(temporaryProduct), "data-passport-delete");
    const staleTabProtected = !await confirmDelete() && dialog().textContent.includes("другой вкладке") &&
      (await guruWorkspaceIdbReadV1(activeProjectId)).serialized === outsideSerialized &&
      Boolean(guruV189CatalogItemById(temporaryProduct));
    cancelDelete();
    await write(activeProjectId, snapshotBefore.serialized);
    guruRememberStoredWorkspaceV1(activeProjectId, snapshotBefore.serialized, guruSaveMetaV1(JSON.parse(snapshotBefore.serialized)));
    const backups = [];
    let attemptedWrites = 0;
    guruWorkspaceIdbWriteV1 = (id, serialized, expected, canWrite) => {
      if (id.startsWith(STORAGE_BACKUP_PREFIX)) backups.push(id);
      if (id === activeProjectId && expected !== undefined) {
        attemptedWrites += 1;
        return Promise.reject(new Error("Синтетический отказ записи"));
      }
      return write(id, serialized, expected, canWrite);
    };
    action(product(temporaryProduct), "data-passport-delete");
    const failedToDelete = !await confirmDelete() && dialog().textContent.includes("Удаление не сохранено") &&
      state === stableWorkspace && Boolean(guruV189CatalogItemById(temporaryProduct));
    guruWorkspaceIdbWriteV1 = write;
    const storedAfterFailure = await guruWorkspaceIdbReadV1(activeProjectId);
    const backup = JSON.parse((await guruWorkspaceIdbReadV1(backups[0])).serialized);
    const recoveredOnFailure = failedToDelete && attemptedWrites === 1 && storedAfterFailure.serialized === snapshotBefore.serialized &&
      backup.project.catalogItemsV189.some(({ id }) => id === temporaryProduct) &&
      backup.gate5.campaignRegistry.some(({ id }) => id === "delete-campaign");
    if (!await confirmDelete()) throw new Error(dialog().textContent);
    const productLinksRemoved = !guruV189CatalogItemById(temporaryProduct) && !product(temporaryProduct) &&
      !g7ReportStore().checkpoints["product:" + temporaryProduct] && !state.gate8Forecast.byProduct[temporaryProduct] &&
      !guruAiStore().reviews[temporaryProduct] && !guruAiStore().passportChanges.products[temporaryProduct] &&
      !state.gate4PaidSmmV1.byProduct[temporaryProduct] && !state.gate4PaidSmmV1.byProduct[categoryId] &&
      state.gate4PaidSmmV1.byProduct[historicId].creativeCards.includes("Сохранённый макет") &&
      state.gate4Rsya[normalizeAspectKey(historicId)].groups.some((row) => row.id === "keep-rsya-group" && row.ads[0].id === "keep-rsya-ad") &&
      !state.gate5.campaignRegistry.some(({ id }) => id === "delete-campaign") &&
      !state.gate5.periodSnapshots.some(({ id }) => id === "delete-campaign-snapshot") &&
      state.gate5.periodSnapshots.some(({ id }) => id === "keep-campaign-snapshot") &&
      state.gate5.campaignRegistry.some(({ id }) => id === "keep-campaign") &&
      g7ReportStore().events.find(({ id }) => id === "keep-shared-event").calendarProductIds.join() === historicId &&
      state.gate7Journal.tasks.some((task) => task.id === "keep-shared-task" && !task.reportResultLink && task.calendarProductIds.join() === historicId) &&
      !state.ui.disclosureOpenV512[disclosureKey] &&
      !g7ReportStore().events.some(({ id }) => id === "delete-event");
    action(product(temporaryService), "data-passport-delete");
    if (!await confirmDelete()) throw new Error(dialog().textContent);
    const removedPositions = [temporaryProduct, temporaryService].every((id) => !guruV189CatalogItemById(id) &&
      !product(id) && !guruAiStore().passportChanges.products[id]);
    return { unchangedWriteVersion, draftOnly, productCancelled, categoryCancelled, oneForm, renamedCategory, inPlaceCategory,
      sameProductNode, renamedProduct, pendingWriteKept, moved, serviceData, savedFormsClosed, deleteCancelled,
      categoryPreview, categoryDeleted, categoryLinksRemoved, survivors, removedPositions, productLinksRemoved, historicId,
      emptyDeleted, recoveredOnFailure, staleTabProtected, removedCategoryId: temporaryCategory, removedProductId: temporaryProduct,
      preserved: passportPreserved() };
  })()`);
  for (const flag of ["unchangedWriteVersion", "draftOnly", "productCancelled", "categoryCancelled", "oneForm",
    "inPlaceCategory", "sameProductNode", "pendingWriteKept", "savedFormsClosed", "deleteCancelled", "categoryDeleted",
    "removedPositions", "productLinksRemoved", "categoryLinksRemoved", "emptyDeleted", "recoveredOnFailure", "staleTabProtected", "preserved"])
    assert.equal(managed[flag], true, flag + " " + JSON.stringify(managed));
  assert.equal(managed.renamedCategory, "Текстиль");
  assert.equal(managed.renamedProduct, "Салфетка льняная");
  assert.equal(managed.moved, "passport-a");
  assert.equal(managed.serviceData, "pure_service");
  assert.equal(managed.categoryPreview.canConfirm, true, managed.categoryPreview.text);
  assert.match(managed.categoryPreview.text, /Без категории/);
  assert(managed.survivors.every(({ visibleInUncategorized, categories }) => visibleInUncategorized && !categories.length));
  await waitFor('!guruPassportPendingWrites.size && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size');
  const idbSaved = await evaluate(`(async () => {
    const stored = JSON.parse((await guruWorkspaceIdbReadV1(activeProjectId)).serialized);
    const item = stored.project.catalogItemsV189.find(({ id }) => id === "${created.product.id}");
    return { text: item?.description, history: stored.gate7Journal.reportingV1.checkpoints["product:" + "${managed.historicId}"].some(({ id }) => id === "passport-g7-history") };
  })()`);
  assert.equal(idbSaved.text, "Материал — лён".repeat(50) + " и хлопок");
  assert.equal(idbSaved.history, true);
  console.log("PASS deletion across Gates, protected unrelated records, backup, single execution and failure rollback");
  await evaluate('guruFlushUiPreferenceSave({ cloud: false }); true');
  await waitFor('!guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size && !_guruTabDirty');
  await evaluate(`(() => {
    const complete = guruCompleteWorkspaceSaveJob;
    guruCompleteWorkspaceSaveJob = (id, serialized) => {
      if (!guruWorkspaceSaveJobs.get(id)?.options.durable) return complete(id, serialized);
      window.passportReleaseWrite = () => {
        guruCompleteWorkspaceSaveJob = complete;
        return complete(id, serialized);
      };
    };
    guruPassportPendingGateRefresh.delete(state);
    guruPassportFocus("description", "${created.product.id}");
    const form = document.activeElement.closest("form");
    document.activeElement.value += " после повторного открытия";
    form.querySelector('[type="submit"]').click();
    return true;
  })()`);
  await waitFor('typeof window.passportReleaseWrite === "function"');
  await evaluate('guruScheduleUiPreferenceSave(); guruFlushUiPreferenceSave({ cloud: false }); true');
  assert.deepEqual(await evaluate('[...guruPassportPendingGateRefresh.get(state)]'), ["gate-1"]);
  await evaluate(`(() => {
    showLauncher();
    window.passportReopening = openProject("${projectId}");
    return true;
  })()`);
  assert.equal(await evaluate('activeProjectId'), null);
  assert.equal(await evaluate('passportReleaseWrite(); passportReopening'), true);
  assert.equal(await evaluate(`guruV189CatalogItemById("${created.product.id}").description.endsWith("после повторного открытия")`), true);
  console.log("PASS reopen waits for the latest durable save; description invalidates Gate 1 only");
  const historicalCards = await evaluate("passportHistoricalCards");
  await evaluate(`(async () => {
    await guruFlushUiPreferenceSave({ cloud: false });
    return true;
  })()`);
  await page.call("Page.reload");
  await waitFor(`performance.timeOrigin !== ${created.timeOrigin} && document.readyState === "complete" && typeof renderProject === "function"`);
  await evaluate(`(async () => {
    rememberAccessUnlocked();
    setAccessState(true);
    bootstrapAppOnce();
    scheduleCloudSync = () => {};
    scheduleProjectsCloudSync = () => {};
    await openProject("${projectId}");
    guruNavigateToProject();
    return true;
  })()`);
  await waitFor('activeView === "project" && document.querySelector("[data-passport-catalog]")');
  const reopened = await evaluate(`(() => {
    const reports = ${JSON.stringify(historicalCards)}.every(([gateId, id, notes]) => {
      const gate = state.gates.find((entry) => entry.id === gateId);
      return (id ? gate.cards.find((card) => card.id === id) : gate)?.notes === notes;
    }) && g8CompanyStateV4().history.some(({ id, value }) => id === "passport-forecast-history" && value === 17);
    const categoryId = "${created.categoryId}";
    const emptyId = "${created.emptyId}";
    const categoryName = (id) => guruV185Registry(state).find((category) => category.id === id)?.name;
    const categoryCount = (id) => document.querySelector('[data-passport-category="' + id + '"] summary .g2u-purpose')?.textContent.trim();
    const products = [ "${created.product.id}", "${created.service.id}" ].map((id) => {
      const item = guruV194Product(id);
      return { name: item?.name, continuum: item?.continuum, categories: megaPlatformProductCategoryIds(id) };
    });
    return { id: activeProjectId, name: state.project.name, website: megaPlatformUrl("fixed", "home"),
      categories: megaPlatformProductCategoryIds("passport-product"), ids: state.project.catalogItemsV189.map(({ id }) => id),
      legacyName: state.project.productRegistryV185.find(({ id }) => id === "passport-a")?.legacyNames?.[0],
      cpa: state.project.targetCpa, date: state.project.controlFixationDate,
      strategy: guruV194Records(state).find(({ id }) => id === "passport-jtbd")?.value, reports, products,
      category: [categoryName(categoryId), categoryCount(categoryId)], empty: [categoryName(emptyId), categoryCount(emptyId)],
      forms: document.querySelectorAll("[data-passport-create]:not([hidden]), [data-passport-edit-form]").length,
      history: g7ReportCheckpoints("product:" + "${managed.historicId}").some(({ id }) => id === "passport-g7-history"),
      lastDescription: guruV189CatalogItemById("${created.product.id}").description,
      noOrphans: !JSON.stringify([state.gates, state.project, state.painV130, state.unitV130, state.gate5, state.gate7Journal, state.gate8Forecast])
        .includes("${managed.removedProductId}") &&
        !guruV185Registry(state).some(({ id }) => id === "${managed.removedCategoryId}") };
  })()`);
  assert.equal(reopened.id, projectId);
  assert.equal(reopened.name, "Студия Керамика");
  assert.equal(reopened.website, "https://studio.example.test");
  assert.deepEqual(reopened.categories, ["passport-b"]);
  assert(reopened.ids.includes("passport-product") && reopened.ids.includes("passport-other") && reopened.ids.length === 5);
  assert.deepEqual(reopened.products, [
    { name: "Салфетка льняная", continuum: "pure_product", categories: ["passport-a"] },
    { name: "Урок керамики", continuum: "pure_service", categories: [created.categoryId] },
  ]);
  assert.deepEqual(reopened.category, ["Текстиль", "2 позиции"]);
  assert.deepEqual(reopened.empty, ["Пустая категория", "0 позиций"]);
  assert.equal(reopened.forms, 0);
  assert.equal(reopened.history, true);
  assert.equal(reopened.noOrphans, true);
  assert.equal(reopened.lastDescription, "Материал — лён".repeat(50) + " и хлопок после повторного открытия");
  assert.equal(reopened.legacyName, "Чайные чашки");
  assert.equal(reopened.cpa, "1400");
  assert.equal(reopened.date, "2026-10-15");
  assert.equal(reopened.strategy, "Утверждённая стратегия");
  assert.equal(reopened.reports, true);
  console.log("PASS browser reload, original identifiers, saved categories and types, and Gate data");
  await verifySidebarNavigation();
  if (new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("window.GURU_BUILD_INFO?.version"));
}

async function verifySidebarNavigation() {
  const order = ["#switchProjectBtn", "#brandTitle", "#nowGuide", "#quickTaskBtn", "#projectBtn", "#gateNav"];
  const layout = () => evaluate(`(() => {
    const nodes = ${JSON.stringify(order)}.map((selector) => document.querySelector(selector));
    const gates = [...document.querySelectorAll("#gateNav .gate-btn[data-gate-id]")];
    return {
      documentOrder: nodes.every((node, index) => !index ||
        Boolean(nodes[index - 1].compareDocumentPosition(node) & Node.DOCUMENT_POSITION_FOLLOWING)),
      visualOrder: nodes.every((node, index) => !index ||
        nodes[index - 1].getBoundingClientRect().top < node.getBoundingClientRect().top),
      navigator: document.querySelector("#nowGuide h2")?.textContent,
      navigatorLabel: nodes[2].getAttribute("aria-label"),
      project: nodes[1].textContent,
      gates: gates.map((button) => button.dataset.gateId),
      numbers: gates.map((button) => button.textContent.trim().match(/^[0-9]+/)?.[0]),
    };
  })()`);
  await callViewport(1720);
  const desktop = await layout();
  assert.deepEqual(desktop, { documentOrder: true, visualOrder: true, navigator: "Навигатор", navigatorLabel: "Навигатор",
    project: "Студия Керамика", gates: ["gate-0", "gate-1", "gate-2", "gate-4", "gate-5", "gate-3", "gate-8", "gate-6", "gate-7"],
    numbers: ["0", "1", "2", "3", "4", "5", "6", "7", "8"] });
  await evaluate('document.getElementById("switchProjectBtn").focus(); true');
  await page.call("Input.dispatchKeyEvent", { type: "rawKeyDown", key: "Tab", code: "Tab", windowsVirtualKeyCode: 9 });
  await page.call("Input.dispatchKeyEvent", { type: "keyUp", key: "Tab", code: "Tab", windowsVirtualKeyCode: 9 });
  assert.equal(await evaluate('Boolean(document.activeElement.closest("#nowGuide"))'), true);

  await callViewport(420);
  const openDrawer = async () => {
    await evaluate('document.getElementById("sidebarToggle").click(); true');
    await waitFor('document.getElementById("sidebarToggle").getAttribute("aria-expanded") === "true" && Math.abs(document.getElementById("appSidebar").getBoundingClientRect().left) < 1');
  };
  await openDrawer();
  assert.deepEqual(await layout(), desktop);
  assert.equal(await evaluate(`(() => {
    const back = document.getElementById("switchProjectBtn").getBoundingClientRect();
    const close = document.getElementById("sidebarClose").getBoundingClientRect();
    return back.right <= close.left && close.right <= innerWidth && close.top < back.bottom && close.bottom > back.top;
  })()`), true);
  await evaluate('document.getElementById("quickTaskBtn").click(); true');
  assert.equal(await evaluate('!quickTaskComposer.hidden && document.activeElement === quickTaskInput'), true);
  await evaluate('quickTaskInput.value = "Черновик"; document.getElementById("quickTaskCloseBtn").click(); true');
  assert.equal(await evaluate('quickTaskComposer.hidden && quickTaskInput.value === ""'), true);
  await evaluate('document.querySelector("#gateNav .gate-btn[data-gate-id=gate-0]").click(); true');
  await waitFor('activeView === "gate" && activeGateId === "gate-0" && document.querySelector(".gate0-vertical")');
  assert.equal(await evaluate('document.getElementById("sidebarToggle").getAttribute("aria-expanded")'), "false");
  await openDrawer();
  await evaluate('document.getElementById("projectBtn").click(); true');
  await waitFor('activeView === "project" && document.querySelector("[data-passport-foundation]")');
  assert.equal(await evaluate('document.getElementById("sidebarToggle").getAttribute("aria-expanded")'), "false");
  await openDrawer();
  await evaluate('document.getElementById("switchProjectBtn").click(); true');
  await waitFor('!els.launcher.hidden && els.appShell.hidden');
  console.log("PASS sidebar order, Gate sequence, keyboard focus and drawer controls at 1720 and 420 px");
}

function callViewport(width) {
  return page.call("Emulation.setDeviceMetricsOverride", { width, height: 850, deviceScaleFactor: 1, mobile: false });
}


async function profileAssortment() {
  const cpu = process.env.GURU_PASSPORT_CPU === "1";
  if (cpu) {
    await page.call("Profiler.enable");
    await page.call("Profiler.start");
  }
  const result = await evaluate(`(async () => {
    const nextFrame = () => new Promise(requestAnimationFrame);
    const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
    const project = state.project;
    for (let i = 0; i < 20; i += 1) project.productRegistryV185.push({ id: "bench-c" + i, name: "Категория " + i });
    for (let i = 0; i < 200; i += 1) {
      const item = { id: "bench-p" + i, name: "Позиция " + i, continuum: "pure_product", description: "" };
      project.catalogItemsV189.push(item);
      megaPlatformSetProductCategoryIds(item.id, ["bench-c" + (i % 20)], state);
    }
    state.gates.forEach((gate) => { (gate.cards?.[0] || gate).notes = "Данные замера. ".repeat(5800); });
    const bytes = new TextEncoder().encode(JSON.stringify(state)).length;
    console.log("PROFILE STEP fixture");
    guruWorkspaceIdbMode.add(activeProjectId);
    await guruQueueWorkspaceSave({ quiet: true });
    renderProject();
    console.log("PROFILE STEP rendered");
    const group = document.querySelector('[data-passport-category="bench-c0"]');
    group.open = true;
    let editor = group.querySelector('[data-passport-product="bench-p0"]');
    editor.open = true;
    editor.querySelector("[data-passport-edit]")?.click();
    const field = document.querySelector('[data-passport-product="bench-p0"] [data-passport-field=description]');
    field.focus();
    await pause(400);
    while (guruWorkspaceSaveJobs.size || guruWorkspaceIdbWrites.size) await nextFrame();

    const metrics = {};
    const measure = (label, call) => {
      const started = performance.now();
      try { return call(); }
      finally {
        const metric = metrics[label] ||= { count: 0, ms: 0 };
        metric.count += 1;
        metric.ms += performance.now() - started;
      }
    };
    const wrap = (fn, label) => function (...args) { return measure(label, () => fn.apply(this, args)); };
    guruPassportMarkChanged = wrap(guruPassportMarkChanged, "changed");
    guruPassportRefreshCatalog = wrap(guruPassportRefreshCatalog, "catalog");
    guruPassportCatalogHtml = wrap(guruPassportCatalogHtml, "catalogHtml");
    guruV194ProductReadinessMapV1 = wrap(guruV194ProductReadinessMapV1, "productReadiness");
    guruGateReadiness = wrap(guruGateReadiness, "gateReadiness");
    guruRefreshReadiness = wrap(guruRefreshReadiness, "refreshReadiness");
    recalculateAllStatuses = wrap(recalculateAllStatuses, "allStatuses");
    recalculateStatusForCard = wrap(recalculateStatusForCard, "cardStatuses");
    guruQueueWorkspaceSave = wrap(guruQueueWorkspaceSave, "queue");
    guruCommitWorkspaceSave = wrap(guruCommitWorkspaceSave, "commit");
    guruWorkspaceIdbWriteV1 = wrap(guruWorkspaceIdbWriteV1, "idb");
    gate0RefreshStatuses = wrap(gate0RefreshStatuses, "gate0Status");
    const post = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (payload, ...args) {
      if (payload?.workspace === state) return measure("workerSnapshot", () => post.call(this, payload, ...args));
      return post.call(this, payload, ...args);
    };
    const stringify = JSON.stringify;
    JSON.stringify = (value, ...args) => value === state
      ? measure("mainStringify", () => stringify(value, ...args)) : stringify(value, ...args);
    const setItem = Storage.prototype.setItem;
    Storage.prototype.setItem = function (key, ...args) {
      if (key === WORKSPACE_STORAGE_PREFIX + activeProjectId) return measure("localWorkspace", () => setItem.call(this, key, ...args));
      if (key === WORKSPACE_IDB_MARKER_PREFIX + activeProjectId) return measure("localMarker", () => setItem.call(this, key, ...args));
      return setItem.call(this, key, ...args);
    };
    const savedAt = {};
    const remember = guruRememberStoredWorkspaceV1;
    guruRememberStoredWorkspaceV1 = (id, serialized, meta) => {
      if (serialized.includes("Факты о продукте 119.") && !savedAt.edit) savedAt.edit = performance.now();
      if (serialized.includes("Позиция замера") && !savedAt.create) savedAt.create = performance.now();
      return remember(id, serialized, meta);
    };
    const waitForWrite = async (kind) => {
      const started = performance.now();
      while (!savedAt[kind] && performance.now() - started < 45000) await nextFrame();
      if (!savedAt[kind]) throw new Error("Запись замера не подтверждена: " + kind);
    };
    const readMetrics = () => {
      const values = Object.fromEntries(Object.entries(metrics).map(([key, { count, ms }]) => [key, [count, Number(ms.toFixed(2))]]));
      for (const key of Object.keys(metrics)) delete metrics[key];
      return values;
    };
    const durations = [];
    const frames = [];
    const longTasks = [];
    const measuredAt = performance.now();
    const observer = new PerformanceObserver((list) => {
      for (const { duration, startTime } of list.getEntries()) {
        if (startTime >= measuredAt) longTasks.push({ at: startTime, ms: Math.round(duration) });
      }
    });
    observer.observe({ type: "longtask" });
    let priorFrame = performance.now();
    for (let i = 0; i < 120; i += 1) {
      const start = performance.now();
      field.value += "Факты о продукте " + i + ". ";
      field.dispatchEvent(new InputEvent("input", { bubbles: true, inputType: "insertText" }));
      durations.push(performance.now() - start);
      if (i % 3 === 2) {
        const frame = await nextFrame();
        frames.push(frame - priorFrame);
        priorFrame = frame;
      }
    }
    const duringInput = readMetrics();
    console.log("PROFILE STEP typed");
    const saveStarted = performance.now();
    const editForm = field.closest("form");
    if (editForm) editForm.querySelector('button[type="submit"]').click();
    else field.blur();
    const editDispatch = performance.now() - saveStarted;
    const editFrame = await nextFrame() - saveStarted;
    await waitForWrite("edit");
    await pause(2500);
    const editCommit = readMetrics();
    console.log("PROFILE STEP edited");
    document.querySelector('[data-passport-create-open=product]').click();
    const create = document.querySelector('[data-passport-create=product]');
    create.elements.name.value = "Позиция замера";
    create.elements.category.value = "bench-c0";
    const createStarted = performance.now();
    create.querySelector('button[type="submit"]').click();
    const createDispatch = performance.now() - createStarted;
    const createFrame = await nextFrame() - createStarted;
    await waitForWrite("create");
    await pause(2500);
    const createCommit = readMetrics();
    const target = document.querySelector('[data-passport-category="bench-c0"]');
    target.open = true;
    const deleteStarted = performance.now();
    target.querySelector("[data-passport-delete]").click();
    const previewMs = performance.now() - deleteStarted;
    const deleteConfirmed = performance.now();
    document.querySelector("[data-platform-delete-confirm]").click();
    const committed = await megaPlatformDeletePendingV1.get(activeProjectId);
    const deleteMs = performance.now() - deleteConfirmed;
    const productCount = state.project.catalogItemsV189.length;
    const uncategorizedCount = productCount - state.project.catalogItemsV189.filter((item) =>
      megaPlatformProductCategoryIds(item).length).length;
    if (!committed || productCount !== 203 || uncategorizedCount !== 11 ||
        document.querySelector('[data-passport-category="bench-c0"]'))
      throw new Error("Не подтверждено удаление большой категории с сохранением позиций");
    const progressStarted = performance.now();
    while (guruPassportPendingGateRefresh.get(state)?.size && performance.now() - progressStarted < 15000) await nextFrame();
    const pendingGates = guruPassportPendingGateRefresh.get(state)?.size || 0;
    if (pendingGates) throw new Error("Не обновился прогресс Gate");
    const progressMs = performance.now() - progressStarted;
    const phases = ({ at, ms }) => ({ phase: at < saveStarted ? "input" : at < createStarted ? "edit" :
      at < deleteStarted ? "create" : "delete", ms });
    observer.disconnect();
    const percentile = (values, p) => Number(values.sort((a, b) => a-b)[Math.ceil(values.length * p) - 1].toFixed(2));
    return { bytes, categories: 22, products: 202, characters: field.value.length, inputP95: percentile(durations, .95),
      frameP95: percentile(frames, .95), inputMax: percentile(durations, 1),
      editDispatch: +editDispatch.toFixed(2), editFrame: +editFrame.toFixed(2),
      createDispatch: +createDispatch.toFixed(2), createFrame: +createFrame.toFixed(2),
      editDurable: +(savedAt.edit - saveStarted).toFixed(2), createDurable: +(savedAt.create - createStarted).toFixed(2),
      duringInput, editCommit, createCommit, longTasks: longTasks.map(phases),
      deletion: { previewMs: +previewMs.toFixed(2), commitMs: +deleteMs.toFixed(2), progressMs: +progressMs.toFixed(2),
        productCount, uncategorizedCount, pendingGates } };
  })()`);
  console.log("PASSPORT PROFILE " + JSON.stringify(result));
  if (cpu) {
    const { profile } = await page.call("Profiler.stop");
    const parents = new Map(profile.nodes.flatMap((node) => (node.children || []).map((id) => [id, node])));
    const nodes = new Map(profile.nodes.map((node) => [node.id, node]));
    const stacks = new Map();
    for (const [index, id] of profile.samples.entries()) {
      const stack = [];
      for (let node = nodes.get(id); node && stack.length < 12; node = parents.get(node.id))
        stack.push(node.callFrame.functionName || "anonymous@" + node.callFrame.lineNumber);
      if (stack[0] === "(idle)") continue;
      const key = stack.join(" ← ");
      stacks.set(key, (stacks.get(key) || 0) + profile.timeDeltas[index]);
    }
    console.log([...stacks.entries()].sort((a, b) => b[1] - a[1]).slice(0, 12));
  }
}

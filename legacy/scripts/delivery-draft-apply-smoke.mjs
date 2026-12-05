import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

const browserRun = process.env.GURU_DELIVERY_DRAFT_BROWSER === "1";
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


async function browserTest() {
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
  const run = (fn, ...args) => evaluate("(" + fn.toString() + ")(..." + JSON.stringify(args) + ")");
  const waitFor = async expression => {
    for (let attempt = 0; attempt < 160; attempt += 1) {
      if (await evaluate("Boolean(" + expression + ")")) return;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    throw Error("Timed out: " + expression);
  };
  const query = selector => "document.querySelector(" + JSON.stringify(selector) + ")";
  const article = id => 'article[data-card="' + id + '"]';
  const click = selector => evaluate(query(selector) + ".click(); true");
  const pointerClick = async selector => {
    const point = await run(async selector => {
      const element = document.querySelector(selector);
      if (!element) throw Error("Missing control " + selector);
      element.scrollIntoView({ block: "center", behavior: "instant" });
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      const rect = element.getBoundingClientRect(), x = rect.x + rect.width / 2, y = rect.y + rect.height / 2;
      if (!element.contains(document.elementFromPoint(x, y))) throw Error("Covered control " + selector);
      return { x, y };
    }, selector);
    for (const type of ["mousePressed", "mouseReleased"])
      await page.call("Input.dispatchMouseEvent", { type, button: "left", clickCount: 1, ...point });
  };
  const openCard = async (id, condition) => {
    await run(id => { openAuditPageCard(id); return true; }, id);
    await waitFor(condition || query(article(id) + " .g1-card-body"));
  };
  const mockRequest = () => {
    window.deliveryErrors = [];
    window.deliveryCalls = [];
    addEventListener("error", event => deliveryErrors.push(event.message));
    addEventListener("unhandledrejection", event => deliveryErrors.push(String(event.reason)));
    const nativeFetch = fetch.bind(window);
    window.fetch = (input, init) => {
      const url = new URL(input?.url || input, location.href);
      if (url.origin !== location.origin || url.pathname.startsWith("/api/")) throw Error("Unexpected external request");
      if (url.pathname !== "/__guru-gpt-fill") return nativeFetch(input, init);
      if (init?.method !== "POST") return Promise.resolve(Response.json({ known: false }));
      const body = JSON.parse(init.body);
      if (body.phase !== "draft") throw Error("Unexpected phase");
      deliveryCalls.push(body);
      const fields = body.targets.map((field, index) => ({
        id: field.id,
        value: field.id.endsWith(":title") ? field.current
          : field.id.endsWith(":deliveryFormats") ? "Самовывоз и доставка курьером" : "Подтверждённые сведения " + (index + 1),
        needs_confirmation: field.id.endsWith(":title"),
      }));
      return Promise.resolve(Response.json({ ok: true, mode: body.mode, profile: body.profile, fields, questions: [] }));
    };
  };
  const openTab = async () => {
    const { targetId } = await browser.call("Target.createTarget", { url: "about:blank", browserContextId });
    const tabs = await (await fetch(debugUrl + "/json")).json();
    page = new Cdp(tabs.find(tab => tab.id === targetId).webSocketDebuggerUrl);
    await page.call("Page.enable");
    await page.call("Runtime.enable");
    await page.call("Page.bringToFront");
    await page.call("Emulation.setDeviceMetricsOverride", { width: 1510, height: 1000, deviceScaleFactor: 1, mobile: false });
    await page.call("Page.addScriptToEvaluateOnNewDocument", { source: "(" + mockRequest.toString() + ")()" });
    await page.call("Page.navigate", { url: appUrl });
    await waitFor("document.readyState === 'complete' && typeof guruGptCardOpen === 'function'");
    await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
  };
  const model = '[data-delivery-model-v1]';
  const panel = "#guruGptCard";
  const apply = "[data-gpt-draft-apply-v3]";
  const bar = '[data-card="card-28"] .guru-gpt-card-bar';
  const opener = '[data-gpt-card-open="delivery_page"]';
  const value = 'findCard("card-28").pageRows[0].contextFields.deliveryFormats';
  const visibleHead = '.route-card-head > .status-pill';
  try {
    await openTab();
    await run(() => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      const meta = { id: "delivery-draft-synthetic", name: "Доставка, тест", lifecycleStatus: "active" };
      projects = [meta]; activeProjectId = meta.id; state = createFreshWorkspace(meta);
      megaPlatformSetUrl("fixed", "home", "https://delivery.example.test/", state);
      megaPlatformSetUrl("fixed", "delivery", "https://delivery.example.test/delivery", state);
      const platform = findCard("card-7").megaMarketing.platformV2;
      Object.assign(platform, { legalProcessesPersonalDataV1: false, legalAudienceV1: "b2c", legalSaleTypeV1: "shipped_goods", legalDistanceGoodsV1: true });
      const card = findCard("card-28"), row = card.pageRows[0];
      Object.assign(row, { title: "Сохранённый SEO", description: "Сохранённое SEO-описание", h1: "Доставка и гарантии" });
      Object.assign(row.contextFields, { deliveryFormats: "Старый самовывоз", delivery_service__proof: "Старая проверка", custom: "Сохранить" });
      prepareSystemCards(state); saveProjects();
      els.launcher.hidden = true; els.appShell.hidden = false;
      activeView = "gate"; activeGateId = "gate-1"; nowGuideMarkWorkspaceChanged(); renderGate();
      return true;
    });
    await openCard("card-28", query(bar + " " + opener));
    const initialStatus = await evaluate('findCard("card-28").status');
    await click(bar + " " + opener);
    await waitFor("deliveryCalls.length === 1 && !guruGptCardState.busy");
    await click(bar + " [data-gpt-draft-details-v3]");
    const beforeApply = await evaluate(value);
    await pointerClick(panel + " " + apply);
    await waitFor("!guruGptCardState.busy");
    const afterApply = await evaluate(value);
    await click(bar + " " + opener);
    await waitFor("!guruGptCardState.busy");
    const already = await evaluate(`({button:${query(panel + " " + apply)}?.textContent, disabled:${query(panel + " " + apply)}?.disabled,
      message:guruGptCardState.message, calls:deliveryCalls.length, errors:deliveryErrors})`);
    assert.equal(beforeApply, "Старый самовывоз");
    assert.equal(afterApply, "Самовывоз и доставка курьером");
    assert.equal(initialStatus, "in_progress", "SEO alone does not complete the audit");
    assert.equal(already.calls, 1);
    assert.equal(already.button, undefined, "no apparent Apply after bulk application");
    const status = () => evaluate(`([findCard("card-28").status, ${query(article("card-28") + " " + visibleHead)}?.textContent.trim(),
      nowGuideGate1Assessment({kind:"card",id:"card-28"}).status])`);
    assert.deepEqual(await status(), ["ready", "Готово", "ready"]);
    assert.match(await evaluate(query(panel + " [data-gpt-draft-apply-state]") + ".textContent"), /Подтвердите предложения/);
    assert.match(await evaluate(query(bar + " .guru-gpt-apply-notice") + ".textContent"), /Применено полей/);
    assert.deepEqual(await evaluate(`[...${query(model)}.querySelectorAll("[data-delivery-content-status]")].map(node => node.textContent.trim())`), Array(6).fill("Готово"));
    const decision = '[data-g1-site-audit-decisions-v631="card-28"] [data-g1-site-audit-decision-v631="implemented"]';
    await click(panel + " [data-gpt-card-close]");
    const unchangedTitle = '[data-gpt-draft-keep-v3="data-gate1-page-field:title"]';
    await click(article("card-28") + " " + unchangedTitle);
    assert(await evaluate("guruGptCardReview(guruGptCardState.productId).items.find(item => item.key === 'title').confirmedByUser"));
    assert.match(await evaluate(query(bar + " [data-gpt-draft-apply-state]") + ".textContent"), /Черновик обработан/);
    await click(bar + " [data-gpt-draft-undo-v3]");
    assert.equal(await evaluate(value), beforeApply);
    assert(await evaluate("guruGptCardReview(guruGptCardState.productId).items.find(item => item.key === 'title').needs_confirmation"));
    assert.deepEqual(await status(), ["in_progress", "В работе", "in_progress"]);
    await click(decision);
    assert.deepEqual(await status(), ["ready", "Готово", "ready"]);
    assert.match(await evaluate(query(article("card-28") + " [data-delivery-audit-summary]") + ".textContent"), /по отметке «Реализовано»/);
    await click(decision);
    assert.deepEqual(await status(), ["in_progress", "В работе", "in_progress"]);

    // Open another assistant, then use the original bar in one click.
    await openCard("card-legal-offer", query(article("card-legal-offer") + " [data-gpt-card-open=offer]"));
    await click(article("card-legal-offer") + " [data-gpt-card-open=offer]");
    await waitFor("deliveryCalls.length === 2 && !guruGptCardState.busy");
    await waitFor(query(bar + " " + apply));
    await click(bar + " " + apply);
    assert.equal(await evaluate(value), afterApply);
    assert.equal(await evaluate("deliveryCalls.length"), 2, "the saved draft does not trigger generation when applying from another card");
    assert.notEqual(await evaluate("findCard('card-legal-offer').pageRows[0].h1"), "Подтверждённые сведения 1");
    assert(await evaluate("g2LegalAiPayload().pages.some(page => page.id === 'card-28' && page.sources.some(source => source.text === 'Самовывоз и доставка курьером'))"));
    assert.equal(await evaluate("g2LegalVerdict(G2L_ITEMS.find(item => item.id === 'legal_delivery')).ready"), false, "publishing checks remain separate");

    // Undo preserves a field edited later and still restores the other fields.
    const field = model + ' [data-page-context-key="deliveryFormats"]';
    await run(selector => {
      const control = document.querySelector(selector);
      control.value = "Ручная правка после применения";
      control.dispatchEvent(new Event("input", { bubbles: true }));
      return true;
    }, field);
    await click(bar + " [data-gpt-draft-undo-v3]");
    assert.equal(await evaluate(value), "Ручная правка после применения");
    assert.deepEqual(await status(), ["in_progress", "В работе", "in_progress"]);
    assert.match(await evaluate(query(bar + " .guru-gpt-apply-notice") + ".textContent"), /Последующие изменения сохранены/);

    // Reopening an existing draft from an older build uses the saved version and skips the independent changes.
    await evaluate(`guruGptCardReview(guruGptCardState.productId).draftEngine = "old-installed-build"; flashSaving(); true`);
    await waitFor("!_saveTimer && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size");
    assert.deepEqual(await evaluate("deliveryErrors"), []);
    page.close();
    await openTab();
    await run(async () => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      await openProject("delivery-draft-synthetic");
      guruNavigateToGate("gate-1");
      return true;
    });
    await waitFor("guruRenderedGateId === 'gate-1'");
    await openCard("card-28", query(bar + " " + opener));
    assert.equal(await evaluate(value), "Ручная правка после применения");
    assert.equal(await evaluate("findCard('card-28').pageRows[0].contextFields.delivery_service__proof"), "Старая проверка");
    await click(bar + " " + opener);
    await waitFor("!guruGptCardState.busy");
    assert.equal(await evaluate("deliveryCalls.length"), 0, "persisted draft reused across builds");
    assert.deepEqual(await evaluate("deliveryErrors"), []);
    console.log("PASS delivery draft: real panel click, toolbar across profiles, no-op state, protected undo, status, shared legal sources and durable reopen");
    if (new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("window.GURU_BUILD_INFO.version"));
  } finally {
    page?.close();
    await browser.call("Target.disposeBrowserContext", { browserContextId });
    browser.close();
  }
}
if (browserRun) await browserTest();
else {
  const client = readFileSync("gpt-card.js", "utf8");
  const model = client.slice(client.indexOf("function guruGptDraftTextV3"), client.indexOf("// «Свой вариант»"));
  const fields = [{ id: "unchanged", value: "строка\r\nдве" }, { id: "changed", value: "строка\r\nдве" },
    { id: "conflict", value: "ручная правка" }];
  const review = { draftFingerprint: "present", items: [
    { id: "unchanged", value: "строка\nдве", current: "строка\nдве" },
    { id: "changed", value: "новый текст", current: "строка\nдве" },
    { id: "conflict", value: "предложение", current: "старый текст" },
  ] };
  const scope = { guruGptCardArticle: () => null, guruGptCardReview: () => review, guruGptCardTargets: () => fields,
    guruGptCardFingerprint: () => "present", guruGptCardSubject: () => ({}) };
  const stats = runInNewContext(model + "\nguruGptDraftStatsV3({productId:'fixture'});", scope);
  assert.deepEqual(Array.from(stats.ready, item => item.id), ["changed"]);
  assert.deepEqual(Array.from(stats.conflicts, item => item.id), ["conflict"]);
  assert.match(scope.guruGptDraftActionHtmlV3(stats), /Применить \(1\)/);
  review.items[1].applied = true;
  const current = scope.guruGptDraftStatsV3({ productId: "fixture" });
  assert.doesNotMatch(scope.guruGptDraftActionHtmlV3(current), /<button/);
  assert.match(scope.guruGptDraftActionHtmlV3(current), /Обновите черновик/);
  console.log("PASS draft counts: no-op and conflicting fields excluded, CRLF equivalent, explicit action state");
}

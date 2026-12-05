import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

function nodeTest() {
  const code = readFileSync(new URL("../app.js", import.meta.url), "utf8");
  const start = code.indexOf("function gate1SyncMountedAccordionV302(");
  const end = code.indexOf("function gate1MountAccordionBodyV302(", start);
  assert(start >= 0 && end > start);
  const field = {};
  const document = { activeElement: field };
  const label = {};
  const button = {
    focus(options) {
      assert.equal(options.preventScroll, true);
      document.activeElement = this;
    },
    setAttribute(name, value) { this[name] = value; },
    querySelector() { return label; },
  };
  const container = { classList: { toggle(name, open) { this[name] = open; } } };
  const body = { hidden: false, contains(node) { return node === field; } };
  const sync = runInNewContext(code.slice(start, end) + "\ngate1SyncMountedAccordionV302", { document });
  sync(button, container, body, false, "card");
  assert.equal(document.activeElement, button);
  assert.equal(body.hidden, true);
  assert.equal(container.classList["is-open"], false);
  assert.equal(button["aria-expanded"], "false");
  sync(button, container, body, true, "card");
  assert.equal(document.activeElement, button);
  assert.equal(body.hidden, false);
  assert.equal(button["aria-expanded"], "true");
  assert.equal(container.classList["is-open"], true);
  assert.equal(label.textContent, "Свернуть");
  console.log("PASS Gate 1 mounted disclosure visibility, focus and state");
}

class Cdp {
  constructor(url) {
    this.socket = new WebSocket(url);
    this.id = 0;
    this.tasks = new Map();
    this.ready = new Promise((resolve, reject) => {
      this.socket.addEventListener("open", resolve, { once: true });
      this.socket.addEventListener("error", reject, { once: true });
    });
    this.socket.addEventListener("message", event => {
      const message = JSON.parse(event.data);
      const task = this.tasks.get(message.id);
      if (!task) return;
      this.tasks.delete(message.id);
      message.error ? task.reject(new Error(message.error.message)) : task.resolve(message.result);
    });
  }

  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      const id = ++this.id;
      this.tasks.set(id, { resolve, reject });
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
  const viewport = width => page.call("Emulation.setDeviceMetricsOverride", {
    width, height: 1000, deviceScaleFactor: 1, mobile: false,
  });
  async function openTab() {
    const { targetId } = await browser.call("Target.createTarget", { url: "about:blank", browserContextId });
    const tabs = await (await fetch(debugUrl + "/json")).json();
    page = new Cdp(tabs.find(tab => tab.id === targetId).webSocketDebuggerUrl);
    await page.call("Page.enable");
    await page.call("Runtime.enable");
    await viewport(1440);
    await page.call("Page.addScriptToEvaluateOnNewDocument", { source: `
      window.disclosureErrors = [];
      addEventListener("error", event => disclosureErrors.push(event.message));
      addEventListener("unhandledrejection", event => disclosureErrors.push(String(event.reason)));
      const actualFetch = fetch.bind(window);
      window.fetch = (input, init) => {
        const url = new URL(input?.url || input, location.href);
        if (url.origin !== location.origin || url.pathname.startsWith("/api/") || url.pathname === "/__guru-gpt-fill")
          throw Error("Unexpected request " + url.pathname);
        return actualFetch(input, init);
      };
    ` });
    await page.call("Page.navigate", { url: appUrl });
    await waitFor('document.readyState === "complete" && typeof guruUnifyPageCardHeadingV527 === "function"');
    await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
  }
  const ids = ["card-legal-offer", "card-37", "card-29", "card-28"];
  const selector = id => '.g1-card[data-card="' + id + '"]';
  const header = id => selector(id) + " > .g1-card-header";
  const keyPress = async (key, code, keyCode) => {
    const params = { key, code, windowsVirtualKeyCode: keyCode };
    await page.call("Input.dispatchKeyEvent", { type: "keyDown", ...params, text: key === "Enter" ? "\r" : key });
    await page.call("Input.dispatchKeyEvent", { type: "keyUp", ...params });
  };
  const measure = query => run(async query => {
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    const button = document.querySelector(query);
    const title = button.querySelector(".g1-card-title");
    const body = button.parentElement.querySelector(":scope > .g1-card-body");
    const arrow = button.querySelector(".g1-section-toggle");
    return {
      sameNode: button === window.disclosureHeader,
      focus: button === document.activeElement,
      expanded: button.getAttribute("aria-expanded"),
      headingTop: title.getBoundingClientRect().top,
      headingLeft: title.getBoundingClientRect().left,
      headingOffset: title.getBoundingClientRect().top - button.parentElement.getBoundingClientRect().top,
      title: title.textContent.trim(),
      status: button.querySelector(".status-pill").textContent.trim(),
      chevron: arrow && getComputedStyle(arrow, "::before").transform,
      bodyVisible: Boolean(body?.getClientRects().length),
      linked: Boolean(body && document.getElementById(button.getAttribute("aria-controls")) === body),
      innerTitleVisible: Boolean(body?.querySelector(".route-card-head input[readonly]")?.getClientRects().length),
      innerStatusVisible: Boolean(body?.querySelector(".route-card-head > .status-pill")?.getClientRects().length),
      aiVisible: Boolean(body?.querySelector("[data-gpt-card-open]")?.getClientRects().length),
      contentOverflows: button.scrollWidth > button.clientWidth + 1,
    };
  }, query);
  try {
    await openTab();
    const snapshot = await run(ids => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      const meta = { id: "gate1-disclosure-test", name: "Тест раскрытия", lifecycleStatus: "active" };
      projects = [meta]; activeProjectId = meta.id; state = createFreshWorkspace(meta);
      for (const key of ["home", "offer", "data_consent", "privacy", "delivery"])
        megaPlatformSetUrl("fixed", key, "https://disclosure.example.test/" + key, state);
      Object.assign(findCard("card-7").megaMarketing.platformV2, {
        legalProcessesPersonalDataV1: true, legalAudienceV1: "b2c",
        legalSaleTypeV1: "shipped_goods", legalDistanceGoodsV1: true,
      });
      prepareSystemCards(state);
      findCard("card-legal-offer").pageRows[0].h1 = "Сохранённая оферта";
      findCard("card-37").pageRows[0].h1 = "Сохранённое согласие";
      saveProjects(); flashSaving();
      const accordion = getGate1AccordionState();
      for (const id of ids) accordion.cards[id] = false;
      accordion.subblocks.site_audit = true;
      accordion.subblocks[gate1SeoAccordionKeyV300("site-structure-audit")] = true;
      guruGateScopeOpenStateV526("gate-1").company = true;
      els.launcher.hidden = true; els.appShell.hidden = false;
      activeView = "gate"; activeGateId = "gate-1";
      nowGuideMarkWorkspaceChanged(); renderGate();
      return ids.map(id => findCard(id).pageRows[0].id);
    }, ids);
    for (const [id, width] of ids.map((id, index) => [id, index % 2 ? 420 : 1440])) {
      await viewport(width);
      const query = header(id);
      await waitFor("document.querySelector(" + JSON.stringify(query) + ")?.getClientRects().length");
      const point = await run(async query => {
        const button = document.querySelector(query);
        window.disclosureHeader = button;
        button.scrollIntoView({ block: "center", behavior: "instant" });
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        const { x, y, width, height } = button.getBoundingClientRect();
        return { x: x + width / 2, y: y + height / 2 };
      }, query);
      const before = await measure(query);
      assert.equal(before.expanded, "false", id);
      assert.equal(before.bodyVisible, false, id);
      for (const type of ["mousePressed", "mouseReleased"])
        await page.call("Input.dispatchMouseEvent", { type, button: "left", clickCount: 1, ...point });
      const open = await measure(query);
      assert(open.sameNode && open.bodyVisible && open.linked && open.aiVisible && open.focus, JSON.stringify({ id, open }));
      assert.equal(open.expanded, "true", id);
      assert(!open.innerTitleVisible && !open.innerStatusVisible && !open.contentOverflows, JSON.stringify({ id, open }));
      assert.equal(open.title, before.title);
      assert.equal(open.status, before.status);
      assert.equal(open.headingOffset, before.headingOffset);
      assert.equal(open.headingTop, before.headingTop);
      assert.equal(open.headingLeft, before.headingLeft);
      assert.notEqual(open.chevron, before.chevron);
      await keyPress("Enter", "Enter", 13);
      const closed = await measure(query);
      assert(closed.sameNode && closed.focus && !closed.bodyVisible && !closed.aiVisible, JSON.stringify({ id, closed }));
      assert.equal(closed.expanded, "false", id);
      assert.equal(closed.headingTop, before.headingTop);
      await keyPress(" ", "Space", 32);
      const reopened = await measure(query);
      assert(reopened.sameNode && reopened.focus && reopened.bodyVisible, JSON.stringify({ id, reopened }));
      await keyPress(" ", "Space", 32);
    }
    await viewport(1440);
    const guide = await run(() => {
      const id = "card-legal-returns";
      const button = document.querySelector('[data-card="' + id + '"] > .g1-card-header');
      const cold = !button.parentElement.querySelector(".g1-card-body");
      const opened = nowGuideGate1Reveal({ kind: "card", id });
      const body = button.parentElement.querySelector(".g1-card-body");
      const linked = button.getAttribute("aria-controls") === body?.id && body.getClientRects().length > 0;
      button.click();
      return { cold, opened, linked, closed: body?.hidden && button.getAttribute("aria-expanded") === "false" };
    });
    assert.deepEqual(guide, { cold: true, opened: true, linked: true, closed: true });
    await run(() => openAuditPageCard("card-37"));
    await waitFor('document.querySelector(\'[data-card="card-37"] .g1-card-header[aria-expanded="true"]\')');
    const productGuide = await run(() => {
      const productId = "disclosure-product";
      guruV189CatalogItems(state).push({ id: productId, name: "Учебный товар", continuum: "pure_product" });
      const category = guruV189CreateCategory("Учебная категория", state);
      megaPlatformSetProductCategoryIds(productId, [category.id], state);
      state.project.gate0ScopeUiV194 = { selectedCategoryId: category.id, selectedProductId: productId };
      const row = findCard("card-24").pageRows[0];
      row.catalogItemIdV189 = productId;
      row.name = "Учебный товар";
      guruGateScopeOpenStateV526("gate-1").product = true;
      const context = gate1LandingViewV234(state.gates.find(gate => gate.id === "gate-1"), state);
      context.view.cards["card-24"] = false;
      guruInvalidateGateViewCache(); renderGate();
      const selector = '[data-card="card-24"] > [data-gate1-toggle-card]';
      const button = document.querySelector(selector);
      const cool = button?.getAttribute("aria-expanded") === "false";
      const opened = nowGuideGate1Reveal({ kind: "product-card-section", section: "hero", id: "card-24" });
      const panel = button.parentElement.querySelector(".g1-card-body");
      const revealed = Boolean(panel?.querySelector('[data-goat-product-section-card-v514="hero"]')?.open);
      button.click();
      const closed = panel.hidden && button.getAttribute("aria-expanded") === "false";
      guruInvalidateGateViewCache(); renderGate();
      const stillClosed = document.querySelector(selector)?.getAttribute("aria-expanded") === "false";
      return { cool, opened, revealed, closed, stillClosed };
    });
    assert.deepEqual(productGuide, { cool: true, opened: true, revealed: true, closed: true, stillClosed: true });
    await run(() => openAuditPageCard("card-37"));
    const edit = await run(() => {
      const control = document.querySelector('[data-card="card-37"] .g1-page-usage select');
      const url = document.querySelector('[data-card="card-37"] .route-top-grid .mega-platform-source-value')?.textContent.trim();
      const visible = Boolean(control?.getClientRects().length);
      control.value = "not_needed";
      control.dispatchEvent(new Event("change", { bubbles: true }));
      return { visible, url, usage: findCard("card-37").pageRows[0].pageNeeded };
    });
    assert.deepEqual(edit, { visible: true, url: "https://disclosure.example.test/data_consent", usage: "not_needed" });
    await waitFor("!_saveTimer && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size");
    assert.deepEqual(await evaluate("disclosureErrors"), []);
    page.close();
    await openTab();
    const saved = await run(async ids => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      await openProject("gate1-disclosure-test");
      const rows = ids.map(id => findCard(id).pageRows[0]);
      return { ids: rows.map(row => row.id), offer: rows[0].h1, consent: rows[1].h1, usage: rows[1].pageNeeded };
    }, ids);
    assert.deepEqual(saved, { ids: snapshot, offer: "Сохранённая оферта", consent: "Сохранённое согласие", usage: "not_needed" });
    assert.deepEqual(await evaluate("disclosureErrors"), []);
    console.log("PASS Gate 1 stable heading, mouse and keyboard, 1440/420 px, lazy guide reveal, AI controls, URL, usage and durable records");
    if (new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("window.GURU_BUILD_INFO.version"));
  } finally {
    page?.close();
    await browser.call("Target.disposeBrowserContext", { browserContextId }).catch(() => {});
    browser.close();
  }
}

if (process.env.GURU_GATE_STABLE_DISCLOSURE_BROWSER === "1") await browserTest();
else nodeTest();

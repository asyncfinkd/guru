import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";

const { cookieSignals, diagnose, replayTildaConsent } = createRequire(import.meta.url)("../site-check.cjs");
const publishedHtml = `<html><div class="t-rec" data-record-type="972">
  <button class="t972__accept-btn">Принять</button><button class="t972__reject-btn">Отклонить</button>
  <button class="t972__settings-btn">Настроить</button></div>
  <a href="#opencookiebanner">Настройки cookie</a>
  <script data-tilda-cookie-type="analytics" data-src="https://mc.yandex.ru/metrika/tag.js"></script>
  <script src="https://vk.com/js/api/openapi.js"></script>
  <template><div class="t-rec" data-record-type="657"></div></template>
  <script>var text = '<div class="t-rec" data-record-type="887"></div>';</script>
</html>`;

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
  const cdpUrl = "http://127.0.0.1:" + process.env.GURU_CHROME_DEBUG_PORT;
  const browser = new Cdp((await (await fetch(cdpUrl + "/json/version")).json()).webSocketDebuggerUrl);
  const { browserContextId } = await browser.call("Target.createBrowserContext");
  let page;
  const run = async expression => {
    const result = await page.call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description || result.exceptionDetails.text);
    return result.result.value;
  };
  const call = (fn, ...args) => run("(" + fn.toString() + ")(..." + JSON.stringify(args) + ")");
  async function waitFor(expression) {
    for (let count = 0; count < 180; count++) {
      if (await run("Boolean(" + expression + ")")) return;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    const context = await run('({ gate: typeof activeGateId === "string" ? activeGateId : "", active: document.activeElement?.outerHTML.slice(0, 170), rendered: typeof guruRenderedGateId === "undefined" ? "" : guruRenderedGateId, errors: window.cookieTestErrors })');
    throw new Error("Timed out: " + expression + " " + JSON.stringify(context));
  }
  const viewport = width => page.call("Emulation.setDeviceMetricsOverride", {
    width, height: 1000, deviceScaleFactor: 1, mobile: false,
  });
  async function openTab() {
    const { targetId } = await browser.call("Target.createTarget", { url: "about:blank", browserContextId });
    const tabs = await (await fetch(cdpUrl + "/json")).json();
    page = new Cdp(tabs.find(tab => tab.id === targetId).webSocketDebuggerUrl);
    await page.call("Page.enable");
    await page.call("Runtime.enable");
    await page.call("Page.bringToFront");
    await viewport(1440);
    await page.call("Page.addScriptToEvaluateOnNewDocument", { source: `
      window.cookieTestCalls = [];
      window.cookieScanCalls = [];
      window.cookieTestErrors = [];
      window.cookieClipboard = "";
      addEventListener("error", event => cookieTestErrors.push(event.message));
      addEventListener("unhandledrejection", event => cookieTestErrors.push(String(event.reason)));
      if (navigator.clipboard) navigator.clipboard.writeText = async value => { cookieClipboard = value; };
      const originalFetch = fetch.bind(window);
      window.fetch = (input, init) => {
        const url = new URL(input?.url || input, location.href);
        if (url.origin === location.origin && url.pathname === "/api/gpt" && url.searchParams.get("mode") === "site-check") {
          const body = JSON.parse(init.body);
          cookieScanCalls.push(body);
          const signals = ${JSON.stringify({ ...cookieSignals(publishedHtml),
            runtime: { accept: true, reject: true, reopen: null, persists: true, deferred: false } })};
          const onlyNotice = body.urls[0].endsWith("/notice");
          if (onlyNotice) { signals.banners = ["T886"]; signals.actions = []; }
          return Promise.resolve(Response.json({ version: 1, projectId: body.projectId,
            pages: body.urls.map((input, i) => ({ input,
              url: input.endsWith("/privacy") ? "https://cookie.example.test/login" : input,
              available: !input.endsWith("/cookie-policy"), facts: i === 0 ? { tildaProjectId: "12345", cookie: signals } : {} })) }));
        }
        if (url.origin !== location.origin || url.pathname.startsWith("/api/")) throw Error("Unexpected external request");
        if (url.pathname !== "/__guru-gpt-fill") return originalFetch(input, init);
        if (init?.method !== "POST") return Promise.resolve(Response.json({ known: false }));
        const body = JSON.parse(init.body);
        cookieTestCalls.push(body);
        return Promise.resolve(Response.json({ ok: true, mode: body.mode, profile: body.profile,
          questions: [], fields: body.targets.map(field => ({ id: field.id,
            value: field.id.endsWith("_intro") ? "Текст баннера из проверочного ИИ" : field.current,
            proposal: field.id.endsWith("_intro"), needs_confirmation: field.id.endsWith("_intro"), basis: "Описание доступных действий" })) }));
      };
    ` });
    await page.call("Page.navigate", { url: appUrl });
    await waitFor("document.readyState === 'complete' && typeof guruGptCardOpen === 'function'");
    await run("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
  }
  const query = selector => "document.querySelector(" + JSON.stringify(selector) + ")";
  const card = '[data-card="card-35"]';
  const click = selector => run(query(selector) + ".click(); true");
  const pointerClick = async selector => {
    const point = await call(async selector => {
      const node = document.querySelector(selector);
      if (!node) throw Error("Missing control " + selector);
      node.scrollIntoView({ block: "center", behavior: "instant" });
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      const rect = [...node.getClientRects()].find(({ width, height }) => width && height);
      if (!rect) throw Error("Control is hidden: " + selector);
      const x = rect.left + rect.width / 2, y = rect.top + rect.height / 2;
      const hit = document.elementFromPoint(x, y);
      if (!node.contains(hit)) throw Error("Control is obscured: " + selector + " " + hit?.outerHTML.slice(0, 160));
      return { x, y };
    }, selector);
    for (const type of ["mousePressed", "mouseReleased"])
      await page.call("Input.dispatchMouseEvent", { type, button: "left", clickCount: 1, ...point });
  };
  try {
    await openTab();
    await call(() => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      const meta = { id: "cookie-audit-synthetic", name: "Тест Cookie-баннера", lifecycleStatus: "active" };
      projects = [meta]; activeProjectId = meta.id; state = createFreshWorkspace(meta);
      megaPlatformSetUrl("fixed", "home", "https://cookie.example.test/", state);
      megaPlatformSetUrl("fixed", "privacy", "https://cookie.example.test/privacy", state);
      const platform = findCard("card-7").megaMarketing.platformV2;
      platform.extra.push({ id: "test-cookie-policy", name: "Политика cookie", url: "https://cookie.example.test/cookie-policy", manualV2: true });
      megaPlatformSetUrl("custom", "test-cookie-policy", "https://cookie.example.test/cookie-policy", state);
      g2wSetValue(G2W_CARDS[0], "", "platform", "tilda");
      g2wSetValue(g2wDef("counter"), "", "counterId", "12345678");
      g2wSetValue(g2wDef("vk"), "", "pixelId", "987654");
      Object.assign(platform, { legalProcessesPersonalDataV1: true, legalDataBasisV1: "consent" });
      const card = findCard("card-35");
      Object.assign(card.cookieV130, { url: "https://cookie.example.test/legacy",
        evidence: "Сохранённая проверка из старой версии" });
      Object.assign(card.pageRows[0].contextFields, {
        legal_cookie_banner_settings: "Ранее сохранённая подпись",
        legal_cookie_banner_hero__proof: "Старый источник текста",
      });
      card.siteAuditDecisionV631 = "implemented";
      saveProjects(); flashSaving();
      els.launcher.hidden = true; els.appShell.hidden = false;
      activeGateId = "gate-1"; activeView = "gate"; renderGate();
      openAuditPageCard(card.id);
      return true;
    });
    const model = card + ' [data-legal-page-model="cookie_banner"]';
    await waitFor(query(model));
    const heading = card + " > .g1-card-header";
    const step = '[data-g2l-item="legal_cookie"]';
    const evidence = step + ' [data-cookie-v130-field="evidence"]';
    const field = key => step + ' [data-cookie-v130-field="' + key + '"]';
    const textField = key => model + ' [data-page-context-key="legal_cookie_banner_' + key + '"]';
    const approve = model + " [data-cookie-approve]";
    const set = (selector, value) => call((selector, value) => {
      const node = document.querySelector(selector);
      if (!node) throw Error("Missing control " + selector);
      node.value = value;
      node.dispatchEvent(new Event(node.tagName === "SELECT" ? "change" : "input", { bubbles: true }));
      return true;
    }, selector, value);
    const statuses = () => run(`[
      findCard("card-35").status, g2LegalVerdict(G2L_ITEMS.find(i => i.id === "legal_cookie")).ready
    ]`);
    const layout = width => call(async (selector, width) => {
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      const editor = document.querySelector(selector);
      const steps = [...editor.querySelectorAll("[data-t972-step]")];
      const widget = steps[0].querySelectorAll("[data-page-context-key]");
      const outer = editor.getBoundingClientRect();
      const inputsFit = [...editor.querySelectorAll("input:not([type=checkbox]), textarea, select")].every(node => {
        const rect = node.getBoundingClientRect();
        return !rect.width || rect.left >= outer.left - 1 && rect.right <= outer.right + 1;
      });
      return { width, actualWidth: outer.width, inputsFit, visible: editor.checkVisibility(),
        ordered: steps.map(step => step.dataset.t972Step),
        widget: [...widget].map(field => field.value),
        previewCount: editor.querySelectorAll("[data-t972-banner] button").length };
    }, model, width);
    for (const width of [1440, 420]) {
      await viewport(width);
      const measured = await layout(width);
      assert(measured.actualWidth >= 180 && measured.inputsFit && measured.visible && measured.previewCount === 3, JSON.stringify(measured));
      assert.deepEqual(measured.ordered, ["widget", "categories", "documents", "preferences", "preview", "publish", "tools"]);
      assert.equal(measured.widget.length, 8);
      assert.equal(measured.widget[0], "Использование cookie");
      assert.match(measured.widget[1], /аналитические и рекламные cookie/);
      assert.equal(measured.widget[4], "Ранее сохранённая подпись");
      console.log("PASS visible T972 configuration at " + width + " px");
    }
    await viewport(1440);
    assert.equal(await run(query(heading) + '.getAttribute("aria-expanded")'), "true");
    assert(await run(`document.getElementById(${query(heading)}.getAttribute("aria-controls"))` + " !== null"));
    const before = await run(query(heading) + ".offsetTop");
    await pointerClick(heading);
    await waitFor(query(heading) + '.getAttribute("aria-expanded") === "false"');
    assert.equal(await run("Boolean(" + query(model) + "?.getClientRects().length)"), false);
    await pointerClick(heading);
    await waitFor(query(model));
    assert.equal(await run(query(heading) + ".offsetTop"), before);
    const overview = card + " [data-cookie-overview]";
    assert(!await run(query("[data-cookie-audit]")));
    assert.equal(await run(query(textField("hero__proof")) + ".value"), "Старый источник текста");
    assert.deepEqual(await statuses(), ["in_progress", false]);
    const consentSource = overview + ' [data-g2-source-item="legalTrackingConsentV1"]';
    await pointerClick(consentSource);
    await waitFor('activeGateId === "gate-0" && document.activeElement.dataset.megaLegalAnswer === "legalTrackingConsentV1"');
    await set('[data-mega-legal-answer="legalTrackingConsentV1"]', "true");
    await run('openAuditPageCard("card-35"); true');
    await waitFor(query(approve));
    const preview = action => model + ' [data-t972-preview-action="' + action + '"]';
    await pointerClick(preview("settings"));
    const essential = model + ' [data-t972-choice="essential"]';
    assert(await run(query(essential) + ".checked && " + query(essential) + ".disabled"));
    assert.equal(await run(query(model) + '.querySelectorAll("[data-t972-choice]").length'), 3);
    assert.equal(await run(query(model + ' [data-t972-choice="custom"]')), null);
    await pointerClick(model + ' [data-t972-choice="analytics"]');
    await pointerClick(preview("confirm"));
    assert.match(await run(query(model + " [data-t972-choice-status]") + ".textContent"), /Аналитические cookie/);
    await pointerClick(model + " [data-t972-widget]");
    await pointerClick(preview("reject"));
    assert.match(await run(query(model + " [data-t972-choice-status]") + ".textContent"), /только обязательные/);
    const advertising = model + ' [data-cookie-category="advertising"]';
    await run(query(advertising) + ".focus()");
    await set(advertising, "no");
    assert.equal(await run("document.activeElement.dataset.cookieCategory"), "advertising");
    assert.doesNotMatch(await run(query(textField("intro")) + ".value"), /рекламные/);
    await set(advertising, "");
    await set(textField("settingsTitle"), "Управление cookie");
    assert.equal(await run(query(model + ' h4[data-t972-value="settingsTitle"]') + ".textContent"), "Управление cookie");

    const rowId = await run('findCard("card-35").pageRows[0].id');
    for (const [key, value] of Object.entries({
      heading: "Cookie", intro: "Мы используем cookie", accept: "Я согласен",
      reject: "Отклонить", settings: "Настроить", policy: "Политика обработки данных",
    })) await set(textField(key), value);
    await pointerClick(model + " [data-cookie-copy]");
    await waitFor("cookieClipboard.includes('Отклонить') && cookieClipboard.includes('https://cookie.example.test/privacy')");
    await click(card + " [data-gpt-card-open=cookie_banner]");
    await waitFor('cookieTestCalls.length === 1 && document.querySelector("[data-gpt-draft-accept-all]")');
    assert.match(await run('cookieTestCalls[0].targets.find(field => field.id.endsWith("_policy")).hint'), /Ссылка ведёт на документ из Платформы/);
    assert(await run('cookieTestCalls[0].targets.some(field => field.id.endsWith("_settings"))'));
    assert.equal(await run('cookieTestCalls[0].targets.length'), 6);
    assert.equal(await run('cookieTestCalls[0].fulfilment.sources.some(s => s.source.endsWith(".proof") && s.value === "Старый источник текста")'), true);
    await click("[data-gpt-draft-accept-all]");
    await waitFor('findCard("card-35").pageRows[0].contextFields.legal_cookie_banner_intro === "Текст баннера из проверочного ИИ"');
    assert.deepEqual(await statuses(), ["in_progress", false]);
    if (await run(query("#guruGptCard [data-gpt-card-close]"))) await click("#guruGptCard [data-gpt-card-close]");
    await waitFor(query(approve));
    await run('guruNavigateToGate("gate-2"); true');
    await waitFor('activeGateId === "gate-2" && ' + query(step + " [data-g2l-result]"));
    assert.match(await run(query(step + " [data-g2l-result]") + ".textContent"), /Согласуйте требования/);
    assert(!await run(query(step + " [data-cookie-site-scan]")));
    await click(step + ' [data-open-audit-page="card-35"]');
    await waitFor(query(approve));
    await click(approve);
    assert.deepEqual(await statuses(), ["ready", false]);

    const visitCheck = async () => {
      await click(model + " [data-cookie-open-verification]");
      assert.equal(await run("guruRenderedGateId"), "gate-2");
      await waitFor('activeGateId === "gate-2" && ' + query(step + " [data-cookie-audit]"));
      await waitFor(query(step + " [data-g2l-result]") + ".checkVisibility()");
    };
    await visitCheck();
    assert(await run(query(step) + '.textContent.includes("Текст баннера из проверочного ИИ")'));
    assert(await run(query(step + " [data-cookie-start-audit]")));
    await click(step + " [data-cookie-start-audit]");
    await waitFor('document.activeElement.id === "cookie-audit-bannerShown"');
    assert.equal(await run('findCard("card-35").cookieV130.evidenceHistoryV1[0].evidence'), "Сохранённая проверка из старой версии");

    await click(step + " [data-cookie-site-scan]");
    await waitFor('Boolean(findCard("card-35").cookieV130.siteScanV1)');
    assert.deepEqual(await run("cookieScanCalls[0].urls"), [
      "https://cookie.example.test/legacy", "https://cookie.example.test/privacy", "https://cookie.example.test/cookie-policy",
    ]);
    assert.match(await run(query(step) + ".textContent"), /Яндекс Метрика.*пиксели VK/s);
    assert.match(await run(query(step) + ".textContent"), /Редирект на https:\/\/cookie.example.test\/login/);
    assert.match(await run(query(step) + ".textContent"), /Принятие · Подтверждено в изоляции/);
    assert.match(await run(query(step) + ".textContent"), /Повторное открытие и изменение · Не проверено/);
    assert.match(await run(query(step) + ".textContent"), /Переключение помеченных скриптов · Не сработало при воспроизведении/);
    assert.deepEqual(await statuses(), ["ready", false]);
    const fillCheck = async (additional = true) => {
      await set(field("actionModel"), "accept_reject_settings");
      for (const key of ["bannerShown", "policyLink", "textChecked", "ctaFree", "postCookies", "choiceChange", "choicePersists"])
        await set(field(key), "yes");
      await set(field("preCookies"), "not_set");
      if (additional) {
        await set(field("settingsOpened"), "yes");
        await set(field("essentialLocked"), "yes");
        await set(field("manualScripts"), "absent");
      }
    };
    await set(field("actionModel"), "notice_only");
    assert.deepEqual(await statuses(), ["ready", false]);
    assert.match(await run(query(step + " [data-g2l-result]") + ".textContent"), /отличаются от согласованных/);
    await fillCheck(false);
    assert.deepEqual(await statuses(), ["ready", false]);
    assert.match(await run(query(step + " [data-g2l-result]") + ".textContent"), /категорий/);
    await fillCheck();
    assert.deepEqual(await statuses(), ["ready", true]);
    await set(field("manualScripts"), "no");
    assert.match(await run(query(step + " [data-g2l-result]") + ".textContent"), /Head или T123/);
    assert.deepEqual(await statuses(), ["ready", false]);
    await set(field("manualScripts"), "absent");
    await set(field("textChecked"), "no");
    assert.deepEqual(await statuses(), ["ready", false]);
    await set(field("textChecked"), "yes");
    await set(evidence, "Проверена первая согласованная версия");
    assert.deepEqual(await statuses(), ["ready", true]);

    await click(step + ' [data-open-audit-page="card-35"]');
    assert.equal(await run("guruRenderedGateId"), "gate-1");
    await waitFor(query(model));
    await set(textField("intro"), "Уведомление второй версии");
    await waitFor(query(approve));
    assert.deepEqual(await statuses(), ["in_progress", false]);
    await click(approve);
    assert.deepEqual(await statuses(), ["ready", false]);
    await visitCheck();
    assert.match(await run(query(step + " [data-g2l-result]") + ".textContent"), /новая версия/);
    await click(step + " [data-cookie-start-audit]");
    assert.equal(await run('findCard("card-35").cookieV130.evidenceHistoryV1.at(-1).evidence'), "Проверена первая согласованная версия");
    await fillCheck();
    assert.deepEqual(await statuses(), ["ready", true]);
    await set(step + " #cookie-audit-page", "fixed:home");
    assert.match(await run(query(step + " [data-g2l-result]") + ".textContent"), /Адрес страницы изменился/);
    await click(step + " [data-cookie-start-audit]");
    await fillCheck();
    await set(evidence, "Проверено на домашней странице");
    assert.deepEqual(await statuses(), ["ready", true]);
    await call(() => {
      megaPlatformSetUrl("fixed", "home", "https://cookie.example.test/new", state);
      recalculateStatusForCard(findCard("card-35"));
      flashSaving();
      return true;
    });
    assert.deepEqual(await statuses(), ["ready", false]);
    await waitFor("!_saveTimer && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size");
    const errors = await run("cookieTestErrors");
    page.close();
    await openTab();
    await run('rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); openProject("cookie-audit-synthetic")');
    await waitFor('findCard("card-35")?.cookieV130?.evidence === "Проверено на домашней странице"');
    const saved = await run(`(() => {
      const card = findCard("card-35");
      return { old: card.cookieV130.evidenceHistoryV1[0], current: card.cookieV130, decision: card.siteAuditDecisionV631,
        row: card.pageRows[0].contextFields, rowId: card.pageRows[0].id };
    })()`);
    assert.equal(saved.current.checkedUrlV1, "https://cookie.example.test/");
    assert.equal(saved.current.url, "https://cookie.example.test/legacy");
    assert.equal(saved.old.checkedUrlV1, "https://cookie.example.test/legacy");
    assert.equal(saved.old.evidence, "Сохранённая проверка из старой версии");
    assert.equal(saved.row.legal_cookie_banner_settings, "Настроить");
    assert.equal(saved.row.legal_cookie_banner_hero__proof, "Старый источник текста");
    assert.equal(saved.row.legal_cookie_banner_settingsTitle, "Управление cookie");
    assert.equal(saved.current.manualScripts, "absent");
    assert.equal(saved.current.siteScanV1.signals.runtime.reopen, null);
    assert.equal(saved.row.legal_cookie_banner_intro, "Уведомление второй версии");
    assert.equal(saved.row.legal_cookie_banner_accept, "Я согласен");
    assert.equal(saved.decision, "implemented");
    assert.equal(saved.current.evidenceHistoryV1[1].evidence, "Проверена первая согласованная версия");
    assert.equal(saved.current.evidenceHistoryV1[1].checkedPlanV1, saved.current.planV1.history[0].at);
    assert.match(saved.current.planV1.history[0].key, /Текст баннера из проверочного ИИ/);
    assert.equal(saved.rowId, rowId);
    assert.deepEqual(await statuses(), ["ready", false]);
    assert.deepEqual([...errors, ...await run("cookieTestErrors")], []);
    console.log("PASS independent Gate 1 approval and Gate 2 verification, revision and URL freshness, history and persistence");
    if (new URL(appUrl).port === "3000") console.log("PASS working browser " + await run("window.GURU_BUILD_INFO.version"));
  } finally {
    page?.close();
    await browser.call("Target.disposeBrowserContext", { browserContextId });
    browser.close();
  }
}

const source = readFileSync("app.js", "utf8");
const { audit, config } = runInNewContext(source.slice(source.indexOf("const COOKIE_V130_ZONES"), source.indexOf("function cookieV130Select"))
  + "\n({ audit: cookieV130Audit, config: cookieT972Config })", {
  URL, state: {},
  deriveLegalPages: ws => ({ rows: [{ id: "cookie_banner", decision: ws.rule ?? "required" },
    ...(ws.privacyRule ? [{ id: "privacy", decision: ws.privacyRule, url: ws.privacy }] : [])] }),
  g2LegalExplicit: ws => ws.scope,
  megaPlatformPageRefUrl: (ref, ws) => ref ? ws.url : "",
  megaPlatformUrl: (group, id, ws) => (id === "privacy" ? ws.privacy : ws.home) || "",
  isMegaMarketingCard: card => card.id === "card-7",
  megaPlatformAllPages: ws => ws.pages || [],
});
const record = {
  url: "https://example.test/a", zone: "ru", actionModel: "accept_reject",
  bannerShown: "yes", policyLink: "yes", ctaFree: "yes", preCookies: "not_set",
  postCookies: "yes", choiceChange: "yes", choicePersists: "yes",
};
const outcome = (fields, ws = {}) => audit({ cookieV130: { ...record, ...fields } }, ws).status;
assert.deepEqual(cookieSignals(publishedHtml), {
  banners: ["T972"], actions: ["accept", "reject", "settings"], integrations: ["metrika", "vk"],
  gated: 1, unmarked: 1, reopen: true,
});
assert.deepEqual(cookieSignals('<script data-tilda-cookie-type="custom">document.cookie = "a=b"</script>').unmarked, 1);
assert.equal(cookieSignals('<script type="text/plain" data-tilda-cookie-type="analytics">ym(123,"init")</script>').gated, 1);
assert.equal(cookieSignals('<script src="https://mc.yandex.ru/metrika/tag.js" data-tilda-cookie-type="analytics"></script>').unmarked, 1);
assert.equal(await replayTildaConsent({ url: "https://cookie.example/", body: publishedHtml }), null);
assert.deepEqual(cookieSignals('<div class="t-rec" data-record-type="886"></div>').banners, ["T886"]);
assert.deepEqual(cookieSignals("<html>Только технические cookie</html>").banners, []);
const diagnostics = await diagnose("https://site.example", ["https://site.example/"], [], {
  cookieSignals: true, pageOnly: true, resolve: async () => [{ address: "8.8.8.8" }],
  request: async url => ({ code: 200, url: url.href, headers: { type: "text/html" },
    body: url.pathname === "/robots.txt" ? "User-agent: *" : publishedHtml }),
});
assert.deepEqual(diagnostics.pages[0].facts.cookie.banners, ["T972"]);
assert.equal(outcome({}), "ready");
assert.equal(audit({ cookieV130: {} }, { home: "https://gate0.example/", project: { websiteUrl: "https://old.example/" } }).url, "https://gate0.example/");
assert.equal(audit({ cookieV130: {} }, { project: { websiteUrl: "https://passport.example/" } }).url, "https://passport.example/");
assert.equal(audit({ cookieV130: {} }, {}).next, "home");
assert.equal(audit({ cookieV130: {} }, { project: { websiteUrl: "https://old.example/" }, gates: [
  { id: "gate-0", cards: [{ id: "card-7", megaMarketing: { platformV2: { urlsV1: { fixed: { home: "" } } } } }] },
] }).url, "");
assert.equal(outcome({}, { privacy: "https://example.test/privacy", pages: [
  { name: "Политика cookie", url: "https://example.test/cookies" },
] }), "in_progress", "a legacy link verification cannot cover two documents");
assert.equal(outcome({}, { rule: "not_required" }), "not_required");
assert.equal(outcome({}, { privacyRule: "required" }), "in_progress");
assert.equal(outcome({}, { privacyRule: "required", privacy: "https://example.test/privacy" }), "ready");
assert.equal(outcome({ zone: "" }, { scope: ["eu"] }), "ready");
assert.equal(outcome({ postCookies: "" }), "in_progress");
assert.equal(outcome({ zone: "eu", optionalCookies: "no", checkedUrlV1: record.url }, { rule: "not_required", scope: ["eu"] }), "ready");
assert.equal(outcome({ zone: "eu", optionalCookies: "no", checkedUrlV1: "https://example.test/another" }, { rule: "not_required", scope: ["eu"] }), "in_progress");
assert.equal(outcome({ choiceChange: "no" }), "problem");
assert.equal(outcome({ choicePersists: "" }), "in_progress");
assert.equal(outcome({ pageRefV1: null }), "in_progress");
assert.equal(outcome({ url: "javascript:alert(0)" }), "in_progress");
assert.equal(outcome({ policyLink: "no", preCookies: "" }), "problem");
assert.equal(outcome({ preCookies: "not_checked" }), "in_progress");
assert.equal(outcome({ preCookies: "not_required" }), "in_progress");
assert.equal(outcome({ actionModel: "notice_only" }), "problem");
assert.equal(outcome({ zone: "eu", actionModel: "accept" }, { scope: ["eu"] }), "problem");
assert.equal(outcome({ zone: "ru" }, { scope: ["eu"] }), "problem");
assert.equal(outcome({ zone: "ru_eu" }, { scope: ["ru", "eu"] }), "ready");
assert.equal(outcome({ zone: "eu" }, { scope: ["ru", "eu"], rule: "not_required" }), "ready");
assert.equal(outcome({}, { rule: "unknown" }), "in_progress");
assert.equal(outcome({ checkedUrlV1: record.url, pageRefV1: { id: "home" } }, { url: "https://example.test/b" }), "in_progress");
console.log("PASS cookie audit rules and legacy/previous URLs");
const recommended = config({}, {}, ["metrika", "vk"], []);
assert.match(recommended.text.intro, /аналитические и рекламные cookie/);
assert.equal(recommended.text.confirm, "Сохранить выбор");
assert.equal(recommended.reopenUrl, "#opencookiebanner");
assert.equal(recommended.widgetAlways, true);
assert.equal(recommended.categories.find(c => c.id === "custom").title, "");
const custom = config({ legal_cookie_banner_heading: "Свой заголовок" }, { categoriesV1: { analytics: "no", custom: "yes" } }, ["google"], []);
assert.equal(custom.text.heading, "Свой заголовок");
assert.equal(custom.categories.find(c => c.id === "custom").enabled, true);
assert.equal(custom.categories.find(c => c.id === "analytics").enabled, false);
assert.doesNotMatch(custom.text.intro, /аналитические cookie/);
console.log("PASS T972 defaults and source-based category overrides");


const draftSource = readFileSync("gpt-fill-server.cjs", "utf8");
const { cookieDraftActions, cookieDraftResult, cardDraftInstructionsV3 } = runInNewContext(draftSource.slice(
  draftSource.indexOf("function cardDraftGuardV3"), draftSource.indexOf("async function handleProductCard(body")) +
  "\n({ cookieDraftActions, cookieDraftResult, cardDraftInstructionsV3 })",
  { noLongDash: String, legalDraftReferences: () => [], lengthProblem: () => "" }
);
const profile = { profile: "legal_page", page: { kind: "cookie_banner" } };
const fieldId = name => "data-page-context-key:legal_cookie_banner_" + name;
const targets = new Set(["heading", "intro", "accept", "reject", "settings", "policy"].map(fieldId));
for (const id of targets) {
  const draft = cookieDraftResult({ value: "Если сайт использует cookie, настройте баннер в Tilda" },
    { id }, profile, new Map(), ["accept", "reject", "settings"]);
  assert(draft.value && draft.proposal && draft.needs_confirmation);
  assert.doesNotMatch(draft.value, /если|Tilda/i);
}
const partial = { ...profile, page: { kind: "cookie_banner", cookieActions: ["accept", "reject", "settings"] },
  targets: [{ id: fieldId("intro") }], fulfilment: { page_fields: [{ id: fieldId("intro") }] } };
assert.match(cookieDraftResult(null, { id: fieldId("intro") }, partial, new Map(), cookieDraftActions(partial)).value,
  /разрешить или отклонить/);
assert.match(cardDraftInstructionsV3(profile), /готовый текст интерфейса для посетителя сайта/);
assert.match(cardDraftInstructionsV3({ ...profile, page: { kind: "offer" } }), /полный русский рабочий черновик страницы/);
console.log("PASS one visitor-ready cookie draft with grounded fallbacks and unchanged offer instructions");

if (process.env.GURU_COOKIE_BANNER_BROWSER === "1") {
  const body = `<!doctype html><div class="t-rec" data-record-type="972"><div class="t972">
    <div class="t972__banner"><button class="t972__accept-btn">Принять</button><button class="t972__reject-btn">Отклонить</button></div>
    <button class="t972__widget-button">Настройки</button></div></div>
    <script data-tilda-cookie-type="custom" data-src="https://outside.example/test.js"></script>
    <script>
      function t972_init() {
        window.tildastatcookiegdpr = "yes";
        const banner = document.querySelector(".t972__banner");
        const cookie = (name) => document.cookie.includes(name + "=true");
        const open = () => banner.classList.add("t972__banner_show");
        if (!cookie("t_cookiesConsentGiven") && !cookie("t_cookiesRejectAll")) open();
        function decide(accepted) {
          document.cookie = (accepted ? "t_cookiesConsentGiven" : "t_cookiesRejectAll") + "=true; path=/";
          banner.classList.remove("t972__banner_show");
          if (accepted) {
            const script = document.querySelector("script[data-tilda-cookie-type]");
            script.dataset.tildaCookieConsent = "accepted";
            script.src = script.dataset.src;
          }
        }
        document.querySelector(".t972__accept-btn").onclick = () => decide(true);
        document.querySelector(".t972__reject-btn").onclick = () => decide(false);
        document.querySelector(".t972__widget-button").onclick = open;
      }
      t972_init();
    </script>`;
  const page = { url: "https://cookie.example/", body };
  assert.equal(await replayTildaConsent(page), null);
  const trusted = createHash("sha256").update(/<script>([\s\S]+)<\/script>/.exec(body)[1]).digest("base64");
  const result = await replayTildaConsent(page, null, { trustedScripts: new Set([trusted]) });
  assert.deepEqual(result, { accept: true, reject: true, reopen: true, persists: true, deferred: true });
  console.log("PASS isolated Chrome replay of accept, reject, reopen, persistence and deferred scripts");
  await browserTest();
}

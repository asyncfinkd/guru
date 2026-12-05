import assert from "node:assert/strict";

const browserRun = process.env.GURU_PROJECT_CREATE_BROWSER === "1";
const browserPort = process.env.GURU_CHROME_DEBUG_PORT || "39771";
const appUrl = process.env.GURU_APP_URL || `http://localhost:${process.env.GURU_DEV_PORT || "36771"}/`;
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
  throw new Error(`Timeout: ${expression}`);
};

async function keyboard(key) {
  const windowsVirtualKeyCode = { Enter: 13, Escape: 27 }[key];
  const nativeVirtualKeyCode = { Enter: 36, Escape: 53 }[key];
  await page.call("Input.dispatchKeyEvent", { type: key === "Enter" ? "keyDown" : "rawKeyDown", key, code: key, windowsVirtualKeyCode,
    nativeVirtualKeyCode, ...(key === "Enter" ? { text: "\r" } : {}) });
  await page.call("Input.dispatchKeyEvent", { type: "keyUp", key, code: key, windowsVirtualKeyCode, nativeVirtualKeyCode });
}

async function assertNoApiCalls() {
  assert.deepEqual(await evaluate("window.__guruBlockedApiCalls"), []);
}

try {
  const base = `http://127.0.0.1:${browserPort}/json`;
  const version = await (await fetch(`${base}/version`)).json();
  browser = new Cdp(version.webSocketDebuggerUrl);
  await browser.ready;
  ({ browserContextId } = await browser.call("Target.createBrowserContext"));
  ({ targetId } = await browser.call("Target.createTarget", { url: "about:blank", browserContextId }));
  const targets = await (await fetch(base)).json();
  const target = targets.find((item) => item.id === targetId);
  assert(target?.webSocketDebuggerUrl, "Expected a browser tab in the owned test profile");
  page = new Cdp(target.webSocketDebuggerUrl);
  await page.ready;
  await page.call("Page.enable");
  await page.call("Page.bringToFront");
  await page.call("Emulation.setDeviceMetricsOverride", { width: 560, height: 680, deviceScaleFactor: 1, mobile: false });
  await page.call("Page.addScriptToEvaluateOnNewDocument", {
    source: `(() => {
      const original = window.fetch.bind(window);
      window.__guruBlockedApiCalls = [];
    window.__guruCreateSmokeDocument = Math.random();
      window.fetch = (input, init) => {
        const url = new URL(input?.url || input, location.href);
        if (url.pathname.startsWith("/api/") || url.pathname.startsWith("/__guru-gpt-fill")) {
          window.__guruBlockedApiCalls.push({ url: url.pathname, method: init?.method || "GET" });
          return Promise.reject(new Error("External requests are disabled for the smoke test"));
        }
        return original(input, init);
      };
    })();`,
  });
  await page.call("Page.navigate", { url: appUrl });
  await waitFor('document.readyState === "complete" && typeof createProjectFromModal === "function" && Array.isArray(window.__guruBlockedApiCalls)');
  await evaluate('Promise.resolve(window.guruLocalBundleReady).then(() => true)');
  await waitFor('!document.body.inert');
  await evaluate(`(() => {
    rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
    showLauncher();
    window.smokeSetField = (id, value) => {
      const field = document.getElementById(id);
      field.value = value;
      field.dispatchEvent(new Event("input", { bubbles: true }));
    };
  })()`);
  assert.deepEqual(await evaluate("projects.map(({ id }) => id)"), [], "Test profile starts empty");
  await evaluate('document.getElementById("addProjectCard").focus(); document.getElementById("addProjectCard").click()');
  const initial = await evaluate(`(() => {
    const dialog = document.getElementById("newProjectModal");
    const box = dialog.getBoundingClientRect();
    return { open: dialog.open, focus: document.activeElement.id,
      required: [...dialog.querySelectorAll("[required]")].map(({ id }) => id),
      inputs: [...dialog.querySelectorAll("input")].filter((field) => !field.closest("details:not([open])") && field.offsetWidth).map(({ id }) => id),
      fits: box.left >= 0 && box.right <= innerWidth && box.top >= 0 && box.bottom <= innerHeight && dialog.scrollHeight <= dialog.clientHeight + 1,
      viewport: innerWidth };
  })()`);
  assert.equal(initial.open, true);
  assert.equal(initial.focus, "newProjectName");
  assert.deepEqual(initial.required, ["newProjectName"]);
  assert.deepEqual(initial.inputs, ["newProjectName", "newProjectType"]);
  assert.equal(initial.fits, true);
  assert(initial.viewport <= 560, `Expected narrow viewport, got ${initial.viewport}`);
  await keyboard("Escape");
  await waitFor('!document.getElementById("newProjectModal").open');
  await waitFor('document.activeElement.id === "addProjectCard"');

  await evaluate('document.getElementById("addProjectCard").click()');
  await evaluate('document.getElementById("newProjectForm").requestSubmit()');
  assert.equal(await evaluate('document.getElementById("newProjectError").hidden'), false);
  await evaluate('smokeSetField("newProjectName", "   ");');
  await keyboard("Enter");
  assert.equal(await evaluate('document.getElementById("newProjectName").getAttribute("aria-invalid")'), "true");
  assert.equal(await evaluate("projects.length"), 0);

  const failedWrite = await evaluate(`(() => {
    smokeSetField("newProjectName", "Неудачная запись");
    const original = Storage.prototype.setItem;
    const workspaceKeys = () => Object.keys(localStorage).filter((key) => key.startsWith(WORKSPACE_STORAGE_PREFIX)).sort();
    const before = JSON.stringify(workspaceKeys());
    Storage.prototype.setItem = function (key, value) {
      if (key === PROJECTS_STORAGE_KEY) throw new DOMException("Simulated registry failure", "QuotaExceededError");
      return original.call(this, key, value);
    };
    try { document.getElementById("createProjectConfirm").click(); }
    finally { Storage.prototype.setItem = original; }
    return { retained: document.getElementById("newProjectName").value,
      open: document.getElementById("newProjectModal").open, unlisted: projects.length === 0,
      unchanged: before === JSON.stringify(workspaceKeys()), ready: !document.getElementById("createProjectConfirm").disabled,
      error: document.getElementById("newProjectError").textContent };
  })()`);
  assert.deepEqual(failedWrite, { retained: "Неудачная запись", open: true, unlisted: true, unchanged: true, ready: true,
    error: "Проект не сохранён. Проверьте настройки хранилища браузера и повторите попытку." });

  await evaluate('smokeSetField("newProjectName", "Ателье"); document.getElementById("newProjectName").focus()');
  assert.equal(await evaluate('document.getElementById("newProjectIconPreview").textContent'), "А");
  await keyboard("Enter");
  await waitFor('activeProjectId && activeView === "project" && document.querySelector("[data-passport-company]")');
  const firstId = await evaluate(`(() => {
    document.getElementById("newProjectForm").requestSubmit();
    return activeProjectId;
  })()`);
  assert.deepEqual(await evaluate(`[projects.length, projects[0].icon, state.project.name, state.project.niche, state.project.mainCta]`), [1, "А", "Ателье", "", ""]);
  console.log("PASS one required title, native keyboard/escape, automatic icon, rollback and repeat-submit protection");

  await evaluate(`(() => {
    showLauncher();
    document.getElementById("addProjectCard").click();
    document.querySelector("#newProjectDetails summary").click();
    smokeSetField("newProjectName", "Ателье");
    smokeSetField("newProjectType", "Ремонт одежды");
    smokeSetField("newProjectGeography", "Казань");
    smokeSetField("newProjectWebsite", "ftp://bad.example");
    document.getElementById("createProjectConfirm").click();
  })()`);
  assert.equal(await evaluate('document.activeElement.id'), "newProjectWebsite");
  assert.equal(await evaluate("projects.length"), 1);
  await evaluate(`(() => {
    smokeSetField("newProjectWebsite", "atelier.example.test");
    smokeSetField("newProjectIcon", "ру");
    const submit = document.getElementById("createProjectConfirm");
    submit.click();
    submit.click();
  })()`);
  await waitFor(`activeView === "project" && activeProjectId && activeProjectId !== ${JSON.stringify(firstId)}`);
  const second = await evaluate(`(() => {
    const read = () => [...document.querySelectorAll("[data-passport-company] [data-passport-field]")].map((el) => [el.dataset.passportField, el.value]);
    return { id: activeProjectId, count: projects.length, icon: projects.find(({ id }) => id === activeProjectId)?.icon,
      values: read(), website: megaPlatformUrl("fixed", "home"), strategy: [state.project.usp, state.project.offer, state.project.mainCta] };
  })()`);
  assert.equal(second.count, 2);
  assert.equal(second.icon, "РУ");
  assert.deepEqual(second.values, [["name", "Ателье"], ["niche", "Ремонт одежды"], ["website", "https://atelier.example.test"], ["geography", "Казань"], ["description", ""]]);
  assert.equal(second.website, "https://atelier.example.test");
  assert.deepEqual(second.strategy, ["", "", ""]);

  await evaluate(`(async () => {
    const field = document.querySelector('[data-passport-company] [data-passport-field="description"]');
    field.value = 'Ремонтируем одежду и меняем молнии.';
    field.dispatchEvent(new Event("input", { bubbles: true }));
    await saveState();
    document.querySelector("[data-passport-gate0]").click();
  })()`);
  await waitFor('activeView === "gate" && activeGateId === "gate-0" && document.querySelector(".project-passport-sync")');
  assert.deepEqual(await evaluate(`(() => ({
    facts: [...document.querySelectorAll(".project-passport-sync dd")].map((node) => node.textContent),
    noDuplicate: !document.querySelector('[data-project-inline="description"], [data-project-inline="niche"], [data-mega-url-id="home"], [data-passport-field="description"]'),
    optionalMirrors: Object.keys(projects.find(({ id }) => id === activeProjectId))
      .filter((key) => ['description','website','geography','niche','type'].includes(key)),
  }))()`), { facts: ["Ателье", "Ремонт одежды", "https://atelier.example.test", "Казань", "Ремонтируем одежду и меняем молнии."],
    noDuplicate: true, optionalMirrors: [] });
  console.log("PASS canonical Passport facts, optional details, personalized icon and Gate 0 readback");

  const secondId = second.id;
  const createdIds = await evaluate("state.gates.map(({ id }) => id).sort()");
  assert.deepEqual(createdIds, Array.from({ length: 9 }, (_, index) => `gate-${index}`));
  const oldDocument = await evaluate("window.__guruCreateSmokeDocument");
  await page.call("Page.reload", { ignoreCache: true });
  await waitFor(`Number.isFinite(window.__guruCreateSmokeDocument) &&
    window.__guruCreateSmokeDocument !== ${JSON.stringify(oldDocument)} &&
    document.readyState === "complete" && typeof openProject === "function" && _appBootstrapped && !document.body.inert`);
  await evaluate(`openProject(${JSON.stringify(firstId)});true`);
  await waitFor(`activeProjectId === ${JSON.stringify(firstId)} && activeView === "project"`);
  assert.equal(await evaluate("state.project.description"), "");
  await evaluate(`openProject(${JSON.stringify(secondId)});true`);
  await waitFor(`activeProjectId === ${JSON.stringify(secondId)} && activeView === "project"`);
  assert.deepEqual(await evaluate(`[state.project.description, state.project.geography, megaPlatformUrl("fixed", "home"), state.gates.map(({id})=>id).sort()]`),
    ["Ремонтируем одежду и меняем молнии.", "Казань", "https://atelier.example.test", createdIds]);

  await evaluate(`(() => {
    window.seedLegacyProject = (id, conflict) => {
      const meta = { id, name: "Прежний проект", icon: "ЛГ", description: "Сохранённое описание", usp: "Старое УТП",
        offer: "Старый оффер", mainCta: "Старый CTA", createdAt: new Date().toISOString(), lifecycleStatus: "active" };
      const workspace = createFreshWorkspace({ id, name: meta.name });
      Object.assign(workspace.project, { description: meta.description, usp: meta.usp, offer: meta.offer, mainCta: meta.mainCta });
      const markers = [GURU_GATE0_PRODUCT_SCOPE_MIGRATION_V194, GURU_GATE0_OFFER_CTA_MIGRATION_V197, GURU_COMPANY_USP_MIGRATION_V1];
      workspace.project._gate0ProductIdMigrationLog = workspace.project._gate0ProductIdMigrationLog.filter(({id}) => !markers.includes(id));
      workspace.project.gate0ScopedValuesV194 = conflict ? [{ id: "existing-approved-offer", field: "company_offer",
        scope: "project", project_id: id, value: "Утверждённый оффер", offer: { cta: "Текущий CTA" }, confirmation_status: "confirmed" }] : [];
      if (id.endsWith("live-cta")) workspace.project.gate0ScopedValuesV194.push({
        id: "existing-approved-cta", field: "cta", scope: "project", project_id: id,
        value: "Позвонить", confirmation_status: "confirmed",
      });
      const scopeId = id + "-position";
      workspace.project.catalogItemsV189 = [{ id: scopeId, name: "Старая позиция", continuum: "pure_product" }];
      workspace.gate4Production.forecastAssumptionsByProduct = { [scopeId]: { budget: "15000" } };
      workspace.gate5 ??= gate5BlankState();
      workspace.gate5.campaignRegistry = [{ id: id + "-campaign", name: "Сохранённая кампания", product_id: scopeId }];
      workspace.gate8Forecast.byProduct[scopeId] = { history: [{ id: id + "-forecast", product_id: scopeId, value: 5 }] };
      for (const gate of workspace.gates) gate.notes = id + ":" + gate.id;
      projects.push(meta);
      safeStorageSet(WORKSPACE_STORAGE_PREFIX + id, JSON.stringify(workspace));
      saveProjects();
    };
    seedLegacyProject("create-legacy-review", false);
    seedLegacyProject("create-legacy-conflict", true);
    seedLegacyProject("create-legacy-live-cta", false);
  })()`);
  for (const id of ["create-legacy-review", "create-legacy-conflict", "create-legacy-live-cta"]) {
    await evaluate(`openProject(${JSON.stringify(id)}); true`);
    await waitFor(`activeProjectId === ${JSON.stringify(id)} && activeView === "project"`);
    assert.equal(await evaluate(`document.querySelector('[data-passport-company] [data-passport-field="description"]').value`), "Сохранённое описание");
    await evaluate('document.querySelector("[data-passport-gate0]").click(); true');
    await waitFor('activeView === "gate" && document.querySelector("[data-legacy-project-form]")');
    const report = await evaluate(`(() => {
      const details = document.querySelector('[data-legacy-project-form]');
      details.querySelector("summary").click();
      const originals = guruV194Records(state).filter((row) => row.scope === "project" && ["Старый оффер","Старый CTA","Старое УТП"].includes(row.value));
      const approved = guruCompanyOffersV360()[0];
      const product = activeProjectId + "-position";
      return { usp: guruCompanyUspValueV1(), text: [...details.querySelectorAll("dd")].map((node) => node.textContent), confirmed: approved ? [approved.id, approved.value, guruV194OfferParts(approved).cta] : null,
        records: originals.filter(({ confirmation_status }) => confirmation_status === "needs_confirmation").length,
        archived: originals.filter(({ archived_at }) => archived_at).length,
        gateIds: state.gates.every((gate) => gate.notes === activeProjectId + ":" + gate.id),
        linked: state.project.catalogItemsV189.some(({id})=>id===product) && state.gate4Production.forecastAssumptionsByProduct[product]?.budget === "15000" &&
          state.gate5.campaignRegistry.some((row) => row.product_id === product) &&
          state.gate8Forecast.byProduct[product].history[0]?.id === activeProjectId + "-forecast" };
    })()`);
    assert.deepEqual(report.text.sort(), ["Старый CTA", "Старый оффер"].sort());
    assert.equal(report.usp, "Старое УТП");
    assert.equal(report.gateIds, true);
    assert.equal(report.linked, true);
    assert(report.records >= 3);
    if (id.includes("conflict")) {
      assert.deepEqual(report.confirmed, ["existing-approved-offer", "Утверждённый оффер", "Текущий CTA"]);
      assert.equal(report.archived, 2);
    } else assert.equal(report.confirmed, null);
    if (id.endsWith("live-cta")) assert.equal(await evaluate(`guruV194Records(state).some((row) =>
      row.scope === "project" && row.field === "offers" && !row.archived_at &&
      row.source?.migrated_from_id === "existing-approved-cta" && guruV194OfferParts(row).cta === "Позвонить")`), true);
    const originalIds = await evaluate(`guruV194Records(state).filter((row) => row.source?.legacy_path && row.scope === "project").map((row) => row.id).sort()`);
    await evaluate(`(async()=>{await saveState();await openProject(${JSON.stringify(id)});})()`);
    assert.deepEqual(await evaluate(`guruV194Records(state).filter((row) => row.source?.legacy_path && row.scope === "project").map((row) => row.id).sort()`), originalIds);
  }
  await assertNoApiCalls();
  assert.match(await evaluate('document.getElementById("supabaseStatus").textContent'), /Локальный режим/);
  console.log("PASS save/reopen, legacy values and conflict review, approved Gate 0, stable Gate 0–8 and linked fixtures");
  if (browserRun && new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("window.GURU_BUILD_INFO?.version"));
} finally {
  if (page) page.close();
  if (browser && targetId) await browser.call("Target.closeTarget", { targetId }).catch(() => {});
  if (browser && browserContextId) await browser.call("Target.disposeBrowserContext", { browserContextId }).catch(() => {});
  if (browser) browser.close();
}

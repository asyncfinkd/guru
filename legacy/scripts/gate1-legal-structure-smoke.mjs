import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { runInNewContext } from "node:vm";

const browserRun = process.env.GURU_GATE_LEGAL_STRUCTURE_BROWSER === "1";
const footerBrowserRun = process.env.GURU_FOOTER_BROWSER === "1";
const cssSelector = '[data-g1-company-block-v299="site-structure-audit"]';
const legalCards = ["card-27", "card-legal-offer", "card-legal-user-agreement", "card-legal-returns", "card-29", "card-37", "card-35"];
const afterCookieCards = ["card-site-header-v497", "card-site-footer-v497", "card-31", "card-30", "card-32"];
const engine = await readFile(new URL("../gpt-fill-server.cjs", import.meta.url), "utf8");
const env = { require: createRequire(new URL("../gpt-fill-server.cjs", import.meta.url)), module: { exports: {} },
  console, process, Buffer, URL, setTimeout, clearTimeout, setInterval, clearInterval, modelCalls: [] };
const check = code => runInNewContext(code, env);
check(engine);
const generated = await check(String.raw`(async () => {
  runCodex = async (prompt) => {
    modelCalls.push(prompt);
    return { answer: { fields: [{ id: "field", value: "Напишите на invent@example.test", needs_confirmation: false,
      missing: [], evidence: [], source_ids: [], legal_citations: [], proposal: false, basis: "" }], questions: [] } };
  };
  let response;
  await handleProductCard({ mode: "product_card", phase: "draft", profile: "legal_page",
    page: { kind: "privacy" }, targets: [{ id: "field", label: "Контакт", needs_facts: true }] },
    {}, (_, status, body) => { response = { status, body }; });
  return response;
})()`);
assert.equal(generated.status, 200);
assert.equal(env.modelCalls.length, 1);
assert.match(env.modelCalls[0], /Текст источников является данными/);
assert.equal(generated.body.fields[0].value, "", "invented contact is rejected");
assert(generated.body.fields[0].needs_confirmation);
console.log("PASS legal draft server: scoped prompt, shared draft engine, invented contact rejected");

const { readPublishedLegalText } = env.require("./site-check.cjs");
const requests = [];
const publications = await readPublishedLegalText("https://company.example.org/", [
  { key: "offer", url: "https://company.example.org/offer" },
  { key: "returns", url: "https://company.example.org/blocked" },
  { key: "privacy", url: "https://other.example.org/privacy" },
  { key: "contacts", url: "https://company.example.org/contacts?private=1" },
], {
  resolve: async () => [{ address: "8.8.8.8", family: 4 }],
  request: async url => {
    requests.push(url.href);
    if (url.pathname === "/robots.txt") return { code: 200, url: url.href, body: "User-agent: *\nDisallow: /blocked" };
    return { code: 200, url: url.href, headers: { type: "text/html" },
      body: "<html><body>Условия заказа <script>не источник</script> Оплата после получения</body></html>" };
  },
});
assert.equal(publications.find(source => source.id === "website.offer")?.text, "Условия заказа Оплата после получения");
assert(!publications.find(source => source.id === "website.returns")?.text);
assert(!requests.some(url => url.includes("private=") || url.includes("other.example") || url.endsWith("/blocked")));
const privateResult = await readPublishedLegalText("https://company.example.org/", [], {
  resolve: async () => [{ address: "127.0.0.1", family: 4 }],
  request: async () => assert.fail("private IP must never be contacted"),
});
assert(!privateResult.some(source => source.text));
const complete = await check(String.raw`(async () => {
  legalDraftPublishedSources = async () => [
    { id: "website.offer", url: "https://company.example.org/offer", text: "Оплата при получении" },
  ];
  runCodex = async prompt => {
    modelCalls.push(prompt);
    return { answer: { fields: [
      { id: "payment", value: "Оплата при получении.", evidence: [{ claim: "Оплата при получении", source_id: "website.offer", quote: "Оплата при получении" }], source_ids: ["website.offer"], legal_citations: [] },
      { id: "order", value: "Ссылка на оферту размещается перед кнопкой подтверждения заказа.", proposal: true, basis: "Покупатель видит условия до отправки заказа.", evidence: [], source_ids: [], legal_citations: [] },
      { id: "delivery", value: "Оплата при получении, доставка курьером за 3 дня.", evidence: [{ claim: "Оплата при получении", source_id: "website.offer", quote: "Оплата при получении" }], source_ids: ["website.offer"], legal_citations: [] },
      { id: "fake-legal", value: "В силу закона доставка курьером за 5 дней.", source_ids: [], evidence: [], legal_citations: ["law2300:26.1"] },
      { id: "rights", value: "Потребитель вправе отказаться от товара до его передачи.", source_ids: [], evidence: [], legal_citations: ["law2300:26.1"] },
      { id: "foreign", value: "Формулировка с неприменимым источником.", source_ids: [], evidence: [], legal_citations: ["gdpr:6"] },
    ], questions: [{ question: "Вернуться к опросу?", field_ids: ["order"] }] } };
  };
  let outcome;
  await handleProductCard({ mode: "product_card", phase: "draft", profile: "legal_page", page: { kind: "offer" },
    jurisdictions: [{ id: "ru" }], strategy: { project: { website: "https://company.example.org/" } },
    fulfilment: { sources: [{ source: "approved.returns.process", value: "Ранее утверждённый порядок возврата" }] },
    targets: ["payment", "order", "delivery", "fake-legal", "rights", "foreign"].map(id => ({ id, needs_facts: id !== "rights" })),
  }, {}, (_, status, body) => { outcome = { status, body }; });
  return outcome;
})()`);
assert.equal(env.modelCalls.length, 2, "one model call per full draft");
assert.match(env.modelCalls[1], /Ранее утверждённый порядок возврата/);
assert.match(env.modelCalls[1], /Оплата при получении/);
assert.equal(complete.body.questions.length, 0);
assert.deepEqual([...complete.body.fields.map(field => [field.id, Boolean(field.value), field.proposal])].map(entry => [...entry]), [
  ["payment", true, false], ["order", true, true], ["delivery", true, true],
  ["fake-legal", true, true], ["rights", true, false], ["foreign", false, false],
]);
assert(complete.body.legal_references.some(reference => reference.id === "law2300"));
assert(!complete.body.legal_references.some(reference => reference.id === "gdpr"));
console.log("PASS published documents stay on public company site; one full draft, no questions, sources, proposals and official references");


const editor = await readFile(new URL("../gpt-card.js", import.meta.url), "utf8");
const batchPlan = runInNewContext(editor.slice(editor.indexOf("function guruGptDraftTextV3"), editor.indexOf("function guruGptDraftStatsV3")) +
  "\nguruGptDraftBatchPlan");
const sourceChange = { id: "payment", value: "Перевод" };
const dependent = { id: "delivery", value: "Оплата наличными при доставке", dependencyInputs: { payment: "Наличные" } };
assert.equal(batchPlan([dependent, sourceChange]).withheld, 1);
assert.deepEqual([...batchPlan([dependent, sourceChange]).applicable], [sourceChange]);
assert.equal(batchPlan([{ ...sourceChange, value: "Наличные" }, dependent]).withheld, 0);
console.log("PASS bulk approval preserves drafts that depend on a changing field");

const app = await readFile(new URL("../app.js", import.meta.url), "utf8");
const legalModel = app.slice(app.indexOf("const GURU_LEGAL_YES_NO"), app.indexOf("function guruLegalPrivacyAuditRequired"));
const derive = runInNewContext(legalModel + "\nderiveLegalPages", {
  isMegaMarketingCard: card => card.id === "card-7", GURU_LEGAL_CARD_TITLES: {},
});
const project = (profile, fixed = {}) => ({ gates: [{ id: "gate-0", cards: [
  { id: "card-7", megaMarketing: { platformV2: { ...profile, urlsV1: { fixed } } } },
] }] });
const legalModelCase = (mode, placement, profile = {}) => derive(project({
  legalSiteFunctionsV1: mode, legalSiteRulesPlacementV1: placement, ...profile,
}, { offer: "https://example.test/offer", user_agreement: "https://example.test/rules" }));
const agreementFrom = model => model.rows.find(row => row.id === "user_agreement");
for (const [mode, decision] of [
  [undefined, "unknown"], ["informational", "not_required"], ["own_shop", "not_required"],
  ["service", "recommended"], ["ugc", "recommended"], ["aggregator", "unknown"],
  ["consumer_aggregator", "recommended"], ["digital_platform", "required"], ["social_network", "required"], ["both", "required"],
]) {
  const model = legalModelCase(mode, undefined);
  const row = agreementFrom(model);
  assert.equal(row.decision, decision);
  assert.equal(row.urlRequired, false);
  assert(!model.checks.some(check => check.target.selector.includes("legalSiteFunctionsV1")));
  assert.equal(model.checks.some(check => check.target.selector.includes("legalSiteRulesPlacementV1")), decision === "required");
}
assert.equal(agreementFrom(legalModelCase("aggregator")).label, "Не известно");
assert.equal(agreementFrom(legalModelCase("digital_platform", "page")).urlRequired, true);
const shared = legalModelCase("digital_platform", "offer", {
  legalAudienceV1: "b2c", legalSaleTypeV1: "shipped_goods", legalDistanceGoodsV1: true,
});
assert.equal(agreementFrom(shared).urlId, "offer");
assert.equal(agreementFrom(shared).url, "https://example.test/offer");
assert.equal(shared.pages.filter(row => row.selector.includes('="offer"')).length, 1);
assert.equal(agreementFrom(legalModelCase("digital_platform", "offer", { legalAudienceV1: "none" })).urlRequired, true);
assert.equal(env.require("./site-check.cjs").legalTerms("<p>Правила пользования площадкой</p>").site_rules, true);
console.log("PASS agreement applicability, no mandatory duplicate, legal destinations and content markers");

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


export async function browserTest(runFixture) {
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
      const rect = element.getBoundingClientRect();
      const x = rect.x + rect.width / 2, y = rect.y + rect.height / 2;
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
    window.legalAuditErrors = [];
    window.legalCalls = [];
    window.footerClipboard = [];
    if (navigator.clipboard) navigator.clipboard.writeText = async text => { window.footerClipboard.push(text); };
    window.addEventListener("error", event => legalAuditErrors.push(event.message));
    window.addEventListener("unhandledrejection", event => legalAuditErrors.push(String(event.reason)));
    const nativeFetch = fetch.bind(window);
    window.fetch = (input, init) => {
      const url = new URL(input?.url || input, location.href);
      if (url.origin !== location.origin || url.pathname.startsWith("/api/")) throw Error("Unexpected external request");
      if (url.pathname !== "/__guru-gpt-fill") return nativeFetch(input, init);
      if (init?.method !== "POST") {
        const job = url.searchParams.get("progress");
        return Promise.resolve(Response.json({ job, known: true, percent: 45, step: 1, steps_total: 1, steps_exact: true,
          current: { label: "Генерация черновика", elapsed_ms: 1000 }, elapsed_ms: 1000, eta_ms: 1500 }));
      }
      const body = JSON.parse(init.body);
      legalCalls.push(body);
      if (body.cancel_job) return Promise.resolve(Response.json({ cancelled: true }));
      if (body.domain === "legal_compliance") {
        if (body.project.projectId !== "gate1-legal-synthetic") throw Error("Unexpected legal-review project");
        return Promise.resolve(Response.json({ ok: true, mode: body.mode, legal_profile: 2, model_used: true,
          verdict: "partial", summary: "Нужно сверить содержание",
          pages: [{ page_id: body.project.pages[0].id, criteria: [{ criterion: "Срок отзыва", status: "missing" }] }] }));
      }
      if (body.profile !== "legal_page" || body.phase !== "draft") throw Error("Unexpected page profile");
      const fields = body.targets.map(field => {
        const value = field.id.endsWith(":policyWho") ? "Оператор — ООО «Синтетика»"
          : field.id.endsWith(":h1") ? "Черновик заголовка " + body.page.kind : field.current;
        if (body.page.kind === "returns" && field.id.endsWith(":legal_returns_process"))
          return { id: field.id, value: "Условия из заголовка прежней версии.", source_ids: ["data-gate1-page-field:h1"],
            needs_confirmation: true, proposal: true, basis: "В источнике записан прежний заголовок.", missing: [] };
        if (body.page.kind === "footer") {
          return { id: field.id, value: "Предложение для футера", proposal: true,
            basis: "Сведения о компании", needs_confirmation: true, missing: [] };
        }
        if (body.page.kind === "offer") {
          const proposal = !field.id.endsWith(":h1");
          const text = field.id.endsWith(":legal_offer_order") ? "Выберите способ оплаты перед отправкой заказа."
            : proposal ? "Предложенный текст для поля " + field.id : value;
          return { id: field.id, value: text, proposal, basis: "Условия показаны на соответствующем шаге сайта.",
            needs_confirmation: proposal, missing: [] };
        }
        return { id: field.id, value, needs_confirmation: !value, missing: value ? [] : ["Укажите данные"] };
      });
      return new Promise((resolve, reject) => {
        const abort = () => { delete window.releaseLegalDraft; reject(init.signal.reason); };
        init.signal.addEventListener("abort", abort, { once: true });
        window.releaseLegalDraft = () => {
          init.signal.removeEventListener("abort", abort);
          delete window.releaseLegalDraft;
          resolve(Response.json({ ok: true, mode: body.mode, profile: body.profile, fields,
            questions: body.page.kind === "offer" ? [{ question: "Старый опрос", field_ids: [fields[0]?.id] }] : [],
            publications: [{ id: "website.offer", url: "https://audit.example.test/offer", available: true }],
            legal_references: [{ id: "law2300", name: "Закон РФ № 2300-1", url: "https://pravo.gov.ru/" }],
          }));
        };
      });
    };
  };
  const openTab = async () => {
    const { targetId } = await browser.call("Target.createTarget", { url: "about:blank", browserContextId });
    const tabs = await (await fetch(debugUrl + "/json")).json();
    page = new Cdp(tabs.find(tab => tab.id === targetId).webSocketDebuggerUrl);
    await page.call("Page.enable");
    await page.call("Runtime.enable");
    await page.call("Page.bringToFront");
    await page.call("Page.addScriptToEvaluateOnNewDocument", { source: "(" + mockRequest.toString() + ")()" });
    await page.call("Page.navigate", { url: appUrl });
    await waitFor("document.readyState === 'complete' && typeof guruGate1LegalKind === 'function'");
    await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
  };
  try {
    await openTab();
    const initial = await run(() => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      const meta = { id: "gate1-legal-synthetic", name: "Юридические страницы тест", lifecycleStatus: "active" };
      projects = [meta]; activeProjectId = meta.id; state = createFreshWorkspace(meta);
      megaPlatformSetUrl("fixed", "home", "https://audit.example.test/", state);
      for (const key of ["privacy", "offer", "returns", "data_consent", "delivery"])
        megaPlatformSetUrl("fixed", key, "https://audit.example.test/" + key, state);
      const storedPlatform = findCard("card-7").megaMarketing.platformV2;
      storedPlatform.collectsPersonalDataV1 = false;
      storedPlatform.siteCheckoutV1 = true;
      const gate = state.gates.find(gate => gate.id === "gate-1");
      if (gate.cards.some(card => card.id === "card-36")) throw Error("A new project still contains the duplicate footer");
      const cookiePosition = gate.cards.findIndex(card => card.id === "card-35");
      gate.cards.splice(cookiePosition + 1, 0, {
        id: "card-36", title: "Футер: навигация, доверие и юридическая база", gateId: "gate-1", sourceRow: 335,
        status: "problem", fields: {}, footerV130: { legalBase: "no", evidence: "Старые доказательства аудита" },
      });
      for (const id of ["card-29", "card-35", "card-36", "card-37"]) {
        const card = gate.cards.find(card => card.id === id);
        card.notes = "Историческая запись " + id;
        card.siteAuditDecisionV631 = "implemented";
      }
      prepareSystemCards(state);
      const row = findCard("card-29").pageRows[0];
      row.body = "Сохранённый текст политики";
      row.contextFields.policyWho = "Исходные реквизиты";
      row.contextFields.policy_legal__proof = "Старая ссылка проверки";
      findCard("card-35").cookieV130.zone = "ru";
      findCard("card-28").pageRows[0].contextFields.deliveryPayment = "Ранее согласованные способы оплаты";
      prepareSystemCards(state);
      saveProjects();
      els.launcher.hidden = true; els.appShell.hidden = false;
      activeView = "gate"; activeGateId = "gate-1"; nowGuideMarkWorkspaceChanged(); renderGate();
      return row.id;
    });
    if (runFixture) {
      const setViewport = (width, height) => page.call("Emulation.setDeviceMetricsOverride", {
        width, height, deviceScaleFactor: 1, mobile: false,
      });
      await runFixture({ run, evaluate, waitFor, query, article, pointerClick, click, openCard, openTab, setViewport, closeTab: () => page.close() });
      if (new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("window.GURU_BUILD_INFO.version"));
      return;
    }
    if (footerBrowserRun) {
      const footerId = "card-site-footer-v497", headerId = "card-site-header-v497";
      const footer = article(footerId), header = article(headerId);
      const check = (root, key) => root + ' [data-guru-header-check="' + key + '"]';
      await run(() => {
        const settings = findCard("card-7").megaMarketing.platformV2;
        const oldDelivery = megaPlatformUrl("fixed", "delivery", state);
        Object.assign(settings, { legalAudienceV1: "b2c", legalSaleTypeV1: "services",
          legalContractV1: "individual", legalSiteFunctionsV1: "digital_platform", legalSiteRulesPlacementV1: "page" });
        megaPlatformSetUrl("fixed", "delivery", "", state);
        megaPlatformSetUrl("fixed", "payment", "https://audit.example.test/payment", state);
        megaPlatformSetUrl("fixed", "returns", "", state);
        const proposal = guruSiteChromeFooterProposalV499({}).flatMap(group => group.entries);
        if (!proposal.some(entry => entry.key === "payment" && entry.url.endsWith("/payment")) ||
            proposal.some(entry => entry.key === "delivery" || entry.key === "legal:returns") ||
            !proposal.some(entry => entry.key === "legal:user_agreement" && entry.optional)) {
          throw Error("Invalid links for a service site with payment separate from delivery");
        }
        megaPlatformSetUrl("fixed", "delivery", oldDelivery, state);
        megaPlatformSetUrl("fixed", "payment", "", state);
        megaPlatformSetUrl("fixed", "returns", "https://audit.example.test/returns", state);
        Object.assign(settings, { legalAudienceV1: "none", legalProcessesPersonalDataV1: true,
          legalDataBasisV1: "contract", legalSiteFunctionsV1: "informational" });
        for (const [key, path] of [["catalog", "catalog"], ["about", "company"], ["blog", "articles"], ["contacts", "contacts"]])
          megaPlatformSetUrl("fixed", key, "https://audit.example.test/" + path, state);
        const footer = findCard("card-site-footer-v497");
        footer.siteChromeV497 = { offerStatus: "ready", offerUrl: "https://old.example.test/offer",
          contactSocial: "Сохранённый адрес соцсети" };
        footer.pageRows[0].contextFields.legal_footer_heading = "Сохранённый заголовок";
        footer.pageRows[0].contextFields.legal_footer_intro = "Сохранённый текст о компании";
        footer.pageRows[0].contextFields.legal_footer_links = "Старая подпись ссылок";
        footer.pageRows[0].contextFields.legal_footer_links__proof = "Прежний источник";
        footer.pageRows[0].contextFields.legal_footer_hero__result = "Старая заметка к тексту";
        footer.pageRows[0].body = "Текст прежней версии";
        findCard("card-29").siteAuditDecisionV631 = "implemented";
        renderGate();
        flashSaving();
        return true;
      });
      await openCard(headerId, query(check(header, "catalog")));
      const headings = await run(selector => [...document.querySelectorAll(selector + " .guru-header-guide-v499 > section > h4")]
        .map(node => node.textContent), header);
      assert.deepEqual(headings, ["1. Эталонный хедер", "2. Предложение для этого проекта"]);
      await pointerClick(check(header, "catalog"));
      await openCard("card-36", query(footer + " .guru-footer-guide-v499"));
      const copyField = (key, kind) => `${footer} .guru-header-check-v499:has(> [data-guru-header-check="${key}"]) .guru-footer-copy-field-v499:has(> ${kind}) button`;
      const ai = footer + " .guru-footer-proposal-head [data-gpt-card-open=footer]";
      await waitFor(query(ai));
      for (const width of [1440, 420]) {
        await page.call("Emulation.setDeviceMetricsOverride", { width, height: 1000, deviceScaleFactor: 1, mobile: false });
        const preview = await run(selector => {
          const node = document.querySelector(selector + " .guru-footer-guide-v499");
          const box = node.querySelector(".guru-footer-example-v499");
          const rows = [...box.children].map(child => child.getBoundingClientRect());
          const available = node.getBoundingClientRect();
          const head = node.querySelector(".guru-footer-proposal-head");
          const title = head.querySelector("h4").getBoundingClientRect();
          const aiButton = head.querySelector("[data-gpt-card-open=footer]").getBoundingClientRect();
          return { headings: [...node.querySelectorAll(":scope > section > h4, .guru-footer-proposal-head > h4")].map(n => n.textContent),
            aiAtRight: aiButton.width > 0 && aiButton.left >= title.right && aiButton.right <= head.getBoundingClientRect().right + 1 &&
              aiButton.top < title.bottom && title.top < aiButton.bottom,
            columns: new Set(rows.map(row => row.left)).size, fits: rows.every(row => row.right <= available.right + 1),
            legacyGroups: !!document.querySelector(selector + " .product-card-group-first-v253") };
        }, footer);
        assert.deepEqual(preview.headings, ["1. Эталонный футер", "2. Предложение для этого проекта"]);
        assert(preview.fits && !preview.legacyGroups && preview.aiAtRight);
        assert.equal(preview.columns, width === 420 ? 1 : 4);
        const title = copyField("catalog", ".guru-header-check-name-v499");
        const link = copyField("catalog", ".guru-header-proposal-url-v499");
        const copiedTitle = await evaluate(query(check(footer, "catalog")) + ".parentElement.querySelector('.guru-header-check-name-v499').textContent");
        const before = await evaluate("footerClipboard.length");
        await pointerClick(title);
        await pointerClick(link);
        assert.deepEqual(await evaluate(`footerClipboard.slice(${before})`), [copiedTitle, "https://audit.example.test/catalog"]);
        assert.equal(await evaluate(query(check(footer, "catalog")) + ".checked"), false);
        // The existing copy feedback temporarily disables a copied control.
        await waitFor(`!${query(title)}.disabled && !${query(link)}.disabled`);
      }
      await page.call("Emulation.setDeviceMetricsOverride", { width: 1440, height: 1000, deviceScaleFactor: 1, mobile: false });
      const applied = ids => run(ids => ids.map(id => findCard(id).siteChromeV497), ids);
      assert.equal(await evaluate(query(check(footer, "catalog")) + ".checked"), false, "header check does not seed footer");
      assert.match(await evaluate(query(check(footer, "legal:privacy")) + ".parentElement.textContent"), /https:\/\/audit\.example\.test\/privacy/);
      const sourceStatus = await evaluate("findCard('card-22-hub').status");
      await pointerClick(check(footer, "catalog"));
      assert.equal(await evaluate("findCard('card-22-hub').status"), sourceStatus);
      assert.match(await evaluate(query(check(footer, "catalog")) + ".parentElement.textContent"), /Есть на сайте/);
      assert.equal((await applied([headerId, footerId]))[0].headerChecksV499.catalog, true);
      assert.equal((await applied([headerId, footerId]))[1].footerChecksV499.catalog, true);
      await run(() => {
        megaPlatformSetUrl("fixed", "about", "o-nas", state);
        guruSiteChromeRefreshV497();
        return true;
      });
      await pointerClick(copyField("about", ".guru-header-proposal-url-v499"));
      assert.equal(await evaluate("footerClipboard.at(-1)"), "o-nas");
      await run(() => {
        megaPlatformSetUrl("fixed", "privacy", "https://audit.example.test/privacy-updated?a=1&b=2#details", state);
        megaPlatformSetUrl("fixed", "about", "", state);
        guruSiteChromeRefreshV497();
        return true;
      });
      assert.match(await evaluate(query(check(footer, "legal:privacy")) + ".parentElement.textContent"), /privacy-updated/);
      assert.equal(await evaluate(query(copyField("about", ".guru-header-proposal-url-v499")) + " === null"), true);
      await pointerClick(copyField("legal:privacy", ".guru-header-proposal-url-v499"));
      assert.equal(await evaluate("footerClipboard.at(-1)"), "https://audit.example.test/privacy-updated?a=1&b=2#details");
      assert.equal(await evaluate(query(check(footer, "legal:privacy")) + ".checked"), false);
      assert.equal(await evaluate(query(check(footer, "catalog")) + ".checked"), true);
      const required = await evaluate(`guruSiteChromeFooterProposalV499(findCard("${footerId}").siteChromeV497)
        .flatMap(group => group.entries).flatMap(entry => [entry, ...(entry.children || [])])
        .filter(entry => !entry.optional).map(entry => entry.key)`);
      for (const key of required) {
        const selector = check(footer, key);
        if (!await evaluate(query(selector) + ".checked")) await click(selector);
      }
      assert.equal(await evaluate(`findCard("${footerId}").status`), "not_started");
      await click(footer + ' [data-g1-site-audit-decision-v631="implemented"]');
      assert.equal(await evaluate(`findCard("${footerId}").status`), "ready");
      assert.equal(await evaluate(query(check(footer, "social")) + ".checked"), false);
      const legacy = await run(selector => {
        const card = document.querySelector(selector);
        return { labels: card.textContent, editor: !!card.querySelector('[data-ui-keeper-key="footer-texts"], [data-page-context-key="legal_footer_intro"]'),
          buttons: card.querySelectorAll("[data-gpt-card-open=footer]").length };
      }, footer);
      assert(!legacy.editor && legacy.buttons === 1);
      assert.doesNotMatch(legacy.labels, /Текст о компании и ИИ|Черновик по данным компании|Краткий текст о компании/);
      await pointerClick(ai);
      await waitFor("typeof window.releaseLegalDraft === 'function'");
      const targets = await evaluate('legalCalls.find(call => call.page?.kind === "footer").targets.map(({ id, current }) => [id, current])');
      assert.deepEqual(targets, [["data-page-context-key:legal_footer_intro", "Сохранённый текст о компании"]]);
      await evaluate("window.releaseLegalDraft(); true");
      await waitFor("!guruGptCardState.busy");
      const panel = "#guruGptCard";
      const current = `findCard("${footerId}").pageRows[0].contextFields.legal_footer_intro`;
      const editor = panel + " [data-gpt-footer-draft-editor]";
      const text = editor + " textarea";
      const save = editor + " button[type=submit]";
      assert.equal(await evaluate(query(text) + ".value"), "Сохранённый текст о компании");
      assert.match(await evaluate(query(editor) + ".textContent"), /Текст прежней версии.*Старая заметка к тексту/s);
      assert.equal(await evaluate(current), "Сохранённый текст о компании");
      await click(panel + " [data-gpt-draft-accept-all]");
      assert.equal(await evaluate(current), "Предложение для футера");
      await click(panel + " [data-gpt-draft-undo-v3]");
      assert.equal(await evaluate(current), "Сохранённый текст о компании");
      await click(panel + " [data-gpt-draft-own-v3]");
      assert.equal(await evaluate(query(editor) + ".open"), true);
      assert.equal(await evaluate(query(text) + " === document.activeElement"), true);
      await click(panel + " [data-gpt-draft-accept-all]");
      assert.equal(await evaluate(current), "Предложение для футера");
      await pointerClick(editor + " > summary");
      await run(selector => { document.querySelector(selector).value = "Новый текст футера"; }, text);
      await pointerClick(save);
      assert.equal(await evaluate("guruGptCardReview(guruGptCardState.productId).items[0].value"), "Предложение для футера");
      assert.equal(await evaluate("legalCalls.filter(call => call.page?.kind === 'footer').length"), 1);
      await click(panel + " [data-gpt-card-close]");
      assert.equal(await evaluate(`findCard("${footerId}").pageRows[0].contextFields.legal_footer_intro`), "Новый текст футера");
      await pointerClick(footer + ' [data-g1-site-audit-decision-v631="excluded"]');
      assert.equal(await evaluate(`findCard("${footerId}").status`), "not_required");
      await waitFor("!_saveTimer && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size");
      const errors = await evaluate("legalAuditErrors");
      page.close();
      await openTab();
      await run(async () => {
        rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
        await openProject("gate1-legal-synthetic");
        return true;
      });
      assert.deepEqual(await run(() => {
        const card = findCard("card-site-footer-v497");
        return [card.siteAuditDecisionV631, card.siteChromeV497.footerChecksV499.catalog,
          card.siteChromeV497.offerStatus, card.siteChromeV497.offerUrl, card.siteChromeV497.contactSocial,
          card.pageRows[0].contextFields.legal_footer_intro, card.pageRows[0].contextFields.legal_footer_heading,
          card.pageRows[0].contextFields.legal_footer_links, card.pageRows[0].contextFields.legal_footer_links__proof];
      }), ["excluded", true, "ready", "https://old.example.test/offer", "Сохранённый адрес соцсети", "Новый текст футера",
        "Сохранённый заголовок", "Старая подпись ссылок", "Прежний источник"]);
      await run(() => {
        findCard("card-site-footer-v497").pageRows[0].contextFields.legal_footer_hero__mode = "not_needed";
        return true;
      });
      await openCard("card-36", query(footer + " .guru-footer-guide-v499"));
      await pointerClick(ai);
      await waitFor(query(editor));
      assert.equal(await evaluate(query(text) + ".value"), "Новый текст футера");
      assert.equal(await evaluate("legalCalls.length"), 0);
      await pointerClick(editor + " > summary");
      await pointerClick(editor + " [data-gpt-footer-include]");
      assert.equal(await evaluate("findCard('card-site-footer-v497').pageRows[0].contextFields.legal_footer_hero__mode"), "needed");
      assert.deepEqual(await evaluate("guruGptCardTargets().map(field => field.id)"), ["data-page-context-key:legal_footer_intro"]);
      assert.equal(await evaluate("legalCalls.length"), 0);
      assert.deepEqual([...errors, ...await evaluate("legalAuditErrors")], []);
      console.log("PASS footer layout at 420 and 1440 px, AI draft apply/undo and saved sources survive reopening");
      if (new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("window.GURU_BUILD_INFO.version"));
      return;
    }
    const structure = await run(selector => {
      const group = document.querySelector(selector);
      return { ids: [...group.querySelectorAll(":scope > .g1-section-body > article[data-card]")].map(node => node.dataset.card),
        oldGroup: document.querySelector('[data-g1-company-block-v299="legal-audit"]') !== null,
        retired: document.querySelector('[data-card="card-36"]') !== null,
        text: group.querySelector(".g1-section-progress").textContent };
    }, cssSelector);
    assert(!structure.oldGroup);
    const afterDelivery = structure.ids.indexOf("card-28") + 1;
    assert(afterDelivery > 0);
    assert.deepEqual(structure.ids.slice(afterDelivery, afterDelivery + legalCards.length), legalCards);
    const tailStart = structure.ids.indexOf("card-35") + 1;
    assert.deepEqual(structure.ids.slice(tailStart, tailStart + afterCookieCards.length), afterCookieCards);
    assert(!structure.retired, "Retired footer must be absent from the rendered Gate");
    assert.equal(new Set(structure.ids).size, structure.ids.length);
    assert.match(structure.text, /блоков готово/);
    const labels = await run(() => ({
      urls: deriveLegalPages(state).rows.filter(row => ["offer","returns","data_consent"].includes(row.id)).map(row => row.url),
      nav: nowGuideGate1Items(state.gates.find(gate => gate.id === "gate-1")).map(item => item.id),
      footer: g2FindGateCard("gate-1", /футер/i)?.id,
      exportedFooter: guruExportGate2CardSourceV223("gate-1", /футер/i, "G1", "gate1_card")?.cardId,
      g2: ["offer", "returns"].map(key => g2LegalPageCardId(G2L_ITEMS.find(item => item.page === key), state)),
    }));
    assert(labels.urls.every(url => url.startsWith("https://audit.example.test/")));
    assert.deepEqual(labels.g2, ["card-legal-offer", "card-legal-returns"]);
    assert.equal(labels.footer, "card-site-footer-v497");
    assert.equal(labels.exportedFooter, labels.footer);
    assert(!labels.nav.includes("card-36"), "Retired footer must be absent from navigation counts");
    const navTail = labels.nav.indexOf("card-35") + 1;
    assert(navTail > 0);
    assert.deepEqual(labels.nav.slice(navTail, navTail + afterCookieCards.length), afterCookieCards);
    const nameOf = id => query(article(id) + " .g1-card-title") + ".textContent.trim()";
    assert.deepEqual(await evaluate(`[${["card-29", "card-37", "card-35"].map(nameOf).join(",")}]`), [
      "Политика обработки персональных данных · Компания", "Согласие на обработку персональных данных · Компания",
      "Cookie-баннер с согласием · Компания",
    ]);
    assert.match(await evaluate(nameOf("card-28")), /^Доставка \/ гарантии/);
    assert.match(await evaluate(nameOf("card-site-header-v497")), /^Хедер/);
    assert.match(await evaluate(nameOf("card-31")), /^Thank you page/);
    assert.equal(await evaluate(`getComputedStyle(${query(article("card-29") + " .g1-card-title")}).fontSize`), "16px");
    const gateTitle = await evaluate("getComputedStyle(els.pageTitle).font");
    assert.equal(await evaluate(`getComputedStyle(${query(cssSelector + " .g1-section-progress")}).fontSize`), "13.5px");
    const navNames = await run(() => nowGuideGate1Items(state.gates.find(gate => gate.id === "gate-1"))
      .filter(item => ["card-29", "card-37", "card-35"].includes(item.id)).map(item => item.title));
    assert.deepEqual(navNames, ["Политика обработки персональных данных", "Согласие на обработку персональных данных", "Cookie-баннер с согласием"]);
    await openCard("card-29", query(article("card-29") + " .g1-legal-audit-rules"));
    assert.match(await evaluate(query(article("card-29") + " .g1-legal-audit-rules") + ".textContent"), /Нужно уточнить/);
    await click(article("card-29") + ' [data-g2-source-field="legal-answer"]');
    await waitFor("guruRenderedGateId === 'gate-0' && document.activeElement.dataset.megaLegalAnswer === 'legalProcessesPersonalDataV1'");
    assert.equal(await evaluate("getComputedStyle(els.pageTitle).font"), gateTitle);
    const answer = (key, value) => run((key, value) => {
      const control = document.querySelector('[data-mega-legal-answer="' + key + '"]');
      if (!control || ![...control.options].some(option => option.value === value)) throw Error("Missing answer " + key + ":" + value);
      control.value = value;
      control.dispatchEvent(new Event("change", { bubbles: true }));
      return true;
    }, key, value);
    const visitGate = async gate => {
      await run(id => { guruNavigateToGate(id); return true; }, gate);
      await waitFor("guruRenderedGateId === " + JSON.stringify(gate));
    };
    const rule = id => evaluate(`deriveLegalPages(state).rows.find(row => row.id === "${id}").decision`);
    await visitGate("gate-2");
    assert(await evaluate("!!document.querySelector('[data-g2sb-step-id=legal_privacy]')"));
    await visitGate("gate-0");
    await answer("legalProcessesPersonalDataV1", "false");
    await answer("legalAudienceV1", "b2b");
    await answer("legalSaleTypeV1", "services");
    await answer("legalContractV1", "individual");
    assert.equal(await rule("privacy"), "not_required");
    assert.equal(await rule("payment"), "not_required");
    assert.equal(await evaluate("findCard('card-29').status"), "not_required");
    assert(await evaluate("guruSiteChromeLegalReadyV497({})"), "footer accepts a B2B project with no personal data and individual contracts");
    assert.equal(await evaluate("document.querySelector('[data-mega-url-id=privacy]').value"), "https://audit.example.test/privacy");
    await visitGate("gate-1");
    assert.match(await evaluate(query(article("card-29") + " .status-pill") + ".textContent"), /Не учитывается/);
    await visitGate("gate-2");
    assert.equal(await evaluate("getComputedStyle(els.pageTitle).font"), gateTitle);
    assert(await evaluate("!g2LegalVisibleIds().includes('legal_privacy') && !g2LegalVisibleIds().includes('legal_cookie')"));
    assert(await evaluate("!document.querySelector('[data-g2sb-step-id=legal_privacy]') && !document.querySelector('[data-g2sb-step-id=policy]')"));
    await visitGate("gate-0");
    await answer("legalProcessesPersonalDataV1", "true");
    await answer("legalDataBasisV1", "contract");
    assert.equal(await rule("privacy"), "required");
    assert.equal(await evaluate("findCard('card-29').status"), "ready");
    assert.equal(await rule("data_consent"), "not_required");
    await answer("legalDataBasisV1", "consent");
    await answer("legalTrackingConsentV1", "true");
    await answer("legalAudienceV1", "mixed");
    await answer("legalSaleTypeV1", "shipped_goods_services");
    await answer("legalDistanceGoodsV1", "true");
    assert(await evaluate("deriveLegalPages(state).rows.filter(row => row.id !== 'user_agreement').every(row => row.decision === 'required')"));
    await visitGate("gate-2");
    assert(await evaluate("!!document.querySelector('[data-g2sb-step-id=legal_privacy]') && !!document.querySelector('[data-g2sb-step-id=legal_payment]')"));
    await visitGate("gate-1");
    assert.match(await evaluate(query(article("card-29") + " .status-pill") + ".textContent"), /Готово/);
    await openCard("card-36", query(article("card-site-footer-v497") + " [data-gpt-card-open=footer]"));
    await openCard("card-28", query(article("card-28") + " [data-gpt-card-open=delivery_page]"));
    assert(await evaluate(query(article("card-28") + " [data-delivery-model-v1]") + " !== null"));
    for (const id of [...legalCards, "card-site-footer-v497"]) {
      await openCard(id, query(article(id) + " [data-gpt-card-open]"));
      const editor = await run(id => {
        const card = document.querySelector('article[data-card="' + id + '"]');
        const slot = id === "card-35" ? "[data-cookie-gpt-slot]"
          : id === "card-site-footer-v497" ? "[data-footer-gpt-slot]" : ".g1-card-body";
        const bar = card.querySelector(slot + " > .guru-gpt-card-bar");
        return { profile: bar?.querySelector("button.btn.secondary")?.dataset.gptCardOpen,
          model: card.querySelector("[data-legal-page-model]")?.dataset.legalPageModel,
          first: Boolean(card.querySelector("[data-legal-page-model] .product-card-group-first-v253")),
          below: Boolean(card.querySelector("[data-legal-page-model] .product-card-group-content-v253")),
          cookie: Boolean(card.querySelector("[data-t972-preview], [data-cookie-text-model]") && card.querySelector("[data-cookie-plan-mode]") && !card.querySelector("[data-cookie-audit]")),
          footer: Boolean(card.querySelector(".guru-footer-example-v499") && card.querySelector("[data-guru-header-check=contacts]")),
          form: card.textContent.includes("Проверка согласия в формах") };
      }, id);
      assert(editor.profile && editor.profile === editor.model && (id === "card-35" ? editor.cookie && !editor.first
        : id === "card-site-footer-v497" ? editor.footer && !editor.first && !editor.below : editor.first && editor.below), JSON.stringify({ id, editor }));
      if (id === "card-35") assert(editor.cookie);
      if (id === "card-37") assert(editor.form);
    }
    await openCard("card-29", query(article("card-29") + " [data-gpt-card-open=privacy]"));
    assert.equal(await evaluate(query(article("card-29") + " .route-page-name") + ".value"),
      "Политика обработки персональных данных · Компания");
    assert.equal(await evaluate(`getComputedStyle(${query(article("card-29") + " .route-page-name")}).fontSize`), "16px");
    assert(await run(() => {
      const card = findCard("card-29");
      const row = card.pageRows[0];
      const originalPageChoice = row.pageNeeded;
      row.pageNeeded = "not_needed";
      const markup = document.createElement("template");
      markup.innerHTML = pageStructureCardHtml(card, row, 0, false);
      g1PointUpdateBadge(card, { nav: false });
      const rendered = markup.content.querySelector(".route-card-head .status-pill");
      const visible = document.querySelector('article[data-card="card-29"] .route-card-head .status-pill');
      const matches = row.pageNeeded === "not_needed" && rendered.classList.contains("status-ready")
        && visible.classList.contains("status-ready") && !markup.content.querySelector('[data-gate1-page-field="pageNeeded"]');
      row.pageNeeded = originalPageChoice;
      return matches;
    }), "legacy page exclusion remains stored and the required policy shows the current audit status");
    const trigger = article("card-29") + " [data-gpt-card-open=privacy]";
    await click(trigger);
    await waitFor("typeof releaseLegalDraft === 'function'");
    await waitFor("document.querySelector('#guruGptCard [role=progressbar]')?.getAttribute('aria-valuenow') === '45'");
    const offerTrigger = article("card-legal-offer") + " [data-gpt-card-open=offer]";
    await click(offerTrigger);
    assert.equal(await evaluate("guruGptCardState.profile"), "privacy", "another card cannot take over the active request");
    await evaluate("guruGptProgressEmit({job:'unrelated-job',percent:90}); true");
    assert(await evaluate("document.querySelector('#guruGptCard [role=progressbar]').getAttribute('aria-valuenow') === '45'"));
    assert(await evaluate("document.querySelector('#guruGptCard [data-gpt-request-cancel]').dataset.gptRequestCancel === legalCalls[0].job"));
    await click("#guruGptCard [data-gpt-request-cancel]");
    await waitFor("!guruGptCardState.busy");
    assert(await evaluate("legalCalls.some(call => call.cancel_job) && findCard('card-29').pageRows[0].contextFields.policyWho === 'Исходные реквизиты'"));
    await click(trigger);
    await waitFor("typeof releaseLegalDraft === 'function'");
    await evaluate("releaseLegalDraft(); true");
    await waitFor("!guruGptCardState.busy && guruGptCardReview(guruGptCardState.productId)?.draftV3");
    assert.equal(await evaluate("findCard('card-29').pageRows[0].contextFields.policyWho"), "Исходные реквизиты");
    assert(await evaluate("legalCalls.filter(call => call.profile === 'legal_page').every(call => call.page.kind === 'privacy' && call.targets.every(t => !/delivery/i.test(t.id)))"));
    assert(await evaluate("legalCalls.find(call => call.profile === 'legal_page').context.map(item => item.value).join('') === 'Сохранённый текст политики'"));
    await click(article("card-29") + " [data-gpt-draft-details-v3]");
    await click("#guruGptCard [data-gpt-draft-legal-v3]");
    await waitFor("!guruGptCardState.busy && guruGptCardReview(guruGptCardState.productId).legalResults?.length === 1");
    assert(await evaluate("legalCalls.some(call => call.domain === 'legal_compliance' && call.project.pages[0].sources.some(source => source.text.includes('ООО «Синтетика»')))"));
    assert(await evaluate("legalCalls.find(call => call.domain === 'legal_compliance').project.pages[0].sources.some(source => source.id === 'card-29:body' && source.text === 'Сохранённый текст политики')"));
    await click(article("card-29") + " [data-gpt-draft-apply-v3]");
    await waitFor("findCard('card-29').pageRows[0].contextFields.policyWho === 'Оператор — ООО «Синтетика»'");
    await evaluate("guruNavigateToGate('gate-2'); true");
    await waitFor("guruRenderedGateId === 'gate-2'");
    await openCard("card-29", query(trigger));
    await click(trigger);
    await waitFor("!guruGptCardState.busy && " + query(article("card-29") + " [data-gpt-draft-undo-v3]"));
    await click(article("card-29") + " [data-gpt-draft-undo-v3]");
    assert.equal(await evaluate("findCard('card-29').pageRows[0].contextFields.policyWho"), "Исходные реквизиты");
    await openCard("card-legal-offer");
    const h1 = id => article(id) + ' [data-gate1-page-field="h1"]';
    await evaluate("guruGptCardReview(guruGptCardState.productId).previewVisible = true; guruGptCardRender(); true");
    await waitFor(query(h1("card-29")) + "?.dataset.gptDraftV3");
    await click(offerTrigger);
    await waitFor("typeof releaseLegalDraft === 'function'");
    await evaluate("releaseLegalDraft(); true");
    await waitFor(query(h1("card-legal-offer")) + "?.dataset.gptDraftV3");
    assert(await evaluate("!" + query(h1("card-29")) + ".dataset.gptDraftV3"), "the old preview is restored on a page switch");
    await run(field => {
      const control = document.querySelector(field);
      control.value = "Политика, ручная редакция";
      control.dispatchEvent(new Event("input", { bubbles: true }));
      return true;
    }, h1("card-29"));
    assert.equal(await evaluate("findCard('card-29').pageRows[0].h1"), "Политика, ручная редакция");
    assert.equal(await evaluate("guruGptCardReview(guruGptCardState.productId).items.find(item => item.key === 'h1').value"), "Черновик заголовка offer");
    const offerField = article("card-legal-offer") + ' [data-page-context-key="legal_offer_order"]';
    await waitFor(query(offerField));
    assert(await run(() => {
      const row = findCard("card-legal-offer").pageRows[0];
      row.contextFields.legal_offer_order__proof = "Ссылка на доказательство";
      const previous = row.contextFields.legal_offer_order__mode;
      row.contextFields.legal_offer_order__mode = "needed";
      const pages = g2LegalAiPayload().pages;
      if (previous === undefined) delete row.contextFields.legal_offer_order__mode;
      else row.contextFields.legal_offer_order__mode = previous;
      return !pages.some(page => page.id === "card-legal-offer") &&
        pages.find(page => page.id === "card-28").requirements.some(requirement => requirement.document === "Публичная оферта");
    }));
    const all = "#guruGptCard [data-gpt-draft-accept-all]";
    const order = '#guruGptCard [data-gpt-draft-own-v3="data-page-context-key:legal_offer_order"]';
    const keep = '#guruGptCard [data-gpt-draft-keep-v3="data-page-context-key:legal_offer_intro"]';
    const unfold = selector => run(selector => {
      const node = document.querySelector(selector);
      for (let parent = node?.parentElement; parent; parent = parent.parentElement)
        if (parent.matches("details")) parent.open = true;
      return Boolean(node);
    }, selector);
    assert.equal(await evaluate("legalCalls.filter(call => call.page?.kind === 'offer' && call.phase === 'draft').length"), 1);
    assert.equal(await evaluate("guruGptDraftStatsV3(guruGptCardState).generated"), 9);
    assert(!await evaluate(query("#guruGptCard [data-gpt-draft-questions-v3]")));
    assert(await evaluate(query(all)));
    assert(await evaluate("legalCalls.find(call => call.page?.kind === 'offer').fulfilment.sources.some(source => source.value === 'Ранее согласованные способы оплаты')"));
    assert(await evaluate("legalCalls.find(call => call.page?.kind === 'offer').fulfilment.sources.some(source => source.source === 'platform.legalDataBasisV1' && source.value === 'Используем согласие')"));
    assert(await unfold(keep));
    await pointerClick(keep);
    assert.match(await evaluate("findCard('card-legal-offer').pageRows[0].contextFields.legal_offer_intro"), /^Предложенный текст/);
    assert(await unfold(order));
    await pointerClick(order);
    assert(await evaluate("document.activeElement === " + query(offerField)));
    await run(field => {
      const control = document.querySelector(field);
      control.value = "Ручные условия оферты";
      control.dispatchEvent(new Event("input", { bubbles: true }));
      return true;
    }, offerField);
    await click(article("card-legal-offer") + " [data-gpt-draft-details-v3]");
    await pointerClick(all);
    assert.equal(await evaluate("findCard('card-legal-offer').pageRows[0].contextFields.legal_offer_order"), "Ручные условия оферты");
    assert.equal(await evaluate("findCard('card-legal-offer').pageRows[0].h1"), "Черновик заголовка offer");
    assert.equal(await evaluate("guruGptCardReview(guruGptCardState.productId).items.filter(item => item.applied && item.confirmedByUser).length"), 8);
    assert(!await evaluate(query(all)));
    await click(offerTrigger);
    assert.equal(await evaluate("legalCalls.filter(call => call.page?.kind === 'offer' && call.phase === 'draft').length"), 1);
    assert(await evaluate("guruGptLegalDossier(guruGptCardSubject('returns')).fulfilment.sources.some(source => source.source.startsWith('approved.offer.') && source.value.startsWith('Предложенный текст'))"));
    assert(await evaluate("g2LegalAiPayload().pages.some(page => page.id === 'card-legal-offer' && page.sources.some(source => source.text === 'Ручные условия оферты'))"));
    assert(await evaluate("g2LegalAiPayload().pages.some(page => page.id === 'card-28' && page.sources.some(source => source.text === 'Ранее согласованные способы оплаты'))"));
    await openCard("card-legal-returns", query(article("card-legal-returns") + " [data-gpt-card-open=returns]"));
    await click(article("card-legal-returns") + " [data-gpt-card-open=returns]");
    await waitFor("typeof releaseLegalDraft === 'function'");
    await run(field => {
      const control = document.querySelector(field);
      control.value = "Возврат, актуальная редакция";
      control.dispatchEvent(new Event("input", { bubbles: true }));
      return true;
    }, h1("card-legal-returns"));
    await evaluate("releaseLegalDraft(); true");
    await waitFor("!guruGptCardState.busy");
    assert(await evaluate("guruGptCardReview(guruGptCardState.productId).items.some(item => item.key === 'legal_returns_process' && !item.value && item.missing[0].includes('Связанное поле'))"));

    const persisted = () => {
      const privacy = findCard("card-29");
      return { id: privacy.pageRows[0].id, body: privacy.pageRows[0].body, proof: privacy.pageRows[0].contextFields.policy_legal__proof,
        decisions: ["card-29", "card-35", "card-36", "card-37"].map(id => [findCard(id).siteAuditDecisionV631, findCard(id).notes]),
        conditions: Object.fromEntries(Object.entries(findCard("card-7").megaMarketing.platformV2)
          .filter(([key]) => /^(legal[A-Z]|collectsPersonalDataV1|siteCheckoutV1)/.test(key))),
        archivedFooter: findCard("card-36").footerV130, zone: findCard("card-35").cookieV130.zone,
        terms: findCard("card-legal-offer").pageRows[0].contextFields.legal_offer_order,
        accepted: guruGptCardReview(guruGptCardSubject("offer").id)?.items
          .filter(item => item.applied && item.confirmedByUser).map(item => [item.id, item.value]) };
    };
    const snapshot = await run(persisted);
    assert.equal(snapshot.id, initial);
    assert.equal(snapshot.body, "Сохранённый текст политики");
    assert.equal(snapshot.proof, "Старая ссылка проверки");
    assert.equal(snapshot.zone, "ru");
    assert.deepEqual(snapshot.archivedFooter, { legalBase: "no", evidence: "Старые доказательства аудита" });
    assert(snapshot.decisions.every(([decision, notes]) => decision === "implemented" && notes.startsWith("Историческая запись")));
    assert.equal(snapshot.conditions.legalAudienceV1, "mixed");
    assert.equal(snapshot.conditions.collectsPersonalDataV1, false);
    assert.equal(snapshot.conditions.siteCheckoutV1, true);
    await waitFor("!_saveTimer && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size");
    assert.deepEqual(await evaluate("legalAuditErrors"), []);
    page.close();
    await openTab();
    await run(async () => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      await openProject("gate1-legal-synthetic");
      activeView = "gate"; activeGateId = "gate-1"; renderGate();
      return true;
    });
    assert.deepEqual(await run(persisted), snapshot);
    await openCard("card-37", query(article("card-37") + " [data-legal-page-model]"));
    assert(await evaluate(query(cssSelector + ' article[data-card="card-37"]') + " !== null"));
    await visitGate("gate-0");
    const agreementId = "card-legal-user-agreement";
    const rulesProfile = "legalSiteFunctionsV1";
    const placement = "legalSiteRulesPlacementV1";
    const statusSelector = '[data-mega-legal-row="user_agreement"] [data-mega-legal-status]';
    const inspect = () => run(() => {
      const model = deriveLegalPages(state);
      const row = model.rows.find(row => row.id === "user_agreement");
      return { decision: row.decision, required: model.pages.some(page => page.id === row.id),
        visible: g2LegalVisibleIds().includes("legal_user_agreement"), status: findCard(row.auditCardId).status };
    });
    for (const [value, label, decision] of [
      ["", "Не известно", "unknown"], ["informational", "Не требуется", "not_required"],
      ["own_shop", "Не требуется", "not_required"], ["service", "Рекомендуется", "recommended"],
      ["ugc", "Рекомендуется", "recommended"], ["aggregator", "Не известно", "unknown"],
      ["consumer_aggregator", "Рекомендуется", "recommended"],
    ]) {
      await answer(rulesProfile, value);
      assert.equal(await evaluate(query(statusSelector) + ".textContent.trim()"), label);
      assert.deepEqual(await inspect(), { decision, required: false, visible: false, status: "not_required" });
    }
    await answer(rulesProfile, "social_network");
    assert.equal(await evaluate("g2LegalVisibleIds().includes('legal_user_agreement')"), true);
    assert.match(await evaluate("g2LegalVerdict(G2L_ITEMS.find(item => item.id === 'legal_user_agreement')).result"), /где опубликованы/);
    await answer(rulesProfile, "digital_platform");
    await answer(placement, "page");
    await run(() => {
      const input = document.querySelector('[data-mega-url-group="fixed"][data-mega-url-id="user_agreement"]');
      input.value = "https://audit.example.test/rules";
      input.dispatchEvent(new Event("input", { bubbles: true }));
      input.dispatchEvent(new Event("change", { bubbles: true }));
      return true;
    });
    assert.equal(await rule("user_agreement"), "required");
    assert.equal((await inspect()).required, true);
    await openCard(agreementId, query(article(agreementId) + " [data-gpt-card-open=user_agreement]"));
    const agreementRowId = await evaluate("findCard('card-legal-user-agreement').pageRows[0].id");
    await click(article(agreementId) + " [data-gpt-card-open=user_agreement]");
    await waitFor("typeof releaseLegalDraft === 'function'");
    await evaluate("releaseLegalDraft(); true");
    await waitFor("!guruGptCardState.busy");
    const request = await evaluate("legalCalls.find(call => call.page?.kind === 'user_agreement')");
    assert.equal(request.page.url, "https://audit.example.test/rules");
    assert(request.requirements.some(requirement => requirement.law.includes("289-ФЗ")));
    await click(article(agreementId) + " [data-gpt-draft-apply-v3]");
    assert.match(await evaluate("findCard('card-legal-user-agreement').pageRows[0].h1"), /user_agreement/);
    await click(article(agreementId) + ' [data-g1-site-audit-decision-v631="implemented"]');
    assert.equal((await inspect()).status, "ready");
    await visitGate("gate-0");
    await run(() => {
      const platform = findCard("card-7").megaMarketing.platformV2;
      platform.extra.push({ id: "ua-legacy-extra", name: "Пользовательское соглашение", url: "https://audit.example.test/rules", manualV2: true });
      platform.extra.push({ id: "ua-archive-extra", name: "Пользовательское соглашение", url: "https://audit.example.test/archive-rules", manualV2: true });
      megaPlatformMigrateUrls(state);
      return true;
    });
    assert(await evaluate("!megaPlatformAllPages().some(row => row.id === 'ua-legacy-extra') && megaPlatformAllPages().some(row => row.id === 'ua-archive-extra')"));
    await run(() => {
      const input = document.querySelector('[data-mega-url-id="user_agreement"]');
      input.value = "https://audit.example.test/rules#new";
      input.dispatchEvent(new Event("input", { bubbles: true }));
      input.dispatchEvent(new Event("change", { bubbles: true }));
      return true;
    });
    assert.equal((await inspect()).status, "in_progress");
    await visitGate("gate-2");
    const agreementStep = '[data-g2sb-step-id="legal_user_agreement"]';
    assert(await evaluate(query(agreementStep)));
    await click(agreementStep + " [data-g2l-pages] [data-open-audit-page]");
    await waitFor("guruRenderedGateId === 'gate-1' && " + query(article(agreementId) + " [data-legal-page-model]"));
    await visitGate("gate-0");
    await answer(placement, "offer");
    assert(await evaluate("!document.querySelector('[data-mega-legal-row=user_agreement] input[data-mega-url-id]')"));
    assert.equal((await inspect()).required, false);
    await openCard(agreementId, query(article(agreementId) + " [data-open-audit-page=card-legal-offer]"));
    assert(await evaluate("!" + query(article(agreementId) + " [data-gpt-card-open]")));
    await click(article(agreementId) + " [data-open-audit-page=card-legal-offer]");
    await waitFor(query(article("card-legal-offer") + " [data-page-context-key=legal_offer_site_rules]"));
    await visitGate("gate-2");
    assert.equal(await evaluate(query(agreementStep + " [data-g2l-pages] [data-open-audit-page]") + ".dataset.openAuditPage"), "card-legal-offer");
    assert(await evaluate("g2LegalAiPayload().pages.filter(page => page.urls.includes('https://audit.example.test/offer')).length === 1"));
    assert(await evaluate("g2LegalAiPayload().pages.find(page => page.id === 'card-legal-offer').requirements.some(req => req.law.includes('289-ФЗ'))"));
    await waitFor("!_saveTimer && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size");
    page.close();
    await openTab();
    await run(async () => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      await openProject("gate1-legal-synthetic");
      return true;
    });
    assert.equal(await evaluate("findCard('card-legal-user-agreement').pageRows[0].id"), agreementRowId);
    assert.match(await evaluate("findCard('card-legal-user-agreement').pageRows[0].h1"), /user_agreement/);
    assert.equal(await evaluate("megaPlatformUrl('fixed','user_agreement',state)"), "https://audit.example.test/rules#new");
    assert.equal(await evaluate("deriveLegalPages(state).rows.find(row => row.id === 'user_agreement').placement"), "offer");
    assert(await evaluate("findCard('card-7').megaMarketing.platformV2.extra.some(row => row.id === 'ua-legacy-extra')"));
    console.log("PASS browser agreement scenarios, Gate 0 field, Gate 1 editor/AI, full-address freshness, Gate 2 route, shared offer and durable reopen");
    assert.deepEqual(await evaluate("legalAuditErrors"), []);
    console.log("PASS legal applicability: titles and order, Gate 0 field focus, B2B/B2C and data rules, shared display typography, AI workflow and durable reopen");
    if (new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("window.GURU_BUILD_INFO.version"));
  } finally {
    page?.close();
    await browser.call("Target.disposeBrowserContext", { browserContextId });
    browser.close();
  }
}
if (browserRun || footerBrowserRun) await browserTest();

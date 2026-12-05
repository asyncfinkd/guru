// Gate 3 → Gate 4 · утверждённый план Поиска (продукт и компания) на синтетике, Node без сервера.
import { readFileSync } from "node:fs";
import vm from "node:vm";

const root = new URL("../", import.meta.url);
const read = (file) => readFileSync(new URL(file, root), "utf8");
const assert = (condition, message) => { if (!condition) throw new Error(message); };

// The module and the plan layer are sections at the end of existing build files (no new runtime files).
const COMPANY_MARK = "/* Gate 3 · Поисковая реклама компании (Яндекс Директ · Поиск).";
const PLAN_MARK = "/* Gate 3 → Gate 4 · утверждённый план поисковой кампании Яндекс Директа.";
const section = (file, mark) => { const text = read(file); const at = text.indexOf(mark); assert(at > 0, mark + " in " + file); return text.slice(at); };
// Wiring: the plan layer is the last section of gate5-optimization.js, so it wraps its renderGate5YandexImport.
const g5Source = read("gate5-optimization.js");
assert(g5Source.indexOf(PLAN_MARK) > g5Source.lastIndexOf("renderGate5YandexImport=function"), "plan layer follows the Gate 4 import override");

// Typos in the shared launch checklist are fixed; meaning and item count are unchanged.
const app = read("app.js");
for (const typo of ["пищим", "Другово", "при отсутствия", "Для обучение", "конверсий а так"]) assert(!app.includes(typo), "typo left: " + typo);
for (const fixed of ["В название мы пишем, каким каналом, что продвигаем", "В название мы пишем сегмент ключевых слов",
  "из любого другого региона", "при отсутствии тотального контроля", "Для обучения алгоритма", "минимум 10 конверсий, а лучше 20–50"])
  assert(app.includes(fixed), "fixed text missing: " + fixed);

// Real Gate 4 plan comparison from gate5-optimization.js.
const g5 = read("gate5-optimization.js");
const slice = (name) => { const start = g5.indexOf(`function ${name}(`); return g5.slice(start, g5.indexOf("\nfunction ", start + 10)); };

const escape = (value) => String(value ?? "").replace(/[&<>"]/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[ch]);
const productKey = "p1_search";
const workspace = {
  project: { id: "synthetic" },
  gate4Production: { campaigns: {
    [productKey]: { decision: "", product: "p1", campaignName: "Поиск Ремень", budget: "8400 ₽ в месяц" },
    p2_search: { decision: "", product: "p2", campaignName: "Поиск Кошелёк" },
  } },
  gate4SearchBuild: { p1: { groupRows: [{ groupId: "g" }], settings: { dateFrom: "2026-12-01", dateTo: "2026-12-14" } } },
  gate5: { campaignRegistry: [
    { id: "g5-p1", name: "Поиск Ремень", platform: "Яндекс Директ", type: "Поиск", product_id: "p1" },
    { id: "g5-p2", name: "Поиск Кошелёк", platform: "Яндекс Директ", type: "Поиск", product_id: "p2" },
    { id: "g5-co", name: "Поиск Компания", platform: "Яндекс Директ", type: "Поиск" },
    { id: "g5-rsya", name: "РСЯ", platform: "Яндекс Директ", type: "РСЯ", product_id: "p1" },
  ], periodSnapshots: [] },
};
let summary = { groups: 1, budget: 8400, budgetKnown: 1, hasCompleteClicks: true, weekly: { base: 2.425 } };
const listeners = [];
const context = {
  console, Map, Set, JSON, Date, Number, String, Array, Object, Math, RegExp, Intl, structuredClone, Error,
  state: workspace, activeProjectId: "synthetic",
  escapeHtml: escape, escapeAttr: escape,
  guruGateLabel: (id) => ({ "gate-1": "Gate 1", "gate-2": "Gate 2", "gate-4": "Gate 3", "gate-5": "Gate 4" })[id] || "Gate",
  normalizeAspectKey: (value) => String(value || "").toLowerCase(),
  gate5CampaignProductIdV230: (campaign) => String(campaign?.product_id || campaign?.productId || ""),
  g2directFieldValue: (key) => key === "currency" ? "Российский рубль" : "",
  g2ypSource: () => ({ goal: { entryId: "e1", goalId: "77", name: "Заявка" } }),
  g4sbV419Period: () => ({ start: { iso: "2026-12-01" }, end: { iso: "2026-12-14" }, days: 14, budgetDays: 30, source: "Настройки кампании Поиска" }),
  g4sbV405LaunchSummaryData: () => summary,
  g4sbV407SavedDuplicateCount: () => 0,
  g4sbV419ForecastTotals: () => ({ impressions: summary.groups ? 4000 : null, clicks: summary.groups ? 210 : null, budget: summary.groups ? 8400 : null }),
  g4CampaignStateKey: (product, channelKey) => `${product}_${channelKey}`,
  g4IsYandexSearchChannel: (channel) => channel?.launchType === "search",
  g4sbStepHtml: (product, num, title, meta, key, open, body) => `<article data-g4sb-step="${key}" data-meta="${escape(meta)}">${body}</article>`,
  g4Gate3MapTargetLinkV290: (target, label) => `<a data-gate="${target.gateId}">${label}</a>`,
  guruV194Product: (id) => ({ p1: { id: "p1", categoryId: "cat1" }, pu: { id: "pu", categoryId: "" } })[id] || null,
  guruGate1FinalConfirmedV259: (product) => product?.id === "pu" ? [{ value: "a" }, { value: "b" }] : [],
  document: { addEventListener: (type, fn) => listeners.push([type, fn]), querySelector: () => null },
  CSS: { escape: (value) => value },
};
// The original campaign writer rebuilds product records from its own field list.
context.g4EnsureLaunchCampaigns = () => {
  const campaigns = context.state.gate4Production.campaigns;
  for (const [key, record] of Object.entries(campaigns)) {
    if (!record.product) continue;
    campaigns[key] = { decision: record.decision || "", product: record.product, campaignName: record.campaignName || "", budget: record.budget || "" };
  }
  return campaigns;
};
context.g4sbSearchChannelCardHtml = (channel, campaign, index, product) =>
  `<article><div><button data-g4sb-step="launch"></button><div class="g1-empty">В Gate 1 пока нет заполненной семантики (сегменты, JTBD, фразы) ни по одному товару этого направления.</div></div>\n  </article>`;
// Summary line «Бюджет … за период» (app.js g4sbV419DirectMetricsHtml): stub prints the budget it receives.
context.g4sbV419DirectMetricsHtml = (summary) => `budget=${summary.budget}`;
// The 5A read view renders from structuredClone(state) (gate4-five-a.js).
context.g4FiveReadViewV523 = (render) => { const original = context.state; context.state = structuredClone(original); try { return render(); } finally { context.state = original; } };
vm.createContext(context);
vm.runInContext(`${slice("g5EvalCampaignTools")}\n${slice("g5EvalPlan")}`, context, { filename: "gate5-optimization.js#plan" });
vm.runInContext(section("gate5-optimization.js", PLAN_MARK), context, { filename: "gate5-optimization.js#search-plan" });
const run = (code) => vm.runInContext(code, context);
const records = workspace.gate4Production.campaigns;

// Proposal: monthly forecast scaled to the period exactly as the Gate 3 control plan does.
const proposal = run("g4spProductProposal('p1')");
assert(proposal.ready && proposal.plan.clicks === 98 && proposal.plan.spend === 3920 && proposal.plan.impressions === 1867 &&
  proposal.plan.conversions === 4.85, "product proposal: " + JSON.stringify(proposal.plan));

// A default period («from today») is not a campaign plan: approval needs explicit dates.
const periodStub = context.g4sbV419Period;
context.g4sbV419Period = () => ({ ...periodStub(), source: "30-дневная база текущего бюджета" });
assert(!run("g4spProductProposal('p1')").ready && run("g4spProductProposal('p1')").missing[0].startsWith("даты начала"), "default period blocks approval");
context.g4sbV419Period = periodStub;

// Before approval Gate 4 has nothing comparable and nothing was written.
const observation = (campaignId, productId, overrides = {}) => ({ campaign: workspace.gate5.campaignRegistry.find((row) => row.id === campaignId),
  tool: "yandex_search", productId, periodStart: "2026-12-01", periodEnd: "2026-12-14", currency: "RUB", timeZone: "Europe/Moscow", definition: "Конверсии", ...overrides });
assert(!run(`g5EvalPlan(${JSON.stringify(observation("g5-p1", "p1"))})`).comparable, "no plan before approval");
assert(!("tool" in records[productKey]), "rendering/proposal does not write");

// Approve the product plan; currency from Gate 2 is normalised to ISO.
const result = run(`g4spApprove(${JSON.stringify(productKey)}, { productId: "p1" })`);
assert(result.ok, "approve product: " + JSON.stringify(result));
const plan = records[productKey];
assert(plan.tool === "yandex_search" && plan.currency === "RUB" && plan.timeZone === "Europe/Moscow" && plan.conversionDefinition === "Конверсии" &&
  plan.conversionKind === "lead" && plan.spend === 3920 && plan.clicks === 98 && plan.planGoalV1?.goalId === "77", "approved fields: " + JSON.stringify(plan));
assert(plan.budget === "8400 ₽ в месяц" && plan.campaignName === "Поиск Ремень", "user campaign fields untouched");

// The original writer rebuilds the record; the plan layer keeps the approved plan in the same record.
run("g4EnsureLaunchCampaigns()");
assert(records[productKey].spend === 3920 && records[productKey].periodStart === "2026-12-01" && records[productKey].tool === "yandex_search", "plan survives writer rebuild");
assert(!("tool" in records.p2_search), "other product record untouched");

// Link to Gate 4 campaigns: only same-scope Yandex search campaigns can be linked; one campaign per plan.
run(`g4spLink(${JSON.stringify(productKey)}, { productId: "p1" }, "g5-p2")`);
run(`g4spLink(${JSON.stringify(productKey)}, { productId: "p1" }, "g5-co")`);
run(`g4spLink(${JSON.stringify(productKey)}, { productId: "p1" }, "g5-rsya")`);
assert(workspace.gate5.campaignRegistry.every((row) => !row.implementationKeysByTool), "foreign-scope or non-search campaigns cannot be linked");
run(`g4spLink(${JSON.stringify(productKey)}, { productId: "p1" }, "g5-p1")`);
assert(workspace.gate5.campaignRegistry.find((row) => row.id === "g5-p1").implementationKeysByTool.yandex_search === productKey, "product campaign linked");

// A legacy link stored only in implementationKey is removed for this tool when another campaign is chosen;
// the legacy field itself and links of other tools are kept.
workspace.gate5.campaignRegistry.push({ id: "g5-legacy", name: "Старая", platform: "Яндекс Директ", type: "Поиск", product_id: "p1",
  implementationKey: productKey, implementationKeysByTool: { yandex_rsya: "other" } });
run(`g4spLink(${JSON.stringify(productKey)}, { productId: "p1" }, "g5-p1")`);
const legacy = workspace.gate5.campaignRegistry.find((row) => row.id === "g5-legacy");
assert(legacy.implementationKey === productKey && legacy.implementationKeysByTool.yandex_search === "" && legacy.implementationKeysByTool.yandex_rsya === "other", "legacy link unlinked for this tool only");
assert(run(`g4spLinkedCampaign(${JSON.stringify(productKey)}, "p1")`).id === "g5-p1", "selected campaign is the only link");
workspace.gate5.campaignRegistry.pop();

// Gate 4 comparison uses the approved plan only when period/currency/zone/definition match the report.
const comparable = run(`g5EvalPlan(${JSON.stringify(observation("g5-p1", "p1"))})`);
assert(comparable.comparable && comparable.source.spend === 3920, "Gate 4 compares with the approved plan");
for (const change of [{ periodEnd: "2026-12-15" }, { currency: "USD" }, { timeZone: "Asia/Omsk" }, { definition: "Покупки" }])
  assert(!run(`g5EvalPlan(${JSON.stringify(observation("g5-p1", "p1", change))})`).comparable, "mismatch is not comparable: " + JSON.stringify(change));

// Forecast change does not alter the approved plan; re-approval keeps the previous version in history.
summary = { ...summary, budget: 12000 };
context.g4sbV419ForecastTotals = () => ({ impressions: 5000, clicks: 300, budget: 12000 });
assert(run(`g4spStatus(state.gate4Production.campaigns[${JSON.stringify(productKey)}], g4spProductProposal('p1'))`).label === "Прогноз изменился после утверждения", "stale plan is flagged");
assert(records[productKey].spend === 3920, "approved plan is frozen");
run(`g4spApprove(${JSON.stringify(productKey)}, { productId: "p1" })`);
assert(records[productKey].spend === 5600 && records[productKey].planHistoryV1.length === 1 && records[productKey].planHistoryV1[0].spend === 3920, "re-approval with history");

// Context validation: no ISO currency → no approval.
records[productKey].planDraftV1 = { currency: "рубли" };
assert(!run(`g4spApprove(${JSON.stringify(productKey)}, { productId: "p1" })`).ok, "invalid currency blocks approval");
records[productKey].planDraftV1 = {};

// Company plan lives in its own record (product ""), isolated from products.
context.g4csImplementation = () => ({ id: "impl", name: "Поиск · Компания", searchBuildV1: {} });
context.g4csBuild = (implementation) => implementation.searchBuildV1;
context.g4csGroups = () => [{ id: "cg" }];
context.g4csTotals = () => ({ impressions: 6000, clicks: 300, budget: 9000, leads: 12 });
context.g4csImplementation = (() => { const impl = { id: "impl", name: "Поиск · Компания", searchBuildV1: { settings: { dateFrom: "2026-12-01", dateTo: "2026-12-30" } } }; return () => impl; })();
assert(run('g4spApprove(G4SP_COMPANY_KEY, { productId: "" })').ok, "approve company plan");
assert(records.company__yandex_search.product === "" && records.company__yandex_search.spend === 9000 && records.company__yandex_search.campaignName === "Поиск · Компания", "company record");
run('g4spLink(G4SP_COMPANY_KEY, { productId: "" }, "g5-p1")');
assert(workspace.gate5.campaignRegistry.find((row) => row.id === "g5-p1").implementationKeysByTool.yandex_search === productKey, "company link cannot take a product campaign");
run('g4spLink(G4SP_COMPANY_KEY, { productId: "" }, "g5-co")');
assert(run(`g5EvalPlan(${JSON.stringify(observation("g5-co", "", { periodEnd: "2026-12-30" }))})`).comparable, "company plan comparable in Gate 4");
assert(run("g4spImportPlans({ tool: 'yandex_search', scope: 'company', productId: '' })").map(([key]) => key).join() === "company__yandex_search", "import context: company plans only");
assert(run("g4spImportPlans({ tool: 'yandex_search', scope: 'product', productId: 'p2' })").length === 0, "import context: no foreign product plans");
assert(run("g4spImportPlans({ tool: 'yandex_rsya', scope: 'product', productId: 'p1' })").length === 0, "import context: tool must match");

// Summary period budget uses the approved-plan formula; same basis → unchanged; source summary untouched.
const summaryInput = { budget: 8400, budgetKnown: 1 };
assert(run(`g4sbV419DirectMetricsHtml(${JSON.stringify(summaryInput)}, { days: 14, budgetDays: 30 }, {})`) === "budget=3920", "period budget scaled like the plan");
assert(run(`g4sbV419DirectMetricsHtml(${JSON.stringify(summaryInput)}, { days: 30, budgetDays: 30 }, {})`) === "budget=8400", "30-day period unchanged");
assert(summaryInput.budget === 8400, "summary object not mutated");

// Runtime Gate 1 phrase projections (non-enumerable, never saved) are visible inside the 5A read view clone.
const runtimeRow = workspace.gate4SearchBuild.p1.groupRows[0];
let runtimeValue = [{ kw: "кожаный ремень", forecastClicks: "150" }, { kw: "купить ремень", forecastClicks: "60" }];
Object.defineProperty(runtimeRow, "demandRows", { configurable: true, enumerable: false, get() { return runtimeValue; }, set(next) { runtimeValue = next; } });
const savedJson = JSON.stringify(workspace.gate4SearchBuild);
assert(run("g4FiveReadViewV523(() => state.gate4SearchBuild.p1.groupRows[0].demandRows.length)") === 2, "read view keeps runtime phrase rows");
assert(run("g4FiveReadViewV523(() => { state.gate4SearchBuild.p1.groupRows[0].demandRows[0].kw = 'изменено в клоне'; return true; })") && runtimeValue[0].kw === "кожаный ремень", "clone edits do not reach live rows");
assert(JSON.stringify(workspace.gate4SearchBuild) === savedJson && !Object.keys(runtimeRow).includes("demandRows"), "runtime rows stay unsaved and non-enumerable");

// Product search card: plan step after launch; uncategorised product gets the actual reason instead of «no phrases».
const card = run("g4sbSearchChannelCardHtml({ launchType: 'search', key: 'search' }, {}, 0, 'pu')");
assert(card.includes('data-g4sb-step="plan"'), "plan step is added to the product search card");
assert(card.includes("Подтверждённые фразы продукта есть (2), но продукт не отнесён к категории") && !card.includes("пока нет заполненной семантики"), "uncategorised notice");
const categorised = run("g4sbSearchChannelCardHtml({ launchType: 'search', key: 'search' }, {}, 0, 'p1')");
assert(categorised.includes("пока нет заполненной семантики"), "other cases keep the original message");
assert(listeners.map(([type]) => type).sort().join() === "change,click", "plan listeners registered once");

console.log("PASS gate4-search-plan: wiring, typos, proposal per period, approval fields, writer rebuild, history, Gate 4 comparability (real g5EvalPlan), scope isolation, import context, uncategorised notice");

/* ---------- Рабочий браузерный режим: GURU_SEARCH_PLAN_BROWSER=1 ----------
   Свежий BrowserContext, только синтетический проект, без внешних запросов. */
class Cdp {
  constructor(url) {
    this.ws = new WebSocket(url); this.id = 0; this.pending = new Map();
    this.ready = new Promise((resolve, reject) => { this.ws.onopen = resolve; this.ws.onerror = reject; });
    this.ws.onmessage = (event) => {
      const message = JSON.parse(event.data), task = this.pending.get(message.id);
      if (!task) return;
      clearTimeout(task.timer); this.pending.delete(message.id);
      message.error ? task.reject(Error(message.error.message)) : task.resolve(message.result);
    };
  }
  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      const id = ++this.id;
      const timer = setTimeout(() => { this.pending.delete(id); reject(Error("CDP timeout " + method)); }, 20000);
      this.pending.set(id, { resolve, reject, timer });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }
}

// Выполняется в странице: синтетический проект, продукт и компания проходят Gate 1 → 2 → 3 → 4.
async function browserScenario() {
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const until = async (fn, label) => { for (let i = 0; i < 100; i++) { try { if (fn()) return; } catch {} await wait(80); } throw Error("timeout: " + label); };
  const check = (condition, message) => { if (!condition) throw Error(message); };
  const id = "search-plan-synthetic";
  rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
  scheduleCloudSync = () => {}; scheduleProjectsCloudSync = () => {};
  const meta = { id, name: "Синтетика Поиск", lifecycleStatus: "active", createdAt: "2026-01-01" };
  projects = [meta]; activeProjectId = id; state = createFreshWorkspace(meta);
  state.project.productRegistryV185 = [...(state.project.productRegistryV185 || []), { id: "cat1", name: "Аксессуары" }];
  for (const [pid, name] of [["p1", "Ремень"], ["p2", "Кошелёк"]]) state.project.catalogItemsV189.push({ id: pid, name, continuum: "product", categoryId: "cat1" });
  const store = megaPlatformCategoryStore(state); store.categoryIdsByProduct.p1 = ["cat1"]; store.categoryIdsByProduct.p2 = ["cat1"];
  guruV194Ui(state).selectedProductId = "p1"; guruV194Ui(state).selectedCategoryId = "cat1";
  megaPlatformSetUrl("fixed", "home", "https://shop.example.test/", state);
  for (const pid of ["p1", "p2"]) megaPlatformSetUrl("products", pid, "https://shop.example.test/" + pid, state);
  const add = (pid, field, value, details = {}) => state.project.gate0ScopedValuesV194.push({ id: (pid || "co") + "-" + field, project_id: id,
    scope: pid ? "product" : "project", product_id: pid, category_id: "", field, value, ...details });
  add("p1", "jtbd", "Подобрать ремень", { confirmation_status: "confirmed" });
  add("p1", "keyword_foundation", "", { keywords: ["кожаный ремень", "купить ремень"].map((v, i) => ({ id: "k" + i, value: v, status: "confirmed" })) });
  add("p2", "jtbd", "Выбрать кошелёк", { confirmation_status: "confirmed" });
  add("p2", "keyword_foundation", "", { keywords: ["кожаный кошелёк"].map((v, i) => ({ id: "w" + i, value: v, status: "confirmed" })) });
  add("", "company_offer", "Кожаные аксессуары", { offer: { rational: "Гарантия 2 года", cta: "Выбрать" } });
  guruCompanyKeywordFoundationRecordV351(state, true).keywords = ["магазин кожаных аксессуаров", "кожаный ремень"].map((v, i) => ({ id: "c" + i, value: v, status: "confirmed" }));
  g2directData(state, true).fields = { currency: "Российский рубль" };
  const item = guruGate1FinalPainContextV259(guruV194Product("p1", state), true).itemData;
  item.demandRows = [{ kw: "кожаный ремень", vol: "3000", forecastClicks: "150", forecastBudget: "6000" }, { kw: "купить ремень", vol: "1000", forecastClicks: "60", forecastBudget: "2400" }];
  state.gate5 = { ...(state.gate5 || {}), campaignRegistry: [
    { id: "g5-p1", name: "Поиск · Ремень", platform: "Яндекс Директ", type: "Поиск", cabinetId: "501", product_id: "p1" },
    { id: "g5-p2", name: "Поиск · Кошелёк", platform: "Яндекс Директ", type: "Поиск", cabinetId: "502", product_id: "p2" },
    { id: "g5-co", name: "Поиск · Компания", platform: "Яндекс Директ", type: "Поиск", cabinetId: "503" }], periodSnapshots: [] };
  els.launcher.hidden = true; els.appShell.hidden = false; activeView = "gate"; activeGateId = "gate-4";
  const d = ensureGate4SearchBuild("p1");
  d.settings = { ...(d.settings || {}), dateFrom: "2026-12-01", dateTo: "2026-12-14" };
  d.searchStepOpen = { clusters: true, launch: false, plan: true };
  renderGate(); saveProjects();

  // Продукт · Gate 3: группа JTBD сохраняется штатной кнопкой.
  const host = () => document.querySelector('[data-g4five-tool-v523="yandex_search"]');
  await until(() => host(), "product search host");
  host().closest("details").open = true;
  if (!host().querySelector("[data-g4sb-step]")) host().querySelector("[data-g4camp-toggle]").click();
  await until(() => host().querySelector('[data-g4sb-step="clusters"]'), "product steps");
  const jtbd = g4sbV166DirectionJtbds("p1")[0];
  check(jtbd?.text === "Подобрать ремень", "product JTBD from Gate 0");
  g4sbV166ActivateDraft("p1", d, jtbd);
  Object.assign(d.clusterDraft, { minus: "бесплатно", callouts: ["Ручная работа", "Гарантия", "Доставка", "Упаковка"] });
  guruInvalidateGateViewCache(); renderGate();
  await until(() => host()?.querySelector('textarea[data-g4sb-ad-pool-kind="headlines"][data-g4sb-ad-pool-index="0"]'), "ad editor");
  const fill = (kind, index, value) => { const el = host().querySelector(`textarea[data-g4sb-ad-pool-kind="${kind}"][data-g4sb-ad-pool-index="${index}"][data-g4sb-ad-variant-index="0"]`);
    el.value = value; el.dispatchEvent(new Event("input", { bubbles: true })); el.dispatchEvent(new Event("change", { bubbles: true })); };
  fill("headlines", 0, "Ремни из натуральной кожи"); fill("texts", 0, "Гарантия 2 года. Доставка по Москве.");
  host().querySelector("[data-g4sb-ad-card-add]").click();
  await until(() => host().querySelector('textarea[data-g4sb-ad-pool-kind="headlines"][data-g4sb-ad-pool-index="1"]'), "second ad");
  fill("headlines", 1, "Кожаный ремень ручной работы"); fill("texts", 1, "Подберём ремень к костюму за 5 минут.");
  await until(() => host().querySelector("[data-g4sb-draft-save]")?.disabled === false, "group save enabled");
  // The fixation anchor is measured only after the card is really in the viewport.
  const saveButton = host().querySelector("[data-g4sb-draft-save]");
  const anchorCard = saveButton.closest(".g4-v166-jtbd[data-g4sb-jtbd-id]");
  const anchorSelector = `.g4-v166-jtbd[data-g4sb-product="p1"][data-g4sb-jtbd-id="${CSS.escape(anchorCard.dataset.g4sbJtbdId)}"]`;
  // Open closed groups as a user does: the summary click stores the disclosure preference.
  for (let node = saveButton.parentElement; node; node = node.parentElement)
    if (node.tagName === "DETAILS" && !node.open) node.querySelector(":scope > summary").click();
  await wait(50);
  saveButton.scrollIntoView({ block: "center" });
  await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  const anchorBefore = anchorCard.getBoundingClientRect().bottom;
  const scrollBefore = scrollY;
  check(anchorBefore > 0 && anchorBefore <= innerHeight, "fixation card is visible before saving: " + anchorBefore);
  saveButton.click();
  await until(() => d.groupRows.length === 1, "fixed product group");
  await wait(200);
  const anchorAfter = document.querySelector(anchorSelector)?.getBoundingClientRect().bottom;
  check(Math.abs(anchorAfter - anchorBefore) <= 4, `fixation keeps the card in place: ${anchorBefore} -> ${anchorAfter} ` + JSON.stringify([scrollBefore, scrollY, [...document.querySelectorAll(anchorSelector)].length, (() => { const out = []; for (let n = document.querySelector(anchorSelector)?.parentElement; n; n = n.parentElement) if (n.tagName === "DETAILS") out.push([n.className.toString().slice(0, 30), n.open]); return out; })()]));

  // The saved group's canonical source controls which approved wording reaches each ad tool.
  { const saved = state;
    try {
      state = structuredClone(saved);
      (state.gate4Production ||= {}).messagingV1 = { company: null, byProduct: { p1: { stagesV8: {
        consider: { selected: 0, variants: [{ text: "Синтетический выбор ремня" }] },
        discover: { selected: 0, variants: [{ text: "Синтетическое знакомство с ремнём" }] } } },
        p2: { stagesV8: { consider: { selected: 0, variants: [{ text: "Синтетический выбор кошелька" }] } } } } };
      state.project.gate0ScopedValuesV194.push(
        { id: "p1-offers", project_id: id, scope: "product", product_id: "p1", category_id: "", field: "offers",
          value: "Кожаный ремень на заказ", offer: { rational: "Служит годами", cta: "Заказать" }, confirmation_status: "confirmed" },
        { id: "p1-segments", project_id: id, scope: "product", product_id: "p1", category_id: "", field: "segments",
          value: "Мужчины 25–45, деловой стиль", confirmation_status: "confirmed" },
        { id: "p1-usp", project_id: id, scope: "product", product_id: "p1", category_id: "", field: "usp",
          value: "Пошив по меркам за три дня", confirmation_status: "confirmed" });
      const model = g4MessageModel("product", guruV194Product("p1", state));
      const binding = g4MessageBindingSnapshot(model);
      const record = state.gate4Production.messagingV1.byProduct.p1;
      const lines = g4MessageDraftChoices(record);
      const group = state.gate4SearchBuild.p1.groupRows[0];
      check(group.messageJtbdRecordIdV1 === "p1-jtbd", "new Search group stores the canonical JTBD");
      const isolatedBuild = state.gate4SearchBuild.p1;
      const groupBefore = JSON.stringify(group);
      isolatedBuild.clusterDraft = { editingClusterId: group.groupId, jtbdId: "obsolete-alias", open: true };
      check(g4sbSaveClusterDraft("p1", isolatedBuild) === null && isolatedBuild.clusterDraft.validationError &&
        JSON.stringify(group) === groupBefore, "obsolete Search draft cannot overwrite a confirmed group binding");
      check(!g4sbV398AdPrompt("p1", group, "Подобрать ремень").includes("Итоговое сообщение"),
        "unproven historical message stays outside the advertising prompt");
      record.approved = { reviewBindingV1: binding, stageMessages: lines.map(line => ({
        ...line, sourceBindingV1: binding,
      })) };
      const search = g4sbV398AdPrompt("p1", group, "Подобрать ремень");
      const variants = g4sbV443AdVariantsPrompt("p1", group, "Подобрать ремень", 0);
      const rsya = g4RsyaAdPromptDataV451("p1", { id: "", product_id: "p1", jtbdId: group.jtbdId,
        messageJtbdRecordIdV1: group.messageJtbdRecordIdV1, sourceIds: {} });
      check(search.includes("Итоговое сообщение этапа «Выбор»: Синтетический выбор ремня"), "search prompt carries the product message");
      check(variants.includes("Итоговое сообщение этапа «Выбор»: Синтетический выбор ремня"), "search variants prompt carries the product message");
      check(rsya.ready, "RSYA prompt is ready from Gate 0 sources: " + JSON.stringify(rsya.missing));
      check(rsya.prompt.includes("JTBD: Подобрать ремень") && rsya.prompt.includes("Итоговое сообщение этапа «Знакомство»: Синтетическое знакомство с ремнём"),
        "RSYA prompt carries the Gate 0 JTBD and the product message");
      check(g4ProductStageMessageV1("p2", "consider") === "Синтетический выбор кошелька" && !search.includes("кошелька") &&
        !variants.includes("кошелька") && !rsya.prompt.includes("кошелька") && !search.includes("«Знакомство»"),
        "no message leaks to another product or stage");
      delete record.approved;
      record.stagesV8 = {};
      check(!g4sbV398AdPrompt("p1", group, "Подобрать ремень").includes("Итоговое сообщение"), "prompt without a selected message is unchanged");
    } finally { state = saved; } }

  // Продукт · первое раскрытие карточки 5A рисуется из клона: сводка и план видят фразы групп.
  check(g4FiveReadViewV523(() => g4sbV405LaunchSummaryData("p1", state.gate4SearchBuild.p1 || ensureGate4SearchBuild("p1"), 0).budget) === 8400, "5A read view keeps the product summary budget");
  check(g4FiveReadViewV523(() => g4spProductProposal("p1").ready) === true, "5A read view: plan can be approved");
  { const pd = ensureGate4SearchBuild("p1"), per = g4sbV419Period("p1", pd), sum = g4sbV405LaunchSummaryData("p1", pd, 0);
    const line = g4sbV419DirectMetricsHtml(sum, per, g4sbV419ControlModel("p1", pd, sum, per));
    check(/3\s?920/.test(line.replace(/\u00a0/g, " ")) && !/8\s?400 ₽ за период/.test(line.replace(/\u00a0/g, " ")), "summary period budget equals the plan basis (3 920 for 14 of 30 days)"); }
  // Продукт · утверждение плана и связь с Gate 4.
  guruInvalidateGateViewCache(); renderGate();
  await until(() => host()?.querySelector("[data-g4sp-block] [data-g4sp-approve]")?.disabled === false, "product approve enabled");
  host().querySelector("[data-g4sp-block] [data-g4sp-approve]").click();
  const productKey = g4CampaignStateKey("p1", g4LaunchChannels().find(g4IsYandexSearchChannel).key);
  await until(() => g4spApproved(g4spRecord(productKey)), "product plan approved");
  const linkSelect = host().querySelector("[data-g4sp-block] [data-g4sp-link]");
  check([...linkSelect.options].map((o) => o.value).join() === ",g5-p1", "product link lists only its own search campaign");
  linkSelect.value = "g5-p1"; linkSelect.dispatchEvent(new Event("change", { bubbles: true }));
  await until(() => state.gate5.campaignRegistry.find((c) => c.id === "g5-p1").implementationKeysByTool?.yandex_search === productKey, "product link");

  // Компания · Gate 3: группа, период, утверждение, связь.
  const slot = () => document.querySelector('[data-g4-promotion-tools="paidSearch"]');
  (state.gate4Production ||= {}).messagingV1 = { ...state.gate4Production.messagingV1, company: { stagesV8: {
    consider: { selected: 0, variants: [{ text: "Синтетическое сообщение компании" }] },
  } } };
  renderGate();
  const searchRow = document.querySelector('[data-g4-promotion-row="paidSearch"]');
  nowGuideOpenAncestors(searchRow);
  searchRow.querySelector('[data-g4-promotion-topic]').click();
  searchRow.querySelector('[data-g4-promotion-plan]').click();
  const searchIdea = state.gate4SmmContentV299.ideas.find(row => row.promotionRowId === "paidSearch");
  // Paid rows render their tool inside the planned idea; the former "open tool" button is not used for them.
  check(searchIdea, "company search idea planned");
  await until(() => slot()?.querySelector('[data-g4-promotion-paid-setup="paidSearch"]'), "company search setup");
  slot().querySelector('[data-g4-promotion-paid-setup="paidSearch"]').click();
  await until(() => document.querySelector("[data-g4cs-root]"), "company module");
  const R = () => document.querySelector("[data-g4cs-root]");
  R().querySelector("[data-g4cs-add-group]").click();
  await until(() => g4csImplementation()?.searchBuildV1?.groups?.length === 1, "company group");
  const gid = g4csImplementation().searchBuildV1.groups[0].id;
  const type = (path, value) => { const el = R().querySelector(`[data-g4cs-field="${path}"]`); el.value = value; el.dispatchEvent(new Event("input", { bubbles: true }));
    if (el.type === "date" || el.tagName === "SELECT") el.dispatchEvent(new Event("change", { bubbles: true })); };
  type(`group.${gid}.name`, "Магазин аксессуаров");
  const phrase = R().querySelector('[data-g4cs-phrase="магазин кожаных аксессуаров"]'); phrase.checked = true; phrase.dispatchEvent(new Event("change", { bubbles: true }));
  await wait(150);
  type(`group.${gid}.forecast.impressions`, "6000"); type(`group.${gid}.forecast.clicks`, "300"); type(`group.${gid}.forecast.cpc`, "30");
  type("settings.cvr", "4"); type("settings.dateFrom", "2026-12-01"); await wait(150); type("settings.dateTo", "2026-12-30"); await wait(150);
  await until(() => R().querySelector("[data-g4sp-block] [data-g4sp-approve]")?.disabled === false, "company approve enabled");
  R().querySelector("[data-g4sp-block] [data-g4sp-approve]").click();
  await until(() => g4spApproved(g4spRecord(G4SP_COMPANY_KEY)), "company plan approved");
  const companySelect = R().querySelector("[data-g4sp-block] [data-g4sp-link]");
  check([...companySelect.options].map((o) => o.value).join() === ",g5-co", "company link lists only company campaigns");
  companySelect.value = "g5-co"; companySelect.dispatchEvent(new Event("change", { bubbles: true }));
  await until(() => state.gate5.campaignRegistry.find((c) => c.id === "g5-co").implementationKeysByTool?.yandex_search === G4SP_COMPANY_KEY, "company link");

  // Gate 4 · факт (синтетические снимки подтверждённого импорта).
  const ev = { tool: "yandex_search", accountId: "acc", currency: "RUB", timeZone: "Europe/Moscow", conversionDefinition: "Конверсии", conversionKind: "lead", confirmed: true };
  state.gate5.periodSnapshots.push(
    { id: "s-p1", campaignId: "g5-p1", periodStart: "2026-12-01", periodEnd: "2026-12-14", impressions: 2000, clicks: 90, spend: 4100, conversions: 4, reportType: "campaign", evaluation: { ...ev, scope: "product", productId: "p1" } },
    { id: "s-co", campaignId: "g5-co", periodStart: "2026-12-01", periodEnd: "2026-12-30", impressions: 5500, clicks: 320, spend: 9400, conversions: 10, reportType: "campaign", evaluation: { ...ev, scope: "company", productId: "" } });
  check(await guruQueueWorkspaceSave({ durable: true }) === true, "durable save completed");
  return { productKey };
}

async function browserVerifyAfterReload(productKey) {
  const check = (condition, message) => { if (!condition) throw Error(message); };
  const product = g4spRecord(productKey), company = g4spRecord(G4SP_COMPANY_KEY);
  check(g4spApproved(product) && product.product === "p1" && product.spend === 3920 && product.clicks === 98 && product.currency === "RUB" &&
    product.timeZone === "Europe/Moscow" && product.periodStart === "2026-12-01" && product.periodEnd === "2026-12-14", "product plan after reload: " + JSON.stringify(product));
  check(g4spApproved(company) && company.product === "" && company.spend === 9000 && company.clicks === 300 && company.conversions === 12, "company plan after reload: " + JSON.stringify(company));
  check(ensureGate4SearchBuild("p1").groupRows.length === 1 && g4csImplementation().searchBuildV1.groups.length === 1, "groups after reload");
  const observation = (snapshotId) => g5EvalObservations(state).find((row) => row.snapshot?.id === snapshotId);
  const compare = (snapshotId, scope) => { const box = document.createElement("div"); const el = g5EvalCard(observation(snapshotId), scope, "compare");
    if (typeof el === "string") box.innerHTML = el; else box.append(el.cloneNode(true));
    return [...box.querySelectorAll("tbody tr")].map((row) => row.textContent.replace(/\s+/g, " ").trim()); };
  const productPlan = g5EvalPlan(observation("s-p1")), companyPlan = g5EvalPlan(observation("s-co"));
  check(productPlan.comparable && productPlan.key === productKey, "product plan comparable in Gate 4");
  check(companyPlan.comparable && companyPlan.key === G4SP_COMPANY_KEY, "company plan comparable in Gate 4");
  const productRows = compare("s-p1", "product"), companyRows = compare("s-co", "company");
  check(productRows.some((row) => row.startsWith("Расход") && row.includes("3 920") && row.includes("4 100")), "product plan vs fact row: " + productRows);
  check(companyRows.some((row) => row.startsWith("Клики") && row.includes("300") && row.includes("320")), "company plan vs fact row: " + companyRows);
  check(!state.gate5.campaignRegistry.find((c) => c.id === "g5-p2").implementationKeysByTool, "P2 campaign untouched");
  check(!Object.values(state.gate4Production.campaigns).some((row) => row.product === "p2" && row.tool), "P2 has no plan");
  return GURU_BUILD_INFO.version;
}

async function runBrowser() {
  const debug = "http://127.0.0.1:" + process.env.GURU_CHROME_DEBUG_PORT;
  const app = process.env.GURU_APP_URL;
  const info = await (await fetch(debug + "/json/version")).json();
  const browser = new Cdp(info.webSocketDebuggerUrl);
  const { browserContextId } = await browser.call("Target.createBrowserContext");
  let page;
  const evaluate = async (expression) => {
    const response = await page.call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (response.exceptionDetails) throw Error(response.exceptionDetails.exception?.description || response.exceptionDetails.text);
    return response.result.value;
  };
  const waitFor = async (expression) => { for (let i = 0; i < 200; i++) { if (await evaluate("Boolean(" + expression + ")").catch(() => false)) return; await new Promise((r) => setTimeout(r, 80)); } throw Error("Timeout " + expression); };
  try {
    const { targetId } = await browser.call("Target.createTarget", { browserContextId, url: "about:blank" });
    const target = (await (await fetch(debug + "/json")).json()).find((tab) => tab.id === targetId);
    page = new Cdp(target.webSocketDebuggerUrl);
    await page.call("Page.enable");
    await page.call("Page.addScriptToEvaluateOnNewDocument", { source: `
      const browserFetch = fetch.bind(window);
      window.fetch = (input, init) => { const url = new URL(input?.url || input, location.href);
        if (url.origin !== location.origin || url.pathname.startsWith('/api') || url.pathname === '/__guru-gpt-fill') throw Error('Unexpected remote call in search plan smoke');
        return browserFetch(input, init); };` });
    await page.call("Page.navigate", { url: app });
    await waitFor("document.readyState === 'complete' && typeof g4spBlockHtml === 'function' && typeof g4csHtml === 'function'");
    await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
    const { productKey } = await evaluate("(" + browserScenario.toString() + ")()");
    console.log("PASS browser product: JTBD group saved by the UI, plan approved, linked only to its own Gate 4 campaign");
    console.log("PASS browser company: group, period, plan approved, linked only to the company Gate 4 campaign");
    await new Promise((r) => setTimeout(r, 1500));
    await evaluate("showLauncher(); true");
    const time = await evaluate("performance.timeOrigin");
    await page.call("Page.reload");
    await waitFor("performance.timeOrigin !== " + time + " && document.readyState === 'complete' && typeof g4spBlockHtml === 'function'");
    await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
    await evaluate("rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); true");
    if (await evaluate("openProject('search-plan-synthetic')") !== true) throw Error("synthetic project did not reopen");
    await evaluate("guruNavigateToGate('gate-4'); true");
    const build = await evaluate("(" + browserVerifyAfterReload.toString() + ")(" + JSON.stringify(productKey) + ")");
    console.log("PASS browser reload: approved plans, groups and links persisted; Gate 4 compares plan with fact for product and company; P2 isolated");
    if (new URL(app).port === "3000") console.log("PASS working browser " + build);
  } finally {
    await browser.call("Target.disposeBrowserContext", { browserContextId }).catch(() => {});
    page?.ws.close(); browser.ws.close();
  }
}

if (process.env.GURU_SEARCH_PLAN_BROWSER === "1") await runBrowser();

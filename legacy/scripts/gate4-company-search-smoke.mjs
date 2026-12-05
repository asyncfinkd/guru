// Gate 3 · Поисковая реклама компании: логика модуля на синтетике (Node, без сервера).
import { readFileSync } from "node:fs";
import vm from "node:vm";

const root = new URL("../", import.meta.url);
const read = (file) => readFileSync(new URL(file, root), "utf8");
const assert = (condition, message) => { if (!condition) throw new Error(message); };

// The module and the plan layer are sections at the end of existing build files (no new runtime files).
const COMPANY_MARK = "/* Gate 3 · Поисковая реклама компании (Яндекс Директ · Поиск).";
const PLAN_MARK = "/* Gate 3 → Gate 4 · утверждённый план поисковой кампании Яндекс Директа.";
const section = (file, mark) => { const text = read(file); const at = text.indexOf(mark); assert(at > 0, mark + " in " + file); return text.slice(at); };
const index = read("index.html");
assert(index.indexOf('src="gate4-five-a.js') > 0 && index.indexOf('src="gate5-optimization.js"') > index.indexOf('src="gate4-five-a.js'), "host scripts order: gate4-five-a.js → gate5-optimization.js");
assert(read("gate4-five-a.css").includes(".g4cs {") && read("gate4-five-a.css").includes(".g4sp {"), "styles are in gate4-five-a.css");

const normalize = (value) => String(value || "").trim().toLocaleLowerCase("ru-RU").replace(/\s+/g, " ");
const implementation = { id: "g4-map-g4:company:promotion:paidSearch", mapInstanceId: "g4:company:promotion:paidSearch",
  channel: "Яндекс Директ · Поиск", name: "", landing: "", budget: "15000", status: "in_progress" };
const productBuild = { groupRows: [{ demandRows: [{ kw: "ремни ручной работы" }] }], minusPhrases: "x" };
const workspace = {
  project: { id: "synthetic", name: "Синтетика" },
  gate4: { implementations: [implementation] },
  gate4SearchBuild: { p1: productBuild },
  gate5: {
    campaignRegistry: [
      { id: "company", name: "Поиск компании", platform: "Яндекс Директ", type: "Поиск" },
      { id: "product", name: "Поиск продукта", platform: "Яндекс Директ", type: "Поиск", product_id: "p1" },
      { id: "vk", name: "VK", platform: "VK Реклама", type: "Лента" },
    ],
    periodSnapshots: [
      { id: "a", campaignId: "company", periodStart: "2026-11-01", periodEnd: "2026-11-07", clicks: 40, spend: 2000, conversions: 2, impressions: 600 },
      { id: "b", campaignId: "company", periodStart: "2026-11-08", periodEnd: "2026-11-14", clicks: 60, spend: 2400, conversions: 1, impressions: 800 },
      { id: "c", campaignId: "company", periodStart: "2026-12-20", periodEnd: "2026-12-26", clicks: 999, spend: 9999 },
      { id: "d", campaignId: "product", periodStart: "2026-11-01", periodEnd: "2026-11-07", clicks: 500, spend: 9000 },
    ],
  },
  ui: {},
};
const keywords = ["магазин ремней", "Ремни ручной работы", "ремни ручной работы", "черновик"].map((value, index) =>
  ({ id: "k" + index, value, status: index === 3 ? "draft" : "confirmed" }));
const listeners = [];
const context = {
  console, Map, Set, JSON, Date, Number, String, Array, Object, Math, RegExp, Intl,
  state: workspace, activeProjectId: "synthetic",
  STATUS_LABELS: { ready: "Готово", in_progress: "В работе", not_started: "Не начато" },
  G4SB_V406_CAMPAIGN_LAUNCH_ITEMS: [["A"], ["B", ["b1"]]],
  G4SB_V406_GROUP_LAUNCH_ITEMS: [["G1"], ["G2"], ["G3"]],
  G2_SERVICE_BLOCK_CONFIGS: new Map([["company-yandex-direct", { id: "company-yandex-direct" }]]),
  g2ServiceBlockStatus: () => "ready",
  g2MetrikaCompanyCounterV374: () => "123456",
  g2MetrikaCompanyGoalsV374: () => [{ entryId: "goal-1", goalId: "99", name: "Заявка" }],
  g2c2Marketing: () => ({ channels: [{ channel: "Платная реклама", platform: "Яндекс Директ", type: "Поиск" }] }),
  g4FiveChannelTextV523: (row) => [row.channel, row.platform, row.type].join(" "),
  g4FiveChannelExcludedV523: () => false,
  guruV194Records: () => [{ scope: "project", field: "company_offer", value: "Ремни", offer: { rational: "Гарантия", cta: "Выбрать" } }],
  guruV308ProjectPositioningRecord: () => ({ value: "Ручная работа" }),
  guruCompanyKeywordFoundationRecordV351: () => ({ keywords }),
  guruV247KeywordEntry: (keyword) => keyword,
  guruV247KeywordText: (entry) => entry.value,
  guruV247KeywordNormalize: normalize,
  megaPlatformPageRefUrl: () => "",
  megaPlatformUrl: (group, id) => group === "fixed" && id === "home" ? "https://example.test/" : "",
  guruGateLabel: (id) => ({ "gate-0": "Gate 0", "gate-1": "Gate 1", "gate-2": "Gate 2", "gate-5": "Gate 4" })[id] || "Gate",
  g4Gate3MapTargetLinkV290: (target, label) => `<a data-target="${target.gateId}">${label}</a>`,
  gate5CampaignProductIdV230: (campaign) => String(campaign?.product_id || campaign?.productId || ""),
  escapeHtml: (value) => String(value ?? "").replace(/[&<>"]/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[ch]),
  escapeAttr: (value) => String(value ?? "").replace(/[&<>"]/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[ch]),
  makeId: (prefix) => `${prefix}-${listeners.length}-${Math.random().toString(16).slice(2, 8)}`,
  document: { addEventListener: (type, fn) => listeners.push([type, fn]), querySelector: () => null },
  CSS: { escape: (value) => value },
};
context.g4CompanyPromotionPaidImplementation = (id, ws = context.state) =>
  (ws.gate4?.implementations || []).find((item) => item.mapInstanceId === `g4:company:promotion:${id}`);
context.g4CompanyPromotionPaidEditor = (row) => `<base-editor data-row="${row.id}"></base-editor>`;
context.g5CanonicalPeriodSnapshots = (g5, campaignId) => (g5.periodSnapshots || []).filter((row) => row.campaignId === campaignId);
// Shared Gate 3 → Gate 4 plan layer (loaded after app.js in the page); its wrapped originals are stubs here.
Object.assign(context, {
  g4EnsureLaunchCampaigns: () => context.state.gate4Production?.campaigns || {},
  g4sbSearchChannelCardHtml: () => "",
  g4sbStepHtml: () => "",
  g4IsYandexSearchChannel: () => false,
  normalizeAspectKey: (value) => String(value || "").toLowerCase(),
  structuredClone,
  Intl,
  guruV194Product: () => null,
  guruGate1FinalConfirmedV259: () => [],
  g2directFieldValue: (key) => key === "currency" ? "Российский рубль" : "",
  g2MetrikaCompanyGoalV374: (id) => id === "goal-1" ? { entryId: "goal-1", goalId: "99", name: "Заявка" } : null,
});
vm.createContext(context);
const platform = read("app.js");
const intentSources = [
  ["const MEGA_SEARCH_INTENTS_V1", "const MEGA_SEARCH_INTENT_KEYS_V1"],
  ["function megaPlatformQueryIntentV1", "const megaPlatformIntentQueryIndexCacheV1"],
];
for (const [start, end] of intentSources) {
  const offset = platform.indexOf(start), limit = platform.indexOf(end, offset);
  assert(offset >= 0 && limit > offset, start);
  vm.runInContext(platform.slice(offset, limit), context, { filename: "app.js#search-intent" });
}
vm.runInContext(section("gate4-five-a.js", COMPANY_MARK), context, { filename: "gate4-five-a.js#company-search" });
vm.runInContext(section("gate5-optimization.js", PLAN_MARK), context, { filename: "gate5-optimization.js#search-plan" });
const run = (code) => vm.runInContext(code, context);

const productBefore = JSON.stringify(workspace.gate4SearchBuild);

// Paid editor: only paidSearch gets the company search workspace; reach/retarget unchanged.
const reach = run('g4CompanyPromotionPaidEditor({ id: "paidReach" })');
assert(reach === '<base-editor data-row="paidReach"></base-editor>', "other paid rows are unchanged");
const emptyHtml = run('g4CompanyPromotionPaidEditor({ id: "paidSearch" })');
assert(emptyHtml.startsWith('<base-editor data-row="paidSearch">') && emptyHtml.includes("data-g4cs-root"), "search workspace follows the saved implementation card");
assert(!("searchBuildV1" in implementation), "rendering does not write data");

// Without an implementation nothing is added (the existing «Добавить настройки» stays the entry point).
workspace.gate4.implementations = [];
assert(run('g4CompanyPromotionPaidEditor({ id: "paidSearch" })') === '<base-editor data-row="paidSearch"></base-editor>', "no implementation → original editor only");
workspace.gate4.implementations = [implementation];

// Sources: confirmed company keywords, deduplicated, drafts excluded.
const sources = run("g4csSources(g4csImplementation())");
assert(sources.keywords.length === 2, "confirmed unique company keywords: " + JSON.stringify(sources.keywords));
assert(sources.searchChannel && sources.directStatus === "ready" && sources.counterId === "123456", "Gate 0/2 sources are read");
assert(sources.landing === "https://example.test/" && sources.budget === 15000, "landing falls back to home page, budget from implementation");

// Build with two groups: ownership, duplicates, product overlap, forecast totals.
const build = run("g4csBuild(g4csImplementation(), true)");
build.groups.push(
  { id: "g1", name: "Магазин", phrases: ["магазин ремней", "ремни ручной работы"], manualPhrases: "", forecast: { impressions: "3000", ctr: "6", cpc: "40" },
    ads: [{ title: "Ремни ручной работы", text: "Гарантия 2 года" }], callouts: ["Ручная работа", "Гарантия", "Доставка", "Упаковка"],
    sitelinks: [{ title: "Каталог", desc: "Модели", url: "https://example.test/catalog" }] },
  { id: "g2", name: "", phrases: [], manualPhrases: "Магазин  ремней\nремень на подарок", forecast: { clicks: "100", cpc: "30" }, ads: [{}], callouts: [] },
);
build.settings.cvr = "5";
const owners = run("g4csPhraseOwners(g4csImplementation().searchBuildV1)");
assert(owners.duplicates.length === 1 && owners.duplicates[0].groupId === "g2", "phrase stays with the upper group");
const model = run("g4csLaunchModel(g4csImplementation(), g4csImplementation().searchBuildV1)");
assert(model.groups[0].ready && model.groups[0].status === "ready", "complete group is ready: " + model.groups[0].missing);
assert(!model.groups[1].ready && model.groups[1].owned.length === 1, "duplicate phrase is not owned by the lower group");
assert(model.totals.clicks === 280 && model.totals.budget === 10200 && model.totals.leads === 14, "forecast totals");
assert(model.auto.find(([key]) => key === "duplicates")[1] === false, "duplicate check fails while duplicates exist");
assert(model.total === 8 + 2 + 2 * 3, "auto + campaign + group checklist count");
const launch = () => run("g4csLaunchModel(g4csImplementation(), g4csImplementation().searchBuildV1)");
assert(!Object.hasOwn(build.groups[0], "searchIntent"), "rendering old groups keeps the original schema and readiness");
const oldGroup = JSON.stringify(build.groups[0]);
assert(run('g4csSetPath(g4csImplementation().searchBuildV1, "group.g1.searchIntent", "constructor")') === false &&
  JSON.stringify(build.groups[0]) === oldGroup, "unknown type is rejected with no write");
run('g4csSetPath(g4csImplementation().searchBuildV1, "group.g1.searchIntent", "")');
assert(!launch().groups[0].ready && launch().groups[0].missing.join() === "поисковое намерение", "an explicitly tracked group needs an intent");
run('g4csSetPath(g4csImplementation().searchBuildV1, "group.g1.searchIntent", "commercial")');
const withIntent = run("g4csHtml(g4csImplementation())");
assert(launch().groups[0].ready && build.groups[0].searchIntent === "commercial", "valid intent satisfies the group check");
assert(withIntent.includes('value="commercial" selected') && withIntent.includes('data-g4cs-launch-intent="g1">Коммерческое') &&
  withIntent.includes("Поисковое намерение: Коммерческое"), "intent reaches the group, launch and ad prompt");
assert(run('g4csIntentHint(null, ["как выбрать ремень", "выбор ремня"])').includes("Информационное") &&
  run('g4csIntentHint(null, ["как выбрать ремень", "купить ремень"])') === "", "only an unambiguous hint is shown");
delete build.groups[0].searchIntent;
assert(JSON.stringify(build.groups[0]) === oldGroup, "selecting intent changes no other data in the group");
const overlap = run("g4csProductPhrases()");
assert(overlap.has("ремни ручной работы") && overlap.size === 1, "product phrases are read for overlap warning");

// Incomplete forecast → totals unknown (same rule as product search).
build.groups[1].forecast = {};
assert(run("g4csTotals(g4csImplementation().searchBuildV1)").budget === null, "incomplete forecast gives no total");
build.groups[1].forecast = { clicks: "100", cpc: "30" };

// Callout rule: ≥4, ≤25 each, first four ≤66 together.
assert(run('g4csCalloutState({ callouts: ["12345678901234567890", "12345678901234567890", "12345678901234567890", "1234567"] })').ready === false, "callout total limit");
assert(run('g4csCalloutState({ callouts: ["Ручная работа", "Гарантия", "Доставка", "Упаковка"] })').ready === true, "valid callouts");

// Gate 4 facts come only from the company campaign linked to the company plan; product campaigns are excluded.
const campaigns = run("g4spGate5Campaigns('')").map((row) => row.id);
assert(JSON.stringify(campaigns) === '["company"]', "only company Yandex search campaigns: " + campaigns);
build.settings.dateFrom = "2026-11-01";
build.settings.dateTo = "2026-11-30";
assert(run("g4csFacts(g4csImplementation().searchBuildV1)").campaign === null, "no link → no facts");
run('g4spLink(G4SP_COMPANY_KEY, { productId: "" }, "product")');
assert(!workspace.gate5.campaignRegistry.find((row) => row.id === "product").implementationKeysByTool, "product campaign cannot be linked to the company plan");
run('g4spLink(G4SP_COMPANY_KEY, { productId: "" }, "company")');
const facts = run("g4csFacts(g4csImplementation().searchBuildV1)");
assert(facts.days === 14 && facts.clicks === 100 && facts.spend === 4400 && facts.leads === 3, "facts within period: " + JSON.stringify(facts));

// Approved plan: snapshot of the forecast for the period in the existing Gate 3 campaign record.
const proposal = run("g4spCompanyProposal()");
assert(proposal.ready && proposal.plan.clicks === 280 && proposal.plan.spend === 10200 && proposal.plan.conversions === 14, "company proposal for 30 days: " + JSON.stringify(proposal));
const approved = run('g4spApprove(G4SP_COMPANY_KEY, { productId: "" })');
const planRecord = workspace.gate4Production.campaigns.company__yandex_search;
assert(approved.ok && planRecord.product === "" && planRecord.tool === "yandex_search" && planRecord.currency === "RUB" &&
  planRecord.timeZone === "Europe/Moscow" && planRecord.conversionDefinition === "Конверсии" && planRecord.periodStart === "2026-11-01" &&
  planRecord.periodEnd === "2026-11-30" && planRecord.spend === 10200, "approved company plan fields: " + JSON.stringify(planRecord));
build.groups[1].forecast.clicks = "200";
assert(planRecord.clicks === 280 && run('g4spPlanMeta(G4SP_COMPANY_KEY, { productId: "" })') === "Прогноз изменился после утверждения", "approved plan is frozen, forecast change is flagged");
build.groups[1].forecast.clicks = "100";

// Full HTML renders with all stages and escapes user text.
build.groups[0].name = '<img src=x onerror=1>';
const html = run('g4CompanyPromotionPaidEditor({ id: "paidSearch" })');
for (const step of ["sources", "groups", "launch", "plan", "evaluation"]) assert(html.includes(`data-g4cs-step="${step}"`), "step " + step);
assert(!html.includes("<img src=x"), "user text is escaped");
assert(html.includes("utm_source=yandex") && html.includes("https://example.test/?utm_source"), "UTM and final link");

// Write path: setPath creates nested arrays and keeps other fields.
build.groups.unshift(null);
run('g4csSetPath(g4csImplementation().searchBuildV1, "group.g2.sitelinks.1.title", "Контакты")');
assert(build.groups[2].sitelinks[1].title === "Контакты" && build.groups[2].manualPhrases.includes("подарок"), "write addressed by group id despite a broken element");
assert(build.groups[1].sitelinks.length === 1, "neighbour group untouched");
assert(run('g4csSetPath(g4csImplementation().searchBuildV1, "group.g2.sitelinks.5.title", "Дыра")') === false, "gap index is rejected");
assert(run('g4csSetPath(g4csImplementation().searchBuildV1, "group.missing.name", "x")') === false, "unknown group is rejected");
build.groups[2].callouts = [];
run('g4csSetPath(g4csImplementation().searchBuildV1, "group.g2.callouts.2", "Самовывоз")');
assert(build.groups[2].callouts.length === 4 && Object.keys(build.groups[2].callouts).length === 4 && build.groups[2].callouts[2] === "Самовывоз", "callouts are padded, no sparse holes");
build.groups.shift();
assert(html.includes('data-g4cs-field="group.g1.name"'), "fields are addressed by group id");

// Product search data and implementation fields stay untouched.
assert(JSON.stringify(workspace.gate4SearchBuild) === productBefore, "product gate4SearchBuild unchanged");
assert(implementation.budget === "15000" && implementation.channel === "Яндекс Директ · Поиск", "implementation fields unchanged");
assert(listeners.map(([type]) => type).sort().join() === "change,change,click,click,input", "delegated listeners: module input/change/click + plan change/click, once each");

console.log("PASS gate4-company-search: wiring, sources Gate 0–2, groups/ownership/overlap, forecast, launch checklist, Gate 4 facts, escaping, product data intact");

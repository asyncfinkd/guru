import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";

if (process.env.GURU_PLATFORM_NODE_CHECK === '1') {
  const { default: vm } = await import('node:vm');
  const source = await readFile(new URL('../gate4-five-a.js', import.meta.url), 'utf8');
  const start = source.indexOf('const G4_PLATFORM_GROUPS_V1');
  const end = source.indexOf('const G4_COMPANY_PROMOTION_ROWS', start);
  assert(start > 0 && end > start);
  const context = vm.createContext({});
  vm.runInContext(source.slice(start, end), context);
  const classify = id => vm.runInContext(`g4PlatformClassifyV1({dataset:{g4fiveToolV523:${JSON.stringify(id)}},matches:()=>false})`, context);
  for (const [id, platform] of [['yandex_organization','yandex'],['google_organization','google'],['organic_vk','vk'],['paid_vk','vk'],['organic_telegram','telegram'],['paid_telegram_seeding','telegram'],['media_youtube','google'],['organic_youtube','google'],['organic_instagram','meta'],['paid_meta','meta'],['google_search','google'],['email_crm','email'],['buyer_retargeting','crm'],['unknown-saved-id','other']]) assert.equal(classify(id), platform);
  const groups = vm.runInContext('G4_PLATFORM_GROUPS_V1.map(row=>row[0])', context);
  assert.equal(new Set(groups).size, groups.length);
  assert(!groups.includes("youtube") && !groups.includes("instagram"));
  const app = await readFile(new URL('../app.js', import.meta.url), 'utf8');
  assert(app.includes('function g4CampaignStateKey(product, channelKey)'));
  assert(source.includes('g4PlatformOrganizeHtmlV1(g4FiveCleanUnprotectedControlsV523('));
  assert(source.includes('!g4FiveTelegramSeedingV545(channel)'));
  assert(source.includes('!g4FiveYouTubePreRollV545(channel)'));
  for (const name of ['gate4-five-a.js', 'gate4-five-a.css', 'interface-color-policy.css', 'now-guide.js']) {
    const text = await readFile(new URL('../' + name, import.meta.url), 'utf8');
    assert.doesNotMatch(text, /g4five-preparation|preparationOpenV523|Подготовка к запуску/, name);
  }
  console.log('PASS removal: no block renderer, style, disclosure handler or navigator registration');
  console.log('PASS platform classifier: all known directions/unknown fallback; distinct Telegram seeding/YouTube Pre-roll; canonical campaign key retained');
  process.exit(0);
}

const debugPort = process.env.GURU_CHROME_DEBUG_PORT || "9379";
const appPort = process.env.GURU_APP_PORT || "3189";
const appUrl = process.env.GURU_APP_URL || "http://127.0.0.1:" + appPort + "/";
// Always claim a new isolated BrowserContext, never an existing user tab.
const info = await (await fetch("http://127.0.0.1:" + debugPort + "/json/version")).json();
const browserSocket = new WebSocket(info.webSocketDebuggerUrl);
await new Promise(resolve => browserSocket.addEventListener('open', resolve, { once: true }));
let browserSequence = 0; const browserPending = new Map();
browserSocket.addEventListener('message', event => { const data = JSON.parse(event.data); const pending = browserPending.get(data.id); if (pending) { browserPending.delete(data.id); data.error ? pending.reject(Error(data.error.message)) : pending.resolve(data.result); } });
const browserCall = (method, params = {}) => new Promise((resolve, reject) => { const id = ++browserSequence; browserPending.set(id, { resolve, reject }); browserSocket.send(JSON.stringify({ id, method, params })); });
const { browserContextId } = await browserCall('Target.createBrowserContext');
const { targetId } = await browserCall('Target.createTarget', { url: 'about:blank', browserContextId });
const targets = await (await fetch("http://127.0.0.1:" + debugPort + "/json")).json();
const page = targets.find(item => item.id === targetId);
assert(page?.webSocketDebuggerUrl);
const socket = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((resolve) => socket.addEventListener("open", resolve, { once: true }));
let sequence = 0;
const pending = new Map();
socket.addEventListener("message", (event) => {
  const response = JSON.parse(event.data);
  const request = pending.get(response.id);
  if (!request) return;
  pending.delete(response.id);
  response.error ? request.reject(new Error(response.error.message)) : request.resolve(response.result);
});
function call(method, params = {}) {
  return new Promise((resolve, reject) => {
    const id = ++sequence;
    pending.set(id, { resolve, reject });
    socket.send(JSON.stringify({ id, method, params }));
  });
}
async function evaluate(expression) {
  const result = await call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
  if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description || result.exceptionDetails.text);
  return result.result.value;
}

async function browserScenario() {
  rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
  scheduleCloudSync = () => {}; scheduleProjectsCloudSync = () => {};
  const project = { id: "gate4-nav-smoke-" + Date.now(), name: "Navigation smoke",
    lifecycleStatus: "active", createdAt: new Date().toISOString(), updatedAt: new Date().toISOString() };
  projects = [project]; state = createFreshWorkspace(project); activeProjectId = project.id;
  const product = { id: "nav-shoes", name: "Кроссовки", categoryId: "" };
  const other = { id: "nav-bags", name: "Сумки", categoryId: "" };
  state.project.catalogItemsV189.push(product, other);
  const marketing = state.gates.find((gate) => gate.id === "gate-0").cards.find(isMegaMarketingCard);
  marketing.megaMarketing.channels = [
    { channel: "Контент · VK", platform: "VK", type: "Контент" },
    { channel: "Канал и посевы · Telegram", platform: "Telegram", type: "Канал" },
    { channel: "Посевы · Telegram", platform: "Telegram", type: "Посевы" },
    { channel: "Контент · Instagram", platform: "Instagram", type: "Reels" },
    { channel: "Видео · YouTube", platform: "YouTube", type: "Shorts" },
    { channel: "Видео · YouTube", platform: "YouTube", type: "Pre-roll" },
    { channel: "VK Реклама", platform: "VK Реклама", type: "Таргет" },
    { channel: "Telegram Ads", platform: "Telegram Ads", type: "Реклама" },
    { channel: "Meta Ads", platform: "Meta Ads", type: "Feed / Reels" },
    { channel: "Яндекс Директ", platform: "РСЯ", type: "Медийная" },
    { channel: "Google Ads", platform: "Display", type: "Медийная" },
  ];
  const gate0Before = JSON.stringify(state.gates.find((gate) => gate.id === "gate-0"));
  const paidBefore = JSON.stringify(state.gate4PaidSmmV1);
  const organicBefore = JSON.stringify(state.gate4ProductSmmV523);
  const campaignsBefore = JSON.stringify(state.gate4Production?.campaigns);
  const holder = document.createElement("main");
  holder.style.cssText = "width:100%;min-width:0";
  holder.innerHTML = g4FiveReadViewV523(() => g4FiveProductHtmlV523(product));
  document.getElementById("appShell").hidden = false;
  document.querySelector(".content-area").replaceChildren(holder);
  const group = (id) => holder.querySelector('[data-g4five-aware-block-v544="' + id + '"]');
  const row = (id) => holder.querySelector('[data-g4five-nav-row-v545="' + id + '"]');
  const groups = [...holder.querySelectorAll('[data-g4-map-stage-v290="aware"] [data-g4five-aware-block-v544]')]
    .map((item) => item.dataset.g4fiveAwareBlockV544).join(",");
  const organicRows = [...group("content_smm").querySelectorAll(":scope > .g4five-aware-block-content-v544 > [data-g4five-nav-row-v545]")]
    .map((item) => item.dataset.g4fiveNavRowV545).join(",");
  const paidRows = [...group("paid_social").querySelectorAll(":scope > .g4five-aware-block-content-v544 > [data-g4five-nav-row-v545]")]
    .map((item) => item.dataset.g4fiveNavRowV545).join(",");
  const mediaRows = [...group("media").querySelectorAll(":scope > .g4five-aware-block-content-v544 > [data-g4five-nav-row-v545]")]
    .map((item) => item.dataset.g4fiveNavRowV545).join(",");
  const headings = ["content_smm", "paid_social", "media"].map((id) => group(id).querySelector("h4").textContent).join("|");
  const navigationVisible = group("content_smm").getBoundingClientRect().width > 0;
  const allInitiallyClosed = [...holder.querySelectorAll("[data-g4five-nav-row-v545]")].every((item) => !item.open);
  const strategyIntact = Boolean(row("organic_strategy").querySelector("[data-g4-product-plan-v1] [data-g4-smm-company-period]"));
  const platformsIntact = ["vk", "telegram", "meta"].every((id) =>
    row("paid_" + (id === "telegram" ? "telegram_ads" : id))
      ?.querySelector('[data-g4-paid-platform-v1="' + id + '"]'));
  const dedicatedSeeding = row("paid_telegram_seeding").querySelectorAll("[data-g4five-channel-v523]").length === 1 &&
    row("organic_telegram").querySelectorAll("[data-g4five-channel-v523]").length === 0;
  const dedicatedPreRoll = row("media_youtube").querySelectorAll("[data-g4five-channel-v523]").length === 1 &&
    row("organic_youtube").querySelectorAll("[data-g4five-channel-v523]").length === 0;
  const routingCounts = ["organic_telegram", "paid_telegram_seeding", "organic_youtube", "media_youtube"]
    .map((id) => [id, row(id).querySelectorAll("[data-g4five-channel-v523]").length]);
  const routingSource = g4FiveReadViewV523(() => g4LaunchChannels()
    .filter((item) => /telegram|youtube/i.test(g4FiveChannelTextV523(item)))
    .map((item) => [g4FiveChannelTextV523(item), g4FiveTelegramSeedingV545(item),
      g4FiveYouTubePreRollV545(item)]));
  const protectedRsya = Boolean(row("media_yandex").querySelector(".g4five-protected-v523"));
  const sourceUnchanged = JSON.stringify(state.gates.find((gate) => gate.id === "gate-0")) === gate0Before &&
    JSON.stringify(state.gate4PaidSmmV1) === paidBefore &&
    JSON.stringify(state.gate4ProductSmmV523) === organicBefore &&
    JSON.stringify(state.gate4Production?.campaigns) === campaignsBefore;
  activeView = "gate";
  activeGateId = "gate-4";
  const renderBefore = renderGate;
  let fullRenders = 0;
  renderGate = function () { fullRenders += 1; return renderBefore.apply(this, arguments); };
  const groupsInitiallyClosed = ["content_smm", "paid_social", "media"].every((id) => !group(id).open);
  const organicContent = group("content_smm").querySelector(".g4five-aware-block-content-v544");
  group("content_smm").querySelector("summary").click();
  const groupOpens = group("content_smm").open && organicContent.getClientRects().length > 0 &&
    state.gate4FiveAV523?.byProduct?.[product.id]?.openBlocksV547?.includes("content_smm");
  group("content_smm").querySelector("summary").click();
  const groupCloses = !group("content_smm").open && organicContent.getClientRects().length === 0 &&
    !state.gate4FiveAV523?.byProduct?.[product.id]?.openBlocksV547?.includes("content_smm");
  group("content_smm").querySelector("summary").click();
  for (const id of ["paid_social", "media"]) group(id).querySelector("summary").click();
  const groupsIndependent = ["content_smm", "paid_social", "media"].every((id) =>
    group(id).open && state.gate4FiveAV523?.byProduct?.[product.id]?.openBlocksV547?.includes(id)) &&
    group("content_smm").querySelector(".g4five-aware-block-content-v544") === organicContent && fullRenders === 0;
  const sameProduct = new DOMParser().parseFromString(
    g4FiveReadViewV523(() => g4FiveProductHtmlV523(product)), "text/html");
  const groupsRestore = ["content_smm", "paid_social", "media"].every((id) =>
    sameProduct.querySelector('[data-g4five-aware-block-v544="' + id + '"]')?.open);
  const campaignRow = row("organic_vk");
  campaignRow.open = true;
  const campaignButton = campaignRow.querySelector("[data-g4camp-toggle]");
  const campaignCard = campaignButton.closest(".g1-card, .g4-campaign-shell");
  campaignButton.click();
  const campaignBody = campaignCard.querySelector(":scope > .g1-card-body, :scope > .g4-campaign-row");
  const campaignOpensInPlace = holder.isConnected && campaignRow.isConnected &&
    campaignCard.isConnected && Boolean(campaignBody) && campaignCard.classList.contains("is-open");
  campaignButton.click();
  const campaignClosesInPlace = campaignBody?.isConnected &&
    getComputedStyle(campaignBody).display === "none" && !campaignCard.classList.contains("is-open");
  campaignButton.click();
  const campaignReusesBody = campaignBody?.isConnected &&
    campaignCard.querySelector(":scope > .g1-card-body, :scope > .g4-campaign-row") === campaignBody &&
    getComputedStyle(campaignBody).display !== "none" && fullRenders === 0;
  campaignButton.click();
  const rsyaRow = row("media_yandex");
  rsyaRow.open = true;
  const rsyaButton = rsyaRow.querySelector(".g4five-protected-v523 [data-g4camp-toggle]");
  rsyaButton.click();
  const rsyaCard = rsyaButton.closest(".g1-card");
  const rsyaStep = rsyaCard.querySelector('[data-g4rsya-v453-step="launch"]');
  rsyaStep?.click();
  const rsyaLocal = Boolean(rsyaCard.isConnected && rsyaStep?.closest(".g1-card")
    ?.querySelector(":scope > .g1-card-body") && fullRenders === 0);
  const searchButton = holder.querySelector('[data-g4-map-stage-v290="ask"] [data-g4camp-toggle]');
  searchButton.click();
  const searchCard = searchButton.closest(".g1-card");
  const searchStep = searchCard.querySelector("[data-g4sb-step]");
  searchStep?.click();
  const searchLocal = Boolean(searchCard.isConnected && searchStep?.closest(".g1-card")
    ?.querySelector(":scope > .g1-card-body") && fullRenders === 0);
  renderGate = renderBefore;
  const preparationAbsent = !holder.querySelector("[data-g4five-preparation-v523], [data-g4-readiness-card]");
  row("organic_strategy").querySelector("summary").click();
  const strategyOpens = row("organic_strategy").open &&
    Boolean(row("organic_strategy").querySelector("[data-g4-product-plan-v1]")?.checkVisibility()) &&
    state.gate4FiveAV523?.byProduct?.[product.id]?.openRowsV545?.includes("organic_strategy");
  row("organic_strategy").querySelector("summary").click();
  const strategyCloses = !row("organic_strategy").open &&
    !state.gate4FiveAV523?.byProduct?.[product.id]?.openRowsV545?.includes("organic_strategy");
  row("paid_vk").querySelector("summary").click();
  const paidOpens = row("paid_vk").open &&
    row("paid_vk").querySelector('[data-g4-paid-platform-v1="vk"]').open;
  const field = row("paid_vk").querySelector('[data-g4-paid-field-v1="campaignGoal"]');
  field.value = "Продажи кроссовок";
  field.dispatchEvent(new Event("input", { bubbles: true }));
  const paidStillEdits = g4PaidSmmStoreV1(product.id)?.platforms?.vk?.fields?.campaignGoal === "Продажи кроссовок";
  const paidStatusLive = row("paid_vk").querySelector(".g4five-nav-status-v545").classList.contains("status-in_progress") &&
    row("paid_vk").querySelector(".g4five-nav-status-v545").textContent === "В работе";
  const nativeNavigationStyle = getComputedStyle(group("content_smm").querySelector("h4")).fontSize ===
    (getComputedStyle(group("content_smm")).getPropertyValue("--ui-title-child").trim() ||
      getComputedStyle(group("content_smm")).getPropertyValue("--text-md").trim()) &&
    getComputedStyle(row("organic_vk")).borderRadius ===
    getComputedStyle(document.documentElement).getPropertyValue("--r-md").trim() &&
    row("organic_vk").querySelector(".status-pill")?.textContent === "Не начато";
  const otherHtml = g4FiveReadViewV523(() => g4FiveProductHtmlV523(other));
  const otherNode = new DOMParser().parseFromString(otherHtml, "text/html");
  const productIsolation = !otherNode.querySelector('[data-g4five-nav-row-v545="paid_vk"]').open &&
    !otherNode.querySelector('[data-g4five-nav-row-v545="organic_strategy"]').open &&
    !otherNode.querySelector('[data-g4five-aware-block-v544="content_smm"]').open &&
    !otherNode.querySelector("[data-g4five-preparation-v523], [data-g4-readiness-card]") &&
    !g4PaidSmmStoreV1(other.id);
  await new Promise((resolve) => setTimeout(resolve, 300));
  const saved = JSON.parse(localStorage.getItem(WORKSPACE_STORAGE_PREFIX + project.id));
  const navigationSaved = saved?.gate4FiveAV523?.byProduct?.[product.id]?.openRowsV545?.includes("paid_vk") &&
    saved?.gate4FiveAV523?.byProduct?.[product.id]?.openBlocksV547?.length === 3 &&
    saved?.gate4PaidSmmV1?.byProduct?.[product.id]?.platforms?.vk?.fields?.campaignGoal === "Продажи кроссовок";
  const headingTemplate = document.createElement("template");
  headingTemplate.innerHTML = gate0SectionHeadingHtml("Продукт / Услуга", "", "product");
  const heading = headingTemplate.content.firstElementChild;
  holder.before(heading);
  const scopeButton = heading.querySelector("[data-gate0-section-toggle]");
  const scopeRenderBefore = renderGate;
  let scopeFullRenders = 0;
  renderGate = function () { scopeFullRenders += 1; return scopeRenderBefore.apply(this, arguments); };
  scopeButton.click();
  const scopeClosesInPlace = holder.isConnected && holder.classList.contains("gate0-section-content-hidden");
  scopeButton.click();
  const scopeReopensInPlace = holder.isConnected && !holder.classList.contains("gate0-section-content-hidden") &&
    scopeFullRenders === 0;
  renderGate = scopeRenderBefore;
  heading.remove();
  return { groups, organicRows, paidRows, mediaRows, headings, routingCounts, routingSource, navigationVisible, allInitiallyClosed,
    groupsInitiallyClosed, groupOpens, groupCloses, groupsIndependent, groupsRestore,
    strategyIntact, platformsIntact, dedicatedSeeding, dedicatedPreRoll, protectedRsya,
    sourceUnchanged, campaignOpensInPlace, campaignClosesInPlace, campaignReusesBody,
    rsyaLocal, searchLocal,
    strategyOpens, strategyCloses, paidOpens, paidStillEdits, paidStatusLive, nativeNavigationStyle,
    preparationAbsent, productIsolation, navigationSaved, scopeClosesInPlace, scopeReopensInPlace };
}

async function platformScenario() {
  activeGateId = 'gate-4';
  const product = guruV194Product('nav-shoes', state);
  const other = guruV194Product('nav-bags', state);
  const ui = guruV194Ui(state); ui.selectedProductId = product.id; ui.selectedCategoryId = '__uncategorized__';
  const paid = g4PaidSmmStoreV1(product.id,state,true);
  paid.platforms.meta = { fields:{campaignGoal:'Saved Meta goal',placementMode:'Ручной выбор',placements:'Facebook Feed / Instagram Stories'},formatPlans:{},stageOverrides:{} };
  const campaigns = g4EnsureLaunchCampaigns();
  const savedCampaignKeys = g4LaunchChannels().filter(channel=>/google|youtube/i.test(g4FiveChannelTextV523(channel))).map(channel=>{
    const key=g4CampaignStateKey(product.id,channel.key);
    campaigns[key]={...(campaigns[key] || {}),product:product.id,campaignName:'Saved '+channel.platform,notes:'Saved ecosystem campaign '+channel.key};
    return key;
  });

  const savedCheck = g4ReadinessProductRowV225(product.id, 'card-148', 'smoke-retired-row', state, true);
  savedCheck.comment = 'Historical preparation check';
  const strategyHtml = () => {
    const content = els.contentArea.innerHTML, active = activeGateId;
    activeGateId = 'gate-3'; renderGate3Redesign();
    const result = els.contentArea.innerHTML;
    els.contentArea.innerHTML = content; activeGateId = active;
    return result;
  };
  // The pre-existing strategy renderer initializes empty product-scoped
  // containers on first use. Establish that source before testing projection.
  const strategyBefore = strategyHtml();
  const beforeState = JSON.stringify(state);
  const organize = g4PlatformOrganizeHtmlV1;
  let raw;
  try { g4PlatformOrganizeHtmlV1 = source => source.innerHTML; raw = gate4ProductionHtml(); }
  finally { g4PlatformOrganizeHtmlV1 = organize; }
  // Compare one exact source DOM. Two independent renders can allocate
  // temporary IDs inside their private read copies and are not a loss test.
  const presented = organize(raw);
  const integrated = gate4ProductionHtml();
  const parse = html => { const node = document.createElement('div'); node.innerHTML = html; return node; };
  const old = parse(raw), current = parse(presented);
  // The product content plan replaces its strategy row, as the company plan replaces its map stage.
  for (const row of old.querySelectorAll('[data-g4five-nav-row-v545="organic_strategy"]')) {
    const plan = row.querySelector('[data-g4-product-plan-v1]');
    if (plan) row.replaceWith(plan);
  }
  const scopeOf = node => node.closest('[data-gate-scope]')?.dataset.gateScope || '';
  const inventory = root => [...root.querySelectorAll('[data-g4five-tool-v523], [data-g4five-nav-row-v545], [data-g4-smm-strategy-v298], [data-gate4-blog-scope]')]
    .map(node => [scopeOf(node), node.dataset.g4fiveNavRowV545 || node.dataset.g4fiveToolV523 || (node.hasAttribute('data-gate4-blog-scope') ? 'blog' : 'company-smm'),
      node.dataset.g4fiveInstanceV523 || '', node.closest('[data-g4five-nav-row-v545]')?.dataset.g4fiveNavRowV545 || ''].join(':')).sort();
  const fields = root => [...root.querySelectorAll('input,select,textarea,button,a')].map(node => JSON.stringify({ tag:node.tagName, attrs:[...node.attributes].filter(attr=>attr.name.startsWith('data-') || ['name','type','href'].includes(attr.name)).map(attr=>[attr.name,attr.value]).sort(), value:node.matches('input,select,textarea') ? node.value : '' })).sort();
  const statuses = root => [...root.querySelectorAll('.status-pill')].map(node=>node.outerHTML).sort();
  const instructions = root => [...root.querySelectorAll('[data-g4-stage-explanation-v297]')].map(node=>node.outerHTML).sort();
  const beforeInventory = inventory(old), afterInventory = inventory(current);
  const same = (a,b) => JSON.stringify(a)===JSON.stringify(b);
  const parity = { tools:same(beforeInventory,afterInventory), fields:same(fields(old),fields(current)), statuses:same(statuses(old),statuses(current)), instructions:same(instructions(old),instructions(current)) };
  const stateKept = JSON.stringify(state) === beforeState;
  const strategyAfter = strategyHtml();
  const strategyKept = strategyAfter === strategyBefore;
  const changedPaths = [];
  const diff = (a,b,path='state') => {
    if (JSON.stringify(a)===JSON.stringify(b) || changedPaths.length>12) return;
    if (!a || !b || typeof a!=='object' || typeof b!=='object') { changedPaths.push(path); return; }
    for(const key of new Set([...Object.keys(a),...Object.keys(b)])) diff(a[key],b[key],path+'.'+key);
  };
  if(!stateKept) diff(JSON.parse(beforeState),state);
  const sourceKept = stateKept && strategyKept;
  // Yandex tools are integrated either in their platform group or in the paid rows of the product content plan.
  const mainIntegrated = Boolean(parse(integrated).querySelector('[data-g4-platform-v1="yandex"], [data-g4-product-tool-slot-v1] :is([data-g4five-tool-v523="yandex_search"], [data-g4five-nav-row-v545="media_yandex"])'));
  const stageHeadersGone = !current.querySelector('.g4five-stage-v523 > header');
  const preparationAbsent = !current.querySelector('[data-g4five-preparation-v523], [data-g4-readiness-card]');
  const guideItems = nowGuideGate4Items();
  const channelsInGuide = guideItems.filter(item => item.scope === 'product' && item.kind === 'channel');
  const preflight = nowGuidePreflightPath(guideItems.map(item => ({ ...item, gateId: 'gate-4',
    key: ['gate-4', item.kind, item.productId, item.id].join(':') })));
  const oldReviewKey = nowGuideReviewKey, oldContextKey = nowGuideContextKey;
  nowGuideContextKey = activeProjectId + ':' + nowGuideArea().key;
  nowGuideReviewKey = 'gate-4:gate4-readiness:' + product.id + ':card-148';
  const guideFallsBack = Boolean(preflight.length && nowGuideCurrent(preflight)?.kind === 'channel');
  nowGuideReviewKey = oldReviewKey;
  nowGuideContextKey = oldContextKey;
  const navigatorClean = !guideItems.some(item => item.kind === 'gate4-readiness') &&
    channelsInGuide.length > 0 && same(preflight.map(item => item.id), channelsInGuide.map(item => item.id));
  const platformTitles = [...current.querySelectorAll('[data-gate-scope="product"] [data-g4-platform-v1] > summary strong')].map(node=>node.textContent);
  const scoped = scope => current.querySelector('[data-gate-scope="'+scope+'"]');
  const productGoogle=scoped('product').querySelector('[data-g4-platform-v1="google"]');
  const productMeta=scoped('product').querySelector('[data-g4-platform-v1="meta"]');
  const rootIds = platform => [...platform.querySelector('.g4-platform-body-v1').children].map(node=>node.dataset.g4fiveNavRowV545 || node.dataset.g4fiveToolV523);
  const ecosystem = {
    singleGoogle:scoped('product').querySelectorAll('[data-g4-platform-v1="google"]').length===1 && scoped('company').querySelectorAll('[data-g4-promotion-tools="cards"] [data-g4five-tool-v523="google_organization"]').length===1,
    singleMeta:scoped('product').querySelectorAll('[data-g4-platform-v1="meta"]').length===1,
    oldCategoriesAbsent:!current.querySelector('[data-g4-platform-v1="youtube"], [data-g4-platform-v1="instagram"]'),
    googleContents:rootIds(productGoogle).sort(),metaContents:rootIds(productMeta).sort(),
    companyGoogle:!!scoped('company').querySelector('[data-g4-promotion-tools="cards"] [data-g4five-tool-v523="google_organization"]'),
    metaLabel:productMeta.querySelector(':scope>summary strong').textContent==='Meta',
    facebookPlacements:productMeta.querySelector('[data-g4-paid-field-v1="placements"]')?.value==='Facebook Feed / Instagram Stories',
    googleCompaniesIsolated:!productGoogle.querySelector('[data-g4five-tool-v523="google_organization"]'),
    otherPlatformsUnified:scoped('product').querySelectorAll('[data-g4-platform-v1="vk"]').length===1 && scoped('product').querySelectorAll('[data-g4-platform-v1="telegram"]').length===1 && scoped('product').querySelectorAll('[data-g4-platform-v1="yandex"]').length<=1
  };
  const noEmpty = [...current.querySelectorAll('[data-g4-platform-v1]')].every(node=>node.querySelector('.g4-platform-body-v1').children.length>0);
  const campaignKeys = [...current.querySelectorAll('[data-gate-scope="product"] [data-g4camp-toggle]')].map(node=>node.dataset.g4campToggle);
  const noCampaignDuplicates = new Set(campaignKeys).size === campaignKeys.length;
  els.launcher.hidden=true; els.appShell.hidden=false; activeView='gate';
  els.contentArea.innerHTML=presented;
  const platform = document.querySelector('[data-gate-scope="product"] [data-g4-platform-v1="vk"]');
  platform.querySelector(':scope > summary').click();
  const opened = platform.open && state.ui.disclosureOpenV512[guruDisclosureKeyV512(platform)] === true;
  for(const id of ['google','meta']) document.querySelector('[data-gate-scope="product"] [data-g4-platform-v1="'+id+'"] > summary').click();
  const metaRoot=document.querySelector('[data-gate-scope="product"] [data-g4-platform-v1="meta"]');
  const metaGoal=metaRoot.querySelector('[data-g4-paid-field-v1="campaignGoal"]');
  metaGoal.value='Edited Meta goal';metaGoal.dispatchEvent(new Event('input',{bubbles:true}));
  ecosystem.editIsolated=g4PaidSmmStoreV1(product.id).platforms.meta.fields.campaignGoal==='Edited Meta goal' &&
    g4PaidSmmStoreV1(product.id).platforms.vk.fields.campaignGoal==='Продажи кроссовок' && !g4PaidSmmStoreV1(other.id)?.platforms?.meta?.fields?.campaignGoal;
  const youtubeLink=g3ProductJourneyFindSource({kind:'gate4-product-stage',productId:product.id,stage:'aware',area:'media'});
  ecosystem.legacyLink=!!youtubeLink && !!youtubeLink.closest('[data-g4-platform-v1]');

  const linked = g3ProductJourneyFindSource({kind:'gate4-product-stage',productId:product.id,stage:'aware',area:'paid_social'});
  if(linked) g3ProductJourneyRevealSource(linked);
  const oldLinkWorks = !!linked && linked.getClientRects().length>0;
  const restored = parse(gate4ProductionHtml()).querySelector('[data-gate-scope="product"] [data-g4-platform-v1="vk"]').open;
  ui.selectedProductId=other.id;
  const otherHtml=gate4ProductionHtml();
  const isolation = !parse(otherHtml).querySelector('[data-g4five-product-v523="'+product.id+'"]') &&
    !parse(otherHtml).querySelector('[data-gate-scope="product"] [data-g4-platform-v1="vk"]').open;
  ui.selectedProductId=product.id;
  const beforeNodes = [...old.querySelectorAll('[data-g4five-company-v523], [data-g4five-product-v523]')].map(map=>({scope:map.hasAttribute('data-g4five-company-v523')?'company':'product',tools:inventory(map),count:new Set(inventory(map)).size}));
  const unknown=document.createElement('article'); unknown.dataset.g4fiveToolV523='custom-kept'; unknown.innerHTML='<button data-original-action="keep">Ручное действие</button>';
  const unknownRaw=parse(raw); unknownRaw.querySelector('[data-g4five-company-v523] .g4five-tool-list-v523').append(unknown);
  const unknownView=parse(organize(unknownRaw.innerHTML));
  const fallbackKept=unknownView.querySelectorAll('[data-g4-company-tool-extra] [data-g4five-tool-v523="custom-kept"]').length===1 && !!unknownView.querySelector('[data-original-action="keep"]');
  await guruFlushUiPreferenceSave({cloud:false,synchronous:true});
  if(_saveTimer) { clearTimeout(_saveTimer); _saveTimer=null; }
  await saveState();
  const committed = await guruQueueWorkspaceSave({workspace:state,projectId:activeProjectId,quiet:true,cloud:false});
  if(committed!==true) throw new Error('Synthetic durable save failed');
  const primaryBefore = [...old.querySelectorAll('.g4five-tool-list-v523 > *')].flatMap(node => node.matches('[data-g4five-aware-block-v544]') ? [...node.querySelector(':scope > .g4five-aware-block-content-v544').children] : [node]);
  primaryBefore.push(...old.querySelectorAll('[data-gate-scope] > [data-gate4-blog-scope], [data-g4-smm-visualization-block] > .g4-platform-body-v1 > *'));
  const primaryAfter = [...current.querySelectorAll('[data-g4-product-tool-slot-v1] > *, [data-g4-platform-scope-v1=product] > .g4-platform-body-v1 > *, [data-g4five-company-v523] > [data-g4-smm-strategy-v298], .g4-promotion-native-tools > *, [data-g4-smm-visualization-block] > .g4-platform-body-v1 > *')];
  return { ecosystem, savedCampaignKeys, primaryBefore:primaryBefore.length,primaryAfter:primaryAfter.length, savedPlatforms:Object.keys(state.ui.disclosureOpenV512).filter(key=>key.includes("g4:platform:") && state.ui.disclosureOpenV512[key]), parity, stateKept, strategyKept, changedPaths, mainIntegrated, sourceKept, stageHeadersGone, preparationAbsent, navigatorClean, guideFallsBack, platformTitles, noEmpty, noCampaignDuplicates, opened, oldLinkWorks, restored, isolation, beforeNodes,
    countBefore:new Set(beforeInventory).size,countAfter:new Set(afterInventory).size, fallbackKept, projectId:activeProjectId };
}

function yandexCardsScenario(baseline) {
  rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
  scheduleCloudSync = () => {}; scheduleProjectsCloudSync = () => {};
  const project = { id: "yandex-cards-synthetic", name: "Яндекс · проверка карточек", lifecycleStatus: "active" };
  projects = [project];
  state = createFreshWorkspace(project);
  activeProjectId = project.id;
  const product = { id: "yandex-product-a", name: "Первый товар", categoryId: "" };
  const other = { id: "yandex-product-b", name: "Второй товар", categoryId: "" };
  state.project.catalogItemsV189.push(product, other);
  const ui = guruV194Ui(state);
  ui.selectedProductId = product.id;
  ui.selectedCategoryId = "__uncategorized__";
  const marketing = state.gates.find(gate => gate.id === "gate-0").cards.find(isMegaMarketingCard);
  marketing.megaMarketing.channels = [
    { channel: "Яндекс Директ", platform: "РСЯ", type: "Медийная" },
    { channel: "Яндекс Директ", platform: "Поиск", type: "Поисковая" },
  ];
  activeView = "gate";
  activeGateId = "gate-4";
  els.launcher.hidden = true;
  els.appShell.hidden = false;
  const channels = g4LaunchChannels();
  const rsya = channels.find(g4IsYandexRsyaChannel);
  const search = channels.find(g4IsYandexSearchChannel);
  const rsyaKey = g4CampaignStateKey(product.id, rsya.key);
  const searchKey = g4CampaignStateKey(product.id, search.key);
  const campaign = g4EnsureLaunchCampaigns()[rsyaKey];
  campaign.campaignName = "Кампания РСЯ на первом товаре";
  const rsyaData = ensureGate4RsyaV289(product.id);
  const audienceType = baseline ? "cold_interests" : "retargeting_viewed";
  rsyaData.groups.push(g4RsyaBlankGroupV289({ id: "legacy-yandex-group", name: "Посетители карточки",
    audienceType, retargetingSegments: "Посетители сайта", creativeIdea: "Подборка для посетителей" }));
  (state.gate6Calendar ||= {}).entries = [{ id: "yandex-calendar-action", tool: "yandex_rsya", type: "campaign",
    title: "Проверить рекламу РСЯ", date: "2026-12-01", productIds: [product.id], status: "planned" }];
  const aliases = [["content_creatives", "appeal"], ["product_gallery", "ask"], ["retargeting", "advocate"]];
  const scope = '[data-gate-scope="product"] [data-g4-platform-v1="yandex"]';
  const alias = id => els.contentArea.querySelector(scope + ' [data-g4five-tool-v523="' + id + '"]');
  const sourceData = () => JSON.stringify([state.gate4Rsya, state.gate4Production.campaigns,
    state.gate3Gate4StructureV290, state.gate4?.implementations, state.gate6Calendar]);
  const before = sourceData();
  renderGate();
  const canonical = els.contentArea.querySelector(scope + ' [data-g4five-nav-row-v545="media_yandex"]');
  const rsyaHeaders = canonical.querySelectorAll('[data-g4camp-toggle="' + rsyaKey + '"]');
  const searchHeaders = els.contentArea.querySelectorAll(scope + ' [data-g4camp-toggle="' + searchKey + '"]');
  const guide = nowGuideGate4Items().filter(item => item.scope === "product");
  const cards = aliases.map(([id]) => Boolean(alias(id)));
  const guideCards = aliases.map(([id]) => guide.some(item => item.id === id));
  const canonicalGuide = [rsya.key, search.key].map(key => guide.filter(item => item.kind === "channel" && item.id === key).length);
  const calendar = [...canonical.querySelectorAll('[data-g4-calendar-tool="yandex_rsya"]')].map(node => node.textContent.includes("Проверить рекламу РСЯ"));
  const duplicateRoutes = ["content_creatives", "retargeting"].map(id => {
    const link = alias(id)?.querySelector("[data-g3-execution-target-v282]");
    return link ? JSON.parse(link.dataset.g3ExecutionTargetV282) : null;
  });
  const galleryFields = alias("product_gallery")?.querySelectorAll("input,textarea,select,button,a").length ?? null;
  const previewUnchanged = sourceData() === before;
  const target = { kind: "gate4-rsya", productId: product.id, channelKey: rsya.key, launchType: rsya.launchType };
  const targetNode = g3ProductJourneyFindSource(target);
  g3ProductJourneyRevealSource(targetNode);
  if (!canonical.querySelector('[data-g4rsya-product="' + product.id + '"]')) {
    canonical.querySelector('[data-g4camp-toggle="' + rsyaKey + '"]').click();
  }
  const route = [Boolean(targetNode && canonical.contains(targetNode)),
    Boolean(canonical.querySelector('[data-g4rsya-product="' + product.id + '"]')),
    state.gate4Rsya[normalizeAspectKey(product.id)].groups.some(group => group.id === "legacy-yandex-group" && group.audienceType === audienceType)];
  const canonicalCount = [rsyaHeaders.length, searchHeaders.length];
  const retargetRoutes = baseline ? [] : g4FiveReadViewV523(() => {
    const snapshot = g3ProductJourneySnapshot(product);
    return [{ resolver: "retargeting" }, { resolver: "retargeting", channelKeys: [rsya.key] }].map(item => {
      const result = g3ExecutionResolveV282(item, snapshot);
      return [result.status, result.target?.kind, result.target?.channelKey];
    });
  });

  const stages = {};
  (state.gate4 ||= {}).implementations = aliases.map(([id, stage]) => {
    const instanceId = "g3-5a-" + stage + "-" + id;
    const implementationId = "saved-yandex-" + id;
    const item = { instanceId, implementationId };
    if (id !== "product_gallery") item.toolId = id;
    stages[stage] = { groups: [{ items: [item] }] };
    return { id: implementationId, mapInstanceId: instanceId, name: "Сохранённая запись " + id, status: "in_progress" };
  });
  state.gate3Gate4StructureV290 = { byProduct: { [product.id]: { stages } } };
  const withSaved = sourceData();
  renderGate();
  const savedRecords = aliases.map(([id]) => Boolean(alias(id)?.querySelector('[data-g4-map-implementation-id-v290="saved-yandex-' + id + '"]')));
  const savedRoutes = aliases.map(([id]) => {
    const node = g3ProductJourneyFindSource({ kind: "gate4-map-implementation", productId: product.id,
      implementationId: "saved-yandex-" + id });
    return Boolean(node && alias(id)?.contains(node));
  });
  const savedInstanceRoutes = aliases.map(([id, stage]) => {
    const node = g3ProductJourneyFindSource({ kind: "gate4-map-implementation", productId: product.id,
      instanceId: "g3-5a-" + stage + "-" + id });
    return Boolean(node && node === alias(id));
  });
  const savedDataIntact = sourceData() === withSaved;
  const shared = stages.advocate.groups[0].items[0];
  shared.implementationId = "saved-yandex-content_creatives";
  state.gate4.implementations.push({ ...state.gate4.implementations[0], name: "Повтор старого ID" });
  renderGate();
  const sharedEditors = els.contentArea.querySelectorAll(scope + ' [data-g4-map-implementation-id-v290="saved-yandex-content_creatives"]').length;
  shared.implementationId = "saved-yandex-retargeting";
  ui.selectedProductId = other.id;
  renderGate();
  const secondProduct = aliases.map(([id]) => Boolean(alias(id)?.querySelector("[data-g4-map-implementation-id-v290]")));
  return { cards, guideCards, canonicalGuide, calendar, duplicateRoutes, galleryFields, previewUnchanged, route, canonicalCount,
    savedRecords, savedRoutes, savedInstanceRoutes, savedDataIntact, sharedEditors, secondProduct, retargetRoutes, rsyaChannelKey: rsya.key, productId: product.id };
}

try {
  await call("Runtime.enable");
  await call("Page.enable");
  await call("Emulation.setDeviceMetricsOverride", { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });
  await call("Page.addScriptToEvaluateOnNewDocument", { source:
    "{ const nativeFetch = window.fetch.bind(window); window.fetch = (input, init) => String(input).includes('/api/') ? Promise.resolve(new Response(JSON.stringify({ ok: true, projects: [], workspaces: [] }), { status: 200, headers: { 'Content-Type': 'application/json' } })) : nativeFetch(input, init); }" });
  await call("Page.navigate", { url: appUrl });
  const readyDeadline = Date.now() + 18000;
  while (!await evaluate('document.readyState === "complete" && typeof guruStrategicCtaChoicesV1 === "function"')) {
    if (Date.now() > readyDeadline) throw new Error("GURU runtime did not load");
    await new Promise(resolve => setTimeout(resolve, 100));
  }
  await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
  if (process.env.GURU_YANDEX_CARDS_BROWSER === "1" || process.env.GURU_YANDEX_CARDS_BASELINE === "1") {
    const baseline = process.env.GURU_YANDEX_CARDS_BASELINE === "1";
    const report = await evaluate("(" + yandexCardsScenario.toString() + ")(" + baseline + ")");
    console.log("Yandex cards:", JSON.stringify(report));
    assert.deepEqual(report.cards, [baseline, baseline, baseline]);
    assert.deepEqual(report.guideCards, [baseline, baseline, baseline]);
    assert.deepEqual(report.canonicalCount, [1, 1]);
    assert.deepEqual(report.canonicalGuide, [1, 1]);
    assert.deepEqual(report.calendar, [true]);
    assert.deepEqual(report.route, [true, true, true]);
    assert.equal(report.previewUnchanged, true);
    assert.deepEqual(report.secondProduct, [false, false, false]);
    if (baseline) {
      assert(report.duplicateRoutes.every(target => target?.kind === "gate4-rsya" && target.channelKey === report.rsyaChannelKey && target.productId === report.productId));
      assert.equal(report.galleryFields, 0);
    } else {
      assert.deepEqual(report.savedRecords, [true, true, true]);
      assert.deepEqual(report.savedRoutes, [true, true, true]);
      assert.deepEqual(report.savedInstanceRoutes, [true, true, true]);
      assert.equal(report.sharedEditors, 1);
      assert.deepEqual(report.retargetRoutes, Array.from({ length: 2 }, () => ["ready", "gate4-rsya", report.rsyaChannelKey]));
      assert.equal(report.savedDataIntact, true);
    }
    console.log("PASS Yandex product cards, RSYA and Search, navigator, calendar and legacy records");
    if (new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
  } else if (process.env.GURU_PLATFORM_LAYOUT_ONLY === '1') {
    await call('Emulation.setDeviceMetricsOverride',{width:390,height:844,deviceScaleFactor:1,mobile:false});
    const layout = await evaluate(`(()=>{
      rememberAccessUnlocked();setAccessState(true);scheduleCloudSync=()=>{};scheduleProjectsCloudSync=()=>{};
      const project={id:'platform-layout-synthetic',name:'Layout synthetic',lifecycleStatus:'active'};
      projects=[project];activeProjectId=project.id;state=createFreshWorkspace(project);
      state.project.catalogItemsV189.push({id:'layout-product',name:'Тестовый товар',categoryId:''});
      guruV194Ui(state).selectedProductId='layout-product';els.launcher.hidden=true;els.appShell.hidden=false;activeView='gate';activeGateId='gate-4';renderGate();
      const platform=document.querySelector('[data-gate-scope="product"] [data-g4-platform-v1="vk"]');platform.querySelector(':scope>summary').click();
      const row=platform.querySelector('[data-g4five-nav-row-v545="paid_vk"]');
      row.scrollIntoView({block:'center'});
      return {statusRow:getComputedStyle(row.querySelector('.g4five-nav-status-v545')).gridRowStart,
        titleWidth:row.querySelector('summary strong').getBoundingClientRect().width,
        noOverflow:document.documentElement.scrollWidth<=innerWidth+2};})()`);
    assert.equal(layout.statusRow,'4');assert(layout.titleWidth>120);assert.equal(layout.noOverflow,true);
    const shot=await call('Page.captureScreenshot',{format:'png'});await writeFile('/tmp/gate3-platforms-mobile-layout.png',Buffer.from(shot.data,'base64'));
    console.log('PASS platform mobile container query:',JSON.stringify(layout));
  } else {
  const report = await evaluate("(" + browserScenario.toString() + ")()");
  console.log("Raw renderer regression:", JSON.stringify(Object.fromEntries(Object.entries(report).filter(([key,value])=>value !== true))));
  assert.equal(report.groups, "content_smm,paid_social,media");
  assert.equal(report.organicRows, "organic_strategy,organic_vk,organic_telegram,organic_instagram,organic_youtube");
  assert.equal(report.paidRows, "paid_vk,paid_telegram_ads,paid_telegram_seeding,paid_meta");
  assert.equal(report.mediaRows, "media_yandex,media_google,media_youtube");
  assert.equal(report.headings, "Органический контент · Продукт/Услуга|Рекламный контент · Продукт/Услуга|Медийная реклама");
  for (const [key, value] of Object.entries(report)) {
    if (["groups", "organicRows", "paidRows", "mediaRows", "headings", "routingCounts", "routingSource"].includes(key)) continue;
    assert.equal(value, true, key + " failed");
  }
  const clip = await evaluate(`(() => {
    document.querySelectorAll('[data-g4five-nav-row-v545]').forEach((row) => { row.open = false; });
    const first = document.querySelector('[data-g4five-aware-block-v544="content_smm"]');
    const last = document.querySelector('[data-g4five-aware-block-v544="media"]');
    const a = first.getBoundingClientRect(), b = last.getBoundingClientRect();
    return { x: Math.max(0, a.left + scrollX - 12), y: Math.max(0, a.top + scrollY - 12),
      width: a.width + 24, height: b.bottom - a.top + 24, scale: 1 };
  })()`);
  const shot = await call("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip });
  await writeFile("/tmp/gate4-aware-navigation-smoke.png", Buffer.from(shot.data, "base64"));
  await call("Emulation.setDeviceMetricsOverride", { width: 390, height: 844, deviceScaleFactor: 1, mobile: false });
  assert.equal(await evaluate("document.documentElement.scrollWidth <= window.innerWidth + 2"), true,
    "Navigation overflows mobile viewport");
  const mobileClip = await evaluate(`(() => {
    const row = document.querySelector('[data-g4five-nav-row-v545="organic_vk"]');
    const box = row.getBoundingClientRect();
    return { x: 0, y: Math.max(0, box.top + scrollY - 20), width: window.innerWidth,
      height: Math.min(520, document.documentElement.scrollHeight - box.top - scrollY + 20), scale: 1 };
  })()`);
  const mobileShot = await call("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip: mobileClip });
  await writeFile("/tmp/gate4-aware-navigation-mobile-smoke.png", Buffer.from(mobileShot.data, "base64"));
  const platformReport = await evaluate('(' + platformScenario.toString() + ')()');
  console.log('Platform preservation diagnosis:',JSON.stringify({stateKept:platformReport.stateKept,strategyKept:platformReport.strategyKept,changedPaths:platformReport.changedPaths}));
  for (const [key,value] of Object.entries(platformReport.parity)) assert.equal(value,true,'platform '+key+' parity');
  for (const key of ['mainIntegrated','sourceKept','stageHeadersGone','preparationAbsent','navigatorClean','guideFallsBack','noEmpty','noCampaignDuplicates','opened','oldLinkWorks','restored','isolation','fallbackKept']) assert.equal(platformReport[key],true,key);
  assert.equal(platformReport.countBefore,platformReport.countAfter);
  assert.equal(platformReport.primaryBefore,platformReport.primaryAfter);
  // 33 tools plus the product visualization of the product content plan.
  assert.equal(platformReport.primaryBefore,34);
  for(const [key,value] of Object.entries(platformReport.ecosystem)) if(!['googleContents','metaContents'].includes(key)) assert.equal(value,true,key);
  assert.deepEqual(platformReport.ecosystem.googleContents,['google_search','media_google','media_youtube','organic_youtube']);
  assert.deepEqual(platformReport.ecosystem.metaContents,['organic_instagram','paid_meta']);

  console.log('PASS platform projection:',JSON.stringify(platformReport));
  const timeOrigin = await evaluate('performance.timeOrigin');
  await call('Page.reload');
  for(let i=0;i<200;i++) {
    try { if(await evaluate('performance.timeOrigin !== '+timeOrigin+' && document.readyState === "complete" && typeof openProject === "function"')) break; } catch {}
    await new Promise(resolve=>setTimeout(resolve,100));
  }
  const reopened = await evaluate(`(async()=>{
    await openProject(${JSON.stringify(platformReport.projectId)});
    activeView='gate';activeGateId='gate-4';renderGate();
    return { id:activeProjectId,selected:g4ProductPickSelected(state)?.id,
      opened:document.querySelector('[data-gate-scope="product"] [data-g4-platform-v1="vk"]')?.open,
      saved:Object.keys(state.ui?.disclosureOpenV512 || {}).filter(key=>key.includes('g4:platform:') && state.ui.disclosureOpenV512[key]),
      platforms:document.querySelectorAll('[data-gate-scope="product"] [data-g4-platform-v1]').length,
      noStageHeaders:!document.querySelector('.g4five-stage-v523 > header'),
      preparationAbsent:!document.querySelector('[data-g4five-preparation-v523], [data-g4-readiness-card]'),
      savedCheck:g4ReadinessProductRowV225('nav-shoes','card-148','smoke-retired-row',state)?.comment,
      googleOpen:document.querySelector('[data-gate-scope="product"] [data-g4-platform-v1="google"]')?.open,
      metaOpen:document.querySelector('[data-gate-scope="product"] [data-g4-platform-v1="meta"]')?.open,
      metaGoal:g4PaidSmmStoreV1('nav-shoes')?.platforms?.meta?.fields?.campaignGoal,
      placements:g4PaidSmmStoreV1('nav-shoes')?.platforms?.meta?.fields?.placements,
      savedCampaigns:Object.entries(state.gate4Production.campaigns).filter(([key,row])=>row.notes?.startsWith('Saved ecosystem campaign')).map(([key,row])=>({key,name:row.campaignName,notes:row.notes})),

      paid:state.gate4PaidSmmV1?.byProduct?.['nav-shoes'] || state.gate4PaidSmmV1?.['nav-shoes'] };
  })()`);
  console.log('Reopen diagnosis:',JSON.stringify(reopened));
  assert.equal(reopened.id, platformReport.projectId);
  assert.equal(reopened.selected,'nav-shoes');assert.equal(reopened.opened,true);
  assert.equal(reopened.noStageHeaders,true);assert(reopened.platforms>0);
  assert.equal(reopened.preparationAbsent,true);
  assert.equal(reopened.savedCheck,'Historical preparation check');
  assert.equal(reopened.googleOpen,true);assert.equal(reopened.metaOpen,true);
  assert.equal(reopened.metaGoal,'Edited Meta goal');assert.equal(reopened.placements,'Facebook Feed / Instagram Stories');
  assert.deepEqual(reopened.savedCampaigns.map(row=>row.key).sort(),platformReport.savedCampaignKeys.sort());
  assert(reopened.savedCampaigns.every(row=>row.name.startsWith('Saved ') && row.notes.startsWith('Saved ecosystem campaign')));

  console.log('PASS durable save/reload/openProject:',JSON.stringify(reopened));
  await call('Emulation.setDeviceMetricsOverride',{width:1440,height:1000,deviceScaleFactor:1,mobile:false});
  const platformShot=await call('Page.captureScreenshot',{format:'png'});
  await writeFile('/tmp/gate3-platforms-desktop.png',Buffer.from(platformShot.data,'base64'));
  await call('Emulation.setDeviceMetricsOverride',{width:390,height:844,deviceScaleFactor:1,mobile:false});
  assert.equal(await evaluate('document.documentElement.scrollWidth <= innerWidth + 2'),true,'platform mobile overflow');
  assert.equal(await evaluate("getComputedStyle(document.querySelector('[data-gate-scope=\"product\"] [data-g4five-nav-row-v545=\"paid_vk\"] .g4five-nav-status-v545')).gridRowStart"),'4','platform mobile status row');
  const platformMobile=await call('Page.captureScreenshot',{format:'png'});
  await writeFile('/tmp/gate3-platforms-mobile.png',Buffer.from(platformMobile.data,'base64'));
  if (process.env.GURU_PLATFORM_BROWSER === '1' && new URL(appUrl).port === '3000')
    console.log('PASS working browser ' + await evaluate('GURU_BUILD_INFO.version'));


  }
} finally {
  socket.close();
  await browserCall('Target.disposeBrowserContext', { browserContextId });
  browserSocket.close();
}

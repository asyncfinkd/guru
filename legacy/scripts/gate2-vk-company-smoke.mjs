import assert from 'node:assert/strict';
import fs from 'node:fs/promises';

// Fast functional mode for the existing Harness's 60-second check budget.
// The full browser mode below still exercises the UI and persistent reopening.
const workingBrowser = process.env.GURU_VK_COMPANY_BROWSER === '1';
if (process.env.GURU_VK_NODE_CHECK === '1' || !workingBrowser && !process.env.GURU_CHROME_DEBUG_PORT) {
  const { default: vm } = await import('node:vm');
  const source = await fs.readFile(new URL('../gate2-vk-company.js', import.meta.url), 'utf8');
  const metrikaSource = await fs.readFile(new URL('../gate2-metrika-unified.js', import.meta.url), 'utf8');
  const markdownHelpers = metrikaSource.slice(metrikaSource.indexOf('function g2muVerbatimInline('), metrikaSource.indexOf('function g2muOrderMarkdownHtml('));
  const callbacks = [];
  let change;
  const record = { values: { vkAccount: '123', pixelId: '456', vkCommunityUrl: 'https://vk.ru/synthetic' },
    steps: { account: { result: 'done', params: { manual: 'preserve' } } }, history: [],
    verification: { result: 'passed', fingerprint: 'legacy' } };
  const workspace = { project: { id: 'synthetic-vk-node', name: 'Synthetic', website: 'https://example.test/' }, record };
  const config = { id: 'company-vk' };
  const escape = value => String(value ?? '').replace(/[&<>"']/g, char => ({ '&':'&amp;', '<':'&lt;', '>':'&gt;', '"':'&quot;', "'":'&#39;' })[char]);
  const context = vm.createContext({ state: workspace, activeProjectId: workspace.project.id, URL, Date, Map, Set,
    G2_SERVICE_BLOCK_CONFIGS: new Map([['company-vk', config]]),
    document: { addEventListener(type, fn) {
      if (type === 'click') callbacks.push(fn);
      if (type === 'change') change = fn;
    } },
    localStorage: { getItem: () => null },
    g2wDef: () => ({ steps: [['id', '', 'pixelId', 'ID']] }),
    g2wValue: (_d, _p, key, ws = workspace) => ws.record.values[key] || '',
    g2wUsage: (_kind, ws = workspace) => ws.record.values.used || '',
    g2wRecord: (_d, _p, _create, ws = workspace) => ws.record,
    g2ServiceBlockRecord: (_c, _p, _create, ws = workspace) => ws.record,
    g2ServiceBlockEnsureCard() {}, g2ServiceBlockSafeHref: value => value || '',
    megaPlatformUrl: () => "", g2c2DomainWebsite: ws => ws.project.website, g2wCompanyValue: () => '',
    g2wStatus: () => 'not_started', g2UnifiedBlockHtml: () => '', g2ServiceBlockRefresh() {},
    g2wFieldHtml: () => '<input data-g2w-field="pixelId">',
    guruV194Products: () => [], guruV194ProjectId: () => workspace.project.id,
    g2wSave() {}, g2wRefresh() {}, guruGateReadinessCache: new Map(), escapeHtml: escape, escapeAttr: escape,
    g2ResultVerificationParts: () => ({ key: 'synthetic', header: 'Контекст', instructions: 'Инструкция', proof: 'Источник', check: 'Сверка' }),
  });
  vm.runInContext(markdownHelpers, context);
  vm.runInContext(source, context);
  vm.runInContext('g2VkRefresh = () => {}', context);
  const run = text => vm.runInContext(text, context);
  const before = JSON.stringify({ old: record.steps.account, verification: record.verification });
  const click = (id, result) => {
    const button = { dataset: { g2vkStepId: id, g2vkReview: result }, closest: () => ({}) };
    callbacks[0]({ target: { closest: () => button } });
  };
  assert.deepEqual(JSON.parse(run('JSON.stringify([G2_VK_SECTIONS.filter(s=>s.area!=="ads").length,G2_VK_SECTIONS.filter(s=>s.area==="ads").length,G2_VK_ADS_ALL_IDS.length,G2_VK_PIXEL_IDS.length])')), [5,5,16,7]);
  assert.equal(run('g2VkCanPass("sync_ready")'), true);
  click('sync_ready', 'pending');
  assert.equal(run('g2VkStepStatus("sync_ready")'), 'needs_check');
  assert.equal(record.values.vkCatalogUse, undefined);
  click('sync_ready', 'failed');
  assert.equal(run('g2VkStepStatus("sync_ready")'), 'problem');
  click('sync_ready', 'passed');
  assert.equal(run('g2VkStepStatus("sync_ready")'), 'ready');
  assert.equal(record.values.vkCatalogUse, 'yes');
  assert.deepEqual(Array.from(run('["s11", "s12", "sync_admin", "sync_goods", "sync_source"].map(id => g2VkStepStatus(id))')),
    Array(5).fill('not_started'));
  click('sync_ready', 'reset');
  assert.equal(run('g2VkStepStatus("sync_ready")'), 'not_started');
  assert.equal(record.history.at(-1).result, 'passed');
  delete record.values.vkCatalogUse;
  record.values.vkCatalogEvidence = '2026-11-17; SKU-A; https://vk.ru/market-test; 100→110; no duplicate';
  assert.match(run('g2VkCatalogPassBlocker("sync_admin")'), /1\.1/);
  click('sync_admin', 'passed');
  assert.equal(record.values.vkCatalogUse, undefined);
  click('s11', 'passed');
  assert.match(run('g2VkCatalogPassBlocker("sync_admin")'), /1\.2/);
  for (const id of ['s12', 's21', 's22', 's31', 's32']) click(id, 'passed');
  assert.equal(run('g2VkCanPass("sync_admin")'), true);
  assert.equal(run('g2VkCanPass(G2_VK_CATALOG_STEPS[1].id)'), false);
  click('sync_admin', 'pending');
  assert.equal(record.values.vkCatalogUse, undefined);
  click('sync_admin', 'passed');
  assert.equal(record.values.vkCatalogUse, 'yes');
  const catalogIds = run('G2_VK_CATALOG_STEPS.map(step => step.id)');
  for (const id of catalogIds.slice(1)) {
    assert.equal(run(`g2VkCanPass(${JSON.stringify(id)})`), true, id);
    click(id, 'passed');
    assert.equal(run(`g2VkStepStatus(${JSON.stringify(id)})`), 'ready', id);
  }
  click('sync_admin', 'reset');
  assert.equal(run('g2VkStepStatus("sync_admin")'), 'not_started');
  assert.equal(run('g2VkStepStatus("sync_goods")'), 'recheck');
  assert.equal(run('g2VkStepStatus("sync_ready")'), 'ready');
  click('sync_admin', 'passed');
  assert.equal(run('g2VkStepStatus("sync_ready")'), 'ready');
  const current = record.steps.sync_ready;
  const legacyReview = (id, result) => ({ step_id: id, result, fingerprint: run(`g2VkExtraFingerprint("${id}")`), checkedAt: '2026-11-24T08:00:00Z' });
  record.steps.sync_first = legacyReview('sync_first', 'passed');
  record.steps.sync_update = legacyReview('sync_update', 'failed');
  record.steps.sync_ready = legacyReview('sync_ready', 'passed');
  const archived = JSON.stringify(record.steps.sync_first);
  assert.equal(run('g2VkStepStatus("sync_ready")'), 'problem');
  assert.equal(run('g2VkSelectedReview("sync_ready", "problem")'), '');
  record.steps.sync_update = legacyReview('sync_update', 'passed');
  assert.equal(run('g2VkStepStatus("sync_ready")'), 'recheck');
  const earlierFinal = JSON.stringify(record.steps.sync_ready);
  const summary = run('g2VkLegacyCatalogHtml()');
  assert.match(summary, /Прежние отметки 5.4–5.12/);
  assert.match(summary, /5\.9\. Проверьте первую выгрузку в сообщество/);
  assert.equal(run('g2VkCanPass("sync_ready")'), true);
  click('sync_ready', 'passed');
  assert.equal(run('g2VkStepStatus("sync_ready")'), 'ready');
  assert.equal(record.steps.sync_ready.fingerprint, current.fingerprint);
  assert.equal(JSON.stringify(record.steps.sync_first), archived);
  assert.ok(record.history.some(entry => JSON.stringify(entry) === earlierFinal));
  record.values.vkCatalogEvidence = '';
  assert.equal(run('g2VkStepStatus("sync_ready")'), 'recheck');
  click('sync_ready', 'passed');
  assert.equal(run('g2VkStepStatus("sync_ready")'), 'ready');
  const beforeOptOut = JSON.stringify(record.steps.sync_ready);
  record.values.vkCatalogUse = 'no';
  assert.equal(run('g2VkStepStatus("sync_ready")'), 'needs_check');
  record.values.vkCatalogReason = 'Only services';
  assert.equal(run('g2VkStepStatus("sync_ready")'), 'not_needed');
  click('sync_admin', 'passed');
  click('sync_ready', 'passed');
  assert.equal(record.values.vkCatalogUse, 'no');
  assert.equal(JSON.stringify(record.steps.sync_ready), beforeOptOut);
  assert.equal(before, JSON.stringify({ old: record.steps.account, verification: record.verification }));
  assert.deepEqual(Array.from(catalogIds), ['sync_admin', 'sync_goods', 'sync_source', 'sync_ready']);
  assert.ok(run('g2VkGuideDetails(g2VkActionGuideHtml(G2_VK_CATALOG_STEPS[0]))').includes('<summary>Сверка (инструкция)</summary>'));
  const guide = run('g2VkCatalogGuideHtml()');
  assert.equal((guide.match(/<summary>/g) || []).length, 3);
  assert.equal((guide.match(/<h6>/g) || []).length, 9);
  assert.match(guide, /<th>Что проверяем<\/th>/);
  assert.match(guide, /<ol start="9">/);
  assert.doesNotMatch(guide, /Коричное яблоко|korichnoe_yabloko|Новогодние подарки 2027|<!--/u);
  workspace.project.name = 'Коричное яблоко';
  assert.doesNotMatch(run('g2VkCatalogGuideHtml()'), /korichnoe_yabloko/);
  workspace.project.website = 'https://k-apple.ru:tag@another.example/';
  assert.doesNotMatch(run('g2VkCatalogGuideHtml()'), /korichnoe_yabloko/);
  workspace.project.website = 'https://www.k-apple.ru/';
  const projectGuide = run('g2VkCatalogGuideHtml()');
  assert.equal((projectGuide.match(/<table>/g) || []).length, 3);
  assert.match(projectGuide, /25 ноября 2026 года/);
  assert.match(projectGuide, /korichnoe_yabloko\?act=market_group_items/);
  assert.match(projectGuide, /«Авторская одежда»/);
  console.log('PASS VK manual four steps, versioned completion and previous evidence, scoped guide and disclosure markup');
  const pixelIds = Array.from(run('G2_VK_PIXEL_IDS'));
  delete record.values.pixelId;
  for (const id of [...pixelIds].reverse()) {
    assert.equal(run(`g2VkCanPass(${JSON.stringify(id)})`), true, id);
    click(id, 'passed');
    assert.equal(run(`g2VkStepStatus(${JSON.stringify(id)})`), 'ready', id);
  }
  assert.equal(run('g2VkStepStatus("ads_cabinet_id_v2")'), 'needs_check');
  click(pixelIds[4], 'reset');
  assert.equal(run(`g2VkStepStatus("${pixelIds[4]}")`), 'not_started');
  click(pixelIds[4], 'failed');
  assert.equal(run(`g2VkStepStatus("${pixelIds[4]}")`), 'problem');
  click(pixelIds[4], 'passed');

  const confirmWork = () => callbacks[1]({ target: { closest: () => ({ dataset: { g2vkFinalResult: 'passed' }, closest: () => ({}) }) } });
  const originalVerification = JSON.stringify(record.verification);
  assert.equal(run('g2VkCanPass("ads_result_v3")'), true);
  click('ads_result_v3', 'passed');
  assert.equal(run('g2VkStepStatus("ads_result_v3")'), 'ready');
  assert.equal(run('g2VkStepStatus("ads_cabinet_id_v2")'), 'needs_check');
  confirmWork();
  assert.equal(JSON.stringify(record.verification), originalVerification);
  const otherAdsIds = Array.from(run('G2_VK_ADS_ALL_IDS')).filter(id => !pixelIds.includes(id) && id !== 'ads_result_v3');
  for (const id of otherAdsIds) click(id, 'passed');
  assert.match(run('g2VkAdsWorkBlocker()?.message'), /ID пикселя/);
  assert.match(run('g2VkAdsVerificationHtml()'), /data-g2v-step="ads_pixel_v2"/);
  confirmWork();
  assert.equal(JSON.stringify(record.verification), originalVerification);
  record.values.pixelId = 'invalid-id';
  assert.match(run('g2VkAdsWorkBlocker()?.message'), /ID пикселя/);
  const changePixelId = (value) => {
    record.values.pixelId = value;
    change({ target: { dataset: { g2wField: 'pixelId' }, matches: () => true, closest: () => ({}) } });
  };
  changePixelId('456');
  const pendingAdsHtml = run('g2VkAdsVerificationHtml()');
  assert.match(pendingAdsHtml, /Шаг 1[.]3 «Подтвердите маршрут рекламы».*Требует повторной проверки/);
  assert.match(pendingAdsHtml, /data-g2v-step="ads_route_v3"/);
  const statusList = (ids) => ids.map(id => run(`g2VkStepStatus(${JSON.stringify(id)})`));
  assert.deepEqual(statusList(pixelIds), ['ready', 'ready', ...Array(5).fill('recheck')]);
  changePixelId('789');
  assert.deepEqual(statusList(pixelIds), Array(7).fill('recheck'));
  changePixelId('456');
  assert.deepEqual(statusList(pixelIds), ['ready', 'ready', ...Array(5).fill('recheck')]);
  for (const id of [...pixelIds, ...otherAdsIds]) click(id, 'passed');
  click('ads_result_v3', 'passed');
  assert.equal(run('g2VkStepStatus("ads_result_v3")'), 'ready');
  assert.equal(run('g2VkAdsWorkBlocker()'), null);
  const summarySection = () => run('g2VkSectionStatus(G2_VK_SECTIONS.find(section => section.number === "ads5"))');
  assert.equal(summarySection(), 'in_progress');
  assert.match(run('g2VkAdsProgressText(16, 16)'), /Повторите итоговое подтверждение/);
  confirmWork();
  assert.equal(run('g2VkAdsVerificationStatus()'), 'ready');
  assert.ok(record.history.some(entry => JSON.stringify(entry) === originalVerification));
  assert.equal(summarySection(), 'ready');
  assert.equal(run('g2VkAdsProgressText(16, 16)'), '16 из 16 шагов');
  const confirmed = record.verification;
  click('ads_pixel_install_v2', 'reset');
  const legacyEntries = Array.from(run('G2_VK_ADS_ALL_IDS')).map(id => [
    id, id === 'ads_result_v3' ? 'recheck' : run(`g2VkStepStatus("${id}")`), run(`g2VkFingerprint(state, "${id}")`),
  ]);
  record.verification = { ...confirmed, result: 'failed', fingerprint: JSON.stringify(['vk-ads-v2', ...legacyEntries]) };
  assert.equal(run('g2VkStepStatus("ads_result_v3")'), 'ready');
  assert.equal(run('g2VkAdsVerificationStatus()'), 'problem');
  assert.equal(summarySection(), 'problem');
  click('ads_pixel_install_v2', 'passed');
  record.verification = confirmed;
  record.values.pixelId = '789';
  assert.equal(run('g2VkAdsVerificationStatus()'), 'needs_check');
  assert.deepEqual(statusList(pixelIds), Array(7).fill('recheck'));
  record.values.pixelId = '456';
  assert.deepEqual(statusList(pixelIds), Array(7).fill('ready'));
  const site = workspace.project.website;
  workspace.project.website = '';
  assert.match(run('g2VkAdsWorkBlocker()?.message'), /адрес/);
  workspace.project.website = '#test';
  assert.match(run('g2VkAdsWorkBlocker()?.message'), /адрес/);
  const lastVerification = JSON.stringify(record.verification);
  confirmWork();
  assert.equal(JSON.stringify(record.verification), lastVerification);
  workspace.project.website = site;
  record.values.used = 'no';
  const savedPixelReview = JSON.stringify(record.steps[pixelIds[0]]);
  assert.deepEqual(statusList(pixelIds), Array(7).fill('not_needed'));
  assert.equal(run('g2VkAdsWorkBlocker()'), null);
  for (const id of pixelIds) click(id, 'passed');
  assert.equal(JSON.stringify(record.steps[pixelIds[0]]), savedPixelReview);
  assert.deepEqual(statusList(pixelIds), Array(7).fill('not_needed'));
  const beforeSkippedReview = JSON.stringify(record.steps.ads_result_v3);
  click('ads_result_v3', 'passed');
  assert.equal(JSON.stringify(record.steps.ads_result_v3), beforeSkippedReview);
  assert.equal(run('g2VkStepStatus("ads_result_v3")'), 'not_needed');
  assert.equal(summarySection(), 'not_needed');
  assert.equal(run('g2VkAdsProgressText(16, 16)'), '16 из 16 шагов');

  delete record.values.used;
  delete record.values.pixelId;
  workspace.project.website = '';
  context.guruV194Products = () => [{ id: 'synthetic-native-product' }];
  record.values.route = 'messenger';
  assert.deepEqual(statusList(pixelIds), Array(7).fill('not_needed'));
  for (const id of [...otherAdsIds, 'ads_result_v3']) {
    if (run(`g2VkStepStatus(${JSON.stringify(id)})`) !== 'not_needed') click(id, 'passed');
  }
  assert.equal(run('g2VkAdsWorkBlocker()'), null);
  confirmWork();
  assert.equal(run('g2VkAdsVerificationStatus()'), 'ready');
  const resultStepHtml = run('g2VkStepHtml(G2_VK_STEPS.find(step => step.id === "ads_result_v3"))');
  assert.match(resultStepHtml, /<article[^>]*data-g2v-owner="company-vk"/);
  assert.equal((resultStepHtml.match(/<summary>Как сделать<\/summary>/g) || []).length, 1);
  assert.doesNotMatch(resultStepHtml, /data-g2vk-final-source|Где проверили/);
  assert.doesNotMatch(resultStepHtml, /data-g2vk-final-disclosure/);
  assert.ok(resultStepHtml.indexOf('data-g2v-part="instructions"') < resultStepHtml.indexOf('data-g2vk-final-result'));
  console.log('PASS VK independent seven pixel steps and final review mark, guarded work verification and not-needed');

  process.exit(0);
}

const port = process.env.GURU_CHROME_DEBUG_PORT || '9341';
const url = process.env.GURU_APP_URL || 'http://127.0.0.1:4318/';
class Cdp {
  constructor(address) {
    this.socket = new WebSocket(address);
    this.id = 0;
    this.pending = new Map();
    this.ready = new Promise((resolve, reject) => {
      this.socket.addEventListener('open', resolve, { once: true });
      this.socket.addEventListener('error', reject, { once: true });
    });
    this.socket.addEventListener('message', (event) => {
      const data = JSON.parse(event.data);
      const pending = this.pending.get(data.id);
      if (!pending) return;
      this.pending.delete(data.id);
      clearTimeout(pending.timer);
      if (data.error) pending.reject(new Error(data.error.message));
      else pending.resolve(data.result);
    });
  }
  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      const id = ++this.id;
      const timer = setTimeout(() => reject(new Error('CDP timeout: ' + method)), 60000);
      this.pending.set(id, { resolve, reject, timer });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }
  close() { this.socket.close(); }
}

const browserInfo = await (await fetch('http://127.0.0.1:' + port + '/json/version')).json();
const browser = new Cdp(browserInfo.webSocketDebuggerUrl);
let page;
let browserContextId;
try {
  ({ browserContextId } = await browser.call('Target.createBrowserContext'));
  const { targetId } = await browser.call('Target.createTarget', { url: 'about:blank', browserContextId });
  const tabs = await (await fetch('http://127.0.0.1:' + port + '/json')).json();
  page = new Cdp(tabs.find(tab => tab.id === targetId).webSocketDebuggerUrl);
  const evaluate = async (expression) => {
    const reply = await page.call('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (reply.exceptionDetails) throw new Error(reply.exceptionDetails.exception?.description || reply.exceptionDetails.text);
    return reply.result.value;
  };
  await page.call('Runtime.enable');
  await page.call('Page.enable');
  await page.call('Page.navigate', { url });
  for (let i = 0; i < 200; i++) {
    if (await evaluate('document.readyState === "complete" && typeof g2VkBlockHtml === "function"')) break;
    await new Promise(resolve => setTimeout(resolve, 100));
  }
  if (workingBrowser) await checkManualCatalog(page, evaluate);
  else await checkFullVk(page, evaluate);
} finally {
  if (page) page.close();
  if (browserContextId) await browser.call('Target.disposeBrowserContext', { browserContextId });
  browser.close();
}

async function checkManualCatalog(page, evaluate) {
  const waitFor = async (expression) => {
    for (let attempt = 0; attempt < 200; attempt++) {
      try {
        if (await evaluate(expression)) return;
      } catch (error) {
        if (!/context|navigat/i.test(error.message)) throw error;
      }
      await new Promise(resolve => setTimeout(resolve, 75));
    }
    throw new Error('Timed out waiting for: ' + expression);
  };
  const selector = '[data-g2sb-id="company-vk"] [data-g2vk-section="5"]';
  const click = async (selector) => {
    const point = await evaluate(`(async () => {
      const button = document.querySelector(${JSON.stringify(selector)});
      if (!button || button.disabled) throw Error('Step control unavailable');
      button.scrollIntoView({ block: 'center', behavior: 'instant' });
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      const bounds = button.getBoundingClientRect();
      const x = bounds.x + bounds.width / 2;
      const y = bounds.y + bounds.height / 2;
      if (!button.contains(document.elementFromPoint(x, y))) throw Error('Step control obscured');
      return { x, y };
    })()`);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await page.call('Input.dispatchMouseEvent', { type, ...point, button: 'left', clickCount: 1 });
    }
  };
  await page.call('Page.bringToFront');
  await page.call('Emulation.setDeviceMetricsOverride', { width: 1340, height: 1000, deviceScaleFactor: 1, mobile: false });
  await evaluate('Promise.resolve(window.guruLocalBundleReady).then(() => true)');
  const prepare = () => {
    rememberAccessUnlocked();
    setAccessState(true);
    bootstrapAppOnce();
    const project = { id: 'vk-catalog-manual-smoke', name: 'Synthetic VK', website: 'https://vk-catalog.test/',
      lifecycleStatus: 'active', createdAt: new Date().toISOString(), updatedAt: new Date().toISOString() };
    projects = [project];
    activeProjectId = project.id;
    state = createFreshWorkspace(project);
    state.project = { ...state.project, ...project };
    const record = g2VkRecord(state, true);
    record.values.vkCommunityUrl = 'https://vk.ru/synthetic-community';
    record.values.vkAccount = '1234567';
    record.steps.account = { step_id: 'account', result: 'done', params: { manual: 'preserve' } };
    record.history = [{ step_id: 'account', result: 'failed', source_url: 'legacy-check' }];
    record.values.vkCatalogUse = 'yes';
    const catalogReview = (id, result = 'passed') => ({
      step_id: id, result, fingerprint: g2VkExtraFingerprint(id), checkedAt: '2026-11-24T08:00:00Z',
    });
    record.steps.sync_first = catalogReview('sync_first');
    record.steps.sync_update = catalogReview('sync_update', 'failed');
    record.steps.sync_ready = catalogReview('sync_ready');
    delete record.values.vkCatalogUse;
    window.catalogStepIds = G2_VK_CATALOG_STEPS.map(step => step.id);
    window.catalogSnapshot = () => ({
      status: catalogStepIds.map(id => g2VkStepStatus(id)),
      prerequisites: ['s11', 's12'].map(id => g2VkStepStatus(id)),
      sectionStatus: document.querySelector('[data-g2vk-section="5"] [data-g2vk-section-status]')?.textContent,
      evidence: document.querySelector('[data-g2w-field="vkCatalogEvidence"]')?.value,
      record: JSON.stringify(g2VkRecord()),
      mode: document.querySelector('[data-g2w-field="vkCatalogUse"]')?.value,
      progress: document.querySelector('[data-g2vk-section="5"] [data-g2vk-section-progress]')?.textContent,
    });
    activeView = 'gate';
    activeGateId = 'gate-2';
    els.launcher.hidden = true;
    els.appShell.hidden = false;
    nowGuideMarkWorkspaceChanged();
    renderGate();
    const section = document.querySelector('[data-g2sb-id="company-vk"] [data-g2vk-section="5"]');
    for (let ancestor = section; ancestor; ancestor = ancestor.parentElement) {
      if (ancestor.matches('details')) ancestor.open = true;
    }
    const mode = section.querySelector('[data-g2w-field="vkCatalogUse"]');
    const evidence = section.querySelector('[data-g2w-field="vkCatalogEvidence"]');
    const second = section.querySelector('[data-g2vk-step="' + catalogStepIds[1] + '"]');
    const final = section.querySelector('[data-g2vk-step="sync_ready"]');
    const guide = final.querySelector('.g2mu-guide-body');
    return {
      fieldsVisible: mode.checkVisibility() && evidence.checkVisibility(),
      sectionTitle: section.querySelector('h4').textContent,
      guideSections: [...guide.querySelectorAll('summary')].map(summary => summary.textContent),
      guideTable: guide.querySelector('table th').textContent,
      guideIncludesProjectNotes: guide.textContent.includes('Коричное яблоко'),
      guideEnd: guide.querySelector('h6:last-of-type').textContent,
      legacyStepsAsActions: section.querySelectorAll('[data-g2vk-step]').length,
      archived: final.textContent.includes('Прежние отметки 5.4–5.12'),
      earlierFinal: JSON.stringify(record.steps.sync_ready),
      earlierFirst: JSON.stringify(record.steps.sync_first),
      evidenceInFinalStep: evidence.closest('[data-g2vk-step="sync_ready"]') !== null,
      initialMode: mode.value,
      secondDisabled: second.querySelector('.g2mu-step-marker').disabled,
      secondHint: second.querySelector('[data-g2vk-catalog-pass-hint]').textContent,
      secondId: catalogStepIds[1],
    };
  };
  const start = await evaluate('(' + prepare.toString() + ')()');
  assert.equal(start.fieldsVisible, true);
  assert.equal(start.sectionTitle, '5. Синхронизация товаров');
  assert.deepEqual(start.guideSections, ['Что сделать (инструкция)', 'Где нажать / Как проверить (инструкция)', 'Сверка (инструкция)']);
  assert.equal(start.guideTable, 'Что проверяем');
  assert.equal(start.guideIncludesProjectNotes, false);
  assert.match(start.guideEnd, /^И\./);
  assert.equal(start.legacyStepsAsActions, 4);
  assert.equal(start.archived, true);
  assert.equal(start.evidenceInFinalStep, true);
  assert.equal(start.initialMode, '');
  assert.equal(start.secondDisabled, true);
  assert.match(start.secondHint, /5\.1/);
  const finalMark = selector + ' [data-g2vk-step="sync_ready"] .g2mu-actions [data-g2vk-review="passed"]';
  const finalMarker = selector + ' [data-g2vk-step="sync_ready"] .g2mu-step-marker';
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(finalMark)}).getAttribute("aria-pressed")`), 'false');
  await click(finalMark);
  const first = await evaluate('catalogSnapshot()');
  assert.deepEqual(first.status, ['not_started', 'not_started', 'not_started', 'ready']);
  assert.deepEqual(first.prerequisites, ['not_started', 'not_started']);
  assert.equal(first.mode, 'yes');
  assert.equal(first.evidence, '');
  assert.equal(first.progress, '1 из 4 шагов');
  assert.equal(first.sectionStatus, 'В работе');
  await click(finalMarker);
  const reset = await evaluate('catalogSnapshot()');
  assert.equal(reset.status[3], 'not_started');
  assert.equal(reset.progress, '0 из 4 шагов');
  await click(finalMarker);
  const completed = await evaluate('catalogSnapshot()');
  assert.deepEqual(completed.status, first.status);
  assert.equal(completed.progress, '1 из 4 шагов');
  const pixelSection = '[data-g2sb-id="company-vk"] [data-g2vk-section="ads3"]';
  const pixelState = await evaluate(`(() => {
    const section = document.querySelector(${JSON.stringify(pixelSection)});
    for (let parent = section; parent; parent = parent.parentElement) {
      if (parent.matches('details')) parent.open = true;
    }
    const rows = [...section.querySelectorAll('[data-g2vk-step]')];
    return {
      ids: rows.map(row => row.dataset.g2vkStep),
      controlsEnabled: rows.every(row => !row.querySelector('.g2mu-step-marker').disabled &&
        !row.querySelector('.g2mu-actions [data-g2vk-review="passed"]').disabled),
      blankId: !section.querySelector('[data-g2w-field="pixelId"]').value,
      cabinetStatus: g2VkStepStatus('ads_cabinet_id_v2'),
    };
  })()`);
  assert.equal(pixelState.ids.length, 7);
  assert.equal(pixelState.controlsEnabled, true);
  assert.equal(pixelState.blankId, true);
  assert.notEqual(pixelState.cabinetStatus, 'ready');
  const firstPixel = pixelSection + ' [data-g2vk-step="' + pixelState.ids[0] + '"] .g2mu-actions [data-g2vk-review="passed"]';
  const otherPixel = pixelSection + ' [data-g2vk-step="' + pixelState.ids[6] + '"] .g2mu-step-marker';
  await click(otherPixel);
  await click(firstPixel);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(pixelSection)}).querySelector('[data-g2vk-section-progress]').textContent`), '2 из 7 шагов');
  await click(otherPixel);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(pixelSection)}).querySelector('[data-g2vk-section-progress]').textContent`), '1 из 7 шагов');
  const changePixel = (id) => evaluate(`(() => {
    const field = document.querySelector(${JSON.stringify(pixelSection)}).querySelector('[data-g2w-field="pixelId"]');
    field.value = ${JSON.stringify(id)};
    field.dispatchEvent(new Event('input', { bubbles: true }));
    field.dispatchEvent(new Event('change', { bubbles: true }));
    return g2VkStepStatus('ads_pixel_v2');
  })()`);
  assert.equal(await changePixel('456'), 'ready');
  assert.equal(await changePixel('789'), 'recheck');
  assert.equal(await changePixel('456'), 'ready');
  const reviewSection = '[data-g2sb-id="company-vk"] [data-g2vk-section="ads5"]';
  await evaluate(`(() => {
    for (let parent = document.querySelector(${JSON.stringify(reviewSection)}); parent; parent = parent.parentElement) {
      if (parent.matches('details')) parent.open = true;
    }
    return true;
  })()`);
  const resultStep = reviewSection + ' [data-g2vk-step="ads_result_v3"]';
  const resultMarker = resultStep + ' .g2mu-step-marker';
  const resultButton = resultStep + ' .g2mu-actions [data-g2vk-review="passed"]';
  await click(resultMarker);
  assert.equal(await evaluate('g2VkStepStatus("ads_result_v3")'), 'ready');
  await click(resultMarker);
  assert.equal(await evaluate('g2VkStepStatus("ads_result_v3")'), 'not_started');
  await click(resultButton);
  assert.equal(await evaluate('g2VkStepStatus("ads_result_v3")'), 'ready');
  assert.equal(await evaluate('g2VkAdsVerificationStatus()'), 'not_started');
  assert.equal(await evaluate(`document.querySelector('[data-g2vk-final-result="passed"]').disabled`), true);
  assert.match(await evaluate(`document.querySelector('[data-g2vk-final-hint]').textContent`), /Шаг 1[.]1 «Рекламный кабинет и ID».*«Готово»/);
  const guide = resultStep + ' > .g2vk-guide';
  const layout = await evaluate(`(() => {
    const step = document.querySelector(${JSON.stringify(resultStep)});
    const detail = step.querySelector(':scope > .g2vk-guide');
    const field = step.querySelector('[data-g2vk-final-result="failed"]');
    return {
      marker: Boolean(step.querySelector('.g2mu-step-marker')),
      title: step.querySelector('h5').textContent,
      description: step.querySelector('.g2mu-step-heading p').textContent,
      guides: [...step.querySelectorAll(':scope > details > summary')].map(node => node.textContent),
      instructions: [...step.querySelectorAll('[data-g2v-section]')].map(node => node.dataset.g2vSection),
      oneField: document.querySelectorAll('[data-g2sb-id="company-vk"] [data-g2vk-final-source]').length,
      available: !detail.open && !detail.contains(field) && field.checkVisibility(),
      aligned: Math.abs(detail.getBoundingClientRect().left - field.getBoundingClientRect().left) <= 1,
    };
  })()`);
  assert.deepEqual(layout, {
    marker: true,
    title: 'Сведите доказательства рекламной настройки',
    description: 'Подготовьте итоговую ручную проверку кабинета и общего пикселя.',
    guides: ['Как сделать'],
    instructions: ['what', 'how', 'check'],
    oneField: 0,
    available: true,
    aligned: true,
  });
  await click(guide + ' > summary');
  const navigation = await evaluate(`(() => {
    const step = document.querySelector(${JSON.stringify(resultStep)});
    const detail = step.querySelector(':scope > .g2vk-guide');
    const section = step.closest('[data-g2vk-section="ads5"]');
    const field = step.querySelector('[data-g2vk-final-result="failed"]');
    detail.querySelector('[data-g2v-section="how"]').open = true;
    const block = step.closest('[data-g2sb-id="company-vk"]');
    const values = g2VkRecord().values;
    const pixelId = values.pixelId;
    values.pixelId = '789';
    g2VkRefresh(block);
    const contextUpdated = detail.querySelector('[data-g2v-section="how"]').textContent.includes('Пиксель из GURU: 789');
    values.pixelId = pixelId;
    g2VkRefresh(block);
    const how = detail.querySelector('[data-g2v-section="how"]');
    const refreshKeptDraft = detail.open && how.open && step.querySelector('[data-g2vk-final-result="failed"]') === field;
    how.querySelector('[data-g2v-step="ads_pixel_v2"]').click();
    const back = document.querySelector('[data-g2vk-step="ads_pixel_v2"] [data-g2v-back]');
    const openedGuide = back?.closest('[data-g2vk-step]').querySelector('.g2vk-guide').open;
    detail.open = false;
    section.open = false;
    const hiddenWithSection = !field.checkVisibility();
    back.click();
    const returned = !detail.open && section.open && field.checkVisibility() && document.activeElement === field;
    field.blur();
    step.querySelector('[data-g2vk-final-result="failed"]').click();
    return { contextUpdated, refreshKeptDraft, openedGuide, hiddenWithSection, returned, result: g2VkAdsVerificationStatus() };
  })()`);
  assert.deepEqual(navigation, {
    contextUpdated: true, refreshKeptDraft: true, openedGuide: true, hiddenWithSection: true, returned: true, result: 'problem',
  });

  const commonNavigation = await evaluate(`(() => {
    const block = document.querySelector('[data-g2sb-id="company-leads"]');
    const form = block.querySelector('[data-g2v-owner]');
    const confirmation = form.querySelector('[data-g2u-inline-verification]');
    const link = form.querySelector('[data-g2v-step]');
    const target = block.querySelector('[data-g2sb-step-id="' + link.dataset.g2vStep + '"]');
    link.click();
    const guideOpened = target.querySelector('.g2u-guide').open;
    block.open = false;
    target.querySelector('[data-g2v-back]').click();
    const focused = block.open && confirmation.checkVisibility() && document.activeElement === confirmation;
    confirmation.blur();
    return { guideOpened, focused };
  })()`);
  assert.deepEqual(commonNavigation, { guideOpened: true, focused: true });

  const summaries = await evaluate(`(() => {
    const record = g2VkRecord();
    const previousVerification = record.verification;
    record.values.vkAccount = '741';
    for (const id of G2_VK_ADS_ALL_IDS) {
      record.steps[id] = { step_id: id, result: 'passed', fingerprint: g2VkFingerprint(state, id), checkedAt: new Date().toISOString() };
    }
    delete record.verification;
    renderGate();
    const block = document.querySelector('[data-g2sb-id="company-vk"]');
    const ads = block.querySelector('[data-g2vk-subservice="ads"]');
    const section = ads.querySelector('[data-g2vk-section="ads5"]');
    const summary = () => ({
      blockStatus: ads.querySelector('[data-g2vk-ads-status]').textContent,
      blockProgress: ads.querySelector('[data-g2vk-ads-progress]').textContent,
      reviewStatus: section.querySelector('[data-g2vk-section-status]').textContent,
      reviewProgress: section.querySelector('[data-g2vk-section-progress]').textContent,
    });
    const missing = summary();
    record.verification = previousVerification;
    g2VkRefresh(block);
    const stale = summary();
    section.querySelector('[data-g2vk-final-result="passed"]').click();
    return { missing, stale, confirmed: summary() };
  })()`);
  assert.deepEqual(summaries.missing, {
    blockStatus: 'В работе',
    blockProgress: '16 из 16 шагов · Подтвердите работу VK Рекламы в разделе 5.',
    reviewStatus: 'В работе',
    reviewProgress: 'Итог не подтверждён',
  });
  assert.equal(summaries.stale.blockStatus, 'В работе');
  assert.match(summaries.stale.blockProgress, /Повторите итоговое подтверждение/);
  assert.equal(summaries.stale.reviewStatus, 'В работе');
  assert.deepEqual(summaries.confirmed, {
    blockStatus: 'Готово',
    blockProgress: '16 из 16 шагов',
    reviewStatus: 'Готово',
    reviewProgress: '1 из 1 шага',
  });
  const actions = await evaluate(`(() => {
    const record = g2VkRecord();
    record.steps.ads_duplicate_v3.fingerprint = 'old-fingerprint';
    record.steps.ads_second_page_v3.result = 'failed';
    record.steps.ads_result_v3.result = 'pending';
    g2VkRefresh(document.querySelector('[data-g2sb-id="company-vk"]'));
    const step = document.querySelector(${JSON.stringify(resultStep)});
    const hint = step.querySelector('[data-g2vk-final-hint]');
    const pass = step.querySelector('[data-g2vk-final-result="passed"]');
    const field = step.querySelector('[data-g2vk-final-result="failed"]');
    const first = { text: hint.textContent, disabled: pass.disabled };
    hint.querySelector('[data-g2v-step]').click();
    const target = document.querySelector('[data-g2vk-step="ads_duplicate_v3"]');
    const back = target.querySelector('[data-g2v-back]');
    const linkOpened = Boolean(back) && target.querySelector('.g2vk-guide').open && target.checkVisibility();
    target.querySelector('.g2mu-actions [data-g2vk-review="passed"]').click();
    back.click();
    const draftPreserved = document.activeElement.matches('[data-g2vk-final-result]');
    field.blur();
    const second = { text: hint.textContent, disabled: pass.disabled };
    document.querySelector('[data-g2vk-step="ads_second_page_v3"] .g2mu-actions [data-g2vk-review="passed"]').click();
    const last = { text: hint.textContent, disabled: pass.disabled, link: Boolean(hint.querySelector('a')) };
    step.querySelector('.g2mu-actions [data-g2vk-review="passed"]').click();
    return { first, second, last, linkOpened, draftPreserved, enabled: !pass.disabled && hint.hidden };
  })()`);
  assert.match(actions.first.text, /Шаг 4[.]2.*Требует повторной проверки.*«Готово»/);
  assert.match(actions.second.text, /Шаг 4[.]3.*Проблема.*Устраните проблему/);
  assert.match(actions.last.text, /Шаг 5[.]1.*нажмите «Готово» в этом шаге/);
  assert.equal(actions.last.link, false);
  assert(actions.first.disabled && actions.second.disabled && actions.last.disabled);
  assert(actions.linkOpened && actions.draftPreserved && actions.enabled);
  assert.equal(await evaluate('g2VkAdsVerificationStatus()'), 'ready');

  const saved = JSON.parse(await evaluate('JSON.stringify(g2VkRecord())'));
  assert.equal(saved.steps.account.params.manual, 'preserve');
  assert.equal(JSON.stringify(saved.steps.sync_first), start.earlierFirst);
  assert.ok(saved.history.some(entry => JSON.stringify(entry) === start.earlierFinal));
  assert.ok(saved.history.some(entry => entry.source_url === 'legacy-check'));
  const timeOrigin = await evaluate('performance.timeOrigin');
  await evaluate('saveProjects(); true');
  await waitFor('!g2wPendingStepSave && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size && !guruUiPreferenceTimer && !guruUiPreferencePending && !guruUiPreferenceInFlight.size && !_saveTimer && !_guruTabDirty');
  await evaluate('void guruReloadAfterSave(); true');
  await waitFor('performance.timeOrigin !== ' + timeOrigin + ' && document.readyState === "complete" && typeof g2VkBlockHtml === "function" && !document.body.inert');
  await evaluate('Promise.resolve(window.guruLocalBundleReady).then(() => true)');
  const reopened = await evaluate(`(async () => {
    rememberAccessUnlocked();
    setAccessState(true);
    bootstrapAppOnce();
    await openProject('vk-catalog-manual-smoke');
    activeView = 'gate';
    activeGateId = 'gate-2';
    nowGuideMarkWorkspaceChanged();
    renderGate();
    return {
      statuses: G2_VK_CATALOG_STEPS.map(step => g2VkStepStatus(step.id)),
      pixels: G2_VK_PIXEL_IDS.map(id => g2VkStepStatus(id)),
      adsReview: g2VkStepStatus("ads_result_v3"),
      adsVerification: g2VkAdsVerificationStatus(),
      mode: document.querySelector('[data-g2w-field="vkCatalogUse"]')?.value,
      progress: document.querySelector('[data-g2vk-section="5"] [data-g2vk-section-progress]')?.textContent,
      record: JSON.stringify(g2VkRecord()),
      build: GURU_BUILD_INFO.version,
    };
  })()`);
  assert.deepEqual(reopened.statuses, completed.status);
  assert.equal(reopened.mode, 'yes');
  assert.deepEqual(reopened.pixels, Array(7).fill('ready'));
  assert.equal(reopened.adsReview, 'ready');
  assert.equal(reopened.adsVerification, 'ready');
  const reopenedRecord = JSON.parse(reopened.record);
  assert(!Object.hasOwn(reopenedRecord.verification,'source_url'));
  assert.ok(reopenedRecord.history.some(entry => entry.result === 'failed' && !Object.hasOwn(entry,'source_url')));
  assert.equal(reopened.progress, completed.progress);
  assert.deepEqual(JSON.parse(reopened.record), saved);
  console.log('PASS working browser ' + reopened.build);
  console.log('PASS VK 16/16 with unconfirmed or stale review, consistent ready status, earlier controls and durable reopen');
}

async function checkFullVk(page, evaluate) {
  const browserScript = async () => {
    localStorage.clear();
    rememberAccessUnlocked();
    setAccessState(true);
    scheduleCloudSync = () => {};
    scheduleProjectsCloudSync = () => {};
    const project = { id: 'vk-ads-v2-smoke', name: 'Коричное яблоко', website: 'https://k-apple.ru/',
      lifecycleStatus: 'active', createdAt: new Date().toISOString(), updatedAt: new Date().toISOString() };
    projects = [project];
    activeProjectId = project.id;
    state = createFreshWorkspace(project);
    state.project = { ...state.project, ...project };
    const gate = state.gates.find(item => item.id === 'gate-2');
    ensureGate2Structure(gate);
    const config = G2_SERVICE_BLOCK_CONFIGS.get('company-vk');
    g2ServiceBlockEnsureCard(config);
    const record = g2wRecord(g2wDef('vk'), '', true);
    record.values.vkAccount = '24709457';
    record.values.pixelId = '123456789';
    record.values.vkCommunityUrl = 'https://vk.ru/korichnoe_yabloko';
    const oldIds = ['account', 'existing', 'pixel', 'id', 'install', 'publish', 'visit'];
    for (const id of oldIds) record.steps[id] = { step_id: id, result: 'done', params: { saved: id } };
    const oldReviews = ['vkAdsCabinetReviewV1', 'vkAdsRightsReviewV1', 'vkAdsCabinetIdReviewV1', 'vkAdsRequisitesReviewV1'];
    for (const field of oldReviews) record[field] = { result: 'passed', fingerprint: 'old', checkedAt: '2026-10-01' };
    record.verification = { result: 'passed', fingerprint: 'old', source_url: 'VK Реклама', checked_at: '2026-10-01' };
    record.history = [{ result: 'failed', source_url: 'old-check', checked_at: '2026-09-01' }];
    const oldSteps = JSON.stringify(oldIds.map(id => record.steps[id]));
    const oldReviewValues = JSON.stringify(oldReviews.map(field => record[field]));
    const oldValues = JSON.stringify(record.values);
    const oldVerification = JSON.stringify(record.verification);
    els.launcher.hidden = true;
    els.appShell.hidden = false;
    activeView = 'gate';
    activeGateId = 'gate-2';
    renderGate();
    const block = document.querySelector('[data-g2sb-id="company-vk"]');
    const ads = block.querySelector('[aria-label="VK Реклама и пиксель"]');
    const ids = G2_VK_ADS_ALL_IDS;
    const initial = {
      sectionTitles: [...ads.querySelectorAll('[data-g2vk-section] h4')].map(node => node.textContent),
      sectionCount: ads.querySelectorAll('[data-g2vk-section]').length,
      stepTitles: [...ads.querySelectorAll('[data-g2vk-step] h5')].filter(node => node.closest('.g2mu-step-heading')).map(node => node.textContent),
      stepCount: ads.querySelectorAll('[data-g2vk-step]').length,
      guideHeadings: ids.map(id => [...ads.querySelectorAll('[data-g2vk-step="' + id + '"] .g2mu-guide-body > div > details > summary')].map(node => node.textContent)),
      criteria: ids.map(id => ads.querySelector('[data-g2vk-step="' + id + '"] .g2mu-guide-body').textContent.includes('Критерий выполнения:')),
      statuses: ids.map(id => g2VkStepStatus(id)),
      accountField: ads.querySelector('[data-g2w-field="vkAccount"]')?.value,
      pixelField: ads.querySelector('[data-g2w-field="pixelId"]')?.value,
      accountFieldCount: ads.querySelectorAll('[data-g2w-field="vkAccount"]').length,
      pixelFieldCount: ads.querySelectorAll('[data-g2w-field="pixelId"]').length,
      legacyRows: ads.querySelectorAll('.g2vk-legacy li').length,
      finalSource: ads.querySelector('[data-g2vk-final-source]')?.value,
      finalLabel: ads.querySelector('[data-g2vk-final-state]')?.textContent,
      finalPassDisabled: ads.querySelector('[data-g2vk-final-result="passed"]').disabled,
      wizardStatus: g2wStatus(g2wDef('vk')),
      pixelDoc: !!ads.querySelector('a[href="https://ads.vk.ru/help/articles/pixel"]'),
      tildaDoc: !!ads.querySelector('a[href="https://help-ru.tilda.cc/vk-pixel"]'),
      tildaField: ads.textContent.includes('MAIL.RU COUNTER ID (VK PIXEL)'),
      otherBlocks: ['company-webmaster', 'company-yandex-direct', 'company-telegram-ads', 'company-leads']
        .every(id => !!document.querySelector('[data-g2sb-id="' + id + '"]')),
      legacyUnchanged: JSON.stringify(oldIds.map(id => record.steps[id])) === oldSteps &&
        JSON.stringify(oldReviews.map(field => record[field])) === oldReviewValues &&
        JSON.stringify(record.values) === oldValues &&
        JSON.stringify(record.verification) === oldVerification
    };
    // Exercise the company flow on this synthetic workspace only.
    const community = block.querySelector('[data-g2vk-subservice="community"]');
    const productBase = G2_SERVICE_BLOCK_CONFIGS.get('product-vk');
    const layoutProduct = 'synthetic-vk-layout';
    const layoutRoot = g2StepBucket('service', 'product-vk', layoutProduct, state, true);
    layoutRoot['service:product-vk'] = { groups: [
      { title: 'Прежний пиксель', steps: ['inherit', 'event', 'install', 'manual-vk-step'] },
      { title: 'Прежняя проверка', steps: ['test', 'report'] }],
      edits: { event: { what: 'Ручная инструкция пользователя' } },
      added: { 'manual-vk-step': { step_id: 'manual-vk-step', what: 'Ручное действие' } },
      templateIds: productBase.steps.map(step => step.step_id) };
    const savedLayoutBefore = JSON.stringify(layoutRoot);
    const savedConfig = g2StepServiceConfig(productBase, layoutProduct);
    const savedGroups = g2UnifiedStepGroups(savedConfig);
    const savedLayoutKept = JSON.stringify(layoutRoot) === savedLayoutBefore &&
      savedGroups.length === 4 && savedGroups.flatMap(group => group.steps).filter(step => step.step_id === 'manual-vk-step').length === 1 &&
      savedGroups.flatMap(group => group.steps).find(step => step.step_id === 'event').what === 'Ручная инструкция пользователя';
    const sectionCounts = [community.querySelectorAll('[data-g2vk-section]').length,
      ads.querySelectorAll('[data-g2vk-section]').length,
      g2UnifiedStepGroups(G2_SERVICE_BLOCK_CONFIGS.get('product-vk')).length];
    const gateIds = state.gates.map(gate => [gate.id, gate.cards.map(card => [card.id, card.dependsOn])]);
    const catalogIds = G2_VK_CATALOG_STEPS.map(step => step.id);
    const communityClick = (id, result = 'passed') => {
      const button = community.querySelector('[data-g2vk-step="' + id + '"] .g2mu-actions [data-g2vk-review="' + result + '"]');
      if (!button || button.disabled) throw new Error('Community unavailable: ' + id + '/' + result);
      button.click();
    };
    const officialSources = [...community.querySelectorAll('[data-g2vk-step]')].every(step =>
      [...step.querySelectorAll('.g2mu-guide-body a[href]')].some(link => /help-ru\.tilda\.cc|object2-ac\.vk-apps\.com|ads\.vk\.ru\/help/.test(link.href)));
    const guideCount = [...community.querySelectorAll('[data-g2vk-step]')].map(step => step.querySelectorAll('.g2mu-guide-body .g2vk-instruction').length);
    const guide = community.querySelector('.g2vk-guide'); guide.open = true;
    const instruction = guide.querySelector('.g2vk-instruction'); instruction.open = true;
    const instructionOpen = guide.open && instruction.open;
    for (const id of ['s11', 's12', 's21', 's22', 's31', 's32']) communityClick(id);
    const fieldChange = (key, value) => {
      const field = community.querySelector('[data-g2w-field="' + key + '"]');
      field.value = value;
      field.dispatchEvent(new Event(field.tagName === 'SELECT' ? 'change' : 'input', { bubbles: true }));
      if (field.tagName !== 'SELECT') field.dispatchEvent(new Event('change', { bubbles: true }));
    };
    fieldChange('vkCatalogUse', 'yes');
    const finalInitiallyDisabled = community.querySelector('[data-g2vk-step="sync_ready"] [data-g2vk-review="passed"]').disabled;
    for (const id of catalogIds.slice(0, -1)) communityClick(id);
    const finalWithoutEvidence = g2VkCanPass('sync_ready');
    fieldChange('vkCatalogEvidence', '2026-11-17; https://tilda.test/catalog; https://vk.ru/market-test?w=product-1_2; SKU-A; цена 100→110; прежняя карточка обновилась, дубля нет');
    communityClick('sync_ready');
    const catalogReady = catalogIds.map(id => g2VkStepStatus(id));
    const gateIdsAfter = state.gates.map(gate => [gate.id, gate.cards.map(card => [card.id, card.dependsOn])]);
    fieldChange('vkCatalogEvidence', 'Изменённое доказательство');
    const evidenceChanged = [g2VkStepStatus('sync_source'), g2VkStepStatus('sync_ready')];
    fieldChange('vkCatalogUse', 'no');
    const noReason = catalogIds.map(id => g2VkStepStatus(id));
    fieldChange('vkCatalogReason', 'Только услуги без товарного каталога');
    const notNeeded = catalogIds.map(id => g2VkStepStatus(id));
    fieldChange('vkCatalogUse', 'yes');
    const afterModeChange = catalogIds.map(id => g2VkStepStatus(id));
    const oldCommunityUrl = record.values.vkCommunityUrl;
    record.values.vkCommunityUrl = 'https://vk.ru/other-synthetic';
    const staleCommunity = g2VkStepStatus('sync_source');
    record.values.vkCommunityUrl = oldCommunityUrl;
    // Restore exact test source parameters; preserved reviews become current again.
    fieldChange('vkCatalogReason', '');
    fieldChange('vkCatalogEvidence', '2026-11-17; https://tilda.test/catalog; https://vk.ru/market-test?w=product-1_2; SKU-A; цена 100→110; прежняя карточка обновилась, дубля нет');
    const catalogResult = { savedLayoutKept, sectionCounts, officialSources, guideCount, instructionOpen, finalInitiallyDisabled, finalWithoutEvidence,
      catalogReady, evidenceChanged, noReason, notNeeded, afterModeChange, staleCommunity,
      idsKept: JSON.stringify(gateIds) === JSON.stringify(gateIdsAfter),
      pixelSeven: G2_VK_PIXEL_IDS.length,
      uniqueSteps: new Set(G2_VK_STEPS.map(step => step.id)).size === G2_VK_STEPS.length,
      productPixelFieldAbsent: !g2UnifiedBlockHtml(G2_SERVICE_BLOCK_CONFIGS.get('product-vk'), 'synthetic-product').includes('data-g2w-field="pixelId"') };
    const click = (id, result) => {
      const button = ads.querySelector('[data-g2vk-step="' + id + '"] .g2mu-actions [data-g2vk-review="' + result + '"]');
      if (!button || button.disabled) throw new Error('Review unavailable: ' + id + '/' + result);
      button.click();
    };
    click(ids[0], 'pending');
    const pending = g2VkStepStatus(ids[0]);
    click(ids[0], 'failed');
    const failed = g2VkStepStatus(ids[0]);
    click(ids[0], 'passed');
    for (const id of ids.slice(1)) click(id, 'passed');
    const afterSteps = {
      statuses: ids.map(id => g2VkStepStatus(id)),
      adsStatus: g2VkAdsStatus(),
      wizardStatus: g2wStatus(g2wDef('vk')),
      progress: block.querySelector('[data-g2sb-progress]').textContent,
      sectionProgress: [...ads.querySelectorAll('[data-g2vk-section-progress]')].map(node => node.textContent),
      finalPassEnabled: !ads.querySelector('[data-g2vk-final-result="passed"]').disabled,
      oldStepsUnchanged: JSON.stringify(oldIds.map(id => record.steps[id])) === oldSteps,
      oldReviewsUnchanged: JSON.stringify(oldReviews.map(field => record[field])) === oldReviewValues,
      valuesUnchanged: record.values.vkAccount === "24709457" && record.values.pixelId === "123456789",
      reviewKeys: Object.keys(record.steps[ids[0]]).sort()
    };
    ads.querySelector('[data-g2vk-final-result="passed"]').click();
    const afterFinal = {
      status: g2VkAdsStatus(),
      wizardStatus: g2wStatus(g2wDef('vk')),
      verificationStatus: g2VkAdsVerificationStatus(),
      verificationFingerprint: record.verification.fingerprint,
      oldVerificationInHistory: record.history.some(item => JSON.stringify(item) === oldVerification),
      oldHistoryPresent: record.history.some(item => item.source_url === 'old-check')
    };
    const accountInput = ads.querySelector('[data-g2w-field="vkAccount"]');
    accountInput.value = '24709458';
    accountInput.dispatchEvent(new Event('input', { bubbles: true }));
    accountInput.dispatchEvent(new Event('change', { bubbles: true }));
    const afterAccountChange = { statuses: G2_VK_ADS_V2_IDS.map(id => g2VkStepStatus(id)),
      verificationStatus: g2VkAdsVerificationStatus(), wizardStatus: g2wStatus(g2wDef('vk')) };
    accountInput.value = '24709457';
    accountInput.dispatchEvent(new Event('input', { bubbles: true }));
    accountInput.dispatchEvent(new Event('change', { bubbles: true }));
    const afterAccountRestore = G2_VK_ADS_V2_IDS.map(id => g2VkStepStatus(id));
    const pixelInput = ads.querySelector('[data-g2w-field="pixelId"]');
    pixelInput.value = '123456788';
    pixelInput.dispatchEvent(new Event('input', { bubbles: true }));
    pixelInput.dispatchEvent(new Event('change', { bubbles: true }));
    const afterPixelChange = G2_VK_ADS_V2_IDS.map(id => g2VkStepStatus(id));
    pixelInput.value = '123456789';
    pixelInput.dispatchEvent(new Event('input', { bubbles: true }));
    pixelInput.dispatchEvent(new Event('change', { bubbles: true }));
    const afterPixelRestore = G2_VK_ADS_V2_IDS.map(id => g2VkStepStatus(id));
    record.values.used = 'no';
    const pixelNotNeeded = G2_VK_ADS_V2_IDS.slice(4).map(id => g2VkStepStatus(id));
    const channelNotNeeded = g2wStatus(g2wDef('vk'));
    record.values.used = '';
    const originalProducts = guruV194Products;
    guruV194Products = () => [{ id: 'test-product', name: 'Товар' }];
    const landing = g2wRecord(g2wDef('landing'), 'test-product', true);
    landing.values.route = 'messenger';
    const routePixelNotNeeded = G2_VK_ADS_V2_IDS.slice(4).map(id => g2VkStepStatus(id));
    landing.values.route = 'website';
    const routePixelRequired = G2_VK_ADS_V2_IDS.slice(4).map(id => g2VkStepStatus(id));
    guruV194Products = originalProducts;
    const section = ads.querySelector('[data-g2vk-section="ads2"]');
    section.open = true;
    await new Promise(resolve => setTimeout(resolve, 0));
    const savedSectionOpen = localStorage.getItem(G2_VK_ADS_BASE_SECTION_STORAGE_PREFIX + project.id);
    state = structuredClone(state);
    renderGate();
    const reopened = document.querySelector('[data-g2sb-id="company-vk"]');
    const afterProjectReload = {
      sectionOpen: reopened.querySelector('[data-g2vk-section="ads2"]').open,
      statuses: ids.map(id => g2VkStepStatus(id)),
      verificationStatus: g2VkAdsVerificationStatus(),
      wizardStatus: g2wStatus(g2wDef('vk')),
      oldStepsUnchanged: JSON.stringify(oldIds.map(id => g2VkRecord().steps[id])) === oldSteps,
      oldReviewsUnchanged: JSON.stringify(oldReviews.map(field => g2VkRecord()[field])) === oldReviewValues,
      oldHistoryPresent: g2VkRecord().history.some(item => item.source_url === 'old-check'),
      finalSource: reopened.querySelector('[data-g2vk-final-source]')?.value
    };
    const savedState = state;
    const other = { id: 'vk-other-smoke', name: 'Другой проект', website: 'https://example.org/', lifecycleStatus: 'active' };
    projects.push(other);
    activeProjectId = other.id;
    state = createFreshWorkspace(other);
    state.project = { ...state.project, ...other };
    renderGate();
    const otherResult = {
      statuses: ids.map(id => g2VkStepStatus(id)),
      accountValue: document.querySelector('[data-g2sb-id="company-vk"] [data-g2w-field="vkAccount"]')?.value,
      pixelValue: document.querySelector('[data-g2sb-id="company-vk"] [data-g2w-field="pixelId"]')?.value,
      sectionOpen: document.querySelector('[data-g2sb-id="company-vk"] [data-g2vk-section="ads2"]')?.open,
      source: document.querySelector('[data-g2sb-id="company-vk"] [data-g2vk-final-source]')?.value
    };
    activeProjectId = project.id;
    state = savedState;
    renderGate();
    saveProjects();
    await saveState();
    return { initial, pending, failed, afterSteps, afterFinal, afterAccountChange, afterAccountRestore,
      afterPixelChange, afterPixelRestore, pixelNotNeeded, channelNotNeeded, routePixelNotNeeded, routePixelRequired,
      savedSectionOpen, afterProjectReload, otherResult, catalogResult };
  };
  const result = await evaluate('(' + browserScript.toString() + ')()');
  assert.deepEqual(result.initial.sectionTitles, [
    '1. Подключение рекламного кабинета', '2. Базовые настройки', '3. Пиксель сайта', '4. Проверка установки', '5. Итоговая сверка'
  ]);
  assert.equal(result.initial.sectionCount, 5);
  assert.equal(result.initial.stepCount, 16);
  for (const headings of result.initial.guideHeadings) assert.deepEqual(headings, [
    'Что сделать (инструкция)', 'Где нажать / Как проверить (инструкция)', 'Сверка (инструкция)'
  ]);
  assert.deepEqual(result.catalogResult.sectionCounts, [5, 5, 4]);
  assert.equal(result.catalogResult.savedLayoutKept, true);
  assert.equal(result.catalogResult.officialSources, true);
  assert.ok(result.catalogResult.guideCount.every(count => count === 3));
  assert.equal(result.catalogResult.instructionOpen, true);
  assert.equal(result.catalogResult.finalInitiallyDisabled, false);
  assert.equal(result.catalogResult.finalWithoutEvidence, true);
  assert.deepEqual(result.catalogResult.catalogReady, Array(4).fill('ready'));
  assert.deepEqual(result.catalogResult.evidenceChanged, ['ready', 'recheck']);
  assert.deepEqual(result.catalogResult.noReason, Array(4).fill('needs_check'));
  assert.deepEqual(result.catalogResult.notNeeded, Array(4).fill('not_needed'));
  assert.ok(result.catalogResult.afterModeChange.every(status => status === 'recheck'));
  assert.equal(result.catalogResult.staleCommunity, 'recheck');
  assert.equal(result.catalogResult.idsKept, true);
  assert.equal(result.catalogResult.pixelSeven, 7);
  assert.equal(result.catalogResult.uniqueSteps, true);
  assert.equal(result.catalogResult.productPixelFieldAbsent, true);
  assert.ok(result.initial.criteria.every(Boolean));
  assert.deepEqual(result.initial.statuses, [
    'needs_check', 'needs_check', 'needs_check', 'not_started', 'needs_check', 'needs_check', ...Array(10).fill('not_started')
  ]);
  assert.equal(result.initial.accountField, '24709457');
  assert.equal(result.initial.pixelField, '123456789');
  assert.equal(result.initial.accountFieldCount, 1);
  assert.equal(result.initial.pixelFieldCount, 1);
  assert.equal(result.initial.legacyRows, 11);
  assert.equal(result.initial.finalSource, undefined);
  assert.ok(result.initial.finalLabel.includes('требуют повторной проверки'));
  assert.equal(result.initial.finalPassDisabled, true);
  assert.equal(result.initial.wizardStatus, 'in_progress');
  assert.equal(result.initial.pixelDoc, true);
  assert.equal(result.initial.tildaDoc, true);
  assert.equal(result.initial.tildaField, true);
  assert.equal(result.initial.otherBlocks, true);
  assert.equal(result.initial.legacyUnchanged, true);
  assert.equal(result.pending, 'needs_check');
  assert.equal(result.failed, 'problem');
  assert.deepEqual(result.afterSteps.statuses, Array(16).fill('ready'));
  assert.equal(result.afterSteps.adsStatus, 'in_progress');
  assert.equal(result.afterSteps.wizardStatus, 'in_progress');
  assert.equal(result.afterSteps.progress, '26 из 26 шагов');
  assert.deepEqual(result.afterSteps.sectionProgress, ['3 из 3 шагов', '2 из 2 шагов', '7 из 7 шагов', '3 из 3 шагов', 'Итог не подтверждён']);
  assert.equal(result.afterSteps.finalPassEnabled, true);
  assert.equal(result.afterSteps.oldStepsUnchanged, true);
  assert.equal(result.afterSteps.oldReviewsUnchanged, true);
  assert.equal(result.afterSteps.valuesUnchanged, true);
  assert.deepEqual(result.afterSteps.reviewKeys, ['checkedAt', 'fingerprint', 'result', 'step_id']);
  assert.equal(result.afterFinal.status, 'ready');
  assert.equal(result.afterFinal.wizardStatus, 'ready');
  assert.equal(result.afterFinal.verificationStatus, 'ready');
  assert.ok(result.afterFinal.verificationFingerprint.includes('vk-ads-v2'));
  assert.equal(result.afterFinal.oldVerificationInHistory, true);
  assert.equal(result.afterFinal.oldHistoryPresent, true);
  assert.ok(result.afterAccountChange.statuses.every(status => status === 'recheck'));
  assert.equal(result.afterAccountChange.verificationStatus, 'needs_check');
  assert.equal(result.afterAccountChange.wizardStatus, 'in_progress');
  assert.deepEqual(result.afterAccountRestore, Array(6).fill('ready'));
  assert.deepEqual(result.afterPixelChange, ['ready', 'ready', 'ready', 'ready', 'recheck', 'recheck']);
  assert.deepEqual(result.afterPixelRestore, Array(6).fill('ready'));
  assert.deepEqual(result.pixelNotNeeded, ['not_needed', 'not_needed']);
  assert.equal(result.channelNotNeeded, 'not_needed');
  assert.deepEqual(result.routePixelNotNeeded, ['not_needed', 'not_needed']);
  assert.deepEqual(result.routePixelRequired, ['recheck', 'recheck']);
  assert.equal(result.savedSectionOpen, '1');
  assert.equal(result.afterProjectReload.sectionOpen, true);
  assert.deepEqual(result.afterProjectReload.statuses, Array(16).fill('ready'));
  assert.equal(result.afterProjectReload.verificationStatus, 'ready');
  assert.equal(result.afterProjectReload.wizardStatus, 'ready');
  assert.equal(result.afterProjectReload.oldStepsUnchanged, true);
  assert.equal(result.afterProjectReload.oldReviewsUnchanged, true);
  assert.equal(result.afterProjectReload.oldHistoryPresent, true);
  assert.equal(result.afterProjectReload.finalSource, undefined);
  assert.deepEqual(result.otherResult.statuses, Array(16).fill('not_started'));
  assert.equal(result.otherResult.accountValue, '');
  assert.equal(result.otherResult.pixelValue, '');
  assert.equal(result.otherResult.sectionOpen, false);
  assert.equal(result.otherResult.source, undefined);
  const oldTimeOrigin = await evaluate('performance.timeOrigin');
  await page.call('Page.reload');
  for (let i = 0; i < 200; i++) {
    try {
      if (await evaluate('performance.timeOrigin !== ' + oldTimeOrigin + ' && document.readyState === "complete" && typeof openProject === "function"')) break;
    } catch (_) {}
    await new Promise(resolve => setTimeout(resolve, 100));
  }
  const reloadCheck = async () => {
    await openProject('vk-ads-v2-smoke');
    activeView = 'gate';
    activeGateId = 'gate-2';
    renderGate();
    return { projectId: activeProjectId, statuses: G2_VK_ADS_ALL_IDS.map(id => g2VkStepStatus(id)),
      catalog: G2_VK_CATALOG_STEPS.map(step => g2VkStepStatus(step.id)),
      adsStatus: g2VkAdsStatus(),
      source: document.querySelector('[data-g2sb-id="company-vk"] [data-g2vk-final-source]')?.value,
      account: g2VkCompanyValue('vkAccount'), pixel: g2VkCompanyValue('pixelId'),
      oldStep: g2VkRecord()?.steps?.visit?.result,
      oldHistory: g2VkRecord()?.history?.some(item => item.source_url === 'old-check') };
  };
  const hardReload = await evaluate('(' + reloadCheck.toString() + ')()');
  assert.equal(hardReload.projectId, 'vk-ads-v2-smoke');
  assert.deepEqual(hardReload.statuses, Array(16).fill('ready'));
  assert.equal(hardReload.adsStatus, 'ready');
  assert.deepEqual(hardReload.catalog, Array(4).fill('ready'));
  assert.equal(hardReload.source, undefined);
  assert.equal(hardReload.account, '24709457');
  assert.equal(hardReload.pixel, '123456789');
  assert.equal(hardReload.oldStep, 'done');
  assert.equal(hardReload.oldHistory, true);
  await page.call('Emulation.setDeviceMetricsOverride', { width: 1600, height: 1000, deviceScaleFactor: 1, mobile: false });
  await evaluate("var vkBlock=document.querySelector('[data-g2sb-id=\"company-vk\"]'); vkBlock.open=true; var vkAds=vkBlock.querySelector('[aria-label=\"VK Реклама и пиксель\"]'); vkAds.querySelectorAll('[data-g2vk-section]').forEach(section=>section.open=false); vkAds.scrollIntoView({ block: 'start' }); true");
  await new Promise(resolve => setTimeout(resolve, 100));
  const screenshot = await page.call('Page.captureScreenshot', { format: 'png' });
  await fs.mkdir('artifacts/gate2-vk-ads-v2', { recursive: true });
  await fs.writeFile('artifacts/gate2-vk-ads-v2/structure.png', Buffer.from(screenshot.data, 'base64'));
  await page.call('Emulation.setDeviceMetricsOverride', { width: 1600, height: 1900, deviceScaleFactor: 1, mobile: false });
  await evaluate("var vkAds=document.querySelector('[aria-label=\"VK Реклама и пиксель\"]'); vkAds.querySelectorAll('[data-g2vk-section]').forEach(section=>section.open=true); vkAds.scrollIntoView({ block: 'start' }); true");
  await new Promise(resolve => setTimeout(resolve, 100));
  const expanded = await page.call('Page.captureScreenshot', { format: 'png' });
  await fs.writeFile('artifacts/gate2-vk-ads-v2/steps.png', Buffer.from(expanded.data, 'base64'));
  console.log('PASS VK 5/5/4 sections; ads16/pixel7; catalog4/status/evidence/source/reopen/legacy/Gate IDs/neighbor isolation');
}

import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdirSync, writeFileSync } from 'node:fs';

// Run only against an isolated local server with Supabase credentials unset.
// Each run owns a fresh browser context and a synthetic seed-based project.
const appUrl = process.env.GURU_TYPE_APP_URL || 'http://127.0.0.1:39721/';
const debugPort = process.env.GURU_TYPE_DEBUG_PORT || '39722';
const before = process.env.GURU_TYPE_REPRO === '1';
const folder = 'artifacts/product-type-browser';
mkdirSync(folder, { recursive: true });
class Cdp {
  constructor(url) {
    this.socket = new WebSocket(url); this.id = 0; this.pending = new Map(); this.events = [];
    this.ready = new Promise((resolve, reject) => {
      this.socket.addEventListener('open', resolve, { once: true });
      this.socket.addEventListener('error', reject, { once: true });
    });
    this.socket.addEventListener('message', event => {
      const data = JSON.parse(event.data);
      if (!data.id) { this.events.push(data); this.onEvent?.(data); return; }
      const task = this.pending.get(data.id);
      if (!task) return;
      this.pending.delete(data.id); clearTimeout(task.timer);
      data.error ? task.reject(new Error(data.error.message)) : task.resolve(data.result);
    });
  }
  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      const id = ++this.id;
      const timer = setTimeout(() => reject(new Error(`CDP timeout: ${method}`)), 25000);
      this.pending.set(id, { resolve, reject, timer });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }
  close() { this.socket.close(); }
}
const version = await (await fetch(`http://127.0.0.1:${debugPort}/json/version`)).json();
const browser = new Cdp(version.webSocketDebuggerUrl);
const { browserContextId } = await browser.call('Target.createBrowserContext');
const { targetId } = await browser.call('Target.createTarget', { url: 'about:blank', browserContextId });
const tabs = await (await fetch(`http://127.0.0.1:${debugPort}/json`)).json();
const page = new Cdp(tabs.find(tab => tab.id === targetId).webSocketDebuggerUrl);
const evaluate = async expression => {
  const result = await page.call('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
  if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description || result.exceptionDetails.text);
  return result.result.value;
};
const errors = () => page.events.filter(event => event.method === 'Runtime.exceptionThrown')
  .map(event => event.params.exceptionDetails.exception?.description || event.params.exceptionDetails.text);
try {
  await page.call('Runtime.enable'); await page.call('Page.enable');
  await page.call('Emulation.setDeviceMetricsOverride', { width: 1880, height: 1200, deviceScaleFactor: 1, mobile: false });
  page.onEvent = event => {
    if (event.method !== 'Fetch.requestPaused') return;
    const { requestId, request } = event.params;
    const local = new URL(request.url).origin === new URL(appUrl).origin;
    page.call(local ? 'Fetch.continueRequest' : 'Fetch.failRequest',
      local ? { requestId } : { requestId, errorReason: 'BlockedByClient' }).catch(() => {});
  };
  await page.call('Fetch.enable', { patterns: [{ urlPattern: '*' }] });
  await page.call('Page.navigate', { url: appUrl });
  const started = Date.now();
  while (!(await evaluate('document.readyState === "complete" && typeof nowGuideBuildPath === "function"'))) {
    assert(Date.now() - started < 25000, 'app load timeout');
    await new Promise(resolve => setTimeout(resolve, 100));
  }
  await evaluate(`(() => {
    rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
    const id = 'isolated-product-type-browser';
    const meta = { id, name: 'Проверка типов · тестовый проект', lifecycleStatus: 'active' };
    activeProjectId = id; projects = [meta]; state = createFreshWorkspace(meta);
    const category = guruV189CreateCategory('Тестовая одежда', state);
    const product = { id: 'type-product-a', name: 'Тестовая куртка', continuum: '',
      createdAt: '2026-11-12T00:00:00.000Z', manualOriginV2: true,
      source: { kind: 'gate1', cardId: 'card-23', rowId: 'type-service-a', rowIndex: 0 } };
    state.project.catalogItemsV189 = [product];
    state.project.catalogContinuumMigratedV247 = '2026-11-12';
    megaPlatformSetProductCategoryIds(product.id, [category.id], state);
    const gate = state.gates.find(gate => gate.id === 'gate-1');
    for (const id of ['card-23','card-24']) gate.cards.find(card => card.id === id).pageRows = [{
      id: id === 'card-23' ? 'type-service-a' : 'type-goods-a', catalogItemIdV189: product.id,
      categoryId: category.id, direction: category.name, h1: 'Сохранённый заголовок',
      contextFields: { preserved: 'Не менять', productPrice: '5000' }
    }];
    state = migrateWorkspace(state, id);
    guruV194Ui(state).selectedCategoryId = category.id;
    guruV194Ui(state).selectedProductId = product.id;
    updateProjectChrome(); els.launcher.hidden = true; els.appShell.hidden = false;
    state._gate0Open ||= {}; state._gate0Open['card-7'] = true;
    // Warm up the existing page normalizers before comparing saved content.
    activeView = 'gate'; activeGateId = 'gate-1'; renderGate();
    activeGateId = 'gate-0'; renderGate();
    window.__typeRows = () => JSON.stringify(state.gates.find(gate => gate.id === 'gate-1').cards
      .filter(card => ['card-23','card-24'].includes(card.id)).map(card => card.pageRows),
      (key,value) => key === 'catalogContinuumV189' ? undefined : value);
    window.__typeSavedRows = window.__typeRows();
    return true;
  })()`);
  page.events.length = 0;
  const selected = await evaluate(`(() => {
    const control = document.querySelector('[data-mega-platform-continuum="type-product-a"]');
    if (!control) throw new Error('Actual Platform type selector is missing');
    control.value = 'pure_product'; control.dispatchEvent(new Event('change', { bubbles: true }));
    return { displayed: control.value, stored: guruV194Product('type-product-a').continuum };
  })()`);
  await evaluate(`document.querySelector('[data-mega-platform-continuum="type-product-a"]').scrollIntoView({block:'center',behavior:'instant'}); true`);
  const selectionShot = await page.call('Page.captureScreenshot', { format: 'png', captureBeyondViewport: false });
  writeFileSync(`${folder}/${before ? 'before' : 'after'}-selection.png`, Buffer.from(selectionShot.data, 'base64'));
  const render = async () => evaluate(`(() => {
    activeView = 'gate'; activeGateId = 'gate-1'; renderGate();
    return {
      selected: guruV194SelectedProduct(state)?.continuum,
      sections: getGate1Sections(state.gates.find(gate => gate.id === 'gate-1')).filter(section =>
        section.allInnerCards.some(card => ['card-23','card-24'].includes(card.id))).map(section => ({
        key: section.key, cards: section.allInnerCards.map(card => card.id)
      })),
      serviceInDom: !!els.contentArea.querySelector('[data-card="card-23"]'),
      productInDom: !!els.contentArea.querySelector('[data-card="card-24"]'),
      guideService: nowGuideGate1Items(state.gates.find(gate => gate.id === 'gate-1')).some(item => item.id === 'card-23'),
      guideRenderedService: nowGuideDisplayedPath.some(item => item.gateId === 'gate-1' && item.id === 'card-23'),
      preserved: window.__typeSavedRows === window.__typeRows()
    };
  })()`);
  const initial = await render();
  console.log(JSON.stringify({ phase: before ? 'before' : 'after', selected, errors: errors(), initial }, null, 2));
  await evaluate(`document.querySelector('[data-card="${before ? 'card-23' : 'card-24'}"]').scrollIntoView({block:'center',behavior:'instant'}); true`);
  const shot = await page.call('Page.captureScreenshot', { format: 'png', captureBeyondViewport: false });
  writeFileSync(`${folder}/${before ? 'before' : 'after'}.png`, Buffer.from(shot.data, 'base64'));
  if (before) {
    assert.equal(selected.displayed, 'pure_product');
    assert.notEqual(selected.stored, 'pure_product');
    assert(errors().some(error => error.includes('guruV192SetProductContinuum')));
    assert(initial.serviceInDom && initial.productInDom && initial.guideService);
    console.log('REPRODUCED: native select says pure_product; ReferenceError prevents saving; both pages and service guide remain');
  } else {
    assert.equal(selected.stored, 'pure_product');
    assert(!initial.serviceInDom && initial.productInDom && !initial.guideService && !initial.guideRenderedService);
    assert.equal(errors().length, 0);
    assert(initial.preserved, 'changing type modified saved page content');
    const savedStart = Date.now();
    let stored;
    do {
      stored = await evaluate(`(async () => {
        const id = activeProjectId;
        await (guruWorkspaceIdbWrites.get(id) || Promise.resolve());
        const entry = await guruWorkspaceIdbReadV1(id);
        const json = entry?.serialized || localStorage.getItem(WORKSPACE_STORAGE_PREFIX + id);
        return json ? JSON.parse(json).project.catalogItemsV189?.find(product => product.id === 'type-product-a')?.continuum : null;
      })()`);
      if (stored === 'pure_product') break;
      assert(Date.now() - savedStart < 15000, 'automatic save did not persist the selected type');
      await new Promise(resolve => setTimeout(resolve, 100));
    } while (true);
    const baselineRows = await evaluate('window.__typeSavedRows');
    const hash = text => createHash('sha256').update(text).digest('hex');
    const matrix = [];
    for (const [continuum, kind] of [['product_with_service','product'],['hybrid','service'],
      ['service_with_product','service'],['pure_service','service'],['pure_product','product']]) {
      await evaluate(`(() => {
        activeGateId = 'gate-0'; renderGate();
        const control = document.querySelector('[data-mega-platform-continuum="type-product-a"]');
        control.value = ${JSON.stringify(continuum)};
        control.dispatchEvent(new Event('change', {bubbles:true}));
      })()`);
      const result = await render();
      assert.equal(result.selected, continuum);
      assert.equal(result.serviceInDom, kind === 'service');
      assert.equal(result.productInDom, kind === 'product');
      assert.equal(result.guideService, kind === 'service');
      assert(result.preserved);
      matrix.push({ continuum, serviceInDom: result.serviceInDom, productInDom: result.productInDom,
        serviceInGuide: result.guideService });
    }
    assert.equal(errors().length, 0);
    // The first native selection has already reached durable storage without
    // forcing saveState. Reopen that saved project in a freshly loaded app.
    const saveDeadline = Date.now() + 15000;
    while (!(await evaluate('_saveTimer === null && !_guruTabDirty'))) {
      assert(Date.now() < saveDeadline, 'final automatic save did not settle');
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    const oldTimeOrigin = await evaluate('performance.timeOrigin');
    await page.call('Page.reload');
    const reloadStart = Date.now();
    while (!(await evaluate(`performance.timeOrigin !== ${oldTimeOrigin} && document.readyState === "complete" && typeof openProject === "function"`))) {
      assert(Date.now() - reloadStart < 25000, 'reload timeout');
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    const reopened = await evaluate(`(async () => {
      if (!await openProject('isolated-product-type-browser')) throw new Error('Reopen failed');
      activeView = 'gate'; activeGateId = 'gate-1'; renderGate();
      const rows = JSON.stringify(state.gates.find(gate => gate.id === 'gate-1').cards
        .filter(card => ['card-23','card-24'].includes(card.id)).map(card => card.pageRows),
        (key,value) => key === 'catalogContinuumV189' ? undefined : value);
      return {continuum:guruV194SelectedProduct(state)?.continuum,rows,
        serviceInDom:!!els.contentArea.querySelector('[data-card="card-23"]'),
        serviceInGuide:nowGuideGate1Items(state.gates.find(gate=>gate.id==='gate-1')).some(item=>item.id==='card-23')};
    })()`);
    assert.equal(reopened.continuum, 'pure_product');
    assert(!reopened.serviceInDom && !reopened.serviceInGuide);
    assert.equal(reopened.rows, baselineRows, 'saved page content changed after reload');
    const evidence = { selected, matrix, automaticSave: stored, reload: { ...reopened, rows: undefined },
      pageContentBeforeSha256:hash(baselineRows),pageContentAfterReloadSha256:hash(reopened.rows), errors:errors() };
    writeFileSync(`${folder}/result.json`, JSON.stringify(evidence,null,2));
    console.log(JSON.stringify(evidence,null,2));
    console.log('PASS: real Platform selection, all five types, actual Gate 1 DOM and guide, automatic persistence, reload, unchanged page content');
  }
} finally {
  await browser.call('Target.disposeBrowserContext', { browserContextId }).catch(() => {});
  page.close(); browser.close();
}

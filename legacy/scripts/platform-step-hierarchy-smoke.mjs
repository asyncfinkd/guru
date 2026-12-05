import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

function nodeCheck() {
  const source = readFileSync(new URL('../gate2-service-block.js', import.meta.url), 'utf8');
  const escape = (value) => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('"', '&quot;');
  const context = vm.createContext({
    escapeAttr: escape,
    g2UnifiedGuideText: escape,
    g2ServiceBlockSafeText: String,
    g2ServiceBlockSafeHref: (value) => value || '',
    g2ServiceBlockFieldParts: () => ({ contextHtml: '<aside>Поля проверки</aside>', existingField: '' }),
    g2UnifiedStepState: () => 'pending',
    g2ServiceBlockStepValue: (_config, step, key) => step[key] || '',
    g2ServiceBlockValue: (value) => value,
  });
  vm.runInContext(source.slice(source.indexOf('const G2_STRUCTURED_STEP_BLOCKS'), source.indexOf('function g2UnifiedBlockHtml')), context);
  const render = (id, edited = false) => vm.runInContext(`
    g2UnifiedStepHtml({ id: ${JSON.stringify(id)}, g2StepLayout: ${edited ? '{edits:{sample:{what:"Ручное действие"}}}' : 'null'} },
      { step_id: 'sample', title: 'Краткое действие', what: 'Ручное действие', where: 'Путь в сервисе', how: 'Ожидаемый результат' },
      0, '', {}, false, 'sample')
  `, context);
  for (const id of ['company-yandex-business', 'company-yandex-direct', 'company-webmaster', 'company-ga4',
    'company-gsc', 'company-google-ads', 'company-telegram-ads', 'product-vk']) {
    const html = render(id);
    assert.match(html, /<h5>Краткое действие<\/h5><p>Ручное действие<\/p>/);
    assert.match(html, /aria-label="Шаг 1: Ручное действие"/);
    assert.doesNotMatch(html, /<small>Что сделать<\/small>/);
    assert.ok(html.indexOf('Как сделать') < html.indexOf('Поля проверки'));
    assert.match(html, /data-g2sb-step="sample"/);
    assert.match(html, /Путь в сервисе.*Ожидаемый результат/s);
  }
  assert.match(render('product-vk', true), /<h5>Ручное действие<\/h5><p>Ожидаемый результат<\/p>/);
  for (const id of ['company-meta-ads', 'company-domain', 'product-landing', 'company-leads']) {
    const html = render(id);
    assert.match(html, /<small>Что сделать<\/small><strong>Ручное действие<\/strong>/);
    assert.ok(html.indexOf('Поля проверки') < html.indexOf('Как сделать'));
  }
  console.log('PASS platform step scope, heading order, controls and saved custom copy');
}

class Cdp {
  constructor(url) {
    this.socket = new WebSocket(url);
    this.sequence = 0;
    this.pending = new Map();
    this.ready = new Promise((resolve, reject) => {
      this.socket.addEventListener('open', resolve, { once: true });
      this.socket.addEventListener('error', reject, { once: true });
    });
    this.socket.addEventListener('message', (event) => {
      const answer = JSON.parse(event.data);
      const job = this.pending.get(answer.id);
      if (!job) return;
      clearTimeout(job.timeout);
      this.pending.delete(answer.id);
      if (answer.error) job.reject(new Error(answer.error.message));
      else job.resolve(answer.result);
    });
  }
  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      const id = ++this.sequence;
      const timeout = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error('CDP timeout ' + method));
      }, 20000);
      this.pending.set(id, { resolve, reject, timeout });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }
}

async function browserCheck() {
  const endpoint = 'http://127.0.0.1:' + process.env.GURU_CHROME_DEBUG_PORT;
  const info = await (await fetch(endpoint + '/json/version')).json();
  const browser = new Cdp(info.webSocketDebuggerUrl);
  let context;
  let page;
  const evaluate = async (expression) => {
    const result = await page.call('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description || result.exceptionDetails.text);
    return result.result.value;
  };
  const wait = async (expression) => {
    for (let attempt = 0; attempt < 250; attempt++) {
      try {
        if (await evaluate(expression)) return;
      } catch (error) {
        if (!/context|navigat/i.test(error.message)) throw error;
      }
      await new Promise(resolve => setTimeout(resolve, 60));
    }
    throw new Error('Timed out: ' + expression);
  };
  const openPage = async () => {
    const { targetId } = await browser.call('Target.createTarget', { url: 'about:blank', browserContextId: context });
    const tabs = await (await fetch(endpoint + '/json')).json();
    page?.socket.close();
    page = new Cdp(tabs.find(tab => tab.id === targetId).webSocketDebuggerUrl);
    await page.call('Runtime.enable');
    await page.call('Page.enable');
    await page.call('Page.bringToFront');
    await page.call('Emulation.setDeviceMetricsOverride', { width: 1440, height: 1000, deviceScaleFactor: 1, mobile: false });
    await page.call('Page.addScriptToEvaluateOnNewDocument', { source: `
      const originalFetch = window.fetch.bind(window);
      window.fetch = (resource, options) => {
        const url = new URL(resource?.url || resource, location.href);
        if (url.pathname === '/api/yandex-callback' && url.origin === location.origin) {
          return Promise.resolve(new Response(JSON.stringify({ ok: false, status: 'not_configured' }),
            { status: 200, headers: { 'content-type': 'application/json' } }));
        }
        return originalFetch(resource, options);
      };
    ` });
    await page.call('Page.navigate', { url: process.env.GURU_APP_URL || 'http://localhost:3000/' });
    await wait('document.readyState === "complete" && typeof g2ypMount === "function" && !document.body.inert');
    await evaluate('Promise.resolve(window.guruLocalBundleReady).then(() => true)');
  };
  try {
    context = (await browser.call('Target.createBrowserContext')).browserContextId;
    await openPage();
    const prepare = () => {
      rememberAccessUnlocked();
      setAccessState(true);
      bootstrapAppOnce();
      const project = { id: 'platform-step-hierarchy-synthetic', name: 'Тест структуры шагов',
        website: 'https://hierarchy.test/', lifecycleStatus: 'active' };
      projects = [project];
      activeProjectId = project.id;
      state = createFreshWorkspace(project);
      state.project = { ...state.project, ...project };
      const product = { id: 'hierarchy-product', name: 'Синтетический товар', continuum: 'product' };
      guruV189CatalogItems(state).push(product);
      state.project.gate0ScopeUiV194 = { selectedProductId: product.id, selectedCategoryId: '__uncategorized__' };
      els.launcher.hidden = true;
      els.appShell.hidden = false;
      window.hierarchyOpen = (node) => {
        for (let parent = node; parent; parent = parent.parentElement) {
          if (parent.matches('details')) parent.open = true;
        }
      };
      activeView = 'gate';
      activeGateId = 'gate-2';
      nowGuideMarkWorkspaceChanged();
      renderGate();
      return true;
    };
    const verify = (selector, rowSelector) => {
      const block = document.querySelector(selector);
      if (!block) throw Error('Missing block ' + selector);
      const rows = [...block.querySelectorAll(rowSelector)];
      if (!rows.length) throw Error('Missing rows ' + selector);
      for (const row of rows) {
        const head = row.firstElementChild;
        const marker = head.querySelector('.g2mu-step-marker, .g2yp-number, .g2u-step-toggle, .g2u-step-circle');
        const title = head.querySelector('h5, h6');
        const description = title?.nextElementSibling;
        const guide = row.querySelector(':scope > details.g2mu-guide, :scope > details[data-g2wm-manual-help], :scope > .g2u-step-body > details.g2u-guide, :scope > .g2yp-step-content > details.g2yp-guide');
        const firstDetail = head.nextElementSibling;
        const markerBeforeHeading = marker && title && (marker.compareDocumentPosition(title) & Node.DOCUMENT_POSITION_FOLLOWING);
        if (!markerBeforeHeading || !title.textContent.trim() || description?.tagName !== 'P' || !description.textContent.trim() ||
            head.querySelector('small,.g2mu-kicker') || guide?.firstElementChild?.textContent !== 'Как сделать' ||
            !guide.lastElementChild?.textContent.trim() || guide !== (firstDetail.matches('details') ? firstDetail : firstDetail.firstElementChild)) {
          throw Error('Invalid hierarchy ' + selector + ' ' + (row.dataset.g2sbStepId || row.dataset.g2muStep || row.dataset.g2ypStep));
        }
      }
      return rows.length;
    };
    await evaluate('(' + prepare.toString() + ')()');
    await evaluate('window.hierarchyVerify = ' + verify.toString());
    const service = (id) => '[data-g2sb-id="' + id + '"]';
    const scope = [
      ['[data-g2y-company] [data-g2mu-block]', '[data-g2mu-step]'],
      ['[data-g2y-company] ' + service('company-webmaster'), '[data-g2wm-step]'],
      ['[data-g2y-company] ' + service('company-yandex-direct'), '[data-g2direct-step]'],
      ['[data-g2y-company] ' + service('company-yandex-business'), '[data-g2sb-step-id]'],
      ['[data-g2g-company] ' + service('company-ga4'), '[data-g2sb-step-id]'],
      ['[data-g2g-company] ' + service('company-gsc'), '[data-g2sb-step-id]'],
      ['[data-g2g-company] ' + service('company-google-ads'), '[data-g2sb-step-id]'],
      [service('company-telegram-ads'), '[data-g2sb-step-id]'],
      [service('company-vk'), '[data-g2vk-step]'],
      [service('product-vk'), '[data-g2sb-step-id]'],
      ['[data-g2yp-group]', '[data-g2yp-step]'],
    ];
    const counts = await evaluate(`${JSON.stringify(scope)}.map(([block, rows]) => hierarchyVerify(block, rows))`);
    assert.ok(counts.every(count => count > 0));
    assert.ok(await evaluate(`document.querySelector('${service('company-meta-ads')} .g2u-title small')?.textContent === 'Что сделать'`));
    const vkFinal = service('company-vk') + ' [data-g2vk-step="sync_ready"]';
    const vkState = await evaluate(`(() => {
      const row = document.querySelector(${JSON.stringify(vkFinal)});
      hierarchyOpen(row);
      row.querySelector(':scope > .g2vk-guide > summary').click();
      row.querySelector('[data-g2vk-review="passed"]').click();
      return { status: row.querySelector('[data-g2vk-status]').textContent, open: row.querySelector('.g2vk-guide').open };
    })()`);
    assert.deepEqual(vkState, { status: 'Готово', open: true });
    const manual = await evaluate(`(() => {
      const block = document.querySelector('${service('company-ga4')}');
      hierarchyOpen(block);
      const checkbox = block.querySelector('input.g2u-step-toggle');
      const before = checkbox.checked;
      checkbox.click();
      return [before, block.querySelector('input.g2u-step-toggle').checked];
    })()`);
    assert.deepEqual(manual, [false, true]);
    const checkAction = await evaluate(`(() => {
      const block = document.querySelector('${service('company-webmaster')}');
      const sitemap = block.querySelector('[data-g2wm-step="s22"]');
      return sitemap.querySelectorAll('button[data-g2wm-diagnose="s22"]').length === 1 &&
        Boolean(sitemap.querySelector('[data-g2wm-diagnostic-details]'));
    })()`);
    assert.equal(checkAction, true);
    const keepsChoice = await evaluate(`(async () => {
      const selector = '${service('company-webmaster')} [data-g2wm-step="s22"]';
      const step = G2WM_READINESS_STEPS.find(item => item.id === 's22');
      const guideSelector = 'details.g2wm-guide, details[data-g2wm-manual-help]';
      const existing = document.querySelector(selector).querySelector(guideSelector);
      if (!guruDisclosureKeyV512(existing).endsWith('/details.:0')) return false;
      for (const open of [true, false]) {
        const row = document.querySelector(selector);
        row.querySelector(guideSelector).open = open;
        g2wmReplaceDiagnosticRow(row, step);
        await new Promise(resolve => requestAnimationFrame(resolve));
        if (document.querySelector(selector).querySelector(guideSelector).open !== open) return false;
      }
      return true;
    })()`);
    assert.equal(keepsChoice, true);
    await page.call('Emulation.setDeviceMetricsOverride', { width: 390, height: 900, deviceScaleFactor: 1, mobile: true });
    const mobile = await evaluate(`(async () => {
      const block = document.querySelector('${service('company-ga4')}');
      hierarchyOpen(block);
      await new Promise(resolve => requestAnimationFrame(resolve));
      const head = block.querySelector('.g2u-step-head');
      const bullet = head.querySelector('.g2u-step-toggle').getBoundingClientRect();
      const title = head.querySelector('h5').getBoundingClientRect();
      return bullet.width > 0 && bullet.right < title.left && head.scrollWidth <= head.clientWidth + 1;
    })()`);
    assert.equal(mobile, true);
    await evaluate('saveProjects(); true');
    await wait('!g2wPendingStepSave && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size && !guruUiPreferenceTimer && !guruUiPreferencePending && !guruUiPreferenceInFlight.size && !_saveTimer && !_guruTabDirty');
    await openPage();
    const reopened = await evaluate(`(async () => {
      rememberAccessUnlocked();
      setAccessState(true);
      bootstrapAppOnce();
      await openProject('platform-step-hierarchy-synthetic');
      activeGateId = 'gate-2';
      activeView = 'gate';
      nowGuideMarkWorkspaceChanged();
      renderGate();
      return { build: GURU_BUILD_INFO.version, status: g2VkStepStatus('sync_ready'),
        analytics: document.querySelector('${service('company-ga4')} input.g2u-step-toggle').checked };
    })()`);
    assert.equal(reopened.status, 'ready');
    assert.equal(reopened.analytics, true);
    await evaluate('window.hierarchyVerify = ' + verify.toString());
    await evaluate(`document.querySelector('${service('company-webmaster')} [data-g2wm-open-monitoring]').click(); true`);
    await wait('activeGateId === "gate-5" && !!document.querySelector("[data-g2wm-monitoring]")');
    assert.equal(await evaluate('hierarchyVerify("[data-g2wm-monitoring]", "[data-g2wm-api-step]")'), 3);
    assert.equal(await evaluate('document.querySelectorAll("[data-g2wm-monitoring] [data-g2wm-diagnose]").length'), 3);
    console.log('PASS working browser ' + reopened.build);
    console.log('PASS four platforms, company and product, Gate 4 monitor, mobile hierarchy, manual actions and durable reopen');
  } finally {
    page?.socket.close();
    if (context) await browser.call('Target.disposeBrowserContext', { browserContextId: context });
    browser.socket.close();
  }
}

if (process.env.GURU_PLATFORM_HIERARCHY_BROWSER === '1') await browserCheck();
else nodeCheck();

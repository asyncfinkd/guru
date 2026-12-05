import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const require = createRequire(import.meta.url);
const api = require('../yandex-webmaster.cjs');
const adapter = require('../api/yandex-callback.js');
const endpoint = '/api/yandex-callback?integration=webmaster&phase=api';
const origin = 'http://localhost:3000';
const scope = { projectId: 'recrawl-synthetic', target: 'https://recrawl.example/' };
const clientId = 'a'.repeat(32);
const hostId = 'https:recrawl.example:443';
const taskId = '12345678-1234-1234-1234-123456789abc';
const addresses = ['', 'contacts', 'catalog', 'about', 'dostavka-i-oplata', 'blog'].map(path => scope.target + path);
const missing = addresses.slice(-2);

async function fixture() {
  const records = new Map();
  const vault = {
    get: async key => structuredClone(records.get(key)),
    set: async (key, value) => records.set(key, structuredClone(value)),
    remove: async key => records.delete(key),
  };
  const f = { posts: [], quotaReads: 0, quota: 2, complete: true, indexed: addresses.slice(0, 4) };
  const request = async (input, options) => {
    const url = new URL(input);
    if (url.origin === 'https://oauth.yandex.ru') {
      return Response.json({ access_token: 'synthetic_access', refresh_token: 'synthetic_refresh',
        expires_in: 3600, token_type: 'bearer', scope: 'webmaster:hostinfo webmaster:verify' });
    }
    assert.equal(url.origin, 'https://api.webmaster.yandex.net');
    assert.equal(options.headers.Authorization, 'OAuth synthetic_access');
    assert.equal(options.redirect, 'error');
    if (url.pathname === '/v4/user') return Response.json({ user_id: 42 });
    if (url.pathname === '/v4/user/42/hosts') {
      return Response.json({ hosts: [{ ascii_host_url: scope.target, host_id: hostId, verified: true }] });
    }
    assert(url.pathname.startsWith('/v4/user/42/hosts/' + encodeURIComponent(hostId) + '/'));
    if (url.pathname.endsWith('/verification')) return Response.json({ verification_state: 'VERIFIED' });
    if (url.pathname.endsWith('/in-search/samples')) {
      if (f.beforeIndex) await f.beforeIndex();
      return Response.json({ count: f.complete ? f.indexed.length : 99, samples: f.indexed.map(url => ({ url })) });
    }
    if (url.pathname.endsWith('/events/samples')) return Response.json({ count: 0, samples: [] });
    if (url.pathname.endsWith('/summary')) return Response.json({ searchable_pages_count: f.indexed.length });
    if (url.pathname.endsWith('/important-urls')) return Response.json({urls:[{
      url:addresses[0], search_status:{searchable:true}, indexing_status:{http_code:200},
    }]});
    if (url.pathname.endsWith('/all/history')) return Response.json({indicators:{}});
    if (url.pathname.endsWith('/recrawl/quota')) {
      assert.equal(options.method, undefined);
      f.quotaReads++;
      return f.quotaError ? Response.json({ error_code: 'ACCESS_FORBIDDEN' }, { status: 403 })
        : Response.json({ daily_quota: 20, quota_remainder: f.quota });
    }
    assert(url.pathname.endsWith('/recrawl/queue'));
    assert.equal(options.method, 'POST');
    assert.equal(options.headers['Content-Type'], 'application/json');
    const { url: page } = JSON.parse(options.body);
    f.posts.push(page);
    if (f.post) return f.post(page);
    return Response.json({ task_id: taskId, quota_remainder: --f.quota }, { status: 202 });
  };
  const service = api.createService({ vault, request, namespace: 'recrawl-only-in-memory' });
  await service.configure({ clientId, applicationType: 'user-authorization', redirectUri: api.REDIRECT });
  const { startUrl } = await service.prepare(scope);
  const { url, binding } = service.begin(new URL(startUrl).searchParams.get('ticket'));
  const state = new URL(url).searchParams.get('state');
  const { connectionId } = await service.callback(new URLSearchParams({ state, code: 'synthetic' }), binding);
  f.service = service;
  f.payload = { ...scope, connectionId, urls: missing };
  return f;
}

async function invoke(body, headers = {}) {
  const response = { status: 200, headers: {}, body: '' };
  await adapter({
    url: endpoint, method: 'POST',
    headers: { host: 'localhost:3000', origin, 'content-type': 'application/json', 'x-guru-webmaster': '1', ...headers },
    body,
  }, {
    set statusCode(code) { response.status = code; },
    setHeader(name, value) { response.headers[name] = value; },
    end(body) { response.body = body; },
  });
  return response;
}

const accepted = quota => Response.json({ task_id: taskId, quota_remainder: quota }, { status: 202 });
const refused = (status, error_code) => Response.json({ error_code }, { status });

async function nodeTests(f) {
  const send = (changes = {}, headers) => invoke({ action: 'recrawl', ...f.payload, ...changes }, headers);
  assert.equal((await send({}, { origin: 'https://other.example' })).status, 403);
  assert.equal((await send({}, { 'sec-fetch-site': 'cross-site' })).status, 403);
  for (const bad of ['http://recrawl.example/blog', 'https://other.example/blog', 'https://user@recrawl.example/blog',
    'blob:https://recrawl.example/blog', missing[0]+'#part', missing[0]+'#', '/blog', scope.target+'a'.repeat(2048)]) {
    assert.equal(JSON.parse((await send({ urls: [missing[0], bad] })).body).error, 'invalid_recrawl_urls');
  }
  assert.equal(JSON.parse((await send({ projectId: 'another' })).body).error, 'authorization_required');
  assert.equal(JSON.parse((await send({ connectionId: 'old' })).body).error, 'changed_connection');
  assert.equal(f.quotaReads, 0);
  assert.deepEqual(f.posts, []);

  f.quota = 1;
  const partial = JSON.parse((await send()).body);
  assert.equal(partial.quotaRemainder, 0);
  assert.deepEqual(partial.results, [
    { url: missing[0], status: 'queued', taskId },
    { url: missing[1], status: 'quota_exceeded' },
  ]);
  assert.deepEqual(f.posts.splice(0), missing.slice(0, 1));
  assert.equal(JSON.parse((await send()).body).results.every(r => r.status === 'quota_exceeded'), true);
  assert.deepEqual(f.posts, []);

  f.quota = 4;
  f.post = page => page === missing[0] ? refused(409, 'URL_ALREADY_ADDED') : accepted(3);
  const concurrent = await Promise.all([send(), send({ urls: [...missing].reverse() })]);
  assert.deepEqual(JSON.parse(concurrent[0].body).results.map(r => r.status), ['already_queued','queued']);
  assert.equal(concurrent[0].body, concurrent[1].body);
  assert.deepEqual(f.posts.splice(0), missing);
  f.post = () => { throw Error('synthetic network loss'); };
  assert.deepEqual(JSON.parse((await send()).body).results.map(r => r.status), ['unknown','not_sent']);
  assert.deepEqual(f.posts.splice(0), missing.slice(0, 1));
  f.post = () => refused(403, 'ACCESS_FORBIDDEN');
  assert.deepEqual(JSON.parse((await send()).body).results.map(r => r.status), ['permission_missing','not_sent']);
  assert.deepEqual(f.posts.splice(0), missing.slice(0, 1));
  f.quotaError = true;
  assert.equal(JSON.parse((await send()).body).error, 'permission_missing');
  assert.deepEqual(f.posts, []);
  f.quotaError = false;

  let release, started;
  const inFlight = new Promise(resolve => { started = resolve; });
  f.post = () => new Promise(resolve => { release = () => resolve(accepted(3)); started(); });
  const request = send();
  await inFlight;
  const disconnect = f.service.disconnect(scope);
  release();
  assert.deepEqual(JSON.parse((await request).body).results.map(r => r.status), ['queued','not_sent']);
  await disconnect;
  assert.deepEqual(f.posts, missing.slice(0, 1));
  console.log('PASS guarded callback, connection/site isolation, exact POST, quota, 409/concurrency, ambiguous failure and disconnect during batch');

  const front = readFileSync('gate2-webmaster-unified.js', 'utf8');
  const context = {
    g2wmOauthUi: () => ({ target:scope.target }),
    g2wmReviews: () => ({ s31:{ apiObservationV1:{ ...scope, connectionId:'current' } } }),
    g2wmDiagnosticInputs: () => ({ entries:[
      { url:missing[0], indexable:true }, { url:missing[1], indexable:true },
      { url:scope.target+'hidden', indexable:false },
      { url:'http://recrawl.example/other', indexable:true },
    ] }),
  };
  vm.createContext(context);
  vm.runInContext(front.slice(front.indexOf('function g2wmRecrawlModel('), front.indexOf('async function g2wmRecrawlRun(')), context);
  const selected = context.g2wmRecrawlModel([
    { url:missing[0], tech:'failed' }, { url:missing[1], tech:'passed' },
    { url:scope.target+'old', tech:'passed' }, { url:scope.target+'hidden', tech:'passed' },
    { url:'http://recrawl.example/other', tech:'passed' },
  ], {});
  assert.deepEqual([...selected.send], missing.slice(1));
  console.log('PASS only current indexable HTTPS URLs with no known technical failures');

  const launch = readFileSync('gate2-webmaster-indexing-launch-guide.js','utf8');
  let decided = true, counter = '42';
  const homepage = {group:'fixed',id:'home'};
  const launchContext = {
    g2wmLaunchPages: () => [homepage], g2wmLaunchPriorityPages: () => [homepage],
    g2wmSitemapData: () => ({rows:[{publicUrl:scope.target+'sitemap.xml'}]}),
    g2wCompanyValue: () => counter,
    g2wmLaunchPageChecked: (_page,_state,action) => action === 'decide' ? decided : action !== 'verify',
  };
  vm.createContext(launchContext);
  vm.runInContext(launch.slice(launch.indexOf('function g2wmLaunchCanComplete('),launch.indexOf('function g2wmLaunchHasProgress(')),launchContext);
  assert.equal(launchContext.g2wmLaunchCanComplete({}),true,'manual launch does not await verification after submission');
  decided = false;
  assert.equal(launchContext.g2wmLaunchCanComplete({}),false,'decision is required');
  decided = true;counter='';
  assert.equal(launchContext.g2wmLaunchCanComplete({}),false,'valid counter remains required');
}

class Cdp {
  constructor(url) {
    this.socket = new WebSocket(url);
    this.pending = new Map();
    this.events = new Map();
    this.id = 0;
    this.ready = new Promise((resolve, reject) => {
      this.socket.onopen = resolve;
      this.socket.onerror = reject;
    });
    this.socket.onmessage = ({ data }) => {
      const message = JSON.parse(data);
      if (message.method) this.events.get(message.method)?.(message.params);
      const pending = this.pending.get(message.id);
      if (!pending) return;
      this.pending.delete(message.id);
      clearTimeout(pending.timer);
      if (message.error) pending.reject(Error(message.error.message));
      else pending.resolve(message.result);
    };
  }
  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      const id = ++this.id;
      const timer = setTimeout(() => {
        this.pending.delete(id);
        reject(Error('CDP timeout ' + method));
      }, 12000);
      this.pending.set(id, { resolve, reject, timer });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }
  close() { this.socket.close(); }
}

async function browserTests(f) {
  const app = new URL(process.env.GURU_APP_URL || origin);
  const cdp = 'http://127.0.0.1:' + process.env.GURU_CHROME_DEBUG_PORT;
  const browser = new Cdp((await (await fetch(cdp + '/json/version')).json()).webSocketDebuggerUrl);
  let context, page;
  const errors = [], actions = [];
  const evaluate = async expression => {
    const r = await page.call('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
    return r.result.value;
  };
  const wait = async expression => {
    for (let i = 0; i < 180; i++) {
      if (await evaluate('Boolean(' + expression + ')')) return;
      await new Promise(resolve => setTimeout(resolve, 55));
    }
    throw Error('Ожидание ' + expression + ' ' + JSON.stringify(errors));
  };
  const click = async selector => {
    const point = await evaluate(`(async()=>{
      const node=document.querySelector(${JSON.stringify(selector)});
      if(!node)throw Error('Нет элемента '+${JSON.stringify(selector)});
      for(let parent=node.parentElement;parent;parent=parent.parentElement)if(parent.matches('details'))parent.open=true;
      node.scrollIntoView({block:'center',behavior:'instant'});
      await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
      const box=node.getBoundingClientRect(), x=box.x+box.width/2, y=box.y+box.height/2;
      if(!node.contains(document.elementFromPoint(x,y)))throw Error('Кнопка перекрыта');
      return {x,y};
    })()`);
    for (const type of ['mousePressed','mouseReleased']) {
      await page.call('Input.dispatchMouseEvent', { type, ...point, button:'left', clickCount:1 });
    }
  };
  const setup = '[data-g2sb-id="company-webmaster"]';
  const monitoring = '[data-g2wm-monitoring]';
  const step = monitoring + ' [data-g2wm-step="s31"]';
  const button = step + ' [data-g2wm-recrawl]';
  const check = step + ' [data-g2wm-diagnose]';
  try {
    context = (await browser.call('Target.createBrowserContext')).browserContextId;
    const target = (await browser.call('Target.createTarget', { url:'about:blank', browserContextId:context })).targetId;
    const tabs = await (await fetch(cdp + '/json')).json();
    page = new Cdp(tabs.find(tab => tab.id === target).webSocketDebuggerUrl);
    await page.call('Page.enable');
    await page.call('Page.bringToFront');
    await page.call('Emulation.setDeviceMetricsOverride', { width:1340, height:1000, deviceScaleFactor:1, mobile:false });
    page.events.set('Fetch.requestPaused', async ({ request, requestId }) => {
      try {
        const url = new URL(request.url);
        assert.equal(url.origin, app.origin);
        assert.equal(url.pathname + url.search, endpoint);
        const body = JSON.parse(request.postData);
        assert(['status', 'data', 'recrawl'].includes(body.action), body.action);
        actions.push(body);
        assert.equal(request.method, 'POST');
        const received = Object.fromEntries(Object.entries(request.headers).map(([key, value]) => [key.toLowerCase(), value]));
        assert.equal(received['x-guru-webmaster'], '1');
        assert.equal(received.origin, app.origin);
        const response = await invoke(body);
        await page.call('Fetch.fulfillRequest', { requestId, responseCode:response.status,
          responseHeaders:Object.entries(response.headers).map(([name, value]) => ({ name, value })),
          body:Buffer.from(response.body).toString('base64') });
      } catch (error) {
        errors.push(error.message);
        await page.call('Fetch.failRequest', { requestId, errorReason:'Failed' }).catch(() => {});
      }
    });
    await page.call('Fetch.enable', { patterns:[
      { urlPattern:'*/api/yandex-callback*' }, { urlPattern:'https://*' },
    ] });
    await page.call('Page.navigate', { url:app.href });
    await wait('document.readyState==="complete"&&typeof g2wmRecrawlRun==="function"&&!document.body.inert');
    await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
    await evaluate(`(()=>{
      rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();
      const meta={id:'${scope.projectId}',name:'Переобход · тест',lifecycleStatus:'active'};
      projects=[meta];activeProjectId=meta.id;state=createFreshWorkspace(meta);
      const keys=['home','contacts','catalog','about','delivery','blog'];
      for(const [i,url] of ${JSON.stringify(addresses)}.entries())megaPlatformSetUrl('fixed',keys[i],url,state);
      g2wRecord(g2wDef('domain'),'',true).values.platform='tilda';
      g2wmRecord(state,true).values.manual='Ручная запись';
      const reviews=g2wmReviews(state,true), checkedAt=new Date().toISOString();
      for(const id of ['s11','s12'])reviews[id]={result:'passed',method:'manual_observation',fingerprint:g2wmFingerprint(id)};
      const pages=${JSON.stringify(addresses)}.map(url=>({input:url,url,result:'passed',code:200,issues:[],hops:[{code:200}]}));
      for(const id of ['s21','s22','s34'])reviews[id]={result:'passed',method:'automatic',fingerprint:g2wmFingerprint(id)};
      reviews.s21.observation={policy:G2WM_PAGE_POLICY,projectId:meta.id,target:'${scope.target}',
        settings:g2wmDiagnosticSettings(),checkedAt,pageCheckedAt:checkedAt,pages,
        coverage:{checked:pages.length,total:pages.length,available:pages.length,complete:true},
        sitemap:{result:'passed',checkedAt,files:[],locations:pages.map(p=>({url:p.url})),missing:[]}};
      reviews.s32={evidence:'Сохранить',history:[{id:'old'}]};
      reviews.s31={recrawlV1:{projectId:meta.id,target:'${scope.target}',connectionId:'${f.payload.connectionId}',
        userId:42,hostId:'${hostId}',clientId:'${clientId}',checkedAt,results:[
          {url:'${missing[0]}',status:'unknown',observedAt:checkedAt},
          {url:'${missing[1]}',status:'not_sent',observedAt:checkedAt}
        ]}};
      els.launcher.hidden=true;els.appShell.hidden=false;activeView='gate';activeGateId='gate-2';
      nowGuideMarkWorkspaceChanged();renderGate();
    })()`);
    await wait('g2wmOauthUi().info?.status==="connected"');
    assert.equal(actions.filter(a => a.action === 'recrawl').length, 0);
    const readyInMenu = 'nowGuideDisplayedAllBlocks.some(item=>item.id==="company-webmaster"&&item.gateId==="gate-2"&&item.status==="ready")';
    await wait(readyInMenu);
    assert.equal(await evaluate(`document.querySelector('${setup} [data-g2sb-status]').textContent`), 'Готово');
    assert.equal(await evaluate(`document.querySelector('${setup} progress').max`), 5);
    assert.equal(await evaluate(`!!document.querySelector('${setup} [data-g2wm-step="s31"]')`), false);
    assert.equal(await evaluate(`(()=>{
      const page=g2wmReviews().s21.observation.pages[0];
      page.result='failed';
      try{return g2wmStatus();}finally{page.result='passed';}
    })()`), 'problem', 'real technical blocker still affects Gate 2');
    await click(setup+' [data-g2wm-open-monitoring]');
    await wait(`activeGateId==='gate-5'&&document.querySelector('${monitoring}')?.getClientRects().length`);
    assert.equal(await evaluate(`document.querySelectorAll('${monitoring}').length`), 1);
    assert.equal(await evaluate(`document.querySelector('${monitoring}').closest('[data-g5-eval-tool]').dataset.g5EvalTool`), 'yandex_organic');
    for (const id of ['s32','s33']) {
      await click(`${monitoring} [data-g2wm-step="${id}"] [data-g2wm-diagnose]`);
      await wait(`g2wmReviews().${id}?.apiObservationV1&&!g2wmOauthUi().stepPending?.${id}`);
      assert.deepEqual(actions.filter(a => a.action === 'data').at(-1).stepIds, [id]);
    }
    assert.equal(await evaluate('g2wmStepStatus("s33")'), 'needs_check');
    assert.equal(await evaluate('g2wmStatus()'), 'ready', 'missing positions do not affect setup');

    f.complete = false;
    await click(check);
    await wait('g2wmReviews().s31?.apiObservationV1&&!g2wmOauthUi().stepPending?.s31');
    assert.equal(await evaluate(`!!document.querySelector('${button}')`), false, 'partial search list cannot authorize recrawl');
    f.complete = true;
    let finishLookup;
    const work = new Promise(resolve => { finishLookup = resolve; });
    f.beforeIndex = () => work;
    await click(check);
    await wait('g2wmOauthUi().stepPending?.s31');
    await evaluate(`(()=>{
      const native=guruRenderAfterNavigationPaint;
      guruRenderAfterNavigationPaint=function(view,id,render){
        guruRenderAfterNavigationPaint=native;
        window.finishMonitorNavigation=()=>native(view,id,render);
      };
    })()`);
    await click(monitoring+' [data-g2wm-open-setup]');
    await wait(`activeGateId==='gate-2'&&document.querySelector('${monitoring}')&&window.finishMonitorNavigation`);
    finishLookup();
    await wait('!g2wmOauthUi().stepPending?.s31');
    assert.equal(await evaluate(`document.querySelector('${check}').disabled`),false,'departing view receives response before caching');
    f.beforeIndex = null;
    await evaluate('finishMonitorNavigation()');
    await wait(`activeGateId==='gate-2'&&document.querySelector('${setup}')`);
    await evaluate("guruNavigateToGate('gate-5');true");
    await wait(`document.querySelector('${button}')?.textContent.includes('(2)')`);
    assert.match(await evaluate(`document.querySelector('${step} [data-g2wm-fact]').textContent`), /4 из 6/);
    assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('${step} [data-g2wm-recrawl-result]'),node=>node.dataset.g2wmRecrawlResult)`),
      ['unknown','not_sent'], 'prior recrawl records follow the shared monitoring view');
    assert.equal(await evaluate('g2wmStatus()'), 'ready');
    const storedFacts = "JSON.stringify([g2wmReviews().s31.apiObservationV1,g2wmReviews().s32,g2wmRecord().values,state.gates.map(g=>[g.id,g.cards.map(c=>c.id)])])";
    const before = await evaluate(storedFacts);
    const staleSignature = await evaluate(`document.querySelector('${button}').dataset.g2wmRecrawl`);

    f.quota = 1;
    let release;
    f.post = () => new Promise(resolve => { release = () => resolve(accepted(0)); });
    await click(button);
    await wait('g2wmOauthUi().recrawlPending');
    for (let i = 0; i < 100 && !release; i++) await new Promise(resolve => setTimeout(resolve, 10));
    assert(release, JSON.stringify(errors));
    assert.equal(await evaluate(`document.querySelector('${button}').disabled`), true);
    await evaluate(`document.querySelector('${button}').click()`);
    assert.equal(actions.filter(a => a.action === 'recrawl').length, 1);
    release();
    await wait('g2wmReviews().s31.recrawlV1&&!g2wmOauthUi().recrawlPending');
    assert.deepEqual(actions.find(a => a.action === 'recrawl').urls, missing);
    assert.deepEqual(f.posts, missing.slice(0, 1));
    assert.equal(await evaluate(storedFacts), before);
    assert.equal(await evaluate(`document.querySelector('${step} [data-g2wm-verdict]').textContent`), 'Требует наблюдения');
    assert.equal(await evaluate('g2wmStatus()'), 'ready');
    assert.equal(await evaluate(`document.querySelectorAll('${step} [data-g2wm-recrawl-result]').length`), 2);

    await evaluate(`g2wmRecrawlRun(${JSON.stringify(staleSignature)})`);
    assert.equal(actions.filter(a => a.action === 'recrawl').length, 1, 'stale UI cannot dispatch changed list');
    f.quota = 1;
    f.post = () => refused(409, 'URL_ALREADY_ADDED');
    await page.call('Emulation.setDeviceMetricsOverride', { width:420, height:1000, deviceScaleFactor:1, mobile:true });
    assert.equal(await evaluate('document.documentElement.scrollWidth<=innerWidth+2'), true);
    await click(button);
    await wait(`document.querySelector('${step} [data-g2wm-recrawl-result="already_queued"]')&&!g2wmOauthUi().recrawlPending`);
    assert.deepEqual(actions.filter(a => a.action === 'recrawl').map(a => a.urls), [missing, missing.slice(1)]);
    assert.equal(await evaluate(`!!document.querySelector('${button}')`), false);
    assert.equal(await evaluate(storedFacts), before);
    await click(monitoring+' [data-g2wm-open-setup]');
    await wait(`activeGateId==='gate-2'&&document.querySelector('${setup}')`);
    await wait(readyInMenu);
    assert.equal(await evaluate(`document.querySelector('${setup} [data-g2sb-status]').textContent`), 'Готово');

    const saved = await evaluate(`(async()=>{
      await guruQueueWorkspaceSave({durable:true});
      return JSON.stringify(g2wmRecord());
    })()`);
    await wait('!guruWorkspaceSaveJobs.size&&!guruWorkspaceIdbWrites.size&&!guruUiPreferenceInFlight.size&&!guruUiPreferenceTimer&&!guruUiPreferencePending&&!_saveTimer');
    await evaluate('window.recrawlReload=1;void guruReloadAfterSave();true');
    await wait('!window.recrawlReload&&document.readyState==="complete"&&typeof g2wmRecrawlRun==="function"&&!document.body.inert');
    await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
    const reopened = await evaluate(`(async()=>{
      rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();
      for(let i=0;i<100&&activeProjectId!=='${scope.projectId}';i++)await new Promise(r=>setTimeout(r,25));
      return { record:JSON.stringify(g2wmRecord()), version:GURU_BUILD_INFO.version };
    })()`);
    assert.equal(reopened.record, saved);
    assert.deepEqual(errors, []);
    assert.equal(actions.filter(a => a.action === 'recrawl').length, 2, 'no auto-submit on reload');
    console.log('PASS working browser ' + reopened.version);
    console.log('PASS Gate 2 readiness and navigator at 4/6 and no positions; actual technical blocker; Gate 4 navigation, independent checks, 2 URLs, quota, retry and durable reload');
  } finally {
    page?.close();
    if (context) await browser.call('Target.disposeBrowserContext', { browserContextId:context });
    browser.close();
  }
}

const f = await fixture();
const original = api.handler;
api.handler = api.createHandler(f.service);
try {
  if (process.env.GURU_WEBMASTER_RECRAWL_BROWSER === '1') await browserTests(f);
  else await nodeTests(f);
} finally {
  api.handler = original;
}

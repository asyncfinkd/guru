// Focused characterization of current save/close behaviour, not a claim that
// data loss is fixed. Extracts production functions; all data is synthetic.
// node scripts/workspace-fast-close-smoke.mjs [--browser | --browser-only]
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import vm from 'node:vm';
import http from 'node:http';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const app = fs.readFileSync(path.join(root, 'app.js'), 'utf8');
const idb = fs.readFileSync(path.join(root, 'workspace-idb.js'), 'utf8');
const worker = fs.readFileSync(path.join(root, 'workspace-save-worker.js'), 'utf8');
const part = (first, last) => {
  const a = app.indexOf(first), b = app.indexOf(last, a + first.length);
  assert(a >= 0 && b > a, `production source missing: ${first}`);
  return app.slice(a, b);
};
const fn = (name) => {
  const a = app.indexOf(`\nfunction ${name}(`), b = app.indexOf('\n}', a + 1);
  assert(a >= 0 && b > a, `production function missing: ${name}`);
  return app.slice(a + 1, b + 2);
};
const core = [
  part('const guruStorageWriteVersions =', 'function reportStorageFailure('),
  fn('saveState'),
  part('const __guruPrevSaveStateTabGuard = saveState;', '// Другая вкладка сохранила данные'),
  part('function guruPrepareWorkspaceSave(', 'function guruCancelDerivedRefresh('),
  part('window.addEventListener("beforeunload", () => {', '// Bug 1: debounced gate0 refresh'),
].join('\n');
const setup = `
var WORKSPACE_STORAGE_PREFIX='workspace:', WORKSPACE_IDB_MARKER_PREFIX='idb:';
var PLATFORM_VERSION='synthetic', GURU_TAB_ID='synthetic-tab';
var state=null, activeProjectId=null, _guruTabDirty=false, _saveTimer=null;
var els={saveStatus:{textContent:''},autosaveDot:{style:{}}};
function syncProjectPassportCard() {} function harvestKnownLinks() {}
function recalculateAllStatuses() {} function syncEvidenceTexts() {}
function syncActiveProjectMeta() {} function guruStoredIsNewer() { return false; }
function guruAdoptStored() {} function reportStorageFailure(k,e) { console.error(k,e); }
`;
let checks = 0;
const ok = (value, label) => { assert(value, label); checks++; console.log(`PASS ${label}`); };
const tick = async () => { for (let i = 0; i < 12; i++) await Promise.resolve(); };
const makeWorkspace = (big) => ({ project: { id: big ? 'large' : 'small', name: 'Synthetic' },
  note: 'stored-old', padding: big ? 'x'.repeat(39_000_000) : 'x'.repeat(100), gates: [] });

function environment(big) {
  const store = new Map(), pending = [], listeners = new Map();
  const ctx = vm.createContext({ console, Date, Promise, URL, setTimeout, clearTimeout,
    window: { addEventListener(type, callback) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(callback);
    } },
    localStorage: { getItem: k => store.get(k) ?? null, setItem: (k, v) => store.set(k, String(v)), removeItem: k => store.delete(k) },
    location: { reload: () => { ctx.reloads++; } }, reloads: 0,
    guruWorkspaceIdbWriteV1: (pid, serialized) => new Promise(resolve => pending.push(() => {
      store.set('database:' + pid, serialized); resolve(true);
    })),
    guruWorkspaceIdbReadV1: async pid => ({ serialized: store.get('database:' + pid) }),
  });
  vm.runInContext(setup + core, ctx);
  ctx.state = makeWorkspace(big); ctx.activeProjectId = ctx.state.project.id;
  const original = JSON.stringify(ctx.state);
  store.set((big ? 'database:' : 'workspace:') + ctx.activeProjectId, original);
  if (big) vm.runInContext('guruWorkspaceIdbMode.add(activeProjectId)', ctx);
  const edit = note => { ctx.state.note = note; ctx._guruTabDirty = true; };
  const close = () => {
    const event = { prevented: false, preventDefault() { this.prevented = true; }, returnValue: '' };
    for (const listener of listeners.get('beforeunload') || []) listener(event);
    return event;
  };
  return { ctx, store, pending, edit, close, run: code => vm.runInContext(code, ctx) };
}

// Node scheduling tests: the IDB completion boundary is controlled, not a
// simulated claim about browser teardown. --browser adds native verification.
if (!process.argv.includes('--browser-only')) {
{
  const e = environment(false); e.edit('last-edit');
  const event = e.close();
  ok(JSON.parse(e.store.get('workspace:small')).note === 'last-edit', 'small localStorage workspace flushes synchronously');
  ok(!event.prevented && event.returnValue === '', 'current beforeunload does not request a dialog');
}
{
  const e = environment(true); e.edit('last-edit');
  ok(JSON.stringify(e.ctx.state).length > 39_000_000, 'large synthetic workspace exceeds 39 million characters');
  e.close(); await tick();
  ok(e.pending.length === 1 && JSON.parse(e.store.get('database:large')).note === 'stored-old', 'close handler returns while latest large write is uncommitted');
  ok(e.ctx._guruTabDirty === true, 'uncommitted large edit remains dirty');
  e.pending.shift()(); await tick();
  ok(JSON.parse(e.store.get('database:large')).note === 'last-edit' && !e.ctx._guruTabDirty, 'transaction completion persists latest edit and clears dirty flag');
}
{
  const e = environment(true); e.edit('earlier-edit');
  const earlier = e.run('guruPersistStateFast()'); await tick();
  e.edit('last-edit');
  // Candidate without UI: remove debounce and start the latest save immediately.
  const latest = e.run('guruPersistStateFast()'); await tick();
  const event = e.close(); await tick();
  ok(e.pending.length === 1 && !event.prevented, 'zero debounce still queues the latest edit behind an unfinished IDB write');
  e.pending.shift()(); await tick();
  ok(JSON.parse(e.store.get('database:large')).note === 'earlier-edit' && e.ctx._guruTabDirty,
    'completion of an older snapshot does not persist or mark the latest edit saved');
  // Drain while context is alive: this models waiting, not closing.
  while (e.pending.length) { e.pending.shift()(); await tick(); }
  await earlier; await latest;
  ok(JSON.parse(e.store.get('database:large')).note === 'last-edit', 'keeping the context alive drains the queue correctly');
}
{
  const e = environment(true); e.edit('last-edit');
  const reload = e.run('window.guruReloadAfterSave()'); await tick();
  ok(e.ctx.reloads === 0 && e.pending.length === 1, 'existing managed reload waits for a large save');
  e.pending.shift()(); await reload;
  ok(e.ctx.reloads === 1 && JSON.parse(e.store.get('database:large')).note === 'last-edit', 'existing managed reload proceeds after durable completion');
}
console.log(`Node characterization: ${checks} PASS; current uncommitted-close risk reproduced, no production fix applied.`);
}

if (process.argv.includes('--browser') || process.argv.includes('--browser-only')) await browserScenario();

async function browserScenario() {
  const box = fs.mkdtempSync(path.join(os.tmpdir(), 'guru-fast-close-'));
  const fixture = `<!doctype html><title>GURU synthetic save core</title><body><input id="synthetic"><script>
${idb}\n${setup}\n${core}
window.addEventListener('beforeunload',()=>localStorage.setItem('observed-close',activeProjectId+':'+state?.note));
window.ready=true;
</script></body>`;
  const server = http.createServer((req, res) => {
    res.setHeader('Cache-Control', 'no-store');
    res.setHeader('Content-Type', req.url === '/workspace-save-worker.js' ? 'text/javascript' : 'text/html; charset=utf-8');
    res.end(req.url === '/workspace-save-worker.js' ? worker : fixture);
  });
  let chrome, browser, contextId;
  const wait = ms => new Promise(resolve => setTimeout(resolve, ms));
  class Cdp {
    constructor(url) {
      this.socket = new WebSocket(url); this.id = 0; this.pending = new Map();
      this.ready = new Promise((resolve, reject) => {
        this.socket.addEventListener('open', resolve, { once: true });
        this.socket.addEventListener('error', reject, { once: true });
      });
      this.socket.addEventListener('message', ({ data }) => {
        const m = JSON.parse(data), p = this.pending.get(m.id); if (!p) return;
        this.pending.delete(m.id); clearTimeout(p.timer);
        m.error ? p.reject(new Error(m.error.message)) : p.resolve(m.result);
      });
      this.socket.addEventListener('close', () => {
        for (const p of this.pending.values()) { clearTimeout(p.timer); p.reject(new Error('CDP target closed')); }
        this.pending.clear();
      });
    }
    async call(method, params = {}) {
      await this.ready;
      return new Promise((resolve, reject) => {
        const id = ++this.id;
        const timer = setTimeout(() => { this.pending.delete(id); reject(new Error(`CDP timeout: ${method}`)); }, 10000);
        this.pending.set(id, { resolve, reject, timer });
        this.socket.send(JSON.stringify({ id, method, params }));
      });
    }
    close() { this.socket.close(); }
  }
  const clients = [];
  try {
    await new Promise((resolve, reject) => { server.once('error', reject); server.listen(0, '127.0.0.1', resolve); });
    const origin = `http://127.0.0.1:${server.address().port}/`;
    chrome = spawn('/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', [
      '--headless=new', `--user-data-dir=${path.join(box, 'chrome')}`, '--remote-debugging-port=0',
      '--remote-debugging-address=127.0.0.1', '--no-first-run', '--no-default-browser-check',
      '--disable-background-networking', '--disable-sync', '--disable-extensions', 'about:blank',
    ], { stdio: ['ignore', 'ignore', 'pipe'] });
    let chromeError = ''; chrome.on('error', e => { chromeError = e.message; });
    chrome.stderr.on('data', data => { chromeError = (chromeError + data).slice(-3000); });
    const portFile = path.join(box, 'chrome/DevToolsActivePort');
    for (let i = 0; i < 100 && !fs.existsSync(portFile); i++) {
      if (chrome.exitCode !== null) throw new Error(`Chrome exited ${chrome.exitCode}: ${chromeError}`);
      await wait(100);
    }
    assert(fs.existsSync(portFile), `Chrome startup failed: ${chromeError}`);
    const [port, endpoint] = fs.readFileSync(portFile, 'utf8').trim().split('\n');
    browser = new Cdp(`ws://127.0.0.1:${port}${endpoint}`);
    ({ browserContextId: contextId } = await browser.call('Target.createBrowserContext'));
    const open = async () => {
      const { targetId } = await browser.call('Target.createTarget', { url: 'about:blank', browserContextId: contextId });
      const targets = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
      const c = new Cdp(targets.find(t => t.id === targetId).webSocketDebuggerUrl); clients.push(c);
      c.evaluate = async expression => {
        const r = await c.call('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
        if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
        return r.result.value;
      };
      await c.call('Page.enable'); await c.call('Runtime.enable'); await c.call('Page.navigate', { url: origin });
      for (let i = 0; i < 100; i++) { if (await c.evaluate('window.ready===true')) return c; await wait(50); }
      throw new Error('Synthetic fixture did not load');
    };
    // Small control: real graceful close, not Target.closeTarget or a crash.
    const small = await open();
    await small.evaluate(`state={project:{id:'browser-small'},note:'old'};activeProjectId=state.project.id;_guruTabDirty=true;state.note='last';true`);
    await small.call('Page.close');
    const reader = await open();
    ok(await reader.evaluate(`JSON.parse(localStorage.getItem('workspace:browser-small')).note==='last' && localStorage.getItem('observed-close')==='browser-small:last'`),
      'browser: native beforeunload preserves a small synchronous save');

    const large = await open();
    const bytes = await large.evaluate(`(async()=>{
      state={project:{id:'browser-large'},note:'old',padding:'x'.repeat(39000000)};
      activeProjectId=state.project.id;const s=JSON.stringify(state);
      await guruWorkspaceIdbWriteV1(activeProjectId,s);guruWorkspaceIdbMode.add(activeProjectId);
      return s.length;
    })()`);
    ok(bytes > 39_000_000, 'browser: actual IndexedDB stores a synthetic workspace larger than 39 million characters');
    // A real readwrite transaction on another isolated page holds the store
    // lock. This deterministically exercises a valid slow/contended IDB queue.
    await reader.evaluate(`(async()=>{
      const db=await guruWorkspaceDbV1();window.releaseBlock=false;window.blockerFinished=false;
      window.blockerDone=new Promise((resolve,reject)=>{
        const tx=db.transaction('workspaces','readwrite'),store=tx.objectStore('workspaces');
        tx.oncomplete=()=>{window.blockerFinished=true;resolve(true);};tx.onabort=()=>reject(new Error('blocker aborted'));
        window.blockerStarted=new Promise(started=>{
          const deadline=Date.now()+8000;let first=true;
          function request(){const r=store.get('__synthetic_lock__');r.onsuccess=()=>{
            if(first){first=false;started(true);}
            if(!window.releaseBlock && Date.now()<deadline)request();
          };}request();
        });
      });return await window.blockerStarted;
    })()`);
    await large.evaluate(`state.note='earlier';_guruTabDirty=true;void guruPersistStateFast();true`);
    await large.evaluate(`state.note='last';_guruTabDirty=true;void guruPersistStateFast();true`);
    // Zero-debounce last save has already been requested before closing.
    await large.call('Page.close');
    ok(await reader.evaluate('!window.blockerFinished'), 'browser: native store lock is still held when the edited page closes');
    await reader.evaluate(`window.releaseBlock=true;window.blockerDone.then(()=>true)`);
    const note = await reader.evaluate(`(async()=>JSON.parse((await guruWorkspaceIdbReadV1('browser-large')).serialized).note)()`);
    ok(note !== 'last', `browser: real graceful close loses the queued last edit despite immediate save (stored=${note})`);
    ok(await reader.evaluate(`localStorage.getItem('observed-close')==='browser-large:last'`), 'browser: this large-project close handler ran with the last edit; no forced process termination');
    console.log(JSON.stringify({ browser: 'PASS', syntheticChars: bytes, storedAfterClose: note,
      lastEditLost: true, zeroDebounceInsufficient: true, origin, isolatedContext: true,
      productionModified: false, temp: box }));
  } finally {
    if (browser && contextId) await browser.call('Target.disposeBrowserContext', { browserContextId: contextId }).catch(() => {});
    for (const c of clients) c.close();
    if (browser) { await browser.call('Browser.close').catch(() => {}); browser.close(); }
    if (chrome && chrome.exitCode === null) {
      chrome.kill();
      await Promise.race([new Promise(resolve => chrome.once('exit', resolve)), wait(2000)]);
      if (chrome.exitCode === null) { chrome.kill('SIGKILL'); await new Promise(resolve => chrome.once('exit', resolve)); }
    }
    server.closeAllConnections(); await new Promise(resolve => server.close(resolve));
    fs.rmSync(box, { recursive: true, force: true }); // own freshly created synthetic profile only
  }
}

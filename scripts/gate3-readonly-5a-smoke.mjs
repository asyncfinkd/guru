import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import vm from "node:vm";

const keys = ["aware", "appeal", "ask", "act", "advocate"];
const source = await readFile(new URL("../gate3-readonly-5a.js", import.meta.url), "utf8");
const stages = source.slice(source.indexOf("  const STAGES"), source.indexOf("  const selection"));
const model = source.slice(source.indexOf("  function stageModels"), source.indexOf("  const count ="));
const types = vm.runInNewContext(stages + model + "stageModels");
const pendingAction = { label: "Проверить", ready: false };
const archived = { label: "История", archive: true };
const synthetic = types({ aware: [{ ready: true }, pendingAction, archived], act: [{ ready: true }] });
assert.deepEqual(JSON.parse(JSON.stringify(synthetic.map(stage =>
  [stage.key, stage.done, stage.total, stage.complete]))),
  keys.map(key => ({ aware: [key, 1, 2, false], act: [key, 1, 1, true] })[key] || [key, 0, 0, false]));
assert.equal(synthetic[0].entries[0], pendingAction);
assert.equal(synthetic[0].entries.at(-1), archived);
console.log("PASS 5A model: order, ready counts, empty stages and excluded archive");

if (!process.env.GURU_STRATEGY_BROWSER) process.exit(0);

const wait = ms => new Promise(resolve => setTimeout(resolve, ms));
const origin = process.env.GURU_APP_URL || "http://localhost:3000/";
const debugPort = process.env.GURU_CHROME_DEBUG_PORT || "9506";
class CDP {
  constructor(url) {
    this.ws = new WebSocket(url);
    this.sequence = 0;
    this.pending = new Map();
    this.errors = [];
    this.ready = new Promise((resolve, reject) => {
      this.ws.addEventListener("open", resolve, { once: true });
      this.ws.addEventListener("error", reject, { once: true });
    });
    this.ws.addEventListener("message", ({ data }) => {
      const message = JSON.parse(data);
      if (message.method === "Runtime.exceptionThrown")
        this.errors.push(message.params.exceptionDetails.exception?.description || message.params.exceptionDetails.text);
      const task = this.pending.get(message.id);
      if (!task) return;
      clearTimeout(task.timer);
      this.pending.delete(message.id);
      if (message.error) task.reject(new Error(message.error.message));
      else task.resolve(message.result);
    });
  }
  async call(method, params = {}) {
    await this.ready;
    const id = ++this.sequence;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => { this.pending.delete(id); reject(new Error(method + " timeout")); }, 10000);
      this.pending.set(id, { resolve, reject, timer });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }
  close() { this.ws.close(); }
}

const debugUrl = "http://127.0.0.1:" + debugPort;
const chrome = await (await fetch(debugUrl + "/json/version")).json();
const browser = new CDP(chrome.webSocketDebuggerUrl);
const { browserContextId } = await browser.call("Target.createBrowserContext");
const { targetId } = await browser.call("Target.createTarget", { url: "about:blank", browserContextId });
const target = (await (await fetch(debugUrl + "/json")).json()).find(row => row.id === targetId);
const page = new CDP(target.webSocketDebuggerUrl);
async function evaluate(expression) {
  const result = await page.call("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
  if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description || result.exceptionDetails.text);
  return result.result.value;
}
async function until(expression, timeout = 10000) {
  const before = Date.now();
  while (Date.now() - before < timeout) {
    if (await evaluate(expression)) return;
    await wait(100);
  }
  throw new Error("Timeout: " + expression);
}
async function screenshot(name) {
  const { data } = await page.call("Page.captureScreenshot", { format: "png", captureBeyondViewport: false });
  await writeFile("/tmp/guru-strategy-" + name + ".png", Buffer.from(data, "base64"));
}
const viewport = (width, height = 950) => page.call("Emulation.setDeviceMetricsOverride", {
  width, height, deviceScaleFactor: 1, mobile: false,
});
const strategy = '[data-gate3-readonly-5a]';
const stage = (scope, key) => '[data-g3ro-scope="' + scope + '"] [data-g3ro-stage$=":' + key + '"]';
const getOpen = (scope, key) => evaluate("document.querySelector(" + JSON.stringify(stage(scope, key)) + ").open");
async function click(selector) {
  const found = JSON.stringify(selector);
  let pos;
  for (let attempt = 0; attempt < 4; attempt++) {
    pos = await evaluate("(async()=>{const node=document.querySelector(" + found + ");"
      + "node.scrollIntoView({block:'center',behavior:'instant'});await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));"
      + "const r=node.getBoundingClientRect(),y=r.top+r.height/2;"
      + "for(const x of [r.left+Math.min(30,r.width/2),r.left+r.width/2,r.right-Math.min(12,r.width/2)])"
      + "if(node.contains(document.elementFromPoint(x,y)))return {x,y,hit:true};return {top:r.top,y,height:r.height,hit:false}})()");
    if (pos.hit) break;
    await wait(80);
  }
  assert(pos.hit, "expected visible hit target: " + selector + " " + JSON.stringify(pos));
  await page.call("Input.dispatchMouseEvent", { type: "mousePressed", button: "left", clickCount: 1, x: pos.x, y: pos.y });
  await page.call("Input.dispatchMouseEvent", { type: "mouseReleased", button: "left", clickCount: 1, x: pos.x, y: pos.y });
}
async function keypress(key, code, windowsVirtualKeyCode) {
  const fields = { key, code, windowsVirtualKeyCode };
  await page.call("Input.dispatchKeyEvent", { type: "keyDown", ...fields, text: key === "Enter" ? "\r" : key });
  await page.call("Input.dispatchKeyEvent", { type: "keyUp", ...fields });
}
const snapshot = () => evaluate(String.raw`(()=>{
 const normalize=text=>text.replace(/\s+/g,' ').trim();
 return [...document.querySelectorAll('[data-g3ro-scope]')].map(map=>({
  scope:map.dataset.g3roScope,ready:map.querySelector('.gate0-section-heading-status').textContent,
  stages:[...map.querySelectorAll('[data-g3ro-stage]')].map(stage=>({
   key:stage.dataset.g3roStage,title:stage.querySelector('[data-g3ro-stage-toggle] strong').textContent,
   progress:stage.querySelector('.g3ro-stage-count').textContent,status:stage.querySelector('.g3ro-badge').textContent,
   definition:stage.querySelector('.g3ro-stage-body > p').textContent,
   rows:[...stage.querySelectorAll('.g3ro-item')].map(row=>({
    title:row.querySelector('.g3ro-item-copy strong').textContent,
    detail:normalize(row.querySelector('.g3ro-item-copy small')?.textContent||''),
    archive:row.dataset.g3roArchiveId||'',ready:row.classList.contains('is-done'),
    targets:[...row.querySelectorAll('[data-g4-jump-target]')].map(node=>JSON.parse(node.dataset.g4JumpTarget))
   }))
  }))
 }));
})()`);
const syntheticId = "synthetic-strategy-ux";

try {
  await page.call("Runtime.enable");
  await page.call("Page.enable");
  await viewport(1440);
  await page.call("Page.addScriptToEvaluateOnNewDocument", { source: `{
    const original=fetch.bind(window);
    window.fetch=(input,init)=>String(input).includes('/api/')?Promise.resolve(new Response('{}',{status:200})):original(input,init);
    if(location.protocol==='http:')localStorage.setItem('guru-platform-access-v01','unlocked');
    window.__strategyDocument=String(Math.random());
  }` });
  await page.call("Page.navigate", { url: origin });
  await until("document.readyState==='complete'&&typeof _appBootstrapped!=='undefined'&&_appBootstrapped&&!document.body.inert");
  await evaluate(`(()=>{
   const meta={id:${JSON.stringify(syntheticId)},name:'Стратегия · синтетика',lifecycleStatus:'active'};
   projects=[meta];activeProjectId=meta.id;state=createFreshWorkspace(meta);
   scheduleCloudSync=()=>{};scheduleProjectsCloudSync=()=>{};
   state.project.catalogItemsV189=[{id:'ux-a',name:'Синтетический продукт А'},{id:'ux-b',name:'Синтетическая услуга Б'}];
   state.project.gate0ScopeUiV194={selectedProductId:'ux-a',selectedCategoryId:''};
   state.project.productBindingsV185={};
   state.projectComparison||={};state.projectComparison.productsById={'ux-a':{competitors:[{id:'competitor-ux',name:'Синтетический конкурент'}],criteria:[]}};
   state.gate3_5a={aware:{answer:'Сохранённый ответ'}};
   state.gate3Gate4StructureV290={byProduct:{'ux-a':{stages:{aware:{groups:[{items:[
    {label:'Архив продукта А',toolId:'custom-synthetic',instanceId:'synthetic-archive'}
   ]}]}}}}};
   els.launcher.hidden=true;els.appShell.hidden=false;activeView='gate';activeGateId='gate-2';
   ensureGate2Structure(state.gates.find(gate=>gate.id==='gate-2'));
   g2ServiceBlockEnsureCard(G2_SERVICE_BLOCK_CONFIGS.get('company-vk'));
   renderGate();
   const reference=document.querySelector('[data-g2sb-id="company-vk"]');
   for(let node=reference;node;node=node.parentElement)if(node.matches('details'))node.open=true;
   reference.scrollIntoView({block:'start'});
  })()`);
  const rowStyles = selector => evaluate(`(()=>{
   const head=document.querySelector(${JSON.stringify(selector)});
   const take=(node,props)=>Object.fromEntries(props.map(prop=>[prop,getComputedStyle(node)[prop]]));
   return [take(head,['display','paddingTop','minHeight']),take(head.querySelector('strong'),['fontSize','fontWeight','lineHeight']),
    take(head.querySelector('.status-pill'),['paddingTop','borderRadius','fontSize'])];
  })()`);
  const reference = await rowStyles('[data-g2sb-id="company-vk"] .g2vk-service-header');
  await screenshot("gate2-reference");
  await evaluate("activeGateId='gate-3';renderGate();true");
  await until("!!document.querySelector('[data-gate3-readonly-5a]')");
  const initial = await snapshot();
  assert.equal(initial.length, 2);
  for (const map of initial) assert.deepEqual(map.stages.map(step => step.key.split(":").at(-1)), keys);
  if (process.env.GURU_STRATEGY_RECORD) {
    await writeFile(process.env.GURU_STRATEGY_RECORD, JSON.stringify(initial, null, 2));
    await screenshot("before");
    console.log("BASELINE 5A readiness, detail and targets on both levels");
  } else {
    if (process.env.GURU_STRATEGY_BASELINE)
      assert.deepEqual(initial, JSON.parse(await readFile(process.env.GURU_STRATEGY_BASELINE, "utf8")));
    assert.deepEqual(await rowStyles(stage("company", "aware") + " > summary"), reference);
    const readOnly = await evaluate(`(()=>{
     const before=JSON.stringify(state);renderGate3Redesign();
     return before===JSON.stringify(state)&&!document.querySelector(${JSON.stringify(strategy)}+' input, '+${JSON.stringify(strategy)}+' textarea');
    })()`);
    assert(readOnly);
    const links = await evaluate(`[...document.querySelectorAll('[data-g3ro-scope]')].map(map=>({
      next:map.querySelectorAll('.g3ro-next').length, completedBars:map.querySelectorAll('.g3ro-progress').length,
      repeated:[...map.querySelectorAll('.g3ro-item:not(.is-done):not(.is-archive)')].some(row=>row.querySelectorAll('[data-g4-jump-target]').length!==1),
      orphan:[...map.querySelectorAll('[data-g4-jump-target]')].some(node=>!node.closest('.g3ro-item'))
    }))`);
    assert(links.every(row => row.next === 1 && !row.completedBars && !row.repeated && !row.orphan), JSON.stringify(links));
    await screenshot("after");
    for (const scope of ["company", "product"]) {
      const heading = stage(scope, "appeal") + " > summary";
      if (await getOpen(scope, "appeal")) await click(heading);
      await click(heading); assert.equal(await getOpen(scope, "appeal"), true);
      await keypress(" ", "Space", 32); assert.equal(await getOpen(scope, "appeal"), false);
      await keypress("Enter", "Enter", 13); assert.equal(await getOpen(scope, "appeal"), true);
    }
    const switchTo = id => evaluate(`(()=>{const select=document.querySelector('[data-g3ro-product]');select.value=${JSON.stringify(id)};
      select.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);
    await switchTo("ux-b");
    const second = await snapshot();
    assert.deepEqual(second[0], initial[0]);
    assert.notDeepEqual(second[1], initial[1]);
    assert.equal(await getOpen("product", "appeal"), false);
    await switchTo("ux-a");
    assert.equal(await getOpen("product", "appeal"), true);
    await viewport(620, 900);
    await evaluate("document.querySelector('[data-g3ro-scope=product]').scrollIntoView({block:'start'});");
    const narrow = await evaluate(`(()=>{
     const width=innerWidth, scrollWidth=document.documentElement.scrollWidth;
     const overflow=[...document.querySelectorAll('[data-g3ro-stage-toggle]')].flatMap(node=>{
       const r=node.getBoundingClientRect(),text=node.querySelector('.g2vk-service-main');
       return r.width>0&&r.right<=width&&text.scrollWidth<=text.clientWidth+1?[]:
        [{key:node.parentElement.dataset.g3roStage,right:r.right,width:r.width,scroll:text.scrollWidth,client:text.clientWidth}];
     });
     return {width,scrollWidth,overflow,wide:[...document.querySelectorAll('main, #contentArea, .g3ro, .g3ro-map')].map(node=>[node.className,node.getBoundingClientRect().right,node.scrollWidth])};
    })()`);
    await screenshot("narrow");
    assert(narrow.scrollWidth<=narrow.width&&!narrow.overflow.length, "readable narrow editor viewport "+JSON.stringify(narrow));
    await viewport(1440);

    for (const [gateId, scope] of [["gate-0", "company"], ["gate-1", "product"],
      ["gate-2", "company"], ["gate-2", "product"], ["gate-4", "company"]]) {
      const selector = '[data-g3ro-jump-probe]';
      const target = await evaluate(`(()=>{
       const list=[...document.querySelectorAll('[data-g3ro-scope="'+${JSON.stringify(scope)}+'"] [data-g4-jump-target]')];
       const node=list.find(node=>JSON.parse(node.dataset.g4JumpTarget).gateId===${JSON.stringify(gateId)});
       for(let parent=node?.parentElement;parent;parent=parent.parentElement)if(parent.matches('details'))parent.open=true;
       node?.setAttribute('data-g3ro-jump-probe','');
       return node&&JSON.parse(node.dataset.g4JumpTarget);
      })()`);
      assert(target, "strategy fixture must have a target for " + gateId);
      await click(selector);
      await until("activeGateId===" + JSON.stringify(gateId));
      await until("!!g3ProductJourneyFindSource(" + JSON.stringify(target) + ")");
      if (gateId === "gate-2") {
        const actual = await evaluate(`g3ProductJourneyFindSource(${JSON.stringify(target)}).id`);
        assert.equal(actual, scope === "company" ? target.cardId : "g2yp-product-yandex-metrika-counter");
      }
      console.log("PASS actual source click " + scope + " " + gateId);
      await evaluate("guruNavigateToGate('gate-3');true");
      await until("activeGateId==='gate-3'&&!!document.querySelector('[data-gate3-readonly-5a]')");
    }
    await evaluate(`nowGuideReveal34({gateId:'gate-3',kind:'stage',id:'advocate'});true`);
    assert.equal(await getOpen("product","advocate"),true);
    const beforeSource=(await snapshot())[1].stages.find(s=>s.key.endsWith(":act"));
    await evaluate(`(()=>{
     const id=gate0PositionBindingKey(guruV194Product('ux-a',state),state);
     (state.project.productBindingsV185[id]||={}).landing={status:'works'};
     const mega=state.gates.find(g=>g.id==='gate-0').cards.find(isMegaMarketingCard);
     (mega.megaMarketing.platformV2.urlsV1.products||={})['ux-a']='https://example.test/strategy-a';
     renderGate3Redesign();
    })()`);
    const afterSource=(await snapshot())[1].stages.find(s=>s.key.endsWith(":act"));
    assert.notEqual(afterSource.progress,beforeSource.progress);
    assert(afterSource.rows.find(row=>row.title==="Посадочная страница")?.ready);
    await evaluate("guruNavigateToGate('gate-0');true");
    await until("activeGateId==='gate-0'&&!document.querySelector('[data-gate3-readonly-5a]')");
    await evaluate("guruNavigateToGate('gate-3');true");
    await until("activeGateId==='gate-3'&&!!document.querySelector('[data-gate3-readonly-5a]')");
    assert.equal((await snapshot())[1].stages.find(s=>s.key.endsWith(":act")).progress,afterSource.progress);

    const doc = await evaluate(`(async()=>{saveProjects();await guruFlushUiPreferenceSave({cloud:false});await saveState();return window.__strategyDocument;})()`);
    await page.call("Page.reload", { ignoreCache: true });
    await until("window.__strategyDocument!==" + JSON.stringify(doc) + "&&typeof openProject==='function'&&_appBootstrapped&&!document.body.inert");
    await evaluate("openProject(" + JSON.stringify(syntheticId) + ");true");
    await until("activeProjectId===" + JSON.stringify(syntheticId) + "&&!!state");
    await evaluate("activeView='gate';activeGateId='gate-3';renderGate();true");
    assert.equal(await getOpen("product","advocate"),true);
    assert.equal((await snapshot())[1].stages.find(s=>s.key.endsWith(":act")).progress,afterSource.progress);
    assert((await snapshot())[0].stages[0].rows.some(row=>row.detail==="Сохранённый ответ"));
    assert.deepEqual(page.errors, []);
    console.log("PASS Gate 5 browser: baseline model/targets, source links Gate 0/1/2/3, native input, scopes, narrow layout, source refresh, archive and durable reopen");
    console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
  }
} finally {
  page.close();
  await browser.call("Target.disposeBrowserContext", { browserContextId }).catch(() => {});
  browser.close();
}

import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';

const browserMode=process.env.GURU_CALENDAR_STABILITY_BROWSER==='1';
const navLatency=process.env.GURU_NAV_LATENCY==='1';
const benchmark=navLatency || process.env.GURU_CALENDAR_BENCHMARK==='1';
const diagnose=process.env.GURU_CALENDAR_RACE_DIAG==='1';
if(!browserMode && !benchmark && !diagnose){
  const source=readFileSync(new URL('../app.js',import.meta.url),'utf8');
  assert(source.includes('[data-g6-calendar-embedded]'));
  assert.match(source,/guruNavigateToGate\("gate-4", options\)/);
  console.log('PASS calendar host and compatibility route');
  process.exit(0);
}

const appUrl=process.env.GURU_APP_URL||'http://localhost:3000/';
const browserPort=process.env.GURU_CHROME_DEBUG_PORT;
assert(browserPort,'fresh Chrome profile required');
const wait=ms=>new Promise(r=>setTimeout(r,ms));
class Cdp {
  constructor(url) {
    this.socket = new WebSocket(url);
    this.sequence = 0;
    this.pending = new Map();
    this.ready = new Promise((resolve, reject) => {
      this.socket.addEventListener("open", resolve, { once: true });
      this.socket.addEventListener("error", reject, { once: true });
    });
    this.socket.addEventListener("message", (event) => {
      const message = JSON.parse(event.data);
      if (message.method === "Page.javascriptDialogOpening") {
        console.error("UNEXPECTED SYNTHETIC DIALOG", message.params.type, message.params.message);
        this.call("Page.handleJavaScriptDialog", { accept: false }).catch(() => {});
      }
      if (!message.id) return;
      const pending = this.pending.get(message.id);
      if (!pending) return;
      this.pending.delete(message.id);
      if (message.error) pending.reject(new Error(message.error.message));
      else pending.resolve(message.result);
    });
  }
  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      const id = ++this.sequence;
      const timeout = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error(`CDP timeout: ${method}`));
      }, 20000);
      this.pending.set(id, {
        resolve: (value) => { clearTimeout(timeout); resolve(value); },
        reject: (error) => { clearTimeout(timeout); reject(error); },
      });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }
  close() { this.socket.close(); }
}

let browser;
let page;
let browserContextId;
let targetId;
const evaluate = async (expression) => {
  const response = await page.call("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true })
    .catch((error) => { throw new Error(error.message + " during " + expression.slice(0, 130)); });
  if (response.exceptionDetails) throw new Error(response.exceptionDetails.exception?.description || response.exceptionDetails.text);
  return response.result.value;
};
const waitFor = async (expression, timeout = 15000) => {
  const started = Date.now();
  while (Date.now() - started < timeout) {
    if (await evaluate(`Boolean(${expression})`)) return;
    await wait(100);
  }
  throw new Error(`Timeout: ${expression}; diagnostics ` + JSON.stringify(await evaluate(`({gate:typeof activeGateId==='undefined'?'':activeGateId,view:typeof activeView==='undefined'?'':activeView,errors:window.smokeErrors,body:document.body.innerText.slice(-900)})`)));
};

try {
  const base='http://127.0.0.1:'+browserPort+'/json';
  browser=new Cdp((await(await fetch(base+'/version')).json()).webSocketDebuggerUrl);
  ({browserContextId}=await browser.call('Target.createBrowserContext'));
  ({targetId}=await browser.call('Target.createTarget',{url:'about:blank',browserContextId}));
  page=new Cdp((await(await fetch(base)).json()).find(t=>t.id===targetId).webSocketDebuggerUrl);
  await page.call('Page.enable');
  await page.call('Page.bringToFront');
  await page.call('Emulation.setFocusEmulationEnabled',{enabled:true});
  await page.call('Emulation.setDeviceMetricsOverride',{width:1440,height:940,deviceScaleFactor:1,mobile:false});
  await page.call('Page.addScriptToEvaluateOnNewDocument',{source:`{
    window.calendarDocToken=crypto.randomUUID();window.smokeErrors=[];
    addEventListener('error',e=>smokeErrors.push(e.message));
    addEventListener('unhandledrejection',e=>smokeErrors.push(String(e.reason)));
    const realFetch=fetch.bind(window);
    window.fetch=(request,options)=>String(request?.url||request).includes('/api/')
      ?Promise.resolve(new Response('{}',{status:200})):realFetch(request,options);
  }`});
  await page.call('Page.navigate',{url:appUrl});
  await waitFor('document.readyState==="complete" && typeof g6CalendarMount==="function" && !document.body.inert');
  await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
  const count=benchmark?32:4;
  const seed=await evaluate(`(async()=>{
    rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();
    projects=['cal-a','cal-b'].map(id=>({id,name:'Синтетика '+id,createdAt:'2026-11-20T00:00:00Z',lifecycleStatus:'active'}));
    saveProjects();
    for(const meta of projects){
      activeProjectId=meta.id;state=createFreshWorkspace(meta);
      const today=g6CalendarClock().day;
      const products=state.project.catalogItemsV189=Array.from({length:${count}},(_,i)=>({id:meta.id+'-p'+i,name:'Позиция '+i,continuum:'pure_product'}));
      state.project.gate0ScopeUiV194={selectedProductId:products[0].id,selectedCategoryId:'__uncategorized__'};
      state.gate4SmmContentV299={ideas:[{id:'company-idea',insight:'План компании',scheduledDate:today,publicationId:'company-pub'}],
        publications:[{id:'company-pub',sourceIdeaId:'company-idea',title:'Публикация компании',status:'published',date:today}]};
      state.gate4Production.campaigns={};
      for(const [i,product] of products.entries()){
        const content=g4ProductSmmStoreV523(product.id,state).content;
        content.ideas=Array.from({length:${benchmark?16:2}},(_,j)=>({id:'idea-'+i+'-'+j,insight:'План '+i+'/'+j,
          scheduledDate:g6CalendarShift(today,j%4),productId:product.id}));
        content.publications=[];
        state.gate4Production.campaigns[g4CampaignStateKey(product.id,'yandex_search')]={campaignName:meta.id+' Кампания '+i,tool:'yandex_search',product:product.id,
          launchStatus:'launched',periodStart:today,periodEnd:g6CalendarShift(today,2)};
      }
      state.gate6Calendar={entries:[{id:meta.id+'-legacy',title:'Сохранённое мероприятие '+meta.id,date:today,
        type:'internal',tool:'',status:'planned',productIds:[products[0].id],updatedAt:'2026-11-01T00:00:00Z',
        history:[{id:'old-history',action:'Старая история',status:'planned'}]}],decisions:[{key:'old-decision',decision:'rejected'}]};
      guruWorkspaceIdbMode.add(meta.id);
      if(!await guruPersistStateFast({durable:true,cloud:false}))throw Error('seed not durable: '+meta.id);
    }
    await openProject('cal-a');return activeProjectId;
  })()`);
  assert.equal(seed,'cal-a');
  await evaluate(`(()=>{
    window.calStats={};window.calLong=[];window.calReset=()=>{calStats={};calLong=[]};
    const names=['g6CalendarSourceEntries','g6QuarterModel','g6CalendarGrid','g6CalendarRefresh','g6CalendarSchedule',
      'g6CalendarContext','guruQueueWorkspaceSave','guruPersistStateFast'];
    if(${navLatency})names.push('guruOpenProjectLoaded','loadState','render','renderProject','renderGate',
      'guruCacheRenderedGateView','guruRestoreCachedGateView','nowGuideRender','g4CompanyPromotionCalendar',
      'guruV194RefreshProductSelectorsV1','guruRunDerivedRefresh','guruWorkspaceUnchangedV1');
    for(const name of names){
      const base=window[name];
      if(typeof base!=='function')continue;
      window[name]=function(...args){
        const start=performance.now();
        try{return base.apply(this,args)} finally{
          const row=calStats[name]||={count:0,ms:0};row.count++;row.ms+=performance.now()-start;
        }
      };
    }
    new PerformanceObserver(list=>calLong.push(...list.getEntries().map(row=>Math.round(row.duration)))).observe({type:'longtask'});
    window.calFrames=()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
    window.calRoot=()=>document.querySelector('[data-g6-unified]');
    return true;
  })()`);
  const optimized=await evaluate('typeof g6CalendarSchedulePlanSync==="function"');
  const embedded=await evaluate('typeof g6CalendarEnsureMounted==="function"');
  const build=await evaluate('GURU_BUILD_INFO.version');
  const hostGate=embedded?'gate-4':'gate-6';
  const measure=async(action,condition='true')=>evaluate(`(async()=>{
    calReset();const start=performance.now();
    await (async()=>{${action}})();
    while(!(${condition})){
      if(performance.now()-start>12000)throw Error('state not reached: '+JSON.stringify({stats:calStats,scope:calRoot()?.g6Calendar.view?.scope,rows:calRoot()?.g6Calendar.grid?.rows?.filter(r=>r.sourceCampaignKey==='ad-0')}));
      await new Promise(r=>requestAnimationFrame(r));
    }
    await calFrames();
    return {ms:Math.round(performance.now()-start),stats:calStats,long:calLong};
  })()`);
  const gate=id=>measure(`guruNavigateToGate('${id}');`,`guruRenderedGateId==='${id}'`);
  if(navLatency){
    const rounds=Number(process.env.GURU_NAV_ROUNDS||6);
    assert(Number.isInteger(rounds)&&rounds>=2&&rounds<=20);
    const traceDir=process.env.GURU_NAV_TRACE;
    if(traceDir)await page.call('Profiler.enable');
    const samples={openGate3:[],switchGate:[],project:[],product:[]};
    const settle=()=>evaluate(`(async()=>{
      await new Promise(r=>setTimeout(r,850));
      const begin=performance.now();
      while((_saveTimer||guruWorkspaceSaveJobs.size||guruWorkspaceIdbWrites.size||
        guruDerivedRefreshHandle!==null||guruDerivedRefreshTimer!==null)&&performance.now()-begin<3600)
        await new Promise(r=>setTimeout(r,40));
      window.scrollTo(0,0);
      await calFrames();
      return true;
    })()`);
    const run=async(name,index,action)=>{
      if(traceDir&&index===1)await page.call('Profiler.start');
      const result=await action();
      result.cache=await evaluate('els.contentArea.dataset.guruViewCache||""');
      if(traceDir&&index===1){
        const {profile}=await page.call('Profiler.stop');
        writeFileSync(traceDir+'/'+name+'.json',JSON.stringify(profile));
      }
      assert.equal(result.stats.g6QuarterModel?.count||0,0,name+' unexpectedly computed the embedded calendar');
      if(index>=0)samples[name].push(result);
      return result;
    };
    for(let i=-1;i<rounds;i++){
      const project=i%2?'cal-a':'cal-b';
      await settle();
      await run('project',i,()=>measure(`await openProject('${project}');`,`activeProjectId==='${project}' && activeView==='project'`));
      await settle();
      await run('openGate3',i,()=>gate('gate-4'));
      await evaluate(`(()=>{const s=document.querySelector('[data-gate-scope=product]');if(s&&!s.open)s.querySelector('summary')?.click();return true})()`);
      await settle();
      const target=await evaluate(`guruV194SelectedProduct(state)?.id==='${project}-p0'?'${project}-p1':'${project}-p0'`);
      const productResult=await run('product',i,()=>measure(`
        window.navProductReady=0;
        const navStart=performance.now(),nav=document.getElementById('nowGuide');
        const label=guruV194Product(${JSON.stringify(target)},state).name;
        const watcher=new MutationObserver(()=>{
          if(!nav.querySelector('[data-now-area]')?.textContent.endsWith(label))return;
          if(!navProductReady)navProductReady=Math.round(performance.now()-navStart);
          watcher.disconnect();
        });
        watcher.observe(nav,{childList:true,subtree:true});
        const pick=document.querySelector('[data-gate-scope=product] [data-gate0-scope-product-select], [data-g4-product-pick-select], [data-gate0-scope-product-select]');
        if(!pick || pick.value===${JSON.stringify(target)})throw Error('product picker did not start at a different value');
        pick.value=${JSON.stringify(target)};pick.dispatchEvent(new Event('change',{bubbles:true}));
      `,`guruV194SelectedProduct(state)?.id===${JSON.stringify(target)}`));
      await waitFor('navProductReady>0');
      productResult.sidebarMs=await evaluate('navProductReady');
      await settle();
      await gate('gate-2');
      await settle();
      await run('switchGate',i,()=>gate('gate-4'));
    }
    const errors=await evaluate('smokeErrors');
    assert.deepEqual(errors,[]);
    console.log(JSON.stringify({build,products:count,samples}));
  }
  if(benchmark&&!navLatency){
    const samples={openGate3:[],switchGate:[],project:[],product:[],mount:[],unrelated:[],idle:[],edit:[]};
    for(let i=0;i<5;i++){
      const project=i%2?'cal-a':'cal-b';
      samples.project.push(await measure(`await openProject('${project}');`,`activeProjectId==='${project}' && activeView==='project'`));
      samples.openGate3.push(await gate('gate-4'));
      await evaluate(`(()=>{const s=document.querySelector('[data-gate-scope=product]');if(s&&!s.open)s.querySelector('summary')?.click();return true})()`);
      samples.product.push(await measure(`
        const pick=document.querySelector('[data-gate-scope=product] [data-gate0-scope-product-select], [data-g4-product-pick-select], [data-gate0-scope-product-select]');
        if(!pick)throw Error('missing product picker');
        pick.value='${project}-p1';pick.dispatchEvent(new Event('change',{bubbles:true}));
      `,`guruV194SelectedProduct(state)?.id==='${project}-p1'`));
      await gate('gate-2');
      samples.switchGate.push(await gate('gate-4'));
    }
    if(!embedded)await gate(hostGate);
    await evaluate(`(()=>{
      state.gate4Production.campaigns['ad-0']={campaignName:'Кампания',tool:'yandex_search',product:activeProjectId+'-p0',
        launchStatus:'launched',periodStart:g6CalendarClock().day,periodEnd:g6CalendarShift(g6CalendarClock().day,2)};
      return true;
    })()`);
    await evaluate(`g6CalendarSetView({scope:'all',date:g6CalendarClock().day,quarterSelected:true});true`);
    samples.mount.push(await measure(embedded?'g6CalendarEnsureMounted();g6CalendarChangeView({scope:"all"});':'g6CalendarChangeView({scope:"all"});','!!calRoot()'));
    if(embedded){
      await evaluate(`calRoot().closest('[data-g6-calendar-embedded]').scrollIntoView({block:'start'});true`);
      if(optimized)await waitFor('calRoot()?.g6Calendar.inRange');
    }
    for(let i=0;i<3;i++){
      samples.unrelated.push(await measure(embedded?`
        const button=document.createElement('button');document.querySelector('[data-gate-scope=company]').append(button);
        button.click();button.remove();await new Promise(r=>setTimeout(r,220));
      `:'await new Promise(r=>setTimeout(r,220));'));
      samples.idle.push(await measure(`g6CalendarSchedule();g6CalendarSchedule();`));
      if(embedded)samples.edit.push(await measure(`
        state.gate4Production.campaigns['ad-0'].periodEnd=g6CalendarShift(g6CalendarClock().day,${4+i});
        document.querySelector('[data-gate-scope=company]').dispatchEvent(new Event('change',{bubbles:true}));
        flashSaving({skipDerivedRefresh:true,skipProductSelectorRefresh:true});
      `,`calRoot().g6Calendar.grid.rows.some(r=>r.sourceCampaignKey==='ad-0'&&r.endDate===g6CalendarShift(g6CalendarClock().day,${4+i}))`));
    }
    console.log(JSON.stringify({build,products:count,samples,errors:await evaluate('smokeErrors')}));
  }
  const failureRace=()=>evaluate(`(async()=>{
      const id='cal-a-legacy', original=guruWorkspaceIdbWriteV1;
      await guruPersistStateFast({durable:true,cloud:false});
      window.calInjectFailure=true;window.calEntered=false;
      guruWorkspaceIdbWriteV1=async function(projectId,serialized,...args){
        if(!calInjectFailure||projectId!=='cal-a')return original(projectId,serialized,...args);
        calInjectFailure=false;calEntered=true;
        await new Promise(r=>window.calReleaseWrite=r);
        throw Error('synthetic IDB rejection');
      };
      g6CalendarAction(id,g6CalendarClock().day,g6CalendarEntries().find(r=>r.id===id).updatedAt,'task');
      for(let n=0;!calEntered&&n<200;n++)await new Promise(r=>setTimeout(r,10));
      if(!calEntered)throw Error('calendar durable write not reached');
      const hidden=!state.gate7Journal?.tasks?.some(t=>t.calendarEventId===id)&&!g6CalendarEntries().find(r=>r.id===id).taskId;
      const input=document.createElement('input');
      document.querySelector('[data-gate-scope=company]').append(input);
      input.dispatchEvent(new Event('input',{bubbles:true}));
      input.remove();
      state.gate4Production.campaigns['live-ad'].campaignName='Параллельная правка плана';
      const auto=guruQueueWorkspaceSave({quiet:true});
      calReleaseWrite();
      await auto;
      guruWorkspaceIdbWriteV1=original;
      const stored=await g6CalendarStored('cal-a');
      return {hidden,retry:g6CalendarUnconfirmed.has(state),plan:stored.gate4Production.campaigns['live-ad'].campaignName,
        events:stored.gate6Calendar.entries.length,link:stored.gate6Calendar.entries.find(r=>r.id===id).taskId||'',
        tasks:(stored.gate7Journal?.tasks||[]).filter(t=>t.calendarEventId===id).length};
    })()`);
  if(diagnose){
    await gate('gate-4');
    const setup=await evaluate(`(()=>{
      state.gate4Production.campaigns['live-ad']={campaignName:'Перед гонкой',tool:'yandex_search',product:'cal-a-p0',
        launchStatus:'launched',periodStart:g6CalendarClock().day};
      return true;
    })()`);
    assert(setup);
    console.log(JSON.stringify({build,failureRace:await failureRace()}));
  }
  if(browserMode){
    assert(embedded);
    const scopeProjection=await evaluate(`(()=>{
      const previousGate5=state.gate5, previousJournal=state.gate7Journal;
      const normalize=g6CalendarContentEntries, reads=[];
      const today=g6CalendarClock().day;
      try{
        const scopes=['','cal-a-p0','cal-a-p1'];
        state.gate5={campaignRegistry:scopes.map((productId,index)=>({
          id:'probe-campaign-'+index,directOptimizationCyclesV1:[{id:'probe-cycle-'+index,productId}]
        }))};
        state.gate7Journal={tasks:scopes.map((productId,index)=>({
          id:'probe-task-'+index,campaign_id:'probe-campaign-'+index,date:today,
          task:'Контроль '+index,status:'in_progress',directControlV1:{cycleId:'probe-cycle-'+index}
        }))};
        g6CalendarContentEntries=function(content,productId,...rest){
          reads.push(productId);
          return normalize(content,productId,...rest);
        };
        const full=g6CalendarSourceEntries(state);
        const result=[...scopes,'not-in-catalog'].map(owner=>{
          reads.length=0;
          const rows=g6CalendarSourceEntries(state,owner);
          const expected=full.filter(row=>owner?row.productIds?.includes(owner):!row.productIds?.length);
          return {owner,identical:JSON.stringify(rows)===JSON.stringify(expected),reads:[...reads],
            tasks:rows.filter(row=>row.taskId).map(row=>row.taskId),
            publication:rows.some(row=>row.sourcePublicationId==='company-pub')};
        });
        return result;
      }finally{
        g6CalendarContentEntries=normalize;
        state.gate5=previousGate5;
        state.gate7Journal=previousJournal;
      }
    })()`);
    assert.deepEqual(scopeProjection,[
      {owner:'',identical:true,reads:[''],tasks:['probe-task-0'],publication:true},
      {owner:'cal-a-p0',identical:true,reads:['cal-a-p0'],tasks:['probe-task-1'],publication:false},
      {owner:'cal-a-p1',identical:true,reads:['cal-a-p1'],tasks:['probe-task-2'],publication:false},
      {owner:'not-in-catalog',identical:true,reads:[],tasks:[],publication:false}
    ]);
    await gate('gate-4');
    const beforeMount=await evaluate('calRoot()===null');
    assert(beforeMount,'opening Gate 3 should not mount the calendar at the top');
    for(const id of ['cal-a-p1','cal-a-p0']){
      const switched=await evaluate(`(()=>{
        const product=guruV194Product(${JSON.stringify(id)},state);
        const picker=document.querySelector('[data-gate-scope=product] [data-gate0-scope-product-select], [data-g4-product-pick-select], [data-gate0-scope-product-select]');
        const full=renderGateNav;
        window.navSwitchCalls=0;
        renderGateNav=function(...args){
          if(!guruFastGateNavigation)navSwitchCalls++;
          return full.apply(this,args);
        };
        window.navRestore=()=>{renderGateNav=full};
        picker.value=product.id;
        picker.dispatchEvent(new Event('input',{bubbles:true}));
        picker.dispatchEvent(new Event('change',{bubbles:true}));
        const result={product:guruV194SelectedProduct(state).id,fullBeforePaint:navSwitchCalls};
        // A filter refresh on the next Gate must not cancel the full menu
        // refresh owed by the preceding product change.
        if(product.id==='cal-a-p1'){
          guruNavigateToGate('gate-5',{immediate:true});
          const filter=document.createElement('input');
          els.contentArea.append(filter);
          filter.dispatchEvent(new Event('change',{bubbles:true}));
          filter.remove();
        }
        return result;
      })()`);
      assert.deepEqual(switched,{product:id,fullBeforePaint:0});
      await waitFor(`navSwitchCalls>0&&document.querySelector('[data-now-area]')?.textContent.endsWith(guruV194Product(${JSON.stringify(id)},state).name)`);
      assert.equal(await evaluate('navRestore();navSwitchCalls'),1);
      const comparable=await evaluate(`(()=>{
        const read=()=>JSON.stringify({
          badges:[...document.querySelectorAll('#gateNav [data-gate-id] .small')].map(node=>node.textContent),
          progress:[...document.querySelectorAll('#nowGuide [data-now-count],#nowGuide [data-now-area],#nowGuide [data-now-status],#nowGuide [data-now-title],#nowGuide [data-now-position]')].map(node=>node.textContent)
        });
        const actual=read();
        nowGuideRegistryCache=null;
        nowGuideRegistryHistoryV1.delete(state);
        renderGateNav();
        return [actual,read()];
      })()`);
      assert.equal(comparable[0],comparable[1],'selection-only badges and Guide must equal the canonical full refresh');
      if(id==='cal-a-p1')await gate('gate-4');
    }
    const pendingSelection=await evaluate(`(()=>{
      const previousNav=renderGateNav;
      window.pendingPassportChoice=null;
      renderGateNav=function(options){
        if(!guruFastGateNavigation&&pendingPassportChoice===null)pendingPassportChoice=options?.recalculate!==false;
        return previousNav.apply(this,arguments);
      };
      window.pendingPassportRestore=()=>{renderGateNav=previousNav};
      if(!guruPassportWriteField('geography','Россия'))throw Error('passport fixture not edited');
      const picker=document.querySelector('[data-gate-scope=product] [data-gate0-scope-product-select], [data-g4-product-pick-select], [data-gate0-scope-product-select]');
      picker.value='cal-a-p1';
      picker.dispatchEvent(new Event('change',{bubbles:true}));
      return Boolean(_saveTimer);
    })()`);
    assert(pendingSelection,'Passport edit should still be pending before product paint');
    await waitFor(`pendingPassportChoice!==null && document.querySelector('[data-now-area]')?.textContent.endsWith('Позиция 1')`);
    assert.equal(await evaluate('pendingPassportRestore();pendingPassportChoice'),true);
    await evaluate(`(()=>{
      const picker=document.querySelector('[data-gate-scope=product] [data-gate0-scope-product-select], [data-g4-product-pick-select], [data-gate0-scope-product-select]');
      picker.value='cal-a-p0';picker.dispatchEvent(new Event('change',{bubbles:true}));return true;
    })()`);
    await waitFor(`document.querySelector('[data-now-area]')?.textContent.endsWith('Позиция 0') && !_saveTimer && !guruDerivedRefreshRequired`);
    await evaluate(`g6CalendarOpenSection();true`);
    await waitFor('calRoot()?.g6Calendar.inRange && document.activeElement?.id==="g6-calendar-implementation-title"');
    assert.equal(await evaluate(`Boolean(document.querySelector('[data-gate-id="gate-6"]'))`),false);
    const dry=await evaluate(`(async()=>{
      await guruQueueWorkspaceSave({quiet:true}); await calFrames();
      calReset();
      const p=calRoot();
      window.calUnsaved=p.querySelector('[data-g6-calendar-form=""] [name="title"]');
      calUnsaved.value='Локальный черновик';
      const button=document.createElement('button');document.querySelector('[data-gate-scope=company]').append(button);
      button.click(); button.remove();
      window.dispatchEvent(new Event('focus')); window.dispatchEvent(new Event('pageshow'));
      await new Promise(r=>setTimeout(r,240));
      return {projections:calStats.g6CalendarSourceEntries?.count||0,redraws:calStats.g6CalendarRefresh?.count||0};
    })()`);
    assert.deepEqual(dry,{projections:0,redraws:0});
    const changed=await evaluate(`(async()=>{
      const root=calRoot(),day=g6CalendarClock().day;
      const tomorrow=g6CalendarShift(day,1),owner='cal-a-p0';
      const product=g4ProductSmmStoreV523(owner,state).content;
      product.ideas.push({id:'live-idea',productId:owner,insight:'План продукта',scheduledDate:day,publicationId:'live-pub'});
      product.publications.push({id:'live-pub',productId:owner,sourceIdeaId:'live-idea',title:'Публикация продукта',date:day,status:'published'});
      state.gate4Production.campaigns['live-ad']={campaignName:'Кампания',tool:'yandex_search',product:owner,
        launchStatus:'launched',periodStart:day,periodEnd:tomorrow};
      g6CalendarChangeView({scope:'product',productId:owner,tool:'',date:day,range:'week',quarterSelected:true});
      const oldGrid=root.g6Calendar.grid;
      calReset();
      for(let i=0;i<3;i++)flashSaving({skipDerivedRefresh:true,skipProductSelectorRefresh:true});
      await new Promise(r=>setTimeout(r,270));
      const rows=root.g6Calendar.grid.rows;
      return {root:root===calRoot(),editor:root.contains(calUnsaved),draft:calUnsaved.value,grid:oldGrid!==root.g6Calendar.grid,
        projections:calStats.g6CalendarSourceEntries?.count||0,redraws:calStats.g6CalendarRefresh?.count||0,
        entries:rows.filter(r=>r.sourceCampaignKey==='live-ad'||r.sourceIdeaId==='live-idea').map(r=>[r.type,r.status]),
        company:rows.some(r=>r.title==='Публикация компании'),progress:root.querySelector('[data-g6-calendar-summary]').textContent};
    })()`);
    assert.deepEqual({...changed,progress:undefined},{root:true,editor:true,draft:'Локальный черновик',grid:true,projections:1,redraws:1,
      entries:[['campaign','working'],['content','done']],company:false,progress:undefined});
    assert.match(changed.progress,/выполнен 1 из/);

    const stageParity=await evaluate(`nowGuideWithReadPass(()=>{
      const view=g3ProductJourneySnapshot(guruV194Product('cal-a-p0',state));
      const pick=stages=>stages.map(stage=>[stage.key,stage.title,g3ProductJourneyStageStatus(stage)]);
      return JSON.stringify(pick(g3ProductJourneyStages(view)))===JSON.stringify(pick(g3ProductJourneyStages(view,{execution:false})));
    })`);
    assert(stageParity,'lightweight read changed a saved recommendation context');
    await evaluate(`(()=>{
      const idea={id:'company-direct',insight:'Правка из контент-плана',scheduledDate:g6CalendarShift(g6CalendarClock().day,1)};
      state.gate4SmmContentV299.ideas.push(idea);
      g6CalendarChangeView({scope:'company',tool:'',range:'week'});
      g4CompanyPromotionSave(idea);
      return true;
    })()`);
    await waitFor(`calRoot().g6Calendar.grid.rows.some(row=>row.sourceIdeaId==='company-direct')`);

    // Reproduce the race at the exact first calendar write, leaving the
    // normal asynchronous worker + IndexedDB path intact for the plan save.
    const fault=await failureRace();
    assert.deepEqual(fault,{hidden:true,retry:true,plan:'Параллельная правка плана',events:1,link:'',tasks:0});

    const saved=await evaluate(`(async()=>{
      const id='cal-a-legacy',original=guruWorkspaceIdbWriteV1;
      let intercept=true;window.calEntered=false;
      guruWorkspaceIdbWriteV1=async function(projectId,serialized,...args){
        if(intercept&&projectId==='cal-a'){intercept=false;calEntered=true;await new Promise(r=>window.calReleaseWrite=r);}
        return original(projectId,serialized,...args);
      };
      const retry=g6CalendarCommit(null);
      for(let n=0;!calEntered&&n<200;n++)await new Promise(r=>setTimeout(r,10));
      if(!calEntered)throw Error('calendar retry did not reach storage');
      const input=document.createElement('input');
      document.querySelector('[data-gate-scope=company]').append(input);
      input.dispatchEvent(new Event('input',{bubbles:true}));
      input.remove();
      state.gate4Production.campaigns['live-ad'].campaignName='Сохранено параллельно';
      state.calLegacySave='Сохранено через saveState';
      guruUserEditDispatchActive=false;
      saveState();
      const auto=guruQueueWorkspaceSave({quiet:true});
      calReleaseWrite();
      const results=await Promise.all([retry,auto]);
      guruWorkspaceIdbWriteV1=original;
      const stored=await g6CalendarStored('cal-a');
      const row=stored.gate6Calendar.entries.find(r=>r.id===id);
      const tasks=stored.gate7Journal.tasks.filter(t=>t.calendarEventId===id);
      return {results, legacySave:stored.calLegacySave,plan:stored.gate4Production.campaigns['live-ad'].campaignName,history:row.history.map(h=>h.id),
        count:tasks.length,task:tasks[0]?.id,link:row.taskId,product:tasks[0]?.product_id,
        decisions:stored.gate6Calendar.decisions.map(d=>d.key)};
    })()`);
    assert.deepEqual(saved.results,[true,true]);
    assert.equal(saved.plan,'Сохранено параллельно');
    assert.equal(saved.legacySave,'Сохранено через saveState');
    assert.equal(saved.history[0],'old-history');
    assert.equal(saved.history.length,2);
    assert.deepEqual(saved.decisions,['old-decision']);
    assert.equal(saved.count,1);
    assert.equal(saved.task,saved.link);
    assert.equal(saved.product,'cal-a-p0');

    await gate('gate-2');
    await evaluate(`(()=>{const event=g6CalendarEntries().find(row=>row.id==='cal-a-legacy');
      nowGuideOpen({kind:'calendar',gateId:'gate-6',id:event.id+'@'+event.date,eventId:event.id,date:event.date,scope:'product',
        productId:'cal-a-p0',title:event.title});return true;})()`);
    await waitFor(`guruRenderedGateId==="gate-4" && !!calRoot()?.querySelector('[data-g6-calendar-event="cal-a-legacy"][open]')`);
    assert.equal(await evaluate('calRoot().contains(calUnsaved) && calUnsaved.value==="Локальный черновик"'),true);
    await evaluate(`g6CalendarChangeView({scope:'company',tool:'',range:'week'});true`);
    const scope=await evaluate(`calRoot().g6Calendar.grid.rows.filter(r=>r.sourceIdeaId==='company-idea'||r.sourceIdeaId==='live-idea').map(r=>r.title)`);
    assert.deepEqual(scope,['Публикация компании']);
    await evaluate(`g6CalendarChangeView({scope:'product',productId:'cal-a-p0',tool:'yandex_search',range:'month'});true`);
    await evaluate('guruQueueWorkspaceSave({quiet:true})');
    const token=await evaluate('calendarDocToken');
    await page.call('Page.reload',{ignoreCache:true});
    await waitFor('document.readyState==="complete" && typeof calendarDocToken==="string" && calendarDocToken!=='+JSON.stringify(token)+' && typeof g6CalendarEntries==="function"');
    await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
    const restored=await evaluate(`(async()=>{
      rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();
      await openProject('cal-a');
      const stored=await g6CalendarStored('cal-a'),row=stored.gate6Calendar.entries.find(r=>r.id==='cal-a-legacy');
      const view=g6CalendarView('cal-a');
      return {task:row.taskId,history:row.history.map(h=>h.id),pendingTasks:stored.gate7Journal.tasks.filter(t=>t.calendarEventId===row.id).length,
        plan:Object.values(stored.gate4Production.campaigns).find(row=>row.campaignName==='Сохранено параллельно')?.campaignName,filter:[view.scope,view.productId,view.tool,view.range],
        product:g6CalendarSourceEntries(state).filter(r=>r.sourceIdeaId==='live-idea').length,errors:smokeErrors};
    })()`);
    assert.deepEqual(restored,{task:saved.task,history:saved.history,pendingTasks:1,plan:saved.plan,
      filter:['product','cal-a-p0','yandex_search','month'],product:1,errors:[]});
    // Two writers on the same origin: let the initial event commit succeed,
    // then insert a foreign revision before the deferred plan compare-and-put.
    await evaluate('guruNavigateToGate("gate-4",{immediate:true});true');
    await waitFor('guruRenderedGateId==="gate-4"');
    const foreign=await evaluate(`(async()=>{
      const id='cal-a-legacy', original=guruWorkspaceIdbWriteV1;
      await guruPersistStateFast({durable:true,cloud:false});
      let writes=0;window.calEntered=false;
      guruWorkspaceIdbWriteV1=async function(projectId,serialized,...args){
        if(projectId!=='cal-a')return original(projectId,serialized,...args);
        writes++;
        if(writes===1){
          calEntered=true;
          await new Promise(r=>window.calReleaseWrite=r);
        }
        if(writes===2){
          const rival=await g6CalendarStored(projectId);
          rival._guruTabId='other-synthetic-tab';
          rival.updatedAt=new Date(Date.now()+1000).toISOString();
          rival.calForeign='Сохранено в другой вкладке';
          await original(projectId,JSON.stringify(rival));
        }
        return original(projectId,serialized,...args);
      };
      g6CalendarAction(id,g6CalendarClock().day,g6CalendarEntries().find(r=>r.id===id).updatedAt,'working');
      for(let n=0;!calEntered&&n<200;n++)await new Promise(r=>setTimeout(r,10));
      if(!calEntered)throw Error('calendar durable write not reached');
      const originalWorkspace=state;
      state.calParallel='Локальная правка после открытия';
      const auto=guruQueueWorkspaceSave({quiet:true});
      const reopen=openProject('cal-a');
      calReleaseWrite();
      const results=await Promise.all([auto,reopen]);
      const oldSave=await guruQueueWorkspaceSave({workspace:originalWorkspace,projectId:'cal-a'});
      guruWorkspaceIdbWriteV1=original;
      const persisted=await g6CalendarStored('cal-a'),event=persisted.gate6Calendar.entries.find(row=>row.id===id);
      return {results,oldSave,foreign:persisted.calForeign,stale:persisted.calParallel||'',status:event.status,link:event.taskId,
        reloaded:state!==originalWorkspace&&state.calForeign===persisted.calForeign};
    })()`);
    assert.deepEqual(foreign,{results:[false,true],oldSave:false,foreign:'Сохранено в другой вкладке',stale:'',
      status:'working',link:saved.task,reloaded:true});
    await evaluate('guruNavigateToGate("gate-4",{immediate:true});true');
    await waitFor('guruRenderedGateId==="gate-4"');
    const sameBase=await evaluate(`(async()=>{
      const key=WORKSPACE_IDB_MARKER_PREFIX+'cal-a';
      const signal=new StorageEvent('storage',{key,newValue:localStorage.getItem(key)});
      window.dispatchEvent(signal);
      return g6CalendarCommit(calendar=>{calendar.entries[0].details='Дополнение к уже прочитанной версии';return true;});
    })()`);
    assert(sameBase,'a late marker for already loaded bytes must not block editing');
    const staleBase=await evaluate(`(async()=>{
      await guruQueueWorkspaceSave({quiet:true});
      const newer=await g6CalendarStored('cal-a');
      newer._guruTabId='another-tab-with-older-stamp';
      newer.updatedAt=new Date(Date.now()-1000).toISOString();
      newer.calForeign='Чужая версия со старой отметкой';
      await guruWorkspaceIdbWriteV1('cal-a',JSON.stringify(newer));
      const worker=guruWorkspaceSaveWorker, send=worker.postMessage;
      let envelope;
      worker.postMessage=message=>{envelope=message;};
      state.calParallel='Локальный непроверенный снимок';
      const autosave=guruQueueWorkspaceSave({quiet:true});
      if(!envelope)throw Error('ordinary edit did not enter the save worker');
      const commit=await g6CalendarCommit(calendar=>{calendar.entries[0].title='Нельзя затереть';return true;});
      worker.postMessage=send;
      send.call(worker,envelope);
      const queued=await autosave;
      saveState();
      const verified=await g6CalendarStored('cal-a');
      return {commit,queued,foreign:verified.calForeign,title:verified.gate6Calendar.entries[0].title};
    })()`);
    assert.deepEqual(staleBase,{commit:false,queued:false,foreign:'Чужая версия со старой отметкой',title:'Сохранённое мероприятие cal-a'});
    console.log('PASS product/company scope, duplicate-free live plans, preserved draft, Navigator alias, overlapping, rejected and foreign IDB commits, filters, history and reload');
    if(new URL(appUrl).port==='3000')console.log('PASS working browser '+build);
  }
} finally {
  if(browserContextId)await browser.call('Target.disposeBrowserContext',{browserContextId}).catch(()=>{});
  page?.close();browser?.close();
}

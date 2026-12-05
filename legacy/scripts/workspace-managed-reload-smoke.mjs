// Production save/reload functions; synthetic memory/IndexedDB only.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import http from 'node:http';
const app=fs.readFileSync(process.env.GURU_RELOAD_SOURCE||new URL('../app.js',import.meta.url),'utf8');
const part=(a,b)=>{const start=app.indexOf(a),end=app.indexOf(b,start+1);assert(start>=0&&end>start,a);return app.slice(start,end)};
const fn=name=>{const start=app.indexOf(`\nfunction ${name}(`);return app.slice(start+1,app.indexOf('\n}',start+1)+2)};
const core=[part('const guruStorageWriteVersions =','function reportStorageFailure('),fn('saveState'),
  part('const __guruPrevSaveStateTabGuard = saveState;','// Другая вкладка сохранила данные'),
  part('function guruPrepareWorkspaceSave(','function guruCancelDerivedRefresh('),
  part('async function g6CalendarReadStored(', 'async function g6CalendarPersistUiPreferences('),
  part('async function guruCommitWorkspacePatch(', 'async function g6CalendarCommit(')].join('\n');
const setup=`var WORKSPACE_STORAGE_PREFIX='workspace:',WORKSPACE_IDB_MARKER_PREFIX='idb:';
var PLATFORM_VERSION='synthetic',GURU_TAB_ID='test-tab',state=null,activeProjectId=null,_guruTabDirty=false,_saveTimer=null;
var g6CalendarUnconfirmed=new WeakSet(),guruUiPreferenceInFlight=new Map(),guruUiPreferencePending=null,guruUiPreferenceTimer=null;
var els={saveStatus:{textContent:''},autosaveDot:{style:{}}};
function syncProjectPassportCard(){}function harvestKnownLinks(){}function recalculateAllStatuses(){}
function syncEvidenceTexts(){}function syncActiveProjectMeta(){}function guruStoredIsNewer(){return false}function guruAdoptStored(){}
function reportStorageFailure(){};
`;
const tick=async()=>{for(let i=0;i<30;i++)await Promise.resolve()};
function environment(big=false){
  const store=new Map(),pending=[],workerJobs=[];
  const ctx=vm.createContext({URL,Date,Promise,AbortSignal,setTimeout,clearTimeout,navigator:{},console:{error(){},warn(){}},
    guruWorkspaceDbV1:async()=>({}),
    document:{querySelector:()=>({src:'http://synthetic.invalid/app.js'})},
    window:{addEventListener(){}},location:{href:'http://synthetic.invalid/',reload(){ctx.reloads++}},reloads:0,
    localStorage:{getItem:k=>store.get(k)??null,setItem:(k,v)=>store.set(k,String(v)),removeItem:k=>store.delete(k)},
    guruWorkspaceIdbWriteV1:(id,serialized)=>new Promise(resolve=>pending.push(()=>{store.set('db:'+id,serialized);resolve(true)})),
    guruWorkspaceIdbReadV1:async id=>({serialized:store.get('db:'+id)})});
  vm.runInContext(setup+core,ctx);
  ctx.state={project:{id:'synthetic'},note:'old',padding:big?'x'.repeat(39000000):'',links:[{id:'link',from:'gate-0',to:'gate-8'}]};ctx.activeProjectId='synthetic';
  store.set((big?'db:':'workspace:')+'synthetic',JSON.stringify(ctx.state));
  if(big)vm.runInContext('guruWorkspaceIdbMode.add(activeProjectId)',ctx);
  return {ctx,store,pending,workerJobs,run:s=>vm.runInContext(s,ctx),edit(note){ctx.state.note=note;ctx._guruTabDirty=true;vm.runInContext('guruInvalidateQueuedWorkspaceSave("workspace:synthetic")',ctx)}};
}
let checks=0;const ok=(value,label)=>{assert(value,label);checks++;console.log('PASS '+label)};
if(!process.argv.includes('--serve')){
  const source=fs.readFileSync(new URL('../build-info.js',import.meta.url),'utf8');
  const server=fs.readFileSync(new URL('../local-dev-server.js',import.meta.url),'utf8');
  const make=(handler,{fallback=false}={})=>{
    const events={},calls={fetch:0,reload:0},loc={href:'http://synthetic.invalid/',reload:()=>calls.reload++};
    const win={addEventListener:(key,fn)=>events[key]=fn,setInterval:fn=>events.interval=fn};
    if(handler)win.guruReloadAfterSave=handler;
    const c=vm.createContext({URL,location:loc,window:win,decodeURIComponent,
      document:{currentScript:{src:'http://synthetic.invalid/build-info.js'},visibilityState:'visible',activeElement:null,querySelectorAll:()=>[],querySelector:()=>null,addEventListener:(key,fn)=>events[key]=fn},
      fetch:async url=>{calls.fetch++;return {ok:true,text:async()=>String(url).endsWith('/__build-id')?(fallback?'':calls.fetch===1?'old':'new'):'<script src="build-info.js?v=new"></script>'}}});
    vm.runInContext(source,c);return {events,calls,win};
  };
  const absent=make();await absent.events.focus();ok(absent.calls.reload===0,'build poll without a verified save handler preserves the page');
  let oldCalls=0;const legacy=make(()=>oldCalls++);await legacy.events.focus();ok(oldCalls===0,'build poll never invokes an unverified legacy handler');
  let refused=0;const denied=Object.assign(async()=>{refused++;return false},{requiresConfirmedCommit:true}),failure=make(denied);await failure.events.focus();ok(refused===1&&failure.calls.reload===0,'failed save approval cannot fall back to raw reload');
  let done,entered=0;const pending=Object.assign(()=>{entered++;return new Promise(r=>done=r)},{requiresConfirmedCommit:true}),wait=make(pending);const first=wait.events.focus();await tick();await wait.events.focus();ok(entered===1&&wait.calls.reload===0,'build poll awaits commit approval and coalesces repeated focus');done(false);await first;
  const html=make(null,{fallback:true});await html.events.focus();ok(html.calls.reload===0,'HTML-version fallback also refuses updates without verified handler');
  const current=source.match(/const displayVersion = "([^"]+)";/)[1],next='2.3.526+123456789abc';
  const manualEvents={};let manualNotice,manualFetches=0,manualSave=0,remote=current,finishSave;
  const manualWindow={addEventListener:(key,fn)=>manualEvents[key]=fn,setInterval:fn=>manualEvents.interval=fn,
    guruReloadAfterSave:Object.assign(()=>{manualSave++;return new Promise(resolve=>{finishSave=resolve});},{requiresConfirmedCommit:true})};
  let manualTimer, lastOptions;
  const initialHandler=manualWindow.guruReloadAfterSave;
  manualWindow.guruReloadAfterSave=Object.assign(options=>{lastOptions=options;return initialHandler(options);},{requiresConfirmedCommit:true});
  vm.runInNewContext(source,{URL,AbortSignal,AbortController,setTimeout:handler=>{manualTimer=handler;return 7;},clearTimeout(){},
    location:{href:'http://localhost:3000/'},window:manualWindow,
    document:{currentScript:{src:'http://localhost:3000/build-info.js?v='+encodeURIComponent(current)},
      querySelectorAll:()=>[{after:notice=>{manualNotice=notice}}],addEventListener:(key,fn)=>manualEvents[key]=fn,
      createElement:()=>({setAttribute(){},addEventListener:(key,fn)=>manualEvents[key]=fn,append(...children){this.children=children;}})},
    fetch:async(_url,options)=>{assert.equal(options.headers['X-GURU-Bundle-Startup'],'1');manualFetches++;return {ok:true,headers:{get:()=> 'files-only'},text:async()=>remote};}});
  await manualEvents.DOMContentLoaded();
  assert.equal(await manualWindow.guruLocalBundleReady,true);
  await manualEvents.focus();await manualEvents.interval();
  ok(!manualNotice&&manualFetches===3&&manualSave===0,'current manual build hides the action and checks version without saving');
  remote=next;await manualEvents.focus();
  const [message,,manualButton]=manualNotice.children;
  ok(!manualNotice.hidden&&manualButton.textContent==='Сохранить и обновить'&&manualSave===0,'different manual build offers an explicit update without saving');
  const manualRequest=manualEvents.click();await tick();
  ok(manualButton.disabled&&manualSave===1&&message.textContent.includes('Ожидаем'),'manual update waits for confirmed save with action disabled');
  finishSave(false);await manualRequest;
  ok(!manualButton.disabled&&message.textContent.includes('не подтверждено'),'failed save leaves manual update available for retry');
  const between=manualEvents.click();await tick();
  lastOptions.onFailure("save_conflict");finishSave(false);await between;
  ok(!manualButton.disabled&&message.textContent.includes('более новая версия'),'manual refusal reports the exact conflict and action');
  const stalled=manualEvents.click();await tick();
  manualTimer();await stalled;
  ok(!manualButton.disabled&&lastOptions.signal.aborted&&message.textContent.includes('вовремя'),'stalled save releases button and revokes permission for late reload');
  finishSave(true);await tick();
  const rejectionCount=manualSave;
  manualWindow.guruReloadAfterSave=Object.assign(async()=>{throw Error('test rejection');},{requiresConfirmedCommit:true});
  await manualEvents.click();
  ok(!manualButton.disabled&&message.textContent.includes('не подтверждено'),'unexpected rejection cannot leave the action disabled');
  remote=current;await manualEvents.click();
  ok(manualNotice.hidden&&manualSave===rejectionCount,'revalidation hides a withdrawn build without another save');
  const start=server.indexOf('  const reload = () => {',server.indexOf('const liveReloadScript ='));const end=server.indexOf('\n  };',start)+5;
  assert(start>0&&end>start);const trigger=server.slice(start,end)+';reload();';let raw=0,unsafe=0;
  vm.runInNewContext(trigger,{window:{guruReloadAfterSave:()=>unsafe++,location:{reload:()=>raw++}}});
  ok(raw===0&&unsafe===0,'SSE reconnect/reload refuses legacy and has no unconditional fallback');
  const tasks=[],clicks=[],saved=new Map();let legacyCalls=0,verifiedCalls=0;
  const gateWindow={GURU_BUILD_INFO:{version:'new'},guruReloadAfterSave:()=>legacyCalls++};
  const gateContext=vm.createContext({window:gateWindow,GURU_APP_ASSET_VERSION:'old',Promise,
    console:{error(){}},guruGateLabel:()=> 'Gate4',els:{contentArea:{innerHTML:''}},
    sessionStorage:{getItem:k=>saved.get(k)??null,setItem:(k,v)=>saved.set(k,v),removeItem:k=>saved.delete(k)},
    setTimeout:(run,ms)=>tasks.push({run,ms}),document:{addEventListener:(_type,run)=>clicks.push(run)}});
  const gateFn=fn('g4RendererReadyV525');vm.runInContext(gateFn+';g4RendererReadyV525();',gateContext);
  tasks.shift().run();await tick();ok(legacyCalls===0&&tasks[0]?.ms===30000,'Gate4 bundle recovery refuses legacy and retains deferred retry');
  gateWindow.guruReloadAfterSave=Object.assign(async()=>{verifiedCalls++;return false},{requiresConfirmedCommit:true});
  tasks.shift().run();await tick();assert.equal(verifiedCalls,1);assert.equal(tasks[0]?.ms,30000);
  gateWindow.guruReloadAfterSave=Object.assign(async()=>{verifiedCalls++;return true},{requiresConfirmedCommit:true});
  tasks.shift().run();await tick();ok(verifiedCalls===2&&tasks.length===0,'Gate4 deferred recovery proceeds only after successful save approval');
  const gateStart=app.indexOf('function g4RendererReadyV525('),buttonStart=app.indexOf('document.addEventListener("click", (event) => {',gateStart),buttonEnd=app.indexOf('\n});',buttonStart)+4;
  vm.runInContext(app.slice(buttonStart,buttonEnd),gateContext);
  gateWindow.guruReloadAfterSave=()=>legacyCalls++;clicks[0]({target:{closest:()=>true}});assert.equal(legacyCalls,0);
  gateWindow.guruReloadAfterSave=Object.assign(()=>{verifiedCalls++;return false},{requiresConfirmedCommit:true});clicks[0]({target:{closest:()=>true}});
  ok(verifiedCalls===3,'Gate4 reload button also goes through the confirmed-commit contract');
  ok((app.match(/location\.reload\(\)/g)||[]).length===1,'only the confirmed-commit implementation contains a raw reload');
  if(process.argv.includes('--poll-only')||process.env.GURU_RELOAD_POLL_ONLY==='1'){
    console.log(`${checks} PASS, 0 FAIL`);process.exit(0);
  }
}
if(!process.argv.includes('--serve')){
  const e=environment(true);e.edit('last');
  e.ctx.guruWorkspaceIdbWriteV1=async()=>{throw Error('synthetic disk failure')};
  await e.run('window.guruReloadAfterSave()');
  ok(e.ctx.reloads===0&&e.ctx._guruTabDirty,'failed persistence never reloads or marks data saved');
  const large=environment(true);large.edit('last');
  const p=large.run('window.guruReloadAfterSave()');await tick();
  ok(large.ctx.reloads===0&&large.pending.length>0,'39-million-character pending transaction defers reload');
  while(large.pending.length){large.pending.shift()();await tick()}
  await p;
  ok(large.ctx.reloads===1&&JSON.parse(large.store.get('db:synthetic')).note==='last','reload occurs only after confirmed latest large commit');
  const newer=environment(true);newer.edit('first');const first=newer.run('window.guruReloadAfterSave()');await tick();
  newer.edit('newest');
  while(newer.pending.length){newer.pending.shift()();await tick()}
  await first;
  ok(newer.ctx.reloads===0&&newer.ctx._guruTabDirty,'edit during transaction invalidates reload approval');
  const retry=newer.run('window.guruReloadAfterSave()');await tick();while(newer.pending.length){newer.pending.shift()();await tick()}await retry;
  ok(newer.ctx.reloads===1&&JSON.parse(newer.store.get('db:synthetic')).note==='newest','later automatic invocation saves newest edit before reload');
  const changed=environment(true);changed.edit('first');const old=changed.run('window.guruReloadAfterSave()');await tick();
  changed.ctx.state={project:{id:'other'},note:'foreign'};changed.ctx.activeProjectId='other';
  while(changed.pending.length){changed.pending.shift()();await tick()}await old;
  ok(changed.ctx.reloads===0&&!changed.store.has('db:other'),'project switch cancels approval without overwriting another project');
  const jobs=environment();
  jobs.ctx.Worker=class{constructor(){this.listeners={}}addEventListener(k,fn){this.listeners[k]=fn}postMessage(data){jobs.workerJobs.push(()=>this.listeners.message({data:{id:data.id,serialized:JSON.stringify(data.workspace)}}))}};
  jobs.edit('worker-last');const worker=jobs.run('window.guruReloadAfterSave()');await tick();
  ok(jobs.workerJobs.length===1&&jobs.ctx.reloads===0,'reload waits for the serialization Worker job, not just IndexedDB');
  jobs.workerJobs.shift()();await worker;
  ok(jobs.ctx.reloads===1&&JSON.parse(jobs.store.get('workspace:synthetic')).note==='worker-last','Worker completion keeps existing storage format and latest values');
  const focused=environment();focused.ctx.window.GuruInputStability={isEditing:()=>true};focused.edit('typing');await focused.run('window.guruReloadAfterSave()');
  ok(focused.ctx.reloads===0&&focused.ctx._guruTabDirty,'active editor defers update without replacing user state');
  const stranded=environment();
  stranded.ctx.Worker=class{constructor(){this.handlers={}}addEventListener(k,fn){this.handlers[k]=fn}
    postMessage(data){stranded.workerJobs.push(()=>this.handlers.message({data:{id:data.id,serialized:JSON.stringify(data.workspace)}}))}};
  stranded.edit('retain after sync failure');
  const saving=stranded.run('guruQueueWorkspaceSave({quiet:true})');
  const normalRead=stranded.ctx.localStorage.getItem;
  stranded.ctx.localStorage.getItem=()=>{throw Object.assign(Error('forbidden on Worker reply'),{name:'SecurityError'});};
  stranded.workerJobs.shift()();
  ok(await saving===false&&stranded.run('guruWorkspaceSaveJobs.size')===0&&stranded.ctx._guruTabDirty,
    'synchronous storage failure on Worker reply settles the write and retains the unsaved edit');
  stranded.ctx.localStorage.getItem=normalRead;
  const manual=(e,signal)=>{e.ctx.manual={kind:'manual',signal,onFailure:code=>{e.reason=code;},confirmBuild:async()=>true};
    e.run('g6CalendarWorkspaceBasis.set(state,localStorage.getItem("workspace:synthetic"))');};
  const guarded=environment();manual(guarded);guarded.edit('my pending edit');
  const foreign=JSON.stringify({...guarded.ctx.state,note:'newer edit in second tab',updatedAt:'2099-01-01',_guruTabId:'other-tab'});
  guarded.store.set('workspace:synthetic',foreign);
  guarded.run('guruUiPreferencePending={workspace:state,projectId:activeProjectId,gateId:"gate-2"};_saveTimer=setTimeout(()=>{},5000)');
  assert.equal(await guarded.run('window.guruReloadAfterSave(manual)'),false);
  ok(guarded.reason==='save_conflict'&&guarded.ctx.reloads===0&&guarded.ctx.state.note==='my pending edit'&&guarded.store.get('workspace:synthetic')===foreign&&guarded.run('guruUiPreferencePending.workspace===state&&_saveTimer===null'),
    'manual update detects a changed durable base and preserves current and foreign edits');
  const unreadable=environment(),cancelRead=new AbortController();
  manual(unreadable,cancelRead.signal);
  unreadable.ctx.g6CalendarReadStored=()=>new Promise(()=>{});
  const unreadableJob=unreadable.run('window.guruReloadAfterSave(manual)');await tick();cancelRead.abort();
  assert.equal(await unreadableJob,false);
  ok(unreadable.reason==='save_timeout'&&!unreadable.run('guruReloadAfterSavePending')&&unreadable.ctx.reloads===0,
    'timed-out read releases the update guard and never navigates');
  const blockedIdb=environment(true);blockedIdb.ctx.manual={kind:'manual',onFailure:code=>{blockedIdb.reason=code;}};
  blockedIdb.ctx.guruWorkspaceIdbReadV1=async()=>{throw Error('blocked DB test')};
  assert.equal(await blockedIdb.run('window.guruReloadAfterSave(manual)'),false);
  ok(blockedIdb.reason==='save_idb_unavailable'&&blockedIdb.ctx.reloads===0,'unavailable IndexedDB is diagnosed without writing');
  const timed=environment(true),cancel=new AbortController();
  timed.ctx.manual={kind:'manual',signal:cancel.signal,onFailure:code=>{timed.reason=code;}};
  timed.edit('latest before timeout');
  const manualPending=timed.run('window.guruReloadAfterSave(manual)');await tick();
  assert(timed.pending.length>0);
  cancel.abort();
  while(timed.pending.length){timed.pending.shift()();await tick()}
  assert.equal(await manualPending,false);
  ok(timed.reason==='save_timeout'&&timed.ctx.reloads===0&&JSON.parse(timed.store.get('db:synthetic')).note==='latest before timeout',
    'late durable finish may save the edit but cannot reload an expired update request');
  const interrupted=environment();manual(interrupted);
  let allowInitialRead, firstRead=true;
  const readStored=interrupted.ctx.g6CalendarReadStored, commitManual=interrupted.ctx.guruCommitWorkspacePatch;
  interrupted.ctx.g6CalendarReadStored=(...args)=>{
    if(!firstRead)return readStored(...args);
    firstRead=false;return new Promise(resolve=>{allowInitialRead=()=>resolve(readStored(...args));});
  };
  interrupted.ctx.guruCommitWorkspacePatch=async(...args)=>{
    interrupted.ctx.guruCommitWorkspacePatch=commitManual;
    return false;
  };
  const failedInitial=interrupted.run('window.guruReloadAfterSave(manual)');await tick();
  interrupted.edit('edit during initial read');
  interrupted.run('_saveTimer=setTimeout(()=>{},5000)');
  allowInitialRead();
  assert.equal(await failedInitial,false);
  for(let i=0;i<60&&JSON.parse(interrupted.store.get('workspace:synthetic')).note!=='edit during initial read';i++)
    await new Promise(resolve=>setTimeout(resolve,20));
  ok(interrupted.ctx.reloads===0&&JSON.parse(interrupted.store.get('workspace:synthetic')).note==='edit during initial read',
    'an edit made during initial read resumes guarded autosave after the first write fails, with no navigation');
  const success=environment();manual(success);success.edit('confirmed browser edit');
  assert.equal(await success.run('window.guruReloadAfterSave(manual)'),true);
  ok(success.ctx.reloads===1&&JSON.parse(success.store.get('workspace:synthetic')).note==='confirmed browser edit',
    'manual update writes and reads back the latest snapshot before its normal reload');

  console.log(`${checks} PASS, 0 FAIL`);
}else{
  const idb=fs.readFileSync(new URL('../workspace-idb.js',import.meta.url),'utf8');
  const worker=fs.readFileSync(new URL('../workspace-save-worker.js',import.meta.url),'utf8');
  const html=`<!doctype html><meta charset="utf-8"><title>GURU synthetic managed update</title><input id="synthetic"><script>${idb}\n${setup}\n${core}
window.ready=true;window.addEventListener('beforeunload',()=>localStorage.setItem('reload-observed',state?.note||'launcher'));
<\/script>`;
  const server=http.createServer((req,res)=>{res.setHeader('Cache-Control','no-store');res.setHeader('Content-Type',req.url==='/workspace-save-worker.js'?'text/javascript':'text/html; charset=utf-8');res.end(req.url==='/workspace-save-worker.js'?worker:html)});
  server.listen(0,'127.0.0.1',()=>console.log(JSON.stringify({origin:`http://127.0.0.1:${server.address().port}/`,fixture:'production save core, synthetic only'})));
}

if(process.env.GURU_MANAGED_RELOAD_BROWSER==="1"&&process.argv[1]?.endsWith("/workspace-managed-reload-smoke.mjs")&&!process.argv.includes("--serve")){
  const appUrl=new URL(process.env.GURU_APP_URL||"http://localhost:3000/");
  const browserPort=process.env.GURU_CHROME_DEBUG_PORT;
  assert(browserPort,"an isolated Chrome endpoint is required");
  const info=await fetch(new URL("/__build-id",appUrl),{headers:{"X-GURU-Bundle-Startup":"1"}});
  assert.equal(info.headers.get("X-GURU-Apply-Mode"),"files-only");
  const installed=(await info.text()).trim();
  assert.match(installed,/^\d+\.\d+\.\d+\+[a-f0-9]{12}$/);
  const old=installed.replace(/[a-f0-9]{12}$/,value=>value==="765432101234"?"123450123450":"765432101234");
  class CDP {
    constructor(url){
      this.socket=new WebSocket(url);this.id=0;this.pending=new Map();this.events=new Map();
      this.open=new Promise((yes,no)=>{this.socket.addEventListener("open",yes,{once:true});this.socket.addEventListener("error",no,{once:true});});
      this.socket.addEventListener("message",event=>{
        const msg=JSON.parse(event.data),job=this.pending.get(msg.id);
        if(!job){this.events.get(msg.method)?.(msg.params);return;}
        this.pending.delete(msg.id);clearTimeout(job.timer);
        if(msg.error)job.no(Error(msg.error.message));else job.yes(msg.result);
      });
    }
    async call(method,params={}){
      await this.open;const id=++this.id;
      return new Promise((yes,no)=>{
        const timer=setTimeout(()=>{this.pending.delete(id);no(Error("CDP timeout "+method));},25000);
        this.pending.set(id,{yes,no,timer});this.socket.send(JSON.stringify({id,method,params}));
      });
    }
    close(){this.socket.close();}
  }
  const debug="http://127.0.0.1:"+browserPort;
  const browser=new CDP((await(await fetch(debug+"/json/version")).json()).webSocketDebuggerUrl);
  const scope=(await browser.call("Target.createBrowserContext")).browserContextId;
  let page;
  const sleep=ms=>new Promise(resolve=>setTimeout(resolve,ms));
  try{
    const targetId=(await browser.call("Target.createTarget",{url:"about:blank",browserContextId:scope})).targetId;
    const tabs=await(await fetch(debug+"/json")).json();
    page=new CDP(tabs.find(tab=>tab.id===targetId).webSocketDebuggerUrl);
    const evaluate=async expression=>{
      const result=await page.call("Runtime.evaluate",{expression,awaitPromise:true,returnByValue:true});
      if(result.exceptionDetails)throw Error(result.exceptionDetails.exception?.description||result.exceptionDetails.text);
      return result.result.value;
    };
    const until=async (expr,limit=12000)=>{
      for(let elapsed=0;elapsed<limit;elapsed+=70){
        try{if(await evaluate(expr))return;}catch(error){if(!/context|not defined/i.test(error.message))throw error;}
        await sleep(70);
      }
      throw Error("Browser timeout: "+expr);
    };
    await page.call("Page.enable");
    let unexpectedDialog=false;
    page.events.set("Page.javascriptDialogOpening",()=>{
      unexpectedDialog=true;void page.call("Page.handleJavaScriptDialog",{accept:true}).catch(()=>{});
    });
    await page.call("Page.bringToFront");
    await page.call("Emulation.setDeviceMetricsOverride",{width:1400,height:950,deviceScaleFactor:1,mobile:false});
    // Only the first isolated document gets a stamped old version label.
    // The second load uses the verified, real HTTP bundle without stubs.
    let intercepted=false, interceptError;
    page.events.set("Fetch.requestPaused",request=>{void(async()=>{
      try{
        const id=request.requestId;
        const payload=await page.call("Fetch.getResponseBody",{requestId:id});
        const text=Buffer.from(payload.body,payload.base64Encoded?"base64":"utf8").toString();
        const original=text.match(/const displayVersion = "([^"]+)";/)?.[1];
        assert.equal(original,installed);
        const oldScript=text.replace(/const displayVersion = "[^"]+";/,'const displayVersion = "'+old+'";')
          .replace('const htmlVersion = scriptUrl.searchParams.get("v");','const htmlVersion = displayVersion;');
        await page.call("Fetch.fulfillRequest",{requestId:id,responseCode:200,responseHeaders:[{name:"Content-Type",value:"text/javascript; charset=utf-8"}],
          body:Buffer.from(oldScript).toString("base64")});
        intercepted=true;
      }catch(error){interceptError=error;await page.call("Fetch.continueRequest",{requestId:request.requestId}).catch(()=>{});}
    })();});
    await page.call("Fetch.enable",{patterns:[{urlPattern:appUrl.origin+"/build-info.js*",requestStage:"Response"}]});
    const init=await page.call("Page.addScriptToEvaluateOnNewDocument",{source:`(()=>{
      window.manualUpdateDocument=crypto.randomUUID();
      const native=window.fetch.bind(window);
      window.fetch=async (url,options)=>{
        const value=new URL(typeof url==="string"?url:url?.url||String(url),location.href);
        if(value.pathname==="/__build-id"&&!window.manualUpdateOffered)
          return new Response(${JSON.stringify(old)},{headers:{"X-GURU-Apply-Mode":"files-only"}});
        if(value.pathname==="/api/yandex-callback")
          return new Response(JSON.stringify({ok:false,error:"authorization_required"}),{status:400,headers:{"Content-Type":"application/json"}});
        return native(url,options);
      };
    })()`});
    console.log("Browser: loading isolated old document");
    await page.call("Page.navigate",{url:appUrl.href});
    await until(`document.readyState==="complete"&&window.GURU_BUILD_INFO?.version===${JSON.stringify(old)}`);
    console.log("Browser: initial version loaded");
    if(interceptError)throw interceptError;
    assert.equal(intercepted,true);
    await evaluate("Promise.resolve(window.guruLocalBundleReady)");
    console.log("Browser: application bundle ready");
    const id="synthetic-save-update-controlled";
    const before=await evaluate(`(async()=>{
      rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();
      const projectId=${JSON.stringify(id)}, meta={id:projectId,name:"Синтетическое сохранение",createdAt:"2026-12-01T22:00:00Z"};
      projects=[meta];saveProjects();
      activeProjectId=projectId;state=createFreshWorkspace(meta);
      activeView="project";els.launcher.hidden=true;els.appShell.hidden=false;renderProject();
      state.project.manualUpdateTest="confirmed old";
      const bytes=JSON.stringify(state);
      await guruWorkspaceIdbWriteV1(projectId,bytes);
      guruWorkspaceIdbMode.add(projectId);
      localStorage.setItem(WORKSPACE_IDB_MARKER_PREFIX+projectId,"synthetic");
      g6CalendarWorkspaceBasis.set(state,bytes);
      if(_saveTimer){clearTimeout(_saveTimer);_saveTimer=null;}
      _guruTabDirty=false;
      window.manualUpdateOffered=true;
      window.dispatchEvent(new Event("focus"));
      return window.manualUpdateDocument;
    })()`);
    const selection=`[...document.querySelectorAll("[data-guru-safe-update]")].find(node=>node.getClientRects().length)`;
    console.log("Browser: waiting for the visible action");
    await until(`Boolean(${selection})`);
    const physicalClick=async()=>{
      const point=await evaluate(`(()=>{const node=(${selection});node.scrollIntoView({block:"center"});
        const r=node.getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2};})()`);
      for(const type of ["mousePressed","mouseReleased"])
        await page.call("Input.dispatchMouseEvent",{type,...point,button:"left",clickCount:1});
    };
    await evaluate(`(()=>{
      const realWrite=guruWorkspaceIdbWriteV1;
      window.syntheticMode="fail";
      guruWorkspaceIdbWriteV1=(...args)=>window.syntheticMode==="work"?realWrite(...args):new Promise((yes,no)=>{
        window.rejectSyntheticWrite=()=>no(new DOMException("Synthetic test only","QuotaExceededError"));
      });
      state.project.manualUpdateTest="latest pending edit";
      _guruTabDirty=true;
      return true;
    })()`);
    console.log("Browser: clicking update with the injected write refusal");
    await physicalClick();
    await until(`typeof window.rejectSyntheticWrite==="function"&&(${selection}).disabled`);
    assert.equal(await evaluate("window.manualUpdateDocument"),before);
    await evaluate("window.rejectSyntheticWrite();true");
    await until(`!(${selection}).disabled&&(${selection}).parentElement.textContent.includes("нехватки места")`);
    const rejected=await evaluate(`(async()=>{
      const id=${JSON.stringify(id)}, entry=await guruWorkspaceIdbReadV1(id);
      return [window.manualUpdateDocument,JSON.parse(entry.serialized).project.manualUpdateTest,state.project.manualUpdateTest,_guruTabDirty];
    })()`);
    assert.deepEqual(rejected,[before,"confirmed old","latest pending edit",true]);
    assert.equal(unexpectedDialog,false,"inline failure must not block the document with a native alert");
    console.log("Browser: refused write preserved both snapshots");
    // The current document still owns the click. No CDP reload is used.
    await page.call("Fetch.disable");
    await page.call("Page.removeScriptToEvaluateOnNewDocument",{identifier:init.identifier});
    await evaluate('window.syntheticMode="work";true');
    await physicalClick();
    console.log("Browser: waiting for HTTP build after retry");
    await until(`document.readyState==="complete"&&window.GURU_BUILD_INFO?.version===${JSON.stringify(installed)}`);
    await evaluate("Promise.resolve(window.guruLocalBundleReady)");
    assert.equal(await evaluate(`(async()=>{
      const entry=await guruWorkspaceIdbReadV1(${JSON.stringify(id)});
      return JSON.parse(entry.serialized).project.manualUpdateTest;
    })()`),"latest pending edit");
    console.log("PASS browser real pointer: pending IndexedDB, quota guidance, retry, durable readback and HTTP build transition");
    if(appUrl.port==="3000")console.log("PASS working browser "+await evaluate("GURU_BUILD_INFO.version"));
  }finally{page?.close();await browser.call("Target.disposeBrowserContext",{browserContextId:scope}).catch(()=>{});browser.close();}
}

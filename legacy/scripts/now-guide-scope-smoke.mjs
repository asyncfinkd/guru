import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
const navigationRun=process.env.GURU_NOW_NAVIGATION==='1';
const searchBrowser=process.env.GURU_NAV_SEARCH_BROWSER==='1';
const browserRun=searchBrowser||process.env.GURU_NOW_SCOPE_BROWSER==='1'||navigationRun;
const baseline=process.env.GURU_NOW_SCOPE_BASELINE==='1';
const browserPort=process.env.GURU_CHROME_DEBUG_PORT||'39582';
const appUrl=process.env.GURU_APP_URL||'http://localhost:36882/';
const wait=ms=>new Promise(r=>setTimeout(r,ms));
const source=fs.readFileSync('now-guide.js','utf8');
function extract(name,end){return source.slice(source.indexOf('function '+name+'('),source.indexOf('function '+end+'('));}
const context={state:{gates:[{id:'gate-0',cards:[]}],project:{catalogItemsV189:[{id:'p0',name:'Первый'},{id:'p1',name:'Второй'}],gate0ScopeUiV194:{selectedProductId:'p0'}},ui:{nowGuideV1:{scope:'product'}}}};
vm.createContext(context);
vm.runInContext(extract('nowGuideArea','nowGuideRemember')+extract('nowGuideItemOwner','nowGuideScopedRead')+extract('nowGuideCompletion','nowGuideBuildPath'),context);
assert.equal(context.nowGuideArea().productId,'p0');
context.state.project.gate0ScopeUiV194.selectedProductId='missing';assert.equal(context.nowGuideArea().productId,'');
for(const id of ['card-7','unknown'])assert.equal(context.nowGuideItemOwner({gateId:'gate-0',id,title:'Компания · Продукт'},'p0'),null);
assert.equal(context.nowGuideItemOwner({gateId:'gate-0',id:'card-2',title:'Компания'},'p0').productId,'p0');
assert.equal(context.nowGuideItemOwner({gateId:'gate-0',id:'card-1',title:'Продукт'},'p0').scope,'company');
assert.deepEqual(JSON.parse(JSON.stringify(context.nowGuideCompletion([]))),{total:0,done:0,percent:0});
assert.deepEqual(JSON.parse(JSON.stringify(context.nowGuideCompletion([{status:'ready'},{status:'not_required'},{status:'in_progress'},{status:'problem'}]))),{total:4,done:2,percent:50});
assert.equal(context.nowGuideCompletion([{status:'ready'},{status:'not_required'}]).percent,100);
// Deterministic navigation lifecycle: an already mounted scoped block must
// not rebuild the form, and an obsolete observer cannot cancel a later jump.
{
  const observers=[],timers=[],frames=[];
  const nav={state:{ui:{}},activeProjectId:'synthetic',activeView:'gate',activeGateId:'gate-0',guruRenderedGateId:'gate-0',
    nowGuideCancelNavigation:null,nowGuideNavigationTicket:0,nowGuideNavigationSnapshotActive:false,nowGuideNavigationSnapshot:null,
    nowGuideNavigationDispatchDepth:0,g6CalendarBrowseRevision:0,nowGuideProtectedGate:'',nowGuideGate1NavigationPending:false,nowGuideGate1PassiveCalculators:false,
    els:{searchInput:{value:''},statusFilter:{value:'all'},contentArea:{}},
    document:{getElementById:()=>({classList:{remove(){}}}),body:{style:{}}},
    nowGuideArea:()=>({key:'company'}),nowGuideFindNode:i=>i.id==='mounted'?{}:null,
    nowGuideReveal:i=>i.id==='mounted',guruNavigateToGate(){},g8PrepareSourceV3(){},guruInvalidateGateViewCache(){},g6CalendarOpenEvent(){},
    renderCount:0,renderGate(){nav.renderCount++},
    MutationObserver:class{constructor(callback){this.callback=callback;this.disconnected=false;observers.push(this)}observe(){}disconnect(){this.disconnected=true}},
    setTimeout:(fn,ms)=>{timers.push({fn,ms});return timers.length},clearTimeout(){},requestAnimationFrame:fn=>frames.push(fn)};
  vm.createContext(nav);vm.runInContext(extract('nowGuideInvalidateNavigation','nowGuideBindCalculatorEdits')+source.slice(source.indexOf('function nowGuideOpen('),source.indexOf('const nowGuidePreviousRenderGateNav')),nav);
  nav.nowGuideOpen({gateId:'gate-0',id:'mounted',kind:'card',scoped:true});
  assert.equal(nav.renderCount,0,'mounted scoped jump keeps the existing form');
  assert.equal(observers[0].disconnected,true,'successful jump releases observer');
  assert.equal(nav.nowGuideCancelNavigation,null);
  assert.deepEqual(timers.map(t=>t.ms),[15000],'only a release deadline, no timed polling');
  nav.nowGuideOpen({gateId:'gate-0',id:'absent-a',kind:'card'});
  nav.nowGuideOpen({gateId:'gate-0',id:'absent-b',kind:'card'});
  assert.equal(observers[1].disconnected,true,'new jump cancels previous observer');
  const latestCancel=nav.nowGuideCancelNavigation;observers[1].callback();
  assert.equal(nav.nowGuideCancelNavigation,latestCancel,'obsolete callback keeps latest request');
  assert.equal(nav.nowGuideNavigationSnapshotActive,true);
  nav.activeProjectId='another';observers[2].callback();
  assert.equal(nav.nowGuideCancelNavigation,null,'project change cancels pending jump');
  assert.equal(observers[2].disconnected,true);
  console.log('PASS local scoped navigation, observer release, no timed polling, rapid request and project cancellation');
}
console.log('PASS ID-based ownership, unknown retention, exact product, empty/completed and ready/not_required arithmetic');
// Distinguish an estimated plan from an approved limit, keep product and period scope,
 // and never turn a completed draft into permission to start delivery.
{
  const product = {id:"p",name:"Товар"}, goal = {}, unit = {}, metrika = {};
  const facts = {demand:{items:[],target:{gateId:"gate-0",kind:"gate0-scoped",productId:"p"}}};
  const sources = {facts, search:[]}, reports = [], plans=[];
  const ctx=vm.createContext({activeProjectId:"test",guruV194Product:id=>id==="p"?product:null,
    g5DirectBusinessGoal:()=>goal,g5DirectGoalSnapshot:value=>value,gate8ExactEconomicsV230:()=>unit,
    g8NumericV3:value=>({valid:Number.isFinite(parseFloat(value)),value:parseFloat(value)}),g8UnitItemIndexV3:()=>0,
    localStorage:{getItem:()=>null},GuruBrownCalculator:{storageKey:key=>key},uv130CalculatorKey:()=>"p",uv130GoalPlan:()=>null,g4MessageFacts:()=>facts,gsfV14SearchGroups:()=>sources,g2ypSource:()=>metrika,
    g2ypStepStatus:()=>metrika.status,normalizeAspectKey:id=>id,gate5CampaignProductIdV230:c=>c.product_id,g5DirectDateInZone:s=>s.slice(0,10),g5DirectApprovedPlan:()=>({}),g4spImportPlans:()=>plans,g4spStatus:()=>({key:"ready"}),g4spProposal:()=>({}),g5DirectProductItems:()=>reports});
  vm.runInContext(extract('nowGuideSearchCostStatus','nowGuideOpenSearchStep'),ctx);
  const checks={}, workspace={gate4SearchBuild:{p:{launchChecklistV406:checks}}};
  const action=()=>ctx.nowGuideSearchPosition(workspace,"p").action.target;
  assert(ctx.nowGuideSearchPosition(workspace,"missing").action.catalog);
  assert.equal(action().field,"metric");
  Object.assign(goal,{metric:"leads",target:20,start:"2026-12-05",end:"2026-12-18"});
  assert.equal(action().kind,"gate1-unit-calculator-v3");
  goal.allowedCost=300;unit.marginPercent=20;
  assert.equal(action().kind,"gate1-unit-calculator-v3");
  unit.item={steps:{adLimits:{source:"Расчёт",leadToSale:"50%"}}};delete goal.allowedCost;
  const model={pricing:{},business:{},budgets:[],materials:[],labor:[],product:{baseMaterials:[],work:[],extraMaterials:[]}};
  ctx.localStorage.getItem=()=>JSON.stringify(model);
  Object.assign(ctx.GuruBrownCalculator,{valid:()=>true,withGoalPlan:m=>m,calculate:()=>({base:model.product.baseMaterials,sale:{netProfit:600}}),currentIndividual:()=>[]});
  model.pricing.aiPlanBasis={actual:"Оценка"};assert.equal(action().kind,"gate1-unit-calculator-v3");
  delete model.pricing.aiPlanBasis;
  model.product.baseMaterials.push({id:"cloth",isArea:true,aiPlanBasis:{usage:"estimate",width:"estimate"}});
  assert.equal(action().calculatorFieldId,"baseMaterials:cloth:width");
  delete model.product.baseMaterials[0].aiPlanBasis.width;
  assert.equal(action().field,"allowedCost");
  goal.allowedCost=900;assert.equal(action().field,"allowedCost");
  goal.allowedCost=310;assert.equal(action().field,"allowedCost");
  goal.allowedCost=300;unit.allowedCpl=200;assert.equal(action().field,"allowedCost");
  goal.allowedCost=200;assert.equal(action().field,"budget");goal.budget=4000;
  assert.equal(action().kind,"gate0-scoped");facts.demand.items.push("запрос");
  assert.equal(action().serviceId,"product-landing");metrika.url="https://example.test/item";
  assert.equal(action().stepId,"goal");metrika.goal={goalId:"1"};
  assert.equal(action().serviceId,"product-lead");metrika.leadPassed=true;
  assert.equal(action().stepId,"conversion");metrika.status="ready";
  assert.equal(action().kind,"search-editor");sources.search.push({id:"g",headings:["текст"],texts:["текст"]});
  assert.equal(action().kind,"search-editor");sources.search[0].hasPhrases=true;
  assert.equal(action().kind,"gsf-search-check");checks["campaign:3"]=checks["campaign:4"]=true;
  workspace.gate5={campaignRegistry:[{id:"other",product_id:"q",evaluation:{tool:"yandex_search",confirmed:true,conversionKind:"lead"}}]};
  assert.equal(action().kind,"gsf-search-plan");
  const campaign={id:"draft",product_id:"p",evaluation:{tool:"yandex_search",confirmed:true,conversionKind:"lead"}};
  workspace.gate5.campaignRegistry.push(campaign);assert.equal(action().kind,"gsf-search-plan");
  campaign.evaluation.deliveryV1={status:"active",confirmedAt:goal.start};assert.equal(ctx.nowGuideSearchPosition(workspace,"p").steps.at(-1).followup.target.campaignId,"draft");
  campaign.evaluation.deliveryV1.confirmedAt="2026-10-10";assert.equal(ctx.nowGuideSearchPosition(workspace,"p").steps.at(-1).followup,null);
  workspace.gate5.yandexDirect={imports:[{directReportV1:{kind:"search"},evaluation:{confirmed:true}}]};
  reports.push({doc:{directReportV1:{kind:"search"},evaluation:{confirmed:true,conversionKind:"lead",conversionDefinition:"1"}},campaign:{id:"c"},snapshot:{periodStart:"2026-11-01",periodEnd:"2026-11-07"},facts:{impressions:4}});
  assert.equal(action().kind,"gsf-search-plan");Object.assign(reports[0].snapshot,{periodStart:goal.start,periodEnd:goal.end});
  reports[0].doc.evaluation.conversionKind="sale";assert.equal(action().kind,"gsf-search-plan");
  reports[0].doc.evaluation.conversionKind="lead";assert.equal(action().kind,"gsf-search-verdict");
  const last=ctx.nowGuideSearchPosition(workspace,"p");
  assert(last.action.last && last.action.ready && last.action.verdict.includes("вашего подтверждения"));
  assert.deepEqual([...new Set(Array.from(last.steps,s=>s.gateId))],["gate-0","gate-1","gate-2","gate-4","gate-5","gate-3"]);
  facts.routeCheck={status:"conflict",value:"Проверка выявила проблему маршрута.",target:{gateId:"gate-2",serviceId:"product-landing"}};
  const blocked=ctx.nowGuideSearchPosition(workspace,"p").action;
  assert(blocked.last && !blocked.ready && blocked.blockers[0].target.serviceId==="product-landing");
  delete facts.routeCheck;
  workspace.gate5.campaignRegistry=[];reports.length=0;
  plans.push(["p",{planGoalV1:{goalId:"1"},periodStart:goal.start,periodEnd:goal.end,currency:"RUB",timeZone:"Europe/Moscow",conversionKind:"lead",conversionDefinition:"Заявка"}]);
  plans[0][1].spend=5000;
  assert.equal(ctx.nowGuideSearchPosition(workspace,"p").action.blockers[0].target.kind,"gsf-search-plan");
  plans[0][1].businessGoalV1={...goal,budget:9000};
  reports.push({doc:{directReportV1:{kind:"search"},evaluation:{confirmed:true,conversionKind:"lead",conversionDefinition:"1"}},campaign:{id:"c"},snapshot:{periodStart:goal.start,periodEnd:goal.end},facts:{impressions:4}});
  assert.equal(ctx.nowGuideSearchPosition(workspace,"p").action.blockers[0].target.kind,"gsf-search-plan");
  delete plans[0][1].businessGoalV1;reports.length=0;
  delete plans[0][1].spend;
  assert(ctx.nowGuideSearchPosition(workspace,"p").action.ready,"A new campaign does not need historical impressions");
  plans[0][1].periodEnd="2026-11-18";
  assert.equal(action().kind,"gsf-search-plan");
  plans[0][1].periodEnd=goal.end;
  const back=ctx.nowGuideSearchPosition(workspace,"p",-1);assert.equal(back.index,last.index-1);
  assert.equal(ctx.nowGuideSearchPosition(workspace,"p",1).index,last.index);
  model.budgets.push({amount:100});
  Object.assign(model.business,{volume:20,periodStart:"2026-11-01",periodEnd:"2026-11-30"});
  assert.equal(action().calculatorFieldId,"business.periodStart");
  console.log("PASS launch goal: native source sequence, limits, confirmation boundary and dated Search evidence");
}
// Project a shared SEO source into two rows. Neither row may write back to the
// source or to the other row, and another product must use its own stored data.
{
  const file=fs.readFileSync('gate2-technical-seo.js','utf8');
  const body=file.slice(file.indexOf('function g2SeoProject(view)'),file.indexOf('function g2SeoRead('));
  const sources={p:{pages:{a:{fact:{n:2}},b:{fact:{n:2}}},webmasterV298:{n:3}},q:{webmasterV298:{n:4}}};
  const reads=[];
  const project=vm.runInNewContext('('+body+')',{G2_SEO_CARDS:{},G2_SEO_ARCHIVED_IDS:new Set(),G2_SEO_PAGE_FIELDS:['fact'],
    g2SeoGate1:v=>v.gate,g2SeoInheritCompanyDomain(){},g2SeoClone:structuredClone,g2SeoPageKey:(_c,r)=>r.id,
    g2SeoStore:(_id,p)=>{reads.push(p);return sources[p]}});
  const view={project:{catalogItemsV189:[{id:'p'},{id:'q'}]},gate:{cards:[{id:'pages',pageRows:[
    {id:'a',catalogItemIdV189:'p'},{id:'b',catalogItemIdV189:'p'}]}]}};
  project(view);
  const rows=view.gate.cards[0].pageRows;
  rows[0].fact.n=9;view.project.catalogItemsV189[0].webmasterV298.n=8;
  assert.deepEqual([rows[1].fact.n,sources.p.pages.a.fact.n,sources.p.webmasterV298.n,view.project.catalogItemsV189[1].webmasterV298.n],[2,2,3,4]);
  assert.deepEqual(reads,['p','q']);
}
if(!browserRun&&!baseline)process.exit(0);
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

async function press(key) {
  const code = key === " " ? "Space" : key;
  const windowsVirtualKeyCode = key === " " ? 32 : key === "Tab" ? 9 : key === "Escape" ? 27 : 13;
  await page.call("Input.dispatchKeyEvent", { type: key === "Enter" ? "keyDown" : "rawKeyDown", key, code, windowsVirtualKeyCode,
    nativeVirtualKeyCode: key === "Enter" ? 36 : key === "Tab" ? 48 : key === "Escape" ? 53 : 49, ...(key === "Enter" ? { text: "\r" } : {}) });
  await page.call("Input.dispatchKeyEvent", { type: "keyUp", key, code, windowsVirtualKeyCode, nativeVirtualKeyCode: key === "Enter" ? 36 : key === "Tab" ? 48 : key === "Escape" ? 53 : 49 });
}

async function click(selector) {
  if(selector!=='#sidebarToggle'&&await evaluate(`(()=>{const n=document.querySelector(${JSON.stringify(selector)});return !!n?.closest('#appSidebar')&&!document.getElementById('appShell').classList.contains('sidebar-open')})()`))await click('#sidebarToggle');
  let point;
  for(let hoverAttempt=0;hoverAttempt<8;hoverAttempt++){
  point = await evaluate(`(async () => {
    const node = document.querySelector(${JSON.stringify(selector)});
    if (!node) throw new Error("Missing control " + ${JSON.stringify(selector)});
    let previous;
    for (let frame = 0; frame < 60; frame++) {
      const target = document.querySelector(${JSON.stringify(selector)});
      target.scrollIntoView({ block: "center", behavior: "instant" });
      await new Promise(resolve => requestAnimationFrame(resolve));
      const box = target.getBoundingClientRect();
      for(const fraction of [.5,.3,.7]) {
        const x = box.x + box.width * fraction;
        const y = box.y + box.height / 2;
        if (previous && Math.abs(previous.x-box.x)<0.5 && Math.abs(previous.y-box.y)<0.5 && box.width && box.height && target.contains(document.elementFromPoint(x, y))) return { x, y };
      }
      previous={x:box.x,y:box.y};
    }
    const target=document.querySelector(${JSON.stringify(selector)});const box=target.getBoundingClientRect();throw new Error("Control is not clickable: " + ${JSON.stringify(selector)} + JSON.stringify({box:box.toJSON(),at:document.elementFromPoint(box.x+box.width/2,box.y+box.height/2)?.outerHTML?.slice(0,150),shell:document.getElementById("appShell").className,expanded:typeof nowGuideExpanded!=="undefined"?[...nowGuideExpanded]:null,contexts:window.navContexts,clicks:window.navClicks}));
  })()`);
  await page.call("Input.dispatchMouseEvent", { type:"mouseMoved", ...point });
  const hit=await evaluate(`(async()=>{
    await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
    const target=document.querySelector(${JSON.stringify(selector)}),p=${JSON.stringify(point)};
    if(!target)return false;const b=target.getBoundingClientRect();
    return b.width>0&&b.height>0&&target.contains(document.elementFromPoint(p.x,p.y))&&Math.abs(b.x+b.width/2-p.x)<b.width/2-2&&Math.abs(b.y+b.height/2-p.y)<b.height/2-2;
  })()`);
  if(hit)break;
  point=null;
  }
  if(!point)throw Error('Native hover did not settle: '+selector);
  for (const type of ["mousePressed", "mouseReleased"])
    await page.call("Input.dispatchMouseEvent", { type, ...point, button: "left", clickCount: 1 });
}

try{
  const base=`http://127.0.0.1:${browserPort}/json`;
  const version=await(await fetch(base+'/version',{signal:AbortSignal.timeout(5000)})).json();
  browser=new Cdp(version.webSocketDebuggerUrl);await browser.ready;
  ({browserContextId}=await browser.call('Target.createBrowserContext'));
  ({targetId}=await browser.call('Target.createTarget',{url:'about:blank',browserContextId}));
  const target=(await(await fetch(base)).json()).find(row=>row.id===targetId);
  page=new Cdp(target.webSocketDebuggerUrl);await page.ready;
  await page.call('Page.enable');await page.call('Page.bringToFront');
  await page.call('Emulation.setDeviceMetricsOverride',{width:1280,height:950,deviceScaleFactor:1,mobile:false});
  await page.call('Emulation.setFocusEmulationEnabled',{enabled:true});
  await page.call('Page.addScriptToEvaluateOnNewDocument',{source:`{
    window.smokeErrors=[];
    addEventListener('error',event=>smokeErrors.push(event.message));
    addEventListener('unhandledrejection',event=>smokeErrors.push(String(event.reason)));
    const nativeFetch=window.fetch.bind(window);
    window.fetch=(input,init)=>{const url=new URL(input?.url||input,location.href);if(/^\\/(api\\/|__guru-gpt-fill)/.test(url.pathname))throw Error('External call blocked in synthetic visual test');return nativeFetch(input,init)};
  }`});
  await page.call('Page.navigate',{url:appUrl});
  await waitFor('document.readyState==="complete" && typeof createFreshWorkspace==="function" && !document.body.inert');
  await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
  await evaluate(`(()=>{
    rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();
    const meta={id:'guru-now-synthetic',name:'Лаборатория интерфейса',lifecycleStatus:'active',createdAt:'2026-01-01T10:00:00Z'};
    projects=[meta];activeProjectId=meta.id;state=createFreshWorkspace(meta);
    state.project.name=meta.name;state.project.timeZone='Europe/Moscow';
    state.project.catalogItemsV189=[{id:'visual-p0',name:'Керамическая кружка',continuum:'pure_product'},{id:'visual-p1',name:'Настройка интернет-магазина',continuum:'pure_service'}];
    state.project.companyGoalsV360=[{id:'visual-goal',is_primary:true,goalDescription:'Увеличить продажи',goalMetric:'sales',goalTargetValue:15,goalBudget:'20000',goalDeadline:'2026-12-31'}];
    state.gate5=gate5BlankState();
    const evaluation={tool:'yandex_search',accountId:'visual-account',currency:'RUB',timeZone:'Europe/Moscow',conversionDefinition:'Заявки',conversionKind:'lead',salesDefinition:'paid_sales',confirmed:true};
    state.gate5.campaignRegistry=[{id:'visual-campaign',product_id:'visual-p0',name:'Поиск кружек',cabinetId:'1000',evaluation,implementationKeysByTool:{yandex_search:'visual-p0::search'}}];
    state.gate5.periodSnapshots=[{id:'visual-fact',campaignId:'visual-campaign',importId:'visual-import',reportType:'perf',periodStart:'2026-11-01',periodEnd:'2026-11-07',createdAt:'2026-11-08',clicks:80,conversions:4,spend:1000,evaluation}];
    state.gate5.links=[{id:'visual-finance',campaignId:'visual-campaign',periodStart:'2026-11-01',periodEnd:'2026-11-07',createdAt:'2026-11-08',actualRevenue:6000,orders:3,margin:50,evaluation}];
    state.gate5.goals=[{id:'visual-product-goal',product_id:'visual-p0',description:'Продажи кружки',metric:'sales',targetValue:5,createdAt:'2026-01-01'}];
    state.gate5.yandexDirect.imports=[{id:'visual-import',fileName:'synthetic.csv',status:'Импортирован',importedAt:'2026-11-08'}];
    state.gate4Production.campaigns['visual-p0::search']={product_id:'visual-p0',tool:'yandex_search',campaignName:'Поиск кружек',budget:1000,periodStart:'2026-11-01',periodEnd:'2026-11-07',currency:'RUB',timeZone:'Europe/Moscow',conversionDefinition:'Заявки'};
    state.gate8Forecast.byProduct['visual-p0']={history:[{id:'visual-forecast',product_id:'visual-p0',campaignId:'visual-campaign',metric:'sales',value:4,createdAt:'2026-10-22',forecastPeriod:{start:'2026-11-01',end:'2026-11-07'},currency:'RUB',timeZone:'Europe/Moscow',metricDefinition:'Заявки',tool:'yandex_search'}]};
    state.gate7Journal={tasks:[{id:'visual-task',task:'Проверить результаты кампании',status:'not_started',sectionId:'new',createdAt:'2026-11-01',product_id:'visual-p0'}],ui:{openSections:{new:true}}};
    const today=g6CalendarClock().day;
    (state.gate6Calendar ||= {}).entries=[{id:'visual-event-company',title:'Проверка компании',date:today,productIds:[],type:'review',status:'planned',repeat:'none',history:[]},{id:'visual-event-product',title:'Проверка продукта',date:today,productIds:['visual-p0'],type:'review',status:'working',tool:'yandex_search',repeat:'none',history:[]}];
    const ui=guruV194Ui(state);ui.selectedProductId='visual-p0';ui.selectedCategoryId='__uncategorized__';guruV194PersistProductSelectionV1(state);
    saveProjects();els.launcher.hidden=true;els.appShell.hidden=false;activeView='project';renderProject();return true;
  })()`);

  const inventory=await evaluate(`nowGuideWithReadPass(()=>({gate0:nowGuideBuildAllBlocks().filter(i=>i.gateId==='gate-0').map(i=>[i.id,i.title]),gate1:nowGuideBuildAllBlocks().filter(i=>i.gateId==='gate-1').map(i=>[i.id,i.kind]),readiness:guruProjectReadiness(),path:nowGuideBuildPath().map(i=>[i.gateId,i.id,i.productId,i.scope])}))`);
  if(searchBrowser){
    await evaluate('renderGateNav();true'); // Mount the menu as openProject does after fixture creation.
    const catalog=await evaluate(`nowGuidePlainRead(view=>{
      const product=guruV194Product('visual-p0',view);
      const entry={product_id:product.id,competitors:[]};
      const {jtbds}=g1BergenMigrateV543(entry,product);
      const expected=g1BergenStatusV543(entry,null,jtbds);
      const real=g1BergenScopeContext;let reads=0;
      g1BergenScopeContext=(...args)=>{reads++;return real(...args)};
      try{
        const actual=projectComparisonProductStatus(entry),emptyReads=reads;
        entry.comparisonCriteriaV603={own:{task:'yes'}};
        const criteria=projectComparisonProductStatus(entry);
        const facts=g1pcCriteriaStatsV603(entry,entry.competitors,g1pcCriteriaSourcesV603(real(product),jtbds),jtbds);
        return {expected,actual,emptyReads,reads,criteria,
          expectedCriteria:{status:facts.status,filled:facts.answered,total:facts.total}};
      }finally{g1BergenScopeContext=real;}
    })`);
    assert.deepEqual(catalog.actual,catalog.expected);
    assert.deepEqual(catalog.criteria,catalog.expectedCriteria);
    assert.deepEqual([catalog.emptyReads,catalog.reads],[0,1]);
    const native=await evaluate(`(()=>{
      const host=document.createElement('div'), node=document.createElement('section');
      node.innerHTML='<details data-ui-keeper-key="legal" open><summary>A</summary><p>1</p></details>';
      host.append(node);
      const field=v=>'<section><details data-ui-keeper-key="legal"><summary>A</summary><p>'+v+'</p></details></section>';
      const same=g2LegalReplaceField(node,field(1))===node, edited=g2LegalReplaceField(node,field(2));
      return [same,edited!==node,edited.querySelector('details').open,edited.querySelector('p').textContent];
    })()`);
    assert.deepEqual(native,[true,true,true,'2']);
    const switches=await evaluate(`(async()=>{
      const buttons=()=>[...els.gateNav.querySelectorAll('.gate-btn[data-gate-id]')];
      const ids=buttons().map(b=>b.dataset.gateId);
      const samples=[];
      for(let pass=0;pass<2;pass++)for(const id of ids){
        const expected=id==='gate-6'?'gate-4':id;
        const start=performance.now();
        const button=buttons().find(b=>b.dataset.gateId===id);
        button.click();
        if(button.getAttribute('aria-current')!=='page')throw Error('Delayed menu selection '+id);
        await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
        if(activeGateId!==expected || guruRenderedGateId!==expected || els.pageTitle.textContent!==guruGateTitle(expected))
          throw Error('Wrong gate destination '+id+' / '+activeGateId+' / '+els.pageTitle.textContent);
        samples.push({pass,id,ms:Math.round(performance.now()-start),cache:els.contentArea.dataset.guruViewCache});
      }
      return samples;
    })()`);
    const sizes=await evaluate(`(async()=>{
      const section=document.createElement('details'), header=document.createElement('summary');
      const body=document.createElement('textarea'), title=document.createElement('textarea');
      header.append(title); section.append(header,body); els.contentArea.append(section);
      const paint=()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
      await paint();
      const collapsed={body:body.style.height,header:title.style.height};
      section.open=true;
      body.value=Array(20).fill('Строка').join('\\n');
      body.dispatchEvent(new Event('input',{bubbles:true})); await paint();
      const grown=parseInt(body.style.height,10);
      body.value='Одна строка';body.dispatchEvent(new Event('input',{bubbles:true}));await paint();
      const shrunk=parseInt(body.style.height,10);section.remove();
      return {collapsed,grown,shrunk};
    })()`);
    assert.equal(sizes.collapsed.body,'');
    assert(parseInt(sizes.collapsed.header,10)>0 && sizes.grown>sizes.shrunk && sizes.shrunk>0,'Summary, reveal, growth and shrink');
    const race=await evaluate(`(async()=>{
      const buttons=[...els.gateNav.querySelectorAll('.gate-btn[data-gate-id]')];
      const first=buttons.find(b=>b.dataset.gateId==='gate-1'), last=buttons.find(b=>b.dataset.gateId==='gate-2');
      first.click();last.click();await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
      return [activeGateId,guruRenderedGateId,els.pageTitle.textContent===guruGateTitle('gate-2')];
    })()`);
    assert.deepEqual(race,['gate-2','gate-2',true]);
    assert(switches.length>=12);
    console.log("Menu to second frame",JSON.stringify(switches));
    await evaluate(`(()=>{
      window.searchNavigationSamples=[];
      let sample;
      document.getElementById('nowGuide').addEventListener('click',e=>{
        if(e.target.closest('[data-now-search-move]'))sample={start:performance.now(),clones:0,menus:0};
      },true);
      const clone=guruExportDiagnosticCloneV223, build=nowGuideScopeModel, open=nowGuideOpenSearchStep;
      guruExportDiagnosticCloneV223=function(value,...rest){if(sample && value?.gates)sample.clones++;return clone.call(this,value,...rest)};
      nowGuideScopeModel=function(...args){if(sample)sample.menus++;return build.apply(this,args)};
      nowGuideOpenSearchStep=function(...args){
        if(sample)searchNavigationSamples.push({ms:Math.round(performance.now()-sample.start),clones:sample.clones,menus:sample.menus});
        sample=null;
        return open.apply(this,args);
      };
      return true;
    })()`);
    const originalGoals=await evaluate('JSON.stringify(state.gate5.goals)');
    await evaluate('guruNavigateToGate("gate-0");true');
    const productPicker = '[data-gate0-scope-product-select="product_segment_client_task"]';
    await waitFor(`document.querySelector('${productPicker}')?.value === "visual-p0"`);
    for (const productId of ['visual-p1', 'visual-p0']) {
      await evaluate(`(() => {
        const picker = document.querySelector('${productPicker}');
        picker.value = ${JSON.stringify(productId)};
        picker.dispatchEvent(new Event('change', {bubbles:true}));
        return true;
      })()`);
      await waitFor(`(document.querySelector('[data-g5-direct-goal-editor]')?.dataset.productId || '') === ${JSON.stringify(productId)}`);
      const form = await evaluate(`(() => {
        const editors = document.querySelectorAll('[data-g5-direct-goal-editor]');
        const selector = document.querySelector('${productPicker}').closest('.gate0-product-context-v194');
        return [editors.length, selector.nextElementSibling === editors[0], editors[0]?.querySelector('[name="description"]')?.value || ''];
      })()`);
      assert.deepEqual(form, [1, true, productId === 'visual-p0' ? 'Продажи кружки' : '']);
    }
    assert.equal(await evaluate('JSON.stringify(state.gate5.goals)'), originalGoals);
    const initialDraft = await evaluate(`(async () => {
      window.goalField = (name, value) => {
        const field = document.querySelector('[data-g5-direct-goal]').elements.namedItem(name);
        field.value = value;
        field.dispatchEvent(new Event(['mode','metric'].includes(name) ? 'change' : 'input', {bubbles:true}));
      };
      window.goalProduct = value => {
        const picker = document.querySelector('${productPicker}');
        picker.value = value;
        picker.dispatchEvent(new Event('change', {bubbles:true}));
      };
      if (state.ui.nowGuideV1?.goal) throw Error('Fixture should have no route');
      goalProduct('visual-p1');
      goalField('description', 'Засчитываются оплаченные заказы');
      goalProduct('visual-p0');
      const stored = await g6CalendarStored(activeProjectId);
      goalProduct('visual-p1');
      const draftRow = stored.gate5.goalDraftsV1['visual-p1'];
      return [g5DirectBusinessGoal(stored, 'visual-p1') === null, draftRow.id,
        document.querySelector('[data-g5-direct-goal] textarea').value];
    })()`);
    assert.deepEqual(initialDraft, [true, initialDraft[1], 'Засчитываются оплаченные заказы']);
    assert.ok(initialDraft[1]);
    await evaluate(`(() => {
      goalField('metric', 'sales');
      goalField('target', '8');
      goalField('start', '2026-12-05');
      goalField('end', '2026-12-18');
      goalField('budget', '8000');
      goalField('allowedCost', '1250');
      goalField('description', 'Засчитываются оплаченные заказы');
      goalField('metric', 'roi');
      goalField('mode', 'weekly');
      goalField('weeks', '2');
      goalField('target', '-10.5');
      if (!document.querySelector('.g5-goal-plan strong').textContent.includes('-10,5')) throw Error('ROI is a period percentage');
      const roi = g8ProductGoalV4(guruV194SelectedProduct(state));
      if (!roi.targetRecord.valid || roi.targetRecord.value !== -10.5) throw Error('Gate 5 must receive the signed ROI target');
      goalField('metric', 'sales');
      goalField('mode', 'range');
      goalField('end', '2026-12-01'); // Invalid dates save a draft and keep the last valid sales goal.
      goalProduct('visual-p0');
      goalProduct('visual-p1');
      return true;
    })()`);
    const economicSources = await evaluate(`[
      g5GoalEconomicLimit({allowedCpa:'1200',allowedCpl:'400',source:'Подтверждённый расчёт мастерской'}, 'sales'),
      g5GoalEconomicLimit({allowedCpa:'1200',allowedCpl:'400',source:'Подтверждённый расчёт мастерской'}, 'leads'),
      g5GoalEconomicLimit({allowedCpa:'1000',source:'Плановая оценка'}, 'sales'),
      g5GoalEconomicLimit({allowedCpl:'700'}, 'leads')
    ]`);
    assert.deepEqual(economicSources, [1200, 400, null, null]);
    const service = await evaluate(`(async () => {
      const row = g5DirectBusinessGoal(await g6CalendarStored(activeProjectId), 'visual-p1');
      const form = document.querySelector('[data-g5-direct-goal="visual-p1"]');
      return [row.id, row.metric, row.targetValue, row.deadline, row.goalEditorV1.details.sales.allowedCost,
        form.elements.namedItem('end').value, form.elements.namedItem('description').value, form.elements.namedItem('allowedCost').value];
    })()`);
    assert.deepEqual(service, [initialDraft[1], 'sales', 8, '2026-12-18', '1250', '2026-12-01', 'Засчитываются оплаченные заказы', '1250']);
    await evaluate('goalField("end","2026-12-18");goalProduct("visual-p0");true');
    const beforeRoute = await evaluate('JSON.stringify(state.gate5.goals)');
    if (!await evaluate('document.getElementById("appShell").classList.contains("sidebar-open")')) await click('#sidebarToggle');
    await waitFor('document.querySelector("[data-now-search-goal]")');
    await click('[data-now-search-goal]');
    await waitFor('nowGuideArea().productId==="visual-p0" && document.querySelector("[data-now-search-action]")');
    assert.equal(await evaluate(`document.querySelector('[data-now-search-move="back"]').disabled`),true);
    assert.equal(await evaluate('document.querySelectorAll("[data-search-gate]").length'),6);
    await waitFor('activeGateId==="gate-0" && document.querySelector("[data-g5-direct-goal]")');
    assert.equal(await evaluate('JSON.stringify(state.gate5.goals)'),beforeRoute);
    await evaluate(`(() => {
      goalField('metric', 'leads'); goalField('mode', 'weekly');
      goalField('target', '10'); goalField('weeks', '2'); goalField('start', '2026-12-05');
      goalField('budget', '10000'); goalField('allowedCost', '1500');
      goalField('description', 'Только целевые обращения о заказе «Козы» из Поиска');
      return true;
    })()`);
    await waitFor('document.querySelector("[data-g5-direct-goal-status]")?.textContent === "Сохранено"');
    const koza = await evaluate(`(async () => {
      const row = g5DirectBusinessGoal(await g6CalendarStored(activeProjectId), 'visual-p0');
      const section = document.querySelector('[data-g5-direct-goal-editor]');
      return {id:row.id, metric:row.metric, value:row.targetValue, start:row.periodStart, end:row.deadline,
        budget:row.budget, limit:row.allowedCost, plan:section.querySelector('.g5-goal-plan strong').textContent,
        budgetCost:section.querySelector('.g5-goal-finance dd').textContent,
        economicLimit:section.querySelector('.g5-goal-finance > div:last-child dd').textContent,
        advice:section.querySelector('.g5-goal-budget-note').textContent.replace(/\\s/g,' ')};
    })()`);
    assert.deepEqual(koza, {id:'visual-product-goal', metric:'leads', value:20, start:'2026-12-05', end:'2026-12-18',
      budget:'10000', limit:'1500', plan:'20 заявок', budgetCost:'до 500 ₽', economicLimit:'Нужен лимит заявки с подтверждённым источником в юнит-экономике',
      advice:'При средней цене 1 500 ₽ на выполнение плана потребуется 30 000 ₽.'});
    for (const width of [1280, 390]) {
      await page.call('Emulation.setDeviceMetricsOverride', {width, height:950, deviceScaleFactor:1, mobile:false});
      for (const productId of ['visual-p0', 'visual-p1']) {
        await evaluate(`goalProduct('${productId}');true`);
        assert.equal(await evaluate(`(() => {
          const form = document.querySelector('[data-g5-direct-goal="${productId}"]');
          return !form.closest('details') && !form.querySelector('[type=submit]') &&
           ['description','allowedCost'].every(name => {
             const field = form.elements.namedItem(name), box = field.getBoundingClientRect();
             return !!field.labels[0] && !field.disabled && !field.readOnly &&
               box.width > 0 && box.right <= innerWidth + 1;
           });
        })()`), true, 'Conditions and user limit available on ' + productId + ' at ' + width + ' px');
      }
    }
    await page.call('Emulation.setDeviceMetricsOverride', {width:1280, height:950, deviceScaleFactor:1, mobile:false});
    await evaluate('goalProduct("visual-p0");true');
    // Keep the remaining route fixture at its original incomplete budget/limit steps.
    await evaluate('goalField("budget","");goalField("allowedCost","");true');
    console.log("PASS Gate 0 weekly goal 10 × 2, 20 leads, CPL 500, separate 1500 limit and 30000 estimate; sales draft, metric/route isolation, rapid product switch, both viewport widths");
    await waitFor('document.querySelector("[data-now-search-action]")?.textContent.includes("себестоимость")');
    await click('[data-now-search-move="back"]');
    await waitFor(`document.querySelector('[data-now-search-action]')?.textContent.includes('Задайте цель') && activeGateId==="gate-0"`);
    assert.deepEqual(await evaluate('g5DirectGoalSnapshot(g5DirectBusinessGoal(state,"visual-p0")).target'),20);
    await click('[data-now-search-move="next"]');
    await waitFor(`activeGateId==="gate-1" && document.querySelector('iframe[data-unit-calculator-product="visual-p0"]')`);
    // Reproduce the reported case: the calculator is closed inside the already rendered Gate 1.
    const frame='iframe[data-unit-calculator-product="visual-p0"]';
    await waitFor(`document.querySelector('${frame}')?.contentWindow?.GuruUnitAssistant`);
    await evaluate(`(()=>{
      const snap=els.contentArea.querySelector('${frame}').contentWindow.GuruUnitAssistant.snapshot();
      const model=snap.model;
      Object.assign(model.pricing,{actual:5000,fees:6});
      model.product.qualityLoss=0;
      model.product.aiPlanBasis={qualityLoss:"Плановая оценка"};
      model.product.individual=[{id:"workshop",name:"Расчёт мастерской",amount:3300}];
      localStorage.setItem(GuruBrownCalculator.storageKey(snap.key),JSON.stringify(model));
      nowGuideMarkWorkspaceChanged();nowGuideRender();return true;
    })()`);
    await click('[data-now-search-move="current"]');
    await waitFor(`els.contentArea.querySelector('${frame}')?.contentDocument?.activeElement?.dataset.path==="product.qualityLoss"`);
    await evaluate(`(()=>{
      const f=els.contentArea.querySelector('${frame}'), snap=f.contentWindow.GuruUnitAssistant.snapshot();
      const model=snap.model;
      delete model.product.aiPlanBasis;
      Object.assign(model.pricing,{actual:1000,fees:0});
      model.product.individual=[{id:"fixture-cost",name:"Расчёт",amount:400,aiPlanBasis:{amount:"оценка"}}];
      const key=GuruBrownCalculator.storageKey(snap.key);
      localStorage.setItem(key,JSON.stringify(model));
      const accordion=getGate1AccordionState();accordion.subblocks.unit_economics=false;
      ensureUnitV130().items[g8UnitItemIndexV3("visual-p0")].open=false;
      renderGate();nowGuideMarkWorkspaceChanged();renderGateNav();return true;
    })()`);
    await waitFor(`activeGateId==="gate-1" && !els.contentArea.querySelector('${frame}')?.getClientRects().length`);
    await click('[data-now-search-move="current"]');
    await waitFor(`activeGateId==="gate-1" && els.contentArea.querySelector('${frame}')?.contentDocument?.activeElement?.dataset.path==="product.individual.0.amount"`);
    await click('[data-now-search-move="next"]');
    await waitFor(`activeGateId==="gate-0" && document.querySelector('[data-now-search-action]')?.textContent.includes("цену заявки")`);
    const samples=await evaluate('searchNavigationSamples');
    console.log("Navigator before opening destination",JSON.stringify(samples));
    // A second document saves the native calculator while the first is in Gate 0.
    // The total is identical. Only the estimate provenance changes.
    await evaluate(`(async()=>{
      const next=document.querySelector('[data-now-search-move="next"]');
      if(!document.getElementById('appShell').classList.contains('sidebar-open')) document.getElementById('sidebarToggle').click();
      // Reproduce a pending destination focus while the user takes the keyboard back.
      const cost=document.querySelector('[data-g5-direct-goal] [name="allowedCost"]');
      g3ProductJourneyRevealSource(cost);
      next.focus(); if(document.activeElement!==next)throw Error('Keyboard setup');
      window.focusedSearchButton=next;
      const writer=document.createElement('iframe');
      writer.hidden=true; document.body.append(writer);
      const key=nowGuidePlainRead(()=>GuruBrownCalculator.storageKey(uv130CalculatorKey(gate8ExactEconomicsV230('visual-p0').item)));
      const raw=localStorage.getItem(key), confirmed=JSON.parse(raw);
      delete confirmed.product.individual[0].aiPlanBasis;
      writer.contentWindow.localStorage.setItem(key,JSON.stringify(confirmed));
      window.restoreEstimatedSource=()=>{writer.contentWindow.localStorage.setItem(key,raw);writer.remove()};
      return true;
    })()`);
    const isCurrent=`document.querySelector('#nowGuide .now-guide-gate')?.textContent.includes('Текущий')`;
    await waitFor(isCurrent,3000);
    await wait(320); // Run the pending 280 ms source reveal before checking focus.
    assert(await evaluate('document.activeElement===focusedSearchButton'),'Source refresh lost keyboard focus');
    await evaluate('restoreEstimatedSource();true');
    await waitFor(`document.querySelector('#nowGuide .now-guide-gate')?.textContent.includes('Просмотр') || document.querySelector('[data-now-search-action]')?.textContent.includes('оценку')`,3000);
    assert(samples.length>=3 && samples.every(row=>row.menus===0 && row.clones<=1),'Search browsing must not rebuild the registry or clone repeatedly');
    await click('[data-now-search-move="current"]');
    await waitFor(`activeGateId==="gate-1" && document.querySelector('${frame}')`);
    await waitFor(`els.contentArea.querySelector('${frame}')?.contentDocument?.activeElement?.dataset.path==="product.individual.0.amount"`);
    await evaluate(`(()=>{const doc=els.contentArea.querySelector('${frame}').contentDocument;
      const amount=doc.activeElement;amount.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);
    await waitFor(`document.querySelector('[data-now-search-action]')?.textContent.includes('цену заявки') && document.querySelector('[data-now-search-move="back"]')`);
    await evaluate(`(async()=>{await guruFlushUiPreferenceSave({cloud:false,synchronous:true});
      if(await guruPersistStateFast({durable:true,cloud:false})!==true)throw Error('save rejected');
      await openProject(activeProjectId);return true})()`);
    await waitFor('state.ui?.nowGuideV1?.goal==="search-launch" && document.querySelector("[data-now-search-action]")');
    // Native source records in the disposable browser: no impression, upload or live delivery.
    const expectedGates=["gate-0","gate-1","gate-2","gate-4","gate-5","gate-3"];
    assert.deepEqual(await evaluate('Array.from(document.querySelectorAll("[data-search-gate]"),n=>n.dataset.searchGate)'),expectedGates);
    const prepared=await evaluate(`(()=>{
      const id="visual-p0", product=guruV194Product(id,state), goal=g5DirectBusinessGoal(state,id);
      Object.assign(goal,{allowedCost:"100",budget:"2000"});
      const record=guruV247KeywordFoundationRecord(product,true,state);
      record.keywords=[guruV247KeywordEntry("заказать кружку")];
      megaPlatformSetUrl("products",id,"https://product.example.test/sku",state);
      Object.assign(g2MetrikaCompanyDataV374("counter"),{counterId:"12345",counterCheck:"found"});
      Object.assign(g2MetrikaCompanyDataV374("goals"),{primaryGoal:{entryId:"route-goal",goalId:"123",name:"Заявка",type:"page_visit",state:"works"}});
      const g2=state.gates.find(g=>g.id==="gate-2");
      let card=g2wCard(g2wDef("productGoal"),state);
      if(!card){card={id:g2wDef("productGoal").cardId,fields:{}};g2.cards.push(card);}
      (card.fields||={}).metrikaQualityV360={perProduct:[{product_id:id,goalRefId:"route-goal",mainAction:"Заявка"}]};
      const lead=g2wRecord(g2wDef("lead"),id,true,state);
      const marketing=g2c2Marketing(state);
      let crm=marketing.infra.find(row=>row.name==="CRM");
      if(!crm)marketing.infra.push(crm={name:"CRM"});
      Object.assign(crm,{status:"ready",comment:"Тестовый приём заявок"});
      for(const step of G2_SERVICE_BLOCK_CONFIGS.get("product-lead").steps)
        lead.steps[step.step_id]={step_id:step.step_id,result:"done",params:{checklistContextV1:g2s4LeadTestContext({product_id:id,workspace:state})}};
      const kind="product-yandex-metrika", origin=g2ypSource(id,state,kind);
      g2ypRecord(id,true,state).reviews[kind+":conversion"]={result:"passed",fingerprint:g2ypFingerprint(kind,"conversion",origin)};
      const key=normalizeAspectKey(id);
      (state.gate4SearchBuild||={})[key]={groupRows:[{groupId:"route-group",itemId:id,isFixed:true,demandRows:[{kw:"заказать кружку"}],
        adPoolsV439:{headlines:["Кружки"],texts:["Закажите кружку"]}}],launchChecklistV406:{"campaign:3":true,"campaign:4":true}};
      const plan={product:id,tool:"yandex_search",periodStart:goal.periodStart,periodEnd:goal.deadline,currency:"RUB",timeZone:"Europe/Moscow",
        conversionDefinition:"Заявка",conversionKind:"lead",planGoalV1:{goalId:"123"},planApprovedAt:"2026-12-01T10:00:00Z"};
      state.gate4Production.campaigns["visual-p0::search"]=plan;
      const proposal=nowGuidePlainRead(view=>g4spProposal({productId:id},view));
      if(proposal.ready)plan.planBasisV1={fingerprint:g4spFingerprint(proposal)};
      state.gate5.periodSnapshots=[];state.gate5.yandexDirect.imports=[];
      nowGuideMarkWorkspaceChanged();nowGuideRender();
      const route=nowGuidePlainRead(view=>nowGuideSearchRoute(view,id));
      return route.filter(x=>!x.ready).map(x=>[x.title,x.blockers?.[0]?.title]);
    })()`);
    assert.deepEqual(prepared,[],"Fully evidenced new campaign, before first report");
    await evaluate(`(()=>{const b=document.querySelector('[data-search-gate="gate-3"] button');b.closest("details").open=true;b.click();return true;})()`);
    await waitFor('activeGateId==="gate-3" && document.querySelector("[data-gsf-search-verdict]")?.textContent.includes("Включение показов")');
    await evaluate(`(()=>{const id="visual-p0"; const kind="product-yandex-metrika";
      g2ypRecord(id,true,state).reviews[kind+":conversion"].result="failed";
      flashSaving();return true;})()`);
    await waitFor('document.querySelector("[data-gsf-search-verdict]")?.textContent.includes("Допуск заблокирован")');
    await evaluate('document.querySelector("[data-gsf-search-verdict] [data-gsf-source]").click();true');
    await waitFor('activeGateId==="gate-2"');
    for (const [gate,selector] of [["gate-4","[data-g4sb-step]"],["gate-5","[data-g5-direct-workspace]"]]) {
      await evaluate(`(()=>{const b=document.querySelector('[data-search-gate="${gate}"] button');b.closest("details").open=true;b.click();return true;})()`);
      await waitFor(`activeGateId==="${gate}" && els.contentArea.querySelector('${selector}')`);
    }
    await evaluate(`(()=>{const picker=document.querySelector("[data-now-search-product]");picker.value="visual-p1";picker.dispatchEvent(new Event("change",{bubbles:true}));return true})()`);
    await waitFor('document.querySelector("[data-now-search-action]")?.dataset.product==="visual-p1"');
    assert.match(await evaluate('document.querySelector("[data-now-search-action]").textContent'),/Задайте цель/);
    await click('[data-now-search-goal]');
    assert.equal(await evaluate('!!document.querySelector("[data-now-search-action]")'),false);
    await waitFor(`document.querySelector('[data-g5-direct-goal="visual-p1"]')`);
    const launcherSave = await evaluate(`(async () => {
      const id = activeProjectId;
      goalField('description', 'Контроль выхода до окончания автосохранения');
      guruWorkspaceIdbMode.add(id);
      const closing = showLauncher();
      const waiting = [activeProjectId, g5GoalWritesInFlight.has(id)];
      await closing;
      await openProject(id);
      const saved = await g6CalendarStored(id);
      return [waiting, activeProjectId, g5DirectBusinessGoal(saved, 'visual-p1').description,
        g5DirectBusinessGoal(state, 'visual-p1').description, g5DirectBusinessGoal(saved, 'visual-p0').description];
    })()`);
    assert.deepEqual(launcherSave, [['guru-now-synthetic', true], 'guru-now-synthetic', 'Контроль выхода до окончания автосохранения',
      'Контроль выхода до окончания автосохранения', 'Только целевые обращения о заказе «Козы» из Поиска']);
    assert.deepEqual(await evaluate('window.smokeErrors'),[]);
    console.log("PASS six-gate Search route, saved goal, focused cost field, live readiness, prelaunch clearance, critical finding, source correction, scoped tracking and product switch");
    if(new URL(appUrl).port==='3000')console.log('PASS working browser '+await evaluate('window.GURU_BUILD_INFO.version'));
  } else if(navigationRun){
    const report={build:await evaluate('window.GURU_BUILD_INFO.version'),samples:[],errors:[]};
    await evaluate(`(async()=>{
      window.navClicks=[];window.navContexts=[];
      document.getElementById('gateNav').addEventListener('click',event=>{const b=event.target.closest('button');navClicks.push({button:b?.dataset.nowDisclosure||b?.dataset.nowStep||b?.dataset.gateId,expanded:b?.getAttribute('aria-expanded')});if(navClicks.length>8)navClicks.shift()},true);
      const beforeCurrent=nowGuideCurrent;nowGuideCurrent=function(){const before=nowGuideContextKey;const r=beforeCurrent.apply(this,arguments);if(before!==nowGuideContextKey){navContexts.push({before,after:nowGuideContextKey,stack:new Error().stack.slice(0,600)});if(navContexts.length>5)navContexts.shift()}return r};
      window.navCounts={render:0,save:0,reveal:0};window.navClickAt=0;window.navRevealMs=[];
      const beforeRender=renderGate;renderGate=function(){navCounts.render++;return beforeRender.apply(this,arguments)};
      const beforeSave=saveState;saveState=function(){navCounts.save++;return beforeSave.apply(this,arguments)};
      const beforeReveal=nowGuideReveal;nowGuideReveal=function(){navCounts.reveal++;const result=beforeReveal.apply(this,arguments);if(result&&navClickAt)navRevealMs.push(performance.now()-navClickAt);return result};
      document.getElementById('gateNav').addEventListener('click',event=>{if(event.target.closest('[data-now-step]')){navClickAt=performance.now();navRevealMs=[];navCounts={render:0,save:0,reveal:0}}},true);
      const productCard=state.gates.find(g=>g.id==='gate-1').cards.find(c=>c.id==='card-24');
      const row=createPageStructureRow('Керамическая кружка',false);
      Object.assign(row,{id:'nav-page-p0',catalogItemIdV189:'visual-p0',url:'https://example.test/cup',h1:'Керамическая кружка',body:'Сохранённый текст страницы'});
      (row.contextFields||={}).productHeroShortDescriptionV254='Ручное описание продукта';
      productCard.pageRows=[row];
      const extra=Number(${JSON.stringify(process.env.GURU_NOW_NAV_PRODUCTS||'2')})-2;
      for(let i=0;i<extra;i++)state.project.catalogItemsV189.push({id:'nav-p'+i,name:'Синтетический продукт '+i,continuum:'pure_product'});
      if(${JSON.stringify(process.env.GURU_NOW_NAV_BIG==='1')})state.project.navSyntheticPadding='n'.repeat(39000000);
      // Stabilize the synthetic workspace through the same commit/open
      // pipeline as an existing project before comparing source bytes.
      for (const gate of guruOrderedGates(state.gates)) {
        guruNavigateToGate(gate.id);
        const started=performance.now();
        while(guruRenderedGateId!==gate.id){if(performance.now()-started>15000)throw Error('Fixture Gate did not render');await new Promise(r=>requestAnimationFrame(r))}
        await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
      }
      await guruFlushUiPreferenceSave({cloud:false,synchronous:true});
      await guruPersistStateFast({durable:true,cloud:false});
      await openProject(activeProjectId);
      await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
      // Compare canonical/manual sources and every stable Gate/card ID.
      // Legacy computed mirrors (status/evidence/empty placeholder rows) are
      // rebuilt on first visits by both baseline and candidate; they are
      // not the authoritative source records below.
      window.navSourceSnapshot=()=>JSON.stringify({gateIds:state.gates.map(g=>[g.id,g.cards.map(c=>c.id)]),pageCard:state.gates.find(g=>g.id==='gate-1').cards.find(c=>c.id==='card-24'),products:state.project.catalogItemsV189,goals:state.project.companyGoalsV360,campaigns:state.gate4Production.campaigns,
        evaluation:[state.gate5.campaignRegistry,state.gate5.periodSnapshots,state.gate5.links,state.gate5.goals,state.gate5.yandexDirect.imports],
        forecasts:Object.entries(state.gate8Forecast.byProduct).map(([id,v])=>[id,v.history]),tasks:state.gate7Journal.tasks,calendar:state.gate6Calendar.entries});
      nowGuideMarkWorkspaceChanged();renderGateNav({recalculate:false});
      window.navSourcesBefore=navSourceSnapshot();
      window.navSourceChanges=()=>{const out=[];const walk=(a,b,path)=>{if(JSON.stringify(a)===JSON.stringify(b))return;if(!a||!b||typeof a!=='object'||typeof b!=='object'){out.push({path,before:a,after:b});return}for(const k of new Set([...Object.keys(a),...Object.keys(b)]))walk(a[k],b[k],path+'.'+k)};walk(JSON.parse(navSourcesBefore),JSON.parse(navSourceSnapshot()),'source');return out};
      return true;
    })()`);
    const inspect=key=>evaluate(`(()=>{
      const i=nowGuideDisplayedPath.find(i=>i.key===${JSON.stringify(key)});
      const n=i?.kind==='calendar'?document.querySelector('[data-g6-day-content] [data-g6-calendar-event="'+CSS.escape(i.eventId)+'"] > summary'):i&&nowGuideFindNode(i);
      const r=n?.getBoundingClientRect(),style=n&&getComputedStyle(n),parents=[];
      for(let p=n;p&&p!==els.contentArea;p=p.parentElement){if(p.matches('details:not([open]),[hidden],.is-collapsed,.gate0-section-content-hidden')||getComputedStyle(p).display==='none')parents.push(p.outerHTML.slice(0,230));}
      return{key:${JSON.stringify(key)},gate:i?.gateId,id:i?.id,kind:i?.kind,scope:i?.scope,active:activeGateId,rendered:guruRenderedGateId,node:!!n,visible:!!r&&r.width>0&&r.height>0&&r.top>=0&&r.bottom<=innerHeight,rect:r?.toJSON(),parents,highlight:!!n?.classList.contains('now-guide-highlight'),outline:style?.outlineWidth,scrollMargin:style?.scrollMarginTop,counts:{...navCounts},latency:navRevealMs[0],errors:[...smokeErrors],pending:nowGuideNavigationSnapshotActive};
    })()`);
    for(const scope of ['company','product']){
      await click('[data-now-scope='+scope+']');
      const keys=await evaluate(`nowGuideDisplayedPath.filter((i,index,path)=>!${JSON.stringify(process.env.GURU_NOW_NAV_QUICK==='1')}||path.findIndex(r=>r.gateId===i.gateId)===index||['stage','forecast','calendar'].includes(i.kind)).map(i=>i.key)`);
      for(const k of keys){
        const item=await evaluate('nowGuideDisplayedPath.find(i=>i.key==='+JSON.stringify(k)+')');
        // Prepare a genuinely collapsed destination. This affects only the
        // synthetic DOM and lets the assertion detect a visible summary whose
        // contents remain hidden after a supposedly successful jump.
        if(await evaluate('activeGateId==='+JSON.stringify(item.gateId)+'&&guruRenderedGateId===activeGateId')){
          await evaluate(`(()=>{for(const d of els.contentArea.querySelectorAll('details[open]'))d.open=false;return true})()`);
          await wait(20);
        }
        if(!await evaluate('document.getElementById("appShell").classList.contains("sidebar-open")'))await click('#sidebarToggle');
        const disclosure='[data-now-disclosure="'+item.gateId+'"]';
        if(await evaluate('document.querySelector('+JSON.stringify(disclosure)+')?.getAttribute("aria-expanded")==="false"'))await click(disclosure);
        const selector='[data-now-step='+JSON.stringify(k)+']';
        const started=performance.now();await click(selector);
        await waitFor('activeGateId==='+JSON.stringify(item.gateId)+'&&guruRenderedGateId===activeGateId');
        await evaluate('new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))');
        // The old implementation polls at 75ms. Observe its final state as
        // well as latency instead of masking a missing node with a long wait.
        await wait(180);
        const row=await inspect(k);row.wallMs=performance.now()-started;
        row.pass=row.active===item.gateId&&row.node&&row.visible&&!row.parents.length&&row.highlight&&row.outline==='3px'&&row.scrollMargin==='90px';
        const sourceChanges=await evaluate('navSourceChanges()');row.sourceChanges=sourceChanges.map(c=>c.path);
        if(row.sourceChanges.length&&!report.firstSourceChange){report.firstSourceChange={key:k,changes:sourceChanges};console.log('SOURCE CHANGE '+JSON.stringify(report.firstSourceChange).slice(0,3000));}
        report.samples.push(row);
        if(!row.pass)console.log('NAV FAIL '+JSON.stringify({...row,sourceChanges:undefined,parents:row.parents.map(p=>p.slice(0,100))}));
      }
    }
    if(process.env.GURU_NOW_NAV_OUTPUT)fs.writeFileSync(process.env.GURU_NOW_NAV_OUTPUT,JSON.stringify(report,null,2));
    if(!process.env.GURU_NOW_NAV_AUDIT){
      assert.equal(await evaluate('navSourcesBefore===navSourceSnapshot()'),true,'all source bytes survive navigation');
      // Native keyboard repeat and Back/Next on the mounted Gate retain DOM.
      await click('[data-now-scope=company]');
      await evaluate(`(()=>{const p=nowGuideDisplayedPath;nowGuideSelect(p[0],p);return true})()`);
      await waitFor('activeGateId==="gate-0"&&guruRenderedGateId==="gate-0"');
      await evaluate('new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))');
      const firstKey=await evaluate('nowGuideReviewKey');
      await evaluate('window.navKeptRoot=els.contentArea.firstChild;window.navKeptControls=[...els.contentArea.querySelectorAll("input,textarea,select")];true');
      for(const action of ['Enter',' ']){
        if(!await evaluate('document.getElementById("appShell").classList.contains("sidebar-open")'))await click('#sidebarToggle');
        const selector='[data-now-step='+JSON.stringify(firstKey)+']';
        await evaluate('document.querySelector('+JSON.stringify(selector)+').focus();true');await press(action);
        await evaluate('new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))');
        const check=await inspect(firstKey);assert(check.highlight&&check.visible&&!check.parents.length,'keyboard jump '+action);
      }
      await click('[data-now-next]');await click('[data-now-prev]');
      assert.equal(await evaluate('nowGuideReviewKey'),firstKey);
      assert.equal(await evaluate('els.contentArea.firstChild===navKeptRoot&&navKeptControls.every(n=>n.isConnected)'),true,'same Gate preserves form controls');
      // Hold only queued frames, issue actual navigation functions, then
      // release: returning to an equal context must not revive an old intent.
      report.races=await evaluate(`(async()=>{
        const out=[];const real=requestAnimationFrame;let jobs=[];
        const hold=()=>{jobs=[];window.requestAnimationFrame=cb=>(jobs.push(cb),jobs.length)};
        const release=async()=>{window.requestAnimationFrame=real;for(const cb of jobs)cb(performance.now());await new Promise(r=>real(()=>real(r)))};
        nowGuideSetScope('product');guruNavigateToGate('gate-3');await new Promise(r=>real(()=>real(r)));
        hold();nowGuideSelect(nowGuideDisplayedPath.find(i=>i.kind==='stage'),nowGuideDisplayedPath);
        const node=nowGuideHighlightedNode;const a=nowGuideNavigationTicket;
        nowGuideSetScope('company');nowGuideSetScope('product');node.classList.remove('now-guide-highlight');
        await release();out.push({name:'scope A-B-A',pass:nowGuideNavigationTicket>a&&!node.classList.contains('now-guide-highlight')});
        hold();nowGuideSelect(nowGuideDisplayedPath.find(i=>i.kind==='stage'),nowGuideDisplayedPath);
        const n=nowGuideHighlightedNode,b=nowGuideNavigationTicket;
        guruNavigateToGate('gate-1');guruNavigateToGate('gate-3');n.classList.remove('now-guide-highlight');
        await release();out.push({name:'native Gate away-back',pass:nowGuideNavigationTicket>b&&!n.classList.contains('now-guide-highlight')});
        g6CalendarSetView({scope:'company',productId:'',date:g6CalendarClock().day,tool:''});
        hold();const calendar=nowGuideDisplayedPath.find(i=>i.kind==='calendar');nowGuideSelect(calendar,nowGuideDisplayedPath);
        const c=nowGuideNavigationTicket;nowGuideSetScope('company');await release();
        out.push({name:'pending calendar scope',pass:nowGuideNavigationTicket>c&&nowGuideArea().scope==='company'&&document.querySelector('[data-g6-unified]').g6Calendar.view.scope==='company'});
        // A direct native calendar source still opens after guide wrappers.
        g6CalendarOpenEvent('visual-event-product',g6CalendarClock().day,'visual-p0');
        await new Promise(r=>real(()=>real(r)));
        out.push({name:'native calendar source',pass:!!document.querySelector('[data-g6-day-content] [data-g6-calendar-event="visual-event-product"][open]')});
        return out;
      })()`);
      for(const race of report.races)assert(race.pass,race.name);
      assert.equal(await evaluate('navSourcesBefore===navSourceSnapshot()'),true,'source links and history survive races');
      // Edit through the existing field and commit through the actual guard.
      await click('#projectBtn');await waitFor('document.querySelector("[data-passport-company] [data-passport-field=description]")');
      await click('[data-passport-company] [data-passport-field=description]');
      await page.call('Input.insertText',{text:'Навигатор: сохранить исходное изменение'});
      await click('#projectBtn');
      assert.match(await evaluate('state.project.description'),/Навигатор: сохранить исходное изменение/);
      await evaluate(`(()=>{nowGuideSetScope('product');const p=nowGuideDisplayedPath;nowGuideSelect(p.find(i=>i.kind==='forecast'),p);return true})()`);
      await waitFor('guruRenderedGateId==="gate-8"');
      const restore=await evaluate(`(async()=>{await guruFlushUiPreferenceSave({cloud:false,synchronous:true});const ok=await guruPersistStateFast({durable:true,cloud:false});if(ok!==true)throw Error('Save rejected');return{source:navSourceSnapshot(),key:nowGuideReviewKey,scope:nowGuideArea().key,padding:state.project.navSyntheticPadding?.length||0,products:state.project.catalogItemsV189.length}})()`);
      await evaluate(`(async()=>{await openProject(activeProjectId);return true})()`);
      assert.match(await evaluate('state.project.description'),/Навигатор: сохранить исходное изменение/);
      assert.equal(await evaluate('nowGuideArea().key'),restore.scope);
      assert.equal(await evaluate('nowGuideReviewKey'),restore.key);
      assert.equal(await evaluate('state.project.navSyntheticPadding?.length||0'),restore.padding);
      assert.equal(await evaluate('state.project.catalogItemsV189.length'),restore.products);
      assert.equal(await evaluate('navSourceSnapshot()'),restore.source,'durable reopen keeps the committed sources after the intentional edit');
      const restoredDisclosure='[data-now-disclosure="gate-8"]';
      if(await evaluate('document.querySelector('+JSON.stringify(restoredDisclosure)+').getAttribute("aria-expanded")==="false"'))await click(restoredDisclosure);
      await click('[data-now-step='+JSON.stringify(restore.key)+']');
      await waitFor('activeGateId==="gate-8"&&guruRenderedGateId==="gate-8"&&nowGuideHighlightedNode?.isConnected');
      await evaluate('new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))');
      const restoredTarget=await inspect(restore.key);
      assert(restoredTarget.highlight&&restoredTarget.visible&&!restoredTarget.parents.length&&restoredTarget.scrollMargin==='90px','restored step remains actionable');
      if(process.env.GURU_NOW_SCOPE_ARTIFACT){const shot=await page.call('Page.captureScreenshot',{format:'png'});fs.writeFileSync(process.env.GURU_NOW_SCOPE_ARTIFACT,Buffer.from(shot.data,'base64'));}
      report.preservation={...restore,source:undefined,sourceBytes:true,keyboard:true,controls:true,saveReopen:true,restoredTarget:true};
    }
    report.errors=await evaluate('window.smokeErrors');
    const failures=report.samples.filter(r=>!r.pass);
    if(process.env.GURU_NOW_NAV_OUTPUT)fs.writeFileSync(process.env.GURU_NOW_NAV_OUTPUT,JSON.stringify(report,null,2));
    console.log('NAV result '+JSON.stringify({build:report.build,total:report.samples.length,failed:failures.length,errors:report.errors}));
    if(!process.env.GURU_NOW_NAV_AUDIT){assert.deepEqual(report.errors,[]);assert.equal(failures.length,0,'Every native navigation jump must expand, reveal and highlight its exact target');}
    if(!failures.length&&new URL(appUrl).port==='3000')console.log('PASS working browser '+report.build);
  }
  else if(baseline){console.log(JSON.stringify(inventory));console.log('PASS baseline synthetic navigator');}
  else {
    assert.deepEqual(await evaluate('window.smokeErrors'),[]);
    // The same synthetic fixture had exactly this weighted global result
    // before the change. Scoped display must not replace its formula.
    assert.deepEqual(inventory.readiness,{total:83,done:0,ready:0,notRequired:0,inProgress:8,problem:1,notStarted:74,percent:5});
    await evaluate(`(()=>{
      state.gate7Journal.tasks[0].status='ready';
      state.gate7Journal.tasks.push({id:'now-p1',task:'Проверить услугу',status:'not_started',sectionId:'new',product_id:'visual-p1'},
        {id:'now-company',task:'Проверить компанию',status:'ready',sectionId:'done'},
        {id:'now-conflict',task:'Не назначать владельца',product_id:'visual-p0',productId:'visual-p1',sectionId:'new'});
      state.gate6Calendar.entries[0].status='cancelled';
      state.gate6Calendar.entries.forEach(row=>row.updatedAt='2026-11-19T01:00:00Z');
      const q=GATE6_QUARTERS[0];window.nowLegacyId=gate6QuarterEventKey(q.key,q.events[0].key);
      state.gate6Calendar.events={[nowLegacyId]:{decision:'not_use'}};
      state.gate6Calendar.byProduct||={};
      state.gate6Calendar.byProduct['visual-p0']={events:{[nowLegacyId]:{decision:'use',campaign:'Проверка продукта',preparation:'материалы готовы'}}};
      state.gate6Calendar.byProduct['visual-p1']={events:{[nowLegacyId]:{decision:''}}};
      nowGuideMarkWorkspaceChanged();nowGuideRender();return true;
    })()`);
    const snapshot=()=>evaluate(`nowGuideWithReadPass(()=>({area:nowGuideArea(),path:nowGuideBuildPath().map(i=>({key:i.key,gate:i.gateId,id:i.id,scope:i.scope,productId:i.productId,status:i.status})),summary:nowGuideCompletion(nowGuideBuildPath())}))`);
    const setProduct=id=>evaluate(`(()=>{const ui=state.project.gate0ScopeUiV194;ui.selectedProductId=${JSON.stringify(id)};ui.selectedCategoryId='__uncategorized__';guruV194PersistProductSelectionV1(state);nowGuideMarkWorkspaceChanged();nowGuideRender();return true})()`);
    const company=await snapshot();
    assert(company.path.every(i=>i.scope==='company'&&!i.productId));
    assert.equal(new Set(company.path.map(i=>i.gate)).size,9);
    assert(company.path.find(i=>i.id.startsWith('visual-event-company@')).status==='not_required');
    assert(company.path.find(i=>i.id==='now-company').status==='ready');
    assert(!company.path.some(i=>['card-7','card-22','card-25','now-conflict'].includes(i.id)));
    await click('[data-now-scope="product"]');
    const p0=await snapshot();
    assert(p0.path.every(i=>i.scope==='product'&&i.productId==='visual-p0'));
    assert.equal(new Set(p0.path.map(i=>i.gate)).size,9);
    assert.equal(new Set(p0.path.map(i=>i.key)).size,p0.path.length);
    assert(!p0.path.some(i=>i.id==='card-1'||i.id==='company-domain'||i.id==='now-company'));
    await setProduct('visual-p1');
    const p1=await snapshot();
    assert(p1.path.every(i=>i.productId==='visual-p1'));
    assert(!p1.path.some(i=>i.id==='visual-task'));
    assert(p0.summary.done>p1.summary.done);
    await click('[data-now-scope="company"]');
    assert.deepEqual((await snapshot()).path,company.path,'company counts/status independent of selected product');
    await evaluate(`(()=>{window.nowSaved=state;state=structuredClone(state);state.gates=[{id:'gate-7',cards:[]}];state.gate7Journal.tasks=[{id:'only-done',task:'Завершено',sectionId:'done',status:'ready'}];nowGuideMarkWorkspaceChanged();nowGuideRender();return true})()`);
    assert.match(await evaluate('document.getElementById("nowGuide").textContent'),/Все шаги области выполнены/);
    assert.equal(await evaluate('document.querySelector("#nowGuide [role=progressbar]").getAttribute("aria-valuenow")'),'100');
    await evaluate('state.gates=[];nowGuideMarkWorkspaceChanged();nowGuideRender();true');
    assert.equal(await evaluate('document.querySelector("#nowGuide [role=progressbar]").getAttribute("aria-valuenow")'),'0');
    await evaluate('state=window.nowSaved;delete window.nowSaved;nowGuideMarkWorkspaceChanged();nowGuideRender();true');
    // Source readers must leave every byte of the live workspace intact.
    assert.equal(await evaluate(`(()=>{const before=JSON.stringify(state);nowGuideWithReadPass(()=>{nowGuideScopeModel();guruProjectReadiness()});return before===JSON.stringify(state)})()`),true);
    await click('[data-now-next]');
    assert.match(await evaluate('document.querySelector("[data-now-position]").textContent'),/^Шаг 2 из /);
    await click('[data-now-prev]');
    assert.match(await evaluate('document.querySelector("[data-now-position]").textContent'),/^Шаг 1 из /);
    await click('[data-now-current]');
    assert.equal(await evaluate('nowGuideReviewKey'),await evaluate('nowGuideDisplayedPath.find(i=>!["ready","not_required"].includes(i.status)).key'));
    // Existing strategy selector updates the single canonical catalog choice.
    await evaluate('guruNavigateToGate("gate-3");true');
    await waitFor('document.querySelector("[data-g3ro-product]")');
    await evaluate(`(()=>{const s=document.querySelector('[data-g3ro-product]');s.value='visual-p0';s.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);
    await waitFor('nowGuideArea().scope==="product" && nowGuideArea().productId==="visual-p0"');
    // Exercise actual source links, retaining each scoped step in the card.
    for(const gate of ['gate-0','gate-1','gate-2','gate-4','gate-5','gate-3','gate-8','gate-6','gate-7']){
      await evaluate(`(()=>{const path=nowGuideBuildPath();nowGuideSelect(path.find(i=>i.gateId===${JSON.stringify(gate)} && (${JSON.stringify(gate)}!=='gate-7'||i.id==='visual-task') && (${JSON.stringify(gate)}!=='gate-6'||i.kind==='calendar')),path);return true})()`);
      const destination=gate==='gate-6'?'gate-4':gate;
      await waitFor(`activeGateId===${JSON.stringify(destination)} && guruRenderedGateId===${JSON.stringify(destination)}`);
      await wait(80);
      if(gate!=='gate-6')assert.equal(await evaluate(`(()=>{const i=nowGuideDisplayedPath.find(i=>i.key===nowGuideReviewKey);return !!nowGuideFindNode(i)})()`),true,'exact source node '+gate);
      else {
        await waitFor('document.querySelector("[data-g6-calendar-event=visual-event-product][open]")');
        // The current calendar selector shares the canonical catalog choice.
        await evaluate(`(()=>{const s=document.querySelector('[data-g6-calendar-view][name=productId]');s.value='visual-p1';s.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);
        await waitFor('nowGuideArea().productId==="visual-p1" && nowGuideDisplayedPath.every(i=>i.productId==="visual-p1")');
        await evaluate(`(()=>{const s=document.querySelector('[data-g6-calendar-view][name=scope]');s.value='company';s.dispatchEvent(new Event('change',{bubbles:true}));state.project.gate0ScopeUiV194.selectedProductId='visual-p0';return true})()`);
        await waitFor('nowGuideArea().scope==="company"');
        await evaluate(`(()=>{const s=document.querySelector('[data-g6-calendar-view][name=scope]');s.value='product';s.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);
        await waitFor('nowGuideArea().scope==="product" && nowGuideArea().productId==="visual-p1"');
        await evaluate(`(()=>{const s=document.querySelector('[data-g6-calendar-view][name=productId]');s.value='visual-p0';s.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);
        await waitFor('nowGuideArea().productId==="visual-p0"');
        await evaluate('guruFlushUiPreferenceSave({cloud:false,synchronous:true})');
        const before=await evaluate('nowGuideCompletion(nowGuideDisplayedPath)');
        await click('[data-g6-calendar-event=visual-event-product][data-g6-day-open] [data-g6-calendar-action=task]');
        await waitFor('nowGuideDisplayedPath.some(i=>i.kind==="task" && i.id===state.gate6Calendar.entries.find(e=>e.id==="visual-event-product").taskId)');
        assert.equal(await evaluate('nowGuideCompletion(nowGuideDisplayedPath).total'),before.total+1);
        await click('[data-g6-calendar-event=visual-event-product][data-g6-day-open] [data-g6-calendar-action=done]');
        await waitFor('nowGuideDisplayedPath.find(i=>i.eventId==="visual-event-product")?.status==="ready"');
        assert.equal(await evaluate('nowGuideCompletion(nowGuideDisplayedPath).done'),before.done+1);
        await evaluate('(()=>{const path=nowGuideBuildPath();nowGuideSelect(path.find(i=>i.kind==="event"&&i.id===nowLegacyId),path);return true})()');
        await waitFor('document.querySelector(`[data-g6-event-detail="${nowLegacyId}"][open]`)');
      }
    }
    // Native status edit refreshes the card and the source journal together.
    await waitFor('document.querySelector("[data-g7-task=visual-task] [data-g7-status-select]")');
    const doneBeforeEdit=await evaluate('nowGuideCompletion(nowGuideDisplayedPath).done');
    await evaluate(`(()=>{const s=document.querySelector('[data-g7-task=visual-task] [data-g7-status-select]');s.value='not_started';s.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);
    await waitFor('nowGuideDisplayedPath.find(i=>i.id==="visual-task")?.status==="not_started"');
    assert.equal(await evaluate('nowGuideCompletion(nowGuideDisplayedPath).done'),doneBeforeEdit-1);
    assert.equal(await evaluate('state.gate7Journal.tasks.find(i=>i.id==="now-p1").status'),'not_started');
    const last0=await evaluate('nowGuideReviewKey');
    await setProduct('visual-p1');
    await click('[data-now-next]');
    const last1=await evaluate('nowGuideReviewKey');
    await setProduct('visual-p0');
    assert.equal(await evaluate('nowGuideReviewKey'),last0);
    await setProduct('visual-p1');
    assert.equal(await evaluate('nowGuideReviewKey'),last1);
    // No fallback from an empty/invalid raw selection to the first product.
    await setProduct('');
    assert.equal((await snapshot()).path.length,0);
    assert.match(await evaluate('document.getElementById("nowGuide").textContent'),/Выберите продукт/);
    assert.equal(await evaluate('document.querySelector("[role=progressbar]").getAttribute("aria-valuenow")'),'0');
    await setProduct('visual-p1');
    await evaluate('guruFlushUiPreferenceSave({cloud:false,synchronous:true})');
    await evaluate('guruPersistStateFast({durable:true})');
    await page.call('Page.navigate',{url:appUrl});
    await waitFor('document.readyState==="complete" && typeof openProject==="function" && !document.body.inert');
    await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
    await evaluate(`(async()=>{rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();await openProject('guru-now-synthetic');return true})()`);
    await waitFor('activeProjectId==="guru-now-synthetic" && document.querySelector("[data-now-area]")');
    assert.equal(await evaluate('nowGuideArea().productId'),'visual-p1');
    assert.equal(await evaluate('nowGuideReviewKey'),last1);
    assert.equal(await evaluate('state.gate7Journal.tasks.find(i=>i.id==="visual-task").status'),'not_started');
    // A second synthetic project owns its UI state and source data.
    await evaluate(`(async()=>{const meta={id:'now-second',name:'Вторая компания',createdAt:'2026-01-02'};projects.push(meta);saveProjects();activeProjectId=meta.id;state=createFreshWorkspace(meta);guruNavigateToProject();await guruPersistStateFast({durable:true});return true})()`);
    assert.equal(await evaluate('nowGuideArea().scope'),'company');
    await click('[data-now-scope="product"]');
    assert.equal((await snapshot()).path.length,0);
    await press("Escape");
    await waitFor('!document.getElementById("appShell").classList.contains("sidebar-open")');
    await click('[data-passport-create=product] input[name=name]');
    await page.call('Input.insertText',{text:'Новая синтетическая услуга'});await press('Enter');
    await waitFor('state.project.catalogItemsV189.length===1');
    await click('[data-now-catalog]');
    await waitFor('nowGuideArea().product?.name==="Новая синтетическая услуга" && nowGuideDisplayedPath.length>0');
    assert.equal(await evaluate('nowGuideDisplayedPath.every(i=>i.productId===nowGuideArea().productId)'),true);
    await evaluate(`(async()=>{await openProject('guru-now-synthetic');return true})()`);
    assert.equal(await evaluate('nowGuideReviewKey'),last1);
    assert.equal(await evaluate('state.gate7Journal.tasks.length'),5);
    // Narrow embedded viewport and native keyboard focus on the same card.
    await page.call('Emulation.setDeviceMetricsOverride',{width:420,height:800,deviceScaleFactor:1,mobile:false});
    if(!await evaluate('document.getElementById("appShell").classList.contains("sidebar-open")'))await click('#sidebarToggle');
    await evaluate('document.querySelector("[data-now-scope=company]").focus();true');
    await press('Enter');
    assert.equal(await evaluate('nowGuideArea().scope'),'company');
    await evaluate('document.querySelector("[data-now-scope=product]").focus();true');
    await press(' ');
    assert.equal(await evaluate('nowGuideArea().scope'),'product');
    assert.equal(await evaluate('document.documentElement.scrollWidth>innerWidth'),false);
    assert.equal(await evaluate('document.getElementById("nowGuide").scrollWidth>document.getElementById("nowGuide").clientWidth'),false);
    if(process.env.GURU_NOW_SCOPE_ARTIFACT){const shot=await page.call('Page.captureScreenshot',{format:'png'});fs.writeFileSync(process.env.GURU_NOW_SCOPE_ARTIFACT,Buffer.from(shot.data,'base64'));}
    assert.deepEqual(await evaluate('window.smokeErrors'),[]);
    console.log('PASS company + two product scopes, unchanged global formula, exact Gate 0–8 links, native status synchronization, source preservation, counts, navigation, context restore, durable save/reload, two-project isolation, empty selection and 420px keyboard');
    if(browserRun&&new URL(appUrl).port==='3000')console.log('PASS working browser '+await evaluate('window.GURU_BUILD_INFO.version'));
  }
} finally {if(browserContextId)await browser?.call('Target.disposeBrowserContext',{browserContextId});page?.close();browser?.close();}

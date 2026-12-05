import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {runInNewContext, Script} from 'node:vm';

const fixture = {
  business:{period:'month',periodStart:'2025-01-01',periodEnd:'2025-01-10',volume:777,aiPlanBasis:{volume:'Устаревшая оценка'}},
  product:{name:'Ручное название',type:'product',baseMaterials:[],work:[],extraMaterials:[],qualityLoss:'',
    individual:[{id:'cost-manual',name:'Изготовление',amount:100}]},
  pricing:{actual:500,fees:0,markup:30,round:100},
  budgets:[{id:'overhead-manual',name:'Цех',category:'Производственные расходы',amount:1000}], materials:[],labor:[]
};

if (process.env.GURU_UNIT_GOAL_BROWSER !== '1') {
  const sources = await Promise.all(['platform-relations.js','app.js','gate5-optimization.js','prototip_roi_brown.html']
    .map(name=>readFile(new URL('../'+name,import.meta.url),'utf8')));
  const [relations,app,gate,html] = sources;
  const between = (text,start,end) => text.slice(text.indexOf(start),text.indexOf(end,text.indexOf(start)));
  const api = runInNewContext(
    between(relations,'const GuruBrownCalculator =','  return { UNIT_META, n, optional, dateMs, periodDays') +
    'return {withGoalPlan,preserveGoalFields,readiness,publishedEconomics,calculate};})();\n' +
    between(app,'function uv130GoalPlan(','function uv130RefreshGoalFrames(') +
    between(gate,'function g5DirectProductGoals(','function g5DirectGoalSnapshot(') +
    '({api:GuruBrownCalculator,resolve:uv130GoalPlan})',
    {g5DirectGoalSnapshot: goal=>goal || null}
  );
  new Script(html.match(/<script>([\s\S]+?)<\/script>/)[1]);
  const {resolve,api:calc} = api, scope={projectId:'test',productId:'item'};
  const goal = {product_id:'item',businessGoalV1:true,metric:'sales',start:'2026-12-01',end:'2026-12-14',target:10};
  const workspace = {gate5:{goals:[{...goal,product_id:'foreign',target:99},{...goal,campaignId:'campaign',target:88},goal]}};
  const verify = model=>JSON.parse(JSON.stringify(model));
  assert.deepEqual(verify(resolve(workspace,'item')),{start:goal.start,end:goal.end,volume:10,metric:'sales'});
  const model = calc.withGoalPlan(fixture,resolve(workspace,'item'));
  assert.equal(model.business.aiPlanBasis,undefined);
  assert.equal(fixture.business.volume,777);
  assert.equal(calc.calculate(model,scope).full,200);
  assert.equal(calc.publishedEconomics(model,scope).marginPercent,60);
  assert.equal(calc.readiness(fixture,scope,resolve(workspace,'item')),'ready');
  assert.equal(calc.preserveGoalFields({...model,business:{volume:888,periodStart:'bad'}},fixture).business.volume,777);
  assert.equal(calc.preserveGoalFields(model,fixture).business.aiPlanBasis.volume,'Устаревшая оценка');
  goal.metric='leads'; goal.target=35;
  assert.equal(resolve(workspace,'item').volume,'');
  assert.equal(calc.readiness(fixture,scope,resolve(workspace,'item')),'in_progress');
  goal.plannedSales=4;
  assert.equal(calc.publishedEconomics(calc.withGoalPlan(fixture,resolve(workspace,'item')),scope).marginPercent,30);
  workspace.gate5.goals.push({...goal,id:'ambiguous'});
  assert.equal(resolve(workspace,'item').start,'');
  assert.equal(resolve(workspace,'unbound').volume,'');
  console.log('PASS canonical goal scope/ambiguity, financial projection, readonly preservation, readiness, inline syntax');
  process.exit(0);
}

const smoke=await readFile(new URL('./gate8-ui-integration-smoke.mjs',import.meta.url),'utf8');
const Cdp=eval('('+smoke.slice(smoke.indexOf('class Cdp {'),smoke.indexOf('\nlet browser;'))+')');
const debug='http://127.0.0.1:'+process.env.GURU_CHROME_DEBUG_PORT;
const origin=process.env.GURU_APP_URL;
assert.ok(origin && process.env.GURU_CHROME_DEBUG_PORT,'Isolated CDP and GURU_APP_URL required');
const browser=new Cdp((await(await fetch(debug+'/json/version')).json()).webSocketDebuggerUrl);
await browser.ready;
const {browserContextId}=await browser.call('Target.createBrowserContext');
let page;
try {
  const {targetId}=await browser.call('Target.createTarget',{url:'about:blank',browserContextId});
  page=new Cdp((await(await fetch(debug+'/json')).json()).find(x=>x.id===targetId).webSocketDebuggerUrl);
  await page.ready;
  await page.call('Network.enable');
  await page.call('Network.setBlockedURLs',{urls:['https://*','*/api/*','*/__guru-gpt*']});
  await page.call('Page.bringToFront');
  await page.call('Page.navigate',{url:origin});
  const read=async expression=>{
    const r=await page.call('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true});
    if(r.exceptionDetails)throw Error(r.exceptionDetails.exception?.description||r.exceptionDetails.text);
    return r.result.value;
  };
  const wait=async expression=>{
    for(let i=0;i<100;i++){if(await read(expression))return;await new Promise(r=>setTimeout(r,80));}
    throw Error('Timeout: '+expression);
  };
  await wait('document.readyState==="complete" && typeof g5CaptureGoalEdit==="function"');
  await read('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
  await read(`(()=>{
    rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();scheduleCloudSync=()=>{};scheduleProjectsCloudSync=()=>{};
    activeProjectId='synthetic-unit-goal';projects=[{id:activeProjectId,name:'Тест бизнес-цели',lifecycleStatus:'active'}];saveProjects();
    state=createFreshWorkspace(projects[0]);state.project.id=activeProjectId;
    state.project.productRegistryV185=[{id:'cat',name:'Направление',manualOriginV2:true}];
    state.project.catalogItemsV189=[{id:'fixture',name:'Тестовый товар',continuum:'pure_product'},{id:'service',name:'Тестовая услуга',continuum:'pure_service'}];
    megaPlatformCategoryStore(state).categoryIdsByProduct={fixture:['cat'],service:['cat']};
    const goal=(id, metric, target)=>({id:'goal-'+id,product_id:id,businessGoalV1:true,metric,targetValue:target,periodStart:'2026-12-01',deadline:'2026-12-14'});
    (state.gate5 ||= gate5BlankState()).goals=[goal('fixture','sales',5),goal('service','revenue',9000)];
    state.gate5.goals[0].goalEditorV1={mode:'weekly',metric:'sales',start:'2026-12-01',weeks:'2',budget:'',details:{sales:{weekly:'5'}}};
    state.gate5.goals[0].targetValue=10;
    state.gate5.goals[1].plannedSales=12;
    guruV194Ui(state).selectedCategoryId='cat';guruV194Ui(state).selectedProductId='fixture';
    getGate1AccordionState().subblocks.unit_economics=true;els.launcher.hidden=true;els.appShell.hidden=false;activeView='gate';
    window.showGate=(id,product='fixture')=>{guruV194Ui(state).selectedProductId=product;activeGateId=id;renderGate();};
    window.frame=()=>document.querySelector('iframe[data-unit-calculator-product="'+guruV194SelectedProduct(state).id+'"]');
    window.api=()=>frame()?.contentWindow?.GuruUnitAssistant;
    window.calcDoc=()=>frame().contentDocument;
    window.unitItem=()=>ensureUnitV130().items.find(item=>item.product_id==='fixture');
    window.unitKey=()=>GuruBrownCalculator.storageKey(uv130CalculatorKey(unitItem()));
    window.raw=()=>JSON.parse(localStorage.getItem(unitKey()));
    window.input=(doc,selector,value,event='input')=>{const el=doc.querySelector(selector);if(!el)throw Error(selector);el.value=value;el.dispatchEvent(new Event(event,{bubbles:true}));};
    window.goalForm=()=>document.querySelector('[data-g5-direct-goal]');
    window.setGoal=(field,value,event='input')=>input(document,'[data-g5-direct-goal] [name="'+field+'"]',value,event);
    window.saveGoal=async()=>{goalForm().dispatchEvent(new Event('submit',{bubbles:true,cancelable:true}));return await g5GoalWritesInFlight.get(activeProjectId);};
    unitItem().steps.ltv={ltv:'2000',avgPurchases:'4',repeatPeriod:'месяц'};
    localStorage.setItem(unitKey(),JSON.stringify(${JSON.stringify(fixture)}));
    showGate('gate-1');return true;
  })()`);
  await wait('api()?.snapshot().model.business.volume===10');
  const first=await read(`({plan:api().snapshot().model.business,full:api().snapshot().calculation.full,
    inherited:calcDoc().querySelectorAll('[data-value-kind="inherited"] output').length,
    edit:api().snapshot().fields.filter(f=>f.id.startsWith('business.')).length,
    margins:[gate8ExactEconomicsV230('fixture').marginPercent,g4ReadUnitEconomics('fixture').marginPercent]})`);
  assert.equal(first.plan.periodStart,'2026-12-01');assert.equal(first.plan.periodEnd,'2026-12-14');
  assert.equal(first.full,200);assert.equal(first.inherited,3);assert.equal(first.edit,0);
  assert.deepEqual(first.margins,['60','60']);
  assert.equal(await read('raw().business.volume'),777);

  // Try a synthetic native edit, an AI commit, another calculator backup and an AI undo.
  assert.equal(await read(`(()=>{
    const doc=calcDoc(),field=doc.createElement('input');
    field.dataset.path='business.volume';field.value='888';doc.body.append(field);
    field.dispatchEvent(new Event('input',{bubbles:true}));field.remove();
    try { api().commit([{id:'business.volume',value:'888'}],api().snapshot().serialized); }
    catch { return api().snapshot().model.business.volume; }
  })()`),10);
  await read(`(()=>{
    const control=calcDoc().querySelector('#importFile'),win=frame().contentWindow;
    const model=${JSON.stringify(fixture)};model.business.volume=999;model.business.periodEnd='2028-01-01';
    const dt=new win.DataTransfer();dt.items.add(new win.File([JSON.stringify(model)],'fixture.json',{type:'application/json'}));
    control.files=dt.files;control.dispatchEvent(new Event('change'));
    return true;
  })()`);
  await wait('calcDoc().querySelector("#importFile").value===""');
  assert.equal(await read('raw().business.volume'),777);
  assert.deepEqual(await read('raw().product.individual.map(r=>r.id)'),['cost-manual']);
  assert.equal(await read(`(()=>{
    const snapshot=api().snapshot();
    const update=api().commit([{id:'pricing.actual',value:'550'}],snapshot.serialized);
    return api().undo(update.before,update.after);
  })()`),true);
  assert.equal(await read('raw().pricing.actual'),500);
  assert.equal(await read('api().snapshot().model.business.volume'),10);

  // The actual source button selects and opens the product goal.
  await read('calcDoc().querySelector("[data-action=goal]").click();true');
  await wait('activeGateId==="gate-0" && goalForm()?.dataset.g5DirectGoal==="fixture"');
  assert.equal(await read('goalForm().querySelector("[data-g5-goal-row=plannedSales]").hidden'),true);
  assert.equal(await read(`(async()=>{setGoal('target',10);setGoal('start','2026-12-02');return await saveGoal()})()`),true);
  assert.equal(await read('state.gate5.goals.find(g=>g.id==="goal-fixture").targetValue'),20);
  assert.equal(await read('Boolean(frame())'),false);
  assert.deepEqual(await read(`[gate8ExactEconomicsV230('fixture').marginPercent,g4ReadUnitEconomics('fixture').marginPercent,
    g5EvalContext(state,'fixture',false).unitEconomics[0].steps.margin.marginPct,uv130GoalPlan(state,'fixture').end]`),
  ['70','70','70','2026-12-15']);
  assert.match(await read("g4MessageProductFacts(guruV194Product('fixture',state),state).ltv.value"),/маржа 70/);
  assert.equal(await read(`(async()=>{setGoal('mode','range','change');setGoal('metric','leads','change');setGoal('target',35);
    setGoal('end','2026-12-20');return await saveGoal()})()`),true);
  assert.deepEqual(await read(`[uv130GoalPlan(state,'fixture').volume,gate8ExactEconomicsV230('fixture').marginPercent]`),['','']);
  assert.equal(await read(`(async()=>{setGoal('plannedSales',4);return await saveGoal()})()`),true);
  assert.deepEqual(await read(`[uv130GoalPlan(state,'fixture').volume,gate8ExactEconomicsV230('fixture').marginPercent]`),[4,'30']);
  assert.equal(await read(`(async()=>{const id=activeProjectId;await showLauncher();await openProject(id);showGate('gate-1');return true})()`),true);
  await wait('api()?.snapshot().model.business.volume===4');
  assert.equal(await read('api().snapshot().calculation.full'),350);
  assert.equal(await read('raw().business.volume'),777);
  assert.deepEqual(await read('[raw().product.individual[0].id,raw().budgets[0].id]'),['cost-manual','overhead-manual']);
  await read("showGate('gate-1','service');true");
  await wait('api()?.snapshot().productId==="service"');
  assert.equal(await read('api().snapshot().model.business.volume'),12);
  await read("showGate('gate-0','service');true");
  await wait('goalForm()?.dataset.g5DirectGoal==="service"');
  assert.equal(await read('goalForm().elements.plannedSales.value'),'12');
  assert.equal(await read(`(async()=>{setGoal('description','Уточнение услуги');return await saveGoal()})()`),true);
  assert.equal(await read("uv130GoalPlan(state,'service').volume"),12);
  await read("showGate('gate-1');true");
  await wait('api()?.snapshot().productId==="fixture"');
  console.log('PASS source editor, weekly total, non-sales metric, linked finance without iframe, import/AI, durable reopening, product isolation');

  await read(`['materials','labor','baseMaterials','work','extraMaterials'].forEach(kind=>calcDoc().querySelector('[data-add="'+kind+'"]').click());true`);
  for(const width of [1240,390]){
    await page.call('Emulation.setDeviceMetricsOverride',{width,height:820,deviceScaleFactor:1,mobile:false});
    await wait('Math.abs(frame().clientHeight-calcDoc().querySelector("main").getBoundingClientRect().height)<2');
    const bad=await read(`(()=>{
      const doc=calcDoc();
      const bounds=el=>el.getBoundingClientRect();
      return [...doc.querySelectorAll('#calculator :is(input,select,output)')].flatMap(control=>{
        const f=control.closest('.field'),title=f?.querySelector(':scope > span'),hint=f?.querySelector(':scope > small');
        return !title?.textContent.trim() || !hint?.textContent.trim() ||
          bounds(title).bottom>bounds(hint).top || bounds(hint).bottom>bounds(control).top ||
          Math.abs(bounds(title).left-bounds(control).left)>1 || bounds(control).right>doc.documentElement.clientWidth+1
          ? [control.dataset.path||title?.textContent] : [];
      });
    })()`);
    assert.deepEqual(bad,[],`fields at ${width}px`);
  }
  console.log('PASS labelled vertical fields, dynamic material/labor rows and iframe size at 1240/390 px');

  // A verified calculator cannot be silently overwritten by applying a Gate 8 what-if scenario.
  await read(`['materials','labor','baseMaterials','work','extraMaterials'].forEach(kind=>calcDoc().querySelector('[data-remove="'+kind+'"]').click());
    showGate('gate-8');const gate8=ensureGate8Workspace();gate8.manual={...gate8.manual,averageCheck:'900',margin:'95'};
    g8ApplyManualToProject();true`);
  assert.match(await read('ensureGate8Workspace().message'),/задаёт калькулятор/);
  assert.equal(await read('raw().pricing.actual'),500);
  const build=await read('window.GURU_BUILD_INFO.version');
  if(new URL(origin).port==='3000')console.log('PASS working browser '+build);
  else console.log('PASS staged browser '+build);
} finally {
  await browser.call('Target.disposeBrowserContext',{browserContextId});
  page?.close();browser.close();
}

import assert from 'node:assert/strict';
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import vm from 'node:vm';
const source=await readFile(new URL('./gate8-ui-integration-smoke.mjs',import.meta.url),'utf8');
const Cdp=eval('('+source.slice(source.indexOf('class Cdp {'),source.indexOf('\nlet browser;')).replace('}, 20000);','}, 60000);')+')');
const origin=process.env.GURU_APP_URL||'http://127.0.0.1:3897/';
const port=process.env.GURU_CHROME_DEBUG_PORT||'9480';
const pause=ms=>new Promise(r=>setTimeout(r,ms));
let browser,page,context;
const evaluate=async expression=>{const r=await page.call('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true}).catch(error=>{throw Error(expression.slice(0,120)+' · '+error.message);});if(r.exceptionDetails)throw Error(r.exceptionDetails.exception?.description||r.exceptionDetails.text);return r.result.value};
const until=async expression=>{for(let i=0;i<100;i++){if(await evaluate(`Boolean(${expression})`))return;await pause(100)}throw Error('Timeout: '+expression)};
const navigate=async path=>{await page.call('Page.navigate',{url:new URL(path,origin).href});await until('document.readyState === "complete" && document.querySelector("#calculator [data-path]")')};
const set=async(path,value)=>evaluate(`(()=>{const e=document.querySelector('[data-path="${path}"]');if(!e)throw Error('Missing ${path}');for(let a=e.parentElement;a;a=a.parentElement)if(a.tagName==='DETAILS')a.open=true;e.focus();e.value=${JSON.stringify(String(value))};e.dispatchEvent(new Event('input',{bubbles:true}));return true})()`);
const click=async selector=>evaluate(`(()=>{const e=document.querySelector(${JSON.stringify(selector)});if(!e)throw Error('Missing '+${JSON.stringify(selector)});e.click();return true})()`);
const result=()=>evaluate(`document.querySelector('.recommended output').textContent`);
const groups=[];
await mkdir(new URL('../artifacts/',import.meta.url),{recursive:true});
try{
 const v=await(await fetch(`http://127.0.0.1:${port}/json/version`)).json();browser=new Cdp(v.webSocketDebuggerUrl);await browser.ready;
 ({browserContextId:context}=await browser.call('Target.createBrowserContext'));
 const {targetId}=await browser.call('Target.createTarget',{url:'about:blank',browserContextId:context});
 const targets=await(await fetch(`http://127.0.0.1:${port}/json`)).json();page=new Cdp(targets.find(x=>x.id===targetId).webSocketDebuggerUrl);await page.ready;
 await page.call('Runtime.enable');await page.call('Page.enable');await page.call('Network.enable');
 await page.call('Network.setBlockedURLs',{urls:['https://*','http://*/api/*']});
 await page.call('Emulation.setDeviceMetricsOverride',{width:1440,height:1000,deviceScaleFactor:1,mobile:false});
 await page.call('Page.addScriptToEvaluateOnNewDocument',{source:`window.__messages=[];window.addEventListener('message',e=>{if(e.data?.type==='guru-brown-calculator-data')window.__messages.push(e.data)});`});
 if(process.env.GURU_SMOKE_PHASE==='ai'){
 await page.call('Network.setBlockedURLs',{urls:['https://*','http://*/api/*','http://*/__guru-gpt-fill*']});
 await page.call('Page.navigate',{url:origin});await until('document.readyState==="complete" && typeof guruAiUnitOpen==="function"');
 await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
 await evaluate(`(()=>{
  rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();scheduleCloudSync=()=>{};scheduleProjectsCloudSync=()=>{};
  activeProjectId='synthetic-ai-unit';projects=[{id:activeProjectId,name:'Искусственная ИИ-экономика',lifecycleStatus:'active',createdAt:new Date().toISOString()}];state=createFreshWorkspace({id:activeProjectId,name:projects[0].name});state.project.id=activeProjectId;
  state.project.productRegistryV185=[{id:'ai-category',name:'Искусственное направление',manualOriginV2:true}];
  state.project.catalogItemsV189=[{id:'ai-goat',name:'Символ 2027 года «Коза»',continuum:'pure_product'},{id:'ai-service',name:'Искусственная услуга',continuum:'pure_service'}];
  megaPlatformCategoryStore(state).categoryIdsByProduct={'ai-goat':['ai-category'],'ai-service':['ai-category']};
  state.project.gate0ScopedValuesV194=[{id:'ai-segment',project_id:activeProjectId,field:'segments',scope:'project',category_id:'',product_id:'',value:'Покупатели искусственных подарков',is_primary:true}];
  guruV194Ui(state).selectedCategoryId='ai-category';guruV194Ui(state).selectedProductId='ai-goat';g1pcFindCard('card-24').pageRows=[];state.unitV130={items:[]};ensureUnitV130();
  getGate1AccordionState().subblocks.unit_economics=true;els.launcher.hidden=true;els.appShell.hidden=false;activeView='gate';activeGateId='gate-1';renderGate();return true;
 })()`);
 await until(`document.querySelector('iframe[data-unit-calculator-product="ai-goat"]')?.contentWindow?.GuruUnitAssistant`);
 const frame=async expression=>evaluate(`document.querySelector('iframe[data-unit-calculator-product="'+guruV194SelectedProduct(state).id+'"]').contentWindow.eval(${JSON.stringify(expression)})`);
 const native=()=>frame('GuruUnitAssistant.snapshot()');
 const frameSet=async(path,value)=>frame(`(()=>{const e=document.querySelector('[data-path="${path}"]');e.value=${JSON.stringify(String(value))};e.dispatchEvent(new Event('input',{bubbles:true}));return true})()`);
 const baseModel={business:{period:'month',periodStart:'2026-11-01',periodEnd:'2026-11-30',volume:'',equipment:'legacy-kept',wip:'',receivables:'',otherAssets:'',payables:'',advances:''},materials:[],labor:[],budgets:[],product:{name:'Символ 2027 года «Коза»',type:'product',baseMaterials:[],work:[],extraMaterials:[],individual:[{id:'ai-existing-cost',name:'Готовая себестоимость',amount:1000}],qualityLoss:''},pricing:{markup:100,fees:0,round:100,actual:''}};
 const seedCalc=async model=>{await frame(`localStorage.setItem('brown-roi-calculator-v1:'+GuruUnitAssistant.snapshot().key,${JSON.stringify(JSON.stringify(model))});location.reload();true`);await until(`document.querySelector('iframe[data-unit-calculator-product="'+guruV194SelectedProduct(state).id+'"]').contentWindow?.GuruUnitAssistant`);await pause(150)};
 await seedCalc(baseModel);
 const installMock=()=>evaluate(`(()=>{
  window.__aiCalls=[];const realFetch=window.fetch;
  window.fetch=async(input,options={})=>{
    const url=new URL(typeof input==='string'?input:input.url,location.href);
    if(url.pathname!=='/__guru-gpt-fill')return realFetch(input,options);
    if(options.method!=='POST')return new Response(JSON.stringify({known:false}));
    const body=JSON.parse(options.body);window.__aiCalls.push(body);
    const result=await window.__aiReply(body);
    return new Response(JSON.stringify({ok:true,mode:body.mode,unit_profile:body.domain==='unit_economics'?1:undefined,source_autofill:body.source_autofill,...result}),{headers:{'Content-Type':'application/json'}});
  };
  window.__aiReply=body=>{
    if(body.domain==='unit_economics')return {questions:[],improvements:[]};
    return {fields:body.fields.filter(f=>f.target).map(f=>({id:f.id,value:'Искусственный товар из фетра для проверки Gate 0.',needs_confirmation:false,source_ids:[],missing:[]}))};
  };return true;
 })()`);
 await installMock();
 const readyPanel=()=>until(`document.querySelector('#guruAiPanel') && !guruAiPanelState.busy`);
 await click('[data-guru-ai-unit]');await readyPanel();
 assert.equal((await native()).serialized,JSON.stringify(baseModel));
 assert.equal(await evaluate('window.__aiCalls[0].source_autofill'),true);
 assert.equal(await evaluate("document.querySelectorAll('#guruAiPanel textarea').length"),0);
 const saveSource=(id,field,answer)=>evaluate(`guruAiSaveFactEntries(guruAiPanelState,[{id:${JSON.stringify(id)},question:${JSON.stringify(id)},answer:${JSON.stringify(answer)},field_ids:[${JSON.stringify(field)}]}]);true`);
 await saveSource('План продаж','business.volume','20 шт.');
 await click('[data-guru-ai-primary]');await readyPanel();assert.equal((await native()).model.business.volume,20);
 await until(`gate8ExactEconomicsV230('ai-goat').aov==='2000'`);assert.equal(await evaluate(`gate8ExactEconomicsV230('ai-goat').marginPercent`),'50');
 await click('[data-guru-ai-undo]');assert.equal((await native()).model.business.volume,'');
 await click('[data-guru-ai-primary]');await readyPanel();await frameSet('business.volume',26);await pause(120);
 await click('[data-guru-ai-undo]');assert.equal((await native()).model.business.volume,26);
 groups.push('no questions, source-based autofill, existing Gate8 bridge, undo protects manual edits');
 const savedGoat=(await native()).serialized;
 await evaluate(`guruV194Ui(state).selectedProductId='ai-service';renderGate();true`);await until(`document.querySelector('iframe[data-unit-calculator-product="ai-service"]')?.contentWindow?.GuruUnitAssistant`);
 const service=structuredClone(baseModel);service.business.volume=16;service.product={name:'Искусственная услуга',type:'service',baseMaterials:[],work:[{id:'ai-session',laborId:'ai-specialist',hours:1.25}],extraMaterials:[],individual:[{id:'ai-service-cost',name:'Запись',amount:50}],qualityLoss:0};service.labor=[{id:'ai-specialist',name:'Специалист',cost:'',hours:120}];service.budgets=[{id:'ai-service-ad',name:'Реклама',category:'Реклама и продажи',amount:1600}];service.pricing={markup:65,fees:6,round:10,actual:''};await seedCalc(service);
 await click('[data-guru-ai-unit]');await readyPanel();await saveSource('Оплата специалиста','labor:ai-specialist:cost','36000');
 await click('[data-guru-ai-primary]');await readyPanel();assert.equal((await native()).calculation.full,525);assert.equal((await native()).calculation.recommended,930);
 await until(`gate8ExactEconomicsV230('ai-service').aov==='930'`);
 groups.push('service source populates labor, native formula yields 525/930 and Gate8 consumes the result');
 await frameSet('business.periodStart','2026-12-01');await frameSet('business.periodEnd','2026-12-31');
 assert.equal(await evaluate('guruAiUnitContext(guruAiPanelState).confirmed_facts.length'),0,'past-period costs are not current confirmed inputs');
 assert(await evaluate('guruAiUnitContext(guruAiPanelState).historical_facts.length>0'));
 await frameSet('business.periodStart','2026-11-01');await frameSet('business.periodEnd','2026-11-30');
 const progressBeforeLate=await evaluate('JSON.stringify(state.project.aiUnitEconomicsV1)');
 await evaluate(`window.__normalReply=window.__aiReply;window.__aiReply=body=>new Promise(resolve=>window.__lateReply=resolve);true`);await click('[data-guru-ai-primary]');await until('window.__lateReply');
 await evaluate(`guruV194Ui(state).selectedProductId='ai-goat';renderGate();window.__lateReply({questions:[],improvements:[],conflicts:[]});true`);await until('!guruAiPanelState.busy');
 assert.equal(await evaluate('JSON.stringify(state.project.aiUnitEconomicsV1)'),progressBeforeLate,'late AI result cannot write another product');
 await evaluate(`window.__aiReply=window.__normalReply;guruV194Ui(state).selectedProductId='ai-service';renderGate();true`);
 groups.push('late model response after switching product cannot alter workspace/progress or another product');
 // The adjacent Gate0 keeps its own draft and acceptance workflow.
 await evaluate(`activeGateId='gate-0';renderGate();true`);await evaluate('guruAiPanelOpen().then(()=>true)');await readyPanel();
 assert.notEqual(await evaluate('guruAiPanelState.domain'),'unit');await click('[data-guru-ai-primary]');await readyPanel();
 assert.equal(await evaluate('guruAiReviewOf(guruAiPanelState).draftV3'),true);
 assert.match(await evaluate("JSON.stringify(guruAiTexts('ai-service').value)"),/Искусственный товар из фетра/);
 groups.push('Gate0 draft and product scope remain independent of unit autofill');
 await evaluate(`activeGateId='gate-1';renderGate();true`);await until(`document.querySelector('iframe[data-unit-calculator-product="ai-service"]')?.contentWindow?.GuruUnitAssistant`);
 const beforeIds=await evaluate(`state.gates.map(g=>({id:g.id,cards:g.cards.map(c=>c.id)}))`);const beforeAi=await evaluate('JSON.stringify(state.project.aiUnitEconomicsV1)');
 await evaluate(`(async()=>{await guruPersistStateFast({force:true});saveProjects();return true})()`);const time=await evaluate('performance.timeOrigin');await evaluate('document.activeElement?.blur();void guruReloadAfterSave();true');await until(`performance.timeOrigin!==${time} && document.readyState==='complete' && typeof guruAiUnitOpen==='function'`);
 // The managed update may cross an intermediate document. Observe native boot in the final document.
 await until("document.readyState==='complete' && typeof _appBootstrapped!=='undefined' && _appBootstrapped && !document.body.inert");

 await evaluate(`(()=>{const raw=Object.keys(localStorage).map(k=>localStorage.getItem(k)).find(raw=>{try{return JSON.parse(raw)?.project?.id==='synthetic-ai-unit'}catch{return false}});if(!raw)throw Error('Synthetic persisted workspace missing');state=JSON.parse(raw);activeProjectId=state.project.id;setAccessState(true);scheduleCloudSync=()=>{};scheduleProjectsCloudSync=()=>{};els.launcher.hidden=true;els.appShell.hidden=false;getGate1AccordionState().subblocks.unit_economics=true;activeView='gate';activeGateId='gate-1';renderGate();return true})()`);
 await until(`document.querySelector('iframe[data-unit-calculator-product="ai-service"]')?.contentWindow?.GuruUnitAssistant`);
 assert.equal(await evaluate('JSON.stringify(state.project.aiUnitEconomicsV1)'),beforeAi);assert.deepEqual(await evaluate(`state.gates.map(g=>({id:g.id,cards:g.cards.map(c=>c.id)}))`),beforeIds);
 assert.equal((await native()).model.labor[0].cost,36000);await click('[data-guru-ai-unit]');assert(await evaluate(`guruAiScopeFacts(guruAiPanelState).some(f=>f.answer==='36000')`));
 await evaluate(`guruV194Ui(state).selectedProductId='ai-goat';renderGate();true`);await until(`document.querySelector('iframe[data-unit-calculator-product="ai-goat"]')?.contentWindow?.GuruUnitAssistant`);assert.equal((await native()).serialized,savedGoat);
 groups.push('managed update/reopen persists AI answers/proposals/undo progress, native calculators, Gate0–8/card IDs and strict product isolation');
 const shot=await page.call('Page.captureScreenshot',{format:'png',captureBeyondViewport:false});await writeFile(new URL('../artifacts/unit-ai.png',import.meta.url),Buffer.from(shot.data,'base64'));
 console.log(JSON.stringify({status:'PASS',groups,checks:groups.length,paidModelRequests:0},null,2));
 }else if(process.env.GURU_SMOKE_PHASE==='parity'){
 const fixtures=[
  {business:{period:'month',periodStart:'2026-11-01',periodEnd:'2026-11-30',volume:40,equipment:'legacy-equipment',wip:'legacy-wip',receivables:'',otherAssets:'',payables:'',advances:''},materials:[{id:'felt',name:'Фетр',cost:12000,qty:20,unit:'м²',start:8,end:2},{id:'filler',name:'Наполнитель',cost:6000,qty:12,unit:'кг',start:2,end:4}],labor:[{id:'maker',name:'Пошив',cost:48000,hours:160}],budgets:[{id:'production',name:'Аренда',category:'Производственные расходы',amount:1200},{id:'ads',name:'Реклама',category:'Реклама и продажи',amount:2400},{id:'management',name:'Управление',category:'Управление и администрация',amount:800},{id:'other',name:'Прочее',category:'Другие расходы',amount:400}],product:{name:'Символ 2027 года «Коза» · искусственный товар',type:'product',baseMaterials:[{id:'felt-unit',materialId:'felt',width:.3,length:.2,usage:'',usageUnit:'м²',loss:10},{id:'filler-unit',materialId:'filler',width:'',length:'',usage:80,usageUnit:'г',loss:20}],work:[{id:'sewing-unit',laborId:'maker',hours:.75}],extraMaterials:[{id:'ribbon',name:'Лента',cost:450,qty:30,unit:'м',usage:.25,usageUnit:'м',loss:5},{id:'beads',name:'Бусины',cost:1200,qty:200,unit:'шт.',usage:3,usageUnit:'шт.',loss:0}],individual:[{id:'packing',name:'Упаковка',amount:35.5},{id:'delivery',name:'Доставка',amount:64.5}],qualityLoss:12.5},pricing:{markup:80,fees:12.5,round:50,actual:1500}},
  {business:{period:'month',periodStart:'2026-11-01',periodEnd:'2026-11-30',volume:16,equipment:'',wip:'',receivables:'legacy-receivable',otherAssets:'',payables:'',advances:''},materials:[{id:'solution',name:'Раствор',cost:2000,qty:4,unit:'л',start:1,end:2}],labor:[{id:'specialist',name:'Специалист',cost:36000,hours:120}],budgets:[{id:'rent',name:'Помещение',category:'Производственные расходы',amount:3200},{id:'ad',name:'Продвижение',category:'Реклама и продажи',amount:1600}],product:{name:'Искусственная услуга',type:'service',baseMaterials:[{id:'solution-unit',materialId:'solution',width:'',length:'',usage:150,usageUnit:'мл',loss:5}],work:[{id:'session',laborId:'specialist',hours:1.25}],extraMaterials:[{id:'gloves',name:'Перчатки',cost:800,qty:100,unit:'шт.',usage:2,usageUnit:'шт.',loss:10}],individual:[{id:'booking',name:'Запись',amount:45.25}],qualityLoss:20},pricing:{markup:65,fees:6,round:10,actual:1800}}
 ];
 const html=await readFile(new URL('../prototip_roi_brown.html',import.meta.url),'utf8');
 const engine=await readFile(new URL('../platform-relations.js',import.meta.url),'utf8');
 const core=engine+'\n'+html.slice(html.indexOf("  const KEY="),html.indexOf('  function fieldError'));
 const calculated=fixture=>JSON.parse(vm.runInNewContext('const params=new URLSearchParams(),calculatorKey="synthetic";'+core+';JSON.stringify(calc())',{URLSearchParams,localStorage:{getItem:()=>JSON.stringify(fixture)}}));
 const inventory=()=>evaluate(`(()=>({fields:[...document.querySelectorAll('[data-path],[data-base],[data-work]')].map(e=>({path:e.dataset.path??('base:'+e.dataset.base+':'+e.dataset.key),work:e.dataset.work??'',type:e.type,options:e.tagName==='SELECT'?[...e.options].map(o=>o.value):undefined})).sort((a,b)=>JSON.stringify(a).localeCompare(JSON.stringify(b))),add:[...document.querySelectorAll('[data-add]')].map(e=>e.dataset.add).sort(),remove:[...document.querySelectorAll('[data-remove]')].map(e=>({kind:e.dataset.remove,id:e.dataset.id})).sort((a,b)=>JSON.stringify(a).localeCompare(JSON.stringify(b))),actions:[...document.querySelectorAll('[data-action]')].map(e=>e.dataset.action).sort(),outputs:Object.fromEntries([...document.querySelectorAll('[data-value-kind="calculated"]')].map(e=>[e.querySelector(':scope > span').textContent.replace(/Расчёт/g,'').trim(),e.querySelector('output').textContent]))}))()`);
 const actual=[];
 const golden=!process.env.GURU_UNIT_CAPTURE&&process.env.GURU_UNIT_GOLDEN?JSON.parse(await readFile(process.env.GURU_UNIT_GOLDEN,'utf8')):null;
 for(const [index,fixture] of fixtures.entries()){
  const key='synthetic-parity-'+index,storageKey='brown-roi-calculator-v1:'+key;
  await navigate('prototip_roi_brown.html?key='+key+'&embed=1');
  await evaluate(`localStorage.setItem(${JSON.stringify(storageKey)},${JSON.stringify(JSON.stringify(fixture))});true`);
  await navigate('prototip_roi_brown.html?key='+key+'&embed=1');
  const c=calculated(fixture);assert.equal(c.ready,true);assert.equal(c.full,index?836.9751461988304:569.4473684210526);assert.equal(c.mainCost,index?78.94736842105263:90);assert.equal(c.workCost,index?375:225);assert.equal(c.budgetPer,index?300:120);assert.equal(c.recommended,index?1470:1200);
  const inv=await inventory();assert.equal(inv.fields.length,index?40:65);assert.equal(new Set(inv.fields.map(x=>x.path+':'+x.work)).size,inv.fields.length);
  await evaluate(`window.__downloads=[];window.__downloadPromises=[];URL.createObjectURL=blob=>{window.__downloadPromises.push(blob.text().then(text=>window.__downloads.push({type:blob.type,text})));return 'blob:synthetic-capture'};HTMLAnchorElement.prototype.click=function(){};window.print=()=>{window.__printed=(window.__printed||0)+1;window.dispatchEvent(new Event('beforeprint'));window.__printOpen=[...document.querySelectorAll('details')].every(e=>e.open);window.dispatchEvent(new Event('afterprint'))};window.__alerts=[];window.alert=text=>window.__alerts.push(text);true`);
  await click('[data-action="json"]');await click('[data-action="csv"]');await evaluate('Promise.all(window.__downloadPromises).then(()=>true)');
  const downloads=await evaluate('window.__downloads');const exported=downloads.find(d=>d.type==='application/json').text;const csv=downloads.find(d=>d.type.startsWith('text/csv')).text;
  assert.deepEqual(JSON.parse(exported),fixture);
  for(const value of [c.mainCost,c.workCost,c.extraCost,c.full,c.markupPrice,c.recommended])assert(csv.includes(String(value)),'CSV has exact unrounded value '+value);
  const price=fixture.pricing.actual,finance={price,revenue:price*c.volume,profit:(price*(1-c.fee)-c.full)*c.volume,margin:(price*(1-c.fee)-c.full)/price*100,gate8Margin:(price*(1-c.fee)-(c.full-c.adPer))/price*100};
  const format=v=>Number(v).toLocaleString('ru-RU',{minimumFractionDigits:2,maximumFractionDigits:2})+' ₽';
  assert.equal(inv.outputs['Выручка за период, ₽'],format(finance.revenue));assert.equal(inv.outputs['Прибыль за период, ₽'],format(finance.profit));
  assert.equal((await evaluate('window.__messages.at(-1)')).marginPercent,finance.gate8Margin);
  actual.push({type:fixture.product.type,fixture,calculation:c,finance,inventory:inv,csv});
  if(golden){assert.deepEqual(c,golden[index].calculation,'every intermediate and rounding unchanged');assert.deepEqual(finance,golden[index].finance);assert.deepEqual(inv.fields,golden[index].inventory.fields,'all inputs/types/options retained');assert.deepEqual(inv.add,golden[index].inventory.add);assert.deepEqual(inv.remove,golden[index].inventory.remove);assert.deepEqual(inv.actions,golden[index].inventory.actions);assert.equal(csv,golden[index].csv);for(const [label,value] of Object.entries(golden[index].inventory.outputs))assert.equal(inv.outputs[label],value,'preserved output '+label)}
  // Editing detailed inputs must update the adjacent result without replacing the editor.
  const changed=structuredClone(fixture);changed.materials[0].cost+=100;
  await set('materials.0.cost',changed.materials[0].cost);
  assert.equal(await evaluate('document.activeElement.dataset.path'),'materials.0.cost');
  const changedValues=await inventory();assert.equal(changedValues.outputs['Стоимость единицы материала: '+fixture.materials[0].name],format(calculated(changed).mats[0].unitCost));
  assert.equal(changedValues.outputs['Себестоимость одной продажи, ₽'],format(calculated(changed).full));
  if(process.env.GURU_UNIT_NEW_UI)assert.equal(await evaluate(`document.querySelector('[data-path="materials.0.cost"]').closest('article').querySelector('output').textContent`),format(calculated(changed).mats[0].unitCost));
  await set('materials.0.cost',fixture.materials[0].cost);
  for(const step of [10,50,100,500]){
   await evaluate(`(()=>{const e=document.querySelector('[data-path="pricing.round"]');e.value=${JSON.stringify(String(step))};e.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);
   const variant=structuredClone(fixture);variant.pricing.round=step;
   assert.equal(await result(),format(calculated(variant).recommended));
  }
  await evaluate(`(()=>{const e=document.querySelector('[data-path="pricing.round"]');e.value=${JSON.stringify(String(fixture.pricing.round))};e.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);
  const saved=JSON.stringify(fixture);
  await set('pricing.actual',price+100);
  await navigate('prototip_roi_brown.html?key='+key+'&embed=1');assert.equal(await evaluate(`document.querySelector('[data-path="pricing.actual"]').value`),String(price+100));
  await click('[data-action="import"]');
  await evaluate(`(()=>{const e=document.querySelector('#importFile'),dt=new DataTransfer();dt.items.add(new File([${JSON.stringify(exported)}],'synthetic.json',{type:'application/json'}));e.files=dt.files;e.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);
  await until(`document.querySelector('[data-path="pricing.actual"]').value===${JSON.stringify(String(price))}`);assert.equal(await evaluate(`localStorage.getItem(${JSON.stringify(storageKey)})`),saved);
  // File input is a real FileReader path, not a replacement import handler.
  await evaluate(`(()=>{window.__alerts=[];window.alert=text=>window.__alerts.push(text);const e=document.querySelector('#importFile'),dt=new DataTransfer();dt.items.add(new File(['{}'],'invalid.json'));e.files=dt.files;e.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);await until('window.__alerts.length===1');assert.equal(await evaluate(`localStorage.getItem(${JSON.stringify(storageKey)})`),saved);
  await evaluate(`window.print=()=>{window.__printed=true;window.dispatchEvent(new Event('beforeprint'));window.__printOpen=[...document.querySelectorAll('details')].every(e=>e.open);window.dispatchEvent(new Event('afterprint'))};true`);
  const openBefore=await evaluate(`[...document.querySelectorAll('details')].map(e=>e.open)`);await click('[data-action="print"]');assert.equal(await evaluate('window.__printed'),true);
  if(process.env.GURU_UNIT_NEW_UI){assert.equal(await evaluate('window.__printOpen'),true,'print includes detailed calculations');assert.deepEqual(await evaluate(`[...document.querySelectorAll('details')].map(e=>e.open)`),openBefore);assert.deepEqual(await evaluate(`[...document.querySelectorAll('[data-phase]')].map(e=>e.dataset.phase)`),['plan','cost','pricing','results','missing']);}
  if(process.env.GURU_UNIT_NEW_UI){
   await evaluate(`window.dispatchEvent(new Event('beforeprint'));true`);
   const pdf=await page.call('Page.printToPDF',{printBackground:true,preferCSSPageSize:true});
   assert(Buffer.from(pdf.data,'base64').length>10000,'real print pipeline produces a complete PDF');
   await writeFile(new URL('../artifacts/unit-'+fixture.product.type+'-print.pdf',import.meta.url),Buffer.from(pdf.data,'base64'));
   await evaluate(`window.dispatchEvent(new Event('afterprint'));true`);
  }
  // Every row operation stays reachable; remove/add never changes untouched IDs.
  for(const kind of inv.add){const before=await evaluate(`document.querySelectorAll('[data-remove="${kind}"]').length`);await click('[data-add="'+kind+'"]');assert.equal(await evaluate(`document.querySelectorAll('[data-remove="${kind}"]').length`),before+1);await evaluate(`[...document.querySelectorAll('[data-remove="${kind}"]')].at(-1).click();true`);}
  assert.equal(await evaluate(`localStorage.getItem(${JSON.stringify(storageKey)})`),saved);
  if(process.env.GURU_UNIT_NEW_UI){await evaluate(`document.querySelectorAll('details').forEach(e=>e.open=false);true`);const shot=await page.call('Page.captureScreenshot',{format:'png',captureBeyondViewport:true});await writeFile(new URL('../artifacts/unit-'+fixture.product.type+'.png',import.meta.url),Buffer.from(shot.data,'base64'));}
  await click('[data-action="reset"]');assert.equal(await evaluate(`document.querySelectorAll('[data-remove]').length`),0);assert.equal(await evaluate(`document.querySelector('[data-path="business.volume"]').value`),'');
  groups.push(fixture.product.type+': complete fields/actions, detailed materials/labor/conversions/losses/budgets/Brown/rounding/finance/ROMI bridge, JSON/CSV/import/invalid import/print/autosave/reopen/reset and row operations');
 }
 if(process.env.GURU_UNIT_CAPTURE)await writeFile(process.env.GURU_UNIT_GOLDEN,JSON.stringify(actual,null,2));
 console.log(JSON.stringify({status:'PASS',groups,fields:actual.map(x=>x.inventory.fields.length),outputs:actual.map(x=>Object.keys(x.inventory.outputs).length),controls:actual.map(x=>({type:x.type,full:x.calculation.full,recommended:x.calculation.recommended,...x.finance}))},null,2));
 }else if(process.env.GURU_SMOKE_PHASE==='selected'){
 await page.call('Page.navigate',{url:origin});await until('document.readyState==="complete" && typeof g1pcFindCard==="function" && typeof guruGptStrategicFoundation==="function"');
 const seeded=await evaluate(`(()=>{
  rememberAccessUnlocked();setAccessState(true);scheduleCloudSync=()=>{};scheduleProjectsCloudSync=()=>{};
  activeProjectId='synthetic-selected-unit';projects=[{id:activeProjectId,name:'Проверка выбранного продукта',lifecycleStatus:'active',createdAt:new Date().toISOString()}];
  state=createFreshWorkspace({id:activeProjectId,name:projects[0].name});state.project.id=activeProjectId;
  state.project.productRegistryV185=[{id:'synthetic-category',name:'Искусственные подарки',manualOriginV2:true}];
  state.project.catalogItemsV189=[{id:'synthetic-goat',name:'Символ 2027 года «Коза»',continuum:'pure_product',source:{kind:'gate1',cardId:'card-24',rowId:'missing',rowIndex:0}},{id:'synthetic-other',name:'Символ 2027 года «Коза»',continuum:'pure_product'}];
  const relations=megaPlatformCategoryStore(state);relations.categoryIdsByProduct={'synthetic-goat':['synthetic-category'],'synthetic-other':['synthetic-category']};
  state.project.gate0ScopedValuesV194=[{id:'synthetic-segment',project_id:activeProjectId,field:'segments',scope:'project',category_id:'',product_id:'',value:'Покупатели искусственных подарков',segment_name:'Искусственный сегмент',is_primary:true},{id:'synthetic-jtbd',project_id:activeProjectId,field:'jtbd',scope:'product',category_id:'synthetic-category',product_id:'synthetic-goat',value:'Выбрать памятный искусственный подарок',is_primary:true}];
  guruV194Ui(state).selectedCategoryId='synthetic-category';guruV194Ui(state).selectedProductId='synthetic-goat';
  g1pcFindCard('card-24').pageRows=[];g1pcFindCard('card-23').pageRows=[];state.unitV130={items:[]};
  let foreignStored='';
  if(${JSON.stringify(Boolean(process.env.GURU_UNIT_CONFLICT))}){
    state.project.catalogItemsV189.reverse();
    state.unitV130.items=[{product_id:'synthetic-other',productKey:'synthetic-goat',name:'Другой сохранённый расчёт',catalogKind:'product',type:'product',steps:{revenue:{avgCheck:'8100',source:'Калькулятор цены по Брауну'},margin:{costPerUnit:'500',marginPct:'30'}}}];
    foreignStored=JSON.stringify({business:{periodStart:'',periodEnd:'',volume:''},materials:[],labor:[],budgets:[],product:{name:'Другой сохранённый расчёт',type:'product',baseMaterials:[],work:[],extraMaterials:[],individual:[{id:'saved-cost',name:'Сохранённая себестоимость',amount:500}],qualityLoss:''},pricing:{actual:8100,markup:100,fees:0,round:100}});
    localStorage.setItem('brown-roi-calculator-v1:synthetic-goat',foreignStored);
    if(${JSON.stringify(process.env.GURU_UNIT_CONFLICT==='existing')})state.unitV130.items.push({product_id:'synthetic-goat',productKey:'',name:'Коза без прежнего ключа',catalogKind:'product',type:'product',steps:{}});
  }
  const unit=ensureUnitV130().items.find(x=>x.product_id==='synthetic-goat');
  if(unit)unit.steps={sales:{salesCount:'7'},revenue:{avgCheck:'900',totalRevenue:'6300',source:'Калькулятор цены по Брауну'},margin:{marginPct:'30',marginRub:'1890'},adLimits:{allowedCpa:'750',allowedCpl:'275'},decision:{decision:UNIT_V130_DECISIONS[1][0]}};
  getGate1AccordionState().subblocks.unit_economics=true;
  els.launcher.hidden=true;els.appShell.hidden=false;activeView='gate';activeGateId='gate-1';renderGate();
  return {foreignStored,units:ensureUnitV130().items.filter(x=>x.product_id==='synthetic-goat').length,products:state.project.catalogItemsV189.length,iframe:!!document.querySelector('iframe[data-brown-calculator]')};
 })()`);
 assert.equal(seeded.units,1);assert.equal(seeded.products,2);assert.equal(seeded.iframe,true);
 await evaluate(`gate1FilterUiState(state).gate1FilterShowAllV221=true;renderGate();true`);
 assert.equal(await evaluate(`document.querySelectorAll('.uv130-direction-card').length`),1,'direction remains available in all-products view');
 await evaluate(`gate1FilterUiState(state).gate1FilterShowAllV221=false;renderGate();true`);
 await until(`document.querySelector('iframe[data-brown-calculator]')?.contentDocument?.querySelector('[data-phase="results"]')`);
 const frameEval=async expression=>evaluate(`(()=>{const w=document.querySelector('iframe[data-brown-calculator]').contentWindow;return w.eval(${JSON.stringify(expression)})})()`);
 const frameSet=async(path,value)=>frameEval(`(()=>{const e=document.querySelector('[data-path="${path}"]');e.value=${JSON.stringify(String(value))};e.dispatchEvent(new Event('input',{bubbles:true}));return true})()`);
 const frameClick=async selector=>frameEval(`document.querySelector(${JSON.stringify(selector)}).click();true`);
 assert.equal(await evaluate(`document.querySelectorAll('.uv130-direction-card').length`),0,'selected product has no large direction card');
 const outerSummary=await evaluate(`[...document.querySelectorAll('[data-unit-saved-summary] tbody tr')].map(row=>[...row.cells].map(cell=>cell.textContent))`);
 assert.equal(outerSummary.length,1);assert.deepEqual(outerSummary[0].slice(1,6),['7','6300','1890','750','275']);assert.equal(outerSummary[0][6],await evaluate('UNIT_V130_DECISIONS[1][1]'));
 const initial=await evaluate(`(()=>{const u=ensureUnitV130().items.find(x=>x.product_id==='synthetic-goat');return {source:u.steps.revenue.avgCheck,text:document.querySelector('[data-unit-product-id="synthetic-goat"]').textContent,frames:document.querySelectorAll('iframe[data-brown-calculator]').length,rows:g1pcFindCard('card-24').pageRows.filter(x=>x.catalogItemIdV189==='synthetic-goat').length}})()`);
 assert.equal(initial.frames,1);assert.equal(initial.rows,0);assert.equal(initial.source,'900');assert.match(initial.text,/Покупатели искусственных подарков/);assert.match(initial.text,/Выбрать памятный искусственный подарок/);assert.match(initial.text,/Поисковый интент/);assert.match(initial.text,/750/);
 assert.equal(await frameEval(`document.querySelector('[data-path="business.volume"]').value`),'');assert.equal(await frameEval(`document.querySelector('[data-path="pricing.actual"]').value`),'');assert.match(await frameEval(`document.querySelector('.recommended output').textContent`),/Нет данных/);
 groups.push('real Gate 1 selected block opens one vertical calculator with missing page; Gate 0 context/old metrics preserved, unknown finances empty; existing saved sales/revenue/margin/CPA/CPL/decision remain available');
 await frameSet('business.periodStart','2026-11-01');await frameSet('business.periodEnd','2026-11-30');await frameSet('business.volume',10);await frameClick('[data-add="individual"]');await frameSet('product.individual.0.amount',1000);await frameSet('pricing.fees',0);await frameSet('pricing.markup',100);
 await until(`gate8ExactEconomicsV230('synthetic-goat').aov==='2000'`);
 assert.equal(await evaluate(`gate8ExactEconomicsV230('synthetic-goat').marginPercent`),'50');
 const calcKey=await evaluate(`ensureUnitV130().items.find(x=>x.product_id==='synthetic-goat').productKey`);
 if(seeded.foreignStored){assert.notEqual(calcKey,'synthetic-goat');assert.equal(await evaluate(`localStorage.getItem('brown-roi-calculator-v1:synthetic-goat')`),seeded.foreignStored);assert.equal(await evaluate(`gate8ExactEconomicsV230('synthetic-other').aov`),'8100');groups.push('conflicting legacy calculator key isolated; foreign storage unchanged; reverse catalog order cannot hijack Gate 8');}
 assert.match(await frameEval(`document.querySelector('.recommended output').textContent`),/2\s?000,00/);
 await click('[data-gate1-toggle-section="unit_economics"]');await click('[data-gate1-toggle-section="unit_economics"]');await until(`document.querySelector('iframe[data-brown-calculator]')?.contentDocument?.querySelector('[data-path="pricing.markup"]')`);
 assert.equal(await frameEval(`document.querySelector('[data-path="product.individual.0.amount"]').value`),'1000');
 groups.push('input recalculates; exact-ID margin/AOV reach Gate 8; closing and reopening section preserves calculator');
 await evaluate(`(()=>{const c=g1pcFindCard('card-24');c.pageRows.push({id:'synthetic-goat-page',catalogItemIdV189:'synthetic-goat',name:'Коза',contextFields:{productPrice:'4 900 ₽'}});c.pageRows.push({id:'synthetic-other-page',catalogItemIdV189:'synthetic-other',name:'Другой товар',contextFields:{productPrice:'8 100 ₽'}});const u=ensureUnitV130().items.find(x=>x.product_id==='synthetic-other');u.steps.margin={costPerUnit:'500'};guruV194Ui(state).selectedProductId='synthetic-other';renderGate();return true})()`);
 await until(`document.querySelector('iframe[data-brown-calculator]')?.contentDocument?.querySelector('[data-path="pricing.actual"]')?.value==='8100'`);
 assert.equal(await frameEval(`document.querySelector('[data-path="product.individual.0.amount"]').value`),'500');
 assert.equal(await evaluate(`document.querySelector('[data-unit-product-id]').dataset.unitProductId`),'synthetic-other');
 await evaluate(`guruV194Ui(state).selectedProductId='synthetic-goat';renderGate();true`);
 await until(`document.querySelector('iframe[data-brown-calculator]')?.contentDocument?.querySelector('[data-path="product.individual.0.amount"]')?.value==='1000'`);
 assert.equal(await frameEval(`document.querySelector('[data-path="pricing.actual"]').value`),'');
 assert.equal(await evaluate(`ensureUnitV130().items.find(x=>x.product_id==='synthetic-goat').productKey`),calcKey);
 assert.equal(await evaluate(`ensureUnitV130().items.filter(x=>x.product_id==='synthetic-goat').length`),1);
 groups.push('Gate 1 bound price and saved cost seed only new calculator; same-name products isolated; existing manual calculation not overwritten');
 const gateSnapshot=await evaluate(`(()=>{state.gates.forEach((gate,i)=>{gate._syntheticUpstreamRefs=i?[{gateId:state.gates[i-1].id,cardId:state.gates[i-1].cards?.[0]?.id||'',productId:'synthetic-goat'}]:[]});return state.gates.map(gate=>({id:gate.id,cards:(gate.cards||[]).map(card=>card.id),refs:gate._syntheticUpstreamRefs}))})()`);
 for(let gate=0;gate<=8;gate++)assert(gateSnapshot.some(row=>row.id==='gate-'+gate));
 await evaluate(`(async()=>{await guruPersistStateFast({force:true});saveProjects();return true})()`);
 const beforeReload=await evaluate('performance.timeOrigin');
 assert.equal(await evaluate('window.guruReloadAfterSave.requiresConfirmedCommit'),true);
 await evaluate(`document.activeElement?.blur();void window.guruReloadAfterSave();true`);
 await until(`performance.timeOrigin!==${beforeReload} && document.readyState==='complete' && typeof g1pcFindCard==='function'`);
 const reopened=await evaluate(`(()=>{const raw=Object.keys(localStorage).map(k=>localStorage.getItem(k)).find(raw=>{try{return JSON.parse(raw)?.project?.id==='synthetic-selected-unit'}catch{return false}});if(!raw)return null;state=JSON.parse(raw);activeProjectId=state.project.id;setAccessState(true);scheduleCloudSync=()=>{};scheduleProjectsCloudSync=()=>{};getGate1AccordionState().subblocks.unit_economics=true;els.launcher.hidden=true;els.appShell.hidden=false;activeView='gate';activeGateId='gate-1';renderGate();return {units:ensureUnitV130().items.filter(x=>x.product_id==='synthetic-goat').length,aov:gate8ExactEconomicsV230('synthetic-goat').aov}})()`);
 assert.deepEqual(reopened,{units:1,aov:'2000'});
 assert.deepEqual(await evaluate(`state.gates.map(gate=>({id:gate.id,cards:(gate.cards||[]).map(card=>card.id),refs:gate._syntheticUpstreamRefs}))`),gateSnapshot);
 groups.push('Gate0–8 and card IDs, upstream reference chains and selected product ID survive managed update byte-for-byte');
 await until(`document.querySelector('iframe[data-brown-calculator]')?.contentDocument?.querySelector('[data-path="product.individual.0.amount"]')?.value==='1000'`);
 assert.equal(await frameEval(`document.querySelector('[data-path="pricing.markup"]').value`),'100');
 groups.push('confirmed-commit managed update and reopen preserve workspace, calculator and exact product ID without duplicates');
 console.log(JSON.stringify({status:'PASS',groups,checks:groups.length},null,2));
 }else if(process.env.GURU_SMOKE_PHASE==='rounding'){
 await navigate('prototip_roi_brown.html?key=synthetic-rounding&embed=1');
 await set('business.periodStart','2026-11-01');await set('business.periodEnd','2026-11-30');await set('business.volume',1);
 await click('[data-add="individual"]');await set('product.individual.0.amount',100);await set('pricing.fees',0);await set('pricing.markup',10);await set('pricing.actual',150);
 assert.match(await result(),/200,00/);
 assert.match(await evaluate(`document.querySelector('[data-phase="results"]').innerText`),/Целевая наценка достигнута/);
 assert.doesNotMatch(await evaluate(`document.querySelector('[data-phase="results"]').innerText`),/не достигнута/);
 await set('pricing.actual',105);assert.match(await evaluate(`document.querySelector('[data-phase="results"]').innerText`),/Затраты покрыты, целевая наценка не достигнута/);
 await set('pricing.actual',90);assert.match(await evaluate(`document.querySelector('[data-phase="results"]').innerText`),/ниже безубыточности/);
 await set('pricing.actual',150);
 const shot=await page.call('Page.captureScreenshot',{format:'png',captureBeyondViewport:true});await writeFile(new URL('../artifacts/unit-rounding.png',import.meta.url),Buffer.from(shot.data,'base64'));
 console.log('PASS target markup is evaluated before rounding;100 cost/10% target/100 round/150 price is profitable;105 below target;90 below break-even');
 }else if(process.env.GURU_SMOKE_PHASE==='typing'){
 await navigate('prototip_roi_brown.html?key=synthetic-typing&embed=1');
 await evaluate(`document.querySelector('[data-path="business.volume"]').focus();true`);
 for(const text of ['0','.','5'])await page.call('Input.insertText',{text});
 const value=await evaluate(`document.querySelector('[data-path="business.volume"]').value`);
 assert.equal(value,'0.5','Character-by-character decimal input must survive recalculation');
 await page.call('Input.insertText',{text:'2'});
 assert.equal(await evaluate(`document.querySelector('[data-path="business.volume"]').value`),'0.52');
 await evaluate(`document.querySelector('[data-path="pricing.markup"]').focus();true`);
 await page.call('Input.insertText',{text:'0'});await evaluate(`document.querySelector('[data-path="pricing.fees"]').focus();true`);
 assert.equal(await evaluate(`document.querySelector('[data-path="pricing.markup"]').value`),'0');
 console.log('PASS native character-by-character decimal input, focus and zero after blur');
 }else{
 if(process.env.GURU_SMOKE_PHASE!=='card'){
 await navigate('prototip_roi_brown.html?key=synthetic-unit-a&name=Искусственный%20товар&embed=1');
 assert.match(await result(),/Нет данных/);
 assert.equal(await evaluate(`document.querySelector('[data-path="business.volume"]').value`),'');
 assert.equal(await evaluate(`document.querySelectorAll('[data-remove]').length`),0);
 assert.deepEqual(await evaluate(`[...document.querySelectorAll('[data-phase]')].map(x=>x.dataset.phase)`),['plan','cost','pricing','results','missing']);
 assert.equal(await evaluate(`document.querySelector('[data-calculator-state]').dataset.calculatorState`),'empty');
 assert.equal(await evaluate(`document.querySelector('[data-path="business.periodEnd"]').getAttribute('aria-invalid')`),'false');
 groups.push('blank: no invented values or false date error; inputs → calculations → result → conclusions');
 await set('business.periodStart','2026-11-01');await set('business.periodEnd','2026-11-30');await set('business.volume',10);
 await click('[data-add="individual"]');assert.equal(await evaluate(`document.querySelector('[data-path="product.individual.0.amount"]').value`),'');
 await set('product.individual.0.name','Себестоимость');await set('product.individual.0.amount',1000);await set('pricing.fees',0);await set('pricing.markup',0);
 assert.match(await result(),/1\s?000,00/);
 assert.equal(await evaluate(`document.activeElement.dataset.path`),'pricing.markup');
 await set('product.individual.0.amount','');assert.match(await result(),/Нет данных/);
 await set('product.individual.0.amount',-1);assert.equal(await evaluate(`document.querySelector('[data-path="product.individual.0.amount"]').getAttribute('aria-invalid')`),'true');assert.match(await result(),/Нет данных/);
 await set('product.individual.0.amount',0);assert.match(await result(),/^0,00/);
 await set('product.individual.0.amount',1000);assert.equal(await evaluate(`document.querySelector('[data-calculator-state]').dataset.calculatorState`),'ready');
 groups.push('recalculate on input; target 0 survives; absent ≠ measured 0; negative input rejected');
 await click('[data-add="budgets"]');await set('budgets.0.amount',2000);
 await evaluate(`(()=>{const e=document.querySelector('[data-path="budgets.0.category"]');e.value='Реклама и продажи';e.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);
 await set('pricing.markup',100);await set('pricing.actual',2000);await pause(100);
 await click('[data-disclosure="cost-calculations"] summary');
 assert.match(await evaluate(`document.querySelector('[data-phase="cost"]').textContent`),/Все общие бюджеты периода/);
 assert.match(await evaluate(`document.querySelector('[data-phase="cost"]').textContent`),/Бюджет на единицу: Реклама и продажи/);
 let message=await evaluate(`window.__messages.at(-1)`);assert.equal(message.aov,2000);assert.equal(message.marginPercent,50);
 await set('pricing.actual',500);await pause(100);message=await evaluate(`window.__messages.at(-1)`);assert.equal(message.marginPercent,-100);
 await set('product.individual.0.amount','');await pause(100);assert.equal((await evaluate(`window.__messages.at(-1)`)).available,false);
 await set('product.individual.0.amount',1000);await set('pricing.actual',2000);
 groups.push('parent bridge uses selected price; excludes separate ad budget; preserves negative margin; invalidates incomplete result');
 assert.match(await evaluate(`document.querySelector('[data-phase="results"]').innerText`),/Выручка за период/);
 await set('pricing.actual',1500);assert.match(await evaluate(`document.querySelector('[data-phase="results"]').innerText`),/Затраты покрыты, целевая наценка не достигнута/);
 await set('pricing.actual',500);assert.match(await evaluate(`document.querySelector('[data-phase="results"]').innerText`),/ниже безубыточности/);
 await set('pricing.actual',2000);
 const unique=await evaluate(`[...document.querySelectorAll('[data-path]')].map(x=>x.dataset.path)`);assert.equal(new Set(unique).size,unique.length);
 groups.push('plan revenue/profit visible; below-target price differs from actual loss; no duplicate editable fields');
 await evaluate(`document.querySelectorAll('details').forEach(e=>e.open=true);true`);
 await click('[data-add="materials"]');await set('materials.0.name','Тестовый материал');
 assert.equal(await evaluate(`document.querySelector('details').open`),true);
 const layout=await evaluate(`(()=>{const fields=[...document.querySelectorAll('.material-plane > .field')].map(e=>e.getBoundingClientRect());return {vertical:fields.every((e,i)=>!i||e.top>=fields[i-1].bottom),overflow:document.documentElement.scrollWidth>innerWidth+1}})()`);
 assert.equal(layout.vertical,true);assert.equal(layout.overflow,false);
 await page.call('Emulation.setDeviceMetricsOverride',{width:390,height:844,deviceScaleFactor:1,mobile:true});
 assert.equal(await evaluate(`document.documentElement.scrollWidth>innerWidth+1`),false);
 await page.call('Emulation.setDeviceMetricsOverride',{width:1440,height:1000,deviceScaleFactor:1,mobile:false});
 await click('[data-remove="materials"]');
 groups.push('vertical desktop and 390px layout; detailed section stays open during editing');
 const saved=await evaluate(`localStorage.getItem('brown-roi-calculator-v1:synthetic-unit-a')`);
 await navigate('prototip_roi_brown.html?key=synthetic-unit-b&embed=1');assert.match(await result(),/Нет данных/);
 await navigate('prototip_roi_brown.html?key=synthetic-unit-a&embed=1');
 assert.equal(await evaluate(`localStorage.getItem('brown-roi-calculator-v1:synthetic-unit-a')`),saved);
 assert.equal(await evaluate(`document.querySelector('[data-path="pricing.actual"]').value`),'2000');
 assert.deepEqual(await evaluate(`[...document.querySelectorAll('[data-action]')].map(x=>x.dataset.action)`),['json','import','csv','print','reset']);
 groups.push('reload and separate product keys preserve state; import/JSON/CSV/print/reset remain available');
 const shot=await page.call('Page.captureScreenshot',{format:'png',captureBeyondViewport:true});await writeFile(new URL('../artifacts/unit-economics.png',import.meta.url),Buffer.from(shot.data,'base64'));
 await writeFile(new URL('../artifacts/unit-ui-result',import.meta.url),JSON.stringify({status:'PASS',groups,checks:groups.length},null,2));
 }
 if(process.env.GURU_SMOKE_PHASE!=='unit'){
 await page.call('Page.navigate',{url:origin});await until('document.readyState==="complete" && typeof guruGptCardAccept==="function"');
 const seeded=await evaluate(`(()=>{
  rememberAccessUnlocked();setAccessState(true);scheduleCloudSync=()=>{};scheduleProjectsCloudSync=()=>{};
  activeProjectId='synthetic-card-link';projects=[{id:activeProjectId,name:'Искусственная карточка',lifecycleStatus:'active',createdAt:new Date().toISOString()}];
  state=createFreshWorkspace({id:activeProjectId,name:'Искусственная карточка'});state.project.id=activeProjectId;
  state.project.catalogItemsV189=[{id:'synthetic-goat',name:'Искусственная Коза',type:'product',source:{kind:'gate1',cardId:'card-24',rowId:'missing',rowIndex:0}}];
  const ui=guruV194Ui(state);ui.selectedCategoryId='__uncategorized__';ui.selectedProductId='synthetic-goat';
  const card=g1pcFindCard('card-24');card.pageRows=[];
  const acc=getGate1AccordionState();acc.cards['card-24']=true;acc.subblocks.__g1_product_pages=true;
  els.launcher.hidden=true;els.appShell.hidden=false;activeView='gate';activeGateId='gate-1';renderGate();
  return {add:!!document.querySelector('[data-g1pc-scoped-add="card-24"]'),rows:card.pageRows.filter(x=>x.catalogItemIdV189==='synthetic-goat').length,selected:guruV194SelectedProduct(state)?.id};
 })()`);
 assert.equal(seeded.rows,0);assert.equal(seeded.selected,'synthetic-goat');assert.equal(seeded.add,true);
 await click('[data-g1pc-scoped-add="card-24"]');
 const binding=await evaluate(`(()=>{const c=g1pcFindCard('card-24'),p=state.project.catalogItemsV189[0];return {rows:c.pageRows.length,row:c.pageRows[0]?.id,source:p.source.rowId,article:!!guruGptCardArticle(),targets:guruGptCardTargets().length}})()`);
 assert.equal(binding.rows,1);assert.equal(binding.source,binding.row);assert.equal(binding.article,true);assert.ok(binding.targets>0);
 await evaluate(`(()=>{const c=g1pcFindCard('card-24');gate1EnsureScopedContentV1(c,state.project.catalogItemsV189[0]);renderGate();return true})()`);
 assert.equal(await evaluate(`g1pcFindCard('card-24').pageRows.length`),1);
 groups.push('explicit Add repairs synthetic source.rowId; no render-time row creation; repeat produces no duplicate; AI fields available');
 const accepted=await evaluate(`(async()=>{
  guruGptCardOpen();const f=guruGptCardTargets().find(x=>x.key==='productHeroShortDescriptionV254');if(!f)throw Error('AI field unavailable');
  state.project.aiGate1CardV1={[guruGptCardState.productId]:{stage:'done',items:[{...f,current:f.value,value:'Искусственный текст для проверки сохранения.'}]}};
  await guruGptCardAccept([f.id]);await guruPersistStateFast({force:true});
  const row=g1pcFindCard('card-24').pageRows[0];return {value:row.contextFields?.[f.key],message:guruGptCardState.message,snapshot:JSON.stringify(state)};
 })()`);
 assert.equal(accepted.value,'Искусственный текст для проверки сохранения.');assert.match(accepted.message,/Сохранено: 1 из 1/);
 const undo=await evaluate(`(()=>{guruGptCardUndo();return g1pcFindCard('card-24').pageRows[0].contextFields?.productHeroShortDescriptionV254||''})()`);assert.equal(undo,'');
 const persistence=await evaluate(`(async()=>{
  const f=guruGptCardTargets().find(x=>x.key==='productHeroShortDescriptionV254');
  state.project.aiGate1CardV1[guruGptCardState.productId]={stage:'done',items:[{...f,current:f.value,value:'Сохранённый искусственный текст.'}]};await guruGptCardAccept([f.id]);await guruPersistStateFast({force:true});
  return {key:typeof projectStorageKey==='function'?projectStorageKey(activeProjectId):null,keys:Object.keys(localStorage).filter(k=>localStorage.getItem(k)?.includes('Сохранённый искусственный текст.'))};
 })()`);
 assert.ok(persistence.keys.length>0,'Accepted text must be stored, not only rendered');
 const previousTimeOrigin=await evaluate('performance.timeOrigin');
 await page.call('Page.reload');
 await until(`performance.timeOrigin!==${previousTimeOrigin} && document.readyState==="complete" && typeof guruGptCardAccept==="function" && typeof g1pcFindCard==="function"`);
 const reopened=await evaluate(`(()=>{const raw=Object.keys(localStorage).map(k=>localStorage.getItem(k)).find(s=>{try{const x=JSON.parse(s);return x?.gates&&x?.project?.id==='synthetic-card-link'}catch{return false}});if(!raw)return null;state=JSON.parse(raw);return {text:g1pcFindCard('card-24').pageRows[0].contextFields.productHeroShortDescriptionV254,row:state.project.catalogItemsV189[0].source.rowId,rows:g1pcFindCard('card-24').pageRows.length}})()`);
 assert.equal(reopened?.text,'Сохранённый искусственный текст.');assert.equal(reopened.row,binding.row);assert.equal(reopened.rows,1);
 groups.push('AI proposal acceptance + undo use real writer; saved text and binding survive browser reload (synthetic response, no model request)');
 const bridge=await evaluate(`(()=>{const d=ensureUnitV130();d.items=[{productKey:'synthetic-bridge',steps:{revenue:{avgCheck:'900',source:'Ручные данные'},margin:{marginPct:'30'}}}];guruApplyBrownCalculatorData({key:'synthetic-bridge',available:false});const manual=d.items[0].steps.revenue.avgCheck;guruApplyBrownCalculatorData({key:'synthetic-bridge',available:true,aov:500,marginPercent:-100});const negative=d.items[0].steps.margin.marginPct;guruApplyBrownCalculatorData({key:'synthetic-bridge',available:false});return {manual,negative,avg:d.items[0].steps.revenue.avgCheck,margin:d.items[0].steps.margin.marginPct}})()`);
 assert.deepEqual(bridge,{manual:'900',negative:'-100',avg:'',margin:''});groups.push('parent preserves manual data on empty calculator, negative margin and clearing invalid calculator data');
 }
 console.log(JSON.stringify({status:'PASS',groups,checks:groups.length},null,2));
}
}catch(error){if(page){console.error(await evaluate(`({url:location.href,text:document.body.innerText.slice(-800)})`).catch(()=>({})));}console.error(error);process.exitCode=1}
finally{if(browser&&context)await browser.call('Target.disposeBrowserContext',{browserContextId:context}).catch(()=>{});page?.close();browser?.close()}

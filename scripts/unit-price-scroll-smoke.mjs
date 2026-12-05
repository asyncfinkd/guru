import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {Script} from 'node:vm';

const statusOnly = process.env.GURU_UNIT_STATUS_BROWSER === '1';
const browserMode = statusOnly || process.env.GURU_UNIT_PRICE_BROWSER === '1';
if (!browserMode) {
  const html = await readFile(new URL('../prototip_roi_brown.html', import.meta.url), 'utf8');
  const inlineScript = html.match(/<script>([\s\S]+?)<\/script>/)?.[1];
  assert.ok(inlineScript, 'Calculator inline script exists');
  const script = new Script(inlineScript);
  assert.ok(script);
  assert.deepEqual([...html.matchAll(/data-phase="([^"]+)"/g)].map(match=>match[1]),
    ['plan','cost','pricing','results','missing']);
  assert.match(html, /guru-brown-calculator-height/);
  assert.match(html, /guru-brown-calculator-data/);
  console.log('PASS calculator phases, inline syntax and integration messages');
  process.exit(0);
}

const smoke=await readFile(new URL('./gate8-ui-integration-smoke.mjs',import.meta.url),'utf8');
const Cdp=eval('('+smoke.slice(smoke.indexOf('class Cdp {'),smoke.indexOf('\nlet browser;'))+')');
const debug='http://127.0.0.1:'+process.env.GURU_CHROME_DEBUG_PORT;
const origin=process.env.GURU_APP_URL;
assert.ok(origin,'Isolated browser and GURU_APP_URL required');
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
  await wait('document.readyState==="complete" && typeof guruAiUnitOpen==="function"');
  await read('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
  await read(`(()=>{
    rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();scheduleCloudSync=()=>{};scheduleProjectsCloudSync=()=>{};
    activeProjectId='synthetic-price-scroll';projects=[{id:activeProjectId,name:'Тест цены',lifecycleStatus:'active'}];
    state=createFreshWorkspace(projects[0]);state.project.id=activeProjectId;
    state.project.productRegistryV185=[{id:'cat',name:'Направление',manualOriginV2:true}];
    state.project.catalogItemsV189=[{id:'fixture',name:'Тестовый товар',continuum:'pure_product'},{id:'service',name:'Тестовая услуга',continuum:'pure_service'}];
    megaPlatformCategoryStore(state).categoryIdsByProduct={fixture:['cat'],service:['cat']};
    window.selectPriceProduct=id=>{guruV194Ui(state).selectedCategoryId='cat';guruV194Ui(state).selectedProductId=id;renderGate();};
    guruV194Ui(state).selectedCategoryId='cat';guruV194Ui(state).selectedProductId='fixture';
    getGate1AccordionState().subblocks.unit_economics=true;els.launcher.hidden=true;els.appShell.hidden=false;activeView='gate';activeGateId='gate-1';renderGate();
    window.priceFrame=()=>document.querySelector('iframe[data-unit-calculator-product="'+guruV194SelectedProduct(state).id+'"]');
    window.api=()=>priceFrame().contentWindow.GuruUnitAssistant;
    window.calcdoc=()=>priceFrame().contentDocument;
    window.changeField=(path,value)=>{const el=calcdoc().querySelector('[data-path="'+path+'"]');el.value=value;el.dispatchEvent(new Event('input',{bubbles:true}));};
    window.requests=[];
    const original=window.fetch;
    window.fetch=(input,init)=>{if(new URL(typeof input==='string'?input:input.url,location.href).pathname!=='/__guru-gpt-fill')return original(input,init);
      if(!init?.body)return Promise.resolve(new Response('{}'));
      const body=JSON.parse(init.body);
      if(body.phase==='complete_plan'){
        const data=window.unitScenario;
        const plan=data?body.fields.filter(f=>Object.hasOwn(data,f.id)).map(f=>({id:f.id,value:data[f.id],basis:'Плановое значение тестового сценария для '+f.name})):[];
        return Promise.resolve(new Response(JSON.stringify({ok:true,mode:body.mode,unit_profile:1,plan})));
      }
      requests.push(body);
      return Promise.resolve(new Response(JSON.stringify({ok:true,mode:body.mode,unit_profile:1,source_autofill:true,receipt:window.overrideReceipt||null,questions:[{question:'Недопустимый вопрос',field_ids:['business.volume']}],improvements:window.overrideUnitItems||[],conflicts:[]}),{headers:{'Content-Type':'application/json'}}));};
    return true;
  })()`);
  await wait('priceFrame()?.contentWindow?.GuruUnitAssistant');
  await read(`window.unitHeader=()=>document.querySelector('[data-gate1-toggle-section="unit_economics"]');
    window.productBadge=()=>priceFrame().closest('.g1-card').querySelector('[data-uv130-item-toggle] .status-pill');
    window.unitCount=()=>unitHeader().querySelector('.g1-section-progress').textContent;
    window.initialCalculator=priceFrame();true`);
  assert.equal(await read('productBadge().textContent'), 'Не начато');
  assert.match(await read('unitCount()'),/0 из 2 продуктов/);
  await read("changeField('business.volume',100);true");
  await wait("productBadge().textContent==='В работе' && unitHeader().querySelector('.status-pill').textContent==='В работе'");
  assert.equal(await read('priceFrame()===initialCalculator'),true);
  await read("calcdoc().querySelector('[data-action=reset]').click();true");
  await wait("productBadge().textContent==='Не начато'");
  const legacy=await read(`(()=>{const model=api().snapshot().serialized;
    const manual={name:'Прежний расчёт',steps:{sales:{salesCount:'30'}}};
    return [uv130LegacyItemStatus(manual),uv130StatusForRecord(manual,model)]})()`);
  assert.equal(legacy[0],'in_progress');assert.equal(legacy[1],legacy[0]);
  if(!statusOnly) await checkPriceEditor();
  async function checkPriceEditor(){
  for(const width of [1240,390]){
    await page.call('Emulation.setDeviceMetricsOverride',{width,height:820,deviceScaleFactor:1,mobile:false});
    const fitted='Math.abs(priceFrame().clientHeight-calcdoc().querySelector("main").getBoundingClientRect().height)<2';
    await wait(fitted);
    const geometry = await read(`(() => {
      const doc = calcdoc(), frame = priceFrame();
      const bounds = node => node.getBoundingClientRect();
      const fields = [...doc.querySelectorAll('[data-phase="plan"] label.field')];
      const ordered = fields.every((label, index) => !index || bounds(label).top >= bounds(fields[index - 1]).bottom);
      const visible = [...doc.querySelectorAll('[data-add], [data-action], [data-path]')].every(node => {
        const rect = bounds(node);
        return rect.width > 0 && rect.height > 0 && rect.left >= 0 && rect.right <= frame.clientWidth + 1;
      });
      return {ordered, visible, phases:doc.querySelectorAll('[data-phase]').length,
        hidden:doc.querySelectorAll('#calculator details').length,
        overflow:doc.documentElement.scrollWidth > frame.clientWidth + 1,
        sources:!!document.querySelector('[data-unit-product-id] h3')?.getClientRects().length,
        selected:document.querySelectorAll('iframe[data-brown-calculator]').length};
    })()`);
    assert.deepEqual(geometry, {ordered:true, visible:true, phases:5, hidden:0, overflow:false, sources:true, selected:1}, 'Inline calculation layout at ' + width);
    const small=await read('priceFrame().clientHeight');
    await read(`calcdoc().querySelector('[data-add="materials"]').click()`);
    await wait('priceFrame().clientHeight>'+ (small+100)+' && '+fitted);
    await read(`calcdoc().querySelector('[data-remove="materials"]').click()`);
    await wait('Math.abs(priceFrame().clientHeight-'+small+')<2 && '+fitted);
    const point=await read(`(()=>{priceFrame().scrollIntoView({block:'start'});const r=priceFrame().getBoundingClientRect();return {x:Math.min(innerWidth-4,r.x+r.width/2),y:Math.max(3,r.y+80),top:r.y}})()`);
    await page.call('Input.dispatchMouseEvent',{type:'mouseWheel',x:point.x,y:point.y,deltaX:0,deltaY:280});
    await wait('priceFrame().getBoundingClientRect().y<'+(point.top-10));
    assert.equal(await read('priceFrame().contentWindow.scrollY'),0);
  }
  console.log('PASS 1240/390 px: five visible phases, direct controls, no overflow, frame follows row edits and the native page scroll');
  await read(`calcdoc().querySelector('[data-path="business.volume"]').focus();changeField('business.volume',12);true`);
  assert.equal(await read('calcdoc().activeElement.dataset.path'),'business.volume');
  assert.equal(await read('api().snapshot().model.business.volume'),12);
  assert.equal(await read('calcdoc().querySelector("[data-action=save]")'),null);
  assert.equal(await read('JSON.parse(localStorage.getItem(GuruBrownCalculator.storageKey(api().snapshot().key))).business.volume'),12);
  await read('selectPriceProduct("service");true');
  await wait('priceFrame()?.contentWindow?.GuruUnitAssistant?.snapshot().productId==="service"');
  assert.equal(await read('api().snapshot().model.business.volume'),'');
  await read('selectPriceProduct("fixture");true');
  await wait('priceFrame()?.contentWindow?.GuruUnitAssistant?.snapshot().productId==="fixture"');
  assert.equal(await read(`calcdoc().querySelector('[data-path="business.volume"]').value`),'12');
  console.log('PASS calculator restores automatically saved input across products without a save button');
  await read(`changeField('business.volume','');calcdoc().querySelector('[data-add="individual"]').click();changeField('product.individual.0.name','Расчёт мастерской');changeField('product.individual.0.amount',3300);changeField('pricing.fees',10);document.querySelector('[data-guru-ai-unit]').click();true`);
  await wait('document.querySelector("[data-unit-price-form]")!==null');
  const submit=async value=>read(`(()=>{const form=document.querySelector('[data-unit-price-form]'),input=form.querySelector('input');input.value=${JSON.stringify(value)};input.dispatchEvent(new Event('input',{bubbles:true}));form.requestSubmit();return true})()`);
  await wait('!guruAiPanelState.busy');
  await submit('5 000,00');
  await wait('!guruAiPanelState.busy');
  const res=await read(`({sale:api().snapshot().sale,text:document.querySelector('[data-unit-price-form]').innerText,context:requests.at(-1).project.price_breakdown,fields:requests.at(-1).fields.map(f=>f.id),review:guruAiReviewOf(guruAiPanelState)})`);
  assert.equal(res.sale.netProfit,1200);assert.equal(res.sale.retained,500);assert.deepEqual(res.sale.rows,[{label:'Расчёт мастерской',amount:3300}]);
  assert.deepEqual(res.context,res.sale);assert.equal(res.review.questions.length,0);assert.ok(!res.fields.includes('pricing.actual'));
  assert.match(res.text.replace(/\s/g,''),/Плановаячистаяприбыль1200,00/);
  await read(`changeField('pricing.fees','');true`);assert.equal(await read('api().snapshot().sale.netProfit'),null);
  await read(`changeField('pricing.fees',0);changeField('pricing.actual',3300);true`);assert.equal(await read('api().snapshot().sale.netProfit'),0);
  await read(`changeField('pricing.actual',3000);true`);assert.equal(await read('api().snapshot().sale.netProfit'),-300);
  await read(`document.querySelector('[data-guru-ai-close]').click();selectPriceProduct('service');true`);
  await wait('priceFrame()?.contentWindow?.GuruUnitAssistant?.snapshot().productId==="service"');
  assert.equal(await read('api().snapshot().model.pricing.actual'),'');
  await read(`changeField('business.periodStart','2026-12-01');changeField('business.periodEnd','2026-12-31');changeField('business.volume',10);
    calcdoc().querySelector('[data-add="labor"]').click();changeField('labor.0.name','Консультация');changeField('labor.0.cost',2000);changeField('labor.0.hours',10);
    calcdoc().querySelector('[data-add="work"]').click();let select=calcdoc().querySelector('[data-work]');select.value=api().snapshot().model.labor[0].id;select.dispatchEvent(new Event('change',{bubbles:true}));changeField('product.work.0.hours',2);
    calcdoc().querySelector('[data-add="budgets"]').click();changeField('budgets.0.amount',1000);changeField('pricing.fees',5);
    document.querySelector('[data-guru-ai-unit]').click();true`);
  await wait('!guruAiPanelState.busy');
  await submit('1000');await wait('!guruAiPanelState.busy');
  assert.equal(await read('api().snapshot().sale.netProfit'),450);
  assert.match((await read(`calcdoc().querySelector('[data-live="finance"]').innerText`)).replace(/\s/g,''),/4500,00/);
  await read(`document.querySelector('[data-guru-ai-close]').click();selectPriceProduct('fixture');true`);
  await wait('priceFrame()?.contentWindow?.GuruUnitAssistant?.snapshot().productId==="fixture"');
  assert.equal(await read('api().snapshot().model.pricing.actual'),3000);
  await read(`document.querySelector('[data-guru-ai-unit]').click();true`);
  await wait('!guruAiPanelState.busy');const requestCount=await read('requests.length');
  await read(`const draft=document.querySelector('[data-unit-sale-price]');draft.value='4500';draft.dispatchEvent(new Event('input',{bubbles:true}));changeField('product.individual.0.amount',3400);true`);
  await submit('4500');assert.match(await read('guruAiPanelState.error'),/Расчёт изменился/);assert.equal(await read('requests.length'),requestCount);
  await submit('4500');await wait('!guruAiPanelState.busy');
  assert.equal(await read('api().snapshot().sale.netProfit'),1100);
  await read(`document.querySelector('[data-guru-ai-close]').click();document.querySelector('[data-guru-ai-unit]').click();true`);
  assert.equal(await read('guruAiPanelState.priceMode'),true);
  assert.equal(await read(`(async()=>{const f=document.createElement('iframe');f.src='/prototip_roi_brown.html?embed=1&product_id=seed&key=seed&price=900';document.body.appendChild(f);
    await new Promise(resolve=>f.onload=resolve);const calc=f.contentWindow.GuruUnitAssistant;calc.setSalePrice('900',calc.snapshot().serialized);
    const stored=JSON.parse(localStorage.getItem('brown-roi-calculator-v1:seed'));f.remove();return stored.pricing.actual})()`),900);
  await read(`(()=>{document.querySelector('[data-guru-ai-close]').click();
    changeField('business.periodStart','2026-11-17');changeField('business.periodEnd','2026-12-18');
    changeField('product.individual.0.name','Себестоимость одной игрушки по расчёту мастерской');
    changeField('product.individual.0.amount',3300);changeField('pricing.actual',5000);changeField('pricing.fees',6);
    calcdoc().querySelector('[data-add="materials"]').click();calcdoc().querySelector('[data-add="baseMaterials"]').click();
    if(api().snapshot().model.materials[0].unit!=='шт.')throw Error('Missing native default unit');
    const st=state.project.aiUnitEconomicsV1;
    const matId='materials:'+api().snapshot().model.materials[0].id+':';
    const period={start:'2026-11-17',end:'2026-12-18'};
    st.facts=[
      {id:'quantity',answer:'10 квадратных метров',product_id:'fixture',field_ids:[matId+'qty',matId+'unit'],source_period:period},
      {id:'plan',answer:'100 штук',product_id:'fixture',field_ids:['business.volume'],source_period:period},
      {id:'negative',answer:'Стоимость не 50 ₽, фактическая сумма неизвестна.',product_id:'fixture',field_ids:[matId+'cost'],source_period:period},
      {id:'other',answer:'9000 ₽',product_id:'service',field_ids:[matId+'cost'],source_period:period},
      {id:'old',answer:'1100 ₽',product_id:'fixture',field_ids:[matId+'cost'],source_period:{start:'2025-01-01',end:'2025-01-31'}}
    ];
    window.overrideUnitItems=[{id:matId+'cost',value:'50',evidence:[{source:'negative',quote:'50 ₽'}]}];
    st.reviews.fixture={domain:'unit',stage:'awaiting_facts',questions:[{question:'Сколько заплатили?',field_ids:[matId+'cost']}],findings:['Старый вопрос'],priceMode:true};
    document.querySelector('[data-guru-ai-unit]').click();return true})()`);
  assert.equal(await read("document.querySelector('#guruAiPanel textarea')"),null);
  await wait('!guruAiPanelState.busy');
  const known=await read('api().snapshot().sale');
  assert.equal(known.netProfit,null);assert.equal(known.knownRemainder,1400);
  await read(`document.querySelector('[data-guru-ai-primary]').click();true`);await wait('!guruAiPanelState.busy');
  const filled=await read(`({model:api().snapshot().model,review:guruAiReviewOf(guruAiPanelState),text:document.querySelector('#guruAiPanel').innerText,error:guruAiPanelState.error})`);
  assert.match(filled.error,/неполный/);assert.equal(filled.model.business.volume,100);assert.equal(filled.model.materials[0].qty,10);
  assert.equal(filled.model.materials[0].unit,'м²');assert.equal(filled.model.materials[0].cost,'');assert.equal(filled.model.pricing.fees,6);assert.equal(filled.model.product.individual.length,1);
  assert.equal(filled.review.applied.length,3);assert.equal(filled.review.questions.length,0);assert.match(filled.text,/10 квадратных метров/);
  assert.doesNotMatch(filled.text,/Уточним один параметр|Недопустимый вопрос|Сколько заплатили/);
  await read(`document.querySelector('[data-guru-ai-primary]').click();true`);await wait('!guruAiPanelState.busy');
  assert.equal(await read('guruAiReviewOf(guruAiPanelState).applied.length'),3);
  await read(`document.querySelector('[data-guru-ai-undo]').click();true`);
  assert.equal(await read('api().snapshot().model.business.volume'),'');
  assert.equal(await read('api().snapshot().model.materials[0].qty'),'');assert.equal(await read('api().snapshot().model.materials[0].unit'),'шт.');
  await read(`(()=>{const st=guruAiSessionStore(guruAiPanelState,true),quantity=st.facts.find(f=>f.id==='quantity');st.facts.unshift({...quantity,id:'pieces',answer:'10 шт.',field_ids:[quantity.field_ids[0]]});document.querySelector('[data-guru-ai-primary]').click();return true})()`);
  await wait('!guruAiPanelState.busy');
  assert.equal(await read('api().snapshot().model.materials[0].qty'),'');assert.equal(await read('api().snapshot().model.materials[0].unit'),'шт.');
  await read(`(()=>{const st=guruAiSessionStore(guruAiPanelState,true);st.facts.reverse();document.querySelector('[data-guru-ai-primary]').click();return true})()`);
  await wait('!guruAiPanelState.busy');
  assert.equal(await read('api().snapshot().model.materials[0].qty'),'');assert.equal(await read('api().snapshot().model.materials[0].unit'),'шт.');
  console.log('PASS legacy interview bypassed, three primary fields applied with citations, conflicting/history/foreign values rejected, repeat and undo, 1400 RUB balance');
  console.log('PASS real button with isolated AI response, saved product and service prices, itemized costs, fee, profit, loss, zero and missing inputs');
  await read(`document.querySelector('[data-guru-ai-close]').click();
    state.project.catalogItemsV189.push({id:'sourced', name:'Тестовый расчёт',continuum:'pure_product'});
    megaPlatformCategoryStore(state).categoryIdsByProduct.sourced=['cat'];selectPriceProduct('sourced');true`);
  await wait('priceFrame()?.contentWindow?.GuruUnitAssistant?.snapshot().productId==="sourced"');
  await read(`changeField('business.periodStart','2026-11-17');changeField('business.periodEnd','2026-12-18');
    changeField('business.volume',100);changeField('pricing.actual',5000);changeField('pricing.markup',5000);changeField('pricing.fees',6);
    window.overrideUnitItems=[];
    const totalFacts=state.project.aiUnitEconomicsV1;
    totalFacts.facts.push({id:'unit-total',answer:'Себестоимость за единицу по расчёту мастерской — 3 300 ₽',product_id:'sourced',
      field_ids:['append:individual'],source_period:{start:'2026-11-17',end:'2026-12-18'}});
    document.querySelector('[data-guru-ai-unit]').click();true`);
  await wait('!guruAiPanelState.busy');
  assert.equal(await read('api().snapshot().model.product.individual[0]?.amount'),3300);
  assert.equal(await read('api().snapshot().sale.netProfit'),1400);
  await read(`document.querySelector('[data-guru-ai-undo]').click();document.querySelector('[data-guru-ai-close]').click();true`);
  assert.equal(await read('api().snapshot().model.product.individual.length'),0);
  assert.equal(await read('api().snapshot().calculation.full'),null);
  const originalModel=await read('api().snapshot().model');
  await read(`window.doCostImport=async source=>{
    const f=priceFrame().contentWindow,input=calcdoc().getElementById('importFile');
    let message='';f.alert=text=>{message=text;};
    const files=new DataTransfer();files.items.add(new File([JSON.stringify(source)],'source.json',{type:'application/json'}));
    input.files=files.files;input.dispatchEvent(new Event('change',{bubbles:true}));
    for(let i=0;input.files.length && i<100;i++)await new Promise(r=>setTimeout(r,20));
    if(input.files.length)throw Error('Import did not finish');
    return message;
  };true`);
  const source={format:'guru-unit-cost-v1',project_id:'synthetic-price-scroll',product_id:'sourced',
    period:{start:'2026-11-17',end:'2026-12-18'},currency:'RUB',cost:{name:'Мастерская',amount:3300}};
  const importSource=receipt=>read('doCostImport('+JSON.stringify(receipt)+')');
  for(const change of [{product_id:'service'},{project_id:'foreign'},{period:{...source.period,end:'2026-12-19'}},{currency:'USD'}]){
    assert.match(await importSource({...source,...change}),/Не удалось/);
    assert.deepEqual(await read('api().snapshot().model'),originalModel);
  }
  assert.equal(await importSource(source),'');
  const restored=await read('api().snapshot()');
  assert.equal(restored.model.product.individual.length,1);
  assert.equal(restored.model.product.individual[0].amount,3300);
  const withoutCost=structuredClone(restored.model);withoutCost.product.individual=[];
  assert.deepEqual(withoutCost,originalModel);
  assert.equal(restored.sale.retained,300);assert.equal(restored.sale.netProfit,1400);
  assert.ok(Math.abs(restored.calculation.breakEven-3300/0.94)<0.000001);
  assert.equal(restored.calculation.recommended,179100);
  const finance=(await read(`calcdoc().querySelector('[data-live="finance"]').innerText`)).replace(/\s/g,'');
  assert.match(finance,/140000,00/);assert.match(finance,/28%/);
  assert.match(await read("calcdoc().getElementById('help-pricing-markup').innerText"),/множитель 51/);
  assert.equal(await importSource(source),'');
  assert.match(await importSource({...source,cost:{...source.cost,amount:2000}}),/двойной учёт/);
  assert.deepEqual(await read('api().snapshot().model'),restored.model);
  await read("changeField('business.periodEnd','2026-12-19');true");
  const otherPeriod=await read('api().snapshot()');
  assert.equal(otherPeriod.calculation.full,null);assert.equal(otherPeriod.sale.netProfit,null);
  assert.equal(otherPeriod.sale.rows.length,0);
  assert.equal(otherPeriod.model.product.individual.length,1);
  assert.equal(await importSource({...source,period:{...source.period,end:'2026-12-19'},cost:{...source.cost,amount:3100}}),'');
  assert.equal(await read('api().snapshot().sale.netProfit'),1600);
  await read("changeField('business.periodEnd','2026-12-20');changeField('product.qualityLoss',30);changeField('business.periodEnd','2026-12-18');true");
  const overlap=await read('api().snapshot()');
  assert.equal(overlap.sale.netProfit,null);assert.equal(overlap.sale.knownRemainder,null);
  assert.equal(overlap.calculation.full,null);
  await read("changeField('product.qualityLoss','');true");
  assert.equal(await read('api().snapshot().sale.netProfit'),1400);
  await read(`changeField('pricing.markup','');calcdoc().querySelector('[data-add="materials"]').click();true`);
  const partial=await read('api().snapshot()');
  assert.equal(partial.sale.netProfit,1400);
  assert.equal(partial.calculation.breakEven,restored.calculation.breakEven);
  assert.equal(partial.calculation.recommended,null);
  await read("selectPriceProduct('service');true");
  await wait('priceFrame()?.contentWindow?.GuruUnitAssistant?.snapshot().productId==="service"');
  assert.equal(await read('api().snapshot().sale.netProfit'),450);
  await read("selectPriceProduct('sourced');true");
  await wait('priceFrame()?.contentWindow?.GuruUnitAssistant?.snapshot().productId==="sourced"');
  assert.deepEqual(await read('api().snapshot().model'),partial.model);
  console.log('PASS empty product: sourced AI cost and undo, guarded single-row import, duplicate, persistence, independent prices, margin and profit');
  }
  for(const [id,type] of [['one-click','pure_product'],['one-service','pure_service']]){
    await read(`document.querySelector('[data-guru-ai-close]')?.click();
      state.project.catalogItemsV189.push({id:${JSON.stringify(id)},name:'Пример для расчёта',continuum:${JSON.stringify(type)}});
      megaPlatformCategoryStore(state).categoryIdsByProduct[${JSON.stringify(id)}]=['cat'];selectPriceProduct(${JSON.stringify(id)});true`);
    await wait('priceFrame()?.contentWindow?.GuruUnitAssistant?.snapshot().productId==='+JSON.stringify(id));
    await read(`changeField('pricing.actual',5000);
      window.unitScenario={'business.periodStart':'2026-12-01','business.periodEnd':'2026-12-31','business.volume':'100',
        'product.qualityLoss':${id==='one-service'?"'20'":"'0'"},'pricing.markup':'40','pricing.fees':'6','append:individual':JSON.stringify({name:'Изготовление или оказание услуги',amount:3300})};
      window.beforePlan=api().snapshot().serialized;document.querySelector('[data-guru-ai-unit]').click();true`);
    await wait('!guruAiPanelState.busy');
    const one=await read(`({error:guruAiPanelState.error,complete:guruAiReviewOf(guruAiPanelState).completePlan,snap:api().snapshot(),labels:calcdoc().querySelectorAll('[data-plan-basis]').length})`);
    await wait("productBadge().textContent==='Готово' && unitHeader().querySelector('.status-pill').textContent==='Готово'");
    assert.equal(await read("state.unitV130.items.find(item=>item.product_id===api().snapshot().productId).steps?.revenue?.avgCheck"),undefined);
    assert.equal(await read('unitCount()'),await read('getUnitEconomicsProgressText()'));
    assert.equal(one.error,'');assert.equal(one.complete,true);
    assert.deepEqual(one.snap.fields.filter(f=>f.kind==='scalar'&&f.value==='').map(f=>f.id),[]);
    assert.equal(one.snap.calculation.ready,true);assert.equal(one.snap.sale.netProfit,id==='one-service'?1380:1400);
    assert.equal(one.snap.model.pricing.actual,5000);assert.ok(one.labels>=6);
    await read(`document.querySelector('[data-guru-ai-close]').click();selectPriceProduct('fixture');true`);
    await wait('priceFrame()?.contentWindow?.GuruUnitAssistant?.snapshot().productId==="fixture"');
    await read('selectPriceProduct('+JSON.stringify(id)+');true');
    await wait('priceFrame()?.contentWindow?.GuruUnitAssistant?.snapshot().productId==='+JSON.stringify(id));
    assert.deepEqual(await read('api().snapshot().serialized'),one.snap.serialized);
    const count=await read('requests.length');
    await read(`document.querySelector('[data-guru-ai-unit]').click();true`);await wait('!guruAiPanelState.busy');
    assert.equal(await read('requests.length'),count+1);
    if(id==='one-service'){
      const oldId=one.snap.model.product.individual[0].id;
      await read(`window.overrideReceipt={start:'2026-12-01',end:'2026-12-31',name:'Сумма по акту',amount:3100};
        document.querySelector('[data-guru-ai-primary]').click();true`);await wait('!guruAiPanelState.busy');
      const upgraded=await read('api().snapshot()');
      assert.equal(upgraded.model.product.individual.length,1);assert.equal(upgraded.model.product.individual[0].id,oldId);
      assert.equal(upgraded.model.product.individual[0].amount,3100);
      assert.ok(!upgraded.model.product.individual[0].aiPlanBasis);assert.equal(upgraded.sale.netProfit,1600);
      await read(`document.querySelector('[data-guru-ai-undo]').click();delete window.overrideReceipt;true`);
      assert.equal(await read('api().snapshot().serialized'),one.snap.serialized);
    }
    await read(`document.querySelector('[data-guru-ai-undo]').click();true`);
    assert.equal(await read('api().snapshot().serialized===beforePlan'),true);
    await wait("productBadge().textContent==='В работе'");
  }
  console.log('PASS single button fills every empty product/service input, preserves the owner price, persists estimates and supports one undo');
  await read(`document.querySelector('[data-guru-ai-close]')?.click();
    calcdoc().querySelector('[data-add="materials"]').click();changeField('materials.0.name','Ткань');
    changeField('materials.0.qty',10);changeField('materials.0.cost',2000);changeField('materials.0.unit','м²');
    changeField('materials.0.start',10);changeField('materials.0.end',0);
    calcdoc().querySelector('[data-add="baseMaterials"]').click();
    const m=api().snapshot().model;
    window.unitScenario['baseMaterials:'+m.product.baseMaterials[0].id+':materialId']=m.materials[0].id;
    window.unitScenario['baseMaterials:'+m.product.baseMaterials[0].id+':width']='0.5';
    window.unitScenario['baseMaterials:'+m.product.baseMaterials[0].id+':length']='1';
    document.querySelector('[data-guru-ai-unit]').click();true`);
  await wait('!guruAiPanelState.busy');
  assert.equal(await read('guruAiPanelState.error'),'');
  assert.equal(await read('api().snapshot().calculation.mainCost'),100);
  assert.equal(await read('guruAiReviewOf(guruAiPanelState).completePlan'),true);
  console.log('PASS one click resolves a new area-material binding before filling dependent width and length');
  const counts=await read(`(()=>{
    const saved=api().snapshot().serialized;
    selectPriceProduct('fixture');
    const entries=uv130ActiveEntries();
    const products=entries.filter(({item})=>['product','service'].includes(item.catalogKind));
    const direction=entries.find(({item})=>item.catalogKind==='direction').item;
    for(const {item} of products){
      const key=GuruBrownCalculator.storageKey(uv130CalculatorKey(item));
      localStorage.setItem(key,saved);
    }
    const before=getUnitEconomicsProgressText();
    const full=uv130DirectionStatus(direction,products);
    localStorage.removeItem(GuruBrownCalculator.storageKey(uv130CalculatorKey(products.at(-1).item)));
    return {before,full,after:getUnitEconomicsProgressText(),total:products.length,
      status:uv130DirectionStatus(direction,products)};
  })()`);
  assert.equal(counts.full,'ready');assert.match(counts.before,/1 из 1 направлений/);
  assert.ok(counts.before.includes(counts.total+' из '+counts.total+' продуктов'));
  assert.equal(counts.status,'in_progress');assert.match(counts.after,/0 из 1 направлений/);
  assert.ok(counts.after.includes((counts.total-1)+' из '+counts.total+' продуктов'));
  console.log('PASS existing and unopened plans, native product and section badges, direction totals, legacy fallback, AI undo and no financial publication of estimates');
  const staleWorker = await read(`(async () => {
    const id = activeProjectId, key = WORKSPACE_STORAGE_PREFIX + id;
    const version = guruInvalidateQueuedWorkspaceSave(key);
    guruWorkspaceSaveJobs.set(-1, {workspace:state, key, version:version-1});
    state.project.description = 'Правка с устаревшей задачей Worker';
    flashSaving();
    await showLauncher();
    guruWorkspaceSaveJobs.delete(-1);
    await openProject(id);
    return state.project.description;
  })()`);
  assert.equal(staleWorker,'Правка с устаревшей задачей Worker');
  const persisted = await read(`(async () => {
    const id = activeProjectId;
    const finder = '[data-guru-tilda-edit-v528]';
    const trigger = document.querySelector(finder) || document.createElement('button');
    trigger.dataset.guruTildaEditV528 = 'synthetic-autosave';
    guruTildaOpenV528(trigger);
    const dialog = document.querySelector('#guru-tilda-dialog-v528');
    const field = dialog.querySelector('[data-guru-tilda-code-v528]');
    field.value = 'ST340';
    field.dispatchEvent(new Event('input',{bubbles:true}));
    state.project.description = 'Обычный ввод перед сменой проекта';
    flashSaving();
    guruWorkspaceIdbMode.add(id);
    const exit = showLauncher();
    const before = activeProjectId;
    await exit;
    await openProject(id);
    const stored = await g6CalendarStored(id);
    return [before, activeProjectId, state.project.description, stored.project.tildaBlockCodesV528['synthetic-autosave']];
  })()`);
  assert.deepEqual(persisted, ['synthetic-price-scroll','synthetic-price-scroll','Обычный ввод перед сменой проекта',['ST340']]);
  console.log('PASS project switch waits for ordinary autosave and the scoped Tilda edit in IndexedDB');
  const late = await read(`(async () => {
    const id = activeProjectId;
    const nativePersist = guruPersistStateFast;
    let release;
    guruPersistStateFast = options => {
      guruPersistStateFast = nativePersist;
      const committed = nativePersist(options);
      return new Promise(resolve => { release = () => resolve(committed); });
    };
    state.project.description = 'Первый снимок'; flashSaving();
    const exit = showLauncher();
    state.project.description = 'Правка во время ожидания'; flashSaving();
    release();
    await exit;
    await openProject(id);
    return state.project.description;
  })()`);
  assert.equal(late,'Правка во время ожидания');
  const failed = await read(`(async () => {
    const id = activeProjectId;
    const nativePersist = guruPersistStateFast;
    guruPersistStateFast = () => false;
    state.project.description = 'Несохранённая правка'; flashSaving();
    const first = await showLauncher(), second = await showLauncher();
    guruPersistStateFast = nativePersist;
    const result = [first, second, activeProjectId, state.project.description];
    flashSaving();
    await showLauncher();
    await openProject(id);
    return result;
  })()`);
  assert.deepEqual(failed,[false,false,'synthetic-price-scroll','Несохранённая правка']);
  await read('guruNavigateToProject();true');
  await wait(`document.querySelector('[data-passport-product="fixture"] [data-passport-edit]')`);
  await read(`(() => {
    const entry = document.querySelector('[data-passport-product="fixture"]');
    entry.open = true;
    const form = guruPassportOpenEditor(entry);
    if (form.querySelector('[type=submit]')) throw Error('Manual save in Passport edit form');
    const name = form.querySelector('[data-passport-field="product-name"]');
    name.value = 'Новое название товара'; name.dispatchEvent(new Event('input',{bubbles:true}));
    const text = form.querySelector('[data-passport-field="description"]');
    text.value = 'Описание сохраняется во время ввода'; text.dispatchEvent(new Event('input',{bubbles:true}));
    return true;
  })()`);
  await wait(`(async()=> {
    const workspace = await g6CalendarStored(activeProjectId);
    return guruV189CatalogItemById('fixture', workspace)?.name === 'Новое название товара' &&
      guruV189CatalogItemById('fixture', workspace)?.description === 'Описание сохраняется во время ввода';
  })()`);
  console.log('PASS edits during a pending transition, failed exit stays open and Passport product fields autosave');
  console.log('PASS working browser '+await read('GURU_BUILD_INFO.version'));
} finally {
  await browser.call('Target.disposeBrowserContext',{browserContextId});
  page?.close();browser.close();
}

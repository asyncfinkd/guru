import assert from 'node:assert/strict';
import vm from 'node:vm';
import fs from 'node:fs';
import path from 'node:path';
import {createRequire} from 'node:module';
const root=new URL('../',import.meta.url),html=fs.readFileSync(new URL('prototip_roi_brown.html',root),'utf8');
const server=fs.readFileSync(new URL('gpt-fill-server.cjs',root),'utf8');
const panel=fs.readFileSync(new URL('gpt-panel.js',root),'utf8');
const groups=[];
const blank={business:{period:'month',periodStart:'2026-11-01',periodEnd:'2026-11-30',volume:40,equipment:'kept',wip:'',receivables:'',otherAssets:'',payables:'',advances:''},materials:[],labor:[],budgets:[],product:{name:'Искусственная Коза',type:'product',baseMaterials:[],work:[],extraMaterials:[],individual:[],qualityLoss:12.5},pricing:{markup:80,fees:12.5,round:50,actual:1500}};
let persisted=JSON.stringify(blank),failSave=false;
const sandbox={URLSearchParams,console,JSON,Date,window:{},document:{querySelectorAll:()=>[]},localStorage:{getItem:()=>persisted,setItem:(_k,v)=>{if(failSave)throw Error('synthetic quota');persisted=v}},render:()=>{},calculatorEdited:false};
const context=vm.createContext(sandbox);
const engine=fs.readFileSync(new URL('platform-relations.js',root),'utf8');
const core=engine+'\n'+html.slice(html.indexOf('  const KEY='),html.indexOf('  function fieldError'));
const setter=html.slice(html.indexOf('  function set('),html.indexOf('  const auto='));
const factory=html.slice(html.indexOf('  function newRow('),html.indexOf('  function add('));
const adapter=html.slice(html.indexOf('  const AI_ROWS='),html.indexOf('\n  let printDetails;'));
vm.runInContext('const params=new URLSearchParams("product_id=synthetic-goat"),calculatorKey="synthetic-goat", linked=false, goalPlan=null;'+core+setter+factory+'function save(){const serialized=JSON.stringify(state);localStorage.setItem(KEY,serialized);storedModel=serialized;}\n'+adapter+';globalThis.inspectCalc=()=>calc();globalThis.inspectModel=()=>JSON.stringify(state);globalThis.validateTyped=aiTyped;',context);
const api=sandbox.window.GuruUnitAssistant,commit=(entries)=>api.commit(entries,api.snapshot().serialized),row=(kind,obj)=>({id:'append:'+kind,value:JSON.stringify(obj)});
const entries=[row('materials',{name:'Фетр',cost:12000,qty:20,unit:'м²',start:8,end:2}),row('labor',{name:'Пошив',cost:48000,hours:160}),row('budgets',{name:'Аренда',category:'Производственные расходы',amount:4800}),row('baseMaterials',{materialId:'@new:materials',width:.3,length:.2,loss:10}),row('work',{laborId:'@new:labor',hours:.75}),row('extraMaterials',{name:'Бусины',cost:1200,qty:200,unit:'шт.',usage:3,loss:0}),row('individual',{name:'Упаковка',amount:100})];
const first=commit(entries),c=sandbox.inspectCalc();
assert.equal(c.ready,true);assert.equal(c.mainCost,40);assert.equal(c.workCost,225);assert.equal(c.budgetPer,120);assert.equal(c.extraCost,18);assert.equal(c.full,515.5);assert.equal(c.recommended,1100);assert.equal(JSON.parse(persisted).business.equipment,'kept');
assert.equal(c.base[0].materialId,c.mats[0].id);assert.equal(c.work[0].laborId,c.labor[0].id);
groups.push('all7native row types, native ID/reference factory, area/labor/budget/losses/Brown and legacy fields');
const stable=api.snapshot().serialized;
for(const [value,field] of [['-1',{type:'number'}],['3 USD',{type:'number'}],['0',{type:'number',positive:true}],['96',{type:'number',max:95}],['2026-02-30',{type:'date'}],['рубль',{type:'select',options:['кг']} ]])assert.throws(()=>sandbox.validateTyped(value,{name:'Тест',...field}));
assert.equal(sandbox.validateTyped('0',{type:'number',name:'Ноль'}),0);assert.equal(sandbox.validateTyped('1,25',{type:'number',name:'Дробь'}),1.25);
assert.throws(()=>commit([row('labor',{name:'Ошибка',cost:20,hours:0})]));
assert.throws(()=>commit([row('individual',{name:'Цена',amount:20,id:'overwrite'})]));
assert.throws(()=>commit([row('baseMaterials',{materialId:'foreign',usage:1,usageUnit:'кг'})]));
assert.throws(()=>commit([row('extraMaterials',{name:'Неверные единицы',cost:20,qty:1,unit:'кг',usage:10,usageUnit:'мл'})]));
assert.throws(()=>commit([row('individual',{name:'Упаковка',amount:100})]));
assert.throws(()=>commit([row('individual',{name:'Готовая себестоимость',amount:515.5})]));
assert.equal(api.snapshot().serialized,stable);assert.equal(persisted,stable);
groups.push('invalid/negative/zero/date/currency/unit/reference/unknown-ID/double-count validation is non-mutating');
failSave=true;assert.throws(()=>commit([row('individual',{name:'Доставка',amount:45})]),/сохранить/);failSave=false;
assert.equal(api.snapshot().serialized,stable);assert.equal(persisted,stable);
assert.throws(()=>api.commit([row('individual',{name:'Ручное',amount:1})],first.before),/изменён/);
api.undo(first.before,first.after);assert.equal(api.snapshot().serialized,first.before);assert.equal(persisted,first.before);
assert.throws(()=>api.undo(first.after,first.after),/изменён вручную/);
groups.push('commit failure preserves prior durable/model state; exact snapshot compare and guarded undo');
// Import/legacy numeric strings and absent defaults have the same native meaning.
const original=JSON.parse(stable),legacy=structuredClone(original);
for(const kind of ['materials','labor','budgets','baseMaterials','work','extraMaterials','individual']){
 const list=['baseMaterials','work','extraMaterials','individual'].includes(kind)?legacy.product[kind]:legacy[kind];
 for(const row of list){for(const key in row)if(typeof row[key]==='number')row[key]=String(row[key]);if('loss'in row)row.loss='';delete row.usageUnit;}
}
vm.runInContext('state='+JSON.stringify(legacy)+';save()',context);const legacyStable=api.snapshot().serialized;
for(const kind of ['materials','labor','budgets','baseMaterials','work','extraMaterials','individual']){
 const source=(['baseMaterials','work','extraMaterials','individual'].includes(kind)?legacy.product[kind]:legacy[kind])[0];
 const proposal=Object.fromEntries(api.snapshot().rowSpecs[kind].keys.filter(key=>source[key]!==undefined).map(key=>[key,source[key]]));
 if('loss'in proposal)proposal.loss=0;if(kind==='individual')proposal.amount=100;if(kind==='baseMaterials')proposal.usageUnit='м²';if(kind==='extraMaterials')proposal.usageUnit='шт.';
 assert.throws(()=>commit([row(kind,proposal)]),/уже есть/,kind+' semantic duplicate');assert.equal(api.snapshot().serialized,legacyStable);
}
vm.runInContext('state='+JSON.stringify(original)+';save()',context);
vm.runInContext('state.business.periodStart="";save()',context);assert.throws(()=>commit([row('individual',{name:'Без периода',amount:20})]),/период/);
vm.runInContext('state='+JSON.stringify(original)+';save()',context);
groups.push('all7legacy string/default row duplicates blocked without rewriting source; AI cost commit requires confirmed period');
// Proposal grounding is enforced again on the client before native commit.
const currencySource=panel.slice(panel.indexOf('function guruAiUnitForeignCurrency('),panel.indexOf('function guruAiUnitAnswerValid('));
const evidenceSource=panel.slice(panel.indexOf('function guruAiUnitEvidence('),panel.indexOf('async function guruAiUnitExchange('));
const evidenceBox={guruAiUnitContext:()=>({sources:[{id:'fact',text:'60 минут; 20 единиц; 30 см; 200 г; 10 %'},{id:'usd',text:'10 USD'},{id:'eng',text:'60 min'},{id:'mixed',text:'На единицу 60 минут; за период 60 часов.'},{id:'datefact',text:'2026-11-01; расходы12000₽',field_ids:['business.periodStart']},{id:'money',text:'12000',question:'Сколько заплатили, ₽?'},{id:'qty',text:'20',measureUnit:'м²'},{id:'cny',text:'100 CNY'},{id:'asked-min',text:'60',measureUnit:'ч',question:'Сколько минут занимает работа?'}]}),guruAiUnitSnapshot:()=>({units:api.snapshot().units,model:{materials:[]}})};vm.createContext(evidenceBox);vm.runInContext(currencySource+evidenceSource+';globalThis.validate=guruAiUnitEvidence',evidenceBox);
const evidence=(quote,value,field={name:'Количество',type:'number',key:'volume',measureUnit:'шт.'},source='fact')=>evidenceBox.validate({}, {field,value,evidence:[{source,quote}]});
assert.throws(()=>evidence('20 единиц','99999'));assert.throws(()=>evidence('10 USD','10',{name:'Цена',type:'number',key:'amount'},'usd'));assert.throws(()=>evidence('несуществующая цитата','20'));
evidence('20 единиц','20');evidence('60 минут','1',{name:'Часы',type:'number',key:'hours'});
assert.throws(()=>evidence('60 минут','60',{name:'Часы',type:'number',key:'hours'}));
assert.throws(()=>evidence('60','60',{name:'Часы',type:'number',key:'hours'}),'a shortened quote cannot hide the minutes unit');
evidence('60','1',{name:'Часы',type:'number',key:'hours'},'asked-min');assert.throws(()=>evidence('60','60',{name:'Часы',type:'number',key:'hours'},'asked-min'));
evidence('60 min','1',{name:'Часы',type:'number',key:'hours'},'eng');assert.throws(()=>evidence('60 min','60',{name:'Часы',type:'number',key:'hours'},'eng'));assert.throws(()=>evidence('100 CNY','100',{name:'Цена',type:'number',key:'amount'},'cny'));
evidence('60 минут','1',{name:'Работа на единицу',type:'number',key:'hours'},'mixed');
assert.throws(()=>evidence('60 минут','60',{name:'Работа на единицу',type:'number',key:'hours'},'mixed'));
assert.throws(()=>evidence('60','60',{name:'Работа на единицу',type:'number',key:'hours'},'mixed'));
assert.throws(()=>evidence('На единицу 60 минут; за период 60 часов.','60',{name:'Работа на единицу',type:'number',key:'hours'},'mixed'));
assert.throws(()=>evidence('12000₽','12000',{name:'Расходы',type:'number',key:'amount'},'datefact'));
evidence('30 см','0.3',{name:'Ширина',type:'number',key:'width'});assert.throws(()=>evidence('30 см','30',{name:'Ширина',type:'number',key:'width'}));
evidence('200 г','0.2',{name:'Масса',type:'number',key:'usage',measureUnit:'кг'});assert.throws(()=>evidence('200 г','200',{name:'Масса',type:'number',key:'usage',measureUnit:'кг'}));
assert.throws(()=>evidence('20 единиц','20',{name:'Цена',type:'number',key:'amount'}));
assert.throws(()=>evidence('20 единиц','0.02',{name:'Часы',type:'number',key:'hours'}));
evidenceBox.validate({}, {field:{name:'Материал',kind:'row',rowKind:'materials'},value:JSON.stringify({name:'Фетр',cost:12000,qty:20,unit:'м²'}),evidence:[{source:'money',quote:'12000'},{source:'qty',quote:'20'}]});
assert.throws(()=>evidenceBox.validate({}, {field:{name:'Материал',kind:'row',rowKind:'materials'},value:JSON.stringify({name:'Фетр',cost:20,qty:12000,unit:'м²'}),evidence:[{source:'money',quote:'12000'},{source:'qty',quote:'20'}]}),'different source units cannot be swapped');
const factsSource=panel.slice(panel.indexOf('function guruAiSaveFactEntries('),panel.indexOf('// Работа ИИ, приостановленная'));
const currentSource=panel.slice(panel.indexOf('function guruAiUnitFactCurrent('),panel.indexOf('function guruAiUnitEvidence('));
const factsStore={facts:[],unanswered:{}},factBox={Date,Math,JSON,guruAiSessionStore:()=>factsStore,guruAiText:x=>String(x??'').trim(),guruAiOwner:s=>s.productId,guruAiUnitSnapshot:()=>({model:{business:factBox.period}}),period:{periodStart:'',periodEnd:''}};vm.createContext(factBox);vm.runInContext(factsSource+currentSource+';globalThis.save=guruAiSaveFactEntries;globalThis.current=guruAiUnitFactCurrent;',factBox);
const unitSession={domain:'unit',scope:'product',productId:'period-product'},answer=(value)=>factBox.save(unitSession,[{question:'Оплата за период?',answer:value,field_ids:['labor:worker:cost']}]);
answer('12000');assert.equal(factsStore.facts[0].source_period,null);assert.equal(factBox.current(factsStore.facts[0],{periodStart:'2026-11-01',periodEnd:'2026-11-30'}),false);
factBox.period={periodStart:'2026-11-01',periodEnd:'2026-11-30'};answer('15000');const november=factsStore.facts[1];
factBox.period={periodStart:'2026-12-01',periodEnd:'2026-12-31'};answer('16000');assert.equal(factsStore.facts.length,3);assert.equal(factsStore.facts[0].answer,'12000');assert.equal(november.answer,'15000');
assert.equal(factBox.current(november,factBox.period),false);assert.equal(factBox.current(factsStore.facts[2],factBox.period),true);
factBox.save(unitSession,[{id:november.id,question:november.question,answer:'15500'}]);assert.equal(november.source_period.start,'2026-11-01');assert.equal(factsStore.facts[2].answer,'16000');
groups.push('unscoped expenses are inactive; same question retains distinct period records; editing historical ID never retargets period');
groups.push('client source-quote/numeric/currency grounding and explicit minute-to-hour conversion; invented values blocked');
// A new proposal batch must never reuse an earlier accepted alias while its
// new material is still awaiting approval (otherwise a valid but wrong ID wins).
const writeSource=panel.slice(panel.indexOf('async function guruAiUnitWrite('),panel.indexOf('function guruAiUnitPreview('));
let commits=0;const dependencyBox={guruAiReviewOf:()=>({items:[{id:'append:materials'}],bindings:{materials:'old-material'},fingerprint:'same'}),guruAiCheckContext:()=>{},guruAiUnitEvidence:()=>{},guruAiUnitApi:()=>({commit:()=>{commits++;return {before:'before',after:'after',created:{materials:'new-material'}}}}),guruAiSessionStore:()=>({undos:{}}),flashSaving:()=>{}};vm.createContext(dependencyBox);vm.runInContext(writeSource+';globalThis.write=guruAiUnitWrite',dependencyBox);
const dependency=await dependencyBox.write({productId:'synthetic',undo:[]},[{field:{kind:'row',id:'append:baseMaterials'},value:JSON.stringify({materialId:'@new:materials',usage:1})}]);
assert.equal(commits,0);assert.equal(dependency.saved.length,0);assert.match(dependency.failed[0],/Сначала/);
groups.push('pending new source cannot bind to an alias accepted in a previous proposal batch');
// Execute the existing server handler with a model stub. No child process can run.
const nativeRequire=createRequire(new URL('gpt-fill-server.cjs',root));
const required=name=>{if(name==='child_process')return {spawn:()=>{throw Error('PAID MODEL FORBIDDEN IN TEST')}};return nativeRequire(name)};
const box={require:required,module:{exports:{}},exports:{},console,process,Buffer,setTimeout,clearTimeout,URL};vm.createContext(box);
vm.runInContext(server+'\nglobalThis.testImprove=handleImprove;globalThis.setReply=answer=>{runCodex=async(prompt,schema)=>{globalThis.prompt=prompt;globalThis.schema=schema;return {answer}}};',box);
const body={mode:'gate0_improve',domain:'unit_economics',phase:'analyze',job:'synthetic',fields:[{id:'business.volume',kind:'scalar',value:''},{id:'pricing.markup',kind:'scalar',value:'80'}],project:{selected_product:{id:'synthetic-goat'},sources:[{id:'fact1',text:'План 20 единиц'}],asked_questions:['Уже отвеченный вопрос']}};
box.setReply({questions:[{question:'Уже отвеченный вопрос',field_ids:['business.volume']},{question:'Сколько единиц Козы планируете продать?',why:'Распределение затрат',field_ids:['business.volume']},{question:'Какая наценка?',field_ids:['pricing.markup']}],improvements:[{id:'business.volume',value:'20',why:'Подтверждённый план',evidence:[{source:'fact1',quote:'20 единиц'}]},{id:'native.profit',value:'999999',evidence:[{source:'missing',quote:'fake'}]}],conflicts:[]});
let response;await box.testImprove(body,{},(_r,status,payload)=>{response={status,payload}});
assert.equal(response.status,200);assert.equal(response.payload.unit_profile,1);assert.equal(response.payload.questions.length,1);assert.match(response.payload.questions[0].question,/Козы/);assert.equal(response.payload.improvements.length,1);assert.equal(response.payload.improvements[0].id,'business.volume');assert(box.prompt.includes('Не считай цены'));assert(box.schema.required.includes('improvements'));
groups.push('same gate0_improve handler/model runner, structured numeric profile,1question,known/asked suppression and whitelist/evidence filtering; no paid call');
// Regression: a filled seed is not confirmed, so its clarification must survive.
const filledBody={...body,fields:[{id:'pricing.fees',kind:'scalar',value:'0',confirmed:false}],project:{selected_product:{id:'synthetic-goat'},sources:[],asked_questions:[]}};
box.setReply({questions:[{question:'Подтвердите комиссии и налоги, %',why:'Ноль мог быть подставлен автоматически',field_ids:['pricing.fees']}],improvements:[],conflicts:[]});
await box.testImprove(filledBody,{},(_r,status,payload)=>{response={status,payload}});assert.equal(response.payload.questions.length,1);assert.equal(response.payload.diagnostics.questions_received,1);
const newBody={...body,source_autofill:true,project:{...body.project,sources:[{id:'fact1',text:'20 единиц',field_ids:['business.volume']}]}};
box.setReply({questions:[{question:'Вопрос не должен попасть в результат'}],improvements:[{id:'pricing.markup',value:'20',evidence:[{source:'fact1',quote:'20'}]},{id:'business.volume',value:'20',evidence:[{source:'fact1',quote:'20 единиц'}]}]});
await box.testImprove(newBody,{},(_r,status,payload)=>{response={status,payload}});
assert.equal(response.status,200);assert.equal(response.payload.questions.length,0);assert.equal(response.payload.improvements.length,1);assert.equal(response.payload.improvements[0].id,'business.volume');
assert.equal(box.schema.properties.questions,undefined);
const planBody={...body,phase:'complete_plan',fields:[{id:'business.volume',name:'План',type:'number',kind:'scalar',value:''}]};
box.setReply({'business.volume':{value:'25',basis:'Плановый выпуск по мощности одного рабочего места'}});
await box.testImprove(planBody,{},(_r,status,payload)=>{response={status,payload}});
assert.equal(response.status,200);assert.equal(response.payload.plan[0].value,'25');
assert.deepEqual(Array.from(box.schema.required),['business.volume']);
box.setReply({});await box.testImprove(planBody,{},(_r,status,payload)=>{response={status,payload}});
assert.equal(response.status,502);
const tmp=fs.mkdtempSync(path.join(nativeRequire('node:os').tmpdir(),'unit-receipts-test-'));
try{
  const receipt={format:'guru-unit-cost-v1',project_id:'qa',product_id:'q',currency:'RUB',period:{start:'2026-11-01',end:'2026-11-30'},cost:{name:'Мастерская',amount:3300}};
  const project={project_id:'qa',selected_product:{id:'q'},calculation:{business:{}}};
  const write=(id,data)=>fs.writeFileSync(path.join(tmp,'GURU-себестоимость-'+id+'.json'),JSON.stringify(data));
  write('nov',receipt);
  write('dec',{...receipt,cost:{name:'Мастерская',amount:2900},period:{start:'2026-12-01',end:'2026-12-31'}});
  write('foreign',{...receipt,product_id:'other',cost:{name:'Посторонняя',amount:1}});
  assert.equal(box.unitCostReceipt(project,tmp).amount,2900);
  project.calculation.business={periodStart:'2026-11-01',periodEnd:'2026-11-30'};
  assert.equal(box.unitCostReceipt(project,tmp).amount,3300);
  write('another-act',{...receipt,cost:{name:'Акт работ',amount:3300}});
  assert.equal(box.unitCostReceipt(project,tmp).amount,3300);
  write('conflict',{...receipt,cost:{name:'Мастерская',amount:3900}});
  assert.equal(box.unitCostReceipt(project,tmp).conflict,true);
}finally{fs.rmSync(tmp,{recursive:true,force:true});}
groups.push('complete plan schema, incomplete reply, latest matching project/product receipt, conflicting confirmed costs');
const url='https://supplier.example/item',offer={priceCurrency:'RUB',price:'5000','@type':'Offer',url};
const published=(offers,name='Товар')=>box.unitPublishedPrice('<script type="application/ld+json">'+JSON.stringify({'@type':'Product',name,url,offers})+'</script>',url,'Товар','2026-12-04');
assert.equal(published(offer).price,'5000');
for(const change of [{priceCurrency:'USD'},{priceValidUntil:'2026-01-01'},{availability:'https://schema.org/Discontinued'},{businessFunction:'LeaseOut'},{url:url+'-2'}])assert.equal(published({...offer,...change}),null);
assert.equal(published([offer,offer]),null);assert.equal(published(offer,'Другой товар'),null);
groups.push('source-autofill forbids questions, preserves exact field provenance and verifies the single current RUB sale offer');
const statusSource=panel.slice(panel.indexOf('function guruAiUnitStatus('),panel.indexOf('function guruAiUnitContext('));const retryBox={guruAiReviewOf:()=>({fingerprint:'same',stage:'done'}),guruAiPending:()=>null,guruAiLevelFingerprint:()=> 'same',guruAiImprovementItems:()=>[{id:'valid-proposal'}],guruAiScopeFacts:()=>[]};vm.createContext(retryBox);vm.runInContext(statusSource+';globalThis.status=guruAiUnitStatus',retryBox);assert.equal(retryBox.status({busy:'',error:'one proposal rejected'},[]).next,'retry');


// Original default handler remains byte-equal after the domain's early return.
if(process.env.GURU_GATE0_BEFORE){const before=fs.readFileSync(process.env.GURU_GATE0_BEFORE,'utf8');const a="  const phase = ['analyze', 'apply'].includes(body.phase)";const b='/* ---------- Недостающие факты';assert.equal(server.slice(server.indexOf(a),server.indexOf(b)),before.slice(before.indexOf(a),before.indexOf(b)));groups.push('Gate0 default server calculation/analysis/generation/quality path byte-equal');}
assert(panel.includes('if (s.domain === "unit") return guruAiUnitExchange(s, "analyze");'));
assert(panel.includes('if (s.domain === "unit") return guruAiUnitWrite(s, entries);'));
console.log(JSON.stringify({status:'PASS',groups,checks:groups.length},null,2));

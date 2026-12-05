import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import path from 'node:path';
import {createRequire} from 'node:module';
import {createHash} from 'node:crypto';
const source=fs.readFileSync(new URL('../gate5-optimization.js',import.meta.url),'utf8');
const xlsxPath=process.env.GURU_SEARCH_XLSX_MODULE||'/Users/vl/Developer/guru-platform/node_modules/xlsx';
const XLSX=createRequire(import.meta.url)(xlsxPath);
const product='synthetic-a',other='synthetic-b';
let seq=0;
const workspace={project:{id:'synth-search',catalogItemsV189:[{id:product,name:'Садовая мебель'},{id:other,name:'Садовое освещение'}]},gate5:{manual:'keep',yandexDirect:{imports:[]},campaignRegistry:[],reports:{perf:[],query:[],placement:[]},periodSnapshots:[],links:[]},gate4Production:{campaigns:{}}};
const box={state:workspace,structuredClone,document:{addEventListener(){}},gate5CampaignProductIdV230:c=>String(c.product_id||c.productId||''),
  makeId:prefix=>prefix+'-'+(++seq),g5Div:(a,b)=>a/b,console};
vm.createContext(box);
vm.runInContext(source.slice(0,source.indexOf('// Native integration follows.')),box);
for(const name of ['g5DirectComparisonKey','g5DirectComparable','g5DirectQuery','g5DirectDimensionValue','g5DirectActionContext','g5DirectStructure']){
  const start=source.indexOf('function '+name+'('),end=source.indexOf('\n}',start);
  assert(start>=0&&end>start,name);vm.runInContext(source.slice(start,end+2),box);
}
vm.runInContext(source.slice(source.indexOf('// Search reports are a view')),box);
const plain=value=>JSON.parse(JSON.stringify(value));
function sheets(bytes){
  const book=XLSX.read(bytes,{type:'buffer',cellDates:false});
  return Object.fromEntries(book.SheetNames.map(name=>[name,XLSX.utils.sheet_to_json(book.Sheets[name],{header:1,defval:'',raw:false})]));
}
const fileData=(fileName,bytes,kind)=>({payload:box.g5SearchPrepare(fileName,sheets(bytes),kind),base64:bytes.toString('base64'),
  digest:createHash('sha256').update(bytes).digest('hex')});
function matrix({period='01.10.2026 — 14.10.2026',kind='search',placement='Поиск',spend='15',meta=true,foreign=false}={}){
  return [['Отчет: Мастер отчетов'],['Клиент: Тест (test-direct)'],['Период: '+period],...(meta?
    [['Часовой пояс: Europe/Moscow'],['Цель: Заказ сайта'],['Атрибуция: Последний переход'],['НДС: Без НДС'],['Фильтры отчета: один срез']]:[]),
    ['№ Кампании','Кампания','№ Группы','№ Объявления','Тип площадки',...(kind==='queries'?['Поисковый запрос']:[]),'Product ID','Показы','Клики','Расход, руб.','Конверсии'],
    ['888701','Независимая кампания','888702','9765432109876543001',placement,...(kind==='queries'?['садовые кресла']:[]),product,'100','10',spend,'0'],
    ...(foreign?[['888701','Независимая кампания','888702','9765432109876543002',placement,...(kind==='queries'?['иностранная группа']:[]),other,'250','5','45','2']]:[]),
    ['Итого','','','','',...(kind==='queries'?['']:[]),'',foreign?'350':'100',foreign?'15':'10',foreign?String(Number(spend)+45):spend,foreign?'2':'0']];
}
function workbook(rows){
  const book=XLSX.utils.book_new();
  XLSX.utils.book_append_sheet(book,XLSX.utils.aoa_to_sheet(rows),'Report');
  return XLSX.write(book,{type:'buffer',bookType:'xlsx'});
}
const adOriginal={headline:'Мебель для сада',text:'Складные стулья из дерева для террасы. Деревянные стулья для сада. Размеры и фото в каталоге.',
  url:'https://synthetic-furniture.example/catalog',type:'Текстово-графическое'};
const adCopies=[
  {headline:'Складные стулья из дерева для террасы',text:'Посмотрите размеры и фото в каталоге.',quote:'Размеры и фото в каталоге'},
  {headline:'Деревянные стулья для сада',text:'Выберите складные стулья из дерева для террасы.',quote:'Складные стулья из дерева'},
];
const creativeMatrix=(options={})=>{
  const rows=matrix(options),hi=rows.findIndex(row=>row[0]==='№ Кампании');
  rows[hi].push('Заголовок','Текст','Ссылка','Тип объявления');
  rows[hi+1].push(adOriginal.headline,adOriginal.text,adOriginal.url,adOriginal.type);
  return rows;
};
const fixtureDir=process.env.GURU_SEARCH_FIXTURES_DIR;
if(fixtureDir){
  const expected=[
    ['2026-12-02_00-22-58_k-apple-ru.xlsx','queries',538,10724.98,0.10,2337,27.56],
    ['2026-12-02_01-00-27_k-apple-ru.xlsx','search',1530,10724.92,0.04,10782,5.97],
  ];
  const sample=structuredClone(workspace);
  for(const [name,kind,rows,detail,delta,impressions,ctr] of expected){
    const bytes=fs.readFileSync(path.join(fixtureDir,name)),file=fileData(name,bytes,kind);
    const p=file.payload;
    assert.equal(p.searchTemplateV1.proof,'confirmation');
    assert.equal(p.records.length,rows);
    assert.deepEqual([...new Set(p.records.map(r=>r.groupId))].sort(),['5802164424','5802560406','5802569984']);
    assert.throws(()=>box.g5SearchCommitBatch(sample,[file],'',false),/Подтвердите/);
    sample.gate5=box.g5SearchCommitBatch(sample,[file],'',true);
    const [item]=box.g5SearchDocs(sample,kind,'');
    assert.equal(item.campaign.cabinetId,'714675375');
    assert.equal(item.meta.accountId,'k-apple-ru');
    assert.equal(item.meta.periodStart,'2025-12-02');
    assert.equal(item.meta.periodEnd,'2026-12-01');
    assert.equal(item.rows.length,rows);
    assert.equal(item.doc.originalXlsxV1.base64,bytes.toString('base64'));
    if(kind==='search')assert(item.rows.some(row=>row.adId==='1922100362207279977'));
    else assert(item.rows.every(row=>!row.adId));
    const facts=box.g5SearchFacts(item);
    assert.equal(facts.metrics.spend,10724.88);
    assert.equal(facts.detail.spend,detail);
    assert.equal(facts.delta.spend,delta);
    assert.equal(facts.metrics.impressions,impressions);
    assert.equal(facts.metrics.clicks,644);
    assert.equal(+facts.metrics.ctr.toFixed(2),ctr);
    assert.equal(facts.metrics.conversions,0);
    assert.equal(facts.metrics.cpa,null);
    if(kind==='queries')assert.equal(item.rows.filter(row=>!box.g5DirectQuery(row.query)).length,3);
  }
  assert.equal(sample.gate5.campaignRegistry.length,1);
  console.log('PASS 2 reference XLSX, 2068 detail rows, official totals, rounding delta, exact source bytes');
}
const data=(opts,kind=opts.kind||'search')=>fileData('synthetic.xlsx',workbook(matrix(opts)),kind);
assert.throws(()=>data({placement:'Поиск и РСЯ'}),/место показа/);
assert.throws(()=>data({kind:'queries'},'search'),/Поисковые запросы/);
assert.throws(()=>data({period:'текущий месяц'}),/отчётный период/);
const current=data({foreign:true});
const bad={...current,payload:structuredClone(current.payload)};
bad.payload.records[0].productId='not-in-project';
const before=JSON.stringify(workspace);
assert.throws(()=>box.g5SearchCommitBatch(workspace,[current,bad],product,true),/product_id/);
assert.equal(JSON.stringify(workspace),before);
workspace.gate5=box.g5SearchCommitBatch(workspace,[current],product,false);
const pDoc=box.g5SearchDocs(workspace,'search',product)[0];
assert.equal(pDoc.rows.length,1);
assert.equal(pDoc.rows[0].adId,'9765432109876543001');
assert.equal(pDoc.rawAllowed,false);
assert.equal(box.g5SearchFacts(pDoc,'888702').metrics.spend,15);
assert.equal(box.g5SearchFacts(box.g5SearchDocs(workspace,'search',other)[0]).metrics.spend,45);
assert.equal(box.g5SearchFacts(box.g5SearchDocs(workspace,'search','')[0]).metrics.spend,60);
assert.equal(box.g5SearchCommitBatch(workspace,[{...current,payload:{...current.payload,fileName:'renamed.xlsx'}}],product,false),workspace.gate5);
const prior=data({period:'17.09.2026 — 30.09.2026',spend:'12',foreign:true});
const revision=data({spend:'17',foreign:true});
workspace.gate5=box.g5SearchCommitBatch(workspace,[prior,revision],product,false);
assert.equal(workspace.gate5.manual,'keep');
assert.equal(workspace.gate5.campaignRegistry.length,1);
assert.equal(workspace.gate5.yandexDirect.imports.length,3);
assert.equal(workspace.gate5.periodSnapshots.length,2);
assert.equal(workspace.gate5.yandexDirect.imports[0].supersededBy,workspace.gate5.yandexDirect.imports[2].id);
assert.equal(workspace.gate5.yandexDirect.imports[0].originalXlsxV1.base64,current.base64);
const docs=box.g5SearchDocs(workspace,'search',product),latest=docs.find(doc=>!doc.doc.supersededBy);
const trend=box.g5SearchTrend(latest,docs,'888702');
assert.equal(trend.previous.meta.periodEnd,'2026-09-30');
assert.deepEqual(plain(trend.metrics.spend),{absolute:5,relative:5/12});
assert.equal(trend.metrics.ctr.relative,null);
const overlap=data({period:'30.09.2026 — 13.10.2026',spend:'123',foreign:true});
workspace.gate5=box.g5SearchCommitBatch(workspace,[overlap],product,false);
assert.equal(box.g5SearchTrend(latest,box.g5SearchDocs(workspace,'search',product)).previous.meta.periodEnd,'2026-09-30');
assert.equal(box.g5SearchDocs(workspace,'queries',product).length,0);
// Reviewer regressions: unknown coverage, hidden worksheets, historical owner
// and previously cached recommendations must not cross product boundaries.
const unknown=structuredClone(workspace);
const unknownFirst=data({meta:false,period:'01.11.2026 — 14.11.2026',foreign:true});
unknown.gate5=box.g5SearchCommitBatch(unknown,[unknownFirst],product,false);
const unknownRevision=data({meta:false,period:'01.11.2026 — 14.11.2026',foreign:true,spend:'17'});
const unchanged=JSON.stringify(unknown);
assert.throws(()=>box.g5SearchCommitBatch(unknown,[unknownRevision],product,false),/охват/);
assert.equal(JSON.stringify(unknown),unchanged);
unknown.gate5=box.g5SearchCommitBatch(unknown,[unknownRevision],product,false,{},true);
assert.equal(unknown.gate5.yandexDirect.imports.at(-2).supersededBy,unknown.gate5.yandexDirect.imports.at(-1).id);
const originalCase=structuredClone(workspace);
const single={...data({period:'15.11.2026 — 28.11.2026'}),singleWorksheet:true};
for(const [scope,one,allowed] of [['',true,false],[product,false,false],[product,true,true]]){
  const copy=structuredClone(originalCase);
  copy.gate5=box.g5SearchCommitBatch(copy,[{...single,singleWorksheet:one}],scope,false);
  const report=box.g5SearchDocs(copy,'search',product).find(row=>row.meta.periodStart==='2026-11-15');
  assert.equal(report.rawAllowed,true);
  assert.equal(report.downloadAllowed,allowed);
  assert.equal(box.g5SearchDocs(copy,'search','').find(row=>row.doc.id===report.doc.id).downloadAllowed,true);
}
const attribution=structuredClone(workspace.gate5);
const campaign=attribution.campaignRegistry[0];
campaign.productId=product;
attribution.reports={perf:[{productId:other,campaignInternalId:campaign.id}],query:[],placement:[]};
assert.equal(box.g5SearchOwnership(attribution,campaign,'test-direct')({groupId:'another-group'}),'');
const stale=structuredClone(pDoc);
stale.doc.searchAnalysisV1={['["'+product+'"]']:{scope:box.g5SearchAnalysisScope(stale),actions:[]}};
assert(box.g5SearchApplicableReview(stale));
stale.rows.push({...stale.rows[0],sourceRow:999});
assert.equal(box.g5SearchApplicableReview(stale),null);
console.log('PASS Search placement, atomic local preparation, product isolation, originals, dedup and historical trend');

function syntheticSearchReview(kind){
  const wm={...structuredClone(workspace),project:{...workspace.project,id:'synthetic-furniture-acceptance'},
    gate5:{campaignRegistry:[],yandexDirect:{imports:[],structureSnapshots:[]},reports:{perf:[],query:[],placement:[]},periodSnapshots:[],links:[]}};
  const rows=kind==='search'?creativeMatrix():matrix({kind:'queries'});
  const header=rows.findIndex(row=>row[0]==='№ Кампании');
  if(kind==='queries'){
    rows[header+1][5]='ремонт садовых кресел';
    const target=[...rows[header+1]];
    target[5]='садовые кресла';target[7]='200';target[8]='40';target[9]='80';target[10]='3';
    rows.splice(header+2,0,target);
    rows.at(-1).splice(7,4,'300','50','95','3');
    wm.gate5.yandexDirect.structureSnapshots=[{campaignId:'888701',sourceAccountId:'test-direct',records:[
      {groupId:'888702',adId:'9765432109876543001',phrase:'садовые кресла',phraseStatus:'Активна',groupNegatives:'аренда'},
    ]}];
  }
  const parsed=fileData('synthetic-'+kind+'.xlsx',workbook(rows),kind);
  wm.gate5=box.g5SearchCommitBatch(wm,[parsed],product,false);
  wm.gate5.campaignRegistry[0].productId=product;
  const docs=box.g5SearchDocs(wm,kind,product),item=docs[0];
  return {wm,docs,item,report:box.g5SearchAnalysisContext(wm,item,kind,docs)};
}
box.G5_EVAL_DOCS={yandex:{verified:true,url:'https://yandex.ru/support/direct/ru/efficiency/text-and-title'}};
box.g5DirectOrigin=()=>null; // No approved plan or forecast in this fixture.
const creative=syntheticSearchReview('search'),queryReview=syntheticSearchReview('queries');
assert.equal(creative.report.batches.length,1);
assert.equal(queryReview.report.batches.length,1);
assert.equal(queryReview.report.sources.find(row=>row.direct.analysisScope==='888702').direct.structureVerified,true);
const adSource=creative.report.sources.find(row=>row.direct.analysisScope==='888702');
const evidence=adSource.direct.rows[0];
assert.deepEqual(plain(evidence.context.material),adOriginal);
assert.equal(evidence.ad,'9765432109876543001');
const copies={observation_id:adSource.id,campaign_id:'888701',object_kind:'ad',object_id:evidence.ad,source_row:String(evidence.sourceRow),
  operation:'revise_creative',value:'draft-search-ad',priority:'medium',proof:'hypothesis',metric:'clicks',observed:'10',
  evidence_quote:'"clicks":10',what:'Варианты для теста',where:'Яндекс Директ',check:'Сравнить с текущим объявлением при тех же условиях.',
  why:'Заголовок не говорит о складных стульях',reasoning:'Протестировать более конкретный заголовок',review_after:'Следующий сопоставимый период',
  expected:'Рост выручки на 50%',success_direction:'observe',reference_id:'',ad_copy:adCopies};
const server=fs.readFileSync(new URL('../gpt-fill-server.cjs',import.meta.url),'utf8');
let modelAnswer={summary:'Синтетика',findings:[],questions:[],actions:[copies]},reply,modelOptions;
const backend={running:false,progressStart(){},progressFinish(){},runCodex:async(_prompt,schema,options)=>{
  modelOptions=options;assert(schema.properties.actions.items.required.includes('ad_copy'));return {answer:modelAnswer};
}};
vm.createContext(backend);
vm.runInContext(server.slice(server.indexOf('const EVALUATION_AI_SCHEMA'),server.indexOf('// Calendar profile of the existing workbench assistant.')),backend);
const oldAudit={};
assert.equal(backend.validateDirectEvaluationActions([copies],[adSource],oldAudit).length,0);
assert.equal(oldAudit.channel,1,'legacy Search profile is unchanged');
await backend.handleEvaluationImprove({project:{...creative.report.context,directAnalysis:true,sources:creative.report.sources}},{},
  (_res,status,data)=>{reply={status,data};});
assert.equal(reply.status,200);
assert.equal(reply.data.search_report_profile,2);
assert.equal(modelOptions.telemetry,true);
assert.deepEqual(plain(reply.data.actions[0].ad_copy),adCopies);
assert.doesNotMatch(reply.data.actions[0].expected,/50%/);
assert.equal(reply.data.actions[0].success_direction,'observe');
const action=box.g5SearchAction(reply.data.actions[0],adSource,creative.item,'search');
assert.deepEqual(plain(action.adCopy),adCopies);
assert.equal(action.ad,evidence.ad);
for(const invalid of [
  {...copies,object_id:'9765432109876543003'},
  {...copies,ad_copy:[adCopies[0],{...adCopies[1],headline:'Доставка сегодня'}]},
  {...copies,ad_copy:[adCopies[0],{...adCopies[1],text:'Скидка 20%'}]},
  {...copies,ad_copy:[adCopies[0],{...adCopies[1],headline:'Сад '.repeat(20).trim()}]},
  {...copies,ad_copy:[adCopies[0],adCopies[0]]},
  {...copies,ad_copy:[adCopies[0],{...adCopies[1],quote:'Гарантия производителя'}]},
]){
  assert.equal(backend.validateDirectEvaluationActions([invalid],[adSource],{},true).length,0);
}
const negation=structuredClone(adSource);
Object.assign(negation.direct.rows[0].context.material,{headline:'Чехлы не из кожи',text:'Тканевые чехлы для мебели. Не из кожи.'});
assert.equal(backend.validateDirectEvaluationActions([{...copies,ad_copy:[
  {headline:'Чехлы из кожи',text:'Выберите чехлы из кожи.',quote:'из кожи'},
  {headline:'Выберите чехлы из кожи',text:'Посмотрите чехлы из кожи.',quote:'из кожи'},
]}],[negation],{},true).length,0);
const analogy=structuredClone(adSource);
Object.assign(analogy.direct.rows[0].context.material,{headline:'Похоже на натуральную кожу',
  text:'Чехлы имитируют натуральную кожу. Текстура кожи на ткани.'});
assert.equal(backend.validateDirectEvaluationActions([{...copies,ad_copy:[
  {headline:'Посмотрите натуральную кожу',text:'Выберите натуральную кожу.',quote:'натуральную кожу'},
  {headline:'Выберите натуральную кожу',text:'Посмотрите натуральную кожу.',quote:'натуральную кожу'},
]}],[analogy],{},true).length,0);
const missing=structuredClone(adSource);delete missing.direct.rows[0].context.material;
assert.equal(backend.validateDirectEvaluationActions([copies],[missing],{},true).length,0);
const ambiguousCreative={...creative.item,rows:[...creative.item.rows,{...creative.item.rows[0],
  sourceRow:93,sourceFields:{...creative.item.rows[0].sourceFields,Заголовок:'Другая редакция'}}]};
assert.equal(box.g5SearchCreativeSources(ambiguousCreative,null).size,0);
const conflictingAlias={...creative.item,rows:[...creative.item.rows,{...creative.item.rows[0],
  sourceRow:94,sourceFields:{Заголовок:'Редакция А','Заголовок 1':'Редакция Б'}}]};
assert.equal(box.g5SearchCreativeSources(conflictingAlias,null).size,0);
assert.equal(box.g5SearchCreativeSources(creative.item,()=>other).size,0);
assert.equal(box.g5SearchAction(copies,adSource,creative.item,'queries'),null);
const deliver=async(input,actions)=>{
  modelAnswer={summary:'Синтетика',findings:[{text:'Есть исходная строка',source_ids:[input.report.sources[0].id]}],questions:[],actions};
  await backend.handleEvaluationImprove({project:{...input.report.context,directAnalysis:true,sources:input.report.sources}},{},
    (_res,status,data)=>{reply={status,data};});
  assert.equal(reply.status,200);
  return reply.data;
};
const partial={...copies,observation_id:'888702',what:'',why:'',where:'',check:'',expected:'',reasoning:'',review_after:''};
let received=await deliver(creative,[partial]);
assert.equal(received.actions.length,1);
assert.equal(received.validation.source_key_resolved,1);
assert.deepEqual(plain(received.actions[0].ad_copy),adCopies);
assert.equal(box.g5SearchAction(received.actions[0],adSource,creative.item,'search').ad,evidence.ad);
for(const wrong of [{...partial,source_row:'99'},{...partial,object_id:'9765432109876543002'},
  {...partial,campaign_id:'888709'},{...partial,observed:'99'},{...partial,observation_id:creative.report.sources[0].id}]){
  received=await deliver(creative,[wrong]);
  assert.equal(received.actions.length,0);
}
const adKnown=new Map(creative.report.sources.map(source=>[source.id,source.text]));
assert.equal(backend.prepareSearchReportAction(partial,[...creative.report.sources,{...adSource,id:'ambiguous'}],adKnown,{}),null);
const repeated=structuredClone(adSource);repeated.direct.rows.push(structuredClone(evidence));
assert.equal(backend.prepareSearchReportAction(partial,[repeated],adKnown,{}),null);
assert.equal(backend.validateDirectEvaluationActions([copies],[repeated],{},true).length,0);
const querySource=queryReview.report.sources.find(row=>row.direct.analysisScope==='888702');
const queryRow=querySource.direct.rows.find(row=>row.query.startsWith('ремонт'));
const negative={...partial,campaign_id:'888701',object_kind:'group',object_id:'888702',source_row:String(queryRow.sourceRow),
  operation:'add_negative',value:'ремонт',metric:'clicks',observed:'10',ad_copy:[]};
received=await deliver(queryReview,[negative]);
assert.equal(received.actions.length,1);
assert.equal(received.actions[0].observation_id,querySource.id);
assert.equal(box.g5SearchAction(received.actions[0],querySource,queryReview.item,'queries').copyValue,'ремонт');
console.log('PASS scoped creative brief, exact source recovery, distinct copy, no unsupported words, legacy contract preserved');

// Used once to generate the local synthetic inputs for live acceptance. No network here.
if(process.env.GURU_SEARCH_SYNTHETIC_INPUTS){
  const folder=process.env.GURU_SEARCH_SYNTHETIC_INPUTS;
  for(const [kind,input] of [['queries',queryReview.report],['search',creative.report]]){
    assert.equal(input.batches.length,1);
    fs.writeFileSync(path.join(folder,kind+'.json'),JSON.stringify({
      mode:'gate0_improve',domain:'gate4_optimization',phase:'analyze',
      request_scope:'synthetic-furniture-acceptance|'+kind+'|'+Date.now(),job:'synthetic-'+kind,
      project:{...input.context,sources:input.batches[0],directAnalysis:true},
    }),{flag:'wx',mode:0o600});
  }
}

if(process.env.GURU_SEARCH_REPORTS_BROWSER==='1'){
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
    try{
      if(await evaluate(`Boolean(${expression})`))return;
    }catch(error){
      if(!/context.*destroyed|Cannot find context|Inspected target navigated|Promise was collected/i.test(error.message))throw error;
    }
    await wait(100);
  }
  throw new Error(`Timeout: ${expression}; diagnostics ` + JSON.stringify(await evaluate(`({gate:typeof activeGateId==='undefined'?'':activeGateId,view:typeof activeView==='undefined'?'':activeView,errors:window.smokeErrors,messages:[...document.querySelectorAll('[data-g5-search-message]')].map(n=>n.textContent),calls:window.mockCalls,analysis:[...document.querySelectorAll('[data-g5-search-disclosure=analysis]')].map(n=>({open:n.open,text:n.textContent.slice(0,200)})),reviews:state?.gate5?.yandexDirect?.imports.map(doc=>Object.keys(doc.searchAnalysisV1||{})),body:document.body.innerText.slice(-500)})`)));
};


try{
  const cdp='http://127.0.0.1:'+browserPort+'/json';
  browser=new Cdp((await(await fetch(cdp+'/version')).json()).webSocketDebuggerUrl);
  ({browserContextId}=await browser.call('Target.createBrowserContext'));
  await browser.call('Browser.grantPermissions',{origin:new URL(appUrl).origin,permissions:['clipboardReadWrite','clipboardSanitizedWrite'],browserContextId});
  ({targetId}=await browser.call('Target.createTarget',{url:'about:blank',browserContextId}));
  page=new Cdp((await(await fetch(cdp)).json()).find(t=>t.id===targetId).webSocketDebuggerUrl);
  await page.call('Page.enable');
  await page.call('Page.bringToFront');
  await page.call('Emulation.setFocusEmulationEnabled',{enabled:true});
  await page.call('Emulation.setDeviceMetricsOverride',{width:1440,height:940,deviceScaleFactor:1,mobile:false});
  await page.call('Page.addScriptToEvaluateOnNewDocument',{source:`
    window.smokeDocumentToken=crypto.randomUUID();window.smokeErrors=[];addEventListener('error',e=>smokeErrors.push(e.message));
    addEventListener('unhandledrejection',e=>smokeErrors.push(String(e.reason)));
    const realFetch=fetch.bind(window);
    window.g5TreeGptRequests=0;
    window.fetch=(req,opts)=>{
      const url=String(req?.url||req);
      if(url.includes('/__guru-gpt-fill')){
        window.g5TreeGptRequests++;
        return Promise.resolve(new Response('{}',{status:503}));
      }
      return url.includes('/api/')?Promise.resolve(new Response('{}',{status:200})):realFetch(req,opts);
    };
  `});
  await page.call('Page.navigate',{url:appUrl});
  await waitFor('document.readyState==="complete" && typeof g5SearchWorkspace==="function" && !document.body.inert');
  await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
  const sheetJs=fs.readFileSync(path.join(xlsxPath,'dist/xlsx.full.min.js'),'utf8');
  await evaluate(sheetJs);
  await evaluate(`window.g5SmokeSetup=(async()=>{
    rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();
    projects=['test-a','test-b'].map(id=>({id,name:'Синтетика '+id,createdAt:'2026-11-20T00:00:00Z',lifecycleStatus:'active'}));
    saveProjects();
    for(const meta of projects){
      activeProjectId=meta.id;state=createFreshWorkspace(meta);
      state.project.catalogItemsV189=[{id:'synthetic-a',name:'Садовая мебель',continuum:'pure_product'},{id:'synthetic-b',name:'Освещение',continuum:'pure_product'}];
      state.project.gate0ScopeUiV194={selectedProductId:'synthetic-a',selectedCategoryId:'__uncategorized__'};
      state.gate5=gate5BlankState();state.gate5.manual='keep';
      state.ui.g5EvalToolView={scope:'product',tool:'yandex_direct',productId:'synthetic-a'};
      state.gate5.campaignRegistry=[{id:'test-campaign',name:'Независимая кампания',cabinetId:'888701',platform:'Яндекс',
        type:'Поиск',sourceKey:'["yandex_direct","test-direct","888701"]',evaluation:{tool:'yandex_search',accountId:'test-direct'}}];
      state.gate5.yandexDirect.structureSnapshots=[];
      state.gate6Calendar={entries:[{id:'saved-cal',title:'Сохранённое мероприятие',date:'2026-12-01',status:'planned',productIds:['synthetic-a']}]};
      guruWorkspaceIdbMode.add(meta.id);
      if(!await guruPersistStateFast({durable:true,cloud:false}))throw Error('seed not durable: '+meta.id);
    }
    await openProject('test-a');guruNavigateToGate('gate-5');return true;
  })()`);
  const productScope='[data-gate-scope="product"] [data-g5-search-panel="search"]';
  const queryScope='[data-gate-scope="product"] [data-g5-search-panel="queries"]';
  const companyScope='[data-gate-scope="company"] [data-g5-search-panel="search"]';
  const select=(scope,sub='')=>'document.querySelector('+JSON.stringify(scope+(sub?' '+sub:''))+')';
  const click=(scope,sub)=>evaluate(select(scope,sub)+'.click()');
  await waitFor(select(productScope));
  const rootScope=scope=>'[data-gate-scope="'+scope+'"]';
  const yandex=scope=>rootScope(scope)+' [data-g5-eval-platform="Яндекс"]';
  const family=scope=>yandex(scope)+' [data-g5-eval-family="yandex_direct"]';
  const leaf=(scope,tool)=>family(scope)+' > [data-g5-eval-tool="'+tool+'"]';
  const layout=scope=>evaluate(`(()=>{
    const scopeNode=${select(rootScope(scope))},platform=${select(yandex(scope))},direct=${select(family(scope))};
    const labels=[...platform.querySelectorAll(':scope > .g2sb-body > section')].map(section=>[
      section.getAttribute('aria-label'),[...section.children].filter(n=>n.matches('details')).map(n=>n.querySelector(':scope > summary strong').textContent.trim())
    ]);
    const places=[...direct.children].filter(n=>n.matches('details')).map(n=>[
      n.dataset.g5EvalTool,n.querySelector(':scope > summary strong').textContent.trim(),n.querySelectorAll(':scope > summary [data-g5-eval-import-status]').length
    ]);
    const webmaster=platform.querySelector('[data-g5-eval-tool=yandex_organic]');
    return {labels,places,platformTitle:platform.querySelector(':scope > summary strong').textContent.trim(),
      directTitle:direct.querySelector(':scope > summary strong').textContent.trim(),
      legacy:scopeNode.querySelectorAll('[data-g5-direct-workspace],[data-g5-eval-tool=yandex_direct]').length,
      duplicated:/Места показа|Яндекс Директ · Оценка и оптимизация|Яндекс Директ · Поиск ·/.test(platform.textContent),
      separateMetrika:scopeNode.querySelectorAll(':scope > [data-g5-eval-tool=yandex_metrika]').length,
      webmasterStatuses:webmaster.querySelectorAll(':scope > summary [data-g5-eval-import-status]').length,
      families:platform.querySelectorAll('[data-g5-eval-family]').length};
  })()`);
  const expectedLayout={labels:[['Реклама',['Яндекс Директ']],['Органический поиск',['Яндекс Вебмастер']]],
    places:[['yandex_search','Поиск',0],['yandex_rsya','РСЯ',1]],platformTitle:'Яндекс',directTitle:'Яндекс Директ',
    legacy:0,duplicated:false,separateMetrika:1,webmasterStatuses:1,families:1};
  assert.deepEqual(await layout('product'),expectedLayout);
  assert.deepEqual(await layout('company'),expectedLayout);
  // Exercise the real path through the native disclosure controls.
  for(const node of [yandex('product'),family('product')]){
    if(!await evaluate(select(node)+'.open'))await click(node,'> summary');
    await waitFor(select(node)+'.open');
  }
  if(!await evaluate(select(leaf('product','yandex_search'))+'.open'))
    await click(leaf('product','yandex_search'),'> summary');
  await waitFor(select(leaf('product','yandex_search'))+'.open');
  assert.deepEqual(await evaluate(`[...${select(leaf('product','yandex_search'))}.querySelectorAll('[data-g5-search-panel] h4')].map(n=>n.textContent)`),
    ['Поисковые запросы','Эффективность']);
  // Open the normal scope/platform disclosures before exercising visible controls.
  const reveal=scope=>evaluate(`(()=>{
    const panel=${select(scope)};
    for(let n=panel;n&&n!==els.contentArea;n=n.parentElement)
      if(n.matches('details')&&!n.open)g5EvalSetDisclosure(n,true);
    return panel.getClientRects().length>0;
  })()`);
  assert.equal(await reveal(productScope),true);
  assert.equal(await evaluate(`document.querySelectorAll('[data-g5-search-panel]').length`),2);
  assert.equal(await evaluate(select(productScope)+'?.closest("[data-g5-search-workspace]").querySelector("[data-g5-direct-workspace]")===null'),true);
  const bytes=workbook(creativeMatrix({foreign:true})),qbytes=workbook(matrix({kind:'queries',foreign:true}));
  const dispatch=async(scope,files)=>{
    await evaluate(`(()=>{
      const input=${select(scope,'[data-g5-search-files]')},dt=new DataTransfer();
      for(const [name,b64] of ${JSON.stringify(files.map(([k,b])=>[k,b.toString('base64')]))})
        dt.items.add(new File([Uint8Array.from(atob(b64),c=>c.charCodeAt(0))],name));
      input.files=dt.files;input.dispatchEvent(new Event('change',{bubbles:true}));
    })()`);
  };
  await dispatch(productScope,[['valid.xlsx',bytes],['misplaced.xlsx',qbytes]]);
  await waitFor(select(productScope,'[data-g5-search-message]')+".textContent.includes('Поисковые запросы')");
  assert.equal(await evaluate('state.gate5.yandexDirect.imports.length'),0);
  await dispatch(productScope,[['base.xlsx',bytes]]);
  await waitFor(select(productScope,'form[data-g5-search-confirm]'));
  await evaluate(select(productScope,'[data-g5-search-confirm]')+'.requestSubmit()');
  await waitFor(select(productScope,'[data-g5-search-message]')+".textContent.includes('сохранены')");
  assert.equal(await evaluate('state.gate5.yandexDirect.imports.length'),1);
  assert.match(await evaluate(select(productScope)+'.innerText'),/15 ₽/);
  assert.doesNotMatch(await evaluate(select(productScope)+'.innerText'),/60 ₽/);
  assert.doesNotMatch(await evaluate(select(queryScope)+'.innerText'),/15 ₽/);
  await dispatch(queryScope,[['queries.xlsx',qbytes]]);
  await waitFor(select(queryScope,'form[data-g5-search-confirm]'));
  await evaluate(select(queryScope,'[data-g5-search-confirm]')+'.requestSubmit()');
  await waitFor(select(queryScope,'[data-g5-search-message]')+".textContent.includes('сохранены')");
  // Mock external generation only. Real app UI, store and CAS run below.
  await evaluate(`(()=>{
    window.mockCalls=0;window.mockBad=false;
    guruAiRequest=async req=>{
      mockCalls++;const src=req.project.sources.find(s=>s.direct.analysisScope==='888702');
      const row=src?.direct.rows[0];
      if(!row||row.ad!=='9765432109876543001'||req.project.sources.some(s=>s.direct.rows.some(r=>r.ad==='9765432109876543002')))
        throw Error('Incorrect source boundaries');
      const action={observation_id:src.id,campaign_id:'888701',object_kind:'group',object_id:'888702',source_row:String(row.sourceRow),
        operation:'revise_creative',value:'draft-search-ad',priority:'medium',proof:'hypothesis',metric:'clicks',observed:'10',
        evidence_quote:'"clicks":10',what:'Проверить два черновика',where:'Яндекс Директ',check:'Сопоставить клики при прежней посадочной',
        why:'Заголовок слишком общий',reasoning:'Назвать рекламируемый товар',review_after:'Следующий сопоставимый период',
        expected:'Более конкретное объявление',success_direction:'observe',ad_copy:${JSON.stringify(adCopies)}};
      if(!row.context.material||req.project.searchReportProfile!==2)throw Error('Missing product ad evidence');
      action.object_kind='ad';action.object_id=row.ad;
      if(mockBad)action.object_id='999999';
      return {evaluation_profile:1,direct_profile:1,search_report_profile:2,actions:[action],findings:[],questions:[]};
    };
  })()`);
  await click(productScope,'[data-g5-search-action="analyze"]');
  await waitFor(select(productScope,'[data-g5-search-check]'));
  assert.equal(await evaluate(select(productScope)+'?.querySelectorAll("[data-search-variant]").length'),4);
  await click(productScope,'[data-search-field="headline"][data-search-variant="0"]');
  await waitFor(select(productScope,'[data-g5-search-message]')+'.textContent.includes("скопировано")');
  assert.equal(await evaluate('navigator.clipboard.readText()'),adCopies[0].headline);
  await click(productScope,'[data-g5-search-check]');
  await waitFor(select(productScope,'[data-g5-search-message]')+'.textContent.includes("Отметка сохранена")');
  assert.equal(await evaluate(select(productScope,'[data-g5-search-check]')+'.checked'),true);
  await evaluate(`(()=>{const s=${select(productScope,'[data-g5-search-group]')};s.value='888702';s.dispatchEvent(new Event('change',{bubbles:true}));})()`);
  assert.equal(await evaluate('mockCalls'),1);
  await click(productScope,'[data-g5-search-action="analyze"]');
  await waitFor(select(productScope,'[data-g5-search-message]')+'.textContent.includes("сохранённый анализ")');
  assert.equal(await evaluate('mockCalls'),1);
  await evaluate(`(()=>{state.project.companyGoalsV360=[{id:'new-context',goalTargetValue:'42'}];mockBad=true;})()`);
  await click(productScope,'[data-g5-search-action="analyze"]');
  await waitFor(select(productScope,'[data-g5-search-message]')+'.textContent.includes("подтверждённым источником")');
  assert.equal(await evaluate(select(productScope,'[data-g5-search-check]')+'.checked'),true);
  await dispatch(productScope,[['renamed.xlsx',bytes]]);
  await waitFor(select(productScope,'form[data-g5-search-confirm]'));
  await evaluate(select(productScope,'[data-g5-search-confirm]')+'.requestSubmit()');
  await waitFor(select(productScope,'[data-g5-search-message]')+'.textContent.includes("Дубликат")');
  assert.equal(await evaluate('state.gate5.yandexDirect.imports.length'),2);
  // A failed transactional write must not publish the proposed report or erase the previous one.
  await dispatch(productScope,[['revision.xlsx',workbook(matrix({foreign:true,spend:'17'}))]]);
  await waitFor(select(productScope,'form[data-g5-search-confirm]'));
  await evaluate('window.saveOnce=guruPersistStateFast;guruPersistStateFast=opts=>opts?._calendarWrite?false:saveOnce(opts)');
  await evaluate(select(productScope,'[data-g5-search-confirm]')+'.requestSubmit()');
  await waitFor(select(productScope,'[data-g5-search-message]')+'.textContent.includes("не подтвердило")');
  assert.equal(await evaluate('state.gate5.yandexDirect.imports.length'),2);
  await evaluate('guruPersistStateFast=saveOnce');
  await evaluate(select(productScope,'[data-g5-search-confirm]')+'.requestSubmit()');
  await waitFor(select(productScope,'[data-g5-search-message]')+'.textContent.includes("сохранены")');
  assert.equal(await evaluate('state.gate5.yandexDirect.imports.length'),3);
  const company='[data-gate-scope="company"]';
  await click(company,'[data-g5-eval-select="yandex_search"]');
  await waitFor(select(companyScope));
  assert.equal(await reveal(companyScope),true);
  assert.match(await evaluate(select(companyScope)+'.innerText'),/62 ₽/);
  await click(companyScope,'[data-g5-search-disclosure="history"] > summary');
  await waitFor(select(companyScope,'[data-g5-search-action="download"]'));
  const original=await evaluate(`(async()=>{
    const click=HTMLAnchorElement.prototype.click;let b64;
    HTMLAnchorElement.prototype.click=function(){b64=fetch(this.href).then(r=>r.arrayBuffer()).then(b=>btoa(String.fromCharCode(...new Uint8Array(b))));};
    try{${select(companyScope,'[data-g5-search-action="download"]')}.click();return await b64;}
    finally{HTMLAnchorElement.prototype.click=click;}
  })()`);
  assert.equal(original,workbook(matrix({foreign:true,spend:'17'})).toString('base64'));
  await click('[data-gate-scope="product"]','[data-g5-eval-select="yandex_search"]');
  await waitFor(select(productScope));
  assert.equal(await evaluate('guruQueueWorkspaceSave({durable:true,quiet:true})'),true);
  assert.equal(await evaluate('window.g5TreeGptRequests'),0);
  const priorDocument=await evaluate('window.smokeDocumentToken');
  await page.call('Page.reload',{ignoreCache:true});
  await waitFor(`window.smokeDocumentToken!==${JSON.stringify(priorDocument)} &&
    document.readyState==="complete" && typeof setAccessState==="function" && typeof g5SearchWorkspace==="function"`);
  await evaluate(`(async()=>{setAccessState(true);bootstrapAppOnce();await openProject('test-a');guruNavigateToGate('gate-5');return true;})()`);
  await waitFor(select(productScope));
  await click(productScope,'[data-g5-search-disclosure="history"] > summary');
  await waitFor(select(productScope,'[data-g5-search-action="open"]'));
  await evaluate(`[...${select(productScope)}.querySelectorAll('[data-g5-search-action="open"]')].find(b=>b.closest('li').textContent.includes('base.xlsx')).click()`);
  await click(productScope,'[data-g5-search-disclosure="analysis"] > summary');
  await waitFor(select(productScope,'[data-g5-search-check]'));
  assert.equal(await evaluate(select(productScope,'[data-g5-search-check]')+'.checked'),true);
  assert.equal(await evaluate(select(productScope)+'?.querySelectorAll("[data-search-variant]").length'),4);
  assert.deepEqual(await evaluate('({cal:state.gate6Calendar.entries[0].id,manual:state.gate5.manual,errors:smokeErrors})'),{cal:'saved-cal',manual:'keep',errors:[]});
  const rsya=await evaluate(`(()=>{
    const payload=g5EvalParse('networks-synthetic.xlsx',{Report:[
      ['Отчет: Мастер отчетов'],['Клиент: Тест (test-direct)'],['Период: 01.10.2026 — 14.10.2026'],
      ['№ Кампании','Кампания','№ Группы','Product ID','Показы','Клики','Расход, руб.','Конверсии'],
      ['888709','Синтетическая РСЯ','888703','synthetic-a','100','5','42','1'],
      ['Итого','','','','100','5','42','1'],
    ]});
    payload.directReportV1.kind='rsya';
    Object.assign(payload.evaluationV1,{tool:'yandex_rsya',confirmed:true,timeZone:'Europe/Moscow',coverage:'Сети'});
    state.gate5.campaignRegistry.push({id:'test-rsya',cabinetId:'888709',name:'Синтетическая РСЯ',platform:'Яндекс',
      product_id:'synthetic-a',type:'РСЯ',evaluation:{tool:'yandex_rsya',accountId:'test-direct'},
      sourceKey:g5EvalStable(['yandex_direct','test-direct','888709'])});
    window.g5SmokeRsyaPayload=payload;
    return g5DirectCommitBatch([payload],'update',state)[0].importId;
  })()`);
  assert(rsya);
  for(const area of ['product','company']){
    await click(leaf(area,'yandex_rsya'),'> summary');
    await waitFor(select(leaf(area,'yandex_rsya'),'[data-g5-eval-function="facts"]'));
    const facts=await evaluate(select(leaf(area,'yandex_rsya'),'[data-g5-eval-function="facts"]')+'.textContent');
    assert.match(facts,/networks-synthetic\.xlsx/);
    assert.doesNotMatch(facts,/revision\.xlsx|queries\.xlsx/);
    assert.equal(facts.split('networks-synthetic.xlsx').length,2,'canonical RSYA source rendered once');
    assert.equal(await evaluate(select(leaf(area,'yandex_rsya'),'[data-g5-eval-import-status]')+'.dataset.loaded'),'true');
  }
  const duplicate=await evaluate(`(()=>{
    const payload={...structuredClone(window.g5SmokeRsyaPayload),fileName:'networks-renamed.xlsx'};
    Object.assign(payload.evaluationV1,{scope:'product',productId:'synthetic-a',directCompanyAnalysis:false,source:payload.fileName});
    return g5EvalImport(payload,'update',state).importId;
  })()`);
  assert(duplicate&&duplicate!==rsya);
  for(const area of ['product','company']){
    await click(leaf(area,'yandex_rsya'),'> summary');
    await waitFor(select(leaf(area,'yandex_rsya'),'[data-g5-eval-function="facts"]'));
    const facts=select(leaf(area,'yandex_rsya'),'[data-g5-eval-function="facts"]');
    assert.equal(await evaluate(facts+'.querySelectorAll("[data-g5-eval-observation]").length'),1);
    assert.doesNotMatch(await evaluate(facts+'.textContent'),/Факты продукта из отчётов компании/);
  }
  assert.equal(await evaluate(`state.gate5.yandexDirect.imports.filter(doc=>['${rsya}','${duplicate}'].includes(doc.id)).length`),2);
  // Existing Navigator steps keep their IDs and progress. They still reveal
  // the old target on demand, without recreating a directory entry.
  const metrics=()=>evaluate(`(()=>{
    const ui=state.ui.nowGuideV1||={},before=ui.scope;
    const steps=['product','company'].map(scope=>{
      ui.scope=scope;state.ui.nowGuideV1=ui;
      const path=nowGuideScopeModel().path.filter(item=>item.gateId==='gate-5');
      return {scope,list:path.map(item=>[item.key,item.status]),completion:nowGuideCompletion(path)};
    });
    if(before===undefined)delete ui.scope;else ui.scope=before;
    return {steps,progress:getGate5Progress(),data:JSON.stringify({
      reports:state.gate5.reports,snapshots:state.gate5.periodSnapshots,
      docs:state.gate5.yandexDirect.imports,links:state.gate5.links,iterations:state.gate5.iterations
    })};
  })()`);
  const checkpoint=await metrics();
  for(const item of checkpoint.steps){
    assert(item.list.length>0);
    assert.equal(new Set(item.list.map(([key])=>key)).size,item.list.length,'no repeated Navigator step');
  }
  await evaluate(`(()=>{nowGuideSetScope('product');const item=nowGuideScopeModel().path.find(row=>row.gateId==='gate-5'&&row.id==='input');
    nowGuideOpen(item);return true;})()`);
  await waitFor(select(family('product'),'[data-g5-direct-workspace] [data-gate5-open="input"]'));
  assert.equal(await evaluate(`document.querySelectorAll('[data-g5-direct-workspace]').length`),1);
  // The old historical cycle route uses the same workspace without a
  // second Direct summary heading. Existing company imports stay universal.
  await evaluate("g5DirectOpenScope('test-campaign');true");
  await waitFor(select(family('company'),'[data-g5-direct-workspace]'));
  assert.equal(await evaluate(`(()=>{
    const root=${select(family('company'),'[data-g5-direct-workspace]')};
    const field=document.createElement('input');field.type='file';field.dataset.g5YandexFile='';
    root.append(field);try{return g5EvalImportEntryForInput(field)===null;}finally{field.remove();}
  })()`),true);
  // Product fact navigation from the journal resolves the exact source ID.
  await evaluate("guruNavigateToGate('gate-7');true");
  await waitFor("activeGateId==='gate-7'");
  const sourceId=await evaluate(`(()=>{
    const row=state.gate5.periodSnapshots.find(row=>row.importId==='${rsya}');
    const ref={kind:'fact',id:row.id,productId:'synthetic-a'};
    if(g7ReportResolveSource(ref)?.target.tool!=='yandex_direct')throw Error('Missing product fact route');
    g7ReportNavigateSource(ref,document.createElement('button'));
    return row.id;
  })()`);
  const routedSource=select(rootScope('product'),':is([data-g5-eval-observation="'+sourceId+'"],[data-g7-source-record="'+sourceId+'"])');
  await waitFor(routedSource);
  assert.match(await evaluate(routedSource+'.textContent'),/42/);
  await evaluate("g5DirectOpenScope('test-campaign','synthetic-a');true");
  await waitFor(select(family('product'),'[data-g5-direct-workspace][data-product-id="synthetic-a"]'));
  await click(leaf('product','yandex_search'),'> summary');
  await waitFor(select(productScope));
  assert.deepEqual(await layout('product'),expectedLayout);
  assert.deepEqual(await layout('company'),expectedLayout);
  const after=await metrics();
  assert.deepEqual(after,checkpoint,'presentation navigation does not duplicate facts, history, status or progress');
  assert.equal(await evaluate(`(async()=>{await openProject('test-b');return state.gate5.yandexDirect.imports.length;})()`),0);
  assert.equal(await evaluate('window.g5TreeGptRequests'),0);
  console.log('PASS identical Yandex tree on both levels, canonical RSYA once, legacy target, unchanged Navigator/progress/data, no AI requests');
  const build=await evaluate('GURU_BUILD_INFO.version');
  console.log('PASS browser: product and company, mocked AI, durable checks, IDB reload, revisions, safe download and project isolation');
  if(new URL(appUrl).port==='3000')console.log('PASS working browser '+build);
  else console.log('PASS stage browser '+build);
}finally{
  page?.close();
  if(browserContextId)await browser.call('Target.disposeBrowserContext',{browserContextId}).catch(()=>{});
  browser?.close();
}
}

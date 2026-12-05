import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import {createRequire} from 'node:module';
const root=new URL('../',import.meta.url),source=fs.readFileSync(new URL('gate5-optimization.js',root),'utf8'),app=fs.readFileSync(new URL('app.js',root),'utf8'),server=fs.readFileSync(new URL('gpt-fill-server.cjs',root),'utf8');
function declaration(name){const start=app.indexOf('function '+name+'('),end=app.indexOf('\nfunction ',start+1);assert(start>=0&&end>start,name);return app.slice(start,end);}
const goat='catalog-item-1786792591872-51f503',other='synthetic-other';
const state={project:{id:'synthetic-evaluation',catalogItemsV189:[{id:goat,name:'Символ 2027 года «Коза»'},{id:other,name:'Другой продукт'}]},gate5:{manual:'preserved',reports:{perf:[],query:[],placement:[]},campaignRegistry:[],periodSnapshots:[],links:[],iterations:[{id:'old-history',manual:'keep'}],yandexDirect:{imports:[]}},gate4Production:{campaigns:{}},gate8Forecast:{byProduct:{}}};let seq=0;
const box={state,Date,Intl,Map,Set,JSON,structuredClone,console,makeId:prefix=>prefix+'-'+(++seq),g5Div:(a,b)=>b?a/b:0,gate5BlankState:()=>({reports:{perf:[],query:[],placement:[]},yandexDirect:{imports:[]}}),gate5CampaignProductIdV230:c=>String(c.product_id||c.productId||''),GATE5_SNAPSHOT_REPORT_PRIORITY:{perf:4,search_placement:3,placement:2,query:1}};
vm.createContext(box);vm.runInContext(declaration('g5ParseCSV')+declaration('g5DetectDelimiter')+declaration('g5SnapshotCampaignKey')+declaration('g5CanonicalPeriodSnapshots'),box);
vm.runInContext(source.slice(0,source.indexOf('// Native integration follows.')),box);
const clone=value=>JSON.parse(JSON.stringify(value));
const headers=['Date','Campaign ID','Campaign Name','Product ID','Account ID','Tool','Currency','Time zone','Period start','Period end','Impressions','Clicks','Spend','Conversions'];
const table=[headers,['2026-10-01','123456','Имя не является связью',goat,'account-a','yandex_search','RUB','Europe/Moscow','2026-10-01','2026-10-31','1000','100','500','2']];
const payload=(rows=table)=>{const p=box.g5EvalParse('synthetic.csv',{CSV:rows});p.evaluationV1.confirmed=true;return p;};
let p=payload();assert.equal(box.g5EvalIssues(p).length,0);assert.equal(p.evaluationV1.productId,goat);const csv=table.map(r=>r.join(';')).join('\n');assert.equal(box.g5ParseCSV(csv).length,2);
const before=JSON.stringify(state);const first=box.g5EvalImport(p);assert.equal(state.gate5.manual,'preserved');assert.equal(state.gate5.iterations[0].id,'old-history');assert.equal(state.gate5.periodSnapshots.length,1);assert.equal(state.gate5.periodSnapshots[0].spend,500);assert.equal(box.g5EvalObservations(state,goat).length,1);assert.equal(box.g5EvalObservations(state,other).length,0);
const stable=JSON.stringify(state);assert.equal(box.g5EvalImport({...p,fileName:'renamed.csv'}).skipped,true);assert.equal(JSON.stringify(state),stable);
const update=structuredClone(p);update.records[0].spend=600;assert.equal(box.g5EvalImport(update).skipped,true);box.g5EvalImport(update,'update');assert.equal(state.gate5.periodSnapshots.length,1);assert.equal(state.gate5.periodSnapshots[0].spend,600);assert.equal(state.gate5.yandexDirect.imports[0].previousData.snapshots[0].spend,500);
const missing=structuredClone(table);missing[1][10]='0';missing[1][11]='';const parsed=payload(missing);assert.equal(parsed.records[0].impressions,0);assert.equal(parsed.records[0].clicks,null);
const bad=structuredClone(table);bad[1][12]='oops';const badPayload=payload(bad);assert(box.g5EvalIssues(badPayload).some(s=>s.includes('Строка')));const prior=JSON.stringify(state);assert.throws(()=>box.g5EvalImport(badPayload));assert.equal(JSON.stringify(state),prior);
const ambiguous=payload();ambiguous.evaluationV1.productId=other;assert(box.g5EvalIssues(ambiguous).length>0);
const unassignedTable=structuredClone(table);unassignedTable[1][1]='999999';unassignedTable[1][3]='';const unassigned=payload(unassignedTable);assert.equal(unassigned.evaluationV1.scope,'company');box.g5EvalImport(unassigned);assert.equal(box.g5EvalObservations(state,goat).length,1);assert.equal(box.g5EvalObservations(state).length,2);
const otherTable=structuredClone(table);otherTable[1][1]='222222';otherTable[1][3]=other;otherTable[1][5]='google_search';otherTable[1][6]='USD';box.g5EvalImport(payload(otherTable));assert.equal(box.g5EvalObservations(state,other)[0].currency,'USD');
const query=payload();query.type='query';query.records[0].query='неэффективная фраза';box.g5EvalImport(query);assert.equal(box.g5EvalObservations(state,goat).length,1,'detail report must not double count campaign');
const organic=structuredClone(table);organic[1][1]='page-a';organic[1][5]='google_organic';organic[1][12]='';box.g5EvalImport(payload(organic));assert.equal(box.g5EvalObservations(state,goat).length,2);assert.equal(box.g5EvalObservations(state,goat).find(o=>o.tool==='google_organic').metrics.spend,null);
const campaign=state.gate5.campaignRegistry.find(c=>c.cabinetId==='123456');const business=box.g5EvalParse('crm.csv',{CSV:[['Campaign ID','Product ID','Account ID','Tool','Currency','Time zone','Period start','Period end','Paid orders','Revenue','Margin'],['123456',goat,'account-a','yandex_search','RUB','Europe/Moscow','2026-10-01','2026-10-31','0','0','0']]});business.evaluationV1.confirmed=true;box.g5EvalImport(business);let observation=box.g5EvalObservations(state,goat).find(o=>o.campaign.id===campaign.id);let finance=box.g5EvalFinance(observation,state);assert.equal(finance.revenue,0);assert.equal(finance.gross,0);assert.equal(finance.profit,-600);assert.equal(finance.romi,-1);assert.equal(finance.cac,null);state.gate5.links.find(l=>l.campaignId===campaign.id).margin=null;assert.equal(box.g5EvalFinance(observation,state).romi,null);
observation.campaign.implementationKey='plan-id';state.gate4Production.campaigns['plan-id']={product:goat,periodStart:'2026-10-01',periodEnd:'2026-10-31',currency:'RUB',timeZone:'Europe/Moscow',conversionDefinition:'Conversions',spend:500};assert.equal(box.g5EvalPlan(observation,state).comparable,true);assert.equal(box.g5EvalDeviation(500,600).absolute,100);assert.equal(box.g5EvalDeviation(0,0).relative,null);
const forecast={id:'historical-plan',product_id:goat,campaignId:campaign.id,forecastPeriod:{start:'2026-10-01',end:'2026-10-31'},createdAt:'2026-09-30T10:00:00Z',currency:'RUB',timeZone:'Europe/Moscow',metricDefinition:'Conversions',metric:'leads',forecastValue:3};state.gate8Forecast.byProduct[goat]={history:[forecast]};assert.equal(box.g5EvalForecast(observation,state).id,'historical-plan');forecast.createdAt='2026-11-01T00:00:00Z';assert.equal(box.g5EvalForecast(observation,state),null);forecast.createdAt='2026-09-30T10:00:00Z';const forecastBefore=JSON.stringify(state.gate8Forecast);box.g5EvalContext(state,goat);assert.equal(JSON.stringify(state.gate8Forecast),forecastBefore);
// Use the actual native source keys, keeping product buckets and shared company facts separate.
const contextWorkspace=structuredClone(state);contextWorkspace.project.catalogItemsV189[0].categoryId='selected-category';contextWorkspace.project.gate0ScopedValuesV194=[{scope:'company',value:'shared'},{scope:'category',category_id:'selected-category',value:'selected-category-value'},{scope:'category',category_id:'other-category',value:'private-other-category'},{scope:'product',product_id:other,value:'private-other-product'}];contextWorkspace.project.goals=[{product_id:other,value:'private-other-goal'}];contextWorkspace.project.companyGoalsV360=[{id:'company-goal',goalTargetValue:'42'}];contextWorkspace.painV130={productMaps:[{product:goat,keywords:'goat-keywords'},{product:other,keywords:'private-other-keywords'}]};contextWorkspace.unitV130={items:[{product_id:goat,steps:{revenue:{avgCheck:100}}},{product_id:other,steps:{revenue:{avgCheck:999}}}]};contextWorkspace.gate5.goals=[{id:'goat-goal',product_id:goat},{id:'other-goal',product_id:other},{id:'conflicting-goal',product_id:other,campaignId:campaign.id,description:'private-other-conflicting-goal'}];contextWorkspace.painV130.productMaps.push({product:goat,product_id:other,keywords:'private-other-conflicting-map'},{product:'Направление',product_id:'selected-category',sharedNote:'category-shared',items:{[goat]:{product_id:goat,keywords:'native-nested-goat'},[other]:{product_id:other,keywords:'private-other-item'}},legacyPageItems:{oldPage:{keywords:'private-other-legacy-page'}},legacyPageItemsV237:{otherNativePage:{keywords:'private-other-native-archive'}}});for(const key of ['gate3Gate4StructureV290','gate4FiveAV523','gate4ProductSmmV523'])contextWorkspace[key]={byProduct:{[goat]:{note:'goat-native-source'},[other]:{note:'private-other-source'}}};const contextBefore=JSON.stringify(contextWorkspace),actualContext=box.g5EvalContext(contextWorkspace,goat);assert.equal(actualContext.companyGoals[0].goalTargetValue,'42');assert.equal(actualContext.gate1[0].keywords,'goat-keywords');assert.equal(actualContext.gate1.find(r=>r.items)?.items[goat].keywords,'native-nested-goat');assert.equal(actualContext.gate1.find(r=>r.items)?.sharedNote,'category-shared');assert.equal(actualContext.unitEconomics[0].steps.revenue.avgCheck,100);assert.equal(actualContext.fiveA.note,'goat-native-source');assert.equal(actualContext.implementation.smm.note,'goat-native-source');assert.equal(actualContext.goals.length,1);assert(!JSON.stringify(actualContext).includes('private-other'));assert.equal(JSON.stringify(contextWorkspace),contextBefore);
// Exercise the existing installed XLSX dependency, without installing or reading real files.
const require=createRequire(import.meta.url),XLSX=require('/Users/vl/Developer/guru-platform/node_modules/xlsx');const wb=XLSX.utils.book_new();XLSX.utils.book_append_sheet(wb,XLSX.utils.aoa_to_sheet(table),'Report');const bytes=XLSX.write(wb,{type:'buffer',bookType:'xlsx'});const reread=XLSX.read(bytes,{type:'buffer'});const matrix=XLSX.utils.sheet_to_json(reread.Sheets.Report,{header:1,defval:'',raw:false});assert.equal(box.g5EvalParse('synthetic.xlsx',{Report:matrix}).records[0].spend,500);
const xlsBytes=XLSX.write(wb,{type:'buffer',bookType:'biff8'}),xlsBook=XLSX.read(xlsBytes,{type:'buffer'});assert.equal(box.g5EvalParse('synthetic.xls',{Report:XLSX.utils.sheet_to_json(xlsBook.Sheets.Report,{header:1,defval:'',raw:false})}).records[0].spend,500);
// Real backend handler and schema, runCodex mocked. No paid call.
const aiStart=server.indexOf('const EVALUATION_AI_SCHEMA'),aiEnd=server.indexOf('async function handleImprove',aiStart);let response,calls=0,answer={summary:'Проверка',findings:[{text:'Гипотеза: нужен анализ',source_ids:['fact']}],questions:[],actions:[{observation_id:'fact',what:'Проверить кампанию123456',why:'Гипотеза',where:'Статистика',check:'Сверить тот же период',evidence_quote:'600'}]};
const backend={running:false,Date,Map,JSON,progressStart(){},progressFinish(){},runCodex:async()=>{calls++;return{answer}}};vm.createContext(backend);vm.runInContext(server.slice(aiStart,aiEnd),backend);const send=(_r,status,payload)=>{response={status,payload}};await backend.handleEvaluationImprove({project:{projectId:'test',sources:[{id:'fact',text:'Расход600'}]}},{},send);assert.equal(response.status,200);assert.equal(response.payload.actions.length,1);answer={summary:'',findings:[],questions:[],actions:[]};await backend.handleEvaluationImprove({project:{projectId:'test',sources:[{id:'fact',text:'600'}]}},{},send);assert.equal(response.status,502);await backend.handleEvaluationImprove({project:{projectId:'test',sources:[]}},{},send);assert.equal(response.status,422);assert.equal(calls,2);
// Additional safety properties cover conflicts and arithmetic across sources.
assert.equal(box.g5EvalDate('2026-13-01'),'');assert.equal(box.g5EvalDate('2026-02-30'),'');
const multi=structuredClone(table);multi.push([...table[1]]);multi[2][1]='333333';multi[2][6]='USD';assert(box.g5EvalIssues(payload(multi)).some(x=>x.includes('несколько значений currency')));
const overlap=payload();overlap.records.push({...overlap.records[0],campaignId:'333333'});assert(box.g5EvalIssues(overlap).some(x=>x.includes('частично пересекается')));
const exportedOther=payload();exportedOther.evaluationV1.companyId='wrong-company';assert(box.g5EvalIssues(exportedOther).some(x=>x.includes('ID компании')));
const legacyWorkspace=structuredClone(state);legacyWorkspace.gate5.campaignRegistry=[{id:'legacy-id',cabinetId:'123456',product_id:goat,manual:'keep'}];legacyWorkspace.gate5.periodSnapshots=[];legacyWorkspace.gate5.yandexDirect.imports=[];assert(box.g5EvalIssues(payload(),legacyWorkspace).some(x=>x.includes('внутренним ID')));const mapped=payload();mapped.evaluationV1.campaignMappings={'123456':'legacy-id'};box.g5EvalImport(mapped,'skip',legacyWorkspace);assert.equal(legacyWorkspace.gate5.campaignRegistry.length,1);assert.equal(legacyWorkspace.gate5.campaignRegistry[0].manual,'keep');assert.equal(legacyWorkspace.gate5.periodSnapshots[0].campaignId,'legacy-id');
const definitionWorkspace=structuredClone(state);const purchases=payload();purchases.evaluationV1.conversionDefinition='Purchases';box.g5EvalImport(purchases,'skip',definitionWorkspace);assert.equal(box.g5EvalObservations(definitionWorkspace,goat).filter(o=>o.campaign.cabinetId==='123456').length,2,'distinct definitions remain visible');
const reachTable=structuredClone(table);reachTable[0].push('Reach','Ad ID');reachTable[1].push('100','ad-1');reachTable.push([...reachTable[1]]);reachTable[2][15]='ad-2';const reachWorkspace=structuredClone(state);reachWorkspace.gate5.campaignRegistry=[];reachWorkspace.gate5.periodSnapshots=[];reachWorkspace.gate5.yandexDirect.imports=[];box.g5EvalImport(payload(reachTable),'skip',reachWorkspace);assert.equal(reachWorkspace.gate5.periodSnapshots[0].reach,null,'overlapping ad reach is not additive');
const aliasTable=structuredClone(table);aliasTable[0][12]='Расход, руб.';aliasTable.push([...aliasTable[1]]);aliasTable[2][12]='200';const aliasPayload=payload(aliasTable),aliasBefore=JSON.stringify(state);assert.throws(()=>box.g5EvalImport(aliasPayload,'update'),/различных строк/);assert.equal(JSON.stringify(state),aliasBefore,'conflicting alias metric never becomes a dimension');
for(const name of ['g5Num','g5ParseDate','g5NormHeader','g5FindCol','g5Cell','g5ParseYandexSearchPlacement'])vm.runInContext(declaration(name),box);
box.g5YandexSheet=()=>null;box.g5EvalPreviousDetect=(name,sheets)=>box.g5ParseYandexSearchPlacement(name,Object.values(sheets)[0]);const dispatchStart=source.indexOf('g5DetectYandexImport=function'),dispatchEnd=source.indexOf('const g5EvalPreviousDuplicates',dispatchStart);vm.runInContext(source.slice(dispatchStart,dispatchEnd),box);
const placementRows=[['Отчёт'],['Отчет: Отчёт по размещению в Поиске'],['01.10.2026 — 31.10.2026'],[],['Тип условия показа','Ключевая фраза','Название кампании','№ Кампании','Расход, ₽','Показы','Клики','Конверсии','Взвешенный CTR, %','Ср. позиция показа'],['Ключевая фраза','найти','Кампания','777777','500','1000','100','2','10','1.5']];
const specialized=box.g5DetectYandexImport('native-search-placement.xlsx',{Report:placementRows});assert.equal(specialized.type,'search_placement');assert.equal(specialized.records[0].weightedCtr,10);assert.equal(specialized.records[0].position,1.5);assert.equal(specialized.records[0].cr,null);assert.equal(specialized.records[0].spend,500);Object.assign(specialized.evaluationV1,{accountId:'placement-account',currency:'RUB',timeZone:'Europe/Moscow',confirmed:true});const specializedWorkspace=structuredClone(state);specializedWorkspace.gate5.campaignRegistry=[];specializedWorkspace.gate5.periodSnapshots=[];specializedWorkspace.gate5.yandexDirect.imports=[];specializedWorkspace.gate5.reports.placement=[];box.g5EvalImport(specialized,'skip',specializedWorkspace);assert.equal(specializedWorkspace.gate5.reports.placement.length,1);assert.equal(specializedWorkspace.gate5.reports.placement[0].conditionType,'Ключевая фраза');assert.equal(specializedWorkspace.gate5.periodSnapshots[0].reportType,'search_placement');
const bridgeStart=source.indexOf('function g5EvalForecastProjection('),bridgeEnd=source.indexOf('const g5EvalPreviousG8Product',bridgeStart);vm.runInContext(source.slice(bridgeStart,bridgeEnd),box);assert.equal(box.g5EvalForecastProjection(state.gate5).periodSnapshots.filter(s=>s.evaluation).length,0,'generic conversions and USD never enter the untyped lead/RUB model');
const totals=box.g5EvalTotals(state);assert(totals.some(g=>g.currency==='USD'));assert.equal(totals.find(g=>g.currency==='USD').metrics.spend,500);assert.equal(totals.find(g=>g.currency==='RUB'&&g.tool==='yandex_search').metrics.spend,1100);

vm.runInContext(source.slice(source.indexOf('function g5EvalRecords('),source.indexOf('const g5EvalPreviousImportHtml')),box);
const epk=structuredClone(state);epk.gate5={...epk.gate5,campaignRegistry:[],periodSnapshots:[],links:[],reports:{perf:[],query:[],placement:[]},yandexDirect:{imports:[]}};
const slicePayload=(tool,spend)=>{const rows=structuredClone(table);rows[0].push('Campaign type');rows[1].push('ЕПК');rows[1][1]='epk-1';rows[1][5]=tool;rows[1][12]=String(spend);const p=payload(rows);return p;};
box.g5EvalImport(slicePayload('yandex_search',500),'skip',epk);box.g5EvalImport(slicePayload('yandex_rsya',200),'skip',epk);
assert.equal(epk.gate5.campaignRegistry.length,1,'EPK placements share one internal campaign ID');
assert.equal(box.g5EvalObservations(epk,goat).reduce((n,o)=>n+o.metrics.spend,0),700);
const detail=slicePayload('yandex_search',500);detail.type='query';Object.assign(detail.records[0],{query:'needle-query',groupId:'group-epk',adId:'ad-epk'});box.g5EvalImport(detail,'skip',epk);
epk.gate5.setup={groups:{'group-epk':{id:'group-epk',campaignId:'epk-1'}},ads:{'ad-epk':{id:'ad-epk',groupId:'group-epk'}}};
assert.equal(box.g5EvalObservations(epk,goat).reduce((n,o)=>n+o.metrics.spend,0),700,'query detail never adds another campaign total');
const toolContext=box.g5EvalToolContext(epk,goat,'yandex_search');assert.equal(toolContext.observations.length,1);assert(toolContext.observations[0].sourceRows.some(r=>r.query==='needle-query'));assert.equal(toolContext.structure.ads[0].id,'ad-epk');assert(!JSON.stringify(toolContext).includes('yandex_rsya'));
box.g5EvalImport(slicePayload('yandex_direct',900),'skip',epk);assert.equal(box.g5EvalObservations(epk,goat).reduce((n,o)=>n+o.metrics.spend,0),900,'campaign total replaces placement sum in aggregate');assert.equal(box.g5EvalObservations(epk,goat,'yandex_search')[0].metrics.spend,500);assert.equal(box.g5EvalObservations(epk,goat,'yandex_rsya')[0].metrics.spend,200);
const c=epk.gate5.campaignRegistry[0],o=box.g5EvalObservations(epk,goat,'yandex_search')[0];epk.gate5.links.push({campaignId:c.id,periodStart:o.periodStart,periodEnd:o.periodEnd,actualRevenue:1000,orders:1,margin:50,evaluation:{...o.snapshot.evaluation,tool:'yandex_direct',salesDefinition:'paid_sales'}});assert.equal(box.g5EvalFinance(o,epk).revenue,null,'campaign-wide revenue never repeats in each placement');
const mismatch=slicePayload('google_search',500);mismatch.entryContext={tool:'yandex_search',scope:'product',productId:goat};assert(box.g5EvalIssues(mismatch,epk).some(x=>x.includes('не соответствует выбранному инструменту')));mismatch.evaluationV1.tool='yandex_search';assert(box.g5EvalIssues(mismatch,epk).some(x=>x.includes('не соответствует выбранному инструменту')),'changing select cannot override explicit source tool');
const ownership=slicePayload('yandex_search',500);ownership.entryContext={tool:'yandex_search',scope:'product',productId:other};assert(box.g5EvalIssues(ownership,epk).some(x=>x.includes('подтвердите принадлежность')));
const seo=box.g5EvalParse('seo.csv',{CSV:[['Tool','Account ID','Page','Product ID','Period start','Period end','Currency','Time zone','Search query','Impressions','Clicks','CTR','Position'],['yandex_organic','webmaster','https://synthetic.test/page',goat,'2026-10-01','2026-10-31','RUB','Europe/Moscow','needle-seo',100,10,10,3.5]]});seo.evaluationV1.confirmed=true;box.g5EvalImport(seo,'skip',epk);const seoContext=box.g5EvalToolContext(epk,goat,'yandex_organic');assert.equal(seoContext.observations[0].sourceRows[0].position,3.5);assert.equal(seoContext.observations[0].sourceRows[0].ctr,10);assert.equal(seoContext.observations[0].metrics.spend,null);assert.equal(seoContext.tool.traffic,'organic');
const mail=box.g5EvalParse('email.csv',{CSV:[['Tool','Account ID','Campaign ID','Sent','Delivered','Opens','Unsubscribes'],['email','mail-account','mail-1',100,90,30,2]]});assert.equal(mail.records[0].delivered,90);assert.equal(mail.records[0].opens,30);assert.equal(mail.records[0].sourceFields.Unsubscribes,2);

vm.runInContext(source.slice(source.indexOf('function g5EvalLegacyProjection('),source.indexOf('let g5EvalFilterProjection')),box);
const rsyaLegacy=box.g5EvalLegacyProjection(epk.gate5,{scope:'product',productId:goat,tool:'yandex_rsya'});assert.equal(rsyaLegacy.campaignRegistry.length,1,'native RSYA registry keeps shared EPK');assert.equal(Object.keys(rsyaLegacy.setup.groups).length,1,'native shared groups remain accessible');
const partial=structuredClone(epk);partial.gate5.periodSnapshots=partial.gate5.periodSnapshots.filter(s=>s.evaluation?.tool!=='yandex_direct');partial.gate5.links=[];partial.gate5.yandexDirect.imports=partial.gate5.yandexDirect.imports.filter(d=>d.evaluation?.tool!=='yandex_direct');const week=slicePayload('yandex_direct',100);week.records[0].date='2026-10-05';week.evaluationV1.periodStart='2026-10-05';week.evaluationV1.periodEnd='2026-10-11';box.g5EvalImport(week,'skip',partial);const partialFacts=box.g5EvalObservations(partial,goat);assert.equal(partialFacts.filter(o=>['yandex_search','yandex_rsya'].includes(o.tool)&&o.periodStart==='2026-10-01'&&o.periodEnd==='2026-10-31').length,2,'weekly total must not suppress complete monthly placements');assert.equal(partialFacts.filter(o=>o.periodStart==='2026-10-05').length,1);
const planCampaign=epk.gate5.campaignRegistry[0];planCampaign.implementationKey='original-plan';epk.gate4Production.campaigns['original-plan']={product:goat,periodStart:'2026-10-01',periodEnd:'2026-10-31',currency:'RUB',timeZone:'Europe/Moscow',conversionDefinition:'Conversions',spend:500};let searchObs=box.g5EvalObservations(epk,goat,'yandex_search')[0],rsyaObs=box.g5EvalObservations(epk,goat,'yandex_rsya')[0];assert.equal(box.g5EvalPlan(rsyaObs,epk).comparable,false,'unscoped campaign plan cannot become a placement plan');planCampaign.implementationKeysByTool={yandex_search:'original-plan',yandex_rsya:'rsya-plan'};epk.gate4Production.campaigns['rsya-plan']={...epk.gate4Production.campaigns['original-plan'],spend:200,tool:'yandex_rsya'};assert.equal(box.g5EvalPlan(searchObs,epk).source.spend,500);assert.equal(box.g5EvalPlan(rsyaObs,epk).source.spend,200);assert.equal(planCampaign.implementationKey,'original-plan');
epk.gate8Forecast.byProduct[goat]={history:[{...forecast,campaignId:planCampaign.id,createdAt:'2026-09-30T10:00:00Z'}]};assert.equal(box.g5EvalForecast(rsyaObs,epk),null,'unscoped historic forecast never becomes a placement forecast');epk.gate8Forecast.byProduct[goat].history[0].tool='yandex_search';assert(box.g5EvalForecast(searchObs,epk));assert.equal(box.g5EvalForecast(rsyaObs,epk),null);
const platformOnly=structuredClone(table);platformOnly[0][5]='Platform';platformOnly[1][5]='Google';const platformPayload=payload(platformOnly);platformPayload.evaluationV1.tool='yandex_search';assert(box.g5EvalIssues(platformPayload).some(x=>x.includes('Платформа отчёта')));const preamble=box.g5EvalParse('preamble.csv',{CSV:[['Google Ads Search report'],...table.map(r=>r.filter((_,i)=>i!==5))]});preamble.evaluationV1.tool='yandex_search';assert(box.g5EvalIssues(preamble).some(x=>x.includes('Платформа отчёта')));
vm.runInContext(source.slice(source.indexOf('function g5EvalDocKey('),source.indexOf('function g5EvalCard(')),box);assert.equal(box.g5EvalDocKey('yandex_metrika'),'metrika');assert.equal(box.g5EvalDocKey('google_analytics'),'analytics');assert.equal(box.g5EvalDocKey('google_business'),'google_business');assert.equal(box.g5EvalDocKey('review_collection'),'yandex_business');
console.log('PASS review regressions: shared EPK legacy projection, partial period preservation, tool-scoped plan/forecast references, Platform/preamble provenance, precise official documentation mapping');
console.log('PASS focused tool structure: single EPK ID, disjoint placements/campaign totals, query evidence, scoped AI/structure, organic CTR/position, email metrics, immutable source mismatch and product ownership');

// Instruction profiles and context are read-only adapters over existing sources.
box.document={addEventListener(){}};box.escapeHtml=value=>String(value??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));box.escapeAttr=box.escapeHtml;box.guruV194Product=(id,w)=>w.project.catalogItemsV189.find(p=>p.id===id)||null;
vm.runInContext(source.slice(source.indexOf('function g5EvalInstructionSections('),source.indexOf('function g5EvalCard(')),box);
assert.deepEqual(clone(box.g5EvalExportReports('yandex_direct').map(r=>r.id)),['campaigns','queries','targetings','ads','sites']);assert(!box.g5EvalExportReports('yandex_rsya').some(r=>r.id==='queries'));assert(!box.g5EvalExportReports('yandex_search').some(r=>r.id==='sites'));assert(!box.g5EvalExportGuideBody('yandex_search','company','').includes('Если нужен общий итог ЕПК'));assert(!box.g5EvalExportGuideBody('yandex_rsya','company','').includes('Если нужен общий итог ЕПК'));for(const tool of ['google_business','yandex_business'])assert(box.g5EvalExportReports(tool)[0].columns.includes('Маршруты'));
for(const tool of vm.runInContext('Object.keys(G5_EVAL_TOOLS)',box)){const reports=box.g5EvalExportReports(tool);assert(reports.length>0,tool);const html=box.g5EvalExportGuideBody(tool,'company','');for(const label of ['Что сделать (инструкция)','Где нажать / Как проверить (инструкция)','Сверка (инструкция)'])assert.equal(html.split(label).length-1,reports.length,tool+' '+label);assert(html.includes('Готово:'),tool);for(const r of reports){assert(r.columns.length>0);if(r.unverified)assert(r.limit);}}
const guideKeys=[];for(const tool of vm.runInContext('Object.keys(G5_EVAL_TOOLS)',box))for(const scope of ['company','product']){const html=box.g5EvalExportGuide(tool,scope,scope==='product'?goat:'');assert(html.includes('class="g5-eval-export-guide g2u-related"'));guideKeys.push(html.match(/data-ui-keeper-key="([^"]+)/)[1]);}assert.equal(new Set(guideKeys).size,guideKeys.length,'native disclosure keys must isolate tool and scope');
const sourceLinks=vm.runInContext('Object.values(G5_EVAL_EXPORT_SOURCES).flat()',box);for(const link of sourceLinks){const url=new URL(link);assert.equal(url.protocol,'https:');assert(/(?:yandex\.ru|google\.com|youtube\.com|vk\.ru|vk\.com|facebook\.com|telegram\.org|unisender\.com|tilda\.cc)$/.test(url.hostname),link);}
const guidesState=structuredClone(state),guideCampaign=guidesState.gate5.campaignRegistry.find(c=>c.cabinetId==='123456');guidesState.gate5.ui={filters:{campaignId:guideCampaign.id,periodRange:'2026-10-01|2026-10-31'}};const originalBoxState=box.state;box.state=guidesState;const guideBefore=JSON.stringify(guidesState);const contextGuide=box.g5EvalExportContext('yandex_search','product',goat);assert.equal(contextGuide.campaignExternalId,'123456');assert.equal(contextGuide.periodStart,'2026-10-01');assert.equal(contextGuide.productId,goat);assert(box.g5EvalExportGuideBody('yandex_search','product',goat).includes(goat));assert.equal(box.g5EvalExportContext('google_search','product',goat).campaignId,'');assert.equal(JSON.stringify(guidesState),guideBefore,'opening help must not write data');
vm.runInContext(`g5EvalEntry=${JSON.stringify(contextGuide)}`,box);const noPeriod=payload();Object.assign(noPeriod.evaluationV1,{periodStart:'',periodEnd:'',confirmed:false,scope:'company',productId:''});box.g5EvalEntryPayload(noPeriod);assert.equal(noPeriod.evaluationV1.periodStart,'2026-10-01');assert.equal(noPeriod.evaluationV1.confirmed,false);assert.equal(noPeriod.evaluationV1.productId,goat,'existing unique campaign/account/product relation is reused');assert.equal(noPeriod.contextAttribution,true);assert.equal(noPeriod.contextPeriod,true);const ownPeriod=payload();ownPeriod.evaluationV1.periodStart='2026-09-01';box.g5EvalEntryPayload(ownPeriod);assert.equal(ownPeriod.evaluationV1.periodStart,'2026-09-01','source period has priority over context');const unbound=()=>{const p=payload();p.evaluationV1.productId='';p.evaluationV1.scope='company';p.evaluationV1.confirmed=false;p.records.forEach(r=>r.productId='');return p;};
const linked=unbound();box.g5EvalEntryPayload(linked);assert.equal(linked.evaluationV1.productId,goat);assert.equal(linked.evaluationV1.confirmed,false);
const unknownAccount=unbound();unknownAccount.evaluationV1.accountId='other-account';box.g5EvalEntryPayload(unknownAccount);assert.equal(unknownAccount.evaluationV1.productId,'');
const conflictSource=unbound();conflictSource.records[0].productId=other;box.g5EvalEntryPayload(conflictSource);assert.equal(conflictSource.evaluationV1.productId,'');
guidesState.gate5.campaignRegistry.push({...guideCampaign,id:'ambiguous-context'});const ambiguousContext=unbound();box.g5EvalEntryPayload(ambiguousContext);assert.equal(ambiguousContext.evaluationV1.productId,'');guidesState.gate5.campaignRegistry.pop();
vm.runInContext(`g5EvalEntry=${JSON.stringify({...contextGuide,campaignId:'',campaignExternalId:''})}`,box);const noFilterKnown=unbound();box.g5EvalEntryPayload(noFilterKnown);assert.equal(noFilterKnown.evaluationV1.productId,goat,'confirmed source IDs work without selecting the same campaign again');const selectionOnly=unbound();selectionOnly.records[0].campaignId='unknown-campaign';box.g5EvalEntryPayload(selectionOnly);assert.equal(selectionOnly.evaluationV1.productId,'','product selection alone is not attribution');assert.equal(JSON.stringify(guidesState),guideBefore);
vm.runInContext('g5EvalEntry=null',box);box.state=originalBoxState;
// Import status is evidence from persisted successful imports, independent of filters/preview.
const statusBefore=JSON.stringify(epk),statusSearch=box.g5EvalImportStatus(epk,goat,'yandex_search');
assert.equal(statusSearch.loaded,true);assert.equal(box.g5EvalImportStatus(epk,other,'yandex_search').loaded,false);assert.equal(box.g5EvalImportStatus(epk,goat,'google_search').loaded,false);
const statusWorkspace=structuredClone(epk),statusDoc=statusWorkspace.gate5.yandexDirect.imports.find(d=>d.evaluation.tool==='yandex_search'&&d.type==='perf');statusWorkspace.gate5.yandexDirect.imports=[statusDoc];statusDoc.importedAt='2026-11-16T21:47:32+03:00';
for(const status of ['Ошибка импорта','Отменён','Загрузка','']){const fake={...structuredClone(statusDoc),id:'fake-'+status,status,importedAt:'2026-11-18T15:00:00Z'};statusWorkspace.gate5.yandexDirect.imports.push(fake);statusWorkspace.gate5.periodSnapshots.push({...structuredClone(statusWorkspace.gate5.periodSnapshots.find(r=>r.importId===statusDoc.id)),importId:fake.id});}
const dated=box.g5EvalImportStatus(statusWorkspace,goat,'yandex_search');assert.equal(dated.importedAt,statusDoc.importedAt,'failed/cancelled/pending never replace success date');
const latestStatus=structuredClone(statusWorkspace),later={...structuredClone(statusDoc),id:'later-success',importedAt:'2026-11-16T19:00:00Z'};latestStatus.gate5.yandexDirect.imports.push(later);latestStatus.gate5.periodSnapshots.push({...structuredClone(latestStatus.gate5.periodSnapshots.find(r=>r.importId===statusDoc.id)),importId:later.id});assert.equal(box.g5EvalImportStatus(latestStatus,goat,'yandex_search').importId,later.id,'choose latest successful instant, independent of report period or array order');
const duplicateStatus=structuredClone(statusWorkspace);const same=slicePayload('yandex_search',500);box.g5EvalImport(same,'skip',duplicateStatus);assert.equal(box.g5EvalImportStatus(duplicateStatus,goat,'yandex_search').importedAt,dated.importedAt,'repeat never changes last successful import');
statusDoc.supersededBy='replacement';assert.equal(box.g5EvalImportStatus(statusWorkspace,goat,'yandex_search').loaded,false);delete statusDoc.supersededBy;
statusDoc.evaluation.confirmed=false;assert.equal(box.g5EvalImportStatus(statusWorkspace,goat,'yandex_search').loaded,false);statusDoc.evaluation.confirmed=true;
const legacy={project:structuredClone(epk.project),gate5:{campaignRegistry:[{id:'legacy-internal',cabinetId:'777777',platform:'Яндекс Директ',type:'Поиск',product_id:goat}],periodSnapshots:[{id:'old-snapshot',campaignId:'legacy-internal',importId:'old-import',reportType:'search_placement',periodStart:'2024-01-01',periodEnd:'2024-01-31',spend:0}],reports:{placement:[{campaignId:'777777',importId:'old-import',reportType:'search_placement',clicks:0}]},yandexDirect:{imports:[{id:'old-import',type:'search_placement',importedAt:'2024-02-02T10:11:12Z',status:'Импортирован',fileName:'old.xlsx'}]}}};
assert.equal(box.g5EvalImportStatus(legacy,goat,'yandex_search').importedAt,'2024-02-02T10:11:12Z');assert.equal(box.g5EvalImportStatus(legacy,'','yandex_direct').loaded,true);assert.equal(box.g5EvalImportStatus(legacy,other,'yandex_search').loaded,false);assert.equal(box.g5EvalImportStatus(legacy,goat,'yandex_rsya').loaded,false);
legacy.gate5.yandexDirect.imports[0].type='perf';assert.equal(box.g5EvalImportStatus(legacy,goat,'yandex_search').loaded,false,'legacy campaign type alone does not prove placement');assert.equal(box.g5EvalImportStatus(legacy,goat,'yandex_direct').loaded,true);
legacy.gate5.campaignRegistry[0].productId=other;assert.equal(box.g5EvalImportStatus(legacy,goat,'yandex_direct').loaded,false,'conflicting IDs never confirm attribution');delete legacy.gate5.campaignRegistry[0].productId;
legacy.gate5.periodSnapshots=[];legacy.gate5.campaignRegistry.push({...legacy.gate5.campaignRegistry[0],id:'ambiguous',product_id:other});assert.equal(box.g5EvalImportStatus(legacy,goat,'yandex_direct').loaded,false,'duplicate external IDs are ambiguous');legacy.gate5.campaignRegistry.pop();
legacy.gate5.reports.placement=[];assert.equal(box.g5EvalImportStatus(legacy,'','yandex_direct').loaded,false,'orphan import record is not a loaded report');
const rawLegacy={project:structuredClone(epk.project),gate5:{imports:{perf:{type:'perf',uploadedAt:'2024-02-02T10:11:12Z',rows:1,fileName:'raw.csv'}},reports:{perf:[{campaignId:'raw-external',spend:0,impressions:0}]},campaignRegistry:[{id:'raw-internal',cabinetId:'raw-external',platform:'Яндекс Директ',product_id:goat}]}};
assert.equal(box.g5EvalImportStatus(rawLegacy,'','yandex_direct').importedAt,'2024-02-02T10:11:12Z');assert.equal(box.g5EvalImportStatus(rawLegacy,goat,'yandex_direct').importedAt,'2024-02-02T10:11:12Z');assert.equal(box.g5EvalImportStatus(rawLegacy,other,'yandex_direct').loaded,false);assert.equal(box.g5EvalImportStatus(rawLegacy,goat,'yandex_search').loaded,false);
rawLegacy.gate5.reports.perf.push({campaignId:'raw-other',spend:500,importId:'newer-tagged-import'});rawLegacy.gate5.campaignRegistry.push({id:'raw-other-internal',cabinetId:'raw-other',platform:'Яндекс Директ',product_id:other});rawLegacy.gate5.imports.perf.uploadedAt='2024-02-03T10:11:12Z';
assert.equal(box.g5EvalImportStatus(rawLegacy,goat,'yandex_direct').loaded,true);assert.equal(box.g5EvalImportStatus(rawLegacy,goat,'yandex_direct').importedAt,'','mixed legacy stream never lends another product its latest date');
rawLegacy.gate5.importsByProduct={[goat]:{perf:{type:'perf',uploadedAt:'2024-02-02T10:11:12Z',rows:1,fileName:'raw.csv'}}};assert.equal(box.g5EvalImportStatus(rawLegacy,goat,'yandex_direct').importedAt,'2024-02-02T10:11:12Z');assert.equal(box.g5EvalImportStatus(rawLegacy,other,'yandex_direct').importedAt,'');assert.equal(box.g5EvalImportStatus(rawLegacy,'','yandex_direct').importedAt,'2024-02-03T10:11:12Z');
const rawBefore=JSON.stringify(rawLegacy);box.g5EvalImportStatus(rawLegacy,goat,'yandex_direct');assert.equal(JSON.stringify(rawLegacy),rawBefore);const rawNoEvidence=structuredClone(rawLegacy);rawNoEvidence.gate5.reports.perf=[];assert.equal(box.g5EvalImportStatus(rawNoEvidence,goat,'yandex_direct').loaded,false);
const oldState=box.state;box.state=statusWorkspace;const htmlStatus=box.g5EvalImportStatusHtml(goat,'yandex_search');assert(htmlStatus.includes('Загружено'));assert(htmlStatus.includes('datetime="2026-11-16T21:47:32+03:00"'));assert(htmlStatus.includes('16.11.2026'));box.state=oldState;
assert.equal(JSON.stringify(epk),statusBefore,'status reads never mutate workspace');assert.equal(clone(box.g5EvalImportStatus(structuredClone(epk),goat,'yandex_search')).loaded,true,'serialized/reopened legacy state needs no migration');
console.log('PASS individual import status Node: successful persisted evidence/date, failure/cancel/pending/orphan/superseded guards, duplicate date, legacy reports without migration, exact product/tool isolation, conflicting IDs, read-only rendering');
console.log('PASS export guides Node: every tool/profile, distinct Direct reports, three existing disclosure sections, official URL domains, read-only scope/campaign/period context, missing-period prefill without attribution or confirmation');
console.log('PASS evaluation Node: CSV/XLSX, metadata/ID/missing-zero, atomic import/dedup/update/history, canonical paid/organic/product isolation, native finance/zero-margin, plan/forecast guards, shared AI backend mock/error/preflight');

const directQuerySheet=[
 ['Клиент: Тестовый аккаунт (test-company)'],['Отчёт: Мастер отчётов'],['Период: 01.11.2026 - 30.11.2026'],[],
 ['ID кампании','Кампания','ID группы','Поисковый запрос','Расход, ₽','Показы','Клики','Конверсии','Доход, ₽','Product ID'],
 ['Итого','','','',30.01,100,10,0,0,''],
 ['900001','Тестовый Директ','181','подарок на заказ',20,70,7,0,0,goat],
 ['900001','Тестовый Директ','182','-',10,30,3,0,0,other],
];
const directSummarySheet=[
 ['Клиент: Тестовый аккаунт (test-company)'],['Отчёт: Перфоманс-кампании'],['Период: 01.11.2026 - 30.11.2026'],[],
 ['ID кампании','Кампания','Расход, ₽','Показы','Клики','Конверсии','Доход, ₽'],
 ['Итого','',90,250,20,1,0],
 ['900001','Тестовый Директ',90,250,20,1,0],
];
function directPayload(rows,name='synthetic.xlsx'){
 const result=box.g5EvalParse(name,{Report:rows});
 Object.assign(result.evaluationV1,{timeZone:'Europe/Moscow',coverage:'Без дополнительных фильтров',confirmed:true});
 if(result.directReportV1.kind==='summary')result.evaluationV1.tool='yandex_direct';
 return result;
}
const directWorkspace={project:state.project,gate5:{manual:'preserve'}};
const directQuery=directPayload(directQuerySheet), directSummary=directPayload(directSummarySheet);
const withGoalPreamble=structuredClone(directSummarySheet);
withGoalPreamble[3]=['Цель: Лиды'];
assert.equal(directPayload(withGoalPreamble).evaluationV1.conversionDefinition,'Лиды');
assert.equal(directPayload(withGoalPreamble).directReportV1.kind,'summary');
const crmPreamble=box.g5EvalParse('crm.xlsx',{Report:[['Клиент: Тест'],['Отчёт: CRM'],['Заказы','Выручка'],[3,1000]]});
assert.equal(crmPreamble.type,'business');
assert.equal(crmPreamble.directReportV1,undefined);
assert.equal(crmPreamble.records[0].actualRevenue,1000);
const invalidDirect=structuredClone(directSummary);invalidDirect.evaluationV1.accountId='foreign';
assert.throws(()=>box.g5DirectCommitBatch([directQuery,invalidDirect],'skip',directWorkspace),/Логин/);
assert.deepEqual(directWorkspace.gate5,{manual:'preserve'});
assert.equal(box.g5DirectCommitBatch([directQuery,directSummary],'skip',directWorkspace).length,2);
assert.equal(directWorkspace.gate5.campaignRegistry.length,1);
assert.deepEqual(Array.from(directWorkspace.gate5.reports.query,row=>row.product_id),[goat,other]);
assert.equal(directWorkspace.gate5.campaignRegistry[0].product_id,'');
directWorkspace.gate5.campaignRegistry[0].product_id=goat;
assert.equal(box.g5EvalObservations(directWorkspace,goat,'yandex_search').length,0);
assert.equal(box.g5EvalObservations(directWorkspace,other,'yandex_search').length,0);
assert.equal(directWorkspace.gate5.links.length,0);
const directItems=box.g5DirectAvailable(directWorkspace);
const directReadout=box.g5DirectReadout(directItems,{from:'2026-11-01',to:'2026-11-30'});
assert.equal(directReadout.groups.length,1);
assert.equal(directReadout.groups[0].summary.facts.spend,90);
assert.equal(directItems[0].facts.spend,30.01);
assert.equal(directItems[0].detail.spend,30);
assert.equal(directItems[0].delta.spend,-0.01);
assert.equal(box.g5DirectReadout(directItems,{from:'2026-11-02',to:'2026-11-30'}).items.length,0);
assert.deepEqual(Array.from(box.g5DirectDiagnostics(directItems[0]),row=>row.code),['reconcile','verify-goal','metadata','query-gap']);
assert(box.g5DirectCommitBatch([{...directQuery,fileName:'rename.xlsx'}],'update',directWorkspace)[0].unchanged);
assert.equal(directWorkspace.gate5.periodSnapshots.length,2);
const directChanged=structuredClone(directQuery);
directChanged.directReportV1.totals[0].spend=30.02;
assert(box.g5DirectCommitBatch([directChanged],'skip',directWorkspace)[0].skipped);
assert(!box.g5DirectCommitBatch([directChanged],'update',directWorkspace)[0].skipped);
assert.equal(directWorkspace.gate5.periodSnapshots.length,2);
assert.equal(directWorkspace.gate5.yandexDirect.imports[0].directReportV1.totals[0].spend,30.01);
const filtered=structuredClone(directQuery);
filtered.evaluationV1.coverage='Только Москва';
assert(!box.g5DirectCommitBatch([filtered],'update',directWorkspace)[0].skipped);
assert.equal(directWorkspace.gate5.periodSnapshots.length,3);
const unspecified=structuredClone(directQuery);
unspecified.evaluationV1.coverage='';
box.g5DirectCommitBatch([unspecified],'skip',directWorkspace);
unspecified.directReportV1.totals[0].spend=30.04;
assert.throws(()=>box.g5DirectCommitBatch([unspecified],'update',directWorkspace),/охват/);
const priorProductImport=structuredClone(directQuery);
priorProductImport.evaluationV1.scope='product';
priorProductImport.evaluationV1.productId=goat;
priorProductImport.records=priorProductImport.records.filter(row=>row.productId===goat);
const priorProductWorkspace={project:state.project,gate5:{}};
box.g5EvalImport(priorProductImport,'skip',priorProductWorkspace);
assert.equal(box.g5DirectAvailable(priorProductWorkspace).length,0);
box.g5DirectCommitBatch([directQuery],'update',priorProductWorkspace);
assert.equal(priorProductWorkspace.gate5.periodSnapshots.length,2);
assert.equal(box.g5EvalObservations(priorProductWorkspace,goat,'yandex_search')[0].metrics.spend,20);
assert.equal(box.g5DirectAvailable(priorProductWorkspace).length,1);
const sharedDirect={id:'report',text:'"clicks":7',direct:{
 campaignId:'900001',tool:'yandex_search',structureVerified:true,metadataVerified:true,
 targetKeywords:['подарок'],currentKeywords:['подарок на заказ'],negatives:[],
 facts:{clicks:10},rows:[{sourceRow:7,group:'181',query:'подарок на заказ',metrics:{clicks:7,conversions:1}}],
}};
const verifyAction={observation_id:'report',campaign_id:'900001',object_kind:'group',object_id:'181',
 operation:'test',priority:'medium',proof:'hypothesis',value:'goal-tracking',
 source_row:'7',metric:'clicks',observed:'7',expected:'проверка цели',review_after:'по завершении контрольного действия'};
const validator=vm.runInNewContext(server.slice(server.indexOf('function validateDirectEvaluationActions'),server.indexOf('async function handleEvaluationImprove'))+'\nvalidateDirectEvaluationActions');
const verified=validator([verifyAction,{...verifyAction,object_id:'182'},{...verifyAction,observed:'8'},
 {...verifyAction,operation:'add_negative',value:'подарок'},verifyAction],[sharedDirect]);
assert.equal(verified.length,1);
assert.equal(verified[0].operation,'test');
if(process.env.GURU_DIRECT_REFERENCE_XLSX){
 const wb=XLSX.readFile(process.env.GURU_DIRECT_REFERENCE_XLSX);
 const sheets=Object.fromEntries(wb.SheetNames.map(name=>[name,XLSX.utils.sheet_to_json(wb.Sheets[name],{header:1,defval:'',raw:false})]));
 const result=box.g5EvalParse('reference.xlsx',sheets),report=result.directReportV1,total=report.totals[0];
 assert.equal(result.errors.length,0);
 assert.equal(report.sheetName,'Sheet0');assert.equal(report.headerRow,5);
 assert.equal(result.sourceColumns.length,23);assert.equal(result.records.length,538);
 assert(result.records.every(row=>row.campaignId==='714675375'));
 assert.equal(result.evaluationV1.periodStart,'2025-12-02');assert.equal(result.evaluationV1.periodEnd,'2026-12-01');
 assert.equal(result.records.filter(row=>!box.g5DirectQuery(row.query)).length,3);
 assert.equal(result.records.reduce((sum,row)=>sum+Math.round(row.spend*100),0)/100,10724.98);
 assert.deepEqual([total.spend,total.impressions,total.clicks,total.conversions,total.ctr,total.directCpc,total.bounceRate,total.directRevenue,total.actualRevenue],
  [10724.88,2337,644,0,27.56,16.65,52.94,0,null]);
 console.log('PASS real reference XLSX (local parse only): 538 rows, 23 columns, provenance and exact reconciliation');
}
console.log('PASS Direct company Node: atomic batch, immutable provenance, account/campaign scope, duplicate/update history, exact periods, query vs campaign totals, no attributed revenue as sales, protected keywords and action validation');

const cyclePlan={
 tool:'yandex_search',product:goat,planApprovedAt:'2026-08-03T10:00:00Z',periodStart:'2026-09-01',periodEnd:'2026-09-07',
 currency:'RUB',timeZone:'Europe/Moscow',conversionDefinition:'Лиды',conversionKind:'lead',attributionModel:'Последний переход',
 vatMode:'без НДС',coverage:'Вся кампания',spend:900,clicks:50,conversions:4,impressions:500,
};
const cycleCampaign={id:'cycle-campaign',cabinetId:'900007',name:'Цикл поиска',type:'Поиск',product_id:goat,
 implementationKeysByTool:{yandex_search:'plan'}};
const cycleHistory={...cyclePlan,id:'initial',planKey:'plan',createdAt:'2026-08-03T10:30:00Z',planApprovedAt:cyclePlan.planApprovedAt,
 product_id:goat,campaignId:cycleCampaign.id,metric:'leads',forecastValue:3,metricDefinition:cyclePlan.conversionDefinition,
 forecastPeriod:{start:cyclePlan.periodStart,end:cyclePlan.periodEnd}};
const cycleWorkspace={project:state.project,gate4Production:{campaigns:{plan:{...cyclePlan,periodStart:'2026-09-20',
 periodEnd:'2026-09-26',planApprovedAt:'2026-09-10T10:00:00Z',planHistoryV1:[cyclePlan]}}},
 gate8Forecast:{byProduct:{[goat]:{history:[cycleHistory]}}},gate5:{campaignRegistry:[cycleCampaign],
 goals:[{id:'one-goal',product_id:goat,businessGoalV1:true,metric:'leads',targetValue:5,deadline:'2026-09-07',periodStart:'2026-09-01',updatedAt:'2026-08-01T10:00:00Z'}]}};
assert.equal(box.g5DirectBusinessGoal(cycleWorkspace,goat).id,'one-goal');
assert.equal(box.g5DirectBusinessGoal(cycleWorkspace,other),null);
assert.equal(box.g5DirectApprovedPlan(cycleWorkspace,cycleCampaign,'yandex_search','2026-09-01','2026-09-07',{beforePeriod:true}).source.spend,900);
assert.equal(box.g5DirectApprovedPlan(cycleWorkspace,{...cycleCampaign,product_id:other},'yandex_search'),null);
const sample={campaign:cycleCampaign,snapshot:{id:'s',periodStart:'2026-09-01',periodEnd:'2026-09-07'},
 doc:{id:'demo-import',fileName:'Test.xlsx',directReportV1:{kind:'search',dimensions:['ID кампании']},evaluation:{...cyclePlan,accountId:'test-company'}},
 facts:{spend:700,impressions:510,clicks:48,conversions:2},rows:[{product_id:goat}]};
const origin=box.g5DirectOrigin(sample,cycleWorkspace);
assert.deepEqual(clone(origin.references['plan:conversions']),{kind:'План',metric:'conversions',expected:4,actual:2});
assert.equal(origin.references['forecast:conversions'].expected,3);
assert.equal(origin.references['goal:conversions'].expected,5);
assert.equal(box.g5DirectOrigin({...sample,rows:[{product_id:goat},{product_id:other}]},cycleWorkspace).plan,null);
assert.equal(box.g5DirectOrigin({...sample,doc:{...sample.doc,evaluation:{...sample.doc.evaluation,coverage:'Только Москва'}}},cycleWorkspace).plan,null);
const measurementAction={object_kind:'ad',object_id:'66',campaign_id:'900007',context:{groupId:'55',productId:goat}};
const measurement={campaignId:cycleCampaign.id,status:'Выполнено',changedAt:'2026-09-15T10:00:00Z',evaluationAction:measurementAction,
 measurementV1:{reportKind:'search',dimensions:box.g5EvalStable(['id кампании']),periodStart:'2026-09-01',periodEnd:'2026-09-07',
 metric:'clicks',value:15,direction:'increase',coverage:'Вся кампания',comparisonKey:box.g5DirectComparisonKey(sample.doc.evaluation)}};
const measured={...sample,doc:{...sample.doc,importedAt:'2026-10-10T12:00:00Z'},snapshot:{id:'after',periodStart:'2026-10-01',periodEnd:'2026-10-07'},
 rows:[{adId:'66',groupId:'55',product_id:goat,clicks:20},{adId:'66',groupId:'77',product_id:other,clicks:999}]};
assert.equal(box.g5DirectNextMeasurement(measurement,[sample,measured],new Date('2026-10-08T10:00:00Z')).after,20);
assert.equal(box.g5DirectNextMeasurement(measurement,[measured],new Date('2026-10-03T10:00:00Z')),null);
assert.equal(box.g5DirectNextMeasurement(measurement,[measured,{...measured}],new Date('2026-10-08T10:00:00Z')),null);
const cycleNow=new Date('2026-10-10T12:00:00Z');
const firstChange={...measurement,id:'expected',measurementV1:{...measurement.measurementV1,
 conditions:{timeZone:'Europe/Moscow'},control:{conversionLagDays:2}}};
const runningCycle={actions:[{...firstChange,executionV1:{confirmedReportId:'demo-import'}}]};
assert.equal(box.g5DirectControl(runningCycle,[],cycleNow).date,'2026-09-25');
assert.equal(box.g5DirectControl(runningCycle,[measured],cycleNow).phase,'Оценка результата');
assert(box.g5DirectControl({actions:[firstChange]},[measured],cycleNow).windows[0].needsExport,
 'a late upload cannot establish when a report was exported');
assert(box.g5DirectControl(runningCycle,[{...measured,doc:{...measured.doc,id:'replaced'}}],cycleNow).windows[0].needsExport,
 'a replacement does not inherit proof of export from an earlier edition');
assert.equal(box.g5DirectControl(runningCycle,[{...measured,doc:{...measured.doc,importedAt:'2026-10-08T12:00:00Z'}}],cycleNow)
 .phase,'Ожидание данных','time alone cannot make an earlier edition include late conversions');
const conversionChange={...firstChange,measurementV1:{...firstChange.measurementV1,metric:'conversions',control:{}}};
assert(box.g5DirectControl({actions:[conversionChange]},[measured],cycleNow).windows[0].needsLag);
assert.equal(box.g5DirectControl(runningCycle,[measured],new Date('2026-10-09T12:00:00Z')).phase,'Ожидание данных');
assert.equal(box.g5DirectControl(runningCycle,[{...measured,doc:{...measured.doc,
 evaluation:{...measured.doc.evaluation,attributionModel:'other'}}}],cycleNow).comparable,false);
const waiting={...firstChange,executionV1:{waitingForResume:true}};
assert.equal(box.g5DirectControl({actions:[waiting]},[measured],cycleNow).date,'');
const resumed={...waiting,executionV1:{...waiting.executionV1,resumedOn:'2026-10-01'}};
assert.equal(box.g5DirectControl({actions:[resumed]},[measured],cycleNow).comparable,false);
const twoChanges={actions:[firstChange,{...firstChange,id:'later',changedAt:'2026-10-02T10:00:00Z'}]};
assert(box.g5DirectControl(twoChanges,[measured],cycleNow).combined);
assert(!box.g5DirectControl(twoChanges,[measured],cycleNow).comparable,'both changes use a post-cohort window');
assert.equal(box.g5DirectDelivery({}, {launchStatus:'ready'}).status,'unknown');
assert.equal(box.g5DirectDelivery({}, {launchStatus:'paused'}).status,'paused');
assert.equal(box.g5DirectDelivery({evaluation:{deliveryV1:{status:'active',confirmedAt:'2026-09-15'}}}).status,'active');
assert.equal(box.g5DirectControlMetrics({spend:30,conversions:0}).cpa,null);
const sharedCycle={gate5:{campaignRegistry:[{id:'shared',directOptimizationCyclesV1:[{id:'shared-1',number:1}]}],
 iterations:[{id:'retained-product-action',campaignId:'shared',cycleId:'shared-1',product_id:other}]}};
assert.equal(box.g5DirectCycles(sharedCycle,'shared')[0].actions[0].product_id,other,
 'the first approved product can be deleted without taking the shared cycle with it');

const net={id:'net',text:'15',direct:{campaignId:'900007',tool:'yandex_rsya',facts:{clicks:20},metadataVerified:true,
 rows:[{sourceRow:7,ad:'66',site:'demo.example',metrics:{clicks:15,spend:150,conversions:0},context:{material:{title:'Светильник'}},
 costLimit:100,repeat:{conversions:0,spend:140}}]}};
const editAction={...verifyAction,observation_id:'net',campaign_id:'900007',object_kind:'ad',object_id:'66',operation:'revise_creative',
 value:'Показать размер лампы рядом с креслом',metric:'clicks',observed:'15',reasoning:'Размер влияет на выбор',reference_id:'',
 success_direction:'increase',proof:'hypothesis'};
const restriction={...editAction,object_kind:'site',object_id:'demo.example',operation:'test_exclude_site',value:'demo.example'};
assert.deepEqual(Array.from(validator([editAction,restriction,{...editAction,object_id:'wrong'}],[net]),item=>item.operation),
 ['revise_creative','test_exclude_site']);
const normalizedFact=validator([{...editAction,observed:'15,0',evidence_quote:'15 кликов из XLSX'}],[net]);
assert.equal(normalizedFact[0].observed,'15');
assert.equal(normalizedFact[0].evidence_quote,'"clicks":15');
const trace={};
assert.equal(validator([{...editAction,observed:'16,0'}],[net],trace).length,0);
assert.deepEqual(trace,{fact_value:1});
assert.equal(validator([restriction],[{...net,direct:{...net.direct,rows:[{...net.direct.rows[0],repeat:null}]}}]).length,0);
const otherSite={...restriction,source_row:'8',operation:'watch_site'};
const sameSiteOtherGroup={...net.direct.rows[0],sourceRow:8,group:'other-group',productId:other};
assert.equal(validator([{...otherSite,source_row:'7'},otherSite],[{...net,direct:{...net.direct,
 rows:[{...net.direct.rows[0],group:'first-group',productId:goat},sameSiteOtherGroup]}}]).length,2);
const noSubstitution=validator([{...verifyAction,observation_id:'net',campaign_id:'900007',object_kind:'campaign',
 object_id:'900007',source_row:'',observed:'20',reference_id:'goal:clicks'}],[{...net,direct:{...net.direct,
 references:{'plan:clicks':{metric:'clicks',actual:20,expected:15}}}}]);
assert.equal(noSubstitution[0].reference_id,'');
console.log('PASS Direct cycle Node: canonical goal and plan versions, strict plan/initial forecast comparison, known ad/group, closed comparable periods, creative and RSYA validation');
const marketingCode=app.slice(app.indexOf("const GURU_MARKETING_TOOL_ALIASES"),app.indexOf("function isMegaMarketingCard"));
vm.runInContext(app.slice(app.indexOf("const GURU_STATUS_OPTIONS"),app.indexOf("function guruStatusLabel"))+
  declaration('isMegaMarketingCard')+marketingCode,box);
const marketing={gates:[{id:'gate-0',cards:[{id:'card-7',megaMarketing:{
  infra:[{name:'Google Analytics 4',status:'inactive'},{name:'Google Ads',status:'not_required'},
    {name:'Google Search Console',status:'not_needed'},{name:'Meta Ads',status:'not_needed'},{name:'Telegram Ads',status:'not_needed'},
    {name:'Уведомления о заявках',status:'works'},{name:'Email-рассылка',status:'not_needed'}],
  channels:[{platform:'Telegram Ads',type:'Посевы / Ads',status:'needs_improvement'},
    {platform:'VK',type:'Контент',status:'works'},{platform:'YouTube',type:'Shorts / Pre-roll',status:''}],
}}]}]};
const unchanged=JSON.stringify(marketing);
const policy=box.guruMarketingVisibility(marketing);
for(const id of ['google','google_business','google_search','google_display','youtube','meta','instagram_content',
  'telegram_content','telegram_ads','abandoned_cart','email'])assert(!box.guruMarketingToolVisible(id,marketing,policy),id);
for(const id of ['vk_content','crm','yandex_search','Уведомления о заявках','Meta Robots'])assert(box.guruMarketingToolVisible(id,marketing,policy),id);
assert.equal(JSON.stringify(marketing),unchanged);
const mixed=structuredClone(marketing);
mixed.gates[0].cards[0].megaMarketing.channels[2].status='works';
const mixedPolicy=box.guruMarketingVisibility(mixed);
assert(box.guruMarketingToolVisible('youtube',mixed,mixedPolicy));
assert(!box.guruMarketingToolVisible('google_search',mixed,mixedPolicy));
assert(!box.guruMarketingToolVisible('google_business',mixed,mixedPolicy));
assert(!box.guruMarketingToolVisible('youtube_video',mixed,mixedPolicy));
const oldSelection=structuredClone(marketing);
const savedMarketing=oldSelection.gates[0].cards[0].megaMarketing;
savedMarketing.infra=savedMarketing.infra.filter(row=>row.name!=='Email-рассылка');
savedMarketing.channels.push({platform:'Google Business Profile',status:'needs_improvement'},
  {platform:'Telegram',type:'Контент / посевы',status:'broken'});
const oldPolicy=box.guruMarketingVisibility(oldSelection);
for(const id of ['google','google_business','telegram','telegram_content','email','abandoned_cart'])
  assert(!box.guruMarketingToolVisible(id,oldSelection,oldPolicy),id);
assert(box.guruMarketingToolVisible('Уведомления о заявках',oldSelection,oldPolicy));
savedMarketing.infra.push({name:'Email / CRM-рассылки',status:'needs_improvement'});
assert(box.guruMarketingToolVisible('email',oldSelection));
savedMarketing.infra.at(-1).status='Не используется';
assert(!box.guruMarketingToolVisible('email',oldSelection));
const onlyAnalytics={gates:[{id:'gate-0',cards:[{id:'card-7',megaMarketing:{
  infra:[{name:'Яндекс Метрика',status:'not_needed'}],
}}]}]};
assert(box.guruMarketingToolVisible('email',onlyAnalytics));
assert.equal(box.guruMarketingStatus('unused'),'');

const confirmedChannels=structuredClone(marketing);
const confirmedSource=confirmedChannels.gates[0].cards[0].megaMarketing;
confirmedSource.channels.push({platform:'Telegram',type:'Контент / посевы',status:'works'});
confirmedSource.infra.push({name:'Канал Telegram',status:'needs_improvement'});
assert(box.guruMarketingToolVisible('telegram_content',confirmedChannels));
assert(!box.guruMarketingToolVisible('telegram_ads',confirmedChannels));
assert(!box.guruMarketingToolVisible('telegram_seeding',confirmedChannels));


const infrastructureSibling=structuredClone(marketing);
infrastructureSibling.gates[0].cards[0].megaMarketing.infra.push({name:'Посевы в Telegram',status:'works'},
  {name:'Брошенная корзина',status:'needs_improvement'});
assert(box.guruMarketingToolVisible('telegram_seeding',infrastructureSibling));
assert(box.guruMarketingToolVisible('abandoned_cart',infrastructureSibling));
assert(!box.guruMarketingToolVisible('telegram_ads',infrastructureSibling));

assert(box.guruMarketingToolVisible('email',{gates:[]}));
console.log('PASS project marketing policy: scope, legacy aliases, effective exclusions and enabled siblings');
const sharedProductReport={campaign:{id:'shared-campaign',name:'Shared',cabinetId:'shared-account',platform:'Яндекс Директ'},
  snapshot:{id:'one-snapshot',periodStart:'2026-09-01',periodEnd:'2026-09-07'},
  doc:{id:'one-file',evaluation:{confirmed:true},directReportV1:{kind:'summary'}},
  rows:[{product_id:goat,spend:30,clicks:2},{product_id:other,spend:900,clicks:90},{spend:60,clicks:6},
    {product_id:goat,productId:other,spend:40,clicks:4}],facts:{spend:1030,clicks:102},totals:{spend:1030}};
const [ourProduct]=box.g5DirectProductItems(state,goat,[sharedProductReport]);
const [otherProduct]=box.g5DirectProductItems(state,other,[sharedProductReport]);
assert.equal(ourProduct.doc,otherProduct.doc);assert.equal(ourProduct.snapshot,otherProduct.snapshot);
assert.deepEqual(clone(ourProduct.facts),{spend:30,clicks:2});assert.equal(ourProduct.totals,null);
assert.deepEqual(clone(otherProduct.facts),{spend:900,clicks:90});
assert.equal(box.g5DirectProductItems(state,'no-product',[sharedProductReport]).length,0);
assert.deepEqual(clone(sharedProductReport.facts),{spend:1030,clicks:102});
console.log('PASS Direct product projection: same canonical IDs; excludes foreign, conflicting and unattributed rows and aggregate totals');

if(!process.env.GURU_EVALUATION_BROWSER&&!process.env.GURU_DIRECT_COMPANY_BROWSER&&!process.env.GURU_DIRECT_CYCLE_BROWSER&&!process.env.GURU_DIRECT_PRODUCT_BROWSER&&!process.env.GURU_MARKETING_VISIBILITY_BROWSER)process.exit(0);
const debugPort=process.env.GURU_CHROME_DEBUG_PORT||'9494',appUrl=process.env.GURU_APP_URL||'http://127.0.0.1:4323/';
const version=await(await fetch(`http://127.0.0.1:${debugPort}/json/version`)).json();
const socket=new WebSocket(version.webSocketDebuggerUrl);await new Promise((r,j)=>{socket.onopen=r;socket.onerror=j;});let sequence=0,chooser,testSessionId;const pending=new Map(),browserErrors=[];
socket.onmessage=event=>{const message=JSON.parse(event.data);if(message.method==='Runtime.exceptionThrown')browserErrors.push(message.params.exceptionDetails.exception?.description||message.params.exceptionDetails.text);if(message.method==='Page.fileChooserOpened')chooser=message.params;if(!message.id)return;const p=pending.get(message.id);if(!p)return;pending.delete(message.id);clearTimeout(p.timer);message.error?p.reject(Error(message.error.message)):p.resolve(message.result);};
const call=(method,params={},sessionId)=>new Promise((resolve,reject)=>{const id=++sequence;const timer=setTimeout(()=>{pending.delete(id);reject(Error('Chrome timeout: '+method));},10000);pending.set(id,{resolve,reject,timer});socket.send(JSON.stringify({id,method,params,...(sessionId?{sessionId}:{})}));});
const {browserContextId}=await call('Target.createBrowserContext');
try{
 const {targetId}=await call('Target.createTarget',{url:'about:blank',browserContextId});const {sessionId}=await call('Target.attachToTarget',{targetId,flatten:true});
 testSessionId=sessionId;
 const page=(method,params)=>call(method,params,sessionId);
 const evaluate=async expression=>{const r=await page('Runtime.evaluate',{expression,awaitPromise:true,returnByValue:true});if(r.exceptionDetails)throw Error(r.exceptionDetails.exception?.description||r.exceptionDetails.text);return r.result.value;};
 const wait=ms=>new Promise(r=>setTimeout(r,ms));
 const until=async expression=>{
  for(let i=0;i<100;i++){
   try{if(await evaluate(expression))return;}
   catch(error){if(!/Inspected target navigated|Execution context was destroyed|Cannot find context/.test(error.message))throw error;}
   await wait(100);
  }
  throw Error('Timeout: '+expression);
 };
 await page('Runtime.enable');await page('Page.enable');await page('Emulation.setDeviceMetricsOverride',{width:1440,height:1000,deviceScaleFactor:1,mobile:false});
 await page('Page.addScriptToEvaluateOnNewDocument',{source:`{const fetchOriginal=window.fetch.bind(window);window.fetch=(url,init)=>{if(window.__evalUpdateBuild&&new URL(String(url),location.href).pathname==='/__build-id'&&init?.headers?.['X-GURU-Bundle-Startup']==='1')return Promise.resolve(new Response(window.__evalUpdateBuild,{headers:{'X-GURU-Apply-Mode':'files-only'}}));return String(url).includes('/api/')?Promise.resolve(new Response(JSON.stringify({ok:true,isolated:true}),{status:200,headers:{'Content-Type':'application/json'}})):fetchOriginal(url,init);};window.__evalLoadToken=String(Math.random());if(location.protocol==="http:")localStorage.setItem("guru-platform-access-v01","unlocked");window.alert=message=>{window.__lastAlert=message;};window.confirm=()=>true;}`});
 await page('Page.navigate',{url:appUrl});await until(`document.readyState==='complete'&&typeof g5EvalImport==='function'&&_appBootstrapped&&!document.body.inert`);
 const setup=await evaluate(`(()=>{localStorage.setItem('guru-platform-access-v01','unlocked');activeProjectId='synthetic-evaluation';projects=[{id:activeProjectId,name:'Synthetic evaluation',lifecycleStatus:'active'}];state=createFreshWorkspace({id:activeProjectId,name:'Synthetic evaluation'});state.project.catalogItemsV189=${JSON.stringify(state.project.catalogItemsV189)};state.project.gate0ScopeUiV194={selectedProductId:${JSON.stringify(goat)},selectedCategoryId:''};state.gate5=gate5BlankState();state.gate5.manual='preserved';state.gate5.iterations=[{id:'old-history',manual:'keep'}];state.gate5.ui.openBlocks.input=true;state.gate4Production={campaigns:{}};state.gate8Forecast={byProduct:{}};prepareSystemCards(state);activeView='gate';activeGateId='gate-5';els.appShell.hidden=false;els.launcher.hidden=true;scheduleCloudSync=()=>{};scheduleProjectsCloudSync=()=>{};renderGate();return {file:!!document.querySelector('[data-g5-yandex-file]'),blocks:document.querySelectorAll('[data-gate5-open]').length,title:document.querySelector('h2')?.textContent,selected:gate5SelectedProductV230()?.id};})()`);
 assert.equal(setup.file,true,JSON.stringify(setup));assert.equal(setup.blocks,9);assert.equal(setup.selected,goat);

 const directSelector='[data-g5-eval-select="yandex_direct"][data-scope="company"]';

 if(process.env.GURU_MARKETING_VISIBILITY_BROWSER){
  const navigate=id=>evaluate(`(()=>{activeGateId=${JSON.stringify(id)};activeView='gate';renderGate();return true;})()`);
  const fixture=await evaluate(`(()=>{const card=state.gates.find(g=>g.id==='gate-0').cards.find(isMegaMarketingCard);
    ensureMegaMarketing(card,state);
    const m=card.megaMarketing;
    for(const id of ['Google Analytics 4','Google Search Console','Google Ads','Meta Ads','Telegram Ads'])
      m.infra.find(row=>row.name===id).status='not_needed';
    m.infra.find(row=>row.name==='Уведомления о заявках').status='works';
    m.channels.find(row=>row.platform==='Google Business Profile').status='needs_improvement';
    m.channels.find(row=>row.platform==='YouTube').status='needs_improvement';
    m.channels.find(row=>row.platform==='Telegram').status='needs_improvement';
    m.channels.find(row=>row.platform==='Telegram Ads').status='needs_improvement';
    const entry=state.gates.find(g=>g.id==='gate-2').cards.find(row=>row.id==='g2-marketing-google-ads');
    entry.notes='keep-old-google-settings';
    state.ui.g5EvalToolView={scope:'company',tool:'google_search',productId:''};
    state.gate5.campaignRegistry.push({id:'archived-google',name:'Synthetic Google record',platform:'Google Ads',product_id:${JSON.stringify(goat)}});
    const forbidden=['google','meta_ads','telegram_ads','email','google_analytics'];
    state.gate6Calendar={entries:forbidden.map(id=>({id:'saved-'+id,title:'Keep '+id,date:'2026-12-02',tool:id,
      type:'internal',status:'planned',productIds:[]}))};
    renderGate();
    return g4LaunchChannels().some(row=>row.platform==='Telegram Ads');})()`);
  assert.equal(fixture,false);
  const duplicate=await evaluate(`(()=>{const row={channel:'Тестовый канал',platform:'VK',type:'Контент'};
    const rows=['not_needed','works'].map((status,index)=>({...row,status,key:g4LaunchChannelKey(row,20+index)}));
    const [shown]=g4MarketingVisibleLaunchRows(rows,new Set());
    return {original:shown.key===rows[0].key,status:shown.status,source:rows[0].status};})()`);
  assert.deepEqual(duplicate,{original:true,status:'works',source:'not_needed'});
  await navigate('gate-0');
  const overview=await evaluate(`(()=>{const data=[...document.querySelectorAll('[data-mega-system-active]')];
    const archived=[...document.querySelectorAll('[data-mega-system-excluded]')];
    return {active:data.map(row=>row.textContent).join(' '),excluded:archived.map(row=>row.textContent).join(' '),
      closed:archived.every(row=>!row.open)};})()`);
  assert.doesNotMatch(overview.active,/Google|Meta Ads|Telegram Ads|Email-рассылка/);
  assert.match(overview.active,/Уведомления о заявках/);
  assert.match(overview.excluded,/Google Ads/);
  assert.match(overview.excluded,/Google Business Profile/);
  assert.match(overview.excluded,/YouTube/);
  assert.equal(await evaluate("guruMarketingToolVisible('email')"),false);
  assert.equal(overview.closed,true);
  await navigate('gate-1');
  assert.equal(await evaluate(`document.querySelectorAll('[data-dv130-field=platform] option[value=google]').length`),0);
  await navigate('gate-2');
  await until("!!document.querySelector('[data-g2-scope=company]')");
  assert.equal(await evaluate(`document.querySelectorAll('[data-g2g-company],[data-g2sb-id=company-ga4],[data-card=g2-marketing-meta-ads],[data-card=g2-marketing-telegram-ads]').length`),0);
  await navigate('gate-3');
  assert(!await evaluate("g3ExecutionBaseChannelsV282().some(row=>row.platform==='Telegram Ads')"));
  await navigate('gate-4');
  assert.equal(await evaluate(`document.querySelectorAll('[data-g4five-tool-v523=email_crm],[data-g4five-tool-v523=google_organization],[data-g4-promotion-row=email],[data-g4-promotion-row=cart]').length`),0);
  await navigate('gate-5');
  for(const scope of ['company','product']){
    const tools=await evaluate(`(()=>{const s=document.querySelector('[data-gate-scope="${scope}"]');
      return [...s.querySelectorAll('[data-g5-eval-platform]')].map(row=>row.dataset.g5EvalPlatform);})()`);
    assert(tools.includes('Яндекс'),scope);
    assert(!tools.some(name=>['Google','Meta','Telegram','Email-рассылка'].includes(name)),JSON.stringify({
      scope,tools,disabled:await evaluate('[...guruMarketingVisibility()]'),
      stray:await evaluate(`Array.from(document.querySelectorAll('[data-gate-scope="${scope}"] [data-g5-eval-tool]'),node=>node.dataset.g5EvalTool)`)}));
  }
  await navigate('gate-6');
  assert.equal(await evaluate(`g6CalendarVisible(state.gate6Calendar.entries,{scope:'company'},state).length`),0);
  assert.equal(await evaluate("state.gate6Calendar.entries.length"),5);
  await navigate('gate-7');
  assert.equal(await evaluate("document.querySelectorAll('[data-g5-eval-platform=Google]').length"),0);
  await navigate('gate-8');
  assert.equal(await evaluate("state.gate5.campaignRegistry.find(row=>row.id==='archived-google').name"),'Synthetic Google record');
  assert.equal(await evaluate("document.querySelector('[data-g8-v3-context=campaignId] option[value=archived-google]')?.disabled"),true);
  await navigate('gate-0');
  await evaluate(`(()=>{const select=document.querySelector('[data-mega-system-excluded] select[aria-label="Статус: Google Ads"]');
    select.closest('details').open=true;select.value='needs_improvement';select.dispatchEvent(new Event('change',{bubbles:true}));return true;})()`);
  await until("guruMarketingToolVisible('google_search')&&!!document.querySelector('[data-mega-system-active] select[aria-label=\"Статус: Google Ads\"]')");
  await navigate('gate-2');
  await until("!!document.querySelector('[data-g2sb-id=company-google-ads]')");
  assert.equal(await evaluate(`state.gates.find(g=>g.id==='gate-2').cards.find(r=>r.id==='g2-marketing-google-ads').notes`),'keep-old-google-settings');
  await navigate('gate-5');
  assert.equal(await evaluate("document.querySelectorAll('[data-g5-eval-tool=google_search]').length"),2);
  assert.equal(await evaluate("document.querySelectorAll('[data-g5-eval-tool=google_analytics]').length"),0);
  await evaluate(`(async()=>{localStorage.setItem(PROJECTS_STORAGE_KEY,JSON.stringify(projects));await saveState();return true;})()`);
  const token=await evaluate('window.__evalLoadToken');
  await page('Page.reload',{ignoreCache:true});
  await until(`window.__evalLoadToken!==${JSON.stringify(token)}&&typeof openProject==='function'&&_appBootstrapped&&!document.body.inert`);
  await evaluate("openProject('synthetic-evaluation');true");
  await until("activeProjectId==='synthetic-evaluation'&&state.gate5?.campaignRegistry?.some(row=>row.id==='archived-google')");
  await navigate('gate-5');
  assert.equal(await evaluate("document.querySelectorAll('[data-g5-eval-tool=telegram_ads],[data-g5-eval-tool=meta_ads],[data-g5-eval-tool=email]').length"),0);
  assert.equal(await evaluate("document.querySelectorAll('[data-g5-eval-tool=google_search]').length"),2);
  assert.deepEqual(browserErrors,[]);
  console.log('PASS marketing visibility browser: Gate 0 choices, both scopes, Gate 2 partial Google, plan, calendar, preserved data and reload');
  console.log('PASS working browser '+await evaluate('GURU_BUILD_INFO.version'));
 } else if(process.env.GURU_DIRECT_CYCLE_BROWSER||process.env.GURU_DIRECT_PRODUCT_BROWSER){
  const productRun=process.env.GURU_DIRECT_PRODUCT_BROWSER==='1';
  const live=!productRun&&process.env.GURU_DIRECT_CYCLE_LIVE==='1';
  const openDirect=(scope)=>`(()=>{
    const shell=document.querySelector('[data-gate-scope="${scope}"] [data-g5-eval-platform="Яндекс"]');
    if(!shell.open)shell.querySelector(':scope > summary').click();
    const family=shell.querySelector('[data-g5-eval-family="yandex_direct"]');
    if(family&&!family.open)family.querySelector(':scope > summary').click();
    const direct=shell.querySelector('[data-g5-eval-select="yandex_direct"]');
    if(!direct?.parentElement.open||!direct.parentElement.querySelector('[data-g5-direct-workspace]'))direct.click();
    return !!document.querySelector('[data-gate-scope="${scope}"] [data-g5-direct-files]');})()`;
  const openCompany=openDirect('company'),openProduct=openDirect('product');
  const currentProduct=()=>evaluate("document.querySelector('[data-g5-direct-workspace]').dataset.productId");
  const prep=await evaluate(`(()=>{const id='demo-p1',otherId='demo-p2';
    state.project.catalogItemsV189=[{id,name:'Демо · настольный светильник',description:'Синтетический товар с абажуром 24 см'},
      {id:otherId,name:'Демо · торшер'}];
    guruV194Ui(state).selectedProductId=id;guruV194Ui(state).selectedCategoryId='__uncategorized__';
    state.project.gate0ScopedValuesV194=[
      {id:'demo-jtbd',scope:'product',product_id:id,field:'jtbd',value:'Выбрать светильник для небольшого стола',offer_record_id:'demo-offer'},
      {id:'demo-offer',scope:'product',product_id:id,field:'offers',value:'Светильник с абажуром 24 см и направленным светом'}];
    activeGateId='gate-0';renderGate();
    const form=document.querySelector('[data-g5-direct-goal="demo-p1"]');
    if(!form)return {missing:true,selected:guruV194SelectedProduct(state)?.id};
    for(const [key,value] of Object.entries({description:'Получить заявки на демонстрационный светильник',metric:'leads',
        target:'5',start:'2026-09-01',end:'2026-09-07',budget:'1000',allowedCost:'200'}))form.elements[key].value=value;
    const NativeDate=Date;window.Date=class extends NativeDate{
      constructor(...args){super(...(args.length?args:['2026-08-03T08:00:00Z']));}
      static now(){return NativeDate.parse('2026-08-03T08:00:00Z');}
    };
    try { form.requestSubmit(); } finally { window.Date=NativeDate; }
    return {goal:g5DirectBusinessGoal(state,id)?.id,other:!!g5DirectBusinessGoal(state,otherId)};})()`);
  assert.ok(prep.goal&&!prep.other,JSON.stringify(prep));
  const setupCycle=await evaluate(`(()=>{const plan=${JSON.stringify({...cyclePlan, product:'demo-p1'})};
    state.gate4Production.campaigns.search={...plan,campaignName:'Демо · Поиск',businessGoalV1:g5DirectGoalSnapshot(g5DirectBusinessGoal(state,'demo-p1'))};
    state.gate4Production.campaigns.network={product:'demo-p1',tool:'yandex_rsya',sourceIdeaId:'demo-creative'};
    const campaign={id:'demo-adv',cabinetId:'900007',name:'Демо · ЕПК',type:'ЕПК',
      platform:'Яндекс Директ',product_id:'demo-p1',sourceKey:g5EvalStable(['yandex_direct','demo-account','900007']),evaluation:{tool:'yandex_search',accountId:'demo-account'}};
    state.gate5.campaignRegistry.push(campaign);
    const NativeDate=Date;window.Date=class extends NativeDate{
      constructor(...args){super(...(args.length?args:['2026-08-03T12:00:00Z']));}
      static now(){return NativeDate.parse('2026-08-03T12:00:00Z');}
    };
    try { g4spLink('search',{productId:'demo-p1'},campaign.id); } finally { window.Date=NativeDate; }
    campaign.implementationKeysByTool.yandex_rsya='network';
    state.gate5.yandexDirect.structureSnapshots=[{id:'demo-structure',campaignId:'900007',sourceAccountId:'demo-account',
      records:[{adId:'601',groupId:'15',title1:'Светильник для стола',adText:'Лампа с абажуром',landing:'https://demo.example/lamp',
        phrase:'светильник для стола',phraseStatus:'Активна'}]}];
    const bucket=g4ProductSmmStoreV523('demo-p1',state);
    const idea=g4SmmNewIdeaV299('demo-p1',{
      name:'Демо · креатив РСЯ',insight:'Показать масштаб светильника',promotionRowId:'paidSearch',
      promotionTopic:'Объявление в РСЯ',messageStageV1:'consider',messageTextV1:'Светильник для небольшого стола'},bucket.strategy);
    idea.id='demo-creative';bucket.content.ideas.push(idea);
    const result=g8ParameterBundleV3(guruV194Product('demo-p1',state),{
      campaign,campaignId:campaign.id,periodStart:plan.periodStart,periodEnd:plan.periodEnd},[]);
    activeGateId='gate-5';renderGate();
    return {budget:result.parameters.budget.value,cpc:result.parameters.cpc.value,
      forecast:state.gate8Forecast.byProduct['demo-p1']?.history[0]?.forecastValue};
  })()`);
  assert.deepEqual(setupCycle,{budget:900,cpc:18,forecast:4});
  const workbench=await evaluate(`(()=>{activeGateId='gate-8';renderGate();
    const ui=document.querySelector('[data-g8-goal-scope=product]'),analysis=g8AnalysisV3();
    const result={goal:ui?.querySelector('[data-g5-direct-open-goal]')?.textContent,
      product:analysis.context.product?.id,start:analysis.period.start,budget:analysis.parameters.budget.value};
    activeGateId='gate-5';renderGate();return result;})()`);
  assert.deepEqual(workbench,{goal:'Уточнить цель',product:'demo-p1',start:'2026-09-01',budget:900});

  assert.equal(await evaluate(openCompany),true);
  await evaluate(fs.readFileSync('/Users/vl/Developer/guru-platform/node_modules/xlsx/dist/xlsx.full.min.js','utf8'));
  const workbook=(type,from,to,clicks,conversions,spend)=>{
    const rows=[['Клиент: Тестовый проект (demo-account)'],['Отчёт: '+(type==='search'?'Размещение в Поиске':'Мастер отчётов')],
      ['Период: '+from+' - '+to],['Атрибуция: Последний переход','НДС: без НДС','Фильтры отчёта: Вся кампания','Часовой пояс: Europe/Moscow'],
      ['ID кампании','Кампания','ID группы','ID объявления','Расход, ₽','Показы','Клики','Лиды','Product ID'],
      ['900007','Демо · ЕПК','15','601',spend,500,clicks,conversions,'demo-p1']];
    if(type==='rsya'){rows[4].push('Сегмент аудитории');rows[5].push('Посетители карточки');}
    if(type==='queries'){
      rows[4].push('Ключевая фраза','Поисковый запрос');
      rows[5].push('светильник для стола','светильник для стола с тканевым абажуром');
      rows.push(['900007','Демо · ЕПК','15','601',40,100,4,0,'demo-p1','светильник для стола','ремонт системного блока']);
    }
    const x=XLSX.utils.book_new();
    XLSX.utils.book_append_sheet(x,XLSX.utils.aoa_to_sheet(rows),'Report');
    return [type+'-'+from+'.xlsx',XLSX.write(x,{type:'base64',bookType:'xlsx'})];
  };
  const uploadCycle=async (files,replace=false)=>{
    await evaluate(`(()=>{const transfer=new DataTransfer();
      for(const [name,b64] of ${JSON.stringify(files)})transfer.items.add(new File([Uint8Array.from(atob(b64),c=>c.charCodeAt(0))],name));
      const input=document.querySelector('[data-g5-direct-files]');input.files=transfer.files;
      input.dispatchEvent(new Event('change',{bubbles:true}));return true;})()`);
    await until(`document.querySelectorAll('[data-g5-direct-confirm] fieldset').length===${files.length}||g5DirectDraft?.fileErrors`);
    assert.equal(await evaluate('g5DirectDraft?.errors?.join(" · ")||""'),'','XLSX preview');
    const status=await evaluate(`(()=>{const form=document.querySelector('[data-g5-direct-confirm]');
      for(const input of form.querySelectorAll('select[name$=":kind"]'))if(!input.value)input.value='rsya';
      form.querySelector('input[type=checkbox][required]').checked=true;
      form.querySelector('[name=replace]').checked=${replace};form.requestSubmit();
      return form.querySelector('[role=alert]')?.textContent||'';})()`);
    assert.equal(status,'');
  };
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('[data-g5-direct-workspace] > [data-g5-direct-section] > h4'),node=>node.textContent)`),
    ['Рекламная кампания','Отчёты и исходные данные','Эффективность кампании','Анализ и рекомендации ИИ','План оптимизации',
      'Применение изменений и контроль','История оптимизации']);
  await uploadCycle([workbook('search','01.09.2026','07.09.2026',48,2,700),workbook('rsya','01.09.2026','07.09.2026',15,0,180),
    workbook('queries','01.09.2026','07.09.2026',17,2,430)]);
  if(productRun){
    const filesBefore=await evaluate("state.gate5.yandexDirect.imports.map(row=>row.id)");
    assert.equal(await evaluate(openProduct),true);
    assert.equal(await currentProduct(),'demo-p1');
    assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('[data-g5-direct-workspace] > [data-g5-direct-section] > h4'),node=>node.textContent)`),
      ['Рекламная кампания','Отчёты и исходные данные','Эффективность кампании','Анализ и рекомендации ИИ','План оптимизации',
        'Применение изменений и контроль','История оптимизации']);
    assert.equal(await evaluate(`g5DirectReadout(g5DirectProductItems(state,'demo-p1'),g5DirectSelection(state,'demo-p1')).items.length`),3);
    await uploadCycle([workbook('search','01.09.2026','07.09.2026',48,2,700)]);
    assert.deepEqual(await evaluate("state.gate5.yandexDirect.imports.map(row=>row.id)"),filesBefore);
  }
  const requestProof=await evaluate(`(()=>{const context=g5DirectAiContext(state,g5DirectSelection(state,${JSON.stringify(productRun?'demo-p1':'')}));
    const q=context.sources.find(o=>o.direct.tool==='yandex_search');
    const net=context.sources.find(o=>o.direct.tool==='yandex_rsya');
    return {plan:q?.direct.references['plan:conversions'], forecast:q?.direct.references['forecast:conversions'],
      ad:net?.direct.rows[0].context.material?.title,activity:net?.direct.rows[0].context.ideaId,
      scopes:context.catalog.map(row=>row.id)};})()`);
  assert.deepEqual(requestProof,{plan:{kind:'План',metric:'conversions',expected:4,actual:2},
    forecast:{kind:'Исходный прогноз',metric:'conversions',expected:4,actual:2},ad:'Светильник для стола',
    activity:'demo-creative',scopes:['demo-p1']});
  if(live){
    await evaluate(`(()=>{const report=g5DirectAvailable(state).find(item=>item.doc.evaluation.tool==='yandex_rsya');
      const campaign=report.campaign;
      campaign.directOptimizationCyclesV1=[{id:'demo-prior-cycle',number:1,completedAt:'2026-08-31T12:00:00Z'}];
      state.gate5.iterations.push({id:'demo-prior-action',cycleId:'demo-prior-cycle',campaignId:campaign.id,product_id:'demo-p1',
        changeType:'Тест заголовка креатива',evaluationAction:{object_kind:'ad',object_id:'601',operation:'revise_creative',
          context:{productId:'demo-p1',groupId:'15',adId:'601'},value:'Изменить фон'},
        measurementV1:{reportKind:'rsya',metric:'clicks',comparisonKey:g5DirectComparisonKey(report.doc.evaluation)},
        resultV1:{before:15,after:14,result:false,start:'2026-08-15',end:'2026-08-21'}});
      return true;})()`);
    await evaluate(`(()=>{const original=guruAiRequest;window.__directRequests=0;
      guruAiRequest=async body=>{
        window.__directRequests++;
        window.__directHistory=body.project.optimizationHistory.recent.length;
        window.__directSent=body.project.sources.map(source=>({tool:source.direct.tool,metrics:source.direct.facts,
          refs:Object.keys(source.direct.references),productId:source.direct.rows[0].context.productId}));
        const answer=await original(body);
        window.__directAnswer={actions:answer.actions?.length,kinds:answer.actions?.map(item=>item.operation),
          findings:answer.findings?.length,questions:answer.questions?.length,rejected:answer.rejected_actions,validation:answer.validation};
        return answer;
      };
      document.querySelector('[data-g5-direct-ai]').click();
      document.querySelector('#guruAiPanel [data-guru-ai-primary="improve"]').click();return true;})()`);
    for(let i=0;i<200;i++){
      if(await evaluate('window.__directRequests===1&&!guruAiPanelState?.busy'))break;
      await wait(750);
    }
    const result=await evaluate(`({requests:window.__directRequests,sent:window.__directSent,result:window.__directAnswer,history:window.__directHistory,
      error:guruAiPanelState?.error||'',busy:guruAiPanelState?.busy||'',rendered:!!document.querySelector('#guruAiPanel dl')})`);
    console.log('LIVE Direct cycle '+JSON.stringify(result));
    assert.equal(result.requests,1);
    assert.equal(result.history,1);
    assert.equal(result.busy,'');
    assert.equal(result.error,'');
    assert(result.rendered&&result.result?.actions>0);
    console.log('PASS real model through browser: one request on synthetic Search and RSYA inputs');
  }else{
    const approved=await evaluate(`(async()=>{window.__modelMockCalls=0;guruAiRequest=async body=>{
      window.__modelMockCalls++;
      window.__directProductContext=body.project.productId||'';
      const source=body.project.sources.filter(item=>item.direct.tool==='yandex_rsya').at(-1);
      const row=source.direct.rows[0];
      return {evaluation_profile:1,direct_profile:1,summary:'Доработка креатива',findings:[],questions:[],
        actions:[{observation_id:source.id,campaign_id:'900007',object_kind:'ad',object_id:'601',source_row:String(row.sourceRow),
          operation:'revise_creative',what:'Добавить размер светильника на изображение',why:'Масштаб может быть неочевиден',
          evidence_quote:'"clicks":'+row.metrics.clicks,metric:'clicks',observed:String(row.metrics.clicks),reasoning:'Размер помогает оценить применимость',
          value:'Добавить подпись 24 см',check:'Сопоставить клики объявления',review_after:'Через полный сопоставимый период',
          success_direction:'increase'}]};};
      document.querySelector('[data-g5-direct-ai]').click();await guruAiRunImprove();await guruAiRunImprove();
      const p=guruAiPanelState,review=g5EvalAiReview(p);if(p.error)return {error:p.error};
      const action=review.items[0].action;
      guruAiImprovementAccept([review.items[0].id]);guruAiImprovementAccept([review.items[0].id]);guruAiPanelClose();
      return {idea:action.context.ideaId,count:state.gate5.iterations.filter(row=>row.recommendationId).length,
        calls:window.__modelMockCalls};})()`);
    assert.deepEqual(approved,{idea:'demo-creative',count:1,calls:1});
    if(productRun){
      assert.equal(await evaluate('window.__directProductContext'),'demo-p1');
      assert.equal(await evaluate(openCompany),true);
      assert.equal(await evaluate("document.querySelectorAll('[data-g5-direct-cycle]').length"),1);
      const approval=await evaluate(`(async()=>{document.querySelector('[data-g5-direct-ai]').click();
        await guruAiRunImprove();const review=g5EvalAiReview(guruAiPanelState);
        // Old company records can omit productId although an exact campaign
        // now proves product ownership. Reusing the action must not add one.
        const action=g5DirectCycles(state,'demo-adv')[0].actions[0], context=action.evaluationAction.context;
        try {
          action.evaluationAction.context={...context,productId:''};
          guruAiImprovementAccept([review.items[0].id]);
          return g5DirectCycles(state,'demo-adv').map(row=>row.actions.length);
        } finally {action.evaluationAction.context=context;guruAiPanelClose();}
      })()`);
      assert.deepEqual(approval,[1],'same decision across levels reuses the same cycle and action');
      assert.equal(await evaluate(openProduct),true);
    }
    await uploadCycle([workbook('rsya','01.09.2026','07.09.2026',15,0,181)],true);
    const repeated=await evaluate(`(async()=>{
      document.querySelector('[data-g5-direct-ai]').click();await guruAiRunImprove();
      const p=guruAiPanelState,review=g5EvalAiReview(p);
      if(p.error)return {error:p.error};
      guruAiImprovementAccept([review.items[0].id]);guruAiPanelClose();
      const [cycle]=g5DirectCycles(state,'demo-adv');
      return {actions:cycle.actions.length,spend:cycle.actions[0].measurementV1.beforeMetrics.spend};})()`);
    assert.deepEqual(repeated,{actions:1,spend:180});
    await evaluate(`(()=>{const save=document.querySelector('[data-g5-direct-delivery]');
      save.elements.status.value='paused';save.requestSubmit();return true;})()`);
    assert.match(await evaluate("document.querySelector('[data-g5-direct-section=campaign]').textContent"),/Остановлена/);
    await evaluate(`(()=>{const save=document.querySelector('[data-g5-direct-delivery]');
      save.elements.status.value='active';save.requestSubmit();return true;})()`);
    assert.match(await evaluate("document.querySelector('[data-g5-direct-section=campaign]').textContent"),/Активна/);
    await evaluate("renderGate();document.querySelector('[data-g5-direct-open-idea]').click();true");
    await until(`activeGateId==='gate-4'&&document.querySelector('[data-gate-scope=product] [data-g5-direct-linked-task]')?.textContent.includes('Добавить размер светильника')`);
    await evaluate("document.querySelector('[data-gate-scope=product] [data-g5-direct-review]').click();true");
    await until("activeGateId==='gate-5'&&!!document.querySelector('[data-g5-direct-done]')");
    if(productRun)assert.equal(await currentProduct(),'demo-p1');
    await evaluate(`(()=>{const NativeDate=Date;window.Date=class extends NativeDate{
      constructor(...args){super(...(args.length?args:['2026-09-15T10:00:00Z']));}};
      try { document.querySelector('[data-g5-direct-done]').click(); } finally { window.Date=NativeDate; }
      return true;})()`);
    const preControl=await evaluate(`(()=>{const cycle=g5DirectCycles(state,'demo-adv')[0];
      const task=state.gate7Journal.tasks.find(row=>row.directControlV1?.cycleId===cycle.id);
      return {id:cycle.id,task:task.id,date:task.date,baseline:cycle.actions[0].measurementV1.beforeMetrics.clicks,
        count:state.gate7Journal.tasks.filter(row=>row.directControlV1).length};})()`);
    assert.equal(preControl.baseline,15);
    assert.equal(preControl.date,'2026-09-23');
    assert.equal(preControl.count,1);
    await evaluate("document.querySelector('[data-g5-direct-calendar]').click();true");
    await until(`activeGateId==='gate-4'&&!![...document.querySelectorAll('[data-g6-calendar-event]')].find(
      item=>item.textContent.includes('Контроль Яндекс Директа')&&item.open)`);
    await evaluate("document.querySelector('[data-g5-direct-cycle-source]').click();true");
    await until("activeGateId==='gate-5'&&!!document.querySelector('[data-g5-direct-cycle]')");
    await uploadCycle([workbook('rsya','01.10.2026','07.10.2026',21,1,190)]);
    assert.match(await evaluate("document.querySelector('[data-g5-direct-iteration]')?.textContent"),/15 → 21.*Критерий выполнен/);
    assert.equal(await evaluate("document.querySelectorAll('[data-g5-direct-comparison] tbody tr').length"),8);
    await evaluate("document.querySelector('[data-g5-direct-complete]').click();true");
    const closing=await evaluate(`(()=>{const cycle=g5DirectCycles(state,'demo-adv')[0],task=state.gate7Journal.tasks.find(row=>row.id===${JSON.stringify(preControl.task)});
      return {id:cycle.id,after:cycle.actions[0].resultV1.after,taskStatus:task.status,history:task.directControlV1.history.length};})()`);
    assert.deepEqual(closing,{id:preControl.id,after:21,taskStatus:'ready',history:3});
    await uploadCycle([workbook('rsya','01.10.2026','07.10.2026',27,1,195)],true);
    assert.equal(await evaluate("g5DirectCycles(state,'demo-adv')[0].actions[0].resultV1.after"),21);
    await evaluate("guruNavigateToGate('gate-7');true");
    await until("!!document.querySelector('[data-g5-direct-report-cycle]')");
    assert.deepEqual(await evaluate(`g7ReportView(${productRun?"guruV194Product('demo-p1',state)":'null'},g7ReportObs()).events.filter(row=>row.ref===${JSON.stringify(preControl.id)})
      .map(row=>row.label).sort()`),['Выполнено изменение Директа','Принята рекомендация Директа','Проверен результат изменения Директа']);

    await evaluate("document.querySelector('"+(productRun?'[data-g5-direct-product=demo-p1][data-g5-direct-cycle-source]':'[data-g5-direct-report-cycle] [data-g5-direct-cycle-source]')+"').click();true");
    await until("activeGateId==='gate-5'&&!!document.querySelector('[data-g5-direct-next]')");
    if(productRun)assert.equal(await currentProduct(),'demo-p1');
    const nextCycle=await evaluate(`(async()=>{
      document.querySelector('[data-g5-direct-next]').click();
      document.querySelector('[data-g5-direct-ai]').click();await guruAiRunImprove();
      const panel=guruAiPanelState,review=g5EvalAiReview(panel);
      if(panel.error)return {error:panel.error};
      guruAiImprovementAccept([review.items[0].id]);guruAiPanelClose();
      const cycles=g5DirectCycles(state,'demo-adv');
      return {numbers:cycles.map(row=>row.number),source:cycles[1]?.actions[0].measurementV1.beforeMetrics.clicks,
        frozen:cycles[0].actions[0].resultV1.after};})()`);
    assert.deepEqual(nextCycle,{numbers:[1,2],source:27,frozen:21});
    const count=await evaluate("state.gate5.periodSnapshots.length");
    await evaluate(`(async()=>{localStorage.setItem(PROJECTS_STORAGE_KEY,JSON.stringify(projects));await saveState();return true;})()`);
    const token=await evaluate('window.__evalLoadToken');
    await page('Page.reload',{ignoreCache:true});
    await until(`window.__evalLoadToken!==${JSON.stringify(token)}&&typeof openProject==='function'&&_appBootstrapped&&!document.body.inert`);
    await evaluate("openProject('synthetic-evaluation');true");
    await until(`activeProjectId==='synthetic-evaluation'&&state.gate5?.periodSnapshots?.length===${count}`);
    await evaluate("activeGateId='gate-5';activeView='gate';renderGate();true");
    assert.equal(await evaluate(productRun?openProduct:openCompany),true);
    if(productRun)assert.equal(await currentProduct(),'demo-p1');
    assert.match(await evaluate("document.querySelector('[data-g5-direct-section=history]')?.textContent"),/15 → 21.*Критерий выполнен/);
    assert.deepEqual(await evaluate(`g5DirectCycles(state,'demo-adv').map(row=>[row.number,Boolean(row.completedAt)])`),[[1,true],[2,false]]);
    assert.equal(await evaluate("state.gate7Journal.tasks.filter(row=>row.directControlV1).length"),1);
    if(productRun){
      // A shared campaign uses the same canonical XLSX for both products.
      // Its unallocated rows must never populate either product or Passport.
      await evaluate(fs.readFileSync('/Users/vl/Developer/guru-platform/node_modules/xlsx/dist/xlsx.full.min.js','utf8'));
      const sharedFile=await evaluate(`(()=>{const book=XLSX.utils.book_new();
        const rows=[['Клиент: Тестовый проект (shared-account)'],['Отчёт: Отчёт по перфоманс-кампаниям'],
          ['Период: 01.11.2026 - 07.11.2026'],
          ['Атрибуция: Последний переход','НДС: без НДС','Фильтры отчёта: Вся кампания','Часовой пояс: Europe/Moscow','Цель: Лиды'],
          ['ID кампании','Кампания','Расход, ₽','Показы','Клики','Лиды','Product ID'],
          ['910000','Общая ЕПК',120,350,12,2,'demo-p1'],
          ['910000','Общая ЕПК',230,740,23,4,'demo-p2'],
          ['910000','Общая ЕПК',900,999,90,9,'']];
        XLSX.utils.book_append_sheet(book,XLSX.utils.aoa_to_sheet(rows),'Report');
        return ['shared.xlsx',XLSX.write(book,{type:'base64',bookType:'xlsx'})];})()`);
      assert.equal(await evaluate(openCompany),true);
      await evaluate(`(()=>{const filter=document.querySelector('[data-g5-direct-filter=campaignId]');
        filter.value='';filter.dispatchEvent(new Event('change',{bubbles:true}));return true;})()`);
      await uploadCycle([sharedFile]);
      const shared=await evaluate(`(()=>{const campaign=g5DirectCampaigns(state).find(row=>row.cabinetId==='910000');
        const read=id=>g5DirectReportingObservations(state,id).find(row=>row.campaign.id===campaign.id);
        const first=read('demo-p1'),second=read('demo-p2');
        const passport=guruPassportMetricModel('demo-p1',state,g7ReportObs()).rows.find(row=>row.key==='cost')?.current?.value;
        const report=g7ReportView(guruV194Product('demo-p1',state),g7ReportObs());
        const refs=g7ReportFactRefs(report.current);
        const source=refs.length&&g7ReportResolveSource(refs[0]);
        const original=state.gate5.yandexDirect.imports.find(row=>row.fileName==='shared.xlsx');
        const imported=report.events.find(row=>row.ref===original.id);
        const importSource=imported&&g7ReportResolveSource({kind:'import',id:imported.ref,productId:'demo-p1'});
        return {id:campaign.id,first:first?.metrics.spend,second:second?.metrics.spend,
          same:first?.snapshot.id===second?.snapshot.id,passport,report:report.current?.metrics.spend,source:source?.record?.spend,
          importScope:importSource?.target?.productId, noRowsInImportSource:!importSource?.record?.sourceRecords,
          canonical:g5DirectAvailable(state).find(row=>row.campaign.id===campaign.id)?.facts.spend};})()`);
      assert.deepEqual(shared,{id:shared.id,first:120,second:230,same:true,passport:120,report:120,source:120,importScope:'demo-p1',noRowsInImportSource:true,canonical:1250});
      await evaluate(`g5DirectOpenScope(${JSON.stringify(shared.id)},'demo-p1');true`);
      await until("document.querySelector('[data-g5-direct-workspace]')?.dataset.productId==='demo-p1'");
      const isolate=await evaluate(`(()=>{const context=g5DirectAiContext(state,g5DirectSelection(state,'demo-p1'));
        const raw=document.querySelector('[data-g5-direct-section=efficiency]').textContent;
        return {products:context.catalog.map(row=>row.id),rows:context.sources.flatMap(source=>source.direct.rows.map(row=>row.productId)),
          spend:context.sources[0]?.direct.facts.spend,unassignedNote:raw.includes('Нераспределённые показатели')};})()`);
      assert.deepEqual(isolate,{products:['demo-p1'],rows:['demo-p1'],spend:120,unassignedNote:true});
      const ids=await evaluate("state.gate5.yandexDirect.imports.map(row=>row.id)");
      await uploadCycle([sharedFile]);
      assert.deepEqual(await evaluate("state.gate5.yandexDirect.imports.map(row=>row.id)"),ids);
      const sharedGuard=await evaluate(`(()=>{const campaign=state.gate5.campaignRegistry.find(row=>row.id===${JSON.stringify(shared.id)});
        campaign.product_id='demo-p1'; // Later exports still prove a second product.
        campaign.directOptimizationCyclesV1=[{id:'shared-company-cycle',number:1,startedAt:'2026-10-01',latestBaselineDate:''}];
        state.gate5.iterations.push({id:'shared-company-action',campaignId:campaign.id,cycleId:'shared-company-cycle',product_id:'',
          changeType:'Общая гипотеза',status:'Запланировано',
          evaluationAction:{operation:'collect',object_kind:'campaign',object_id:'910000',context:{productId:''}}});
        state.gate5.links.push({id:'shared-legacy-finance',campaignId:campaign.id,date:'2026-11-07',orders:99,actualRevenue:99999});
        renderGate();
        const cycle=g5DirectCycles(state,campaign.id)[0],card=document.querySelector('[data-g5-direct-cycle=shared-company-cycle]');
        const finance=g8ProductDataV3(guruV194Product('demo-p1',state)).projected.links.some(row=>row.id==='shared-legacy-finance');
        cycle.actions[0].changedAt='2026-10-04T10:00:00Z';g5DirectSyncControl(cycle,g5DirectAvailable(state));
        const task=state.gate7Journal.tasks.find(row=>row.directControlV1?.cycleId===cycle.id);
        task.product_id='demo-p1'; // Legacy generated task predates evidence of shared scope.
        task.result='Ручная запись';const id=task.id;
        g5DirectSyncControl(cycle,g5DirectAvailable(state));
        const preserved=state.gate7Journal.tasks.some(row=>row.id===id&&row.result==='Ручная запись');
        return {allowed:g5DirectCanUseCycle(cycle,'demo-p1'),view:!!card,canStop:!!card?.querySelector('[data-g5-direct-stop]'),finance,
          taskOwner:task?.product_id,preserved};})()`);
      assert.deepEqual(sharedGuard,{allowed:false,view:true,canStop:false,finance:false,taskOwner:'',preserved:true});
      const productOnly=await evaluate(`(async()=>{guruAiRequest=async body=>{
        const src=body.project.sources[0];
        return {evaluation_profile:1,direct_profile:1,summary:'Раздельное измерение',findings:[],questions:[],
          actions:[{observation_id:src.id,campaign_id:'910000',object_kind:'campaign',object_id:'910000',
            operation:'test',what:'Проверить продуктовый срез',why:'Нужен повторный срез по ID продукта',
            evidence_quote:'"clicks":12',metric:'clicks',observed:'12',reasoning:'Только подтверждённая область продукта',
            value:'Продуктовый срез',check:'Сопоставить клики',review_after:'Полный период',success_direction:'observe'}]};};
        document.querySelector('[data-g5-direct-ai]').click();await guruAiRunImprove();
        const panel=guruAiPanelState,review=g5EvalAiReview(panel);
        if(panel.error)return {error:panel.error};
        guruAiImprovementAccept([review.items[0].id]);guruAiPanelClose();
        const cycle=g5DirectCycles(state,${JSON.stringify(shared.id)}).find(row=>row.productId==='demo-p1');
        return {scope:cycle.productId,actions:cycle.actions.length,spend:cycle.actions[0].measurementV1.beforeMetrics.spend};})()`);
      assert.deepEqual(productOnly,{scope:'demo-p1',actions:1,spend:120});
      await evaluate(`g5DirectOpenScope(${JSON.stringify(shared.id)},'demo-p2');true`);
      await until("document.querySelector('[data-g5-direct-workspace]')?.dataset.productId==='demo-p2'");
      assert.deepEqual(await evaluate("[...document.querySelectorAll('[data-g5-direct-cycle]')].map(row=>row.dataset.g5DirectCycle)"),['shared-company-cycle']);
      assert.equal(await evaluate("document.querySelectorAll('[data-g5-direct-done],[data-g5-direct-stop]').length"),0);
      console.log('PASS product shared-campaign browser: one XLSX across scopes, exact Passport/Gate 8 figures, independent product cycle, isolated AI');
    }
    assert.deepEqual(browserErrors,[]);
    console.log('PASS '+(productRun?'Direct product':'Direct company')+' cycle browser: Gate 0 goal form, linked Gate 3 budget, frozen forecast, actual XLSX, approval, creative activity, calendar task, Gate 8 history, frozen follow-up, next cycle, reload');
  }
  console.log('PASS working browser '+await evaluate('GURU_BUILD_INFO.version'));
 } else
 if(process.env.GURU_DIRECT_COMPANY_BROWSER){
  const companyShell='[data-gate-scope="company"] [data-g5-eval-platform="Яндекс"]';
  const openCompany=`(()=>{const shell=document.querySelector(${JSON.stringify(companyShell)});
    if(!shell.open)shell.querySelector(':scope > summary').click();
    const direct=document.querySelector(${JSON.stringify(directSelector)});
    if(!direct.parentElement.open||!document.querySelector('[data-g5-direct-workspace]'))direct.click();
    return !!document.querySelector('[data-g5-direct-files]');})()`;
  assert.equal(await evaluate(openCompany),true);
  assert.equal(await evaluate("document.querySelectorAll('[data-gate-scope=company] [data-g5-direct-files]').length"),1);
  assert.equal(await evaluate("document.querySelectorAll('[data-gate-scope=company] [data-g5-eval-import^=yandex_s]').length"),0);
  assert.equal(await evaluate("!!document.querySelector('[data-gate-scope=product] [data-g5-eval-import=yandex_search]')"),true);
  await evaluate(fs.readFileSync('/Users/vl/Developer/guru-platform/node_modules/xlsx/dist/xlsx.full.min.js','utf8'));
  const encodeWorkbook=rows=>{
   const wb=XLSX.utils.book_new();
   XLSX.utils.book_append_sheet(wb,XLSX.utils.aoa_to_sheet(rows),'Report');
   return XLSX.write(wb,{type:'base64',bookType:'xlsx'});
  };
  const upload=async files=>evaluate(`(()=>{const transfer=new DataTransfer();
    for(const [name,b64] of ${JSON.stringify(files)})transfer.items.add(new File([Uint8Array.from(atob(b64),c=>c.charCodeAt(0))],name));
    const input=document.querySelector('[data-g5-direct-files]');input.files=transfer.files;
    input.dispatchEvent(new Event('change',{bubbles:true}));return true;})()`);
  const query=encodeWorkbook(directQuerySheet),summary=encodeWorkbook(directSummarySheet);
  await upload([['check-query.xlsx',query],['bad.xlsx',btoa('not xlsx')]]);
  await until("document.querySelector('[data-g5-direct-preview] [role=alert]')?.innerText.includes('bad.xlsx')");
  assert.equal(await evaluate('state.gate5.periodSnapshots.length'),0);
  await upload([['check-query.xlsx',query],['check-summary.xlsx',summary]]);
  await until("document.querySelectorAll('[data-g5-direct-confirm] fieldset').length===2");
  const save=`(()=>{const form=document.querySelector('[data-g5-direct-confirm]');
    for(const field of form.querySelectorAll('input[name$=":timeZone"]'))field.value='Europe/Moscow';
    form.querySelector('input[type=checkbox][required]').checked=true;form.requestSubmit();return true;})()`;
  await evaluate(save);
  await until("state.gate5.periodSnapshots.length===2&&document.querySelector('[data-g5-direct-workspace]').innerText.includes('Детализация минус итог')");
  assert.match(await evaluate("document.querySelector('[data-g5-direct-workspace]').innerText"),/Сохранено 2/);
  assert.match(await evaluate("document.querySelector('[data-g5-direct-workspace]').innerText"),/Сводка кампаний/);
  await upload([['duplicate.xlsx',query]]);await until("!!document.querySelector('[data-g5-direct-confirm]')");
  await evaluate(save);
  await until("document.querySelector('[data-g5-direct-preview]').innerText.includes('Пропущено совпадающих 1')");
  assert.equal(await evaluate('state.gate5.periodSnapshots.length'),2);
  assert.match(await evaluate(`(()=>{const el=document.querySelector('[data-g5-eval-select=yandex_search][data-scope=product]');el.click();
    return document.querySelector('[data-g5-eval-tool=yandex_search][data-scope=product]').textContent;})()`),/подарок на заказ/);
  assert.equal(await evaluate(`document.querySelector('[data-g5-eval-tool=yandex_search][data-scope=product]').textContent.includes('182')`),false);
  assert.equal(await evaluate(openCompany),true);
  assert.equal(await evaluate(`(()=>{const field=document.querySelector('[data-g5-direct-link=queries]');
    field.value='https://direct.yandex.ru/registered-report';field.dispatchEvent(new Event('change',{bubbles:true}));
    const campaign=state.gate5.campaignRegistry.find(item=>item.id===g5DirectSelection().campaignId);
    return state.gate5.yandexDirect.reportLinksV1[campaign?.evaluation?.accountId||''].queries;})()`),'https://direct.yandex.ru/registered-report');

  const ai=await evaluate(`(async()=>{let request;
    guruAiRequest=async body=>{
      request=body;
      const source=body.project.sources.find(item=>item.direct.tool==='yandex_search');
      return {evaluation_profile:1,direct_profile:1,summary:'Проверить цель',findings:[],questions:[],
        actions:[{observation_id:source.id,campaign_id:'900001',object_kind:'campaign',object_id:'900001',
          operation:'test',what:'Проверить регистрацию конверсии',why:'Ноль конверсий в срезе',where:'Метрика',
          check:'Проверить цель одним тестовым действием',evidence_quote:'"clicks":10',metric:'clicks',observed:'10',
          value:'goal-tracking',priority:'medium',proof:'hypothesis',expected:'Подтверждена регистрация цели',review_after:'После теста'}]};
    };
    document.querySelector('[data-g5-direct-ai]').click();await guruAiRunImprove();
    const s=guruAiPanelState,review=g5EvalAiReview(s),keys=review.items.map(item=>item.id);
    guruAiImprovementAccept(keys);guruAiPanelClose();
    const entry=state.gate5.iterations.find(item=>item.evaluationAction?.operation==='test');
    renderGate();return {error:s.error,observations:!!request.project.observations,
      campaignIds:request.project.sources.map(item=>item.direct.campaignId),status:entry?.status};})()`);
  assert.deepEqual(ai,{error:'',observations:false,campaignIds:['900001','900001'],status:'Запланировано'});
  await evaluate("document.querySelector('[data-g5-direct-done]').click();true");
  assert.equal(await evaluate("state.gate5.iterations.find(item=>item.evaluationAction?.operation==='test').status"),'Выполнено');
  const persisted=await evaluate(`(async()=>{const id=activeProjectId;
    localStorage.setItem(PROJECTS_STORAGE_KEY,JSON.stringify(projects));
    await saveState();
    return id;})()`);
  assert.equal(persisted,'synthetic-evaluation');
  const token=await evaluate('window.__evalLoadToken');
  await page('Page.reload',{ignoreCache:true});
  await until(`window.__evalLoadToken!==${JSON.stringify(token)}&&typeof openProject==='function'&&_appBootstrapped&&!document.body.inert`);
  await evaluate(`openProject(${JSON.stringify(persisted)});true`);
  await until(`activeProjectId===${JSON.stringify(persisted)}&&state.gate5?.periodSnapshots?.length===2`);
  await evaluate("activeGateId='gate-5';activeView='gate';renderGate();true");
  assert.equal(await evaluate(openCompany),true);
  assert.match(await evaluate("document.querySelector('[data-g5-direct-workspace]').innerText"),/Сверить итог XLSX и детализацию/);
  assert.equal(await evaluate("document.querySelector('[data-g5-direct-link=queries]').value"),'https://direct.yandex.ru/registered-report');
  assert.deepEqual(browserErrors,[]);
  console.log('PASS Direct company browser: actual multi-XLSX reader, invalid batch, preview/save, repeat, report link and reopen in isolated profile');
  console.log('PASS working browser '+await evaluate('GURU_BUILD_INFO.version'));
  process.exitCode=0;
 } else {
 const capture=async name=>{
  const image=await page('Page.captureScreenshot',{format:'png',captureBeyondViewport:false});
  const path='/tmp/guru-gate-ux-'+name+'.png';
  fs.writeFileSync(path,Buffer.from(image.data,'base64'));
  return path;
 };
 const visualStyles=selector=>evaluate(`(()=>{
  const card=document.querySelector(${JSON.stringify(selector)});
  const row=card.querySelector('.g2vk-service-header');
  const get=(node,keys)=>Object.fromEntries(keys.map(key=>[key,getComputedStyle(node)[key]]));
  const head=card.querySelector(':scope > summary');
  return {card:get(card,['borderRadius','borderColor','backgroundColor']),head:get(head,['display','paddingTop','paddingLeft']),platform:get(head.querySelector('.g2sb-title'),['fontSize','fontWeight']),row:get(row,['display','paddingTop','minHeight']),title:get(row.querySelector('strong'),['fontSize','fontWeight'])};
 })()`);
 await evaluate(`(async()=>{
  const gate=state.gates.find(item=>item.id==='gate-2');
  ensureGate2Structure(gate);g2ServiceBlockEnsureCard(G2_SERVICE_BLOCK_CONFIGS.get('company-vk'));
  activeGateId='gate-2';renderGate();
  const card=document.querySelector('[data-g2sb-id="company-vk"]');
  for(let node=card;node;node=node.parentElement)if(node.matches('details'))node.open=true;
  await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
  card.scrollIntoView({block:'start'});
 })()`);
 const gate2Styles=await visualStyles('[data-g2sb-id="company-vk"]');
 const gate2Image=await capture('gate2');
 const rowStyles=selector=>evaluate(`(()=>{
  const row=document.querySelector(${JSON.stringify(selector)});
  const styles=(n,props)=>Object.fromEntries(props.map(key=>[key,getComputedStyle(n)[key]]));
  return {row:styles(row,['display','minHeight','paddingTop','alignItems']),
   title:styles(row.querySelector('strong'),['fontSize','lineHeight','fontWeight']),
   badge:styles(row.querySelector('.status-pill'),['fontSize','borderRadius','minHeight','paddingTop'])};
 })()`);
 const gate2Row=await rowStyles('[data-g2sb-id="company-vk"] .g2vk-service-header');
 await evaluate(`activeGateId='gate-5';renderGate();true`);
 const nativeKeys=['registry','setup','input','ad','bridge','finance','journal','compare','decision'];
 const inventory=await evaluate(String.raw`(()=>{
  const original=state,view=g5EvalView;
  try {
   state=structuredClone(original);
   const g5=state.gate5, product=${JSON.stringify(goat)};
   g5.ui.openBlocks=Object.fromEntries(${JSON.stringify(nativeKeys)}.map(key=>[key,true]));
   const campaign={id:'baseline-product',cabinetId:'911',name:'Контроль продукта',platform:'Яндекс Директ',type:'Поиск',product_id:product};
   g5.campaignRegistry=[campaign,{...campaign,id:'baseline-company',cabinetId:'912',name:'Контроль компании',product_id:''}];
   g5.reports.perf=g5.campaignRegistry.map(c=>({campaignId:c.cabinetId,campaignInternalId:c.id,campaignName:c.name,periodStart:'2026-10-01',periodEnd:'2026-10-31',impressions:100,clicks:30,spend:120,conversions:3}));
   g5.periodSnapshots=g5.campaignRegistry.flatMap(c=>['09','10'].map(month=>({id:c.id+'-'+month,campaignId:c.id,periodStart:'2026-'+month+'-01',periodEnd:'2026-'+month+'-30',spend:120,impressions:100,clicks:30,conversions:3,reportType:'perf'})));
   g5.links=g5.campaignRegistry.map(c=>({id:c.id+'-link',campaignId:c.id,periodStart:'2026-10-01',periodEnd:'2026-10-30',createdAt:'2026-10-31T12:00:00Z',adSpend:120,leads:3,orders:2,actualRevenue:720,margin:50}));
   g5.iterations=[{id:'baseline-journal',campaignId:campaign.id,before:'Сохранённое значение',after:'Новая редакция',changedAt:'2026-10-24',testDate:'2026-10-31'}];
   return Object.fromEntries(['company','product'].map(scope=>{
    state.ui.g5EvalToolView={scope,productId:scope==='product'?product:'',tool:'yandex_direct'};
    renderGate();
    const rows=[...els.contentArea.querySelectorAll('[data-gate5-open]')];
    const fields=node=>[...(node?.querySelectorAll('input, select, textarea, button, a')||[])].map(field=>({tag:field.tagName,value:field.value||'',text:field.textContent.replace(/\s+/g,' ').trim(),attrs:[...field.attributes].filter(a=>/^(data-g5|id$|type$|name$|href$|for$|min$|max$|step$)/.test(a.name)).map(a=>[a.name,a.value])}));
    const sections=rows.map(button=>{
     const body=button.nextElementSibling?.cloneNode(true), title=button.querySelector('.gate5-block-title'),status=button.querySelector('.status-pill');
     body?.querySelector('[data-g5-eval-registry-filters]')?.remove();
     body?.querySelector('[data-g5-yandex-file]')?.closest('.gate5-card')?.remove();
     return {key:button.dataset.gate5Open,title:title.dataset.guruBlockTitleOriginal||title.textContent,status:status.textContent,
      description:button.querySelector('.gate5-block-desc').textContent,
      text:body?.textContent.replace(/\s+/g,' ').trim(),
      controls:fields(body)};
    });
    const root=els.contentArea;
    const filters=root.querySelector('[data-g5-eval-registry-filters]')||root.querySelector('[data-g5-filter="campaignId"]')?.closest('.gate5-card');
    const importCard=root.querySelector('[data-g5-yandex-file]')?.closest('.gate5-card');
    return [scope,{sections,shared:[...fields(filters),...fields(importCard)]}];
   }));
  }finally{state=original;g5EvalView=view;renderGate();}
 })()`);
 const inventoryPath='/tmp/guru-gate4-native-inventory.json';
 if(process.env.GURU_EVALUATION_LEGACY_BASELINE){
  fs.writeFileSync(inventoryPath,JSON.stringify(inventory,null,2));
  await evaluate(`(async()=>{for(let node=document.querySelector('[data-gate5-open="registry"]');node;node=node.parentElement)if(node.matches('details'))node.open=true;await new Promise(resolve=>requestAnimationFrame(resolve));document.querySelector('[data-gate5-open="registry"]').scrollIntoView({block:'start'});})()`);
  console.log('BASELINE nine sections on both levels',await capture('gate4-native-before'), inventoryPath);
 }else{
 const baselineFile=process.env.GURU_EVALUATION_NATIVE_INVENTORY;
 if(baselineFile){
  const canonical=rows=>[...rows].sort((a,b)=>nativeKeys.indexOf(a.key)-nativeKeys.indexOf(b.key));
  const baseline=JSON.parse(fs.readFileSync(baselineFile,'utf8'));
  for(const scope of ['company','product']){
   assert.deepEqual(canonical(inventory[scope].sections),canonical(baseline[scope].sections),scope+' section field, action, status and result parity');
   const sortControls=fields=>fields.map(field=>JSON.stringify(field)).sort();
   assert.deepEqual(sortControls(inventory[scope].shared),sortControls(baseline[scope].shared),scope+' retained import and filter controls');
  }
  console.log('PASS section inventory against baseline: both levels');
 }
 // Real Chrome input exercises the native summary hit target, keyboard and file chooser.
 const mouseClick=async (selector,settle=120)=>{
  const query=JSON.stringify(selector);
  let point;
  for(let attempt=0;attempt<4;attempt++){
   await evaluate(`document.querySelector(${query}).scrollIntoView({block:'center',behavior:'instant'})`);
   await wait(settle);
   point=await evaluate(`(()=>{
    const node=document.querySelector(${query}),r=node.getBoundingClientRect();
    const y=r.top+r.height/2;
    for(const x of [r.left+Math.min(r.width/2,30),r.left+r.width/2,r.right-Math.min(r.width/2,30)])
      if(node.contains(document.elementFromPoint(x,y)))return {x,y,hit:true};
    return {hit:false,top:r.top,height:r.height,viewport:innerHeight};
   })()`);
   if(point.hit)break;
  }
  assert(point.hit,'visible click target: '+selector+' '+JSON.stringify(point));
  await Promise.all(['mousePressed','mouseReleased'].map(type=>page('Input.dispatchMouseEvent',{type,button:'left',clickCount:1,x:point.x,y:point.y})));
 };
 const companySearch='[data-g5-eval-tool="yandex_direct"][data-scope="company"]';
 const companyYandex='[data-gate-scope="company"] [data-g5-eval-platform="Яндекс"]';
 const directGroup='[data-gate-scope="product"] [data-g5-eval-family="yandex_direct"]';
 assert.deepEqual(await visualStyles(companyYandex),gate2Styles,'platform surface, service rows and title use Gate 2 styling');
 const hierarchy=await evaluate(`(()=>{
  const scope=kind=>document.querySelector('[data-gate-scope="'+kind+'"] [data-g5-eval-platform="Яндекс"]');
  return ['company','product'].map(kind=>{
   const card=scope(kind),family=card.querySelector('[data-g5-eval-family]'),direct=card.querySelector('[data-g5-eval-tool=yandex_direct]');
   return {
    categories:[...card.querySelectorAll(':scope > .g2sb-body > section')].map(node=>node.getAttribute('aria-label')),
    ads:(family||direct).closest('section').getAttribute('aria-label'),
    tools:[...(family?family.querySelectorAll('[data-g5-eval-tool]'):[direct])].map(node=>node.dataset.g5EvalTool),
    names:[...(family?family.querySelectorAll('[data-g5-eval-select] strong'):[direct.querySelector('summary strong')])].map(node=>node.textContent),
    realStatus:[...card.querySelectorAll('[data-g5-eval-select]')].every(node=>node.querySelector('.g2sb-status[data-status="pending"]')?.textContent==='Не загружено'&&node.querySelector('.g2u-purpose')?.textContent),
    progress:!!card.querySelector('progress')
   };
  });
 })()`);
 for(const [index,level] of hierarchy.entries()){
  assert.deepEqual(level.categories.slice(0,3),['Реклама','Органический поиск','Аналитика']);
  assert.equal(level.ads,'Реклама');
  assert.deepEqual(level.tools,index?['yandex_direct','yandex_search','yandex_rsya']:['yandex_direct']);
  assert.deepEqual(level.names,index?['Яндекс Директ · Оценка и оптимизация · Продукт/Услуга','Поиск','РСЯ']:['Яндекс Директ · Оценка и оптимизация · Компания']);
  assert.equal(level.realStatus,true);assert.equal(level.progress,false);
 }
 console.log('PASS Gate 2/4 visual parity: common computed card and summary styles, identical company/product hierarchy, real status badges; reference '+gate2Image);
 for(const selector of [companyYandex]){
  if(!await evaluate(`document.querySelector(${JSON.stringify(selector)}).open`))await mouseClick(selector+' > summary');
  await until(`document.querySelector(${JSON.stringify(selector)}).open`);
 }
 await evaluate(`(async()=>{const card=document.querySelector(${JSON.stringify(companyYandex)});await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));card.scrollIntoView({block:'start'});})()`);
 await capture('gate4-company');
 if(!await evaluate(`document.querySelector(${JSON.stringify(companySearch)}).open`))await mouseClick(companySearch+' > summary');
 const searchState=await evaluate(`(()=>{const tool=document.querySelector(${JSON.stringify(companySearch)});return {open:tool.open,preference:state.ui?.disclosureOpenV512?.[guruDisclosureKeyV512(tool)]??null,selected:g5EvalView?.tool,sections:tool.querySelectorAll(':scope > [data-g5-direct-workspace]').length};})()`);
 assert.equal(searchState.open,true,'Direct Search collapsed after click: '+JSON.stringify({...searchState,browserErrors}));
 assert.equal(searchState.sections,1,JSON.stringify(searchState));
 const press=async (key,code=key,windowsVirtualKeyCode=13)=>{
  await page('Input.dispatchKeyEvent',{type:'keyDown',key,code,windowsVirtualKeyCode,text:key==='Enter'?'\r':key});
  await page('Input.dispatchKeyEvent',{type:'keyUp',key,code,windowsVirtualKeyCode});
 };
 assert(await evaluate(`document.activeElement.matches(${JSON.stringify(companySearch+' > summary')})`),'focus follows rendered summary');
 await press(' ','Space',32);
 assert.equal(await evaluate(`document.querySelector(${JSON.stringify(companySearch)}).open`),false);
 assert(await evaluate(`document.activeElement.matches(${JSON.stringify(companySearch+' > summary')})`),'focus remains on the collapsed summary');
 await press('Enter');
 await until(`document.querySelector(${JSON.stringify(companySearch)}).open`);
 const group='[data-g5-eval-legacy-blocks]';
 const row=(name)=>group+' [data-gate5-open="'+name+'"]';
 const expanded=name=>evaluate(`document.querySelector(${JSON.stringify(row(name))}).parentElement.open`);
 const keys=()=>evaluate(`[...document.querySelectorAll(${JSON.stringify(group+' [data-gate5-open]')})].map(node=>node.dataset.gate5Open)`);
 assert.deepEqual(await keys(),nativeKeys,'company sections in canonical order');
 assert.deepEqual(await rowStyles(row('finance')),gate2Row,'the analytical row uses actual Gate 2 metrics');
 const visibleUpdate='[data-guru-safe-update]';
 const updateShown=()=>evaluate(`!![...document.querySelectorAll(${JSON.stringify(visibleUpdate)})].find(node=>node.getClientRects().length)`);
 const unnecessaryButton=await updateShown();
 await evaluate(`window.__gate4ParentBefore=document.querySelector(${JSON.stringify(companySearch)});`);
 await mouseClick(row('finance'));assert(await expanded('finance'));
 const replacedParent=await evaluate(`!window.__gate4ParentBefore.isConnected`);
 console.log('Interaction: update shown on current build='+unnecessaryButton+', section click replaced parent='+replacedParent);
 assert.deepEqual({unnecessaryButton,replacedParent},{unnecessaryButton:false,replacedParent:false});
 assert(await evaluate(`document.activeElement.matches(${JSON.stringify(row('finance'))})`));
 await press(' ','Space',32);assert.equal(await expanded('finance'),false);
 await press('Enter');assert(await expanded('finance'));
 const exerciseNativeRows=async scope=>{
  const owner=scope==='company'?companySearch:productSearch;
  const getOpen=()=>evaluate(`[...document.querySelectorAll(${JSON.stringify(group+' > details')})].map(detail=>detail.open)`);
  await evaluate(`window.__gate4ParentBefore=document.querySelector(${JSON.stringify(owner)});`);
  const defaults=await getOpen();
  for(const [i,name] of nativeKeys.entries()){
   if(defaults[i])await mouseClick(row(name),45);
   for(const open of [true,false,true]){
    await mouseClick(row(name),45);
    assert.deepEqual(await getOpen(),defaults.map((value,index)=>index===i?open:value),scope+' '+name+' '+open);
    assert(await evaluate(`window.__gate4ParentBefore.isConnected&&window.__gate4ParentBefore.open`),scope+' own disclosure leaves instrument open');
   }
   if(!defaults[i])await mouseClick(row(name),45);
  }
  console.log('PASS actual pointer open–close–open across all nine native sections: '+scope);
 };
 await exerciseNativeRows('company');
 const fastRedraw=await evaluate(`(()=>{const header=document.querySelector(${JSON.stringify(row('ad'))});header.click();renderGate();return document.querySelector(${JSON.stringify(row('ad'))}).parentElement.open;})()`);
 assert.equal(fastRedraw,true,'a same-task redraw preserves a native toggle before its asynchronous event');
 await mouseClick(row('ad'));
 await mouseClick(row('registry'));assert.equal(await expanded('registry'),false);
 await evaluate(`renderGate();document.querySelector(${JSON.stringify(group)}).scrollIntoView({block:'start'});`);
 assert(await expanded('finance'));
 await capture('gate4-native-company');
 const productYandex='[data-gate-scope="product"] [data-g5-eval-platform="Яндекс"]';
 const productSearch='[data-g5-eval-tool="yandex_search"][data-scope="product"]';
 for(const sel of [productYandex,productYandex+' [data-g5-eval-family]'])
  if(!await evaluate(`document.querySelector(${JSON.stringify(sel)}).open`))await mouseClick(sel+' > summary');
 await mouseClick(productSearch+' > summary');
 assert.deepEqual(await keys(),nativeKeys,'product sections in canonical order');
 await exerciseNativeRows('product');
 assert.equal(await expanded('finance'),false,'opening company finance does not open product finance');
 assert(await expanded('input'));
 await mouseClick(row('input'));assert.equal(await expanded('input'),false);
 assert(await evaluate(`!document.querySelector(${JSON.stringify(row('input'))}).parentElement.open&&document.querySelectorAll('[data-g5-yandex-file]').length===1`));
 await page('Emulation.setDeviceMetricsOverride',{width:760,height:900,deviceScaleFactor:1,mobile:false});
 await evaluate(`document.querySelector(${JSON.stringify(group)}).scrollIntoView({block:'start'});`);
 const narrow=await evaluate(`(()=>{const box=document.querySelector(${JSON.stringify(group)});return [...box.querySelectorAll('summary[data-gate5-open]')].every(node=>{const r=node.getBoundingClientRect();return r.width>0&&r.right<=innerWidth&&node.scrollWidth<=node.clientWidth+1;});})()`);
 assert(narrow,'narrow view keeps every disclosure row within the viewport');
 await capture('gate4-native-product-narrow');
 await page('Emulation.setDeviceMetricsOverride',{width:1440,height:1000,deviceScaleFactor:1,mobile:false});
 await mouseClick(companySearch+' > summary');
 assert(await expanded('finance'));assert(await expanded('input'),'product import disclosure did not change company');
 console.log('PASS 0–8 layout at both levels: Gate 2 row metrics, pointer, Space/Enter, rerender, independent scopes, narrow viewport');
 await mouseClick(productSearch+' > summary');
 const guide=productSearch+' [data-g5-eval-export-guide]';
 await mouseClick(guide+' > summary');
 await until(`document.querySelector(${JSON.stringify(guide+' [data-g5-eval-export-report]')})`);
 const report=guide+' [data-g5-eval-export-report="queries"]';
 await mouseClick(report+' > summary');
 for(const [index,label] of ['Что сделать (инструкция)','Где нажать / Как проверить (инструкция)','Сверка (инструкция)'].entries()){
  const section=report+' .g5-eval-instructions > details:nth-child('+(index+1)+')';
  await mouseClick(section+' > summary');
  assert(await evaluate(`(()=>{const d=document.querySelector(${JSON.stringify(section)});return d.open&&d.querySelector('summary').textContent===${JSON.stringify(label)}&&d.innerText.length>${label.length};})()`),label);
 }
 await page('Page.setInterceptFileChooserDialog',{enabled:true});
 await mouseClick(productSearch+' [data-g5-eval-import]');
 for(let i=0;!chooser&&i<30;i++)await wait(100);
 assert(chooser?.backendNodeId,'real import click opened the native file chooser');
 assert(await evaluate(`document.querySelector(${JSON.stringify(productSearch+' [data-g5-yandex-file]')})!==null`));
 // One real mouse path per existing platform and scope. All tool guides
 // are separately checked below by the existing comprehensive suite.
 const platforms=await evaluate(`[...document.querySelectorAll('[data-g5-eval-platform]')].map(p=>({platform:p.dataset.g5EvalPlatform,scope:p.closest('[data-gate-scope]').dataset.gateScope,tool:p.querySelector('[data-g5-eval-tool]').dataset.g5EvalTool}))`);
 for(const {platform,scope,tool} of platforms){
  const group='[data-gate-scope='+JSON.stringify(scope)+'] [data-g5-eval-platform='+JSON.stringify(platform)+']';
  const target=group+' [data-g5-eval-tool='+JSON.stringify(tool)+']';
  for(const parent of platform==='Яндекс'&&scope==='product'?[group,group+' [data-g5-eval-family="yandex_direct"]']:[group])
   if(!await evaluate(`document.querySelector(${JSON.stringify(parent)}).open`))await mouseClick(parent+' > summary');
  if(!await evaluate(`document.querySelector(${JSON.stringify(target)}).open`))await mouseClick(target+' > summary');
  assert(await evaluate(`(()=>{const d=document.querySelector(${JSON.stringify(target)});return d.open&&!!d.querySelector('[data-g5-eval-import-status]')&&
      (d.querySelector('[data-g5-direct-files]')||['sources','facts','plan','compare','ai'].every(key=>d.querySelector(':scope > [data-g5-eval-function="'+key+'"]'))&&
        !d.querySelector(':scope > [data-g5-eval-function="recommend"]')&&d.querySelector('[data-g5-eval-import]'));})()`),scope+' '+platform);
 }
 const legacyNavigation=await evaluate(`(()=>{
  const prefs=state.ui.disclosureOpenV512;
  const platform=()=>document.querySelector(${JSON.stringify(productYandex)});
  const group=()=>document.querySelector(${JSON.stringify(directGroup)});
  const platformKey=guruDisclosureKeyV512(platform());
  const oldPlatformKey=platformKey.replace('.g5-eval-platform.g2vk-block:', '.g5-eval-platform:');
  const oldKey=oldPlatformKey+'/div.g2sb-body:0/details.:0';
  const key=guruDisclosureKeyV512(group());
  delete prefs[key];delete prefs[platformKey];prefs[oldKey]=true;prefs[oldPlatformKey]=true;
  renderGate();const restored=group().open&&platform().open;
  prefs[key]=false;prefs[platformKey]=false;renderGate();const closed=!group().open&&!platform().open;
  delete prefs[oldKey];delete prefs[oldPlatformKey];
  return {restored,closed};
 })()`);
 assert.deepEqual(legacyNavigation,{restored:true,closed:true});
 console.log('PASS disclosure input: direct pointer, Space close, Enter reopen, three readable instructions, file chooser, '+platforms.length+' real platform/scope paths');
 const upload=async(name,data,binary=false)=>{await evaluate(`(()=>{window.__lastAlert='';const input=document.querySelector('[data-g5-yandex-file]');const data=${binary?`Uint8Array.from(atob(${JSON.stringify(data)}),c=>c.charCodeAt(0))`:JSON.stringify(data)};const transfer=new DataTransfer();transfer.items.add(new File([data],${JSON.stringify(name)}));input.files=transfer.files;input.dispatchEvent(new Event('change',{bubbles:true}));return true;})()`);await until(`!!g5YandexPendingImport||!!window.__lastAlert`);assert.equal(await evaluate(`!!g5YandexPendingImport`),true,await evaluate('window.__lastAlert'));};
 const statusUi=async(scope,tool)=>evaluate(`(()=>{const owner=document.querySelector('[data-g5-eval-tool="'+${JSON.stringify(tool)}+'"][data-scope="'+${JSON.stringify(scope)}+'"]'),n=owner.querySelector(':scope > summary [data-g5-eval-import-status]');return {loaded:n.dataset.loaded,date:n.querySelector('time')?.dateTime||'',text:n.textContent,inSummary:n.closest('summary').parentElement===owner};})()`);
 assert.equal(await evaluate(`!!document.querySelector('.g5-evaluation > [data-g5-eval-import-host]')||els.contentArea.innerText.includes('Универсальный импорт отчётов')`),false);
 assert.equal((await statusUi('product','yandex_search')).loaded,'false');assert.equal((await statusUi('company','yandex_direct')).inSummary,true);
 const confirm=async(mode='skip')=>{await evaluate(`(async()=>{const box=document.querySelector('[data-g5-eval-meta="confirmed"]');box.checked=true;box.dispatchEvent(new Event('input',{bubbles:true}));document.querySelector('[data-g5-duplicate-mode]').value=${JSON.stringify(mode)};await new Promise(r=>setTimeout(r,30));document.querySelector('[data-g5-yandex-confirm]').click();return true;})()`);await until(`!g5YandexPendingImport&&!document.querySelector('[data-g5-yandex-confirm]')`);};

 const guidePresence=await evaluate(`(()=>{const before=(()=>{const copy=structuredClone(state);copy.ui||={};delete copy.ui.disclosureOpenV512;for(const k of ['updatedAt','_guruTabId','_guruDurableMutationAt'])delete copy[k];return JSON.stringify(copy);})();const entries=[...document.querySelectorAll('[data-g5-eval-import]')];const adjacent=entries.every(b=>b.previousElementSibling?.matches('[data-g5-eval-export-guide]')&&b.previousElementSibling.dataset.g5EvalExportGuide===b.dataset.g5EvalImport);document.querySelectorAll('[data-g5-eval-export-guide]').forEach(d=>d.open=true);return{entries:entries.length,guides:document.querySelectorAll('[data-g5-eval-export-guide]').length,adjacent,bad:entries.filter(b=>!b.previousElementSibling?.matches('[data-g5-eval-export-guide]')).slice(0,3).map(b=>({tool:b.dataset.g5EvalImport,parent:b.parentElement.outerHTML.slice(0,1800),previous:b.previousElementSibling?.outerHTML.slice(0,300)})),before};})()`);assert(guidePresence.entries>30);assert.equal(guidePresence.guides,guidePresence.entries);assert.equal(guidePresence.adjacent,true,JSON.stringify(guidePresence.bad));await until(`[...document.querySelectorAll('[data-g5-eval-export-body]')].every(b=>b.children.length>0)`);
 const disclosures=await evaluate(`(()=>{const guides=[...document.querySelectorAll('[data-g5-eval-export-guide]')];return{unchanged:${JSON.stringify(guidePresence.before)}===(()=>{const copy=structuredClone(state);copy.ui||={};delete copy.ui.disclosureOpenV512;for(const k of ['updatedAt','_guruTabId','_guruDurableMutationAt'])delete copy[k];return JSON.stringify(copy);})(),scopes:[...new Set(guides.map(g=>g.dataset.scope))],complete:guides.every(g=>{const reports=[...g.querySelectorAll('[data-g5-eval-export-report]')];return reports.length&&reports.every(r=>r.querySelectorAll('.g5-eval-instructions > details').length===3&&r.textContent.includes('Готово:'));}),https:[...document.querySelectorAll('[data-g5-eval-export-body] a')].every(a=>new URL(a.href).protocol==='https:')};})()`);assert.equal(disclosures.unchanged,true,'only existing disclosure preferences may change while opening help');assert.equal(disclosures.complete,true);assert.equal(disclosures.https,true);assert(disclosures.scopes.includes('company')&&disclosures.scopes.includes('product'));
 await evaluate(`(()=>{const d=document.querySelector('[data-g5-eval-export-guide="yandex_direct"][data-scope="product"]');d.querySelector(':scope > summary').click();return true})()`);assert.equal(await evaluate(`document.querySelector('[data-g5-eval-export-guide="yandex_direct"][data-scope="product"]').open`),false);await evaluate(`document.querySelector('[data-g5-eval-export-guide="yandex_direct"][data-scope="product"] > summary').click();true`);await until(`document.querySelector('[data-g5-eval-export-guide="yandex_direct"][data-scope="product"]').open`);
 const unsupportedCount=await evaluate('state.gate5.periodSnapshots.length');await evaluate(`(()=>{window.__lastAlert='';const input=document.querySelector('[data-g5-yandex-file]'),transfer=new DataTransfer();transfer.items.add(new File(['%PDF-1.4 synthetic unsupported'], 'unsupported.pdf',{type:'application/pdf'}));input.files=transfer.files;input.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);await until('!!window.__lastAlert');assert.equal(await evaluate('g5YandexPendingImport===null&&state.gate5.periodSnapshots.length==='+unsupportedCount),true);await evaluate("window.__lastAlert='';true");
 console.log('PASS export guide browser: guide immediately before every contextual import on both levels; all tool profiles hydrate read-only with three sections; real disclosure open/close; HTTPS references; unsupported PDF rejected without a fact snapshot');
 await evaluate(`document.querySelector('[data-g5-eval-import="vk_ads"][data-scope="company"]').click();true`);await upload('wrong-source.csv',csv);
 await evaluate(`(()=>{const box=document.querySelector('[data-g5-eval-meta="confirmed"]');box.checked=true;box.dispatchEvent(new Event('input',{bubbles:true}));document.querySelector('[data-g5-yandex-confirm]').click();return true;})()`);
 assert.equal((await statusUi('company','vk_ads')).loaded,'false','failed confirmation is not a successful import');assert.equal((await statusUi('product','yandex_search')).loaded,'false');assert.equal(await evaluate('state.gate5.periodSnapshots.length'),0);await evaluate(`document.querySelector('[data-g5-yandex-cancel]').click();true`);

 await evaluate(`document.querySelector('[data-g5-eval-import="yandex_search"][data-scope="product"]').click();true`);
 assert.equal(await evaluate(`document.querySelector('[data-g5-yandex-file]').closest('[data-g5-eval-tool]')?.dataset.g5EvalTool`),'yandex_search');
 await upload('synthetic.csv',csv);assert.equal((await statusUi('product','yandex_search')).loaded,'false','preview is not import success');assert.equal(await evaluate('g5EvalIssues(g5YandexPendingImport).length'),1);await confirm();
 const firstDate=await evaluate('state.gate5.yandexDirect.imports.find(d=>d.evaluation).importedAt');assert.equal((await statusUi('product','yandex_search')).date,firstDate);assert.equal((await statusUi('company','yandex_direct')).loaded,'true');assert.equal((await statusUi('product','yandex_rsya')).loaded,'false');
 assert.equal(await evaluate('state.gate5.periodSnapshots.length'),1);assert.equal(await evaluate('g5EvalObservations(state,'+JSON.stringify(goat)+').length'),1);
 assert.equal(await evaluate(`document.querySelectorAll('[data-gate-scope="company"] [data-g5-eval-platform="Яндекс"]').length`),1,await evaluate(`JSON.stringify({activeGateId,root:document.querySelector('.g5-evaluation')?.outerHTML.slice(0,1500),alert:window.__lastAlert,text:els.contentArea.innerText.slice(0,1000)})`));
 assert.equal(await evaluate(`document.querySelectorAll('[data-gate-scope="product"] [data-g5-eval-platform="Яндекс"]').length`),1);
 await upload('renamed.csv',csv);await confirm();assert.equal((await statusUi('product','yandex_search')).date,firstDate);assert.equal(await evaluate('state.gate5.periodSnapshots.length'),1);
 const changed=csv.replace(';500;2',';600;2');await upload('changed.csv',changed);await confirm('update');assert.equal(await evaluate('state.gate5.periodSnapshots[0].spend'),600);assert.equal(await evaluate('state.gate5.yandexDirect.imports.find(x=>x.previousData)?.previousData.snapshots[0].spend'),500);
 // Existing native file reader receives an actual XLSX File using its preinstalled dependency.
 await evaluate(fs.readFileSync('/Users/vl/Developer/guru-platform/node_modules/xlsx/dist/xlsx.full.min.js','utf8'));
 const wb2=XLSX.utils.book_new();XLSX.utils.book_append_sheet(wb2,XLSX.utils.aoa_to_sheet(otherTable),'Report');const xlsx2=XLSX.write(wb2,{type:'buffer',bookType:'xlsx'});
 await evaluate(`document.querySelector('[data-g5-eval-import="google_search"][data-scope="company"]').click();true`);
 await upload('synthetic.xlsx',xlsx2.toString('base64'),true);await confirm();assert.equal(await evaluate('g5EvalObservations(state,'+JSON.stringify(other)+')[0].currency'),'USD');
 assert.equal((await statusUi('company','google_search')).loaded,'true');assert.equal((await statusUi('product','google_search')).loaded,'false','other product never contributes');
 await evaluate(`document.querySelector('[data-g5-eval-import="yandex_search"][data-scope="product"]').click();true`);
 await upload('synthetic.tsv',table.map(r=>r.join('\t')).join('\n'));await confirm();await upload('synthetic.txt',csv);await confirm();assert.equal(await evaluate('state.gate5.periodSnapshots.length'),2);
 // Preview validation does not assign the selected product or mutate a campaign.
 const invalid=structuredClone(table);invalid[1][12]='oops';await upload('invalid.csv',invalid.map(r=>r.join(';')).join('\n'));assert.equal(await evaluate(`g5EvalIssues(g5YandexPendingImport).some(s=>s.includes('Строка'))`),true);await evaluate(`document.querySelector('[data-g5-yandex-cancel]').click();true`);
 await evaluate(`document.querySelector('[data-g5-eval-select="yandex_direct"][data-scope="product"]').click();true`);
 const statusBeforeSave=await statusUi('product','yandex_search');
 const ai=await evaluate(`(async()=>{let calls=0;guruAiRequest=async body=>{calls++;window.__aiBody=body;if(calls===1)throw Error('synthetic timeout');if(calls===2)return{evaluation_profile:1,summary:'Нужно уточнение',findings:[],questions:[{question:'Оплачены ли заказы?',why:'Для CAC'}],actions:[]};return{evaluation_profile:1,summary:'Проверка кампании',findings:[{text:'Гипотеза требует проверки',source_ids:[body.project.sources[0].id]}],questions:[],actions:[0,1,2].map(n=>({observation_id:body.project.sources[0].id,evidence_quote:'600',what:'Проверить кампанию123456 · '+n,why:'Гипотеза по отчёту',where:'Сверить кампанию по ID',check:'Период и расход600 совпадают'}))};};document.querySelector('[data-g5-eval-ai="product"]').click();await guruAiRunImprove();const retry=!!guruAiPanelState.error;await guruAiRunImprove();const pending=!!document.querySelector('[data-guru-ai-pending-answer]');const answer=document.querySelector('[data-guru-ai-pending-answer]');answer.value='Неизвестно';answer.dispatchEvent(new Event('input',{bubbles:true}));await guruAiContinue();const review=g5EvalAiReview(guruAiPanelState),instructions=document.querySelectorAll('#guruAiPanel .g5-eval-instructions details').length,keys=review.items.map(i=>i.id),sentUnknown=window.__aiBody.project.answers.some(a=>a.answer==='Неизвестно');document.querySelector('[data-guru-ai-improve-accept="'+keys[0]+'"]').click();document.querySelector('[data-guru-ai-improve-reject="'+keys[1]+'"]').click();document.querySelector('[data-g5-eval-defer="'+keys[2]+'"]').click();return{retry,pending,sentUnknown,calls,instructions,decisions:review.items.map(i=>i.decision),iterations:state.gate5.iterations.filter(i=>i.evaluationAction).length,domain:window.__aiBody.domain,mode:window.__aiBody.mode,otherContext:window.__aiBody.project.observations.some(o=>o.productId===${JSON.stringify(other)})};})()`);
 assert.deepEqual(ai.decisions,['accepted','rejected','deferred'],JSON.stringify(ai));assert.equal(ai.instructions,9);assert.equal(ai.retry,true);assert.equal(ai.pending,true);assert.equal(ai.sentUnknown,true);assert.equal(ai.otherContext,false);assert.equal(ai.iterations,1);assert.equal(ai.domain,'gate4_optimization');assert.equal(ai.mode,'gate0_improve');
 const stale=await evaluate(`(async()=>{await guruAiRunImprove();const review=g5EvalAiReview(guruAiPanelState),key=review.items[0].id;state.gate5.periodSnapshots[0].spend=601;guruAiImprovementAccept([key]);const blocked=!review.items[0].decision&&!!guruAiPanelState.error;state.gate5.periodSnapshots[0].spend=600;guruAiPanelClose();return blocked;})()`);assert.equal(stale,true);
 const bridge=await evaluate(`(()=>{const original=state;state=structuredClone(original);try{const product= guruV194Product(${JSON.stringify(goat)},state),otherProduct=guruV194Product(${JSON.stringify(other)},state);const usd=g8ProductDataV3(otherProduct).projected.periodSnapshots.length;const generic=g8ProductDataV3(product).projected.periodSnapshots.length;const snapshot=state.gate5.periodSnapshots.find(s=>s.evaluation.tool==='yandex_search'),campaign=state.gate5.campaignRegistry.find(c=>c.id===snapshot.campaignId);snapshot.evaluation.conversionKind='lead';state.gate5.links.push({id:'unpaid-test',campaignId:campaign.id,periodStart:snapshot.periodStart,periodEnd:snapshot.periodEnd,orders:5,actualRevenue:1000,evaluation:{...snapshot.evaluation,salesDefinition:'orders'}});const projected=g8ProductDataV3(product),rows=g8ObservationsV3(product,{...projected,campaign,campaignId:campaign.id});const oldForecast={product_id:product.id,campaignId:campaign.id,forecastPeriod:{start:snapshot.periodStart,end:snapshot.periodEnd},createdAt:'2026-09-01T00:00:00Z',metric:'leads',result:{value:3}};snapshot.periodEnd='2026-10-07';const partial=g8SnapshotActualV3(oldForecast).available;Object.assign(oldForecast,{currency:'RUB',timeZone:'Europe/Moscow',metricDefinition:'Conversions'});const confirmedPartial=g8SnapshotActualV3(oldForecast).available;snapshot.periodEnd='2026-10-31';snapshot.reportType='query';const legacy={...snapshot,id:'legacy-perf',reportType:'perf',evaluation:undefined,spend:1,leads:99,conversions:99};state.gate5.periodSnapshots.push(legacy);const nativeMixed=g5EvalPreviousG8Actual(oldForecast).available,mixed=g8SnapshotActualV3(oldForecast).available;state.gate5.periodSnapshots.pop();snapshot.reportType='perf';return{nativeMixed,mixed,usd,generic,partial,confirmedPartial,rows:rows.length,spend:rows[0]?.spend.value,leads:rows[0]?.leads.value,paid:rows[0]?.sales.valid,legacy:g8LatestGate5Periods().filter(r=>r.campaignId===campaign.id).length,history:g8SnapshotActualV3({product_id:product.id,campaignId:campaign.id,forecastPeriod:{start:snapshot.periodStart,end:snapshot.periodEnd},createdAt:'2026-09-01T00:00:00Z',metric:'leads',result:{value:3}}).available};}finally{state=original;}})()`);
 assert.deepEqual(bridge,{nativeMixed:true,mixed:false,usd:0,generic:0,partial:false,confirmedPartial:false,rows:1,spend:600,leads:2,paid:false,legacy:0,history:false},JSON.stringify(bridge));
 const saved=await evaluate(`(async()=>{await saveState();return {id:activeProjectId,view:JSON.stringify(state.ui.g5EvalToolView),g5:JSON.stringify(state.gate5),gate0:JSON.stringify(state.project.gate0ScopedValuesV194),gate5:JSON.stringify(state.gate3_5a),gate6:JSON.stringify(state.gate8Forecast)};})()`);
 const loadToken=await evaluate('window.__evalLoadToken');await page('Page.reload',{ignoreCache:true});await until(`window.__evalLoadToken!==${JSON.stringify(loadToken)}&&typeof openProject==='function'&&document.readyState==='complete'&&_appBootstrapped&&!document.body.inert`);await evaluate(`openProject(${JSON.stringify(saved.id)});true`);await until(`activeProjectId===${JSON.stringify(saved.id)}&&!!state`);
 const reopened=await evaluate(`(()=>{activeView='gate';activeGateId='gate-5';renderGate();return {manual:state.gate5.manual,spend:state.gate5.periodSnapshots.find(x=>x.evaluation?.tool==='yandex_search')?.spend,decisions:state.gate5.optimizationV1.reviews[${JSON.stringify(goat+'::yandex_direct')}].items.map(i=>i.decision),iterations:state.gate5.iterations.filter(i=>i.evaluationAction).length,blocks:document.querySelectorAll('[data-gate5-open]').length,gate0:JSON.stringify(state.project.gate0ScopedValuesV194),gate5:JSON.stringify(state.gate3_5a),gate6:JSON.stringify(state.gate8Forecast)};})()`);
 assert.equal((await statusUi('product','yandex_search')).date,statusBeforeSave.date);assert.equal((await statusUi('product','google_search')).loaded,'false');
 assert.equal(await evaluate('JSON.stringify(g5EvalView)'),saved.view);
 assert(await evaluate(`document.querySelector('[data-g5-eval-tool="yandex_direct"][data-scope="product"]').open`),'selected instrument reopens from durable preference');
 assert.equal(reopened.manual,'preserved');assert.equal(reopened.spend,600);assert.equal(reopened.iterations,1);assert.equal(reopened.blocks,9);assert.equal(await expanded('input'),false,'product disclosure was restored from storage');assert.equal(reopened.gate0,saved.gate0);assert.equal(reopened.gate5,saved.gate5);assert.equal(reopened.gate6,saved.gate6);

 const legacyBrowser=await evaluate(`(()=>{const original=state;try{state=structuredClone(original);state.gate5={...gate5BlankState(),...${JSON.stringify(legacy.gate5)}};state.gate5.campaignRegistry=[{id:'old-browser',cabinetId:'777777',platform:'Яндекс Директ',product_id:${JSON.stringify(goat)}}];state.gate5.periodSnapshots=[{id:'old-browser-snapshot',campaignId:'old-browser',importId:'old-import',reportType:'search_placement',periodStart:'2024-01-01',periodEnd:'2024-01-31',spend:0}];state.gate5.yandexDirect.imports[0].type='search_placement';renderGate();const node=document.querySelector('[data-g5-eval-tool="yandex_search"][data-scope="product"] > summary [data-g5-eval-import-status]');return {loaded:node.dataset.loaded,date:node.querySelector('time')?.dateTime,rsya:document.querySelector('[data-g5-eval-tool="yandex_rsya"][data-scope="product"] [data-g5-eval-import-status]').dataset.loaded};}finally{state=original;renderGate();}})()`);assert.deepEqual(legacyBrowser,{loaded:'true',date:'2024-02-02T10:11:12Z',rsya:'false'});
 const rawLegacyBrowser=await evaluate(`(()=>{const original=state;try{state=structuredClone(original);state.gate5={...gate5BlankState(),...${JSON.stringify(rawLegacy.gate5)}};renderGate();const owner=document.querySelector('[data-g5-eval-tool="yandex_direct"][data-scope="product"] > summary [data-g5-eval-import-status]');return {loaded:owner.dataset.loaded,date:owner.querySelector('time')?.dateTime,company:document.querySelector('[data-g5-eval-tool="yandex_direct"][data-scope="company"] [data-g5-eval-import-status] time')?.dateTime};}finally{state=original;renderGate();}})()`);assert.deepEqual(rawLegacyBrowser,{loaded:'true',date:'2024-02-02T10:11:12Z',company:'2024-02-03T10:11:12Z'});
 console.log('PASS individual import status browser: contextual engine inside tool, summary status/date on both levels, preview/cancel/error isolation, duplicate date, foreign product exclusion, save/reopen and legacy import without migration');
 const navigation=await evaluate(`(()=>{const data=()=>{const copy=structuredClone(state);delete copy.ui?.g5EvalToolView;delete copy.ui?.disclosureOpenV512;return JSON.stringify(copy);};const before=data();const platforms=scope=>[...document.querySelectorAll('[data-gate-scope="'+scope+'"] [data-g5-eval-platform]')].map(n=>n.dataset.g5EvalPlatform);const company=platforms('company'),product=platforms('product');document.querySelector('[data-g5-eval-select="vk_ads"][data-scope="company"]').click();const native=[...document.querySelectorAll('[data-gate5-open]')].map(n=>[n.dataset.gate5Open,n.closest('[data-g5-eval-function]')?.dataset.g5EvalFunction]);return {company,product,native,unchanged:before===data(),view:g5EvalView};})()`);
 for(const platform of ['Яндекс','Google','ВКонтакте','Meta','Telegram','Email-рассылка','Сайт и контент']){assert(navigation.company.includes(platform));assert(navigation.product.includes(platform));}assert.equal(navigation.native.length,9);assert.equal(navigation.unchanged,true);assert.deepEqual(navigation.native.map(([id])=>id),nativeKeys);assert(navigation.native.every(([,slot])=>slot==='sources'));
 await evaluate(`document.querySelector('[data-g5-eval-select="yandex_search"][data-scope="product"]').click();document.querySelector('[data-g5-eval-import="yandex_search"][data-scope="product"]').click();true`);
 const contextRows=structuredClone(table);contextRows[0].push('Search query','Ad group ID','Ad ID','Campaign type');contextRows[1].push('needle-browser','group-browser','ad-browser','ЕПК');contextRows[1][1]='epk-browser';contextRows[1][4]='context-account';
 await upload('context-query.csv',contextRows.map(r=>r.join(';')).join('\n').replaceAll('\\n','\n'));
 const entry=await evaluate(`({tool:g5YandexPendingImport.entryContext.tool,product:g5YandexPendingImport.entryContext.productId,issues:g5EvalIssues(g5YandexPendingImport).length})`);assert.equal(entry.tool,'yandex_search');assert.equal(entry.product,goat);assert.equal(entry.issues,1);await confirm();
 const contextFact=await evaluate(`(()=>{const c=state.gate5.campaignRegistry.find(c=>c.cabinetId==='epk-browser');state.gate4Production.campaigns['context-plan']={product:${JSON.stringify(goat)},periodStart:'2026-10-01',periodEnd:'2026-10-31',currency:'RUB',timeZone:'Europe/Moscow',conversionDefinition:'Conversions',spend:400};renderGate();const select=document.querySelector('[data-g5-eval-plan="'+c.id+'"]');select.value='context-plan';select.dispatchEvent(new Event('change',{bubbles:true}));document.querySelector('[data-g5-eval-tool="yandex_search"][data-scope="product"] [data-g5-eval-function="facts"] details summary')?.click();return {functions:[...document.querySelector('[data-g5-eval-tool="yandex_search"][data-scope="product"]').querySelectorAll(':scope > [data-g5-eval-function]')].map(n=>n.dataset.g5EvalFunction),context:g5EvalToolContext(state,${JSON.stringify(goat)},'yandex_search'),detail:els.contentArea.textContent.includes('needle-browser'),view:g5EvalView};})()`);
 assert.deepEqual(contextFact.functions,['sources','facts','plan','compare','ai']);assert.equal(contextFact.detail,true,JSON.stringify(contextFact));assert(contextFact.context.observations.some(o=>o.plan.comparable));assert(contextFact.context.observations.some(o=>o.sourceRows.some(r=>r.query==='needle-browser')));
 await evaluate(`guruAiRequest=async body=>{window.__toolAiBody=body;const source=body.project.sources.find(s=>s.text.includes('needle-browser'));return {evaluation_profile:1,summary:'Запрос needle-browser',findings:[],questions:[],actions:[{observation_id:source.id,evidence_quote:'needle-browser',what:'Проверить запрос needle-browser, группу group-browser, объявление ad-browser',why:'Проверка фактической строки',where:'Мастер отчётов',check:'Сверить кампанию epk-browser и тот же период'}]};};document.querySelector('[data-g5-eval-tool="yandex_search"][data-scope="product"] [data-g5-eval-ai]').click();true`);
 const toolAi=await evaluate(`(async()=>{await guruAiRunImprove();const r=g5EvalAiReview(guruAiPanelState);return {error:guruAiPanelState.error,tool:window.__toolAiBody.project.tool.id,observations:window.__toolAiBody.project.observations.map(o=>o.tool),sourceRows:window.__toolAiBody.project.sources.some(s=>s.text.includes('needle-browser')),instructions:document.querySelectorAll('#guruAiPanel .g5-eval-instructions details').length,action:r.items[0].action.what};})()`);assert.equal(toolAi.error,'');assert.equal(toolAi.tool,'yandex_search');assert(toolAi.observations.every(t=>t==='yandex_search'));assert.equal(toolAi.sourceRows,true);assert.equal(toolAi.instructions,3);assert(toolAi.action.includes('group-browser'));assert.equal(await evaluate('guruAiPanelClose();renderGate();!document.querySelector("#guruAiPanel")&&guruAiPanelState===null'),true);

 const guidedContext=await evaluate(`(()=>{const prior=structuredClone(state.gate5.ui.filters),campaign=state.gate5.campaignRegistry.find(c=>c.cabinetId==='epk-browser');state.gate5.ui.filters={...prior,campaignId:campaign.id,periodFrom:'2026-10-01',periodTo:'2026-10-31',periodRange:'2026-10-01|2026-10-31'};renderGate();const html=g5EvalExportGuideBody('yandex_search','product',${JSON.stringify(goat)});document.querySelector('[data-g5-eval-import="yandex_search"][data-scope="product"]').click();const entry=structuredClone(g5EvalEntry);state.gate5.ui.filters=prior;renderGate();return{entry,html};})()`);assert.equal(guidedContext.entry.campaignExternalId,'epk-browser');assert.equal(guidedContext.entry.periodStart,'2026-10-01');assert.equal(guidedContext.entry.scope,'product');assert(guidedContext.html.includes('epk-browser')&&guidedContext.html.includes('2026-10-31'));
 // A native file can reuse an already confirmed product relation without GURU IDs in its export.
 const nativeKnown=structuredClone(contextRows);nativeKnown[1][3]='';await upload('native-known-product.csv',nativeKnown.map(r=>r.join(';')).join('\n'));
 const knownPreview=await evaluate(`({product:g5YandexPendingImport.evaluationV1.productId,confirmed:g5YandexPendingImport.evaluationV1.confirmed,fromRegistry:g5YandexPendingImport.contextAttribution,scope:g5YandexPendingImport.evaluationV1.scope})`);assert.deepEqual(knownPreview,{product:goat,confirmed:false,fromRegistry:true,scope:'product'});await evaluate(`document.querySelector('[data-g5-yandex-cancel]').click();true`);
 // Wrong-platform reports remain pending; editing the select cannot silently relabel their source.
 await evaluate(`document.querySelector('[data-g5-eval-import="yandex_search"][data-scope="product"]').click();true`);await upload('wrong-platform.csv',otherTable.map(r=>r.join(';')).join('\n').replaceAll('\\n','\n'));const wrong=await evaluate(`({issues:g5EvalIssues(g5YandexPendingImport),tool:g5YandexPendingImport.evaluationV1.tool,count:state.gate5.campaignRegistry.length})`);assert(wrong.issues.some(x=>x.includes('не соответствует выбранному инструменту')));assert.equal(wrong.tool,'google_search');await evaluate(`document.querySelector('[data-g5-yandex-cancel]').click();true`);
 // Placement report for the same EPK keeps the ID and a separate, non-additive detail path.
 await evaluate(`document.querySelector('[data-g5-eval-import="yandex_rsya"][data-scope="product"]').click();true`);const placement=structuredClone(contextRows);placement[0][14]='Placement';placement[1][14]='synthetic.example';placement[1][5]='yandex_rsya';placement[1][12]='200';await upload('context-placement.csv',placement.map(r=>r.join(';')).join('\n').replaceAll('\\n','\n'));await confirm();const sharedId=await evaluate(`({native:document.querySelectorAll('[data-g5-eval-tool="yandex_rsya"][data-scope="product"] [data-gate5-open]').length,periods:[...document.querySelectorAll('[data-g5-filter="periodRange"] option')].map(o=>o.value),count:state.gate5.campaignRegistry.filter(c=>c.cabinetId==='epk-browser').length,spend:g5EvalObservations(state,${JSON.stringify(goat)}).filter(o=>o.campaign.cabinetId==='epk-browser').reduce((n,o)=>n+o.metrics.spend,0),row:g5EvalToolContext(state,${JSON.stringify(goat)},'yandex_rsya').observations.find(o=>o.campaign.cabinetId==='epk-browser').sourceRows[0].conditionName})`);assert.equal(sharedId.native,9);assert(sharedId.periods.includes('2026-10-01|2026-10-31'));assert.equal(sharedId.count,1);assert.equal(sharedId.spend,700);assert.equal(sharedId.row,'synthetic.example');
 await evaluate(`document.querySelector('[data-g5-eval-import="yandex_organic"][data-scope="product"]').click();true`);const seoRows=[['Tool','Account ID','Page','Product ID','Period start','Period end','Currency','Time zone','Search query','Impressions','Clicks','CTR','Position'],['yandex_organic','webmaster','https://synthetic.test/page',goat,'2026-10-01','2026-10-31','RUB','Europe/Moscow','needle-seo',100,10,10,3.5]];await upload('context-seo.csv',seoRows.map(r=>r.join(';')).join('\n').replaceAll('\\n','\n'));await confirm();const seoUi=await evaluate(`(()=>{const c=g5EvalToolContext(state,${JSON.stringify(goat)},'yandex_organic');return {position:c.observations[0].sourceRows[0].position,traffic:c.tool.traffic,doc:g5EvalDocKey(c.tool.id),paid:c.observations[0].metrics.spend};})()`);assert.equal(seoUi.position,3.5);assert.equal(seoUi.traffic,'organic');assert.equal(seoUi.doc,'yandex_seo');assert.equal(seoUi.paid,null);
 console.log('PASS tool browser path: both-level catalogs, all nine native blocks in scoped sections, context upload → query facts → linked plan/comparison → scoped AI mock → three instructions; wrong-platform pending, shared EPK Search/RSYA ID, organic position/CTR');

 await evaluate(`document.querySelector('[data-g5-eval-select="yandex_search"][data-scope="product"]').click();document.querySelector('[data-g5-eval-export-guide="yandex_search"][data-scope="product"]').open=true;true`);await until(`document.querySelector('[data-g5-eval-export-guide="yandex_search"][data-scope="product"] [data-g5-eval-export-body]').children.length>0`);await evaluate(`(()=>{const guide=document.querySelector('[data-g5-eval-export-guide="yandex_search"][data-scope="product"]'),report=guide.querySelector('[data-g5-eval-export-report="queries"]');for(let parent=guide.parentElement;parent;parent=parent.parentElement)if(parent.matches('details'))parent.open=true;report.open=true;report.querySelectorAll('.g5-eval-instructions > details').forEach(d=>d.open=true);guide.scrollIntoView();return true})()`);
 await evaluate(`(()=>{g5EvalEntry=g5EvalExportContext('yandex_search','product',${JSON.stringify(goat)});renderGate();const owner=document.querySelector('[data-g5-eval-tool="yandex_search"][data-scope="product"]');owner.querySelector('[data-g5-eval-export-guide]').open=false;for(let p=owner;p;p=p.parentElement)if(p.matches('details'))p.open=true;owner.scrollIntoView();return true;})()`);
 await evaluate(`(async()=>{await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));document.querySelector('[data-g5-eval-tool="yandex_search"][data-scope="product"] > summary').scrollIntoView({block:'start'});return true;})()`);
 assert.equal(await evaluate(`document.querySelector('[data-g5-eval-tool="yandex_search"][data-scope="product"] > summary').getBoundingClientRect().height>0`),true);
 const screenshotPath=await capture('gate4-product');
 console.log('PASS evaluation browser: fresh BrowserContext, native CSV/XLSX upload/preview/confirm, rename repeat/update/error/history, company/product and currency isolation, shared AI questions/retry/accept/reject/defer/stale mock, native save/reopen, nine legacy controls and Gate0/5/6 unchanged; screenshot '+screenshotPath);
 // The live server provides the current document. Only the newer version
 // notice and the storage failure are injected in this fresh BrowserContext.
 assert.equal(await updateShown(),false);
 const offer=await evaluate(`(async()=>{
  const response=await fetch('/__build-id',{headers:{'X-GURU-Bundle-Startup':'1'}});
  const old=(await response.text()).trim();
  window.__evalUpdateBuild=old.replace(/[a-f0-9]{12}$/,v=>v==='123456789abc'?'abcdef123456':'123456789abc');
  window.dispatchEvent(new Event('focus'));
  return {old,joined:response.headers.get('X-GURU-Apply-Mode'),token:window.__evalLoadToken,id:activeProjectId};
 })()`);
 assert.equal(offer.joined,'files-only');assert.equal(offer.old,await evaluate('GURU_BUILD_INFO.version'));
 const updateButton='[data-guru-safe-update]';
 const selectedUpdate=`[...document.querySelectorAll(${JSON.stringify(updateButton)})].find(node=>node.getClientRects().length)`;
 const displayedUpdate=await evaluate(`(async()=>{for(let i=0;i<30;i++){const b=(${selectedUpdate});if(b)return !!b.parentElement.querySelector('[role="status"]');await new Promise(r=>setTimeout(r,100));}return false})()`);
 assert(displayedUpdate,'new version displays a contextual update action');
 await evaluate(`(()=>{
  const project=activeProjectId,commit=guruWorkspaceIdbWriteV1;
  window.__testSaveMode='pending';
  if(_saveTimer){clearTimeout(_saveTimer);_saveTimer=null;}
  guruFlushUiPreferenceSave();
  guruWorkspaceIdbMode.add(project);
  state.gate5.updateProof='latest browser edit';_guruTabDirty=true;
  guruWorkspaceIdbWriteV1=(id,contents)=>{
   if(id!==project||window.__testSaveMode==='working')return commit(id,contents);
   if(window.__testSaveMode==='failed')return Promise.reject(new Error('synthetic write error'));
   return new Promise((resolve,reject)=>{window.__rejectUpdateWrite=()=>reject(new Error('synthetic write error'));});
  };
  (${selectedUpdate}).setAttribute('data-eval-visible-update','');
 })()`);
 await mouseClick('[data-eval-visible-update]');
 await until(`typeof window.__rejectUpdateWrite==='function'&&(${selectedUpdate})?.disabled`);
 assert.equal(await evaluate('window.__evalLoadToken'),offer.token,'uncompleted write must keep existing document');
 await evaluate(`window.__testSaveMode='failed';window.__rejectUpdateWrite();true`);
 await until(`(${selectedUpdate})?.parentElement.querySelector('[role="status"]').textContent.includes('Сохранение не подтверждено')`);
 assert.equal(await evaluate('window.__evalLoadToken'),offer.token,'failed write must keep existing document');
 assert.equal(await evaluate(`(${selectedUpdate}).disabled`),false);
 await evaluate(`window.__testSaveMode='working';true`);
 await mouseClick('[data-eval-visible-update]');
 await until(`window.__evalLoadToken!==${JSON.stringify(offer.token)}&&typeof _appBootstrapped!=='undefined'&&_appBootstrapped&&!document.body.inert`);
 const latest=await evaluate(`(async()=>{const key=${JSON.stringify(offer.id)};const raw=(await guruWorkspaceIdbReadV1(key))?.serialized||localStorage.getItem(WORKSPACE_STORAGE_PREFIX+key);return raw&&JSON.parse(raw).gate5.updateProof;})()`);
 assert.equal(latest,'latest browser edit');assert.equal(await updateShown(),false);
 console.log('PASS contextual update in browser: same build hidden, new build offered, actual pending and rejected IndexedDB write retained document, explicit retry persisted latest edit and reloaded');
 console.log('PASS working browser '+await evaluate('GURU_BUILD_INFO.version'));
 }
 }
}catch(error){console.error(error);throw error;}finally{
 if(testSessionId){
  await call('Runtime.evaluate',{expression:`(async()=>{if(typeof state!=='undefined'&&state){await saveState();await guruFlushUiPreferenceSave();showLauncher();}})()`,awaitPromise:true},testSessionId).catch(()=>{});
  await call('Runtime.evaluate',{expression:"setTimeout(()=>location.assign('about:blank'),0)"},testSessionId).catch(()=>{});
  await new Promise(resolve=>setTimeout(resolve,300));
 }
 await call('Target.disposeBrowserContext',{browserContextId}).catch(()=>{});socket.close();
}

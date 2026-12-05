// Webmaster 3.1–3.3 full coverage: paged official lists, matching, statuses. Synthetic only.
// Optional read-only live check of the working server: GURU_WEBMASTER_COVERAGE_LIVE=1 (k-apple.ru).
import assert from 'node:assert/strict';
import vm from 'node:vm';
import {readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
const require=createRequire(import.meta.url),{createService}=require('../yandex-webmaster.cjs');
const root='https://shop.example/',project={projectId:'coverage-test',target:root};

async function serverTests(){
  const run=async({count,pageError,eventsError,summaryError,dup=true})=>{
    const calls=[],now=Date.now(),record={projectId:project.projectId,target:root,state:'connected',clientId:'a'.repeat(32),connectionId:'c1',userId:7,hostId:'https:shop.example:443',verifiedAt:now,tokens:{access:'A',refresh:'R',expiresAt:now+3600000}};
    const vault={get:async k=>k.endsWith(':application')?{clientId:'a'.repeat(32)}:record,set:async()=>{throw Error('no writes expected')},remove:async()=>{}};
    const request=async url=>{const u=new URL(url);calls.push(u.pathname.replace(/^.*\/hosts\/[^/]+/,'')+u.search);
      const off=Number(u.searchParams.get('offset')),lim=Number(u.searchParams.get('limit'));
      let data;
      if(u.pathname.endsWith('/in-search/samples')){if(pageError&&off===100)return Response.json({error_code:'TOO_MANY'},{status:429});
        data={count,samples:Array.from({length:Math.max(0,Math.min(lim,count-off))},(_,i)=>({url:root+'p'+((off+i)%(dup?count-5:count)),title:'t'}))};}
      else if(u.pathname.endsWith('/events/samples')){if(eventsError)return Response.json({},{status:500});
        data={count:3,samples:[{url:root+'gone',event:'APPEARED_IN_SEARCH',event_date:'2026-11-01T00:00:00Z'},{url:root+'gone',event:'REMOVED_FROM_SEARCH',event_date:'2026-11-10T00:00:00Z',excluded_url_status:'NO_INDEX'},{url:'https://other.example/x',event:'REMOVED_FROM_SEARCH',event_date:'2026-11-10T00:00:00Z',excluded_url_status:'OTHER'}]};}
      else if(u.pathname.endsWith('/summary')){if(summaryError)return Response.json({},{status:500});data={sqi:10,searchable_pages_count:count,excluded_pages_count:1,site_problems:{FATAL:0,CRITICAL:1}};}
      else if(u.pathname.endsWith('/important-urls'))data={urls:[{url:root,search_status:{searchable:true,title:'h',last_access:'x'},indexing_status:{status:'HTTP_2XX',http_code:200}},{url:root+'gone',search_status:{searchable:false,excluded_url_status:'NO_INDEX',title:'g',last_access:'2026-11-20T00:00:00Z'},indexing_status:{status:'HTTP_2XX',http_code:200}}]};
      else data={indicators:{TOTAL_SHOWS:[{date:'2026-11-17',value:3}],AVG_SHOW_POSITION:[{date:'2026-11-17',value:8}]}};
      return Response.json(data);};
    const report=await createService({vault,request}).data(project);return {report,calls};
  };
  let {report,calls}=await run({count:250});
  const s31=report.steps.s31,offsets=calls.filter(c=>c.startsWith('/search-urls/in-search/samples')).map(c=>new URLSearchParams(c.split('?')[1]).get('offset'));
  assert.deepEqual(offsets,['0','100','200'],'all pages of >100 URLs are read with limit/offset');
  assert.equal(s31.status,'data');assert.equal(s31.count,250);assert.equal(s31.fetched,250);assert.equal(s31.complete,true);assert.equal(s31.values.length,245,'duplicates removed');assert.equal(new Set(s31.values).size,s31.values.length);
  assert.deepEqual({searchable:s31.summary.searchable,excluded:s31.summary.excluded},{searchable:250,excluded:1});
  assert.equal(s31.events.items.length,1,'foreign host dropped, latest event per URL');assert.equal(s31.events.items[0].event,'REMOVED_FROM_SEARCH');assert.equal(s31.events.items[0].status,'NO_INDEX');
  assert.equal(report.steps.s32.values[1].excludedStatus,'NO_INDEX');assert.equal(report.steps.s32.values[1].lastAccess,'2026-11-20T00:00:00Z');assert.equal(report.steps.s33.status,'data');
  ({report,calls}=await run({count:1500,dup:false}));
  assert.equal(calls.filter(c=>c.startsWith('/search-urls/in-search/samples')).length,10,'bounded by safety limit');assert.equal(report.steps.s31.complete,false);assert.equal(report.steps.s31.partialError,'limit_reached');assert.equal(report.steps.s31.values.length,1000);
  ({report}=await run({count:250,pageError:true}));
  assert.equal(report.steps.s31.status,'data');assert.equal(report.steps.s31.complete,false,'a failed later page never claims a full list');assert.equal(report.steps.s31.partialError,'rate_limit');assert.equal(report.steps.s31.values.length,100);
  ({report}=await run({count:20,eventsError:true,summaryError:true}));
  assert.equal(report.steps.s31.status,'data');assert.equal(report.steps.s31.complete,true);assert.equal(report.steps.s31.events,null);assert.equal(report.steps.s31.eventsError,'api_unavailable');assert.equal(report.steps.s31.summary,null);
  ({report}=await run({count:0}));assert.equal(report.steps.s31.status,'no_statistics');
  console.log('PASS server paged in-search (0/100/200, >100, limit 1000, partial page error), dedupe, summary, latest exclusion events, important-url reasons; no vault writes');
}

function uiTests(){
  const source=readFileSync('gate2-webmaster-unified.js','utf8'),now=new Date().toISOString(),reviews={},platform=[],techPages=[];let sitemap=[];
  const ui={info:{status:'connected',userId:7,hostId:'h',clientId:'a'.repeat(32),connectionId:'c1'}};
  const relations={p1:['c1'],p2:['c1','c2']};
  const workspace={project:{id:'coverage-test',catalogItemsV189:[{id:'p1',name:'Товар 1'},{id:'p2',name:'Товар 2'}]},gates:[{id:'gate-0',cards:[{megaMarketing:{platformV2:{relationsV1:{categoryIdsByProduct:relations}}}}]},{id:'gate-1',cards:[{id:'card-25',pageRows:[{id:'hub'},{id:'b1'}]}]}]};
  const c={state:workspace,structuredClone,queueMicrotask,URL,Date,Map,Set,Array,JSON,Number,String,Object,Math,WeakMap,G2WM_CONFIG:{},
    g2ServiceBlockApplicability:()=> 'required',g2wmReviews:()=>reviews,g2wmOauthUi:()=>ui,g2AutoSiteTarget:()=>root,g2wmFingerprint:()=> 'fp',g2wmAutomaticStepStatus:()=>'',
    g2wmPriorityHydrate(){},g2wmVisibilityHydrate(){},g2wmLaunchHydrate(){},g2wmSearchCanComplete:()=>false,g2wmPriorityCanComplete:()=>false,g2wmVisibilityCanComplete:()=>false,g2wmLaunchCanComplete:()=>false,
    g2wmSearchHasProgress:()=>false,g2wmPriorityHasProgress:()=>false,g2wmVisibilityHasProgress:()=>false,g2wmLaunchHasProgress:()=>false,g2wmRecord:()=>({}),g2wmManualAvailable:()=>true,
    g2wmDiagnosticInputs:()=>({entries:platform}),g2wmPageObservation:()=>({projectId:'coverage-test',checkedAt:now,pages:techPages}),g2wmSitemapObservation:()=>({sitemap:{locations:sitemap,excludedPublications:[]}}),
    g2wmDiagnosticSettings:()=>JSON.stringify([platform,techPages,sitemap]),g2wmDiagnosticCurrent:()=>true,g2wPlatform:()=> 'tilda',escapeHtml:v=>String(v).replace(/[&<>"]/g,ch=>'&#'+ch.charCodeAt(0)+';'),escapeAttr:v=>String(v).replace(/"/g,'&quot;')};
  vm.createContext(c);
  const cut=(a,b)=>vm.runInContext(source.slice(source.indexOf(a),source.indexOf(b)),c);
  cut('function g2wmShortInstruction(','function g2wmPageSourceDiagnosis(');cut('// History keeps facts','function g2wmManualAvailable(');cut('const G2WM_EXCLUSION_REASONS','function g2wmActionOutcome(');cut('function g2wmOauthFact(','function g2wmOauthDataHtml(');cut('function g2wmStepStatus(','function g2wmAggregate(');
  const obs=(id,extra)=>({...ui.info,status:'data',checkedAt:now,projectId:'coverage-test',target:root,fingerprint:'fp',...extra});
  // Project: home, 3 categories, contacts; drafts/service; sitemap adds a product, a 404 and a canonical duplicate.
  // Existing GURU links: fixed pages and blog article → company; product page → product; categories → products by Platform relations; landing → unassigned.
  platform.push({url:root,name:'Главная',group:'fixed',id:'home',sources:[{type:'passport'}]},{url:root+'cat-a',name:'A',group:'categories',id:'c1'},{url:root+'cat-b/',name:'B',group:'categories',id:'c2'},{url:root+'cat-c',name:'C',group:'categories',id:'c3'},{url:root+'contacts',name:'Контакты',group:'fixed',id:'contacts'},
    {url:root+'thankyou',name:'Спасибо',group:'fixed',id:'thank_you',indexable:false},{url:root+'draft',name:'Черновик',group:'products',id:'p-draft',excludedReason:'draft'},{url:root+'product-1',name:'Товар 1',group:'products',id:'p1'},
    {url:root+'blog/post',name:'Статья',group:'custom',id:'audit:b1'},{url:root+'landing',name:'Лендинг',group:'custom',id:'audit:l1'});
  sitemap=[{url:root+'product-1'},{url:root+'old-product'},{url:root+'cat-a?utm=1'}];
  const ok=(url,extra={})=>({input:url,url,code:200,result:'passed',issues:[],facts:{canonicals:[url]},...extra});
  techPages.push(ok(root),ok(root+'cat-a'),ok(root+'cat-b/'),ok(root+'cat-c'),ok(root+'contacts'),ok(root+'product-1'),{input:root+'old-product',url:root+'old-product',code:404,result:'failed',issues:[{code:'http_error',message:'404'}]},ok(root+'cat-a?utm=1',{facts:{canonicals:[root+'cat-a']}}));
  // Complete list: home, cat-a, cat-b (trailing slash differs), product-1, plus an address GURU does not know.
  reviews.s31={apiObservationV1:obs('s31',{values:[root,root+'cat-a',root+'cat-b',root+'product-1',root+'unknown-page',root+'blog/post',root+'landing'],count:7,fetched:7,complete:true,summary:{searchable:5,excluded:2},events:{items:[{url:root+'cat-c',event:'REMOVED_FROM_SEARCH',status:'LOW_QUALITY',date:now}],complete:true}})};
  let m=c.g2wmCoverage();
  assert.deepEqual({...m.counts},{known:12,total:8,techOk:6,techChecked:6,inSearch:6,excluded:1,unknown:0,absent:1,action:2,yandex:8});
  assert.equal(m.all.find(p=>p.key==='shop.example/old-product').reason.startsWith('Удалена'),true,'404 is separated, not required in search');
  assert.match(m.all.find(p=>p.key==='shop.example/cat-a?utm=1').reason,/Canonical/,'canonical duplicate is not required');
  assert.equal(m.all.find(p=>p.key==='shop.example/thankyou').intended,false);assert.equal(m.all.find(p=>p.key==='shop.example/draft').intended,false);
  const cat=m.intended.find(p=>p.key==='shop.example/cat-c');assert.equal(cat.search,'excluded');assert.equal(cat.reasonCode,'LOW_QUALITY');assert.match(cat.action,/Tilda → проект → нужная страница/);assert.match(cat.action,/Переобход страниц/);
  const contacts=m.intended.find(p=>p.key==='shop.example/contacts');assert.equal(contacts.search,'absent');assert.match(contacts.action,/Мониторинг важных страниц/);
  assert.deepEqual([...m.extra],['shop.example/unknown-page']);
  // Scopes: one cached model, filtered views; a shared category URL is one page linked to both products and counted once for the site.
  const view=k=>c.g2wmScopeView(c.g2wmCoverage(),k),keys=v=>[...v.intended.map(p=>p.key)].sort();
  assert.equal(c.g2wmCoverage(),c.g2wmCoverage(),'switching scope reuses the same model, no recalculation or request');
  assert.deepEqual(keys(view('company')),['shop.example/','shop.example/blog/post','shop.example/contacts']);
  assert.deepEqual(keys(view({productId:'p1'})),['shop.example/cat-a','shop.example/product-1']);
  assert.deepEqual(keys(view({productId:'p2'})),['shop.example/cat-a','shop.example/cat-b']);
  assert.deepEqual(keys(view('unassigned')),['shop.example/cat-c','shop.example/landing']);
  assert.deepEqual([...m.intended.find(p=>p.key==='shop.example/cat-a').productIds].sort(),['p1','p2']);
  assert.equal(view('company').counts.total+new Set(m.intended.filter(p=>!p.company&&p.productIds.length).map(p=>p.key)).size+view('unassigned').counts.total,m.counts.total,'site total = company + unique product pages + unassigned');
  assert.equal(c.g2wmStepStatus('s31'),'needs_check','unassigned LOW_QUALITY page does not affect company; contacts has no confirmation');
  // Verdict 3.1: «Не готово», the affected URL and one concrete action.
  {const v=c.g2wmApiVerdict('s31');assert.equal(v.ready,false);assert.match(v.result,/^В поиске Яндекса 2 из 3 корпоративных страниц/);assert.deepEqual([...v.items.map(i=>i.url)],[root+'contacts']);assert.match(v.action,/^Отправьте эти страницы на переобход: Яндекс Вебмастер → Индексирование → Переобход страниц/);}
  assert.equal(c.g2wmProductAutoStatus('p1'),'ready');assert.equal(c.g2wmProductAutoStatus('p2'),'ready');assert.equal(c.g2wmProductAutoStatus('p-unknown'),'');
  // Product problem stays in its product: link category c3 to p2 → p2 problem, p1 and company unchanged; no page lost.
  relations.p2=['c1','c2','c3'];m=c.g2wmCoverage();assert.equal(m.counts.known,12);assert.equal(c.g2wmProductAutoStatus('p2'),'problem');assert.equal(c.g2wmProductAutoStatus('p1'),'ready');assert.equal(c.g2wmStepStatus('s31'),'needs_check');
  assert.deepEqual(keys(view('unassigned')),['shop.example/landing']);const ph=c.g2wmProductCoverageHtml('p2');assert(ph.includes('Индексация страниц продукта')&&ph.includes('cat-c')&&!ph.includes('contacts'));
  relations.p2=['c1','c2'];m=c.g2wmCoverage();
  // Product block status: automatic from current site data; manual "no" and valid manual review keep priority.
  const ypSrc=readFileSync('gate2-yandex-product.js','utf8');Object.assign(c,{g2ypApplicable:()=>true,g2ypRecord:()=>({reviews:yp}),g2ypFingerprint:()=> 'f',g2ypPrerequisites:()=>false});const yp={};
  vm.runInContext(ypSrc.slice(ypSrc.indexOf('function g2ypStepStatus('),ypSrc.indexOf('function g2ypStatus(')),c);
  assert.equal(c.g2ypStepStatus('product-yandex-webmaster','indexing','p1',workspace,{indexing:{},url:root+'product-1'}),'ready');
  assert.notEqual(c.g2ypStepStatus('product-yandex-webmaster','indexing','p2',workspace,{indexing:{},url:''}),'ready','no own product URL: a category alone is not ready');
  assert.equal(c.g2ypStepStatus('product-yandex-webmaster','indexing','p1',workspace,{indexing:{landingIndexed:'no'}}),'problem','user value kept');
  yp['product-yandex-webmaster:indexing']={result:'failed',fingerprint:'f'};assert.equal(c.g2ypStepStatus('product-yandex-webmaster','indexing','p1',workspace,{indexing:{},url:root+'product-1'}),'problem');delete yp['product-yandex-webmaster:indexing'];
  const html=c.g2wmCoverageHtml();for(const t of ['Компания · корпоративные страницы','Всего страниц для индексации','Подтверждено в поиске','Исключено с известной причиной','Нет подтверждения присутствия','Требует действий: 1','Технически доступны','Нет в поиске Яндекса: 1','Не распределено: 2','Весь сайт · общая сводка','Редиректы страниц (Code 301)'])assert(html.includes(t),t);
  const companyPart=html.slice(0,html.indexOf('data-g2wm-unassigned'));assert(!companyPart.includes('product-1')&&!companyPart.includes('cat-c'),'company view shows only company pages');
  assert(html.includes('получен полностью'));assert(html.includes('адресов — 1'));assert(!/<script/i.test(html));
  // Independence: 3.2 monitoring that confirms contacts does not change 3.1; only 3.1's own list does.
  reviews.s32={apiObservationV1:obs('s32',{values:[{url:root,searchable:true,httpCode:200},{url:root+'contacts',searchable:true,httpCode:200}]})};
  m=c.g2wmCoverage();assert.equal(m.intended.find(p=>p.key==='shop.example/contacts').search,'absent','3.2 data do not change 3.1');assert.equal(c.g2wmStepStatus('s31'),'needs_check');assert.equal(c.g2wmStepStatus('s32'),'ready');
  {const v=c.g2wmApiVerdict('s32');assert.equal(v.ready,true);assert.equal(v.action,'');assert.match(v.result,/^Мониторинг важных страниц: 2 адресов, в поиске 2/);}
  reviews.s31.apiObservationV1.events.items=[];reviews.s31.apiObservationV1.values.push(root+'cat-c',root+'contacts');reviews.s31.apiObservationV1.checkedAt=new Date(Date.now()-1000).toISOString();
  m=c.g2wmCoverage();assert.equal(m.counts.inSearch,8);assert.equal(c.g2wmStepStatus('s31'),'ready');assert.equal(c.g2wmStepStatus('s32'),'ready');
  {const v=c.g2wmApiVerdict('s31');assert.equal(v.ready,true);assert.equal(v.action,'');assert.equal(v.items.length,0);}
  // Manual results keep priority; stale manual does not block current data.
  reviews.s31.result='failed';reviews.s31.fingerprint='fp';assert.equal(c.g2wmStepStatus('s31'),'problem');reviews.s31.fingerprint='old';assert.equal(c.g2wmStepStatus('s31'),'ready');delete reviews.s31.result;delete reviews.s31.fingerprint;
  // Incomplete list: absence is unknown, never exclusion or ready.
  reviews.s31.apiObservationV1={...reviews.s31.apiObservationV1,values:[root],complete:false,count:300,partialError:'limit_reached',checkedAt:new Date(Date.now()-2000).toISOString()};delete reviews.s32;
  m=c.g2wmCoverage();assert.equal(m.counts.unknown,7);assert.equal(m.counts.action,0);assert.equal(c.g2wmStepStatus('s31'),'needs_check');assert(c.g2wmCoverageHtml().includes('неполный'));
  // Old 21-sample observation without count is never treated as a full list.
  reviews.s31.apiObservationV1={...obs('s31',{values:Array(21).fill(root)}),checkedAt:new Date(Date.now()-3000).toISOString()};m=c.g2wmCoverage();assert.equal(m.complete,false);assert.equal(c.g2wmStepStatus('s31'),'needs_check');
  // Stale data fall back to the existing recheck path.
  reviews.s31.apiObservationV1.checkedAt='2020-01-01T00:00:00Z';assert.equal(c.g2wmStepStatus('s31'),'recheck');
  // 3.2: excluded monitored page → problem; intended redirect is not an error; empty → needs_check. Each → «Не готово» + one action.
  reviews.s32={apiObservationV1:obs('s32',{values:[{url:root,searchable:true,httpCode:200},{url:root+'x',searchable:false,httpCode:200,excludedStatus:'NO_INDEX'}]})};assert.equal(c.g2wmStepStatus('s32'),'problem');assert.match(c.g2wmOauthFact('s32'),/noindex/);
  {const v=c.g2wmApiVerdict('s32');assert.equal(v.ready,false);assert.deepEqual([...v.items.map(i=>i.url)],[root+'x']);assert.match(v.items[0].note,/noindex/);assert.equal(v.action,v.items[0].action);}
  reviews.s32.apiObservationV1.values[1].excludedStatus='REDIRECT_NOTSEARCHABLE';assert.equal(c.g2wmStepStatus('s32'),'needs_check');assert.match(c.g2wmApiVerdict('s32').action,/^Замените адрес в мониторинге/);
  reviews.s32.apiObservationV1.values=[];assert.equal(c.g2wmStepStatus('s32'),'needs_check');{const v=c.g2wmApiVerdict('s32');assert.equal(v.ready,false);assert.match(v.action,/Мониторинг важных страниц → «Добавить»/);}
  // 3.3: shows with measured position → ready; zero shows or no statistics → needs_check.
  reviews.s33={apiObservationV1:obs('s33',{values:{TOTAL_SHOWS:[{value:30}],TOTAL_CLICKS:[{value:2}],AVG_SHOW_POSITION:[{value:8.4}]}})};assert.equal(c.g2wmStepStatus('s33'),'ready');assert.match(c.g2wmOauthFact('s33'),/показов 30.*позиция 8\.4/);
  {const v=c.g2wmApiVerdict('s33');assert.equal(v.ready,true);assert.match(v.result,/показов 30, кликов 2, средняя позиция 8\.4/);}
  // API data are bound to the site, not to page names: a renamed page (new legacy fingerprint) keeps 3.3 current; a stale result → one action.
  reviews.s33.apiObservationV1.fingerprint=c.g2wmApiFingerprint('s33');c.g2wmFingerprint=()=> 'renamed';assert.equal(c.g2wmStepStatus('s33'),'ready');c.g2wmFingerprint=()=> 'fp';
  {const saved=reviews.s33.apiObservationV1.checkedAt;reviews.s33.apiObservationV1.checkedAt='2020-01-01T00:00:00Z';const v=c.g2wmApiVerdict('s33');assert.equal(v.ready,false);assert.equal(v.action,'Нажмите «Проверить».');assert.match(v.result,/устарели/);reviews.s33.apiObservationV1.checkedAt=saved;}
  reviews.s33.apiObservationV1.values.TOTAL_SHOWS=[{value:0}];assert.equal(c.g2wmStepStatus('s33'),'needs_check');reviews.s33.apiObservationV1.status='no_statistics';assert.equal(c.g2wmStepStatus('s33'),'needs_check');
  // Disconnected: no automatic ready from saved data.
  reviews.s33.apiObservationV1.status='data';reviews.s33.apiObservationV1.values.TOTAL_SHOWS=[{value:9}];ui.info={status:'disconnected'};assert.notEqual(c.g2wmStepStatus('s33'),'ready');
  ui.info={status:'connected',userId:7,hostId:'h',clientId:'a'.repeat(32),connectionId:'c1'};
  // Old 3.2 rows without exclusion status: not a confirmed problem; single APPEARED event needs a complete event history.
  reviews.s32={apiObservationV1:obs('s32',{values:[{url:root,searchable:true,httpCode:200},{url:root+'x',searchable:false,httpCode:200}]})};assert.equal(c.g2wmStepStatus('s32'),'needs_check');delete reviews.s32;
  reviews.s31={apiObservationV1:obs('s31',{values:[root],complete:false,count:900,checkedAt:new Date(Date.now()-4000).toISOString(),events:{items:[{url:root+'cat-a',event:'APPEARED_IN_SEARCH',date:now}],complete:false}})};
  assert.equal(c.g2wmCoverage().intended.find(p=>p.key==='shop.example/cat-a').search,'unknown');reviews.s31.apiObservationV1={...reviews.s31.apiObservationV1,checkedAt:new Date(Date.now()-5000).toISOString(),events:{items:reviews.s31.apiObservationV1.events.items,complete:true}};assert.equal(c.g2wmCoverage().intended.find(p=>p.key==='shop.example/cat-a').search,'in');
  // History snapshots keep counts, not full lists; current observation keeps the list.
  const snap=c.g2wmCompactApiSnapshot({apiObservationV1:{values:Array(30).fill(root),events:{items:[{event:'REMOVED_FROM_SEARCH'}],complete:true},count:30},lastApiAttemptV1:{status:'data'}});
  assert.equal(snap.apiObservationV1.valuesCount,30);assert.equal(snap.apiObservationV1.values,undefined);assert.equal(snap.apiObservationV1.events.removed,1);assert.equal(snap.apiObservationV1.events.items,undefined);assert.equal(snap.lastApiAttemptV1.status,'data');
  const hist={s31:{apiObservationV1:{values:Array(30).fill(root),checkedAt:'a'}}};c.g2wmReviews=(w,create)=>hist;
  assert.equal(c.g2wmDiagnosticSaveReview('s31',{apiObservationV1:{values:[root],checkedAt:'b'}}),true);assert.equal(hist.s31.history.length,1);assert.equal(hist.s31.history[0].apiObservationV1.valuesCount,30);assert.equal(hist.s31.apiObservationV1.values.length,1);
  // Independence: 3.1 uses its own removal event; 3.2 uses only its own monitoring rows.
  c.g2wmReviews=()=>reviews;
  const day=d=>new Date(Date.now()-d*86400000).toISOString();
  reviews.s31={apiObservationV1:obs('s31',{values:[root],complete:true,count:1,checkedAt:day(0.001),events:{items:[{url:root+'cat-b',event:'REMOVED_FROM_SEARCH',status:'HTTP_ERROR',httpCode:404,date:day(2)}],complete:true}})};
  reviews.s32={apiObservationV1:obs('s32',{values:[{url:root,searchable:true,httpCode:200,lastAccess:day(1)},{url:root+'cat-b',searchable:true,httpCode:200,lastAccess:day(5)}]})};
  m=c.g2wmCoverage();const b=m.intended.find(p=>p.key==='shop.example/cat-b');assert.equal(b.search,'excluded');assert.equal(b.reasonCode,'HTTP_ERROR');assert.match(b.cause,/HTTP 404/);assert.doesNotMatch(b.cause,/Мониторинг/);
  assert.equal(c.g2wmStepStatus('s32'),'ready','cat-b belongs only to product p2: its error stays out of company 3.2');assert.equal(c.g2wmProductAutoStatus('p2'),'problem');
  reviews.s32.apiObservationV1.values[1].url=root+'katalog';reviews.s32.apiObservationV1.checkedAt=day(0.0015);reviews.s31.apiObservationV1.events.items[0].url=root+'katalog';assert.equal(c.g2wmStepStatus('s32'),'ready','3.1 removal event does not change 3.2');assert.doesNotMatch(c.g2wmOauthFact('s32'),/исключил страницу/);
  reviews.s32.apiObservationV1.values[1]={url:root+'katalog',searchable:false,httpCode:404,excludedStatus:'HTTP_ERROR'};assert.equal(c.g2wmStepStatus('s32'),'problem','unassigned monitored page stays in company 3.2');
  reviews.s31.apiObservationV1.events.items[0].url=root+'cat-b';reviews.s32.apiObservationV1.values[1]={url:root+'cat-b',searchable:true,httpCode:200,lastAccess:day(0.5)};reviews.s32.apiObservationV1.checkedAt=day(0.002);m=c.g2wmCoverage();assert.equal(m.intended.find(p=>p.key==='shop.example/cat-b').search,'excluded','3.2 monitoring does not override 3.1');assert.equal(c.g2wmStepStatus('s32'),'ready');
  console.log('PASS UI coverage: platform+sitemap+technical facts, URL/canonical/redirect matching, service/draft/404 separated, complete vs partial lists, reasons+Tilda actions, statuses+verdicts 3.1/3.2/3.3 (independent data, one action), manual priority, stale/disconnected; company/product/unassigned scopes, shared URL once, product isolation, product block status; no network');
}

async function liveTest(){
  // Read-only: the existing working server reads the real connection; no project storage is touched.
  const r=await fetch('http://localhost:3000/api/yandex-callback?integration=webmaster&phase=api',{method:'POST',headers:{Origin:'http://localhost:3000','X-GURU-Webmaster':'1','Content-Type':'application/json'},body:JSON.stringify({action:'data',stepIds:['s31','s32','s33'],projectId:'project-1783243907480-ec7d8c',target:'https://k-apple.ru/'})});
  const d=await r.json();assert.equal(d.ok,true,d.error);const s=d.steps.s31;
  assert(Number.isInteger(s.count)&&Array.isArray(s.values),'server returns count (new reader active)');
  console.log('LIVE k-apple.ru',JSON.stringify({status:s.status,count:s.count,fetched:s.fetched,unique:s.values.length,complete:s.complete,partialError:s.partialError||'',summary:s.summary,events:s.events?{items:s.events.items.length,count:s.events.count,complete:s.events.complete,reasons:s.events.items.filter(v=>v.event==='REMOVED_FROM_SEARCH').map(v=>v.status)}:s.eventsError,monitored:(d.steps.s32.values||[]).map(v=>[v.url,v.httpCode,v.searchable,v.excludedStatus]),s33:d.steps.s33.status}));
}
await serverTests();uiTests();if(process.env.GURU_WEBMASTER_COVERAGE_LIVE==='1')await liveTest();

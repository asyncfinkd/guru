import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {readFileSync,writeFileSync,mkdtempSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {spawnSync} from 'node:child_process';
import https from 'node:https';
import tls from 'node:tls';
import vm from 'node:vm';
const require=createRequire(import.meta.url);
const {probe,publicAddress,target,requestOnce,certificate}=require('../site-check.cjs');
const goodCert={valid:true,match:true,trust:true,authorized:true,validTo:new Date(Date.now()+90*86400000).toISOString(),fingerprint:'TEST'};
const dns=async()=>[{address:'93.184.215.14',family:4}];
const response=(u,code=200,location='',cert=goodCert)=>({url:u.href,code,location,certificate:u.protocol==='https:'?cert:null,ip:'93.184.215.14'});
const good=async u=>u.href==='https://example.com/'?response(u):response(u,308,'https://example.com/');
const synthetic=()=>probe('https://example.com/',{resolve:dns,request:good});
function navigatorNodeTests(){
 const src=readFileSync('now-guide.js','utf8');
 const begin=src.indexOf('function nowGuideQueueGate12ReadinessRefresh('),end=src.indexOf('document.addEventListener("input", nowGuideScheduleGate12Refresh)',begin);
 assert(begin>=0 && end>begin,'shared programmatic readiness queue exists');
 const wrapperBegin=src.indexOf('const nowGuidePreviousG2Refresh ='),wrapperEnd=src.indexOf('let nowGuideProductDecisionRenderQueuedV554',wrapperBegin);
 let seq=0;const timers=new Map(),idle=new Map(),renders=[],assessed=[];
 const workspace={gates:[{id:'gate-2'},{id:'gate-3'},{id:'gate-4'},{id:'gate-1'}],project:{gate0ScopeUiV194:{selectedProductId:'p1'}}};
 const domain={gateId:'gate-2',kind:'service',productId:'',id:'company-domain',status:'not_started'};
 const other={gateId:'gate-5',kind:'gate5',id:'setup',status:'ready'};
 const c={state:workspace,activeProjectId:'project-a',activeGateId:'gate-2',value:'ready',nowGuideGate12RefreshIdle:0,nowGuideGate12RefreshTimer:0,nowGuideGate12RefreshEpoch:0,nowGuideGate12PendingRefresh:null,nowGuideSourceWorkspaceV1:w=>w,
  setTimeout:f=>{const id=++seq;timers.set(id,f);return id},clearTimeout:id=>timers.delete(id),requestIdleCallback:f=>{const id=++seq;idle.set(id,f);return id},cancelIdleCallback:id=>idle.delete(id),
  nowGuideWithReadPass:f=>f(),guruGateBlockStatuses:g=>{assessed.push(g.id);return g.id==='gate-2'?[c.value]:[]},nowGuideDescriptors:()=>[{...domain,status:c.value}],
  guruNormBlockStatus:v=>v,guruReadinessFromStatuses:s=>({total:s.length,percent:s[0]==='ready'?100:0}),guruGateReadinessCache:new Map(),document:{querySelector:()=>null},els:{contentArea:{querySelectorAll:()=>[]}},
  nowGuideDisplayedPath:[domain,other],nowGuideDisplayedAllBlocks:[domain,other],nowGuideGate3Stages:()=>[],nowGuideRender:(path,registry)=>{renders.push(registry);c.nowGuideDisplayedPath=path;c.nowGuideDisplayedAllBlocks=registry},
  g2wRefresh:()=> 'native-return',guruRestoreCachedGateView:id=>id==='gate-2',g2AutoSiteRefresh:()=>{c.hydrates=(c.hydrates||0)+1},nowGuideMarkWorkspaceChanged:()=>{},nowGuideQueueGate1Refresh:f=>{c.gate1Task=f},nowGuideGate1Refresh:()=>{}};
 vm.createContext(c);vm.runInContext(src.slice(begin,end)+src.slice(wrapperBegin,wrapperEnd),c);
 const flush=()=>{for(const [id,f]of [...timers]){timers.delete(id);f()}for(const[id,f]of [...idle]){idle.delete(id);f()}};
 for(let i=0;i<5;i++)assert.equal(c.g2wRefresh({changedCardId:'domain'}),'native-return');assert.equal(timers.size,1);flush();assert.equal(renders.length,1);assert.equal(c.nowGuideDisplayedPath[0].status,'ready');assert.equal(c.nowGuideDisplayedPath[1],other);assert.deepEqual([...new Set(assessed)],['gate-2','gate-3']);
 for(const value of ['problem','in_progress','not_started']){c.value=value;c.g2wRefresh();flush();assert.equal(c.nowGuideDisplayedPath[0].status,value)}
 const count=renders.length;
 for(const change of [()=>{c.state={...workspace}},()=>{c.activeProjectId='project-b'},()=>{c.activeGateId='gate-4'},()=>{workspace.project.gate0ScopeUiV194.selectedProductId='p2'}]){
  c.state=workspace;c.activeProjectId='project-a';c.activeGateId='gate-2';workspace.project.gate0ScopeUiV194.selectedProductId='p1';c.g2wRefresh();change();flush();assert.equal(renders.length,count);assert.equal(c.nowGuideGate12PendingRefresh,null);
 }
 c.state=workspace;c.activeProjectId='project-a';c.activeGateId='gate-4';workspace.project.gate0ScopeUiV194.selectedProductId='p1';c.value='ready';c.g2wRefresh();c.nowGuideQueueGate12ReadinessRefresh('change','gate-4');flush();assert.equal(renders.length,count+1);assert.equal(c.nowGuideDisplayedPath[0].status,'ready');assert.equal(c.activeGateId,'gate-4');assert.deepEqual(assessed.slice(-3),['gate-2','gate-4','gate-3']);
 c.activeGateId='gate-1';c.nowGuideQueueGate12ReadinessRefresh('input','gate-1');assert.equal(timers.size,0);assert.equal(renders.length,count+1);c.g2wRefresh();assert.equal(timers.size,0);c.gate1Task();assert.equal(renders.length,count+2);assert.deepEqual(assessed.slice(-3),['gate-1','gate-2','gate-3']);
 const beforePrivate=renders.length;c.state={...workspace};c.nowGuideSourceWorkspaceV1=()=>workspace;c.g2wRefresh();flush();assert.equal(renders.length,beforePrivate);
 assert.equal(c.guruRestoreCachedGateView('gate-4'),false);assert.equal(c.hydrates,undefined);assert.equal(c.guruRestoreCachedGateView('gate-2'),true);assert.equal(c.hydrates,1);
 console.log('PASS navigator shared queue:5 programmatic refreshes→1 publish,all statuses,unrelated units retained,project/workspace/product/Gate guards');
}
async function nodeTests(){
 navigatorNodeTests();
 for(const ip of ['127.0.0.1','0.0.0.0','10.1.1.1','100.100.100.200','169.254.169.254','172.16.1.1','192.168.1.1','192.0.2.1','198.18.0.1','224.0.0.1','::1','::ffff:8.8.8.8','fc00::1','fe80::1','64:ff9b::808:808','2001:db8::1','2002::1'])assert.equal(publicAddress(ip),false,ip);
 for(const ip of ['8.8.8.8','93.184.215.14','2606:4700:4700::1111'])assert(publicAddress(ip),ip);
 for(const raw of ['https://127.0.0.1/','http://2130706433/','http://0x7f000001/','https://user:pass@example.com','https://example.com:444/','http://[::1]/','file:///etc/passwd','http://foo.local/'])assert.throws(()=>target(raw),raw);
 const ok=await synthetic();assert.equal(ok.result,'passed');assert.equal(ok.chains.length,4);assert.equal(ok.requests,7);assert.equal(ok.redirects,'passed');assert.equal(ok.httpCode,200);
 const www=await probe('https://www.example.com/',{resolve:dns,request:async u=>u.href==='https://www.example.com/'?response(u):response(u,301,'https://www.example.com/')});assert.equal(www.result,'passed');
 const pathRedirect=await probe('example.com',{resolve:dns,request:async u=>u.href==='https://example.com/ru/'?response(u):response(u,301,'https://example.com/ru/')});assert.equal(pathRedirect.result,'passed');assert.equal(pathRedirect.chains[0].finalUrl,'https://example.com/ru/');
 const splitRedirect=await probe('example.com',{resolve:dns,request:async u=>u.hostname.startsWith('www.')?response(u):good(u)});assert.equal(splitRedirect.result,'failed');
 const expired=await probe('example.com',{resolve:dns,request:async u=>({...response(u),error:'tls_invalid',certificate:{...goodCert,valid:false,authorized:false,validTo:'2021-01-01T00:00:00Z'}})});assert.equal(expired.result,'failed');assert(expired.issues[0].message.includes('Продлите'));
 const badHttp=await probe('example.com',{resolve:dns,request:async u=>response(u,503)});assert.equal(badHttp.result,'failed');assert.equal(badHttp.httpCode,503);
 const loop=await probe('example.com',{resolve:dns,request:async u=>response(u,301,u.href)});assert.equal(loop.result,'failed');assert(loop.issues.every(e=>e.code==='redirect_loop'));
 const netFail=await probe('example.com',{resolve:async()=>{throw Error('ENOTFOUND')},request:good});assert.equal(netFail.result,'unknown');
 let calls=0;const privateResult=await probe('example.com',{resolve:async()=>[{address:'8.8.8.8',family:4},{address:'127.0.0.1',family:4}],request:()=>{calls++;}});assert.equal(calls,0);assert.equal(privateResult.result,'unknown');
 for(const location of ['http://127.0.0.1/','http://169.254.169.254/','https://another.example.com/','https://example.com:8443/','https://user@example.com/']){calls=0;const r=await probe('example.com',{resolve:dns,request:async u=>{calls++;return response(u,301,location)}});assert.equal(r.result,'unknown');assert.equal(calls,4)}
 const downgrade=await probe('example.com',{resolve:dns,request:async u=>response(u,301,'http://example.com/')});assert.equal(downgrade.result,'failed');
 const bounded=await probe('example.com',{resolve:dns,request:async u=>response(u,301,'/?n='+Math.random())});assert.equal(bounded.requests,20);assert.equal(bounded.result,'failed');
 const timeout=await probe('example.com',{resolve:()=>new Promise(()=>{}),request:good,totalMs:30,hopMs:10});assert.equal(timeout.result,'unknown');assert(timeout.durationMs<1000);
 const fake=error=>certificate({getPeerCertificate:()=>({raw:Buffer.from('cert'),valid_from:'Jan 1 00:00:00 2020 GMT',valid_to:'Jan 1 00:00:00 2021 GMT',subject:{CN:'example.com'},subjectaltname:'DNS:example.com'}),authorized:false,authorizationError:error,getProtocol:()=> 'TLSv1.3'},'example.com');
 assert.equal(fake('CERT_HAS_EXPIRED').valid,false);assert.equal(fake('CERT_HAS_EXPIRED').trust,null);assert.equal(fake('SELF_SIGNED_CERT_IN_CHAIN').trust,false);
 // Actual local TLS handshakes in a fresh process trust only a synthetic CA.
 const dir=mkdtempSync(join(tmpdir(),'guru-tls-fixture-'));
 const openssl=args=>{const r=spawnSync('openssl',args,{cwd:dir,encoding:'utf8'});assert.equal(r.status,0,r.stderr)};
 openssl(['req','-x509','-newkey','rsa:2048','-nodes','-keyout','ca.key','-out','ca.pem','-days','2','-subj','/CN=GURU synthetic CA']);
 openssl(['req','-x509','-newkey','rsa:2048','-nodes','-keyout','rogue.key','-out','rogue.pem','-days','1','-subj','/CN=localhost']);
 openssl(['req','-newkey','rsa:2048','-nodes','-keyout','leaf.key','-out','leaf.csr','-subj','/CN=localhost']);
 writeFileSync(join(dir,'ext.cnf'),'subjectAltName=DNS:localhost\nbasicConstraints=CA:FALSE\n');
 openssl(['x509','-req','-in','leaf.csr','-CA','ca.pem','-CAkey','ca.key','-CAcreateserial','-out','valid.pem','-days','1','-extfile','ext.cnf']);
 writeFileSync(join(dir,'index'),'');writeFileSync(join(dir,'serial'),'01\n');
 writeFileSync(join(dir,'ca.cnf'),`[ca]\ndefault_ca=local\n[local]\ndatabase=index\nserial=serial\nnew_certs_dir=.\nprivate_key=ca.key\ncertificate=ca.pem\ndefault_md=sha256\npolicy=policy\nx509_extensions=ext\n[policy]\ncommonName=supplied\n[ext]\nsubjectAltName=DNS:localhost\nbasicConstraints=CA:FALSE\n`);
 openssl(['ca','-batch','-config','ca.cnf','-in','leaf.csr','-out','expired.pem','-startdate','200101000000Z','-enddate','210101000000Z']);
 const child=spawnSync(process.execPath,[process.argv[1],'--tls-child',dir],{encoding:'utf8',env:{...process.env,NODE_EXTRA_CA_CERTS:join(dir,'ca.pem')}});assert.equal(child.status,0,child.stdout+child.stderr);
 const api=require('../api/gpt.js');let status,body;
 const res={setHeader(){},status(n){status=n;return this},json(v){body=v}};
 await api({method:'POST',query:{mode:'site-check'},headers:{host:'localhost:3000',origin:'https://evil.com','x-guru-site-check':'1'},body:{projectId:'p',url:'example.com'}},res);assert.equal(status,403);
 await api({method:'POST',query:{mode:'site-check'},headers:{host:'localhost:3000',origin:'http://localhost:3000','x-guru-site-check':'1'},body:{projectId:'p',url:'127.0.0.1'}},res);assert.equal(status,400);
 console.log('PASS Node HTTPS/WWW/308,HTTP503,loops,network,time/request limits,SSRF/DNS pin policy,API origin and actual TLS valid/expired/untrusted/mismatch; invalid TLS sends zero HTTP');
}
async function tlsChild(dir){
 let hits=0;
 for(const [name,host,expected]of [['valid','localhost','passed'],['expired','localhost','expired'],['valid','wrong.example.com','mismatch'],['rogue','localhost','untrusted']]){
  const server=https.createServer({key:readFileSync(join(dir,name==='rogue'?'rogue.key':'leaf.key')),cert:readFileSync(join(dir,name+'.pem'))},(req,res)=>{hits++;assert.match(req.headers['cache-control'],/no-cache/);assert.equal(req.headers.cookie,undefined);res.end('synthetic')});
  await new Promise(r=>server.listen(0,'127.0.0.1',r));const port=server.address().port,before=hits;
  try{
   const r=await requestOnce(new URL(`https://${host}:${port}/`),{address:'127.0.0.1',family:4},AbortSignal.timeout(2000));
   if(expected==='passed'){assert.equal(r.code,200);assert(r.certificate.authorized);assert.equal(hits,before+1)}else{assert.equal(r.error,'tls_invalid');assert.equal(hits,before);if(expected==='expired')assert.equal(r.certificate.valid,false);if(expected==='mismatch')assert.equal(r.certificate.match,false);if(expected==='untrusted')assert.equal(r.certificate.trust,false)}
  }finally{await new Promise(r=>server.close(r))}
 }
 console.log('PASS actual TLS fixtures');
}

class Cdp {
 constructor(url){this.ws=new WebSocket(url);this.seq=0;this.jobs=new Map();this.ready=new Promise((r,j)=>{this.ws.addEventListener('open',r,{once:true});this.ws.addEventListener('error',j,{once:true})});this.ws.addEventListener('message',e=>{const m=JSON.parse(e.data),j=this.jobs.get(m.id);if(j){clearTimeout(j.timer);this.jobs.delete(m.id);m.error?j.reject(Error(m.error.message)):j.resolve(m.result)}})}
 async call(method,params={}){await this.ready;return new Promise((resolve,reject)=>{const id=++this.seq,timer=setTimeout(()=>{this.jobs.delete(id);reject(Error('CDP timeout '+method))},15000);this.jobs.set(id,{resolve,reject,timer});this.ws.send(JSON.stringify({id,method,params}))})}
 close(){this.ws.close()}
}
async function browserTests(){
 const port=process.env.GURU_CHROME_DEBUG_PORT || '39623',app=process.env.GURU_APP_URL || 'http://localhost:36896/';
 const version=await(await fetch(`http://127.0.0.1:${port}/json/version`)).json(),browser=new Cdp(version.webSocketDebuggerUrl);
 let context,page;
 const evaluate=async expression=>{const r=await page.call('Runtime.evaluate',{expression,awaitPromise:true,returnByValue:true});if(r.exceptionDetails)throw Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);return r.result.value};
 const wait=async expression=>{for(let i=0;i<350;i++){try{if(await evaluate(`Boolean(${expression})`))return;}catch(e){if(!/context|navigat|Cannot find/i.test(e.message))throw e;}await new Promise(r=>setTimeout(r,60))}throw Error('Browser wait '+expression+' '+JSON.stringify(await evaluate(`({gate:activeGateId,rendered:guruRenderedGateId,pending:!!g2AutoSitePending,result:g2AutoSiteRecord()?.siteCheck?.result,current:g2AutoSiteCurrent(),status:g2wStatus(g2wDef('domain')),display:nowGuideDisplayedPath.find(i=>i.id==='company-domain')?.status,errors:auditErrors,calls:window.apiCalls})`)))};
 const click=async selector=>{
  let point;
  for(let attempt=0;attempt<8;attempt++){
   const p=await evaluate(`(async()=>{const n=document.querySelector(${JSON.stringify(selector)});if(!n)throw Error('Missing target');for(let p=n;p;p=p.parentElement)if(p.matches('details')&&!(n.tagName==='SUMMARY'&&p===n.parentElement))p.open=true;n.scrollIntoView({block:'center',behavior:'instant'});await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));const b=n.getBoundingClientRect();return{x:b.x+b.width/2,y:b.y+b.height/2}})()`);
   await page.call('Input.dispatchMouseEvent',{type:'mouseMoved',...p});
   const hit=await evaluate(`(async()=>{await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));const n=document.querySelector(${JSON.stringify(selector)}),p=${JSON.stringify(p)},b=n?.getBoundingClientRect();return !!n&&n.contains(document.elementFromPoint(p.x,p.y))&&Math.abs(b.x+b.width/2-p.x)<2&&Math.abs(b.y+b.height/2-p.y)<2})()`);
   if(hit){point=p;break}
  }
  assert(point,'Native click target unstable '+selector);
  for(const type of ['mousePressed','mouseReleased'])await page.call('Input.dispatchMouseEvent',{type,button:'left',clickCount:1,...point});
 };

 try{
  context=(await browser.call('Target.createBrowserContext')).browserContextId;
  const targetId=(await browser.call('Target.createTarget',{url:'about:blank',browserContextId:context})).targetId;
  const tabs=await(await fetch(`http://127.0.0.1:${port}/json`)).json();page=new Cdp(tabs.find(t=>t.id===targetId).webSocketDebuggerUrl);
  await page.call('Runtime.enable');await page.call('Page.enable');
  await page.call('Emulation.setDeviceMetricsOverride',{width:1280,height:1000,deviceScaleFactor:1,mobile:false});
  await page.call('Page.addScriptToEvaluateOnNewDocument',{source:`window.auditErrors=[];addEventListener('error',e=>auditErrors.push(e.message));addEventListener('unhandledrejection',e=>auditErrors.push(String(e.reason)));`});
  await page.call('Page.navigate',{url:app});await wait('document.readyState==="complete"&&typeof g2AutoSiteRun==="function"&&!document.body.inert');
  await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
  const fixture=await synthetic();
  await evaluate(`(()=>{rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();const meta={id:'auto-site-synthetic',name:'HTTPS синтетика',lifecycleStatus:'active',createdAt:'2026-01-01'};projects=[meta];activeProjectId=meta.id;state=createFreshWorkspace(meta);const category=guruV189CreateCategory('Категория',state);for(const id of ['auto-p1','auto-p2']){guruV189CatalogItems(state).push({id,name:id,continuum:'product'});megaPlatformSetProductCategoryIds(id,[category.id],state);megaPlatformSetUrl('products',id,'https://example.com/'+id+'/',state)}state.project.gate0ScopeUiV194={selectedCategoryId:category.id,selectedProductId:'auto-p1'};megaPlatformSetUrl('fixed','home','https://example.com/',state);const r=g2wRecord(g2wDef('domain'),'',true);r.values={platform:'tilda',registrar:'NIC.RU',hosting:'Tilda',custom:'Сохранить'};r.technicalSeoV1.cards['card-20'].sslV130={domain:'legacy.example.com',httpCode:'418',expiresIn:'7',evidence:'Ручное доказательство'};r.verification={result:'passed',checked_at:'2026-11-01T00:00:00Z',source_url:'Ручной отчёт',fingerprint:'old'};window.legacyBefore=JSON.stringify({values:r.values,technical:r.technicalSeoV1,steps:r.steps});window.archiveBefore=JSON.stringify(g2SeoGate1(state));window.productsBefore=JSON.stringify(state.project.catalogItemsV189);window.apiFixture=${JSON.stringify(fixture)};window.apiCalls=0;window.apiMode='passed';window.apiDelay=0;window.nativeFetch=fetch.bind(window);window.fetch=async(u,i)=>{const v=new URL(u?.url||u,location.href);if(v.pathname==='/api/gpt'&&v.searchParams.get('mode')==='site-check'){apiCalls++;const b=JSON.parse(i.body);if(apiDelay)await new Promise(r=>setTimeout(r,apiDelay));if(apiMode==='network')throw Error('Сеть недоступна');const o=structuredClone(apiFixture);o.projectId=b.projectId;o.target=b.url;o.checkedAt=new Date().toISOString();o.result=apiMode==='expired'?'failed':apiMode;o.https=o.result;o.redirects=o.result;if(apiMode==='expired'){o.certificate.valid=false;o.certificate.authorized=false;o.certificate.validTo='2021-01-01T00:00:00Z';o.certificates=[structuredClone(o.certificate)];}o.issues=apiMode==='failed'?[{message:'HTTP 503: исправьте сервер'}]:[];return new Response(JSON.stringify(o),{status:200,headers:{'Content-Type':'application/json'}})}if(v.origin!==location.origin||v.pathname.startsWith('/api/'))throw Error('Forbidden synthetic network');return nativeFetch(u,i)};els.launcher.hidden=true;els.appShell.hidden=false;activeView='gate';activeGateId='gate-2';nowGuideMarkWorkspaceChanged();renderGate();return true})()`);
  await evaluate('guruScheduleDerivedRefresh();true');await new Promise(r=>setTimeout(r,900));await evaluate(`window.archiveBefore=JSON.stringify(g2SeoGate1(state));window.productsBefore=JSON.stringify(state.project.catalogItemsV189);true`);
  const before=await evaluate(`(()=>{const b=document.querySelector('[data-g2sb-id=company-domain]');return{buttons:b.querySelectorAll('[data-g2-auto-site]').length,manual:b.querySelectorAll('[data-g2w-verify],[data-g2seo-control],[data-g2w-source]').length,status:g2wStatus(g2wDef('domain')),stateId:state.project.id,projectId:activeProjectId}})()`);
  assert.equal(before.buttons,1);assert.equal(before.manual,0);assert.equal(before.status,'not_started');
  await evaluate(`window.domainNavKey=nowGuideBuildPath().find(i=>i.id==='company-domain').key;nowGuideReviewKey=domainNavKey;nowGuideRender();true`);
  const navInspect=()=>evaluate(`(()=>{const current=nowGuideCurrent(nowGuideDisplayedPath),child=document.querySelector('[data-now-step="'+domainNavKey+'"]');return{direct:g2wStatus(g2wDef('domain')),unit:g2s4Readiness().units.find(i=>i.id==='company-domain').status,displayed:nowGuideDisplayedPath.find(i=>i.id==='company-domain')?.status,registry:nowGuideDisplayedAllBlocks.find(i=>i.id==='company-domain')?.status,current:current?.key,label:document.querySelector('[data-now-status]')?.textContent,child:!!child?.querySelector('.now-guide-dot.is-done'),next:document.querySelector('[data-now-action]')?.textContent,progress:document.querySelector('[data-now-count]')?.textContent}})()`);
  const navBefore=await navInspect();assert.equal(navBefore.displayed,'not_started');
  await click('[data-g2-auto-site]');await wait('!g2AutoSitePending&&g2AutoSiteRecord()?.siteCheck');
  if(process.env.GURU_AUTO_SITE_NAV_BASELINE==='1'){await new Promise(r=>setTimeout(r,400));const nav=await navInspect();assert.equal(nav.direct,'ready');assert.equal(nav.unit,'ready');assert.equal(nav.displayed,'not_started');console.log('PASS reproduced stale navigator '+JSON.stringify(nav));return;}
  await wait("nowGuideDisplayedPath.find(i=>i.id==='company-domain')?.status==='ready'");
  const navReady=await navInspect();assert.equal(navReady.registry,'ready');assert.equal(navReady.current,await evaluate('domainNavKey'));assert.equal(navReady.label,'Готово');assert(navReady.child);assert(!navReady.next.includes('Домен и HTTPS'));assert.notEqual(navReady.progress,navBefore.progress);

  const inspect=()=>evaluate(`(()=>{const r=g2AutoSiteRecord();return{status:g2wStatus(g2wDef('domain')),verification:r.verification,history:r.history,https:g2SeoSnapshot().https,redirect:g2SeoSnapshot().redirect,safety:g2s3DomainHttpsDone(state),unchanged:legacyBefore===JSON.stringify({values:r.values,technical:r.technicalSeoV1,steps:r.steps}),archive:archiveBefore===JSON.stringify(g2SeoGate1(state)),products:productsBefore===JSON.stringify(state.project.catalogItemsV189),text:document.querySelector('[data-g2-auto-site-panel]').textContent,calls:apiCalls,errors:auditErrors}})()`);
  let r=await inspect();assert.equal(r.status,'ready',JSON.stringify(r));assert.equal(r.verification.verification_type,'automatic');assert(r.verification.evidence.chains.length===4);assert.equal(r.history[0].source_url,'Ручной отчёт');assert(r.unchanged&&r.archive&&r.products&&r.safety,JSON.stringify({unchanged:r.unchanged,archive:r.archive,products:r.products,safety:r.safety}));assert.equal(r.https,'ready');
  const batching=await evaluate(`(async()=>{const original=nowGuideRender,originalGate=renderGate;let publishes=0,fullRenders=0,stacks=[];nowGuideRender=function(...args){publishes++;stacks.push(new Error().stack);return original.apply(this,args)};renderGate=function(...args){fullRenders++;return originalGate.apply(this,args)};const before=JSON.stringify(g2AutoSiteRecord());try{for(let i=0;i<5;i++)g2wRefresh({changedCardId:'domain'});await new Promise(r=>setTimeout(r,300));return{publishes,queuePublishes:stacks.filter(s=>s.includes('at refresh ')).length,fullRenders,kept:before===JSON.stringify(g2AutoSiteRecord()),unique:new Set(nowGuideDisplayedPath.map(i=>i.key)).size===nowGuideDisplayedPath.length}}finally{nowGuideRender=original;renderGate=originalGate}})()`);assert.equal(batching.queuePublishes,1,JSON.stringify(batching));assert.equal(batching.fullRenders,0);assert(batching.kept&&batching.unique);
  // A native manual confirmation has the same no-input/change commit path.
  await click('[data-g2sb-id="company-leads"] [data-g2w-verify="failed"]');await wait("nowGuideDisplayedPath.find(i=>i.id==='company-leads')?.status==='problem'");
  await click('[data-g2-auto-site-details] > summary');assert.equal(await evaluate('document.querySelector("[data-g2-auto-site-details]").open'),true);
  const productResults=await evaluate(`(()=>{const a=g2SeoSnapshot('auto-p1'),b=g2SeoSnapshot('auto-p2');return{a:a.https,b:b.https,calls:apiCalls,export:JSON.stringify(guruExportRuntimeModelV223('gate-2')).includes('automatic')}})()`);assert.equal(productResults.a,'ready');assert.equal(productResults.b,'ready');assert.equal(productResults.calls,1);assert(productResults.export);
  await evaluate("apiMode='failed'");await click('[data-g2-auto-site]');await wait("!g2AutoSitePending&&g2AutoSiteRecord().siteCheck.result==='failed'");await wait("nowGuideDisplayedPath.find(i=>i.id==='company-domain')?.status==='problem'");r=await inspect();assert.equal(r.status,'problem');assert.equal((await navInspect()).label,'Проблема');assert.equal(r.history.length,2);assert(!r.safety);assert(r.text.includes('Требует внимания'));
  await evaluate("apiMode='network'");await click('[data-g2-auto-site]');await wait("!g2AutoSitePending&&g2AutoSiteRecord().siteCheck.result==='unknown'");await wait("nowGuideDisplayedPath.find(i=>i.id==='company-domain')?.status==='in_progress'");r=await inspect();assert.equal(r.status,'in_progress');assert.equal((await navInspect()).label,'В работе');assert(r.text.includes('Не удалось проверить'));assert.equal(r.history.length,3);assert(r.history[2].evidence);
  await evaluate("apiMode='expired'");await click('[data-g2-auto-site]');await wait("!g2AutoSitePending&&g2AutoSiteRecord().siteCheck.result==='failed'");assert.equal(await evaluate("g2wStatus(g2wDef('domain'))"),'problem');
  await evaluate("apiMode='passed'");await click('[data-g2-auto-site]');await wait("!g2AutoSitePending&&g2wStatus(g2wDef('domain'))==='ready'");
  await wait("nowGuideDisplayedPath.find(i=>i.id==='company-domain')?.status==='ready'");
  const stale=await evaluate(`(()=>{const before=g2wInputs(g2wDef('safety'));const r=g2AutoSiteRecord();const old=structuredClone(r.siteCheck);r.siteCheck.certificates[0].fingerprint='changed';const certChanged=before!==g2wInputs(g2wDef('safety'));r.siteCheck=old;const ttl=g2AutoSiteCurrent(state,Date.parse(old.checkedAt)+86400001);megaPlatformSetUrl('fixed','home','https://changed.example.com/',state);const domain=g2wStatus(g2wDef('domain'));megaPlatformSetUrl('fixed','home','https://example.com/',state);r.values.hosting='Changed';const config=g2wStatus(g2wDef('domain'));r.values.hosting='Tilda';return{certChanged,ttl,domain,config,restored:g2wStatus(g2wDef('domain'))}})()`);assert(stale.certChanged);assert.equal(stale.ttl,false);assert.equal(stale.domain,'in_progress');assert.equal(stale.config,'in_progress');assert.equal(stale.restored,'ready');
  await evaluate(`megaPlatformSetUrl('fixed','home','https://changed.example.com/',state);g2wRefresh({changedCardId:'domain'});true`);await wait("nowGuideDisplayedPath.find(i=>i.id==='company-domain')?.status==='in_progress'");assert.equal((await navInspect()).label,'В работе');
  await evaluate(`megaPlatformSetUrl('fixed','home','https://example.com/',state);g2wRefresh({changedCardId:'domain'});true`);await wait("nowGuideDisplayedPath.find(i=>i.id==='company-domain')?.status==='ready'");
  // A completed check still publishes its source while another Gate is open.
  await evaluate(`apiDelay=160;apiMode='failed';true`);await click('[data-g2-auto-site]');await evaluate(`guruNavigateToGate('gate-3');true`);await wait("!g2AutoSitePending&&nowGuideDisplayedPath.find(i=>i.id==='company-domain')?.status==='problem'");assert.equal(await evaluate('activeGateId'),'gate-3');
  await evaluate(`apiDelay=0;apiMode='passed';guruNavigateToGate('gate-2');true`);await wait('guruRenderedGateId==="gate-2"');assert.equal(await evaluate(`document.querySelector('[data-g2-auto-site]').disabled`),false);assert.equal(await evaluate(`!!document.querySelector('[data-g2sb-id=company-safety] [data-g2w-source]')`),false);await click('[data-g2-auto-site]');await wait("!g2AutoSitePending&&nowGuideDisplayedPath.find(i=>i.id==='company-domain')?.status==='ready'");
  // A fresh project while a request is running must remain byte-exact.
  await evaluate('apiDelay=120;window.oldWorkspace=state;window.oldProject=activeProjectId');await click('[data-g2-auto-site]');await evaluate(`(()=>{activeProjectId='other-synthetic';state=structuredClone(oldWorkspace);state.project.id=activeProjectId;window.otherBefore=JSON.stringify(g2AutoSiteRecord());return true})()`);await new Promise(r=>setTimeout(r,350));assert.equal(await evaluate("otherBefore===JSON.stringify(g2AutoSiteRecord())&&!g2AutoSitePending&&activeProjectId==='other-synthetic'"),true);
  await evaluate('state=oldWorkspace;activeProjectId=oldProject;apiDelay=0;nowGuideMarkWorkspaceChanged();renderGate();true');
  // A changed URL during the same request also discards the response.
  await evaluate('apiDelay=120;window.historyLength=g2AutoSiteRecord().history.length');await click('[data-g2-auto-site]');await evaluate("megaPlatformSetUrl('fixed','home','https://changed.example.com/',state);true");await new Promise(r=>setTimeout(r,220));assert.equal(await evaluate('g2AutoSiteRecord().history.length===historyLength'),true);await evaluate("megaPlatformSetUrl('fixed','home','https://example.com/',state);apiDelay=0;true");
  await page.call('Emulation.setDeviceMetricsOverride',{width:420,height:900,deviceScaleFactor:1,mobile:false});
  await evaluate('nowGuideMarkWorkspaceChanged();renderGate();true');await click('[data-g2-auto-site]');await wait("!g2AutoSitePending&&g2wStatus(g2wDef('domain'))==='ready'");
  await evaluate('saveState();saveProjects();Promise.resolve(guruQueueWorkspaceSave({durable:true})).then(()=>true)');
  // Reload only this synthetic context through the native confirmed-commit path.
  await evaluate('window.__autoReopenProof=1;void window.guruReloadAfterSave();true');await wait('!window.__autoReopenProof&&document.readyState==="complete"&&typeof g2AutoSiteRun==="function"&&!document.body.inert');await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
  const reopened=await evaluate(`(async()=>{rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();for(let i=0;i<100;i++){if(activeProjectId==='auto-site-synthetic'&&g2AutoSiteRecord()?.siteCheck)break;await new Promise(r=>setTimeout(r,30))}return{project:activeProjectId,status:g2wStatus(g2wDef('domain')),history:g2AutoSiteRecord()?.history?.length,evidence:g2AutoSiteRecord()?.verification?.evidence?.chains?.length,legacy:g2AutoSiteRecord()?.technicalSeoV1?.cards?.['card-20']?.sslV130?.evidence,build:window.GURU_BUILD_INFO?.version,errors:auditErrors}})()`);
  assert.equal(reopened.project,'auto-site-synthetic',JSON.stringify(reopened));assert.equal(reopened.status,'ready');assert(reopened.history>=5);assert.equal(reopened.evidence,4);assert.equal(reopened.legacy,'Ручное доказательство');assert.deepEqual(reopened.errors,[]);
  // Exercise the real local API with the user-specified public domain, in synthetic storage.
  await evaluate(`(()=>{window.domainNavKey=nowGuideBuildPath().find(i=>i.id==='company-domain').key;nowGuideReviewKey=domainNavKey;megaPlatformSetUrl('fixed','home','https://k-apple.ru/',state);activeView='gate';activeGateId='gate-2';els.launcher.hidden=true;els.appShell.hidden=false;nowGuideMarkWorkspaceChanged();renderGate();return true})()`);
  await click('[data-g2-auto-site]');await wait("!g2AutoSitePending&&g2AutoSiteRecord()?.siteCheck?.target==='https://k-apple.ru/'");
  const live=await evaluate(`(()=>{const o=g2AutoSiteRecord().siteCheck;return{result:o.result,code:o.httpCode,days:o.certificate?.days,match:o.certificate?.match,trust:o.certificate?.trust,redirects:o.redirects,status:g2wStatus(g2wDef('domain')),evidence:g2AutoSiteRecord().verification.evidence?.chains?.length,issues:o.issues}})()`);
  await wait("nowGuideDisplayedPath.find(i=>i.id==='company-domain')?.status==='ready'");assert.equal((await navInspect()).displayed,'ready');
  assert.equal(live.result,'passed',JSON.stringify(live));assert.equal(live.code,200);assert(live.match&&live.trust);assert.equal(live.redirects,'passed');assert.equal(live.status,'ready');assert.equal(live.evidence,4);
  await page.call('Page.captureScreenshot',{format:'png',captureBeyondViewport:false}).then(r=>writeFileSync(app==='http://localhost:3000/'?'/private/tmp/guru-auto-https-installed.png':'/private/tmp/guru-auto-https-stage.png',Buffer.from(r.data,'base64')));
  console.log('PASS live API k-apple.ru '+JSON.stringify(live));
  if(app==='http://localhost:3000/')console.log('PASS working browser '+reopened.build);
  console.log('PASS navigator native async/manual confirmation,all status surfaces and next/progress,current step retained,5 refreshes coalesced,no full render/no duplicate/no data write');
  console.log('PASS browser native button/details,420px,auto confirmation/history/evidence/export,durable confirmed reopen,readiness/safety,company+2products,project/config late-response isolation,TTL/domain/config/certificate staleness; legacy/archive/product preservation');
 }finally{page?.close();if(context)await browser.call('Target.disposeBrowserContext',{browserContextId:context});browser.close()}
}

if(process.argv[2]==='--tls-child')await tlsChild(process.argv[3]);
else if(process.env.GURU_AUTO_HTTPS_BROWSER==='1')await browserTests();
else await nodeTests();

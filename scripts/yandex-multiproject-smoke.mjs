import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {createServer} from "node:http";
import {once} from "node:events";
const require=createRequire(import.meta.url);
const {createService,createHandler,REDIRECT,DIRECT_OAUTH_CLIENT_ID}=require("../yandex-webmaster.cjs");
assert.equal(DIRECT_OAUTH_CLIENT_ID,'0e01043f75a840678a965001504ba56e');
const values=new Map();
let holdBindingRead;
const vault={get:async k=>{
 const value=structuredClone(values.get(k)||null);
 if(holdBindingRead&&k.includes(':binding:v2:direct:')){
  const held=holdBindingRead; holdBindingRead=null; await held();
 }
 return value;
},set:async(k,v)=>values.set(k,structuredClone(v)),remove:async k=>values.delete(k)};
const config={clientId:'a'.repeat(32),applicationType:'user-authorization',redirectUri:REDIRECT};
const clock=Date.parse('2026-12-02T09:00:00Z');
let t=clock, oauth=0, events=[],deny=false,unauthorized=false,differentUser=false,mirror=false,multiple=false,failSecondClient=false,directModel="agency", holdReport;
const prj=(projectId,host,counter,account,campaignIds=[])=>({projectId,target:'https://'+host+'/',counter,account,campaignIds,products:[{productId:projectId+'-item',url:'https://'+host+'/product'}]});
const A=prj('project-a','a.example','100','advertiser-a',['1001']);
const B=prj('project-b','b.example','200','advertiser-b',['2001']);
const C=prj('project-c','c.example','300','advertiser-a',['1002']);
const request=async(url,opt)=>{
 const u=new URL(url),p=u.pathname;
 const h=opt.headers?.["Client-Login"]||"";
 events.push({endpoint:u.hostname+p,client:h});
 if(u.hostname==='oauth.yandex.ru'){
  oauth++;
  const b=new URLSearchParams(opt.body);
  const scope=b.get('code')==='wm'?'webmaster:hostinfo webmaster:verify':b.get('code')==='mt'?'metrika:read':'direct:api';
  return Response.json({access_token:'SYNTHETIC-only', refresh_token:'SYNTHETIC-refresh',expires_in:36000,token_type:'bearer',scope});
 }
 if(u.hostname==='login.yandex.ru')return Response.json({id:differentUser?'921':'920',login:differentUser?'other-yandex':'shared-user'});
 if(u.hostname==='api.webmaster.yandex.net'){
  if(p==='/v4/user')return Response.json({user_id:920});
  if(p.endsWith('/hosts'))return Response.json({hosts:['a','b','c'].map(x=>({host_id:'https:'+x+'.example:443',ascii_host_url:'https://'+x+'.example/',verified:true}))});
  if(p.endsWith('/recrawl/quota'))return Response.json({quota_remainder:1});
  if(p.endsWith('/recrawl/queue'))return Response.json({task_id:'12345678-1234-1234-1234-123456789012',quota_remainder:0},{status:202});
  if(p.endsWith('/verification'))return Response.json({verification_state:'VERIFIED'});
  if(p.endsWith('/summary'))return Response.json({searchable_pages_count:20});
  if(p.endsWith('/popular'))return Response.json({queries:[]});
  if(p.endsWith('/all/history')){
   const date=u.searchParams.get('date_to')||'2026-12-01';
   return Response.json({indicators:{TOTAL_SHOWS:[{date,value:p.includes('a.example')?100:200}],TOTAL_CLICKS:[{date,value:5}]}});
  }
  return Response.json({host_id:decodeURIComponent(p.split('/').at(-1)),verified:true,
    ...(mirror?{main_mirror:{host_id:'https:mirror.example:443',verified:true}}:{})});
 }
 if(u.hostname==='api-metrika.yandex.net'){
  if(unauthorized)return Response.json({}, {status:401});
  if(deny)return Response.json({}, {status:403});
  const counter=(i,domain)=>({id:i,site:domain,name:'Test counter',owner_login:'site-owner',time_zone_name:'Europe/Moscow'});
  if(p.endsWith('/counters'))return Response.json({counters:multiple?[counter(301,'c.example'),counter(302,'c.example')]:[counter(300,'c.example')]});
  if(p.endsWith('/counter/100'))return Response.json({counter:counter(100,'a.example')});
  if(p.endsWith('/counter/200'))return Response.json({counter:counter(200,'b.example')});
  if(p.endsWith('/counter/300'))return Response.json({counter:counter(300,'c.example')});
  if(p.endsWith('/goals'))return Response.json({goals:[{id:7,status:'Active'}]});
  const q=Object.fromEntries(u.searchParams);
  const totals=[Number(q.ids),20,...(q.metrics.includes('goal')?[4,4]:[])];
  return Response.json({query:{...q,ids:[Number(q.ids)],metrics:q.metrics.split(',')},totals,sampled:false,
    data:q.dimensions==='ym:s:startURLPath'?[{dimensions:[{name:'/product'}],metrics:[10,8,...(q.metrics.includes('goal')?[1,1]:[])]}]:[]});
 }
 if(u.hostname==='api.direct.yandex.com'){
  const b=JSON.parse(opt.body),path=p.split('/').at(-1);
  if(path==='clients')return Response.json({result:{Clients:[directModel==='agency'?
    {ClientId:830,Login:'agency-user',Type:'AGENCY',Currency:'RUB'}:{ClientId:81,Login:directModel==='readonly'?'guest-rep':'advertiser-a',Type:'CLIENT',Currency:'RUB',
      Representatives:[{Login:'advertiser-a',Role:'CHIEF'},{Login:'guest-rep',Role:'READONLY'}]}]}});
  if(path==='agencyclients'){
   assert.equal(h,'');
   const clients=[{ClientId:81,Login:'advertiser-a',Type:'SUBCLIENT',Currency:'RUB'},{ClientId:82,Login:'advertiser-b',Type:'SUBCLIENT',Currency:'RUB'}];
   const expected=b.params.SelectionCriteria.Logins?.[0];
   return Response.json({result:{Clients:clients.filter(c=>!expected||c.Login===expected).filter(c=>!failSecondClient||c.ClientId!==82)}});
  }
  if(path==='campaigns'){
    const ids=b.params.SelectionCriteria.Ids;
    if(directModel==='agency')assert(h==='advertiser-a'||h==='advertiser-b');
    else assert.equal(h,'');
    assert(ids.every(i=>h==='advertiser-b'?i===2001:i===1001||i===1002||i===1003));
    return Response.json({result:{Campaigns:ids.map(Id=>({Id,Name:'Synthetic',State:'ON'}))}});
  }
  if(path==='adgroups')return Response.json({result:{AdGroups:[]}});
  if(path==='ads')return Response.json({result:{Ads:[]}});
  if(holdReport)await holdReport();
  const id=b.params.SelectionCriteria.Filter[0].Values[0];
  const query=b.params.ReportType==='SEARCH_QUERY_PERFORMANCE_REPORT';
  return new Response(b.params.FieldNames.join('\t')+'\n'+(query?[id,'name','1','query',20,3,7,0]:
    [id,'name','1','8','SEARCH',20,3,7,0]).join('\t')+'\n');
 }
 throw Error('unexpected provider');
};
let service=createService({vault,request,now:()=>t,namespace:'synthetic-multi'});
await service.configure(config);
let holdOAuthConfig, oauthProviderCalls=0;
const oauthOnly=createService({now:()=>t,namespace:'synthetic-passport-oauth-diagnostics',
 vault:{...vault,get:async k=>{
   if(holdOAuthConfig&&k.endsWith(':application')){
     const held=holdOAuthConfig;holdOAuthConfig=null;await held();
   }
   return vault.get(k);
 },set:async(k,v)=>{if(v.tokens)throw Object.assign(Error('DO NOT EXPOSE private diagnostic'),{code:'vault_write_failed'});return vault.set(k,v);}},
 request:async(url,opt)=>{
   oauthProviderCalls++;
   if(new URL(url).hostname==='login.yandex.ru')return Response.json(opt.headers.Authorization==='OAuth SYNTHETIC-NO-LOGIN'?{id:'920'}:{id:'920',login:'test-actor'});
   assert.equal(new URL(url).hostname,'oauth.yandex.ru');
   const code=new URLSearchParams(opt.body).get('code');
   return Response.json({access_token:code==='bad-identity'?'SYNTHETIC-NO-LOGIN':'NOT-IN-DIAGNOSTICS',refresh_token:'ALSO-PRIVATE',expires_in:36000,token_type:'bearer',
     scope:code==='missing-grant'?'direct:api':'metrika:read'});
 }});
await oauthOnly.configure(config);
const oauthScope={...A,source:'metrika'};
const nextLink=()=>oauthOnly.passportConnect(oauthScope);
const oauthStatus=async()=>(await oauthOnly.passportStatus(oauthScope)).oauth;
const beginLink=link=>oauthOnly.begin(new URL(link.startUrl).searchParams.get('ticket'));
const attempt=async extra=>{
 const flow=beginLink(await nextLink()), url=new URL(flow.url);
 assert.equal(url.searchParams.get('scope'),'metrika:read');
 return {flow,params:new URLSearchParams({state:url.searchParams.get('state'),...extra})};
};
const expiredLink=await nextLink();
t=expiredLink.expiresAt+1;
assert.throws(()=>beginLink(expiredLink),/authorization_expired/);
assert.equal((await oauthStatus()).error,'authorization_expired');
const oldLink=await nextLink();
const newer=await nextLink();
const started=beginLink(newer);
assert.throws(()=>beginLink(oldLink),/authorization_expired/);
await assert.rejects(oauthOnly.callback(new URLSearchParams({state:new URL(started.url).searchParams.get('state'),error:'access_denied'}),started.binding),/authorization_denied/);
for(const [extra,code] of [[{error:'invalid_scope'},'invalid_scope'],[{error:'server_error'},'oauth_callback_failed'],
 [{},'invalid_code'],[{code:'missing-grant'},'permission_missing'],[{code:'bad-identity'},'account_identity_required'],
 [{code:'private'},'vault_write_failed']]){
 const {flow,params}=await attempt(extra);
 await assert.rejects(oauthOnly.callback(params,flow.binding),{code});
 const status=await oauthStatus();
 assert.deepEqual(Object.keys(status).sort(),['checkedAt','error','status']);
 assert.equal(status.error,code);
}
const wrongCookie=await attempt({code:'private'});
await assert.rejects(oauthOnly.callback(wrongCookie.params,'wrong-cookie'),/invalid_state/);
assert.equal((await oauthStatus()).error,'invalid_state');
assert.equal((await oauthOnly.passportStatus({...B,source:'metrika'})).oauth,undefined);
assert.equal((await oauthOnly.passportStatus(oauthScope)).status,'disconnected');
const inFlight=await attempt({code:'private'});
let notifyPrepare,releasePrepare;
const prepareEntered=new Promise(r=>{notifyPrepare=r;});
const prepareRelease=new Promise(r=>{releasePrepare=r;});
holdOAuthConfig=()=>{notifyPrepare();return prepareRelease;};
const nextAttempt=oauthOnly.passportConnect({...B,source:'metrika'});
await prepareEntered;
const beforeSuperseded=oauthProviderCalls;
const skipOld=assert.rejects(oauthOnly.callback(inFlight.params,inFlight.flow.binding),{code:'changed_connection'});
releasePrepare();
await nextAttempt;
await skipOld;
assert.equal(oauthProviderCalls,beforeSuperseded,'superseded callback queued behind prepare never exchanges a code');

t=clock;
console.log("PASS Passport OAuth reasons, safe retry, scope validation, project isolation, no secrets");

// Two OAuth tabs share a cookie jar. A later source must not overwrite
// the browser binding of an earlier request, in either callback order.
let oauthVaultReads=0;
const parallelOAuth=createService({vault:{...vault,get:async k=>{oauthVaultReads++;return vault.get(k);}},request,now:()=>t,namespace:'synthetic-parallel-passport'});
await parallelOAuth.configure(config);
const oauthModule=require('../yandex-webmaster.cjs'),previousHandler=oauthModule.handler;
oauthModule.handler=createHandler(parallelOAuth);
const parallelHandler=require('../api/yandex-callback.js');
const invokeOAuth=async(url,cookie='',method='GET',origin)=>{
 const u=new URL(url,REDIRECT),headers={};let body='';
 const res={setHeader:(k,v)=>headers[k]=v,end:value=>{body=value||'';}};
 await parallelHandler({url:u.pathname+u.search,method,headers:{host:'localhost:3000',cookie,origin}},res);
 return {status:res.statusCode,headers,body};
};
const jar=new Map(), browserCookie=()=>[...jar].map(row=>row.join('=')).join('; ');
const rememberCookie=value=>{
 const [name,secret]=value.split(';')[0].split('=');
 if(secret)jar.set(name,secret);else jar.delete(name);
};
const receipt=(project,source,link)=>parallelOAuth.passportStatus({...project,source,oauthAttempt:link.attemptId});
let previous;
for(const callbackOrder of [['metrika','direct'],['direct','metrika']]){
 const pending={};
 for(const source of ['metrika','direct']){
  const link=await parallelOAuth.passportConnect({...A,source});
  assert.match(link.attemptId,/^[\w-]{24}$/);
  const reads=oauthVaultReads,calls=events.length;
  assert.equal((await receipt(A,source,link)).oauth.status,'prepared');
  await assert.rejects(receipt(B,source,link),{code:'invalid_state'});
  if(previous)await assert.rejects(receipt(A,source,previous[source].link),{code:'changed_connection'});
  assert.deepEqual([oauthVaultReads,events.length],[reads,calls],"OAuth waiting must not read Keychain or the provider");
  for(let n=0;n<2;n++){
   const page=await invokeOAuth(link.startUrl,browserCookie());
   assert.equal(page.status,200,'opening or reloading a launch page must not consume the ticket');
   assert.match(page.body,/<form method="post">/);
   assert.equal(page.headers['Referrer-Policy'],'same-origin');
   assert(!page.headers.Location&&!page.headers['Set-Cookie']&&!page.body.includes(link.attemptId));
   assert.equal((await receipt(A,source,link)).oauth.status,'prepared');
  }
  const legacy=new URL(link.startUrl);legacy.searchParams.set('phase','start');
  assert.notEqual((await invokeOAuth(legacy.href)).status,303,'legacy GET cannot activate a Passport ticket');
  assert.equal((await invokeOAuth(link.startUrl,'','POST','https://foreign.example')).status,403);
  assert.equal((await invokeOAuth(link.startUrl,'','POST')).status,403);
  const response=await invokeOAuth(link.startUrl,browserCookie(),'POST',new URL(REDIRECT).origin);
  assert.equal(response.status,303);
  assert.equal(response.headers['Referrer-Policy'],'no-referrer');
  assert.match(response.headers['Set-Cookie'],/HttpOnly; SameSite=Lax; Path=\/api\/yandex-callback; Max-Age=600/);
  for(const method of ['GET','POST']){
   const repeat=await invokeOAuth(link.startUrl,browserCookie(),method,new URL(REDIRECT).origin);
   assert.equal(repeat.status,410);
   assert(!repeat.headers.Location&&!repeat.headers['Set-Cookie']);
   assert.doesNotMatch(repeat.body,/Подключить Яндекс Вебмастер/);
  }
  assert.equal((await receipt(A,source,link)).oauth.status,'started');
  rememberCookie(response.headers['Set-Cookie']);
  pending[source]={link,state:new URL(response.headers.Location).searchParams.get('state')};
 }
 for(const source of callbackOrder){
  const completed=await invokeOAuth(REDIRECT+'&'+new URLSearchParams({state:pending[source].state,code:source==='metrika'?'mt':'dr'}),browserCookie());
  assert.match(completed.body,/Авторизация сохранена/,source+' retains its own browser binding');
  rememberCookie(completed.headers['Set-Cookie']);
  const result=await receipt(A,source,pending[source].link);
  assert.equal(result.oauth.status,'authorized');
  assert.equal(result.authorizationStatus,'authorized');
  assert.equal(result.projectId,A.projectId);
  assert.equal(result.target,A.target);
  const payload=JSON.stringify(result);
  assert(!payload.includes('SYNTHETIC-only')&&!payload.includes(pending[source].state)&&!payload.includes(pending[source].link.attemptId));
 }
 assert.equal(jar.size,0);
 previous=pending;
}
const timedOut=await parallelOAuth.passportConnect({...A,source:'metrika'});
t=timedOut.expiresAt+1;
assert.equal((await invokeOAuth(timedOut.startUrl)).status,410);
assert.equal((await receipt(A,'metrika',timedOut)).oauth.error,'authorization_expired');
t=clock;
events=[];oauth=0;
oauthModule.handler=previousHandler;
console.log("PASS Passport launch GET is inert, same-origin POST is one-use, parallel callback cookies remain isolated");

const authorize=async(source,scope,code)=>{
 const link=await service.passportConnect({source,...scope});
 const b=service.begin(new URL(link.startUrl).searchParams.get('ticket'));
 const authorizeUrl=new URL(b.url);
 assert.equal(authorizeUrl.searchParams.get('client_id'),source==='direct'?DIRECT_OAUTH_CLIENT_ID:config.clientId);
 assert.equal(authorizeUrl.searchParams.get('redirect_uri'),REDIRECT);
 if(source==='direct')assert.equal(authorizeUrl.searchParams.get('scope'),'direct:api');
 const params=new URLSearchParams({state:authorizeUrl.searchParams.get('state'),code});
 await assert.rejects(service.callback(params,'not-the-browser'),/invalid_state/);
 const auth=await service.callback(params,b.binding);
 await assert.rejects(service.callback(params,b.binding),/invalid_state/);
 assert(!JSON.stringify(auth).includes('SYNTHETIC-only'));
 return auth;
};
const discover=(scope,source)=>service.passportDiscover({...scope,source});
const bind=(scope,source,proof)=>service.passportBind({...scope,source,proof});
const link=async(scope,source)=>{
 const found=await discover(scope,source);
 assert.equal(found.options.length,1,found.action);
 return (await bind(scope,source,found.options[0].token)).binding.id;
};
const fetch=(scope,source,bindingId)=>service.passportFetch({...scope,source,bindingId});
await authorize('webmaster',A,'wm');
await authorize('metrika',A,'mt');
await authorize('direct',A,'dr');
assert.equal((await service.passportStatus({...B,source:'metrika'})).account.login,'shared-user');
assert.equal((await service.passportStatus({...B,source:'metrika'})).binding,null);
const callsBefore=events.length;
await assert.rejects(fetch(B,'metrika',''),/binding_required/);
assert.equal(events.length,callsBefore);
const verify=(scope,source)=>service.passportDiscover({...scope,source,verifyOnly:true});
const snapshot=()=>JSON.stringify([...values]);
const beforeAccess=snapshot(), accessEvents=events.length;
const [wmRights,mtRights,drRights]=await Promise.all([verify(A,'webmaster'),verify(A,'metrika'),verify(B,'direct')]);
for(const packet of [wmRights,mtRights,drRights]){
 assert.equal(packet.verification.status,'available');
 assert(!('options' in packet) && !('datasets' in packet));
}
assert.deepEqual([wmRights.verification.resource.site,mtRights.verification.resource.id,drRights.verification.resource.account],
 [A.target,'100','advertiser-b']);
assert.equal(wmRights.account.id,mtRights.account.id);
assert.equal(mtRights.account.login,'shared-user');
assert.notEqual(mtRights.account.login,mtRights.verification.resource.account);
assert.equal(drRights.account.role,'AGENCY');
assert(!events.slice(accessEvents).some(e=>/\/(stat|reports|history|recrawl|wordstat)(\/|$)/.test(e.endpoint)));
assert.equal(snapshot(),beforeAccess,'permissions check must not store data, bindings or change credentials');
assert.equal((await service.passportStatus({...A,source:'metrika'})).binding,null);
await assert.rejects(verify({...A,counter:'200'},'metrika'),/resource_mismatch/);
deny=true;
await assert.rejects(verify(A,'metrika'),/permission_missing/);
deny=false;
multiple=true;
const mismatch=await verify({...C,counter:''},'metrika');
assert.equal(mismatch.verification.status,'ambiguous');
assert.equal(mismatch.verification.resource,null);
multiple=false;
assert.equal((await verify({...B,account:'unknown'},'direct')).verification.reason,'advertiser_not_delegated');
assert.equal(snapshot(),beforeAccess);
await assert.rejects(verify(A,'wordstat'),/invalid_source/);
unauthorized=true;
const beforeDenied=events.length;
await assert.rejects(verify(A,'metrika'),/authorization_revoked/);
assert.equal(events.length,beforeDenied+1,'401 must not attempt a grant rotation or retry');
unauthorized=false;
const beforeExpired=events.length;
t+=36000001;
const req={url:'/api/yandex-callback?integration=webmaster&phase=api',method:'POST',
 headers:{host:'localhost:3000',origin:'http://localhost:3000','content-type':'application/json','x-guru-webmaster':'1'},
 body:{...A,source:'metrika',action:'passport-discover',verifyOnly:true}};
const res={setHeader(){},end(data){this.payload=JSON.parse(data);}};
await createHandler(service)(req,res);
assert.equal(res.statusCode,400);
assert.equal(res.payload.error,'authorization_refresh_required');
assert.equal(events.length,beforeExpired,'expired grant must not trigger I/O');
assert.equal(snapshot(),beforeAccess);
t=clock;
console.log("PASS access instructions backend: detection only, exact resource/identity, missing or ambiguous rights, no reports or writes");
const wa=await link(A,'webmaster'),wb=await link(B,'webmaster');
const afterBindCalls=events.length;
await assert.rejects(verify({...A,bindingId:''},'webmaster'),/changed_connection/);
assert.equal(events.length,afterBindCalls);
assert.equal((await verify({...A,bindingId:wa},'webmaster')).bindingId,wa);
mirror=true;
await assert.rejects(discover(C,'webmaster'),/main_mirror_mismatch/);
mirror=false;
const ma=await link({...A,goal:'7'},'metrika'), mb=await link(B,'metrika');
multiple=true;
const amb=await discover({...C,counter:''},'metrika');
assert.equal(amb.action,'binding_ambiguous');
assert.equal(amb.options.length,2);
assert.equal((await service.passportStatus({...C,source:'metrika'})).binding,null);
await assert.rejects(bind(A,'metrika',amb.options[0].token),/binding_proof_invalid/);
await assert.rejects(bind({...C,counter:'300'},'metrika',amb.options[0].token),/binding_proof_invalid/);
const cd=await bind({...C,counter:''},'metrika',amb.options[1].token);
assert.equal(cd.binding.resource.id,'302');
await assert.rejects(bind(C,'metrika',amb.options[1].token),/binding_proof_invalid/);
const da=await link(A,'direct'),db=await link(B,'direct'),dc=await link(C,'direct');
const overlap={...B,account:A.account,campaignIds:A.campaignIds};
const reused=await discover(overlap,'direct');
assert.equal(reused.options.length,1);
await assert.rejects(bind(overlap,'direct',reused.options[0].token),/resource_in_other_project/);
assert.equal((await service.passportStatus({...B,source:'direct'})).binding.id,db);
assert.equal(oauth,3,'each service authorized once for all projects');
const recordCount=events.length;
for(const f of [
 ()=>fetch(A,'metrika',mb),()=>fetch({...A,counter:'200',goal:'7'},'metrika',ma),
 ()=>fetch({...A,goal:'7',products:B.products},'metrika',ma),()=>fetch({...A,account:B.account,campaignIds:B.campaignIds},'direct',da),
 ()=>fetch({...A,campaignIds:[...A.campaignIds,...C.campaignIds]},'direct',da),()=>fetch({...A,target:B.target},'webmaster',wa),
])await assert.rejects(f(),/binding_mismatch/);
assert.equal(events.length,recordCount,'tampered requests never leave the server');
const p=await Promise.all([fetch({...A,goal:'7'},'metrika',ma),fetch(B,'metrika',mb)]);
assert.deepEqual(p.map(x=>x.datasets.map(d=>[d.scope,d.metrics.traffic])),[[['',100],['project-a-item',10]],[['',200],['project-b-item',10]]]);
assert.equal((await fetch(A,'webmaster',wa)).datasets[0].metrics.organicImpressions,100);
assert.equal((await fetch(B,'webmaster',wb)).datasets[0].metrics.organicImpressions,200);
assert.equal((await service.data({...B,stepIds:['s33']})).hostId,'https:b.example:443');
assert.equal((await fetch(A,'direct',da)).datasets[0].details.perf[0][0],'1001');
assert.equal((await fetch(B,'direct',db)).datasets[0].details.perf[0][0],'2001');
assert.equal((await fetch(C,'direct',dc)).datasets[0].details.perf[0][0],'1002');
const pre=events.length;
await fetch(A,'direct',da);await fetch(B,'direct',db);
assert.equal(events.length,pre,'isolated cache retained on revisit');
t+=61000;
deny=true;
await assert.rejects(service.passportFetch({...B,source:'metrika',bindingId:mb,manual:true}),/permission_missing/);
assert.equal((await service.passportStatus({...B,source:'metrika'})).binding.access,'forbidden');
assert.equal((await service.passportStatus({...A,source:'metrika'})).binding.access,'available');
deny=false;
differentUser=true;
await assert.rejects(authorize('metrika',A,'mt'),/account_mismatch/);
differentUser=false;
await authorize('metrika',B,'mt');
assert.equal((await service.passportStatus({...B,source:'metrika'})).binding.id,mb);
assert.equal((await discover(B,'metrika')).binding.access,'available');
service=createService({vault,request,now:()=>t,namespace:'synthetic-multi'});
assert.equal((await service.passportStatus({...B,source:'metrika'})).binding.id,mb);
assert.equal((await service.passportStatus({...B,source:'direct'})).account.role,'AGENCY');
failSecondClient=true;
assert.equal((await discover(B,'direct')).action,'advertiser_not_delegated');
failSecondClient=false;
const changed={...A,campaignIds:['1001','1003']};
const replace=await discover(changed,'direct');
assert.equal(replace.options.length,1);
let entered,released;
const atProvider=new Promise(r=>entered=r);
const providerResume=new Promise(r=>released=r);
holdReport=()=>{entered();return providerResume;};
t+=61000;
const running=service.passportFetch({...A,source:'direct',bindingId:da,manual:true});
await atProvider;
let rebound=false;
const rebinding=bind(changed,'direct',replace.options[0].token).then(x=>{rebound=true;return x;});
await new Promise(r=>setTimeout(r,10));
assert.equal(rebound,false,'binding and its in-flight statistics are serialized on the grant lock');
released();holdReport=null;
assert.equal((await running).connectionId,da);
assert.notEqual((await rebinding).binding.id,da);
const currentBinding=(await service.passportStatus({...A,source:'direct'})).binding.id;
const restoreOption=(await discover(A,'direct')).options[0];
let finishBindingRead,bindingReadEntered;
const bindingReadReady=new Promise(r=>{bindingReadEntered=r;});
const resumeBindingRead=new Promise(r=>{finishBindingRead=r;});
holdBindingRead=()=>{bindingReadEntered();return resumeBindingRead;};
const duringRebind=verify({...changed,bindingId:currentBinding},'direct');
const rejectedStale=assert.rejects(duringRebind,/changed_connection/);
await bindingReadReady;
await bind(A,'direct',restoreOption.token);
const beforeStaleRead=events.length;
finishBindingRead();
await rejectedStale;
assert.equal(events.length,beforeStaleRead,'rebind between initial vault read and lock blocks all permission I/O');
await assert.rejects(fetch(A,'direct',da),/binding_mismatch/);

const central=service;
const legacyService=createService({vault,request,now:()=>t,namespace:'synthetic-adopt'});
service=legacyService;
await service.configure(config);
const legacyTicket=await service.prepare(A);
const legacyBegin=service.begin(new URL(legacyTicket.startUrl).searchParams.get('ticket'));
await service.callback(new URLSearchParams({state:new URL(legacyBegin.url).searchParams.get('state'),code:'wm'}),legacyBegin.binding);
const beforeLegacyVerify=snapshot();
assert.equal((await verify(A,'webmaster')).verification.status,'available');
assert.equal((await service.status(A)).sharedAccount,undefined);
assert.equal(snapshot(),beforeLegacyVerify,'read-only check must not adopt a legacy grant');
const staleLegacyTicket=await service.prepare(A);
mirror=true;
await assert.rejects(discover(A,'webmaster'),/main_mirror_mismatch/);
mirror=false;
assert.equal((await service.status(A)).sharedAccount,true);
const sharedB=await link(B,'webmaster');
await assert.rejects(service.disconnect(A),/shared_read_only/);
await assert.rejects(service.prepare(A),/shared_read_only/);
const staleLegacy=service.begin(new URL(staleLegacyTicket.startUrl).searchParams.get('ticket'));
await assert.rejects(service.callback(new URLSearchParams({state:new URL(staleLegacy.url).searchParams.get('state'),code:'wm'}),staleLegacy.binding),/shared_read_only/);
assert.equal((await fetch(B,'webmaster',sharedB)).datasets[0].metrics.organicImpressions,200);
assert.equal((await service.status(B)).sharedReadOnly,true);
await assert.rejects(service.recrawl({...B,connectionId:sharedB,urls:[B.target+'product']}),/shared_read_only/);
const callsBeforeReuse=events.length;
const reusedLegacy=await service.passportDiscover({...A,source:'webmaster',reuseLegacy:true});
assert.equal(reusedLegacy.reused,true);
assert.equal(reusedLegacy.binding.resource.site,A.target);
assert(!events.slice(callsBeforeReuse).some(e=>/\/(stat|reports|history|recrawl|wordstat)(\/|$)/.test(e.endpoint)));
const sharedA=reusedLegacy.binding.id;
assert.equal((await service.passportDiscover({...A,source:'webmaster',reuseLegacy:true})).binding.id,sharedA);
assert.equal((await service.status(A)).sharedReadOnly,false);
const writable=await service.recrawl({...A,connectionId:sharedA,urls:[A.target+'product']});
assert.equal(writable.results[0].status,'queued');
assert.equal(writable.connectionId,sharedA);
service=central;
directModel="advertiser";
const own=createService({vault,request,now:()=>t,namespace:'synthetic-own'});
await own.configure(config);
const former=service;
service=own;
await authorize('direct',A,'dr');
assert.equal((await discover(B,'direct')).action,'advertiser_outside_account');
const single=await link(A,'direct');
assert.equal((await fetch(A,'direct',single)).datasets.length,1);
directModel="readonly";
service=createService({vault,request,now:()=>t,namespace:'synthetic-direct-guest'});
await service.configure(config);
const guest={...A,account:'81'};
await authorize('direct',guest,'dr');
const guestRights=await verify(guest,'direct');
assert.equal(guestRights.account.login,'guest-rep');
assert.equal(guestRights.account.representativeRole,'READONLY');
service=former;
assert([...values.values()].filter(r=>r.tokens&&r.source).every(v=>!v.projectId));
console.log("PASS multi-project server: shared grant, two sites/counters and advertisers, disjoint campaigns, ambiguity, same-origin proof, denied tampering pre-I/O, renewal/revoke/restart and legacy Gate 2");

const fixtureSecret="SYNTHETIC-only-direct-secret";
const priorSlots=new Map([...values].map(([key,value])=>[key,structuredClone(value)]));
let directNow=clock, directTokenRequests=0;
const isolatedDirect=createService({vault,namespace:'synthetic-direct-credential',now:()=>directNow,
 request:async(url,opt)=>{
   if(new URL(url).hostname==='oauth.yandex.ru'){
     const form=new URLSearchParams(opt.body);
     ++directTokenRequests;
     assert.equal(form.get('client_id'),DIRECT_OAUTH_CLIENT_ID);
     if(form.get('grant_type')==='authorization_code'){
       assert(form.get('code_verifier'));
       assert.equal(form.get('redirect_uri'),REDIRECT);
       assert.equal(form.has('client_secret'),false);
     }else{
       assert.equal(form.get('grant_type'),'refresh_token');
       assert.equal(form.get('client_secret'),fixtureSecret);
     }
   }
   return request(url,opt);
 }});
assert.equal((await isolatedDirect.passportStatus({...guest,source:'direct'})).clientId,DIRECT_OAUTH_CLIENT_ID);
await assert.rejects(isolatedDirect.configure({...config,clientId:DIRECT_OAUTH_CLIENT_ID}),{code:'invalid_client_id'});
await assert.rejects(isolatedDirect.passportConnect({...guest,source:'direct',clientId:config.clientId}),{code:'invalid_client_id'});
await assert.rejects(isolatedDirect.passportConnect({...guest,source:'metrika',clientId:DIRECT_OAUTH_CLIENT_ID}),{code:'client_not_configured'});
const directLink=await isolatedDirect.passportConnect({...guest,source:'direct'});
const directFlow=isolatedDirect.begin(new URL(directLink.startUrl).searchParams.get('ticket'),true);
const directURL=new URL(directFlow.url);
assert.equal(directURL.searchParams.get('client_id'),DIRECT_OAUTH_CLIENT_ID);
assert.equal(directURL.searchParams.get('scope'),'direct:api');
assert.equal(directURL.searchParams.get('redirect_uri'),REDIRECT);
assert.equal(directURL.searchParams.get('code_challenge_method'),'S256');
await isolatedDirect.callback(new URLSearchParams({state:directURL.searchParams.get('state'),code:'dr'}),directFlow.binding);
const directInput={...guest,source:'direct'};
const candidate=await isolatedDirect.passportDiscover(directInput);
await isolatedDirect.passportBind({...directInput,proof:candidate.options[0].token});
directNow+=36000001;
await assert.rejects(isolatedDirect.passportDiscover(directInput),{code:'direct_oauth_secret_required'});
assert.equal(directTokenRequests,1);
await assert.rejects(isolatedDirect.setDirectClientSecret('invalid secret'),{code:'invalid_direct_client_secret'});
await isolatedDirect.setDirectClientSecret(fixtureSecret);
assert.equal((await isolatedDirect.passportDiscover(directInput)).binding.access,'available');
assert.equal(directTokenRequests,2);
assert(!JSON.stringify(await isolatedDirect.passportStatus(directInput)).includes(fixtureSecret));
const directAccount=[...values.keys()].find(key=>!priorSlots.has(key)&&key.endsWith(':account:v2:direct'));
const displaced={...values.get(directAccount),clientId:config.clientId};
await vault.set(directAccount,displaced);
const displacedStatus=await isolatedDirect.passportStatus(directInput);
assert.equal(displacedStatus.clientId,DIRECT_OAUTH_CLIENT_ID);
assert.equal(displacedStatus.status,'reauthorize');
const eventsBeforeDisplaced=events.length;
await assert.rejects(isolatedDirect.passportDiscover(directInput),{code:'direct_oauth_client_changed'});
await assert.rejects(isolatedDirect.passportDiscover({...directInput,verifyOnly:true}),{code:'direct_oauth_client_changed'});
await assert.rejects(isolatedDirect.passportFetch({...directInput,bindingId:displacedStatus.binding.id}),{code:'direct_oauth_client_changed'});
assert.equal(events.length,eventsBeforeDisplaced);
assert.deepEqual(values.get(directAccount),displaced);
for(const [key,value]of priorSlots)assert.deepEqual(values.get(key),value);
await isolatedDirect.configure(config);
for(const source of ['webmaster','metrika'])
  await assert.rejects(isolatedDirect.passportConnect({...guest,source,clientId:DIRECT_OAUTH_CLIENT_ID}),{code:'invalid_client_id'});
console.log("PASS dedicated Direct OAuth client, PKCE without secret, isolated vault refresh and unchanged existing accounts");

const proofProject={projectId:'passport-direct-domain',source:'direct',target:A.target,catalogV2:true,v7:true};
const directReports=[], auditVault=new Map();let changedOldAd=false, lostHistoricalAd=false;
const campaignTsv=({FieldNames,ReportName,SelectionCriteria:{DateFrom,DateTo}}, rows, count=rows.length) =>
  ['"'+ReportName+' ('+DateFrom+' - '+DateTo+')"',FieldNames.join('\t'),...rows.map(row=>row.join('\t')),
    'Total rows: '+count].join('\n')+'\n';
let domainTime=clock;
const domainService=createService({namespace:'passport-direct-domain-fixture',now:()=>domainTime,
 vault:{get:async k=>structuredClone(auditVault.get(k)||null),set:async(k,v)=>auditVault.set(k,structuredClone(v)),
   remove:async k=>auditVault.delete(k)},
 request:async(url,opt)=>{
   const u=new URL(url);
   if(u.hostname==='oauth.yandex.ru')return request(url,opt);
   const payload=JSON.parse(opt.body),p=u.pathname.split('/').at(-1);
   if(p==='clients')return Response.json({result:{Clients:[{ClientId:777,Login:'domain-owner',Type:'CLIENT',Currency:'RUB'}]}});
   if(p==='campaigns'){
     const ids=payload.params.SelectionCriteria.Ids||[111,222];
     return Response.json({result:{Campaigns:ids.map(Id=>({Id,Name:'Synthetic campaign',State:'ON'}))}});
   }
   if(p==='ads'){
     const ads=[
       {Id:11,CampaignId:111,AdGroupId:1111,TextAd:{Href:A.target+'one?utm_source=direct'}},
       {Id:12,CampaignId:111,AdGroupId:1111,TextAd:{Href:A.target+'gifts'}},
       {Id:13,CampaignId:111,AdGroupId:1111,TextAd:{Href:A.target+'service'}},
       {Id:14,CampaignId:111,AdGroupId:1111,TextAd:{Href:'https://foreign.invalid/one'}},
       {Id:15,CampaignId:222,AdGroupId:2222,TextAd:{Href:'https://foreign.invalid/'}},
     ];
     return Response.json({result:{Ads:ads.filter(a=>payload.params.SelectionCriteria.CampaignIds.includes(a.CampaignId))}});
   }
   if(p==='changes'){
     assert.equal(payload.method,'check');
     assert.deepEqual(payload.params.AdIds,[11,12,13,14]);
     assert.deepEqual(payload.params.FieldNames,['AdIds']);
     return Response.json({result:{Timestamp:'2026-12-02T09:00:00Z',
       ...(changedOldAd&&payload.params.Timestamp==='2026-10-24T21:00:00Z'?{Modified:{AdIds:[14]}}:{})}});
   }
   assert.equal(p,'reports');
   const {SelectionCriteria,FieldNames}=payload.params;
   directReports.push([payload.params.ReportType,SelectionCriteria.DateFrom,SelectionCriteria.DateTo]);
   assert.deepEqual(SelectionCriteria.Filter.map(x=>[x.Field,x.Values]),[['CampaignId',['111']]]);
   const original=SelectionCriteria.DateFrom==='2026-10-25';
   const impressions=original?10:20;
   if(payload.params.ReportType==='CAMPAIGN_PERFORMANCE_REPORT'){
     assert.equal(opt.headers['Accept-Language'],'en');
     assert.equal(opt.headers.skipReportSummary,undefined);
     assert.equal(opt.headers.skipReportHeader,undefined);
     return new Response(campaignTsv(payload.params,[[111,1005+impressions,8,'104.05']]));
   }
   const ad=(id,shows,cost)=>[111,'Synthetic campaign',1111,id,'SEARCH',shows,2,cost,'--',SelectionCriteria.DateFrom];
   return new Response(campaignTsv(payload.params,[ad(11,impressions,4),ad(11,impressions,4),ad(12,5,'--'),
     ad(13,0,0),ad(14,1000,100),...(lostHistoricalAd&&original?[ad(21,5,7)]:[])]));
 }});
const proofLaunch=await domainService.passportConnect(proofProject);
const proofFlow=domainService.begin(new URL(proofLaunch.startUrl).searchParams.get('ticket'),true);
await domainService.callback(new URLSearchParams({state:new URL(proofFlow.url).searchParams.get('state'),code:'dr'}),proofFlow.binding);
const accessBefore=await domainService.passportDiscover({...proofProject,verifyOnly:true});
assert.equal(accessBefore.verification.status,'available');
assert.equal((await domainService.passportStatus(proofProject)).binding,null);
assert.deepEqual(accessBefore.verification.resource.projectCampaigns,['111']);
const domainOption=(await domainService.passportDiscover(proofProject)).options[0];
assert.deepEqual(domainOption.resource.projectCampaigns,['111']);
await assert.rejects(domainService.passportBind({...proofProject,projectId:'other',proof:domainOption.token}),/binding_proof_invalid/);
const domainBind=await domainService.passportBind({...proofProject,proof:domainOption.token});
assert.deepEqual(domainBind.binding.campaignIds,['111']);
assert.equal((await domainService.passportStatus({...proofProject,checkScope:true})).scopeMatches,true);
const evalPlan={change:'2026-11-01',before:{start:'2026-10-25',end:'2026-10-31'},
 after:{start:'2026-11-02',end:'2026-11-08'}};
const adsScopes=['one','category:gifts','service','unknown'];
const assessmentInput={...proofProject,bindingId:domainBind.binding.id,assessmentOnly:true,
  evaluation:evalPlan,products:adsScopes.map(productId=>({productId,url:A.target+productId.split(':').at(-1),evaluation:evalPlan})),
  productBatch:adsScopes};
const measured=await domainService.passportFetch(assessmentInput);
assert.deepEqual(directReports,[
  ['CAMPAIGN_PERFORMANCE_REPORT','2026-10-25','2026-10-31'],['CAMPAIGN_PERFORMANCE_REPORT','2026-11-02','2026-11-08'],
  ['AD_PERFORMANCE_REPORT','2026-10-25','2026-10-31'],['AD_PERFORMANCE_REPORT','2026-11-02','2026-11-08']]);
assert.equal(measured.assessment.find(x=>x.scope===''&&x.role==='after').row.metrics.impressions,1025);
assert.equal(measured.assessment.find(x=>x.scope==='one'&&x.role==='baseline').row.metrics.impressions,10);
assert.equal(measured.assessment.find(x=>x.scope==='one'&&x.role==='after').row.metrics.impressions,20);
assert.equal(measured.assessment.find(x=>x.scope==='category:gifts'&&x.role==='after').row.metrics.cost,undefined);
assert.equal(measured.assessment.find(x=>x.scope==='service'&&x.role==='after').row.metrics.impressions,0);
assert(!measured.assessment.some(x=>x.scope==='unknown'));
await assert.rejects(domainService.passportDiscover({...proofProject,verifyOnly:true,account:'domain-owner',campaignIds:['222'],
  bindingId:domainBind.binding.id}),/binding_mismatch/);
domainTime+=5000;changedOldAd=true;
const changedURL=await domainService.passportFetch({...assessmentInput,manual:true});
assert(changedURL.assessment.some(x=>x.scope===''&&x.role==='baseline'));
assert.equal(changedURL.assessmentErrors.one,'direct_history_unconfirmed');
assert(changedURL.assessment.some(x=>x.scope==='one'&&x.role==='after'));
assert(!changedURL.assessment.some(x=>x.scope&&x.role==='baseline'));
domainTime+=5000;changedOldAd=false;lostHistoricalAd=true;
const lostAd=await domainService.passportFetch({...assessmentInput,manual:true});
assert(!lostAd.assessment.some(x=>x.scope&&x.role==='baseline'));
assert(lostAd.assessment.some(x=>x.scope==='category:gifts'&&x.role==='after'));
await assert.rejects(domainService.passportFetch({...proofProject,account:'domain-owner',campaignIds:['222'],
  bindingId:domainBind.binding.id,assessmentOnly:true,evaluation:evalPlan}),/binding_mismatch/);
console.log("PASS Passport Direct domain proof, isolated binding, exact windows, historical URL coverage, category and service, dedup and no substitute zero");

const managedProject={...proofProject,projectId:'passport-direct-managed',account:'managed-advertiser',campaignIds:['444']};
const manageReads=[];let attributionMode="";
let wrongManagedIdentity=false, wrongReportIdentity=false, managedAdModified=false, reportEmpty=false, managedTime=clock;
let companyMode='activity', inventoryFailure=false;
let pagePending=false;
const longAd='1922100362207279900';
const managedService=createService({namespace:'passport-direct-managed-fixture',vault,now:()=>managedTime,
 request:async(url,opt)=>{
   const u=new URL(url),p=u.pathname.split('/').at(-1);
   if(u.hostname==='oauth.yandex.ru')return request(url,opt);
   const payload=JSON.parse(opt.body),who=opt.headers?.['Client-Login'];
   manageReads.push([p,who||'',payload.params?.ReportType]);
   if(p==='clients'){
     if(!who)return Response.json({result:{Clients:[{ClientId:777,Login:'manager',Type:'CLIENT',Currency:'RUB',
       Representatives:[{Login:'manager',Role:'CHIEF'}]}]}});
     assert.equal(who,'managed-advertiser');
     return Response.json({result:{Clients:[{ClientId:wrongManagedIdentity?777:778,Login:'managed-advertiser',Type:'CLIENT',Currency:'RUB'}]}});
   }
   assert.equal(who,'managed-advertiser');
   if(p==='campaigns'){
     assert.deepEqual(payload.params.SelectionCriteria.Ids,[444]);
     return Response.json({result:{Campaigns:[{Id:444,Name:'Synthetic campaign',State:'ON'}]}});
   }
   if(p==='ads'&&inventoryFailure)return Response.json({}, {status:403});
   if(p==='ads')return Response.json({result:{Ads:[{Id:JSON.rawJSON(longAd),CampaignId:444,AdGroupId:44,
     ResponsiveAd:{Href:A.target+'one'}}]}});
   if(p==='changes'){
     assert.match(opt.body,new RegExp('"AdIds":\\['+longAd+'\\]'));
     return Response.json({result:{Timestamp:'2026-12-02T09:00:00Z',
       ...(managedAdModified?{Modified:{AdIds:[JSON.rawJSON(longAd)]}}:{})}});
   }
   assert.equal(p,'reports');
   const {SelectionCriteria,FieldNames}=payload.params;
   assert.deepEqual(SelectionCriteria.Filter,[{Field:'CampaignId',Operator:'IN',Values:['444']},
     {Field:'ClientLogin',Operator:'EQUALS',Values:['managed-advertiser']}]);
   assert.equal(FieldNames.at(-1),'ClientLogin');
   const login=wrongReportIdentity?'another-advertiser':'managed-advertiser';
   if(payload.params.ReportType==='CAMPAIGN_PERFORMANCE_REPORT'){
     if(companyMode==='error')return Response.json({}, {status:502});
     if(companyMode==='pending')return Response.json({}, {status:201,headers:{retryIn:'30'}});
     const rows=companyMode==='empty'||companyMode==='truncated'?[]:
       [[444,20,3,companyMode==='partial'?'--':'7.00',login]];
     return new Response(campaignTsv(payload.params,rows,companyMode==='truncated'?1:rows.length));
   }
   if(pagePending==='rate_limit'){managedTime+=5000;return Response.json({}, {status:429});}
   if(pagePending)return Response.json({}, {status:201,headers:{retryIn:'30'}});
   const leaf=(group,ad,network,impressions,clicks,cost,day=SelectionCriteria.DateFrom)=>
     [444,'Synthetic',group,ad,network,impressions,clicks,cost,0,day,login];
   const rows=reportEmpty?[]:attributionMode?[
     leaf(44,longAd,'SEARCH',20,3,'7.00'),
     ...(attributionMode==='unreconciled'?[leaf(44,'--','SEARCH',20,3,'7.00')]:[]),
     leaf(44,longAd,'AD_NETWORK',80,8,'8.00'),leaf(55,'--','SEARCH',50,5,'50.00'),
   ]:[leaf(44,longAd,'SEARCH',20,3,'7.00')];
   return new Response(campaignTsv(payload.params,rows));
 }});
const managedLaunch=await managedService.passportConnect(managedProject);
const managedFlow=managedService.begin(new URL(managedLaunch.startUrl).searchParams.get('ticket'),true);
await managedService.callback(new URLSearchParams({state:new URL(managedFlow.url).searchParams.get('state'),code:'dr'}),managedFlow.binding);
wrongManagedIdentity=true;
await assert.rejects(managedService.passportDiscover({...managedProject,verifyOnly:true}),/advertiser_not_delegated/);
assert.equal(manageReads.some(([kind])=>kind==='campaigns'),false);
wrongManagedIdentity=false;
const managedPermission=await managedService.passportDiscover({...managedProject,verifyOnly:true});
assert.equal(managedPermission.verification.resource.id,'778');
assert.equal((await managedService.passportStatus(managedProject)).binding,null);
const managedOption=(await managedService.passportDiscover(managedProject)).options[0];
assert.equal(managedOption.resource.managed,true);
const managedBound=await managedService.passportBind({...managedProject,proof:managedOption.token});
assert.equal(managedBound.binding.projectMode,'managed');
const readManaged={...managedProject,account:'',campaignIds:[],bindingId:managedBound.binding.id,assessmentOnly:true,
  evaluation:evalPlan,products:[{productId:'one',url:A.target+'one',evaluation:evalPlan}],productBatch:['one']};
assert.equal((await managedService.passportStatus({...readManaged,checkScope:true})).scopeMatches,true);
const managedPayload=await managedService.passportFetch(readManaged);
assert(!managedPayload.legacyProjection);
assert.equal(managedPayload.assessment.find(x=>x.scope==='one'&&x.role==='after').row.metrics.cost,7);
await assert.rejects(managedService.passportFetch({...readManaged,account:'another-advertiser'}),/binding_mismatch/);
managedTime+=5000;wrongReportIdentity=true;
const managedMismatch=await managedService.passportFetch({...readManaged,manual:true});
assert.equal(managedMismatch.action,'api_schema');
assert.equal(managedMismatch.assessment.length,0);
managedTime+=5000;wrongReportIdentity=false;managedAdModified=true;
const movedAt=manageReads.length;
const managedMoved=await managedService.passportFetch({...readManaged,manual:true});
assert(!manageReads.slice(movedAt).some(([, ,type])=>type==='AD_PERFORMANCE_REPORT'));
assert.equal(managedMoved.assessmentErrors.one,'direct_history_unconfirmed');
assert.equal(managedMoved.assessment.length,2);
assert(managedMoved.assessment.every(row=>!row.scope&&row.row.method.report==='CAMPAIGN_PERFORMANCE_REPORT'));
const history={campaign:'444',group:'44',ad:longAd,owner:'one',url:A.target+'one',start:'2026-10-25',end:'2026-11-08',source:'xlsx'};
managedTime+=5000;
const restored=await managedService.passportFetch({...readManaged,directOwnership:[history],manual:true});
assert.equal(restored.assessment.find(row=>row.scope==='one'&&row.role==='after').row.metrics.impressions,20);
assert.deepEqual(restored.directOwnership,[history]);
managedTime+=5000;
const conflicting=await managedService.passportFetch({...readManaged,directOwnership:[history,{...history,ad:'',owner:'other',url:A.target+'other'}],manual:true});
assert(!conflicting.assessment.some(row=>row.scope==='one'));
assert.equal(conflicting.assessmentErrors.one,'direct_history_unconfirmed');
managedTime+=5000;managedAdModified=false;
const contradicted=await managedService.passportFetch({...readManaged,directOwnership:[{...history,url:A.target+'other'}],manual:true});
assert(!contradicted.assessment.some(row=>row.scope==='one'));
managedTime+=5000;
const offBatchOwner=await managedService.passportFetch({...readManaged,products:[
  {productId:'one',url:A.target+'different',evaluation:evalPlan},
  {productId:'other',url:A.target+'one'}],
  productBatch:['one'],directOwnership:[{...history,url:''}],manual:true});
assert(!offBatchOwner.assessment.some(row=>row.scope==='one'));
assert.equal(offBatchOwner.assessmentErrors.one,'direct_history_unconfirmed');
managedTime+=5000;managedAdModified=true;
const sameIdNewHref=await managedService.passportFetch({...readManaged,directOwnership:[{...history,url:A.target+'other'}],manual:true});
assert.equal(sameIdNewHref.assessment.find(row=>row.scope==='one'&&row.role==='after').row.metrics.impressions,20);
managedTime+=5000;
const campaignOnly=await managedService.passportFetch({...readManaged,products:[{productId:'one',url:'',evaluation:evalPlan}],
  directOwnership:[{...history,group:'',ad:''}],manual:true});
assert(!campaignOnly.assessment.some(row=>row.scope==='one'));
attributionMode='multi';managedAdModified=true;managedTime+=5000;
const proofDay1=evalPlan.before.start,proofDay2=evalPlan.after.start;
const proofRows=[
  {...history,ad:'',owner:'other',category:'other-category',url:'',start:proofDay1,end:proofDay1},
  {...history,ad:'',category:'gifts',url:'',start:proofDay2,end:proofDay2},
  {...history,group:'55',ad:'',owner:'other',category:'other-category',url:''},
];
const multijob={...readManaged,products:[
  {productId:'one',url:A.target+'shared',sharedLanding:true,evaluation:evalPlan},
  {productId:'other',url:A.target+'shared',sharedLanding:true,evaluation:evalPlan},
  {productId:'category:gifts',url:'',evaluation:evalPlan}],
  productBatch:['one','other','category:gifts'],directOwnership:proofRows,manual:true};
const multi=await managedService.passportFetch(multijob);
const product=multi.assessment.find(x=>x.scope==='one'&&x.role==='after').row.metrics;
assert.equal(product.impressions,100);assert.equal(product.clicks,11);assert.equal(product.cost,15);
assert.equal(product.searchImpressions,20);assert.equal(product.networkImpressions,80);
assert.equal(product.searchCpc,7/3);assert.equal(product.networkCpc,1);
assert.equal(product.ctr,11);assert.equal(product.cpc,15/11);assert.equal(product.cpm,150);
assert.equal(multi.assessment.find(x=>x.scope==='category:gifts'&&x.role==='after').row.metrics.cost,15);
assert.equal(multi.assessment.find(x=>x.scope==='other'&&x.role==='after').row.metrics.cost,50);
assert.equal(multi.assessment.find(x=>x.scope==='other'&&x.role==='baseline').row.metrics.cost,65);
assert(!multi.assessment.some(x=>x.scope==='one'&&x.role==='baseline'));
assert(multi.directOwnership.every(x=>x.group));
managedTime+=5000;
const offBatchShared=await managedService.passportFetch({...multijob,productBatch:['other'],
  directOwnership:[proofRows[2],{...history,owner:'one',source:'direct-url'}]});
assert(!offBatchShared.assessment.some(x=>x.scope));
assert.equal(offBatchShared.assessmentErrors.other,'direct_history_unconfirmed');
managedTime+=5000;attributionMode='unreconciled';
const incompleteScope=await managedService.passportFetch(multijob);
assert(!incompleteScope.assessment.some(x=>x.scope));
assert.equal(incompleteScope.assessmentErrors.one,'partial_statistics');
attributionMode='';
managedTime+=5000;managedAdModified=false;reportEmpty=true;companyMode='empty';
const managedEmpty=await managedService.passportFetch({...readManaged,manual:true});
assert.equal(managedEmpty.assessment.length,2);
assert(managedEmpty.assessment.every(row=>!row.scope&&row.row.metrics.clicks===0&&
  row.row.metrics.impressions===0&&row.row.metrics.cost===0&&row.row.metrics.ctr===undefined));
const freshPlan={change:'2026-11-24',before:{start:'2026-11-22',end:'2026-11-23'},
  after:{start:'2026-11-30',end:'2026-12-01'}};
const companyOnly={...readManaged,evaluation:freshPlan,productBatch:[],products:[],manual:true};
managedTime+=5000;
const companyStart=manageReads.length;
const fresh=await managedService.passportFetch(companyOnly);
assert.equal(fresh.assessmentErrors[''],'direct_statistics_settling');
assert.deepEqual(fresh.assessment.map(x=>x.role),['baseline']);
assert(!manageReads.slice(companyStart).some(([p])=>['ads','changes'].includes(p)));
for(const [mode,expected]of [['truncated','partial_statistics'],['partial','partial_statistics'],
  ['error','api_unavailable'],['pending','report_pending']]){
  managedTime+=5000;companyMode=mode;
  const rejected=await managedService.passportFetch({...companyOnly,verifyOnly:true});
  assert.equal(rejected.action,expected);assert.equal(rejected.assessment.length,0);
}
managedTime+=5000;companyMode='activity';inventoryFailure=true;
const independent=await managedService.passportFetch({...readManaged,manual:true});
assert.equal(independent.assessmentErrors.one,'direct_access_required');
assert.equal(independent.assessment.length,2);assert(independent.assessment.every(row=>row.scope===''));
managedTime+=5000;companyMode='empty';
const uncached={...companyOnly,manual:false};
const settlingPacket=await managedService.passportFetch(uncached);
assert.equal(settlingPacket.assessmentErrors[''],'direct_statistics_settling');
assert.deepEqual(settlingPacket.assessment.map(x=>x.role),['baseline']);
managedTime+=5000;companyMode='activity';
const nextPacket=await managedService.passportFetch(uncached);
assert.equal(nextPacket.assessmentErrors[''],undefined);
assert.deepEqual(nextPacket.assessment.map(x=>x.role),['baseline','after']);
managedTime+=5000;inventoryFailure=false;reportEmpty=false;pagePending=true;
const waitingPage=await managedService.passportFetch({...readManaged,evaluation:null,manual:false});
assert.equal(waitingPage.assessmentErrors.one,'report_pending');
assert.equal(waitingPage.retryAfter,30);
const concurrentCompany=await managedService.passportFetch({...companyOnly,manual:false});
assert.equal(concurrentCompany.assessment.length,2);
assert(concurrentCompany.assessment.every(row=>!row.scope));
await assert.rejects(managedService.passportFetch({...readManaged,evaluation:null,manual:false}),{code:'rate_limit'});
managedTime+=31000;pagePending=false;reportEmpty=true;
const emptyPage=await managedService.passportFetch({...readManaged,evaluation:null,manual:false});
assert.equal(emptyPage.assessmentErrors.one,'direct_scope_no_statistics');
assert.equal(emptyPage.assessment.length,0);
managedTime+=5000;pagePending='rate_limit';
const rateBefore=managedTime;
const limitedPage=await managedService.passportFetch({...readManaged,evaluation:null,manual:true});
assert.equal(limitedPage.action,'rate_limit');
const limitedAt=manageReads.length;
for(const requested of [companyOnly,{...companyOnly,assessmentOnly:false,evaluation:null},readManaged])
  await assert.rejects(managedService.passportFetch({...requested,manual:true}),{code:'rate_limit'});
assert.equal(manageReads.length,limitedAt);
managedTime=rateBefore+60001;
await assert.rejects(managedService.passportFetch({...companyOnly,manual:true}),{code:'rate_limit'});
assert.equal(manageReads.length,limitedAt);
console.log("PASS Passport Direct independent campaign and landing scopes, managed identity, mature zero, settling, partial, errors, no ads call for company only");

let archiveTime=clock, archiveRemaining=0, archivePosts=0, archiveStatus='IN_PROGRESS', archiveGateway=false;
let archiveDates;
const archiveId='synthetic-free-receipt';
const startArchiveService=()=>createService({namespace:'passport-free-export-test',now:()=>archiveTime,vault,request:async(url,opt)=>{
 const u=new URL(url),p=u.pathname;
 if(u.hostname==='storage.mds.yandex.net')return new Response('date,host,url,query,region,clicks,impressions,position\n'+
   archiveDates.map(day=>[day,'a.example','/product','query','all',1,5,3].join(',')).join('\n')+'\n');
 if(p.endsWith('/query-analytics/list'))return Response.json({count:0,text_indicator_to_statistics:[]});
 if(p.endsWith('/pro/serp/dates'))return Response.json({dates:['2026-10-25','2026-10-26','2026-11-02']});
 if(p.endsWith('/pro/limits'))return Response.json({limits:[
   {feature:'PRO_SERP',is_active:true,tariff_id:null,remaining:archiveRemaining},
   {feature:'PRO_SERP',is_active:true,tariff_id:'paid-never-used',remaining:50}]});
 if(p.endsWith('/pro/serp/queries/download/')){
   archivePosts++;
   const payload=JSON.parse(opt.body);assert.equal(payload.use_pro_tariff,'false');
   assert.deepEqual(payload.paths,['/product']);assert.equal(payload.dates.length,archiveRemaining);
   archiveDates=payload.dates;
   if(archiveGateway==='limited'){archiveTime+=12000;return new Response('',{status:429,headers:{'Retry-After':'3700'}});}
   if(archiveGateway)return new Response('',{status:504});
   return Response.json({task_id:archiveId,pro_quota_used:0,free_quota_used:archiveRemaining});
 }
 if(p.endsWith('/pro/serp/queries/download/'+archiveId))
   return Response.json({download_status:archiveStatus,url:'https://storage.mds.yandex.net/get-webmaster-download/'+archiveId});
 return request(url,opt);
}});
const archiveService=startArchiveService();
const wmProduct={...A,source:'webmaster',catalogV2:true,v7:true,assessmentOnly:true,productBatch:[A.products[0].productId],
 products:[{...A.products[0],evaluation:evalPlan}]};
await archiveService.configure(config);
const launchFree=await archiveService.passportConnect(wmProduct);
const flowFree=archiveService.begin(new URL(launchFree.startUrl).searchParams.get('ticket'),true);
await archiveService.callback(new URLSearchParams({state:new URL(flowFree.url).searchParams.get('state'),code:'wm'}),flowFree.binding);
const exportChoices=await archiveService.passportDiscover(wmProduct);
const exportBound=await archiveService.passportBind({...wmProduct,proof:exportChoices.options[0].token});
const exportInput={...wmProduct,bindingId:exportBound.binding.id,verifyOnly:false};
const exhausted=await archiveService.passportFetch(exportInput);
assert.equal(exhausted.assessmentErrors[A.products[0].productId],'url_export_quota');
assert.equal(archivePosts,0);
archiveTime+=5000;archiveRemaining=1;
const submitted=await archiveService.passportFetch({...exportInput,manual:true});
assert.equal(submitted.urlExport.pending.id,archiveId);
assert.deepEqual(submitted.urlExport.pending.dates,['2026-10-25']);
assert.equal(archivePosts,1);
archiveTime+=900100;
const polled=await archiveService.passportFetch({...exportInput,urlExport:{pending:submitted.urlExport.pending}});
assert.equal(polled.action,'url_export_pending');assert.equal(archivePosts,1);
archiveTime+=900100;archiveStatus='SUCCESS';
const received=await archiveService.passportFetch({...exportInput,urlExport:{pending:submitted.urlExport.pending}});
assert.deepEqual(received.urlExport.rows,[['2026-10-25',5,1,15]]);assert.equal(archivePosts,1);
archiveTime+=3605000;archiveGateway=true;
const unavailable=await archiveService.passportFetch({...exportInput,urlExport:{checked:[{scope:A.products[0].productId,url:A.products[0].url,dates:['2026-10-25']}]}});
assert.equal(unavailable.assessmentErrors[A.products[0].productId],'url_export_http_504');
assert.deepEqual(unavailable.urlExport.submission,{at:archiveTime,reason:'url_export_http_504'});
assert.equal(unavailable.urlExport.pending,undefined);
assert.deepEqual(archiveDates,['2026-10-26']);assert.equal(archivePosts,2);
const resumeArgs={...exportInput,urlExport:{submission:unavailable.urlExport.submission}};
archiveTime+=5000;
assert.equal((await archiveService.passportFetch({...resumeArgs,manual:true})).action,'url_export_http_504');
archiveTime+=3605000;
assert.equal((await archiveService.passportFetch(exportInput)).action,'url_export_http_504');
const restarted=startArchiveService();
assert.equal((await restarted.passportFetch(resumeArgs)).action,'url_export_http_504');
assert.equal((await restarted.passportFetch({...resumeArgs,assessmentOnly:false,manual:false})).action,'url_export_http_504');
assert.equal(archivePosts,2);
archiveTime+=5000;archiveGateway='limited';
const blockedManual=await restarted.passportFetch({...resumeArgs,manual:true});
assert.equal(blockedManual.action,'url_export_http_504');
const cooldown=archiveTime+3700000;
assert.deepEqual(blockedManual.urlExport.submission,{...unavailable.urlExport.submission,retryAt:cooldown});
assert.equal(archivePosts,3);
const after429=startArchiveService(), after429Args={...exportInput,urlExport:{submission:blockedManual.urlExport.submission}};
archiveTime=cooldown-10000;
assert.equal((await after429.passportFetch({...after429Args,manual:true})).action,'url_export_http_504');
archiveTime=cooldown-6000;
assert.equal((await after429.passportFetch(after429Args)).action,'url_export_http_504');
assert.equal(archivePosts,3);
archiveTime=cooldown+1000;archiveGateway=false;archiveStatus='IN_PROGRESS';
assert.equal((await after429.passportFetch({...after429Args,manual:true})).urlExport.pending.id,archiveId);
assert.equal(archivePosts,4);
archiveTime+=5000;archiveGateway='limited';
const rateLimited=await startArchiveService().passportFetch({...exportInput,manual:true});
assert.equal(rateLimited.action,'url_export_quota');
assert.equal(rateLimited.retryAfter,3700);
assert.equal(rateLimited.urlExport?.submission,undefined);
console.log("PASS Passport Webmaster free-only quota, receipt/CSV, retry of POST 429, and no automatic POST after an ambiguous 504 including restart");
async function browserActivation(){
 const established=createService({vault,request,now:()=>t,namespace:'synthetic-passport-browser-activation'});
 const link=await established.passportConnect({...A,source:'direct'}), start=new URL(link.startUrl);
 const transport=createHandler(established), posts=[];
 const originGURU=start.origin;
 let origin, issue;
 // Real navigation against an isolated loopback origin. Translate that
 // origin for the application guard, never a foreign or null Origin.
 const host=createServer(async(req,res)=>{
  try{
   const headers={...req.headers,host:'localhost:3000'};
   if(req.method==='POST'){
    let body='';for await(const chunk of req)body+=chunk;
    posts.push({origin:headers.origin,body});
    if(headers.origin===origin)headers.origin=originGURU;
   }
   await transport({headers,url:req.url,method:req.method},res);
  }catch(error){issue=error;res.writeHead(500).end();}
 });
 host.listen(0,'127.0.0.1');await once(host,'listening');
 origin='http://localhost:'+host.address().port;
 const open=url=>{
  const ws=new WebSocket(url), waits=new Map();let sequence=0;
  const ready=once(ws,'open');
  const client={ws,async call(method,params={}){
   await ready;
   const id=++sequence;
   return new Promise((resolve,reject)=>{
    const timer=setTimeout(()=>{waits.delete(id);reject(Error('CDP timeout '+method));},7000);
    waits.set(id,msg=>{clearTimeout(timer);if(msg.error)reject(Error(msg.error.message));else resolve(msg.result);});
    ws.send(JSON.stringify({id,method,params}));
   });
  }};
  ws.addEventListener('message',e=>{
   const m=JSON.parse(e.data),done=waits.get(m.id);
   if(done){waits.delete(m.id);done(m);}
   else if(m.method==='Fetch.requestPaused')client.onFetch?.(m.params);
  });
  return client;
 };
 let browser,page,context,providerCount=0;
 try{
  const debug='http://127.0.0.1:'+process.env.GURU_CHROME_DEBUG_PORT;
  browser=open((await (await globalThis.fetch(debug+'/json/version')).json()).webSocketDebuggerUrl);
  context=(await browser.call('Target.createBrowserContext')).browserContextId;
  const target=(await browser.call('Target.createTarget',{browserContextId:context,url:'about:blank'})).targetId;
  page=open((await (await globalThis.fetch(debug+'/json')).json()).find(tab=>tab.id===target).webSocketDebuggerUrl);
  page.onFetch=async event=>{
   try{
    const u=new URL(event.request.url),returned=new URL(REDIRECT);
    assert.equal(u.origin,'https://oauth.yandex.ru');
    assert.equal(u.pathname,'/authorize');assert.equal(u.searchParams.get('scope'),'direct:api');
    assert.equal(u.searchParams.get('client_id'),DIRECT_OAUTH_CLIENT_ID);
    assert.equal(u.searchParams.get('redirect_uri'),REDIRECT);
    assert(!Object.keys(event.request.headers).some(key=>key.toLowerCase()==='referer'));
    returned.searchParams.set('state',u.searchParams.get('state'));returned.searchParams.set('code','dr');
    providerCount++;
    // Intercept the external request before I/O, then return a synthetic callback.
    await page.call('Fetch.fulfillRequest',{requestId:event.requestId,responseCode:302,responseHeaders:[{name:'Location',value:origin+returned.pathname+returned.search}]});
   }catch(error){issue=error;await page.call('Fetch.failRequest',{requestId:event.requestId,errorReason:'Aborted'}).catch(()=>{});}
  };
  await page.call('Page.enable');
  await page.call('Fetch.enable',{patterns:[{urlPattern:'https://*/*'}]});
  const at=async expr=>{
   for(let i=0;i<80;i++){
    if(issue)throw issue;
    const data=await page.call('Runtime.evaluate',{expression:expr,returnByValue:true}).catch(()=>null);
    if(data?.result?.value)return data.result.value;
    await new Promise(r=>setTimeout(r,60));
   }
   throw Error('Browser launch did not reach expected document');
  };
  const url=origin+start.pathname+start.search;
  for(let i=0;i<2;i++){
   await page.call('Page.navigate',{url});
   await at('!!document.querySelector("form button")');
  }
  assert.equal((await established.passportStatus({...A,source:'direct'})).oauth.status,'prepared');
  const point=await at('(()=>{const r=document.querySelector("form button").getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2}})()');
  for(const type of ['mousePressed','mouseReleased'])await page.call('Input.dispatchMouseEvent',{type,...point,button:'left',clickCount:1});
  await at('document.body?.textContent.includes("Авторизация сохранена")');
  assert.equal(providerCount,1);
  assert.deepEqual(posts,[{origin,body:''}]);
  assert.equal((await established.passportStatus({...A,source:'direct'})).oauth.status,'authorized');
  console.log("PASS Chrome native Direct Passport POST with same Origin and empty body, one redirect, no external referrer, callback cookie");
 }finally{
  page?.ws.close();if(context)await browser.call('Target.disposeBrowserContext',{browserContextId:context}).catch(()=>{});
  browser?.ws.close();host.closeAllConnections();await new Promise(r=>host.close(r));
 }
}
if(process.env.GURU_DIRECT_OAUTH_BROWSER==='1'||process.env.GURU_MULTIPROJECT_BROWSER==='1'){
  await browserActivation();
  process.env.GURU_PASSPORT_SOURCES_BROWSER='1';
  process.env.GURU_PASSPORT_METRICS_BROWSER='1';
  await import('./project-passport-metrics-smoke.mjs');
}

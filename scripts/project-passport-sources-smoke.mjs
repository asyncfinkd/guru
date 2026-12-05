import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require=createRequire(import.meta.url);
const {createService,createHandler,REDIRECT}=require("../yandex-webmaster.cjs");
const adapters=require("../yandex-passport.cjs");
const secret="SYNTHETIC-token-do-not-serialize";
const namespace='passport-sources-synthetic';
const values=new Map();
const vault={get:async k=>structuredClone(values.get(k)||null),set:async(k,v)=>values.set(k,structuredClone(v)),remove:async k=>values.delete(k)};
let now=Date.parse('2026-12-02T09:00:00Z'), mode="", calls=[];
const project={projectId:"synthetic-passport",target:"https://synthetic.example/"}, settings={
  ...project,counter:"321",goal:"77",products:[
    {productId:"a",url:project.target+"a"},{productId:"b",url:project.target+"b"},
    {productId:"c",url:"https://other.example/no"},
  ],
  account:"synthetic-advertiser",campaignIds:["9007199254740993"],
};
const start='2026-11-02',end='2026-12-01', campaign=settings.campaignIds[0];
function request(url,opt){
  const u=new URL(url),p=u.pathname;
  calls.push([u.href,opt.method||'GET']);
  assert.equal(opt.redirect,'error');
  if (u.origin==='https://oauth.yandex.ru') {
    const body=new URLSearchParams(opt.body);
    const scope=body.get('code')==='code-metrika'?'metrika:read':body.get('code')==='code-direct'?'direct:api':'webmaster:hostinfo';
    assert(body.get('code_verifier'));
    assert.equal(body.get('redirect_uri'),REDIRECT);
    return Response.json({access_token:secret,refresh_token:secret+'-refresh',token_type:'bearer',expires_in:3600,scope});
  }
  if(u.origin==='https://login.yandex.ru')return Response.json({id:'9001',login:'synthetic-user'});
  if (u.origin==='https://api.webmaster.yandex.net') {
    assert.equal(opt.headers.Authorization,'OAuth '+secret);
    if(p==='/v4/user')return Response.json({user_id:9001});
    if(p.endsWith('/hosts'))return Response.json({hosts:[{host_id:'https:synthetic.example:443',ascii_host_url:project.target,verified:true}]});
    if(p.endsWith('/verification'))return Response.json({verification_state:'VERIFIED'});
    if(p.endsWith('/popular'))return Response.json({queries:[{query_id:'q1',query_text:'Синтетический запрос'}]});
    if(p.endsWith('/summary'))return Response.json({searchable_pages_count:12});
    assert(p.endsWith('/all/history'));
    if(mode==='wmForbidden')return Response.json({error_code:'ACCESS_FORBIDDEN'},{status:403});
    const dp=Array.from({length:30},(_,i)=>new Date(Date.parse(start)+i*86400000).toISOString().slice(0,10)+'T00:00:00.000+03:00');
    return Response.json({indicators:Object.fromEntries([['TOTAL_SHOWS',10],['TOTAL_CLICKS',2],['AVG_SHOW_POSITION',4]]
      .map(([k,value])=>[k,dp.map(date=>({date,value}))]))});
  }
  if(u.origin==='https://api-metrika.yandex.net'){
    assert.equal(opt.headers.Authorization,'OAuth '+secret);
    if(p.endsWith('/counter/321'))return Response.json({counter:{id:321,site:mode==='wrongDomain'?'other.example':'synthetic.example',name:'Тестовый счётчик',
      owner_login:'synthetic-owner',time_zone_name:'Europe/Moscow'}});
    if(p.endsWith('/goals'))return Response.json({goals:[{id:77,name:'Условная подтверждённая цель'}]});
    if(mode==='metrikaRate')return Response.json({message:'fixture rate limit'},{status:429,headers:{'Retry-After':'90'}});
    const q=Object.fromEntries(u.searchParams),product=q.dimensions==='ym:s:startURLPath';
    assert(q.filters.includes("ym:s:startURLDomain=='synthetic.example'"));
    assert.deepEqual([q.date1,q.date2],[start,end]);
    const dimensions=name=>[{name}];
    return Response.json({query:{...q,ids:[321],metrics:q.metrics.split(',')},
      sampled:mode==='sampled',sample_share:mode==='sampled'?.25:1,totals:[112,88,11,15],
      data:product?[{dimensions:dimensions('/a'),metrics:[41,37,4,5]},{dimensions:dimensions('/b'),metrics:[17,15,0,0]}]:
        [{dimensions:dimensions('Переходы из поиска'),metrics:[22,18,1,1]}]});
  }
  if(u.origin==='https://api.direct.yandex.com'){
    assert.equal(opt.headers.Authorization,'Bearer '+secret);
    const body=JSON.parse(opt.body);
    if(p.endsWith('/clients')){
      if(mode==='directDenied')return Response.json({error:{error_code:54}});
      assert.equal(body.method,'get');
      return Response.json({result:{Clients:[{ClientId:554,Login:settings.account,Currency:'RUB',Type:'CLIENT'}]}});
    }
    if(p.endsWith('/campaigns')){
      assert.equal(body.method,'get'); assert(opt.body.includes(campaign),'external long must be serialized without precision loss');
      return new Response('{"result":{"Campaigns":[{"Id":'+campaign+',"Name":"Тест","State":"ON","Status":"ACCEPTED","Type":"UNIFIED_CAMPAIGN"}]}}');
    }
    if(p.endsWith('/adgroups'))return Response.json({result:{AdGroups:[{Id:'7',CampaignId:campaign,Name:'Synthetic'}]}});
    if(p.endsWith('/ads'))return Response.json({result:{Ads:[{Id:'8',AdGroupId:'7',CampaignId:campaign,State:'ON'}]}});
    assert(p.endsWith('/reports'));assert.equal(body.params.Format,'TSV');
    assert.equal(body.params.SelectionCriteria.Filter[0].Values[0],campaign);
    const query=body.params.ReportType==='SEARCH_QUERY_PERFORMANCE_REPORT';
    if(query&&mode==='pending')return new Response('',{status:201,headers:{retryIn:'80'}});
    const row=(query?[campaign,'Тест','7','Запрос',10,3,7,0]:
      [campaign,'Тест','7','8','SEARCH',10,3,7,0]).join('\t');
    return new Response(body.params.FieldNames.join('\t')+'\n'+row+'\n');
  }
  if(u.origin==='https://searchapi.api.cloud.yandex.net'){
    assert.equal(opt.headers.Authorization,'Api-Key '+secret);
    assert(p.endsWith('/wordstat/dynamics'));
    const body=JSON.parse(opt.body);
    assert.equal(body.toDate,'2026-10-07T23:59:59Z');
    assert.equal(body.folderId,'test-folder');
    return Response.json({results:[{date:'2026-10-07T00:00:00Z',count:'11'}]});
  }
  throw Error('Unexpected mocked route '+u.origin+u.pathname);
}
const service=createService({vault,request,now:()=>now,namespace});
const handler=createHandler(service);
const config={clientId:'a'.repeat(32),applicationType:'user-authorization',redirectUri:REDIRECT};
await service.configure(config);
const authorize=async(source)=>{
  const prepared=source==='webmaster'?await service.prepare(project):
    await service.passportConnect({...project,source});
  const ticket=new URL(prepared.startUrl).searchParams.get('ticket');
  const begin=service.begin(ticket),oauth=new URL(begin.url);
  assert.equal(oauth.searchParams.get('scope'),source==='metrika'?'metrika:read':adapters.OAUTH_SCOPE[source]||'webmaster:hostinfo');
  assert.equal(oauth.searchParams.get('redirect_uri'),REDIRECT);
  assert.equal(oauth.searchParams.get('code_challenge_method'),'S256');
  const params=new URLSearchParams({state:oauth.searchParams.get('state'),code:'code-'+source});
  await assert.rejects(service.callback(params,'wrong-browser'),/invalid_state/);
  const grant=await service.callback(params,begin.binding);
  await assert.rejects(service.callback(params,begin.binding),/invalid_state/);
  return grant;
};
for(const source of ['webmaster','metrika','direct']){
  const grant=await authorize(source);
  assert.equal(grant.status,source==='webmaster'?'connected':'checking');
  assert(!JSON.stringify(grant).includes(secret));
}
assert.equal((await service.passportStatus({...project,source:'metrika',projectId:'other'})).binding,null);
assert.equal((await service.passportStatus({...project,source:'direct'})).status,'checking');
await assert.rejects(service.passportFetch({...settings,source:'metrika',projectId:'other'}),/binding_required/);
const confirm=async source=>{
  const options=await service.passportDiscover({...settings,source});
  assert.equal(options.options.length,1);
  const approved=await service.passportBind({...settings,source,proof:options.options[0].token});
  return approved.binding.id;
};
const metrikaBind=await confirm('metrika');
const directBind=await confirm('direct');
const metrika=await service.passportFetch({...settings,source:'metrika',bindingId:metrikaBind});
assert.deepEqual(metrika.datasets.map(r=>[r.scope,r.metrics.traffic,r.metrics.visitors,r.metrics.targetVisits]),[['',112,88,11],['a',41,37,4],['b',17,15,0]]);
assert.equal(metrika.datasets[0].details.traffic[0][1],22);
assert.equal(metrika.datasets[0].period.end,end);
assert.equal(metrika.datasets[0].metrics.leads,undefined);
assert(metrika.datasets.every(row=>row.complete));
const priorCalls=calls.length;
assert.deepEqual(await service.passportFetch({...settings,source:'metrika',bindingId:metrikaBind}),metrika);
assert.equal(calls.length,priorCalls,'cached reads issued no provider request');
await assert.rejects(service.passportFetch({...settings,source:'metrika',bindingId:metrikaBind,manual:true}),/rate_limit/);
now+=61000;
mode='wrongDomain';
await assert.rejects(service.passportFetch({...settings,source:'metrika',bindingId:metrikaBind,manual:true}),/resource_mismatch/);
now+=61000;
mode='sampled';
assert.equal((await service.passportDiscover({...settings,source:'metrika'})).binding.access,'available');
assert.equal((await service.passportFetch({...settings,source:'metrika',bindingId:metrikaBind,manual:true})).datasets[0].complete,false);
mode='';
const webmaster=await service.passportFetch({...settings,source:'webmaster'});
assert.deepEqual(webmaster.datasets[0].metrics,{organicImpressions:300,organicClicks:60,organicCtr:20,organicPosition:4});
const direct=await service.passportFetch({...settings,source:'direct',bindingId:directBind});
assert.deepEqual(direct.datasets[0].metrics,{impressions:10,clicks:3,cost:7,ctr:30});
assert.equal(direct.datasets[0].details.perf[0][0],campaign);
assert.equal(direct.datasets[0].details.queries[0][5],'Запрос');
assert.equal(direct.datasets[0].details.groups[0].id,'7');
assert.equal(direct.datasets[0].details.ads[0].id,'8');
mode='pending';now+=61000;
const pending=await service.passportFetch({...settings,source:'direct',bindingId:directBind,manual:true});
assert.equal(pending.action,'report_pending');assert.equal(pending.retryAfter,80);
now+=81000;
mode='metrikaRate';
await assert.rejects(service.passportFetch({...settings,source:'metrika',bindingId:metrikaBind,manual:true,catalogV2:true,verifyOnly:true}),/rate_limit/);
mode='';
assert.equal((await service.passportFetch({...settings,source:'metrika',bindingId:metrikaBind,manual:true})).datasets[0].metrics.traffic,112,
  'a read-only probe must not throttle the next ordinary request');

const before=calls.length;
await assert.rejects(service.passportFetch({...settings,source:'wordstat',manual:true}),/cloud_setup_required/);
assert.equal(calls.length,before);
const wordstatKey=adapters.wordstatKey(namespace,project.projectId);
values.set(wordstatKey,{apiKey:secret,folderId:'test-folder',remaining:1});
const word={...settings,source:'wordstat',phrase:'синтетический спрос',from:'2026-10-07',to:'2026-10-07'};
await assert.rejects(service.passportFetch({...word,manual:true,to:'2026-10-08'}),/wordstat_historical_only/);
await assert.rejects(service.passportFetch(word),/budget_required/);
assert.equal(calls.length,before);
const historical=await service.passportFetch({...word,manual:true});
assert.equal(values.get(wordstatKey).remaining,0);
assert.deepEqual(historical.datasets[0].details.days,[['2026-10-07',11]]);
await assert.rejects(service.passportFetch({...word,manual:true}),/budget_required/);
for(const data of [metrika,webmaster,direct,pending,historical])assert(!JSON.stringify(data).includes(secret));
const req={url:REDIRECT+'&phase=api',method:'POST',headers:{host:'localhost:3000',origin:'https://foreign.example',
  'x-guru-webmaster':'1','content-type':'application/json'},body:{...word,action:'passport-fetch',manual:true}};
const response={setHeader(){},end(data){this.body=data;}};
await handler(req,response);
assert.equal(response.statusCode,403);
console.log('PASS synthetic OAuth state/PKCE, project isolation, 4 provider contracts, account and scope checks, throttling/pending, Wordstat cap and budget, no credential output');
if(process.env.GURU_PASSPORT_SOURCES_BROWSER==='1'){
  process.env.GURU_PASSPORT_METRICS_BROWSER='1';
  await import('./project-passport-metrics-smoke.mjs');
}

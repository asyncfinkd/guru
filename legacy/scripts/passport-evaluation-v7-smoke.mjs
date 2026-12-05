import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {readFile,writeFile,mkdir} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import vm from "node:vm";
const require=createRequire(import.meta.url);
const {inputs,evaluation,evaluationRanges,evaluationPair,metrika,webmasterPrefix,webmasterPages}=require("../yandex-passport.cjs");
const src=await readFile(new URL("../app.js",import.meta.url),"utf8");
const ctx=vm.createContext({GuruPassportPeriods:require("../platform-relations.js").GuruPassportPeriods});
vm.runInContext(src.slice(src.indexOf("const GURU_PASSPORT_V7_DURATIONS="),src.indexOf("function guruPassportMeasurementStart("))+"\nglobalThis.guruPassportV7Plan=guruPassportV7Plan;",ctx);
const raw=(duration,custom="42")=>({change:"2026-11-24",duration,custom,from:"",after:""});
const json=x=>JSON.parse(JSON.stringify(x));
for(const [duration,expected] of [["7",7],["14",14],["28",28],["custom",42]]){
  const cfg=ctx.guruPassportV7DateChange(raw(duration),"auto","");
  const result=ctx.guruPassportV7Plan(cfg,"2026-12-03");
  assert.equal(result.n,expected);
  assert.equal(result.before.end,"2026-11-23");
  assert.equal(result.after.start,"2026-11-25");
  assert.deepEqual(evaluation(json(result.plan)),json(result.plan));
}
const config=ctx.guruPassportV7DateChange(raw("14"),"auto","");
const ui=json(ctx.guruPassportV7Plan(config,"2026-12-03"));
const plan=evaluation(ui.plan),now=Date.parse("2026-12-03T08:00:00Z");
assert.equal(ui.elapsed,8);assert.equal(ui.remaining,6);
assert.equal(ctx.guruPassportV7Plan({...config,after:"2026-11-24"},"2026-12-03").plan,null);
assert.equal(ctx.guruPassportV7Plan(config,"2026-12-09").status,"Ожидается статистика");
const ranges=evaluationRanges(plan,now,"Europe/Moscow");
assert.deepEqual(evaluationPair(ranges.before,ranges.current,"2026-11-30"),{
  before:{start:"2026-11-18",end:"2026-11-23"},current:{start:"2026-11-25",end:"2026-11-30"},
});
const scope="category:test-category",url="https://synthetic.test/pages?kind=service";
const params=inputs({source:"metrika",counter:"123",v7:true,catalogV2:true,evaluation:plan,productBatch:[scope],
 products:[{productId:scope,url,evaluation:plan}]}, "https://synthetic.test/");
assert.equal(inputs({source:"metrika",catalogV2:true,v7:true,products:[
  ...Array.from({length:200},(_,i)=>({productId:"p-"+i,url:"https://synthetic.test/p/"+i})),{productId:scope,url},
]}, "https://synthetic.test/").products.length,201);
const providerCalls=[];
const adapter=await metrika(params,async href=>{
  const u=new URL(href);
  if(u.pathname.endsWith("/counter/123"))return {counter:{id:123,site:"synthetic.test",time_zone_name:"Europe/Moscow"}};
  const query=Object.fromEntries(u.searchParams), metrics=query.metrics.split(",");
  providerCalls.push(query);
  const values=metrics.map((metric,i)=>i===0?10:2);
  return {query:{...query,metrics},sampled:false,data_lag:172800,totals:values,total_rows:1,
    data:[{dimensions:[{name:"Поиск"}],metrics:values}]};
},now);
for(const [id,reports] of [["",["visits"]],[scope,["landing-visits","page-hits"]]]){
  for(const name of reports){
    const rows=adapter.assessment.filter(x=>x.scope===id&&x.row.method.report===name);
    assert.deepEqual(rows.find(x=>x.role==="after").row.period,{start:"2026-11-25",end:"2026-11-30"});
    assert.deepEqual(rows.find(x=>x.role==="before").row.period,{start:"2026-11-18",end:"2026-11-23"});
    assert.deepEqual(rows.find(x=>x.role==="baseline").row.period,plan.before);
  }
}
assert(providerCalls.some(query=>query.filters?.includes("kind=service")));
const dates=["2026-11-25","2026-11-26","2026-11-28"];
const rows=key=>dates.map(date=>({date,value:key==="IMPRESSIONS"?13:key==="CLICKS"?2:5}));
const stats={indicators:{TOTAL_SHOWS:rows("IMPRESSIONS"),TOTAL_CLICKS:rows("CLICKS")}};
assert.equal(webmasterPrefix(stats,ranges.current),"2026-11-26");
const reply={count:1,text_indicator_to_statistics:[{text_indicator:{type:"URL",value:"/pages?kind=service"},
 statistics:["IMPRESSIONS","CLICKS","POSITION"].flatMap(field=>rows(field).map(row=>({...row,field})))}]};
const organic=webmasterPages(reply,[{productId:scope,url}],()=>ranges.current,{id:"site",site:"https://synthetic.test/"},now,true);
assert(organic[0].complete);assert.equal(organic[0].period.end,"2026-11-26");
assert.equal(organic[0].metrics.organicImpressions,26);
assert.equal(webmasterPages(reply,[{productId:scope,url:url.replace("service","other")}],()=>ranges.current,{site:"https://synthetic.test/"},now,true).length,0);
const goalFixture=vm.createContext({
  g2wDef:()=>null,g2wValue:()=>"goal-ref",
  g2MetrikaCompanyGoalV374:(_,workspace)=>workspace.goal,
});
vm.runInContext(src.slice(src.indexOf("function guruPassportMetrikaGoalId"),src.indexOf("function guruPassportCatalogLandings")),goalFixture);
for(const value of ["ID 573230679","ID:573230679", " id : 573230679 ",573230679])
  assert.equal(goalFixture.guruPassportProductGoal({goal:{state:"works",goalId:value}},"one"),"573230679");
for(const value of ["URL 573230679","573230679 / 573230680","ID 0","573230679abc"])
  assert.equal(goalFixture.guruPassportMetrikaGoalId(value),"");
assert.equal(goalFixture.guruPassportProductGoal({goal:{state:"not_works",goalId:"ID 573230679"}},"one"),"");
assert.equal(goalFixture.guruPassportProductGoal({goal:{state:"works",goalId:"ID 573230679"}},"category:gifts"),"");
const evalContext=vm.createContext({
  guruPassportDirectInputs:()=>({account:"A",campaignIds:["42"]}),
  g5SearchCampaign:g5=>g5.campaignRegistry[0],
  g5SearchOwnership:()=>row=>row.groupId==="g"?"P":"",
  guruPassportPeriodDays:period=>1+(Date.parse(period.end)-Date.parse(period.start))/86400000,
  guruPassportV7Shift:(date,n)=>new Date(Date.parse(date)+n*86400000).toISOString().slice(0,10),
  guruPassportV7Date:d=>typeof d==="string"&&/^\d{4}-\d{2}-\d{2}$/.test(d),
  guruPassportV7Today:()=>"2026-12-03",guruPassportSourceDatasetValid:()=>true,
});
evalContext.g5EvalDate=d=>evalContext.guruPassportV7Date(d)?d:"";
evalContext.guruPassportPeriodDays=period=>period?1+(Date.parse(period.end)-Date.parse(period.start))/86400000:0;
vm.runInContext(src.slice(src.indexOf("function guruPassportWebmasterArchive"),src.indexOf("function guruPassportSourceSnapshot")),evalContext);
const archivalDays=Array.from({length:150},(_,i)=>new Date(Date.parse("2026-07-02")+86400000*i).toISOString().slice(0,10));
const archiveWindow={start:archivalDays[0],end:archivalDays.at(-1)};
const archiveFixture=(days,actual=days)=>({resource:{id:"site",account:"own"},datasets:[],
  urlExport:{scope:"one",url:"https://synthetic.test/one",checkedDates:days,rows:actual.map(day=>[day,5,1,15]),
    windows:{current:archiveWindow},receivedAt:"2026-12-03T08:00:00Z"}});
let archived={};
for(let i=0;i<150;i+=30){
  const days=archivalDays.slice(i,i+30);
  archived=evalContext.guruPassportWebmasterArchive(archiveFixture(days),archived.cache||{},()=>true);
}
assert.equal(archived.make(archiveWindow,true).metrics.organicImpressions,750);
assert.equal(archived.make(archiveWindow,true).complete,false);
const exportPartial=evalContext.guruPassportWebmasterArchive(archiveFixture(archivalDays,archivalDays.slice(2)),{},()=>true);
assert.equal(exportPartial.make(archiveWindow,true).complete,false);
assert.equal(exportPartial.make(archiveWindow,true).metrics.organicImpressions,740);
const archiveEmpty=evalContext.guruPassportWebmasterArchive(archiveFixture(archivalDays,[]),{},()=>true);
assert.equal(archiveEmpty.make(archiveWindow,true),null);
console.log("PASS Passport Webmaster archive aggregates exact 150-day windows with no missing-day zeros");
const ownershipContext=vm.createContext({guruV194Products:()=>[{id:"one"}],g5EvalFamily:()=>"yandex_direct",
  gate5CampaignProductIdV230:row=>row.productId,guruPassportSourceRead:w=>w.passport||{},
  guruPassportV7Date:evalContext.guruPassportV7Date,
  guruPassportLandingUrl:(url,target)=>{const u=new URL(url);return u.origin===new URL(target).origin?u.origin+u.pathname:"";},
});
vm.runInContext(src.slice(src.indexOf("function guruPassportDirectOwnership"),src.indexOf("function guruPassportWordstatOptions")),ownershipContext);
const useOwner=ownershipContext.guruPassportDirectOwnership;
const ownTarget="https://synthetic.test/",oneURL=ownTarget+"one";
const ownInput={target:ownTarget,campaignIds:["42"],products:[{productId:"one",url:oneURL}]};
const ownInfo={connectionId:"link",binding:{resource:{id:"456",account:"own",site:ownTarget}}};
const ownDoc={fileName:"synthetic.xlsx",
  evaluation:{confirmed:true,tool:"yandex_search",accountId:"own",periodStart:"2026-07-02",periodEnd:"2026-11-28"},
  directReportV1:{login:"own",from:"2026-07-02",to:"2026-11-28"},sourceRecords:[{campaignId:"42",groupId:"21",adId:"1922100362207279900",date:"2026-07-02",sourceFields:{"Ссылка":oneURL}}]};
const ownState={gate5:{campaignRegistry:[{cabinetId:"42",productId:"one",evaluation:ownDoc.evaluation,implementationKeysByTool:{yandex_search:"g3-one"}}],
  yandexDirect:{imports:[ownDoc]}},gate4Production:{campaigns:{"g3-one":{product:"one",tool:"yandex_search"}}}};
const ownRecords=json(useOwner(ownState,ownInput,ownInfo));
assert.equal(ownRecords[0]?.start,"2026-07-02");
assert.equal(ownRecords[0]?.end,"2026-07-02");
const undated=structuredClone(ownState);delete undated.gate5.yandexDirect.imports[0].sourceRecords[0].date;
assert.equal(useOwner(undated,ownInput,ownInfo).length,0);
undated.gate5.yandexDirect.imports[0].evaluation={...ownDoc.evaluation,scope:"product",productId:"one"};
assert.equal(useOwner(undated,ownInput,ownInfo).length,0);
const explicit=structuredClone(undated);
const explicitRow=explicit.gate5.yandexDirect.imports[0].sourceRecords[0];
explicitRow.productId="one";explicitRow.category_id="gifts";explicitRow.sourceFields={};
delete explicitRow.adId;
assert.equal(useOwner(explicit,{...ownInput,directProducts:[...ownInput.products,{productId:"category:gifts",url:""}]},ownInfo)[0]?.category,"gifts");
delete explicitRow.groupId;
assert.equal(useOwner(explicit,ownInput,ownInfo).length,0);
assert.equal(ownRecords.length,1);assert.equal(ownRecords[0].owner,"one");
const noHref=structuredClone(ownState);noHref.gate5.yandexDirect.imports[0].sourceRecords[0].sourceFields={};
assert.equal(useOwner(noHref,ownInput,ownInfo).length,0);
const superseded=structuredClone(ownState);superseded.gate5.yandexDirect.imports[0].supersededBy="new-revision";
superseded.gate5.yandexDirect.imports.push(noHref.gate5.yandexDirect.imports[0]);
assert.equal(useOwner(superseded,ownInput,ownInfo).length,0);
const revoked=structuredClone(ownState);revoked.gate5.yandexDirect.imports=[];revoked.passport={entries:{direct:{
  target:ownTarget,connectionId:"link",resource:ownInfo.binding.resource,directOwnership:ownRecords}}};
assert.equal(useOwner(revoked,ownInput,ownInfo).length,0);
console.log("PASS Passport exact workbook and launch attribution, no invented historical URL or orphaned proof");
vm.runInContext(src.slice(src.indexOf("function guruPassportV7DirectApplies"),src.indexOf("function guruPassportV7ScopeModel")),evalContext);
const group={campaignInternalId:"C",accountId:"B",id:"g",productId:"P"};
const directWorkspace={gate5:{campaignRegistry:[{id:"C",cabinetId:"42",evaluation:{accountId:"A",tool:"yandex_search"}}],setup:{groups:{g:group}}}};
assert.equal(evalContext.guruPassportV7DirectApplies(directWorkspace,"P",[]),false);
group.accountId="A";
assert.equal(evalContext.guruPassportV7DirectApplies(directWorkspace,"P",[]),true);
assert.equal(evalContext.guruPassportV7DirectApplies(directWorkspace,"category:P",[]),false);
const res={id:"site",account:"own"}, urlJob={productId:scope,url,evaluation:plan};
const wmpacket=(start,end)=>{
  const dates=Array.from({length:1+(Date.parse(end)-Date.parse(start))/86400000},(_,i)=>
    new Date(Date.parse(start)+i*86400000).toISOString().slice(0,10));
  return {resource:res,datasets:[{scope,resource:res,method:{report:"url-monitoring",url,zone:"Europe/Moscow"},
    period:{start,end},details:{days:dates.map(d=>[d,10,2,4])}}]};
};
const run=(packet,cache)=>evalContext.guruPassportV7OrganicWindows(packet,{products:[urlJob]},cache,()=>true,new Set([scope]));
const first=run(wmpacket("2026-11-18","2026-11-23"),{});
const second=run(wmpacket("2026-11-25","2026-11-30"),first.cache);
assert.equal(second.records.length,2);
assert.equal(second.records.find(row=>row.role==="after").row.metrics.organicImpressions,60);
assert.equal(second.records.find(row=>row.role==="before").row.period.start,"2026-11-18");
assert.equal(run(wmpacket("2026-11-28","2026-11-30"),first.cache).records.length,0);
const retries=vm.runInNewContext(src.slice(src.indexOf("const GURU_PASSPORT_RETRY_LIMIT"),src.indexOf("function guruPassportV7Descriptors"))+"\nguruPassportV7RetryBlocked");
assert.equal(Boolean(retries({basis:"plan",error:"api_unavailable",failures:4},"plan")),false);
assert.equal(Boolean(retries({basis:"plan",error:"api_unavailable",failures:5},"plan")),true);
assert.equal(Boolean(retries({basis:"plan",error:"permission_missing",failures:1},"plan")),true);
assert.equal(Boolean(retries({basis:"plan",error:"permission_missing",failures:1},"new-plan")),false);
assert.equal(Boolean(retries({basis:"plan",error:"direct_statistics_settling",retryAt:123},"plan")),false);
console.log("PASS Passport v7 ranges, four durations, date lag and equal prefixes, independent URL families, category scope");

if(process.env.GURU_PASSPORT_VSEVEN_BROWSER!=="1")process.exit(0);
const browserPort = process.env.GURU_CHROME_DEBUG_PORT;
const appUrl = process.env.GURU_APP_URL || "http://localhost:3000/";
const wait = ms => new Promise(resolve => setTimeout(resolve, ms));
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
    if (await evaluate(`Boolean(${expression})`)) return;
    await wait(100);
  }
  const trace=await evaluate(`typeof v7Fetches==="undefined"?null:v7Fetches.map(q=>[q.action,q.source,q.assessmentOnly,q.productBatch])`).catch(()=>null);
  throw new Error(`Timeout: ${expression} ${JSON.stringify(trace)}`);
};

const click = selector => evaluate(`document.querySelector(${JSON.stringify(selector)}).click(); true`);
const set = (selector, value, type = "input") => evaluate(`(() => {
  const input = document.querySelector(${JSON.stringify(selector)});
  input.value = ${JSON.stringify(value)};
  input.dispatchEvent(new Event("${type}", { bubbles: true }));
  return true;
})()`);
const productSelector=id=>`[data-passport-metric-scope="${id}"]`;
const ownerSelector=id=>`[data-period-scope="${id}"]`;
const activeRow=(id,key)=>`${productSelector(id)} [data-passport-metric="${key}"]`;
const textOf=selector=>evaluate(`document.querySelector(${JSON.stringify(selector)})?.textContent.trim()`);
const synthetic={id:"passport-v7-local",name:"Изолированный ассортимент",createdAt:"2026-01-01T00:00:00Z",lifecycleStatus:"active"};
try{
  const version=await (await fetch(`http://127.0.0.1:${browserPort}/json/version`)).json();
  browser=new Cdp(version.webSocketDebuggerUrl);
  ({browserContextId}=await browser.call("Target.createBrowserContext"));
  const newPage=async url=>{
    const {targetId}=await browser.call("Target.createTarget",{url,browserContextId});
    const tabs=await (await fetch(`http://127.0.0.1:${browserPort}/json`)).json();
    const tab=new Cdp(tabs.find(item=>item.id===targetId).webSocketDebuggerUrl);
    await tab.call("Emulation.setDeviceMetricsOverride",{width:1330,height:940,deviceScaleFactor:1,mobile:false});
    return tab;
  };
  page=await newPage("about:blank");
  await page.call("Page.enable");
  await page.call("Page.addScriptToEvaluateOnNewDocument",{source:`(() => {
    const NativeDate=Date;window.v7Clock="2026-12-03T09:00:00Z";
    Date=class extends NativeDate{
      constructor(...args){super(...(args.length?args:[window.v7Clock]));}
      static now(){return NativeDate.parse(window.v7Clock)+performance.now();}
    };
    const f=fetch.bind(window);
    window.v7Fetches=[];window.v7Through="2026-11-30";window.v7HoldWebmaster=true;
    fetch=(url,options)=>{
      if(!String(url).startsWith("/api/yandex-callback?")||!options?.body)return f(url,options);
      const q=JSON.parse(options.body), source=q.source;
      v7Fetches.push(q);
      const enabled=["metrika","webmaster","direct"].includes(source);
      const managed=source==="direct"&&Boolean(window.v7ManagedDirect);
      const connectionId=enabled?"v7-"+source+(managed?"-managed":""):"";
      const resource={id:source==="metrika"?"123":source==="direct"?"456":"wm-site",site:q.target,account:"fixture"};
      const packet={ok:true,source,projectId:q.projectId,target:q.target,connectionId,resource,
        ...(managed?{accountVersion:window.v7DirectGrant||"grant-1"}:{})};
      if(q.action==="passport-status")return Promise.resolve(Response.json({...packet,
        status:enabled?"connected":"disconnected",authorizationStatus:enabled?"authorized":"required",
        scopeMatches:enabled&&(!managed||q.account==="fixture"&&q.campaignIds.join(",")==="111"),
        binding:enabled?{id:connectionId,counter:resource.id,resource,access:"available",
          ...(source==="direct"?{projectMode:managed?"managed":"domain",campaignIds:["111"]}:{})}:null}));
      if(q.action==="passport-discover"&&managed&&q.verifyOnly){
        if(!q.v7||q.bindingId!==connectionId)throw Error("managed scope required");
        return Promise.resolve(Response.json({...packet,bindingId:q.bindingId,
          verification:{status:"available",checkedAt:new Date().toISOString(),resource}}));
      }
      if(q.action!=="passport-fetch"||!enabled)throw Error("unexpected lookup");
      if(managed&&window.v7ExpiredDirect)
        return Promise.resolve(Response.json({ok:false,error:"authorization_revoked"},{status:403}));
      const assessment=[], datasets=[],assessmentErrors={};
      const calc=Date.parse, day=(at,n)=>new Date(calc(at)+n*86400000).toISOString().slice(0,10);
      const emit=(scope,url,config,goal="")=>{
        const reports=source==="direct"?[scope?"AD_PERFORMANCE_REPORT":"CAMPAIGN_PERFORMANCE_REPORT"]:source==="metrika"?(scope?["landing-visits","page-hits"]:["visits"]):[scope?"url-monitoring":"all-search-history"];
        for(const report of reports){
          const long=source==="direct"&&config?.before.start==="2026-02-01"&&config?.after.end==="2026-11-28";
          if(long&&scope){assessmentErrors[scope]="report_pending";continue;}
          const metric=(before)=>long?(before?{impressions:0,clicks:0,cost:0}:{impressions:101,clicks:6,cost:49.17}):
            source==="direct"?(window.v7DirectZero&&!scope&&!before?{impressions:0,clicks:0,cost:0}:
            {impressions:before?10:20,clicks:before?2:3,cost:before?4:6}):source==="webmaster"?{organicImpressions:before?4:8,organicClicks:before?2:3}:
            report==="page-hits"?{pageviews:before?20:30,pageUsers:before?8:9}:{traffic:before?10:20,visitors:before?6:8};
          const make=(period,before)=>({source,scope,resource,period,method:{report,url,zone:"Europe/Moscow",...(source==="metrika"?{goal}:source==="direct"?{currency:"RUB",vat:"excluded",passportTarget:q.target,campaigns:q.campaignIds,...(scope?{ownership:"dated-ad-delivery-v1"}:{})}:{})},
            metrics:metric(before),receivedAt:new Date().toISOString(),observedThrough:period.end,complete:true,
            revision:(report==="page-hits"?"d":"b").repeat(60)+(period.start.slice(5,7)+period.end.slice(-2))});
          if(!config){datasets.push(make({start:"2026-11-03",end:"2026-12-02"},false));continue;}
          const end=[v7Through,config.after.end,day(new Date().toISOString().slice(0,10),-1)].sort()[0];
          if(end<config.after.start)continue;
          const n=(calc(end)-calc(config.after.start))/86400000;
          for(const [role,p] of [["baseline",config.before],["before",{start:day(config.before.end,-n),end:config.before.end}],
            ["after",{start:config.after.start,end}]]){
            if(source==="direct"&&!scope&&role==="after"&&window.v7DirectSettling){
              assessmentErrors[scope]="direct_statistics_settling";continue;
            }
            assessment.push({scope,config,role,row:make(p,role!=="after")});
          }
        }
      };
      emit("","",q.evaluation,q.goal||"");
      for(const row of q.products.filter(item=>q.productBatch.includes(item.productId)))emit(row.productId,row.url,row.evaluation,row.goal||"");
      const reply=Response.json({...packet,datasets,assessment,assessmentErrors});
      if(q.assessmentOnly&&source==="webmaster"&&q.products.some(row=>row.productId==="one")&&window.v7HoldWebmaster)
        return new Promise(resolve=>{window.v7ReleaseWebmaster=()=>resolve(reply);});
      return Promise.resolve(reply);
    };
  })()`});
  await page.call("Page.navigate",{url:appUrl});
  await waitFor('document.readyState==="complete" && typeof guruPassportMetricModel==="function"');
  await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
  assert.equal(await evaluate(`(() => {
    rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();
    const meta=${JSON.stringify(synthetic)};
    activeProjectId=meta.id;projects=[meta];state=createFreshWorkspace(meta);
    state.project.productRegistryV185=[{id:"gifts",name:"Подарки",manualOriginV2:true},{id:"service",name:"Услуги",manualOriginV2:true}];
    state.project.catalogItemsV189=[{id:"one",name:"Подарок",continuum:"pure_product"},{id:"two",name:"Сервис",continuum:"pure_service"}];
    prepareSystemCards(state);
    megaPlatformSetProductCategoryIds("one",["gifts"],state);
    megaPlatformSetProductCategoryIds("two",["service"],state);
    megaPlatformSetUrl("fixed","home","https://synthetic.test/",state);
    megaPlatformSetUrl("categories","gifts","https://synthetic.test/gifts",state);
    megaPlatformSetUrl("products","one","https://synthetic.test/one?id=1&utm_source=test",state);
    megaPlatformSetUrl("products","two","https://synthetic.test/two",state);
    state.project.controlFixationDate="2025-01-15";
    const manual=guruPassportResultsCard();
    manual.currentResults=[{key:"calls",label:"Звонки",value:17,source:"CRM"}];
    manual.currentResultsMeta={positionId:"one",positionIdExplicit:true,period:"Ручной период"};
    const fixed={period:{start:"2026-10-01",end:"2026-10-30"},fixedAt:"2026-10-31T00:00Z",capturedAt:"2026-10-31T00:00Z",facts:{},supplements:{}};
    state.project.passportSourcesV1={baselines:{"company":fixed}};
    window.v7Before=JSON.stringify(fixed);window.v7DirectImports=JSON.stringify(state.gate5?.yandexDirect?.imports||[]);
    els.launcher.hidden=true;els.appShell.hidden=false;activeView="project";activeGateId="gate-0";
    renderProject();saveProjects();
    return guruPersistStateFast({durable:true,quiet:true,cloud:false});
  })()`),true);
  if(process.env.GURU_PASSPORT_V7_BENCH==="1"){
    const times=await evaluate(`(() => {
      for(let i=0;i<60;i++){
        const id="bench-"+i;
        state.project.catalogItemsV189.push({id,name:"Позиция "+i,continuum:"pure_product"});
        megaPlatformSetProductCategoryIds(id,["gifts"],state);
      }
      const render=[],open=[];
      for(let i=0;i<23;i++){
        const host=document.createElement("div"),at=performance.now();
        host.innerHTML=guruPassportMetricsHtml();
        const t=performance.now();
        const row=host.querySelector('details[data-passport-metric-scope="bench-0"]');
        row.open=true;guruPassportPopulateMetricProduct(row);
        if(i>2){render.push(t-at);open.push(performance.now()-t);}
      }
      const stats=values=>{values.sort((a,b)=>a-b);return [values[9],values[18]];};
      const geometry=[".eval",".eval-config",".period-options",".eval input[type=date]",".colheads",".metric-values"].map(sel=>{
        const el=document.querySelector(".metrics-v7 "+sel), c=getComputedStyle(el), r=el.getBoundingClientRect();
        return [r.x,r.y,r.width,r.height,c.fontSize,c.color,c.columnGap,c.gridTemplateColumns];
      });
      return {build:GURU_BUILD_INFO.version,viewport:[innerWidth,innerHeight],geometry,render:stats(render),firstOpen:stats(open)};
    })()`);
    console.log("Passport v7 performance sample (median/p95 ms)",JSON.stringify(times));
    if(process.env.GURU_PASSPORT_V7_SCREENSHOTS){
      const directory=process.env.GURU_PASSPORT_V7_SCREENSHOTS;await mkdir(directory,{recursive:true});
      await evaluate("document.querySelector('.metrics-v7 .eval').scrollIntoView(); true");
      const shot=await page.call("Page.captureScreenshot",{format:"png"});
      await writeFile(directory+"/bench.png",Buffer.from(shot.data,"base64"));
    }
    process.exitCode=0;
  }else{
  await waitFor('guruPassportSourceView(state).checked && document.querySelector(".metrics-v7")');
  const company=ownerSelector(""), gift=ownerSelector("category:gifts"), item=ownerSelector("one"), service=ownerSelector("two");
  assert.equal(await evaluate(`document.querySelector('${company} [aria-pressed=true]').dataset.duration`),"28");
  assert.equal(await textOf(company+' .eval-message'),"Укажите фактическую дату внесения изменений.");
  assert.equal(await evaluate(`document.querySelector(".metrics-v7").textContent.includes("Недоступные показатели")||
    document.querySelector(".metrics-v7").textContent.includes("Контрольная дата, диагностика и ручной ввод")`),false);
  assert.deepEqual(await evaluate(`[...document.querySelectorAll(".metrics-v7 .category>summary")].map(x=>x.textContent.trim())`),
    await evaluate(`[...document.querySelectorAll("[data-passport-catalog] [data-passport-category]>summary")]
      .map(x=>x.querySelector("[data-passport-entity-name]").textContent+x.querySelector(".g2u-purpose").textContent)`));
  const open=id=>evaluate(`(() => {
    const d=document.querySelector('${productSelector(id)}');d.closest(".category").open=true;d.open=true;
    guruPassportPopulateMetricProduct(d);return Boolean(d.querySelector("[data-period-scope]"));
  })()`);
  for(const id of ["one","two","category:gifts"])assert.equal(await open(id),true);
  assert.equal(await evaluate('v7Fetches.some(q=>q.action==="passport-fetch")'),false);
  assert.equal(await evaluate(`document.querySelector('${activeRow("one","calls")} .metric-value:nth-child(2) .val').textContent`),"17");
  const button=(owner,k)=>owner+` button[data-duration="${k}"]`, dateField=(owner,key)=>owner+` [data-period-key="${key}"]`;
  await evaluate(`window.v7RealCommit=guruCommitWorkspaceSave;
    guruCommitWorkspaceSave=()=>false;true`);
  await set(dateField(item,"change"),"2026-11-24","change");
  await wait(1450);
  assert.equal(await evaluate('v7Fetches.filter(q=>q.action==="passport-fetch").length'),0,
    'an edit with unconfirmed persistence must not start provider requests');
  await evaluate("guruCommitWorkspaceSave=v7RealCommit;true");
  await click(button(item,"14"));
  await set(dateField(gift,"change"),"2026-11-25","change");
  await click(button(gift,"7"));
  await set(dateField(company,"change"),"2026-11-04","change");
  await click(button(service,"custom"));
  await set(dateField(service,"custom"),"42","change");
  await set(dateField(service,"change"),"2026-11-20","change");
  await set(dateField(service,"after"),"2026-11-26","change");
  await click(button(item,"28"));await click(button(item,"14"));
  assert.equal(await textOf(item+" .elapsed strong"),"Прошло 8 из 14 дней");
  assert.match(await textOf(item+" .data-status"),/^(Предварительные|Получение данных)$/);
  assert.equal(await textOf(gift+" .elapsed strong"),"Прошло 7 из 7 дней");
  assert.equal(await textOf(service+" .period-overview>div:nth-child(2) .range"),"26.11.2026 - 06.01.2027");
  await evaluate("guruPersistStateFast({durable:true,quiet:true,cloud:false})");
  await waitFor('v7Fetches.some(q=>q.action==="passport-fetch"&&q.products.some(row=>row.productId==="one"&&row.evaluation))');
  await waitFor(`document.querySelector('${activeRow("one","pageviews")} [data-passport-metric-delta]')`);
  assert.equal(await textOf(item+" .coverage"),"Данные получены за 6 из 8 прошедших дней. Полнота проверяется по каждому показателю.");
  assert.equal(await textOf(activeRow("one","traffic")+" .change"),"+100%");
  assert.equal(await textOf(activeRow("one","pageviews")+" .change"),"+50%");
  assert.equal(await evaluate('Boolean(v7ReleaseWebmaster)&&guruPassportSourceView(state).assessmentRunning.get("webmaster").has("one")'),true);
  assert.equal(await evaluate('v7Fetches.filter(q=>q.assessmentOnly).flatMap(q=>q.products).some(p=>p.productId==="one"&&(Date.parse(p.evaluation?.after.end)-Date.parse(p.evaluation?.after.start))/86400000===27)'),false);
  await evaluate('window.v7HoldWebmaster=false;v7ReleaseWebmaster();true');
  await waitFor(`document.querySelector('${activeRow("one","organicClicks")} [data-passport-metric-delta]')`);

  await waitFor(`document.querySelector('${activeRow("","traffic")} [data-passport-metric-delta]')`);
  for(const scope of ["","one","category:gifts","two"]){
    await waitFor(`document.querySelector('${activeRow(scope,"impressions")} [data-passport-metric-delta]')`);
    assert.equal(await textOf(activeRow(scope,"impressions")+" .change"),"+100%");
  }
  assert.equal(await evaluate('JSON.stringify(state.gate5?.yandexDirect?.imports||[])===v7DirectImports'),true);
  assert.equal(await evaluate('v7Fetches.some(q=>q.source==="direct"&&q.assessmentOnly&&q.evaluation?.before.start==="2026-10-07"&&q.campaignIds.join(",")==="111")'),true);
  assert.equal(await evaluate('v7Fetches.filter(q=>q.action==="passport-fetch"&&q.assessmentOnly).every(q=>q.productBatch.length<=2)'),true);
  assert.equal(await evaluate('v7Fetches.some(q=>q.action==="passport-fetch"&&q.evaluation?.before.start==="2026-10-07"&&q.evaluation?.after.end==="2026-12-02")'),true);
  assert.match(await textOf(productSelector('')+' .colheads > div:nth-child(2) small'),/05\.11\.2026/);
  assert.equal(await evaluate('v7Fetches.filter(q=>q.action==="passport-fetch").flatMap(q=>q.products).find(x=>x.productId==="one").url'),"https://synthetic.test/one?id=1");
  assert.equal(await evaluate('v7Fetches.filter(q=>q.action==="passport-fetch").flatMap(q=>q.products).find(x=>x.productId==="category:gifts").url'),"https://synthetic.test/gifts");
  assert.equal(await evaluate(`document.querySelector('${activeRow("one","traffic")} .metric-values').children.length`),3);
  assert.equal(await evaluate(`getComputedStyle(document.querySelector('${activeRow("one","traffic")} .metric-values')).gridTemplateColumns.split(" ").length`),3);

  assert.deepEqual(await evaluate(`(() => {
    const input=document.querySelector('${dateField(service,"custom")}');
    input.focus();input.value="47";
    guruPassportRefreshSourceResults(state);
    const next=document.querySelector('${dateField(service,"custom")}');
    const result=[input===next,document.activeElement===input,next.value,guruPassportV7Settings(state,"two").custom];
    input.value="42";
    return result;
  })()`),[true,true,"47","42"]);

  await evaluate(`window.v7Clock="2026-12-09T10:00:00Z";window.v7Through="2026-12-06";
    guruPassportRefreshMetricFacts();true`);
  assert.equal(await textOf(item+" .data-status"),"Ожидается статистика");
  await evaluate('window.v7Clock="2026-12-10T10:00:00Z";window.v7Through="2026-12-08";guruPassportSyncSources(state,true)');
  await waitFor(`document.querySelector('${item} .data-status')?.textContent==="Итоговые"`);
  assert.equal(await evaluate('JSON.stringify(state.project.passportSourcesV1.baselines.company)===v7Before'),true);
  assert.deepEqual(await evaluate(`(() => {
    const store=guruPassportSourceRead(state), timing=guruPassportV7Period(state,"one");
    const plan=timing.plan;
    const configured=guruPassportV7Coverage(store,"one",plan,"metrika");
    const latest=configured.rows.find(row=>row.role==="after"&&row.row.period.end===plan.after.end&&row.row.method.report==="landing-visits");
    const before=configured.rows.find(row=>row.role==="baseline"&&row.row.method.report==="landing-visits");
    const storeCopy=structuredClone(store);
    const old=storeCopy.entries.metrika;
    old.datasets=[latest.row];
    const planKey=guruPassportV7Signature(plan);
    const key=guruPassportV7Key("one");
    storeCopy.baselines[key]={period:plan.before,facts:{metrika:before.row},supplements:{}};
    storeCopy.assessment.results={};
    const detached={...state,project:{...state.project,passportSourcesV1:storeCopy}};
    const model=guruPassportV7ScopeModel(detached,"one");
    const traffic=model.metrics.find(r=>r.meta[0]==="traffic");
    const oldGoal=structuredClone(configured);
    oldGoal.rows.push({...latest,row:{...latest.row,method:{...latest.row.method,goal:"100"},metrics:{traffic:999,targetVisits:50}}});
    const goalStore={...store,assessment:{...store.assessment,results:{...store.assessment.results,
      [key]:{[planKey]:{metrika:oldGoal}}}}};
    const shadow={...state,project:{...state.project,passportSourcesV1:goalStore}};
    return [traffic.left?.value??null,traffic.right?.value??null,traffic.comparison.n??0,model.status,
      guruPassportV7Facts(shadow,"one",timing).find(x=>x.row.metrics.traffic===999).row.metrics.targetVisits??null,
      guruPassportV7Due(store,"one",plan,"metrika","v7-metrika",latest.row.method.url,"101")];
  })()`),[null,null,0,"Ожидается статистика",null,true]);
  assert.deepEqual(await evaluate('Object.keys(state.project.passportSourcesV1.assessment.settings).sort()'),["category:gifts","company","product:one","product:two"]);
  await waitFor('!guruPassportSourceJobs.has(state)');
  await evaluate('window.v7DirectSettling=true;true');
  await set(dateField(company,"after"),"2026-11-06","change");
  await waitFor(`guruPassportSourceRead(state).attempts.direct?.evaluation?.company?.error==="direct_statistics_settling"&&
    !guruPassportSourceJobs.has(state)`);
  await waitFor(`!guruPassportV7ScopeModel(state,"").metrics.find(row=>row.meta[0]==="impressions").right`);
  await evaluate(`window.v7Clock="2026-12-11T10:00:00Z";window.v7DirectSettling=false;window.v7DirectZero=true;
    guruPassportV7Wake(state);true`);
  await waitFor(`guruPassportV7ScopeModel(state,"").metrics.find(row=>row.meta[0]==="impressions").right?.value===0`);
  for(const key of ["impressions","clicks","cost"]){
    assert.equal(await textOf(activeRow("",key)+" .change"),"−100%");
  }
  assert.equal(await textOf(activeRow("one","impressions")+" .change"),"+100%");
  assert.equal(await evaluate('JSON.stringify(state.project.passportSourcesV1.baselines.company)===v7Before'),true);
  const settings=await evaluate('JSON.stringify(state.project.passportSourcesV1.assessment.settings)');
  await evaluate('guruPersistStateFast({durable:true,quiet:true,cloud:false})');
  await evaluate("window.v7BeforeReload=true;sessionStorage.setItem('v7Before',v7Before);true");
  await page.call("Page.reload");
  await waitFor('!window.v7BeforeReload && typeof state!=="undefined" && state?.project?.id==="passport-v7-local" && document.querySelector(".metrics-v7")');
  assert.equal(await evaluate('JSON.stringify(state.project.passportSourcesV1.assessment.settings)'),settings);
  assert.equal(await evaluate('guruPassportResultsCard().currentResults.find(x=>x.key==="calls").value'),17);
  assert.equal(await evaluate('JSON.stringify(state.project.passportSourcesV1.baselines.company)===sessionStorage.getItem("v7Before")'),true);
  assert.equal(await evaluate('guruPassportV7ScopeModel(state,"one").metrics.find(row=>row.meta[0]==="traffic").right.value'),20);

  await evaluate("window.v7ManagedDirect=true;guruPassportCheckSources(state,true)");
  await waitFor('v7Fetches.some(q=>q.action==="passport-fetch"&&q.source==="direct"&&q.bindingId==="v7-direct-managed"&&!q.manual)');
  await waitFor('state.project.passportSourcesV1.entries.direct.connectionId==="v7-direct-managed"&&!guruPassportSourceJobs.has(state)');
  await evaluate('window.v7ExpiredDirect=true;guruPassportSyncSources(state,true,"direct")');
  await waitFor('guruPassportSourceRead(state).attempts.direct?.error==="authorization_revoked"&&!guruPassportSourceJobs.has(state)');
  const managedReadsBefore=await evaluate('v7Fetches.filter(q=>q.action==="passport-fetch"&&q.source==="direct").length');
  await evaluate('window.v7ExpiredDirect=false;window.v7DirectGrant="grant-2";guruPassportCheckSources(state,true)');
  await waitFor(`v7Fetches.filter(q=>q.action==="passport-fetch"&&q.source==="direct"&&!q.manual).length>0 &&
    v7Fetches.filter(q=>q.action==="passport-fetch"&&q.source==="direct").length>${managedReadsBefore}`);
  await waitFor(`guruPassportSourceRead(state).attempts.direct?.accountVersion==="grant-2"&&
    !guruPassportSourceRead(state).attempts.direct?.error&&!guruPassportSourceJobs.has(state)`);
  await evaluate(`document.querySelector('[data-passport-source="direct"] [data-passport-source-toggle="guide"]').click();true`);
  await waitFor('guruPassportSourceView(state).delegation?.direct?.result?.verification?.status==="available"');
  assert.equal(await evaluate('v7Fetches.find(q=>q.action==="passport-discover"&&q.source==="direct").v7'),true);
  console.log("PASS Passport reads a new managed binding or a restored authorization automatically, without a click");
  await waitFor('!guruPassportSourceJobs.has(state)');
  // The actual 150-day pair, but with independent synthetic advertising facts.
  await evaluate('window.v7HoldWebmaster=false;true');
  for(const scope of [item,company]){
    await click(button(scope,"custom"));
    await set(dateField(scope,"custom"),"150","change");
    await set(dateField(scope,"change"),"2026-07-01","change");
  }
  await waitFor(`v7Fetches.some(q=>q.source==="direct"&&q.assessmentOnly&&q.evaluation?.before.start==="2026-02-01"&&
    q.evaluation?.after.end==="2026-11-28"&&!q.manual&&!q.productBatch.length)`);
  await waitFor(`guruPassportV7ScopeModel(state,"").metrics.find(row=>row.meta[0]==="impressions").right?.value===101`);
  assert.deepEqual(await evaluate(`(() => {
    const m=guruPassportV7ScopeModel(state,"").metrics.find(row=>row.meta[0]==="impressions");
    return [m.left.value,m.right.value,m.comparison.n,m.comparison.value,m.comparison.delta];
  })()`),[0,101,150,"Не рассчитано","+101"]);
  await waitFor('guruPassportSourceRead(state).attempts.direct?.evaluation?.["product:one"]?.error==="report_pending"&&!guruPassportSourceJobs.has(state)');
  assert.equal(await evaluate('v7Fetches.some(q=>q.source==="direct"&&q.evaluation?.before.start==="2026-02-01"&&q.productBatch.length>0)'),false);
  assert.deepEqual(await evaluate(`g6CalendarReadStored("passport-v7-local").then(({raw})=>{
    const project=JSON.parse(raw).project, timing=guruPassportV7Period(state,"");
    return [guruPassportV7Coverage(project.passportSourcesV1,"",timing.plan,"direct").rows.find(entry=>entry.role==="after").row.metrics.clicks,
      JSON.stringify(project.passportSourcesV1.baselines.company)===sessionStorage.getItem("v7Before")];
  })`),[6,true]);
  for(let failure=2;failure<=5;failure++){
    await evaluate(`(() => {
      const attempt=guruPassportSourceRead(state).attempts.direct.evaluation["product:one"];
      window.v7Clock=new Date(attempt.retryAt+100).toISOString();
      guruPassportV7Wake(state);return true;
    })()`);
    await waitFor(`guruPassportSourceRead(state).attempts.direct.evaluation["product:one"].failures===${failure}&&
      !guruPassportSourceJobs.has(state)`);
  }
  assert.equal(await evaluate('guruPassportSourceRead(state).attempts.direct.evaluation["product:one"].retryAt'),0);
  assert.match(await textOf(activeRow("one","impressions")+" .why"),/повторы исчерпаны/);
  console.log("PASS Passport v7 150-day company reports save despite page-only pending, show zero-base delta and bounded retry outcome");
  assert.equal(await evaluate('guruPassportV7ScopeModel(state,"").metrics.find(row=>row.meta[0]==="ctr").leftMissing'),"Не рассчитано");
  assert.match(await textOf(activeRow("one","targetVisits")+" .why"),/цель в Gate 2/);
  assert.match(await textOf(activeRow("one","leads")+" .why"),/не отделяет заявки от заказов/);
  assert.match(await textOf(activeRow("one","calls")+" .why"),/Клики по номеру не считаются звонками/);
  await waitFor('!guruPassportSourceJobs.has(state)');
  const browserSavedSubmission=await evaluate(`(async()=>{
    const input=guruPassportSourceInputs(state);
    const stale={...input,_assessmentScopes:["one"],products:input.products.map(row=>row.productId==="one"?
      {...row,evaluation:{...row.evaluation,change:"2026-07-12"}}:row)};
    const before=JSON.stringify(guruPassportSourceRead(state).assessment);
    const connectionId=guruPassportSourceView(state).info.webmaster.connectionId;
    const projectId=state.project.id,submission={at:Math.floor(Date.now()),reason:"url_export_http_504"};
    const r=await guruPassportCommitSources(state,projectId,stale,
      {webmaster:{source:"webmaster",target:input.target,projectId,connectionId,datasets:[],urlExport:{submission}}},
      {webmaster:{target:input.target,connectionId,urlSubmission:submission,evaluation:{discard:true}}},()=>{});
    const {raw}=await g6CalendarReadStored(projectId), persisted=JSON.parse(raw).project.passportSourcesV1;
    return [r.saved,r.stale,persisted.attempts.webmaster.urlSubmission?.reason,
      !persisted.attempts.webmaster.evaluation?.discard,before===JSON.stringify(persisted.assessment)];
  })()`);
  assert.deepEqual(browserSavedSubmission,[true,["webmaster"],"url_export_http_504",true,true]);
  const prototype=process.env.GURU_PASSPORT_V7_PROTOTYPE;
  if(prototype){
    const ref=await newPage(pathToFileURL(prototype).href);
    const signature=`(() => {
      const root=document.querySelector(".metrics-v7")||document.querySelector("[aria-labelledby=metrics-title]");
      const pick=(sel,props)=>Object.fromEntries(props.map(prop=>[prop,getComputedStyle(root.querySelector(sel))[prop]]));
      return [pick(".eval",["paddingTop","paddingBottom","borderTopWidth","marginBottom"]),pick(".eval-config",["columnGap","maxWidth"]),
        pick(".metric-title .metric",["fontSize","fontWeight"]),pick(".period-options",["borderRadius","paddingTop"]),
        pick(".eval input[type=date]",["fontSize","fontWeight","borderRadius","height"]),pick(".eval-head h3",["fontSize","fontWeight"]),
        pick(".colheads",["columnGap","marginTop"]),pick(".metric-values",["columnGap"])];
    })()`;
    const get=async(tab,expression)=>(await tab.call("Runtime.evaluate",{expression,returnByValue:true})).result.value;
    for(let i=0;i<60&&!await get(ref,'Boolean(document.querySelector(".metric-values"))');i++)await wait(100);
    assert.deepEqual(await evaluate(signature),await get(ref,signature));
    assert.deepEqual(await evaluate('[innerWidth,innerHeight]'),await get(ref,'[innerWidth,innerHeight]'));
    if(process.env.GURU_PASSPORT_V7_SCREENSHOTS){
      const directory=process.env.GURU_PASSPORT_V7_SCREENSHOTS;await mkdir(directory,{recursive:true});
      await ref.call("Runtime.evaluate",{expression:"document.querySelector('.eval').scrollIntoView()"});
      await evaluate("document.querySelector('.metrics-v7 .eval').scrollIntoView(); true");
      for(const [tab,name] of [[ref,"prototype"],[page,"guru"]]){
        const shot=await tab.call("Page.captureScreenshot",{format:"png"});
        await writeFile(directory+"/"+name+".png",Buffer.from(shot.data,"base64"));
      }
    }
    ref.close();
    console.log("PASS prototype comparison at 1330×940: sizes, spacing, typography, columns");
  }
  await evaluate(`(async()=>{
    const projectId=state.project.id,key=WORKSPACE_STORAGE_PREFIX+projectId;
    const raw=localStorage.getItem(key)||(await guruWorkspaceIdbReadV1(projectId))?.serialized;
    const foreign=JSON.parse(raw);
    foreign.updatedAt="2099-12-03T10:00:00Z";foreign._guruTabId="fixture-other-tab";foreign.project.name="Чужая запись";
    const remote=JSON.stringify(foreign);
    const marker=WORKSPACE_IDB_MARKER_PREFIX+projectId;
    await guruWorkspaceIdbDeleteV1(projectId);
    localStorage.removeItem(marker);guruWorkspaceIdbMode.delete(projectId);localStorage.setItem(key,raw);
    g6CalendarWorkspaceBasis.set(state,raw);
    const read=guruWorkspaceIdbReadV1;
    guruWorkspaceIdbReadV1=async id=>{
      const result=await read(id);
      if(id===projectId)localStorage.setItem(key,remote);
      return result;
    };
    try{
      const migrated=await guruWorkspaceIdbCommit(projectId,raw,key,guruInvalidateQueuedWorkspaceSave(key),null,state,true);
      if(migrated||localStorage.getItem(key)!==remote||localStorage.getItem(marker))
        throw Error("migration readback removed a newer local save");
    }finally{guruWorkspaceIdbReadV1=read;}
    if(await guruWorkspaceIdbReadV1(projectId))throw Error("aborted migration left an unpublished record");
    g6CalendarWriteConflicts.delete(state);
    g6CalendarWorkspaceBasis.set(state,remote);
    const migrated=await guruWorkspaceIdbCommit(projectId,raw,key,guruInvalidateQueuedWorkspaceSave(key),null,state,true);
    if(!migrated||localStorage.getItem(key)!==null||(await guruWorkspaceIdbReadV1(projectId)).serialized!==raw)
      throw Error("migration cannot retry after reopening the newer local save");
    g6CalendarWorkspaceBasis.set(state,raw);
    state.project.name="Мой несохранённый черновик";_guruTabDirty=true;
    document.activeElement?.blur();
    await guruWorkspaceIdbWriteV1(projectId,remote);
    const saved=await guruPersistStateFast({durable:true,quiet:true,cloud:false});
    if(saved||(await guruWorkspaceIdbReadV1(projectId)).serialized!==remote||!g6CalendarWriteConflicts.has(state))
      throw Error("ordinary autosave overwrote a newer IndexedDB version");
    g6CalendarWriteConflicts.delete(state); // independently verify the storage notification guard
    window.dispatchEvent(new StorageEvent("storage",{key:WORKSPACE_IDB_MARKER_PREFIX+projectId,newValue:"fixture-foreign-commit"}));
    return true;
  })()`);
  await waitFor('g6CalendarWriteConflicts.has(state)');
  assert.equal(await evaluate('state.project.name'),"Мой несохранённый черновик");
  await evaluate(`window.v7OldWorkspace=state;_guruTabDirty=false;g6CalendarWriteConflicts.delete(state);
    window.dispatchEvent(new StorageEvent("storage",{key:WORKSPACE_IDB_MARKER_PREFIX+state.project.id,newValue:"fixture-foreign-commit"}));true`);
  await waitFor('state!==v7OldWorkspace && guruPassportV7Timers.get(state)?.due.has(null)');
  assert.equal(await evaluate('guruPassportV7Seen.get(state).has("one")'),true);
  console.log("PASS Passport v7 API lifecycle: unconfirmed settings send no requests, IDB CAS and migration preserve data, passive adoption restores the queue");
  await waitFor('!guruPassportSourceJobs.has(state)');
  const latePeriod=await evaluate(`(async()=>{
    const input={...guruPassportSourceInputs(state),_assessmentScopes:["one"]};
    const settings=guruPassportSourceRead(state).assessment.settings["product:one"];
    const projectId=state.project.id,connectionId=guruPassportSourceView(state).info.webmaster.connectionId;
    const submission={at:Math.floor(Date.now())+1,reason:"url_export_submit_unconfirmed"};
    const realWrite=guruCommitWorkspacePatch;
    let writes=0, liveChange;
    guruCommitWorkspacePatch=async args=>{
      if(++writes===1){
        liveChange=settings.change==="2026-06-30"?"2026-06-29":"2026-06-30";
        settings.change=liveChange;
      }
      return realWrite(args);
    };
    try{
      const r=await guruPassportCommitSources(state,projectId,input,
        {webmaster:{source:"webmaster",target:input.target,projectId,connectionId,datasets:[],urlExport:{submission}}},
        {webmaster:{target:input.target,connectionId,urlSubmission:submission,evaluation:{discard:true}}},()=>{});
      const {raw}=await g6CalendarReadStored(projectId), persisted=JSON.parse(raw).project.passportSourcesV1;
      return [r.saved,r.stale,writes,persisted.attempts.webmaster.urlSubmission?.reason,
        !persisted.attempts.webmaster.evaluation?.discard,persisted.assessment.settings["product:one"].change===liveChange];
    }finally{guruCommitWorkspacePatch=realWrite;}
  })()`);
  assert.deepEqual(latePeriod,[true,["webmaster"],2,"url_export_submit_unconfirmed",true,true]);
  console.log("PASS Passport Webmaster stop marker survives a stale period response without committing its assessment");
  assert.deepEqual(await evaluate(`(()=>{
    const input=guruPassportSourceInputs(state);
    const changed={...input,directProducts:input.directProducts.map(row=>row.productId==="category:gifts"?
      {...row,url:input.target+"formerly-other"}:row)};
    const row={scope:"one",method:{report:"AD_PERFORMANCE_REPORT",passportTarget:input.target,
      campaigns:input.campaignIds,ownership:"dated-ad-delivery-v1",usesLanding:true}};
    return [guruPassportV7ScopeBasis(input,["one"],"direct")!==guruPassportV7ScopeBasis(changed,["one"],"direct"),
      guruPassportV7ScopeBasis(input,[""],"direct")===guruPassportV7ScopeBasis(changed,[""],"direct"),
      guruPassportV7AssessmentCoverage(row,"direct",{...input,uniqueLanding:false}),
      guruPassportV7AssessmentCoverage({...row,method:{...row.method,usesLanding:false}},"direct",{...input,uniqueLanding:false})];
  })()`),[true,true,false,true]);
  console.log("PASS Passport Direct checks off-batch landing owners at CAS, keeps only ID-proven data for shared URLs");
  console.log("PASS Passport v7 browser: periods, independent scopes, 8/14 calendar with 6/8 data, delay/final, category links, reload and original data");
  console.log("PASS working browser "+await evaluate("window.GURU_BUILD_INFO.version"));
  }
}finally{
  page?.close();
  if(browserContextId)await browser.call("Target.disposeBrowserContext",{browserContextId}).catch(()=>{});
  browser?.close();
}

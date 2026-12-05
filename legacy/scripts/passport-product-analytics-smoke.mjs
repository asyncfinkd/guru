import assert from "node:assert/strict";
import {createRequire} from "node:module";
const require=createRequire(import.meta.url);
const {inputs,measurementPeriods,exactUrl,pageExpression,metrika,webmasterPages,parseWebmasterExport}=require("../yandex-passport.cjs");
const now="2026-12-03T22:01:00Z", zone="Europe/Moscow", target="https://landing.test/";
assert.deepEqual(measurementPeriods(now,zone,"2026-12-01"),{
  start:"2026-12-01",days:3,current:{start:"2026-12-01",end:"2026-12-03"},
  before:{start:"2026-11-01",end:"2026-11-30"},comparison:{start:"2026-11-28",end:"2026-11-30"}});
assert.equal(measurementPeriods(now,zone,"2026-12-04"),null);
assert.equal(measurementPeriods(now,zone,"2026-02-31"),null);
assert.deepEqual(measurementPeriods(now,zone,"2025-12-01").current,{start:"2026-11-04",end:"2026-12-03"});
const goat=target+"gifts?item=goat&size=M";
assert.equal(exactUrl(target+"gifts?item=goat&utm_source=search&size=M",target),goat);
assert.equal(exactUrl(target+"gifts?item=goat&utm_product=meaningful",target),target+"gifts?item=goat&utm_product=meaningful");
assert.equal(exactUrl("https://another.test/gifts?item=goat",target),"");
assert.equal(exactUrl(goat+"#detail",target),"");
const regexp=new RegExp(pageExpression(goat).replace("(?i:","(?:"));
for(const raw of [goat,goat+"&utm_campaign=test",target+"gifts?utm_content=x&item=goat&utm_id=1&size=M"])assert(regexp.test(raw));
for(const raw of [goat+"&item=other",target+"gifts?item=other&size=M",goat+"&utm_other=danger",goat+"#test",target+"gifts/fake?item=goat&size=M"])assert(!regexp.test(raw));
const inp=inputs({source:"metrika",catalogV2:true,counter:"1",goal:"2",start:"2026-12-01",fullHistory:true,
  products:[{productId:"g",url:goat,start:"2026-12-01",goal:"2",history:true},{productId:"x",url:target+"x"},{productId:"y",url:target+"x?utm_source=x"},{productId:"z",url:target+"z"}],
  productBatch:["g"]},target);
assert.deepEqual(inp.products.map(item=>item.productId),["g","z"]);
const called=[];
const read=async path=>{
  const url=new URL(path), q=Object.fromEntries(url.searchParams), metrics=q.metrics?.split(",");
  called.push([url.pathname,q]);
  if(url.pathname==="/management/v1/counter/1")
    return {counter:{id:1,site:"landing.test",time_zone_name:zone,name:"Counter"}};
  if(url.pathname.endsWith("/goals"))return {goals:[{id:2}]};
  const page=metrics[0]==="ym:pv:pageviews", landing=q.filters.includes("=~");
  const totals=page?[15,9]:landing?[10,8,20,2.1,48,1,1]:[20,16,2,2];
  return {query:{...q,metrics,...(page?{attribution:"CROSS_DEVICE_LAST_SIGNIFICANT"}:{})},totals,sampled:false,total_rows:1,data:[{dimensions:[{name:"Поиск"}],metrics:totals}]};
};
const report=await metrika(inp,read,now);
assert.equal(report.datasets.length,3);
assert.equal(report.comparisons.length,3);
assert.equal(report.historical.length,3);
assert(report.historical.every(row=>row.period.start==="2026-11-01"&&row.period.end==="2026-11-30"));
const afterWeakComparison=await metrika(inp,path=>{
  const q=new URL(path).searchParams;
  if(q.get("date1")==="2026-11-28"&&q.get("filters")?.startsWith("ym:s:startURLDomain"))
    throw Object.assign(new Error("network_unavailable"),{code:"network_unavailable"});
  return read(path);
},now);
assert.equal(afterWeakComparison.historical.length,3);
assert.equal(afterWeakComparison.comparisons.length,2);
assert.deepEqual(report.datasets.map(row=>row.method.report),["visits","landing-visits","page-hits"]);
assert.equal(report.datasets[1].metrics.traffic,10);
assert.equal(report.datasets[1].metrics.bounceRate,20);
assert.equal(report.datasets[1].metrics.metrikaConversion,10);
assert.equal(report.datasets[2].metrics.pageUsers,9);
assert.equal(report.datasets[2].metrics.traffic,undefined);
assert(called.some(([_,q])=>q.filters?.startsWith("ym:s:startURL=~") && q.filters.includes("item=goat")));
assert(called.some(([_,q])=>q.filters?.startsWith("ym:pv:URL=~")));
const resource={id:"synthetic",site:target};
const point=(field,value)=>({date:"2026-12-02",field,value});
const payload={count:2,text_indicator_to_statistics:[{text_indicator:{type:"URL",value:new URL(goat).pathname+new URL(goat).search},
  statistics:[point("IMPRESSIONS",22),point("CLICKS",5),point("POSITION",2)]},
  {text_indicator:{type:"URL",value:goat+"&other=1"},statistics:[point("IMPRESSIONS",100)]}]};
const wm=webmasterPages(payload,inp.products,()=>({start:"2026-12-01",end:"2026-12-02"}),resource,now);
assert.equal(wm.length,1);
assert.equal(wm[0].metrics.organicImpressions,22);
assert.equal(wm[0].metrics.organicPosition,2);
assert.equal(wm[0].complete,false);
const csv='date,host,url,query,region,clicks,impressions,position\n'+
  '2026-12-02,landing.test,/gifts?item=goat&size=M,"query, ""a""",123,2,7,3\n'+
  '2026-12-02,landing.test,/gifts?item=goat&size=M,q,123,3,8,2\n';
assert.deepEqual(parseWebmasterExport(csv,{url:goat},new Set(["2026-12-02"])),[["2026-12-02",15,5,37]]);
assert.throws(()=>parseWebmasterExport(csv.replace("item=goat","item=other"),{url:goat},new Set(["2026-12-02"])),/api_schema/);
assert.throws(()=>parseWebmasterExport(csv+csv.split("\n")[1],{url:goat},new Set(["2026-12-02"])),/api_schema/);
console.log("PASS Passport product pages, split metric families, exact periods and URL coverage, archive CSV scope");

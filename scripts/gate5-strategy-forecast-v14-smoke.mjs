import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {readFileSync,writeFileSync} from "node:fs";
import vm from "node:vm";
const require=createRequire(import.meta.url);
const {GuruPassportPeriods}=require("../platform-relations.js");
const host=readFileSync(new URL("../gate8-workbench.js",import.meta.url),"utf8");
const vmContext=vm.createContext({GuruPassportPeriods,g6CalendarDate:v=>GuruPassportPeriods.valid(v)?v:""});
const fragment=host.slice(host.indexOf("/* V14 presentation"),host.lastIndexOf('document.addEventListener("DOMContentLoaded",gsfV14Install'));
const {gsfV14Period,gsfV14Coverage,gsfV14FactsFor,gsfV14Ratio}=vm.runInContext(fragment+
  "\n({gsfV14Period,gsfV14Coverage,gsfV14FactsFor,gsfV14Ratio})",vmContext);
const json=value=>JSON.parse(JSON.stringify(value));
const period=gsfV14Period({forecastPeriodV14:{change:"2026-11-16",duration:"14",custom:""}}, "2026-11-20");
assert.deepEqual(json(period.before),{start:"2026-11-02",end:"2026-11-15"});
assert.deepEqual(json(period.after),{start:"2026-11-17",end:"2026-11-30"});
assert.equal(period.elapsed,3);
assert.equal(gsfV14Period({forecastPeriodV14:{change:"2026-11-16",duration:"custom",custom:""}}, "2026-11-20").plan,null);
assert.equal(gsfV14Period({periodStart:"2026-11-17",periodEnd:"2026-11-30",forecastPeriodV14:{change:"",duration:"14"}}, "2026-11-22").plan,null);
const h={start:"2026-01-01",end:"2026-01-03"};
const evidence=[{periodStart:h.start,periodEnd:"2026-01-02",axis:"a"},{periodStart:h.end,periodEnd:h.end,axis:"a"}];
assert(gsfV14Coverage(evidence,h));
assert.equal(gsfV14FactsFor(evidence,h,"a").length,2);
assert.equal(gsfV14FactsFor(evidence,h,"b").length,0);
assert.equal(gsfV14FactsFor([...evidence,{...evidence[1]}],h).length,0);
assert.equal(gsfV14FactsFor([{...evidence[0],periodEnd:h.start},evidence[1]],h).length,0);
assert.equal(gsfV14FactsFor([evidence[0],{...evidence[1],axis:"b"}],h).length,0);
assert.equal(gsfV14Ratio(0,100),0);
assert(Number.isNaN(gsfV14Ratio(100,0)));
const pace=vm.runInContext("gsfV14Pace",vmContext);
const record=(period,value,axis="one")=>({period,metrics:{traffic:value},source:"Метрика",axis});
const basis=record(period.before,140);
const elapsed=record({start:period.after.start,end:"2026-11-19"},18);
assert.equal(pace([basis,elapsed],period).traffic.value,128);
assert.equal(pace([basis],period).traffic,undefined);
assert.equal(pace([basis,{...elapsed,axis:"other"}],period).traffic,undefined);
const upcoming=gsfV14Period({forecastPeriodV14:{change:"2026-11-16",duration:"14"}}, "2026-11-16");
assert.equal(pace([record(upcoming.before,0)],upcoming).traffic.value,0);
assert.equal(pace([basis,record(upcoming.before,0)],upcoming).traffic,undefined);
assert.equal(pace([record({start:"2026-11-01",end:"2026-11-14"},28)],upcoming).traffic.value,28);
assert.equal(pace([record({start:"2026-11-14",end:"2026-11-15"},20)],upcoming).traffic,undefined);
assert.equal(pace([record({start:"2026-10-01",end:"2026-10-31"},310)],upcoming).traffic,undefined);
const ended=gsfV14Period({forecastPeriodV14:{change:"2026-11-16",duration:"14"}}, "2026-12-01");
assert.equal(pace([basis],ended).traffic,undefined);
assert.equal(pace([record(ended.after,0)],ended).traffic.value,0);
const campaign={rows:[{axis:"campaign",clicks:{valid:true,value:10},leads:{valid:true,value:20},
  impressions:{valid:true,value:2},spend:{valid:true,value:100}}],context:{campaignLabel:"Выбранная кампания"}};
const conditional=vm.runInContext("gsfV14Estimates",vmContext)([],upcoming,campaign);
assert.equal(conditional.leads.value,20);
assert.equal(conditional.cpc.value,10);
assert.equal(conditional.ctr,undefined);
assert.equal(conditional.clickToLead,undefined);
const decide=vm.runInContext("gsfV14ContentDecisions",vmContext);
const findingModel={scopeId:"fixture-product",values:{},estimates:{},partial:[],sourceContext:{
  facts:{observations:{items:["купить подарок"]}},competitors:[],network:[],disputed:[],messages:[],ideas:[],publications:[],articles:[],
  search:[{id:"g1",intent:"подарок",headings:["купить","подарок"]}]}};
assert.deepEqual(Array.from(decide(findingModel)),[]);
findingModel.sourceContext.search[0].headings.push("Купить подарок зимой");
const searchFinding=decide(findingModel)[0];
assert.match(searchFinding.basis,/«Купить подарок зимой»/);
assert.equal(searchFinding.target.groupId,"g1");
findingModel.sourceContext.publications=[{id:"p1",title:"Одна тема"},{id:"p2",title:"Одна тема"}];
const linked=vm.runInContext("gsfV14PublicationIdea",vmContext);
const publication={id:"A",sourceIdeaId:"X"}, otherPublication={id:"B"};
assert.equal(linked(publication,[{id:"X",publicationId:"B"}],[publication,otherPublication]),null);
assert.equal(linked(publication,[{id:"X",publicationId:"A"}],[publication]).id,"X");
const getReview=vm.runInContext("gsfV14EconomicsReview",vmContext);
const economicPeriod={start:"2026-11-01",end:"2026-11-30"};
const savedReview={fingerprint:JSON.stringify({business:{periodStart:economicPeriod.start,periodEnd:economicPeriod.end}}),domain:"unit",scope:"product",at:"2026-11-10",stage:"awaiting_facts",questions:[{question:"Стоимость партии?",field_ids:["materials:own:cost"]}]};
const answer={source_period:economicPeriod,id:"owned",product_id:"p",answer:"10 шт.",at:"2026-11-09"};
const economicStore={reviews:{p:savedReview},facts:[answer,{...answer,product_id:"other"},{...answer,at:"2026-12-01"},{...answer,source_period:{start:"2026-11-01",end:"2026-12-15"}}]};
assert.deepEqual(json(getReview(economicStore,"p").answers),[answer]);
assert.equal(getReview(economicStore,"other"),null);
const econEvidence=vm.runInContext("gsfV14EconomicEvidence",vmContext);
const costContext={field:"materials:A:cost",answers:["materials:B:qty","materials:A:qty","business.volume","materials:B:cost","materials:A:cost"]
  .map(key=>({id:key,field_ids:[key],answer:"10",at:"2026-11-09"}))};
assert.deepEqual(json(econEvidence(costContext).map(row=>row.fact.id)),["materials:A:qty","business.volume","materials:A:cost"]);
assert.deepEqual(json(econEvidence({field:"append:materials",answers:[{field_ids:["append:labor"]}]})),[]);
const first=decide(findingModel).find(x=>x.target.publicationId);
findingModel.sourceContext.publications[0].date="2026-11-03";
const second=decide(findingModel).find(x=>x.target.publicationId);
assert.notEqual(first.id,second.id);
assert.equal(second.target.publicationId,"p2");
console.log("PASS V14 identical forecast horizons, explicit missing vs zero, no joined partial/mixed windows");
if(process.env.GURU_STRATEGY_V_BROWSER!=="1")process.exit(0);
const browserPort=process.env.GURU_CHROME_DEBUG_PORT;
const appUrl=process.env.GURU_APP_URL||"http://localhost:3000/";
const projectId="strategy-v14-fixture";
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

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
let referencePage;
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
  throw new Error(`Timeout: ${expression}`);
};


try {
  const version=await (await fetch(`http://127.0.0.1:${browserPort}/json/version`)).json();
  browser=new Cdp(version.webSocketDebuggerUrl);
  await browser.ready;
  ({browserContextId}=await browser.call("Target.createBrowserContext"));
  ({targetId}=await browser.call("Target.createTarget",{url:"about:blank",browserContextId}));
  const targets=await (await fetch(`http://127.0.0.1:${browserPort}/json`)).json();
  page=new Cdp(targets.find(row=>row.id===targetId).webSocketDebuggerUrl);
  await page.ready;
  await page.call("Runtime.enable");
  await page.call("Page.enable");
  await page.call("Emulation.setDeviceMetricsOverride",{width:1440,height:960,deviceScaleFactor:1,mobile:false});
  await page.call("Page.addScriptToEvaluateOnNewDocument",{source:`{
    const original=window.fetch.bind(window);
    window.fetch=(input,init)=>String(input).includes("/api/")?Promise.resolve(new Response('{"ok":false}',{status:403})):original(input,init);
  }`});
  await page.call("Page.navigate",{url:appUrl});
  await waitFor('document.readyState==="complete" && typeof gsfV14Render==="function"');
  await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
  assert.equal(await evaluate(`(async()=>{
    rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();
    const meta={id:"${projectId}",name:"Синтетический проект",lifecycleStatus:"active",createdAt:"2026-09-01T10:00:00Z"};
    activeProjectId=meta.id;projects=[meta];state=createFreshWorkspace(meta);
    state.project.catalogItemsV189=[{id:"one",name:"Тестовый товар",continuum:"pure_product"},{id:"two",name:"Тестовая услуга",continuum:"pure_service"}];
    prepareSystemCards(state);
    const day=guruPassportV7Today();
    const start=GuruPassportPeriods.shift(day,1), end=GuruPassportPeriods.shift(day,7);
    const beforeStart=GuruPassportPeriods.shift(day,-7), beforeEnd=GuruPassportPeriods.shift(day,-1);
    state.gate8Forecast.companyForecast={forecastPeriodV14:{change:day,duration:"7",custom:7},history:[]};
    state.gate8Forecast.byProduct.one={compactV3:{campaignId:"c1",forecastPeriodV14:{change:day,duration:"7",custom:7}},history:[],manual:{unchanged:true}};
    ensureGate5State();
    state.gate4Production ||= {};
    state.gate5.goals=[{id:"goal-product",product_id:"one",productId:"one",metric:"leads",targetValue:10,periodStart:start,deadline:end,budget:1000}];
    const evaluation={confirmed:true,tool:"yandex_search",accountId:"account",currency:"RUB",timeZone:"Europe/Moscow",conversionKind:"lead",conversionDefinition:"Принятые заявки"};
    state.gate5.campaignRegistry=[{id:"c1",cabinetId:"1001",product_id:"one",name:"Синтетическая",evaluation}];
    state.gate5.periodSnapshots=[{id:"r1",campaignId:"c1",product_id:"one",reportType:"perf",periodStart:beforeStart,periodEnd:beforeEnd,
      evaluation,spend:1000,impressions:400,clicks:100,leads:20,conversions:20}];
    state.gate4Production.forecastAssumptionsByProduct={one:{budget:2000,periodStart:start,periodEnd:end}};
    const launch=JSON.stringify(state.gate4Production);
    sessionStorage.setItem("oldLaunch",launch);
    els.launcher.hidden=true;els.appShell.hidden=false;activeView="gate";activeGateId="gate-3";
    saveProjects();
    if(!(await guruPersistStateFast({durable:true,quiet:true,cloud:false})))return false;
    renderGate();renderGateNav();
    return true;
  })()`),true);
  await waitFor('document.querySelector("[data-gsf-workspace]")');
  assert.deepEqual(await evaluate(`[...document.querySelectorAll(".gsf-v14 .command-part h2")].map(x=>x.textContent)`),
    ["Цель и период","Исходные показатели","Прогноз Aladdin","Рекомендации Aladdin"]);
  assert.deepEqual(await evaluate(`[document.querySelectorAll(".gsf-v14 .stage").length,document.querySelectorAll(".gsf-v14 details").length,
    document.querySelectorAll(".gsf-v14 input[type=range]").length,document.querySelectorAll('.gate-btn[data-gate-id="gate-3"]').length,
    document.querySelectorAll('.gate-btn[data-gate-id="gate-8"]').length,document.querySelector("[data-gsf-context]").value]`),[5,0,0,1,0,""]);
  const select=async id=>evaluate(`(()=>{const e=document.querySelector("[data-gsf-context]");e.value=${JSON.stringify(id)};e.dispatchEvent(new Event("change",{bubbles:true}));return true;})()`);
  await select("one");
  assert.deepEqual(await evaluate(`(()=>{const m=gsfV14SelectedModel();gsfV14Decisions(m);return [m.scopeId,m.values.leads,m.after.leads,m.values.cpa??null]})()`),
    ["one",40,20,null]);
  assert.match(await evaluate('document.querySelector("#stage-ask").textContent'),/20/);
  assert.equal(await evaluate(`g8FindSourceV3({gateId:"gate-8",field:"campaignId"})?.textContent`),"Кампании");
  assert.deepEqual(await evaluate(`[...document.querySelectorAll('#stage-ask .metric-stack')].map(e=>[...e.children].map(c=>c.dataset.gsfMetric))`),
    [["leads","clickToLead","cpl"],["leads","clickToLead","cpl"]]);
  const visualDir=process.env.GURU_GATE_FIVE_VISUAL_DIR;
  const phase=process.env.GURU_GATE_FIVE_VISUAL_PHASE || "after";
  const evidence={widths:{},other:{},semantics:null,reference:{}};
  const referencePath=process.env.GURU_STRATEGY_V14_PROTOTYPE;
  if (referencePath) {
    // Style the same five rendered synthetic stages with the original cascade.
    // The local specimen is deliberately not opened as an executable page.
    const source=readFileSync(referencePath,"utf8");
    const styles=[...source.matchAll(/<style\b[^>]*>([\s\S]*?)<\/style>/gi)].map(m=>m[1]).join("\n");
    assert(styles.includes("v14: presentation only")&&styles.includes(".stage .forecast-layout"));
    const markup=await evaluate(`(() => {
      const area=document.querySelector("[data-gsf-workspace]");
      return [...area.querySelectorAll(".stage")].map(stage=>{
        const clone=stage.cloneNode(true);
        clone.classList.add("panel");
        const status=clone.querySelector(".status");
        const ready=status.classList.contains("status-ready");
        status.classList.remove("status-pill","status-ready","status-in_progress");
        status.classList.add(ready?"good":"warn");
        for (const source of clone.querySelectorAll("button[data-gsf-source]")) {
          // The V14 reference uses anchors; GURU retains its routed buttons.
          const link=document.createElement("a");
          link.href="#";
          link.textContent=source.textContent;
          source.replaceWith(link);
        }
        return clone.outerHTML;
      }).join("");
    })()`);
    const ref=await browser.call("Target.createTarget",{url:"about:blank",browserContextId});
    const tabs=await (await fetch(`http://127.0.0.1:${browserPort}/json`)).json();
    referencePage=new Cdp(tabs.find(row=>row.id===ref.targetId).webSocketDebuggerUrl);
    const tree=await referencePage.call("Page.getFrameTree");
    await referencePage.call("Page.setDocumentContent",{frameId:tree.frameTree.frame.id,html:
      `<!doctype html><html lang="ru"><head><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'"><style>${styles}</style></head>
      <body><div class="layout"><aside aria-hidden="true"></aside><main>${markup}</main></div></body></html>`});
  }
  const stageSignature=String.raw`(() => {
    const card=document.querySelector("#stage-ask");
    const style=selector=>getComputedStyle(selector?card.querySelector(selector):card);
    const button=getComputedStyle(document.querySelector("#stage-act .rec-confirm"));
    return {
      card:[style().borderRadius,style().padding,style().backgroundColor,style().borderTopWidth],
      index:[style(".num").width,style(".num").height,style(".num").borderRadius],
      stageTitle:style(".stagehead h2").fontSize,
      status:[style(".stagehead .status").fontSize,style(".stagehead .status").padding,style(".stagehead .status").lineHeight],
      recommendationAction:[button.fontSize,button.padding,button.borderRadius],
      part:[style(".forecast-part h3").fontSize,style(".forecast-part + .forecast-part").borderTopWidth,
        style(".forecast-part + .forecast-part").paddingTop],
      rail:[style(".forecast-rail").borderLeftWidth,style(".forecast-rail").paddingLeft],
      metric:[style(".metric-row").padding,style(".metric-row").minHeight,style(".metric-value").fontSize],
      layout:style(".forecast-layout").gridTemplateColumns.split(" ").length,
      rows:[...card.querySelectorAll(".metric-row")].map(e=>e.textContent.replace(/\s+/g," ").trim())
    };
  })()`;
  const cropStages=`(() => {
    const a=document.querySelector("#stage-ask").getBoundingClientRect();
    const b=document.querySelector("#stage-act").getBoundingClientRect();
    const left=Math.max(0,Math.floor(a.left)-2), top=Math.max(0,Math.floor(a.top+scrollY)-2);
    return {x:left,y:top,width:Math.min(innerWidth-left,Math.ceil(a.right)+2-left),
      height:Math.min(1550,Math.ceil(b.bottom+scrollY)+2-top),scale:1};
  })()`;
  if (visualDir) {
    assert(["before","after"].includes(phase));
    evidence.semantics=await evaluate(`(() => {
      const area=document.querySelector("[data-gsf-workspace]");
      return [
        area.innerHTML,
        [...area.querySelectorAll(".command-part h2,.section-title,.stage h2,#history-panel h2,#sources h2")].map(e=>e.textContent),
        [...area.querySelectorAll("button,input,select,a")].map(e=>[e.tagName,e.textContent.trim(),e.id,e.value??null,
          e.disabled??null,e.readOnly??null,e.getAttribute("aria-label"),e.getAttribute("aria-pressed"),
          e.getAttribute("href"),Object.fromEntries(Object.entries(e.dataset))]),
        [...area.querySelectorAll(".kpi,.metric-row,.stagehead .status")].map(e=>e.textContent.trim())
      ];
    })()`);
  }
  for(const [width,height,name] of [[1920,1320,"wide"],[1280,920,"medium"],[760,1280,"narrow"],[390,844,"phone"]]){
    if(referencePage)await page.call("Page.bringToFront");
    await page.call("Emulation.setDeviceMetricsOverride",{width,height,deviceScaleFactor:1,mobile:false});
    await evaluate("document.fonts.ready.then(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))");
    const geometry=await evaluate(`(() => {
      const ws=document.querySelector("[data-gsf-workspace]"), area=ws.parentElement;
      const r=e=>e.getBoundingClientRect(), near=(a,b)=>Math.abs(a-b)<1;
      const rails=[...ws.querySelectorAll(".stage")].map(stage=>{
        const [left,right]=[...stage.querySelectorAll(".forecast-rail")];
        return [near(r(left).left,r(right).left),near(r(left).width,r(right).width),
          [...left.querySelectorAll(".metric-row")].every((row,i)=>{
            const other=right.querySelectorAll(".metric-row")[i];
            return [...row.children].every((col,j)=>near(r(col).left,r(other.children[j]).left)&&near(r(col).width,r(other.children[j]).width));
          })];
      });
      const fontSize=e=>parseFloat(getComputedStyle(e).fontSize);
      const section=fontSize(ws.querySelector(".section-title"));
      const headings=[...ws.querySelectorAll(".stagehead")].map(e=>{
        const style=getComputedStyle(e);
        const title=fontSize(e.querySelector("h2"));
        return [title,style.padding,style.backgroundColor,style.boxShadow,style.gridTemplateColumns.split(" ").length];
      });
      const slices=[...ws.querySelectorAll(".forecast-part h3")].map(fontSize);
      const cards=[...ws.querySelectorAll(".stage")].map(e=>getComputedStyle(e));
      const framed=cards.every(x=>x.borderTopWidth==="1px"&&x.borderRadius==="12px"&&x.backgroundColor==="rgb(255, 255, 255)");
      const accord=section>headings[0][0]&&headings[0][0]>Math.max(...slices)
        &&headings.every(row=>JSON.stringify(row)===JSON.stringify(headings[0]));
      const controls=[...ws.querySelectorAll("input,select,[data-gsf-duration],[data-gsf-confirm]")];
      const areaStyle=getComputedStyle(area);
      return {workspace:r(ws).width,parent:area.clientWidth-parseFloat(areaStyle.paddingLeft)-parseFloat(areaStyle.paddingRight),overflow:Math.max(0,ws.scrollWidth-ws.clientWidth),
        ownTitle:ws.querySelectorAll("h1").length,rails,accord,framed,
        inputsFit:controls.every(e=>r(e).right<=r(ws).right+1&&r(e).left>=r(ws).left-1),
        surface:getComputedStyle(ws).backgroundColor};
    })()`);
    evidence.widths[name]=geometry;
    if(phase==="after"){
      assert.equal(geometry.ownTitle,0,"Gate 5 repeats the canonical title");
      assert.equal(geometry.surface,"rgba(0, 0, 0, 0)");
      assert(Math.abs(geometry.workspace-geometry.parent)<1,`Gate 5 does not fill the content area at ${width}px`);
      assert(geometry.overflow<=1&&geometry.inputsFit,`Gate 5 overflow at ${width}px`);
      assert(geometry.rails.every(rail=>rail.every(Boolean)),`Metric rails misaligned at ${width}px`);
      assert(geometry.accord,`Stage headings have inconsistent styling or flattened hierarchy at ${width}px`);
      assert(geometry.framed,`Missing V14 stage cards at ${width}px`);
      const local=await evaluate(stageSignature);
      assert.equal(local.rail[0],local.layout===2?"1px":"0px",`Missing or misplaced column separator at ${width}px`);
    }
    if(referencePage){
      await referencePage.call("Emulation.setDeviceMetricsOverride",{width,height,deviceScaleFactor:1,mobile:false});
      const {result}=await referencePage.call("Runtime.evaluate",{expression:stageSignature,returnByValue:true});
      const reference=result.value;
      assert(reference,`Prototype failed to render at ${width}px`);
      const actual=await evaluate(stageSignature);
      if(phase==="after")assert.deepEqual(actual,reference,`V14 computed CSS or fixture values differ at ${width}px`);
      evidence.reference[name]=reference;
      if(visualDir&&["wide","narrow","phone"].includes(name)){
        const {result:clip}=await referencePage.call("Runtime.evaluate",{expression:cropStages,returnByValue:true});
        const capture=await referencePage.call("Page.captureScreenshot",{format:"png",captureBeyondViewport:true,clip:clip.value});
        writeFileSync(`${visualDir}/prototype-${name}-stages.png`,Buffer.from(capture.data,"base64"));
      }
    }
    if(visualDir&&["wide","narrow","phone"].includes(name)){
      const screenshot=async suffix=>{
        const capture=await page.call("Page.captureScreenshot",{format:"png"});
        writeFileSync(`${visualDir}/${phase}-${name}${suffix}.png`,Buffer.from(capture.data,"base64"));
      };
      await evaluate(`(() => {
        const drawer=document.getElementById("sidebarClose");
        if(drawer?.closest(".sidebar-open"))drawer.click();
        document.activeElement?.blur();
        window.scrollTo({top:0,behavior:"instant"});
        return true;
      })()`);
      if(name==="narrow"||name==="phone")await waitFor('document.querySelector(".sidebar").getBoundingClientRect().right<=1');
      await wait(125);
      await screenshot("");
      const clip=await evaluate(cropStages);
      const capture=await page.call("Page.captureScreenshot",{format:"png",captureBeyondViewport:true,clip});
      writeFileSync(`${visualDir}/${phase}-${name}-stages.png`,Buffer.from(capture.data,"base64"));
    }
  }
  if(referencePage&&phase==="after")console.log("PASS V14 reference CSS and same metrics at all four widths");
  await page.call("Emulation.setDeviceMetricsOverride",{width:1440,height:960,deviceScaleFactor:1,mobile:false});
  if(phase==="after")console.log("PASS native Gate 5: 1920 / 1280 / 760 / 390px, shared width, uniform heading hierarchy and aligned forecast rails");
  await evaluate('document.querySelector("[data-gsf-confirm=adjust-budget]").click();true');
  await waitFor('document.querySelector("[data-gsf-confirm=adjust-budget]")?.getAttribute("aria-pressed")==="true"');
  assert.equal(await evaluate('JSON.stringify(state.gate4Production)===sessionStorage.getItem("oldLaunch")'),true);
  assert.equal(await evaluate('state.gate8Forecast.byProduct.one.history.length'),1);
  assert.equal(await evaluate('state.gate8Forecast.byProduct.one.manual.unchanged'),true);
  assert.deepEqual(await evaluate(`g6CalendarReadStored(activeProjectId).then(({raw})=>{
    const d=JSON.parse(raw).gate8Forecast.byProduct.one;
    return [d.history.length,d.recommendationConfirmationsV14.length,d.manual.unchanged];
  })`),[1,1,true]);
  await select("two");
  assert.equal(await evaluate('gsfV14SelectedModel().values.leads??null'),null);
  await select("one");
  await evaluate(`document.querySelector('[data-gsf-duration="14"]').click();true`);
  await waitFor(`document.querySelector('[data-gsf-duration="14"]')?.getAttribute("aria-pressed")==="true"`);
  assert.equal(await evaluate('document.querySelector("#budget").value'),"");
  assert.equal(await evaluate('state.gate8Forecast.byProduct.one.history.length'),1);
  assert.equal(await evaluate('state.gate8Forecast.byProduct.one.recommendationConfirmationsV14.length'),1);
  assert.equal(await evaluate('JSON.stringify(state.gate4Production)===sessionStorage.getItem("oldLaunch")'),true);
  await evaluate('guruNavigateToGate("gate-8");true');
  await waitFor('activeGateId==="gate-8"&&document.querySelector("[data-gsf-workspace]")');
  assert.equal(await evaluate('document.querySelector(".gate-btn.active").dataset.gateId'),"gate-3");
  if (visualDir) {
    // All non-target public gates and the Passport on the same isolated fixture.
    for (const id of ["gate-0","gate-1","gate-2","gate-4","gate-5","gate-6","project"]) {
      await evaluate(`(()=>{${id==="project"?"renderProject();":`guruNavigateToGate("${id}",{immediate:true});`}return true;})()`);
      await waitFor('!document.querySelector("[data-gsf-workspace]") && document.querySelector("#contentArea > *")');
      await wait(180);
      evidence.other[id]=await evaluate(`(() => {
        const area=document.querySelector("#contentArea");
        const list=[...area.querySelectorAll("h1,h2,h3,h4,summary,button,input,select,.status-pill")]
          .filter(e=>e.getBoundingClientRect().width>0).slice(0,20);
        return [area,...list].map(e=>{
          const x=getComputedStyle(e), r=e.getBoundingClientRect();
          return [e.tagName,e.className,r.width,x.color,x.backgroundColor,x.borderColor,
            x.borderRadius,x.padding,x.fontFamily,x.fontSize,x.fontWeight];
        });
      })()`);
      assert(evidence.other[id].length>=2,`Unrendered comparison surface: ${id}`);
    }
    writeFileSync(`${visualDir}/${phase}.json`,JSON.stringify(evidence,null,2));
    if(phase==="after"){
      const before=JSON.parse(readFileSync(`${visualDir}/before.json`,"utf8"));
      assert.deepEqual(evidence.semantics,before.semantics,"Gate 5 values, controls and route targets changed");
      assert.deepEqual(evidence.other,before.other,"An unrelated screen changed visual styling");
      console.log("PASS baseline comparison: identical Gate 5 markup, values and controls; six other gates and Passport styles");
    }
  }
  if(visualDir){
    await evaluate('guruNavigateToGate("gate-3");true');
    await waitFor('document.querySelector("[data-gsf-context]")');
  }
  await select("two");
  await evaluate(`(()=>{
    const change=guruPassportV7Today();
    const settings={change,duration:"7",custom:7};
    state.gate8Forecast.byProduct.two={compactV3:{forecastPeriodV14:settings},history:[]};
    megaPlatformSetUrl("fixed","home","https://landing.test",state);
    megaPlatformSetUrl("products","two","https://landing.test/two",state);
    const target=guruPassportSourceTarget(state), plan=gsfV14Period({forecastPeriodV14:settings},change).plan;
    const resource={id:g2MetrikaCompanyCounterV374(state)||"201",account:"test"};
    const row={scope:"two",source:"metrika",complete:true,resource,observedThrough:plan.before.end,
      method:{report:"landing-visits",zone:"Europe/Moscow",url:"https://landing.test/two",goal:""},
      metrics:{traffic:63},period:plan.before,receivedAt:new Date().toISOString(),revision:"a".repeat(64)};
    const rows=[row,{...row,scope:"one",metrics:{traffic:999}},{...row,metrics:{traffic:500},complete:false},
      {...row,method:{...row.method,sampled:true},metrics:{traffic:700}}].map(row=>({row,role:"baseline",target,connectionId:"metrika-test"}));
    const direct={...row,scope:"",source:"direct",resource:{id:"1001",account:"account"},metrics:{impressions:780,clicks:78,cost:390},
      method:{report:"CAMPAIGN_PERFORMANCE_REPORT",zone:"Europe/Moscow",currency:"RUB",campaigns:["1001"],passportTarget:target}};
    const signature=GuruPassportPeriods.signature(plan);
    state.project.passportSourcesV1={entries:{metrika:{target,connectionId:"metrika-test",resource,datasets:[]},
      direct:{target,connectionId:"direct-test",resource:direct.resource,datasets:[]}},assessment:{results:{
      "product:two":{[signature]:{metrika:{rows}}},company:{[signature]:{direct:{
        rows:[{row:direct,role:"baseline",target,connectionId:"direct-test"}]}}}}}};
    gsfV14Render();return true;
  })()`);
  assert.deepEqual(await evaluate(`(()=>{const m=gsfV14SelectedModel();return [
    document.querySelector("#summary .kpi b").textContent,m.estimates.traffic?.value,m.values.leads??null,
    gsfV14Snapshot(m),document.querySelector("#command-goal select").value];})()`),
    ["63",63,null,null,"Не определена"]);
  assert.match(await evaluate('document.querySelector("#summary").textContent'),/Яндекс Метрика.*63 за.*среднего дневного темпа/);
  assert.deepEqual(await evaluate(`(()=>{const m=gsfV14Model(state,{});return [
    m.analyses.some(item=>item.parameters.budget?.valid),m.estimates.clicks?.value,m.estimates.cpc?.value,
    gsfV14SelectedModel().estimates.clicks??null];})()`),[true,78,5,null]);
  assert.deepEqual(await evaluate(`(()=>{const old=state.gate5.goals[0];try{
    state.gate5.goals=[{...old,campaignId:"c1"}];
    const m=gsfV14Model(state,{productId:"one"}), target=gsfV14GoalTarget(m,"metric");
    return [target.kind,target.recordId];
  }finally{state.gate5.goals=[old]}})()`),["gate5-goal-v1","goal-product"]);
  await evaluate('document.querySelector("#command-goal [data-gsf-source]").click();true');
  await waitFor('activeGateId==="gate-0" && document.activeElement.matches(\'[data-g5-direct-goal="two"] [name="metric"]\')');
  await evaluate('guruNavigateToGate("gate-3");true');
  await waitFor('document.querySelector("[data-gsf-context]")');
  await select("two");
  await evaluate(`(()=>{state.project.passportSourcesV1.entries.metrika.connectionId="different";gsfV14Render();return true})()`);
  assert.equal(await evaluate('gsfV14SelectedModel().estimates.traffic??null'),null);
  const passportAction='[data-gsf-confirm="load-measurements"]';
  assert.match(await evaluate(`document.querySelector('${passportAction}').closest(".decision-line").textContent`),/Период оценки.*7 дн/);
  await evaluate(`document.querySelector('${passportAction}').closest(".decision-line").querySelector("[data-gsf-source]").click();true`);
  await waitFor('activeView==="project" && document.activeElement.matches(\'[data-period-scope="two"] [data-period-key="change"]\')');
  console.log("PASS Passport V7 → 63 visits without goal/budget, scope and binding isolation, actionable goal and Passport field navigation");
  console.log("PASS V14 browser: old routes, no demo/manual model, product isolation, budget period, adjustment, durable confirmation and history");
  console.log("PASS working browser "+await evaluate("GURU_BUILD_INFO.version"));
}finally{
  referencePage?.close();
  page?.close();
  if(browserContextId)await browser.call("Target.disposeBrowserContext",{browserContextId}).catch(()=>{});
  browser?.close();
}

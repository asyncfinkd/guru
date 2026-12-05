import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import vm from "node:vm";

const src = await readFile(new URL("../app.js", import.meta.url), "utf8");
const ctx = vm.createContext({
  CURRENT_RESULTS_METRICS: [],
  g5EvalDate: value => value,
  g5SnapshotDays: ({ periodStart, periodEnd }) => (Date.parse(periodEnd) - Date.parse(periodStart)) / 86400000 + 1,
  g7ReportDate: stamp => stamp.slice(0, 10),
  g7ReportCampaignProduct: campaign => campaign.productId || "",
  g7ReportSeries: (_all, _product, scoped) => scoped,
  g7ReportProductObservations: all => all,
});
const start = src.indexOf("const GURU_PASSPORT_REPORT_METRICS");
const end = src.indexOf("function guruPassportMetricModel(", start);
const zoneStart = src.indexOf("function g7ReportDayInZone(");
const zoneEnd = src.indexOf("function g7ReportCoincidences(", zoneStart);
vm.runInContext(src.slice(start, end).replace("...CURRENT_RESULTS_METRICS,", "") + src.slice(zoneStart, zoneEnd), ctx);
const past = { value: 10, period: { start: "2025-01-01", end: "2025-01-07" }, axis: "definition/rub/zone", method: "perf", coverage: "account/site", currency: "RUB" };
const current = { ...past, value: 25, period: { start: "2025-02-01", end: "2025-02-07" } };
const delta = (a, b, unit = "") => JSON.parse(JSON.stringify(ctx.guruPassportMeasureDelta(a, b, unit)));
assert.deepEqual(delta(past, current), { change: 15, points: false, relative: 150 });
assert.deepEqual(delta(past, current, "%"), { change: 15, points: true, relative: 150 });
assert.equal(delta({ ...past, value: 0 }, current).relative, null);
assert.equal(delta({ ...past, value: -5 }, current).relative, null);
assert.equal(delta(past, { ...current, coverage: "other-account" }), null);
assert.equal(delta(past, { ...current, currency: "EUR" }), null);
assert.equal(delta(past, { ...current, axis: "other-definition/filters" }), null);
assert.equal(delta(past, { ...current, method: "query" }), null);
assert.equal(delta(past, { ...current, period: past.period }), null);
assert.equal(delta(past, { ...current, period: { ...current.period, end: "2025-02-06" } }), null);
assert.equal(ctx.guruPassportReportMetric("calls", { calls: 0 }), 0);
assert.equal(ctx.guruPassportReportMetric("leads", { conversions: 5 }, "purchase"), null);
assert.equal(ctx.guruPassportReportMetric("conversion", { conversionRate: 0.02 }), 2);
assert.equal(ctx.guruPassportReportMetric("ctr", { clicks: 4, impressions: 0 }), null);
assert.equal(ctx.guruPassportReportMetric("ctr", { clicks: 0, impressions: 10 }), 0);
const observations = ["America/Los_Angeles", "Asia/Tokyo", "Invalid/Zone"].map(timeZone => ({
  timeZone, campaign: {}, periodEnd: "2025-02-01",
  snapshot: { evaluation: { confirmed: true, scope: "company" } },
}));
assert.deepEqual(Array.from(ctx.guruPassportMetricSeries("", {}, observations, "2025-02-02T03:00:00Z"),
  row => row.timeZone), ["Asia/Tokyo"]);
assert.equal(ctx.guruPassportLastObservationUpdate([
  { snapshot: { createdAt: "2025-02-02T11:00:00Z", updatedAt: "неизвестно" } },
  { snapshot: { createdAt: "2025-02-01T11:00:00Z", updatedAt: "2025-02-03T11:00:00+02:00" } },
]), "2025-02-03T09:00:00.000Z");
console.log("PASS passport units, zero, delta, comparable periods, source timezone and last successful update");

if (process.env.GURU_PASSPORT_METRICS_BROWSER !== "1") process.exit(0);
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
  throw new Error(`Timeout: ${expression}`);
};

const click = selector => evaluate(`document.querySelector(${JSON.stringify(selector)}).click(); true`);
const set = (selector, value, type = "input") => evaluate(`(() => {
  const input = document.querySelector(${JSON.stringify(selector)});
  input.value = ${JSON.stringify(value)};
  input.dispatchEvent(new Event("${type}", { bubbles: true }));
  return true;
})()`);
const product = id => `[data-passport-metric-scope="${id}"]`;
const row = (id, metric) => `${product(id)} [data-passport-metric="${metric}"]`;
const meta = { id: "passport-metrics-synthetic", name: "Изолированный проект", lifecycleStatus: "active", createdAt: "2025-01-01T00:00:00Z" };

try {
  const version = await (await fetch(`http://127.0.0.1:${browserPort}/json/version`)).json();
  browser = new Cdp(version.webSocketDebuggerUrl);
  ({ browserContextId } = await browser.call("Target.createBrowserContext"));
  ({ targetId } = await browser.call("Target.createTarget", { url: "about:blank", browserContextId }));
  const targets = await (await fetch(`http://127.0.0.1:${browserPort}/json`)).json();
  page = new Cdp(targets.find(item => item.id === targetId).webSocketDebuggerUrl);
  await page.call("Page.enable");
  await page.call("Page.bringToFront");
  await page.call("Page.addScriptToEvaluateOnNewDocument",{source:`(() => {
    const native=window.fetch.bind(window);
    window.passportFetches=[];
    window.passportStatsVersion=0;
    window.passportDirectUnconfigured=${JSON.stringify(process.env.GURU_DIRECT_OAUTH_BROWSER==="1")};
    window.fetch=(url,options)=>{
      if(!String(url).startsWith("/api/yandex-callback?") || !options?.body)return native(url,options);
      const data=JSON.parse(options.body),source=data.source;
      if(!data.action.startsWith("passport-"))return Promise.resolve(Response.json({ok:false,error:"authorization_required"},{status:400}));
      passportFetches.push(data);
      const multi=${JSON.stringify(process.env.GURU_MULTIPROJECT_BROWSER==="1")};
      const second=data.projectId==="passport-metrics-second";
      const allowed=(data.projectId==="passport-metrics-synthetic" || multi&&second) && ${JSON.stringify(process.env.GURU_PASSPORT_SOURCES_BROWSER==="1")};
      const isAvailable=allowed && ["metrika","direct","webmaster"].includes(source) &&
        !(source==="direct"&&window.passportDirectUnconfigured) &&
        (!second||source==="metrika"&&window.secondAuthorized!==false);
      const legacy=isAvailable&&source==="webmaster"&&window.passportLegacyWm;
      const conn=isAvailable?"mock-"+source+(second?"-b":""):"";
      const bindingResource=source==="webmaster"?{id:"synthetic-host",site:data.target}:source==="metrika"?
        {id:second?"302":"201",name:second?"B counter":"Синтетический счётчик",site:data.target}:{id:"8822",account:"account"};
      const binding=isAvailable&&!legacy&&(!second||window.secondBound)?{id:conn,counter:bindingResource.id,access:"available",resource:bindingResource}:null;
      const base={ok:true,source,projectId:data.projectId,target:data.target,connectionId:binding||legacy?conn:"",
        accountVersion:conn,status:isAvailable?binding||legacy?"connected":"checking":"disconnected",legacy,
        configured:source==="wordstat"?!!window.wordstatConfigured:true,budgetAvailable:!!window.wordstatConfigured,
        binding,scopeMatches:!!binding&&window.passportScopeMismatch!==source,authorizationStatus:isAvailable?"authorized":"required",account:isAvailable?{id:"123",login:"shared-yandex"}:null};
      const attemptKey=data.projectId+":"+source;
      if(data.action==="passport-status"&&data.oauthAttempt){
        if(window.passportReceiptOffline===source)return Promise.reject(Error("Local endpoint unavailable"));
        if(data.oauthAttempt!==window.passportTestAttempts?.[attemptKey])
          return Promise.resolve(Response.json({ok:false,error:"changed_connection"},{status:400}));
        const status=source==="metrika"&&second&&window.secondAuthorized===true?"authorized":"started";
        const oauth=window.passportReceiptDenial===source?{status:"failed",error:"authorization_denied"}:{status};
        return Promise.resolve(Response.json(oauth.status==="authorized"?{...base,oauth}:
          {ok:true,source,projectId:data.projectId,target:data.target,oauth}));
      }
      const clientId=source==="direct"?"0e01043f75a840678a965001504ba56e":"a".repeat(32);
      if(data.action==="passport-status")return Promise.resolve(Response.json({...base,clientId,
        ...(source==="metrika"&&window.passportOAuthError?{oauth:{status:"failed",error:window.passportOAuthError}}:{}),
        ...(second&&source==="metrika"&&window.secondAuthorized===true?{oauth:{status:"authorized"}}:{})}));
      if(data.action==="passport-connect"){
        if(data.clientId!==clientId)return Promise.resolve(Response.json({ok:false,error:"invalid_client_id"},{status:400}));
        window.passportAttemptSequence=(window.passportAttemptSequence||0)+1;
        const attemptId=String(window.passportAttemptSequence).padStart(24,"A");
        (window.passportTestAttempts ||= {})[attemptKey]=attemptId;
        return Promise.resolve(Response.json({...base,attemptId,
          startUrl:location.origin+"/api/yandex-callback?integration=webmaster&phase=start&ticket="+"X".repeat(43),expiresAt:Date.now()+(second?10000:1000)}));
      }
      if(data.action==="passport-discover"&&data.reuseLegacy===true){
        if(!legacy)throw Error("Legacy fixture required");
        window.passportLegacyWm=false;
        return Promise.resolve(Response.json({...base,legacy:false,reused:true,
          binding:{id:conn,access:"available",resource:bindingResource}}));
      }
      if(data.action==="passport-discover"&&data.verifyOnly===true){
        if(window.passportRightsDenied&&source==="metrika")return Promise.resolve(Response.json({ok:false,error:"permission_missing"},{status:403}));
        if(!isAvailable)throw Error("Verify-only must not call unauthorized sources");
        const identity=source==="webmaster"?{id:"123"}:source==="metrika"?{id:"123",login:"verified-yandex"}:
          {id:"direct:12:verified-agency",login:"verified-agency",role:"AGENCY",representativeRole:"LIMITED"};
        const resource=source==="webmaster"?{id:"exact-host",site:data.target}:source==="metrika"?
          {id:data.counter||(second?"302":"201"),site:data.target,account:"counter-owner"}:{id:"8822",account:"account"};
        return Promise.resolve(Response.json({...base,account:identity,accountVersion:conn,bindingId:binding?.id||"",
          verification:{status:"available",resource}}));
      }
      if(data.action==="passport-discover"&&second){
        if(window.passportDiscoveryFailureB)
          return Promise.resolve(Response.json({ok:false,error:"resource_mismatch"},{status:400}));
        return Promise.resolve(Response.json({...base,action:"binding_ambiguous",options:[
          {token:"other-proof",resource:{id:"301",name:"A match"}},
          {token:"chosen-proof",resource:{id:"302",name:"B match"}},
        ]}));
      }
      if(data.action==="passport-bind"&&second){
        if(data.proof!=="chosen-proof")throw Error("wrong proof");
        window.secondBound=true;
        return Promise.resolve(Response.json({...base,connectionId:conn,binding:{id:conn,counter:"302",access:"available",resource:{id:"302",name:"B counter"}}}));
      }
      if(data.action!=="passport-fetch" || !allowed)throw Error("Unexpected provider test call");
      if(window.passportStatsVersion===2)return Promise.resolve(Response.json({ok:false,error:"api_unavailable"},{status:400}));
      const packet={ok:true,source,projectId:data.projectId,target:data.target,connectionId:conn,datasets:[]};
      const version=window.passportStatsVersion,mode=window.passportStatsMode;
      const end=version? "2026-12-01":"2026-10-31", start=version?"2026-11-02":"2026-10-02";
      const resource=source==="metrika"?{id:second?"302":"201",name:second?"B counter":"Синтетический счётчик",account:"synthetic",site:data.target}:
        source==="direct"?{id:"8822",account:"account",currency:"RUB"}:{id:"synthetic-host",account:"123",site:data.target};
      const receivedAt=version?"2026-12-02T03:00:00Z":"2026-11-01T03:00:00Z";
      const row=(scope,metrics,method,details={})=>({source,scope,resource,metrics,method:{zone:"Europe/Moscow",...method},details,
        observedThrough:end, receivedAt,period:{start,end},complete:true,revision:String(version+1).repeat(64)});
      packet.resource=resource;
      if(source==="metrika"){
        packet.datasets=[row("",{traffic:second?302:version===3?450:version?350:100,visitors:60},{report:"visits",goal:""}),
          ...data.products.flatMap(p=>[row(p.productId,{traffic:p.productId==="one"?version?42:32:18,visitors:17},{report:"visits",goal:"",url:p.url}),
            row(p.productId,{pageviews:p.productId==="one"?48:24,pageUsers:18},{report:"page-hits",url:p.url})])];
      }else if(source==="webmaster")packet.datasets=[row("",{organicImpressions:600,organicClicks:46},{report:"all-search-history"},{indexed:45,queries:[{id:"synthetic-query",text:"<img> тестовый поисковый запрос"}]})];
      else packet.datasets=[row("",{impressions:25,clicks:4,ctr:16,cost:8},{report:"AD_PERFORMANCE_REPORT",vat:"excluded",currency:"RUB",campaigns:["888888"]},{
        inventory:[],perf:[["888888","Synthetic","901","902","SEARCH","",20,3,7,0],["888888","Synthetic","901","903","AD_NETWORK","",5,1,1,0]],
        queries:[["888888","Synthetic","901","","","Тестовый запрос",10,2,4,0]]})];
      if(mode==="same-period"&&source==="metrika"){
        for(const row of packet.datasets){row.revision="f".repeat(64);row.metrics.traffic+=1;}
      }else if(mode==="sampled"&&source==="metrika"){
        for(const row of packet.datasets){
          row.metrics.traffic=3;row.complete=false;row.method.sampled=true;row.method.sampleShare=0.1;
        }
      }else if(mode==="queries-only"&&source==="direct"){
        const row=packet.datasets[0];
        row.revision="e".repeat(64);row.metrics={};row.complete=false;row.details.perf=null;
        row.details.queries[0][5]="Новый подтверждённый запрос";
        packet.action="report_pending";packet.retryAfter=60;
      }else if(mode==="missing-spend"&&source==="direct"){
        const row=packet.datasets[0];
        row.revision="d".repeat(64);delete row.metrics.cost;
        for(const cell of row.details.perf)cell[8]=null;
      }else if(mode==="truncated"&&source==="webmaster"){
        packet.datasets[0].metrics.organicImpressions=4;packet.datasets[0].complete=false;
      }else if(mode==="empty"&&source==="webmaster")packet.datasets=[];
      return new Promise(resolve=>{
        const respond=()=>resolve(Response.json(packet));
        if(mode==="held"&&source==="metrika")window.finishHeldPassportStats=respond;
        else setTimeout(respond,version===3&&!second?1200:30);
      });
    };
  })()`});
  await page.call("Page.navigate", { url: appUrl });
  await waitFor('document.readyState === "complete" && typeof g5EvalImport === "function"');
  await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
  const seed = await evaluate(`(() => {
    rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
    const meta = ${JSON.stringify(meta)};
    const second = { ...meta, id: "passport-metrics-second", name: "Другой проект" };
    projects = [meta, second];
    activeProjectId = meta.id;
    state = createFreshWorkspace(meta);
    state.project.catalogItemsV189 = [
      { id: "one", name: "Кружка", continuum: "pure_product", createdAt: meta.createdAt },
      { id: "two", name: "Ремонт", continuum: "pure_service", createdAt: meta.createdAt },
      { id: "three", name: "Упаковка", continuum: "pure_service", createdAt: meta.createdAt },
    ];
    const oldLandingId = "gate0-landing-check-v215";
    const gate = state.gates.find(gate => gate.id === "gate-0");
    window.landingAbsentOnCreate = !gate.cards.some(card => card.id === oldLandingId);
    const priorLanding = { id: oldLandingId, title: "Прежняя проверка", status: "in_progress",
      notes: "Старые замечания", fields: { importedProof: "Ручное наблюдение" } };
    const priorLandingBytes = JSON.stringify(priorLanding);
    gate.cards.push(priorLanding);
    prepareSystemCards(state);
    prepareSystemCards(state);
    const archive = () => state.project._gate0SectionsMigrationLog.find(entry => entry.id === "retired-product-landing-check");
    window.priorLandingPreserved = archive()?.cards.length === 1 &&
      JSON.stringify(archive().cards[0]) === priorLandingBytes;
    megaPlatformSetUrl("fixed", "home", "https://landing.test", state);
    megaPlatformSetUrl("products", "one", "https://landing.test/one", state);
    const binding = guruV185Binding(gate0PositionBindingKey(guruV194Product("one"), state), state);
    binding.landing = { status: "works", comment: "Историческая проверка", url: "https://old-landing.test/one" };
    state.project.controlFixationDate = "2025-01-09";
    state.project.controlFixationObject = "Состояние проекта";
    const card = guruPassportResultsCard();
    card.currentResultsMeta = { period: "Ручной период", positionId: "one", positionIdExplicit: true };
    const manual = ensureCurrentResults(card).find(row => row.key === "calls");
    Object.assign(manual, { value: 0, source: "CRM", comment: "Ноль подтверждён" });
    card.currentResults.push({ key: "custom", label: "Уникальное старое поле", value: "16", source: "Архив", archivedId: "keep" });
    const add = (period, values, productId = "", id = "777777") => {
      const data = [["Date","Campaign ID","Campaign","Product ID","Account ID","Tool","Currency","Time zone","Conversion definition","Period start","Period end","Impressions","Clicks","Conversions","Spend"],
        [period[0],id,"Synthetic",productId,"account","yandex_search","RUB","Europe/Moscow","Goal lead",period[0],period[1],...values]];
      const payload = g5EvalParse("synthetic.csv", { CSV: data });
      Object.assign(payload.evaluationV1, { confirmed: true, conversionKind: "lead" });
      return g5EvalImport(payload);
    };
    window.addPassportReport = add;
    add(["2025-01-01", "2025-01-07"], [100, 10, 4, 500]);
    const historic = g7ReportSeries(g7ReportObs(), "")[0];
    const checkpoint = {
      id: "original-report", at: "2025-01-09T12:00:00Z",
      ...g7ReportSources(null, historic, g7ReportForecasts(""), g7ReportGoal(null)),
    };
    g7ReportStore(true).checkpoints = { company: [checkpoint] };
    window.savedPassportCheckpoint = JSON.stringify(checkpoint);
    window.baselineDuplicated = Boolean(guruPassportMetricModel().rows.find(row => row.key === "impressions").current);
    add(["2025-01-04", "2025-01-10"], [999, 300, 6, 800], "", "999999");
    window.overlappingPeriodShown = Boolean(guruPassportMetricModel().rows.find(row => row.key === "impressions").current);
    add(["2025-01-08", "2025-01-14"], [200, 30, 0, 800]);
    add(["2025-01-08", "2025-01-14"], [5000, 800, 700, 200], "two", "888888");
    const companyFact = g7ReportObs().find(row => !row.productId && row.periodEnd === "2025-01-14");
    companyFact.snapshot.createdAt = "2025-01-15T12:00:00Z";
    state.gate5.links.push({
      id: "crm-fact", campaignId: companyFact.campaign.id, periodStart: companyFact.periodStart,
      periodEnd: companyFact.periodEnd, evaluation: { ...companyFact.snapshot.evaluation, salesDefinition: "paid_sales" },
      createdAt: "2025-01-20T12:00:00Z", sourceFile: "CRM-synthetic.csv", actualRevenue: 2500, orders: 2, margin: 60,
    });
    const before = JSON.stringify(state.gate5.periodSnapshots);
    els.launcher.hidden = true; els.appShell.hidden = false;
    activeGateId = "gate-0";
    renderProject();
    nowGuideRender();
    return { before, after: JSON.stringify(state.gate5.periodSnapshots), card: card.id };
  })()`);
  assert.equal(seed.before, seed.after);
  assert.equal(seed.card, "card-10");
  if(process.env.GURU_DIRECT_OAUTH_BROWSER==="1"){
    await waitFor('Boolean(document.querySelector("[data-passport-source=direct]")) && guruPassportSourceView(state).checked');
    const primary=source=>`[data-passport-source="${source}"] [data-passport-source-action="next"]`;
    assert.equal(await evaluate(`document.querySelector('${primary("direct")}').textContent.trim()`),"Подключить");
    const others=await evaluate(`["metrika","webmaster"].map(source=>guruPassportSourceView(state).info[source].binding.id)`);
    const captured=await evaluate("passportFetches.length");
    await click(primary("direct"));
    await waitFor('Boolean(document.querySelector("[data-passport-oauth-launch=direct]"))');
    assert.deepEqual(await evaluate(`passportFetches.slice(${captured}).map(row=>[row.action,row.source,row.clientId])`),
      [["passport-connect","direct","0e01043f75a840678a965001504ba56e"]]);
    assert.deepEqual(await evaluate(`["metrika","webmaster"].map(source=>guruPassportSourceView(state).info[source].binding.id)`),others);
    console.log("PASS Passport Direct «Подключить» uses only the approved Direct client and preserves other sources");
    if (new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
  }else if(process.env.GURU_PASSPORT_SOURCES_BROWSER==="1") {
    assert.equal(await evaluate(`(() => {
      g2MetrikaCompanyCardV374("counter").fields ||= {};
      g2MetrikaCompanyCardV374("counter").fields.metrikaCompanyV374={counterId:"201",counterCheck:"found"};
      megaPlatformSetUrl("products","two","https://landing.test/two",state);
      saveProjects();
      return guruPersistStateFast({durable:true,quiet:true,cloud:false});
    })()`),true);
    await waitFor('guruPassportSourceView(state).checked');
    assert.equal(await evaluate('passportFetches.filter(row=>row.action==="passport-fetch").length'),0);
    assert.deepEqual(await evaluate(`[...document.querySelectorAll("[data-passport-source]")].map(node=>node.dataset.passportSource)`),
      ["webmaster","metrika","wordstat","direct"]);
    if(process.env.GURU_MULTIPROJECT_BROWSER==="1"){
      const service=name=>`[data-passport-source="${name}"]`;
      const toggle=(name,kind)=>service(name)+` [data-passport-source-toggle="${kind}"]`;
      const primary=name=>service(name)+" .guru-passport-source-primary";
      const panel="[data-passport-sources]";
      assert.equal(await evaluate(`document.querySelectorAll('${panel}').length`),1);
      assert.equal(await evaluate("document.querySelectorAll('[data-passport-delegation]').length"),0);
      assert.equal(await evaluate(`document.querySelector('${panel}').previousElementSibling.matches("[data-passport-catalog]") &&
        document.querySelector('${panel}').nextElementSibling.matches("[data-passport-metrics]")`),true);
      assert.equal(await evaluate(`document.querySelectorAll('${panel} [aria-expanded="false"]').length`),8);
      assert.equal(await evaluate(`[...document.querySelectorAll('${panel} article')].every(row=>row.querySelectorAll(".guru-passport-source-primary").length===1)`),true);
      assert.equal(await evaluate(`(() => {
        const icons=[...document.querySelectorAll(".guru-passport-source-icon")];
        const positions=[...document.querySelectorAll('${panel} article')].map(row=>row.getBoundingClientRect().top);
        return new Set(icons.map(node=>getComputedStyle(node).backgroundImage)).size===4 &&
          icons.every(node=>getComputedStyle(node).backgroundImage.includes("data:image/png;base64,")) &&
          positions.every((y,i)=>!i||y>positions[i-1]);
      })()`),true);
      assert.equal(await evaluate(`document.querySelector('${primary("webmaster")}').textContent.trim()`),"Обновить");
      assert.equal(await evaluate(`document.querySelector('${primary("wordstat")}').textContent.trim()`),"Подключить");
      await evaluate(`window.passportScopeMismatch="metrika";guruPassportCheckSources(state,true)`);
      assert.equal(await evaluate(`document.querySelector('${primary("metrika")}').textContent.trim()`),"Подключить","changed goal/product/campaign scope must not be green");
      await evaluate(`window.passportScopeMismatch="";guruPassportCheckSources(state,true)`);
      assert.equal(await evaluate("passportFetches.filter(row=>row.verifyOnly).length"),0);
      const guideBefore=await evaluate("JSON.stringify(state.project.passportSourcesV1 || {})");
      for(const source of ["webmaster","metrika","direct"]){
        await click(toggle(source,"guide"));
        await waitFor(`document.querySelector('[data-passport-delegation-status="${source}"]')?.textContent.includes("Права подтверждены через API")`);
      }
      assert.equal(await evaluate("passportFetches.filter(row=>row.verifyOnly).length"),3);
      assert.equal(await evaluate("passportFetches.some(row=>['passport-fetch','passport-bind'].includes(row.action))"),false);
      assert.equal(await evaluate("JSON.stringify(state.project.passportSourcesV1 || {})"),guideBefore);
      assert.match(await evaluate(`document.querySelector('${service("webmaster")}').innerText`),/https:\/\/landing\.test\/.*verified-yandex/s);
      assert.match(await evaluate(`document.querySelector('[data-passport-delegation-status="metrika"]').textContent`),/201.*verified-yandex/s);
      assert.match(await evaluate(`document.querySelector('[data-passport-delegation-status="direct"]').textContent`),/account.*verified-agency.*агентств/s);
      await evaluate(`Object.defineProperty(navigator,"clipboard",{configurable:true,value:{writeText:async text=>{window.copiedLogin=text;}}});true`);
      await click('[data-passport-delegation-status="webmaster"] [data-passport-delegation-copy]');
      await waitFor('window.copiedLogin==="verified-yandex"');
      await evaluate("window.passportRightsDenied=true");
      await click(toggle("metrika","details"));
      assert.equal(await evaluate(`document.querySelector('${toggle("metrika","guide")}').getAttribute("aria-expanded")`),"false");
      await click(service("metrika")+" [data-passport-delegation-check]");
      await waitFor('guruPassportSourceView(state).delegation?.metrika?.error==="permission_missing"');
      assert.equal(await evaluate(`document.querySelector('${service("metrika")} .guru-passport-source-status').textContent.trim()`),"Не подключён");
      assert.equal(await evaluate("passportFetches.some(row=>['passport-fetch','passport-bind'].includes(row.action))"),false);
      await evaluate(`window.passportRightsDenied=false;window.passportOAuthError="invalid_scope";guruPassportCheckSources(state,true)`);
      const scopeHint=await evaluate(`document.querySelector('${service("metrika")} .guru-passport-source-feedback').textContent`);
      assert.match(scopeHint,/metrika:read/);
      assert.doesNotMatch(scopeHint,/login:info|metrika:write/);
      await click(service("metrika")+" [data-passport-source-action=connect]");
      await waitFor(`document.querySelector('${service("metrika")} [data-passport-oauth-launch]')`);
      await waitFor(`document.querySelector('${service("metrika")} .guru-passport-source-feedback').textContent.includes("истекла")`);
      await evaluate(`window.passportOAuthError="";guruPassportCheckSources(state,true)`);
      await click(service("metrika")+" [data-passport-delegation-check]");
      await waitFor(`document.querySelector('${primary("metrika")}').textContent.trim()==="Обновить"`);
      await click(primary("wordstat"));
      assert.equal(await evaluate(`document.querySelector('${toggle("wordstat","guide")}').getAttribute("aria-expanded")`),"true");
      assert.equal(await evaluate("passportFetches.some(row=>row.action==='passport-fetch'&&row.source==='wordstat')"),false);
      await evaluate(`window.wordstatConfigured=true;window.prevWordstatOptions=guruPassportWordstatOptions;
        guruPassportWordstatOptions=()=>["Синтетическая фраза"];window.prevConfirm=window.confirm;
        window.confirm=()=>{window.wordstatPrompt=true;return false;};guruPassportCheckSources(state,true)`);
      try {
        await click(primary("wordstat"));
        await evaluate(`(() => {const e=document.querySelector('[data-passport-wordstat-phrase]');
          e.value="Синтетическая фраза";e.dispatchEvent(new Event("change",{bubbles:true}));return true;})()`);
        await click(primary("wordstat"));
        assert.equal(await evaluate("window.wordstatPrompt===true && !passportFetches.some(row=>row.action==='passport-fetch'&&row.source==='wordstat')"),true);
      }finally{
        await evaluate(`window.wordstatConfigured=false;guruPassportWordstatOptions=window.prevWordstatOptions;
          window.confirm=window.prevConfirm;guruPassportCheckSources(state,true)`);
      }
      await evaluate(`window.passportLegacyWm=true;guruPassportCheckSources(state,true)`);
      assert.equal(await evaluate(`document.querySelector('${primary("webmaster")}').textContent.trim()`),"Подключить");
      await click(primary("webmaster"));
      await waitFor(`passportFetches.some(row=>row.reuseLegacy)&&document.querySelector('${primary("webmaster")}').textContent.trim()==="Обновить"`);
      assert.equal(await evaluate("passportFetches.some(row=>row.action==='passport-fetch')"),false);
      assert.equal(await evaluate(`(async()=>{
        const view=guruPassportSourceView(state), projectId=activeProjectId, ws=state;
        const before=ws.project.passportSourcesV1, basis=g6CalendarWorkspaceBasis.get(ws);
        let idbRead=g6CalendarReadStored;
        g6CalendarWorkspaceBasis.set(ws,"synthetic stale basis");
        await guruPassportInspectStorage(ws,view);
        if(view.storageProbe!=="save_conflict"||g6CalendarWriteConflicts.has(ws))throw Error("Read-only conflict probe failed");
        if(typeof basis==="string")g6CalendarWorkspaceBasis.set(ws,basis);else g6CalendarWorkspaceBasis.delete(ws);
        try{
          g6CalendarReadStored=async()=>{throw Object.assign(Error("test-only"),{code:"workspace_idb_unavailable"});};
          await guruPassportInspectStorage(ws,view);
          if(view.storageProbe!=="save_idb_unavailable")throw Error("IndexedDB diagnostic failed");
        }finally{g6CalendarReadStored=idbRead;}
        const realPersist=guruPersistStateFast;
        const pendingEdit=ws.project.name;
        try{
          guruPersistStateFast=()=>false;
          view.saveDiagnostic="";
          await guruPassportSyncSources(ws,true,"webmaster");
          if(view.saveDiagnostic!=="save_failed"||ws.project.name!==pendingEdit||ws.project.passportSourcesV1!==before)
            throw Error("Rejected write must preserve data and pending edits");
        }finally{guruPersistStateFast=realPersist;}
        passportFetches.length=0;
        return true;
      })()`),true);
      console.log("PASS browser Passport OAuth details/fresh link and distinct storage diagnostics without overwriting edits");
      console.log("PASS browser unified sources: four local marks, one action, collapsed disclosures, rights only, legacy reuse, OAuth diagnostics, no paid requests");
    }
    await click(product("one")+" > summary");
    await waitFor(`document.querySelector('${row("one","traffic")}')`);
    const main=source=>`[data-passport-source="${source}"] [data-passport-source-action="next"]`;
    const refresh=async source=>{
      await click(main(source));
      await waitFor('!guruPassportSourceJobs.has(state)');
    };
    for(const source of ["metrika","webmaster","direct"])await refresh(source);
    await waitFor('state.project.passportSourcesV1?.entries?.metrika && !guruPassportSourceJobs.has(state)');
    const read=(id,metric,phase="last")=>evaluate(`document.querySelector('${row(id,metric)} dd:${phase}-of-type strong')?.textContent || ""`);
    // Product first: no reuse of the site's organic total or another product's traffic.
    assert.equal(await read("one","traffic"),"32");
    assert.equal(await read("one","pageviews"),"48");
    assert.equal(await read("one","pageUsers"),"18");
    assert.equal(await read("one","organicImpressions"),"");
    assert.equal(await evaluate(`Boolean(document.querySelector('${row("one","organicImpressions")}').closest("details.guru-passport-metric-unavailable:not([open])"))`),true);
    assert.deepEqual(await evaluate(`(() => {
      const current=guruPassportSourceRead(state), input=guruPassportSourceInputs(state);
      const old=current.entries.webmaster;
      const workspace={...state,project:{...state.project,controlFixationDate:"2026-11-01",passportConfirmedWorkStart:"2026-11-01"}};
      const historical={...old.datasets[0],period:{start:"2026-10-02",end:"2026-10-31"},receivedAt:"2026-11-05T00:00:00Z"};
      return ["historical","comparisons"].map(key=>{
        const patch=guruPassportSourceSnapshot(workspace,input,{webmaster:{resource:old.resource,datasets:[],[key]:[historical]}},{webmaster:{}});
        const model=guruPassportMetricModel("",{...workspace,project:{...workspace.project,passportSourcesV1:patch.next}});
        const org=model.rows.find(row=>row.key==="organicImpressions");
        return [patch.next.entries.webmaster.lastSuccess===old.lastSuccess,Boolean(patch.next.baselines.company),org.past?.value];
      });
    })()`),[[true,true,600],[true,true,600]]);
    assert.deepEqual(await evaluate(`(() => {
      const current = megaPlatformProductUrl(guruV194Product("one",state),state);
      const before = JSON.stringify(guruPassportSourceRead(state).baselines["product:one"]);
      megaPlatformSetUrl("products","one","https://landing.test/variant?id=goat&utm_source=test",state);
      const input=guruPassportSourceInputs(state);
      const changed=guruPassportApiFacts(state,"one");
      megaPlatformSetUrl("products","one",current,state);
      return [input.products.find(row=>row.productId==="one").url,changed.current.length===0,
        changed.older.some(row=>row.method.url===current),before===JSON.stringify(guruPassportSourceRead(state).baselines["product:one"])];
    })()`),["https://landing.test/variant?id=goat",true,true,true]);
    await click(product("two")+" > summary");
    await waitFor(`document.querySelector('${row("two","traffic")} dd:last-child strong')`);
    assert.equal(await read("two","traffic"),"18");
    assert.equal(await read("two","impressions"),"25");
    assert.equal(await read("one","impressions"),"");
    assert.equal(await read("","traffic"),"100");
    assert.equal(await read("","organicImpressions"),"600");
    assert.deepEqual(await evaluate(`(() => {
      const holder=document.createElement("div");
      holder.innerHTML=g2wmMonitoringHtml();
      const item=holder.querySelector("[data-g2wm-passport-stat]");
      return [
        item?.querySelector("p:nth-of-type(2)")?.textContent,
        item?.querySelector("li")?.textContent,
        item?.querySelectorAll("img").length,
      ];
    })()`),["Показы 600 · клики 46 · страниц в поиске 45","<img> тестовый поисковый запрос",0]);

    await evaluate(`guruPassportSourceOpen(state,"metrika","details");true`);
    assert.match(await evaluate(`document.querySelector('[data-passport-source="metrika"]').textContent`),/Синтетический счётчик/);
    const getSnapshot=()=>evaluate("JSON.stringify(state.project.passportSourcesV1.baselines['product:one'])");
    const baseline=await getSnapshot();
    assert.equal(JSON.parse(baseline).facts.metrika.metrics.traffic,32);
    assert.deepEqual(await evaluate(`["queries","search"].map(kind=>g5SearchDocs(state,kind,"two").filter(row=>row.doc.passportApiV1).length)`),[1,1]);
    assert.equal(await evaluate(`g5DirectAvailable(state).filter(row=>row.doc.passportApiV1&&row.doc.directReportV1.kind==="rsya").length`),1);
    assert.equal(await evaluate(`(() => {
      const match=g5SearchDocs(state,"search","two").find(row=>row.doc.passportApiV1);
      const full=match.doc, manual=structuredClone(full);
      delete manual.passportApiV1;
      const duplicate=g5PassportOverlapped(full,[full,manual]);
      manual.evaluation.coverage="Одна группа из кампании";
      const otherCoverage=g5PassportOverlapped(full,[full,manual]);
      return duplicate&&!otherCoverage;
    })()`),true);
    assert.deepEqual(await evaluate(`(() => {
      const campaign=state.gate5.campaignRegistry.find(row=>row.cabinetId==="888888");
      const prior=[campaign.product_id,campaign.productId];
      const before=guruPassportApiFacts(state,"two").current.some(row=>row.source==="direct");
      campaign.productId=campaign.product_id="one";
      const oldHidden=!guruPassportApiFacts(state,"two").current.some(row=>row.source==="direct");
      const newNotAssigned=!guruPassportApiFacts(state,"one").current.some(row=>row.source==="direct");
      [campaign.product_id,campaign.productId]=prior;
      return [before,oldHidden,newNotAssigned];
    })()`),[true,true,true]);

    await evaluate('window.passportStatsMode="same-period"');
    await refresh("metrika");
    const samePeriod={current:await read("one","traffic"),original:await read("one","traffic","first"),
      untouched:await getSnapshot()===baseline};
    await evaluate('window.passportStatsMode="sampled"');
    await refresh("metrika");
    const sampled={product:await read("one","traffic"),company:await read("","traffic"),
      message:await evaluate('guruPassportSourceRead(state).attempts.metrika.error')};
    await evaluate('window.passportStatsMode="queries-only"');
    await refresh("direct");
    const partial={product:await read("two","impressions"),
      company:await evaluate('guruPassportApiFacts(state,"").current.find(row=>row.source==="direct").metrics.impressions??null'),
      reports:await evaluate(`["queries","search"].map(kind=>g5SearchDocs(state,kind,"two").filter(row=>row.doc.passportApiV1&&!row.doc.supersededBy).length)`),
      imported:await evaluate('JSON.stringify(state.gate5.yandexDirect.imports).includes("Новый подтверждённый запрос")')};
    const activePerf=()=>evaluate('g5SearchDocs(state,"search","two").filter(row=>row.doc.passportApiV1&&!row.doc.supersededBy).map(row=>row.doc.id)');
    const beforeSpend=await activePerf();
    await evaluate('window.passportStatsMode="missing-spend"');
    await refresh("direct");
    const missingSpend={cost:await evaluate('guruPassportApiFacts(state,"").current.find(row=>row.source==="direct").metrics.cost??null'),
      oldImport:JSON.stringify(await activePerf())===JSON.stringify(beforeSpend)};
    const webmasterEntry=await evaluate("JSON.stringify(state.project.passportSourcesV1.entries.webmaster)");
    await evaluate('window.passportStatsMode="empty"');
    await refresh("webmaster");
    const empty=await evaluate(`({same:JSON.stringify(state.project.passportSourcesV1.entries.webmaster)===${JSON.stringify(webmasterEntry)},
      message:document.querySelector('[data-passport-source="webmaster"] .guru-passport-source-feedback').textContent})`);
    await evaluate('window.passportStatsMode="truncated"');
    await refresh("webmaster");
    const truncated={value:await read("","organicImpressions"),
      message:await evaluate('guruPassportSourceRead(state).attempts.webmaster.error')};
    const beforeStale=await evaluate("JSON.stringify(state.project.passportSourcesV1)");
    await evaluate('window.passportStatsMode="held"');
    await click(main("metrika"));
    await waitFor('typeof window.finishHeldPassportStats==="function"');
    await evaluate(`megaPlatformSetUrl("products","one","https://landing.test/changed-while-fetching",state);
      window.finishHeldPassportStats();delete window.finishHeldPassportStats;true`);
    await waitFor("!guruPassportSourceJobs.has(state)");
    const stale=await evaluate(`({untouched:JSON.stringify(state.project.passportSourcesV1)===${JSON.stringify(beforeStale)},
      message:document.querySelector('[data-passport-source="metrika"] .guru-passport-source-feedback')?.textContent})`);
    await evaluate(`megaPlatformSetUrl("products","one","https://landing.test/one",state);
      window.passportStatsMode="";guruPassportCheckSources(state,true)`);
    assert.deepEqual({samePeriod,sampled,partial,missingSpend,empty,truncated,stale},{
      samePeriod:{current:"33",original:"32",untouched:true},
      sampled:{product:"33",company:"101",message:"partial_statistics"},
      partial:{product:"25",company:25,reports:[1,1],imported:true},
      missingSpend:{cost:8,oldImport:true},
      empty:{same:true,message:"Источник доступен, но данных за этот период пока нет."},
      truncated:{value:"600",message:"partial_statistics"},
      stale:{untouched:true,message:"Данные проекта изменились. Сверьте и подтвердите привязку заново."},
    });
    await evaluate(`(async()=>{
      const {raw}=await g6CalendarReadStored(activeProjectId),realWrite=guruWorkspaceIdbWriteV1;
      await realWrite(activeProjectId,raw);
      guruWorkspaceIdbMode.add(activeProjectId);
      localStorage.setItem(WORKSPACE_IDB_MARKER_PREFIX+activeProjectId,"synthetic");
      guruWorkspaceIdbWriteV1=(...args)=>new Promise(resolve=>{
        window.finishPassportScopeWrite=()=>{
          guruWorkspaceIdbWriteV1=realWrite;
          delete window.finishPassportScopeWrite;
          resolve(realWrite(...args));
        };
      });
      return true;
    })()`);
    await click(main("metrika"));
    await waitFor('typeof window.finishPassportScopeWrite==="function"');
    await evaluate(`megaPlatformSetUrl("products","one","https://landing.test/changed-before-put",state);
      guruInvalidateWorkspaceEdit(activeProjectId);window.finishPassportScopeWrite();true`);
    await waitFor('!guruPassportSourceJobs.has(state)');
    assert.deepEqual(await evaluate(`(async()=>{
      const persisted=JSON.parse((await g6CalendarReadStored(activeProjectId)).raw);
      return [JSON.stringify(persisted.project.passportSourcesV1)===${JSON.stringify(beforeStale)},
        megaPlatformProductUrl(guruV194Products(persisted).find(row=>row.id==="one"),persisted),
        g6CalendarWriteConflicts.has(state),guruPassportSourceView(state).errors.metrika];
    })()`),[true,"https://landing.test/changed-before-put",false,"binding_mismatch"]);
    await evaluate(`megaPlatformSetUrl("products","one","https://landing.test/one",state);
      guruPassportCheckSources(state,true)`);
    console.log("PASS Passport original and full data survive duplicate, empty, sampled, truncated and partial replies; stale HTTP and CAS don't write");
    // Test the historical series directly; do not make a Wordstat request.
    assert.deepEqual(await evaluate(`(()=>{
      const input=guruPassportSourceInputs(state), resource={id:"synthetic-folder",account:"synthetic-service"};
      const complete={source:"wordstat",scope:"",period:{start:"2026-10-06",end:"2026-10-07"},resource,metrics:{},
        method:{report:"historical-demand",phrase:"Синтетическая фраза",region:""},complete:true,revision:"c".repeat(64),
        receivedAt:"2026-12-01T22:00:00Z",observedThrough:"2026-10-07",details:{days:[["2026-10-06",10],["2026-10-07",20]]}};
      const weak={...complete,complete:false,revision:"b".repeat(64),details:{days:[["2026-10-07",20]]}};
      const other={...weak,method:{...weak.method,phrase:"Другой запрос"}};
      const store=guruPassportSourceRead(state), old={target:input.target,resource,datasets:[complete],lastSuccess:complete.receivedAt};
      const shadow={...state,project:{...state.project,passportSourcesV1:{...store,entries:{...store.entries,wordstat:old}}}};
      const snapshot=(row)=>guruPassportSourceSnapshot(shadow,input,{wordstat:{resource,datasets:[row]}},{wordstat:{}});
      const denied=snapshot(weak), allowed=snapshot(other);
      return [denied.next.entries.wordstat===old,denied.next.attempts.wordstat.error,
        allowed.next.entries.wordstat.datasets.length,allowed.next.entries.wordstat.datasets[0].revision===complete.revision,
        passportFetches.some(row=>row.action==="passport-fetch"&&row.source==="wordstat")];
    })()`),[true,"partial_statistics",2,true,false]);
    console.log("PASS Wordstat historical retention by phrase, region and period, no request");
    const metrikaFetchCount=await evaluate('passportFetches.filter(row=>row.action==="passport-fetch"&&row.source==="metrika").length');
    assert.equal(await evaluate("JSON.stringify(state.gate7Journal.reportingV1.checkpoints.company[0]) === savedPassportCheckpoint"),true);
    const clockStart=Date.now();
    await evaluate(`(() => {
      const confirmed=guruPassportControlFixation("one",state,true);
      confirmed.controlFixationDate="2026-11-01";
      confirmed.passportConfirmedWorkStart=confirmed.controlFixationDate;
      window.passportStatsVersion=1;
    })()`);
    await click(main("metrika"));
    await waitFor('state.project.passportSourcesV1.entries.metrika.lastSuccess.startsWith("2026-12-02") && !guruPassportSourceJobs.has(state)');
    assert.equal(await read("one","traffic"),"42");
    assert.equal(await getSnapshot(),baseline);
    assert.match(await evaluate(`document.querySelector('${row("one","traffic")} [data-passport-metric-delta]').textContent`),/\+10/);
    await evaluate("window.passportStatsVersion=2");
    await click(main("metrika"));
    await waitFor('!guruPassportSourceJobs.has(state)');
    assert.equal(await read("one","traffic"),"42");
    assert.equal(await getSnapshot(),baseline);
    assert.equal(await evaluate("passportFetches.filter(row=>row.action==='passport-fetch'&&row.source==='wordstat').length"),0);
    assert.equal(await evaluate("passportFetches.filter(row=>row.action==='passport-fetch'&&row.source==='metrika').length"),metrikaFetchCount+2);
    const elapsed=Date.now()-clockStart;
    const complete=await evaluate("guruPersistStateFast({durable:true,quiet:true,cloud:false})");
    assert.equal(complete,true);
    await page.call("Page.reload");
    await waitFor('document.readyState==="complete" && typeof guruPassportSourceView==="function" && !window.savedPassportCheckpoint');
    await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
    await evaluate("rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); true");
    await evaluate("Promise.resolve(openProject('passport-metrics-synthetic'))");
    await waitFor('activeView==="project" && document.querySelector("[data-passport-metrics]")');
    if(!await evaluate(`document.querySelector('${product("one")}').open`))await click(product("one")+" > summary");
    await waitFor(`document.querySelector('${row("one","traffic")} dd:last-child strong')`);
    assert.equal(await read("one","traffic"),"42");
    assert.equal(await getSnapshot(),baseline);
    assert.equal(await evaluate("passportFetches.filter(row=>row.action==='passport-fetch').length"),0,"no report refresh after a fresh load");
    await page.call("Emulation.setDeviceMetricsOverride",{width:420,height:900,deviceScaleFactor:1,mobile:false});
    assert.equal(await evaluate(`[...document.querySelectorAll(".guru-passport-source-main")].every(row=>{
      const title=row.querySelector(".guru-passport-source-identity").getBoundingClientRect();
      const button=row.querySelector(".guru-passport-source-primary").getBoundingClientRect();
      return title.right<=button.left+1&&button.right<=row.getBoundingClientRect().right+1;
    })`),true);
    assert.equal(await evaluate(`(() => {
      const blocks=[...document.querySelectorAll('${product("one")} .guru-passport-metric-column')];
      const rect=blocks.map(node=>node.getBoundingClientRect());
      return rect.length===2 && Math.abs(rect[0].width-rect[1].width)<1 && rect[0].top===rect[1].top;
    })()`),true);
    if(process.env.GURU_MULTIPROJECT_BROWSER==="1"){
      assert.equal(await evaluate(`(async()=>{
        const other=projects.find(item=>item.id==="passport-metrics-second");
        const ws=createFreshWorkspace(other);
        megaPlatformSetUrl("fixed","home","https://second.test",ws);
        return guruPersistStateFast({workspace:ws,projectId:other.id,durable:true,quiet:true,cloud:false});
      })()`),true);
      await evaluate("window.passportStatsVersion=3");
      await click(main("metrika"));
      await waitFor('passportFetches.some(row=>row.action==="passport-fetch")');
      await evaluate("openProject('passport-metrics-second')");
      await waitFor('activeProjectId==="passport-metrics-second" && guruPassportSourceView(state).checked');
      assert.equal(await evaluate("Boolean(state.project.passportSourcesV1?.entries?.metrika)"),false);
      const projectBBefore=await evaluate('passportFetches.filter(row=>row.action==="passport-fetch"&&row.projectId===activeProjectId).length');
      assert.equal(projectBBefore,0);
      await evaluate(`guruPassportSourceOpen(state,"metrika","details");true`);
      assert.match(await evaluate(`document.querySelector('[data-passport-source="metrika"]').textContent`),/shared-yandex/);
      assert.equal(await evaluate(`document.querySelector('${main("metrika")}').textContent.trim()`),"Подключить");
      await evaluate(`window.secondAuthorized=false;guruPassportCheckSources(state,true)`);
      await click(main("metrika"));
      await waitFor('document.querySelector("[data-passport-oauth-launch=metrika]")');
      const launchOAuth=source=>evaluate(`(() => {const link=document.querySelector('[data-passport-oauth-launch=${source}]');
        link.addEventListener("click",event=>event.preventDefault(),{once:true});link.click();return true;})()`);
      await launchOAuth("metrika");
      await waitFor('passportFetches.some(row=>row.oauthAttempt&&row.source==="metrika")',7000);
      assert.equal(await evaluate(`document.querySelector('${main("metrika")}').textContent.trim()`),"Ожидаем входа…");
      assert.equal(await evaluate(`document.querySelector('${main("direct")}').textContent.trim()`),"Подключить");
      await click(main("direct"));
      await waitFor('document.querySelector("[data-passport-oauth-launch=direct]")');
      assert.equal(await evaluate('passportFetches.findLast(row=>row.action==="passport-connect"&&row.source==="direct").clientId'),
        "0e01043f75a840678a965001504ba56e");
      await launchOAuth("direct");
      await evaluate(`guruPassportSourceView(state).busy=true;window.secondAuthorized=true;
        window.passportDiscoveryFailureB=true;window.passportReceiptDenial="direct";true`);
      try{
        await wait(4200);
        assert.equal(await evaluate('Boolean(guruPassportSourceView(state).awaiting.metrika)&&!passportFetches.some(row=>row.projectId===activeProjectId&&row.action==="passport-discover")'),true);
      }finally{await evaluate("guruPassportSourceView(state).busy=false;true");}
      await waitFor('guruPassportSourceView(state).errors.metrika==="resource_mismatch"');
      assert.equal(await evaluate('guruPassportSourceView(state).info.metrika.authorizationStatus'),"authorized");
      await waitFor('document.querySelector(\'[data-passport-source="direct"] .guru-passport-source-feedback\')?.textContent.includes("Разрешение не предоставлено")');
      assert.equal(await evaluate('!guruPassportSourceView(state).awaiting.metrika&&!guruPassportSourceView(state).awaiting.direct&&!guruPassportSourceView(state).oauthTimer'),true);
      await click(main("direct"));
      await waitFor('document.querySelector("[data-passport-oauth-launch=direct]")');
      await launchOAuth("direct");
      await evaluate(`window.passportReceiptOffline="direct";guruPassportSourceView(state).awaiting.direct.until=Date.now()-1;true`);
      await waitFor('document.querySelector(\'[data-passport-source="direct"] .guru-passport-source-feedback\')?.textContent.includes("доступность локального сервера")');
      assert.equal(await evaluate(`!document.querySelector('${main("direct")}').disabled&&!guruPassportSourceView(state).oauthTimer`),true);
      await evaluate("window.passportDiscoveryFailureB=false");
      await click(main("metrika"));
      await waitFor('document.querySelector("[data-passport-bind-choice]")?.options.length===3');
      console.log("PASS browser OAuth polling without focus, busy, parallel denial, bounded retry, discovery recovery without reauth or reports");
      assert.equal(await evaluate('passportFetches.filter(row=>row.action==="passport-fetch"&&row.projectId===activeProjectId).length'),0);
      assert.equal(await evaluate('passportFetches.filter(row=>row.action==="passport-connect"&&row.source==="metrika"&&row.projectId===activeProjectId).length'),1);
      await evaluate(`(() => {const select=document.querySelector("[data-passport-bind-choice]");select.value="1";select.dispatchEvent(new Event("change",{bubbles:true}));return true;})()`);
      await click(main("metrika"));
      await waitFor(`document.querySelector('${main("metrika")}').textContent.trim()==="Обновить"`);
      assert.equal(await evaluate('passportFetches.filter(row=>row.action==="passport-fetch"&&row.projectId===activeProjectId).length'),0);
      await refresh("metrika");
      await waitFor('state.project.passportSourcesV1?.entries?.metrika?.resource.id==="302"');
      assert.equal(await read("","traffic"),"302");
      let persisted=false;
      for(let attempts=0;attempts<30&&!persisted;attempts++){
        persisted=await evaluate(`g6CalendarReadStored("passport-metrics-synthetic").then(value=>JSON.parse(value.raw).project.passportSourcesV1.entries.metrika.datasets.some(d=>d.metrics.traffic===450))`);
        if(!persisted)await wait(100);
      }
      assert.equal(persisted,true);
      await evaluate("Promise.resolve(openProject('passport-metrics-synthetic'))");
      await waitFor('activeProjectId==="passport-metrics-synthetic" && Boolean(state.project.passportSourcesV1?.entries?.metrika)');
      assert.equal(await read("","traffic"),"450");
      assert.equal(await getSnapshot(),baseline);
      console.log("PASS browser two projects: shared identity, manual ambiguity resolution, no cross-project saves, completion persisted to original project, baseline immutable");
    }
    console.log("PASS Passport sources browser: Product → Company, Gate 4 three imports, offline error retained, reload, no paid calls, equal columns at 420px; sync + failed retry wall "+elapsed+" ms");
    if (new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
  } else {
  assert.deepEqual(await evaluate(`[landingAbsentOnCreate, priorLandingPreserved,
    megaPlatformProductUrl(guruV194Product("one")), diag5ALandingStatusV348(guruV194Product("one"))]`),
  [true, true, "https://landing.test/one", "works"]);
  assert.deepEqual(await evaluate(`(() => {
    const def = g2wDef("landing");
    const config = G2_SERVICE_BLOCK_CONFIGS.get("product-landing");
    const record = g2wRecord(def, "one", true, state);
    record.values.route = "website";
    const pending = [g2ServiceBlockStatus(config, "one"), diag5ALandingStatusV348(guruV194Product("one"))];
    record.auto = { result: "failed", fingerprint: g2wInputs(def, "one", state) };
    const failed = diag5ALandingStatusV348(guruV194Product("one"));
    delete record.auto;
    return [...pending, failed];
  })()`), ["in_progress", "works", "broken"]);
  assert.equal(await evaluate("baselineDuplicated || overlappingPeriodShown"), false);
  assert.match(await evaluate(`document.querySelector('${row("", "revenue")} dd:last-child').textContent`), /CRM-synthetic\.csv.*2025-01-20/s);
  assert.doesNotMatch(await evaluate(`document.querySelector('${row("", "revenue")} dd:last-child').textContent`), /Яндекс/);
  assert.match(await evaluate(`document.querySelector('${row("", "profit")} dd:last-child').textContent`), /Яндекс.*CRM-synthetic\.csv/s);
  assert.equal(await evaluate(`(() => {
    const second = projects.find(project => project.id === "passport-metrics-second");
    return guruPersistStateFast({ workspace: createFreshWorkspace(second), projectId: second.id,
      durable: true, quiet: true, cloud: false });
  })()`), true);
  await waitFor('document.querySelector("[data-passport-metrics]")');
  assert.equal(await evaluate('getComputedStyle(document.querySelector("#nowGuide .now-guide-scope")).display'), "none");
  assert.deepEqual(await evaluate('[...document.querySelectorAll("details[data-passport-metric-scope]")].map(node => node.querySelector("summary").textContent)'), ["Кружка", "Ремонт", "Упаковка"]);
  assert.match(await evaluate(`document.querySelector('${row("", "impressions")}').textContent`), /\+100.*\+100\s*%/s);
  assert.match(await evaluate(`document.querySelector('${row("", "ctr")}').textContent`), /\+5 п\. п\./);
  assert.match(await evaluate(`document.querySelector('${row("", "leads")} dd:last-child strong').textContent`), /^0$/);
  for (const id of ["one", "two", "three"]) await click(product(id) + " > summary");
  await waitFor(`document.querySelector('${row("two", "impressions")}')`);
  assert.equal(await evaluate(`document.querySelector('${row("two", "impressions")} dd:last-child strong').textContent.replace(/\\s/g, "")`), "5000");
  assert.equal(await evaluate(`document.querySelector('${row("one", "calls")} dd:last-child strong').textContent`), "0");
  assert.match(await evaluate(`document.querySelector('${product("one")} [data-gate0-diagnostic-stage="product:one:results"] .diag-group-ok').textContent`),
    /Уникальное старое поле/);
  assert.match(await evaluate(`document.querySelector('${row("one", "impressions")} dd:last-child').textContent`), /Нет данных/);
  assert.equal(await evaluate(`document.querySelectorAll('${product("three")} [data-passport-metric] dd strong').length`), 0);
  assert.equal(await evaluate(`document.querySelectorAll('[data-cr-meta-field="positionId"]').length`), 1);

  const manual = `${product("three")} [data-passport-result-editor]`;
  await click(product("three") + " .guru-passport-metric-details > summary");
  await click(manual + " > summary");
  const diagnosis = `${product("three")} [data-gate0-diagnostic-stage="product:three:results"]`;
  await set(manual + ' [data-cr-meta-field="period"]', "Измерение CRM");
  assert.match(await evaluate(`document.querySelector('${diagnosis} .diag-group-ok').textContent`), /Период фиксации результатов/);
  const trafficEditor = manual + ' [data-current-result-index="0"][data-current-result-field="value"]';
  await evaluate(`document.querySelector('${trafficEditor}').focus(); true`);
  await set(trafficEditor, "17");
  assert.match(await evaluate(`document.querySelector('${row("three", "traffic")}').textContent`), /17/);
  assert.match(await evaluate(`document.querySelector('${diagnosis} .diag-group-ok').textContent`), /Трафик/);
  assert.equal(await evaluate(`document.activeElement?.matches('${trafficEditor}')`), true);
  await set(product("three") + ' [data-control-fixation-key="controlFixationDate"]', "2025-04-04");
  assert.equal(await evaluate("guruPassportControlFixation('three').controlFixationDate"), "2025-04-04");
  assert.equal(await evaluate("guruPassportControlFixation('one')"), undefined);
  const ownSelector = `${product("one")} [data-cr-meta-field="positionId"]`;
  await set(ownSelector, "three", "change");
  assert.equal(await evaluate("guruPassportResultsCard().currentResultsMeta.positionId"), "one");
  assert.equal(await evaluate("guruPassportManualForProduct(guruPassportResultsCard(), 'three').currentResults[0].value"), "17");
  const originalCount = await evaluate("state.gate5.periodSnapshots.length");
  assert.equal(await evaluate(`addPassportReport(["2025-01-08","2025-01-14"],[200,30,0,800]).skipped`), true);
  assert.equal(await evaluate("state.gate5.periodSnapshots.length"), originalCount);
  await evaluate(`(() => { try { addPassportReport(["2025-01-15","2025-01-21"],[7,2,1,-1]); } catch {} return true; })()`);
  assert.match(await evaluate(`document.querySelector('${row("", "impressions")} dd:last-child strong').textContent`), /^200$/);
  await evaluate(`addPassportReport(["2025-01-15","2025-01-21"],[250,40,5,825]); guruPassportRefreshMetricFacts(); true`);
  assert.match(await evaluate(`document.querySelector('${row("", "impressions")} dd:last-child strong').textContent`), /^250$/);
  assert.equal(await evaluate("JSON.stringify(state.gate7Journal.reportingV1.checkpoints.company[0]) === savedPassportCheckpoint"), true);
  assert.equal(await evaluate("state.project.controlFixationDate"), "2025-01-09");

  await evaluate(`(() => {
    const group = guruPassportMetricSeries("", state, g7ReportObs()).find(row => row.end === "2025-01-07");
    const content = g7ReportSources(null, group, g7ReportForecasts(""), g7ReportGoal(null));
    const series = g7ReportStore(true).checkpoints.company;
    const productObservation = g7ReportObs().find(row => row.productId === "two");
    series.unshift({ ...series[0], id: "legacy-mixed", facts: [...series[0].facts, productObservation.snapshot.id] });
    series.push({ id: "prior-clean", at: "2025-01-09T14:00:00Z", ...content });
    window.passportLegacyHistory = JSON.stringify(series);
    guruPassportRefreshMetrics();
    return true;
  })()`);
  assert.match(await evaluate(`document.querySelector('${product("")} [data-passport-metric-target="baseline"]').textContent`), /область исходных фактов не подтверждена/);
  await click('[data-passport-capture-baseline=""]');
  await waitFor("g7ReportStore().checkpoints.company.at(-1)?.passportBaselineV1 === true && !g7ReportPending.has(state)");
  assert.equal(await evaluate("JSON.stringify(g7ReportStore().checkpoints.company.slice(0, -1)) === passportLegacyHistory"), true);
  assert.equal(await evaluate("guruPassportMetricModel().historicalScopeVerified"), true);
  assert.match(await evaluate(`g5EvalCard(g7ReportObs().find(row => row.productId === "two"), "product")`),
    /data-passport-metric-product="two"/);
  await evaluate("guruNavigateToGate('gate-8'); true");
  await waitFor('activeView === "gate" && document.querySelector("[data-g8-company-section=data] [data-passport-metric-link]")');
  await click('[data-g8-company-section=data] [data-passport-metric-link]');
  await waitFor('activeView === "project" && document.querySelector("[data-passport-metrics]")');
  await click(product("") + ' [data-passport-report-baseline]');
  await waitFor('activeView === "gate" && document.querySelector(".g7-report-scope [data-g7-report-checkpoint]")');
  await click('.g7-report-scope[data-gate-scope=company] [data-passport-metric-link]');
  await waitFor('activeView === "project" && document.querySelector("[data-passport-metrics]")');

  await evaluate("guruNavigateToGate('gate-0'); true");
  await waitFor('activeView === "gate" && document.querySelector(".gate0-vertical")');
  assert.notEqual(await evaluate('getComputedStyle(document.querySelector("#nowGuide .now-guide-scope")).display'), "none");
  const gateCheck = await evaluate(`(() => {
    const gate = state.gates.find(item => item.id === "gate-0");
    const moved = new Set(["card-11", "gate0-product-diagnostic", "card-12", "card-10"]);
    guruV194Ui(state).selectedProductId = "two";
    guruInvalidateGateViewCache(); renderGate();
    return {
      movedInDom: [...document.querySelectorAll(".gate0-vertical [data-card-row]")].filter(node => moved.has(node.dataset.cardRow)).length,
      stubsOrEditors: document.querySelectorAll("[data-passport-metric-link],[data-current-result-field],[data-control-fixation-key],[data-gate0-diagnostic-stage]").length,
      savedRecords: gate.cards.filter(card => moved.has(card.id)).length,
      remainingCards: ["card-7", "gate0-company-usp"].every(id => document.querySelector('[data-card-row="'+id+'"]')),
      landingRetired: !gate.cards.some(card => card.id === "gate0-landing-check-v215") &&
        !document.querySelector('[data-card-row="gate0-landing-check-v215"]'),
      progress: guruGateReadiness(gate),
      pathLength: nowGuideGate0Cards(gate).length,
      movedInPath: nowGuideGate0Cards(gate).some(card => moved.has(card.id)),
      movedInProjectCount: guruProgressCardsV468(allCards()).some(card => moved.has(card.id)),
      metricStatus: guruPassportCurrentStatus(guruPassportResultsCard(), state, "two"),
    };
  })()`);
  assert.equal(gateCheck.movedInDom, 0);
  assert.equal(gateCheck.stubsOrEditors, 0);
  assert.equal(gateCheck.savedRecords, 4);
  assert.equal(gateCheck.remainingCards, true);
  assert.equal(gateCheck.landingRetired, true);
  assert.equal(await evaluate(`g3ProductJourneyFindSource({ kind: "gate0-landing", productId: "one", field: "status" })?.value`),
    "https://landing.test/one");
  await evaluate(`(() => {
    const target = { gateId: "gate-2", kind: "gate2-card", cardId: "card-90", productId: "one" };
    g3ProductJourneyPrepareSource(target);
    guruNavigateToGate(target.gateId);
    g3ProductJourneyFocusSource(target);
    return true;
  })()`);
  await waitFor(`activeView === "gate" && activeGateId === "gate-2" && document.querySelector('[data-g2sb-id="product-landing"][data-g2sb-product-id="one"]')?.open`);
  assert.equal(gateCheck.progress.total, gateCheck.pathLength);
  assert.equal(gateCheck.movedInPath, false);
  assert.equal(gateCheck.movedInProjectCount, false);
  assert.equal(gateCheck.metricStatus, "ready");

  await evaluate("guruV194Ui(state).selectedProductId = 'two'; nowGuideOpen({ gateId: 'gate-0', id: 'card-11', kind: 'card' }); true");
  await waitFor(`document.querySelector('${product("")} [data-passport-metric-target="diagnostic"]')?.open`);
  await evaluate(`(() => {
    const link = document.createElement("button");
    link.dataset.g4JumpTarget = JSON.stringify({ gateId: "gate-0", cardId: "gate0-product-diagnostic", productId: "two" });
    document.body.append(link); link.click(); link.remove();
    return true;
  })()`);
  await waitFor(`document.querySelector('${product("two")} [data-passport-metric-target="diagnostic"]')?.open`);
  assert.equal(await evaluate(`document.querySelector('${product("two")}').open`), true);
  assert.equal(await evaluate("diag5AScopeModelV348(state, 'two').productGroups[0].stages.at(-1).items.find(row => row.text.startsWith('Показы')).status"), "works");
  await evaluate("g8NavigateToSourceV3({ gateId: 'gate-0', cardId: 'card-10', productId: 'two' }); true");
  await waitFor(`document.activeElement?.closest('${product("two")} [data-passport-metric-target="current"]')`);
  await evaluate("guruNavigateToGate('gate-0'); true");
  await waitFor('activeView === "gate" && document.querySelector(".gate0-vertical")');
  await evaluate("location.hash = 'card-12'; true");
  await waitFor(`document.activeElement?.closest('${product("two")} [data-passport-metric-target="fixation"]') && location.hash === ""`);
  await evaluate("gate0JumpToMissingField('card-12'); true");
  await waitFor(`document.querySelector('${product("")} [data-passport-metric-target="fixation"]')?.open`);
  await set(product("") + ' [data-control-fixation-key="controlFixationDate"]', "2025-02-09");
  assert.equal(await evaluate("state.project.controlFixationDate"), "2025-02-09");

  await page.call("Emulation.setDeviceMetricsOverride", { width: 420, height: 900, deviceScaleFactor: 1, mobile: false });
  assert.equal(await evaluate(`(() => {
    const el = document.querySelector('${row("", "impressions")}');
    const data = [...el.querySelectorAll("dd")].map(node => node.getBoundingClientRect());
    return data[0].top === data[1].top && data[1].left > data[0].left && el.scrollWidth <= el.clientWidth + 1;
  })()`), true);
  assert.equal(await evaluate("guruPersistStateFast({ durable: true, quiet: true, cloud: false })"), true);
  await evaluate("saveProjects(); showLauncher(); true");
  const oldTime = await evaluate("performance.timeOrigin");
  const bookmark = new URL(appUrl);
  bookmark.search = new URLSearchParams({ project: meta.id, gate: "gate-0", product: "two" });
  bookmark.hash = "gate0-product-diagnostic";
  await page.call("Page.navigate", { url: bookmark.href });
  await waitFor(`performance.timeOrigin !== ${oldTime} && document.readyState === "complete"`);
  await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
  await evaluate("rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); true");
  await waitFor(`activeView === "project" && document.querySelector('${product("two")} [data-passport-metric-target="diagnostic"]')?.open`);
  assert.equal(await evaluate("guruPassportManualForProduct(guruPassportResultsCard(), 'three').currentResults[0].value"), "17");
  assert.equal(await evaluate("guruPassportResultsCard().currentResults.find(row => row.key === 'custom').archivedId"), "keep");
  assert.equal(await evaluate("state.project.controlFixationDate"), "2025-02-09");
  assert.equal(await evaluate("guruPassportControlFixation('three').controlFixationDate"), "2025-04-04");
  assert.deepEqual(await evaluate(`[state.project._gate0SectionsMigrationLog.find(entry => entry.id === "retired-product-landing-check").cards[0].notes,
    gate0LandingRecordReadV348(guruV194Product("one")).comment, megaPlatformProductUrl(guruV194Product("one"))]`),
  ["Старые замечания", "Историческая проверка", "https://landing.test/one"]);
  assert.equal(await evaluate("openProject('passport-metrics-second')"), true);
  await waitFor('document.querySelector("[data-passport-metrics]")');
  assert.equal(await evaluate('document.querySelectorAll("[data-passport-metric] dd strong").length'), 0);
  console.log("PASS passport installed comparison, confirmed imports, no double count, immutable history, separate projects and products, legacy controls, deep links, mobile and reload");
  if (new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
  }
} finally {
  if (page) page.close();
  if (browser && targetId) await browser.call("Target.closeTarget", { targetId }).catch(() => {});
  if (browser && browserContextId) await browser.call("Target.disposeBrowserContext", { browserContextId }).catch(() => {});
  if (browser) browser.close();
}

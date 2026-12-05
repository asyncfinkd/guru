import assert from "node:assert/strict";

const browserRun = process.env.GURU_CALENDAR_BROWSER === "1";
const periodAIOnly = process.env.GURU_CALENDAR_PERIOD_AI_ONLY === "1";
const staleOnly = process.env.GURU_CALENDAR_STALE_ONLY === "1";
const planningOnly = process.env.GURU_CALENDAR_PLANNING_ONLY === "1";
const browserPort = process.env.GURU_CHROME_DEBUG_PORT || "39771";
const appUrl = process.env.GURU_APP_URL || `http://localhost:${process.env.GURU_DEV_PORT || "36771"}/`;
const fixtureId = "gate7-calendar-synthetic";
const productCount = process.env.GURU_CALENDAR_COMPACT_FIXTURE === "1" ? 12 : 65;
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
let browserContextId;
let targetId;
let second;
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
    await wait(40);
  }
  throw new Error(`Timeout: ${expression}. ${await evaluate('JSON.stringify({feedback:document.querySelector("[data-g6-calendar-feedback]")?.textContent,calls:window.aiCalls?.length,errors:window.smokeErrors})')}`);
};

async function press(key) {
  const code = key === " " ? "Space" : key;
  const windowsVirtualKeyCode = key === " " ? 32 : 13;
  await page.call("Input.dispatchKeyEvent", { type: key === "Enter" ? "keyDown" : "rawKeyDown", key, code, windowsVirtualKeyCode,
    nativeVirtualKeyCode: key === "Enter" ? 36 : 49, ...(key === "Enter" ? { text: "\r" } : {}) });
  await page.call("Input.dispatchKeyEvent", { type: "keyUp", key, code, windowsVirtualKeyCode, nativeVirtualKeyCode: key === "Enter" ? 36 : 49 });
}

async function click(selector) {
  const point = await evaluate(`(async () => {
    const node = document.querySelector(${JSON.stringify(selector)});
    if (!node) throw new Error("Missing control " + ${JSON.stringify(selector)});
    for (let frame = 0; frame < 20; frame++) {
      const target = document.querySelector(${JSON.stringify(selector)});
      target.scrollIntoView({ block: "center", behavior: "instant" });
      await new Promise(resolve => requestAnimationFrame(resolve));
      const box = target.getBoundingClientRect();
      const x = box.x + box.width / 2;
      const y = box.y + box.height / 2;
      if (box.width && box.height && target.contains(document.elementFromPoint(x, y))) return { x, y };
    }
    throw new Error("Control is not clickable: " + ${JSON.stringify(selector)});
  })()`);
  for (const type of ["mousePressed", "mouseReleased"])
    await page.call("Input.dispatchMouseEvent", { type, ...point, button: "left", clickCount: 1 });
}

const root = "[data-g6-unified]";
const bySection = (name) => `[data-ui-keeper-key="gate7-calendar:${name}"]`;
const event = (id) => `[data-g6-calendar-event=${JSON.stringify(id)}]`;
const form = bySection("new") + " form";
const fixture = JSON.stringify(fixtureId);
async function view(name, value) {
  await evaluate(`(() => {
    const field = document.querySelector('[data-g6-calendar-view][name="${name}"]');
    if (!field) throw new Error("Потерян фильтр ${name}. " + JSON.stringify({
      view:g6CalendarView(), workspace:state?.project?.name, scope:document.querySelector('[data-g6-calendar-view][name=scope]')?.value,
      errors:smokeErrors, activeGateId, activeProjectId }));
    document.activeElement?.blur();
    field.focus({ preventScroll:true });
    field.value = ${JSON.stringify(value)};
    field.dispatchEvent(new Event("change", { bubbles:true }));
  })()`);
  await waitFor(`document.querySelector("[data-g6-unified]")?.g6Calendar?.view?.[${JSON.stringify(name)}] === ${JSON.stringify(value)}`);
}
async function action(id, name) {
  const selector = event(id) + ` [data-g6-calendar-action="${name}"]`;
  await evaluate(`document.querySelector(${JSON.stringify(selector)}).click()`);
}
async function open(selector) {
  await evaluate(`for (const el of document.querySelectorAll(${JSON.stringify(selector)})) if (el.matches("details") && !el.open) el.querySelector(":scope > summary").click()`);
}
const text = (selector) => evaluate(`document.querySelector(${JSON.stringify(selector)})?.textContent || ""`);

async function planningScenario() {
  const day = bySection("day");
  const newSummary = bySection("new") + " > summary";
  const choose = (date) => click(`[data-g6-quarter-day="${date}"]`);
  const newInput = async (values) => {
    await click(newSummary);
    await waitFor(`document.querySelector(${JSON.stringify(bySection("new"))}).open`);
    await evaluate(`(() => {
      const f=document.querySelector(${JSON.stringify(form)});
      for (const [key,value] of Object.entries(${JSON.stringify(values)})) f.elements[key].value=value;
    })()`);
    return evaluate(`document.querySelector(${JSON.stringify(form)}).elements.date.value`);
  };
  const entry = (id) => day + " " + event(id);
  const record = (id) => `[data-g6-linked-event="${id}"]`;
  const report = (owner) => `[data-g7-calendar-scope="${owner}"]`;
  const recordId = (title) => evaluate(`g6CalendarEntries().find(r=>r.title===${JSON.stringify(title)}).id`);

  assert.equal(await evaluate("innerWidth"),420);
  await choose("2026-11-04");
  assert.match(await text(day),/День народного единства/);
  await choose("2026-12-12");
  const rangeId=await evaluate('g6CalendarLegacyEntries(state,document.querySelector("[data-g6-unified]").g6Calendar.view).find(row=>row.archiveKey==="custom_range").id');
  assert.match(await text(entry(rangeId)),/Период выставки/);
  assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(event(rangeId))}).length`),1);
  await choose("2026-11-18");
  assert.match(await text(day),/Событий на этот день нет/);
  const companyTitle="Встреча команды · тест";
  assert.equal(await newInput({title:companyTitle,repeat:"yearly"}),"2026-11-18");
  await click(form + ' [type="submit"]');
  await waitFor('g6CalendarEntries().length===1&&!g6CalendarPending.has(state)');
  const companyId=await recordId(companyTitle);
  assert.match(await text(entry(companyId)),/Инструмент Gate 3 не связан/);
  assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(event(companyId))}).length`),1);
  assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(form)}).length`),1);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(form)}).elements.title.value`),"");

  await view("date","2028-11-18");
  await click(entry(companyId) + ' [data-g6-calendar-source="report"]');
  const recurring=report("") + " " + record(companyId) + '[data-g6-linked-date="2028-11-18"]';
  await waitFor(`document.querySelector(${JSON.stringify(recurring)})?.closest("details").open`);
  await click(recurring + " button");
  await waitFor('document.querySelector("[data-g6-quarter-selected]")?.textContent.includes("2028-11-18")');
  await view("date","2026-11-20");
  await view("scope","product");
  await view("productId","p1");
  await choose("2026-11-20");
  const publication="Публикация для продукта · тест";
  const campaignsBefore=await evaluate('JSON.stringify(state.gate4Production.campaigns)');
  assert.equal(await newInput({title:publication,type:"content",tool:"telegram_content",details:"План публикации",format:"Пост"}),"2026-11-20");
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(form)}).elements.productIds.value`),"p1");
  await click(form + ' [type="submit"]');
  await waitFor('g6CalendarEntries().length===2&&!g6CalendarPending.has(state)');
  const publicationId=await recordId(publication);
  assert.equal(await evaluate('JSON.stringify(state.gate4Production.campaigns)'),campaignsBefore);
  assert.equal(await evaluate('g6CalendarEntries().at(-1).status'),"planned");
  await click(entry(publicationId) + ' details:has([data-g6-calendar-edit]) > summary');
  const edit=entry(publicationId) + ' [data-g6-calendar-edit] form';
  await waitFor(`document.querySelector(${JSON.stringify(edit)})`);
  await evaluate(`(() => {
    const f=document.querySelector(${JSON.stringify(edit)});
    f.elements.date.value="2026-11-21"; f.elements.details.value="Описание уточнено";
  })()`);
  await click(edit + ' [type="submit"]');
  await waitFor('g6CalendarEntries().at(-1).date==="2026-11-21"&&!g6CalendarPending.has(state)');
  assert.equal(await evaluate('g6CalendarEntries().length'),2);
  await choose("2026-11-21");
  assert.match(await text(entry(publicationId)), /Описание уточнено/);
  await click(entry(publicationId) + ' [data-g6-calendar-source="implementation"]');
  const tool='[data-g4-calendar-tool="telegram_content"][data-product-id="p1"]';
  await waitFor(`document.querySelector(${JSON.stringify(tool)})?.open`);
  assert.match(await text(tool),/Публикация для продукта.*Пост.*Запланировано.*Описание уточнено/s);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(tool)}).closest("[data-g4five-nav-row-v545]").dataset.g4fiveNavRowV545`),"organic_telegram");
  assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(record(publicationId))}).length`),1);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(record(companyId))})`),null);
  await click(tool + " " + record(publicationId) + " button");
  await waitFor(`document.querySelector(${JSON.stringify(entry(publicationId))})?.open`);
  assert.equal(await evaluate('document.querySelector("[data-g6-unified]").g6Calendar.view.productId'),"p1");

  await click(entry(publicationId) + ' [data-g6-calendar-source="report"]');
  const plan=report("p1")+' [data-g7-calendar-plan] '+record(publicationId);
  await waitFor(`document.querySelector(${JSON.stringify(plan)})&&document.querySelector(${JSON.stringify(plan)}).closest("details").open`);
  assert.match(await text(plan),/Запланировано/);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(report("p1")+' [data-g7-calendar-fact] '+record(publicationId))})`),null);
  assert.match(await text(report("")+" "+record(companyId)),/Запланировано/);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(report("")+" "+record(publicationId))})`),null);
  await click(plan+" button");
  await waitFor(`document.querySelector(${JSON.stringify(entry(publicationId))})?.open`);
  await click(entry(publicationId) + ' [data-g6-calendar-action="working"]');
  await waitFor('g6CalendarEntries().at(-1).status==="working"&&!g6CalendarPending.has(state)');
  await evaluate("window.savedWriting=guruPersistStateFast; guruPersistStateFast=()=>false; true");
  await click(entry(publicationId) + ' [data-g6-calendar-action="done"]');
  await waitFor('g6CalendarUnconfirmed.has(state)&&!g6CalendarPending.has(state)');
  await click(entry(publicationId) + ' [data-g6-calendar-source="implementation"]');
  await waitFor(`document.querySelector(${JSON.stringify(tool)})?.open`);
  assert.match(await text(tool+" "+record(publicationId)),/В работе/);
  assert.doesNotMatch(await text(tool+" "+record(publicationId)),/Выполнено/);
  await click(tool+" "+record(publicationId)+" button");
  await waitFor('document.querySelector("[data-g6-calendar-retry]")?.hidden===false');
  await evaluate("guruPersistStateFast=window.savedWriting; true");
  await click('[data-g6-calendar-retry]');
  await waitFor('g6CalendarEntries().at(-1).status==="done"&&!g6CalendarPending.has(state)');
  assert.equal(await evaluate('g6CalendarEntries().at(-1).history.length'),4);
  await click(entry(publicationId) + ' [data-g6-calendar-source="report"]');
  const fact=report("p1")+' [data-g7-calendar-fact] '+record(publicationId);
  await waitFor(`document.querySelector(${JSON.stringify(fact)})&&document.querySelector(${JSON.stringify(fact)}).closest("details").open`);
  assert.match(await text(fact),/Выполнено.*подтверждено/s);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(plan)})`),null);
  assert.equal(await evaluate('state.gate7Journal.tasks.filter(t=>t.calendarEventId).length'),0);
  await click(fact+" button");
  await waitFor(`document.querySelector(${JSON.stringify(entry(publicationId))})?.open`);

  await click('[data-g6-calendar-shift="1"]');
  assert.match(await text("[data-g6-quarter-title]"),/1-й квартал 2027/);
  await click('[data-g6-calendar-shift="-1"]');
  assert.match(await text("[data-g6-quarter-title]"),/4-й квартал 2026/);
  assert.deepEqual(await evaluate("smokeErrors"),[]);
  const previous=await evaluate("smokeDocument");
  await page.call("Page.reload",{ignoreCache:true});
  await waitFor(`window.smokeDocument!==${previous}&&Number.isFinite(window.smokeDocument)&&document.readyState==="complete"&&!document.body.inert`);
  await evaluate(`(async()=>{
    const clock=g6CalendarClock;
    g6CalendarClock=(workspace=state,time=new Date("2026-11-19T00:05:00Z"))=>clock(workspace,time);
    await openProject(${fixture}); guruNavigateToGate("gate-6");
  })()`);
  await waitFor('document.querySelector("[data-g6-unified]")&&g6CalendarEntries().length===2');
  assert.deepEqual(await evaluate('g6CalendarEntries().map(row=>[row.id,row.status])'),[[companyId,"planned"],[publicationId,"done"]]);
  await choose("2026-11-21");
  assert.match(await text(entry(publicationId)),/Описание уточнено/);
  assert.deepEqual(await evaluate("smokeErrors"),[]);
  console.log("PASS 420 px: day create and edit, plan, exact Gate 3 and Gate 8 round trips, confirmation, isolated owners and reload");
}

async function periodAIScenario() {
  const current = '[aria-label="Актуальный период"]';
  const filters = bySection("filters");
  const day = bySection("day");
  const recommendations = bySection("opportunities");
  const ai = '[data-g6-calendar-ai]';
  const permission = '[data-g6-calendar-ai-permission]';
  const confirm = '[data-g6-calendar-ai-consent="confirm"]';
  const addPublication = '[data-g6-calendar-source="new"][data-g6-calendar-target="content"]';
  const choose = (date) => click(`[data-g6-quarter-day="${date}"]`);
  assert.equal(await evaluate("innerWidth"),420);
  assert.equal(await evaluate(`document.querySelector(".g6-quarter-layout").nextElementSibling.matches(${JSON.stringify(current)})`),true);
  assert.equal(await evaluate('document.querySelectorAll(".g6-quarter-months > *").length'),3);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(current)}).closest("details")`),null);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(filters)}).open`),false);
  assert.equal(await evaluate('document.documentElement.scrollWidth'),420);
  assert.equal(await evaluate('document.querySelector("[data-g6-unified]").g6Calendar.view.date === reportFixtureDay'),true);
  await choose("2026-11-04");
  assert.match(await text(day),/День народного единства/);
  await click(filters+" > summary");
  await view("scope","product");
  await view("productId","p0");
  await click(filters+" > summary");
  await choose("2026-11-20");
  await view("range","week");
  assert.match(await text("[data-g6-period-title]"),/2026-11-20 — 2026-11-26/);
  assert.match(await text(current),/Точный план продукта/);
  await click(addPublication);
  assert.deepEqual(await evaluate(`(() => {
    const f=document.querySelector(${JSON.stringify(form)});
    return [f.elements.type.value,f.elements.date.value,f.elements.productIds.value];
  })()`),["content","2026-11-20","p0"]);
  await evaluate(`(() => {
    const f=document.querySelector(${JSON.stringify(form)});
    f.elements.title.value="Уже записанный обзор";
    f.elements.tool.value="yandex_search";
    f.elements.format.value="Статья";
  })()`);
  await click(form+' [type="submit"]');
  await waitFor('g6CalendarEntries().length===1&&!g6CalendarPending.has(state)');
  const original=await evaluate("JSON.stringify(g6CalendarEntries()[0])");
  assert.deepEqual(await evaluate(`(() => {
    const root=document.querySelector("[data-g6-unified]").g6Calendar;
    const row={id:"series",title:"Ежегодная акция",date:"2026-11-20",repeat:"yearly",
      type:"campaign",tool:"yandex_search",status:"planned"};
    root.model.modelScope.scheduled.push(row);
    const duplicate=g6CalendarAlreadyPlanned({...row,date:"2027-11-20"},root.model.modelScope);
    root.model.modelScope.scheduled.pop();
    const selected=g6QuarterView({date:"2027-03-31",range:"quarter",quarterSelected:true},reportFixtureDay);
    const next=g6CalendarAiRequestData(root.model.modelScope,selected);
    return [duplicate,next.horizon,next.selectedDate];
  })()`),[true,"2027-03-31","2027-03-31"]);

  await click(ai);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(permission)}).hidden`),false);
  assert.equal(await evaluate("aiCalls.length"),0);
  await click('[data-g6-calendar-ai-consent="cancel"]');
  assert.equal(await evaluate("aiCalls.length"),0);

  await evaluate("window.holdCalendarModel=true");
  await click(ai);
  await click(confirm);
  await waitFor('typeof releaseCalendarModel==="function" && aiCalls.length===1');
  await choose("2026-11-21");
  await evaluate("releaseCalendarModel(); window.holdCalendarModel=false");
  await waitFor('!g6CalendarAiPending.has(state)');
  assert.equal(await evaluate('g6CalendarCommitted("ai")?.["product:p0"]'),undefined);

  await choose("2026-11-20");
  await click(ai);
  await click(confirm);
  await waitFor('g6CalendarCommitted("ai")?.["product:p0"]?.items?.length===2 && !g6CalendarPending.has(state) && !g6CalendarAiPending.has(state)');
  const request=await evaluate("aiCalls.at(-1)");
  assert.equal(request.projectId,fixtureId);
  assert.equal(request.productId,"p0");
  assert.equal(request.selectedDate,"2026-11-20");
  assert.deepEqual(request.period,{from:"2026-11-20",to:"2026-11-26"});
  assert(request.sources.some(row=>row.gate==="gate-0"&&row.text.includes("Сравнить параметры до заказа")));
  assert(request.sources.some(row=>row.gate==="gate-8"));
  assert(request.scheduled.some(row=>row.title==="Уже записанный обзор"&&row.tool==="yandex_search"));
  assert.doesNotMatch(JSON.stringify(request),/Скрытый JTBD|Частный план p1/);
  assert.equal(await evaluate("JSON.stringify(g6CalendarEntries()[0])"),original);
  assert.equal(await evaluate("g6CalendarEntries().length"),1);
  assert.doesNotMatch(await text(recommendations),/Уже записанный обзор|За пределами периода|Чужой источник/);
  await click(ai);
  assert.match(await text("[data-g6-calendar-feedback]"),/сохранённые актуальные/);
  assert.equal(await evaluate("aiCalls.length"),2);

  const key=await evaluate('document.querySelector("[data-g6-unified]").g6Calendar.model.items.find(row=>row.title==="Практический разбор для продукта").key');
  const card=await evaluate(`Array.from(document.querySelectorAll(${JSON.stringify(recommendations+" details")})).find(el=>el.querySelector("summary").textContent.includes("Практический разбор для продукта")).dataset.uiKeeperKey`);
  const visibleCard=`[data-ui-keeper-key=${JSON.stringify(card)}]`;
  await click(visibleCard+" > summary");
  await click(visibleCard+' [data-g6-calendar-decision="approve"]');
  assert.equal(await evaluate("g6CalendarEntries().length"),1);
  await click(visibleCard+' [data-g6-calendar-decision="confirm"]');
  await waitFor('g6CalendarEntries().length===2&&!g6CalendarPending.has(state)');
  assert.equal(await evaluate("JSON.stringify(g6CalendarEntries()[0])"),original);
  assert.equal(await evaluate('g6CalendarEntries().at(-1).suggestionKey'),key);
  assert.equal(await evaluate('g6CalendarEntries().at(-1).productIds[0]'),"p0");
  assert.doesNotMatch(await text(recommendations),/Практический разбор для продукта/);

  const previous=await evaluate("smokeDocument");
  await page.call("Page.reload",{ignoreCache:true});
  await waitFor(`window.smokeDocument!==${previous}&&Number.isFinite(window.smokeDocument)&&document.readyState==="complete"&&!document.body.inert`);
  await evaluate(`(async()=>{
    const clock=g6CalendarClock;
    g6CalendarClock=(workspace=state,time=new Date("2026-11-19T00:05:00Z"))=>clock(workspace,time);
    await openProject(${fixture}); guruNavigateToGate("gate-6");
  })()`);
  await waitFor('document.querySelector("[data-g6-unified]")&&g6CalendarEntries().length===2');
  await view("scope","product");
  await view("productId","p0");
  await choose("2026-11-20");
  await view("range","week");
  assert.match(await text(recommendations),/Контрольный список перед заказом/);
  await click(ai);
  assert.equal(await evaluate("aiCalls.length"),0);
  assert.equal(await evaluate("JSON.stringify(g6CalendarEntries()[0])"),original);
  const savedId=await evaluate("g6CalendarEntries()[0].id");
  const savedCard=day+" "+event(savedId);
  const savedCardOpen=`document.querySelector(${JSON.stringify(savedCard)})?.open`;
  if (!await evaluate(savedCardOpen)) await click(savedCard+" > summary");
  await waitFor(savedCardOpen);
  await click(savedCard+' [data-g6-calendar-action="cancelled"]');
  await waitFor('g6CalendarEntries()[0].status==="cancelled"&&!g6CalendarPending.has(state)');
  assert.doesNotMatch(await text(recommendations),/Контрольный список перед заказом/);
  assert.match(await text(recommendations),/Контекст изменился/);
  assert.equal(await evaluate("aiCalls.length"),0);
  assert.deepEqual(await evaluate("smokeErrors"),[]);
  console.log("PASS 420 px: open period, real clicks, product context, no-cost gate, stale mocked reply, duplicate rejection, confirmation and saved recommendations");
}

async function staleTabScenario() {
  const sibling = await browser.call("Target.createTarget", { url:"about:blank", browserContextId });
  const siblingTargets = await browser.call("Target.getTargets");
  assert(siblingTargets.targetInfos.some(tab=>tab.targetId===sibling.targetId));
  second = new Cdp(`ws://127.0.0.1:${browserPort}/devtools/page/${sibling.targetId}`);
  const primary = page;
  page = second;
  await page.call("Page.navigate", { url:appUrl });
  await waitFor('document.readyState==="complete" && typeof openProject==="function" && !document.body.inert');
  await evaluate(`(async()=>{
    const realClock=g6CalendarClock;
    g6CalendarClock=function(workspace=state,time=new Date("2026-11-19T00:05:00Z")){return realClock(workspace,time)};
    await openProject(${fixture});guruNavigateToGate("gate-6")
  })()`);
  await waitFor('document.querySelector("[data-g6-unified]")');
  const otherId=await evaluate("GURU_TAB_ID");
  await open(bySection("new"));
  await evaluate(`(() => {
    // Preserve the actual second-tab snapshot before saving in the first tab.
    window.calendarBeforeOtherWrite = structuredClone(state);
    const keys = [WORKSPACE_STORAGE_PREFIX, WORKSPACE_IDB_MARKER_PREFIX].map(prefix => prefix + ${fixture});
    window.holdCalendarStorage = (event) => {
      if (keys.includes(event.key)) event.stopImmediatePropagation();
    };
    addEventListener("storage", window.holdCalendarStorage, true);
    document.querySelector(${JSON.stringify(form)}).elements.title.focus();
  })()`);
  page = primary;
  await page.call("Page.bringToFront");
  assert.notEqual(await evaluate("GURU_TAB_ID"),otherId);
  if (staleOnly) {
    // The second tab may have normalized the fresh fixture on its first open.
    await evaluate(`(async()=>{ await openProject(${fixture}); guruNavigateToGate("gate-6"); })()`);
    await waitFor('document.querySelector("[data-g6-unified]")');
    assert.equal(await evaluate(`g6CalendarStored(${fixture}).then(stored=>g6CalendarStoredAhead(stored,state))`),false);
  }
  await open(bySection("new"));
  await evaluate(`(() => {
    const form=document.querySelector(${JSON.stringify(form)});
    form.elements.title.value="Запись из первой вкладки"; form.requestSubmit();
  })()`);
  await waitFor('g6CalendarEntries().some(row=>row.title==="Запись из первой вкладки") && !g6CalendarPending.has(state)');
  page = second;
  await page.call("Page.bringToFront");
  assert.equal(await evaluate(`(async () => {
    const stored = await g6CalendarStored(${fixture});
    const earlier = window.calendarBeforeOtherWrite;
    // Foregrounding can adopt the first tab's save before the submit. Restore
    // the earlier in-memory snapshot only in this synthetic browser context.
    if (!g6CalendarStoredAhead(stored, earlier) ||
        !stored.gate6Calendar.entries.some(row => row.title === "Запись из первой вкладки")) return false;
    state = earlier;
    guruInvalidateGateViewCache();
    renderGate();
    const field = document.querySelector(${JSON.stringify(form)}).elements.title;
    field.closest("details").open = true;
    field.focus();
    return g6CalendarStoredAhead(stored, state) &&
      !g6CalendarEntries().some(row => row.title === "Запись из первой вкладки");
  })()`),true,"The second tab must actually be stale");
  assert.equal(await evaluate(`(async()=>{
    guruScheduleUiPreferenceSave();
    return await guruFlushUiPreferenceSave({synchronous:true});
  })()`),false);
  assert.equal(await evaluate(`g6CalendarStored(${fixture}).then(w=>w.gate6Calendar.entries.some(row=>row.title==="Запись из первой вкладки"))`),true);
  await evaluate(`(() => {
    const form=document.querySelector(${JSON.stringify(form)});
    form.elements.title.value="Устаревшая попытка"; form.requestSubmit();
  })()`);
  await waitFor('!g6CalendarPending.has(state) && document.querySelector("[data-g6-calendar-feedback]")?.textContent.includes("другой вкладке")');
  assert.equal(await evaluate(`g6CalendarStored(${fixture}).then(workspace => workspace.gate6Calendar.entries
    .some(row=>row.title==="Устаревшая попытка"))`),false);
  await evaluate(`(async()=>{
    removeEventListener("storage", window.holdCalendarStorage, true);
    document.activeElement.blur(); await openProject(${fixture}); guruNavigateToGate("gate-6");
  })()`);
  await waitFor('document.querySelector("[data-g6-unified]") && g6CalendarEntries().some(row=>row.title==="Запись из первой вкладки")');
  await open(bySection("new"));
  await evaluate(`(() => {
    const form=document.querySelector(${JSON.stringify(form)});
    form.elements.title.value="Запись из второй вкладки"; form.requestSubmit();
  })()`);
  await waitFor('g6CalendarEntries().some(row=>row.title==="Запись из второй вкладки") && !g6CalendarPending.has(state)');
  page = primary;
  await waitFor('g6CalendarEntries().some(row=>row.title==="Запись из второй вкладки")');
  assert.equal(await evaluate('g6CalendarEntries().some(row=>row.title==="Запись из первой вкладки")'),true);

  assert.deepEqual(await evaluate("smokeErrors"),[]);
  console.log("PASS separate tabs: an earlier snapshot cannot overwrite an event or disclosure preferences");
}

try {
  const base = `http://127.0.0.1:${browserPort}/json`;
  const version = await (await fetch(base + "/version")).json();
  browser = new Cdp(version.webSocketDebuggerUrl);
  await browser.ready;
  ({ browserContextId } = await browser.call("Target.createBrowserContext"));
  ({ targetId } = await browser.call("Target.createTarget", { url: "about:blank", browserContextId }));
  const list = await (await fetch(base)).json();
  page = new Cdp(list.find((item) => item.id === targetId).webSocketDebuggerUrl);
  await page.ready;
  await page.call("Page.enable");
  await page.call("Page.bringToFront");
  await page.call("Emulation.setDeviceMetricsOverride", { width: planningOnly || periodAIOnly ? 420 : 520, height: 720, deviceScaleFactor: 1, mobile: false });
  const noModel = await fetch(new URL("/__guru-gpt-fill", appUrl), { method: "POST",
    headers: { "Content-Type": "application/json", "X-Guru-Gpt-Fill": "1" },
    body: JSON.stringify({ mode: "gate0_improve", domain: "gate7_calendar", project: {} }) });
  assert.equal(noModel.status, 422);
  assert.equal((await noModel.json()).calendar_profile, 1);
  const denied = await fetch(new URL("/__guru-gpt-fill", appUrl), { method:"POST",
    headers:{ "Content-Type":"application/json", "X-Guru-Gpt-Fill":"1" },
    body:JSON.stringify({ mode:"gate0_improve", domain:"gate7_calendar",
      project:{ projectId:fixtureId, day:"2026-11-19", from:"2026-11-19", horizon:"2026-11-21",
        selectedDate:"2026-11-20", period:{from:"2026-11-19",to:"2026-11-21"},
        tools:[{id:"telegram_content",label:"Telegram"}],sources:[{id:"smoke",text:"Условный источник"}] } }) });
  assert.equal(denied.status,403);
  assert.match((await denied.json()).error,/Подтвердите возможный расход/);
  await page.call("Page.addScriptToEvaluateOnNewDocument", { source: `(() => {
    window.smokeDocument = Math.random();
    window.smokeErrors = [];
    window.aiCalls = [];
    addEventListener('error', e => smokeErrors.push(e.message));
    addEventListener('unhandledrejection', e => smokeErrors.push(String(e.reason)));
    const fetchNative = window.fetch.bind(window);
    window.fetch = (input, init) => {
      const url = new URL(input?.url || input, location.href);
      if (url.pathname !== '/__guru-gpt-fill') return fetchNative(input, init);
      if (!init?.body) return Promise.resolve(new Response(JSON.stringify({known:false})));
      const body = JSON.parse(init.body);
      if (body.domain !== "gate7_calendar") throw new Error("Unexpected model call");
      if (body.paidRequestConfirmed !== true) throw new Error("Missing explicit consent");
      aiCalls.push(body.project);
      const p = body.project;
      const selected = p.sources.find(row => row.gate === "gate-4" && row.tool);
      if (${periodAIOnly}) {
        const base = { format:"Публикация", type:"content", tool:selected.tool, sourceId:selected.id, date:p.selectedDate,
          preparation:p.day, rationale:"Проверка контекста продукта", prerequisite:"Сверить материалы" };
        const result = () => new Response(JSON.stringify({ ok:true, mode:body.mode, calendar_profile:1, items:[
          {...base,title:"Уже записанный обзор"},
          {...base,title:"Практический разбор для продукта"},
          {...base,title:"Практический разбор для продукта",date:g6CalendarShift(p.selectedDate,1)},
          {...base,title:"Контрольный список перед заказом"},
          {...base,title:"За пределами периода",date:g6CalendarShift(p.horizon,1)},
          {...base,title:"Чужой источник",sourceId:"private-p1"}
        ] }));
        if (window.holdCalendarModel) return new Promise(resolve => { window.releaseCalendarModel=()=>resolve(result()); });
        return Promise.resolve(result());
      }
      return Promise.resolve(new Response(JSON.stringify({ ok:true, mode:body.mode, calendar_profile:1, items:[
        { title:"Гипотеза модели", format:"Публикация", type:"content", tool:selected.tool, sourceId:selected.id, date:selected.date,
          preparation:p.day, rationale:"Актуальность по существующему плану", prerequisite:"Проверить материалы" },
        { title:"Ложная рекомендация", type:"content", tool:"missing", sourceId:"missing", date:p.day, preparation:p.day, rationale:"x", prerequisite:"y" }
      ]})));
    };
  })()` });
  await page.call("Page.navigate", { url: appUrl });
  await waitFor('document.readyState === "complete" && typeof g6CalendarMount === "function"');
  await evaluate('Promise.resolve(window.guruLocalBundleReady).then(() => true)');
  await waitFor("!document.body.inert");
  await evaluate(`(() => {
    rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
    const meta = {id:${fixture}, name:"Тестовый календарь", lifecycleStatus:"active", createdAt:"2025-11-12T12:00:00Z"};
    projects=[meta]; activeProjectId=meta.id; state=createFreshWorkspace(meta);
    state.project.timeZone="Pacific/Kiritimati";
    state.project.geography="Россия";
    window.testClock = g6CalendarClock;
    g6CalendarClock = function(workspace=state, time=new Date("2026-11-19T00:05:00Z")) { return testClock(workspace,time); };
    state.project.catalogItemsV189=Array.from({length:${productCount}},(_,i)=>({id:"p"+i,name:"Продукт "+i,continuum:"pure_product"}));
    state.project.companyGoalsV360=[{id:"company-goal",is_primary:true,goalDescription:"Цель компании",goalMetric:"sales",goalTargetValue:8}];
    state.project.gate0ScopedValuesV194=[{id:"company-segment",scope:"project",field:"segments",value:"Сегмент компании",confirmation_status:"confirmed"},
      {id:"p0-segment",scope:"product",product_id:"p0",field:"segments",value:"Сегмент продукта",confirmation_status:"confirmed"}];
    const clock=g6CalendarClock(); window.reportFixtureDay=clock.day;
    const tomorrow=g6CalendarShift(clock.day,1), later=g6CalendarShift(clock.day,4);
    state.gate6Calendar={context:{period:"Старый период"}, events:{
      q4__unity_day:{id:"legacy-company",decision:"use",campaign:"Прежняя кампания",date:"4 ноября",preparation:"Материалы 2026-11-02"},
      autumn__unity_day:
        {id:"older-company",relevance:"relevant",campaign:"",preparation:"",materialsDeadline:"Прежние материалы 2026-11-01",
          segment:"Старый сегмент",offer:"Исторический оффер",channel:"Email"},
      q4__constitution_day:{id:"legacy-constitution",year:2026,decision:"question",campaign:"Прежний декабрьский план"},
      custom_product_root:{id:"legacy-product-root",product_id:"p1",title:"Встреча продукта из прежнего хранилища",date:"2026-12-12",campaign:"План встречи"},
      q4__black_friday:{id:"legacy-root-key",product_id:"p1",decision:"use",campaign:"Частный план p1"},
      custom_range:{id:"legacy-range",title:"Период выставки",date:"10–13 декабря 2026",decision:"use"},
      custom_uncertain:{id:"legacy-unknown",title:"Дата уточняется",date:"ноябрь",preparationDate:"2026-11-24"}
    }, byProduct:{
      p0:{events:{q4__unity_day:{id:"legacy-p0",decision:"question",campaign:"Прежняя запись продукта",product_id:"p0"}}},
      p1:{events:{q4__unity_day:{id:"legacy-p1",decision:"use",campaign:"Отдельный план p1",product_id:"p1",tool:"vk_ads"}}},
      unknown:{events:{q4__unity_day:{id:"foreign",campaign:"Запись чужого продукта"}}}
    }};
    if (${periodAIOnly}) state.project.gate0ScopedValuesV194.push(
      {id:"private-p1",scope:"product",product_id:"p1",field:"jtbd",value:"Скрытый JTBD чужого продукта",confirmation_status:"confirmed"},
      {id:"known-p0",scope:"product",product_id:"p0",field:"jtbd",value:"Сравнить параметры до заказа",confirmation_status:"confirmed"});
    state.gate4Production.campaigns={
      companyCampaign:{campaignName:"Компания · план публикаций",tool:"telegram_content",periodStart:tomorrow,periodEnd:later,budget:"9000"},
      p0_legacy_productcampaign:{campaignName:"Точный план продукта",tool:"yandex_search",product:"p0",periodStart:tomorrow,periodEnd:later,launchStatus:"ready"},
    };
    state.gate5 = gate5BlankState();
    state.gate5.goals=[{id:"p0-goal",product_id:"p0",description:"Цель продукта",metric:"sales",targetValue:4,createdAt:clock.day}];
    const gate0Forecast={id:"forecast-p0",product_id:"p0",metric:"sales",createdAt:clock.day,forecastPeriod:{start:tomorrow,end:later},result:{value:3}};
    state.gate8Forecast.byProduct.p0={history:[gate0Forecast]};
    saveProjects();
    els.launcher.hidden=true; els.appShell.hidden=false; activeView="gate"; activeGateId="gate-6";
    guruPersistStateFast({durable:true});
    renderGate();
  })()`);
  await waitFor('document.querySelector("[data-g6-unified]")');
  if (periodAIOnly) {
    await periodAIScenario();
  } else if (planningOnly) {
    await planningScenario();
  } else if (staleOnly) {
    assert.equal(await evaluate("guruPersistStateFast({durable:true})"),true);
    await staleTabScenario();
  } else {
  assert.match(await text("[data-g6-calendar-today]"), /Pacific\/Kiritimati/);
  assert.equal(await evaluate("aiCalls.length"), 0);
  assert.equal(await evaluate(`g6CalendarClock({project:{timeZone:"America/Los_Angeles"}},new Date("2026-01-01T10:30:00Z")).day`),"2026-01-01");
  assert.equal(await evaluate(`g6CalendarClock({project:{timeZone:"Pacific/Kiritimati"}},new Date("2026-01-01T10:30:00Z")).day`),"2026-01-02");
  assert.equal(await evaluate('document.querySelector("[data-g6-calendar-archive], .gate6-quarters, .gate6-plan-table")'),null);
  assert.equal(await evaluate(`g6CalendarLegacyEntries().find(x=>x.archiveKey==="q4__unity_day").plans.length`),4);
  assert.equal(await evaluate(`g6CalendarLegacyEntries().some(x=>x.template?.key==="icleaning_birthday")`),false);
  assert.equal(await evaluate(`g6CalendarLegacyEntries().some(x=>x.plans?.some(p=>p.row.id==="foreign"))`),false);
  assert.deepEqual(await evaluate(`[...document.querySelectorAll("[data-g6-quarter-month]")].map(el=>el.dataset.g6QuarterMonth)`),
    ["2026-10-01","2026-11-01","2026-12-01"]);
  assert.equal(await evaluate('document.querySelector("[data-g6-quarter-day][aria-current=date]").dataset.g6QuarterDay'),"2026-11-19");
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify('[data-g6-quarter-day="2026-11-04"] [data-kind="holiday"]')}) !== null`),true);
  assert.equal(await evaluate('g6QuarterHoliday("2026-11-04","Казахстан")'),null);
  assert.equal(await evaluate('g6QuarterPreparations([{id:"cross",title:"Будущее",date:"2027-01-05",preparation:"2026-12-21",status:"planned"}],"2026-10-01","2026-12-31")[0].preparation'),"2026-12-21");
  await click('[data-g6-quarter-day="2026-11-04"]');
  await waitFor('document.querySelector("[data-g6-quarter-selected]").textContent.includes("2026-11-04")');
  assert.match(await text(bySection("day")), /День народного единства.*Минтруд/s);
  const dayPanel = bySection("day");
  assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(dayPanel + ' [data-g6-event-detail="q4__unity_day"]')}).length`),1);
  assert.match(await text(dayPanel), /Прежняя кампания/);
  assert.match(await text(dayPanel), /Исторический оффер/);
  assert.match(await text(dayPanel), /Прежняя запись продукта/);
  assert.match(await text(dayPanel), /Отдельный план p1/);
  assert.match(await text(dayPanel), /Прежние материалы/);
  await view("tool","email");
  assert.match(await text(dayPanel), /Исторический оффер/);
  assert.doesNotMatch(await text(dayPanel), /Отдельный план p1/);
  await view("tool","vk_ads");
  assert.match(await text(dayPanel), /Отдельный план p1/);
  assert.doesNotMatch(await text(dayPanel), /Исторический оффер/);
  await view("tool","");
  const legacyPlan = '[data-g6-legacy-plan="q4__unity_day"][data-product="p0"]';
  const legacyDetails = 'details:has(> ' + legacyPlan + ') > summary';
  await click(legacyDetails);
  await waitFor(`document.querySelector(${JSON.stringify(legacyPlan)})?.parentElement.open`);
  await evaluate(`document.querySelector(${JSON.stringify(legacyPlan + ' input[name=campaign]')}).value="Прежний план продукта уточнён"`);
  await click(legacyPlan + " button");
  await waitFor('document.querySelector("[data-g6-calendar-feedback]").textContent.includes("сохранено")');
  assert.equal(await evaluate('state.gate6Calendar.byProduct.p0.events.q4__unity_day.id'),"legacy-p0");
  assert.equal(await evaluate('state.gate6Calendar.events.q4__unity_day.campaign'),"Прежняя кампания");
  assert.equal(await evaluate('state.gate6Calendar.byProduct.p1.events.q4__unity_day.campaign'),"Отдельный план p1");
  const december = '[data-g6-quarter-day="2026-12-12"]';
  assert.equal(await evaluate(`Boolean(document.querySelector(${JSON.stringify(december+' [data-kind=event]')}))`),true);
  await evaluate(`document.querySelector(${JSON.stringify(december)}).focus()`);
  await press(" ");
  await waitFor('document.querySelector("[data-g6-quarter-selected]").textContent.includes("2026-12-12")');
  assert.match(await text(dayPanel), /День Конституции РФ.*Памятная дата.*Прежний декабрьский план/s);
  assert.match(await text(dayPanel), /Период выставки.*2026-12-10 — 2026-12-13/s);
  await view("scope","product");
  await view("productId","p1");
  const oldProductPlan = '[data-g6-legacy-plan="custom_product_root"][data-product="p1"]';
  await click('details:has(> ' + oldProductPlan + ') > summary');
  await waitFor(`document.querySelector(${JSON.stringify(oldProductPlan)})?.parentElement.open`);
  await evaluate(`document.querySelector(${JSON.stringify(oldProductPlan + ' input[name=campaign]')}).value="План встречи уточнён"`);
  await click(oldProductPlan + " button");
  await waitFor('g6CalendarLegacyBase(state).events.custom_product_root.campaign==="План встречи уточнён"');
  assert.equal(await evaluate('state.gate6Calendar.events.custom_product_root.id'),"legacy-product-root");
  assert.equal(await evaluate('state.gate6Calendar.byProduct.p1.events.custom_product_root'),undefined);
  await view("scope","company");
  const occupiedTemplate = '[data-g6-event-detail="q4__black_friday"]';
  await open(bySection("undated"));
  await open(occupiedTemplate);
  await waitFor(`document.querySelector(${JSON.stringify(occupiedTemplate)})?.open && document.querySelector(${JSON.stringify(bySection("undated"))})?.open`);
  assert.doesNotMatch(await text(occupiedTemplate), /Частный план p1/);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(occupiedTemplate + " form")})`),null);
  await click(occupiedTemplate + ' [data-g6-calendar-source="new"]');
  assert.equal(await evaluate('document.activeElement.name'),"title");
  await view("scope","all");
  assert.equal(await evaluate(`g6CalendarLegacyEntries(state, g6QuarterView({date:"2027-12-12",quarterSelected:true},"2027-12-12"))
    .find(x=>x.archiveKey==="q4__constitution_day" && x.date==="2027-12-12").plans.length`),0);
  assert.equal(await evaluate(`g6CalendarLegacyEntries(createFreshWorkspace({id:"another-qa",name:"Другой QA"}))
    .some(x=>x.plans?.some(p=>p.row.id==="legacy-product-root"))`),false);
  assert.equal(await evaluate(`Boolean(document.querySelector('[data-g6-quarter-day="2026-11-24"] [data-kind="prep"]'))`),true);
  assert.equal(await evaluate(`g6CalendarLegacyEntries().find(x=>x.archiveKey==="custom_uncertain").date || ""`),"");
  assert.equal(await evaluate("aiCalls.length"),0);
  const nextQuarter = '[data-g6-calendar-shift="1"]';
  const prevQuarter = '[data-g6-calendar-shift="-1"]';
  await open(bySection("new"));
  await evaluate(`(() => {
    window.calendarRoot = document.querySelector("[data-g6-unified]");
    window.calendarModelCalls=0; window.originalCalendarModel=g6QuarterModel;
    g6QuarterModel=(...args)=>{calendarModelCalls++;return originalCalendarModel(...args)};
    window.calendarMeasurements=[];
    const refresh=g6CalendarRefresh;
    g6CalendarRefresh=(...args)=>{const start=performance.now();try{return refresh(...args)}finally{calendarMeasurements.push(performance.now()-start)}};
    const draft = document.querySelector(${JSON.stringify(form)});
    draft.elements.title.value="Несохранённый черновик";
  })()`);
  for (const day of ["2026-11-19","2026-11-04","2026-12-12","2026-10-14"]) {
    await click(`[data-g6-quarter-day="${day}"]`);
    assert.equal(await evaluate(`document.querySelector('[data-g6-quarter-day][aria-pressed="true"]').dataset.g6QuarterDay`),day);
    assert.match(await text("[data-g6-quarter-selected]"),new RegExp(day));
    assert.equal(await evaluate(`(() => { const h=document.querySelector("[data-g6-quarter-selected]").getBoundingClientRect();
      return h.top>=0 && h.bottom<innerHeight; })()`),true);
  }
  assert.match(await text(bySection("day")), /Событий на этот день нет/);
  assert.equal(await evaluate('calendarModelCalls'),0);
  assert.equal(await evaluate('calendarRoot===document.querySelector("[data-g6-unified]")'),true);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(form)}).elements.title.value`),"Несохранённый черновик");
  await view("date","2026-01-01");
  for (const [direction, sequence] of [[nextQuarter, ["2026-04-01","2026-07-01","2026-10-01","2027-01-01"]],
    [prevQuarter, ["2026-10-01","2026-07-01","2026-04-01","2026-01-01"]]]) {
    for (const day of sequence) {
      await click(direction);
      assert.equal(await evaluate('document.querySelector("[data-g6-quarter-month]").dataset.g6QuarterMonth'),day);
      assert.equal(await evaluate('document.querySelectorAll("[data-g6-quarter-month]").length'),3);
    }
  }
  await evaluate(`(() => {
    // The old screen recorded a new quarter here, while the shared input
    // guard skipped the DOM render and left the click handler on the old view.
    const input=document.querySelector(${JSON.stringify(form)}).elements.title;
    input.dispatchEvent(new InputEvent("input",{bubbles:true,data:"a"}));
    document.querySelector(${JSON.stringify(nextQuarter)}).click();
  })()`);
  assert.match(await text("[data-g6-quarter-selected]"), /2026-04-01/);
  assert.equal(await evaluate('calendarModelCalls'),0);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(form)}).elements.title.value`),"Несохранённый черновик");
  await click('[data-g6-calendar-shift="0"]');
  assert.match(await text("[data-g6-quarter-selected]"), /2026-11-19/);
  await open(bySection("filters"));
  await view("range","week");
  assert.match(await text("[data-g6-quarter-selected]"), /2026-11-19/);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(bySection("filters"))}).open`),true);
  await view("range","quarter");
  await evaluate(`(() => {
    const note=document.querySelector("[data-g6-legacy-context]");
    note.elements.period.value="Проверочный период";
    note.requestSubmit();
  })()`);
  await waitFor('g6CalendarLegacyBase(state).context.period==="Проверочный период" && !g6CalendarPending.has(state)');
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(form)}).elements.title.value`),"Несохранённый черновик");
  await evaluate(`document.querySelector(${JSON.stringify(form)}).elements.title.value=""`);
  await click(bySection("filters") + " > summary");
  await waitFor(`!document.querySelector(${JSON.stringify(bySection("filters"))}).open`);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(bySection("period"))}).closest("details")`),null);
  console.log("PASS sequential browser dates visible at 520 px, quarters forward/back, stable draft and zero recommendation rebuilds", await evaluate("calendarMeasurements.map(v=>Math.round(v))"));
  const next = '[data-g6-calendar-shift="1"]';
  await evaluate(`document.querySelector(${JSON.stringify(next)}).focus()`);
  await press("Enter");
  await waitFor('document.querySelector("[data-g6-quarter-title]").textContent.includes("1-й квартал 2027")');
  const prior = '[data-g6-calendar-shift="-1"]';
  await evaluate(`document.querySelector(${JSON.stringify(prior)}).focus()`);
  await press(" ");
  await waitFor('document.querySelector("[data-g6-quarter-title]").textContent.includes("4-й квартал 2026")');
  await click('[data-g6-calendar-shift="0"]');
  await waitFor('document.querySelector("[data-g6-quarter-selected]").textContent.includes("2026-11-19")');
  assert.match(await text(bySection("opportunities")), /Точный план продукта/);
  assert.match(await text(bySection("opportunities")), /Компания · план публикаций/);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(bySection("filters"))}).open`),false);

  await evaluate(`(() => {
    window.beforeYearClock = g6CalendarClock;
    g6CalendarClock = function(workspace=state, time=new Date("2026-12-31T02:00:00Z")) { return beforeYearClock(workspace,time); };
    g6CalendarSchedule();
    const current = document.querySelector("[data-g6-quarter-day][aria-current=date]");
    current.click();
    guruNavigateToGate("gate-7");
  })()`);
  await waitFor('document.querySelector("[data-g7-report]")');
  await evaluate(`(() => {
    g6CalendarClock = function(workspace=state, time=new Date("2027-01-01T02:00:00Z")) { return beforeYearClock(workspace,time); };
    guruNavigateToGate("gate-6");
  })()`);
  await waitFor('document.querySelector("[data-g6-quarter-day][aria-current=date]")?.dataset.g6QuarterDay==="2027-01-01"');
  await waitFor('document.querySelector("[data-g6-quarter-title]").textContent.includes("1-й квартал 2027")');
  await evaluate('g6CalendarClock=window.beforeYearClock; g6CalendarSchedule()');
  await waitFor('document.querySelector("[data-g6-quarter-selected]").textContent.includes("2026-11-19")');
  await evaluate(`(() => {
    state.gate6Calendar.entries = [{id:"cross", title:"Запуск в следующем квартале", productIds:[], type:"internal",
      status:"planned", date:"2027-01-05", preparation:"2026-12-21"}];
    renderGate();
  })()`);
  const prepDay='[data-g6-quarter-day="2026-12-21"]';
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(prepDay+" [data-kind=prep]")})!==null`),true);
  await click(prepDay);
  await waitFor('document.querySelector("[data-g6-quarter-selected]").textContent.includes("2026-12-21")');
  assert.match(await text(bySection("day")),/Подготовка.*Запуск в следующем квартале.*2027-01-05/s);
  await evaluate('document.querySelector("[data-g6-calendar-source=calendar]").click()');
  await waitFor('document.querySelector("[data-g6-day-content] [data-g6-calendar-event=cross]")?.open');
  assert.match(await text("[data-g6-quarter-selected]"), /2027-01-05/);
  await evaluate('state.gate6Calendar.entries=[]; g6CalendarChooseDay(reportFixtureDay,false)');
  assert.equal(await evaluate('g6CalendarEntries().length'),0);
  const bounds = await evaluate(`[innerWidth, document.querySelector("[data-g6-unified]").getBoundingClientRect().width]`);
  assert(bounds[0]===520 && bounds[1]<=bounds[0]);
  console.log("PASS clock / project timezone, legacy rows, 520 px, mouse and keyboard");

  await open(bySection("new"));
  await evaluate(`(() => {
    const form=document.querySelector(${JSON.stringify(form)});
    form.elements.title.value="Общее событие двух продуктов";
    form.elements.tool.value="yandex_search";
    form.elements.repeat.value="yearly";
    form.elements.preparation.value=reportFixtureDay;
    [...form.elements.productIds.options].filter(x=>["p0","p1"].includes(x.value)).forEach(x=>{x.selected=true});
    window.originalCalendarRead=g6CalendarStored;
    const waitForRead = new Promise(resolve=>{ window.releaseCalendarRead=resolve; });
    g6CalendarStored=async (...args)=>{window.calendarReadStarted=true;await waitForRead;return originalCalendarRead(...args)};
    form.requestSubmit();
  })()`);
  await waitFor('window.calendarReadStarted');
  await click('[data-g6-quarter-day="2026-11-20"]');
  await evaluate('window.releaseCalendarRead(); g6CalendarStored=window.originalCalendarRead');
  await waitFor('g6CalendarEntries().length === 1 && !g6CalendarPending.has(state)');
  assert.equal(await evaluate('g6CalendarEntries()[0].date'),"2026-11-19");
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(form)}).elements.title.value`),"");
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(form)}).elements.date.value`),"2026-11-20");
  await click('[data-g6-calendar-shift="0"]');
  const id = await evaluate("g6CalendarEntries()[0].id");
  assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(event(id))}).length`),1);
  assert.equal(await evaluate(`g6CalendarOccurrences(g6CalendarEntries(), reportFixtureDay, g6CalendarShift(reportFixtureDay, 400)).length`),2);
  for (const scope of ["company","product","all","tool"]) {
    await view("scope",scope);
    if (scope==="product") {
      await view("productId","p1");
      assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(event(id))}).length`),1);
      await view("productId","p2");
    }
    if (scope==="tool") await view("tool","yandex_search");
    assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(event(id))}).length`),scope==="company"||scope==="product"?0:1);
  }
  await view("scope","all");
  assert.equal(await evaluate(`document.querySelector('[data-g6-calendar-view][name="tool"]').value`),"yandex_search");
  await view("tool","");
  await open(bySection("day"));
  await open(event(id));
  const eventEditor = event(id) + " [data-g6-calendar-edit]";
  await evaluate(`document.querySelector(${JSON.stringify(event(id) + " details:has([data-g6-calendar-edit]) > summary")}).click()`);
  await waitFor(`document.querySelector(${JSON.stringify(eventEditor + " form")})`);
  await evaluate(`document.querySelector(${JSON.stringify(eventEditor + " input[name=title]")}).value="Черновик правки"`);
  await view("range","week");
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(eventEditor + " input[name=title]")}).value`),"Черновик правки");
  await view("range","quarter");
  await click('[data-g6-quarter-day="2026-11-18"]');
  await click('[data-g6-quarter-day="2026-11-19"]');
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(eventEditor + " input[name=title]")}).value`),"Черновик правки");
  await action(id,"task");
  await waitFor('state.gate7Journal?.tasks?.some(x=>x.calendarEventId) && !g6CalendarPending.has(state)');
  const taskId=await evaluate("state.gate7Journal.tasks.find(x=>x.calendarEventId).id");
  assert.deepEqual(await evaluate(`["","p0","p1","p2"].map(id=>g7ReportTaskHasScope(state.gate7Journal.tasks.find(x=>x.id===${JSON.stringify(taskId)}),id))`),
    [false,true,true,false]);
  await action(id,"working");
  await waitFor('g6CalendarEntries()[0].occurrences[reportFixtureDay]?.status === "working" && !g6CalendarPending.has(state)');
  await evaluate('window.realCalendarSave=guruPersistStateFast; guruPersistStateFast=()=>false; true');
  await action(id,"done");
  await waitFor('g6CalendarUnconfirmed.has(state) && !g6CalendarPending.has(state)');
  assert.equal(await evaluate('g6CalendarEntries()[0].occurrences[reportFixtureDay]?.status'),"working");
  assert.match(await text("[data-g6-calendar-feedback]"),/Запись не подтверждена/);
  await evaluate('guruPersistStateFast=window.realCalendarSave; document.querySelector("[data-g6-calendar-retry]").click()');
  await waitFor('g6CalendarEntries()[0].occurrences[reportFixtureDay]?.status === "done" && !g6CalendarPending.has(state)');
  const joined = await evaluate(`(() => {
    const all=g7ReportImportRows();
    return ["","p0","p1","p2"].map(owner => g7ReportEvents(owner,[],[],"none",all)
      .filter(row=>row.ref===${JSON.stringify(id)} && row.after.includes("Выполнено")).map(row=>row.after));
  })()`);
  assert.equal(joined[0].length,0);
  assert.equal(joined[1].length,1);
  assert.equal(joined[2].length,1);
  assert.equal(joined[3].length,0);
  assert.equal(joined[1][0].includes("Отчёт Gate 4"),false);
  assert.deepEqual(await evaluate(`(() => {
    const task=state.gate7Journal.tasks.find(x=>x.id===${JSON.stringify(taskId)});
    const saved=g7ReportStore().events || [];
    g7ReportAppendEvent("gate-7",task.id,"Тест истории общей задачи","new","ready","", "completed", task.calendarProductIds);
    const count=["","p0","p1","p2"].map(owner=>g7ReportEvents(owner,[],[],"none",g7ReportImportRows())
      .filter(x=>x.label==="Тест истории общей задачи").length);
    g7ReportStore(true).events=saved.filter(row=>row.label!=="Тест истории общей задачи");
    return count;
  })()`),[0,1,1,0]);
  console.log("PASS multi-product event, filter and Gate 8 task/history; failed save and repeat same occurrence");

  const context = await evaluate(`[g6CalendarContext("",g6CalendarClock()),g6CalendarContext("p0",g6CalendarClock())].map(c=>({goal:c.goal, IDs:c.sources.map(s=>s.gate), offers:g6CalendarSuggestions(c).items.length}))`);
  assert.equal(context[0].goal,"Цель компании");
  assert.equal(context[1].goal,"Цель продукта");
  assert(context[1].IDs.includes("gate-8")&&context[1].IDs.includes("gate-4")&&context[1].IDs.includes("gate-3")&&context[1].offers>0);
  await open(bySection("opportunities"));
  await evaluate('document.querySelector("[data-g6-calendar-ai]").click()');
  await click('[data-g6-calendar-ai-consent="confirm"]');
  await waitFor('g6CalendarCommitted("ai")?.company?.items?.length===1 && !g6CalendarPending.has(state)');
  assert.match(await text(bySection("opportunities")),/Предложено ИИ.*приоритет/s);
  assert.doesNotMatch(await text(bySection("opportunities")),/Ложная рекомендация/);
  assert.equal(await evaluate('document.querySelector("[data-g6-calendar-ai]").disabled'),false);
  await evaluate('document.querySelector("[data-g6-calendar-ai]").click()');
  assert.match(await text("[data-g6-calendar-feedback]"), /сохранённые актуальные/);
  assert.equal(await evaluate("aiCalls.length"),1);
  await evaluate(`(() => {
    const action=[...document.querySelectorAll("[data-g6-calendar-decision=edit]")].find(el=>el.closest("details").textContent.includes("Гипотеза модели"));
    action.closest("details").open=true;
    action.click();
    const form=document.querySelector("[data-g6-calendar-proposal-form]");
    form.elements.title.value="Отредактированная гипотеза";
    form.elements.title.blur();
    form.requestSubmit();
  })()`);
  await waitFor('g6CalendarEntries().length===2 && !g6CalendarPending.has(state)');
  assert.equal(await evaluate('g6CalendarEntries()[1].title'),"Отредактированная гипотеза");
  assert.equal(await evaluate('g6CalendarCommitted("decisions")[0].decision'),"accepted");
  await view("scope","product");
  await view("productId","p0");
  await evaluate('document.querySelector("[data-g6-calendar-decision=reject]").click()');
  await waitFor('g6CalendarCommitted("decisions").length===2 && !g6CalendarPending.has(state)');
  assert.equal(await evaluate('g6CalendarCommitted("decisions")[1].decision'),"rejected");
  assert.equal(await evaluate("aiCalls.length"),1);
  console.log("PASS source-scoped company and product suggestions, mocked AI, priority, approval, rejection and deduplication");

  await evaluate(`(() => {
    window.trueClock = g6CalendarClock;
    g6CalendarClock=function(w=state,now){const c=trueClock(w,now);return {...c,day:g6CalendarShift(c.day,1)}};
    document.dispatchEvent(new Event("visibilitychange"));
  })()`);
  await waitFor('document.querySelector("[data-g6-calendar-today]").textContent.includes(g6CalendarShift(reportFixtureDay,1))');
  assert.equal(await evaluate('aiCalls.length'),1);
  await evaluate('g6CalendarClock=window.trueClock; g6CalendarSchedule()');
  await view("scope","all");
  await view("tool","");
  const old = await evaluate("window.smokeDocument");
  await page.call("Page.reload", { ignoreCache: true });
  await waitFor(`window.smokeDocument !== ${old} && Number.isFinite(window.smokeDocument) && document.readyState==="complete" && typeof openProject==="function" && !document.body.inert`);
  await evaluate(`(async()=>{
    const realClock=g6CalendarClock;
    g6CalendarClock=function(workspace=state,time=new Date("2026-11-19T00:05:00Z")){return realClock(workspace,time)};
    await openProject(${fixture});guruNavigateToGate("gate-6")
  })()`);
  await waitFor('document.querySelector("[data-g6-unified]")');
  assert.equal(await evaluate("g6CalendarEntries().length"),2);
  assert.equal(await evaluate('guruV194Products(state).length'),productCount);
  assert.equal(await evaluate('state.gate6Calendar.context.period'),"Проверочный период");
  const reopenDay=await evaluate('g6CalendarClock().day');
  const nextYear=await evaluate(`g6CalendarShift(${JSON.stringify(reopenDay)},365)`);
  await view("date", nextYear);
  await open(bySection("day"));
  await open(event(id));
  await action(id,"series");
  await waitFor('g6CalendarEntries()[0].status==="cancelled" && !g6CalendarPending.has(state)');
  assert.equal(await evaluate(`g6CalendarOccurrences([g6CalendarEntries()[0]],${JSON.stringify(reopenDay)},${JSON.stringify(reopenDay)})[0].status`),"done");
  await view("date",reopenDay);
  await open(bySection("new"));
  await evaluate(`(() => {
    const form=document.querySelector(${JSON.stringify(form)});
    form.elements.title.value="Внешнее событие";
    form.elements.type.value="external";
    form.requestSubmit();
  })()`);
  assert.match(await text("[data-g6-calendar-feedback]"), /ссылку на источник/);
  const idsBefore=await evaluate("g6CalendarEntries().length");
  await evaluate(`(() => {
    const form=document.querySelector(${JSON.stringify(form)});
    form.elements.source.value="https://example.test/verified";
    form.elements.checked.value=g6CalendarClock().day;
    form.requestSubmit();
  })()`);
  await waitFor(`g6CalendarEntries().length===${idsBefore+1} && !g6CalendarPending.has(state)`);
  const external=await evaluate("g6CalendarEntries().at(-1).id");
  await open(event(external));
  await evaluate(`(() => {
    const detail=document.querySelector(${JSON.stringify(event(external))}).querySelector('details');
    detail.querySelector("summary").click();
  })()`);
  await waitFor(`document.querySelector(${JSON.stringify(event(external) + " form")})`);
  await evaluate(`(() => {
    const form=document.querySelector(${JSON.stringify(event(external) + " form")});
    form.elements.title.value="Уточнённое внешнее событие";
    form.requestSubmit();
  })()`);
  await waitFor('g6CalendarEntries().at(-1).title === "Уточнённое внешнее событие" && !g6CalendarPending.has(state)');
  assert.equal(await evaluate('g6CalendarEntries().at(-1).source.href'),"https://example.test/verified");

  await staleTabScenario();

  assert.equal(await evaluate('state.gate6Calendar.byProduct.p0.events.q4__unity_day.campaign'),"Прежний план продукта уточнён");
  assert.deepEqual(await evaluate("smokeErrors"),[]);
  console.log(`PASS day rollover, reopen, ${productCount} products, recurring cancellation, source/edit and a stale concurrent tab`);
  }
  if (browserRun && new URL(appUrl).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
} finally {
  second?.close();
  if (page) page.close();
  if (browser && targetId) await browser.call("Target.closeTarget", { targetId }).catch(() => {});
  if (browser && browserContextId) await browser.call("Target.disposeBrowserContext", { browserContextId }).catch(() => {});
  browser?.close();
}

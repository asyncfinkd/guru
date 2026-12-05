import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {readFileSync} from "node:fs";
import vm from "node:vm";
// Цикл обучения Gate 5: математика, фиксация, порядок разбора, решение, база знаний. Синтетика, без реальных проектов.
const require = createRequire(import.meta.url);
const {GuruPassportPeriods} = require("../platform-relations.js");
const host = readFileSync(new URL("../gate8-workbench.js", import.meta.url), "utf8");
const begin = host.indexOf("/* GURU-LEARNING-LOOP-V1 BEGIN"), end = host.indexOf("/* GURU-LEARNING-LOOP-V1 END");
assert(begin > 0 && end > begin, "раздел цикла обучения найден");
assert(host.indexOf('document.addEventListener("DOMContentLoaded",gsfV14Install') < begin, "раздел дописан после V14, порядок загрузки сохранён");
let ids = 0, renders = 0;
const escape = value => String(value ?? "").replace(/[&<>"]/g, char => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"})[char]);
const ctx = vm.createContext({GuruPassportPeriods, structuredClone, Intl, console, makeId:prefix => `${prefix}-${++ids}`,
  escapeHtml:escape, escapeAttr:escape, GATE8_WORKBENCH_VERSION:"gate8-evidence-model-v3.2", gsfV14Render(){renders++;}, state:null});
const api = vm.runInContext(host.slice(begin, end) + "\n({GllMath,gllBuildLock,gllDiagnose,gllUpdate,gllDecision,gllKnowledge,gllSection,gllJournalSummary,gllLockBody,gsfV14Render})", ctx);
const {GllMath, gllBuildLock, gllDiagnose, gllUpdate, gllDecision, gllKnowledge, gllSection, gllJournalSummary, gllLockBody} = api;
const near = (actual, expected, tolerance, label) => assert(Math.abs(actual - expected) <= tolerance, `${label}: ${actual} ≠ ${expected}`);

// Математика из постановки.
near(GllMath.binomCdf(0, 30, 0.02), 0.545, 0.001, "ноль лидов при 2% и 30 кликах");
assert.equal(GllMath.clicksForOne(0.02), 149, "≈150 кликов для 95% шанса увидеть лид");
near(GllMath.updateRate(0.02, 50, 0, 200).mean, 0.004, 0.0001, "2% с весом 50 + 0 из 200 → 0,4%");
near(GllMath.betaCdf(0.3, 2, 5), 0.579825, 1e-5, "неполная бета-функция");
near(GllMath.betaQuantile(0.5, 1, 1), 0.5, 1e-6, "медиана Beta(1,1)");
near(GllMath.normQuantile(0.9), 1.2816, 1e-3, "квантиль нормального");
assert(GllMath.calibrationFactor(4, 10) > 2, "попадание 4 из 10 расширяет диапазоны");
assert.equal(GllMath.calibrationFactor(8, 10), 1);
assert.equal(GllMath.calibrationFactor(1, 4), 1, "меньше 5 наблюдений — без калибровки");
const wide = GllMath.rateRange(20, 1000, 2), narrow = GllMath.rateRange(20, 1000, 1);
assert(wide.p90 - wide.p10 > narrow.p90 - narrow.p10, "калибровка расширяет диапазон");
assert.equal(GllMath.rateRange(0, 0), null, "без объёма — нет диапазона");
assert(GllMath.countRange(1000, [10, 11]).p10 === null, "меньше 3 наблюдений — диапазон «недостаточно данных»");
const w = GllMath.sourceWeights(6, 2);
assert(w.hypothesis > w.aladdin && Math.abs(w.hypothesis + w.aladdin - 1) < 1e-12, "вес источника по точности");

// Фиксация до запуска.
const row = (start, endDate, impressions, clicks, leads, sales, revenue, spend) => ({periodStart:start, periodEnd:endDate, axis:"a",
  impressions:{valid:true, value:impressions}, clicks:{valid:true, value:clicks}, leads:{valid:true, value:leads},
  sales:{valid:true, value:sales}, revenue:{valid:true, value:revenue}, spend:{valid:true, value:spend}});
const analysis = {context:{campaignId:"c1", campaign:{evaluation:{tool:"search"}}}, parameters:{budget:{value:30000}},
  values:{impressions:20000, clicks:400, leads:8, sales:2, revenue:20000, spend:30000},
  rows:[row("2026-11-01","2026-11-07",5000,100,2,1,9000,7000), row("2026-11-08","2026-11-14",6000,110,3,1,11000,8000),
    row("2026-11-15","2026-11-21",5500,90,2,0,0,7500)]};
const model = (patch = {}) => ({workspace:{project:{id:"p1"}, gate8Forecast:{byProduct:{}}}, product:{id:"prod1", name:"Товар"},
  goal:{valid:true, metric:"leads", target:10, deadline:"2026-12-31", allowedCost:3000}, today:"2026-12-04",
  period:{plan:{}, before:{start:"2026-11-01", end:"2026-11-21"}, after:{start:"2026-12-05", end:"2026-12-31"}},
  analyses:[analysis], data:{}, ...patch});
const empty = {schema:1, locks:[], journal:[], reviews:[]};
const input = {budget:25000, impressions:18000, ctr:2, siteConversion:2.5, saleConversion:30, averageCheck:9000, decisionPlan:"Запуск поиска"};
assert.match(gllBuildLock(model({goal:{valid:false}}), input, empty, []), /без цели/);
assert.match(gllBuildLock(model({period:{plan:null}}), input, empty, []), /без точного периода/);
assert.match(gllBuildLock(model({today:"2026-12-06"}), input, empty, []), /уже начался/);
const lock = gllBuildLock(model(), input, empty, []);
assert.equal(typeof lock, "object");
assert.equal(lock.chain.ctr.hypothesis, 0.02, "гипотеза в % хранится долей");
assert(lock.chain.ctr.aladdin.p10 < lock.chain.ctr.aladdin.p50 && lock.chain.ctr.aladdin.p50 < lock.chain.ctr.aladdin.p90, "диапазон CTR");
near(lock.chain.ctr.aladdin.p50, 300 / 16500, 0.002, "CTR из исходного периода");
assert(lock.chain.impressions.p10 === undefined && lock.chain.impressions.aladdin.p10 > 0, "диапазон показов по 3 наблюдениям");
assert.equal(lock.chain.budget.aladdin.p50, 30000);
assert(lock.derived.leads.p10 < lock.derived.leads.p90, "диапазон заявок");
assert.equal(lock.contentHash, GllMath.hash(JSON.stringify(gllLockBody(lock))), "контрольная сумма");
assert.match(gllBuildLock(model(), input, {...empty, locks:[lock]}, []), /уже зафиксирован/, "дубль не сохраняется");
assert.match(gllBuildLock(model({analyses:[{...analysis, rows:[], values:{}, parameters:{}}]}), {}, empty, []), /Недостаточно данных/);
assert.equal(gllBuildLock(model(), {...input, ctr:150}, empty, []), "«CTR» не может быть больше 100%.");

// Разбор строго по порядку.
const fact = patch => ({spend:29000, impressions:21000, clicks:400, leads:8, sales:2, revenue:18000, ...patch});
const ok = {goalOk:"yes", testLeadOk:"yes"};
let d = gllDiagnose(lock, fact({leads:0}), {goalOk:"no"});
assert.equal(d.missType, "measurement", "1. данные");
d = gllDiagnose(lock, fact({leads:0}), {});
assert.equal(d.missType, "measurement", "ноль заявок без подтверждённой цели — измерение");
d = gllDiagnose(lock, fact({leads:0, spend:5000}), ok);
assert.equal(d.missType, "execution", "2. исполнение");
d = gllDiagnose(lock, fact({leads:0, clicks:30}), ok);
assert.equal(d.missType, "volume", "3. объём");
let decision = gllDecision(lock, fact({leads:0, clicks:30}), d, gllUpdate(lock, fact({leads:0, clicks:30}), d), lock.goal);
assert.equal(decision.kind, "volume");
assert.equal(decision.clicksNeeded, GllMath.clicksForOne(lock.chain.siteConversion.aladdin.p50));
d = gllDiagnose(lock, fact({impressions:60000, clicks:400, leads:0}), ok);
assert.equal(d.missType, "link");
assert.equal(d.brokenStage, "appeal", "4. первое звено — Понравился (Appeal), CTR ниже диапазона");
d = gllDiagnose(lock, fact({impressions:5000, clicks:400, leads:0}), ok);
assert.equal(d.brokenStage, "aware", "раньше по воронке — Узнал (Aware)");
const lowConversion = fact({leads:0, clicks:400});
d = gllDiagnose(lock, lowConversion, ok);
assert.equal(d.brokenLink, "siteConversion", "Покупает (Act): конверсия сайта");
const update = gllUpdate(lock, lowConversion, d);
assert(update.rates.siteConversion.mean < lock.chain.siteConversion.aladdin.p50, "оценка конверсии снижается после нуля");
decision = gllDecision(lock, lowConversion, d, update, lock.goal);
assert.equal(decision.kind, "stop", "P(CPL > допустимого) > 90% при достаточном объёме");
assert(decision.stopChance > 0.9);
decision = gllDecision(lock, lowConversion, d, update, {});
assert.equal(decision.kind, "fix", "без допустимой стоимости — чинить звено");
const hit = fact({});
d = gllDiagnose(lock, hit, ok);
assert.equal(d.outcome, "hit");
assert.equal(gllDecision(lock, hit, d, gllUpdate(lock, hit, d), {}).kind, "scale", "5. масштабировать");
const external = fact({leads:3, clicks:400, impressions:20000});
d = gllDiagnose({...lock, chain:{...lock.chain, siteConversion:{hypothesis:0.02, aladdin:null}}}, external, {...ok, external:"Сезонный спад"});
assert.equal(d.missType, "external", "5. внешний фактор");
assert.equal(gllDiagnose(lock, fact({leads:null}), ok).outcome, "nodata", "без факта — недостаточно данных");
assert.deepEqual(JSON.parse(JSON.stringify(gllJournalSummary([{spend:100, goalOk:"no"}, {spend:200, goalOk:"yes", note:""}]))), {spend:200, goalOk:"yes"});

// База знаний.
const review = (hits, total, hyp, al, missType) => ({niche:"Подарки", channel:"search", update:{coverage:{hits, total}, sources:{hypothesis:hyp, aladdin:al}},
  diagnosis:{missType}, fact:{impressions:1000, clicks:20, leads:1, sales:0}});
const knowledge = gllKnowledge({gate8Forecast:{byProduct:{a:{learningLoopV1:{reviews:[review(1,5,2,0,"link"), review(1,5,1,0,null)]}}}}});
assert.equal(knowledge.length, 1);
assert.equal(knowledge[0].cycles, 2);
assert(knowledge[0].calibration > 1, "калибровка по базе знаний");
assert(knowledge[0].weights.hypothesis > 0.5);
near(knowledge[0].norms.ctr, 0.02, 1e-9, "норма CTR");
const calibrated = gllBuildLock(model(), input, empty, [{...knowledge[0], niche:"Без категории", channel:"search"}]);
assert(calibrated.calibrationFactor > 1 && calibrated.chain.ctr.aladdin.p90 - calibrated.chain.ctr.aladdin.p10 > lock.chain.ctr.aladdin.p90 - lock.chain.ctr.aladdin.p10,
  "следующий прогноз расширен калибровкой");
const next = gllBuildLock(model(), input, {...empty, locks:[lock], reviews:[{lockId:lock.id, update}]}, []);
near(next.chain.siteConversion.aladdin.p50, update.rates.siteConversion.mean, 0.01, "следующий прогноз стартует с обновлённой оценки");

// Отрисовка и подключение к рендеру V14.
const html = gllSection(model({data:{learningLoopV1:{locks:[lock], journal:[], reviews:[]}}}));
for (const text of ["Цикл обучения", "1. Фиксация до запуска", "Узнал (Aware)", "Понравился (Appeal)", "Покупает (Act)", "2. Журнал исполнения", "6. База знаний"])
  assert(html.includes(text), text);
assert(!html.includes("NaN") && !html.includes("undefined"), "нет NaN/undefined");
assert(gllSection(model({product:null})).includes("Выберите продукт"));
assert(gllSection(model({goal:{valid:false}})).includes('data-gll-action="lock" disabled'), "без цели кнопка неактивна");
api.gsfV14Render();
assert.equal(renders, 1, "обёртка вызывает прежний рендер V14");
console.log("PASS learning loop: lock immutability/duplicates, ordered miss analysis, Bayesian update, calibration, decisions, knowledge base");

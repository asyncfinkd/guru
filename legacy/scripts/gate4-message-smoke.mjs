import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import vm from "node:vm";

const source = readFileSync(new URL("../gate4-five-a.js", import.meta.url), "utf8");
const appSource = readFileSync(new URL("../app.js", import.meta.url), "utf8");
const uspFrom = appSource.indexOf("const GURU_COMPANY_USP_MIGRATION_V1");
const partsFrom = appSource.indexOf("function guruV194UspParts(");
const uspApi = vm.runInNewContext(appSource.slice(partsFrom, appSource.indexOf("function guruV194UspRecordHtml(", partsFrom)) +
  appSource.slice(uspFrom, appSource.indexOf("function guruCompanyUspTargetV1(", uspFrom)) +
  "\n({ migrate: guruCompanyUspMigrateV1, read: guruCompanyUspStateV1, choose: guruCompanyUspChooseV1, sync: guruCompanyUspSyncV1 })", {
  GURU_LEGACY_PROJECT_FORM_REVIEW: "legacy-review",
  guruV185Text: value => String(value ?? "").trim(),
  guruV194AppendLegacy(field, value, scope, product, path, workspace) {
    const row = { id: path, field, value, scope, source: { legacy_path: path }, created_at: "2026-01-01", confirmation_status: "needs_confirmation" };
    workspace.project.gate0ScopedValuesV194.push(row);
    return row;
  },
});
const uspRecord = (id, value, scope = "project") => ({ id, field: "usp", value, scope, confirmation_status: "confirmed",
  product_id: scope === "product" ? "p1" : "" });
const uspWorkspace = (records = []) => ({ project: { gate0ScopedValuesV194: records }, sharedEvidence: {} });
const legacyUsp = uspWorkspace();
legacyUsp.project.usp = "Прежняя формулировка";
legacyUsp.sharedEvidence.usp = legacyUsp.project.usp;
uspApi.migrate(legacyUsp, { usp: legacyUsp.project.usp });
assert.equal(uspApi.read(legacyUsp).record.confirmation_status, "needs_confirmation");
assert.equal(legacyUsp.project.gate0ScopedValuesV194.length, 1);
const clearedUsp = uspWorkspace([uspRecord("cleared-company-record", "")]);
uspApi.migrate(clearedUsp, { usp: "Прежнее значение после очистки" });
assert.equal(uspApi.read(clearedUsp).conflict, true);
assert.equal(clearedUsp.project.usp, "");
assert.equal(uspApi.read(clearedUsp).active[0].id, "cleared-company-record");
assert.equal(uspApi.read(clearedUsp).variants[0].value, "Прежнее значение после очистки");
const conflictingUsp = uspWorkspace([uspRecord("company-record", "Действующее значение"), uspRecord("product-record", "УТП продукта", "product")]);
conflictingUsp.sharedEvidence.positioning_usp = "Другое прежнее значение";
uspApi.migrate(conflictingUsp, { usp: "Третье значение" });
assert.equal(uspApi.read(conflictingUsp).conflict, true);
assert.equal(conflictingUsp.project.usp, "");
const originalUsp = uspApi.read(conflictingUsp).variants.find(row => row.id === "company-record");
uspApi.choose(uspApi.read(conflictingUsp), originalUsp);
uspApi.sync(conflictingUsp);
assert.equal(conflictingUsp.project.usp, originalUsp.value);
assert.equal(uspApi.read(conflictingUsp).history.length, 2);
uspApi.choose(uspApi.read(conflictingUsp));
conflictingUsp.project.usp = "Устаревший текст";
uspApi.migrate(conflictingUsp, { usp: originalUsp.value });
uspApi.sync(conflictingUsp);
assert.equal(uspApi.read(conflictingUsp).record, null);
assert.equal(uspApi.read(conflictingUsp).history.length, 3);
assert.equal(conflictingUsp.project.gate0ScopedValuesV194.find(row => row.id === "product-record").value, "УТП продукта");
console.log("PASS company USP migration deduplication, conflict resolution, archived values and intentional removal");

const featureStart = source.indexOf("// Gate 3 communications use the same workspace");
assert(featureStart > 0);
const vmContext = vm.createContext({ document: { addEventListener() {} }, escapeHtml: String, escapeAttr: String, guruGateLabel: String });
vm.runInContext(source.slice(featureStart), vmContext);
const test = (expression) => JSON.parse(JSON.stringify(vm.runInContext(expression, vmContext)));
const appSlice = (from, to) => appSource.slice(appSource.indexOf(from), appSource.indexOf(to, appSource.indexOf(from)));
vm.runInContext(appSlice("const MEGA_SEARCH_INTENTS_V1", "function megaPlatformIntentBackupV1(") +
  appSlice("function megaPlatformQueryIntentV1(", "const megaPlatformIntentQueryIndexCacheV1"), vmContext);
assert.deepEqual(test(`(() => { const fact = g4MessageCompanyIntentFact(["купить диван", "Купить  диван", "цена дивана", "диваны москва"], { gateId: "gate-0" });
  return [fact.items, fact.status, fact.target.gateId]; })()`), [["Коммерческое · 1 · цена дивана", "Транзакционное · 1 · купить диван",
  "Без явного маркера намерения · 1 · диваны москва"], "confirmed", "gate-0"]);
assert.equal(test("g4MessageCompanyIntentFact(['диваны москва'], null).status"), "hypothesis");
assert.equal(test("g4MessageCompanyIntentFact([], null).status"), "missing");
assert.deepEqual(test(`[g4MessageReviewIds(1, "company"), g4MessageReviewIds(1, "product"), g4MessageReviewIds(1)]`),
  [["audience", "problem", "demand", "intent"], ["audience", "problem", "demand"], ["audience", "problem", "demand"]]);
assert.match(test("g4MessageReview({}, 'company')[1].reason"), /Поисковые намерения аудитории/);
assert.doesNotMatch(test("g4MessageReview({}, 'product')[1].reason"), /Поисковые намерения/);
assert.deepEqual(test(`[g4MessageAuditInput({ context: { scope: "company" }, facts: {} }).questions[1].sources.map(row => row.id),
  g4MessageAuditInput({ context: { scope: "product" }, facts: {} }).questions[1].sources.map(row => row.id)]`),
  [["audience", "problem", "demand", "intent"], ["audience", "problem", "demand"]]);
assert.deepEqual(test(`(() => {
  const before = { demand: g4MessageListFact("Фразы", ["купить диван"], null, "confirmed"), intent: g4MessageCompanyIntentFact(["купить диван"], null) };
  const after = { ...before, intent: g4MessageCompanyIntentFact(["купить диван", "цена дивана"], null) };
  const saved = { question_id: "q2", source_version: g4MessageAuditVersion(before, g4MessageReviewIds(1, "company")), verdict: "partial",
    answer: "Ответ", reason: "Причина", needed: "Нужно", source_ids: ["demand"], target_field_ids: [] };
  const rows = facts => g4MessageAuditRows({ context: { scope: "company" }, facts, review: g4MessageReview(facts, "company"), record: { auditV8: { rows: [saved] } } });
  const product = g4MessageAuditRows({ context: { scope: "product" }, facts: after, review: g4MessageReview(after, "product"),
    record: { auditV8: { rows: [{ ...saved, source_version: g4MessageAuditVersion(before, g4MessageReviewIds(1, "product")) }] } } });
  return [rows(before)[1].verdict, rows(after)[1].verdict, rows(after)[1].answer, product[1].verdict, saved.verdict];
})()`), ["partial", "stale", "Ответ", "partial", "partial"]);
console.log("PASS company search intents feed the choice-situation check; product JTBD checks keep their versions; changes mark the saved review stale without overwriting it");
assert.equal(test("g4MessageReview({}).length"), 10);
assert(test("g4MessageReview({}).every(row => row.status === 'missing')"));
assert.equal(test("g4MessageReview({ problem: g4MessageFact('Потребность','Тест',null,'confirmed') })[0].status"), "confirmed");
assert.equal(test("g4MessageReview({ offer: g4MessageFact('Оффер','Тест',null,'conflict') })[7].status"), "conflict");
assert.equal(test("g4MessageApproval({ lines: [{ text: 'Оффер', source: 'offer' }] }, {})"), "Запишите главный тезис и два опорных сообщения.");
assert.deepEqual(test(`(() => {
  const f = { brand: g4MessageFact('Цель бренда', 'до', null), offer: g4MessageFact('Оффер', 'до', null) };
  const approved = { evidence: { brand: g4MessageEvidence(f.brand) } };
  f.offer.value = 'изменилось';
  const unrelated = g4MessageChanges(approved, f);
  f.brand.value = 'после';
  return [unrelated.length, g4MessageChanges(approved, f)[0].id, approved.evidence.brand.value];
})()`), [0, "brand", "до"]);
assert.equal(test(`g4MessageListFact('Спрос', ['A','B','C'], null, 'confirmed', 2).value`), "A · B");
assert.deepEqual(test(`g4MessageEvidence(g4MessageListFact('Спрос', ['A','B','C'], null, 'confirmed', 2))`),
  { label: "Спрос", value: "A · B", status: "confirmed", requiresReview: false, target: null });
assert.equal(test(`(() => {
  const facts = { benefit: g4MessageFact('Выгода','Тест',null), competitors: g4MessageListFact('Альтернативы',['last.example'],null) };
  const html = g4MessageHtml({ context:{ projectId:'test',scope:'company',productId:'' }, facts, review:g4MessageReview(facts), changes:[] });
  return html.includes("last.example");
})()`), false);
assert.match(test("g4MessageReview({benefit:g4MessageFact('Выгода','Тест',null)})[3].reason"), /Подкрепите её проверяемым примером/);
console.log("PASS evidence, ten checks, approval requirements and precise dependency invalidation");

const server = readFileSync(new URL("../gpt-fill-server.cjs", import.meta.url), "utf8");
const auditStart = server.indexOf("// Scoped Gate 3 assessment");
assert(auditStart > 0);
const testFacts = `({ problem:g4MessageFact("Потребность","Факт",{gateId:"gate-0"},"confirmed"),
  offer:g4MessageFact("Предложение","Данные",{gateId:"gate-0"},"hypothesis") })`;
const input = test(`g4MessageAuditInput({context:{projectId:'synthetic',scope:'product',productId:'p1'},facts:${testFacts}})`);
const request = { consent:true, project:input, request_scope:"synthetic|gate-4|marketing_audit|p1" };
const makeRows = questions => questions.map((question, index) => ({
  question_id: question.question_id, source_version:question.source_version, verdict:index===0 ? "ready" : "unconfirmed",
  answer:"Ответ", reason:"Основание", needed:"Проверьте источник",
  source_ids:question.sources.filter(source => source.text).map(source => source.id),
  target_field_ids:question.sources.map(source => source.field_id).filter(Boolean)
}));
let serviceAnswer = { questions:makeRows(input.questions) };
let calls = 0;
const handler = vm.runInNewContext(server.slice(auditStart, server.indexOf("async function handleImprove", auditStart)) + "\nhandleMarketingAudit", {
  progressStart() {}, progressStage() {}, progressStageDone() {}, progressFinish() {},
  async runCodex() { calls++; return { answer:serviceAnswer }; }
});
const invoke = async body => {
  let response;
  await handler(body, null, (_, status, payload) => { response = { status, payload }; });
  return response;
};
assert.equal((await invoke({ ...request, consent:false })).status, 422);
assert.equal((await invoke({ ...request, request_scope:"synthetic|gate-4|marketing_audit|p2" })).status, 422);
assert.equal(calls, 0);
const completed = await invoke(request);
assert.equal(completed.status, 200);
assert.equal(completed.payload.questions.length, 10);
assert.equal(calls, 1);
for (const edit of [
  rows => rows.pop(),
  rows => rows[1].question_id = "q1",
  rows => rows[0].source_version = "ffffffff",
  rows => rows[0].source_ids = ["foreign"],
  rows => rows[0].target_field_ids = ["field-foreign"],
  rows => rows[7].verdict = "ready"
]) {
  const rows = makeRows(input.questions);
  edit(rows);
  serviceAnswer = { questions: rows };
  assert.equal((await invoke(request)).status, 502);
}
assert.equal(test(`(() => {
  const fact = items=>({ ...g4MessageListFact('Спрос', items, null, 'confirmed', 1), items });
  return g4MessageAuditVersion({demand:fact(['A','B'])},['demand']) !==
    g4MessageAuditVersion({demand:fact(['A','C'])},['demand']);
})()`), true);
console.log("PASS server scope and consent, refusal of incomplete, duplicate, foreign, ungrounded or stale audits");

const ideaStart = server.indexOf("const COMPANY_CONTENT_IDEA_DIRECTIONS");
const ideaEnd = server.indexOf("async function handleImprove", ideaStart);
assert(ideaStart > auditStart && ideaEnd > ideaStart);
let ideaOutput = { insight: "Покажите историю знакомства с брендом через три узнаваемые ситуации.",
  title: "Знакомство с брендом через повседневные ситуации" };
const ideaPrompts = [];
const ideaHandler = vm.runInNewContext(server.slice(ideaStart, ideaEnd) + "\nhandleCompanyContentIdea", {
  progressStart() {}, progressStage() {}, progressStageDone() {}, progressFinish() {},
  async runCodex(prompt, schema) {
    const shortVideo = prompt.includes('В screenText дай');
    const scenarioOnly = prompt.includes('Верни только scenario.');
    assert.deepEqual(Array.from(schema.required), scenarioOnly ? ["scenario"] : schema.properties.scenario
      ? ["insight", "title", "publicationText", "scenario", "platformDrafts"] : ["insight", "title"]);
    if (schema.properties.scenario)
      assert.deepEqual(Array.from(schema.properties.scenario.items.required),
        ["id", "marker", "visual", shortVideo ? "screenText" : "support"]);
    ideaPrompts.push(prompt);
    return { answer: ideaOutput };
  }
});
const invokeIdea = async body => {
  let response;
  await ideaHandler(body, null, (_, status, payload) => { response = { status, payload }; });
  return response;
};
const ideaRequest = { consent:true, request_scope:"synthetic|gate-4|company_content_idea|discover",
  project:{ projectId:"synthetic", scope:"company", productId:"", direction:"discover", message:"Выбранное сообщение",
    task:"Первый контакт", format:"Карусель", topic:"Знакомство с брендом", platforms:["ВКонтакте"] } };
for (const invalid of [
  { ...ideaRequest, consent:false },
  { ...ideaRequest, request_scope:"other|gate-4|company_content_idea|discover" },
  { ...ideaRequest, project:{ ...ideaRequest.project, direction:"constructor" } },
  { ...ideaRequest, project:{ ...ideaRequest.project, scope:"product", productId:"p1" } },
  { ...ideaRequest, project:{ ...ideaRequest.project, message:"   " } },
  { ...ideaRequest, project:{ ...ideaRequest.project, topic:"" } },
  { ...ideaRequest, project:{ ...ideaRequest.project, task:"" } },
  { ...ideaRequest, project:{ ...ideaRequest.project, facts:{ productSecret:"PRIVATE" } } },
  { ...ideaRequest, project:{ ...ideaRequest.project, facts:{ audience:"и".repeat(501) } } },
  { ...ideaRequest, project:{ ...ideaRequest.project, platforms:[] } },
  { ...ideaRequest, project:{ ...ideaRequest.project, ideaCount:0 } },
  { ...ideaRequest, project:{ ...ideaRequest.project, ideaCount:3 } },
  { ...ideaRequest, project:{ ...ideaRequest.project, ideaOffset:10 } },
]) assert.equal((await invokeIdea(invalid)).status, 422);
assert.equal(ideaPrompts.length, 0);
const companyAnswer = (await invokeIdea({ ...ideaRequest, project:{
  ...ideaRequest.project, productSecret:"PRIVATE-P1", volume:12, format:"Карусель", topic:"Знакомство с брендом"
} })).payload;
assert.deepEqual([companyAnswer.company_content_idea, companyAnswer.insight, companyAnswer.title], [1, ideaOutput.insight, ideaOutput.title]);
assert.deepEqual(JSON.parse(ideaPrompts[0].split("\n").at(-1)),
  { direction:"Знакомство", message:"Выбранное сообщение", task:"Первый контакт",
    format:"Карусель", topic:"Знакомство с брендом", platforms:["ВКонтакте"] });
assert.doesNotMatch(ideaPrompts[0], /PRIVATE-P1/);
assert.match(ideaPrompts[0], /ровно одну идею/);
assert.match(ideaPrompts[0], /объект внимания и конкретный смысл/);
assert.equal((await invokeIdea({ ...ideaRequest, project:{ ...ideaRequest.project, facts:{ audience:"Подтверждённая аудитория" } } })).status, 200);
assert.deepEqual(JSON.parse(ideaPrompts.at(-1).split("\n").at(-1)).facts, { audience:"Подтверждённая аудитория" });
assert.equal((await invokeIdea({ ...ideaRequest, project:{ ...ideaRequest.project, ideaCount:1, ideaOffset:0 } })).status, 200);
const productIdeaRequest = { ...ideaRequest, domain:"product_content_idea",
  request_scope:"synthetic|gate-4|product_content_idea|p1|discover",
  project: { ...ideaRequest.project, scope:"product", productId:"p1", companySecret:"CONFIDENTIAL-COMPANY" } };
const productAnswer = (await invokeIdea(productIdeaRequest)).payload;
assert.deepEqual([productAnswer.product_content_idea, productAnswer.company_content_idea, productAnswer.title], [1, undefined, ideaOutput.title]);
assert.doesNotMatch(ideaPrompts.at(-1), /CONFIDENTIAL-COMPANY|p1|редактор контент-плана компании/);
for (const invalid of [
  { ...productIdeaRequest, consent:false },
  { ...productIdeaRequest, request_scope:ideaRequest.request_scope },
  { ...productIdeaRequest, project:{ ...productIdeaRequest.project, productId:"p2" } },
  { ...productIdeaRequest, project:{ ...productIdeaRequest.project, scope:"company", productId:"" } },
]) assert.equal((await invokeIdea(invalid)).status, 422);
for (const output of [
  { insight: ideaRequest.project.message.toUpperCase() },
  { insights: ["Первая", "Вторая"] },
  { insight: ["Первая", "Вторая"] },
  { insight: " " },
  { insight: "и".repeat(601) },
  { ...ideaOutput, title: "" },
  { ...ideaOutput, title: "Новая идея для вашей публикации" },
  { ...ideaOutput, title: "Один два три четыре пять шесть семь восемь девять десять" },
]) {
  ideaOutput = output;
  assert.equal((await invokeIdea(ideaRequest)).status, 502);
}
console.log("PASS company idea handler: consent, ownership, selected inputs, one result and legacy batch refusal");

function syntheticCompanyWorkflow(project, result = {}) {
  const workflow = project.workflow;
  const insight = result.insight || "";
  const draft = {
    company_content_idea: 1,
    title: result.title || "Идея для контента " + insight.split(/\s+/u).slice(0, 6).join(" "),
    insight,
    publicationText: "Готовый черновик для аудитории",
    scenario: workflow.steps.map(({ id, marker }, i) => ({
      id, visual: "Готовая часть " + id,
      ...(workflow.shortVideo
        ? { marker: ["0–2 сек", "2–5 сек", "5–15 сек", "15–20 сек", "20–24 сек"][i], screenText: "Титр " + id }
        : { marker: marker || String(i + 1), support: "Реплика " + id }),
    })),
    platformDrafts: workflow.profiles.map(({ id }) => ({ id, text: "Готовый текст для " + id })),
  };
  return workflow.revision?.scenarioOnly
    ? { company_content_idea: 1, scenario: result.scenario ?? draft.scenario }
    : { ...draft, ...result };
}

const workflowInput = {
  steps: [{ id:"cover", marker:"1", label:"Обложка", visual:"Изображение", support:"Короткая подпись" }],
  profiles: [{ id:"vk", label:"ВКонтакте", format:"Карусель", guidance:"Дайте короткую подпись" }],
  context: [{ label:"Цель бренда", value:"Предметы для уютного дома", confirmed:false }],
};
const workflowRequest = { ...ideaRequest, project: { ...ideaRequest.project, workflow: workflowInput } };
const fullAnswer = syntheticCompanyWorkflow(workflowRequest.project, {
  title:"Предметы для уютного дома", insight:"Покажите предметы, которые помогают оформить уютный уголок.",
});
ideaOutput = fullAnswer;
assert.deepEqual(JSON.parse(JSON.stringify((await invokeIdea(workflowRequest)).payload.scenario)), fullAnswer.scenario);
assert.match(ideaPrompts.at(-1), /только данные/);
const revision = { ideaId:"idea-1", notes:"Показать назначение предмета", draft:"Текущий черновик" };
const refinementRequest = { ...workflowRequest, request_scope: workflowRequest.request_scope + "|idea-1",
  project: { ...workflowRequest.project, workflow: { ...workflowInput, revision } } };
assert.equal((await invokeIdea(refinementRequest)).status, 200);
assert.match(ideaPrompts.at(-1), /доработка сохранённого черновика/);
assert.equal((await invokeIdea({ ...refinementRequest, request_scope: workflowRequest.request_scope })).status, 422);
assert.equal((await invokeIdea({ ...productIdeaRequest, project: { ...productIdeaRequest.project, workflow: workflowInput } })).status, 422);
for (const invalid of [
  { ...fullAnswer, scenario: [] },
  { ...fullAnswer, scenario: [{ ...fullAnswer.scenario[0], id: "unselected" }] },
  { ...fullAnswer, scenario: [{ ...fullAnswer.scenario[0], visual: "" }] },
  { ...fullAnswer, platformDrafts: [{ ...fullAnswer.platformDrafts[0], id: "unexpected" }] },
]) {
  ideaOutput = invalid;
  assert.equal((await invokeIdea(workflowRequest)).status, 502);
}
const shortVideoWorkflow = { ...workflowInput, shortVideo: true, maxSeconds: 180,
  steps: ["hook", "promise", "body", "proof", "cta"].map(id =>
    ({ id, marker:"", label:id, visual:"Действие в кадре", screenText:"Титр" })) };
const shortVideoRequest = { ...workflowRequest, project: { ...workflowRequest.project,
  format: "Короткое вертикальное видео", workflow: shortVideoWorkflow } };
const shortVideoAnswer = syntheticCompanyWorkflow(shortVideoRequest.project, { insight: fullAnswer.insight, title: fullAnswer.title });
ideaOutput = { ...shortVideoAnswer, scenario: shortVideoAnswer.scenario.map(row => ({ ...row, support: "Старое поле" })).reverse() };
assert.deepEqual(JSON.parse(JSON.stringify((await invokeIdea(shortVideoRequest)).payload.scenario)), shortVideoAnswer.scenario);
const videoRevision = { ...shortVideoWorkflow, revision: { ...revision, notes: "", scenarioOnly: true } };
const videoRevisionRequest = { ...shortVideoRequest, request_scope: shortVideoRequest.request_scope + "|idea-1",
  project: { ...shortVideoRequest.project, workflow: videoRevision } };
assert.deepEqual(Object.keys((await invokeIdea(videoRevisionRequest)).payload).sort(), ["company_content_idea", "ok", "scenario"]);
assert.match(ideaPrompts.at(-1), /Ролик должен быть понятен без звука/);
assert.equal((await invokeIdea({ ...videoRevisionRequest, request_scope: shortVideoRequest.request_scope })).status, 422);
assert.equal((await invokeIdea({ ...videoRevisionRequest, project: { ...videoRevisionRequest.project,
  workflow: { ...videoRevision, steps: shortVideoWorkflow.steps.slice(1) } } })).status, 422);
for (const [index, change] of [[0, { marker:"1–2 сек" }], [1, { marker:"3–5 сек" }], [1, { marker:"2–2 сек" }],
  [4, { marker:"20–181 сек" }], [4, { screenText:"" }]]) {
  ideaOutput = { scenario: shortVideoAnswer.scenario.map((row, i) => i === index ? { ...row, ...change } : row) };
  assert.equal((await invokeIdea(videoRevisionRequest)).status, 502);
}
console.log("PASS company workflow, short-video frame and overlay schema, timing, legacy requests, and revision scope");

const companyIdeasSource = readFileSync(new URL("../gate4-funnel-readiness.js", import.meta.url), "utf8");
const titleStart = companyIdeasSource.indexOf("function g4SmmIdeaTitleExcerpt");
const titleEnd = companyIdeasSource.indexOf("function g4SmmIdeaMetadata", titleStart);
const ideaTitles = vm.runInNewContext(companyIdeasSource.slice(titleStart, titleEnd) +
  "\n({ name:g4SmmIdeaNameV332, generated:g4SmmGeneratedIdeaTitle })", { guruV185Text: value => String(value ?? "").trim() });
const historicIdea = { name:"Идея №7", insight:"Как одна деталь преображает интерьер. Затем покажите примеры." };
assert.equal(ideaTitles.name(historicIdea, 6), "Как одна деталь преображает интерьер");
assert.equal(historicIdea.name, "Идея №7");
assert.equal(ideaTitles.name({ name:"Подарок из дерева", insight:historicIdea.insight }, 6), "Подарок из дерева");
assert.equal(ideaTitles.name({ ...historicIdea, insight:"Ещё не готово." }, 6), "Идея №7");
assert.equal(ideaTitles.name({ insight:"Посмотрите https://example.test для получения дополнительной информации" }, 0), "Идея №1");
assert.throws(() => ideaTitles.generated({ title:"Как одна деталь преображает интерьер!" }, [historicIdea]), /уже есть/);
console.log("PASS shared idea titles, read-only historical extraction, named and insufficient-data fallbacks, duplicate detection");

const deleteStart = companyIdeasSource.indexOf("function g4SmmCompanyIdeaDependentPublications");
const deleteEnd = companyIdeasSource.indexOf("function g4SmmRefreshCompanyAfterDelete", deleteStart);
assert(deleteStart >= 0 && deleteEnd > deleteStart);
const ideaEdits = new Set(["removed", "kept"]);
const publicationEdits = new Set(["owned", "direct", "kept"]);
const ideaDeletion = vm.runInNewContext(companyIdeasSource.slice(deleteStart, deleteEnd) +
  "\n({ dependent: g4SmmCompanyIdeaDependentPublications, remove: g4SmmDeleteCompanyIdea })", {
  g4SmmIdeaEditingIdsV330: ideaEdits, g4SmmPublicationEditingIdsV328: publicationEdits,
});
const syntheticIdea = { id: "removed", publicationId: "owned", scheduledDate: "2026-11-30", scenarioByFormatV548: { text: "Draft" } };
const keptIdea = { id: "kept", publicationId: "direct", insight: "Соседняя идея" };
const syntheticContent = {
  ideas: [syntheticIdea, keptIdea],
  publications: [{ id: "owned", sourceIdeaId: "" }, { id: "direct", sourceIdeaId: "removed" }, { id: "kept", sourceIdeaId: "kept" }],
};
const oldKey = "g4-smm-idea-workflow-removed";
const ownKey = "gate-4||data-ui-keeper-key:" + oldKey;
const syntheticWorkspace = {
  g1Collapsed: ["other", oldKey],
  ui: {
    g1DisclosureOpenV512: { [ownKey]: true, [ownKey + "2"]: true },
    disclosureOpenV512: { [ownKey + "/details:0"]: true, other: true },
  },
};
assert.deepEqual(Array.from(ideaDeletion.dependent(syntheticContent, syntheticIdea), row => row.id), ["owned", "direct"]);
assert.equal(ideaDeletion.remove(syntheticContent, syntheticIdea,
  ideaDeletion.dependent(syntheticContent, syntheticIdea), syntheticWorkspace), true);
assert.deepEqual(Array.from(syntheticContent.ideas), [{ ...keptIdea, publicationId: "" }]);
assert.deepEqual(Array.from(syntheticContent.publications), [{ id: "kept", sourceIdeaId:"kept" }]);
assert.deepEqual(Array.from(syntheticWorkspace.g1Collapsed), ["other"]);
assert.deepEqual(syntheticWorkspace.ui.g1DisclosureOpenV512, { [ownKey + "2"]: true });
assert.deepEqual(syntheticWorkspace.ui.disclosureOpenV512, { other: true });
assert.deepEqual([...ideaEdits], ["kept"]);
assert.deepEqual([...publicationEdits], ["kept"]);
const sharedIdea = { id: "old", publicationId: "shared" };
const sharedContent = {
  ideas: [sharedIdea, { id: "other", publicationId: "shared" }],
  publications: [{ id: "shared", sourceIdeaId: "" }, { id: "different", sourceIdeaId: "other" }],
};
assert.equal(ideaDeletion.dependent(sharedContent, sharedIdea).length, 0);
assert.equal(ideaDeletion.dependent(sharedContent, { id: "old", publicationId: "different" }).length, 0);
const firstDuplicate = { id: "same", sourceIdeaId: "old" };
const otherDuplicate = { id: "same", sourceIdeaId: "other" };
const duplicateContent = {
  ideas: [sharedIdea, { id: "other", publicationId: "same" }],
  publications: [firstDuplicate, otherDuplicate],
};
assert.equal(ideaDeletion.remove(duplicateContent, sharedIdea,
  ideaDeletion.dependent(duplicateContent, sharedIdea), {}), true);
assert.deepEqual(Array.from(duplicateContent.publications), [otherDuplicate]);
assert.equal(duplicateContent.ideas[0].publicationId, "same");
console.log("PASS cascade ownership, legacy and shared links, duplicate publication ID, disclosure and editing state");

const promotionProgress = vm.runInNewContext(
  source.slice(source.indexOf("function g4CompanyPromotionMatchBlogPublication"), source.indexOf("function g4CompanyPromotionBlogCalendar")) +
    source.slice(source.indexOf("function g4CompanyPromotionInPeriod"), source.indexOf("function g4CompanyPromotionProgressBody")) +
    "\ng4CompanyPromotionProgress", {
    g4PlanProductIdV1: "",
    G4_PROMOTION_VIDEO: "video", G4_COMPANY_PROMOTION_ARTICLE: "article",
    G4_COMPANY_BLOG_FORMAT: "Блог / SEO-статья",
    G4_SMM_DEFAULT_FORMATS_V298: [{ id: "article", format: "Экспертный текст / статья" }],
    G4_PROMOTION_VIDEO_WEEKLY_TARGET: 2, G4_PROMOTION_CHOICE_WEEKLY_TARGET: 1,
    G4_COMPANY_PROMOTION_BY_ID: new Map([["paidSearch", {}]]),
    g4CompanyPromotionArticleTarget: weeks => Math.round(weeks * 3),
    g4CompanyPromotionChoiceFormat: () => "case",
    g4SmmTodayV299: () => "2026-11-30",
    g4SmmDateValueV299: value => typeof value === "string" && /^\d{4}-\d{2}-\d{2}$/.test(value) ? value : "",
    g4SmmIsoDateV322: value => value,
    g4SmmIdeaReadinessV529: idea => ({ complete: Boolean(idea.ready) }),
    gate1BlogArticleReadyV304: article => article.ready,
    guruV185Text: value => typeof value === "string" ? value.trim() : "",
    guruBlogSafeLinkV1: value => value || "",
  },
);
const promotionOptions = {
  workspace: {}, blogMaterials: [],
  period: { start: "2026-11-30", end: "2026-12-06", weeks: 1 },
};
for (const [weeks, total, company, product] of [[1, 6, 2, 4], [2, 12, 5, 7], [52/12, 26, 10, 16],
  [50/6, 50, 20, 30], [100/6, 100, 40, 60], [200/6, 200, 80, 120]]) {
  const result = promotionProgress({}, {}, { ...promotionOptions, period: { ...promotionOptions.period, weeks } });
  assert.deepEqual([result.total, result.company.plan, result.product.plan], [total, company, product]);
}
const day = "2026-11-30";
const countedCompany = {
  ideas: [
    { id: "article-idea", primaryTaskFormatId: "article", publicationId: "article-backed" },
    { id: "planned-only", scheduledDate: day, ready: true },
    { id: "material-ready", publicationId: "ready-by-platform", ready: true },
    { id: "paid", promotionRowId: "paidSearch" },
  ],
  publications: [
    { id: "article-backed", status: "published", date: day },
    { id: "article-backed", status: "ready", date: day },
    { id: "article-url-only", status: "ready", date: day, formatId: "article", link: "https://test.example/seo" },
    { id: "article-legacy-label", status: "ready", date: day, formatLabel: "Экспертный текст / статья", link: "https://test.example/seo" },
    { id: "article-with-different-url", sourceIdeaId: "article-idea", status: "ready", date: day, link: "https://test.example/different" },
    { id: "ready-by-platform", status: "in_progress", date: day },
    { id: "legacy-company", productId: "p1", status: "ready", date: day },
    { id: "future-confirmation", status: "published", date: "2026-12-01" },
    { id: "dismissed", status: "cancelled", sourceIdeaId: "material-ready", date: day },
    { id: "paid", status: "published", sourceIdeaId: "paid", date: day },
    { id: "old", status: "published", date: "2026-11-29" },
  ],
};
const sharedProductId = { id: "old-local-id", status: "ready", date: day };
const readySeo = { kind: "planned", id: "ready-seo", data: { ready: true, sourceIdeaId: "article-idea" },
  date: day, url: "https://test.example/seo" };
const standaloneSeo = { kind: "planned", id: "seo-only", data: { ready: true }, date: day };
const result = promotionProgress(countedCompany, {}, { ...promotionOptions,
  workspace: { gate4ProductSmmV523: { byProduct: {
    p1: { content: { publications: [sharedProductId, sharedProductId] } },
    p2: { content: { publications: [{ ...sharedProductId, status: "published" }] } },
  } } },
  blogMaterials: [readySeo, standaloneSeo].map(ref => ({
    source: { ...ref, references: [ref] }, publicationIds: [], plannedDate: ref.date,
  })),
});
assert.deepEqual(JSON.parse(JSON.stringify([result.company, result.product])), [
  { plan: 2, created: 6, published: 1, percent: 300, remaining: 0 },
  { plan: 4, created: 2, published: 1, percent: 50, remaining: 2 },
]);
console.log("PASS shared content norm, readiness, confirmed facts, period bounds, known mirrors and product aggregation");

const transport = readFileSync(new URL("../gpt-fill.js", import.meta.url), "utf8");
const transportStart = transport.indexOf("const guruGptPendingV3=new Map()");
const transportEnd = transport.indexOf("document.addEventListener('click',event=>", transportStart);
assert(transportStart > 0 && transportEnd > transportStart);
let productReads = 0;
const requestGpt = vm.runInNewContext(transport.slice(transportStart, transportEnd) + "\nguruGptRequest", {
  AbortController, activeProjectId: "synthetic", activeGateId: "gate-4", state: {},
  guruV194SelectedProduct() { productReads++; return { id:"p1" }; },
  async guruGptRequestRunV3(body) { return body.request_scope; }
});
assert.equal(await requestGpt({ request_scope:ideaRequest.request_scope }), ideaRequest.request_scope);
assert.equal(productReads, 0);
assert.equal(await requestGpt({ mode:"gate0_improve" }), "synthetic|gate-4|gate0_improve|p1");
assert.equal(productReads, 1);
console.log("PASS explicit company request scope does not resolve a product");


const copyStart = server.indexOf("// Customer-facing copy");
assert(copyStart > auditStart);
const exampleCopy = [
  "Настольная лампа с тёплым светом для тихих вечеров за книгой.",
  "Зажгите мягкий свет и устройте себе спокойный вечер дома.",
  "Поставьте лампу у кресла, если любите читать перед сном.",
  "Осветите книгу на столе, оставив верхний свет выключенным.",
  "Матовое стекло даёт мягкий свет на странице.",
  "Посмотрите лампу поближе и представьте её на своём столе.",
  "Возьмите новую книгу и вернитесь к тёплому свету на столе.",
  "Соберите уголок для вечерних дел с приглушённым светом.",
  "Загляните к нам, когда снова захотите добавить света дома.",
];
const copyScope = "synthetic|gate-4|message_copy|p1";
const copyFacts = [
  { id:"offer", label:"Оффер", gate:"gate-0", text:"Небольшая настольная лампа для чтения с матовым стеклом и тёплым светом", status:"confirmed", use:"claim" },
  { id:"problem", label:"Задача клиента", gate:"gate-0", text:"Не хватает мягкого света вечером", status:"hypothesis", use:"claim" },
  { id:"observations", label:"Спрос", gate:"gate-1", text:"Спрос на лампы для вечернего чтения", status:"confirmed", use:"context" },
  { id:"ltv", label:"LTV", gate:"gate-1", text:"14 дней оценочного периода", status:"confirmed", use:"context" },
  { id:"routeCheck", label:"Проверка маршрута", gate:"gate-2", text:"Форма заказа не проверена", status:"hypothesis", use:"context" },
];
const steps = ["audience","need","demand","trust","expression"];
const slots = ["discover", "consider", "return"].flatMap(stage => [1,2,3].map(index => stage + "-" + index));
const methodSteps = ["audience","need","audience","demand","trust","trust","need","need","trust"];
const makeCopyRows = () => exampleCopy.map((text,index) => ({ slot:slots[index], text, source_ids:["offer"],
  basis:[methodSteps[index],"expression"] }));
const makeCopyAnalysis = () => steps.map((id,index) => ({ id, conclusion:"Вывод из синтетического проекта " + id,
  source_ids:[copyFacts[index].id, ...(id === "expression" ? ["offer"] : [])] }));
const checks = Array.from({length:10}, (_, index) => ({id:"q" + (index + 1),label:"Проверка " + index,
  verdict:index === 1 ? "stale" : "partial",
  conclusion:index === 1 ? "Старый недействительный вывод" : "Текущий вывод сверки", source_ids:["offer"]}));
const copyRequest = { consent:true, project:{ projectId:"synthetic", scope:"product", productId:"p1", name:"Лампа 14",
  facts:copyFacts, checks }, request_scope:copyScope };
let copyCalls = 0, copyPrompt = "", copyAnswer = { analysis:makeCopyAnalysis(), variants:makeCopyRows() };
const copyHandler = vm.runInNewContext(server.slice(copyStart,server.indexOf("async function handleImprove",copyStart)) + "\nhandleMessageCopy", {
  progressStart() {}, progressStage() {}, progressStageDone() {}, progressFinish() {},
  async runCodex(prompt) { copyCalls++; copyPrompt = prompt; return { answer:copyAnswer }; }
});
const invokeCopy = async body => {
  let response;
  await copyHandler(body, null, (_, status, payload) => { response = { status, payload }; });
  return response;
};
assert.equal((await invokeCopy({ ...copyRequest, consent:false })).status,422);
assert.equal((await invokeCopy({ ...copyRequest, request_scope:copyScope + "-other" })).status,422);
assert.equal((await invokeCopy({ ...copyRequest, project:{ ...copyRequest.project, facts:[copyFacts[1]] } })).status,422);
assert.equal((await invokeCopy({ ...copyRequest, project:{ ...copyRequest.project, facts:[...copyFacts,{...copyFacts[0],id:"privateFields"}] } })).status,422);
assert.equal((await invokeCopy({ ...copyRequest, project:{ ...copyRequest.project, checks:checks.slice(1) } })).status,422);
const uspClaim = { ...copyFacts[0], id: "usp", label: "УТП компании", text: "Отличительное обещание бренда" };
assert.equal((await invokeCopy({ ...copyRequest, project:{ ...copyRequest.project, facts:[...copyFacts, uspClaim] } })).status,422);
assert.equal(copyCalls,0);
const copyResult = await invokeCopy(copyRequest);
assert.equal(copyResult.status,200);
assert.equal(copyResult.payload.message_copy,1);
assert.equal(copyResult.payload.variants.length,9);
assert.equal(copyResult.payload.analysis.length,5);
assert(!copyPrompt.includes("Старый недействительный вывод"));
for (const phrase of ["Текущий вывод сверки","Форма заказа не проверена","Спрос на лампы для вечернего чтения","14 дней оценочного периода"])
  assert(copyPrompt.includes(phrase),phrase);
assert.equal(copyCalls,1);
const companyCopy = { ...copyRequest, request_scope: "synthetic|gate-4|message_copy|",
  project: { ...copyRequest.project, scope: "company", productId: "", facts: [...copyFacts, uspClaim] } };
assert.equal((await invokeCopy(companyCopy)).status, 200);
assert.match(copyPrompt, /Отличительное обещание бренда/);
for (const reference of ["Через эмоцию","Через аргумент","Через ценность","14 слов и 110 символов","Лампа","Матовое стекло","Котлер","Юнг","Бернейс","Джобс"]) {
  assert(reference === "Матовое стекло" ? copyPrompt.includes("матовым стеклом") : copyPrompt.includes(reference), reference);
}
for (const mutate of [
  rows => rows.pop(),
  rows => rows[1].slot = rows[0].slot,
  rows => rows[1].text = rows[0].text,
  rows => rows[1].text = copyFacts[0].text,
  rows => rows[1].text = "Целевая аудитория выбирает лампу с матовым стеклом.",
  rows => rows[1].text = "Бесплатная доставка лампы за 24 часа в любой город.",
  rows => rows[1].text = "Скидка на покупку лампы каждый выходной.",
  rows => rows[1].text = "Подготовим лампу за 14 дней после вашего заказа.",
  rows => rows[1].text = "Особенные вещи для уютного дома. Подарки, в которых есть личный смысл.",
  rows => rows[1].source_ids = ["offer","ltv"],
  rows => rows[1].basis = ["audience","need"],
  rows => rows[1].basis = ["other","expression"],
  rows => rows[1].basis = ["trust","expression"],
  rows => rows[1].text = "Зажгите лампу. Выберите книгу для спокойного вечера.",
  rows => rows[1].text = "Зажгите лампу.Выберите книгу для спокойного вечера.",
  rows => rows[1].text = "Книга и лампа у окна в доме для тех из вас кто любит читать в тишине.",
  rows => rows[1].text = "Светорассеивающая конструкция обеспечивает равномерное освещение для продолжительного чтения в вечернее время за столом.",
  rows => rows[1].text = "Лампа даёт мягкий свет; книга остаётся в центре внимания.",
  rows => rows[1].text = copyFacts[2].text
]) {
  const variants = makeCopyRows();
  mutate(variants);
  copyAnswer = { analysis:makeCopyAnalysis(), variants };
  assert.equal((await invokeCopy(copyRequest)).status,502);
}
copyAnswer = { analysis:makeCopyAnalysis().slice(1), variants:makeCopyRows() };
assert.equal((await invokeCopy(copyRequest)).status,502);
copyAnswer = { analysis:makeCopyAnalysis(), variants:makeCopyRows() };
copyAnswer.analysis[4].source_ids = ["routeCheck"];
assert.equal((await invokeCopy(copyRequest)).status,502);
copyAnswer = { analysis:makeCopyAnalysis(), variants:makeCopyRows() };
copyAnswer.analysis[4].source_ids = ["offer"];
assert.equal((await invokeCopy(copyRequest)).status,502);
copyAnswer = { analysis:makeCopyAnalysis(), variants:makeCopyRows() };
copyAnswer.analysis[0].source_ids = [];
assert.equal((await invokeCopy(copyRequest)).status,502);
copyAnswer = { analysis:makeCopyAnalysis(), variants:makeCopyRows() };
copyAnswer.analysis[1].source_ids = [];
copyAnswer.variants[1].basis = ["need","audience","expression"];
assert.equal((await invokeCopy(copyRequest)).status,502);
copyAnswer = { analysis:makeCopyAnalysis(), variants:makeCopyRows() };
copyAnswer.analysis[0].conclusion = "Содержательный вывод ".repeat(10);
assert.equal((await invokeCopy(copyRequest)).status,502);
assert.deepEqual(test(`(() => {
  const model = {context:{projectId:'x',productId:'p',scope:'product'},facts:{
    offer:g4MessageFact('Оффер','Факт',null,'confirmed'),
    proof:{...g4MessageFact('Отзыв','Гипотеза',null),requiresReview:true},
    ltv:g4MessageFact('LTV','5000',null,'confirmed')}};
  return [g4MessageCopyInput(model).facts.map(fact=>[fact.id,fact.use]),
    g4MessageStageVariants(model,G4_MESSAGE_STAGES[0]).every(line=>!line.text)];
})()`), [[["offer","claim"],["proof","context"],["ltv","context"]], true]);
assert.equal(test(`(() => {
  const facts = {offer:g4MessageFact('Оффер','Текущий текст',null,'confirmed')};
  const line = {text:'Самостоятельная формулировка', source:'offer', sources:['offer'], subject:'Имя',
    versions:{offer:g4MessageAuditVersion(facts,['offer'])}};
  const record = {generatedV1:{stages:{discover:[line]}},
    stagesV8:{discover:{variants:[{...line, subject:'Старое имя'}]}}};
  return g4MessageStageSuggestion({record,facts,copyName:'Имя'},G4_MESSAGE_STAGES[0],0) === line;
})()`), true);
console.log("PASS copy rubric for nine slots, consent, source whitelist, reject raw text, vague labels, duplicates and unsupported claims");

// Exercise the browser serializer and the same provider boundary used at runtime.
const makeTracedRequest = scope => {
  const productId = scope === "product" ? "p1" : "";
  const facts = Object.fromEntries([...copyFacts, uspClaim,
    { ...copyFacts[0], id: "positioning", label: "Позиционирование", text: "Свет для вечерних занятий" },
    { ...copyFacts[1], id: "customerEvidence", label: "Барьеры", text: "Блики на странице мешают читать" },
    { ...copyFacts[1], id: "brand", label: "Цель бренда", text: "Дать возможность читать дома вечером" },
    { ...copyFacts[1], id: "action", label: "CTA", text: "Посмотреть лампу" },
  ].filter(row => scope === "product" || row.id !== "problem").map(row => [row.id, {
    label: row.label, value: row.text, status: row.status,
    target: { gateId: row.gate, recordId: row.id + "-source" }
  }]));
  const project = test(`g4MessageCopyInput({
    context:{ projectId:"synthetic",scope:${JSON.stringify(scope)},productId:${JSON.stringify(productId)} },
    copyName:"Лампа 14",binding:{offerId:"offer-source",jtbdId:${JSON.stringify(productId ? "problem-source" : "")},segmentId:""},
    record:{draft:{lines:[{text:"Пользовательская правка по свету",source:"offer"}]}},facts:${JSON.stringify(facts)}
  })`);
  return { consent: true, request_scope: "synthetic|gate-4|message_copy|" + productId, project };
};
for (const scope of ["company", "product"]) {
  const traced = makeTracedRequest(scope);
  const assessment = makeCopyAnalysis();
  if (scope === "company") assessment[1].source_ids = ["offer"];
  const variants = makeCopyRows().map(row => ({ ...row, basis: [...new Set([...row.basis, "need"])] }));
  copyAnswer = { analysis: assessment, variants };
  const accepted = await invokeCopy(traced);
  assert.equal(accepted.status, 200, accepted.payload.error);
  assert.deepEqual(JSON.parse(JSON.stringify(accepted.payload.sourceTrace)), traced.project.facts);
  const providerInput = JSON.parse(copyPrompt.split("\n").at(-1));
  assert.deepEqual(providerInput.sources, traced.project.facts);
  assert.equal(providerInput.binding.offer, "offer-source");
  assert.equal(providerInput.binding.problem, scope === "product" ? "problem-source" : undefined);
  assert.equal(providerInput.formulation.length, 8);
  assert.equal(providerInput.review.length, 10);
  assert.equal(providerInput.manual[0].text, "Пользовательская правка по свету");
  assert(providerInput.sources.some(row => row.id === "usp" && row.productId === traced.project.productId));
  assert(providerInput.sources.some(row => row.id === "positioning" && row.entityId === "positioning-source"));
  const offScope = structuredClone(traced);
  offScope.project.facts[0].productId = "foreign";
  const before = copyCalls;
  assert.equal((await invokeCopy(offScope)).status, 422);
  assert.equal(copyCalls, before);
  const foreignLink = structuredClone(traced);
  foreignLink.project.binding.offer = "foreign";
  assert.equal((await invokeCopy(foreignLink)).status, 422);
  copyAnswer.variants[0].source_ids = ["invented-offer"];
  assert.equal((await invokeCopy(traced)).status, 502);
}
console.log("PASS actual provider request for both scopes, identity and revision trace, eight questions, ten checks, and foreign identities rejected");

function simulatedAutomaticStages(input, rows, stepIds, prefer) {
  return input.stages.map(stage => {
    const candidate = prefer(stage, input.candidates);
    const facts = candidate.factIndexes.map(index => input.facts[index]);
    const onePerGate = [...new Set(facts.filter(fact => fact.gate !== "gate-5").map(fact => fact.gate))]
      .map(gate => facts.find(fact => fact.gate === gate).id);
    const analysis = stepIds.map(id => ({
      id, conclusion: "Синтетический вывод " + id,
      source_ids: id === "need" && candidate.binding.problem ? ["problem"] :
        id === "expression" ? [...new Set(["offer", ...onePerGate])] :
        id === "trust" ? facts.filter(fact => ["offer", "performance", "companyProfile"].includes(fact.id)).map(fact => fact.id) : ["offer"]
    }));
    const variants = rows.filter(row => row.slot.startsWith(stage.id + "-")).map(row => ({
      ...row, basis: [...new Set([...row.basis, ...(candidate.binding.problem ? ["need"] : []),
        ...(facts.some(fact => ["performance", "companyProfile"].includes(fact.id)) ? ["trust"] : [])])]
    }));
    return { stage: stage.id, candidateId: candidate.id, reason: "Подходит задаче этапа и потребности аудитории",
      source_ids: Object.keys(candidate.binding), analysis, variants, sourceTrace: facts };
  });
}
for (const scope of ["company", "product"]) {
  const request = makeTracedRequest(scope);
  const { facts, binding, checks, formulation, manual, variants, ...context } = request.project;
  facts.push({ ...facts[0], id: "performance", gate: "gate-5", use: "context", status: "confirmed",
    label: "Подтверждённый отчёт", text: "Клики: 5", revision: "aaaaaaaa", scope, productId: context.productId, entityId: "fact-1" });
  const factIndexes = facts.map((_, index) => index);
  const otherIndex = facts.length;
  facts.push({ ...facts.find(row => row.id === "offer"), entityId: "offer-alternate", text: "Лампа с матовым стеклом" });
  request.project = { ...context, contextVersion: 3, facts, primaryJtbdId: binding.problem || "",
    candidates: [
      { id: "c0", binding, checks, formulation, manual, variants, factIndexes },
      { id: "c1", binding: { ...binding, offer: "offer-alternate" }, checks, formulation, manual, variants,
        factIndexes: factIndexes.map(i => facts[i].id === "offer" ? otherIndex : i) },
    ] };
  copyAnswer = { stages: simulatedAutomaticStages(request.project, makeCopyRows(), steps,
    (stage, candidates) => candidates[stage.id === "consider" ? 1 : 0]) };
  const before = copyCalls;
  const accepted = await invokeCopy(request);
  assert.equal(accepted.status, 200, accepted.payload.error);
  assert.equal(copyCalls, before + 1);
  assert.equal(accepted.payload.stages[1].sourceTrace.find(fact => fact.id === "offer").entityId, "offer-alternate");
  const provider = JSON.parse(copyPrompt.split("\n").at(-1));
  assert.equal(provider.candidates[0].primary, scope === "product");
  assert.equal(provider.sources.filter(fact => fact.id === "performance").length, 1);
  // Real Codex 01.12.2026 answered "question? answer" and skipped Gate 2 in one stage: the prompt states the checked format.
  for (const rule of ["ровно одно предложение", "«вопрос? ответ»", "каждого Gate 0–2", "хотя бы один source_id"])
    assert(copyPrompt.includes(rule), rule);
  const consider = copyAnswer.stages[1].variants[0], kept = consider.text;
  consider.text = "Нужно освободить выходной? Поручите нам генеральную уборку квартиры.";
  const twoSentences = await invokeCopy(request);
  assert.equal(twoSentences.status, 502);
  assert.match(twoSentences.payload.error, /служебный текст/);
  consider.text = kept;
  const invalid = structuredClone(request);
  invalid.project.facts.find(fact => fact.id === "performance").status = "hypothesis";
  assert.equal((await invokeCopy(invalid)).status, 422);
  copyAnswer.stages[0].source_ids.push("foreign-source");
  assert.equal((await invokeCopy(request)).status, 502);
  copyAnswer.stages[0].source_ids.pop();
  copyAnswer.stages[0].candidateId = "foreign-candidate";
  assert.equal((await invokeCopy(request)).status, 502);
}
console.log("PASS automatic source comparison, per-stage offer and exact receipt, one provider call and cross-scope response rejection");

class Cdp {
  constructor(url) {
    this.ws = new WebSocket(url);
    this.ready = new Promise((resolve, reject) => {
      this.ws.onopen = resolve;
      this.ws.onerror = reject;
    });
    this.id = 0;
    this.pending = new Map();
    this.ws.onmessage = event => {
      const message = JSON.parse(event.data);
      const task = this.pending.get(message.id);
      if (!task) return;
      clearTimeout(task.timer);
      this.pending.delete(message.id);
      if (message.error) task.reject(Error(message.error.message));
      else task.resolve(message.result);
    };
  }
  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      const id = ++this.id;
      const timer = setTimeout(() => { this.pending.delete(id); reject(Error("CDP timeout " + method + " " + (params.expression || "").slice(0,150))); }, 16000);
      this.pending.set(id, { resolve, reject, timer });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }
}

function fixture() {
  rememberAccessUnlocked();
  setAccessState(true);
  bootstrapAppOnce();
  scheduleCloudSync = () => {};
  scheduleProjectsCloudSync = () => {};
  const meta = { id: "message-synthetic-a", name: "Компания A", lifecycleStatus: "active", createdAt: "2026-01-01" };
  const sibling = { ...meta, id: "message-synthetic-b", name: "Компания B" };
  projects = [meta, sibling];
  activeProjectId = meta.id;
  state = createFreshWorkspace(meta);
  const siblingWorkspace = createFreshWorkspace(sibling);
  siblingWorkspace.project.catalogItemsV189.push({ id: "p1", name: "Другой продукт P1", continuum: "product" });
  if (!guruPersistStateFast({ workspace: siblingWorkspace, projectId: sibling.id, quiet: true }))
    throw Error("Could not persist second synthetic project");
  const products = ["p1", "p2"].map(id => ({ id, name: id.toUpperCase(), continuum: "product" }));
  state.project.catalogItemsV189.push(...products);
  guruV194Ui(state).selectedProductId = "p1";
  guruV194Ui(state).selectedCategoryId = "__uncategorized__";
  const marketing = state.gates.find(gate => gate.id === "gate-0").cards.find(isMegaMarketingCard);
  marketing.megaMarketing.channels = [{ channel: "Яндекс Директ", platform: "Яндекс Директ", type: "ЕПК" }];
  megaPlatformSetUrl("fixed", "home", "https://message.example.test/", state);
  const brand = guruV349ProjectBrandPurposeRecord(state, true);
  brand.value = "Брендовый факт";
  const position = guruV308ProjectPositioningRecord(state, true);
  position.value = "Позиционирование компании";
  const add = (id, field, value, details = {}) => {
    const row = { id: id + "-" + field, project_id: meta.id, scope: id === "company" ? "project" : "product",
      product_id: id === "company" ? "" : id, category_id: "", field, value, ...details };
    state.project.gate0ScopedValuesV194.push(row);
    return row;
  };
  add("company", "company_offer", "B", { offer: { rational: "Довод бренда", cta: "Посмотреть коллекцию" } });
  state.projectComparison ||= {};
  state.projectComparison.competitors = Array.from({ length: 160 }, (_, index) =>
    ({ id: 'synthetic-rival-' + index, domain: 'domain-' + index + '.example.test', name: 'Альтернатива ' + index }));
  const companyKeywords = guruCompanyKeywordFoundationRecordV351(state, true);
  companyKeywords.keywords = Array.from({ length: 125 }, (_, index) =>
    ({ id: 'synthetic-query-' + index, value: 'Проверочная фраза ' + index, status: 'confirmed' }));
  for (const product of products) {
    const id = product.id;
    add(id, "offers", id === "p1" ? "O1" : "O2", { offer: { rational: "Польза " + id, cta: "Узнать подробнее" } });
    add(id, "jtbd", "Задача " + id, { confirmation_status: "confirmed" });
    add(id, "usp", "Отличие " + id);
    add(id, "segments", "Сегмент " + id, { confirmation_status: "confirmed" });
    megaPlatformSetUrl("products", id, "https://message.example.test/" + id, state);
  }
  const unit = ensureUnitV130().items.find(item => item.product_id === "p1");
  if (!unit) throw Error("Missing owned Gate 1 fixture");
  unit.steps.ltv = { repeatType: "repeat", repeatPeriod: "12 месяцев", avgPurchases: "2", ltv: "900" };
  els.launcher.hidden = true;
  els.appShell.hidden = false;
  activeView = "gate";
  activeGateId = "gate-4";
  renderGate();
  saveProjects();
}

async function runBrowser() {
  const debug = "http://127.0.0.1:" + process.env.GURU_CHROME_DEBUG_PORT;
  const app = process.env.GURU_APP_URL;
  const info = await (await fetch(debug + "/json/version")).json();
  const browser = new Cdp(info.webSocketDebuggerUrl);
  const { browserContextId } = await browser.call("Target.createBrowserContext");
  let page;
  const evaluate = async expression => {
    const response = await page.call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (response.exceptionDetails) throw Error(response.exceptionDetails.exception?.description || response.exceptionDetails.text);
    return response.result.value;
  };
  const wait = async expression => {
    for (let index = 0; index < 180; index++) {
      if (await evaluate("Boolean(" + expression + ")").catch(() => false)) return;
      await new Promise(resolve => setTimeout(resolve, 80));
    }
    const diagnostic = await evaluate(`(() => {
      const field = document.querySelector('[data-uv130-field="ltv"]');
      return { gate: activeGateId, product: guruV194SelectedProduct(state)?.id, active: document.activeElement?.outerHTML?.slice(0,140),
        field: field?.outerHTML?.slice(0,180), visible: field?.checkVisibility(),
        disclosure: document.activeElement?.parentElement?.matches("details") ? document.activeElement.parentElement.open : null, units: document.querySelectorAll("[data-uv130-item-toggle]").length };
    })()`).catch(() => null);
    throw Error("Timeout " + expression + " " + JSON.stringify(diagnostic));
  };
  const click = async selector => evaluate(`(() => { const node = document.querySelector(${JSON.stringify(selector)});
    if (!node || node.disabled) throw Error('Control unavailable ' + ${JSON.stringify(selector)}); node.click(); return true })()`);
  const block = scope => '[data-g4-message-scope="' + scope + '"]';
  const action = (scope, name) => block(scope) + ' [data-g4-message-action="' + name + '"]';
  const record = (scope, productId = "") => `g4MessageRecord({scope:${JSON.stringify(scope)},productId:${JSON.stringify(productId)}})`;
  const changeProduct = async productId => {
    await evaluate(`(() => { const select = document.querySelector('[data-gate0-scope-product-select="gate4-launch"]');
      select.focus(); select.value = ${JSON.stringify(productId)}; select.dispatchEvent(new Event('change',{bubbles:true})); return true })()`);
    await wait(`document.querySelector('[data-g4-message-scope="product"]')?.dataset.productId === ${JSON.stringify(productId)}`);
  };
  const openDecision = async scope => {
    const logic = block(scope) + ' [data-g4-message-lazy="logic"]';
    await evaluate(`document.querySelector('${logic}').open=true; true`);
    const decision = block(scope) + ' details[data-ui-keeper-key$=":decision"]';
    await wait(`document.querySelector('${decision}')`);
    await evaluate(`document.querySelector('${decision}').open=true; true`);
  };
  const edit = async (scope, lines, existing = false) => {
    await openDecision(scope);
    await click(action(scope, existing ? "edit" : "seed"));
    await evaluate(`(() => {
      const form = document.querySelector(${JSON.stringify(block(scope) + " form")});
      ${JSON.stringify(lines)}.forEach(([text, source], i) => {
        form.elements['message'+i].value=text; form.elements['source'+i].value=source;
      });
      form.requestSubmit(); return true;
    })()`);
  };
  const approve = async scope => {
    await openDecision(scope);
    await click(action(scope, "approve"));
    assert.equal(await evaluate(`document.querySelector('${block(scope)} [data-g4-message-review]').checkValidity()`), false);
    await evaluate(`(() => {
      const form = document.querySelector('${block(scope)} [data-g4-message-review]');
      form.querySelectorAll('input[type=checkbox]').forEach(input => input.click());
      form.requestSubmit();
      return true;
    })()`);
  };
  const status = (scope, productId = "") => evaluate(`g4MessageStatus(g4MessageModel(${JSON.stringify(scope)},${productId ? "guruV194Product(" + JSON.stringify(productId) + ",state)" : "null"}))[1]`);
  try {
    const { targetId } = await browser.call("Target.createTarget", { browserContextId, url: "about:blank" });
    const target = (await (await fetch(debug + "/json")).json()).find(tab => tab.id === targetId);
    page = new Cdp(target.webSocketDebuggerUrl);
    await page.call("Page.enable");
    await page.call("Emulation.setFocusEmulationEnabled", { enabled: true });
    await page.call("Page.addScriptToEvaluateOnNewDocument", { source: `
      window.syntheticCompanyWorkflow = ${syntheticCompanyWorkflow.toString()};
      const browserFetch = fetch.bind(window);
      window.fetch = (input, init) => {
        const url = new URL(input?.url || input, location.href);
        if (url.origin !== location.origin || url.pathname.startsWith('/api') || url.pathname === '/__guru-gpt-fill')
          throw Error('Unexpected remote call in message smoke');
        return browserFetch(input, init);
      };
    ` });
    await page.call("Page.navigate", { url: app });
    await wait("document.readyState === 'complete' && typeof g4MessageModel === 'function'");
    await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
    await evaluate("(" + fixture.toString() + ")()");
    await wait("document.querySelectorAll('[data-g4-message-scope]').length === 2");
    if (process.env.GURU_MESSAGE_PENDING_BROWSER === "1") {
      const panel = (scope, id = "discover") => `#g4-${scope}-message-${id}`;
      const summary = (scope, id) => evaluate(`document.querySelector('${panel(scope, id)} [data-stage-published]').textContent`);
      const section = id => `[data-g4-product-plan-v1="p1"] [data-g4-smm-company-direction="${id}"]`;
      const planText = id => evaluate(`document.querySelector('${section(id)} [data-g4-smm-company-message]')?.textContent`);
      const choice = (scope, index) => panel(scope) + ` [data-stage-card="${index}"] [data-stage-select]`;
      await evaluate(`(() => {
        state.project.niche = "Настольное освещение";
        state.project.gate0ScopedValuesV194.find(row => row.id === 'p1-jtbd').offer_record_id = 'p1-offers';
        state.gate4Production ||= {};
        state.gate4Production.messagingV1 = {company:{approved:{lines:[],evidence:{},stageMessages:[
          { stage:"return", index:0, text:"Сохранённое сообщение удержания компании", source:"offer", messageRefV1:"legacy-company-return" }
        ]}},byProduct:{p2:{
          legacyPublishedStagesV1: [],
          stagesV8: { discover: { selected:0, automaticV3:true, variants:[{text:"Ранее выбранный вариант P2",source:"offer"}] } }
        }}};
        window.confirm = () => true;
        guruGptRequest = async body => ({ message_copy: 1, stages: (${simulatedAutomaticStages.toString()})(body.project,
          ${JSON.stringify(makeCopyRows())}, ${JSON.stringify(steps)}, (stage, candidates) => candidates[0]) });
        renderGate();
        return true;
      })()`);
      assert.equal(await evaluate("g4ProductStageMessageV1('p2','discover')"), "Ранее выбранный вариант P2");
      assert(await evaluate(`(() => {
        const old = {stage:"discover", index:0, text:"Ранее согласованный текст", source:"offer", messageRefV1:"old-approval-ref"};
        const saved = { approved:{stageMessages:[{...old, index:1, text:"Другой текст", messageRefV1:"new-ref"}]},
          stagesV8:{discover:{selected:0, variants:[g4MessageChoiceWithoutRef(old)]}},
          history:[{stageMessages:[old]}] };
        const active = g4MessageChoices(saved)[0];
        return active.messageRefV1 === "old-approval-ref" &&
          g4SmmIdeaMessageMatches({messageRefV1:old.messageRefV1}, active.text, active);
      })()`));
      await click(action("product", "generate"));
      await wait(`${record("product","p1")}?.generatedV1?.contextVersion === 3`);
      const texts = await evaluate(`Object.fromEntries(g4MessageDraftChoices(${record("product","p1")}).map(line => [line.stage, line.text]))`);
      for (const id of Object.keys(texts)) {
        const status = await summary("product", id);
        assert.match(status, /Итоговое сообщение выбрано/);
        assert(status.includes(texts[id]));
        assert.doesNotMatch(status, /согласованию|согласования/);
        assert.equal(await planText(id), texts[id]);
      }
      assert.equal(await evaluate("g4ProductStageMessageV1('p1','consider')"), texts.consider);
      const adMessages = await evaluate(`(() => {
        const key = "gate0:p1-jtbd";
        return [g4ProductSearchBasisV1("p1",{jtbdId:key},"").message,
          g4ProductAdMessageContextV1("p1","discover",key).line?.text];
      })()`);
      assert.deepEqual(adMessages, [texts.consider, texts.discover]);
      await click(section("discover") + " [data-g4-smm-format-row-v298] [data-g4-smm-company-topic]");
      await wait(`!document.querySelector('${section("discover")} [data-g4-smm-format-row-v298] [data-g4-smm-company-idea-add]').disabled`);
      const oldRef = await evaluate(`(() => {
        const line = g4MessageChoices(${record("product","p1")})[0];
        return g4MessageStageRef(g4MessageContext("product", guruV194Product("p1", state)), line);
      })()`);
      await click(panel("product") + ' [data-stage-go="1"]');
      await click(choice("product", 1));
      assert.equal(await planText("discover"), exampleCopy[1]);
      assert.equal(await evaluate("g4ProductStageMessageV1('p1','discover')"), exampleCopy[1]);
      assert.equal(await evaluate(`g4MessageByRef(${record("product","p1")}, ${JSON.stringify(oldRef)}).text`), texts.discover);
      await click(choice("product", 1));
      assert.equal(await planText("discover"), "Сообщение не выбрано");
      const manualCard = panel("company") + ' [data-stage-card="1"]';
      await click(manualCard + " [data-stage-edit]");
      await evaluate(`(() => {
        const form = document.querySelector('${panel("company")} [data-stage-form]');
        form.elements.message.value = "Ручной вариант сообщения компании";
        form.elements.source.value = "offer";
        form.requestSubmit();
        return true;
      })()`);
      assert.match(await summary("company"), /Сообщение не выбрано/);
      await click(choice("company", 1));
      assert.match(await summary("company"), /Итоговое сообщение выбрано.*Ручной вариант сообщения компании/s);
      assert.equal(await evaluate(`g4MessageChoices(${record("company")})[0].text`), "Ручной вариант сообщения компании");
      await edit("company", [["B","offer"], ["Суть бренда","brand"], ["Отличие бренда","difference"]]);
      await approve("company");
      assert.deepEqual(await evaluate(`${record("company")}.approved.stageMessages.map(line => [line.stage, line.text])`), [
        ["discover", "Ручной вариант сообщения компании"], ["return", "Сохранённое сообщение удержания компании"]
      ]);
      await click(choice("product", 1));
      assert.equal(await planText("discover"), exampleCopy[1]);
      // Regeneration proposes alternatives and preserves the active choice.
      await evaluate(`(() => {
        const row = state.project.gate0ScopedValuesV194.find(row => row.id === "p1-offers");
        row.value = "Обновлённое предложение настольного света";
        return true;
      })()`);
      await click(action("product","generate"));
      const generationPanel = `document.querySelector('${block("product")} [data-g4-message-generation]')`;
      await wait(`${generationPanel}?.textContent.includes("Варианты готовы.") || ${generationPanel}?.querySelector("[role=alert]")`);
      assert.match(await evaluate(`${generationPanel}.textContent`), /Варианты готовы\./);
      assert.equal(await evaluate("g4ProductStageMessageV1('p1','discover')"), exampleCopy[1]);
      assert(await evaluate("guruPersistStateFast({ workspace:state, projectId:activeProjectId, quiet:true })"));
      const origin = await evaluate("performance.timeOrigin");
      await page.call("Page.reload");
      await wait("performance.timeOrigin !== " + origin + " && document.readyState === 'complete' && typeof g4MessageModel === 'function'");
      await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
      await evaluate('rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); openProject("message-synthetic-a"); guruNavigateToGate("gate-4"); true');
      await wait(`document.querySelector('${section("discover")} [data-g4-smm-company-message]')?.textContent === ${JSON.stringify(exampleCopy[1])}`);
      assert.equal(await evaluate("g4ProductStageMessageV1('p2','discover')"), "Ранее выбранный вариант P2");
      assert.equal(await evaluate(`g4MessageByRef(${record("product","p1")}, ${JSON.stringify(oldRef)}).text`), texts.discover);
      console.log("PASS selected messages apply immediately: prior and new, both scopes, plan/Search/RSYA, switch, history, regenerate and reload");
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    if (process.env.GURU_STRATEGIC_SYNC_BROWSER === "1") {
      const foundation = '[data-guru-strategic-foundation][data-product-id="p1"]';
      const strategy = block("product") + ' [data-g4-message-lazy="strategy"]';
      const select = block("product") + " [data-g4-message-binding]";
      const rows = selector => evaluate(`Array.from(document.querySelector(${JSON.stringify(selector)})?.querySelectorAll('[data-guru-strategic-step]') || [],
        step => [step.dataset.guruStrategicStep, step.textContent.replace("JTBD · Продукт/Услуга", "JTBD").replace(/\\s+/g," ").trim()])`);
      await evaluate(`(() => {
        const store = state.project.gate0ScopedValuesV194;
        store.push(
          { id:"p1-segment-alt", project_id:activeProjectId, scope:"product", product_id:"p1", field:"segments",
            value:"Второй сегмент P1", confirmation_status:"confirmed" },
          { id:"p1-jtbd-alt", project_id:activeProjectId, scope:"product", product_id:"p1", field:"jtbd",
            value:"Дополнительная задача P1", confirmation_status:"confirmed" },
          { id:"company-segment-shared", project_id:activeProjectId, scope:"project", product_id:"", field:"segments",
            value:"Общий сегмент компании", confirmation_status:"confirmed" }
        );
        guruProductAudienceSelectionWriteV1(guruV194Product("p1", state),
          { mode:"selected", segmentIds:["company-segment-shared"], refinements:{"company-segment-shared":"Уточнение для P1"} });
        guruProductAudienceSelectionWriteV1(guruV194Product("p2", state), { mode:"selected", segmentIds:[] });
        guruInvalidateGateViewCache();
        guruNavigateToGate("gate-1"); return true;
      })()`);
      await wait(`document.querySelector(${JSON.stringify(foundation)})`);
      const analytics = await rows(foundation);
      assert.equal(analytics.length, 9);
      assert.match(analytics.find(([key]) => key === "segment")[1], /Общий сегмент компании.*Уточнение для P1.*Второй сегмент P1/s);
      assert.match(analytics.find(([key]) => key === "offer")[1], /O1.*Узнать подробнее/);
      await evaluate('guruInvalidateGateViewCache(); guruNavigateToGate("gate-4"); true');
      await wait(`document.querySelector(${JSON.stringify(block("product"))})`);
      await openDecision("product");
      await click(strategy + " > summary");
      await wait(`document.querySelector(${JSON.stringify(strategy + " [data-loaded]")})`);
      assert.equal(await evaluate(`g4MessageModel("product", guruV194Product("p1", state)).binding || null`), null);
      assert.equal(await evaluate(`document.querySelector(${JSON.stringify(action("product", "generate"))}).disabled`), false);
      assert.deepEqual(await rows(strategy), analytics, "Gate 3 must display the same nine steps before advice is requested");
      assert.equal(await evaluate(`Boolean(document.querySelector(${JSON.stringify(select)}))`), false);
      assert.match(await evaluate(`g4RsyaInterestsPromptInnerHtmlV462("p1", { id:"legacy", product_id:"p1", jtbdId:"primary:p1" })`), /Сверьте привязку группы к JTBD и офферу/);
      await evaluate(`(() => {
        state.project.gate0ScopedValuesV194.find(row => row.id === "p1-offers").value = "Уточнённый оффер P1";
        guruStrategicFoundationRefreshV245("p1");
        return true;
      })()`);
      assert.match((await rows(strategy)).find(([key]) => key === "offer")[1], /Уточнённый оффер P1/);
      await click(strategy + ' [data-guru-strategic-step="offer"] [data-g4-jump-target]');
      await wait(`activeGateId === "gate-0" && document.activeElement?.closest('[data-gate0-scope-record="p1-offers"]')`);
      await evaluate(`(() => {
        const input = document.querySelector('[data-gate0-scope-record="p1-offers"][data-gate0-scope-record-field="offer_unified"]');
        input.value = "Оффер P1 после правки у источника";
        input.dispatchEvent(new Event("input", { bubbles:true }));
        guruNavigateToGate("gate-4");
        return true;
      })()`);
      await wait(`document.querySelector(${JSON.stringify(block("product"))})`);
      await openDecision("product");
      await evaluate(`document.querySelector(${JSON.stringify(strategy)}).open = true; true`);
      await wait(`document.querySelector(${JSON.stringify(strategy + " [data-guru-strategic-step=offer]")})?.textContent.includes("Оффер P1 после правки у источника")`);
      await changeProduct("p2");
      await openDecision("product");
      await evaluate(`document.querySelector(${JSON.stringify(strategy)}).open = true; true`);
      await wait(`document.querySelector(${JSON.stringify(strategy + ' [data-product-id="p2"]')})`);
      assert.match((await rows(strategy)).find(([key]) => key === "offer")[1], /O2/);
      assert(!(await rows(strategy)).flat().join(" ").includes("Уточнённый оффер P1"));
      await changeProduct("p1");
      assert(await evaluate("guruPersistStateFast({ workspace:state, projectId:activeProjectId, quiet:true })"));
      await evaluate("showLauncher(); true");
      const timeOrigin = await evaluate("performance.timeOrigin");
      await page.call("Page.reload");
      await wait("performance.timeOrigin !== " + timeOrigin + " && document.readyState === 'complete' && typeof g4MessageModel === 'function'");
      await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
      await evaluate('rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); openProject("message-synthetic-a"); guruNavigateToGate("gate-4"); true');
      await wait(`document.querySelector(${JSON.stringify(block("product"))})?.dataset.productId === "p1"`);
      await openDecision("product");
      await evaluate(`document.querySelector(${JSON.stringify(strategy)}).open = true; true`);
      await wait(`document.querySelector(${JSON.stringify(strategy + " [data-guru-strategic-step]")})`);
      assert.match((await rows(strategy)).find(([key]) => key === "offer")[1], /Оффер P1 после правки у источника/);
      assert.equal(await evaluate('Boolean(g4MessageRecord({scope:"product",productId:"p1"})?.sourceChoiceV1)'), false);
      console.log("PASS equal live product foundation, multiple choices, source link, scoped update and persistence");
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    if (process.env.GURU_MESSAGE_REORG_BROWSER === "1") {
      const expectedOrder = ["Стратегическая основа", "Исходные данные и источники", "Смысловая основа и согласование",
        "Сверка с 10 вопросами маркетинга", "Методологическая основа"];
      const expectedQuestions = ["Кому?", "Зачем клиенту?", "Что ищет?", "Чего хотим добиться?", "Что предлагаем?",
        "Почему поверят?", "Как сказать?", "Что должен сделать клиент?"];
      const html = selector => `document.querySelector(${JSON.stringify(selector)})`;
      const stage = (scope, key) => `${block(scope)} [data-g4-message-stage="${key}"]`;
      const plan = (scope, key) => `[data-gate-scope="${scope}"] [data-g4-smm-company-direction="${key}"]`;
      const expected = (scope, key, text) => wait(`[...${html(plan(scope, key))}.querySelectorAll('[data-g4-smm-company-message],[data-g4-promotion-message]')].every(node => node.textContent === ${JSON.stringify(text)})`);
      const productMessage = html(block("product"));
      const productHeader = block("product") + " > summary";
      const expanded = () => evaluate(`${productMessage}.open`);
      const collapsedPreference = `guruDisclosureOpenStateV512()[guruDisclosureKeyV512(${productMessage})] === false`;
      const collapseProduct = async () => {
        await click(productHeader);
        await wait(`!${productMessage}.open && ${collapsedPreference}`);
      };
      assert.equal(await expanded(), true);
      await collapseProduct();
      assert.equal(await evaluate(`${productMessage}.querySelector('.g4-message-body').checkVisibility()`), false);
      assert.equal(await evaluate(`${html(block("company"))}.open`), true);
      await changeProduct("p2");
      assert.equal(await expanded(), true);
      await changeProduct("p1");
      assert.equal(await expanded(), false);
      assert.equal(await evaluate(`${html(productHeader)}.focus(); document.activeElement === ${html(productHeader)}`), true);
      await page.call("Input.dispatchKeyEvent", { type: "keyDown", key: " ", code: "Space", text: " ", windowsVirtualKeyCode: 32 });
      await page.call("Input.dispatchKeyEvent", { type: "keyUp", key: " ", code: "Space", windowsVirtualKeyCode: 32 });
      await wait(`${productMessage}.open && ${productMessage}.querySelector('.g4-message-body').checkVisibility()`);
      await collapseProduct();
      assert.equal(await evaluate(`(() => {
        const item = nowGuideGate4Items().find(row => row.kind === 'gate4-message' && row.scope === 'product');
        if (item?.productId !== 'p1' || item.selector !== ${JSON.stringify(productHeader)}) return false;
        nowGuideReveal34({ ...item, gateId: 'gate-4' });
        return ${productMessage}.open;
      })()`), true);
      await collapseProduct();
      const productPlan = html('[data-g4-platform-scope-v1="product"][data-g4-platform-v1="smm"]');
      const stageLink = plan("product", "discover") + " > [data-g4-smm-company-stage-link]";
      await evaluate(`${productPlan}.open = true; true`);
      await wait(`${html(stageLink)}.checkVisibility()`);
      await click(stageLink);
      await wait(`${productMessage}.open && document.activeElement?.id === 'g4-product-message-discover'`);

      const variant = async (scope, key, text, select = true, slot = 0) => {
        const panel = stage(scope, key);
        const card = panel + ` [data-stage-card="${slot}"]`;
        await click(panel + ` [data-stage-go="${slot}"]`);
        await click(card + " [data-stage-edit]");
        await evaluate(`(() => {
          const form = ${html(panel + " [data-stage-form]")};
          form.elements.message.value = ${JSON.stringify(text)};
          form.elements.source.value = "offer";
          form.requestSubmit(); return true;
        })()`);
        if (select) await click(card + " [data-stage-select]");
      };
      for (const scope of ["company", "product"]) {
        await openDecision(scope);
        const logic = block(scope) + ' [data-g4-message-lazy="logic"]';
        assert.deepEqual(await evaluate(`[...${html(logic)}.querySelectorAll(':scope > div > details > summary')].map(node=>node.querySelector('span')?.textContent || node.textContent)`), expectedOrder);
        assert.deepEqual(await evaluate(`[...${html(logic)}.querySelectorAll('.g4-message-rail > li > p:first-child > strong')].map(node=>node.textContent)`), expectedQuestions);
        const strategy = logic + ' [data-g4-message-lazy="strategy"]';
        await click(strategy + " > summary");
        const offerSelector = scope === "company" ? '[data-source-fact="offer"]' : '[data-guru-strategic-step="offer"]';
        await wait(`${html(strategy)}.querySelector(${JSON.stringify(offerSelector)})`);
        assert.match(await evaluate(`${html(strategy)}.querySelector(${JSON.stringify(offerSelector)}).textContent`),
          scope === "company" ? /Оффер компании.*B/s : /Оффер \+ CTA.*O1/s);
        const positioning = scope === "company" ? '[data-source-fact="difference"] [data-g4-message-source]' :
          '[data-guru-strategic-step="positioning"] [data-g4-jump-target]';
        assert.equal(await evaluate(`JSON.parse(${html(strategy)}.querySelector(${JSON.stringify(positioning)}).getAttribute("data-g4-message-source") ||
          ${html(strategy)}.querySelector(${JSON.stringify(positioning)}).getAttribute("data-g4-jump-target")).gateId`), "gate-0");
        const review = logic + ' [data-g4-message-lazy="review"]';
        await click(review + " > summary");
        await wait(`${html(review)}.querySelectorAll('[data-g4-message-lazy^="criterion:"]').length === 10`);
        assert.equal(await evaluate(`${html(logic)}.closest('.g4-message-v8-section').nextElementSibling.getAttribute('aria-label')`), "Итоговое сообщение");
      }
      const sourceButton = block("company") + ' [data-source-fact="difference"] button';
      await click(sourceButton);
      await wait("activeGateId === 'gate-0' && document.activeElement?.matches('[data-gate0-company-positioning-field]')");
      await evaluate("guruNavigateToGate('gate-4'); true");
      await wait(`${html(block("company"))} && ${html(block("product"))}`);
      assert.equal(await evaluate(`nowGuideGate4Items().filter(row => row.kind === 'gate4-message').every(row => Boolean(document.querySelector(row.selector)))`), true);

      const first = { discover: "Коллекция для вашего дома", consider: "Сравните предметы для дома", return: "Найдите повод вернуться" };
      for (const [key, text] of Object.entries(first)) {
        await variant("company", key, text);
        await expected("company", key, text);
      }
      await edit("company", [["B", "offer"], ["Суть бренда", "brand"], ["Отличие бренда", "difference"]]);
      await approve("company");
      assert.equal(await status("company"), "Согласовано");
      for (const [key, text] of Object.entries(first)) await expected("company", key, text);
      const captureLayout = async (selector, label) => {
        if (!process.env.GURU_MESSAGE_CAPTURE) return;
        await evaluate(`${html(selector)}.scrollIntoView({ block: "start", behavior: "instant" }); true`);
        const shot = await page.call("Page.captureScreenshot", { format: "png" });
        writeFileSync(process.env.GURU_MESSAGE_CAPTURE + "-" + label + ".png", Buffer.from(shot.data, "base64"));
      };
      for (const width of [1440, 420]) {
        await page.call("Emulation.setDeviceMetricsOverride", { width, height: 920, deviceScaleFactor: 1, mobile: false });
        for (const scope of ["company", "product"]) {
          await openDecision(scope);
          const sources = block(scope) + ' [data-g4-message-lazy="sources"]';
          await evaluate(`${html(sources)}.open = true; true`);
          await wait(`${html(sources)}.querySelector('[data-source-fact]')`);
          const layout = await evaluate(`(() => {
            const root = ${html(block(scope))};
            const sources = ${html(sources)};
            const final = root.querySelector('.g4-message-final-heading h3');
            const stage = root.querySelector('[data-g4-message-stage="discover"]');
            const active = stage.querySelector('[data-stage-card][aria-hidden="false"]');
            const flow = stage.querySelector('[data-stage-flow]');
            const inside = (parent, child) => {
              const outer = parent.getBoundingClientRect();
              const inner = child.getBoundingClientRect();
              return inner.width > 0 && inner.left >= outer.left - 1 && inner.right <= outer.right + 1;
            };
            const textSize = node => parseFloat(getComputedStyle(node).fontSize);
            const first = sources.querySelector('[data-source-fact]');
            const navButton = stage.querySelector('[data-stage-move="1"]');
            const sourceTitle = first.querySelector('.g4-message-source-head strong');
            const disclosure = sources.querySelector(':scope > summary');
            return {
              hierarchy: textSize(final) > textSize(stage.querySelector('h4')) &&
                textSize(active.querySelector('[data-stage-text]')) > textSize(active.querySelector('[data-stage-card-status]')),
              sourceReadable: textSize(sourceTitle) >= 14 && textSize(first.querySelector('.g4-message-source-value')) >= 13,
              withinWidth: [sources, first, final, stage, flow].every(node => inside(root, node)) && inside(flow, active) &&
                first.scrollWidth <= first.clientWidth + 1 && disclosure.scrollWidth <= disclosure.clientWidth + 1,
              touchControls: disclosure.getBoundingClientRect().height >= 44 &&
                navButton.getBoundingClientRect().height >= ${width === 420 ? 44 : 36} &&
                active.querySelector('[data-stage-edit]').getBoundingClientRect().height >= ${width === 420 ? 44 : 32},
              sourceAlignment: ${width === 420}
                ? sourceTitle.getBoundingClientRect().bottom <= first.querySelector('.g4-message-source-status').getBoundingClientRect().top + 1
                : sourceTitle.getBoundingClientRect().right <= first.querySelector('.g4-message-source-status').getBoundingClientRect().left + 1,
              cue: getComputedStyle(disclosure, '::after').transform !== 'none',
              picked: !active.hasAttribute('data-picked') || getComputedStyle(active).borderColor !==
                getComputedStyle(stage.querySelector('[data-stage-card][aria-hidden="true"]')).borderColor
            };
          })()`);
          assert.deepEqual(layout, { hierarchy: true, sourceReadable: true, withinWidth: true, touchControls: true, sourceAlignment: true, cue: true, picked: true },
            `Visual hierarchy and containment: ${scope}, ${width} px`);
          await captureLayout(sources, `${scope}-sources-${width}`);
          await captureLayout(block(scope) + ' .g4-message-final-heading', `${scope}-message-${width}`);
          await evaluate(`${html(sources)}.open = false; true`);
        }
      }
      await page.call("Emulation.setDeviceMetricsOverride", { width: 1440, height: 920, deviceScaleFactor: 1, mobile: false });
      console.log("PASS visual hierarchy, source readability and responsive controls at 1440 and 420 px in both scopes");
      const projectRef = await evaluate(`${record("company")}.approved.stageMessages[1].messageRefV1`);
      assert.match(projectRef, /message-synthetic-a.*company.*consider/);
      const search = plan("company", "consider") + ' [data-g4-promotion-row="paidSearch"]';
      if (await evaluate(`Boolean(${html(search + " [data-g4-promotion-topic]")})`)) {
        await click(search + " [data-g4-promotion-topic]");
        await click(search + " [data-g4-promotion-plan]");
        assert.equal(await evaluate("state.gate4SmmContentV299.ideas.find(row=>row.promotionRowId==='paidSearch').messageRefV1"), projectRef);
      } else throw Error("Missing required search promotion row");
      const paidTool = '[data-g4-promotion-tools="paidSearch"]';
      if (await evaluate(`Boolean(${html(paidTool + " [data-g4-promotion-paid-setup]")})`))
        await click(paidTool + " [data-g4-promotion-paid-setup]");
      await click(paidTool + " [data-g4cs-add-group]");
      const companyPrompt = paidTool + " [data-g4cs-prompt]";
      assert.match(await evaluate(`${html(companyPrompt)}.value`), /Сравните предметы для дома/);
      const historyBefore = await evaluate(record("company") + ".approved");
      await variant("company", "consider", "Уточнённый вариант выбора", true, 1);
      await expected("company", "consider", "Уточнённый вариант выбора");
      assert.deepEqual(await evaluate(record("company") + ".approved"), historyBefore);
      await approve("company");
      await expected("company", "consider", "Уточнённый вариант выбора");
      assert.match(await evaluate(`${html(companyPrompt)}.value`), /Сравните предметы для дома/);
      assert.match(await evaluate(`${html(paidTool + " [data-g4-promotion-context]")}.textContent`), /Сообщение этой идеи.*Сравните предметы для дома/s);
      assert.deepEqual(await evaluate(record("company") + ".history[0]"), historyBefore);
      assert.equal(await evaluate("state.gate4SmmContentV299.ideas.find(row=>row.promotionRowId==='paidSearch').messageTextV1"), first.consider);
      await click(stage("company", "consider") + ' [data-stage-card="1"] [data-stage-select]');
      await expected("company", "consider", "Сообщение не выбрано");
      await approve("company");
      await expected("company", "consider", "Сообщение не выбрано");
      assert.deepEqual(await evaluate(`${record("company")}.approved.stageMessages.map(line=>line.stage)`), ["discover","return"]);
      await click(stage("company", "consider") + ' [data-stage-go="0"]');
      await click(stage("company", "consider") + ' [data-stage-card="0"] [data-stage-select]');
      await approve("company");
      assert.equal(await evaluate(`${record("company")}.approved.stageMessages[1].messageRefV1`), projectRef);
      await click(stage("company", "consider") + ' [data-stage-card="0"] [data-stage-select]');
      await approve("company");

      await variant("product", "consider", "Итог для первого продукта");
      await variant("product", "discover", "Итог знакомства с первым продуктом");
      await expected("product", "consider", "Итог для первого продукта");
      await edit("product", [["O1", "offer"], ["Задача P1", "problem"], ["УТП P1", "usp"]]);
      await approve("product");
      await expected("product", "consider", "Итог для первого продукта");
      assert.equal(await evaluate("g4ProductStageMessageV1('p1','consider')"), "Итог для первого продукта");
      assert.equal(await evaluate("g4ProductStageMessageV1('p2','consider')"), "");
      assert.match(await evaluate("g4sbV398AdPrompt('p1', { jtbdId:'primary:p1', messageJtbdRecordIdV1:'p1-jtbd' }, 'Задача P1')"), /Итог для первого продукта/);
      assert.equal(await evaluate("g4ProductStageMessageV1('p1','discover')"), "Итог знакомства с первым продуктом");
      await evaluate(`g4MessageWrite(g4MessageContext("product",guruV194Product("p2",state)), {
        stagesV8: { discover: { selected:0, variants:[{text:"Исторический выбор P2",source:"offer"}] } }
      }); true`);
      await changeProduct("p2");
      await expected("product", "discover", "Исторический выбор P2");
      await variant("product", "discover", "Уточнённый текст P2", false);
      await expected("product", "discover", "Уточнённый текст P2");
      const staleSources = await evaluate(`(() => {
        guruV194ExactRecords("offers","product",guruV194Product("p1",state),state)[0].value="Обновлённый оффер P1";
        return [g4MessageStatus(g4MessageModel('product',guruV194Product("p1",state)))[1],
          g4MessageChoices(${record("product","p1")}).find(line => line.stage === "consider").text, g4MessageStatus(g4MessageModel('company',null))[1]];
      })()`);
      assert.deepEqual(staleSources, ["Требует пересмотра","Итог для первого продукта","Согласовано"]);
      await collapseProduct();
      assert.equal(await evaluate("guruPersistStateFast({ workspace:state, projectId:activeProjectId, quiet:true })"), true);
      await evaluate("showLauncher(); true");
      const timeOrigin = await evaluate("performance.timeOrigin");
      await page.call("Page.reload");
      await wait("performance.timeOrigin !== " + timeOrigin + " && document.readyState === 'complete' && typeof g4MessageModel === 'function'");
      await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
      await evaluate("rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); true");
      await evaluate("openProject('message-synthetic-b'); guruNavigateToGate('gate-4'); true");
      assert.equal(await evaluate(record("product","p1") + " || null"), null);
      await evaluate("openProject('message-synthetic-a'); guruNavigateToGate('gate-4'); true");
      await wait(`${record("company")}?.approved?.stageMessages?.length === 2`);
      await changeProduct("p2");
      assert.equal(await expanded(), false);
      await click(productHeader);
      await wait(`${productMessage}.open`);
      console.log("PASS product message header toggle, keyboard, Navigator, plan link and scoped disclosure preference after reload");
      assert.equal(await evaluate("g4ProductStageMessageV1('p1','consider')"), "Итог для первого продукта");
      assert.equal(await evaluate(`g4MessageChoices(${record("product","p2")})[0].text`), "Уточнённый текст P2");
      assert.deepEqual(await evaluate(record("company") + ".history[0]"), historyBefore);
      console.log("PASS both hierarchies, 8 and 10 questions, scoped sources, staged publication, search, revisions, deselection, legacy, isolation and reload");

      await changeProduct("p1");
      await evaluate(`(() => {
        const rows = state.project.gate0ScopedValuesV194;
        state.project.niche = "Настольное освещение";
        state.project.description = "Свет для дома";
        state.project.geography = "Россия";
        rows.find(row => row.id === 'p1-jtbd').offer_record_id = 'p1-offers';
        rows.push(
          { id:'p1-offer-alt', scope:'product', field:'offers', value:'Лампа с матовым стеклом',
            product_id:'p1', project_id:activeProjectId, offer:{rational:'Мягкий свет',cta:'Посмотреть лампу'} },
          { id:'p1-jtbd-alt', scope:'product', field:'jtbd', value:'Читать без верхнего света',
            product_id:'p1', project_id:activeProjectId, offer_record_id:'p1-offer-alt', confirmation_status:'confirmed' },
          { id:'company-offer-alternate', scope:'project', field:'company_offer', value:'Настольный свет для дома',
            product_id:'', project_id:activeProjectId, offer:{rational:'Освещает рабочее место',cta:'Выбрать свет'} }
        );
        const report = state.gate5 ||= gate5BlankState();
        report.campaignRegistry.push({id:"message-fact-campaign", name:"Тестовый отчёт", product_id:"p1", platform:"Яндекс Директ"});
        report.periodSnapshots.push({id:"message-fact", campaignId:"message-fact-campaign", impressions:120, clicks:4, conversions:1,
          reportType:"perf", periodStart:"2026-01-01", periodEnd:"2026-01-02",
          evaluation:{confirmed:true, scope:"product", productId:"p1", tool:"yandex_direct", conversionDefinition:"Покупки"}});
        window.confirm = () => true;
        window.capturedMessages = [];
        guruGptRequest = async body => {
          if (body.domain !== 'message_copy') throw Error('Unexpected request in message source smoke');
          window.capturedMessages.push(body);
          if (window.holdMessageResponse) await new Promise(resolve => { window.releaseMessageResponse = resolve; });
          const stages = (${simulatedAutomaticStages.toString()})(body.project, ${JSON.stringify(makeCopyRows())}, ${JSON.stringify(steps)},
            (stage, candidates) => candidates.find(candidate => candidate.binding.offer === 'p1-offer-alt' && stage.id === "discover") ||
              candidates.find(candidate => candidate.binding.offer === 'p1-offers' && candidate.binding.problem === 'p1-jtbd') ||
              candidates.find(candidate => candidate.binding.offer === 'company-offer-alternate' && stage.id === "return") || candidates[0]);
          return { message_copy:1, stages };
        };
        renderGate();
        return true;
      })()`);
      assert.equal(await evaluate(`Boolean(${html(block("product") + " [data-g4-message-binding]")})`), false);
      assert.equal(await evaluate(`${html(action("product","generate"))}.disabled`), false);
      await click(action("company","generate"));
      await wait(`${record("company")}?.generatedV1?.contextVersion === 3`);
      await evaluate("window.holdMessageResponse=true; true");
      await click(action("product","generate"));
      await wait("typeof window.releaseMessageResponse === 'function'");
      const editingCard = stage("product", "consider") + " [data-stage-card='0'] [data-stage-edit]";
      await click(stage("product", "consider") + ' [data-stage-go="0"]');
      await click(editingCard);
      const pendingText = block("product") + " [data-stage-form] textarea";
      await evaluate(`${html(pendingText)}.value="Несохранённая правка остаётся в редакторе"; window.releaseMessageResponse(); true`);
      await wait("capturedMessages.length === 2");
      await wait(`${record("company")}?.generatedV1?.contextVersion === 3 && ${record("product","p1")}?.generatedV1?.contextVersion === 3`);
      assert.equal(await evaluate(`${html(pendingText)}.value`), "Несохранённая правка остаётся в редакторе");
      await click(block("product") + " [data-stage-cancel]");
      const captured = await evaluate("capturedMessages");
      assert(captured[0].project.candidates.some(row => row.binding.offer === "company-company_offer"));
      assert(captured[0].project.candidates.some(row => row.binding.offer === "company-offer-alternate"));
      assert.equal(captured[0].project.facts.find(fact => fact.id === "companyProfile").text,
        "Настольное освещение · Свет для дома · Россия");
      assert(await evaluate(`(() => {
        const model = g4MessageModel("company", null);
        const fact = model.facts.companyProfile;
        return g4MessageAuditVersion({ companyProfile: {...fact, target:null} }, ["companyProfile"]) ===
          g4MessageAuditVersion(model.facts, ["companyProfile"]);
      })()`));
      assert.equal(await evaluate(`${record("company")}.generatedV1.stages.return[0].sourceBindingV1.offerId`), "company-offer-alternate");
      assert(captured[1].project.facts.some(row => row.id === "performance" && row.entityId === "message-fact" && row.use === "context"));
      assert(!captured[0].project.facts.some(row => row.id === "performance"));
      assert.deepEqual(await evaluate(`(() => {
        const base = {kind:"fact", id:"message-fact", campaignId:"message-fact-campaign", projectId:activeProjectId};
        return [g4MessageReportSource({...base, productId:"p1"})?.record.id,
          g4MessageReportSource({...base, productId:""}), g4MessageReportSource({...base, productId:"p2"})];
      })()`), ["message-fact", null, null]);
      const actualLink = stage("product", "consider") + " [data-stage-published] [data-g4-message-source]";
      assert(await evaluate(`Array.from(document.querySelectorAll(${JSON.stringify(actualLink)})).some(button =>
        JSON.parse(button.dataset.g4MessageSource).reportRef?.id === "message-fact")`));
      assert(captured[1].project.candidates.some(row => row.binding.offer === "p1-offer-alt" && row.binding.problem === "p1-jtbd-alt"));
      assert(captured[1].project.candidates.some(row => row.binding.offer === "p1-offers" && row.binding.problem === "p1-jtbd"));
      assert.equal(captured[1].project.primaryJtbdId, "p1-jtbd");
      assert(!captured[1].project.facts.some(row => row.productId === "p2"));
      assert(!captured[0].project.facts.some(row => row.productId));
      assert.equal(await evaluate(`g4MessageChoices(${record("product","p1")}).find(line => line.stage === "consider").text`), "Итог для первого продукта");
      assert.match(await evaluate(`${html('#g4-product-message-discover [data-stage-published]')}.textContent`), /Почему выбрана связка.*Подходит задаче этапа/s);
      assert(await evaluate(`Array.from(${html('#g4-product-message-discover [data-stage-published]')}.querySelectorAll('[data-g4-message-source]')).some(button => JSON.parse(button.dataset.g4MessageSource).recordId === "p1-offer-alt")`));
      await click(action("product","generate"));
      await wait(`${html(block("product") + " [data-g4-message-generation]")}.textContent.includes("Используются сохранённые рекомендации")`);
      assert.equal(await evaluate("capturedMessages.length"), 2);
      await evaluate(`(() => {
        const record = ${record("company")};
        const line = record.generatedV1.stages.return[0];
        const targets = record.copyRequestsV1[line.copyRequestRefV1].targets;
        targets.companyProfile = null;
        renderGate();
        return true;
      })()`);
      assert(await evaluate(`(() => {
        const panel = document.querySelector('#g4-company-message-return [data-stage-published]');
        const link = Array.from(panel.querySelectorAll("[data-g4-message-source]")).find(button =>
          JSON.parse(button.dataset.g4MessageSource).kind === "passport-company");
        if (!link) return false;
        link.closest("details").open = true;
        link.click();
        return true;
      })()`));
      await wait("activeView === 'project' && document.activeElement?.dataset.passportField === 'niche'");
      await evaluate("guruNavigateToGate('gate-4'); true");
      await wait(`${html(block("product"))}?.dataset.productId === 'p1'`);
      await click('#g4-product-message-consider [data-stage-published] [data-g4-message-source]:first-of-type');
      await wait("activeGateId === 'gate-0' && document.activeElement?.closest('[data-gate0-scope-record=p1-jtbd]')");
      await evaluate("guruNavigateToGate('gate-4'); true");
      await wait(`${html(block("product"))}?.dataset.productId === 'p1'`);
      const unselect = async key => {
        const panel = stage("product", key);
        await click(panel + ' [data-stage-go="0"]');
        await click(panel + ' [data-stage-card="0"] [data-stage-select]');
      };
      await unselect("consider");
      await unselect("discover");
      const discover = stage("product", "discover");
      await click(discover + ' [data-stage-go="1"]');
      await click(discover + ' [data-stage-card="1"] [data-stage-select]');
      await edit("product", [["Лампа с матовым стеклом","offer"], ["Читать без верхнего света","problem"], ["УТП P1","usp"]], true);
      await approve("product");
      await expected("product", "discover", exampleCopy[1]);
      const alternate = await evaluate(`${record("product","p1")}.approved.stageMessages.find(line => line.stage === 'discover')`);
      assert.equal(alternate.sourceBindingV1.offerId, "p1-offer-alt");
      assert.equal(alternate.sourceBindingV1.jtbdId, "p1-jtbd-alt");
      assert(alternate.copyRequestRefV1);
      assert.deepEqual(await evaluate(`(() => {
        const group = key => ({id:'isolated-test-group',product_id:'p1',jtbdId:key});
        const other = g4RsyaGroupFoundationV455('p1', group('primary:p1'));
        const matched = g4RsyaGroupFoundationV455('p1', group('gate0:p1-jtbd-alt'));
        const prompt = g4RsyaAdPromptDataV451('p1', group('gate0:p1-jtbd-alt'));
        return [other.finalMessage, matched.finalMessage, matched.offer, matched.segment, matched.jtbd, prompt.ready, prompt.prompt.includes(matched.finalMessage),
          Boolean(other.offer && other.segment && other.jtbd), g4RsyaAdPromptDataV451('p1', group('primary:p1')).ready];
      })()`), ["", exampleCopy[1], "Лампа с матовым стеклом", "Сегмент p1", "Читать без верхнего света", true, true, true, false]);
      await evaluate(`(() => {
        const d = ensureGate4RsyaV289('p1');
        d.jtbdSchemaV459 = 1;
        const group = g4RsyaBlankGroupV289({id:'message-legacy-rsya',product_id:'p1',jtbdId:'primary:p1',isFixed:true});
        d.groups.push(group);
        const host = document.createElement('div');
        host.id = 'message-source-test-rsya';
        host.innerHTML = g4RsyaFoundationHtmlV455('p1',group);
        document.body.append(host);
        return true;
      })()`);
      await click("#message-source-test-rsya [data-g4rsya-confirm-jtbd]");
      assert.deepEqual(await evaluate(`(() => {
        const { group } = g4RsyaFindV289('p1','message-legacy-rsya');
        document.getElementById('message-source-test-rsya')?.remove();
        return [group.messageJtbdRecordIdV1, group.isFixed, g4RsyaInterestsPromptDataV462('p1',group).ready];
      })()`), ["p1-jtbd", true, true]);
      const stale = await evaluate(`(() => {
        const r = ${record("product","p1")};
        const line = r.approved.stageMessages.find(item => item.messageRefV1 === ${JSON.stringify(alternate.messageRefV1)});
        const product = guruV194Product("p1", state);
        const row = state.project.gate0ScopedValuesV194.find(item => item.id === "p1-offers");
        row.value = "Повторная правка несвязанного оффера";
        const unaffected = !g4MessageLineStale(line, g4MessageModel("product", product));
        state.project.gate0ScopedValuesV194.find(item => item.id === "p1-jtbd").archived_at = "2026-01-01";
        const legacy = g4ProductAdMessageContextV1('p1','discover','primary:p1');
        const fixed = g4ProductAdMessageContextV1('p1','discover','primary:p1',state,'p1-jtbd');
        state.project.gate0ScopedValuesV194.find(item => item.id === "p1-jtbd-alt").archived_at = "2026-01-01";
        return [unaffected, g4MessageLineStale(line, g4MessageModel("product", product)), line.text, legacy.requiresReview, fixed.requiresReview];
      })()`);
      assert.deepEqual(stale, [true, true, exampleCopy[1], true, true]);
      await evaluate(`(() => {
        window.holdMessageResponse = false;
        state.project.catalogItemsV189.push({id:"p3", name:"Изолированный продукт P3", continuum:"product"});
        guruInvalidateGateViewCache();
        renderGate();
        return true;
      })()`);
      await changeProduct("p3");
      assert.equal(await evaluate(`${html(action("product","generate"))}.disabled`), true);
      assert.match(await evaluate(`${html(block("product") + " [data-g4-message-generation]")}.textContent`), /нужен актуальный оффер/);
      await evaluate(`state.project.gate0ScopedValuesV194.push({id:"p3-offer", scope:"product", product_id:"p3", project_id:activeProjectId,
        field:"offers", value:"Мягкий свет для маленького кабинета", offer:{cta:"Выбрать настольную лампу"}}); renderGate(); true`);
      await click(action("product","generate"));
      await wait(`${record("product","p3")}?.generatedV1?.contextVersion === 3`);
      assert.equal(await evaluate(`Boolean(${record("product","p3")}.draft)`), false);
      assert.equal(await evaluate(`g4MessageChoices(${record("product","p3")}).length`), 3);
      await approve("product");
      await expected("product", "discover", exampleCopy[0]);
      const modelBeforeReload = await evaluate(`${record("product","p3")}.approved`);
      assert.equal(modelBeforeReload.stageMessages.length, 3);
      assert.equal(await evaluate("capturedMessages.length"), 3);
      assert(await evaluate("guruPersistStateFast({ workspace:state, projectId:activeProjectId, quiet:true })"));
      await evaluate("showLauncher(); true");
      const autoTimeOrigin = await evaluate("performance.timeOrigin");
      await page.call("Page.reload");
      await wait("performance.timeOrigin !== " + autoTimeOrigin + " && document.readyState === 'complete' && typeof g4MessageModel === 'function'");
      await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
      await evaluate('rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); openProject("message-synthetic-a"); guruNavigateToGate("gate-4"); true');
      await wait(`${html(block("product"))}?.dataset.productId === "p3"`);
      assert.deepEqual(await evaluate(`${record("product","p3")}.approved`), modelBeforeReload);
      await click(action("product","generate"));
      await wait(`${html(block("product") + " [data-g4-message-generation]")}.textContent.includes("Используются сохранённые рекомендации")`);
      console.log("PASS browser automatic comparison for both levels, exact evidence, safe drafts, one call, approval without manual fields, Search/RSYA and persistence");
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    if (process.env.GURU_COMPANY_USP_BROWSER === "1") {
      const field = '[data-gate0-company-usp-field="usp_unified"]';
      const display = "[data-guru-strategic-company-usp]";
      const sourceLink = display + " [data-g4-jump-target]";
      const card = '[data-card-row="gate0-company-usp"]';
      const position = '[data-card-row="gate0-company-positioning"]';
      const badge = card + " > summary .gate0-card-status";
      const fullReadiness = () => evaluate(`(() => {
        const gate = state.gates.find(item => item.id === 'gate-0');
        const projectCards = guruProgressCardsV468(allCards());
        if (projectCards.some(card => card.id === 'gate0-company-usp')) throw new Error('Optional USP was counted');
        return [guruGateReadiness(gate), getProgress(gate.cards), projectCards.length];
      })()`);
      const checkFoundationOrder = async () => {
        assert.deepEqual(await evaluate(`(() => {
          const step = document.querySelector('${display}').closest('[data-guru-strategic-step]');
          return [step.previousElementSibling, step, step.nextElementSibling].map(node => node.dataset.guruStrategicStep);
        })()`), ["positioning", "usp", "offers"]);
      };
      const navigate = async (id, selector) => {
        await evaluate(`guruNavigateToGate('${id}'); true`);
        await wait(`guruRenderedGateId === '${id}' && document.querySelector(${JSON.stringify(selector)})`);
      };
      const type = (selector, value) => evaluate(`(() => {
        const node = document.querySelector(${JSON.stringify(selector)});
        node.value = ${JSON.stringify(value)};
        node.dispatchEvent(new Event('input', { bubbles: true }));
      })()`);
      const navigateToEditor = async () => {
        await click(sourceLink);
        await wait(`guruRenderedGateId === 'gate-0' && document.querySelector('${field}')?.checkVisibility()`);
      };
      await evaluate(`(() => {
        state.project.gate0ScopedValuesV194 = state.project.gate0ScopedValuesV194.filter(row => row.field !== 'usp' || row.product_id !== 'p2');
        window.confirm = () => true;
        nowGuideMarkWorkspaceChanged();
      })()`);
      await navigate("gate-0", display);
      assert.match(await evaluate(`document.querySelector('${display} .status-pill').textContent`), /Необязательно/);
      const readiness = await evaluate("guruCompanyStrategyStatusV360()");
      const gate0Readiness = await fullReadiness();
      await checkFoundationOrder();
      assert.deepEqual(await evaluate(`(() => {
        const node = document.querySelector('${card}');
        return [node.previousElementSibling, node, node.nextElementSibling].map(item => item.dataset.cardRow);
      })()`), ["gate0-company-positioning", "gate0-company-usp", "gate0-company-offer"]);
      assert.equal(await evaluate(`document.querySelector('${card} > summary .gate0-card-title').textContent`), "УТП · Компания");
      assert.equal(await evaluate(`document.querySelector('${badge}').classList.contains('status-not_required')`), true);
      assert.equal(await evaluate(`document.querySelector('${card}').open`), false);
      await click(card + " > summary");
      assert.equal(await evaluate(`document.querySelector('${card}').open`), true);
      await click(card + " > summary");
      assert.equal(await evaluate(`document.querySelector('${card}').open`), false);
      assert.equal(await evaluate(`document.querySelector('${position}').open`), false);
      await navigateToEditor();
      assert.equal(await evaluate(`document.querySelector('${position}').open`), false);
      assert.equal(await evaluate(`document.querySelector('${field}').closest('details').matches('${card}')`), true);
      assert.deepEqual(await evaluate("guruCompanyUspTargetV1()"), {
        gateId: "gate-0", cardId: "gate0-company-positioning", kind: "gate0-company-positioning", field: "usp",
      });
      assert.equal(await evaluate(`document.querySelectorAll('${field}, [data-positioning-field="usp"], [data-v116-key="usp"]').length`), 1);
      await type('[data-gate0-company-usp-field="usp_client_gets"]', "Сопровождение всего проекта");
      assert.equal(await evaluate(`document.querySelector('${display} .status-pill').textContent`), "В работе");
      assert.equal(await evaluate(`document.querySelector('${badge}').classList.contains('status-in_progress')`), true);
      assert.deepEqual(await fullReadiness(), gate0Readiness);
      await type(field, "Сопровождаем проект от замысла до сдачи");
      const id = await evaluate("guruCompanyUspStateV1().record.id");
      const updated = "Один ответственный за проект от замысла до сдачи";
      await type(field, updated);
      assert.deepEqual(await evaluate(`[guruCompanyUspStateV1().record.id, guruCompanyUspFieldV1().value, guruCompanyUspFieldV1().status,
        guruV194Resolve('usp', guruV194Product('p1')).records[0].value,
        guruV194Resolve('usp', guruV194Product('p2')).records.length,
        g4SmmScopedRecordsReadOnlyV299(guruV194Product('p2'), 'usp').records.length]`), [id, updated, "ready", "Отличие p1", 0, 0]);
      assert.equal(await evaluate(`document.querySelector('${badge}').classList.contains('status-ready')`), true);
      assert.deepEqual(await fullReadiness(), gate0Readiness);
      await navigate("gate-1", display);
      await checkFoundationOrder();
      assert.equal(await evaluate(`document.querySelector('${display}').textContent.includes(${JSON.stringify(updated)})`), true);
      assert.equal(await evaluate(`document.querySelectorAll('${field}').length`), 0);
      const message = '[data-g4-message-scope="company"]';
      const sourceFact = message + ' [data-source-fact="usp"]';
      await navigate("gate-4", message);
      await evaluate(`document.querySelector('${message}').open = true`);
      await click(message + ' [data-g4-message-lazy="logic"] > summary');
      await wait(`document.querySelector('${message} [data-g4-message-lazy="sources"]')`);
      await click(message + ' [data-g4-message-lazy="sources"] > summary');
      await wait(`document.querySelector('${sourceFact}')?.checkVisibility()`);
      assert.match(await evaluate(`document.querySelector('${sourceFact}').textContent`), /Один ответственный за проект/);
      assert.deepEqual(await evaluate(`[
        g4MessageFacts('company', null).usp.value, g4MessageFacts('product', guruV194Product('p1')).difference.value,
        g4SmmCompanyWorkflowSources().find(([key]) => key === 'usp')[2].value,
        g4csSources(null).usp.value, guruGptStrategicFoundation(null).company.usp,
        guruGptFillProjectContext({ section: 'company' }).usp,
        Object.hasOwn(guruGptFillProjectContext({ section: 'product' }), 'usp'),
        g4MessageCopyInput(g4MessageModel('company', null)).facts.find(fact => fact.id === 'usp').use
      ]`), [updated, "Отличие p1", updated, updated, updated, updated, false, "claim"]);
      await click(sourceFact + " [data-g4-message-source]");
      await wait(`guruRenderedGateId === 'gate-0' && document.querySelector('${field}')?.checkVisibility()`);
      await navigate("gate-8", "[data-g8-company-section]");
      assert.equal(await evaluate(`g8AuditCompanyQuestionsV1(g8CompanyAnalysisV4())[2].answer.includes(${JSON.stringify(updated)})`), true);
      await navigate("gate-1", display);
      await navigateToEditor();

      const reopen = async () => {
        assert.equal(await evaluate("guruPersistStateFast({ durable: true, quiet: true, cloud: false })"), true);
        await evaluate("showLauncher(); true");
        const time = await evaluate("performance.timeOrigin");
        await page.call("Page.reload");
        await wait("performance.timeOrigin !== " + time + " && document.readyState === 'complete' && typeof guruCompanyUspValueV1 === 'function'");
        await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
        await evaluate("rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); true");
        assert.equal(await evaluate("openProject('message-synthetic-a')"), true);
        await navigate("gate-0", display);
        await navigateToEditor();
      };
      await reopen();
      assert.equal(await evaluate(`document.querySelector('${field}').value`), updated);
      await type(field, "");
      assert.equal(await evaluate("guruCompanyUspValueV1()"), "");
      assert.equal(await evaluate("guruCompanyStrategyStatusV360()"), readiness);
      await type(field, updated);
      await evaluate("window.confirm = () => true");
      await click("[data-gate0-company-usp-remove]");
      assert.equal(await evaluate("guruCompanyUspFieldV1().status"), "not_required");
      assert.equal(await evaluate(`document.querySelector('${badge}').classList.contains('status-not_required')`), true);
      assert.equal(await evaluate("guruCompanyStrategyStatusV360()"), readiness);
      assert.deepEqual(await fullReadiness(), gate0Readiness);
      await evaluate(`(() => {
        state.project.usp = state.sharedEvidence.usp = state.sharedEvidence.positioning_usp = "Старое зеркало";
        projects.find(row => row.id === activeProjectId).usp = "Устаревшие метаданные";
        saveProjects();
      })()`);
      await reopen();
      assert.deepEqual(await evaluate(`[guruCompanyUspValueV1(), state.project.usp, state.sharedEvidence.positioning_usp,
        guruCompanyUspStateV1().history.some(record => record.id === '${id}' && record.value === ${JSON.stringify(updated)})]`), ["", "", "", true]);

      await evaluate(`(() => {
        const meta = projects.find(row => row.id === "message-synthetic-b");
        const legacy = createFreshWorkspace(meta);
        legacy.project._gate0ProductIdMigrationLog = legacy.project._gate0ProductIdMigrationLog.filter(row => row.id !== GURU_COMPANY_USP_MIGRATION_V1);
        legacy.project.usp = "Из прежней формы";
        legacy.sharedEvidence.positioning_usp = "Из прежнего блока";
        legacy.project.gate0ScopedValuesV194.push({ id: "original-company-usp", field: "usp", scope: "project",
          value: "Сохранённая стратегия другой компании", confirmation_status: "confirmed" });
        legacy.project.gate0ScopedValuesV194.push({ id: "original-company-usp", field: "usp", scope: "project",
          value: "Другая запись с тем же ID", confirmation_status: "confirmed" });
        return guruPersistStateFast({ workspace: legacy, projectId: meta.id, durable: true, quiet: true, cloud: false });
      })()`);
      assert.equal(await evaluate("openProject('message-synthetic-b')"), true);
      await navigate("gate-0", display);
      assert.equal(await evaluate("guruCompanyUspStateV1().conflict"), true);
      assert.equal(await evaluate("guruCompanyUspValueV1()"), "");
      assert.match(await evaluate(`document.querySelector('${display} .status-pill').textContent`), /Требуется сверка/);
      await click(sourceLink);
      await wait(`document.querySelector('[data-gate0-company-usp-choice="1"]')?.checkVisibility()`);
      assert.equal(await evaluate(`document.querySelector('${badge}').classList.contains('status-in_progress')`), true);
      await wait(`document.activeElement?.matches('${card} [data-gate0-company-usp-choice]')`);
      await click('[data-gate0-company-usp-choice="1"]');
      assert.deepEqual(await evaluate(`[guruCompanyUspStateV1().record.id, guruCompanyUspValueV1(),
        guruCompanyUspStateV1().history.map(row => row.value).sort()]`),
        ["original-company-usp", "Другая запись с тем же ID", ["Сохранённая стратегия другой компании", "Из прежнего блока", "Из прежней формы"].sort()]);
      assert.equal(await evaluate("openProject('message-synthetic-a')"), true);
      await navigate("gate-0", display);
      assert.equal(await evaluate("guruCompanyUspValueV1()"), "");
      assert.equal(await evaluate("guruV194Resolve('usp', guruV194Product('p1')).records[0].value"), "Отличие p1");
      const productLink = '[data-guru-strategic-foundation][data-product-id="p1"] [data-guru-strategic-step="usp"] [data-g4-jump-target]';
      await click(productLink);
      const productField = '[data-gate0-scope-record="p1-usp"][data-gate0-scope-record-field="usp_unified"]';
      await wait(`document.querySelector('${productField}')?.checkVisibility()`);
      await type(productField, "Новое отличие первого продукта");
      assert.deepEqual(await evaluate(`[guruV194Resolve('usp', guruV194Product('p1')).records[0].value,
        guruCompanyUspValueV1(), guruV194Resolve('usp', guruV194Product('p2')).records.length]`),
        ["Новое отличие первого продукта", "", 0]);
      console.log("PASS standalone company USP order, disclosure, badges and optional progress, dependent gates, links, legacy conflict, product isolation and durable reopen");
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    if (process.env.GURU_PAID_REACH_BROWSER === "1") {
      const row = '[data-gate-scope="company"] [data-g4-promotion-row="paidReach"]';
      const tool = '[data-g4-promotion-tools="paidReach"]';
      const card = ideaId => `[data-g4-promotion-card][data-g4-smm-idea-card-v299="${ideaId}"]`;
      const cardHeader = ideaId => card(ideaId) + " > summary";
      const inCard = (ideaId, selector) => card(ideaId) + "[open] > .g2sb-body " + selector;
      const scope = '[data-g4-platform-scope-v1="company"][data-g4-platform-v1="smm"]';
      const summary = '[data-gate-scope="company"] [data-g4-smm-summary-format-focus-v346="paidReach"]';
      const mode = id => `[data-g4-promotion-priority="${id}"]`;
      const set = (selector, value, type = "change") => evaluate(`(() => {
        const field = document.querySelector(${JSON.stringify(selector)});
        field.value = ${JSON.stringify(value)};
        field.dispatchEvent(new Event('${type}', { bubbles: true }));
      })()`);
      await evaluate(`(() => {
        (state.gate4Production ||= {}).messagingV1 = { company: { stagesV8: {
          discover: { selected: 0, variants: [{ text: "Синтетическое сообщение для охватной рекламы" }] },
        } } };
        state.gate4SmmStrategyV298.promotionBase = { ad: "paidSearch" };
        renderGate();
        document.querySelector('${scope}').open = true;
        document.querySelector('[data-g4-smm-visualization-block]').open = true;
      })()`);
      const checkRow = () => evaluate(`(() => {
        const node = document.querySelector('${row}');
        return [document.querySelectorAll('${row}').length, node.checkVisibility(),
          node.closest('[data-g4-smm-company-direction]').dataset.g4SmmCompanyDirection,
          node.lastElementChild.textContent.trim(), document.querySelectorAll('${summary}').length];
      })()`);
      const expected = [1, true, "discover", "VK Реклама / РСЯ", 1];
      assert.deepEqual(await checkRow(), expected);
      const coverage = () => evaluate(`["[data-g4-promotion-coverage]", "[data-g4-promotion-campaign-coverage]"]
        .map(selector => document.querySelector(selector).textContent)`);
      const originalCoverage = await coverage();
      assert.equal(await evaluate("document.querySelectorAll('[data-g4-promotion-tool]').length"), 0);
      const paidData = () => evaluate("JSON.stringify(state.gate4?.implementations || [])");
      assert.equal(await evaluate(`document.querySelector('${row}').textContent.includes("Открыть инструмент")`), false);
      assert.equal(await evaluate(`document.querySelector('${tool}').checkVisibility()`), false);
      for (const width of [1440, 420]) {
        await page.call("Emulation.setDeviceMetricsOverride", { width, height: 900, deviceScaleFactor: 1, mobile: false });
        assert.deepEqual(await evaluate(`(() => {
          const promoted = document.querySelector('${row} [data-g4-promotion-topic]');
          const buttons = [...document.querySelectorAll('[data-gate-scope="company"] [data-g4-smm-format-row-v298="g4-smm-format-v298-1"] [data-g4-smm-company-topic]')];
          const { width, height } = promoted.getBoundingClientRect();
          return [buttons.length, width > 0 && height > 0, buttons.every(button => {
            const size = button.getBoundingClientRect();
            return Math.abs(size.width - width) < 1 && size.height === height;
          })];
        })()`), [4, true, true]);
      }
      await page.call("Emulation.setDeviceMetricsOverride", { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });
      const draft = () => evaluate(`state.gate4SmmContentV299.ideas.filter(idea => idea.promotionRowId === 'paidReach')
        .map(idea => [idea.id, idea.scheduledDate])`);
      await click(row + " [data-g4-promotion-topic]");
      await click(row + " [data-g4-promotion-plan]");
      const [[id]] = await draft();
      const host = inCard(id, tool);
      await wait(`document.querySelector('${host}')?.checkVisibility()`);
      assert.equal(await evaluate(`document.querySelector('${card(id)}').textContent.includes("Открыть инструмент")`), false);
      assert.deepEqual(await evaluate("state.gate4?.implementations || []"), []);
      await click(cardHeader(id));
      assert.equal(await evaluate(`document.querySelector('${host}')`), null);
      await click(cardHeader(id));
      await wait(`document.querySelector('${host}')?.checkVisibility()`);
      await click(tool + " [data-g4-promotion-paid-setup]");
      await set(tool + ' [data-g4-map-impl-field-v290="budget"]', "5000", "input");
      const date = await evaluate("g4SmmCalendarDaysV322(state.gate4SmmContentV299)[0].value");
      await set(`[data-g4-promotion-date="${id}"]`, date);
      await click(mode("improve"));
      assert.deepEqual(await checkRow(), expected);
      await click(row + " [data-g4-promotion-plan]");
      assert.deepEqual(await draft(), [[id, date]]);
      await click(mode("all"));
      assert.deepEqual(await checkRow(), expected);
      assert.equal(await evaluate(`document.querySelector('${summary}').cells[3].textContent.trim()`), "1");
      assert.equal(await evaluate(`document.querySelectorAll('[data-g4-smm-calendar-idea-v322="${id}"]').length`), 1);
      assert.deepEqual(await coverage(), originalCoverage);
      const reloadProject = async () => {
        assert.equal(await evaluate("guruPersistStateFast({ durable: true, quiet: true, cloud: false })"), true);
        await evaluate("showLauncher(); true");
        const time = await evaluate("performance.timeOrigin");
        await page.call("Page.reload");
        await wait("performance.timeOrigin !== " + time + " && document.readyState === 'complete' && typeof g4MessageModel === 'function'");
        await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
        await evaluate("rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); true");
        assert.equal(await evaluate("openProject('message-synthetic-a')"), true);
        await evaluate("guruNavigateToGate('gate-4'); true");
        await wait(`document.querySelector('${scope}')`);
        await evaluate(`document.querySelector('${scope}').open = true`);
      };
      const second = await evaluate(`(() => {
        window.originalReachTool = document.querySelector('${tool}');
        const idea = g4SmmNewIdeaV299("", { promotionRowId: "paidReach", messageStageV1: "discover",
          messageTextV1: "Другая проверочная идея" }, state.gate4SmmStrategyV298);
        state.gate4SmmContentV299.ideas.push(idea);
        g4SmmRefreshPeriodProjectionV304({ refreshCards: true });
        return idea.id;
      })()`);
      const configured = await paidData();
      await click(cardHeader(second));
      const secondHost = inCard(second, tool);
      await wait(`document.querySelector('${secondHost}')?.checkVisibility()`);
      assert.deepEqual(await evaluate(`[document.querySelector('${secondHost}') === originalReachTool,
        document.querySelectorAll('[data-gate-scope="company"] ${tool}').length, document.querySelector('${card(id)}').open]`), [true, 1, false]);
      assert.equal(await paidData(), configured);
      await reloadProject();
      await wait(`document.querySelector('${secondHost}')?.checkVisibility()`);
      await evaluate(`window.originalReachTool = document.querySelector('${tool}'); window.confirm = () => true;`);
      await click(`[data-g4-smm-company-delete-idea="${second}"]`);
      assert.equal(await evaluate(`document.querySelector('${tool}') === originalReachTool`), true);
      await click(cardHeader(id));
      await wait(`document.querySelector('${host}')?.checkVisibility()`);
      assert.equal(await evaluate(`document.querySelector('${host} [data-g4-map-impl-field-v290="budget"]').value`), "5000");
      const ad = '[data-g4-promotion-base="ad"]';
      for (const mainAd of ["paidReach", "none"]) {
        await set(ad, mainAd);
        await click(mode("base"));
        assert.deepEqual(await checkRow(), expected);
        await click(mode("improve"));
        assert.deepEqual(await checkRow(), expected);
      }
      await reloadProject();
      assert.deepEqual(await checkRow(), expected);
      assert.deepEqual(await draft(), [[id, date]]);
      assert.deepEqual(await evaluate(`state.gate4.implementations.filter(item =>
        item.mapInstanceId === 'g4:company:promotion:paidReach').map(item => item.budget)`), ["5000"]);
      assert.equal(await evaluate(`document.querySelector('${cardHeader(id)}').checkVisibility()`), true);

      const search = '[data-g4-promotion-row="paidSearch"]';
      const searchTool = '[data-g4-promotion-tools="paidSearch"]';
      const legacySetup = '[data-g4-promotion-paid-setup="paidSearch"]';
      const searchRoot = '[data-g4cs-root]';
      const topics = search + " [data-g4-promotion-topic]";
      const message = "Синтетическое итоговое сообщение выбора";
      assert.equal(await evaluate(`nowGuideOpenAncestors(document.querySelector('${legacySetup}'))?.closest('tr')?.dataset.g4PromotionRow`), "paidSearch");
      assert.deepEqual(await evaluate(`[document.querySelector('${legacySetup}').checkVisibility(),
        document.querySelector('[data-g4-promotion-tool-pool]').hidden,
        document.querySelector('${search}').textContent.includes("Открыть инструмент")]`), [false, true, false]);
      await evaluate(`(() => {
        state.gate4Production.messagingV1.company.stagesV8.consider = { selected: 0, variants: [{ text: '${message}' }] };
        const before = JSON.stringify(state.gate4.implementations);
        renderGate();
        document.querySelector('${scope}').open = true;
        if (JSON.stringify(state.gate4.implementations) !== before) throw Error("Render modified campaign records");
      })()`);
      const searchIdeas = () => evaluate(`state.gate4SmmContentV299.ideas.filter(idea => idea.promotionRowId === 'paidSearch').map(idea => [idea.id, idea.promotionTopic, idea.messageTextV1])`);
      const chooseTopic = async topic => {
        const selector = `${topics}[data-g4-promotion-topic="${topic}"]`;
        if (await evaluate(`document.querySelector('${selector}').getAttribute('aria-pressed')`) !== "true") await click(selector);
      };
      await chooseTopic("Поисковое объявление");
      await click(`${search} [data-g4-promotion-plan]`);
      const [[searchIdea]] = await searchIdeas();
      const searchHost = inCard(searchIdea, searchTool);
      await wait(`document.querySelector('${searchHost} ${legacySetup}')?.checkVisibility()`);
      await click(`${searchHost} ${legacySetup}`);
      assert.equal(await evaluate(`document.querySelector('${searchHost} ${searchRoot}').checkVisibility()`), true);
      const groups = searchHost + ' [data-g4cs-step="groups"]';
      await click(groups + " > summary");
      await click(groups + " [data-g4cs-add-group]");
      const groupId = await evaluate("g4csImplementation().searchBuildV1.groups.at(-1).id");
      const intent = `${groups} [data-g4cs-field="group.${groupId}.searchIntent"]`;
      const manualPhrases = `${groups} [data-g4cs-field="group.${groupId}.manualPhrases"]`;
      const launchIntent = `${searchHost} [data-g4cs-launch-intent="${groupId}"]`;
      assert.deepEqual(await evaluate(`[...document.querySelector('${intent}').options].map(option => option.value)`),
        ["", "informational", "commercial", "transactional", "navigational"]);
      await set(manualPhrases, "как выбрать аксессуар", "input");
      assert.deepEqual(await evaluate(`[document.querySelector('${intent}').value,
        document.querySelector('${groups} [data-g4cs-intent-hint]').textContent,
        document.querySelector('${groups} .g4cs-missing').textContent.includes("поисковое намерение")]`),
        ["", "Подсказка по распознанным фразам · Информационное", true]);
      await set(intent, "commercial");
      assert.deepEqual(await evaluate(`[g4csImplementation().searchBuildV1.groups[0].searchIntent,
        document.querySelector('${launchIntent}').textContent,
        document.querySelector('${groups} [data-g4cs-prompt]').value.includes("Поисковое намерение: Коммерческое"),
        document.querySelector('${groups} .g4cs-missing').textContent.includes("поисковое намерение")]`),
        ["commercial", "Коммерческое", true, false]);
      assert.equal(await evaluate(`document.querySelector('${searchHost} [data-g4-promotion-context]').textContent.includes('${message}')`), true);
      assert.deepEqual(await evaluate(`(() => {
        const section = document.querySelector('[data-g4-smm-company-direction="consider"]');
        g4SmmSyncCompanyIdeaAction(section, '${message}');
        return [section.querySelector(':scope > [data-g4-smm-company-stage-link]').hidden,
          section.querySelector('${searchHost} [data-g4-smm-company-stage-link]').checkVisibility()];
      })()`), [true, true]);
      await click(`${searchHost} [data-g4-smm-company-stage-link]`);
      await wait("document.getElementById('g4-company-message-consider')?.checkVisibility()");
      await click(`${searchHost} [data-g4-promotion-readiness="direct"]`);
      await wait(`activeGateId === "gate-2" && document.querySelector('[data-g2sb-id="company-yandex-direct"][open]')?.checkVisibility()`);
      await evaluate("guruNavigateToGate('gate-4', { immediate: true }); true");
      await evaluate(`document.querySelector('${scope}').open = true`);
      await wait(`document.querySelector('${searchHost} ${searchRoot}')?.checkVisibility()`);
      const searchData = await paidData();
      await chooseTopic("Объявление в РСЯ");
      assert.equal(await evaluate(`document.querySelector('${searchHost} ${searchRoot}').checkVisibility()`), true);
      await click(`${search} [data-g4-promotion-plan]`);
      const ideas = await searchIdeas();
      assert.deepEqual(ideas.map(item => item.slice(1)), [["Поисковое объявление", message], ["Объявление в РСЯ", message]]);
      const networkCard = card(ideas[1][0]);
      const networkContext = inCard(ideas[1][0], "[data-g4-promotion-paid-network]");
      await wait(`document.querySelector('${networkContext}')?.checkVisibility()`);
      assert.equal(await evaluate(`document.querySelector('${networkCard} ${searchRoot}')`), null);
      await click(`${search} [data-g4-promotion-plan]`);
      assert.deepEqual(await searchIdeas(), ideas);
      await click(cardHeader(searchIdea));
      assert.equal(await evaluate(`document.querySelector('${searchHost}')`), null);
      await evaluate(`g3ProductJourneyRevealSource(document.querySelector('${searchTool} ${searchRoot}')); true`);
      await wait(`document.querySelector('${searchHost} ${searchRoot}')?.checkVisibility()`);
      assert.equal(await paidData(), searchData);
      await reloadProject();
      assert.deepEqual(await searchIdeas(), ideas);
      assert.equal(await evaluate(`document.querySelector('${search}').hidden`), true);
      await click(mode("all"));
      await wait(`document.querySelector('${searchHost} ${searchRoot}')?.checkVisibility()`);
      assert.equal(await evaluate(`document.querySelector('${networkCard} ${searchRoot}')`), null);
      assert.deepEqual(await evaluate(`[document.querySelector('${intent}').value,
        document.querySelector('${launchIntent}').textContent,
        g4csImplementation().searchBuildV1.groups[0].manualPhrases]`),
        ["commercial", "Коммерческое", "как выбрать аксессуар"]);
      const retarget = '[data-g4-promotion-row="retarget"]';
      const retargetTool = '[data-g4-promotion-tools="retarget"]';
      await click(retarget + " [data-g4-promotion-topic]");
      await click(retarget + " [data-g4-promotion-plan]");
      const retargetIdea = await evaluate("state.gate4SmmContentV299.ideas.find(idea => idea.promotionRowId === 'retarget').id");
      const retargetHost = inCard(retargetIdea, retargetTool);
      await wait(`document.querySelector('${retargetHost}')?.checkVisibility()`);
      await click(retargetHost + " [data-g4-promotion-paid-setup]");
      const audience = '[data-g4-map-impl-field-v290="audience"]';
      await set(retargetHost + " " + audience, "Синтетическая аудитория", "input");
      const withRetargeting = await paidData();
      await evaluate("window.confirm = () => true");
      await click(`[data-g4-smm-company-delete-idea="${retargetIdea}"]`);
      assert.deepEqual(await evaluate(`[document.querySelector('${retargetTool} ${audience}').value,
        nowGuideOpenAncestors(document.querySelector('${retargetTool} ${audience}'))?.closest('tr')?.dataset.g4PromotionRow,
        document.querySelector('${retargetTool}').checkVisibility()]`), ["Синтетическая аудитория", "retarget", false]);
      assert.equal(await paidData(), withRetargeting);
      console.log("PASS paid editors inside opened ideas, no controls in table, company search intent, canonical data, source links, calendar and durable reload");
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    if (process.env.GURU_COMPANY_WORKFLOW_BROWSER === "1") {
      const plan = '[data-g4-smm-company-period]';
      const company = '[data-g4-platform-scope-v1="company"][data-g4-platform-v1="smm"]';
      const video = "g4-smm-format-v298-1";
      const blog = "g4-smm-format-v298-4";
      await evaluate(`(() => {
        const selected = text => ({ selected: 0, variants: [{ text }] });
        (state.gate4Production ||= {}).messagingV1 = {
          company: { stagesV8: {
            discover: selected("Подберите авторскую деталь для любимого уголка."),
            consider: selected("Выбирайте декор с учётом пространства."),
          } },
          byProduct: { p1: { stagesV8: { discover: selected("Секретный продукт P1") } } },
        };
        state.project.niche = "Ремесленные изделия для интерьера";
        window.workflowTest = { requests: [], pending: [], consent: true };
        window.confirm = () => workflowTest.consent;
        guruGptRequest = (body, options) => {
          workflowTest.requests.push(structuredClone(body));
          options?.onStart?.({ job: "test-company-workflow" });
          return new Promise(resolve => workflowTest.pending.push(resolve));
        };
        nowGuideMarkWorkspaceChanged();
        renderGate();
      })()`);
      const card = id => `${plan} [data-g4-smm-idea-card-v299="${id}"]`;
      const stage = (id, key) => `${card(id)} [data-g4-smm-idea-stage-view-v299="${key}"]`;
      const idea = id => `state.gate4SmmContentV299.ideas.find(idea => idea.id === '${id}')`;
      const feedback = id => card(id) + ' [data-g4-smm-company-refine-feedback]';
      const revise = id => card(id) + ' [data-g4-smm-company-refine]';
      const script = id => card(id) + ' [data-g4-smm-company-scenario]';
      const scriptFeedback = id => card(id) + ' [data-g4-smm-company-scenario-feedback]';
      const note = id => card(id) + ' [data-g4-smm-idea-field-v299="digestionNotes"]';
      const set = (selector, value, type = "input") => evaluate(`(() => {
        const control = document.querySelector(${JSON.stringify(selector)});
        control.value = ${JSON.stringify(value)};
        control.dispatchEvent(new Event('${type}', { bubbles: true }));
      })()`);
      const reply = result => evaluate(`workflowTest.pending.shift()(syntheticCompanyWorkflow(workflowTest.requests.at(-1).project,
        ${JSON.stringify(result)})); true`);
      const create = async (format, result) => {
        const row = `${plan} [data-g4-smm-format-row-v298="${format}"]`;
        await click(row + " [data-g4-smm-company-topic]");
        await click(row + " [data-g4-smm-company-idea-add]");
        await reply(result);
        await wait(`state.gate4SmmContentV299.ideas.some(idea => idea.name === '${result.title}')`);
        return evaluate(`state.gate4SmmContentV299.ideas.find(idea => idea.name === '${result.title}').id`);
      };
      await click(company + " > summary");
      const videoId = await create(video, { title: "Как деталь меняет уголок дома",
        insight: "Покажите один уютный уголок до и после добавления авторской детали." });
      assert.match(await evaluate(`document.querySelector('${stage(videoId,"collection")}').textContent`), /Ремесленные изделия для интерьера/u);
      assert.match(await evaluate(`document.querySelector('${stage(videoId,"collection")}').textContent`), /Подберите авторскую деталь/u);
      assert.deepEqual(await evaluate(`(() => {
        const input = workflowTest.requests[0].project;
        return [input.workflow.context.some(row => row.value.includes("Ремесленные изделия для интерьера")),
          JSON.stringify(input).includes("Секретный продукт P1"), input.workflow.steps.length, input.workflow.profiles.length];
      })()`), [true, false, 5, 5]);
      assert.equal(await evaluate(`document.querySelectorAll('${stage(videoId,"digestion")} select, ${stage(videoId,"digestion")} textarea').length`), 0);
      assert.match(await evaluate(`document.querySelector('${stage(videoId,"digestion")}').textContent`), /Короткое вертикальное видео.*Площадки идеи/su);
      assert.match(await evaluate(`document.querySelector('${stage(videoId,"incubation")}').textContent`), /Идея может ждать/u);
      assert.equal(await evaluate(`document.querySelector('${note(videoId)}').closest('section').dataset.g4SmmIdeaStageViewV299`), "verification");
      assert.equal(await evaluate(`document.querySelectorAll('${card(videoId)} [data-g4-smm-company-preview-platform] [data-g4-smm-preview-renderer-v532]').length`), 5);
      const scenario = `${idea(videoId)}.scenarioByFormatV548['${video}']`;
      assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('${card(videoId)} [data-g4-smm-scenario-v548] thead th'), th => th.textContent)`),
        ["Время", "Часть и назначение", "Кадр на экране", "Текст на экране"]);
      assert.deepEqual(await evaluate(`Object.values(${scenario}.rows).map(row => [row.marker, row.visual, row.screenText, row.support || null])`),
        [["0–2 сек", "Готовая часть hook", "Титр hook", null], ["2–5 сек", "Готовая часть promise", "Титр promise", null],
          ["5–15 сек", "Готовая часть body", "Титр body", null], ["15–20 сек", "Готовая часть proof", "Титр proof", null],
          ["20–24 сек", "Готовая часть cta", "Титр cta", null]]);
      assert.equal(await evaluate(`document.querySelector('${revise(videoId)}').disabled`), true);

      await evaluate(`(() => {
        window.originalVideo = JSON.stringify([${idea(videoId)}.name, ${idea(videoId)}.insight,
          ${idea(videoId)}.base, ${idea(videoId)}.platformOverrides]);
        ${scenario}.rows = { hook: { support: "Старая авторская озвучка" } };
        ${scenario}.extraRows = [{ id: "manual-row", marker: "", label: "Ручная деталь", visual: "Деталь крупно", screenText: "Мой титр" }];
        renderGate();
      })()`);
      const insightEditor = card(videoId) + ' [data-g4-smm-idea-field-v299="insight"]';
      await set(insightEditor, "");
      assert.equal(await evaluate(`document.querySelector('${script(videoId)}').disabled`), true);
      assert.match(await evaluate(`document.querySelector('${scriptFeedback(videoId)}').textContent`), /нужны замысел/);
      await set(insightEditor, "Покажите один уютный уголок до и после добавления авторской детали.");
      assert.equal(await evaluate(`document.querySelector('${script(videoId)}').disabled`), false);
      await click(script(videoId));
      assert.deepEqual(await evaluate(`(() => {
        const req = workflowTest.requests.at(-1);
        return [req.project.workflow.shortVideo, req.project.workflow.revision.scenarioOnly,
          req.project.workflow.revision.notes, JSON.parse(req.project.workflow.revision.draft).insight, req.project.message];
      })()`), [true, true, "", "Покажите один уютный уголок до и после добавления авторской детали.",
        "Подберите авторскую деталь для любимого уголка."]);
      await reply({ scenario: [] });
      await wait(`document.querySelector('${scriptFeedback(videoId)}')?.textContent.includes('полный сценарий')`);
      assert.equal(await evaluate(`${scenario}.rows.hook.screenText ?? null`), null);
      await click(script(videoId));
      await reply({});
      await wait(`${scenario}.rows.proof?.screenText === 'Титр proof'`);
      assert.equal(await evaluate(`JSON.stringify([${idea(videoId)}.name, ${idea(videoId)}.insight,
        ${idea(videoId)}.base, ${idea(videoId)}.platformOverrides]) === originalVideo`), true);
      assert.deepEqual(await evaluate(`[${scenario}.rows.hook.support, ${scenario}.extraRows[0].screenText,
        document.querySelector('${card(videoId)} [data-g4-smm-scenario-row-v548="proof"][data-g4-smm-scenario-field-v548="screenText"]').value]`),
        ["Старая авторская озвучка", "Мой титр", "Титр proof"]);

      const selectedMessage = '#g4-company-message-discover [data-stage-card="0"] [data-stage-select]';
      await evaluate(`(() => {
        const existing = ${idea(videoId)};
        window.originalMessage = [existing.messageTextV1, existing.messageCombinationV1];
        delete existing.messageTextV1;
        delete existing.messageCombinationV1;
        renderGate();
      })()`);
      assert.equal(await evaluate(`document.querySelector('${script(videoId)}').disabled`), false);
      await click(selectedMessage);
      assert.equal(await evaluate(`document.querySelector('${script(videoId)}').disabled`), true);
      await click(selectedMessage);
      assert.equal(await evaluate(`document.querySelector('${script(videoId)}').disabled`), false);
      await evaluate(`[${idea(videoId)}.messageTextV1, ${idea(videoId)}.messageCombinationV1] = originalMessage; true`);

      const seoId = await create(blog, { title: "Как подобрать декор под комнату",
        insight: "Сравните светлый и тёмный интерьер и объясните выбор декора для каждого." });
      const seoDock = `[data-g4-promotion-idea-tool="${seoId}"]`;
      assert.equal(await evaluate(`document.querySelector('${seoDock}').previousElementSibling.dataset.g4SmmIdeaCardV299`), seoId);
      await click(card(seoId) + ' [data-g4-promotion-prepare-blog]');
      assert.equal(await evaluate(`document.querySelector('${seoDock} [data-gate4-blog-scope="company"]').checkVisibility()`), true);
      assert.equal(await evaluate(`(() => {
        const article = gate1BlogNewArticleV304();
        article.title = "Старая независимая статья";
        state.gate1BlogV304.articles.push(article);
        gate1BlogRefreshV304();
        g4CompanyPromotionOpenBlog("planned", article.id);
        const model = [...document.querySelectorAll("[data-blog-model-v1]")]
          .find(item => item.dataset.blogIdV1 === article.id);
        return model?.checkVisibility() && Boolean(model.closest("[data-g4-promotion-linked-tools]"));
      })()`), true);
      await click(card(seoId) + ' [data-g4-promotion-prepare-blog]');
      assert.equal(await evaluate(`document.querySelector('${seoDock} [data-gate4-blog-scope="company"]').checkVisibility()`), true);
      assert.equal(await evaluate(`state.gate1BlogV304.articles.find(row=>row.sourceIdeaId === '${seoId}').body`), "Готовый текст для tilda");
      assert.equal(await evaluate(`Boolean(document.querySelector('${card(seoId)} [data-g4-smm-company-preview-platform="tilda"]'))`), true);
      assert.equal(await evaluate(`Object.keys(${idea(seoId)}.scenarioByFormatV548['${blog}'].rows)[0]`), "question");
      await set(note(seoId), "Уточнить пример для светлой комнаты.");
      await evaluate(`(() => {
        const store = state.gate1BlogV304.articles;
        const draft = store.find(row => row.sourceIdeaId === '${seoId}');
        draft.public_url = 'https://example.test/draft';
        store.push({ ...structuredClone(draft), id: 'workflow-published-seo', status: 'published', public_url: 'https://example.test/published' });
      })()`);
      await set(note(seoId), "Уточнить пример без изменения опубликованной статьи.");
      assert.equal(await evaluate(`document.querySelector('${revise(seoId)}').disabled`), true);

      await set(note(videoId), "Сохраните первый кадр, укоротите реплику.");
      await click(revise(videoId));
      await reply({ title:"Деталь в кадре и смысл", insight:"Сохраните акцент на визуале.", scenario:[] });
      await wait(`document.querySelector('${feedback(videoId)}')?.textContent.includes('полный сценарий')`);
      assert.equal(await evaluate(`${idea(videoId)}.name`), "Как деталь меняет уголок дома");

      const visual = id => `${card(videoId)} [data-g4-smm-scenario-row-v548="${id}"][data-g4-smm-scenario-field-v548="visual"]`;
      await set(visual("hook"), "д".repeat(21000));
      await click(revise(videoId));
      assert.deepEqual(await evaluate(`(() => {
        const req = workflowTest.requests.at(-1);
        return [req.request_scope.endsWith('|${videoId}'), req.project.workflow.revision.notes,
          req.project.workflow.revision.draft.length];
      })()`), [true, "Сохраните первый кадр, укоротите реплику.", 20000]);
      await set(visual("body"), "Поздняя ручная правка");
      await reply({ title:"Короткий ролик об уютном уголке", insight:"Чётко покажите уютный уголок с деталью." });
      await wait(`document.querySelector('${feedback(videoId)}')?.textContent.includes('изменились')`);
      assert.equal(await evaluate(`${idea(videoId)}.scenarioByFormatV548['${video}'].rows.body.visual`), "Поздняя ручная правка");
      await set(visual("hook"), "Начальный кадр");
      await click(revise(videoId));
      await reply({ title:"Короткий ролик об уютном уголке", insight:"Покажите деталь в двух кадрах и оставьте короткую реплику.",
        publicationText: "Одна авторская деталь в уютном уголке." });
      await wait(`${idea(videoId)}.name === 'Короткий ролик об уютном уголке'`);
      assert.equal(await evaluate(`document.querySelector('${visual("body")}').value`), "Готовая часть body");
      assert.equal(await evaluate(`document.querySelector('${card(videoId)} [data-g4-smm-idea-card-title-v332]').textContent`), "Короткий ролик об уютном уголке");
      assert.deepEqual(await evaluate(`[${idea(videoId)}.id, ${idea(videoId)}.primaryTaskFormatId,
        ${idea(videoId)}.messageTextV1, ${idea(videoId)}.base.text]`),
        [videoId, video, "Подберите авторскую деталь для любимого уголка.", "Одна авторская деталь в уютном уголке."]);
      await click(card(videoId) + ' [data-g4-smm-idea-convert-v299]');
      const publicationId = await evaluate(`${idea(videoId)}.publicationId`);
      assert.deepEqual(await evaluate(`(() => {
        const pub = state.gate4SmmContentV299.publications.find(row => row.id === '${publicationId}');
        return [pub.title, pub.content, pub.description, pub.status];
      })()`), ["Короткий ролик об уютном уголке", "Одна авторская деталь в уютном уголке.", "", "not_started"]);
      await click(card(videoId) + ' [data-g4-smm-workflow-mode-v342="edit"]');
      assert.equal(await evaluate(`document.querySelectorAll('${card(videoId)} [data-g4-smm-publication-field-v299="formatId"], ${card(videoId)} [data-g4-smm-publication-field-v299="platforms"]').length`), 0);
      await set(card(videoId) + ' [data-g4-smm-publication-field-v299="status"]', "published", "change");
      assert.equal(await evaluate(`document.querySelector('${revise(videoId)}').disabled`), true);
      assert.equal(await evaluate(`document.querySelector('${script(videoId)}').disabled`), true);
      assert.equal(await evaluate("guruQueueWorkspaceSave({ durable:true })"), true);
      await evaluate("showLauncher(); true");
      const time = await evaluate("performance.timeOrigin");
      await page.call("Page.reload");
      await wait("performance.timeOrigin !== " + time + " && document.readyState === 'complete' && typeof g4MessageModel === 'function'");
      await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
      await evaluate("rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); true");
      assert.equal(await evaluate("openProject('message-synthetic-a')"), true);
      await evaluate("guruNavigateToGate('gate-4'); true");
      await wait(`document.querySelector('${card(videoId)} [data-g4-smm-company-preview-platform="vk"]')`);
      assert.equal(await evaluate(`document.querySelector('${note(videoId)}').value`), "Сохраните первый кадр, укоротите реплику.");
      assert.equal(await evaluate(`${idea(videoId)}.name`), "Короткий ролик об уютном уголке");
      assert.deepEqual(await evaluate(`[${scenario}.rows.cta.marker, ${scenario}.rows.cta.screenText,
        ${scenario}.rows.hook.support, ${scenario}.extraRows[0].screenText]`),
        ["20–24 сек", "Титр cta", "Старая авторская озвучка", "Мой титр"]);
      console.log("PASS company short-video script generation and scenario-only revision, fixed columns, protected legacy data, video/SEO workflow and durable reopen");
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    if (process.env.GURU_IDEA_TITLES_BROWSER === "1") {
      const title = { company: "Как одна деталь преображает интерьер", product: "Как подобрать декор под интерьер" };
      const insight = { company: "Покажите интерьер с одной авторской деталью и без неё.",
        product: "Сравните декор для светлого и тёмного интерьера и поясните критерии выбора." };
      const format = "g4-smm-format-v298-1";
      const companyPlan = '[data-g4-platform-scope-v1="company"][data-g4-platform-v1="smm"]';
      const study = await evaluate(`(() => {
        const selected = text => ({ stagesV8: { discover: { selected: 0, variants: [{ text }] } } });
        (state.gate4Production ||= {}).messagingV1 = {
          company: selected('Сообщение компании об авторских вещах'),
          byProduct: { p1: selected('Сообщение P1 о выборе декора'), p2: selected('Отдельное сообщение P2') },
        };
        window.ideaTitleTest = { requests: [], pending: [], alerts: [], consent: true };
        window.confirm = () => ideaTitleTest.consent;
        window.alert = message => ideaTitleTest.alerts.push(message);
        guruGptRequest = (body, options) => {
          ideaTitleTest.requests.push(structuredClone(body));
          options?.onStart?.({ job:'test-shared-idea-title' });
          return new Promise(resolve => ideaTitleTest.pending.push(resolve));
        };
        const legacy = g4SmmCreateIdeaV299('', { primaryTaskFormatId: '${format}',
          name: 'Идея №1', insight: 'От эскиза до готового изделия. Затем показать детали.' });
        const draft = g4SmmCreateIdeaV299('', { primaryTaskFormatId: '${format}', name:'Идея №2', insight:'Короткая запись' });
        const oldProduct = g4ProductSmmWithScopeV523('p1', () => g4SmmCreateIdeaV299('p1', { primaryTaskFormatId: '${format}',
          name: 'P1', insight: 'Авторское изделие для уютной комнаты.' }));
        nowGuideMarkWorkspaceChanged();
        renderGate();
        return { legacy: legacy.id, draft: draft.id, oldProduct: oldProduct.id };
      })()`);
      const resolve = (scope, extra = {}) => {
        const result = JSON.stringify({ [scope + "_content_idea"]: 1, title: title[scope], insight: insight[scope], ...extra });
        return evaluate(scope === "company" ? `ideaTitleTest.pending.shift()(syntheticCompanyWorkflow(ideaTitleTest.requests.at(-1).project, ${result})); true`
          : `ideaTitleTest.pending.shift()(${result}); true`);
      };
      const companyCard = id => `${companyPlan} [data-g4-smm-idea-card-v299="${id}"]`;
      const companyTitle = id => companyCard(id) + " [data-g4-smm-idea-card-title-v332]";
      const companyCalendar = id => `[data-g4-smm-company-visualization] [data-g4-smm-calendar-idea-v322="${id}"] strong`;
      const text = selector => evaluate(`document.querySelector(${JSON.stringify(selector)})?.textContent.trim()`);
      const companyBank = id => `[data-g4-smm-company-visualization] [data-g4-smm-calendar-drop-v339="bank"] [data-g4-smm-calendar-idea-v322="${id}"] strong`;
      await click(companyPlan + " > summary");
      assert.equal(await text(companyTitle(study.legacy)), "От эскиза до готового изделия");
      assert.equal(await text(companyBank(study.legacy)), "От эскиза до готового изделия");
      assert.equal(await text(companyTitle(study.draft)), "Идея №2");
      const row = `${companyPlan} [data-g4-smm-format-row-v298="${format}"]`;
      await click(row + " [data-g4-smm-company-topic]");
      await click(row + " [data-g4-smm-company-idea-add]");
      await resolve("company");
      const companyId = await evaluate(`state.gate4SmmContentV299.ideas.find(idea => idea.name === '${title.company}')?.id`);
      assert.ok(companyId, "Expected named company idea from one reply");
      assert.equal(await text(companyTitle(companyId)), title.company);
      assert.equal(await text(companyBank(companyId)), title.company);
      assert.match(await text(companyCard(companyId) + " [data-g4-smm-idea-meta]"), /^№3 · Компания · Короткое вертикальное видео · /u);
      assert.match(await text(companyCard(companyId) + " [data-g4-smm-company-combination]"), /Сообщение компании об авторских вещах/u);

      const date = await evaluate("g4SmmTodayV299()");
      const schedule = (selector, value) => evaluate(`(() => {
        const input = document.querySelector(${JSON.stringify(selector)});
        input.value = ${JSON.stringify(value)};
        input.dispatchEvent(new Event('change', { bubbles:true }));
      })()`);
      await schedule(`[data-g4-promotion-calendar-date="${companyId}"]`, date);
      assert.equal(await text(companyCalendar(companyId)), title.company);

      // The product plan is the company plan in the product data scope.
      const productPlan = '[data-g4-platform-scope-v1="product"][data-g4-platform-v1="smm"]';
      const productVisual = '[data-g4-smm-visualization-block][data-g4-product-plan-v1="p1"]';
      const productCard = id => `${productPlan} [data-g4-smm-idea-card-v299="${id}"]`;
      const productTitle = id => productCard(id) + " [data-g4-smm-idea-card-title-v332]";
      const productBank = id => `${productVisual} [data-g4-smm-calendar-drop-v339="bank"] [data-g4-smm-calendar-idea-v322="${id}"] strong`;
      const productDay = id => `${productVisual} [data-g4-smm-calendar-idea-v322="${id}"] strong`;
      const openProduct = async () => {
        await wait(`document.querySelector('${productPlan}')`);
        if (!await evaluate(`document.querySelector('${productPlan}').open`)) await click(productPlan + " > summary");
        if (!await evaluate(`document.querySelector('${productVisual}').open`)) await click(productVisual + " > summary");
      };
      await openProduct();
      assert.ok(await text(productTitle(study.oldProduct)), "legacy product idea is shown in the product plan");
      assert.equal(await evaluate(`Boolean(document.querySelector('${companyPlan} [data-g4-smm-idea-card-v299="${study.oldProduct}"]'))`), false);
      const productRow = `${productPlan} [data-g4-smm-format-row-v298="${format}"]`;
      await click(productRow + " [data-g4-smm-company-topic]");
      await click(productRow + " [data-g4-smm-company-idea-add]");
      await resolve("product");
      await wait(`state.gate4ProductSmmV523.byProduct.p1.content.ideas.some(idea => idea.name === '${title.product}')`);
      const productId = await evaluate(`state.gate4ProductSmmV523.byProduct.p1.content.ideas.find(idea => idea.name === '${title.product}')?.id`);
      await wait(`document.querySelector('${productTitle(productId)}')`);
      assert.equal(await text(productTitle(productId)), title.product);
      assert.equal(await text(productBank(productId)), title.product);
      assert.match(await text(productCard(productId) + " [data-g4-smm-idea-meta]"), /^№\d+ · Продукт\/Услуга · /u);
      assert.match(await text(productCard(productId) + " [data-g4-smm-company-combination]"), /Сообщение P1 о выборе декора/u);
      assert.deepEqual(await evaluate(`[document.querySelector('${companyPlan}').textContent.includes('${title.product}'),
        state.gate4SmmContentV299.ideas.some(idea => idea.name === '${title.product}')]`), [false, false]);
      await schedule(`${productVisual} [data-g4-promotion-calendar-date="${productId}"]`, date);
      assert.equal(await text(productDay(productId)), title.product);
      assert.equal(await evaluate(`state.gate4ProductSmmV523.byProduct.p1.content.ideas.find(idea => idea.id === '${productId}').scheduledDate`), date);
      assert.deepEqual(await evaluate("ideaTitleTest.requests.map(({ project, domain, request_scope }) => [domain, project.scope, project.productId, project.message, Object.hasOwn(project, 'workflow'), request_scope.split('|').slice(2).join('|')])"),
        [["company_content_idea", "company", "", "Сообщение компании об авторских вещах", true, "company_content_idea|discover"],
          ["product_content_idea", "product", "p1", "Сообщение P1 о выборе декора", false, "product_content_idea|p1|discover"]]);
      assert.deepEqual(await evaluate(`(() => {
        const request = ideaTitleTest.requests[1].project;
        const facts = g4SmmCompanyIdeaFacts("product", guruV194Product("p1", state));
        const plan = document.querySelector('[data-gate-scope="product"] > [data-g4-message-scope="product"] + [data-g4-platform-v1="smm"]');
        return [JSON.stringify(request.facts) === JSON.stringify(facts), Object.keys(facts).every(key => ["audience","problem","offer","demand","observations"].includes(key)),
          Boolean(plan?.querySelector('[data-g4-product-plan-v1="p1"]')),
          document.querySelector('${productRow} [data-g4-smm-company-message]')?.textContent === request.message,
          JSON.stringify(ideaTitleTest.requests[0].project.facts) === JSON.stringify(g4SmmCompanyIdeaFacts())];
      })()`), [true, true, true, true, true]);
      console.log("PASS product plan forms ideas through the company mechanism with the product message, JTBD and phrases into its own store");
      await changeProduct("p2");
      await wait(`document.querySelector('[data-g4-product-plan-v1="p2"]')`);
      assert.deepEqual(await evaluate(`[document.querySelector('[data-gate-scope="product"]').textContent.includes('${title.product}'),
        document.querySelector('[data-g4-product-plan-v1="p2"] [data-g4-smm-format-row-v298="${format}"] [data-g4-smm-company-message]')?.textContent]`),
        [false, "Отдельное сообщение P2"]);
      await changeProduct("p1");
      await openProduct();
      await evaluate("ideaTitleTest.consent = false; true");
      const before = await evaluate("state.gate4ProductSmmV523.byProduct.p1.content.ideas.length");
      await click(productRow + " [data-g4-smm-company-topic]");
      await evaluate(`document.querySelector('${productRow} [data-g4-smm-company-topic]').click(); true`);
      const addControl = await evaluate(`document.querySelector('${productRow} [data-g4-smm-company-idea-add]')?.disabled === false`);
      if (addControl) await click(productRow + " [data-g4-smm-company-idea-add]");
      assert.deepEqual(await evaluate("[state.gate4ProductSmmV523.byProduct.p1.content.ideas.length, ideaTitleTest.requests.length]"), [before, 2]);
      await evaluate("ideaTitleTest.consent = true; true");
      assert.equal(await evaluate("guruQueueWorkspaceSave({ durable:true })"), true);
      await evaluate("showLauncher(); true");
      const timeOrigin = await evaluate("performance.timeOrigin");
      await page.call("Page.reload");
      await wait("performance.timeOrigin !== " + timeOrigin + " && document.readyState === 'complete' && typeof g4MessageModel === 'function'");
      await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
      await evaluate("rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); true");
      assert.equal(await evaluate("openProject('message-synthetic-a')"), true);
      await evaluate("guruNavigateToGate('gate-4'); true");
      await openProduct();
      assert.deepEqual(await Promise.all([text(companyTitle(companyId)), text(companyCalendar(companyId)), text(productTitle(productId)), text(productDay(productId))]),
        [title.company, title.company, title.product, title.product]);
      assert.deepEqual(await evaluate(`state.gate4SmmContentV299.ideas.filter(idea => ['${study.legacy}', '${study.draft}'].includes(idea.id))
        .map(idea => [idea.name, idea.insight])`),
        [["Идея №1", "От эскиза до готового изделия. Затем показать детали."], ["Идея №2", "Короткая запись"]]);
      assert.equal(await evaluate(`state.gate4ProductSmmV523.byProduct.p1.content.ideas.find(idea => idea.id === '${study.oldProduct}').name`), "P1");
      console.log("PASS one named idea per request in both scopes, inline metadata, calendar and bank sync, legacy preservation, scope guards and durable reopen");
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    if (process.env.GURU_IDEA_DISCLOSURE_BROWSER === "1") {
      const plan = '[data-g4-platform-scope-v1="company"][data-g4-platform-v1="smm"]';
      const ids = await evaluate(`(() => {
        const ids = ['Первая идея', 'Вторая идея'].map(name => {
          const idea = g4SmmCreateIdeaV299('', { primaryTaskFormatId: 'g4-smm-format-v298-1', insight: name });
          idea.name = name;
          return idea.id;
        });
        nowGuideMarkWorkspaceChanged();
        renderGate();
        return ids;
      })()`);
      const [first, second] = ids.map(id => `${plan} [data-g4-smm-idea-card-v299="${id}"]`);
      const heading = first + ' > [data-g1-collapse]';
      const toggle = ' button.g4-smm-idea-collapse-mark-v343';
      const overlay = '.g4-smm-idea-focus-shade, [data-g4-smm-company-idea-card][popover]';
      const note = first + ' [data-g4-smm-idea-field-v299="digestionNotes"]';
      const open = selector => `document.querySelector('${selector} > .g1-card-body')?.checkVisibility()`;
      await click(plan + " > summary");
      await wait(`document.querySelector('${heading}')?.checkVisibility()`);
      for (const width of [1440, 420]) {
        await page.call("Emulation.setDeviceMetricsOverride", { width, height: 900, deviceScaleFactor: 1, mobile: false });
        const measure = () => evaluate(`(() => {
          const card = document.querySelector('${first}');
          const sibling = document.querySelector('${second}');
          const box = card.getBoundingClientRect();
          return { x: box.x, width: box.width, height: box.height,
            distance: sibling.getBoundingClientRect().top - box.top,
            overlay: Boolean(document.querySelector('${overlay}')), role: card.getAttribute('role') };
        })()`);
        const before = await measure();
        await click(heading);
        await wait(open(first));
        const after = await measure();
        assert.equal(after.overlay, false);
        assert.equal(after.role, null);
        assert.equal(after.x, before.x);
        assert.equal(after.width, before.width);
        assert.ok(after.height > before.height && after.distance > before.distance, "Card must expand inside the list");
        await click(second + toggle);
        await wait(open(second));
        await click(plan + ' .g4-promotion-priority > strong');
        assert.equal(await evaluate(open(first) + " && " + open(second)), true);
        await evaluate(`document.querySelector('${first + toggle}').focus(); true`);
        await page.call("Input.dispatchKeyEvent", { type: "keyDown", key: " ", code: "Space", text: " ", windowsVirtualKeyCode: 32 });
        await page.call("Input.dispatchKeyEvent", { type: "keyUp", key: " ", code: "Space", windowsVirtualKeyCode: 32 });
        await wait(`!${open(first)}`);
        assert.equal(await evaluate(open(second)), true);
        await click(second + toggle);
        await wait(`!${open(second)}`);
        console.log(`PASS inline idea cards at ${width}px, header, keyboard and independent disclosures`);
      }
      await click(first + toggle);
      await evaluate(`(() => {
        const field = document.querySelector('${note}');
        field.value = 'Сохранённая заметка';
        field.dispatchEvent(new Event('input', { bubbles: true }));
      })()`);
      assert.equal(await evaluate("guruQueueWorkspaceSave({durable:true})"), true);
      await evaluate("showLauncher(); true");
      const timeOrigin = await evaluate("performance.timeOrigin");
      await page.call("Page.reload");
      await wait("performance.timeOrigin !== " + timeOrigin + " && document.readyState === 'complete' && typeof g4MessageModel === 'function'");
      await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
      await evaluate("rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); true");
      assert.equal(await evaluate("openProject('message-synthetic-a')"), true);
      await evaluate("guruNavigateToGate('gate-4'); true");
      await wait(open(first));
      assert.equal(await evaluate(open(second)), false);
      assert.equal(await evaluate(`document.querySelector('${note}').value`), "Сохранённая заметка");
      assert.equal(await evaluate(`Boolean(document.querySelector('${overlay}'))`), false);
      console.log("PASS inline disclosure and edited note survive reopening");
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    if (process.env.GURU_CONTENT_VOLUME_BROWSER === "1") {
      const plan = '[data-g4-smm-company-period]';
      const visualization = '[data-g4-smm-company-visualization]';
      const progress = '[data-g4-promotion-progress]';
      const readMetrics = `[...document.querySelectorAll('[data-gate-scope="company"] ${progress}')].map(panel => [
        Number(panel.firstElementChild.textContent.match(/\\d+/)[0]),
        ...[...panel.querySelectorAll(':scope > div')].map(row => [...row.querySelectorAll('b')].map(value => parseInt(value.textContent, 10))),
      ])`;
      const verify = async (total, company, product) => {
        const expected = [total, company, product];
        const both = JSON.stringify([expected, expected]);
        await wait(`JSON.stringify(${readMetrics}) === '${both}'`);
        assert.deepEqual(await evaluate(readMetrics), [expected, expected]);
        assert.equal(await evaluate(`document.querySelector('${plan} .g4-promotion-priority + ${progress}') !== null &&
          document.querySelector('${visualization} ${progress}') !== null`), true);
      };
      const change = (selector, value) => evaluate(`(() => {
        const field = document.querySelector(${JSON.stringify(selector)});
        field.value = ${JSON.stringify(value)};
        field.dispatchEvent(new Event('change', { bubbles: true }));
        return true;
      })()`);
      const log = message => console.log("PASS content volume: " + message);
      await verify(6, [2, 0, 0, 2, 0], [4, 0, 0, 4, 0]);
      await click(plan + ' [data-g4-promotion-priority="all"]');
      await verify(6, [2, 0, 0, 2, 0], [4, 0, 0, 4, 0]);
      const fixtureData = await evaluate(`(() => {
        const today = g4SmmTodayV299();
        const future = new Date();
        future.setDate(future.getDate() + 7);
        const nextWeek = g4SmmTodayV299(future);
        const format = 'g4-smm-format-v298-2';
        const companyIdea = g4SmmCreateIdeaV299('', { primaryTaskFormatId: format, insight: 'Синтетическая идея' });
        const additionalIdea = g4SmmCreateIdeaV299('', { primaryTaskFormatId: format, insight: 'Только идея' });
        additionalIdea.scheduledDate = today;
        const article = gate1BlogNewArticleV304();
        Object.assign(article, { title: 'Материал SEO', summary: 'Описание', publication_date: today,
          public_url: 'https://volume.test/seo', reading_minutes: '4',
          toc: [{ id: 'content-volume-toc', title: 'Глава' }], faq: [{ id: 'content-volume-faq', question: 'Что?', answer: 'Ответ' }],
          author: { name: 'Редактор', role: 'Автор' } });
        gate1BlogStoreV304(state).articles.push(article);
        state.gate4SmmContentV299.publications.push(
          { id: 'volume-seo-mirror', formatId: 'g4-smm-format-v298-4', link: article.public_url, status: 'ready', date: today },
          { id: 'volume-next-week', formatId: format, status: 'ready', date: nextWeek },
          { id: 'volume-activity', formatId: 'paidSearch', status: 'published', date: today },
        );
        for (const id of ['p1','p2']) {
          const bucket = g4ProductSmmStoreV523(id);
          bucket.content.publications.push({ id: 'volume-product-' + id, productId: id, formatId: format,
            status: id === 'p1' ? 'ready' : 'published', date: today, title: 'Публикация только продукта ' + id });
        }
        nowGuideMarkWorkspaceChanged();
        renderGate();
        return { idea: companyIdea.id, article: article.id, today };
      })()`);
      await verify(6, [2, 1, 50, 1, 0], [4, 2, 50, 2, 1]);
      assert.equal(await evaluate(`[...document.querySelectorAll('[data-gate-scope="company"] ${plan}, [data-gate-scope="company"] ${visualization}')].every(node =>
        !node.textContent.includes('Публикация только продукта'))`), true);
      log("bound SEO deduplication, exclusion of draft ideas and campaigns, aggregation of two products");

      const card = '[data-g4-smm-idea-card-v299="' + fixtureData.idea + '"]';
      await click(card + ' [data-g4-smm-idea-convert-v299]');
      await verify(6, [2, 1, 50, 1, 0], [4, 2, 50, 2, 1]);
      await click(card + ' [data-g4-smm-workflow-mode-v342="edit"]');
      const publication = await evaluate(`state.gate4SmmContentV299.publications.find(row => row.sourceIdeaId === '${fixtureData.idea}').id`);
      const field = key => `[data-g4-smm-publication-id-v299="${publication}"][data-g4-smm-publication-field-v299="${key}"]`;
      await change(field("date"), fixtureData.today);
      await change(field("status"), "ready");
      await verify(6, [2, 2, 100, 0, 0], [4, 2, 50, 2, 1]);
      await change(field("status"), "published");
      await verify(6, [2, 2, 100, 0, 1], [4, 2, 50, 2, 1]);
      await evaluate("window.confirm = () => true; true");
      await click(card + ' [data-g4-smm-company-delete-idea]');
      await verify(6, [2, 1, 50, 1, 0], [4, 2, 50, 2, 1]);
      assert.equal(await evaluate(`state.gate4SmmContentV299.publications.some(row => row.id === '${publication}')`), false);
      log("native creation, readiness, publication confirmation and deletion update both views");

      // The product plan shows its publications without ideas in the common visualization.
      const productVisual = '[data-g4-product-plan-v1="p1"][data-g4-smm-visualization-block]';
      const productOrphan = productVisual + ' [data-g4-smm-orphan-publications-v324] [data-g4-smm-publication-card-v299="volume-product-p1"]';
      await evaluate(`document.querySelector('${productVisual}').open = true`);
      await wait(`document.querySelector('${productOrphan}')`);
      await click(productOrphan + ' [data-g4-smm-publication-mode-v328="edit"]');
      const productStatus = '[data-g4-smm-publication-id-v299="volume-product-p1"][data-g4-smm-publication-field-v299="status"]';
      await wait(`document.querySelector('${productStatus}') && !document.querySelector('${productStatus}').closest('fieldset')?.disabled`);
      await change(productStatus, "published");
      await verify(6, [2, 1, 50, 1, 0], [4, 2, 50, 2, 2]);
      assert.equal(await evaluate("state.gate4ProductSmmV523.byProduct.p1.content.publications.find(row => row.id === 'volume-product-p1').status"), "published");
      log("an edit in the product plan updates the common statistics");

      const periodCount = '[data-gate-scope="company"] [data-g4-smm-period-count-v304]';
      const periodUnit = '[data-gate-scope="company"] [data-g4-smm-period-unit-v304]';
      await change(periodUnit, "month");
      assert.deepEqual(await evaluate(`(${readMetrics}).map(([total, company, product]) =>
        [total, company[0], product[0]])`), [[26, 10, 16], [26, 10, 16]]);
      await change(periodUnit, "week");
      await change(periodCount, "2");
      await verify(12, [5, 2, 40, 3, 0], [7, 2, 29, 5, 2]);
      assert.equal(await evaluate("guruQueueWorkspaceSave({durable:true})"), true);
      await evaluate("showLauncher(); true");
      const timeOrigin = await evaluate("performance.timeOrigin");
      await page.call("Page.reload");
      await wait("performance.timeOrigin !== " + timeOrigin + " && document.readyState === 'complete' && typeof g4MessageModel === 'function'");
      await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
      await evaluate("rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();true");
      assert.equal(await evaluate("openProject('message-synthetic-a')"), true);
      await evaluate("guruNavigateToGate('gate-4'); true");
      await verify(12, [5, 2, 40, 3, 0], [7, 2, 29, 5, 2]);
      await change(periodCount, "1");
      await verify(6, [2, 1, 50, 1, 0], [4, 2, 50, 2, 2]);
      assert.deepEqual(await evaluate(`[state.gate4SmmContentV299.publications.some(row => row.id === 'volume-next-week'),
        state.gate1BlogV304.articles.some(row => row.id === '${fixtureData.article}'),
        state.gate4SmmContentV299.publications.some(row => row.id === '${publication}')]`), [true, true, false]);
      log("period change, saved results, durable reopen and history preserved");

      assert.deepEqual(await evaluate(`(() => {
        const workspace = structuredClone(state);
        const card = workspace.gates.find(gate => gate.id === 'gate-1').cards.find(row => row.id === 'card-25');
        const page = { id: 'volume-legacy-page', title: 'SEO заголовок', description: 'SEO описание',
          contextFields: { blogDate: g4SmmTodayV299() } };
        card.pageRows = [card.pageRows[0] || { id: 'volume-hub' }, page];
        megaPlatformSetUrl('custom', 'audit:' + page.id, 'https://volume.test/legacy', workspace);
        const before = JSON.stringify(workspace);
        const { company } = g4CompanyPromotionProgress(workspace.gate4SmmContentV299, workspace.gate4SmmStrategyV298, { workspace });
        return [company.created, company.published, JSON.stringify(workspace) === before];
      })()`), [2, 0, true]);
      log("legacy article readiness reads the canonical URL without mutating the workspace");
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    if (process.env.GURU_PROMOTION_DISCLOSURE_BROWSER === "1") {
      const summaryTable = '[data-g4-smm-company-visualization] .g4-smm-summary-table-v346';
      await evaluate("document.querySelector('[data-g4-smm-visualization-block]').open = true");
      await wait(`document.querySelector('${summaryTable} .g4-promotion-control summary')?.checkVisibility()`);
      for (const width of [1440, 420]) {
        await page.call("Emulation.setDeviceMetricsOverride", { width, height: 900, deviceScaleFactor: 1, mobile: false });
        const rows = await evaluate(`(async () => {
          const nextFrame = () => new Promise(requestAnimationFrame);
          await nextFrame();
          const table = document.querySelector('${summaryTable}');
          const viewport = table.parentElement;
          // On a narrow screen, scroll the table to the rightmost column before clicking.
          viewport.scrollLeft = viewport.scrollWidth;
          const horizontalBounds = node => {
            const { x, width } = node.getBoundingClientRect();
            return [x, width];
          };
          const measure = summary => ({
            horizontal: {
              page: [window.scrollX, document.documentElement.scrollWidth],
              viewport: [...horizontalBounds(viewport), viewport.scrollLeft, viewport.scrollWidth],
              table: horizontalBounds(table),
              headers: [...table.tHead.rows[0].cells].map(horizontalBounds),
              summary: horizontalBounds(summary),
            },
            height: summary.closest('tr').getBoundingClientRect().height,
          });
          const results = [];
          for (const summary of table.querySelectorAll('.g4-promotion-control > summary')) {
            const disclosure = summary.parentElement;
            const before = measure(summary);
            summary.click();
            await nextFrame();
            const expanded = measure(summary);
            const descriptionVisible = disclosure.open && disclosure.querySelector('p').checkVisibility();
            summary.click();
            await nextFrame();
            results.push({ label: summary.textContent, before, expanded, descriptionVisible,
              closed: measure(summary), collapsed: !disclosure.open });
          }
          return results;
        })()`);
        assert.ok(rows.length > 0, "No training and control recommendations");
        if (width === 420) assert.ok(rows[0].before.horizontal.viewport[2] > 0, "Narrow table must exercise horizontal scrolling");
        for (const { label, before, expanded, descriptionVisible, closed, collapsed } of rows) {
          const scenario = `${width}px, ${label}`;
          assert.deepEqual(expanded.horizontal, before.horizontal, `Expansion shifted the table at ${scenario}`);
          assert.ok(descriptionVisible && expanded.height > before.height, `Expected vertical expansion at ${scenario}`);
          assert.ok(collapsed, `Expected closed disclosure at ${scenario}`);
          assert.deepEqual(closed, before, `Collapse shifted the table at ${scenario}`);
        }
        console.log(`PASS vertical training and control disclosure at ${width}px (${rows.length} rows)`);
      }
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    if (process.env.GURU_PRODUCT_PLAN_BROWSER === "1") {
      const legacySettings = { fields: { budget: "5412" }, legalUnavailable: false };
      const archivedSettings = () => evaluate("g4PaidSmmStoreV1('p1')?.platforms?.meta");
      await evaluate(`g4PaidSmmStoreV1("p1", state, true).platforms.meta = ${JSON.stringify(legacySettings)}; true`);
      const checkProductWorkspace = () => evaluate(`(() => {
        const product = document.querySelector('[data-gate-scope="product"]');
        const company = document.querySelector('[data-gate-scope="company"]');
        const launch = g4CampaignLaunchCenterHtml({ omitPicker: true });
        return {
          standaloneTools: Boolean(product.querySelector('[data-g4five-product-v523], .g4five-map-v523')),
          standaloneProductBlog: Boolean(product.querySelector('[data-gate4-blog-scope="product"]')),
          recommendations: [...product.querySelectorAll('summary')].some(node => node.textContent === 'Рекомендации по работе с инструментами'),
          platformGroups: [...product.querySelectorAll('[data-g4-platform-v1]')].map(node => node.dataset.g4PlatformV1),
          launchHasStandaloneTools: /Инструменты продукта|g4five-product-v523/.test(launch),
          launchHasPlan: launch.includes('data-g4-product-plan-v1'),
          companyExplanations: company.querySelectorAll('[data-g4-stage-explanation-v297]').length,
          sharedExplanation: Boolean(g3ProductJourneyStageExplanationHtmlV296('aware')),
          retiredSource: g0MarketingSourceForRowV1("channels", { platform: "Google Ads", type: "Search" }),
          retiredCalendarTarget: g4FiveCalendarTool("google_search", "p1"),
          retainedTargets: [
            g4FiveCalendarTool("yandex_search", "p1"),
            g0MarketingFindTarget({ gate: "gate-4", tool: "yandex_search", productId: "p1" })?.dataset.g4fiveToolV523,
            g3ProductJourneyFindSource({ kind: "gate4-product-stage", productId: "p1", stage: "aware" })?.dataset.g4SmmCompanyDirection,
            g3ProductJourneyFindSource({ kind: "gate4-product-stage", productId: "p1", stage: "act" })?.dataset.g4SmmCompanyDirection
          ]
        };
      })()`);
      const expectedProductWorkspace = { standaloneTools: false, standaloneProductBlog: false, recommendations: false, platformGroups: ["smm"],
        launchHasStandaloneTools: false, launchHasPlan: true, companyExplanations: 5, sharedExplanation: true,
        retiredSource: null, retiredCalendarTarget: "", retainedTargets: ["yandex_search", "yandex_search", "discover", "consider"] };
      assert.deepEqual(await checkProductWorkspace(), expectedProductWorkspace);
      assert.deepEqual(await archivedSettings(), legacySettings);
      const company = '[data-g4-platform-scope-v1="company"][data-g4-platform-v1="smm"]';
      const product = '[data-g4-platform-scope-v1="product"][data-g4-platform-v1="smm"]';
      assert.equal(await evaluate(`(() => {
        const node = g0MarketingFindTarget({ gate: "gate-4", tool: "yandex_search", productId: "p1" });
        g3ProductJourneyRevealSource(node);
        return node.checkVisibility() && node.closest('[data-g4-product-tool-slot-v1="paidSearch"]') !== null;
      })()`), true, "Gate 0 can reveal a retained product editor before an idea exists");
      const calendarDate = await evaluate(`(() => {
        const date = g6CalendarShift(g6CalendarClock(state).day, -20);
        (state.gate6Calendar ||= {}).entries = [
          { id: "retained-search-event", title: "Синтетическое действие Поиска", date, productIds: ["p1"],
            type: "review", status: "planned", repeat: "yearly", history: [], tool: "yandex_search" },
          { id: "retired-google-event", title: "Сохранённое действие Google", date, productIds: ["p1"],
            type: "review", status: "planned", repeat: "none", history: [], tool: "google_search" }
        ];
        g6CalendarLinkedOccurrence = { workspace: state, gate: "gate-4", productId: "p1", id: "retained-search-event", date };
        guruInvalidateGateViewCache(); renderGate();
        return date;
      })()`);
      assert.equal(await evaluate(`Boolean(document.querySelector('${product} [data-g4-product-tool-slot-v1="paidSearch"] [data-g4-calendar-tool="yandex_search"][data-product-id="p1"] [data-g6-linked-event="retained-search-event"][data-g6-linked-date="${calendarDate}"]'))`), true);
      assert.equal(await evaluate(`Boolean(document.querySelector('${product} [data-g4-calendar-tool="google_search"]'))`), false);
      await evaluate(`(() => {
        const bucket = g4ProductSmmStoreV523("p1");
        const format = bucket.strategy.formats[0];
        bucket.content.ideas.push(g4SmmNewIdeaV299("", { name: "Синтетическая идея P1", insight: "Показать выбор декора",
          messageStageV1: "discover", primaryTaskFormatId: format.id, productId: "p1" }, bucket.strategy));
        guruInvalidateGateViewCache(); renderGate(); return true;
      })()`);
      await wait(`document.querySelector('${product} [data-g4-product-plan-v1="p1"] [data-g4-smm-company-period]')`);
      const snapshot = () => evaluate(`JSON.stringify([state.gate4SmmStrategyV298, state.gate4SmmContentV299])`);
      const companyData = await snapshot();
      const shape = selector => evaluate(`(() => {
        const root = document.querySelector('${selector}');
        return { count: root.querySelector(':scope > summary .g2sb-progress')?.textContent,
          afterMessage: root.previousElementSibling?.matches('[data-g4-message-scope]'),
          visualization: root.nextElementSibling?.matches('[data-g4-smm-visualization-block]'),
          tabs: [...root.querySelectorAll('.g4-promotion-priority-tabs button')].map(node => node.textContent),
          base: root.querySelectorAll('[data-g4-promotion-base]').length,
          period: Boolean(root.querySelector('[data-g4-smm-period-count-v304]') && root.querySelector('[data-g4-smm-period-unit-v304]')),
          progress: Boolean(root.querySelector('[data-g4-promotion-progress]')),
          directions: [...root.querySelectorAll('[data-g4-smm-company-direction]')].map(node => node.dataset.g4SmmCompanyDirection),
          heads: [...root.querySelectorAll('[data-g4-smm-company-direction] > .g4-smm-table-wrap-v298 thead')].map(node => node.textContent.replace(/\\s+/g, ' ').trim()) };
      })()`);
      assert.deepEqual(await shape(product), await shape(company));
      assert.deepEqual(await evaluate(`(() => {
        const plan = document.querySelector('${product}');
        const message = stage => g4MessageChoices(g4MessageRecord({ scope: "product", productId: "p1" })).find(line => line.stage === stage)?.text || "Сообщение не выбрано";
        const cells = [...plan.querySelectorAll('[data-g4-smm-company-direction]')].map(section =>
          [section.dataset.g4SmmCompanyDirection, section.querySelector('[data-g4-smm-company-message], [data-g4-promotion-message]')?.textContent]);
        return [cells.every(([stage, text]) => !text || text === message(stage)),
          /Продукт \\/ Услуга · 100%/.test(plan.querySelector('[data-g4-promotion-progress]').textContent),
          !/Компания · 40%/.test(plan.querySelector('[data-g4-promotion-progress]').textContent),
          plan.textContent.includes("Синтетическая идея P1"), !document.querySelector('${company}').textContent.includes("Синтетическая идея P1")];
      })()`), [true, true, true, true, true]);
      const companyVisual = () => evaluate(`document.querySelector('[data-gate-scope="company"] [data-g4-smm-company-visualization]').textContent`);
      const companyVisualBefore = await companyVisual();
      const doomed = await evaluate(`(() => {
        const bucket = g4ProductSmmStoreV523("p1");
        const idea = g4SmmNewIdeaV299("", { name: "Удаляемая идея P1", insight: "Временная идея", messageStageV1: "discover",
          primaryTaskFormatId: bucket.strategy.formats[0].id, productId: "p1" }, bucket.strategy);
        idea.publicationId = "doomed-publication-p1";
        bucket.content.ideas.push(idea);
        bucket.content.publications.push({ id: "doomed-publication-p1", productId: "p1", sourceIdeaId: idea.id, status: "ready", title: "Публикация удаляемой идеи" });
        guruInvalidateGateViewCache(); renderGate(); return idea.id;
      })()`);
      await evaluate("window.confirm = () => true; true");
      await click(`${product} [data-g4-smm-idea-card-v299="${doomed}"] [data-g4-smm-company-delete-idea]`);
      await wait(`!state.gate4ProductSmmV523.byProduct.p1.content.ideas.some(idea => idea.id === '${doomed}')`);
      assert.equal(await companyVisual(), companyVisualBefore, "company visualization changed by a product deletion");
      assert.equal(await snapshot(), companyData, "company data changed by a product deletion");
      await click(product + ' .g4-promotion-priority-tabs [data-g4-promotion-priority="all"]');
      assert.deepEqual(await evaluate(`['${product}', '${company}'].map(root =>
        document.querySelector(root + ' .g4-promotion-priority-tabs [aria-pressed="true"]')?.dataset.g4PromotionPriority)`), ["all", "base"]);
      // Stage 2: planning controls of the visualization and promotion rows stay inside the product.
      await evaluate(`(() => {
        const store = (state.gate4Production ||= {}).messagingV1 ||= { company: null, byProduct: {} };
        store.byProduct ||= {};
        store.byProduct.p1 = { ...(store.byProduct.p1 || {}), stagesV8: { ...(store.byProduct.p1?.stagesV8 || {}),
          consider: { selected: 0, variants: [{ text: "Синтетический выбор P1" }] } } };
        guruInvalidateGateViewCache(); renderGate(); return true;
      })()`);
      const visual = '[data-g4-smm-visualization-block][data-g4-product-plan-v1="p1"]';
      await wait(`document.querySelector('${visual}')`);
      await evaluate(`document.querySelector('${visual}').open = true; document.querySelector('${product}').open = true`);
      const companyWeek = await evaluate("state.gate4SmmContentV299.calendarWeekStart || ''");
      const nextWeek = await evaluate(`(() => {
        const field = document.querySelector('${visual} [data-g4-promotion-week]');
        const value = field.tagName === 'SELECT' ? [...field.options].map(option => option.value).find(item => item && item !== field.value) : '2026-12-14';
        field.value = value; field.dispatchEvent(new Event('change', { bubbles: true })); return value;
      })()`);
      await wait(`state.gate4ProductSmmV523.byProduct.p1.content.calendarWeekStart === g4SmmWeekStartIsoV322('${nextWeek}')`);
      assert.equal(await evaluate("state.gate4SmmContentV299.calendarWeekStart || ''"), companyWeek);
      await click(visual + ' [data-g4-promotion-filter="paid"]');
      assert.deepEqual(await evaluate(`[document.querySelector('${visual} [data-g4-promotion-filter="paid"]')?.getAttribute('aria-pressed'),
        document.querySelector('[data-gate-scope="company"] [data-g4-promotion-filter="paid"]')?.getAttribute('aria-pressed')]`), ["true", "false"]);
      await click(visual + ' [data-g4-promotion-filter=""]').catch(() => evaluate("g4CompanyPromotionFilter = { projectId: '', kind: '' }; true"));
      await click(product + ' .g4-promotion-priority-tabs [data-g4-promotion-priority="all"]');
      const searchRow = product + ' [data-g4-promotion-row="paidSearch"]';
      await click(searchRow + ' [data-g4-promotion-topic]');
      await click(searchRow + ' [data-g4-promotion-plan]');
      await wait(`state.gate4ProductSmmV523.byProduct.p1.content.ideas.some(idea => idea.promotionRowId === 'paidSearch')`);
      assert.deepEqual(await evaluate(`(() => {
        const idea = state.gate4ProductSmmV523.byProduct.p1.content.ideas.find(row => row.promotionRowId === 'paidSearch');
        return [idea.productId, idea.messageTextV1, idea.messageStageV1,
          state.gate4SmmContentV299.ideas.some(row => row.id === idea.id),
          Boolean(document.querySelector('${product} [data-g4-smm-idea-card-v299="' + idea.id + '"]'))];
      })()`), ["p1", "Синтетический выбор P1", "consider", false, true]);
      assert.equal(await snapshot(), companyData, "company data changed by product planning controls");
      console.log("PASS product plan stage 2: own week, filter and promotion activity with the product message");
      // Stage 3: paid rows open the product's own campaign editors, docked like the company editor.
      const searchIdea = await evaluate("state.gate4ProductSmmV523.byProduct.p1.content.ideas.find(row => row.promotionRowId === 'paidSearch').id");
      const paidCard = `${product} [data-g4-promotion-card][data-g4-smm-idea-card-v299="${searchIdea}"]`;
      await evaluate(`(() => { const card = document.querySelector('${paidCard}'); card.open = true; return true; })()`);
      await wait(`document.querySelector('${paidCard} [data-g4-promotion-paid-dock] [data-g4-promotion-tools="paidSearch"]')`);
      assert.deepEqual(await evaluate(`(() => {
        const plan = document.querySelector('${product}');
        const others = [...document.querySelectorAll('[data-g4-platform-scope-v1="product"]:not([data-g4-platform-v1="smm"])')];
        const moved = '[data-g4five-tool-v523="yandex_search"], [data-g4five-nav-row-v545="media_yandex"], [data-g4five-nav-row-v545="paid_vk"], [data-g4five-tool-v523="retargeting"], [data-g4five-tool-v523="vk_retargeting"]';
        return [Boolean(plan.querySelector('[data-g4-product-tool-slot-v1="paidReach"] [data-g4five-nav-row-v545="media_yandex"]')),
          others.some(group => group.querySelector(moved)),
          /Синтетический выбор P1/.test(document.querySelector('${paidCard} [data-g4-promotion-context]')?.textContent || ''),
          Boolean(document.querySelector('[data-gate-scope="company"] [data-g4-product-tool-slot-v1]'))];
      })()`), [true, false, true, false]);
      assert.equal(await snapshot(), companyData, "company data changed by product tools");
      console.log("PASS product plan stage 3: Search, RSYA/VK and retargeting editors of the product in the paid rows, product message in the paid context");
      const companyCount = await evaluate("state.gate4SmmStrategyV298.planningPeriod.count");
      await evaluate(`(() => {
        const field = document.querySelector('${product} [data-g4-smm-period-count-v304]');
        field.value = "3"; field.dispatchEvent(new Event("change", { bubbles: true })); return true;
      })()`);
      await wait("state.gate4ProductSmmV523.byProduct.p1.strategy.planningPeriod.count === 3");
      assert.equal(await evaluate("state.gate4SmmStrategyV298.planningPeriod.count"), companyCount);
      assert.equal(await snapshot(), companyData, "company plan data changed by product actions");
      assert.equal(await evaluate("guruQueueWorkspaceSave({durable:true})"), true);
      await evaluate("showLauncher(); true");
      const timeOrigin = await evaluate("performance.timeOrigin");
      await page.call("Page.reload");
      await wait("performance.timeOrigin !== " + timeOrigin + " && document.readyState === 'complete' && typeof g4MessageModel === 'function'");
      await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
      await evaluate("rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();true");
      assert.equal(await evaluate("openProject('message-synthetic-a')"), true);
      await evaluate("guruNavigateToGate('gate-4');true");
      await wait(`document.querySelector('${product} [data-g4-product-plan-v1="p1"] [data-g4-smm-company-period]')`);
      assert.deepEqual(await evaluate(`[state.gate4ProductSmmV523.byProduct.p1.strategy.planningPeriod.count,
        state.gate4ProductSmmV523.byProduct.p1.content.ideas.some(idea => idea.name === "Синтетическая идея P1"),
        JSON.stringify([state.gate4SmmStrategyV298, state.gate4SmmContentV299]) === ${JSON.stringify(companyData)},
        document.querySelector('${product} [data-g4-smm-period-count-v304]').value]`), [3, true, true, "3"]);
      assert.deepEqual(await checkProductWorkspace(), expectedProductWorkspace);
      assert.deepEqual(await archivedSettings(), legacySettings);
      assert.deepEqual(await evaluate('g6CalendarEntries().filter(row => ["retained-search-event", "retired-google-event"].includes(row.id)).map(row => row.id).sort()'),
        ["retained-search-event", "retired-google-event"]);
      console.log("PASS standalone product tools retired; existing data, company, exact retained links and product plan restored after reload");
      console.log("PASS product content plan: company structure, product message/progress/ideas, isolated priority and period, durable reopen");
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    if (process.env.GURU_SEO_CADENCE_BROWSER === "1") {
      const plan = '[data-g4-platform-scope-v1="company"][data-g4-platform-v1="smm"]';
      const volume = plan + ' [data-g4-smm-format-row-v298="g4-smm-format-v298-4"] [data-g4-promotion-volume]';
      const summary = '[data-g4-smm-company-visualization] [data-g4-smm-summary-format-focus-v346="g4-smm-format-v298-4"] td:nth-child(2)';
      const verify = async weeks => {
        await wait(`document.querySelector('${volume}') && document.querySelector('${summary}')`);
        assert.deepEqual(await evaluate(`[...document.querySelectorAll('${volume} > *')].map(node=>node.textContent)`),
          ["3 статьи в неделю", `${3 * weeks} за период`]);
        assert.equal(await evaluate(`document.querySelector('${summary}').textContent`), "3 статьи в неделю");
        assert.match(await evaluate("document.querySelector('[data-g4-promotion-coverage]').textContent"),
          new RegExp(`из ${6 * weeks} публикаций`));
      };
      await verify(1);
      await evaluate(`(() => {
        const field = document.querySelector('${plan} [data-g4-smm-period-count-v304]');
        field.value = "2";
        field.dispatchEvent(new Event("change", {bubbles:true}));
        return true;
      })()`);
      await verify(2);
      assert.equal(await evaluate("guruQueueWorkspaceSave({durable:true})"), true);
      await evaluate("showLauncher(); true");
      const timeOrigin = await evaluate("performance.timeOrigin");
      await page.call("Page.reload");
      await wait("performance.timeOrigin !== " + timeOrigin + " && document.readyState === 'complete' && typeof g4MessageModel === 'function'");
      await evaluate("Promise.resolve(window.guruLocalBundleReady).then(() => true)");
      await evaluate("rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();true");
      assert.equal(await evaluate("openProject('message-synthetic-a')"), true);
      await evaluate("guruNavigateToGate('gate-4');true");
      await verify(2);
      console.log("PASS SEO cadence and plan coverage for one and two weeks, including durable reopen");
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    if (process.env.GURU_PROMOTION_CONTRAST_BROWSER === "1") {
      const group = '[data-gate-scope="company"] .g4-promotion-priority-tabs';
      const plan = '[data-g4-platform-scope-v1="company"][data-g4-platform-v1="smm"]';
      await evaluate(`document.querySelector('${plan}').open = true`);
      await wait(`document.querySelector('${group}').checkVisibility()`);
      const sample = () => evaluate(`(() => {
        const tabs = [...document.querySelectorAll('${group} button')];
        const selected = tabs.filter(tab => tab.getAttribute('aria-pressed') === 'true');
        const background = node => {
          for (let parent = node; parent; parent = parent.parentElement) {
            const color = getComputedStyle(parent).backgroundColor;
            if (color !== 'rgba(0, 0, 0, 0)') return color;
          }
          return 'rgb(255, 255, 255)';
        };
        return selected.map(tab => ({ mode: tab.dataset.g4PromotionPriority, text: getComputedStyle(tab).color,
          fill: background(tab), otherFills: tabs.filter(other => other !== tab).map(background) }));
      })()`);
      const luminance = color => color.match(/\d+/g).slice(0, 3).map(Number).map(channel => channel / 255)
        .map(channel => channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4)
        .reduce((result, channel, index) => result + channel * [0.2126, 0.7152, 0.0722][index], 0);
      const contrast = (a, b) => {
        const values = [luminance(a) + 0.05, luminance(b) + 0.05];
        return Math.max(...values) / Math.min(...values);
      };
      for (const id of ["base", "improve", "scale", "all"]) {
        if (id !== "base") await click(`${group} [data-g4-promotion-priority="${id}"]`);
        const selected = await sample();
        assert.deepEqual(selected.map(tab => tab.mode), [id]);
        const [{ text, fill, otherFills }] = selected;
        assert.ok(contrast(text, fill) >= 4.5, `${id}: text ${text}, fill ${fill}, contrast ${contrast(text, fill).toFixed(2)}`);
        assert.ok(otherFills.every(other => contrast(fill, other) >= 3), `${id}: selected fill ${fill} against ${otherFills.join(", ")}`);
        console.log(`PASS priority ${id}, text contrast ${contrast(text, fill).toFixed(2)}:1`);
      }
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    if (process.env.GURU_PROMOTION_BENCH === "1") {
      console.log("Render benchmark", await evaluate(`(() => {
        function sample() {
          const start = performance.now();
          const template = document.createElement('template');
          template.innerHTML = gate4ProductionHtml();
          return performance.now() - start;
        }
        for (let i=0; i<5; i++) sample();
        const samples = Array.from({length:19}, sample).sort((a,b)=>a-b);
        return { build:GURU_BUILD_INFO.version, median:samples[9], p90:samples[17] };
      })()`));
      return;
    }
    assert.deepEqual(await evaluate(`(() => {
      const group = '[data-g4-platform-v1="smm"]';
      const company = document.querySelector('[data-gate-scope="company"] ' + group);
      const product = document.querySelector('[data-gate-scope="product"] ' + group);
      const tools = document.querySelector('[data-g4five-company-v523]');
      const seedBlog = window.GURU_SEED.gates.find(gate => gate.id === 'gate-1').cards.find(card => card.id === 'card-25');
      const blogPath = 'Gate 3 → Компания → Инструменты компании → Блог';
      const savedBlog = { ...seedBlog, instruction: 'Сохранённый текст' };
      return {
        headings: [company, product].map(node => node?.querySelector('summary strong')?.textContent),
        companyOrder: company?.previousElementSibling?.matches('[data-g4-message-scope="company"]'),
        companyStrategyCount: company?.querySelectorAll('[data-g4-smm-strategy-v298]').length,
        companyStrategyHeading: Boolean(company?.querySelector('[data-g4-smm-strategy-v298] > [data-g1-collapse]')),
        companyBlog: tools?.querySelector('[data-g4-promotion-tools="g4-smm-format-v298-4"] [data-gate4-blog-scope="company"]')?.querySelector('summary .g1-section-title')?.textContent,
        companyBlogCount: document.querySelectorAll('[data-gate4-blog-scope="company"]').length,
        companyBlogInPlan: Boolean(company?.querySelector('[data-gate4-blog-scope="company"]')),
        productBlogInSite: Boolean(document.querySelector('[data-g4-platform-scope-v1="product"][data-g4-platform-v1="site"] [data-gate4-blog-scope="product"]')),
        productTool: Boolean(product.content.querySelector(group + ' [data-g4five-nav-row-v545="organic_strategy"]')),
        pageHint: guruPageInstructionV2(savedBlog).includes(blogPath),
        seedHint: seedBlog.instruction.includes(blogPath),
        savedHint: savedBlog.instruction
      };
    })()`), {
      headings:["Контент-план · Компания","Контент-план"],
      companyOrder:true, companyStrategyCount:1, companyStrategyHeading:false, companyBlog:"Блог · Компания",
      companyBlogCount:1, companyBlogInPlan:true, productBlogInSite:true, productTool:true,
      pageHint:true, seedHint:true, savedHint:"Сохранённый текст"
    });
    assert.equal(await evaluate("[...document.querySelectorAll('[data-g4-message-scope]')].every(el=>!el.querySelector('details[open]'))"), true);
    const companyMessage = block("company");
    const companyHeader = companyMessage + " > summary";
    const companyBlog = '[data-g4five-company-v523] [data-gate4-blog-scope="company"]';
    const messageOpen = () => evaluate(`document.querySelector('${companyMessage}').open`);
    const messagePreference = `state.ui.disclosureOpenV512[guruDisclosureKeyV512(document.querySelector('${companyMessage}'))]`;

    assert.equal(await messageOpen(), true);
    assert.equal(await evaluate(`document.querySelector('${block("product")}').tagName`), "SECTION");
    await click(companyHeader);
    await wait(messagePreference + " === false");
    assert.equal(await evaluate(`document.querySelector('${companyMessage} > .g4-message-body').checkVisibility()`), false);
    await evaluate(`g4MessageRefresh(document.querySelector('${companyMessage}'), g4MessageModel('company', null)); true`);
    assert.equal(await messageOpen(), false);
    await evaluate(`document.querySelector('${companyHeader}').focus(); true`);
    await page.call("Input.dispatchKeyEvent", { type:"keyDown", key:" ", code:"Space", text:" ", windowsVirtualKeyCode:32 });
    await page.call("Input.dispatchKeyEvent", { type:"keyUp", key:" ", code:"Space", windowsVirtualKeyCode:32 });
    await wait(messagePreference + " === true");
    assert.equal(await messageOpen(), true);

    assert.equal(await evaluate(`(() => {
      const blog = document.querySelector('${companyBlog}');
      const newKey = guruDisclosureKeyV512(blog);
      const key = blog.dataset.uiKeeperKey;
      const parent = blog.parentElement;
      const after = blog.nextElementSibling;
      delete blog.dataset.uiKeeperKey;
      document.querySelector('[data-g4-platform-scope-v1=company][data-g4-platform-v1=smm] > .g4-platform-body-v1').append(blog);
      const oldKey = guruDisclosureKeyV512(blog);
      blog.dataset.uiKeeperKey = key;
      parent.insertBefore(blog, after);
      return oldKey === newKey;
    })()`), true);
    await click('[data-g4-platform-scope-v1=company][data-g4-platform-v1=smm] > summary');
    await evaluate(`(() => {
      const blog = nowGuideGate4Items().find(item=>item.kind==='gate4-blog' && item.scope==='company');
      nowGuideReveal34({...blog, gateId:'gate-4'});
      return true;
    })()`);
    await wait(`document.querySelector('${companyBlog} > summary').checkVisibility()`);
    if (await evaluate(`document.querySelector('${companyBlog}').open`)) await click(companyBlog + " > summary");
    await click(companyBlog + " > summary");
    await wait(`document.querySelector('${companyBlog}').open === true`);
    await click(companyBlog + " [data-gate1-blog-create-v304]");
    const savedArticleId = await evaluate(`(() => {
      const article = state.gate1BlogV304.articles.at(-1);
      const editor = document.querySelector('${companyBlog} [data-blog-id-v1="' + CSS.escape(article.id) + '"] [data-blog-field-v1="title"]');
      editor.value = 'Синтетическая статья компании';
      editor.dispatchEvent(new Event('input', {bubbles:true}));
      return article.id;
    })()`);
    assert.equal(await evaluate(`gate1BlogArticleV304(${JSON.stringify(savedArticleId)}).title`), "Синтетическая статья компании");
    await click('.g4-promotion-priority-tabs [data-g4-promotion-priority="base"]');
    await click('[data-g4-platform-scope-v1=company][data-g4-platform-v1=smm] > summary');
    console.log("PASS company blog in the article row, original preference key and editor; message disclosure");

    assert.equal(await evaluate("g4MessageModel('product',g4ProductPickSelected()).review[6].status"), "missing");
    await openDecision("company");
    await openDecision("product");
    assert.equal(await evaluate(`document.querySelector('${block("company")} [data-g4-message-preview]').textContent.includes('Посмотреть коллекцию')`), true);
    assert.equal(await evaluate(`document.querySelector('${block("product")} [data-g4-message-preview]').textContent.includes('Посмотреть коллекцию')`), false);
    assert.equal(await evaluate("document.querySelectorAll('.g4-message-source-row, .g4-message-original-list').length"), 0);
    assert.equal(await evaluate("document.querySelector('[data-g4-message-scope=company]').innerHTML.includes('domain-159.example.test')"), false);
    const sources = scope => block(scope) + ' [data-g4-message-lazy="sources"]';
    const openDetails = async selector => {
      await evaluate(`document.querySelector(${JSON.stringify(selector)}).open = true; true`);
      await wait(`document.querySelector(${JSON.stringify(selector + ' > [data-loaded]')})`);
    };
    const logic = scope => block(scope) + ' [data-g4-message-lazy="logic"]';
    await openDetails(logic("company"));
    const companyReview = block("company") + ' [data-g4-message-lazy="review"]';
    await evaluate(`document.querySelector('${companyReview} > summary').focus(); true`);
    await page.call("Input.dispatchKeyEvent", { type: "keyDown", key: " ", code: "Space", text: " ", windowsVirtualKeyCode: 32 });
    await page.call("Input.dispatchKeyEvent", { type: "keyUp", key: " ", code: "Space", windowsVirtualKeyCode: 32 });
    await wait(`document.querySelector('${companyReview} > [data-loaded]')`);
    assert.equal(await evaluate(`document.querySelectorAll('${companyReview} .g4-message-audit-list > details').length`), 10);
    assert.equal(await evaluate(`document.querySelectorAll('${companyReview} .g4-message-audit-list .status-pill').length`), 10);
    assert.equal(await evaluate(`document.querySelectorAll('${companyReview} [data-g4-message-source]').length`), 0);
    await openDetails(companyReview + ' [data-g4-message-lazy="criterion:3"]');
    const criteria = companyReview + ' [data-g4-message-lazy="criterion:3"]';
    assert.equal(await evaluate(`document.querySelectorAll('${criteria} h5').length`), 5);
    assert.match(await evaluate(`document.querySelector('${criteria} .g4-message-needed').textContent`), /Подкрепите её проверяемым примером/);
    assert(await evaluate(`document.querySelectorAll('${criteria} [data-g4-message-source]').length > 0`));
    await openDetails(logic("company"));
    await openDetails(sources("company"));
    const missingSources = scope => sources(scope) + ' details[data-ui-keeper-key$=":sources:empty"]';
    const verifySources = async (scope, mobile = false) => {
      const result = await evaluate(`(() => {
        const fold = document.querySelector('${sources(scope)}');
        const rows = [...fold.querySelectorAll('.g4-message-source-list > article')];
        const model = g4MessageModel('${scope}', ${scope === "company" ? "null" : "g4ProductPickSelected()"});
        const facts = g4MessageSourceEntries(model).filter(([id, fact]) => fact.value && !G4_MESSAGE_STRATEGY.includes(id));
        const divider = getComputedStyle(rows[0]).borderTopWidth;
        return {
          count: Number.parseInt(fold.querySelector('.g4-message-source-count').textContent),
          rows: rows.length,
          expected: facts.length,
          divider,
          toggle: getComputedStyle(fold.querySelector(':scope > summary'), '::after').transform !== 'none',
          matches: rows.every((row, index) => {
            const [id, fact] = facts[index];
            const head = row.querySelector('.g4-message-source-head');
            const [gate, title, status] = head.children;
            const button = title.querySelector('button');
            const indent = row.querySelector('.g4-message-source-value').getBoundingClientRect().left - row.getBoundingClientRect().left;
            return (Math.abs(indent - ${mobile ? 0 : 51}) < 1) && row.dataset.sourceFact === id &&
              (!fact.target || (gate.textContent === guruGateLabel(fact.target.gateId) && button.checkVisibility() &&
                button.textContent === fact.label && button.dataset.g4MessageSource === JSON.stringify(fact.target))) &&
              status.textContent.endsWith(g4MessageFactStatus(fact)) &&
              (${mobile} ? title.getBoundingClientRect().bottom <= gate.getBoundingClientRect().top :
                gate.getBoundingClientRect().right <= title.getBoundingClientRect().left &&
                title.getBoundingClientRect().right <= status.getBoundingClientRect().left) &&
              status.getBoundingClientRect().right <= row.getBoundingClientRect().right;
          }),
          missingClosed: fold.querySelector('details[data-ui-keeper-key$=":sources:empty"]')?.open === false
        };
      })()`);
      const { missingClosed, ...layout } = result;
      if (!mobile) assert.equal(missingClosed, true);
      assert(layout.rows > 0);
      assert.deepEqual(layout, { count:layout.expected, rows:layout.expected, expected:layout.expected,
        divider:"1px", toggle:true, matches:true });
    };
    const captureSources = async width => {
      if (!process.env.GURU_MESSAGE_CAPTURE) return;
      await evaluate(`document.querySelector('${sources("company")}').scrollIntoView({block:'start',behavior:'instant'}); true`);
      const screenshot = await page.call("Page.captureScreenshot", { format:"png" });
      writeFileSync(process.env.GURU_MESSAGE_CAPTURE + "-sources-" + width + ".png", Buffer.from(screenshot.data, "base64"));
    };
    await page.call("Emulation.setDeviceMetricsOverride", { width:1440, height:960, deviceScaleFactor:1, mobile:false });
    await verifySources("company");
    await openDetails(logic("product"));
    await openDetails(sources("product"));
    await verifySources("product");
    await captureSources(1440);
    assert.equal(await evaluate(`document.querySelector('${sources("company")}').textContent.includes('Полный список · 160')`), true);
    assert.equal(await evaluate(`document.querySelector('${sources("company")}').textContent.includes('Полный список · 125')`), true);
    assert.equal(await evaluate("document.querySelectorAll('.g4-message-original-list').length"), 0);
    await openDetails(sources("company") + ' [data-g4-message-lazy="list:competitors"]');
    await openDetails(sources("company") + ' [data-g4-message-lazy="list:demand"]');
    assert.equal(await evaluate("document.querySelectorAll('.g4-message-original-list > li').length"), 285);
    assert.equal(await evaluate(`document.querySelector('${sources("company")}').textContent.includes('domain-159.example.test')`), true);
    assert.equal(await evaluate(`document.querySelector('${sources("company")}').textContent.includes('Проверочная фраза 124')`), true);
    assert.equal(await evaluate("state.gate4Production.messagingV1 || null"), null);
    console.log("PASS compact preview, keyboard, ten statuses, 160 alternatives and 125 queries on demand");
    const stage = (scope, key = "discover") => block(scope) + ' [data-g4-message-stage="' + key + '"]';
    const focused = (scope, key) => evaluate(`Number(document.querySelector('${stage(scope, key)}').dataset.activeCard)`);
    const flow = stage("company") + " [data-stage-flow]";
    const captureFlow = async width => {
      if (!process.env.GURU_MESSAGE_CAPTURE) return;
      const opened = await evaluate(`(() => {
        const details = document.querySelector('${logic("company")}');
        const opened = details.open;
        details.open = false;
        document.querySelector('${block("company")}').scrollIntoView({block:'start',behavior:'instant'});
        return opened;
      })()`);
      const screenshot = await page.call("Page.captureScreenshot", { format:"png" });
      writeFileSync(process.env.GURU_MESSAGE_CAPTURE + "-" + width + ".png", Buffer.from(screenshot.data, "base64"));
      if (opened) await openDetails(logic("company"));
    };
    await page.call("Emulation.setDeviceMetricsOverride", { width:1440, height:960, deviceScaleFactor:1, mobile:false });
    await captureFlow(1440);
    assert.equal(await evaluate(`[...document.querySelectorAll('[data-g4-message-scope]')].every(root =>
      root.querySelectorAll('.g4-message-v8-section').length===2 &&
      root.querySelectorAll('[data-g4-message-stage]').length===3 &&
      [...root.querySelectorAll('[data-g4-message-stage]')].every(stage=>stage.querySelectorAll('[data-stage-card]').length===3 &&
        stage.querySelectorAll('[data-stage-card][inert]').length===2 &&
        [...stage.querySelectorAll('[data-stage-card]')].every(card=>card.checkVisibility())))`), true);
    assert.equal(await evaluate(`(() => {
      const root=document.querySelector('${block("company")}');
      const sections=[...root.querySelectorAll('.g4-message-body > section')];
      const reasoning=sections[0].querySelector(':scope > details');
      const stages=[...sections[1].querySelectorAll('[data-g4-message-stage]')];
      return reasoning.querySelector(':scope > summary').textContent==='Логика формирования + Проверка и источники' &&
        sections[1].querySelector('h3').textContent==='Итоговое сообщение' &&
        reasoning.contains(root.querySelector('[data-g4-message-preview]')) &&
        stages.every((stage,index)=>index===0 ||
          stage.getBoundingClientRect().top>=stages[index-1].getBoundingClientRect().bottom);
    })()`), true);
    const coverFlowGeometry = (scope, key = "discover") => evaluate(`(() => {
      const scene = document.querySelector('${stage(scope, key)} [data-stage-flow]');
      const clip = scene.getBoundingClientRect();
      const cards = [...scene.querySelectorAll('[data-stage-card]')];
      const [left, center, right] = cards.map(card=>card.getBoundingClientRect());
      const centerX = rect => (rect.left+rect.right)/2;
      const front = getComputedStyle(cards[1]);
      return {
        perspective: getComputedStyle(scene).perspective,
        centered: Math.abs(centerX(center)-centerX(clip)) < 2,
        sideCards: left.left < center.left && left.right > clip.left &&
          right.right > center.right && right.left < clip.right &&
          left.width < center.width && right.width < center.width,
        layered: Number(front.zIndex) > Number(getComputedStyle(cards[0]).zIndex) &&
          cards[0].inert && cards[2].inert &&
          getComputedStyle(cards[0].querySelector('footer')).visibility === 'hidden',
        animated: front.transitionDuration.split(',').some(duration=>Number.parseFloat(duration)>0)
      };
    })()`);
    const approvedGeometry = { perspective:"1200px", centered:true, sideCards:true, layered:true, animated:true };
    assert.deepEqual(await coverFlowGeometry("company"), approvedGeometry);
    assert.deepEqual(await coverFlowGeometry("product"), approvedGeometry);
    await page.call("Emulation.setEmulatedMedia", { features:[{name:"prefers-reduced-motion", value:"reduce"}] });
    assert.deepEqual(await coverFlowGeometry("company"), { ...approvedGeometry, animated:false });
    await page.call("Emulation.setEmulatedMedia", { features:[] });
    await evaluate(`document.querySelector('${flow}').focus(); true`);
    for (const [key, expected] of [["Home",0],["End",2],["ArrowLeft",1],["ArrowRight",2]]) {
      await page.call("Input.dispatchKeyEvent", { type:"keyDown", key, code:key });
      assert.equal(await focused("company"), expected);
    }
    await click(stage("company") + ' [data-stage-move="-1"]');
    await click(stage("company") + ' [data-stage-go="0"]');
    const scenePoint = () => evaluate(`(() => {
      const field = document.querySelector('${flow}'); field.scrollIntoView({block:'center',behavior:'instant'});
      const r=field.getBoundingClientRect(); return { x:Math.round(r.x+r.width/2), y:Math.round(r.top+7) };
    })()`);
    const point = await scenePoint();
    await page.call("Input.dispatchMouseEvent", { type:"mousePressed", ...point, button:"left", buttons:1, clickCount:1 });
    await page.call("Input.dispatchMouseEvent", { type:"mouseMoved", ...point, x:point.x-65, button:"left", buttons:1 });
    await page.call("Input.dispatchMouseEvent", { type:"mouseReleased", ...point, x:point.x-65, button:"left", buttons:0, clickCount:1 });
    assert.equal(await focused("company"), 1);
    await page.call("Input.dispatchMouseEvent", { type:"mouseWheel", ...await scenePoint(), deltaX:88, deltaY:1 });
    await wait(`document.querySelector('${stage("company")}').dataset.activeCard==='2'`);
    await page.call("Emulation.setTouchEmulationEnabled", { enabled:true, maxTouchPoints:1 });
    const touchPoint = await scenePoint();
    await page.call("Input.dispatchTouchEvent", { type:"touchStart", touchPoints:[touchPoint] });
    for (const dx of [18, 40, 72]) await page.call("Input.dispatchTouchEvent", {
      type:"touchMove", touchPoints:[{ ...touchPoint, x:touchPoint.x+dx }]
    });
    await page.call("Input.dispatchTouchEvent", { type:"touchEnd", touchPoints:[] });
    await wait(`document.querySelector('${stage("company")}').dataset.activeCard==='1'`);
    await page.call("Emulation.setTouchEmulationEnabled", { enabled:false });
    assert.equal(await focused("company", "consider"), 1);
    assert.equal(await focused("product"), 1);

    const variant = async (scope, text, choice, key = "discover") => {
      const panel = stage(scope, key);
      await click(panel + ' [data-stage-go="0"]');
      const card = panel + ' [data-stage-card="0"]';
      await click(card + " [data-stage-edit]");
      await evaluate(`(() => {
        const form = document.querySelector('${panel} [data-stage-form]');
        form.elements.message.value = ${JSON.stringify(text)};
        form.elements.message.dispatchEvent(new Event('input',{bubbles:true}));
        form.elements.source.value = 'offer'; return true;
      })()`);
      assert.equal(await evaluate(`document.querySelector('${panel} [data-stage-length]').textContent`), text.length + " / 240");
      if (!choice) return click(panel + " [data-stage-cancel]");
      await evaluate(`document.querySelector('${panel} [data-stage-form]').requestSubmit(); true`);
      assert.equal(await evaluate(`!!document.querySelector('${panel} [data-stage-form]')`), false);
      await click(card + " [data-stage-select]");
    };
    await variant("company", "Отменённый вариант", false);
    assert.equal(await evaluate(record("company") + "?.stagesV8 || null"), null);
    const oldText = "Сохранённый текст для карточки с подробностями. ".repeat(4).trim();
    await variant("company", oldText, true);
    const firstCompany = stage("company") + ' [data-stage-card="0"]';
    const preview = await evaluate(`document.querySelector('${firstCompany} [data-stage-text]').textContent`);
    assert(preview.endsWith("…") && preview.length < oldText.length);
    await click(firstCompany + " [data-stage-edit]");
    assert.equal(await evaluate(`document.querySelector('${stage("company")} [data-stage-form] textarea').value`), oldText);
    await click(stage("company") + " [data-stage-cancel]");
    await variant("company", "Компания знакомит", true);
    // Saving text does not change the existing selection. The helper click deselected it.
    await click(firstCompany + " [data-stage-select]");
    await click(stage("company") + ' [data-stage-card="0"] [data-stage-select]');
    assert.equal(await evaluate(record("company") + ".stagesV8.discover.selected"), null);
    await click(stage("company") + ' [data-stage-card="0"] [data-stage-select]');
    await variant("company", "Компания повторяет", true, "return");
    assert.equal(await evaluate(record("company") + ".approved || null"), null);
    assert.equal(await evaluate(record("company") + ".stagesV8.discover.selected"), 0);
    assert.equal(await evaluate(record("company") + ".stagesV8.return.selected"), 0);
    assert.equal(await evaluate(record("product", "p1") + "?.stagesV8 || null"), null);
    console.log("PASS three independent Cover Flows, real keyboard/mouse/trackpad/touch, edit, cancel and selection");
    const plan = '[data-gate-scope="company"] [data-g4-platform-v1="smm"]';
    const directions = () => evaluate(`[...document.querySelectorAll('[data-gate-scope="company"] [data-g4-smm-company-direction]')].map(section => {
      const messages = [...new Set([...section.querySelectorAll('[data-g4-smm-company-message]')].map(node=>node.textContent.trim()))];
      return [section.dataset.g4SmmCompanyDirection, section.querySelector('h4').textContent,
        messages.length === 1 ? messages[0] : messages];
    })`);
    const emptyMessage = "Сообщение не выбрано";
    assert((await directions()).every(([, , text]) => text === emptyMessage));
    await edit("company", [["B", "offer"], ["Аргумент бренда", "brand"], ["Отличие бренда", "difference"]]);
    await approve("company");
    assert.deepEqual(await directions(), [
      ["discover", "Знакомство", "Компания знакомит"],
      ["consider", "Выбор", emptyMessage],
      ["return", "Удержание", "Компания повторяет"],
    ]);
    const period = plan + " .g4-smm-period-bar-v345";
    const visualization = '[data-gate-scope="company"] [data-g4-smm-company-visualization]';
    const visualizationBlock = plan + ' + details[data-ui-keeper-key*="smm-visualization"]';
    const calendar = visualization + " [data-g4-smm-week-calendar-v322]";
    assert.equal(await evaluate(`document.querySelector('${plan}').nextElementSibling.querySelector('summary strong').textContent`),
      "Визуализация идей контент-плана · Компания");
    assert.equal(await evaluate(`document.querySelectorAll('${visualization}').length`), 1);
    assert.equal(await evaluate(`document.querySelector('${plan} [data-g4-smm-publications-v299]')`), null);
    await click(visualizationBlock + " > summary");
    assert.equal(await evaluate(`document.querySelector('${calendar}').checkVisibility()`), true);
    const projection = plan + " [data-g4-smm-company-period]";
    const group = key => projection + ' [data-g4-smm-company-direction="' + key + '"]';
    const noIdeas = key => evaluate(`document.querySelector('${group(key)} [data-g4-smm-company-no-ideas]:not([hidden])')?.textContent.trim() || ''`);
    const snapshotPeriod = () => evaluate(`(() => {
      const actual = document.querySelector('${projection}');
      const reference = document.createElement('template');
      reference.innerHTML = g4SmmFormatsProjectionHtmlV305(g4SmmStrategyEnsureV298());
      reference.content.querySelectorAll('[data-g4-smm-topic-idea-add-v345]').forEach(button=>button.remove());
      const rows = root => [...root.querySelectorAll('[data-g4-smm-format-row-v298]')].map(row => {
        const cells = [...row.cells];
        if (cells.length === 8) cells.splice(3, 2);
        cells.splice(3, 2); // The new company recommendations and idea count are tested separately.
        return [row.dataset.g4SmmFormatRowV298, cells.map(cell=>{
          const copy = cell.cloneNode(true);
          copy.querySelectorAll('[data-g4-promotion-tool], [data-g4-promotion-level]').forEach(node=>node.remove());
          return copy.textContent.replaceAll('✓', '').replace('Блог / SEO-статья', 'Экспертный текст / статья')
            .replace(' · Блог / Tilda Потоки', '').trim();
        })];
      }).sort();
      const total = root => root.querySelector('[data-g4-smm-total-v298]').textContent;
      return { sameRows: JSON.stringify(rows(actual)) === JSON.stringify(rows(reference.content)),
        total: total(actual),
        totalCount: actual.querySelectorAll('[data-g4-smm-total-v298]').length,
        placements: [...actual.querySelectorAll('[data-g4-smm-format-row-v298]')].map(row=>
          [row.dataset.g4SmmFormatRowV298.replace('g4-smm-format-v298-', ''), row.closest('[data-g4-smm-company-direction]')?.dataset.g4SmmCompanyDirection || 'unclassified']) };
    })()`);
    assert.deepEqual(await Promise.all(["discover","consider","return"].map(noIdeas)), Array(3).fill("Пока нет идей"));
    assert.equal(await evaluate(`document.querySelector('${plan} [data-g4-smm-ideas-v299]')`), null);
    const formatFor = { discover: "1", consider: "2", return: "5" };
    const formatRow = key => group(key) + ' [data-g4-smm-format-row-v298="g4-smm-format-v298-' + formatFor[key] + '"]';
    const button = key => formatRow(key) + " [data-g4-smm-company-idea-add]";
    const topic = key => formatRow(key) + " [data-g4-smm-company-topic]";
    const chooseTopic = async (key, index = 0) => {
      await evaluate(`(() => {
        const control = document.querySelectorAll('${topic(key)}')[${index}];
        if (!control.matches('[aria-pressed=true]')) control.click();
        return true;
      })()`);
    };
    assert.deepEqual(await evaluate(`[...document.querySelector('${formatRow("discover")}').closest('table').tHead.rows[0].cells].map(node=>node.textContent)`),
      ["Основная задача","Формат","Темы","Итоговое сообщение","Действие","Объём контента","Идеи","Площадки"]);
    assert(await evaluate(`[...document.querySelectorAll('${plan} [data-g4-smm-company-idea-add]')].every(node=>node.disabled)`));
    assert(await evaluate(`[...document.querySelectorAll('${plan} [data-g4-smm-company-message]')].every(node =>
      node.tagName === 'SPAN' && node.tabIndex === -1 && !node.isContentEditable &&
      !node.parentElement.querySelector('button,select,input,[popover],[role=dialog]'))`));
    assert.deepEqual(await evaluate(`[...document.querySelectorAll('${plan} [data-g4-smm-company-stage-link]')]
      .map(link => [link.hash, link.hidden])`), [
      ["#g4-company-message-discover", true],
      ["#g4-company-message-consider", false],
      ["#g4-company-message-return", true],
    ]);
    const legacyIdea = await evaluate(`(() => {
      const legacy = g4SmmCreateIdeaV299('p1', { insight:'Прежняя идея', primaryTaskFormatId:'g4-smm-format-v298-1' });
      g4SmmPublicationFromIdeaV299(legacy);
      const strategy = g4SmmStrategyEnsureV298();
      strategy.formats.push({id:'custom-format',format:'Другой формат',task:'Собственная рубрика'});
      const collapsed = g1CollapsedSet();
      collapsed.add('g4-smm-strategy-company-v298');
      g1SaveCollapsed(collapsed);
      nowGuideMarkWorkspaceChanged(); renderGate();
      return g4SmmContentEnsureV299().ideas.find(row => row.id === legacy.id);
    })()`);
    const legacyCard = '[data-g4-smm-idea-card-v299="' + legacyIdea.id + '"]';
    const legacyDisclosure = await evaluate(`(() => {
      const card = document.querySelector('${legacyCard}');
      const strategy = card.closest('[data-g4-smm-strategy-v298]');
      const classes = strategy.className;
      strategy.className = 'g1-card g1-card-collapsible g4-smm-strategy-v298 is-collapsed';
      const key = guruDisclosureKeyV512(card);
      strategy.className = classes;
      state.ui.g1DisclosureOpenV512[key] = true;
      renderGate();
      return key;
    })()`);
    assert.equal(await evaluate(`guruDisclosureKeyV512(document.querySelector('${legacyCard}'))`), legacyDisclosure);
    assert.equal(await evaluate(`document.querySelector('${plan}').open`), false);
    await click(plan + " > summary");
    assert.equal(await evaluate(`['${period}', '${calendar}'].every(selector => document.querySelector(selector)?.checkVisibility())`), true);
    assert.equal(await evaluate(`document.querySelector('[data-g4-smm-part-v298="principle"], ${plan} [data-g4-smm-ideas-v299]')`), null);
    await click(plan + " > summary");
    assert.equal(await evaluate(`document.querySelector('${calendar}').checkVisibility()`), true);
    await click(visualization + ' [data-g4-smm-summary-format-focus-v346]');
    assert.equal(await evaluate(`document.querySelector('${plan}').open`), true);
    console.log("PASS one click opens company strategy despite saved legacy collapse");
    const mode = id => projection + ' .g4-promotion-priority-tabs [data-g4-promotion-priority="' + id + '"]';
    const priorityRows = () => evaluate(`[...document.querySelectorAll('${projection} tbody > [data-g4-promotion-priority-row]')]
      .filter(row=>row.checkVisibility()).map(row=>row.dataset.g4PromotionPriorityRow.replace('g4-smm-format-v298-', ''))`);
    assert.deepEqual(await priorityRows(), ["1","paidReach","2","4","paidSearch"]);
    assert.equal(await evaluate(`document.querySelector('${mode("base")}').getAttribute('aria-pressed')`), "true");
    assert.match(await evaluate("document.querySelector('[data-g4-promotion-campaign-coverage]').textContent"), /готовность и бюджет не подтверждены/);
    assert.equal(await evaluate(`(() => {
      return [...document.querySelectorAll('${projection} [data-g4-smm-company-direction]')].every(section => {
        const group = section.querySelector(':scope > .g4-smm-table-wrap-v298 + .g4-promotion-stage-ideas');
        return group?.firstElementChild.textContent === 'Сформированные идеи' && group.getAttribute('role') === 'group';
      });
    })()`), true);
    await click(mode("improve"));
    assert.deepEqual((await priorityRows()).slice(0, 4), ["1","pr","paidReach","3"]);
    assert.match(await evaluate(`document.querySelector('${projection} [data-g4-smm-format-row-v298="g4-smm-format-v298-1"] [data-g4-promotion-volume]').textContent`), /3 за период/);
    await click(mode("scale"));
    assert.deepEqual(await priorityRows(), []);
    assert.match(await evaluate("document.querySelector('[data-g4-promotion-scale]').textContent"), /пока не рекомендовано/);
    assert.equal(await evaluate(`(() => {
      const gate5 = state.gate5;
      const evaluation = {tool:'yandex_search',currency:'RUB',timeZone:'Europe/Moscow',conversionDefinition:'Заказ',salesDefinition:'paid_sales',confirmed:true};
      const period = {periodStart:'2026-11-16',periodEnd:'2026-11-22',evaluation};
      state.gate5 = { campaignRegistry:[{id:'gate5-own',name:'Компания · испытание'}, {id:'gate5-p1',name:'Продукт · испытание',productId:'p1'}],
        periodSnapshots:['gate5-own','gate5-p1'].map(campaignId=>({...period,campaignId,id:campaignId,spend:100,conversions:5})),
        links:['gate5-own','gate5-p1'].map(campaignId=>({...period,campaignId,orders:4,actualRevenue:800,margin:50})) };
      try {
        const confirmed = g4CompanyPromotionScaleHtml();
        evaluation.confirmed = false;
        return /Компания · испытание/.test(confirmed) && !/Продукт · испытание/.test(confirmed) &&
          /пока не рекомендовано/.test(g4CompanyPromotionScaleHtml());
      } finally { state.gate5 = gate5; }
    })()`), true);
    await click(mode("all"));
    assert.deepEqual((await priorityRows()).slice(0, 13), ["1","pr","paidReach","3","2","4","6","paidSearch","retarget","cart","5","email","loyalty"]);
    assert.deepEqual(await evaluate(`(() => {
      const calendar = document.querySelector('${calendar}');
      const source = JSON.stringify(state.gate4SmmContentV299);
      const storageKey = WORKSPACE_STORAGE_PREFIX + activeProjectId;
      const version = guruStorageWriteVersions.get(storageKey);
      for (const id of ['base','improve','scale','all']) {
        document.querySelector('.g4-promotion-priority-tabs [data-g4-promotion-priority="'+id+'"]').click();
      }
      return [calendar === document.querySelector('${calendar}'), source === JSON.stringify(state.gate4SmmContentV299),
        version === guruStorageWriteVersions.get(storageKey)];
    })()`), [true, true, true]);
    assert.equal(await evaluate(`[...document.querySelectorAll('${projection} tbody tr, ${visualization} .g4-smm-summary-table-v346 tr')].every(row =>
      !/Доступность, доверие|Подтверждение доверия|Готовность к покупке/.test(row.textContent))`), true);
    assert.match(await evaluate("document.querySelector('[data-now-g4-visualization]').textContent"), /Визуализация идей контент-плана/);
    await click(visualizationBlock + " > summary");
    await wait(`!document.querySelector('${visualizationBlock}').open`);
    await click("[data-now-g4-visualization]");
    await wait(`document.querySelector('${visualizationBlock}').open && document.querySelector('${calendar}').checkVisibility()`);
    // The navigator reveals a block transiently. Set the user's persistent
    // disclosure for the calendar assertions that follow full Gate renders.
    await click(visualizationBlock + " > summary");
    await wait(`!document.querySelector('${visualizationBlock}').open`);
    await click(visualizationBlock + " > summary");
    await wait(`(() => {
      const block = document.querySelector('${visualizationBlock}');
      return block.open && state.ui.disclosureOpenV512[guruDisclosureKeyV512(block)] === true;
    })()`);
    console.log("PASS default, four priorities, thirteen rows, three idea groups, confirmed company-only scaling and unchanged calendar");
    assert(await evaluate(`(() => {
      const card = document.querySelector('[data-g4-smm-idea-card-v299="' + ${JSON.stringify(legacyIdea.id)} + '"]');
      return card?.querySelector(':scope > .g1-card-body').checkVisibility() &&
        card.closest('[data-g4-smm-company-direction]')?.dataset.g4SmmCompanyDirection === 'discover' &&
        !card.querySelector('[data-g4-smm-company-combination]');
    })()`));
    assert.equal(await evaluate(`[...document.querySelectorAll('${projection} > [data-g4-smm-company-direction]')]
      .filter(node=>node.checkVisibility() && !node.matches('details')).length`), 3);
    assert.deepEqual(await Promise.all(["discover","consider","return"].map(noIdeas)), ["", "Пока нет идей", "Пока нет идей"]);
    assert.equal(await evaluate(`[...document.querySelectorAll('${projection} [data-g4-smm-company-no-ideas]:not([hidden]), ${projection} [data-g4-smm-company-message]')].every(node=>node.checkVisibility())`), true);
    const targetLink = group("consider") + " [data-g4-smm-company-stage-link]";
    assert.equal(await evaluate(`document.querySelector('${targetLink}').checkVisibility()`), true);
    const urlBeforeLink = await evaluate("location.href");
    await click(companyHeader);
    await wait(messagePreference + " === false");
    await click(targetLink);
    await wait("document.activeElement.id==='g4-company-message-consider'");
    assert.equal(await messageOpen(), true);
    assert.equal(await evaluate("location.href"), urlBeforeLink);
    const initialProjection = await snapshotPeriod();
    assert.deepEqual(initialProjection.placements, [
      ["1","discover"], ["3","consider"], ["2","consider"], ["4","consider"], ["6","consider"], ["5","return"],
      ["custom-format","unclassified"],
    ]);
    assert.equal(initialProjection.sameRows, true);
    assert.match(initialProjection.total, /6 публикаций за период/);
    assert.equal(initialProjection.totalCount, 1);
    await evaluate(`(() => {
      const count = document.querySelector('${period} [data-g4-smm-period-count-v304]');
      const groups = [...document.querySelectorAll('${projection} > [data-g4-smm-company-direction]')];
      count.value = '2'; count.dispatchEvent(new Event('input', {bubbles:true}));
      if (groups.some(node=>!node.isConnected)) throw Error('Planning input replaced a direction');
      return true;
    })()`);
    const longerProjection = await snapshotPeriod();
    assert.equal(longerProjection.sameRows, true);
    assert.match(longerProjection.total, /12 публикаций за период/);
    await evaluate(`(() => {
      const count = document.querySelector('${period} [data-g4-smm-period-count-v304]');
      count.value = '1';
      count.dispatchEvent(new Event('change', {bubbles:true}));
      window.planBaseline = { periodHtml: document.querySelector('${period}').outerHTML };
      return true;
    })()`);
    const companyCard = key => stage("company", key) + ' [data-stage-card="0"]';
    const generatedCard = key => group(key) + ' [data-g4-smm-idea-card-v299]:has([data-g4-smm-company-combination])';
    const ideaField = key => generatedCard(key) + ' [data-g4-smm-idea-field-v299="insight"]';
    const prefill = key => evaluate(`document.querySelector('${ideaField(key)}')?.value`);
    const cardCount = () => evaluate("state.gate4SmmContentV299.ideas.filter(row=>row.messageStageV1).length");
    await evaluate(`(() => {
      window.companyIdeaMock = { consent: false, requests: [], pending: [] };
      window.confirm = () => companyIdeaMock.consent;
      guruGptRequest = (body, options) => {
        companyIdeaMock.requests.push(structuredClone(body));
        options.onStart({job:'test-company-idea'});
        return new Promise((resolve, reject) => companyIdeaMock.pending.push({resolve,reject}));
      };
      return true;
    })()`);
    await evaluate(`document.querySelector('${button("consider")}').click(); true`);
    assert.equal(await cardCount(), 0);
    assert.equal(await evaluate("companyIdeaMock.requests.length"), 0);
    await chooseTopic("discover");
    assert.equal(await evaluate(`document.querySelector('${button("discover")}').disabled`), false);
    await click(button("discover"));
    assert.equal(await evaluate("companyIdeaMock.requests.length"), 0);
    await evaluate("companyIdeaMock.consent = true; true");
    const companyTopic = topic("consider");
    const topicChoice = await evaluate(`(() => {
      const button = document.querySelector('${companyTopic}');
      const storageKey = WORKSPACE_STORAGE_PREFIX + activeProjectId;
      const version = guruStorageWriteVersions.get(storageKey);
      button.click();
      if (guruStorageWriteVersions.get(storageKey) !== version) throw Error('Topic selection invalidated a pending save');
      return { value: button.dataset.g4SmmCompanyTopic, text: button.firstChild.textContent };
    })()`);
    assert.equal(await evaluate(`document.querySelector('${button("consider")}').disabled`), true);
    await variant("company", 'Компания помогает выбрать <набор>', true, "consider");
    await approve("company");
    assert.equal((await directions())[1][2], 'Компания помогает выбрать <набор>');
    assert.equal(await evaluate(`document.querySelector('${targetLink}').hidden`), true);
    assert.equal(await evaluate(`document.querySelector('${button("consider")}').disabled`), false);

    const issueIdea = async key => {
      await click(button(key));
      assert.equal(await evaluate(`document.querySelector('${button(key)}').disabled`), true);
    };
    const resolveIdeaResult = result => evaluate(`companyIdeaMock.pending.shift().resolve(
      syntheticCompanyWorkflow(companyIdeaMock.requests.at(-1).project, ${JSON.stringify(result)})); true`);
    const resolveIdea = insight => resolveIdeaResult({ insight });
    const generateIdea = async (key, insight) => {
      const count = await cardCount();
      await issueIdea(key);
      assert.equal(await cardCount(), count);
      await resolveIdea(insight);
      await wait(`state.gate4SmmContentV299.ideas.filter(row=>row.messageStageV1).length === ${count + 1}`);
    };

    // The same pending request stays in the company plan when the product changes.
    await issueIdea("discover");
    assert.match(await evaluate("companyIdeaMock.requests.at(-1).project.facts.demand"), /Проверочная фраза/);
    await changeProduct("p2");
    assert.equal(await evaluate(`document.querySelector('${button("discover")}').disabled`), true);
    await resolveIdeaResult({ insight: "Снять ролик о первом знакомстве с компанией.", title: "Первое знакомство с компанией в ролике" });
    await wait("state.gate4SmmContentV299.ideas.some(row=>row.messageStageV1==='discover')");
    assert.equal(await prefill("discover"), "Снять ролик о первом знакомстве с компанией.");
    assert.deepEqual(await evaluate(`(() => {
      const copy = structuredClone(state);
      delete copy.project.companyGoalsV360;
      const record = copy.project.gate0ScopedValuesV194.find(row=>row.scope==='product');
      delete record.confirmation_status;
      const before = JSON.stringify(copy.project);
      const idea = copy.gate4SmmContentV299.ideas.find(row=>row.messageStageV1==='discover');
      const sources = g4SmmCaptureIdeaContextV299(idea, copy);
      return [JSON.stringify(copy.project) === before, sources.product,
        sources.concrete.find(row=>row.key==='message')?.value,
        sources.concrete.every(row=>row.scope==='company')];
    })()`), [true, null, "Компания знакомит", true]);
    const formState = await evaluate(`(() => {
      const entry = document.querySelector('${ideaField("discover")}');
      const card = entry.closest('[data-g4-smm-idea-card-v299]');
      const material = card.querySelector('[data-g4-smm-idea-foundation-v313]');
      entry.value = 'Ручная идея компании';
      entry.dispatchEvent(new Event('input',{bubbles:true}));
      return { visible: entry.checkVisibility(), stages: card.querySelectorAll('[data-g4-smm-idea-stage-view-v299]').length,
        companyMaterial: material?.textContent.includes('Компания знакомит') && !material.matches('[data-guru-strategic-product-flow]'),
        productsInCard: card.querySelectorAll('[data-guru-strategic-product-flow]').length,
        collapsed: card.classList.contains('is-collapsed'), open: card.closest('details[data-g4-platform-v1]').open,
        strategyCollapsed: card.closest('[data-g4-smm-strategy-v298]').classList.contains('is-collapsed') };
    })()`);
    assert.deepEqual(formState, { visible:true, stages:5, companyMaterial:true, productsInCard:0, collapsed:false, open:true, strategyCollapsed:false });
    const discoverCard = generatedCard("discover");
    const discoverHeader = discoverCard + " > [data-g1-collapse]";
    await click(discoverHeader);
    assert.deepEqual(await evaluate(`(() => {
      const card = document.querySelector('${discoverCard}');
      const combination = card.querySelector('[data-g4-smm-company-combination]');
      return [card.classList.contains('is-collapsed'), combination.checkVisibility(),
        combination.textContent.includes('Компания знакомит'),
        card.querySelector('.g1-card-body').checkVisibility(),
        card.querySelector('.g1-card-title').textContent, card.querySelector('[data-g4-smm-idea-meta]').textContent];
    })()`), [true, true, true, false, "Первое знакомство с компанией в ролике",
      "№2 · Компания · Короткое вертикальное видео · Тренд / реактивный контент"]);
    if (process.env.GURU_PLAN_CAPTURE) {
      await evaluate(`(async () => {
        document.activeElement?.blur();
        const group = document.querySelector('${group("discover")}');
        for (let attempt = 0; attempt < 8; attempt++) {
          group.scrollIntoView({block:'start',behavior:'instant'});
          await new Promise(resolve=>requestAnimationFrame(resolve));
          await new Promise(resolve=>requestAnimationFrame(resolve));
          const top = group.getBoundingClientRect().top;
          if (top >= -1 && top < 200) return true;
        }
        throw Error('Cannot frame plan for capture');
      })()`);
      const shot = await page.call("Page.captureScreenshot", { format:"png" });
      writeFileSync(process.env.GURU_PLAN_CAPTURE, Buffer.from(shot.data, "base64"));
    }
    const requestsBeforeReuse = await evaluate("companyIdeaMock.requests.length");
    assert.equal(await evaluate(`document.querySelector('${button("discover")}').textContent`), "✓ Идея сформирована");
    await click(button("discover"));
    const ideaOverlay = '.g4-smm-idea-focus-shade, [data-g4-smm-company-idea-card][popover]';
    const ideaToggle = discoverCard + ' [data-g4-smm-idea-toggle]';
    const expandedIdea = discoverCard + ":not(.is-collapsed)";
    await wait(`document.querySelector('${expandedIdea}') && document.querySelector('${ideaField("discover")}').checkVisibility()`);
    assert.equal(await evaluate(`document.activeElement === document.querySelector('${ideaToggle}') &&
      !document.querySelector('${ideaOverlay}')`), true);
    await click(topic("discover"));
    await wait(`document.querySelector('${expandedIdea}')`);
    await click(topic("discover")); // Restore the selection for message regression checks.
    await evaluate("g4SmmContentSystemRefreshV310(); true");
    await wait(`document.querySelector('${expandedIdea}')`);
    await click(ideaToggle);
    await wait(`!document.querySelector('${expandedIdea}')`);
    console.log("PASS existing idea opens inline, survives rerender and closes from its own header");
    assert.equal(await evaluate("companyIdeaMock.requests.length"), requestsBeforeReuse);
    assert.equal(await cardCount(), 1);
    assert.equal(await evaluate(`document.querySelector('${topic("discover")} .g4-smm-company-used').hidden`), false);
    assert.deepEqual(await evaluate(`(() => {
      const idea = {...state.gate4SmmContentV299.ideas.find(row=>row.messageStageV1==='discover')};
      delete idea.messageCombinationV1;
      const template = document.createElement('template');
      template.innerHTML = g4SmmIdeaHtmlV299(idea, 1, state.gate4SmmContentV299, state.gate4SmmStrategyV298, true);
      const count = template.content.querySelectorAll('[data-g4-smm-idea-card-v299]').length;
      const linked = template.content.querySelector('[data-g4-smm-company-combination]').textContent.includes('Компания знакомит');
      const strategy = state.gate4SmmStrategyV298;
      const unrelated = strategy.formats.find(row=>row.id==='g4-smm-format-v298-2');
      idea.primaryTaskFormatId = unrelated.id;
      idea.topicId = g4SmmFormatTopicsV308(unrelated, strategy)[0].id;
      template.innerHTML = g4SmmIdeaHtmlV299(idea, 1, state.gate4SmmContentV299, strategy, true);
      return [count, linked, Boolean(template.content.querySelector('[data-g4-smm-company-combination]'))];
    })()`), [1, true, false]);

    await chooseTopic("return");
    await issueIdea("return");
    await click(companyCard("return") + " [data-stage-select]");
    await approve("company");
    assert.equal((await directions())[2][2], emptyMessage);
    await resolveIdea("Результат для снятого выбора");
    await wait(`document.querySelector('${group("return")} [data-g4-smm-company-idea-feedback] [role=alert]')?.textContent.includes('изменились')`);
    assert.equal(await cardCount(), 1);
    await variant("company", "Компания повторяет", true, "return");
    await approve("company");
    await issueIdea("return");
    await click(ideaToggle);
    await evaluate(`window.companyIdeaMock.otherField = document.querySelector('${ideaField("discover")}');
      companyIdeaMock.otherField.focus(); true`);
    await resolveIdea("Показать покупателям, как вернуться к уже знакомой услуге.");
    await wait("state.gate4SmmContentV299.ideas.some(row=>row.messageStageV1==='return')");
    assert.equal(await evaluate("document.activeElement === companyIdeaMock.otherField && companyIdeaMock.otherField.isConnected"), true);
    await evaluate(`window.planBaseline.period = document.querySelector('${period}');
      window.planBaseline.calendar = document.querySelector('${calendar}'); true`);
    const beforeSourceEdit = await evaluate("JSON.stringify(state.gate4SmmContentV299)");
    await click(companyCard("discover") + " [data-stage-select]");
    await approve("company");
    assert.equal((await directions())[0][2], emptyMessage);
    assert.equal(await evaluate(`document.querySelector('${button("discover")}').disabled`), true);
    assert.equal(await evaluate(`document.querySelector('${group("discover")} [data-g4-smm-company-stage-link]').hidden`), false);
    assert.equal(await prefill("discover"), "Ручная идея компании");
    await variant("company", "Компания знакомит", true);
    await approve("company");
    assert.equal((await directions())[0][2], "Компания знакомит");
    await click(companyCard("return") + " [data-stage-edit]");
    await evaluate(`(() => {
      const form = document.querySelector('${stage("company","return")} [data-stage-form]');
      form.elements.message.value = 'Компания напоминает'; form.requestSubmit(); return true;
    })()`);
    assert.equal((await directions())[2][2], "Компания повторяет");
    await approve("company");
    assert.equal((await directions())[2][2], "Компания напоминает");
    assert.equal(await evaluate("JSON.stringify(state.gate4SmmContentV299)"), beforeSourceEdit);
    assert.equal(await evaluate(`document.querySelector('${group("return")} [data-g4-smm-company-combination]').textContent.includes('Компания повторяет')`), true);
    assert.equal(await prefill("return"), "Показать покупателям, как вернуться к уже знакомой услуге.");
    assert(await evaluate(`planBaseline.period === document.querySelector('${period}') &&
      planBaseline.calendar === document.querySelector('${calendar}') &&
      planBaseline.periodHtml === document.querySelector('${period}').outerHTML`));

    assert.equal(await evaluate(`document.querySelector('${button("return")}').disabled`), false);
    await generateIdea("return", "Снять продолжение с приглашением повторить опыт.");
    await changeProduct("p1");
    assert.equal(await evaluate(`document.querySelector('${companyTopic}').getAttribute('aria-pressed')`), "true");

    // Create with no catalogue. Restore the synthetic catalogue for later product tests.
    await evaluate(`window.companyIdeaMock.catalog = state.project.catalogItemsV189.splice(0);
      nowGuideMarkWorkspaceChanged(); renderGate(); true`);
    assert.equal(await evaluate("g4ProductPickProducts().length"), 0);
    assert.equal(await evaluate("document.querySelector('[data-gate-scope=product] [data-g4-product-smm-workspace-v2]')"), null);
    await generateIdea("consider", "Разобрать типичную ситуацию выбора в формате мини-кейса.");
    const quantityFormat = formatRow("consider").replace('v298-2', 'v298-3');
    const quantityButton = quantityFormat + ' [data-g4-smm-company-idea-add]';
    const quantityTopic = index => quantityFormat + ' [data-g4-smm-format-topic-v308]:nth-child(' + index + ') button';
    const quantityCount = () => evaluate("state.gate4SmmContentV299.ideas.filter(row=>row.primaryTaskFormatId==='g4-smm-format-v298-3').length");
    const legacyDraft = await evaluate(`(() => {
      g4SmmStrategyEnsureV298().volume.carousels=3;
      const draft = g4SmmCreateIdeaV299();
      nowGuideMarkWorkspaceChanged(); renderGate();
      return draft.id;
    })()`);
    assert.equal(await evaluate(`document.querySelector('${visualization} [data-g4-smm-idea-card-v299="${legacyDraft}"]') !== null`), true);
    const requestCount = () => evaluate("companyIdeaMock.requests.length");
    const issueCaro = async () => {
      const before = await requestCount();
      await click(quantityButton);
      await evaluate(`document.querySelector('${quantityButton}').click(); true`);
      assert.equal(await requestCount(), before + 1);
      assert.equal(await evaluate(`Object.keys(companyIdeaMock.requests.at(-1).project).some(
        key=>['ideaCount','ideaOffset','volume','planningPeriod'].includes(key))`), false);
    };
    await click(quantityTopic(1));
    await issueCaro();
    await resolveIdeaResult({ insights:["Первая", "Вторая", "Третья"] });
    await wait(`document.querySelector('${group("consider")} [data-g4-smm-company-idea-feedback] [role=alert]')?.textContent.includes('не вернул отдельную')`);
    assert.equal(await quantityCount(), 0);
    const setPlanWeeks = count => evaluate(`(() => {
      const field = document.querySelector('${period} [data-g4-smm-period-count-v304]');
      field.value = ${count}; field.dispatchEvent(new Event('change', {bubbles:true})); return true;
    })()`);
    await issueCaro();
    await setPlanWeeks(2);
    await resolveIdea("Первая карусель");
    await wait(`document.querySelector('${quantityButton}').textContent === '✓ Идея сформирована'`);
    assert.equal(await quantityCount(), 1);
    const beforeReopen = await requestCount();
    await click(quantityButton);
    assert.equal(await requestCount(), beforeReopen);
    await setPlanWeeks(1);
    const setVolume = amount => evaluate(`g4SmmStrategyEnsureV298().volume.carousels=${amount}; nowGuideMarkWorkspaceChanged(); renderGate(); true`);
    await setVolume(1);
    await click(quantityTopic(2));
    await issueCaro();
    await resolveIdea("Вторая карусель");
    await wait(`document.querySelector('${quantityButton}').textContent === '✓ Идея сформирована'`);
    assert.equal(await quantityCount(), 2);
    await setVolume(0);
    await click(quantityTopic(3));
    await issueCaro();
    await resolveIdea("Третья карусель");
    await wait(`document.querySelector('${quantityButton}').textContent === '✓ Идея сформирована'`);
    assert.equal(await quantityCount(), 3);
    assert.equal(await evaluate(`[...document.querySelectorAll('${generatedCard("consider")} [data-g4-smm-idea-meta]')].every(node=>node.textContent.includes(' · Компания · '))`), true);

    const deleted = await evaluate(`(() => {
      const idea = state.gate4SmmContentV299.ideas.find(row=>row.insight==='Первая карусель');
      const publication = g4SmmPublicationFromIdeaV299(idea);
      publication.title = 'Связанная публикация';
      publication.content = 'Ручной текст';
      publication.status = 'published';
      const extra = {...structuredClone(publication), id: 'smm-synthetic-second-publication'};
      const unrelated = {...structuredClone(publication), id: 'smm-synthetic-unrelated-publication', sourceIdeaId:'', title:'Другая публикация'};
      state.gate4SmmContentV299.publications.push(extra, unrelated);
      idea.scheduledDate = g4SmmCalendarDaysV322(state.gate4SmmContentV299)[0].value;
      nowGuideMarkWorkspaceChanged(); renderGate();
      return {idea:idea.id, publication:publication.id, extra:extra.id, unrelated:unrelated.id};
    })()`);
    const deleteCard = '[data-g4-smm-idea-card-v299="' + deleted.idea + '"]';
    const deleteAction = deleteCard + " [data-g4-smm-company-delete-idea]";
    const deleteToggle = deleteCard + ' [data-g4-smm-idea-toggle]';
    if (!await evaluate(`document.querySelector('${deleteCard}').classList.contains('is-collapsed')`)) await click(deleteToggle);
    const headerDelete = card => evaluate(`(() => {
      const card = document.querySelector('${card}');
      const actions = card.querySelectorAll('[data-g4-smm-company-delete-idea]');
      const action = actions[0];
      return actions.length === 1 && card.classList.contains('is-collapsed') &&
        action.closest('[data-g1-collapse]')?.parentElement === card &&
        action.textContent === 'Удалить идею' && action.checkVisibility();
    })()`);
    assert.equal(await headerDelete(deleteCard), true);
    await evaluate("companyIdeaMock.consent=false; true");
    await click(deleteAction);
    assert.equal(await quantityCount(), 3);
    assert.equal(await headerDelete(deleteCard), true);
    assert.equal(await evaluate(`document.querySelector('${ideaOverlay}')`), null);
    await click(deleteToggle);
    await wait(`document.querySelector('${deleteCard}:not(.is-collapsed)')`);
    assert.equal(await evaluate(`document.querySelector('${deleteAction}').checkVisibility()`), true);
    const unaffectedCard = await evaluate(`(() => {
      window.unaffectedIdea = document.querySelector('${discoverCard}');
      return Boolean(unaffectedIdea);
    })()`);
    assert.equal(unaffectedCard, true);
    await evaluate("companyIdeaMock.consent=false; true");
    await click(deleteAction);
    assert.equal(await quantityCount(), 3);
    assert.equal(await evaluate(`Boolean(document.querySelector('${deleteCard}:not(.is-collapsed)'))`), true);
    await evaluate("window.confirm=text=>{ window.deletePrompt=text; return true; }; true");
    await click(deleteAction);
    assert.match(await evaluate("deletePrompt"), /публикации \(2\)/);
    assert.equal(await evaluate("unaffectedIdea.isConnected"), true);
    assert.equal(await evaluate(`document.querySelector('${ideaOverlay}')`), null);
    assert.equal(await quantityCount(), 2);
    const checkDeletion = async () => {
      assert.equal(await evaluate(`document.querySelector('${deleteCard}, [data-g4-smm-calendar-idea-v322="${deleted.idea}"], [data-g4-smm-publication-card-v299="${deleted.extra}"]')`), null);
      assert.deepEqual(await evaluate(`(() => {
        const ids = ${JSON.stringify(deleted)};
        const content = state.gate4SmmContentV299;
        const unrelated = content.publications.find(row=>row.id===ids.unrelated);
        return [content.ideas.some(row=>row.id===ids.idea || row.publicationId===ids.publication),
          content.publications.some(row=>row.id===ids.publication || row.id===ids.extra || row.sourceIdeaId===ids.idea),
          Object.keys(state.ui.g1DisclosureOpenV512).some(key=>key.endsWith('g4-smm-idea-workflow-'+ids.idea)),
          unrelated?.title, unrelated?.status];
      })()`), [false, false, false, "Другая публикация", "published"]);
    };
    await checkDeletion();
    await click(quantityTopic(1));
    assert.equal(await evaluate(`document.querySelector('${quantityButton}').textContent`), "Сформировать идею");
    await issueCaro();
    const editThirdIdea = text => evaluate(`(() => {
      const input = [...document.querySelectorAll('${generatedCard("consider")} [data-g4-smm-idea-field-v299="insight"]')]
        .find(field=>['Третья карусель','Изменена во время ответа',''].includes(field.value));
      input.value = ${JSON.stringify(text)};
      input.dispatchEvent(new Event('input', {bubbles:true})); return true;
    })()`);
    const amountCell = quantityFormat + ' [data-g4-smm-format-idea-count-v345]';
    await editThirdIdea("Изменена во время ответа");
    await resolveIdea("изменена  во время ответа");
    await wait(`document.querySelector('${group("consider")} [data-g4-smm-company-idea-feedback] [role=alert]')?.textContent.includes('повторную')`);
    assert.equal(await quantityCount(), 2);
    await editThirdIdea("");
    assert.equal(await evaluate(`document.querySelector('${amountCell}').textContent`), "1");
    await editThirdIdea("Третья карусель");
    assert.equal(await evaluate(`document.querySelector('${amountCell}').textContent`), "2");
    await click(quantityButton);
    await resolveIdea("Заменяющая карусель");
    await wait("state.gate4SmmContentV299.ideas.filter(row=>row.primaryTaskFormatId==='g4-smm-format-v298-3').length===3");
    const oldBatch = await evaluate(`(() => {
      const original = state.gate4SmmContentV299.ideas.find(row=>row.insight==='Вторая карусель');
      const batch = [original, ...[1,2].map(index => g4SmmCreateIdeaV299("", {
        ...original, insight:'Старая карусель ' + index,
      }))];
      nowGuideMarkWorkspaceChanged(); renderGate();
      return batch.map(idea => idea.id);
    })()`);
    await click(quantityTopic(2));
    const beforeOldReuse = await requestCount();
    assert.equal(await evaluate(`document.querySelector('${quantityButton}').textContent`), "✓ Идея сформирована");
    await click(quantityButton);
    assert.equal(await requestCount(), beforeOldReuse);
    assert.deepEqual(await evaluate(`state.gate4SmmContentV299.ideas.filter(row=>${JSON.stringify(oldBatch)}.includes(row.id)).map(row=>row.id)`), oldBatch);
    console.log("PASS one request and one idea at positive, reached and zero volume, period change, old batches and deletion");
    const companyIdeas = () => evaluate("state.gate4SmmContentV299.ideas.filter(row=>row.messageStageV1&&!row.promotionRowId).map(row=>[row.id,row.messageStageV1,row.productId,row.messageTextV1,row.insight,row.primaryTaskFormatId,row.topicId])");
    const savedIdeas = await companyIdeas();
    if (process.env.GURU_IDEA_FOCUS_BROWSER === "1") {
      const promo = id => '[data-g4-promotion-row="' + id + '"]';
      const planActivity = async id => {
        await click(promo(id) + " [data-g4-promotion-topic]");
        await click(promo(id) + " [data-g4-promotion-plan]");
        return evaluate(`state.gate4SmmContentV299.ideas.find(row=>row.promotionRowId===${JSON.stringify(id)}).id`);
      };
      const inventory = await evaluate(`(() => {
        const company = document.querySelector('[data-gate-scope=company]');
        const plan = company.querySelector('[data-g4-platform-v1=smm]');
        return { platforms: [...company.querySelectorAll('[data-g4-platform-v1]')].map(node=>node.dataset.g4PlatformV1),
          tools:[...plan.querySelectorAll('.g4-promotion-native-tools [data-g4five-tool-v523]')].map(n=>n.dataset.g4fiveToolV523).sort(),
          statuses: [...document.querySelectorAll('[data-g4-smm-action-summary-v299] th')].map(n=>n.textContent),
          adjacent: plan.nextElementSibling.matches('[data-g4-smm-visualization-block]'),
          productRows: document.querySelectorAll('[data-gate-scope=product] [data-g4-promotion-row]').length };
      })()`);
      assert.deepEqual(inventory, {
        platforms:["smm"], tools:["abandoned_cart","articles_cases","email_crm","google_organization","loyalty","online_chat","online_payment","pr_publications","referral","review_collection","yandex_organization"],
        statuses:["Формат / активность","План","В банке","Запланировано","Факт","Период обучения / контроль"], adjacent:true, productRows:0,
      });
      const orgSlot = '[data-g4-promotion-tools="cards"]';
      await evaluate(`(() => {
        const tool = document.querySelector('${orgSlot}');
        tool.closest('[data-g4-company-tool-extra]').open = true;
        tool.querySelector(':scope > summary').click();
        return tool.open;
      })()`);
      assert.equal(await evaluate(`document.querySelector('${promo("cards")}')`), null);
      assert.equal(await evaluate(`(() => {
        const tool = document.querySelector('${orgSlot}');
        g4SmmRefreshPeriodProjectionV304({refreshCards:true});
        return tool.isConnected && tool === document.querySelector('${orgSlot}') && tool.open;
      })()`), true);
      const paid = await planActivity("paidReach");
      const paidTool = '[data-g4-promotion-tools="paidReach"]';
      await wait(`document.querySelector('[data-g4-promotion-card][data-g4-smm-idea-card-v299="${paid}"][open] ${paidTool}')?.checkVisibility()`);
      await click(paidTool + " [data-g4-promotion-paid-setup]");
      const paidConfig = await evaluate(`(() => {
        const tool = document.querySelector('${paidTool}');
        const setting = tool.querySelector('[data-g4-map-implementation-id-v290]');
        setting.open = true;
        const field = setting.querySelector('[data-g4-map-impl-field-v290=budget]');
        field.value = 'Синтетический бюджет';
        field.dispatchEvent(new Event('input', {bubbles:true}));
        return setting.dataset.g4MapImplementationIdV290;
      })()`);
      assert.equal(await evaluate(`g3Gate4ImplementationV290('${paidConfig}').budget`), "Синтетический бюджет");
      assert.deepEqual(await evaluate(`(() => {
        const gate2 = g2wGate(state);
        const previousCards = gate2.cards;
        gate2.cards = structuredClone(previousCards);
        const implementation = g3Gate4ImplementationV290('${paidConfig}');
        const previous = { channel: implementation.channel, budget: implementation.budget };
        const check = (channel, budget) => {
          Object.assign(implementation, { channel, budget });
          return Boolean(g4CompanyPromotionPriority(state.gate4SmmStrategyV298).paid.paidReach);
        };
        try {
          const before = check("Яндекс Директ · РСЯ", "5 000 ₽");
          const reviews = g2directReviews(state, true);
          for (const id of ["s11", "s12"]) reviews[id] = {result:"passed",fingerprint:g2directFingerprint(id,state)};
          return [before, check("", "5000"), check("Telegram Ads", "5000"), check("Яндекс Директ · РСЯ", "0"), check("Яндекс Директ · РСЯ", "5 000 ₽")];
        } finally {
          Object.assign(implementation, previous);
          gate2.cards = previousCards;
        }
      })()`), [false, false, false, false, true]);
      const pr = await planActivity("pr");
      const email = await planActivity("email");
      await click(`[data-g4-promotion-idea-tool="${pr}"] [data-g4-promotion-tool]`);
      assert.equal(await evaluate(`Boolean(document.querySelector('[data-g4-promotion-idea-tool="${pr}"] [data-g4five-tool-v523="pr_publications"]')?.checkVisibility())`), true);
      const paidCard = '[data-g4-promotion-card][data-g4-smm-idea-card-v299="' + paid + '"]';
      const source = savedIdeas.find(row=>row[1] === "discover")[0];
      const requestsBefore = await requestCount();
      const today = await evaluate("g4SmmCalendarDaysV322(state.gate4SmmContentV299)[0].value");
      assert.match(await evaluate("document.querySelector('[data-g4-promotion-coverage]').textContent"), /0 из 6/);
      await evaluate(`(() => {
        const select = document.querySelector('${paidCard} [data-g4-promotion-source]');
        select.value = '${source}'; select.dispatchEvent(new Event('change',{bubbles:true}));
        for (const id of ['${paid}','${pr}','${email}']) {
          const date = document.querySelector('[data-g4-promotion-date="'+id+'"]');
          date.value = '${today}'; date.dispatchEvent(new Event('change',{bubbles:true}));
        }
        const entry = {id:'g4-promotion-history',tool:'pr',type:'external',title:'Сохранённый PR',date:'${today}',productIds:[],status:'done'};
        state.gate6Calendar ||= {};
        (state.gate6Calendar.entries ||= []).push(entry,
          { ...entry, id:"g4-promotion-yandex", type:"campaign", tool:"yandex_direct", title:"Старая кампания", status:"planned" },
          { ...entry, id:"g4-promotion-product", productIds:["p1"], title:"Только продукт" });
        nowGuideMarkWorkspaceChanged(); renderGate(); return true;
      })()`);
      assert.equal(await requestCount(), requestsBefore);
      await click(promo("paidReach") + " [data-g4-promotion-plan]");
      assert.equal(await evaluate("state.gate4SmmContentV299.ideas.filter(row=>row.promotionRowId==='paidReach').length"), 1);
      const paidEvent = '[data-g4-smm-calendar-idea-v322="' + paid + '"]';
      const prEvent = '[data-g4-smm-calendar-idea-v322="' + pr + '"]';
      await click('[data-g4-promotion-filter="paid"]');
      assert.equal(await evaluate(`document.querySelector('${paidEvent}').checkVisibility() &&
        !document.querySelector('${prEvent}').checkVisibility() &&
        document.querySelector('[data-g4-promotion-calendar-link*="g4-promotion-yandex"]').checkVisibility() &&
        !document.querySelector('[data-g4-promotion-calendar-link*="g4-promotion-product"]')`), true);
      await click('[data-g4-promotion-filter=""]');
      assert.deepEqual(await evaluate(`[...document.querySelectorAll('[data-g4-smm-summary-format-focus-v346="pr"] td')].slice(2,5).map(n=>n.textContent.trim())`), ["0","1","1"]);
      assert.equal(await evaluate(`Boolean(document.querySelector('[data-g4-promotion-calendar-link*="g4-promotion-history"]'))`), true);
      await click(paidEvent + " [data-g4-promotion-open]");
      assert.equal(await evaluate(`document.querySelector('${paidCard}').open`), true);
      await evaluate(`(() => {
        const organicDay = document.querySelector('[data-g4-promotion-calendar-date="${source}"]');
        organicDay.value = '${today}'; organicDay.dispatchEvent(new Event('change',{bubbles:true}));
        const idea = state.gate4SmmContentV299.ideas.find(item=>item.id==='${source}');
        if (idea.scheduledDate !== '${today}') throw Error('Organic calendar day did not save');
        if (!/1 из 6/.test(document.querySelector('[data-g4-promotion-coverage]').textContent)) throw Error('Scheduled publication was not counted');
        const publication = g4SmmPublicationFromIdeaV299(idea);
        publication.status = "published"; publication.date = '${today}';
        publication.formatId = "";
        publication.formatLabel = "Карусель / подборка";
        nowGuideMarkWorkspaceChanged(); renderGate(); return true;
      })()`);
      assert.deepEqual(await evaluate(`[...document.querySelectorAll('[data-g4-smm-summary-format-focus-v346="g4-smm-format-v298-1"] td')].slice(3,5).map(n=>n.textContent.trim())`), ["0","Нет данных"]);
      assert.equal(await evaluate(`document.querySelector('[data-g4-smm-summary-format-focus-v346="g4-smm-format-v298-3"] td:nth-child(5)').textContent.trim()`), "1");
      assert.match(await evaluate("document.querySelector('[data-g4-promotion-coverage]').textContent"), /1 из 6/);
      await evaluate(`state.gate4SmmContentV299.ideas.find(item=>item.id==='${source}').scheduledDate = "";
        g4SmmPlanningRefreshV322(); true`);
      assert.match(await evaluate("document.querySelector('[data-g4-promotion-coverage]').textContent"), /0 из 6/);
      assert.equal(await evaluate(`document.querySelector('[data-g4-smm-week-day-v322="${today}"] [data-g4-smm-calendar-idea-v322="${source}"]').checkVisibility()`), true);
      await click(paidCard + " [data-g4-promotion-source-link]");
      await wait(`document.querySelector('${expandedIdea}')`);
      await click(ideaToggle);
      await setPlanWeeks(2);
      const nextWeek = await evaluate(`(() => {
        const select = document.querySelector('[data-g4-promotion-week]');
        select.value = select.options[1].value;
        select.dispatchEvent(new Event('change',{bubbles:true}));
        return select.value;
      })()`);
      assert.notEqual(nextWeek, today);
      await evaluate(`(() => {
        const date = document.querySelector('[data-g4-promotion-date="${pr}"]');
        date.value = '${nextWeek}'; date.dispatchEvent(new Event('change',{bubbles:true})); return true;
      })()`);
      await setPlanWeeks(1);
      assert.equal(await evaluate(`document.querySelector('[data-g4-smm-calendar-drop-v339="bank"] ${prEvent}').checkVisibility()`), true);
      assert.equal(await evaluate(`document.querySelector('[data-g4-promotion-week]').value`), today);
      const savedActivities = await evaluate("state.gate4SmmContentV299.ideas.filter(row=>row.promotionRowId).map(row=>[row.id,row.promotionRowId,row.promotionSourceIdeaId,row.scheduledDate])");
      assert.deepEqual(savedActivities, [[paid,"paidReach",source,today],[pr,"pr","",nextWeek],[email,"email","",today]]);
      const legacyReview = await evaluate(`(() => {
        const idea = g4SmmCreateIdeaV299("", { promotionRowId:"reviews", messageStageV1:"consider",
          messageTextV1:"Сохранённый запрос", scheduledDate:"${today}" });
        nowGuideMarkWorkspaceChanged(); renderGate();
        return idea.id;
      })()`);
      assert.equal(await evaluate(`document.querySelector('${visualization} [data-g4-smm-idea-card-v299="${legacyReview}"]') !== null &&
        document.querySelector('${calendar} [data-g4-promotion-open="${legacyReview}"]').checkVisibility()`), true);
      await evaluate(`(() => {
        const select = document.querySelector('[data-g4-promotion-base="format"]');
        select.value = 'g4-smm-format-v298-3';
        select.dispatchEvent(new Event('change',{bubbles:true}));
        return true;
      })()`);
      await click(mode("base"));
      assert.deepEqual(await priorityRows(), ["1","paidReach","3","4","paidSearch"]);
      await click(mode("all"));
      console.log("PASS native tool inventory and DOM identity, company-only rows, three scheduled activity types, filters, facts and source link");
      const customIdea = await evaluate(`(() => {
        const idea = g4SmmCreateIdeaV299("", { primaryTaskFormatId:"custom-format", insight:"Старая идея без направления" });
        nowGuideMarkWorkspaceChanged(); renderGate();
        return idea.id;
      })()`);
      const customCard = '[data-g4-smm-idea-card-v299="' + customIdea + '"]';
      const customCount = '[data-g4-smm-format-idea-count-v345="custom-format"]';
      assert.equal(await evaluate(`document.querySelector('${customCount}').textContent`), "1");
      await page.call("Emulation.setDeviceMetricsOverride", { width:420, height:900, deviceScaleFactor:1, mobile:false });
      assert.equal(await headerDelete(customCard), true);
      await click(customCard + ' [data-g4-smm-company-delete-idea]');
      assert.equal(await evaluate(`document.querySelector('${customCount}').textContent`), "0");
      await page.call("Emulation.setDeviceMetricsOverride", { width:1440, height:960, deviceScaleFactor:1, mobile:false });
      console.log("PASS delete button visible in collapsed and expanded cards, cancel keeps card collapsed, delete at 420px");
      await click(ideaToggle);
      await wait(`document.querySelector('${expandedIdea}')`);
      await evaluate("guruNavigateToGate('gate-3'); true");
      await wait(`!document.querySelector('${ideaOverlay}')`);
      await evaluate("guruNavigateToGate('gate-4'); true");
      await wait(`document.querySelector('${plan}')?.open`);
      if (!await evaluate(`document.querySelector('${discoverCard}').classList.contains('is-collapsed')`)) await click(ideaToggle);
      await click(ideaToggle);
      await wait(`document.querySelector('${expandedIdea}')`);
      assert.equal(await evaluate("guruQueueWorkspaceSave({durable:true})"), true);
      await evaluate("showLauncher(); true");
      await wait(`els.appShell.hidden && !document.querySelector('${ideaOverlay}') && !document.querySelector(':popover-open')`);
      const time = await evaluate("performance.timeOrigin");
      await page.call("Page.reload");
      await wait("performance.timeOrigin!==" + time + " && document.readyState === 'complete' && typeof g4MessageRecord === 'function'");
      await evaluate("Promise.resolve(window.guruLocalBundleReady).then(()=>true)");
      await evaluate("rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); true");
      await evaluate("openProject('message-synthetic-a')");
      await evaluate("guruNavigateToGate('gate-4'); true");
      await wait(`document.querySelector('${plan}')?.open`);
      await checkDeletion();
      await wait(`document.querySelector('${expandedIdea}')`);
      assert.deepEqual(await companyIdeas(), savedIdeas);
      assert.deepEqual(await evaluate(`state.gate4SmmContentV299.ideas.filter(row=>row.promotionRowId&&row.id!=='${legacyReview}').map(row=>[row.id,row.promotionRowId,row.promotionSourceIdeaId,row.scheduledDate])`), savedActivities);
      assert.equal(await evaluate(`state.gate4SmmContentV299.ideas.find(row=>row.id==='${legacyReview}').scheduledDate`), today);
      assert.equal(await evaluate("state.gate4SmmStrategyV298.promotionBase.format"), "g4-smm-format-v298-3");
      assert.deepEqual(await priorityRows(), ["1","paidReach","3","4","paidSearch"]);
      assert.equal(await evaluate("state.gate6Calendar.entries.filter(row=>row.id==='g4-promotion-history').length"), 1);
      assert.equal(await evaluate(`g3Gate4ImplementationV290('${paidConfig}').budget`), "Синтетический бюджет");
      assert.equal(await evaluate(`document.querySelector('${ideaOverlay}')`), null);
      console.log("PASS inline disclosure, cascade and refill survive reload");
      const articleFormat = "g4-smm-format-v298-4";
      const seoRow = group("consider") + ' [data-g4-smm-format-row-v298="' + articleFormat + '"]';
      const seoSummary = visualization + ' tr[data-g4-smm-summary-format-focus-v346="' + articleFormat + '"]';
      assert.equal(await evaluate(`document.querySelector('${seoRow}').checkVisibility()`), true);
      assert.match(await evaluate(`document.querySelector('${seoRow} td:nth-child(2)').textContent`), /Блог \/ SEO-статья.*Базовый план/);
      const seoVolume = () => evaluate(`[...document.querySelectorAll('${seoRow} [data-g4-promotion-volume] > *')].map(node=>node.textContent)`);
      assert.match(await evaluate(`document.querySelector('${seoSummary} td:nth-child(2)').textContent`), /3 статьи в неделю/);
      assert.deepEqual(await seoVolume(), ["3 статьи в неделю", "3 за период"]);
      await setPlanWeeks(2);
      assert.deepEqual(await seoVolume(), ["3 статьи в неделю", "6 за период"]);
      await evaluate(`(() => {
        window.confirm = () => true;
        guruGptRequest = async body => {
          window.seoPayload = body.project;
          return syntheticCompanyWorkflow(body.project, {title:'Критерии выбора на примере изделия', insight:'SEO-идея: раскрыть критерии выбора на примере'});
        };
        return true;
      })()`);
      const seoTopic = seoRow + " [data-g4-smm-company-topic]";
      await click(seoTopic);
      await click(seoRow + " [data-g4-smm-company-idea-add]");
      await wait("state.gate4SmmContentV299.ideas.some(row=>row.primaryTaskFormatId==='g4-smm-format-v298-4')");
      const seoIdea = await evaluate("state.gate4SmmContentV299.ideas.find(row=>row.primaryTaskFormatId==='g4-smm-format-v298-4').id");
      const seoCard = `[data-g4-smm-idea-card-v299="${seoIdea}"]`;
      const prepare = seoCard + ' [data-g4-promotion-prepare-blog]';
      assert.deepEqual(await evaluate("([seoPayload.direction,seoPayload.message,seoPayload.format,seoPayload.platforms.includes('Блог / Tilda Потоки')])"),
        ["consider","Компания помогает выбрать <набор>","Блог / SEO-статья",true]);
      assert.equal(await evaluate(`document.querySelector('${seoCard} [data-g4-smm-company-combination]').checkVisibility()`), true);
      const dates = await evaluate("g4SmmCalendarDaysV322(state.gate4SmmContentV299).slice(0,2).map(row=>row.value)");
      await evaluate(`(() => {
        const select = document.querySelector('[data-g4-smm-calendar-drop-v339="bank"] [data-g4-promotion-calendar-date="${seoIdea}"]');
        select.value = '${dates[0]}'; select.dispatchEvent(new Event('change',{bubbles:true}));
        return true;
      })()`);
      await click(prepare);
      await click(prepare);
      const article = await evaluate(`state.gate1BlogV304.articles.filter(row=>row.sourceIdeaId==='${seoIdea}').map(row=>[row.id,row.promotionScheduledDate])`);
      assert.equal(article.length, 1);
      assert.equal(article[0][1], dates[0]);
      const editor = companyBlog + ' [data-blog-id-v1="' + article[0][0] + '"]';
      await wait(`document.querySelector('${editor}').checkVisibility()`);
      const articleButton = `[data-g4-promotion-open-blog='["planned","${article[0][0]}"]']`;
      const articleDay = `[data-g4-promotion-blog-date='["planned","${article[0][0]}"]']`;
      const patchField = (selector, value, event = "input") => evaluate(`(() => {
        const control = document.querySelector(${JSON.stringify(selector)});
        control.value = ${JSON.stringify(value)};
        control.dispatchEvent(new Event(${JSON.stringify(event)}, {bubbles:true}));
        return true;
      })()`);
      await patchField(editor + ' [data-blog-field-v1="title"]', "Синтетическая SEO-статья");
      await patchField(editor + ' [data-blog-field-v1="publication_date"]', dates[1]);
      assert.equal(await evaluate(`document.querySelector(${JSON.stringify('[data-g4-smm-week-day-v322="'+dates[1]+'"] '+articleButton)}) !== null`), true);
      assert.deepEqual(await evaluate(`[...document.querySelectorAll('${seoSummary} td')].slice(3,5).map(n=>n.textContent)`), ["1","Нет данных"]);
      assert.match(await evaluate("document.querySelector('[data-g4-promotion-coverage]').textContent"), /1 из 12/);
      await patchField(articleDay, "", "change");
      assert.equal(await evaluate(`document.querySelector(${JSON.stringify('[data-g4-smm-calendar-drop-v339="bank"] '+articleButton)}) !== null`), true);
      assert.equal(await evaluate(`document.querySelector('${editor} [data-blog-field-v1="publication_date"]').value`), dates[1]);
      assert.equal(await evaluate(`state.gate1BlogV304.articles.find(row=>row.id==='${article[0][0]}').promotionScheduledDate`), "");
      await patchField(articleDay, dates[1], "change");
      const url = "https://example.test/blog/old-seo";
      const oldArticle = await evaluate(`(() => {
        const row = gate1BlogNewArticleV304();
        Object.assign(row,{title:'Прежняя запись статьи',public_url:'${url}',publication_date:'${dates[1]}'});
        state.gate1BlogV304.articles.push(row);
        return row.id;
      })()`);
      await click(seoCard + " [data-g4-smm-idea-convert-v299]");
      await wait(`document.querySelector('${seoCard} [data-g4-smm-publication-card-v299]')`);
      await click(seoCard + ' [data-g4-smm-workflow-mode-v342="edit"]');
      const publication = await evaluate(`state.gate4SmmContentV299.publications.find(row=>row.sourceIdeaId==='${seoIdea}').id`);
      const pubField = key => `[data-g4-smm-publication-id-v299="${publication}"][data-g4-smm-publication-field-v299="${key}"]`;
      await patchField(pubField("link"), url);
      await patchField(pubField("status"), "published", "change");
      assert.deepEqual(await evaluate(`[...document.querySelectorAll('${seoSummary} td')].slice(3,5).map(n=>n.textContent)`), ["0","Нет данных"]);
      await patchField(pubField("date"), dates[0]);
      assert.deepEqual(await evaluate(`[...document.querySelectorAll('${seoSummary} td')].slice(3,5).map(n=>n.textContent)`), ["0","1"]);
      assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(articleButton)}).length`), 1);
      assert.match(await evaluate("document.querySelector('[data-g4-promotion-coverage]').textContent"), /1 из 12/);
      await patchField(editor + ' [data-blog-field-v1="publication_date"]', dates[0]);
      assert.equal(await evaluate(`state.gate1BlogV304.articles.find(row=>row.id==='${article[0][0]}').promotionScheduledDate`), dates[1]);
      await evaluate("window.confirm = () => true; true");
      await click(seoCard + " [data-g4-smm-company-delete-idea]");
      assert.equal(await evaluate(`state.gate4SmmContentV299.ideas.some(row=>row.id==='${seoIdea}')`), false);
      assert.deepEqual(await evaluate(`[...document.querySelectorAll('${seoSummary} td')].slice(3,5).map(n=>n.textContent)`), ["0","1"]);
      assert.equal(await evaluate(`state.gate1BlogV304.articles.find(row=>row.id==='${oldArticle}').publication_date`), dates[1]);
      assert.deepEqual(await evaluate(`state.gate4SmmContentV299.publications.filter(row=>row.id==='${publication}').map(row=>[row.sourceIdeaId,row.status,row.link])`), [["","published",url]]);
      const savedSeo = await evaluate(`state.gate1BlogV304.articles.find(row=>row.id==='${article[0][0]}')`);
      assert.equal(await evaluate("guruQueueWorkspaceSave({durable:true})"), true);
      await evaluate("showLauncher(); true");
      const seoReload = await evaluate("performance.timeOrigin");
      await page.call("Page.reload");
      await wait("performance.timeOrigin!==" + seoReload + " && document.readyState==='complete' && typeof gate4BlogHtmlV304==='function'");
      await evaluate("Promise.resolve(window.guruLocalBundleReady).then(()=>true)");
      await evaluate("rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();true");
      await evaluate("openProject('message-synthetic-a')");
      await evaluate("guruNavigateToGate('gate-4');true");
      await wait(`document.querySelector('${seoRow}')?.checkVisibility()`);
      assert.deepEqual(await evaluate(`state.gate1BlogV304.articles.find(row=>row.id==='${article[0][0]}')`), savedSeo);
      assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(articleButton)}).length`), 1);
      console.log("PASS SEO base row, one idea, one original article, calendar and editor dates, one published fact, durable reopen");
      if (new URL(app).port === "3000") console.log("PASS working browser " + await evaluate("GURU_BUILD_INFO.version"));
      return;
    }
    const formatId = "g4-smm-format-v298-2";
    const topicId = topicChoice.value;
    const syncIdeas = savedIdeas.filter(row=>row[5] !== "g4-smm-format-v298-3");
    assert.deepEqual(syncIdeas.map(row=>row.slice(1,5)), [
      ["discover", "", "Компания знакомит", "Ручная идея компании"],
      ["return", "", "Компания повторяет", "Показать покупателям, как вернуться к уже знакомой услуге."],
      ["return", "", "Компания напоминает", "Снять продолжение с приглашением повторить опыт."],
      ["consider", "", "Компания помогает выбрать <набор>", "Разобрать типичную ситуацию выбора в формате мини-кейса."],
    ]);
    assert.deepEqual(syncIdeas.at(-1).slice(5), [formatId, topicId]);
    assert.deepEqual(savedIdeas[1].slice(5), savedIdeas[2].slice(5));
    assert.deepEqual(await evaluate(`(() => {
      const payload = companyIdeaMock.requests[4].project;
      const format = g4SmmStrategyEnsureV298().formats.find(row=>row.id === '${formatId}');
      return [payload.task === format.task, payload.format === format.format,
        JSON.stringify(payload.platforms) === JSON.stringify(g4SmmFormatPlatformsV299(format))];
    })()`), [true, true, true]);
    assert.equal(await evaluate(`document.querySelector('${group("consider")} [data-g4-smm-format-idea-count-v345="${formatId}"]').textContent`), "1");
    assert.deepEqual(await evaluate("companyIdeaMock.requests.slice(0,5).map(body => [body.domain,body.consent,body.project.scope,body.project.productId,body.project.direction,body.project.message,Boolean(body.project.topic)])"), [
      ["company_content_idea",true,"company","","discover","Компания знакомит",true],
      ["company_content_idea",true,"company","","return","Компания повторяет",true],
      ["company_content_idea",true,"company","","return","Компания повторяет",true],
      ["company_content_idea",true,"company","","return","Компания напоминает",true],
      ["company_content_idea",true,"company","","consider","Компания помогает выбрать <набор>",true],
    ]);
    await evaluate(`state.project.catalogItemsV189.push(...companyIdeaMock.catalog); nowGuideMarkWorkspaceChanged(); renderGate(); true`);
    await changeProduct("p1");
    const productPlan = '[data-gate-scope="product"] [data-g4-platform-v1="smm"]';
    assert.deepEqual(await evaluate(`[document.querySelectorAll('${plan} [data-g4-smm-topic-idea-add-v345]').length,
      document.querySelectorAll('${productPlan} [data-g4-product-plan-v1="p1"] [data-g4-smm-company-direction]').length]`), [0, 3]);
    const productIdeas = productId => evaluate(`(state.gate4ProductSmmV523?.byProduct?.[${JSON.stringify(productId)}]?.content.ideas || []).map(row=>[row.id,row.productId,row.messageStageV1 || ""])`);
    const savedProductIdeas = await productIdeas("p1");
    assert.deepEqual(await productIdeas("p2"), []);
    assert.deepEqual(await companyIdeas(), savedIdeas);
    const deletionPreservesCompany = await evaluate(`(() => {
      const copy = structuredClone(state);
      megaPlatformDeleteCollectV1('product','p1',copy,true);
      const idea = copy.gate4SmmContentV299.ideas.find(row => row.id === ${JSON.stringify(legacyIdea.id)});
      const publication = copy.gate4SmmContentV299.publications.find(row => row.id === idea?.publicationId);
      return [idea?.id, idea?.productId, idea?.insight, publication?.sourceIdeaId, publication?.productId];
    })()`);
    assert.deepEqual(deletionPreservesCompany, [legacyIdea.id, "", legacyIdea.insight, legacyIdea.id, ""]);
    console.log("PASS live messages for all rows and three stages, no manual picker, cleared state, current generation, unchanged prior ideas and legacy links");
    await evaluate(`(() => {
      window.auditMock = { consent:false, fail:false, requests:[] };
      window.confirm = () => auditMock.consent;
      guruGptRequest = async body => {
        auditMock.requests.push(body);
        if (auditMock.fail) throw Error('Синтетический отказ провайдера');
        return { marketing_audit:1, questions:body.project.questions.map((q, index) => {
          const relevant = q.sources.filter(source=>source.text);
          const allConfirmed = relevant.length && q.sources.every(source=>source.status==='confirmed' && source.text);
          const verdict = allConfirmed ? 'ready' : !relevant.length ? 'unconfirmed' :
            index===7 && relevant.length>=2 ? 'conflict' : index===6 ? 'unconfirmed' : 'partial';
          return { question_id:q.question_id, source_version:q.source_version, verdict,
            answer:'Тестовый ответ '+q.question_id, reason:'Синтетическое основание', needed:'Проверьте поле',
            source_ids:relevant.map(source=>source.id), target_field_ids:q.sources.map(source=>source.field_id).filter(Boolean) };
        }) };
      };
      return true;
    })()`);
    const audit = async (scope, productId) => {
      await openDetails(logic(scope));
      await openDetails(block(scope) + ' [data-g4-message-lazy="review"]');
      await click(action(scope, "audit"));
      await wait(record(scope, productId) + '?.auditV8?.rows.length === 10');
    };
    await click(action("company", "audit"));
    assert.equal(await evaluate("auditMock.requests.length"), 0);
    await evaluate("auditMock.consent = true; true");
    await audit("company");
    await audit("product", "p1");
    assert.equal(await evaluate(record("product", "p2") + "?.auditV8 || null"), null);
    assert.deepEqual(await evaluate("auditMock.requests.map(r=>[r.project.scope,r.project.productId,r.project.questions.length])"), [["company","",10],["product","p1",10]]);
    const verdicts = await evaluate(record("product", "p1") + ".auditV8.rows.map(row=>row.verdict)");
    assert.deepEqual([...new Set(verdicts)].sort(), ["conflict", "partial", "ready", "unconfirmed"]);
    const checkedBeforeError = await evaluate(record("product", "p1") + ".auditV8");
    await evaluate("auditMock.fail = true; true");
    await click(action("product", "audit"));
    await wait(`document.querySelector('${block("product")} .g4-message-audit-status [role=alert]')?.textContent.includes('Синтетический отказ')`);
    assert.deepEqual(await evaluate(record("product", "p1") + ".auditV8"), checkedBeforeError);
    await evaluate("auditMock.fail = false; true");
    await variant("product", "Знакомство P1", true);
    assert.equal((await directions())[0][2], "Компания знакомит");
    assert.equal(await evaluate("document.querySelector('[data-gate-scope=product] [data-g4-smm-company-plan]')"), null);
    console.log("PASS paid-consent guard, ten owned rows, four verdicts and provider failure");
    assert.equal(await status("company"), "Согласовано");
    assert.equal(await evaluate(record("product", "p1") + "?.approved || null"), null);
    await edit("product", [["O1", "offer"], ["Задача P1", "problem"], ["Доказательство бренда", "brand"]]);
    assert.equal(await evaluate(`document.querySelector('${block("product")} [data-g4-message-summary-row="arguments"]').textContent.includes('Источник · Подтверждено')`), true);
    assert.equal(await evaluate(`document.querySelector('${block("product")} [data-g4-message-summary-row="proof"]').textContent.includes('Пока не подтверждено')`), true);
    assert.equal(await status("product", "p1"), "Черновик");
    await approve("product");
    await changeProduct("p2");
    assert.equal(await status("product", "p2"), "Черновик");
    await edit("product", [["O2", "offer"], ["Задача P2", "problem"], ["Отличие P2", "difference"]]);
    await approve("product");
    await audit("product", "p2");
    await variant("product", "Знакомство P2", true);
    assert.deepEqual(await evaluate(record("product", "p2") + ".approved.stageMessages"), []);
    await changeProduct("p1");
    assert.equal(await evaluate(record("product", "p1") + ".approved.stageMessages[0].text"), "Знакомство P1");
    await openDecision("product");
    const approvals = async () => evaluate(`[${record("company")},${record("product", "p1")},${record("product", "p2")}].map(r=>r.approved.lines[0].text)`);
    assert.deepEqual(await approvals(), ["B", "O1", "O2"]);
    assert.deepEqual(await evaluate(`['company','product'].map(scope=>document.querySelector('[data-gate-scope="'+scope+'"] [data-g4-platform-v1="smm"] .g4-message-thesis')?.textContent)`), ["B", "O1"]);
    await click(action("product", "edit"));
    await evaluate(`document.querySelector('${block("product")} textarea').value = 'Отменённая правка'; true`);
    await click(action("product", "cancel"));
    await click(action("product", "edit"));
    await evaluate(`window.staleMessageForm = document.querySelector('${block("product")} form'); staleMessageForm.elements.message0.value = 'Чужой текст'; true`);
    await changeProduct("p2");
    await evaluate("staleMessageForm.dispatchEvent(new Event('submit', { bubbles:true })); true");
    await changeProduct("p1");
    assert.deepEqual(await approvals(), ["B", "O1", "O2"]);
    await evaluate("guruV194ExactRecords('jtbd','product',guruV194Product('p1',state))[0].value='Новая задача P1'; nowGuideMarkWorkspaceChanged(); renderGate(); true");
    assert.deepEqual(await Promise.all([status("company"), status("product", "p1"), status("product", "p2")]), ["Согласовано", "Требует пересмотра", "Есть изменения для согласования"]);
    assert.deepEqual(await evaluate(`(() => {
      const rows=g4MessageAuditRows(g4MessageModel('product',guruV194Product('p1',state)));
      return [rows[0].verdict,rows[3].verdict,rows[8].verdict];
    })()`), ["stale", verdicts[3], verdicts[8]]);
    await approve("product");
    assert.equal(await evaluate(record("product", "p1") + ".history[0].lines[0].text"), "O1");
    assert.equal(await status("product", "p1"), "Согласовано");
    await evaluate("guruV349ProjectBrandPurposeRecord(state).value='Изменённый общий факт'; nowGuideMarkWorkspaceChanged(); renderGate(); true");
    assert.deepEqual(await Promise.all([status("company"), status("product", "p1"), status("product", "p2")]), ["Требует пересмотра", "Требует пересмотра", "Требует пересмотра"]);
    assert.deepEqual(await approvals(), ["B", "O1", "O2"]);
    assert(await evaluate("[...document.querySelectorAll('.g4-message-channel')].every(channel => channel.textContent.includes('повторной сверки'))"));
    const checkStates = await evaluate(`g4MessageModel('product',g4ProductPickSelected()).review.map(row=>row.status)`);
    assert.equal(checkStates.length, 10);
    assert.equal(checkStates[0], "confirmed");
    const clickSource = async (test, includeMissing = false) => {
      await openDetails(logic("product"));
      await openDetails(sources("product"));
      if (includeMissing) await evaluate(`document.querySelector('${missingSources("product")}').open=true; true`);
      return evaluate(`(() => {
      const root = document.querySelector('${sources("product")}');
      const source = [...root.querySelectorAll('.g4-message-source-link')].find(node=>(${test})(JSON.parse(node.dataset.g4MessageSource)));
      if (!source?.checkVisibility()) return false; source.click(); return true; })()`);
    };
    assert.equal(await clickSource("target=>target.gateId==='gate-2' && target.productId==='p1'"), true);
    await wait(`activeGateId==='gate-2' && document.querySelector('[data-g2sb-id="product-landing"][data-g2sb-product-id="p1"]').open`);
    await evaluate("guruNavigateToGate('gate-4'); true");
    await wait("document.querySelectorAll('[data-g4-message-scope]').length === 2");
    assert.equal(await clickSource("target=>target.kind==='gate1-unit' && target.field==='ltv'", true), true);
    await wait(`activeGateId==='gate-1' && (document.activeElement?.dataset.uv130Field === 'ltv' || document.activeElement?.dataset.unitCalculatorProduct === 'p1')`);
    await evaluate("guruNavigateToGate('gate-4'); true");
    await wait("document.querySelectorAll('[data-g4-message-scope]').length === 2");
    await openDetails(logic("product"));
    await openDetails(sources("product"));
    const readSource = await evaluate(`(() => {
      const source = document.querySelector('${sources("product")} [data-source-fact="problem"] .g4-message-source-link');
      if (JSON.parse(source.dataset.g4MessageSource).recordId !== 'p1-jtbd') return false;
      source.focus();
      return document.activeElement === source;
    })()`);
    assert.equal(readSource, true);
    await page.call("Input.dispatchKeyEvent", { type:"keyDown", key:" ", code:"Space", text:" ", windowsVirtualKeyCode:32 });
    await page.call("Input.dispatchKeyEvent", { type:"keyUp", key:" ", code:"Space", windowsVirtualKeyCode:32 });
    await wait("activeGateId==='gate-0' && document.querySelector('[data-gate0-scope-record=\"p1-jtbd\"]:focus')");
    assert.equal(await evaluate("guruV194SelectedProduct(state).id"), "p1");
    await evaluate("guruNavigateToGate('gate-4'); true");
    await wait("document.querySelectorAll('[data-g4-message-scope]').length===2");
    await page.call("Emulation.setDeviceMetricsOverride", { width: 420, height: 900, deviceScaleFactor: 1, mobile: false });
    await openDetails(logic("company"));
    await openDetails(sources("company"));
    await openDetails(logic("product"));
    await openDetails(sources("product"));
    await verifySources("company", true);
    await verifySources("product", true);
    await captureSources(420);
    await openDetails(sources("company") + ' [data-g4-message-lazy="list:competitors"]');
    await openDecision("product");
    await click(action("product", "edit"));
    assert(await evaluate("document.documentElement.scrollWidth <= innerWidth + 2"));
    assert(await evaluate(`[...document.querySelectorAll('[data-stage-card][aria-hidden=false]')].every(card => {
      const bounds = card.getBoundingClientRect();
      const scene = card.parentNode.getBoundingClientRect();
      const buttons = card.querySelector('footer').getBoundingClientRect();
      return bounds.left >= scene.left && bounds.right <= scene.right && buttons.bottom <= bounds.bottom;
    })`));
    assert.equal(await evaluate(`new Set([...document.querySelectorAll('${block("company")} [data-g4-message-stage]')]
      .map(stage=>Math.round(stage.getBoundingClientRect().top))).size`), 3);
    await click(stage("company", "consider") + ' [data-stage-go="1"]');
    await evaluate(`(() => {
      const flow = document.querySelector('${stage("company", "consider")} [data-stage-flow]');
      return Promise.allSettled(flow.getAnimations({subtree:true}).map(animation => animation.finished)).then(() => true);
    })()`);
    assert.deepEqual(await coverFlowGeometry("company", "consider"), approvedGeometry);
    assert.deepEqual(await coverFlowGeometry("product", "consider"), approvedGeometry);
    await captureFlow(420);
    await click(action("product", "cancel"));
    console.log("PASS source links and mobile layout");
    const generated = (scope, id) => record(scope, id) + "?.generatedV1";
    const generate = scope => click(action(scope, "generate"));
    await evaluate(`(() => {
      window.copyMock = { allow:false, mode:'ok', requests:[], expected:${JSON.stringify(exampleCopy)}, methodSteps:${JSON.stringify(methodSteps)} };
      window.confirm = () => copyMock.allow;
      guruGptRequest = async (body, options) => {
        copyMock.requests.push(body);
        if (copyMock.mode === 'fail') throw Error('Синтетический отказ генерации');
        options?.onStart?.({job:'synthetic-copy'});
        const run = () => {
          const claims = body.project.facts.filter(fact=>fact.use==='claim' && ['offer','benefit'].includes(fact.id)).map(fact=>fact.id);
          const source = (id, gate) => {
            const fact = body.project.facts.find(fact=>fact.id===id) || body.project.facts.find(fact=>fact.gate===gate);
            return fact ? [fact.id] : claims.slice(0, 1);
          };
          const analysis = [
            {id:'audience', conclusion:'Отдельная аудитория текущего контекста', source_ids:source('audience')},
            {id:'need', conclusion:'Потребность определяет ценность', source_ids:source('problem')},
            {id:'demand', conclusion:'Вывод из наблюдений Gate 1', source_ids:source('marketNotes','gate-1')},
            {id:'trust', conclusion:'Учитываем проверку маршрута Gate 2', source_ids:source('routeCheck','gate-2')},
            {id:'expression', conclusion:'Оффер согласован с ограничениями маршрута', source_ids:claims}
          ];
          const variants = ['discover','consider','return'].flatMap((stage,g) => [1,2,3].map((number,i) =>
            ({slot:stage+'-'+number,text:copyMock.expected[g*3+i], source_ids:claims,basis:[copyMock.methodSteps[g*3+i],'expression']})));
          return {message_copy:1, analysis, variants};
        };
        if (copyMock.mode === 'defer') return new Promise(resolve => { copyMock.resolve = () => resolve(run()); });
        return run();
      };
      return true;
    })()`);
    await generate("company");
    assert.equal(await evaluate("copyMock.requests.length"), 0);
    const safeCompany = await evaluate(record("company") + "?.approved");
    const safeProduct = await evaluate(record("product", "p1") + "?.approved");
    const manual = await evaluate(record("company") + "?.stagesV8");
    await evaluate(`(() => {
      state.projectComparison.competitors[0].bergenV543 = {positioning:'Синтетическое позиционирование конкурента'};
      copyMock.allow = true;
      return true;
    })()`);
    await generate("company");
    await wait(generated("company") + "?.stages.return.length===3");
    await generate("product");
    await wait(generated("product", "p1") + "?.stages.return.length===3");
    assert.equal(await evaluate(generated("product", "p2") + "||null"), null);
    assert.deepEqual(await evaluate("copyMock.requests.map(req=>[req.domain,req.consent,req.force_refresh,req.project.scope,req.project.productId])"),
      [["message_copy",true,true,"company",""],["message_copy",true,true,"product","p1"]]);
    assert.deepEqual(await evaluate(`[...new Set(copyMock.requests[0].project.facts.map(fact=>fact.gate))].sort()`), ["gate-0","gate-1","gate-2"]);
    assert.equal(await evaluate("copyMock.requests[0].project.facts.some(fact=>fact.id==='marketNotes' && fact.text.includes('Синтетическое позиционирование'))"), true);
    assert.equal(await evaluate("copyMock.requests[1].project.facts.some(fact=>fact.id==='marketNotes' && fact.text.includes('Синтетическое позиционирование'))"), false);
    assert.equal(await evaluate("copyMock.requests[0].project.checks.length===10 && copyMock.requests[0].project.checks.some(check=>check.conclusion)"), true);
    await openDetails(logic("company"));
    assert.equal(await evaluate(`document.querySelectorAll('${logic("company")} [data-message-analysis-chain] .g4-message-rail > li').length`),8);
    assert.match(await evaluate(`document.querySelector('${logic("company")} [data-message-analysis-chain]').textContent`), /Вывод из наблюдений Gate 1/);
    assert.deepEqual(await evaluate(record("company") + "?.stagesV8"), manual);
    assert.deepEqual(await evaluate(record("company") + "?.approved"), safeCompany);
    assert.deepEqual(await evaluate(record("product", "p1") + "?.approved"), safeProduct);
    const preserved = stage("company") + ' [data-stage-card="0"]';
    await click(stage("company") + ' [data-stage-go="0"]');
    await click(preserved + " [data-stage-suggestion]");
    assert.equal(await evaluate(`document.querySelector('${stage("company")} [data-stage-form] textarea').value`), exampleCopy[0]);
    await click(stage("company") + " [data-stage-cancel]");
    assert.deepEqual(await evaluate(record("company") + "?.stagesV8"), manual);
    await click(stage("company") + ' [data-stage-go="1"]');
    await click(stage("company") + ' [data-stage-card="1"] [data-stage-select]');
    const selection = await evaluate(record("company") + ".stagesV8.discover.variants[1]");
    assert.deepEqual(new Set(selection.sources), new Set(["offer","benefit"]));
    assert.deepEqual(selection.basis, ["need","expression"]);
    assert.equal(selection.basisSteps[1].conclusion, "Оффер согласован с ограничениями маршрута");
    assert.deepEqual(await evaluate(record("company") + "?.approved"), safeCompany);
    const initial = await evaluate(generated("product", "p1"));
    await evaluate("copyMock.mode='fail'; true");
    await generate("product");
    await wait(`document.querySelector('${block("product")} [data-g4-message-generation] [role=alert]')?.textContent.includes('Синтетический отказ генерации')`);
    assert.deepEqual(await evaluate(generated("product", "p1")), initial);
    await evaluate("copyMock.mode='defer'; true");
    await generate("product");
    await wait("typeof copyMock.resolve==='function'");
    await evaluate(`(() => {
      const landing = g2wRecord(g2wDef('landing'),'p1',true,state);
      window.landingBeforeMessageRace=structuredClone({steps:landing.steps,values:landing.values});
      landing.values.route='website';
      const config=G2_SERVICE_BLOCK_CONFIGS.get('product-landing');
      for(const step of config.steps) {
        const review=step.manualReferenceReview?.({step,product_id:'p1',workspace:state});
        const context=step.checklistContext?.({product_id:'p1',workspace:state});
        landing.steps[step.step_id]={result:'done',params:review?{referenceReviewKey:review.key}:context?{checklistContextV1:context}:{}};
      }
      if(g2wStatus(g2wDef('landing'),'p1',state)!=='ready')throw Error('Synthetic landing checklist incomplete');
      nowGuideMarkWorkspaceChanged(); renderGate(); copyMock.resolve(); return true;
    })()`);
    await wait(`document.querySelector('${block("product")} [data-g4-message-generation] [role=alert]')?.textContent.includes('Источники или выводы сверки изменились')`);
    assert.deepEqual(await evaluate(generated("product", "p1")), initial);
    assert.equal(await evaluate(`document.querySelector('${stage("product")} [data-stage-card="1"] [data-stage-select]').disabled`), true);
    await click(stage("product") + ' [data-stage-go="1"]');
    await click(stage("product") + ' [data-stage-card="1"] [data-stage-edit]');
    await evaluate(`document.querySelector('${stage("product")} [data-stage-form]').requestSubmit(); true`);
    const staleReplay = await evaluate(record("product", "p1") + ".stagesV8.discover.variants[1]");
    assert.deepEqual(staleReplay.versions, initial.stages.discover[1].versions);
    assert.equal(await evaluate(`document.querySelector('${stage("product")} [data-stage-card="1"] [data-stage-select]').disabled`), true);
    await evaluate("Object.assign(g2wRecord(g2wDef('landing'),'p1',false,state),landingBeforeMessageRace); nowGuideMarkWorkspaceChanged(); renderGate(); true");
    console.log("PASS generation scope, refusal, nine usable slots, manual drafts/approvals, provenance and stale source race");
    if (await messageOpen()) await click(companyHeader);
    await wait(messagePreference + " === false");
    const saved = await evaluate("guruQueueWorkspaceSave({durable:true})");
    assert.equal(saved, true);
    const time = await evaluate("performance.timeOrigin");
    await page.call("Page.reload");
    await wait("performance.timeOrigin!==" + time + " && document.readyState === 'complete' && typeof g4MessageRecord === 'function'");
    await evaluate("Promise.resolve(window.guruLocalBundleReady).then(()=>true)");
    await evaluate("rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce(); true");
    await evaluate("openProject('message-synthetic-a')");
    await evaluate("guruNavigateToGate('gate-4'); true");
    await wait("document.querySelectorAll('[data-g4-message-scope]').length===2");
    assert.equal(await messageOpen(), false);
    assert.deepEqual(await evaluate(`[document.querySelector('${companyBlog}').open,
      gate1BlogArticleV304(${JSON.stringify(savedArticleId)})?.title]`), [true, "Синтетическая статья компании"]);
    assert.equal(await evaluate(`(() => {
      const item = nowGuideGate4Items().find(row => row.kind === 'gate4-message' && row.scope === 'company');
      if (item?.selector !== ${JSON.stringify(companyHeader)}) return false;
      nowGuideReveal34({ ...item, gateId:'gate-4' });
      return document.querySelector('${companyMessage}').open;
    })()`), true);
    console.log("PASS message collapse and blog edit survive reload; navigator opens the message");
    assert.deepEqual(await approvals(), ["B", "O1", "O2"]);
    assert.deepEqual(await Promise.all([status("company"), status("product", "p1"), status("product", "p2")]), ["Требует пересмотра", "Требует пересмотра", "Требует пересмотра"]);
    assert.deepEqual(await companyIdeas(), savedIdeas);
    await checkDeletion();
    assert.equal(await evaluate(`document.querySelector('${visualizationBlock}').open`), true);
    assert.deepEqual(await productIdeas("p1"), savedProductIdeas);
    assert.deepEqual(await productIdeas("p2"), []);
    assert.equal(await evaluate(`document.querySelector('${plan}').open &&
      document.querySelector('${period}').checkVisibility() && g1CollapsedSet().has('g4-smm-strategy-company-v298')`), true);
    assert.deepEqual(await evaluate("g4SmmStrategyEnsureV298().planningPeriod"), { count:1, unit:"week" });
    assert.deepEqual((await snapshotPeriod()).placements, initialProjection.placements);
    assert.equal((await snapshotPeriod()).sameRows, true);
    assert.deepEqual(await evaluate(`state.gate4SmmContentV299.ideas.find(row=>row.id===${JSON.stringify(legacyIdea.id)})`), legacyIdea);
    assert.equal(await evaluate(`document.querySelector('${legacyCard} > .g1-card-body').checkVisibility()`), true);
    assert.deepEqual((await directions()).map(row=>row[2]),
      await evaluate(`g4MessageChoices(${record("company")}).map(row=>row.text)`));
    assert.equal(await evaluate(`(() => { const copy=structuredClone(state); const meta={id:'message-other',name:'Другой проект'};
      const sibling=createFreshWorkspace(meta); return !g4MessageRecord({scope:'product',productId:'p1'},sibling) &&
      !g4MessageRecord({scope:'company'},sibling) && !!g4MessageRecord({scope:'company'},copy); })()`), true);
    const history = block("product") + ' [data-g4-message-lazy="history"]';
    await openDetails(logic("product"));
    await openDetails(history);
    assert.equal(await evaluate(`document.querySelector('${history} .g4-message-thesis').textContent`), "O1");
    assert.deepEqual(await evaluate(`[${record("company")},${record("product","p1")},${record("product","p2")}].map(row =>
      [row.stagesV8.discover.variants[0].text, row.auditV8.rows.length])`), [["Компания знакомит",10],["Знакомство P1",10],["Знакомство P2",10]]);
    assert.equal(await evaluate(generated("company") + ".stages.discover[0].text"), exampleCopy[0]);
    assert.equal(await evaluate(generated("company") + ".analysis.length"),5);
    assert.deepEqual(await evaluate(record("company") + ".stagesV8.discover.variants[1].basisSteps"), selection.basisSteps);
    assert.equal(await evaluate(generated("product", "p1") + ".stages.return[2].text"), exampleCopy[8]);
    console.log("PASS durable reopen and history disclosure");
    const deletion = await evaluate(`(() => {
      const copy = structuredClone(state);
      megaPlatformDeleteCollectV1('product','p1',copy,true);
      return [g4MessageRecord({scope:'product',productId:'p1'},copy),
        g4MessageRecord({scope:'product',productId:'p2'},copy)?.approved.lines[0].text,
        g4MessageRecord({scope:'company'},copy)?.approved.lines[0].text];
    })()`);
    assert.deepEqual(deletion, [null, "O2", "B"]);
    console.log("PASS isolated deletion plan");
    await evaluate(`window.confirm = () => true;
      guruGptRequest = () => new Promise(resolve => { window.finishOldIdea = resolve; }); true`);
    await chooseTopic("return");
    assert.equal(await evaluate(`document.querySelector('${button("return")}').textContent`), "✓ Идея сформирована");
    await click(button("return"));
    assert.equal(await evaluate("typeof finishOldIdea"), "undefined");
    await chooseTopic("discover", 1);
    await issueIdea("discover");
    assert.equal(await evaluate("openProject('message-synthetic-b')"), true);
    assert.equal(await evaluate("activeProjectId"), "message-synthetic-b");
    assert.equal(await evaluate(record("company") + " ?? null"), null);
    assert.equal(await evaluate(record("product", "p1") + " ?? null"), null);
    assert.equal(await evaluate("openProject('message-synthetic-a')"), true);
    await evaluate("guruNavigateToGate('gate-4'); true");
    await wait(`document.querySelector('${button("discover")}')?.disabled === true`);
    await evaluate("finishOldIdea({company_content_idea:1,insight:'Идея из прежней сессии.'}); true");
    await wait(`document.querySelector('${button("discover")}')?.disabled === false`);
    assert.deepEqual(await companyIdeas(), savedIdeas);
    assert.deepEqual(await approvals(), ["B", "O1", "O2"]);
    console.log("PASS discarded reply from previous workspace session and restored generation control");
    const build = await evaluate("GURU_BUILD_INFO.version");
    console.log("PASS two scopes, B/O1/O2, channel access, cancellation, targeted invalidation, source navigation, 420 px, durable reload");
    const allChecks = await evaluate(`[g4MessageModel('company',null).review, ...['p1','p2'].map(id =>
      g4MessageModel('product',guruV194Product(id,state)).review)].map(rows=>rows.map(row=>row.status))`);
    console.log("Checks for company, P1, P2: " + JSON.stringify(allChecks));
    if (new URL(app).port === "3000") console.log("PASS working browser " + build);
  } finally {
    await browser.call("Target.disposeBrowserContext", { browserContextId });
    page?.ws.close();
    browser.ws.close();
  }
}

if (process.env.GURU_MESSAGE_BROWSER === "1" || process.env.GURU_IDEA_FOCUS_BROWSER === "1" ||
    process.env.GURU_PROMOTION_BENCH === "1" || process.env.GURU_PROMOTION_CONTRAST_BROWSER === "1" ||
    process.env.GURU_SEO_CADENCE_BROWSER === "1" || process.env.GURU_PROMOTION_DISCLOSURE_BROWSER === "1" ||
    process.env.GURU_CONTENT_VOLUME_BROWSER === "1" || process.env.GURU_IDEA_DISCLOSURE_BROWSER === "1" ||
    process.env.GURU_IDEA_TITLES_BROWSER === "1" || process.env.GURU_COMPANY_WORKFLOW_BROWSER === "1" ||
    process.env.GURU_PAID_REACH_BROWSER === "1" || process.env.GURU_COMPANY_USP_BROWSER === "1" ||
    process.env.GURU_PRODUCT_PLAN_BROWSER === "1" || process.env.GURU_MESSAGE_REORG_BROWSER === "1" ||
    process.env.GURU_STRATEGIC_SYNC_BROWSER === "1" || process.env.GURU_MESSAGE_PENDING_BROWSER === "1") await runBrowser();

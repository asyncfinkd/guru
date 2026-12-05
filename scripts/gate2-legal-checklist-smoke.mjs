// Gate 2 «Юридическая защита · Компания»: чек-лист по законодательству.
// Node-only, синтетические данные: серверные признаки site-check, валидация API,
// перестройка чек-листа, вердикты, история ручных отметок, сохранность исходных шагов.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import vm from 'node:vm';
const same = (actual, expected, message) => assert.equal(JSON.stringify(actual), JSON.stringify(expected), message);

const require = createRequire(import.meta.url);
const { legalTerms, diagnose } = require('../site-check.cjs');
const api = require('../site-check-api.cjs');

// 1. Server markers: booleans only, scripts ignored.
const ruPage = `<html><head><script>var x="ИНН 0000000000 цели";</script></head><body>
  <h1>Политика обработки персональных данных</h1><p>Оператор: ООО «Ромашка», ИНН&nbsp;7701234567, ОГРН 1027700123456.
  Адрес: г. Москва, ул. Тверская, 1. Телефон +7 (495) 123-45-67, email info@romashka.example.</p>
  <p>Цели обработки персональных данных. Права субъекта персональных данных. Срок хранения — 3 года.
  Мы используем cookie и Яндекс Метрику. Документ составлен по 152-ФЗ. Отзыв согласия — письмом.</p></body></html>`;
const ru = legalTerms(ruPage);
for (const id of ['pd', 'operator', 'company', 'inn', 'ogrn', 'address', 'email', 'phone', 'purposes', 'rights', 'retention', 'cookies', 'law152', 'withdraw'])
  assert.equal(ru[id], true, `ru marker ${id}`);
assert.equal(ru.days14, false);
assert.equal(legalTerms('<script>ИНН 7701234567</script><p>Нет реквизитов</p>').inn, false, 'script text is not page content');
const eu = legalTerms('<p>Example GmbH, Musterstr. 1, Berlin. VAT ID DE123456789. info@example.eu. The data controller processes data for these purposes on the legal basis of Article 6. Recipients, retention period, your rights; lodge a complaint with a supervisory authority. Right of withdrawal within 14 days, refund.</p>');
for (const id of ['company', 'regno', 'email', 'operator', 'purposes', 'legal_basis', 'recipients', 'retention', 'rights', 'complaint', 'withdrawal_right', 'days14', 'refund'])
  assert.equal(eu[id], true, `eu marker ${id}`);
assert(Object.values(ru).every((value) => typeof value === 'boolean'), 'only booleans leave the server');
console.log('PASS server legal markers: ru/eu, scripts ignored, booleans only');

// 2. diagnose: legal facts only on request; existing response shape unchanged otherwise.
const root = 'https://legal.example/';
const resolve = async () => [{ address: '8.8.8.8', family: 4 }];
const request = async (u) => {
  const r = (body, code = 200, type = 'text/html') => ({ url: u.href, code, body, headers: { type, encoding: '', robots: '' } });
  if (u.pathname === '/robots.txt') return r('User-agent: *\nAllow: /', 200, 'text/plain');
  if (u.pathname === '/privacy') return r(ruPage);
  return r('missing', 404);
};
const withLegal = await diagnose(root, [root + 'privacy', root + 'gone'], [], { resolve, request, pageOnly: true, legalTerms: true });
const privacyPage = withLegal.pages.find((page) => page.input === root + 'privacy');
assert.equal(privacyPage.available, true);
assert.equal(privacyPage.legal.inn, true);
assert.equal(withLegal.pages.find((page) => page.input === root + 'gone').legal, null, 'unavailable page has no markers');
const plain = await diagnose(root, [root + 'privacy'], [], { resolve, request, pageOnly: true });
assert(!('legal' in plain.pages[0]), 'without the flag the page result is unchanged');
console.log('PASS diagnose legalTerms flag: facts only on request');

// 3. API validation: flag is boolean and only with a page-only check.
async function call(body) {
  const host = '127.0.0.1:3000';
  const req = { method: 'POST', headers: { host, origin: `http://${host}`, 'x-guru-site-check': '1' }, body };
  const res = { code: 200, headers: {}, payload: null, setHeader(k, v) { this.headers[k] = v; },
    status(code) { this.code = code; return this; }, json(payload) { this.payload = payload; return this; } };
  await api(req, res);
  return res;
}
const base = { projectId: 'p', kind: 'pages', url: root, urls: [root + 'privacy'], sitemaps: [] };
assert.equal((await call({ ...base, legalTerms: true })).code, 400, 'legalTerms requires pageOnly');
assert.equal((await call({ ...base, pageOnly: true, legalTerms: 'yes' })).code, 400, 'legalTerms must be boolean');
assert.equal((await call({ projectId: 'p', url: root, legalTerms: true })).code, 400, 'legalTerms is not accepted for the domain probe');
assert.equal((await call({ ...base, pageOnly: true, legalTerms: true, extra: 1 })).code, 400, 'unknown keys stay rejected');
console.log('PASS site-check API: legalTerms validated, unknown keys rejected');

// 4. Client checklist in an isolated context with synthetic project data.
const app = readFileSync('app.js', 'utf8');
const between = (value, begin, end) => {
  const start = value.indexOf(begin), finish = value.indexOf(end, start);
  assert(start >= 0 && finish > start, begin);
  return value.slice(start, finish);
};
const legalModel = between(app, 'function guruBlogHubCardV2', 'function guruPageRowNameV2') +
  between(app, 'const GURU_LEGAL_YES_NO', 'function megaPlatformLegalSummary');
const workspace = () => ({
  project: { id: 'p-synth' },
  gates: [
    { id: 'gate-0', cards: [{ id: 'card-7', megaMarketing: { platformV2: { urlsV1: { fixed: {
      home: 'https://legal.example/', privacy: 'https://legal.example/privacy', data_consent: 'https://legal.example/consent',
      company_details: 'https://legal.example/details', offer: '', returns: 'http://legal.example/returns', delivery: 'https://other.example/delivery',
    } } } } }] },
    { id: 'gate-1', cards: [{ id: 'card-35', status: 'ready', cookieV130: { url: 'https://legal.example/', zone: 'ru', bannerShown: 'yes', policyLink: 'yes',
        actionModel: 'accept_reject', preCookies: 'not_set', ctaFree: 'yes', postCookies: 'yes', choiceChange: 'yes', choicePersists: 'yes' }, title: 'Cookie-баннер: уведомление и согласие' },
      { id: 'card-29', title: 'ПОЛИТИКА' }, { id: 'card-27', title: 'КОНТАКТЫ' }, { id: 'card-28', title: 'ДОСТАВКА / ГАРАНТИИ' }] },
    { id: 'gate-2', cards: [{ id: 'card-134', fields: { g2SetupWizardV1: { company: {
      steps: { https: { step_id: 'https', result: 'pending' }, policy: { step_id: 'policy', result: 'done', params: { privacyUrl: 'https://legal.example/privacy' } },
        consent: { step_id: 'consent', result: 'done' } },
      values: { note: 'ручное поле' }, history: [{ step_id: 'policy', result: 'pending' }],
      verification: { result: 'passed', source_url: 'Проверено на форме' } } } } }] },
  ],
});
const listeners = { click: [], change: [] };
const counters = { commits: 0, saves: 0, renders: 0 };
const configs = new Map();
const ctx = {
  console, URL, AbortSignal, structuredClone, Promise, setTimeout,
  state: workspace(), activeProjectId: 'p-synth', activeView: 'gate', activeGateId: 'gate-2',
  G2_SERVICE_BLOCK_CONFIGS: configs,
  g2ServiceBlockRegister(config) {
    const ids = new Set();
    for (const step of config.steps) {
      assert(/^[a-z][a-z0-9_-]*$/.test(step.step_id) && !ids.has(step.step_id) && step.what && step.where && step.how, step.step_id);
      ids.add(step.step_id);
    }
    configs.set(config.id, config);
    return config;
  },
  g2ServiceBlockRecord(config, productId, create, ws = ctx.state) {
    const store = ws.gates.find((g) => g.id === 'gate-2').cards.find((c) => c.id === config.cardId).fields.g2SetupWizardV1;
    if (create) { store.company ||= { steps: {}, values: {}, history: [] }; }
    return store.company || null;
  },
  g2ServiceBlockEnsureCard() {},
  g2ServiceBlockSafeHref: (href) => /^https:\/\//.test(String(href || '')) ? href : '',
  g2ServiceBlockGuideLink: (config, link) => `<a data-test-link='${JSON.stringify(link)}'>${link.label}</a>`,
  g2ServiceBlockScheduleCommit() { counters.commits++; },
  g2ServiceBlockRefresh() { counters.refreshes = (counters.refreshes || 0) + 1; },
  g2wAffectsProductReadiness: () => false,
  g2wCompanyValue: (key, ws = ctx.state) => key === 'homeUrl' ? ctx.megaPlatformUrl('fixed', 'home', ws) : '',
  megaPlatformUrl: (group, id, ws = ctx.state) => String(ws.gates[0].cards[0].megaMarketing.platformV2.urlsV1[group]?.[id] || ''),
  megaPlatformAllPages: () => [],
  cookieV130FieldsHtml: () => "",
  isMegaMarketingCard: (card) => card?.id === 'card-7',
  g2SourceLinkHtmlV267: (source, label) => `<a data-test-item="${source.itemId}">${label}</a>`,
  g2SourceHrefV267: (source) => `/?gate=${source.gateId}`,
  guruGateLabel: (id) => `Gate ${id.split('-')[1]}`,
  escapeHtml: (v) => String(v ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c])),
  escapeAttr: (v) => String(v ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c])),
  g2wCanEdit: () => true, g2wDef: (id) => ({ id, scope: 'company', cardId: 'card-134' }),
  g2s3SequentialGuide: (ordered) => [{ inline: true, ordered }],
  g2wCanConfirm(def) { return configs.get('company-safety') && ctx.g2StepServiceConfig(configs.get('company-safety')).steps.map((s) => s.step_id).join(','); },
  guruV194ProjectId: () => 'p-synth', guruGateReadinessCache: new Map(),
  g2wSave() { counters.saves++; }, nowGuideMarkWorkspaceChanged() {}, renderGate() { counters.renders++; },
  document: { addEventListener: (type, fn) => listeners[type]?.push(fn), querySelectorAll: () => [] },
  fetch: null,
};
const what = (id) => ({ step_id: id, what: `Шаг ${id}`, where: 'Где', how: 'Как' });
configs.set('company-safety', { id: 'company-safety', cardId: 'card-134', scope: 'company', wizardUnitId: 'safety',
  verificationStepId: 'test', steps: ['https', 'policy', 'consent', 'spam', 'test'].map(what) });
vm.createContext(ctx);
vm.runInContext(legalModel, ctx);
vm.runInContext(between(app, 'const COOKIE_V130_ZONES', 'function cookieV130Select'), ctx);
const editor = readFileSync('gate2-step-editor.js', 'utf8');
vm.runInContext(between(editor, 'function g2StepRoot(', 'function g2StepWizardDef('), ctx);
const step3 = readFileSync('gate2-company-services-step3.js', 'utf8');
const marker = '/* Gate 2 «Юридическая защита · Компания»: чек-лист';
assert(step3.indexOf(marker) > 0, 'legal checklist section');
vm.runInContext(step3.slice(step3.indexOf(marker)), ctx);

const run = (code) => vm.runInContext(code, ctx);
const ids = (ws) => { ctx.__ws = ws || ctx.state; return run('g2StepServiceConfig(G2_SERVICE_BLOCK_CONFIGS.get("company-safety"), "", __ws).steps.map(s => s.step_id)'); };
const registered = configs.get('company-safety');
same(registered.steps.filter((s) => ['https', 'policy', 'consent', 'spam', 'test'].includes(s.step_id)).map((s) => s.step_id),
  ['https', 'policy', 'consent', 'spam', 'test'], 'original step ids and order kept');
assert.equal(registered.steps[0].step_id, 'legal_scope');
same(registered.stepGroups.map((g) => g.title), ['Применимое законодательство', 'Защита сайта', 'Документы и сведения', 'Обязанности по закону', 'Проверка формы']);

// Default: Russia until the user confirms a choice.
const ruIds = ids();
for (const id of ['legal_scope', 'legal_privacy', 'legal_consent_doc', 'legal_details', 'legal_offer', 'legal_returns', 'legal_payment', 'legal_delivery', 'legal_cookie', 'legal_rkn', 'legal_localization', 'legal_ads'])
  assert(ruIds.includes(id), `ru ${id}`);
assert(!ruIds.includes('legal_eu_processors') && !ruIds.includes('legal_other_review'));
assert.equal(run('g2LegalVerdict(G2L_ITEMS[0]).ready'), false);
assert.equal(run('Boolean(g2LegalExplicit())'), false, 'default is not a saved choice');

// One profile controls the checklist and the Platform. Unknown answers never enable auto-exclusion.
const platform = ws => ws.gates[0].cards[0].megaMarketing.platformV2;
const profile = fields => {
  const ws = workspace();
  Object.assign(platform(ws), fields);
  ctx.__case = ws;
  const before = JSON.stringify(ws);
  const rows = run('deriveLegalPages(__case).rows.map(r => [r.id, r.decision])');
  assert.equal(JSON.stringify(ws), before);
  return { ws, rules: Object.fromEntries(rows), visible: ids(ws) };
};
const legacy = profile({ collectsPersonalDataV1: false, siteCheckoutV1: false });
assert(Object.values(legacy.rules).every(rule => rule === 'unknown'));
assert(legacy.visible.includes('legal_privacy') && legacy.visible.includes('legal_cookie'));
assert.match(run('g2LegalScopeHtml(__case)'), /data-test-item="legalProcessesPersonalDataV1"/);
const noSales = profile({ legalProcessesPersonalDataV1: false, legalAudienceV1: 'none', siteCheckoutV1: true, legalSiteFunctionsV1: 'informational' });
assert(Object.values(noSales.rules).every(rule => rule === 'not_required'));
assert(noSales.visible.includes('https') && noSales.visible.includes('legal_ads'));
assert(!noSales.visible.includes('policy') && !noSales.visible.includes('consent') && !noSales.visible.includes('legal_privacy'));
const services = profile({ legalProcessesPersonalDataV1: true, legalDataBasisV1: 'contract', legalAudienceV1: 'b2c',
  legalSaleTypeV1: 'services', legalContractV1: 'individual' });
for (const id of ['privacy', 'company_details', 'payment', 'returns']) assert.equal(services.rules[id], 'required');
for (const id of ['data_consent', 'cookie_banner', 'offer', 'delivery']) assert.equal(services.rules[id], 'not_required');
const mixed = profile({ legalProcessesPersonalDataV1: true, legalDataBasisV1: 'consent', legalTrackingConsentV1: true,
  legalAudienceV1: 'mixed', legalSaleTypeV1: 'shipped_goods_services', legalDistanceGoodsV1: true, legalContractV1: 'individual' });
assert(Object.entries(mixed.rules).every(([id, rule]) => id === 'user_agreement' ? rule === 'unknown' : rule === 'required'));
assert(!mixed.visible.includes('legal_user_agreement'));
assert.match(run('g2LegalRequirements(G2L_ITEMS.find(i => i.page === "returns"), __case)[0].law'), /ст\. 32/);
const pickup = profile({ legalProcessesPersonalDataV1: true, legalDataBasisV1: 'consent', legalTrackingConsentV1: false,
  legalAudienceV1: 'b2c', legalSaleTypeV1: 'goods', legalDistanceGoodsV1: true });
assert.equal(pickup.rules.offer, 'required');
assert.equal(pickup.rules.returns, 'required');
assert.equal(pickup.rules.delivery, 'not_required');
assert.equal(pickup.rules.cookie_banner, 'not_required');
const b2b = profile({ legalProcessesPersonalDataV1: false, legalAudienceV1: 'b2b', legalSaleTypeV1: 'shipped_goods', legalContractV1: 'individual' });
assert.equal(b2b.rules.delivery, 'required');
assert.equal(b2b.rules.payment, 'not_required');
assert.equal(b2b.rules.company_details, 'not_required');
assert.equal(b2b.rules.returns, 'not_required');
delete platform(services.ws).urlsV1.fixed.returns;
ctx.__service = services.ws;
assert.equal(run('g2LegalVerdict(G2L_ITEMS.find(i => i.page === "returns"), __service).state'), 'service_contract');
services.ws.gates[2].cards[0].fields.g2SetupWizardV1.company.steps.legal_returns = {
  result: 'done', params: { value: 'service-contract' },
};
assert.equal(run('g2LegalVerdict(G2L_ITEMS.find(i => i.page === "returns"), __service).ready'), true);
assert(!run('deriveLegalPages(__service).pages.some(row => row.id === "returns")'));
ctx.__noSales = noSales.ws;

const platformCase = profile({ legalSiteFunctionsV1: 'digital_platform', legalSiteRulesPlacementV1: 'page' });
const agreementRecord = platformCase.ws.gates[2].cards[0].fields.g2SetupWizardV1.company;
const fixed = platform(platformCase.ws).urlsV1.fixed;
fixed.user_agreement = 'https://example.com/legal#terms';
ctx.__platform = platformCase.ws;
const agreementVerdict = () => run('g2LegalVerdict(G2L_ITEMS.find(i => i.page === "user_agreement"), __platform)');
assert(platformCase.visible.includes('legal_user_agreement'));
const identity = agreementVerdict().manualValue;
assert.match(identity, /#terms$/);
agreementRecord.steps.legal_user_agreement = { result: 'done', params: { value: identity } };
assert.equal(agreementVerdict().ready, true);
fixed.user_agreement = 'https://example.com/legal#privacy';
assert.equal(agreementVerdict().ready, false);
assert.equal(agreementVerdict().key, 'https://example.com/legal');
assert.match(agreementVerdict().manualValue, /#privacy$/);

// Verdicts for page items.
const verdict = (id) => { ctx.__id = id; return run('g2LegalVerdict(G2L_ITEMS.find(i => i.id === __id))'); };
assert.equal(verdict('legal_offer').state, 'no_url');
assert.match(run('g2LegalItemHtml(G2L_ITEMS.find(i => i.id === "legal_offer"))'), /"itemId":"offer","field":"url"/, 'missing URL links to the Gate 0 field');
assert.equal(verdict('legal_returns').state, 'not_https');
assert.equal(verdict('legal_delivery').state, 'other_host');
assert.equal(verdict('legal_privacy').state, 'unchecked');
assert.match(run('g2LegalItemHtml(G2L_ITEMS[0])'), /data-g2l-run/, 'unchecked page offers the check');
// Direct links to the pages inside GURU, not bare names.
const privacyHtml = run('g2LegalItemHtml(G2L_ITEMS[0])');
assert.match(privacyHtml, /data-g2l-pages[\s\S]*href="\/\?gate=gate-1" data-open-audit-page="card-29">«Политика обработки персональных данных» в Gate 1<\/a>/, 'Gate 1 page link');
assert.match(privacyHtml, /"itemId":"privacy","field":"url"/, 'Platform URL field link');
assert.match(run('g2LegalItemHtml(G2L_ITEMS.find(i => i.id === "legal_offer"))'), /data-open-audit-page="card-28">«Доставка \/ гарантии» в Gate 1/);
assert.match(run('g2LegalItemHtml(G2L_ITEMS.find(i => i.id === "legal_cookie"))'), /data-open-audit-page="card-35">«Cookie-баннер с согласием»/);
assert.doesNotMatch(run('g2LegalItemHtml(G2L_ITEMS.find(i => i.id === "legal_consent_doc"))'), /data-g2l-pages[^<]*<span>Страница в GURU/, 'no link when the Gate 1 card is absent');
assert.doesNotMatch(run('g2LegalItemHtml(G2L_ITEMS.find(i => i.id === "legal_rkn"))'), /data-g2l-pages/, 'manual duties have no page link');
assert.match(run('g2LegalScopeHtml(__noSales)'), /Не требуется[\s\S]*data-open-audit-page="card-28"/, 'hidden pages listed as links');
assert.equal(run('g2LegalPageUrl(G2L_ITEMS.find(i => i.page === "payment"))'), 'https://other.example/delivery');

// Jurisdiction choice through the existing step record with history.
const record = () => ctx.state.gates[2].cards[0].fields.g2SetupWizardV1.company;
const originalSteps = JSON.stringify({ https: record().steps.https, policy: record().steps.policy, consent: record().steps.consent, values: record().values, verification: record().verification });
assert.equal(run('g2LegalWriteStep("legal_scope", "done", "ru,eu")'), true);
assert.equal(run('g2LegalWriteStep("legal_scope", "done", "ru,eu")'), false, 'same value is not rewritten');
assert.equal(record().steps.legal_scope.params.value, 'ru,eu');
assert.equal(record().steps.legal_scope.project_id, 'p-synth');
const ruEu = ids();
assert(ruEu.includes('legal_eu_processors') && ruEu.includes('legal_rkn'));
same(run('g2LegalRequirements(G2L_ITEMS[0]).map(r => r.jur)'), ['ru', 'eu']);
run('g2LegalWriteStep("legal_scope", "done", "eu")');
assert.equal(record().history.at(-1).params.value, 'ru,eu', 'previous choice kept in history');
const euIds = ids();
assert(!euIds.includes('legal_consent_doc') && !euIds.includes('legal_rkn') && euIds.includes('legal_eu_processors'));
assert.equal(verdict('legal_cookie').ready, false, 'old checks do not approve the Gate 1 requirements');
const cookieCard = ctx.state.gates[1].cards[0];
cookieCard.cookieV130.zone = 'ru_eu';
cookieCard.cookieV130.planV1 = { actionModel: 'accept_reject' };
cookieCard.pageRows = [{ contextFields: Object.fromEntries(
  ['heading', 'intro', 'accept', 'reject', 'policy'].map(key => ['legal_cookie_banner_' + key, key]))
}];
const plan = () => run('cookieV130Plan(g2LegalCookieCard())');
assert.equal(plan().next, 'plan-mode');
const oldText = ['heading', 'intro', 'accept', 'reject', 'policy'].map(key => [key, key]);
const oldKey = JSON.stringify([...JSON.parse(plan().key).slice(0, 6), oldText]);
cookieCard.cookieV130.planV1.approval = { key: oldKey, at: 'first' };
assert.equal(plan().legacy, true);
assert.equal(plan().status, 'ready');
assert.equal(verdict('legal_cookie').ready, false, 'legacy observations are not bound to the agreed version');
Object.assign(cookieCard.cookieV130, { checkedPlanV1: 'first', textChecked: 'yes' });
assert.equal(verdict('legal_cookie').ready, false, 'previous widget approval cannot certify the full T972 setup');
assert.match(verdict('legal_cookie').result, /Прежние результаты доступны в истории/);
assert.equal(cookieCard.cookieV130.checkedPlanV1, 'first');
cookieCard.cookieV130.planV1.actionModel = 'accept_reject_settings';
assert.equal(plan().next, 'categories');
cookieCard.cookieV130.planV1.categoriesV1 = { analytics: 'yes' };
cookieCard.cookieV130.planV1.approval = { key: plan().key, at: 'full' };
Object.assign(cookieCard.cookieV130, { actionModel: 'accept_reject_settings', checkedPlanV1: 'full' });
assert.equal(verdict('legal_cookie').ready, false, 'additional browser checks are required');
Object.assign(cookieCard.cookieV130, { settingsOpened: 'yes', essentialLocked: 'yes', manualScripts: 'absent' });
assert.equal(verdict('legal_cookie').ready, true);
run('g2LegalWriteStep("legal_cookie", "done", "manual")');
cookieCard.cookieV130.preCookies = 'not_checked';
assert.equal(verdict('legal_cookie').ready, false, 'a historical manual mark cannot replace verification');
assert.match(verdict('legal_cookie').result, /до согласия/);
assert.equal(plan().status, 'ready', 'a failed website check does not change approval');
cookieCard.cookieV130.preCookies = 'not_set';
cookieCard.cookieV130.postCookies = '';
assert.equal(verdict('legal_cookie').ready, false);
cookieCard.cookieV130.postCookies = 'yes';
cookieCard.cookieV130.actionModel = 'accept_reject';
assert.match(verdict('legal_cookie').result, /отличаются от согласованных/);
cookieCard.cookieV130.actionModel = 'accept_reject_settings';
cookieCard.pageRows[0].contextFields.legal_cookie_banner_intro = 'new intro';
assert.equal(plan().next, 'approve');
assert.equal(verdict('legal_cookie').ready, false, 'an edited plan needs a new approval and check');
assert(ids().includes('legal_cookie'));
cookieCard.cookieV130.planV1.actionModel = 'none';
cookieCard.cookieV130.planV1.approval = { key: plan().key, at: 'essential-only' };
Object.assign(cookieCard.cookieV130, {
  checkedPlanV1: 'essential-only', checkedUrlV1: 'https://legal.example/', optionalCookies: 'no', bannerShown: 'no'
});
assert(ids().includes('legal_cookie'), 'the agreed essential-only setup retains an implementation check');
assert.equal(verdict('legal_cookie').ready, true);
cookieCard.cookieV130.optionalCookies = 'yes';
assert.equal(verdict('legal_cookie').ready, false);
run('g2LegalWriteStep("legal_scope", "done", "ge")');
assert(ids().includes('legal_details') && !ids().includes('legal_eu_processors'));
run('g2LegalWriteStep("legal_scope", "done", "ru")');

// Page check: stored per URL, stale when the URL changes, late response isolated.
let pages = [
  { input: 'https://legal.example/privacy', url: 'https://legal.example/privacy', code: 200, available: true, legal: ru, issues: [{ code: 'noindex' }] },
  { input: 'https://legal.example/consent', url: 'https://legal.example/consent', code: 404, available: false, legal: null, issues: [] },
  { input: 'https://legal.example/details', url: 'https://legal.example/details', code: 200, available: true, legal: { ...ru, ogrn: false }, issues: [] },
  { input: 'https://legal.example/offline', url: 'https://legal.example/offline', code: null, available: false, legal: null, issues: [{ code: 'network' }] },
  { input: 'https://legal.example/foreign', url: 'https://legal.example/foreign', code: 200, available: true, legal: ru, issues: [] },
];
const bodies = [];
ctx.fetch = async (url, options) => { bodies.push(JSON.parse(options.body)); return { ok: true, json: async () => ({ version: 1, projectId: 'p-synth', checkedAt: '2026-11-25T10:00:00.000Z', pages }) }; };
await run('g2LegalRun()');
same(bodies[0].urls.sort(), ['https://legal.example/consent', 'https://legal.example/details', 'https://legal.example/privacy']);
assert.equal(bodies[0].legalTerms, true);
assert.equal(bodies[0].pageOnly, true);
assert(!record().legalCheckV1.pages['https://legal.example/foreign'], 'only requested URLs are stored');
assert.equal(verdict('legal_privacy').ready, true);
assert.equal(verdict('legal_consent_doc').state, 'unavailable');
assert.equal(verdict('legal_details').state, 'incomplete');
same(verdict('legal_details').missing, ['ogrn']);
assert(counters.saves >= 1);
assert(!record().legalCheckV1.pages['https://legal.example/offline']);
const savedPrivacy = record().legalCheckV1.pages['https://legal.example/privacy'];
record().legalCheckV1.pages['https://legal.example/privacy'] = { code: null, available: false, legal: null, issues: ['network'] };
assert.equal(verdict('legal_privacy').state, 'no_answer', 'network failure is not reported as a missing page');
assert.match(run('g2LegalItemHtml(G2L_ITEMS[0])'), /data-g2l-run[^>]*>Повторить проверку/);
record().legalCheckV1.pages['https://legal.example/privacy'] = savedPrivacy;
// The standard block refresh still runs first and only then the legal fields.
run('g2ServiceBlockRefresh(null, G2_SERVICE_BLOCK_CONFIGS.get("company-safety"))');
assert.equal(counters.refreshes, 1);
// Manual confirmation is bound to the current URL.
run('g2LegalWriteStep("legal_details", "done", g2LegalKey(g2LegalPageUrl(G2L_ITEMS.find(i => i.id === "legal_details"))))');
assert.equal(verdict('legal_details').ready, true);
ctx.state.gates[0].cards[0].megaMarketing.platformV2.urlsV1.fixed.company_details = 'https://legal.example/requisites';
assert.equal(verdict('legal_details').ready, false, 'changed URL invalidates manual confirmation');
assert.equal(verdict('legal_details').state, 'unchecked', 'changed URL invalidates the old check');
ctx.state.gates[0].cards[0].megaMarketing.platformV2.urlsV1.fixed.privacy = 'https://legal.example/privacy#top';
assert.equal(verdict('legal_privacy').ready, true, 'fragment does not change the checked page');
// Late answer after a project switch writes nothing.
const origin = ctx.state, before = JSON.stringify(record().legalCheckV1);
const other = workspace();
ctx.fetch = async () => { ctx.state = other; ctx.activeProjectId = 'p-other'; return { ok: true, json: async () => ({ version: 1, projectId: 'p-synth', checkedAt: 'x', pages }) }; };
await run('g2LegalRun()');
assert.equal(other.gates[2].cards[0].fields.g2SetupWizardV1.company.legalCheckV1, undefined, 'other project untouched');
assert.equal(JSON.stringify(origin.gates[2].cards[0].fields.g2SetupWizardV1.company.legalCheckV1), before, 'original project unchanged by late answer');
assert.equal(run('g2LegalPending'), null);
ctx.activeProjectId = 'p-synth';

// Form confirmation does not wait for legal items; original records untouched.
ctx.state = workspace();
assert.equal(run('g2wCanConfirm({ id: "safety" })'), 'https,policy,consent,spam,test');
const fresh = ctx.state.gates[2].cards[0].fields.g2SetupWizardV1.company;
assert.equal(JSON.stringify({ https: fresh.steps.https, policy: fresh.steps.policy, consent: fresh.steps.consent, values: fresh.values, verification: fresh.verification }), originalSteps);

// Saved project layout keeps user groups and adds the legal sections.
ctx.state = workspace();
const savedLayout = { groups: [{ title: 'Мой раздел', steps: ['https', 'policy'] }], edits: {}, added: {},
  templateIds: ['https', 'policy', 'consent', 'spam', 'test'] };
ctx.state.project.gate2StepLayoutsV1 = { company: { 'service:company-safety': savedLayout }, products: {} };
const layoutBefore = JSON.stringify(savedLayout);
const resolved = run('g2StepServiceConfig(G2_SERVICE_BLOCK_CONFIGS.get("company-safety"))');
const merged = resolved.stepGroups.map((g) => g.title);
assert.equal(merged[0], 'Применимое законодательство');
assert.equal(merged[1], 'Мой раздел');
assert(merged.includes('Документы и сведения'));
assert(resolved.steps.some((s) => s.step_id === 'legal_privacy') && !resolved.steps.some((s) => s.step_id === 'legal_eu_processors'));
assert.equal(JSON.stringify(savedLayout), layoutBefore, 'saved layout not mutated');
assert.equal(run('g2StepServiceConfig(g2StepServiceConfig(G2_SERVICE_BLOCK_CONFIGS.get("company-safety"))).steps.length'), resolved.steps.length, 'idempotent');

// Scope UI: changing a checkbox writes the choice, last option cannot be removed.
ctx.state = workspace();
const box = (id, checked) => ({ checked, dataset: { g2lJurisdiction: id } });
const boxes = [box('ru', false), box('eu', true), box('ge', false), box('other', false)];
const scope = { querySelectorAll: () => boxes };
const node = { ...boxes[1], closest: (sel) => sel === '[data-g2l-scope]' ? scope : null };
for (const fn of listeners.change) fn({ target: { closest: (sel) => sel === '[data-g2l-jurisdiction]' ? node : null } });
assert.equal(ctx.state.gates[2].cards[0].fields.g2SetupWizardV1.company.steps.legal_scope.params.value, 'eu');
boxes[1].checked = false; node.checked = false;
const lastBefore = JSON.stringify(ctx.state.gates[2].cards[0].fields.g2SetupWizardV1.company.steps.legal_scope);
for (const fn of listeners.change) fn({ target: { closest: (sel) => sel === '[data-g2l-jurisdiction]' ? node : null } });
assert.equal(node.checked, true, 'last jurisdiction stays selected');
assert.equal(JSON.stringify(ctx.state.gates[2].cards[0].fields.g2SetupWizardV1.company.steps.legal_scope), lastBefore);

const html = run('g2LegalScopeHtml()');
assert.match(html, /data-g2l-jurisdiction="ru"/);
assert.match(html, /data-g2l-jurisdiction="other"/);
console.log('PASS client checklist: jurisdiction rebuild (ru/eu/ge/other), Gate 0 needs, verdicts with direct links, URL-bound checks and manual marks, history, late-response isolation, form confirmation, saved layout');

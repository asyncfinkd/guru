// Gate 2 «Юридическая защита · Компания»: компактный вид, одна кнопка «ИИ», итог «проблема · где · что сделать · основание».
// Node-only, синтетика: сигналы сайта из site-check.cjs на HTML-строках, клиент в vm, модель и сеть подменены.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import vm from 'node:vm';

const require = createRequire(import.meta.url);
const same = (actual, expected, message) => assert.equal(JSON.stringify(actual), JSON.stringify(expected), message);

// 1. Server signals: forms, default-checked consent, consent links, Webvisor, third-party services.
const { cookieSignals } = require('../site-check.cjs');
const html = `<html><head><link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Open+Sans"></head><body>
<form><input type="text" name="Name"><input type="tel" name="Phone"><label><input type="checkbox" name="Checkbox" checked><div></div>Я согласен(на) на обработку <a href="/soglasie">персональных данных</a></label></form>
<form><input type="email" name="Email"><label><input type="checkbox" value="checked" name="agree">Согласие на обработку</label> <a href="/privacy">политика</a></form>
<form><input type="tel" name="Phone"></form>
<script type="text/plain" data-tilda-cookie-type="analytics">ym(123,"init",{webvisor:true})</script>
<script>var k = "uploadcare";</script><script src="https://static.tildacdn.com/js/tilda-scripts-3.0.min.js"></script>
<template><form><input type="checkbox" checked>Согласие</form></template></body></html>`;
const signals = cookieSignals(html, 'https://legal.example/', []);
same(signals.forms, { total: 3, personal: 3, consent: 2, preChecked: 1, bare: 1, links: ['https://legal.example/privacy', 'https://legal.example/soglasie'] },
  'forms: personal fields, consent boxes, only real default checks, links inside forms; template ignored');
assert.equal(signals.webvisor, true);
same(signals.external, ['google_fonts', 'tilda', 'uploadcare']);
same(signals.integrations, ['metrika']);
assert.equal(signals.gated, 1, 'analytics deferred by the banner');
same(cookieSignals('<p>no forms</p>', 'https://legal.example/', []).forms, { total: 0, personal: 0, consent: 0, preChecked: 0, bare: 0, links: [] });
assert.equal(cookieSignals('<form><input name="username"><input type="file" name="filename"></form>', 'https://legal.example/', []).forms.personal, 0, 'username/filename are not contact fields');
console.log('PASS server signals: forms, default-checked consent, consent links, Webvisor, third-party services');

// 2. Client: one button runs site → pages → AI; findings; data preserved.
const policyText = 'Оператор: ООО «Ромашка». Права субъекта: доступ и удаление. Персональные данные хранятся бессрочно — всегда.';
const app = readFileSync('app.js', 'utf8');
const between = (value, begin, end) => {
  const start = value.indexOf(begin), finish = value.indexOf(end, start);
  assert(start >= 0 && finish > start, begin);
  return value.slice(start, finish);
};
const workspace = () => ({
  project: { id: 'p-synth', name: 'Ромашка' },
  gates: [
    { id: 'gate-0', cards: [{ id: 'card-7', megaMarketing: { platformV2: { urlsV1: { fixed: {
      home: 'https://legal.example/', privacy: 'https://legal.example/privacy', data_consent: '', company_details: 'https://legal.example/details',
      offer: 'https://legal.example/offer', returns: '', delivery: '' } } } } }] },
    { id: 'gate-1', cards: [
      { id: 'card-29', title: 'ПОЛИТИКА', pageRows: [{ h1: 'Политика', body: policyText, contextFields: { extra: 'Права субъекта' } }] },
      { id: 'card-27', title: 'КОНТАКТЫ', pageRows: [{ body: '', contextFields: { contactsLegal: 'ООО «Ромашка», ИНН 7701234567', contactsEmail: 'info@legal.example' } }] },
      { id: 'card-28', title: 'ДОСТАВКА / ГАРАНТИИ', pageRows: [{ body: 'Возврат в течение 7 дней.' }] },
      { id: 'card-35', status: 'ready', cookieV130: { zone: 'ru' } }] },
    { id: 'gate-2', cards: [{ id: 'card-134', fields: { g2SetupWizardV1: { company: {
      steps: { policy: { step_id: 'policy', result: 'done' } }, values: {}, history: [], verification: null } } } }] },
  ],
});
const configs = new Map(), listeners = { click: [], change: [] };
const ctx = {
  console, URL, structuredClone, Promise, setTimeout, Error,
  state: workspace(), activeProjectId: 'p-synth', activeView: 'gate', activeGateId: 'gate-2',
  G2_SERVICE_BLOCK_CONFIGS: configs,
  g2ServiceBlockRegister(config) { configs.set(config.id, config); return config; },
  g2ServiceBlockRecord(config, productId, create, ws = ctx.state) {
    const store = ws.gates.find((g) => g.id === 'gate-2').cards.find((c) => c.id === config.cardId).fields.g2SetupWizardV1;
    if (create) store.company ||= { steps: {}, values: {}, history: [] };
    return store.company || null;
  },
  g2ServiceBlockEnsureCard() {}, g2ServiceBlockScheduleCommit() { ctx.commits = (ctx.commits || 0) + 1; }, g2ServiceBlockRefresh() {},
  g2ServiceBlockSafeHref: (href) => /^https:\/\//.test(String(href || '')) ? href : '',
  g2ServiceBlockGuideLink: (config, link) => `<a>${link.label}</a>`,
  g2wAffectsProductReadiness: () => false,
  g2wCompanyValue: (key, ws = ctx.state) => key === 'homeUrl' ? ctx.megaPlatformUrl('fixed', 'home', ws) : '',
  megaPlatformUrl: (group, id, ws = ctx.state) => String(ws.gates[0].cards[0].megaMarketing.platformV2.urlsV1[group]?.[id] || ''),
  isMegaMarketingCard: (card) => card?.id === 'card-7', g2SourceHrefV267: (s) => `/?gate=${s.gateId}`,
  guruGateLabel: (id) => `Gate ${id.split('-')[1]}`,
  escapeHtml: (v) => String(v ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c])),
  escapeAttr: (v) => String(v ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c])),
  g2wCanEdit: () => true, g2wDef: (id) => ({ id, scope: 'company', cardId: 'card-134' }), g2wCanConfirm: () => true,
  g2s3SequentialGuide: (ordered) => [{ inline: true, ordered }],
  guruV194ProjectId: () => 'p-synth', guruGateReadinessCache: new Map(), guruGateViewCache: new Map(),
  g2wSave() {}, nowGuideMarkWorkspaceChanged() {}, renderGate() { ctx.renders = (ctx.renders || 0) + 1; },
  document: { addEventListener: (type, fn) => listeners[type]?.push(fn), querySelectorAll: () => [], querySelector: () => null },
  guruGptRequest: null, fetch: (...args) => ctx.fetchImpl(...args), AbortSignal,
  guruGptOnProgress: () => () => {},
  cookieV130Plan: () => null, cookieV130Audit: () => null,
};
configs.set('company-safety', { id: 'company-safety', cardId: 'card-134', scope: 'company', wizardUnitId: 'safety', verificationStepId: 'test',
  steps: ['https', 'policy', 'consent', 'spam', 'test'].map((id) => ({ step_id: id, what: 'x', where: 'x', how: 'x' })) });
vm.createContext(ctx);
vm.runInContext(between(app, 'function guruBlogHubCardV2', 'function guruPageRowNameV2') +
  between(app, 'const GURU_LEGAL_YES_NO', 'function megaPlatformLegalSummary'), ctx);
vm.runInContext(between(readFileSync('gate2-step-editor.js', 'utf8'), 'function g2StepRoot(', 'function g2StepWizardDef('), ctx);
const step3 = readFileSync('gate2-company-services-step3.js', 'utf8');
vm.runInContext(step3.slice(step3.indexOf('/* Gate 2 «Юридическая защита · Компания»: чек-лист')), ctx);
const run = (code) => vm.runInContext(code, ctx);
const record = () => ctx.state.gates[2].cards[0].fields.g2SetupWizardV1.company;
ctx.cookieV130Plan = () => null; ctx.cookieV130Audit = () => null; ctx.g2SourceLinkHtmlV267 = (source, label) => '<a>' + label + '</a>';
const stepsBefore = JSON.stringify(record().steps), historyBefore = JSON.stringify(record().history);
let lead = run('g2LegalCompactHtml()');
assert.match(lead, /data-g2l-compact[\s\S]*data-g2l-scope[\s\S]*data-g2l-check >ИИ<\/button>[\s\S]*<summary>Что проверяет ИИ<\/summary>/, 'lead: law, primary action, then disclosure');
assert.match(lead, /Нажмите «ИИ»/);
assert.match(lead, /<h5>Проверка сайта и документов<\/h5>/);
assert.doesNotMatch(lead, /Что исправить/, 'no report before the first run');
const config = run('g2LegalConfig()');
assert.equal(config.stepsLabel({ done: 8, total: 17 }), 'Все пункты проверки · 8 из 17', 'old steps behind one disclosure');
assert.match(config.steps.find((step) => step.step_id === 'legal_scope').customField({}), /в начале блока/, 'no duplicate scope controls');

const calls = [];
const sitePage = (url, cookie) => ({ input: url, url, code: 200, available: true, facts: { cookie } });
ctx.fetchImpl = async (url, options) => {
  const body = JSON.parse(options.body);
  calls.push(body);
  if (body.cookieSignals) return { ok: true, json: async () => ({ version: 1, projectId: 'p-synth', checkedAt: '2026-11-27T10:00:00.000Z', pages: [
    sitePage('https://legal.example/', { banners: ['T972'], integrations: ['metrika', 'vk'], external: ['google_fonts', 'uploadcare', 'tilda'], webvisor: true,
      gated: 2, unmarked: 0, forms: { total: 2, personal: 2, consent: 2, preChecked: 2, links: ['https://legal.example/soglasie', 'https://legal.example/privacy'] } }),
    { input: 'https://evil.example/', url: 'https://evil.example/', code: 200, available: true, facts: { cookie: { forms: { preChecked: 9 } } } }] }) };
  return { ok: true, json: async () => ({ version: 1, projectId: 'p-synth', checkedAt: '2026-11-27T10:00:02.000Z', pages: body.urls.map((url) => ({ input: url, url, code: 200, available: true,
    legal: { operator: true, pd: true, purposes: true, rights: true, retention: true, law152: true, company: true, inn: true, ogrn: true, address: true, email: true, phone: true } })) }) };
};
ctx.guruGptRequest = async (request, options) => { calls.push({ ai: request.domain }); options?.onStart?.({ job: 'legal-compact' });
  return { ok: true, legal_profile: 2, model_used: true, summary: 'Частично.', verdict: 'partial', questions: [{ question: 'Где хранятся заявки?', why: 'Локализация.' }],
    pages: [{ page_id: 'card-29', verdict: 'incomplete', criteria: [{ criterion: 'цели обработки', law: '152-ФЗ', status: 'missing' }], extra_missing: [], errors: [] }] }; };
const realTimeout = ctx.setTimeout;
ctx.setTimeout = (fn) => realTimeout(fn, 0);
await run('g2LegalCheckAll()');
ctx.setTimeout = realTimeout;
same(calls.map((call) => call.ai ? 'ai' : call.cookieSignals ? 'site' : 'pages'), ['site', 'pages', 'ai'], 'one button: site, pages, AI in order');
same(calls[0].urls, ['https://legal.example/'], 'site signals only for the project domain');
assert.equal(calls[0].pageOnly, true);
const site = record().legalCheckV1.site;
same(site.pages.map((page) => page.url), ['https://legal.example/'], 'foreign host pages are not stored');
assert.equal(site.pages[0].forms.preChecked, 2);
assert(record().legalCheckV1.pages['https://legal.example/privacy'], 'page check stored next to site signals');
assert(record().legalAiV1.draft, 'AI draft stored');
assert.equal(JSON.stringify(record().steps), stepsBefore, 'step marks unchanged');
assert.equal(JSON.stringify(record().history), historyBefore, 'step history unchanged');

const report = run('g2LegalFindings()');
const titles = report.problems.map((problem) => problem.title);
assert.equal(report.problems[0].risk, 'high', 'sorted by risk');
assert(titles.some((title) => /Галочка согласия .* стоит заранее: форм 2/.test(title)), 'default-checked consent');
const wrong = report.problems.find((problem) => /Ссылка в форме/.test(problem.title));
assert(wrong && /soglasie/.test(wrong.where) && !/privacy/.test(wrong.where), 'only the unknown consent link is flagged');
assert(titles.some((title) => /Вебвизор/.test(title)), 'Webvisor not mentioned in the policy');
const services = report.problems.find((problem) => /не называет сервисы/.test(problem.title));
assert(services && /Яндекс Метрика/.test(services.title) && /Uploadcare/.test(services.title) && /Tilda/.test(services.title), 'unnamed services listed');
assert(titles.some((title) => /Шрифты загружаются с серверов Google/.test(title)));
assert(titles.some((title) => /Uploadcare/.test(title)));
assert(titles.some((title) => /нет обязательных положений \(1\)/.test(title)), 'AI missing provision');
assert(!titles.some((title) => /Счётчики/.test(title)) && report.ok.some((line) => /Счётчики ждут согласия/.test(line)), 'gated counters are fine');
for (const problem of report.problems) assert(problem.fix && !/если сайт использует/i.test(problem.fix), 'every problem has a concrete fix');
assert(report.problems.filter((problem) => problem.risk === 'high').every((problem) => problem.basis), 'high risk has a legal basis');
assert(report.manual.some((entry) => entry.item.id === 'legal_rkn'), 'RKN notice is a manual check');

lead = run('g2LegalCompactHtml()');
assert.match(lead, /Что исправить · \d+[\s\S]*Высокий риск[\s\S]*<dt>Где<\/dt>[\s\S]*<dt>Что сделать<\/dt>[\s\S]*<dt>Основание<\/dt>/);
assert.match(lead, /Проверьте вручную · \d+[\s\S]*data-g2l-confirm="legal_rkn" data-g2l-value="done"/);
assert.match(lead, /ИИ просит уточнить[\s\S]*Где хранятся заявки\?/);
assert.match(lead, /Подтвердить заключение/);
assert.doesNotMatch(lead, /<script|javascript:/i);

// Policy naming the services removes those findings; a fixed form removes the consent finding.
ctx.state.gates[1].cards[0].pageRows[0].body += ' Данные получают: Яндекс Метрика с Вебвизором (запись действий), пиксель VK, Tilda, Uploadcare, Google Fonts.';
record().legalCheckV1.site.pages[0].forms.preChecked = 0;
const fixed = run('g2LegalFindings()').problems.map((problem) => problem.title);
assert(!fixed.some((title) => /не называет сервисы|Вебвизор|Галочка согласия/.test(title)), 'fixed items disappear');

// No banner with counters: high risk. Late answer after a project switch writes nothing.
record().legalCheckV1.site.pages[0].banners = [];
assert(run('g2LegalFindings()').problems.some((problem) => problem.risk === 'high' && /без баннера согласия/.test(problem.title)), 'Tilda site without a banner');
record().legalCheckV1.site.pages[0].external = [];
assert(run('g2LegalFindings()').problems.some((problem) => problem.risk === 'low' && /не нашёл баннер/.test(problem.title)), 'unknown platform: no false high risk');
record().legalCheckV1.site.pages[0].url = 'javascript:alert(1)';
assert.doesNotMatch(run('g2LegalCompactHtml()'), /href="javascript:/i, 'only http(s) links');
const origin = ctx.state, other = workspace();
ctx.fetchImpl = async () => { ctx.state = other; ctx.activeProjectId = 'p-other'; return { ok: true, json: async () => ({ version: 1, projectId: 'p-synth', pages: [] }) }; };
const before = JSON.stringify(origin.gates[2].cards[0].fields.g2SetupWizardV1.company);
await run('g2LegalCheckAll()');
assert.equal(JSON.stringify(origin.gates[2].cards[0].fields.g2SetupWizardV1.company), before, 'late answer writes nothing');
assert.equal(other.gates[2].cards[0].fields.g2SetupWizardV1.company.legalCheckV1, undefined);
assert.equal(run('g2LegalCheckPending'), null);
console.log('PASS client compact legal check: lead with law, scope and one AI button; site → pages → AI; findings with where/fix/basis sorted by risk; manual duties; marks and history kept; late-answer isolation');

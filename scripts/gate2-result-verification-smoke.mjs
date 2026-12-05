import assert from 'node:assert/strict';
import vm from 'node:vm';
import { readFileSync, writeFileSync, readdirSync } from 'node:fs';

const companyLeadsRun = process.env.GURU_COMPANY_LEADS_BROWSER === '1';
const companySafetyRun = process.env.GURU_COMPANY_SAFETY_BROWSER === '1';
const companyGoogleRun = process.env.GURU_COMPANY_GOOGLE_BROWSER === '1';
const companyLegalAiRun = process.env.GURU_COMPANY_LEGAL_AI_BROWSER === '1';
const noProofRun = process.env.GURU_NO_PROOF_BROWSER === '1';
const landingChecksRun = process.env.GURU_LANDING_CHECKS_BROWSER === '1';
const landingGuidesRun = process.env.GURU_LANDING_GUIDES_BROWSER === '1';
const landingExampleUrl = 'https://k-apple.ru/simvol-2027-koza';
const landingOtherUrl = 'https://verify.example.test/audit-p2/';
const productLeadRun = process.env.GURU_PRODUCT_LEAD_BROWSER === '1';
const stabilizationRun = process.env.GURU_TRAFFIC_STABILIZATION_BROWSER === '1';
const browserRun = landingChecksRun || noProofRun || landingGuidesRun || productLeadRun || stabilizationRun || companyLeadsRun || companySafetyRun || companyGoogleRun || companyLegalAiRun || process.env.GURU_RESULT_VERIFICATION_BROWSER === '1';
const source = readFileSync('gate2-setup-wizard.js', 'utf8');
const between = (value, begin, end) => {
  const start = value.indexOf(begin), finish = value.indexOf(end, start);
  assert(start >= 0 && finish > start, begin);
  return value.slice(start, finish);
};
function nodeChecks() {
  const records = new Map(), input = { value: 'original' };
  const defs = [{ id: 'crm', scope: 'company' }, { id: 'lead', scope: 'product' }];
  const record = (def, productId = '') => {
    const key = def.id + ':' + productId;
    if (!records.has(key)) records.set(key, { steps: {}, values: {}, history: [], verification: null });
    return records.get(key);
  };
  const context = { G2W_CARDS: defs, state: {}, g2wRecord: record,
    g2wInputs: (def, productId) => JSON.stringify([input.value, def.id, productId || '']),
    g2wApplicability: () => 'required', g2wStepChecks: () => [{ done: true, valid: true }],
    g2wUpstreamIds: def => def.id === 'lead' ? ['crm'] : [], guruReadinessValue() {},
    guruV194ProjectId: () => 'synthetic-node', g2wSave() {}, g2wRefresh() {}, g2wRefreshProductSelectorIfNeeded() {} };
  vm.createContext(context);
  vm.runInContext(between(source, 'function g2wAutoInputs(', 'function g2wFieldValid(') +
    between(source, 'function g2wCanConfirm(', 'function g2wProgress(') +
    between(source, 'function g2wVerify(', 'document.addEventListener("click", async'), context);
  assert.notEqual(context.g2wStatus(defs[0]), 'ready', 'all steps alone do not confirm the result');
  assert.equal(context.g2wCanConfirm(defs[1], 'p1'), false, 'product requires confirmed company result');
  context.g2wVerify(defs[0], '', 'passed', 'manual', 'https://proof.example.test/company');
  assert.equal(context.g2wStatus(defs[0]), 'ready');
  assert.equal(context.g2wCanConfirm(defs[1], 'p1'), true);
  context.g2wVerify(defs[1], 'p1', 'passed', 'manual', 'https://proof.example.test/product');
  assert.equal(context.g2wStatus(defs[1], 'p1'), 'ready');
  assert.equal(Object.hasOwn(record(defs[1], 'p1').verification, 'source_url'), false);
  assert(!Object.hasOwn(record(defs[0]).verification, 'source_url'));
  record(defs[0]).verification.source_url='https://proof.example.test/archived';
  context.g2wVerify(defs[0], '', 'passed', 'automatic', 'https://proof.example.test/probed');
  assert.equal(record(defs[0]).verification.source_url, 'https://proof.example.test/probed');
  assert.equal(record(defs[0]).history.at(-1).source_url, 'https://proof.example.test/archived');
  assert.notEqual(context.g2wStatus(defs[1], 'p2'), 'ready', 'product scope is isolated');
  const saved = JSON.stringify(record(defs[1], 'p1').verification);
  input.value = 'changed';
  assert.notEqual(context.g2wStatus(defs[1], 'p1'), 'ready', 'changed input makes old result stale');
  assert.equal(JSON.stringify(record(defs[1], 'p1').verification), saved, 'staleness never deletes evidence');
  context.g2wVerify(defs[0], '', 'passed', 'manual', 'https://proof.example.test/company-current');
  context.g2wVerify(defs[1], 'p1', 'failed', 'manual', 'https://proof.example.test/error');
  assert.equal(context.g2wStatus(defs[1], 'p1'), 'problem');
  assert.equal(JSON.stringify(record(defs[1], 'p1').history[0]), saved, 'previous result remains in history');
  assert.equal(record(defs[1], 'p1').verification.product_id, 'p1');
  assert.equal(record(defs[1], 'p1').verification.project_id, 'synthetic-node');
  assert(record(defs[1], 'p1').verification.checked_at);
  const checklist = { id: 'checklist', scope: 'product', checklistFields: ['productUrl'], reportChecklistOutcome: true };
  context.g2wFieldValid = () => true;
  assert.equal(context.g2wStatus(checklist, 'p1'), 'ready');
  assert.equal(record(checklist, 'p1').verification, null);
  context.g2wVerify(checklist, 'p1', 'failed', 'manual');
  assert.equal(context.g2wStatus(checklist, 'p1'), 'problem');
  context.g2wFieldValid = () => false;
  assert(!context.g2wCanConfirm(checklist, 'p1'));
  context.g2wFieldValid = () => true;
  context.g2wVerify(checklist, 'p1', 'passed', 'manual');
  assert.equal(context.g2wStatus(checklist, 'p1'), 'ready');
  const yandex = readFileSync('gate2-yandex-product.js', 'utf8');
  assert(yandex.includes('g2wStatus(g2wDef("lead"), productId, workspace) === "ready"') && !yandex.includes('leadEvidence'));
  vm.runInContext(between(yandex, 'function g2ypFingerprint(', 'function g2ypApplicable('), context);
  const kind = 'product-yandex-metrika', step = 'conversion';
  const base = {productId:'p1',route:'website',url:'https://example.test/a',goal:{goalId:'1'},leadPassed:true,ecommerceEnabled:'yes'};
  const current = context.g2ypFingerprint(kind, step, base);
  const old = JSON.parse(current);old.splice(-1,0,'legacy source');
  assert(context.g2ypLegacyConversionMatches(kind,step,JSON.stringify(old),current));
  old[old.length-2] = 'different legacy source';
  assert(context.g2ypLegacyConversionMatches(kind,step,JSON.stringify(old),current));
  for (const change of [{leadPassed:false},{url:'https://example.test/b'},{goal:{goalId:'2'}},{ecommerceEnabled:'no'}])
    assert(!context.g2ypLegacyConversionMatches(kind,step,JSON.stringify(old),context.g2ypFingerprint(kind,step,{...base,...change})));

  const guide = readFileSync('now-guide.js', 'utf8');
  assert(guide.includes('Проверка результата: подтвердите работу настройки'));
  console.log('PASS verification contracts: unique final confirmation,stale fingerprints,history,company dependency,product isolation,downstream and navigator');
}

function guidanceNodeChecks() {
  const service = readFileSync('gate2-service-block.js', 'utf8');
  const escape = value => String(value ?? '').replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
  const workspace = { project: { name: 'Project A', catalogItemsV189: [{ id:'p1',name:'Product A' },{id:'p2',name:'Product B'}] },
    home:'https://company.example.test/', urls:{p1:'https://company.example.test/a/',p2:'https://company.example.test/b/'}, crm:'Tilda → Заявки', counter:'12345', goals:[{entryId:'g1',goalId:'777',name:'Заявка'}],
    records:{domain:{values:{platform:'tilda',hosting:'Tilda',registrar:'NIC.RU'},technicalSeoV1:{cards:{'card-20':{sslV130:{domain:'company.example.test'}}}}},vk:{values:{vkAccount:'123',pixelId:'456'}},landing:{p1:{values:{route:'website'}},p2:{values:{route:'messenger'}}},productGoal:{p1:{values:{goalRefId:'g1'}}}} };
  let defs;
  const context = { state:workspace, URL, escapeHtml:escape, escapeAttr:escape,
    g2wDef:id=>defs.find(d=>d.id===id),
    g2wRecord:(def,p='',create=false,w=workspace)=>{assert(!create,'guidance never creates records');return def?.scope==='product'?w.records[def.id]?.[p]||null:w.records[def?.id]||null},
    g2wValue:(def,p,key,w=workspace)=>key==='productUrl'?w.urls[p]||'':w.records[def.id]?.[p]?.values?.[key]||'',
    g2c2DomainWebsite:w=>w.home,g2s4ProductUrl:(p,w)=>w.urls[p]||'',g2s3CrmName:w=>w.crm,
    g2MetrikaCompanyCounterV374:w=>w.counter,g2MetrikaCompanyGoalsV374:w=>w.goals,
    megaPlatformUrl:(_kind,key,w)=>key==='privacy'?'https://company.example.test/privacy/':w.home,
    g2ServiceBlockStepValue:(_config,step,key)=>step[key]||'' };
  vm.createContext(context);vm.runInContext(source.slice(0,source.indexOf('function g2wGate(')),context);
  defs=vm.runInContext('G2W_CARDS',context);
  const company=readFileSync('gate2-company-services.js','utf8');
  context.g2wPlatform=w=>w.records.domain.values.platform;
  vm.runInContext(between(company,'function g2c2DomainProtectionTarget(','// Help is presentation-only:')+between(company,'function g2c2DomainInstructionContext(','function g2c2DomainSetupSections('),context);
  vm.runInContext(between(service,'function g2ServiceBlockSafeHref(','function g2ServiceBlockValue(')+between(service,'function g2ResultVerificationGuide(','function g2ResultVerificationRefresh('),context);
  const config = def => ({id:'test-'+def.id,wizardUnitId:def.id,title:def.title,steps:[{step_id:'check',what:'Existing source instruction',where:'Existing path',how:'Existing result'}]});
  const before=JSON.stringify(workspace);
  for(const def of defs){const parts=context.g2ResultVerificationParts(config(def),def.scope==='product'?'p1':'',workspace),html=parts.instructions+parts.check;
    assert.equal((html.match(/data-g2v-section=/g)||[]).length,3,def.id);assert(html.includes('<ol>'));assert.doesNotMatch(html,/Какие данные указать|Где проверили/);
    assert(!/<(?:input|button|select)\b/.test(html),'no second confirmation controls');assert(!Object.hasOwn(parts,'proof'));assert(html.includes('Без подтверждения')&&html.includes('Работает')&&html.includes('Не работает'));
    assert(html.includes('Existing source instruction'),'reuse current step source');assert(html.includes('Не вводите пароли'));
  }
  assert.equal(JSON.stringify(workspace),before,'all guides are read-only');
  const domain=config(defs.find(d=>d.id==='domain'));
  workspace.records.domain.values.platform='other';workspace.records.domain.values.hosting='External Hosting';
  const other=context.g2ResultVerificationGuide(domain,'',workspace);assert(!other.how.join(' ').includes('tilda.cc/login'));assert(other.context.includes('External Hosting'));
  workspace.records.domain.values.platform='tilda';assert(!context.g2ResultVerificationGuide(domain,'',workspace).how.join(' ').includes('tilda.cc/login'),'Tilda choice with external hosting is not Tilda runtime');
  workspace.records.domain.values.hosting='';const unknownHost=context.g2ResultVerificationGuide(domain,'',workspace);assert(unknownHost.how.join(' ').includes('tilda.cc/login'),'unknown hosting has a concrete inspection path');assert(unknownHost.how.join(' ').includes('не экспортирован'),'inspection does not assume hosting');
  workspace.records.domain.values.hosting='Tilda';

  for(const [crm,term]of [['Битрикс24','Фильтр + Поиск'],['amoCRM','Поиск и фильтр'],['Неизвестный получатель','уточните доступ']]){workspace.crm=crm;assert(context.g2ResultVerificationGuide(config(defs.find(d=>d.id==='crm')),'',workspace).how.join(' ').includes(term))}
  const landing=config(defs.find(d=>d.id==='landing'));
  const a=context.g2ResultVerificationParts(landing,'p1',workspace),b=context.g2ResultVerificationParts(landing,'p2',workspace);
  assert(a.header.includes('Product A')&&!a.header.includes('/b/'));assert(b.header.includes('Product B')&&!b.header.includes('/a/'));
  assert(context.g2ResultVerificationGuide(landing,'p2',workspace).expected.includes('мессенджера'));
  workspace.records.landing.p2.values.routeUrl='https://t.me/project_b';const conflict=context.g2ResultVerificationGuide(landing,'p2',workspace);assert(conflict.context.includes('Расхождение'));assert(conflict.how[0].includes('Остановите проверку'));assert(!conflict.how[0].includes('Откройте https://company.example.test/b/'));
  workspace.urls.p2='https://t.me/project_b';const messenger=context.g2ResultVerificationGuide(config(defs.find(d=>d.id==='lead')),'p2',workspace);assert(messenger.how[0].includes('t.me/project_b'));assert(!messenger.how.join(' ').includes('Заявки → Поиск'));

  workspace.records.productGoal.p1.values.goalRefId='';assert(context.g2ResultVerificationGuide(config(defs.find(d=>d.id==='productGoal')),'p1',workspace).how.some(text=>text.includes('пока не указан')));
  workspace.project.catalogItemsV189[0].name='<img src=x onerror=alert(1)>';const escaped=context.g2ResultVerificationParts(landing,'p1',workspace);assert(!escaped.header.includes('<img'));assert(escaped.header.includes('&lt;img'));
  workspace.urls.p1='';assert(context.g2ResultVerificationGuide(landing,'p1',workspace).context.includes('URL не указан'));
  console.log('PASS contextual confirmation guides:12 families,3 sections,existing source links,no new controls,read-only,platform/CRM/product context,unknown and HTML safety');
}

function retiredSourceChecks() {
  const pattern = /где проверили|ссылка на отчёт или название сервиса|data-g2w-source|data-g2vk-final-source|data-g2mu-evidence|data-g2yp-evidence/i;
  const files = readdirSync('.', {withFileTypes:true}).filter(entry=>entry.isFile() && /\.(?:js|html|css)$/.test(entry.name));
  const occurrences = files.filter(({name})=>pattern.test(readFileSync(name,'utf8'))).map(({name})=>name);
  assert.deepEqual(occurrences,[],'no form, validator or guidance for the retired field in runtime sources');
  console.log('PASS retired verification field, selectors, placeholder and prompts absent from runtime sources');
}

function landingGuideChecks() {
  const technical = readFileSync('gate2-technical-seo.js','utf8');
  const definition = between(technical, 'const G2_SEO_LANDING_LINKS', 'const G2_SEO_STEPS');
  const ids = ['meta','images','cwv'];
  const links = ['https://webmaster.yandex.ru/site/tools/page-indexing-analysis/',landingExampleUrl,'https://pagespeed.web.dev/?hl=ru'];
  const evidence = [/Meta Robots.*Доказательство технического аудита/,/поле «Изображения»/,/Доказательство.*LCP, INP и CLS.*Performance.*Главная проблема/];
  const context = {
    g2s4ProductUrl: (id,w) => w.urls[id] || '',
    g2ServiceBlockStepValue: (config,step,key,productId,workspace) =>
      typeof step[key] === 'function' ? step[key]({config,step,product_id:productId,workspace}) : step[key],
  };
  const make = vm.runInNewContext(definition+`((id,product_id,workspace)=>g2SeoLandingInstructionSections({
    config:{id:'product-landing'},step:{...G2_SEO_LANDING_GUIDES[id],step_id:id},product_id,workspace}))`,context);
  const workspace = {urls:{goat:landingExampleUrl,other:landingOtherUrl}};
  for (const [i,id] of ids.entries()) {
    const sections = make(id,'goat',workspace);
    assert.deepEqual(Array.from(sections,s=>s.id),['what','how','check']);
    assert(sections[1].paragraphs[0].includes(landingExampleUrl));
    assert.equal(sections[1].links[0].href,links[i]);
    assert.match(sections[2].paragraphs.join(' '),evidence[i]);
    const other = make(id,'other',workspace);
    assert(other[1].paragraphs[0].includes(landingOtherUrl));
    assert(!other[1].paragraphs[0].includes(landingExampleUrl));
    assert.match(make(id,'not-configured',workspace)[1].paragraphs[0],/Платформе.*Gate 0/);
  }
  assert.equal(make('images','not-configured',workspace)[1].links.length,0);
  console.log('PASS landing guides: only chosen URL, direct links, existing result fields and missing-address instructions');
}

function landingCheckNode() {
  const ui = readFileSync('gate2-service-block.js','utf8');
  const context = {
    state:{}, g2ServiceBlockValue: (get,_config,_step,productId) => get(productId),
  };
  const api = vm.runInNewContext(between(ui,'function g2ServiceBlockReferenceReview(','function g2ServiceBlockStatus(')+
    '({review:g2ServiceBlockReferenceReview,done:g2ServiceBlockStepDone})',context);
  const step = {step_id:'meta',manualReferenceReview: productId => ({key:'url-'+productId,status:'not_started'})};
  const marker = {result:'done',params:{referenceReviewKey:'url-a'}};
  const record = {steps:{meta:marker}};
  assert.equal(api.review({},step,record,'a').label,'Готово · вручную');
  assert.equal(api.done({},step,record,'a'),true);
  assert.equal(api.done({},step,record,'b'),false);
  marker.result='pending';assert.equal(api.done({},step,record,'a'),false);
  marker.result='done';step.manualReferenceReview=()=>({key:'',status:'problem'});
  assert.equal(api.review({},step,record,'a').status,'problem');
  assert.equal(api.done({},step,record,'a'),false);
  step.manualReferenceReview=()=>({key:'url-a',status:'ready'});
  assert.equal(api.done({},step,{},'a'),true);
  console.log('PASS landing checkbox: scoped explicit consent/reset, factual problems take precedence and previous automatic success is retained');
}

class Cdp {
  constructor(url) {
    this.socket = new WebSocket(url); this.seq = 0; this.jobs = new Map(); this.errors = [];
    this.ready = new Promise((resolve, reject) => {
      this.socket.addEventListener('open', resolve, { once: true }); this.socket.addEventListener('error', reject, { once: true });
    });
    this.socket.addEventListener('message', event => {
      const m = JSON.parse(event.data);
      if (m.method === 'Runtime.exceptionThrown') this.errors.push(m.params.exceptionDetails.exception?.description || m.params.exceptionDetails.text);
      const j = this.jobs.get(m.id); if (!j) return;
      this.jobs.delete(m.id); clearTimeout(j.timer);
      m.error ? j.reject(Error(m.error.message)) : j.resolve(m.result);
    });
  }
  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      const id = ++this.seq, timer = setTimeout(() => { this.jobs.delete(id); reject(Error('CDP timeout ' + method)); }, 30000);
      this.jobs.set(id, { resolve, reject, timer }); this.socket.send(JSON.stringify({ id, method, params }));
    });
  }
  close() { this.socket.close(); }
}
async function runBrowser() {
  const port = process.env.GURU_CHROME_DEBUG_PORT || '39593';
  const appUrl = process.env.GURU_APP_URL || 'http://localhost:36896/';
  const version = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
  const browser = new Cdp(version.webSocketDebuggerUrl);
  let page, context;
  const evaluate = async expression => {
    const r = await page.call('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
    return r.result.value;
  };
  const waitFor = async expression => {
    for (let i = 0; i < 250; i++) {
      if (await evaluate(`Boolean(${expression})`)) return;
      await new Promise(resolve => setTimeout(resolve, 80));
    }
    throw Error('Timeout ' + expression);
  };
  async function click(selector) {
    let point,last;
    for(let attempt=0;attempt<8;attempt++){
      const position=await evaluate(`(async()=>{const n=document.querySelector(${JSON.stringify(selector)});if(!n)throw Error('Missing '+${JSON.stringify(selector)});for(let p=n;p;p=p.parentElement)if(p.matches('details')&&!(n.tagName==='SUMMARY'&&p===n.parentElement))p.open=true;if(!n.checkVisibility()&&typeof gate0RevealSectionForNode==='function')gate0RevealSectionForNode(n);n.scrollIntoView({block:'center',behavior:'instant'});await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));const b=[...n.getClientRects()].find(rect=>rect.width>0&&rect.height>0)||n.getBoundingClientRect();return{x:b.x+b.width/2,y:b.y+b.height/2}})()`);
      await page.call('Input.dispatchMouseEvent',{type:'mouseMoved',...position});
      const hit=await evaluate(`(async()=>{await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));const n=document.querySelector(${JSON.stringify(selector)}),p=${JSON.stringify(position)},h=document.elementFromPoint(p.x,p.y);return{ok:n?.contains(h),hit:h?.outerHTML?.slice(0,160)}})()`);
      if(hit.ok){point=position;break}last=hit;
    }
    assert(point,'native target '+selector+' '+JSON.stringify(last));
    for (const type of ['mousePressed', 'mouseReleased']) await page.call('Input.dispatchMouseEvent', { type, button: 'left', clickCount: 1, ...point });
  }
  const block = id => `[data-g2sb-id="${id}"]`;
  const buttons = (id, result) => block(id) + ` [data-g2w-verify="${result}"]`;
  async function confirm(id, result) {
    await click(buttons(id, result));
  }
  const inspect = (id, product = '') => evaluate(`(()=>{const d=g2wDef(${JSON.stringify(id)}),p=${JSON.stringify(product)},r=g2wRecord(d,p);return{status:g2wStatus(d,p),can:g2wCanConfirm(d,p),verification:r?.verification||null,history:r?.history||[],label:g2wVerificationLabel(d,p),inputs:g2wInputs(d,p),checks:g2wStepChecks(d,p),gate:g2s4Readiness().summary,badge:document.querySelector('[data-g2sb-id="'+([...G2_SERVICE_BLOCK_CONFIGS.values()].find(c=>c.wizardUnitId===d.id&&c.scope===d.scope)?.id||'')+'"] [data-g2sb-status]')?.textContent}})()`);
  const selectProduct = product => evaluate(`(()=>{document.activeElement?.blur();const n=document.querySelector('[data-gate0-scope-product-select="gate2-product"]');if(!n)throw Error('Product selector missing');n.value=${JSON.stringify(product)};n.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);
  async function noProof() {
    const retired = '[data-g2w-source],[data-g2vk-final-source],[data-g2mu-evidence],[data-g2yp-evidence],[placeholder="Ссылка на отчёт или название сервиса"]';
    const lead = block('product-lead');
    const metrika = '[data-g2mu-step="s14"]';
    const yandex = block('product-yandex-metrika')+' [data-g2yp-step="counter"]';
    const legacy = 'Синтетическая архивная ссылка';
    for (const selector of [buttons('product-lead','passed'), metrika+' [data-g2mu-review]', yandex+' [data-g2yp-review]', '[data-g2vk-final-result]'])
      await waitFor(`!!document.querySelector(${JSON.stringify(selector)})`);
    assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(retired)}).length`),0);
    assert.equal((await inspect('lead','audit-p1')).status,'ready','the actual lead test does not need a duplicate positive confirmation');
    assert(await evaluate(`document.querySelector('${yandex} [data-g2yp-review="passed"]').disabled`),'counter still required');
    assert(await evaluate(`document.querySelector('[data-g2vk-final-result="passed"]').disabled`),'VK still requires setup steps');
    await evaluate(`(()=>{
      const lead=g2wRecord(g2wDef('crm'),'',true);
      lead.verification={source_url:${JSON.stringify(legacy)},result:'passed',fingerprint:g2wInputs(g2wDef('crm')),
        checked_at:'2026-11-01T10:00:00Z',verification_type:'manual'};
      g2muReview(true).s14={evidence:${JSON.stringify(legacy)}};
      g2VkRecord(state,true).verification={source_url:${JSON.stringify(legacy)},result:'failed',fingerprint:g2VkAdsVerificationFingerprint(),checked_at:'2026-11-01T10:00:00Z'};
      Object.assign(g2MetrikaCompanyDataV374('counter'),{counterId:'1234'});
      g2ypRecord('audit-p1',true).reviews['product-yandex-metrika:counter']={evidence:${JSON.stringify(legacy)}};
      g2wRefresh({changedCardId:'crm'});return true;
    })()`);
    await confirm('product-lead','failed');
    assert.equal((await inspect('lead','audit-p1')).status,'problem');
    await click(lead+' input[data-g2sb-step="open"]');
    await click(lead+' [data-g2v-step="open"]');
    await click(lead+' [data-g2v-back]');
    assert(await evaluate(`document.activeElement.matches('${buttons('product-lead','failed')}')`),'back focuses the remaining actionable confirmation button');
    await click(lead+' input[data-g2sb-step="open"]');
    await confirm('company-leads','passed');
    assert.equal((await inspect('crm')).status,'ready');
    assert(!Object.hasOwn((await inspect('crm')).verification,'source_url'));
    assert.equal((await inspect('crm')).history.at(-1).source_url,legacy);
    await confirm('product-lead','passed');
    assert.equal((await inspect('lead','audit-p1')).status,'ready');
    assert.notEqual((await inspect('lead','audit-p2')).status,'ready');
    await click(metrika+' [data-g2mu-review="passed"]');
    assert.equal(await evaluate('g2muStatus("s14")'),'ready');
    assert.equal(await evaluate('g2muReview().s14.history.at(-1).evidence'),legacy);
    assert.equal(await evaluate('Object.hasOwn(g2muReview().s14,"evidence")'),false);
    await click(yandex+' [data-g2yp-review="passed"]');
    assert.equal(await evaluate("g2ypStepStatus('product-yandex-metrika','counter','audit-p1')"),'ready');
    assert.equal(await evaluate("g2ypRecord('audit-p1').history.at(-1).evidence"),legacy);
    assert.equal(await evaluate("Object.hasOwn(g2ypRecord('audit-p1').reviews['product-yandex-metrika:counter'],'evidence')"),false);
    await click('[data-g2vk-final-result="failed"]');
    assert.equal(await evaluate('g2VkAdsVerificationStatus()'),'problem');
    assert.equal(await evaluate('g2VkRecord().history.at(-1).source_url'),legacy);
    assert.equal(await evaluate('Object.hasOwn(g2VkRecord().verification,"source_url")'),false);
    const snapshot = () => evaluate(`JSON.stringify([g2wRecord(g2wDef('crm')),g2wRecord(g2wDef('lead'),'audit-p1'),
      g2VkRecord().verification,g2VkRecord().history,g2muReview().s14,g2ypRecord('audit-p1')])`);
    const saved = await snapshot();
    await evaluate(`(async()=>{if(await guruPersistStateFast({durable:true,cloud:false})!==true)throw Error('Save failed');
      await openProject(activeProjectId);guruNavigateToGate('gate-2');return true})()`);
    await waitFor('guruRenderedGateId==="gate-2"');
    assert.equal(await snapshot(),saved);
    // Inspect the mounted interface for each gate, in both scopes where relevant
    // because Gate 2 includes the company and selected-product sections.
    const allGates=await evaluate('state.gates.map(g=>g.id)');
    for (const gate of allGates) {
      await evaluate(`guruNavigateToGate('${gate}');true`);
      await waitFor(gate === 'gate-6'
        ? "guruRenderedGateId==='gate-4' && !!document.querySelector('[data-g6-calendar-embedded]')"
        : `guruRenderedGateId==='${gate}'`);
      assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(retired)}).length`),0,gate);
    }
    assert.deepEqual(await evaluate('auditErrors'), []);assert.deepEqual(page.errors, []);
    console.log('PASS all gates, four confirmation families, conditions and return navigation, exact historical records and durable save');
    if (new URL(appUrl).port === '3000') console.log('PASS working browser ' + await evaluate('window.GURU_BUILD_INFO.version'));
  }

  async function landingChecks() {
    const owner = block('product-landing');
    const checkbox = id => owner + ' input[data-g2sb-step="'+id+'"]';
    const result = () => evaluate(`(()=>{
      const b=document.querySelector('${owner}'),p=b.dataset.g2sbProductId;
      return {id:p,status:b.querySelector('[data-g2sb-status]').dataset.status,count:b.querySelector('progress').value,
        total:b.querySelector('progress').max,
        confirmation:!!b.querySelector('[data-g2w-verify], [data-g2w-auto], .g2w-verify'),
        links:[...b.querySelectorAll('[data-g2sb-step-id="open"] a')].map(a=>a.href),
        earlier:diag5ALandingStatusV348(guruV194Product(p,state),state),
        facts:g4MessageFacts('product',guruV194Product(p,state),null,state).routeCheck?.status,
        exportStatus:guruExportRuntimeModelV223('gate-2').units.find(u=>u.unitId==='g2sb-product-landing-'+p)?.readinessStatus,
        ready:g2s4Readiness().units.find(u=>u.id==='product-landing').status,
        rows:['meta','images','cwv'].map(id=>{
          const row=b.querySelector('[data-g2sb-step-id="'+id+'"]'),input=row.querySelector('input[type="checkbox"][data-g2sb-step]');
          return {checked:input.checked,disabled:input.disabled,label:row.querySelector('[data-g2u-step-badge]').textContent};
        })
      };
    })()`);
    const getMark = (id,kind) => `g2wRecord(g2wDef('landing'),'${id}')?.steps?.${kind}`;
    const initialData = await evaluate("JSON.stringify(g2SeoStore('product-landing','audit-p1'))");
    const initial = await result();
    assert.equal(initial.count,6);assert.equal(initial.total,9);
    assert(initial.rows.every(r=>!r.checked&&!r.disabled));assert.equal(initial.confirmation,false);assert.equal(initial.ready,'in_progress');
    assert(initial.links.includes(landingExampleUrl),'the manual route link remains');
    const historical = await evaluate(`(()=>{
      const d=g2wDef('landing'),p='audit-p1',r=g2wRecord(d,p);
      r.auto={result:'failed',fingerprint:g2wAutoInputs(d,p),source_url:g2s4ProductUrl(p)};
      r.verification={result:'failed',fingerprint:g2wInputs(d,p)};
      return JSON.stringify([r.auto,r.verification]);
    })()`);
    await evaluate(`(()=>{
      const layout=g2StepEnsure('service','product-landing','audit-p1');
      for(const group of layout.groups)group.steps=group.steps.filter(id=>id!=='cwv');
      guruInvalidateGateViewCache();renderGate();return true;
    })()`);
    assert.equal((await result()).total,9,'existing customized layouts cannot bypass a required step');
    assert.equal(await evaluate(`document.querySelector('${owner} [data-g2sb-step-id="cwv"]').closest('section').querySelector('h4')?.textContent`),'Техническая проверка');
    await click(owner+' > summary [data-g2step-action="mode"]');
    assert(await evaluate(`!document.querySelector('${owner} [data-g2step-action="delete"][data-g2step-step="cwv"]')`));
    await click(owner+' > summary [data-g2step-action="mode"]');
    await click(checkbox('meta'));
    let current = await result();
    assert.equal(current.count,7);assert.equal(current.rows[0].label,'Готово · вручную');assert(!current.rows[1].checked);
    const images = checkbox('images');
    await evaluate(`document.querySelector('${images}').focus();true`);
    for (const type of ['keyDown','keyUp']) await page.call('Input.dispatchKeyEvent',{type,key:' ',code:'Space',windowsVirtualKeyCode:32});
    current=await result();assert.equal(current.count,8);assert(current.rows[1].checked);
    await click(checkbox('cwv'));
    await waitFor(`document.querySelector('${owner} [data-g2sb-status]').dataset.status==='ready'`);
    current=await result();assert.equal(current.count,9);assert(current.rows.every(r=>r.checked));
    assert.deepEqual([current.status,current.ready,current.exportStatus,current.facts],['ready','ready','ready','confirmed']);assert.equal(current.earlier,'works');
    assert(!current.confirmation,'no separate positive or negative confirmation when all requirements pass');
    assert.equal(await evaluate("JSON.stringify(g2SeoStore('product-landing','audit-p1'))"),initialData,'manual marks never write technical facts');
    assert.equal(await evaluate("(()=>{const r=g2wRecord(g2wDef('landing'),'audit-p1');return JSON.stringify([r.auto,r.verification])})()"),historical);
    await click(checkbox('action'));
    current=await result();assert.equal(current.count,8);assert.equal(current.status,'in_progress');assert.equal(current.ready,'in_progress');assert.equal(current.facts,'hypothesis');assert.equal(current.earlier,'needs_improvement');
    await click(checkbox('action'));
    assert.equal((await result()).ready,'ready');
    await click(checkbox('meta'));
    current=await result();assert.equal(current.count,8);assert.equal(current.status,'in_progress');assert.equal(current.ready,'in_progress');
    await click(checkbox('meta'));
    assert.equal((await result()).ready,'ready');
    await evaluate("g2wRecord(g2wDef('landing'),'audit-p1').values.route='invalid';g2wRefresh({changedCardId:'landing'});true");
    assert((await result()).count<9);assert.equal((await result()).ready,'in_progress');
    await evaluate("g2wRecord(g2wDef('landing'),'audit-p1').values.route='website';g2wRefresh({changedCardId:'landing'});true");
    assert.equal((await result()).ready,'ready');
    // Known negative result takes precedence over manual completion.
    const saveImages = (value) => evaluate(`(()=>{
      const field=[...document.querySelectorAll('${owner} [data-g2seo-editor="images"] select[data-g2seo-control]')]
        .find(n=>JSON.parse(n.dataset.g2seoControl)['data-gate1-page-field']==='imagesStatus');
      field.value='${value}';field.dispatchEvent(new Event('change',{bubbles:true}));return true;
    })()`);
    await saveImages('error');
    current=await result();assert.equal(current.ready,'problem');assert.equal(current.facts,'conflict');
    assert.deepEqual(current.rows[1],{checked:false,disabled:true,label:'Проблема'});
    assert(current.rows[0].checked && current.rows[2].checked);
    await selectProduct('audit-p2');
    await waitFor(`document.querySelector('${owner}')?.dataset.g2sbProductId==='audit-p2'`);
    current=await result();assert.equal(current.count,6);assert(current.rows.every(r=>!r.checked));
    // Prior factual success is still shown, and can be consciously unchecked without altering the result.
    await saveImages('ok');
    assert.equal((await result()).rows[1].label,'Готово');
    await click(checkbox('images'));
    assert(!(await result()).rows[1].checked);
    assert.equal(await evaluate("g2SeoSnapshot('audit-p2').images"),'ready');
    await click(checkbox('images'));
    assert.equal((await result()).rows[1].label,'Готово · вручную');
    assert.equal(await evaluate(`${getMark('audit-p1','meta')}.result`),'done');
    assert.equal(await evaluate(`${getMark('audit-p2','meta')}?.result || null`),null);
    // Keep saved notes under the old product URL, without marking the new address as checked.
    const saved = await evaluate(`(async()=>{const id=activeProjectId;
      if(await guruPersistStateFast({durable:true,cloud:false})!==true)throw Error('Save failed');
      const r=JSON.stringify(g2wRecord(g2wDef('landing'),'audit-p2'));
      await openProject(id);guruNavigateToGate('gate-2');return r;
    })()`);
    await waitFor(`document.querySelector('${owner}')?.dataset.g2sbProductId==='audit-p2'`);
    assert.equal(await evaluate("JSON.stringify(g2wRecord(g2wDef('landing'),'audit-p2'))"),saved);
    assert.equal((await result()).rows[1].label,'Готово · вручную');
    // A previous version may already have rechecked step 02 after moving a route.
    const legacy = await evaluate(`(()=>{
      const d=g2wDef('landing'),p='audit-p2',r=g2wRecord(d,p);
      r.history.push({...r.steps.url,params:{productUrl:'https://verify.example.test/old/'}});
      r.steps.url={...r.steps.url,params:{productUrl:g2s4ProductUrl(p)},checked_at:'2026-12-01T10:00:00Z'};
      const status=()=>g2wStepChecks(d,p).filter(s=>['url','open','mobile','cta','action'].includes(s.id)).map(s=>[s.id,s.done]);
      const inOrder=status();
      r.history.at(-1).checked_at='2026-11-02T10:00:00Z';
      return {inOrder,outOfOrder:status()};
    })()`);
    const staleLegacy=[['url',true],['open',false],['mobile',false],['cta',false],['action',false]];
    assert.deepEqual(legacy,{inOrder:staleLegacy,outOfOrder:staleLegacy});
    await selectProduct('audit-p1');
    await waitFor(`document.querySelector('${owner}')?.dataset.g2sbProductId==='audit-p1'`);
    const oldReview = await evaluate(getMark('audit-p1','meta'));
    await evaluate("megaPlatformSetUrl('products','audit-p1','',state);guruInvalidateGateViewCache();renderGate();true");
    current=await result();assert.notEqual(current.ready,'ready');assert(current.count<9);
    assert(current.rows.every(r=>r.disabled));
    await evaluate(`megaPlatformSetUrl('products','audit-p1','https://verify.example.test/moved/',state);guruInvalidateGateViewCache();renderGate();true`);
    current=await result();assert(!current.rows[0].checked && !current.rows[2].checked);
    assert.deepEqual(await evaluate(getMark('audit-p1','meta')),oldReview,'old URL review remains stored');
    await click(checkbox('meta'));
    assert((await result()).rows[0].checked);
    assert.notEqual((await evaluate(getMark('audit-p1','meta'))).params.referenceReviewKey,oldReview.params.referenceReviewKey);
    assert.deepEqual(await evaluate("g2wRecord(g2wDef('landing'),'audit-p1').history.at(-1)"),oldReview);
    await saveImages('ok');
    await click(checkbox('cwv'));
    current=await result();
    assert.equal(current.count,3,'rechecking only the technical steps cannot confirm a new route');
    assert.notEqual(current.ready,'ready');
    for (const id of ['route','url','open','mobile','cta','action']) {
      assert(!await evaluate(`document.querySelector('${checkbox(id)}').checked`));
      await click(checkbox(id));
    }
    assert.equal((await result()).ready,'ready');
    await evaluate(`(()=>{
      const select=document.querySelector('${owner} select[data-g2w-field="route"]');
      select.value='messenger';select.dispatchEvent(new Event('change',{bubbles:true}));return true;
    })()`);
    current=await result();assert.equal(current.count,3);assert.notEqual(current.ready,'ready');
    assert.deepEqual(await evaluate('auditErrors'), []);assert.deepEqual(page.errors, []);
    console.log('PASS independent mouse and keyboard marks, derived 9/9 readiness and Gate 4 facts, no duplicate buttons, factual problems, preserved history, product and URL isolation, durable reopen');
    if (new URL(appUrl).port === '3000') console.log('PASS working browser ' + await evaluate('window.GURU_BUILD_INFO.version'));
  }

  async function landingGuides() {
    const owner = block('product-landing');
    const ids = ['meta','images','cwv'];
    const titles = ['Проверьте, разрешена ли индексация страницы','Проверьте фотографии товара на телефоне','Измерьте скорость загрузки на телефоне'];
    const tools = ['https://webmaster.yandex.ru/site/tools/page-indexing-analysis/','https://pagespeed.web.dev/?hl=ru'];
    const refs = ['https://yandex.ru/support/webmaster/ru/site-indexing/page-indexing-analysis','https://help-ru.tilda.cc/image-editor','https://developers.google.com/speed/docs/insights/v5/about'];
    const row = id => owner + ' [data-g2sb-step-id="'+id+'"]';
    for (const [pid,url,foreign] of [['audit-p1',landingExampleUrl,landingOtherUrl],['audit-p2',landingOtherUrl,landingExampleUrl]]) {
      if (pid === 'audit-p2') await selectProduct(pid);
      await waitFor(`document.querySelector('${owner}')?.dataset.g2sbProductId===${JSON.stringify(pid)}`);
      const snapshot = () => evaluate(`JSON.stringify([g2SeoStore('product-landing','audit-p1'),g2SeoStore('product-landing','audit-p2'),
        g2SeoSnapshot('${pid}'),g2wStatus(g2wDef('landing'),'${pid}')])`);
      const before = await snapshot();
      for (const [i,id] of ids.entries()) {
        const outer = row(id)+' .g2u-guide';
        if (!await evaluate(`document.querySelector('${outer}').open`)) await click(outer+' > summary');
        const result = await evaluate(`(()=>{
          const row=document.querySelector('${row(id)}'), outer=row.querySelector('.g2u-guide');
          const sections=[...outer.querySelectorAll('[data-g2-instruction-section]')];
          for (const section of sections) if (!section.open) section.querySelector('summary').click();
          const map=Object.fromEntries(sections.map(s=>[s.dataset.g2InstructionSection,{title:s.querySelector('summary').textContent,
            text:s.innerText,links:[...s.querySelectorAll('a')].map(a=>a.href),visible:s.querySelector('p')?.checkVisibility()}]));
          const fields=[...row.querySelectorAll('[data-g2seo-editor] [data-g2seo-control]')].map(n=>{
            const attrs=JSON.parse(n.dataset.g2seoControl);return attrs['data-gate1-page-field']||attrs['data-cwv-field'];
          });
          return {title:row.querySelector('.g2u-title').textContent,number:row.querySelector('.g2u-index').textContent,outerOpen:outer.open,map,fields};
        })()`);
        assert.equal(result.number,'0'+(i+7));assert(result.title.includes(titles[i]));
        assert(result.outerOpen);assert(Object.values(result.map).every(section=>section.visible));
        assert.deepEqual(Object.values(result.map).map(section=>section.title),['Что сделать','Где нажать / Как проверить','Сверка']);
        assert(result.map.how.text.includes(url));assert(!result.map.how.text.includes(foreign));
        assert.deepEqual(result.map.how.links, [i===0?tools[0]:i===1?url:tools[1]]);
        assert.deepEqual(result.map.check.links,[refs[i]]);
        if (id==='meta') {assert.match(result.map.check.text,/Meta Robots.*Доказательство технического аудита/);assert(result.fields.includes('metaRobotsStatus')&&result.fields.includes('auditEvidence'));}
        if (id==='images') {assert.match(result.map.check.text,/поле «Изображения»/);assert(result.fields.includes('imagesStatus'));}
        if (id==='cwv') {assert.match(result.map.check.text,/Доказательство.*LCP, INP и CLS.*Performance.*Главная проблема/);assert(['evidence','performance','lcp','inp','cls','status','issue'].every(key=>result.fields.includes(key)));}
      }
      assert.equal(await snapshot(),before,'reading product instructions changes no data or status');
    }
    const fields = row('images')+' select[data-g2seo-control]';
    const goat = await evaluate("JSON.stringify(g2SeoStore('product-landing','audit-p1'))");
    await evaluate(`(async()=>{const field=[...document.querySelectorAll('${fields}')].find(n=>JSON.parse(n.dataset.g2seoControl)['data-gate1-page-field']==='imagesStatus');
      field.value='ok';field.dispatchEvent(new Event('change',{bubbles:true}));
      if(await guruPersistStateFast({durable:true,cloud:false})!==true)throw Error('Save failed');
      await openProject(activeProjectId);guruNavigateToGate('gate-2');return true})()`);
    assert.equal(await evaluate("g2SeoSnapshot('audit-p2').images"),'ready');
    assert.equal(await evaluate("JSON.stringify(g2SeoStore('product-landing','audit-p1'))"),goat);
    assert.deepEqual(await evaluate('auditErrors'), []);assert.deepEqual(page.errors, []);
    console.log('PASS browser: opened steps 07–09 for Коза and another product, scoped Gate 0 addresses, direct links, unchanged editors and durable save');
    if (new URL(appUrl).port === '3000') console.log('PASS working browser ' + await evaluate('window.GURU_BUILD_INFO.version'));
  }
  async function productLead() {
    const owner = block('product-lead'), passing = buttons('product-lead', 'passed');
    const obsolete = 'https://proof.example.test/obsolete';
    const lead = id => inspect('lead', id);
    await waitFor(`!!document.querySelector('${passing}')`);
    const markup = await evaluate(`document.querySelector('${owner} .g2w-verify').innerHTML`);
    assert.doesNotMatch(markup,/Где проверили|Ссылка на отчёт|Какие данные указать|Нужна ссылка|data-g2w-source/);
    assert.doesNotMatch(await evaluate("g2ServiceBlockVerificationHtml({id:'product-landing',wizardUnitId:'landing',title:'Проверка страницы'},'audit-p1')"),/data-g2w-source/);
    const result = () => evaluate(`(()=>{
      const b=document.querySelector('${owner}'),p=b.dataset.g2sbProductId;
      return {ui:b.querySelector('[data-g2sb-status]').dataset.status,count:b.querySelector('progress').value,
        total:b.querySelector('progress').max,model:g2s4Readiness().units.find(u=>u.id==='product-lead').status,
        export:guruExportRuntimeModelV223('gate-2').units.find(u=>u.unitId==='g2sb-product-lead-'+p).readinessStatus,
        nav:[...nowGuideSearchSteps(state,p)].find(s=>s.target?.serviceId==='product-lead')?.ready,
        yandex:g2ypSource(p).leadPassed,
        downstream:g4MessageReadinessFact('Тест заявки','lead','product-lead',p,state).status};
    })()`);
    const firstReady={ ui:'ready', count:5, total:5, model:'ready', export:'ready', nav:true, yandex:true, downstream:'confirmed' };
    assert.deepEqual(await result(),firstReady,'5/5 is sufficient without a second positive result');
    assert.equal((await lead('audit-p1')).verification,null);
    assert.notEqual((await inspect('crm')).status,'ready','company checklist is independent');
    await evaluate("g2c2Marketing(state).infra.find(r=>r.name==='CRM').status='broken';g2wRefresh({changedCardId:'crm'});true");
    assert.equal((await result()).ui,'problem');assert.equal((await result()).nav,false);
    await evaluate("g2c2Marketing(state).infra.find(r=>r.name==='CRM').status='ready';g2wRefresh({changedCardId:'crm'});true");
    assert.deepEqual(await result(),firstReady);
    await confirm('company-leads','failed');
    assert.equal((await result()).ui,'problem');
    assert.equal((await result()).nav,false);
    assert(await evaluate(`document.querySelector('${passing}').disabled`),'known CRM problem cannot be overridden');
    await evaluate("g2wRecord(g2wDef('vk'),'',true).values.used='yes';g2wRecord(g2wDef('webmaster'),'',true).values.used='no';g2wRefresh();true");
    assert.equal((await inspect('crm')).status,'problem');
    assert.equal((await result()).ui,'problem','unrelated settings cannot obsolete a negative CRM test');
    await confirm('company-leads','passed');
    assert.equal((await inspect('crm')).status,'ready');
    const receive = owner+' input[data-g2sb-step="receive"]';
    await click(receive);
    assert.equal((await result()).ui,'in_progress');
    assert.equal((await result()).count,4);
    assert.equal((await result()).nav,false);
    assert(await evaluate(`document.querySelector('${passing}').disabled`),'required step still gates success');
    await click(receive);
    assert.deepEqual(await result(),firstReady);
    await confirm('product-lead','passed');
    const first = await lead('audit-p1');
    assert.equal(first.status,'ready');assert(!Object.hasOwn(first.verification,'source_url'));
    assert.equal(await evaluate("g2ypSource('audit-p1').leadPassed"),true);
    assert.notEqual((await lead('audit-p2')).status,'ready');
    await evaluate(`(()=>{
      const id='audit-p1', kind='product-yandex-metrika',step='conversion',record=g2wRecord(g2wDef('lead'),id);
      record.verification.source_url=${JSON.stringify(obsolete)};
      const base=()=>({...g2ypSource(id),goal:{goalId:'777',name:'Уточнение'}});
      const fingerprint=JSON.parse(g2ypFingerprint(kind,step,base()));
      fingerprint.splice(-1,0,record.verification.source_url);
      g2ypRecord(id,true).reviews[kind+':'+step]={result:'passed',fingerprint:JSON.stringify(fingerprint)};
      const status=()=>g2ypStepStatus(kind,step,id,state,base());
      const legacy=status();record.verification.source_url+='-changed';const changed=status();
      const differentGoal=g2ypStepStatus(kind,step,id,state,{...base(),goal:{goalId:'778',name:'Уточнение'}});
      window.leadRegression=[legacy,changed,differentGoal];record.verification.source_url=${JSON.stringify(obsolete)};
      return true;
    })()`);
    assert.deepEqual(await evaluate('leadRegression'),['ready','ready','recheck']);
    assert.equal((await lead('audit-p1')).status,'ready');
    await confirm('product-lead','failed');
    const failed = await lead('audit-p1');
    assert.equal(failed.status,'problem');assert(!Object.hasOwn(failed.verification,'source_url'));
    assert.equal(failed.history.at(-1).source_url,obsolete);
    assert.equal(await evaluate("g2ypSource('audit-p1').leadPassed"),false);
    await evaluate("g2wRecord(g2wDef('vk'),'',true).values.used='no';g2wRecord(g2wDef('webmaster'),'',true).values.used='yes';g2wRefresh();true");
    assert.equal((await result()).ui,'problem','unrelated SEO and VK toggles cannot lift an observed failure');
    assert.equal((await result()).nav,false);
    await confirm('product-lead','passed');
    const saved = await lead('audit-p1');
    assert.equal(saved.status,'ready');assert(!Object.hasOwn(saved.verification,'source_url'));
    assert.equal(saved.history.at(-2).source_url,obsolete);
    await evaluate(`(async()=>{if(await guruPersistStateFast({durable:true,cloud:false})!==true)throw Error('Save failed');
      await openProject(activeProjectId);guruNavigateToGate('gate-2');return true})()`);
    await waitFor(`!!document.querySelector('${passing}')`);
    const reopened = await lead('audit-p1');
    assert.equal(reopened.status,'ready');assert.deepEqual(reopened.verification,saved.verification);
    assert.deepEqual(reopened.history,saved.history);
    assert.deepEqual(await result(),firstReady);
    await selectProduct('audit-p2');
    await waitFor(`document.querySelector('${owner}').dataset.g2sbProductId==='audit-p2'`);
    assert.equal((await result()).count,4);
    await click(receive);
    assert.deepEqual(await result(),firstReady);
    assert.equal((await lead('audit-p2')).verification,null);
    await evaluate(`(()=>{
      const select=document.querySelector('[data-g2yp-goal="audit-p2"]');
      if(![...select.options].some(option=>option.value==='lead-goal-b'))throw Error('Missing second goal in test selector');
      select.value='lead-goal-b';select.dispatchEvent(new Event('change',{bubbles:true}));return true;
    })()`);
    assert.equal((await result()).ui,'in_progress','goal selector updates lead immediately, without a rerender');
    assert.equal((await result()).count,0);
    assert.deepEqual(await evaluate("g2wStatus(g2wDef('lead'),'audit-p1')"),'ready');
    for (const id of ['open','action','receive','source','compare']) await click(owner+' input[data-g2sb-step="'+id+'"]');
    assert.deepEqual(await result(),firstReady);
    await evaluate(`(()=>{
      const host=document.createElement('div');host.innerHTML=g2muOtherGoalsHtml();document.body.append(host);
      try {
        const cards=g2MetrikaCompanyDataV374('goals').archivedOtherGoalsV382;
        const index=cards.findIndex(goal=>goal.entryId==='lead-goal-b');
        const editor=host.querySelector('[data-g2mu-other-index="'+index+'"][data-g2mu-other-field="goalId"]');
        editor.value='999';editor.dispatchEvent(new Event('input',{bubbles:true}));return true;
      } finally {host.remove()}
    })()`);
    assert.equal(await evaluate("g2wStatus(g2wDef('lead'),'audit-p2')"),'in_progress');
    // A source edit pins any untouched legacy marks before changing CRM.
    await evaluate(`(()=>{
      const card=state.gates.find(g=>g.id==='gate-0').cards.find(isMegaMarketingCard);
      const idx=card.megaMarketing.infra.findIndex(r=>r.name==='CRM');
      updateMegaMarketing({dataset:{megaCard:card.id,megaSection:'infra',megaField:'comment',megaIdx:String(idx)},value:'Другой CRM'});
      guruInvalidateGateViewCache();renderGate();return true;
    })()`);
    assert.notEqual((await result()).ui,'ready');assert.equal((await result()).nav,false);
    assert.notEqual((await lead('audit-p1')).status,'ready');
    for (const id of ['open','action','receive','source','compare']) await click(owner+' input[data-g2sb-step="'+id+'"]');
    assert.deepEqual(await result(),firstReady);
    await evaluate("megaPlatformSetUrl('products','audit-p2','https://verify.example.test/moved/',state);guruInvalidateGateViewCache();renderGate();true");
    assert.notEqual((await result()).ui,'ready');assert.equal((await result()).count,0);
    assert.deepEqual((await lead('audit-p1')).verification,saved.verification);
    assert(!((await evaluate(`document.querySelector('${owner}').innerHTML`)).includes(obsolete)));
    assert.deepEqual(await evaluate('auditErrors'), []);assert.deepEqual(page.errors, []);
    console.log('PASS product lead: 5/5, explicit failures, synchronized Navigator, export, Metrika and Gate 4, recheck after URL, CRM and goal changes, durable history');
    if (new URL(appUrl).port === '3000') console.log('PASS working browser ' + await evaluate('window.GURU_BUILD_INFO.version'));
  }
  async function companyLeads() {
    const owner = block('company-leads');
    const row = id => owner + ' [data-g2sb-step-id="' + id + '"]';
    const result = row('receive');
    const formSelector = result + ' [data-g2u-inline-verification]';
    const hint = result + ' [data-g2u-verify-hint]';
    const pass = buttons('company-leads', 'passed');
    const crmLink = '[data-g2-source-field="comment"][data-g2-source-title="CRM"]';
    const crmFocused = `guruRenderedGateId === 'gate-0' &&
      document.activeElement.matches('input[data-mega-section="infra"][data-mega-field="comment"]') &&
      document.activeElement.closest('tr').querySelector('.mega-system-name-v1').textContent.trim() === 'CRM' &&
      document.activeElement.checkVisibility()`;
    const assertCrmFocus = async () => {
      try {
        await waitFor(crmFocused);
      } catch (error) {
        const detail = await evaluate(`(() => {
          const source = {key: 'I', cardId: 'card-7', title: 'CRM', field: 'comment'};
          const candidate = g2FindSourceNodeV267(source);
          const cards = state.gates.find(g => g.id === 'gate-0').cards.filter(isMegaMarketingCard);
          return {
            activeView, activeGateId, guruRenderedGateId,
            focused: document.activeElement.outerHTML.slice(0, 180),
            candidate: candidate?.outerHTML.slice(0, 180),
            visible: candidate?.checkVisibility(),
            marketing: cards.map(c => ({ id: c.id, hasCrm: c.megaMarketing?.infra?.some(r => r.name === 'CRM') })),
            available: Array.from(document.querySelectorAll('[data-mega-section=infra][data-mega-field=comment]'), n => n.dataset.megaCard).slice(0, 5)
          };
        })()`);
        throw new Error('CRM field navigation: ' + JSON.stringify(detail), { cause: error });
      }
    };
    const returnToLeads = async () => {
      await evaluate("document.activeElement.blur(); guruNavigateToGate('gate-2'); true");
      await waitFor("guruRenderedGateId === 'gate-2' && !!document.querySelector('[data-g2sb-id=company-leads]')");
    };
    const evaluateInBlock = body => evaluate(`(() => {
      const b = document.querySelector(${JSON.stringify(owner)});
      const form = b.querySelector('[data-g2u-inline-verification]');
      ${body}
    })()`);
    const layout = await evaluateInBlock(`
      const sections = [...b.querySelectorAll('details[data-g2u-section]')];
      const rows = [...b.querySelectorAll('[data-g2sb-step-id]')];
      b.open = true;
      const result = form?.closest('[data-g2sb-step-id]');
      if (result) result.closest('[data-g2u-section]').open = true;
      if (result) result.querySelector('.g2u-guide').open = false;
      return {
        sections: sections.map(s => s.querySelector('h4').textContent),
        numbers: rows.map(r => r.querySelector('.g2u-index').textContent),
        ids: rows.map(r => r.dataset.g2sbStepId),
        controls: rows.every(r => r.querySelector('.g2u-step-toggle') && r.querySelector('h5') && r.querySelector('.g2u-title p') &&
          r.querySelectorAll('.g2u-guide').length === 1 && r.querySelector('.g2u-guide').nextElementSibling),
        instructionLengths: rows.map(r => r.querySelectorAll('.g2u-guide .g2u-guide-actions > li').length),
        result: result?.dataset.g2sbStepId,
        sources: b.querySelectorAll('[data-g2w-source]').length,
        nestedInstructions: result?.querySelectorAll('.g2u-guide details').length,
        duplicateMark: Boolean(result?.querySelector('[data-g2u-mark]')),
        labels: form ? [...form.querySelectorAll('[data-g2w-verify]')].map(node => node.textContent) : [],
        accessible: form?.checkVisibility() && !result.querySelector('.g2u-guide').open,
        progress: b.querySelector('[data-g2sb-progress]').textContent,
      };
    `);
    assert.deepEqual(layout.sections, ['1. Система заявок', '2. Передача данных', '3. Проверка заявки']);
    assert.deepEqual(layout.numbers, ['1.1', '1.2', '2.1', '2.2', '3.1', '3.2', '3.3']);
    assert.deepEqual(layout.ids, ['system', 'connect', 'fields', 'utm', 'send', 'receive', 'storage']);
    assert(layout.controls && layout.accessible);
    assert.deepEqual(layout.instructionLengths, [4, 4, 4, 4, 4, 4, 4]);
    assert.equal(layout.result, 'receive');
    assert.equal(layout.sources, 0);
    assert.equal(layout.nestedInstructions, 0);
    assert.equal(layout.duplicateMark, false);
    assert.deepEqual(layout.labels, ['Заявка получена', 'Не получена']);
    assert.match(layout.progress, /7 из 7.*Подтвердите результат/);
    await click(owner + ' [data-g2u-section="2"] > summary');
    assert.equal(await evaluate(`document.querySelector(${JSON.stringify(formSelector)}).checkVisibility()`), false);
    await click(owner + ' [data-g2u-section="2"] > summary');

    await evaluate(`document.querySelector(${JSON.stringify(row('send') + ' .g2u-guide')}).open = false; true`);
    await click(row('fields') + ' [data-g2v-guide-link][data-g2v-step="send"]');
    assert.equal(await evaluate(`(() => {
      const guide = document.querySelector(${JSON.stringify(row('send') + ' .g2u-guide')});
      return guide.open && document.activeElement === guide.querySelector('summary');
    })()`), true, 'related step opens its instruction and receives focus');
    await click(row('send') + ' [data-passport-source="website"]');
    await waitFor(`activeView === 'project' && document.activeElement.matches('[data-passport-field="website"]')`);
    await returnToLeads();

    await click(row('fields') + ' .g2u-step-toggle');
    await waitFor(`document.querySelector(${JSON.stringify(pass)}).disabled`);
    const blocker = await evaluate(`document.querySelector(${JSON.stringify(hint)}).textContent`);
    assert.match(blocker, /2[.]1 «Сверьте поля тестовой заявки».*Требует проверки.*Готово/);
    await click(hint + ' [data-g2v-step="fields"]');
    assert.equal(await evaluate(`document.querySelector(${JSON.stringify(row('fields') + ' .g2u-guide')}).open`), true);
    await click(row('fields') + ' [data-g2u-mark]');
    await waitFor(`!document.querySelector(${JSON.stringify(pass)}).disabled`);
    await click(row('fields') + ' [data-g2v-guide-link][data-g2v-step="send"]');
    await click(row('send') + ' [data-g2v-back]');
    assert.equal(await evaluate(`document.activeElement === document.querySelector(${JSON.stringify(formSelector)})`), true);
    await click(result + ' .g2u-step-toggle');
    await waitFor(`document.querySelector(${JSON.stringify(pass)}).disabled`);
    assert.match(await evaluate(`document.querySelector(${JSON.stringify(hint)}).textContent`), /3[.]2.*круглым маркером/);
    await click(result + ' .g2u-step-toggle');
    await waitFor(`!document.querySelector(${JSON.stringify(pass)}).disabled`);
    assert.equal(await evaluate('g2wCanConfirm(g2wDef("lead"),"audit-p1")'), false);
    await evaluate(`g2wVerify(g2wDef("crm"), "", "passed", "manual");g2wRecord(g2wDef("crm")).verification.source_url="https://proof.example.test/legacy-report";true`);
    const legacyVerification = (await inspect('crm')).verification;
    await confirm('company-leads', 'failed');
    await waitFor("nowGuideDisplayedPath.some(item=>item.id==='company-leads'&&item.status==='problem')");
    const failed = await inspect('crm');
    assert.equal(failed.status, 'problem');
    assert.deepEqual(failed.history.at(-1), legacyVerification);
    assert(!Object.hasOwn(failed.verification,'source_url'));
    assert.equal(await evaluateInBlock("return form.closest('details[data-g2u-section]').querySelector('[data-g2u-section-status]').textContent;"), 'Проблема');

    await confirm('company-leads', 'passed');
    await waitFor("nowGuideDisplayedPath.some(item=>item.id==='company-leads'&&item.status==='ready')");
    assert.equal(await evaluate('g2wCanConfirm(g2wDef("lead"),"audit-p1")'), true);
    const verified = await inspect('crm');
    assert.equal(verified.badge, 'Готово');
    assert.equal(verified.history.at(-1).result, 'failed');
    assert.equal(verified.verification.source_url, '');
    assert.equal(await evaluate(`Boolean(document.querySelector('[data-g2sb-id="product-lead"] [data-g2w-source]'))`), false);
    assert.equal(await evaluateInBlock("return form.closest('details[data-g2u-section]').querySelector('[data-g2u-section-status]').textContent;"), 'Готово');

    const previousCrm = await evaluate(`(() => {
      const crm = g2c2Marketing(state).infra.find(r => r.name === 'CRM');
      const previous = crm.comment;
      crm.comment = '';
      g2wRefresh();
      return previous;
    })()`);
    const system = row('system');
    const marker = system + ' .g2u-step-toggle';
    const markReady = system + ' [data-g2u-mark]';
    assert.equal(await evaluate(`document.querySelector(${JSON.stringify(markReady)}).disabled`), false, 'manual mark remains available without CRM');
    const statusWithoutCrm = `
      const row = b.querySelector('[data-g2sb-step-id=system]');
      const mark = row.querySelector('[data-g2u-mark]');
      const circle = row.querySelector('.g2u-step-toggle');
      return {
        section: row.closest('[data-g2u-section]').querySelector('[data-g2u-section-count]').textContent,
        progress: b.querySelector('[data-g2sb-progress]').textContent,
        meter: b.querySelector('.g2u-progress').value,
        checked: circle.checked,
        pendingMark: circle.hasAttribute('data-g2u-mark-pending'),
        savedHint: !row.querySelector('[data-g2u-mark-saved]').hidden && !row.querySelector('[data-g2u-step-hint]').hidden,
        disabled: circle.disabled || mark.disabled,
        pressed: mark.getAttribute('aria-pressed'),
        badge: row.querySelector('[data-g2u-manual-status]').textContent,
        saved: g2wRecord(g2wDef('crm')).steps.system.result,
        verifyDisabled: form.querySelector('[data-g2w-verify="passed"]').disabled,
      };
    `;
    const expectedWithoutCrm = {
      section: 'Проверено 1 из 2 шагов', progress: 'Проверено 6 из 7 шагов · Укажите систему приёма заявок в Gate 0',
      meter: 6, checked: true, pendingMark: true, savedHint: true, disabled: false, pressed: 'true', badge: 'Требует проверки', saved: 'done', verifyDisabled: true,
    };
    assert.deepEqual(await evaluateInBlock(statusWithoutCrm), expectedWithoutCrm);
    const crmHintLink = system + ' [data-g2u-step-hint] ' + crmLink;
    assert(await evaluate(`Boolean(document.querySelector(${JSON.stringify(crmHintLink)}))`),
      'step 1.1 must link to the exact CRM field');
    assert.match(await evaluate(`document.querySelector(${JSON.stringify(hint)}).textContent`), /1[.]1.*Маркетинг.*CRM/);
    assert.equal((await inspect('crm')).status, 'in_progress');
    assert.equal(await evaluate('g2wCanConfirm(g2wDef("lead"),"audit-p1")'), false);
    assert.equal(await evaluateInBlock("return b.querySelector('[data-g2u-section] [data-g2u-section-status]').textContent;"), 'В работе');
    await click(marker);
    const unmarked = await evaluateInBlock(statusWithoutCrm);
    assert.equal(unmarked.saved, 'pending');
    assert.equal(unmarked.checked, false);
    assert.equal(unmarked.pendingMark, false);
    assert.equal(unmarked.savedHint, false);
    assert.equal(unmarked.pressed, 'false');
    assert.equal(unmarked.badge, 'Требует проверки');
    assert.equal(unmarked.meter, 6);
    await click(markReady);
    assert.deepEqual(await evaluateInBlock(statusWithoutCrm), expectedWithoutCrm);

    await evaluate(`state._gate0Open = { ...state._gate0Open, 'card-7': false };
      state._gate0SectionsOpen = { ...state._gate0SectionsOpen, company: false }; true`);
    await click(crmHintLink);
    await assertCrmFocus();
    assert.equal(await evaluate(`g2FindSourceNodeV267({key:'I',cardId:'card-7',title:'CRM'}).dataset.megaField`),
      'status', 'existing source links still select status by default');
    await returnToLeads();

    const timeOrigin = await evaluate('performance.timeOrigin');
    await evaluate('document.activeElement?.blur(); saveProjects(); true');
    await waitFor('!g2ServiceBlockPendingCommit && !g2wPendingStepSave && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size && !guruUiPreferenceTimer && !guruUiPreferencePending && !guruUiPreferenceInFlight.size && !_saveTimer && !_guruTabDirty');
    await evaluate('void guruReloadAfterSave(); true');
    await waitFor('performance.timeOrigin !== ' + timeOrigin + ' && document.readyState === "complete" && typeof g2UnifiedBlockHtml === "function" && !document.body.inert');
    await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
    await evaluate(`(async () => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      await openProject('verification-audit-synthetic');
      activeView = 'gate'; activeGateId = 'gate-2'; nowGuideMarkWorkspaceChanged(); renderGate();
      return true;
    })()`);
    assert.deepEqual(await evaluateInBlock(statusWithoutCrm), expectedWithoutCrm);
    const reopened = await inspect('crm');
    assert.equal(reopened.status, 'in_progress');
    assert.deepEqual(reopened.verification, verified.verification);
    assert.deepEqual(reopened.history.slice(0, verified.history.length), verified.history);
    assert.equal(await evaluateInBlock("return b.querySelectorAll('[data-g2w-source]').length;"), 0);

    await click(hint + ' ' + crmLink);
    await assertCrmFocus();
    await page.call('Input.insertText', { text: previousCrm });
    await waitFor(`g2s3CrmName() === ${JSON.stringify(previousCrm)}`);
    await click('tr:has(input[aria-label="Система приёма заявок"]) [data-g0-marketing-source]');
    await waitFor(`guruRenderedGateId === 'gate-2' && document.querySelector(${JSON.stringify(owner)})?.open`);
    assert.equal((await inspect('crm')).status, 'ready');
    assert.deepEqual(await evaluateInBlock(statusWithoutCrm), {
      section: '2 из 2 шагов', progress: '7 из 7 шагов', meter: 7,
      checked: true, pendingMark: false, savedHint: false, disabled: false, pressed: 'true', badge: 'Готово', saved: 'done', verifyDisabled: false,
    });
    await click(row('fields') + ' [data-g2u-mark]');
    assert.equal(await evaluateInBlock("return form.closest('details[data-g2u-section]').querySelector('[data-g2u-section-status]').textContent;"), 'Готово');
    assert.match(await evaluateInBlock("return b.querySelector('[data-g2sb-progress]').textContent;"), /^6 из 7/);
    assert.equal((await inspect('crm')).status, 'in_progress');
    await click(row('fields') + ' [data-g2u-mark]');
    await waitFor("!g2ServiceBlockPendingCommit && !g2wPendingStepSave");
    assert.equal((await inspect('crm')).status, 'ready');

    await click(owner + ' [data-g2step-action="mode"]');
    assert.equal(await evaluateInBlock("return Boolean(b.querySelector('[data-g2step-step=receive]'));"), true);
    await click(owner + ' [data-g2step-action="mode"]');
    assert.equal(await evaluateInBlock("return b.querySelectorAll('[data-g2w-source]').length;"), 0);
    const savedLayout = await evaluate(`(() => {
      const layout = g2StepEnsure('service', 'company-leads');
      const template = G2_SERVICE_BLOCK_CONFIGS.get('company-leads').steps;
      const originalSend = template.find(step => step.step_id === 'send');
      const originalConnect = template.find(step => step.step_id === 'connect');
      layout.edits.send = { what: 'Моя форма', where: originalSend.where, how: originalSend.how, source_url: originalSend.source_url };
      layout.edits.connect = { where: 'Моя инструкция по подключению', how: originalConnect.how };
      renderGate();
      const blockBefore = document.querySelector('[data-g2sb-id="company-leads"]');
      const sendGuide = blockBefore.querySelector('[data-g2sb-step-id=send] .g2u-guide');
      const connectGuide = blockBefore.querySelector('[data-g2sb-step-id=connect] .g2u-guide');
      const savedTitle = sendGuide.querySelectorAll('ol > li').length === 4 && Boolean(sendGuide.querySelector('[data-passport-source=website]'));
      const savedCopyAndLink = connectGuide.textContent.includes('Моя инструкция по подключению') &&
        Boolean(connectGuide.querySelector('[data-g2v-step=system]'));
      for (const group of layout.groups) group.steps = group.steps.filter(id => id !== 'receive' && id !== 'system');
      const crm = () => g2c2Marketing(state).infra.find(row => row.name === 'CRM');
      const { comment, status } = crm();
      crm().comment = '';
      renderGate();
      const block = document.querySelector('[data-g2sb-id="company-leads"]');
      const form = block.querySelector('[data-g2u-inline-verification]');
      const row = form.closest('[data-g2sb-step-id]');
      const hint = block.querySelector('[data-g2u-verify-hint]');
      const pass = block.querySelector('[data-g2w-verify="passed"]');
      const fallback = row.dataset.g2sbStepId;
      const unique = block.querySelectorAll('[data-g2u-inline-verification]').length;
      const originalGuide = row.querySelector('.g2u-guide').textContent.includes('Общие настройки форм');
      const missingInput = pass.disabled && hint.querySelector('[data-g2-source-field=comment]') && g2wStatus(g2wDef('crm')) !== 'ready';
      const def = g2wDef('crm');
      const record = g2wRecord(def);
      const verification = record.verification;
      record.verification = { ...verification, fingerprint: g2wInputs(def) };
      g2wRefresh();
      const rejectedLegacyResult = row.closest('[data-g2u-section]').querySelector('[data-g2u-section-status]').textContent === 'В работе';
      record.verification = verification;
      crm().comment = comment;
      g2wRefresh();
      const available = !pass.disabled;
      crm().status = 'not_needed';
      g2wRefresh();
      const skipped = form.hidden && g2wStatus(g2wDef('lead'), 'audit-p1') === 'not_needed';
      crm().status = status;
      g2wRefresh();
      return { savedTitle, savedCopyAndLink, fallback, unique, originalGuide, missingInput, rejectedLegacyResult, available, skipped };
    })()`);
    assert.deepEqual(savedLayout, { savedTitle: true, savedCopyAndLink: true, fallback: 'storage', unique: 1, originalGuide: true, missingInput: true, rejectedLegacyResult: true, available: true, skipped: true });

    await page.call('Emulation.setDeviceMetricsOverride', { width: 420, height: 880, deviceScaleFactor: 1, mobile: false });
    const narrow = await evaluateInBlock(`
      b.open = true;
      for (const section of b.querySelectorAll('[data-g2u-section]')) section.open = true;
      for (const guide of b.querySelectorAll('.g2u-guide')) guide.open = true;
      b.scrollIntoView({ block: 'start', behavior: 'instant' });
      const bounds = b.getBoundingClientRect();
      const overflow = [...b.querySelectorAll('summary, h5, input, button')].filter(node => node.checkVisibility())
        .filter(node => {
          const rect = node.getBoundingClientRect();
          return rect.left < bounds.left - 1 || rect.right > bounds.right + 1;
        }).map(node => node.textContent.trim().slice(0, 90) || node.outerHTML.slice(0, 90));
      return { formVisible: form.checkVisibility(), overflow };
    `);
    assert.deepEqual(narrow, { formVisible: true, overflow: [] }, 'company leads controls fit at 420px');
    assert.deepEqual(await evaluate('auditErrors'), []);
    assert.deepEqual(page.errors, []);
    const build = await evaluate('window.GURU_BUILD_INFO.version');
    console.log('PASS company leads: seven numbered guides, exact CRM/Passport focus, related step and return navigation, saved copy, manual marks, readiness and outcome history');
    if (new URL(appUrl).port === '3000') console.log('PASS working browser ' + build);
  }
  async function companySafety() {
    const owner = block('company-safety');
    const row = id => owner + ' [data-g2sb-step-id="' + id + '"]';
    const form = row('test') + ' [data-g2u-inline-verification]';
    const resultAction = form + ' [data-g2w-verify="failed"]';
    const hint = form + ' [data-g2u-verify-hint]';
    const pass = buttons('company-safety', 'passed');
    const fail = buttons('company-safety', 'failed');
    const field = 'input[data-mega-url-group="fixed"][data-mega-url-id="privacy"]';
    const goBack = '[data-g2v-company-back]';
    const privacyUrl = 'https://verify.example.test/privacy/';
    const isActive = selector => `document.activeElement.matches(${JSON.stringify(selector)})`;
    const status = expected => `document.querySelector(${JSON.stringify(owner + ' [data-g2sb-status]')})?.dataset.status === '${expected}'`;
    const initial = await evaluate(`(() => {
      const d = g2wDef('safety'), r = g2wRecord(d, '', true);
      r.steps.https = {step_id: 'https', result: 'done', notes: 'Историческая HTTPS-отметка'};
      r.values.legacy = 'Сохранённое значение';
      r.verification = {result: 'passed', source_url: 'Старый источник', fingerprint: 'legacy', checked_at: '2026-01-01T00:00:00Z'};
      for (const id of ['policy', 'consent', 'spam', 'test']) r.steps[id] = {step_id: id, result: 'done'};
      const before = JSON.stringify(r);
      renderGate();
      const b = document.querySelector(${JSON.stringify(owner)});
      const rows = [...b.querySelectorAll('[data-g2sb-step-id]')];
      return {
        sections: [...b.querySelectorAll('[data-g2u-section] h4')].map(h => h.textContent),
        numbers: rows.map(row => row.querySelector('.g2u-index').textContent),
        guides: rows.map(row => row.querySelectorAll('.g2u-guide ol > li').length),
        nested: rows.some(row => row.querySelector('.g2u-guide details')),
        verification: b.querySelector('[data-g2u-inline-verification]').closest('[data-g2sb-step-id]').dataset.g2sbStepId,
        sources: b.querySelectorAll('[data-g2w-source]').length,
        httpsHasCheckbox: !!rows[0].querySelector('input[type=checkbox]'),
        identical: before === JSON.stringify(r),
      };
    })()`);
    assert.deepEqual(initial, {
      sections: ['1. Защита сайта', '2. Проверка формы'], numbers: ['1.1','1.2','1.3','2.1','2.2'],
      guides: [3,3,4,3,4], nested: false, verification: 'test', sources: 0, httpsHasCheckbox: false, identical: true,
    });
    assert.equal(await evaluate(`document.querySelector(${JSON.stringify(row('https'))}).dataset.g2uStepState`), 'pending');
    await evaluate(`(() => {
      const node = document.querySelector(${JSON.stringify(resultAction)});
      const section = node.closest('[data-g2u-section]');
      node.closest('[data-g2sb-id]').open = true;
      section.open = false;
      return true;
    })()`);
    assert.equal(await evaluate(`document.querySelector(${JSON.stringify(resultAction)}).checkVisibility()`), false);
    await click(row('spam') + ' [data-g2u-mark]');
    assert.equal(await evaluate(`g2wRecord(g2wDef('safety')).steps.spam.result`), 'pending');
    await click(row('spam') + ' .g2u-step-toggle');
    assert.equal(await evaluate(`g2wRecord(g2wDef('safety')).steps.spam.result`), 'done');
    await click(hint + ' [data-g2v-company-target]');
    const domainButton = block('company-domain') + ' [data-g2-auto-site]';
    await waitFor(isActive(domainButton));
    await evaluate(`(() => {
      const nativeFetch = fetch;
      window.fetch = (input, options) => {
        const url = new URL(input, location.href);
        if (url.pathname !== '/api/gpt' || url.searchParams.get('mode') !== 'site-check') return nativeFetch(input, options);
        const body = JSON.parse(options.body);
        return Promise.resolve(new Response(JSON.stringify({
          version: 1, policy: G2_AUTO_SITE_POLICY, projectId: body.projectId, target: body.url, checkedAt: new Date().toISOString(),
          result: 'passed', https: 'passed', redirects: 'passed', certificates: [], chains: [], issues: [],
        })));
      };
      return true;
    })()`);
    await click(domainButton);
    await waitFor('!g2AutoSitePending && g2s3DomainHttpsDone()');
    await click(block('company-domain') + ' ' + goBack);
    await waitFor(isActive(form + ' button'));
    assert.equal(await evaluate(`document.querySelector(${JSON.stringify(row('https'))}).dataset.g2uStepState`), 'ready');
    assert.match(await evaluate(`document.querySelector(${JSON.stringify(hint)}).textContent`), /1[.]2.*политик/);
    await evaluate("state._gate0Open = {...state._gate0Open, 'card-7': false}; state._gate0SectionsOpen = {...state._gate0SectionsOpen, company: false}; true");
    await click(hint + ' [data-g2v-company-target]');
    await waitFor(`guruRenderedGateId === 'gate-0' && ${isActive(field)} && document.activeElement.checkVisibility()`);
    await page.call('Input.insertText', {text: privacyUrl});
    await waitFor(`megaPlatformUrl('fixed','privacy') === ${JSON.stringify(privacyUrl)}`);
    await click(goBack);
    await waitFor(`guruRenderedGateId === 'gate-2' && ${isActive(form + ' button')}`);
    await waitFor(`!document.querySelector(${JSON.stringify(pass)}).disabled`);
    await click(row('test') + ' .g2u-guide [data-g2v-company-target]');
    const leadGuide = block('company-leads') + ' [data-g2sb-step-id="receive"] .g2u-guide';
    await waitFor(`document.querySelector(${JSON.stringify(leadGuide)}).open && ${isActive(leadGuide + ' > summary')}`);
    await click(block('company-leads') + ' ' + goBack);
    await waitFor(isActive(form + ' button'));

    await evaluate(`(() => {
      document.activeElement.blur();
      const layout = g2StepEnsure('service', 'company-leads');
      for (const group of layout.groups) group.steps = group.steps.filter(id => id !== 'receive');
      guruInvalidateGateViewCache();
      renderGate();
      return true;
    })()`);
    assert.equal(await evaluate(`document.querySelector('[data-g2v-owner="company-leads"]').dataset.g2sbStepId`), 'storage');
    await click(row('test') + ' .g2u-guide [data-g2v-company-target]');
    const fallbackGuide = block('company-leads') + ' [data-g2sb-step-id="storage"] .g2u-guide';
    await waitFor(`document.querySelector(${JSON.stringify(fallbackGuide)}).open && ${isActive(fallbackGuide + ' > summary')}`);
    await click(block('company-leads') + ' ' + goBack);
    await waitFor(isActive(form + ' button'));
    await waitFor(`!document.querySelector(${JSON.stringify(pass)}).disabled`);

    await evaluate(`document.querySelector(${JSON.stringify(row('test') + ' .g2u-guide')}).open = false; true`);
    await click(owner + ' [data-g2sb-progress] [data-g2v-step="test"]');
    assert.equal(await evaluate(`document.querySelector(${JSON.stringify(row('test') + ' .g2u-guide')}).open`), true);
    await click(fail);
    await waitFor(status('problem'));
    assert.equal((await inspect('safety')).history.at(-1).source_url, 'Старый источник');
    assert.equal(await evaluate(`!!document.querySelector(${JSON.stringify(row('test') + ' [data-g2w-source]')})`), false);
    await click(pass);
    await waitFor(status('ready'));
    const confirmed = await inspect('safety');
    assert(!Object.hasOwn(confirmed.verification,'source_url'));
    assert.equal(confirmed.history.at(-1).result, 'failed');
    assert.equal(await evaluate(`g2s4Readiness().units.find(unit => unit.id === 'company-safety').status`), 'ready');

    await click(row('policy') + ' [data-g2-source-field="url"]');
    await waitFor(`guruRenderedGateId === 'gate-0' && ${isActive(field)}`);
    await page.call('Input.insertText', {text: privacyUrl + '?version=2'});
    await evaluate("document.activeElement.blur(); guruNavigateToGate('gate-2'); true");
    await waitFor(`guruRenderedGateId === 'gate-2' && ${status('in_progress')}`);
    assert.deepEqual((await inspect('safety')).verification, confirmed.verification);
    const timeOrigin = await evaluate('performance.timeOrigin');
    await evaluate('saveProjects(); Promise.resolve(guruQueueWorkspaceSave({durable:true})).then(()=>true)');
    await waitFor('!g2ServiceBlockPendingCommit && !g2wPendingStepSave && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size && !_guruTabDirty');
    await evaluate('void guruReloadAfterSave(); true');
    await waitFor('performance.timeOrigin !== ' + timeOrigin + ' && document.readyState === "complete" && typeof g2UnifiedBlockHtml === "function" && !document.body.inert');
    await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
    await evaluate(`(async () => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      await openProject('verification-audit-synthetic');
      activeView = 'gate'; activeGateId = 'gate-2'; nowGuideMarkWorkspaceChanged(); renderGate();
      return true;
    })()`);
    const reopened = await inspect('safety');
    assert.deepEqual(reopened.verification, confirmed.verification);
    assert.deepEqual(reopened.history, confirmed.history);
    assert.equal(reopened.status, 'in_progress');
    assert.equal(await evaluate(`g2wRecord(g2wDef('safety')).values.legacy`), 'Сохранённое значение');
    assert.equal(await evaluate(`g2wRecord(g2wDef('safety')).steps.https.notes`), 'Историческая HTTPS-отметка');
    assert.equal(await evaluate(`megaPlatformUrl('fixed','privacy')`), privacyUrl + '?version=2');
    assert.deepEqual(await evaluate('auditErrors'), []);
    assert.deepEqual(page.errors, []);
    console.log('PASS company safety: numbered sections, native marks and HTTPS, exact URL and downstream step, draft and focus on return, outcomes, readiness, history and stale evidence after reopen');
    if (new URL(appUrl).port === '3000') console.log('PASS working browser ' + await evaluate('window.GURU_BUILD_INFO.version'));
  }
  async function companyGoogle() {
    const wrapper = '[data-g2g-company]';
    const row = (service, id) => block(service) + ' [data-g2sb-step-id="' + id + '"]';
    const services = ['company-ga4', 'company-gsc', 'company-google-ads'];
    const expectedSteps = [
      ['account', 'property', 'stream', 'install', 'check'],
      ['add', 'verify'],
      ['source', 'action', 'install', 'status'],
    ];
    const groupStatus = value => `document.querySelector('[data-g2g-status]')?.dataset.status === '${value}'`;
    const focused = selector => `document.activeElement.matches(${JSON.stringify(selector)}) && document.activeElement.checkVisibility()`;
    const closeBlock = selector => evaluate(`document.querySelector(${JSON.stringify(selector)}).open = false; true`);
    const goGate2 = async () => {
      await evaluate("document.activeElement.blur(); guruNavigateToGate('gate-2'); true");
      await waitFor("guruRenderedGateId === 'gate-2' && !!document.querySelector('[data-g2g-company]')");
    };
    const initial = await evaluate(`(() => {
      const ids = ${JSON.stringify(services)};
      const cfg = G2_SERVICE_BLOCK_CONFIGS.get(ids[0]);
      const existing = g2ServiceBlockRecord(cfg, '', true);
      existing.steps.account = { step_id: 'account', result: 'done', params: { legacy: 'сохранить' } };
      existing.values.manual = 'Сохранённая заметка';
      const before = JSON.stringify(existing);
      const marketing = g2c2Marketing(state);
      for (const entry of marketing.infra) if (['Google Analytics 4', 'Google Search Console'].includes(entry.name)) entry.status = 'not_needed';
      for (const entry of marketing.channels) if (entry.platform === 'Google Ads') entry.status = 'not_needed';
      renderGate();
      const group = document.querySelector('[data-g2g-company]');
      const blocks = ids.map(id => group.querySelector('[data-g2sb-id="' + id + '"]'));
      return {
        count: document.querySelectorAll('[data-g2g-company]').length,
        ids: blocks.map(b => [...b.querySelectorAll('[data-g2sb-step-id]')].map(r => r.dataset.g2sbStepId)),
        titles: blocks.map(b => [...b.querySelectorAll('[data-g2u-section] h4')].map(h => h.textContent)),
        numbers: blocks.map(b => [...b.querySelectorAll('.g2u-index')].map(node => node.textContent)),
        guides: blocks.every(b => [...b.querySelectorAll('[data-g2sb-step-id]')].every(r => r.querySelectorAll('.g2u-guide').length === 1 &&
          r.querySelectorAll('.g2u-guide ol > li').length >= 3 && r.querySelector('.g2u-title h5 + p') && !r.querySelector('.g2u-title small'))),
        disabled: blocks.every(b => [...b.querySelectorAll('.g2u-step-toggle')].every(c => c.disabled)),
        unique: ids.every(id => document.querySelectorAll('[data-g2sb-id="' + id + '"]').length === 1),
        retained: before === JSON.stringify(existing),
      };
    })()`);
    assert.deepEqual(initial, {
      count: 1, ids: expectedSteps,
      titles: [['1. Ресурс и веб-поток','2. Установка и проверка'],['1. Ресурс сайта','2. Подтверждение владения'],
        ['1. Источник и действия-конверсии','2. Подключение и проверка']],
      numbers: [["1.1","1.2","1.3","2.1","2.2"],["1.1","2.1"],["1.1","1.2","2.1","2.2"]],
      guides: true, disabled: true, unique: true, retained: true,
    });
    assert(await evaluate(groupStatus('not_needed')));
    assert.equal(await evaluate("document.querySelector('[data-g2g-company] [data-g2y-summary]').textContent"), '3 из 3 вне расчёта');

    const openGate0Status = async (service, title, channel = '') => {
      await evaluate(`state._gate0Open = { ...state._gate0Open, 'card-7': false };
        state._gate0SectionsOpen = { ...state._gate0SectionsOpen, company: false }; true`);
      const escaped = channel || title;
      await click(block(service) + ' [data-g2sb-progress] [data-g2-source-item="' + escaped + '"]');
      const field = channel ? 'select[data-mega-section=channels][data-mega-field=status]'
        : 'select[data-mega-section=infra][data-mega-field=status]';
      await waitFor(`guruRenderedGateId === 'gate-0' && ${focused(field)}`);
      const actual = await evaluate(`(() => {
        const current = document.activeElement;
        const d = current.dataset;
        const record = g2c2Marketing(state)[d.megaSection][Number(d.megaIdx)];
        return { name: record.name || record.platform, channel: record.type || '' };
      })()`);
      assert.deepEqual(actual, { name: title, channel });
    };
    const applyStatus = () => evaluate(`document.activeElement.value = 'works';
      document.activeElement.dispatchEvent(new Event('change', { bubbles: true })); true`);
    await openGate0Status('company-ga4', 'Google Analytics 4');
    await applyStatus();
    await goGate2();
    await waitFor(groupStatus('in_progress'));
    const ga4 = block('company-ga4');
    const account = row('company-ga4', 'account');
    const property = row('company-ga4', 'property');
    assert.equal(await evaluate(`document.querySelector(${JSON.stringify(account + ' input')}).checked`), true);
    await closeBlock(ga4 + ' [data-g2u-section="0"]');
    assert.equal(await evaluate(`document.querySelector(${JSON.stringify(property + ' input')}).checkVisibility()`), false);
    await click(ga4 + ' [data-g2sb-progress] [data-g2v-step="property"]');
    assert(await evaluate(focused(row('company-ga4','property') + ' .g2u-guide > summary')));
    await click(row('company-ga4','stream') + ' [data-passport-source="website"]');
    await waitFor(`activeView === 'project' && ${focused('[data-passport-field="website"]')}`);
    await goGate2();
    for (const id of expectedSteps[0].slice(1)) await click(row('company-ga4', id) + ' [data-g2u-mark]');
    await waitFor(groupStatus('ready'));
    assert.match(await evaluate("document.querySelector('[data-g2g-company] [data-g2y-summary]').textContent"), /1 из 1.*2 из 3 вне расчёта/);
    await click(row('company-ga4', 'check') + ' .g2u-step-toggle');
    await waitFor(groupStatus('in_progress'));
    assert.equal(await evaluate(`document.querySelector(${JSON.stringify(row('company-ga4','check') + ' [data-g2u-manual-status]')}).textContent`), 'Требует проверки');
    await click(row('company-ga4','check') + ' [data-g2u-mark]');
    await waitFor(groupStatus('ready'));

    await openGate0Status('company-gsc', 'Google Search Console');
    await applyStatus();
    await goGate2();
    const gscAdd = row('company-gsc', 'add');
    await click(gscAdd + ' [data-g2u-mark]');
    await click(gscAdd + ' [data-g2u-mark]');
    assert(await evaluate(`document.querySelector(${JSON.stringify(gscAdd + ' [data-g2u-manual-status]')}).textContent === 'Требует проверки'`));
    assert(await evaluate(`document.querySelector(${JSON.stringify(block('company-gsc') + ' [data-g2u-section-status]')}).textContent === 'В работе'`));
    assert(await evaluate(`g2s4Readiness().units.find(unit => unit.id === 'company-gsc').status === 'in_progress'`));
    for (const id of expectedSteps[1]) await click(row('company-gsc', id) + ' [data-g2u-mark]');
    await waitFor(groupStatus('ready'));

    await openGate0Status('company-google-ads', 'Google Ads', 'Display');
    await goGate2();
    await openGate0Status('company-google-ads', 'Google Ads', 'Search');
    await applyStatus();
    await goGate2();
    await closeBlock(ga4);
    await closeBlock(ga4 + ' [data-g2u-section="1"]');
    await click(row('company-google-ads', 'status') + ' .g2u-guide [data-g2v-company-target*="company-ga4"]');
    const ga4CheckGuide = row('company-ga4','check') + ' .g2u-guide';
    await waitFor(focused(ga4CheckGuide + ' > summary'));
    await click(ga4CheckGuide + ' [data-g2v-company-target*="install"]');
    const ga4Install = row('company-ga4', 'install');
    await waitFor(focused(ga4Install + ' .g2u-guide > summary'));
    await click(ga4Install + ' [data-g2v-company-back]');
    await waitFor(focused(ga4CheckGuide + ' > summary'));
    await click(row('company-ga4', 'check') + ' [data-g2v-company-back]');
    await waitFor(focused(row('company-google-ads','status') + ' .g2u-guide > summary'));
    for (const id of expectedSteps[2]) await click(row('company-google-ads', id) + ' [data-g2u-mark]');
    await waitFor(groupStatus('ready'));
    await waitFor(`${JSON.stringify(services)}.every(id => nowGuideDisplayedAllBlocks.find(item => item.id === id)?.status === 'ready')`);
    assert.equal(await evaluate(`g2s4Readiness().units.filter(unit => ${JSON.stringify(services)}.includes(unit.id) && unit.status === 'ready').length`), 3);

    await evaluate(`(() => {
      document.activeElement.blur();
      const layout = g2StepEnsure('service','company-ga4');
      layout.edits.install = { where: 'Моя инструкция по установке' };
      guruInvalidateGateViewCache();
      renderGate();
      return true;
    })()`);
    const saved = await evaluate(`(() => {
      const node = document.querySelector(${JSON.stringify(row('company-ga4','install') + ' .g2u-guide')});
      return { text: node.textContent, link: !!node.querySelector('[data-g2v-step="stream"]') };
    })()`);
    assert.match(saved.text, /Моя инструкция по установке/);
    assert(saved.link);

    await page.call('Emulation.setDeviceMetricsOverride', { width: 390, height: 844, deviceScaleFactor: 1, mobile: false });
    await evaluate(`(() => {
      const group = document.querySelector('[data-g2g-company]');
      for (const node of [group, ...group.querySelectorAll('details')]) node.open = true;
      return true;
    })()`);
    const mobile = await evaluate(`(() => {
      const group = document.querySelector('[data-g2g-company]');
      const bounds = group.getBoundingClientRect();
      return [...group.querySelectorAll('h3,h4,h5,summary,button,input.g2u-step-toggle')].filter(node => node.checkVisibility())
        .every(node => { const rect = node.getBoundingClientRect(); return rect.left >= bounds.left - 1 && rect.right <= bounds.right + 1; });
    })()`);
    assert(mobile, 'Google controls must fit at 390px');

    const timeOrigin = await evaluate('performance.timeOrigin');
    await evaluate('saveProjects(); Promise.resolve(guruQueueWorkspaceSave({durable:true})).then(()=>true)');
    await waitFor('!g2ServiceBlockPendingCommit && !g2wPendingStepSave && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size && !_guruTabDirty');
    await evaluate('void guruReloadAfterSave(); true');
    await waitFor('performance.timeOrigin !== ' + timeOrigin + ' && document.readyState === "complete" && typeof g2UnifiedBlockHtml === "function" && !document.body.inert');
    await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
    await evaluate(`(async () => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      await openProject('verification-audit-synthetic');
      activeView = 'gate'; activeGateId = 'gate-2'; nowGuideMarkWorkspaceChanged(); renderGate();
      return true;
    })()`);
    assert(await evaluate(groupStatus('ready')));
    assert.equal(await evaluate(`g2ServiceBlockRecord(G2_SERVICE_BLOCK_CONFIGS.get('company-ga4')).values.manual`), 'Сохранённая заметка');
    assert.equal(await evaluate(`g2ServiceBlockRecord(G2_SERVICE_BLOCK_CONFIGS.get('company-ga4')).steps.account.params.legacy`), 'сохранить');
    assert.deepEqual(await evaluate('auditErrors'), []);
    assert.deepEqual(page.errors, []);
    console.log('PASS Google: numbered sections and guides, exact Gate 0 and Passport fields, cross-service return, applicability, manual marks and matching progress/navigation after reopen');
    if (new URL(appUrl).port === '3000') console.log('PASS working browser ' + await evaluate('window.GURU_BUILD_INFO.version'));
  }
  async function companyLegalAi() {
    const owner = block('company-safety');
    const panel = owner + ' [data-g2l-item="legal_ai"]';
    const resultAction = owner + ' [data-g2w-verify="failed"]';
    const launch = panel + ' [data-g2l-check]';
    const reportDetails = panel + ' [data-ui-keeper-key="g2l:report:documents"]';
    const help = panel + ' [data-ui-keeper-key="g2l:check-scope"]';
    const checklist = owner + ' .g2sb-steps-more';
    const pageRecheck = owner + ' [data-g2sb-step-id="legal_privacy"] details.g2l-details [data-g2l-run]';
    const meter = owner + ' .g2u-progress';
    const cancel = panel + ' [data-gpt-request-cancel]';
    const progress = panel + ' [data-g2l-ai-progress]';
    const find = selector => `document.querySelector(${JSON.stringify(selector)})`;
    const is = value => `${find(panel)}?.dataset.g2lAiState === '${value}'`;
    const policy = 'Оператор: ООО «Синтетика». Права субъекта: доступ и удаление.';
    const before = await evaluate(`(() => {
      const record = g2wRecord(g2wDef('safety'), '', true);
      megaPlatformSetUrl('fixed','privacy','https://verify.example.test/privacy/',state);
      record.values.legacy = 'Сохранённая запись';
      record.history.push({ step_id: 'policy', result: 'pending' });
      record.verification = { result: 'passed', checked_at: '2026-01-01T00:00:00Z', source_url: 'Прежняя проверка формы' };
      for (const page of g2LegalAiPayload().pages) {
        const card = state.gates.find(g => g.id === 'gate-1').cards.find(item => item.id === page.id);
        if (card) card.pageRows = [{}];
      }
      document.activeElement.blur();
      renderGate();
      const audit = window.legalAiAudit = { actual: 0, stubbed: 0, cancelled: 0, empty: false, checks: [] };
      let mockedJob = '', mockedScope = '';
      const localFetch = window.fetch;
      window.fetch = async (input, options) => {
        const url = new URL(input, location.href);
        if (url.pathname === '/api/gpt' && url.searchParams.get('mode') === 'site-check') {
          const request = JSON.parse(options.body);
          if (request.projectId !== 'verification-audit-synthetic') throw Error('Unexpected site-check project');
          audit.checks.push(request.cookieSignals ? 'site' : 'pages');
          return Response.json({ version: 1, projectId: request.projectId, checkedAt: new Date().toISOString(),
            pages: request.urls.map(input => ({ input, url: input, code: 200, available: true,
              ...(request.cookieSignals ? { facts: { cookie: { forms: { total: 1, consent: 1, preChecked: 1 } } } }
                : { legal: { operator: true, pd: true, purposes: true, rights: true, retention: true, law152: true } }) })) });
        }
        if (url.pathname !== '/__guru-gpt-fill') return localFetch(input, options);
        if (options?.method !== 'POST') {
          const job = url.searchParams.get('progress');
          if (!mockedJob || job !== mockedJob) return localFetch(input, options);
          return Response.json({ job, known: true, percent: 45, step: 1, steps_total: 1, steps_exact: true, done: [],
            current: { label: 'Проверка критериев и соответствия · страниц 1', elapsed_ms: 1000 }, elapsed_ms: 1000, eta_ms: 2000 });
        }
        const request = JSON.parse(options.body);
        if (request.cancel_job) {
          if (request.cancel_job !== mockedJob || request.request_scope !== mockedScope) throw Error('Cancellation targeted another GPT request');
          audit.cancelled++;
          return Response.json({ cancelled: true });
        }
        if (request.domain !== 'legal_compliance' || request.mode !== 'gate0_improve' || request.project?.projectId !== 'verification-audit-synthetic')
          throw Error('Unexpected GPT request in isolated legal audit');
        const pages = request.project.pages;
        if (pages.length && pages.every(page => Array.isArray(page.sources) && page.sources.length === 0)) {
          audit.actual++;
          const response = await localFetch(input, options);
          const result = await response.clone().json();
          audit.empty = response.ok && result.legal_profile === 2 && result.model_used === false;
          return response;
        }
        audit.stubbed++;
        mockedJob = request.job;
        mockedScope = request.request_scope;
        const page = pages.find(item => item.id === 'card-29');
        const source = page?.sources.find(item => item.id === 'card-29:body' && item.text === ${JSON.stringify(policy)});
        if (!source) throw Error('Unexpected source text in synthetic legal audit');
        const quote = 'Права субъекта: доступ и удаление';
        const evidence = { source_id: source.id, start: source.text.indexOf(quote), length: quote.length };
        const reply = new Response(JSON.stringify({
          ok: true, mode: request.mode, legal_profile: 2, model_used: true, verdict: 'partial',
          summary: 'Тестовый черновик', questions: [],
          pages: [{ page_id: page.id, verdict: 'incomplete',
            criteria: [{ criterion: 'права субъекта данных', law: '152-ФЗ', status: 'present', evidence }],
            extra_missing: [], errors: [{ text: 'Тестовое замечание', law: '152-ФЗ', ...evidence }] }],
        }), { headers: { 'Content-Type': 'application/json' } });
        return new Promise((resolve, reject) => {
          const signal = options.signal;
          const abort = () => { delete window.releaseLegalAi; reject(signal.reason); };
          signal.addEventListener('abort', abort, { once: true });
          window.releaseLegalAi = () => {
            signal.removeEventListener('abort', abort);
            delete window.releaseLegalAi;
            resolve(reply);
          };
        });
      };
      const { legalAiV1, legalCheckV1, ...untouched } = record;
      return { record: untouched,
        steps: [...document.querySelectorAll('[data-g2sb-id=company-safety] [data-g2sb-step-id]')].map(node => node.dataset.g2sbStepId),
        links: [...document.querySelectorAll('[data-g2sb-id=company-safety] [data-g2l-pages] a')].map(node => node.outerHTML) };
    })()`);
    assert(before.links.length > 4);
    assert(await evaluate(is('empty')));
    assert(await evaluate(`(() => {
      const button = ${find(launch)}, heading = button.parentElement.querySelector('h5');
      return button.matches('.btn.secondary') && getComputedStyle(button).borderTopWidth !== '0px' &&
        button.parentElement.matches('.g2l-ai-head') && button.getBoundingClientRect().left > heading.getBoundingClientRect().left &&
        !${find(progress)};
    })()`), 'standard bordered AI button sits to the right in the review header');
    assert(await evaluate(`!${find(help)}.open && !${find(checklist)}.open && document.querySelectorAll(${JSON.stringify(launch)}).length === 1`));
    await click(help + ' > summary');
    await waitFor(`${find(help)}.open`);
    await evaluate('document.activeElement.select(); true');
    await evaluate(`window.originalResultAction = ${find(resultAction)}; true`);
    const beforeCount = await evaluate(`${find(meter)}.value`);
    await click(launch);
    assert(await evaluate(`${find(pageRecheck)}.disabled`), 'published page recheck disabled during the combined check');
    await waitFor(is('draft'));
    assert(await evaluate(`!${find(pageRecheck)}.disabled`), 'published page recheck enabled after the combined check');
    const afterCount = await evaluate(`({ label: ${find(checklist)}.querySelector('summary').textContent, value: ${find(meter)}.value, total: ${find(meter)}.max })`);
    assert(afterCount.value > beforeCount, 'published page verification increases the number of ready steps');
    assert.equal(afterCount.label, 'Все пункты проверки · ' + afterCount.value + ' из ' + afterCount.total);
    assert.deepEqual(await evaluate('legalAiAudit'), { actual: 1, stubbed: 0, cancelled: 0, empty: true, checks: ['site', 'pages'] });
    assert.equal(await evaluate(`g2LegalAiStore().draft.model_used`), false);
    assert(await evaluate(`${find(help)}.open && ${find(checklist)}.open && !${find(reportDetails)}.open`));
    assert(await evaluate(`${find(panel)}.textContent.includes('Галочка согласия') && g2LegalRecord().legalCheckV1.site.pages.length > 0`));
    assert.equal(await evaluate(`${find(resultAction)} === originalResultAction`), true);
    assert.equal(await evaluate(`g2LegalAiStore().confirmed`), null);
    await click(panel + ' [data-g2l-ai-confirm=done]');
    await waitFor(is('confirmed'));
    await evaluate(`(() => {
      const card = state.gates.find(g => g.id === 'gate-1').cards.find(c => c.id === 'card-29');
      card.pageRows = [{ body: ${JSON.stringify(policy)} }];
      g2LegalAiRefresh();
      return true;
    })()`);
    await waitFor(is('stale'));
    assert.equal(await evaluate(`Boolean(${find(panel + ' [data-g2l-ai-confirm=done]')})`), false);
    const beforeCancel = await evaluate('g2LegalAiStore()');
    await click(launch);
    await waitFor(`${find(progress + ' [role=progressbar]')}?.getAttribute('aria-valuenow') === '45'`);
    assert(await evaluate(`${find(progress)}.textContent.includes('Проверка критериев и соответствия') &&
      ${find(progress)}.textContent.includes('осталось ≈ 0:02') && ${find(launch)}.disabled &&
      document.activeElement === ${find(cancel)}`));
    assert(await evaluate(`(() => {
      guruGptProgressEmit({ job: 'another-request', percent: 90 });
      return ${find(progress + ' [role=progressbar]')}.getAttribute('aria-valuenow') === '45';
    })()`), 'other GPT jobs cannot update legal progress');
    await click(cancel);
    await waitFor(`!${find(progress)} && !${find(launch)}.disabled && ${find(panel)}.textContent.includes('Проверка отменена')`);
    assert(await evaluate(`document.activeElement === ${find(launch)}`));
    assert.deepEqual(await evaluate('g2LegalAiStore()'), beforeCancel, 'cancel preserves the previous conclusion and history');
    assert(await evaluate(`!${find(pageRecheck)}.disabled`), 'cancellation re-enables the published page recheck');
    await click(launch);
    await waitFor("typeof releaseLegalAi === 'function'");
    await evaluate("guruNavigateToGate('gate-3'); true");
    await waitFor("guruRenderedGateId === 'gate-3' && guruGateViewCache.has('gate-2')");
    await evaluate("releaseLegalAi(); true");
    await waitFor("!g2LegalAiPending && !g2ServiceBlockPendingCommit");
    await evaluate("guruNavigateToGate('gate-2'); true");
    await waitFor("guruRenderedGateId === 'gate-2'");
    await waitFor(is('draft'));
    assert.deepEqual(await evaluate('legalAiAudit'), { actual: 1, stubbed: 2, cancelled: 1, empty: true, checks: ['site', 'pages', 'site', 'pages', 'site', 'pages'] });
    const draft = await evaluate('g2LegalAiStore().draft');
    assert.equal(draft.summary, 'Тестовый черновик');
    assert.equal(draft.pages[0].criteria[0].quote, 'Права субъекта: доступ и удаление');
    assert.equal(await evaluate(`${find(resultAction)} === originalResultAction`), true);
    await click(panel + ' [data-g2l-ai-confirm=done]');
    await waitFor(is('confirmed'));
    const after = await evaluate(`(() => {
      const { legalAiV1, legalCheckV1, ...record } = g2LegalRecord();
      return { record,
        steps: [...document.querySelectorAll('[data-g2sb-id=company-safety] [data-g2sb-step-id]')].map(node => node.dataset.g2sbStepId),
        links: [...document.querySelectorAll('[data-g2sb-id=company-safety] [data-g2l-pages] a')].map(node => node.outerHTML) };
    })()`);
    assert.deepEqual(after, before);
    const stored = await evaluate('g2LegalAiStore()');
    assert.deepEqual(stored.history.map(item => item.kind), ['draft','confirmed']);
    await page.call('Emulation.setDeviceMetricsOverride', { width: 420, height: 920, deviceScaleFactor: 1, mobile: true });
    await click(reportDetails + ' > summary');
    assert(await evaluate(`document.documentElement.scrollWidth <= innerWidth + 2 && ${find(panel)}.scrollWidth <= ${find(panel)}.clientWidth + 2`), 'legal report fits at 420 px');
    assert.equal(await evaluate(`${find(panel + ' [data-g2l-ai-page="card-29"] [data-open-audit-page="card-29"]')}.checkVisibility()`), true);
    const link = reportDetails + ' [data-open-audit-page="card-29"]';
    await click(link);
    await waitFor("activeGateId === 'gate-1'");
    await evaluate("guruNavigateToGate('gate-2'); true");
    await waitFor(is('confirmed'));
    assert(await evaluate(`${find(reportDetails)}.open`), 'return keeps the opened document details');
    const savedChecks = await evaluate('g2LegalRecord().legalCheckV1');
    const saved = await evaluate('document.activeElement.blur(); saveProjects(); guruQueueWorkspaceSave({durable:true})');
    assert.equal(saved, true, 'durable save before opening the project in a fresh tab');
    await waitFor('!g2ServiceBlockPendingCommit && !g2wPendingStepSave && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size && !_saveTimer && !_guruTabDirty');
    assert.deepEqual(await evaluate('auditErrors'), []);
    assert.deepEqual(page.errors, []);
    page.close();
    await openAuditTab();
    await evaluate(`(async () => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      await openProject('verification-audit-synthetic');
      activeView = 'gate'; activeGateId = 'gate-2'; nowGuideMarkWorkspaceChanged(); renderGate();
      return true;
    })()`);
    assert(await evaluate(is('confirmed')));
    assert.deepEqual(await evaluate('g2LegalAiStore()'), stored);
    assert.deepEqual(await evaluate('g2LegalRecord().legalCheckV1'), savedChecks);
    assert.deepEqual(await evaluate('auditErrors'), []);
    assert.deepEqual(page.errors, []);
    console.log('PASS legal protection: standard button, collapsed sections, site → pages → AI, scoped progress and cancel, Gate 1 link, 420 px, preserved checklist, confirmed history and durable reopen');
    if (new URL(appUrl).port === '3000') console.log('PASS working browser ' + await evaluate('window.GURU_BUILD_INFO.version'));
  }
  async function stabilization() {
    await evaluate('guruScheduleDerivedRefresh();true');
    await waitFor('!guruDerivedRefreshRequired&&guruDerivedRefreshHandle===null&&guruDerivedRefreshTimer===null');
    const units = await evaluate('g2s4Readiness().units.map(({id,scope})=>[id,scope])');
    assert.equal(new Set(units.map(([id])=>id)).size, 20);
    assert.equal(units.filter(([,scope])=>scope==='company').length, 14);
    assert.equal(units.filter(([,scope])=>scope==='product').length, 6);

    const metrika = block('product-yandex-metrika');
    const landing = block('product-landing');
    const lead = block('product-lead');
    await evaluate(`(()=>{
      const p=guruV194SelectedProduct(state).id;
      Object.assign(g2MetrikaCompanyDataV374('counter'),{counterId:'1234',counterCheck:'found'});
      g2ypSaveReview('product-yandex-metrika','counter','passed',p);
      window.stableReview=JSON.stringify(g2ypRecord(p));
      return true;
    })()`);
    const guide = metrika+' [data-g2yp-step="counter"] details';
    await click(guide+' > summary');
    await waitFor(`document.querySelector(${JSON.stringify(guide)}).open`);
    await click('[data-g2mu-review="failed"][data-g2mu-step-id="s14"]');
    const result = await evaluate(`(()=>{
      const el=document.querySelector(${JSON.stringify(metrika)});
      const before=g2s4ScreenReadiness(), exact=g2s4Readiness();
      const unit=before.allUnits.find(x=>x.id==='product-yandex-metrika');
      const exported=guruExportRuntimeModelV223('gate-2').units.find(x=>x.unitId==='g2sb-product-yandex-metrika-audit-p1');
      return {model:unit.status,pill:el.querySelector(':scope > summary [data-status]').dataset.status,
        step:el.querySelector('[data-g2yp-step="counter"] [data-status]').dataset.status,
        guide:el.querySelector('[data-g2yp-step="counter"] details').open,
        summary:before.summary,exact:exact.summary,review:JSON.stringify(g2ypRecord('audit-p1')),
        originalReview:stableReview,normalized:exported?.readinessNormalizedStatus};
    })()`);
    assert.equal(result.model, 'needs_attention', 'same-paint cached product status');
    assert.equal(result.pill, 'needs_attention');
    assert.equal(result.step, 'recheck');
    assert.equal(result.guide, true);
    assert.equal(result.normalized, 'in_progress');
    assert.deepEqual(result.summary, result.exact);
    assert.equal(result.review, result.originalReview);

    assert.equal(await evaluate(`document.querySelector('${landing} [data-g2w-auto], ${landing} [data-g2w-verify]') === null`),true);
    assert.notEqual(await evaluate("g2wStatus(g2wDef('landing'),'audit-p1')"),'ready','a route URL is not sufficient');

    const indexNote = block('product-yandex-webmaster')+' input[data-g2seo-control]';
    await click(indexNote);
    await page.call('Input.insertText',{text:'Синтетическая ручная заметка'});
    await waitFor(`!g2ServiceBlockPendingCommit&&document.querySelector(${JSON.stringify(indexNote)}).value==='Синтетическая ручная заметка'`);
    assert(await evaluate(`document.activeElement===document.querySelector(${JSON.stringify(indexNote)})`),'manual indexing note keeps focus after refresh');

    const search = await evaluate(`(()=>{
      const p='audit-p1',owner=state.project.id,target=g2AutoSiteTarget(state),url=g2s4ProductUrl(p,state),at=new Date().toISOString();
      const ui=g2wmOauthUi(state),r=g2wmRecord(state,true);
      ui.info={status:'connected',userId:7,hostId:'synthetic-host',clientId:'synthetic-client',connectionId:'synthetic-connection'};
      r.webmasterReviewV2={s21:{observation:{policy:G2WM_PAGE_POLICY,projectId:owner,target,
        checkedAt:'2020-01-01T00:00:00Z',settings:g2wmDiagnosticSettings(state),
        pages:[{input:url,url,code:404,result:'failed',issues:[]}]}},
        s31:{apiObservationV1:{...ui.info,projectId:owner,target,status:'data',checkedAt:at,
          fingerprint:g2wmApiFingerprint('s31',state),values:[target],complete:true}}};
      const old=g2wmCoverage(state), stale=old.intended.some(x=>x.url===url&&x.tech!=='failed');
      const review=r.webmasterReviewV2;
      review.s31.apiObservationV1.values.push(url);
      review.s21.observation.checkedAt=at;
      review.s21.observation.pages=[{input:url,url,code:200,result:'failed',issues:[{code:'noindex',message:'Найден noindex'}]}];
      const fresh=g2wmCoverage(state), automatic=g2wmProductAutoStatus(p,state);
      delete r.webmasterReviewV2;
      return {stale,stillInSearch:fresh.intended.some(x=>x.url===url&&x.search==='in'),automatic};
    })()`);
    assert.deepEqual(search,{stale:true,stillInSearch:true,automatic:'problem'});

    const sourceLink = metrika+' a[href^="#g2sb-product-lead"]';
    await page.call('Emulation.setDeviceMetricsOverride',{width:420,height:920,deviceScaleFactor:1,mobile:true});
    await evaluate(`document.querySelector(${JSON.stringify(lead)}).open=false;true`);
    await click(sourceLink);
    await waitFor(`document.querySelector(${JSON.stringify(lead)}).open`);
    assert(await evaluate('document.documentElement.scrollWidth<=innerWidth+2'),'no horizontal viewport overflow at 420px');
    assert.equal(await evaluate('guruV194SelectedProduct(state).id'),'audit-p1');
    await evaluate(`megaPlatformSetUrl('products','audit-p1','',state);history.replaceState(null,'',location.pathname+location.search+'#%');renderGate();true`);
    await click(metrika+' [data-g2yp-open-platform]');
    await waitFor("activeGateId==='gate-0'&&document.activeElement?.dataset.megaUrlId==='audit-p1'&&document.activeElement?.dataset.megaUrlGroup==='products'");
    assert.equal(await evaluate('activeProjectId'),'verification-audit-synthetic');
    assert.equal(await evaluate('guruV194SelectedProduct(state).id'),'audit-p1');

    const saved = await evaluate(`(async()=>{
      history.replaceState(null,'',location.pathname+location.search);
      guruNavigateToGate('gate-2');
      saveState();saveProjects();await guruQueueWorkspaceSave({durable:true});
      return {store:JSON.stringify(g2ypRecord('audit-p1')),ids:state.gates.map(g=>[g.id,g.cards.map(c=>c.id)])};
    })()`);
    await evaluate('window.stableBeforeSave=1;void guruReloadAfterSave();true');
    await waitFor('!window.stableBeforeSave&&document.readyState==="complete"&&!document.body.inert');
    await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
    await evaluate('rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();true');
    await waitFor("activeProjectId==='verification-audit-synthetic'&&activeGateId==='gate-2'&&guruV194SelectedProduct(state)?.id==='audit-p1'");
    const reopened = await evaluate(`({store:JSON.stringify(g2ypRecord('audit-p1')),ids:state.gates.map(g=>[g.id,g.cards.map(c=>c.id)]),errors:auditErrors,build:GURU_BUILD_INFO.version})`);
    assert.equal(reopened.store,saved.store);
    assert.deepEqual(reopened.ids,saved.ids);
    assert.deepEqual(reopened.errors,[]);
    console.log('PASS Gate 2 synthetic: 14 company + 6 product, source propagation, evidence preserved, no duplicate check, stale URL/project isolation, current indexing evidence, native links, 420px, confirmed reopen');
    if (new URL(appUrl).port === '3000') console.log('PASS working browser ' + reopened.build);
  }
  async function openAuditTab() {
    const { targetId } = await browser.call('Target.createTarget', { url: 'about:blank', browserContextId: context });
    const tabs = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
    page = new Cdp(tabs.find(t => t.id === targetId).webSocketDebuggerUrl);
    await page.call('Page.enable'); await page.call('Runtime.enable'); await page.call('Page.bringToFront'); await page.call('Emulation.setFocusEmulationEnabled', { enabled: true });
    await page.call('Emulation.setDeviceMetricsOverride', { width: 1280, height: 1000, deviceScaleFactor: 1, mobile: false });
    await page.call('Page.addScriptToEvaluateOnNewDocument', { source: `
      window.auditErrors = [];
      addEventListener('error', event => auditErrors.push(event.message));
      addEventListener('unhandledrejection', event => auditErrors.push(String(event.reason)));
      const auditFetch = fetch.bind(window);
      window.fetch = (input, options) => {
        const url = new URL(input?.url || input, location.href);
        if (url.origin !== location.origin || url.pathname.startsWith('/api/')) throw Error('External operation in synthetic verification audit');
        if (${companyLegalAiRun} && url.pathname === '/__guru-gpt-fill' &&
          String(options?.method || input?.method || 'GET').toUpperCase() === 'POST') {
          const body = JSON.parse(options?.body || '{}');
          const pages = body.project?.pages;
          if (body.mode !== 'gate0_improve' || body.domain !== 'legal_compliance' ||
            body.project?.projectId !== 'verification-audit-synthetic' || !pages?.length ||
            !pages.every(page => Array.isArray(page.sources) && page.sources.length === 0))
            throw Error('Only the no-model legal route may reach the HTTP server in this test');
        }
        return auditFetch(input, options);
      };
    ` });
    await page.call('Page.navigate', { url: appUrl });
    await waitFor('document.readyState==="complete"&&typeof g2ypSource==="function"&&!document.body.inert');
    await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
  }
  const report = { checks: [] };
  try {
    ({ browserContextId: context } = await browser.call('Target.createBrowserContext'));
    await openAuditTab();
    await evaluate(`(()=>{
      rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();const meta={id:'verification-audit-synthetic',name:'Аудит итоговой проверки',lifecycleStatus:'active',createdAt:'2026-01-01'};
      projects=[meta];activeProjectId=meta.id;state=createFreshWorkspace(meta);
      const category=guruV189CreateCategory('Проверочная категория',state);
      for(const id of ['audit-p1','audit-p2']){guruV189CatalogItems(state).push({id,name:id,continuum:'product'});megaPlatformSetProductCategoryIds(id,[category.id],state);megaPlatformSetUrl('products',id,'https://verify.example.test/'+id+'/',state)}
      if (${landingGuidesRun || landingChecksRun}) {
        guruV189CatalogItems(state).find(item=>item.id==='audit-p1').name='Символ 2027 года «Коза»';
        megaPlatformSetUrl('products','audit-p1',${JSON.stringify(landingExampleUrl)},state);
        const card=state.gates.find(g=>g.id==='gate-1').cards.find(g1pcIsProductCard);
        card.pageRows ||= [];
        for (const product of guruV189CatalogItems(state).filter(p=>['audit-p1','audit-p2'].includes(p.id))) {
          const row=createPageStructureRow(product.name,false);
          row.catalogItemIdV189=product.id;row.categoryId=category.id;card.pageRows.push(row);
        }
      }
      state.project.gate0ScopeUiV194={selectedCategoryId:category.id,selectedProductId:'audit-p1'};
      megaPlatformSetUrl('fixed','home','https://verify.example.test/',state);
      const marketing=g2c2Marketing(state);let crm=marketing.infra.find(r=>r.name==='CRM');if(!crm)marketing.infra.push(crm={name:'CRM'});crm.status='ready';crm.comment='Tilda → Заявки';
      const fill=(unit,product='')=>{const config=G2_SERVICE_BLOCK_CONFIGS.get(unit),r=g2ServiceBlockRecord(config,product,true,state);for(const s of config.steps)r.steps[s.step_id]={step_id:s.step_id,scope:config.scope,project_id:meta.id,product_id:product,result:'done',params:{},verification_type:'self_reported_action',checked_at:'2026-11-01T00:00:00Z',source_url:''};r.comment='Ручной комментарий '+unit;return r};
      const domain=fill('company-domain');Object.assign(domain.values,{platform:'tilda',registrar:'NIC.RU',hosting:'Tilda',dnsRecord:'192.0.2.10'});
      domain.technicalSeoV1.cards['card-20'].sslV130={modelVersion:2,domain:'verify.example.test',httpsWorks:'yes',httpCode:'200',certValid:'yes',domainMatch:'yes',expiresIn:'90',chain:'trusted',evidence:'https://www.ssllabs.com/ssltest/analyze.html?d=verify.example.test'};
      domain.technicalSeoV1.cards['card-16'].redirectV130={modelVersion:3,domain:'verify.example.test',rows:redirectV130BuildRows('verify.example.test').map(r=>({...r,code:r.expectedCode,result:'ok'}))};
      fill('company-leads');for(const p of ['audit-p1','audit-p2']){fill('product-lead',p);g2wRecord(g2wDef('landing'),p,true).values.route='website'}
      g2wRecord(g2wDef('lead'),'audit-p2').steps.receive.result='pending';
      if (${productLeadRun}) {
        const goals=g2MetrikaCompanyDataV374('goals');
        Object.assign(goals.primaryGoal,{entryId:'lead-goal-a',name:'Тестовая цель А',goalId:'411'});
        goals.archivedOtherGoalsV382=[{entryId:'lead-goal-b',name:'Тестовая цель Б',goalId:'422',type:'event',condition:'test'}];
        const d=g2wDef('productGoal');
        g2MetrikaProductRowV367(g2wCard(d),'audit-p2',true).goalRefId='lead-goal-a';
      }
      if (${landingChecksRun}) for (const id of ['audit-p1','audit-p2']) {
        const fixture = fill('product-landing',id);
        for (const kind of ['meta','images','cwv']) delete fixture.steps[kind];
      }
      for(const gate of state.gates)if(gate.cards[0])gate.cards[0].notes='Сохранить '+gate.id;
      saveState();saveProjects();
      els.launcher.hidden=true;els.appShell.hidden=false;activeView='gate';activeGateId='gate-2';nowGuideMarkWorkspaceChanged();renderGate();return true;
    })()`);
    if (noProofRun) {
      await noProof();
      return;
    }
    if (landingChecksRun) {
      await landingChecks();
      return;
    }
    if (landingGuidesRun) {
      await landingGuides();
      return;
    }
    if (productLeadRun) {
      await productLead();
      return;
    }
    if (stabilizationRun) {
      await stabilization();
      return;
    }
    if (companyLeadsRun || companySafetyRun || companyGoogleRun || companyLegalAiRun) {
      if (companyLegalAiRun) await companyLegalAi();
      else if (companyGoogleRun) await companyGoogle();
      else if (companySafetyRun) await companySafety();
      else await companyLeads();
      return;
    }
    // A fresh category updates derived Gate 1 evidence asynchronously on the
    // unchanged app too. Complete that setup before taking immutable snapshots.
    await evaluate('guruScheduleDerivedRefresh();true');
    await waitFor('!guruDerivedRefreshRequired&&guruDerivedRefreshHandle===null&&guruDerivedRefreshTimer===null');
    await evaluate(`(()=>{window.auditIds=state.gates.map(g=>[g.id,g.cards.map(c=>c.id)]);window.auditNotes=state.gates.map(g=>[g.id,g.cards[0]?.notes]);window.auditArchive=JSON.stringify(g2SeoGate1(state).cards.filter(c=>G2_SEO_ARCHIVED_IDS.has(c.id)));return true})()`);
    // Render actual app instructions for distinct synthetic source contexts;
    // every variant starts from the same immutable fixture, never user storage.
    await evaluate('window.standardOriginalWorkspace=state;true');
    for(const variant of [
      {platform:'tilda',hosting:'Tilda',ns:'ns3-l2.nic.ru ns4-l2.nic.ru ns8-l2.nic.ru',dns:'nic'},
      {platform:'tilda',hosting:'',ns:'ns1.tildadns.com ns2.tildadns.com',dns:'tilda'},
      {platform:'wordpress',hosting:'External Hosting',ns:'ns1.other.example.test ns2.other.example.test',dns:'other'},
    ]){
      const observed=await evaluate(`(()=>{state=structuredClone(standardOriginalWorkspace);const r=g2wRecord(g2wDef('domain'));Object.assign(r.values,{platform:${JSON.stringify(variant.platform)},hosting:${JSON.stringify(variant.hosting)}});r.verification={source_url:'NS: '+${JSON.stringify(variant.ns)},checked_at:'2026-11-01T00:00:00Z',result:'failed'};renderGate();const before=JSON.stringify(state.gates),b=document.querySelector('[data-g2sb-id="company-domain"]'),c=g2c2DomainInstructionContext(state);const out={dns:c.dns,guide:b.querySelector('[data-g2sb-step-id="dns_set"] .g2u-guide-content').textContent,https:b.querySelector('[data-g2sb-step-id="https"] .g2u-guide-content').textContent,footer:b.querySelector('.g2w-verify').textContent,sections:[...b.querySelectorAll('[data-g2sb-step-id]')].map(n=>n.querySelectorAll('[data-g2-instruction-section]').length),readOnly:before===JSON.stringify(state.gates)};return out})()`);
      assert.equal(observed.dns,variant.dns);assert(observed.readOnly);assert(observed.sections.every(n=>n===3));
      for(const term of ['Активные услуги → Домены','DNS-хостинг → Управление DNS-зонами','DNS управляется через Тильду','другие или смешанные','не ограничивают выбор'])assert(observed.guide.includes(term),variant.dns+term);
      assert(!observed.guide.includes('Операции → Изменение данных'));assert(!observed.guide.includes('существующем комментарии'));
      assert.equal(observed.https.includes('Настройки сайта → SEO → Настройка HTTPS'),variant.platform==='tilda');
      if(variant.platform==='tilda')assert(observed.footer.includes('tilda.cc/login'));else assert(!observed.footer.includes('Откройте https://tilda.cc/login'));
      const selector='[data-g2sb-id="company-domain"] [data-g2sb-step-id="dns_set"] [data-g2-instruction-section="how"]>summary';
      await click(selector);assert.equal(await evaluate(`document.querySelector(${JSON.stringify(selector)}).parentElement.open`),true);
    }
    await evaluate('state=standardOriginalWorkspace;delete window.standardOriginalWorkspace;renderGate();true');
    const cover = await evaluate(`[...document.querySelectorAll('[data-g2v-owner]')].map(n=>({
      owner:n.dataset.g2vOwner,inputs:n.querySelectorAll('[data-g2w-source],[data-g2vk-final-source]').length
    }))`);
    assert(cover.length>=3 && cover.every(n=>n.owner&&n.inputs===0));
    const guideCoverage = cover;
    const beforeGuides=await evaluate('JSON.stringify(state.gates)');
    for(const owner of ['company-domain','product-lead','company-vk']){
      if(!guideCoverage.some(n=>n.owner===owner))continue;
      for(const [index,section]of ['what','how','check'].entries()){
        const selector='[data-g2v-owner="'+owner+'"] [data-g2v-section="'+section+'"]>summary';
        const toggle=async()=>{if(index===0)await click(selector);else{await evaluate(`(()=>{const n=document.querySelector(${JSON.stringify(selector)});for(let p=n;p;p=p.parentElement)if(p.matches('details')&&p!==n.parentElement)p.open=true;n.focus();return true})()`);for(const type of ['keyDown','keyUp'])await page.call('Input.dispatchKeyEvent',{type,key:index===1?'Enter':' ',code:index===1?'Enter':'Space',windowsVirtualKeyCode:index===1?13:32,...(type==='keyDown'&&index===1?{text:'\r'}:{})})}};
        const visible=()=>evaluate(`(()=>{const n=document.querySelector(${JSON.stringify(selector)}).parentElement;return{open:n.open,visible:n.querySelector(':scope>div').checkVisibility()}})()`);
        await toggle();let v=await visible();assert(v.open&&v.visible,owner+section+' open');await toggle();v=await visible();assert(!v.open&&!v.visible,owner+section+' closed');await toggle();
      }
    }
    const afterGuides=await evaluate('JSON.stringify(state.gates)');
    if(afterGuides!==beforeGuides){
      const a=JSON.parse(beforeGuides),b=JSON.parse(afterGuides),diff=[];
      const walk=(x,y,path)=>{if(JSON.stringify(x)===JSON.stringify(y))return;if(!x||!y||typeof x!=='object'||typeof y!=='object'){diff.push({path,before:JSON.stringify(x)?.slice(0,130),after:JSON.stringify(y)?.slice(0,130)});return}for(const k of new Set([...Object.keys(x),...Object.keys(y)]))walk(x[k],y[k],path+'.'+k)};walk(a,b,'gates');
      throw Error('Guide data changed '+JSON.stringify(diff.slice(0,20)));
    }
    const domainBlock='[data-g2sb-id="company-domain"]';
    await click(domainBlock+' [data-g2v-step="https"]');
    assert.equal(await evaluate(`document.querySelector('[data-g2sb-id="company-domain"] [data-g2sb-step-id="https"] .g2u-guide').open`),true);
    await click(domainBlock+' [data-g2v-back]');
    assert.equal(await evaluate(`document.activeElement.matches('[data-g2sb-id="company-domain"] [data-g2w-verify]')`),true,'back focuses a confirmation action');
    const contexts=await evaluate(`(()=>{const config=G2_SERVICE_BLOCK_CONFIGS.get('product-landing'),r=g2wRecord(g2wDef('landing'),'audit-p2'),old=r.values.route;r.values.route='messenger';const a=g2ResultVerificationGuide(config,'audit-p1'),b=g2ResultVerificationGuide(config,'audit-p2');r.values.route=old;const before=JSON.stringify(state.gates);for(const d of G2W_CARDS){const c=[...G2_SERVICE_BLOCK_CONFIGS.values()].find(c=>c.wizardUnitId===d.id)||{id:'wizard-'+d.id,wizardUnitId:d.id,title:d.title};g2ResultVerificationParts(c,d.scope==='product'?'audit-p1':'',state)}return{a:a.context,b:b.context,expected:b.expected,noWrites:before===JSON.stringify(state.gates)}})()`);
    assert(contexts.a.includes('audit-p1')&&!contexts.a.includes('audit-p2'));assert(contexts.b.includes('audit-p2')&&contexts.b.includes('мессенджер'));assert(contexts.noWrites,'all family renderers are read-only on actual app');
    report.checks.push('all final footers3sections,no duplicate controls,native mouse/keyboard,step navigation/return,platform refresh retains typed evidence,scope-safe read-only context');
    assert.equal(await evaluate(`document.querySelector('[data-g2vk-final-result="passed"]').disabled`),true,'VK keeps its prerequisite guard');
    await click('[data-g2vk-final-result="failed"]');
    const vkFirst = await evaluate('g2VkRecord().verification');
    assert.equal(vkFirst.result,'failed');assert(!Object.hasOwn(vkFirst,'source_url'));
    await click('[data-g2vk-final-result="failed"]');
    assert.deepEqual(await evaluate('g2VkRecord().history.at(-1)'),vkFirst);
    report.checks.push('VK custom final native negative/recheck,date,history and positive prerequisite guard');

    const initialDomain = await inspect('domain'), initialCrm = await inspect('crm'), initialLead = await inspect('lead', 'audit-p1');
    assert(initialDomain.can && initialCrm.can, JSON.stringify({ initialDomain, initialCrm }));
    assert.notEqual(initialDomain.status, 'ready'); assert.notEqual(initialCrm.status, 'ready'); assert.equal(initialLead.can, true); assert.equal(initialLead.status,'ready');
    await confirm('company-domain', 'passed');
    assert.equal((await inspect('domain')).status, 'ready', 'SSL facts plus steps still need final confirmation');
    await confirm('company-leads', 'passed');
    const passedCrm = await inspect('crm'); assert.equal(passedCrm.status, 'ready', JSON.stringify(passedCrm));
    await confirm('company-leads', 'failed');
    const failedCrm = await inspect('crm'); assert.equal(failedCrm.status, 'problem'); assert.deepEqual(failedCrm.history.at(-1), passedCrm.verification);
    assert.equal(passedCrm.badge,'Готово');assert.equal(failedCrm.badge,'Проблема');
    assert(passedCrm.gate.ready>failedCrm.gate.ready&&failedCrm.gate.problem>passedCrm.gate.problem,'native outcome changes actual Gate readiness counts');
    await confirm('company-leads', 'passed');
    assert.equal((await inspect('crm')).status, 'ready');
    report.checks.push('company domain/CRM all-steps-not-ready,manual confirmations without report input,native pass/fail/reconfirm,actual badges/Gate readiness counts and exact history');
    await confirm('product-lead', 'passed');
    const firstLead = await inspect('lead', 'audit-p1'); assert.equal(firstLead.status, 'ready');
    assert.notEqual((await inspect('lead', 'audit-p2')).status, 'ready');
    assert.deepEqual(await evaluate(`(()=>{const s=g2ypSource('audit-p1');return{passed:s.leadPassed,evidence:Object.hasOwn(s,'leadEvidence')}})()`), { passed: true, evidence: false });
    await selectProduct('audit-p2');
    await waitFor(`document.querySelector('[data-g2sb-id="product-lead"]')?.dataset.g2sbProductId==='audit-p2'`);
    await click('[data-g2sb-id="product-lead"] input[data-g2sb-step="receive"]');
    await confirm('product-lead', 'passed');
    assert.deepEqual((await inspect('lead', 'audit-p1')).verification, firstLead.verification, 'other product proof retained');
    await confirm('product-lead', 'failed');
    assert.equal((await inspect('lead', 'audit-p2')).status, 'problem');
    assert.equal((await inspect('lead', 'audit-p1')).status, 'ready');
    assert.equal(await evaluate(`g2ypSource('audit-p2').leadPassed`), false);
    await confirm('product-lead', 'passed');
    const beforeStale = await inspect('lead', 'audit-p1');
    await evaluate(`(()=>{document.activeElement?.blur();g2c2Marketing(state).infra.find(r=>r.name==='CRM').comment='Tilda → Заявки: изменённый источник';nowGuideMarkWorkspaceChanged();g2wRefresh({changedCardId:'crm'});return true})()`);
    const stale = await inspect('lead', 'audit-p1'); assert.notEqual(stale.status, 'ready'); assert.deepEqual(stale.verification, beforeStale.verification);
    assert(stale.label.includes('требуется повторная проверка')); assert.equal(await evaluate(`g2ypSource('audit-p1').leadPassed`), false);
    await confirm('company-leads', 'passed');
    for (const id of ['open','action','receive','source','compare'])
      await click('[data-g2sb-id="product-lead"] input[data-g2sb-step="'+id+'"]');
    await confirm('product-lead', 'passed');
    report.checks.push('two product scopes,native proof outcomes,company dependency,stale fingerprints and Yandex leadPassed without a report link');
    await selectProduct('audit-p1');
    await waitFor(`document.querySelector('[data-g2sb-id="product-lead"]')?.dataset.g2sbProductId==='audit-p1'`);
    assert.equal(await evaluate(`Boolean(document.querySelector('[data-g2sb-id="product-lead"] [data-g2w-source]'))`), false);
    const saved = await evaluate(`(async()=>{document.activeElement?.blur();g2wFlushPendingStepSave(true);g2ServiceBlockFlushCommit(false);await guruFlushUiPreferenceSave({cloud:false,synchronous:true});if(await guruPersistStateFast({durable:true,cloud:false})!==true)throw Error('Save failed');return ['domain','crm','vk','lead'].flatMap(id=>(id==='lead'?['audit-p1','audit-p2']:['']).map(p=>({id,p,value:JSON.stringify(id==='vk'?g2VkRecord():g2wRecord(g2wDef(id),p))})))})()`);
    await evaluate(`(async()=>{await openProject(activeProjectId);guruNavigateToGate('gate-2');return true})()`);
    await waitFor('guruRenderedGateId==="gate-2"');
    for (const row of saved) assert.equal(await evaluate(row.id==='vk'?'JSON.stringify(g2VkRecord())':`JSON.stringify(g2wRecord(g2wDef(${JSON.stringify(row.id)}),${JSON.stringify(row.p)}))`), row.value, row.id + row.p + ' durable reopening');
    assert.deepEqual(await evaluate('state.gates.map(g=>[g.id,g.cards.map(c=>c.id)])'), await evaluate('auditIds'));
    assert.deepEqual(await evaluate('state.gates.map(g=>[g.id,g.cards[0]?.notes])'), await evaluate('auditNotes'));
    assert.equal(await evaluate('JSON.stringify(g2SeoGate1(state).cards.filter(c=>G2_SEO_ARCHIVED_IDS.has(c.id)))'), await evaluate('auditArchive'));
    const exported = await evaluate(`(()=>{const before=JSON.stringify(state),p=guruExportProjectPayloadV223(),w=p.workspace;const r=(id,product='')=>{if(id==='vk')return g2VkRecord(w);const d=g2wDef(id),c=w.gates.find(g=>g.id==='gate-2').cards.find(c=>c.id===d.cardId);return product?c.fields.g2SetupWizardV1.byProduct[product]:c.fields.g2SetupWizardV1.company};return{readOnly:before===JSON.stringify(state),records:['domain','crm','vk','lead'].flatMap(id=>(id==='lead'?['audit-p1','audit-p2']:['']).map(product=>({id,p:product,value:JSON.stringify(r(id,product))}))),units: guruExportRuntimeModelV223('gate-2').units.map(u=>({id:u.unitId,status:u.readinessStatus}))}})()`);
    assert(exported.readOnly, 'export is read-only'); assert.deepEqual(exported.records, saved, 'export retains exact verification/history/evidence');
    assert.equal(exported.units.find(u => u.id === 'g2sb-company-leads')?.status, 'ready');
    assert(exported.units.some(u => u.id === 'g2sb-product-lead-audit-p1'),'selected product export unit exists');
    assert.notEqual(exported.units.find(u => u.id === 'g2sb-product-lead-audit-p1')?.status, 'ready');
    report.checks.push('retired proof field absent,durable exact records/history,Gate/card IDs/archive/manual notes,read-only full export and readiness units');
    await page.call('Emulation.setDeviceMetricsOverride',{width:420,height:900,deviceScaleFactor:1,mobile:false});
    await evaluate(`(()=>{const f=document.querySelector('[data-g2sb-id="company-domain"] .g2w-verify');for(let p=f;p;p=p.parentElement)if(p.matches('details'))p.open=true;for(const d of f.querySelectorAll('[data-g2v-section]'))d.open=true;f.scrollIntoView({block:'start',behavior:'instant'});return true})()`);
    const narrow=await evaluate(`(()=>{const nodes=[...document.querySelectorAll('[data-g2v-owner]')];return{overflow:document.documentElement.scrollWidth>innerWidth,owners:nodes.length,bad:nodes.flatMap(f=>[...f.querySelectorAll('input,button,summary')].filter(n=>n.checkVisibility()).map(n=>{const b=n.getBoundingClientRect(),p=f.getBoundingClientRect();return b.left<p.left-1||b.right>p.right+1})).filter(Boolean).length}})()`);
    assert.equal(narrow.overflow,false);assert.equal(narrow.bad,0,'footer controls/summaries fit narrow containers');
    report.checks.push('420px final confirmation layout without overflow');
    if (process.env.GURU_VERIFICATION_PNG) {
      await evaluate(`(()=>{const n=document.querySelector('[data-g2sb-id="company-domain"] .g2w-verify');for(let p=n;p;p=p.parentElement)if(p.matches('details'))p.open=true;n.scrollIntoView({block:'center',behavior:'instant'});return true})()`);
      const r = await page.call('Page.captureScreenshot', { format: 'png' }); writeFileSync(process.env.GURU_VERIFICATION_PNG, Buffer.from(r.data, 'base64'));
    }
    assert.deepEqual(await evaluate('auditErrors'), []); assert.deepEqual(page.errors, []);
    report.build = await evaluate('window.GURU_BUILD_INFO.version'); report.ok = true; report.decision = 'GUIDED: existing confirmation/storage/readiness preserved';
    if (process.env.GURU_VERIFICATION_OUTPUT) writeFileSync(process.env.GURU_VERIFICATION_OUTPUT, JSON.stringify(report, null, 2));
    console.log('PASS verification browser ' + report.build + ' ' + report.checks.join('; '));
    if (new URL(appUrl).port === '3000') console.log('PASS working browser ' + report.build);
  } finally { if (context) await browser.call('Target.disposeBrowserContext', { browserContextId: context }); page?.close(); browser.close(); }
}

nodeChecks();
guidanceNodeChecks();
retiredSourceChecks();
landingGuideChecks();
landingCheckNode();
if (browserRun) await runBrowser();

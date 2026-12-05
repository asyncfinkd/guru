import assert from 'node:assert/strict';
import vm from 'node:vm';
const protectionBrowser=process.env.GURU_DOMAIN_PROTECTION_BROWSER==='1'||process.env.GURU_GATE2_PROTECTION_BROWSER==='1';
const legacyBrowser=process.env.GURU_UNIFIED_LEGACY_BROWSER==='1';
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';

const fixture = legacyBrowser ? JSON.parse(readFileSync(process.env.GURU_GATE2_FIXTURE || '/Users/vl/Downloads/gate-2.json', 'utf8')) : null;
const browserPort = process.env.GURU_CHROME_DEBUG_PORT || '39590';
const appUrl = process.env.GURU_APP_URL || 'http://127.0.0.1:41323/';
const projectId = 'gate2-unified-domain-isolated';
const folder = 'artifacts/gate2-unified-domain';
if(legacyBrowser)mkdirSync(folder, { recursive: true });
class Cdp {
  constructor(url) {
    this.socket = new WebSocket(url); this.id = 0; this.pending = new Map(); this.errors = [];
    this.ready = new Promise((resolve, reject) => {
      this.socket.addEventListener('open', resolve, { once: true });
      this.socket.addEventListener('error', reject, { once: true });
    });
    this.socket.addEventListener('message', event => {
      const message = JSON.parse(event.data);
      if (message.method === 'Runtime.exceptionThrown') this.errors.push(message.params.exceptionDetails.exception?.description || message.params.exceptionDetails.text);
      const pending = this.pending.get(message.id); if (!pending) return;
      this.pending.delete(message.id); clearTimeout(pending.timer);
      if (message.error) pending.reject(new Error(message.error.message)); else pending.resolve(message.result);
    });
  }
  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      const id = ++this.id;
      const timer = setTimeout(() => { this.pending.delete(id); reject(new Error(`CDP timeout: ${method}`)); }, 60000);
      this.pending.set(id, { resolve, reject, timer });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }
  close() { this.socket.close(); }
}


function protectionNodeChecks() {
  const companies=readFileSync('gate2-company-services.js','utf8'),service=readFileSync('gate2-service-block.js','utf8'),seo=readFileSync('gate2-technical-seo.js','utf8'),app=readFileSync('app.js','utf8');
  const between=(text,start,end)=>text.slice(text.indexOf(start),text.indexOf(end,text.indexOf(start)));
  const escape=s=>String(s??'').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
  const c={URL,structuredClone,state:{project:{home:'https://site.example.test/',platform:'tilda'},domain:{values:{registrar:'NIC.RU',hosting:'Tilda'},comment:''}},
    g2wRecord:(_d,_p,_create,w)=>{assert(!_create);return w.domain||null},
    megaPlatformUrl:(_g,_id,w)=>w.project.home,g2wPlatform:w=>(w||c.state).project.platform,guruGateLabel:()=> 'Gate0',
    g2wDef:()=>({steps:['address','platform','provider','dns_source','dns_set','open','https','redirect'].map(id=>[id,id])}),
    g2StepSaved:(_kind,_id,_p,w)=>w.layout||null,escapeHtml:escape,escapeAttr:escape,
    REDIRECT_V130_INSTRUCTION:'unchanged',REDIRECT_V130_MODEL_VERSION:3,SSL_V130_MODEL_VERSION:2,SSL_V130_INSTRUCTION:'unchanged',guruReadinessValue(){},
    g2SeoGate1:w=>w.gates.find(g=>g.id==='gate-1')};
  vm.createContext(c);
  vm.runInContext(service.slice(0,service.indexOf('function g2ServiceBlockEnsureCard'))+companies.slice(0,companies.indexOf('g2ServiceBlockRegister({\n  id: "company-webmaster"')),c);
  vm.runInContext(between(service,'function g2UnifiedGuideText(','function g2WebmasterGuideHtml(')+between(service,'function g2UnifiedInstructionSectionsHtml(','function g2UnifiedCardPanelHtml('),c);
  vm.runInContext(between(app,'function redirectV130NormalizeDomain(','function redirectV130RowHtml(')+between(app,'function sslV130NormalizeDomain(','function sslV130FieldClass(')+between(app,'function sslV130Checks(','function sslV130ExpiresHint(')+between(seo,'function g2SeoCanInheritCheckDomain(','function g2SeoProject('),c);
  const config=vm.runInContext('G2_SERVICE_BLOCK_CONFIGS.get("company-domain")',c);
  assert.equal(config.steps.length,8);assert.equal(config.steps[6].step_id,'https');assert.equal(config.steps[7].step_id,'redirect');
  const labels=['Что сделать (инструкция)','Где нажать / Как проверить (инструкция)','Сверка (инструкция)'];
  for(const id of ['address','platform','provider','dns_source','dns_set','open','https','redirect']){
    const sections=c.g2c2DomainProtectionSections(id,c.state);assert.deepEqual(Array.from(sections,s=>s.title),labels);
    const html=c.g2UnifiedInstructionSectionsHtml(config,{step_id:id},sections);
    assert.equal((html.match(/data-g2-instruction-section=/g)||[]).length,3);
    assert(!html.includes('<input'));assert(!html.includes('<select'));assert(html.includes('site.example.test'));
  }
  const ssl=JSON.stringify(c.g2c2DomainProtectionSections('https',c.state)),rdr=JSON.stringify(c.g2c2DomainProtectionSections('redirect',c.state));
  for(const href of ['https://help-ru.tilda.cc/https','https://help-ru.tilda.cc/customdomain','https://help-ru.tilda.cc/tilda-dns','https://help-ru.tilda.cc/dns','https://help-ru.tilda.cc/search-engine','https://developer.chrome.com/docs/devtools/network/reference','https://developer.chrome.com/docs/devtools/security','https://developers.google.com/search/docs/crawling-indexing/301-redirects','https://www.nic.ru/help/chasto-zadavaemye-voprosy-o-dns_7967.html','https://yandex.ru/support/webmaster/ru/yandex-indexing/https-migration','https://www.yandex.ru/support/webmaster/ru/indexing-options/server-response'])assert((ssl+rdr).includes(href),href);
  assert(ssl.includes('SSL Labs')&&ssl.includes('Trusted')&&ssl.includes('5–30'));
  const fields=['domain','httpsWorks','httpCode','certValid','domainMatch','expiresIn','chain','evidence'];
  const beforeHelp=JSON.stringify(c.state),help=c.g2c2DomainProtectionFieldHelp(c.state);
  assert.deepEqual(Object.keys(help),fields);
  for(const key of fields){assert(help[key].text.length>90,key);assert(new URL(help[key].href).protocol==='https:',key)}
  assert.equal(JSON.stringify(c.state),beforeHelp,'help does not write results');
  for(const term of ['Option + Command + I','Privacy and security','View certificate','Subject Alternative Name','Not After','Preserve log','Status Code','Настройка HTTPS','Не проверено','Не задано'])assert((ssl+JSON.stringify(help)).includes(term),term);
  for(const term of ['Редиректы страниц (Code 301)','Старый адрес страницы','Location','308','307 Internal Redirect','старый→новый'])assert(rdr.includes(term),term);
  assert(help.expiresIn.text.includes('не вводите 0'));assert(help.evidence.text.includes('Главная страница'));
  const guidedFields=fields.slice(2);
  for(const field of guidedFields){assert.deepEqual(Array.from(help[field].sections,n=>n.title),labels);assert(help[field].sections[1].ordered.length>=7);assert(help[field].sections[2].bullets.length>=3)}
  const allHelp=JSON.stringify(help);
  for(const term of ['Disable cache','Clear network log','Command + R','Doc','match.html','Request URL','304','304 — разрешено использовать кешированную копию, это не неисправность сайта','Placeholder','Hostname','Submit','Do not show the results on the boards','Assessed on','Alternative names','Common Name','Chain issues','Incomplete','Valid until','часовой пояс','Учебный пример','наименьший','перепроверьте'])assert(allHelp.includes(term),term);
  for(const href of ['https://github.com/ssllabs/research/wiki/SSL-Server-Rating-Guide','https://github.com/ssllabs/research/wiki/SSL-and-TLS-Deployment-Best-Practices','https://www.rfc-editor.org/rfc/rfc9110.html#section-15'])assert(allHelp.includes(href),href);
  assert.equal(Object.values(help).filter(n=>n.shared).length,1,'only one shared SSL Labs setup');
  assert.equal((allHelp.match(/Нажмите Submit/g)||[]).length,1);
  assert.equal((ssl.match(/Нажмите Submit/g)||[]).length,0,'step guide does not duplicate SSL Labs setup');
  assert(!ssl.includes('либо конечный ответ не200'));assert(ssl.includes('304 — ответ о кеше, не неисправность сайта'));
  for(const field of guidedFields){assert(help[field].sections[1].ordered[0].includes('Если они различаются, остановите перенос фактов'),'saved-domain mismatch prerequisite '+field)}
  assert(!allHelp.includes('из поля GURU «Проверяемый домен» (пример'));

  assert(guidedFields.filter(f=>help[f].sections[1].sharedLink).length===4);
  c.g2SeoSnapshot=()=>({https:'problem',redirect:'in_progress'});
  let facts={};c.g2SeoStore=()=>({cards:{'card-20':{sslV130:facts}}});
  vm.runInContext(between(seo,'function g2SeoDomainUiStatus(','const G2_SEO_STEPS'),c);
  assert.equal(c.g2SeoDomainUiStatus('https'),'not_started');
  for(const f of [{expiresIn:''},{httpsWorks:'yes'},{expiresIn:'unknown'}]){facts=f;assert.equal(c.g2SeoDomainUiStatus('https'),'not_started')}
  for(const f of [{httpsWorks:'no'},{certValid:'no'},{domainMatch:'no'},{chain:'problem'},{httpCode:'404'},{expiresIn:'0'},{expiresIn:'-1'}]){facts=f;assert.equal(c.g2SeoDomainUiStatus('https'),'problem')}
  c.g2SeoSnapshot=()=>({https:'ready',redirect:'in_progress'});assert.equal(c.g2SeoDomainUiStatus('https'),'ready');assert.equal(c.g2SeoDomainUiStatus('redirect'),'in_progress');

  const initial=JSON.stringify(c.state),dns=()=>c.g2c2DomainProtectionSections('dns_set',c.state),dnsText=()=>JSON.stringify(dns());
  assert(dnsText().includes('Активные услуги → Домены'));assert(dnsText().includes('столбце DNS'));assert(dnsText().includes('DNS-хостинг → Управление DNS-зонами'));assert(dnsText().includes('DNS-Премиум → Панель управления'));assert(!dnsText().includes('Операции → Изменение данных'));
  assert(dnsText().includes('NS: '));assert(dnsText().includes('ns1.tildadns.com'));assert(dnsText().includes('другие или смешанные'));assert.equal(JSON.stringify(c.state),initial,'instruction context is read-only');
  c.state.domain.comment='NS: ns3-l2.nic.ru ns4-l2.nic.ru ns8-l2.nic.ru';assert.equal(c.g2c2DomainInstructionContext(c.state).dns,'nic');assert(dnsText().includes('Выгрузить зону'));assert(dnsText().includes('Если текущие NS — ns1.tildadns'),'live Tilda branch survives stale NIC notes');
  c.state.domain.verification={source_url:'https://proof.example.test/report; NS: ns1.tildadns.com ns2.tildadns.com; Домен: site.example.test; Дата: 2026-11-22'};assert.equal(c.g2c2DomainInstructionContext(c.state).dns,'tilda','single-line native proof format');delete c.state.domain.verification;
  c.state.domain.comment='NS: ns1.tildadns.com ns2.tildadns.com';assert.equal(c.g2c2DomainInstructionContext(c.state).dns,'tilda');assert(dnsText().includes('DNS управляется через Тильду'));assert(dnsText().includes('DNS-хостинг → Управление DNS-зонами'),'live NIC branch survives stale Tilda notes');
  c.state.domain.comment='NS: ns1.tildadns.com ns8-l2.nic.ru';assert.equal(c.g2c2DomainInstructionContext(c.state).dns,'other');assert(dnsText().includes('Сохранённые NS выше могут устареть'),'all branches remain conditional');
  c.state.domain.comment='Старый IP не является NS';assert.equal(c.g2c2DomainInstructionContext(c.state).dns,'unknown');
  c.state.domain.values.hosting='';assert(c.g2c2DomainProtectionSections('https',c.state)[1].ordered.join(' ').includes('tilda.cc/login'));assert(c.g2c2DomainAccessActions(c.state).join(' ').includes('не экспортирован'));
  c.state.domain.values.hosting='External Hosting';assert(!c.g2c2DomainProtectionSections('https',c.state)[1].ordered.join(' ').includes('Настройки сайта → SEO → Настройка HTTPS'));assert(!c.g2c2DomainProtectionSections('redirect',c.state)[1].ordered.join(' ').includes('Редиректы для WWW, HTTPS'));
  c.state.domain.values.hosting='Tilda';
  c.state.project.platform='other';assert(!c.g2c2DomainProtectionSections('https',c.state)[1].ordered.join(' ').includes('Настройка HTTPS'));
  assert(c.g2c2DomainProtectionSections('https',c.state)[1].ordered.join(' ').includes('фактического хостинга'));
  c.state.project.home='https://www.shop.example.test/a?b=1';assert.equal(c.g2c2DomainProtectionTarget(c.state).main,'https://www.shop.example.test/');assert.equal(c.g2c2DomainProtectionTarget(c.state).variants.length,4);assert(!c.g2c2DomainProtectionTarget(c.state).variants.join().includes('www.www.'));
  c.state.project.home='javascript:alert(1)';assert.equal(c.g2c2DomainProtectionTarget(c.state),null);
  c.state.project.home='https://new.example.test/';
  c.state.layout={edits:{https:{what:'custom action',where:'custom path',how:'custom check',troubleshooting:'custom failure',reconciliation:'custom comparison',source_url:'https://proof.example.test/manual'}}};
  const custom=c.g2UnifiedInstructionSectionsHtml(config,{step_id:'https'},c.g2c2DomainProtectionSections('https',c.state));
  for(const x of Object.values(c.state.layout.edits.https))assert(custom.includes(x),x);
  c.state.layout.edits.https.where='<img src=x onerror=alert(1)>';
  assert(!c.g2UnifiedInstructionSectionsHtml(config,{step_id:'https'},c.g2c2DomainProtectionSections('https',c.state)).includes('<img'));
  const blank={project:{home:'https://new.example.test/'},gates:[{id:'gate-1',cards:[{id:'card-20',sslV130:{}},{id:'card-16',redirectV130:{modelVersion:3,domain:'',rows:[]}}]}]};
  const original=JSON.stringify(blank),view=structuredClone(blank);c.g2SeoInheritCompanyDomain(view);
  assert.equal(JSON.stringify(blank),original);assert.equal(view.gates[0].cards[0].sslV130.domain,'new.example.test');assert.equal(view.gates[0].cards[1].redirectV130.rows.length,4);
  assert.equal(c.sslV130IsCorrect(view.gates[0].cards[0]),false,'inherited domain alone is not ready');
  const unsafe=structuredClone(blank),card=unsafe.gates[0].cards[0];card.sslV130={domain:'',httpsWorks:'yes',httpCode:'200',certValid:'yes',domainMatch:'yes',expiresIn:'90',chain:'trusted',evidence:'https://www.ssllabs.com/ssltest/analyze.html?d=old.example'};
  unsafe.gates[0].cards[1].redirectV130.rows=[{variant:'https://old.example/',code:'200',result:'ok',comment:'keep'}];
  const prior=JSON.stringify(unsafe);c.g2SeoInheritCompanyDomain(unsafe);assert.equal(JSON.stringify(unsafe),prior,'unowned results are not normalized or inherited');assert.equal(c.sslV130IsCorrect(card),false,'old proof must not validate new domain');
  assert.equal(c.g2SeoCanInheritCheckDomain('https',null),true);
  console.log('PASS protection instructions: 8 stable steps,3 disclosures,11 official sources,8 field hints,unknown vs observed error badge,Tilda/other,WWW,URL safety,all custom edits,private domain inheritance and old-proof rejection');
}
if(!legacyBrowser){protectionNodeChecks();if(!protectionBrowser)process.exit(0);await runProtectionBrowser();process.exit(0);}

async function runProtectionBrowser(){
  const version=await(await fetch(`http://127.0.0.1:${browserPort}/json/version`)).json(),browser=new Cdp(version.webSocketDebuggerUrl);
  let page,context;
  const evaluate=async expression=>{const r=await page.call('Runtime.evaluate',{expression,awaitPromise:true,returnByValue:true});if(r.exceptionDetails)throw Error(r.exceptionDetails.exception?.description||r.exceptionDetails.text);return r.result.value};
  const wait=ms=>new Promise(r=>setTimeout(r,ms));
  const waitFor=async expression=>{const start=Date.now();while(Date.now()-start<30000){if(await evaluate('Boolean('+expression+')'))return;await wait(60)}throw Error('Timeout: '+expression)};
  const key=async k=>{for(const type of ['keyDown','keyUp'])await page.call('Input.dispatchKeyEvent',{type,key:k,code:k===' '?'Space':'Enter',windowsVirtualKeyCode:k===' '?32:13,...(type==='keyDown'&&k==='Enter'?{text:'\r'}:{})})};
  async function click(selector){
    let point;
    for(let attempt=0;attempt<8;attempt++){
      point=await evaluate(`(async()=>{const n=document.querySelector(${JSON.stringify(selector)});if(!n)throw Error('Missing '+${JSON.stringify(selector)});const scrollTarget=n.matches('[data-g2-ssl-help]')?(n.querySelector(':scope > p')||n):n;scrollTarget.scrollIntoView({block:'center',behavior:'instant'});await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));let b=n.getBoundingClientRect();if(n.matches('[data-g2-ssl-help]')){const range=document.createRange();const t=n.querySelector(':scope > p')?.firstChild||n.firstChild;range.setStart(t,0);range.setEnd(t,Math.min(t.length,32));b=range.getClientRects()[0]}return{x:b.x+b.width/2,y:b.y+b.height/2}})()`);
      await page.call('Input.dispatchMouseEvent',{type:'mouseMoved',...point});
      if(await evaluate(`(async()=>{await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));const n=document.querySelector(${JSON.stringify(selector)}),p=${JSON.stringify(point)};return n?.contains(document.elementFromPoint(p.x,p.y))})()`))break;
      point=null;
    }
    assert(point,'native target '+selector);
    for(const type of ['mousePressed','mouseReleased'])await page.call('Input.dispatchMouseEvent',{type,button:'left',clickCount:1,...point});
  }
  const mark=async(kind,key,value)=>evaluate(`(()=>{const n=[...document.querySelectorAll('[data-g2seo-editor="${kind}"] [data-g2seo-control]')].find(n=>{const a=JSON.parse(n.dataset.g2seoControl);return a['data-${kind==='https'?'ssl':'rdr'}-v130-field']===${JSON.stringify(key)}});if(!n)throw Error('Missing field '+${JSON.stringify(key)});n.dataset.protectionTest='field';n.focus({preventScroll:true});n.value='';return true})()`);
  const text=async(kind,key,value)=>{await mark(kind,key,value);await page.call('Input.insertText',{text:value});await evaluate(`(()=>{const n=document.querySelector('[data-protection-test=field]');n.dispatchEvent(new Event('change',{bubbles:true}));delete n.dataset.protectionTest;return true})()`)};
  const report={checks:[]};
  try{
    ({browserContextId:context}=await browser.call('Target.createBrowserContext'));
    const {targetId}=await browser.call('Target.createTarget',{url:'about:blank',browserContextId:context});
    const tabs=await(await fetch(`http://127.0.0.1:${browserPort}/json`)).json();page=new Cdp(tabs.find(t=>t.id===targetId).webSocketDebuggerUrl);
    await page.call('Page.enable');await page.call('Runtime.enable');await page.call('Page.bringToFront');await page.call('Emulation.setFocusEmulationEnabled',{enabled:true});
    await page.call('Emulation.setDeviceMetricsOverride',{width:1280,height:1000,deviceScaleFactor:1,mobile:false});
    await page.call('Page.addScriptToEvaluateOnNewDocument',{source:`window.protectionErrors=[];addEventListener('error',e=>protectionErrors.push(e.message));addEventListener('unhandledrejection',e=>protectionErrors.push(String(e.reason)));const originalFetch=fetch.bind(window);window.fetch=(u,i)=>{const v=new URL(u?.url||u,location.href);if(v.origin!==location.origin||v.pathname.startsWith('/api/'))throw Error('External operation in synthetic test');return originalFetch(u,i)};`});
    await page.call('Page.navigate',{url:appUrl});await waitFor('document.readyState==="complete"&&typeof g2c2DomainProtectionSections==="function"&&!document.body.inert');
    await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
    await evaluate(`(()=>{rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();const m={id:'protection-synthetic',name:'Проверка SSL',lifecycleStatus:'active',createdAt:'2026-01-01'};projects=[m];activeProjectId=m.id;state=createFreshWorkspace(m);megaPlatformSetUrl('fixed','home','https://site.example.test/',state);const r=g2wRecord(g2wDef('domain'),'',true);r.values.platform='tilda';r.values.registrar='NIC.RU';r.values.hosting='Tilda';r.comment='Ручное доказательство, не менять';r.history=[{id:'domain-history',text:'сохранить'}];for(const gate of state.gates)if(gate.cards[0])gate.cards[0].notes='Ручная заметка '+gate.id;for(const card of g2SeoGate1(state).cards.filter(c=>G2_SEO_ARCHIVED_IDS.has(c.id)))card.notes='Архивная заметка '+card.id;saveState();window.protectionManualNotes=state.gates.map(g=>[g.id,g.cards[0]?.id,g.cards[0]?.notes]);window.protectionArchive=JSON.stringify(g2SeoGate1(state).cards.filter(c=>G2_SEO_ARCHIVED_IDS.has(c.id)));window.protectionSteps=G2_SERVICE_BLOCK_CONFIGS.get('company-domain').steps.map(s=>s.step_id);saveProjects();els.launcher.hidden=true;els.appShell.hidden=false;activeView='gate';activeGateId='gate-2';renderGate();return true})()`);
    const openGuides=()=>evaluate(`(()=>{const b=document.querySelector('[data-g2sb-id=company-domain]');for(let p=b;p&&p!==els.contentArea;p=p.parentElement)if(p.matches('details'))p.open=true;for(const id of ['https','redirect'])b.querySelector('[data-g2sb-step-id="'+id+'"] .g2u-guide').open=true;return true})()`);
    await openGuides();
    const initial=await evaluate(`(()=>{const b=document.querySelector('[data-g2sb-id=company-domain]');return{ids:[...b.querySelectorAll('[data-g2sb-step-id]')].map(n=>n.dataset.g2sbStepId),sections:b.querySelectorAll('[data-g2-instruction-section]').length,headings:[...b.querySelectorAll('[data-g2sb-step-id=https] [data-g2-instruction-section]>summary')].map(n=>n.textContent),source:JSON.stringify(g2SeoStore('company-domain')),fields:b.querySelectorAll('[data-g2seo-control]').length,domains:[...b.querySelectorAll('[data-g2seo-control]')].filter(n=>JSON.parse(n.dataset.g2seoControl)['data-ssl-v130-field']==='domain'||JSON.parse(n.dataset.g2seoControl)['data-rdr-v130-field']==='domain').map(n=>({value:n.value,readonly:n.readOnly})),links:[...b.querySelectorAll('.g2u-guide-content a')].map(n=>n.href),status:g2SeoSnapshot().https}})()`);
    const hints=await evaluate(`(()=>{const e=document.querySelector('[data-g2seo-editor=https]');return{hints:[...e.querySelectorAll('[data-g2-ssl-help]')].map(n=>({field:n.dataset.g2SslHelp,text:n.textContent,link:n.querySelector('a[href^="https:"]')?.href,parent:n.parentElement.tagName,sections:[...n.querySelectorAll('[data-g2-ssl-section]')].map(d=>d.dataset.g2SslSection),nested:!!n.closest('label')})),inputs:[...e.querySelectorAll('[data-g2seo-control]')].map(n=>({field:JSON.parse(n.dataset.g2seoControl)['data-ssl-v130-field'],type:n.type,value:n.value,checked:n.checked,help:document.getElementById(n.getAttribute('aria-describedby'))?.dataset.g2SslHelp})),badge:document.querySelector('[data-g2sb-step-id=https] [data-g2u-step-badge]').textContent}})()`);
    assert.deepEqual(hints.hints.map(n=>n.field),['domain','httpsWorks','httpCode','certValid','domainMatch','expiresIn','chain','evidence']);
    assert(hints.hints.every(n=>n.text.length>90&&n.link.startsWith('https://')&&(['domain','httpsWorks'].includes(n.field)?n.parent===(n.field==='domain'?'LABEL':'FIELDSET'):!n.nested&&n.sections.join(',')==='what,how,check')),'six field guides must be outside labels and contain three sections '+JSON.stringify(hints.hints.map(n=>({field:n.field,link:n.link,parent:n.parent,sections:n.sections,nested:n.nested}))));
    assert(hints.inputs.every(n=>n.help===n.field),'each existing control describes its adjacent hint');
    assert.equal(hints.badge,'Не проверено');
    const hintLayout=await evaluate(`(()=>{const e=document.querySelector('[data-g2seo-editor=https]');const n=e.querySelector('[data-g2-ssl-help=httpCode]'),i=e.querySelector('input[type=number]');return{hint:n.getBoundingClientRect().width,input:i.getBoundingClientRect().width,font:getComputedStyle(n).fontSize,weight:getComputedStyle(n).fontWeight}})()`);
    assert(hintLayout.hint>=400&&hintLayout.input<=180,'help retains readable width with compact numeric control '+JSON.stringify(hintLayout));assert.equal(hintLayout.font,'13px');assert.equal(hintLayout.weight,'400');

    assert(hints.inputs.filter(n=>['httpCode','expiresIn'].includes(n.field)).every(n=>n.type==='number'&&n.value===''),'unknown numbers stay empty');
    report.checks.push('8 adjacent linked hints with aria-describedby,original controls,unknown remains blank and badge unchecked');
    assert.equal(initial.ids.length,8);assert.deepEqual(initial.ids.slice(6),['https','redirect']);assert.equal(initial.sections,24);assert.equal(initial.status==='ready',false);assert(initial.fields>15);assert(initial.domains.every(n=>n.value==='site.example.test'&&n.readonly));
    for(const id of ['https','redirect'])for(const [index,section]of ['what','how','check'].entries()){
      const selector=`[data-g2sb-step-id="${id}"] [data-g2-instruction-section="${section}"]>summary`;
      const toggle=async()=>{if(index===0)await click(selector);else{await evaluate('document.querySelector('+JSON.stringify(selector)+').focus();true');await key(index===1?'Enter':' ')}};
      const visible=()=>evaluate('(()=>{const n=document.querySelector('+JSON.stringify(selector)+').parentElement;return{open:n.open,visible:n.querySelector("div").checkVisibility()}})()');
      await toggle();let shown=await visible();assert(shown.open&&shown.visible,'native disclosure shows content '+id+section);
      await toggle();shown=await visible();assert(!shown.open&&!shown.visible,'native disclosure hides content '+id+section);
      await toggle();
    }
    assert.equal(await evaluate('JSON.stringify(g2SeoStore("company-domain"))'),initial.source,'instructions do not write technical checks');
    report.checks.push('six native disclosures; no completion by opening; fields and source bytes retained');
    const fieldKeys=['httpCode','certValid','domainMatch','expiresIn','chain','evidence'];
    for(const field of fieldKeys)for(const [index,section]of ['what','how','check'].entries()){
      const selector='[data-g2-ssl-help="'+field+'"] [data-g2-ssl-section="'+section+'"] > summary';
      const toggle=async()=>{if(index===0)await click(selector);else{await evaluate('document.querySelector('+JSON.stringify(selector)+').focus();true');await key(index===1?'Enter':' ')}};
      const visible=()=>evaluate('(()=>{const d=document.querySelector('+JSON.stringify(selector)+').parentElement;return{open:d.open,visible:d.querySelector(":scope > div").checkVisibility()}})()');
      await toggle();let v=await visible();assert(v.open&&v.visible,field+' '+section+' open');
      await toggle();v=await visible();assert(!v.open&&!v.visible,field+' '+section+' close');
      await toggle();
    }
    assert.equal(await evaluate('document.querySelectorAll("#g2-ssl-labs-guide").length'),1);
    for(const field of ['domainMatch','expiresIn','chain','evidence']){
      await click('[data-g2-ssl-help="'+field+'"] [data-g2-ssl-guide-link]');
      const opened=await evaluate(`(()=>{const n=document.querySelector('#g2-ssl-labs-guide'),d=n.closest('details');return{open:d.open,focus:document.activeElement===n,top:n.getBoundingClientRect().top}})()`);
      assert(opened.open&&opened.focus&&opened.top>=0&&opened.top<300,'shared guide opens at beginning');
      await click('[data-g2-ssl-guide-return]');
      assert.equal(await evaluate('document.activeElement?.closest("[data-g2-ssl-help]")?.dataset.g2SslHelp'),field,'returns to the originating field');
    }
    assert.equal(await evaluate('JSON.stringify(g2SeoStore("company-domain"))'),initial.source,'field guides and navigation never write facts');
    report.checks.push('18 field disclosures mouse/Enter/Space,one SSL Labs setup,four shared-guide round trips,no writes');

    // The exact reviewer negative: old complete results with no domain must
    // not be silently applied to the company current domain.
    const negative=await evaluate(`(()=>{window.protectionFresh=structuredClone(g2SeoStore('company-domain'));const v=g2SeoStore('company-domain').cards['card-20'];v.sslV130={domain:'',httpsWorks:'yes',httpCode:'200',certValid:'yes',domainMatch:'yes',expiresIn:'90',chain:'trusted',evidence:'https://www.ssllabs.com/ssltest/analyze.html?d=old.example'};const before=JSON.stringify(v);nowGuideMarkWorkspaceChanged();renderGate();const n=[...document.querySelectorAll('[data-g2seo-editor=https] input')].find(n=>JSON.parse(n.dataset.g2seoControl||'{}')['data-ssl-v130-field']==='domain');return{status:g2SeoSnapshot().https,domain:n.value,readonly:n.readOnly,kept:before===JSON.stringify(g2SeoStore('company-domain').cards['card-20'])}})()`);
    assert.notEqual(negative.status,'ready');assert.equal(negative.domain,'');assert.equal(negative.readonly,false);assert(negative.kept);report.checks.push('old SSL results/evidence without domain never become ready');
    await evaluate(`(()=>{g2ServiceBlockRecord(G2_SERVICE_BLOCK_CONFIGS.get('company-domain'),'',true).technicalSeoV1=protectionFresh;nowGuideMarkWorkspaceChanged();renderGate();return true})()`);await openGuides();
    for(const field of ['httpsWorks','certValid','domainMatch'])await click(`[data-g2seo-editor=https] input[name="g2u-https-${field}"][value=yes]`);
    await text('https','httpCode','200');await text('https','expiresIn','90');await click('[data-g2seo-editor=https] input[name="g2u-https-chain"][value=trusted]');await text('https','evidence','https://www.ssllabs.com/ssltest/analyze.html?d=site.example.test');
    assert.equal(await evaluate('g2SeoSnapshot().https'),'ready');
    const beforeHintClick=await evaluate('JSON.stringify(g2SeoStore("company-domain"))');
    for(const field of ['httpsWorks','certValid','domainMatch','chain'])await click('[data-g2-ssl-help="'+field+'"]');
    assert.equal(await evaluate('JSON.stringify(g2SeoStore("company-domain"))'),beforeHintClick,'clicking help must never clear selected facts');
    report.checks.push('clicks on four radio hints retain yes/trusted and exact stored bytes');
    if(process.env.GURU_PROTECTION_PNG){
      await evaluate(`document.querySelector('[data-g2-ssl-help=httpsWorks]').scrollIntoView({block:'center',behavior:'instant'});true`);
      const r=await page.call('Page.captureScreenshot',{format:'png'});writeFileSync(process.env.GURU_PROTECTION_PNG.replace('.png','-fields.png'),Buffer.from(r.data,'base64'));
      await evaluate(`document.querySelector('[data-g2-ssl-help=httpCode] [data-g2-ssl-section=how]').scrollIntoView({block:'start',behavior:'instant'});true`);
      const h=await page.call('Page.captureScreenshot',{format:'png'});writeFileSync(process.env.GURU_PROTECTION_PNG.replace('.png','-http.png'),Buffer.from(h.data,'base64'));

    }


    assert.equal(await evaluate('g2s3DomainHttpsDone(state)'),true,'dependent safety reads same confirmed source');
    await click('[data-g2seo-editor=https] input[name="g2u-https-httpsWorks"][value=no]');assert.notEqual(await evaluate('g2SeoSnapshot().https'),'ready');assert.equal(await evaluate('g2s3DomainHttpsDone(state)'),false);await click('[data-g2seo-editor=https] input[name="g2u-https-httpsWorks"][value=yes]');
    const badge=()=>evaluate(`document.querySelector('[data-g2sb-step-id=https] [data-g2u-step-badge]').textContent`);
    assert.equal(await badge(),'Готово');
    await text('https','expiresIn','');assert.equal(await badge(),'Не проверено');assert.notEqual(await evaluate('g2SeoSnapshot().https'),'ready');
    assert.equal(await evaluate(`g2SeoStore('company-domain').cards['card-20'].sslV130.expiresIn`),'');
    await text('https','expiresIn','0');assert.equal(await badge(),'Проблема');
    await text('https','expiresIn','90');assert.equal(await badge(),'Готово');
    report.checks.push('missing/working HTTPS,blank vs zero expiry,three visible badges,unchanged readiness and dependent safety link');
    await evaluate(`(()=>{const nodes=[...document.querySelectorAll('[data-g2seo-editor=redirect] [data-g2seo-control]')];for(const n of nodes){const a=JSON.parse(n.dataset.g2seoControl);if(a['data-rdr-v130-col']==='code'){n.value=a['data-rdr-v130-index']==='0'?'200':'301';n.dispatchEvent(new Event('input',{bubbles:true}))}else if(a['data-rdr-v130-col']==='result'){n.value='ok';n.dispatchEvent(new Event('change',{bubbles:true}))}}return true})()`);
    assert.equal(await evaluate('g2SeoSnapshot().redirect'),'ready');
    await evaluate('document.activeElement?.blur();true');
    const semantic=await evaluate(`(()=>{const before=JSON.stringify(g2SeoStore('company-domain'));const r=g2wRecord(g2wDef('domain'),'',true);r.values.platform='other';renderGate();const other=g2c2DomainProtectionSections('https',state)[1].ordered.join(' ');megaPlatformSetUrl('fixed','home','https://www.other.example.test/',state);renderGate();const guide=g2c2DomainProtectionSections('redirect',state);const urls=guide[1].urls;const main=g2c2DomainProtectionTarget(state).main;const kept=before===JSON.stringify(g2SeoStore('company-domain'));r.values.platform='tilda';megaPlatformSetUrl('fixed','home','https://site.example.test/',state);renderGate();return{other,urls,main,kept}})()`);
    assert(semantic.other.includes('фактического хостинга'));assert(!semantic.other.includes('Настройка HTTPS'));assert.equal(semantic.main,'https://www.other.example.test/');assert.equal(new Set(semantic.urls).size,4);assert(semantic.kept);report.checks.push('HTTP/WWW facts, chosen WWW, other hosting and source changes retain manual checks');
    await evaluate(`(()=>{const b=G2_SERVICE_BLOCK_CONFIGS.get('company-domain');state.project.gate2StepLayoutsV1||={company:{},products:{}};state.project.gate2StepLayoutsV1.company['service:company-domain']={groups:b.stepGroups,templateIds:b.steps.map(s=>s.step_id),added:{},edits:{https:{what:'Ручное действие',where:'Ручной путь',how:'Ручная проверка',troubleshooting:'Ручная ошибка',reconciliation:'Ручная сверка',source_url:'https://manual.example.test/help'}}};renderGate();return true})()`);
    await openGuides();
    const custom=await evaluate(`(()=>{const n=document.querySelector('[data-g2sb-step-id=https]');return{text:n.textContent,link:!!n.querySelector('a[href="https://manual.example.test/help"]')}})()`);
    for(const v of ['Ручное действие','Ручной путь','Ручная проверка','Ручная ошибка','Ручная сверка'])assert(custom.text.includes(v),v+' absent: '+custom.text.slice(-1800));assert(custom.link);
    await page.call('Emulation.setDeviceMetricsOverride',{width:420,height:900,deviceScaleFactor:1,mobile:false});await openGuides();
    await evaluate(`(()=>{const n=document.querySelector('[data-g2-ssl-help=httpCode] [data-g2-ssl-section=how]');n.open=true;n.querySelector('summary').scrollIntoView({block:'start',behavior:'instant'});return true})()`);
    assert.equal(await evaluate('document.documentElement.scrollWidth>innerWidth'),false,'420px page overflow');
    const narrow=await evaluate(`(()=>{const nodes=[...document.querySelectorAll('[data-g2-instruction-section]>summary')];return nodes.map(n=>{const r=n.getBoundingClientRect(),b=n.closest('.g2u-guide').getBoundingClientRect();return{inside:r.left>=b.left-1&&r.right<=b.right+1,wrap:getComputedStyle(n).overflowWrap}})})()`);
    const fieldNarrow=await evaluate(`(()=>{const e=document.querySelector('[data-g2seo-editor=https]');return[...e.querySelectorAll('[data-g2-ssl-section]>summary')].map(n=>{const b=n.getBoundingClientRect();return{inside:b.left>=0&&b.right<=innerWidth,font:getComputedStyle(n).fontSize}})})()`);
    assert.equal(fieldNarrow.length,18);assert(fieldNarrow.every(n=>n.inside&&n.font==='13px'),'18 field headings fit420px');
    assert.equal(narrow.length,24);assert(narrow.every(n=>n.inside&&n.wrap==='anywhere'),'all24 shared step headings fit420px containers');
    if(process.env.GURU_PROTECTION_PNG){const r=await page.call('Page.captureScreenshot',{format:'png'});writeFileSync(process.env.GURU_PROTECTION_PNG,Buffer.from(r.data,'base64'))}
    await text('https','httpCode','304');
    await evaluate('document.activeElement?.blur();true');
    assert.equal(await evaluate(`g2SeoStore('company-domain').cards['card-20'].sslV130.httpCode`),'304','observed304 is not substituted with200');
    assert.notEqual(await evaluate('g2SeoSnapshot().https'),'ready','304 does not bypass the existing ready rule');
    await evaluate(`g2ServiceBlockFlushCommit(false);true`);
    const saved=await evaluate(`(async()=>{await guruFlushUiPreferenceSave({cloud:false,synchronous:true});const ok=await guruPersistStateFast({durable:true,cloud:false});if(ok!==true)throw Error('Save rejected');return{seo:JSON.stringify(g2SeoStore('company-domain')),comment:g2wRecord(g2wDef('domain')).comment,archive:protectionArchive,history:JSON.stringify(g2wRecord(g2wDef('domain')).history),layout:JSON.stringify(state.project.gate2StepLayoutsV1),ids:state.gates.map(g=>[g.id,g.cards.map(c=>c.id)])}})()`);
    await evaluate(`(async()=>{await openProject(activeProjectId);guruNavigateToGate('gate-2');return true})()`);await waitFor('guruRenderedGateId==="gate-2"');
    assert.equal(await evaluate('JSON.stringify(g2SeoStore("company-domain"))'),saved.seo);assert.equal(await evaluate(`g2SeoStore('company-domain').cards['card-20'].sslV130.httpCode`),'304','304 persists through durable reopen');assert.equal(await evaluate('g2wRecord(g2wDef("domain")).comment'),saved.comment);assert.equal(await evaluate('JSON.stringify(state.project.gate2StepLayoutsV1)'),saved.layout);assert.equal(await evaluate('JSON.stringify(g2SeoGate1(state).cards.filter(c=>G2_SEO_ARCHIVED_IDS.has(c.id)))'),saved.archive);assert.deepEqual(await evaluate('state.gates.map(g=>[g.id,g.cards.map(c=>c.id)])'),saved.ids);
    assert.equal(await evaluate('JSON.stringify(g2wRecord(g2wDef("domain")).history)'),saved.history,'domain history survives');
    assert.deepEqual(await evaluate('state.gates.map(g=>[g.id,g.cards[0]?.id,g.cards[0]?.notes])'),await evaluate('protectionManualNotes'),'manual notes across Gate0–8 retained');
    assert.equal(await evaluate('document.querySelectorAll("[data-g2sb-id=company-domain]").length'),1);
    assert.deepEqual(await evaluate('window.protectionErrors'),[]);assert.deepEqual(page.errors,[]);
    report.checks.push('custom instructions/source URL,420px,observed304 durable preservation,one domain block,archives/IDs/evidence/layout and durable reopen');
    report.build=await evaluate('window.GURU_BUILD_INFO.version');report.ok=true;
    if(process.env.GURU_PROTECTION_OUTPUT)writeFileSync(process.env.GURU_PROTECTION_OUTPUT,JSON.stringify(report,null,2));
    console.log('PASS protection browser '+report.build+' '+report.checks.join('; '));
    if(new URL(appUrl).port==='3000')console.log('PASS working browser '+report.build);
  }finally{if(context)await browser.call('Target.disposeBrowserContext',{browserContextId:context});page?.close();browser.close()}
}

const version = await (await fetch(`http://127.0.0.1:${browserPort}/json/version`)).json();
const browser = new Cdp(version.webSocketDebuggerUrl);
let page; let browserContextId;
try {
  ({ browserContextId } = await browser.call('Target.createBrowserContext'));
  const { targetId } = await browser.call('Target.createTarget', { url: 'about:blank', browserContextId });
  const tabs = await (await fetch(`http://127.0.0.1:${browserPort}/json`)).json();
  page = new Cdp(tabs.find(tab => tab.id === targetId).webSocketDebuggerUrl);
  const evaluate = async expression => {
    const reply = await page.call('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (reply.exceptionDetails) throw new Error(reply.exceptionDetails.exception?.description || reply.exceptionDetails.text);
    return reply.result.value;
  };
  await page.call('Runtime.enable'); await page.call('Page.enable');
  await page.call('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });
  await page.call('Page.navigate', { url: appUrl });
  for (let i = 0; i < 200; i++) {
    if (await evaluate('document.readyState === "complete" && typeof g2wRefresh === "function"')) break;
    await new Promise(resolve => setTimeout(resolve, 100));
  }
  await evaluate(`(() => {
    localStorage.clear(); rememberAccessUnlocked(); setAccessState(true);
    scheduleCloudSync = () => {}; scheduleProjectsCloudSync = () => {};
    projects = [{ id: ${JSON.stringify(projectId)}, name: 'iCleaning', lifecycleStatus: 'active', createdAt: new Date().toISOString(), updatedAt: new Date().toISOString() }];
    activeProjectId = ${JSON.stringify(projectId)};
    state = createFreshWorkspace({ id: ${JSON.stringify(projectId)}, name: 'iCleaning' });
    state.project = { ...state.project, ...${JSON.stringify(fixture.content.project)}, id: ${JSON.stringify(projectId)} };
    state.gates.find(gate => gate.id === 'gate-2').cards = ${JSON.stringify(fixture.gate.cards)};
    const first = guruV194Products(state)[0];
    if (first) state.project.gate0ScopeUiV194 = { selectedCategoryId: megaPlatformProductCategoryIds(first)[0] || '__uncategorized__', selectedProductId: first.id };
    els.launcher.hidden = true; els.appShell.hidden = false; activeView = 'gate'; activeGateId = 'gate-2';
    renderGate();
    const block = document.querySelector('[data-g2sb-id="company-domain"]');
    if (!block) throw new Error('Domain block absent');
    for (let ancestor = block; ancestor; ancestor = ancestor.parentElement) {
      if (ancestor.tagName === 'DETAILS') ancestor.open = true;
      if (ancestor.matches?.('[data-g2-toggle-section]') && ancestor.getAttribute('aria-expanded') !== 'true') ancestor.click();
    }
    block.open = true;
  })()`);
  const inspect = async () => evaluate(`(() => {
    const block = document.querySelector('[data-g2sb-id="company-domain"]');
    const config = G2_SERVICE_BLOCK_CONFIGS.get('company-domain');
    const guides = [...block.querySelectorAll('.g2u-guide')];
    return { unified: block.classList.contains('g2u-block'), groups: [...block.querySelectorAll('.g2u-group h4')].map(n => n.textContent),
      steps: [...block.querySelectorAll('.g2u-step')].map(n => n.dataset.g2sbStepId),
      openGuides: guides.filter(n => n.open).map(n => n.closest('[data-g2sb-step-id]').dataset.g2sbStepId),
      oldCompletedLabels: [...block.querySelectorAll('.g2u-step')].some(n => n.textContent.includes('Выполнено')),
      duplicateSummary: block.textContent.includes('Итог блока'),
      status: block.querySelector('[data-g2sb-status]')?.textContent,
      expectedStatus: g2ServiceBlockStatusLabel(config, g2ServiceBlockStatus(config)),
      progress: block.querySelector('[data-g2sb-progress]')?.textContent,
      related: Boolean(block.querySelector('.g2u-related')),
      fields: [...block.querySelectorAll('.g2u-step input, .g2u-step select')].length,
      source: block.querySelector('[data-g2sb-step-id="address"] .g2sb-context')?.textContent.trim(),
      width: document.documentElement.scrollWidth, viewport: innerWidth,
      dataKeys: Object.keys(g2ServiceBlockRecord(config) || {}),
    };
  })()`);
  const initial = await inspect();
  assert.equal(initial.unified, true);
  assert.deepEqual(initial.groups, ['Адрес и платформа', 'DNS и доступность', 'Защита и переадресация']);
  assert.equal(initial.steps.length, 8);
  assert.equal(initial.oldCompletedLabels, false);
  assert.equal(initial.duplicateSummary, false);
  assert.equal(initial.status, initial.expectedStatus);
  assert.equal(initial.related, true);
  let allBlocks = null;
  let panelBlocks = null;
  if (process.env.GURU_UNIFIED_ALL === '1') {
    allBlocks = await evaluate(`(() => [...document.querySelectorAll('.g2w-workspace .g2u-block:not(.g2u-panel)')].map(block => {
      const wizard = block.classList.contains('g2u-wizard');
      const id = wizard ? 'wizard-' + block.dataset.g2wCardView : block.dataset.g2sbId;
      const def = wizard ? g2wDef(block.dataset.g2wCardView) : G2_SERVICE_BLOCK_CONFIGS.get(id);
      const productId = block.dataset.g2sbProductId || '';
      const expectedStatus = wizard ? g2wStatusLabel(g2wStatus(def)) : g2ServiceBlockStatusLabel(def, g2ServiceBlockStatus(def, productId), productId);
      return { id, wizard, status: block.querySelector(':scope > summary .g2sb-status')?.textContent.trim(),
        expectedStatus, steps: block.querySelectorAll('.g2u-step').length, expectedSteps: def.steps.length,
        groups: [...block.querySelectorAll('.g2u-group h4')].map(node => node.textContent),
        oldLayout: Boolean(block.querySelector('.g2sb-step-content, .g2w-step-label')),
        related: [...block.querySelectorAll('.g2s4-related')].every(node => node.tagName === 'DETAILS') };
    }))()`);
    assert.equal(allBlocks.length, 19, 'Gate 2 should show 17 services and 2 company Metrika units');
    assert.ok(allBlocks.every(item => item.status === item.expectedStatus));
    assert.ok(allBlocks.every(item => item.steps === item.expectedSteps || item.wizard && item.steps === 0));
    assert.ok(allBlocks.every(item => !item.oldLayout && item.related));
    panelBlocks = await evaluate(`(() => [...document.querySelectorAll('.g2u-panel')].map(block => {
      const id = block.dataset.card;
      const card = state.gates.find(gate => gate.id === 'gate-2').cards.find(item => item.id === id);
      const status = g2CardStatus(card);
      const fields = block.querySelectorAll('input, select, textarea').length;
      const grid = block.querySelector('.g2-metrika-grid-v360, .g2-mp-fields-v367, .g2-mc-fields-v374');
      const gridColumns = grid ? getComputedStyle(grid).gridTemplateColumns : '';
      return { id: 'panel-' + id, status: block.querySelector('.g2sb-status')?.textContent.trim(),
        expectedStatus: STATUS_LABELS[status] || status, fields, gridColumns,
        oneColumn: gridColumns.startsWith('minmax(') || !gridColumns.includes(' ') };
    }))()`);
    assert.equal(panelBlocks.length, 12, `All Metrika checks should use the shared block shell: ${panelBlocks.map(item => item.id).join(', ')}`);
    assert.ok(panelBlocks.every(item => item.status === item.expectedStatus && item.fields > 0 && item.oneColumn),
      JSON.stringify(panelBlocks.filter(item => item.status !== item.expectedStatus || !item.fields || !item.oneColumn)));
    if (process.env.GURU_SKIP_SCREENSHOTS !== '1') for (const [width, variant] of [[1440, 'desktop'], [390, 'mobile']]) {
      mkdirSync(`${folder}/all/${variant}`, { recursive: true });
      await page.call('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: width < 560 });
      for (const item of [...allBlocks, ...panelBlocks]) {
        const box = await evaluate(`(() => {
          const id = ${JSON.stringify(item.id)};
          const block = id.startsWith('panel-')
            ? document.querySelector('.g2u-panel[data-card="' + id.slice(6) + '"]')
            : id.startsWith('wizard-')
            ? document.querySelector('.g2u-wizard[data-g2w-card-view="' + id.slice(7) + '"]')
            : document.querySelector('[data-g2sb-id="' + id + '"]');
          for (const other of document.querySelectorAll('.g2w-workspace .g2u-block')) other.open = other === block;
          for (let parent = block.parentElement; parent; parent = parent.parentElement)
            if (parent.tagName === 'DETAILS') parent.open = true;
          const section = block.closest('.g2-open-section');
          if (section) {
            section.classList.add('is-open');
            const sectionBody = section.querySelector(':scope > .g2-section-body');
            if (sectionBody) sectionBody.hidden = false;
            const sectionHeader = section.querySelector(':scope > [data-g2-toggle-section]');
            if (sectionHeader) sectionHeader.setAttribute('aria-expanded', 'true');
          }
          block.scrollIntoView({ block: 'start', behavior: 'instant' });
          const rect = block.getBoundingClientRect();
          return { x: Math.max(0, rect.left + scrollX), y: Math.max(0, rect.top + scrollY),
            width: rect.width, height: Math.min(rect.height, 1100), pageWidth: document.documentElement.scrollWidth,
            minTarget: Math.min(...[...block.querySelectorAll('.g2u-step-toggle, .g2u-guide summary, .g2u-related > summary')]
              .map(node => node.getBoundingClientRect().height), 100) };
        })()`);
        assert.ok(box.pageWidth <= width, `${item.id}: horizontal overflow at ${width}px`);
        assert.ok(box.width > 0 && box.height > 0, `${item.id}: hidden block was not revealed`);
        if (width === 390) assert.ok(box.minTarget >= 44, `${item.id}: mobile target below 44px`);
        const shot = await page.call('Page.captureScreenshot', { format: 'png', captureBeyondViewport: true,
          clip: { x: box.x, y: box.y, width: box.width, height: box.height, scale: 1 } });
        writeFileSync(`${folder}/all/${variant}/${item.id}.png`, Buffer.from(shot.data, 'base64'));
      }
    }
    await evaluate(`(() => { document.querySelector('[data-g2sb-id="company-domain"]').open = true; })()`);
    await page.call('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });
  }
  const capture = async (path, width) => {
    await page.call('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: width < 560 });
    await new Promise(resolve => setTimeout(resolve, 250));
    const box = await evaluate(`(() => {
      const block = document.querySelector('[data-g2sb-id="company-domain"]');
      block.scrollIntoView({ block: 'start', behavior: 'instant' });
      const r = block.getBoundingClientRect();
      return { x: Math.max(0, r.left + scrollX), y: Math.max(0, r.top + scrollY), width: r.width, height: r.height,
        pageWidth: document.documentElement.scrollWidth, viewport: innerWidth,
        minTargets: [...block.querySelectorAll('.g2u-step-toggle, .g2u-guide summary, .g2u-related > summary, .g2u-segment-options label')].map(n => ({ width: n.getBoundingClientRect().width, height: n.getBoundingClientRect().height })),
        overflowingRows: [...block.querySelectorAll('.redirect-v130-table tr')].filter(n => n.getBoundingClientRect().right > block.getBoundingClientRect().right + 1).length };
    })()`);
    const shot = await page.call('Page.captureScreenshot', { format: 'png', captureBeyondViewport: true,
      clip: { x: box.x, y: box.y, width: box.width, height: box.height, scale: 1 } });
    writeFileSync(path, Buffer.from(shot.data, 'base64'));
    return box;
  };
  const desktop = await capture(`${folder}/domain-desktop.png`, 1440);
  const mobile = await capture(`${folder}/domain-390.png`, 390);
  assert.ok(mobile.pageWidth <= 390, `Horizontal overflow: ${mobile.pageWidth}`);
  assert.ok(mobile.minTargets.every(item => item.height >= 44), 'Some mobile targets are smaller than 44px');
  assert.equal(mobile.overflowingRows, 0);
  const lightStyles = await evaluate(`(() => {
    const block = document.querySelector('[data-g2sb-id="company-domain"]');
    const input = block.querySelector('[data-g2seo-editor="https"] .g1-input');
    return { block: getComputedStyle(block).backgroundColor, input: getComputedStyle(input).backgroundColor,
      disabled: input.disabled };
  })()`);
  await page.call('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: 'dark' }] });
  const darkStyles = await evaluate(`(() => {
    const block = document.querySelector('[data-g2sb-id="company-domain"]');
    return { block: getComputedStyle(block).backgroundColor,
      input: getComputedStyle(block.querySelector('[data-g2seo-editor="https"] .g1-input')).backgroundColor };
  })()`);
  await page.call('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: 'light' }] });
  assert.notEqual(darkStyles.block, lightStyles.block);
  const interactions = await evaluate(`(() => {
    const block = document.querySelector('[data-g2sb-id="company-domain"]');
    const control = block.querySelector('[data-g2sb-step="dns_set"]');
    const before = control.checked;
    control.click();
    const after = control.checked;
    const currentAfter = block.querySelector('.g2u-guide[open]')?.closest('[data-g2sb-step-id]')?.dataset.g2sbStepId;
    const stored = g2ServiceBlockRecord(G2_SERVICE_BLOCK_CONFIGS.get('company-domain'))?.steps?.dns_set?.result;
    control.click();
    const ssl = block.querySelector('input[name="g2u-https-httpsWorks"][value="yes"]');
    const priorSsl = g2SeoStore('company-domain')?.cards?.['card-20']?.sslV130?.httpsWorks || '';
    ssl.click();
    const storedSsl = g2SeoStore('company-domain')?.cards?.['card-20']?.sslV130?.httpsWorks;
    block.querySelector('input[name="g2u-https-httpsWorks"][value="' + priorSsl + '"]')?.click();
    const redirectCode = block.querySelector('[data-g2seo-editor="redirect"] .redirect-v130-table input');
    const originalCode = redirectCode.value;
    redirectCode.value = '404'; redirectCode.dispatchEvent(new Event('input', { bubbles: true }));
    const autoChanged = redirectCode.closest('tr').querySelector('.g2u-derived-result')?.textContent;
    redirectCode.value = originalCode; redirectCode.dispatchEvent(new Event('input', { bubbles: true }));
    return { before, after, currentAfter, stored, restored: control.checked, storedSsl, priorSsl, autoChanged,
      relatedOpenable: (() => { const n = block.querySelector('.g2u-related'); n.open = true; return n.open && n.querySelectorAll('[data-card]').length; })() };
  })()`);
  assert.notEqual(interactions.before, interactions.after);
  assert.equal(interactions.restored, interactions.before);
  assert.equal(interactions.currentAfter, 'open');
  assert.ok(interactions.relatedOpenable >= 1);
  assert.equal(interactions.storedSsl, 'yes');
  assert.equal(interactions.autoChanged, 'Авто: Ошибка');
  const wizardInteractions = process.env.GURU_UNIFIED_ALL === '1' ? await evaluate(`(() => {
    const def = g2wDef('counter');
    const card = document.querySelector('.g2u-wizard[data-g2w-card-view="counter"]');
    card.open = true;
    const toggle = card.querySelector('[data-g2w-step="create"]');
    const before = toggle.checked;
    toggle.click();
    const after = toggle.checked;
    const stored = g2wRecord(def)?.steps?.create?.result;
    const progress = card.querySelector('.g2sb-progress')?.textContent;
    toggle.click();
    const restored = toggle.checked;
    const input = card.querySelector('[data-g2w-field="counterId"]');
    const originalId = input.value;
    const nextId = originalId === '12345678' ? '87654321' : '12345678';
    input.value = nextId;
    input.dispatchEvent(new Event('input', { bubbles: true }));
    input.dispatchEvent(new Event('change', { bubbles: true }));
    const storedId = g2wValue(def, '', 'counterId');
    input.value = originalId;
    input.dispatchEvent(new Event('input', { bubbles: true }));
    input.dispatchEvent(new Event('change', { bubbles: true }));
    return { before, after, stored, progress, restored, storedId, nextId, restoredId: g2wValue(def, '', 'counterId'), originalId,
      openGuides: [...card.querySelectorAll('.g2u-guide[open]')].map(node => node.closest('[data-g2sb-step-id]')?.dataset.g2sbStepId) };
  })()`) : null;
  if (wizardInteractions) {
    assert.notEqual(wizardInteractions.before, wizardInteractions.after);
    assert.equal(wizardInteractions.restored, wizardInteractions.before);
    assert.equal(wizardInteractions.storedId, wizardInteractions.nextId);
    assert.equal(wizardInteractions.restoredId, wizardInteractions.originalId);
    assert.ok(wizardInteractions.progress.includes('из 5'));
  }
  const panelInteractions = process.env.GURU_UNIFIED_ALL === '1' ? await evaluate(`(() => {
    const quality = state.gates.find(gate => gate.id === 'gate-2').cards.find(card => card.id === 'g2-metrika-goals-traffic');
    const qualityInput = document.querySelector('[data-g2-metrika-card-v360="g2-metrika-goals-traffic"][data-g2-metrika-field-v360="counterId"]');
    const qualityOriginal = qualityInput.value;
    qualityInput.value = '12345678';
    qualityInput.dispatchEvent(new Event('input', { bubbles: true }));
    const qualityStored = g2MetrikaQualityDataV360(quality).counterId;
    qualityInput.value = qualityOriginal;
    qualityInput.dispatchEvent(new Event('input', { bubbles: true }));
    const product = guruV194SelectedProduct(state);
    const productCard = state.gates.find(gate => gate.id === 'gate-2').cards.find(card => card.id === 'g2-metrika-goals-primary');
    const productInput = document.querySelector('[data-g2-mp-card="g2-metrika-goals-primary"][data-g2-mp-field="mainAction"]');
    const productOriginal = productInput.value;
    productInput.value = 'Контрольное действие';
    productInput.dispatchEvent(new Event('input', { bubbles: true }));
    const productStored = g2MetrikaProductRowV367(productCard, product.id)?.mainAction;
    productInput.value = productOriginal;
    productInput.dispatchEvent(new Event('input', { bubbles: true }));
    return { qualityStored, qualityRestored: g2MetrikaQualityDataV360(quality).counterId, qualityOriginal,
      productStored, productRestored: g2MetrikaProductRowV367(productCard, product.id)?.mainAction, productOriginal };
  })()`) : null;
  if (panelInteractions) {
    assert.equal(panelInteractions.qualityStored, '12345678');
    assert.equal(panelInteractions.qualityRestored, panelInteractions.qualityOriginal);
    assert.equal(panelInteractions.productStored, 'Контрольное действие');
    assert.equal(panelInteractions.productRestored, panelInteractions.productOriginal);
  }
  const panelColors = process.env.GURU_UNIFIED_ALL === '1' ? await evaluate(`(() => {
    const block = document.querySelector('.g2u-quality[data-card="g2-metrika-goals-calls"]');
    const textarea = block.querySelector('textarea');
    return { block: getComputedStyle(block).backgroundColor,
      input: getComputedStyle(block.querySelector('input')).backgroundColor,
      textarea: getComputedStyle(textarea).backgroundColor,
      textareaHtml: textarea.outerHTML.slice(0, 350),
      matches: textarea.matches('.g2u-quality .g2-metrika-field-v360 textarea'),
      disabled: textarea.disabled,
      surface: getComputedStyle(block).getPropertyValue('--g2u-surface') };
  })()`) : null;
  if (panelColors) {
    assert.equal(panelColors.input, panelColors.block);
    assert.equal(panelColors.textarea, panelColors.block, JSON.stringify(panelColors));
  }
  const output = { ok: true, initial, allBlocks, panelBlocks, desktop, mobile, lightStyles, darkStyles, interactions, wizardInteractions, panelInteractions, panelColors, errors: page.errors };
  writeFileSync(`${folder}/result.json`, JSON.stringify(output, null, 2));
  assert.deepEqual(page.errors, []);
  console.log(JSON.stringify(output));
} finally {
  page?.close();
  if (browserContextId) await browser.call('Target.disposeBrowserContext', { browserContextId });
  browser.close();
}

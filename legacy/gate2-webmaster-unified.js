/* Company Webmaster: numbered steps over the existing project records.
   Historical wizard answers, technical SEO data and custom layouts stay intact. */
const G2WM_CONFIG = G2_SERVICE_BLOCK_CONFIGS.get("company-webmaster");
G2WM_CONFIG.title = "Яндекс Вебмастер · Компания";
const G2WM_SECTIONS = Object.freeze([
  { number: "1", title: "Подключение сайта", steps: [
    { id: "s11", number: "1.1", title: "Основной адрес сайта",
      what: "Проверить основной адрес сайта, настройки HTTPS и перенаправлений, затем убедиться, что именно этот адрес добавлен в Яндекс Вебмастер." },
    { id: "s12", number: "1.2", title: "Подтверждение прав",
      what: "Проверить действующие права доступа к сайту в Яндекс Вебмастере и при необходимости подтвердить право управления сайтом либо получить соответствующие полномочия от владельца." },
  ] },
  { number: "2", title: "Доступность для индексирования", steps: [
    { id: "s21", number: "2.1", title: "Проверка доступности страниц",
      what: "Проверить HTTP-ответы и ограничения индексирования для опубликованных страниц выбранного проекта." },
    { id: "s22", number: "2.2", title: "Проверка Sitemap",
      what: "Проверить доступность, структуру и обработку сохранённых карт сайта, сверив их с опубликованными страницами проекта." },
  ] },
  { number: "3", title: "Подготовка к индексации", steps: [
    { id: "s34", number: "3.4", title: "Первичный запуск индексирования всех страниц",
      what: "Сверить все опубликованные страницы для поиска с Sitemap, проверить обход по счётчику Метрики и при необходимости отправить приоритетные URL на переобход." },
  ] },
]);
const G2WM_MONITORING_STEPS = Object.freeze([
  { id: "s31", number: "3.1", title: "Проверьте страницы в поиске", what: "Сверьте, какие опубликованные страницы проекта Яндекс показывает в поиске." },
  { id: "s32", number: "3.2", title: "Проверьте приоритетные URL", what: "Проверьте состояние важных страниц, добавленных в мониторинг Вебмастера." },
  { id: "s33", number: "3.3", title: "Проверьте видимость и позиции", what: "Сверьте поисковые показы, клики и позиции страниц за выбранный период." },
]);
const G2WM_READINESS_STEPS = G2WM_SECTIONS.flatMap(section => section.steps);
const G2WM_REVIEW_FIELD = "webmasterReviewV2";
const G2WM_CONNECTION_OPEN_FIELD = "webmasterConnectionSectionOpenV1";
const G2WM_CONNECTION_STORAGE_PREFIX = "guru-platform-webmaster-connection-open-v1-";

function g2wmConnectionSectionOpen(workspace = state) {
  const projectId = workspace?.project?.id;
  let saved = null;
  try { if (projectId) saved = localStorage.getItem(G2WM_CONNECTION_STORAGE_PREFIX + projectId); }
  catch (_) {}
  const open = saved === "1" ? true : saved === "0" ? false
    : workspace?.ui?.[G2WM_CONNECTION_OPEN_FIELD] !== false;
  if (saved !== null && workspace === state && workspace.ui?.[G2WM_CONNECTION_OPEN_FIELD] !== open) {
    workspace.ui ||= {};
    workspace.ui[G2WM_CONNECTION_OPEN_FIELD] = open;
  }
  return open;
}

function g2wmRecord(workspace = state, create = false) {
  if (create) g2ServiceBlockEnsureCard(G2WM_CONFIG, workspace);
  return g2ServiceBlockRecord(G2WM_CONFIG, "", create, workspace);
}
function g2wmReviews(workspace = state, create = false) {
  const record = g2wmRecord(workspace, create);
  if (create && record) record[G2WM_REVIEW_FIELD] ||= {};
  return record?.[G2WM_REVIEW_FIELD] || {};
}
function g2wmMainAddress(workspace = state) {
  return String(g2c2DomainWebsite(workspace) || g2wCompanyValue("homeUrl", workspace) || "").trim();
}
function g2wmFingerprint(id,workspace=state){const m=g2wmCalculationScope;if(m?.workspace!==workspace)return g2wmFingerprintValue(id,workspace);if(!m.fingerprints.has(id))m.fingerprints.set(id,g2wmFingerprintValue(id,workspace));return m.fingerprints.get(id);}
function g2wmFingerprintValue(id, workspace = state) {
  if (id === "s21") return g2wmIndexingFingerprint(workspace);
  if (id === "s22") return g2wmSitemapFingerprint(workspace);
  if (id === "s31") return g2wmSearchFingerprint(workspace);
  if (id === "s32") return g2wmPriorityFingerprint(workspace);
  if (id === "s33") return g2wmVisibilityFingerprint(workspace);
  if (id === "s34") return g2wmLaunchFingerprint(workspace);
  return JSON.stringify(["s11", "s12"].includes(id)
    ? [g2wmMainAddress(workspace), g2wPlatform(workspace)] : []);
}
// One automatic observation in the existing s21 review; other steps reference it.
const G2WM_PAGE_POLICY='public-pages-v1';
let g2wmCalculationScope=null;
let g2wmDiagnosticPending=null;
function g2wmDiagnosticInputs(workspace=state) {
  const url=g2AutoSiteTarget(workspace),pages=[],excluded=[];let host='';try{host=new URL(url).hostname.replace(/^www\./,'')}catch{}
  const normalize=value=>{try{const u=new URL(value);if(!['http:','https:'].includes(u.protocol)||u.username||u.password||u.port||![host,'www.'+host].includes(u.hostname))return '';u.hash='';return u.href}catch{return ''}};
  const previous=g2wmPageObservation(workspace);
  const proven=new Map(previous?.projectId===String(workspace.project?.id||'')&&previous.policy===G2WM_PAGE_POLICY?(previous.pages||[]).filter(p=>p.code===200&&(p.hops||[]).some(h=>h.code===200)).map(p=>[p.input,p]):[]);
  const primary=normalize(g2wmMainAddress(workspace))||url;
  if(primary)pages.push({url:primary,name:'Главная страница',group:'fixed',id:'home',indexable:true,confirmed:true,sources:[{type:'passport',url:primary}]});
  for(const p of megaPlatformAllPages(workspace)){
    const raw=String(p.url||'').trim();if(!raw)continue;
    const parsed=normalize(raw),technical=['not_found','thank_you','privacy','data_consent','offer','returns','company_details'].includes(p.id);
    const entity=p.group==='products'?workspace.project?.catalogItemsV189?.find(v=>v.id===p.id):p.group==='categories'?workspace.project?.productRegistryV185?.find(v=>v.id===p.id):null;
    const reason=p.id==='not_found'?'service_template':entity?.published===false||entity?.isDraft===true||entity?.publicationStatus==='draft'?'draft':!parsed?'outside_project':'';
    if(reason){excluded.push({url:raw,name:p.name,group:p.group,id:p.id,reason});if(parsed&&reason!=='outside_project')pages.push({url:parsed,name:String(p.name||parsed).slice(0,300),group:p.group,id:p.id,indexable:false,confirmed:false,excludedReason:reason,sources:[{type:'platform',url:raw}]});continue;}
    const proof=proven.get(parsed);
    pages.push({url:parsed,name:String(p.name||parsed).slice(0,300),group:p.group,id:p.id,indexable:!technical,confirmed:parsed===primary||!!proof,
      sources:[{type:'platform',url:raw},...(proof?[{type:'previous_http',url:parsed,checkedAt:previous.checkedAt}]:[])]});
  }
  const sitemaps=[];for(const r of g2wmSitemapData(workspace).rows){if(!r.publicUrl)continue;const u=normalize(r.publicUrl);if(u){if(!sitemaps.includes(u))sitemaps.push(u)}else excluded.push({url:r.publicUrl,name:'Сохранённый Sitemap',reason:'outside_project'});}
  const unique=new Map();
  for(const p of pages){if(p.excludedReason)continue;const old=unique.get(p.url),choose=p.confirmed&&!old?.confirmed?p:old||p;
    const sources=[...new Map([...(old?.sources||[]),...p.sources].map(v=>[JSON.stringify(v),v])).values()].sort((a,b)=>(a.type==='platform'?1:0)-(b.type==='platform'?1:0)).slice(0,32);
    unique.set(p.url,{...choose,confirmed:!!(old?.confirmed||p.confirmed),indexable:old?old.indexable!==false||p.indexable!==false:p.indexable!==false,sources});
  }
  const metadata=[...unique.values()].sort((a,b)=>Number(b.confirmed)-Number(a.confirmed));
  const confirmed=metadata.filter(p=>p.confirmed).map(p=>p.url);
  const excludeUrls=[...new Set(excluded.filter(p=>['draft','service_template'].includes(p.reason)).map(p=>normalize(p.url)).filter(Boolean))];
  return {url,urls:confirmed.slice(0,40),pages:metadata.slice(0,320),entries:pages,sitemaps,excluded,excludeUrls,confirmedTotal:confirmed.length,metadataLimited:metadata.length>320,sourceLimit:confirmed.length>320};
}
function g2wmDiagnosticSettings(workspace=state) {
  if(g2wmCalculationScope?.workspace===workspace&&g2wmCalculationScope.settings!==undefined)return g2wmCalculationScope.settings;
  const value=JSON.stringify([2,G2WM_PAGE_POLICY,g2AutoSiteSettings(workspace),g2wPlatform(workspace),
    megaPlatformAllPages(workspace).map(p=>[p.group,p.id,p.name,p.url]),
    (workspace.project?.catalogItemsV189||[]).map(p=>[p.id,p.published,p.isDraft,p.publicationStatus]),(workspace.project?.productRegistryV185||[]).map(p=>[p.id,p.published,p.isDraft,p.publicationStatus]),g2wmSitemapData(workspace)]);
  if(g2wmCalculationScope?.workspace===workspace)g2wmCalculationScope.settings=value;return value;
}
function g2wmDiagnosticCurrent(workspace=state,now=undefined,id='s21',settings=undefined) {
  if(id==='s34')return g2wmDiagnosticCurrent(workspace,now,'s21',settings)&&g2wmDiagnosticCurrent(workspace,now,'s22',settings);
  const o=id==='s22'?g2wmSitemapObservation(workspace):g2wmPageObservation(workspace);
  if(!o||o.policy!==G2WM_PAGE_POLICY||o.projectId!==String(workspace.project?.id||'')||o.settings!==(settings??g2wmDiagnosticSettings(workspace)))return false;
  now=now??(g2wmCalculationScope?.workspace===workspace?g2wmCalculationScope.now:Date.now());
  const at=id==='s22'?(o.sitemap?.checkedAt||o.checkedAt):(o.pageCheckedAt===undefined?o.checkedAt:o.pageCheckedAt),age=now-Date.parse(at);
  const facts=id==='s22'?(o.sitemap?.files||[]):(o.pages||[]);
  return Number.isFinite(age)&&age>=0&&age<86400000&&!facts.some(p=>p.result==='passed'&&(p.hops||[]).some(h=>h.certificate?.validTo&&Date.parse(h.certificate.validTo)<=now));
}
function g2wmDiagnosticResult(id,workspace=state) {
  const o=g2wmPageObservation(workspace),map=g2wmSitemapObservation(workspace);
  if(!g2wmDiagnosticCurrent(workspace,undefined,id))return 'unknown';
  const mapResult = id === 's34' && o.sitemap?.comparedAt === (map.sitemap.checkedAt || map.checkedAt)
    && o.sitemap.result !== 'passed' ? o.sitemap.result : map?.sitemap.result;
  const statuses=id==='s22'?[mapResult]:id==='s34'?[...o.pages.map(p=>p.result),mapResult]:o.pages.map(p=>p.result);
  if(statuses.includes('failed'))return 'failed';
  const complete=id==='s22'?!map.sitemap.partial:o.coverage?o.coverage.complete:!o.partial;
  const excluded=new Set((map?.sitemap?.excludedPublications||[]).map(p=>p.url));
  const unseen=id!=='s22'&&(map?.sitemap?.locations||[]).some(p=>!excluded.has(p.url)&&!o.pages.some(page=>page.input===p.url));
  return complete&&!unseen&&statuses.length&&statuses.every(v=>v==='passed')?'passed':'unknown';
}
function g2wmAutomaticStepStatus(id,workspace=state) {
  const review=g2wmReviews(workspace)[id];
  if(!['s21','s22','s34'].includes(id)||review?.method!=='automatic')return '';
  if(!g2wmDiagnosticCurrent(workspace,undefined,id)||review.fingerprint!==g2wmFingerprint(id,workspace))return 'recheck';
  return {passed:'ready',failed:'problem',unknown:'needs_check'}[g2wmDiagnosticResult(id,workspace)]||'needs_check';
}
// History keeps facts and counts of earlier API reads; full URL lists stay only in the current observation.
function g2wmCompactApiSnapshot(snapshot){
  for(const k of ['apiObservationV1','lastApiAttemptV1']){const o=snapshot[k];if(!o||typeof o!=='object')continue;
    if(Array.isArray(o.values)&&o.values.length>25){o.valuesCount=o.values.length;delete o.values;}
    if(Array.isArray(o.events?.items)){o.events={...o.events,itemsCount:o.events.items.length,removed:o.events.items.filter(v=>v?.event==='REMOVED_FROM_SEARCH').length};delete o.events.items;}}
  const maps = snapshot.setupApiV1?.reports?.sitemaps;
  if (Array.isArray(maps?.files)) {
    maps.filesCount = maps.files.length;
    maps.withErrors = maps.files.filter(file => file.errors > 0).length;
    delete maps.files;
  }
  return snapshot;
}
function g2wmDiagnosticSaveReview(id,patch,workspace=state) {
  const reviews=g2wmReviews(workspace,true),previous=reviews[id]||{},history=[...(previous.history||[])];
  if(JSON.stringify({...previous,history:undefined})===JSON.stringify({...previous,...patch,history:undefined}))return false;
  if(Object.keys(previous).length){const {history:oldHistory,...snapshot}=previous;history.push(g2wmCompactApiSnapshot(structuredClone(snapshot)));}
  reviews[id]={...previous,...patch,history};return true;
}
function g2wmManualAvailable(id,workspace=state) {
  if(['s11','s12'].includes(id))return !!g2AutoSiteTarget(workspace);
  const pages=g2wmSearchPages(workspace);
  return ['s31','s32','s33'].includes(id)&&pages.some(p=>p.group==='fixed'&&p.id==='home'&&p.publicUrl)&&pages.every(p=>!!p.publicUrl);
}
function g2wmShortInstruction(code,workspace=state) {
  const tilda=String(g2wPlatform(workspace)).toLowerCase()==='tilda';
  const paths={
    network:'Не удалось получить сетевой ответ. Проверьте соединение и повторите проверку; при повторяющемся отказе передайте время и адрес поддержке хостинга.',
    timeout:'Проверка прервана по времени. Повторите; постоянный тайм-аут передайте поддержке хостинга.',
    robots_unknown:'Проверьте публикацию robots.txt на хостинге. До получения правил результат остаётся непроверенным.',
    noindex:tilda?'Tilda → нужный проект → Настройки страницы → SEO → Отображение в поисковой выдаче → Настроить отображение → Индексация. Если запрет ошибочен, снимите его, сохраните и опубликуйте страницу. Общий запрет: Настройки сайта → SEO.':'В редакторе фактической платформы откройте SEO-настройки указанной страницы. Снимите только ошибочный noindex/X-Robots-Tag, сохраните и опубликуйте.',
    robots_blocked:tilda?'Tilda → Настройки сайта → SEO → Редактирование robots.txt. Сохраните копию; если правило ошибочно, измените только его → Сохранить. При общем запрете проверьте SEO сайта и перепубликуйте. Служебные запреты сохраните.':'В настройках фактического хостинга найдите robots.txt. Сохраните копию и исправьте только подтверждённое ошибочное правило; служебные запреты сохраните.',
    canonical_other:tilda?'Tilda → Настройки страницы → SEO → Настроить отображение в поисковой выдаче → Каноническая ссылка. Сверьте целевой адрес с назначением дубля. Исправляйте только ошибочный адрес → сохранить → опубликовать.':'Сверьте canonical с назначением страницы в её SEO-настройках. Для намеренного дубля правильный canonical сохраняйте.',
    sitemap:tilda?'Tilda → Настройки сайта → SEO → Редактирование sitemap.xml. Сверьте режим и фактические URL; не переключайте исправный ручной режим. Исправьте конкретную ошибку или опубликуйте отсутствующую страницу, сохраните; проверьте ещё раз.':'Откройте генератор Sitemap фактической платформы. Исправьте указанный файл или адрес опубликованной страницы, сохраните и повторите проверку.',
    http_error:tilda?'Tilda → проект по домену → нужная страница → Опубликовать → Открыть страницу. Сверьте URL с Платформой GURU. При 403/5xx обратитесь в поддержку Tilda с кодом и временем.':'Сверьте опубликованный адрес и ограничения доступа в фактическом хостинге. Исправьте публикацию; при 403/5xx передайте код и время поддержке.',
    connection:'Откройте Яндекс Вебмастер, выберите сайт с адресом из GURU. Вход в кабинет не подключает API к GURU. При необходимости сверяйте факт в сервисе и явно подтвердите своё наблюдение здесь.',
    s11:'Яндекс Вебмастер → Мои сайты: выберите точный основной HTTPS-адрес из Паспорта. Добавляйте только отсутствующий сайт. Исправный HTTPS повторно не настраивайте.',
    s12:'Яндекс Вебмастер → выбранный сайт → Настройки → Права доступа: проверьте действующие права. Если их нет, запросите доступ владельца или используйте предложенный сервисом способ подтверждения.',
    s31:'Яндекс Вебмастер → Индексирование → Страницы в поиске → Все страницы. Сверьте существующие URL проекта; Исключенные страницы показывают причины. HTTP 200 и отправка на переобход не подтверждают присутствие в поиске.',
    s32:'Яндекс Вебмастер → Индексирование → Мониторинг важных страниц. Используйте URL из деталей проверки; добавляйте только отсутствующие. Переобход страниц нужен после исправления опубликованного содержимого, а отправка означает очередь, не включение в поиск.',
    s33:'Яндекс Вебмастер → Эффективность → Мониторинг поисковых запросов. Выберите период, URL, регион и устройство; читайте показы, клики, CTR и позицию из сервиса. Отсутствие статистики — отсутствие данных, не техническая ошибка.'
  };
  return paths[code]||paths.http_error;
}
function g2wmPageCheckAction(page) {
  const tilda=String(g2wPlatform()).toLowerCase()==='tilda';
  if(page.code===404||page.code===410)return tilda?'Сверьте URL с опубликованной страницей. Tilda → проект по домену → нужная страница → «Опубликовать» → «Открыть страницу». Исправьте ошибочную ссылку в Платформе GURU или исходном Sitemap; не создавайте страницу ради предположенного адреса.':'Сверьте URL с опубликованной страницей в фактической платформе; исправьте ссылку в Платформе GURU или источнике Sitemap.';
  if(page.code===403)return 'Сервер запретил доступ (403); конкретная причина пока не установлена. Проверьте, должна ли страница быть публичной; передайте URL, код и время поддержке '+(tilda?'Tilda.':'хостинга.');
  if(page.code>=500)return 'Сервер вернул ошибку '+page.code+'. Передайте поддержке '+(tilda?'Tilda':'хостинга')+' точный URL, код и время. После устранения сбоя повторите общую проверку.';
  const code=page.issues?.[0]?.code;
  if(code==='tls_invalid')return 'Используйте существующую проверку «Домен и HTTPS»: сверьте срок, имя и цепочку сертификата. Передайте подтверждённую ошибку TLS поддержке хостинга; публикация страницы сама по себе сертификат не исправляет.';
  if(code==='private_address')return 'Проверка остановлена: DNS содержит непубличный адрес. Сверьте публичные DNS-записи у фактического провайдера; внутренний сайт не делайте публичным ради проверки.';
  if(code==='redirect_target')return 'Переадресация выходит за пределы домена проекта. Сверьте фактический основной домен в Паспорте и правило перехода в хостинге; чужие и внутренние адреса GURU не запрашивает.';
  if(code==='request_limit')return 'Достигнут безопасный лимит запросов. Сверьте длинные цепочки переходов; непроверенные URL не объявляются неисправными. После исправления повторите общую проверку.';
  if(code==='body_unavailable')return 'Получен неполный или неподдерживаемый ответ. Это ограничение проверки содержимого; по нему нельзя утверждать, что страница не работает. Сверьте размер, сжатие и кодировку с поддержкой платформы.';
  if(['timeout','network','not_checked'].includes(code))return 'Достоверный ответ не получен. Проверьте сеть и публичную доступность сайта; после исправления всех проблем повторите общую проверку. Не меняйте настройки страницы без подтверждённой причины.';
  if(['redirect_loop','redirect_limit','redirect_wrong'].includes(code))return 'Проверьте правила перенаправления указанного URL, HTTP/HTTPS и WWW в фактическом хостинге. Используйте существующий блок «Домен и HTTPS»; устраните цикл или лишние переходы, затем повторите общую проверку.';
  return g2wmShortInstruction(code==='canonical_multiple'?'canonical_other':code);
}
function g2wmPageSourceDiagnosis(page, pages=[]) {
  const maps=(page.sources||[]).filter(s=>s.type==='sitemap'),proof=maps.filter(s=>typeof s.loc==='string'&&typeof s.rawLoc==='string');
  const url=page.input||page.url,missing=page.code===404||page.code===410,tilda=String(g2wPlatform()).toLowerCase()==='tilda';
  const repeated=/\/https?:?\/+/i.test((()=>{try{return new URL(url).pathname}catch{return ''}})());
  const related=repeated?pages.filter(p=>p.code===200&&p.result==='passed'&&p.input!==url).find(p=>{try{const a=new URL(url),b=new URL(p.input);return a.hostname===b.hostname&&b.pathname!=='/'&&a.pathname.endsWith(b.pathname)}catch{return false}}):null;
  const mismatch=proof.some(s=>{try{const u=new URL(s.loc,s.url);u.hash='';return u.href!==url}catch{return true}});
  const store=maps.some(s=>{try{return /\/sitemap-store\.xml$/i.test(new URL(s.url).pathname)}catch{return false}});
  const feeds=maps.some(s=>{try{return /\/sitemap-(?:feeds|feed-)[^/]*\.xml$/i.test(new URL(s.url).pathname)}catch{return false}});
  const fragments=proof.filter(s=>s.fragmentRemoved),source=maps.map(s=>s.url).filter((v,i,a)=>a.indexOf(v)===i).join(', ');
  let cause=mismatch?'Проверяемый URL не совпадает с исходным loc. Ошибка обработки в GURU; неисправность страницы по этому результату не подтверждена.':proof.length?`Адрес взят из ${source}. ${fragments.length?`${fragments.length} ссылок с якорями ведут на одну HTTP-страницу; якорь не передаётся серверу.`:proof.some(s=>s.relative)?'Относительная ссылка разрешена относительно Sitemap.':'Адрес уже содержится в исходном loc; GURU не дописывала домен.'}${missing?' Источник ссылается на адрес, вернувший HTTP '+page.code+'.':''}`:maps.length?`Источник: ${source}. В старой проверке исходный loc не сохранён; происхождение преобразования не установлено.`:(page.issues||[]).map(i=>i.message).join(' ')||'Достоверный ответ не получен.';
  if(!missing&&!mismatch)cause=(page.issues||[]).map(i=>i.message).join(' ')||(page.code&&page.code!==200?'Сервер вернул HTTP '+page.code+'. Причина отказа пока не установлена.':cause);
  let action=g2wmPageCheckAction(page),path=tilda?'Tilda → проект по домену → Настройки сайта → SEO':'Настройки фактической платформы',result='Указанный URL проходит общую повторную проверку без этой ошибки.',mode='';
  if(mismatch){action='Повторите проверку для получения исходного loc и корректного HTTP-адреса; настройки сайта по этому результату не меняйте.';path='GURU → Яндекс Вебмастер → Проверка доступности страниц → Повторить проверку';result='Проверенный адрес совпадает с loc после разрешения относительной ссылки и удаления якоря.';}
  else if(missing&&maps.length&&tilda){
    mode=store?'Отдельная карта Каталога. Режим основного sitemap.xml на неё не влияет.':feeds?'Отдельная карта Потоков. Режим основного sitemap.xml на неё не влияет.':'Режим основного Sitemap не установлен: публичный XML не раскрывает настройку Tilda.';
    if(!proof.length){action='Нажмите «Повторить проверку», чтобы установить исходный loc перед изменением сайта.';path='GURU → Яндекс Вебмастер → Проверка доступности страниц';result='У ошибки сохранены конкретный Sitemap и исходный loc.';}
    else if(store){
      path='Tilda → проект по домену → Каталог → карточка товара → «Ссылка на страницу с описанием товара»';
      action=related?`Сверьте карточку товара и замените ошибочную ссылку на ${related.input}: этот адрес уже вернул HTTP 200. Повторная публикация существующей страницы не требуется.`:fragments.length?'Сверьте привязку товаров к странице из loc: её назначение пока не установлено. Исправьте устаревшую привязку к действующей странице; не создавайте страницу только ради старого адреса.':'Сверьте ссылку в карточке товара с адресом предназначенной ему страницы; исправьте ошибочную привязку.';
      result='sitemap-store.xml больше не содержит ошибочную привязку; действующий адрес товара возвращает HTTP 200.';
    }else if(feeds){path='Tilda → проект по домену → Потоки → публикация → настройки адреса';action='Сверьте адрес публикации с loc и исправьте устаревший адрес в Потоке.';result='Карта Потоков содержит актуальный опубликованный адрес без HTTP 404.';}
    else{path='Tilda → Настройки сайта → SEO → Редактирование sitemap.xml';action='Откройте указанный раздел и сверьте выбранный режим с источником loc перед исправлением.';result='Карта содержит нужный опубликованный адрес с HTTP 200; устаревшего loc нет.';}
    cause+=related?` В проверенном наборе найден опубликованный адрес ${related.input} (HTTP 200); соответствие товару нужно сверить в Каталоге.`:'';
  }else if(missing){cause+=' Назначение отсутствующей страницы не установлено.';action='Сверьте назначение адреса в исходной записи. Если страница необходима и ещё не опубликована, откройте её редактор и опубликуйте только её; если адрес устарел, исправьте его фактический источник.';path=tilda?'Tilda → проект по домену → нужная страница → редактор → «Опубликовать»':'Редактор необходимой страницы в фактической платформе';}
  const obsolete=store&&missing&&proof.length&&!mismatch?'Если товар больше не нужен: Каталог → карточка товара → «Видимость» — отключите показ товара и проверьте обновление sitemap-store.xml. Не удаляйте весь файл или ссылку на него из robots.txt ради одного товара.':!store&&!feeds&&missing&&proof.length&&!mismatch?'Если адрес устарел: в ручном режиме исправьте или исключите точный loc; при генерации с дополнением — его запись в «Дополнительное содержимое к sitemap.xml»; при автоматической генерации — настройки исходной страницы. Режим не переключайте ради исправления. Если страница нужна, используйте её редактор и штатную публикацию только этой страницы.':'';
  return {cause,action,path,result,mode,obsolete,proof,mismatch,related:related?.input||''};
}
// Compare observations already kept in the review; no extra requests or store.
function g2wmDiagnosticComparison(observation, previous, history=[]) {
  const o=observation,p=previous;
  if(!o||!p||o.policy!==p.policy||!o.projectId||o.projectId!==p.projectId||o.target!==p.target||!Array.isArray(o.pages)||!Array.isArray(p.pages))return null;
  const key=page=>{try{const u=new URL(page.input||page.url);u.hash='';return u.href}catch{return ''}};
  const before=new Map(p.pages.map(page=>[key(page),page]).filter(([url])=>url)),after=new Map(o.pages.map(page=>[key(page),page]).filter(([url])=>url));
  const decisive=new Map();
  for(const candidate of [...history.flatMap(r=>r.observation||r.technicalObservationV1?[r.observation,r.technicalObservationV1].filter(Boolean):[r]),p].sort((a,b)=>Date.parse(a?.pageCheckedAt||a?.checkedAt)-Date.parse(b?.pageCheckedAt||b?.checkedAt))){
    if(!candidate||candidate.policy!==o.policy||candidate.projectId!==o.projectId||candidate.target!==o.target||!Array.isArray(candidate.pages))continue;
    for(const page of candidate.pages)if(['passed','failed'].includes(page.result)&&key(page))decisive.set(key(page),page);
  }
  const signature=page=>JSON.stringify([page.code??null,[...new Set((page.issues||[]).map(i=>i.code))].sort()]);
  const added=[...after.keys()].filter(url=>!before.has(url)),removed=[...before.keys()].filter(url=>!after.has(url));
  const states={},fresh=[],existing=[],fixed=[],unverified=[],removedProblems=[];
  for(const [url,page]of after){const old=decisive.get(url);
    if(page.result==='failed'){const known=old?.result==='failed'&&signature(old)===signature(page);states[url]=known?'existing':'new';(known?existing:fresh).push(url);}
    else if(old?.result==='failed'){if(page.result==='passed'){states[url]='fixed';fixed.push(url)}else{states[url]='unverified';unverified.push(url)}}
  }
  for(const [url,page]of decisive)if(page.result==='failed'&&!after.has(url)){
    const alreadyRemoved=p.comparison?.states?.[url]==='removed';
    if(o.coverage?.complete&&o.discovery?.sourceComplete!==false){states[url]='removed';if(!alreadyRemoved)removedProblems.push(url)}
    else if(alreadyRemoved)states[url]='removed';
    else{states[url]='unverified';unverified.push(url)}
  }
  const collect=value=>{const maps=new Map();for(const item of value.sitemap?.locations||[]){for(const source of item.sources||[]){if(source.type!=='sitemap'||!source.url)continue;const row=maps.get(source.url)||{urls:new Set(),locs:new Set(),rawKnown:true};row.urls.add(item.url);if(typeof source.rawLoc==='string')row.locs.add(source.rawLoc);else row.rawKnown=false;maps.set(source.url,row)}}return maps};
  const oldMaps=collect(p),newMaps=collect(o),sources=[];
  for(const url of new Set([...oldMaps.keys(),...newMaps.keys()])){const a=oldMaps.get(url),b=newMaps.get(url);if(!a||!b||a.urls.size!==b.urls.size||[...a.urls].some(v=>!b.urls.has(v))||a.rawKnown&&b.rawKnown&&(a.locs.size!==b.locs.size||[...a.locs].some(v=>!b.locs.has(v))))sources.push({url,before:a?.urls.size??null,after:b?.urls.size??null,beforeLocs:a?.rawKnown?a.locs.size:null,afterLocs:b?.rawKnown?b.locs.size:null});}
  return {version:1,previousAt:p.checkedAt,previousTotal:p.coverage?.total??p.pages.length,currentTotal:o.coverage?.total??o.pages.length,baselineComplete:!!p.coverage?.complete,currentComplete:!!o.coverage?.complete,added,removed,fresh,existing,fixed,unverified,removedProblems,states,sources};
}
function g2wmPageObservation(workspace=state){const r=g2wmReviews(workspace);return [r.s21?.observation,r.s34?.technicalObservationV1].filter(o=>o&&o.projectId===String(workspace.project?.id||'')).sort((a,b)=>Date.parse(b.pageCheckedAt||b.checkedAt)-Date.parse(a.pageCheckedAt||a.checkedAt))[0];}
function g2wmSitemapObservation(workspace=state){const r=g2wmReviews(workspace);return [r.s21?.observation,r.s22?.sitemapObservationV1,r.s34?.technicalObservationV1,r.s34?.sitemapObservationV1].filter(o=>o&&o.projectId===String(workspace.project?.id||'')).sort((a,b)=>Date.parse(b.sitemap?.checkedAt||b.checkedAt)-Date.parse(a.sitemap?.checkedAt||a.checkedAt))[0];}
function g2wmComparisonHtml(observation, review) {
  const previous=[...(review?.history||[])].reverse().map(r=>r.observation).find(p=>p&&p.checkedAt!==observation.checkedAt&&p.policy===observation.policy&&p.projectId===observation.projectId&&p.target===observation.target);
  const c=observation.comparison||g2wmDiagnosticComparison(observation,previous,review?.history||[]);if(!c)return '<p data-g2wm-comparison>Сравнение появится после следующей проверки этого сайта.</p>';
  const text=v=>escapeHtml(String(v??''));
  const list=(label,urls)=>urls.length?`<p><strong>${label}:</strong></p><ul>${urls.map(url=>'<li>'+text(url)+'</li>').join('')}</ul>`:'';
  return `<div data-g2wm-comparison><p>По сравнению с предыдущей проверкой: новые для диагностики — <strong>${c.fresh.length}</strong>, существующие — <strong>${c.existing.length}</strong>, исправленные — <strong>${c.fixed.length}</strong>.${c.removedProblems.length?` Исключены из набора — ${c.removedProblems.length}; восстановление этих страниц не подтверждено.`:''}${c.unverified.length?` Прежние проблемы не удалось перепроверить — ${c.unverified.length}.`:''}</p><p>Набор URL: ${c.previousTotal} → ${c.currentTotal}; добавлено ${c.added.length}, выбыло ${c.removed.length}.${!c.baselineComplete||!c.currentComplete?' Один из проходов неполный; изменение набора может быть связано с ограничением проверки.':''}</p><details data-g2wm-comparison-details data-ui-keeper-key="g2wm:comparison"><summary>Что изменилось</summary><p>Предыдущая проверка: ${text(new Date(c.previousAt).toLocaleString('ru-RU'))}. Ошибка считается исправленной только после успешной проверки того же URL. Удаление записи из Sitemap не доказывает восстановление страницы.</p>${list('Новые URL',c.added)}${list('Выбывшие URL',c.removed)}${list('Исправленные ошибки',c.fixed)}${list('Исключённые из набора прежние ошибки',c.removedProblems)}${list('Не удалось перепроверить',c.unverified)}${c.sources.map(s=>'<p>Источник: '+text(s.url)+'<br>Уникальные HTTP-адреса: '+text(s.before??'нет данных')+' → '+text(s.after??'нет данных')+(s.beforeLocs!==null&&s.afterLocs!==null?'<br>Исходные loc: '+s.beforeLocs+' → '+s.afterLocs:'')+'</p>').join('')}</details></div>`;
}
function g2wmPageCauseGroups(pages) {
  const groups=new Map();
  for(const page of pages){const proof=(page.sources||[]).filter(s=>s.type==='sitemap'&&typeof s.loc==='string'&&typeof s.rawLoc==='string');
    const mismatch=proof.some(s=>{try{const u=new URL(s.loc,s.url);u.hash='';return u.href!==(page.input||page.url)}catch{return true}});
    const sources=[...new Set(proof.map(s=>s.url))].sort(),missing=[404,410].includes(page.code);
    const shared=page.result==='failed'&&missing&&!mismatch&&sources.length;
    const key=shared?'sitemap-missing:'+JSON.stringify(sources):JSON.stringify([mismatch?'guru-source':'response',page.code,(page.issues||[]).map(i=>i.code).sort(),sources]);
    if(!groups.has(key))groups.set(key,{key,items:[],sources,shared:!!shared,mismatch,code:page.code});groups.get(key).items.push(page);
  }
  return [...groups.values()];
}
function g2wmCausePlanHtml(group) {
  if(!group.shared)return '';
  const text=v=>escapeHtml(String(v??'')),tilda=String(g2wPlatform()).toLowerCase()==='tilda',store=tilda&&group.sources.every(url=>{try{return /\/sitemap-store\.xml$/i.test(new URL(url).pathname)}catch{return false}});
  const action=store?'За один раз сверьте ссылки перечисленных товаров с существующими опубликованными страницами. Исправьте ошибочные привязки в Каталоге. Если отдельная страница не предусмотрена, уберите неверную ссылку из поля товара и используйте штатную карточку каталога; товар не удаляйте.':'За один раз сверьте все перечисленные loc с действующими адресами в их фактическом источнике.';
  return `<div data-g2wm-cause-plan><p><strong>Общее действие для группы:</strong> ${text(action)}</p>${store?'<p><strong>Где:</strong> Tilda → проект по домену → Каталог → карточки перечисленных товаров → «Ссылка на страницу с описанием товара».</p>':''}<p>Подтверждено: указанные адреса уже содержатся в Sitemap и возвращают HTTP 404/410. ${store?'Источник привязки проверяется в карточке товара.':'Сверьте запись в фактическом источнике карты с опубликованной страницей.'} GURU не меняет настройки источника.</p><p><strong>Результат:</strong> ${store?'в исходном Sitemap указаны предназначенные товарам рабочие адреса.':'в исходной карте указаны рабочие адреса нужных страниц; устаревшие ссылки исключены в их источнике.'} После исправления всей группы один раз нажмите «Повторить проверку».</p></div>`;
}
function g2wmPageDecisionEligible(group,workspace=state) {
  return !!group.shared&&!group.mismatch&&String(g2wPlatform(workspace)).toLowerCase()==='tilda'&&group.sources.length>0&&group.sources.every(url=>{try{return /\/sitemap-store\.xml$/i.test(new URL(url).pathname)}catch{return false}});
}
function g2wmPageDecisionModel(group,observation,workspace=state) {
  const scope=JSON.stringify([1,String(workspace.project?.id||''),observation.target,String(g2wPlatform(workspace)).toLowerCase()]);
  const decisions=g2wmReviews(workspace).s21?.pageDecisionsV1||[];
  const items=group.items.map(page=>{
    const url=page.input||page.url,proof=(page.sources||[]).filter(s=>s.type==='sitemap').map(s=>[s.url,s.loc||url]).sort((a,b)=>JSON.stringify(a).localeCompare(JSON.stringify(b)));
    const key=JSON.stringify([url,page.group||'',page.id||'',proof]);
    const entry=[...decisions].reverse().find(d=>d.scope===scope&&Array.isArray(d.subjects)&&d.subjects.includes(key)&&['no','yes','undecided'].includes(d.choice));
    return {key,url,name:page.name||url,page,choice:entry?.choice||'',decidedAt:entry?.decidedAt||''};
  });
  return {scope,items,pending:items.filter(item=>!item.choice),stamp:JSON.stringify([scope,observation.checkedAt,group.key,items.map(item=>item.key).sort()])};
}
function g2wmPageDecisionQuestion(count) {
  const words={1:'Один товар ссылается',2:'Два товара ссылаются',3:'Три товара ссылаются',4:'Четыре товара ссылаются'};
  return `${words[count]||count+' товаров ссылаются'} на ${count===1?'несуществующую страницу':'несуществующие страницы'}. ${count===1?'Нужна ли этому товару отдельная страница?':'Нужны ли этим товарам отдельные страницы?'}`;
}
let g2wmTildaGuidePending=null;
function g2wmTildaGuideProject(observation,workspace=state) {
  if(observation.projectId!==String(workspace.project?.id||''))return {projectId:'',url:'',attempted:false,pending:false};
  const id=value=>typeof value==='string'&&/^[1-9]\d{0,17}$/.test(value)?value:'';
  const root=(observation.pages||[]).find(page=>page.input===observation.target&&page.code===200);
  const published=id(root?.facts?.tildaProjectId),cached=g2wmReviews(workspace).s21?.tildaGuideProjectV1;
  const valid=cached?.projectId===String(workspace.project?.id||'')&&cached.target===observation.target&&cached.observationCheckedAt===observation.checkedAt;
  const projectId=published||(valid?id(cached.tildaProjectId):'');
  return {projectId,url:projectId?'https://tilda.cc/projects/?projectid='+projectId:'',attempted:!!valid,pending:g2wmTildaGuidePending?.workspace===workspace&&g2wmTildaGuidePending.observation===observation};
}
async function g2wmTildaGuideLookup(force=false) {
  const workspace=state,projectId=String(activeProjectId),observation=g2wmPageObservation(workspace);
  if(!observation||String(workspace.project?.id||'')!==projectId||g2wmDiagnosticPending||g2wmTildaGuidePending||!g2wmDiagnosticCurrent(workspace)||String(g2wPlatform(workspace)).toLowerCase()!=='tilda')return;
  const group=g2wmPageCauseGroups(observation.pages.filter(p=>p.result!=='passed')).find(group=>g2wmPageDecisionEligible(group,workspace)&&g2wmPageDecisionModel(group,observation,workspace).items.some(item=>item.choice==='yes'));
  if(!group||g2wmTildaGuideProject(observation,workspace).projectId||!force&&g2wmTildaGuideProject(observation,workspace).attempted)return;
  const target=observation.target,job={workspace,projectId,observation};g2wmTildaGuidePending=job;g2wRefresh({changedCardId:'webmaster'});
  const current=()=>state===workspace&&String(activeProjectId)===projectId&&g2wmPageObservation(workspace)===observation&&g2wmDiagnosticCurrent(workspace)&&g2AutoSiteTarget(workspace)===target&&String(g2wPlatform(workspace)).toLowerCase()==='tilda';
  let metadata;
  try{
    const delay=Math.max(0,1600-(Date.now()-Date.parse(observation.completedAt||observation.checkedAt)));if(delay)await new Promise(resolve=>setTimeout(resolve,delay));
    if(!current())throw Error('changed_configuration');
    const response=await fetch('/api/gpt?mode=site-check',{method:'POST',cache:'no-store',headers:{'Content-Type':'application/json','X-GURU-Site-Check':'1'},body:JSON.stringify({projectId,kind:'pages',url:target,urls:[target],sitemaps:[],pageOnly:true}),signal:AbortSignal.timeout(33000)});
    const data=await response.json(),page=data.pages?.[0],id=page?.facts?.tildaProjectId;
    if(!response.ok||data.version!==1||data.policy!==G2WM_PAGE_POLICY||data.projectId!==projectId||data.target!==target||data.pages?.length!==1||page.input!==target||page.code!==200||typeof id!=='string'||!/^[1-9]\d{0,17}$/.test(id))throw Error('project_metadata_unavailable');
    metadata={status:'known',tildaProjectId:id,evidence:{source:'local-http-tls',url:page.url,checkedAt:data.checkedAt,hops:page.hops}};
  }catch{metadata={status:'unavailable',evidence:{source:'local-http-tls',url:target,checkedAt:new Date().toISOString()}}}
  try{if(current()&&metadata){g2wmDiagnosticSaveReview('s21',{tildaGuideProjectV1:{...metadata,projectId,target,observationCheckedAt:observation.checkedAt}},workspace);g2wSave();}}
  finally{if(g2wmTildaGuidePending===job)g2wmTildaGuidePending=null;if(state===workspace&&String(activeProjectId)===projectId)g2wRefresh({changedCardId:'webmaster'});}
}
function g2wmTildaPageGuideHtml(items,observation,workspace=state) {
  const text=value=>escapeHtml(String(value??'')),project=g2wmTildaGuideProject(observation,workspace),host=new URL(observation.target).hostname;
  const context=JSON.stringify([observation.projectId,observation.target,observation.checkedAt]);
  const keeper=JSON.stringify(['g2wm:tilda-page-guide',String(workspace.project?.id||''),observation.target,items.map(item=>item.key).sort()]);
  const projectLink=project.url?`<a data-g2wm-tilda-project-link href="${escapeAttr(project.url)}" target="_blank" rel="noopener noreferrer">Открыть проект Tilda ↗</a><p>Адрес проекта: ${text(project.url)}. Перед изменениями сверьте домен ${text(host)} в «Настройки сайта» → «Домен».</p>`:`<a href="https://tilda.cc/projects/" target="_blank" rel="noopener noreferrer">Открыть список сайтов Tilda ↗</a><p>${project.pending?'Получаю адрес проекта из опубликованной главной страницы…':project.attempted?'Точный адрес проекта не удалось получить. Войдите в Tilda, в списке сайтов выберите проект с доменом '+text(host)+'; проверьте «Настройки сайта» → «Домен».':'Для определения адреса проекта нажмите «Получить адрес проекта». Доступ к списку черновиков Tilda отсутствует.'}</p>${!project.pending?'<button type="button" data-g2wm-tilda-guide-retry>Получить адрес проекта</button>':''}`;
  const known=items.map(item=>{const url=new URL(item.url),path=url.pathname.replace(/^\//,''),entity=(workspace.project?.catalogItemsV189||[]).find(p=>item.page?.group==='products'&&p.id===item.page.id),row=typeof megaPlatformAllPages==='function'?megaPlatformAllPages(workspace).find(p=>p.group==='products'&&p.url===item.url):null,name=entity?.name||row?.name||item.name;return `<li data-g2wm-tilda-guide-item style="overflow-wrap:anywhere"><strong>${text(name)}</strong><br>Проверенная ссылка товара: <code>${text(item.url)}</code><br>Часть ссылки для поля «Адрес страницы»: <code>${text(path||'главная страница — сначала сверьте назначение')}</code>${url.search?'<br>Параметры после ? не являются частью поля «Адрес страницы».':''}</li>`}).join('');
  return `<details data-g2wm-tilda-page-guide data-g2wm-tilda-guide-context="${escapeAttr(context)}" data-ui-keeper-key="${escapeAttr(keeper)}"><summary>Как исправить</summary><h5>Что сделать</h5><p>Создать или восстановить необходимые отдельные страницы и связать их с указанными товарами. Сначала найдите существующие страницы в Tilda: GURU видит публичные ответы, но не черновики редактора.</p>${projectLink}<ol>${known}</ol><p>Названия и ссылки выше взяты из данных текущей проверки GURU. Эти ссылки сейчас не подтверждены как рабочие страницы. Если нужная страница уже опубликована по другому правильному адресу, используйте её; не создавайте дубль и не переименовывайте её только ради старой ссылки.</p><h5>Где нажать / Как проверить</h5><p>Выполните подходящий сценарий для каждого товара из списка. Общая последовательность одна; товары и их значения перечислены выше.</p><details data-g2wm-tilda-case="existing" data-ui-keeper-key="${escapeAttr(keeper+':existing')}"><summary>А. Страница уже существует</summary><ol><li>Откройте проект Tilda по ссылке выше. В списке страниц найдите страницу товара по названию из списка; проверьте также папки проекта.</li><li>У нужной страницы откройте «Настройки страницы» → «Главное». Проверьте поле «Адрес страницы» и соответствие страницы именно этому товару.</li><li>Если адрес ошибочен, измените его на согласованный адрес из фактических данных выше и сохраните настройки. В это поле вводится часть после домена, а не весь URL с https://. Правильный существующий адрес сохраните.</li><li>Откройте страницу в редакторе и нажмите «Опубликовать», если она не опубликована или была изменена. Публикуйте эту страницу, а не все страницы проекта.</li><li>Если актуальный публичный URL уже известен, используйте его для сверки. Если нет, нажмите «Опубликовать» у этой страницы: в открывшемся окне найдите «Публичная ссылка на эту страницу» → «Открыть страницу» и скопируйте публичный URL. Адрес редактора tilda.cc для ссылки товара не подходит.</li><li>Вернитесь в проект → «Каталог» → откройте соответствующий товар по названию из списка.</li><li>В поле «Ссылка на страницу с описанием товара» нажмите «Выбрать страницу». Выберите найденную страницу этого товара и сравните выбранный адрес с её публичным URL.</li><li>Сохраните изменения в карточке товара и дождитесь подтверждения сохранения. Повторите привязку для остальных товаров из списка.</li></ol></details><details data-g2wm-tilda-case="missing" data-ui-keeper-key="${escapeAttr(keeper+':missing')}"><summary>Б. Страница отсутствует</summary><ol><li>Сначала убедитесь, что страницы товара нет в списке страниц и папках этого проекта. Если она найдена, используйте сценарий А.</li><li>В списке страниц проекта нажмите «Создать новую страницу».</li><li>Выберите подходящий шаблон страницы товара.</li><li>В редакторе откройте «Контент» соответствующих блоков. Укажите название товара из списка выше; описание, фотографии и характеристики перенесите из фактической карточки этого товара в Каталоге или GURU. Не добавляйте вымышленные сведения.</li><li>Откройте «Настройки страницы» → «Главное» → «Адрес страницы». Укажите согласованный адрес этого товара; часть уже используемой ссылки для этого поля приведена выше. Полный URL с доменом в поле не вставляйте.</li><li>Сохраните настройки страницы и вернитесь в редактор.</li><li>Нажмите «Опубликовать» для этой страницы.</li><li>В окне публикации найдите «Публичная ссылка на эту страницу» и нажмите «Открыть страницу»; проверьте название и содержимое товара.</li><li>Скопируйте публичный URL из окна публикации для сверки; не используйте служебный адрес редактора.</li><li>В проекте откройте «Каталог» → этот товар → «Ссылка на страницу с описанием товара» → «Выбрать страницу». Выберите созданную страницу и сверьте её ссылку с публичным URL.</li><li>Сохраните изменения товара и дождитесь подтверждения сохранения. Выполните те же действия только для оставшихся товаров, у которых нет страниц.</li></ol></details><h5>Сверка</h5><ol><li>Для каждого товара откройте его карточку в опубликованном каталоге: переход должен вести на правильную опубликованную страницу с фактическим содержимым.</li><li>После сохранения всей группы вернитесь в GURU и один раз нажмите «Повторить проверку». GURU заново прочитает Sitemap и проверит опубликованные URL.</li><li>Ожидается: действующие страницы возвращают HTTP 200, подтверждённых 404 в источнике нет. Если старая ссылка исчезла из Sitemap, GURU отметит изменение набора; это не означает восстановления страницы по старому адресу.</li><li>Если ошибка повторяется, откройте «Детали проверки», сравните точный loc с публичной ссылкой выбранной страницы и сохранённой ссылкой товара. Сверьте поле «Адрес страницы», сохранение товара и публикацию именно этой страницы. Если loc и выбранная ссылка различаются после сохранения, передайте точный URL источника, код и время поддержке Tilda.</li></ol><p>GURU не создаёт и не публикует страницы в Tilda без авторизованного доступа. Ответ «Да» уже сохранён и не заменяет проверку опубликованного результата.</p><p><a href="https://help-ru.tilda.cc/online-store/catalog" target="_blank" rel="noopener noreferrer">Карточка товара · Tilda</a> · <a href="https://help-ru.tilda.cc/link-to-page" target="_blank" rel="noopener noreferrer">Публичные адреса · Tilda</a> · <a href="https://help-ru.tilda.cc/page-actions" target="_blank" rel="noopener noreferrer">Создание страницы · Tilda</a> · <a href="https://help-ru.tilda.cc/published" target="_blank" rel="noopener noreferrer">Публикация · Tilda</a></p></details>`;
}
function g2wmTildaGuideEvent(event) {
  if(event.type!=='click')return;const button=event.target?.closest?.('[data-g2wm-tilda-guide-retry]'),guide=button?.closest?.('[data-g2wm-tilda-page-guide]');
  if(!guide?.isConnected)return;const observation=g2wmPageObservation();
  if(!observation||guide.dataset.g2wmTildaGuideContext!==JSON.stringify([observation.projectId,observation.target,observation.checkedAt]))return;
  event.preventDefault();void g2wmTildaGuideLookup(true);
}
function g2wmPageDecisionHtml(group,observation,workspace=state) {
  const model=g2wmPageDecisionModel(group,observation,workspace),text=v=>escapeHtml(String(v??''));
  const targets=model.pending.length?model.pending:model.items,mode=model.pending.length?'choose':'change';
  const keeper=JSON.stringify(['g2wm:decision',model.scope,mode,targets.map(item=>item.key).sort()]);
  const busy=g2wmDiagnosticPending?.workspace===workspace;
  const plans=[['no','Использовать штатные карточки товаров без отдельных страниц.','Tilda → проект по домену → Каталог → выбранные товары → «Ссылка на страницу с описанием товара»: очистите неверную привязку. Товары сохраняются.'],['yes','Связать товары с отдельными страницами.','Tilda → Каталог → выбранные товары → «Ссылка на страницу с описанием товара»: выберите существующую опубликованную страницу. Если нужной страницы ещё нет: проект → её редактор → «Опубликовать», затем укажите её адрес в товаре.'],['undecided','Пока не знаю. Текущее состояние сохранено без изменений источника.','']];
  const saved=plans.map(([choice,label,instruction])=>{const items=model.items.filter(item=>item.choice===choice);return items.length?`<div data-g2wm-resolution-plan="${choice}"><p><strong>${text(choice==='yes'?'Создать или восстановить необходимые страницы и связать их с товарами.':label)}</strong>${items.length!==model.items.length?' Для '+items.length+' из '+model.items.length+' товаров.':''}</p>${choice==='yes'?g2wmTildaPageGuideHtml(items,observation,workspace):instruction?'<p>'+text(instruction)+'</p>':''}${items.length!==model.items.length?'<ul>'+items.map(item=>'<li>'+text(item.name)+'</li>').join('')+'</ul>':''}</div>`:''}).join('');
  return `<div data-g2wm-cause-plan data-g2wm-resolution-group="${escapeAttr(group.key)}">${saved}${model.items.some(item=>['no','yes'].includes(item.choice))?'<p data-g2wm-integration-note>Изменение Tilda из GURU недоступно: интеграция записи не подключена. После изменения всей группы нажмите «Повторить проверку».</p>':''}<details data-g2wm-resolution-panel data-ui-keeper-key="${escapeAttr(keeper)}"><summary>${mode==='choose'?'Выбрать решение':'Изменить решение'}</summary><fieldset data-g2wm-resolution-form data-g2wm-resolution-context="${escapeAttr(model.stamp)}" data-g2wm-resolution-default="${escapeAttr(JSON.stringify(targets.map(item=>item.key)))}"><legend>${text(g2wmPageDecisionQuestion(targets.length))}</legend><details><summary>Для некоторых товаров нужен другой ответ</summary><p>Отметьте только такие товары; ответ ниже применится к выбранным. Без отметок — ко всем указанным в вопросе.</p>${targets.map(item=>`<label style="display:block;overflow-wrap:anywhere"><input type="checkbox" data-g2wm-resolution-subject value="${escapeAttr(item.key)}"> ${text(item.name)}</label>`).join('')}</details><div class="g2mu-actions">${[['no','Нет — штатные карточки'],['yes','Да — отдельные страницы'],['undecided','Пока не знаю']].map(([value,label])=>`<button type="button" data-g2wm-resolution-answer="${value}" ${busy?'disabled':''}>${label}</button>`).join('')}</div><p>Ответ сохраняет намерение. Настройки Tilda и результат проверки от этого не изменяются.</p></fieldset></details></div>`;
}
function g2wmPageDecisionCommit(group,observation,stamp,subjects,choice,workspace=state) {
  if(!['no','yes','undecided'].includes(choice)||workspace!==state||String(workspace.project?.id||'')!==String(activeProjectId)||!g2wCanEdit(g2wDef('webmaster'),'')||g2wmDiagnosticPending||!g2wmDiagnosticCurrent(workspace)||g2wmStepStatus('s21',workspace)==='not_needed'||!g2wmPageDecisionEligible(group,workspace))return false;
  const model=g2wmPageDecisionModel(group,observation,workspace);
  if(model.stamp!==stamp||observation!==g2wmPageObservation(workspace)||!Array.isArray(subjects)||!subjects.length||subjects.some(key=>!model.items.some(item=>item.key===key)))return false;
  const keys=[...new Set(subjects)];if(keys.every(key=>model.items.find(item=>item.key===key).choice===choice))return false;
  const decision={version:1,scope:model.scope,subjects:keys,choice,decidedAt:new Date().toISOString(),evidence:{source:'user_intent',observationCheckedAt:observation.checkedAt}};
  g2wmDiagnosticSaveReview('s21',{pageDecisionsV1:[...(g2wmReviews(workspace).s21?.pageDecisionsV1||[]),decision]},workspace);
  g2wSave();g2wRefresh({changedCardId:'webmaster'});return true;
}
function g2wmPageDecisionClick(event) {
  const button=event.target?.closest?.('[data-g2wm-resolution-answer]');
  if(!button||!button.isConnected||button.disabled)return;
  const form=button.closest('[data-g2wm-resolution-form]'),node=button.closest('[data-g2wm-resolution-group]'),observation=g2wmPageObservation();
  if(!form||!node||!observation)return;
  const group=g2wmPageCauseGroups(observation.pages.filter(page=>page.result!=='passed')).find(group=>group.key===node.dataset.g2wmResolutionGroup);if(!group)return;
  let subjects=[...form.querySelectorAll('[data-g2wm-resolution-subject]:checked')].map(input=>input.value);
  try{if(!subjects.length)subjects=JSON.parse(form.dataset.g2wmResolutionDefault)}catch{return}
  event.preventDefault();const panel=form.closest('[data-g2wm-resolution-panel]');if(panel)panel.open=false;
  g2wmPageDecisionCommit(group,observation,form.dataset.g2wmResolutionContext,subjects,button.dataset.g2wmResolutionAnswer);
}
function g2wmHowToHtml(id, content, activeHelp = false) {
  // The existing contextual help keeps its path-based disclosure preference.
  const attrs = activeHelp ? "data-g2wm-manual-help" : `class="g2mu-guide g2wm-guide" data-ui-keeper-key="g2wm:guide:${id}"`;
  return `<details ${attrs}><summary>Как сделать</summary><div class="g2mu-guide-body">${content}</div></details>`;
}
function g2wmPageHowToHtml(step) {
  return g2wmHowToHtml(step.id, `<ol>
    <li>Нажмите «Проверить», чтобы GURU проверил опубликованные URL этого проекта.</li>
    <li>Откройте результат проблемной страницы и сверку причины. Используйте инструкцию «Как исправить» для конкретного адреса.</li>
    <li>После исправления и публикации повторите проверку.</li>
  </ol>`);
}
function g2wmPageReportHtml(step) {
  const o=g2wmPageObservation(),status=g2wmStepStatus('s21'),current=g2wmDiagnosticCurrent();
  if(!o?.coverage||String(g2wPlatform()).toLowerCase()!=='tilda'||!current||status==='not_needed')return g2wmPageTechnicalReportHtml(step);
  const text=v=>escapeHtml(String(v??'')),checking=g2wmDiagnosticPending?.workspace===state&&g2wmDiagnosticPending.projectId===activeProjectId&&g2wmDiagnosticPending.stepId==='s21';
  const busy=checking||g2wmTildaGuidePending?.workspace===state;
  const problems=o.pages.filter(p=>p.result!=='passed'),groups=g2wmPageCauseGroups(problems),eligible=groups.filter(group=>g2wmPageDecisionEligible(group));
  const pending=eligible.some(group=>g2wmPageDecisionModel(group,o).pending.length),unknown=problems.some(p=>p.result==='unknown');
  const label=checking?'Проверяется':status==='ready'?(o.comparison?.fixed?.length?'Исправлено':'Готово'):status==='problem'?'Ожидает действия':'Не удалось проверить';
  const cause=groups.some(group=>group.mismatch)?'Не удалось сопоставить URL с исходной записью. Требуется повторная проверка в GURU.':eligible.length===1&&eligible[0].items.length===problems.length?`Неработающие ссылки ${problems.length} товаров в каталоге Tilda.`:problems.length?(unknown?'Часть адресов не удалось достоверно проверить.':'Обнаружены ошибки опубликованных страниц; причины сохранены в деталях.'):'Подтверждённых проблем не найдено.';
  const actionRequired=eligible.some(group=>g2wmPageDecisionModel(group,o).items.some(item=>['no','yes'].includes(item.choice)));
  const solution=pending?'Уточнить назначение страниц.':eligible.length?(actionRequired?'Выполнить сохранённый план.':'Пока не знаю — состояние сохранено без изменений.'):status==='ready'?'Проверка завершена.':'Повторите проверку после устранения указанной причины.';
  const safeLink=raw=>{try{const u=new URL(raw),host=new URL(o.target).hostname.replace(/^www\./,'');return ['http:','https:'].includes(u.protocol)&&!u.username&&!u.password&&!u.port&&[host,'www.'+host].includes(u.hostname)?u.href:''}catch{return ''}};
  const recordLink=page=>['fixed','products','categories','custom'].includes(page.group)&&page.id?`<button type="button" data-g2wm-platform-url data-g2wm-url-group="${escapeAttr(page.group)}" data-g2wm-url-id="${escapeAttr(page.id)}">Исходная запись в GURU →</button>`:'';
  const visible=problems.map(page=>{const url=page.input||page.url,href=safeLink(url),change={new:'Новая',existing:'Существующая',unverified:'Не удалось перепроверить'}[o.comparison?.states?.[url]];return `<article data-g2wm-page-result="${escapeAttr(page.result)}" data-g2wm-page-input="${escapeAttr(url)}" style="overflow-wrap:anywhere"><p><strong>${text(page.name||url)}</strong>${page.name&&page.name!==url?'<br>'+text(url):''}${change?'<br><small data-g2wm-error-change="'+escapeAttr(o.comparison.states[url])+'">'+text(change)+'</small>':''}</p>${recordLink(page)}${href?'<a href="'+escapeAttr(href)+'" target="_blank" rel="noopener noreferrer">Открыть адрес ↗</a>':''}</article>`}).join('');
  const technical=groups.map(group=>`<section><h5>${group.mismatch?'Обработка URL в GURU':group.code?'HTTP '+text(group.code):'Не удалось проверить'}</h5>${group.items.map(page=>{const d=g2wmPageSourceDiagnosis(page,o.pages);return `<article data-g2wm-technical-input="${escapeAttr(page.input||page.url)}" style="overflow-wrap:anywhere"><p><strong>${text(page.input||page.url)}</strong><br>HTTP ${text(page.code??'ответ не получен')}${page.url!==page.input?'<br>Конечный адрес: '+text(page.url):''}</p><p>${text(d.cause)}</p>${d.proof.length?'<div data-g2wm-source-proof>'+d.proof.map(source=>'<p>Источник: '+(safeLink(source.url)?'<a href="'+escapeAttr(safeLink(source.url))+'" target="_blank" rel="noopener noreferrer">'+text(source.url)+'</a>':text(source.url))+'<br>XML &lt;loc&gt;: <code>'+text(source.rawLoc)+'</code><br>Значение: '+text(source.loc)+'<br>Проверенный URL: '+text(source.resolvedUrl||page.input)+'</p>').join('')+'</div>':''}${!g2wmPageDecisionEligible(group)?[...new Set([d.action,...(!d.mismatch&&(!d.proof.length||![404,410].includes(page.code))?(page.issues||[]).map(issue=>g2wmPageCheckAction({...page,issues:[issue]})):[])])].map(action=>'<p>'+text(action)+'</p>').join('')+'<p>'+text(d.path)+'</p><p>'+text(d.result)+'</p>'+(d.mode?'<p>'+text(d.mode)+'</p>':'')+(d.obsolete?'<p>'+text(d.obsolete)+'</p>':''):''}</article>`}).join('')}</section>`).join('');
  return `<article class="g2mu-step g2wm-step" data-g2wm-diagnostic data-g2wm-step="s21" data-g2sb-step-id="s21"><div class="g2mu-step-heading"><span class="g2mu-number">${step.number}</span><span class="g2mu-step-marker" aria-hidden="true">${status==='ready'?'✓':status==='problem'?'!':''}</span><div><h5>${text(step.title)}</h5><p>${text(step.what)}</p></div><span class="g2mu-step-status g2wm-step-status" data-g2wm-status="${status}">${g2wmLabel(status)}</span></div>${g2wmPageHowToHtml(step)}<p><strong>${text(label)}</strong></p>${g2wmOutcomeHtml(g2wmOauthUi().stepOutcomes.s21)}<div data-g2wm-page-summary aria-live="polite"><p>Доступно: <strong>${o.coverage.available} из ${o.coverage.total}</strong>.<br>Проблемы: <strong>${o.coverage.problems}</strong>.${o.coverage.unknown?'<br>Не удалось проверить: '+o.coverage.unknown+'.':''}<br>Причина: ${text(cause)}<br>Решение: ${text(solution)}</p></div>${eligible.map(group=>g2wmPageDecisionHtml(group,o)).join('')}${groups.filter(group=>!g2wmPageDecisionEligible(group)).map(g2wmCausePlanHtml).join('')}<div class="g2mu-actions"><button type="button" class="g2sb-auto" data-g2wm-diagnose="s21" ${g2wmReviews().s21?.method==='automatic'?'data-g2wm-force':''} ${busy?'disabled':''}>${checking?'Проверяется…':g2wmReviews().s21?.method==='automatic'?'Повторить проверку':'Проверить'}</button></div><div data-g2wm-page-problems>${visible}</div><details data-g2wm-diagnostic-details data-ui-keeper-key="g2wm:diagnostic:s21"><summary>Детали проверки</summary><p>Проверено: ${o.coverage.checked} из ${o.coverage.total}. ${text(new Date(o.checkedAt).toLocaleString('ru-RU'))}; ${text(((o.durationMs||0)/1000).toLocaleString('ru-RU',{maximumFractionDigits:1}))} с.</p><p>${o.coverage.complete?'Проверен весь установленный набор URL.':'Проверка неполная; готовность не подтверждена.'}</p>${(o.coverage.limitations||[]).map(v=>'<p>'+text(v)+'</p>').join('')}${g2wmComparisonHtml(o,g2wmReviews().s21)}${technical}<details data-g2wm-page-success data-ui-keeper-key="g2wm:page-success"><summary>Успешные результаты · ${o.pages.filter(p=>p.result==='passed').length}</summary>${o.pages.filter(p=>p.result==='passed').map(p=>'<p>'+text(p.input)+' — HTTP '+text(p.code)+'</p>').join('')}</details><details><summary>Исходные результаты, решения и история</summary><pre style="white-space:pre-wrap;overflow-wrap:anywhere">${text(JSON.stringify(g2wmReviews().s21||{},null,2))}</pre></details></details></article>`;
}
function g2wmPageTechnicalReportHtml(step) {
  const status=g2wmStepStatus('s21'),o=g2wmPageObservation(),current=g2wmDiagnosticCurrent();
  const busy=g2wmDiagnosticPending?.workspace===state&&g2wmDiagnosticPending.projectId===activeProjectId||g2wmTildaGuidePending?.workspace===state;
  const text=v=>escapeHtml(String(v??'')),coverage=o?.coverage;
  const pages=current?o.pages:[],problems=pages.filter(p=>p.result!=='passed').sort((a,b)=>(a.result==='failed'?0:1)-(b.result==='failed'?0:1));
  const groups=g2wmPageCauseGroups(problems),comparison=o?.comparison;
  const changeLabel={new:'Новая',existing:'Существующая',fixed:'Исправлена',unverified:'Не удалось перепроверить'};
  const safeLink=raw=>{try{const u=new URL(raw),host=new URL(g2AutoSiteTarget()).hostname.replace(/^www\./,'');return ['http:','https:'].includes(u.protocol)&&!u.username&&!u.password&&!u.port&&[host,'www.'+host].includes(u.hostname)?u.href:''}catch{return ''}};
  const sourceNames={passport:'Паспорт проекта',platform:'Платформа GURU',previous_http:'Прежний фактический HTTP 200',sitemap:'Sitemap',requested_url:'Сохранённый URL'};
  const row=p=>{
    const href=safeLink(p.input||p.url),record=['fixed','products','categories','custom'].includes(p.group)&&p.id,d=g2wmPageSourceDiagnosis(p,pages),problem=p.result!=='passed';
    const detailKey='g2wm:page-fix:'+String(p.input||p.url);
    const actions=[...new Set((p.issues||[]).map(issue=>g2wmPageCheckAction({...p,issues:[issue]})))];
    return `<article data-g2wm-page-result="${escapeAttr(p.result)}" data-g2wm-page-input="${escapeAttr(p.input||p.url)}" style="overflow-wrap:anywhere"><p><strong>${problem?'Проблема: ':''}${text(p.name||p.input||p.url)}</strong>${p.name&&p.name!==(p.input||p.url)?'<br>'+text(p.input||p.url):''}<br>${p.code?'HTTP '+text(p.code):'HTTP-ответ не получен'}${comparison?.states?.[p.input||p.url]?'<br><small data-g2wm-error-change="'+escapeAttr(comparison.states[p.input||p.url])+'">'+text(changeLabel[comparison.states[p.input||p.url]]||'')+'</small>':''}${p.url!==p.input?'<br>Конечный адрес: '+text(p.url):''}</p>${problem?`<p><strong>Причина:</strong> ${text(d.cause)}</p><details data-g2wm-page-fix="${escapeAttr(p.input||p.url)}" data-ui-keeper-key="${escapeAttr(detailKey)}"><summary>Как исправить</summary><p><strong>Что сделать:</strong> ${text(d.action)}</p><p><strong>Где нажать:</strong> ${text(d.path)}</p><p><strong>Результат:</strong> ${text(d.result)}</p>${d.mode?'<p>'+text(d.mode)+'</p>':''}${d.obsolete?'<details><summary>Адрес больше не нужен</summary><p>'+text(d.obsolete)+'</p></details>':''}${!d.proof.length||![404,410].includes(p.code)?actions.filter(v=>v!==d.action).map(v=>'<p>'+text(v)+'</p>').join(''):''}${d.proof.length?`<details data-g2wm-source-proof><summary>Исходные записи Sitemap · ${d.proof.length}</summary>${d.proof.map(v=>'<p>Файл: '+text(v.url)+'<br>XML &lt;loc&gt;: <code>'+text(v.rawLoc)+'</code><br>Значение: '+text(v.loc)+'<br>Проверенный URL: '+text(v.resolvedUrl||p.input)+'</p>').join('')}</details>`:''}<a href="https://help-ru.tilda.cc/search-engine" target="_blank" rel="noopener noreferrer">Инструкция Tilda ↗</a>${record?`<p><button type="button" data-g2wm-platform-url data-g2wm-url-group="${escapeAttr(p.group)}" data-g2wm-url-id="${escapeAttr(p.id)}">Открыть запись URL в GURU →</button></p>`:''}${href?'<p><a href="'+escapeAttr(href)+'" target="_blank" rel="noopener noreferrer">Открыть страницу ↗</a></p>':''}</details>`:`<p>Источники: ${text([...new Set((p.sources||[]).map(s=>sourceNames[s.type]||s.type))].join('; ')||'Сохранённая проверка')}.</p>`}</article>`;
  };
  const label=status==='not_needed'?'Не требуется':busy?'Проверяется':!o?'Требует действия':!current?'Требует действия':status==='ready'?'Готово':status==='problem'?'Требует действия':'Не удалось проверить';
  const summary=current&&coverage?`<div aria-live="polite" data-g2wm-page-summary><p>Проверено: <strong>${coverage.checked} из ${coverage.total}</strong>.<br>Доступно: ${coverage.available}.<br>Проблемы: <strong>${coverage.problems}</strong>.${coverage.unknown?`<br>Не удалось проверить / требуется сверка: ${coverage.unknown}.`:""}<br>Время проверки: ${text(((o.durationMs||0)/1000).toLocaleString('ru-RU',{maximumFractionDigits:1}))} с · ${text(new Date(o.checkedAt).toLocaleString('ru-RU'))}.</p><p>${coverage.complete?'Проверен весь установленный набор подтверждённых URL.':'Диагностика частично завершена; готовность полного набора не подтверждена.'} Охват ограничен известными адресами GURU и прочитанными Sitemap.</p>${(coverage.limitations||[]).map(v=>'<p>'+text(v)+'</p>').join('')}</div>`:`<p>${!o?'Нажмите «Проверить»: GURU соберёт подтверждённые адреса проекта и Sitemap и проверит их за один запуск.':'Результат устарел или получен без сведений о полноте набора. Выполните общую проверку повторно.'}</p>`;
  const success=pages.filter(p=>p.result==='passed');
  const excluded=current?o.discovery?.excluded||[]:[];
  const reasons={not_confirmed_publication:'Публикация не подтверждена; адрес из Платформы не считается существующей страницей',outside_project:'Вне публичного домена проекта или ссылка редактора',draft:'Черновик / страница не опубликована',service_template:'Шаблон служебной страницы 404'};
  return `<article class="g2mu-step g2wm-step" data-g2wm-diagnostic data-g2wm-step="s21" data-g2sb-step-id="s21"><div class="g2mu-step-heading"><span class="g2mu-number">${step.number}</span><span class="g2mu-step-marker" style="cursor:default" aria-hidden="true">${status==='ready'?'✓':status==='problem'?'!':''}</span><div><h5>${text(step.title)}</h5><p>${text(step.what)}</p></div><span class="g2mu-step-status g2wm-step-status" data-g2wm-status="${status}">${g2wmLabel(status)}</span></div>${g2wmPageHowToHtml(step)}<p><strong>Текущее состояние: ${text(label)}</strong></p>${summary}${current?g2wmComparisonHtml(o,g2wmReviews().s21):''}<div class="g2mu-actions"><button type="button" class="g2sb-auto" data-g2wm-diagnose="s21" ${g2wmReviews().s21?.method==='automatic'?'data-g2wm-force':''} ${busy||!g2AutoSiteTarget()||status==='not_needed'?'disabled':''}>${busy?'Проверяется…':o?'Повторить проверку':'Проверить'}</button></div>${problems.length?'<p>Исправьте все перечисленные проблемы и один раз нажмите «Повторить проверку».</p>':''}${groups.map(group=>`<section class="g2wm-search-stage" data-g2wm-page-problem-group><h5>${text(group.mismatch?'Обработка URL в GURU':group.shared?'Ссылки Sitemap ведут на отсутствующие страницы':group.code?'HTTP '+group.code:group.items[0].issues?.[0]?.message||'Не удалось проверить')} · ${group.items.length}</h5>${g2wmCausePlanHtml(group)}${group.items.map(row).join('')}</section>`).join('')}<details data-g2wm-page-success data-ui-keeper-key="g2wm:page-success"><summary>Успешные результаты · ${success.length}</summary>${success.map(row).join('')}</details><details data-g2wm-diagnostic-details data-ui-keeper-key="g2wm:diagnostic:s21"><summary>Детали проверки, источники и история</summary><p>${text(o?.note||'Данные появятся после проверки. HTTP 200 не подтверждает присутствие в поиске Яндекса.')}</p>${excluded.length?`<details><summary>Не включены в применимый набор · ${excluded.length}</summary>${excluded.map(p=>`<p>${text(p.name||p.url)}<br>${text(p.url)}<br>${text(reasons[p.reason]||p.reason)}</p>`).join('')}<p>Эти записи не удаляются и не создают ошибку сайта. Опубликованный URL может подтвердиться новым Sitemap или фактическим результатом проверки.</p></details>`:''}<pre style="white-space:pre-wrap;overflow-wrap:anywhere">${text(JSON.stringify(g2wmReviews().s21||{},null,2))}</pre><a href="https://yandex.ru/support/webmaster/ru/indexing-options/sitemap" target="_blank" rel="noopener noreferrer">Sitemap · официальный источник</a></details></article>`;
}
// OAuth credentials stay on the local server/OS keychain. This cache is UI state only.
const g2wmOauthUiCache = new WeakMap();
function g2wmOauthUi(workspace=state) {
  const target=g2AutoSiteTarget(workspace),old=g2wmOauthUiCache.get(workspace);
  if(old?.target===target)return old;
  const ui={target,info:null,pending:false,pendingAction:'',pendingStep:'',attempted:false,draft:'',configuredClientId:'',error:'',startUrl:'',launchClientId:'',launchEpoch:'',launchAttemptedId:'',mountNode:null,awaitingAuthorization:false,authConnectionId:'',authStartedAt:0,authUntil:0,outcome:null,stepOutcomes:{}};g2wmOauthUiCache.set(workspace,ui);return ui;
}
async function g2wmOauthRequest(action,payload) {
  try{
    const timeout=action==='recrawl'?120000:action==='data'?90000:action==='configure'?35000:payload.audit?85000:20000;
    const r=await fetch('/api/yandex-callback?integration=webmaster&phase=api',{method:'POST',cache:'no-store',headers:{'Content-Type':'application/json','X-GURU-Webmaster':'1'},body:JSON.stringify({action,...payload}),signal:AbortSignal.timeout(timeout)});
    let data;try{data=await r.json();}catch{throw Object.assign(Error('Локальный сервер вернул некорректный ответ. Нажмите «Повторить запуск авторизации».'),{code:'invalid_response'});}
    if(!r.ok||!data.ok)throw Object.assign(Error(data.message||`Локальный сервер вернул HTTP ${r.status}. Повторите запуск авторизации.`),{code:data.error||'server_error',info:data});return data;
  }catch(e){
    if(e.name==='TimeoutError'||e.name==='AbortError')throw Object.assign(Error('Локальный сервер не ответил вовремя. Проверьте, разблокирована ли Связка ключей macOS, и повторите запуск авторизации.'),{code:'timeout'});
    if(typeof e.code==='string')throw e;
    throw Object.assign(Error('Не удалось связаться с локальным сервером GURU. Проверьте, что localhost:3000 доступен, и повторите запуск авторизации.'),{code:'network_unavailable'});
  }
}
function g2wmOauthClientId(ui){return ui.draft.trim()||ui.info?.clientId||'';}
function g2wmOauthLaunchReady(ui){return !!ui.startUrl&&ui.launchClientId===g2wmOauthClientId(ui);}
function g2wmOauthClearLaunch(ui){ui.startUrl='';ui.launchClientId='';}
function g2wmOauthMounted(workspace,ui){
  if(state!==workspace||g2wmOauthUiCache.get(workspace)!==ui||String(activeProjectId)!==String(workspace.project?.id||'')||ui.target!==g2AutoSiteTarget(workspace)||activeView!=='gate')return false;
  if(activeGateId==='gate-5')return !!els.contentArea.querySelector('[data-g2wm-monitoring]');
  return activeGateId==='gate-2'&&!!els.contentArea.querySelector('.g2w-workspace [data-g2sb-id="company-webmaster"]');
}
function g2wmRefreshApiView() {
  // A request can finish after navigation. Drop detached views that still
  // show the previous observation or a disabled button, and refresh the DOM
  // still on screen if the next Gate has been selected but has yet to render.
  guruGateViewCache.delete('gate-2');
  guruGateViewCache.delete('gate-5');
  if (activeView === 'gate' && activeGateId === 'gate-2') g2wRefresh({changedCardId:'webmaster'});
  else g2wmRefresh(els.contentArea.querySelector('.g2w-workspace [data-g2sb-id="company-webmaster"]'));
  if (typeof g2yCompanyRefreshAudit === 'function') g2yCompanyRefreshAudit();
  const panel = els.contentArea.querySelector('[data-g2wm-monitoring]');
  if (!panel) return;
  for (const step of G2WM_MONITORING_STEPS) {
    const row = panel.querySelector(`[data-g2wm-step="${step.id}"]`);
    if (row) g2wmReplaceDiagnosticRow(row, step);
  }
}
function g2wmOauthScheduleLaunch(workspace=state,ui=g2wmOauthUi(workspace)){
  if (activeGateId !== 'gate-2') return;
  const id=g2wmOauthClientId(ui),current=()=>g2wmOauthMounted(workspace,ui);
  if(document.hidden||!current()||ui.pending||ui.setupAuditRunning||ui.awaitingAuthorization||(ui.info?.status==='connected'&&ui.info.siteAccessStatus!=='forbidden')||(!ui.info?.configured&&ui.configuredClientId!==id)||!id||!/^[a-f\d]{32}$/i.test(id)||![ui.info?.clientId,ui.configuredClientId].includes(id)||g2wmOauthLaunchReady(ui)||ui.launchAttemptedId===id)return;
  queueMicrotask(()=>{if(!document.hidden&&current()&&!ui.pending&&!ui.setupAuditRunning&&!ui.awaitingAuthorization&&ui.launchAttemptedId!==id&&!g2wmOauthLaunchReady(ui)){ui.launchAttemptedId=id;void g2wmOauthAction('connect');}});
}
async function g2wmOauthAction(action,options={}) {
  const workspace=state,projectId=String(activeProjectId),ui=g2wmOauthUi(workspace),target=ui.target;
  if (ui.pending || ui.setupAuditRunning && !options.setupAudit || !target ||
      !g2wCanEdit(g2wDef('webmaster'), '') || String(workspace.project?.id) !== projectId) return;
  const current=()=>state===workspace&&String(activeProjectId)===projectId&&g2wmOauthUiCache.get(workspace)===ui&&g2AutoSiteTarget(workspace)===target;
  if(!['connect','check','status','disconnect'].includes(action))return;
  ui.pending=true;ui.pendingAction=action;ui.pendingStep=options.stepId||'';ui.error='';ui.attempted=true;
  try {
    g2wmRefreshApiView();
    const payload={projectId,target};if(action==='check'){payload.force=true;if(options.setupAudit)payload.audit=true;}if(action==='status'&&ui.startUrl)payload.launchHandle=new URL(ui.startUrl).searchParams.get('ticket');
    if(action==='connect'){payload.clientId=g2wmOauthClientId(ui);ui.launchAttemptedId=payload.clientId;ui.awaitingAuthorization=false;ui.authUntil=0;}
    if(action==='connect'&&ui.configuredClientId!==payload.clientId&&(!ui.info?.configured||payload.clientId!==ui.info?.clientId)){await g2wmOauthRequest('configure',{clientId:payload.clientId,applicationType:'user-authorization',redirectUri:'http://localhost:3000/api/yandex-callback?integration=webmaster'});if(!current())return;ui.configuredClientId=payload.clientId;}
    const data=await g2wmOauthRequest(action,payload);if(!current())return;
    if(action==='connect') {
      let u;try{u=new URL(data.startUrl);}catch{throw Object.assign(Error('Сервер не вернул адрес запуска входа. Повторите запуск авторизации.'),{code:'invalid_launch_url'});}
      if(u.origin!=='http://localhost:3000'||u.pathname!=='/api/yandex-callback'||u.username||u.password||u.hash||u.searchParams.size!==3||u.searchParams.get('integration')!=='webmaster'||u.searchParams.get('phase')!=='launch'||!/^[A-Za-z0-9_-]{43}$/.test(u.searchParams.get('ticket')||''))throw Object.assign(Error('Сервер не вернул корректный адрес запуска входа. Повторите запуск авторизации.'),{code:'invalid_launch_url'});
      if(!/^[A-Za-z0-9_-]{24}$/.test(data.launchEpoch||''))throw Error('Сервер не подтвердил текущий запуск. Проверьте подключение и повторите.');
      g2wmOauthClearLaunch(ui);ui.startUrl=u.href;ui.launchClientId=payload.clientId;ui.launchEpoch=data.launchEpoch;ui.awaitingAuthorization=false;
    } else if(action==='disconnect'){ui.info={...ui.info,...data,status:'disconnected',accessDiagnostic:null};g2wmOauthClearLaunch(ui);ui.awaitingAuthorization=false;ui.authUntil=0;ui.launchAttemptedId=g2wmOauthClientId(ui);g2wmClearSetupApi(workspace);}
    else {
      if(data.projectId!==projectId||data.target!==target)throw Error('Ответ относится к другому проекту.');
      if((ui.launchEpoch&&data.launchEpoch!==ui.launchEpoch)||data.launchContextValid===false){g2wmOauthClearLaunch(ui);ui.launchAttemptedId='';ui.awaitingAuthorization=false;ui.authUntil=0;}
      if(data.siteAccessStatus==='forbidden'&&ui.info?.siteAccessStatus!=='forbidden')ui.launchAttemptedId='';
      ui.launchEpoch=data.launchEpoch||ui.launchEpoch;ui.info=data;
      if(action==='check')g2wmActionOutcome(ui,options.stepId||'check','API Яндекс Вебмастера','Авторизация и права на выбранный сайт подтверждены.',data.checkedAt||new Date(data.verifiedAt).toISOString(),!!data.cached);
      if(ui.awaitingAuthorization&&((data.connectionId&&data.connectionId!==ui.authConnectionId)||(data.accessDiagnostic&&Date.parse(data.accessDiagnostic.checkedAt)>ui.authStartedAt)||Date.now()>=ui.authUntil)){const expired=Date.now()>=ui.authUntil&&!(data.connectionId&&data.connectionId!==ui.authConnectionId);ui.awaitingAuthorization=false;ui.authUntil=0;g2wmOauthClearLaunch(ui);if(expired)ui.error='Время ожидания разрешения Яндекса истекло. Нажмите «Повторить запуск авторизации».';}
      const previousSetup = g2wmReviews(workspace).s12?.setupApiV1;
      if (!options.setupAudit && previousSetup?.status === 'connected' &&
          (data.status !== 'connected' || previousSetup.connectionId !== data.connectionId))
        g2wmClearSetupApi(workspace);
      return data;
    }
  }catch(e){if(current()){g2wmActionOutcome(ui,options.stepId||action,action==='check'?'API Яндекс Вебмастера':'Локальный сервер GURU','Не удалось выполнить операцию. '+(e.message||''),new Date().toISOString());ui.error=e.message||'Не удалось проверить подключение. Повторите запуск авторизации.';if(action==='connect'){g2wmOauthClearLaunch(ui);ui.awaitingAuthorization=false;}if(action==='check'){
      let info=e.info;if(!info||info.projectId!==projectId||info.target!==target){try{info=await g2wmOauthRequest('status',{projectId,target});}catch{info=null;}}
      if(current()&&info){if(info.siteAccessStatus==='forbidden'&&ui.info?.siteAccessStatus!=='forbidden')ui.launchAttemptedId='';ui.info=info;}
      if (current() && options.setupAudit) return { error: e.code || 'connection_error' };
      if (current() && ['host_not_found', 'host_not_verified', 'permission_missing', 'authorization_revoked', 'authorization_required'].includes(e.code))
        g2wmClearSetupApi(workspace);
    }}}
  finally{
    ui.pending=false;ui.pendingAction='';ui.pendingStep='';
    if(current()){try{g2wmRefreshApiView();}catch{ui.error='Не удалось обновить панель подключения. Откройте блок Вебмастера снова и повторите запуск.';}g2wmOauthScheduleLaunch(workspace,ui);}
  }
}
// 3.1–3.3: each step reads only its own official API method. Own pending flag per step:
// no shared lock, no batch refresh, other steps' saved data stay untouched.
async function g2wmApiStepRun(id){
  const workspace=state,projectId=String(activeProjectId),ui=g2wmOauthUi(workspace),target=ui.target,pending=ui.stepPending||(ui.stepPending={});
  if(!['s31','s32','s33'].includes(id)||pending[id]||(id==='s31'&&ui.recrawlPending)||(ui.pending&&ui.pendingAction!=='status')||!target||!g2wCanEdit(g2wDef('webmaster'),'')||String(workspace.project?.id)!==projectId)return;
  const current=()=>state===workspace&&String(activeProjectId)===projectId&&g2wmOauthUiCache.get(workspace)===ui&&g2AutoSiteTarget(workspace)===target;
  const attempt=(code,info)=>g2wmDiagnosticSaveReview(id,{lastApiAttemptV1:{status:'connection_error',error:code||'connection_error',checkedAt:new Date().toISOString(),projectId,target,connectionId:info?.connectionId||ui.info?.connectionId||'',fingerprint:g2wmApiFingerprint(id,workspace)}},workspace);
  pending[id]=true;delete ui.stepOutcomes[id];
  try{
    g2wmRefreshApiView();
    const data=await g2wmOauthRequest('data',{projectId,target,stepIds:[id]});if(!current())return;
    const step=data.steps?.[id];
    if(data.projectId!==projectId||data.target!==target||data.status!=='connected'||!data.hostId||!step)throw Error('Ответ относится к другому сайту.');
    const observation={...step,projectId,target,userId:data.userId,hostId:data.hostId,clientId:data.clientId,connectionId:data.connectionId,fingerprint:g2wmApiFingerprint(id,workspace)};
    g2wmDiagnosticSaveReview(id,step.status==='connection_error'?{lastApiAttemptV1:observation}:{apiObservationV1:observation,lastApiAttemptV1:(({values,events,...meta})=>meta)(observation)},workspace);
    const {steps,...info}=data;ui.info={...ui.info,...info,accessDiagnostic:data.accessDiagnostic||null};
  }catch(e){
    if(!current())return;
    let info=e.info;if(!info||info.projectId!==projectId||info.target!==target){try{info=await g2wmOauthRequest('status',{projectId,target});}catch{info=null;}}
    if(!current())return;
    if(info){if(info.siteAccessStatus==='forbidden'&&ui.info?.siteAccessStatus!=='forbidden')ui.launchAttemptedId='';ui.info=info;}
    attempt(e.code,info);ui.stepOutcomes[id]={source:'API Яндекс Вебмастера',result:e.message||'Не удалось получить данные.',checkedAt:new Date().toISOString(),cached:false};
  }finally{
    delete pending[id];
    if(current()){if(typeof guruGateReadinessCache!=='undefined')guruGateReadinessCache.delete('gate-2');g2wSave();try{g2wmRefreshApiView();}catch{}}
  }
}
function g2wmOauthUiLabel(ui){
  if(ui.pending)return ui.pendingAction==='connect'?'Готовлю вход в Яндекс…':ui.pendingAction==='check'?'Проверяю авторизацию и права…':'Загружаю состояние подключения…';
  if(ui.awaitingAuthorization)return 'Ожидается подтверждение в Яндексе';
  return g2wmOauthLaunchReady(ui)&&(!ui.info?.status||ui.info.status==='disconnected')?'Адрес авторизации готов':g2wmOauthLabel(ui.info);
}
function g2wmOauthConnectHtml(label,primary=false){
  const ui=g2wmOauthUi(),mark=primary?' data-g2wm-oauth-primary':'';
  if((!ui.pending||ui.pendingAction==='status')&&g2wmOauthLaunchReady(ui))return `<a role="button" class="g2sb-auto"${mark} data-g2wm-oauth-launch href="${escapeAttr(ui.startUrl)}" target="_blank" rel="noopener noreferrer">${escapeHtml(label)}</a>`;
  return `<button type="button" class="g2sb-auto"${mark} data-g2wm-oauth-action="connect" ${ui.pending||!ui.target?'disabled':''}>${escapeHtml(label)}</button>`;
}
function g2wmOauthScheduleStatus(){const workspace=state,ui=g2wmOauthUi();if(!ui.target||ui.attempted)return;queueMicrotask(()=>{if(g2wmOauthMounted(workspace,ui)&&!ui.pending&&!ui.attempted)void g2wmOauthAction('status');});}
// Full page coverage for 3.1: saved technical facts + official API lists. No new scan here.
const G2WM_EXCLUSION_REASONS=Object.freeze({
  NOTHING_FOUND:['Яндекс не знает страницу или она долго была недоступна.','recrawl',true],
  HOST_ERROR:['Робот Яндекса не смог подключиться к серверу.','host',true],
  REDIRECT_NOTSEARCHABLE:['Адрес перенаправляет на другую страницу; в поиске участвует целевой адрес.','redirect',false],
  HTTP_ERROR:['При обходе страница вернула HTTP-ошибку.','http_error',true],
  NOT_CANONICAL:['В поиске участвует канонический адрес из rel="canonical".','canonical',false],
  NOT_MAIN_MIRROR:['Страница относится к неглавному зеркалу сайта.','mirror',true],
  PARSER_ERROR:['Робот не смог получить содержимое страницы.','http_error',true],
  ROBOTS_HOST_ERROR:['robots.txt запрещает индексирование всего сайта.','robots_blocked',true],
  ROBOTS_URL_ERROR:['robots.txt запрещает индексирование страницы.','robots_blocked',true],
  DUPLICATE:['Страница дублирует другую страницу, которая уже в поиске.','duplicate',true],
  LOW_QUALITY:['Алгоритм поиска пока не включил страницу; она может появиться автоматически.','quality',true],
  CLEAN_PARAMS:['Адрес исключён директивой Clean-param в robots.txt.','clean',false],
  NO_INDEX:['Страница закрыта метатегом noindex.','noindex',true],
  OTHER:['У робота Яндекса нет актуальных данных о странице.','recrawl',true]
});
const G2WM_RECRAWL_HELP='Яндекс Вебмастер → Индексирование → Переобход страниц: вставьте этот URL → «Отправить». После переобхода проверьте, появилась ли страница в поиске.';
function g2wmUrlKey(value){try{const u=new URL(value);if(!['http:','https:'].includes(u.protocol))return '';return u.hostname.toLowerCase().replace(/^www\./,'')+(u.pathname.replace(/\/+$/,'')||'/')+u.search;}catch{return ''}}
function g2wmExclusionAction(kind,workspace=state){
  const tilda=String(g2wPlatform(workspace)).toLowerCase()==='tilda';
  if(['http_error','noindex','robots_blocked'].includes(kind))return g2wmShortInstruction(kind,workspace)+' Затем: '+G2WM_RECRAWL_HELP;
  return ({
    recrawl:G2WM_RECRAWL_HELP,
    host:'Проверьте доступность сайта общей проверкой шага 2.1. Если ошибка повторяется, передайте поддержке '+(tilda?'Tilda':'хостинга')+' URL и время. После восстановления Яндекс переобойдёт страницу сам.',
    mirror:'Сверьте главное зеркало: шаг 1.1 и блок «Домен и HTTPS». В поиске должен участвовать адрес из Паспорта проекта.',
    duplicate:(tilda?'Tilda → проект → нужная страница → Настройки страницы → SEO: задайте уникальные заголовок и описание, при необходимости дополните текст страницы → «Сохранить» → «Опубликовать».':'В SEO-настройках страницы задайте уникальные заголовок и описание, при необходимости дополните текст и опубликуйте.')+' Если дубль задуман, укажите canonical на основную страницу. Затем: '+G2WM_RECRAWL_HELP,
    quality:(tilda?'Tilda → проект → нужная страница: дополните уникальный полезный текст; Настройки страницы → SEO: заполните заголовок и описание → «Сохранить» → «Опубликовать».':'Дополните страницу уникальным полезным содержимым, заголовком и описанием и опубликуйте.')+' Затем: '+G2WM_RECRAWL_HELP,
    canonical:'Если canonical указан намеренно, действие не требуется. Если нет: '+g2wmShortInstruction('canonical_other',workspace),
    redirect:'Если перенаправление задумано, действие не требуется. Если нет, удалите ошибочное правило перенаправления в настройках '+(tilda?'сайта Tilda':'хостинга')+' и опубликуйте страницу.',
    clean:'Обычно это задумано: адрес с параметрами объединён с основным. Если страница нужна в поиске, используйте адрес без параметров.',
    absent:'Проверьте Sitemap в Gate 2, шаге 2.2. Для подходящих корпоративных страниц используйте «Отправить на переобход» в Gate 4, шаге 3.1. В Яндекс Вебмастере также доступен раздел «Переобход страниц». Чтобы отслеживать статус и причину исключения отдельного URL, добавьте его в «Индексирование → Мониторинг важных страниц» и нажмите «Проверить» в шаге 3.2.'
  })[kind]||G2WM_RECRAWL_HELP;
}
// Ownership uses existing GURU links only: fixed pages and blog articles → company; product page → its product_id;
// category page → products linked to it in Platform relations. Everything else stays unassigned.
function g2wmOwnerSources(workspace=state){
  const project=workspace.project||{},products=new Set((project.catalogItemsV189||[]).map(p=>String(p?.id||'')).filter(Boolean));
  const platform=workspace.gates?.find(g=>g.id==='gate-0')?.cards?.find(c=>c.megaMarketing?.platformV2)?.megaMarketing?.platformV2;
  const byProduct=platform?.relationsV1?.categoryIdsByProduct&&typeof platform.relationsV1.categoryIdsByProduct==='object'?platform.relationsV1.categoryIdsByProduct:{};
  const byCategory=new Map();for(const [pid,ids] of Object.entries(byProduct))if(products.has(pid))for(const cid of Array.isArray(ids)?ids:[]){const k=String(cid);if(!byCategory.has(k))byCategory.set(k,[]);if(!byCategory.get(k).includes(pid))byCategory.get(k).push(pid);}
  const blog=workspace.gates?.find(g=>g.id==='gate-1')?.cards?.find(c=>c.id==='card-25'),blogIds=new Set((Array.isArray(blog?.pageRows)?blog.pageRows:[]).slice(1).map(r=>r?.id?'audit:'+r.id:'').filter(Boolean));
  return {products,byCategory,blogIds,stamp:JSON.stringify([[...products],[...byCategory],[...blogIds]])};
}
function g2wmPageOwner(page,owners){
  const ids=new Set();let company=false;
  for(const r of page.refs||[]){
    if(r.group==='fixed'||r.group==='custom'&&owners.blogIds.has(r.id))company=true;
    else if(r.group==='products'&&owners.products.has(r.id))ids.add(r.id);
    else if(r.group==='categories')for(const pid of owners.byCategory.get(r.id)||[])ids.add(pid);
  }
  return {company,productIds:[...ids]};
}
function g2wmCoverageCounts(intended){
  return {total:intended.length,techOk:intended.filter(p=>p.tech==='passed').length,techChecked:intended.filter(p=>['passed','failed'].includes(p.tech)).length,inSearch:intended.filter(p=>p.search==='in').length,excluded:intended.filter(p=>p.search==='excluded').length,unknown:intended.filter(p=>p.search==='unknown').length,absent:intended.filter(p=>p.search==='absent').length,action:intended.filter(p=>p.needsAction).length,yandex:intended.filter(p=>p.search!=='unknown').length};
}
// One site model → scoped views. Shared URLs are one page with all links; site totals count it once.
function g2wmScopeView(model,scope){
  const match=p=>scope==='company'?p.company:scope==='unassigned'?p.owner==='unassigned':!!scope?.productId&&p.productIds.includes(String(scope.productId));
  const intended=model.intended.filter(match);
  return {scope,intended,excludedPages:model.excludedPages.filter(match),counts:g2wmCoverageCounts(intended)};
}
function g2wmScopeStatus(view){
  if(!view.counts.total)return '';
  if(view.intended.some(p=>p.tech==='failed'||p.search==='excluded'&&p.fix))return 'problem';
  return view.counts.inSearch===view.counts.total?'ready':'needs_check';
}
// Product level: only the selected product_id; '' without current API data or product pages.
function g2wmProductCoverage(productId,workspace=state){return g2wmApiCurrent('s31',workspace)?g2wmScopeView(g2wmCoverage(workspace),{productId}):null;}
function g2wmProductAutoStatus(productId,workspace=state){const v=g2wmProductCoverage(productId,workspace),s=v?g2wmScopeStatus(v):'';return s==='needs_check'?'in_progress':s;}
const g2wmCoverageCache=new WeakMap();
function g2wmCoverage(workspace=state){
  const reviews=g2wmReviews(workspace),projectId=String(workspace.project?.id||''),target=g2AutoSiteTarget(workspace);
  const own=o=>o&&o.projectId===projectId&&o.target===target&&['data','no_statistics'].includes(o.status)?o:null;
  const api=own(reviews.s31?.apiObservationV1),obs=g2wmPageObservation(workspace),map=g2wmSitemapObservation(workspace);
  const owners=g2wmOwnerSources(workspace);
  const settings=g2wmDiagnosticSettings(workspace);
  const techCurrent=!!obs&&g2wmDiagnosticCurrent(workspace,undefined,'s21',settings);
  const sitemapCurrent=!!map&&g2wmDiagnosticCurrent(workspace,undefined,'s22',settings);
  const stamp=JSON.stringify([api?.checkedAt,obs?.pageCheckedAt||obs?.checkedAt,map?.sitemap?.checkedAt||map?.checkedAt,
    techCurrent,sitemapCurrent,target,settings,owners.stamp]);
  const old=g2wmCoverageCache.get(workspace);if(old?.stamp===stamp)return old.model;
  const pages=new Map(),key=g2wmUrlKey;
  const add=(url,patch={})=>{const k=key(url);if(!k)return null;let p=pages.get(k);if(!p){p={key:k,url,name:'',sources:[],refs:[],intended:true,reason:'',tech:'',techCode:null,techIssue:null,keys:new Set([k])};pages.set(k,p);}
    if(patch.source&&!p.sources.includes(patch.source))p.sources.push(patch.source);if(patch.group&&patch.id&&!p.refs.some(r=>r.group===patch.group&&r.id===patch.id))p.refs.push({group:patch.group,id:String(patch.id)});if(patch.name&&!p.name)p.name=patch.name;if(patch.reason&&p.intended){p.intended=false;p.reason=patch.reason;}return p;};
  const input=g2wmDiagnosticInputs(workspace),reasons={draft:'Черновик или снят с публикации',service_template:'Служебный шаблон'};
  for(const p of input.entries||[]){const ref={group:p.group,id:p.id};if(p.excludedReason)add(p.url,{...ref,source:'Платформа',name:p.name,reason:reasons[p.excludedReason]||'Не для индексации'});else add(p.url,{...ref,source:p.sources?.some(s=>s.type==='passport')?'Паспорт':'Платформа',name:p.name,reason:p.indexable===false?'Служебная страница':''});}
  const excludedMaps=new Set((map?.sitemap?.excludedPublications||[]).map(p=>p.url));
  for(const p of (sitemapCurrent ? map.sitemap?.locations : [])||[])add(p.url,excludedMaps.has(p.url)?{source:'Sitemap',reason:'Исключена из публикаций проекта'}:{source:'Sitemap'});
  for(const t of (techCurrent ? obs.pages : [])||[]){
    const p=add(t.input||t.url,{source:'Техническая проверка',name:t.name,group:t.group,id:t.id});if(!p)continue;
    p.tech=t.result;p.techCode=t.code??null;p.techIssue=(t.issues||[])[0]||null;
    if(t.indexable===false&&p.intended){p.intended=false;p.reason='Служебная страница';}
    if([404,410].includes(t.code)&&p.intended){p.intended=false;p.reason='Удалена: HTTP '+t.code+' (исправление ссылки — шаг 2.1)';}
    const final=key(t.url);if(final&&final!==p.key&&t.code===200){p.keys.add(final);if(p.intended){p.intended=false;p.reason='Перенаправляет на '+t.url;}}
    const canon=(t.facts?.canonicals||[]).length===1?key(t.facts.canonicals[0]):'';if(canon&&canon!==p.key&&p.intended){p.intended=false;p.reason='Canonical указывает на '+t.facts.canonicals[0];}
  }
  const inSearch=new Set((Array.isArray(api?.values)?api.values:[]).map(key).filter(Boolean)),complete=!!api&&api.complete===true;
  const events=new Map((Array.isArray(api?.events?.items)?api.events.items:[]).map(v=>[key(v.url),v]).filter(([k])=>k));
  const reasonOf=code=>G2WM_EXCLUSION_REASONS[code]||['Причина Яндекса: '+(code||'не указана')+'.','recrawl',true];
  for(const p of pages.values()){
    const ks=[...p.keys],e=ks.map(k=>events.get(k)).find(Boolean);
    if(ks.some(k=>inSearch.has(k))||(e?.event==='APPEARED_IN_SEARCH'&&!complete&&api?.events?.complete===true)){p.search='in';p.searchSource=ks.some(k=>inSearch.has(k))?'Страницы в поиске':'История событий поиска';continue;}
    if(e?.event==='REMOVED_FROM_SEARCH'){const [text,kind,fix]=reasonOf(e.status);p.search='excluded';p.reasonCode=e.status||'';p.cause=text+(e.httpCode?' HTTP '+e.httpCode+'.':'')+(e.targetUrl?' Целевой адрес: '+e.targetUrl+'.':'')+(e.date?' Дата исключения: '+new Date(e.date).toLocaleDateString('ru-RU')+'.':'');p.kind=kind;p.fix=fix;p.searchSource='История событий поиска';p.eventDate=e.date||'';
      if(!fix&&p.intended){p.intended=false;p.reason=text;}continue;}
    p.search=complete?'absent':'unknown';
  }
  const all=[...pages.values()],intended=all.filter(p=>p.intended),known=new Set(all.flatMap(p=>[...p.keys]));
  for(const p of intended){if(p.search==='excluded'&&p.fix){p.action=g2wmExclusionAction(p.kind,workspace);p.needsAction=true;}
    else if(p.tech==='failed'){p.action=g2wmPageCheckAction({code:p.techCode,issues:p.techIssue?[p.techIssue]:[]});p.needsAction=true;}
    else if(p.search==='absent'){p.action=g2wmExclusionAction('absent',workspace);p.needsAction=true;}}
  const home=key(target);
  for(const p of all){const o=g2wmPageOwner(p,owners);if(p.key===home)o.company=true;p.company=o.company;p.productIds=o.productIds;p.owner=o.company?'company':o.productIds.length?'product':'unassigned';}
  const extra=[...inSearch].filter(k=>!known.has(k));
  const model={api,complete,techAt:obs?.pageCheckedAt||obs?.checkedAt||'',techCurrent,all,intended,excludedPages:all.filter(p=>!p.intended),
    counts:{known:all.length,...g2wmCoverageCounts(intended)},
    extra,sources:{platform:all.filter(p=>p.sources.some(s=>['Платформа','Паспорт'].includes(s))).length,sitemap:all.filter(p=>p.sources.includes('Sitemap')).length}};
  g2wmCoverageCache.set(workspace,{stamp,model});return model;
}
// Company 3.2: monitored rows of company or unassigned pages; rows owned only by products belong to their product view.
function g2wmCompanyMonitored(saved,workspace=state){
  const pages=new Map(g2wmCoverage(workspace).all.flatMap(p=>[...p.keys].map(k=>[k,p])));
  return (Array.isArray(saved?.values)?saved.values:[]).filter(v=>v&&typeof v==='object'&&v.url).filter(v=>{const p=pages.get(g2wmUrlKey(v.url));return !p||p.company||!p.productIds.length;});
}
// Automatic outcome of 3.1–3.3 from current official API data; '' when no current data.
function g2wmApiAutoStatus(id,workspace=state){
  if(!['s31','s32','s33'].includes(id)||!g2wmApiCurrent(id,workspace))return '';
  const saved=g2wmReviews(workspace)[id].apiObservationV1;
  if(saved.status!=='data')return 'needs_check';
  if(id==='s31')return g2wmScopeStatus(g2wmScopeView(g2wmCoverage(workspace),'company'))||'needs_check';
  if(id==='s32'){const rows=g2wmCompanyMonitored(saved,workspace);if(!rows.length)return 'needs_check';
    if(rows.some(v=>v.searchable===false&&'excludedStatus' in v&&!['REDIRECT_NOTSEARCHABLE','NOT_CANONICAL','CLEAN_PARAMS'].includes(v.excludedStatus)||Number.isInteger(v.httpCode)&&v.httpCode>=400))return 'problem';
    const home=g2wmUrlKey(g2AutoSiteTarget(workspace));return rows.some(v=>g2wmUrlKey(v.url)===home)&&rows.every(v=>v.searchable===true&&v.httpCode===200)?'ready':'needs_check';}
  const shows=(saved.values?.TOTAL_SHOWS||[]).reduce((s,v)=>s+(Number.isFinite(v?.value)?v.value:0),0),positions=(saved.values?.AVG_SHOW_POSITION||[]).filter(v=>Number.isFinite(v?.value)&&v.value>0);
  return shows>0&&positions.length?'ready':'needs_check';
}
// Shared renderer for one scope: counters, only its problems with actions, successes and sources in disclosures.
function g2wmScopeBodyHtml(view,key,workspace=state,{title='',empty=''}={}){
  const n=view.counts,text=v=>escapeHtml(String(v??''));
  const row=(label,value,attr)=>`<li data-g2wm-coverage-${attr}><span>${text(label)}</span> <strong>${text(value)}</strong></li>`;
  const list=(items,fn)=>'<ul>'+items.slice(0,200).map(fn).join('')+'</ul>'+(items.length>200?'<p>Показаны первые 200 из '+items.length+'.</p>':'');
  const problems=view.intended.filter(p=>p.needsAction&&p.search!=='absent'),absent=view.intended.filter(p=>p.search==='absent');
  const label=p=>p.search==='excluded'?'Исключена из поиска':p.tech==='failed'?'Техническая ошибка (шаг 2.1)':'Нет в полном списке страниц в поиске';
  const cause=p=>p.search==='excluded'?p.cause+' Источник: '+p.searchSource+'.':p.tech==='failed'?(p.techIssue?.message||'HTTP '+(p.techCode??'не получен'))+' Причина исключения Яндексом не подтверждена.':'Яндекс не сообщил причину; техническая проверка: '+(p.tech==='passed'?'страница доступна':'нет данных')+'.';
  if(!n.total&&!view.excludedPages.length)return `<div data-g2wm-scope="${escapeAttr(key)}">${title?'<h6>'+text(title)+'</h6>':''}<p>${text(empty||'Страниц этой области пока нет.')}</p></div>`;
  return `<div data-g2wm-scope="${escapeAttr(key)}">${title?'<h6>'+text(title)+'</h6>':''}<ul data-g2wm-coverage-summary>${row('Всего страниц для индексации',n.total,'total')}${row('Подтверждено в поиске',n.inSearch,'in')}${row('Исключено с известной причиной',n.excluded,'excluded')}${row('Нет подтверждения присутствия',n.absent+n.unknown,'absent')}${row('Требует действий',n.action,'action')}${row('Технически доступны',n.techOk+' из '+n.total+(n.techChecked<n.total?' (проверено '+n.techChecked+')':''),'tech')}</ul>
${n.action?`<div data-g2wm-coverage-problems><h5>Требует действий: ${n.action}</h5>${problems.slice(0,50).map(p=>`<details data-g2wm-coverage-problem data-ui-keeper-key="g2wm:coverage:${escapeAttr(key)}:${escapeAttr(p.key)}"><summary><strong>${text(p.url)}</strong> — ${text(label(p))}${p.reasonCode?' ('+text(p.reasonCode)+')':''}</summary><p>Причина: ${text(cause(p))}</p><p>Что сделать: ${text(p.action)}</p><p>Проверка результата: после исправления нажмите «Проверить» в шаге 2.1 (техника) и «Проверить» в шаге 3.1 (поиск).</p></details>`).join('')}${problems.length>50?'<p>Ещё '+(problems.length-50)+' адресов — в разделе «Подробности».</p>':''}${absent.length?`<details data-g2wm-coverage-absent data-ui-keeper-key="g2wm:coverage:${escapeAttr(key)}:absent"><summary><strong>Нет в поиске Яндекса: ${absent.length}</strong> — причина Яндексом не указана</summary><p>Что сделать: ${text(g2wmExclusionAction('absent',workspace))}</p>${list(absent,p=>`<li>${text(p.url)}${p.tech==='failed'?' — техническая ошибка, см. шаг 2.1':''}</li>`)}</details>`:''}</div>`:''}
<details data-g2wm-coverage-all data-ui-keeper-key="g2wm:coverage:${escapeAttr(key)}:all"><summary>Подробности: в поиске ${n.inSearch}, не для индексации ${view.excludedPages.length}</summary>
<h6>В поиске Яндекса</h6>${list(view.intended.filter(p=>p.search==='in'),p=>`<li>${text(p.url)} · ${text(p.searchSource)}</li>`)}
<h6>Статус неизвестен</h6>${list(view.intended.filter(p=>p.search==='unknown'),p=>`<li>${text(p.url)}</li>`)}
<h6>Не для индексации</h6>${list(view.excludedPages,p=>`<li>${text(p.url)} — ${text(p.reason)}</li>`)}</details></div>`;
}
function g2wmCoverageHtml(workspace=state){
  const c=g2wmCoverage(workspace),n=c.counts,text=v=>escapeHtml(String(v??'')),api=c.api,date=v=>Number.isFinite(Date.parse(v))?new Date(v).toLocaleString('ru-RU'):'нет';
  const list=(items,fn)=>'<ul>'+items.slice(0,200).map(fn).join('')+'</ul>'+(items.length>200?'<p>Показаны первые 200 из '+items.length+'.</p>':'');
  const company=g2wmScopeView(c,'company'),unassigned=g2wmScopeView(c,'unassigned'),products=new Set(c.intended.flatMap(p=>p.productIds));
  const productPages=c.intended.filter(p=>p.productIds.length).length;
  const yandex=!api?'Данные Яндекса ещё не получены: нажмите «Проверить».':(c.complete?`Список «Страницы в поиске» получен полностью: ${api.values.length} уникальных URL (Яндекс сообщил ${api.count}).`:`Список «Страницы в поиске» неполный: получено ${Array.isArray(api.values)?api.values.length:0} уникальных URL${Number.isInteger(api.count)?' из '+api.count:''}${api.partialError==='limit_reached'?' (безопасный лимит '+(api.limits?.inSearch||1000)+')':api.partialError?' (ошибка '+api.partialError+')':Number.isInteger(api.count)?'':' (старая выборка без общего числа)'}. Отсутствие адреса в неполном списке не считается исключением.`)
    +(api?.summary?` Сводка Яндекса: в поиске ${api.summary.searchable??'—'}, исключено ${api.summary.excluded??'—'}.`:api?.summaryError?' Сводку Яндекса получить не удалось.':'')
    +(api?.events?` История появления и исключения страниц: адресов — ${api.events.items.length}${api.events.complete?'':' (Яндекс отдал не все события)'}.`:api?.eventsError?' Историю исключений получить не удалось.':'');
  const un=unassigned.counts;
  return `<section data-g2wm-coverage aria-label="Охват страниц"><h5>Компания · корпоративные страницы</h5>
${g2wmScopeBodyHtml(company,'company',workspace,{empty:'Корпоративные страницы с опубликованным адресом не найдены. Укажите адреса в Платформе.'})}
${unassigned.intended.length||unassigned.excludedPages.length?`<details data-g2wm-unassigned data-ui-keeper-key="g2wm:coverage:unassigned"><summary><strong>Не распределено: ${un.total}</strong>${un.action?' · требует действий '+un.action:''} — не влияет на готовность компании и продуктов</summary><p>Для этих адресов в GURU нет связи с компанией или продуктом (лендинги, дополнительные страницы, адреса только из Sitemap). Уточнение: привяжите страницу в Платформе — укажите адрес у нужного товара или категории; после этого она перейдёт в свою область автоматически.</p><button type="button" data-g2yp-open-platform>Открыть Платформу →</button>${g2wmScopeBodyHtml(unassigned,'unassigned',workspace)}</details>`:''}
<details data-g2wm-site data-ui-keeper-key="g2wm:coverage:site"><summary>Весь сайт · общая сводка: для индексации ${n.total}, в поиске ${n.inSearch}, требует действий ${n.action}</summary>
<p data-g2wm-coverage-scope>Распределение: компания ${company.counts.total}, продукты ${productPages} (продуктов: ${products.size}), не распределено ${un.total}. Общий адрес нескольких продуктов учитывается здесь один раз. GURU знает ${n.known} адресов (Платформа и Паспорт: ${c.sources.platform}, Sitemap: ${c.sources.sitemap}); не для индексации: ${c.excludedPages.length}. Техническая проверка: ${c.techAt?text(date(c.techAt))+(c.techCurrent?'':' — устарела, нажмите «Проверить» в шаге 2.1'):'ещё не выполнена — нажмите «Проверить» в шаге 2.1'}. ${text(yandex)} Яндекс дал сведения по ${n.yandex} из ${n.total}.</p>
<ul data-g2wm-site-summary><li>Подтверждено в поиске: <strong>${n.inSearch}</strong></li><li>Исключено с известной причиной: <strong>${n.excluded}</strong></li><li>Нет подтверждения присутствия: <strong>${n.absent+n.unknown}</strong></li></ul>
${c.extra.length?'<h6>В поиске Яндекса, но не известны GURU</h6>'+list(c.extra,k=>`<li>${text(k)}</li>`)+'<p>Обычно это старые адреса переименованных или удалённых страниц. Если адрес больше не открывается, настройте перенаправление на новый: '+text(String(g2wPlatform(workspace)).toLowerCase()==='tilda'?'Tilda → Настройки сайта → SEO → Редиректы страниц (Code 301): старый адрес (например, /old) → новый (/new) → «Добавить» → сохраните. Редирект работает только со страниц, которых больше нет.':'в настройках хостинга добавьте 301-перенаправление со старого адреса на новый.')+' Если страница нужна под этим адресом, добавьте её в Платформу проекта.</p>':''}</details></section>`;
}
// Product block: the same model filtered by the selected product_id; no extra API request or scan.
function g2wmProductCoverageHtml(productId,workspace=state){
  if(!g2wmReviews(workspace).s31?.apiObservationV1)return '<p data-g2wm-product-coverage>Данные Яндекса для сайта ещё не получены. Gate 4 → Компания → Яндекс → Органический поиск → Яндекс Вебмастер → 3.1 «Страницы в поиске» → «Проверить».</p>';
  const v=g2wmProductCoverage(productId,workspace);
  if(!v)return '<p data-g2wm-product-coverage>Данные Яндекса устарели или относятся к прежнему подключению. Обновите их в шаге 3.1 компании в Gate 4.</p>';
  return `<section data-g2wm-coverage data-g2wm-product-coverage aria-label="Индексация продукта"><h5>Индексация страниц продукта</h5>${g2wmScopeBodyHtml(v,'product:'+productId,workspace,{empty:'Для этого продукта в Платформе нет опубликованной страницы товара или связанной категории. Укажите адрес в Платформе.'})}<p>Источник: шаг 2.1 в Gate 2 и API Яндекс Вебмастера в Gate 4 (шаг 3.1 компании). Страница товара и связанные категории; общая для нескольких продуктов страница проверяется один раз.</p></section>`;
}
function g2wmApiFingerprint(id,workspace=state){return JSON.stringify(['webmaster-api-v2',id,g2AutoSiteTarget(workspace)]);}
function g2wmApiFingerprintMatch(saved,id,workspace=state){return !!saved&&(saved.fingerprint===g2wmApiFingerprint(id,workspace)||saved.fingerprint===g2wmFingerprint(id,workspace));}
function g2wmApiCurrent(id,workspace=state){const r=g2wmReviews(workspace)[id],saved=r?.apiObservationV1,ui=g2wmOauthUi(workspace),age=Date.now()-Date.parse(saved?.checkedAt);return !!saved&&['data','no_statistics'].includes(saved.status)&&saved.projectId===String(workspace.project?.id)&&saved.target===g2AutoSiteTarget(workspace)&&g2wmApiFingerprintMatch(saved,id,workspace)&&Number.isFinite(age)&&age>=0&&age<86400000&&ui.info?.status==='connected'&&['userId','hostId','clientId','connectionId'].every(k=>saved[k]===ui.info[k])&&!(r.lastApiAttemptV1?.status==='connection_error'&&Date.parse(r.lastApiAttemptV1.checkedAt)>=Date.parse(saved.checkedAt));}
// API evidence records progress; completion still uses the approved review criteria.
function g2wmApiFailure(id,workspace=state){
  const r=g2wmReviews(workspace)[id],last=r?.lastApiAttemptV1,saved=r?.apiObservationV1,ui=g2wmOauthUi(workspace);
  return last?.projectId===String(workspace.project?.id)&&last.target===g2AutoSiteTarget(workspace)&&g2wmApiFingerprintMatch(last,id,workspace)&&(last.connectionId||'')===(ui.info?.connectionId||'')&&last.status==='connection_error'&&(!saved||Date.parse(last.checkedAt)>=Date.parse(saved.checkedAt))?last:null;
}
function g2wmApiProgress(id,workspace=state){
  if(!['s31','s32','s33'].includes(id))return '';
  const saved=g2wmReviews(workspace)[id]?.apiObservationV1,failed=g2wmApiFailure(id,workspace);
  if(failed){const age=Date.now()-Date.parse(failed.checkedAt);return Number.isFinite(age)&&age>=0&&age<86400000?'needs_check':'recheck';}
  if(saved?.projectId!==String(workspace.project?.id)||saved.target!==g2AutoSiteTarget(workspace))return '';
  return g2wmApiCurrent(id,workspace)?'needs_check':'recheck';
}
function g2wmActionOutcome(ui,key,source,result,checkedAt,cached=false){const outcome={source,result,checkedAt,cached};if(key.startsWith('s'))ui.stepOutcomes[key]=outcome;else ui.outcome={...outcome,operation:({check:'Проверка подключения',data:'Обновление данных',connect:'Подключение'})[key]||'Операция'};}
function g2wmOutcomeHtml(outcome){return outcome?'<p data-g2wm-operation-result><strong>'+escapeHtml(outcome.operation||'Проверка')+':</strong> '+escapeHtml(outcome.result)+'<br>Источник: '+escapeHtml(outcome.source)+' · '+escapeHtml(new Date(outcome.checkedAt).toLocaleString('ru-RU'))+(outcome.cached?' · использован сохранённый результат':'')+'</p>':'';}
function g2wmOauthLabel(info) {
  if(info?.siteAccessStatus==='forbidden')return 'Яндекс ID подключён · API: нет доступа';
  return ({connected:'Подключено',disconnected:'Не подключено',reauthorize:'Требуется повторная авторизация',host_not_found:'Сайт не найден в аккаунте',host_not_verified:'Права на сайт не подтверждены',checking:'Проверяется доступ',connection_error:'Ошибка подключения'})[info?.status]||'Подключение ещё не проверено';
}
function g2wmOauthHeaderHtml() {
  const ui=g2wmOauthUi(),connected=ui.info?.status==='connected'&&ui.info.siteAccessStatus!=='forbidden';
  return `<span class="g2step-heading-actions" data-g2wm-oauth-header><span class="g2sb-progress" data-g2wm-oauth-header-status aria-live="polite">${escapeHtml(g2wmOauthUiLabel(ui))}</span>${connected?'':g2wmOauthConnectHtml('Подключить Яндекс Вебмастер',true)}<a href="https://webmaster.yandex.ru/" target="_blank" rel="noopener noreferrer">Открыть сервис ↗</a></span>`;
}
function g2wmOauthPanelHtml() {
  const ui = g2wmOauthUi(), info = ui.info;
  const text = value => escapeHtml(String(value ?? ''));
  const connected = info?.status === 'connected' && info.siteAccessStatus !== 'forbidden';
  const authStatus = ({
    authorized: 'авторизация сохранена', reauthorize: 'нужна повторная авторизация',
  })[info?.authorizationStatus] || 'авторизация не подтверждена';
  const siteStatus = ({
    available: 'доступ подтверждён', forbidden: 'API запретил доступ (HTTP 403)',
    not_found: 'сайт не найден в аккаунте', not_verified: 'права на сайт не подтверждены',
  })[info?.siteAccessStatus] || 'доступ ещё не проверен';
  const checkDisabled = !ui.target || ui.pending || ui.setupAuditRunning || g2wmDiagnosticPending || g2wmStatus() === 'not_needed';
  const retry = !ui.pending && (ui.error || ui.awaitingAuthorization)
    ? (g2wmOauthLaunchReady(ui) ? g2wmOauthConnectHtml('Повторить запуск авторизации')
      : `<button type="button" data-g2wm-oauth-action="${ui.info ? 'connect' : 'status'}">Повторить запуск авторизации</button>`)
    : '';
  return `<section data-g2wm-oauth-panel class="ui-panel" aria-labelledby="g2wm-oauth-title">
    <header class="ui-panel-heading">
      <div>
        <h4 id="g2wm-oauth-title" class="ui-panel-title">Подключение Яндекс Вебмастера</h4>
        <p class="ui-description" role="status">${text(g2wmOauthUiLabel(ui))}</p>
      </div>
      <div class="ui-actions"><button type="button" class="btn primary" data-g2y-audit-run ${checkDisabled ? 'disabled' : ''}>${ui.setupAuditRunning ? 'Проверяю…' : 'Проверить Вебмастер'}</button></div>
    </header>
    <dl class="ui-facts" data-g2wm-oauth-auth-status>
      <dt>Яндекс ID</dt><dd>${text(authStatus)}</dd>
      <dt>Данные сайта</dt><dd>${text(siteStatus)}</dd>
      ${info?.hostId ? `<dt>Сайт</dt><dd>${text(ui.target)}</dd>` : ''}
    </dl>
    ${g2wmOutcomeHtml(ui.outcome)}
    ${info?.accessDiagnostic ? `<p role="alert">${text(info.accessDiagnostic.message)}</p>` : ''}
    <div class="ui-actions">
      ${info?.sharedAccount?'<button type="button" data-g2wm-open-passport>Управление через Паспорт проекта</button>':g2wmOauthConnectHtml(connected ? 'Подключить другой аккаунт' : 'Подключить Яндекс Вебмастер')}
      <button type="button" data-g2wm-oauth-action="check" ${ui.pending || !ui.target ? 'disabled' : ''}>Проверить подключение</button>
      ${info?.status && info.status !== 'disconnected' && !info.sharedAccount ? `<button type="button" data-g2wm-oauth-action="disconnect" ${ui.pending ? 'disabled' : ''}>Отключить</button>` : ''}
      ${info?.sharedAccount?'':retry}
    </div>
    ${!info?.sharedAccount && g2wmOauthLaunchReady(ui) ? `<p><a data-g2wm-oauth-launch href="${escapeAttr(ui.startUrl)}" target="_blank" rel="noopener noreferrer">Открыть авторизацию Яндекса ↗</a></p>` : ''}
    ${ui.awaitingAuthorization ? '<p>Завершите вход и разрешите доступ на официальной странице Яндекса. Затем вернитесь в GURU. Если страница не открылась, повторите запуск.</p>' : ''}
    ${ui.error ? `<p role="alert">${text(ui.error)}</p>` : ''}
    <details class="ui-disclosure" data-g2wm-oauth-settings data-ui-keeper-key="g2wm:oauth-settings" ${!info?.configured ? 'open' : ''}>
      <summary>Настройки OAuth-приложения</summary>
      ${info?.hostId ? `<dl class="ui-facts"><dt>Host ID</dt><dd>${text(info.hostId)}</dd>${info.verifiedAt
        ? `<dt>Права проверены</dt><dd>${text(new Date(info.verifiedAt).toLocaleString('ru-RU'))}</dd>` : ''}</dl>` : ''}
      <label class="ui-field">Client ID OAuth-приложения
        <input data-g2wm-oauth-client-id value="${escapeAttr(ui.draft || info?.clientId || '')}" autocomplete="off" spellcheck="false" maxlength="32" pattern="[a-fA-F0-9]{32}" ${ui.pending ? 'disabled' : ''}>
      </label>
      <p class="ui-description">Откройте созданное приложение «GURU - Яндекс Вебмастер» в Яндекс OAuth и один раз укажите его Client ID.
        Redirect URI приложения <code>http://localhost:3000/api/yandex-callback?integration=webmaster</code>.
        Требуемые разрешения <code>webmaster:hostinfo</code> и <code>webmaster:verify</code>.
        В существующем приложении откройте «Доступ к данным» → «Яндекс Вебмастер» и включите оба разрешения, затем сохраните и снова разрешите доступ из GURU.
        Client ID и Redirect URI менять не нужно. Токены и Client Secret сюда не вводятся.</p>
      <p class="ui-description">Для исправления Client ID введите правильный идентификатор и снова нажмите «Подключить Яндекс Вебмастер». Другие проекты сохраняют своё подключение.</p>
      <p class="ui-description">Авторизация выполняется на сайте Яндекса. Токены хранятся в Связке ключей macOS и автоматически обновляются при чтении API.
        «Отключить» удаляет локальное разрешение этого проекта. Полный отзыв приложения доступен в Яндекс ID.</p>
      <a href="https://oauth.yandex.ru/" target="_blank" rel="noopener noreferrer">Настройки приложения в кабинете разработчика ↗</a>
    </details>
  </section>`;
}
function g2wmOauthFact(id,workspace=state) {
  if(!['s31','s32','s33'].includes(id))return '';
  const review=g2wmReviews(workspace)[id],saved=review?.apiObservationV1,ui=g2wmOauthUi(workspace);
  if(g2wmApiFailure(id,workspace))return 'Последнюю попытку чтения данных не удалось завершить. Ранее полученные факты сохранены в деталях.';
  if(!saved)return ui.info?.status==='connected'?'Официальный API подключён. Нажмите «Проверить» в шаге, чтобы получить фактические результаты.':'';
  if(saved.projectId!==String(workspace.project?.id)||saved.target!==g2AutoSiteTarget(workspace)||!g2wmApiFingerprintMatch(saved,id,workspace)||Date.now()-Date.parse(saved.checkedAt)>86400000)return 'Результат API устарел: обновите данные для текущих настроек.';
  if(ui.info?.status!=='connected'||ui.info.hostId!==saved.hostId||ui.info.userId!==saved.userId||ui.info.clientId!==saved.clientId||ui.info.connectionId!==saved.connectionId)return 'Сохранены прежние данные API. Текущее подключение нужно проверить.';
  if(saved.status==='no_statistics')return 'Яндекс пока не предоставил статистику. Это отсутствие данных, а не техническая ошибка сайта.';
  if(saved.status!=='data')return 'Не удалось получить данные API. Ошибка подключения не подтверждает неисправность сайта.';
  if(id==='s31'){const n=g2wmScopeView(g2wmCoverage(workspace),'company').counts;return `Компания: в поиске Яндекса подтверждено ${n.inSearch} из ${n.total} корпоративных страниц; исключено с причиной ${n.excluded}, нет подтверждения ${n.absent+n.unknown}. Страницы продуктов проверяются в блоке продукта.`;}
  if(id==='s32'){const rows=g2wmCompanyMonitored(saved,workspace);return `Мониторинг важных страниц: ${rows.length} URL; в поиске ${rows.filter(v=>v.searchable===true).length}, HTTP 200 у ${rows.filter(v=>v.httpCode===200).length}.`+(rows.filter(v=>v.searchable===false).map(v=>' '+v.url+': '+(G2WM_EXCLUSION_REASONS[v.excludedStatus]?.[0]||'не в поиске')).join(''));}
  {const v=saved.values||{},sum=k=>(v[k]||[]).reduce((s,x)=>s+(Number.isFinite(x?.value)?x.value:0),0),pos=(v.AVG_SHOW_POSITION||[]).filter(x=>Number.isFinite(x?.value)&&x.value>0);
  return `Весь сайт за последнюю неделю (все регионы и устройства): показов ${sum('TOTAL_SHOWS')}, кликов ${sum('TOTAL_CLICKS')}`+(pos.length?`, средняя позиция ${(pos.reduce((s,x)=>s+x.value,0)/pos.length).toFixed(1)}`:'')+'. Статистика по отдельным URL этим методом не предоставляется; выдача по каждому запросу не гарантируется.';}
}
// 3.1–3.3: one verdict per step from its own saved data only: «Готово» or «Не готово» + one action.
const G2WM_RECRAWL_SHORT='Яндекс Вебмастер → Индексирование → Переобход страниц → вставьте адреса → «Отправить». Через 1–3 дня нажмите «Проверить».';
const G2WM_RECRAWL_LABELS = {
  queued: 'Яндекс принял заявку',
  already_queued: 'Адрес уже в очереди Яндекса',
  quota_exceeded: 'Суточная квота исчерпана',
  invalid_url: 'Яндекс отклонил адрес',
  permission_missing: 'Яндекс не разрешил отправку. Проверьте доступ Вебмастера к сайту',
  host_not_verified: 'Подтвердите права на сайт в Яндекс Вебмастере',
  authorization_required: 'Подключите Яндекс Вебмастер заново',
  unknown: 'Яндекс не подтвердил отправку',
  not_sent: 'Не отправлено',
};
function g2wmRecrawlModel(absent, workspace) {
  const ui = g2wmOauthUi(workspace), review = g2wmReviews(workspace).s31;
  const check = review.apiObservationV1, prior = review.recrawlV1;
  if (!check.connectionId || ui.info?.siteAccessStatus === 'forbidden' || ui.info?.sharedReadOnly === true) return null;
  // Coverage also contains historical URLs. Writes are limited to the current
  // public addresses in the Passport and Platform for the verified site.
  const currentUrls = new Set(g2wmDiagnosticInputs(workspace).entries
    .filter(page => page.indexable && !page.excludedReason).map(page => page.url));
  const urls = [...new Set(absent.filter(({ url, tech }) =>
    currentUrls.has(url) && url.startsWith(ui.target) && url.length <= 2048 &&
    !['failed','unknown'].includes(tech)).map(page => page.url))];
  if (!urls.length) return null;
  const scope = { projectId: check.projectId, target: check.target, connectionId: check.connectionId,
    userId: check.userId, hostId: check.hostId, clientId: check.clientId };
  const saved = prior && Object.keys(scope).every(key => prior[key] === scope[key]) ? prior : null;
  const results = new Map((saved?.results || []).filter(result => urls.includes(result.url)).map(result => [result.url, result]));
  const send = urls.filter(url => {
    const receipt = results.get(url);
    return !receipt || receipt.observedAt !== check.checkedAt || !['queued','already_queued'].includes(receipt.status);
  }).slice(0, 20);
  const signature = JSON.stringify([scope, check.checkedAt, send]);
  return { scope, observedAt: check.checkedAt, send, results, signature, quotaRemainder: saved?.quotaRemainder };
}
async function g2wmRecrawlRun(signature) {
  const workspace = state, ui = g2wmOauthUi(workspace), model = g2wmApiVerdict('s31', workspace).recrawl;
  if (!model?.send.length || model.signature !== signature || ui.recrawlPending || ui.stepPending?.s31 ||
      (ui.pending && ui.pendingAction !== 'status') || !g2wmOauthMounted(workspace, ui) || !g2wCanEdit(g2wDef('webmaster'), '')) return;
  const { scope, send, observedAt } = model;
  const current = () => state === workspace && String(activeProjectId) === scope.projectId && g2wmOauthUi(workspace) === ui &&
    ui.info?.connectionId === scope.connectionId;
  ui.recrawlPending = true;
  ui.recrawlError = '';
  try {
    g2wmRefreshApiView();
    const data = await g2wmOauthRequest('recrawl', { projectId: scope.projectId, target: scope.target, connectionId: scope.connectionId, urls: send });
    if (!current()) return;
    if (!Object.keys(scope).every(key => data[key] === scope[key]) || !Array.isArray(data.results) ||
        data.results.length !== send.length || new Set(data.results.map(result => result?.url)).size !== send.length ||
        data.results.some(result => !send.includes(result?.url) || !Object.hasOwn(G2WM_RECRAWL_LABELS, result.status))) {
      throw Error('Неверный ответ на отправку страниц. Сверьте заявки в Яндекс Вебмастере.');
    }
    for (const result of data.results) {
      model.results.set(result.url, { url: result.url, status: result.status, ...(result.taskId ? { taskId: result.taskId } : {}), observedAt });
    }
    g2wmReviews(workspace).s31.recrawlV1 = { ...scope, results: [...model.results.values()], checkedAt: data.checkedAt, quotaRemainder: data.quotaRemainder };
    g2wSave();
  } catch (error) {
    if (current()) ui.recrawlError = ['permission_missing','host_not_verified','authorization_required','authorization_revoked'].includes(error.code)
      ? G2WM_RECRAWL_LABELS[error.code === 'authorization_revoked' ? 'authorization_required' : error.code]
      : ['timeout','network_unavailable'].includes(error.code)
        ? 'Не удалось подтвердить отправку. Сверьте очередь переобхода в Яндекс Вебмастере.'
        : error.message;
  } finally {
    ui.recrawlPending = false;
    if (current()) g2wmRefreshApiView();
  }
}
function g2wmApiVerdict(id,workspace=state){
  const status=g2wmStepStatus(id,workspace),review=g2wmReviews(workspace)[id]||{},saved=review.apiObservationV1,ui=g2wmOauthUi(workspace),info=ui.info;
  const date=value=>Number.isFinite(Date.parse(value))?new Date(value).toLocaleString('ru-RU'):'';
  const v={status,ready:status==='ready',result:'',action:'',items:[],checking:!!ui.stepPending?.[id]};
  const manual=['passed','failed'].includes(review.result)&&review.fingerprint===g2wmFingerprint(id,workspace)?review.result:'';
  if(status==='not_needed'){v.result='Шаг не требуется для выбранного маршрута.';return v;}
  if(v.ready&&manual==='passed'&&!(g2wmApiCurrent(id,workspace)&&g2wmApiAutoStatus(id,workspace)==='ready')){v.result='Подтверждено вручную по данным сервиса'+(date(review.checkedAt)?' · '+date(review.checkedAt):'')+'.';return v;}
  if(manual==='failed'&&status==='problem'){v.result='Вы отметили ошибку в сервисе'+(date(review.checkedAt)?' · '+date(review.checkedAt):'')+'.';v.action='Исправьте её в Яндекс Вебмастере, затем в «Подробностях» нажмите «Подтвердить успешную проверку в сервисе».';return v;}
  const reconnect=info&&(info.status!=='connected'||info.siteAccessStatus==='forbidden');
  const failure=g2wmApiFailure(id,workspace);
  if(failure){v.result='Не удалось получить данные Яндекса'+(date(failure.checkedAt)?' · '+date(failure.checkedAt):'')+'.'+(ui.stepOutcomes?.[id]?.result?' '+ui.stepOutcomes[id].result:'');v.action=reconnect?'Проверьте подключение в Gate 2, затем повторите проверку.':'Нажмите «Проверить» ещё раз.';return v;}
  if(reconnect){v.result='Яндекс Вебмастер не подключён или нет доступа к сайту.';v.action='Проверьте подключение в Gate 2, затем нажмите «Проверить» здесь.';return v;}
  if(!saved){v.result='Проверка ещё не выполнялась.';v.action='Нажмите «Проверить».';return v;}
  if(!g2wmApiCurrent(id,workspace)){v.result='Данные от '+(date(saved.checkedAt)||'неизвестной даты')+' устарели: результат действует 24 часа и только для текущего подключения.';v.action='Нажмите «Проверить».';return v;}
  const at=date(saved.checkedAt);
  if(id==='s31'){
    const view=g2wmScopeView(g2wmCoverage(workspace),'company'),n=view.counts;
    if(!n.total){v.result='В Платформе нет корпоративных страниц с опубликованным адресом.';v.action='Укажите адреса страниц в Платформе проекта, затем нажмите «Проверить».';return v;}
    v.result=`В поиске Яндекса ${n.inSearch} из ${n.total} корпоративных страниц · ${at}.`;if(v.ready)return v;
    const excluded=view.intended.filter(p=>p.search==='excluded'&&p.fix),absent=view.intended.filter(p=>p.search==='absent'),unknown=view.intended.filter(p=>p.search==='unknown');
    const technical=view.intended.filter(p=>p.tech==='failed'&&p.search!=='absent'&&!(p.search==='excluded'&&p.fix));
    v.recrawl = absent.length ? g2wmRecrawlModel(absent, workspace) : null;
    v.items=[...technical.map(p=>({url:p.url,note:p.techIssue?.message||'Техническая ошибка',action:p.action})),...excluded.map(p=>({url:p.url,note:p.cause,action:p.action})),...absent.map(p=>({url:p.url,note:'нет в поиске, Яндекс причину не указал',action:p.tech==='failed'?'Исправьте техническую ошибку и повторите проверку в шаге 2.1.':p.tech==='unknown'?'Повторите техническую проверку в шаге 2.1.':''})),...unknown.filter(p=>p.tech!=='failed').map(p=>({url:p.url,note:'нет в полученном списке',action:''}))];
    if(technical.length)v.action='Исправьте указанные технические ошибки и повторите проверку в шаге 2.1.';
    else if(excluded.length)v.action=new Set(excluded.map(p=>p.kind)).size===1&&!absent.length&&!unknown.length?excluded[0].action:'Исправьте страницы по списку ниже (у каждой указано, как), затем отправьте их на переобход: '+G2WM_RECRAWL_SHORT;
    else if(absent.length)v.action=v.recrawl?.send.length?'Отправьте отмеченные страницы на переобход.':v.recrawl?'Проверьте участие страниц в поиске после переобхода.':absent.some(p=>p.tech==='failed'||p.tech==='unknown')?'Сверьте техническую доступность страниц в шаге 2.1.':'Отправьте эти страницы на переобход: '+G2WM_RECRAWL_SHORT;
    else if(unknown.length)v.action='Яндекс отдал неполный список страниц. Нажмите «Проверить» ещё раз.';
    else v.action='Нажмите «Проверить».';
    return v;
  }
  if(id==='s32'){
    const rows=g2wmCompanyMonitored(saved,workspace),home=g2wmUrlKey(g2AutoSiteTarget(workspace)),add='Яндекс Вебмастер → Индексирование → Мониторинг важных страниц → «Добавить»: главная и ключевые страницы. Затем нажмите «Проверить».';
    v.result=`Мониторинг важных страниц: ${rows.length} адресов, в поиске ${rows.filter(r=>r.searchable===true).length} · ${at}.`;if(v.ready)return v;
    if(!rows.length){v.result=`Мониторинг важных страниц пуст · ${at}.`;v.action=add;return v;}
    if(!rows.some(r=>g2wmUrlKey(r.url)===home))v.items.push({url:g2AutoSiteTarget(workspace),note:'главной нет в мониторинге',action:add,kind:'add'});
    for(const r of rows){
      if(r.searchable===true&&r.httpCode===200)continue;
      if(Number.isInteger(r.httpCode)&&r.httpCode>=400){v.items.push({url:r.url,note:'HTTP '+r.httpCode,action:'Восстановите страницу или уберите адрес из мониторинга, затем нажмите «Проверить».',kind:'http'});continue;}
      if(r.searchable===false&&['REDIRECT_NOTSEARCHABLE','NOT_CANONICAL','CLEAN_PARAMS'].includes(r.excludedStatus)){v.items.push({url:r.url,note:'в мониторинге неосновной адрес',action:'Замените адрес в мониторинге на основной (конечный) адрес страницы, затем нажмите «Проверить».',kind:'replace'});continue;}
      if(r.searchable===false&&r.excludedStatus){const [text,kind]=G2WM_EXCLUSION_REASONS[r.excludedStatus]||['Причина Яндекса: '+r.excludedStatus+'.','recrawl'];v.items.push({url:r.url,note:text,action:g2wmExclusionAction(kind,workspace),kind});continue;}
      v.items.push({url:r.url,note:'Яндекс ещё не подтвердил участие в поиске',action:'',kind:'recrawl'});
    }
    const kinds=new Set(v.items.map(i=>i.kind));
    v.action=kinds.size===1&&v.items[0].kind==='recrawl'?'Отправьте эти страницы на переобход: '+G2WM_RECRAWL_SHORT:kinds.size===1&&v.items[0].action?v.items[0].action:'Исправьте адреса по списку ниже (у каждого указано, как), затем нажмите «Проверить».';
    return v;
  }
  const values=saved.values||{},sum=k=>(values[k]||[]).reduce((s,x)=>s+(Number.isFinite(x?.value)?x.value:0),0),pos=(values.AVG_SHOW_POSITION||[]).filter(x=>Number.isFinite(x?.value)&&x.value>0);
  v.result=`За неделю: показов ${sum('TOTAL_SHOWS')}, кликов ${sum('TOTAL_CLICKS')}`+(pos.length?`, средняя позиция ${(pos.reduce((s,x)=>s+x.value,0)/pos.length).toFixed(1)}`:'')+` · ${at}.`;
  if(!v.ready)v.action='Показов с позицией пока нет: они появятся, когда страницы попадут в поиск (шаг 3.1). Нажмите «Проверить» через неделю.';
  return v;
}
function g2wmOauthDataHtml(id) {
  const saved=g2wmReviews()[id]?.apiObservationV1;if(!saved)return '';
  return `<details data-g2wm-oauth-data data-ui-keeper-key="g2wm:oauth-data:${id}"><summary>Данные официального API</summary><p>${escapeHtml(g2wmOauthFact(id))}</p><pre style="white-space:pre-wrap;overflow-wrap:anywhere">${escapeHtml(JSON.stringify(saved,null,2))}</pre><p>Ручные отметки и прежние результаты сохранены. Выборка и сводная статистика сами по себе не подтверждают готовность всех страниц.</p></details>`;
}
// Compact 3.1–3.3: check → result → one action. Data, manual marks and history stay in «Подробности».
function g2wmApiStepHtml(step){
  const id=step.id,v=g2wmApiVerdict(id),ui=g2wmOauthUi(),review=g2wmReviews()[id],text=value=>escapeHtml(String(value??''));
  const label=v.status==='not_needed'?'Не требуется':v.checking?'Проверяется…':v.ready?'Подтверждено':v.status==='problem'?'Есть замечания':'Требует наблюдения';
  const disabled=v.checking||(id==='s31'&&ui.recrawlPending)||(ui.pending&&ui.pendingAction!=='status')||!g2AutoSiteTarget()||v.status==='not_needed';
  const recrawl=v.recrawl, toSend=recrawl?.send.length||0;
  const submit=id==='s31'&&ui.info?.sharedReadOnly===true?
    '<p class="muted">Общее подключение читает данные. Для ручного переобхода используйте Яндекс Вебмастер.</p>':toSend?`<button type="button" class="g2sb-auto" data-g2wm-recrawl="${escapeAttr(recrawl.signature)}" ${disabled||!g2wCanEdit(g2wDef('webmaster'),'')?'disabled':''}>${ui.recrawlPending?'Отправляется…':'Отправить на переобход ('+toSend+')'}</button>`:'';
  const recrawlStatus=recrawl?(ui.recrawlError?`<p data-g2wm-recrawl-status role="alert">${text(ui.recrawlError)}</p>`:Number.isSafeInteger(recrawl.quotaRemainder)?`<p data-g2wm-recrawl-status role="status">Остаток суточной квоты после отправки: ${recrawl.quotaRemainder}.</p>`:''):'';
  const item=i=>{
    const receipt=recrawl?.results.get(i.url);
    return `<li><strong>${text(i.url)}</strong> — ${text(i.note)}${receipt?`<br><span data-g2wm-recrawl-result="${escapeAttr(receipt.status)}">${text(G2WM_RECRAWL_LABELS[receipt.status])}</span>`:''}${recrawl?.send.includes(i.url)?'<br><small data-g2wm-recrawl-candidate>К отправке</small>':''}${i.action&&v.action!==i.action?`<details data-ui-keeper-key="g2wm:api-item:${escapeAttr(id)}:${escapeAttr(i.url)}"><summary>Как исправить</summary><p>${text(i.action)}</p></details>`:''}</li>`;
  };
  const items=v.items.length?`<ul data-g2wm-api-items>${v.items.slice(0,20).map(item).join('')}</ul>${v.items.length>20?`<p>Ещё ${v.items.length-20} адресов — в «Подробностях».</p>`:''}`:'';
  const manualCriterion={s31:'Все проверяемые опубликованные URL из списка участвуют в поиске.',s32:'Приоритетные URL проверены в сервисе; подтверждённых ошибок не осталось.',s33:'В сервисе есть фактические показы и позиции за выбранный вами период.'}[id];
  const manual=v.status==='not_needed'?'':`<h6>Ручная отметка по данным сервиса</h6><div class="g2mu-actions">${!v.ready&&g2wmManualAvailable(id)?`<button type="button" data-g2wm-review="passed" data-g2wm-manual data-g2wm-step-id="${id}" title="${escapeAttr(manualCriterion)}">Подтвердить успешную проверку в сервисе</button>`:''}<button type="button" data-g2wm-review="failed" data-g2wm-manual data-g2wm-step-id="${id}">В сервисе обнаружена ошибка</button>${v.ready&&review?.result?`<button type="button" data-g2wm-review="reset" data-g2wm-step-id="${id}">Снять подтверждение</button>`:''}</div>`;
  const details=`<details data-g2wm-diagnostic-details data-ui-keeper-key="g2wm:diagnostic:${id}"><summary>Подробности</summary>${id==='s31'?g2wmCoverageHtml():''}${v.items.length>20?`<ul>${v.items.slice(20).map(item).join('')}</ul>`:''}${manual}${g2wmOauthDataHtml(id)}<details data-ui-keeper-key="g2wm:history:${id}"><summary>История</summary><pre style="white-space:pre-wrap;overflow-wrap:anywhere">${text(JSON.stringify(review||{},null,2))}</pre></details></details>`;
  return `<article class="g2mu-step g2wm-step" data-g2wm-diagnostic data-g2wm-api-step data-g2wm-step="${id}" data-g2sb-step-id="${id}" aria-busy="${v.checking||(id==='s31'&&!!ui.recrawlPending)}"><div class="g2mu-step-heading"><span class="g2mu-number">${step.number}</span><span class="g2mu-step-marker" style="cursor:default" aria-hidden="true">${v.ready?'✓':''}</span><div><h5>${text(step.title)}</h5><p>${text(step.what)}</p></div><span class="g2mu-step-status g2wm-step-status" data-g2wm-status="${v.status}" data-g2wm-verdict="${v.ready?'ready':'not_ready'}" role="status">${label}</span></div>${g2wmHowToHtml(id, `<p>${text(g2wmShortInstruction(id))}</p>${v.action ? `<p data-g2wm-api-next>${text(v.action)}</p>` : ""}`)}<p data-g2wm-fact>${text(v.result)}</p>${items}<div class="g2mu-actions">${submit}<button type="button" class="g2sb-auto" data-g2wm-diagnose="${id}" ${disabled?'disabled':''}>${v.checking?'Проверяется…':'Проверить'}</button><a href="https://webmaster.yandex.ru/" target="_blank" rel="noopener noreferrer">Открыть Яндекс Вебмастер ↗</a></div>${recrawlStatus}${details}</article>`;
}
function g2wmPassportSearchHistoryHtml(workspace=state) {
  const entry=guruPassportSourceRead(workspace).entries?.webmaster;
  const verified=g2wmOauthUi(workspace).info?.connectionId;
  const row=entry?.target===g2AutoSiteTarget(workspace)&&(!verified||entry.connectionId===verified)?entry.datasets?.find(item=>!item.scope):null;
  if(!row)return '';
  const queries=Array.isArray(row.details?.queries)?row.details.queries:[];
  const click=Number.isFinite(row.metrics?.organicClicks)?row.metrics.organicClicks:null;
  const shows=Number.isFinite(row.metrics?.organicImpressions)?row.metrics.organicImpressions:null;
  return `<details class="g2wm-search-stage" data-g2wm-passport-stat data-ui-keeper-key="g2wm:passport-stat">
    <summary>Органический поиск · данные Паспорта проекта</summary>
    <p>${escapeHtml(row.period.start)} — ${escapeHtml(row.period.end)} · ${row.complete?'подтверждённый срез':'неполный срез'} · ${escapeHtml(entry.resource.site)}</p>
    <p>Показы ${shows??'—'} · клики ${click??'—'}${Number.isSafeInteger(row.details?.indexed)?' · страниц в поиске '+row.details.indexed:''}</p>
    ${queries.length?`<p>Популярные запросы сайта, выборка до 50</p><ul>${queries.map(query=>'<li>'+escapeHtml(query.text)+'</li>').join('')}</ul>`:''}
    <p>Данные сайта целиком. Они не распределяются между продуктами.</p></details>`;
}
function g2wmMonitoringHtml() {
  if (g2ServiceBlockApplicability(G2WM_CONFIG, '', state) === 'not_needed') return '';
  g2wmOauthScheduleStatus();
  return `<section class="g2u-step g2wm-block" data-g2wm-monitoring><h4 class="g2u-title">Контроль индексации и позиций</h4>
    <button type="button" class="btn secondary" data-g2wm-open-setup>Открыть подключение в Gate 2</button>
    ${g2wmPassportSearchHistoryHtml()}
    ${g2wmWithCalculationScope(() => G2WM_MONITORING_STEPS.map(g2wmApiStepHtml).join(''))}</section>`;
}
function g2wmOauthClick(event) {
  if(event.target.closest?.('[data-g2wm-open-passport]')){
    guruNavigateToProject();
    requestAnimationFrame(()=>document.querySelector('[data-passport-sources]')?.scrollIntoView({block:'start'}));
    return;
  }
  const launch=event.target.closest?.('[data-g2sb-id="company-webmaster"] [data-g2wm-oauth-launch]');
  if(launch){
    const workspace=state,ui=g2wmOauthUi();
    if(ui.setupAuditRunning||(ui.pending&&ui.pendingAction!=='status')||!g2wmOauthLaunchReady(ui)||launch.href!==ui.startUrl){event.preventDefault();ui.launchAttemptedId='';void g2wmOauthAction('connect');return;}
    // Native target=_blank navigation carries the real URL to embedded hosts.
    // Do not create an empty window or keep a WindowProxy across an await.
    ui.awaitingAuthorization=true;ui.authConnectionId=ui.info?.connectionId||'';ui.authStartedAt=Date.now();ui.authUntil=Date.now()+600000;
    setTimeout(()=>{if(g2wmOauthMounted(workspace,ui))g2wRefresh({changedCardId:'webmaster'});},0);return;
  }
  const button=event.target.closest?.('[data-g2sb-id="company-webmaster"] [data-g2wm-oauth-action]');if(!button)return;
  event.preventDefault();if(button.disabled)return;const action=button.dataset.g2wmOauthAction;
  if(action==='connect'){
    const ui=g2wmOauthUi(),id=g2wmOauthClientId(ui);
    if(!/^[a-f\d]{32}$/i.test(id)){
      const block=button.closest('[data-g2sb-id="company-webmaster"]');block.open=true;
      const setup=block.querySelector('[data-g2wm-oauth-settings]');if(setup)setup.open=true;
      const input=block.querySelector('[data-g2wm-oauth-client-id]');input?.focus({preventScroll:true});input?.scrollIntoView({block:'center',behavior:'instant'});
      if(id){input?.setCustomValidity('Введите Client ID из 32 символов: цифры и латинские буквы a–f.');input?.reportValidity();}return;
    }
  }
  void g2wmOauthAction(action);
}

function g2wmSitemapIssueText(issue, workspace = state) {
  const tilda = String(g2wPlatform(workspace)).toLowerCase() === 'tilda';
  const publish = tilda
    ? 'В Tilda откройте «Настройки страницы → SEO», проверьте доступность для поиска и опубликуйте страницу. Включите её конечный HTTPS-адрес в карту по настройкам сайта.'
    : 'Добавьте конечный HTTPS-адрес в генератор Sitemap на сайте и опубликуйте обновлённую карту.';
  const messages = {
    url_missing: ['Опубликованный адрес для поиска отсутствует во всех прочитанных картах.', publish],
    sitemap_unavailable: ['Файл Sitemap не прочитан.', 'Проверьте адрес и публикацию карты. Файл должен открываться с HTTP 200.'],
    empty_sitemap: ['В прочитанных картах нет адресов страниц.', 'Добавьте опубликованные страницы в Sitemap и опубликуйте карту.'],
    xml_format: ['Файл не является корректным XML Sitemap.', 'Исправьте XML или настройте повторную генерацию Sitemap в CMS.'],
    xml_unsupported: ['XML содержит структуру, которую GURU не может безопасно прочитать.', 'Проверьте карту в инструменте «Анализ файлов Sitemap» Яндекс Вебмастера.'],
    sitemap_namespace: ['У XML отсутствует поддерживаемое пространство имён Sitemap.', 'Укажите http://www.sitemaps.org/schemas/sitemap/0.9 на корневом элементе и повторите проверку.'],
    sitemap_blocked: ['Обход файла Sitemap закрыт в robots.txt.', 'Разрешите Яндексу скачивать этот файл в robots.txt.'],
    robots_unknown: ['GURU не смог прочитать robots.txt и проверить доступ робота.', 'Проверьте ответ robots.txt и повторите проверку.'],
    sitemap_size_limit: ['Файл превысил предел чтения GURU в 1 МиБ.', 'Разбейте карту на меньшие файлы или проверьте её в Яндекс Вебмастере.'],
    sitemap_encoding: ['GURU не смог прочитать тело XML в полученной кодировке или сжатии.', 'Проверьте, что карта отдаётся в UTF‑8. Если файл сжат, проверьте его в Яндекс Вебмастере.'],
    xml_limit: ['Структура XML превысила предел разбора GURU.', 'Разделите карту на несколько файлов или проверьте её в Яндекс Вебмастере.'],
    outside_project_entries: ['В XML есть адреса вне текущего сайта или с неподдерживаемым URL.', 'Откройте карту и проверьте адреса в элементах loc.'],
    saved_map_outside_project: ['Сохранённый Sitemap относится к другому сайту.', 'Укажите URL Sitemap текущего проекта в настройках robots.txt и Sitemap GURU.'],
    maps_unchecked: ['Не все найденные карты прочитаны в пределах одного запуска.', 'Проверьте список карт и используйте «Анализ файлов Sitemap» для непрочитанной части.'],
    urls_unchecked: ['Часть адресов вышла за предел автоматической сверки.', 'Проверьте оставшиеся адреса в Яндекс Вебмастере.'],
    candidates_unchecked: ['Часть адресов из Платформы ещё не подтверждена по HTTP.', 'Запустите шаг 2.2. GURU проверит адреса, которых нет в прочитанных картах.'],
    canonical_other: ['Страница объявляет другой канонический URL.', 'Сверьте canonical и включите в Sitemap нужный конечный адрес.'],
    listed_noindex: ['URL присутствует в Sitemap, а страница содержит noindex.', 'Если страница нужна в поиске, снимите noindex и опубликуйте её. Иначе уберите адрес из Sitemap.'],
    listed_robots_blocked: ['URL присутствует в Sitemap, а robots.txt запрещает его обход.', 'Если страница нужна в поиске, разрешите её обход. Иначе уберите адрес из Sitemap.'],
    timeout: ['Истекло время ожидания ответа.', 'Убедитесь, что указанный адрес открывается, и повторите проверку.'],
    network: ['Сайт или DNS не ответили на запрос GURU.', 'Проверьте доступность указанного адреса и повторите проверку.'],
    tls_invalid: ['Сертификат HTTPS не прошёл проверку.', 'Проверьте имя домена, срок и цепочку сертификата на хостинге.'],
    redirect_loop: ['Адрес попал в цикл перенаправлений.', 'Уберите взаимные редиректы и направьте запрос на конечный HTTPS-адрес.'],
    redirect_limit: ['Цепочка перенаправлений превысила предел проверки.', 'Сократите цепочку до прямого перехода на конечный HTTPS-адрес.'],
    redirect_target: ['Редирект ведёт за пределы сайта проекта или на неподдерживаемый адрес.', 'Сверьте адрес файла или правила перенаправлений на хостинге.'],
    redirect_wrong: ['Редирект переводит HTTPS-запрос на HTTP.', 'Задайте конечный HTTPS-адрес без перехода на HTTP.'],
    private_address: ['DNS вернул непубличный адрес.', 'Проверьте общедоступную запись DNS сайта.'],
    request_limit: ['Достигнут предел запросов за одну проверку.', 'Сократите цепочки перенаправлений или проверьте оставшиеся URL отдельно.'],
    body_unavailable: ['Тело страницы получено не полностью или в неподдерживаемой кодировке.', 'Проверьте ответ указанного адреса и кодировку UTF‑8.'],
    local_network: ['Браузер не получил ответ локальной диагностики GURU.', 'Проверьте, что localhost:3000 открывается, и повторите проверку.'],
    busy: ['Локальная диагностика занята другим запуском.', 'Дождитесь завершения текущей проверки и повторите.'],
    invalid_response: ['Локальная диагностика вернула некорректный или неполный ответ.', 'Проверьте текущую сборку GURU и повторите проверку.'],
    invalid_domain: ['В настройках проверки есть неподдерживаемый адрес.', 'Сверьте основной HTTPS-адрес и сохранённые адреса Sitemap в GURU.'],
  };
  if (messages[issue.code]) return messages[issue.code];
  if (issue.code === 'http_error' || issue.code === 'not_html') return [
    'Адрес из Платформы не подтвердился как опубликованная HTML-страница.',
    'Сверьте URL в GURU. Если страница нужна, опубликуйте её и проверьте, что она возвращает HTTP 200.',
  ];
  return ['GURU не подтвердил ответ источника (' + (issue.code || 'page_unverified') + ').',
    'Откройте указанный URL и повторите проверку после восстановления доступа.'];
}

function g2wmSitemapReport(observation, status, workspace = state) {
  const sitemap = observation?.sitemap;
  if (!sitemap) return null;
  const issues = sitemap.issues || (sitemap.files || []).filter(file => file.result !== 'passed')
    .map(file => ({ code: file.error, url: file.input || file.url, http: file.code }));
  const legacyMissing = !sitemap.comparisonVersion && sitemap.missing?.length;
  const hasLocalResult = sitemap.result === 'passed' && !sitemap.partial;
  const summary = hasLocalResult
    ? `Карты прочитаны. Проверенные опубликованные адреса для поиска найдены.`
    : legacyMissing ? 'В прежнем результате есть непроверенное расхождение. Повторите сверку конечных адресов.'
    : status === 'problem' ? 'В Sitemap обнаружены подтверждённые проблемы.' : 'Проверка Sitemap неполная.';
  const text = value => escapeHtml(String(value ?? ''));
  const rows = issues.map(issue => {
    const [reason, action] = g2wmSitemapIssueText(issue, workspace);
    const source = ['fixed', 'products', 'categories', 'custom'].includes(issue.group) && issue.id
      ? ` <button type="button" class="small-btn" data-g2wm-platform-url data-g2wm-url-group="${escapeAttr(issue.group)}" data-g2wm-url-id="${escapeAttr(issue.id)}">Открыть адрес в Платформе</button>` : '';
    return `<li data-g2wm-sitemap-issue="${escapeAttr(issue.code || '')}">${issue.name ? `<strong>${text(issue.name)}</strong><br>` : ''}
      ${issue.url ? `<code>${text(issue.url)}</code><br>` : ''}${issue.input && issue.input !== issue.url ? `Исходный URL ${text(issue.input)}.<br>` : ''}
      ${text(reason)}${issue.http != null ? ` HTTP ${text(issue.http)}.` : ''}${issue.count ? ` Пропущено ${text(issue.count)}.` : ''}
      ${issue.rule ? ` Правило robots.txt ${text(issue.rule)}.` : ''}
      ${issue.canonical && issue.code === 'canonical_other' ? ` Canonical ${text(issue.canonical)}.` : ''}<br>${text(action)}${source}</li>`;
  }).join('');
  const excluded = sitemap.excluded || [];
  const checkedAt = Date.parse(sitemap.checkedAt || observation.checkedAt);
  const html = `<div data-g2wm-sitemap-report style="overflow-wrap:anywhere">
    ${Number.isFinite(checkedAt) ? `<p class="ui-description">Локальная диагностика GURU · ${text(new Date(checkedAt).toLocaleString('ru-RU'))}</p>` : ''}
    ${(sitemap.files || []).length ? `<p>Файлов проверено ${text(sitemap.files.length)}. Уникальных адресов в прочитанном XML ${text(sitemap.totalLocations ?? '—')}.</p>` : ''}
    ${legacyMissing ? `<ul>${sitemap.missing.map(url => `<li>${text(url)}</li>`).join('')}</ul>` : ''}
    ${rows ? `<ul>${rows}</ul>` : ''}
    ${excluded.length ? `<details><summary>Адреса, исключённые из сверки (${excluded.length})</summary><ul>${
      excluded.map(item => {
        const why = item.code === 'service_page' ? 'служебная страница'
          : item.code === 'noindex' ? 'указан noindex'
          : item.code === 'robots_blocked' ? 'robots.txt запрещает обход (' + item.rule + ')'
          : 'канонический URL есть в Sitemap';
        return `<li>${item.name ? text(item.name) + ' · ' : ''}${text(item.url)} · ${text(why)}</li>`;
      }).join('')}</ul></details>` : ''}
    ${!rows && !hasLocalResult && !legacyMissing ? '<p>Источники прошлого запуска не содержат причины. Нажмите «Повторить проверку», чтобы получить актуальные сведения.</p>' : ''}
  </div>`;
  return { summary, html };
}

function g2wmDiagnosticStepHtml(step) {
  if(step.id==='s21')return g2wmPageReportHtml(step);
  if(['s31','s32','s33'].includes(step.id))return g2wmApiStepHtml(step);
  const id=step.id,status=g2wmStepStatus(id),reviews=g2wmReviews(),review=reviews[id],page=g2wmPageObservation(),map=g2wmSitemapObservation(),o=id==='s22'?map:page?{...page,sitemap:map?.sitemap||page.sitemap}:null;
  const current=g2wmDiagnosticCurrent(state,undefined,id),busy=g2wmDiagnosticPending?.workspace===state&&g2wmDiagnosticPending.projectId===activeProjectId;
  const external=['s11','s12','s31','s32','s33'].includes(id),technical=['s21','s22','s34'].includes(id);
  const outcome=g2wmDiagnosticResult(id==='s22'?'s22':'s21');
  const apiUi=g2wmOauthUi(),checking=technical?busy&&g2wmDiagnosticPending.stepId===id:['s31','s32','s33'].includes(id)&&apiUi.pendingAction==='data'&&(!apiUi.pendingStep||apiUi.pendingStep===id);
  const sitemapReport = current && status !== 'not_needed' && id === 's22' ? g2wmSitemapReport(o, status) : null;
  const label=status==='not_needed'?'Не требуется':checking?'Проверяется':sitemapReport?({ready:'Готово',problem:'Проблема'}[status]||'Проверка неполная'):technical&&review?.method==='automatic'?(status==='ready'?'Готово':outcome==='failed'&&current?'Требует действия':current?'Не удалось проверить':'Требует действия'):external?g2wmLabel(status):'Требует действия';
  const text=value=>escapeHtml(String(value??''));
  let fact=external?'Требуется подключение: авторизованный API Яндекс Вебмастера недоступен.':!o?'Автоматическая проверка ещё не выполнена.':!current?'Результат устарел: изменились настройки или прошло 24 часа.':g2wmDiagnosticResult(id)==='passed'?(id==='s22'?'Sitemap прочитан, целевые опубликованные URL найдены.':id==='s34'?'Техническая подготовка завершена. Отправка и включение в поиск не подтверждены.':`Проверено ${o.pages.length} URL: HTTP, HTTPS, редиректы, robots.txt, noindex и canonical.`):g2wmDiagnosticResult(id)==='failed'?'Обнаружены ограничения или расхождения; причина указана ниже.':'Не удалось проверить все параметры. Готовность не подтверждена.';
  if(o?.partial&&technical&&current)fact+=' '+o.note;
  if (['s11', 's12'].includes(id) && g2wmSetupApiStatus(id)) {
    fact = status === 'ready' ? 'API Яндекс Вебмастера подтвердил ' + (id === 's11' ? 'точный HTTPS-адрес сайта.' : 'права на сайт.')
      : status === 'needs_check' ? 'Укажите основной HTTPS-адрес сайта в Паспорте проекта.'
      : ({ host_not_found: 'Сайт не найден в аккаунте Яндекса. Сверьте основной адрес и аккаунт.',
        host_not_verified: 'Яндекс не подтвердил права на сайт. Подтвердите их в Вебмастере.',
        permission_missing: 'Яндекс запретил доступ к API. Проверьте разрешения OAuth.' })[g2wmSetupApiCurrent()?.error]
        || 'Яндекс не подтвердил подключение сайта.';
  } else if(external&&status==='ready')fact='Ранее подтверждено пользователем. Ручное подтверждение сохранено.';
  else if (external && apiUi.info?.status === 'connected' &&
      !['forbidden', 'not_found', 'not_verified', 'not_checked'].includes(apiUi.info.siteAccessStatus))
    fact = 'Официальный API подключён; выбранный сайт найден, права подтверждены.';
  if(g2wmOauthFact(id))fact=g2wmOauthFact(id);
  if(external&&['s31','s32'].includes(id)&&o)fact+=current?` Техническая проверка: ${outcome==='passed'?'готово':outcome==='failed'?'требует действия':'не удалось проверить'}.`:' Технический результат устарел.';
  if(id==='s11'&&g2AutoSiteStatus()==='ready')fact+=' HTTPS уже подтверждён общей проверкой домена.';
  const issues=current&&o?(id==='s22'?[]:o.pages.flatMap(p=>p.issues.map(i=>({...i,url:p.url})))):[];
  const mapIssue=current&&o&&id==='s34'&&o.sitemap.result!=='passed';
  if (sitemapReport) fact = sitemapReport.summary;
  const apiSitemapIssue = ['s22', 's34'].includes(id) && g2wmSetupSitemapIssue();
  const providerFact = apiSitemapIssue === 'errors'
    ? 'Вебмастер сообщил об ошибках Sitemap. Откройте «Индексирование → Файлы Sitemap», проверьте указанный файл и повторите проверку.'
    : 'Яндекс ещё не обнаружил Sitemap. Сверьте список в Вебмастере и повторите проверку после обработки.';
  if (apiSitemapIssue) fact += ' ' + providerFact;
  // 3.1 shows every page in the coverage summary; avoid a second, partial problem line.
  const covered=id==='s31'&&!!review?.apiObservationV1,primary=covered?null:issues[0];
  const mapCause = mapIssue && (o.sitemap.issues?.[0] ||
    o.sitemap.files.find(file => file.result !== 'passed'));
  const mapAdvice = mapCause && g2wmSitemapIssueText({ ...mapCause, code: mapCause.error || mapCause.code });
  if (mapIssue) fact += mapAdvice ? ' ' + (mapCause.url ? mapCause.url + '. ' : '') + mapAdvice[0]
    : ' Проверьте подробный результат Sitemap в шаге 2.2.';
  let action = primary ? g2wmShortInstruction(primary.code) : mapIssue ? mapAdvice?.[1] || g2wmShortInstruction('sitemap')
    : external && status !== 'ready' ? g2wmShortInstruction(id) : '';
  if(covered)action='';
  if(technical&&!current)action='Нажмите «Проверить»: GURU возьмёт существующие URL проекта и продуктов, без ручных отметок.';
  const fallbackInstruction = {
    s22: "Нажмите «Проверить», чтобы сверить сохранённые карты сайта с опубликованными страницами. Откройте результат Sitemap. После исправления повторите проверку.",
    s34: "Сверьте целевые URL с результатом проверки Sitemap и данными Метрики. При необходимости отправьте приоритетные URL на переобход и повторите проверку.",
  }[id];
  const instructions = g2wmHowToHtml(id, action ? `<p>${text(primary?.message||(mapIssue?'Сверьте причину и исправьте только подтверждённую ошибку.':'Сверьте фактическое состояние в сервисе.'))}</p><h5>Где нажать / Как проверить</h5><p>${text(action)}</p><a href="${external?'https://webmaster.yandex.ru/':String(g2wPlatform()).toLowerCase()==='tilda'?'https://tilda.cc/login/':'https://www.nic.ru/help/'}" target="_blank" rel="noopener noreferrer">Открыть настройку ↗</a><h5>Сверка</h5><p>${external?'Подтверждайте только наблюдение в выбранном сайте. Если данных нет, оставьте результат непроверенным.':'После сохранения и публикации нажмите «Проверить». При повторной ошибке сохраните её код и время для поддержки.'}</p>` : `<p>${text(fallbackInstruction || g2wmShortInstruction(id))}</p>`, Boolean(action));
  const hiddenMissing=g2wmIndexingPages().filter(p=>!p.technical&&!p.anchor&&!p.publicUrl);
  const details=`<details data-g2wm-diagnostic-details data-ui-keeper-key="g2wm:diagnostic:${id}"><summary>Детали проверки, источники и история</summary><p>Автоматически: HTTP/HTTPS, редиректы, robots.txt для Yandex, noindex, canonical, Sitemap. Через API: индекс, права, мониторинг, статистика. Участие пользователя: доступ, публикация и исправление внешних настроек.</p><p>${text(o?.note||'Результат HTTP не равен присутствию в поиске.')}</p>${o?`<p>${text(new Date(o.checkedAt).toLocaleString('ru-RU'))} · результат действует до 24 часов или изменения настроек.</p><ul>${o.pages.map(p=>`<li><strong>${text(p.input)}</strong> → HTTP ${text(p.code??'не получен')}, ${text(p.result)}${p.issues.map(i=>`<br>${text(i.message)}`).join('')}</li>`).join('')}</ul><pre style="white-space:pre-wrap;overflow-wrap:anywhere">${text(JSON.stringify(id==='s22'?o.sitemap:{robots:o.robots,sitemap:o.sitemap,limits:o.limits},null,2))}</pre>`:''}${hiddenMissing.length?`<details><summary>Страницы без опубликованного URL: ${hiddenMissing.length}</summary>${hiddenMissing.map(p=>`<p>${text(p.name)} <button type="button" data-g2wm-platform-url data-g2wm-url-group="${escapeAttr(p.group)}" data-g2wm-url-id="${escapeAttr(p.id)}">Открыть Платформу →</button></p>`).join('')}<p>Пустая необязательная страница не требует создания ради проверки. GURU проверяет существующие опубликованные URL.</p></details>`:''}<a href="https://yandex.ru/dev/webmaster/doc/ru/" target="_blank" rel="noopener noreferrer">API Вебмастера</a> · <a href="https://help-ru.tilda.cc/search-engine" target="_blank" rel="noopener noreferrer">SEO Tilda</a>${g2wmOauthDataHtml(id)}<p>История и сохранённые пользовательские отметки:</p><pre style="white-space:pre-wrap;overflow-wrap:anywhere">${text(JSON.stringify(review||{},null,2))}</pre></details>`;
  const manualCriterion={s11:'Основной HTTPS-сайт уже добавлен в Вебмастер.',s12:'Права на выбранный сайт действуют.',s31:'Все проверяемые опубликованные URL из списка участвуют в поиске.',s32:'Приоритетные URL проверены в сервисе; подтверждённых ошибок не осталось.',s33:'В сервисе есть фактические показы и позиции за выбранный вами период.'}[id]||'';
  const notNeeded=status==='not_needed';
  return `<article class="g2mu-step g2wm-step" data-g2wm-diagnostic data-g2wm-step="${id}" data-g2sb-step-id="${id}" aria-busy="${!!checking}"><div class="g2mu-step-heading"><span class="g2mu-number">${step.number}</span><span class="g2mu-step-marker" style="cursor:default" aria-hidden="true">${status==='ready'?'✓':status==='problem'?'!':''}</span><div><h5>${text(step.title)}</h5><p>${text(step.what)}</p></div><span class="g2mu-step-status g2wm-step-status" data-g2wm-status="${status}">${checking?'Проверяется':g2wmLabel(status)}</span></div>${instructions}<p><strong>Текущее состояние: ${text(label)}</strong></p>${sitemapReport?'':g2wmOutcomeHtml(g2wmOauthUi().stepOutcomes[id])}<p data-g2wm-fact>Результат: ${text(notNeeded?'Этот шаг не требуется для выбранного маршрута.':fact)}</p>${sitemapReport?.html || ''}${notNeeded?'':`${primary?`<p>${text(primary.url)}: ${text(primary.message)}</p>`:''}${action?`<p>Следующее действие: ${text(primary?'Сверьте указанную причину и откройте инструкцию исправления.':mapIssue?'Сверьте Sitemap и повторите проверку.':external?'Откройте сервис и проверьте факт для выбранного сайта.':'Запустите автоматическую проверку опубликованных URL.')}</p>`:''}<div class="g2mu-actions">${id!=='s12'&&id!=='s11'?`<button type="button" class="g2sb-auto" data-g2wm-diagnose="${id}" ${id==='s22' && review?.method==='automatic'?'data-g2wm-force':''} ${(technical?busy:g2wmOauthUi().pending)||!g2AutoSiteTarget()?'disabled':''}>${(technical?busy&&g2wmDiagnosticPending.stepId===id:g2wmOauthUi().pendingStep===id)?'Проверяется…':id==='s22' && review?.method==='automatic'?'Повторить проверку':'Проверить'}</button>`:''}${external?'<a href="https://webmaster.yandex.ru/" target="_blank" rel="noopener noreferrer">Открыть Яндекс Вебмастер ↗</a>':''}${external&&status!=='ready'&&g2wmManualAvailable(id)?`<p>Критерий успеха: ${text(manualCriterion)}</p><button type="button" data-g2wm-review="passed" data-g2wm-manual data-g2wm-step-id="${id}">Подтвердить успешную проверку в сервисе</button>`:''}${external&&review?.result?`<button type="button" data-g2wm-review="reset" data-g2wm-step-id="${id}">Снять подтверждение</button>`:''}</div>${external?`<details><summary>Зафиксировать ошибку или отсутствие данных</summary><p>Это ваше наблюдение в сервисе; оно сохраняется отдельно от автоматических данных Яндекса.</p><div class="g2mu-actions"><button type="button" data-g2wm-review="failed" data-g2wm-manual data-g2wm-step-id="${id}">В сервисе обнаружена ошибка</button><button type="button" data-g2wm-review="pending" data-g2wm-manual data-g2wm-step-id="${id}">Данных пока нет</button></div></details>`:''}`}${details}</article>`;
}
async function g2wmStepRun(id,force=false){
  if(g2wmStepStatus(id)==='not_needed')return;
  if(G2WM_MONITORING_STEPS.some(step=>step.id===id))return g2wmApiStepRun(id);
  if(!G2WM_READINESS_STEPS.some(step=>step.id===id))return;
  if(['s11','s12'].includes(id))return g2wmOauthAction('check',{stepId:id});
  return g2wmDiagnosticRun(id,{force});
}
function g2wmCommitTechnical(id,observation,cached=false,workspace=state){
  if(!observation)return;
  const at=id==='s22'?(observation.sitemap.checkedAt||observation.checkedAt):(observation.pageCheckedAt||observation.checkedAt);
  const source=id==='s22'||id==='s34'&&!observation.pages?.length?'sitemapObservationV1':id==='s34'?'technicalObservationV1':'observation';
  // Composition references the shared, current facts instead of copying a full page report.
  const patch={method:'automatic',checkedAt:at,fingerprint:g2wmFingerprint(id,workspace),evidence:{source:'local-http-tls',observation:cached?'existing-technical-facts':id==='s21'?'s21.observation':id+'.'+source}};
  if(!cached)patch[source]=observation;
  const previous=g2wmReviews(workspace)[id],working={...previous,...patch};g2wmReviews(workspace,true)[id]=working;
  patch.result=g2wmDiagnosticResult(id,workspace);g2wmReviews(workspace,true)[id]=previous;
  const changed=g2wmDiagnosticSaveReview(id,patch,workspace);
  g2wmActionOutcome(g2wmOauthUi(workspace),id,'Локальная диагностика GURU',patch.result==='passed'?'Проверка завершена: требования выполнены.':patch.result==='failed'?'Найдена подтверждённая проблема.':'Не удалось полностью подтвердить результат.',at,cached);
  if(changed){guruGateReadinessCache.delete('gate-2');g2wSave();nowGuideMarkWorkspaceChanged();}
  if(state===workspace)g2wRefresh({changedCardId:'webmaster'});
}
function g2wmSitemapApplyInputLimits(sitemap, input, limited) {
  const truncatedMaps = input.sitemaps.length > 8;
  const issues = (sitemap.issues || []).filter(issue => !truncatedMaps || !['url_missing', 'empty_sitemap'].includes(issue.code));
  if (truncatedMaps) {
    sitemap.missing = [];
    sitemap.partial = true;
  }
  for (const row of input.excluded.filter(row => row.reason === 'outside_project' && row.name === 'Сохранённый Sitemap')) {
    issues.push({ code: 'saved_map_outside_project', url: row.url, result: 'failed' });
  }
  if (truncatedMaps) issues.push({ code: 'maps_unchecked', url: input.sitemaps[8], count: input.sitemaps.length - 8, result: 'unknown' });
  else if (limited) issues.push({ code: 'urls_unchecked', result: 'unknown' });
  sitemap.issues = issues;
  if (issues.some(issue => issue.result === 'failed')) sitemap.result = 'failed';
  else if (issues.some(issue => issue.result === 'unknown')) sitemap.result = 'unknown';
}

function g2wmSitemapFromPages(source, pages, input) {
  const complete = source.files.length > 0 && Array.isArray(source.locations) && !source.partial && source.files.every(file => file.result === 'passed');
  const listed = new Set((source.locations || []).map(item => item.url));
  const boundedList = listed.size < (source.totalLocations || 0);
  const eligible = pages.filter(page => page.result === 'passed' && page.indexable !== false &&
    page.facts?.noindex !== true && page.robots?.allowed !== false);
  const missing = new Map();
  if (complete && !boundedList) {
    for (const page of eligible) if (!listed.has(page.url)) missing.set(page.url, {
      code: 'url_missing', result: 'failed', url: page.url, input: page.input,
      name: page.name, group: page.group, id: page.id, http: page.code,
    });
  }
  const checked = new Set(pages.filter(page => page.result !== 'unknown').map(page => page.input));
  const pending = complete ? input.pages.filter(page => page.indexable !== false && !checked.has(page.url) && !listed.has(page.url)) : [];
  if (complete && boundedList) pending.push(...eligible.filter(page => !listed.has(page.url)));
  const recomputed = ['url_missing', 'listed_noindex', 'listed_robots_blocked'];
  const issues = [...(source.issues || []).filter(issue => !recomputed.includes(issue.code)), ...missing.values()];
  for (const page of pages) {
    if (page.indexable === false || (!listed.has(page.input) && !listed.has(page.url))) continue;
    const cause = page.issues?.find(issue => ['noindex', 'robots_blocked'].includes(issue.code));
    if (cause) issues.push({ code: 'listed_' + cause.code, result: 'failed', url: page.url, input: page.input,
      name: page.name, group: page.group, id: page.id, http: page.code, rule: page.robots?.rule });
  }
  if (pending.length) issues.push({ code: 'candidates_unchecked', count: pending.length, url: pending[0].url, result: 'unknown' });
  const sitemap = { ...source, comparisonVersion: 1, missing: [...missing.keys()], issues,
    result: source.files.some(file => file.result === 'failed') ? 'failed' : complete ? 'passed' : 'unknown' };
  g2wmSitemapApplyInputLimits(sitemap, input, input.metadataLimited || input.sitemaps.length > 8);
  return sitemap;
}

async function g2wmSitemapRun({force=false,owner='s22'}={}){
  if(g2wmDiagnosticPending||g2wmTildaGuidePending||!g2wCanEdit(g2wDef('webmaster'),'')||g2wmStepStatus('s22')==='not_needed')return;
  const workspace=state,projectId=activeProjectId,settings=g2wmDiagnosticSettings(workspace),input=g2wmDiagnosticInputs(workspace),previous=g2wmSitemapObservation(workspace);
  if(!input.url)return;
  if(!force&&g2wmDiagnosticResult('s22',workspace)==='passed')return g2wmCommitTechnical('s22',previous,true,workspace);
  const job={workspace,projectId,stepId:owner};g2wmDiagnosticPending=job;g2wRefresh({changedCardId:'webmaster'});
  const pages = g2wmDiagnosticCurrent(workspace) ? g2wmPageObservation(workspace).pages : [];
  const expected = [...new Set([input.url, ...pages.filter(page => page.result === 'passed' &&
    page.indexable !== false && page.facts?.noindex !== true && page.robots?.allowed !== false)
    .map(page => page.url || page.input)])];
  const comparisonLimited = expected.length > 320 || input.metadataLimited || input.sitemaps.length > 8;
  const verified = new Set(pages.filter(page => page.result === 'passed').map(page => page.input));
  const descriptors = input.pages.map(page => ({ ...page, confirmed: verified.has(page.url) }));
  try{
    const response=await fetch('/api/gpt?mode=site-check',{method:'POST',cache:'no-store',headers:{'Content-Type':'application/json','X-GURU-Site-Check':'1'},body:JSON.stringify({projectId:String(projectId),kind:'pages',url:input.url,urls:expected.slice(0,320),pages:descriptors,sitemaps:input.sitemaps.slice(0,8),excludeUrls:input.excludeUrls,sitemapOnly:true}),signal:AbortSignal.timeout(33000)});
    const data = await response.json();
    if (!response.ok) throw Object.assign(Error('Sitemap request failed'), { code: data.error, http: response.status });
    if (data.version !== 1 || data.policy !== G2WM_PAGE_POLICY || data.projectId !== String(projectId) ||
        data.target !== input.url || !data.sitemap || !Array.isArray(data.pages) || data.pages.length)
      throw Object.assign(Error('Unexpected sitemap response'), { code: 'invalid_response' });
    if (state !== workspace || activeProjectId !== projectId || g2wmDiagnosticSettings(workspace) !== settings) return;
    data.settings = settings;
    data.sitemap.checkedAt = data.checkedAt;
    g2wmSitemapApplyInputLimits(data.sitemap, input, comparisonLimited);
    g2wmCommitTechnical(owner, data, false, workspace);
  } catch (error) {
    if (state === workspace && activeProjectId === projectId && g2wmDiagnosticSettings(workspace) === settings) {
      const at = new Date().toISOString();
      const cause = error.name === 'TimeoutError' ? 'timeout' : error.name === 'SyntaxError' ? 'invalid_response' : error.code || 'local_network';
      g2wmCommitTechnical(owner, { version: 1, policy: G2WM_PAGE_POLICY, projectId: String(projectId), target: input.url,
        settings, checkedAt: at, pages: [], sitemap: { checkedAt: at, result: 'unknown', files: [], missing: [],
          partial: true, comparisonVersion: 1, issues: [{ code: cause, http: error.http, result: 'unknown' }] } }, false, workspace);
    }
  }
  finally{if(g2wmDiagnosticPending===job)g2wmDiagnosticPending=null;if(state===workspace&&activeProjectId===projectId)g2wRefresh({changedCardId:'webmaster'});}
}
async function g2wmDiagnosticRun(id='s21',{force=false}={}) {
  if(id==='s22')return g2wmSitemapRun({force});
  if(!['s21','s34'].includes(id))return;
  if(id==='s34'&&g2wmDiagnosticResult('s21')==='passed'&&g2wmDiagnosticResult('s22')!=='passed')return g2wmSitemapRun({force,owner:'s34'});
  if(!force&&g2wmDiagnosticResult(id)==='passed')return g2wmCommitTechnical(id,g2wmPageObservation(),true);
  if(g2wmDiagnosticPending||g2wmTildaGuidePending||!g2wCanEdit(g2wDef('webmaster'),'')||g2wmStepStatus(id)==='not_needed')return;
  const workspace=state,projectId=activeProjectId,settings=g2wmDiagnosticSettings(workspace),input=g2wmDiagnosticInputs(workspace);
  if(!input.url)return;
  const job={workspace,projectId,stepId:id};g2wmDiagnosticPending=job;g2wRefresh({changedCardId:'webmaster'});
  const previousObservation=g2wmPageObservation(workspace);
  const started=Date.now();let observation,lastRequest=0,operationId='',usedSitemapAt='';
  const current=()=>state===workspace&&activeProjectId===projectId&&g2wmDiagnosticSettings(workspace)===settings;
  const request=async(urls,pages,discover)=>{
    const delay=Math.max(0,1500-(Date.now()-lastRequest));if(delay)await new Promise(r=>setTimeout(r,delay));
    if(!current())throw Error('changed_configuration');
    const remaining=60000-(Date.now()-started);if(remaining<=0)throw Error('time_budget');lastRequest=Date.now();
    const response=await fetch('/api/gpt?mode=site-check',{method:'POST',cache:'no-store',headers:{'Content-Type':'application/json','X-GURU-Site-Check':'1'},body:JSON.stringify({projectId:String(projectId),kind:'pages',...(operationId?{operationId}:{}),url:input.url,urls,pages,discover,excludeUrls:discover?input.excludeUrls:[],pageOnly:!discover,sitemaps:discover?input.sitemaps.slice(0,8):[]}),signal:AbortSignal.timeout(Math.min(33000,remaining))});
    const data=await response.json();
    if(!response.ok||data.version!==1||data.policy!==G2WM_PAGE_POLICY||data.projectId!==String(projectId)||data.target!==input.url||!Array.isArray(data.pages)||!data.sitemap||!data.pages.every(p=>typeof p.input==='string'&&['passed','failed','unknown'].includes(p.result))||new Set(data.pages.map(p=>p.input)).size!==data.pages.length)throw Error(data.message||'Локальная диагностика недоступна.');
    if(discover&&(!data.discovery||!Array.isArray(data.discovery.pages)||data.discovery.pages.length>320||!Number.isInteger(data.discovery.total)||data.discovery.total<data.discovery.pages.length||!data.pages.every(p=>data.discovery.pages.some(d=>d.url===p.input))))throw Error('Источник не вернул подтверждённый набор URL.');
    if(!discover&&(data.pages.length!==urls.length||!data.pages.every(p=>urls.includes(p.input))))throw Error('Получен неполный ответ пакета.');
    if(typeof data.operationId==='string'&&/^[a-f0-9-]{36}$/.test(data.operationId))operationId=data.operationId;
    return data;
  };
  const unknown=(p,message)=>({...p,input:p.url,code:null,hops:[],issues:[{code:'not_checked',message}],result:'unknown',available:false});
  try{
    let first;
    const map=g2wmSitemapObservation(workspace),reuseMap=id==='s34'&&g2wmDiagnosticResult('s22',workspace)==='passed'&&Array.isArray(map?.sitemap?.locations);
    if(reuseMap){
      const excluded=new Set((map.sitemap.excludedPublications||[]).map(p=>p.url)),known=new Map(input.pages.filter(p=>p.confirmed).map(p=>[p.url,{...p,confirmed:true}]));
      for(const p of map.sitemap.locations)if(!excluded.has(p.url)){const old=known.get(p.url)||input.pages.find(d=>d.url===p.url)||{url:p.url,name:p.url,indexable:true};known.set(p.url,{...old,confirmed:true,sources:[...(old.sources||[]),...(p.sources||[])]});}
      if(!known.has(input.url))known.set(input.url,{url:input.url,name:'Главная страница',confirmed:true,indexable:true,sources:[{type:'passport',url:input.url}]});
      const all=[...known.values()],initial=all.slice(0,40);first=await request(initial.map(p=>p.url),initial,false);usedSitemapAt=map.sitemap.checkedAt||map.checkedAt;
      first.sitemap=map.sitemap;first.discovery={pages:all.slice(0,320),total:Math.max(all.length,(map.sitemap.totalLocations||0)-excluded.size),excluded:input.excluded,sourceComplete:!map.sitemap.partial,truncated:all.length>320||Math.max(0,(map.sitemap.totalLocations||0)-excluded.size)>(map.sitemap.locations||[]).filter(p=>!excluded.has(p.url)).length};
    }else first=await request(input.urls.length?input.urls:[input.url],input.pages,true);
    const suppressed=new Set(input.excluded.filter(p=>['draft','service_template'].includes(p.reason)).map(p=>{try{const u=new URL(p.url);u.hash='';return u.href}catch{return p.url}}));
    suppressed.delete(input.url);for(const p of input.entries)if(p.sources.some(s=>s.type==='passport'))suppressed.delete(p.url);
    const known=new Map(first.discovery.pages.filter(p=>!suppressed.has(p.url)).map(p=>[p.url,p])),results=new Map(first.pages.filter(p=>known.has(p.input)).map(p=>[p.input,p]));
    const queue=[...known.values()].filter(p=>!results.has(p.url));let calls=1,requests=first.requests||0,partialReason='';
    for(let offset=0;offset<queue.length;offset+=40){
      if(calls>=8||Date.now()-started>=45000){partialReason='Достигнут безопасный лимит времени или числа пакетов.';break;}
      const batch=queue.slice(offset,offset+40);calls++;
      try{const data=await request(batch.map(p=>p.url),batch,false);for(const p of data.pages)results.set(p.input,p);requests+=data.requests||0;}
      catch(e){partialReason=e.name==='TimeoutError'?'Пакет прерван по времени.':e.message;for(const p of batch)results.set(p.url,unknown(p,partialReason));}
      if(!current())break;
    }
    for(const p of known.values())if(!results.has(p.url))results.set(p.url,unknown(p,partialReason||'URL не проверен из-за безопасного лимита.'));
    const pages=[...results.values()],total=Math.max(first.discovery.total-first.discovery.pages.filter(p=>suppressed.has(p.url)).length,pages.length,input.confirmedTotal),unknownCount=total-pages.filter(p=>p.result!=='unknown').length;
    const sourceComplete=first.discovery.sourceComplete&&!first.discovery.truncated&&!input.sourceLimit&&input.sitemaps.length<=8;
    const coverage={version:1,total,checked:total-unknownCount,available:pages.filter(p=>p.available||p.code===200).length,problems:pages.filter(p=>p.result==='failed').length,unknown:unknownCount,
      sourceComplete,complete:sourceComplete&&unknownCount===0,scope:'Подтверждённые URL проекта и прочитанных Sitemap',
      limitations:[...(first.coverage?.limitations||[]),...(input.sourceLimit?['Подтверждённый набор превышает 320 URL; проверка ограничена безопасным лимитом.']:[]),...(input.sitemaps.length>8?['Не все сохранённые Sitemap вошли в безопасный лимит.']:[]),...(partialReason?[partialReason]:[])]};
    observation={...first,settings,pages,coverage,partial:!coverage.complete,partialReason,completedAt:new Date().toISOString(),durationMs:Date.now()-started,requests,
      discovery:{...first.discovery,excluded:[...new Map([...input.excluded,...(first.discovery.excluded||[])].map(p=>[JSON.stringify([p.url,p.group,p.id,p.reason]),p])).values()]},limits:{...first.limits,maxBatches:8,browserDeadlineMs:60000}};
    observation.sitemap = g2wmSitemapFromPages(first.sitemap, pages, input);
    if (reuseMap) observation.sitemap.comparedAt = usedSitemapAt;
    observation.result=pages.some(p=>p.result==='failed')?'failed':coverage.complete&&observation.sitemap.result==='passed'?'passed':'unknown';
  }catch(e){
    const pages=input.pages.filter(p=>p.confirmed).filter((p,i,a)=>a.findIndex(v=>v.url===p.url)===i).map(p=>unknown(p,e.name==='TimeoutError'?'Время проверки истекло.':e.message));
    const oldMap=g2wmSitemapObservation(workspace),sitemap=oldMap?.target===input.url&&oldMap.settings===settings?{...oldMap.sitemap,checkedAt:oldMap.sitemap.checkedAt||oldMap.checkedAt}:{result:'unknown',files:[],missing:[],checkedAt:''};
    observation={version:1,policy:G2WM_PAGE_POLICY,projectId:String(projectId),target:input.url,settings,checkedAt:new Date().toISOString(),durationMs:Date.now()-started,pages,robots:[],sitemap,result:'unknown',partial:true,
      coverage:{version:1,total:pages.length,checked:0,available:0,problems:0,unknown:pages.length,complete:false,sourceComplete:false,limitations:['Список публикаций не удалось полностью получить.']},discovery:{excluded:input.excluded},note:e.message};
  }
  try{
    if(!current())return;
    const comparison=g2wmDiagnosticComparison(observation,previousObservation,['s21','s34'].flatMap(key=>[...(g2wmReviews(workspace)[key]?.history||[]),g2wmReviews(workspace)[key]].filter(Boolean)));
    if(comparison)observation.comparison=comparison;
    observation.pageCheckedAt=observation.checkedAt;if(observation.sitemap.checkedAt===undefined)observation.sitemap.checkedAt=usedSitemapAt||observation.checkedAt;
    g2wmCommitTechnical(id,observation,false,workspace);
  }finally{if(g2wmDiagnosticPending===job)g2wmDiagnosticPending=null;if(state===workspace&&activeProjectId===projectId)g2wRefresh({changedCardId:'webmaster'});}
}

function g2wmSetupApiCurrent(workspace = state) {
  const observation = g2wmReviews(workspace).s12?.setupApiV1;
  const age = Date.now() - Date.parse(observation?.checkedAt);
  return observation?.projectId === String(workspace.project?.id || '') &&
    observation.target === g2AutoSiteTarget(workspace) && age >= 0 && age < 86400000 ? observation : null;
}

function g2wmSetupApiStatus(id, workspace) {
  if (!['s11', 's12', 's22', 's34'].includes(id)) return '';
  const observation = g2wmSetupApiCurrent(workspace);
  if (!observation) return '';
  if (['s22', 's34'].includes(id)) {
    const sitemapIssue = g2wmSetupSitemapIssue(observation);
    return sitemapIssue ? id === 's22' && sitemapIssue === 'errors' ? 'problem' : 'needs_check' : '';
  }
  if (observation.status === 'connected' || id === 's11' && observation.error === 'host_not_verified')
    return id === 's11' && !/^https:\/\//i.test(g2wmMainAddress(workspace)) ? 'needs_check' : 'ready';
  return ['host_not_found', 'host_not_verified', 'permission_missing'].includes(observation.error) ? 'problem' : '';
}

function g2wmSetupSitemapIssue(observation = g2wmSetupApiCurrent()) {
  const { diagnostics, sitemaps } = observation?.reports || {};
  if (diagnostics?.issues?.some(issue => issue.code === 'ERRORS_IN_SITEMAPS') ||
      sitemaps?.files?.some(file => file.errors > 0)) return 'errors';
  return diagnostics?.issues?.some(issue => issue.code === 'NO_SITEMAPS') ? 'undiscovered' : '';
}

function g2wmSaveSetupApi(observation, workspace) {
  if (!g2wmDiagnosticSaveReview('s12', { setupApiV1: observation }, workspace)) return;
  guruGateReadinessCache.delete('gate-2');
  g2wSave();
  nowGuideMarkWorkspaceChanged();
}

function g2wmClearSetupApi(workspace) {
  if (g2wmReviews(workspace).s12?.setupApiV1) g2wmSaveSetupApi(null, workspace);
}

async function g2wmSetupAuditRun() {
  const workspace = state, projectId = String(activeProjectId), ui = g2wmOauthUi(workspace);
  const { target } = ui;
  if (!target || projectId !== String(workspace.project?.id || '') || ui.setupAuditRunning ||
      ui.pending || g2wmDiagnosticPending || g2wmTildaGuidePending ||
      !g2wCanEdit(g2wDef('webmaster'), '') || g2wmStatus(workspace) === 'not_needed') return;
  const settings = g2wmDiagnosticSettings(workspace);
  const current = () => state === workspace && String(activeProjectId) === projectId &&
    target === g2AutoSiteTarget(workspace) && settings === g2wmDiagnosticSettings(workspace) &&
    g2ServiceBlockApplicability(G2WM_CONFIG, '', workspace) !== 'not_needed';
  ui.setupAuditRunning = true;
  try {
    // Separate read paths. An unavailable account doesn't prevent the public scan.
    const [api] = await Promise.all([
      g2wmOauthAction('check', { setupAudit: true }),
      g2wmDiagnosticRun('s21', { force: true }),
    ]);
    if (!current()) return;
    if (g2wmSitemapObservation(workspace)?.sitemap?.issues?.some(issue => issue.code === 'candidates_unchecked')) {
      // The public crawl starts from known publications. Confirm remaining
      // project URLs in the dedicated bounded check before reporting coverage.
      const pause = Math.max(0, 1500 - (Date.now() - Date.parse(g2wmPageObservation(workspace)?.completedAt)));
      if (pause) await new Promise(resolve => setTimeout(resolve, pause));
      if (current()) await g2wmSitemapRun();
    } else if (g2wmDiagnosticCurrent(workspace, undefined, 's22')) {
      g2wmCommitTechnical('s22', g2wmSitemapObservation(workspace), true, workspace);
    }
    if (!current()) return;
    if (g2wmDiagnosticCurrent(workspace, undefined, 's34'))
      g2wmCommitTechnical('s34', g2wmPageObservation(workspace), true, workspace);
    if (api) g2wmSaveSetupApi({
      projectId, target, checkedAt: api.checkedAt || new Date().toISOString(),
      status: api.status || 'unavailable', error: api.error || '',
      connectionId: api.connectionId || '', reports: api.setupAudit || null,
    }, workspace);
  } finally {
    ui.setupAuditRunning = false;
    if (state === workspace && String(activeProjectId) === projectId) g2wmRefreshApiView();
  }
}

function g2wmStepStatus(id, workspace = state) {
  if (g2ServiceBlockApplicability(G2WM_CONFIG, "", workspace) === "not_needed") return "not_needed";
  if (!["s11", "s12", "s21", "s22", "s31", "s32", "s33", "s34"].includes(id)) return "not_started";
  const local = g2wmAutomaticStepStatus(id, workspace);
  const automatic = local === 'problem' ? local : g2wmSetupApiStatus(id, workspace) || local;
  if (automatic) return automatic;
  if (id === "s32") g2wmPriorityHydrate(workspace);
  if (id === "s33") g2wmVisibilityHydrate(workspace);
  if (id === "s34") g2wmLaunchHydrate(workspace);
  const review = g2wmReviews(workspace)[id];
  if (["s31", "s32", "s33"].includes(id)) {
    // Current official data decide the step unless the user kept a valid manual passed/failed result.
    const manual = review?.result && review.result !== "stale" && review.fingerprint === g2wmFingerprint(id, workspace) ? review.result : "";
    const auto = g2wmApiAutoStatus(id, workspace);
    if (auto && !["passed", "failed"].includes(manual)) return auto;
  }
  if (review?.result === "stale" || review?.result && review.fingerprint !== g2wmFingerprint(id, workspace)) return "recheck";
  if (review?.result === "failed") return "problem";
  if (review?.result === "pending") return "needs_check";
  if (review?.result === "passed") {
    if (id === "s11" && !/^https:\/\//i.test(g2wmMainAddress(workspace))) return "in_progress";
    if(review.method==='manual_observation' && ['s11','s12','s31','s32','s33'].includes(id))return g2wmManualAvailable(id,workspace)?"ready":"needs_check";
    if (id === "s21") {
      const pages = g2wmIndexingPages(workspace);
      if (!pages.some(page => page.group === "fixed" && page.id === "home" && page.publicUrl) ||
          !pages.some(page => page.publicUrl && !page.anchor && !page.technical)) return "needs_check";
    }
    if (id === "s22" && (!g2wmIndexingPages(workspace).some(page => page.group === "fixed" && page.id === "home" && page.publicUrl) ||
        !g2wmSitemapData(workspace).rows.some(row => row.publicUrl))) return "needs_check";
    if (id === "s31" && !g2wmSearchCanComplete(workspace)) return "needs_check";
    if (id === "s32" && !g2wmPriorityCanComplete(workspace)) return "needs_check";
    if (id === "s33" && !g2wmVisibilityCanComplete(workspace)) return "needs_check";
    if (id === "s34" && !g2wmLaunchCanComplete(workspace)) return "needs_check";
    return "ready";
  }
  if (id === "s31" && g2wmSearchHasProgress(workspace)) return "in_progress";
  if (id === "s32" && g2wmPriorityHasProgress(workspace)) return "in_progress";
  if (id === "s33" && g2wmVisibilityHasProgress(workspace)) return "in_progress";
  if (id === "s34" && g2wmLaunchHasProgress(workspace)) return "in_progress";
  const apiProgress=g2wmApiProgress(id,workspace);if(apiProgress)return apiProgress;
  const legacy = g2wmRecord(workspace);
  if ((id === "s11" && (legacy?.steps?.open?.result === "done" || legacy?.webmasterUnifiedV1?.open?.result)) ||
      (id === "s12" && legacy?.steps?.rights?.result === "done"))
    return "recheck";
  return "not_started";
}
function g2wmAggregate(statuses) {
  if (statuses.every(status => status === "not_needed")) return "not_needed";
  if (statuses.includes("problem")) return "problem";
  if (statuses.every(status => status === "ready")) return "ready";
  if (statuses.some(status => ["ready", "in_progress", "needs_check", "recheck"].includes(status))) return "in_progress";
  return "not_started";
}
function g2wmStatus(workspace = state) {
  return g2wmAggregate(G2WM_READINESS_STEPS.map(step => g2wmStepStatus(step.id, workspace)));
}
function g2wmLabel(status) {
  return { ready: "Готово", in_progress: "В работе", not_started: "Не начато",
    problem: "Проблема", not_needed: "Не требуется", recheck: "Требует повторной проверки",
    needs_check: "Требует проверки" }[status] || "Не начато";
}
const g2wmTotalWord = count => count === 1 ? "шага" : "шагов";
function g2wmMarkerState(marker, step, status) {
  const ready = status === "ready";
  marker.dataset.g2wmReview = ready ? "reset" : "passed";
  marker.disabled = status === "not_needed";
  marker.setAttribute("aria-pressed", String(ready));
  marker.setAttribute("aria-label", `Шаг ${step.number}: ${step.title}. ${g2wmLabel(status)}. ${ready ? "Снять подтверждение" : "Подтвердить сверку"}`);
  marker.textContent = ready ? "✓" : status === "problem" ? "!" : "";
}
function g2wmStepHtml(step) {
  return g2wmDiagnosticStepHtml(step);
}
function g2wmLegacyStepHtml(step) {
  const status = g2wmStepStatus(step.id);
  const marker = document.createElement("button");
  marker.type = "button";
  marker.className = "g2mu-step-marker g2wm-step-marker";
  marker.dataset.g2wmMarker = step.id;
  g2wmMarkerState(marker, step, status);
  if (step.id === "s31" && status !== "ready" && !g2wmSearchCanComplete() ||
      step.id === "s32" && status !== "ready" && !g2wmPriorityCanComplete() ||
      step.id === "s33" && status !== "ready" && !g2wmVisibilityCanComplete() ||
      step.id === "s34" && status !== "ready" && !g2wmLaunchCanComplete()) marker.disabled = true;
  const source = step.id === "s11"
    ? `<div class="g2mu-fields"><div class="g2mu-source"><span>Основной адрес · из ${guruGateLabel("gate-0")}</span><strong>${escapeHtml(g2wmMainAddress() || "Не указан")}</strong></div></div>` : "";
  const markdown = { s11: G2WM_MAIN_ADDRESS_MARKDOWN, s12: G2WM_RIGHTS_MARKDOWN }[step.id];
  const copyClass = step.id === "s11" ? "g2wm-main-address-copy" : "g2wm-rights-copy";
  const guide = step.id === "s21" ? g2wmIndexingGuideHtml()
    : step.id === "s22" ? g2wmSitemapGuideHtml()
    : step.id === "s31" ? g2wmSearchGuideHtml()
    : step.id === "s32" ? g2wmPriorityGuideHtml()
    : step.id === "s33" ? g2wmVisibilityGuideHtml()
    : step.id === "s34" ? g2wmLaunchGuideHtml() : g2muVerbatimMarkdownHtml(markdown, copyClass, true);
  const passedDisabled = status === "not_needed" || step.id === "s31" && !g2wmSearchCanComplete() ||
    step.id === "s32" && !g2wmPriorityCanComplete() || step.id === "s33" && !g2wmVisibilityCanComplete() ||
    step.id === "s34" && !g2wmLaunchCanComplete();
  return `<article class="g2mu-step g2wm-step" data-g2wm-step="${step.id}" data-g2sb-step-id="${step.id}">
    <div class="g2mu-step-heading"><span class="g2mu-number">${step.number}</span>${marker.outerHTML}<div><h5>${escapeHtml(step.title)}</h5><p>${escapeHtml(step.what)}</p></div><span class="g2mu-step-status g2wm-step-status" data-g2wm-status="${status}">${g2wmLabel(status)}</span></div>
    ${g2wmHowToHtml(step.id, guide)}
    ${source}
    <div class="g2mu-actions"><button type="button" data-g2wm-review="passed" data-g2wm-step-id="${step.id}" ${passedDisabled ? "disabled" : ""}>Готово</button><button type="button" data-g2wm-review="pending" data-g2wm-step-id="${step.id}" ${status === "not_needed" ? "disabled" : ""}>Требует проверки</button><button type="button" data-g2wm-review="failed" data-g2wm-step-id="${step.id}" ${status === "not_needed" ? "disabled" : ""}>Проблема</button></div>
  </article>`;
}
function g2wmSectionHtml(section) {
  const statuses = section.steps.map(step => g2wmStepStatus(step.id));
  const status = g2wmAggregate(statuses);
  const ready = statuses.filter(value => value === "ready").length;
  return `<details class="g2mu-section g2wm-section" data-g2wm-section="${section.number}" data-ui-keeper-key="g2wm:v2:section:${section.number}" ${section.number === "1" && g2wmConnectionSectionOpen() ? "open" : ""}><summary><div><h4>${section.number}. ${escapeHtml(section.title)}</h4></div><span class="g2mu-section-meta"><span data-g2wm-section-progress>${ready} из ${section.steps.length} ${g2wmTotalWord(section.steps.length)}</span><span class="status-pill status-${status}" data-g2wm-section-status="${status}">${g2wmLabel(status)}</span></span></summary><div class="g2mu-section-body">${section.steps.map(g2wmStepHtml).join("")}</div></details>`;
}
function g2wmBlockHtml(base) {
  g2wmOauthScheduleStatus();
  const status = g2wmStatus();
  const steps = G2WM_READINESS_STEPS;
  const ready = steps.filter(step => g2wmStepStatus(step.id) === "ready").length;
  return `<details class="g2sb-block g2u-block g2wm-block ${status === "not_needed" ? "is-not-needed" : ""}" data-g2sb-id="company-webmaster" data-g2sb-product-id="" data-ui-keeper-key="g2sb:company::company-webmaster" open>
    <summary class="g2sb-header"><span class="g2sb-header-main"><span class="g2sb-heading"><strong id="g2sb-company-webmaster-company" class="g2sb-title">${escapeHtml(base.title)}</strong><span class="g2sb-status" data-g2sb-status data-status="${status}">${g2wmLabel(status)}</span></span><span class="g2sb-progress" data-g2sb-progress>${ready} из ${steps.length} ${g2wmTotalWord(steps.length)}</span><progress class="g2u-progress" value="${ready}" max="${steps.length}" aria-label="Готовность блока"></progress></span>${g2wmOauthHeaderHtml()}</summary>
    <div class="g2sb-body g2wm-body">${g2wmOauthPanelHtml()}${G2WM_SECTIONS.map(g2wmSectionHtml).join("")}
      <button type="button" class="btn secondary" data-g2wm-open-monitoring ${status === "not_needed" ? "hidden" : ""}>Контроль индексации и позиций в Gate 4</button></div></details>`;
}
function g2wmReplaceDiagnosticRow(row, step) {
  // Native toggle is queued: preserve its actual choice before replacing the node.
  // Otherwise the shared disclosure observer may restore the previous preference.
  if (typeof guruCapturePendingDisclosurePreferences === "function")
    guruCapturePendingDisclosurePreferences(row, ":scope > :is(.g2wm-guide, [data-g2wm-manual-help])[data-guru-disclosure-key-v512]");
  if(typeof guruSetDisclosurePreferenceV512==='function'&&typeof guruDisclosureKeyV512==='function')
    for(const detail of row.querySelectorAll('[data-g2wm-page-fix], [data-g2wm-page-fix] details, [data-g2wm-comparison-details], [data-g2wm-resolution-panel], [data-g2wm-resolution-panel] details, [data-g2wm-tilda-page-guide], [data-g2wm-tilda-page-guide] details'))
      guruSetDisclosurePreferenceV512(guruDisclosureKeyV512(detail),detail.open,{save:false});
  const opened=[...row.querySelectorAll('details[open]')].map(n=>n.hasAttribute('data-g2wm-diagnostic-details')?'[data-g2wm-diagnostic-details]':n.hasAttribute('data-g2wm-manual-help')?'[data-g2wm-manual-help]':n.hasAttribute('data-g2wm-page-success')?'[data-g2wm-page-success]':n.hasAttribute('data-g2wm-comparison-details')?'[data-g2wm-comparison-details]':n.hasAttribute('data-g2wm-page-fix')?'[data-g2wm-page-fix='+JSON.stringify(n.dataset.g2wmPageFix)+']':n.hasAttribute('data-g2wm-resolution-panel')||n.hasAttribute('data-g2wm-tilda-page-guide')||n.hasAttribute('data-g2wm-tilda-case')||n.hasAttribute('data-ui-keeper-key')?'[data-ui-keeper-key='+JSON.stringify(n.getAttribute('data-ui-keeper-key'))+']':'');
  const template=document.createElement('template');template.innerHTML=g2wmDiagnosticStepHtml(step);const replacement=template.content.firstElementChild;
  for(const selector of opened.filter(Boolean)){const n=replacement.querySelector(selector);if(n)n.open=true;}
  row.replaceWith(replacement);
}
function g2wmRefresh(block, options = {}) {
  if (!block) return;
  const actions=block.querySelector(':scope > summary [data-g2wm-oauth-header]');if(actions){const t=document.createElement('template');t.innerHTML=g2wmOauthHeaderHtml();actions.replaceWith(t.content.firstElementChild);}
  const panel=block.querySelector('[data-g2wm-oauth-panel]');if(panel){const t=document.createElement('template');t.innerHTML=g2wmOauthPanelHtml();panel.replaceWith(t.content.firstElementChild);}
  g2wmOauthScheduleStatus();
  const status = g2wmStatus();
  block.classList.toggle("is-not-needed", status === "not_needed");
  const monitoring = block.querySelector('[data-g2wm-open-monitoring]');
  if (monitoring) monitoring.hidden = status === "not_needed";
  const badge = block.querySelector(":scope > summary [data-g2sb-status]");
  if (badge) { badge.dataset.status = status; badge.textContent = g2wmLabel(status); }
  const steps = G2WM_READINESS_STEPS;
  const ready = steps.filter(step => g2wmStepStatus(step.id) === "ready").length;
  const progress = block.querySelector(":scope > summary [data-g2sb-progress]");
  if (progress) progress.textContent = `${ready} из ${steps.length} ${g2wmTotalWord(steps.length)}`;
  const bar = block.querySelector(":scope > summary progress");
  if (bar) bar.value = ready;
  for (const section of G2WM_SECTIONS) {
    const node = block.querySelector(`[data-g2wm-section="${section.number}"]`);
    const statuses = section.steps.map(step => g2wmStepStatus(step.id));
    const sectionStatus = g2wmAggregate(statuses);
    const sectionProgress = node?.querySelector("[data-g2wm-section-progress]");
    if (sectionProgress) sectionProgress.textContent = `${statuses.filter(value => value === "ready").length} из ${statuses.length} ${g2wmTotalWord(statuses.length)}`;
    const sectionBadge = node?.querySelector("[data-g2wm-section-status]");
    if (sectionBadge) { sectionBadge.dataset.g2wmSectionStatus = sectionStatus;
      sectionBadge.className = `status-pill status-${sectionStatus}`; sectionBadge.textContent = g2wmLabel(sectionStatus); }
    for (const step of section.steps) {
      const row = node?.querySelector(`[data-g2wm-step="${step.id}"]`);
      if(row?.hasAttribute('data-g2wm-diagnostic')) {
        g2wmReplaceDiagnosticRow(row, step);
        continue;
      }
      const stepStatus = g2wmStepStatus(step.id);
      const stepBadge = row?.querySelector("[data-g2wm-status]");
      if (stepBadge) { stepBadge.dataset.g2wmStatus = stepStatus; stepBadge.textContent = g2wmLabel(stepStatus); }
      const marker = row?.querySelector("[data-g2wm-marker]");
      if (marker) g2wmMarkerState(marker, step, stepStatus);
      if (step.id === "s31" && marker && stepStatus !== "ready" && !g2wmSearchCanComplete()) marker.disabled = true;
      if (step.id === "s32" && marker && stepStatus !== "ready" && !g2wmPriorityCanComplete()) marker.disabled = true;
      if (step.id === "s33" && marker && stepStatus !== "ready" && !g2wmVisibilityCanComplete()) marker.disabled = true;
      if (step.id === "s34" && marker && stepStatus !== "ready" && !g2wmLaunchCanComplete()) marker.disabled = true;
      row?.querySelectorAll("[data-g2wm-review]").forEach(button => {
        button.disabled = stepStatus === "not_needed" || button.dataset.g2wmReview === "passed" &&
          (step.id === "s31" && !g2wmSearchCanComplete() || step.id === "s32" && !g2wmPriorityCanComplete() ||
            step.id === "s33" && !g2wmVisibilityCanComplete() || step.id === "s34" && !g2wmLaunchCanComplete());
      });
      const address = row?.querySelector(".g2mu-source strong");
      if (address) address.textContent = g2wmMainAddress() || "Не указан";
      if (step.id === "s21" && !options.skipGuides) {
        const body = row?.querySelector(".g2mu-guide-body");
        if (body) body.innerHTML = g2wmIndexingGuideHtml();
      }
      if (step.id === "s22" && !options.skipGuides) {
        const body = row?.querySelector(".g2mu-guide-body");
        if (body) body.innerHTML = g2wmSitemapGuideHtml();
      }
      if (step.id === "s31" && !options.skipGuides) {
        const body = row?.querySelector(".g2mu-guide-body");
        if (body) body.innerHTML = g2wmSearchGuideHtml();
      }
      if (step.id === "s32" && !options.skipGuides) {
        const body = row?.querySelector(".g2mu-guide-body");
        if (body) body.innerHTML = g2wmPriorityGuideHtml();
      }
      if (step.id === "s33" && !options.skipGuides) {
        const body = row?.querySelector(".g2mu-guide-body");
        if (body) body.innerHTML = g2wmVisibilityGuideHtml();
      }
      if (step.id === "s34" && !options.skipGuides) {
        const body = row?.querySelector(".g2mu-guide-body");
        if (body) body.innerHTML = g2wmLaunchGuideHtml();
      }
    }
  }
}

function g2wmWithCalculationScope(callback){const previous=g2wmCalculationScope;g2wmCalculationScope={workspace:state,now:Date.now(),fingerprints:new Map()};try{return callback();}finally{g2wmCalculationScope=previous;}}
const g2wmBlockHtmlValue=g2wmBlockHtml;g2wmBlockHtml=function(){const args=arguments;return g2wmWithCalculationScope(()=>g2wmBlockHtmlValue.apply(this,args));};
const g2wmRefreshValue=g2wmRefresh;g2wmRefresh=function(){const args=arguments;return g2wmWithCalculationScope(()=>g2wmRefreshValue.apply(this,args));};
const g2wmPreviousBlockHtml = g2UnifiedBlockHtml;
g2UnifiedBlockHtml = function (config, productId = "") {
  return config?.id === "company-webmaster" ? g2wmBlockHtml(config)
    : g2wmPreviousBlockHtml.apply(this, arguments);
};
const g2wmPreviousServiceStatus = g2ServiceBlockStatus;
g2ServiceBlockStatus = function (config, productId = "", workspace = state) {
  return config?.id === "company-webmaster" ? g2wmStatus(workspace)
    : g2wmPreviousServiceStatus.apply(this, arguments);
};
const g2wmPreviousWizardStatus = g2wStatus;
g2wStatus = function (def, productId = "", workspace = state) {
  return def?.id === "webmaster" && def.scope === "company" ? g2wmStatus(workspace)
    : g2wmPreviousWizardStatus.apply(this, arguments);
};
const g2wmPreviousRefresh = g2ServiceBlockRefresh;
let g2wmSkipGuidesDuringRefresh = false;
g2ServiceBlockRefresh = function (block, config, productId) {
  return config?.id === "company-webmaster" ? g2wmRefresh(block, { skipGuides: g2wmSkipGuidesDuringRefresh })
    : g2wmPreviousRefresh.apply(this, arguments);
};

document.addEventListener("click", event => {
  const button = event.target?.closest?.('[data-g2wm-review], [data-g2wm-marker]');
  if (!button?.closest('[data-g2sb-id="company-webmaster"], [data-g2wm-monitoring]') || !g2wCanEdit(g2wDef("webmaster"),"")) return;
  const id = button.dataset.g2wmStepId || button.dataset.g2wmMarker;
  if (![...G2WM_READINESS_STEPS, ...G2WM_MONITORING_STEPS].some(step => step.id === id)) return;
  if (g2wmStepStatus(id) === "not_needed") return;
  const result = button.dataset.g2wmReview;
  const manual=button.hasAttribute("data-g2wm-manual")&&g2wmManualAvailable(id);
  if (result === "reset" && g2wmStepStatus(id) !== "ready") return;
  if (id === "s31" && result === "passed" && !manual && !g2wmSearchCanComplete()) return;
  if (id === "s32" && result === "passed" && !manual && !g2wmPriorityCanComplete()) return;
  if (id === "s33" && result === "passed" && !manual && !g2wmVisibilityCanComplete()) return;
  if (id === "s34" && result === "passed" && !g2wmLaunchCanComplete()) return;
  const reviews = g2wmReviews(state, true), previous = reviews[id] || {};
  if (previous.result) (previous.history ||= []).push({ result: previous.result,
    fingerprint: previous.fingerprint, evidence: previous.evidence, checkedAt: previous.checkedAt });
  reviews[id] = { ...previous, result: result === "reset" ? "" : result,
    fingerprint: g2wmFingerprint(id), checkedAt: new Date().toISOString(),
    ...(manual?{method:'manual_observation',evidence:{source:'self_reported',source_url:'https://webmaster.yandex.ru/',statement:'Пользователь явно подтвердил своё наблюдение в сервисе. API не подключён.',scope:g2wmDiagnosticInputs()}}:{}) };
  guruGateReadinessCache.delete("gate-2");
  g2wSave({ afterPaint: true });
  g2wmRefresh(button.closest('[data-g2sb-id="company-webmaster"]'));
  g2wmRefreshApiView();
});

document.addEventListener("change", event => {
  const checkbox = event.target?.closest?.('[data-g2sb-id="company-webmaster"] [data-g2wm-search-check]');
  if (!checkbox || g2wmStepStatus("s31") === "not_needed") return;
  const page = g2wmSearchPages().find(item => item.group === checkbox.dataset.g2wmUrlGroup && item.id === checkbox.dataset.g2wmUrlId);
  if (!page) return;
  const reviews = g2wmReviews(state, true);
  const review = reviews.s31 ||= {};
  const action = checkbox.dataset.g2wmSearchAction;
  if (!G2WM_SEARCH_ACTIONS.some(item => item.id === action)) return;
  const checks = action === "prepare" ? (review.pageChecks ||= {}) : ((review.actionChecks ||= {})[action] ||= {});
  const key = g2wmSearchPageKey(page);
  if (checkbox.checked) checks[key] = { checked: true, url: page.url, name: page.name, checkedAt: new Date().toISOString() };
  else delete checks[key];
  const progress = checkbox.closest('[data-g2wm-search-pages]')?.querySelector('[data-g2wm-search-progress]');
  if (progress) progress.textContent = `Выполнено для ${g2wmSearchCheckedCount(g2wmSearchPages(), state, action)} из ${g2wmSearchPages().length} страниц`;
  guruGateReadinessCache.delete("gate-2");
  g2wSave({ afterPaint: true });
  g2wmSkipGuidesDuringRefresh = true;
  try { g2wRefresh({ changedCardId: "webmaster" }); }
  finally { g2wmSkipGuidesDuringRefresh = false; }
});

document.addEventListener("change", event => {
  const checkbox = event.target?.closest?.('[data-g2sb-id="company-webmaster"] [data-g2wm-priority-check]');
  if (!checkbox || g2wmStepStatus("s32") === "not_needed") return;
  const action = checkbox.dataset.g2wmPriorityAction;
  if (!G2WM_PRIORITY_ACTIONS.some(item => item.id === action)) return;
  const page = g2wmPriorityPages().find(item => item.group === checkbox.dataset.g2wmUrlGroup && item.id === checkbox.dataset.g2wmUrlId);
  if (!page || action !== "prepare" && (!page.publicUrl || page.anchor)) return;
  const reviews = g2wmReviews(state, true);
  const review = reviews.s32 ||= {};
  const checks = action === "prepare" ? (review.pageChecks ||= {}) : ((review.actionChecks ||= {})[action] ||= {});
  const key = g2wmSearchPageKey(page);
  if (checkbox.checked) checks[key] = { checked: true, url: page.url, name: page.name, checkedAt: new Date().toISOString() };
  else delete checks[key];
  g2wmPrioritySaveChecks();
  const progress = checkbox.closest('[data-g2wm-priority-pages]')?.querySelector('[data-g2wm-priority-progress]');
  if (progress) progress.textContent = `Выполнено для ${g2wmPriorityCheckedCount(g2wmPriorityPages(), state, action)} из ${g2wmPriorityPages().length} страниц`;
  guruGateReadinessCache.delete("gate-2");
  g2wSave({ afterPaint: true });
  g2wmSkipGuidesDuringRefresh = true;
  try { g2wRefresh({ changedCardId: "webmaster" }); }
  finally { g2wmSkipGuidesDuringRefresh = false; }
});

document.addEventListener("change", event => {
  const checkbox = event.target?.closest?.('[data-g2sb-id="company-webmaster"] [data-g2wm-visibility-check]');
  if (!checkbox || g2wmStepStatus("s33") === "not_needed") return;
  const action = checkbox.dataset.g2wmVisibilityAction;
  if (!G2WM_VISIBILITY_ACTIONS.some(item => item.id === action)) return;
  const page = g2wmVisibilityPages().find(item => item.group === checkbox.dataset.g2wmUrlGroup && item.id === checkbox.dataset.g2wmUrlId);
  if (!page || action !== "prepare" && (!page.publicUrl || page.anchor)) return;
  const reviews = g2wmReviews(state, true);
  const review = reviews.s33 ||= {};
  const checks = action === "prepare" ? (review.pageChecks ||= {}) : ((review.actionChecks ||= {})[action] ||= {});
  const key = g2wmSearchPageKey(page);
  if (checkbox.checked) checks[key] = { checked: true, url: page.url, name: page.name, checkedAt: new Date().toISOString() };
  else delete checks[key];
  g2wmVisibilitySaveChecks();
  const progress = checkbox.closest('[data-g2wm-visibility-pages]')?.querySelector('[data-g2wm-visibility-progress]');
  if (progress) progress.textContent = `Выполнено для ${g2wmVisibilityCheckedCount(g2wmVisibilityPages(), state, action)} из ${g2wmVisibilityPages().length} страниц`;
  guruGateReadinessCache.delete("gate-2");
  g2wSave({ afterPaint: true });
  g2wmSkipGuidesDuringRefresh = true;
  try { g2wRefresh({ changedCardId: "webmaster" }); }
  finally { g2wmSkipGuidesDuringRefresh = false; }
});

document.addEventListener("change", event => {
  const checkbox = event.target?.closest?.('[data-g2sb-id="company-webmaster"] [data-g2wm-launch-check]');
  if (!checkbox || g2wmStepStatus("s34") === "not_needed") return;
  const action = checkbox.dataset.g2wmLaunchAction;
  if (!G2WM_LAUNCH_ACTIONS.some(item => item.id === action)) return;
  const pages = action === "sitemap" ? g2wmLaunchPages() : g2wmLaunchPriorityPages();
  const page = pages.find(item => item.group === checkbox.dataset.g2wmUrlGroup && item.id === checkbox.dataset.g2wmUrlId);
  if (!page) return;
  const review = g2wmReviews(state, true).s34 ||= {};
  const checks = action === "sitemap" ? (review.pageChecks ||= {}) : ((review.actionChecks ||= {})[action] ||= {});
  const key = g2wmSearchPageKey(page);
  if (checkbox.checked) checks[key] = { checked: true, url: page.url, name: page.name, checkedAt: new Date().toISOString() };
  else delete checks[key];
  g2wmLaunchSaveChecks();
  const progress = checkbox.closest('[data-g2wm-launch-pages]')?.querySelector(`[data-g2wm-launch-progress="${action}"]`);
  if (progress) progress.textContent = action === "decide" || action === "submit"
    ? `${g2wmLaunchCheckedCount(pages, state, action)} из ${pages.length} страниц`
    : `Выполнено для ${g2wmLaunchCheckedCount(pages, state, action)} из ${pages.length} страниц`;
  guruGateReadinessCache.delete("gate-2");
  g2wSave({ afterPaint: true });
  g2wmSkipGuidesDuringRefresh = true;
  try { g2wRefresh({ changedCardId: "webmaster" }); }
  finally { g2wmSkipGuidesDuringRefresh = false; }
});

document.addEventListener("toggle", event => {
  const section = event.target;
  if (!(section instanceof HTMLDetailsElement) || !section.matches('[data-g2sb-id="company-webmaster"] [data-g2wm-section="1"]') ||
      !section.isConnected || !state || !activeProjectId) return;
  const value = section.open ? "1" : "0";
  let saved = null;
  try { saved = localStorage.getItem(G2WM_CONNECTION_STORAGE_PREFIX + activeProjectId); }
  catch (_) {}
  if (state.ui?.[G2WM_CONNECTION_OPEN_FIELD] === section.open && saved === value) return;
  state.ui ||= {};
  state.ui[G2WM_CONNECTION_OPEN_FIELD] = section.open;
  try { localStorage.setItem(G2WM_CONNECTION_STORAGE_PREFIX + activeProjectId, value); }
  catch (_) {}
  guruScheduleUiPreferenceSave();
}, true);

document.addEventListener('toggle',g2wmTildaGuideEvent,true);
document.addEventListener('click',g2wmTildaGuideEvent);
document.addEventListener('click',g2wmPageDecisionClick);
document.addEventListener('click',event=>{
  const button=event.target.closest?.('[data-g2wm-monitoring] [data-g2wm-recrawl]');
  if(!button||button.disabled||!button.isConnected)return;
  event.preventDefault();void g2wmRecrawlRun(button.dataset.g2wmRecrawl);
});
document.addEventListener('click',event=>{
  const button=event.target.closest?.('[data-g2wm-diagnose]');
  if(!button?.closest('[data-g2sb-id="company-webmaster"], [data-g2wm-monitoring]')||button.disabled)return;
  event.preventDefault();
  void g2wmStepRun(button.dataset.g2wmDiagnose||button.closest('[data-g2wm-step]')?.dataset.g2wmStep||'s21',button.hasAttribute('data-g2wm-force'));
});
document.addEventListener('click',event=>{
  if(event.target.closest?.('[data-g2wm-monitoring] [data-g2wm-open-setup]'))
    nowGuideOpen({id:'company-webmaster',kind:'service',gateId:'gate-2',productId:''});
});
const g2wmDiagnosticPreviousExport=guruExportRuntimeModelV223;
guruExportRuntimeModelV223=function(gateId){const model=g2wmDiagnosticPreviousExport.apply(this,arguments);if(gateId!=='gate-2'||!model?.units)return model;return {...model,units:model.units.map(u=>u.unitId==='g2sb-company-webmaster'?{...u,details:{...u.details,reviews:g2wmReviews()}}:u)};};

document.addEventListener('click',g2wmOauthClick);
document.addEventListener('input',event=>{if(event.target.matches?.('[data-g2wm-oauth-client-id]')){event.target.setCustomValidity('');g2wmOauthUi().draft=event.target.value;}});

window.addEventListener('focus',()=>{if(state){const ui=g2wmOauthUi();if(!g2wmOauthMounted(state,ui))return;if(ui.awaitingAuthorization&&!ui.pending)void g2wmOauthAction('status');}});

document.addEventListener('auxclick',event=>{if(event.button===1&&event.target.closest?.('[data-g2sb-id="company-webmaster"] [data-g2wm-oauth-launch]'))g2wmOauthClick(event);});

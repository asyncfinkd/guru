import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
const browserRun=process.env.GURU_VISUAL_SYSTEM_BROWSER==='1';
const baseline=process.env.GURU_VISUAL_BASELINE==='1';
const browserPort=process.env.GURU_CHROME_DEBUG_PORT||'39580';
const appUrl=process.env.GURU_APP_URL||'http://localhost:36880/';
const wait=ms=>new Promise(resolve=>setTimeout(resolve,ms));
const artifact=process.env.GURU_VISUAL_ARTIFACT_DIR||'';
const css=fs.readFileSync('interface-color-policy.css','utf8');
function luminance(hex){const rgb=hex.match(/[a-f0-9]{2}/gi).map(s=>parseInt(s,16)/255).map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4);return rgb[0]*.2126+rgb[1]*.7152+rgb[2]*.0722;}
function contrast(a,b){const x=luminance(a),y=luminance(b);return (Math.max(x,y)+.05)/(Math.min(x,y)+.05);}
if(!baseline){
  assert(css.includes('GURU shared visual hierarchy'));
  const html = fs.readFileSync('index.html', 'utf8');
  assert.equal([...html.matchAll(/rel="stylesheet" href="([^"?]+)/g)].at(-1)[1], 'interface-color-policy.css');
  assert(!fs.readFileSync('styles.css', 'utf8').includes('GURU shared visual hierarchy'), 'one source of layout rules');
  for (const file of ['index.html', 'app.js', 'styles.css', 'gate2-setup-wizard.css',
    'now-guide.js', 'gate0-marketing-source-links.js', 'gate1-webmaster-qa.js']) {
    assert.doesNotMatch(fs.readFileSync(file, 'utf8'),
      /(?:searchInput|els\.statusFilter|id="statusFilter"|#statusFilter|search-wrap|view-lock|guruCardControls|g5EnsureResetToolbarButton)/,
      file + ' still references retired toolbar controls');
  }
  for (const file of ['app.js', 'gate5-optimization.js', 'gate5-optimization.css', 'interface-color-policy.css']) {
    assert.doesNotMatch(fs.readFileSync(file, 'utf8'),
      /(?:g5-eval-native|data-g5-eval-decisions|g5ResetAllData|data-g5-reset-all|Общие фильтры, история и дополнительные настройки|Решения по рекомендациям)/,
      file + ' still contains the retired Gate 4 structure');
  }
  const token=name=>[...css.matchAll(new RegExp('--'+name+':\\s*([^;]+);','g'))].at(-1)?.[1].trim();
  for(const name of ['ui-title-gate','ui-title-parent','ui-title-child','ui-title-item','ui-description','ui-content'])assert(token(name),name);
  assert(contrast('#756c61','#f4f1ec')>=4.5);
  assert(contrast('#1f1b16','#ffffff')>=4.5);
  assert(!css.slice(css.indexOf('/* GURU shared visual hierarchy')).includes('display: none'));
  console.log('PASS shared hierarchy tokens, original palette contrast and no hidden tools');
}
if(!browserRun&&!baseline)process.exit(0);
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
      if (message.method === "Page.javascriptDialogOpening") {
        console.error("UNEXPECTED SYNTHETIC DIALOG", message.params.type, message.params.message);
        this.call("Page.handleJavaScriptDialog", { accept: false }).catch(() => {});
      }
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
  throw new Error(`Timeout: ${expression}; diagnostics ` + JSON.stringify(await evaluate(`({gate:typeof activeGateId==='undefined'?'':activeGateId,view:typeof activeView==='undefined'?'':activeView,errors:window.smokeErrors,body:document.body.innerText.slice(-900)})`)));
};

async function press(key) {
  const code = key === " " ? "Space" : key;
  const windowsVirtualKeyCode = key === " " ? 32 : key === "Tab" ? 9 : 13;
  await page.call("Input.dispatchKeyEvent", { type: key === "Enter" ? "keyDown" : "rawKeyDown", key, code, windowsVirtualKeyCode,
    nativeVirtualKeyCode: key === "Enter" ? 36 : key === "Tab" ? 48 : 49, ...(key === "Enter" ? { text: "\r" } : {}) });
  await page.call("Input.dispatchKeyEvent", { type: "keyUp", key, code, windowsVirtualKeyCode, nativeVirtualKeyCode: key === "Enter" ? 36 : key === "Tab" ? 48 : 49 });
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
function shotName(width,gate,scope){return `${width}-${gate}-${scope}.png`;}
async function screenshot(width,gate,scope,selector){
  if(!artifact)return;
  await wait(320);
  if(selector)await evaluate(`document.querySelector(${JSON.stringify(selector)})?.scrollIntoView({block:'start',behavior:'instant'});true`);
  await wait(80);
  const image=await page.call('Page.captureScreenshot',{format:'png',captureBeyondViewport:false});
  fs.mkdirSync(artifact,{recursive:true});
  fs.writeFileSync(path.join(artifact,shotName(width,gate,scope)),Buffer.from(image.data,'base64'));
}
const gates=['gate-0','gate-1','gate-2','gate-4','gate-5','gate-3','gate-8','gate-7'];
const fixtureId='guru-visual-system-synthetic';
const inventories=[];
const problems=[];
try{
  const base=`http://127.0.0.1:${browserPort}/json`;
  const version=await(await fetch(base+'/version',{signal:AbortSignal.timeout(5000)})).json();
  browser=new Cdp(version.webSocketDebuggerUrl);await browser.ready;
  ({browserContextId}=await browser.call('Target.createBrowserContext'));
  ({targetId}=await browser.call('Target.createTarget',{url:'about:blank',browserContextId}));
  const target=(await(await fetch(base)).json()).find(row=>row.id===targetId);
  page=new Cdp(target.webSocketDebuggerUrl);await page.ready;
  await page.call('Page.enable');await page.call('Page.bringToFront');
  await page.call('Emulation.setFocusEmulationEnabled',{enabled:true});
  await page.call('Page.addScriptToEvaluateOnNewDocument',{source:`{
    window.smokeErrors=[];
    addEventListener('error',event=>smokeErrors.push(event.message));
    addEventListener('unhandledrejection',event=>smokeErrors.push(String(event.reason)));
    const nativeFetch=window.fetch.bind(window);
    window.fetch=(input,init)=>{
      const url=new URL(input?.url||input,location.href);
      if(url.origin!==location.origin)throw Error('External call blocked in synthetic visual test');
      if(url.pathname==='/api/yandex-callback'){
        const b=JSON.parse(init.body);
        if(b.action!=='status')throw Error('Unexpected OAuth action in visual test');
        return Promise.resolve(Response.json({ok:true,configured:true,projectId:b.projectId,target:b.target,
          status:'connected',authorizationStatus:'authorized',siteAccessStatus:'available',hostId:'https:layout.example:443',
          userId:1,connectionId:'layout-fixture',verifiedAt:Date.now(),clientId:'a'.repeat(32)}));
      }
      if(/^\\/(api\\/|__guru-gpt-fill)/.test(url.pathname))throw Error('External call blocked in synthetic visual test');
      return nativeFetch(input,init);
    };
  }`});
  await page.call('Page.navigate',{url:appUrl});
  await waitFor('document.readyState==="complete" && typeof createFreshWorkspace==="function" && !document.body.inert');
  await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
  await evaluate(`(()=>{
    rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();
    const meta={id:${JSON.stringify(fixtureId)},name:'Лаборатория интерфейса',lifecycleStatus:'active',createdAt:'2026-01-01T10:00:00Z'};
    projects=[meta];activeProjectId=meta.id;state=createFreshWorkspace(meta);
    state.project.name=meta.name;state.project.timeZone='Europe/Moscow';
    megaPlatformSetUrl('fixed','home','https://layout.example/',state);
    state.project.catalogItemsV189=[{id:'visual-p0',name:'Керамическая кружка',continuum:'pure_product'},{id:'visual-p1',name:'Настройка интернет-магазина',continuum:'pure_service'}];
    state.project.companyGoalsV360=[{id:'visual-goal',is_primary:true,goalDescription:'Увеличить продажи',goalMetric:'sales',goalTargetValue:15,goalBudget:'20000',goalDeadline:'2026-12-31'}];
    state.gate5=gate5BlankState();
    const evaluation={tool:'yandex_search',accountId:'visual-account',currency:'RUB',timeZone:'Europe/Moscow',conversionDefinition:'Заявки',conversionKind:'lead',salesDefinition:'paid_sales',confirmed:true};
    state.gate5.campaignRegistry=[{id:'visual-campaign',product_id:'visual-p0',name:'Поиск кружек',cabinetId:'1000',evaluation,implementationKeysByTool:{yandex_search:'visual-p0::search'}}];
    state.gate5.periodSnapshots=[{id:'visual-fact',campaignId:'visual-campaign',importId:'visual-import',reportType:'perf',periodStart:'2026-11-01',periodEnd:'2026-11-07',createdAt:'2026-11-08',clicks:80,conversions:4,spend:1000,evaluation}];
    state.gate5.links=[{id:'visual-finance',campaignId:'visual-campaign',periodStart:'2026-11-01',periodEnd:'2026-11-07',createdAt:'2026-11-08',actualRevenue:6000,orders:3,margin:50,evaluation}];
    state.gate5.goals=[{id:'visual-product-goal',product_id:'visual-p0',description:'Продажи кружки',metric:'sales',targetValue:5,createdAt:'2026-01-01'}];
    state.gate5.yandexDirect.imports=[{id:'visual-import',fileName:'synthetic.csv',status:'Импортирован',importedAt:'2026-11-08'}];
    state.gate4Production.campaigns['visual-p0::search']={product_id:'visual-p0',tool:'yandex_search',campaignName:'Поиск кружек',budget:1000,periodStart:'2026-11-01',periodEnd:'2026-11-07',currency:'RUB',timeZone:'Europe/Moscow',conversionDefinition:'Заявки'};
    state.gate8Forecast.byProduct['visual-p0']={history:[{id:'visual-forecast',product_id:'visual-p0',campaignId:'visual-campaign',metric:'sales',value:4,createdAt:'2026-10-22',forecastPeriod:{start:'2026-11-01',end:'2026-11-07'},currency:'RUB',timeZone:'Europe/Moscow',metricDefinition:'Заявки',tool:'yandex_search'}]};
    state.gate7Journal={tasks:[{id:'visual-task',task:'Проверить результаты кампании',status:'not_started',sectionId:'new',createdAt:'2026-11-01',product_id:'visual-p0'}],ui:{openSections:{new:true}}};
    const today=g6CalendarClock().day;
    (state.gate6Calendar ||= {}).entries=[{id:'visual-event-company',title:'Проверка компании',date:today,productIds:[],type:'review',status:'planned',repeat:'none',history:[]},{id:'visual-event-product',title:'Проверка продукта',date:today,productIds:['visual-p0'],type:'review',status:'working',tool:'yandex_search',repeat:'none',history:[]}];
    const ui=guruV194Ui(state);ui.selectedProductId='visual-p0';ui.selectedCategoryId='__uncategorized__';guruV194PersistProductSelectionV1(state);
    saveProjects();els.launcher.hidden=true;els.appShell.hidden=false;activeView='project';renderProject();return true;
  })()`);
  for(const width of [1280,420]){
    await page.call('Emulation.setDeviceMetricsOverride',{width,height:900,deviceScaleFactor:1,mobile:false});
    for(const gate of ['passport',...gates]){
      if(gate==='passport')await evaluate('guruNavigateToProject();true');
      else await evaluate(`guruNavigateToGate(${JSON.stringify(gate)});true`);
      await waitFor(gate==='passport'?'activeView==="project" && document.querySelector(".guru-passport")':`activeGateId===${JSON.stringify(gate)} && guruRenderedGateId===${JSON.stringify(gate)}`);
      await wait(60);
      if (gate === 'gate-5' && !baseline) {
        const finance = await evaluate(`(() => {
          const header = els.contentArea.querySelector('[data-gate5-open="finance"]');
          const title = header?.querySelector('.gate5-block-title');
          for (let parent = header?.parentElement?.parentElement; parent; parent = parent.parentElement) {
            if (parent.matches('details')) parent.open = true;
          }
          return title && {font: getComputedStyle(title).fontSize, visible: !!title.getClientRects().length};
        })()`);
        assert.deepEqual(finance, {font: '16px', visible: true}, gate + ' finance heading');
      }
      const inventory=await evaluate(`(()=>{
        const root=els.contentArea;
        const visible=n=>n.getBoundingClientRect().height>0;
        const text=root.textContent;
        const titles=[...root.querySelectorAll('.gate0-section-heading-title,.g2sb-title,.g2vk-service-heading>strong,.gate0-card-title,.g1-section-title,.g1-card-title')].slice(0,10).map(n=>[n.className,n.textContent.trim().slice(0,45),getComputedStyle(n).fontSize,getComputedStyle(n).fontWeight]);
        return {gate:${JSON.stringify(gate)},width:${width},overflow:document.documentElement.scrollWidth-innerWidth,title:getComputedStyle(els.pageTitle).fontSize,company:/Компания|Сведения о компании/.test(text),product:/Продукт|продукт|товар/i.test(text),titles,controls:[...root.querySelectorAll('button,input,select,textarea,a')].filter(visible).length,details:root.querySelectorAll('details').length};
      })()`);
      const hierarchy=await evaluate(`(()=>{
        const root=els.contentArea;
        const shown=n=>n.getBoundingClientRect().height>0 && n.textContent.trim();
        const roles=[
          ['parent','.gate0-section-heading-title,.gate0-card-title,.g2sb-title,.g1-section-title,.guru-passport-fields>h2,.g6-calendar-stack>h3',20],
          ['child','.g1-card-title,.guru-strategic-step-title-v529',16],
          ['item','.g2u-title strong,.g1-field>span,.guru-strategic-row-copy-v286>strong',14.5],
          ['description','.g2u-purpose,.gate0-section-heading-desc,.g4five-note-v523,.guru-strategic-source-v286,.g2mu-step-heading p',13.5],
          ['service-step','.g2mu-step-heading h5,.g2mu-step-heading h6',14.5],
        ];
        const rows=roles.flatMap(([role,selector,size])=>[...root.querySelectorAll(selector)].filter(shown).map(n=>({role,size,actual:parseFloat(getComputedStyle(n).fontSize),weight:getComputedStyle(n).fontWeight,text:n.textContent.trim().slice(0,40)})));
        const rgba=s=>{const a=s.match(/[\\d.]+/g)?.map(Number)||[255,255,255];return [a[0],a[1],a[2],a[3]??1]};
        const over=(a,b)=>a.slice(0,3).map((v,i)=>v*a[3]+b[i]*(1-a[3]));
        const lum=a=>a.map(v=>v/255).map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4).reduce((sum,v,i)=>sum+v*[.2126,.7152,.0722][i],0);
        const ratios=[...root.querySelectorAll('.g2u-purpose,.gate0-section-heading-desc,.g4five-note-v523,.guru-strategic-source-v286,.g2sb-status,.status-pill,.gate7-status')].filter(shown).map(n=>{
          let bg=[255,255,255];const chain=[];for(let a=n;a;a=a.parentElement)chain.unshift(a);
          for(const a of chain)bg=over(rgba(getComputedStyle(a).backgroundColor),bg);
          const ink=over(rgba(getComputedStyle(n).color),bg),x=lum(ink),y=lum(bg);
          return {ratio:(Math.max(x,y)+.05)/(Math.min(x,y)+.05),text:n.textContent.trim().slice(0,50),color:getComputedStyle(n).color};
        });
        const clipped=[...root.querySelectorAll('.g2sb-header,.g2vk-service-header,.g1-card-header,.gate0-card-head')].filter(n=>n.getBoundingClientRect().height>0 && n.clientWidth && n.scrollWidth>n.clientWidth+2).map(n=>({class:n.className,client:n.clientWidth,scroll:n.scrollWidth,text:n.textContent.trim().slice(0,80)}));
        return {rows,ratios,clipped};
      })()`);
      inventory.hierarchy=hierarchy;
      if(!baseline){
        for(const row of hierarchy.rows)if(row.actual!==row.size)problems.push({gate,width,type:'hierarchy',...row});
        for(const row of hierarchy.ratios)if(!Number.isFinite(row.ratio)||row.ratio<4.5)problems.push({gate,width,type:'contrast',...row});
        for(const row of hierarchy.clipped)problems.push({gate,width,type:'clipped',...row});
      }
      inventories.push(inventory);
      assert(inventory.company&&inventory.product,`${gate}: missing company/product ${JSON.stringify(inventory)}`);
      if(!baseline){assert(inventory.overflow<=1,`${gate} ${width}: horizontal overflow ${inventory.overflow}`);assert.equal(inventory.title,'28px',`${gate}: section title`);}
      if (gate !== 'passport') {
        const layout = await evaluate(`(() => {
          const root = els.contentArea;
          const rendered = n => !!n.getClientRects().length;
          const box = n => n.getBoundingClientRect();
          const name = n => n.textContent.replace(/\\s+/g, ' ').trim();
          const exportButtons = [...document.querySelectorAll('#workspaceToolbar [data-debug-export-gate],#workspaceToolbar [data-export-project-content]')].filter(rendered);
          const toolbar = [...els.workspaceToolbar.children].map(element => ({
            action: element.matches('[data-debug-export-gate]') ? 'gateExport'
              : element.matches('[data-export-project-content]') ? 'projectExport'
              : element.matches('[data-guru-ai]') ? 'ai' : name(element),
            height: box(element).height
          }));
          const scopes = [...root.querySelectorAll('[data-gate0-section-heading]')].map(header => {
            const toggle = header.querySelector('button');
            const title = toggle.querySelector('.gate0-section-heading-title');
            const arrow = toggle.querySelector('.gate0-section-toggle-icon');
            return {key: header.dataset.gate0SectionHeading, title: name(title), height: box(toggle).height,
              scale: getComputedStyle(title).fontSize, expanded: toggle.hasAttribute('aria-expanded'),
              left: box(toggle).left - box(root).left, right: box(toggle).right - box(arrow).right};
          });
          const badgeRows = [...root.querySelectorAll('.g2sb-heading,.g2vk-service-heading,.guru-strategic-foundation-head')]
            .filter(rendered).flatMap(row => {
              const badge = row.querySelector(':scope > :is(.g2sb-status,.status-pill,.gate7-status)');
              const label = row.firstElementChild;
              if (!badge || label === badge || !rendered(badge)) return [];
              return [{label: name(label), badge: name(badge), right: box(row).right - box(badge).right,
                overlap: box(badge).left < box(label).right - 1}];
            });
          const title = name(els.pageTitle);
          const repeated = [...root.querySelectorAll('h1,h2,[role="heading"]')].filter(rendered)
            .filter(n => name(n) === title || name(n) === title + ' · Компания').map(name);
          const calendar = root.querySelector('.guru-calendar-view [name="scope"]');
          return {scopes, badgeRows, repeated, toolbar, headingCount: els.appShell.querySelectorAll(':scope h1#pageTitle').length,
            exports: exportButtons.map(button => [button.hasAttribute('data-debug-export-gate'), box(button).height]),
            calendar: calendar ? [...calendar.options].map(n => [n.value, name(n)]) : []};
        })()`);
        inventory.layout = layout;
        if (!baseline) {
          const height = width === 420 ? 44 : 40;
          assert.equal(layout.headingCount, 1, gate);
          assert.deepEqual(layout.repeated, [], gate + ' heading repeats in workspace');
          assert.deepEqual(layout.exports.map(([scope]) => scope), [true, false], gate + ' export order');
          assert(layout.exports.every(([, size]) => size >= height), gate + ' export button height');
          assert.deepEqual(layout.toolbar.map(({ action }) => action),
            ['gateExport', 'projectExport', ...(gate === 'gate-0' && layout.toolbar.some(({ action }) => action === 'ai') ? ['ai'] : [])],
            gate + ' shared toolbar children');
          assert(layout.toolbar.every(item => item.height >= height), gate + ' shared toolbar button height');
          if (['gate-4', 'gate-5', 'gate-3'].includes(gate)) {
            const realization = inventories.find(item => item.gate === 'gate-4' && item.width === width);
            assert.deepEqual(layout.scopes.map(item => item.left), realization.layout.scopes.map(item => item.left),
              gate + ' Company/Product headers align with Gate 3');
          }
          if (gate === 'gate-6') {
            assert.deepEqual(layout.calendar.slice(1, 3), [['company', 'Компания'], ['product', 'Продукт/Услуга']]);
          } else {
            assert.deepEqual(layout.scopes.map(item => [item.key, item.title]), [['company', 'Компания'], ['product', 'Продукт/Услуга']], gate);
            assert(layout.scopes.every(item => item.expanded && item.height >= height && item.scale === '20px' &&
              item.right >= 0 && item.right < 10), gate + ' ' + JSON.stringify(layout.scopes));
          }
          for (const badge of layout.badgeRows)
            if (Math.abs(badge.right) > 2 || badge.overlap) problems.push({gate, width, type: 'status position', ...badge});
        }
      }
      // Exercise the same native markup in every loaded workspace. It is removed
      // before navigating and never serialised to project state.
      const shared = await evaluate(`(()=>{
        const probe = document.createElement('section');
        probe.innerHTML = '<header><h2>Раздел</h2><p>Пояснение к разделу</p></header>'+
          '<details><summary>Подробнее</summary></details><button type="button">Проверить</button>'+
          '<input aria-label="Ручной ввод"><a href="#preview">Открыть поле</a><div class="guru-blog-page-v1"><h2>Контент сайта</h2></div>'+
          '<div data-page-source-card="card-22"><div class="guru-hub-preview-page-v504">'+
          '<section class="guru-category-products-v510"><h2>Товары</h2></section></div></div>';
        els.contentArea.append(probe);
        const css = sel => getComputedStyle(probe.querySelector(sel));
        const box = sel => probe.querySelector(sel).getBoundingClientRect();
        const found = {title:css('header h2').fontSize,desc:css('header p').fontSize,
          action:box('button').height,radius:css('button').borderRadius,field:box('input').height,link:css('a').color,
          preview:css('.guru-blog-page-v1 h2').fontSize, category:css('.guru-category-products-v510 h2').fontSize};
        probe.remove();
        return found;
      })()`);
      if (!baseline) {
        const height = width === 420 ? 44 : 40;
        assert.equal(shared.title, '20px', gate+' native heading');
        assert.equal(shared.desc, '13.5px', gate+' native description');
        assert.equal(shared.link, 'rgb(31, 27, 22)', gate+' native link');
        assert(shared.action >= height && shared.field >= height && shared.radius === '12px', gate+' '+JSON.stringify(shared));
        assert.equal(shared.preview, width === 420 ? '24px' : '28px', gate+' published content typography');
        assert.equal(shared.category, width === 420 ? '22px' : '30px', gate+' category canvas typography');
      }
      if (gate === 'gate-2') {
        if (!baseline) {
          const drawerClearance = await evaluate(`parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop) -
            document.querySelector('#sidebarToggle').getBoundingClientRect().bottom`);
          assert(drawerClearance >= 4, 'section anchors clear the drawer toggle');
        }
        await waitFor("document.querySelector('[data-g2wm-oauth-panel]')");
        await evaluate(`(()=>{
          const panel=document.querySelector('[data-g2wm-oauth-panel]');
          for(let n=panel.parentElement;n;n=n.parentElement)if(n.matches('details'))n.open=true;
          return true;
        })()`);
        await waitFor("g2wmOauthUi().info?.status==='connected'");
        const webmaster = await evaluate(`(()=>{
          const panel=document.querySelector('[data-g2wm-oauth-panel]');
          const title=panel.querySelector('h4'),audit=panel.querySelector('[data-g2y-audit-run]');
          const action=panel.querySelector('[data-g2wm-oauth-action="check"]');
          const measure=n=>({height:n.getBoundingClientRect().height,border:getComputedStyle(n).borderTopWidth,
            align:Math.round(n.getBoundingClientRect().left-panel.getBoundingClientRect().left)});
          return {title:getComputedStyle(title).fontSize,audit:measure(audit),action:measure(action),
            facts:panel.querySelectorAll('dl dt').length,overflow:panel.scrollWidth-panel.clientWidth,
            rowAlign:Math.round(action.parentElement.getBoundingClientRect().left-panel.getBoundingClientRect().left)};
        })()`);
        console.log('Webmaster '+width+' '+JSON.stringify(webmaster));
        if (!baseline) {
          const height = width === 420 ? 44 : 40;
          assert.equal(webmaster.title,'16px');
          assert(webmaster.facts>=2 && webmaster.overflow<=1 && webmaster.audit.height>=height && webmaster.action.height>=height &&
            webmaster.audit.border==='1px' && webmaster.action.border==='1px' && webmaster.rowAlign===17, JSON.stringify(webmaster));
        }
        await screenshot(width,gate,'webmaster','[data-g2wm-oauth-panel]');
      }
      await screenshot(width,gate,'company',gate==='passport'?'.guru-passport':'#contentArea');
      const productSelector=await evaluate(`(()=>{const n=els.contentArea.querySelector('[data-gate-scope="product"],[data-gate0-section-heading="product"],.guru-passport-product');if(!n)return '';n.dataset.visualProductShot='true';return '[data-visual-product-shot="true"]'})()`);
      if(productSelector)await screenshot(width,gate,'product',productSelector);
    }
    console.log(`CHECK ${baseline?'baseline':'candidate'} Passport + Gate0–8, company/product, native controls, width ${width}`);
  }
  if(artifact)fs.writeFileSync(path.join(artifact,'inventory.txt'),JSON.stringify(inventories,null,2));
  if (!baseline) {
    assert.deepEqual(problems,[],JSON.stringify(problems.slice(0,12)));
    console.log('PASS computed hierarchy, contrast >=4.5 and unclipped headers for Passport/Gate0–8 at 1280/420px');
  }
  // Native form input, keyboard focus, navigation and durable reopen.
  if (!baseline) {
    // The synthetic workspace was seeded directly without the project-opening
    // lifecycle. Mount its gate menu before dispatching navigation buttons.
    await evaluate('renderGateNav();true');
    for (const gate of ['gate-5', 'gate-3', 'gate-0', 'gate-5', 'gate-1', 'gate-4', 'gate-5']) {
      const selector = '.gate-btn[data-gate-id="' + gate + '"]';
      await waitFor(`document.querySelector(${JSON.stringify(selector)})`);
      await evaluate(`document.querySelector(${JSON.stringify(selector)}).click();true`);
      await waitFor(`guruRenderedGateId===${JSON.stringify(gate)} && document.querySelector('[data-debug-export-gate]').dataset.gateId===${JSON.stringify(gate)}`);
      assert.equal(await evaluate("els.workspaceToolbar.querySelectorAll('[data-g5-reset-all],input,select').length"), 0, gate);
      assert.equal(await evaluate("els.workspaceToolbar.firstElementChild.nextElementSibling.hasAttribute('data-export-project-content')"), true, gate);
      assert.equal(await evaluate("els.contentArea.querySelectorAll('.g5-eval-native,[data-g5-reset-all],[data-g5-eval-decisions]').length"), 0, gate);
    }
    const evaluationLayout = await evaluate(`(() => {
      const root=els.contentArea, g5=state.gate5, fact=g5.periodSnapshots.find(row=>row.id==='visual-fact');
      const oldView=state.ui.g5EvalToolView, oldEntry=g5EvalEntry;
      const owned=g5.yandexDirect.imports.find(row=>row.id==='visual-import');
      Object.assign(owned,{evaluationKey:'owned-import',evaluation:{...fact.evaluation,scope:'product',productId:'visual-p0'}});
      const oldFact={...fact,id:'visual-fact-archived',importId:'visual-old-import'};
      g5.yandexDirect.imports.push({...owned,id:'visual-old-import',fileName:'previous-version.csv',supersededBy:owned.id,previousData:{snapshots:[oldFact]}});
      const foreign={...g5.campaignRegistry[0],id:'visual-other-campaign',cabinetId:'2000',product_id:'visual-p1'};
      const company={...g5.campaignRegistry[0],id:'visual-company-campaign',cabinetId:'3000',product_id:''};
      g5.campaignRegistry.push(foreign,company);
      for(const [owner,id,product] of [[foreign,'visual-foreign-import','visual-p1'],[company,'visual-company-import','']]){
        const evaluation={...fact.evaluation,scope:product?'product':'company',productId:product};
        g5.periodSnapshots.push({...fact,id:id+'-fact',importId:id,campaignId:owner.id,evaluation});
        g5.yandexDirect.imports.push({...owned,id,fileName:id+'.csv',evaluation});
      }
      const conflict={...owned.evaluation,productId:'visual-p1'};
      g5.yandexDirect.imports.push({...owned,id:'visual-conflicting-import',fileName:'conflicting-owner.csv',evaluation:conflict,
        supersededBy:owned.id,previousData:{snapshots:[{...fact,id:'visual-conflicting-fact',importId:'visual-conflicting-import',evaluation:conflict}]}});
      const decide=(what,id)=>({action:{what,observation_id:id},decision:'accepted',decidedAt:'2026-11-08'});
      g5.optimizationV1={reviews:{'visual-p0':{items:[decide('Сохранённое решение по прежней версии','visual-fact-archived')]},
        'visual-p1::yandex_search':{items:[decide('Сохранённое решение другого продукта','visual-foreign-import-fact')]}}};
      const before=JSON.stringify(g5);
      const inspect=(scope,tool,productId)=>{
        state.ui.g5EvalToolView={scope,tool,productId};
        renderGate();
        const active=root.querySelector('[data-g5-eval-tool="'+tool+'"][data-scope="'+scope+'"]');
        const rows=active.querySelectorAll('[data-gate5-open]');
        const edit=active.querySelector('[data-g5-yandex-file]')?.closest('.gate5-card');
        return {rows:rows.length,filter:!!active.querySelector('[data-g5-eval-registry-filters] [data-g5-filter="campaignId"]'),
          legacyImport:!!edit,batchImport:!!active.querySelector('[data-g5-direct-files]'),
          exclusive:root.querySelectorAll('[data-g5-yandex-file]').length===1,
          deletable:[...(edit?.querySelectorAll('[data-g5-delete-import]')||[])].map(btn=>btn.dataset.g5DeleteImport).sort(),
          otherFile:!!edit?.textContent.includes('visual-foreign-import.csv'),
          ownDecision:active.textContent.includes('Сохранённое решение по прежней версии'),
          otherDecision:active.textContent.includes('Сохранённое решение другого продукта')};
      };
      try {
        g5EvalEntry=g5EvalExportContext('vk_ads','company','');
        return {company:inspect('company','yandex_direct',''),product:inspect('product','yandex_search','visual-p0'),
          preserved:before===JSON.stringify(state.gate5)};
      } finally {state.ui.g5EvalToolView=oldView;g5EvalEntry=oldEntry;renderGate();}
    })()`);
    assert.deepEqual(evaluationLayout,{
      company:{rows:9,filter:true,legacyImport:true,batchImport:true,exclusive:true,deletable:['visual-company-import'],otherFile:true,ownDecision:false,otherDecision:false},
      product:{rows:9,filter:true,legacyImport:true,batchImport:false,exclusive:true,deletable:['visual-import','visual-old-import'],otherFile:false,ownDecision:true,otherDecision:false},
      preserved:true
    });
    await evaluate(`g7ReportNavigateSource({kind:'import',id:'visual-import',productId:'visual-p0'},document.createElement('button'));true`);
    await waitFor(`document.querySelector('[data-g5-eval-tool="yandex_search"][data-scope="product"] [data-g7-source-record="visual-import"]')`);
    console.log('PASS gate menu, exports, scoped imports, archived decisions and historical source navigation without Gate 4 footer');
    for (const gate of ['gate-5', 'gate-3', 'gate-7']) {
      const company = '[data-gate0-section-toggle="company"]';
      const product = '[data-gate0-section-toggle="product"]';
      await evaluate(`guruNavigateToGate(${JSON.stringify(gate)});true`);
      await waitFor(`guruRenderedGateId===${JSON.stringify(gate)}`);
      await click(company);
      await waitFor(`document.querySelector('${company}').getAttribute('aria-expanded') === 'false'`);
      assert.equal(await evaluate(`document.querySelector('${product}').getAttribute('aria-expanded')`), 'true');
      assert(await evaluate("document.querySelector('[data-gate0-section-heading=company]').nextElementSibling.classList.contains('gate0-section-content-hidden')"));
      if (gate === 'gate-7') {
        await evaluate(`g8NavigateToSourceV3({gateId:'gate-7',kind:'gate7-task-v1',taskId:'visual-task'});true`);
        await waitFor("document.querySelector('[data-g7-task=visual-task]')?.getClientRects().length");
      } else {
        await click(company);
      }
      await waitFor(`document.querySelector('${company}').getAttribute('aria-expanded') === 'true'`);
    }
    await evaluate('guruNavigateToGate("gate-6");true');
    await waitFor('guruRenderedGateId==="gate-4" && document.activeElement?.id==="g6-calendar-implementation-title"');
    assert.equal(await evaluate("document.querySelectorAll('.gate-btn[data-gate-id=gate-6]').length"),0);
    const integration=await evaluate(`(async()=>{
      const entries=state.gate6Calendar.entries.map(row=>row.id);
      const today=g6CalendarClock().day, tomorrow=g6CalendarShift(today,1);
      const product='visual-p0';
      state.gate4SmmContentV299.ideas.push({id:'company-integrated-idea',insight:'План компании',scheduledDate:today,publicationId:'company-published'});
      state.gate4SmmContentV299.publications.push({id:'company-published',sourceIdeaId:'company-integrated-idea',title:'Публикация компании',status:'published',date:today});
      const content=g4ProductSmmStoreV523(product,state).content;
      content.ideas.push({id:'product-integrated-idea',insight:'План продукта',scheduledDate:today,productId:product});
      state.gate4Production.campaigns['calendar-proof-campaign']={campaignName:'Кампания продукта',tool:'yandex_search',product,
        launchStatus:'launched',periodStart:today,periodEnd:tomorrow};
      const root=document.querySelector('[data-g6-unified]');
      const section=root.closest('[data-g6-calendar-embedded]');
      g6CalendarChangeView({scope:'all',tool:'',date:today,range:'week',quarterSelected:false});
      // Signal a saved source edit through the normal application path.
      flashSaving({skipDerivedRefresh:true,skipProductSelectorRefresh:true});
      await new Promise(resolve=>setTimeout(resolve,250));
      const rows=g6CalendarSourceEntries(state).filter(row=>row.sourcePlan&&(
        row.sourceIdeaId?.includes('integrated')||row.sourceCampaignKey==='calendar-proof-campaign'));
      const editor=root.querySelector('[data-ui-keeper-key="gate7-calendar:new"]');
      const draft=editor.querySelector('input[name=title]');
      draft.value='Черновик, не потерять';
      content.ideas.find(row=>row.id==='product-integrated-idea').scheduledDate=tomorrow;
      flashSaving({skipDerivedRefresh:true,skipProductSelectorRefresh:true});
      await new Promise(resolve=>setTimeout(resolve,250));
      return {order:section===els.contentArea.lastElementChild,instances:document.querySelectorAll('[data-g6-unified]').length,
        data:rows.map(row=>[row.title,row.status,row.productIds.length]),progress:root.querySelector('[data-g6-calendar-summary]').textContent,
        nextDay:root.g6Calendar.grid.rows.find(row=>row.sourceIdeaId==='product-integrated-idea').date===tomorrow,
        sameRoot:root===document.querySelector('[data-g6-unified]'),draft:draft.value,
        savedSame:JSON.stringify(entries)===JSON.stringify(state.gate6Calendar.entries.map(row=>row.id))};
    })()`);
    assert.deepEqual(integration.data,[['Кампания продукта','working',1],['Публикация компании','done',0],['План продукта','planned',1]]);
    assert.match(integration.progress,/выполнен 1 из 3/);
    assert.deepEqual({...integration,data:undefined,progress:undefined},{order:true,instances:1,data:undefined,progress:undefined,nextDay:true,
      sameRoot:true,draft:'Черновик, не потерять',savedSame:true});
    const contentEdges=await evaluate(`(()=>{const day=g6CalendarClock().day;
      const rows=g6CalendarContentEntries({ideas:[
        {id:'stale',publicationId:'linked',insight:'Не скрывать старую идею',scheduledDate:day},
        {id:'verified',insight:'Подтверждённая идея',scheduledDate:day}],
        publications:[
          {id:'linked',sourceIdeaId:'verified',title:'Публикация без фактической даты',status:'published',platformIds:['vk']},
          {id:'separate',title:'Публикация Telegram',status:'published',date:day,platforms:['Telegram']}]},'',day);
      return rows.map(row=>[row.sourceIdeaId||'',row.title,row.status,row.toolIds]);})()`);
    assert.deepEqual(contentEdges,[
      ['stale','Не скрывать старую идею','planned',[]],
      ['verified','Публикация без фактической даты','planned',['vk_content']],
      ['','Публикация Telegram','done',['telegram_content']]
    ]);
    await evaluate('guruPersistStateFast({durable:true})');
    await evaluate(`(()=>{const root=document.querySelector('[data-g6-unified]');
      const form=root.querySelector('[data-ui-keeper-key="gate7-calendar:new"] form');
      form.elements.title.value='Проверка сохранения календаря в Реализации';
      form.elements.type.value='content';
      form.requestSubmit();
      return true;})()`);
    await waitFor('g6CalendarEntries().some(row=>row.title==="Проверка сохранения календаря в Реализации") && !g6CalendarPending.has(state)');
    const manualCalendarId=await evaluate('g6CalendarEntries().find(row=>row.title==="Проверка сохранения календаря в Реализации").id');
    await evaluate('guruNavigateToGate("gate-2");true');
    await waitFor('guruRenderedGateId==="gate-2"');
    await evaluate(`(()=>{const event=g6CalendarEntries().find(row=>row.id===${JSON.stringify(manualCalendarId)});
      nowGuideOpen({kind:'calendar',gateId:'gate-6',id:event.id+'@'+event.date,eventId:event.id,date:event.date,scope:'company',productId:'',title:event.title});
      return true;})()`);
    await waitFor(`activeGateId==="gate-4"&&[...document.querySelectorAll('[data-g6-calendar-event][open]')].some(row=>row.dataset.g6CalendarEvent===${JSON.stringify(manualCalendarId)})`);
    console.log('PASS moved calendar: one host after the implementation, legacy route, live content/campaign synchronization, actual progress, intact manual data and draft');
    for (const scope of ['company', 'product', 'all']) {
      const selection = await evaluate(`(() => {
        const control = document.querySelector('.guru-calendar-view [name="scope"]');
        control.value = ${JSON.stringify(scope)};
        control.dispatchEvent(new Event('change', { bubbles: true }));
        const workspaceCalendar = document.querySelector('[data-g6-unified]');
        return {scope: workspaceCalendar.g6Calendar.view.scope || 'all',
          originalControl: control === workspaceCalendar.querySelector('[name="scope"]'),
          product: !workspaceCalendar.querySelector('[data-g6-product-filter]').hidden};
      })()`);
      assert.deepEqual(selection, { scope, originalControl: true, product: scope === 'product' });
    }
    console.log('PASS independent Company/Product scope toggles and native calendar filters');
    await evaluate('guruNavigateToGate("gate-2");true');
    await waitFor('guruRenderedGateId==="gate-2"');
    const settings = '[data-g2wm-oauth-settings] > summary';
    await evaluate(`(()=>{
      const n=document.querySelector(${JSON.stringify(settings)});
      for(let p=n.parentElement.parentElement;p;p=p.parentElement)if(p.matches('details'))p.open=true;
      n.parentElement.open=false;
      return true;
    })()`);
    await click(settings);
    await waitFor(`document.querySelector(${JSON.stringify(settings)}).parentElement.open`);
    await evaluate(`document.querySelector(${JSON.stringify(settings)}).focus();true`);
    await press('Enter');
    await waitFor(`!document.querySelector(${JSON.stringify(settings)}).parentElement.open`);
    await press(' ');
    await waitFor(`document.querySelector(${JSON.stringify(settings)}).parentElement.open`);
    await evaluate('guruNavigateToProject();true');
    await waitFor('activeView==="project" && document.querySelector("[data-passport-company]")');
    const companyField='[data-passport-company] [data-passport-field="description"]';
    const field=await evaluate(`!!document.querySelector(${JSON.stringify(companyField)})`);
    assert(field,'passport description field');
    await click(companyField);
    await page.call('Input.insertText',{text:'Подтверждённое описание синтетической компании'});
    await press('Tab');
    const focus=await evaluate(`({visible:document.activeElement.matches(':focus-visible'),style:getComputedStyle(document.activeElement).outlineStyle,width:parseFloat(getComputedStyle(document.activeElement).outlineWidth)})`);
    if(!baseline)assert(focus.visible&&focus.style!=='none'&&focus.width>=2,JSON.stringify(focus));
    const changed=await evaluate('state.project.description');
    assert(changed?.includes('Подтверждённое описание'));
    await evaluate('guruPersistStateFast({durable:true})');
    await evaluate(`(async()=>{await openProject(${JSON.stringify(fixtureId)});guruNavigateToProject()})()`);
    await waitFor('activeView==="project" && document.querySelector("[data-passport-company]")');
    assert.match(await evaluate(`document.querySelector(${JSON.stringify(companyField)}).value`),/Подтверждённое описание/);
    assert.equal(await evaluate('guruV194SelectedProduct(state).id'),'visual-p0');
    assert.equal(await evaluate(`g6CalendarEntries().some(row=>row.id===${JSON.stringify(manualCalendarId)})`),true);
    assert.equal(await evaluate("state.gate5.yandexDirect.imports.find(row=>row.id==='visual-old-import').previousData.snapshots[0].id"),'visual-fact-archived');
    assert.equal(await evaluate("state.gate5.optimizationV1.reviews['visual-p0'].items[0].decision"),'accepted');
    await click('[data-passport-gate0]');
    await waitFor('activeGateId===\"gate-0\" && guruRenderedGateId===\"gate-0\"');
    assert.deepEqual(await evaluate('window.smokeErrors'),[]);
    if(artifact)fs.writeFileSync(path.join(artifact,'inventory.txt'),JSON.stringify(inventories,null,2));
    console.log('PASS native form entry, buttons, keyboard focus, durable save/reopen and selected product');
    if(browserRun&&new URL(appUrl).port==='3000')console.log('PASS working browser '+await evaluate('window.GURU_BUILD_INFO.version'));
  }
}finally{
  page?.close();
  if(browser&&targetId)await browser.call('Target.closeTarget',{targetId}).catch(()=>{});
  if(browser&&browserContextId)await browser.call('Target.disposeBrowserContext',{browserContextId}).catch(()=>{});
  browser?.close();
}

import assert from 'node:assert/strict';
import vm from 'node:vm';
import {readFileSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {EventEmitter} from 'node:events';
import http from 'node:http';
import path from 'node:path';
export function fixture(){
 const code=readFileSync('site-block-editor.js','utf8'),c={ctxField:(key,label,hint)=>({key,label,hint}),rowField:(field,label,hint)=>({field,label,hint})};vm.createContext(c);vm.runInContext(code.slice(code.indexOf('function guruDeliverySectionsV1'),code.indexOf('function guruDeliveryContextV1')),c);
 const sources=Object.entries({
  'seller.identity':'ООО «Учебный дом». Продавец и изготовитель готовых непродовольственных предметов декора; услуги и индивидуальные заказы не предлагаются.',
  'seller.registration':'ИНН 7701234560, ОГРН 1267700123453. Данные предоставлены владельцем магазина для проекта текста.',
  'seller.address':'Адрес и место нахождения, адрес самовывоза и возврата: 101000, Москва, ул. Учебная, дом 1. Самовывоз и личный возврат по предварительному согласованию с продавцом.',
  'seller.contact':'Заявления и претензии: seller@shop.example, +7 (495) 000-00-00 или письменное обращение по адресу продавца. По номеру заказа или контактам из заказа ищем покупку. Отсутствие бумажного чека не препятствует обращению.',
  'delivery.geography':'Доставка по России. Заказы принимаются на готовые изделия, имеющиеся в наличии.',
  'delivery.methods':'Почта России, СДЭК либо самовывоз по адресу продавца.',
  'delivery.deadline':'Сборка занимает 2 рабочих дня после оплаты. Общий срок передачи, включая сборку и перевозку, не более 7 календарных дней после оплаты. Конкретная календарная дата передачи фиксируется в подтверждении заказа до оформления договора и оплаты, включая самовывоз.',
  'delivery.cost':'Самовывоз бесплатный. Доставка рассчитывается по тарифу выбранного перевозчика; окончательная стоимость товара и доставки подтверждается покупателем до оформления заказа и до оплаты.',
  'delivery.receipt':'На email отправляются подтверждение с номером заказа, составом, полной стоимостью, способом получения и согласованной датой передачи; затем трек-номер или уведомление о готовности самовывоза. При получении можно проверить комплектность и внешнее состояние, это не отменяет дальнейших законных требований.',
  'payment.methods':'Банковская карта, СБП либо наличная предоплата в кассе продавца по адресу самовывоза. Покупатель выбирает доступный способ. Оплата при получении у перевозчика не применяется.',
  'payment.moment':'100% предоплата после подтверждения полной стоимости и до отправки, наличными в кассе или онлайн картой/СБП. После оплаты направляется электронный кассовый чек на email, при наличном расчёте также выдаётся чек.',
  'returns.procedure':'Отказ до передачи и требования после получения принимаются на email или по почтовому адресу продавца. Письменная информация о порядке и сроках возврата вручается вместе с товаром. Возврат товара надлежащего качества возможен лично, почтой или перевозчиком по выбору покупателя по адресу продавца; без дополнительных удержаний сверх предусмотренных законом.',
  'warranty.terms':'Все изделия изготовлены продавцом. Гарантия изготовителя 12 месяцев с передачи; дополнительной гарантии продавца нет. Для представленных изделий срок годности не установлен; установлен срок службы 5 лет. Порядок использования и ухода передаётся с товаром.',
  'documents.content':'Сведения о продавце содержат указанное наименование, ИНН, ОГРН, адрес и контакты. Оферта включает перечисленные способы оплаты, полную предоплату, согласование цены до оформления, конкретный срок передачи и условия возврата по закону. Условия возврата повторяют права дистанционного покупателя; политика конфиденциальности описывает обработку контактов заказа.'
 }).map(([source,value])=>({source,value}));
 const targets=c.guruDeliverySectionsV1().flatMap(s=>s.fields.map(f=>({id:(f.field?'data-gate1-page-field:':'data-page-context-key:')+(f.field||f.key),label:s.title+' · '+f.label,block:s.title,hint:f.hint,current:'',limits:{words_max:f.field?12:f.key==='deliveryIntroV1'?100:650}})));
 targets.push(...[{id:'data-page-context-key:page_settings_title_v513',label:'Заголовок страницы',limits:{chars_max:90}},{id:'data-page-context-key:page_settings_description_v513',label:'Описание страницы',limits:{words_max:30}},{id:'data-gate1-page-field:title',label:'SEO Title',limits:{chars_max:90}},{id:'data-gate1-page-field:description',label:'SEO Description',limits:{chars_max:180}}].map(f=>({...f,current:''})));
 assert.equal(targets.length,24);
 return {mode:'product_card',profile:'delivery_page',project_id:'ai-speed-fixture-v3',page:{id:'speed24',cardId:'card-28',url:'https://shop.example/delivery'},strategy:{company:{name:'Учебный дом'},confirmed_facts:[]},fulfilment:{sources,products:[{id:'goods',name:'Готовый декор',continuum:'pure_product'}],documents:['company_details','offer','returns','privacy'].map(key=>({key,url:'https://shop.example/'+key})),page_fields:targets.map(t=>({...t,origin:'user'})),pending_questions:[],omitted:[]},targets};
}
async function post(origin,body){const start=performance.now();return new Promise((resolve,reject)=>{const req=http.request(new URL('/__guru-gpt-fill',origin),{method:'POST',headers:{'Content-Type':'application/json','X-Guru-Gpt-Fill':'1',Origin:origin}},res=>{let raw='';res.setEncoding('utf8');res.on('data',c=>raw+=c);res.on('end',()=>{try{const result=JSON.parse(raw);resolve({status:res.statusCode,ms:Math.round(performance.now()-start),result})}catch(e){reject(e)}})});req.setTimeout(2100000,()=>req.destroy(Error('benchmark timeout')));req.on('error',reject);req.end(JSON.stringify(body))})}
async function benchmark(){const body=fixture(),kind=process.env.GURU_AI_BENCH,origin=process.env.GURU_APP_URL?.replace(/\/$/,'')||'http://localhost:3000',results=[];if(kind==='baseline'){const a=await post(origin,{...body,phase:'analyze',job:'bench-before-analysis'});results.push({phase:'analyze',...a});console.log(JSON.stringify({phase:'analyze',ms:a.ms,status:a.status,questions:a.result.questions?.length}));const b=await post(origin,{...body,action:'fill',brief:a.result.brief||{},job:'bench-before-fill'});results.push({phase:'fill',...b});}else results.push({phase:'draft',...await post(origin,{...body,phase:'draft',job:'bench-after-draft'})});writeFileSync('/private/tmp/guru-ai-speed-'+kind+'.txt',JSON.stringify({kind,fixture:body,results},null,2));for(const r of results)console.log(JSON.stringify({phase:r.phase,ms:r.ms,status:r.status,ok:r.result.ok,fields:r.result.fields?.length,generated:r.result.fields?.filter(f=>f.value).length,confirmed:r.result.fields?.filter(f=>f.needs_confirmation).length,metrics:r.result.metrics,error:r.result.error}));}
if(process.env.GURU_AI_BENCH)await benchmark();
function serverVm(){
 let spawns=0,held=[],delay=0,answerFn;
 const rootRequire=createRequire(path.resolve('gpt-fill-server.cjs'));
 const fakeSpawn=(binary,args)=>{spawns++;const child=new EventEmitter();child.stdout=new EventEmitter();child.stderr=new EventEmitter();child.stdin={end:prompt=>{const data=JSON.parse(prompt.slice(prompt.lastIndexOf('Данные:')+7).trim());const finish=()=>{if(child.killed)return;const answer=answerFn?answerFn(data):{fields:(data.targets||[]).map(f=>({id:f.id,value:'Почта России',needs_confirmation:false,missing:[],source_ids:['delivery.methods'],evidence:[{claim:'Почта России',source_id:'delivery.methods',quote:'Почта России'}],legal_citations:[]})),questions:[]};writeFileSync(args[args.indexOf('-o')+1],JSON.stringify(answer));child.emit('close',0,null)};if(delay)held.push(finish);else setTimeout(finish,1)}};child.kill=()=>{child.killed=true;setTimeout(()=>child.emit('close',null,'SIGTERM'),1);return true};return child};
 const c={require:name=>name==='child_process'?{spawn:fakeSpawn}:rootRequire(name),module:{exports:{}},process,Buffer,console,URL,setTimeout,clearTimeout,setInterval,clearInterval};vm.createContext(c);vm.runInContext(readFileSync('gpt-fill-server.cjs','utf8'),c);
 const request=body=>{const req=new EventEmitter();Object.assign(req,{method:'POST',url:'/__guru-gpt-fill',headers:{'x-guru-gpt-fill':'1',host:'localhost'}});return new Promise((resolve,reject)=>{c.module.exports.handleGptFill(req,{},new URL('http://localhost/__guru-gpt-fill'),(res,status,result)=>resolve({status,result})).catch(reject);req.emit('data',Buffer.from(JSON.stringify(body)));req.emit('end')})};
 return {c,request,get spawns(){return spawns},hold(){delay=1},release(){delay=0;const pending=held;held=[];pending.forEach(f=>f())},answer(fn){answerFn=fn}};
}
async function nodeTests(){
 const v=serverVm(),body={...fixture(),phase:'draft',request_scope:'fixture|gate1|delivery',job:'one'},before=JSON.stringify(body);
 const first=await v.request(body);assert.equal(first.status,200);assert.equal(first.result.fields.length,24);assert.equal(first.result.metrics.model_calls,1);assert.equal(v.spawns,1);assert(first.result.fields.every(f=>f.quality.draft&&!f.quality.legal_confirmed));assert.equal(JSON.stringify(body),before);
 const warm=await v.request({...body,job:'two'});assert.equal(warm.result.metrics.model_calls,0);assert.equal(warm.result.metrics.cache_hits,1);assert.equal(v.spawns,1);
 await v.request({...body,job:'other-project',request_scope:'other|gate1|delivery'});assert.equal(v.spawns,2,'projects have separate memo keys');
 const bad=v.c.cardDraftGuardV3({value:'Бесплатно за 1 день',source_ids:['fake'],evidence:[{claim:'1 день',source_id:'fake',quote:'1 день'}]},body.targets[3],body,v.c.cardDraftSourcesV3(body));assert.equal(bad.value,'');assert(bad.needs_confirmation);
 const timing=body.targets.find(t=>/deliveryTiming$/.test(t.id)),src=v.c.cardDraftSourcesV3(body);
 const rec=v.c.cardDraftGuardV3({value:'Рекомендуем срок передачи до 5 рабочих дней после оплаты.',proposal:true,basis:'Типичный срок для перевозчиков из данных',source_ids:[],evidence:[],missing:[]},timing,body,src);assert.equal(rec.value,'Рекомендуем срок передачи до 5 рабочих дней после оплаты.');assert.equal(rec.proposal,true);assert(rec.needs_confirmation);assert.equal(rec.quality.passed,false);assert.match(rec.basis,/Типичный/);
 const noEv=v.c.cardDraftGuardV3({value:'Доставка за 3 дня.',source_ids:[],evidence:[],missing:[]},timing,body,src);assert.equal(noEv.proposal,true,'unproven factual text is a proposal, never a fact');assert(noEv.needs_confirmation);
 const phone=v.c.cardDraftGuardV3({value:'Звоните +7 (999) 123-45-67 или пишите help@invented.example.',proposal:true,basis:'x',source_ids:[],evidence:[],missing:[]},timing,body,src);assert.equal(phone.value,'','invented contacts are never proposed');assert.equal(phone.proposal,false);
 const realPhone=v.c.cardDraftGuardV3({value:'Пишите seller@shop.example или звоните +7 (495) 000-00-00.',proposal:true,basis:'x',source_ids:[],evidence:[],missing:[]},timing,body,src);assert.notEqual(realPhone.value,'','contacts present in GURU data stay');
 v.answer(data=>({fields:data.targets.slice(0,3).map(f=>({id:f.id,value:'Доставка и гарантии',needs_confirmation:false,missing:[],source_ids:[],evidence:[],legal_citations:[]})),questions:[{question:'Какова стоимость доставки?',field_ids:[data.targets[4].id]}]}));
 const partial=await v.request({...body,job:'partial',force_refresh:true});assert.equal(partial.result.fields.length,24);assert(partial.result.fields.some(f=>f.value));assert(partial.result.fields.some(f=>f.needs_confirmation&&!f.value));assert.equal(partial.result.metrics.model_calls,1);
 v.answer(null);v.hold();const shared={...body,job:'shared-a',force_refresh:true,targets:body.targets.slice(0,1)};const a=v.request(shared);await new Promise(r=>setTimeout(r,5));const b=v.request({...shared,job:'shared-b'});await new Promise(r=>setTimeout(r,5));const wrong=await v.request({mode:'product_card',request_scope:'wrong',cancel_job:'shared-a'});assert.equal(wrong.status,403);const cancelled=await v.request({mode:'product_card',request_scope:body.request_scope,cancel_job:'shared-a'});assert(cancelled.result.cancelled);const count=v.spawns;v.release();const [ra,rb]=await Promise.all([a,b]);assert.equal(v.spawns,count);assert.equal(ra.status,499);assert.equal(rb.status,200);assert(rb.result.reused_request);
 v.hold();const active=v.request({...body,job:'cancel-only',force_refresh:true,targets:body.targets.slice(0,2)});await new Promise(r=>setTimeout(r,5));const stop=await v.request({mode:'product_card',request_scope:body.request_scope,cancel_job:'cancel-only'});assert(stop.result.cancelled);const stopped=await active;assert(/отменена/.test(stopped.result.error));assert.equal(v.c.module.exports.isBusy(),false);v.release();
 console.log('PASS one batched24 draft/modelcall; same-input cache0calls; isolated owners; partial/missing facts retained; evidence rejects invented facts; in-flight coalescing and actual child cancellation');
}
if(!process.env.GURU_AI_BENCH&&process.env.GURU_AI_BATCH_BROWSER!=='1')await nodeTests();

class Cdp{
 constructor(url){this.ws=new WebSocket(url);this.seq=0;this.jobs=new Map();this.ready=new Promise((r,j)=>{this.ws.addEventListener('open',r,{once:true});this.ws.addEventListener('error',j,{once:true})});this.ws.addEventListener('message',e=>{const m=JSON.parse(e.data),j=this.jobs.get(m.id);if(j){clearTimeout(j.timer);this.jobs.delete(m.id);m.error?j.reject(Error(m.error.message)):j.resolve(m.result)}})}
 async call(method,params={}){await this.ready;return new Promise((resolve,reject)=>{const id=++this.seq,timer=setTimeout(()=>{this.jobs.delete(id);reject(Error('CDP timeout '+method))},20000);this.jobs.set(id,{resolve,reject,timer});this.ws.send(JSON.stringify({id,method,params}))})}
 close(){this.ws.close()}
}
async function browserTests(){
 const url=process.env.GURU_APP_URL||'http://localhost:36924/',port=process.env.GURU_CHROME_DEBUG_PORT||'39646',v=await(await fetch(`http://127.0.0.1:${port}/json/version`)).json(),browser=new Cdp(v.webSocketDebuggerUrl);let context,page;
 const e=async expression=>{const r=await page.call('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true});if(r.exceptionDetails)throw Error(r.exceptionDetails.exception?.description||r.exceptionDetails.text);return r.result?.value;};
 const wait=async expr=>{for(let i=0;i<200;i++){if(await e(expr))return;await new Promise(r=>setTimeout(r,50));}throw Error('wait '+expr+' '+JSON.stringify(await e('({calls:batchCalls.length,error:guruGptCardState?.error,message:guruGptCardState?.message,busy:guruGptCardState?.busy,source:guruGptCardState?.profile,errors:batchErrors})')));};
 const click=async selector=>{let point;for(let i=0;i<4;i++){const p=await e(`(async()=>{const n=document.querySelector(${JSON.stringify(selector)});if(!n)throw Error('missing '+${JSON.stringify(selector)});for(let p=n.parentElement;p;p=p.parentElement)if(p.matches('details')&&!(n.tagName==='SUMMARY'&&p===n.parentElement))p.open=true;n.scrollIntoView({block:'center',behavior:'instant'});await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));const b=n.getBoundingClientRect();return{x:b.x+b.width/2,y:b.y+b.height/2}})()`);await page.call('Input.dispatchMouseEvent',{type:'mouseMoved',...p});if(await e(`(async()=>{await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));const n=document.querySelector(${JSON.stringify(selector)}),p=${JSON.stringify(p)};return n?.contains(document.elementFromPoint(p.x,p.y))})()`)){point=p;break}}assert(point,'click '+selector);for(const type of ['mousePressed','mouseReleased'])await page.call('Input.dispatchMouseEvent',{type,button:'left',clickCount:1,...point});};
 const edit=async(selector,text)=>{await e(`(()=>{const n=document.querySelector(${JSON.stringify(selector)});if(!n)throw Error('missing edit '+${JSON.stringify(selector)});for(let p=n.parentElement;p;p=p.parentElement)if(p.matches('details'))p.open=true;n.scrollIntoView({block:'center',behavior:'instant'});n.focus();n.select();return true})()`);await page.call('Input.insertText',{text});}; try{
 context=(await browser.call('Target.createBrowserContext')).browserContextId;const id=(await browser.call('Target.createTarget',{url:'about:blank',browserContextId:context})).targetId,tabs=await(await fetch(`http://127.0.0.1:${port}/json`)).json();page=new Cdp(tabs.find(t=>t.id===id).webSocketDebuggerUrl);await page.call('Runtime.enable');await page.call('Page.enable');await page.call('Emulation.setDeviceMetricsOverride',{width:1340,height:1100,deviceScaleFactor:1,mobile:false});
 await page.call('Page.addScriptToEvaluateOnNewDocument',{source:`
 window.batchCalls=[];window.batchErrors=[];window.batchPartial=true;window.batchHold=false;window.batchCancel=0;
 window.batchClipboard=[];
 Object.defineProperty(navigator,'clipboard',{value:{writeText:async text=>batchClipboard.push(text)}});
 addEventListener('error',e=>batchErrors.push(e.message));addEventListener('unhandledrejection',e=>batchErrors.push(String(e.reason)));
 const realFetch=fetch.bind(window);window.fetch=async(u,i)=>{const t=new URL(u?.url||u,location.href);if(t.pathname!=='/__guru-gpt-fill')return realFetch(u,i);if(i?.method!=='POST')return new Response(JSON.stringify({known:false}));const b=JSON.parse(i.body);if(b.cancel_job){batchCancel++;return new Response(JSON.stringify({ok:true,mode:b.mode,protocol:3,cancelled:true}))}batchCalls.push(b);
 const response=()=>{const targets=b.targets||b.fields.filter(f=>b.mode==='gate0_improve'?f.evaluate:f.target);return new Response(JSON.stringify({ok:true,mode:b.mode||'gate0_fill',profile:b.profile,protocol:3,draft:b.phase==='draft',fields:targets.map(f=>({id:f.id,value:batchPartial&&f.id.endsWith(':deliveryTiming')?'':batchPartial&&f.id.endsWith(':deliveryCostV1')?'Рекомендуем рассчитывать доставку по тарифу перевозчика.':f.id.endsWith(':h1')?'Доставка и гарантии':f.id.endsWith(':deliveryGeographyV1')?'Россия':f.id.endsWith(':deliveryFormats')?'Самовывоз и почта':'Подготовленный текст по данным компании.',needs_confirmation:batchPartial&&/:(deliveryTiming|deliveryCostV1)$/.test(f.id),proposal:batchPartial&&f.id.endsWith(':deliveryCostV1'),basis:batchPartial&&f.id.endsWith(':deliveryCostV1')?'Перевозчики указаны в данных компании':'',missing:batchPartial&&f.id.endsWith(':deliveryTiming')?['Укажите согласованный срок доставки']:[],source_ids:f.id.endsWith(':deliveryIntroV1')?['data-gate1-page-field:h1']:[],evidence:[],legal_citations:[],quality:{passed:true,audit:{passed:true,checked_text:'Подготовленный текст по данным компании.'}}})),questions:batchPartial&&targets.some(f=>f.id.endsWith(':deliveryTiming'))?[{question:'Какой срок доставки подтверждён?',field_ids:['data-page-context-key:deliveryTiming']}]:[],metrics:{model_calls:1,model_ms:10,cache_hits:0}}),{headers:{'Content-Type':'application/json'}})};
 if(batchHold)return await new Promise((resolve,reject)=>{window.batchRelease=()=>resolve(response());i.signal?.addEventListener('abort',()=>reject(new DOMException('Aborted','AbortError')),{once:true})});return response();};`});
 await page.call('Page.navigate',{url});await wait('document.readyState==="complete"&&typeof guruGptCardOpen==="function"&&!document.body.inert');await e('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
 await e(`(()=>{rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();const meta={id:'batch-draft-fixture',name:'Пакетный черновик',lifecycleStatus:'active'};projects=[meta];activeProjectId=meta.id;state=createFreshWorkspace(meta);state.project.seller={legalName:'Учебный продавец',email:'seller@example.com'};megaPlatformSetUrl('fixed','home','https://shop.example/',state);megaPlatformSetUrl('fixed','delivery','https://shop.example/delivery',state);megaPlatformMigrateUrls(state);const row=findCard('card-28').pageRows[0];Object.assign(row,{h1:'Прежний заголовок',pageNeeded:'needed',unknown:{id:'preserve'},contextFields:{deliveryPayment:'Оплата по счёту',custom:'Сохранить'}});activeGateId='gate-1';activeView='gate';els.launcher.hidden=true;els.appShell.hidden=false;nowGuideMarkWorkspaceChanged();renderGate();return true})()`);
 await e(`(()=>{
   const row=findCard('card-28').pageRows[0];
   Object.assign(row.contextFields,{
     deliveryIntroV1:'Первая строка\\nВторая строка',
     deliveryFormats:'Курьер и самовывоз',
     deliveryReturnProcedureV1:'Напишите продавцу',
     deliveryGuarantees:'Гарантия изготовителя',
     deliveryContactIntroV1:'Письменное обращение'
   });
   megaPlatformSetUrl('fixed','contacts','https://shop.example/contacts',state);
   renderGate();
 })()`);
 const opener='[data-gpt-card-open="delivery_page"]';
 const card='[data-card="card-28"]';
 const rightAlignedAI=`(()=>{
   const button=document.querySelector('${opener}');
   const bar=button.parentElement;
   const body=document.querySelector('${card} > .g1-card-body');
   const btn=button.getBoundingClientRect(),rect=bar.getBoundingClientRect();
   return bar===body.firstElementChild && btn.width>0 &&
     rect.right-btn.right<=24 && btn.left>rect.left+rect.width/2 && btn.top-rect.top<=28;
 })()`;
 await click(card+' .g1-card-header');await wait(`!!document.querySelector('${opener}')`);
 assert.equal(await e(rightAlignedAI),true,'AI at upper right');
 await click(card+' > .g1-card-header');
 assert.equal(await e(`document.querySelector('${opener}').getClientRects().length`),0,'collapsed card hides AI');
 await click(card+' .g1-card-header');
 await wait(rightAlignedAI);
 assert.equal(await e(`document.querySelectorAll('${opener}').length`),1);

 const rowBefore=await e('JSON.stringify(findCard("card-28").pageRows[0])');
 const copySelector='[data-delivery-copy-v1]';
 const sectionKeys=['delivery_hero_v1','delivery_service','delivery_payment_v1','delivery_returns_v1','delivery_guarantees_v1','delivery_contacts_v1'];
 const copyIn=key=>`${card} [data-v22-site-section="${key}"] ${copySelector}`;
 assert.equal(await e(`document.querySelectorAll('[data-delivery-model-v1] ${copySelector}').length`),6);
 assert.deepEqual(await e(`[document.querySelector('${copyIn(sectionKeys[0])}'),document.querySelector('${card} [data-page-semantic-copy-v1]')].map(b=>[b.className,b.type,b.textContent])`),
   [['small-btn','button','Копировать все'],['small-btn','button','Копировать все']]);
 const expectedCopy=['Прежний заголовок\n\nПервая строка\nВторая строка',
   'Способы получения\nКурьер и самовывоз', 'Способы оплаты\nОплата по счёту',
   'Сроки и обращение\nНапишите продавцу', 'Применимые гарантии\nГарантия изготовителя',
   'Обращение к продавцу\nПисьменное обращение'];
 for(const [index,key] of sectionKeys.entries()){
   await click(copyIn(key));
   const copied=await e('batchClipboard.at(-1)');
   assert.equal(await e('batchClipboard.length'),index+1,'one write per click');
   assert(copied.includes(expectedCopy[index]),'section text '+key);
   assert(expectedCopy.every((text,i)=>i===index||!copied.includes(text)),'isolated section '+key);
   assert(!/Назначение и компонент|Копировать все/.test(copied),'preview text only');
 }
 assert.match(await e('batchClipboard.at(-1)'),/Контакты продавца/);
 assert.equal(await e('JSON.stringify(findCard("card-28").pageRows[0])'),rowBefore,'copy leaves stored row intact');
 await click('[data-gpt-card-open="delivery_page"]');await wait('batchCalls.length===1&&!guruGptCardState.busy');assert.equal(await e('batchCalls[0].phase'),'draft');assert.equal(await e('batchCalls[0].targets.length'),24);assert.equal(await e('JSON.stringify(findCard("card-28").pageRows[0])'),rowBefore,'preview does not write original row');assert.equal(await e('document.querySelector("[data-gate1-page-field=h1]").value'),'Доставка и гарантии');assert.equal(await e('document.querySelectorAll("[data-gpt-draft-v3]").length'),24);assert.equal(await e('document.querySelector("#guruGptCard").hidden'),true);
 const h1='[data-card="card-28"] [data-gate1-page-field="h1"]';await edit(h1,'Мой черновик страницы');await e('document.activeElement.blur();true');assert.equal(await e('JSON.stringify(findCard("card-28").pageRows[0])'),rowBefore,'native inline input and blur only update proposal');assert.equal(await e('guruGptCardReview(guruGptCardState.productId).items.find(i=>i.key==="h1").value'),'Мой черновик страницы');
 await click(copyIn(sectionKeys[0]));
 assert.equal(await e('batchClipboard.at(-1)'), 'Мой черновик страницы\n\nПодготовленный текст по данным компании.');
 assert.equal(await e('JSON.stringify(findCard("card-28").pageRows[0])'),rowBefore,'copy uses displayed draft without applying it');
 await click('[data-gpt-card-open="delivery_page"]');await wait('!guruGptCardState.busy');assert.equal(await e('batchCalls.length'),1,'exact input reuses draft');await click('[data-gpt-card-close]');
 await click('[data-gpt-draft-apply-v3]');await wait('!guruGptCardState.busy');assert.equal(await e('findCard("card-28").pageRows[0].h1'),'Мой черновик страницы');assert.equal(await e('findCard("card-28").pageRows[0].contextFields.deliveryTiming||""'),'');assert.equal(await e('guruGptCardReview(guruGptCardState.productId).accepted'),22,'AI proposal is not bulk-applied');
 // Proposal: basis + «Оставить предложенное» writes only this field; «Свой вариант» releases the field to the native editor.
 const costSel='[data-gpt-draft-keep-v3="data-page-context-key:deliveryCostV1"]',ownSel='[data-gpt-draft-own-v3="data-page-context-key:deliveryTiming"]';
 assert.match(await e(`document.querySelector('${costSel}').closest('[data-gpt-draft-badge-v3]').textContent`),/Предложение ИИ.*Основание: Перевозчики/);assert.match(await e('document.querySelector("[data-card=card-28] [data-gpt-draft-actions-v3]").textContent'),/Предложений ИИ 1/);
 await click(costSel);await wait('!guruGptCardState.busy');assert.equal(await e('findCard("card-28").pageRows[0].contextFields.deliveryCostV1'),'Рекомендуем рассчитывать доставку по тарифу перевозчика.');assert.equal(await e('guruGptCardReview(guruGptCardState.productId).accepted'),23);
 await click(ownSel);assert.equal(await e('!!document.querySelector("[data-card=card-28] [data-page-context-key=deliveryTiming]").dataset.gptDraftV3'),false);assert.equal(await e('document.activeElement?.getAttribute("data-page-context-key")'),'deliveryTiming');assert.equal(await e('guruGptCardReview(guruGptCardState.productId).items.find(i=>i.id.endsWith(":deliveryTiming")).ownVariant'),true);await e('document.activeElement.blur();true');assert.equal(await e('guruGptCardReview(guruGptCardState.productId).legalConfirmed'),false);
 await click('[data-gpt-card-open="delivery_page"]');await wait('!guruGptCardState.busy');assert.equal(await e('batchCalls.length'),1,'accepted unchanged values do not regenerate');await click('[data-gpt-card-close]');
 await click('[data-gpt-draft-undo-v3]');await wait('!guruGptCardState.busy');assert.equal(await e('JSON.stringify(findCard("card-28").pageRows[0])'),rowBefore,'undo exact row including unknown keys');
 await e('batchPartial=false;true');assert.equal(await e('guruGptDraftStatsV3(guruGptCardState).ready.some(i=>i.id.endsWith(":deliveryCostV1"))'),false,'undone proposal needs confirmation again');if(await e('guruGptCardPanel().hidden'))await click('[data-gpt-draft-details-v3]');await edit('#guruGptCard [data-gpt-card-answer="0"]','7 дней после оплаты');await click('[data-gpt-draft-answers-v3]');await wait('batchCalls.length===2&&!guruGptCardState.busy');assert.equal(await e('batchCalls[1].targets.length'),1,'only affected question field');assert.equal(await e('guruAiFacts("").length'),1);assert.equal(await e('JSON.stringify(findCard("card-28").pageRows[0])'),rowBefore);
 // Explicit source change invalidates the preview and protects prior values.
 await e('state.project.seller.email="changed@example.com";guruGptCardRender();true');assert.equal(await e('document.querySelectorAll("[data-gpt-draft-v3]").length'),0);assert.equal(await e('guruGptDraftStatsV3(guruGptCardState).ready.length'),0);await e('state.project.seller.email="seller@example.com";guruGptCardRender();true');
 // Force a new run and cancel it. Old source data is preserved.
 await e('batchHold=true;true');await click('[data-gpt-draft-refresh-v3]');await wait('!!guruGptCardState.busy&&batchCalls.length===3');await wait('!!document.querySelector("#guruGptCard [data-gpt-request-cancel]")');await click('#guruGptCard [data-gpt-request-cancel]');await wait('!guruGptCardState.busy&&batchCancel===1');assert.equal(await e('JSON.stringify(findCard("card-28").pageRows[0])'),rowBefore);assert.equal(await e('guruGptPendingV3.size'),0);await e('batchHold=false;true');
 // Distinct page profiles use this same draft phase.
 await click('#guruGptCard [data-gpt-card-close]');await click('[data-card="card-25"] .g1-card-header');await click('[data-gpt-card-open="blog_hub"]');await wait('!guruGptCardState.busy&&batchCalls.length===4');assert.equal(await e('batchCalls[3].phase'),'draft');assert.equal(await e('batchCalls[3].profile'),'blog_hub');assert.equal(await e('guruGptCardPanel().hidden'),true,'successful draft leaves preview in page');
 // Another page's bar never acts on the active page state: it switches to its own saved draft without a model call.
 const blogRows=await e('JSON.stringify(findCard("card-25").pageRows||null)'),deliveryRows=await e('JSON.stringify(findCard("card-28").pageRows[0])');
 await click('[data-card="card-28"] [data-gpt-draft-details-v3]');await wait('guruGptCardState.profile==="delivery_page"&&!guruGptCardState.busy');assert.equal(await e('batchCalls.length'),4,'switch reuses saved draft');assert.equal(await e('JSON.stringify(findCard("card-25").pageRows||null)'),blogRows);assert.equal(await e('JSON.stringify(findCard("card-28").pageRows[0])'),deliveryRows);
 for(const width of [1340,420]){await page.call('Emulation.setDeviceMetricsOverride',{width,height:1100,deviceScaleFactor:1,mobile:width===420});await e(`document.querySelector('[data-card="card-28"]').scrollIntoView({block:'start',behavior:'instant'});true`);await new Promise(r=>setTimeout(r,100));assert.equal(await e('document.documentElement.scrollWidth<=innerWidth+2'),true,'no overflow '+width);assert.equal(await e(rightAlignedAI),true,'AI alignment '+width);const shot=await page.call('Page.captureScreenshot',{format:'png',captureBeyondViewport:false});writeFileSync(path.join(process.env.TMPDIR||'/tmp','guru-ai-batch-'+width+'.png'),Buffer.from(shot.data,'base64'));}
 assert.deepEqual(await e('batchErrors'),[]);await e('document.activeElement?.blur();flashSaving();true');await wait('!guruWorkspaceSaveJobs.size&&!guruWorkspaceIdbWrites.size&&!guruUiPreferenceInFlight.size&&!guruUiPreferenceTimer&&!guruUiPreferencePending&&!_saveTimer');const stored=await e('({row:JSON.stringify(findCard("card-28").pageRows),facts:JSON.stringify(guruAiFacts("")),review:JSON.stringify(state.project.aiGate1CardV1),ids:JSON.stringify(state.gates.map(g=>[g.id,g.cards.map(c=>c.id)]))})');await e(`window.batchReload=1;void(async()=>{for(let attempt=0;attempt<2;attempt++){if(await guruReloadAfterSave())return;for(let i=0;i<160;i++){if(!guruWorkspaceSaveJobs.size&&!guruWorkspaceIdbWrites.size&&!guruUiPreferenceInFlight.size&&!guruUiPreferenceTimer&&!guruUiPreferencePending&&!_saveTimer)break;await new Promise(r=>setTimeout(r,25));}}})();true`);await wait('!window.batchReload&&document.readyState==="complete"&&typeof guruGptCardOpen==="function"&&!document.body.inert');await e('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');const after=await e(`(async()=>{rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();for(let i=0;i<100;i++){if(activeProjectId==='batch-draft-fixture')break;await new Promise(r=>setTimeout(r,25))}return{row:JSON.stringify(findCard('card-28').pageRows),facts:JSON.stringify(guruAiFacts('')),review:JSON.stringify(state.project.aiGate1CardV1),ids:JSON.stringify(state.gates.map(g=>[g.id,g.cards.map(c=>c.id)])),build:GURU_BUILD_INFO.version}})()`);for(const k of Object.keys(stored))assert.equal(after[k],stored[k],'durable '+k);
 console.log('PASS working browser '+after.build);console.log('PASS native1click24/same WYSIWYG/no-rowwrite/edit-blur/apply23-skip-unconfirmed/undo/reuse0calls/scopedanswer/cancel/stale/blog/1340/420/durable saved drafts and IDs');
 console.log('PASS delivery section-scoped copy6 with current multiline text, draft, contacts and no row changes; top-right AI and collapse/reopen');
 }finally{page?.close();if(context)await browser.call('Target.disposeBrowserContext',{browserContextId:context});browser.close();}
}
if(process.env.GURU_AI_BATCH_BROWSER==='1')await browserTests();

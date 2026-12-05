/**
 * ГУРУ — api/yandex-callback.js
 * OAuth callback: принимает code → обменивает на access_token → сохраняет в Supabase
 *
 * URL: GET /api/yandex-callback?code=XXX&state=PROJECT_ID
 * Редирект после авторизации на oauth.yandex.ru
 */
// This adapter only hands native navigation to the existing OAuth handler.
// Reusable launch contexts contain public scope, never OAuth state/verifiers/tokens.
const guruWebmasterOrigin = 'http://localhost:3000';
const guruWebmasterScopes = 'webmaster:hostinfo webmaster:verify';
const guruWebmasterReasons = {
  permission_missing:'Яндекс отклонил доступ к API Вебмастера: HTTP 403. В существующем приложении «GURU - Яндекс Вебмастер» проверьте оба разрешения webmaster:hostinfo и webmaster:verify, затем снова разрешите доступ из GURU. Client ID и Redirect URI сохраняются.',
  host_not_found:'Авторизация Яндекса сохранена, но точный адрес сайта не найден в списке сайтов этого аккаунта. Проверьте аккаунт и адрес сайта в Вебмастере.',
  host_not_verified:'Авторизация Яндекса сохранена, но API не подтвердил права на выбранный сайт. Проверьте права на этот адрес в Вебмастере.',
  authorization_revoked:'Яндекс отозвал или не принял сохранённое разрешение. Повторно подключите Вебмастер из GURU.',
  authorization_required:'GURU не получила сохранённого разрешения. Обмен кода или запись в Связку ключей не подтверждены. Повторите подключение; не копируйте код или токен вручную.',
  api_schema:'API Яндекс Вебмастера вернул неожиданный формат ответа. Доступ к сайту не подтверждён.',
  api_unavailable:'API Яндекс Вебмастера вернул ошибку. Авторизация и техническая исправность сайта не считаются опровергнутыми; повторите чтение данных.',
  rate_limit:'API Яндекс Вебмастера ограничил частоту запросов. Подождите и повторите чтение данных.',
  network_unavailable:'Не удалось получить ответ Яндекса. Повторите чтение данных после восстановления сети.',
  vault_locked_or_unavailable:'Связка ключей macOS недоступна. Разблокируйте её и повторите проверку подключения.',
  vault_write_failed:'Связка ключей macOS не подтвердила сохранение разрешения. Проверьте её доступность и повторите подключение.',
};
async function guruWebmasterLaunch(req, res) {
  const modulePath = require.resolve('../yandex-webmaster.cjs');
  let api = require(modulePath);
  // A long-running dev server keeps the reader cached; load an installed version once, only when its bytes differ.
  if (api.SOURCE_SHA256 !== require('node:crypto').createHash('sha256').update(require('node:fs').readFileSync(modulePath)).digest('hex')) { delete require.cache[modulePath]; delete require.cache[require.resolve('../yandex-passport.cjs')]; delete require.cache[require.resolve('../yandex-connections.cjs')]; api = require(modulePath); }
  const core = api.handler;
  const registryKey = Symbol.for('guru.webmaster.launch-contexts.v1');
  const registry = globalThis[registryKey] || (globalThis[registryKey] = new WeakMap());
  let pool = registry.get(core);
  if (!pool) { pool = { epoch: require('node:crypto').randomBytes(18).toString('base64url'), contexts: new Map(), jobs: new Map() }; registry.set(core, pool); }
  pool.callbacks ||= new Map();pool.errors ||= new Map();
  const digest = value => require('node:crypto').createHash('sha256').update(value).digest('hex');
  const remember = (handle,context) => {pool.contexts.delete(handle);pool.contexts.set(handle,context);while(pool.contexts.size>128)pool.contexts.delete(pool.contexts.keys().next().value);};
  const scopeKey = input => {let target;try{target=api.site(input?.target);}catch{target='';}return JSON.stringify([input?.projectId,target]);};
  const serialized = async (key, task) => {
    const prior=pool.jobs.get(key)||Promise.resolve(),job=prior.catch(()=>{}).then(task);pool.jobs.set(key,job);
    try{return await job;}finally{if(pool.jobs.get(key)===job)pool.jobs.delete(key);}
  };
  const url = new URL(req.url, guruWebmasterOrigin);
  const capture = async input => {
    const packet = { status: 200, headers: {}, body: '' };
    await core(input, { setHeader: (k, v) => packet.headers[k] = v, set statusCode(v) { packet.status = v; }, end: v => packet.body = v || '' });
    return packet;
  };
  const emit = packet => { for (const [k, v] of Object.entries(packet.headers)) res.setHeader(k, v); res.statusCode = packet.status; return res.end(packet.body); };
  const page = (message, status = 400, next = 'Вернитесь в GURU и снова нажмите «Подключить Яндекс Вебмастер». В открытой старой вкладке сначала нажмите «Проверить подключение».') => {
    res.statusCode = status;
    for (const [k,v] of Object.entries({ 'Content-Type':'text/html; charset=utf-8', 'Cache-Control':'no-store', 'Referrer-Policy':'no-referrer', 'X-Content-Type-Options':'nosniff', 'Content-Security-Policy':"default-src 'none'; style-src 'unsafe-inline'; frame-ancestors 'none'" })) res.setHeader(k,v);
    return res.end('<!doctype html><meta charset="utf-8"><title>GURU · Авторизация Яндекса</title><main style="font:18px system-ui;max-width:650px;margin:60px auto;padding:24px"><h1>Авторизация Яндекса</h1><p>'+message+'</p><p>'+next+'</p><p><a href="/" rel="noreferrer">Вернуться в GURU</a></p></main>');
  };
  const internal = async (action,scope) => capture({url:'/api/yandex-callback?integration=webmaster&phase=api',method:'POST',headers:{host:'localhost:3000',origin:guruWebmasterOrigin,'content-type':'application/json','x-guru-webmaster':'1','sec-fetch-site':'same-origin'},body:{projectId:scope.projectId,target:scope.target,...(scope.clientId?{clientId:scope.clientId}:{}),action}});
  const jsonBody = packet => {try{return JSON.parse(packet.body);}catch{return {};}};
  const rememberError = (scope,info,code,source='connection') => {
    const key=scopeKey(scope),old=pool.errors.get(key),connectionId=info.connectionId||'';
    const issues=old?.connectionId===connectionId?{...(old.issues||(old.code?{connection:{code:old.code,checkedAt:old.checkedAt}}:{}))}:{};
    if(code)issues[source]={code,checkedAt:new Date().toISOString()};else delete issues[source];
    if(Object.keys(issues).length)pool.errors.set(key,{connectionId,issues});else pool.errors.delete(key);
    while(pool.errors.size>128)pool.errors.delete(pool.errors.keys().next().value);
  };
  const decorate = (info,scope) => {
    const error=pool.errors.get(scopeKey(scope)),issues=error?.connectionId===(info.connectionId||'')?(error.issues||(error.code?{connection:error}:{})):{};
    const values=Object.values(issues),issue=values.find(v=>v.code==='permission_missing')||values[0];
    return {...info,authorizationStatus:info.status==='reauthorize'?'reauthorize':['connected','host_not_found','host_not_verified','checking','connection_error'].includes(info.status)?'authorized':'required',siteAccessStatus:issue?.code==='permission_missing'?'forbidden':issue?'not_checked':info.status==='connected'?'available':info.status==='host_not_found'?'not_found':info.status==='host_not_verified'?'not_verified':'not_checked',accessDiagnostic:issue?{code:issue.code,message:guruWebmasterReasons[issue.code],checkedAt:issue.checkedAt,sources:Object.keys(issues)}:null};
  };
  const prepareRedirect = (packet,scope) => {
    if(packet.status!==303)return packet;
    const location=new URL(packet.headers.Location);
    if(location.origin!=='https://oauth.yandex.ru'||location.pathname!=='/authorize')throw Error('Unexpected OAuth redirect');
    // Add the official Webmaster permissions to the existing server-generated
    // authorization URL. State, PKCE, cookie, client and callback are untouched.
    const central=!scope&&location.searchParams.get('scope')!=='webmaster:hostinfo';
    if(location.searchParams.get('scope')==='webmaster:hostinfo')location.searchParams.set('scope',guruWebmasterScopes);
    packet.headers.Location=location.href;
    for(const [key,value]of pool.callbacks)if(value.until<Date.now())pool.callbacks.delete(key);
    if(scope||central){
      pool.callbacks.set(digest(location.searchParams.get('state')||''),{scope,central,until:Date.now()+600000});
      while(pool.callbacks.size>20)pool.callbacks.delete(pool.callbacks.keys().next().value);
    }
    return packet;
  };
  const stepIssue = data => {const errors=Object.values(data.steps||{}).filter(v=>v?.status==='connection_error').map(v=>v.error);return errors.includes('permission_missing')?'permission_missing':errors.find(code=>Object.hasOwn(guruWebmasterReasons,code))||(errors.length?'api_unavailable':undefined);};
  const phase = url.searchParams.get('phase');
  if(phase==='passport-launch')return emit(prepareRedirect(await capture(req)));
  if(!phase||phase==='callback'){
    const entry=pool.callbacks.get(digest(url.searchParams.get('state')||'')),meta=entry&&entry.until>=Date.now()?entry:null;
    const packet=await capture(req),success=packet.body.includes('Подключено. Яндекс подтвердил доступ к API');
    // core.callback already checks user/hosts/verification. Never run data or
    // another remote check here: statistics have their own explicit action.
    if(success){if(meta?.scope)pool.errors.delete(scopeKey(meta.scope));return page('Выполнено: авторизация и первоначальная проверка доступа.</p><p>Источник: API Яндекс Вебмастера.</p><p>Результат: сайт найден, права подтверждены. Статистика не запрашивалась.',200,'Вернитесь в GURU. Для статистики нажмите «Обновить данные».');}
    const code=/data-guru-oauth-error="([a-z_]+)"/.exec(packet.body)?.[1];
    if(!meta?.central&&code&&Object.hasOwn(guruWebmasterReasons,code)){
      let auth='не подтверждена';
      if(meta){const snapshot=jsonBody(await internal('status',meta.scope));rememberError(meta.scope,snapshot,code);auth=decorate(snapshot,meta.scope).authorizationStatus==='authorized'?'сохранена':'не подтверждена';}
      return page('Яндекс ID: авторизация '+auth+'.</p><p>'+guruWebmasterReasons[code],200,'Вернитесь в GURU и выполните только указанное действие. Для проверки доступа используйте «Проверить подключение».');
    }
    if(packet.body.includes('Подключение не завершено.'))return page('Не удалось уточнить результат этой попытки. Проверьте подключение в GURU; статистика и технический обход автоматически не запускались.',200,'Вернитесь в GURU и нажмите «Проверить подключение».');
    return emit(packet);
  }
  if (phase === 'launch') {
    if (!['localhost:3000','127.0.0.1:3000'].includes(req.headers.host) || url.origin !== guruWebmasterOrigin || url.pathname !== '/api/yandex-callback' || url.searchParams.size !== 3 || url.searchParams.getAll('integration').length !== 1 || url.searchParams.get('integration') !== 'webmaster' || url.searchParams.getAll('phase').length !== 1 || url.searchParams.getAll('ticket').length !== 1 || !/^[A-Za-z0-9_-]{43}$/.test(url.searchParams.get('ticket') || '')) return page('Адрес запуска недействителен. Откройте новое подключение из GURU.');
    if (req.method !== 'GET') { res.setHeader('Allow','GET'); return page('Для запуска откройте ссылку из GURU.',405); }
    if (/prefetch|prerender/i.test(String(req.headers['sec-purpose'] || '')+' '+String(req.headers.purpose || ''))) { res.statusCode=204;res.setHeader('Cache-Control','no-store');return res.end(); }
    const handle = url.searchParams.get('ticket'), context = pool.contexts.get(handle);
    if (!context) return page('Ссылка запуска больше недоступна: локальный сервер был обновлён или подключение сброшено. Получите новый адрес в GURU.',410);
    return serialized(scopeKey(context.scope), async () => {
    if(pool.contexts.get(handle)!==context)return page('Подключение сброшено. Получите новый адрес в GURU.',410);
    // Only an unguessable context issued after the guarded core.prepare may
    // invoke this internal handoff. No scope is accepted from the navigation URL.
    const prepared = await capture({ ...req, url:'/api/yandex-callback?integration=webmaster&phase=api', method:'POST', headers:{ host:'localhost:3000',origin:guruWebmasterOrigin,'content-type':'application/json','x-guru-webmaster':'1','sec-fetch-site':'same-origin' }, body:{ action:'connect', ...context.scope } });
    let data;try { data=JSON.parse(prepared.body); } catch { return page('Локальный сервер не подготовил вход. Повторите подключение в GURU.'); }
    if (prepared.status !== 200 || !data.ok) return page(data.error === 'authorization_busy' ? 'Открыто слишком много попыток входа. Закройте лишние вкладки, подождите 10 минут и повторите подключение.' : data.error === 'vault_locked_or_unavailable' ? 'Разблокируйте Связку ключей macOS и повторите подключение в GURU.' : 'Не удалось подготовить вход. Проверьте статус подключения в GURU и повторите.');
    if (pool.contexts.get(handle) !== context) return page('Подключение было сброшено во время запуска. Получите новый адрес в GURU.',410);
    const start = await capture({ ...req, headers:req.headers, method:'GET', url:data.startUrl });
    if (start.status !== 303) return page('Попытка входа не началась. Повторите подключение в GURU.');
    if(pool.contexts.get(handle)!==context)return page('Ссылка запуска была обновлена. Получите новый адрес в GURU.',410);
    remember(handle,context);
    return emit(prepareRedirect(start,context.scope));
    });
  }
  if (phase === 'start') {
    if(req.method==='GET'&&['localhost:3000','127.0.0.1:3000'].includes(req.headers.host)&&url.origin===guruWebmasterOrigin&&url.pathname==='/api/yandex-callback'&&url.searchParams.size===3&&url.searchParams.get('integration')==='webmaster'&&/^[A-Za-z0-9_-]{43}$/.test(url.searchParams.get('ticket')||'')&&/prefetch|prerender/i.test(String(req.headers['sec-purpose']||'')+' '+String(req.headers.purpose||''))){res.statusCode=204;res.setHeader('Cache-Control','no-store');return res.end();}
    const packet = await capture(req);
    if (packet.status >= 400 && req.method === 'GET') return page('Одноразовая ссылка уже использована или срок её действия истёк. Запустите новое подключение из GURU.',packet.status);
    return emit(prepareRedirect(packet));
  }
  if (phase !== 'api' || req.method !== 'POST' || !['connect','status','check','disconnect','data'].includes(req.body?.action)) return core(req,res);
  const apiAction = async () => {
  const packet = await capture(req);
  let data;try { data=JSON.parse(packet.body); } catch { return emit(packet); }
  if(packet.status!==200||!data.ok){
    if(['check','data'].includes(req.body.action)&&Object.hasOwn(guruWebmasterReasons,data.error)){const info=jsonBody(await internal('status',req.body));rememberError(req.body,info,data.error);data={...data,...decorate(info,req.body),ok:false,error:data.error,message:guruWebmasterReasons[data.error]};packet.body=JSON.stringify(data);}
    return emit(packet);
  }
  if (req.body.action === 'connect') {
    if(typeof req.body.clientId!=='string'||!/^[a-f\d]{32}$/i.test(req.body.clientId)){packet.status=400;packet.body=JSON.stringify({ok:false,error:'invalid_client_id',message:'Проверьте подключение в GURU и повторите запуск с сохранённым Client ID.'});return emit(packet);}
    const scope = Object.fromEntries(['projectId','target','clientId'].filter(k => req.body[k] !== undefined).map(k => [k,req.body[k]]));
    scope.target=api.site(scope.target);
    const signature = JSON.stringify(scope);
    let handle = [...pool.contexts].find(([,v]) => v.signature === signature)?.[0];
    if (!handle) { handle=require('node:crypto').randomBytes(32).toString('base64url');remember(handle,{ signature, scope:Object.freeze(scope) }); }
    else remember(handle,pool.contexts.get(handle));
    data.startUrl=guruWebmasterOrigin+'/api/yandex-callback?integration=webmaster&phase=launch&ticket='+handle;
  } else if (req.body.action === 'disconnect') {
    pool.errors.delete(scopeKey(req.body));
    for (const [key,value] of pool.contexts) if (scopeKey(value.scope) === scopeKey(req.body)) pool.contexts.delete(key);
  }
  if(req.body.action==='status'&&req.body.launchHandle){const context=pool.contexts.get(req.body.launchHandle);data.launchContextValid=!!context&&scopeKey(context.scope)===scopeKey(req.body);}
  if(req.body.action==='check')rememberError(req.body,data,null);
  if(req.body.action==='data'){rememberError(req.body,data,null);for(const [id,step]of Object.entries(data.steps||{}))rememberError(req.body,data,step.status==='connection_error'?(Object.hasOwn(guruWebmasterReasons,step.error)?step.error:'api_unavailable'):null,id);}
  if(['status','check','data','disconnect'].includes(req.body.action))data=decorate(data,req.body);
  data.launchEpoch=pool.epoch;packet.body=JSON.stringify(data);return emit(packet);
  };
  return ['status','check','data'].includes(req.body.action)?apiAction():serialized(scopeKey(req.body),apiAction);
}

module.exports = async function handler(req, res) {
  // Dedicated local Webmaster flow; legacy integrations keep their existing handler.
  const local = new URL(req.url || '', 'http://localhost:3000');
  if (local.searchParams.getAll('integration').includes('webmaster')) {
    return guruWebmasterLaunch(req, res);
  }

  res.setHeader('Cache-Control', 'no-store');

  const { code, state: projectId, error } = req.query || {};

  // ── Яндекс вернул ошибку ──────────────────────────────────────────────────
  if (error) {
    return res.redirect(
      302,
      `/?yandex_error=${encodeURIComponent(error)}&project_id=${encodeURIComponent(projectId || '')}`
    );
  }

  if (!code || !projectId) {
    return res.status(400).json({ ok: false, error: 'missing_code_or_state' });
  }

  // ── Переменные окружения ──────────────────────────────────────────────────
  const clientId     = process.env.YANDEX_CLIENT_ID;
  const clientSecret = process.env.YANDEX_CLIENT_SECRET;
  const supabaseUrl  = process.env.NEXT_PUBLIC_SUPABASE_URL;
  const supabaseKey  = process.env.SUPABASE_SERVICE_ROLE_KEY
    || process.env.NEXT_PUBLIC_SUPABASE_PUBLISHABLE_KEY;

  if (!clientId || !clientSecret) {
    return res.status(500).json({ ok: false, error: 'missing_yandex_env' });
  }
  if (!supabaseUrl || !supabaseKey) {
    return res.status(500).json({ ok: false, error: 'missing_supabase_env' });
  }

  // ── 1. Обмен code → tokens ────────────────────────────────────────────────
  let tokenData;
  try {
    const tokenRes = await fetch('https://oauth.yandex.ru/token', {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body: new URLSearchParams({
        grant_type:    'authorization_code',
        code,
        client_id:     clientId,
        client_secret: clientSecret,
      }).toString(),
    });
    tokenData = await tokenRes.json();
  } catch (e) {
    return res.redirect(302, `/?yandex_error=token_fetch_failed&project_id=${encodeURIComponent(projectId)}`);
  }

  if (tokenData.error) {
    return res.redirect(
      302,
      `/?yandex_error=${encodeURIComponent(tokenData.error)}&project_id=${encodeURIComponent(projectId)}`
    );
  }

  const { access_token, refresh_token, expires_in, token_type } = tokenData;

  // ── 2. Получить login пользователя ────────────────────────────────────────
  let yandexLogin = 'unknown';
  try {
    const infoRes = await fetch('https://login.yandex.ru/info?format=json', {
      headers: { Authorization: `OAuth ${access_token}` },
    });
    const info = await infoRes.json();
    yandexLogin = info.login || info.default_email || 'unknown';
  } catch (_) { /* не критично */ }

  // ── 3. Сохранить токен в Supabase ─────────────────────────────────────────
  // Таблица: guru_yandex_tokens (project_id, login, access_token, refresh_token, expires_at)
  const expiresAt = new Date(Date.now() + (expires_in || 31536000) * 1000).toISOString();

  try {
    await fetch(`${supabaseUrl}/rest/v1/guru_yandex_tokens`, {
      method: 'POST',
      headers: {
        apikey:          supabaseKey,
        Authorization:   `Bearer ${supabaseKey}`,
        'Content-Type':  'application/json',
        Prefer:          'resolution=merge-duplicates',
      },
      body: JSON.stringify({
        project_id:    projectId,
        yandex_login:  yandexLogin,
        access_token,
        refresh_token:  refresh_token || null,
        expires_at:    expiresAt,
        updated_at:    new Date().toISOString(),
      }),
    });
  } catch (e) {
    // Таблица ещё не создана — редиректим с предупреждением
    return res.redirect(
      302,
      `/?yandex_error=supabase_save_failed&project_id=${encodeURIComponent(projectId)}`
    );
  }

  // ── 4. Успешный редирект обратно в ГУРУ ──────────────────────────────────
  res.redirect(302, `/?yandex_connected=1&project_id=${encodeURIComponent(projectId)}&login=${encodeURIComponent(yandexLogin)}`);
};
